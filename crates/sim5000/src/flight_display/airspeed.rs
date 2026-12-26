// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The tape of the airspeed at the left, its pointer, and the Mach number below it.
//!
//! Places and sizes are derived: measured in 02537-03a#fig-7-18, #fig-2-3 and #fig-2-1, to about a
//! unit. What is assumed says so.

use sim_glass::{Canvas, FaceId, LayerId, Rect, Rgba8, Text, pt};
use sim5000_avionics::flight::Flight;
use sim5000_avionics::rolling::{higher, lowest};
use sim5000_avionics::scales::{Mark, Scale};

use super::tape::{HIGHER, Outer, Window, film, plate, pointer};
use super::{MIDDLE, Scales, speed_bug, trend};
use crate::colours::{BLACK, TAPE_FIGURE, WHITE};
use crate::missing::{self, Missing};

/// All of it.
pub(super) const WHOLE: Rect = Rect::new(472.0, 157.0, 130.0, 550.0);
/// The tape between the boxes at its two ends.
const TAPE: Rect = Rect::new(472.0, 157.0, 130.0, 505.0);
/// The box of the Mach number.
const MACH: Rect = Rect::new(472.0, 662.0, 130.0, 45.0);
/// Units for a knot.
const KNOT: f32 = 6.38;
/// The part of the pointer with the hundreds and the tens.
const STILL: Rect = Rect::new(479.0, 378.0, 68.0, 65.0);
/// The part of the pointer in which the last figure rolls.
const DRUM: Rect = Rect::new(547.0, 358.0, 38.0, 103.0);
/// Middle of the last figure of the pointer, and from one figure to the next.
const LAST: f32 = 561.0;
const FIGURE: f32 = 28.0;

/// The greatest airspeed for which the pointer has figures.
const GREATEST: f64 = 999.0;
/// The greatest Mach number that has room in its box, with one figure before the point.
const GREATEST_MACH: f64 = 9.999;

/// Draws the airspeed and the Mach number, or what stands in their place.
pub(super) fn draw(
    canvas: &mut Canvas<'_>,
    scales: &Scales,
    flight: &Flight,
    mach: Option<f64>,
    trend_kt: Option<f64>,
) {
    let airspeed = flight.airspeed_kt.valid();
    // Its first figure would be missing, and what is left would look like an airspeed.
    let airspeed = airspeed.filter(|airspeed| *airspeed <= GREATEST);
    let fits = |mach: &f64| *mach <= GREATEST_MACH;
    let mach = mach.filter(fits);
    let mach_is_lost = airspeed.is_some() && flight.mach.valid().filter(fits).is_none();
    canvas.layer(LayerId::Tapes);
    if let Some(airspeed) = airspeed {
        let alone = mach.is_none() && !mach_is_lost;
        film(canvas, &plate(TAPE, Outer::Left, [true, alone]));
        canvas.clipped(TAPE, |canvas| scale(canvas, scales, airspeed as f32));
        number(canvas, scales, airspeed);
        // Assumed: it does not go below the beginning of the scale, and there is none there.
        let from = f64::from(scales.airspeed_from);
        if let Some(trend) = trend_kt.filter(|_| airspeed >= from) {
            let soon = (airspeed + trend).max(from);
            let x = TAPE.right() - trend::WIDTH;
            trend::draw(canvas, TAPE, x, height(airspeed as f32, soon as f32));
        }
        // Assumed: of bugs in one place that of the later speed lies on top.
        canvas.clipped(speed_bug::room(TAPE.y, TAPE.h), |canvas| {
            let airspeed = (airspeed as f32).max(scales.airspeed_from);
            for (speed, knots) in flight.speed_bugs.on() {
                speed_bug::draw(canvas, height(airspeed, f32::from(knots)), speed);
            }
        });
    } else {
        without(canvas, scales);
    }
    if mach_is_lost {
        Missing::Red.field(canvas, MACH);
        Missing::Red.cross(canvas, MACH);
    }
    if let Some(mach) = mach {
        canvas.polygon(&plate(MACH, Outer::Left, [false, true]), BLACK);
        let number = format!("{mach:.3}");
        let number = format!("M {}", number.trim_start_matches('0'));
        let style = Text::new(FaceId::Flight, 27.0, WHITE);
        canvas.text(MACH.centre(), style, &number);
    }
}

