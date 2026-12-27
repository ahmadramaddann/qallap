//! WIN-22: part of a word must not be converted as if it were all of it.
mod common;

use common::Desk;

#[test]
fn a_keypad_digit_inside_a_word() {
    let mut desk = Desk::new();
    desk.type_keys("as");
    desk.press(0x4F); // keypad 1
    desk.type_keys("df");
    desk.assert_no_fix();
}

#[test]
fn half_a_minute_inside_a_word() {
    let mut desk = Desk::new();
    desk.type_keys("as");
    desk.wait(31_000);
    desk.type_keys("df");
    desk.assert_no_fix();
}

/// These pass today and must go on passing.
#[test]
fn a_whole_word_after_a_pause_a_digit_or_backspaces_is_converted() {
    let mut desk = Desk::new();
    desk.type_keys("one ");
    desk.wait(31_000);
    desk.type_keys("lvpfh");
    desk.double_shift();
    assert_eq!(desk.text, "one مرحبا");

    let mut desk = Desk::new();
    desk.press(0x4F);
    desk.type_keys("lvpfh");
    desk.double_shift();
    assert_eq!(desk.text, "مرحبا");

    // Erased past what is remembered, then typed again.
    let mut desk = Desk::new();
    desk.text = "wrong".to_owned();
    for _ in 0..5 {
        desk.press(qallap_core::keys::scan::BACKSPACE);
    }
    desk.type_keys("lvpfh");
    desk.double_shift();
    assert_eq!(desk.text, "مرحبا");
}

/// Erasing the whole of a broken word leaves nothing of it to mistake.
#[test]
fn a_broken_word_erased_to_its_start_is_converted() {
    let mut desk = Desk::new();
    desk.type_keys("as");
    desk.wait(31_000);
    for _ in 0..2 {
        desk.press(qallap_core::keys::scan::BACKSPACE);
    }
    desk.type_keys("lvpfh");
    desk.double_shift();
    assert_eq!(desk.text, "مرحبا");
}

#[test]
fn a_broken_word_partly_erased_is_left_alone() {
    let mut desk = Desk::new();
    desk.type_keys("as");
    desk.wait(31_000);
    desk.press(qallap_core::keys::scan::BACKSPACE);
    desk.type_keys("df");
    desk.assert_no_fix();
}

#[test]
fn the_word_after_a_broken_one_is_converted() {
    let mut desk = Desk::new();
    desk.type_keys("as");
    desk.press(0x4F);
    desk.press(0x50); // keypad 2
    desk.type_keys("df lvpfh");
    desk.double_shift();
    assert!(desk.text.ends_with("مرحبا"), "{}", desk.text);
}
