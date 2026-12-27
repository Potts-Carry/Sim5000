// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The instruments of the display. Each is drawn by itself, so that one which cannot be drawn takes none of
//! the others away.

use sim_glass::{Canvas, LayerId};
use sim5000_avionics::unit::FlightUnit;

use super::{
    Scales, View, airspeed, altitude, attitude, compass, integrity, lower_edge, message_sign,
    minimum, notices, vertical_speed,
};
use crate::missing::Missing;

/// An instrument of the flight display.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Instrument {
    /// Sky and ground, pitch, bank and slip.
    Attitude,
    /// The words that name a unit of the other side in use.
    Notices,
    /// The sign that a system message is new.
    MessageSign,
    /// The strip along the lower edge with speeds, temperature and time.
    LowerEdge,
    /// The tape of the airspeed with the Mach number.
    Airspeed,
    /// The tape of the altitude with the selected one and the altimeter setting.
    Altitude,
    /// The box of the minimum altitude.
    Minimum,
    /// The scale of the vertical speed.
    VerticalSpeed,
    /// The compass with the track, the selected heading and the rate of turn.
    Compass,
    /// What there is to say of the position by satellite.
    Integrity,
}

impl Instrument {
    /// How far to the right it stands in a view of the display.
    pub(super) const fn aside(self, view: View) -> f32 {
        match self {
            Self::MessageSign => view.left,
            _ => view.aside,
        }
    }

    /// Every one, the lowest first: the box of the heading lies over the field of the attitude, and the
    /// compass reaches into the strip along the lower edge.
    pub(crate) const ALL: [Self; 10] = [
        Self::Attitude,
        Self::Notices,
        Self::MessageSign,
        Self::LowerEdge,
        Self::Airspeed,
        Self::Altitude,
        Self::Minimum,
        Self::VerticalSpeed,
        Self::Compass,
        Self::Integrity,
    ];

    pub(super) fn draw(self, canvas: &mut Canvas<'_>, scales: &Scales, unit: &FlightUnit) {
        let flight = unit.flight();
        match self {
            Self::Attitude => attitude::draw(canvas, scales, flight),
            Self::Notices => notices::draw(canvas, flight),
            Self::MessageSign => {
                if flight.message_sign {
                    message_sign::draw(canvas);
                }
            }
            Self::LowerEdge => lower_edge::draw(canvas, flight),
            Self::Airspeed => {
                let trend = unit.airspeed_trend_kt();
                airspeed::draw(canvas, scales, flight, unit.shown_mach(), trend);
            }
            Self::Altitude => altitude::draw(canvas, scales, flight, unit.minimum()),
            Self::Minimum => {
                if let Some(minimum) = unit.minimum() {
                    minimum::draw(canvas, minimum);
                }
            }
            Self::VerticalSpeed => {
                vertical_speed::draw(canvas, scales, flight.vertical_speed_fpm.valid());
            }
            Self::Compass => compass::draw(canvas, scales, flight),
            Self::Integrity => {
                if let Some(integrity) = unit.integrity() {
                    integrity::draw(canvas, integrity);
                }
            }
        }
    }

    /// Crosses out all of it. Assumed: the original has a cross for a value that is missing, and does not
    /// say what it does when it cannot draw.
    pub(super) fn cross_out(self, canvas: &mut Canvas<'_>) {
        let (field, look) = match self {
            Self::Attitude => (attitude::FIELD, Missing::Red),
            Self::Notices => (notices::WHOLE, Missing::Amber),
            Self::MessageSign => (message_sign::WHOLE, Missing::Amber),
            Self::LowerEdge => (lower_edge::WHOLE, Missing::Amber),
            Self::Airspeed => (airspeed::WHOLE, Missing::Red),
            Self::Altitude => (altitude::WHOLE, Missing::Red),
            Self::Minimum => (minimum::WHOLE, Missing::Amber),
            Self::VerticalSpeed => (vertical_speed::WHOLE, Missing::Amber),
            Self::Compass => (compass::WHOLE, Missing::Red),
            Self::Integrity => (integrity::WHOLE, Missing::Amber),
        };
        canvas.layer(LayerId::Failure);
        look.field(canvas, field);
        look.cross(canvas, field);
    }
}
