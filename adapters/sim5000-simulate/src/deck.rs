// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the units of this deck know, step by step.

use avionics_base::step::{Clock, Event, Gate, OtherNumber, StepError};
use avionics_base::transponder::Squawk;
use sim5000_avionics::controller::{Button, Controller, Knob, Works};
use sim5000_avionics::crew::{Act, Crew, Present, Side};
use sim5000_avionics::flight::Flight;
use sim5000_avionics::map::Map;
use sim5000_avionics::messages::{Messages, Start};
use sim5000_avionics::minimums::Minimums;
use sim5000_avionics::multi_function::MultiFunction;
use sim5000_avionics::speed_bugs::SpeedBugs;
use sim5000_avionics::timer::Timer;
use sim5000_avionics::unit::FlightUnit;
use sim5000_avionics::units::{Notice, notices};

use crate::controller::{HAS_PANE, WORKS_ON, controller};
use crate::engines::strip;
use crate::flight::{flight, present};
use crate::map::heard;
use crate::sensed::{Sensed, Sources};

/// The units of a set. They change in a step and nowhere else.
#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct Deck {
    clock: Clock,
    gate: Gate,
    left: Place<FlightUnit>,
    right: Place<FlightUnit>,
    centre: Place<MultiFunction>,
    /// The touchscreen controllers of the left and of the right side.
    controllers: [Place<Controller>; 2],
    /// The system messages, which every screen has alike. They are kept whichever of the screens has power.
    /// Basis of that: assumed.
    messages: Messages,
    /// The timers of the left and of the right flight display. The controller of a side works that of its side,
    /// and one goes back to its start with the power of its display. Basis of both: assumed.
    timers: [Timer; 2],
    /// Whether the units have had their time to begin.
    start: Start,
    /// The controller of the autopilot, where the knobs are, has no supply here
    /// that is known, so it is kept while either display has power. Basis of that: assumed.
    crew: Crew,
    references: References,
}

/// What the crew sets for both flight displays to fly by. No page does it yet.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct References {
    /// The minimum altitude.
    minimums: Minimums,
    /// The takeoff and landing speeds.
    speed_bugs: SpeedBugs,
}

/// Where a display unit is built in.
#[derive(Debug, Clone, PartialEq)]
struct Place<U> {
    /// None without power.
    unit: Option<U>,
    /// How many steps the units in this place have taken. It goes on when one gets its power back, so a
    /// count that stands still always means that nothing works there.
    steps: u64,
}

/// What a flight display is told that no sensor measures.
#[derive(Debug, Clone, Copy)]
struct Told {
    /// What there is to say of the units that it takes.
    notices: [Option<Notice>; 3],
    message_sign: bool,
    /// What its timer shows, in seconds.
    timer_s: u32,
}

/// A display unit that has power.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Running<'a, U> {
    /// What it knows.
    pub(crate) unit: &'a U,
    /// How many steps it has taken.
    pub(crate) steps: u64,
}

impl<U> Default for Place<U> {
    fn default() -> Self {
        Self {
            unit: None,
            steps: 0,
        }
    }
}

impl<U> Place<U> {
    /// Takes a step: `next` makes of what the unit knew, if it had power, what it knows now.
    ///
    /// A unit without power forgets everything, and begins anew when the power is back.
    fn go_on(&mut self, has_power: bool, next: impl FnOnce(Option<U>) -> U) {
        let before = self.unit.take();
        if has_power {
            self.unit = Some(next(before));
            self.steps = self.steps.wrapping_add(1);
        }
    }

    fn running(&self) -> Option<Running<'_, U>> {
        let steps = self.steps;
        self.unit.as_ref().map(|unit| Running { unit, steps })
    }
}

impl Place<FlightUnit> {
    /// Takes the step of `sensed` with what the units say that the display of `side` takes, and what else it is
    /// `told`.
    fn fly_on(
        &mut self,
        sensed: &Sensed,
        side: Side,
        sources: &Sources,
        crew: &Crew,
        references: &References,
        told: Told,
    ) {
        self.go_on(sources.has_power, |before| {
            let mut unit = before.unwrap_or(FlightUnit::START);
            unit.step(&Flight {
                notices: told.notices,
                message_sign: told.message_sign,
                timer_s: told.timer_s,
                speed_bugs: references.speed_bugs,
                minimum: references.minimums.in_use(),
                on_ground: sensed.on_ground,
                ..flight(sensed.now, side, sources, crew)
            });
            unit
        });
    }
}

