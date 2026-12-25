// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use std::collections::BTreeSet;

use sim5000_avionics::screens::{
    COMPASS, Display, Engines, HEIGHT, INSTRUMENTS, Instruments, KEYS, Mode, Place, SCREENS,
    SPLIT_MIDDLE, SPLIT_PANE, Screen, WIDTH, screen,
};

use crate::read::rows;

const MODES: [Mode; 4] = [Mode::Full, Mode::Split, Mode::Half, Mode::Reversion];
const FLIGHT: [Display; 2] = [Display::LeftFlight, Display::RightFlight];

/// The text of a requirement.
fn says(id: &str) -> String {
    let row = rows().into_iter().find(|row| row.id == id);
    row.unwrap_or_else(|| panic!("no row {id}")).text
}

fn shown(display: Display, mode: Mode) -> &'static Screen {
    screen(display, mode).unwrap_or_else(|| panic!("{display:?} has no {mode:?}"))
}

/// The modes that a display has.
fn modes(display: Display) -> Vec<Mode> {
    let has = |mode: &Mode| screen(display, *mode).is_some();
    MODES.into_iter().filter(has).collect()
}

#[test]
fn every_screen_cites_rows_that_exist() {
    let ids: BTreeSet<_> = rows().into_iter().map(|row| row.id).collect();
    for screen in &SCREENS {
        assert!(!screen.rows.is_empty(), "{screen:?}");
        for row in screen.rows {
            assert!(ids.contains(*row), "{row}: {screen:?}");
        }
    }
}

#[test]
fn no_screen_is_there_twice() {
    for one in &SCREENS {
        assert_eq!(screen(one.display, one.mode), Some(one));
    }
}

/// [3: SYS-001]
#[test]
fn three_displays_stand_side_by_side() {
    let [left, centre, right] = Display::ALL;
    assert_eq!([left, right], FLIGHT);
    assert_eq!(centre, Display::MultiFunction);
    assert!(says("SYS-001").starts_with("Three equal display units: the left flight display"));
}

/// [3: SYS-002]
#[test]
fn a_display_has_the_pixels_of_the_requirement() {
    let pixels = format!("{WIDTH} x {HEIGHT} pixels");
    assert!(says("SYS-002").contains(&pixels), "{pixels}");
}

#[test]
fn a_display_has_the_keys_of_the_requirement() {
    let keys = format!("a row of {KEYS} keys");
    assert!(says("SYS-011").contains(&keys), "{keys}");
}

/// [3: SYS-003, 005]
#[test]
fn a_flight_display_has_its_instruments_and_at_most_one_pane() {
    for display in FLIGHT {
        assert_eq!(modes(display), [Mode::Full, Mode::Split, Mode::Reversion]);
        for (mode, panes) in [(Mode::Full, 0), (Mode::Split, 1)] {
            let screen = shown(display, mode);
            assert!(screen.instruments.is_some());
            assert_eq!(screen.engines, None);
            assert_eq!(screen.panes.len(), panes);
        }
    }
}

/// [3: SYS-181]
#[test]
fn split_mode_has_its_pane_on_the_outer_side() {
    let sides = [Place::LeftOfInstruments, Place::RightOfInstruments];
    for (display, side) in FLIGHT.into_iter().zip(sides) {
        let (full, split) = (shown(display, Mode::Full), shown(display, Mode::Split));
        assert_eq!(full.instruments, Some(Instruments::Whole));
        assert_eq!(split.instruments, Some(Instruments::Narrow));
        assert_eq!(split.panes, [side]);
    }
}

#[test]
fn split_mode_has_the_widths_of_the_requirements() {
    for (row, says_so) in [
        (
            "PFD-132",
            format!("the pane has {SPLIT_PANE} % of the width of the display"),
        ),
        (
            "PFD-133",
            format!(
                "they take {INSTRUMENTS} % of the width of the display, the compass {COMPASS} %."
            ),
        ),
        (
            "PFD-134",
            format!("have their middle at {SPLIT_MIDDLE} % of"),
        ),
    ] {
        assert!(says(row).contains(&says_so), "{row}: {says_so}");
    }
}

/// The three measures come from pictures. Together they must leave each instrument on its part.
#[test]
fn the_instruments_fit_beside_the_pane() {
    let part = 100 - SPLIT_PANE;
    assert!(INSTRUMENTS <= part);
    let middle = part * SPLIT_MIDDLE;
    let half = 100 * INSTRUMENTS / 2;
    // The altimeter and the vertical speed take more room than the airspeed, so the middle of the
    // attitude is left of the middle of their part.
    assert!(middle < 100 * part / 2);
    assert!(100 * part - middle > half);
    assert!(middle > 100 * COMPASS / 2);
}

/// [3: SYS-004, 152]
#[test]
fn the_multi_function_display_has_the_engines_and_one_or_two_panes() {
    let full = shown(Display::MultiFunction, Mode::Full);
    let half = shown(Display::MultiFunction, Mode::Half);
    assert_eq!(full.panes, [Place::Large]);
    assert_eq!(half.panes, [Place::LeftHalf, Place::RightHalf]);
    for screen in [full, half] {
        assert_eq!(screen.engines, Some(Engines::Normal));
        assert_eq!(screen.instruments, None);
    }
    let modes = modes(Display::MultiFunction);
    assert_eq!(modes, [Mode::Full, Mode::Half, Mode::Reversion]);
}

/// [3: SYS-186]
#[test]
fn every_display_in_reversion_shows_instruments_engines_and_one_pane() {
    for display in Display::ALL {
        let screen = shown(display, Mode::Reversion);
        assert!(screen.instruments.is_some());
        assert_eq!(screen.engines, Some(Engines::Condensed));
        assert_eq!(screen.panes.len(), 1);
    }
}

/// [3: SYS-187]
#[test]
fn the_pane_in_reversion_is_below_the_engine_indications() {
    let text = says("SYS-187");
    assert!(text.contains("the instruments are at the right"));
    assert!(text.contains("at the upper left and the pane below them"));
    for display in Display::ALL {
        let screen = shown(display, Mode::Reversion);
        assert_eq!(screen.instruments, Some(Instruments::Narrow));
        assert_eq!(screen.panes, [Place::BelowEngines], "{display:?}");
    }
}
