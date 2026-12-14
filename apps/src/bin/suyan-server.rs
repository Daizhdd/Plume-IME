#![windows_subsystem = "windows"]
use gpui::{prelude::*, *};
use suyan::{broker::Display, *};
use suyan_core::*;
use windows::{
    Win32::{
        Foundation::{ERROR_ALREADY_EXISTS, GetLastError},
        System::Threading::CreateMutexW,
    },
    core::w,
};
struct Popup {
    f: Frame,
    emoji: Option<EmojiPanel>,
    cfg: Settings,
    a: suyan_core::Anchor,
    width: f32,
    visible: bool,
    placed: Option<(suyan_core::Anchor, i32, i32)>,
}
impl Render for Popup {
    fn render(&mut self, w: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let a = self.a;
        let seq = self.f.serial;
        let c = palette(w, &self.cfg);
        if std::env::var_os("SUYAN_DEBUG_WINDOW").is_some() {
            eprintln!("drawing {} {:?}", self.f.choices.len(), w.viewport_size());
        }
        if let Some(panel) = &self.emoji {
            emoji_panel(
                panel,
                c,
                move |id, _, _| native::pick_emoji(a, id, seq),
                move |cmd, _, _| native::emoji_cmd(a, cmd, seq),
            )
        } else {
            candidates(
                &self.f,
                self.cfg.font as f32,
                c,
                move |i, _, _| native::choose(a, i, seq),
            )
        }
    }
}

// Elevated installers can start a process whose pipe cannot be opened by a
// normal editor. Refuse that instance before it takes the session mutex.
// A normal TSF host starts the server on demand when no instance exists.
fn elevated() -> windows::core::Result<bool> {
    use windows::Win32::{
        Foundation::{CloseHandle, HANDLE},
        Security::{
            GetTokenInformation, TOKEN_ELEVATION_TYPE, TOKEN_QUERY, TokenElevationType,
            TokenElevationTypeFull,
        },
        System::Threading::{GetCurrentProcess, OpenProcessToken},
    };
    unsafe {
        let mut token = HANDLE::default();
        OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token)?;
        let mut kind = TOKEN_ELEVATION_TYPE::default();
        let mut len = 0;
        let result = GetTokenInformation(
            token,
            TokenElevationType,
            Some(std::ptr::from_mut(&mut kind).cast()),
            std::mem::size_of_val(&kind) as u32,
            &mut len,
        );
        let _ = CloseHandle(token);
        result?;
        Ok(kind == TokenElevationTypeFull)
    }
}
fn main() {
    if std::env::args().nth(1).as_deref() == Some("--stop") {
        ipc::control(suyan_core::Action::Shutdown);
        return;
    }
    if elevated().unwrap_or(true) {
        return;
    }
    let Ok(_mutex) = (unsafe { CreateMutexW(None, false, w!("Local\\SuyanIME.Server.1")) }) else {
        return;
    };
    if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
        return;
    }
    let (tx, rx) = async_channel::unbounded();
    let worker = std::thread::spawn(move || {
        if broker::start(tx.clone()).is_err() {
            let _ = tx.try_send(Display::Quit);
        }
    });
    gpui_platform::application().run(move |cx| {
        let opening = cx.open_window(
            WindowOptions {
                titlebar: None,
                kind: WindowKind::PopUp,
                focus: false,
                show: false,
                is_resizable: false,
                is_minimizable: false,
                ..Default::default()
            },
            |w, cx| {
                native::init(native::handle(w));
                cx.new(|_| Popup {
                    f: Frame::default(),
                    emoji: None,
                    cfg: Settings::default(),
                    a: suyan_core::Anchor::default(),
                    width: 0.,
                    visible: false,
                    placed: None,
                })
            },
        );
        cx.spawn(async move |cx| {
            let Ok(window) = opening.await else {
                cx.update(|cx| cx.quit());
                return;
            };
            while let Ok(mut display) = rx.recv().await {
                while let Ok(next) = rx.try_recv() {
                    display = next;
                }
                if matches!(display, Display::Quit) {
                    cx.update(|cx| cx.quit());
                    break;
                }
                let change = cx.update(|cx| {
                    window.update(cx, |v, w, cx| {
                        let hwnd = native::handle(w);
                        match display {
                            Display::Show(f, emoji, cfg, a) => {
                                let is_emoji = emoji.is_some();
                                let (width, height, text_changed) = if is_emoji {
                                    (EMOJI_PANEL_WIDTH, EMOJI_PANEL_HEIGHT, v.emoji != emoji)
                                } else {
                                    let sz = cfg.font as f32;
                                    let text_changed = v.emoji.is_some()
                                        || v.f.choices != f.choices
                                        || v.cfg.font != cfg.font
                                        || v.width == 0.;
                                    let width = if text_changed {
                                        10. + f.choices
                                            .iter()
                                            .map(|t| {
                                                let run = TextRun {
                                                    len: t.len(),
                                                    font: font(FAMILY),
                                                    color: rgb(0).into(),
                                                    background_color: None,
                                                    underline: None,
                                                    strikethrough: None,
                                                };
                                                let line = w.text_system().layout_line(
                                                    t.clone(),
                                                    px(sz),
                                                    &[run],
                                                    None,
                                                );
                                                f32::from(line.width).ceil() + 30.
                                            })
                                            .sum::<f32>()
                                    } else {
                                        v.width
                                    };
                                    (width, sz + 24., text_changed)
                                };
                                let key = (a, width.ceil() as i32, height.ceil() as i32);
                                let place_needed = !v.visible || v.placed != Some(key);
                                let visual_changed = text_changed
                                    || !v.visible
                                    || v.emoji != emoji
                                    || v.f.selected != f.selected
                                    || v.f.serial != f.serial
                                    || v.cfg.theme != cfg.theme
                                    || v.a != a;
                                v.f = f;
                                v.emoji = emoji;
                                v.a = a;
                                v.cfg = cfg;
                                v.width = if is_emoji { 0. } else { width };
                                v.visible = true;
                                v.placed = Some(key);
                                if place_needed {
                                    Some((hwnd, a, width, height))
                                } else {
                                    if visual_changed {
                                        cx.notify();
                                        w.refresh();
                                    }
                                    None
                                }
                            }
                            _ => {
                                if v.visible {
                                    native::hide(hwnd);
                                    v.visible = false;
                                    v.placed = None;
                                }
                                v.emoji = None;
                                None
                            }
                        }
                    })
                });
                if let Ok(Some((h, a, width, height))) = change {
                    let shown = native::place(h, a, width, height);
                    let _ = cx.update(|cx| {
                        window.update(cx, |v, w, cx| {
                            if shown {
                                w.refresh();
                                cx.notify();
                            } else {
                                v.visible = false;
                                v.placed = None;
                            }
                        })
                    });
                }
            }
        })
        .detach();
    });
    let _ = ipc::control(suyan_core::Action::Shutdown);
    let _ = worker.join();
}
