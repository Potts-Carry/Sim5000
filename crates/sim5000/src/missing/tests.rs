// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use sim_glass::Rect;
use sim5000_avionics::flight::Flight;
use sim5000_avionics::reading::Reading;

use super::*;
use crate::colours::{CYAN, FILM, GROUND, GROUND_FAR, SKY, SKY_LOW, TAPE_EDGE, TAPE_FIGURE};
use crate::seen::{At, Seen, Shape, areas, is, lines, seen, texts};

const MISSING: [Reading<f64>; 2] = [Reading::NO_DATA, Reading::FAILED];
const AIRSPEED: Rect = Rect::new(472.0, 157.0, 130.0, 505.0);
const MACH: Rect = Rect::new(472.0, 662.0, 130.0, 45.0);
const ALTITUDE: Rect = Rect::new(1318.5, 156.5, 158.5, 506.0);
const VERTICAL_SPEED: Rect = Rect::new(1477.0, 179.5, 83.0, 461.5);
const ATTITUDE: Rect = Rect::new(602.0, 73.0, 716.5, 525.0);

/// A flight in which everything is known.
fn whole() -> Flight {
    Flight {
        pitch_deg: is(4.0),
        bank_deg: is(20.0),
        side_force_g: is(0.05),
        airspeed_kt: is(250.0),
        mach: is(0.6),
        altitude_ft: is(12_340.0),
        vertical_speed_fpm: is(1_500.0),
        heading_deg: is(78.0),
        track_deg: is(80.0),
        turn_rate_deg_s: is(1.0),
        true_airspeed_kt: is(300.0),
        ground_speed_kt: is(310.0),
        above_standard_c: is(5.0),
        utc_s: is(43_200.0),
        ..Flight::UNKNOWN
    }
}

fn corners(field: Rect) -> Vec<At> {
    let (right, foot) = (field.right(), field.bottom());
    vec![
        [field.x, field.y],
        [right, field.y],
        [right, foot],
        [field.x, foot],
    ]
}

/// Whether a cross of this colour goes from corner to corner of `field` on its dark ground.
fn crossed(seen: &[Seen], field: Rect, colour: Rgba8, ground: Rgba8) -> bool {
    let all = lines(seen, colour, 2.0);
    let [a, b, c, d] = corners(field)[..] else {
        return false;
    };
    let lines = all.contains(&[a, c]) && all.contains(&[b, d]);
    lines && areas(seen, ground).contains(&corners(field))
}

/// What is drawn from its first place on in `field`, after the ground of the cross.
fn inside(seen: &[Seen], field: Rect, ground: Rgba8) -> Vec<Seen> {
    let covers = |one: &Seen| one.shape == Shape::Area(corners(field)) && one.colour == ground;
    let from = seen.iter().position(covers).unwrap();
    let first = |one: &Seen| match &one.shape {
        Shape::Line(points, _) | Shape::Area(points) => points[0],
        Shape::Arc(at, ..) | Shape::Disc(at, _) | Shape::Text(_, at, ..) => *at,
    };
    let within = |one: &&Seen| {
        let [x, y] = first(one);
        x >= field.x && x < field.right() && y >= field.y && y < field.bottom()
    };
    seen.iter().skip(from + 1).filter(within).cloned().collect()
}

/// The words in `field`, which are the plates only.
fn words(inside: &[Seen]) -> Vec<String> {
    let word = |one: &Seen| match &one.shape {
        Shape::Text(text, ..) => Some((text.clone(), one.colour)),
        _ => None,
    };
    let all: Vec<_> = inside.iter().filter_map(word).collect();
    assert!(all.iter().all(|(_, colour)| *colour == BLACK), "{all:?}");
    all.into_iter().map(|(text, _)| text).collect()
}

const RED_GROUND: Rgba8 = Rgba8::rgb(64, 0, 0);
const PALE_RED: Rgba8 = Rgba8::rgb(191, 127, 127);
const PALE_AMBER: Rgba8 = Rgba8::rgb(191, 191, 127);

