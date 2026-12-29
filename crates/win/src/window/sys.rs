//! The window itself: Win32 controls on the tray's thread.

use std::cell::{Cell, RefCell};
use std::path::PathBuf;

use qallap_core::engine::{Hotkey, Layouts, Options};
use qallap_core::gesture::{Trigger, selection_keys};
use qallap_core::settings::parse_settings;
use qallap_core::shortcuts_doc::{Entry, Refusal, ShortcutsDoc};
use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    CLEARTYPE_QUALITY, CLIP_DEFAULT_PRECIS, COLOR_BTNFACE, CreateFontW, CreateSolidBrush,
    DEFAULT_CHARSET, DT_CENTER, DT_NOPREFIX, DT_SINGLELINE, DT_VCENTER, DeleteObject,
    DrawFocusRect, DrawTextW, FW_NORMAL, FillRect, GetMonitorInfoW, GetSysColorBrush, HFONT,
    InflateRect, MONITOR_DEFAULTTONEAREST, MONITOR_DEFAULTTOPRIMARY, MONITORINFO, MonitorFromPoint,
    MonitorFromRect, OUT_DEFAULT_PRECIS, SetBkMode, SetTextColor, TRANSPARENT,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::SystemInformation::GetTickCount64;
use windows::Win32::UI::Controls::{
    DRAWITEMSTRUCT, EM_REPLACESEL, HKM_GETHOTKEY, HKM_SETHOTKEY, ICC_HOTKEY_CLASS,
    ICC_LISTVIEW_CLASSES, ICC_TAB_CLASSES, INITCOMMONCONTROLSEX, InitCommonControlsEx,
    LIST_VIEW_ITEM_STATE_FLAGS, LVCF_TEXT, LVCF_WIDTH, LVCOLUMNW, LVIF_STATE, LVIF_TEXT,
    LVIS_FOCUSED, LVIS_SELECTED, LVITEMW, LVM_DELETEALLITEMS, LVM_GETNEXTITEM, LVM_INSERTCOLUMNW,
    LVM_INSERTITEMW, LVM_SETCOLUMNWIDTH, LVM_SETEXTENDEDLISTVIEWSTYLE, LVM_SETITEMSTATE,
    LVM_SETITEMTEXTW, LVN_ITEMCHANGED, LVNI_SELECTED, LVS_EX_FULLROWSELECT, LVS_NOSORTHEADER,
    LVS_REPORT, LVS_SHOWSELALWAYS, LVS_SINGLESEL, NMHDR, ODS_DISABLED, ODS_FOCUS, ODS_NOFOCUSRECT,
    ODS_SELECTED, TCIF_TEXT, TCITEMW, TCM_DELETEALLITEMS, TCM_GETCURSEL, TCM_INSERTITEMW,
    TCM_SETCURSEL, TCN_SELCHANGE,
};
use windows::Win32::UI::HiDpi::{AdjustWindowRectExForDpi, GetDpiForWindow};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    EnableWindow, GetFocus, IsWindowEnabled, MAPVK_VK_TO_VSC, MAPVK_VSC_TO_VK, MapVirtualKeyW,
    SetFocus,
};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::{
    BS_OWNERDRAW, CB_ADDSTRING, CB_DELETESTRING, CB_GETCURSEL, CB_INSERTSTRING, CB_SETCURSEL,
    CBN_SELCHANGE, CBS_DROPDOWNLIST, CreateWindowExW, DefWindowProcW, DestroyWindow,
    ES_AUTOHSCROLL, ES_AUTOVSCROLL, ES_MULTILINE, ES_WANTRETURN, GetClientRect, GetCursorPos,
    GetDlgItem, GetNextDlgTabItem, GetWindowRect, GetWindowTextLengthW, GetWindowTextW, HMENU,
    IDC_ARROW, IDCANCEL, IDOK, IsChild, IsDialogMessageW, IsIconic, IsWindowVisible, KillTimer,
    LoadCursorW, LoadIconW, MINMAXINFO, MSG, RegisterClassW, SPI_GETCLIENTAREAANIMATION, SW_HIDE,
    SW_RESTORE, SW_SHOW, SW_SHOWNORMAL, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER,
    SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SendMessageW, SetForegroundWindow, SetTimer, SetWindowPos,
    SetWindowTextW, ShowWindow, SystemParametersInfoW, WA_INACTIVE, WINDOW_EX_STYLE, WINDOW_STYLE,
    WM_ACTIVATE, WM_CLOSE, WM_COMMAND, WM_DESTROY, WM_DPICHANGED, WM_DRAWITEM, WM_GETMINMAXINFO,
    WM_NEXTDLGCTL, WM_NOTIFY, WM_SETFOCUS, WM_SETFONT, WM_SETTINGCHANGE, WM_SIZE, WM_TIMER,
    WNDCLASSW, WS_BORDER, WS_CHILD, WS_EX_CLIENTEDGE, WS_EX_LAYOUTRTL, WS_OVERLAPPEDWINDOW,
    WS_TABSTOP, WS_VISIBLE, WS_VSCROLL,
};
use windows::core::{BOOL, HSTRING, PCWSTR, PWSTR, w};

use super::canvas::{self, Picture};
use super::keys::{self, Choice, Which};
use super::{HEIGHT, WIDTH, a11y, ask, fit, unsaved};
use super::{Tab, animates, keeps_a_name, rows, scale, share, suggest};
use crate::help::{self, Feature, scene};
use crate::sticky::{self, Offer};
use crate::strings::{self, Lang, Text};
use crate::worker::local_time;
use crate::{paths, util};
use qallap_core::suggestions;

const CLASS: PCWSTR = w!("QallapWindow");
/// `ICON_ID` in `res.rs`.
const APP_ICON: usize = 1;
const ID_TRY_LABEL: i32 = 100;
const ID_TRY_BOX: i32 = 101;
const ID_LIST: i32 = 103;
const ID_NAME_LABEL: i32 = 104;
const ID_EQUALS: i32 = 105;
const ID_NAME: i32 = 106;
const ID_OUTPUT_LABEL: i32 = 107;
const ID_OUTPUT: i32 = 108;
const ID_DATE: i32 = 109;
const ID_TIME: i32 = 110;
const ID_ADD: i32 = 111;
const ID_SAVE: i32 = 112;
const ID_DELETE: i32 = 113;
const ID_MESSAGE: i32 = 114;
const ID_TABS: i32 = 115;
const ID_LANGUAGE: i32 = 116;
const ID_SUBTABS: i32 = 117;
const ID_CANVAS: i32 = 118;
const ID_ABOUT: i32 = 122;
const ID_WORD_LABEL: i32 = 123;
const ID_WORD: i32 = 124;
const ID_WORD_OWN: i32 = 125;
const ID_WORD_USE: i32 = 126;
const ID_SEL_LABEL: i32 = 127;
const ID_SEL: i32 = 128;
const ID_SEL_OWN: i32 = 129;
const ID_SEL_USE: i32 = 130;
const ID_KEYS_NOTE: i32 = 131;
const ID_KEYS_MESSAGE: i32 = 132;
const ID_ISSUES: i32 = 133;
const ID_COPY_MAIL: i32 = 134;
const ID_SUGGEST: i32 = 135;
const ID_SHARE: i32 = 136;
const ID_KEYS_DEFAULTS: i32 = 137;
/// The message for friends, to be changed before it is copied.
const ID_SHARE_LABEL: i32 = 138;
const ID_SHARE_TEXT: i32 = 139;
/// For each of [`keys::OTHERS`]: its label, box and button.
const OTHER_KEYS: [(i32, i32, i32); 4] = [
    (140, 141, 142),
    (143, 144, 145),
    (146, 147, 148),
    (149, 150, 151),
];
const ID_LINES: i32 = 119;
const ID_STICKY_NOTE: i32 = 120;
const ID_STICKY: i32 = 121;
/// Moves the picture, while it can be seen.
const PICTURE_TIMER: usize = 2;
const PICTURE_MS: u32 = 40;

/// What only the third page shows.
const ABOUT_PAGE: [i32; 6] = [
    ID_ABOUT,
    ID_ISSUES,
    ID_COPY_MAIL,
    ID_SHARE_LABEL,
    ID_SHARE_TEXT,
    ID_SHARE,
];
const KEYS_PAGE: [i32; 23] = [
    140,
    141,
    142,
    143,
    144,
    145,
    146,
    147,
    148,
    149,
    150,
    151,
    ID_KEYS_DEFAULTS,
    ID_WORD_LABEL,
    ID_WORD,
    ID_WORD_OWN,
    ID_WORD_USE,
    ID_SEL_LABEL,
    ID_SEL,
    ID_SEL_OWN,
    ID_SEL_USE,
    ID_KEYS_NOTE,
    ID_KEYS_MESSAGE,
];

/// What only the second page shows, the Sticky Keys pair aside.
const HELP_PAGE: [i32; 3] = [ID_SUBTABS, ID_CANVAS, ID_LINES];

