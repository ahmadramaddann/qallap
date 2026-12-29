//! Ready shortcuts to pick from. They are fixed lists: nothing typed is looked
//! at to choose them.

use crate::engine::Layouts;
use crate::shortcuts_doc::ShortcutsDoc;

pub struct Group {
    arabic: &'static str,
    english: &'static str,
    /// Name and text.
    pub items: &'static [(&'static str, &'static str)],
}

impl Group {
    pub fn title(&self, arabic: bool) -> &'static str {
        if arabic { self.arabic } else { self.english }
    }
}

pub const GROUPS: [Group; 4] = [
    Group {
        arabic: "التحية والدعاء",
        english: "Greetings",
        items: &[
            ("سلام", "السلام عليكم ورحمة الله وبركاته"),
            ("صباح", "صباح الخير"),
            ("جزاك", "جزاك الله خيرًا"),
            ("بارك", "بارك الله فيك"),
        ],
    },
    Group {
        arabic: "البريد والمراسلات",
        english: "Mail",
        items: &[
            ("@g", "@gmail.com"),
            ("@h", "@hotmail.com"),
            ("تحية", "مع خالص التحية والتقدير"),
        ],
    },
    Group {
        arabic: "أوامر كلود",
        english: "Claude commands",
        items: &[
            ("cl", "/clear"),
            ("cm", "/compact"),
            ("rs", "/resume"),
            ("md", "/model"),
        ],
    },
    Group {
        arabic: "برامج متداولة",
        english: "Common programs",
        items: &[("gs", "git status"), ("d", "{date}"), ("t", "{time}")],
    },
];

/// Whether this name can still be added, so that no shortcut is replaced.
pub fn free(doc: &str, name: &str, text: &str) -> bool {
    ShortcutsDoc::parse(doc).add(name, text, None).is_ok()
}

/// `doc` with each of `picks` whose name is free, and how many went in.
pub fn add_all(doc: &str, picks: &[(&str, &str)], layouts: Option<&Layouts>) -> (String, usize) {
    let mut doc = ShortcutsDoc::parse(doc);
    let added = picks
        .iter()
        .filter(|(name, text)| doc.add(name, text, layouts).is_ok())
        .count();
    (doc.to_text(), added)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_suggestion_can_be_added_beside_all_the_others() {
        let mut doc = ShortcutsDoc::parse("");
        for (name, text) in GROUPS.iter().flat_map(|group| group.items) {
            assert_eq!(doc.add(name, text, None), Ok(()), "{name}");
        }
    }

    #[test]
    fn a_name_in_use_is_not_offered_again() {
        assert!(!free("x, @g = mine\n", "@g", "@gmail.com"));
        assert!(free("x = mine\n", "@g", "@gmail.com"));
    }

    #[test]
    fn the_picked_ones_are_added_and_the_taken_left() {
        let (doc, added) = add_all(
            "@g = mine\n",
            &[("@g", "@gmail.com"), ("cl", "/clear"), ("gs", "git status")],
            None,
        );
        assert_eq!(added, 2);
        assert_eq!(doc, "@g = mine\ncl = /clear\ngs = git status\n");
    }
}
