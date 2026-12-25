// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The levels of Split Mode.
use super::{Device, Level, Page, Softkey, same};
use crate::screens::Mode;

/// A level of this mode.
const fn page(row: &'static str, level: Level, keys: &'static [Softkey]) -> Page {
    Page::new(row, Mode::Split, level, keys)
}

/// Every level, the top one first.
pub const PAGES: [Page; 20] = [
    page(
        "SYS-028",
        Level::Top,
        &[
            Softkey::acts("Traffic"),
            Softkey::opens("PFD Settings", Level::Settings),
            Softkey::switch("OBS"),
            same::ACTIVE_NAV,
            Softkey::opens("PFD Map Settings", Level::Map),
        ],
    ),
    page(
        "SYS-225",
        Level::Settings,
        &[
            Softkey::opens("Attitude Overlays", Level::AttitudeOverlays),
            Softkey::choice(
                "Bearing 1",
                "SYS-261",
                &["NAV1", "NAV2", "FMS", "ADF1", "ADF2", "Off"],
            ),
            Softkey::choice(
                "Bearing 2",
                "SYS-261",
                &["NAV1", "NAV2", "FMS", "ADF1", "ADF2", "Off"],
            ),
            Softkey::opens("Other PFD Settings", Level::OtherSettings),
        ],
    ),
    page(
        "SYS-226",
        Level::AttitudeOverlays,
        &[
            Softkey::opens("SVS Settings", Level::SyntheticVision),
            Softkey::switch("Synthetic Terrain"),
            Softkey::switch("Horizon Heading"),
            Softkey::opens("FPM Settings", Level::PathMarker),
            Softkey::opens("FPA Ref Settings", Level::PathAngle),
        ],
    ),
    page(
        "SYS-227",
        Level::SyntheticVision,
        &[
            Softkey::switch("Airport Signs"),
            Softkey::switch("SVS Traffic"),
        ],
    ),
    page("SYS-228", Level::PathMarker, &same::PATH_MARKER),
    page(
        "SYS-229",
        Level::PathAngle,
        &[
            Softkey::acts("-1"),
            Softkey::acts("-0.1"),
            Softkey::choice("FPA", "SYS-259", &["Auto", "On", "Off"]),
            Softkey::acts("+0.1"),
            Softkey::acts("+1"),
        ],
    ),
    page(
        "SYS-230",
        Level::OtherSettings,
        &[
            Softkey::opens("Wind", Level::Wind),
            same::AOA,
            Softkey::opens("Altitude Units", Level::AltitudeUnits),
            Softkey::opens("Sensors", Level::Sensors),
        ],
    ),
    page("SYS-231", Level::Wind, &same::WIND),
    page("SYS-232", Level::AltitudeUnits, &same::ALTITUDE_UNITS),
    page("SYS-233", Level::Sensors, &same::sensors("SYS-294")),
    page(
        "SYS-295",
        Level::HeadingMode,
        &same::heading_mode("SYS-298", &["Slave", "Free"]),
    )
    .with(Device::GyroMode),
    page("SYS-296", Level::HeadingSync, &same::HEADING_SYNC).with(Device::GyroMode),
    page("SYS-234", Level::AttitudeSource, &same::ATTITUDE_SOURCE),
    page(
        "SYS-235",
        Level::Map,
        &[
            Softkey::opens("HSI Map Layout", Level::MapLayout),
            Softkey::acts("Map Range -"),
            Softkey::acts("Map Range +"),
            Softkey::opens("WX Radar Controls", Level::Radar),
            Softkey::opens("Map Overlays", Level::MapOverlays),
        ],
    ),
    page(
        "SYS-236",
        Level::MapLayout,
        &[
            Softkey::acts("Map Off"),
            Softkey::acts("HSI Map"),
            Softkey::acts("HSI Traffic"),
        ],
    ),
    page("SYS-237", Level::Radar, &same::RADAR),
    page("SYS-238", Level::RadarFeatures, &same::RADAR_FEATURES),
    page(
        "SYS-239",
        Level::MapOverlays,
        &[
            same::TERRAIN,
            Softkey::opens("Data Link Settings", Level::DataLink),
            same::WX_OVERLAY,
            Softkey::switch("Satellite Radio Lightning")
                .with(Device::SatelliteRadioWeather, "SYS-288"),
            Softkey::switch("Gateway Lightning")
                .with(Device::SatelliteTelephone, "SYS-290")
                .at_the_same_place(),
            Softkey::opens("More", Level::MoreOverlays),
        ],
    ),
    page(
        "SYS-240",
        Level::DataLink,
        &[
            same::DATA_LINK,
            same::NEXRAD.with(Device::SatelliteRadioWeather, "SYS-284"),
            Softkey::switch("Storm Cell Movement").with(Device::SatelliteRadioWeather, "SYS-284"),
        ],
    ),
    page(
        "SYS-241",
        Level::MoreOverlays,
        &[
            Softkey::switch("METAR"),
            same::DETAIL,
            Softkey::switch("Weather Legend"),
            Softkey::switch("Traffic"),
        ],
    ),
];
