// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::readings::{AirData, Heading, Message, Range, Reading, UnitKind};
use avionics_base::time::Time;
use sim5000_avionics::flight::{AltitudeLook, Setting};
use sim5000_avionics::map;
use sim5000_avionics::minimums::{Look, Source};
use sim5000_avionics::speed_bugs::Speed;

use super::*;
use crate::sensed::{Desk, Machinery};

/// What a compass on one side says at `now` that works and has no heading.
fn compass(now: Time, number: u8) -> Sources {
    let heading = Message::measured(now, UnitKind::Attitude, number, Heading::default());
    Sources {
        has_power: true,
        attitude: None,
        heading: Some(heading),
        air: None,
        position: None,
        track: None,
        variation: None,
        utc: None,
    }
}

/// A step at `millis` that finds such a compass on both sides.
fn at(millis: u64) -> Sensed {
    let now = Time::from_micros(millis * 1_000);
    Sensed {
        now,
        left: compass(now, 1),
        right: compass(now, 2),
        centre: Machinery {
            has_power: true,
            engines: [None; 2],
            tanks: [None; 5],
        },
        on_ground: None,
        desk: Desk {
            have_power: [true; 2],
            transponder: None,
        },
    }
}

/// The same without power on the left.
fn dead(millis: u64) -> Sensed {
    let mut sensed = at(millis);
    sensed.left.has_power = false;
    sensed
}

fn steps(deck: &Deck) -> Option<u64> {
    deck.flight_display(Side::Left).map(|running| running.steps)
}

#[test]
fn a_unit_counts_the_steps_it_has_taken() {
    let mut deck = Deck::default();
    assert_eq!(steps(&deck), None, "nothing runs before the first step");
    deck.go_on(&at(20), &[]).unwrap();
    deck.go_on(&at(40), &[]).unwrap();
    assert_eq!(steps(&deck), Some(2));
    let running = deck.flight_display(Side::Left).unwrap();
    assert_eq!(
        running.unit.flight(),
        &flight(at(40).now, Side::Left, &at(40).left, &Crew::default())
    );
}

#[test]
fn a_step_that_does_not_follow_changes_nothing() {
    let mut deck = Deck::default();
    deck.go_on(&at(40), &[]).unwrap();
    let before = deck.clone();
    for millis in [40, 20] {
        assert!(deck.go_on(&dead(millis), &[]).is_err());
        assert_eq!(deck, before);
    }
}

#[test]
fn a_unit_without_power_is_not_there_and_begins_anew() {
    let mut deck = Deck::default();
    deck.go_on(&at(20), &[]).unwrap();
    deck.go_on(&dead(40), &[]).unwrap();
    assert_eq!(steps(&deck), None);
    deck.go_on(&at(60), &[]).unwrap();
    assert_eq!(steps(&deck), Some(2), "no count comes twice");
    let mut fresh = FlightUnit::START;
    fresh.step(&flight(
        at(60).now,
        Side::Left,
        &at(60).left,
        &Crew::default(),
    ));
    assert_eq!(deck.flight_display(Side::Left).unwrap().unit, &fresh);
}

#[test]
fn a_display_without_power_leaves_the_other_running() {
    let mut deck = Deck::default();
    deck.go_on(&at(20), &[]).unwrap();
    deck.go_on(&dead(40), &[]).unwrap();
    assert_eq!(steps(&deck), None);
    assert_eq!(deck.flight_display(Side::Right).unwrap().steps, 2);
}

#[test]
fn the_multi_function_display_has_power_of_its_own() {
    let mut deck = Deck::default();
    let steps = |deck: &Deck| deck.multi_function().map(|running| running.steps);
    assert_eq!(steps(&deck), None);
    deck.go_on(&at(20), &[]).unwrap();
    let mut without = at(40);
    without.centre.has_power = false;
    deck.go_on(&without, &[]).unwrap();
    assert_eq!(steps(&deck), None);
    assert_eq!(deck.flight_display(Side::Left).unwrap().steps, 2);
    let mut alone = dead(60);
    alone.right.has_power = false;
    deck.go_on(&alone, &[]).unwrap();
    assert_eq!(steps(&deck), Some(2), "no count comes twice");
    assert_eq!(deck.flight_display(Side::Right), None);
}

#[test]
fn each_controller_has_power_of_its_own() {
    let mut deck = Deck::default();
    let steps =
        |deck: &Deck| [Side::Left, Side::Right].map(|side| Some(deck.controller(side)?.steps));
    assert_eq!(steps(&deck), [None; 2]);
    deck.go_on(&at(20), &[]).unwrap();
    let mut without = at(40);
    without.desk.have_power = [false, true];
    deck.go_on(&without, &[]).unwrap();
    assert_eq!(steps(&deck), [None, Some(2)]);
    let mut without = dead(60);
    (without.right.has_power, without.centre.has_power) = (false, false);
    without.desk.have_power = [true, false];
    deck.go_on(&without, &[]).unwrap();
    assert_eq!(steps(&deck), [Some(2), None], "no count comes twice");
}

