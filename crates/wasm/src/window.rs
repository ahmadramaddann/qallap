//! What the GNOME window asks: the shortcuts file as rows, changes to it, and
//! the settings. Text comes in through [`crate::qallap_text`] as `first`,
//! `second` and the file, one after another; answers leave as JSON.

use std::fmt::Write;

use qallap_core::engine::{LayoutId, Layouts};
use qallap_core::settings::{Language, parse_settings, set_setting};
use qallap_core::share;
use qallap_core::shortcuts::{EXAMPLE, LocalTime, fill};
use qallap_core::shortcuts_doc::{Refusal, ShortcutsDoc};
use qallap_core::suggestions::{self, GROUPS};

use crate::tables;

/// The layouts with these numbers, so that names which the same keys type are
/// seen as one. `None` if we do not have them.
pub fn layouts(a: u32, b: u32) -> Option<Layouts> {
    let side = |number: u32| Some((LayoutId(u64::from(number)), tables::table(number)?));
    Some(Layouts {
        a: side(a)?,
        b: side(b)?,
    })
}

fn quoted(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if c < ' ' => {
                let _ = write!(out, "\\u{:04x}", u32::from(c));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn list(parts: impl Iterator<Item = String>) -> String {
    format!("[{}]", parts.collect::<Vec<_>>().join(","))
}

/// The shortcuts in the file: the line of each, what its boxes hold, and what
/// it gives now.
pub fn rows(file: &str, now: LocalTime) -> String {
    let rows = ShortcutsDoc::parse(file)
        .entries()
        .into_iter()
        .map(|entry| {
            format!(
                "{{\"line\":{},\"names\":{},\"text\":{},\"shown\":{}}}",
                entry.line,
                quoted(&entry.names.join(", ")),
                quoted(&entry.text),
                quoted(&fill(&entry.text, now)),
            )
        });
    list(rows)
}

/// A change asked for in the window.
#[derive(Debug, Clone, Copy)]
pub enum Edit {
    Add,
    Change(usize),
    Remove(usize),
}

/// The whole file after the change, or why it was not made in both languages.
pub fn edit(what: Edit, names: &str, text: &str, file: &str, layouts: Option<&Layouts>) -> String {
    let mut doc = ShortcutsDoc::parse(file);
    let done: Result<(), Refusal> = match what {
        Edit::Add => doc.add(names, text, layouts),
        Edit::Change(line) => doc.change(line, names, text, layouts),
        Edit::Remove(line) => doc.remove(line),
    };
    match done {
        Ok(()) => format!("{{\"file\":{}}}", quoted(&doc.to_text())),
        Err(why) => format!(
            "{{\"ar\":{},\"en\":{}}}",
            quoted(&why.message(true)),
            quoted(&why.message(false)),
        ),
    }
}

/// The examples for a new file, and the suggestions that can still be added to
/// this one.
pub fn offers(file: &str) -> String {
    let groups = GROUPS.iter().map(|group| {
        let items = group
            .items
            .iter()
            .filter(|(name, text)| suggestions::free(file, name, text))
            .map(|&(name, text)| list([quoted(name), quoted(text)].into_iter()));
        format!(
            "{{\"ar\":{},\"en\":{},\"items\":{}}}",
            quoted(group.title(true)),
            quoted(group.title(false)),
            list(items),
        )
    });
    format!(
        "{{\"example\":{},\"groups\":{},\"mail\":{},\"share\":{{\"ar\":{},\"en\":{}}}}}",
        quoted(EXAMPLE),
        list(groups),
        quoted(share::MAIL),
        quoted(&share::message(true)),
        quoted(&share::message(false)),
    )
}

/// The two settings Ubuntu has.
pub fn settings(file: &str) -> String {
    let (settings, _) = parse_settings(file);
    let language = match settings.language {
        Language::Auto => "auto",
        Language::Arabic => "ar",
        Language::English => "en",
    };
    format!(
        "{{\"language\":\"{language}\",\"startPaused\":{}}}",
        settings.start_paused
    )
}

pub fn with_setting(key: &str, value: &str, file: &str) -> String {
    format!("{{\"file\":{}}}", quoted(&set_setting(file, key, value)))
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: LocalTime = LocalTime {
        year: 2026,
        month: 12,
        day: 27,
        hour: 9,
        minute: 5,
    };

    #[test]
    fn rows_show_what_comes_out_and_escape_what_json_cannot_hold() {
        let rows = rows("# mine\nd = {date} \"a\\b\"\t.\n", NOW);
        assert_eq!(
            rows,
            "[{\"line\":1,\"names\":\"d\",\"text\":\"{date} \\\"a\\\\b\\\"\\u0009.\",\
             \"shown\":\"27/12/2026 \\\"a\\\\b\\\"\\u0009.\"}]"
        );
    }

    #[test]
    fn a_change_touches_only_its_line() {
        let file = "# mine\r\na = one\r\n";
        assert_eq!(
            edit(Edit::Add, "b", "two", file, None),
            "{\"file\":\"# mine\\u000d\\u000aa = one\\u000d\\u000ab = two\\u000d\\u000a\"}"
        );
        assert_eq!(
            edit(Edit::Remove(1), "", "", file, None),
            "{\"file\":\"# mine\\u000d\\u000a\"}"
        );
    }

    #[test]
    fn names_the_same_keys_type_are_refused() {
        // `شم` is typed with the keys of `al`.
        let pair = layouts(1, 3);
        let refused = edit(Edit::Add, "شم", "x", "al = y\n", pair.as_ref());
        assert!(
            refused.contains("\"en\":\"\\\"شم\\\" is already used"),
            "{refused}"
        );
    }

    #[test]
    fn a_suggestion_in_use_is_not_offered() {
        assert!(offers("").contains("[\"@g\",\"@gmail.com\"]"));
        assert!(!offers("@g = mine\n").contains("\"@g\""));
    }

    #[test]
    fn settings_are_read_and_written() {
        assert_eq!(
            settings(""),
            "{\"language\":\"auto\",\"startPaused\":false}"
        );
        assert_eq!(
            settings("language = ar\nstart-paused = yes\n"),
            "{\"language\":\"ar\",\"startPaused\":true}"
        );
        assert_eq!(
            with_setting("start-paused", "no", "start-paused = yes\n"),
            "{\"file\":\"start-paused = no\\u000a\"}"
        );
    }
}
