// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! A flight display of the drawn cockpit.

use std::error::Error;
use std::time::Duration;

use sim_avionics_panel::{CockpitScreen, ScreenPicture};
use sim_glass::UnitFrame;
use sim_glass_screen::{Camera, Numbers, Screen, Shown, Went};
use sim5000::{DisplayError, FlightDisplay, Instrument};
use sim5000_avionics::unit::FlightUnit;
use tracing::warn;

use crate::deck::Running;

/// A picture so many steps behind its display does not stand any longer: 0.2 s. Basis: assumed.
const TOO_OLD: u64 = 10;

/// A flight display and the screen it is on.
pub(super) struct Face<E: Error + 'static> {
    /// What the model of the cockpit calls the screen.
    pub(super) name: &'static str,
    pub(super) display: Result<FlightDisplay, DisplayError>,
    screen: Screen<E>,
    numbers: Numbers,
    /// What the last look found to draw, until it is drawn.
    waiting: Option<Waiting>,
    /// Whether the picture has all that one flies by. Nobody asks of a dark screen.
    primary: bool,
    /// The last trouble that was logged, until there is none.
    told: Option<String>,
}

/// A frame to be drawn, with what the screen has to know of it.
struct Waiting {
    frame: UnitFrame,
    steps: u64,
    size: [u32; 2],
    now: Duration,
    primary: bool,
}

/// Whether a display has a frame to draw.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Due {
    /// Its picture is that of the frame, or it has none to show.
    Nothing,
    /// A newer frame than that of its picture, which may stand until the turn of the display comes.
    Soon,
    /// A frame, and no picture that could stand meanwhile.
    Now,
}

impl<E: Error + 'static> Face<E> {
    pub(super) fn new(name: &'static str) -> Self {
        Self {
            name,
            display: FlightDisplay::new(),
            screen: Screen::new(),
            numbers: Numbers::new(),
            waiting: None,
            primary: false,
            told: None,
        }
    }

    pub(super) fn go_dark(&mut self) {
        self.waiting = None;
        self.primary = false;
        self.screen.go_dark();
    }

    /// Looks what the unit that is `running` has for a screen of `size` pixels at `now`. The screen goes dark
    /// when the unit has no power, when it has no screen, and when its frame cannot be made.
    pub(super) fn look(
        &mut self,
        running: Option<Running<'_>>,
        size: Option<[u32; 2]>,
        now: Duration,
    ) -> Due {
        self.waiting = None;
        let (Some(running), Some(size)) = (running, size) else {
            self.go_dark();
            return Due::Nothing;
        };
        let display = self.display.as_mut().map_err(|why| *why);
        let picture = match display.and_then(|display| display.picture(running.unit)) {
            Ok(picture) => picture,
            Err(why) => {
                self.go_dark();
                self.tell(Some(format!(
                    "there is no frame of the flight display: {why}"
                )));
                return Due::Nothing;
            }
        };
        let crossed_out: Vec<Instrument> = picture.failed.iter().map(|(one, _)| *one).collect();
        let trouble = !picture.failed.is_empty();
        self.tell(trouble.then(|| format!("instruments are crossed out: {:?}", picture.failed)));
        let primary = is_flown_by(running.unit, &crossed_out);
        let steps = running.steps;
        if !self.screen.wants(&picture.frame, steps, size, now) {
            self.primary = primary;
            return Due::Nothing;
        }
        // The old picture has not yet what has just come, and what has just gone is not to be flown by.
        self.primary &= primary;
        self.waiting = Some(Waiting {
            frame: picture.frame,
            steps,
            size,
            now,
            primary,
        });
        match self.screen.shown() {
            Shown::Picture {
                size: old,
                steps: drawn,
                ..
            } if old == size && steps.abs_diff(drawn) < TOO_OLD => Due::Soon,
            _ => Due::Now,
        }
    }

    /// Has `camera` draw what the last [look](Self::look) found, if it found something. When that cannot be
    /// drawn the screen is dark.
    pub(super) fn draw<C: Camera<Error = E>>(&mut self, camera: &mut C) {
        let Some(waiting) = self.waiting.take() else {
            return;
        };
        let (steps, size, now) = (waiting.steps, waiting.size, waiting.now);
        let tools = (camera, &mut self.numbers);
        let went = self.screen.show(&waiting.frame, steps, size, now, tools);
        if went == (Went::Failed { news: true })
            && let Some(why) = self.screen.failure()
        {
            let why: &(dyn Error + 'static) = why;
            warn!(why, "the flight display {} is dark", self.name);
        }
        self.primary = waiting.primary;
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
                primary: self.primary,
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
