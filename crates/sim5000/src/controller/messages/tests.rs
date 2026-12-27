// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use sim_glass::{FaceId, Faces};
use sim5000_avionics::controller::{Before, Button, Controller, Page, Screen};
use sim5000_avionics::messages::Health;
use sim5000_avionics::reading::State;
use sim5000_avionics::screens::Display;

use super::super::ControllerScreen;
use super::super::buttons;
use super::*;
use crate::colours::WHITE;
use crate::seen::{At, Seen, Shape, areas, lines as strokes, of, texts};

const WORKS: Health = Health {
    air: State::Valid,
    attitude: State::Valid,
    receiver_gives: true,
};
const NO_FIX: Health = Health {
    receiver_gives: false,
    ..WORKS
};
const NO_AIR: Health = Health {
    air: State::Failed,
    ..WORKS
};
const NEITHER: Health = Health {
    air: State::Failed,
    ..NO_FIX
};

const LIST: Page = Page::Messages {
    above: 3,
    over: Before::Screen(Screen::Home),
};

/// The messages after units that did as each of these says, one step after the other.
fn told(steps: &[[Health; 2]]) -> Messages {
    let mut messages = Messages::default();
    for units in steps {
        messages.step(units);
    }
    messages
}

/// All ten of them; six hold.
fn ten() -> Messages {
    let messages = told(&[[NO_FIX, WORKS], [WORKS, NO_FIX], [NEITHER; 2]]);
    assert_eq!((messages.list().count(), messages.active()), (10, 6));
    messages
}

fn controller(page: Page, messages: Messages) -> Controller {
    Controller {
        page,
        messages,
        message_sign: true,
        ..Controller::new(Display::MultiFunction)
    }
}

fn shown(controller: &Controller) -> Vec<Seen> {
    of(&ControllerScreen::new().unwrap().frame(controller).unwrap())
}

fn list(messages: Messages, above: usize) -> Vec<Seen> {
    let over = Before::Screen(Screen::Home);
    shown(&controller(Page::Messages { above, over }, messages))
}

/// The white words between the title of the screen and the button bar, from above.
fn words(seen: &[Seen]) -> Vec<String> {
    let mut all = texts(seen, WHITE);
    all.retain(|(_, at)| (146.0..538.0).contains(&at[1]));
    all.sort_by(|(_, a), (_, b)| a[1].total_cmp(&b[1]));
    all.into_iter().map(|(text, _)| text).collect()
}

/// The labels in the button bar, from the left.
fn bar(seen: &[Seen]) -> Vec<(String, At)> {
    let mut all = texts(seen, WHITE);
    all.retain(|(_, at)| at[1] > 538.0);
    all.sort_by(|(_, a), (_, b)| a[0].total_cmp(&b[0]));
    all
}

fn labels(seen: &[Seen]) -> Vec<String> {
    bar(seen).into_iter().map(|(text, _)| text).collect()
}

/// [3: SYS-066, SYS-308]
#[test]
fn the_newest_stands_first_and_those_that_hold_in_cyan() {
    let messages = told(&[[NO_AIR, WORKS], [WORKS, NO_FIX]]);
    let seen = list(messages, 0);
    assert!(
        texts(&seen, WHITE)
            .iter()
            .any(|(text, _)| text == "Notifications")
    );
    assert_eq!(
        words(&seen),
        [
            "AHRS2 GPS",
            "AHRS2 using backup GPS source.",
            "AHRS1 GPS",
            "AHRS1 not receiving backup GPS",
            "information.",
            "ADC1 SERVICE",
            "ADC1 needs service.",
            "AHRS1 TAS",
            "AHRS1 not receiving airspeed.",
        ]
    );
    // The two that hold have the colour, the two that no longer do an edge.
    let tops: Vec<f32> = areas(&seen, HOLDS).iter().map(|area| area[0][1]).collect();
    assert_eq!(tops, [FIRST.y, FIRST.y + PITCH]);
    assert_eq!(strokes(&seen, EDGE, 1.0).len(), 2);
    let tab: Vec<String> = (texts(&seen, TAB_LETTERS).into_iter())
        .map(|(text, _)| text)
        .collect();
    assert_eq!(tab, ["System", "Messages", "(2)"]);
}

