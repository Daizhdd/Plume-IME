use serde::{Deserialize, Serialize};
use std::{path::PathBuf,fs,io};
pub mod dictionaries;
pub mod ipc;mod peer;

pub fn parse_phrase(line: &str) -> Option<(&str, &str)> {
    let (code, text) = line.trim_start_matches('\u{feff}').trim().split_once(char::is_whitespace)?;
    let text = text.trim();
    (code.len() <= 180 && code.bytes().all(|b| b.is_ascii_alphabetic())
        && !text.is_empty() && text.len() < 512).then_some((code, text))
}

pub fn home() -> PathBuf {
    std::env::var_os("SUYAN_HOME").map(PathBuf::from).unwrap_or_else(||
        PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default()).join("SuyanIME"))
}
pub fn beside(file:&str)->PathBuf {std::env::current_exe().unwrap_or_default().with_file_name(file)}
#[derive(Clone, Debug, Default, Serialize,Deserialize,PartialEq,Eq)]
pub enum Theme {#[default] System,Light,Dark}
#[derive(Clone, Debug, Serialize,Deserialize)]
#[serde(default)]
pub struct Settings {
    pub remember: bool, pub chinese_punctuation:bool,pub fuzzy:bool, pub learning:bool,
    pub page:usize,pub font:u8,pub theme:Theme,
    pub fuzzy_retroflex:bool, pub fuzzy_nasals:bool, pub fuzzy_n_l:bool
}
impl Default for Settings {
    fn default()->Self{Self{remember:true,chinese_punctuation:true,fuzzy:false,learning:true,page:5,font:16,theme:Theme::System,
        fuzzy_retroflex:true, fuzzy_nasals:true, fuzzy_n_l:true}}
}
impl Settings {
    // Old settings with just fuzzy=true enable all three groups.
    pub fn fuzzy_mask(&self) -> u8 {
        if !self.fuzzy { return 0; }
        u8::from(self.fuzzy_retroflex) | (u8::from(self.fuzzy_nasals)<<1) | (u8::from(self.fuzzy_n_l)<<2)
    }
    pub fn load()->Self {
        let mut r:Self=fs::read_to_string(home().join("settings.toml")).ok().and_then(|s|toml::from_str(&s).ok()).unwrap_or_default();
        r.font=r.font.clamp(14,22);r.page=r.page.clamp(5,9);r
    }
    pub fn save(&self)->io::Result<()>{
        fs::create_dir_all(home())?;
        fs::write(home().join("settings.tmp"),toml::to_string(self).map_err(io::Error::other)?)?;
        fs::rename(home().join("settings.tmp"),home().join("settings.toml"))
    }
}
#[derive(Clone,Debug,Default,Serialize,Deserialize)]
pub struct Frame {
    pub eaten:bool,pub commit:String,pub preedit:String,pub caret:i32,
    pub choices:Vec<String>,pub selected:usize,pub page:usize,pub more:bool,pub english:bool,
    #[serde(default)] pub wide:bool,
    pub serial:u32
}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub enum Key {
    Char(char),Back,Delete,Enter,Space,Esc,Left,Right,Home,End,Up,Down,Next,Prev,Pick(usize),
    Shift,Width,Punctuation,
    // Literal half-width numeric separator or keypad arithmetic operator.
    Numpad(char)
}
#[derive(Clone,Copy,Default,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct Anchor {pub owner:i64,pub sink:i64,pub left:i32,pub top:i32,pub bottom:i32}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub enum Action {
    Focus(String),Input(Key),Show(Anchor),Hide,Blur,Reload,Ping,Shutdown
}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct Request{pub session:u64,pub serial:u32,pub action:Action}
pub const CLICK:u32=0x8000+0x521;

#[derive(Default)]
pub struct ShiftTap(bool);
impl ShiftTap {
    pub fn down(&mut self, shift:bool, other:bool, repeat:bool) {
        if !shift || other {self.0=false;} else if !repeat {self.0=true;}
    }
    pub fn release(&mut self)->bool{std::mem::take(&mut self.0)}
    pub fn pending(&self)->bool{self.0}
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn shifted_shortcut_is_not_a_tap(){
        let mut tap=ShiftTap::default();
        tap.down(true,false,false);tap.down(false,true,false);tap.down(true,false,true);
        assert!(!tap.release());tap.down(true,true,false);assert!(!tap.release());
        tap.down(true,false,false);assert!(tap.release());assert!(!tap.release());
    }
}

