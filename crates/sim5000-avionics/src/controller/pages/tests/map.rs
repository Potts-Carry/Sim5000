// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! 'Map Settings', what is up on the map, and who has the panes.

use super::*;
use crate::map::{Map, Orientation};

const HOME: Button = Button::Function(Function::Map);
const SETTINGS: Page = Page::Of(Screen::MapSettings);

/// Touches `buttons` on `page` of the left controller, whose display has these panes, or no power.
fn work(page: Page, mut panes: Option<&mut Panes>, buttons: &[Button]) -> Controller {
    let none = Messages::default();
    let mut controller = on(page, &none);
    let see = |controller: &mut Controller, panes: Option<&Panes>| {
        let map = panes.and_then(|panes| panes.map(Side::Left));
        controller.map = map.map(|map| map.orientation);
        controller.layout = panes.map(|panes| panes.layout(Side::Left));
    };
    see(&mut controller, panes.as_deref());
    for button in buttons {
        let works = Works {
            messages: &mut Messages::default(),
            timer: &mut Timer::default(),
            minimums: &mut Minimums::default(),
            speed_bugs: &mut SpeedBugs::default(),
            panes: panes.as_deref_mut().map(|panes| (Side::Left, panes)),
        };
        assert_eq!(controller.touch(*button, NOW, works), None);
        see(&mut controller, panes.as_deref());
    }
    controller
}

/// The map of the left controller.
fn left(panes: &Panes) -> &Map {
    panes.map(Side::Left).unwrap()
}

/// The panes while the controller of `side` has the whole room.
fn full(side: Side) -> Panes {
    let mut panes = Panes::START;
    panes.full = Some(side);
    panes
}

/// [3: MAP-013]
#[test]
fn the_button_of_the_map_that_is_shown_leads_to_its_settings() {
    let mut panes = Panes::START;
    let settings = work(Page::HOME, Some(&mut panes), &[HOME]);
    assert_eq!(settings.page, SETTINGS);
    assert_eq!(settings.title(), "Map Settings");
    assert_eq!(settings.label(Function::Map).join(" "), "Map Settings");
    let back = work(SETTINGS, Some(&mut panes), &[Button::Back]);
    assert_eq!(back.page, Page::HOME);
    // A controller without a map has nothing to set.
    let without = work(Page::HOME, None, &[HOME]);
    assert_eq!(without.page, Page::HOME);
    assert_eq!(without.label(Function::Map), ["Map"]);
    assert!(without.is_there(HOME) && !without.has(HOME));
}

/// [3: MAP-015]
#[test]
fn the_crew_chooses_what_is_up() {
    let mut panes = Panes::START;
    let window = work(SETTINGS, Some(&mut panes), &[Button::Orientation]);
    assert_eq!(window.page, Page::Orientation);
    assert_eq!(window.title(), "Map Orientation");
    for orientation in Orientation::ALL.into_iter().rev() {
        let choose = [Button::Orientation, Button::Align(orientation)];
        let chosen = work(SETTINGS, Some(&mut panes), &choose);
        assert_eq!(
            (chosen.page, left(&panes).orientation),
            (SETTINGS, orientation)
        );
    }
    // 'Back' chooses nothing, and the buttons of the window are nowhere else.
    let north = Button::Align(Orientation::North);
    let back = work(Page::Orientation, Some(&mut panes), &[Button::Back, north]);
    assert_eq!(
        (back.page, left(&panes).orientation),
        (SETTINGS, Orientation::Heading)
    );
    // The messages lead back to the screen, not to the window.
    let list = work(Page::Orientation, None, &[]).page.stays();
    assert_eq!(list, Before::Screen(Screen::MapSettings));
}

#[test]
fn nothing_can_be_chosen_once_the_map_is_gone() {
    for (page, button) in [
        (SETTINGS, Button::Orientation),
        (Page::Orientation, Button::Align(Orientation::North)),
    ] {
        let gone = work(page, None, &[button]);
        assert_eq!(gone.page, page);
        assert!(gone.is_there(button) && !gone.has(button));
    }
}

/// The first screen, those that belong to the pane, and one with a keypad.
const PAGES: [Page; 4] = [
    Page::HOME,
    SETTINGS,
    Page::Orientation,
    Page::Of(Screen::Minimums),
];

/// [3: SYS-155, SYS-156, SYS-157, SYS-344]
#[test]
fn one_button_gives_the_whole_room_and_the_other_gives_it_back() {
    for page in PAGES {
        let mut panes = Panes::START;
        let half = work(page, Some(&mut panes), &[]);
        assert!(half.has(Button::Full) && !half.is_there(Button::Half));
        let whole = work(page, Some(&mut panes), &[Button::Full]);
        assert_eq!((panes.full, whole.page), (Some(Side::Left), page));
        assert!(whole.has(Button::Half) && !whole.is_there(Button::Full));
        assert!(!whole.is_shut_out());
        let half = work(page, Some(&mut panes), &[Button::Half]);
        assert_eq!((panes.full, half.page), (None, page));
    }
    let dark = work(Page::HOME, None, &[]);
    assert!(!dark.is_there(Button::Full) && !dark.is_there(Button::Half));
}

/// [3: SYS-156, SYS-158, SYS-162]
#[test]
fn a_controller_that_is_shut_out_can_only_end_full_mode() {
    for page in PAGES {
        let mut panes = full(Side::Right);
        let north = Button::Align(Orientation::North);
        let out = work(page, Some(&mut panes), &[Button::Full, north]);
        assert_eq!((panes, out.page), (full(Side::Right), page));
        assert!(out.is_shut_out() && out.has(Button::Half));
        work(page, Some(&mut panes), &[Button::Half]);
        assert_eq!(panes, Panes::START);
    }
}

/// [3: SYS-102, SYS-162]
#[test]
fn the_button_of_the_map_brings_it_back_and_then_leads_to_its_settings() {
    let mut panes = full(Side::Right);
    let out = work(Page::HOME, Some(&mut panes), &[]);
    assert_eq!(out.label(Function::Map), ["Map"]);
    let back = work(Page::HOME, Some(&mut panes), &[HOME]);
    assert_eq!((panes, back.page), (Panes::START, Page::HOME));
    assert_eq!(back.label(Function::Map), ["Map", "Settings"]);
    assert_eq!(work(Page::HOME, Some(&mut panes), &[HOME]).page, SETTINGS);
    // The one that has the whole room keeps it.
    let mut panes = full(Side::Left);
    let settings = work(Page::HOME, Some(&mut panes), &[HOME]);
    assert_eq!((panes.full, settings.page), (Some(Side::Left), SETTINGS));
}
