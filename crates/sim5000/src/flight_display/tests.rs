// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use sim_glass::{FaceId, Text, pt};
use sim5000_avionics::flight::{AltitudeLook, Flight, SelectedAltitude};

use super::*;
use crate::colours::RED;
use crate::seen::{Shape, is, of};

#[test]
fn the_picture_has_the_size_of_the_original_screen_and_covers_it() {
    let picture = FlightDisplay::new().unwrap().picture(&FlightUnit::START);
    let frame = picture.unwrap().frame;
    assert_eq!(frame.size, [1920, 1200]);
    let [instruments, over] = &frame.sheets;
    assert_eq!(over, &Sheet::default());
    let covers = |slot: &SceneSlot| slot.rect == Rect::new(0.0, 0.0, 1920.0, 1200.0);
    assert!(instruments.scenes.iter().any(covers));
}

#[test]
fn it_asks_for_no_map() {
    let picture = FlightDisplay::new().unwrap().picture(&FlightUnit::START);
    assert_eq!(picture.unwrap().frame.maps().count(), 0);
}

#[test]
fn a_picture_with_everything_in_it_has_room_in_every_attitude() {
    let mut display = FlightDisplay::new().unwrap();
    let mut unit = FlightUnit::START;
    for step in 0..=36 {
        let part = f64::from(step);
        let flight = Flight {
            pitch_deg: is(part * 5.0 - 90.0),
            bank_deg: is(part * 10.0 - 180.0),
            side_force_g: is(part / 20.0 - 0.9),
            airspeed_kt: is(part * 12.3),
            mach: is(part / 36.0),
            altitude_ft: is(part * 1_517.0 - 1_990.0),
            vertical_speed_fpm: is(part * 500.0 - 9_000.0),
            heading_deg: is(part * 10.0),
            track_deg: is(360.0 - part * 10.0),
            selected_heading_deg: Some(360 - step as u16),
            selected_altitude: Some(SelectedAltitude {
                feet: 45_000 - step as i32 * 100,
                look: AltitudeLook::Approaching,
                figures: true,
            }),
            turn_rate_deg_s: is(part / 3.0 - 6.0),
            true_airspeed_kt: is(part * 15.0),
            ground_speed_kt: is(540.0 - part * 15.0),
            above_standard_c: is(part - 18.0),
            utc_s: is(part * 2_300.0),
            timer_s: step * 9_999,
            ..Flight::UNKNOWN
        };
        unit.step(&flight);
        assert_eq!(display.picture(&unit).unwrap().failed, [], "{step}");
    }
}

#[test]
fn an_instrument_that_cannot_be_drawn_is_crossed_out_and_takes_no_other_away() {
    let mut unit = FlightUnit::START;
    unit.step(&Flight {
        pitch_deg: is(0.0),
        bank_deg: is(0.0),
        airspeed_kt: is(250.0),
        altitude_ft: is(12_000.0),
        vertical_speed_fpm: is(500.0),
        heading_deg: is(90.0),
        ..Flight::UNKNOWN
    });
    let mut display = FlightDisplay::new().unwrap();
    let whole = display.picture(&unit).unwrap();
    assert_eq!(whole.failed, []);
    let scenes = |picture: &Picture| picture.frame.sheets[0].scenes.clone();
    for (index, broken) in Instrument::ALL.into_iter().enumerate() {
        let lost = display.picture_by(FULL, |instrument, canvas, scales| {
            instrument.draw(canvas, scales, &unit);
            if instrument == broken {
                // More letters than a scene can hold in one text.
                let style = Text::new(FaceId::Flight, 20.0, RED);
                canvas.text(pt(0.0, 0.0), style, &"0".repeat(100_000));
            }
        });
        let lost = lost.unwrap();
        let failed: Vec<_> = lost.failed.iter().map(|(which, _)| *which).collect();
        assert_eq!(failed, [broken]);
        // All the others are the same to the bit. The first scene is the ground under all of them.
        let (mut before, mut after) = (scenes(&whole), scenes(&lost));
        assert_ne!(before.remove(index + 1), after.remove(index + 1));
        assert_eq!(before, after);
        // Of the broken one only a field and its cross from corner to corner are left.
        let mut only = lost.frame.clone();
        only.sheets[0].scenes = vec![scenes(&lost).remove(index + 1)];
        let seen = of(&only);
        let shapes: Vec<_> = seen.iter().map(|one| &one.shape).collect();
        let [Shape::Area(field), Shape::Line(down, _), Shape::Line(up, _)] = shapes[..] else {
            panic!("{broken:?}: {shapes:?}")
        };
        assert_eq!([down, up], [&[field[0], field[2]], &[field[1], field[3]]]);
    }
}

#[test]
fn a_table_without_a_line_that_is_drawn_by_makes_no_display() {
    let all: Vec<_> = scales().unwrap().collect::<Result<_, _>>().unwrap();
    assert!(Scales::new(all.clone()).is_ok());
    // The map in the compass is not drawn yet.
    let drawn = |marks: &&Marks<'_>| marks.scale != Scale::MapCompassEdge;
    for gone in all.iter().filter(drawn) {
        let (scale, mark) = (gone.scale, gone.mark);
        let mut rest = all.clone();
        rest.retain(|marks| (marks.scale, marks.mark) != (scale, mark));
        let error = Scales::new(rest).map(drop);
        assert_eq!(error, Err(DisplayError::NoMarks { scale, mark }));
    }
}

mod reversion;
