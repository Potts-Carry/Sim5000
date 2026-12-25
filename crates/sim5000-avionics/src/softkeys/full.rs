// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The levels of Full Mode.
use super::{Device, Level, Page, Softkey, same};
use crate::screens::Mode;

/// A level of this mode.
const fn page(row: &'static str, level: Level, keys: &'static [Softkey]) -> Page {
    Page::new(row, Mode::Full, level, keys)
}

/// Every level, the top one first.
pub const PAGES: [Page; 17] = [
    page(
        "SYS-025",
        Level::Top,
        &[
            Softkey::acts("Map Range -"),
            Softkey::acts("Map Range +"),
            Softkey::opens("PFD Map Settings", Level::Map),
            Softkey::switch("Traffic Map"),
            Softkey::opens("PFD Settings", Level::Settings),
            Softkey::switch("OBS"),
            same::ACTIVE_NAV,
            Softkey::opens("Sensors", Level::Sensors),
            Softkey::opens("WX Radar Controls", Level::Radar),
        ],
    ),
    page(
        "SYS-210",
        Level::Map,
        &[
            Softkey::opens("Map Layout", Level::MapLayout),
            same::DETAIL,
            Softkey::switch("Weather Legend"),
            Softkey::switch("Traffic"),
            Softkey::switch("Lightning Detector").with(Device::LightningDetector, "SYS-282"),
            same::TERRAIN,
            Softkey::opens("Data Link Settings", Level::DataLink),
            same::WX_OVERLAY,
            Softkey::switch("Satellite Radio Lightning")
                .with(Device::SatelliteRadioWeather, "SYS-287"),
            Softkey::switch("Gateway Lightning")
                .with(Device::SatelliteTelephone, "SYS-289")
                .at_the_same_place(),
            Softkey::switch("METAR"),
        ],
    ),
    page(
        "SYS-211",
        Level::MapLayout,
        &[
            Softkey::acts("Map Off"),
            Softkey::acts("Inset Map"),
            Softkey::acts("HSI Map"),
            Softkey::acts("Inset Traffic"),
            Softkey::acts("HSI Traffic"),
            Softkey::switch("HSI Track").always("SYS-306"),
        ],
    ),
    page(
        "SYS-212",
        Level::DataLink,
        &[
            same::DATA_LINK,
            Softkey::switch("Storm Cell Movement").with(Device::SatelliteRadioWeather, "SYS-283"),
            Softkey::switch("NEXRAD Animation").with(Device::SatelliteRadioWeather, "SYS-283"),
            same::NEXRAD.with(Device::SatelliteRadioWeather, "SYS-283"),
        ],
    ),
    page(
        "SYS-213",
        Level::Settings,
        &[
            Softkey::opens("Attitude Overlays", Level::AttitudeOverlays),
            Softkey::choice(
                "Bearing 1",
                "SYS-260",
                &["NAV1", "NAV2", "FMS", "ADF", "Off"],
            ),
            Softkey::choice(
                "Bearing 2",
                "SYS-260",
                &["NAV1", "NAV2", "FMS", "ADF", "Off"],
            ),
            Softkey::opens("Other PFD Settings", Level::OtherSettings),
        ],
    ),
    page(
        "SYS-214",
        Level::AttitudeOverlays,
        &[
            Softkey::switch("Synthetic Terrain"),
            Softkey::switch("Horizon Heading"),
            Softkey::switch("Airport Signs"),
            Softkey::opens("FPM Settings", Level::PathMarker),
            Softkey::switch("SVS Traffic"),
            Softkey::opens("FPA Ref Settings", Level::PathAngle),
        ],
    ),
    page("SYS-215", Level::PathMarker, &same::PATH_MARKER),
    page(
        "SYS-216",
        Level::PathAngle,
        &[
            Softkey::acts("-1"),
            Softkey::acts("-0.1"),
            Softkey::choice("FPA", "SYS-303", &["Off", "Manual", "Auto"]),
            Softkey::acts("+0.1"),
            Softkey::acts("+1"),
        ],
    ),
    page(
        "SYS-217",
        Level::OtherSettings,
        &[
            Softkey::opens("Wind", Level::Wind),
            same::AOA,
            Softkey::opens("Altitude Units", Level::AltitudeUnits),
        ],
    ),
    page("SYS-218", Level::Wind, &same::WIND),
    page("SYS-219", Level::AltitudeUnits, &same::ALTITUDE_UNITS),
    page("SYS-220", Level::Sensors, &same::sensors("SYS-291")),
    page(
        "SYS-292",
        Level::HeadingMode,
        &same::heading_mode("SYS-297", &["Sync", "Free"]),
    ),
    page("SYS-293", Level::HeadingSync, &same::HEADING_SYNC),
    page("SYS-221", Level::AttitudeSource, &same::ATTITUDE_SOURCE),
    page("SYS-222", Level::Radar, &same::RADAR),
    page("SYS-223", Level::RadarFeatures, &same::RADAR_FEATURES),
];
