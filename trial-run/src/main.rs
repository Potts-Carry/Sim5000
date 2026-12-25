//! Pictures of the cockpit with the deck in it, or with `fly` the simulator itself.
use std::{error::Error, fs, path::Path, rc::Rc, time::Instant};

use sim_core::ControlInputs;
use sim5000_simulate::{Maker, Panel};
use simulate_app::{Equipment, ScreenPicture, bench::Bench};

fn equipment() -> Equipment {
    Equipment::default().with(Rc::new(Maker::default()), Box::new(Panel::new()))
}

fn shot(bench: &mut Bench, name: &str) -> Result<(), Box<dyn Error>> {
    let began = Instant::now();
    bench.draw_blocking(4)?;
    println!("{name}: four frames in {:?}", began.elapsed());
    bench.save_picture_blocking(Path::new(&format!("shots/{name}.png")))?;
    let panel = bench.panel().ok_or("the aircraft has no panel")?;
    let screens = panel.cockpit_screens();
    println!("{name}: {} screens lit", screens.len());
    for screen in screens {
        if let ScreenPicture::Srgb { size_px: [w, h], rgba, drawing } = screen.picture {
            println!("  {} {w}x{h} steps {} drawing {drawing} primary {}", screen.name, screen.steps, screen.primary);
            let rgb = rgba.chunks_exact(4).flat_map(|p| p.iter().take(3).copied());
            let mut out = format!("P6 {w} {h} 255\n").into_bytes();
            out.extend(rgb);
            fs::write(format!("shots/{name}-{}.ppm", screen.name), out)?;
        }
    }
    Ok(())
}

fn main() -> Result<std::process::ExitCode, Box<dyn Error>> {
    if std::env::args().any(|word| word == "fly") {
        return Ok(simulate_app::run(equipment().with_own_option("fly")));
    }
    fs::create_dir_all("shots")?;
    let size = [1920, 1080];
    let mut bench = Bench::with_screen(equipment(), size)?.ok_or("no graphics adapter")?;
    bench.take_aircraft("longitude")?;
    println!("aircraft {}, avionics {}", bench.aircraft(), bench.avionics().is_some());
    let hold = ControlInputs { throttle: 0.6, ..ControlInputs::default() };
    bench.fly(3.0, 0.02, hold)?;
    shot(&mut bench, "level")?;
    bench.fly(2.5, 0.02, ControlInputs { roll: 0.5, pitch: 0.1, ..hold })?;
    shot(&mut bench, "bank")?;
    let back = bench.rewind(2.0)?;
    println!("taken back by {back} s");
    shot(&mut bench, "back")?;
    bench.restart()?;
    bench.fly(1.0, 0.02, hold)?;
    shot(&mut bench, "again")?;
    bench.close();
    Ok(std::process::ExitCode::SUCCESS)
}
