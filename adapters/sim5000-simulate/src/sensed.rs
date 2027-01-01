// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the simulator tells a set, and the only file here that sees it.
//!
//! The simulator's readings also hold how the aircraft really moves, for standby instruments that bring
//! errors of their own, and the world around it. Neither is taken: the shared adapter makes messages of
//! what the sensors measure, and nothing else goes on from here.

use avionics_base::readings::{
    self as told, AirData, Attitude, Engine, Heading, Message, Position, Tank, Track, Transponder,
    Unit, UnitKind, Utc, Variation,
};
use avionics_base::time::{STEP, Time};
use avionics_base::transponder::Squawk;
use avionics_simulate::{NoTransponder, instant};
use sim_avionics_bay::{InstalledAvionics, PanelKey, Readings, ServoDemand, Signal, Units, Wanted};
use sim_core::{TICKS_PER_SECOND, TickSpan};
use sim5000_avionics::crew::{Act, Side};
use sim5000_avionics::messages::Health;
use sim5000_avionics::reading::State;
use sim5000_avionics::strip::MOST_TANKS;
use sim5000_avionics::units::{Choice, Sides};

use crate::Supply;
use crate::controller::SQUAWK;
use crate::controls::{Controls, controls};
use crate::engines::POWERPLANT;
use crate::flight::{RANGES, shown};
use crate::set::Set;

/// The units that this deck reads: an attitude reference, an air data unit and a satellite receiver for each
/// side. It asks for no standby instrument, for which the simulator would tell how the aircraft really moves.
const UNITS: Units = Units {
    receivers: 2,
    attitudes: 2,
    air: 2,
    standby: 0,
};

/// What a set reads of its aircraft. A copy goes on from the same moment.
#[derive(Debug, Clone)]
pub(crate) struct Sensors {
    wanted: Wanted,
    /// What is known of the supply of the left flight display.
    left_feed: Option<Feed>,
    /// And of that of the right one.
    right_feed: Option<Feed>,
    /// And of that of the multi-function display.
    centre_feed: Option<Feed>,
    /// And of those of the left and the right controller.
    controller_feeds: [Option<Feed>; 2],
    /// Where the first of the controls stands among the signals wanted. The others follow it.
    first_control: usize,
    controls: Controls,
    /// The units, with what each of them said last. When a flight is taken back, the copy that goes on has
    /// what they had said by then, so the event need not be told to them.
    units: avionics_simulate::Sensors,
}

/// The voltage of a display that the aircraft tells.
#[derive(Debug, Clone, Copy)]
struct Feed {
    /// Where it stands among the signals wanted.
    nth: usize,
    /// The display works from this voltage on.
    least_v: f64,
}

/// What the deck takes of one step.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Sensed {
    /// The instant of the step.
    pub(crate) now: Time,
    /// What there is for the left flight display.
    pub(crate) left: Sources,
    /// What there is for the right one.
    pub(crate) right: Sources,
    /// What there is for the multi-function display, which takes the air of either side.
    pub(crate) centre: Machinery,
    /// Whether a wheel carries the aircraft. An aircraft that tells nothing of its wheels cannot be told from
    /// one in the air, so only `Some(true)` is sure.
    pub(crate) on_ground: Option<bool>,
    /// What there is for the two touchscreen controllers.
    pub(crate) desk: Desk,
}

/// What the touchscreen controllers have.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Desk {
    /// Whether the left and the right one have power.
    pub(crate) have_power: [bool; 2],
    /// What the transponder says, the only one.
    pub(crate) transponder: Option<Message<Transponder>>,
}

/// What the multi-function display has of the unit that hears the engines and the tanks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Machinery {
    /// Whether the display has power.
    pub(crate) has_power: bool,
    /// The left and the right engine.
    pub(crate) engines: [Option<Message<Engine>>; 2],
    /// Every tank that the simulator can tell of.
    pub(crate) tanks: [Option<Message<Tank>>; MOST_TANKS],
}