/// What the crew sees on the two displays.
fn seen(sensed: &Sensed, crew: &Crew, references: &References) -> Present {
    let [(_, left), (_, right)] = sensed.taken(crew.units());
    let minimum = references.minimums.in_use().map(|minimum| minimum.feet());
    present(sensed.now, [&left, &right], crew, minimum)
}

impl Deck {
    /// Goes on by one step to what is `sensed`, after the crew has done `acts`, the first of them first. A
    /// step that does not follow the last is refused, and all stays as it was.
    ///
    /// Gives what the crew has asked of the transponder, the first of it first.
    pub(crate) fn go_on(
        &mut self,
        sensed: &Sensed,
        acts: &[Act],
    ) -> Result<Vec<Squawk>, StepError> {
        let tick = self.clock.tick(sensed.now)?;
        let mut asked = Vec::new();
        for act in acts {
            // The crew touches what it saw, before the messages of this step.
            match act {
                Act::Touch(side, button) => asked.extend(self.touch(*side, *button, sensed)),
                Act::TurnEntry(side, knob, clicks) => self.turn(*side, *knob, *clicks, sensed),
                Act::TurnJoystick(side, clicks) => self.turn_joystick(*side, *clicks, sensed),
                _ => {}
            }
        }
        let have_power = [sensed.left.has_power, sensed.right.has_power];
        for (timer, has_power) in self.timers.iter_mut().zip(have_power) {
            if has_power {
                timer.step(&tick);
            } else {
                *timer = Timer::default();
            }
        }
        let units = sensed.health();
        if self.start.is_over(sensed.now, &units) {
            self.messages.step(&units);
        }
        let message_sign = self.messages.sign(sensed.now);
        self.step_crew(sensed, acts);
        let [(on_left, left), (on_right, right)] = sensed.taken(self.crew.units());
        let others = |sources: &Sources, units| sources.has_power.then_some(units);
        let [of_left, of_right] = &self.timers;
        let told = |notices, timer: &Timer| Told {
            notices,
            message_sign,
            timer_s: timer.face().seconds,
        };
        let said = notices(Side::Left, on_left, others(&right, on_right));
        self.left.fly_on(
            sensed,
            Side::Left,
            &left,
            &self.crew,
            &self.references,
            told(said, of_left),
        );
        let said = notices(Side::Right, on_right, others(&left, on_left));
        self.right.fly_on(
            sensed,
            Side::Right,
            &right,
            &self.crew,
            &self.references,
            told(said, of_right),
        );
        for (display, sources) in [(&mut self.left, &left), (&mut self.right, &right)] {
            if let Some(unit) = &mut display.unit {
                unit.hear_air(&tick, sources.air.as_ref());
                unit.hear_position(sensed.now, sources.has_good_position(sensed.now));
            }
        }
        // The next step shows them without those that either airspeed has put off.
        for display in [&self.left, &self.right] {
            let airspeed = display.unit.map(|unit| unit.flight().airspeed_kt);
            let airspeed = airspeed.and_then(|airspeed| airspeed.valid());
            self.references.speed_bugs.step(airspeed);
        }
        self.centre.go_on(sensed.centre.has_power, |before| {
            let mut map = before.map_or(Map::START, |before| before.map);
            map.step(heard(sensed));
            MultiFunction {
                strip: strip(sensed),
                map,
            }
        });
        asked.extend(self.step_controllers(sensed, message_sign));
        Ok(asked)
    }

    /// Selects what the `acts` ask for. While neither display has power, all that the crew has set is forgotten.
    fn step_crew(&mut self, sensed: &Sensed, acts: &[Act]) {
        if sensed.left.has_power || sensed.right.has_power {
            for act in acts {
                // Another setting or another unit shows another altitude to whoever turns the next knob.
                let seen = seen(sensed, &self.crew, &self.references);
                self.crew.act(*act, &seen);
            }
            let seen = seen(sensed, &self.crew, &self.references);
            self.crew.step(sensed.now, &seen);
        } else {
            self.crew = Crew::default();
            self.references = References::default();
        }
    }

