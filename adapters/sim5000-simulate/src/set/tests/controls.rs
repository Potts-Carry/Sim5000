// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! From a touch on a controller to the transponder and to the timers.

use avionics_base::transponder::{Code, Mode};
use sim5000_avionics::controller::{Button, Calculation, Function, Knob, Page, Screen};
use sim5000_avionics::minimums::{Minimum, Minimums, Source};
use sim5000_avionics::speed_bugs::{Phase, Speed, SpeedBugs};
use sim5000_avionics::timer::{Counts, TimerFace};

use super::*;

const SIDES: [Side; 2] = [Side::Left, Side::Right];

fn touch(set: &mut Set, side: Side, buttons: &[Button]) {
    for button in buttons {
        set.act(Act::Touch(side, *button));
    }
}

/// The code and the mode that both controllers show alike.
fn shown(set: &Set) -> (Option<Code>, Option<Mode>) {
    let [left, right] = SIDES.map(|side| {
        let told = set.controller(side).unwrap().unit.communication.transponder;
        (told.code.known(), told.mode.known())
    });
    assert_eq!(left, right);
    left
}

fn code(digits: [u8; 4]) -> Option<Code> {
    Some(Code::from_digits(digits).unwrap())
}

const DIGITS: [Button; 4] = [
    Button::Digit(4),
    Button::Digit(3),
    Button::Digit(2),
    Button::Digit(1),
];

/// [3: SYS-325]
#[test]
fn the_transponder_does_what_either_controller_asks() {
    for side in SIDES {
        let mut set = Set::switched_on(&[], [None; 5]);
        fly(&mut set, 3);
        let delivered = Some(Code::VISUAL);
        assert_eq!(shown(&set), (delivered, Some(Mode::Standby)));
        touch(&mut set, side, &[Button::Code]);
        touch(&mut set, side, &DIGITS);
        fly(&mut set, 2);
        assert_eq!(shown(&set).0, delivered, "it is not entered yet");
        touch(&mut set, side, &[Button::Enter, Button::Transponder]);
        touch(&mut set, side, &[Button::Choose(Mode::Altitude)]);
        fly(&mut set, 2);
        assert_eq!(shown(&set), (code([4, 3, 2, 1]), Some(Mode::Altitude)));
    }
}

/// [3: SYS-330]
#[test]
fn a_whole_code_reaches_the_transponder_by_itself() {
    let mut set = Set::switched_on(&[], [None; 5]);
    fly(&mut set, 3);
    touch(&mut set, Side::Right, &[Button::Code]);
    touch(&mut set, Side::Right, &DIGITS);
    fly(&mut set, 70);
    assert_eq!(shown(&set).0, Some(Code::VISUAL));
    fly(&mut set, 10);
    assert_eq!(shown(&set).0, code([4, 3, 2, 1]));
    let page = set.controller(Side::Right).unwrap().unit.page;
    assert_eq!(page, Page::HOME);
}

fn timers(set: &Set) -> [TimerFace; 2] {
    SIDES.map(|side| set.controller(side).unwrap().unit.timer)
}

/// Opens the timer of the left side and starts it.
const START: [Button; 3] = [
    Button::Function(Function::Utilities),
    Button::Function(Function::Timer),
    Button::Run,
];

/// [3: SYS-321]
#[test]
fn each_side_has_a_timer_of_its_own() {
    let mut set = Set::switched_on(&[], [None; 5]);
    fly(&mut set, 3);
    touch(&mut set, Side::Left, &START);
    fly(&mut set, 110);
    let [left, right] = timers(&set);
    assert_eq!((left.seconds, left.runs), (2, true));
    assert_eq!(right, TimerFace::default());
    // A flight that is taken back takes the timer with it.
    let before = set.clone();
    fly(&mut set, 100);
    assert_eq!(timers(&set)[0].seconds, 4);
    assert_eq!(timers(&before)[0].seconds, 2);
}

#[test]
fn a_timer_goes_with_the_power_of_its_display() {
    let mut set = Set::switched_on(&[], [None; 5]);
    fly(&mut set, 3);
    touch(&mut set, Side::Left, &START);
    fly(&mut set, 60);
    assert!(timers(&set)[0].runs);
    lose_power(&mut set);
    fly(&mut set, 1);
    assert_eq!(timers(&set), [TimerFace::default(); 2]);
}

/// What the timer of the left and of the right flight display shows.
fn on_displays(set: &Set) -> [Option<u32>; 2] {
    SIDES.map(|side| Some(set.flight_display(side)?.unit.flight().timer_s))
}

