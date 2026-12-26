// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The buttons on the screens that only lead further: the first one and 'Utilities'.

use super::Screen;

/// What a button on such a screen is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Function {
    /// The navigation map.
    Map,
    /// The map of the traffic.
    Traffic,
    /// The weather.
    Weather,
    /// The terrain.
    Terrain,
    /// The way straight to a waypoint.
    DirectTo,
    /// The flight plan.
    FlightPlan,
    /// Departures, arrivals and approaches.
    Procedures,
    /// The charts.
    Charts,
    /// Tests and maintenance.
    AircraftSystems,
    /// The checklists.
    Checklist,
    /// Telephone, messages and music.
    Services,
    /// The utilities.
    Utilities,
    /// The messages of the controllers on the ground.
    Datalink,
    /// Weights, fuel and speeds.
    Performance,
    /// What is known of a waypoint.
    WaypointInfo,
    /// What is near.
    Nearest,
    /// The planning of a trip.
    TripPlanning,
    /// The minimum altitude of an approach.
    Minimums,
    /// What is counted over a trip.
    TripStatistics,
    /// The timer.
    Timer,
    /// The messages that the crew writes for later.
    ScheduledMessages,
    /// What the satellite receivers do.
    ReceiverStatus,
    /// The tasks after power-on.
    Initialization,
    /// Documents to read.
    Documents,
    /// A glass that feels nothing for a while.
    ScreenCleaning,
    /// The settings that belong to a crew.
    CrewProfile,
    /// The settings of the system.
    Setup,
}

/// The first screen, row by row: 02537-03a#s1-2-home-screen.
const HOME: [&[Function]; 4] = [
    &[
        Function::Map,
        Function::Traffic,
        Function::Weather,
        Function::Terrain,
    ],
    &[
        Function::DirectTo,
        Function::FlightPlan,
        Function::Procedures,
        Function::Charts,
    ],
    &[
        Function::AircraftSystems,
        Function::Checklist,
        Function::Services,
        Function::Utilities,
    ],
    &[
        Function::Datalink,
        Function::Performance,
        Function::WaypointInfo,
        Function::Nearest,
    ],
];

/// 'Utilities', row by row: 02537-03a#s1-2-utilities-screen.
const UTILITIES: [&[Function]; 4] = [
    &[Function::TripPlanning],
    &[
        Function::Minimums,
        Function::TripStatistics,
        Function::Timer,
        Function::ScheduledMessages,
    ],
    &[
        Function::ReceiverStatus,
        Function::Initialization,
        Function::Documents,
    ],
    &[
        Function::ScreenCleaning,
        Function::CrewProfile,
        Function::Setup,
    ],
];

impl Function {
    /// The rows of these buttons on `screen`, from above. Each row stands in the middle.
    #[must_use]
    pub const fn rows(screen: Screen) -> &'static [&'static [Self]] {
        match screen {
            Screen::Home => &HOME,
            Screen::Utilities => &UTILITIES,
            Screen::Timer | Screen::Minimums => &[],
        }
    }

    /// The screen that it opens. None while this deck does not have it: the button is there and is subdued.
    #[must_use]
    pub const fn opens(self) -> Option<Screen> {
        match self {
            Self::Utilities => Some(Screen::Utilities),
            Self::Timer => Some(Screen::Timer),
            Self::Minimums => Some(Screen::Minimums),
            _ => None,
        }
    }

    /// The lines of its label. 'Minimums' shows the source and the altitude below it.
    #[must_use]
    pub const fn label(self) -> &'static [&'static str] {
        match self {
            Self::Map => &["Map"],
            Self::Traffic => &["Traffic"],
            Self::Weather => &["Weather"],
            Self::Terrain => &["TAWS"],
            Self::DirectTo => &["Direct To"],
            Self::FlightPlan => &["Flight Plan"],
            Self::Procedures => &["PROC"],
            Self::Charts => &["Charts"],
            Self::AircraftSystems => &["Aircraft", "Systems"],
            Self::Checklist => &["Checklist"],
            Self::Services => &["Services"],
            Self::Utilities => &["Utilities"],
            Self::Datalink => &["ATC", "Datalink"],
            Self::Performance => &["PERF"],
            Self::WaypointInfo => &["Waypoint", "Info"],
            Self::Nearest => &["Nearest"],
            Self::TripPlanning => &["Trip", "Planning"],
            Self::Minimums => &["Minimums"],
            Self::TripStatistics => &["Trip Stats"],
            Self::Timer => &["Timer"],
            Self::ScheduledMessages => &["Scheduled", "Messages"],
            Self::ReceiverStatus => &["GPS Status"],
            Self::Initialization => &["Initialization"],
            Self::Documents => &["Documents"],
            Self::ScreenCleaning => &["Screen", "Cleaning"],
            Self::CrewProfile => &["Crew Profile"],
            Self::Setup => &["Setup"],
        }
    }
}
