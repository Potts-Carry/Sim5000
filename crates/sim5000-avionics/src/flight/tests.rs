// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

use std::string::ToString;

use super::*;

#[test]
fn the_altimeter_setting_prints_as_the_original_does() {
    // The first and the third stand in its figures, the second has a zero that must not get lost.
    let print = |setting: Setting| setting.to_string();
    assert_eq!(print(Setting::Inches(2992)), "29.92IN");
    assert_eq!(print(Setting::Inches(3005)), "30.05IN");
    assert_eq!(print(Setting::Hectopascals(1013)), "1013HPA");
    assert_eq!(print(Setting::Standard), "STD BARO");
}

#[test]
fn a_display_that_knows_nothing_yet_has_no_altimeter_setting_either() {
    assert_eq!(Flight::UNKNOWN.setting, None);
}
