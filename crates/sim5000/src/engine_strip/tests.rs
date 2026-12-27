// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use sim5000_avionics::dial::Limits;
use sim5000_avionics::multi_function::MultiFunction;
use sim5000_avionics::panes::Panes;

use super::*;
use crate::MultiFunctionDisplay;
use crate::colours::{AMBER, GREEN, RED};
use crate::seen::{Seen, Shape, areas, between, is, lines, near, of, texts};

const NONE: Reading<f64> = Reading::NO_DATA;
/// A scale of another aircraft, with limits.
const TURBINE: Dial = Dial {
    scale: &[[0.0, -120.0], [800.0, 120.0]],
    limits: Some(Limits {
        normal_from: 0.0,
        caution_from: 700.0,
        warning_from: 750.0,
    }),
};

/// What 02537-03a#fig-3-2 shows, but for the pressure of the left oil and the fuel on the right.
fn whole() -> EngineStrip {
    let engine = EngineValues {
        fan: is(90.0),
        turbine_c: is(600.0),
        core: is(85.0),
        oil_psi: is(80.0),
        oil_c: is(91.0),
        fuel_pph: is(500.0),
    };
    let left = EngineValues {
        oil_psi: is(90.0),
        ..engine
    };
    EngineStrip {
        engines: [left, engine],
        ram_air_c: is(22.0),
        still_air_c: is(-1.0),
        above_standard_c: is(0.0),
        tanks_lb: [is(1_360.0), is(1_340.0), NONE, NONE, NONE],
        fuel_c: [is(45.0), is(44.0)],
        ..EngineStrip::unknown(TURBINE)
    }
}

fn seen(strip: &EngineStrip) -> Vec<Seen> {
    let unit = MultiFunction {
        strip: *strip,
        panes: Panes::START,
    };
    let frame = MultiFunctionDisplay::new().unwrap().frame(&unit).unwrap();
    // The map is at the right of it.
    between(of(&frame), [0.0, 422.0])
}

/// With the left engine changed.
fn left(change: impl Fn(&mut EngineValues)) -> Vec<Seen> {
    let mut strip = whole();
    let [left, _] = &mut strip.engines;
    change(left);
    seen(&strip)
}

/// The words of this colour from the top to the bottom, those of one line from the left.
fn words(seen: &[Seen], colour: sim_glass::Rgba8) -> Vec<String> {
    let mut all = texts(seen, colour);
    all.sort_by_key(|(_, [x, y])| ((y / 12.0).round() as i32, *x as i32));
    all.into_iter().map(|(text, _)| text).collect()
}

/// [3: EIS-002, EIS-009, EIS-011, EIS-015, EIS-021, EIS-022, EIS-026]
#[test]
fn every_value_of_the_figure_stands_at_its_engine_in_green() {
    let seen = seen(&whole());
    let wanted = [
        "90.0", "90.0", "600", "600", "85.0", "85.0", "90", "80", "91", "91", "500", "500", "2700",
        "1360", "1340",
    ];
    assert_eq!(words(&seen, GREEN), wanted);
    // Every pair has the left engine at the left of its name and the right one at the right.
    let green = texts(&seen, GREEN);
    let white = texts(&seen, WHITE);
    for (name, value) in [("OIL PSI", "80"), ("OIL PSI", "90"), ("N2%", "85.0")] {
        let [x, y] = white.iter().find(|(text, _)| text == name).unwrap().1;
        let on_line = |(text, at): &&(String, [f32; 2])| text == value && (at[1] - y).abs() < 4.0;
        let places: Vec<_> = green.iter().filter(on_line).map(|(_, at)| at[0]).collect();
        match value {
            "90" => assert!(places[0] < x),
            "80" => assert!(places[0] > x),
            _ => assert!(places[0] < x && places[1] > x),
        }
    }
}

/// [3: EIS-002, EIS-023, EIS-027]
#[test]
fn the_names_and_the_temperatures_of_air_and_fuel_are_white() {
    let wanted = [
        "N1%", "ITT°C", "N2%", "OIL PSI", "OIL°C", "FUEL PPH", "FUEL QTY", "RAT°C", "22", "TOT",
        "LBS", "SAT°C", "-1", "ISA°C", "+0", "45", "FUEL°C", "44",
    ];
    let mut shown = words(&seen(&whole()), WHITE);
    let mut wanted = wanted.map(str::to_owned).to_vec();
    shown.sort();
    wanted.sort();
    assert_eq!(shown, wanted);
}

