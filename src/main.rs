#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! Glade: a living pixel-art forest clearing behind your desktop icons.

mod animals;
mod art;
#[cfg(windows)]
mod autostart;
mod board;
mod bugs;
mod clock;
#[cfg(windows)]
mod desktop;
#[cfg(test)]
mod film;
mod garden;
mod grass;
mod light;
mod night;
#[cfg(windows)]
mod save;
mod settings;
#[cfg(windows)]
mod setup;
mod sound;
#[cfg(windows)]
mod speaker;
mod sprites;
#[cfg(windows)]
mod taskbar;
mod text;
mod trees;
mod weather;
mod wheel;
mod world;

use clock::Day;
#[cfg(windows)]
use settings::Settings;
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
        ["--autostart", choice @ ("on" | "off")] => i32::from(!autostart::set(*choice == "on")),
        #[cfg(windows)]
        [] => {
            if setup::greet() {
                run(false)
            } else {
                0
            }
        }
        #[cfg(windows)]
        ["--here"] => run(false),
        #[cfg(windows)]
        ["--install"] => i32::from(setup::install().is_err()),
        #[cfg(windows)]
        ["--uninstall", rest @ ..] => setup::uninstall(rest == ["--quiet"]),
        #[cfg(windows)]
        ["--always"] => run(true),
        _ => {
            eprintln!(
                "Use: glade [--here | --always | --quit | --install | --uninstall | --autostart on/off | --snapshot FILE.bmp [OPTION=VALUE]...]"
            );
            eprintln!("Options: date=2027-06-21 hour=22.5 seconds=5 mouse=160,150 seed=1 age=7");
            eprintln!("  weather=2 (1 clear, 2 rain, 3 storm, 4 fog, 5 windy) water=-1 rainbow=1");
            eprintln!("  wheel=100,80 use=TOOL,X,Y (0 rain, 1 seeds, 2 treats, 3 dig, 4 raise)");
            2
        }
    };
    std::process::exit(code);
}

