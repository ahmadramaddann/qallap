//! A question with two answers in the program's own words. Esc, and Enter
//! without choosing, give the one that changes nothing.

use windows::Win32::Foundation::{HWND, S_OK};
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
use windows::Win32::UI::Controls::{
    TASKDIALOG_BUTTON, TASKDIALOG_FLAGS, TASKDIALOGCONFIG, TDF_ALLOW_DIALOG_CANCELLATION,
    TDF_POSITION_RELATIVE_TO_WINDOW, TDF_RTL_LAYOUT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    IDCANCEL, IDOK, MB_DEFBUTTON2, MB_ICONQUESTION, MB_OKCANCEL, MB_RIGHT, MB_RTLREADING,
    MessageBoxW,
};
use windows::core::{BOOL, HRESULT, HSTRING, PCWSTR, s, w};

const YES: i32 = 100;

type TaskDialog =
    unsafe extern "system" fn(*const TASKDIALOGCONFIG, *mut i32, *mut i32, *mut BOOL) -> HRESULT;

/// Looked up as it is used: only the newer common controls have it, and a
/// program without their manifest, as a test is, would not even load if it
/// were linked.
fn task_dialog() -> Option<TaskDialog> {
    // SAFETY: a system library by name; the function has this signature.
    unsafe {
        let library = LoadLibraryW(w!("comctl32.dll")).ok()?;
        let found = GetProcAddress(library, s!("TaskDialogIndirect"))?;
        Some(std::mem::transmute::<
            unsafe extern "system" fn() -> isize,
            TaskDialog,
        >(found))
    }
}

/// Whether the person chose `yes`.
pub fn ask(owner: HWND, rtl: bool, question: &str, yes: &str, no: &str) -> bool {
    let question = HSTRING::from(question);
    let (yes, no) = (HSTRING::from(yes), HSTRING::from(no));
    let buttons = [
        TASKDIALOG_BUTTON {
            nButtonID: YES,
            pszButtonText: PCWSTR(yes.as_ptr()),
        },
        TASKDIALOG_BUTTON {
            nButtonID: IDCANCEL.0,
            pszButtonText: PCWSTR(no.as_ptr()),
        },
    ];
    let mut flags: TASKDIALOG_FLAGS =
        TDF_ALLOW_DIALOG_CANCELLATION | TDF_POSITION_RELATIVE_TO_WINDOW;
    if rtl {
        flags |= TDF_RTL_LAYOUT;
    }
    let config = TASKDIALOGCONFIG {
        cbSize: size_of::<TASKDIALOGCONFIG>() as u32,
        hwndParent: owner,
        dwFlags: flags,
        pszWindowTitle: w!("Qallap"),
        pszContent: PCWSTR(question.as_ptr()),
        cButtons: buttons.len() as u32,
        pButtons: buttons.as_ptr(),
        nDefaultButton: IDCANCEL.0,
        ..Default::default()
    };
    if let Some(dialog) = task_dialog() {
        let mut chosen = 0;
        // SAFETY: everything the structure points at outlives the call.
        let shown = unsafe {
            dialog(
                &config,
                &mut chosen,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            )
        };
        if shown == S_OK {
            return chosen == YES;
        }
    }
    // Windows' own buttons, in its language.
    let mut style = MB_OKCANCEL | MB_ICONQUESTION | MB_DEFBUTTON2;
    if rtl {
        style |= MB_RTLREADING | MB_RIGHT;
    }
    // SAFETY: the strings outlive the call.
    unsafe { MessageBoxW(Some(owner), &question, w!("Qallap"), style) == IDOK }
}
