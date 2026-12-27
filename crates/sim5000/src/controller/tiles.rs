// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The buttons in the contents of a screen, and the two screens that have nothing but such buttons: the first
//! one and 'Utilities'. The places are measured in 02537-03a#s1-2-home-screen and #s1-2-utilities-screen.
//!
//! The original has a picture above each label. They are not here.

use sim_glass::{Canvas, Point, Rect, Rgba8, Text, pt};
use sim5000_avionics::controller::{Button, Controller, Function, Screen};
use sim5000_avionics::minimums::{Minimums, Source};

use super::keypad::DARK;
use super::{shade, words};
use crate::colours::{CYAN, WHITE};

/// The first button of the first row, and from one to the next to the right and down.
const FIRST: Rect = Rect::new(5.0, 155.0, 110.0, 89.0);
const PITCH: [f32; 2] = [120.0, 95.0];
/// The upper edge of the first row on 'PERF', from one button to the next there, and the box above them:
/// 02537-03a#s1-2-perf-performance-screen.
const OF_PERFORMANCE: f32 = 309.0;
const PERFORMANCE_PITCH: [f32; 2] = [159.0, 125.0];
const DATA: Rect = Rect::new(96.0, 180.0, 286.0, 98.0);
const DATA_EDGE: Rgba8 = Rgba8::rgb(122, 139, 152);
/// From the upper edge of a button to the middle of a label of one line, and of the two lines of a longer one.
const LINE: f32 = 68.0;
const LINES: [f32; 2] = [58.0, 76.0];
/// The same for 'Minimums', with its source and its altitude.
const OF_MINIMUMS: [f32; 3] = [20.5, 43.0, 68.0];
/// The size of the letters. Ours are wider for their height than those of the original; at this size they
/// are as wide, so that every label has room.
pub(super) const LETTERS: f32 = 13.0;
/// The ground of a button, and where the light falls on its upper edge.
const GROUND: Rgba8 = Rgba8::rgb(39, 43, 44);
const LIGHT: Rgba8 = Rgba8::rgb(74, 111, 137);
/// The same light on a button without a function: 02537-03a#fig-1-13.
const DIM: Rgba8 = Rgba8::rgb(47, 66, 75);
/// The edge, the light and the ground of the button whose pane is shown: 02537-03a#s1-2-map-selection-screen.
pub(super) const SHOWN: [Rgba8; 3] = [
    Rgba8::rgb(2, 157, 158),
    Rgba8::rgb(33, 104, 117),
    Rgba8::rgb(32, 64, 64),
];
/// The ground of a window over a screen, and its edge.
const WINDOW: [Rgba8; 2] = [Rgba8::rgb(38, 42, 43), Rgba8::rgb(131, 143, 155)];
/// The light on what is chosen in a window, and its edge.
const CHOSEN: [Rgba8; 2] = [Rgba8::rgb(40, 188, 214), Rgba8::rgb(0, 128, 173)];
const CHOSEN_EDGE: Rgba8 = Rgba8::rgb(80, 199, 219);
/// How far down the light goes.
const FADES: f32 = 19.0;
/// The edge and the letters of a button without a function.
pub(super) const SUBDUED: Rgba8 = Rgba8::rgb(123, 127, 130);

/// Where the button of each function on `screen` is.
pub(super) fn places(screen: Screen) -> impl Iterator<Item = (Function, Rect)> {
    let rows = (0_u8..).zip(Function::rows(screen));
    let (first, [right, down]) = match screen {
        Screen::Performance => (OF_PERFORMANCE, PERFORMANCE_PITCH),
        _ => (FIRST.y, PITCH),
    };
    rows.flat_map(move |(row, functions)| {
        let gaps = functions.len().saturating_sub(1) as f32;
        // Every row has its middle in that of the screen.
        let left = (super::SCREEN.w - FIRST.w - right * gaps) / 2.0;
        let top = first + down * f32::from(row);
        (0_u8..).zip(*functions).map(move |(column, function)| {
            let left = left + right * f32::from(column);
            (*function, Rect::new(left, top, FIRST.w, FIRST.h))
        })
    })
}

