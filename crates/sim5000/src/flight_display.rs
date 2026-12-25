// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The flight display of either pilot in Full Mode.

mod airspeed;
mod altitude;
mod attitude;
mod compass;
mod instrument;
mod missing;
mod tape;
mod vertical_speed;

pub use instrument::Instrument;
use sim_glass::{
    Canvas, CanvasBuffers, Faces, GlassError, Keep, LayerId, Rect, SceneSlot, Sheet, Theme,
    UnitFrame,
};
use sim5000_avionics::scales::{Mark, Marks, Scale, scales};
use sim5000_avionics::screens::{HEIGHT, WIDTH};
use sim5000_avionics::unit::FlightUnit;

use crate::DisplayError;

/// The whole screen, in units of the original.
const SCREEN: Rect = Rect::new(0.0, 0.0, WIDTH as f32, HEIGHT as f32);

/// How high on the screen the nose points and the pointers of the tapes stand.
const MIDDLE: f32 = 410.5;

/// The face of a flight display, with the memory it draws in. It remembers nothing of the flight.
#[derive(Debug, Clone)]
pub struct FlightDisplay {
    buffers: CanvasBuffers,
    scales: Scales,
}

impl FlightDisplay {
    /// A display that has drawn nothing yet. It fails when the letters or the scales in the build
    /// cannot be read.
    pub fn new() -> Result<Self, DisplayError> {
        Ok(Self {
            buffers: CanvasBuffers::new(Faces::load()?),
            scales: Scales(scales()?.collect::<Result<_, _>>()?),
        })
    }

    /// The picture of `unit`, [`WIDTH`] by [`HEIGHT`] units large. How many pixels a unit has is the
    /// host's choice.
    ///
    /// An instrument that cannot be drawn is crossed out, and the others stay. Without a picture at all the
    /// host has to make the screen dark: the last one would show a flight that is over.
    pub fn picture(&mut self, unit: &FlightUnit) -> Result<Picture, DisplayError> {
        self.picture_by(|instrument, canvas, scales| instrument.draw(canvas, scales, unit))
    }

    /// The picture in which `draw` draws each instrument.
    fn picture_by(
        &mut self,
        draw: impl Fn(Instrument, &mut Canvas<'_>, &Scales),
    ) -> Result<Picture, DisplayError> {
        let mut failed = Vec::new();
        let mut scenes = vec![slot(self.buffers.scene(|canvas| {
            canvas.layer(LayerId::Background);
            canvas.fill(SCREEN, Theme::BLACK);
        })?)];
        for instrument in Instrument::ALL {
            let scales = &self.scales;
            let drawn = self
                .buffers
                .scene(|canvas| draw(instrument, canvas, scales));
            scenes.push(slot(match drawn {
                Ok(scene) => scene,
                Err(why) => {
                    failed.push((instrument, why));
                    self.buffers.scene(|canvas| instrument.cross_out(canvas))?
                }
            }));
        }
        let instruments = Sheet {
            maps: Vec::new(),
            scenes,
        };
        let frame = UnitFrame {
            size: [WIDTH, HEIGHT],
            brightness: 1.0,
            sheets: [instruments, Sheet::default()],
        };
        Ok(Picture { frame, failed })
    }
}

/// What a flight display shows, and what is wrong with it.
#[derive(Debug, Clone, PartialEq)]
pub struct Picture {
    /// What is to be shown.
    pub frame: UnitFrame,
    /// The instruments that are crossed out in it because they could not be drawn, and why.
    pub failed: Vec<(Instrument, GlassError)>,
}

/// A scene over the whole screen.
fn slot(scene: Vec<u8>) -> SceneSlot {
    SceneSlot {
        rect: SCREEN,
        scene,
        keep: Keep::Always,
    }
}

/// The marks of every scale.
#[derive(Debug, Clone)]
struct Scales(Vec<Marks<'static>>);

impl Scales {
    /// The marks of one kind. Short ticks can have two distances.
    fn of(&self, scale: Scale, mark: Mark) -> impl Iterator<Item = &Marks<'static>> {
        let wanted = move |marks: &&Marks<'_>| (marks.scale, marks.mark) == (scale, mark);
        self.0.iter().filter(wanted)
    }

    /// Calls `tick` for each tick from `low` to `high`, where a short one does not stand on a long one.
    fn ticks(&self, scale: Scale, [low, high]: [f32; 2], mut tick: impl FnMut(f32, Mark)) {
        for mark in [Mark::Major, Mark::Minor] {
            for marks in self.of(scale, mark) {
                for value in marks.between(low, high) {
                    let long = self.of(scale, Mark::Major).any(|major| major.has(value));
                    if mark == Mark::Major || !long {
                        tick(value, mark);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
