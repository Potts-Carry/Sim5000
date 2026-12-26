// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The words that name a unit of the other side in use: 02537-03a#s2-5-reversionary-sensor-annunciations.
//!
//! Places and sizes are derived: measured in 02537-03a#fig-2-63, to about a unit, from the pointer of the
//! bank. A third line, which no figure shows, is assumed to stand as far below the second.

use sim_glass::{Canvas, FaceId, LayerId, Rect, Text, pt};
use sim5000_avionics::flight::Flight;

use crate::colours::{AMBER, FILM};

/// The room for three lines.
pub(super) const WHOLE: Rect = Rect::new(611.0, 90.0, 224.0, 90.0);
/// Height of the letters, the middle of the first line, and how far one is from the next.
const LETTERS: f32 = 21.0;
const FIRST: f32 = 105.0;
const EACH: f32 = 30.0;

/// Writes one line for each unit, without gaps.
pub(super) fn draw(canvas: &mut Canvas<'_>, flight: &Flight) {
    canvas.layer(LayerId::Annunciation);
    let style = Text::new(FaceId::Flight, LETTERS, AMBER).left();
    let mut line = FIRST;
    for notice in flight.notices.iter().flatten() {
        let words = notice.to_string();
        // A tick of the scale of the bank reaches into the second line, and is dim behind the words. How dim
        // is assumed.
        let wide = canvas.width(style, &words).min(WHOLE.w);
        let ground = Rect::new(WHOLE.x, line - EACH / 2.0, wide, EACH);
        canvas.fill(ground, FILM);
        canvas.text_within(pt(WHOLE.x, line), style, WHOLE.w, &words);
        line += EACH;
    }
}

#[cfg(test)]
mod tests;
