// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

use std::vec;
use std::vec::Vec;

use super::*;

/// The crew sees this altitude.
fn at(feet: f64) -> Present {
    Present {
        altitude: Some(Feet(feet)),
        ..Present::default()
    }
}

fn turn(clicks: i8, held: bool) -> Act {
    Act::TurnAltitude { clicks, held }
}

/// [3: PFD-041]
#[test]
fn the_knob_for_the_altitude_goes_by_a_thousand_feet_and_held_down_by_a_hundred() {
    let mut crew = Crew::default();
    assert_eq!(crew.altitude(Time::START), None);
    let mut feet = |act: Act| {
        crew.act(act, &at(3_020.0));
        crew.altitude(Time::START).unwrap().feet
    };
    assert_eq!(feet(turn(2, false)), 5_000);
    assert_eq!(feet(turn(-1, true)), 4_900);
    assert_eq!(feet(turn(3, true)), 5_200);
    assert_eq!(feet(turn(-1, false)), 4_200);
    assert_eq!(feet(turn(100, false)), 45_000);
    assert_eq!(feet(turn(-100, false)), -1_000);
}

/// How the box looks at each half second while the aircraft goes to `feet` and stays there.
fn stays(crew: &mut Crew, from_ms: u64, feet: f64) -> (AltitudeLook, Vec<bool>) {
    let shown = |step: u64| {
        let millis = from_ms.saturating_add(step.saturating_mul(500));
        let now = Time::from_micros(millis.saturating_mul(1_000));
        crew.step(now, &at(feet));
        crew.altitude(now).unwrap()
    };
    let shown: Vec<flight::SelectedAltitude> = (0..14).map(shown).collect();
    let look = shown[0].look;
    assert!(shown.iter().all(|one| one.look == look));
    (look, shown.iter().map(|one| one.figures).collect())
}

/// The figures come and go for five seconds and stay then.
fn for_five_seconds() -> Vec<bool> {
    (0..14).map(|step| step >= 10 || step % 2 == 0).collect()
}

/// [3: PFD-045, PFD-046]
#[test]
fn the_box_changes_and_flashes_at_a_thousand_feet_and_at_two_hundred() {
    let mut crew = Crew::default();
    crew.act(turn(10, false), &at(0.0));
    let still = vec![true; 14];
    assert_eq!(stays(&mut crew, 0, 8_990.0), (AltitudeLook::Plain, still));
    let flashes = for_five_seconds();
    let near = stays(&mut crew, 10_000, 9_000.0);
    assert_eq!(near, (AltitudeLook::Approaching, flashes.clone()));
    let there = stays(&mut crew, 20_000, 9_800.0);
    assert_eq!(there, (AltitudeLook::Plain, flashes));
}

/// Of PFD-047 the tone is not here: nothing sounds yet.
///
/// [3: PFD-048]
#[test]
fn the_box_is_amber_when_the_altitude_is_left_again_until_another_is_selected() {
    let mut crew = Crew::default();
    crew.act(turn(10, false), &at(0.0));
    stays(&mut crew, 0, 10_000.0);
    let left = stays(&mut crew, 10_000, 10_201.0);
    assert_eq!(left, (AltitudeLook::Left, for_five_seconds()));
    // It is 799 feet above the new one, and nothing has been passed yet.
    crew.act(turn(-6, true), &at(10_201.0));
    let anew = stays(&mut crew, 20_000, 10_201.0);
    assert_eq!(anew, (AltitudeLook::Approaching, vec![true; 14]));
}

const fn inches(hundredths: u16) -> AltimeterSetting {
    AltimeterSetting::InchesOfMercury { hundredths }
}

/// [3: PFD-051, PFD-052]
#[test]
fn a_turn_at_standard_pressure_prepares_a_setting_and_a_push_sets_it() {
    let mut crew = Crew::default();
    let mut after = |act: Act| {
        crew.act(act, &Present::default());
        (crew.setting(Side::Left), crew.prepared(Side::Left))
    };
    let standard = AltimeterSetting::Standard;
    let turn = |clicks: i8| Act::TurnSetting(Side::Left, clicks);
    let push = Act::PushSetting(Side::Left);
    assert_eq!(after(turn(-1)), (standard, Some(inches(2_991))));
    assert_eq!(after(turn(-3)), (standard, Some(inches(2_988))));
    assert_eq!(after(push), (inches(2_988), None));
    // Now a turn acts at once.
    assert_eq!(after(turn(5)), (inches(2_993), None));
    assert_eq!(after(push), (standard, None));
    assert_eq!(after(push), (standard, None));
}

#[test]
fn both_sides_have_one_setting_until_the_crew_parts_them() {
    let mut crew = Crew::default();
    let mut after = |acts: &[Act]| {
        for act in acts {
            crew.act(*act, &Present::default());
        }
        let settings = [Side::Left, Side::Right].map(|side| crew.setting(side));
        (settings, crew.settings_differ())
    };
    let turn = [
        Act::PushSetting(Side::Right),
        Act::TurnSetting(Side::Right, 2),
    ];
    assert_eq!(after(&turn), ([AltimeterSetting::Standard; 2], false));
    let push = [Act::PushSetting(Side::Left)];
    assert_eq!(after(&push), ([inches(2_994); 2], false));
    let part = [Act::SyncSettings(false), Act::TurnSetting(Side::Right, 1)];
    assert_eq!(after(&part), ([inches(2_994), inches(2_995)], true));
    assert_eq!(
        after(&[Act::SyncSettings(true)]),
        ([inches(2_994); 2], false)
    );
}
