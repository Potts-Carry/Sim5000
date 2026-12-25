// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The flight display of either pilot in Full Mode.

use sim_glass::{CanvasBuffers, Faces, GlassError, Keep, Rect, SceneSlot, Sheet, Theme, UnitFrame};
use sim5000_avionics::screens::{HEIGHT, WIDTH};

/// The whole screen, in units of the original.
const SCREEN: Rect = Rect::new(0.0, 0.0, WIDTH as f32, HEIGHT as f32);

/// A flight display, with the memory it draws in.
#[derive(Debug, Clone)]
pub struct FlightDisplay {
    buffers: CanvasBuffers,
}

impl FlightDisplay {
    /// A display that has drawn nothing yet. It fails when the letters in the build cannot be read.
    pub fn new() -> Result<Self, GlassError> {
        let faces = Faces::load()?;
        Ok(Self {
            buffers: CanvasBuffers::new(faces),
        })
    }

    /// The picture, [`WIDTH`] by [`HEIGHT`] units large. How many pixels a unit has is the host's
    /// choice.
    pub fn frame(&mut self) -> Result<UnitFrame, GlassError> {
        let ground = self.buffers.scene(|canvas| {
            canvas.layer(sim_glass::LayerId::Background);
            canvas.fill(SCREEN, Theme::BLACK);
        })?;
        let instruments = Sheet {
            maps: Vec::new(),
            scenes: vec![SceneSlot {
                rect: SCREEN,
                scene: ground,
                keep: Keep::Always,
            }],
        };
        Ok(UnitFrame {
            size: [WIDTH, HEIGHT],
            brightness: 1.0,
            sheets: [instruments, Sheet::default()],
        })
    }
}

#[cfg(test)]
mod tests;
