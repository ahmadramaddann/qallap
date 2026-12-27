//! What a screen reader calls the window's controls. Windows names a control
//! after whatever label comes before it, which here is often the wrong one, so
//! each is given its name outright.

use windows::Win32::Foundation::HWND;
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance};
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::Accessibility::{
    CAccPropServices, IAccPropServices, LiveSetting_Property_GUID, NotifyWinEvent, PROPID_ACC_NAME,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CHILDID_SELF, EVENT_OBJECT_LIVEREGIONCHANGED, OBJID_CLIENT,
};
use windows::core::HSTRING;

/// Read out when the person has finished what they are doing.
const POLITE: i32 = 1;

/// Without it the controls keep the names Windows guesses.
fn services() -> Option<IAccPropServices> {
    // SAFETY: a standard COM object with no aggregation; the window's thread
    // has initialised COM.
    unsafe { CoCreateInstance(&CAccPropServices, None, CLSCTX_INPROC_SERVER).ok() }
}

/// The names of the controls, and which of them speak up when their text
/// changes.
pub fn describe(named: &[(HWND, &str)], live: &[HWND]) {
    let Some(services) = services() else { return };
    let (object, child) = (OBJID_CLIENT.0 as u32, CHILDID_SELF);
    for &(control, name) in named {
        // SAFETY: the control is ours; the string outlives the call.
        let _ = unsafe {
            services.SetHwndPropStr(
                control,
                object,
                child,
                PROPID_ACC_NAME,
                &HSTRING::from(name),
            )
        };
    }
    for &control in live {
        // SAFETY: the control is ours; the value outlives the call.
        let _ = unsafe {
            services.SetHwndProp(
                control,
                object,
                child,
                LiveSetting_Property_GUID,
                &VARIANT::from(POLITE),
            )
        };
    }
}

/// Takes back what `describe` gave, before the controls are gone.
pub fn forget(controls: &[HWND]) {
    let Some(services) = services() else { return };
    for &control in controls {
        // SAFETY: the control is ours and still there.
        let _ = unsafe {
            services.ClearHwndProps(
                control,
                OBJID_CLIENT.0 as u32,
                CHILDID_SELF,
                &[PROPID_ACC_NAME, LiveSetting_Property_GUID],
            )
        };
    }
}

/// Says that a live control has new text.
pub fn announce(control: HWND) {
    // SAFETY: the control is ours.
    unsafe {
        NotifyWinEvent(
            EVENT_OBJECT_LIVEREGIONCHANGED,
            control,
            OBJID_CLIENT.0,
            CHILDID_SELF as i32,
        )
    };
}
