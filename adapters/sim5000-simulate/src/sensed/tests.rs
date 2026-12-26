// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::*;

const UP: Option<f64> = Some(27.5);

/// The setting of an aircraft that does not exist.
fn supply() -> Supply {
    Supply {
        signal: "made_up.for_a_test".to_owned(),
        least_v: 18.0,
    }
}

/// An aircraft that tells another voltage first and that of the display in `unit`.
fn told(unit: &str) -> Vec<Signal> {
    let supply = Signal::quantity(&supply().signal, unit);
    vec![Signal::quantity("made_up.other", "V"), supply]
}

#[test]
fn a_display_has_power_from_its_least_voltage_on() {
    let sensors = Sensors::among(&told("V"), Some(&supply()));
    for (volts, powered) in [
        (UP, true),
        (Some(18.0), true),
        (Some(17.9), false),
        (Some(0.0), false),
        (Some(f64::NAN), false),
        (None, false),
    ] {
        assert_eq!(sensors.left_has_power(&[UP, volts]), powered, "{volts:?}");
    }
    assert!(!sensors.left_has_power(&[]), "a list that is too short");
}

#[test]
fn a_display_of_whose_supply_nothing_is_known_has_power() {
    let supply = supply();
    for (told, supply) in [
        (told("V"), None),
        (Vec::new(), Some(&supply)),
        (told("mV"), Some(&supply)),
    ] {
        let sensors = Sensors::among(&told, supply);
        assert!(sensors.left_has_power(&[UP, None]));
        assert!(sensors.left_has_power(&[]));
    }
}

#[test]
fn a_set_steps_every_twenty_milliseconds() {
    let period = Set::switched_on(&[], None).period();
    assert_eq!(period, TickSpan::from_ticks(TICKS_PER_SECOND / 50));
}
