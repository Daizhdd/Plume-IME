use std::{
    collections::{HashMap, HashSet},
    path::PathBuf,
    sync::{Mutex, OnceLock},
};
use suyan_core::{EmojiCell, EmojiPanel, Key, EMOJI_COLS, EMOJI_PAGE_SIZE};
use crate::emoji_aliases::{ALIASES, POPULAR_GLYPHS};

pub const EMOJI_CATEGORIES: &[&str] = &[
    "常用", "表情", "人物", "自然", "食物", "旅行", "活动", "物品", "符号", "旗帜",
];
const MAX_MRU: usize = 32;
const MAX_QUERY_LEN: usize = 40;

struct EmojiEntry {
    id: u16,
    glyph: &'static str,
    shortcode: &'static str,
    shortcodes: Vec<&'static str>,
    name: &'static str,
    name_lower: String,
    aliases: Vec<&'static str>,
}

struct EmojiCatalog {
    entries: Vec<EmojiEntry>,
    by_glyph: HashMap<&'static str, u16>,
    groups: [Vec<u16>; 10],
}

static CATALOG: OnceLock<EmojiCatalog> = OnceLock::new();
static GLOBAL_MRU: OnceLock<Mutex<Vec<u16>>> = OnceLock::new();

fn group_index(g: emojis::Group) -> usize {
    match g {
        emojis::Group::SmileysAndEmotion => 1,
        emojis::Group::PeopleAndBody => 2,
        emojis::Group::AnimalsAndNature => 3,
        emojis::Group::FoodAndDrink => 4,
        emojis::Group::TravelAndPlaces => 5,
        emojis::Group::Activities => 6,
        emojis::Group::Objects => 7,
        emojis::Group::Symbols => 8,
        emojis::Group::Flags => 9,
    }
}

fn catalog() -> &'static EmojiCatalog {
    CATALOG.get_or_init(|| {
        let mut entries = Vec::with_capacity(2048);
        let mut by_glyph = HashMap::with_capacity(2048);
        let mut seen = HashSet::with_capacity(2048);
        let mut groups: [Vec<u16>; 10] = std::array::from_fn(|_| Vec::new());

        for e in emojis::iter() {
            let glyph = e.as_str();
            if !seen.insert(glyph) {
                continue;
            }
            let Ok(id) = u16::try_from(entries.len()) else { break };
            let shortcodes: Vec<&'static str> = e.shortcodes().collect();
            let shortcode = shortcodes.first().copied().unwrap_or("");
            let name = e.name();
            let grp = group_index(e.group());
            entries.push(EmojiEntry {
                id,
                glyph,
                shortcode,
                shortcodes,
                name,
                name_lower: name.to_ascii_lowercase(),
                aliases: Vec::new(),
            });
            by_glyph.insert(glyph, id);
            groups[grp].push(id);
        }

        for &(glyph, alias_list) in ALIASES {
            if let Some(id) = resolve_glyph(&by_glyph, glyph) {
                let entry = &mut entries[id as usize];
                for &a in alias_list {
                    if !entry.aliases.contains(&a) {
                        entry.aliases.push(a);
                    }
                }
            }
        }

        let mut pop_seen = HashSet::new();
        for &glyph in POPULAR_GLYPHS {
            if let Some(id) = resolve_glyph(&by_glyph, glyph) && pop_seen.insert(id) {
                groups[0].push(id);
            }
        }

        EmojiCatalog { entries, by_glyph, groups }
    })
}

fn resolve_glyph(by_glyph: &HashMap<&'static str, u16>, glyph: &str) -> Option<u16> {
    if let Some(&id) = by_glyph.get(glyph) {
        return Some(id);
    }
    emojis::get(glyph).and_then(|e| by_glyph.get(e.as_str()).copied())
}

impl EmojiCatalog {
    fn cell(&self, id: u16) -> EmojiCell {
        let e = &self.entries[id as usize];
        EmojiCell { id: e.id, glyph: e.glyph, shortcode: e.shortcode, name: e.name }
    }

