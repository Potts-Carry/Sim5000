// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! 'Map Settings' and what is up on the map.

use super::*;
use crate::map::Orientation;

const HOME: Button = Button::Function(Function::Map);
const SETTINGS: Page = Page::Of(Screen::MapSettings);

/// Touches `buttons` on `page` of a controller that has this map, or none.
fn work(page: Page, mut map: Option<&mut Map>, buttons: &[Button]) -> Controller {
    let none = Messages::default();
    let mut controller = on(page, &none);
    for button in buttons {
        controller.map = map.as_deref().map(|map| map.orientation);
        let works = Works {
            messages: &mut Messages::default(),
            timer: &mut Timer::default(),
            minimums: &mut Minimums::default(),
            speed_bugs: &mut SpeedBugs::default(),
            map: map.as_deref_mut(),
        };
        assert_eq!(controller.touch(*button, NOW, works), None);
    }
    controller
}

/// [3: MAP-013]
#[test]
fn the_button_of_the_map_that_is_shown_leads_to_its_settings() {
    let mut map = Map::START;
    let settings = work(Page::HOME, Some(&mut map), &[HOME]);
    assert_eq!(settings.page, SETTINGS);
    assert_eq!(settings.title(), "Map Settings");
    assert_eq!(settings.label(Function::Map).join(" "), "Map Settings");
    let back = work(SETTINGS, Some(&mut map), &[Button::Back]);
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
    let mut map = Map::START;
    let window = work(SETTINGS, Some(&mut map), &[Button::Orientation]);
    assert_eq!(window.page, Page::Orientation);
    assert_eq!(window.title(), "Map Orientation");
    for orientation in Orientation::ALL.into_iter().rev() {
        let choose = [Button::Orientation, Button::Align(orientation)];
        let chosen = work(SETTINGS, Some(&mut map), &choose);
        assert_eq!((chosen.page, map.orientation), (SETTINGS, orientation));
    }
    // 'Back' chooses nothing, and the buttons of the window are nowhere else.
    let north = Button::Align(Orientation::North);
    let back = work(Page::Orientation, Some(&mut map), &[Button::Back, north]);
    assert_eq!(
        (back.page, map.orientation),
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
