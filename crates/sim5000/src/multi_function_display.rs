// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The multi-function display. The strip of the engine indications is at its left, and the rest is the map.
//!
//! The original comes up with two panes. This one has one large pane until the crew can choose; basis: assumed.

use sim_glass::{CanvasBuffers, Faces, Keep, LayerId, Rect, SceneSlot, Sheet, Theme, UnitFrame};
use sim5000_avionics::multi_function::MultiFunction;
use sim5000_avionics::screens::{HEIGHT, WIDTH};

use crate::{DisplayError, engine_strip, map_pane};

/// The whole screen, in units of the original.
const SCREEN: Rect = Rect::new(0.0, 0.0, WIDTH as f32, HEIGHT as f32);

/// The face of the multi-function display, with the memory it draws in. It remembers nothing of the flight.
#[derive(Debug, Clone)]
pub struct MultiFunctionDisplay {
    buffers: CanvasBuffers,
}

impl MultiFunctionDisplay {
    /// A display that has drawn nothing yet. It fails when the letters in the build cannot be read.
    pub fn new() -> Result<Self, DisplayError> {
        Ok(Self {
            buffers: CanvasBuffers::new(Faces::load()?),
        })
    }

    /// The frame that shows `unit`, [`WIDTH`] by [`HEIGHT`] units large. How many pixels a unit has is the
    /// host's choice. Without a frame the host has to make the screen dark: the last one would show values
    /// that are over.
    pub fn frame(&mut self, unit: &MultiFunction) -> Result<UnitFrame, DisplayError> {
        let scene = self.buffers.scene(|canvas| {
            canvas.layer(LayerId::Background);
            canvas.fill(SCREEN, Theme::BLACK);
            engine_strip::draw(canvas, &engine_strip::NORMAL, &unit.strip);
            map_pane::draw(canvas, &unit.map);
        })?;
        let slot = SceneSlot {
            rect: SCREEN,
            scene,
            keep: Keep::Always,
        };
        let sheet = Sheet {
            maps: Vec::new(),
            scenes: vec![slot],
        };
        Ok(UnitFrame {
            size: [WIDTH, HEIGHT],
            brightness: 1.0,
            sheets: [sheet, Sheet::default()],
        })
    }
}

#[cfg(test)]
mod tests;
