// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! A display of the drawn cockpit.

use std::error::Error;
use std::time::Duration;

use sim_avionics_panel::{CockpitScreen, ScreenPicture};
use sim_glass::UnitFrame;
use sim_glass_screen::{Camera, Due, Offer, Shown, WaitingScreen, Went};
use sim5000::{ControllerScreen, DisplayError, FlightDisplay, Instrument, MultiFunctionDisplay};
use sim5000_avionics::controller::{Controller, HEIGHT, WIDTH};
use sim5000_avionics::multi_function::MultiFunction;
use sim5000_avionics::unit::FlightUnit;
use tracing::warn;

use crate::deck::Running;

/// What makes frames of a unit.
pub(super) trait Draws: Sized {
    /// The unit whose knowledge it shows.
    type Unit;

    /// One that has drawn nothing yet.
    fn new() -> Result<Self, DisplayError>;

    /// What `unit` shows on a screen of `size` pixels.
    fn made(&mut self, unit: &Self::Unit, size: [u32; 2]) -> Result<Made, DisplayError>;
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

    fn made(&mut self, unit: &FlightUnit, _: [u32; 2]) -> Result<Made, DisplayError> {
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
    type Unit = MultiFunction;

    fn new() -> Result<Self, DisplayError> {
        Self::new()
    }

    fn made(&mut self, unit: &MultiFunction, _: [u32; 2]) -> Result<Made, DisplayError> {
        Ok(Made {
            frame: self.frame(unit)?,
            is_flown_by: false,
            trouble: None,
        })
    }
}

/// The page of a controller never stretches: see [`fitted`].
impl Draws for ControllerScreen {
    type Unit = Controller;

    fn new() -> Result<Self, DisplayError> {
        Self::new()
    }

    fn made(&mut self, controller: &Controller, size: [u32; 2]) -> Result<Made, DisplayError> {
        Ok(Made {
            frame: fitted(self.frame(controller)?, size),
            is_flown_by: false,
            trouble: None,
        })
    }
}

/// How large the frame of a page of `width` by `height` units is on a screen that has the shape of `size`,
/// and where the page begins in it. A camera draws a frame from edge to edge, so where the shape is another
/// the frame gets a strip that stays dark: above when the screen is higher, as the label bar belongs next to
/// the knobs below, and on both sides when it is wider.
fn seat([width, height]: [u32; 2], size: [u32; 2]) -> ([u32; 2], [f32; 2]) {
    let [across, down] = size.map(u64::from);
    // How long the other side is when this one is `side` long, to the nearest unit.
    let beside = |side: u32, long: u64, short: u64| {
        let units = (u64::from(side) * long + short / 2).checked_div(short);
        units.and_then(|units| u32::try_from(units).ok())
    };
    let whole = [
        beside(height, across, down).map_or(width, |units| units.max(width)),
        beside(width, down, across).map_or(height, |units| units.max(height)),
    ];
    let right = whole[0].saturating_sub(width) as f32 / 2.0;
    let below = whole[1].saturating_sub(height) as f32;
    (whole, [right, below])
}

/// Which unit of the page of a controller is at a pixel of the picture of `size` that shows it. Beside the
/// page it is below zero, or as far as the page goes or farther.
pub(super) fn on_page(size: [u32; 2], at_px: [f64; 2]) -> [f32; 2] {
    let ([whole_across, whole_down], [right, below]) = seat([WIDTH, HEIGHT], size);
    let along = |at: f64, whole: u32, size: u32| (at * f64::from(whole) / f64::from(size)) as f32;
    let ([across, down], [x, y]) = (size, at_px);
    [
        along(x, whole_across, across) - right,
        along(y, whole_down, down) - below,
    ]
}

/// The same frame in its [`seat`] on a screen of `size` pixels.
fn fitted(frame: UnitFrame, size: [u32; 2]) -> UnitFrame {
    let (whole, [right, below]) = seat(frame.size, size);
    let UnitFrame { mut sheets, .. } = frame;
    for slot in sheets.iter_mut().flat_map(|sheet| &mut sheet.scenes) {
        slot.rect.x += right;
        slot.rect.y += below;
    }
    UnitFrame {
        size: whole,
        brightness: frame.brightness,
        sheets,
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
        let made = match display.and_then(|display| display.made(running.unit, size)) {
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

    /// How many pixels the picture has that is on the screen now, if there is one.
    pub(super) fn shown_size(&self) -> Option<[u32; 2]> {
        match self.screen.shown() {
            Shown::Dark => None,
            Shown::Picture { size, .. } => Some(size),
        }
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
