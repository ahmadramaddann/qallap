//! WIN-11: names that no layout can type.
mod common;

use common::layouts;
use qallap_core::engine::names_collide;
use qallap_core::shortcuts_doc::ShortcutsDoc;

#[test]
fn a_saved_name_can_be_typed() {
    let layouts = layouts();
    let mut dead = Vec::new();
    for name in ["\u{200F}سلام", "sig\u{200B}", "sigسلام", "café", "date٢", "پ"] {
        let mut doc = ShortcutsDoc::parse("");
        if doc.add(name, "x", Some(&layouts)).is_ok() {
            let saved = doc.entries().remove(0).names.remove(0);
            if !names_collide(&saved, &saved, &layouts) {
                dead.push(name);
            }
        }
    }
    assert!(dead.is_empty(), "saved, but nothing types them: {dead:?}");
}

/// Passes today and must go on passing.
#[test]
fn ordinary_names_are_accepted() {
    let layouts = layouts();
    // The second line holds the names the window suggests.
    for name in [
        "d",
        "Sig",
        "sig2",
        "سلام",
        "جزاك",
        "لا",
        "خيرًا", //
        "صباح",
        "بارك",
        "صل",
        "تحية",
        "@g",
        "@h",
        "cl",
        "cm",
        "rs",
        "md",
        "gs",
        "t",
    ] {
        let mut doc = ShortcutsDoc::parse("");
        assert_eq!(doc.add(name, "x", Some(&layouts)), Ok(()), "{name}");
    }
}