/// Saves one picture of the world to a file, for checking and for the README.
fn snapshot(path: &str, options: &[&str]) -> i32 {
    let (mut seconds, mut hour, mut date, mut mouse) = (5.0, 12.5, (2027, 6, 21), None);
    let (mut seed, mut age, mut wheel) = (1, 0.0, None);
    let mut uses = Vec::new();
    let (mut board, mut hint) = (false, false);
    let (mut screen, mut click) = ((1920, 1080), None);
    let (mut weather, mut water, mut haze) = (1, 0.0, 0.0);
    for option in options {
        let (name, value) = option.split_once('=').unwrap_or((option, ""));
        let sign = if name == "date" { '-' } else { ',' };
        let numbers: Option<Vec<f32>> = value.split(sign).map(|v| v.parse().ok()).collect();
        match (name, numbers.as_deref()) {
            ("seconds", Some([v])) => seconds = *v,
            ("hour", Some([v])) => hour = v.rem_euclid(24.0),
            ("mouse", Some([x, y])) => mouse = Some((*x, *y)),
            ("seed", Some([v])) => seed = *v as i32,
            ("age", Some([v])) => age = *v as f64,
            ("weather", Some([v])) if (0.0..6.0).contains(v) => weather = *v as usize,
            ("water", Some([v])) => water = *v,
            ("rainbow", Some([v])) => haze = *v,
            ("board", Some([v])) => board = *v > 0.0,
            ("size", Some([w, h])) if *w >= 100.0 && *h >= 100.0 => {
                screen = (w.min(9999.0) as i32, h.min(9999.0) as i32);
            }
            ("hint", Some([v])) => hint = *v > 0.0,
            ("click", Some([x, y])) => click = Some((*x, *y)),
            ("wheel", Some([x, y])) => wheel = Some((*x, *y)),
            ("use", Some([t, x, y])) if (0.0..5.0).contains(t) => {
                uses.push((wheel::TOOLS[*t as usize], *x, *y));
            }
            ("date", Some([y, m, d])) if (1.0..=12.0).contains(m) => {
                date = (*y as i32, *m as i32, *d as i32);
            }
            _ => {
                eprintln!("Did not understand {option}");
                return 2;
            }
        }
    }
    let (scale, w, h) = fit(screen.0, screen.1);
    let day = Day::from_date(date.0, date.1, date.2);
    let mut world = World::new(w, h, 60 / scale, day);
    world.hour = hour;
    world.wake(seed);
    world.grow(1.0e6);
    // Rain and treats come last: they are about the moment.
    let (now, before): (Vec<_>, Vec<_>) = uses
        .into_iter()
        .partition(|u| matches!(u.0, wheel::Tool::Rain | wheel::Tool::Treats));
    for (tool, x, y) in before {
        world.use_tool(tool, x, y);
    }
    world.grow(1.0e6 + age * 86_400.0);
    for (tool, x, y) in now {
        world.use_tool(tool, x, y);
    }
    world.set_weather(weather::CHOICES[weather]);
    world.set_water(water, haze);
    if hint {
        world.hint = Some(board::Hint { age: 0.0 });
    }
    if board {
        world.open_board(true);
    }
    if let Some((x, y)) = wheel {
        world.hold(x, y);
    }
    if let Some((x, y)) = click {
        world.click(x, y);
    }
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

/// Seconds since 1970.
#[cfg(windows)]
fn unix_time() -> f64 {
    let since = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    since.map_or(0.0, |d| d.as_secs_f64())
}

#[cfg(windows)]
fn keep(world: &World) {
    // A full disk must not stop the forest. It tries again a minute later.
    let _ = save::write(&world.save());
}

/// Makes room on the desktop while the board is open.
#[cfg(windows)]
#[derive(Default)]
struct BoardGuest {
    here: bool,
    icons_gone: bool,
    windows_gone: bool,
}

#[cfg(windows)]
impl BoardGuest {
    fn arrive(&mut self, icons: &Icons, free: bool) {
        self.here = true;
        if !free {
            desktop::put_windows_away(true);
            self.windows_gone = true;
        }
        if desktop::icons_shown() == Some(true) {
            icons.switch();
            self.icons_gone = true;
        }
    }

    fn leave(&mut self, icons: &Icons) {
        if !std::mem::take(&mut self.here) {
            return;
        }
        if std::mem::take(&mut self.icons_gone) && desktop::icons_shown() == Some(false) {
            icons.switch();
        }
        if std::mem::take(&mut self.windows_gone) {
            desktop::put_windows_away(false);
        }
    }
}

/// Hides and shows the desktop icons, and brings them back at the end.
#[cfg(windows)]
struct Icons {
    started: bool,
}

#[cfg(windows)]
impl Icons {
    /// Hides them again if they were hidden last time.
    fn start(&mut self) {
        if !self.started && save::icons_hidden() {
            desktop::show_icons(false);
        }
        self.started = true;
    }

    fn switch(&self) {
        let Some(shown) = desktop::icons_shown() else {
            return;
        };
        save::note_icons_hidden(shown);
        desktop::show_icons(!shown);
    }
}

#[cfg(windows)]
impl Drop for Icons {
    fn drop(&mut self) {
        if !self.started || !save::icons_hidden() {
            return;
        }
        if desktop::icons_shown() == Some(true) {
            // The user brought them back with the desktop menu.
            save::note_icons_hidden(false);
        } else {
            desktop::show_icons(true);
        }
    }
}

/// Runs the wallpaper until the user closes it. `always` keeps drawing even
/// when the desktop is hidden, which is only useful for checking.
#[cfg(windows)]
fn run(always: bool) -> i32 {
    use std::time::{Duration, Instant};
    const MENU: [usize; 3] = [settings::TIME, settings::WEATHER, settings::SOUND];

    desktop::use_real_pixels();
    if !desktop::claim_single_instance() {
        return 0;
    }
    let Some(_control) = desktop::Control::new(tray_icon()) else {
        return 1;
    };
    let mut colours = Vec::new();
    let mut icons = Icons { started: false };
    let mut taskbar = taskbar::Taskbar::default();
    let mut settings = Settings::load(&save::read_settings());
    desktop::set_menu_choices(MENU.map(|item| settings.get(item)));

    // Whoever did not hear the forest yet learns about it once.
    let silent = settings.get(settings::SOUND) == 0;
    let mut hint = (silent && !save::has_note("sound-told")).then_some(board::Hint { age: 0.0 });
    let mut speaker = speaker::Speaker::new();
    // The outer loop starts again when the screen or the desktop changes.
    loop {
        let wallpaper = desktop::main_screen().and_then(|s| Some((s, desktop::Wallpaper::new(s)?)));
        let Some((screen, wallpaper)) = wallpaper else {
            if !desktop::wait(1000) {
                return 0;
            }
            continue;
        };
        icons.start();
        let (scale, w, h) = fit(screen.w, screen.h);
        let ((y, m, d), clock) = desktop::now();
        let day = settings.day((y, m, d));
        let mut world = World::new(w, h, (screen.covered + scale - 1) / scale, day);
        world.settings = settings;
        world.hint = hint;
        world.hour = wanted_hour(&day, clock);
        world.wake(d * 100_000 + (clock * 3600.0) as i32);
        match save::read() {
            Ok(text) if world.load(&text) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            _ => save::set_aside(),
        }
        let mut last_mouse = None;
        let mut button = desktop::Button::new(400);
        let mut double = desktop::DoubleClick::default();
        let mut saved = (world.changes, Instant::now());
        let mut shown_day = day;
        let mut battery = desktop::on_battery();
        let mut resting_mouse = None;
        let mut board = BoardGuest::default();
        let mut hidden = false;
        let mut alone = false;
        let mut first = true;
        let mut last_look = Instant::now();
        let mut last_frame = Instant::now();
        let mut lively_until = Instant::now();

        loop {
            let now = Instant::now();
            if first || now - last_look > Duration::from_millis(500) {
                last_look = now;
                if !wallpaper.still_fits() {
                    keep(&world);
                    board.leave(&icons);
                    break;
                }
                // Soon after every change, and once a minute for the rest.
                let wait = if world.changes == saved.0 { 60 } else { 3 };
                if now - saved.1 > Duration::from_secs(wait) {
                    keep(&world);
                    saved = (world.changes, now);
                }
                hidden = !always && wallpaper.is_hidden();
                battery = desktop::on_battery();
                alone = desktop::nobody_there();
            }
            if desktop::settings_asked() {
                world.open_board(save::read_before().is_some());
                let (x, y, bw, bh) =
                    board::Board::area(w, h - (screen.covered + scale - 1) / scale);
                let area = (x * scale, y * scale, bw * scale, bh * scale);
                board.arrive(&icons, wallpaper.is_free(area));
                // Windows need a moment to go away.
                hidden = false;
                last_look = now;
            }
            if !world.board.is_open() {
                board.leave(&icons);
            }
            for (item, choice) in MENU.into_iter().zip(desktop::menu_choices()) {
                world.settings.set(item, choice);
            }
            if world.settings != settings {
                settings = world.settings;
                save::write_settings(&settings.save());
            }
            taskbar.show(settings.get(settings::TASKBAR) == 1);
            button.hold = [280, 400, 800][settings.get(settings::HOLD)];
            let still = battery && settings.get(settings::BATTERY) == 2 && !always;
            if still {
                let mouse = wallpaper.mouse();
                if mouse.is_some() && mouse != resting_mouse {
                    lively_until = now + Duration::from_secs(4);
                }
                resting_mouse = mouse;
            }
            let paused =
                (desktop::paused() || still && now >= lively_until) && !world.board.is_open();
            let resting = hidden || paused;
            if resting {
                // Clicks on other windows are none of our business.
                button.look(None);
            }
            if first || !resting {
                let mouse = wallpaper.mouse();
                let small = |x: i32, y: i32| (x as f32 / scale as f32, y as f32 / scale as f32);
                match button.look(mouse) {
                    Some(desktop::Press::Click(x, y)) => {
                        if world.is_busy() {
                            double.forget();
                        }
                        let double_click = settings.get(settings::DOUBLE_CLICK) == 1;
                        if double_click && !world.is_busy() && double.is_second(x, y) {
                            icons.switch();
                        } else {
                            world.click(small(x, y).0, small(x, y).1);
                        }
                    }
                    Some(desktop::Press::Hold(x, y)) => world.hold(small(x, y).0, small(x, y).1),
                    Some(desktop::Press::LetGo(x, y)) => {
                        world.let_go(small(x, y).0, small(x, y).1);
                    }
                    None => {}
                }
                match world.action.take() {
                    // Without a copy of the old forest there is no new one.
                    Some(board::Action::NewForest) if save::write_before(&world.save()) => {
                        world.start_over(unix_time() as i32, None);
                    }
                    Some(board::Action::OldForest) => {
                        if let Some(old) = save::read_before()
                            && save::write_before(&world.save())
                        {
                            world.start_over(unix_time() as i32, Some(&old));
                        }
                    }
                    _ => {}
                }
                world.choice = weather::CHOICES[desktop::weather_choice()];
                world.grow(unix_time());
                if mouse.is_some() && !still {
                    lively_until = now + Duration::from_secs(2);
                }
                let mouse = mouse.map(|(x, y)| (x as f32 / scale as f32, y as f32 / scale as f32));
                // Two short steps keep the grass smooth at the slower pace.
                let passed = (now - last_frame).as_secs_f32().min(0.1);
                let ((y, m, d), clock) = desktop::now();
                let day = world.settings.day((y, m, d));
                if day != shown_day {
                    shown_day = day;
                    world.set_day(day);
                }
                // Choosing another time lets the sky roll there in a moment.
                world.hour = glide(
                    world.hour,
                    wanted_hour(&day, clock),
                    1.0 - (-1.5 * passed).exp(),
                );
                let dt = passed / 2.0;
                let middle = match (last_mouse, mouse) {
                    (Some((ax, ay)), Some((bx, by))) => Some(((ax + bx) / 2.0, (ay + by) / 2.0)),
                    _ => mouse,
                };
                last_mouse = mouse;
                world.update(dt, middle);
                world.update(dt, mouse);
                let palette = world.palette();
                let frame = world.draw();
                colours.clear();
                colours.extend(frame.px.iter().map(|&c| palette[c as usize]));
                wallpaper.show(&colours, w, h, scale);
                first = false;
            }
            last_frame = now;
            let cues = std::mem::take(&mut world.cues);
            let level = settings.get(settings::SOUND);
            if level > 0 {
                world.hint = None;
            }
            if hint.is_some() && world.hint.is_none_or(|h| h.age > 10.0) {
                save::set_note("sound-told", true);
            }
            hint = world.hint;
            speaker.tell(level, !resting && !alone, world.scene(), cues);

            let saving = battery && settings.get(settings::BATTERY) == 1;
            let drawing = if saving {
                0
            } else {
                settings.get(settings::DRAWING)
            };
            let (quick, calm) = [(66, 100), (22, 66), (16, 33)][drawing];
            let pace = match (resting, now < lively_until) {
                (true, _) => 250,
                (false, true) => quick,
                (false, false) => calm,
            };
            let spent = now.elapsed().as_millis() as u32;
            if !desktop::wait(pace - spent.min(pace - 1)) {
                keep(&world);
                board.leave(&icons);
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
