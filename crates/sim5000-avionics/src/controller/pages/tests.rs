// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

use std::vec::Vec;

use super::*;
use crate::messages::Health;
use crate::reading::State;

const WORKS: Health = Health {
    air: State::Valid,
    attitude: State::Valid,
    receiver_gives: true,
};

/// The messages after units that did as each of these says, one step after the other.
fn told(steps: &[[Health; 2]]) -> Messages {
    let mut messages = Messages::default();
    for units in steps {
        messages.step(units);
    }
    messages
}

/// One message only.
fn one() -> Messages {
    let silent = Health {
        air: State::NoData,
        ..WORKS
    };
    told(&[[silent, WORKS]])
}

/// All ten of them.
fn ten() -> Messages {
    let no_fix = Health {
        receiver_gives: false,
        ..WORKS
    };
    let failed = Health {
        air: State::Failed,
        ..no_fix
    };
    told(&[[no_fix, WORKS], [WORKS, no_fix], [failed; 2]])
}

fn bar(page: Page, messages: &Messages) -> Vec<Button> {
    let mut all = Vec::from(BAR);
    all.retain(|button| page.has(*button, messages));
    all
}

/// Every button of the button bar.
const BAR: [Button; 5] = [
    Button::Back,
    Button::Home,
    Button::Message,
    Button::Up,
    Button::Down,
];
const LIST: Page = list(0);

/// The messages below the first `above`, opened from the first screen.
const fn list(above: usize) -> Page {
    let over = Screen::Home;
    Page::Messages { above, over }
}

/// [3: SYS-063, SYS-065]
#[test]
fn a_message_brings_its_button_into_the_bar() {
    let none = Messages::default();
    assert_eq!(bar(Page::HOME, &none), []);
    assert_eq!(Page::HOME.after(Button::Message, &none), Page::HOME);
    assert_eq!(one().list().count(), 1);
    assert_eq!(bar(Page::HOME, &one()), [Button::Message]);
    assert_eq!(
        bar(LIST, &one()),
        [Button::Back, Button::Home, Button::Message]
    );
}

/// [3: SYS-057, SYS-066]
#[test]
fn it_opens_the_messages_and_back_leads_home() {
    let list = Page::HOME.after(Button::Message, &one());
    assert_eq!(list, LIST);
    for display in Display::ALL {
        assert_eq!(list.title(display), "Notifications");
        assert_eq!(Page::HOME.title(display), crate::controller::home(display));
    }
    assert_eq!(list.after(Button::Back, &one()), Page::HOME);
}

/// [3: SYS-064, SYS-071, SYS-082]
#[test]
fn a_long_list_is_scrolled_by_pages() {
    let messages = ten();
    assert_eq!(messages.list().count(), 10);
    // At an end of the list the arrow that leads on is there and does nothing.
    for (above, dead) in [(0, Some(Button::Up)), (3, None), (6, Some(Button::Down))] {
        let mut live = Vec::from(BAR);
        live.retain(|button| Some(*button) != dead);
        assert_eq!(bar(list(above), &messages), live);
        assert!(
            BAR.iter()
                .all(|button| list(above).shows(*button, &messages))
        );
    }
    let mut page = LIST;
    for (button, above) in [
        (Button::Up, 0),
        (Button::Down, 4),
        (Button::Down, 6),
        (Button::Down, 6),
        (Button::Up, 2),
        (Button::Up, 0),
    ] {
        page = page.after(button, &messages);
        assert_eq!(page, list(above), "{button:?}");
    }
    // A touch of its button shows the newest again.
    let page = page.after(Button::Down, &messages);
    assert_eq!(page.after(Button::Message, &messages), LIST);
    // Four have room.
    assert_eq!(LIST.after(Button::Down, &one()), LIST);
}

/// Every function on `screen`, row by row.
fn functions(screen: Screen) -> Vec<Function> {
    Function::rows(screen).concat()
}

