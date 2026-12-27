// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

use core::time::Duration;
use std::vec::Vec;

use avionics_base::readings::Reading;
use avionics_base::transponder::Code;

use super::*;
use crate::controller::Before;
use crate::messages::Health;
use crate::minimums::Source;
use crate::reading::State;
use crate::screens::Display;
use crate::timer::Counts;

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

const NOW: Time = Time::START;

/// A controller of the multi-function display.
fn on(page: Page, messages: &Messages) -> Controller {
    Controller {
        page,
        messages: *messages,
        ..Controller::new(Display::MultiFunction)
    }
}

fn after(page: Page, button: Button, messages: &Messages) -> Page {
    let mut controller = on(page, messages);
    let works = Works {
        messages: &mut Messages::default(),
        timer: &mut Timer::default(),
        minimums: &mut Minimums::default(),
        speed_bugs: &mut SpeedBugs::default(),
        panes: None,
    };
    assert_eq!(controller.touch(button, NOW, works), None);
    controller.page
}

fn bar(page: Page, messages: &Messages) -> Vec<Button> {
    let mut all = Vec::from(BAR);
    all.retain(|button| on(page, messages).has(*button));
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
    let over = Before::Screen(Screen::Home);
    Page::Messages { above, over }
}

/// [3: SYS-063, SYS-065]
#[test]
fn a_message_brings_its_button_into_the_bar() {
    let none = Messages::default();
    assert_eq!(bar(Page::HOME, &none), []);
    assert_eq!(after(Page::HOME, Button::Message, &none), Page::HOME);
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
    let list = after(Page::HOME, Button::Message, &one());
    assert_eq!(list, LIST);
    for display in Display::ALL {
        let title = |page| {
            let works_on = display;
            let controller = on(page, &one());
            Controller {
                works_on,
                ..controller
            }
            .title()
        };
        assert_eq!(title(list), "Notifications");
        assert_eq!(title(Page::HOME), crate::controller::home(display));
    }
    assert_eq!(after(list, Button::Back, &one()), Page::HOME);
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
                .all(|button| on(list(above), &messages).is_there(*button))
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
        page = after(page, button, &messages);
        assert_eq!(page, list(above), "{button:?}");
    }
    // A touch of its button shows the newest again.
    let page = after(page, Button::Down, &messages);
    assert_eq!(after(page, Button::Message, &messages), LIST);
    // Four have room.
    assert_eq!(after(LIST, Button::Down, &one()), LIST);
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
        &["Minimums", "Trip Stats", "Timer", "Scheduled Messages"],
        &["GPS Status", "Initialization", "Documents"],
        &["Screen Cleaning", "Crew Profile", "Setup"],
    ];
    assert_eq!(labels(Screen::Utilities), utilities);
    let performance: [&[&str]; 2] = [
        &["Weight and Fuel", "Takeoff Data", "Active PERF"],
        &["Landing Data", "Speed Bugs", "Flap Speeds"],
    ];
    assert_eq!(labels(Screen::Performance), performance);
}

/// [3: SYS-085, SYS-113, SYS-128]
#[test]
fn only_a_function_with_a_screen_does_something() {
    let none = Messages::default();
    let of_utilities = [
        (Function::Timer, Screen::Timer),
        (Function::Minimums, Screen::Minimums),
    ];
    for (screen, live) in [
        (
            Screen::Home,
            &[
                (Function::Utilities, Screen::Utilities),
                (Function::Performance, Screen::Performance),
            ][..],
        ),
        (Screen::Utilities, &of_utilities),
        (
            Screen::Performance,
            &[(
                Function::Of(Calculation::SpeedBugs),
                Screen::SpeedBugs(Phase::Takeoff),
            )],
        ),
    ] {
        let page = Page::Of(screen);
        for function in functions(screen) {
            let button = Button::Function(function);
            assert!(on(page, &none).is_there(button));
            let opens = live.iter().find(|(one, _)| *one == function);
            let has = on(page, &none).has(button);
            assert_eq!(has, opens.is_some(), "{function:?}");
            let next = opens.map_or(page, |(_, to)| Page::Of(*to));
            assert_eq!(after(page, button, &none), next, "{function:?}");
        }
    }
    // A button of another screen is not there.
    let timer = Button::Function(Function::Timer);
    assert_eq!(after(Page::HOME, timer, &none), Page::HOME);
    assert!(!on(LIST, &one()).is_there(Button::Function(Function::Map)));
}

