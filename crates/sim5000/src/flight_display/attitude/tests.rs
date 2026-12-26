// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use sim5000_avionics::crew::Side;
use sim5000_avionics::units::{Kind, Notice};

use super::*;
use crate::flight_display::Instrument;
use crate::seen::{At, Seen, Shape, areas, between, is, lines, near, seen, seen_on, texts};

fn attitude(pitch: f64, bank: f64, force: f64) -> Vec<Seen> {
    let flight = Flight {
        pitch_deg: is(pitch),
        bank_deg: is(bank),
        side_force_g: is(force),
        ..Flight::UNKNOWN
    };
    seen_on(Instrument::Attitude, &flight)
}

/// The horizon: the only line that crosses the whole screen.
fn horizon_of(seen: &[Seen]) -> [At; 2] {
    let all = lines(seen, WHITE, LINE);
    let mut long = all
        .into_iter()
        .filter(|[a, b]| (b[0] - a[0]).hypot(b[1] - a[1]) > 2_000.0);
    let horizon = long.next().unwrap();
    assert_eq!(long.next(), None);
    horizon
}

/// Height of the line through both places above `x`.
fn height([a, b]: [At; 2], x: f32) -> f32 {
    a[1] + (b[1] - a[1]) * (x - a[0]) / (b[0] - a[0])
}

fn holds(area: &[At], [x, y]: At) -> bool {
    let sides = area.iter().zip(area.iter().cycle().skip(1));
    let turns = sides.map(|(a, b)| (b[0] - a[0]) * (y - a[1]) - (b[1] - a[1]) * (x - a[0]));
    let turns: Vec<f32> = turns.collect();
    turns.iter().all(|turn| *turn > 0.0) || turns.iter().all(|turn| *turn < 0.0)
}

/// [3: PFD-005]
#[test]
fn a_white_line_parts_the_blue_sky_from_the_brown_ground() {
    let blue = |colour: Rgba8| colour.b > colour.r && colour.b > colour.g;
    let brown = |colour: Rgba8| colour.r > colour.g && colour.g > colour.b;
    for (pitch, bank) in [
        (0.0, 0.0),
        (8.0, 0.0),
        (-8.0, 0.0),
        (5.0, 30.0),
        (0.0, -45.0),
    ] {
        let seen = attitude(pitch, bank, 0.0);
        let line = horizon_of(&seen);
        for x in [5.0, 700.0, 1_400.0, 1_915.0] {
            for (off, wanted) in [(-9.0, &blue as &dyn Fn(Rgba8) -> bool), (9.0, &brown)] {
                let place = [x, height(line, x) + off / (bank as f32).to_radians().cos()];
                if !SCREEN.contains(pt(place[0], place[1])) {
                    continue;
                }
                let over = seen.iter().take_while(|one| one.colour != WHITE);
                let last = over.filter(
                    |one| matches!(&one.shape, Shape::Area(corners) if holds(corners, place)),
                );
                let colour = last.last().unwrap().colour;
                assert!(wanted(colour), "{pitch} {bank} {place:?} {colour:?}");
            }
        }
    }
}

#[test]
fn the_nose_up_moves_the_horizon_down_and_a_bank_turns_it_the_other_way() {
    let level = horizon_of(&attitude(0.0, 0.0, 0.0));
    assert!((height(level, 960.0) - 410.5).abs() < 0.1);
    let up = horizon_of(&attitude(5.0, 0.0, 0.0));
    assert!((height(up, 960.0) - 526.5).abs() < 0.1);
    // With the right wing down the ground comes up at the right.
    let right = horizon_of(&attitude(0.0, 30.0, 0.0));
    let slope = height(right, 1_060.0) - height(right, 960.0);
    assert!((slope + 100.0 * 30.0_f32.to_radians().tan()).abs() < 0.1);
}

/// [3: PFD-006]
#[test]
fn each_five_degrees_of_pitch_have_a_long_mark_with_its_figure_at_both_ends() {
    for (pitch, figures) in [(2.0, vec!["5", "5", "10"]), (-8.0, vec!["5", "10", "15"])] {
        let seen = attitude(pitch, 0.0, 0.0);
        let marks = lines(&seen, WHITE, 2.7);
        let long: Vec<_> = marks.iter().filter(|[a, b]| b[0] - a[0] > 60.0).collect();
        assert_eq!(long.len(), figures.len());
        let shown = texts(&seen, WHITE);
        assert_eq!(shown.len(), 2 * figures.len());
        for [a, b] in long {
            let value = pitch as f32 + (410.5 - a[1]) / 23.2;
            assert!(
                (value / 5.0 - (value / 5.0).round()).abs() < 0.01,
                "{value}"
            );
            // No sign below the horizon.
            let figure = format!("{}", value.abs().round());
            assert!(figures.contains(&figure.as_str()), "{figure}");
            // The place of a figure is its left end, so the left one begins its own width farther out.
            let mut ends = shown
                .iter()
                .filter(|(text, at)| *text == figure && (at[1] - a[1]).abs() < 0.1);
            let [left, right] = [ends.next(), ends.next()].map(|end| end.unwrap().1[0]);
            assert!(
                (a[0] - 50.0..a[0] - 20.0).contains(&left),
                "{figure}: {left}"
            );
            assert!((right - b[0] - 10.0).abs() < 0.1, "{figure}: {right}");
        }
    }
}

