// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The tape of the airspeed at the left, its pointer, and the Mach number below it.
//!
//! Places and sizes are derived: measured in 02537-03a#fig-7-18, #fig-2-3 and #fig-2-1, to about a
//! unit. What is assumed says so.

use sim_glass::{Canvas, FaceId, LayerId, Rect, Text, pt};
use sim5000_avionics::rolling::{higher, lowest};
use sim5000_avionics::scales::{Mark, Scale};

use super::tape::{HIGHER, Outer, Window, film, plate, pointer};
use super::{MIDDLE, Scales};
use crate::colours::{BLACK, TAPE_FIGURE, WHITE};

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

/// The number of the Mach box, which stays for a while once it is there.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Mach {
    there: bool,
}

impl Mach {
    /// The number to show for `mach`. It comes at 0.450 and goes below 0.4. A reading that is missing for a
    /// while shows none and changes nothing: only a number says that the aircraft has become slower.
    pub(super) fn shown(&mut self, mach: Option<f64>) -> Option<f64> {
        let mach = mach?;
        self.there = mach >= if self.there { 0.4 } else { 0.45 };
        self.there.then_some(mach)
    }
}

/// Draws the airspeed in knots, as far as it is known.
pub(super) fn draw(
    canvas: &mut Canvas<'_>,
    scales: &Scales,
    airspeed: Option<f64>,
    mach: Option<f64>,
) {
    canvas.layer(LayerId::Tapes);
    film(canvas, &plate(TAPE, Outer::Left, [true, mach.is_none()]));
    if let Some(airspeed) = airspeed {
        canvas.clipped(TAPE, |canvas| scale(canvas, scales, airspeed as f32));
        number(canvas, scales, airspeed);
    }
    if let Some(mach) = mach {
        canvas.polygon(&plate(MACH, Outer::Left, [false, true]), BLACK);
        let number = format!("{mach:.3}");
        let number = format!("M {}", number.trim_start_matches('0'));
        let style = Text::new(FaceId::Flight, 27.0, WHITE);
        canvas.text(MACH.centre(), style, &number);
    }
}

fn scale(canvas: &mut Canvas<'_>, scales: &Scales, airspeed: f32) {
    let half = scales
        .of(Scale::Airspeed, Mark::View)
        .map(|view| view.every / 2.0);
    let half = half.fold(0.0, f32::max);
    // Where the scale begins the tape stops, and only the pointer goes on.
    let airspeed = airspeed.max(lowest_mark(scales));
    let view = [airspeed - half, airspeed + half];
    let y = |value: f32| MIDDLE + (airspeed - value) * KNOT;
    scales.ticks(Scale::Airspeed, view, |value, _| {
        canvas.line(pt(573.0, y(value)), pt(599.0, y(value)), 3.0, WHITE);
    });
    let style = Text::new(FaceId::Flight, 26.7, TAPE_FIGURE).right();
    for marks in scales.of(Scale::Airspeed, Mark::Label) {
        for value in marks.between(view[0], view[1]) {
            canvas.text(pt(559.0, y(value)), style, &format!("{value}"));
        }
    }
}

/// The airspeed at which the scale begins.
fn lowest_mark(scales: &Scales) -> f32 {
    let mut marks = scales.of(Scale::Airspeed, Mark::Label);
    marks.find_map(|marks| marks.from).unwrap_or_default()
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
    if airspeed < f64::from(lowest_mark(scales)) {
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