/// What the units of a side say, or those that a flight display takes. Each message has the instant at which its unit
/// measured; one that is not there has never come.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Sources {
    /// Whether the display has power.
    pub(crate) has_power: bool,
    /// How the aircraft lies and turns.
    pub(crate) attitude: Option<Message<Attitude>>,
    /// Where its nose points.
    pub(crate) heading: Option<Message<Heading>>,
    /// What the air says.
    pub(crate) air: Option<Message<AirData>>,
    /// Where it is, and whether the receiver vouches for that.
    pub(crate) position: Option<Message<Position>>,
    /// How it goes over the ground.
    pub(crate) track: Option<Message<Track>>,
    /// How far magnetic north is from true north where it is. Both sides have the same.
    pub(crate) variation: Option<Message<Variation>>,
    /// What time it is.
    pub(crate) utc: Option<Message<Utc>>,
}

impl Sensors {
    /// Finds what a set reads among the signals `told` in its aircraft: the voltages of the supplies of the
    /// left and the right flight display, of the multi-function display and of the left and the right
    /// controller, and how the deck's own controls stand. Its units have said nothing yet.
    pub(crate) fn among(told: &[Signal], supplies: [Option<&Supply>; 5]) -> Self {
        let volts = supplies.iter().flatten();
        let volts = volts.map(|supply| Signal::quantity(&supply.signal, "V"));
        let mut wanted: Vec<Signal> = volts.collect();
        let first_control = wanted.len();
        wanted.extend(controls().map(|control| control.signal()));
        let wanted = Wanted::among(told, wanted);
        let mut nth = 0..;
        let [left_feed, right_feed, centre_feed, on_left, on_right] = supplies.map(|supply| {
            let (supply, nth) = (supply?, nth.next()?);
            let mut untold = wanted.untold().iter();
            let is_told = untold.all(|untold| untold.wanted.name != supply.signal);
            let least_v = supply.least_v;
            is_told.then_some(Feed { nth, least_v })
        });
        Self {
            wanted,
            left_feed,
            right_feed,
            centre_feed,
            controller_feeds: [on_left, on_right],
            first_control,
            controls: Controls::default(),
            units: avionics_simulate::Sensors::new(UNITS, RANGES)
                .with_powerplant(POWERPLANT)
                .with_transponder(SQUAWK.0, SQUAWK.1),
        }
    }

    /// Hands `squawk` to the transponder of the set, which does it at the next step.
    pub(crate) fn squawk(&mut self, squawk: &Squawk) -> Result<(), NoTransponder> {
        self.units.squawk(squawk)
    }

    /// Whether the display on `feed` has power, by the values of the signals.
    ///
    /// Where no supply is named, or the aircraft does not tell its voltage, nothing is known of it, and the
    /// display has power for as long as the set is switched on. The simulator warns of every signal that is
    /// wanted and not told. Where the voltage is told and has no value now, its sensor has no power,
    /// nor has the display.
    fn has_power(&self, feed: Option<Feed>, values: &[Option<f64>]) -> bool {
        feed.is_none_or(|feed| {
            let volts = self.wanted.read(values, feed.nth);
            volts.is_some_and(|volts| volts >= feed.least_v)
        })
    }

    /// What the crew has done at the deck's own controls since the last step, by the values of the signals.
    fn acts(&mut self, values: &[Option<f64>]) -> Vec<Act> {
        let (wanted, first) = (&self.wanted, self.first_control);
        let read = |place| wanted.read(values, first.checked_add(place)?);
        self.controls.acts(read)
    }

    /// Takes what the deck needs of `readings`: the first unit of each kind for the left flight display, the
    /// second for the right one.
    fn sensed(&mut self, readings: &Readings<'_>) -> Sensed {
        let feeds = [self.left_feed, self.right_feed, self.centre_feed];
        let [left, right, centre] = feeds.map(|feed| self.has_power(feed, readings.signals));
        let have_power = self.controller_feeds;
        let have_power = have_power.map(|feed| self.has_power(feed, readings.signals));
        let units = self.units.sense(readings).readings();
        let now = instant(readings.now);
        let airframe = units.airframe.map(|message| message.read_at(now));
        Sensed {
            now,
            left: Sources::among(&units, 1, left),
            right: Sources::among(&units, 2, right),
            centre: Machinery::among(&units, centre),
            on_ground: airframe.and_then(|airframe| airframe.on_ground.known()),
            desk: Desk {
                have_power,
                transponder: units.transponders.first().copied(),
            },
        }
    }
}