/// [3: PFD-136, PFD-151]
#[test]
fn without_pitch_or_bank_the_attitude_is_crossed_out() {
    let flights = MISSING.into_iter().flat_map(|gone| {
        let pitch = Flight {
            pitch_deg: gone,
            ..whole()
        };
        let bank = Flight {
            bank_deg: gone,
            ..whole()
        };
        let both = Flight {
            pitch_deg: gone,
            bank_deg: gone,
            ..whole()
        };
        [pitch, bank, both]
    });
    // The pointer stands at zero even if the bank is known, so both plates have to say that it is none.
    let plates = ["ROL", "PIT"];
    for flight in flights {
        let seen = seen(&flight);
        assert!(crossed(&seen, ATTITUDE, RED, RED_GROUND));
        for colour in [SKY, SKY_LOW, GROUND, GROUND_FAR] {
            assert!(!seen.iter().any(|one| one.colour == colour));
        }
        let inside = inside(&seen, ATTITUDE, RED_GROUND);
        // No figure of the pitch scale, and nothing that is as bright as a live sign but the plates.
        assert_eq!(words(&inside), plates);
        let bar = |corners: &&Vec<At>| corners.len() == 4 && corners[0][1] < 200.0;
        assert_eq!(areas(&inside, PALE_RED).iter().filter(bar).count(), 0);
        let above = areas(&inside, WHITE)
            .into_iter()
            .filter(|area| area[0][1] < 583.0);
        assert_eq!(above.count(), plates.len());
        // The pointer stands under the triangle at zero, whatever the bank is.
        let tips: Vec<At> = areas(&inside, PALE_RED)
            .into_iter()
            .filter(|corners| corners.len() == 3 && corners[0][1] < 200.0)
            .map(|corners| corners[0])
            .collect();
        assert_eq!(tips.len(), 2);
        assert!(tips.iter().all(|tip| (tip[0] - 960.0).abs() < 0.1));
        assert!(
            inside
                .iter()
                .any(|one| matches!(one.shape, Shape::Arc(..)) && one.colour == PALE_RED)
        );
        // The two wedges of the aircraft.
        let wedges = areas(&inside, PALE_RED)
            .into_iter()
            .filter(|area| area[0] == [960.0, 410.5]);
        assert_eq!(wedges.count(), 2);
    }
}

/// A tape that is crossed out has its plate, pale ticks and nothing else that is bright.
fn only_ticks(seen: &[Seen], field: Rect, name: &str) {
    assert!(crossed(seen, field, RED, RED_GROUND));
    let inside = inside(seen, field, RED_GROUND);
    assert_eq!(words(&inside), [name]);
    assert!(inside.iter().any(|one| one.colour == PALE_RED));
    for one in &inside {
        let plate = matches!(one.shape, Shape::Area(_)) && one.colour == WHITE;
        assert!(
            plate || [PALE_RED, RED, BLACK].contains(&one.colour),
            "{one:?}"
        );
    }
    assert_eq!(areas(&inside, WHITE).len(), 1);
    // No box of a pointer.
    assert!(areas(&inside, BLACK).is_empty());
}

/// [3: PFD-137]
#[test]
fn without_an_airspeed_its_tape_is_crossed_out() {
    for airspeed_kt in MISSING {
        let seen = seen(&Flight {
            airspeed_kt,
            ..whole()
        });
        only_ticks(&seen, AIRSPEED, "IAS");
    }
}

/// [3: PFD-138]
#[test]
fn without_an_altitude_its_tape_is_crossed_out() {
    for altitude_ft in MISSING {
        let seen = seen(&Flight {
            altitude_ft,
            ..whole()
        });
        only_ticks(&seen, ALTITUDE, "ALT");
    }
}

/// [3: PFD-139]
#[test]
fn without_a_vertical_speed_its_scale_is_crossed_out_in_amber() {
    for vertical_speed_fpm in MISSING {
        let seen = seen(&Flight {
            vertical_speed_fpm,
            ..whole()
        });
        let ground = Rgba8::rgb(64, 64, 0);
        assert!(crossed(&seen, VERTICAL_SPEED, AMBER, ground));
        let inside = inside(&seen, VERTICAL_SPEED, ground);
        let pale = inside.iter().filter(|one| one.colour == PALE_AMBER);
        // Twelve ticks and the two lines of the mark at zero.
        assert_eq!(pale.count(), 14);
        assert!(
            inside
                .iter()
                .all(|one| [PALE_AMBER, AMBER].contains(&one.colour))
        );
    }
}