/// [3: SYS-321, PFD-154]
#[test]
fn a_flight_display_shows_the_timer_that_its_controller_works() {
    for (side, [left, right]) in [(Side::Left, [88, 0]), (Side::Right, [0, 88])] {
        let mut set = Set::switched_on(&[], [None; 5]);
        fly(&mut set, 3);
        assert_eq!(on_displays(&set), [Some(0); 2]);
        touch(&mut set, side, &START[..2]);
        let entry = [Button::Digit(1), Button::Digit(3), Button::Digit(0)];
        touch(&mut set, side, &[Button::Count(Counts::Down), Button::Time]);
        touch(&mut set, side, &entry);
        touch(&mut set, side, &[Button::Enter, Button::Run]);
        // Two seconds and a step: a countdown shows only whole seconds.
        fly(&mut set, 100);
        assert_eq!(on_displays(&set), [Some(left), Some(right)]);
        let shown = timers(&set).map(|face| Some(face.seconds));
        assert_eq!(shown, on_displays(&set), "both screens say the same");
    }
}

/// The minimum altitude that each flight display and each controller shows, when all say the same.
fn minimum(set: &Set) -> (Option<Minimum>, Minimums) {
    let [left, right] = SIDES.map(|side| {
        let display = set.flight_display(side).unwrap().unit.flight().minimum;
        (display, set.controller(side).unwrap().unit.minimums)
    });
    assert_eq!(left, right);
    left
}

/// [3: PFD-116, PFD-117]
#[test]
fn the_minimum_altitude_of_either_controller_is_that_of_the_deck() {
    for side in SIDES {
        let mut set = Set::switched_on(&[], [None; 5]);
        fly(&mut set, 3);
        assert_eq!(minimum(&set), (None, Minimums::default()));
        touch(
            &mut set,
            side,
            &[
                Button::Function(Function::Utilities),
                Button::Function(Function::Minimums),
                Button::Source,
                Button::From(Source::Baro),
                Button::Digit(7),
                Button::Digit(5),
                Button::Digit(0),
                Button::Enter,
            ],
        );
        fly(&mut set, 1);
        let (shown, told) = minimum(&set);
        assert!(shown.is_some() && shown == told.in_use(), "{shown:?}");
        assert_eq!((told.source(), told.feet()), (Source::Baro, 750));
    }
}

/// The bugs that each flight display and each controller shows, when all say the same.
fn speed_bugs(set: &Set) -> SpeedBugs {
    let all = SIDES.map(|side| {
        let display = set.flight_display(side).unwrap().unit.flight().speed_bugs;
        [display, set.controller(side).unwrap().unit.speed_bugs]
    });
    let [[one, second], [third, fourth]] = all;
    assert_eq!([one; 3], [second, third, fourth]);
    one
}

/// [3: PFD-028, PFD-034]
#[test]
fn a_speed_from_either_controller_is_that_of_the_deck() {
    let perf = [Function::Performance, Function::Of(Calculation::SpeedBugs)];
    for side in SIDES {
        let mut set = Set::switched_on(&[], [None; 5]);
        fly(&mut set, 3);
        touch(&mut set, side, &perf.map(Button::Function));
        fly(&mut set, 1);
        // It flies, so the page opens with the speeds for the landing.
        let page = set.controller(side).unwrap().unit.page;
        assert_eq!(page, Page::Of(Screen::SpeedBugs(Phase::Landing)));
        let entry = [1, 1, 8].map(Button::Digit);
        touch(&mut set, side, &[Button::Speed(Speed::Reference)]);
        touch(&mut set, side, &entry);
        touch(&mut set, side, &[Button::Enter]);
        fly(&mut set, 1);
        let bugs = speed_bugs(&set);
        assert_eq!(bugs.value(Speed::Reference), Some(118));
        assert!(!bugs.is_on(Speed::Reference));
        touch(&mut set, side, &[Button::Switch(Speed::Reference)]);
        fly(&mut set, 1);
        assert!(speed_bugs(&set).is_on(Speed::Reference));
    }
}

/// [3: SYS-099, SYS-179, SYS-341]
#[test]
fn the_right_knobs_give_a_new_code_only_with_their_push() {
    for side in SIDES {
        let mut set = Set::switched_on(&[], [None; 5]);
        fly(&mut set, 3);
        touch(&mut set, side, &[Button::Code]);
        for clicks in [5, 4, 3, 2] {
            set.act(Act::TurnEntry(side, Knob::Small, clicks));
            set.act(Act::TurnEntry(side, Knob::Large, 1));
        }
        fly(&mut set, 200);
        assert_eq!(shown(&set).0, Some(Code::VISUAL));
        touch(&mut set, side, &[Button::Enter]);
        fly(&mut set, 2);
        assert_eq!(shown(&set).0, code([4, 3, 2, 1]));
    }
}
