// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What stands in place of a value that is missing: a dark field with a cross from corner to corner, and
//! a white plate with the name of the value.
//!
//! The looks are those of 02537-03a#s1-3-annunciations and #fig-2-62. How dark the field is is assumed: it
//! was measured in a picture of the same kind of display that is not cited here.

use sim_glass::{Canvas, FaceId, Point, Rect, Rgba8, Text, pt};

use crate::colours::{AMBER, BLACK, RED, WHITE};

/// Which cross lies over a field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Missing {
    /// Over attitude, airspeed, altitude and heading.
    Red,
    /// Over the vertical speed and the values of the lower edge.
    Amber,
}

impl Missing {
    /// What becomes of `colour` in the field: half of it stays, half is dark red or dark amber.
    pub(super) fn over(self, colour: Rgba8) -> Rgba8 {
        let green = if self == Self::Red { 0 } else { 64 };
        Rgba8::rgb(colour.r / 2 + 64, colour.g / 2 + green, colour.b / 2)
    }

    /// The ground of the field. It covers what is below it.
    pub(super) fn field(self, canvas: &mut Canvas<'_>, field: Rect) {
        canvas.fill(field, self.over(BLACK));
    }

    /// The cross from corner to corner, over all that stands in the field.
    pub(super) fn cross(self, canvas: &mut Canvas<'_>, field: Rect) {
        let colour = if self == Self::Red { RED } else { AMBER };
        let (left, right) = (field.x, field.right());
        for (from, to) in [(left, right), (right, left)] {
            canvas.line(pt(from, field.y), pt(to, field.bottom()), 2.0, colour);
        }
    }
}

/// Height of the letters of a plate on a tape.
const ON_TAPE_LETTERS: f32 = 21.7;

/// The white plate with the name of a value, its middle at `at`.
pub(super) fn plate(canvas: &mut Canvas<'_>, at: Point, name: &str) {
    named(
        canvas,
        Rect::new(at.x - 22.5, at.y - 10.0, 45.0, 20.0),
        14.7,
        name,
    );
}

/// The plate on a tape, below the place where the lines of the cross meet. Its place and its size are
/// assumed: they were measured in a picture of the same kind of display that is not cited here.
pub(super) fn on_tape(canvas: &mut Canvas<'_>, at: Point, name: &str) {
    let plate = Rect::new(at.x - 33.5, at.y - 14.5, 67.0, 29.0);
    named(canvas, plate, ON_TAPE_LETTERS, name);
}

/// A white plate with the name of a value in letters of this height.
pub(super) fn named(canvas: &mut Canvas<'_>, plate: Rect, height: f32, name: &str) {
    canvas.rounded(plate, 3.0, Some(WHITE), None);
    let style = Text::new(FaceId::Flight, height, BLACK);
    canvas.text(plate.centre(), style, name);
}

#[cfg(test)]
mod tests;