/// What only the first page shows.
const SHORTCUTS_PAGE: [i32; 13] = [
    ID_LIST,
    ID_NAME_LABEL,
    ID_EQUALS,
    ID_NAME,
    ID_OUTPUT_LABEL,
    ID_OUTPUT,
    ID_DATE,
    ID_TIME,
    ID_ADD,
    ID_SAVE,
    ID_DELETE,
    ID_SUGGEST,
    ID_MESSAGE,
];

/// Every control, in the order Tab visits them.
const CONTROLS: [i32; 51] = [
    ID_WORD_LABEL,
    ID_WORD,
    ID_WORD_OWN,
    ID_WORD_USE,
    ID_SEL_LABEL,
    ID_SEL,
    ID_SEL_OWN,
    ID_SEL_USE,
    140,
    141,
    142,
    143,
    144,
    145,
    146,
    147,
    148,
    149,
    150,
    151,
    ID_KEYS_DEFAULTS,
    ID_KEYS_NOTE,
    ID_KEYS_MESSAGE,
    ID_LANGUAGE,
    ID_TABS,
    ID_SUBTABS,
    ID_CANVAS,
    ID_LINES,
    ID_ABOUT,
    ID_ISSUES,
    ID_COPY_MAIL,
    ID_SHARE_LABEL,
    ID_SHARE_TEXT,
    ID_SHARE,
    ID_STICKY_NOTE,
    ID_STICKY,
    ID_LIST,
    ID_NAME_LABEL,
    ID_EQUALS,
    ID_NAME,
    ID_OUTPUT_LABEL,
    ID_OUTPUT,
    ID_DATE,
    ID_TIME,
    ID_ADD,
    ID_SAVE,
    ID_DELETE,
    ID_SUGGEST,
    ID_MESSAGE,
    ID_TRY_LABEL,
    ID_TRY_BOX,
];
/// What is switched off when the file cannot be read.
const EDITING: [i32; 8] = [
    ID_NAME, ID_OUTPUT, ID_DATE, ID_TIME, ID_ADD, ID_SAVE, ID_DELETE, ID_SUGGEST,
];

// Sizes at 96 dpi.
const MARGIN: i32 = 16;
const GAP: i32 = 8;
const LINE: i32 = 24;
const BUTTON: i32 = 28;
/// The box to try things in and the picture give up height on a short screen,
/// down to what still shows two lines, and the keys under the text.
const TRY_HEIGHT: i32 = 72;
const LEAST_TRY_HEIGHT: i32 = 44;
const PICTURE_HEIGHT: i32 = 150;
const LEAST_PICTURE_HEIGHT: i32 = 120;
const NAME_WIDTH: i32 = 150;
const FIRST_COLUMN: i32 = 170;

struct State {
    lang: Lang,
    /// The file's text as the list shows it; `None` if it cannot be read.
    loaded: Option<String>,
    entries: Vec<Entry>,
    layouts: Option<Layouts>,
    options: Option<Options>,
    tab: Tab,
    /// The chosen tab of "How to use", and when its picture started.
    feature: Feature,
    started: u64,
    /// Qallap turned the Shift shortcut off, so it offers to turn it back.
    turned_off: bool,
}

thread_local! {
    /// The one window, or 0, and its font.
    static WINDOW: Cell<isize> = const { Cell::new(0) };
    static FONT: Cell<isize> = const { Cell::new(0) };
    /// The scale the window is drawn at: Windows', or less on a short screen.
    static DPI: Cell<u32> = const { Cell::new(96) };
    /// The least width and height, in pixels, the window can be made.
    static LEAST: Cell<(i32, i32)> = const { Cell::new((0, 0)) };
    /// The control that had the keyboard when the window was last left.
    static LAST_FOCUS: Cell<isize> = const { Cell::new(0) };
    /// A question is on screen, so no second one is put over it.
    static ASKING: Cell<bool> = const { Cell::new(false) };
    /// Never borrowed across a call to Windows, which may call back into us.
    static STATE: RefCell<State> = const {
        RefCell::new(State {
            lang: Lang::English,
            loaded: None,
            entries: Vec::new(),
            layouts: None,
            options: None,
            tab: Tab::HowTo,
            feature: Feature::FixWord,
            started: 0,
            turned_off: false,
        })
    };
}

fn current() -> Option<HWND> {
    let window = WINDOW.get();
    (window != 0).then(|| crate::util::handle(window))
}

/// Opens the window, or brings the open one forward, on `tab` if one is asked
/// for.
pub fn show(tab: Option<Tab>, lang: Lang) {
    let fresh = current().is_none();
    // A window opened afresh starts at "How to use" unless a tab is asked for.
    if let Some(tab) = tab.or_else(|| fresh.then_some(Tab::HowTo)) {
        STATE.with_borrow_mut(|state| state.tab = tab);
    }
    if fresh && create(lang, None).is_err() {
        return;
    }
    // While the suggestions are open the window behind them takes nothing.
    if let Some(picker) = suggest::current() {
        // SAFETY: the window is ours.
        let _ = unsafe { SetForegroundWindow(picker) };
        return;
    }
    let Some(window) = current() else { return };
    show_page(window);
    // SAFETY: the window is ours and exists.
    unsafe {
        // A maximised window stays so.
        let how = if IsIconic(window).as_bool() {
            SW_RESTORE
        } else {
            SW_SHOW
        };
        let _ = ShowWindow(window, how);
        let _ = SetForegroundWindow(window);
    }
    // Otherwise the keyboard goes back to where the person left it.
    if fresh || tab.is_some() {
        focus(window, home());
    }
}

/// Where the keyboard goes: the box to try things in, when it is there.
fn home() -> i32 {
    if STATE.with_borrow(|state| state.tab) == Tab::About {
        ID_TABS
    } else {
        ID_TRY_BOX
    }
}

/// Gives the keyboard back to the control that had it, or else to the box to
/// try things in.
fn restore_focus(window: HWND) {
    let last = crate::util::handle(LAST_FOCUS.get());
    // SAFETY: a handle no longer in use is simply not our child.
    let usable = unsafe {
        IsChild(window, last).as_bool()
            && IsWindowVisible(last).as_bool()
            && IsWindowEnabled(last).as_bool()
    };
    if usable {
        // SAFETY: the control is ours.
        let _ = unsafe { SetFocus(Some(last)) };
    } else {
        focus(window, home());
    }
}

/// Puts a question, one at a time.
fn question(window: HWND, lang: Lang, text: &str, yes: Text, no: Text) -> bool {
    if ASKING.replace(true) {
        return false;
    }
    let answer = ask::ask(
        window,
        lang == Lang::Arabic,
        text,
        strings::say(yes, lang),
        strings::say(no, lang),
    );
    ASKING.set(false);
    answer
}

/// Whether the window, if there is one, may be closed: at once when nothing in
/// its boxes would be lost, and otherwise only if the person says so.
pub fn may_close() -> bool {
    let Some(window) = current() else { return true };
    let name = get_text(window, ID_NAME);
    let output = get_text(window, ID_OUTPUT);
    let (lost, lang) = STATE.with_borrow(|state| {
        let lost = state.loaded.is_some() && unsaved(&name, &output, &state.entries);
        (lost, state.lang)
    });
    if !lost {
        return true;
    }
    // So that what would be lost is in sight.
    show(Some(Tab::Shortcuts), lang);
    let close = question(
        window,
        lang,
        strings::say(Text::ConfirmClose, lang),
        Text::CloseAnyway,
        Text::GoBack,
    );
    if !close {
        focus(window, ID_NAME);
    }
    close
}

fn close(window: HWND) {
    if may_close() && current() == Some(window) {
        // SAFETY: the window is ours.
        let _ = unsafe { DestroyWindow(window) };
    }
}

fn focus(window: HWND, id: i32) {
    if let Some(control) = item(window, id) {
        // SAFETY: the control is ours.
        let _ = unsafe { SetFocus(Some(control)) };
    }
}

/// Shows the controls of the chosen page and hides the other's.
fn show_page(window: HWND) {
    let tab = STATE.with_borrow(|state| state.tab);
    send(
        window,
        ID_TABS,
        TCM_SETCURSEL,
        match tab {
            Tab::HowTo => 0,
            Tab::Shortcuts => 1,
            Tab::Keys => 2,
            Tab::About => 3,
        },
        0,
    );
    let pages = SHORTCUTS_PAGE
        .into_iter()
        .map(|id| (id, tab == Tab::Shortcuts))
        .chain(HELP_PAGE.map(|id| (id, tab == Tab::HowTo)))
        .chain(ABOUT_PAGE.map(|id| (id, tab == Tab::About)))
        .chain(KEYS_PAGE.map(|id| (id, tab == Tab::Keys)));
    for (id, shown) in pages {
        set_shown(window, id, shown);
    }
    // There is nothing to try on About.
    for id in [ID_TRY_LABEL, ID_TRY_BOX] {
        set_shown(window, id, tab != Tab::About);
    }
    show_try_label(window);
    show_sticky(window);
    show_own(window);
    move_picture(window);
}

fn set_shown(window: HWND, id: i32, shown: bool) {
    if let Some(control) = item(window, id) {
        // SAFETY: the control is ours.
        let _ = unsafe { ShowWindow(control, if shown { SW_SHOW } else { SW_HIDE }) };
    }
}

fn options() -> Options {
    STATE.with_borrow(|state| state.options.clone().unwrap_or_default())
}