/// [3: EIS-023]
#[test]
fn the_difference_from_the_standard_atmosphere_always_has_its_sign() {
    for (value, wanted) in [(7.4, "+7"), (0.3, "+0"), (-0.3, "+0"), (-12.0, "-12")] {
        let strip = EngineStrip {
            above_standard_c: is(value),
            still_air_c: is(-0.3),
            ..whole()
        };
        let white = words(&seen(&strip), WHITE);
        assert!(
            white.iter().any(|word| word == wanted),
            "{value}: {white:?}"
        );
        assert!(white.iter().any(|word| word == "0"), "no sign at nothing");
    }
}

/// The tips of all pointers of this colour, the upper ones first and each pair from the left.
fn tips(seen: &[Seen], colour: sim_glass::Rgba8) -> Vec<[f32; 2]> {
    let pointers = areas(seen, colour).into_iter();
    pointers
        .filter(|area| area.len() == 3)
        .map(|area| area[1])
        .collect()
}

/// [3: EIS-003, EIS-009]
#[test]
fn the_pointers_are_white_and_stand_as_in_the_figure() {
    // On the page the tips are 194 and 121 of 3.8 dots to a unit beside and above the middle.
    let tips = tips(&seen(&whole()), WHITE);
    assert_eq!(tips.len(), 4);
    let fans = tips.iter().filter(|tip| tip[1] < 200.0);
    for (tip, middle) in fans.zip(NORMAL.dials) {
        assert!((tip[0] - middle - 51.0).abs() < 1.5, "{tip:?}");
        assert!((130.4 - tip[1] - 31.8).abs() < 1.5, "{tip:?}");
    }
}

/// [3: EIS-010]
#[test]
fn caution_and_warning_begin_with_a_mark_on_the_scale() {
    let seen = seen(&whole());
    for colour in [AMBER, RED] {
        // One for each dial.
        assert_eq!(lines(&seen, colour, 3.7).len(), 4);
    }
    let arcs = |colour| {
        let is_arc = |one: &&Seen| matches!(one.shape, Shape::Arc(..)) && one.colour == colour;
        seen.iter().filter(is_arc).count()
    };
    assert_eq!([GREEN, AMBER, RED].map(arcs), [4; 3]);
}

/// [3: EIS-028]
#[test]
fn a_scale_without_limits_has_no_colour() {
    let strip = EngineStrip {
        turbine: Dial {
            limits: None,
            ..TURBINE
        },
        ..whole()
    };
    let seen = seen(&strip);
    assert_eq!(lines(&seen, AMBER, 3.7).len(), 2, "those of the fans");
    let colours = |one: &Seen| match one.shape {
        Shape::Arc([_, y], ..) if y > 200.0 => Some(one.colour),
        _ => None,
    };
    assert!(
        seen.iter()
            .filter_map(colours)
            .all(|colour| colour == WHITE)
    );
}

/// [3: EIS-004]
#[test]
fn a_value_in_caution_or_warning_colours_its_pointer_and_its_figures() {
    for (value, colour) in [(101.0, AMBER), (105.0, RED)] {
        let seen = left(|engine| engine.fan = is(value));
        assert_eq!(tips(&seen, colour).len(), 1);
        assert_eq!(words(&seen, colour), [format!("{value:.1}")]);
    }
    let seen = left(|engine| engine.turbine_c = is(720.0));
    assert_eq!(words(&seen, AMBER), ["720"]);
}

/// [3: EIS-006]
#[test]
fn a_value_beyond_the_display_has_white_dashes_and_no_pointer() {
    let seen = left(|engine| engine.fan = is(110.5));
    assert!(words(&seen, WHITE).contains(&"---".to_owned()));
    assert_eq!(tips(&seen, WHITE).len(), 3);
    assert_eq!(tips(&seen, RED).len(), 0);
    let seen = left(|engine| engine.fuel_pph = is(12_000.0));
    assert!(words(&seen, WHITE).contains(&"---".to_owned()));
}

