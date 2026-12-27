// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Which value of the sensors goes where on the displays.
//!
//! The ranges are those of the units, never limits of the aircraft. Basis: assumed; no paper that may be
//! named here says them.

use avionics_base::laws::{above_standard, altitude, true_airspeed};
use avionics_base::readings::{
    self as told, Bearing, Degrees, Message, Quantity, Range, State, Utc,
};
use avionics_base::time::Time;
use avionics_simulate::Ranges;
use sim5000_avionics::crew::{Crew, Present, Side};
use sim5000_avionics::flight::Flight;
use sim5000_avionics::reading::Reading;

use crate::sensed::Sources;

/// What the units of this deck can measure. It shows neither the load factor nor the height above
/// the sea yet.
pub(crate) const RANGES: Ranges = Ranges {
    side_force: range(-6.0, 6.0),
    load_factor: range(-6.0, 6.0),
    turn: range(-200.0, 200.0),
    airspeed: range(0.0, 600.0),
    mach: range(0.0, 1.0),
    pressure_altitude: range(-2_000.0, 60_000.0),
    vertical_speed: range(-20_000.0, 20_000.0),
    outside_temperature: range(-90.0, 70.0),
    height_above_sea: range(-2_000.0, 60_000.0),
    ground_speed: range(0.0, 1_000.0),
};

/// The seconds of a day.
const DAY_S: f64 = 86_400.0;

/// From one end to the other, in whatever order they come. Ends that are no numbers do not compile in a
/// constant, since turning them round never ends.
pub(crate) const fn range<Q: Quantity>(one: f64, other: f64) -> Range<Q> {
    match Range::new(one, other) {
        Some(found) => found,
        None => range(other, one),
    }
}

/// What a display is told at `now` of the `sources` that the one of this `side` takes and of what the `crew` has selected. What
/// the sources do not speak of has no data, and a message that is too old has none either.
///
/// The receiver measures the track from true north, and the display wants it from magnetic north.
pub(crate) fn flight(now: Time, side: Side, sources: &Sources, crew: &Crew) -> Flight {
    let mut flight = Flight {
        selected_heading_deg: Some(crew.heading_deg()),
        selected_altitude: crew.altitude(now),
        setting: Some(crew.setting(side).into()),
        prepared_setting: crew.prepared(side).map(Into::into),
        settings_differ: crew.settings_differ(),
        ..Flight::UNKNOWN
    };
    if let Some(attitude) = sources.attitude.map(|message| message.read_at(now)) {
        flight.pitch_deg = shown(attitude.pitch);
        flight.bank_deg = shown(attitude.bank);
        flight.side_force_g = shown(attitude.side_force);
        flight.turn_rate_deg_s = shown(attitude.turn);
    }
    flight.heading_deg = heading(now, sources);
    if let Some(air) = sources.air.map(|message| message.read_at(now)) {
        flight.airspeed_kt = shown(air.airspeed);
        flight.mach = shown(air.mach);
        flight.altitude_ft = made(air.pressure_altitude, |pressure| {
            altitude(pressure, crew.setting(side))
        });
        flight.vertical_speed_fpm = shown(air.vertical_speed);
        flight.true_airspeed_kt = of_both(air.mach, air.outside_temperature, true_airspeed);
        flight.above_standard_c = of_both(
            air.pressure_altitude,
            air.outside_temperature,
            above_standard,
        );
    }
    if let Some(track) = sources.track.map(|message| message.read_at(now)) {
        flight.ground_speed_kt = shown(track.ground_speed);
    }
    flight.track_deg = track(now, sources);
    if let Some(utc) = sources.utc {
        flight.utc_s = time_of_day(&utc, now);
    }
    flight
}

/// The heading at `now` from magnetic north.
pub(crate) fn heading(now: Time, sources: &Sources) -> Reading<f64> {
    let heading = sources.heading.map(|message| message.read_at(now));
    heading.map_or(Reading::NO_DATA, |heading| shown(heading.magnetic))
}

