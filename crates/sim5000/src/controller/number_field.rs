// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The field of a keypad for a number with a unit: 02537-03a#fig-2-6 and 02537-03a#fig-2-56.
//!
//! The figures show it before anything is entered. While digits come they are white, and the last one is lit,
//! as on the other keypads. While the right knobs enter them the place is lit that they change. Basis of both:
//! assumed.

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
    let is_present = entry == NumberEntry::Present;
    let (figures, lit_back) = figures(entry, present);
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
        Rect::new(last - figure * f32::from(lit_back), top, figure, high)
    };
    canvas.fill(lit, LIGHT);
    let text = |size, colour| Text {
        colour,
        ..words(size)
    };
    let [large, small] = FIGURES;
    for (back, one) in (0_u8..).zip(figures.chars().rev()) {
        let colour = if is_present || back == lit_back {
            DARK
        } else {
            WHITE
        };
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

/// What stands in the field before the unit, and how many figures stand behind the lit one. Dashes stand for a
/// value that is not there, and a blank for a digit that is still to come.
fn figures(entry: NumberEntry, present: Option<u16>) -> (String, u8) {
    let written = |number: Option<u32>, empty: &str| {
        number.map_or_else(|| empty.to_owned(), |number| number.to_string())
    };
    match entry {
        NumberEntry::Present => (written(present.map(u32::from), "---"), 0),
        NumberEntry::Typed(number) => (written(number, " "), 0),
        NumberEntry::Turned(places) => {
            let digits = places.digits().into_iter().flatten();
            let mut figures: String = digits.map(|digit| digit.to_string()).collect();
            if figures.len() == places.at() {
                figures.push(' ');
            }
            let behind = figures.len().saturating_sub(places.at()).saturating_sub(1);
            (figures, u8::try_from(behind).unwrap_or_default())
        }
    }
}
