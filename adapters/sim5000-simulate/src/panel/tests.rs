// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use sim_glass::UnitFrame;

use super::*;
use crate::set::tests::{fly, lose_power};

/// Stands in for the graphics card, and counts the pictures.
#[derive(Default)]
struct Stand {
    drawn: u32,
}

impl Camera for Stand {
    type Error = std::convert::Infallible;

    fn picture(&mut self, _: &UnitFrame, _: [u32; 2]) -> Result<Vec<u8>, Self::Error> {
        self.drawn += 1;
        Ok(vec![9; 8])
    }
}

fn places(names: &[&str]) -> Vec<ScreenPlace> {
    let place = |name: &&str| ScreenPlace {
        name: (*name).to_owned(),
        size_px: [2, 1],
        in_view: true,
        in_view_ahead: true,
    };
    names.iter().map(place).collect()
}

type Seat = (Screens<std::convert::Infallible>, Set, [Stand; 5]);

fn seat() -> Seat {
    let mut set = Set::switched_on(&[], [None; 5]);
    fly(&mut set, 3);
    (Screens::new(), set, Default::default())
}

fn show((screens, set, cameras): &mut Seat, names: &[&str]) -> Vec<(String, u64)> {
    screens.show(set, &places(names), Duration::ZERO, cameras.each_mut());
    let screens = screens.cockpit_screens();
    let seen = screens.iter().map(|one| (one.name.to_owned(), one.steps));
    seen.collect()
}

const NAMES: [&str; 5] = [CENTRE, CONTROLLERS[1], LEFT, CONTROLLERS[0], RIGHT];

#[test]
fn every_display_is_on_its_own_screen() {
    let mut seat = seat();
    let all = [LEFT, RIGHT, CENTRE, CONTROLLERS[0], CONTROLLERS[1]];
    let shown = all.map(|name| (name.to_owned(), 3));
    assert_eq!(show(&mut seat, &NAMES), shown);
    for name in all {
        assert_eq!(show(&mut seat, &[name]), [(name.to_owned(), 3)]);
    }
    assert_eq!(show(&mut seat, &[]), []);
}

#[test]
fn new_pictures_are_drawn_in_turn() {
    let mut seat = seat();
    show(&mut seat, &NAMES);
    // The controllers have nothing new to show, and take no turn.
    for wanted in [
        [2, 1, 1, 1, 1],
        [2, 2, 1, 1, 1],
        [2, 2, 2, 1, 1],
        [3, 2, 2, 1, 1],
    ] {
        fly(&mut seat.1, 1);
        show(&mut seat, &NAMES);
        assert_eq!(seat.2.each_ref().map(|one| one.drawn), wanted);
    }
    // One that is too old does not wait.
    fly(&mut seat.1, 20);
    show(&mut seat, &NAMES);
    assert_eq!(seat.2.each_ref().map(|one| one.drawn), [4, 3, 3, 1, 1]);
}

#[test]
fn without_power_all_are_dark() {
    let mut seat = seat();
    show(&mut seat, &NAMES);
    lose_power(&mut seat.1);
    assert_eq!(show(&mut seat, &NAMES), []);
}

#[test]
fn a_controller_without_power_leaves_the_screen_of_the_other() {
    let supply = crate::Supply {
        signal: "made_up.for_a_test".to_owned(),
        least_v: 18.0,
    };
    let told = [sim_avionics_bay::Signal::quantity(&supply.signal, "V")];
    for (dead, lit) in [(0, 1), (1, 0)] {
        let mut supplies = [None; 5];
        supplies[3 + dead] = Some(&supply);
        let mut seat = seat();
        seat.1 = Set::switched_on(&told, supplies);
        // The aircraft gives no value of the voltage.
        fly(&mut seat.1, 3);
        assert_eq!(
            show(&mut seat, &CONTROLLERS),
            [(CONTROLLERS[lit].to_owned(), 3)]
        );
    }
}

#[test]
fn all_screens_go_dark_with_the_avionics() {
    let mut seat = seat();
    assert_eq!(show(&mut seat, &NAMES).len(), 5);
    seat.0.go_dark();
    assert!(seat.0.cockpit_screens().is_empty());
}
