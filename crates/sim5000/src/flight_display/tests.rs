// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use sim5000_avionics::flight::Flight;

use super::*;

#[test]
fn the_picture_has_the_size_of_the_original_screen_and_covers_it() {
    let frame = FlightDisplay::new().unwrap().frame(&FlightUnit::START);
    let frame = frame.unwrap();
    assert_eq!(frame.size, [1920, 1200]);
    let [instruments, over] = &frame.sheets;
    assert_eq!(over, &Sheet::default());
    let covers = |slot: &SceneSlot| slot.rect == Rect::new(0.0, 0.0, 1920.0, 1200.0);
    assert!(instruments.scenes.iter().any(covers));
}

#[test]
fn it_asks_for_no_map() {
    let frame = FlightDisplay::new().unwrap().frame(&FlightUnit::START);
    assert_eq!(frame.unwrap().maps().count(), 0);
}

#[test]
fn a_picture_with_everything_in_it_has_room_in_every_attitude() {
    use crate::seen::is;
    let mut display = FlightDisplay::new().unwrap();
    let mut unit = FlightUnit::START;
    for step in 0..=36 {
        let part = f64::from(step);
        let flight = Flight {
            pitch_deg: is(part * 5.0 - 90.0),
            bank_deg: is(part * 10.0 - 180.0),
            side_force_g: is(part / 20.0 - 0.9),
            airspeed_kt: is(part * 12.3),
            mach: is(part / 36.0),
            altitude_ft: is(part * 1_517.0 - 1_990.0),
            vertical_speed_fpm: is(part * 500.0 - 9_000.0),
            heading_deg: is(part * 10.0),
            track_deg: is(360.0 - part * 10.0),
            turn_rate_deg_s: is(part / 3.0 - 6.0),
            ..Flight::UNKNOWN
        };
        unit.step(&flight);
        assert!(display.frame(&unit).is_ok(), "{step}");
    }
}
