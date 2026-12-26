// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

use core::time::Duration;
use std::vec::Vec;

use avionics_base::readings::Reading;
use avionics_base::transponder::Code;

use super::*;
use crate::messages::Health;
use crate::reading::State;
use crate::screens::Display;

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
    let works = (&mut Messages::default(), &mut Timer::default());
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
            assert!(on(page, &none).is_there(button));
            assert_eq!(
                on(page, &none).has(button),
                function == live,
                "{function:?}"
            );
            let next = if function == live { Page::Of(to) } else { page };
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
    for (page, back) in [(timer, utilities), (utilities, home), (home, home)] {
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
        let asks = controller.touch(button, NOW, (&mut messages, &mut timer));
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

/// A controller whose transponder has the code 4521 and this mode.
fn with(mode: Mode, page: Page) -> Controller {
    let mut controller = on(page, &one());
    let transponder = &mut controller.communication.transponder;
    transponder.code = Reading::told(Code::new(0o4521).unwrap());
    transponder.mode = Reading::told(mode);
    controller
}

fn touch(controller: &mut Controller, button: Button) -> Option<Squawk> {
    let works = (&mut one(), &mut Timer::default());
    controller.touch(button, NOW, works)
}

fn code(entry: CodeEntry) -> Page {
    let over = Before::Screen(Screen::Home);
    Page::Code { entry, over }
}

const FIRST: Squawk = Squawk::nothing(Unit {
    kind: UnitKind::Transponder,
    number: 1,
});

/// [3: SYS-058, SYS-323]
#[test]
fn the_bar_opens_both_screens_of_the_transponder_from_everywhere() {
    let timer = Page::Of(Screen::Timer);
    let modes = Page::Transponder {
        over: Screen::Timer,
    };
    let mut controller = with(Mode::On, timer);
    assert_eq!(touch(&mut controller, Button::Transponder), None);
    assert_eq!(
        (controller.page, controller.title()),
        (modes, "Transponder")
    );
    // Over that the keypad and the messages, each in the place of the other.
    for button in [Button::Code, Button::Message, Button::Code] {
        assert_eq!(touch(&mut controller, button), None);
    }
    assert_eq!(controller.title(), "Transponder 1");
    controller.communication.transponder_number = 2;
    assert_eq!(controller.title(), "Transponder 2");
    for page in [modes, timer, Page::Of(Screen::Utilities), Page::HOME] {
        assert_eq!(touch(&mut controller, Button::Back), None);
        assert_eq!(controller.page, page);
    }
    // A flight display's controller has the traffic map there.
    controller.works_on = Display::LeftFlight;
    for button in [Button::Transponder, Button::Code] {
        assert_eq!(touch(&mut controller, button), None);
        assert_eq!(controller.page, Page::HOME);
    }
}

/// [3: SYS-324, SYS-325]
#[test]
fn a_mode_is_asked_of_the_transponder_in_use() {
    let modes = Page::Transponder { over: Screen::Home };
    let mut controller = with(Mode::Standby, modes);
    controller.communication.transponder_number = 2;
    for button in Button::MODES {
        let Button::Choose(mode) = button else {
            continue;
        };
        let asked = touch(&mut controller, button).unwrap();
        assert_eq!(
            (asked.mode, asked.code, asked.ident),
            (Some(mode), None, false)
        );
        assert_eq!(asked.transponder.number, 2);
        // The screen stays, and shows what the transponder says of itself.
        assert_eq!(controller.page, modes);
    }
    // One that says nothing is asked nothing.
    let mut silent = on(modes, &one());
    assert_eq!(touch(&mut silent, Button::Choose(Mode::On)), None);
    assert_eq!(touch(&mut controller, Button::Digit(1)), None);
}

/// [3: SYS-072, SYS-172, SYS-327, SYS-330]
#[test]
fn a_code_is_asked_for_only_when_it_is_whole() {
    let mut controller = with(Mode::Altitude, code(CodeEntry::Present));
    for digit in [0, 6, 1, 7] {
        assert!(digit == 0 || !controller.has(Button::Enter));
        assert_eq!(touch(&mut controller, Button::Digit(digit)), None);
    }
    let code_asked = Code::new(0o0617);
    assert_eq!(
        touch(&mut controller, Button::Enter),
        Some(Squawk {
            code: code_asked,
            ..FIRST
        })
    );
    assert_eq!(controller.page, Page::HOME);
    // 'Back' and 'Home' give a whole code up, and it is not there when the keypad is opened again.
    for leave in [Button::Back, Button::Home] {
        assert_eq!(touch(&mut controller, Button::Code), None);
        assert_eq!(controller.page, code(CodeEntry::Present));
        for digit in 1..=4 {
            assert_eq!(touch(&mut controller, Button::Digit(digit)), None);
        }
        // Its own button in the bar does not disturb it.
        let entered = controller.page;
        assert_ne!(entered, code(CodeEntry::Present));
        assert_eq!(touch(&mut controller, Button::Code), None);
        assert_eq!(controller.page, entered);
        assert!(controller.has(Button::Enter));
        assert_eq!(touch(&mut controller, leave), None);
        assert_eq!(controller.page, Page::HOME);
    }
    // 'Enter' without an entry only leads back.
    assert_eq!(touch(&mut controller, Button::Code), None);
    assert_eq!(touch(&mut controller, Button::Enter), None);
    assert_eq!(controller.page, Page::HOME);
    assert!(!with(Mode::On, code(CodeEntry::Present)).is_there(Button::Digit(8)));
}

/// [3: SYS-176]
#[test]
fn a_whole_code_counts_by_itself_after_a_second_and_a_half() {
    let mut controller = with(Mode::Altitude, code(CodeEntry::Present));
    let at = |millis| NOW.after(Duration::from_millis(millis));
    for digit in 1..=4 {
        assert_eq!(controller.step(at(10_000)), None);
        assert_eq!(touch(&mut controller, Button::Digit(digit)), None);
    }
    assert_eq!(controller.step(at(1_499)), None);
    let mut given_up = controller;
    assert_eq!(touch(&mut given_up, Button::Backspace), None);
    assert_eq!(given_up.step(at(1_500)), None);
    let mut failed = controller;
    failed.communication.transponder.code = Reading::no_data();
    assert_eq!(failed.step(at(1_500)), None);
    let asked = controller.step(at(1_500)).unwrap();
    assert_eq!(asked.code, Code::new(0o1234));
    assert_eq!(controller.page, Page::HOME);
    // Once only.
    assert_eq!(controller.step(at(3_000)), None);
}

/// [3: SYS-328]
#[test]
fn the_code_for_visual_rules_waits_for_enter() {
    let mut controller = with(Mode::Altitude, code(CodeEntry::Present));
    assert_eq!(touch(&mut controller, Button::Visual), None);
    let late = NOW.after(Duration::from_secs(60));
    assert_eq!(controller.step(late), None);
    let asked = touch(&mut controller, Button::Enter).unwrap();
    assert_eq!(asked.code, Some(Code::VISUAL));
}

/// [3: SYS-329]
#[test]
fn it_identifies_unless_it_is_in_standby() {
    for (mode, works) in [
        (Mode::Altitude, true),
        (Mode::On, true),
        (Mode::Standby, false),
    ] {
        let mut controller = with(mode, code(CodeEntry::Present));
        let asked = touch(&mut controller, Button::Identify);
        assert_eq!(
            asked,
            works.then_some(Squawk {
                ident: true,
                ..FIRST
            })
        );
        assert_eq!(controller.page, code(CodeEntry::Present));
    }
    // One that has gone into standby by itself does not either.
    let mut controller = with(Mode::On, code(CodeEntry::Present));
    controller.communication.transponder.working = Reading::told(Working::Standby);
    assert!(!controller.has(Button::Identify));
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
