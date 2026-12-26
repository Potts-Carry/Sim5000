// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The screen 'Speed Bugs': 02537-03a#fig-2-5 and 02537-03a#fig-2-7. The places and colours are measured there,
//! to about a unit. The tab 'Landing' is shown nowhere: it is drawn like the other one.
//!
//! The original can also have a target for the engines behind 'N1%'. It is not here, so that button is subdued.

use sim_glass::{Align, Canvas, Point, Rect, Rgba8, Text, pt};
use sim5000_avionics::controller::{Button, Controller, name};
use sim5000_avionics::speed_bugs::{Phase, Speed};

use super::keypad::DARK;
use super::tiles::{LETTERS, SUBDUED, plate, write};
use super::timer::bar;
use super::words;
use crate::colours::{CYAN, WHITE};

/// The upper tab, and from it to the other one.
const TAB: Rect = Rect::new(70.0, 149.0, 100.0, 68.0);
const TABS: f32 = 77.0;
/// The ground of the open tab and of what belongs to it, that of the other one, and the edge of both.
const OPEN: Rgba8 = Rgba8::rgb(210, 234, 246);
const SHUT: Rgba8 = Rgba8::rgb(141, 173, 204);
const EDGE: Rgba8 = Rgba8::rgb(0, 90, 150);
/// What belongs to the open tab: its light rim and its dark ground.
const RIM: Rect = Rect::new(165.0, 149.0, 303.0, 384.0);
const GROUND: Rect = Rect::new(170.0, 153.0, 294.0, 376.0);
const DARK_GROUND: Rgba8 = Rgba8::rgb(40, 45, 47);
/// 'All On' and 'All Off', and the line below them.
const ALL: [Rect; 2] = [
    Rect::new(181.5, 156.5, 133.5, 65.0),
    Rect::new(317.0, 156.5, 134.5, 65.0),
];
const LINE: Rect = Rect::new(176.0, 224.0, 282.0, 3.0);
/// The frame round the speeds.
const LIST: Rect = Rect::new(175.0, 229.0, 283.0, 294.0);
const LIST_EDGE: Rgba8 = Rgba8::rgb(122, 139, 152);
/// The switch and the value of the first speed, and from one speed to the next.
const SWITCH: Rect = Rect::new(183.5, 237.5, 132.0, 64.0);
const VALUE: Rect = Rect::new(317.0, 237.5, 133.0, 64.0);
const PITCH: f32 = 71.0;
/// From the upper edge of a switch to its name and to its bar, and of a value to its figures.
const NAME: f32 = 26.0;
const BAR: f32 = 49.0;
const FIGURES: f32 = 32.5;
/// The left end of the figures from that of the button, their size and that of the unit.
const LEFT: f32 = 30.0;
const SIZES: [f32; 2] = [17.0, 12.0];
/// 'N1%' and 'Restore All Defaults'.
const TARGET: Rect = Rect::new(11.5, 375.5, 138.0, 64.0);
const RESTORE: Rect = Rect::new(11.5, 452.5, 138.0, 64.0);
const LINES: [f32; 2] = [18.5, 46.0];
/// The size of the words on the wide buttons.
const WORDS: f32 = 16.5;

fn tabs() -> [(Phase, Rect); 2] {
    let lower = Rect::new(TAB.x, TAB.y + TABS, TAB.w, TAB.h);
    [(Phase::Takeoff, TAB), (Phase::Landing, lower)]
}

/// The speeds of `phase` from above, each with its switch and its value.
fn rows(phase: Phase) -> impl Iterator<Item = (Speed, [Rect; 2])> {
    let down = (0_u8..).map(|row| PITCH * f32::from(row));
    (phase.speeds().iter().zip(down)).map(|(speed, down)| {
        let places = [SWITCH, VALUE].map(|one| Rect::new(one.x, one.y + down, one.w, one.h));
        (*speed, places)
    })
}

/// Every button of the screen, with the tab for `phase` open.
pub(super) fn places(phase: Phase) -> impl Iterator<Item = (Button, Rect)> {
    let [on, off] = ALL;
    let tabs = tabs().map(|(phase, place)| (Button::Tab(phase), place));
    let wide = [
        (Button::All(true), on),
        (Button::All(false), off),
        (Button::Restore, RESTORE),
    ];
    let rows = rows(phase).flat_map(|(speed, [switch, value])| {
        [
            (Button::Switch(speed), switch),
            (Button::Speed(speed), value),
        ]
    });
    tabs.into_iter().chain(wide).chain(rows)
}

