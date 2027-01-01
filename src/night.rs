//! Sun, moon, stars, shooting stars and fireflies.

use crate::art::{Canvas, Ramp, dither, hash};
use crate::clock::Day;
use std::f32::consts::{PI, TAU};

/// Seconds a shooting star can be seen.
const STREAK: f32 = 0.8;

struct Star {
    x: i32,
    y: i32,
    /// How dark it must be before this star comes out.
    dark: f32,
    light: f32,
    phase: f32,
}

pub struct Sky {
    w: i32,
    /// Where the sky meets the hills.
    horizon: f32,
    stars: Vec<Star>,
    /// Time until the next shooting star. Below zero while one is flying.
    wait: f32,
    count: i32,
}

/// A light that the pond mirrors: where it is and how strong it is.
pub struct Shine {
    pub x: f32,
    pub strength: f32,
}

impl Sky {
    pub fn new(w: i32, horizon: f32) -> Self {
        let stars = (0..w * 2 / 5)
            .map(|i| Star {
                x: (hash(i, 80) * w as f32) as i32,
                y: (hash(i, 81) * horizon * 0.95) as i32,
                dark: 0.45 + hash(i, 82) * 0.55,
                light: hash(i, 83),
                phase: hash(i, 84) * TAU,
            })
            .collect();
        Self {
            w,
            horizon,
            stars,
            wait: 40.0,
            count: 0,
        }
    }

    pub fn update(&mut self, dt: f32) {
        self.wait -= dt;
        if self.wait < -STREAK {
            // Two to eight minutes, so that seeing one stays special.
            self.count += 1;
            self.wait = 120.0 + hash(self.count, 85) * 360.0;
        }
    }

    fn place(&self, way: f32, height: f32) -> (i32, i32) {
        let low = self.horizon + 14.0;
        let x = self.w as f32 * (0.06 + 0.88 * way);
        let y = low - (low - 26.0) * height * (way * PI).sin();
        (x.round() as i32, y.round() as i32)
    }

    /// Draws everything in the sky. `plain` is the sky without anything in it.
    /// Clouds (`veil`) hide it dot by dot.
    pub fn draw(
        &self,
        f: &mut Canvas,
        plain: &Canvas,
        (day, hour): (&Day, f32),
        time: f32,
        veil: f32,
    ) -> Shine {
        let dark = day.darkness(hour);
        let seen = |x: i32, y: i32| dither(x, y) + 0.5 >= veil * 1.25;
        for s in &self.stars {
            if dark >= s.dark && seen(s.x, s.y) {
                let twinkle = (time * (0.8 + s.light) + s.phase).sin() * 0.25;
                f.set(s.x, s.y, Ramp::Star.at(s.light * 0.8 + twinkle));
            }
        }
        if self.wait < 0.0 && dark >= 1.0 && veil < 0.3 {
            self.draw_streak(f);
        }

        let mut shine = Shine {
            x: 0.0,
            strength: 0.0,
        };
        let way = day.sun_way(hour);
        if (-0.05..=1.05).contains(&way) {
            let (x, y) = self.place(way, day.sun_height());
            disc(f, (x, y), 30, |dx, dy| {
                ((dx + dy) & 1 == 0 && seen(x + dx, y + dy)).then(|| Ramp::Halo.at(0.0))
            });
            disc(f, (x, y), 21, |dx, dy| {
                seen(x + dx, y + dy).then(|| Ramp::Halo.at(1.0))
            });
            disc(f, (x, y), 14, |dx, dy| {
                seen(x + dx, y + dy).then(|| Ramp::Sun.at(0.0))
            });
            shine.x = x as f32;
            shine.strength = (1.0 - day.daylight(hour).abs() / 1.5).max(0.0) * 0.8;
        }
        let way = day.moon_way(hour);
        if (0.0..=1.0).contains(&way) && dark > 0.0 {
            let (x, y) = self.place(way, 0.95);
            let lit = day.moonlight();
            disc(f, (x, y), 11 + (lit * 9.0) as i32, |dx, dy| {
                ((dx + dy) & 1 == 0 && lit > 0.1 && seen(x + dx, y + dy))
                    .then(|| Ramp::Halo.at(0.0))
            });
            if veil < 0.75 {
                draw_moon(f, plain, (x, y), day.moon);
            }
            shine = Shine {
                x: x as f32,
                strength: lit * dark,
            };
        }
        shine.strength *= 1.0 - veil;
        shine
    }

    fn draw_streak(&self, f: &mut Canvas) {
        let n = self.count;
        let side = if hash(n, 86) < 0.5 { -1.0 } else { 1.0 };
        let x = self.w as f32 * (0.25 + hash(n, 87) * 0.5);
        let y = self.horizon * (0.08 + hash(n, 88) * 0.3);
        let gone = -self.wait / STREAK;
        let head = gone * 70.0;
        let tail = 16.0 * (1.0 - gone) + 2.0;
        for i in 0..tail as i32 {
            let along = head - i as f32;
            if along >= 0.0 {
                let light = 1.0 - i as f32 / tail;
                let (px, py) = (x + side * along, y + along * 0.42);
                f.set(px as i32, py as i32, Ramp::Star.at(light));
            }
        }
    }
}

fn disc(f: &mut Canvas, (x, y): (i32, i32), r: i32, colour: impl Fn(i32, i32) -> Option<u8>) {
    for dy in -r..=r {
        for dx in -r..=r {
            if dx * dx + dy * dy < r * r + r / 2
                && let Some(c) = colour(dx, dy)
            {
                f.set(x + dx, y + dy, c);
            }
        }
    }
}