/// [3: SYS-064]
#[test]
fn a_long_list_shows_the_part_that_is_scrolled_to() {
    let messages = ten();
    let all: Vec<&str> = messages.list().map(|told| told.message.title()).collect();
    for above in [0, 4, 6] {
        let seen = list(messages, above);
        let titles: Vec<String> = (words(&seen).into_iter())
            .filter(|words| all.contains(&words.as_str()))
            .collect();
        assert_eq!(titles, all[above..above + 4]);
        let bar = &areas(&seen, BAR_COLOUR)[0];
        let part = |of: f32| BAR.y + BAR.h * of / 10.0;
        let first = f32::from(u8::try_from(above).unwrap());
        assert!((bar[0][1] - part(first)).abs() < 0.1);
        assert!((bar[2][1] - part(first + 4.0)).abs() < 0.1);
        // The arrow that leads nowhere is subdued.
        let mut live = vec!["Back", "Home", "MSG", "Up", "Down"];
        live.retain(|label| (*label, above) != ("Up", 0) && (*label, above) != ("Down", 6));
        assert_eq!(labels(&seen), live);
        let dead = texts(&seen, buttons::SUBDUED);
        assert_eq!(dead.len() + live.len(), 5);
    }
    let short = list(told(&[[NO_AIR, WORKS]]), 0);
    assert_eq!(areas(&short, BAR_COLOUR), [[[0.0; 2]; 0]; 0]);
    assert_eq!(labels(&short), ["Back", "Home", "MSG"]);
}

/// [3: SYS-063, SYS-065]
#[test]
fn the_button_is_there_with_a_message_and_flashes_with_a_new_one() {
    let on = |messages, message_sign| {
        labels(&shown(&Controller {
            message_sign,
            ..controller(Page::HOME, messages)
        }))
    };
    let none = [""; 0];
    assert_eq!(on(Messages::default(), true), none);
    let mut messages = told(&[[NO_AIR, WORKS]]);
    assert_eq!(on(messages, true), ["MSG"]);
    assert_eq!(on(messages, false), none);
    messages.look();
    assert_eq!(on(messages, false), ["MSG"]);
}

#[test]
fn every_label_is_on_its_button() {
    // Between the ends of the list every button does something.
    let bar = bar(&list(ten(), 3));
    let labels = ["Back", "Home", "MSG", "Up", "Down"];
    assert_eq!(bar.len(), labels.len());
    // This controller has no panes, so neither of the buttons for them is there.
    let places =
        buttons::places(LIST).filter(|(button, _)| !matches!(button, Button::Full | Button::Half));
    for ((_, place), (expected, (label, [x, y]))) in places.zip(labels.iter().zip(bar)) {
        assert_eq!(label, *expected);
        assert!((place.x..place.right()).contains(&x) && (place.y..place.bottom()).contains(&y));
        assert!(place.y >= 536.0 && place.bottom() <= 605.0);
    }
}

/// Every message, in full and inside its box.
#[test]
fn no_line_of_a_message_is_cut_or_smaller() {
    let (messages, faces) = (ten(), Faces::load().unwrap());
    let room = FIRST.w - 2.0 * INDENT + 0.1;
    let mut read = String::new();
    for above in [0, 4, 6] {
        for one in list(messages, above) {
            let Shape::Text(text, [x, _], size, _) = &one.shape else {
                continue;
            };
            if one.colour != WHITE || (x - FIRST.x - INDENT).abs() > 0.1 {
                continue;
            }
            assert!([TITLE_LETTERS, LETTERS].contains(size), "{text}: {size}");
            let width = faces.width(FaceId::Regular, *size, text).unwrap();
            assert!(width <= room, "{text}: {width}");
            read.push_str(text);
            read.push(' ');
        }
    }
    for told in messages.list() {
        assert!(read.contains(&told.message.to_string()), "{read}");
    }
}
