// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use std::convert::Infallible;
use std::time::Duration;

use sim_glass::UnitFrame;
use sim_glass_screen::Camera;
use sim5000_avionics::controller::{Before, Page, Screen};

use super::*;
use crate::flight::tests::{AIR, LIES, fly};

/// Stands in for the graphics card.
struct Stand;

impl Camera for Stand {
    type Error = Infallible;

    fn picture(&mut self, _: &UnitFrame, [w, h]: [u32; 2]) -> Result<Vec<u8>, Infallible> {
        Ok(vec![0; w as usize * h as usize * 4])
    }
}

/// A glass that is higher than the page, so that a finger has to allow for the strip above it.
const SIZE: [u32; 2] = [432, 720];
/// The middles of the buttons on it, in pixels.
const MESSAGE: [f64; 2] = [184.5, 657.0];
const BACK: [f64; 2] = [31.5, 657.0];
const NAMES: [&str; 2] = ["left", "right"];

struct Desk {
    faces: [Face<ControllerScreen, Infallible>; 2],
    set: Set,
    touched: Touched,
    millis: u64,
}

impl Desk {
    /// With messages: no receiver gives a fix.
    fn new() -> Self {
        let mut desk = Self {
            faces: NAMES.map(Face::new),
            set: Set::switched_on(&[], [None; 5]),
            touched: Touched::default(),
            millis: 0,
        };
        for _ in 0..3_010 {
            desk.step();
        }
        desk.show();
        desk
    }

    fn step(&mut self) {
        self.millis += 20;
        fly(&mut self.set, self.millis, Some(LIES), Some(AIR));
    }

    fn show(&mut self) {
        for (face, side) in self.faces.iter_mut().zip([Side::Left, Side::Right]) {
            face.look(self.set.controller(side), Some(SIZE), Duration::ZERO);
            face.draw(&mut Stand);
        }
    }

    fn touch(&mut self, screen: &str, id: u64, phase: FingerPhase, at_px: [f64; 2]) -> bool {
        let touch = ScreenTouch {
            screen,
            id,
            phase,
            at_px,
        };
        self.touched.follow(&self.faces, &mut self.set, touch)
    }

    fn pages(&mut self) -> [Page; 2] {
        self.step();
        [Side::Left, Side::Right].map(|side| self.set.controller(side).unwrap().unit.page)
    }
}

const LIST: Page = Page::Messages {
    above: 0,
    over: Before::Screen(Screen::Home),
};

/// [3: SYS-076]
#[test]
fn a_finger_opens_the_list_on_the_controller_that_it_touches_and_leaves_it() {
    for (name, opened) in NAMES
        .into_iter()
        .zip([[LIST, Page::HOME], [Page::HOME, LIST]])
    {
        let mut desk = Desk::new();
        assert!(desk.touch(name, 1, FingerPhase::Down, MESSAGE));
        assert!(desk.touch(name, 1, FingerPhase::Move, MESSAGE));
        assert_eq!(desk.pages(), [Page::HOME; 2], "it is not lifted yet");
        desk.touch(name, 1, FingerPhase::Up, MESSAGE);
        assert_eq!(desk.pages(), opened);
        assert!(desk.touch(name, 1, FingerPhase::Down, BACK));
        desk.touch(name, 1, FingerPhase::Up, BACK);
        assert_eq!(desk.pages(), [Page::HOME; 2]);
    }
}

#[test]
fn a_finger_beside_a_button_is_left_to_the_cockpit() {
    let mut desk = Desk::new();
    // 'Back' is not there on the first screen, and the strip above the page has nothing.
    for at in [BACK, [184.5, 400.0], [184.5, 657.0 - 144.0], [184.5, 5.0]] {
        assert!(!desk.touch("left", 1, FingerPhase::Down, at), "{at:?}");
    }
    assert!(!desk.touch("another", 1, FingerPhase::Down, MESSAGE));
    for face in &mut desk.faces {
        face.go_dark();
    }
    assert!(!desk.touch("left", 1, FingerPhase::Down, MESSAGE), "dark");
}

/// [3: SYS-077]
#[test]
fn a_finger_that_slides_off_or_is_taken_away_does_nothing() {
    let mut desk = Desk::new();
    for (phase, at) in [
        (FingerPhase::Up, [184.5, 400.0]),
        (FingerPhase::Cancel, MESSAGE),
    ] {
        assert!(desk.touch("left", 1, FingerPhase::Down, MESSAGE));
        desk.touch("left", 1, phase, at);
        assert_eq!(desk.pages(), [Page::HOME; 2]);
    }
    // Nor does one that was never put down on it.
    desk.touch("left", 2, FingerPhase::Up, MESSAGE);
    assert_eq!(desk.pages(), [Page::HOME; 2]);
}

#[test]
fn the_edges_of_a_button_are_those_of_its_picture() {
    // The button is from 172 to 238.5 units across and from 536.8 to 602.2 down; the page begins 160 down.
    let desk = &mut Desk::new();
    for (at, is_on) in [
        ([172.5, 537.5], true),
        ([171.5, 537.5], false),
        ([172.5, 536.0], false),
        ([238.0, 601.5], true),
        ([239.0, 601.5], false),
        ([238.0, 603.0], false),
    ] {
        let px = [at[0] * 0.9, (at[1] + 160.0) * 0.9];
        assert_eq!(
            desk.touch("right", 1, FingerPhase::Down, px),
            is_on,
            "{at:?}"
        );
        desk.touch("right", 1, FingerPhase::Cancel, px);
    }
}
