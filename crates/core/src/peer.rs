use windows::{core::*,Win32::{Foundation::*,System::{LibraryLoader::*,Pipes::GetNamedPipeServerProcessId,Threading::*}}};
use std::{path::PathBuf,sync::OnceLock};

// Only send keystrokes to the copy of the server installed beside this module.
struct Expected {
    utf16_ascii_lower: Option<Vec<u16>>,
    lower: String,
}
fn expected()->Option<Expected>{
    let mut module=HMODULE::default();
    let mut buf=[0u16;32768];
    unsafe{
        GetModuleHandleExW(GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS|GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,PCWSTR(expected as *const () as _),&mut module).ok()?;
        let n=GetModuleFileNameW(Some(module),&mut buf) as usize;
        if n==0||n>=buf.len(){return None}
        let path=PathBuf::from(String::from_utf16_lossy(&buf[..n]));
        let lower=path.with_file_name("suyan-server.exe").to_string_lossy().to_lowercase();
        let utf16_ascii_lower=lower.is_ascii().then(||lower.bytes().map(u16::from).collect());
        Some(Expected{utf16_ascii_lower,lower})
    }
}
pub fn verify(pipe:HANDLE)->bool{
    static EXPECT:OnceLock<Option<Expected>>=OnceLock::new();
    let Some(expected)=EXPECT.get_or_init(expected) else{return false};
    unsafe{
        let mut pid=0;
        if GetNamedPipeServerProcessId(pipe,&mut pid).is_err(){return false}
        let Ok(proc)=OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION,false,pid) else{return false};
        let mut path=[0u16;1024];
        let mut len=path.len() as u32;
        let status=QueryFullProcessImageNameW(proc,PROCESS_NAME_WIN32,PWSTR(path.as_mut_ptr()),&mut len);
        let _=CloseHandle(proc);
        if status.is_err(){return false}
        let slice=&path[..len as usize];
        if let Some(exp)=&expected.utf16_ascii_lower {
            if slice.len()==exp.len() && slice.iter().all(|&u|u<128) {
                return slice.iter().zip(exp).all(|(&a,&b)|(a as u8).to_ascii_lowercase() as u16==b);
            }
        }
        String::from_utf16_lossy(slice).to_lowercase()==expected.lower
    }
}
