// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Fingers on the touchscreen controllers.

use std::error::Error;

use sim_avionics_panel::{FingerPhase, ScreenTouch};
use sim5000::ControllerScreen;
use sim5000_avionics::controller::Button;
use sim5000_avionics::crew::{Act, Side};

use super::face::{Face, on_page};
use crate::Set;

/// The button that a finger holds on the left and on the right controller, and which finger. A second one on
/// the same controller takes the place of the first, of which nothing comes then. Basis of that: assumed.
///
/// A button acts when the finger leaves the glass inside its edge, and does nothing when it leaves outside:
/// 02537-03a#s1-2-touchscreen-controller.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) struct Touched([Option<(u64, Button)>; 2]);

impl Touched {
    /// Follows `touch` on the screens of the `controllers`, the left and the right one, and does what it asks
    /// of the `set`. Returns whether it is the business of a controller.
    pub(super) fn follow<E: Error + 'static>(
        &mut self,
        controllers: &[Face<ControllerScreen, E>; 2],
        set: &mut Set,
        touch: ScreenTouch<'_>,
    ) -> bool {
        let sides = [Side::Left, Side::Right].into_iter().zip(controllers);
        let mut places = sides.zip(&mut self.0);
        let Some(((side, face), held)) = places.find(|((_, face), _)| face.name == touch.screen)
        else {
            return false;
        };
        let button = face.shown_size().and_then(|size| {
            let controller = set.controller(side)?.unit;
            let button = ControllerScreen::button_at(controller, on_page(size, touch.at_px))?;
            controller.has(button).then_some(button)
        });
        match touch.phase {
            FingerPhase::Down => {
                let taken = button.map(|button| (touch.id, button));
                if taken.is_some() {
                    *held = taken;
                }
                taken.is_some()
            }
            FingerPhase::Move => held.is_some_and(|(id, _)| id == touch.id),
            FingerPhase::Up | FingerPhase::Cancel => {
                let Some((_, pressed)) = held.take_if(|(id, _)| *id == touch.id) else {
                    return false;
                };
                if touch.phase == FingerPhase::Up && button == Some(pressed) {
                    set.act(Act::Touch(side, pressed));
                }
                true
            }
        }
    }
}

#[cfg(test)]
mod tests;
