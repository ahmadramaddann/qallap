//! The ready shortcuts: a small window with a tab for each group, a box to
//! tick for each shortcut, and one button that adds all the ticked ones.

use std::cell::{Cell, RefCell};

use qallap_core::suggestions::{self, GROUPS};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{COLOR_BTNFACE, ClientToScreen, GetSysColorBrush, HFONT};
use windows::Win32::UI::Controls::{
    LVCF_WIDTH, LVCOLUMNW, LVIF_STATE, LVIF_TEXT, LVIS_STATEIMAGEMASK, LVITEMW, LVM_DELETEALLITEMS,
    LVM_INSERTCOLUMNW, LVM_INSERTITEMW, LVM_SETEXTENDEDLISTVIEWSTYLE, LVM_SETITEMSTATE,
    LVM_SETITEMTEXTW, LVN_ITEMCHANGED, LVS_EX_CHECKBOXES, LVS_EX_FULLROWSELECT, LVS_NOCOLUMNHEADER,
    LVS_REPORT, LVS_SINGLESEL, NMHDR, NMLISTVIEW, TCIF_TEXT, TCITEMW, TCM_GETCURSEL,
    TCM_INSERTITEMW, TCN_SELCHANGE,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{EnableWindow, SetFocus};
use windows::Win32::UI::WindowsAndMessaging::{
    AdjustWindowRectEx, BS_DEFPUSHBUTTON, CreateWindowExW, DefWindowProcW, DestroyWindow,
    GetClientRect, GetDlgItem, HMENU, IDC_ARROW, IDCANCEL, IDOK, LoadCursorW, RegisterClassW,
    SW_SHOW, SendMessageW, SetWindowTextW, ShowWindow, WINDOW_EX_STYLE, WINDOW_STYLE, WM_CLOSE,
    WM_COMMAND, WM_DESTROY, WM_NOTIFY, WM_SETFONT, WNDCLASSW, WS_BORDER, WS_CAPTION, WS_CHILD,
    WS_EX_LAYOUTRTL, WS_POPUP, WS_SYSMENU, WS_TABSTOP, WS_VISIBLE,
};
use windows::core::{HSTRING, PCWSTR, PWSTR, w};

use super::scale;
use super::sys::add_suggestions;
use crate::strings::{self, Lang, Text};
use crate::util;

const CLASS: PCWSTR = w!("QallapSuggest");
const TABS: i32 = 1001;
const LIST: i32 = 1002;
/// Enter and Esc press these.
const ADD: i32 = IDOK.0;

// At 96 dpi.
const WIDTH: i32 = 480;
const HEIGHT: i32 = 320;

struct State {
    lang: Lang,
    /// Every suggestion, the groups one after the other.
    ticked: Vec<bool>,
    taken: Vec<bool>,
    group: usize,
}

thread_local! {
    static WINDOW: Cell<isize> = const { Cell::new(0) };
    static OWNER: Cell<isize> = const { Cell::new(0) };
    /// The list is being filled: what it says of its boxes means nothing.
    static FILLING: Cell<bool> = const { Cell::new(false) };
    static STATE: RefCell<State> = const {
        RefCell::new(State { lang: Lang::English, ticked: Vec::new(), taken: Vec::new(), group: 0 })
    };
}

pub fn current() -> Option<HWND> {
    let window = WINDOW.get();
    (window != 0).then(|| util::handle(window))
}

/// Opens the window over `owner`, which waits for it.
pub fn open(owner: HWND, doc: &str, lang: Lang, dpi: u32, font: HFONT) {
    if current().is_some() {
        return;
    }
    let taken: Vec<bool> = GROUPS
        .iter()
        .flat_map(|group| group.items)
        .map(|&(name, text)| !suggestions::free(doc, name, text))
        .collect();
    STATE.with_borrow_mut(|state| {
        *state = State {
            lang,
            ticked: vec![false; taken.len()],
            taken,
            group: 0,
        };
    });
    OWNER.set(owner.0 as isize);
    if create(owner, lang, dpi, font).is_err()
        && let Some(window) = current()
    {
        close(window);
    }
}

fn create(owner: HWND, lang: Lang, dpi: u32, font: HFONT) -> windows::core::Result<()> {
    let px = |size| scale(size, dpi);
    let style = WS_POPUP | WS_CAPTION | WS_SYSMENU;
    let mirrored = if lang == Lang::Arabic {
        WS_EX_LAYOUTRTL
    } else {
        WINDOW_EX_STYLE(0)
    };
    // SAFETY: constant classes and styles; every string and structure outlives
    // the call it is passed to.
    unsafe {
        let class = WNDCLASSW {
            lpfnWndProc: Some(window_proc),
            lpszClassName: CLASS,
            hCursor: LoadCursorW(None, IDC_ARROW)?,
            hbrBackground: GetSysColorBrush(COLOR_BTNFACE),
            ..Default::default()
        };
        // Fails harmlessly the second time.
        RegisterClassW(&class);
        let mut frame = RECT {
            left: 0,
            top: 0,
            right: px(WIDTH),
            bottom: px(HEIGHT),
        };
        AdjustWindowRectEx(&mut frame, style, false, WINDOW_EX_STYLE(0))?;
        let (width, height) = (frame.right - frame.left, frame.bottom - frame.top);
        // Over the middle of its owner.
        let mut room = RECT::default();
        GetClientRect(owner, &mut room)?;
        let mut middle = POINT {
            x: room.right / 2,
            y: room.bottom / 2,
        };
        let _ = ClientToScreen(owner, &mut middle);
        let window = CreateWindowExW(
            mirrored,
            CLASS,
            &HSTRING::from(strings::say(Text::SuggestTitle, lang)),
            style,
            (middle.x - width / 2).max(0),
            (middle.y - height / 2).max(0),
            width,
            height,
            Some(owner),
            None,
            None,
            None,
        )?;
        WINDOW.set(window.0 as isize);
        let child = |class: PCWSTR, id: i32, style: WINDOW_STYLE, at: [i32; 4]| {
            let control = CreateWindowExW(
                WINDOW_EX_STYLE(0),
                class,
                PCWSTR::null(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | style,
                px(at[0]),
                px(at[1]),
                px(at[2]),
                px(at[3]),
                Some(window),
                Some(HMENU(id as isize as *mut core::ffi::c_void)),
                None,
                None,
            )?;
            SendMessageW(
                control,
                WM_SETFONT,
                Some(WPARAM(font.0 as usize)),
                Some(LPARAM(1)),
            );
            windows::core::Result::Ok(control)
        };
        let tabs = child(
            w!("SysTabControl32"),
            TABS,
            WINDOW_STYLE(0),
            [12, 10, WIDTH - 24, 28],
        )?;
        for (index, group) in GROUPS.iter().enumerate() {
            let mut title = util::wide(group.title(lang == Lang::Arabic));
            let tab = TCITEMW {
                mask: TCIF_TEXT,
                pszText: PWSTR(title.as_mut_ptr()),
                ..Default::default()
            };
            SendMessageW(
                tabs,
                TCM_INSERTITEMW,
                Some(WPARAM(index)),
                Some(LPARAM((&raw const tab) as isize)),
            );
        }
        let rows = LVS_REPORT | LVS_SINGLESEL | LVS_NOCOLUMNHEADER;
        let list = child(
            w!("SysListView32"),
            LIST,
            WS_BORDER | WINDOW_STYLE(rows),
            [12, 40, WIDTH - 24, HEIGHT - 94],
        )?;
        let extended = (LVS_EX_CHECKBOXES | LVS_EX_FULLROWSELECT) as isize;
        SendMessageW(
            list,
            LVM_SETEXTENDEDLISTVIEWSTYLE,
            Some(WPARAM(0)),
            Some(LPARAM(extended)),
        );
        for (index, column) in [WIDTH - 150, 100].into_iter().enumerate() {
            let column = LVCOLUMNW {
                mask: LVCF_WIDTH,
                cx: px(column),
                ..Default::default()
            };
            SendMessageW(
                list,
                LVM_INSERTCOLUMNW,
                Some(WPARAM(index)),
                Some(LPARAM((&raw const column) as isize)),
            );
        }
        child(
            w!("BUTTON"),
            ADD,
            WINDOW_STYLE(BS_DEFPUSHBUTTON as u32),
            [WIDTH / 2 - 100, HEIGHT - 44, 200, 32],
        )?;
        fill(window);
        count(window);
        let _ = EnableWindow(owner, false);
        let _ = ShowWindow(window, SW_SHOW);
        let _ = SetFocus(Some(list));
    }
    Ok(())
}

fn item(window: HWND, id: i32) -> Option<HWND> {
    // SAFETY: the window is ours.
    unsafe { GetDlgItem(Some(window), id) }.ok()
}

fn send(window: HWND, id: i32, message: u32, wparam: usize, lparam: isize) -> isize {
    let Some(control) = item(window, id) else {
        return 0;
    };
    // SAFETY: callers pass pointers that live for the call, which is synchronous.
    unsafe { SendMessageW(control, message, Some(WPARAM(wparam)), Some(LPARAM(lparam))) }.0
}

/// Where the first suggestion of `group` is among them all.
fn first(group: usize) -> usize {
    GROUPS
        .iter()
        .take(group)
        .map(|group| group.items.len())
        .sum()
}

/// Ticks or clears the box of a row.
fn tick(window: HWND, row: usize, on: bool) {
    let item = LVITEMW {
        // The second picture of a row's box is the ticked one.
        state: windows::Win32::UI::Controls::LIST_VIEW_ITEM_STATE_FLAGS(
            if on { 2 } else { 1 } << 12,
        ),
        stateMask: LVIS_STATEIMAGEMASK,
        mask: LVIF_STATE,
        ..Default::default()
    };
    send(
        window,
        LIST,
        LVM_SETITEMSTATE,
        row,
        (&raw const item) as isize,
    );
}

/// Shows the suggestions of the chosen group.
fn fill(window: HWND) {
    let (group, lang) = STATE.with_borrow(|state| (state.group, state.lang));
    let Some(shown) = GROUPS.get(group) else {
        return;
    };
    FILLING.set(true);
    send(window, LIST, LVM_DELETEALLITEMS, 0, 0);
    for (row, &(name, text)) in shown.items.iter().enumerate() {
        let at = first(group) + row;
        let (ticked, taken) = STATE.with_borrow(|state| (state.ticked[at], state.taken[at]));
        // The mark keeps "/clear" and "=@g" the right way round in Arabic.
        let lead = if text.is_ascii() { "\u{200E}" } else { "" };
        let mut text = util::wide(&format!("{lead}{text}"));
        let mark = if name.is_ascii() { "\u{200E}" } else { "" };
        let typed = if taken {
            format!("{mark}={name} ({})", strings::say(Text::AlreadyAdded, lang))
        } else {
            format!("{mark}={name}")
        };
        let mut typed = util::wide(&typed);
        let mut line = LVITEMW {
            mask: LVIF_TEXT,
            iItem: row as i32,
            pszText: PWSTR(text.as_mut_ptr()),
            ..Default::default()
        };
        send(window, LIST, LVM_INSERTITEMW, 0, (&raw const line) as isize);
        line.iSubItem = 1;
        line.pszText = PWSTR(typed.as_mut_ptr());
        send(
            window,
            LIST,
            LVM_SETITEMTEXTW,
            row,
            (&raw const line) as isize,
        );
        tick(window, row, ticked || taken);
    }
    FILLING.set(false);
}

/// Says on the button how many are ticked.
fn count(window: HWND) {
    let (ticked, lang) =
        STATE.with_borrow(|state| (state.ticked.iter().filter(|&&on| on).count(), state.lang));
    let Some(button) = item(window, ADD) else {
        return;
    };
    // SAFETY: the control is ours; the string outlives the call.
    unsafe {
        let _ = SetWindowTextW(button, &HSTRING::from(strings::add_chosen(ticked, lang)));
        let _ = EnableWindow(button, ticked > 0);
    }
}

/// A box was ticked or cleared by the person.
fn changed(window: HWND, row: usize, on: bool) {
    let at = STATE.with_borrow(|state| first(state.group) + row);
    let taken = STATE.with_borrow(|state| state.taken.get(at).copied());
    match taken {
        // What is in the file already stays ticked.
        Some(true) if !on => {
            FILLING.set(true);
            tick(window, row, true);
            FILLING.set(false);
        }
        Some(false) => {
            STATE.with_borrow_mut(|state| state.ticked[at] = on);
            count(window);
        }
        _ => {}
    }
}

fn close(window: HWND) {
    // The owner first, or Windows hands the keyboard to another program.
    // SAFETY: both windows are ours, or gone.
    unsafe {
        let _ = EnableWindow(util::handle(OWNER.get()), true);
        let _ = DestroyWindow(window);
    }
}

fn add(window: HWND) {
    let picks: Vec<(&str, &str)> = STATE.with_borrow(|state| {
        GROUPS
            .iter()
            .flat_map(|group| group.items)
            .zip(&state.ticked)
            .filter(|&(_, &on)| on)
            .map(|(&item, _)| item)
            .collect()
    });
    if picks.is_empty() {
        return;
    }
    close(window);
    add_suggestions(&picks);
}

unsafe extern "system" fn window_proc(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match message {
        WM_COMMAND if (wparam.0 >> 16) == 0 => match (wparam.0 & 0xFFFF) as i32 {
            ADD => add(window),
            id if id == IDCANCEL.0 => close(window),
            _ => {}
        },
        WM_NOTIFY => {
            // SAFETY: for this message lparam points to a header.
            let header = unsafe { *(lparam.0 as *const NMHDR) };
            if header.idFrom == TABS as usize && header.code == TCN_SELCHANGE {
                let group = send(window, TABS, TCM_GETCURSEL, 0, 0);
                STATE.with_borrow_mut(|state| state.group = group.max(0) as usize);
                fill(window);
            } else if header.idFrom == LIST as usize
                && header.code == LVN_ITEMCHANGED
                && !FILLING.get()
            {
                // SAFETY: the list sends this structure with this notice.
                let change = unsafe { *(lparam.0 as *const NMLISTVIEW) };
                let mask = LVIS_STATEIMAGEMASK.0;
                let (old, new) = (change.uOldState & mask, change.uNewState & mask);
                // 0 is a row that had no box yet.
                if old != new && old != 0 && new != 0 {
                    changed(window, change.iItem.max(0) as usize, new >> 12 == 2);
                }
            }
        }
        WM_CLOSE => close(window),
        WM_DESTROY => {
            WINDOW.set(0);
            // Closed with its owner: nothing to give the keyboard back to.
        }
        // SAFETY: passing on what we were given.
        _ => return unsafe { DefWindowProcW(window, message, wparam, lparam) },
    }
    LRESULT(0)
}
