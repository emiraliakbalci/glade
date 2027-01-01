//! The forest's own weather. It follows from the time alone, so it also goes
//! on while Glade is closed, and nothing about it has to be saved.

use crate::art::{Canvas, NoiseRow, Ramp, dither, hash, noise};
use crate::clock::{Day, Season};
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Choice {
    Own,
    Clear,
    Rain,
    Storm,
    Fog,
    Windy,
}

pub const CHOICES: [Choice; 6] = [
    Choice::Own,
    Choice::Clear,
    Choice::Rain,
    Choice::Storm,
    Choice::Fog,
    Choice::Windy,
];

/// How much there is of everything, from 0.0 to 1.0.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Weather {
    pub rain: f32,
    pub clouds: f32,
    pub thunder: f32,
    pub fog: f32,
    pub wind: f32,
}

/// How often the weather changes: minutes in one part of the day, with one
/// shower at most, and the chance for showers and wind.
const PACES: [(f64, f32, f32); 3] = [(240.0, 0.4, 0.12), (240.0, 1.0, 0.3), (96.0, 1.0, 0.5)];

/// How much a shower waters the ground, so that the forest stays as well with
/// many showers as with a few.
pub fn gain(pace: usize) -> f32 {
    [2.0, 1.0, 0.4][pace]
}

/// Rises from `from`, falls until `to`, and takes `edge` for both.
fn hump(t: f32, from: f32, to: f32, edge: f32) -> f32 {
    ((t - from) / edge).min((to - t) / edge).clamp(0.0, 1.0)
}

/// One shower. Times are in minutes since the start of its part.
struct Shower {
    start: f32,
    length: f32,
    strength: f32,
    storm: bool,
}

fn shower(part: i32, season: &Season, pace: usize) -> Option<Shower> {
    let (minutes, often, _) = PACES[pace];
    // Some weeks are wetter than others.
    let week = noise((part as f64 * minutes / 6240.0) as f32, 7.5);
    let chance = ((week - 0.5) * 2.4 + 0.5).clamp(0.06, 0.95) * 0.6 * often;
    if hash(part, 430) >= chance {
        return None;
    }
    let storm = season.warm > 0.3 && hash(part, 431) < 0.3;
    Some(Shower {
        start: 18.0 + hash(part, 432) * (minutes as f32 - 82.0).min(150.0),
        length: if storm { 15.0 } else { 10.0 } + hash(part, 433) * if storm { 15.0 } else { 20.0 },
        strength: if storm {
            1.0
        } else {
            0.4 + hash(part, 434) * 0.4
        },
        storm,
    })
}

/// Hours of full rain between two moments, in seconds since 1970.
pub fn rain_between(from: f64, to: f64, season: &Season, pace: usize) -> f32 {
    let length = PACES[pace].0;
    // Older rain has dried long ago.
    let from = from.max(to - 20.0 * 86_400.0) / 60.0;
    let to = to / 60.0;
    let mut hours = 0.0;
    for part in (from / length).floor() as i32..=(to / length).floor() as i32 {
        if let Some(s) = shower(part, season, pace) {
            let start = part as f64 * length + s.start as f64;
            let wet = (start + s.length as f64).min(to) - start.max(from);
            hours += wet.max(0.0) as f32 / 60.0 * s.strength;
        }
    }
    hours
}

impl Weather {
    /// The weather the forest has by itself. `now` is in seconds since 1970,
    /// `hour` is the hour shown in the sky.
    pub fn own(now: f64, hour: f32, day: &Day, season: &Season, pace: usize) -> Self {
        let (length, _, windy) = PACES[pace];
        let minutes = now / 60.0;
        let mut w = Self::default();
        let t = minutes.rem_euclid(length) as f32;
        if let Some(s) = shower((minutes / length).floor() as i32, season, pace) {
            let end = s.start + s.length;
            w.rain = hump(t, s.start, end, 3.0) * s.strength;
            w.clouds = hump(t, s.start - 14.0, end + 10.0, 10.0) * (0.55 + s.strength * 0.45);
            if s.storm {
                w.thunder = hump(t, s.start, end, 4.0);
                w.wind = hump(t, s.start - 8.0, end + 5.0, 8.0) * 0.7;
            }
        }
        let part = (minutes / 360.0).floor() as i32;
        if hash(part, 435) < windy {
            let start = 20.0 + hash(part, 436) * 180.0;
            let end = start + 40.0 + hash(part, 437) * 50.0;
            let t = minutes.rem_euclid(360.0) as f32;
            let strength = 0.6 + hash(part, 438) * 0.4;
            w.wind = w.wind.max(hump(t, start, end, 10.0) * strength);
        }
        // Mist belongs to the morning, mostly in spring and autumn.
        let mild = (1.0 - season.warm) * (1.0 - season.snow);
        let today = hash(day.of_year, 440 + (day.moon * 1000.0) as i32);
        if today < 0.14 + 0.22 * mild {
            let since = hour - day.sunrise();
            w.fog = hump(since, -1.5, 3.2, 1.2) * (1.0 - w.wind) * (1.0 - w.rain);
        }
        w
    }

