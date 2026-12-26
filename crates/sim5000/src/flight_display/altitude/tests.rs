// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use sim5000_avionics::reading::Reading;

use super::*;
use crate::flight_display::Instrument;
use crate::seen::{At, Seen, Shape, areas, is, lines, seen, seen_on, texts};

fn at(altitude: f64) -> Vec<Seen> {
    let flight = Flight {
        altitude_ft: is(altitude),
        ..Flight::UNKNOWN
    };
    seen_on(Instrument::Altitude, &flight)
}

/// The heights of the ticks that are this thick, from the top.
fn ticks(seen: &[Seen], thick: f32) -> Vec<f32> {
    let all = lines(seen, WHITE, thick).into_iter();
    let mut all: Vec<f32> = all
        .filter(|[a, _]| a[0] == 1321.0)
        .map(|[a, _]| a[1])
        .collect();
    all.sort_by(f32::total_cmp);
    all
}

/// The figures of the tape with their heights, from the top; those that belong together are joined.
fn figures(seen: &[Seen]) -> Vec<(String, f32)> {
    let mut parts = texts(seen, TAPE_FIGURE);
    parts.retain(|(_, at)| at[0] < 1470.0);
    parts.sort_by(|a, b| a.1[0].total_cmp(&b.1[0]));
    let mut out: Vec<(String, f32)> = Vec::new();
    for (text, at) in parts {
        match out.iter_mut().find(|(_, y)| (at[1] - *y).abs() < 6.0) {
            Some((whole, _)) => whole.push_str(&text),
            None => out.push((text, at[1])),
        }
    }
    out.sort_by(|a, b| a.1.total_cmp(&b.1));
    out
}

/// What stands less than `off` from the middle of the pointer, from the left.
fn pointer_shows(altitude: f64, off: f32) -> String {
    let mut shown: Vec<(String, At)> = texts(&at(altitude), WHITE);
    shown.retain(|(_, at)| (at[1] - MIDDLE).abs() < off);
    shown.sort_by(|a, b| a.1[0].total_cmp(&b.1[0]));
    shown.into_iter().map(|(text, _)| text).collect()
}

/// [3: PFD-037]
#[test]
fn five_hundred_feet_have_a_figure_and_a_long_tick_and_each_hundred_a_short_one() {
    for altitude in [15_000.0, 9_730.0, 1_550.0, -300.0] {
        let seen = at(altitude);
        let value = |y: f32| altitude as f32 + (MIDDLE - y) / FOOT;
        let long = ticks(&seen, 4.7);
        let shown = figures(&seen);
        assert!(long.iter().all(|tick| shown.iter().any(|(_, y)| y == tick)));
        for (figure, y) in &shown {
            // At the very ends half a figure is seen and no tick, as on the tape of the airspeed.
            let on_tape = (TAPE.y..TAPE.bottom()).contains(y);
            assert_eq!(long.contains(y), on_tape, "{figure}");
            assert!(
                (figure.parse::<f32>().unwrap() - value(*y)).abs() < 0.1,
                "{figure}"
            );
            assert!(((value(*y) / 500.0).round() * 500.0 - value(*y)).abs() < 0.1);
        }
        let mut all = ticks(&seen, 3.0);
        all.extend(long);
        all.sort_by(f32::total_cmp);
        assert!(all.len() >= 10);
        for (a, b) in all.iter().zip(all.iter().skip(1)) {
            assert!((b - a - 100.0 * FOOT).abs() < 0.01);
        }
        // Black, with the altitude to twenty feet in figures that roll.
        let black = areas(&seen, BLACK);
        assert!(black.iter().flatten().any(|at| *at == [1324.0, MIDDLE]));
    }
    assert_eq!(pointer_shows(15_000.0, 1.0), "15000");
    assert_eq!(pointer_shows(1_560.0, 1.0), "1560");
    assert_eq!(pointer_shows(1_550.0, 1.0), "15");
    assert_eq!(pointer_shows(1_550.0, 22.0).len(), 6);
    assert_eq!(pointer_shows(9_990.0, 1.0), "");
}

