use super::*;
use std::sync::atomic::{AtomicIsize,Ordering};
pub const CLASS:GUID=GUID::from_u128(0x31b6e4a0_d18b_4be2_b733_5184ee1d1023);
const PROFILE:GUID=GUID::from_u128(0x172278d3_0255_4478_83f5_4784389d1fd4);
const KEY:&str=r"SOFTWARE\Classes\CLSID\{31B6E4A0-D18B-4BE2-B733-5184EE1D1023}";
const LANG:u16=0x804;
static MODULE:AtomicIsize=AtomicIsize::new(0);
pub fn module()->HMODULE{HMODULE(MODULE.load(Ordering::Relaxed) as _)}
fn path()->PathBuf{
    let mut b=[0u16;32768];
    let n=unsafe{GetModuleFileNameW(Some(module()),&mut b)};
    PathBuf::from(String::from_utf16_lossy(&b[..n as usize]))
}
pub fn launch(file:&str){
    let exe=path().with_file_name(file);
    if exe.is_absolute() && exe.is_file(){let _=std::process::Command::new(&exe).current_dir(exe.parent().unwrap()).spawn();}
}
#[unsafe(no_mangle)]
unsafe extern "system" fn DllMain(h:HMODULE,reason:u32,_:*mut c_void)->BOOL{
    if reason==1{MODULE.store(h.0 as isize,Ordering::Relaxed);}
    true.into()
}
// Callback windows and asynchronous edit objects can outlive Deactivate.
#[unsafe(no_mangle)]
extern "system" fn DllCanUnloadNow()->HRESULT{S_FALSE}
#[implement(IClassFactory)]
struct Factory;
impl IClassFactory_Impl for Factory_Impl{
    fn CreateInstance(&self,outer:Ref<IUnknown>,iid:*const GUID,out:*mut *mut c_void)->Result<()>{
        if outer.as_ref().is_some(){return Err(CLASS_E_NOAGGREGATION.into())}
        if iid.is_null()||out.is_null(){return Err(E_POINTER.into())}
        let tip:ITfTextInputProcessorEx=Service{state:Rc::default()}.into();
        unsafe{tip.query(iid,out).ok()}
    }
    fn LockServer(&self,_:BOOL)->Result<()>{Ok(())}
}
#[unsafe(no_mangle)]
unsafe extern "system" fn DllGetClassObject(class:*const GUID,iid:*const GUID,out:*mut *mut c_void)->HRESULT{
    if class.is_null()||iid.is_null()||out.is_null(){return E_POINTER}
    *out=std::ptr::null_mut();
    if *class!=CLASS{return CLASS_E_CLASSNOTAVAILABLE}
    let f:IClassFactory=Factory.into();f.query(iid,out)
}
unsafe fn register(add:bool)->Result<()>{
    let profiles:ITfInputProcessorProfiles=CoCreateInstance(&CLSID_TF_InputProcessorProfiles,None,CLSCTX_INPROC_SERVER)?;
    let cats:ITfCategoryMgr=CoCreateInstance(&CLSID_TF_CategoryMgr,None,CLSCTX_INPROC_SERVER)?;
    let categories=[GUID_TFCAT_TIP_KEYBOARD,GUID_TFCAT_TIPCAP_UIELEMENTENABLED,GUID_TFCAT_TIPCAP_SYSTRAYSUPPORT,GUID_TFCAT_TIPCAP_IMMERSIVESUPPORT];
    if !add{
        for id in categories{let _=cats.UnregisterCategory(&CLASS,&id,&CLASS);}
        let _=profiles.RemoveLanguageProfile(&CLASS,LANG,&PROFILE);
        let _=profiles.Unregister(&CLASS);
        let status=RegDeleteTreeW(HKEY_LOCAL_MACHINE,&HSTRING::from(KEY));
        if status!=ERROR_FILE_NOT_FOUND{status.ok()?}
        return Ok(())
    }
    let dll=path().to_string_lossy().to_string();
    let mut key=HKEY::default();
    RegCreateKeyExW(HKEY_LOCAL_MACHINE,&HSTRING::from(format!(r"{}\InprocServer32",KEY)),None,None,REG_OPTION_NON_VOLATILE,KEY_WRITE,None,&mut key,None).ok()?;
    for (name,text) in [(PCWSTR::null(),dll.as_str()),(w!("ThreadingModel"),"Apartment")]{
        let bytes:Vec<u8>=text.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect();
        let r=RegSetValueExW(key,name,None,REG_SZ,Some(&bytes));
        if r.is_err(){let _=RegCloseKey(key);r.ok()?;}
    }
    let _=RegCloseKey(key);
    profiles.Register(&CLASS)?;
    // The Windows profile store also reads these as null-terminated strings.
    // HSTRING keeps a trailing zero outside the counted slice.
    let description = HSTRING::from("lyshen拼音");
    let icon_file = HSTRING::from(dll.as_str());
    profiles.AddLanguageProfile(&CLASS, LANG, &PROFILE, &description, &icon_file, 0)?;
    for id in categories{cats.RegisterCategory(&CLASS,&id,&CLASS)?;}
    profiles.EnableLanguageProfile(&CLASS,LANG,&PROFILE,true)
}
unsafe fn setup(add:bool)->HRESULT{
    let init=CoInitializeEx(None,COINIT_APARTMENTTHREADED);
    let result=register(add);
    if init.is_ok(){CoUninitialize();}
    result.into()
}
#[unsafe(no_mangle)]
unsafe extern "system" fn DllRegisterServer()->HRESULT{setup(true)}
#[unsafe(no_mangle)]
unsafe extern "system" fn DllUnregisterServer()->HRESULT{setup(false)}