/// [3: PFD-140, PFD-141]
#[test]
fn a_missing_value_has_its_name_in_black_on_a_white_plate() {
    // The dark edges of single figures and letters are black as well.
    let name = |one: &(String, At)| one.0.len() == 3 && one.0.chars().all(char::is_alphabetic);
    let plates = |flight: &Flight| -> Vec<(String, At)> {
        texts(&seen(flight), BLACK)
            .into_iter()
            .filter(name)
            .collect()
    };
    assert!(plates(&whole()).is_empty());
    let all = plates(&Flight::UNKNOWN);
    let at = |name: &str| all.iter().find(|(text, _)| text == name).unwrap().1;
    assert_eq!(all.len(), 5);
    let white = areas(&seen(&Flight::UNKNOWN), WHITE);
    for (name, [x, y]) in &all {
        let spans = |area: &&Vec<At>| {
            let across = area.iter().map(|at| at[0]);
            let down = area.iter().map(|at| at[1]);
            let (left, right) = (
                across.clone().fold(f32::MAX, f32::min),
                across.fold(0.0, f32::max),
            );
            let (top, foot) = (
                down.clone().fold(f32::MAX, f32::min),
                down.fold(0.0, f32::max),
            );
            (left..right).contains(x) && (top..foot).contains(y)
        };
        assert_eq!(white.iter().filter(spans).count(), 1, "{name}");
    }
    let [rol, pit, hdg] = ["ROL", "PIT", "HDG"].map(at);
    assert!(rol[0] < pit[0] && pit[0] < ALTITUDE.x && rol[1] == pit[1]);
    // As high as the box of the selected altitude, which is over the tape.
    assert!((107.0..ALTITUDE.y).contains(&rol[1]));
    assert!(hdg[0] > 1_023.5);
    // On its tape, below the middle, where the lines of the cross meet.
    for (name, tape, wanted) in [
        ("IAS", AIRSPEED, [510.0, 455.0]),
        ("ALT", ALTITUDE, [1385.0, 455.0]),
    ] {
        let place = at(name);
        assert_eq!(place, wanted);
        let plate = white.iter().find(|area| {
            let near = |at: &At| (at[0] - place[0]).abs() < 34.0 && (at[1] - place[1]).abs() < 15.0;
            area.iter().all(near)
        });
        let plate = plate.unwrap();
        assert!(
            plate
                .iter()
                .all(|at| tape.contains(pt(at[0], at[1])) && at[1] > tape.centre().y)
        );
    }
}

/// [3: PFD-142]
#[test]
fn a_lost_mach_number_leaves_its_box_crossed_out_while_there_is_an_airspeed() {
    for mach in MISSING {
        let alone = seen(&Flight { mach, ..whole() });
        assert!(crossed(&alone, MACH, RED, RED_GROUND));
        assert!(
            !texts(&alone, WHITE)
                .iter()
                .any(|(text, _)| text.starts_with('M'))
        );
        let both = seen(&Flight {
            mach,
            airspeed_kt: mach,
            ..whole()
        });
        assert!(!crossed(&both, MACH, RED, RED_GROUND));
        assert!(
            !texts(&both, WHITE)
                .iter()
                .any(|(text, _)| text.starts_with('M'))
        );
    }
    // Crossed out at any airspeed, also on the ground.
    let parked = Flight {
        mach: Reading::NO_DATA,
        airspeed_kt: is(0.0),
        ..whole()
    };
    assert!(crossed(&seen(&parked), MACH, RED, RED_GROUND));
    // A low one is no lost one.
    let low = seen(&Flight {
        mach: is(0.2),
        ..whole()
    });
    assert!(!crossed(&low, MACH, RED, RED_GROUND));
}

/// [3: PFD-143]
#[test]
fn without_a_value_for_slip_there_is_no_bar() {
    let level = Flight {
        bank_deg: is(0.0),
        ..whole()
    };
    let bars = |flight: &Flight| {
        let all = areas(&seen(flight), WHITE).into_iter();
        all.filter(|bar| bar.len() == 4 && (bar[0][1] - 167.0).abs() < 0.1)
            .count()
    };
    assert_eq!(bars(&level), 1);
    for side_force_g in MISSING {
        assert_eq!(
            bars(&Flight {
                side_force_g,
                ..level
            }),
            0
        );
    }
}

#[test]
fn with_everything_known_nothing_is_crossed_out() {
    let seen = seen(&whole());
    assert!(lines(&seen, RED, 2.0).is_empty() && lines(&seen, AMBER, 2.0).is_empty());
    assert!(!texts(&seen, TAPE_FIGURE).is_empty());
}

#[test]
fn the_names_fit_on_their_plates() {
    let faces = sim_glass::Faces::load().unwrap();
    let width = |height: f32, name: &str| faces.width(FaceId::Flight, height, name).unwrap();
    for (name, letters, plate) in [
        ("PIT", 14.7, 45.0),
        ("ROL", 14.7, 45.0),
        ("IAS", ON_TAPE_LETTERS, 67.0),
        ("ALT", ON_TAPE_LETTERS, 67.0),
    ] {
        let width = width(letters, name);
        assert!(width < plate, "{name}: {width}");
    }
    assert!(width(21.7, "HDG") < 68.5);
}

