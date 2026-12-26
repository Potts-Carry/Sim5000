// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use sim_glass::{FaceId, Faces};
use sim5000_avionics::controller::{Button, Calculation, Controller, Page};
use sim5000_avionics::screens::Display;

use super::super::ControllerScreen;
use super::*;
use crate::seen::{Seen, Shape, of, texts};

fn shown(screen: Screen) -> Vec<Seen> {
    let controller = Controller {
        page: Page::Of(screen),
        ..Controller::new(Display::MultiFunction)
    };
    of(&ControllerScreen::new().unwrap().frame(&controller).unwrap())
}

fn is_in(place: Rect, [x, y]: [f32; 2]) -> bool {
    (place.x..place.right()).contains(&x) && (place.y..place.bottom()).contains(&y)
}

/// [3: SYS-085, SYS-101, SYS-124]
#[test]
fn every_button_has_its_label_and_only_those_that_work_are_white() {
    for (screen, live, count) in [
        (
            Screen::Home,
            &[Function::Utilities, Function::Performance][..],
            16,
        ),
        (
            Screen::Performance,
            &[Function::Of(Calculation::SpeedBugs)],
            6,
        ),
        (
            Screen::Utilities,
            &[Function::Timer, Function::Minimums],
            11,
        ),
    ] {
        let seen = shown(screen);
        assert_eq!(places(screen).count(), count);
        for (function, place) in places(screen) {
            let read = |colour| -> Vec<String> {
                let mut lines = texts(&seen, colour);
                lines.retain(|(_, at)| is_in(place, *at));
                lines.sort_by(|(_, a), (_, b)| a[1].total_cmp(&b[1]));
                lines.into_iter().map(|(text, _)| text).collect()
            };
            let (white, subdued) = (read(WHITE), read(SUBDUED));
            let none = Vec::<String>::new();
            if live.contains(&function) {
                assert_eq!((white, subdued), (vec![function.label().concat()], none));
            } else {
                assert_eq!(white, none);
                assert_eq!(subdued, function.label(), "{function:?}");
            }
        }
    }
}

/// [3: SYS-101, SYS-124]
#[test]
fn the_buttons_stand_apart_in_the_contents() {
    for screen in [Screen::Home, Screen::Utilities, Screen::Performance] {
        let all: Vec<Rect> = places(screen).map(|(_, place)| place).collect();
        for (one, place) in (0..).zip(&all) {
            assert!(place.x >= 5.0 && place.right() <= 475.0);
            assert!(place.y >= 146.0 && place.bottom() <= 538.0);
            for other in all.iter().skip(one + 1) {
                assert!(other.x > place.right() || other.y > place.bottom());
            }
        }
        // Each row has its middle in that of the screen.
        for row in all.chunk_by(|one, next| one.y == next.y) {
            let ends = row[0].x + row[row.len() - 1].right();
            assert!((ends - 480.0).abs() < 0.01);
        }
    }
}

/// Letters that reach below their line do not touch the line under it.
#[test]
fn two_lines_of_a_label_stand_apart() {
    let seen = shown(Screen::Home);
    for (function, place) in places(Screen::Home) {
        let mut lines: Vec<f32> = (texts(&seen, SUBDUED).into_iter())
            .filter(|(_, at)| is_in(place, *at))
            .map(|(_, at)| at[1])
            .collect();
        lines.sort_by(f32::total_cmp);
        let is_apart = |pair: &[f32]| pair[1] - pair[0] >= 1.3 * LETTERS;
        assert!(lines.windows(2).all(is_apart), "{function:?}: {lines:?}");
    }
}

/// No label is made smaller to have room.
#[test]
fn every_label_has_the_same_size() {
    let faces = Faces::load().unwrap();
    for screen in [Screen::Home, Screen::Utilities] {
        for (function, place) in places(screen) {
            for line in function.label() {
                let width = faces.width(FaceId::Regular, LETTERS, line).unwrap();
                assert!(width <= place.w - 4.0, "{line}: {width}");
            }
        }
        for one in shown(screen) {
            if let Shape::Text(text, at, size, _) = &one.shape
                && (150.0..530.0).contains(&at[1])
            {
                assert_eq!(*size, LETTERS, "{text}");
            }
        }
    }
}

#[test]
fn a_touch_finds_the_button_below_it() {
    let at = |screen, at| {
        let controller = Controller {
            page: Page::Of(screen),
            ..Controller::new(Display::MultiFunction)
        };
        ControllerScreen::button_at(&controller, at)
    };
    for screen in [Screen::Home, Screen::Utilities] {
        for (function, place) in places(screen) {
            let middle = place.centre();
            let found = at(screen, [middle.x, middle.y]);
            assert_eq!(found, Some(Button::Function(function)));
        }
        assert_eq!(at(screen, [120.0, 250.0]), None);
    }
    // Beside the only button of the first row, and where the first screen has one.
    assert_eq!(at(Screen::Utilities, [60.0, 200.0]), None);
    assert_eq!(at(Screen::Timer, [60.0, 200.0]), None);
    assert_eq!(at(Screen::Home, [35.0, 570.0]), None);
    for screen in [Screen::Utilities, Screen::Timer] {
        assert_eq!(at(screen, [35.0, 570.0]), Some(Button::Back));
        assert_eq!(at(screen, [120.0, 570.0]), Some(Button::Home));
        assert_eq!(at(screen, [205.0, 570.0]), None);
    }
}
