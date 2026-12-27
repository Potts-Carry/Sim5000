// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use sim5000_avionics::controller::{Knob, Page};
use sim5000_avionics::screens::Display;
use sim5000_avionics::timer::TimerFace;

use super::super::ControllerScreen;
use super::super::is_in;
use super::*;
use crate::seen::{Seen, areas, of, texts};

fn controller(entry: TimeEntry) -> Controller {
    Controller {
        page: Page::Time { entry },
        timer: TimerFace {
            seconds: 2 * 3_600 + 5 * 60 + 7,
            ..TimerFace::default()
        },
        ..Controller::new(Display::MultiFunction)
    }
}

fn shown(controller: &Controller) -> Vec<Seen> {
    of(&ControllerScreen::new().unwrap().frame(controller).unwrap())
}

/// What stands in the field in this colour, from the left.
fn read(seen: &[Seen], colour: Rgba8) -> String {
    let mut all = texts(seen, colour);
    all.retain(|(_, at)| is_in(FIELD, *at));
    all.sort_by(|(_, a), (_, b)| a[0].total_cmp(&b[0]));
    all.into_iter().map(|(text, _)| text).collect()
}

/// [3: SYS-333]
#[test]
fn the_field_shows_the_time_that_is_there_and_then_what_is_entered() {
    let mut entry = TimeEntry::Present;
    for (digit, dark, white) in [
        (None, "02:05:07", ""),
        (Some(1), "00:00:01", ""),
        (Some(3), "00:00:3", "1"),
        (Some(0), "00:0:0", "13"),
    ] {
        entry = digit.map_or(entry, |digit| entry.with(digit));
        let seen = shown(&controller(entry));
        assert_eq!(read(&seen, DARK), dark);
        assert_eq!(read(&seen, WHITE), white);
        assert_eq!(areas(&seen, LIGHT).len(), 1);
    }
    let mut long = controller(TimeEntry::Present);
    long.timer.seconds = 360_000;
    assert_eq!(read(&shown(&long), DARK), "--:--:--");
}

/// [3: SYS-333]
#[test]
fn the_digits_stand_in_rows_of_three_and_0_below_8() {
    let controller = controller(TimeEntry::Present);
    let at = |[x, y]: [f32; 2]| ControllerScreen::button_at(&controller, [x, y]);
    for (digit, middle) in digits(FIRST) {
        assert_eq!(at([middle.x, middle.y]), Some(Button::Digit(digit)));
        let is_whole = middle.x > 80.0 && middle.y + 36.0 < 528.0;
        assert!(is_whole, "{digit}");
    }
    let place = |wanted| digits(FIRST).find(|(digit, _)| *digit == wanted).unwrap().1;
    assert_eq!(place(0).x, place(8).x);
    assert!(place(0).y > place(8).y && place(1).x < place(3).x);
    let back = BACK.centre();
    assert_eq!(at([back.x, back.y]), Some(Button::Backspace));
    assert_eq!(at([425.0, 570.0]), Some(Button::Enter));
    assert_eq!(at([100.0, 480.0]), None);
}

/// [3: SYS-072, SYS-334]
#[test]
fn a_time_that_is_none_cannot_be_taken() {
    let bar = |entry, colour| {
        let mut all = texts(&shown(&controller(entry)), colour);
        all.retain(|(_, at)| at[1] > 538.0);
        all.into_iter().map(|(text, _)| text).collect::<Vec<_>>()
    };
    let none = TimeEntry::Present.with(7).with(0);
    assert_eq!(bar(none, WHITE), ["Cancel", "Home"]);
    assert_eq!(bar(none.with(0).with(0), WHITE), ["Cancel", "Home"]);
    assert_eq!(bar(none.without_last(), WHITE), ["Cancel", "Home", "Enter"]);
    assert_eq!(bar(TimeEntry::Present, WHITE), ["Back", "Home", "Enter"]);
}

/// [3: SYS-341]
#[test]
fn the_digit_that_the_knobs_change_is_dark_on_light() {
    let entry = TimeEntry::Present.turned(Knob::Small, 2, None);
    let entry = entry
        .turned(Knob::Large, 3, None)
        .turned(Knob::Small, 7, None);
    let seen = shown(&controller(entry));
    assert_eq!(read(&seen, DARK), ":7:");
    assert_eq!(read(&seen, WHITE), "20000");
    assert_eq!(areas(&seen, LIGHT).len(), 1);
}
