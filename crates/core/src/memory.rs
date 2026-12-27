//! The word being typed, as keys and as the characters they produced.

use std::fmt;

use crate::keys::Stroke;

/// Longer than this without a space and the word is forgotten.
const MAX_STROKES: usize = 100;

#[derive(Clone, Default)]
pub struct Word {
    keys: Vec<(Stroke, String)>,
    /// Set when part of the word is no longer known: nothing more is kept
    /// until the next space.
    spoiled: bool,
    /// How many characters of a spoiled word are on screen, when that can be
    /// counted: once they are all erased, the next word is known again.
    hidden: Option<usize>,
}

/// Typed text must never reach a log, so only the length is shown.
impl fmt::Debug for Word {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Word")
            .field("strokes", &self.keys.len())
            .finish()
    }
}

impl Word {
    /// Records a key and what it typed. A non-space after a space starts a new word.
    pub fn push(&mut self, stroke: Stroke, typed: &str) {
        let space = typed == " ";
        if self.spoiled {
            if space {
                self.clear();
            } else if let Some(hidden) = &mut self.hidden {
                *hidden += typed.chars().count();
            }
            return;
        }
        if !space && self.ends_with_space() {
            self.keys.clear();
        }
        if self.keys.len() == MAX_STROKES {
            if space {
                self.clear();
            } else {
                self.spoil();
            }
            return;
        }
        self.keys.push((stroke, typed.to_owned()));
    }

    /// Removes one character. A key that typed several cannot be split, so the
    /// word is forgotten instead.
    pub fn backspace(&mut self) {
        if let Some(hidden) = &mut self.hidden {
            *hidden -= 1;
            if *hidden == 0 {
                self.clear();
            }
            return;
        }
        match self.keys.last() {
            Some((_, typed)) if typed.chars().count() > 1 => self.spoil(),
            Some(_) => {
                self.keys.pop();
            }
            None => {}
        }
    }

    /// Forgets the word; the next key starts a new one.
    pub fn clear(&mut self) {
        self.keys.clear();
        self.spoiled = false;
        self.hidden = None;
    }

    /// Forgets the word, including whatever is typed up to the next space.
    pub fn spoil(&mut self) {
        self.keys.clear();
        self.spoiled = true;
        self.hidden = None;
    }

    /// What was typed so far can no longer be converted, and `more` characters
    /// we do not know of followed it. A word still being typed is spoiled, so
    /// that its end is not taken for all of it.
    pub fn break_off(&mut self, more: usize) {
        if self.spoiled {
            if let Some(hidden) = &mut self.hidden {
                *hidden += more;
            }
        } else if self.is_empty() || self.ends_with_space() {
            self.clear();
        } else {
            let hidden = self.char_count() + more;
            self.spoil();
            self.hidden = Some(hidden);
        }
    }

    pub fn is_empty(&self) -> bool {
        self.keys.is_empty()
    }

    pub fn typed(&self) -> String {
        self.keys.iter().map(|(_, typed)| typed.as_str()).collect()
    }

    /// Characters (Unicode scalar values) on screen: what a replacement erases.
    pub fn char_count(&self) -> usize {
        self.keys
            .iter()
            .map(|(_, typed)| typed.chars().count())
            .sum()
    }

    /// Drops the first `keys` keys and returns how many characters they typed.
    pub fn split_to(&mut self, keys: usize) -> usize {
        let keys = keys.min(self.keys.len());
        self.keys
            .drain(..keys)
            .map(|(_, typed)| typed.chars().count())
            .sum()
    }

    pub fn strokes(&self) -> Vec<Stroke> {
        self.keys.iter().map(|&(stroke, _)| stroke).collect()
    }

    fn ends_with_space(&self) -> bool {
        self.keys.last().is_some_and(|(_, typed)| typed == " ")
    }
}
