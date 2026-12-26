// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The strip of the engine indications: the engines, the temperature of the air and the fuel. It has one form
//! for the multi-function display and one for a display in reversion. The crew alerts have a place in it and
//! are not here yet.
//!
//! Places and sizes are derived: measured in the figures, to about a unit. What is assumed says so.

mod dial;
mod places;
mod value;

use sim_glass::{Canvas, FaceId, LayerId, Rect, Text, pt};
use sim5000_avionics::dial::{Band, Dial};
use sim5000_avionics::reading::Reading;
use sim5000_avionics::strip::{EngineStrip, EngineValues};

use crate::colours::{BLACK, WHITE};
use crate::missing::Missing;
use places::{Air, Fuel};
pub(crate) use places::{CONDENSED, NORMAL, Places};
use value::{Ink, Lost, Value};

/// Height of the letters of a name, and of the figures of a value.
const LETTERS: f32 = 17.7;
const VALUES: f32 = 22.0;
/// The width of the lines and of the edges of the boxes.
const LINE: f32 = 1.0;

/// Draws the strip in one of its forms.
pub(crate) fn draw(canvas: &mut Canvas<'_>, places: &Places, strip: &EngineStrip) {
    canvas.layer(LayerId::Tapes);
    canvas.fill(places.whole, BLACK);
    for [from, to] in places.lines {
        canvas.line(*from, *to, LINE, WHITE);
    }
    dials(canvas, places, strip);
    figures(canvas, places, strip);
    air(canvas, &places.air, strip);
    fuel(canvas, &places.fuel, strip);
}

/// Crosses out all of it, when it cannot be drawn.
pub(crate) fn cross_out(canvas: &mut Canvas<'_>, places: &Places) {
    canvas.layer(LayerId::Failure);
    Missing::Amber.field(canvas, places.whole);
    Missing::Amber.cross(canvas, places.whole);
}

fn name(canvas: &mut Canvas<'_>, x: f32, y: f32, name: &str) {
    canvas.text(pt(x, y), Text::new(FaceId::Flight, LETTERS, WHITE), name);
}

fn dials(canvas: &mut Canvas<'_>, places: &Places, strip: &EngineStrip) {
    let ([fan_name, fan], [turbine_name, turbine]) = (places.fan, places.turbine);
    name(canvas, places.names, fan_name, "N1%");
    name(canvas, places.names, turbine_name, "ITT°C");
    let size = places.dial;
    for (x, engine) in places.dials.into_iter().zip(&strip.engines) {
        dial::draw(canvas, [x, fan], size, &strip.fan, (engine.fan, 1));
        let degrees = (engine.turbine_c, 0);
        dial::draw(canvas, [x, turbine], size, &strip.turbine, degrees);
    }
}

/// A line of figures: its name, how far its figures go and with how many decimals, and what stands there
/// without a value. How far they go is assumed: as far as there is room.
struct Line {
    name: &'static str,
    most: f64,
    decimals: usize,
    lost: Lost,
    read: fn(&EngineValues) -> Reading<f64>,
}

const LINES: [Line; 4] = [
    Line {
        name: "N2%",
        most: 199.9,
        decimals: 1,
        lost: Lost::Dashes(4),
        read: |engine| engine.core,
    },
    Line {
        name: "OIL PSI",
        most: 999.0,
        decimals: 0,
        lost: Lost::Cross,
        read: |engine| engine.oil_psi,
    },
    Line {
        name: "OIL°C",
        most: 999.0,
        decimals: 0,
        lost: Lost::Cross,
        read: |engine| engine.oil_c,
    },
    Line {
        name: "FUEL PPH",
        most: 9_999.0,
        decimals: 0,
        lost: Lost::Cross,
        read: |engine| engine.fuel_pph,
    },
];

