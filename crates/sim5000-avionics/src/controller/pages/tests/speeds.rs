// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! 'PERF', 'Speed Bugs' and the keypad for one of the speeds.

use super::*;

const TAKEOFF: Page = Page::Of(Screen::SpeedBugs(Phase::Takeoff));
const LANDING: Page = Page::Of(Screen::SpeedBugs(Phase::Landing));

/// Touches `buttons` on a controller that shows `page`, and gives it with what it was told after each.
fn work(page: Page, bugs: &mut SpeedBugs, buttons: &[Button]) -> Controller {
    let mut controller = Controller {
        speed_bugs: *bugs,
        ..on(page, &one())
    };
    for button in buttons {
        let works = Works {
            messages: &mut one(),
            timer: &mut Timer::default(),
            minimums: &mut Minimums::default(),
            speed_bugs: bugs,
            panes: None,
        };
        assert_eq!(controller.touch(*button, NOW, works), None);
        controller.speed_bugs = *bugs;
    }
    controller
}

/// The buttons that give `speed` a value.
fn give(speed: Speed, digits: &[u8]) -> Vec<Button> {
    let digits = digits.iter().copied().map(Button::Digit);
    let all = [Button::Speed(speed)].into_iter().chain(digits);
    all.chain([Button::Enter]).collect()
}

/// Both landing speeds with a value and no bug on.
fn landing() -> SpeedBugs {
    let mut bugs = SpeedBugs::default();
    assert!(bugs.set(Speed::Reference, 109) && bugs.set(Speed::Approach, 119));
    bugs
}

/// [3: PFD-032, SYS-115, SYS-339]
#[test]
fn the_way_leads_over_perf_to_the_tab_for_where_the_aircraft_is() {
    let way = [Function::Performance, Function::Of(Calculation::SpeedBugs)].map(Button::Function);
    for (on_ground, page) in [
        (Some(true), TAKEOFF),
        (Some(false), LANDING),
        (None, TAKEOFF),
    ] {
        let mut controller = Controller {
            on_ground,
            ..on(Page::Of(Screen::Home), &one())
        };
        for button in way {
            assert!(controller.has(button), "{button:?}");
            let works = Works {
                messages: &mut one(),
                timer: &mut Timer::default(),
                minimums: &mut Minimums::default(),
                speed_bugs: &mut SpeedBugs::default(),
                panes: None,
            };
            assert_eq!(controller.touch(button, NOW, works), None);
        }
        assert_eq!((controller.page, controller.title()), (page, "Speed Bugs"));
    }
    let mut bugs = SpeedBugs::default();
    let other = work(TAKEOFF, &mut bugs, &[Button::Tab(Phase::Landing)]);
    assert_eq!(other.page, LANDING);
    let perf = work(LANDING, &mut bugs, &[Button::Back]);
    assert_eq!(
        (perf.page, perf.title()),
        (Page::Of(Screen::Performance), "PERF")
    );
    let home = work(perf.page, &mut bugs, &[Button::Back]);
    assert_eq!(home.page, Page::Of(Screen::Home));
}

/// [3: PFD-034, PFD-164, SYS-339]
#[test]
fn a_speed_counts_after_enter_and_its_bug_stays_off() {
    let mut bugs = SpeedBugs::default();
    let open = work(LANDING, &mut bugs, &[Button::Speed(Speed::Reference)]);
    assert_eq!(open.title(), "Vref");
    let typed = work(open.page, &mut bugs, &[Button::Digit(9), Button::Digit(8)]);
    assert!(typed.page.has_entry());
    assert_eq!(bugs, SpeedBugs::default());
    for leave in [Button::Back, Button::Home] {
        work(typed.page, &mut bugs, &[leave]);
        assert_eq!(bugs, SpeedBugs::default());
    }
    let after = work(typed.page, &mut bugs, &[Button::Enter]);
    assert_eq!(after.page, LANDING);
    assert_eq!(bugs.value(Speed::Reference), Some(98));
    assert!(!bugs.is_on(Speed::Reference));
    // 'Enter' without digits leaves what is there.
    let same = work(LANDING, &mut bugs, &give(Speed::Reference, &[]));
    assert_eq!(
        (same.page, bugs.value(Speed::Reference)),
        (LANDING, Some(98))
    );
    let last = [Button::Digit(9), Button::Digit(8), Button::Backspace];
    let fewer = work(open.page, &mut bugs, &last).page;
    let entry = NumberEntry::Typed(Some(9));
    assert_eq!(
        fewer,
        Page::Speed {
            speed: Speed::Reference,
            entry
        }
    );
}

