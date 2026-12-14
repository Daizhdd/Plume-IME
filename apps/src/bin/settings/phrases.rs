use std::fs;
use suyan_core::home;
use windows::{
    Win32::{Foundation::*, System::LibraryLoader::GetModuleHandleW, UI::WindowsAndMessaging::*},
    core::{HSTRING, PCWSTR},
};
pub fn icon(h: HWND) {
    unsafe {
        if let Ok(module) = GetModuleHandleW(None)
            && let Ok(icon) = LoadIconW(Some(module.into()), PCWSTR(1 as _))
        {
            for size in [0, 1] {
                SendMessageW(h, WM_SETICON, Some(WPARAM(size)), Some(LPARAM(icon.0 as _)));
            }
        }
    }
}
pub fn edit(h: HWND) -> anyhow::Result<bool> {
    let path = home().join("phrases.tsv");
    let text = if path.try_exists()? {
        fs::read_to_string(&path)?
    } else {
        String::new()
    };
    anyhow::ensure!(
        text.encode_utf16().count() < 30000 && !text.contains('\0'),
        "请使用文本编辑器编辑大型短语文件"
    );
    let text = text.trim_start_matches('\u{feff}').replace("\r\n", "\n");
    let legacy =
        "# 每行一个短语，编码与内容用 Tab 分隔。保存后点击设置里的「重新加载」。\n# dz\t我的常用地址\n";
    let mut value = text.strip_prefix(legacy).unwrap_or(&text).replace('\n', "\r\n");
    let result = unsafe {
        DialogBoxParamW(
            Some(GetModuleHandleW(None)?.into()),
            PCWSTR(101 as _),
            Some(h),
            Some(proc),
            LPARAM(&mut value as *mut String as isize),
        )
    };
    anyhow::ensure!(result >= 0, "无法打开短语编辑器");
    if result != 1 {
        return Ok(false);
    }
    fs::create_dir_all(home())?;
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, value)?;
    fs::rename(tmp, path)?;
    Ok(true)
}
unsafe extern "system" fn proc(h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> isize {
    unsafe {
        if msg == WM_INITDIALOG {
            SetWindowLongPtrW(h, GWLP_USERDATA, l.0);
            if SetDlgItemTextW(h, 102, &HSTRING::from((*(l.0 as *const String)).as_str())).is_err() {
                let _ = EndDialog(h, -1);
            }
            return 1;
        }
        if msg == WM_COMMAND {
            match w.0 & 0xffff {
                1 => {
                    let mut buf = vec![0u16; 32769];
                    let n = GetDlgItemTextW(h, 102, &mut buf) as usize;
                    let mut out = String::new();
                    for line in String::from_utf16_lossy(&buf[..n]).lines() {
                        let line = line.trim();
                        if line.is_empty() || line.starts_with('#') {
                            out.push_str(line)
                        } else if let Some((key, text)) = suyan_core::parse_phrase(line) {
                            out.push_str(&format!("{key}\t{text}"));
                        } else {
                            MessageBoxW(
                                Some(h),
                                windows::core::w!("请检查每行的字母简码与短语，使用空格或 Tab 分隔。"),
                                windows::core::w!("格式错误"),
                                MB_OK,
                            );
                            return 1;
                        }
                        out.push_str("\r\n");
                    }
                    *(GetWindowLongPtrW(h, GWLP_USERDATA) as *mut String) = out;
                    let _ = EndDialog(h, 1);
                    return 1;
                }
                2 => {
                    let _ = EndDialog(h, 0);
                    return 1;
                }
                _ => {}
            }
        }
        0
    }
}