/// [3: SYS-057, SYS-058]
#[test]
fn back_leads_one_screen_up_and_home_to_the_first() {
    let messages = one();
    let [home, utilities, timer] = [Screen::Home, Screen::Utilities, Screen::Timer].map(Page::Of);
    let minimums = Page::Of(Screen::Minimums);
    for (page, back) in [
        (timer, utilities),
        (minimums, utilities),
        (utilities, home),
        (home, home),
    ] {
        assert_eq!(after(page, Button::Back, &messages), back);
        assert_eq!(after(page, Button::Home, &messages), home);
        // The messages lead back to where they were opened, also when their button is touched twice.
        let list = after(page, Button::Message, &messages);
        assert_eq!(after(list, Button::Back, &messages), page);
        let again = after(list, Button::Message, &messages);
        assert_eq!(after(again, Button::Back, &messages), page);
        assert_eq!(after(list, Button::Home, &messages), home);
    }
    assert_eq!(bar(home, &Messages::default()), []);
    let both = [Button::Back, Button::Home];
    assert_eq!(bar(timer, &Messages::default()), both);
}

#[test]
fn a_touch_does_what_its_button_says_and_only_where_that_is() {
    let (mut messages, mut timer) = (one(), Timer::default());
    let mut controller = on(Page::HOME, &messages);
    let mut touch = |controller: &mut Controller, button| {
        let works = Works {
            messages: &mut messages,
            timer: &mut timer,
            minimums: &mut Minimums::default(),
            speed_bugs: &mut SpeedBugs::default(),
            panes: None,
        };
        let asks = controller.touch(button, NOW, works);
        assert_eq!(asks, None);
        controller.messages = messages;
        controller.timer = timer.face();
    };
    // The timer has its buttons on its own screen only.
    for button in Button::TIMER {
        touch(&mut controller, button);
    }
    assert_eq!(controller, on(Page::HOME, &one()));
    for function in [Function::Utilities, Function::Timer] {
        touch(&mut controller, Button::Function(function));
    }
    assert_eq!(controller.page, Page::Of(Screen::Timer));
    // The time is given on a keypad, and 'Enter' leads back.
    touch(&mut controller, Button::Time);
    for digit in [9, 0] {
        touch(&mut controller, Button::Digit(digit));
    }
    assert_eq!(
        (controller.has(Button::Enter), controller.timer.seconds),
        (false, 0)
    );
    touch(&mut controller, Button::Enter);
    assert_ne!(controller.page, Page::Of(Screen::Timer));
    touch(&mut controller, Button::Backspace);
    touch(&mut controller, Button::Enter);
    assert_eq!(controller.page, Page::Of(Screen::Timer));
    assert_eq!(controller.timer.seconds, 9);
    // 'Back' and 'Enter' without an entry leave it as it is.
    for (digits, leave) in [(1, Button::Back), (0, Button::Enter)] {
        touch(&mut controller, Button::Time);
        assert!(!controller.page.has_entry());
        for _ in 0..digits {
            touch(&mut controller, Button::Digit(4));
            assert!(controller.page.has_entry());
        }
        touch(&mut controller, leave);
        assert_eq!(controller.page, Page::Of(Screen::Timer));
        assert_eq!(controller.timer.seconds, 9);
    }
    touch(&mut controller, Button::Run);
    touch(&mut controller, Button::Count(Counts::Down));
    let face = controller.timer;
    assert_eq!((face.runs, face.counts), (true, Counts::Down));
    touch(&mut controller, Button::Reset);
    assert!(!controller.timer.runs);
    // Only the button of the messages has them seen.
    assert!(controller.messages.list().all(|told| told.is_new));
    touch(&mut controller, Button::Message);
    assert!(controller.messages.list().all(|told| !told.is_new));
    assert_eq!(controller.title(), "Notifications");
}

fn touch(controller: &mut Controller, button: Button) -> Option<Squawk> {
    let works = Works {
        messages: &mut one(),
        timer: &mut Timer::default(),
        minimums: &mut Minimums::default(),
        speed_bugs: &mut SpeedBugs::default(),
        panes: None,
    };
    controller.touch(button, NOW, works)
}

/// [3: SYS-333]
#[test]
fn the_keypad_of_the_time_needs_no_transponder_and_has_none_of_its_buttons() {
    let page = Page::Time {
        entry: TimeEntry::Present,
    };
    let mut controller = on(page, &one());
    assert_eq!(controller.title(), "Timer");
    assert!((0..=9).all(|digit| controller.has(Button::Digit(digit))));
    assert!(!controller.has(Button::Digit(10)));
    for button in [Button::Visual, Button::Identify, Button::Run] {
        assert!(!controller.is_there(button));
    }
    // What is opened from here leads back to the timer.
    assert_eq!(touch(&mut controller, Button::Message), None);
    assert_eq!(touch(&mut controller, Button::Back), None);
    assert_eq!(controller.page, Page::Of(Screen::Timer));
}

