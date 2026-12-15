use suyan_engine::*;
use suyan_core::*;
use std::{fs,collections::HashMap,time::{Instant,Duration},sync::mpsc};
use async_channel::Sender;
pub enum Display {Show(Frame,Option<EmojiPanel>,Settings,Anchor),Hide,Quit}
struct Entry{session:Session,app:String,touched:Instant,reload_pending:bool}
pub fn start(ui:Sender<Display>)->anyhow::Result<()>{
    let mut e=Engine::open()?;
    let modes=home().join("modes.json");
    let mut saved:HashMap<String,bool>=fs::read(&modes).ok().and_then(|b|serde_json::from_slice(&b).ok()).unwrap_or_default();
    let (tx,rx)=mpsc::sync_channel::<(Request,mpsc::SyncSender<Frame>)>(16);
    for _ in 0..4 {
        let tx=tx.clone();
        std::thread::spawn(move||{
            let _=ipc::serve(|r|{
                let wait=ipc::broker_timeout(&r.action);
                let (reply,recv)=mpsc::sync_channel(1);
                if tx.try_send((r,reply)).is_err(){return Frame::default();}
                recv.recv_timeout(wait).unwrap_or_default()
            });
        });
    }
    drop(tx);
    let mut sessions:HashMap<u64,Entry>=HashMap::new();
    let mut pool=vec![e.session(false)?];let mut shown=0;
    let mut dirty=false;
    let mut last_maint=Instant::now();
    loop{
        let (r,reply)=match rx.recv_timeout(Duration::from_secs(1)){
            Ok(pair)=>pair,
            Err(mpsc::RecvTimeoutError::Disconnected)=>anyhow::bail!("Pipe closed"),
            Err(_)=>{
                if dirty {persist(&saved);dirty=false;}
                sessions.retain(|i,s|*i==shown||s.touched.elapsed()<Duration::from_secs(600));
                last_maint=Instant::now();
                continue
            }
        };
        if last_maint.elapsed()>=Duration::from_secs(30) {
            sessions.retain(|i,s|*i==shown||s.touched.elapsed()<Duration::from_secs(600));
            if dirty {persist(&saved);dirty=false;}
            last_maint=Instant::now();
        }
        let mut f=Frame{eaten:true,..Default::default()};
        let id=r.session;
        match r.action {
            Action::Ping=>{}
            Action::Shutdown=>{persist(&saved);let _=reply.send(f);break;}
            Action::Reload=>{
                e.reload();pool.clear();
                if !e.settings.remember{saved.clear();dirty=true;}
                for entry in sessions.values_mut(){
                    entry.reload_pending = !entry.session.frame.preedit.is_empty();
                    if !entry.reload_pending {entry.session=e.session(entry.session.frame.english)?;}
                }
                if sessions.is_empty() {pool.push(e.session(false)?);}
            }
            Action::Focus(app)=>{
                let english=e.settings.remember&&saved.get(&app).copied().unwrap_or(false);
                f.english=english;
                let mut session=if let Some(cached)=pool.pop(){cached}else{e.session(false)?};
                session.reset(english);sessions.insert(id,Entry{session,app,touched:Instant::now(),reload_pending:false});
                if shown!=0&&shown!=id{let _=ui.try_send(Display::Hide);shown=0;}
            }
            Action::Blur|Action::Hide=>{
                if shown==id{shown=0;let _=ui.try_send(Display::Hide);}
                if matches!(r.action,Action::Blur) && let Some(mut entry)=sessions.remove(&id) && !entry.reload_pending && pool.len()<6{entry.session.reset(false);pool.push(entry.session);}
            }
            Action::Input(k)=>{
                let Some(entry)=sessions.get_mut(&id) else {continue};
                // Never replace a live preedit. Switch before the first key of the next one.
                if entry.reload_pending && entry.session.frame.preedit.is_empty() {
                    entry.session = e.session(entry.session.frame.english)?;
                    entry.reload_pending = false;
                }
                entry.touched=Instant::now();
                let switch=matches!(k,Key::Shift);
                crate::perf::mark("input",r.serial);
                f=entry.session.input(k);
                crate::perf::mark("engine",r.serial);
                entry.session.frame.serial=r.serial;
                if shown==id && f.choices.is_empty() && !f.emoji {shown=0;let _=ui.try_send(Display::Hide);}
                if switch&&e.settings.remember{
                    saved.insert(entry.app.clone(),f.english);dirty=true;
                }
            }
            Action::Show(a)=>{
                let Some(entry)=sessions.get(&id) else{continue};
                if !entry.session.frame.choices.is_empty() || entry.session.frame.emoji {
                    shown=id;
                    crate::perf::mark("queue",entry.session.frame.serial);
                    let _=ui.try_send(Display::Show(entry.session.frame.clone(),entry.session.emoji_panel(),e.settings.clone(),a));
                }
            }
        }
        f.serial=r.serial;
        let _=reply.send(f);
    }
    let _=ui.try_send(Display::Quit);
    Ok(())
}
fn persist(map:&HashMap<String,bool>){
    let temp=home().join("modes.tmp");
    if let Ok(b)=serde_json::to_vec(map) && fs::write(&temp,b).is_ok(){let _=fs::rename(temp,home().join("modes.json"));}
}