    pub fn of(
        (choice, pace): (Choice, usize),
        now: f64,
        hour: f32,
        day: &Day,
        season: &Season,
    ) -> Self {
        let none = Self::default();
        match choice {
            Choice::Own => Self::own(now, hour, day, season, pace),
            Choice::Clear => none,
            Choice::Rain => Self {
                rain: 0.7,
                clouds: 0.85,
                ..none
            },
            Choice::Storm => Self {
                rain: 1.0,
                clouds: 1.0,
                thunder: 1.0,
                wind: 0.7,
                ..none
            },
            Choice::Fog => Self { fog: 1.0, ..none },
            Choice::Windy => Self { wind: 1.0, ..none },
        }
    }

    pub fn glide(&mut self, to: &Self, part: f32) {
        for (a, b) in [
            (&mut self.rain, to.rain),
            (&mut self.clouds, to.clouds),
            (&mut self.thunder, to.thunder),
            (&mut self.fog, to.fog),
            (&mut self.wind, to.wind),
        ] {
            *a += (b - *a) * part;
            if (b - *a).abs() < 0.002 {
                *a = b;
            }
        }
    }
}

/// Lightning, the rainbow and things that fly in the wind.
pub struct Show {
    /// Seconds since the last lightning.
    strike: f32,
    until_strike: f32,
    count: i32,
    /// Water left in the air, for the rainbow.
    pub haze: f32,
    /// How far the wind has carried things.
    gone: f32,
}

impl Show {
    pub fn new() -> Self {
        Self {
            strike: 100.0,
            until_strike: 4.0,
            count: 0,
            haze: 0.0,
            gone: 0.0,
        }
    }

    /// `thunder` is zero when it snows. `wet` is rain from any cloud.
    pub fn update(&mut self, dt: f32, w: &Weather, thunder: f32, wet: f32) {
        self.strike += dt;
        self.gone += w.wind * dt;
        if thunder > 0.5 {
            self.until_strike -= dt;
            if self.until_strike <= 0.0 {
                self.count += 1;
                self.strike = 0.0;
                self.until_strike = 9.0 + hash(self.count, 450) * 26.0;
            }
        }
        if wet > 0.3 {
            self.haze = (self.haze + dt / 8.0).min(1.0);
        } else {
            self.haze = (self.haze - dt / 420.0).max(0.0);
        }
    }

    /// How many times there was lightning, and where the last one is, from
    /// 0.0 to 1.0.
    pub fn strikes(&self) -> (i32, f32) {
        (self.count, 0.3 + hash(self.count, 451) * 0.4)
    }

    /// A soft glow in the sky, from 0.0 to 1.0.
    pub fn flash(&self) -> f32 {
        (1.0 - self.strike / 0.6).max(0.0)
    }

    /// A thin bolt that ends behind the far hills.
    pub fn draw_bolt(&self, f: &mut Canvas, horizon: f32) {
        if self.strike > 0.35 {
            return;
        }
        let n = self.count;
        let mut x = f.w as f32 * (0.3 + hash(n, 451) * 0.4);
        let top = (horizon * 0.25) as i32;
        let mut fork: Option<f32> = None;
        for y in top..horizon as i32 + 12 {
            let bend = hash(n * 31 + y / 4, 452) - 0.5;
            x += bend * 2.6;
            f.set(x as i32, y, Ramp::Star.at(1.0));
            if y % 3 != 0 {
                f.set(x as i32 + 1, y, Ramp::Star.at(1.0));
            }
            if y == top + (horizon * 0.3) as i32 {
                fork = Some(x);
            }
            if let Some(side) = &mut fork {
                *side -= bend * 2.0 + 0.7;
                if hash(y, n + 453) < 0.8 {
                    f.set(*side as i32, y, Ramp::Star.at(0.6));
                }
            }
        }
    }