/// [3: PFD-038]
#[test]
fn eleven_hundred_feet_are_in_view() {
    // From 14,500 to 15,500 there are eleven ticks, and half of a hundred is left at each end.
    let seen = at(15_000.0);
    assert_eq!(ticks(&seen, 3.0).len() + ticks(&seen, 4.7).len(), 11);
    let feet = TAPE.h / FOOT;
    assert!((feet - 1_100.0).abs() < 20.0, "{feet}");
}

#[test]
fn below_zero_a_sign_stands_before_the_first_figure() {
    // While the next figure rolls in the sign already stands left of it.
    for altitude in [
        -20.0, -79.0, -81.0, -90.0, -99.0, -100.0, -981.0, -999.0, -1_000.0, -1_990.0,
    ] {
        let shown = texts(&at(altitude), WHITE);
        let sign = shown.iter().find(|(text, _)| text == "-").unwrap().1[0];
        let figures = shown.iter().filter(|(text, _)| text != "-");
        let first = figures.map(|(_, at)| at[0]).fold(f32::MAX, f32::min);
        assert!(first - sign > 15.0, "{altitude}: {sign} {first}");
    }
    assert_eq!(pointer_shows(-1_240.0, 1.0), "-1240");
    assert_eq!(pointer_shows(-240.0, 1.0), "-240");
    assert_eq!(pointer_shows(-40.0, 1.0), "-40");
    assert_eq!(pointer_shows(40.0, 1.0), "40");
}

/// Of PFD-050 the words are here. That standard pressure is 29.92 inches the core says.
///
/// [3: PFD-049]
#[test]
fn the_altimeter_setting_stands_in_cyan_below_the_tape() {
    for (setting, wanted) in [
        (Some(Setting::Inches(2992)), "29.92IN"),
        (Some(Setting::Hectopascals(1013)), "1013HPA"),
        (Some(Setting::Standard), "STD BARO"),
        (None, "----"),
    ] {
        let seen = seen(&Flight {
            setting,
            ..Flight::UNKNOWN
        });
        let mut parts = texts(&seen, CYAN);
        parts.sort_by(|a, b| a.1[0].total_cmp(&b.1[0]));
        assert!(parts.iter().all(|(_, at)| at[1] > TAPE.bottom()));
        let shown: String = parts.into_iter().map(|(text, _)| text).collect();
        assert_eq!(shown, wanted);
    }
}

#[test]
fn without_an_altitude_there_is_no_figure_but_that_of_the_setting() {
    let seen = seen_on(Instrument::Altitude, &Flight::UNKNOWN);
    let letters = |one: &&Seen| matches!(one.shape, Shape::Text(..)) && one.colour != TAPE_FIGURE;
    assert!(
        seen.iter()
            .filter(letters)
            .all(|one| [CYAN, BLACK].contains(&one.colour))
    );
    assert!(figures(&seen).is_empty());
}

#[test]
fn all_figures_of_the_tape_are_equally_high() {
    let sizes = |altitude: f64| -> Vec<f32> {
        let size = |one: Seen| match one.shape {
            Shape::Text(_, at, size, _) if one.colour == TAPE_FIGURE && at[0] < 1470.0 => {
                Some(size)
            }
            _ => None,
        };
        at(altitude).into_iter().filter_map(size).collect()
    };
    // 10,000 and 10,500 are one text each.
    let high = sizes(10_200.0);
    assert_eq!(high.len(), 2);
    assert_eq!(high, sizes(9_200.0));
    assert_eq!(high.first(), high.last());
}

#[test]
fn figures_with_five_digits_stay_clear_of_the_long_ticks() {
    let faces = sim_glass::Faces::load().unwrap();
    for altitude in [15_000.0, 41_000.0, 44_800.0] {
        let shown = texts(&at(altitude), TAPE_FIGURE);
        let labels = shown.iter().filter(|(_, at)| at[0] < 1470.0);
        let mut count = 0;
        for (label, place) in labels {
            let wide = faces.width(FaceId::Flight, LABEL_HEIGHT, label).unwrap();
            // The place of a figure is its right end. A tick has a round end, half its width long.
            let gap = place[0] - wide - (LONG + 4.7 / 2.0);
            assert!(gap > 2.0, "{label}: {gap}");
            assert!(place[0] < TAPE.right() - 5.0);
            count += 1;
        }
        assert!(count >= 2, "{altitude}");
    }
}