/// Whether a gesture in use presses Shift twice.
fn double_shift() -> bool {
    let options = options();
    let selection = selection_keys(options.trigger, options.selection).0;
    [options.trigger, selection].contains(&Trigger::DoubleShift)
}

/// Whether Windows lets things move on screen.
fn effects_on() -> bool {
    let mut on = BOOL(1);
    // SAFETY: the answer is a BOOL.
    let asked = unsafe {
        SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            Some((&raw mut on).cast()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    };
    asked.is_err() || on.as_bool()
}

/// Starts or stops the timer as the page, the window and Windows say, and
/// draws the picture as it is now.
fn move_picture(window: HWND) {
    let tab = STATE.with_borrow(|state| state.tab);
    // SAFETY: the window and its timer are ours.
    unsafe {
        if animates(tab, IsIconic(window).as_bool(), effects_on()) {
            SetTimer(Some(window), PICTURE_TIMER, PICTURE_MS, None);
        } else {
            let _ = KillTimer(Some(window), PICTURE_TIMER);
        }
    }
    draw_picture(window);
}

fn draw_picture(window: HWND) {
    let (tab, feature, started, lang) =
        STATE.with_borrow(|state| (state.tab, state.feature, state.started, state.lang));
    let Some(control) = item(window, ID_CANVAS) else {
        return;
    };
    if tab != Tab::HowTo {
        return;
    }
    let options = options();
    let now = local_time();
    let picture = if effects_on() {
        // SAFETY: no arguments.
        let ms = scene::slowed(unsafe { GetTickCount64() }.saturating_sub(started));
        let ms = (ms % u64::from(scene::period_ms(feature))) as u32;
        Picture::Moving(scene::frame(feature, &options, lang, now, ms))
    } else {
        let (before, after) = scene::still(feature, &options, lang, now);
        Picture::Still(before, after)
    };
    canvas::show(control, picture, lang, DPI.get());
}

/// The warning and its button, on the first tab, when there is something to do.
fn show_sticky(window: HWND) {
    let (tab, feature, turned_off, lang) =
        STATE.with_borrow(|state| (state.tab, state.feature, state.turned_off, state.lang));
    let offer = sticky::read().map_or(Offer::Nothing, |(on, shortcut)| {
        sticky::offer(on, shortcut, double_shift(), turned_off)
    });
    let shown = tab == Tab::HowTo && feature == Feature::FixWord && offer != Offer::Nothing;
    let (note, button) = match offer {
        Offer::TurnBackOn => (Text::StickyIsOff, Text::StickyTurnOn),
        _ => (Text::StickyWarning, Text::StickyTurnOff),
    };
    set_text(window, ID_STICKY_NOTE, strings::say(note, lang));
    set_text(window, ID_STICKY, strings::say(button, lang));
    set_shown(window, ID_STICKY_NOTE, shown);
    set_shown(window, ID_STICKY, shown);
}

/// The button: turns the shortcut off, or back on if we turned it off.
fn press_sticky(window: HWND) {
    let turned_off = STATE.with_borrow(|state| state.turned_off);
    let Some((on, shortcut)) = sticky::read() else {
        return;
    };
    let (on_after, turned_off_after) = match sticky::offer(on, shortcut, double_shift(), turned_off)
    {
        Offer::TurnOff => (false, true),
        Offer::TurnBackOn => (true, false),
        Offer::Nothing => return show_sticky(window),
    };
    // Noted first: Windows tells every window of the change before it returns,
    // and ours must not hide the button, and lose the focus, in between.
    STATE.with_borrow_mut(|state| state.turned_off = turned_off_after);
    if !sticky::set_shortcut(on_after) {
        STATE.with_borrow_mut(|state| state.turned_off = turned_off);
    } else if let Some(dir) = paths::data_dir() {
        sticky::remember(&dir, turned_off_after);
    }
    show_sticky(window);
}

/// Shows another feature, from the start of its picture.
fn choose(window: HWND, feature: Feature) {
    STATE.with_borrow_mut(|state| {
        state.feature = feature;
        // SAFETY: no arguments.
        state.started = unsafe { GetTickCount64() };
    });
    // Not the tabs, which are telling us about this choice.
    show_feature(window);
}

/// The keys in use, for the "How to use" page.
pub fn set_options(options: Options) {
    STATE.with_borrow_mut(|state| state.options = Some(options));
    if let Some(window) = current() {
        fill_how_to(window);
        fill_keys(window);
    }
}

/// The two lists of the Keys page and their boxes.
fn lists() -> [(Which, i32, i32, i32); 2] {
    [
        (Which::Word, ID_WORD, ID_WORD_OWN, ID_WORD_USE),
        (Which::Selection, ID_SEL, ID_SEL_OWN, ID_SEL_USE),
    ]
}

/// Shows the keys in force in the lists and boxes.
fn fill_keys(window: HWND) {
    let options = options();
    let lang = STATE.with_borrow(|state| state.lang);
    for (which, list, own, _) in lists() {
        let (at, key) = keys::current(which, &options);
        if which == Which::Selection {
            // Its first line follows the word's keys.
            let name = util::wide(&keys::auto_label(options.trigger, lang));
            send(window, list, CB_DELETESTRING, 0, 0);
            send(window, list, CB_INSERTSTRING, 0, name.as_ptr() as isize);
        }
        send(window, list, CB_SETCURSEL, at, 0);
        show_hotkey(window, own, key);
    }
    for ((_, own, _), other) in OTHER_KEYS.into_iter().zip(keys::OTHERS) {
        show_hotkey(window, own, Some(other.current(&options)));
    }
    let lines = keys::warnings(&options, lang).join("\r\n");
    set_text(window, ID_KEYS_NOTE, &lines);
    show_own(window);
}

/// Puts the combination into the box, or empties it.
fn show_hotkey(window: HWND, id: i32, key: Option<Hotkey>) {
    let held = key.map_or(0, |key| {
        // SAFETY: no pointers.
        let vk = unsafe { MapVirtualKeyW(u32::from(key.scan), MAPVK_VSC_TO_VK) };
        let flags = u32::from(key.shift) | u32::from(key.ctrl) << 1 | u32::from(key.alt) << 2;
        (vk & 0xFF) | flags << 8
    });
    send(window, id, HKM_SETHOTKEY, held as usize, 0);
}

/// Each box and its button show only while its list is at "my own".
fn show_own(window: HWND) {
    let tab = STATE.with_borrow(|state| state.tab);
    for (which, list, own, button) in lists() {
        let at = send(window, list, CB_GETCURSEL, 0, 0);
        let chosen = usize::try_from(at)
            .ok()
            .and_then(|at| keys::choices(which).get(at).copied());
        let shown = tab == Tab::Keys && chosen == Some(Choice::Own);
        set_shown(window, own, shown);
        set_shown(window, button, shown);
    }
}

/// What the combination box holds.
fn own_keys(window: HWND, id: i32) -> Option<Trigger> {
    let held = send(window, id, HKM_GETHOTKEY, 0, 0) as u32;
    // SAFETY: no pointers.
    let scan = unsafe { MapVirtualKeyW(held & 0xFF, MAPVK_VK_TO_VSC) } as u16;
    keys::typed((held >> 8) as u8, scan)
}

/// Saves what a list, or its box, now says. The tray reads the file and hands
/// the keys to the keyboard hook.
fn set_keys(window: HWND, which: Which, list: i32, own: i32) {
    let at = send(window, list, CB_GETCURSEL, 0, 0);
    let Some(choice) = usize::try_from(at)
        .ok()
        .and_then(|at| keys::choices(which).get(at).copied())
    else {
        return;
    };
    let own = own_keys(window, own);
    if !save_keys(window, |text| keys::choose(text, which, choice, own)) {
        // The list is left where it is, or the arrow keys could not get past a
        // refused line. Coming back to the page puts it right.
        show_own(window);
    }
}

/// Writes the settings file as `change` has it, and says how it went. The tray
/// reads the file and hands the keys to the keyboard hook.
fn save_keys(window: HWND, change: impl FnOnce(&str) -> Result<String, Text>) -> bool {
    let lang = STATE.with_borrow(|state| state.lang);
    let Some(path) = paths::data_dir().map(|dir| dir.join(paths::SETTINGS_FILE)) else {
        return false;
    };
    let result = match paths::load_text(&path) {
        None => Err(Text::NotSaved),
        Some(text) => change(&text).and_then(|new| {
            paths::save_shortcuts(&path, &text, &new)
                .map(|()| new)
                .map_err(|_| Text::NotSaved)
        }),
    };
    let saved = result.is_ok();
    let said = match result {
        Ok(new) => {
            set_options(parse_settings(&new).0.options);
            Text::Saved
        }
        Err(why) => why,
    };
    set_text(window, ID_KEYS_MESSAGE, strings::say(said, lang));
    saved
}

/// Saves what the box of one of the other keys holds.
fn set_other(window: HWND, other: keys::Other, own: i32) {
    let own = own_keys(window, own);
    save_keys(window, |text| keys::choose_other(text, other, own));
}

fn fill_how_to(window: HWND) {
    let options = options();
    let (chosen, lang) = STATE.with_borrow(|state| (state.feature, state.lang));
    let chosen = help::keep(chosen, &options);
    STATE.with_borrow_mut(|state| state.feature = chosen);
    send(window, ID_SUBTABS, TCM_DELETEALLITEMS, 0, 0);
    for (index, feature) in help::features(&options).into_iter().enumerate() {
        add_tab(
            window,
            ID_SUBTABS,
            index,
            strings::feature_title(feature, lang),
        );
        if feature == chosen {
            send(window, ID_SUBTABS, TCM_SETCURSEL, index, 0);
        }
    }
    show_feature(window);
}

/// What the box at the bottom asks for, which follows the page.
fn show_try_label(window: HWND) {
    let options = options();
    let (feature, shortcut, lang) = STATE.with_borrow(|state| {
        let feature = match state.tab {
            Tab::HowTo => state.feature,
            Tab::Shortcuts => Feature::Shortcuts,
            Tab::Keys | Tab::About => Feature::FixWord,
        };
        let names = || state.entries.iter().flat_map(|entry| &entry.names);
        // Today's date, which the help speaks of, while it is still there.
        let shortcut = names()
            .find(|name| *name == "d")
            .or_else(|| names().next())
            .cloned();
        (feature, shortcut, state.lang)
    });
    let label = strings::try_label(&options, feature, shortcut.as_deref(), lang);
    set_text(window, ID_TRY_LABEL, &label);
    if let Some(control) = item(window, ID_TRY_BOX) {
        a11y::describe(&[(control, &label)], &[]);
    }
}

/// The chosen feature's lines, warning and picture.
fn show_feature(window: HWND) {
    let (feature, lang) = STATE.with_borrow(|state| (state.feature, state.lang));
    let lines = strings::help_lines(feature, &options(), lang).join("\r\n");
    set_text(window, ID_LINES, &lines);
    show_try_label(window);
    show_sticky(window);
    draw_picture(window);
}

fn add_tab(window: HWND, id: i32, index: usize, title: &str) {
    let mut title = util::wide(title);
    let tab = TCITEMW {
        mask: TCIF_TEXT,
        pszText: PWSTR(title.as_mut_ptr()),
        ..Default::default()
    };
    send(
        window,
        id,
        TCM_INSERTITEMW,
        index,
        (&raw const tab) as isize,
    );
}

/// Saves the other language and builds the window again, mirrored as it needs.
fn switch_language(window: HWND) {
    let lang = match STATE.with_borrow(|state| state.lang) {
        Lang::Arabic => Lang::English,
        Lang::English => Lang::Arabic,
    };
    if let Some(dir) = paths::data_dir() {
        let path = dir.join(paths::SETTINGS_FILE);
        // A settings file we cannot read or write only means the choice is not
        // remembered.
        if let Some(text) = paths::load_text(&path) {
            let _ = paths::save_shortcuts(&path, &text, &paths::set_language(&text, lang));
        }
    }
    let typed = [ID_NAME, ID_OUTPUT, ID_TRY_BOX].map(|id| (id, get_text(window, id)));
    // The message for friends follows the language unless it was changed.
    let was = match lang {
        Lang::Arabic => Lang::English,
        Lang::English => Lang::Arabic,
    };
    let changed = Some(get_text(window, ID_SHARE_TEXT))
        .filter(|message| *message != strings::share_message(was));
    let chosen = selected(window);
    let mut at = RECT::default();
    // SAFETY: the window is ours; it is gone before the new one is made.
    let placed = unsafe {
        let placed = GetWindowRect(window, &mut at).is_ok();
        let _ = DestroyWindow(window);
        placed
    };
    if create(lang, placed.then_some(at)).is_ok()
        && let Some(window) = current()
    {
        // SAFETY: the window is ours.
        let _ = unsafe { ShowWindow(window, SW_SHOWNORMAL) };
        // The row first: choosing it fills the boxes from the file.
        if let Some(chosen) = chosen {
            select(window, &chosen);
        }
        for (id, text) in typed {
            set_text(window, id, &text);
        }
        if let Some(message) = changed {
            set_text(window, ID_SHARE_TEXT, &message);
        }
        focus(window, ID_LANGUAGE);
    }
}

/// Chooses the row of `entry`, if it is still there.
fn select(window: HWND, entry: &Entry) {
    let row = STATE.with_borrow(|state| {
        state
            .entries
            .iter()
            .position(|other| other.line == entry.line && other.names == entry.names)
    });
    let Some(row) = row else { return };
    let wanted = LIST_VIEW_ITEM_STATE_FLAGS(LVIS_SELECTED.0 | LVIS_FOCUSED.0);
    let item = LVITEMW {
        mask: LVIF_STATE,
        state: wanted,
        stateMask: wanted,
        ..Default::default()
    };
    send(
        window,
        ID_LIST,
        LVM_SETITEMSTATE,
        row,
        (&raw const item) as isize,
    );
}

/// The layouts in use, for refusing names typed with the same keys.
pub fn set_layouts(layouts: Option<Layouts>) {
    STATE.with_borrow_mut(|state| state.layouts = layouts);
}

/// Shows changes made to the file outside the window.
pub fn tick() {
    let Some(window) = current() else { return };
    let on_disk = shortcuts_path().and_then(|path| paths::load_text(&path));
    if STATE.with_borrow(|state| state.loaded != on_disk) {
        reload(window);
    }
}

fn shortcuts_path() -> Option<PathBuf> {
    Some(paths::data_dir()?.join(paths::SHORTCUTS_FILE))
}

/// Whether the message was for the window's keyboard use, and is done with.
pub fn handle_message(message: &MSG) -> bool {
    // SAFETY: the window is ours; the message is valid.
    [suggest::current(), current()]
        .into_iter()
        .flatten()
        .any(|window| unsafe { IsDialogMessageW(window, message) }.as_bool())
}

/// Makes the window, at `at` if it is replacing one.
fn create(lang: Lang, at: Option<RECT>) -> windows::core::Result<()> {
    let mirrored = if lang == Lang::Arabic {
        WS_EX_LAYOUTRTL
    } else {
        WINDOW_EX_STYLE(0)
    };
    STATE.with_borrow_mut(|state| state.lang = lang);
    // SAFETY: constant class and styles; every string outlives its call.
    unsafe {
        let _ = InitCommonControlsEx(&INITCOMMONCONTROLSEX {
            dwSize: size_of::<INITCOMMONCONTROLSEX>() as u32,
            dwICC: ICC_LISTVIEW_CLASSES | ICC_TAB_CLASSES | ICC_HOTKEY_CLASS,
        });
        let class = WNDCLASSW {
            lpfnWndProc: Some(window_proc),
            lpszClassName: CLASS,
            hCursor: LoadCursorW(None, IDC_ARROW)?,
            // The program's own icon; none in a test build.
            hIcon: LoadIconW(
                Some(GetModuleHandleW(None)?.into()),
                PCWSTR(APP_ICON as *const u16),
            )
            .unwrap_or_default(),
            hbrBackground: GetSysColorBrush(COLOR_BTNFACE),
            ..Default::default()
        };
        // Fails harmlessly the second time.
        RegisterClassW(&class);
        canvas::register()?;
        let turned_off = paths::data_dir().is_some_and(|dir| sticky::remembered(&dir));
        STATE.with_borrow_mut(|state| {
            state.started = GetTickCount64();
            state.turned_off |= turned_off;
        });
        let window = CreateWindowExW(
            mirrored,
            CLASS,
            &HSTRING::from(strings::window_title(lang)),
            WS_OVERLAPPEDWINDOW,
            100,
            60,
            WIDTH,
            HEIGHT,
            None,
            None,
            None,
            None,
        )?;
        WINDOW.set(window.0 as isize);
        LAST_FOCUS.set(0);
        add_controls(window, lang)?;
        name_controls(window, lang);
        // Onto the pointer's screen first: the size depends on which it is.
        if at.is_none() {
            centre(window);
        }
        let (width, height) = measure(window, GetDpiForWindow(window), None);
        let _ = SetWindowPos(
            window,
            None,
            0,
            0,
            width,
            height,
            SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE,
        );
        if at.is_none() {
            centre(window);
        }
        if let Some(at) = at {
            let _ = SetWindowPos(
                window,
                None,
                at.left,
                at.top,
                at.right - at.left,
                at.bottom - at.top,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
        }
        set_font(window, DPI.get());
        arrange(window);
        fill_how_to(window);
        fill_keys(window);
        reload(window);
        show_page(window);
    }
    Ok(())
}

/// The room for windows, clear of the taskbar, on the screen holding most of
/// `at`, or else the window.
fn work_area(window: HWND, at: Option<&RECT>) -> Option<RECT> {
    let mut own = RECT::default();
    // SAFETY: the window is ours; the structures are sized and outlive the calls.
    unsafe {
        let at = match at {
            Some(at) => at,
            None => {
                GetWindowRect(window, &mut own).ok()?;
                &own
            }
        };
        let screen = MonitorFromRect(at, MONITOR_DEFAULTTONEAREST);
        let mut info = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        GetMonitorInfoW(screen, &mut info)
            .as_bool()
            .then_some(info.rcWork)
    }
}

/// Settles the scale to draw at on a screen of `dpi`, and gives the window's
/// size there with its frame, which is also the least it can be made.
fn measure(window: HWND, dpi: u32, at: Option<&RECT>) -> (i32, i32) {
    let mut frame = RECT::default();
    // SAFETY: `frame` outlives the call.
    let _ = unsafe {
        AdjustWindowRectExForDpi(
            &mut frame,
            WS_OVERLAPPEDWINDOW,
            false,
            WINDOW_EX_STYLE(0),
            dpi,
        )
    };
    let (around_x, around_y) = (frame.right - frame.left, frame.bottom - frame.top);
    let (used, tall) = work_area(window, at).map_or((dpi, HEIGHT), |work| {
        fit(
            dpi,
            work.right - work.left - around_x,
            work.bottom - work.top - around_y,
        )
    });
    DPI.set(used);
    let size = (scale(WIDTH, used) + around_x, scale(tall, used) + around_y);
    LEAST.set(size);
    size
}

/// Puts the window in the middle of the screen the pointer is on, clear of the
/// taskbar.
fn centre(window: HWND) {
    // SAFETY: the window is ours; the structures are sized and outlive the calls.
    unsafe {
        let mut pointer = POINT::default();
        let _ = GetCursorPos(&mut pointer);
        let screen = MonitorFromPoint(pointer, MONITOR_DEFAULTTOPRIMARY);
        let mut info = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        let mut at = RECT::default();
        if !GetMonitorInfoW(screen, &mut info).as_bool() || GetWindowRect(window, &mut at).is_err()
        {
            return;
        }
        let work = info.rcWork;
        let x = work.left + (work.right - work.left - (at.right - at.left)) / 2;
        let y = work.top + (work.bottom - work.top - (at.bottom - at.top)) / 2;
        let _ = SetWindowPos(
            window,
            None,
            x.max(work.left),
            y.max(work.top),
            0,
            0,
            SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
        );
    }
}

fn add_controls(window: HWND, lang: Lang) -> windows::core::Result<()> {
    let plain = WINDOW_STYLE(0);
    let flat = WINDOW_EX_STYLE(0);
    let line = WS_TABSTOP | WS_BORDER | WINDOW_STYLE(ES_AUTOHSCROLL as u32);
    let list = WS_TABSTOP
        | WS_BORDER
        | WINDOW_STYLE(LVS_REPORT | LVS_SINGLESEL | LVS_SHOWSELALWAYS | LVS_NOSORTHEADER);
    child(window, w!("BUTTON"), ID_LANGUAGE, WS_TABSTOP, flat)?;
    child(window, w!("SysTabControl32"), ID_TABS, WS_TABSTOP, flat)?;
    child(window, w!("SysTabControl32"), ID_SUBTABS, WS_TABSTOP, flat)?;
    child(window, canvas::CLASS, ID_CANVAS, plain, flat)?;
    child(window, w!("STATIC"), ID_LINES, plain, flat)?;
    child(window, w!("STATIC"), ID_ABOUT, plain, flat)?;
    for id in [ID_ISSUES, ID_COPY_MAIL] {
        child(window, w!("BUTTON"), id, WS_TABSTOP, flat)?;
    }
    // Before its box, which screen readers name by it.
    child(window, w!("STATIC"), ID_SHARE_LABEL, plain, flat)?;
    child(
        window,
        w!("EDIT"),
        ID_SHARE_TEXT,
        WS_TABSTOP
            | WS_VSCROLL
            | WINDOW_STYLE((ES_MULTILINE | ES_AUTOVSCROLL | ES_WANTRETURN) as u32),
        WS_EX_CLIENTEDGE,
    )?;
    let drawn = WS_TABSTOP | WINDOW_STYLE(BS_OWNERDRAW as u32);
    child(window, w!("BUTTON"), ID_SHARE, drawn, flat)?;
    child(window, w!("STATIC"), ID_STICKY_NOTE, plain, flat)?;
    child(window, w!("BUTTON"), ID_STICKY, WS_TABSTOP, flat)?;
    child(window, w!("SysListView32"), ID_LIST, list, flat)?;
    child(window, w!("STATIC"), ID_NAME_LABEL, plain, flat)?;
    child(window, w!("STATIC"), ID_EQUALS, plain, flat)?;
    child(window, w!("EDIT"), ID_NAME, line, flat)?;
    child(window, w!("STATIC"), ID_OUTPUT_LABEL, plain, flat)?;
    child(window, w!("EDIT"), ID_OUTPUT, line, flat)?;
    for id in [ID_DATE, ID_TIME, ID_ADD, ID_SAVE, ID_DELETE] {
        child(window, w!("BUTTON"), id, WS_TABSTOP, flat)?;
    }
    // Drawn by us, to stand out from the rest.
    let own_drawn = WS_TABSTOP | WINDOW_STYLE(BS_OWNERDRAW as u32);
    child(window, w!("BUTTON"), ID_SUGGEST, own_drawn, flat)?;
    child(window, w!("STATIC"), ID_MESSAGE, plain, flat)?;
    let drop = WS_TABSTOP | WS_VSCROLL | WINDOW_STYLE(CBS_DROPDOWNLIST as u32);
    for (label, list, own, button) in [
        (ID_WORD_LABEL, ID_WORD, ID_WORD_OWN, ID_WORD_USE),
        (ID_SEL_LABEL, ID_SEL, ID_SEL_OWN, ID_SEL_USE),
    ] {
        child(window, w!("STATIC"), label, plain, flat)?;
        child(window, w!("COMBOBOX"), list, drop, flat)?;
        child(
            window,
            w!("msctls_hotkey32"),
            own,
            WS_TABSTOP | WS_BORDER,
            flat,
        )?;
        child(window, w!("BUTTON"), button, WS_TABSTOP, flat)?;
    }
    for (label, own, button) in OTHER_KEYS {
        child(window, w!("STATIC"), label, plain, flat)?;
        child(
            window,
            w!("msctls_hotkey32"),
            own,
            WS_TABSTOP | WS_BORDER,
            flat,
        )?;
        child(window, w!("BUTTON"), button, WS_TABSTOP, flat)?;
    }
    child(window, w!("BUTTON"), ID_KEYS_DEFAULTS, WS_TABSTOP, flat)?;
    child(window, w!("STATIC"), ID_KEYS_NOTE, plain, flat)?;
    child(window, w!("STATIC"), ID_KEYS_MESSAGE, plain, flat)?;
    for (which, list, _, _) in lists() {
        for choice in keys::choices(which) {
            let name = util::wide(&keys::label(choice, lang));
            send(window, list, CB_ADDSTRING, 0, name.as_ptr() as isize);
        }
    }
    child(window, w!("STATIC"), ID_TRY_LABEL, plain, flat)?;
    child(
        window,
        w!("EDIT"),
        ID_TRY_BOX,
        WS_TABSTOP
            | WS_VSCROLL
            | WINDOW_STYLE((ES_MULTILINE | ES_AUTOVSCROLL | ES_WANTRETURN) as u32),
        WS_EX_CLIENTEDGE,
    )?;
    for (id, text) in [
        (ID_LANGUAGE, strings::say(Text::OtherLanguage, lang)),
        (ID_NAME_LABEL, strings::say(Text::Name, lang)),
        (ID_EQUALS, "="),
        (ID_OUTPUT_LABEL, strings::say(Text::Output, lang)),
        (ID_DATE, strings::say(Text::InsertDate, lang)),
        (ID_TIME, strings::say(Text::InsertTime, lang)),
        (ID_ADD, strings::say(Text::Add, lang)),
        (ID_SAVE, strings::say(Text::SaveChange, lang)),
        (ID_DELETE, strings::say(Text::Delete, lang)),
        (ID_SUGGEST, strings::say(Text::Suggestions, lang)),
        (ID_ISSUES, strings::say(Text::OpenIssues, lang)),
        (ID_COPY_MAIL, strings::say(Text::CopyMail, lang)),
        (ID_SHARE, strings::say(Text::Share, lang)),
        (ID_SHARE_LABEL, strings::say(Text::ShareEdit, lang)),
        (ID_SHARE_TEXT, &strings::share_message(lang)),
        (ID_KEYS_DEFAULTS, strings::say(Text::KeysDefaults, lang)),
        (ID_WORD_LABEL, strings::say(Text::KeysWord, lang)),
        (ID_WORD_USE, strings::say(Text::KeysUse, lang)),
        (ID_SEL_LABEL, strings::say(Text::KeysSelection, lang)),
        (ID_SEL_USE, strings::say(Text::KeysUse, lang)),
    ] {
        set_text(window, id, text);
    }
    for ((label, _, button), other) in OTHER_KEYS.into_iter().zip(keys::OTHERS) {
        set_text(window, label, strings::say(other.title(), lang));
        set_text(window, button, strings::say(Text::KeysUse, lang));
    }
    set_text(
        window,
        ID_ABOUT,
        &strings::about(lang).replace('\n', "\r\n"),
    );
    let tabs = [
        Text::HowToTab,
        Text::ShortcutsTab,
        Text::KeysTab,
        Text::AboutTab,
    ];
    for (index, text) in tabs.into_iter().enumerate() {
        add_tab(window, ID_TABS, index, strings::say(text, lang));
    }
    send(
        window,
        ID_LIST,
        LVM_SETEXTENDEDLISTVIEWSTYLE,
        0,
        LVS_EX_FULLROWSELECT as isize,
    );
    for (index, text) in [Text::YouType, Text::YouGet].into_iter().enumerate() {
        let mut title = util::wide(strings::say(text, lang));
        let column = LVCOLUMNW {
            mask: LVCF_TEXT | LVCF_WIDTH,
            cx: FIRST_COLUMN,
            pszText: PWSTR(title.as_mut_ptr()),
            ..Default::default()
        };
        send(
            window,
            ID_LIST,
            LVM_INSERTCOLUMNW,
            index,
            (&raw const column) as isize,
        );
    }
    Ok(())
}

/// Gives screen readers a name for each control that has none of its own.
fn name_controls(window: HWND, lang: Lang) {
    let say = |text| strings::say(text, lang).to_owned();
    let mut named = vec![
        (ID_LIST, say(Text::ShortcutsTab)),
        (ID_NAME, say(Text::Name)),
        (ID_OUTPUT, say(Text::Output)),
    ];
    // Four buttons read "Use it": each says what for.
    let used = |title: &str| format!("{}: {title}", say(Text::KeysUse));
    let words = [
        (Text::KeysWord, ID_WORD, ID_WORD_OWN, ID_WORD_USE),
        (Text::KeysSelection, ID_SEL, ID_SEL_OWN, ID_SEL_USE),
    ];
    for (title, list, own, button) in words {
        let title = say(title);
        named.push((list, title.clone()));
        named.push((own, format!("{title}: {}", say(Text::KeysOwn))));
        named.push((button, used(&title)));
    }
    for ((_, own, button), other) in OTHER_KEYS.into_iter().zip(keys::OTHERS) {
        let title = say(other.title());
        named.push((own, title.clone()));
        named.push((button, used(&title)));
    }
    let named: Vec<(HWND, &str)> = named
        .iter()
        .filter_map(|(id, name)| Some((item(window, *id)?, name.as_str())))
        .collect();
    let live: Vec<HWND> = [ID_MESSAGE, ID_KEYS_MESSAGE]
        .into_iter()
        .filter_map(|id| item(window, id))
        .collect();
    a11y::describe(&named, &live);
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

fn set_text(window: HWND, id: i32, text: &str) {
    if let Some(control) = item(window, id) {
        // SAFETY: the string outlives the call.
        let _ = unsafe { SetWindowTextW(control, &HSTRING::from(text)) };
        if !text.is_empty() && [ID_MESSAGE, ID_KEYS_MESSAGE].contains(&id) {
            a11y::announce(control);
        }
    }
}

fn get_text(window: HWND, id: i32) -> String {
    let Some(control) = item(window, id) else {
        return String::new();
    };
    // SAFETY: the buffer length is passed with the buffer.
    unsafe {
        let mut text = vec![0u16; GetWindowTextLengthW(control).max(0) as usize + 1];
        let length = GetWindowTextW(control, &mut text).max(0) as usize;
        String::from_utf16_lossy(&text[..length])
    }
}

/// Reads the file again and fills the list.
fn reload(window: HWND) {
    let loaded = shortcuts_path().and_then(|path| paths::load_text(&path));
    let entries = loaded
        .as_deref()
        .map(|text| ShortcutsDoc::parse(text).entries())
        .unwrap_or_default();
    let readable = loaded.is_some();
    let lang = STATE.with_borrow_mut(|state| {
        state.loaded = loaded;
        state.entries.clone_from(&entries);
        state.lang
    });
    send(window, ID_LIST, LVM_DELETEALLITEMS, 0, 0);
    for (index, (typed, got)) in rows(&entries, local_time()).into_iter().enumerate() {
        // A left-to-right mark keeps "=d" from showing as "d=" in Arabic.
        let mark = if typed.chars().nth(1).is_some_and(|c| c.is_ascii()) {
            "\u{200E}"
        } else {
            ""
        };
        let mut typed = util::wide(&format!("{mark}{typed}"));
        let mut got = util::wide(&got);
        let mut row = LVITEMW {
            mask: LVIF_TEXT,
            iItem: index as i32,
            pszText: PWSTR(typed.as_mut_ptr()),
            ..Default::default()
        };
        send(
            window,
            ID_LIST,
            LVM_INSERTITEMW,
            0,
            (&raw const row) as isize,
        );
        row.iSubItem = 1;
        row.pszText = PWSTR(got.as_mut_ptr());
        send(
            window,
            ID_LIST,
            LVM_SETITEMTEXTW,
            index,
            (&raw const row) as isize,
        );
    }
    for id in EDITING {
        if let Some(control) = item(window, id) {
            // SAFETY: the control is ours.
            let _ = unsafe { EnableWindow(control, readable) };
        }
    }
    if !readable {
        set_text(window, ID_MESSAGE, strings::say(Text::Unreadable, lang));
    }
    show_try_label(window);
}

/// The chosen row's place in the list, which is its place in the entries.
fn selected(window: HWND) -> Option<Entry> {
    let row = send(
        window,
        ID_LIST,
        LVM_GETNEXTITEM,
        usize::MAX,
        LVNI_SELECTED as isize,
    );
    let row = usize::try_from(row).ok()?;
    STATE.with_borrow(|state| state.entries.get(row).cloned())
}

enum Change {
    Add,
    Save,
    Delete,
}

/// Makes one change to the file, or says why not. What was typed stays.
fn change(window: HWND, what: Change) {
    let entry = selected(window);
    let (loaded, layouts, lang) =
        STATE.with_borrow(|state| (state.loaded.clone(), state.layouts.clone(), state.lang));
    // Both are taken now: the question below lets the file be reloaded, and the
    // save then refuses, since the file is no longer what was read.
    let Some(loaded) = loaded else { return };
    let say = |text| set_text(window, ID_MESSAGE, strings::say(text, lang));
    let names = get_text(window, ID_NAME);
    let output = get_text(window, ID_OUTPUT);
    let mut doc = ShortcutsDoc::parse(&loaded);
    let done: Result<(), Refusal> = match (&what, entry) {
        (Change::Add, _) => doc.add(&names, &output, layouts.as_ref()),
        (_, None) => return say(Text::ChooseRow),
        (Change::Save, Some(entry)) => doc.change(entry.line, &names, &output, layouts.as_ref()),
        (Change::Delete, Some(entry)) => {
            if !confirmed(window, &entry, lang) {
                return;
            }
            doc.remove(entry.line)
        }
    };
    if let Err(why) = done {
        return set_text(window, ID_MESSAGE, &strings::refusal(&why, lang));
    }
    let Some(path) = shortcuts_path() else {
        return say(Text::NotSaved);
    };
    match paths::save_shortcuts(&path, &loaded, &doc.to_text()) {
        Ok(()) => {
            reload(window);
            set_text(window, ID_NAME, "");
            set_text(window, ID_OUTPUT, "");
            say(Text::Saved);
        }
        Err(paths::SaveError::Changed) => {
            reload(window);
            say(Text::Changed);
        }
        Err(paths::SaveError::Unreadable) => say(Text::Unreadable),
        Err(paths::SaveError::Io) => say(Text::NotSaved),
    }
}

fn confirmed(window: HWND, entry: &Entry, lang: Lang) -> bool {
    // The mark keeps "=d" from showing as "d=" in Arabic.
    let text = format!(
        "{}\n\n\u{200E}={}",
        strings::say(Text::ConfirmDelete, lang),
        entry.names.join(", ")
    );
    question(window, lang, &text, Text::Delete, Text::Cancel)
}

fn insert(window: HWND, what: &str) {
    let mut what = util::wide(what);
    send(
        window,
        ID_OUTPUT,
        EM_REPLACESEL,
        1,
        what.as_mut_ptr() as isize,
    );
    if let Some(control) = item(window, ID_OUTPUT) {
        // SAFETY: the control is ours.
        let _ = unsafe { SetFocus(Some(control)) };
    }
}

fn open_issues(window: HWND) {
    let page = HSTRING::from(concat!(env!("CARGO_PKG_REPOSITORY"), "/issues"));
    // SAFETY: the strings outlive the call. The browser does the rest.
    unsafe {
        ShellExecuteW(
            Some(window),
            w!("open"),
            &page,
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        );
    }
}

/// Opens the window the ready shortcuts are ticked in.
fn suggest_window(window: HWND) {
    let (loaded, lang) = STATE.with_borrow(|state| (state.loaded.clone(), state.lang));
    if let Some(loaded) = loaded {
        suggest::open(window, &loaded, lang, DPI.get(), HFONT(FONT.get() as _));
    }
}

/// Adds the ticked suggestions to the file in one write. What is typed in the
/// boxes stays.
pub(super) fn add_suggestions(picks: &[(&str, &str)]) {
    let Some(window) = current() else { return };
    let (loaded, layouts, lang) =
        STATE.with_borrow(|state| (state.loaded.clone(), state.layouts.clone(), state.lang));
    let Some(loaded) = loaded else { return };
    let say = |text| set_text(window, ID_MESSAGE, strings::say(text, lang));
    let (text, added) = suggestions::add_all(&loaded, picks, layouts.as_ref());
    if added == 0 {
        return;
    }
    let Some(path) = shortcuts_path() else {
        return say(Text::NotSaved);
    };
    match paths::save_shortcuts(&path, &loaded, &text) {
        Ok(()) => {
            reload(window);
            say(Text::Saved);
        }
        Err(paths::SaveError::Changed) => {
            reload(window);
            say(Text::Changed);
        }
        Err(paths::SaveError::Unreadable) => say(Text::Unreadable),
        Err(paths::SaveError::Io) => say(Text::NotSaved),
    }
}

fn command(window: HWND, id: i32) {
    match id {
        ID_DATE => insert(window, "{date}"),
        ID_TIME => insert(window, "{time}"),
        ID_ADD => change(window, Change::Add),
        ID_SAVE => change(window, Change::Save),
        ID_DELETE => change(window, Change::Delete),
        ID_SUGGEST => suggest_window(window),
        ID_ISSUES => open_issues(window),
        ID_COPY_MAIL => {
            crate::clipboard::set_text(strings::MAIL);
            let lang = STATE.with_borrow(|state| state.lang);
            set_text(window, ID_COPY_MAIL, strings::say(Text::Copied, lang));
        }
        ID_SHARE => {
            let lang = STATE.with_borrow(|state| state.lang);
            let mut message = get_text(window, ID_SHARE_TEXT);
            // An emptied box gets the usual message back.
            if message.trim().is_empty() {
                message = strings::share_message(lang);
                set_text(window, ID_SHARE_TEXT, &message);
            }
            crate::clipboard::set_text(&message);
            set_text(window, ID_SHARE, strings::say(Text::Shared, lang));
        }
        ID_KEYS_DEFAULTS => {
            save_keys(window, |text| Ok(keys::defaults(text)));
        }
        ID_LANGUAGE => switch_language(window),
        ID_STICKY => press_sticky(window),
        ID_WORD_USE => set_keys(window, Which::Word, ID_WORD, ID_WORD_OWN),
        ID_SEL_USE => set_keys(window, Which::Selection, ID_SEL, ID_SEL_OWN),
        // Enter in the name or text box.
        id if id == IDOK.0 => {
            // SAFETY: no arguments.
            let focus = unsafe { GetFocus() };
            for (which, list, own, _) in lists() {
                if item(window, own) == Some(focus) {
                    set_keys(window, which, list, own);
                }
            }
            for ((_, own, _), other) in OTHER_KEYS.into_iter().zip(keys::OTHERS) {
                if item(window, own) == Some(focus) {
                    set_other(window, other, own);
                }
            }
            if [ID_NAME, ID_OUTPUT]
                .into_iter()
                .any(|id| item(window, id) == Some(focus))
            {
                let typed = get_text(window, ID_NAME);
                let what = match selected(window) {
                    Some(entry) if keeps_a_name(&entry.names, &typed) => Change::Save,
                    _ => Change::Add,
                };
                change(window, what);
            }
        }
        // Esc. The program keeps running.
        id if id == IDCANCEL.0 => close(window),
        _ => {
            for ((_, own, button), other) in OTHER_KEYS.into_iter().zip(keys::OTHERS) {
                if id == button {
                    set_other(window, other, own);
                }
            }
        }
    }
}

fn child(
    parent: HWND,
    class: PCWSTR,
    id: i32,
    style: WINDOW_STYLE,
    extended: WINDOW_EX_STYLE,
) -> windows::core::Result<HWND> {
    // SAFETY: a system control class; for a child the menu is its id.
    unsafe {
        CreateWindowExW(
            extended,
            class,
            PCWSTR::null(),
            WS_CHILD | WS_VISIBLE | style,
            0,
            0,
            0,
            0,
            Some(parent),
            Some(HMENU(id as usize as *mut core::ffi::c_void)),
            None,
            None,
        )
    }
}

fn set_font(window: HWND, dpi: u32) {
    // SAFETY: the old font is deleted only after the controls have the new one.
    unsafe {
        let font: HFONT = CreateFontW(
            -scale(15, dpi),
            0,
            0,
            0,
            FW_NORMAL.0 as i32,
            0,
            0,
            0,
            DEFAULT_CHARSET,
            OUT_DEFAULT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            CLEARTYPE_QUALITY,
            0,
            w!("Segoe UI"),
        );
        for id in CONTROLS {
            if let Ok(control) = GetDlgItem(Some(window), id) {
                SendMessageW(
                    control,
                    WM_SETFONT,
                    Some(WPARAM(font.0 as usize)),
                    Some(LPARAM(1)),
                );
            }
        }
        let old = FONT.replace(font.0 as isize);
        if old != 0 {
            let _ = DeleteObject(HFONT(old as *mut core::ffi::c_void).into());
        }
    }
}

/// Puts the controls where the window's size says. The list takes what height
/// is left.
fn arrange(window: HWND) {
    // SAFETY: the window is ours.
    let (dpi, area) = unsafe {
        let mut area = RECT::default();
        if GetClientRect(window, &mut area).is_err() {
            return;
        }
        (DPI.get(), area)
    };
    let px = |size| scale(size, dpi);
    let (margin, gap, line, button) = (px(MARGIN), px(GAP), px(LINE), px(BUTTON));
    let width = (area.right - 2 * margin).max(0);
    let place = |id: i32, x: i32, y: i32, w: i32, h: i32| {
        if let Some(control) = item(window, id) {
            // SAFETY: the control is ours.
            let _ =
                unsafe { SetWindowPos(control, None, x, y, w, h, SWP_NOZORDER | SWP_NOACTIVATE) };
        }
    };
    // What a short window lacks comes off the try box, then the picture.
    let short = (HEIGHT - area.bottom * 96 / dpi as i32).max(0);
    let try_height = (TRY_HEIGHT - short).max(LEAST_TRY_HEIGHT);
    let spared = TRY_HEIGHT - LEAST_TRY_HEIGHT;
    let picture_height = (PICTURE_HEIGHT - (short - spared).max(0)).max(LEAST_PICTURE_HEIGHT);
    // From the bottom up.
    let try_box = area.bottom - margin - px(try_height);
    let try_label = try_box - line;
    let message = try_label - line - gap;
    // The suggestions have a row of their own, below the other buttons.
    let tall = px(36);
    let suggest = message - tall - gap;
    let buttons = suggest - button - gap;
    let fields = buttons - line - gap;
    let labels = fields - line;
    let equals = px(14);
    let name = px(NAME_WIDTH);
    let output_x = margin + equals + name + gap;
    let language = px(90);
    place(ID_TABS, margin, margin, width - language - gap, button);
    place(
        ID_LANGUAGE,
        margin + width - language,
        margin,
        language,
        button,
    );
    let top = margin + button + gap;
    place(ID_LIST, margin, top, width, (labels - gap - top).max(0));
    place(ID_SUBTABS, margin, top, width, button);
    let about = px(210);
    place(ID_ABOUT, margin, top + gap, width, about);
    let contact = top + gap + about;
    let both = margin + (width - px(450) - gap) / 2;
    place(ID_ISSUES, both, contact, px(250), button);
    place(ID_COPY_MAIL, both + px(250) + gap, contact, px(200), button);
    let share = width.min(px(400));
    // The message takes what is left above its button, at the bottom.
    let share_top = area.bottom - margin - px(44);
    let said = contact + button + gap;
    place(ID_SHARE_LABEL, margin, said, width, line);
    place(
        ID_SHARE_TEXT,
        margin,
        said + line,
        width,
        (share_top - gap - said - line).max(px(48)),
    );
    place(
        ID_SHARE,
        margin + (width - share) / 2,
        share_top,
        share,
        px(44),
    );
    let picture = top + button + gap;
    place(ID_CANVAS, margin, picture, width, px(picture_height));
    let lines = picture + px(picture_height) + gap;
    place(ID_LINES, margin, lines, width, 4 * line);
    let note = lines + 4 * line + gap;
    place(ID_STICKY_NOTE, margin, note, width, line);
    place(ID_STICKY, margin, note + line + gap / 2, px(280), button);
    // The Keys page: a name, what sets it, and its button, a row each.
    let mut y = top + gap;
    let title = px(150);
    let field = margin + title + gap;
    let chooser = px(220);
    let combo = px(112);
    let own_box = field + chooser + gap;
    let apply_x = own_box + combo + gap;
    let apply_width = margin + width - apply_x;
    let row = button + gap;
    for (_, list, own, apply) in lists() {
        let label = if list == ID_WORD {
            ID_WORD_LABEL
        } else {
            ID_SEL_LABEL
        };
        place(label, margin, y + gap / 2, title, line);
        // A list's height is that of its open drop-down.
        place(list, field, y, chooser, px(300));
        place(own, own_box, y, combo, button);
        place(apply, apply_x, y, apply_width, button);
        y += row;
    }
    for (label, own, apply) in OTHER_KEYS {
        place(label, margin, y + gap / 2, title, line);
        place(own, field, y, chooser, button);
        place(apply, own_box, y, combo, button);
        y += row;
    }
    place(ID_KEYS_DEFAULTS, field, y, chooser + gap + combo, button);
    y += row;
    place(ID_KEYS_NOTE, margin, y, width, 2 * line);
    place(ID_KEYS_MESSAGE, margin, y + 2 * line, width, line);
    place(ID_NAME_LABEL, margin + equals, labels, name, line);
    place(ID_EQUALS, margin, fields, equals, line);
    place(ID_NAME, margin + equals, fields, name, line);
    place(
        ID_OUTPUT_LABEL,
        output_x,
        labels,
        width + margin - output_x,
        line,
    );
    place(ID_OUTPUT, output_x, fields, width + margin - output_x, line);
    place(ID_SUGGEST, margin, suggest, width, tall);
    let each = (width - 4 * gap) / 5;
    for (index, id) in [ID_DATE, ID_TIME, ID_ADD, ID_SAVE, ID_DELETE]
        .into_iter()
        .enumerate()
    {
        let x = margin + index as i32 * (each + gap);
        place(id, x, buttons, each, button);
    }
    place(ID_MESSAGE, margin, message, width, line);
    place(ID_TRY_LABEL, margin, try_label, width, line);
    place(ID_TRY_BOX, margin, try_box, width, px(try_height));
    let first = px(FIRST_COLUMN);
    send(window, ID_LIST, LVM_SETCOLUMNWIDTH, 0, first as isize);
    let rest = (width - first - px(24)).max(px(100));
    send(window, ID_LIST, LVM_SETCOLUMNWIDTH, 1, rest as isize);
}

/// The suggestions button: white on the program's teal.
fn draw_suggest(item: &DRAWITEMSTRUCT) {
    let lang = STATE.with_borrow(|state| state.lang);
    let state = item.itemState.0;
    // 0x00BBGGRR.
    let fill = if state & ODS_DISABLED.0 != 0 {
        COLORREF(0x00A0_A0A0)
    } else if state & ODS_SELECTED.0 != 0 {
        COLORREF(0x0055_5C0B)
    } else {
        COLORREF(0x006E_760F)
    };
    let mut at = item.rcItem;
    let mut text = util::wide(strings::say(Text::Suggestions, lang));
    let end = text.len() - 1;
    // No DT_RTLREADING: in a mirrored window it turns the line back around.
    let format = DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX;
    // SAFETY: the device context is the message's; the brush is deleted here.
    unsafe {
        let brush = CreateSolidBrush(fill);
        FillRect(item.hDC, &at, brush);
        let _ = DeleteObject(brush.into());
        SetBkMode(item.hDC, TRANSPARENT);
        SetTextColor(item.hDC, COLORREF(0x00FF_FFFF));
        DrawTextW(item.hDC, &mut text[..end], &mut at, format);
        if state & ODS_FOCUS.0 != 0 && state & ODS_NOFOCUSRECT.0 == 0 {
            let _ = InflateRect(&mut at, -3, -3);
            SetTextColor(item.hDC, COLORREF(0));
            let _ = DrawFocusRect(item.hDC, &at);
        }
    }
}

unsafe extern "system" fn window_proc(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match message {
        WM_SIZE => {
            arrange(window);
            move_picture(window);
        }
        WM_TIMER if wparam.0 == PICTURE_TIMER => draw_picture(window),
        WM_DRAWITEM if wparam.0 == ID_SHARE as usize => {
            // SAFETY: for this message lparam points to this structure.
            let item = unsafe { &*(lparam.0 as *const DRAWITEMSTRUCT) };
            let lang = STATE.with_borrow(|state| state.lang);
            let label = get_text(window, ID_SHARE);
            share::draw(item, &label, lang == Lang::Arabic, DPI.get());
            return LRESULT(1);
        }
        WM_DRAWITEM if wparam.0 == ID_SUGGEST as usize => {
            // SAFETY: for this message lparam points to this structure.
            draw_suggest(unsafe { &*(lparam.0 as *const DRAWITEMSTRUCT) });
            return LRESULT(1);
        }
        // Animation effects or Sticky Keys may have been changed in Windows.
        WM_SETTINGCHANGE => {
            show_sticky(window);
            move_picture(window);
        }
        // The many-line box keeps Tab to itself and asks its parent to move
        // on; only a real dialog would do that for us.
        WM_NEXTDLGCTL => {
            // SAFETY: the window and its controls are ours.
            unsafe {
                if let Ok(next) = GetNextDlgTabItem(window, Some(GetFocus()), wparam.0 != 0) {
                    let _ = SetFocus(Some(next));
                }
            }
        }
        // Moved to a screen with another scale: Windows says where to go.
        WM_DPICHANGED => {
            // SAFETY: for this message lparam points to a RECT.
            let to = unsafe { *(lparam.0 as *const RECT) };
            let (width, height) = measure(window, (wparam.0 as u32) & 0xFFFF, Some(&to));
            set_font(window, DPI.get());
            // As large as Windows says, within that screen.
            let work = work_area(window, Some(&to)).unwrap_or(to);
            let width = (to.right - to.left).min(work.right - work.left).max(width);
            let height = (to.bottom - to.top).min(work.bottom - work.top).max(height);
            let top = to.top.min(work.bottom - height).max(work.top);
            // SAFETY: the window is ours.
            let _ = unsafe {
                SetWindowPos(
                    window,
                    None,
                    to.left,
                    top,
                    width,
                    height,
                    SWP_NOZORDER | SWP_NOACTIVATE,
                )
            };
            arrange(window);
            move_picture(window);
        }
        WM_GETMINMAXINFO => {
            let (x, y) = LEAST.get();
            if x > 0 {
                // SAFETY: for this message lparam points to this structure.
                let limits = unsafe { &mut *(lparam.0 as *mut MINMAXINFO) };
                limits.ptMinTrackSize = POINT { x, y };
            }
        }
        // Windows would leave the keyboard with no control after Alt+Tab.
        WM_ACTIVATE => {
            if (wparam.0 as u32) & 0xFFFF == WA_INACTIVE {
                // SAFETY: no arguments.
                let focused = unsafe { GetFocus() };
                // SAFETY: any handle may be asked about.
                if unsafe { IsChild(window, focused) }.as_bool() {
                    LAST_FOCUS.set(focused.0 as isize);
                }
            }
            // SAFETY: passing on what we were given.
            return unsafe { DefWindowProcW(window, message, wparam, lparam) };
        }
        WM_SETFOCUS => restore_focus(window),
        // A line was chosen in one of the lists of the Keys page.
        WM_COMMAND if (wparam.0 >> 16) as u32 == CBN_SELCHANGE => {
            let id = (wparam.0 & 0xFFFF) as i32;
            if let Some((which, list, own, _)) = lists().into_iter().find(|l| l.1 == id) {
                let at = send(window, list, CB_GETCURSEL, 0, 0);
                if usize::try_from(at)
                    .ok()
                    .and_then(|at| keys::choices(which).get(at).copied())
                    == Some(Choice::Own)
                {
                    // Nothing changes until a combination is typed and used.
                    set_text(window, ID_KEYS_MESSAGE, "");
                    show_own(window);
                } else {
                    set_keys(window, which, list, own);
                }
            }
        }
        // Buttons clicked, and the Enter and Esc keys. The boxes' own
        // notices have a non-zero high word.
        WM_COMMAND if (wparam.0 >> 16) == 0 => command(window, (wparam.0 & 0xFFFF) as i32),
        WM_NOTIFY => {
            // SAFETY: for this message lparam points to a header.
            let header = unsafe { *(lparam.0 as *const NMHDR) };
            if header.idFrom == ID_TABS as usize && header.code == TCN_SELCHANGE {
                let tab = match send(window, ID_TABS, TCM_GETCURSEL, 0, 0) {
                    1 => Tab::Shortcuts,
                    2 => Tab::Keys,
                    3 => Tab::About,
                    _ => Tab::HowTo,
                };
                STATE.with_borrow_mut(|state| state.tab = tab);
                if tab == Tab::Keys {
                    set_text(window, ID_KEYS_MESSAGE, "");
                    fill_keys(window);
                }
                show_page(window);
            } else if header.idFrom == ID_SUBTABS as usize && header.code == TCN_SELCHANGE {
                let index = send(window, ID_SUBTABS, TCM_GETCURSEL, 0, 0);
                let feature = usize::try_from(index)
                    .ok()
                    .and_then(|index| help::features(&options()).get(index).copied());
                if let Some(feature) = feature {
                    choose(window, feature);
                }
            } else if header.idFrom == ID_LIST as usize
                && header.code == LVN_ITEMCHANGED
                && let Some(entry) = selected(window)
            {
                set_text(window, ID_NAME, &entry.names.join(", "));
                set_text(window, ID_OUTPUT, &entry.text);
                set_text(window, ID_MESSAGE, "");
            }
        }
        WM_CLOSE => close(window),
        WM_DESTROY => {
            let controls: Vec<HWND> = CONTROLS
                .into_iter()
                .filter_map(|id| item(window, id))
                .collect();
            a11y::forget(&controls);
            WINDOW.set(0);
            LEAST.set((0, 0));
        }
        // SAFETY: passing on what we were given.
        _ => return unsafe { DefWindowProcW(window, message, wparam, lparam) },
    }
    LRESULT(0)
}
