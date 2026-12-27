// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! 'Minimums' and the window with its sources.

use super::*;

const SCREEN: Page = Page::Of(Screen::Minimums);

/// Touches `buttons` on a controller that shows `page`, and gives it with what it was told after each.
fn work(page: Page, set: &mut Minimums, buttons: &[Button]) -> Controller {
    let mut controller = Controller {
        minimums: *set,
        ..on(page, &one())
    };
    for button in buttons {
        let works = Works {
            messages: &mut one(),
            timer: &mut Timer::default(),
            minimums: set,
            speed_bugs: &mut SpeedBugs::default(),
            panes: None,
        };
        assert_eq!(controller.touch(*button, NOW, works), None);
        controller.minimums = *set;
    }
    controller
}

fn digits(digits: &[u8]) -> Vec<Button> {
    digits.iter().copied().map(Button::Digit).collect()
}

/// [3: PFD-116, SYS-336]
#[test]
fn an_altitude_counts_after_enter_and_not_before() {
    let mut set = Minimums::default();
    let typed = work(SCREEN, &mut set, &digits(&[1, 2, 5, 0]));
    assert_eq!((typed.title(), set.feet()), ("Minimums", 0));
    assert!(typed.page.has_entry() && typed.has(Button::Enter));
    let after = work(typed.page, &mut set, &[Button::Enter]);
    assert_eq!(
        (after.page, set.feet()),
        (Page::Of(Screen::Utilities), 1_250)
    );
    // These leave it as it is.
    for (typed, leave) in [
        (&[7][..], Button::Back),
        (&[7], Button::Home),
        (&[], Button::Enter),
    ] {
        let typed = work(SCREEN, &mut set, &digits(typed));
        work(typed.page, &mut set, &[leave]);
        assert_eq!(set.feet(), 1_250);
    }
}

/// [3: PFD-116, SYS-337]
#[test]
fn an_altitude_above_the_greatest_one_cannot_be_taken() {
    let mut set = Minimums::default();
    for (typed, has) in [
        (&[1, 6, 0, 0, 0][..], true),
        (&[1, 6, 0, 0, 1], false),
        // More than sixteen bits have room for.
        (&[6, 5, 5, 3, 7], false),
        (&[0], true),
    ] {
        let controller = work(SCREEN, &mut set, &digits(typed));
        assert_eq!(controller.has(Button::Enter), has, "{typed:?}");
        assert!(controller.is_there(Button::Enter));
    }
    let empty = work(SCREEN, &mut set, &[Button::Backspace]);
    assert!(!empty.has(Button::Enter));
    let stays = work(empty.page, &mut set, &[Button::Enter]);
    assert_eq!(stays.page, empty.page);
}

/// [3: PFD-116, PFD-117, SYS-337]
#[test]
fn a_source_counts_at_once_and_leaves_the_altitude_and_the_entry() {
    let mut set = Minimums::default();
    assert!(set.set(900));
    let typed = work(SCREEN, &mut set, &digits(&[4, 5]));
    let window = work(typed.page, &mut set, &[Button::Source]);
    assert_eq!(window.title(), "Minimums Source");
    assert!(Button::SOURCES.iter().all(|button| window.has(*button)));
    // What lies below the window cannot be worked.
    for button in [
        Button::Digit(1),
        Button::Backspace,
        Button::Source,
        Button::Enter,
    ] {
        assert!(!window.is_there(button), "{button:?}");
    }
    let back = work(window.page, &mut set, &[Button::Back]);
    assert_eq!((back.page, set.source()), (typed.page, Source::Off));
    let baro = work(window.page, &mut set, &[Button::From(Source::Baro)]);
    assert_eq!((baro.page, set.source()), (typed.page, Source::Baro));
    assert_eq!(set.feet(), 900);
    let both = [Button::Source, Button::From(Source::Off)];
    let off = work(SCREEN, &mut set, &both);
    assert_eq!(
        (off.page, set.source(), set.feet()),
        (SCREEN, Source::Off, 900)
    );
    // Nowhere else does a source do anything.
    work(SCREEN, &mut set, &[Button::From(Source::Baro)]);
    assert_eq!(set.source(), Source::Off);
}

#[test]
fn what_is_opened_over_it_leads_back_to_it() {
    let mut set = Minimums::default();
    let typed = work(SCREEN, &mut set, &digits(&[4])).page;
    let window = work(SCREEN, &mut set, &[Button::Source]).page;
    for page in [SCREEN, typed, window] {
        for open in [Button::Message, Button::Transponder, Button::Code] {
            let opened = work(page, &mut set, &[open]);
            assert_ne!(opened.page, page);
            let back = work(opened.page, &mut set, &[Button::Back]);
            assert_eq!(back.page, SCREEN);
        }
    }
}
