// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The flight display of either pilot in Full Mode.

mod airspeed;
mod altitude;
mod attitude;
mod compass;
mod tape;
mod vertical_speed;

use sim_glass::{CanvasBuffers, Faces, Keep, LayerId, Rect, SceneSlot, Sheet, Theme, UnitFrame};
use sim5000_avionics::flight::Flight;
use sim5000_avionics::scales::{Mark, Marks, Scale, scales};
use sim5000_avionics::screens::{HEIGHT, WIDTH};

use crate::DisplayError;

/// The whole screen, in units of the original.
const SCREEN: Rect = Rect::new(0.0, 0.0, WIDTH as f32, HEIGHT as f32);

/// How high on the screen the nose points and the pointers of the tapes stand.
const MIDDLE: f32 = 410.5;

/// A flight display, with the memory it draws in and what it remembers from picture to picture.
#[derive(Debug, Clone)]
pub struct FlightDisplay {
    buffers: CanvasBuffers,
    scales: Scales,
    mach: airspeed::Mach,
}

impl FlightDisplay {
    /// A display that has drawn nothing yet. It fails when the letters or the scales in the build
    /// cannot be read.
    pub fn new() -> Result<Self, DisplayError> {
        Ok(Self {
            buffers: CanvasBuffers::new(Faces::load()?),
            scales: Scales(scales()?.collect::<Result<_, _>>()?),
            mach: airspeed::Mach::default(),
        })
    }

    /// The picture of `flight`, [`WIDTH`] by [`HEIGHT`] units large. How many pixels a unit has is
    /// the host's choice.
    pub fn frame(&mut self, flight: &Flight) -> Result<UnitFrame, DisplayError> {
        let scales = &self.scales;
        let mach = self.mach.shown(flight.mach.valid());
        let ground = self.buffers.scene(|canvas| {
            canvas.layer(LayerId::Background);
            canvas.fill(SCREEN, Theme::BLACK);
            attitude::draw(canvas, scales, flight);
            airspeed::draw(canvas, scales, flight.airspeed_kt.valid(), mach);
            altitude::draw(canvas, scales, flight);
            compass::draw(canvas, scales, flight);
            vertical_speed::draw(canvas, scales, flight.vertical_speed_fpm.valid());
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