#[test]
fn the_altimeter_setting_stands_in_the_middle_of_its_box() {
    let faces = sim_glass::Faces::load().unwrap();
    for setting in [
        Setting::Standard,
        Setting::Inches(2992),
        Setting::Hectopascals(1013),
    ] {
        let seen = seen(&Flight {
            setting: Some(setting),
            ..Flight::UNKNOWN
        });
        let ends = seen.iter().filter_map(|one| match &one.shape {
            Shape::Text(text, at, size, lies) if one.colour == CYAN => {
                let wide = faces.width(FaceId::Flight, *size, text).unwrap();
                let centred = *lies == indicate_instrument_scene::HAlign::Center;
                let left = if centred { at[0] - wide / 2.0 } else { at[0] };
                Some([left, left + wide])
            }
            _ => None,
        });
        let ends: Vec<[f32; 2]> = ends.collect();
        let left = ends.iter().map(|[left, _]| *left).fold(f32::MAX, f32::min);
        let right = ends.iter().map(|[_, right]| *right).fold(0.0, f32::max);
        let [before, after] = [left - SETTING.x, SETTING.right() - right];
        assert!((before - after).abs() < 0.2, "{setting}: {before} {after}");
        assert!(before > 8.0, "{setting}: {before}");
    }
}

/// The display at `altitude` with this one selected.
fn with(altitude: Option<f64>, selected: Option<SelectedAltitude>) -> Vec<Seen> {
    let flight = Flight {
        altitude_ft: altitude.map_or(Reading::NO_DATA, is),
        selected_altitude: selected,
        ..Flight::UNKNOWN
    };
    seen_on(Instrument::Altitude, &flight)
}

const fn chosen(feet: i32, look: AltitudeLook) -> Option<SelectedAltitude> {
    Some(SelectedAltitude {
        feet,
        look,
        figures: true,
    })
}

/// Everything lettered in the box of the selected altitude, from the left, if it has this colour.
fn boxed(seen: &[Seen], colour: Rgba8) -> String {
    let mut parts = texts(seen, colour);
    parts.retain(|(_, at)| SELECTED.contains(pt(at[0], at[1])));
    parts.sort_by(|a, b| a.1[0].total_cmp(&b.1[0]));
    parts.into_iter().map(|(text, _)| text).collect()
}

/// The upper left and the lower left corner of every plate with a notch.
fn plates(seen: &[Seen], colour: Rgba8) -> Vec<[At; 2]> {
    let all = areas(seen, colour).into_iter();
    all.filter(|area| area.len() == 7)
        .map(|area| [area[0], area[6]])
        .collect()
}

/// [3: PFD-040]
#[test]
fn the_selected_altitude_stands_above_the_tape_and_its_bug_on_it_or_at_the_nearer_end() {
    for (altitude, feet, wanted) in [
        (15_000.0, 15_000, MIDDLE),
        (15_000.0, 15_300, MIDDLE - 300.0 * FOOT),
        (1_550.0, 1_280, MIDDLE + 270.0 * FOOT),
        (3_000.0, 41_000, TAPE.y),
        (3_000.0, -500, TAPE.bottom()),
    ] {
        let seen = with(Some(altitude), chosen(feet, AltitudeLook::Plain));
        assert_eq!(boxed(&seen, CYAN), feet.to_string());
        let mut plates = plates(&seen, CYAN);
        plates.sort_by(|a, b| a[0][1].total_cmp(&b[0][1]));
        let in_the_box = |at: &At| SELECTED.contains(pt(at[0], at[1]));
        plates.retain(|plate| !plate.iter().all(in_the_box));
        let [[top, foot]] = plates[..] else {
            panic!("{plates:?}")
        };
        assert!(((top[1] + foot[1]) / 2.0 - wanted).abs() < 0.1, "{feet}");
        assert!(top[0] >= TAPE.x && top[0] < TAPE.x + 5.0);
    }
    assert!((SELECTED.bottom() - TAPE.y).abs() < 0.01);
}

