//! Turning text typed in one layout into what the same keys type in another.

use crate::keys::Stroke;
use crate::table::{KeyOut, KeyTable};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    AToB,
    BToA,
}

/// What `strokes` type in `to`, or `None` if any of them has no plain text there.
pub fn convert_strokes(strokes: &[Stroke], to: &KeyTable) -> Option<String> {
    let mut out = String::new();
    for &stroke in strokes {
        match to.get(stroke) {
            KeyOut::Text(text) => out.push_str(text),
            KeyOut::Dead | KeyOut::Nothing => return None,
        }
    }
    Some(out)
}

/// Converts character by character; anything `from` cannot type is left as it is.
pub fn convert_text(text: &str, from: &KeyTable, to: &KeyTable) -> String {
    let mut out = String::with_capacity(text.len());
    let locked = typed_with_caps_lock(text);
    let mut rest = text;
    let mut word_starts = true;
    while let Some(first) = rest.chars().next() {
        let convert = |typed: &str| {
            from.stroke_for(typed)
                .and_then(|(stroke, len)| match to.get(stroke) {
                    KeyOut::Text(new) => Some((new, len)),
                    KeyOut::Dead | KeyOut::Nothing => None,
                })
        };
        // Caps Lock changes no key: read its capitals as the plain keys.
        let converted = if locked && first.is_ascii_uppercase() {
            convert(first.to_ascii_lowercase().encode_utf8(&mut [0; 4]))
        } else {
            convert(rest)
        };
        // Word puts a capital at the start of a sentence, so "i" arrives as
        // "I", whose Shift types a sign no Arabic word starts with.
        let converted = if word_starts && first.is_ascii_uppercase() {
            let plain = convert(first.to_ascii_lowercase().encode_utf8(&mut [0; 4]));
            match (converted, plain) {
                (Some(shifted), Some(plain)) if !is_letter(shifted.0) && is_letter(plain.0) => {
                    Some(plain)
                }
                _ => converted,
            }
        } else {
            converted
        };
        // Word also curls quotes, which no key of an English layout types.
        let converted = converted.or_else(|| {
            let straight = match first {
                '‘' | '’' => "'",
                '“' | '”' => "\"",
                _ => return None,
            };
            convert(straight).map(|(new, _)| (new, first.len_utf8()))
        });
        word_starts = first.is_whitespace();
        match converted {
            Some((new, len)) => {
                out.push_str(new);
                rest = &rest[len..];
            }
            None => {
                out.push(first);
                rest = &rest[first.len_utf8()..];
            }
        }
    }
    out
}

/// Whether this starts with an Arabic letter, not a mark, sign or stretch.
fn is_letter(text: &str) -> bool {
    matches!(
        text.chars().next(),
        Some('\u{621}'..='\u{63A}' | '\u{641}'..='\u{64A}')
    )
}

/// Capitals with no small letter among them were typed with Caps Lock on, not
/// with Shift held for each. A single capital is taken to be Shift.
fn typed_with_caps_lock(text: &str) -> bool {
    !text.chars().any(|c| c.is_ascii_lowercase())
        && text.chars().filter(char::is_ascii_uppercase).count() > 1
}

/// Which way to convert, counting only characters that one of the two tables can type.
pub fn direction(text: &str, a: &KeyTable, b: &KeyTable) -> Option<Direction> {
    let (mut only_a, mut only_b) = (0usize, 0usize);
    for c in text.chars() {
        match (a.can_type(c), b.can_type(c)) {
            (true, false) => only_a += 1,
            (false, true) => only_b += 1,
            _ => {}
        }
    }
    match only_a.cmp(&only_b) {
        std::cmp::Ordering::Greater => Some(Direction::AToB),
        std::cmp::Ordering::Less => Some(Direction::BToA),
        std::cmp::Ordering::Equal => None,
    }
}
