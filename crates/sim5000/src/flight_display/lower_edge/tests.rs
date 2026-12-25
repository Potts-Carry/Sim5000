// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use indicate_instrument_scene::HAlign;
use sim_glass::Faces;

use super::*;
use crate::colours::AMBER;
use crate::seen::{At, Seen, Shape, areas, is, lines, seen, texts};

const NAMES: [&str; 5] = ["TAS", "GS", "ISA", "TMR", "UTC"];

/// As in the figure of the guide.
fn figure() -> Flight {
    Flight {
        true_airspeed_kt: is(226.0),
        ground_speed_kt: is(225.0),
        above_standard_c: is(0.0),
        utc_s: is(51_711.0),
        ..Flight::UNKNOWN
    }
}

/// The place of a name.
fn name(seen: &[Seen], name: &str) -> At {
    let found = texts(seen, WHITE)
        .into_iter()
        .find(|(text, _)| text == name);
    found.unwrap().1
}

/// What stands to the right of a name on its line, from the left, up to the next name.
fn beside(seen: &[Seen], of: &str) -> String {
    let [left, line] = name(seen, of);
    let mut all = texts(seen, WHITE);
    all.retain(|(_, at)| at[0] > left && (at[1] - line).abs() < 5.0);
    all.sort_by(|a, b| a.1[0].total_cmp(&b.1[0]));
    let own = all.into_iter().map(|(text, _)| text);
    own.take_while(|text| !NAMES.contains(&text.as_str()))
        .collect()
}

/// [3: PFD-002]
#[test]
fn speeds_are_at_the_left_and_time_and_temperature_at_the_right_of_the_lower_edge() {
    let seen = seen(&figure());
    let [tas, gs, isa, tmr, utc] = NAMES.map(|one| name(&seen, one));
    assert!(tas[0] == gs[0] && tas[1] < gs[1]);
    assert!(tmr[0] == utc[0] && tmr[1] < utc[1]);
    assert!(isa[1] == utc[1] && isa[0] < utc[0]);
    assert!(gs[0] < 960.0 && isa[0] > 960.0);
    // The strip goes from side to side, with its values above the softkeys.
    let strip = areas(&seen, BLACK)
        .into_iter()
        .find(|area| area[0] == [0.0, WHOLE.y] && area[2] == [1920.0, 1200.0]);
    assert!(strip.is_some());
    for at in [tas, gs, isa, tmr, utc] {
        assert!((WHOLE.y + 10.0..1_119.5 - 10.0).contains(&at[1]), "{at:?}");
    }
}

#[test]
fn the_compass_lies_over_the_strip() {
    let seen = seen(&figure());
    let place = |shape: &dyn Fn(&Shape) -> bool| seen.iter().position(|one| shape(&one.shape));
    let strip = place(&|shape| matches!(shape, Shape::Area(at) if at[0] == [0.0, WHOLE.y]));
    let lowest =
        |at: &Shape| matches!(at, Shape::Line(ends, _) if ends.iter().any(|end| end[1] > WHOLE.y));
    assert!(strip.unwrap() < place(&lowest).unwrap());
}

/// [3: PFD-003]
#[test]
fn speeds_are_in_whole_knots() {
    let seen_figure = seen(&figure());
    assert_eq!(beside(&seen_figure, "TAS"), "226KT");
    assert_eq!(beside(&seen_figure, "GS"), "225KT");
    let slow = seen(&Flight {
        true_airspeed_kt: is(98.6),
        ground_speed_kt: is(-0.3),
        ..figure()
    });
    assert_eq!(beside(&slow, "TAS"), "99KT");
    assert_eq!(beside(&slow, "GS"), "0KT");
}

/// [3: PFD-004]
#[test]
fn the_temperature_has_its_sign() {
    for (above, shown) in [
        (0.0, "+0°C"),
        (-0.4, "+0°C"),
        (12.4, "+12°C"),
        (-7.6, "-8°C"),
    ] {
        let seen = seen(&Flight {
            above_standard_c: is(above),
            ..figure()
        });
        assert_eq!(beside(&seen, "ISA"), shown);
    }
}

/// [3: PFD-154]
#[test]
fn time_and_timer_are_in_hours_minutes_and_seconds() {
    for (utc_s, timer_s, utc, timer) in [
        (51_711.0, 0, "14:21:51", "0:00:00"),
        (0.0, 59, "00:00:00", "0:00:59"),
        (3_661.999, 3_600, "01:01:01", "1:00:00"),
        (86_399.9, 359_999, "23:59:59", "99:59:59"),
    ] {
        let seen = seen(&Flight {
            utc_s: is(utc_s),
            timer_s,
            ..figure()
        });
        assert_eq!(beside(&seen, "UTC"), utc);
        assert_eq!(beside(&seen, "TMR"), timer);
    }
}