/// The figures of the pitch scale and their places.
fn figures(pitch: f64, bank: f64) -> Vec<(String, At)> {
    texts(&attitude(pitch, bank, 0.0), WHITE)
}

#[test]
fn a_level_edge_cuts_the_pitch_scale_above() {
    // Level only the feet of the figures at ten degrees are left, and not their line.
    let count = |figure: &str, bank: f64| {
        let all = figures(0.0, bank);
        all.iter().filter(|(text, _)| text == figure).count()
    };
    assert_eq!([count("5", 0.0), count("10", 0.0)], [4, 2]);
    let marks = lines(&attitude(0.0, 0.0, 0.0), WHITE, 2.7);
    assert!(marks.iter().all(|[a, b]| b[0] - a[0] < 100.0));
    // In a bank the lower end of the line comes into view with its figure.
    assert_eq!(count("10", -15.0), 1);
    let right = figures(0.0, -15.0);
    assert!(
        right
            .iter()
            .any(|(text, at)| text == "10" && at[0] > 1_000.0)
    );
    let marks = lines(&attitude(0.0, -15.0, 0.0), WHITE, 2.7).into_iter();
    assert_eq!(marks.filter(|[a, b]| b[0] - a[0] > 100.0).count(), 1);
}

#[test]
fn the_pitch_scale_ends_straight_up_and_straight_down() {
    for pitch in [84.0, 90.0, -84.0, -90.0] {
        for bank in [0.0, 60.0, 180.0] {
            let all = figures(pitch, bank);
            assert!(all.iter().any(|(text, _)| text == "90"), "{pitch}");
            assert!(
                all.iter()
                    .all(|(text, _)| text.parse::<f32>().unwrap() <= 90.0)
            );
        }
    }
}

/// [3: PFD-007]
#[test]
fn short_marks_stand_between_them_up_to_twenty_degrees() {
    let short = |pitch: f64| -> Vec<f32> {
        let marks = lines(&attitude(pitch, 0.0, 0.0), WHITE, 2.7);
        let short = marks.into_iter().filter(|[a, b]| b[0] - a[0] < 60.0);
        short
            .map(|[a, _]| pitch as f32 + (410.5 - a[1]) / 23.2)
            .collect()
    };
    for (pitch, wanted) in [
        (0.0, vec![-2.5, 2.5, 7.5]),
        (17.5, vec![12.5, 17.5]),
        (-16.0, vec![-22.5, -17.5, -12.5, -7.5]),
        (27.0, vec![]),
    ] {
        let wanted: Vec<f32> = wanted
            .into_iter()
            .filter(|value: &f32| value.abs() < 20.0)
            .collect();
        let shown = short(pitch);
        assert_eq!(shown.len(), wanted.len(), "{pitch}: {shown:?}");
        for (shown, wanted) in shown.iter().zip(wanted) {
            assert!((shown - wanted).abs() < 0.01, "{pitch}: {shown}");
        }
    }
}

/// The angles of the ticks of the roll scale that are this long, in degrees from the top.
fn roll_ticks(seen: &[Seen], long: f32) -> Vec<f32> {
    let from_nose = |at: At| [at[0] - 960.0, at[1] - 410.5];
    let mut out = Vec::new();
    for [a, b] in lines(seen, WHITE, LINE) {
        let (a, b) = (from_nose(a), from_nose(b));
        let [inner, outer] = [a, b].map(|[x, y]| x.hypot(y));
        if (inner - 281.3).abs() < 0.1 && (outer - inner - long).abs() < 0.1 {
            out.push(a[0].atan2(-a[1]).to_degrees().round());
        }
    }
    out.sort_by(f32::total_cmp);
    out
}

/// The white triangle whose tip is `out` units from the nose, as its tip and the middle of its foot.
fn triangle_at(seen: &[Seen], out: f32) -> [At; 2] {
    let all = areas(seen, WHITE);
    let mut found = all.iter().filter(|corners| {
        let [x, y] = corners[0];
        corners.len() == 3 && ((x - 960.0).hypot(y - 410.5) - out).abs() < 0.1
    });
    let corners = found.next().unwrap();
    assert_eq!(found.next(), None);
    let [_, b, c] = corners[..] else { panic!() };
    [corners[0], [(b[0] + c[0]) / 2.0, (b[1] + c[1]) / 2.0]]
}