/// The track at `now` from magnetic north.
pub(crate) fn track(now: Time, sources: &Sources) -> Reading<f64> {
    let Some(track) = sources.track.map(|message| message.read_at(now)) else {
        return Reading::NO_DATA;
    };
    let variation = sources.variation.map(|message| message.read_at(now).east);
    of_both(
        track.true_track,
        variation.unwrap_or_default(),
        from_magnetic,
    )
}

/// The minimum altitude in use, and the heading and the altitude that the crew sees on the left display, and each of them on the right one
/// when the left has none. Basis: assumed; the original has one knob for both displays and does not say
/// whose value it takes.
pub(crate) fn present(
    now: Time,
    [left, right]: [&Sources; 2],
    crew: &Crew,
    minimum_ft: Option<u16>,
) -> Present {
    // The value of a unit that tests itself is made up.
    fn sure<Q: Quantity>(reading: told::Reading<Q>) -> Option<Q> {
        reading.valid().filter(|_| reading.state() == State::Valid)
    }
    let heading = |of: &Sources| sure(of.heading?.read_at(now).magnetic);
    let height = |of: &Sources, side: Side| {
        let pressure = sure(of.air?.read_at(now).pressure_altitude)?;
        altitude(pressure, crew.setting(side))
    };
    Present {
        heading: heading(left).or_else(|| heading(right)),
        altitude: height(left, Side::Left).or_else(|| height(right, Side::Right)),
        minimum_ft,
    }
}

/// What `law` makes of two readings of one unit. Without both there is no data, a reading that has failed
/// makes it fail, and so does one of which the law can make nothing.
pub(crate) fn of_both<A: Quantity, B: Quantity, C: Quantity>(
    one: told::Reading<A>,
    other: told::Reading<B>,
    law: impl Fn(A, B) -> Option<C>,
) -> Reading<f64> {
    let failed = |state| matches!(state, State::Failed(_));
    if failed(one.state()) || failed(other.state()) {
        return Reading::FAILED;
    }
    match (one.valid(), other.valid()) {
        (Some(one), Some(other)) => law(one, other).map_or(Reading::FAILED, |made| {
            Reading::measured(made.value(), f64::MIN..=f64::MAX)
        }),
        _ => Reading::NO_DATA,
    }
}

/// The track from magnetic north, which is `east` of true north.
fn from_magnetic(true_track: Bearing, east: Degrees) -> Option<Bearing> {
    let track = (true_track.0 - east.0).rem_euclid(360.0);
    // A little below north is rounded to a whole turn, and that is north.
    track
        .is_finite()
        .then_some(Bearing(if track < 360.0 { track } else { 0.0 }))
}

/// The seconds since midnight at `now`. A receiver measures less often than the display draws, so the time
/// goes on from its last fix for as long as that is not too old.
fn time_of_day(message: &Message<Utc>, now: Time) -> Reading<f64> {
    let time = message.read_at(now).time;
    let Some(measured) = time.valid() else {
        return shown(time);
    };
    let since = now.since(message.at()).unwrap_or_default().as_secs_f64();
    let of_day = (measured.value() + since).rem_euclid(DAY_S);
    Reading::measured(of_day, 0.0..=DAY_S)
}

/// The same reading for the displays. Its range was checked where it was made.
pub(crate) fn shown<Q: Quantity>(reading: told::Reading<Q>) -> Reading<f64> {
    made(reading, Some)
}

/// What `law` makes of a reading; one of which it can make nothing has failed. The value of a unit that
/// tests itself is made up and not shown.
fn made<A: Quantity, B: Quantity>(
    reading: told::Reading<A>,
    law: impl Fn(A) -> Option<B>,
) -> Reading<f64> {
    match (reading.state(), reading.valid()) {
        (State::Valid, Some(value)) => law(value).map_or(Reading::FAILED, |made| {
            Reading::measured(made.value(), f64::MIN..=f64::MAX)
        }),
        (State::Failed(_), _) => Reading::FAILED,
        _ => Reading::NO_DATA,
    }
}

#[cfg(test)]
pub(crate) mod tests;
