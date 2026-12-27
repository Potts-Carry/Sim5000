// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use sim_glass::{Faces, UnitFrame};
use sim5000_avionics::dial::FAN;
use sim5000_avionics::map::Told;
use sim5000_avionics::multi_function::MultiFunction;
use sim5000_avionics::reading::Reading;
use sim5000_avionics::strip::EngineStrip;

use super::*;
use crate::MultiFunctionDisplay;
use crate::seen::{At, Seen, Shape, areas, between, is, lines, near, of, texts};

/// On a heading of 298 and a track of 303, both from a magnetic north that is 10 degrees west of the true one.
fn told() -> Told {
    Told {
        has_position: true,
        heading_deg: is(298.0),
        track_deg: is(303.0),
        east_deg: is(-10.0),
        airspeed_kt: is(250.0),
    }
}

fn frame(map: Map) -> UnitFrame {
    let strip = EngineStrip::unknown(FAN);
    let unit = MultiFunction { strip, map };
    MultiFunctionDisplay::new().unwrap().frame(&unit).unwrap()
}

/// What the pane shows after the units have `told` this, one after the other.
fn after(orientation: Orientation, told: &[Told]) -> Vec<Seen> {
    let mut map = Map::START;
    map.orientation = orientation;
    for told in told {
        map.step(*told);
    }
    // The strip is at the left of it.
    between(of(&frame(map)), [423.0, 1_920.0])
}

/// Degrees from the top to the right, from -180 to 180, and the distance, both from `middle`.
fn place(middle: Point, [x, y]: At) -> (f32, f32) {
    let (right, up) = (x - middle.x, middle.y - y);
    (right.atan2(up).to_degrees(), right.hypot(up))
}

fn word(seen: &[Seen], word: &str) -> Option<At> {
    let mut all = seen.iter().filter_map(|one| match &one.shape {
        Shape::Text(text, at, ..) if text == word => Some(*at),
        _ => None,
    });
    all.next()
}

fn arcs(seen: &[Seen]) -> Vec<(At, f32, [f32; 2])> {
    let arc = |one: &Seen| match &one.shape {
        Shape::Arc(at, radius, sweep) if one.colour == WHITE => Some((*at, *radius, *sweep)),
        _ => None,
    };
    seen.iter().filter_map(arc).collect()
}

/// The direction in which the wings of the white aircraft at `at` have their middle, and the nose lies: the
/// corner that is farthest forward on its axis. None when there is no aircraft.
fn nose(seen: &[Seen], at: Point) -> Option<f32> {
    let corners = areas(seen, WHITE).into_iter().flatten();
    let near = corners.map(|corner| place(at, corner));
    // The nose is 25.8 units before the middle and nearly on the axis; nothing else has that distance.
    let noses = near.filter(|(_, far)| (far - 25.8).abs() < 0.05);
    let angles: Vec<f32> = noses.map(|(angle, _)| angle).collect();
    let [one, other] = angles[..] else {
        return None;
    };
    Some((one + other) / 2.0)
}

/// Where the point of the arrow to north is, in degrees from the top.
fn arrow_of(seen: &[Seen]) -> Option<f32> {
    let arrows = areas(seen, WHITE).into_iter();
    let mut points = arrows.map(|corners| place(NORTH, corners[0]));
    points
        .find(|(_, far)| (far - 30.0).abs() < 0.05)
        .map(|(angle, _)| angle)
}

/// The angles of the white lines between these distances from the middle of the arc, sorted.
fn ticks(seen: &[Seen], [from, to]: [f32; 2]) -> Vec<f32> {
    let fits = |at: At, far: f32| (place(LOWER.at, at).1 - LOWER.radius - far).abs() < 0.1;
    let all = lines(seen, WHITE, LINE).into_iter();
    let all = all.filter(|[a, b]| fits(*a, from) && fits(*b, to));
    let mut angles: Vec<f32> = all.map(|[a, _]| place(LOWER.at, a).0).collect();
    angles.sort_by(f32::total_cmp);
    angles
}

fn same(some: &[f32], wanted: &[f32]) {
    let fits = some.iter().zip(wanted).all(|(a, b)| (a - b).abs() < 0.05);
    assert!(some.len() == wanted.len() && fits, "{some:?} {wanted:?}");
}

