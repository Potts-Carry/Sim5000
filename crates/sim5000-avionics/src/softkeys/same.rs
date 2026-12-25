// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Softkeys that are the same in both modes of a flight display.
use super::{Device, Level, Softkey};

pub const ACTIVE_NAV: Softkey = Softkey::choice("Active NAV", "SYS-244", &["FMS", "VOR1", "VOR2"]);
pub const DETAIL: Softkey =
    Softkey::choice("Detail", "SYS-247", &["All", "DCLTR 1", "DCLTR 2", "Least"]);
pub const TERRAIN: Softkey =
    Softkey::choice("Terrain", "SYS-250", &["Off", "Absolute", "Relative"]);
pub const DATA_LINK: Softkey = Softkey::choice(
    "Data Link",
    "SYS-251",
    &["Satellite Radio", "Gateway", "ACARS"],
);
pub const WX_OVERLAY: Softkey =
    Softkey::choice("WX Overlay", "SYS-252", &["Off", "WX Radar", "ACARS"]);
pub const AOA: Softkey = Softkey::choice("AOA", "SYS-264", &["Auto", "On", "Off"]);
pub const NEXRAD: Softkey = Softkey::choice("NEXRAD", "SYS-286", &["CMP", "BAS"]);

pub const PATH_MARKER: [Softkey; 1] = [Softkey::switch("FPM Enable")];
pub const WIND: [Softkey; 4] = [
    Softkey::acts("Option 1"),
    Softkey::acts("Option 2"),
    Softkey::acts("Option 3"),
    Softkey::acts("Off"),
];
pub const ALTITUDE_UNITS: [Softkey; 3] = [
    Softkey::switch("Meters"),
    Softkey::acts("IN"),
    Softkey::acts("HPA"),
];
pub const ATTITUDE_SOURCE: [Softkey; 2] = [Softkey::acts("ATT/HDG1"), Softkey::acts("ATT/HDG2")];
pub const RADAR: [Softkey; 7] = [
    Softkey::choice("Mode", "SYS-267", &["Standby", "On"]),
    Softkey::choice("Display", "SYS-268", &["Weather", "Ground"]),
    Softkey::acts("Tilt Down"),
    Softkey::acts("Tilt Up"),
    Softkey::acts("Gain -"),
    Softkey::acts("Gain +"),
    Softkey::opens("Features", Level::RadarFeatures),
];
pub const RADAR_FEATURES: [Softkey; 2] = [
    Softkey::switch("Altitude COMP Tilt"),
    Softkey::switch("Stabilizer"),
];

/// The level of the sensors; `row` puts the gyro mode there.
pub const fn sensors(row: &'static str) -> [Softkey; 2] {
    [
        Softkey::opens("HDG Mode", Level::HeadingMode).with(Device::GyroMode, row),
        Softkey::opens("ATT/HDG Settings", Level::AttitudeSource),
    ]
}

/// The level of the gyro mode. The two tables of the original differ in the words of `DG`.
pub const fn heading_mode(row: &'static str, words: &'static [&'static str]) -> [Softkey; 4] {
    [
        Softkey::choice("DG", row, words),
        Softkey::acts("HDG-"),
        Softkey::acts("HDG+"),
        Softkey::opens("Sync To", Level::HeadingSync),
    ]
}

pub const HEADING_SYNC: [Softkey; 2] = [Softkey::acts("HDG Sync"), Softkey::acts("TRK Sync")];
