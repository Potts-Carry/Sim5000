// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use sim5000_avionics::flight::Flight;

use super::*;
use crate::FlightDisplay;
use crate::seen::{At, Seen, between, is, lines, of, seen, texts};

/// Where the airspeed has its place, across.
const COLUMN: [f32; 2] = [470.0, 604.0];

fn at(airspeed: f64) -> Vec<Seen> {
    let flight = Flight {
        airspeed_kt: is(airspeed),
        ..Flight::UNKNOWN
    };
    between(seen(&flight), COLUMN)
}

/// The figures of the tape and their heights, those of the ticks beside them, from the top.
fn tape(airspeed: f64) -> (Vec<(String, f32)>, Vec<f32>) {
    let seen = at(airspeed);
    let mut figures: Vec<_> = texts(&seen, TAPE_FIGURE);
    figures.sort_by(|a, b| a.1[1].total_cmp(&b.1[1]));
    let ticks = lines(&seen, WHITE, 3.0).into_iter();
    let mut ticks: Vec<f32> = ticks
        .filter(|[a, _]| a[0] == 573.0)
        .map(|[a, _]| a[1])
        .collect();
    ticks.sort_by(f32::total_cmp);
    let figures = figures.into_iter().map(|(text, at)| (text, at[1]));
    (figures.collect(), ticks)
}

/// The figures of the pointer that stand less than `off` from its middle, from the left.
fn pointer_shows(airspeed: f64, off: f32) -> String {
    let shown = texts(&at(airspeed), WHITE);
    let mut shown: Vec<(String, At)> = shown
        .into_iter()
        .filter(|(_, at)| (at[1] - MIDDLE).abs() < off)
        .collect();
    shown.sort_by(|a, b| a.1[0].total_cmp(&b.1[0]));
    shown.into_iter().map(|(text, _)| text).collect()
}

/// [3: PFD-012]
#[test]
fn each_ten_knots_have_a_figure_and_a_tick_on_a_tape_that_moves() {
    for airspeed in [180.0, 183.5, 250.0] {
        let (figures, ticks) = tape(airspeed);
        assert!(
            ticks
                .iter()
                .all(|tick| figures.iter().any(|(_, y)| y == tick))
        );
        for (figure, y) in &figures {
            // At the very ends half a figure is seen and no tick: 02537-03a#fig-2-1.
            let on_tape = (TAPE.y..TAPE.bottom()).contains(y);
            assert_eq!(ticks.contains(y), on_tape, "{figure}");
            let value: f32 = figure.parse().unwrap();
            assert_eq!(value % 10.0, 0.0);
            assert!((y - MIDDLE - (airspeed as f32 - value) * KNOT).abs() < 0.01);
        }
    }
    // The figures roll in the pointer: the last all the time, the one before it at the end only.
    assert_eq!(pointer_shows(180.0, 1.0), "180");
    assert_eq!(pointer_shows(187.0, 1.0), "187");
    assert_eq!(pointer_shows(187.5, 1.0), "18");
    assert_eq!(pointer_shows(189.5, 1.0), "1");
    assert_eq!(pointer_shows(199.5, 27.0).len(), 6);
    assert_eq!(pointer_shows(95.0, 1.0), "95");
}

/// [3: PFD-013]
#[test]
fn eighty_knots_are_in_view_and_the_scale_starts_at_forty() {
    let ends = |airspeed| {
        let (figures, _) = tape(airspeed);
        [figures.last(), figures.first()].map(|end| end.unwrap().0.clone())
    };
    assert_eq!(ends(180.0), ["140", "220"]);
    assert_eq!(ends(184.0), ["150", "220"]);
    assert_eq!(ends(60.0), ["40", "100"]);
    // As much as that has its place on the tape, but for the thickness of a tick.
    assert!((TAPE.h - 80.0 * KNOT).abs() < 6.0);
}

#[test]
fn below_the_scale_the_tape_stands_and_the_pointer_has_dashes() {
    assert_eq!(tape(12.0), tape(40.0));
    assert_eq!(pointer_shows(39.9, 1.0), "---");
    assert_eq!(pointer_shows(40.0, 1.0), "40");
}

/// [3: PFD-015]
#[test]
fn the_mach_number_comes_at_450_and_goes_below_400() {
    let mut display = FlightDisplay::new().unwrap();
    for (mach, wanted) in [
        (0.449, None),
        (0.45, Some("M .450")),
        (0.6684, Some("M .668")),
        (0.401, Some("M .401")),
        (0.4, Some("M .400")),
        (0.399, None),
        (0.449, None),
        (0.841, Some("M .841")),
    ] {
        let flight = Flight {
            mach: is(mach),
            ..Flight::UNKNOWN
        };
        let shown = texts(&of(&display.frame(&flight).unwrap()), WHITE);
        let shown = shown.iter().find(|(text, _)| text.starts_with('M'));
        assert_eq!(shown.map(|(text, _)| text.as_str()), wanted, "{mach}");
        // Below the tape.
        assert!(shown.is_none_or(|(_, at)| at[1] > TAPE.bottom()));
    }
    let gone = display.frame(&Flight::UNKNOWN).unwrap();
    assert!(texts(&of(&gone), WHITE).is_empty());
}

#[test]
fn without_an_airspeed_there_is_no_figure() {
    let seen = between(seen(&Flight::UNKNOWN), COLUMN);
    assert!(texts(&seen, WHITE).is_empty() && texts(&seen, TAPE_FIGURE).is_empty());
}

#[test]
fn a_reading_that_is_missing_for_a_while_does_not_take_the_mach_number_away_for_longer() {
    let mut mach = Mach::default();
    assert_eq!(mach.shown(Some(0.5)), Some(0.5));
    assert_eq!(mach.shown(None), None);
    assert_eq!(mach.shown(Some(0.42)), Some(0.42));
    // Nor does it bring one.
    assert_eq!(mach.shown(Some(0.39)), None);
    assert_eq!(mach.shown(None), None);
    assert_eq!(mach.shown(Some(0.42)), None);
}

#[test]
fn at_rest_nothing_is_seen_of_the_figures_before_and_after() {
    for airspeed in [180.0, 187.0, 45.0] {
        let shown = texts(&at(airspeed), WHITE);
        let higher = shown.iter().filter(|(_, at)| at[0] < DRUM.x);
        assert!(higher.clone().all(|(_, at)| at[1] == MIDDLE), "{airspeed}");
        assert!(higher.count() <= 2);
    }
}
