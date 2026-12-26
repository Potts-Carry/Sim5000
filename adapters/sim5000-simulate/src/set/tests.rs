// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::*;
use crate::flight::tests::LEVEL;

/// Takes `steps` steps of level flight.
pub(crate) fn fly(set: &mut Set, steps: u32) {
    for _ in 0..steps {
        let now = set.next_instant();
        set.go_on(&Sensed { now, ..LEVEL });
    }
}

fn events(set: &Set) -> u64 {
    let events = set.shared.events.take();
    let last = events.last().get();
    set.shared.events.set(events);
    last
}

#[test]
fn steps_follow_one_another_by_a_step() {
    let mut set = Set::switched_on(&[], None);
    assert_eq!(set.next_instant(), Time::START.after(STEP));
    assert_eq!(set.next_instant(), Time::START.after(STEP).after(STEP));
    assert_eq!(events(&set), 0);
}

#[test]
fn a_copy_goes_on_exactly_as_the_set_does() {
    let mut set = Set::switched_on(&[], None);
    fly(&mut set, 3);
    let mut copy = set.clone();
    fly(&mut set, 2);
    fly(&mut copy, 2);
    let units = [&set, &copy].map(|set| set.unit(Display::LeftFlight));
    assert_eq!(units[0], units[1]);
    assert_eq!(set.now, copy.now);
}

#[test]
fn a_flight_that_is_taken_back_is_heard_of_once() {
    let mut set = Set::switched_on(&[], None);
    fly(&mut set, 3);
    let kept = set.clone();
    fly(&mut set, 1);
    assert_eq!(events(&set), 0, "a copy alone is no rewind");
    for times in 1..=2 {
        let mut back = kept.clone();
        fly(&mut back, 5);
        assert_eq!(events(&back), times);
        assert_ne!(back.deck, set.deck);
    }
}
