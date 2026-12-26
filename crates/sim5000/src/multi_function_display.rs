// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The multi-function display. So far it has the strip of the engine indications; where the panes will be it
//! is black.

use sim_glass::{CanvasBuffers, Faces, Keep, LayerId, Rect, SceneSlot, Sheet, Theme, UnitFrame};
use sim5000_avionics::screens::{HEIGHT, WIDTH};
use sim5000_avionics::strip::EngineStrip;

use crate::{DisplayError, engine_strip};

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

    /// The frame that shows `strip`, [`WIDTH`] by [`HEIGHT`] units large. How many pixels a unit has is the
    /// host's choice. Without a frame the host has to make the screen dark: the last one would show values
    /// that are over.
    pub fn frame(&mut self, strip: &EngineStrip) -> Result<UnitFrame, DisplayError> {
        let scene = self.buffers.scene(|canvas| {
            canvas.layer(LayerId::Background);
            canvas.fill(SCREEN, Theme::BLACK);
            engine_strip::draw(canvas, &engine_strip::NORMAL, strip);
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
