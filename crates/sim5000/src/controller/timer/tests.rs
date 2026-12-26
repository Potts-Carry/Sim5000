// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use sim5000_avionics::controller::{Controller, Page, Screen};
use sim5000_avionics::screens::Display;

use super::super::ControllerScreen;
use super::*;
use crate::seen::{Seen, areas, of, texts};

fn shown(timer: TimerFace) -> Vec<Seen> {
    let controller = Controller {
        page: Page::Of(Screen::Timer),
        timer,
        ..Controller::new(Display::MultiFunction)
    };
    of(&ControllerScreen::new().unwrap().frame(&controller).unwrap())
}

/// The words of this colour in the contents, from above and from the left.
fn read(seen: &[Seen], colour: Rgba8) -> Vec<String> {
    let mut all = texts(seen, colour);
    all.retain(|(_, at)| (146.0..538.0).contains(&at[1]));
    all.sort_by(|(_, a), (_, b)| (a[1], a[0]).partial_cmp(&(b[1], b[0])).unwrap());
    all.into_iter().map(|(text, _)| text).collect()
}

/// [3: SYS-314, SYS-317, SYS-318]
#[test]
fn it_shows_the_time_and_what_the_next_touch_does() {
    let mut face = TimerFace {
        seconds: 3_600 + 2 * 60 + 3,
        ..TimerFace::default()
    };
    let words = |last: &'static str| ["Time", "Count", "Up", "Reset", last, "Down"];
    let seen = shown(face);
    assert_eq!(read(&seen, CYAN), ["01:02:03"]);
    assert_eq!(read(&seen, WHITE), words("Start"));
    face.runs = true;
    assert_eq!(read(&shown(face), WHITE), words("Stop"));
}

/// [3: SYS-317]
#[test]
fn the_way_it_counts_has_the_green_bar() {
    for counts in [Counts::Up, Counts::Down] {
        let face = TimerFace {
            counts,
            ..TimerFace::default()
        };
        let seen = shown(face);
        let place = place(Button::Count(counts)).unwrap();
        for (colour, is_here) in [(GREEN, true), (OFF, false)] {
            let mut bars = areas(&seen, colour);
            bars.retain(|bar| bar.iter().all(|at| (146.0..538.0).contains(&at[1])));
            assert_eq!(bars.len(), 1);
            let inside = |at: &[f32; 2]| (place.y..place.bottom()).contains(&at[1]);
            assert_eq!(bars[0].iter().all(inside), is_here);
        }
    }
}

#[test]
fn a_time_without_room_is_not_cut() {
    for (seconds, text) in [
        (0, "00:00:00"),
        (59, "00:00:59"),
        (359_999, "99:59:59"),
        (360_000, "--:--:--"),
        (u32::MAX, "--:--:--"),
    ] {
        let face = TimerFace {
            seconds,
            ..TimerFace::default()
        };
        assert_eq!(time(face), text);
    }
}

#[test]
fn a_touch_finds_every_button() {
    let mut controller = Controller {
        page: Page::Of(Screen::Timer),
        ..Controller::new(Display::MultiFunction)
    };
    for button in Button::TIMER {
        let middle = place(button).unwrap().centre();
        let found = ControllerScreen::button_at(&controller, [middle.x, middle.y]);
        assert_eq!(found, Some(button));
    }
    assert_eq!(
        ControllerScreen::button_at(&controller, [60.0, 225.0]),
        None
    );
    // On the first screen there are other buttons in the same places.
    controller.page = Page::HOME;
    let found = ControllerScreen::button_at(&controller, [85.0, 415.0]);
    assert!(matches!(found, Some(Button::Function(_))));
}
