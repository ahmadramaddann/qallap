//! Editing the shortcuts file line by line: only the line concerned changes.
//! Comments, lines we do not understand, order and line endings stay.

use crate::engine::{Layouts, MAX_EXPANSION_CHARS, names_collide};
use crate::shortcuts::{LocalTime, clean_name, fill, parse_line};

/// One shortcut and the line it is on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub line: usize,
    pub names: Vec<String>,
    pub text: String,
}

/// Why a change was not made.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    EmptyName,
    /// Has a space or `=`, or starts with `#`.
    BadName(String),
    /// Neither layout can type all of it.
    Untypeable(String),
    /// Another shortcut is typed with the same keys.
    Taken(String),
    EmptyText,
    LineBreak,
    TooLong,
    NoSuchLine,
}

impl Refusal {
    /// What to tell the person.
    pub fn message(&self, arabic: bool) -> String {
        let pick = |ar: &str, en: &str| if arabic { ar } else { en }.to_owned();
        match self {
            Refusal::EmptyName => pick("اكتب الاختصار.", "Type the shortcut."),
            Refusal::BadName(name) if arabic => {
                format!("«{name}»: الاختصار بلا مسافات ولا = ولا يبدأ بـ #.")
            }
            Refusal::BadName(name) => format!("\"{name}\": no spaces or =, and no # at the start."),
            Refusal::Untypeable(name) if arabic => {
                format!("«{name}» لا تكتبه لوحة المفاتيح: استعمل حروف لغة واحدة.")
            }
            Refusal::Untypeable(name) => {
                format!("\"{name}\" cannot be typed: use the letters of one language.")
            }
            Refusal::Taken(name) if arabic => format!("«{name}» مستعمل في اختصار آخر."),
            Refusal::Taken(name) => format!("\"{name}\" is already used by another shortcut."),
            Refusal::EmptyText => pick("اكتب النص الذي يظهر.", "Give the text that should appear."),
            Refusal::LineBreak => pick("النص سطر واحد.", "The text must be one line."),
            Refusal::TooLong => pick(
                "النص أطول من 1000 حرف.",
                "The text is over 1000 characters.",
            ),
            Refusal::NoSuchLine => pick("لم يعد هذا السطر موجودًا.", "That row is no longer there."),
        }
    }
}

#[derive(Debug, Clone)]
pub struct ShortcutsDoc {
    bom: bool,
    /// Each line and its ending.
    lines: Vec<(String, &'static str)>,
}

impl ShortcutsDoc {
    pub fn parse(src: &str) -> Self {
        let rest = src.strip_prefix('\u{feff}');
        let lines = rest
            .unwrap_or(src)
            .split_inclusive('\n')
            .map(|line| {
                let (line, ending) = match line.strip_suffix('\n') {
                    Some(line) => match line.strip_suffix('\r') {
                        Some(line) => (line, "\r\n"),
                        None => (line, "\n"),
                    },
                    None => (line, ""),
                };
                (line.to_owned(), ending)
            })
            .collect();
        Self {
            bom: rest.is_some(),
            lines,
        }
    }

    pub fn to_text(&self) -> String {
        let mut text = String::from(if self.bom { "\u{feff}" } else { "" });
        for (line, ending) in &self.lines {
            text.push_str(line);
            text.push_str(ending);
        }
        text
    }

    pub fn entries(&self) -> Vec<Entry> {
        self.lines
            .iter()
            .enumerate()
            .filter_map(|(line, (content, _))| {
                let shortcut = parse_line(content)?;
                Some(Entry {
                    line,
                    names: shortcut.names,
                    text: shortcut.text,
                })
            })
            .collect()
    }

    pub fn add(
        &mut self,
        names: &str,
        text: &str,
        layouts: Option<&Layouts>,
    ) -> Result<(), Refusal> {
        let new = self.line_for(names, text, None, layouts)?;
        let ending = self
            .lines
            .iter()
            .map(|&(_, ending)| ending)
            .find(|ending| !ending.is_empty())
            .unwrap_or("\n");
        if let Some(last) = self.lines.last_mut()
            && last.1.is_empty()
        {
            last.1 = ending;
        }
        self.lines.push((new, ending));
        Ok(())
    }

    pub fn change(
        &mut self,
        line: usize,
        names: &str,
        text: &str,
        layouts: Option<&Layouts>,
    ) -> Result<(), Refusal> {
        self.check_line(line)?;
        self.lines[line].0 = self.line_for(names, text, Some(line), layouts)?;
        Ok(())
    }

    pub fn remove(&mut self, line: usize) -> Result<(), Refusal> {
        self.check_line(line)?;
        self.lines.remove(line);
        Ok(())
    }

    fn check_line(&self, line: usize) -> Result<(), Refusal> {
        match self.lines.get(line).and_then(|(text, _)| parse_line(text)) {
            Some(_) => Ok(()),
            None => Err(Refusal::NoSuchLine),
        }
    }

    /// The line to write, if these names and this text would work.
    fn line_for(
        &self,
        names: &str,
        text: &str,
        replacing: Option<usize>,
        layouts: Option<&Layouts>,
    ) -> Result<String, Refusal> {
        let names: Vec<String> = names
            .split([',', '،'])
            .map(clean_name)
            .filter(|name| !name.is_empty())
            .collect();
        if names.is_empty() {
            return Err(Refusal::EmptyName);
        }
        let others: Vec<String> = self
            .entries()
            .into_iter()
            .filter(|entry| Some(entry.line) != replacing)
            .flat_map(|entry| entry.names)
            .collect();
        for name in &names {
            if name.starts_with('#') || name.contains(|c: char| c == '=' || c.is_whitespace()) {
                return Err(Refusal::BadName(name.clone()));
            }
            // A name collides with itself exactly when a layout can type it.
            if layouts.is_some_and(|l| !names_collide(name, name, l)) {
                return Err(Refusal::Untypeable(name.clone()));
            }
            let collides = |other: &String| {
                other == name || layouts.is_some_and(|l| names_collide(name, other, l))
            };
            if others.iter().any(collides) {
                return Err(Refusal::Taken(name.clone()));
            }
        }
        let text = text.trim();
        if text.is_empty() {
            return Err(Refusal::EmptyText);
        }
        if text.contains(['\n', '\r']) {
            return Err(Refusal::LineBreak);
        }
        // What is typed is the text with date and time filled in, and those
        // have the same length whenever it is.
        let any_time = LocalTime {
            year: 2000,
            month: 1,
            day: 1,
            hour: 0,
            minute: 0,
        };
        if fill(text, any_time).chars().count() > MAX_EXPANSION_CHARS {
            return Err(Refusal::TooLong);
        }
        Ok(format!("{} = {text}", names.join(", ")))
    }
}