/// Draws the buttons of `screen`.
pub(super) fn draw(canvas: &mut Canvas<'_>, screen: Screen, controller: &Controller) {
    if screen == Screen::Performance {
        // It names the data in use, and this deck has none: dashes stand for them. Basis: assumed.
        canvas.rounded(DATA, 4.0, None, Some((1.5, DATA_EDGE)));
        for (said, down) in ["TOLD: ---", "PERF: ---"].into_iter().zip([38.0, 60.0]) {
            let at = pt(DATA.centre().x, DATA.y + down);
            write(canvas, at, (LETTERS, WHITE), DATA.w - 10.0, said);
        }
    }
    for (function, place) in places(screen) {
        let colour = if function == Function::Map && controller.map.is_some() {
            shown(canvas, place)
        } else {
            plate(canvas, place, controller.has(Button::Function(function)))
        };
        if function == Function::Minimums {
            minimums(canvas, place, colour, controller.minimums);
            continue;
        }
        let label = controller.label(function);
        let lines: &[f32] = if label.len() == 1 { &[LINE] } else { &LINES };
        for (line, down) in label.iter().zip(lines) {
            let middle = pt(place.centre().x, place.y + down);
            write(canvas, middle, (LETTERS, colour), place.w - 4.0, line);
        }
    }
}

/// Writes what stands on 'Minimums'. While it is off, dashes stand for the altitude: the crew does not go by
/// one that was set before. Basis of that: assumed.
fn minimums(canvas: &mut Canvas<'_>, place: Rect, colour: Rgba8, set: Minimums) {
    let altitude = match set.source() {
        Source::Off => "_____FT".to_owned(),
        Source::Baro => format!("{}FT", set.feet()),
    };
    let source = super::minimums::name(set.source());
    let lines = [("Minimums", colour), (source, CYAN), (&altitude, CYAN)];
    for ((said, colour), down) in lines.into_iter().zip(OF_MINIMUMS) {
        let at = pt(place.centre().x, place.y + down);
        write(canvas, at, (LETTERS, colour), place.w - 4.0, said);
    }
}

/// Draws a button without its label, and gives the colour of that. One without a function is subdued.
pub(super) fn plate(canvas: &mut Canvas<'_>, place: Rect, has_function: bool) -> Rgba8 {
    let (edge, light) = if has_function {
        (WHITE, LIGHT)
    } else {
        (SUBDUED, DIM)
    };
    face(canvas, place, 1.5, [edge, light, GROUND]);
    edge
}

/// The same for the button whose pane is shown.
fn shown(canvas: &mut Canvas<'_>, place: Rect) -> Rgba8 {
    face(canvas, place, 3.5, SHOWN);
    WHITE
}

/// Draws a button with an edge so `wide`, the light on it and its ground.
fn face(canvas: &mut Canvas<'_>, place: Rect, wide: f32, [edge, light, ground]: [Rgba8; 3]) {
    canvas.rounded(place, 3.0, Some(ground), Some((wide, edge)));
    let lit = Rect::new(place.x + 3.0, place.y + 3.0, place.w - 6.0, FADES);
    shade(canvas, lit, [light, ground]);
}

/// Draws an empty window over a screen.
pub(super) fn window(canvas: &mut Canvas<'_>, place: Rect) {
    let [ground, edge] = WINDOW;
    canvas.rounded(place, 5.0, Some(ground), Some((1.5, edge)));
}

/// Draws what is chosen in a window without its label, and gives the colour of that.
pub(super) fn chosen(canvas: &mut Canvas<'_>, place: Rect) -> Rgba8 {
    let [_, ground] = CHOSEN;
    canvas.rounded(place, 3.0, Some(ground), Some((1.5, CHOSEN_EDGE)));
    let inside = Rect::new(place.x + 2.0, place.y + 2.0, place.w - 4.0, place.h - 4.0);
    shade(canvas, inside, CHOSEN);
    DARK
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
