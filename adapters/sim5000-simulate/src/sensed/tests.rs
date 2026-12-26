// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use sim5000_avionics::crew::Side;
use sim5000_avionics::flight::{Flight, Setting};
use sim5000_avionics::reading::State;

use super::*;
use crate::flight::tests::{AIR, LIES, fix, measured, sim};

const UP: Option<f64> = Some(27.5);

/// The setting of an aircraft that does not exist.
fn supply() -> Supply {
    Supply {
        signal: "made_up.for_a_test".to_owned(),
        least_v: 18.0,
    }
}

/// An aircraft that tells another voltage first and that of the display in `unit`.
fn told(unit: &str) -> Vec<Signal> {
    let supply = Signal::quantity(&supply().signal, unit);
    vec![Signal::quantity("made_up.other", "V"), supply]
}

/// Which of the displays with these `supplies` have power by these `values` of what is `told`: the left and
/// the right flight display and the multi-function display. The controllers have no known supply.
fn powered(told: &[Signal], supplies: [Option<&Supply>; 3], values: &[Option<f64>]) -> [bool; 3] {
    let [left, right, centre] = supplies;
    let sensors = Sensors::among(told, [left, right, centre, None, None]);
    let feeds = [sensors.left_feed, sensors.right_feed, sensors.centre_feed];
    feeds.map(|feed| sensors.has_power(feed, values))
}

#[test]
fn a_display_has_power_from_its_least_voltage_on() {
    let supply = supply();
    let left = |values: &[Option<f64>]| powered(&told("V"), [Some(&supply), None, None], values);
    let right = |values: &[Option<f64>]| powered(&told("V"), [None, Some(&supply), None], values);
    let centre = |values: &[Option<f64>]| powered(&told("V"), [None, None, Some(&supply)], values);
    for (volts, has_power) in [
        (UP, true),
        (Some(18.0), true),
        (Some(17.9), false),
        (Some(0.0), false),
        (Some(f64::NAN), false),
        (None, false),
    ] {
        assert_eq!(left(&[UP, volts]), [has_power, true, true], "{volts:?}");
        assert_eq!(right(&[UP, volts]), [true, has_power, true], "{volts:?}");
        assert_eq!(centre(&[UP, volts]), [true, true, has_power], "{volts:?}");
    }
    assert_eq!(left(&[]), [false, true, true], "a list that is too short");
}

#[test]
fn a_display_of_whose_supply_nothing_is_known_has_power() {
    let supply = supply();
    for (told, supply) in [
        (told("V"), None),
        (Vec::new(), Some(&supply)),
        (told("mV"), Some(&supply)),
    ] {
        assert_eq!(powered(&told, [supply; 3], &[UP, None]), [true; 3]);
        assert_eq!(powered(&told, [supply; 3], &[]), [true; 3]);
    }
}

#[test]
fn each_display_goes_by_the_voltage_of_its_own_supply() {
    let left = supply();
    let right = Supply {
        signal: "made_up.other".to_owned(),
        least_v: 20.0,
    };
    let both = [Some(&left), Some(&right), Some(&left)];
    assert_eq!(
        powered(&told("V"), both, &[Some(19.0); 2]),
        [true, false, true]
    );
    assert_eq!(powered(&told("V"), both, &[UP, None]), [false, true, false]);
    // Of the left one nothing is known, and the right one is still found.
    assert_eq!(powered(&told("mV"), both, &[None; 2]), [true, false, true]);
}

/// Neither the supplies before theirs nor one that is not known changes which signal is a controller's.
#[test]
fn each_controller_goes_by_the_voltage_of_its_own_supply() {
    let one = supply();
    let other = Supply {
        signal: "made_up.other".to_owned(),
        least_v: 20.0,
    };
    for before in [[None; 3], [None, Some(&one), None], [Some(&other); 3]] {
        let [left, right, centre] = before;
        let feeds = [left, right, centre, Some(&one), Some(&other)];
        let sensors = Sensors::among(&told("V"), feeds);
        let have_power = |values: [f64; 2]| {
            let values = values.map(Some);
            (sensors.controller_feeds).map(|feed| sensors.has_power(feed, &values))
        };
        // The aircraft tells the voltage of the other one first.
        assert_eq!(have_power([19.0, 19.0]), [true, false]);
        assert_eq!(have_power([21.0, 17.0]), [false, true]);
    }
}

