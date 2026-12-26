// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use sim5000_avionics::flight::Flight;
use sim5000_avionics::minimums::{Minimums, Source};
use sim5000_avionics::reading::Reading;
use sim5000_avionics::unit::FlightUnit;

use super::*;
use crate::FlightDisplay;
use crate::flight_display::{Instrument, MIDDLE};
use crate::seen::{Seen, Shape, is, on, seen_on, texts};

/// Units for a foot on the tape.
const FOOT: f32 = 0.466;

/// The box and the tape after the display was at each of these altitudes in turn, with this minimum set.
fn after(feet: u16, altitudes: &[Reading<f64>]) -> [Vec<Seen>; 2] {
    let mut minimums = Minimums::default();
    minimums.choose(Source::Baro);
    assert!(minimums.set(feet));
    let mut unit = FlightUnit::START;
    for altitude in altitudes {
        unit.step(&Flight {
            altitude_ft: *altitude,
            minimum: minimums.in_use(),
            ..Flight::UNKNOWN
        });
    }
    let frame = FlightDisplay::new().unwrap().picture(&unit).unwrap().frame;
    [Instrument::Minimum, Instrument::Altitude].map(|instrument| on(instrument, &frame))
}

/// The tips of the bugs of this colour: each is a line with its tip in the middle.
fn bugs(tape: &[Seen], colour: Rgba8) -> Vec<[f32; 2]> {
    let tip = |one: &Seen| match &one.shape {
        Shape::Line(points, _) if one.colour == colour && points.len() == 5 => Some(points[2]),
        _ => None,
    };
    tape.iter().filter_map(tip).collect()
}

/// Of PFD-108 the one that is corrected for temperature is not here.
#[test]
fn the_box_has_the_minimum_after_its_name_at_the_lower_left_of_the_altimeter() {
    for (feet, figures) in [(257, "257"), (0, "0"), (16_000, "16000")] {
        let [seen, _] = after(feet, &[is(20_000.0)]);
        let words = texts(&seen, WHITE).into_iter().map(|(text, _)| text);
        assert_eq!(words.collect::<String>(), "BAROMIN");
        let shown = texts(&seen, CYAN);
        let joined: String = shown.iter().map(|(text, _)| text.as_str()).collect();
        assert_eq!(joined, format!("{figures}FT"));
        // Five figures stay clear of the name, which ends at 1199 in the figure.
        let is_free = |x: f32| x > 1_200.0 && x < WHOLE.right();
        assert!(shown.iter().all(|(_, at)| is_free(at[0])), "{shown:?}");
    }
    // The box of the altimeter setting begins at 1318.5 and ends at 707.
    assert!(WHOLE.right() < 1318.5 && (WHOLE.bottom() - 707.0).abs() < 10.0);
    assert_eq!(seen_on(Instrument::Minimum, &Flight::UNKNOWN), []);
}

/// [3: PFD-109]
#[test]
fn the_bug_stands_on_the_tape_at_its_altitude_while_that_is_in_view() {
    for (altitude, feet) in [(1_500.0_f32, 1_250_u16), (1_270.0, 1_270), (900.0, 1_300)] {
        let [_, tape] = after(feet, &[is(f64::from(altitude))]);
        let y = MIDDLE + (altitude - f32::from(feet)) * FOOT;
        assert_eq!(bugs(&tape, CYAN), [[TIP, y]]);
    }
    for altitude in [is(2_320.0), Reading::NO_DATA] {
        let [seen, tape] = after(257, &[altitude]);
        assert_eq!(bugs(&tape, CYAN).len(), 0);
        assert!(texts(&seen, CYAN).iter().any(|(text, _)| text == "FT"));
    }
}

/// The voice of PFD-112 is not here yet, nor is the magenta of PFD-110.
///
/// [3: PFD-111]
#[test]
fn figures_and_bug_turn_white_near_the_minimum_and_amber_at_it() {
    for (last, colour) in [(1_101.0, CYAN), (1_100.0, WHITE), (1_000.0, AMBER)] {
        let [seen, tape] = after(1_000, &[is(1_200.0), is(last)]);
        for one in [CYAN, WHITE, AMBER] {
            let is_it = one == colour;
            let figures = texts(&seen, one);
            assert_eq!(figures.iter().any(|(text, _)| text == "FT"), is_it);
            assert_eq!(bugs(&tape, one).len(), usize::from(is_it));
        }
    }
}
