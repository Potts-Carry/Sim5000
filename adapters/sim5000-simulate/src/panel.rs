// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The screens of the drawn cockpit.

mod face;
mod touch;

use std::any::Any;
use std::error::Error;
use std::time::{Duration, Instant};

use sim_avionics_bay::InstalledAvionics;
use sim_avionics_panel::{
    AvionicsPanel, CockpitScreen, Finger, PanelFrame, ScreenPlace, ScreenTouch, Unit as Aboard,
};
use sim_glass_screen::{Camera, Turns};
use sim_render::OverlayQuad;
use sim5000::{ControllerScreen, FlightDisplay, MultiFunctionDisplay};
use sim5000_avionics::crew::Side;

use crate::Set;
use crate::glass::{Glass, GlassPictureError, Kept};
use face::Face;
use touch::Touched;

/// What the model of the cockpit calls the left flight display.
const LEFT: &str = "pfd_left";
/// And the right one.
const RIGHT: &str = "pfd_right";
/// And the multi-function display between them.
const CENTRE: &str = "mfd_center";
/// And the touchscreen controllers in the pedestal, the left and the right one.
const CONTROLLERS: [&str; 2] = ["controller_pedestal_left", "controller_pedestal_right"];

/// Draws a [`Set`] on the screens of the cockpit. It keeps nothing of the flight.
pub struct Panel {
    screens: Screens<GlassPictureError>,
    /// One for each display, in the order of the screens: a camera keeps what it drew of a frame for the
    /// next one.
    kept: [Option<Kept>; 5],
    /// What the fingers on the controllers hold.
    touched: Touched,
    /// A clock that goes on while the flight stands still.
    since: Instant,
}

/// The displays, which draw with cameras that fail with `E`.
struct Screens<E: Error + 'static> {
    left: Face<FlightDisplay, E>,
    right: Face<FlightDisplay, E>,
    centre: Face<MultiFunctionDisplay, E>,
    controllers: [Face<ControllerScreen, E>; 2],
    turns: Turns,
}

impl<E: Error + 'static> Screens<E> {
    fn new() -> Self {
        Self {
            left: Face::new(LEFT),
            right: Face::new(RIGHT),
            centre: Face::new(CENTRE),
            controllers: CONTROLLERS.map(Face::new),
            turns: Turns::new(),
        }
    }

    fn go_dark(&mut self) {
        self.left.go_dark();
        self.right.go_dark();
        self.centre.go_dark();
        for controller in &mut self.controllers {
            controller.go_dark();
        }
    }

    /// Shows what `set` has on the screens among `places`, at `now`. A display without a screen is dark.
    ///
    /// The simulator waits for every picture, and takes one new picture in each of its frames. So when several
    /// displays have a new one and an old one that can stand, they are drawn in turn, one in each frame.
    fn show<C: Camera<Error = E>>(
        &mut self,
        set: &Set,
        places: &[ScreenPlace],
        now: Duration,
        [for_left, for_right, for_centre, for_one, for_other]: [&mut C; 5],
    ) {
        let size = |name| {
            let place = places.iter().find(|place| place.name == name);
            place.map(|place| place.size_px)
        };
        let left = self
            .left
            .look(set.flight_display(Side::Left), size(LEFT), now);
        let right = self
            .right
            .look(set.flight_display(Side::Right), size(RIGHT), now);
        let centre = self.centre.look(set.multi_function(), size(CENTRE), now);
        let [one, other] = &mut self.controllers;
        let on_left = one.look(set.controller(Side::Left), size(one.name), now);
        let on_right = other.look(set.controller(Side::Right), size(other.name), now);
        let due = [left, right, centre, on_left, on_right];
        let [
            left_is_drawn,
            right_is_drawn,
            centre_is_drawn,
            one_is_drawn,
            other_is_drawn,
        ] = self.turns.take(due);
        if left_is_drawn {
            self.left.draw(for_left);
        }
        if right_is_drawn {
            self.right.draw(for_right);
        }
        if centre_is_drawn {
            self.centre.draw(for_centre);
        }
        if one_is_drawn {
            one.draw(for_one);
        }
        if other_is_drawn {
            other.draw(for_other);
        }
    }

    fn cockpit_screens(&self) -> Vec<CockpitScreen<'_>> {
        let [one, other] = &self.controllers;
        let screens = [
            self.left.cockpit_screen(),
            self.right.cockpit_screen(),
            self.centre.cockpit_screen(),
            one.cockpit_screen(),
            other.cockpit_screen(),
        ];
        screens.into_iter().flatten().collect()
    }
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
            screens: Screens::new(),
            kept: [const { None }; 5],
            touched: Touched::default(),
            since: Instant::now(),
        }
    }
}

impl AvionicsPanel for Panel {
    fn attend(&mut self, unit: Option<Aboard<'_>>) {
        if unit.is_none() {
            self.touched = Touched::default();
            self.screens.go_dark();
        }
    }

    fn draw(&mut self, avionics: &dyn InstalledAvionics, frame: &PanelFrame<'_>) {
        let set: Option<&Set> = (avionics as &dyn Any).downcast_ref();
        let Some(set) = set else {
            self.screens.go_dark();
            return;
        };
        let (device, queue) = (frame.device, frame.queue);
        let mut glasses = self.kept.each_mut().map(|kept| Glass {
            device,
            queue,
            kept,
        });
        let now = self.since.elapsed();
        let places = frame.cockpit_screens();
        self.screens.show(set, &places, now, glasses.each_mut());
    }

    fn quads(&self) -> Vec<OverlayQuad<'_>> {
        Vec::new()
    }

    fn cockpit_screens(&self) -> Vec<CockpitScreen<'_>> {
        self.screens.cockpit_screens()
    }

    fn touch(&mut self, _avionics: &mut dyn InstalledAvionics, _finger: Finger) -> bool {
        false
    }

    /// Only the controllers feel a finger, and only on a button that is there.
    fn touch_screen(
        &mut self,
        avionics: &mut dyn InstalledAvionics,
        touch: ScreenTouch<'_>,
    ) -> bool {
        let set: Option<&mut Set> = (avionics as &mut dyn Any).downcast_mut();
        set.is_some_and(|set| self.touched.follow(&self.screens.controllers, set, touch))
    }

    fn turn(&mut self, _: &mut dyn InstalledAvionics, _: [f64; 2], _: f64) -> bool {
        false
    }
}

#[cfg(test)]
mod tests;