#[test]
fn the_box_of_the_selected_altitude_has_the_colours_of_its_look() {
    for (look, ground, ink) in [
        (AltitudeLook::Plain, BOX, CYAN),
        (AltitudeLook::Approaching, CYAN, BLACK),
        (AltitudeLook::Left, AMBER, BLACK),
    ] {
        let seen = with(Some(9_000.0), chosen(10_000, look));
        assert_eq!(boxed(&seen, ink), "10000");
        let is_ground = |area: &Vec<At>| {
            let inside = |at: &At| at[1] <= SELECTED.bottom() && at[0] >= SELECTED.x;
            area.len() > 7 && area.iter().all(inside)
        };
        assert_eq!(
            areas(&seen, ground)
                .iter()
                .filter(|area| is_ground(area))
                .count(),
            1
        );
    }
}

#[test]
fn figures_that_flash_go_and_the_box_and_the_bug_stay() {
    let gone = chosen(9_200, AltitudeLook::Plain).map(|selected| SelectedAltitude {
        figures: false,
        ..selected
    });
    let seen = with(Some(9_000.0), gone);
    assert_eq!(boxed(&seen, CYAN), "");
    assert_eq!(plates(&seen, CYAN).len(), 2);
}

#[test]
fn without_a_selected_altitude_its_box_has_dashes_and_the_tape_no_bug() {
    let seen = with(Some(9_000.0), None);
    assert_eq!(plates(&seen, CYAN).len(), 1);
    let dashes = lines(&seen, CYAN, 3.0);
    let inside = |[a, b]: &[At; 2]| [a, b].iter().all(|at| SELECTED.contains(pt(at[0], at[1])));
    assert_eq!(dashes.iter().filter(|dash| inside(dash)).count(), 4);
}

#[test]
fn without_the_present_altitude_the_selected_one_stays_and_its_bug_goes() {
    let seen = with(None, chosen(9_200, AltitudeLook::Plain));
    assert_eq!(boxed(&seen, CYAN), "9200");
    assert_eq!(plates(&seen, CYAN).len(), 1);
}

#[test]
fn five_figures_of_the_selected_altitude_stay_clear_of_its_symbol() {
    let faces = sim_glass::Faces::load().unwrap();
    for feet in [45_000, 28_800, -1_000] {
        let figures = feet.to_string();
        let (large, small) = figures.split_at(figures.len() - 2);
        let wide = |height: f32, text: &str| faces.width(FaceId::Flight, height, text).unwrap();
        let [high, low] = SELECTED_HEIGHTS;
        let left = 1466.4 - wide(high, large) - wide(low, small);
        assert!(left - SYMBOL.part.right() > 5.0, "{feet}: {left}");
    }
}

#[test]
fn a_prepared_setting_stands_in_grey_with_pre_in_white_above_the_one_in_use() {
    let flight = Flight {
        setting: Some(Setting::Standard),
        prepared_setting: Some(Setting::Inches(2991)),
        ..Flight::UNKNOWN
    };
    let seen = seen_on(Instrument::Altitude, &flight);
    let place = |colour: Rgba8, name: &str| {
        let all = texts(&seen, colour);
        all.into_iter().find(|(text, _)| text == name).unwrap().1
    };
    let (name, figures) = (place(WHITE, "PRE"), place(GREY, "29.91"));
    let (unit, used) = (place(GREY, "IN"), place(CYAN, "STD BARO"));
    assert!(figures[0] < unit[0]);
    assert!(
        [name, figures, unit]
            .iter()
            .all(|at| at[1] < used[1] - 30.0)
    );
    let faces = sim_glass::Faces::load().unwrap();
    let wide = faces.width(FaceId::Flight, 16.5, "PRE").unwrap();
    let gap = figures[0] - name[0] - wide;
    assert!(gap > 3.0, "{gap}");
    assert!(PREPARED.contains(pt(name[0], name[1])));
}

/// [3: PFD-053]
#[test]
fn the_altimeter_setting_is_amber_while_the_other_display_has_another() {
    for (settings_differ, colour, other) in [(true, AMBER, CYAN), (false, CYAN, AMBER)] {
        let flight = Flight {
            setting: Some(Setting::Inches(3003)),
            settings_differ,
            ..Flight::UNKNOWN
        };
        let seen = seen_on(Instrument::Altitude, &flight);
        let shown = texts(&seen, colour).into_iter().map(|(text, _)| text);
        assert_eq!(shown.collect::<String>(), "30.03IN");
        assert!(texts(&seen, other).is_empty());
    }
}
