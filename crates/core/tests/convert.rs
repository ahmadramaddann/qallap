mod common;

use common::{arabic101, shifted, stroke, us};
use qallap_core::convert::{Direction, convert_strokes, convert_text, direction};
use qallap_core::keys::Stroke;
use qallap_core::table::{KeyOut, KeyTable};

#[test]
fn words_convert_both_ways() {
    for (en, ar) in [("lvpfh", "مرحبا"), ("hello", "اثممخ")] {
        assert_eq!(convert_text(en, &us(), &arabic101()), ar);
        assert_eq!(convert_text(ar, &arabic101(), &us()), en);
    }
}

/// The examples the "How to use" page gives.
#[test]
fn the_help_examples_are_true() {
    for (typed, meant) in [("sghl", "سلام"), ("hgsghl ugd;l", "السلام عليكم")] {
        assert_eq!(convert_text(typed, &us(), &arabic101()), meant);
    }
}

#[test]
fn lam_alef_is_one_key() {
    assert_eq!(convert_text("b", &us(), &arabic101()), "لا");
    assert_eq!(convert_text("لا", &arabic101(), &us()), "b");
}

/// From text alone, ل then ا cannot be told apart from the single لا key, so the
/// single key wins (b is far commoner than gh). Fixing the last word is exact,
/// because it works from the keys that were pressed.
#[test]
fn lam_then_alef_reads_back_as_the_single_key() {
    assert_eq!(convert_text("hgsghl", &us(), &arabic101()), "السلام");
    assert_eq!(convert_text("السلام", &arabic101(), &us()), "hgsbl");
}

#[test]
fn unknown_characters_stay() {
    assert_eq!(convert_text("a 1 🙂", &us(), &arabic101()), "ش 1 🙂");
}

#[test]
fn direction_follows_the_majority() {
    assert_eq!(
        direction("مرحبا abc", &us(), &arabic101()),
        Some(Direction::BToA)
    );
    assert_eq!(
        direction("hello", &us(), &arabic101()),
        Some(Direction::AToB)
    );
    assert_eq!(direction("123", &us(), &arabic101()), None);
}

#[test]
fn unshifted_key_is_preferred() {
    let mut table = us();
    table.set(shifted(0x2B), "-");
    assert_eq!(table.stroke_for("-x"), Some((stroke(0x0C), 1)));
}

#[test]
fn longest_output_wins() {
    let table = arabic101();
    assert_eq!(table.stroke_for("لأ"), Some((shifted(0x22), "لأ".len())));
    assert_eq!(table.stroke_for("ل"), Some((stroke(0x22), "ل".len())));
}

#[test]
fn dead_or_missing_keys_do_not_convert() {
    let mut table = us();
    table.set_dead(stroke(0x28));
    assert!(matches!(table.get(stroke(0x28)), KeyOut::Dead));
    assert!(matches!(table.get(stroke(0x01)), KeyOut::Nothing));
    assert_eq!(convert_strokes(&[stroke(0x1E), stroke(0x28)], &table), None);
    assert_eq!(convert_strokes(&[stroke(0x01)], &table), None);
    assert_eq!(
        convert_strokes(&[stroke(0x1E), stroke(0x39)], &table),
        Some("a ".into())
    );
}

/// Windows also gives each key with Caps Lock on: capitals on the US layout,
/// the same letter as without it on the Arabic one.
fn with_caps_lock(table: KeyTable) -> KeyTable {
    let mut all = table.clone();
    for scan in 0x01..=0x56 {
        for shift in [false, true] {
            let key = Stroke {
                scan,
                shift,
                ..Stroke::default()
            };
            if let KeyOut::Text(text) = table.get(key) {
                let letter = text.len() == 1 && text.starts_with(|c: char| c.is_ascii_alphabetic());
                let locked = if letter {
                    let other = Stroke {
                        shift: !shift,
                        ..key
                    };
                    match table.get(other) {
                        KeyOut::Text(other) => other,
                        _ => text,
                    }
                } else {
                    text
                };
                all.set(Stroke { caps: true, ..key }, locked);
            }
        }
    }
    all
}

#[test]
fn a_capital_is_shift_not_caps_lock() {
    let (us, arabic) = (with_caps_lock(us()), with_caps_lock(arabic101()));
    for (typed, meant) in [("[]Wh", "جدًا"), ("p]eE", "حدثُ"), ("Hk", "أن"), ("G", "لأ")]
    {
        assert_eq!(convert_text(typed, &us, &arabic), meant, "{typed}");
        assert_eq!(convert_text(meant, &arabic, &us), typed, "{meant}");
    }
}

#[test]
fn a_text_all_in_capitals_was_typed_with_caps_lock() {
    let (us, arabic) = (with_caps_lock(us()), with_caps_lock(arabic101()));
    assert_eq!(convert_text("HGSGHL UGD;L", &us, &arabic), "السلام عليكم");
}

/// Word turns a sentence's first letter into a capital, and curls quotes.
#[test]
fn what_word_changed_is_read_as_it_was_typed() {
    let (us, ar) = (us(), arabic101());
    let to_arabic = |text| convert_text(text, &us, &ar);
    assert_eq!(to_arabic("I`h lehg"), "هذا مثال");
    assert_eq!(to_arabic("lk Ih"), "من ها");
    // A capital that does start an Arabic word was meant.
    assert_eq!(to_arabic("Hpl]"), "أحمد");
    // Curled quotes are the key they were typed with.
    assert_eq!(to_arabic("\u{2019}f"), to_arabic("'f"));
}
