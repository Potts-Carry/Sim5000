// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The screens of the transponder.

use super::*;

/// A controller whose transponder has the code 4521 and this mode.
fn with(mode: Mode, page: Page) -> Controller {
    let mut controller = on(page, &one());
    let transponder = &mut controller.communication.transponder;
    transponder.code = Reading::told(Code::new(0o4521).unwrap());
    transponder.mode = Reading::told(mode);
    controller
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
    let asked = controller.step(at(1_500)).unwrap();
    assert_eq!(asked.code, Code::new(0o1234));
    assert_eq!(controller.page, Page::HOME);
    // Once only.
    assert_eq!(controller.step(at(3_000)), None);
}

/// [3: SYS-335]
#[test]
fn a_whole_code_that_could_not_be_asked_waits_for_enter() {
    let at = |millis| NOW.after(Duration::from_millis(millis));
    let mut typed = with(Mode::Altitude, code(CodeEntry::Present));
    for digit in 1..=4 {
        assert_eq!(touch(&mut typed, Button::Digit(digit)), None);
    }
    let silent = |controller: &mut Controller| {
        core::mem::replace(
            &mut controller.communication.transponder.code,
            Reading::no_data(),
        )
    };
    let mut controller = typed;
    let said = silent(&mut controller);
    assert_eq!(controller.step(at(1_500)), None);
    controller.communication.transponder.code = said;
    for millis in [1_520, 60_000] {
        assert_eq!(controller.step(at(millis)), None);
    }
    assert!(controller.page.has_entry(), "the digits stay");
    let asked = touch(&mut controller, Button::Enter).unwrap();
    assert_eq!(asked.code, Code::new(0o1234));
    // One that speaks again in time is asked as always.
    let mut controller = typed;
    let said = silent(&mut controller);
    assert_eq!(controller.step(at(1_000)), None);
    controller.communication.transponder.code = said;
    assert!(controller.step(at(1_500)).is_some());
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
