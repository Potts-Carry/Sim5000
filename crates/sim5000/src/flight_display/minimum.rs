// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The minimum altitude: its box at the lower left of the altimeter, and its bug on the tape.
//!
//! Places and sizes are derived: the box was measured in 02537-03a#fig-2-2, the bug in #fig-2-55, to about a
//! unit.

use sim_glass::{Align, Canvas, FaceId, LayerId, Rect, Rgba8, Text, pt};
use sim5000_avionics::minimums::Look;

use crate::colours::{AMBER, BOX, CYAN, WHITE};

/// The box.
pub(super) const WHOLE: Rect = Rect::new(1148.0, 670.0, 158.0, 43.5);
/// The left end of its name, and the middle and the size of the letters of each line.
const NAME: f32 = 1153.0;
const LINES: [([f32; 2], &str); 2] = [([681.0, 11.7], "BARO"), ([700.5, 17.0], "MIN")];
/// The right end of its figures and their middle, their size and that of the unit.
const FIGURES: [f32; 2] = [1303.0, 691.5];
const SIZES: [f32; 2] = [21.7, 15.5];
/// The room for figures and unit. Five figures are lower to stay in it, since those of the original are
/// narrower.
const ROOM: f32 = 99.0;

/// The bug is a line with a tip in its middle that points to the left: where the line and the tip are, half of
/// the line, half of the opening at the tip, and how wide the line is.
const LINE: f32 = 1344.0;
const TIP: f32 = 1332.0;
const HALF: f32 = 31.5;
const OPENING: f32 = 9.0;
const WIDTH: f32 = 4.5;

/// The colour of figures and bug.
const fn ink(look: Look) -> Rgba8 {
    match look {
        Look::Plain => CYAN,
        Look::Near => WHITE,
        Look::Reached => AMBER,
    }
}

/// Draws the box with the minimum in feet.
pub(super) fn draw(canvas: &mut Canvas<'_>, (feet, look): (u16, Look)) {
    canvas.layer(LayerId::Annunciation);
    canvas.fill(WHOLE, BOX);
    for ([y, size], word) in LINES {
        let style = Text::new(FaceId::Flight, size, WHITE).left();
        canvas.text(pt(NAME, y), style, word);
    }
    let figures = feet.to_string();
    let [large, small] = SIZES.map(|size| Text::new(FaceId::Flight, size, ink(look)));
    let wide = canvas.width(large, &figures) + canvas.width(small, "FT");
    let share = (ROOM / wide).min(1.0);
    let [x, y] = FIGURES;
    let runs = [(large, &*figures), (small, "FT")];
    let runs = runs.map(|(style, word)| (style.sized(style.size * share), word));
    canvas.runs(pt(x, y), Align::Right, &runs);
}

/// Draws the bug on the tape at the height `y`.
pub(super) fn bug(canvas: &mut Canvas<'_>, y: f32, look: Look) {
    let points = [
        pt(LINE, y - HALF),
        pt(LINE, y - OPENING),
        pt(TIP, y),
        pt(LINE, y + OPENING),
        pt(LINE, y + HALF),
    ];
    canvas.path(&points, WIDTH, ink(look));
}

#[cfg(test)]
mod tests;
