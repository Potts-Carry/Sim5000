// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use sim_avionics_bay::AirData;
use sim5000_avionics::crew::Side;
use sim5000_avionics::flight::Flight;
use sim5000_avionics::reading::Reading;

use sim_glass::UnitFrame;

use super::*;
use crate::Set;
use crate::flight::tests::{AIR, LIES, fly as step_at};
use crate::set::tests::{fly, lose_power};

const SIZE: [u32; 2] = [2, 1];

#[derive(Debug, thiserror::Error)]
#[error("broken")]
struct Broken;

/// Stands in for the graphics card.
#[derive(Default)]
struct Stand {
    broken: bool,
}

impl Camera for Stand {
    type Error = Broken;

    fn picture(&mut self, _: &UnitFrame, _: [u32; 2]) -> Result<Vec<u8>, Broken> {
        if self.broken {
            Err(Broken)
        } else {
            Ok(vec![9; 8])
        }
    }
}

fn show(face: &mut Face<FlightDisplay, Broken>, set: &Set, camera: &mut Stand) {
    face.look(set.flight_display(Side::Left), Some(SIZE), Duration::ZERO);
    face.draw(camera);
}

fn flown() -> (Face<FlightDisplay, Broken>, Set, Stand) {
    let mut set = Set::switched_on(&[], [None; 5]);
    fly(&mut set, 3);
    (Face::new("pfd_left"), set, Stand::default())
}

#[test]
fn a_display_shows_its_unit_with_the_steps_of_the_unit() {
    let (mut face, set, mut camera) = flown();
    assert!(face.cockpit_screen().is_none());
    show(&mut face, &set, &mut camera);
    let screen = face.cockpit_screen().unwrap();
    assert_eq!((screen.name, screen.steps), ("pfd_left", 3));
    let ScreenPicture::Srgb { size_px, rgba, .. } = screen.picture else {
        panic!("it is dark");
    };
    assert_eq!((size_px, rgba), (SIZE, &[9; 8][..]));
}

#[test]
fn without_power_the_screen_is_dark() {
    let (mut face, mut set, mut camera) = flown();
    show(&mut face, &set, &mut camera);
    lose_power(&mut set);
    show(&mut face, &set, &mut camera);
    assert!(face.cockpit_screen().is_none());
}

#[test]
fn a_frame_that_cannot_be_drawn_leaves_no_old_picture() {
    let (mut face, mut set, mut camera) = flown();
    show(&mut face, &set, &mut camera);
    let blocked = AirData {
        static_pa: None,
        ..AIR
    };
    step_at(&mut set, 80, Some(LIES), Some(blocked));
    camera.broken = true;
    show(&mut face, &set, &mut camera);
    assert!(face.cockpit_screen().is_none());
}

#[test]
fn without_a_frame_the_screen_is_dark() {
    let (mut face, set, mut camera) = flown();
    show(&mut face, &set, &mut camera);
    face.display = Err(DisplayError::NoMarks {
        scale: sim5000_avionics::scales::Scale::Roll,
        mark: sim5000_avionics::scales::Mark::Major,
    });
    show(&mut face, &set, &mut camera);
    assert!(face.cockpit_screen().is_none());
}

#[test]
fn it_hides_the_instruments_of_the_simulator_only_with_all_that_one_flies_by() {
    let (mut face, mut set, mut camera) = flown();
    show(&mut face, &set, &mut camera);
    assert!(face.cockpit_screen().unwrap().primary);
    let blocked = AirData {
        impact_pa: None,
        ..AIR
    };
    step_at(&mut set, 80, Some(LIES), Some(blocked));
    show(&mut face, &set, &mut camera);
    let screen = face.cockpit_screen().unwrap();
    assert!(!screen.primary, "there is no airspeed");

    let is = |value| Reading::measured(value, -1e6..=1e6);
    let all = Flight {
        pitch_deg: is(1.0),
        bank_deg: is(1.0),
        airspeed_kt: is(250.0),
        altitude_ft: is(9_000.0),
        ..Flight::UNKNOWN
    };
    let flown_by = |flight: Flight, crossed_out: &[Instrument]| {
        let mut unit = FlightUnit::START;
        unit.step(&flight);
        is_flown_by(&unit, crossed_out)
    };
    assert!(flown_by(all, &[Instrument::Compass]));
    let none = Reading::NO_DATA;
    for less in [
        Flight {
            pitch_deg: none,
            ..all
        },
        Flight {
            bank_deg: none,
            ..all
        },
        Flight {
            airspeed_kt: none,
            ..all
        },
        Flight {
            altitude_ft: none,
            ..all
        },
    ] {
        assert!(!flown_by(less, &[]));
    }
    for one in [
        Instrument::Attitude,
        Instrument::Airspeed,
        Instrument::Altitude,
    ] {
        assert!(!flown_by(all, &[one]), "{one:?}");
    }
}

#[test]
fn a_picture_that_waits_is_not_flown_by_when_a_sensor_has_gone() {
    let (mut face, mut set, mut camera) = flown();
    show(&mut face, &set, &mut camera);
    let blocked = AirData {
        impact_pa: None,
        ..AIR
    };
    step_at(&mut set, 80, Some(LIES), Some(blocked));
    let due = face.look(set.flight_display(Side::Left), Some(SIZE), Duration::ZERO);
    assert_eq!(due, Due::Soon);
    assert!(!face.cockpit_screen().unwrap().primary);
}

/// Where the page is on a screen of this size, in its units, and how large the whole frame is.
fn page_on(size: [u32; 2]) -> ([f32; 4], [u32; 2]) {
    let mut screen = ControllerScreen::new().unwrap();
    let unit = Controller::new(sim5000_avionics::screens::Display::MultiFunction);
    let frame = screen.made(&unit, size).unwrap().frame;
    let [slot] = frame.sheets[0].scenes.as_slice() else {
        panic!("one scene");
    };
    let rect = slot.rect;
    ([rect.x, rect.y, rect.w, rect.h], frame.size)
}

#[test]
fn the_page_of_a_controller_is_never_stretched() {
    let whole = ([0.0, 0.0, 480.0, 640.0], [480, 640]);
    assert_eq!(page_on([480, 640]), whole);
    assert_eq!(page_on([240, 320]), whole);
    // The glass in the pedestal has the shape of the page.
    assert_eq!(page_on([540, 720]), whole);
    // On a higher one the strip is above, so the label bar stays next to the knobs.
    assert_eq!(
        page_on([432, 720]),
        ([0.0, 160.0, 480.0, 640.0], [480, 800])
    );
    assert_eq!(page_on([640, 640]), ([80.0, 0.0, 480.0, 640.0], [640, 640]));
    assert_eq!(page_on([0, 0]), whole);
}
