// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::*;

#[test]
fn the_picture_has_the_size_of_the_original_screen_and_covers_it() {
    let frame = FlightDisplay::new().unwrap().frame(&Flight::UNKNOWN);
    let frame = frame.unwrap();
    assert_eq!(frame.size, [1920, 1200]);
    let [instruments, over] = &frame.sheets;
    assert_eq!(over, &Sheet::default());
    let covers = |slot: &SceneSlot| slot.rect == Rect::new(0.0, 0.0, 1920.0, 1200.0);
    assert!(instruments.scenes.iter().any(covers));
}

#[test]
fn it_asks_for_no_map() {
    let frame = FlightDisplay::new().unwrap().frame(&Flight::UNKNOWN);
    assert_eq!(frame.unwrap().maps().count(), 0);
}
