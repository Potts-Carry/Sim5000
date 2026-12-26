// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The buttons in the contents of a screen, and the two screens that have nothing but such buttons: the first
//! one and 'Utilities'. The places are measured in 02537-03a#s1-2-home-screen and #s1-2-utilities-screen.
//!
//! The original has a picture above each label. They are not here.

use sim_glass::{Canvas, Point, Rect, Rgba8, Text, pt};
use sim5000_avionics::controller::{Function, Screen};

use super::{shade, words};
use crate::colours::WHITE;

/// The first button of the first row, and from one to the next to the right and down.
const FIRST: Rect = Rect::new(5.0, 155.0, 110.0, 89.0);
const PITCH: [f32; 2] = [120.0, 95.0];
/// From the upper edge of a button to the middle of a label of one line, and of the two lines of a longer one.
const LINE: f32 = 68.0;
const LINES: [f32; 2] = [58.0, 76.0];
/// The same for 'Minimums', which has its lines at the top.
const AT_TOP: [f32; 2] = [20.5, 43.0];
/// The size of the letters. Ours are wider for their height than those of the original; at this size they
/// are as wide, so that every label has room.
pub(super) const LETTERS: f32 = 13.0;
/// The ground of a button, and where the light falls on its upper edge.
const GROUND: Rgba8 = Rgba8::rgb(39, 43, 44);
const LIGHT: Rgba8 = Rgba8::rgb(74, 111, 137);
/// The same light on a button without a function: 02537-03a#fig-1-13.
const DIM: Rgba8 = Rgba8::rgb(47, 66, 75);
/// How far down the light goes.
const FADES: f32 = 19.0;
/// The edge and the letters of a button without a function.
pub(super) const SUBDUED: Rgba8 = Rgba8::rgb(123, 127, 130);

/// Where the button of each function on `screen` is.
pub(super) fn places(screen: Screen) -> impl Iterator<Item = (Function, Rect)> {
    let rows = (0_u8..).zip(Function::rows(screen));
    rows.flat_map(|(row, functions)| {
        let gaps = functions.len().saturating_sub(1) as f32;
        // Every row has its middle in that of the screen.
        let left = (super::SCREEN.w - FIRST.w - PITCH[0] * gaps) / 2.0;
        let top = FIRST.y + PITCH[1] * f32::from(row);
        (0_u8..).zip(*functions).map(move |(column, function)| {
            let left = left + PITCH[0] * f32::from(column);
            (*function, Rect::new(left, top, FIRST.w, FIRST.h))
        })
    })
}

/// Draws the buttons of `screen`.
pub(super) fn draw(canvas: &mut Canvas<'_>, screen: Screen) {
    for (function, place) in places(screen) {
        let colour = plate(canvas, place, function.opens().is_some());
        let label = function.label();
        let lines: &[f32] = match (function, label.len()) {
            (Function::Minimums, _) => &AT_TOP,
            (_, 1) => &[LINE],
            _ => &LINES,
        };
        for (line, down) in label.iter().zip(lines) {
            let middle = pt(place.centre().x, place.y + down);
            write(canvas, middle, (LETTERS, colour), place.w - 4.0, line);
        }
    }
}

/// Draws a button without its label, and gives the colour of that. One without a function is subdued.
pub(super) fn plate(canvas: &mut Canvas<'_>, place: Rect, has_function: bool) -> Rgba8 {
    let (edge, light) = if has_function {
        (WHITE, LIGHT)
    } else {
        (SUBDUED, DIM)
    };
    canvas.rounded(place, 3.0, Some(GROUND), Some((1.5, edge)));
    let lit = Rect::new(place.x + 3.0, place.y + 3.0, place.w - 6.0, FADES);
    shade(canvas, lit, [light, GROUND]);
    edge
}

/// Writes `said` round `middle`, no wider than `room`.
pub(super) fn write(
    canvas: &mut Canvas<'_>,
    middle: Point,
    (size, colour): (f32, Rgba8),
    room: f32,
    said: &str,
) {
    let letters = Text {
        colour,
        ..words(size)
    };
    canvas.text_within(middle, letters, room, said);
}

#[cfg(test)]
mod tests;