    fn has_prefix_match(&self, q: &str) -> bool {
        if q.is_empty() {
            return false;
        }
        self.entries.iter().any(|e| {
            e.shortcodes.iter().any(|s| s.starts_with(q))
                || e.aliases.iter().any(|a| a.starts_with(q))
        })
    }

    fn exact_match(&self, q: &str, mru: &[u16]) -> Option<u16> {
        let mut best: Option<(u8, usize, u16)> = None;
        for e in &self.entries {
            let tier = if e.shortcodes.contains(&q) {
                0
            } else if e.aliases.contains(&q) {
                1
            } else {
                continue;
            };
            let rank = (tier, mru_pos(mru, e.id), e.id);
            if best.is_none_or(|b| rank < b) {
                best = Some(rank);
            }
        }
        best.map(|(_, _, id)| id)
    }

    fn search(&self, q: &str, mru: &[u16]) -> Vec<u16> {
        let mut scored: Vec<(u8, usize, u16)> = Vec::new();
        for e in &self.entries {
            let tier = if e.shortcodes.contains(&q) {
                0
            } else if e.shortcodes.iter().any(|s| s.starts_with(q)) {
                1
            } else if e.aliases.contains(&q) {
                2
            } else if e.aliases.iter().any(|a| a.starts_with(q)) {
                3
            } else if name_word_prefix(&e.name_lower, q) {
                4
            } else if e.shortcodes.iter().any(|s| s.contains(q)) || e.name_lower.contains(q) {
                5
            } else {
                continue;
            };
            scored.push((tier, mru_pos(mru, e.id), e.id));
        }
        scored.sort_unstable();
        scored.into_iter().map(|(_, _, id)| id).collect()
    }
}

fn name_word_prefix(name_lower: &str, q: &str) -> bool {
    name_lower.starts_with(q)
        || name_lower.split(|c: char| !c.is_ascii_alphanumeric()).any(|w| w.starts_with(q))
}

fn mru_pos(mru: &[u16], id: u16) -> usize {
    mru.iter().position(|&x| x == id).unwrap_or(usize::MAX)
}

fn load_mru_ids(path: Option<&std::path::Path>, cat: &EmojiCatalog) -> Vec<u16> {
    let raw = match path {
        Some(p) => suyan_core::load_emoji_mru_from(p),
        None => suyan_core::load_emoji_mru(),
    };
    let mut out = Vec::with_capacity(MAX_MRU);
    for g in raw {
        if let Some(id) = resolve_glyph(&cat.by_glyph, &g) && !out.contains(&id) {
            out.push(id);
            if out.len() >= MAX_MRU {
                break;
            }
        }
    }
    out
}

fn save_mru_ids(path: Option<&std::path::Path>, ids: &[u16], cat: &EmojiCatalog) {
    let glyphs: Vec<String> = ids.iter().map(|&id| cat.entries[id as usize].glyph.to_owned()).collect();
    let _ = match path {
        Some(p) => suyan_core::save_emoji_mru_to(p, &glyphs),
        None => suyan_core::save_emoji_mru(&glyphs),
    };
}

fn global_mru() -> &'static Mutex<Vec<u16>> {
    GLOBAL_MRU.get_or_init(|| Mutex::new(load_mru_ids(None, catalog())))
}

pub enum EmojiAction {
    Stay,
    Commit(String),
    ToggleEnglish(String),
}

#[derive(Default)]
pub struct EmojiSession {
    active: bool,
    query: String,
    category: usize,
    page: usize,
    selected: usize,
    matches: Vec<u16>,
    // Isolated MRU storage for tests (None => shared global MRU persisted to home()).
    custom_mru: Option<(Option<PathBuf>, Vec<u16>)>,
}

impl EmojiSession {
    pub fn is_active(&self) -> bool {
        self.active
    }

    pub fn open(&mut self) {
        self.active = true;
        self.query.clear();
        self.category = 0;
        self.page = 0;
        self.selected = 0;
        self.refresh();
    }

    pub fn close(&mut self) {
        self.active = false;
        self.query.clear();
        self.page = 0;
        self.selected = 0;
        self.matches.clear();
    }