/// [3: SYS-339]
#[test]
fn zero_is_no_speed_and_a_fourth_digit_does_nothing() {
    let mut bugs = SpeedBugs::default();
    for (digits, has) in [(&[0][..], false), (&[0, 0, 1], true), (&[9, 9, 9], true)] {
        let mut buttons = give(Speed::Decision, digits);
        buttons.pop();
        let typed = work(TAKEOFF, &mut bugs, &buttons);
        assert_eq!(typed.has(Button::Enter), has, "{digits:?}");
        assert!(typed.is_there(Button::Enter));
    }
    work(TAKEOFF, &mut bugs, &give(Speed::Decision, &[1, 2, 3, 4]));
    assert_eq!(bugs.value(Speed::Decision), Some(123));
}

/// [3: PFD-033, SYS-338]
#[test]
fn a_bug_can_be_put_on_only_with_a_value() {
    let mut bugs = SpeedBugs::default();
    assert!(bugs.set(Speed::Reference, 109));
    let screen = work(LANDING, &mut bugs, &[]);
    let [there, empty] = [Speed::Reference, Speed::Approach].map(Button::Switch);
    assert_eq!([there, empty].map(|one| screen.has(one)), [true, false]);
    // The other tab's are not there at all.
    assert!(!screen.is_there(Button::Switch(Speed::Decision)));
    assert!(!screen.is_there(Button::Speed(Speed::Decision)));
    work(LANDING, &mut bugs, &[there, empty]);
    assert!(bugs.is_on(Speed::Reference) && !bugs.is_on(Speed::Approach));
    work(LANDING, &mut bugs, &[there]);
    assert!(!bugs.is_on(Speed::Reference));
}

/// [3: SYS-339]
#[test]
fn the_value_of_the_speed_en_route_cannot_be_entered() {
    let screen = work(TAKEOFF, &mut SpeedBugs::default(), &[]);
    let can = |speed: &Speed| screen.has(Button::Speed(*speed));
    let all: Vec<bool> = Phase::Takeoff.speeds().iter().map(can).collect();
    assert_eq!(all, [true, true, true, false]);
}

/// [3: PFD-036, SYS-339]
#[test]
fn all_of_the_open_tab_and_the_defaults() {
    let mut bugs = landing();
    assert!(bugs.set(Speed::Decision, 100));
    let [on, off] = [true, false].map(Button::All);
    let has = |controller: &Controller| [on, off].map(|button| controller.has(button));
    assert_eq!(has(&work(LANDING, &mut bugs, &[])), [true, false]);
    let all = work(LANDING, &mut bugs, &[on]);
    assert_eq!(has(&all), [false, true]);
    let state = |bugs: &SpeedBugs| {
        [Speed::Reference, Speed::Approach, Speed::Decision].map(|speed| bugs.is_on(speed))
    };
    assert_eq!(state(&bugs), [true, true, false]);
    let one = work(LANDING, &mut bugs, &[Button::Switch(Speed::Approach)]);
    assert_eq!(has(&one), [true, true]);
    work(LANDING, &mut bugs, &[off]);
    assert_eq!(state(&bugs), [false; 3]);
    work(LANDING, &mut bugs, &[on]);
    // From the other tab too.
    let after = work(TAKEOFF, &mut bugs, &[Button::Restore]);
    assert_eq!(after.page, TAKEOFF);
    for speed in [Speed::Reference, Speed::Approach, Speed::Decision] {
        assert_eq!((bugs.value(speed), bugs.is_on(speed)), (None, false));
    }
}

#[test]
fn what_is_opened_over_the_keypad_leads_back_to_its_tab() {
    let mut bugs = SpeedBugs::default();
    let keypad = work(LANDING, &mut bugs, &[Button::Speed(Speed::Approach)]).page;
    for page in [LANDING, keypad] {
        for open in [Button::Message, Button::Transponder, Button::Code] {
            let opened = work(page, &mut bugs, &[open]);
            assert_ne!(opened.page, page);
            let back = work(opened.page, &mut bugs, &[Button::Back]);
            assert_eq!(back.page, LANDING);
        }
    }
}
