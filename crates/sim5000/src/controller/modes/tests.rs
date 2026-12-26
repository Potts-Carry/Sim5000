// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::readings::Reading;
use sim5000_avionics::controller::{Page, Screen};
use sim5000_avionics::screens::Display;

use super::super::ControllerScreen;
use super::*;
use crate::colours::GREEN;
use crate::seen::{Seen, areas, of, texts};

fn controller(mode: Reading<Mode>) -> Controller {
    let mut controller = Controller {
        page: Page::Transponder { over: Screen::Home },
        ..Controller::new(Display::MultiFunction)
    };
    controller.communication.transponder.mode = mode;
    controller
}

fn shown(controller: &Controller) -> Vec<Seen> {
    of(&ControllerScreen::new().unwrap().frame(controller).unwrap())
}

/// The green bars in the contents.
fn green(seen: &[Seen]) -> Vec<Vec<[f32; 2]>> {
    let mut bars = areas(seen, GREEN);
    bars.retain(|bar| bar.iter().all(|at| (146.0..538.0).contains(&at[1])));
    bars
}

/// [3: SYS-324]
#[test]
fn the_mode_that_the_transponder_tells_has_the_green_bar() {
    for (button, place) in places() {
        let Button::Choose(mode) = button else {
            continue;
        };
        let bars = green(&shown(&controller(Reading::told(mode))));
        assert_eq!(bars.len(), 1);
        assert!(bars[0].iter().all(|at| super::super::is_in(place, *at)));
    }
    assert_eq!(green(&shown(&controller(Reading::no_data()))).len(), 0);
}

/// [3: SYS-085, SYS-324, SYS-326]
#[test]
fn a_mode_for_the_traffic_system_and_what_is_missing_are_subdued() {
    let read = |seen: &[Seen], colour| {
        let mut all = texts(seen, colour);
        all.retain(|(_, at)| (180.0..538.0).contains(&at[1]));
        all.sort_by(|(_, a), (_, b)| a[1].total_cmp(&b[1]));
        all.into_iter().map(|(text, _)| text).collect::<Vec<_>>()
    };
    let mut told = controller(Reading::told(Mode::On));
    told.communication.transponder_number = 2;
    let seen = shown(&told);
    let works = ["Altitude", "Reporting", "On", "Standby"];
    assert_eq!(read(&seen, WHITE), works);
    assert_eq!(
        read(&seen, SUBDUED),
        ["Auto", "Active", "TA Only", "Flight ID"]
    );
    assert!(read(&seen, CYAN).contains(&"XPDR2".to_owned()));
    // One that says nothing cannot be worked.
    let silent = shown(&controller(Reading::no_data()));
    assert_eq!(read(&silent, WHITE), Vec::<String>::new());
}

/// [3: SYS-324]
#[test]
fn a_touch_finds_the_three_modes() {
    let controller = controller(Reading::told(Mode::On));
    let found: Vec<Button> = places()
        .filter_map(|(_, place)| {
            let middle = place.centre();
            ControllerScreen::button_at(&controller, [middle.x, middle.y])
        })
        .collect();
    assert_eq!(found, Button::MODES);
    // 'Auto', 'Active' and 'Flight ID'.
    for at in [[132.0, 215.0], [350.0, 250.0], [350.0, 430.0]] {
        assert_eq!(ControllerScreen::button_at(&controller, at), None);
    }
}
