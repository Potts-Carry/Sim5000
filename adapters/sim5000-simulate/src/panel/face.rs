// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! A display of the drawn cockpit.

use std::error::Error;
use std::time::Duration;

use sim_avionics_panel::{CockpitScreen, ScreenPicture};
use sim_glass::UnitFrame;
use sim_glass_screen::{Camera, Due, Offer, Shown, WaitingScreen, Went};
use sim5000::{DisplayError, FlightDisplay, Instrument, MultiFunctionDisplay};
use sim5000_avionics::strip::EngineStrip;
use sim5000_avionics::unit::FlightUnit;
use tracing::warn;

use crate::deck::Running;

/// What makes frames of a unit.
pub(super) trait Draws: Sized {
    /// The unit whose knowledge it shows.
    type Unit;

    /// One that has drawn nothing yet.
    fn new() -> Result<Self, DisplayError>;

    /// What `unit` shows.
    fn made(&mut self, unit: &Self::Unit) -> Result<Made, DisplayError>;
}

/// A frame that was made.
pub(super) struct Made {
    frame: UnitFrame,
    /// Whether the aircraft can be flown by it. The simulator hides its own instruments then.
    is_flown_by: bool,
    /// What is wrong with it.
    trouble: Option<String>,
}

impl Draws for FlightDisplay {
    type Unit = FlightUnit;

    fn new() -> Result<Self, DisplayError> {
        Self::new()
    }

    fn made(&mut self, unit: &FlightUnit) -> Result<Made, DisplayError> {
        let picture = self.picture(unit)?;
        let crossed_out: Vec<Instrument> = picture.failed.iter().map(|(one, _)| *one).collect();
        let trouble = !crossed_out.is_empty();
        Ok(Made {
            is_flown_by: is_flown_by(unit, &crossed_out),
            trouble: trouble.then(|| format!("instruments are crossed out: {:?}", picture.failed)),
            frame: picture.frame,
        })
    }
}

impl Draws for MultiFunctionDisplay {
    type Unit = EngineStrip;

    fn new() -> Result<Self, DisplayError> {
        Self::new()
    }

    fn made(&mut self, strip: &EngineStrip) -> Result<Made, DisplayError> {
        Ok(Made {
            frame: self.frame(strip)?,
            is_flown_by: false,
            trouble: None,
        })
    }
}

/// A display and the screen it is on.
pub(super) struct Face<D, E: Error + 'static> {
    /// What the model of the cockpit calls the screen.
    pub(super) name: &'static str,
    pub(super) display: Result<D, DisplayError>,
    screen: WaitingScreen<E>,
    /// The last trouble that was logged, until there is none.
    told: Option<String>,
}

impl<D: Draws, E: Error + 'static> Face<D, E> {
    pub(super) fn new(name: &'static str) -> Self {
        Self {
            name,
            display: D::new(),
            screen: WaitingScreen::new(),
            told: None,
        }
    }

    pub(super) fn go_dark(&mut self) {
        self.screen.go_dark();
    }

    /// Looks what the unit that is `running` has for a screen of `size` pixels at `now`. The screen goes dark
    /// when the unit has no power, when it has no screen, and when its frame cannot be made.
    pub(super) fn look(
        &mut self,
        running: Option<Running<'_, D::Unit>>,
        size: Option<[u32; 2]>,
        now: Duration,
    ) -> Due {
        let (Some(running), Some(size)) = (running, size) else {
            self.go_dark();
            return Due::Nothing;
        };
        let display = self.display.as_mut().map_err(|why| *why);
        let made = match display.and_then(|display| display.made(running.unit)) {
            Ok(made) => made,
            Err(why) => {
                self.go_dark();
                self.tell(Some(format!("there is no frame of the display: {why}")));
                return Due::Nothing;
            }
        };
        self.tell(made.trouble);
        let offer = Offer {
            is_flown_by: made.is_flown_by,
            frame: made.frame,
            steps: running.steps,
        };
        self.screen.look(Some(offer), size, now)
    }

    /// Has `camera` draw what the last [look](Self::look) found, if it found something. When that cannot be
    /// drawn the screen is dark.
    pub(super) fn draw<C: Camera<Error = E>>(&mut self, camera: &mut C) {
        if self.screen.draw(camera) == Some(Went::Failed { news: true })
            && let Some(why) = self.screen.failure()
        {
            let why: &(dyn Error + 'static) = why;
            warn!(why, "the display {} is dark", self.name);
        }
    }

    /// Logs a trouble when it is another one than before.
    fn tell(&mut self, trouble: Option<String>) {
        if let Some(trouble) = &trouble
            && self.told.as_ref() != Some(trouble)
        {
            warn!("{}: {trouble}", self.name);
        }
        self.told = trouble;
    }

    pub(super) fn cockpit_screen(&self) -> Option<CockpitScreen<'_>> {
        match self.screen.shown() {
            Shown::Dark => None,
            Shown::Picture {
                size,
                rgba,
                number,
                steps,
            } => Some(CockpitScreen {
                name: self.name,
                primary: self.screen.is_flown_by(),
                steps,
                picture: ScreenPicture::Srgb {
                    size_px: size,
                    rgba,
                    drawing: number,
                },
            }),
        }
    }
}

/// Whether a display of `unit` shows the attitude, the speed and the height to fly by. The simulator hides
/// its own instruments then.
pub(super) fn is_flown_by(unit: &FlightUnit, crossed_out: &[Instrument]) -> bool {
    let flight = unit.flight();
    let needed = [
        flight.pitch_deg,
        flight.bank_deg,
        flight.airspeed_kt,
        flight.altitude_ft,
    ];
    let instruments = [
        Instrument::Attitude,
        Instrument::Airspeed,
        Instrument::Altitude,
    ];
    needed.iter().all(|value| value.valid().is_some())
        && !instruments.iter().any(|one| crossed_out.contains(one))
}

#[cfg(test)]
mod tests;