    /// Leaves, petals or snow that race across the picture.
    pub fn draw_flying(&self, f: &mut Canvas, wind: f32, time: f32, ramp: Ramp, low: f32) {
        let count = (f.w as f32 / 9.0 * wind) as i32;
        let wide = f.w as f32 + 40.0;
        for i in 0..count {
            let speed = 50.0 + hash(i, 460) * 45.0;
            let run = self.gone * speed + hash(i, 461) * wide * 3.0;
            let turn = (run / wide).floor() as i32;
            let x = run.rem_euclid(wide) - 20.0;
            let y = low * (0.35 + hash(i, 462 + turn) * 0.62);
            let y = y + (time * 2.3 + i as f32).sin() * 5.0 + x * 0.05;
            let colour = ramp.at(0.3 + hash(i, 463) * 0.7);
            f.set(x as i32, y as i32, colour);
            match (time * 9.0 + i as f32 * 1.7) as i32 % 3 {
                0 => f.set(x as i32 + 1, y as i32, colour),
                1 => f.set(x as i32 + 1, y as i32 - 1, colour),
                _ => f.set(x as i32, y as i32 + 1, colour),
            }
        }
    }
}

/// A bow in the sky on the side away from the sun.
pub fn draw_rainbow(f: &mut Canvas, horizon: f32, sun_left: bool, strength: f32) {
    if strength < 0.03 {
        return;
    }
    let w = f.w as f32;
    let (cx, cy) = (w * if sun_left { 0.64 } else { 0.36 }, horizon + 22.0);
    let r = horizon * 0.92;
    for y in 0..cy as i32 {
        for x in (cx - r - 8.0) as i32..(cx + r + 8.0) as i32 {
            let (dx, dy) = (x as f32 - cx, y as f32 - cy);
            let band = (r - dx.hypot(dy)) / 1.7;
            // Dots let the sky shine through, more of them near the ends.
            let fade = (-dy / 30.0).clamp(0.4, 1.0);
            if (0.0..6.0).contains(&band) && dither(x, y) + 0.5 < strength * 0.72 * fade {
                f.set(x, y, Ramp::Rainbow.nth(band as usize));
            }
        }
    }
}

/// Bands of mist. Dots and hard edges, never see-through.
pub fn draw_fog(f: &mut Canvas, fog: f32, time: f32, top: f32, bottom: f32) {
    if fog < 0.02 {
        return;
    }
    for y in top as i32..(bottom as i32).min(f.h) {
        let down = (y as f32 - top) / (bottom - top);
        // Thickest over the far edge of the meadow.
        let thick = (down * PI).sin().max(0.0).powf(0.7);
        let strong = thick * (0.35 + fog * 0.95);
        // Not even the thickest spot of this row would show.
        if strong <= 0.3 || fog <= 0.15 {
            continue;
        }
        let mut slow = NoiseRow::new(y as f32 / 7.0);
        let mut fine = NoiseRow::new(y as f32 / 4.0 + 40.0);
        for x in 0..f.w {
            let px = x as f32;
            // Never solid, so that trees and animals can be seen through it.
            let hole = (dither(x, y) + 0.5) * 0.75;
            let over = |slow: f32, fine: f32| {
                let here = (slow * 0.7 + fine * 0.3) * strong;
                (here - 0.3).min(0.3) * 2.0 - hole
            };
            // Many dots are holes anyway, and need no closer look.
            if over(1.0, 1.0) <= 0.0 {
                continue;
            }
            let slow = slow.at(px / 46.0 - time * 0.035);
            if over(slow, 1.0) <= 0.0 {
                continue;
            }
            let over = over(slow, fine.at(px / 19.0 + time * 0.05));
            if over > 0.0 {
                f.set(x, y, Ramp::Mist.at(over * 4.0 + 0.1));
            }
        }
    }
}

/// Rain or snow over the whole picture. Each drop ends somewhere between
/// `top` and `bottom`.
pub fn draw_rain(f: &mut Canvas, w: &Weather, time: f32, snowing: bool, (top, bottom): (f32, f32)) {
    let wide = f.w as f32;
    let count = (wide * w.rain * if snowing { 0.95 } else { 0.8 }) as i32;
    let slant = if snowing { 0.1 } else { 0.06 } + w.wind * if snowing { 0.9 } else { 0.45 };
    for i in 0..count {
        let speed = if snowing { 0.11 } else { 1.25 } * (0.8 + hash(i, 470) * 0.4);
        let run = time * speed + hash(i, 471);
        let (turn, t) = (run.floor() as i32 & 0xFFFF, run.fract());
        let to = top + hash(i, 472 + turn * 3) * (bottom - top);
        let y = t * to;
        let x = hash(i, 473 + turn * 3) * (wide + bottom * slant) - (to - y) * slant;
        if snowing {
            let x = x + (time * (0.6 + hash(i, 474)) + i as f32).sin() * 3.0;
            f.set(x as i32, y as i32, Ramp::Snow.at(1.0));
            if i % 5 == 0 {
                f.set(x as i32 + 1, y as i32, Ramp::Snow.at(1.0));
            }
            continue;
        }
        let colour = Ramp::Drop.at(hash(i, 475));
        for k in 0..4 {
            f.set((x - k as f32 * slant) as i32, y as i32 - k, colour);
        }
        if t > 0.94 {
            f.set(x as i32 - 1, to as i32 - 1, Ramp::Drop.at(1.0));
            f.set(x as i32 + 1, to as i32 - 1, Ramp::Drop.at(1.0));
        }
    }
}