mod map;
mod minimums;
mod speeds;
mod transponder;

/// [3: SYS-099, SYS-179, SYS-341]
#[test]
fn the_right_knobs_do_what_the_keypad_does_and_nothing_without_one() {
    let messages = Messages::default();
    let digits = [(Knob::Small, 2), (Knob::Large, 1), (Knob::Small, 6)];
    let turned = |page| {
        let mut controller = on(page, &messages);
        for (knob, clicks) in digits {
            controller.turn(knob, clicks);
        }
        controller
    };
    let mut timer = Timer::default();
    let mut minimums = Minimums::default();
    let mut speed_bugs = SpeedBugs::default();
    let speed = Speed::Rotation;
    let entry = NumberEntry::Present;
    let time = TimeEntry::Present;
    for (page, back) in [
        (Page::Of(Screen::Minimums), Page::Of(Screen::Utilities)),
        (
            Page::Speed { speed, entry },
            Page::Of(Screen::SpeedBugs(speed.phase())),
        ),
        (Page::Time { entry: time }, Page::Of(Screen::Timer)),
    ] {
        let mut controller = turned(page);
        assert!(controller.page.has_entry(), "{page:?}");
        let works = Works {
            messages: &mut Messages::default(),
            timer: &mut timer,
            minimums: &mut minimums,
            speed_bugs: &mut speed_bugs,
            panes: None,
        };
        assert_eq!(controller.touch(Button::Enter, NOW, works), None);
        assert_eq!(controller.page, back);
    }
    assert_eq!(minimums.feet(), 15);
    assert_eq!(speed_bugs.value(speed), Some(15));
    assert_eq!(timer.face().seconds, 26 * 3_600);
    // Neither a page without a keypad nor the code of a transponder that tells nothing.
    let over = Before::Screen(Screen::Home);
    let entry = CodeEntry::Present;
    for page in [Page::HOME, LIST, WINDOW, Page::Code { entry, over }] {
        assert_eq!(turned(page).page, page);
    }
}

const WINDOW: Page = Page::Source {
    entry: NumberEntry::Present,
};

/// [3: SYS-337, SYS-341]
#[test]
fn a_minimum_of_the_knobs_that_is_too_high_cannot_be_taken() {
    let mut controller = on(Page::Of(Screen::Minimums), &Messages::default());
    for clicks in [2, 8, 1, 1] {
        controller.turn(Knob::Small, clicks);
        controller.turn(Knob::Large, 1);
    }
    assert!(controller.has(Button::Enter), "1700 ft");
    controller.turn(Knob::Small, 1);
    assert!(!controller.has(Button::Enter), "17000 ft");
}

/// [3: SYS-341, SYS-342]
#[test]
fn the_large_knob_begins_with_what_the_field_shows() {
    let mut controller = on(Page::HOME, &Messages::default());
    controller.communication.transponder.code = Reading::told(Code::VISUAL);
    controller.timer.seconds = 90;
    assert!(controller.minimums.set(340));
    assert!(controller.speed_bugs.set(Speed::Rotation, 113));
    let begun = |page| {
        let mut controller = Controller { page, ..controller };
        controller.turn(Knob::Large, 1);
        controller.page
    };
    let over = Before::Screen(Screen::Home);
    let entry = CodeEntry::Present;
    let Page::Code { entry, .. } = begun(Page::Code { entry, over }) else {
        panic!("it stays the keypad");
    };
    assert_eq!(entry.code(), Some(Code::VISUAL));
    let entry = TimeEntry::Present;
    let Page::Time { entry } = begun(Page::Time { entry }) else {
        panic!("it stays the keypad");
    };
    assert_eq!(entry.seconds(), Some(90));
    let (speed, entry) = (Speed::Rotation, NumberEntry::Present);
    let Page::Speed { entry, .. } = begun(Page::Speed { speed, entry }) else {
        panic!("it stays the keypad");
    };
    assert_eq!(entry.number(), Some(113));
    let minimums = begun(Page::Of(Screen::Minimums));
    let entry = minimums.minimums_entry().unwrap();
    assert_eq!((entry.number(), minimums.has_entry()), (Some(340), true));
}
