// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::readings::Reading;
use avionics_base::time::Time;
use avionics_base::transponder::{Code, Mode};
use sim5000_avionics::controller::{Before, Knob, Page, Screen};
use sim5000_avionics::screens::Display;

use super::super::ControllerScreen;
use super::*;
use crate::seen::{Seen, areas, of, texts};

fn controller(entry: CodeEntry) -> Controller {
    let over = Before::Screen(Screen::Home);
    let mut controller = Controller {
        page: Page::Code { entry, over },
        ..Controller::new(Display::MultiFunction)
    };
    let transponder = &mut controller.communication.transponder;
    transponder.code = Reading::told(Code::new(0o4521).unwrap());
    transponder.mode = Reading::told(Mode::Altitude);
    controller
}

fn shown(controller: &Controller) -> Vec<Seen> {
    of(&ControllerScreen::new().unwrap().frame(controller).unwrap())
}

/// The words of this colour below the title, from above and from the left.
fn read(seen: &[Seen], colour: Rgba8) -> Vec<String> {
    let mut all = texts(seen, colour);
    all.retain(|(_, at)| at[1] > 146.0);
    all.sort_by(|(_, a), (_, b)| (a[1], a[0]).partial_cmp(&(b[1], b[0])).unwrap());
    all.into_iter().map(|(text, _)| text).collect()
}

fn typed(digits: &[u8]) -> CodeEntry {
    let start = CodeEntry::Present;
    (digits.iter()).fold(start, |entry, digit| entry.with(*digit, Time::START))
}

/// [3: SYS-327, SYS-328, SYS-330]
#[test]
fn the_field_shows_the_code_that_is_there_and_then_what_is_entered() {
    let seen = |entry| shown(&controller(entry));
    assert_eq!(read(&seen(CodeEntry::Present), DARK), ["4521"]);
    assert_eq!(read(&seen(CodeEntry::Visual), DARK), ["1200"]);
    let none = Vec::<String>::new();
    for count in 0..=4 {
        let entry = typed(&[0, 6, 1, 7][..count]);
        let entry = if count == 0 {
            entry.without_last()
        } else {
            entry
        };
        let seen = seen(entry);
        assert_eq!(read(&seen, DARK), none);
        let mut digits = texts(&seen, WHITE);
        digits.retain(|(_, at)| super::super::is_in(FIELD, *at));
        digits.sort_by(|(_, a), (_, b)| a[0].total_cmp(&b[0]));
        let digits: Vec<String> = digits.into_iter().map(|(text, _)| text).collect();
        assert_eq!(digits, ["0", "6", "1", "7"][..count]);
        // The place of the next one is lit as long as one is missing.
        assert_eq!(areas(&seen, LIGHT).len(), usize::from(count < 4));
    }
}

/// [3: SYS-072, SYS-327]
#[test]
fn enter_and_cancel_follow_the_entry() {
    let bar = |entry, colour| {
        let mut all = read(&shown(&controller(entry)), colour);
        all.retain(|word| ["Back", "Cancel", "Enter"].contains(&word.as_str()));
        all
    };
    let lit = |entry| bar(entry, WHITE);
    assert_eq!(lit(CodeEntry::Present), ["Enter", "Back"]);
    assert_eq!(lit(typed(&[1, 2])), ["Cancel"]);
    assert_eq!(lit(typed(&[1, 2, 3, 4])), ["Enter", "Cancel"]);
    let dark = super::super::buttons::SUBDUED;
    assert_eq!(bar(typed(&[1, 2]), dark), ["Enter"]);
}

/// [3: SYS-085, SYS-329]
#[test]
fn what_does_nothing_is_subdued() {
    let mut controller = controller(CodeEntry::Present);
    let none = Vec::<String>::new();
    assert_eq!(read(&shown(&controller), SUBDUED), none);
    controller.communication.transponder.mode = Reading::told(Mode::Standby);
    assert_eq!(read(&shown(&controller), SUBDUED), ["IDENT"]);
    controller.communication.transponder.code = Reading::no_data();
    let seen = shown(&controller);
    assert_eq!(read(&seen, SUBDUED).len(), 11);
    assert_eq!(read(&seen, DARK), none);
}

/// [3: SYS-327]
#[test]
fn a_touch_finds_every_button_and_nothing_between_them() {
    let controller = controller(CodeEntry::Present);
    let at = |at| ControllerScreen::button_at(&controller, at);
    for (digit, middle) in digits() {
        assert_eq!(at([middle.x, middle.y]), Some(Button::Digit(digit)));
        // The corner beside a round button does not belong to it.
        assert_eq!(at([middle.x + 30.0, middle.y + 30.0]), None);
    }
    for (button, place) in PLATES {
        let middle = place.centre();
        assert_eq!(at([middle.x, middle.y]), Some(button));
    }
    assert_eq!(at([425.0, 570.0]), Some(Button::Enter));
    assert_eq!(at([440.0, 30.0]), Some(Button::Transponder));
    assert_eq!(at([440.0, 100.0]), Some(Button::Code));
    let mut flight = controller;
    flight.works_on = Display::LeftFlight;
    assert_eq!(ControllerScreen::button_at(&flight, [440.0, 100.0]), None);
}

/// [3: SYS-341]
#[test]
fn the_place_that_the_knobs_change_is_lit() {
    let turned = |turns: &[(Knob, i8)]| {
        let start = CodeEntry::Present;
        let turn = |entry: CodeEntry, turn: &(Knob, i8)| entry.turned(turn.0, turn.1, None);
        shown(&controller(turns.iter().fold(start, turn)))
    };
    let two = [(Knob::Small, 3), (Knob::Large, 1), (Knob::Small, 6)];
    let seen = turned(&two);
    assert_eq!(read(&seen, DARK), ["5"]);
    assert!(read(&seen, WHITE).contains(&"2".to_owned()));
    assert_eq!(areas(&seen, LIGHT).len(), 1);
    let back = turned(&[&two[..], &[(Knob::Large, -1)]].concat());
    assert_eq!(read(&back, DARK), ["2"]);
    // An empty place is lit alone.
    let next = turned(&[&two[..], &[(Knob::Large, 1)]].concat());
    assert_eq!(read(&next, DARK), Vec::<String>::new());
    assert_eq!(areas(&next, LIGHT).len(), 1);
}
