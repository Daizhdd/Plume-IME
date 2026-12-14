#![windows_subsystem = "windows"]
#![allow(unsafe_op_in_unsafe_fn)]
// Local TSF integration test. All input is dispatched on this thread to our own RichEdit.
#[path = "host/acceptance.rs"]
mod acceptance;
use std::time::{Duration, Instant};
use windows::{
    Win32::{
        Foundation::*,
        System::{Com::*, LibraryLoader::*},
        UI::{Input::KeyboardAndMouse::*, TextServices::*, WindowsAndMessaging::*},
    },
    core::*,
};
const CLASS: GUID = GUID::from_u128(0x31b6e4a0_d18b_4be2_b733_5184ee1d1023);
const PROFILE: GUID = GUID::from_u128(0x172278d3_0255_4478_83f5_4784389d1fd4);
unsafe fn pump(ms: u64) {
    let end = Instant::now() + Duration::from_millis(ms);
    while Instant::now() < end {
        let mut m = MSG::default();
        while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() {
            let _ = TranslateMessage(&m);
            DispatchMessageW(&m);
        }
        std::thread::sleep(Duration::from_millis(2));
    }
}
unsafe fn contents(h: HWND) -> String {
    let mut b = [0; 512];
    let n = GetWindowTextW(h, &mut b);
    String::from_utf16_lossy(&b[..n as usize])
}
unsafe fn test(m: &ITfThreadMgr, profiles: &ITfInputProcessorProfileMgr) -> Result<bool> {
    let _rich = LoadLibraryW(w!("msftedit.dll"))?;
    let h = CreateWindowExW(
        WS_EX_APPWINDOW,
        w!("STATIC"),
        w!("Plume IME TSF verification"),
        WS_OVERLAPPEDWINDOW,
        120,
        140,
        540,
        180,
        None,
        None,
        None,
        None,
    )?;
    let input = CreateWindowExW(
        WS_EX_CLIENTEDGE,
        w!("RICHEDIT50W"),
        w!(""),
        WS_CHILD | WS_VISIBLE | WINDOW_STYLE(4),
        10,
        10,
        480,
        80,
        Some(h),
        None,
        None,
        None,
    )?;
    SendMessageW(
        input,
        WM_USER + 204,
        Some(WPARAM(65536)),
        Some(LPARAM(65536)),
    );
    let _ = ShowWindow(h, SW_SHOWNORMAL);
    let _ = ShowWindow(h, SW_SHOW);
    let _ = SetForegroundWindow(h);
    if std::env::args().any(|a| a == "--wait") {
        let start = Instant::now();
        while GetForegroundWindow() != h && start.elapsed().as_secs() < 50 {
            pump(60);
        }
    }
    let _ = SetFocus(Some(input));
    pump(150);
    let keys = m.cast::<ITfKeystrokeMgr>()?;
    let mut profile = TF_INPUTPROCESSORPROFILE::default();
    profiles.GetProfile(
        TF_PROFILETYPE_INPUTPROCESSOR,
        0x804,
        &CLASS,
        &PROFILE,
        HKL::default(),
        &mut profile,
    )?;
    println!("installed flags={:#x}", profile.dwFlags);
    profiles.ActivateProfile(
        TF_PROFILETYPE_INPUTPROCESSOR,
        0x804,
        &CLASS,
        &PROFILE,
        HKL::default(),
        TF_IPPMF_FORPROCESS | TF_IPPMF_DONTCARECURRENTINPUTLANGUAGE,
    )?;
    pump(1100);
    // Foreground activation can focus the top-level STATIC after the
    // RichEdit has been focused. Never test a key against the wrong sink.
    if GetForegroundWindow() == h && GetFocus() != input {
        let _ = SetFocus(Some(input));
        pump(180);
    }
    profiles.GetActiveProfile(&GUID_TFCAT_TIP_KEYBOARD, &mut profile)?;
    println!(
        "active={:?} tip={:?} key sink={:?} context={:?}",
        profile.guidProfile,
        profile.clsid,
        keys.GetForeground(),
        m.GetFocus().and_then(|d| d.GetTop())
    );
    if profile.guidProfile != PROFILE {
        return Ok(false);
    }
    println!(
        "focus={} foreground={} modifiers ctrl={} alt={} caps={} win={} shift={}",
        GetFocus() == input,
        GetForegroundWindow() == h,
        GetKeyState(17),
        GetKeyState(18),
        GetKeyState(20),
        GetKeyState(91),
        GetKeyState(16)
    );
    if GetForegroundWindow() != h || GetFocus() != input || keys.GetForeground()? != CLASS {
        return Err(Error::new(
            E_FAIL,
            "Host missing foreground focus, no keys sent",
        ));
    }
    let mut good = true;
    for (code, expected) in [
        ("NIHAO ", "你好"),
        ("NH ", "你好"),
        ("SHUJUKU1", "数据库"),
        ("APIJIEKOU ", "API接口"),
        ("HTTPQINGQIU1", "HTTP请求"),
        ("GITHUBCANGKU ", "GitHub仓库"),
        ("AIDAMOXING ", "AI大模型"),
        ("OPENSPEC ", "OpenSpec"),
        ("CARGOTEST ", "cargo test"),
        ("GITFENZHI1", "Git分支"),
        ("BEIJDX ", "北京大学"),
        ("WOJINTIANXIANGQUBEIJING ", "我今天想去北京"),
        ("ABC\r", "abc"),
        ("NI\x1b", ""),
    ] {
        SetWindowTextW(input, w!(""))?;
        pump(20);
        for k in code.as_bytes() {
            if GetForegroundWindow() != h || GetFocus() != input {
                return Err(Error::new(E_FAIL, "Host lost focus"));
            }
            let vk = *k as u32;
            let l = LPARAM((1 | (MapVirtualKeyW(vk, MAPVK_VK_TO_VSC) << 16)) as _);
            let w = WPARAM(vk as usize);
            let test = keys.TestKeyDown(w, l)?.as_bool();
            let eaten = test && keys.KeyDown(w, l)?.as_bool();
            if !eaten {
                SendMessageW(
                    input,
                    WM_CHAR,
                    Some(WPARAM(k.to_ascii_lowercase() as _)),
                    Some(l),
                );
            }
            let up = LPARAM(l.0 | 0xc0000000u32 as isize);
            if keys.TestKeyUp(w, up)?.as_bool() {
                let _ = keys.KeyUp(w, up)?;
            }
            pump(20);
            if !eaten {
                good = false;
                println!("test={test}, handled={eaten}, field={:?}", contents(input));
            }
        }
        let got = contents(input);
        println!("case {code:?} => {got:?}, matches={}", got == expected);
        good &= got == expected;
    }
    if std::env::args().any(|arg| arg == "--acceptance") {
        good &= acceptance::run(m, &keys, input)?;
    }
    DestroyWindow(h)?;
    Ok(good)
}
fn main() -> Result<()> {
    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
        let m: ITfThreadMgr = CoCreateInstance(&CLSID_TF_ThreadMgr, None, CLSCTX_INPROC_SERVER)?;
        let _ = m.Activate()?;
        let profiles: ITfInputProcessorProfileMgr =
            CoCreateInstance(&CLSID_TF_InputProcessorProfiles, None, CLSCTX_INPROC_SERVER)?;
        let mut old = TF_INPUTPROCESSORPROFILE::default();
        profiles.GetActiveProfile(&GUID_TFCAT_TIP_KEYBOARD, &mut old)?;
        let result = test(&m, &profiles);
        profiles.ActivateProfile(
            old.dwProfileType,
            old.langid,
            &old.clsid,
            &old.guidProfile,
            old.hkl,
            TF_IPPMF_FORPROCESS | TF_IPPMF_DONTCARECURRENTINPUTLANGUAGE,
        )?;
        m.Deactivate()?;
        drop((profiles, m));
        CoUninitialize();
        if !result? {
            return Err(Error::new(E_FAIL, "No confirmed Chinese commit"));
        }
        Ok(())
    }
}
