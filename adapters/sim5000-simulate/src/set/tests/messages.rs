// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! From the units to the sign on the displays and the list on the controllers.

use sim5000_avionics::controller::{Before, Button, Page, Screen};

use super::*;
use crate::flight::tests::fix;
use crate::sensed::{Measured, step_with};

const SIDES: [Side; 2] = [Side::Left, Side::Right];
const LIST: Page = Page::Messages {
    above: 0,
    over: Before::Screen(Screen::Home),
};

/// All units of a side work.
fn works(millis: u64) -> Measured {
    let mut fix = fix(1_000.0);
    fix.at = sim(millis);
    Measured {
        fix: (millis % 200 == 0).then_some(fix),
        ..measured(millis, Some(LIES), Some(AIR))
    }
}

/// Steps `set` to `until` seconds, with what `sides` gives at each millisecond that it steps at. Returns
/// whether the sign was there on the left and on the right display in that time.
fn go_to(set: &mut Set, until: u64, sides: impl Fn(u64) -> [Measured; 2]) -> [bool; 2] {
    let mut seen = [false; 2];
    let from = set.now.micros() / 1_000 + 20;
    for millis in (from..=until * 1_000).step_by(20) {
        step_with(set, sim(millis), sides(millis), &[]);
        for (seen, side) in seen.iter_mut().zip(SIDES) {
            *seen |= set.flight_display(side).unwrap().unit.flight().message_sign;
        }
    }
    seen
}

/// The titles in the list, which both controllers have alike.
fn titles(set: &Set) -> Vec<&'static str> {
    let [left, right] = SIDES.map(|side| set.controller(side).unwrap().unit.messages);
    assert_eq!(left, right);
    left.list().map(|told| told.message.title()).collect()
}

fn pages(set: &Set) -> [Page; 2] {
    SIDES.map(|side| set.controller(side).unwrap().unit.page)
}

/// A set in which the units of the right side have failed after all had worked.
fn failed() -> Set {
    let mut set = Set::switched_on(&[], [None; 5]);
    assert_eq!(go_to(&mut set, 2, |at| [works(at); 2]), [false; 2]);
    assert_eq!(titles(&set), [""; 0]);
    let fails = |at| [works(at), Measured::default()];
    assert_eq!(go_to(&mut set, 5, fails), [true; 2]);
    set
}

#[test]
fn a_unit_that_fails_brings_the_sign_and_its_messages() {
    let titles = titles(&failed());
    assert!(titles.contains(&"ADC2 SERVICE"), "{titles:?}");
    assert!(titles.contains(&"AHRS1 GPS"), "{titles:?}");
}

#[test]
fn units_that_are_only_late_are_not_told() {
    let mut set = Set::switched_on(&[], [None; 5]);
    let late = |at| {
        let right = if at < 45_000 {
            Measured::default()
        } else {
            works(at)
        };
        [works(at), right]
    };
    assert_eq!(go_to(&mut set, 70, late), [false; 2]);
    assert_eq!(titles(&set), [""; 0]);
}

#[test]
fn a_unit_that_is_dead_from_the_start_is_told_after_a_minute() {
    let mut set = Set::switched_on(&[], [None; 5]);
    let dead = |at| {
        let mut right = works(at);
        right.air = None;
        [works(at), right]
    };
    assert_eq!(go_to(&mut set, 60, dead), [false; 2]);
    assert_eq!(titles(&set), [""; 0]);
    assert_eq!(go_to(&mut set, 62, dead), [true; 2]);
    assert_eq!(titles(&set), ["AHRS2 TAS"]);
}

#[test]
fn the_sign_goes_when_the_list_is_opened_on_either_controller() {
    let fails = |at| [works(at), Measured::default()];
    for (side, opened) in [
        (Side::Left, [LIST, Page::HOME]),
        (Side::Right, [Page::HOME, LIST]),
    ] {
        let mut set = failed();
        let count = titles(&set).len();
        set.act(Act::Touch(side, Button::Message));
        assert_eq!(go_to(&mut set, 7, fails), [false; 2]);
        assert_eq!(pages(&set), opened);
        assert_eq!(titles(&set).len(), count, "they stay in the list");
        set.act(Act::Touch(side, Button::Back));
        go_to(&mut set, 8, fails);
        assert_eq!(pages(&set), [Page::HOME; 2]);
    }
}

/// Another button opens nothing, so the sign stays.
#[test]
fn a_button_that_is_not_there_does_nothing() {
    let mut set = failed();
    for button in [Button::Back, Button::Up, Button::Down] {
        set.act(Act::Touch(Side::Left, button));
    }
    let sign = go_to(&mut set, 7, |at| [works(at), Measured::default()]);
    assert_eq!((sign, pages(&set)), ([true; 2], [Page::HOME; 2]));
}

/// Nobody has seen the list, so the messages are still new.
#[test]
fn a_controller_without_power_opens_nothing() {
    let supply = Supply {
        signal: "made_up.for_a_test".to_owned(),
        least_v: 18.0,
    };
    let told = [Signal::quantity(&supply.signal, "V")];
    let mut set = Set::switched_on(&told, [None, None, None, Some(&supply), None]);
    let step = |set: &mut Set, millis: u64, sides, volts| {
        step_with(set, sim(millis), sides, &[Some(volts)]);
    };
    for millis in (20..=4_000).step_by(20) {
        let right = if millis <= 1_000 {
            works(millis)
        } else {
            Measured::default()
        };
        step(&mut set, millis, [works(millis), right], 28.0);
    }
    let left = |set: &Set| set.controller(Side::Left).map(|running| *running.unit);
    let is_new = |set: &Set| {
        let messages = set.controller(Side::Right).unwrap().unit.messages;
        messages.list().any(|told| told.is_new)
    };
    assert!(is_new(&set) && left(&set).is_some());
    // The power goes with the touch.
    set.act(Act::Touch(Side::Left, Button::Message));
    step(&mut set, 4_020, [works(4_020), Measured::default()], 0.0);
    assert!(is_new(&set) && left(&set).is_none());
    // And one that has power again begins on its first screen.
    step(&mut set, 4_040, [works(4_040), Measured::default()], 28.0);
    set.act(Act::Touch(Side::Left, Button::Message));
    step(&mut set, 4_060, [works(4_060), Measured::default()], 28.0);
    assert_eq!(left(&set).unwrap().page, LIST);
    assert!(!is_new(&set));
    step(&mut set, 4_080, [works(4_080), Measured::default()], 0.0);
    step(&mut set, 4_100, [works(4_100), Measured::default()], 28.0);
    assert_eq!(left(&set).unwrap().page, Page::HOME);
}
