#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! Glade: a living pixel-art forest clearing behind your desktop icons.

mod animals;
mod art;
mod bugs;
mod clock;
#[cfg(windows)]
mod desktop;
mod light;
mod night;
mod sprites;
mod trees;
mod world;

use clock::Day;
use world::World;

/// The world is about this many pixels tall on every screen.
const WORLD_HEIGHT: i32 = 180;

/// Picks how many screen pixels one world pixel takes, and the world size.
fn fit(screen_w: i32, screen_h: i32) -> (i32, i32, i32) {
    let scale = ((screen_h + WORLD_HEIGHT / 2) / WORLD_HEIGHT).max(1);
    let round_up = |size: i32| (size + scale - 1) / scale;
    (scale, round_up(screen_w), round_up(screen_h))
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let code = match args.as_slice() {
        ["--snapshot", path, rest @ ..] => snapshot(path, rest),
        #[cfg(windows)]
        ["--quit"] => i32::from(!desktop::ask_running_to_quit()),
        #[cfg(windows)]
        [] => run(false),
        #[cfg(windows)]
        ["--always"] => run(true),
        _ => {
            eprintln!("Use: glade [--always | --quit | --snapshot FILE.bmp [OPTION=VALUE]...]");
            eprintln!("Options: date=2027-06-21 hour=22.5 seconds=5 mouse=160,150 seed=1");
            2
        }
    };
    std::process::exit(code);
}

/// Saves one picture of the world to a file, for checking and for the README.
fn snapshot(path: &str, options: &[&str]) -> i32 {
    let (mut seconds, mut hour, mut date, mut mouse) = (5.0, 12.5, (2027, 6, 21), None);
    let mut seed = 1;
    for option in options {
        let (name, value) = option.split_once('=').unwrap_or((option, ""));
        let sign = if name == "date" { '-' } else { ',' };
        let numbers: Option<Vec<f32>> = value.split(sign).map(|v| v.parse().ok()).collect();
        match (name, numbers.as_deref()) {
            ("seconds", Some([v])) => seconds = *v,
            ("hour", Some([v])) => hour = v.rem_euclid(24.0),
            ("mouse", Some([x, y])) => mouse = Some((*x, *y)),
            ("seed", Some([v])) => seed = *v as i32,
            ("date", Some([y, m, d])) if (1.0..=12.0).contains(m) => {
                date = (*y as i32, *m as i32, *d as i32);
            }
            _ => {
                eprintln!("Did not understand {option}");
                return 2;
            }
        }
    }
    let (scale, w, h) = fit(1920, 1080);
    let day = Day::from_date(date.0, date.1, date.2);
    let mut world = World::new(w, h, 60 / scale, day);
    world.hour = hour;
    world.wake(seed);
    for _ in 0..(seconds * 30.0) as i32 {
        world.update(1.0 / 30.0, mouse);
    }
    let palette = world.palette();
    let pixels = &world.draw().px;

    let (out_w, out_h) = (w * scale, h * scale);
    let size = (out_w * out_h * 4) as u32;
    let mut file = Vec::with_capacity(54 + size as usize);
    file.extend(b"BM");
    for v in [54 + size, 0, 54, 40, out_w as u32, (-out_h) as u32] {
        file.extend(v.to_le_bytes());
    }
    for v in [1 | 32 << 16, 0u32, size, 0, 0, 0, 0] {
        file.extend(v.to_le_bytes());
    }
    for y in 0..out_h {
        for x in 0..out_w {
            let c = pixels[(y / scale * w + x / scale) as usize];
            file.extend(palette[c as usize].to_le_bytes());
        }
    }
    match std::fs::write(path, file) {
        Ok(()) => 0,
        Err(error) => {
            eprintln!("Could not save {path}: {error}");
            1
        }
    }
}

/// A small pine tree for the tray.
#[cfg(windows)]
fn tray_icon() -> desktop::Icon {
    let palette = art::palette();
    let mut icon = [0u32; 32 * 32];
    for (i, pixel) in icon.iter_mut().enumerate() {
        let (x, y) = ((i % 32) as i32 / 2, (i / 32) as i32 / 2);
        let side = x * 2 - 15;
        let half = match y {
            1..=4 => y,
            5..=8 => y - 1,
            9..=12 => y - 2,
            _ => 0,
        };
        let colour = if half > 0 && side.abs() <= half + 1 {
            art::Ramp::BigLeaf.at(0.55 + side as f32 * 0.05)
        } else if (13..15).contains(&y) && side.abs() <= 1 {
            art::Ramp::BigTrunk.at(0.6)
        } else {
            continue;
        };
        *pixel = 0xFF00_0000 | palette[colour as usize];
    }
    icon
}

/// The hour to show for the choice in the menu.
#[cfg(windows)]
fn wanted_hour(day: &Day, clock: f32) -> f32 {
    use desktop::TimeChoice::*;
    match desktop::time_choice() {
        Clock => clock,
        Morning => day.sunrise() + 0.5,
        Day => day.noon(),
        Evening => day.sunset() - 0.3,
        Night => day.noon() + 11.0,
    }
}

