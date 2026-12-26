// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The screen 'Transponder': 02537-03a#fig-4-53. The places are measured there, to about a unit.
//!
//! 'Auto' and 'TA Only' are for a traffic system, a second transponder and the name of the flight are not here
//! either: their buttons are subdued. The number of the transponder in use is known and is not.

use avionics_base::transponder::Mode;
use sim_glass::{Canvas, Rect, Rgba8, pt};
use sim5000_avionics::controller::{Button, Controller};

use super::tiles::{LETTERS, SUBDUED, plate, write};
use super::timer::bar;
use crate::colours::{CYAN, WHITE};

/// The frame round the modes, its colour, and the middle of its name.
const FRAME: Rect = Rect::new(20.0, 150.0, 225.0, 381.0);
const EDGE: Rgba8 = Rgba8::rgb(88, 97, 101);
const NAME: f32 = 169.0;
/// The size of that name.
const HEADING: f32 = 17.5;
/// The first mode, and from one to the next.
const FIRST: Rect = Rect::new(70.0, 185.0, 125.0, 62.0);
const PITCH: f32 = 68.0;
/// From the upper edge of a mode to its name, to the two lines of a long one, and to its bar.
const LINE: f32 = 27.0;
const LINES: [f32; 2] = [18.5, 35.5];
/// The size of the letters in these two.
const SMALL: f32 = 11.5;
const BAR: f32 = 49.0;
/// The transponder in use, and the name of the flight.
const ACTIVE: Rect = Rect::new(287.0, 215.0, 125.0, 67.0);
const FLIGHT: Rect = Rect::new(260.0, 395.0, 180.0, 67.0);

/// The modes from above, each with the lines of its name. One that this deck does not have has no button.
const MODES: [(&[&str], Option<Button>); 5] = [
    (&["Auto"], None),
    (&["TA Only"], None),
    (
        &["Altitude", "Reporting"],
        Some(Button::Choose(Mode::Altitude)),
    ),
    (&["On"], Some(Button::Choose(Mode::On))),
    (&["Standby"], Some(Button::Choose(Mode::Standby))),
];

fn rows() -> impl Iterator<Item = (&'static [&'static str], Option<Button>, Rect)> {
    let tops = (0_u8..).map(|row| FIRST.y + PITCH * f32::from(row));
    let place = |top| Rect::new(FIRST.x, top, FIRST.w, FIRST.h);
    (MODES.into_iter().zip(tops)).map(move |((name, button), top)| (name, button, place(top)))
}

/// The buttons of this screen that do something.
pub(super) fn places() -> impl Iterator<Item = (Button, Rect)> {
    rows().filter_map(|(_, button, place)| button.map(|button| (button, place)))
}

/// Draws the screen.
pub(super) fn draw(canvas: &mut Canvas<'_>, controller: &Controller) {
    canvas.rounded(FRAME, 3.0, None, Some((1.5, EDGE)));
    let name = pt(FRAME.x + 110.0, NAME);
    write(canvas, name, (HEADING, WHITE), FRAME.w, "XPDR/TCAS Mode");
    let chosen = controller.communication.transponder.mode.known();
    for (name, button, place) in rows() {
        let has = button.is_some_and(|button| controller.has(button));
        let colour = plate(canvas, place, has);
        let (size, lines): (f32, &[f32]) = if name.len() == 1 {
            (LETTERS, &[LINE])
        } else {
            (SMALL, &LINES)
        };
        for (line, down) in name.iter().zip(lines) {
            let at = pt(place.centre().x, place.y + down);
            write(canvas, at, (size, colour), place.w - 8.0, line);
        }
        let is_chosen = chosen.is_some_and(|mode| button == Some(Button::Choose(mode)));
        bar(canvas, place.centre().x, place.y + BAR, is_chosen);
    }
    let number = format!("XPDR{}", controller.communication.transponder_number);
    for (place, name, value) in [
        (ACTIVE, "Active", number.as_str()),
        (FLIGHT, "Flight ID", ""),
    ] {
        plate(canvas, place, false);
        let at = |down| pt(place.centre().x, place.y + down);
        write(canvas, at(17.0), (LETTERS, SUBDUED), place.w - 8.0, name);
        write(canvas, at(47.0), (HEADING, CYAN), place.w - 8.0, value);
    }
}

#[cfg(test)]
mod tests;
