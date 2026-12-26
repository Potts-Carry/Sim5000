//! Scratch, in no repository: writes frames of the flight display for the core's `frame-picture`.
//! write-frames OUT-FOLDER
use std::error::Error;
use std::path::Path;

use avionics_base::readings::{AirData, Message, Range, Reading as Told, UnitKind};
use avionics_base::step::Clock;
use avionics_base::time::Time;
use sim5000::{FlightDisplay, MultiFunctionDisplay};
use sim5000_avionics::dial::{Dial, Limits};
use sim5000_avionics::strip::{EngineStrip, EngineValues};
use sim5000_avionics::minimums::{Minimums, Source};
use sim5000_avionics::speed_bugs::{Speed, SpeedBugs};
use sim5000_avionics::flight::{AltitudeLook, Flight, SelectedAltitude, Setting};
use sim5000_avionics::reading::Reading;
use sim5000_avionics::unit::FlightUnit;
use sim5000_avionics::crew::Side;
use sim5000_avionics::units::{Kind, Notice};

fn main() -> Result<(), Box<dyn Error>> {
    let out = std::env::args().nth(1).ok_or("the folder for the frames is missing")?;
    std::fs::create_dir_all(&out)?;
    let is = |value: f64| Reading::measured(value, -1.0e6..=1.0e6);
    let level = Flight {
        pitch_deg: is(2.0),
        bank_deg: is(0.0),
        side_force_g: is(0.0),
        airspeed_kt: is(236.0),
        mach: is(0.80),
        altitude_ft: is(41_000.0),
        vertical_speed_fpm: is(0.0),
        heading_deg: is(275.0),
        track_deg: is(279.0),
        turn_rate_deg_s: is(0.0),
        setting: Some(Setting::Standard),
        true_airspeed_kt: is(459.0),
        ground_speed_kt: is(482.0),
        above_standard_c: is(-3.0),
        utc_s: is(51_711.0),
        timer_s: 4_207,
        selected_heading_deg: Some(290),
        selected_altitude: Some(SelectedAltitude { feet: 41_000, look: AltitudeLook::Plain, figures: true }),
        prepared_setting: Some(Setting::Inches(2991)),
        ..Flight::UNKNOWN
    };
    // 25 degrees of bank at 230 knots of true airspeed turn by about 2.2 degrees a second.
    let climb = Flight {
        pitch_deg: is(8.0),
        bank_deg: is(25.0),
        side_force_g: is(0.06),
        airspeed_kt: is(210.0),
        mach: is(0.36),
        altitude_ft: is(6_340.0),
        vertical_speed_fpm: is(2_350.0),
        heading_deg: is(78.0),
        track_deg: is(82.0),
        turn_rate_deg_s: is(2.2),
        setting: Some(Setting::Inches(2992)),
        true_airspeed_kt: is(230.0),
        ground_speed_kt: is(225.0),
        above_standard_c: is(12.0),
        utc_s: is(80_888.0),
        timer_s: 0,
        selected_heading_deg: Some(82),
        selected_altitude: Some(SelectedAltitude { feet: 7_200, look: AltitudeLook::Approaching, figures: true }),
        ..Flight::UNKNOWN
    };
    let failed = Flight {
        pitch_deg: Reading::FAILED,
        bank_deg: Reading::FAILED,
        side_force_g: Reading::FAILED,
        airspeed_kt: Reading::FAILED,
        mach: Reading::FAILED,
        altitude_ft: Reading::FAILED,
        vertical_speed_fpm: Reading::FAILED,
        heading_deg: Reading::FAILED,
        track_deg: Reading::FAILED,
        turn_rate_deg_s: Reading::FAILED,
        setting: Some(Setting::Inches(2992)),
        ..Flight::UNKNOWN
    };
    let left = Flight {
        heading_deg: is(290.0),
        selected_heading_deg: Some(290),
        altitude_ft: is(1_560.0),
        selected_altitude: Some(SelectedAltitude { feet: 1_280, look: AltitudeLook::Left, figures: true }),
        setting: Some(Setting::Inches(3003)),
        prepared_setting: None,
        settings_differ: true,
        ..level
    };
    let second = [Some(Notice::Both(Kind::Attitude, Side::Right)), Some(Notice::Both(Kind::Air, Side::Right)), None];
    let notices = Flight { notices: second, ..level };
    let banked = Flight { notices: [second[0], second[1], Some(Notice::Both(Kind::Receiver, Side::Right))], ..climb };
    let message = Flight { message_sign: true, ..level };
    // Figures 2-2 and 2-55: the display comes down to each of these altitudes in turn.
    for (name, feet, down) in [("minimum-plain", 257_u16, [1_270.0, 460.0]), ("minimum-near", 900, [1_270.0, 950.0]), ("minimum-reached", 900, [1_270.0, 880.0]), ("minimum-highest", 16_000, [16_400.0, 16_200.0])] {
        let mut minimums = Minimums::default();
        minimums.choose(Source::Baro);
        minimums.set(feet);
        let mut unit = FlightUnit::START;
        unit.hear_position(Time::from_micros(0), true);
        for altitude in down {
            unit.step(&Flight { altitude_ft: is(altitude), minimum: minimums.in_use(), ..level });
        }
        let frame = FlightDisplay::new()?.picture(&unit)?.frame;
        std::fs::write(Path::new(&out).join(format!("{name}.frame")), postcard::to_stdvec(&frame)?)?;
        println!("{name}");
    }
    // Figure 2-3 (172 kt, slower by 26 kt in six seconds) and figure 2-14 (1550 ft, -800 fpm); a climb; the ends.
    for (name, knots, faster, feet, fpm) in [("trends-figure", 172.0, -26.3 / 6.0, 1_550.0, -800.0), ("trends-climb", 140.0, 1.5, 3_120.0, 2_400.0), ("trends-ends", 60.0, -8.0, 5_000.0, 9_000.0), ("trends-least", 172.0, 0.17, 1_550.0, 50.0)] {
        let mut unit = FlightUnit::START;
        unit.hear_position(Time::from_micros(0), true);
        let mut clock = Clock::new();
        let mut speed_bugs = SpeedBugs::NONE;
        speed_bugs.set(Speed::Reference, 180);
        speed_bugs.switch(Speed::Reference, true);
        for step in 0..=100_u32 {
            let now = Time::from_micros(u64::from(step) * 20_000 + 20_000);
            let tick = clock.tick(now)?;
            let airspeed = knots - faster * f64::from(100 - step) * 0.02;
            let range = Range::new(0.0, 600.0).ok_or("no range")?;
            let air = AirData { airspeed: Told::measured(airspeed, range), ..AirData::default() };
            unit.step(&Flight { airspeed_kt: is(airspeed), mach: is(0.25), altitude_ft: is(feet), vertical_speed_fpm: is(fpm), speed_bugs, ..level });
            unit.hear_air(&tick, Some(&Message::measured(now, UnitKind::AirData, 1, air)));
        }
        let frame = FlightDisplay::new()?.picture(&unit)?.frame;
        std::fs::write(Path::new(&out).join(format!("{name}.frame")), postcard::to_stdvec(&frame)?)?;
        println!("{name}");
    }
    // The position by satellite: missing, and good again.
    for (name, seconds) in [("gps-loi", &[false][..]), ("gps-integ-ok", &[true, false, true])] {
        let mut unit = FlightUnit::START;
        unit.step(&level);
        for (second, is_good) in (0..).zip(seconds) {
            unit.hear_position(Time::from_micros(second * 1_000_000), *is_good);
        }
        let frame = FlightDisplay::new()?.picture(&unit)?.frame;
        std::fs::write(Path::new(&out).join(format!("{name}.frame")), postcard::to_stdvec(&frame)?)?;
        println!("{name}");
    }
    // Figures 2-2 and 2-3, and all six at once.
    let speeds = [(Speed::Decision, 102_u16), (Speed::Rotation, 107), (Speed::Safety, 117), (Speed::EnRoute, 140), (Speed::Reference, 108), (Speed::Approach, 113)];
    for (name, airspeed, count) in [("bugs-takeoff", 110.0, 4), ("bugs-all", 112.0, 6), ("bugs-en-route", 140.0, 4)] {
        let mut speed_bugs = SpeedBugs::NONE;
        for (speed, knots) in speeds.into_iter().take(count) {
            speed_bugs.set(speed, knots);
            speed_bugs.switch(speed, true);
        }
        let mut unit = FlightUnit::START;
        unit.hear_position(Time::from_micros(0), true);
        unit.step(&Flight { airspeed_kt: is(airspeed), mach: is(0.17), altitude_ft: is(1_270.0), speed_bugs, ..level });
        let frame = FlightDisplay::new()?.picture(&unit)?.frame;
        std::fs::write(Path::new(&out).join(format!("{name}.frame")), postcard::to_stdvec(&frame)?)?;
        println!("{name}");
    }
    for (name, flight) in [("message", &message), ("notices", &notices), ("notices-banked", &banked), ("left", &left), ("level", &level), ("climbing-turn", &climb), ("failed", &failed)] {
        let mut unit = FlightUnit::START;
        unit.hear_position(Time::from_micros(0), true);
        unit.step(flight);
        let picture = FlightDisplay::new()?.picture(&unit)?;
        println!("{name}: failed {:?}", picture.failed);
        let frame = picture.frame;
        let path = Path::new(&out).join(format!("{name}.frame"));
        std::fs::write(&path, postcard::to_stdvec(&frame)?)?;
        println!("{}", path.display());
    }
    // The figure of the guide, with scales like its own, and the simulator's aircraft.
    let limits = Limits { normal_from: 100.0, caution_from: 850.0, warning_from: 950.0 };
    let like_the_figure = Dial { scale: &[[0.0, -120.0], [1_000.0, 120.0]], limits: Some(limits) };
    let plain = Dial { limits: None, ..like_the_figure };
    let engine = |fan, itt, core, psi, oil, flow| EngineValues { fan, turbine_c: itt, core, oil_psi: psi, oil_c: oil, fuel_pph: flow };
    let no = Reading::NO_DATA;
    let figure = EngineStrip {
        engines: [engine(is(90.0), is(600.0), is(85.0), is(90.0), is(91.0), is(500.0)); 2],
        ram_air_c: is(22.0), still_air_c: is(-1.0), above_standard_c: is(0.0),
        tanks_lb: [is(1360.0), is(1340.0), no, no, no], fuel_c: [is(45.0), is(44.0)],
        ..EngineStrip::unknown(like_the_figure)
    };
    let cruise = EngineStrip {
        engines: [engine(is(88.4), is(812.0), is(91.6), no, no, is(1410.0)), engine(is(88.1), is(806.0), is(91.4), no, no, is(1396.0))],
        fuel_c: [no; 2], turbine: plain, ..figure
    };
    for (name, strip) in [("strip-figure", figure), ("strip-cruise", cruise), ("strip-unknown", EngineStrip::unknown(plain))] {
        let frame = MultiFunctionDisplay::new()?.frame(&strip)?;
        std::fs::write(Path::new(&out).join(format!("{name}.frame")), postcard::to_stdvec(&frame)?)?;
        println!("{name}");
    }
    // As in the figure of the guide, and with nothing known.
    let shown = Flight { pitch_deg: is(0.0), airspeed_kt: is(150.0), mach: is(0.27), altitude_ft: is(10_000.0), heading_deg: is(360.0), track_deg: is(360.0),
        selected_heading_deg: Some(360), selected_altitude: None, setting: Some(Setting::Inches(2992)), prepared_setting: None,
        true_airspeed_kt: is(174.0), ground_speed_kt: is(174.0), above_standard_c: is(0.0), utc_s: is(73_761.0), timer_s: 0, ..level };
    for (name, flight, strip) in [("reversion-message", &Flight { message_sign: true, ..shown }, figure), ("reversion-figure", &shown, figure), ("reversion-cruise", &climb, cruise), ("reversion-unknown", &Flight::UNKNOWN, EngineStrip::unknown(plain))] {
        let mut unit = FlightUnit::START;
        unit.hear_position(Time::from_micros(0), true);
        unit.step(flight);
        let picture = FlightDisplay::new()?.in_reversion(&unit, &strip)?;
        println!("{name}: failed {:?} {:?}", picture.failed, picture.failed_engines);
        std::fs::write(Path::new(&out).join(format!("{name}.frame")), postcard::to_stdvec(&picture.frame)?)?;
    }
    Ok(())
}
