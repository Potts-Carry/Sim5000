// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use sim5000_avionics::dial::FAN;

use super::*;
use crate::seen::of;

fn frame() -> UnitFrame {
    let strip = EngineStrip::unknown(FAN);
    MultiFunctionDisplay::new().unwrap().frame(&strip).unwrap()
}

#[test]
fn the_frame_has_the_size_of_the_original_screen_and_covers_it() {
    let frame = frame();
    assert_eq!(frame.size, [1920, 1200]);
    let [strip, over] = &frame.sheets;
    assert_eq!(over, &Sheet::default());
    let rects: Vec<_> = strip.scenes.iter().map(|slot| slot.rect).collect();
    assert_eq!(rects, [Rect::new(0.0, 0.0, 1920.0, 1200.0)]);
    assert_eq!(frame.maps().count(), 0);
}

/// [3: EIS-001]
#[test]
fn the_strip_is_at_the_left_and_the_rest_is_black() {
    let mut farthest = 0.0_f32;
    for one in of(&frame()).iter().filter(|one| one.colour != Theme::BLACK) {
        use crate::seen::Shape;
        let right = match &one.shape {
            Shape::Line(points, _) | Shape::Area(points) => {
                points.iter().map(|at| at[0]).fold(0.0, f32::max)
            }
            Shape::Arc(at, radius, _) => at[0] + radius,
            Shape::Text(_, at, ..) => at[0],
        };
        farthest = farthest.max(right);
    }
    // 22 per cent of the screen.
    assert!((farthest / 1920.0 - 0.22).abs() < 0.005, "{farthest}");
}
