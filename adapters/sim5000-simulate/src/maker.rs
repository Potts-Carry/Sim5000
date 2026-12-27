// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Which aircraft this deck is for.

use sim_avionics_bay::{AvionicsMaker, InstalledAvionics, PanelControl, PowerOn, Tail};

use crate::Set;
use crate::controls::controls;

/// The simulator's name of the aircraft whose cockpit has the screens of this deck.
const AIRCRAFT: &str = "longitude";

/// What a display unit is supplied with, by what its aircraft tells of it.
#[derive(Debug, Clone, PartialEq)]
pub struct Supply {
    /// The signal of its voltage, as the aircraft calls it.
    pub signal: String,
    /// The unit works from this voltage on.
    pub least_v: f64,
}

/// Installs this deck.
///
/// The supplies are settings because their names and their voltages belong to the aircraft. The one that the
/// simulator has now tells no signals, so nothing is set by default.
#[derive(Debug, Clone, Default)]
pub struct Maker {
    /// The supply of the left flight display, if it is known. Without it the display has power for as long
    /// as the set is switched on.
    pub left_supply: Option<Supply>,
    /// The supply of the right flight display, in the same way.
    pub right_supply: Option<Supply>,
    /// The supply of the multi-function display, in the same way.
    pub centre_supply: Option<Supply>,
    /// The supply of the left touchscreen controller, in the same way.
    pub left_controller_supply: Option<Supply>,
    /// The supply of the right touchscreen controller, in the same way.
    pub right_controller_supply: Option<Supply>,
}

impl AvionicsMaker for Maker {
    fn fits(&self, tail: &Tail<'_>) -> bool {
        tail.aircraft == AIRCRAFT
    }

    fn name(&self) -> Option<&str> {
        Some("Sim5000")
    }

    fn controls(&self, _tail: &Tail<'_>) -> Vec<PanelControl> {
        controls().collect()
    }

    fn switch_on(&self, _tail: &Tail<'_>, power: PowerOn) -> Box<dyn InstalledAvionics> {
        let supplies = [
            &self.left_supply,
            &self.right_supply,
            &self.centre_supply,
            &self.left_controller_supply,
            &self.right_controller_supply,
        ];
        let supplies = supplies.map(Option::as_ref);
        Box::new(Set::switched_on(&power.signals, supplies))
    }
}

#[cfg(test)]
mod tests {
    use sim_avionics_bay::Wanted;

    use super::*;

    #[test]
    fn it_fits_one_aircraft_in_every_livery() {
        let fits = |aircraft, livery| {
            Maker::default().fits(&Tail {
                aircraft,
                livery,
                registration: "",
            })
        };
        assert!(fits("longitude", "one") && fits("longitude", "other"));
        assert!(!fits("c172s", "one"));
    }

    #[test]
    fn the_hangar_can_name_it() {
        assert_eq!(Maker::default().name(), Some("Sim5000"));
    }

    /// The simulator tells a set only of the controls that its maker names.
    #[test]
    fn the_controls_that_it_names_are_those_that_a_set_reads() {
        let named = Maker::default().controls(&Tail {
            aircraft: AIRCRAFT,
            livery: "",
            registration: "",
        });
        assert_eq!(PanelControl::first_repeated(&named), None);
        let told: Vec<_> = named.iter().map(PanelControl::signal).collect();
        let set = Set::switched_on(&told, [None; 5]);
        assert_eq!(set.wanted().map(Wanted::signals), Some(&*told));
    }
}