/// [3: PFD-149]
#[test]
fn an_altimeter_setting_that_is_not_known_has_dashes_in_its_box() {
    let shown = texts(&seen(&whole()), CYAN);
    let [(text, [x, y])] = &shown[..] else {
        panic!("{shown:?}")
    };
    assert_eq!(text, "----");
    assert!((ALTITUDE.x..ALTITUDE.right()).contains(x) && *y > ALTITUDE.bottom());
}

/// [3: PFD-150]
#[test]
fn a_mach_number_that_is_known_stays_when_the_airspeed_is_lost() {
    for airspeed_kt in MISSING {
        let seen = seen(&Flight {
            airspeed_kt,
            ..whole()
        });
        let in_box =
            |(text, at): &(String, At)| text == "M .600" && MACH.contains(pt(at[0], at[1]));
        assert!(texts(&seen, WHITE).iter().any(in_box));
        assert!(!crossed(&seen, MACH, RED, RED_GROUND));
    }
}

#[test]
fn a_crossed_out_tape_has_no_edge_of_its_own() {
    let of_a_tape = |one: &&Seen| [FILM, TAPE_EDGE].contains(&one.colour);
    assert!(seen(&whole()).iter().any(|one| of_a_tape(&one)));
    // The box of the selected altitude above the tape keeps its edge.
    let is_above = |one: &&Seen| match &one.shape {
        Shape::Line(points, _) => points.iter().all(|at| at[1] < ALTITUDE.y + 0.1),
        _ => false,
    };
    let mut left = seen(&Flight::UNKNOWN);
    left.retain(|one| !is_above(&one));
    assert_eq!(left.iter().find(of_a_tape), None);
}

#[test]
fn a_value_with_more_figures_than_the_pointer_is_shown_as_missing() {
    let airspeed = |airspeed: f64| {
        let flight = Flight {
            airspeed_kt: is(airspeed),
            ..whole()
        };
        crossed(&seen(&flight), AIRSPEED, RED, RED_GROUND)
    };
    assert_eq!([999.0, 1_000.0, 1_250.0].map(airspeed), [false, true, true]);
    let altitude = |altitude: f64| {
        let flight = Flight {
            altitude_ft: is(altitude),
            ..whole()
        };
        crossed(&seen(&flight), ALTITUDE, RED, RED_GROUND)
    };
    assert_eq!([99_980.0, 100_000.0].map(altitude), [false, true]);
    assert_eq!([-99_980.0, -100_000.0].map(altitude), [false, true]);
    let rate = |rate: f64| {
        let flight = Flight {
            vertical_speed_fpm: is(rate),
            ..whole()
        };
        crossed(&seen(&flight), VERTICAL_SPEED, AMBER, Rgba8::rgb(64, 64, 0))
    };
    assert_eq!([-9_950.0, -100_000.0].map(rate), [false, true]);
}

#[test]
fn an_angle_that_is_none_is_shown_as_missing() {
    let with = |change: fn(&mut Flight, Reading<f64>), value: Reading<f64>| {
        let mut flight = whole();
        change(&mut flight, value);
        seen(&flight)
    };
    // Straight up is the greatest pitch.
    let pitch = |value| with(|flight, value| flight.pitch_deg = value, value);
    for (degrees, is_lost) in [(90.0, false), (-90.0, false), (91.0, true), (-91.0, true)] {
        assert_eq!(pitch(is(degrees)) == pitch(Reading::FAILED), is_lost);
    }
    for beyond in [360.5, -400.0, 1e300, -1e300] {
        for change in [
            (|flight, value| flight.pitch_deg = value) as fn(&mut Flight, Reading<f64>),
            |flight, value| flight.bank_deg = value,
            |flight, value| flight.heading_deg = value,
            |flight, value| flight.track_deg = value,
        ] {
            assert_eq!(with(change, is(beyond)), with(change, Reading::FAILED));
        }
    }
}

#[test]
fn a_mach_number_without_room_in_its_box_is_crossed_out() {
    let mach = |mach: f64| {
        let flight = Flight {
            mach: is(mach),
            ..whole()
        };
        let seen = seen(&flight);
        let words = texts(&seen, WHITE);
        let shown = words.iter().any(|(text, _)| text.starts_with('M'));
        (shown, crossed(&seen, MACH, RED, RED_GROUND))
    };
    assert_eq!(mach(9.999), (true, false));
    assert_eq!([10.0, 1e300].map(mach), [(false, true); 2]);
}
