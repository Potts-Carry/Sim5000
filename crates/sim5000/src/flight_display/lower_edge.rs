// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The strip along the lower edge: true airspeed and ground speed at the left; the timer, the time and how
//! far the air is from the standard atmosphere at the right.
//!
//! Places and sizes are derived: measured in 02537-03a#fig-2-1, to about a unit. What is assumed says so.

use std::ops::RangeInclusive;

use sim_glass::{Align, Canvas, FaceId, LayerId, Rect, Text, pt};
use sim5000_avionics::flight::Flight;
use sim5000_avionics::reading::Reading;

use crate::colours::{BLACK, WHITE};
use crate::missing::Missing;

/// All of it. Below the lines of figures the softkeys stand on it.
pub(super) const WHOLE: Rect = Rect::new(0.0, 1034.5, 1920.0, 165.5);
/// Middles of the figures of the two lines.
const UPPER: f32 = 1062.0;
const LOWER: f32 = 1099.7;
/// Height of the figures.
const FIGURES: f32 = 21.0;
/// Height of a name and of a unit. Both stand on the line of the figures.
const LETTERS: f32 = 17.5;
/// Width of a colon. The figures are broader than in the original, and with a colon as broad as they are
/// the time would reach its name.
const COLON: f32 = 8.0;

/// Where a value stands: the left end of its name, and the ends of the room for its figures.
#[derive(Debug, Clone, Copy)]
struct Place {
    name: f32,
    from: f32,
    to: f32,
    middle: f32,
}

const TAS: Place = Place {
    name: 466.0,
    from: 515.0,
    to: 598.0,
    middle: UPPER,
};
const GS: Place = Place {
    middle: LOWER,
    ..TAS
};
const ISA: Place = Place {
    name: 1233.0,
    from: 1284.0,
    to: 1365.5,
    middle: LOWER,
};
const TMR: Place = Place {
    name: 1394.5,
    from: 1446.0,
    to: 1568.5,
    middle: UPPER,
};
const UTC: Place = Place {
    middle: LOWER,
    ..TMR
};

/// Draws the strip with all its values.
pub(super) fn draw(canvas: &mut Canvas<'_>, flight: &Flight) {
    canvas.layer(LayerId::Tapes);
    canvas.fill(WHOLE, BLACK);
    for (place, name, speed) in [
        (TAS, "TAS", flight.true_airspeed_kt),
        (GS, "GS", flight.ground_speed_kt),
    ] {
        let speed = whole(speed, 0..=999).map(|speed| (speed.to_string(), "KT"));
        number(canvas, place, name, speed);
    }
    let above = whole(flight.above_standard_c, -99..=99);
    let above = above.map(|above| (format!("{above:+}"), "°C"));
    number(canvas, ISA, "ISA", above);
    let timer = clock(flight.timer_s);
    let timer = timer.map(|[hours, rest @ ..]| [hours.to_string(), two(rest[0]), two(rest[1])]);
    time(canvas, TMR, "TMR", timer);
    time(
        canvas,
        UTC,
        "UTC",
        utc(flight.utc_s).map(|all| all.map(two)),
    );
}

/// `reading` as a whole number, if the figures have room for it.
fn whole(reading: Reading<f64>, room: RangeInclusive<i32>) -> Option<i32> {
    // What is beyond an `i32` becomes its end, which is in no room.
    let whole = reading.valid()?.round() as i32;
    room.contains(&whole).then_some(whole)
}

/// The time of the day, if there is such a one. A second is shown until the next one begins.
fn utc(reading: Reading<f64>) -> Option<[u32; 3]> {
    let seconds = reading.valid().filter(|at| (0.0..86_400.0).contains(at))?;
    clock(seconds as u32)
}

/// Hours, minutes and seconds, as long as two figures are enough for the hours.
fn clock(seconds: u32) -> Option<[u32; 3]> {
    let hours = seconds / 3_600;
    (hours < 100).then_some([hours, seconds / 60 % 60, seconds % 60])
}

fn two(number: u32) -> String {
    format!("{number:02}")
}

/// A number with its unit.
fn number(canvas: &mut Canvas<'_>, place: Place, name: &str, value: Option<(String, &str)>) {
    let figures = Text::new(FaceId::Flight, FIGURES, WHITE);
    match &value {
        Some((value, unit)) => {
            let runs = [(figures, value.as_str()), (figures.sized(LETTERS), *unit)];
            line(canvas, place, name, Some(&runs));
        }
        None => line(canvas, place, name, None),
    }
}

fn time(canvas: &mut Canvas<'_>, place: Place, name: &str, time: Option<[String; 3]>) {
    let figures = Text::new(FaceId::Flight, FIGURES, WHITE);
    let colon = (figures.in_cells(COLON), ":");
    match &time {
        Some([hours, minutes, seconds]) => {
            let [hours, minutes, seconds] =
                [hours, minutes, seconds].map(|part| (figures, part.as_str()));
            let runs = [hours, colon, minutes, colon, seconds];
            line(canvas, place, name, Some(&runs));
        }
        None => line(canvas, place, name, None),
    }
}

/// A name and its figures, or the cross that says that there are none.
fn line(canvas: &mut Canvas<'_>, place: Place, name: &str, figures: Option<&[(Text, &str)]>) {
    let letters = Text::new(FaceId::Flight, LETTERS, WHITE).left();
    let on_line = place.middle + (FIGURES - LETTERS) / 2.0;
    canvas.text(pt(place.name, on_line), letters, name);
    if let Some(figures) = figures {
        canvas.runs(pt(place.to, place.middle), Align::Right, figures);
    } else {
        // Assumed: as large as the figures would be, with a little room around them.
        let high = FIGURES + 6.0;
        let field = Rect::new(
            place.from,
            place.middle - high / 2.0,
            place.to - place.from,
            high,
        );
        Missing::Amber.field(canvas, field);
        Missing::Amber.cross(canvas, field);
    }
}

#[cfg(test)]
mod tests;
