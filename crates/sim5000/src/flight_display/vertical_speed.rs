// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The scale of the vertical speed at the right edge of the altitude, which stands still, and its
//! pointer.
//!
//! Places and sizes are derived: measured in 02537-03a#fig-2-17, #fig-2-59 and #fig-2-62, to about a
//! unit. What is assumed says so.

use sim_glass::{Canvas, FaceId, LayerId, Rect, Rgba8, Text, polar, pt};
use sim5000_avionics::scales::{Mark, Scale};

use super::tape::film;
use super::{MIDDLE, Scales};
use crate::colours::{BLACK, TAPE_FIGURE, WHITE};
use crate::missing::Missing;

/// Left edge of the scale, and its right one.
const LEFT: f32 = 1477.0;
const RIGHT: f32 = 1560.0;
/// All of it.
pub(super) const WHOLE: Rect = Rect::new(LEFT, 179.5, RIGHT - LEFT, 461.5);
/// Units for a foot a minute.
const RATE: f32 = 0.0338;
/// Width of the ticks, and of the mark at zero.
const LINE: f32 = 3.0;
const ZERO: f32 = 3.5;
/// How far the slanted part of the pointer goes. It is parallel to the mark at zero: 02537-03a#fig-2-59.
const SLANT: f32 = 28.0;
/// Half the height of the pointer.
const HALF: f32 = 15.5;
/// The rate from which on it stands in the pointer: 02537-03a#s2-1-vertical-speed-indicator-vsi.
const FIGURES_ABOVE: f32 = 100.0;
/// Steps of the rate in the pointer. Inferred from the values in the figures, '-850' in
/// 02537-03a#fig-2-2, '950' in #fig-7-18 and '-800' in #fig-2-14; no text names a step.
const STEP: f32 = 50.0;

/// The greatest rate that has room in the pointer.
const GREATEST: f64 = 99_950.0;

/// Draws the scale with the pointer for `rate` in feet a minute, or what stands in its place.
pub(super) fn draw(canvas: &mut Canvas<'_>, scales: &Scales, rate: Option<f64>) {
    canvas.layer(LayerId::Tapes);
    let end = scales.vertical_speed_end;
    let rate = rate.filter(|rate| rate.abs() <= GREATEST);
    let Some(rate) = rate.map(|rate| rate as f32) else {
        without(canvas, scales, end);
        return;
    };
    ground(canvas);
    ticks(canvas, scales, end, WHITE);
    let style = Text::new(FaceId::Flight, 21.7, TAPE_FIGURE);
    for marks in scales.of(Scale::VerticalSpeed, Mark::Label) {
        for rate in marks.between(-end, end).filter(|rate| *rate != 0.0) {
            let thousands = format!("{}", rate.abs() / 1_000.0);
            canvas.text(pt(1521.0, height(rate)), style, &thousands);
        }
    }
    // The pointer lies over it: 02537-03a#fig-2-2.
    zero(canvas, WHITE);
    pointer(canvas, rate, height(rate.clamp(-end, end)));
}

/// The crossed-out scale. The mark at zero stands in it, but no pointer.
fn without(canvas: &mut Canvas<'_>, scales: &Scales, end: f32) {
    let look = Missing::Amber;
    look.field(canvas, WHOLE);
    ticks(canvas, scales, end, look.over(WHITE));
    zero(canvas, look.over(WHITE));
    look.cross(canvas, WHOLE);
}

/// The mark at zero, which stays there while the pointer moves.
fn zero(canvas: &mut Canvas<'_>, colour: Rgba8) {
    let tip = pt(1479.0, MIDDLE);
    for side in [-17.0, 17.0] {
        canvas.line(tip, pt(1509.0, MIDDLE + side), ZERO, colour);
    }
}

/// Where `rate` stands.
fn height(rate: f32) -> f32 {
    MIDDLE - rate * RATE
}

fn ticks(canvas: &mut Canvas<'_>, scales: &Scales, end: f32, colour: Rgba8) {
    scales.ticks(Scale::VerticalSpeed, [-end, end], |rate, mark| {
        // Zero has the notch.
        if rate != 0.0 {
            let (right, y) = (
                if mark == Mark::Major { 1502.0 } else { 1495.0 },
                height(rate),
            );
            canvas.line(pt(1480.0, y), pt(right, y), LINE, colour);
        }
    });
}

/// The film under the scale.
fn ground(canvas: &mut Canvas<'_>) {
    let corner = |y: f32, from: f32| {
        [0.0, 0.25, 0.5, 0.75, 1.0].map(|step| {
            polar(
                pt(RIGHT - 15.0, y),
                15.0,
                (from + step) * std::f32::consts::FRAC_PI_2,
            )
        })
    };
    let mut outline = vec![pt(LEFT, 179.5)];
    outline.extend(corner(194.5, 0.0));
    // The notch in which the pointer rests at zero.
    outline.extend([pt(RIGHT, 364.0), pt(LEFT + 4.0, MIDDLE), pt(RIGHT, 457.0)]);
    outline.extend(corner(626.0, 1.0));
    outline.push(pt(LEFT, 641.0));
    film(canvas, &outline);
}

fn pointer(canvas: &mut Canvas<'_>, rate: f32, y: f32) {
    let (tip, right) = (1478.0, 1578.5);
    let corners = [
        pt(tip, y),
        pt(tip + SLANT, y - HALF),
        pt(right, y - HALF),
        pt(right, y + HALF),
        pt(tip + SLANT, y + HALF),
    ];
    canvas.polygon(&corners, BLACK);
    if rate.abs() > FIGURES_ABOVE {
        let shown = (rate / STEP).round() * STEP;
        let style = Text::new(FaceId::Flight, 21.7, WHITE).right();
        canvas.text(pt(1574.0, y), style, &format!("{shown}"));
    }
}

#[cfg(test)]
mod tests;