impl Sensed {
    /// How the units of the left and of the right side do, whichever display takes them.
    pub(crate) fn health(&self) -> [Health; 2] {
        [&self.left, &self.right].map(|own| {
            let air = own.air.map(|message| message.read_at(self.now));
            let attitude = own.attitude.map(|message| message.read_at(self.now));
            let track = own.track.map(|message| message.read_at(self.now));
            Health {
                air: air.map_or(State::NoData, |air| shown(air.pressure_altitude).state()),
                attitude: attitude.map_or(State::NoData, |lies| shown(lies.pitch).state()),
                receiver_gives: track.is_some_and(|track| track.ground_speed.valid().is_some()),
            }
        })
    }

    /// What the left and the right display have when each takes the units that `choice` gives it, and which
    /// those are.
    pub(crate) fn taken(&self, choice: &Choice) -> [(Sides, Sources); 2] {
        // A solution that its receiver vouches for is better than another one, and any is better than none.
        let [left, right] = self.health().map(|side| side.receiver_gives);
        let left = (left, left && self.left.has_good_position(self.now));
        let right = (right, right && self.right.has_good_position(self.now));
        let [left, right] = choice.units([left >= right, right >= left]);
        let from = |side| match side {
            Side::Left => &self.left,
            Side::Right => &self.right,
        };
        let taken = |units: Sides, own: &Sources| Sources {
            has_power: own.has_power,
            attitude: from(units.attitude).attitude,
            heading: from(units.attitude).heading,
            air: from(units.air).air,
            position: from(units.receiver).position,
            track: from(units.receiver).track,
            variation: own.variation,
            utc: from(units.receiver).utc,
        };
        [
            (left, taken(left, &self.left)),
            (right, taken(right, &self.right)),
        ]
    }
}

impl Sources {
    /// What the units with this `number` say, for a display that has power or not.
    ///
    /// They are found by their number and never by their place: a unit that has not spoken yet is not among
    /// them, and the display would pass the values of the other side for its own.
    fn among(units: &told::Readings<'_>, number: u8, has_power: bool) -> Self {
        Self {
            has_power,
            attitude: of(units.attitude, UnitKind::Attitude, number),
            heading: of(units.heading, UnitKind::Attitude, number),
            air: of(units.air, UnitKind::AirData, number),
            position: of(units.position, UnitKind::SatelliteReceiver, number),
            track: of(units.track, UnitKind::SatelliteReceiver, number),
            variation: units.variation,
            utc: of(units.utc, UnitKind::SatelliteReceiver, number),
        }
    }

    /// Whether there is a position by satellite at `now` that the receiver vouches for. How far off it may be
    /// is not weighed: that depends on the phase of flight, which this deck does not know yet.
    pub(crate) fn has_good_position(&self, now: Time) -> bool {
        let position = self.position.map(|message| message.read_at(now));
        position.is_some_and(|position| {
            position.place().is_some() && position.is_vouched_for.known() == Some(true)
        })
    }
}

impl Machinery {
    /// What is said of each engine and of each tank, found by its number.
    fn among(units: &told::Readings<'_>, has_power: bool) -> Self {
        let numbers = |place: usize| u8::try_from(place).ok()?.checked_add(1);
        let engine = |place| {
            let mut engines = units.engines.iter().copied();
            engines.find(|said| Some(said.read_at(said.at()).engine.get()) == numbers(place))
        };
        let tank = |place| {
            let mut tanks = units.tanks.iter().copied();
            tanks.find(|said| Some(said.read_at(said.at()).tank.get()) == numbers(place))
        };
        Self {
            has_power,
            engines: std::array::from_fn(engine),
            tanks: std::array::from_fn(tank),
        }
    }
}