/// The crossed-out tape, a plain field without the edge of the tape: 02537-03a#s1-3-annunciations.
/// Its ticks stand where they do at a full ten knots.
fn without(canvas: &mut Canvas<'_>, scales: &Scales) {
    let look = Missing::Red;
    look.field(canvas, TAPE);
    let half = TAPE.h / 2.0 / KNOT;
    let still = scales.airspeed_from + 80.0;
    canvas.clipped(TAPE, |canvas| {
        ticks(
            canvas,
            scales,
            still,
            [still - half, still + half],
            look.over(WHITE),
        );
    });
    look.cross(canvas, TAPE);
    missing::on_tape(canvas, pt(510.0, 455.0), "IAS");
}

/// The ticks of the part `view` while the pointer is at `airspeed`.
fn ticks(canvas: &mut Canvas<'_>, scales: &Scales, airspeed: f32, view: [f32; 2], colour: Rgba8) {
    scales.ticks(Scale::Airspeed, view, |value, _| {
        let y = height(airspeed, value);
        canvas.line(pt(573.0, y), pt(599.0, y), 3.0, colour);
    });
}

/// Where `value` stands while the pointer is at `airspeed`.
fn height(airspeed: f32, value: f32) -> f32 {
    MIDDLE + (airspeed - value) * KNOT
}

fn scale(canvas: &mut Canvas<'_>, scales: &Scales, airspeed: f32) {
    let half = scales.airspeed_view / 2.0;
    // Where the scale begins the tape stops, and only the pointer goes on.
    let airspeed = airspeed.max(scales.airspeed_from);
    let view = [airspeed - half, airspeed + half];
    ticks(canvas, scales, airspeed, view, WHITE);
    let style = Text::new(FaceId::Flight, 26.7, TAPE_FIGURE).right();
    for marks in scales.of(Scale::Airspeed, Mark::Label) {
        for value in marks.between(view[0], view[1]) {
            canvas.text(
                pt(559.0, height(airspeed, value)),
                style,
                &format!("{value}"),
            );
        }
    }
}

/// The pointer with the airspeed in it. Below the scale it has dashes. Assumed: the original says where
/// the scale begins and not what the pointer has below it.
fn number(canvas: &mut Canvas<'_>, scales: &Scales, airspeed: f64) {
    let (right, tip) = (DRUM.right(), DRUM.right() + 8.0);
    pointer(
        canvas,
        &[
            pt(STILL.x, STILL.y),
            pt(DRUM.x, STILL.y),
            pt(DRUM.x, DRUM.y),
            pt(right, DRUM.y),
            pt(right, MIDDLE - 9.0),
            pt(tip, MIDDLE),
            pt(right, MIDDLE + 9.0),
            pt(right, DRUM.bottom()),
            pt(DRUM.x, DRUM.bottom()),
            pt(DRUM.x, STILL.bottom()),
            pt(STILL.x, STILL.bottom()),
        ],
    );
    let window = |part: Rect, place: f32| Window {
        part,
        x: LAST - place * FIGURE,
        pitch: if place > 0.0 { HIGHER } else { 48.0 },
        style: Text::new(FaceId::Flight, 33.7, WHITE),
    };
    if airspeed < f64::from(scales.airspeed_from) {
        for (part, place) in [(STILL, 2.0), (STILL, 1.0), (DRUM, 0.0)] {
            window(part, place).roll(canvas, [("-".to_owned(), 0.0)].into_iter());
        }
        return;
    }
    let last = lowest(airspeed, 1.0, 10).into_iter();
    let last = last.map(|(figure, above)| (figure.to_string(), above));
    window(DRUM, 0.0).roll(canvas, last);
    for (place, weight) in [(1.0, 10.0), (2.0, 100.0)] {
        let figures = higher(airspeed, weight, 1.0).into_iter();
        let figures = figures.filter_map(|(figure, above)| Some((figure?.to_string(), above)));
        window(STILL, place).roll(canvas, figures);
    }
}

#[cfg(test)]
mod tests;
