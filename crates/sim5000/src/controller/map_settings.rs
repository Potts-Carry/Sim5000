// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The screen 'Map Settings' and the window 'Map Orientation' over it: 02537-03a#fig-5-8. The places are
//! measured there, to about a unit.
//!
//! Of the settings only what is up is here. The other buttons and the tabs are subdued, and none of the tabs is
//! open.

use sim_glass::{Canvas, Rect, Rgba8, pt};
use sim5000_avionics::controller::{Button, Controller, Zone};
use sim5000_avionics::map::Orientation;

use super::tiles::{self, LETTERS, SUBDUED, plate, write};
use crate::colours::{CYAN, WHITE};

/// What is up, and the two other buttons below it.
const ORIENTATION: Rect = Rect::new(10.0, 162.0, 118.0, 67.0);
const SYNC: Rect = Rect::new(10.0, 239.0, 118.0, 67.0);
const DETAIL: Rect = Rect::new(10.0, 316.0, 118.0, 109.0);
/// From the upper edge of a button to its name and to its value, and the size of the value.
const LINES: [f32; 2] = [20.5, 46.5];
const VALUE: f32 = 15.0;
/// The upper tab, and from one to the next.
const TAB: Rect = Rect::new(151.0, 153.0, 94.0, 67.0);
const TABS: f32 = 77.7;
/// The lines of a name on a tab from its middle.
const HALF: f32 = 11.0;
/// Where the contents of a tab would be.
const PANEL: Rect = Rect::new(247.0, 153.0, 229.0, 376.0);
/// The names of the tabs from above.
const NAMES: [&[&str]; 5] = [
    &["Sensor"],
    &["Inset", "Window"],
    &["Aviation"],
    &["Land"],
    &["Other"],
];

/// The window, the first button in it, and from one to the next.
const WINDOW: Rect = Rect::new(93.0, 162.0, 293.0, 371.0);
const FIRST: Rect = Rect::new(99.0, 168.0, 280.0, 66.0);
const PITCH: f32 = 72.0;
/// The size of the names in it.
const LARGE: f32 = 20.0;

/// What an orientation is called.
const fn name(orientation: Orientation) -> &'static str {
    match orientation {
        Orientation::Heading => "Heading Up",
        Orientation::Track => "Track Up",
        Orientation::North => "North Up",
    }
}

/// Lies over the screen of a controller that is shut out, and the words on it: 02537-03a#fig-1-18. How dense it
/// is is assumed.
const FILM: Rgba8 = Rgba8::rgba(0, 0, 0, 150);
const SHUT_OUT: [(&str, f32); 2] = [("Cross Side TSC in", 279.0), ("Full Screen Mode", 312.0)];
const LOUD: f32 = 18.0;

/// Says that the other controller has the one large pane.
pub(super) fn shut_out(canvas: &mut Canvas<'_>) {
    let (title, contents) = (super::place(Zone::Title), super::place(Zone::Contents));
    let all = Rect::new(title.x, title.y, title.w, title.h + contents.h);
    canvas.fill(all, FILM);
    for (said, y) in SHUT_OUT {
        write(
            canvas,
            pt(all.centre().x, y),
            (LOUD, WHITE),
            all.w - 20.0,
            said,
        );
    }
}

/// Whether a place in the contents is on the button of the orientation.
pub(super) fn is_orientation(at: [f32; 2]) -> bool {
    super::is_in(ORIENTATION, at)
}

fn choices() -> impl Iterator<Item = (Orientation, Rect)> {
    let tops = (0_u8..).map(|row| FIRST.y + PITCH * f32::from(row));
    let place = |top| Rect::new(FIRST.x, top, FIRST.w, FIRST.h);
    Orientation::ALL.into_iter().zip(tops.map(place))
}

/// The buttons in the window.
pub(super) fn places() -> impl Iterator<Item = (Button, Rect)> {
    choices().map(|(orientation, place)| (Button::Align(orientation), place))
}

/// Draws the screen.
pub(super) fn draw(canvas: &mut Canvas<'_>, controller: &Controller) {
    let [name_at, value_at] = LINES;
    let colour = plate(canvas, ORIENTATION, controller.map.is_some());
    let middle = ORIENTATION.centre().x;
    let at = pt(middle, ORIENTATION.y + name_at);
    let room = ORIENTATION.w - 8.0;
    write(canvas, at, (LETTERS, colour), room, "Orientation");
    if let Some(orientation) = controller.map {
        let at = pt(middle, ORIENTATION.y + value_at);
        write(canvas, at, (VALUE, CYAN), room, name(orientation));
    }
    for (place, name) in [(SYNC, "Map Sync"), (DETAIL, "Map Detail")] {
        plate(canvas, place, false);
        let at = pt(place.centre().x, place.y + name_at);
        write(canvas, at, (LETTERS, SUBDUED), room, name);
    }
    canvas.rounded(PANEL, 7.0, None, Some((1.5, SUBDUED)));
    for (row, lines) in (0_u8..).zip(NAMES) {
        let place = Rect::new(TAB.x, TAB.y + TABS * f32::from(row), TAB.w, TAB.h);
        plate(canvas, place, false);
        let first = place.centre().y - HALF * lines.len().saturating_sub(1) as f32;
        for (line, said) in (0_u8..).zip(lines) {
            let at = pt(place.centre().x, first + 2.0 * HALF * f32::from(line));
            write(canvas, at, (LETTERS, SUBDUED), place.w - 8.0, said);
        }
    }
}

/// Draws the window.
pub(super) fn window(canvas: &mut Canvas<'_>, controller: &Controller) {
    tiles::window(canvas, WINDOW);
    for (orientation, place) in choices() {
        let colour = if controller.map == Some(orientation) {
            tiles::chosen(canvas, place)
        } else {
            plate(canvas, place, controller.map.is_some())
        };
        let size = (LARGE, colour);
        write(
            canvas,
            place.centre(),
            size,
            place.w - 8.0,
            name(orientation),
        );
    }
}

#[cfg(test)]
mod tests;