/// What unit `number` of its `kind` says among `messages`.
fn of<T: Copy>(messages: &[Message<T>], kind: UnitKind, number: u8) -> Option<Message<T>> {
    let unit = Unit { kind, number };
    let mut messages = messages.iter();
    messages.find(|said| said.from().unit() == unit).copied()
}

/// There is no route and no autopilot yet. A set says so, and leaves the controls to the pilot.
impl InstalledAvionics for Set {
    fn period(&self) -> TickSpan {
        let millis = u64::try_from(STEP.as_millis()).unwrap_or(u64::MAX);
        TickSpan::from_ticks((TICKS_PER_SECOND / 1_000).saturating_mul(millis))
    }

    fn units(&self) -> Units {
        UNITS
    }

    fn step(&mut self, readings: &Readings<'_>) -> ServoDemand {
        self.begin(instant(readings.now));
        for act in self.sensors_mut().acts(readings.signals) {
            self.act(act);
        }
        let sensed = self.sensors_mut().sensed(readings);
        self.go_on(&sensed);
        ServoDemand::default()
    }

    fn copy(&self) -> Box<dyn InstalledAvionics> {
        Box::new(self.clone())
    }

    fn take_autopilot(&mut self) -> bool {
        false
    }

    /// What the crew does comes from the deck's own controls. Of these keys only the one for an autopilot is
    /// left, which the deck does not have.
    fn press(&mut self, _: PanelKey) {}

    fn wanted(&self) -> Option<&Wanted> {
        let wanted = &self.sensors().wanted;
        (!wanted.signals().is_empty()).then_some(wanted)
    }
}

/// What the units of one side of an aircraft have measured, if they give anything.
#[cfg(test)]
#[derive(Clone, Copy, Default)]
pub(crate) struct Measured {
    pub(crate) attitude: Option<sim_core::StampedReading<sim_avionics_bay::Attitude>>,
    pub(crate) air: Option<sim_core::StampedReading<sim_avionics_bay::AirData>>,
    pub(crate) fix: Option<sim_avionics_bay::SatelliteFix>,
}

/// Steps `set` at `now` in an aircraft whose units on the left and on the right have measured `sides`, and
/// that tells `signals`.
#[cfg(test)]
pub(crate) fn step_with(
    set: &mut Set,
    now: sim_core::SimInstant,
    sides: [Measured; 2],
    signals: &[Option<f64>],
) {
    step_in(
        set,
        now,
        sides,
        signals,
        &sim_core::AirframeArticulation::default(),
    );
}

/// The same in an aircraft whose engines and tanks are as `airframe` has them.
#[cfg(test)]
pub(crate) fn step_in(
    set: &mut Set,
    now: sim_core::SimInstant,
    sides: [Measured; 2],
    signals: &[Option<f64>],
    airframe: &sim_core::AirframeArticulation,
) {
    let calm = sim_atmosphere::StandardAtmosphere;
    let _: ServoDemand = set.step(&Readings {
        now,
        receivers: &sides.map(|side| sim_avionics_bay::SatelliteReceiver {
            fix: side.fix,
            satellites: &[],
        }),
        attitudes: &sides.map(|side| side.attitude),
        air: &sides.map(|side| side.air),
        standby: &[],
        airframe,
        airframe_at: now,
        antenna: sim_navaids::Listener {
            at: now,
            position: sim_geo::Geodetic::from_degrees(60.0, -30.0, 1_000.0),
            velocity_ecef_m_s: glam::DVec3::ZERO,
            geoid_m: 60.0,
            heading_rad: 0.0,
            pitch_rad: 0.0,
            roll_rad: 0.0,
            runway: None,
        },
        around: sim_rf::RfScene {
            air: &calm,
            surface: &sim_rf::OpenSea,
            emitters: &[],
            utc: sim_geo::UtcTime::from_unix_seconds(0.0),
        },
        traffic: &[],
        weather: &calm,
        sky: sim_geo::UtcTime::from_unix_seconds(0.0),
        servos: sim_avionics_bay::ServoReport::default(),
        signals,
        signals_at: None,
    });
}

#[cfg(test)]
mod tests;
