use gpui::{prelude::*,*};
use suyan_core::*;
pub mod native;
pub mod broker;
pub mod perf;

pub const FAMILY:&str="Microsoft YaHei UI";
#[derive(Clone,Copy)]
pub struct Colors{pub base:u32,pub panel:u32,pub fg:u32,pub dim:u32,pub border:u32,pub active:u32,pub accent:u32,pub hover:u32}
pub fn palette(w:&Window,cfg:&Settings)->Colors{
    let dark=match cfg.theme{Theme::System=>matches!(w.appearance(),WindowAppearance::Dark|WindowAppearance::VibrantDark),Theme::Light=>false,Theme::Dark=>true};
    if dark {Colors{base:0x1e1e1e,panel:0x292929,fg:0xf5f5f5,dim:0xababab,border:0x404040,active:0x293f54,accent:0x8cc8ff,hover:0x393939}}
    else{Colors{base:0xf4f5f6,panel:0xfdfdfd,fg:0x191919,dim:0x676767,border:0xe3e3e3,active:0xe7f1fc,accent:0x0067c0,hover:0xeff0f1}}
}
pub fn candidates(f:&Frame,sz:f32,c:Colors,click:impl Fn(usize,&mut Window,&mut App)+Clone+'static)->Div {
    let mut line=div().flex().items_center().gap(px(2.)).p(px(4.)).bg(rgb(c.panel))
        .border_1().border_color(rgb(c.border)).rounded(px(8.)).font_family(FAMILY).text_size(px(sz));
    for (i,text) in f.choices.iter().enumerate(){
        let selected=f.selected==i;
        let cb=click.clone();
        line=line.child(div().id(("word",i)).flex().items_center().gap(px(5.)).px(px(8.))
            .h(px(sz+14.)).rounded(px(5.)).cursor_pointer()
            .when(selected,|b|b.bg(rgb(c.active)))
            .when(!selected,|b|b.hover(move |b|b.bg(rgb(c.hover))))
            .child(div().font_family("Segoe UI").text_size(px(12.)).text_color(rgb(if selected{c.accent}else{c.dim})).child((i+1).to_string()))
            .child(div().text_color(rgb(c.fg)).whitespace_nowrap().child(text.clone()))
            .on_mouse_down(MouseButton::Left,move|_,w,cx|cb(i,w,cx)));
    }
    line
}
pub fn desktop<V:Render+'static>(name:&'static str,width:f32,height:f32,make:impl FnOnce(&mut Window,&mut App)->Entity<V>+'static){
    gpui_platform::application().run(move|cx|{
        cx.on_window_closed(|cx,_|cx.quit()).detach();
        let bounds=Bounds::centered(None,size(px(width),px(height)),cx);
        cx.open_window(WindowOptions{window_bounds:Some(WindowBounds::Windowed(bounds)),titlebar:Some(TitlebarOptions{title:Some(name.into()),..Default::default()}),is_resizable:false,..Default::default()},make).detach_and_log_err(cx);
        cx.activate(true);
    });
}