/// [3: SYS-101, SYS-124]
#[test]
fn the_functions_stand_in_the_rows_of_the_guide() {
    let labels = |screen| -> Vec<Vec<std::string::String>> {
        let row = |row: &&[Function]| row.iter().map(|one| one.label().join(" ")).collect();
        Function::rows(screen).iter().map(row).collect()
    };
    assert_eq!(
        labels(Screen::Home),
        [
            ["Map", "Traffic", "Weather", "TAWS"],
            ["Direct To", "Flight Plan", "PROC", "Charts"],
            ["Aircraft Systems", "Checklist", "Services", "Utilities"],
            ["ATC Datalink", "PERF", "Waypoint Info", "Nearest"],
        ]
    );
    let utilities: [&[&str]; 4] = [
        &["Trip Planning"],
        &["Minimums Off", "Trip Stats", "Timer", "Scheduled Messages"],
        &["GPS Status", "Initialization", "Documents"],
        &["Screen Cleaning", "Crew Profile", "Setup"],
    ];
    assert_eq!(labels(Screen::Utilities), utilities);
}

/// [3: SYS-085, SYS-113, SYS-128]
#[test]
fn only_a_function_with_a_screen_does_something() {
    let none = Messages::default();
    for (screen, live, to) in [
        (Screen::Home, Function::Utilities, Screen::Utilities),
        (Screen::Utilities, Function::Timer, Screen::Timer),
    ] {
        let page = Page::Of(screen);
        for function in functions(screen) {
            let button = Button::Function(function);
            assert!(page.shows(button, &none));
            assert_eq!(page.has(button, &none), function == live, "{function:?}");
            let after = if function == live { Page::Of(to) } else { page };
            assert_eq!(page.after(button, &none), after, "{function:?}");
        }
    }
    // A button of another screen is not there.
    let timer = Button::Function(Function::Timer);
    assert_eq!(Page::HOME.after(timer, &none), Page::HOME);
    assert!(!LIST.shows(Button::Function(Function::Map), &one()));
}

/// [3: SYS-057, SYS-058]
#[test]
fn back_leads_one_screen_up_and_home_to_the_first() {
    let messages = one();
    let [home, utilities, timer] = [Screen::Home, Screen::Utilities, Screen::Timer].map(Page::Of);
    for (page, back) in [(timer, utilities), (utilities, home), (home, home)] {
        assert_eq!(page.after(Button::Back, &messages), back);
        assert_eq!(page.after(Button::Home, &messages), home);
        // The messages lead back to where they were opened, also when their button is touched twice.
        let list = page.after(Button::Message, &messages);
        assert_eq!(list.after(Button::Back, &messages), page);
        let again = list.after(Button::Message, &messages);
        assert_eq!(again.after(Button::Back, &messages), page);
        assert_eq!(list.after(Button::Home, &messages), home);
    }
    assert_eq!(bar(home, &Messages::default()), []);
    let both = [Button::Back, Button::Home];
    assert_eq!(bar(timer, &Messages::default()), both);
}

#[test]
fn a_touch_does_what_its_button_says_and_only_where_that_is() {
    let (mut messages, mut timer) = (one(), Timer::default());
    let mut page = Page::HOME;
    // The timer has its buttons on its own screen only.
    for button in Button::TIMER {
        page.touch(button, &mut messages, &mut timer);
    }
    assert_eq!((page, &timer), (Page::HOME, &Timer::default()));
    for function in [Function::Utilities, Function::Timer] {
        page.touch(Button::Function(function), &mut messages, &mut timer);
    }
    assert_eq!(page, Page::Of(Screen::Timer));
    page.touch(Button::Run, &mut messages, &mut timer);
    page.touch(Button::Count(Counts::Down), &mut messages, &mut timer);
    let face = timer.face();
    assert_eq!((face.runs, face.counts), (true, Counts::Down));
    page.touch(Button::Reset, &mut messages, &mut timer);
    assert!(!timer.face().runs);
    // Only the button of the messages has them seen.
    assert!(messages.list().all(|told| told.is_new));
    page.touch(Button::Message, &mut messages, &mut timer);
    assert!(messages.list().all(|told| !told.is_new));
    assert_eq!(page.title(Display::MultiFunction), "Notifications");
}