/// What both displays show as the selected heading, where they have power.
fn selected(deck: &Deck) -> [Option<u16>; 2] {
    [Side::Left, Side::Right].map(|one| {
        let running = deck.flight_display(one)?;
        running.unit.flight().selected_heading_deg
    })
}

/// A step at `millis` with these headings on the left and on the right.
fn headed(millis: u64, headings: [Option<f64>; 2]) -> Sensed {
    let mut sensed = at(millis);
    let round = Range::new(0.0, 360.0).unwrap();
    let [left, right] = headings.map(|heading| Heading {
        magnetic: heading.map_or(Reading::no_data(), |heading| {
            Reading::measured(heading, round)
        }),
        ..Heading::default()
    });
    let said = |number, heading| {
        Some(Message::measured(
            sensed.now,
            UnitKind::Attitude,
            number,
            heading,
        ))
    };
    (sensed.left.heading, sensed.right.heading) = (said(1, left), said(2, right));
    sensed
}

/// [3: PFD-067]
#[test]
fn one_knob_sets_the_selected_heading_of_both_displays() {
    let mut deck = Deck::default();
    let mut after = |sensed: Sensed, acts: &[Act]| {
        deck.go_on(&sensed, acts).unwrap();
        selected(&deck)
    };
    assert_eq!(after(at(20), &[]), [Some(360); 2]);
    let clicks = [Act::TurnHeading(3), Act::TurnHeading(-1)];
    assert_eq!(after(at(40), &clicks), [Some(2); 2]);
    assert_eq!(after(at(60), &[]), [Some(2); 2]);
    // A push takes the present heading, and a click after it counts from there.
    let both = [Some(123.4), Some(124.6)];
    assert_eq!(after(headed(80, both), &[Act::TakeHeading]), [Some(123); 2]);
    let clicks = [Act::TakeHeading, Act::TurnHeading(1)];
    assert_eq!(after(headed(100, both), &clicks), [Some(124); 2]);
    let right = [None, Some(124.6)];
    assert_eq!(
        after(headed(120, right), &[Act::TakeHeading]),
        [Some(125); 2]
    );
    assert_eq!(
        after(headed(140, [None; 2]), &[Act::TakeHeading]),
        [Some(125); 2]
    );
}

#[test]
fn the_selected_heading_outlasts_one_display_and_not_both() {
    let mut deck = Deck::default();
    deck.go_on(&at(20), &[Act::TurnHeading(90)]).unwrap();
    deck.go_on(&dead(40), &[Act::TurnHeading(1)]).unwrap();
    assert_eq!(selected(&deck), [None, Some(91)]);
    deck.go_on(&at(60), &[]).unwrap();
    assert_eq!(selected(&deck), [Some(91); 2]);
    let mut dark = dead(80);
    dark.right.has_power = false;
    deck.go_on(&dark, &[Act::TurnHeading(5)]).unwrap();
    assert_eq!(selected(&deck), [None; 2]);
    deck.go_on(&at(100), &[]).unwrap();
    assert_eq!(selected(&deck), [Some(360); 2]);
}

/// A step at `millis` with these pressure altitudes on the left and on the right.
fn flying(millis: u64, altitudes: [Option<f64>; 2]) -> Sensed {
    let mut sensed = at(millis);
    let range = Range::new(0.0, 50_000.0).unwrap();
    let [left, right] = altitudes.map(|altitude| AirData {
        pressure_altitude: altitude
            .map_or(Reading::no_data(), |feet| Reading::measured(feet, range)),
        ..AirData::default()
    });
    let said = |number, air| {
        Some(Message::measured(
            sensed.now,
            UnitKind::AirData,
            number,
            air,
        ))
    };
    (sensed.left.air, sensed.right.air) = (said(1, left), said(2, right));
    sensed
}

#[test]
fn one_knob_sets_the_selected_altitude_of_both_displays_and_the_altitude_of_the_left_counts() {
    let mut deck = Deck::default();
    let mut after = |sensed: Sensed, acts: &[Act]| {
        deck.go_on(&sensed, acts).unwrap();
        [Side::Left, Side::Right].map(|one| {
            let selected = deck
                .flight_display(one)
                .unwrap()
                .unit
                .flight()
                .selected_altitude;
            selected.map(|selected| (selected.feet, selected.look))
        })
    };
    assert_eq!(after(flying(20, [Some(8_000.0); 2]), &[]), [None; 2]);
    let up = Act::TurnAltitude {
        clicks: 2,
        held: false,
    };
    let both = [Some(8_000.0), Some(9_100.0)];
    let far = Some((10_000, AltitudeLook::Plain));
    assert_eq!(after(flying(40, both), &[up]), [far; 2]);
    let near = Some((10_000, AltitudeLook::Approaching));
    assert_eq!(after(flying(60, [None, Some(9_100.0)]), &[]), [near; 2]);
}