/// Rings that drops make on the water.
pub fn draw_rings(f: &mut Canvas, rain: f32, time: f32, middle: (f32, f32), size: (f32, f32)) {
    for i in 0..(size.0 * 0.45 * rain) as i32 {
        let run = time * 1.1 + hash(i, 480);
        let (turn, t) = (run.floor() as i32 & 0xFFFF, run.fract());
        let (u, v) = (
            hash(i, 481 + turn * 3) * 1.6 - 0.8,
            hash(i, 482 + turn * 3) * 1.4 - 0.7,
        );
        if u * u + v * v > 0.7 {
            continue;
        }
        let (x, y) = (middle.0 + u * size.0, middle.1 + v * size.1);
        let r = 1.0 + t * 3.5;
        for k in 0..12 {
            let a = k as f32 / 12.0 * TAU;
            let (px, py) = (x + a.cos() * r, y + a.sin() * r * 0.35);
            let i = py as i32 * f.w + px as i32;
            if px >= 0.0
                && px < f.w as f32
                && f.px.get(i as usize).is_some_and(|c| Ramp::Water.has(*c))
            {
                f.set(px as i32, py as i32, Ramp::Glint.at(0.0));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const YEAR: f64 = 1.8e9;

    fn summer() -> Season {
        Day::from_date(2027, 7, 1).season()
    }

    #[test]
    fn the_weather_is_mostly_fair_and_showers_are_short() {
        let day = Day::from_date(2027, 7, 1);
        let (mut wet, mut storms, mut longest, mut now) = (0, 0, 0, 0);
        let mut dry_days = 0;
        for d in 0..365 {
            let mut today = 0;
            for m in 0..1440 {
                let t = YEAR + (d * 1440 + m) as f64 * 60.0;
                let w = Weather::own(t, 12.0, &day, &summer(), 1);
                now = if w.rain > 0.0 { now + 1 } else { 0 };
                longest = longest.max(now);
                today += i32::from(w.rain > 0.0);
                storms += i32::from(w.thunder > 0.5);
            }
            wet += today;
            dry_days += i32::from(today == 0);
        }
        let part = wet as f32 / (365.0 * 1440.0);
        assert!((0.01..0.06).contains(&part), "raining {part} of the time");
        assert!((40..220).contains(&dry_days), "{dry_days} dry days");
        assert!(longest <= 31, "{longest} minutes of rain in one go");
        assert!(storms > 100);
    }

    #[test]
    fn the_weather_never_jumps() {
        for (pace, month) in [(0, 10), (1, 10), (2, 10), (2, 7)] {
            let day = Day::from_date(2027, month, 20);
            let season = day.season();
            let at = |t: f64| Weather::own(t, (t / 3600.0 % 24.0) as f32, &day, &season, pace);
            for s in 0..86_400 * 3 / 10 {
                let t = YEAR + s as f64 * 10.0;
                let (a, b) = (at(t), at(t + 10.0));
                for (a, b) in [(a.rain, b.rain), (a.clouds, b.clouds), (a.wind, b.wind)] {
                    assert!((a - b).abs() < 0.08, "{a} to {b}");
                }
            }
        }
    }

    #[test]
    fn the_pace_changes_how_often_it_rains() {
        let hours = |pace| rain_between(YEAR, YEAR + 19.0 * 86_400.0, &summer(), pace);
        assert!(hours(0) * 1.5 < hours(1) && hours(1) * 1.5 < hours(2));
    }

    #[test]
    fn rain_can_be_counted_for_the_time_away() {
        let season = summer();
        let whole = rain_between(YEAR, YEAR + 9.0 * 86_400.0, &season, 1);
        let mut pieces = 0.0;
        for h in 0..9 * 24 {
            let t = YEAR + h as f64 * 3600.0;
            pieces += rain_between(t, t + 3600.0, &season, 1);
        }
        assert!((whole - pieces).abs() < 0.01, "{whole} and {pieces}");
        assert!(rain_between(0.0, YEAR, &season, 1) < 40.0);
    }
}
