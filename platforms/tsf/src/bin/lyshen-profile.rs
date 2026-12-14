//! Transfer an active legacy input service to the newly registered identity.
//! Do not change the default layout, add a keyboard or disturb other IMEs.
#![windows_subsystem = "windows"]
use windows::Win32::Foundation::E_FAIL;
use windows::{
    Win32::System::Com::*, Win32::UI::Input::KeyboardAndMouse::HKL, Win32::UI::TextServices::*,
    core::*,
};

const OLD: GUID = GUID::from_u128(0x75eeac31_8642_4cd0_9501_a893207f1174);
const OLD_PROFILE: GUID = GUID::from_u128(0xce6350c9_9f90_43fb_b7cb_65374b87d392);
const NEW: GUID = GUID::from_u128(0x31b6e4a0_d18b_4be2_b733_5184ee1d1023);
const NEW_PROFILE: GUID = GUID::from_u128(0x172278d3_0255_4478_83f5_4784389d1fd4);

fn check() -> Result<()> {
    unsafe {
        let thread: ITfThreadMgr =
            CoCreateInstance(&CLSID_TF_ThreadMgr, None, CLSCTX_INPROC_SERVER)?;
        let _ = thread.Activate()?;
        let mgr: ITfInputProcessorProfileMgr =
            CoCreateInstance(&CLSID_TF_InputProcessorProfiles, None, CLSCTX_INPROC_SERVER)?;
        let mut current = TF_INPUTPROCESSORPROFILE::default();
        mgr.GetActiveProfile(&GUID_TFCAT_TIP_KEYBOARD, &mut current)?;
        println!(
            "Active TIP: {:?} profile: {:?}",
            current.clsid, current.guidProfile
        );
        let action = std::env::args().nth(1);
        let was_old = current.clsid == OLD && current.guidProfile == OLD_PROFILE;
        if action.as_deref() == Some("--activate")
            || (action.as_deref() == Some("--migrate") && was_old)
        {
            mgr.ActivateProfile(
                TF_PROFILETYPE_INPUTPROCESSOR,
                0x804,
                &NEW,
                &NEW_PROFILE,
                HKL::default(),
                TF_IPPMF_FORSESSION | TF_IPPMF_DONTCARECURRENTINPUTLANGUAGE,
            )?;
            mgr.GetActiveProfile(&GUID_TFCAT_TIP_KEYBOARD, &mut current)?;
            println!(
                "Selected TIP: {:?} profile: {:?}",
                current.clsid, current.guidProfile
            );
            if current.clsid != NEW || current.guidProfile != NEW_PROFILE {
                return Err(Error::new(
                    E_FAIL,
                    "Failed to transfer active input profile",
                ));
            }
        }
        thread.Deactivate()?;
        Ok(())
    }
}
fn main() -> Result<()> {
    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
        let result = check();
        CoUninitialize();
        result
    }
}
