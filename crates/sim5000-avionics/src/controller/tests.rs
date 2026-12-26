// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

use std::string::ToString;

use avionics_base::readings::{Failure, Range};

use super::*;

/// A radio that is tuned to this.
fn on(khz: f64) -> Reading<Kilohertz> {
    Reading::measured(khz, Range::new(0.0, 1.0e6).unwrap())
}

fn printed(khz: f64, spacing: Spacing) -> Option<std::string::String> {
    Channel::new(on(khz), spacing).map(|channel| channel.to_string())
}

#[test]
fn a_channel_prints_as_wide_as_its_spacing_needs() {
    for (khz, spacing, text) in [
        (133_300.0, Spacing::Wide, "133.30"),
        (136_975.0, Spacing::Wide, "136.97"),
        (118_025.0, Spacing::Wide, "118.02"),
        (118_000.0, Spacing::Wide, "118.00"),
        (133_305.0, Spacing::Narrow, "133.305"),
        (133_300.0, Spacing::Narrow, "133.300"),
        (118_005.0, Spacing::Narrow, "118.005"),
    ] {
        assert_eq!(printed(khz, spacing).as_deref(), Some(text));
    }
}

/// 121.505 cut to two decimals would name the channel 121.500.
#[test]
fn a_channel_between_two_others_is_never_cut() {
    assert_eq!(
        printed(121_505.0, Spacing::Wide).as_deref(),
        Some("121.505")
    );
}

#[test]
fn a_radio_that_tells_no_channel_has_none() {
    for khz in [0.0, 117_975.0, 137_000.0] {
        assert_eq!(printed(khz, Spacing::Wide), None);
    }
    for reading in [Reading::no_data(), Reading::failed(Failure::Told)] {
        assert_eq!(Channel::new(reading, Spacing::Wide), None);
    }
}
