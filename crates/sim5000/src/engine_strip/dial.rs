// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! A dial with its pointer and the box with the figures below it.

use sim_glass::{Canvas, FaceId, Rect, Rgba8, Text, pt};
use sim5000_avionics::dial::{Band, Dial};
use sim5000_avionics::reading::Reading;

use super::places::DialSize;
use super::value::{Lost, Value};
use super::{LINE, meaning};
use crate::colours::{AMBER, GREEN, RED, WHITE};
use crate::missing::Missing;

// On the multi-function display; in reversion all of it is smaller.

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

/// Draws a reading, with so many decimals, on `dial` with the middle of its scale at `x` and `y`.
pub(super) fn draw(
    canvas: &mut Canvas<'_>,
    [x, y]: [f32; 2],
    size: DialSize,
    dial: &Dial,
    (reading, decimals): (Reading<f64>, usize),
) {
    let half = size.wide / 2.0;
    scale(canvas, [x, y], size.scale, dial);
    let band = meaning(dial, reading);
    let ends = dial.scale.first().zip(dial.scale.last());
    let ends = ends.map_or([0.0; 2], |([least, _], [most, _])| [*least, *most]);
    let room = Rect::new(x - half, y + size.below, size.wide, size.high);
    let value = Value::of(reading, ends, decimals, band);
    let figures = Text::new(FaceId::Flight, size.figures, WHITE);
    value.write(canvas, room, figures, Lost::Cross);
    canvas.frame(room, LINE, WHITE);
    match reading.valid() {
        Some(value) => {
            if let Some(degrees) = dial.degrees(value) {
                let colour = colour(band, WHITE);
                pointer(canvas, [x, y], size.scale, degrees as f32, colour);
            }
        }
        // Without a field: the scale stays what it is.
        None => {
            let field = Rect::new(x - half, y - half, size.wide, size.wide * 0.8);
            Missing::Amber.cross(canvas, field);
        }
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

fn scale(canvas: &mut Canvas<'_>, middle: [f32; 2], size: f32, dial: &Dial) {
    let [x, y] = middle;
    let mut arc = |[radius, width]: [f32; 2], [from, to]: [f64; 2], colour| {
        let sweep = [from, to - from].map(|degrees| (degrees as f32).to_radians());
        canvas.arc(pt(x, y), radius * size, sweep, width * size, colour);
    };
    for (band, sweep) in dial.bands() {
        let usual = if band == Band::Normal { GREEN } else { WHITE };
        arc(EDGE, sweep, WHITE);
        arc(SCALE, sweep, colour(band, usual));
    }
    for (band, [from, _]) in dial.bands() {
        if matches!(band, Band::Caution | Band::Warning) {
            let [inner, outer] =
                [MARK, SCALE[0] + SCALE[1] / 2.0].map(|far| place(middle, from as f32, far * size));
            let ends = [pt(inner[0], inner[1]), pt(outer[0], outer[1])];
            canvas.line(ends[0], ends[1], MARK_WIDTH * size, colour(band, WHITE));
        }
    }
}

fn pointer(canvas: &mut Canvas<'_>, middle: [f32; 2], size: f32, degrees: f32, colour: Rgba8) {
    let pivot = place(middle, degrees, PIVOT * size);
    let tip = place(middle, degrees, TIP * size);
    let thick = THICK * size;
    let [left, right] = [-90.0, 90.0].map(|side| place(pivot, degrees + side, thick));
    canvas.disc(pt(pivot[0], pivot[1]), thick, colour);
    let corners = [left, tip, right].map(|[x, y]| pt(x, y));
    canvas.polygon(&corners, colour);
}
