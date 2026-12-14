#![windows_subsystem="windows"]
use gpui::{prelude::*,*};
use suyan::*;
use suyan_core::{Key as K,*};
use suyan_engine::*;
struct Pad{focus:FocusHandle,text:String,s:Session,cfg:Settings}
impl Pad{
    fn press(&mut self,k:K,cx:&mut Context<Self>){
        let f=self.s.input(k.clone());
        if f.eaten{self.text.push_str(&f.commit)}else{match k{K::Char(c)=>self.text.push(c),K::Back=>{self.text.pop();},K::Space=>self.text.push(' '),K::Enter=>self.text.push('\n'),_=>{}}}
        cx.notify();
    }
}
impl Render for Pad{
    fn render(&mut self,w:&mut Window,cx:&mut Context<Self>)->impl IntoElement{
        let c=palette(w,&self.cfg);
        let f=&self.s.frame;
        let parent=cx.weak_entity();
        let mut panel=div().flex().flex_col().size_full().bg(rgb(c.base)).p(px(24.)).gap(px(16.)).text_color(rgb(c.fg)).font_family(FAMILY)
            .track_focus(&self.focus).on_key_down(cx.listener(|v,e:&KeyDownEvent,_,cx|{
                let key=&e.keystroke;
                if key.modifiers.control||key.modifiers.alt||key.modifiers.platform{return}
                let k=match key.key.as_str(){
                    "space"=>K::Space,"enter"=>K::Enter,"backspace"=>K::Back,"escape"=>K::Esc,"delete"=>K::Delete,
                    "left"=>K::Left,"right"=>K::Right,"up"=>K::Up,"down"=>K::Down,"pageup"=>K::Prev,"pagedown"=>K::Next,
                    _ if key.key.len()==1=>K::Char(key.key_char.as_deref().unwrap_or(&key.key).chars().next().unwrap_or(' ')),_=>return
                };v.press(k,cx);
            }))
            .child(div().flex().justify_between().text_size(px(13.)).text_color(rgb(c.dim)).child("拼音试打").child(div().id("reset").cursor_pointer().text_color(rgb(c.accent)).child("清空").on_click(cx.listener(|v,_,_,cx|{v.text.clear();v.press(K::Esc,cx);}))))
            .child(div().h(px(130.)).rounded(px(8.)).bg(rgb(c.panel)).p(px(16.)).border_1().border_color(rgb(c.border)).overflow_hidden().text_size(px(18.))
                .child(if self.text.is_empty()&&f.preedit.is_empty(){div().text_color(rgb(c.dim)).child("直接输入拼音，例如 nihao")}else{div().child(format!("{}{}│",self.text,f.preedit))}));
        if !f.choices.is_empty(){
            panel=panel.child(div().flex().child(candidates(f,self.cfg.font as f32,c,move|i,_,cx|{let _=parent.update(cx,|v,cx|v.press(K::Pick(i),cx));})));
        }
        panel.child(div().flex_1()).child(div().text_size(px(12.)).text_color(rgb(c.dim)).child("空格选词     数字选词     ↑ ↓ 切换     回车保留原文     Esc 取消"))
    }
}
fn main(){
    // A diagnostic session must never contend with the live user database.
    let temp=home().join("playground");
    let mut cfg=Settings::load();cfg.learning=false;
    unsafe{std::env::set_var("SUYAN_HOME",temp);}
    let mut engine=Engine::open().expect("Rime data");
    engine.settings=cfg.clone();
    let s=engine.session(false).unwrap();
    desktop("lyshen拼音 · 试打",680.,320.,move|w,cx|{
        let focus=cx.focus_handle();focus.focus(w,cx);
        cx.new(|_|Pad{focus,text:String::new(),s,cfg})
    });
}
