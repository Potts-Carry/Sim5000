// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo

use sim_glass::Rgba8;
use sim5000_avionics::controller::{Knob, Page, Screen};
use sim5000_avionics::minimums::Minimums;
use sim5000_avionics::screens::Display;

use super::super::keypad::{DARK, LIGHT};
use super::super::{ControllerScreen, is_in};
use super::*;
use crate::colours::WHITE;
use crate::seen::{Seen, areas, of, texts};

fn controller(page: Page, source: Source, feet: u16) -> Controller {
    let mut minimums = Minimums::default();
    minimums.choose(source);
    assert!(minimums.set(feet));
    Controller {
        page,
        minimums,
        ..Controller::new(Display::MultiFunction)
    }
}

const SCREEN: Page = Page::Of(Screen::Minimums);
const WINDOW_OPEN: Page = Page::Source {
    entry: NumberEntry::Present,
};

fn typed(digits: &[u8]) -> Page {
    let start = NumberEntry::Present;
    let entry = (digits.iter()).fold(start, |entry, digit| entry.with(*digit, 5));
    Page::Minimums { entry }
}

fn shown(controller: &Controller) -> Vec<Seen> {
    of(&ControllerScreen::new().unwrap().frame(controller).unwrap())
}

/// What stands inside `place` in this colour, from the left.
fn read(seen: &[Seen], place: Rect, colour: Rgba8) -> Vec<String> {
    let mut all = texts(seen, colour);
    all.retain(|(_, at)| is_in(place, *at));
    all.sort_by(|(_, a), (_, b)| a[0].total_cmp(&b[0]));
    all.into_iter().map(|(text, _)| text).collect()
}

/// [3: SYS-336]
#[test]
fn the_field_shows_the_altitude_that_is_set_and_then_what_is_entered() {
    for (page, dark, white) in [
        (SCREEN, "12340FT", ""),
        (typed(&[7]), "7", "FT"),
        (typed(&[7, 0, 5]), "5", "70FT"),
        (
            Page::Minimums {
                entry: NumberEntry::Typed(None),
            },
            " ",
            "FT",
        ),
    ] {
        let seen = shown(&controller(page, Source::Baro, 12_340));
        let blank = |text: String| {
            if text.trim().is_empty() {
                String::new()
            } else {
                text
            }
        };
        assert_eq!(
            blank(read(&seen, FIELD, DARK).concat()),
            blank(dark.to_owned())
        );
        assert_eq!(read(&seen, FIELD, WHITE).concat(), white);
        let [lit] = &areas(&seen, LIGHT)[..] else {
            panic!("one place is lit");
        };
        assert!(lit.iter().all(|at| is_in(FIELD, *at)), "{lit:?}");
    }
}

/// [3: PFD-116, SYS-336]
#[test]
fn a_touch_finds_the_source_and_the_keypad() {
    let screen = controller(SCREEN, Source::Off, 0);
    let at = |place: Point| ControllerScreen::button_at(&screen, [place.x, place.y]);
    assert_eq!(at(SOURCE.centre()), Some(Button::Source));
    assert_eq!(at(BACK.centre()), Some(Button::Backspace));
    assert_eq!(at(CHARTS.centre()), None);
    for (digit, middle) in time_pad::digits(FIRST) {
        assert_eq!(at(middle), Some(Button::Digit(digit)));
    }
    let seen = shown(&screen);
    assert_eq!(read(&seen, SOURCE, CYAN), ["Off"]);
    assert_eq!(read(&seen, CHARTS, SUBDUED), ["Charts"]);
}

/// [3: PFD-116, SYS-085, SYS-336]
#[test]
fn the_window_has_the_chosen_source_lit_and_two_subdued() {
    let look = |source| {
        let seen = shown(&controller(WINDOW_OPEN, source, 0));
        [DARK, WHITE, SUBDUED].map(|colour| {
            // The screen lies below the window, so its letters are among them.
            let of = |(name, _, place)| {
                read(&seen, place, colour)
                    .into_iter()
                    .filter(move |one| one == name)
            };
            sources().flat_map(of).collect::<Vec<_>>()
        })
    };
    let subdued = |all: &[String]| {
        ["Temp Comp", "Radio Alt"]
            .iter()
            .all(|name| all.iter().any(|one| one == name))
    };
    let [dark, white, others] = look(Source::Baro);
    assert_eq!(
        (dark, white),
        (vec!["Baro".to_owned()], vec!["Off".to_owned()])
    );
    assert!(subdued(&others), "{others:?}");
    let [dark, white, others] = look(Source::Off);
    assert_eq!(
        (dark, white),
        (vec!["Off".to_owned()], vec!["Baro".to_owned()])
    );
    assert!(subdued(&others), "{others:?}");
}

/// [3: PFD-116]
#[test]
fn a_touch_in_the_window_finds_only_what_can_be_chosen() {
    let open = controller(WINDOW_OPEN, Source::Off, 0);
    let found = sources().map(|(name, _, place)| {
        let middle = place.centre();
        (
            name,
            ControllerScreen::button_at(&open, [middle.x, middle.y]),
        )
    });
    let expected = [
        ("Off", Some(Button::From(Source::Off))),
        ("Baro", Some(Button::From(Source::Baro))),
        ("Temp Comp", None),
        ("Radio Alt", None),
    ];
    assert_eq!(found.collect::<Vec<_>>(), expected);
    // Beside the window lies the screen, which does nothing now.
    let beside = SOURCE.x + 20.0;
    assert_eq!(
        ControllerScreen::button_at(&open, [beside, SOURCE.centre().y]),
        None
    );
}

/// [3: SYS-126, SYS-337]
#[test]
fn utilities_tells_the_source_and_the_altitude() {
    let utilities = Page::Of(Screen::Utilities);
    for (source, lines) in [
        (Source::Off, ["Off", "_____FT"]),
        (Source::Baro, ["Baro", "560FT"]),
    ] {
        let seen = shown(&controller(utilities, source, 560));
        let place = Rect::new(5.0, 250.0, 110.0, 89.0);
        let mut found = read(&seen, place, CYAN);
        found.sort();
        let mut lines = lines.map(str::to_owned);
        lines.sort();
        assert_eq!(found, lines);
    }
}

/// [3: SYS-341]
#[test]
fn the_figure_that_the_knobs_change_is_lit() {
    let entry = NumberEntry::Typed(Some(705));
    for (clicks, dark, white) in [(0, "5", "70FT"), (-1, "0", "75FT"), (-2, "7", "05FT")] {
        let entry = entry.turned(Knob::Large, clicks, 5, None);
        let seen = shown(&controller(Page::Minimums { entry }, Source::Baro, 0));
        assert_eq!(read(&seen, FIELD, DARK).concat(), dark);
        assert_eq!(read(&seen, FIELD, WHITE).concat(), white);
    }
    let entry = entry.turned(Knob::Large, 1, 5, None);
    let seen = shown(&controller(Page::Minimums { entry }, Source::Baro, 0));
    assert_eq!(read(&seen, FIELD, WHITE).concat(), "705FT");
    assert_eq!(areas(&seen, LIGHT).len(), 1);
}
