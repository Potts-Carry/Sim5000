// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The screen 'Minimums' and the window with its sources: 02537-03a#fig-2-56. The places and colours are
//! measured there, to about a unit.

use sim_glass::{Canvas, Point, Rect, Rgba8, pt};
use sim5000_avionics::controller::{Button, Controller, NumberEntry};
use sim5000_avionics::minimums::Source;

use super::keypad::DARK;
use super::tiles::{LETTERS, SUBDUED, plate, write};
use super::{number_field, shade, time_pad};
use crate::colours::CYAN;

/// The button of the source, and the middles of its two lines from its upper edge.
const SOURCE: Rect = Rect::new(21.0, 159.0, 150.0, 77.0);
const LINES: [f32; 2] = [23.0, 54.0];
/// 'Charts'.
const CHARTS: Rect = Rect::new(41.0, 418.0, 110.0, 89.0);
/// The field.
const FIELD: Rect = Rect::new(188.0, 169.0, 153.0, 34.0);
/// 'BKSP' and the middle of 1.
const BACK: Rect = Rect::new(366.0, 151.0, 67.0, 66.0);
const FIRST: Point = Point { x: 220.0, y: 262.0 };
/// The size of the source.
const NAME: f32 = 17.5;

/// The window, its ground and its edge.
const WINDOW: Rect = Rect::new(157.0, 173.0, 165.0, 346.0);
const WINDOW_LOOK: [Rgba8; 2] = [Rgba8::rgb(38, 42, 43), Rgba8::rgb(131, 143, 155)];
/// The first source in it, and from one to the next.
const TOP: Rect = Rect::new(167.0, 185.0, 145.0, 71.0);
const PITCH: f32 = 83.0;
/// The light on the source that is chosen, and its edge.
const CHOSEN: [Rgba8; 2] = [Rgba8::rgb(40, 188, 214), Rgba8::rgb(0, 128, 173)];
const CHOSEN_EDGE: Rgba8 = Rgba8::rgb(80, 199, 219);

/// The sources from above. One that this deck does not have has no button.
const SOURCES: [(&str, Option<Source>); 4] = [
    ("Off", Some(Source::Off)),
    ("Baro", Some(Source::Baro)),
    ("Temp Comp", None),
    ("Radio Alt", None),
];

fn sources() -> impl Iterator<Item = (&'static str, Option<Source>, Rect)> {
    let tops = (0_u8..).map(|row| TOP.y + PITCH * f32::from(row));
    let place = |top| Rect::new(TOP.x, top, TOP.w, TOP.h);
    (SOURCES.into_iter().zip(tops)).map(move |((name, source), top)| (name, source, place(top)))
}

/// What a source is called.
pub(super) const fn name(source: Source) -> &'static str {
    match source {
        Source::Off => "Off",
        Source::Baro => "Baro",
    }
}

/// The button of the screen at a place in the contents.
pub(super) fn button_at(at: [f32; 2]) -> Option<Button> {
    let pad = time_pad::button_of(at, FIRST, BACK);
    pad.or_else(|| super::is_in(SOURCE, at).then_some(Button::Source))
}

/// The buttons in the window that do something.
pub(super) fn places() -> impl Iterator<Item = (Button, Rect)> {
    sources().filter_map(|(_, source, place)| source.map(|source| (Button::From(source), place)))
}

/// Draws the screen with what has been entered.
pub(super) fn draw(canvas: &mut Canvas<'_>, controller: &Controller, entry: NumberEntry) {
    let has_source = controller.has(Button::Source);
    let colour = plate(canvas, SOURCE, has_source);
    let value = if has_source { CYAN } else { SUBDUED };
    let source = name(controller.minimums.source());
    let lines = [("Minimums", LETTERS, colour), (source, NAME, value)];
    for ((said, size, colour), down) in lines.into_iter().zip(LINES) {
        let at = pt(SOURCE.centre().x, SOURCE.y + down);
        write(canvas, at, (size, colour), SOURCE.w - 8.0, said);
    }
    let subdued = plate(canvas, CHARTS, false);
    let at = pt(CHARTS.centre().x, CHARTS.y + 68.0);
    write(canvas, at, (LETTERS, subdued), CHARTS.w - 4.0, "Charts");
    let present = Some(controller.minimums.feet());
    number_field::draw(canvas, FIELD, (entry, present), "FT");
    time_pad::keys(canvas, controller, FIRST, BACK);
}

/// Draws the window with the sources.
pub(super) fn window(canvas: &mut Canvas<'_>, chosen: Source) {
    let [ground, edge] = WINDOW_LOOK;
    canvas.rounded(WINDOW, 5.0, Some(ground), Some((1.5, edge)));
    for (name, source, place) in sources() {
        let colour = if source == Some(chosen) {
            canvas.rounded(place, 3.0, Some(CHOSEN[1]), Some((1.5, CHOSEN_EDGE)));
            let inside = Rect::new(place.x + 2.0, place.y + 2.0, place.w - 4.0, place.h - 4.0);
            shade(canvas, inside, CHOSEN);
            DARK
        } else {
            plate(canvas, place, source.is_some())
        };
        write(canvas, place.centre(), (NAME, colour), place.w - 8.0, name);
    }
}

#[cfg(test)]
mod tests;
