// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The figures of a value, or what stands in their place.

use sim_glass::{Align, Canvas, Rect, Rgba8, Text, pt};
use sim5000_avionics::dial::Band;
use sim5000_avionics::reading::Reading;

use crate::colours::{AMBER, GREEN, RED, WHITE};
use crate::missing::Missing;

/// The colour of figures.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Ink {
    /// Whatever the value is.
    White,
    /// Green, amber or red by what the value means.
    By(Band),
}

/// What stands in place of a value that no sensor gives.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Lost {
    /// An amber cross over the room of the figures.
    Cross,
    /// So many amber dashes.
    Dashes(usize),
}

/// A value of the strip.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Value {
    said: Said,
    ink: Ink,
}

#[derive(Debug, Clone, PartialEq)]
enum Said {
    /// It has these figures.
    Figures(String),
    /// It is beyond what the display goes to.
    Beyond,
    /// There is none.
    Nothing,
}

impl Value {
    /// `reading` with so many `decimals`, while it is from `least` to `most`, which means `band`.
    pub(super) fn of(
        reading: Reading<f64>,
        [least, most]: [f64; 2],
        decimals: usize,
        band: Band,
    ) -> Self {
        let said = reading.valid().map_or(Said::Nothing, |value| {
            if (least..=most).contains(&value) {
                let figures = format!("{value:.decimals$}");
                // A little below nothing is nothing.
                let nothing = figures.trim_start_matches(['-', '0', '.']).is_empty();
                let figures = if nothing {
                    figures.trim_start_matches('-').to_owned()
                } else {
                    figures
                };
                Said::Figures(figures)
            } else {
                Said::Beyond
            }
        });
        Self {
            said,
            ink: Ink::By(band),
        }
    }

    /// The same with its sign, also above zero and at it.
    pub(super) fn signed(mut self) -> Self {
        if let Said::Figures(figures) = &mut self.said
            && !figures.starts_with('-')
        {
            figures.insert(0, '+');
        }
        self
    }

    pub(super) const fn in_ink(mut self, ink: Ink) -> Self {
        self.ink = ink;
        self
    }

    /// Writes it into `room` in the letters of `style`, or what stands in its place when it is `lost`:
    /// 02537-03a#s3-1.
    pub(super) fn write(self, canvas: &mut Canvas<'_>, room: Rect, style: Text, lost: Lost) {
        // The figures end where the room has two units left.
        let x = if style.align == Align::Right {
            room.right() - 2.0
        } else {
            room.centre().x
        };
        let at = pt(x, room.centre().y);
        let within = room.w - 6.0;
        match (self.said, lost) {
            (Said::Figures(figures), _) => {
                canvas.text_within(at, style.coloured(colour(self.ink)), within, &figures);
            }
            // How many there are is assumed.
            (Said::Beyond, _) => canvas.text_within(at, style.coloured(WHITE), within, "---"),
            (Said::Nothing, Lost::Dashes(count)) => {
                let dashes = "-".repeat(count);
                canvas.text_within(at, style.coloured(AMBER), within, &dashes);
            }
            (Said::Nothing, Lost::Cross) => {
                Missing::Amber.field(canvas, room);
                Missing::Amber.cross(canvas, room);
            }
        }
    }
}

const fn colour(ink: Ink) -> Rgba8 {
    match ink {
        Ink::White => WHITE,
        Ink::By(Band::Plain | Band::Normal) => GREEN,
        Ink::By(Band::Caution) => AMBER,
        Ink::By(Band::Warning) => RED,
    }
}
