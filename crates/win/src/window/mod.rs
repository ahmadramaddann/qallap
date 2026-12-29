//! The window: the shortcuts, a box to try them in, and the keys. It runs on
//! the tray's thread.

use qallap_core::shortcuts::clean_name;
use qallap_core::shortcuts::{LocalTime, fill};
use qallap_core::shortcuts_doc::Entry;

/// Each shortcut as it is typed, and what comes out now.
pub fn rows(entries: &[Entry], now: LocalTime) -> Vec<(String, String)> {
    entries
        .iter()
        .map(|entry| {
            let typed = format!("={}", entry.names.join(", "));
            (typed, fill(&entry.text, now))
        })
        .collect()
}

/// The window's pages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Shortcuts,
    HowTo,
    Keys,
    About,
}

/// Whether the pictures should be moving: only on the page that shows them,
/// with the window on screen and Windows' animation effects on.
pub fn animates(tab: Tab, minimized: bool, effects_on: bool) -> bool {
    tab == Tab::HowTo && !minimized && effects_on
}

/// Whether what is in the name box still names the shortcut with these names,
/// so that Enter may save over it.
pub fn keeps_a_name(names: &[String], typed: &str) -> bool {
    typed
        .split([',', '،'])
        .map(clean_name)
        .any(|typed| names.contains(&typed))
}

/// Whether the boxes hold a shortcut that is not in the file, which closing the
/// window would lose.
pub fn unsaved(name: &str, output: &str, entries: &[Entry]) -> bool {
    let typed = !name.trim().is_empty() || !output.trim().is_empty();
    typed
        && !entries
            .iter()
            .any(|entry| entry.names.join(", ") == name && entry.text == output)
}

/// The window's size at 96 dpi: as it likes to be, and the least height at which
/// every page still has its place.
pub const WIDTH: i32 = 600;
pub const HEIGHT: i32 = 540;
pub const LEAST_HEIGHT: i32 = 470;

/// The scale to draw at, and the height of the window's inside at 96 dpi, so
/// that it all stays on a screen of `dpi` with `width` by `height` pixels left
/// inside the frame. The height gives way first; the letters only after it.
pub fn fit(dpi: u32, width: i32, height: i32) -> (u32, i32) {
    let most = |room: i32, size: i32| (room.max(0) * 96 / size) as u32;
    let used = dpi
        .min(most(height, LEAST_HEIGHT))
        .min(most(width, WIDTH))
        // Smaller letters than this cannot be read.
        .max(dpi.min(72));
    let tall = (height * 96 / used as i32).clamp(LEAST_HEIGHT, HEIGHT);
    (used, tall)
}

/// A size given for a 96 dpi screen, on a screen of `dpi`.
pub fn scale(size: i32, dpi: u32) -> i32 {
    (size * dpi as i32 + 48) / 96
}

pub mod keys;

#[cfg(windows)]
mod a11y;
#[cfg(windows)]
mod ask;
#[cfg(windows)]
mod canvas;
#[cfg(windows)]
mod share;
#[cfg(windows)]
mod suggest;
#[cfg(windows)]
mod sys;
#[cfg(windows)]
pub use sys::{handle_message, may_close, set_layouts, set_options, show, tick};

#[cfg(test)]
mod tests {
    use qallap_core::shortcuts::LocalTime;
    use qallap_core::shortcuts_doc::ShortcutsDoc;

    use super::*;

    #[test]
    fn the_timer_runs_only_when_it_can_be_seen() {
        assert!(animates(Tab::HowTo, false, true));
        assert!(!animates(Tab::Shortcuts, false, true));
        assert!(!animates(Tab::HowTo, true, true));
        assert!(!animates(Tab::HowTo, false, false));
    }

    #[test]
    fn sizes_follow_the_screen_scale() {
        assert_eq!(scale(100, 96), 100);
        assert_eq!(scale(100, 144), 150);
        assert_eq!(scale(10, 120), 13);
    }

    #[test]
    fn only_what_is_not_in_the_file_is_unsaved() {
        let entries = ShortcutsDoc::parse("d, date = {date}\n").entries();
        assert!(!unsaved("", "  ", &entries));
        // A chosen row fills the boxes with what is already saved.
        assert!(!unsaved("d, date", "{date}", &entries));
        assert!(unsaved("d, date", "{date} {time}", &entries));
        assert!(unsaved("x", "", &entries));
        assert!(unsaved("", "a long text", &entries));
    }

    #[test]
    fn the_window_fits_the_screen_it_is_on() {
        // Room to spare: as it likes to be.
        assert_eq!(fit(96, 1900, 1000), (96, HEIGHT));
        // 1080 lines at 200%: a little less large, and at its least height.
        let (dpi, tall) = fit(192, 3800, 906);
        assert_eq!((dpi, tall), (185, LEAST_HEIGHT));
        assert!(scale(tall, dpi) <= 906);
        // 768 lines at 125%: the letters stay, the height gives way.
        let (dpi, tall) = fit(120, 1350, 660);
        assert_eq!((dpi, tall), (120, 528));
        for (dpi, width, height) in [(144, 1340, 638), (240, 1890, 940), (288, 3800, 2000)] {
            let (used, tall) = fit(dpi, width, height);
            assert!(used <= dpi);
            assert!(scale(tall, used) <= height + 2, "{dpi} {width} {height}");
            assert!(scale(WIDTH, used) <= width + 2, "{dpi} {width} {height}");
        }
    }

    #[test]
    fn a_row_shows_what_to_type_and_what_comes_out() {
        let now = LocalTime {
            year: 2026,
            month: 12,
            day: 23,
            hour: 9,
            minute: 5,
        };
        let doc = ShortcutsDoc::parse("# x\nd, date = {date}\nسلام = أهلًا\n");
        assert_eq!(
            rows(&doc.entries(), now),
            [
                ("=d, date".to_owned(), "23/12/2026".to_owned()),
                ("=سلام".to_owned(), "أهلًا".to_owned()),
            ]
        );
    }

    #[test]
    fn enter_saves_over_a_row_only_while_it_keeps_one_of_its_names() {
        let names = ["d".to_owned(), "date".to_owned()];
        assert!(keeps_a_name(&names, "d, date"));
        assert!(keeps_a_name(&names, " date "));
        assert!(keeps_a_name(&names, "x، d"));
        // With the direction mark that comes along with pasted text.
        assert!(keeps_a_name(&names, "\u{200F}date"));
        // A new name typed while the row is still selected is a new shortcut.
        assert!(!keeps_a_name(&names, "ج"));
        assert!(!keeps_a_name(&names, ""));
    }
}