/// [3: MAP-001]
#[test]
fn the_pane_has_all_beside_the_engines_below_the_navigation_data() {
    let seen = after(Orientation::Heading, &[told()]);
    let title = areas(&seen, CYAN).remove(0);
    assert_eq!(title[0], [424.0, 47.0]);
    assert_eq!(title[2], [1_920.0, 74.0]);
    assert!(near(
        word(&seen, "Navigation Map").unwrap(),
        [1_172.0, 60.5]
    ));
    let border = seen.iter().find_map(|one| match &one.shape {
        Shape::Line(points, width) if one.colour == CYAN => Some((points.clone(), *width)),
        _ => None,
    });
    let (corners, width) = border.unwrap();
    assert_eq!(width, BORDER);
    assert_eq!(
        [corners[0], corners[2]],
        [[426.0, 49.0], [1_918.0, 1_198.0]]
    );
}

/// [3: MAP-002] [3: MAP-003]
#[test]
fn a_word_and_an_arrow_say_which_way_is_up() {
    for (orientation, name, north) in [
        (Orientation::Heading, "HDG UP", 72.0),
        (Orientation::Track, "TRK UP", 67.0),
        (Orientation::North, "NORTH UP", 0.0),
    ] {
        let seen = after(orientation, &[told()]);
        for other in ["HDG UP", "TRK UP", "NORTH UP"] {
            assert_eq!(word(&seen, other).is_some(), other == name, "{other}");
        }
        assert_eq!(word(&seen, name), Some([434.0, 87.0]));
        same(&[arrow_of(&seen).unwrap()], &[north]);
        assert_eq!(
            texts(&seen, BLACK)
                .iter()
                .filter(|(text, _)| text == "N")
                .count(),
            1
        );
    }
    let unknown = Told {
        east_deg: Reading::NO_DATA,
        ..told()
    };
    let seen = after(Orientation::Heading, &[unknown]);
    assert_eq!((arrow_of(&seen), word(&seen, "N")), (None, None));
}

/// [3: MAP-004]
#[test]
fn the_range_is_on_the_ring_and_half_of_that_to_the_upper_edge() {
    for (orientation, middle) in [(Orientation::Heading, LOWER), (Orientation::North, MIDDLE)] {
        let seen = after(orientation, &[told()]);
        let to_the_edge = middle.at.y - TITLE.bottom();
        let part = middle.radius / to_the_edge;
        assert!((part - 0.5).abs() < 0.01, "{part}");
        let written = texts(&seen, CYAN);
        let names: Vec<&str> = written.iter().map(|(text, _)| text.as_str()).collect();
        assert_eq!(names, ["15", "NM"]);
        let (angle, far) = place(middle.at, written[1].1);
        assert!((-60.0..-30.0).contains(&angle), "{angle}");
        assert!((far - middle.radius).abs() < 20.0, "{far}");
    }
}

/// [3: MAP-011]
#[test]
fn a_range_is_written_in_its_own_unit() {
    let written = |range| {
        let mut map = Map::START;
        map.range = range;
        map.step(told());
        let seen = between(of(&frame(map)), [423.0, 1_920.0]);
        texts(&seen, CYAN)
            .into_iter()
            .map(|(text, _)| text)
            .collect::<Vec<_>>()
    };
    for (range, figures, unit) in [
        (Range::Feet(250), "250", "FT"),
        (Range::Miles(0.75), "0.75", "NM"),
        (Range::Miles(2.5), "2.5", "NM"),
        (Range::Miles(1000.0), "1000", "NM"),
    ] {
        assert_eq!(written(range), [figures, unit]);
    }
}

/// [3: MAP-005]
#[test]
fn the_aircraft_has_a_ring_around_it_or_an_arc_ahead() {
    let seen = after(Orientation::North, &[told()]);
    let (at, radius, sweep) = arcs(&seen).remove(0);
    assert_eq!((at, radius), ([1_172.0, 637.0], 281.0));
    assert!((sweep[1].abs() - 360.0).abs() < 0.1);
    same(&[nose(&seen, MIDDLE.at).unwrap()], &[-72.0]);
    for (orientation, turned) in [(Orientation::Heading, 0.0), (Orientation::Track, -5.0)] {
        let seen = after(orientation, &[told()]);
        let (at, radius, sweep) = arcs(&seen).remove(0);
        assert_eq!((at, radius), ([1_172.0, 852.0], 390.0));
        same(&sweep, &[-58.0, 116.0]);
        assert_eq!(arcs(&seen).len(), 1);
        same(&[nose(&seen, LOWER.at).unwrap()], &[turned]);
    }
}

