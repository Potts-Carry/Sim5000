// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo

use sim5000_avionics::controller::{NumberEntry, Page, Screen};
use sim5000_avionics::screens::Display;
use sim5000_avionics::speed_bugs::SpeedBugs;

use super::super::{ControllerScreen, is_in};
use super::*;
use crate::colours::GREEN;
use crate::seen::{Seen, Shape, areas, of, texts};

fn controller(page: Page, bugs: SpeedBugs) -> Controller {
    Controller {
        page,
        speed_bugs: bugs,
        ..Controller::new(Display::MultiFunction)
    }
}

const fn tab(phase: Phase) -> Page {
    Page::Of(Screen::SpeedBugs(phase))
}

/// VREF with a value and its bug on, VAPP with neither.
fn one() -> SpeedBugs {
    let mut bugs = SpeedBugs::default();
    assert!(bugs.set(Speed::Reference, 109));
    bugs.switch(Speed::Reference, true);
    bugs
}

fn shown(controller: &Controller) -> Vec<Seen> {
    of(&ControllerScreen::new().unwrap().frame(controller).unwrap())
}

/// What stands inside `place` in this colour, from the left.
fn read(seen: &[Seen], place: Rect, colour: Rgba8) -> String {
    let mut all = texts(seen, colour);
    all.retain(|(_, at)| is_in(place, *at));
    all.sort_by(|(_, a), (_, b)| a[0].total_cmp(&b[0]));
    all.into_iter().map(|(text, _)| text).collect()
}

/// The colours of the lines that lie on `place` as a whole.
fn edge_of(seen: &[Seen], place: Rect) -> Vec<Rgba8> {
    let wider = Rect::new(place.x - 1.0, place.y - 1.0, place.w + 2.0, place.h + 2.0);
    let lies = |one: &&Seen| match &one.shape {
        Shape::Line(points, _) => points.iter().all(|at| is_in(wider, *at)),
        _ => false,
    };
    seen.iter().filter(lies).map(|one| one.colour).collect()
}

fn at(controller: &Controller, place: Rect) -> Option<Button> {
    let middle = place.centre();
    ControllerScreen::button_at(controller, [middle.x, middle.y])
}

/// [3: PFD-033, PFD-034, SYS-338]
#[test]
fn a_value_is_cyan_with_a_pencil_and_a_missing_one_has_dashes() {
    let seen = shown(&controller(tab(Phase::Landing), one()));
    let [(_, [switch, value]), (_, [no_switch, no_value])] =
        rows(Phase::Landing).collect::<Vec<_>>()[..]
    else {
        panic!("two speeds are for the landing");
    };
    assert_eq!(read(&seen, value, CYAN), "109KT");
    assert_eq!(read(&seen, no_value, CYAN), "---");
    assert_eq!(read(&seen, switch, WHITE), "Vref");
    assert_eq!(read(&seen, no_switch, SUBDUED), "Vapp");
    let inside = |place: Rect, colour| {
        let is_inside = |area: &&Vec<[f32; 2]>| area.iter().all(|at| is_in(place, *at));
        areas(&seen, colour).iter().filter(is_inside).count()
    };
    // The bar of the bug that is on, and the sign beside the value.
    assert_eq!(
        [switch, no_switch].map(|place| inside(place, GREEN)),
        [1, 0]
    );
    let [with, without] = [value, no_value].map(|place| inside(place, WHITE));
    assert_eq!(with, without + 1, "the tip of the pencil");
}

/// [3: PFD-032, PFD-036, SYS-338, SYS-339]
#[test]
fn a_touch_finds_every_button_of_the_open_tab() {
    for phase in [Phase::Takeoff, Phase::Landing] {
        let screen = controller(tab(phase), one());
        for (button, place) in places(phase) {
            assert_eq!(at(&screen, place), Some(button));
        }
        assert_eq!(at(&screen, TARGET), None);
    }
    let landing = controller(tab(Phase::Landing), one());
    let below = Rect::new(VALUE.x, VALUE.y + 2.0 * PITCH, VALUE.w, VALUE.h);
    assert_eq!(at(&landing, below), None);
    assert_eq!(at(&landing, TAB), Some(Button::Tab(Phase::Takeoff)));
}

/// [3: SYS-338, SYS-339]
#[test]
fn the_open_tab_is_the_light_one_and_the_engine_target_is_subdued() {
    for phase in [Phase::Takeoff, Phase::Landing] {
        let seen = shown(&controller(tab(phase), one()));
        let light = areas(&seen, OPEN);
        for (one, place) in tabs() {
            let is_light = light
                .iter()
                .any(|area| area.iter().all(|at| is_in(place, *at)));
            assert_eq!(is_light, one == phase, "{one:?}");
        }
        assert!(read(&seen, TARGET, SUBDUED).contains("N1%"));
        assert_eq!(read(&seen, TARGET, WHITE), "");
        // Its edge has the colour of a button without a function, and nothing else is round it.
        let edge = edge_of(&seen, TARGET);
        assert!(!edge.is_empty() && edge.iter().all(|colour| *colour == SUBDUED));
        assert!(
            areas(&seen, WHITE)
                .iter()
                .flatten()
                .all(|at| !is_in(TARGET, *at))
        );
    }
}

/// [3: SYS-338]
#[test]
fn the_keypad_shows_the_value_and_then_what_is_entered() {
    let field = Rect::new(150.0, 166.0, 176.0, 38.0);
    let speed = Speed::Reference;
    for (bugs, entry, dark, white) in [
        (one(), NumberEntry::Present, "109KT", ""),
        (SpeedBugs::default(), NumberEntry::Present, "---KT", ""),
        (one(), NumberEntry::Typed(Some(98)), "8", "9KT"),
    ] {
        let screen = controller(Page::Speed { speed, entry }, bugs);
        let seen = shown(&screen);
        assert_eq!(read(&seen, field, DARK), dark);
        assert_eq!(read(&seen, field, WHITE), white);
        assert_eq!(
            read(&seen, crate::controller::SCREEN, WHITE)
                .matches("Vref")
                .count(),
            1
        );
    }
}

/// [3: SYS-140, SYS-340]
#[test]
fn perf_works_only_for_the_speed_bugs_and_has_no_data() {
    let screen = controller(Page::Of(Screen::Performance), one());
    let places = [
        (1.0, 1.0, true),
        (0.0, 0.0, false),
        (1.0, 0.0, false),
        (2.0, 1.0, false),
    ];
    for (column, row, is_there) in places {
        let place = Rect::new(25.0 + 159.0 * column, 309.0 + 125.0 * row, 110.0, 89.0);
        let button = at(&screen, place).unwrap();
        assert_eq!(screen.has(button), is_there, "{button:?}");
    }
    let data = read(&shown(&screen), Rect::new(96.0, 180.0, 286.0, 98.0), WHITE);
    assert!(data.contains("TOLD: ---") && data.contains("PERF: ---"));
}
