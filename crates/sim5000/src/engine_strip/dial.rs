// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! A dial with its pointer and the box with the figures below it.

use sim_glass::{Canvas, FaceId, Rect, Rgba8, Text, pt};
use sim5000_avionics::dial::{Band, Dial};
use sim5000_avionics::reading::Reading;

use super::value::{Lost, Value};
use super::{LINE, meaning};
use crate::colours::{AMBER, GREEN, RED, WHITE};
use crate::missing::Missing;

/// Radius of the thin line around the scale, and of the middle of the scale, with their widths.
const EDGE: [f32; 2] = [70.7, 1.3];
const SCALE: [f32; 2] = [65.3, 6.6];
/// From where the mark at the beginning of a caution or a warning goes out to the edge of the scale.
const MARK: f32 = 50.5;
/// How wide a mark is.
const MARK_WIDTH: f32 = 3.7;
/// Where the round end of the pointer is, how thick it is, and where its tip is.
const PIVOT: f32 = 7.0;
const THICK: f32 = 5.8;
const TIP: f32 = 60.0;
/// Height of the figures.
const FIGURES: f32 = 27.6;

/// Draws `reading` on `dial` with the middle of its scale at `x` and `y`, with so many `decimals`.
pub(super) fn draw(
    canvas: &mut Canvas<'_>,
    [x, y]: [f32; 2],
    dial: &Dial,
    reading: Reading<f64>,
    decimals: usize,
) {
    scale(canvas, [x, y], dial);
    let band = meaning(dial, reading);
    let ends = dial.scale.first().zip(dial.scale.last());
    let ends = ends.map_or([0.0; 2], |([least, _], [most, _])| [*least, *most]);
    let room = Rect::new(x - 55.0, y + 39.1, 110.0, 36.3);
    let value = Value::of(reading, ends, decimals, band);
    let figures = Text::new(FaceId::Flight, FIGURES, WHITE);
    value.write(canvas, room, figures, Lost::Cross);
    canvas.frame(room, LINE, WHITE);
    match reading.valid() {
        Some(value) => {
            if let Some(degrees) = dial.degrees(value) {
                pointer(canvas, [x, y], degrees as f32, colour(band, WHITE));
            }
        }
        // Without a field: the scale stays what it is.
        None => Missing::Amber.cross(canvas, Rect::new(x - 55.0, y - 55.0, 110.0, 88.0)),
    }
}

/// The colour of a band; one without a meaning, or a pointer in the normal range, has `usual`.
const fn colour(band: Band, usual: Rgba8) -> Rgba8 {
    match band {
        Band::Plain | Band::Normal => usual,
        Band::Caution => AMBER,
        Band::Warning => RED,
    }
}

/// The place `far` from the middle, `degrees` clockwise from straight up.
fn place([x, y]: [f32; 2], degrees: f32, far: f32) -> [f32; 2] {
    let (sin, cos) = degrees.to_radians().sin_cos();
    [x + far * sin, y - far * cos]
}

fn scale(canvas: &mut Canvas<'_>, middle: [f32; 2], dial: &Dial) {
    let [x, y] = middle;
    let mut arc = |[radius, width]: [f32; 2], [from, to]: [f64; 2], colour| {
        let sweep = [from, to - from].map(|degrees| (degrees as f32).to_radians());
        canvas.arc(pt(x, y), radius, sweep, width, colour);
    };
    for (band, sweep) in dial.bands() {
        let usual = if band == Band::Normal { GREEN } else { WHITE };
        arc(EDGE, sweep, WHITE);
        arc(SCALE, sweep, colour(band, usual));
    }
    for (band, [from, _]) in dial.bands() {
        if matches!(band, Band::Caution | Band::Warning) {
            let [inner, outer] =
                [MARK, SCALE[0] + SCALE[1] / 2.0].map(|far| place(middle, from as f32, far));
            let ends = [pt(inner[0], inner[1]), pt(outer[0], outer[1])];
            canvas.line(ends[0], ends[1], MARK_WIDTH, colour(band, WHITE));
        }
    }
}

fn pointer(canvas: &mut Canvas<'_>, middle: [f32; 2], degrees: f32, colour: Rgba8) {
    let pivot = place(middle, degrees, PIVOT);
    let tip = place(middle, degrees, TIP);
    let [left, right] = [-90.0, 90.0].map(|side| place(pivot, degrees + side, THICK));
    canvas.disc(pt(pivot[0], pivot[1]), THICK, colour);
    let corners = [left, tip, right].map(|[x, y]| pt(x, y));
    canvas.polygon(&corners, colour);
}
