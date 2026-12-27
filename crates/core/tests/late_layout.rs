//! WIN-5: the program has not changed its layout yet, or never does, when
//! Shift is pressed again.
mod common;

use common::{US, layouts};
use qallap_core::engine::{Engine, Hotkey, Options};
use qallap_core::gesture::Trigger;
use qallap_core::keys::{KeyInput, scan};
use qallap_core::session::{Job, Origin, Session, Work};

fn half(session: &mut Session, ms: &mut u64, scan: u16, down: bool) -> Option<Job> {
    *ms += 5;
    let key = KeyInput {
        scan,
        down,
        time_ms: *ms,
        ..KeyInput::default()
    };
    // The hook asks the program for its layout at each press.
    session.key(key, Origin::Keyboard, down.then_some(US)).1
}

fn tap(session: &mut Session, ms: &mut u64, scan: u16) -> Option<Job> {
    let pressed = half(session, ms, scan, true);
    let released = half(session, ms, scan, false);
    pressed.or(released)
}

#[test]
fn undo_works_although_the_layout_change_is_late() {
    let mut session = Session::new(Engine::new(Options::default(), Some(layouts())));
    let mut ms = 1000;
    for scan in [0x26, 0x2F, 0x19, scan::LSHIFT] {
        assert_eq!(tap(&mut session, &mut ms, scan), None);
    }
    let fix = tap(&mut session, &mut ms, scan::LSHIFT).expect("a fix");
    assert_eq!(session.done(fix.ticket, ms), None);
    tap(&mut session, &mut ms, scan::LSHIFT);
    let undo = tap(&mut session, &mut ms, scan::LSHIFT);
    let Some(Work::Replace(undo)) = undo.map(|job| job.work) else {
        panic!("the second double Shift did nothing");
    };
    assert_eq!(undo.text, "lvp");
}

/// A trigger with a letter in it types nothing, so it says nothing of the layout.
#[test]
fn undo_by_a_combination_works_although_the_layout_change_is_late() {
    const K: u16 = 0x25;
    let options = Options {
        trigger: Trigger::Combo(Hotkey {
            ctrl: true,
            shift: false,
            alt: true,
            scan: K,
        }),
        ..Options::default()
    };
    let mut session = Session::new(Engine::new(options, Some(layouts())));
    let mut ms = 1000;
    for scan in [0x26, 0x2F, 0x19] {
        assert_eq!(tap(&mut session, &mut ms, scan), None);
    }
    let combination = |session: &mut Session, ms: &mut u64| {
        let mut asked = None;
        for (scan, down) in [
            (scan::CTRL, true),
            (scan::ALT, true),
            (K, true),
            (K, false),
            (scan::ALT, false),
            (scan::CTRL, false),
        ] {
            // Alt let go alone would open a menu, so a key that does nothing
            // is sent with it: not the job looked for.
            let job = half(session, ms, scan, down).filter(|job| job.work != Work::Mask);
            asked = asked.or(job);
        }
        asked
    };
    let fix = combination(&mut session, &mut ms).expect("a fix");
    assert_eq!(session.done(fix.ticket, ms), None);
    let undo = combination(&mut session, &mut ms);
    let Some(Work::Replace(undo)) = undo.map(|job| job.work) else {
        panic!("the second press did nothing");
    };
    assert_eq!(undo.text, "lvp");
}