    pub fn preedit(&self) -> String {
        format!(":{}", self.query)
    }

    pub fn panel(&self) -> Option<EmojiPanel> {
        if !self.active {
            return None;
        }
        let cat = catalog();
        let total_matches = self.matches.len();
        let total_pages = total_matches.div_ceil(EMOJI_PAGE_SIZE).max(1);
        let page = self.page.min(total_pages - 1);
        let start = page * EMOJI_PAGE_SIZE;
        let end = (start + EMOJI_PAGE_SIZE).min(total_matches);
        let items: Vec<EmojiCell> = self.matches[start..end].iter().map(|&id| cat.cell(id)).collect();
        let selected = if items.is_empty() { 0 } else { self.selected.min(items.len() - 1) };
        Some(EmojiPanel {
            query: self.query.clone(),
            category: self.category,
            categories: EMOJI_CATEGORIES,
            page,
            total_pages,
            total_matches,
            selected,
            items,
        })
    }

    fn mru_snapshot(&self) -> Vec<u16> {
        if let Some((_, list)) = &self.custom_mru {
            return list.clone();
        }
        global_mru().lock().map(|g| g.clone()).unwrap_or_default()
    }

    fn record_mru(&mut self, id: u16) {
        let cat = catalog();
        if let Some((path, list)) = &mut self.custom_mru {
            list.retain(|&x| x != id);
            list.insert(0, id);
            list.truncate(MAX_MRU);
            if let Some(p) = path.as_deref() {
                save_mru_ids(Some(p), list, cat);
            }
            return;
        }
        if let Ok(mut list) = global_mru().lock() {
            list.retain(|&x| x != id);
            list.insert(0, id);
            list.truncate(MAX_MRU);
            save_mru_ids(None, &list, cat);
        }
    }

    fn refresh(&mut self) {
        let cat = catalog();
        let mru = self.mru_snapshot();
        if !self.query.is_empty() {
            self.matches = cat.search(&self.query, &mru);
        } else if self.category == 0 {
            let mut list = Vec::with_capacity(EMOJI_PAGE_SIZE.max(mru.len()));
            list.extend_from_slice(&mru);
            for &id in &cat.groups[0] {
                if !list.contains(&id) {
                    list.push(id);
                }
            }
            self.matches = list;
        } else {
            self.matches = cat.groups[self.category.min(9)].clone();
        }
        let total_pages = self.total_pages();
        if self.page >= total_pages {
            self.page = 0;
        }
        let page_len = self.page_len();
        self.selected = if page_len == 0 { 0 } else { self.selected.min(page_len - 1) };
    }

    fn total_pages(&self) -> usize {
        self.matches.len().div_ceil(EMOJI_PAGE_SIZE).max(1)
    }

    fn page_len(&self) -> usize {
        let start = self.page * EMOJI_PAGE_SIZE;
        self.matches.len().saturating_sub(start).min(EMOJI_PAGE_SIZE)
    }

    fn commit_id(&mut self, id: u16) -> EmojiAction {
        let glyph = catalog().entries[id as usize].glyph.to_owned();
        self.record_mru(id);
        self.close();
        EmojiAction::Commit(glyph)
    }

    fn pick_on_page(&mut self, idx: usize) -> EmojiAction {
        let global = self.page * EMOJI_PAGE_SIZE + idx;
        if let Some(&id) = self.matches.get(global) {
            self.commit_id(id)
        } else {
            EmojiAction::Stay
        }
    }

    fn push_query(&mut self, c: char) -> EmojiAction {
        if self.query.len() < MAX_QUERY_LEN {
            self.query.push(c.to_ascii_lowercase());
            self.page = 0;
            self.selected = 0;
            self.refresh();
        }
        EmojiAction::Stay
    }

