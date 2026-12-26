// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The sign that a system message is new, in the upper left corner: 02537-03a#fig-1-26 and #fig-3-12.
//!
//! Places and sizes are derived: measured in those figures, to about a unit. In place of the shades of the
//! original the button has one ground.

use sim_glass::{Canvas, FaceId, LayerId, Rect, Text, pt};

use crate::colours::{BOX, SIGN, SIGN_LOW, TAPE_EDGE, WHITE};

/// The button that it looks like.
pub(super) const WHOLE: Rect = Rect::new(1.7, 2.6, 87.5, 89.0);
/// The coloured field with the letter in it.
const FIELD: Rect = Rect::new(20.4, 10.0, 51.2, 55.6);
/// The width of the letter's strokes.
const STROKE: f32 = 7.3;
/// The name below it.
const NAME: [f32; 2] = [46.1, 76.1];
const LETTERS: f32 = 17.7;

/// Draws the sign.
pub(super) fn draw(canvas: &mut Canvas<'_>) {
    canvas.layer(LayerId::Annunciation);
    canvas.fill(WHOLE, BOX);
    canvas.frame(WHOLE, 2.0, TAPE_EDGE);
    canvas.shade(FIELD, SIGN, SIGN_LOW);
    let [left, right] = [FIELD.x + 11.0, FIELD.right() - 9.5];
    let (top, foot) = (FIELD.y + 7.5, FIELD.bottom() - 4.0);
    let letter = [
        pt(left, foot),
        pt(left, top),
        pt((left + right) / 2.0, FIELD.y + 31.0),
        pt(right, top),
        pt(right, foot),
    ];
    canvas.path(&letter, STROKE, BOX);
    let [x, y] = NAME;
    canvas.text(pt(x, y), Text::new(FaceId::Flight, LETTERS, WHITE), "MSG");
}

#[cfg(test)]
mod tests;
