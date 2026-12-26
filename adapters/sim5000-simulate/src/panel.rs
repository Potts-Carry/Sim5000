// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The screens of the drawn cockpit.

use std::any::Any;
use std::time::{Duration, Instant};

use sim_avionics_bay::InstalledAvionics;
use sim_avionics_panel::{AvionicsPanel, CockpitScreen, Finger, PanelFrame, ScreenPicture, Unit};
use sim_glass_screen::{Camera, Numbers, Screen, Shown, Went};
use sim_render::OverlayQuad;
use sim5000::{DisplayError, FlightDisplay, Instrument};
use sim5000_avionics::screens::Display;
use sim5000_avionics::unit::FlightUnit;
use tracing::warn;

use crate::Set;
use crate::glass::{Glass, GlassPictureError, Kept};

/// What the model of the cockpit calls the left flight display.
const LEFT: &str = "pfd_left";

/// Draws a [`Set`] on the screens of the cockpit. It keeps nothing of the flight.
pub struct Panel {
    left: Face<GlassPictureError>,
    numbers: Numbers,
    kept: Option<Kept>,
    /// A clock that goes on while the flight stands still.
    since: Instant,
}

/// A flight display and the screen it is on.
struct Face<E: std::error::Error + 'static> {
    display: Result<FlightDisplay, DisplayError>,
    screen: Screen<E>,
    /// Whether the picture has all that one flies by. Nobody asks of a dark screen.
    primary: bool,
    /// The last trouble that was logged, until there is none.
    told: Option<String>,
}

impl<E: std::error::Error + 'static> Face<E> {
    fn new() -> Self {
        Self {
            display: FlightDisplay::new(),
            screen: Screen::new(),
            primary: false,
            told: None,
        }
    }

    fn go_dark(&mut self) {
        self.primary = false;
        self.screen.go_dark();
    }

    /// Shows the unit of `set` on a screen of `size` pixels at `now`, or nothing when it has no power, when
    /// its frame cannot be made and when that cannot be drawn.
    fn show<C: Camera<Error = E>>(
        &mut self,
        set: &Set,
        size: [u32; 2],
        now: Duration,
        tools: (&mut C, &mut Numbers),
    ) {
        let Some(running) = set.unit(Display::LeftFlight) else {
            self.go_dark();
            return;
        };
        let display = self.display.as_mut().map_err(|why| *why);
        let picture = match display.and_then(|display| display.picture(running.unit)) {
            Ok(picture) => picture,
            Err(why) => {
                self.go_dark();
                self.tell(Some(format!(
                    "there is no frame of the flight display: {why}"
                )));
                return;
            }
        };
        let crossed_out: Vec<Instrument> = picture.failed.iter().map(|(one, _)| *one).collect();
        let trouble = !picture.failed.is_empty();
        self.tell(trouble.then(|| format!("instruments are crossed out: {:?}", picture.failed)));
        let went = self
            .screen
            .show(&picture.frame, running.steps, size, now, tools);
        if went == (Went::Failed { news: true })
            && let Some(why) = self.screen.failure()
        {
            let why: &(dyn std::error::Error + 'static) = why;
            warn!(why, "the left flight display is dark");
        }
        self.primary = is_flown_by(running.unit, &crossed_out);
    }

    /// Logs a trouble when it is another one than before.
    fn tell(&mut self, trouble: Option<String>) {
        if let Some(trouble) = &trouble
            && self.told.as_ref() != Some(trouble)
        {
            warn!("{trouble}");
        }
        self.told = trouble;
    }

    fn cockpit_screen<'a>(&'a self, name: &'a str) -> Option<CockpitScreen<'a>> {
        match self.screen.shown() {
            Shown::Dark => None,
            Shown::Picture {
                size,
                rgba,
                number,
                steps,
            } => Some(CockpitScreen {
                name,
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
fn is_flown_by(unit: &FlightUnit, crossed_out: &[Instrument]) -> bool {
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

impl Default for Panel {
    fn default() -> Self {
        Self::new()
    }
}

impl Panel {
    /// A panel whose screens are dark.
    #[must_use]
    pub fn new() -> Self {
        Self {
            left: Face::new(),
            numbers: Numbers::new(),
            kept: None,
            since: Instant::now(),
        }
    }
}

impl AvionicsPanel for Panel {
    fn attend(&mut self, unit: Option<Unit<'_>>) {
        if unit.is_none() {
            self.left.go_dark();
        }
    }

    fn draw(&mut self, avionics: &dyn InstalledAvionics, frame: &PanelFrame<'_>) {
        let places = frame.cockpit_screens();
        let place = places.iter().find(|place| place.name == LEFT);
        let set: Option<&Set> = (avionics as &dyn Any).downcast_ref();
        let (Some(place), Some(set)) = (place, set) else {
            self.left.go_dark();
            return;
        };
        let mut glass = Glass {
            device: frame.device,
            queue: frame.queue,
            kept: &mut self.kept,
        };
        let tools = (&mut glass, &mut self.numbers);
        self.left
            .show(set, place.size_px, self.since.elapsed(), tools);
    }

    fn quads(&self) -> Vec<OverlayQuad<'_>> {
        Vec::new()
    }

    fn cockpit_screens(&self) -> Vec<CockpitScreen<'_>> {
        self.left.cockpit_screen(LEFT).into_iter().collect()
    }

    fn touch(&mut self, _avionics: &mut dyn InstalledAvionics, _finger: Finger) -> bool {
        false
    }

    fn turn(&mut self, _: &mut dyn InstalledAvionics, _: [f64; 2], _: f64) -> bool {
        false
    }
}

#[cfg(test)]
mod tests;
