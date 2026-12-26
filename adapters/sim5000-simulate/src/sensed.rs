// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the simulator tells a set, and the only file here that sees it.
//!
//! The simulator's readings also hold how the aircraft really moves, for standby instruments that bring
//! errors of their own, and the world around it. Neither is taken: the shared adapter makes messages of
//! what the sensors measure, and nothing else goes on from here.

use avionics_base::readings::{AirData, Attitude, Heading, Message, Track, Utc, Variation};
use avionics_base::time::{STEP, Time};
use avionics_simulate::instant;
use sim_avionics_bay::{InstalledAvionics, PanelKey, Readings, ServoDemand, Signal, Units, Wanted};
use sim_core::{TICKS_PER_SECOND, TickSpan};

use crate::Supply;
use crate::flight::RANGES;
use crate::set::Set;

/// The units that this deck reads: one attitude reference, one air data unit and one satellite receiver. It
/// asks for no standby instrument, for which the simulator would tell how the aircraft really moves.
const UNITS: Units = Units {
    receivers: 1,
    attitudes: 1,
    air: 1,
    standby: 0,
};

/// What a set reads of its aircraft. A copy goes on from the same moment.
#[derive(Debug, Clone)]
pub(crate) struct Sensors {
    wanted: Wanted,
    /// From which voltage on the left flight display works, where its supply is known.
    left_least_v: Option<f64>,
    /// The units, with what each of them said last. When a flight is taken back, the copy that goes on has
    /// what they had said by then, so the event need not be told to them.
    units: avionics_simulate::Sensors,
}

/// What the deck takes of one step. Each message has the instant at which its unit measured; one that is
/// not there has never come.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Sensed {
    /// The instant of the step.
    pub(crate) now: Time,
    /// Whether the left flight display has power.
    pub(crate) left_has_power: bool,
    /// How the aircraft lies and turns.
    pub(crate) attitude: Option<Message<Attitude>>,
    /// Where its nose points.
    pub(crate) heading: Option<Message<Heading>>,
    /// What the air says.
    pub(crate) air: Option<Message<AirData>>,
    /// How it goes over the ground.
    pub(crate) track: Option<Message<Track>>,
    /// How far magnetic north is from true north where it is.
    pub(crate) variation: Option<Message<Variation>>,
    /// What time it is.
    pub(crate) utc: Option<Message<Utc>>,
}

impl Sensors {
    /// Finds what a set reads among the signals `told` in its aircraft: the voltage of `left_supply`. Its
    /// units have said nothing yet.
    pub(crate) fn among(told: &[Signal], left_supply: Option<&Supply>) -> Self {
        let volts = left_supply.map(|supply| Signal::quantity(&supply.signal, "V"));
        Self {
            wanted: Wanted::among(told, volts.into_iter().collect()),
            left_least_v: left_supply.map(|supply| supply.least_v),
            units: avionics_simulate::Sensors::new(UNITS, RANGES),
        }
    }

    /// Whether the left flight display has power, by the values of the signals.
    ///
    /// Where no supply is named, or the aircraft does not tell its voltage, nothing is known of it, and the
    /// display has power for as long as the set is switched on. The simulator warns of every signal that is
    /// wanted and not told. Where the voltage is told and has no value now, its sensor has no power,
    /// nor has the display.
    pub(crate) fn left_has_power(&self, values: &[Option<f64>]) -> bool {
        let Some(least_v) = self
            .left_least_v
            .filter(|_| self.wanted.untold().is_empty())
        else {
            return true;
        };
        let volts = self.wanted.read(values, 0);
        volts.is_some_and(|volts| volts >= least_v)
    }

    /// Takes what the deck needs of `readings`: the first unit of each kind.
    fn sensed(&mut self, readings: &Readings<'_>) -> Sensed {
        let left_has_power = self.left_has_power(readings.signals);
        let units = self.units.sense(readings).readings();
        Sensed {
            now: instant(readings.now),
            left_has_power,
            attitude: units.attitude.first().copied(),
            heading: units.heading.first().copied(),
            air: units.air.first().copied(),
            track: units.track.first().copied(),
            variation: units.variation,
            utc: units.utc.first().copied(),
        }
    }
}

/// There is no route, no autopilot and no knob yet. A set says so, and leaves the controls to the pilot.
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

    fn press(&mut self, _key: PanelKey) {}

    fn wanted(&self) -> Option<&Wanted> {
        let wanted = &self.sensors().wanted;
        (!wanted.signals().is_empty()).then_some(wanted)
    }
}

/// Steps `set` at `now` in an aircraft whose units have `attitude`, `air` and `fix`.
#[cfg(test)]
pub(crate) fn step_with(
    set: &mut Set,
    now: sim_core::SimInstant,
    attitude: Option<sim_core::StampedReading<sim_avionics_bay::Attitude>>,
    air: Option<sim_core::StampedReading<sim_avionics_bay::AirData>>,
    fix: Option<sim_avionics_bay::SatelliteFix>,
) {
    let calm = sim_atmosphere::StandardAtmosphere;
    let _: ServoDemand = set.step(&Readings {
        now,
        receivers: &[sim_avionics_bay::SatelliteReceiver {
            fix,
            satellites: &[],
        }],
        attitudes: &[attitude],
        air: &[air],
        standby: &[],
        airframe: &sim_core::AirframeArticulation::default(),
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
        servos: sim_avionics_bay::ServoReport::default(),
        signals: &[],
        signals_at: None,
    });
}

#[cfg(test)]
mod tests;
