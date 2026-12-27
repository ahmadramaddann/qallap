//! `core`'s [`Session`](qallap_core::session::Session) behind plain functions
//! that take and return numbers, for the GNOME extension to call.
//!
//! Every function that can lead to a job empties the buffer first and leaves at
//! most one job in it; `door.rs` describes its form. Times are in milliseconds.

use std::cell::RefCell;

use door::Door;
use qallap_core::shortcuts::LocalTime;

mod door;
mod keymap;
mod tables;
mod window;

thread_local! {
    static DOOR: RefCell<Option<Door>> = const { RefCell::new(None) };
}

/// Runs `f` on the door. Without one this panics, which JavaScript sees as an
/// error and stops.
fn with<T>(f: impl FnOnce(&mut Door) -> T) -> T {
    DOOR.with_borrow_mut(|door| f(door.as_mut().expect("qallap_new was not called")))
}

/// Starts again with this pair of layouts. Returns 0 if they cannot be used.
#[unsafe(no_mangle)]
pub extern "C" fn qallap_new(a: u32, b: u32) -> u32 {
    let door = Door::new(a, b);
    let made = door.is_some();
    DOOR.set(door);
    made.into()
}

/// Returns 0 to pass the key on, 1 to hold it, 2 to type the job's text instead.
#[unsafe(no_mangle)]
pub extern "C" fn qallap_key(
    code: u32,
    down: u32,
    caps: u32,
    ms: f64,
    origin: u32,
    layout: u32,
) -> u32 {
    with(|door| door.key(code, down != 0, caps != 0, ms, origin, layout))
}

#[unsafe(no_mangle)]
pub extern "C" fn qallap_field(kind: u32) {
    with(|door| door.field(kind));
}

#[unsafe(no_mangle)]
pub extern "C" fn qallap_interrupt(ms: f64) {
    with(|door| door.interrupt(ms));
}

#[unsafe(no_mangle)]
pub extern "C" fn qallap_tick(ms: f64) {
    with(|door| door.tick(ms));
}

#[unsafe(no_mangle)]
pub extern "C" fn qallap_done(ticket: u32, ms: f64) {
    with(|door| door.done(ticket, ms));
}

#[unsafe(no_mangle)]
pub extern "C" fn qallap_abandon(ticket: u32, ms: f64) {
    with(|door| door.abandon(ticket, ms));
}

thread_local! {
    static TEXT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

/// Makes room for `length` bytes of UTF-8 to be handed to the next call that
/// reads text, and returns where to write them.
#[unsafe(no_mangle)]
pub extern "C" fn qallap_text(length: usize) -> *mut u8 {
    TEXT.with_borrow_mut(|text| {
        text.clear();
        text.resize(length, 0);
        text.as_mut_ptr()
    })
}

/// Answers job `ticket` with the selected text written at [`qallap_text`].
#[unsafe(no_mangle)]
pub extern "C" fn qallap_selection(ticket: u32, ms: f64) {
    let bytes = TEXT.take();
    let text = String::from_utf8_lossy(&bytes);
    with(|door| door.selection(ticket, &text, ms));
}

/// Answers job `ticket` with the shortcuts file written at [`qallap_text`], or,
/// with `found` 0, says there is none.
#[unsafe(no_mangle)]
pub extern "C" fn qallap_lookup(
    ticket: u32,
    found: u32,
    year: u32,
    month: u32,
    day: u32,
    hour: u32,
    minute: u32,
    ms: f64,
) {
    let bytes = TEXT.take();
    let file = (found != 0).then(|| String::from_utf8_lossy(&bytes));
    let time = LocalTime {
        year: year as u16,
        month: month as u8,
        day: day as u8,
        hour: hour as u8,
        minute: minute as u8,
    };
    with(|door| door.lookup(ticket, file.as_deref(), time, ms));
}

#[unsafe(no_mangle)]
pub extern "C" fn qallap_release_all() {
    with(Door::release_all);
}

/// Returns 1 if now paused.
#[unsafe(no_mangle)]
pub extern "C" fn qallap_toggle_pause(ms: f64) -> u32 {
    with(|door| door.toggle_pause(ms)).into()
}

/// The ticket of the only job still allowed to type.
#[unsafe(no_mangle)]
pub extern "C" fn qallap_live() -> u32 {
    with(|door| door.live())
}

#[unsafe(no_mangle)]
pub extern "C" fn qallap_busy() -> u32 {
    with(|door| door.busy()).into()
}

#[unsafe(no_mangle)]
pub extern "C" fn qallap_out() -> *const u8 {
    with(|door| door.out().as_ptr())
}

#[unsafe(no_mangle)]
pub extern "C" fn qallap_out_len() -> usize {
    with(|door| door.out().len())
}

thread_local! {
    static SAID: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

/// The three texts handed in through [`qallap_text`]: the first of `first`
/// bytes, the second of `second`, and the rest.
fn texts(first: usize, second: usize) -> [String; 3] {
    let bytes = TEXT.take();
    let first = first.min(bytes.len());
    let second = first.saturating_add(second).min(bytes.len());
    [&bytes[..first], &bytes[first..second], &bytes[second..]]
        .map(|part| String::from_utf8_lossy(part).into_owned())
}

/// Keeps an answer for the window and returns its length; [`qallap_said`] says
/// where it is.
fn say(answer: String) -> usize {
    let length = answer.len();
    SAID.set(answer.into_bytes());
    length
}

#[unsafe(no_mangle)]
pub extern "C" fn qallap_said() -> *const u8 {
    SAID.with_borrow(|said| said.as_ptr())
}

/// The rows of the file handed in.
#[unsafe(no_mangle)]
pub extern "C" fn qallap_rows(year: u32, month: u32, day: u32, hour: u32, minute: u32) -> usize {
    let [_, _, file] = texts(0, 0);
    let time = LocalTime {
        year: year as u16,
        month: month as u8,
        day: day as u8,
        hour: hour as u8,
        minute: minute as u8,
    };
    say(window::rows(&file, time))
}

/// `what`: 0 add, 1 change the shortcut on `line`, 2 remove it. The texts are
/// the names, the text and the file; `a` and `b` are the layouts' numbers.
#[unsafe(no_mangle)]
pub extern "C" fn qallap_edit(
    what: u32,
    line: u32,
    a: u32,
    b: u32,
    names: usize,
    text: usize,
) -> usize {
    let [names, text, file] = texts(names, text);
    let line = line as usize;
    let what = match what {
        0 => window::Edit::Add,
        1 => window::Edit::Change(line),
        _ => window::Edit::Remove(line),
    };
    say(window::edit(
        what,
        &names,
        &text,
        &file,
        window::layouts(a, b).as_ref(),
    ))
}

#[unsafe(no_mangle)]
pub extern "C" fn qallap_offers() -> usize {
    let [_, _, file] = texts(0, 0);
    say(window::offers(&file))
}

#[unsafe(no_mangle)]
pub extern "C" fn qallap_settings() -> usize {
    let [_, _, file] = texts(0, 0);
    say(window::settings(&file))
}

/// The settings file with a key set; the texts are the key, the value and the
/// file.
#[unsafe(no_mangle)]
pub extern "C" fn qallap_set(key: usize, value: usize) -> usize {
    let [key, value, file] = texts(key, value);
    say(window::with_setting(&key, &value, &file))
}