/// Moves `from` towards `to` along the shorter way around the clock.
fn glide(from: f32, to: f32, part: f32) -> f32 {
    let way = (to - from + 12.0).rem_euclid(24.0) - 12.0;
    (from + way * part).rem_euclid(24.0)
}

/// Runs the wallpaper until the user closes it. `always` keeps drawing even
/// when the desktop is hidden, which is only useful for checking.
#[cfg(windows)]
fn run(always: bool) -> i32 {
    use std::time::{Duration, Instant};

    desktop::use_real_pixels();
    if !desktop::claim_single_instance() {
        return 0;
    }
    let Some(_control) = desktop::Control::new(tray_icon()) else {
        return 1;
    };
    let mut colours = Vec::new();

    // The outer loop starts again when the screen or the desktop changes.
    loop {
        let wallpaper = desktop::main_screen().and_then(|s| Some((s, desktop::Wallpaper::new(s)?)));
        let Some((screen, wallpaper)) = wallpaper else {
            if !desktop::wait(1000) {
                return 0;
            }
            continue;
        };
        let (scale, w, h) = fit(screen.w, screen.h);
        let ((y, m, d), clock) = desktop::now();
        let day = Day::from_date(y, m, d);
        let mut world = World::new(w, h, (screen.covered + scale - 1) / scale, day);
        world.hour = wanted_hour(&day, clock);
        world.wake(d * 100_000 + (clock * 3600.0) as i32);
        let mut last_mouse = None;
        let mut clicks = desktop::Clicks::default();
        let mut palette = world.palette();
        let mut palette_hour = world.hour;
        let mut shown_day = day.of_year;
        let mut hidden = false;
        let mut first = true;
        let mut last_look = Instant::now();
        let mut last_frame = Instant::now();
        let mut lively_until = Instant::now();

        loop {
            let now = Instant::now();
            if first || now - last_look > Duration::from_millis(500) {
                last_look = now;
                if !wallpaper.still_fits() {
                    break;
                }
                hidden = !always && wallpaper.is_hidden();
            }
            let resting = hidden || desktop::paused();
            if first || !resting {
                let mouse = wallpaper.mouse();
                if let Some((x, y)) = clicks.look(mouse) {
                    world.click(x as f32 / scale as f32, y as f32 / scale as f32);
                }
                if mouse.is_some() {
                    lively_until = now + Duration::from_secs(2);
                }
                let mouse = mouse.map(|(x, y)| (x as f32 / scale as f32, y as f32 / scale as f32));
                // Two short steps keep the grass smooth at the slower pace.
                let passed = (now - last_frame).as_secs_f32().min(0.1);
                let ((y, m, d), clock) = desktop::now();
                let day = Day::from_date(y, m, d);
                let new_day = day.of_year != shown_day;
                if new_day {
                    shown_day = day.of_year;
                    world.set_day(day);
                }
                // Choosing another time lets the sky roll there in a moment.
                world.hour = glide(
                    world.hour,
                    wanted_hour(&day, clock),
                    1.0 - (-1.5 * passed).exp(),
                );
                if new_day || (world.hour - palette_hour).abs() > 0.005 {
                    palette = world.palette();
                    palette_hour = world.hour;
                }
                let dt = passed / 2.0;
                let middle = match (last_mouse, mouse) {
                    (Some((ax, ay)), Some((bx, by))) => Some(((ax + bx) / 2.0, (ay + by) / 2.0)),
                    _ => mouse,
                };
                last_mouse = mouse;
                world.update(dt, middle);
                world.update(dt, mouse);
                let frame = world.draw();
                colours.clear();
                colours.extend(frame.px.iter().map(|&c| palette[c as usize]));
                wallpaper.show(&colours, w, h, scale);
                first = false;
            }
            last_frame = now;

            let pace = match (resting, now < lively_until) {
                (true, _) => 250,
                (false, true) => 33,
                (false, false) => 66,
            };
            let spent = now.elapsed().as_millis() as u32;
            if !desktop::wait(pace - spent.min(pace - 1)) {
                return 0;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{fit, glide};

    #[test]
    fn the_sky_takes_the_short_way_over_midnight() {
        assert!((glide(23.0, 1.0, 0.5) - 0.0).abs() < 0.001);
        assert!((glide(1.0, 23.0, 0.25) - 0.5).abs() < 0.001);
        assert!((glide(9.0, 12.0, 1.0) - 12.0).abs() < 0.001);
    }

    #[test]
    fn the_world_always_covers_the_screen() {
        for (w, h) in [
            (1920, 1080),
            (1366, 768),
            (2560, 1440),
            (3440, 1440),
            (1080, 1920),
            (100, 50),
        ] {
            let (scale, ww, wh) = fit(w, h);
            assert!(ww * scale >= w && wh * scale >= h);
            assert!(ww * scale < w + scale && wh * scale < h + scale);
        }
    }
}
