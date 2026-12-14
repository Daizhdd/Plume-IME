use super::*;
use windows::Win32::UI::Shell::{SetWindowSubclass,DefSubclassProc};
unsafe extern "system" fn messages(h:HWND,msg:u32,w:WPARAM,l:LPARAM,_:usize,data:usize)->LRESULT{
    let p=data as *mut Weak<State>;
    if msg==WM_NCDESTROY {drop(Box::from_raw(p));}
    else if msg==CLICK{
        if let Some(s)=(*p).upgrade() && s.current.borrow().serial==l.0 as u32
            && w.0<s.current.borrow().choices.len() && let Some(c)=s.context.borrow().clone(){
            s.key(&c,Key::Pick(w.0));
        }
        return LRESULT(0)
    }
    else if msg==PICK_EMOJI{
        if let Some(s)=(*p).upgrade() && s.current.borrow().serial==l.0 as u32
            && s.current.borrow().emoji && w.0<=u16::MAX as usize
            && let Some(c)=s.context.borrow().clone(){
            s.key(&c,Key::PickEmoji(w.0 as u16));
        }
        return LRESULT(0)
    }
    else if msg==EMOJI_CMD{
        if let Some(s)=(*p).upgrade() && s.current.borrow().serial==l.0 as u32
            && s.current.borrow().emoji && let Some(c)=s.context.borrow().clone(){
            let key=match w.0 {
                0..16 => Some(Key::EmojiTab(w.0 as u8)),
                0x100 => Some(Key::Prev),
                0x101 => Some(Key::Next),
                _ => None,
            };
            if let Some(k)=key { s.key(&c,k); }
        }
        return LRESULT(0)
    }
    DefSubclassProc(h,msg,w,l)
}
pub unsafe fn install(s:&Rc<State>,manager:&ITfThreadMgr){
    if let Ok(h)=CreateWindowExW(WINDOW_EX_STYLE(0),w!("STATIC"),w!("SuyanIME"),WINDOW_STYLE(0),0,0,0,0,Some(HWND_MESSAGE),None,None,None){
        let p=Box::into_raw(Box::new(Rc::downgrade(s)));
        if SetWindowSubclass(h,Some(messages),1,p as usize).as_bool(){
            for msg in [CLICK, PICK_EMOJI, EMOJI_CMD] {
                let _=ChangeWindowMessageFilterEx(h, msg, MSGFLT_ALLOW, None);
            }
            s.sink.set(h);
        }
        else{drop(Box::from_raw(p));let _=DestroyWindow(h);}
    }
    if let Ok(items)=manager.cast::<ITfLangBarItemMgr>(){
        let b:ITfLangBarItemButton=Button(Rc::downgrade(s)).into();
        if let Ok(item)=b.cast::<ITfLangBarItem>() && items.AddItem(&item).is_ok(){s.button.replace(Some(item));}
    }
}
#[implement(ITfLangBarItemButton,ITfSource)]
struct Button(Weak<State>);
impl Button_Impl{
    fn state(&self)->Result<Rc<State>>{self.0.upgrade().ok_or(E_FAIL.into())}
    fn toggle(&self)->Result<()>{
        let state=self.state()?;
        let manager=state.manager.borrow().clone().ok_or(Error::from(E_FAIL))?;
        let c=unsafe{manager.GetFocus()?.GetTop()?};
        state.key(&c,Key::Shift);Ok(())
    }
}
impl ITfSource_Impl for Button_Impl{
    fn AdviseSink(&self,id:*const GUID,u:Ref<IUnknown>)->Result<u32>{
        if id.is_null()||unsafe{*id}!=ITfLangBarItemSink::IID{return Err(E_NOINTERFACE.into())}
        self.state()?.button_sink.replace(Some(u.ok()?.cast()?));Ok(1)
    }
    fn UnadviseSink(&self,_:u32)->Result<()>{self.state()?.button_sink.take();Ok(())}
}
impl ITfLangBarItem_Impl for Button_Impl{
    fn GetInfo(&self,p:*mut TF_LANGBARITEMINFO)->Result<()>{
        if p.is_null(){return Err(E_POINTER.into())}
        let mut info=TF_LANGBARITEMINFO{clsidService:CLASS,guidItem:GUID_LBI_INPUTMODE,dwStyle:TF_LBI_STYLE_BTN_BUTTON|TF_LBI_STYLE_SHOWNINTRAY,..Default::default()};
        for (t,c) in info.szDescription.iter_mut().zip("轻羽输入法".encode_utf16()){*t=c;}
        unsafe{*p=info;} Ok(())
    }
    fn GetStatus(&self)->Result<u32>{Ok(0)}
    fn Show(&self,_:BOOL)->Result<()>{Ok(())}
    fn GetTooltipString(&self)->Result<BSTR>{Ok(BSTR::from("轻羽输入法 · Shift 切换中英文"))}
}
impl ITfLangBarItemButton_Impl for Button_Impl{
    fn OnClick(&self,click:TfLBIClick,_:&POINT,_:*const RECT)->Result<()>{
        if click==TF_LBI_CLK_LEFT{self.toggle()}else{launch("plume-settings.exe");Ok(())}
    }
    fn InitMenu(&self,menu:Ref<ITfMenu>)->Result<()>{
        let mut unused=None;
        unsafe{menu.ok()?.AddMenuItem(1,0,Default::default(),Default::default(),&"输入法设置".encode_utf16().collect::<Vec<_>>(),&mut unused)}
    }
    fn OnMenuSelect(&self,_:u32)->Result<()>{launch("plume-settings.exe");Ok(())}
    fn GetIcon(&self)->Result<HICON>{
        use windows::Win32::UI::HiDpi::{GetDpiForSystem, GetSystemMetricsForDpi};
        let english = self.state()?.current.borrow().english;
        unsafe {
            // The taskbar follows the Windows system theme, independently of the editor.
            let mut light = 1u32;
            let mut len = 4;
            let _ = RegGetValueW(
                HKEY_CURRENT_USER,
                w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"),
                w!("SystemUsesLightTheme"), RRF_RT_REG_DWORD, None,
                Some(std::ptr::from_mut(&mut light).cast()), Some(&mut len),
            );
            let id = 102usize + usize::from(english) + if light == 0 { 2 } else { 0 };
            let size = GetSystemMetricsForDpi(SM_CXSMICON, GetDpiForSystem()).max(16);
            LoadImageW(Some(module().into()), PCWSTR(id as *const u16), IMAGE_ICON,
                size, size, LR_DEFAULTCOLOR).map(|h| HICON(h.0))
        }
    }
    fn GetText(&self)->Result<BSTR>{Ok(BSTR::from(if self.state()?.current.borrow().english{"英"}else{"中"}))}
}
#[implement(ITfCandidateListUIElement)]
struct List(Weak<State>);
impl List_Impl{
    fn get(&self)->Result<Rc<State>>{self.0.upgrade().ok_or(E_FAIL.into())}
}
impl ITfUIElement_Impl for List_Impl{
    fn GetDescription(&self)->Result<BSTR>{Ok(BSTR::from("轻羽输入法候选"))}
    fn GetGUID(&self)->Result<GUID>{Ok(GUID::from_u128(0x1a294761_b37a_4a7d_815a_c88d5385f4d0))}
    fn Show(&self,b:BOOL)->Result<()>{
        let s=self.get()?;s.visible.set(b.as_bool());
        if !b.as_bool(){s.ask(Action::Hide);}else if let Some(a)=s.last.get(){s.ask(Action::Show(a));}
        Ok(())
    }
    fn IsShown(&self)->Result<BOOL>{Ok(self.get()?.visible.get().into())}
}
impl ITfCandidateListUIElement_Impl for List_Impl{
    fn GetUpdatedFlags(&self)->Result<u32>{Ok(63)}
    fn GetDocumentMgr(&self)->Result<ITfDocumentMgr>{unsafe{self.get()?.context.borrow().as_ref().ok_or(Error::from(E_FAIL))?.GetDocumentMgr()}}
    fn GetCount(&self)->Result<u32>{Ok(self.get()?.current.borrow().choices.len() as _)}
    fn GetSelection(&self)->Result<u32>{Ok(self.get()?.current.borrow().selected as _)}
    fn GetString(&self,i:u32)->Result<BSTR>{self.get()?.current.borrow().choices.get(i as usize).map(|x|BSTR::from(x.as_str())).ok_or(E_INVALIDARG.into())}
    fn GetPageIndex(&self,p:*mut u32,n:u32,count:*mut u32)->Result<()>{unsafe{
        if !count.is_null(){*count=1;}if n>0&&!p.is_null(){*p=0;}Ok(())
    }}
    fn SetPageIndex(&self,_:*const u32,_:u32)->Result<()>{Ok(())}
    fn GetCurrentPage(&self)->Result<u32>{Ok(0)}
}
pub unsafe fn publish(s:&Rc<State>){
    if let Some(m)=s.manager.borrow().as_ref() && let Ok(um)=m.cast::<ITfUIElementMgr>(){
        if let Some(id)=s.ui.get(){let _=um.UpdateUIElement(id);return}
        let list:ITfCandidateListUIElement=List(Rc::downgrade(s)).into();
        let mut show=true.into();let mut id=0;
        if um.BeginUIElement(&list,&mut show,&mut id).is_ok(){
            s.visible.set(show.as_bool());s.ui.set(Some(id));let _=um.UpdateUIElement(id);return
        }
    }
    s.visible.set(s.flags.get()&TF_TMF_UIELEMENTENABLEDONLY==0);
}