/// The part that is in shadow shows plain sky, without stars.
fn draw_moon(f: &mut Canvas, plain: &Canvas, (x, y): (i32, i32), phase: f32) {
    const SPOTS: [(i32, i32, i32); 4] = [(-4, -3, 5), (-5, 4, 5), (2, 6, 1), (3, -5, 2)];
    let r = 11;
    let edge = (phase * TAU).cos();
    disc(f, (x, y), r, |dx, dy| {
        let half = ((r * r + r / 2 - dy * dy).max(0) as f32).sqrt();
        let lit = if phase < 0.5 {
            dx as f32 > half * edge
        } else {
            (dx as f32) < -half * edge
        };
        if !lit {
            let (px, py) = (x + dx, y + dy);
            let inside = px >= 0 && py >= 0 && px < plain.w && py < plain.h;
            return inside.then(|| plain.px[(py * plain.w + px) as usize]);
        }
        let spot = SPOTS
            .iter()
            .any(|(sx, sy, size)| (dx - sx).pow(2) + (dy - sy).pow(2) < *size);
        Some(Ramp::Moon.at(if spot { 0.0 } else { 1.0 }))
    });
}

struct Fly {
    home: (f32, f32),
    /// Where the mouse has chased it to, from its home.
    away: (f32, f32),
    seed: i32,
}

pub struct Fireflies(Vec<Fly>);

impl Fireflies {
    /// Fills the area between `top` and `bottom`.
    pub fn new(w: i32, top: f32, bottom: f32) -> Self {
        let fly = |i: i32| Fly {
            home: (hash(i, 90) * w as f32, top + hash(i, 91) * (bottom - top)),
            away: (0.0, 0.0),
            seed: i,
        };
        Self((0..w / 11).map(fly).collect())
    }

    pub fn update(&mut self, dt: f32, time: f32, mouse: Option<(f32, f32)>) {
        for fly in &mut self.0 {
            let (x, y) = fly.at(time);
            fly.away.0 -= fly.away.0 * 0.5 * dt;
            fly.away.1 -= fly.away.1 * 0.5 * dt;
            if let Some((mx, my)) = mouse {
                let (dx, dy) = (x - mx, y - my);
                let far = (dx * dx + dy * dy).sqrt().max(0.5);
                if far < 24.0 {
                    let speed = (1.0 - far / 24.0) * 60.0 * dt;
                    fly.away.0 += dx / far * speed;
                    fly.away.1 += dy / far * speed;
                }
            }
        }
    }

    /// `amount` is how many are out tonight, from 0.0 to 1.0.
    pub fn draw(&self, f: &mut Canvas, time: f32, amount: f32) {
        for fly in &self.0 {
            if hash(fly.seed, 92) >= amount {
                continue;
            }
            let rate = 0.9 + hash(fly.seed, 93) * 0.8;
            let glow = (time * rate + hash(fly.seed, 94) * TAU).sin();
            if glow < -0.1 {
                continue;
            }
            let (x, y) = fly.at(time);
            let (x, y) = (x as i32, y as i32);
            if glow > 0.55 {
                for (dx, dy) in [(0, -1), (0, 1), (-1, 0), (1, 0)] {
                    f.set(x + dx, y + dy, Ramp::Firefly.at(0.0));
                }
            }
            f.set(x, y, Ramp::Firefly.at(1.0));
        }
    }
}

impl Fly {
    fn at(&self, t: f32) -> (f32, f32) {
        let p = hash(self.seed, 95) * TAU;
        let (a, b) = ((t * 0.31 + p).sin(), (t * 0.53 + p * 2.0).sin());
        (
            self.home.0 + a * 9.0 + b * 3.0 + self.away.0,
            self.home.1 + b * 4.0 + (t * 1.3 + p).sin() * 1.5 + self.away.1,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lit(phase: f32) -> (usize, usize) {
        let plain = Canvas::new(40, 40);
        let mut f = Canvas::new(40, 40);
        draw_moon(&mut f, &plain, (20, 20), phase);
        let count = |side: fn(i32) -> bool| {
            let all = f.px.iter().enumerate();
            all.filter(|(i, c)| side(*i as i32 % 40) && Ramp::Moon.has(**c))
                .count()
        };
        (count(|x| x < 20), count(|x| x > 20))
    }

    #[test]
    fn the_moon_grows_from_the_right_and_shrinks_to_the_left() {
        assert_eq!(lit(0.0), (0, 0));
        let (left, right) = lit(0.25);
        assert!(left == 0 && right > 150);
        let (left, right) = lit(0.5);
        assert!(left > 150 && right > 150);
        let (left, right) = lit(0.75);
        assert!(left > 150 && right == 0);
    }

    #[test]
    fn fireflies_leave_the_mouse_and_come_home() {
        let mut flies = Fireflies::new(320, 130.0, 160.0);
        let spot = flies.0[3].at(0.0);
        for _ in 0..60 {
            flies.update(1.0 / 30.0, 0.0, Some((spot.0 + 2.0, spot.1)));
        }
        assert!(flies.0[3].away.0 < -10.0);
        for _ in 0..600 {
            flies.update(1.0 / 30.0, 0.0, None);
        }
        assert!(flies.0[3].away.0.abs() < 0.1);
    }
}
