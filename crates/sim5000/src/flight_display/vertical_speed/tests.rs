// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use sim5000_avionics::flight::Flight;

use super::*;
use crate::flight_display::Instrument;
use crate::seen::{At, Seen, Shape, areas, is, lines, seen, seen_on, texts};

fn at(rate: f64) -> Vec<Seen> {
    let flight = Flight {
        vertical_speed_fpm: is(rate),
        ..Flight::UNKNOWN
    };
    seen_on(Instrument::VerticalSpeed, &flight)
}

/// The height of the pointer and what stands in it.
fn pointer_at(rate: f64) -> (f32, Option<String>) {
    let seen = at(rate);
    let tips = areas(&seen, BLACK).into_iter().map(|corners| corners[0]);
    let mut tips = tips.filter(|tip| tip[0] == 1478.0);
    let y = tips.next().unwrap()[1];
    assert_eq!(tips.next(), None);
    let mut inside = texts(&seen, WHITE);
    inside.retain(|(_, at)| at[0] > LEFT);
    assert!(inside.iter().all(|(_, at)| at[1] == y));
    (y, inside.pop().map(|(text, _)| text))
}

/// [3: PFD-059]
#[test]
fn the_scale_stands_still_with_ticks_each_thousand_and_figures_each_second_one() {
    let ticks = |rate: f64| -> Vec<(f32, f32)> {
        let all = lines(&at(rate), WHITE, 3.0).into_iter();
        let mut all: Vec<_> = all
            .filter(|[a, _]| a[0] == 1480.0)
            .map(|[a, b]| (((MIDDLE - a[1]) / RATE).round(), b[0] - a[0]))
            .collect();
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        all
    };
    let figures = |rate: f64| -> Vec<(String, At)> {
        let mut all = texts(&at(rate), TAPE_FIGURE);
        all.sort_by(|a, b| b.1[1].total_cmp(&a.1[1]));
        all
    };
    let (long, short) = (22.0, 15.0);
    let side = [
        (1e3, short),
        (2e3, long),
        (3e3, short),
        (4e3, long),
        (5e3, short),
        (6e3, long),
    ];
    let mut wanted: Vec<_> = side
        .iter()
        .rev()
        .map(|(rate, tick)| (-rate, *tick))
        .collect();
    wanted.extend(side);
    assert_eq!(ticks(0.0), wanted);
    assert_eq!(ticks(-2_500.0), wanted);
    assert_eq!(figures(0.0), figures(3_000.0));
    let shown = figures(0.0);
    let words: Vec<_> = shown.iter().map(|(text, _)| text.as_str()).collect();
    assert_eq!(words, ["6", "4", "2", "2", "4", "6"]);
    for ((_, at), rate) in shown.iter().zip([-6e3, -4e3, -2e3, 2e3, 4e3, 6e3]) {
        assert!((MIDDLE - rate * RATE - at[1]).abs() < 0.01);
    }
}

/// [3: PFD-060]
#[test]
fn the_pointer_has_the_rate_inside_above_a_hundred() {
    for (rate, wanted) in [
        (0.0, None),
        (100.0, None),
        (-100.0, None),
        (-800.0, Some("-800")),
        (1_510.0, Some("1500")),
        (101.0, Some("100")),
    ] {
        let (y, inside) = pointer_at(rate);
        assert_eq!(inside.as_deref(), wanted, "{rate}");
        assert!((MIDDLE - rate as f32 * RATE - y).abs() < 0.01);
    }
}

#[test]
fn the_mark_at_zero_stays_and_the_pointer_has_no_edge() {
    for rate in [0.0, 950.0, -7_000.0] {
        let seen = at(rate);
        let tip = |[a, _]: &[At; 2]| *a == [1479.0, MIDDLE];
        assert_eq!(
            lines(&seen, WHITE, 3.5)
                .iter()
                .filter(|line| tip(line))
                .count(),
            2
        );
        let edge = lines(&seen, WHITE, 1.0)
            .into_iter()
            .filter(|[a, _]| a[0] > LEFT);
        assert_eq!(edge.count(), 0);
    }
}

/// [3: PFD-061]
#[test]
fn beyond_the_scale_the_pointer_stays_at_its_end_with_the_rate() {
    let end = |rate: f64| pointer_at(rate).0;
    assert_eq!(pointer_at(7_250.0), (end(6_000.0), Some("7250".to_owned())));
    assert_eq!(
        pointer_at(-9_000.0),
        (end(-6_000.0), Some("-9000".to_owned()))
    );
}

#[test]
fn without_a_rate_there_is_no_pointer() {
    let black = areas(&seen(&Flight::UNKNOWN), BLACK);
    assert!(!black.iter().any(|corners| corners[0][0] == 1478.0));
}

#[test]
fn the_pointer_lies_over_the_mark_at_zero_and_is_as_slanted() {
    let seen = at(0.0);
    let mark = |one: &Seen| matches!(one.shape, Shape::Line(_, width) if width == 3.5);
    let pointer = |one: &Seen| matches!(&one.shape, Shape::Area(at) if at[0] == [1478.0, MIDDLE]);
    let pointer = seen.iter().position(pointer).unwrap();
    assert!(seen.iter().rposition(mark).unwrap() < pointer);
    let steep = |[from, to]: [At; 2]| ((to[1] - from[1]) / (to[0] - from[0])).abs();
    let Shape::Area(corners) = &seen[pointer].shape else {
        panic!()
    };
    let slant = steep([corners[0], corners[1]]);
    for line in lines(&seen, WHITE, 3.5) {
        assert!((steep(line) - slant).abs() < 0.02);
    }
}