#[test]
fn each_display_shows_the_altitude_of_its_own_setting_and_that_they_differ() {
    let mut deck = Deck::default();
    let flown = [Some(5_000.0); 2];
    let shown = |deck: &Deck| {
        [Side::Left, Side::Right].map(|one| {
            let flight = *deck.flight_display(one).unwrap().unit.flight();
            let altitude = flight.altitude_ft.valid().unwrap();
            (flight.setting.unwrap(), altitude, flight.settings_differ)
        })
    };
    deck.go_on(&flying(20, flown), &[]).unwrap();
    let standard = (Setting::Standard, 5_000.0);
    assert_eq!(shown(&deck), [(standard.0, standard.1, false); 2]);
    // A hundred clicks up are an inch, and an inch is some 925 feet near the ground.
    let acts = [
        Act::SyncSettings(false),
        Act::TurnSetting(Side::Right, 100),
        Act::PushSetting(Side::Right),
    ];
    deck.go_on(&flying(40, flown), &acts).unwrap();
    let [left, (setting, altitude, differ)] = shown(&deck);
    assert_eq!(left, (standard.0, standard.1, true));
    assert_eq!((setting, differ), (Setting::Inches(3_092), true));
    assert!((5_850.0..6_000.0).contains(&altitude), "{altitude}");
}

/// What the left and the right display show after a step with `acts`: the altitude, and what they say of
/// the units that they take.
fn after(deck: &mut Deck, sensed: &Sensed, acts: &[Act]) -> [(Option<f64>, Vec<String>); 2] {
    deck.go_on(sensed, acts).unwrap();
    [Side::Left, Side::Right].map(|one| {
        let flight = *deck.flight_display(one).unwrap().unit.flight();
        let notices = flight.notices.into_iter().flatten();
        let notices = notices.map(|notice| notice.to_string());
        (flight.altitude_ft.valid(), notices.collect())
    })
}

/// [3: PFD-156]
#[test]
fn the_crew_has_a_display_take_the_air_data_of_the_other_side() {
    let mut deck = Deck::default();
    let failed = |millis| flying(millis, [None, Some(8_000.0)]);
    let right = Some(8_000.0);
    assert_eq!(
        after(&mut deck, &failed(20), &[]),
        [(None, vec![]), (right, vec![])],
        "it does not do so by itself"
    );
    let both = vec!["BOTH ON ADC2".to_owned()];
    let take = Act::TakeAir(Side::Left, Side::Right);
    let select = Act::TurnAltitude {
        clicks: 2,
        held: false,
    };
    assert_eq!(
        after(&mut deck, &failed(40), &[take, select]),
        [(right, both.clone()), (right, both)]
    );
    let flight = *deck.flight_display(Side::Left).unwrap().unit.flight();
    assert_eq!(flight.selected_altitude.unwrap().feet, 10_000);
    let back = Act::TakeAir(Side::Left, Side::Left);
    assert_eq!(
        after(&mut deck, &failed(60), &[back]),
        [(None, vec![]), (right, vec![])]
    );
}

/// [3: PFD-156, PFD-158]
#[test]
fn attitude_and_heading_change_together_and_a_dark_display_takes_nothing() {
    let mut deck = Deck::default();
    let mut sensed = headed(20, [Some(10.0), Some(200.0)]);
    sensed.right.has_power = false;
    let take = Act::TakeAttitude(Side::Left, Side::Right);
    deck.go_on(&sensed, &[take]).unwrap();
    let flight = *deck.flight_display(Side::Left).unwrap().unit.flight();
    assert_eq!(flight.heading_deg.valid(), Some(200.0));
    let said = flight.notices.map(|one| one.map(|one| one.to_string()));
    assert_eq!(said, [Some("USING AHRS2".to_owned()), None, None]);
    assert_eq!(deck.flight_display(Side::Right), None);
}

/// Of PFD-115 the power is here. There are no approaches yet.
#[test]
fn both_displays_show_the_minimum_until_the_power_goes_off() {
    let mut deck = Deck::default();
    deck.references.minimums.choose(Source::Baro);
    assert!(deck.references.minimums.set(257));
    let shown = |deck: &Deck| {
        [Side::Left, Side::Right].map(|side| {
            let display = deck.flight_display(side);
            display.map(|running| running.unit.minimum())
        })
    };
    deck.go_on(&at(20), &[]).unwrap();
    assert_eq!(shown(&deck), [Some(Some((257, Look::Plain))); 2]);
    deck.go_on(&dead(40), &[]).unwrap();
    deck.go_on(&at(60), &[]).unwrap();
    assert_eq!(shown(&deck), [Some(Some((257, Look::Plain))); 2]);
    let mut dark = dead(80);
    dark.right.has_power = false;
    deck.go_on(&dark, &[]).unwrap();
    deck.go_on(&at(100), &[]).unwrap();
    assert_eq!(shown(&deck), [Some(None); 2]);
}

