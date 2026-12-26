// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The plate left of the compass that says that the position by satellite is not good enough, or good again.
//!
//! Places and sizes are derived: the first was measured in the picture of 02537-03a#s1-3-annunciations, to
//! about a unit, from the ring of the compass. The second is in 02537-03a#fig-2-61 by itself. Assumed: its
//! letters have the same height, and its middle is where the first one has its own.

use sim_glass::{Canvas, FaceId, LayerId, Rect, Text, pt};
use sim5000_avionics::integrity::Integrity;

use crate::colours::{AMBER, BLACK, BOX, WHITE};

/// The room for either.
pub(super) const WHOLE: Rect = Rect::new(606.2, 765.0, 119.3, 104.0);
const LOST: Rect = Rect::new(606.2, 799.0, 119.3, 36.0);
const RESTORED: Rect = Rect::new(618.6, 765.0, 94.5, 104.0);
/// How round the corners are.
const CORNER: f32 = 6.0;
/// The height of the letters, how much room the plate leaves them, and how far one line is from the next.
const LETTERS: f32 = 21.7;
const FREE: f32 = 8.0;
const EACH: f32 = 32.6;

/// Draws the plate for what there is to say.
pub(super) fn draw(canvas: &mut Canvas<'_>, integrity: Integrity) {
    canvas.layer(LayerId::Annunciation);
    let (plate, ground, ink, lines): (_, _, _, &[(f32, &str)]) = match integrity {
        Integrity::Lost => (LOST, AMBER, BLACK, &[(0.0, "GPS LOI")]),
        Integrity::Restored => (
            RESTORED,
            BOX,
            WHITE,
            &[(-EACH, "GPS"), (0.0, "INTEG"), (EACH, "OK")],
        ),
    };
    canvas.rounded(plate, CORNER, Some(ground), None);
    let style = Text::new(FaceId::Flight, LETTERS, ink);
    let middle = plate.centre();
    for (down, words) in lines {
        let at = pt(middle.x, middle.y + down);
        canvas.text_within(at, style, plate.w - FREE, words);
    }
}

#[cfg(test)]
mod tests;
