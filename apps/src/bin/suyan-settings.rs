#![windows_subsystem="windows"]
use gpui::{prelude::*,*};
use suyan::*;
use suyan_core::*;
use std::{fs,path::PathBuf,process::Command,os::windows::process::CommandExt};

struct Preferences{cfg:Settings,note:String,busy:bool,details:bool}
fn transfer(path:PathBuf,import:bool)->anyhow::Result<String>{
    use std::time::Duration;
    let dir=home().join("rime");fs::create_dir_all(&dir)?;
    if import{
        let file=fs::read_to_string(&path)?;
        anyhow::ensure!(file.starts_with("# Rime user dictionary export"),"请选择从 lyshen拼音导出的用户词库");
    }
    let restart=ipc::control(suyan_core::Action::Shutdown);
    if restart{
        for _ in 0..40{std::thread::sleep(Duration::from_millis(50));if !ipc::control(suyan_core::Action::Ping){break;}}
        std::thread::sleep(Duration::from_millis(350));
    }
    let result=(||{
        let run=|arg:&str,p:&std::path::Path|Command::new(beside("rime_dict_manager.exe")).creation_flags(0x08000000)
            .current_dir(&dir).args([arg,"rime_ice"]).arg(p).output();
        if import && dir.join("rime_ice.userdb").exists(){
            anyhow::ensure!(run("-e",&home().join("before-import.tsv"))?.status.success(),"无法备份原词库");
        }
        let status=run(if import{"-i"}else{"-e"},&path)?;
        anyhow::ensure!(status.status.success(),"词库暂时不可用，请结束试打后再试");
        Ok(if import{"已合并用户词库"}else{"已导出用户词库"}.to_owned())
    })();
    if restart{let _=Command::new(beside("suyan-server.exe")).spawn();}
    result
}
impl Preferences {
    fn run(&mut self,index:usize,cx:&mut Context<Self>){
        if self.busy{return}
        self.note.clear();
        let c=&mut self.cfg;
        match index{
            0=>c.remember=!c.remember,1=>c.chinese_punctuation=!c.chinese_punctuation,
            2=>{self.details=!self.details;cx.notify();return;}
            3=>c.page=if c.page==9{5}else{c.page+1},
            12=>{
                c.fuzzy=!c.fuzzy;
                if c.fuzzy && c.fuzzy_mask()==0 {
                    c.fuzzy_retroflex=true;c.fuzzy_nasals=true;c.fuzzy_n_l=true;
                }
            }
            13..=15=>{
                match index {
                    13=>c.fuzzy_retroflex=!c.fuzzy_retroflex,
                    14=>c.fuzzy_nasals=!c.fuzzy_nasals,
                    _=>c.fuzzy_n_l=!c.fuzzy_n_l,
                }
                c.fuzzy=c.fuzzy_retroflex || c.fuzzy_nasals || c.fuzzy_n_l;
            }
            4=>c.font=match c.font{14=>16,16=>18,18=>20,_=>14},
            5=>c.theme=match c.theme{Theme::System=>Theme::Light,Theme::Light=>Theme::Dark,Theme::Dark=>Theme::System},
            6=>c.learning=!c.learning,
            7=>{
                let p=home().join("phrases.tsv");
                let _=fs::create_dir_all(home());
                if !p.exists(){let _=fs::write(&p,"# 每行一个短语，编码与内容用 Tab 分隔。保存后点击设置里的「重新加载」。\r\n# dz\t我的常用地址\r\n");}
                if Command::new("notepad.exe").arg(p).spawn().is_err(){self.note="无法打开记事本".into();}
                cx.notify();return
            }
            8|9=>{
                let import=index==8;
                let load=import.then(||cx.prompt_for_paths(PathPromptOptions{files:true,directories:false,multiple:false,prompt:Some("导入词库".into())}));
                let save=(!import).then(||cx.prompt_for_new_path(&home(),Some("lyshen拼音用户词库.tsv")));
                self.busy=true;self.note="等待选择文件".into();cx.notify();
                cx.spawn(async move|this,cx|{
                    let file=if let Some(load)=load{load.await.ok().and_then(Result::ok).flatten().and_then(|mut p|p.pop())}else{save.unwrap().await.ok().and_then(Result::ok).flatten()};
                    let text=if let Some(path)=file{
                        cx.background_executor().spawn(async move{transfer(path,import).unwrap_or_else(|e|e.to_string())}).await
                    }else{String::new()};
                    let _=this.update(cx,|s,cx|{s.busy=false;s.note=text;cx.notify();});
                }).detach();return;
            }
            10=>*c=Settings::default(),_=>{}
        }
        if c.save().is_err(){self.note="设置保存失败".to_owned();}
        else{let live=ipc::control(suyan_core::Action::Reload);self.note=if live{"已应用"}else{"已保存"}.into();}
        cx.notify();
    }
}
fn toggle(c:Colors,on:bool)->Div{
    div().w(px(35.)).h(px(19.)).rounded(px(10.)).p(px(3.)).bg(rgb(if on{c.accent}else{c.dim}))
        .flex().when(on,|b|b.justify_end()).child(div().size(px(13.)).rounded_full().bg(rgb(c.panel)))
}
impl Render for Preferences{
    fn render(&mut self,w:&mut Window,cx:&mut Context<Self>)->impl IntoElement{
        let c=palette(w,&self.cfg);let cfg=&self.cfg;
        let mut panel=div().size_full().bg(rgb(c.base)).font_family(FAMILY).text_color(rgb(c.fg))
            .text_size(px(14.)).flex().flex_col().px(px(24.)).py(px(14.)).gap(px(8.));
        if self.details {
            let back=div().id("back").cursor_pointer().text_size(px(14.)).text_color(rgb(c.accent))
                .on_click(cx.listener(|s,_,_,cx|s.run(2,cx))).child("‹  返回设置");
            panel=panel.child(back).child(div().mt(px(10.)).text_size(px(20.)).child("模糊音"))
                .child(div().text_size(px(13.)).text_color(rgb(c.dim)).child("准确拼音优先，读音相近的词也会出现在候选栏。"));
            for (i,title,hint,on) in [
                (12,"启用模糊音","",cfg.fuzzy),
                (13,"平翘舌","z / zh      c / ch      s / sh",cfg.fuzzy_retroflex),
                (14,"前后鼻音","an / ang      en / eng      in / ing",cfg.fuzzy_nasals),
                (15,"鼻音和边音","n / l",cfg.fuzzy_n_l),
            ] {
                if i>12 && !cfg.fuzzy {continue;}
                let left=div().flex().flex_col().gap(px(4.)).child(title)
                    .when(!hint.is_empty(),|v|v.child(div().font_family("Segoe UI").text_size(px(13.)).text_color(rgb(c.dim)).child(hint)));
                panel=panel.child(div().id(("fuzzy",i)).mt(px(if i==12{12.}else{0.})).cursor_pointer()
                    .rounded(px(8.)).border_1().border_color(rgb(c.border)).bg(rgb(c.panel))
                    .hover(move|b|b.bg(rgb(c.hover))).flex().justify_between().items_center()
                    .px(px(14.)).py(px(14.)).child(left).child(toggle(c,on))
                    .on_click(cx.listener(move|s,_,_,cx|s.run(i,cx))));
            }
            return panel.child(div().mt(px(8.)).text_color(rgb(c.dim)).text_size(px(12.))
                .child(if self.note.is_empty(){"改动从下一次拼音输入起生效。".to_owned()}else{self.note.clone()}));
        }
        let labels=["按应用记住中英文","中文标点","模糊音","每页候选","文字大小","颜色","本地词频学习","自定义短语","导入用户词库","导出用户词库"];
        let values=[Some(cfg.remember),Some(cfg.chinese_punctuation),None,None,None,None,Some(cfg.learning),None,None,None];
        for (name,start,end) in [("输入    ·    Shift 切换中英文",0,3),("外观",3,6),("词库",6,10)]{
            panel=panel.child(div().mt(px(4.)).text_color(rgb(c.dim)).text_size(px(13.)).child(name));
            let mut group=div().flex().flex_col().bg(rgb(c.panel)).rounded(px(8.)).border_1().border_color(rgb(c.border)).overflow_hidden();
            for i in start..end{
                let mut line=div().id(("pref",i)).flex().flex_none().h(px(41.)).items_center().justify_between().px(px(14.))
                    .when(i>start,|e|e.border_t_1().border_color(rgb(c.border))).cursor_pointer().hover(move|b|b.bg(rgb(c.hover)))
                    .on_click(cx.listener(move|v,_,_,cx|v.run(i,cx))).child(labels[i]);
                if let Some(on)=values[i]{
                    line=line.child(toggle(c,on));
                }else{
                    let text=match i{2=>if cfg.fuzzy{format!("已开启 {} 组",cfg.fuzzy_mask().count_ones())}else{"关闭".to_owned()},3=>format!("{} 个",cfg.page),4=>format!("{} px",cfg.font),
                        5=>match cfg.theme{Theme::System=>"跟随系统",Theme::Light=>"浅色",Theme::Dark=>"深色"}.into(),7=>"编辑".into(),_=>String::new()};
                    line=line.child(div().text_color(rgb(c.dim)).child(format!("{text}   ›")));
                }
                group=group.child(line);
            }
            panel=panel.child(group);
        }
        let footer=div().flex().justify_between().mt(px(4.)).text_size(px(12.)).text_color(rgb(c.dim))
            .child(if self.note.is_empty(){concat!("lyshen拼音   ",env!("CARGO_PKG_VERSION")).to_owned()}else{self.note.clone()})
            .child(div().flex().gap(px(16.)).children([(11,"重新加载"),(10,"恢复默认设置")].map(|(i,l)|
                div().id(("action",i)).cursor_pointer().text_color(rgb(c.accent)).child(l).on_click(cx.listener(move|v,_,_,cx|v.run(i,cx))))));
        panel.child(footer)
    }
}
fn main(){desktop("lyshen拼音设置",440.,615.,|_,cx|cx.new(|_|Preferences{cfg:Settings::load(),note:String::new(),busy:false,details:false}));}


