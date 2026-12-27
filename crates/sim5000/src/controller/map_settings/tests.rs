// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use sim5000_avionics::controller::{Function, Page, Screen};
use sim5000_avionics::panes::Layout;
use sim5000_avionics::screens::Display;

use super::super::keypad::DARK;
use super::super::{ControllerScreen, is_in};
use super::*;
use crate::seen::{Seen, of, texts};

const SETTINGS: Page = Page::Of(Screen::MapSettings);

fn controller(page: Page, map: Option<Orientation>) -> Controller {
    Controller {
        page,
        map,
        ..Controller::new(Display::MultiFunction)
    }
}

fn shown(controller: &Controller) -> Vec<Seen> {
    of(&ControllerScreen::new().unwrap().frame(controller).unwrap())
}

/// What stands inside `place` in this colour, from above.
fn read(seen: &[Seen], place: Rect, colour: sim_glass::Rgba8) -> Vec<String> {
    let mut all = texts(seen, colour);
    all.retain(|(_, at)| is_in(place, *at));
    all.sort_by(|(_, a), (_, b)| a[1].total_cmp(&b[1]));
    all.into_iter().map(|(text, _)| text).collect()
}

/// [3: MAP-014, SYS-085]
#[test]
fn the_screen_says_what_is_up_and_the_rest_is_subdued() {
    for (orientation, name) in [
        (Orientation::Heading, "Heading Up"),
        (Orientation::Track, "Track Up"),
        (Orientation::North, "North Up"),
    ] {
        let seen = shown(&controller(SETTINGS, Some(orientation)));
        assert_eq!(read(&seen, ORIENTATION, WHITE), ["Orientation"]);
        assert_eq!(read(&seen, ORIENTATION, CYAN), [name]);
    }
    let seen = shown(&controller(SETTINGS, None));
    assert_eq!(read(&seen, ORIENTATION, SUBDUED), ["Orientation"]);
    assert!(read(&seen, ORIENTATION, CYAN).is_empty());
    let tabs = Rect::new(TAB.x, TAB.y, TAB.w, PANEL.h);
    let names = ["Sensor", "Inset", "Window", "Aviation", "Land", "Other"];
    assert_eq!(read(&seen, tabs, SUBDUED), names);
    assert_eq!(read(&seen, SYNC, SUBDUED), ["Map Sync"]);
    assert_eq!(read(&seen, DETAIL, SUBDUED), ["Map Detail"]);
}

/// [3: MAP-015]
#[test]
fn the_window_has_the_chosen_one_lit() {
    for orientation in Orientation::ALL {
        let seen = shown(&controller(Page::Orientation, Some(orientation)));
        for (one, place) in choices() {
            let colour = if one == orientation { DARK } else { WHITE };
            let found = read(&seen, place, colour);
            assert!(found.contains(&name(one).to_owned()), "{one:?}: {found:?}");
        }
    }
}

/// [3: MAP-014, MAP-015]
#[test]
fn a_touch_finds_what_can_be_changed() {
    let touch = |page, place: Rect| {
        let controller = controller(page, Some(Orientation::Heading));
        let middle = place.centre();
        ControllerScreen::button_at(&controller, [middle.x, middle.y])
    };
    assert_eq!(touch(SETTINGS, ORIENTATION), Some(Button::Orientation));
    for other in [SYNC, DETAIL, TAB, PANEL] {
        assert_eq!(touch(SETTINGS, other), None);
    }
    for (orientation, place) in choices() {
        let found = touch(Page::Orientation, place);
        assert_eq!(found, Some(Button::Align(orientation)));
    }
    assert_eq!(touch(Page::Orientation, ORIENTATION), None);
}

/// [3: MAP-013, SYS-149]
#[test]
fn the_button_of_the_map_that_is_shown_has_another_name_and_edge() {
    let place = tiles::places(Screen::Home)
        .find_map(|(function, place)| (function == Function::Map).then_some(place))
        .unwrap();
    let teal = |seen: &[Seen]| seen.iter().any(|one| one.colour == tiles::SHOWN[0]);
    let seen = shown(&controller(Page::HOME, Some(Orientation::Heading)));
    assert_eq!(read(&seen, place, WHITE), ["Map", "Settings"]);
    assert!(teal(&seen));
    let seen = shown(&controller(Page::HOME, None));
    assert_eq!(read(&seen, place, SUBDUED), ["Map"]);
    assert!(!teal(&seen));
    // A touch brings it back when only the other controller has a pane.
    let mut out = controller(Page::HOME, None);
    out.layout = Some(Layout::Other);
    assert_eq!(read(&shown(&out), place, WHITE), ["Map"]);
}

/// [3: SYS-159]
#[test]
fn a_controller_that_is_shut_out_says_so_over_the_settings_only() {
    let says = |page, layout| {
        let mut controller = controller(page, None);
        controller.layout = Some(layout);
        let seen = shown(&controller);
        let all = texts(&seen, WHITE);
        let words = SHUT_OUT.map(|(said, _)| all.iter().any(|(text, _)| text == said));
        let is_film = seen.iter().any(|one| one.colour == FILM);
        assert_eq!(words, [is_film; 2]);
        is_film
    };
    assert!(says(SETTINGS, Layout::Other));
    assert!(says(Page::Orientation, Layout::Other));
    assert!(!says(SETTINGS, Layout::Full));
    assert!(!says(Page::HOME, Layout::Other));
}

/// [3: SYS-155, SYS-156, SYS-344]
#[test]
fn the_place_after_the_messages_has_the_button_for_the_other_mode() {
    for (layout, button, name) in [
        (Some(Layout::Half), Some(Button::Full), "Full"),
        (Some(Layout::Full), Some(Button::Half), "Half"),
        (Some(Layout::Other), Some(Button::Half), "Half"),
        (None, None, ""),
    ] {
        for page in [Page::HOME, SETTINGS, Page::Of(Screen::Minimums)] {
            let mut controller = controller(page, None);
            controller.layout = layout;
            let found = ControllerScreen::button_at(&controller, [290.0, 570.0]);
            assert_eq!(found, button);
            let place = Rect::new(257.0, 536.8, 66.5, 65.4);
            let names = read(&shown(&controller), place, WHITE);
            assert_eq!(names.concat(), name);
        }
    }
}