/// [3: PFD-030]
#[test]
fn the_start_puts_the_speed_bugs_off_and_either_airspeed_those_of_the_takeoff() {
    let mut deck = Deck::default();
    let set = |deck: &mut Deck| {
        for speed in [Speed::Safety, Speed::Approach] {
            assert!(deck.references.speed_bugs.set(speed, 120));
            deck.references.speed_bugs.switch(speed, true);
        }
    };
    let shown = |deck: &Deck| {
        [Side::Left, Side::Right].map(|side| {
            let bugs = deck.flight_display(side).unwrap().unit.flight().speed_bugs;
            [Speed::Safety, Speed::Approach].map(|speed| bugs.is_on(speed))
        })
    };
    set(&mut deck);
    deck.go_on(&at(20), &[]).unwrap();
    assert_eq!(shown(&deck), [[true; 2]; 2]);
    // The right one alone is fast.
    let mut fast = at(40);
    let air = AirData {
        airspeed: Reading::measured(201.0, Range::new(0.0, 600.0).unwrap()),
        ..AirData::default()
    };
    let said = Message::measured(fast.now, UnitKind::AirData, 2, air);
    fast.right.air = Some(said);
    deck.go_on(&fast, &[]).unwrap();
    deck.go_on(&at(60), &[]).unwrap();
    assert_eq!(shown(&deck), [[false, true]; 2]);
    let mut dark = dead(80);
    dark.right.has_power = false;
    deck.go_on(&dark, &[]).unwrap();
    deck.go_on(&at(100), &[]).unwrap();
    assert_eq!(shown(&deck), [[false; 2]; 2]);
    assert_eq!(deck.references, References::default());
}

/// [3: PFD-021, PFD-022]
#[test]
fn each_display_has_the_trend_of_the_airspeed_that_it_shows() {
    let mut deck = Deck::default();
    let mut after = |steps: std::ops::Range<u16>, on_ground| {
        for step in steps {
            let mut sensed = at(u64::from(step) * 20);
            let faster = f64::from(step) * 0.02;
            let said = |number, airspeed| {
                let air = AirData {
                    airspeed: Reading::measured(airspeed, Range::new(0.0, 600.0).unwrap()),
                    ..AirData::default()
                };
                Some(Message::measured(
                    sensed.now,
                    UnitKind::AirData,
                    number,
                    air,
                ))
            };
            let air = [said(1, 100.0 + 2.0 * faster), said(2, 100.0 - faster)];
            [sensed.left.air, sensed.right.air] = air;
            sensed.on_ground = on_ground;
            deck.go_on(&sensed, &[]).unwrap();
        }
        [Side::Left, Side::Right].map(|side| {
            let unit = deck.flight_display(side).unwrap().unit;
            unit.airspeed_trend_kt().map(f64::round)
        })
    };
    assert_eq!(after(1..100, Some(false)), [Some(12.0), Some(-6.0)]);
    assert_eq!(after(100..101, Some(true)), [None; 2]);
}

/// [3: PFD-043]
#[test]
fn the_knob_for_the_altitude_stops_at_the_minimum_that_is_in_use() {
    let mut deck = Deck::default();
    assert!(deck.references.minimums.set(270));
    let mut after = |millis, source, clicks| {
        deck.references.minimums.choose(source);
        let turn = Act::TurnAltitude { clicks, held: true };
        deck.go_on(&at(millis), &[turn]).unwrap();
        deck.crew.altitude(at(millis).now).unwrap().feet
    };
    // Without a source it is none, though its altitude is kept.
    assert_eq!(after(20, Source::Off, 3), 300);
    assert_eq!(after(40, Source::Baro, -1), 270);
}

#[test]
fn a_joystick_does_nothing_below_a_controller_without_power() {
    let mut deck = Deck::default();
    deck.go_on(&at(20), &[]).unwrap();
    let turn = [Act::TurnJoystick(Side::Left, 1)];
    let range = |deck: &Deck| {
        deck.multi_function()
            .unwrap()
            .unit
            .panes
            .map(Side::Left)
            .unwrap()
            .range
    };
    let mut without = at(40);
    without.desk.have_power = [false, true];
    deck.go_on(&without, &turn).unwrap();
    assert_eq!(range(&deck), map::Range::START);
    deck.go_on(&at(60), &turn).unwrap();
    assert_eq!(range(&deck), map::Range::START.turned(1));
}
