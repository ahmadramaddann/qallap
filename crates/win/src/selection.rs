//! Reading the selected text.

/// Whether text copied by Ctrl+Insert can be trusted to be a real selection.
/// Editors that copy the whole line (or cell) when nothing is selected end it
/// with a line break.
pub fn usable_copy(text: &str) -> bool {
    !text.is_empty() && !text.ends_with(['\n', '\r'])
}

/// What copying a selection needs from the computer.
pub trait Clipboard {
    /// Changes whenever anything writes to the clipboard.
    fn sequence(&mut self) -> u32;
    /// Whether the selection is still waited for, and keys sent now would not
    /// mix with any the person is holding.
    fn still_wanted(&mut self) -> bool;
    /// Asks the program to copy its selection.
    fn copy(&mut self);
    fn read_text(&mut self) -> Option<String>;
    /// Puts back what was there before. False if the clipboard was busy.
    fn restore(&mut self) -> bool;
    /// We stopped waiting for the copy, which may still arrive.
    fn gave_up(&mut self);
    /// Waits [`STEP_MS`].
    fn pause(&mut self);
}

pub const STEP_MS: u64 = 10;
/// A copy that arrives after we stop waiting replaces the user's clipboard for
/// good, so wait well beyond the usual: one second.
const COPY_STEPS: u32 = 100;
/// Each attempt itself waits for the clipboard, so this is a couple of seconds.
const RESTORE_ATTEMPTS: u32 = 20;

/// Some programs write the clipboard twice for one copy, so it is watched this
/// long after it is put back.
const SECOND_WRITE_STEPS: u32 = 20;

/// Copies the selection, gives it to `answer`, and leaves the clipboard as it
/// was. The answer does not wait for the watching that follows.
pub fn copy_selection(clipboard: &mut impl Clipboard, answer: impl FnOnce(Option<String>)) {
    let before = clipboard.sequence();
    // Asked last: saving the clipboard can take any length of time.
    if !clipboard.still_wanted() {
        return answer(None);
    }
    clipboard.copy();
    let changed = (0..COPY_STEPS).any(|_| {
        clipboard.pause();
        clipboard.sequence() != before
    });
    if !changed {
        clipboard.gave_up();
        return answer(None);
    }
    let text = clipboard.read_text();
    put_back(clipboard);
    let mut seen = clipboard.sequence();
    answer(text.clone().filter(|text| usable_copy(text)));
    let Some(text) = text else { return };
    for _ in 0..SECOND_WRITE_STEPS {
        clipboard.pause();
        let now = clipboard.sequence();
        if now == seen {
            continue;
        }
        // Only the same text again is the program's second write. Anything
        // else was copied by the person meanwhile, and stays.
        match clipboard.read_text() {
            Some(again) if again == text => return put_back(clipboard),
            Some(_) => seen = now,
            // Still being written.
            None => {}
        }
    }
}

fn put_back(clipboard: &mut impl Clipboard) {
    for _ in 0..RESTORE_ATTEMPTS {
        if clipboard.restore() {
            break;
        }
        clipboard.pause();
    }
}

/// The most UTF-16 units read: enough to know a selection is over the limit.
pub const MAX_READ: i32 = 10_001;

#[cfg(windows)]
pub use sys::read_selection;

#[cfg(windows)]
mod sys {
    use std::thread::sleep;
    use std::time::Duration;

    use windows::Win32::System::DataExchange::GetClipboardSequenceNumber;
    use windows::Win32::System::Variant::{VARIANT, VT_BOOL};
    use windows::Win32::UI::Accessibility::{
        IUIAutomationTextPattern, UIA_IsReadOnlyAttributeId, UIA_TextPatternId,
    };

    use super::{Clipboard, MAX_READ, STEP_MS, copy_selection};
    use crate::clipboard::{self, LATE_COPY, OWN_USES, OwnUse};
    use crate::util;
    use crate::{focus, send};

    /// Gives `answer` the selected text, or `None` if there is none that can
    /// safely be typed over.
    pub fn read_selection(still_wanted: impl Fn() -> bool, answer: impl FnOnce(Option<String>)) {
        match by_accessibility() {
            Ok(selection) => answer(selection),
            Err(()) => by_copying(still_wanted, answer),
        }
    }

    /// `Err` when the program does not offer its text this way.
    fn by_accessibility() -> Result<Option<String>, ()> {
        let automation = focus::automation().ok_or(())?;
        // SAFETY: COM calls on valid objects.
        unsafe {
            let element = automation.GetFocusedElement().map_err(drop)?;
            let pattern: IUIAutomationTextPattern = element
                .GetCurrentPatternAs(UIA_TextPatternId)
                .map_err(drop)?;
            let ranges = pattern.GetSelection().map_err(drop)?;
            // Several ranges, such as a column selection, cannot be typed over.
            if ranges.Length().map_err(drop)? != 1 {
                return Ok(None);
            }
            let range = ranges.GetElement(0).map_err(drop)?;
            // Typing into read-only text would be taken as shortcut keys.
            if range
                .GetAttributeValue(UIA_IsReadOnlyAttributeId)
                .is_ok_and(|value| is_true(&value))
            {
                return Ok(None);
            }
            let text = range.GetText(MAX_READ).map_err(drop)?.display().to_string();
            Ok((!text.is_empty()).then_some(text))
        }
    }

