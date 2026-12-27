// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use sim_avionics_bay::{AirData, Attitude};
use sim5000_avionics::controller::{Button, Function, Page, Screen};
use sim5000_avionics::crew::{Act, Side};
use sim5000_avionics::map::{Map, Orientation, Position, Range};

use crate::Set;
use crate::flight::tests::{AIR, LIES, fix, measured, sim};
use crate::sensed::{Measured, step_with};
use crate::set::tests::{fly, lose_power};

/// What a side measures at `millis`: how it lies, the air, and a position from the satellites.
fn side(millis: u64, lies: Option<Attitude>, air: Option<AirData>, has_position: bool) -> Measured {
    let mut fix = fix(0.0);
    fix.at = sim(millis);
    Measured {
        fix: has_position.then_some(fix),
        ..measured(millis, lies, air)
    }
}

fn on() -> Set {
    Set::switched_on(&[], [None; 5])
}

/// The map of the controller of `side`.
fn map_of(set: &Set, side: Side) -> Map {
    *set.multi_function().unwrap().unit.panes.map(side).unwrap()
}

fn after(set: &mut Set, millis: u64, sides: [Measured; 2]) -> Map {
    step_with(set, sim(millis), sides, &[]);
    map_of(set, Side::Left)
}

/// Level flight to the magnetic east.
fn eastwards() -> Attitude {
    Attitude {
        body_to_level: glam::DQuat::from_rotation_z(std::f64::consts::FRAC_PI_2),
        ..LIES
    }
}

/// [3: SYS-278]
#[test]
fn a_position_of_either_side_is_enough() {
    let nothing = Measured::default();
    let with = side(500, None, None, true);
    for sides in [[with, nothing], [nothing, with]] {
        assert_eq!(after(&mut on(), 500, sides).position(), Position::Measured);
    }
    let map = after(&mut on(), 500, [nothing; 2]);
    assert_eq!(map.position(), Position::Unknown);
}

#[test]
fn the_heading_is_that_of_the_left_and_without_one_that_of_the_right() {
    let to_the_north = side(20, Some(LIES), None, false);
    let to_the_east = side(20, Some(eastwards()), None, false);
    let top = |sides| after(&mut on(), 20, sides).at_top().unwrap();
    // North may come as nearly a whole turn.
    let north = |degrees: f64| degrees.rem_euclid(360.0).min(360.0 - degrees) < 0.01;
    assert!(north(top([to_the_north, to_the_east])));
    let east = top([Measured::default(), to_the_east]);
    assert!((east - 90.0).abs() < 0.01, "{east}");
}

#[test]
fn true_north_is_off_the_heading_by_the_variation() {
    let map = after(
        &mut on(),
        500,
        [side(500, Some(eastwards()), None, true); 2],
    );
    // Magnetic north is about 12 degrees west of the true one there, so the nose points to 78 degrees.
    let north = map.north().unwrap();
    assert!((north + 78.0).abs() < 1.5, "{north}");
}

#[test]
fn the_position_goes_on_by_the_sensors_and_not_beyond_a_loss_of_power() {
    let flown = |millis| side(millis, Some(LIES), Some(AIR), false);
    let mut set = on();
    after(&mut set, 500, [side(500, Some(LIES), Some(AIR), true); 2]);
    // The last one is too old in the end.
    let map = after(&mut set, 3_500, [flown(3_500); 2]);
    assert_eq!(map.position(), Position::Reckoned);
    let still = Measured {
        air: None,
        ..flown(5_500)
    };
    let mut without = set.clone();
    let map = after(&mut without, 5_500, [still; 2]);
    assert_eq!(map.position(), Position::Unknown);
    lose_power(&mut set);
    let map = after(&mut set, 5_500, [flown(5_500); 2]);
    assert_eq!(map.position(), Position::Unknown);
}

/// The ranges of both maps after the joystick of `side` was turned by so many `clicks`.
fn turned(set: &mut Set, side: Side, clicks: i8) -> [Range; 2] {
    set.act(Act::TurnJoystick(side, clicks));
    fly(set, 1);
    Side::ALL.map(|side| map_of(set, side).range)
}

/// [3: MAP-012, MAP-017] [3: SYS-090, SYS-145, SYS-154]
#[test]
fn each_joystick_changes_the_range_of_the_map_on_its_side() {
    let miles = |left, right| [Range::Miles(left), Range::Miles(right)];
    let mut set = on();
    fly(&mut set, 1);
    assert_eq!(turned(&mut set, Side::Left, 2), miles(40.0, 15.0));
    assert_eq!(turned(&mut set, Side::Right, 1), miles(40.0, 25.0));
    assert_eq!(turned(&mut set, Side::Left, -1), miles(25.0, 25.0));
    // They stay until the display loses its power.
    fly(&mut set, 5);
    assert_eq!(turned(&mut set, Side::Right, 1), miles(25.0, 40.0));
    lose_power(&mut set);
    assert_eq!(turned(&mut set, Side::Left, 3), [Range::START; 2]);
}

/// [3: MAP-013, MAP-015, MAP-017]
#[test]
fn each_controller_chooses_what_is_up_on_its_own_map() {
    let choose = [
        Button::Function(Function::Map),
        Button::Orientation,
        Button::Align(Orientation::Track),
    ];
    for (side, chosen) in [
        (Side::Left, [Orientation::Track, Orientation::Heading]),
        (Side::Right, [Orientation::Heading, Orientation::Track]),
    ] {
        let mut set = on();
        fly(&mut set, 1);
        for button in choose {
            set.act(Act::Touch(side, button));
        }
        fly(&mut set, 1);
        let page = set.controller(side).unwrap().unit.page;
        assert_eq!(page, Page::Of(Screen::MapSettings));
        assert_eq!(Side::ALL.map(|side| map_of(&set, side).orientation), chosen);
        let told = Side::ALL.map(|side| set.controller(side).unwrap().unit.map);
        assert_eq!(told, chosen.map(Some));
    }
}

/// [3: SYS-146, SYS-156, SYS-157, SYS-158, SYS-162] [3: MAP-012]
#[test]
fn one_controller_has_the_large_pane_until_either_ends_it() {
    let full = |set: &Set| set.multi_function().unwrap().unit.panes.full;
    let touch = |set: &mut Set, side, button| {
        set.act(Act::Touch(side, button));
        fly(set, 1);
    };
    for (side, other) in [(Side::Left, Side::Right), (Side::Right, Side::Left)] {
        for (by, button) in [
            (side, Button::Half),
            (other, Button::Half),
            (other, Button::Function(Function::Map)),
        ] {
            let mut set = on();
            fly(&mut set, 1);
            touch(&mut set, side, Button::Full);
            touch(&mut set, other, Button::Full);
            assert_eq!(full(&set), Some(side));
            // Only the joystick of that side changes a range.
            for turned in Side::ALL {
                set.act(Act::TurnJoystick(turned, 1));
            }
            fly(&mut set, 1);
            touch(&mut set, by, button);
            assert_eq!(full(&set), None);
            assert_eq!(map_of(&set, side).range, Range::Miles(25.0));
            assert_eq!(map_of(&set, other).range, Range::START);
        }
    }
    let mut set = on();
    fly(&mut set, 1);
    touch(&mut set, Side::Right, Button::Full);
    lose_power(&mut set);
    fly(&mut set, 1);
    assert_eq!(full(&set), None);
}
