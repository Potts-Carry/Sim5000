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
    };
    names.iter().map(place).collect()
}

type Seat = (Screens<std::convert::Infallible>, Set, [Stand; 3]);

fn seat() -> Seat {
    let mut set = Set::switched_on(&[], [None; 3]);
    fly(&mut set, 3);
    (Screens::new(), set, Default::default())
}

fn show((screens, set, [left, right, centre]): &mut Seat, names: &[&str]) -> Vec<(String, u64)> {
    screens.show(set, &places(names), Duration::ZERO, [left, right, centre]);
    let screens = screens.cockpit_screens();
    let seen = screens.iter().map(|one| (one.name.to_owned(), one.steps));
    seen.collect()
}

const NAMES: [&str; 3] = [CENTRE, LEFT, RIGHT];

#[test]
fn every_display_is_on_its_own_screen() {
    let mut seat = seat();
    let shown = [LEFT, RIGHT, CENTRE].map(|name| (name.to_owned(), 3));
    assert_eq!(show(&mut seat, &NAMES), shown);
    assert_eq!(show(&mut seat, &[RIGHT]), [(RIGHT.to_owned(), 3)]);
    assert_eq!(show(&mut seat, &[CENTRE]), [(CENTRE.to_owned(), 3)]);
    assert_eq!(show(&mut seat, &[]), []);
}

#[test]
fn new_pictures_are_drawn_in_turn() {
    let mut seat = seat();
    show(&mut seat, &NAMES);
    for wanted in [[2, 1, 1], [2, 2, 1], [2, 2, 2], [3, 2, 2]] {
        fly(&mut seat.1, 1);
        show(&mut seat, &NAMES);
        assert_eq!(seat.2.each_ref().map(|one| one.drawn), wanted);
    }
    // One that is too old does not wait.
    fly(&mut seat.1, 20);
    show(&mut seat, &NAMES);
    assert_eq!(seat.2.each_ref().map(|one| one.drawn), [4, 3, 3]);
}

#[test]
fn without_power_all_are_dark() {
    let mut seat = seat();
    show(&mut seat, &NAMES);
    lose_power(&mut seat.1);
    assert_eq!(show(&mut seat, &NAMES), []);
}