#[test]
fn a_set_steps_every_twenty_milliseconds() {
    let period = Set::switched_on(&[], [None; 5]).period();
    assert_eq!(period, TickSpan::from_ticks(TICKS_PER_SECOND / 50));
}

/// Steps a set every 20 ms up to `until`, with what `sides` gives at each, and says what both displays know.
fn seen(until: u64, sides: impl Fn(u64) -> [Measured; 2]) -> [Flight; 2] {
    let mut set = Set::switched_on(&[], [None; 5]);
    for millis in (20..=until).step_by(20) {
        step_with(&mut set, sim(millis), sides(millis), &[]);
    }
    [Side::Left, Side::Right].map(|one| *set.flight_display(one).unwrap().unit.flight())
}

/// All units of a side work, and it climbs a little.
fn works(millis: u64) -> Measured {
    let static_pa = Some(90_000.0 - 0.005 * f64::from(u32::try_from(millis).unwrap()));
    let air = sim_avionics_bay::AirData { static_pa, ..AIR };
    let mut fix = fix(1_000.0);
    fix.at = sim(millis);
    Measured {
        fix: (millis % 200 == 0).then_some(fix),
        ..measured(millis, Some(LIES), Some(air))
    }
}

/// What the units of the left and of the right give.
fn in_order(is_left: bool, one: Measured, other: Measured) -> [Measured; 2] {
    if is_left { [one, other] } else { [other, one] }
}

/// All but the receiver, which both displays then share.
#[test]
fn the_failure_of_one_side_leaves_the_other_as_it_was() {
    let [left, right] = seen(4_000, |millis| [works(millis); 2]);
    assert_eq!(left, right);
    for state in [left.pitch_deg, left.altitude_ft, left.track_deg].map(|value| value.state()) {
        assert_eq!(state, State::Valid);
    }
    for is_left in [true, false] {
        let after = seen(4_000, |millis| {
            let fails = if millis <= 1_000 {
                works(millis)
            } else {
                Measured::default()
            };
            in_order(is_left, fails, works(millis))
        });
        let [failed, works] = if is_left {
            after
        } else {
            let [works, failed] = after;
            [failed, works]
        };
        let shared = works
            .notices
            .into_iter()
            .flatten()
            .map(|one| one.to_string());
        let number = if is_left { 2 } else { 1 };
        assert_eq!(shared.collect::<Vec<_>>(), [format!("BOTH ON GPS{number}")]);
        // The other display has the sign for the messages about it too, and nothing else is different.
        assert_eq!((failed.message_sign, works.message_sign), (true, true));
        let works = Flight {
            notices: left.notices,
            message_sign: false,
            ..works
        };
        assert_eq!(works, left, "the left failed: {is_left}");
        for value in [failed.pitch_deg, failed.heading_deg, failed.altitude_ft] {
            assert_eq!(value.state(), State::Failed);
        }
        assert_eq!(failed.track_deg, left.track_deg);
        assert_eq!(failed.utc_s, left.utc_s);
    }
}

#[test]
fn a_side_whose_units_never_speak_has_nothing_of_the_other_but_its_receiver() {
    for is_left in [true, false] {
        let [left, right] = seen(1_000, |millis| {
            in_order(is_left, Measured::default(), works(millis))
        });
        let (silent, works) = if is_left {
            (left, right)
        } else {
            (right, left)
        };
        assert_eq!(works.airspeed_kt.state(), State::Valid);
        for value in [silent.pitch_deg, silent.heading_deg, silent.airspeed_kt] {
            assert_eq!(value.state(), State::NoData);
        }
        assert_eq!(silent.track_deg.state(), State::Valid);
        assert_eq!(silent.utc_s, works.utc_s);
    }
}

