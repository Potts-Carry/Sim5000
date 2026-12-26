// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The strip of the engine indications at the left of the multi-function display: the engines above, the
//! temperature of the air and the fuel below. Under them is the place of the crew alerts, which are not here
//! yet.
//!
//! Places and sizes are derived: measured in 02537-03a#fig-3-2, to about a unit, with the width of the strip
//! from 02537-03a#fig-3-1. What is assumed says so.

mod dial;
mod value;

use sim_glass::{Canvas, FaceId, LayerId, Rect, Text, pt};
use sim5000_avionics::dial::{Band, Dial};
use sim5000_avionics::reading::Reading;
use sim5000_avionics::strip::{EngineStrip, EngineValues};

use crate::colours::{BLACK, WHITE};
use value::{Ink, Lost, Value};

/// How wide the strip is.
const WIDE: f32 = 418.0;
/// How far down the engines go, and the air and the fuel below them.
const ENGINES: f32 = 530.7;
const FOOT: f32 = 764.5;
/// The line between the air and the fuel.
const BETWEEN: f32 = 163.9;
/// The middle between the two engines, where the names of their values stand.
const NAMES: f32 = 209.2;
/// Middles of the dials.
const DIALS: [f32; 2] = [100.2, 319.3];
/// Right ends of the figures below the dials.
const FIGURES: [f32; 2] = [133.7, 343.8];
/// The middle between the two tanks, and those of the boxes for each.
const FUEL: f32 = 292.2;
const TANKS: [f32; 2] = [213.4, 370.0];
/// Height of the letters of a name, and of the figures of a value.
const LETTERS: f32 = 17.7;
const VALUES: f32 = 22.0;
/// The width of the lines and of the edges of the boxes.
const LINE: f32 = 1.0;

/// Draws the strip.
pub(crate) fn draw(canvas: &mut Canvas<'_>, strip: &EngineStrip) {
    canvas.layer(LayerId::Tapes);
    canvas.fill(Rect::new(0.0, 0.0, WIDE, FOOT), BLACK);
    for (from, to) in [
        (pt(0.0, ENGINES), pt(WIDE, ENGINES)),
        (pt(0.0, FOOT), pt(WIDE, FOOT)),
        (pt(BETWEEN, ENGINES), pt(BETWEEN, FOOT)),
    ] {
        canvas.line(from, to, LINE, WHITE);
    }
    dials(canvas, strip);
    figures(canvas, strip);
    air(canvas, strip);
    fuel(canvas, strip);
}

fn name(canvas: &mut Canvas<'_>, x: f32, y: f32, name: &str) {
    canvas.text(pt(x, y), Text::new(FaceId::Flight, LETTERS, WHITE), name);
}

fn dials(canvas: &mut Canvas<'_>, strip: &EngineStrip) {
    name(canvas, NAMES, 24.2, "N1%");
    name(canvas, NAMES, 226.9, "ITT°C");
    for (x, engine) in DIALS.into_iter().zip(&strip.engines) {
        dial::draw(canvas, [x, 130.4], &strip.fan, engine.fan, 1);
        dial::draw(canvas, [x, 288.1], &strip.turbine, engine.turbine_c, 0);
    }
}

/// A line of figures: its name, how high it stands, how far its figures go and with how many decimals, and
/// what stands there without a value. How far they go is assumed: as far as there is room.
struct Line {
    name: &'static str,
    y: f32,
    most: f64,
    decimals: usize,
    lost: Lost,
    read: fn(&EngineValues) -> Reading<f64>,
}

const LINES: [Line; 4] = [
    Line {
        name: "N2%",
        y: 395.2,
        most: 199.9,
        decimals: 1,
        lost: Lost::Dashes(4),
        read: |engine| engine.core,
    },
    Line {
        name: "OIL PSI",
        y: 432.0,
        most: 999.0,
        decimals: 0,
        lost: Lost::Cross,
        read: |engine| engine.oil_psi,
    },
    Line {
        name: "OIL°C",
        y: 469.3,
        most: 999.0,
        decimals: 0,
        lost: Lost::Cross,
        read: |engine| engine.oil_c,
    },
    Line {
        name: "FUEL PPH",
        y: 506.7,
        most: 9_999.0,
        decimals: 0,
        lost: Lost::Cross,
        read: |engine| engine.fuel_pph,
    },
];

/// The values without a dial. No figure shows any of them in caution or warning, and no limit of theirs is
/// known, so they have none.
fn figures(canvas: &mut Canvas<'_>, strip: &EngineStrip) {
    for line in &LINES {
        name(canvas, NAMES, line.y + 2.0, line.name);
        for (right, engine) in FIGURES.into_iter().zip(&strip.engines) {
            let reading = (line.read)(engine);
            let value = Value::of(reading, [-99.0, line.most], line.decimals, Band::Normal);
            let room = Rect::new(right - 78.0, line.y - 14.0, 80.0, 28.0);
            let style = Text::new(FaceId::Flight, VALUES, WHITE).right();
            value.write(canvas, room, style, line.lost);
        }
    }
}

/// The temperatures of the air. They are always white, and have dashes where there is none.
fn air(canvas: &mut Canvas<'_>, strip: &EngineStrip) {
    let left = Text::new(FaceId::Flight, LETTERS, WHITE).left();
    canvas.text(pt(13.6, 580.6), left, "RAT°C");
    canvas.text(pt(13.6, 646.5), left, "SAT°C");
    // The letters have no triangle.
    let corners = [pt(15.5, 721.0), pt(22.5, 709.0), pt(29.5, 721.0)];
    canvas.outline(&corners, 1.5, WHITE);
    canvas.text(pt(31.0, 712.8), left, "ISA°C");
    let figures = Text::new(FaceId::Flight, VALUES, WHITE).right();
    for (y, reading, signed) in [
        (578.6, strip.ram_air_c, false),
        (644.4, strip.still_air_c, false),
        (710.8, strip.above_standard_c, true),
    ] {
        let mut value = Value::of(reading, [-99.0, 99.0], 0, Band::Plain);
        if signed {
            value = value.signed();
        }
        let room = Rect::new(100.0, y - 14.0, 44.0, 28.0);
        value
            .in_ink(Ink::White)
            .write(canvas, room, figures, Lost::Dashes(3));
    }
}

fn fuel(canvas: &mut Canvas<'_>, strip: &EngineStrip) {
    name(canvas, FUEL, 555.0, "FUEL QTY");
    name(canvas, 213.6, 591.2, "TOT");
    name(canvas, 366.1, 591.5, "LBS");
    name(canvas, FUEL, 724.4, "FUEL°C");
    let all = Rect::new(245.7, 572.0, 91.6, 33.2);
    let [left, right] = TANKS;
    let (top, bottom) = (623.1, 654.1);
    canvas.line(pt(FUEL, all.bottom()), pt(FUEL, top), LINE, WHITE);
    let corners = [
        pt(left, bottom),
        pt(left, top),
        pt(right, top),
        pt(right, bottom),
    ];
    canvas.path(&corners, LINE, WHITE);
    boxed(canvas, all, strip.all_fuel_lb());
    for (x, pounds) in TANKS.into_iter().zip(strip.sides_lb()) {
        boxed(canvas, Rect::new(x - 37.8, bottom, 75.6, 33.5), pounds);
    }
    let figures = Text::new(FaceId::Flight, VALUES, WHITE);
    for (x, reading) in TANKS.into_iter().zip(strip.fuel_c) {
        let value = Value::of(reading, [-99.0, 999.0], 0, Band::Plain).in_ink(Ink::White);
        let room = Rect::new(x - 22.0, 708.3, 44.0, 28.0);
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
