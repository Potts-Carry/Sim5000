// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::*;

fn is(value: f64) -> Reading<f64> {
    Reading::measured(value, value..=value)
}

/// Heading 100 and track 110 from a magnetic north that is 10 degrees west of the true one.
fn told() -> Told {
    Told {
        has_position: true,
        heading_deg: is(100.0),
        track_deg: is(110.0),
        east_deg: is(-10.0),
        airspeed_kt: is(250.0),
    }
}

fn map(orientation: Orientation, told: Told) -> Map {
    let mut map = Map {
        orientation,
        ..Map::START
    };
    map.step(told);
    map
}

/// What is at the top, its angle from magnetic north, and where north and the nose are.
fn seen(map: &Map) -> (Orientation, [Option<f64>; 3]) {
    (map.top(), [map.at_top(), map.north(), map.nose()])
}

/// [3: MAP-002] [3: MAP-003]
#[test]
fn each_orientation_has_its_own_top_and_north_is_the_true_one() {
    use Orientation::{Heading, North, Track};
    assert_eq!(Map::START.orientation, Heading);
    let angles = |of| seen(&map(of, told()));
    assert_eq!(
        angles(Heading),
        (Heading, [Some(100.0), Some(-90.0), Some(0.0)])
    );
    assert_eq!(
        angles(Track),
        (Track, [Some(110.0), Some(-100.0), Some(-10.0)])
    );
    assert_eq!(angles(North), (North, [None, Some(0.0), Some(90.0)]));
}

/// [3: MAP-008]
#[test]
fn what_is_missing_leaves_the_top_to_north() {
    use Orientation::{Heading, North, Track};
    let no_heading = Told {
        heading_deg: Reading::FAILED,
        ..told()
    };
    let north = (North, [None, Some(0.0), None]);
    assert_eq!(seen(&map(Heading, no_heading)), north);
    assert_eq!(seen(&map(North, no_heading)), north);
    let by_track = (Track, [Some(110.0), Some(-100.0), None]);
    assert_eq!(seen(&map(Track, no_heading)), by_track);
    let no_track = Told {
        track_deg: Reading::NO_DATA,
        ..told()
    };
    let to_the_heading = (North, [None, Some(0.0), Some(90.0)]);
    assert_eq!(seen(&map(Track, no_track)), to_the_heading);
}

#[test]
fn without_the_variation_nothing_is_said_of_true_north() {
    let told = Told {
        east_deg: Reading::NO_DATA,
        ..told()
    };
    let up = |of| seen(&map(of, told)).1;
    assert_eq!(up(Orientation::Heading), [Some(100.0), None, Some(0.0)]);
    assert_eq!(up(Orientation::North), [None, Some(0.0), None]);
}

/// [3: MAP-009] [3: MAP-010]
#[test]
fn a_position_goes_on_by_airspeed_and_heading_until_either_is_lost() {
    let gone = Told {
        has_position: false,
        ..told()
    };
    let no_heading = Told {
        heading_deg: Reading::NO_DATA,
        ..gone
    };
    let no_airspeed = Told {
        airspeed_kt: Reading::FAILED,
        ..gone
    };
    let mut map = Map::START;
    let mut after = |told| {
        map.step(told);
        map.position()
    };
    assert_eq!(after(gone), Position::Unknown, "there has been none");
    for lost in [no_heading, no_airspeed] {
        assert_eq!(after(told()), Position::Measured);
        assert_eq!(after(gone), Position::Reckoned);
        assert_eq!(after(gone), Position::Reckoned);
        assert_eq!(after(lost), Position::Unknown);
        assert_eq!(
            after(gone),
            Position::Unknown,
            "nobody knows how far it went"
        );
    }
}

/// [3: MAP-007]
#[test]
fn a_position_needs_no_heading() {
    let bare = Told {
        has_position: true,
        ..Told::NOTHING
    };
    assert_eq!(
        map(Orientation::Heading, bare).position(),
        Position::Measured
    );
}