    /// Lets the controllers show what is `sensed`, and gives what they ask of the transponder by themselves.
    fn step_controllers(&mut self, sensed: &Sensed, message_sign: bool) -> Vec<Squawk> {
        let mut asked = Vec::new();
        let places = self.controllers.iter_mut().zip(&self.timers);
        let sides = [Side::Left, Side::Right].into_iter();
        let sides = sides.zip(sensed.desk.have_power);
        for ((place, timer), (side, has_power)) in places.zip(sides) {
            let display = self.centre.unit.filter(|_| side == HAS_PANE);
            place.go_on(has_power, |before| {
                let mut controller = Controller {
                    page: before.unwrap_or(Controller::new(WORKS_ON)).page,
                    messages: self.messages,
                    message_sign,
                    timer: timer.face(),
                    minimums: self.references.minimums,
                    speed_bugs: self.references.speed_bugs,
                    on_ground: sensed.on_ground,
                    map: display.map(|display| display.map.orientation),
                    ..controller(sensed)
                };
                asked.extend(controller.step(sensed.now));
                controller
            });
        }
        asked
    }

    /// Does what a touch of `button` on the controller of `side` asks for, and gives what the transponder is
    /// asked. Nothing comes of a button that is not there, or of a controller without power: the messages count
    /// as looked at only when their list opens.
    fn touch(&mut self, side: Side, button: Button, sensed: &Sensed) -> Option<Squawk> {
        let [on_left, on_right] = sensed.desk.have_power;
        let ([left, right], [of_left, of_right]) = (&mut self.controllers, &mut self.timers);
        let (place, timer, has_power) = match side {
            Side::Left => (left, of_left, on_left),
            Side::Right => (right, of_right, on_right),
        };
        let controller = place.unit.as_mut().filter(|_| has_power)?;
        let display = self.centre.unit.as_mut().filter(|_| side == HAS_PANE);
        let works = Works {
            messages: &mut self.messages,
            timer,
            minimums: &mut self.references.minimums,
            speed_bugs: &mut self.references.speed_bugs,
            map: display.map(|display| &mut display.map),
        };
        controller.touch(button, sensed.now, works)
    }

    /// Does what a turn of `knob` below the controller of `side` does, if that has power.
    fn turn(&mut self, side: Side, knob: Knob, clicks: i8, sensed: &Sensed) {
        let [on_left, on_right] = sensed.desk.have_power;
        let [left, right] = &mut self.controllers;
        let (place, has_power) = match side {
            Side::Left => (left, on_left),
            Side::Right => (right, on_right),
        };
        if let Some(controller) = place.unit.as_mut().filter(|_| has_power) {
            controller.turn(knob, clicks);
        }
    }

    /// Does what a turn of the joystick below the controller of `side` does, if that has power: it changes the
    /// range of the map, on the side that has the pane.
    fn turn_joystick(&mut self, side: Side, clicks: i8, sensed: &Sensed) {
        let [on_left, on_right] = sensed.desk.have_power;
        let has_power = match side {
            Side::Left => on_left,
            Side::Right => on_right,
        };
        if has_power
            && side == HAS_PANE
            && let Some(display) = &mut self.centre.unit
        {
            display.map.range = display.map.range.turned(clicks);
        }
    }

    /// Hears of an event. What was measured before it is no longer taken.
    pub(crate) fn hear(&mut self, event: &Event) -> Result<(), OtherNumber> {
        self.gate.hear(event)
    }

    /// The flight display of this `side`, if it has power.
    pub(crate) fn flight_display(&self, side: Side) -> Option<Running<'_, FlightUnit>> {
        match side {
            Side::Left => self.left.running(),
            Side::Right => self.right.running(),
        }
    }

    /// The multi-function display, if it has power.
    pub(crate) fn multi_function(&self) -> Option<Running<'_, MultiFunction>> {
        self.centre.running()
    }

    /// The touchscreen controller of this `side`, if it has power.
    pub(crate) fn controller(&self, side: Side) -> Option<Running<'_, Controller>> {
        let [left, right] = &self.controllers;
        match side {
            Side::Left => left.running(),
            Side::Right => right.running(),
        }
    }
}

#[cfg(test)]
mod tests;