/// Draws the screen with the tab for `phase` open.
pub(super) fn draw(canvas: &mut Canvas<'_>, controller: &Controller, phase: Phase) {
    canvas.rounded(RIM, 9.0, Some(OPEN), Some((1.5, EDGE)));
    for (one, place) in tabs() {
        let ground = if one == phase { OPEN } else { SHUT };
        canvas.rounded(place, 4.0, Some(ground), Some((1.5, EDGE)));
        if one == phase {
            // It has no edge towards what belongs to it.
            let seam = Rect::new(RIM.x - 2.0, place.y + 2.0, 8.0, place.h - 4.0);
            canvas.fill(seam, OPEN);
        }
        let name = match one {
            Phase::Takeoff => "Takeoff",
            Phase::Landing => "Landing",
        };
        let at = pt(place.x + 48.0, place.centre().y);
        write(canvas, at, (LETTERS, DARK), 88.0, name);
    }
    canvas.rounded(GROUND, 7.0, Some(DARK_GROUND), None);
    for (on, place) in [true, false].into_iter().zip(ALL) {
        let colour = plate(canvas, place, controller.has(Button::All(on)));
        let name = if on { "All On" } else { "All Off" };
        write(canvas, place.centre(), (WORDS, colour), place.w - 8.0, name);
    }
    canvas.fill(LINE, WHITE);
    canvas.rounded(LIST, 4.0, None, Some((1.5, LIST_EDGE)));
    for (speed, places) in rows(phase) {
        row(canvas, controller, speed, places);
    }
    aside(canvas, controller);
}

/// Draws the switch of `speed` and its value.
fn row(canvas: &mut Canvas<'_>, controller: &Controller, speed: Speed, [switch, value]: [Rect; 2]) {
    let colour = plate(canvas, switch, controller.has(Button::Switch(speed)));
    let middle = switch.centre().x;
    let at = pt(middle, switch.y + NAME);
    write(canvas, at, (WORDS, colour), switch.w - 8.0, name(speed));
    let bugs = &controller.speed_bugs;
    bar(canvas, middle, switch.y + BAR, bugs.is_on(speed));
    let is_button = controller.has(Button::Speed(speed));
    if is_button {
        plate(canvas, value, true);
    }
    let at = pt(value.x + LEFT, value.y + FIGURES);
    let Some(knots) = bugs.value(speed) else {
        canvas.text(at, text(SIZES[0]).left(), "---");
        return;
    };
    let runs = [
        (text(SIZES[0]), &*knots.to_string()),
        (text(SIZES[1]), "KT"),
    ];
    canvas.runs(at, Align::Left, &runs);
    if is_button {
        // Every value comes from the crew: nothing works them out here.
        pencil(canvas, pt(value.x + 110.0, value.y + FIGURES));
    }
}

const fn text(size: f32) -> Text {
    words(size).coloured(CYAN)
}

/// The sign of a value that the crew has entered.
fn pencil(canvas: &mut Canvas<'_>, middle: Point) {
    let along = |x: f32, y: f32| pt(middle.x + x, middle.y + y);
    canvas.line(along(-5.0, 5.0), along(7.0, -7.0), 4.5, CYAN);
    let tip = [along(-9.0, 9.0), along(-6.6, 3.4), along(-3.4, 6.6)];
    canvas.polygon(&tip, WHITE);
}

/// Draws the buttons beside the tabs.
fn aside(canvas: &mut Canvas<'_>, controller: &Controller) {
    plate(canvas, TARGET, false);
    let restore = plate(canvas, RESTORE, controller.has(Button::Restore));
    for (place, lines, colour) in [
        (TARGET, ["N1%", "---"], SUBDUED),
        (RESTORE, ["Restore All", "Defaults"], restore),
    ] {
        for (line, down) in lines.into_iter().zip(LINES) {
            let at = pt(place.centre().x, place.y + down);
            write(canvas, at, (WORDS, colour), place.w - 6.0, line);
        }
    }
}

#[cfg(test)]
mod tests;