const ZERO: f32 = 284.3;
const POINTER: f32 = 277.3;

/// [3: PFD-008]
#[test]
fn the_roll_scale_has_a_triangle_at_zero_and_ticks_to_both_sides() {
    let seen = attitude(0.0, 0.0, 0.0);
    assert_eq!(roll_ticks(&seen, 42.0), [-60.0, -30.0, 30.0, 60.0]);
    let short = [-45.0, -20.0, -10.0, 10.0, 20.0, 45.0];
    assert_eq!(roll_ticks(&seen, 22.0), short);
    let [tip, foot] = triangle_at(&seen, ZERO);
    assert!(near([tip[0], 0.0], [foot[0], 0.0]) && tip[1] > foot[1]);
}

/// [3: PFD-160]
#[test]
fn a_tick_of_the_roll_scale_is_dim_where_the_words_of_the_units_stand_over_it() {
    let dim_and_clear = |count: usize| {
        let mut notices = [Some(Notice::Both(Kind::Air, Side::Right)); 3];
        for none in notices.iter_mut().skip(count) {
            *none = None;
        }
        let flight = Flight {
            pitch_deg: is(0.0),
            bank_deg: is(0.0),
            notices,
            ..Flight::UNKNOWN
        };
        let seen = seen_on(Instrument::Attitude, &flight);
        (lines(&seen, BEHIND, LINE), roll_ticks(&seen, 42.0))
    };
    let whole = vec![-60.0, -30.0, 30.0, 60.0];
    assert_eq!(dim_and_clear(0), (vec![], whole.clone()));
    // One line of words ends above it.
    assert_eq!(dim_and_clear(1), (vec![], whole));
    // The second one ends at 150, and the tick goes on below it as before.
    let (dim, clear) = dim_and_clear(2);
    assert_eq!(clear, [-60.0, 30.0, 60.0]);
    let [[from, to]] = dim[..] else {
        panic!("{dim:?}")
    };
    assert!((from[1] - 150.0).abs() < 0.1 && to[1] < 135.0, "{dim:?}");
    // Behind three lines all of it is dim.
    let (dim, _) = dim_and_clear(3);
    let [[from, to]] = dim[..] else {
        panic!("{dim:?}")
    };
    let long = (from[0] - to[0]).hypot(from[1] - to[1]);
    assert!((long - 42.0).abs() < 0.1, "{long}");
}

/// [3: PFD-009]
#[test]
fn the_pointer_turns_with_the_horizon_under_a_scale_that_stands_still() {
    let level = attitude(0.0, 0.0, 0.0);
    for bank in [-60.0, -15.0, 0.0, 30.0] {
        let seen = attitude(3.0, bank, 0.0);
        for long in [22.0, 42.0] {
            assert_eq!(roll_ticks(&seen, long), roll_ticks(&level, long));
        }
        assert_eq!(triangle_at(&seen, ZERO), triangle_at(&level, ZERO));
        let [tip, foot] = triangle_at(&seen, POINTER);
        let to_the_right = (tip[0] - 960.0).atan2(410.5 - tip[1]).to_degrees();
        assert!(
            (to_the_right + bank as f32).abs() < 0.1,
            "{bank}: {to_the_right}"
        );
        let farther = |at: At| (at[0] - 960.0).hypot(at[1] - 410.5);
        assert!(farther(foot) < farther(tip));
    }
}

/// How far the slip bar has gone to the right, seen along the wings.
fn slip(bank: f64, force: f64) -> Option<f32> {
    let bars = areas(&attitude(0.0, bank, force), WHITE);
    let bank = (bank as f32).to_radians();
    let along = |at: At| (at[0] - 960.0) * bank.cos() - (at[1] - 410.5) * bank.sin();
    let below = |at: At| (at[0] - 960.0) * bank.sin() + (at[1] - 410.5) * bank.cos();
    let bar = bars
        .iter()
        .find(|bar| bar.len() == 4 && (below(bar[0]) + 243.5).abs() < 0.1)?;
    Some(bar.iter().map(|at| along(*at)).sum::<f32>() / 4.0)
}