    pub fn handle(&mut self, key: Key, mut punct: impl FnMut(char) -> String) -> EmojiAction {
        use Key::*;
        match key {
            Char(':') => {
                if self.query.is_empty() {
                    self.close();
                    return EmojiAction::Commit(punct(':'));
                }
                let mru = self.mru_snapshot();
                if let Some(id) = catalog().exact_match(&self.query, &mru) {
                    return self.commit_id(id);
                }
                let literal = format!(":{}:", self.query);
                self.close();
                EmojiAction::Commit(literal)
            }
            Esc => {
                self.close();
                EmojiAction::Commit(String::new())
            }
            Enter => {
                let literal = format!(":{}", self.query);
                self.close();
                EmojiAction::Commit(literal)
            }
            Shift => {
                let literal = format!(":{}", self.query);
                self.close();
                EmojiAction::ToggleEnglish(literal)
            }
            Back => {
                if self.query.pop().is_none() {
                    self.close();
                    return EmojiAction::Commit(String::new());
                }
                self.page = 0;
                self.selected = 0;
                self.refresh();
                EmojiAction::Stay
            }
            Space => {
                if self.page_len() > 0 {
                    self.pick_on_page(self.selected)
                } else {
                    let literal = format!(":{}", self.query);
                    self.close();
                    EmojiAction::Commit(literal)
                }
            }
            PickEmoji(id) => {
                if (id as usize) < catalog().entries.len() {
                    self.commit_id(id)
                } else {
                    EmojiAction::Stay
                }
            }
            EmojiTab(tab) => {
                self.query.clear();
                self.category = (tab as usize).min(EMOJI_CATEGORIES.len() - 1);
                self.page = 0;
                self.selected = 0;
                self.refresh();
                EmojiAction::Stay
            }
            NextTab => {
                self.query.clear();
                self.category = (self.category + 1) % EMOJI_CATEGORIES.len();
                self.page = 0;
                self.selected = 0;
                self.refresh();
                EmojiAction::Stay
            }
            PrevTab => {
                self.query.clear();
                self.category = (self.category + EMOJI_CATEGORIES.len() - 1) % EMOJI_CATEGORIES.len();
                self.page = 0;
                self.selected = 0;
                self.refresh();
                EmojiAction::Stay
            }
            Left | Right | Up | Down => {
                let total = self.matches.len();
                if total == 0 {
                    return EmojiAction::Stay;
                }
                let mut idx = (self.page * EMOJI_PAGE_SIZE + self.selected).min(total - 1);
                match key {
                    Left => idx = idx.saturating_sub(1),
                    Right => idx = (idx + 1).min(total - 1),
                    Up => {
                        if idx >= EMOJI_COLS {
                            idx -= EMOJI_COLS;
                        }
                    }
                    Down => {
                        if idx + EMOJI_COLS < total {
                            idx += EMOJI_COLS;
                        } else if idx / EMOJI_COLS < (total - 1) / EMOJI_COLS {
                            idx = total - 1;
                        }
                    }
                    _ => unreachable!(),
                }
                self.page = idx / EMOJI_PAGE_SIZE;
                self.selected = idx % EMOJI_PAGE_SIZE;
                EmojiAction::Stay
            }
            Home => {
                self.selected = 0;
                EmojiAction::Stay
            }
            End => {
                self.selected = self.page_len().saturating_sub(1);
                EmojiAction::Stay
            }
            Prev => {
                if self.page > 0 {
                    self.page -= 1;
                    self.selected = 0;
                }
                EmojiAction::Stay
            }
            Next | Char('=') => {
                if self.page + 1 < self.total_pages() {
                    self.page += 1;
                    self.selected = 0;
                }
                EmojiAction::Stay
            }
            Char('-') => {
                if self.query.is_empty() && self.page > 0 {
                    self.page -= 1;
                    self.selected = 0;
                    EmojiAction::Stay
                } else {
                    self.push_query('-')
                }
            }
            Char(c @ '1'..='9') => {
                let candidate = format!("{}{}", self.query, c);
                let allow_digit_query = if self.query.is_empty() {
                    catalog().has_prefix_match(&candidate)
                } else {
                    (self.query.starts_with('+')
                        || self.query.starts_with('-')
                        || self.query.chars().all(|ch| ch.is_ascii_digit()))
                        && catalog().has_prefix_match(&candidate)
                };
                if allow_digit_query {
                    self.push_query(c)
                } else {
                    self.pick_on_page((c as usize) - ('1' as usize))
                }
            }
            Char('0') => {
                if !self.query.is_empty() {
                    let candidate = format!("{}0", self.query);
                    if catalog().has_prefix_match(&candidate) {
                        return self.push_query('0');
                    }
                }
                EmojiAction::Stay
            }
            Char(c) if c.is_ascii_alphabetic() || matches!(c, '_' | '+') => self.push_query(c),
            Char(c) => {
                let mut text = format!(":{}", self.query);
                text.push_str(&punct(c));
                self.close();
                EmojiAction::Commit(text)
            }
            Numpad(c) => {
                let mut text = format!(":{}", self.query);
                text.push(c);
                self.close();
                EmojiAction::Commit(text)
            }
            _ => EmojiAction::Stay,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_session(path: Option<PathBuf>) -> EmojiSession {
        let initial = path.as_deref().map(|p| load_mru_ids(Some(p), catalog())).unwrap_or_default();
        EmojiSession {
            custom_mru: Some((path, initial)),
            ..Default::default()
        }
    }

    fn cn_punct(c: char) -> String {
        if c == ':' { "：".into() } else { c.to_string() }
    }

    fn ascii_punct(c: char) -> String {
        c.to_string()
    }

    fn feed_str(s: &mut EmojiSession, text: &str) -> EmojiAction {
        let mut last = EmojiAction::Stay;
        for c in text.chars() {
            last = s.handle(Key::Char(c), cn_punct);
        }
        last
    }

    #[test]
    fn catalog_aliases_and_popular_all_resolve() {
        let cat = catalog();
        assert!(cat.entries.len() > 1000);
        for &g in POPULAR_GLYPHS {
            assert!(resolve_glyph(&cat.by_glyph, g).is_some(), "missing popular glyph {g}");
        }
        for &(g, list) in ALIASES {
            assert!(resolve_glyph(&cat.by_glyph, g).is_some(), "missing alias glyph {g}");
            assert!(!list.is_empty());
        }
        assert_eq!(cat.groups[0].len(), POPULAR_GLYPHS.len());
        for g in 1..10 {
            assert!(!cat.groups[g].is_empty(), "empty category {g}");
        }
    }

    #[test]
    fn double_colon_commits_punct_and_closes() {
        let mut s = test_session(None);
        s.open();
        assert!(s.is_active());
        assert_eq!(s.preedit(), ":");
        assert_eq!(s.panel().unwrap().items.len(), EMOJI_PAGE_SIZE);

        match s.handle(Key::Char(':'), cn_punct) {
            EmojiAction::Commit(t) => assert_eq!(t, "："),
            _ => panic!("expected Commit"),
        }
        assert!(!s.is_active());

        s.open();
        match s.handle(Key::Char(':'), ascii_punct) {
            EmojiAction::Commit(t) => assert_eq!(t, ":"),
            _ => panic!("expected Commit"),
        }
        assert!(!s.is_active());
    }

    #[test]
    fn shortcode_and_pinyin_search_and_closing_colon() {
        let mut s = test_session(None);
        s.open();
        feed_str(&mut s, "smile");
        let p = s.panel().unwrap();
        assert_eq!(p.query, "smile");
        assert_eq!(p.items[0].shortcode, "smile");
        assert_eq!(p.items[0].glyph, "😄");

        // Closing colon commits exact shortcode
        match s.handle(Key::Char(':'), cn_punct) {
            EmojiAction::Commit(g) => assert_eq!(g, "😄"),
            _ => panic!("expected 😄"),
        }
        assert!(!s.is_active());

        // Chinese pinyin search & closing colon
        for (kw, expected) in [("xiao", "😀"), ("zan", "👍"), ("huo", "🔥"), ("aixin", "❤️"), ("ku", "😎")] {
            let mut s = test_session(None);
            s.open();
            feed_str(&mut s, kw);
            let p = s.panel().unwrap();
            assert!(!p.items.is_empty(), "no matches for :{kw}");
            assert!(p.items.iter().any(|c| c.glyph == expected), "expected {expected} for :{kw}");
            match s.handle(Key::Char(':'), cn_punct) {
                EmojiAction::Commit(g) => assert!(!g.starts_with(':'), "expected emoji for :{kw}:, got {g}"),
                _ => panic!("expected Commit for :{kw}:"),
            }
        }

        // Unknown closing colon commits literal without trapping
        s.open();
        feed_str(&mut s, "notarealemoji");
        assert!(s.panel().unwrap().items.is_empty());
        match s.handle(Key::Char(':'), cn_punct) {
            EmojiAction::Commit(t) => assert_eq!(t, ":notarealemoji:"),
            _ => panic!("expected literal"),
        }
    }

    #[test]
    fn numeric_shortcodes_and_digit_selection() {
        // :+1: -> 👍
        let mut s = test_session(None);
        s.open();
        match feed_str(&mut s, "+1:") {
            EmojiAction::Commit(g) => assert_eq!(g, "👍"),
            _ => panic!("expected 👍 for :+1:"),
        }

        // :-1: -> 👎
        s.open();
        match feed_str(&mut s, "-1:") {
            EmojiAction::Commit(g) => assert_eq!(g, "👎"),
            _ => panic!("expected 👎 for :-1:"),
        }

        // :100: -> 💯
        s.open();
        match feed_str(&mut s, "100:") {
            EmojiAction::Commit(g) => assert_eq!(g, "💯"),
            _ => panic!("expected 💯 for :100:"),
        }

        // :666: -> 🤙 (Chinese alias)
        s.open();
        match feed_str(&mut s, "666:") {
            EmojiAction::Commit(g) => assert_eq!(g, "🤙"),
            _ => panic!("expected 🤙 for :666:"),
        }

        // :e-mail: -> 📧 (hyphen inside query)
        s.open();
        match feed_str(&mut s, "e-mail:") {
            EmojiAction::Commit(g) => assert_eq!(g, "📧"),
            _ => panic!("expected 📧 for :e-mail:"),
        }

        // Non-numeric search mode: 1-9 picks candidate
        s.open();
        feed_str(&mut s, "smile");
        let second = s.panel().unwrap().items[1].glyph;
        match s.handle(Key::Char('2'), cn_punct) {
            EmojiAction::Commit(g) => assert_eq!(g, second),
            _ => panic!("expected 2nd candidate"),
        }
        assert!(!s.is_active());

        // Browse mode non-prefix digit ('4') picks 4th popular item
        s.open();
        let fourth = s.panel().unwrap().items[3].glyph;
        match s.handle(Key::Char('4'), cn_punct) {
            EmojiAction::Commit(g) => assert_eq!(g, fourth),
            _ => panic!("expected 4th browse item"),
        }
    }

    #[test]
    fn tabs_grid_navigation_and_paging() {
        let mut s = test_session(None);
        s.open();
        assert_eq!(s.panel().unwrap().category, 0);

        s.handle(Key::NextTab, cn_punct);
        assert_eq!(s.panel().unwrap().category, 1);
        s.handle(Key::PrevTab, cn_punct);
        assert_eq!(s.panel().unwrap().category, 0);
        s.handle(Key::PrevTab, cn_punct);
        assert_eq!(s.panel().unwrap().category, 9);
        s.handle(Key::EmojiTab(1), cn_punct);
        let p = s.panel().unwrap();
        assert_eq!(p.category, 1);
        assert!(p.total_pages > 1);

        // Grid moves: Right, Down, Up, Left
        s.handle(Key::Right, cn_punct);
        assert_eq!(s.panel().unwrap().selected, 1);
        s.handle(Key::Down, cn_punct);
        assert_eq!(s.panel().unwrap().selected, 1 + EMOJI_COLS);
        s.handle(Key::Up, cn_punct);
        assert_eq!(s.panel().unwrap().selected, 1);
        s.handle(Key::Left, cn_punct);
        assert_eq!(s.panel().unwrap().selected, 0);

        // Page wrap via Down from last row of page 0
        for _ in 0..5 {
            s.handle(Key::Down, cn_punct);
        }
        assert_eq!(s.panel().unwrap().page, 1);
        assert_eq!(s.panel().unwrap().selected, 0);

        // '-' on page > 0 turns back to page 0 without entering query
        s.handle(Key::Char('-'), cn_punct);
        let p = s.panel().unwrap();
        assert_eq!(p.page, 0);
        assert!(p.query.is_empty());

        // '=' turns forward to page 1, Prev turns back to 0
        s.handle(Key::Char('='), cn_punct);
        assert_eq!(s.panel().unwrap().page, 1);
        s.handle(Key::Prev, cn_punct);
        assert_eq!(s.panel().unwrap().page, 0);
    }

    #[test]
    fn empty_results_enter_esc_back_shift() {
        let mut s = test_session(None);
        s.open();
        feed_str(&mut s, "zzzznope");
        assert!(s.is_active());
        assert!(s.panel().unwrap().items.is_empty());

        // Enter commits literal ":zzzznope"
        match s.handle(Key::Enter, cn_punct) {
            EmojiAction::Commit(t) => assert_eq!(t, ":zzzznope"),
            _ => panic!("expected Commit"),
        }
        assert!(!s.is_active());

        // Esc cancels with empty commit
        s.open();
        feed_str(&mut s, "sm");
        match s.handle(Key::Esc, cn_punct) {
            EmojiAction::Commit(t) => assert!(t.is_empty()),
            _ => panic!("expected empty Commit"),
        }
        assert!(!s.is_active());

        // Back pops query then exits when empty
        s.open();
        feed_str(&mut s, "a");
        assert_eq!(s.preedit(), ":a");
        assert!(matches!(s.handle(Key::Back, cn_punct), EmojiAction::Stay));
        assert_eq!(s.preedit(), ":");
        assert!(matches!(s.handle(Key::Back, cn_punct), EmojiAction::Commit(t) if t.is_empty()));
        assert!(!s.is_active());

        // Shift toggles English and commits literal
        s.open();
        feed_str(&mut s, "abc");
        match s.handle(Key::Shift, cn_punct) {
            EmojiAction::ToggleEnglish(t) => assert_eq!(t, ":abc"),
            _ => panic!("expected ToggleEnglish"),
        }
        assert!(!s.is_active());
    }

    #[test]
    fn mru_ordering_and_persistence() {
        let dir = std::env::temp_dir().join(format!("suyan-mru-test-{}", std::process::id()));
        let path = dir.join("emoji_mru.json");
        let _ = std::fs::remove_file(&path);

        let mut s = test_session(Some(path.clone()));
        s.open();
        // Pick rocket 🚀 then pizza 🍕
        let rocket_id = resolve_glyph(&catalog().by_glyph, "🚀").unwrap();
        let pizza_id = resolve_glyph(&catalog().by_glyph, "🍕").unwrap();
        match s.handle(Key::PickEmoji(rocket_id), cn_punct) {
            EmojiAction::Commit(g) => assert_eq!(g, "🚀"),
            _ => panic!("expected 🚀"),
        }
        s.open();
        match s.handle(Key::PickEmoji(pizza_id), cn_punct) {
            EmojiAction::Commit(g) => assert_eq!(g, "🍕"),
            _ => panic!("expected 🍕"),
        }

        // Reload fresh session from persisted file: 🍕 must be #0, 🚀 #1
        let mut s2 = test_session(Some(path.clone()));
        s2.open();
        let items = s2.panel().unwrap().items;
        assert_eq!(items[0].glyph, "🍕");
        assert_eq!(items[1].glyph, "🚀");

        // Corrupt JSON file must be tolerated gracefully (falls back to curated popular emojis)
        std::fs::write(&path, b"{not valid json").unwrap();
        let mut s3 = test_session(Some(path.clone()));
        s3.open();
        assert_eq!(s3.panel().unwrap().items.len(), EMOJI_PAGE_SIZE);

        let _ = std::fs::remove_dir_all(&dir);
    }
}
