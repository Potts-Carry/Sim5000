// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The screen 'Timer': 02537-03a#fig-1-31. The places are measured there, to about a unit.
//!
//! The button with the time opens a keypad in the original. There is none yet, so it is subdued; the time
//! itself is not.

use sim_glass::{Canvas, Rect, Rgba8, pt};
use sim5000_avionics::controller::Button;
use sim5000_avionics::timer::{Counts, TimerFace};

use super::tiles::{LETTERS, SUBDUED, plate, write};
use crate::colours::{CYAN, GREEN, WHITE};

/// The button with the time.
const TIME: Rect = Rect::new(140.0, 188.0, 200.0, 74.0);
/// The heights of its label and of the time, and the size of the figures.
const NAME: f32 = 210.0;
const FIGURES: f32 = 240.0;
const LARGE: f32 = 16.7;
/// The frame round the two ways to count, its colour, and the height of its name.
const COUNT: Rect = Rect::new(160.5, 302.0, 159.0, 168.0);
const FRAME: Rgba8 = Rgba8::rgb(113, 139, 152);
const COUNT_NAME: f32 = 317.5;
/// From the upper edge of a way to its name and to its bar, and the size of the bar.
const WAY_NAME: f32 = 33.5;
const BAR: Rect = Rect::new(0.0, 53.0, 64.0, 7.0);
/// The bar of the way that is not chosen.
const OFF: Rgba8 = Rgba8::rgb(82, 85, 86);
/// The size of the letters on the buttons at both sides.
const BESIDE: f32 = 17.0;

/// Where a button on this screen is, if it is on it.
pub(super) const fn place(button: Button) -> Option<Rect> {
    Some(match button {
        Button::Count(Counts::Up) => Rect::new(175.0, 329.0, 130.0, 66.0),
        Button::Count(Counts::Down) => Rect::new(175.0, 399.0, 130.0, 66.0),
        Button::Reset => Rect::new(30.0, 378.0, 110.0, 74.0),
        Button::Run => Rect::new(340.0, 378.0, 110.0, 74.0),
        _ => return None,
    })
}

/// Draws the timer that shows `face`.
pub(super) fn draw(canvas: &mut Canvas<'_>, face: TimerFace) {
    let middle = TIME.centre().x;
    plate(canvas, TIME, false);
    let room = TIME.w - 10.0;
    write(canvas, pt(middle, NAME), (LETTERS, SUBDUED), room, "Time");
    let time = time(face.seconds);
    write(canvas, pt(middle, FIGURES), (LARGE, CYAN), room, &time);
    canvas.rounded(COUNT, 5.0, None, Some((1.5, FRAME)));
    let name = pt(COUNT.centre().x, COUNT_NAME);
    write(canvas, name, (LETTERS, WHITE), COUNT.w, "Count");
    for button in Button::TIMER {
        let Some(place) = place(button) else {
            continue;
        };
        plate(canvas, place, true);
        let middle = place.centre();
        if let Button::Count(counts) = button {
            let name = match counts {
                Counts::Up => "Up",
                Counts::Down => "Down",
            };
            let at = pt(middle.x, place.y + WAY_NAME);
            write(canvas, at, (LETTERS, WHITE), place.w, name);
            bar(canvas, middle.x, place.y + BAR.y, counts == face.counts);
        } else {
            let name = match (button, face.runs) {
                (Button::Reset, _) => "Reset",
                (_, true) => "Stop",
                (_, false) => "Start",
            };
            write(canvas, middle, (BESIDE, WHITE), place.w - 10.0, name);
        }
    }
}

/// The bar of a button that is one of several choices, with its middle and its upper edge here.
pub(super) fn bar(canvas: &mut Canvas<'_>, middle: f32, top: f32, is_chosen: bool) {
    let colour = if is_chosen { GREEN } else { OFF };
    let bar = Rect::new(middle - BAR.w / 2.0, top, BAR.w, BAR.h);
    canvas.rounded(bar, 2.0, Some(colour), None);
}

/// `seconds` in hours, minutes and seconds, each with two figures. From a hundred hours on there are dashes:
/// the flight display has no room for more either.
fn time(seconds: u32) -> String {
    let (hours, minutes, seconds) = (seconds / 3_600, seconds / 60 % 60, seconds % 60);
    if hours < 100 {
        format!("{hours:02}:{minutes:02}:{seconds:02}")
    } else {
        "--:--:--".to_owned()
    }
}

#[cfg(test)]
mod tests;
