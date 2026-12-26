// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use sim5000_avionics::flight::Flight;
use sim5000_avionics::reading::Reading;
use sim5000_avionics::speed_bugs::{Phase, SpeedBugs};

use super::*;
use crate::flight_display::{Instrument, MIDDLE};
use crate::seen::{areas, is, seen_on, texts};

/// Units for a knot on the tape.
const KNOT: f32 = 6.38;

/// Both landing speeds and two of the takeoff, with their bugs on.
fn bugs() -> SpeedBugs {
    let mut bugs = SpeedBugs::NONE;
    let values = [
        (Speed::Rotation, 107),
        (Speed::Safety, 117),
        (Speed::Reference, 108),
        (Speed::Approach, 140),
    ];
    for (speed, knots) in values {
        assert!(bugs.set(speed, knots));
        bugs.switch(speed, true);
    }
    bugs
}

/// The words of the bugs at `airspeed_kt`, each with the height of its plate's tip.
fn shown(airspeed_kt: Reading<f64>, speed_bugs: SpeedBugs) -> Vec<(String, f32)> {
    let seen = seen_on(
        Instrument::Airspeed,
        &Flight {
            airspeed_kt,
            speed_bugs,
            ..Flight::UNKNOWN
        },
    );
    let plates = areas(&seen, BLACK).into_iter();
    let tips = plates.filter_map(|plate| plate.first().filter(|at| at[0] == TIP).copied());
    let words = texts(&seen, CYAN).into_iter().map(|(word, _)| word);
    words.zip(tips.map(|tip| tip[1])).collect()
}

/// [3: PFD-028, PFD-029]
#[test]
fn a_bug_stands_beside_the_tape_at_its_speed_while_that_is_in_view() {
    let at = |airspeed: f32, value: f32| MIDDLE + (airspeed - value) * KNOT;
    let expected = [
        ("R".to_owned(), at(110.0, 107.0)),
        ("2".to_owned(), at(110.0, 117.0)),
        ("RF".to_owned(), at(110.0, 108.0)),
        ("AP".to_owned(), at(110.0, 140.0)),
    ];
    assert_eq!(shown(is(110.0), bugs()), expected);
    assert_eq!(
        shown(is(165.0), bugs()),
        [("AP".to_owned(), at(165.0, 140.0))]
    );
    let mut landing = bugs();
    landing.switch_all(Phase::Takeoff, false);
    let words = shown(is(110.0), landing).into_iter().map(|(word, _)| word);
    assert_eq!(words.collect::<Vec<_>>(), ["RF", "AP"]);
}

#[test]
fn without_an_airspeed_there_is_no_bug() {
    assert_eq!(shown(Reading::FAILED, bugs()), []);
    assert_eq!(shown(Reading::NO_DATA, bugs()), []);
}

/// 02537-03a#tab-2-1.
#[test]
fn every_label_has_room_beside_the_tape() {
    let mut bugs = SpeedBugs::NONE;
    bugs.set(Speed::EnRoute, 160);
    bugs.switch(Speed::EnRoute, true);
    let flight = Flight {
        airspeed_kt: is(160.0),
        speed_bugs: bugs,
        ..Flight::UNKNOWN
    };
    let seen = seen_on(Instrument::Airspeed, &flight);
    let plates = areas(&seen, BLACK).into_iter();
    let plate = plates.filter(|plate| plate.first().is_some_and(|at| at[0] == TIP));
    let right = plate.flatten().map(|at| at[0]).fold(0.0, f32::max);
    assert!(right > BODY && right < room(0.0, 1.0).right(), "{right}");
}
