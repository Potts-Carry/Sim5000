// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use sim5000_avionics::controller::{BarEnd, Zone, bar_end, home};
use sim5000_avionics::screens::Display;

/// [3: SYS-052]
#[test]
fn a_controller_has_five_zones() {
    assert_eq!(
        Zone::ALL,
        [
            Zone::Communication,
            Zone::Title,
            Zone::Contents,
            Zone::Buttons,
            Zone::Labels
        ]
    );
}

#[test]
fn title_and_end_of_the_bar_follow_the_display_under_control() {
    for display in Display::ALL {
        let expected = if display == Display::MultiFunction {
            ("Home", BarEnd::Transponder)
        } else {
            ("PFD Home", BarEnd::TrafficMap)
        };
        assert_eq!((home(display), bar_end(display)), expected);
    }
}
