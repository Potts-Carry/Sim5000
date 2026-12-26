// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::step::Clock;
use avionics_base::time::Time;

use super::*;

/// A timer with the clock it runs on.
struct Run {
    clock: Clock,
    now: u64,
    timer: Timer,
}

impl Run {
    fn new() -> Self {
        let mut run = Self {
            clock: Clock::default(),
            now: 0,
            timer: Timer::default(),
        };
        run.pass(1);
        run
    }

    /// Lets so many tenths of a second pass, a tenth at a time. Gives the seconds and whether it runs.
    fn pass(&mut self, tenths: u32) -> (u32, bool) {
        for _ in 0..tenths {
            self.now = self.now.saturating_add(100_000);
            let tick = self.clock.tick(Time::from_micros(self.now)).unwrap();
            self.timer.step(&tick);
        }
        let face = self.timer.face();
        (face.seconds, face.runs)
    }
}

/// [3: SYS-314, SYS-318]
#[test]
fn it_counts_up_while_it_runs() {
    let mut run = Run::new();
    assert_eq!(run.pass(50), (0, false));
    run.timer.start_or_stop();
    assert_eq!(run.pass(58), (5, true));
    run.timer.start_or_stop();
    assert_eq!(run.pass(100), (5, false));
    // It goes on where it stood.
    run.timer.start_or_stop();
    assert_eq!(run.pass(12), (7, true));
}

/// [3: SYS-314, SYS-315]
#[test]
fn it_counts_down_to_zero_and_then_up() {
    let mut run = Run::new();
    run.timer.start_or_stop();
    run.pass(50);
    run.timer.count(Counts::Down);
    assert_eq!(run.pass(20), (3, true));
    assert_eq!(run.pass(30), (0, true));
    assert_eq!(run.pass(40), (4, true));
    assert_eq!(run.timer.face().counts, Counts::Down);
}

/// [3: SYS-316, SYS-322]
#[test]
fn reset_leads_to_the_given_time_or_to_zero() {
    let mut run = Run::new();
    run.timer.start_or_stop();
    run.pass(50);
    run.timer.count(Counts::Down);
    run.pass(20);
    run.timer.reset();
    assert_eq!(run.pass(20), (5, false));
    // It began to count up at five seconds, and still goes to zero.
    run.timer.count(Counts::Up);
    run.timer.start_or_stop();
    assert_eq!(run.pass(20), (7, true));
    run.timer.reset();
    assert_eq!(run.pass(20), (0, false));
}

/// [3: SYS-322]
#[test]
fn the_other_way_to_count_changes_neither_the_time_nor_the_run() {
    let mut run = Run::new();
    for runs in [true, false] {
        run.timer.start_or_stop();
        run.pass(30);
        for counts in [Counts::Down, Counts::Up, Counts::Up] {
            let before = run.timer.face();
            run.timer.count(counts);
            assert_eq!(run.timer.face(), TimerFace { counts, ..before });
            assert_eq!(before.runs, runs);
        }
    }
}

/// [3: SYS-314, SYS-316, SYS-334]
#[test]
fn it_counts_from_the_time_it_was_given() {
    for (counts, after, reset) in [(Counts::Down, 88, 90), (Counts::Up, 92, 0)] {
        let mut run = Run::new();
        run.timer.count(counts);
        run.timer.start_or_stop();
        run.timer.give(90);
        // The steps of the guide start it after that.
        assert_eq!(run.pass(20), (90, false));
        assert_eq!(run.timer.face().counts, counts);
        run.timer.start_or_stop();
        assert_eq!(run.pass(20), (after, true));
        run.timer.reset();
        assert_eq!(run.pass(20), (reset, false));
    }
}

#[test]
fn a_time_has_six_digits_or_none() {
    let digits = |seconds| {
        TimerFace {
            seconds,
            ..TimerFace::default()
        }
        .digits()
    };
    assert_eq!(digits(3_600 + 23 * 60 + 45), Some([0, 1, 2, 3, 4, 5]));
    assert_eq!(digits(359_999), Some([9, 9, 5, 9, 5, 9]));
    assert_eq!(digits(360_000), None);
}
