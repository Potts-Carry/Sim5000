// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::readings::{Knots, Range, Reading, UnitKind};
use avionics_base::step::Clock;
use avionics_base::time::Time;

use super::*;
use crate::flight::Flight;
use crate::unit::FlightUnit;

/// What the air data unit with this `number` says every 20 ms of an airspeed that begins at `knots` and
/// becomes `faster` knots faster each second, and the trend after `steps` of it.
struct Ride {
    clock: Clock,
    unit: FlightUnit,
    millis: u32,
}

impl Ride {
    fn begin() -> Self {
        Self {
            clock: Clock::new(),
            unit: FlightUnit::START,
            millis: 0,
        }
    }

    fn goes(&mut self, steps: u32, number: u8, speed: impl Fn(f64) -> Option<f64>) -> Option<f64> {
        for _ in 0..steps {
            self.millis = self.millis.saturating_add(20);
            let now = Time::from_micros(u64::from(self.millis) * 1_000);
            let tick = self.clock.tick(now).unwrap();
            let range = Range::new(0.0, 600.0).unwrap();
            let airspeed = speed(f64::from(self.millis) / 1_000.0);
            let air = AirData {
                airspeed: airspeed.map_or(Reading::<Knots>::no_data(), |speed| {
                    Reading::measured(speed, range)
                }),
                ..AirData::default()
            };
            let said = Message::measured(now, UnitKind::AirData, number, air);
            self.unit.hear_air(&tick, Some(&said));
        }
        self.unit.airspeed_trend_kt()
    }
}

/// [3: PFD-165]
#[test]
fn the_trend_is_what_the_airspeed_gains_in_six_seconds() {
    for faster in [2.0, -3.0, 0.2] {
        let mut ride = Ride::begin();
        let speed = |second: f64| Some(150.0 + faster * second);
        // It is there after a second of measurements.
        assert_eq!(ride.goes(50, 1, speed), None);
        let trend = ride.goes(2, 1, speed).unwrap();
        assert!((trend - 6.0 * faster).abs() < 1e-6, "{faster}: {trend}");
    }
}

#[test]
fn there_is_none_at_a_constant_speed_without_a_speed_and_on_the_ground() {
    let mut ride = Ride::begin();
    assert_eq!(ride.goes(100, 1, |_| Some(150.0)), None);
    // Less than a knot in six seconds.
    let mut ride = Ride::begin();
    assert_eq!(
        ride.goes(100, 1, |second| Some(150.0 + 0.16 * second)),
        None
    );
    let faster = |second: f64| Some(100.0 + 2.0 * second);
    let mut ride = Ride::begin();
    assert!(ride.goes(100, 1, faster).is_some());
    for (on_ground, is_there) in [(Some(true), false), (Some(false), true), (None, true)] {
        ride.unit.step(&Flight {
            on_ground,
            ..Flight::UNKNOWN
        });
        assert_eq!(ride.unit.airspeed_trend_kt().is_some(), is_there);
    }
    assert_eq!(ride.goes(1, 1, |_| None), None);
}

#[test]
fn the_unit_of_the_other_side_does_not_go_on_with_the_trend_of_the_first() {
    let mut ride = Ride::begin();
    let faster = |second: f64| Some(100.0 + 2.0 * second);
    assert!(ride.goes(100, 1, faster).is_some());
    // It measures 10 knots more, which is no acceleration.
    let other = |second: f64| Some(110.0 + 2.0 * second);
    assert_eq!(ride.goes(1, 2, other), None);
    let trend = ride.goes(60, 2, other).unwrap();
    assert!((trend - 12.0).abs() < 1e-6, "{trend}");
}
