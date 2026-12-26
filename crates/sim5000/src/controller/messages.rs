// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The screen 'Notifications' with its tab 'System Messages': 02537-03a#fig-a-3.
//!
//! The other tabs of the original belong to systems that this deck does not have. That this one keeps its
//! place without them is assumed.

use sim_glass::{Canvas, Rect, Rgba8, Text, Theme, pt};
use sim5000_avionics::controller::ROWS;
use sim5000_avionics::messages::{Messages, Told};

use super::words;

/// The light line round the list.
const LIST: Rect = Rect::new(107.0, 156.0, 368.0, 375.0);
const LINE: Rgba8 = Rgba8::rgb(200, 235, 247);
/// The ground in it, and the edge of a message that no longer holds.
const GROUND: Rgba8 = Rgba8::rgb(38, 42, 45);
const EDGE: Rgba8 = Rgba8::rgb(81, 96, 102);
/// The colour round a message that holds. It fades towards the middle of its box in so many steps.
const HOLDS: Rgba8 = Rgba8::rgb(5, 148, 180);
const STEPS: u8 = 8;
/// From the edge to where it has faded.
const FADES: f32 = 13.0;
/// The box of the first message, and from one to the next.
const FIRST: Rect = Rect::new(114.0, 160.6, 349.0, 91.0);
const PITCH: f32 = 92.0;
/// From the upper edge of a box to the middle of its title and of the lines below it.
const TITLE: f32 = 16.7;
const LINES: [f32; 2] = [46.2, 66.5];
/// From the left edge of a box to its letters, and what is left free on the right.
const INDENT: f32 = 7.5;
/// The heights of the letters.
const TITLE_LETTERS: f32 = 16.0;
const LETTERS: f32 = 12.5;
/// The tab.
const TAB: Rect = Rect::new(12.0, 234.0, 96.0, 62.0);
const TAB_GROUND: Rgba8 = Rgba8::rgb(214, 237, 245);
const TAB_LETTERS: Rgba8 = Rgba8::rgb(36, 50, 60);
/// The way that the bar has which says what part of a long list is seen. That it is as long as this part is
/// assumed.
const BAR: Rect = Rect::new(466.0, 160.6, 3.4, 367.0);
const BAR_COLOUR: Rgba8 = Rgba8::rgb(195, 203, 205);

/// Draws the messages from the one on that has `above` newer ones.
pub(super) fn draw(canvas: &mut Canvas<'_>, messages: &Messages, above: usize) {
    tab(canvas, messages.active());
    canvas.rounded(LIST, 12.0, Some(GROUND), Some((2.5, LINE)));
    for (row, told) in (0_u8..).zip(messages.list().skip(above).take(ROWS)) {
        let down = PITCH * f32::from(row);
        let place = Rect::new(FIRST.x, FIRST.y + down, FIRST.w, FIRST.h);
        message(canvas, place, told);
    }
    let count = messages.list().count();
    if count > ROWS {
        let part = |of: usize| BAR.h * of as f32 / count as f32;
        let seen = Rect::new(BAR.x, BAR.y + part(above), BAR.w, part(ROWS));
        canvas.fill(seen, BAR_COLOUR);
    }
}

/// The tab, with the number of messages that hold.
fn tab(canvas: &mut Canvas<'_>, active: usize) {
    canvas.fill(TAB, TAB_GROUND);
    let letters = Text {
        colour: TAB_LETTERS,
        ..words(LETTERS)
    };
    let count = format!("({active})");
    let lines = [(244.5, "System"), (264.5, "Messages"), (284.5, &count)];
    for (y, said) in lines {
        canvas.text_within(pt(TAB.centre().x, y), letters, TAB.w - 12.0, said);
    }
}

/// A message in its box: cyan round it while it holds.
fn message(canvas: &mut Canvas<'_>, place: Rect, told: &Told) {
    if told.is_active {
        for step in 0..=STEPS {
            let part = f32::from(step) / f32::from(STEPS);
            canvas.fill(place.inset(FADES * part), Theme::mix(HOLDS, GROUND, part));
        }
    } else {
        canvas.frame(place, 1.0, EDGE);
    }
    let (left, room) = (place.x + INDENT, place.w - 2.0 * INDENT);
    let title = words(TITLE_LETTERS).left();
    canvas.text(pt(left, place.y + TITLE), title, told.message.title());
    let letters = title.sized(LETTERS);
    let said = told.message.to_string();
    for (line, down) in lines(canvas, letters, room, &said).iter().zip(LINES) {
        canvas.text_within(pt(left, place.y + down), letters, room, line);
    }
}

/// `said` in two lines, the first of them as full as `room` lets it be.
fn lines(canvas: &mut Canvas<'_>, letters: Text, room: f32, said: &str) -> [String; 2] {
    let mut lines = [String::new(), String::new()];
    let [first, second] = &mut lines;
    for word in said.split(' ') {
        let longer = if first.is_empty() {
            word.to_owned()
        } else {
            format!("{first} {word}")
        };
        if second.is_empty() && canvas.width(letters, &longer) <= room {
            *first = longer;
        } else {
            if !second.is_empty() {
                second.push(' ');
            }
            second.push_str(word);
        }
    }
    lines
}

#[cfg(test)]
mod tests;