/// [3: MAP-006]
#[test]
fn the_arc_is_a_compass_with_a_mark_at_its_top() {
    let seen = after(Orientation::Heading, &[told()]);
    let inside: Vec<f32> = (0..12_u8).map(|n| f32::from(n) * 10.0 - 58.0).collect();
    same(&ticks(&seen, [-8.5, 0.0]), &inside);
    same(&ticks(&seen, [0.0, 10.0]), &[-58.0, 58.0]);
    for (figures, angle) in [("240", -58.0), ("270", -28.0), ("300", 2.0), ("330", 32.0)] {
        let (seen, far) = place(LOWER.at, word(&seen, figures).unwrap());
        same(&[seen, far], &[angle, 366.0]);
    }
    assert_eq!(word(&seen, "210"), None);
    assert_eq!(word(&seen, "360"), None);
    let tip = [1_172.0, 470.5];
    let triangle = |seen: &[Seen]| areas(seen, WHITE).iter().any(|area| near(area[0], tip));
    assert!(triangle(&seen));
    let seen = after(Orientation::Track, &[told()]);
    same(&ticks(&seen, [0.0, 10.0]), &[-58.0, 0.0, 58.0]);
    assert!(!triangle(&seen));
    // North is 360 and not 0.
    let to_north = Told {
        heading_deg: is(1.0),
        ..told()
    };
    let seen = after(Orientation::Heading, &[to_north]);
    assert!(word(&seen, "360").is_some() && word(&seen, "000").is_none());
}

/// [3: MAP-007] [3: MAP-008]
#[test]
fn without_a_heading_a_round_symbol_stands_there_and_north_is_up() {
    let no_heading = Told {
        heading_deg: Reading::FAILED,
        ..told()
    };
    let grey = |seen: &[Seen]| {
        let disc = Shape::Disc([1_172.0, 637.0], 15.0);
        seen.iter()
            .any(|one| one.colour == GREY && one.shape == disc)
    };
    let seen = after(Orientation::Heading, &[no_heading]);
    assert_eq!(nose(&seen, MIDDLE.at), None);
    assert!(grey(&seen));
    assert!(word(&seen, "NORTH UP").is_some());
    assert_eq!(arcs(&seen)[0].0, [1_172.0, 637.0]);
    assert!(!grey(&after(Orientation::North, &[told()])));
}

/// [3: MAP-009] [3: MAP-010]
#[test]
fn a_reckoned_position_is_named_and_a_lost_one_takes_the_aircraft_away() {
    let gone = Told {
        has_position: false,
        ..told()
    };
    const NONE: &str = "NO FMS POSITION";
    // The only words in amber, with their middle about there. What is seen of them is their left end.
    let says = |seen: &[Seen], words: &str, [x, y]: At| {
        let all = texts(seen, AMBER);
        let [(text, at)] = &all[..] else {
            panic!("{all:?}");
        };
        let half = Faces::load().unwrap();
        let size = if words == NONE { 22.0 } else { 17.0 };
        let half = half.width(FaceId::FlightBold, size, words).unwrap() / 2.0;
        assert_eq!(text, words);
        assert!(near(*at, [x - half, y]), "{at:?}");
    };
    let seen = after(Orientation::Heading, &[told()]);
    assert_eq!((word(&seen, "DR"), word(&seen, NONE)), (None, None));
    let seen = after(Orientation::Heading, &[told(), gone]);
    says(&seen, "DR", [1_172.0, 852.0]);
    assert!(nose(&seen, LOWER.at).is_some());
    let seen = after(Orientation::Heading, &[gone]);
    says(&seen, NONE, [1_172.0, 637.0]);
    assert_eq!(nose(&seen, LOWER.at), None);
    assert_eq!(arcs(&seen), []);
    assert_eq!(texts(&seen, CYAN), []);
    assert!(word(&seen, "HDG UP").is_some());
}