    fn is_true(value: &VARIANT) -> bool {
        // SAFETY: the type tag says which member of the union is set.
        unsafe {
            let inner = &value.Anonymous.Anonymous;
            inner.vt == VT_BOOL && inner.Anonymous.boolVal.as_bool()
        }
    }

    struct System<F> {
        before: clipboard::Snapshot,
        still_wanted: F,
    }

    impl<F: Fn() -> bool> Clipboard for System<F> {
        fn sequence(&mut self) -> u32 {
            // SAFETY: no arguments.
            unsafe { GetClipboardSequenceNumber() }
        }
        fn still_wanted(&mut self) -> bool {
            (self.still_wanted)() && util::no_modifier_down()
        }
        fn copy(&mut self) {
            send::send(&send::plan_copy(), send::TAG_OWN);
        }
        fn read_text(&mut self) -> Option<String> {
            clipboard::read_text()
        }
        fn restore(&mut self) -> bool {
            clipboard::restore(&self.before)
        }
        fn gave_up(&mut self) {
            LATE_COPY.expect(util::now_ms());
        }
        fn pause(&mut self) {
            sleep(Duration::from_millis(STEP_MS));
        }
    }

    /// Copies with Ctrl+Insert. If the clipboard cannot be saved completely,
    /// it is left alone.
    fn by_copying(still_wanted: impl Fn() -> bool, answer: impl FnOnce(Option<String>)) {
        // Neither the selection nor what is put back is something the user copied.
        let _own = OwnUse::of(&OWN_USES);
        let Some(before) = clipboard::snapshot() else {
            return answer(None);
        };
        copy_selection(
            &mut System {
                before,
                still_wanted,
            },
            answer,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The answer `copy_selection` gives.
    fn copy(clipboard: &mut impl Clipboard) -> Option<String> {
        let mut answered = None;
        copy_selection(clipboard, |text| answered = Some(text));
        answered.expect("an answer")
    }

    /// A clipboard holding "mine", and a program that copies "theirs".
    struct Fake {
        holds: &'static str,
        /// Pauses after being asked before the copy arrives.
        copy_after: u32,
        /// Restores that find the clipboard held by someone else.
        busy_restores: u32,
        waited: Option<u32>,
        sequence: u32,
        gave_up: bool,
        wanted: bool,
    }

    impl Fake {
        fn new(copy_after: u32, busy_restores: u32) -> Self {
            Self {
                holds: "mine",
                copy_after,
                busy_restores,
                waited: None,
                sequence: 7,
                gave_up: false,
                wanted: true,
            }
        }
    }

    impl Clipboard for Fake {
        fn sequence(&mut self) -> u32 {
            self.sequence
        }
        fn still_wanted(&mut self) -> bool {
            self.wanted
        }
        fn copy(&mut self) {
            self.waited = Some(0);
        }
        fn read_text(&mut self) -> Option<String> {
            Some(self.holds.to_owned())
        }
        fn restore(&mut self) -> bool {
            if self.busy_restores > 0 {
                self.busy_restores -= 1;
                return false;
            }
            self.holds = "mine";
            self.sequence += 1;
            true
        }
        fn gave_up(&mut self) {
            self.gave_up = true;
        }
        fn pause(&mut self) {
            if let Some(waited) = &mut self.waited {
                *waited += 1;
                if *waited == self.copy_after {
                    self.holds = "theirs";
                    self.sequence += 1;
                }
            }
        }
    }

    /// The program copies when it gets to it, whether anyone still waits.
    fn after_a_while(clipboard: &mut Fake) {
        for _ in 0..500 {
            clipboard.pause();
        }
    }

    #[test]
    fn the_clipboard_is_put_back_after_copying() {
        let mut clipboard = Fake::new(2, 0);
        assert_eq!(copy(&mut clipboard).as_deref(), Some("theirs"));
        assert_eq!(clipboard.holds, "mine");
    }

    /// Word, remote desktops and busy computers can take most of a second.
    #[test]
    fn a_slow_copy_does_not_cost_the_clipboard() {
        let mut clipboard = Fake::new(80, 0);
        copy(&mut clipboard);
        after_a_while(&mut clipboard);
        assert_eq!(clipboard.holds, "mine");
    }

    /// Clipboard managers open the clipboard just after it changes.
    #[test]
    fn restoring_is_tried_again_while_the_clipboard_is_busy() {
        let mut clipboard = Fake::new(2, 5);
        copy(&mut clipboard);
        after_a_while(&mut clipboard);
        assert_eq!(clipboard.holds, "mine");
    }

    /// Nothing was selected: the clipboard is not rewritten for nothing.
    #[test]
    fn nothing_copied_leaves_the_clipboard_alone() {
        let mut clipboard = Fake::new(u32::MAX, 0);
        assert_eq!(copy(&mut clipboard), None);
        assert_eq!(clipboard.sequence, 7);
    }

    /// A copy that arrives now must not pass for one the user made.
    #[test]
    fn a_copy_given_up_on_is_reported() {
        let mut clipboard = Fake::new(150, 0);
        assert_eq!(copy(&mut clipboard), None);
        assert!(clipboard.gave_up);
        let mut clipboard = Fake::new(2, 0);
        copy(&mut clipboard);
        assert!(!clipboard.gave_up);
    }

    /// The person has moved on, and may be holding Ctrl for their own copy:
    /// the keys that ask for ours would let go of it.
    #[test]
    fn a_request_nobody_waits_for_presses_no_keys() {
        let mut clipboard = Fake::new(2, 0);
        clipboard.wanted = false;
        assert_eq!(copy(&mut clipboard), None);
        assert_eq!(clipboard.waited, None, "asked to copy");
        assert!(!clipboard.gave_up);
    }

    /// Editors such as VS Code copy the whole line when nothing is selected,
    /// and Excel copies the cell. Typing that back would change unasked text.
    #[test]
    fn a_copied_whole_line_or_cell_is_not_a_selection() {
        assert!(usable_copy("hello"));
        assert!(usable_copy("two\r\nlines"));
        assert!(!usable_copy("a whole line\r\n"));
        assert!(!usable_copy("cell\n"));
        assert!(!usable_copy(""));
    }

    /// WIN-9: some programs write the clipboard twice for one copy.
    #[test]
    fn a_second_write_does_not_cost_the_clipboard() {
        struct Twice(Fake);
        impl Clipboard for Twice {
            fn sequence(&mut self) -> u32 {
                self.0.sequence()
            }
            fn still_wanted(&mut self) -> bool {
                self.0.still_wanted()
            }
            fn copy(&mut self) {
                self.0.copy();
            }
            fn read_text(&mut self) -> Option<String> {
                self.0.read_text()
            }
            fn restore(&mut self) -> bool {
                self.0.restore()
            }
            fn gave_up(&mut self) {
                self.0.gave_up();
            }
            fn pause(&mut self) {
                self.0.pause();
                if self.0.waited == Some(5) {
                    self.0.holds = "theirs";
                    self.0.sequence += 1;
                }
            }
        }
        let mut clipboard = Twice(Fake::new(2, 0));
        assert_eq!(copy(&mut clipboard).as_deref(), Some("theirs"));
        // The second write comes now, if it has not already.
        for _ in 0..20 {
            clipboard.pause();
        }
        assert_eq!(clipboard.0.holds, "mine");
    }

    /// The keyboard is held until the answer: it must not wait for the watch.
    #[test]
    fn the_answer_does_not_wait_for_a_second_write() {
        let mut clipboard = Watched::new(u32::MAX, "");
        let pauses = clipboard.pauses.clone();
        let mut answered_after = None;
        copy_selection(&mut clipboard, |_| answered_after = Some(pauses.get()));
        assert_eq!(answered_after, Some(2));
        assert_eq!(pauses.get(), 2 + SECOND_WRITE_STEPS);
    }

    /// A copy the person makes just after the conversion is theirs to keep.
    #[test]
    fn a_copy_made_while_watching_stays() {
        let mut clipboard = Watched::new(5, "new");
        copy(&mut clipboard);
        assert_eq!(clipboard.inner.holds, "new");
    }

    /// Writes `then` to the clipboard at pause `at`, counting the pauses.
    struct Watched {
        inner: Fake,
        pauses: std::rc::Rc<std::cell::Cell<u32>>,
        at: u32,
        then: &'static str,
    }

    impl Watched {
        fn new(at: u32, then: &'static str) -> Self {
            Self {
                inner: Fake::new(2, 0),
                pauses: Default::default(),
                at,
                then,
            }
        }
    }

    impl Clipboard for Watched {
        fn sequence(&mut self) -> u32 {
            self.inner.sequence()
        }
        fn still_wanted(&mut self) -> bool {
            self.inner.still_wanted()
        }
        fn copy(&mut self) {
            self.inner.copy();
        }
        fn read_text(&mut self) -> Option<String> {
            self.inner.read_text()
        }
        fn restore(&mut self) -> bool {
            self.inner.restore()
        }
        fn gave_up(&mut self) {
            self.inner.gave_up();
        }
        fn pause(&mut self) {
            self.inner.pause();
            self.pauses.set(self.pauses.get() + 1);
            if self.pauses.get() == self.at {
                self.inner.holds = self.then;
                self.inner.sequence += 1;
            }
        }
    }
}