/// The fields with a cross on the strip: the corners from left to right.
fn crossed(seen: &[Seen]) -> Vec<[At; 2]> {
    let mut all = lines(seen, AMBER, 2.0);
    all.retain(|[from, to]| from[1] > WHOLE.y && from[0] < to[0]);
    all.sort_by(|a, b| {
        a[0][0]
            .total_cmp(&b[0][0])
            .then(a[0][1].total_cmp(&b[0][1]))
    });
    all
}

/// [3: PFD-155]
#[test]
fn a_value_that_is_missing_has_a_cross_and_keeps_its_name() {
    assert_eq!(crossed(&seen(&figure())), Vec::<[At; 2]>::new());
    let none = Reading::NO_DATA;
    let all = figure();
    for (of, flight) in [
        (
            "TAS",
            Flight {
                true_airspeed_kt: none,
                ..all
            },
        ),
        (
            "GS",
            Flight {
                ground_speed_kt: none,
                ..all
            },
        ),
        (
            "ISA",
            Flight {
                above_standard_c: none,
                ..all
            },
        ),
        ("UTC", Flight { utc_s: none, ..all }),
        // These have no room, or are none.
        (
            "TAS",
            Flight {
                true_airspeed_kt: is(999.6),
                ..all
            },
        ),
        (
            "GS",
            Flight {
                ground_speed_kt: is(-0.6),
                ..all
            },
        ),
        (
            "GS",
            Flight {
                ground_speed_kt: is(1e300),
                ..all
            },
        ),
        (
            "ISA",
            Flight {
                above_standard_c: is(-99.6),
                ..all
            },
        ),
        (
            "UTC",
            Flight {
                utc_s: is(86_400.0),
                ..all
            },
        ),
        (
            "UTC",
            Flight {
                utc_s: is(-0.1),
                ..all
            },
        ),
        (
            "TMR",
            Flight {
                timer_s: 360_000,
                ..all
            },
        ),
    ] {
        let seen = seen(&flight);
        let [left, line] = name(&seen, of);
        assert_eq!(beside(&seen, of), "", "{of}");
        let [[from, to]] = crossed(&seen)[..] else {
            panic!("{of}")
        };
        assert!(from[0] > left && to[0] - left < 200.0, "{of}");
        assert!(from[1] < line && line < to[1], "{of}");
        for other in NAMES.into_iter().filter(|other| *other != of) {
            assert_ne!(beside(&seen, other), "", "{of}, {other}");
        }
    }
}

/// The original has narrower letters.
#[test]
fn the_longest_values_stay_clear_of_their_names_and_within_their_fields() {
    let seen = seen(&Flight {
        true_airspeed_kt: is(888.0),
        ground_speed_kt: is(888.0),
        above_standard_c: is(-88.0),
        utc_s: is(80_888.0),
        timer_s: 359_999,
        ..figure()
    });
    let faces = Faces::load().unwrap();
    // The ends of every text on the strip, line by line from the left.
    let mut all: Vec<(f32, f32, f32, String)> = Vec::new();
    for one in &seen {
        let Shape::Text(text, [x, y], size, align) = &one.shape else {
            continue;
        };
        if *y > WHOLE.y && one.colour == WHITE {
            // A colon stands in the middle of its own width, everything else at its left end.
            let (start, wide) = if text == ":" {
                assert_eq!(*align, HAlign::Center);
                (x - COLON / 2.0, COLON)
            } else {
                assert_eq!(*align, HAlign::Left);
                (*x, faces.width(FaceId::Flight, *size, text).unwrap())
            };
            let line = if *y < 1_080.0 { UPPER } else { LOWER };
            all.push((line, start, start + wide, text.clone()));
        }
    }
    all.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
    for ((line, _, end, text), (next_line, start, _, next)) in all.iter().zip(all.iter().skip(1)) {
        let room = if NAMES.contains(&text.as_str()) || NAMES.contains(&next.as_str()) {
            5.0
        } else {
            -0.01
        };
        assert!(line != next_line || start - end > room, "{text} {next}");
    }
    let from = |of: &str| {
        let [left, line] = name(&seen, of);
        let on_line = |one: &&(f32, f32, f32, String)| (one.0 - line).abs() < 5.0 && one.1 > left;
        all.iter().find(on_line).unwrap().1
    };
    for (of, place) in [
        ("TAS", TAS),
        ("GS", GS),
        ("ISA", ISA),
        ("TMR", TMR),
        ("UTC", UTC),
    ] {
        assert!(from(of) >= place.from, "{of} {}", from(of));
    }
}