/// [3: PFD-010]
#[test]
fn the_slip_bar_leaves_the_pointer_on_the_side_of_the_ball() {
    for bank in [0.0, 30.0, -30.0] {
        assert!(slip(bank, 0.0).unwrap().abs() < 0.1);
    }
    // A right turn with too little rudder: the air pushes the aircraft to the left, so it slips to
    // the right, into the turn. With too much rudder it is pushed to the right and skids out.
    assert!(slip(30.0, -0.05).unwrap() > 10.0);
    assert!(slip(30.0, 0.05).unwrap() < -10.0);
    assert!((slip(0.0, -3.0).unwrap() - SLIP_END).abs() < 0.1);
}

#[test]
fn without_pitch_or_bank_there_is_no_horizon_and_without_a_force_no_bar() {
    let whole = Flight {
        pitch_deg: is(0.0),
        bank_deg: is(0.0),
        ..Flight::UNKNOWN
    };
    let without = [
        Flight {
            pitch_deg: Flight::UNKNOWN.pitch_deg,
            ..whole
        },
        Flight {
            bank_deg: sim5000_avionics::reading::Reading::FAILED,
            ..whole
        },
    ];
    for flight in without {
        // Between the tapes and above the compass.
        let seen = between(seen(&flight), [610.0, 1_310.0]);
        let above = |all: Vec<Vec<At>>| all.iter().any(|one| one[0][1] < 580.0);
        let drawn = lines(&seen, WHITE, LINE).into_iter().map(Vec::from);
        assert!(!above(drawn.collect()));
        let sky = |one: &Seen| one.colour == SKY || one.colour == GROUND;
        assert!(!crate::seen::seen(&flight).iter().any(sky));
    }
    let bars = areas(&seen(&whole), WHITE);
    let top = |bar: &Vec<At>| bar.len() == 4 && (bar[0][1] - 167.0).abs() < 0.1;
    assert!(!bars.iter().any(top));
}

#[test]
fn the_pitch_scale_does_not_touch_the_arc_of_the_roll_scale() {
    let faces = sim_glass::Faces::load().unwrap();
    let inside = |[x, y]: At| (x - 960.0).hypot(y - 410.5) < ROLL - LINE / 2.0;
    for (pitch, bank) in [
        (0.0, 0.0),
        (8.0, 25.0),
        (8.0, -25.0),
        // The mark for twenty degrees and the near ends of its figures are clear of the arc, the far ends not.
        (9.3, 25.0),
        (-9.3, -60.0),
        (-12.5, 60.0),
        (40.0, 180.0),
    ] {
        let seen = attitude(pitch, bank, 0.0);
        let marks = lines(&seen, WHITE, 2.7);
        assert!(!marks.is_empty());
        for end in marks.into_iter().flatten() {
            assert!(inside(end), "{pitch} {bank}: {end:?}");
        }
        let (sin, cos) = (-(bank as f32).to_radians()).sin_cos();
        for (figure, [x, y]) in texts(&seen, WHITE) {
            // Its place is the middle of its left end.
            let wide = faces.width(FaceId::FlightBold, 21.2, &figure).unwrap();
            for (along, down) in [(0.0, -10.6), (wide, -10.6), (wide, 10.6), (0.0, 10.6)] {
                let corner = [x + along * cos - down * sin, y + along * sin + down * cos];
                assert!(inside(corner), "{pitch} {bank} {figure}: {corner:?}");
            }
        }
    }
    // What is well inside stays: in this climbing turn fifteen degrees with both figures.
    let climb = figures(8.0, 25.0);
    let shown = |wanted: &str| climb.iter().filter(|(text, _)| text == wanted).count();
    assert_eq!([shown("15"), shown("20")], [2, 0]);
}

/// [3: PFD-153]
#[test]
fn sky_and_ground_have_the_colours_of_the_guide() {
    let seen = attitude(0.0, 0.0, 0.0);
    let at = |place: At| {
        let over = seen.iter().take_while(|one| one.colour != WHITE);
        let last =
            over.filter(|one| matches!(&one.shape, Shape::Area(corners) if holds(corners, place)));
        let colour = last.last().unwrap().colour;
        [colour.r, colour.g, colour.b]
    };
    // Beside all that lies over them.
    assert_eq!(at([100.0, 20.0]), [1, 86, 167]);
    assert_eq!(at([100.0, 1_000.0]), [101, 67, 32]);
    // The colour changes in steps, so at the horizon it is that of the step.
    for (y, wanted) in [(408.0, [89, 130, 194]), (413.0, [167, 95, 41])] {
        let shown = at([100.0, y]);
        let near = shown.iter().zip(wanted).all(|(a, b)| a.abs_diff(b) < 6);
        assert!(near, "{y}: {shown:?}");
    }
    // Lighter towards the horizon.
    let green = |y: f32| at([100.0, y])[1];
    assert!(green(200.0) < green(300.0) && green(300.0) < green(400.0));
    assert!(green(420.0) > green(500.0) && green(500.0) > green(600.0));
}
