//! Wind, and blades of grass that bend with it and away from the mouse.

use crate::art::{Canvas, Ramp};

/// How far from the mouse grass reacts, in world pixels.
const REACH: f32 = 20.0;

pub struct Blade {
    pub x: i32,
    pub y: i32,
    pub height: i32,
    pub ramp: Ramp,
    pub flower: Option<u8>,
    /// A flower that only opens after rain.
    pub bud: Option<u8>,
    pub lean: f32,
    pub speed: f32,
}

/// Wind strength at a spot, from 0.0 (still) to about 1.0 (strong gust).
/// `gale` makes it a windy day.
pub fn wind(x: f32, t: f32, gale: f32) -> f32 {
    let gust = (t * 0.45 - x * 0.018).sin() * 0.5 + 0.5;
    let slow = (t * 0.11).sin() * 0.5 + 0.5;
    let flutter = (t * 2.6 - x * 0.11).sin() * 0.12;
    let calm = (0.12 + gust * gust * (0.4 + slow * 0.5) + flutter).max(0.0);
    let shake = (t * 5.3 - x * 0.07).sin() * 0.2 + 0.6;
    calm * (1.0 + gale * 0.9) + gale * shake
}

impl Blade {
    pub fn new(x: i32, y: i32, height: i32, ramp: Ramp, flower: Option<u8>) -> Self {
        Self {
            x,
            y,
            height,
            ramp,
            flower,
            bud: None,
            lean: 0.0,
            speed: 0.0,
        }
    }

    /// `breeze` is the wind at this blade.
    pub fn bend(&mut self, dt: f32, breeze: f32, mouse: Option<(f32, f32)>) {
        let x = self.x as f32 + 0.5;
        let tall = self.height as f32;
        let mut target = breeze * tall * 0.35;
        if let Some((mx, my)) = mouse {
            let dx = x - mx;
            let dy = self.y as f32 - tall * 0.5 - my;
            let near = 1.0 - (dx * dx + dy * dy * 2.0).sqrt() / REACH;
            if near > 0.0 {
                let side = if dx < 0.0 { -1.0 } else { 1.0 };
                target += side * tall * 1.5 * near;
            }
        }
        target = target.clamp(-tall, tall);
        self.speed += ((target - self.lean) * 90.0 - self.speed * 9.0) * dt;
        self.lean += self.speed * dt;
    }

    /// `lift` is the height of the ground, `wet` how much rain it got.
    /// Below zero it is that dry.
    pub fn draw(&self, f: &mut Canvas, lift: i32, wet: f32) {
        let tall = self.height as f32;
        let bend = (self.lean / tall).clamp(-1.0, 1.0);
        let flat = 1.0 - 0.4 * bend * bend;
        let foot = self.y - lift;
        let lush = wet > 0.0 && wet > crate::art::hash(self.x, self.y + 300);
        let dry = wet < 0.0 && -wet > crate::art::hash(self.x, self.y + 301);
        let mut last = self.x;
        let mut tip = (self.x, foot);
        for j in 0..=self.height {
            let up = j as f32 / tall;
            // Much cheaper than `powf` and `round`, and this runs all day.
            let x = self.x + (self.lean * up * up.sqrt() + 0.5).floor() as i32;
            let y = foot - (j as f32 * flat + 0.5) as i32;
            let colour = match self.ramp {
                Ramp::Meadow if dry => Ramp::Dry.at(if up > 0.8 { 0.7 } else { 0.0 }),
                Ramp::Front if dry => Ramp::Dry.at(0.05 + up * 0.5),
                // Meadow tufts are dark at the foot and bright at the tip.
                Ramp::Meadow if lush => Ramp::Lush.at(if up > 0.8 { 0.7 } else { 0.0 }),
                Ramp::Meadow => Ramp::Meadow.at(if up > 0.8 { 0.5 } else { 0.0 }),
                ramp => ramp.at(0.3 + up * 0.55),
            };
            let (from, to) = if x > last {
                (last + 1, x)
            } else if x < last {
                (x, last - 1)
            } else {
                (x, x)
            };
            for px in from..=to {
                f.set(px, y, colour);
            }
            last = x;
            tip = (x, y);
        }
        let open = if wet > 0.35 { self.bud } else { None };
        if let Some(petal) = self.flower.or(open) {
            let (x, y) = tip;
            for (dx, dy) in [(0, -1), (0, 1), (-1, 0), (1, 0)] {
                f.set(x + dx, y + dy, petal);
            }
            f.set(x, y, Ramp::Autumn.at(0.2));
        }
    }
}
