// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The keypad for the code of the transponder: 02537-03a#fig-4-60 and 02537-03a#fig-4-61. The places are
//! measured there, to about a unit.
//!
//! The figures show the field before anything is entered. How it looks while the digits come is assumed: they
//! are white, and the place of the next one is lit.

use sim_glass::{Canvas, Point, Rect, Rgba8, Text, pt};
use sim5000_avionics::controller::{Button, CodeEntry, Controller};

use super::tiles::{LETTERS, plate, write};
use super::words;
use crate::colours::WHITE;

/// The field, its ground, and the size of the digits in it.
const FIELD: Rect = Rect::new(144.0, 180.0, 174.0, 40.0);
pub(super) const GROUND: Rgba8 = Rgba8::rgb(101, 104, 106);
const FIGURES: f32 = 25.5;
/// What is lit in it, with dark digits, and from one digit to the next.
const LIT: Rect = Rect::new(189.0, 184.0, 84.0, 32.0);
pub(super) const LIGHT: Rgba8 = Rgba8::rgb(146, 217, 214);
pub(super) const DARK: Rgba8 = Rgba8::rgb(31, 46, 50);
const PITCH: f32 = 21.0;
/// The first digit of the keypad, how large each is, and from one to the next.
const FIRST: Point = Point { x: 115.0, y: 284.0 };
const RADIUS: f32 = 36.0;
const APART: f32 = 85.0;
const DIGITS: f32 = 30.0;
/// The ground of a digit, and the light on its upper part.
const KEY: [Rgba8; 2] = [Rgba8::rgb(74, 111, 137), Rgba8::rgb(35, 40, 43)];
/// The edge and the letters of a digit that does nothing now.
const SUBDUED: Rgba8 = super::tiles::SUBDUED;
/// The size of the words on the wide buttons.
const WORDS: f32 = 15.0;

/// The middle of each digit.
fn digits() -> impl Iterator<Item = (u8, Point)> {
    (0..=Button::LAST_DIGIT).map(|digit| {
        let [across, down] = [digit % 4, digit / 4].map(|steps| APART * f32::from(steps));
        (digit, pt(FIRST.x + across, FIRST.y + down))
    })
}

/// The buttons with corners.
const PLATES: [(Button, Rect); 3] = [
    (Button::Backspace, Rect::new(331.0, 155.0, 67.0, 66.0)),
    (Button::Identify, Rect::new(91.0, 430.0, 120.0, 66.0)),
    (Button::Visual, Rect::new(261.0, 430.0, 120.0, 66.0)),
];

/// Whether a place is on the round button with this middle.
pub(super) fn is_on([x, y]: [f32; 2], middle: Point) -> bool {
    (x - middle.x).hypot(y - middle.y) <= RADIUS
}

/// The button at a place in the contents. A digit is round.
pub(super) fn button_at(at: [f32; 2]) -> Option<Button> {
    let digit = digits().find(|(_, middle)| is_on(at, *middle));
    digit.map(|(digit, _)| Button::Digit(digit)).or_else(|| {
        let plate = PLATES.iter().find(|(_, place)| super::is_in(*place, at));
        plate.map(|(button, _)| *button)
    })
}

/// Draws the keypad with what has been entered.
pub(super) fn draw(canvas: &mut Canvas<'_>, controller: &Controller, entry: CodeEntry) {
    field(canvas, controller, entry);
    for (digit, middle) in digits() {
        key(canvas, middle, digit, controller.has(Button::Digit(digit)));
    }
    for (button, place) in PLATES {
        let colour = plate(canvas, place, controller.has(button));
        let middle = place.centre().x;
        match button {
            Button::Backspace => backspace(canvas, place, colour, "Bksp"),
            _ => {
                let word = if button == Button::Visual {
                    "VFR"
                } else {
                    "IDENT"
                };
                let at = pt(middle, place.y + 29.0);
                write(canvas, at, (WORDS, colour), place.w - 8.0, word);
            }
        }
    }
}

/// Draws the round button of `digit`.
pub(super) fn key(canvas: &mut Canvas<'_>, middle: Point, digit: u8, has_function: bool) {
    let colour = if has_function { WHITE } else { SUBDUED };
    canvas.disc(middle, RADIUS, KEY[1]);
    canvas.shine(middle, RADIUS, 0.5, KEY);
    canvas.ring(middle, RADIUS - 1.0, 1.5, colour);
    let letters = Text {
        colour,
        ..words(DIGITS)
    };
    canvas.text(middle, letters, &digit.to_string());
}

/// Draws what stands on the button that takes a digit back.
pub(super) fn backspace(canvas: &mut Canvas<'_>, place: Rect, colour: Rgba8, name: &str) {
    let middle = place.centre().x;
    arrow(
        canvas,
        [middle - 21.5, middle + 22.5],
        place.y + 24.0,
        colour,
    );
    let at = pt(middle, place.y + 48.0);
    write(canvas, at, (LETTERS, colour), place.w - 6.0, name);
}

/// An arrow to the left between these ends.
pub(super) fn arrow(canvas: &mut Canvas<'_>, [tip, end]: [f32; 2], y: f32, colour: Rgba8) {
    canvas.line(pt(tip + 10.0, y), pt(end, y), 3.0, colour);
    let head = [pt(tip, y), pt(tip + 14.0, y - 6.0), pt(tip + 14.0, y + 6.0)];
    canvas.polygon(&head, colour);
}

/// The field: the code that is there or was asked for lit as a whole, or the digits of the crew.
fn field(canvas: &mut Canvas<'_>, controller: &Controller, entry: CodeEntry) {
    canvas.rounded(FIELD, 3.0, Some(GROUND), None);
    let figures = |colour| Text {
        colour,
        ..words(FIGURES)
    };
    let whole = match entry {
        CodeEntry::Present => controller.communication.transponder.code.known(),
        CodeEntry::Visual => entry.code(),
        CodeEntry::Typed { digits, .. } => {
            let places = (0_u8..).map(|place| LIT.x + PITCH * f32::from(place));
            let mut next = true;
            for (digit, left) in digits.into_iter().zip(places) {
                if let Some(digit) = digit {
                    let at = pt(left + PITCH / 2.0, FIELD.centre().y);
                    canvas.text(at, figures(WHITE), &digit.to_string());
                } else if core::mem::take(&mut next) {
                    canvas.fill(Rect::new(left, LIT.y, PITCH, LIT.h), LIGHT);
                }
            }
            return;
        }
        CodeEntry::Turned(turned) => {
            let places = (0_u8..).map(|place| LIT.x + PITCH * f32::from(place));
            for (place, (digit, left)) in turned.digits().into_iter().zip(places).enumerate() {
                let is_lit = place == turned.at();
                if is_lit {
                    canvas.fill(Rect::new(left, LIT.y, PITCH, LIT.h), LIGHT);
                }
                if let Some(digit) = digit {
                    let at = pt(left + PITCH / 2.0, FIELD.centre().y);
                    let colour = if is_lit { DARK } else { WHITE };
                    canvas.text(at, figures(colour), &digit.to_string());
                }
            }
            return;
        }
    };
    if let Some(code) = whole {
        let text: String = code.digits().iter().map(u8::to_string).collect();
        canvas.fill(LIT, LIGHT);
        canvas.text(FIELD.centre(), figures(DARK), &text);
    }
}

#[cfg(test)]
mod tests;
