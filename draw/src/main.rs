//! Scratch, in no repository: writes frames of the flight display for the core's `frame-picture`.
//! write-frames OUT-FOLDER
use std::error::Error;
use std::path::Path;

use sim5000::FlightDisplay;
use sim5000_avionics::flight::{AltitudeLook, Flight, SelectedAltitude, Setting};
use sim5000_avionics::reading::Reading;
use sim5000_avionics::unit::FlightUnit;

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
    for (name, flight) in [("left", &left), ("level", &level), ("climbing-turn", &climb), ("failed", &failed)] {
        let mut unit = FlightUnit::START;
        unit.step(flight);
        let picture = FlightDisplay::new()?.picture(&unit)?;
        println!("{name}: failed {:?}", picture.failed);
        let frame = picture.frame;
        let path = Path::new(&out).join(format!("{name}.frame"));
        std::fs::write(&path, postcard::to_stdvec(&frame)?)?;
        println!("{}", path.display());
    }
    Ok(())
}
