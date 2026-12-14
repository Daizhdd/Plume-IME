use std::{ffi::{CStr,CString,c_char},collections::HashMap,fs,rc::Rc};
use suyan_core::*;
use anyhow::{Result,ensure};

unsafe extern "C" {
    fn sy_start(shared:*const c_char,user:*const c_char);
    fn sy_stop();
    fn sy_new(fuzzy:i32,learn:i32)->usize;
    fn sy_free(id:usize);
    fn sy_key(id:usize,k:i32)->i32;
    fn sy_raw(id:usize)->*const c_char;
    fn sy_clear(id:usize);
    fn sy_set_input(id:usize,input:*const c_char)->i32;
    fn sy_pick(id:usize,n:i32)->i32;
    fn sy_snapshot(id:usize,start:i32,count:i32,out:*mut std::ffi::c_void,cb:extern "C" fn(*mut std::ffi::c_void,i32,*const c_char,i32));
}
unsafe fn string(p:*const c_char)->String {
    if p.is_null(){String::new()}else{unsafe{CStr::from_ptr(p)}.to_string_lossy().into_owned()}
}
extern "C" fn receive(ptr:*mut std::ffi::c_void,kind:i32,p:*const c_char,caret:i32){
    let f=unsafe{&mut *ptr.cast::<Frame>()};let s=unsafe{string(p)};
    match kind {
        0=>f.commit=s,
        1=>{f.caret=s.get(..caret as usize).unwrap_or(&s).encode_utf16().count() as i32; f.preedit=s;}
        _=>f.choices.push(s)
    }
}
struct Runtime;
impl Drop for Runtime{fn drop(&mut self){unsafe{sy_stop()}}}
pub struct Engine {rt:Rc<Runtime>,pub settings:Settings,words:Rc<HashMap<String,String>>}
impl Engine{
    pub fn open()->Result<Self>{
        static STARTED:std::sync::OnceLock<()>=std::sync::OnceLock::new();
        let root=std::env::var_os("SUYAN_DATA").map(std::path::PathBuf::from).unwrap_or_else(||beside("data"));
        ensure!(root.join("build/suyan.prism.bin").is_file(),"Missing suyan dictionary: {}",root.display());
        let user=home().join("rime");fs::create_dir_all(&user)?;
        let shared=CString::new(root.to_string_lossy().as_bytes())?;
        let user=CString::new(user.to_string_lossy().as_bytes())?;
        ensure!(STARTED.set(()).is_ok(),"Rime already initialized");
        unsafe{sy_start(shared.as_ptr(),user.as_ptr())};
        let mut r=Self{rt:Rc::new(Runtime),settings:Settings::load(),words:Rc::default()};
        r.reload();Ok(r)
    }
    pub fn reload(&mut self){
        self.settings=Settings::load();
        let mut words=HashMap::new();
        for line in include_str!("../../../resources/technical.tsv").lines().chain(
            fs::read_to_string(home().join("phrases.tsv")).unwrap_or_default().lines()){
            if !line.starts_with('#') && let Some((a,b))=line.trim().split_once('\t')
                && !b.is_empty()&&b.len()<512 && a.bytes().all(|c|c.is_ascii_alphabetic()){
                words.insert(a.to_string(),b.to_string());
            }
        }
        self.words=Rc::new(words);
    }
    pub fn session(&self,english:bool)->Result<Session>{
        let cfg=&self.settings;let id=unsafe{sy_new(cfg.fuzzy_mask().into(),cfg.learning.into())};
        ensure!(id!=0,"Rime could not load suyan.schema");
        // Ask an separate, unmodified session for the best strict spelling.
        // Only the main session owns the candidate selection and learns from it.
        let exact = if cfg.fuzzy_mask()!=0 {unsafe{sy_new(0,cfg.learning.into())}} else {0};
        if cfg.fuzzy_mask()!=0 && exact==0 {
            unsafe{sy_free(id)};
            anyhow::bail!("Unable to load the exact spelling schema");
        }
        Ok(Session{_rt:self.rt.clone(),id,exact,promoted:0,words:self.words.clone(),page_size:cfg.page,english,punct_default:cfg.chinese_punctuation,wide:false,
            chinese:cfg.chinese_punctuation,frame:Frame{english,..Default::default()},override_word:false,digit:false,quote:[false;2]})
    }
}
pub struct Session {
    _rt:Rc<Runtime>, id:usize, exact:usize, promoted:usize, page_size:usize, words:Rc<HashMap<String,String>>,
    punct_default:bool, english:bool,wide:bool,chinese:bool,override_word:bool,digit:bool,quote:[bool;2],pub frame:Frame
}
impl Drop for Session{fn drop(&mut self){unsafe{
    sy_free(self.id);
    if self.exact!=0 {sy_free(self.exact);}
}}}
impl Session{
    pub fn reset(&mut self,english:bool){self.english=english;self.chinese=self.punct_default;self.wide=false;self.digit=false;self.quote=[false;2];self.frame=self.finish(String::new());}
    pub fn raw(&self)->String{unsafe{string(sy_raw(self.id))}}
    fn exact_rank(&self,raw:&str,f:&Frame)->usize {
        if self.exact==0 || self.override_word || f.choices.len()<2 ||
            !raw.bytes().any(|c| b"aeiouv".contains(&c)) || !raw.bytes().all(|c|c.is_ascii_lowercase() || c==b'\'') ||
            !f.preedit.is_ascii() {return 0;}
        let Ok(input)=CString::new(raw) else {return 0;};
        let mut strict=Frame::default();
        unsafe {
            if sy_set_input(self.exact,input.as_ptr())==0 {return 0;}
            sy_snapshot(self.exact,0,1,std::ptr::from_mut(&mut strict).cast(),receive);
        }
        let Some(best)=strict.choices.first() else {return 0;};
        // A short exact prefix must not displace a whole fuzzy word or sentence.
        if best.chars().count()<f.choices[0].chars().count() {return 0;}
        f.choices.iter().position(|c|c==best).unwrap_or(0)
    }
    fn snapshot(&mut self,page:usize,sel:usize)->Frame{
        let mut f=Frame{english:self.english,eaten:true,page,selected:sel,..Default::default()};
        let raw=self.raw();
        let word=self.words.get(&raw);
        if page==0 {self.override_word=word.is_some();}
        let start=(page*self.page_size).saturating_sub(usize::from(self.override_word));
        unsafe{sy_snapshot(self.id,start as i32,self.page_size as i32+1,std::ptr::from_mut(&mut f).cast(),receive)}
        if page==0 && let Some(w)=word{if f.choices.first()==Some(w){self.override_word=false;}else{f.choices.insert(0,w.clone());}}
        f.more=f.choices.len()>self.page_size;
        f.choices.truncate(self.page_size);
        self.promoted = if page==0 {self.exact_rank(&raw,&f)} else {0};
        if self.promoted>0 {f.choices[..=self.promoted].rotate_right(1);}
        f.selected=f.selected.min(f.choices.len().saturating_sub(1));
        f
    }
    fn choose(&mut self,k:usize)->Frame{
        if k>=self.frame.choices.len(){return self.frame.clone();}
        // Convert the visual position back to the engine index on every selection path.
        let original=if k==0 {self.promoted} else if k<=self.promoted {k-1} else {k};
        let pos=self.frame.page*self.page_size+original;
        if self.override_word && pos==0 {return self.finish(self.frame.choices[0].clone());}
        unsafe{sy_pick(self.id,(pos-usize::from(self.override_word)) as i32);}
        self.snapshot(0,0)
    }
    fn finish(&mut self,text:String)->Frame{
        unsafe{sy_clear(self.id)};
        Frame{eaten:true,english:self.english,commit:text,..Default::default()}
    }
    fn punct(&mut self,c:char)->String{
        if self.chinese {
            let s=match c {
                '.'|':' if self.digit=>return c.to_string(),'.'=>"。",','=>"，",'!'=>"！",'?'=>"？",';'=>"；",':'=>"：",
                '('=>"（",')'=>"）",'['=>"【",']'=>"】",'\\'=>"、",'<'=>"《",'>'=>"》",
                '^'=>"……",'_'=>"——",'$'=>"￥",'~'=>"～",
                '"'|'\''=>{let i=usize::from(c=='\'');self.quote[i]=!self.quote[i];
                    match (i,self.quote[i]){(0,true)=>"“",(0,false)=>"”",(_,true)=>"‘",_=>"’"}}
                _=>""
            };if !s.is_empty(){return s.to_owned();}
        }
        if self.wide && c.is_ascii_graphic(){return char::from_u32(c as u32+0xfee0).unwrap_or(c).to_string()}
        c.to_string()
    }
    pub fn input(&mut self,key:Key)->Frame{
        use Key::*;
        self.frame.commit.clear();
        let active=!self.frame.preedit.is_empty();
        let (p,s)=(self.frame.page,self.frame.selected);
        let pass=||Frame::default();
        let f=match key{
            Shift=>{let raw=self.raw();self.english=!self.english;self.finish(raw)}
            _ if self.english=>pass(),
            Width|Punctuation=>{if matches!(key,Width){self.wide=!self.wide}else{self.chinese=!self.chinese} self.frame.clone()}
            Esc if active=>self.finish(String::new()),
            Enter if active=>self.finish(self.raw()),
            Space if active=>if self.frame.choices.is_empty(){self.finish(self.raw())}else{self.choose(s)},
            Space if self.wide=>self.finish("　".into()),
            Pick(k) if active=>self.choose(k),
            Char('1'..='9') if active=>{let Char(c)=key else{unreachable!()};self.choose(c as usize-49)}
            Next|Char('=') if active=>if self.frame.more{self.snapshot(p+1,0)}else{self.frame.clone()},
            Prev|Char('-') if active=>self.snapshot(p.saturating_sub(1),0),
            Up if active=>if s==0&&p>0{self.snapshot(p-1,self.page_size-1)}else{self.snapshot(p,s.saturating_sub(1))},
            Down if active=>if s+1>=self.frame.choices.len()&&self.frame.more{self.snapshot(p+1,0)}else{self.snapshot(p,s+1)},
            Char(c) if c.is_ascii_alphabetic()||(active&&c=='\'')=>{
                if self.raw().len()>=180 {self.frame.clone()}else{
                    let eaten=unsafe{sy_key(self.id,c as i32)}!=0;
                    let mut f=self.snapshot(0,0);f.eaten=eaten||!f.commit.is_empty()||!f.preedit.is_empty();f
                }
            }
            // Keep old, already loaded clients on their native idle-digit path.
            Char('0'..='9') if !active && !self.wide => pass(),
            Char(c) | Numpad(c)=>{
                let suffix=if matches!(key,Numpad(_)){c.to_string()}else{self.punct(c)};
                let mut text=String::new();
                if active{
                    let selected=self.choose(s);text=selected.commit;
                    if text.is_empty(){text=self.raw();}
                    else if !selected.preedit.is_empty(){text.push_str(&selected.preedit);}
                }
                text.push_str(&suffix);self.finish(text)
            }
            Back|Left|Right|Home|End|Delete if active=>{
                let code=match key{Back=>0xff08,Left=>0xff51,Right=>0xff53,Home=>0xff50,End=>0xff57,_=>0xffff};
                unsafe{sy_key(self.id,code);}self.snapshot(0,0)
            }
            _=>pass()
        };
        self.digit=matches!(key,Char('0'..='9'))&&!active;
        let mut f=f;f.english=self.english;
        if matches!(key,Width|Punctuation)&&!self.english{f.eaten=true;}
        self.frame=f.clone();f
    }
}


