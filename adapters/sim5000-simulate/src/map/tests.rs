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

fn after(set: &mut Set, millis: u64, sides: [Measured; 2]) -> Map {
    step_with(set, sim(millis), sides, &[]);
    set.multi_function().unwrap().unit.map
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

/// The range of the map after the joystick of `side` was turned by so many `clicks`.
fn turned(set: &mut Set, side: Side, clicks: i8) -> Range {
    set.act(Act::TurnJoystick(side, clicks));
    fly(set, 1);
    set.multi_function().unwrap().unit.map.range
}

/// [3: MAP-012] [3: SYS-090] [3: SYS-158]
#[test]
fn the_left_joystick_changes_the_range_and_the_right_one_does_not() {
    let mut set = on();
    fly(&mut set, 1);
    assert_eq!(turned(&mut set, Side::Left, 2), Range::Miles(40.0));
    assert_eq!(turned(&mut set, Side::Right, 1), Range::Miles(40.0));
    assert_eq!(turned(&mut set, Side::Left, -1), Range::Miles(25.0));
    // It stays until the display loses its power.
    fly(&mut set, 5);
    assert_eq!(turned(&mut set, Side::Left, 0), Range::Miles(25.0));
    lose_power(&mut set);
    assert_eq!(turned(&mut set, Side::Left, 3), Range::START);
}

/// [3: MAP-013, MAP-015, SYS-158]
#[test]
fn the_left_controller_chooses_what_is_up_and_the_right_one_cannot() {
    let choose = [
        Button::Function(Function::Map),
        Button::Orientation,
        Button::Align(Orientation::Track),
    ];
    for (side, page, orientation) in [
        (Side::Right, Page::HOME, Orientation::Heading),
        (
            Side::Left,
            Page::Of(Screen::MapSettings),
            Orientation::Track,
        ),
    ] {
        let mut set = on();
        fly(&mut set, 1);
        for button in choose {
            set.act(Act::Touch(side, button));
        }
        fly(&mut set, 1);
        assert_eq!(set.controller(side).unwrap().unit.page, page);
        let map = set.multi_function().unwrap().unit.map;
        assert_eq!(map.orientation, orientation);
        let told = [Side::Left, Side::Right].map(|side| set.controller(side).unwrap().unit.map);
        assert_eq!(told, [Some(orientation), None]);
    }
}
