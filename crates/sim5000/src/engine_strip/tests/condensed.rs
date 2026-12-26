// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The form of the strip for a display in reversion.

use sim5000_avionics::unit::FlightUnit;

use super::*;
use crate::FlightDisplay;

/// The part of a display in reversion that is not for the flight instruments.
fn beside(strip: &EngineStrip) -> Vec<Seen> {
    let mut display = FlightDisplay::new().unwrap();
    let picture = display.in_reversion(&FlightUnit::START, strip).unwrap();
    assert_eq!(picture.failed_engines, None);
    let mut frame = picture.frame;
    let [instruments, _] = &mut frame.sheets;
    instruments.scenes = vec![instruments.scenes.pop().unwrap()];
    of(&frame)
}

/// [3: EIS-029]
#[test]
fn the_engines_are_at_the_left_and_air_and_fuel_beside_them() {
    let seen = beside(&whole());
    let white = texts(&seen, WHITE);
    let place = |name: &str| white.iter().find(|(text, _)| text == name).unwrap().1;
    let engines = ["N1%", "ITT°C", "N2%", "OIL PSI", "OIL°C", "FUEL PPH"].map(place);
    assert!(engines.is_sorted_by(|above, below| above[1] < below[1]));
    let air = ["RAT°C", "SAT°C", "ISA°C"].map(place);
    let fuel = ["FUEL QTY", "TOT", "FUEL°C"].map(place);
    for (x, all) in [
        (0.0..360.0, &engines[..]),
        (360.0..514.0, &air),
        (514.0..748.8, &fuel),
    ] {
        assert!(all.iter().all(|at| x.contains(&at[0])), "{all:?}");
    }
    // What is under the air and the fuel is left for the crew alerts, and nothing goes beyond the strip.
    for at in air.iter().chain(&fuel) {
        assert!(at[1] < 181.0);
    }
    for (text, at) in white.iter().chain(&texts(&seen, GREEN)) {
        assert!(at[0] < 748.8 && at[1] < 424.5, "{text}");
        assert!(at[0] < 360.0 || at[1] < 181.0, "{text}");
    }
}

/// [3: EIS-030]
#[test]
fn it_shows_what_the_other_form_shows_in_the_same_colours() {
    let mut warned = whole();
    let [left, right] = &mut warned.engines;
    left.turbine_c = is(720.0);
    right.turbine_c = is(760.0);
    for strip in [whole(), warned, EngineStrip::unknown(TURBINE)] {
        for colour in [WHITE, GREEN, AMBER, RED] {
            let sorted = |seen: &[Seen]| {
                let mut words = words(seen, colour);
                words.sort();
                words
            };
            assert_eq!(sorted(&beside(&strip)), sorted(&seen(&strip)));
        }
    }
}

/// [3: EIS-030]
#[test]
fn its_dials_are_smaller_and_its_letters_are_not() {
    let sizes = |seen: &[Seen], of: &str| {
        let height = |one: &Seen| match &one.shape {
            Shape::Text(text, _, height, _) if text == of => Some(*height),
            _ => None,
        };
        seen.iter().find_map(height).unwrap()
    };
    let (large, small) = (seen(&whole()), beside(&whole()));
    for same in ["N1%", "OIL PSI", "80", "500", "45"] {
        assert_eq!(sizes(&large, same), sizes(&small, same), "{same}");
    }
    assert!(sizes(&large, "90.0") > sizes(&small, "90.0"));
    let radius = |seen: &[Seen]| {
        let radii = seen.iter().filter_map(|one| match &one.shape {
            Shape::Arc(_, radius, _) => Some(*radius),
            _ => None,
        });
        radii.fold(0.0, f32::max)
    };
    // On the page 239.5 of 3.77 dots to a unit.
    assert!((radius(&small) - 63.5).abs() < 0.3);
    assert!((radius(&large) - 70.7).abs() < 0.3);
}

/// [3: EIS-029]
#[test]
fn a_dial_stands_close_below_the_figures_of_the_one_above_it() {
    let seen = beside(&whole());
    let mut dials: Vec<_> = seen
        .iter()
        .filter_map(|one| match &one.shape {
            Shape::Arc(middle, radius, _) if *radius > 60.0 => Some((middle[1], *radius)),
            _ => None,
        })
        .collect();
    dials.sort_by(|above, below| above.0.total_cmp(&below.0));
    let (above, below) = (dials.first().unwrap(), dials.last().unwrap());
    let box_foot = above.0 + CONDENSED.dial.below + CONDENSED.dial.high;
    let gap = below.0 - below.1 - box_foot;
    assert!((3.0..7.0).contains(&gap), "{gap}");
    // And the first line of figures below the boxes of the lower dials.
    let foot = below.0 + CONDENSED.dial.below + CONDENSED.dial.high;
    let lines = texts(&seen, WHITE);
    let first = lines.iter().find(|(text, _)| text == "N2%").unwrap().1[1];
    assert!((20.0..40.0).contains(&(first - foot)), "{first} {foot}");
}

/// Ours are broader than those of the original, and there is no more room at the left of the first engine.
#[test]
fn four_figures_of_the_fuel_flow_are_only_a_little_lower() {
    let mut strip = whole();
    for engine in &mut strip.engines {
        engine.fuel_pph = is(9_999.0);
    }
    let seen = beside(&strip);
    let heights: Vec<_> = seen
        .iter()
        .filter_map(|one| match &one.shape {
            Shape::Text(text, _, height, _) if text == "9999" => Some(*height),
            _ => None,
        })
        .collect();
    assert_eq!(heights.len(), 2);
    assert!(
        heights.iter().all(|height| *height > 0.93 * VALUES),
        "{heights:?}"
    );
}
