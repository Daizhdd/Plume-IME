use windows::{core::*,Win32::{Foundation::*,System::{LibraryLoader::*,Pipes::GetNamedPipeServerProcessId,Threading::*}}};
use std::{path::PathBuf,sync::OnceLock};

// Only send keystrokes to the copy of the server installed beside this module.
fn expected()->Option<String>{
    let mut module=HMODULE::default();
    let mut buf=[0u16;32768];
    unsafe{
        GetModuleHandleExW(GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS|GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,PCWSTR(expected as *const () as _),&mut module).ok()?;
        let n=GetModuleFileNameW(Some(module),&mut buf) as usize;
        if n==0||n>=buf.len(){return None}
        let path=PathBuf::from(String::from_utf16_lossy(&buf[..n]));
        Some(path.with_file_name("suyan-server.exe").to_string_lossy().to_lowercase())
    }
}
pub fn verify(pipe:HANDLE)->bool{
    static EXPECT:OnceLock<Option<String>>=OnceLock::new();
    let Some(expected)=EXPECT.get_or_init(expected) else{return false};
    unsafe{
        let mut pid=0;
        if GetNamedPipeServerProcessId(pipe,&mut pid).is_err(){return false}
        let Ok(proc)=OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION,false,pid) else{return false};
        let mut path=[0u16;1024];
        let mut len=path.len() as u32;
        let status=QueryFullProcessImageNameW(proc,PROCESS_NAME_WIN32,PWSTR(path.as_mut_ptr()),&mut len);
        let _=CloseHandle(proc);
        status.is_ok() && &String::from_utf16_lossy(&path[..len as usize]).to_lowercase()==expected
    }
}
