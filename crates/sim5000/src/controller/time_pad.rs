// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The keypad for the time of the timer. The guide has no picture of it. The places and the looks are those of
//! the keypad for another timer, 02537-03a#fig-4-122, measured there to about a unit.

use sim_glass::{Canvas, Point, Rect, Rgba8, Text, pt};
use sim5000_avionics::controller::{Button, Controller, NumberEntry, TIME_DIGITS, TimeEntry};
use sim5000_avionics::speed_bugs::Speed;

use super::keypad::{DARK, GROUND, LIGHT, backspace, is_on, key};
use super::tiles::plate;
use super::{number_field, words};
use crate::colours::WHITE;

/// The frame round everything.
const FRAME: Rect = Rect::new(35.0, 155.0, 408.0, 373.0);
const EDGE: Rgba8 = Rgba8::rgb(110, 126, 134);
/// The field, the size of its figures, and how much room a digit and a colon have.
const FIELD: Rect = Rect::new(152.0, 169.0, 173.0, 33.0);
const FIGURES: f32 = 20.0;
const DIGIT: f32 = 16.5;
const COLON: f32 = 9.0;
/// 'BKSP'.
const BACK: Rect = Rect::new(364.0, 163.0, 67.0, 65.0);
/// The middle of 1, and from one digit to the next.
const FIRST: Point = Point { x: 148.0, y: 248.0 };
const APART: [f32; 2] = [90.0, 77.5];

/// The middle of each digit: 1, which is the `first`, to 9 in rows of three, and 0 below 8.
pub(super) fn digits(first: Point) -> impl Iterator<Item = (u8, Point)> {
    (0..=9_u8).map(move |digit| {
        let place = if digit == 0 {
            10
        } else {
            digit.saturating_sub(1)
        };
        let [across, down] = [place % 3, place / 3].map(f32::from);
        let middle = pt(first.x + APART[0] * across, first.y + APART[1] * down);
        (digit, middle)
    })
}

/// The button at a place in the contents.
pub(super) fn button_at(at: [f32; 2]) -> Option<Button> {
    button_of(at, FIRST, BACK)
}

/// The button at a place on a keypad with this `first` digit and 'BKSP' at `back`.
pub(super) fn button_of(at: [f32; 2], first: Point, back: Rect) -> Option<Button> {
    let digit = digits(first).find(|(_, middle)| is_on(at, *middle));
    let digit = digit.map(|(digit, _)| Button::Digit(digit));
    digit.or_else(|| super::is_in(back, at).then_some(Button::Backspace))
}

/// Draws the buttons of such a keypad.
pub(super) fn keys(canvas: &mut Canvas<'_>, controller: &Controller, first: Point, back: Rect) {
    for (digit, middle) in digits(first) {
        key(canvas, middle, digit, controller.has(Button::Digit(digit)));
    }
    let colour = plate(canvas, back, controller.has(Button::Backspace));
    backspace(canvas, back, colour, "BKSP");
}

/// Draws the same keypad for `speed`: 02537-03a#fig-2-6.
pub(super) fn draw_speed(
    canvas: &mut Canvas<'_>,
    controller: &Controller,
    speed: Speed,
    entry: NumberEntry,
) {
    canvas.rounded(FRAME, 5.0, None, Some((1.5, EDGE)));
    let present = controller.speed_bugs.value(speed);
    number_field::draw(canvas, FIELD, (entry, present), "KT");
    keys(canvas, controller, FIRST, BACK);
}

/// Draws the keypad with what has been entered.
pub(super) fn draw(canvas: &mut Canvas<'_>, controller: &Controller, entry: TimeEntry) {
    canvas.rounded(FRAME, 5.0, None, Some((1.5, EDGE)));
    let last = TIME_DIGITS.saturating_sub(1);
    let (shown, count, lit) = match entry {
        TimeEntry::Present => (controller.timer.digits(), 0, last),
        TimeEntry::Typed { digits, count } => (Some(digits), count, last),
        TimeEntry::Turned(places) => {
            let digits = places.digits().map(Option::unwrap_or_default);
            (Some(digits), TIME_DIGITS, places.at())
        }
    };
    canvas.rounded(FIELD, 3.0, Some(GROUND), None);
    field(canvas, shown, count, lit);
    keys(canvas, controller, FIRST, BACK);
}

/// The time in the field. The digits of the crew are white and the others dark, and the place where the next
/// one comes in, or which the knobs change, is `lit`. A time without room has dashes.
fn field(canvas: &mut Canvas<'_>, shown: Option<[u8; TIME_DIGITS]>, count: usize, lit: usize) {
    let y = FIELD.centre().y;
    let mut left = FIELD.centre().x - DIGIT * 3.0 - COLON;
    for place in 0..TIME_DIGITS {
        if place == 2 || place == 4 {
            figure(canvas, pt(left + COLON / 2.0, y), DARK, ":");
            left += COLON;
        }
        let from_right = TIME_DIGITS.saturating_sub(place);
        let is_lit = place == lit;
        if is_lit {
            canvas.fill(Rect::new(left, FIELD.y + 3.0, DIGIT, FIELD.h - 6.0), LIGHT);
        }
        let digit = shown.and_then(|digits| digits.get(place).copied());
        let digit = digit.map_or_else(|| "-".to_owned(), |digit| digit.to_string());
        let is_new = from_right <= count && !is_lit;
        let colour = if is_new { WHITE } else { DARK };
        figure(canvas, pt(left + DIGIT / 2.0, y), colour, &digit);
        left += DIGIT;
    }
}

fn figure(canvas: &mut Canvas<'_>, at: Point, colour: Rgba8, text: &str) {
    let style = Text {
        colour,
        ..words(FIGURES)
    };
    canvas.text(at, style, text);
}

#[cfg(test)]
mod tests;
