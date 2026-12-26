// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The field of a keypad for a number with a unit: 02537-03a#fig-2-6 and 02537-03a#fig-2-56.
//!
//! The figures show it before anything is entered. While digits come they are white, and the last one is lit,
//! as on the other keypads. Basis of that: assumed.

use sim_glass::{Align, Canvas, Rect, Text, pt};
use sim5000_avionics::controller::NumberEntry;

use super::keypad::{DARK, GROUND, LIGHT};
use super::words;
use crate::colours::WHITE;

/// What is lit of a value that is there, at least from its left to its right.
const LIT: f32 = 71.0;
/// The size of the figures and of the unit behind them, and the room that a figure and the unit have.
const FIGURES: [f32; 2] = [20.0, 14.0];
const ROOM: [f32; 2] = [15.0, 24.0];

/// Draws the field at `place`: the value that is `present` lit as a whole, or the digits of the crew.
pub(super) fn draw(
    canvas: &mut Canvas<'_>,
    place: Rect,
    (entry, present): (NumberEntry, Option<u16>),
    unit: &str,
) {
    canvas.rounded(place, 3.0, Some(GROUND), None);
    let number = match entry {
        NumberEntry::Present => present.map(u32::from),
        NumberEntry::Typed(number) => number,
    };
    // Dashes stand for a value that is not there, and nothing for an entry without a digit.
    let is_present = entry == NumberEntry::Present;
    let empty = if is_present { "---" } else { " " };
    let figures = number.map_or_else(|| empty.to_owned(), |number| number.to_string());
    let count = figures.chars().count() as f32;
    let [figure, room] = ROOM;
    let width = (figure * count + room + 6.0).max(LIT);
    let middle = place.centre();
    let right = middle.x + width / 2.0 - 3.0;
    let (top, high) = (place.y + 3.0, place.h - 6.0);
    let last = right - room - figure;
    let lit = if is_present {
        Rect::new(middle.x - width / 2.0, top, width, high)
    } else {
        Rect::new(last, top, figure, high)
    };
    canvas.fill(lit, LIGHT);
    let text = |size, colour| Text {
        colour,
        ..words(size)
    };
    let [large, small] = FIGURES;
    for (back, one) in (0_u8..).zip(figures.chars().rev()) {
        let colour = if is_present || back == 0 { DARK } else { WHITE };
        let at = pt(last + figure / 2.0 - figure * f32::from(back), middle.y);
        canvas.text(at, text(large, colour), one.encode_utf8(&mut [0; 4]));
    }
    let colour = if is_present { DARK } else { WHITE };
    let letters = Text {
        align: Align::Right,
        ..text(small, colour)
    };
    canvas.text(pt(right, middle.y + 2.0), letters, unit);
}