/// The values without a dial. No figure shows any of them in caution or warning, and no limit of theirs is
/// known, so they have none.
fn figures(canvas: &mut Canvas<'_>, places: &Places, strip: &EngineStrip) {
    for (y, line) in places.rows.into_iter().zip(&LINES) {
        name(canvas, places.names, y + 2.0, line.name);
        for (right, engine) in places.figures.into_iter().zip(&strip.engines) {
            let reading = (line.read)(engine);
            let value = Value::of(reading, [-99.0, line.most], line.decimals, Band::Normal);
            let room = Rect::new(right + 2.0 - places.room, y - 14.0, places.room, 28.0);
            let style = Text::new(FaceId::Flight, VALUES, WHITE).right();
            value.write(canvas, room, style, line.lost);
        }
    }
}

/// The temperatures of the air. They are always white, and have dashes where there is none.
fn air(canvas: &mut Canvas<'_>, places: &Air, strip: &EngineStrip) {
    let left = Text::new(FaceId::Flight, LETTERS, WHITE).left();
    let [ram, still, [above, _]] = places.rows;
    let x = places.names;
    canvas.text(pt(x, ram[0]), left, "RAT°C");
    canvas.text(pt(x, still[0]), left, "SAT°C");
    // The letters have no triangle.
    let foot = above + 8.2;
    let corners = [
        pt(x + 1.9, foot),
        pt(x + 8.9, foot - 12.0),
        pt(x + 15.9, foot),
    ];
    canvas.outline(&corners, 1.5, WHITE);
    canvas.text(pt(x + 17.4, above), left, "ISA°C");
    let figures = Text::new(FaceId::Flight, VALUES, WHITE).right();
    let readings = [
        (strip.ram_air_c, false),
        (strip.still_air_c, false),
        (strip.above_standard_c, true),
    ];
    for ([_, y], (reading, signed)) in places.rows.into_iter().zip(readings) {
        let mut value = Value::of(reading, [-99.0, 99.0], 0, Band::Plain);
        if signed {
            value = value.signed();
        }
        let room = Rect::new(places.figures - 42.0, y - 14.0, 44.0, 28.0);
        value
            .in_ink(Ink::White)
            .write(canvas, room, figures, Lost::Dashes(3));
    }
}

fn fuel(canvas: &mut Canvas<'_>, places: &Fuel, strip: &EngineStrip) {
    let middle = places.middle;
    let [name_y, y] = places.temperatures;
    name(canvas, middle, places.title, "FUEL QTY");
    name(canvas, places.name.x, places.name.y, "TOT");
    name(canvas, places.unit.x, places.unit.y, "LBS");
    name(canvas, middle, name_y, "FUEL°C");
    let [left, right] = places.tanks;
    let ([top, wide, high], branch) = (places.boxes, places.branch);
    let foot = places.all.bottom();
    canvas.line(pt(middle, foot), pt(middle, branch), LINE, WHITE);
    let corners = [
        pt(left, top),
        pt(left, branch),
        pt(right, branch),
        pt(right, top),
    ];
    canvas.path(&corners, LINE, WHITE);
    boxed(canvas, places.all, strip.all_fuel_lb());
    for (x, pounds) in places.tanks.into_iter().zip(strip.sides_lb()) {
        let room = Rect::new(x - wide / 2.0, top, wide, high);
        boxed(canvas, room, pounds);
    }
    let figures = Text::new(FaceId::Flight, VALUES, WHITE);
    for (x, reading) in places.tanks.into_iter().zip(strip.fuel_c) {
        let value = Value::of(reading, [-99.0, 999.0], 0, Band::Plain).in_ink(Ink::White);
        let room = Rect::new(x - 22.0, y - 14.0, 44.0, 28.0);
        value.write(canvas, room, figures, Lost::Cross);
    }
}

/// Pounds of fuel in a box. That they are whole pounds is assumed; the original has whole tens in every
/// figure and does not say more.
fn boxed(canvas: &mut Canvas<'_>, room: Rect, pounds: Reading<f64>) {
    let value = Value::of(pounds, [0.0, 99_999.0], 0, Band::Normal);
    let figures = Text::new(FaceId::Flight, VALUES, WHITE);
    value.write(canvas, room, figures, Lost::Cross);
    canvas.frame(room, LINE, WHITE);
}

/// What `value` means on `dial`.
fn meaning(dial: &Dial, reading: Reading<f64>) -> Band {
    reading
        .valid()
        .map_or(Band::Plain, |value| dial.band(value))
}

#[cfg(test)]
mod tests;