/// The upper left corners of all amber crosses, from the top.
fn crosses(seen: &[Seen]) -> Vec<[f32; 2]> {
    let all = lines(seen, AMBER, 2.0);
    // Two lines are a cross, and the first of them begins at that corner.
    all.chunks(2).map(|pair| pair[0][0]).collect()
}

/// [3: EIS-007]
#[test]
fn a_missing_value_is_crossed_out_and_keeps_no_figure() {
    assert_eq!(crosses(&seen(&whole())), Vec::<[f32; 2]>::new());
    for gone in [Reading::NO_DATA, Reading::FAILED] {
        for (seen, count, figures) in [
            // The dial and the box below it.
            (left(|engine| engine.fan = gone), 2, "90.0"),
            (left(|engine| engine.turbine_c = gone), 2, "600"),
            (left(|engine| engine.oil_psi = gone), 1, "90"),
            (left(|engine| engine.oil_c = gone), 1, "91"),
            (left(|engine| engine.fuel_pph = gone), 1, "500"),
        ] {
            assert_eq!(crosses(&seen).len(), count, "{figures}");
            assert!(crosses(&seen).iter().all(|corner| corner[0] < NORMAL.names));
            // Of those on both sides the right one stays.
            let left = |(text, at): &&(String, [f32; 2])| text == figures && at[0] < 160.0;
            assert_eq!(texts(&seen, GREEN).iter().filter(left).count(), 0);
        }
        let pointers = left(|engine| engine.fan = gone);
        assert_eq!(tips(&pointers, WHITE).len(), 3);
    }
}

/// [3: EIS-007, EIS-026]
#[test]
fn without_one_tank_the_sum_is_crossed_out_too() {
    let mut strip = whole();
    strip.tanks_lb[1] = NONE;
    let seen = seen(&strip);
    let wanted = [[245.7, 572.0], [332.2, 654.1]];
    let crosses = crosses(&seen);
    assert_eq!(crosses.len(), 2);
    for (cross, wanted) in crosses.into_iter().zip(wanted) {
        assert!(near(cross, wanted), "{cross:?}");
    }
    assert!(words(&seen, GREEN).contains(&"1360".to_owned()));
}

/// [3: EIS-008]
#[test]
fn a_missing_speed_of_the_core_has_four_amber_dashes() {
    let seen = left(|engine| engine.core = NONE);
    assert_eq!(words(&seen, AMBER), ["----"]);
    assert_eq!(crosses(&seen).len(), 0);
}

/// [3: EIS-025]
#[test]
fn missing_temperatures_of_the_air_have_amber_dashes() {
    let strip = EngineStrip {
        ram_air_c: Reading::FAILED,
        still_air_c: NONE,
        above_standard_c: NONE,
        ..whole()
    };
    assert_eq!(words(&seen(&strip), AMBER), ["---"; 3]);
}

#[test]
fn nothing_known_is_nothing_green() {
    let seen = seen(&EngineStrip::unknown(TURBINE));
    assert_eq!(words(&seen, GREEN), Vec::<String>::new());
    // Two crosses for each dial, one for each line of the oil and the fuel, three boxes, two temperatures.
    assert_eq!(crosses(&seen).len(), 8 + 6 + 3 + 2);
}

#[test]
fn the_longest_figures_stay_in_their_room() {
    let strip = EngineStrip {
        tanks_lb: [is(20_000.0), is(20_000.0), NONE, NONE, NONE],
        ..whole()
    };
    let seen = seen(&strip);
    let faces = sim_glass::Faces::load().unwrap();
    let mut widest = 0.0_f32;
    for one in &seen {
        if let Shape::Text(text, _, size, _) = &one.shape
            && ["40000", "20000"].contains(&text.as_str())
        {
            widest = widest.max(faces.width(FaceId::Flight, *size, text).unwrap());
        }
    }
    assert!(widest > 0.0 && widest < 86.0, "{widest}");
}

#[test]
fn a_fuel_flow_of_four_figures_is_as_large_as_one_of_three() {
    let size = |flow: f64, wanted: &str| {
        let seen = left(|engine| engine.fuel_pph = is(flow));
        seen.iter().find_map(|one| match &one.shape {
            Shape::Text(text, _, size, _) if text == wanted => Some(*size),
            _ => None,
        })
    };
    assert!(size(1_410.0, "1410").is_some());
    assert_eq!(size(1_410.0, "1410"), size(500.0, "500"));
}

mod condensed;