#[test]
fn a_display_whose_supply_fails_goes_dark_and_the_other_goes_on() {
    let left = supply();
    let right = Supply {
        signal: "made_up.other".to_owned(),
        ..supply()
    };
    // The aircraft tells that of the right one first.
    for (volts, wanted) in [
        ([UP, UP], [true, true]),
        ([UP, None], [false, true]),
        ([None, UP], [true, false]),
        ([None, None], [false, false]),
    ] {
        let mut set = Set::switched_on(&told("V"), [Some(&left), Some(&right), None, None, None]);
        step_with(&mut set, sim(20), [works(20); 2], &volts);
        let runs = [Side::Left, Side::Right].map(|one| set.flight_display(one).is_some());
        assert_eq!(runs, wanted, "{volts:?}");
    }
}

#[test]
fn the_keys_for_the_heading_work_with_the_next_step_and_a_copy_has_them_too() {
    let mut set = Set::switched_on(&[], [None; 5]);
    let selected = |set: &Set| {
        let unit = set.flight_display(Side::Right).unwrap().unit;
        unit.flight().selected_heading_deg
    };
    let step = |set: &mut Set, millis| step_with(set, sim(millis), [works(millis); 2], &[]);
    step(&mut set, 20);
    set.press(PanelKey::HeadingRight);
    set.press(PanelKey::HeadingRight);
    assert_eq!(selected(&set), Some(360), "not before the step");
    let mut copy = set.clone();
    step(&mut set, 40);
    assert_eq!(selected(&set), Some(2));
    set.press(PanelKey::HeadingLeft);
    step(&mut set, 60);
    assert_eq!(selected(&set), Some(1));
    set.press(PanelKey::HeadingSync);
    step(&mut set, 80);
    assert_eq!(selected(&set), Some(360), "it flies to the north");
    step(&mut copy, 40);
    assert_eq!(selected(&copy), Some(2));
}

#[test]
fn the_keys_for_the_altimeter_are_the_knob_of_the_left_side_and_its_push() {
    let mut set = Set::switched_on(&[], [None; 5]);
    let mut after = |keys: &[PanelKey], millis: u64| {
        for key in keys {
            set.press(*key);
        }
        step_with(&mut set, sim(millis), [works(millis); 2], &[]);
        let flight = *set.flight_display(Side::Left).unwrap().unit.flight();
        (flight.setting.unwrap(), flight.prepared_setting)
    };
    let turned = after(
        &[PanelKey::BaroUp, PanelKey::BaroUp, PanelKey::BaroDown],
        20,
    );
    assert_eq!(turned, (Setting::Standard, Some(Setting::Inches(2_993))));
    let pushed = after(&[PanelKey::BaroLocal], 40);
    assert_eq!(pushed, (Setting::Inches(2_993), None));
}

/// [3: PFD-156]
#[test]
fn a_display_takes_all_that_the_attitude_unit_of_the_other_side_gives() {
    let mut set = Set::switched_on(&[], [None; 5]);
    let mut after = |millis, take: Option<Act>| {
        take.into_iter().for_each(|act| set.act(act));
        let sides = [Measured::default(), measured(millis, Some(LIES), Some(AIR))];
        step_with(&mut set, sim(millis), sides, &[]);
        let flight = *set.flight_display(Side::Left).unwrap().unit.flight();
        let attitude = [
            flight.pitch_deg,
            flight.bank_deg,
            flight.side_force_g,
            flight.heading_deg,
            flight.turn_rate_deg_s,
        ];
        (
            attitude.map(|value| value.state()),
            flight.airspeed_kt.state(),
        )
    };
    assert_eq!(after(20, None), ([State::NoData; 5], State::NoData));
    let take = Act::TakeAttitude(Side::Left, Side::Right);
    assert_eq!(after(40, Some(take)), ([State::Valid; 5], State::NoData));
}

#[test]
fn both_displays_know_when_a_wheel_carries_the_aircraft() {
    let mut set = Set::switched_on(&[], [None; 5]);
    let wheels = [[true; 3], [false, true, false], [false; 3]];
    for (millis, gear_wow) in [20, 40, 60].into_iter().zip(wheels) {
        let airframe = sim_core::AirframeArticulation {
            gear_wow,
            ..Default::default()
        };
        step_in(&mut set, sim(millis), Default::default(), &[], &airframe);
        for side in [Side::Left, Side::Right] {
            let on_ground = set.flight_display(side).unwrap().unit.flight().on_ground;
            assert_eq!(on_ground, Some(gear_wow.contains(&true)));
        }
    }
}
