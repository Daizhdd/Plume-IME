use super::*;
use windows::{core::*,Win32::{Foundation::*,Storage::FileSystem::*,System::{IO::*,Pipes::*,RemoteDesktop::ProcessIdToSessionId,Threading::*}}};
use std::sync::OnceLock;
const LIMIT:usize=32768;
fn name()->&'static HSTRING{
    static NAME:OnceLock<HSTRING>=OnceLock::new();
    NAME.get_or_init(||{
        let mut sid=0;
        unsafe{let _=ProcessIdToSessionId(std::process::id(),&mut sid);}
        HSTRING::from(format!(r"\\.\pipe\SuyanIME-89d31d3e-v1-{sid}"))
    })
}
struct Owned(HANDLE);
impl Drop for Owned{fn drop(&mut self){unsafe{let _=CloseHandle(self.0);}}}
pub fn timeout_ms(action:&Action)->u32{
    match action {
        Action::Reload=>5000,
        Action::Focus(_)=>500,
        _=>80,
    }
}
pub fn broker_timeout(action:&Action)->std::time::Duration{
    std::time::Duration::from_millis(match action {
        Action::Reload=>5000,
        Action::Focus(_)=>600,
        _=>100,
    })
}
fn encode(v:&impl Serialize)->Option<Vec<u8>> {
    let mut bytes=Vec::with_capacity(128);
    bytes.extend_from_slice(&[1,0,0,0]);
    serde_json::to_writer(&mut bytes,v).ok()?;
    let n=u16::try_from(bytes.len()).ok()?;
    bytes[2..4].copy_from_slice(&n.to_le_bytes());
    (bytes.len()<=LIMIT).then_some(bytes)
}
fn decode<T:serde::de::DeserializeOwned>(b:&[u8])->Option<T>{
    if b.len()<4||b[..2]!=[1,0]||u16::from_le_bytes([b[2],b[3]]) as usize!=b.len(){return None;}
    serde_json::from_slice(&b[4..]).ok()
}
pub fn call(req:&Request)->Option<Frame>{
    let packet=encode(req)?;
    let mut reply=[0u8;LIMIT];
    unsafe {
        let open=||CreateFileW(name(),GENERIC_READ.0|GENERIC_WRITE.0,FILE_SHARE_NONE,None,OPEN_EXISTING,
            FILE_FLAG_OVERLAPPED|SECURITY_SQOS_PRESENT|SECURITY_IDENTIFICATION,None);
        let pipe=Owned(open().or_else(|e|{
            if e.code()!=ERROR_PIPE_BUSY.to_hresult(){return Err(e)}
            let _=WaitNamedPipeW(name(),15);open()
        }).inspect_err(|e|{if std::env::var_os("SUYAN_DIAG").is_some(){eprintln!("pipe open {:?}",e.code());}}).ok()?);
        if !crate::peer::verify(pipe.0){return None}
        SetNamedPipeHandleState(pipe.0,Some(&PIPE_READMODE_MESSAGE),None,None).ok()?;
        let event=Owned(CreateEventW(None,true,false,None).ok()?);
        let mut ov=OVERLAPPED{hEvent:event.0,..Default::default()};
        let mut n=0;
        let res=TransactNamedPipe(pipe.0,Some(packet.as_ptr().cast()),packet.len() as u32,
            Some(reply.as_mut_ptr().cast()),LIMIT as u32,&mut n,Some(&mut ov));
        if let Err(e)=res {
            if e.code()!=ERROR_IO_PENDING.to_hresult(){return None;}
            let limit=timeout_ms(&req.action);
            if GetOverlappedResultEx(pipe.0,&ov,&mut n,limit,false).is_err(){
                if std::env::var_os("SUYAN_DIAG").is_some(){eprintln!("pipe timeout {limit}");} let _=CancelIoEx(pipe.0,Some(&ov));
                let _=GetOverlappedResult(pipe.0,&ov,&mut n,true);
                return None
            }
        }
        let f:Frame=decode(reply.get(..n as usize)?)?;
        (f.serial==req.serial).then_some(f)
    }
}
pub fn control(action:Action)->bool{ call(&Request{session:0,serial:0,action}).is_some_and(|f|f.eaten) }

pub fn serve(mut process:impl FnMut(Request)->Frame)->Result<()> {
    unsafe {
        loop {
            let handle=CreateNamedPipeW(name(),PIPE_ACCESS_DUPLEX,
                PIPE_TYPE_MESSAGE|PIPE_READMODE_MESSAGE|PIPE_WAIT|PIPE_REJECT_REMOTE_CLIENTS,8,LIMIT as u32,LIMIT as u32,10,None);
            if handle.is_invalid(){return Err(Error::from_thread())}
            let p=Owned(handle);
            if let Err(e)=ConnectNamedPipe(p.0,None){
                if e.code()!=ERROR_PIPE_CONNECTED.to_hresult(){continue;}
            }
            let mut buf=[0u8;LIMIT];let mut n=0;let mut pid=0;
            if ReadFile(p.0,Some(&mut buf),Some(&mut n),None).is_ok()
                && GetNamedPipeClientProcessId(p.0,&mut pid).is_ok()
                && let Some(req)=decode::<Request>(&buf[..n as usize])
                && (if req.session==0 {matches!(req.action,Action::Ping|Action::Reload|Action::Shutdown)} else {req.session>>32==pid as u64})
                && let Some(out)=encode(&process(req)){
                    let _=WriteFile(p.0,Some(&out),Some(&mut n),None);
                    let _=FlushFileBuffers(p.0);
                }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn rejects_partial_and_incompatible_messages(){
        let mut b=encode(&Frame{commit:"你好".into(),..Frame::default()}).unwrap();
        assert_eq!(decode::<Frame>(&b).unwrap().commit,"你好");
        assert!(decode::<Frame>(&b[0..b.len()-1]).is_none());
        b[0]=2;assert!(decode::<Frame>(&b).is_none());
    }
    #[test] fn timeout_budgets_cover_focus_and_reload(){
        assert_eq!(timeout_ms(&Action::Reload), 5000);
        assert!(timeout_ms(&Action::Focus("app".into())) >= 500);
        assert_eq!(timeout_ms(&Action::Input(Key::Char('a'))), 80);
        assert!(broker_timeout(&Action::Focus("app".into())) >= std::time::Duration::from_millis(timeout_ms(&Action::Focus("app".into())) as u64));
        assert!(broker_timeout(&Action::Reload) >= std::time::Duration::from_millis(timeout_ms(&Action::Reload) as u64));
    }
}

