// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use sim5000_avionics::dial::FAN;
use sim5000_avionics::panes::Panes;
use sim5000_avionics::strip::EngineStrip;

use super::*;
use crate::seen::of;

fn frame() -> UnitFrame {
    let unit = MultiFunction {
        strip: EngineStrip::unknown(FAN),
        panes: Panes::START,
    };
    MultiFunctionDisplay::new().unwrap().frame(&unit).unwrap()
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

/// [3: EIS-001] [3: SYS-183]
#[test]
fn the_strip_is_at_the_left_and_the_map_at_its_right() {
    use crate::seen::Shape;
    let (mut farthest, mut nearest) = (0.0_f32, f32::MAX);
    for one in of(&frame()).iter().filter(|one| one.colour != Theme::BLACK) {
        let [left, right] = match &one.shape {
            Shape::Line(points, _) | Shape::Area(points) => {
                let across = || points.iter().map(|at| at[0]);
                [
                    across().fold(f32::MAX, f32::min),
                    across().fold(0.0, f32::max),
                ]
            }
            Shape::Arc(at, radius, _) | Shape::Disc(at, radius) => [at[0] - radius, at[0] + radius],
            Shape::Text(_, at, ..) => [at[0]; 2],
        };
        // Whatever begins in the strip ends in it.
        if left < 422.4 {
            farthest = farthest.max(right);
        } else {
            nearest = nearest.min(left);
        }
    }
    // 22 per cent of the screen.
    for edge in [farthest, nearest] {
        assert!((edge / 1920.0 - 0.22).abs() < 0.005, "{edge}");
    }
}
