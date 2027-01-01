//! Everything the player makes: plants, hills, hollows and rain.

use crate::art::{Canvas, Dice, Ramp, dither, hash, noise};
use crate::clock::Season;
use crate::grass::{Blade, wind};
use crate::trees::{Tree, bush, oak, pine};
use std::f32::consts::TAU;
use std::fmt::Write;

const MOST_PLANTS: usize = 60;
const MOST_TREES: usize = 14;
const MOST_BUMPS: usize = 14;
/// Width of one strip of ground that remembers its rain.
const STRIP: f32 = 8.0;
/// Seconds of rain from one click.
const SHOWER: f32 = 10.0;
/// Seconds before a seed shows its first leaves.
const SPROUT: f32 = 35.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Flowers,
    Bush,
    Pine,
    Oak,
}

const KINDS: [(Kind, &str); 4] = [
    (Kind::Flowers, "flowers"),
    (Kind::Bush, "bush"),
    (Kind::Pine, "pine"),
    (Kind::Oak, "oak"),
];

pub struct Plant {
    pub kind: Kind,
    pub x: f32,
    pub y: f32,
    seed: i32,
    /// Hours of growing. Rain adds some.
    grown: f32,
    wet: f32,
    /// The size that `tree` and `blades` were made for.
    made: f32,
    pub tree: Option<Tree>,
    pub blades: Vec<Blade>,
}

/// A spot that was raised (level above zero) or dug out (below zero).
#[derive(Clone, Debug, PartialEq)]
pub struct Bump {
    pub x: f32,
    pub y: f32,
    pub level: i32,
    /// How full of water a hollow is.
    pub water: f32,
}

struct Puff {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    age: f32,
}

/// The area that can be changed.
#[derive(Clone, Copy)]
pub struct Field {
    pub w: f32,
    /// Height of the picture above the taskbar.
    pub open: f32,
    pub top: f32,
    pub bottom: f32,
    pub pond: (f32, f32, f32, f32),
}

pub struct Garden {
    field: Field,
    dice: Dice,
    pub plants: Vec<Plant>,
    pub bumps: Vec<Bump>,
    /// Rain in each strip of ground, from 0.0 to 1.0.
    wet: Vec<f32>,
    /// Extra water in the big pond from the player's cloud.
    pond: f32,
    /// Water in the whole ground: -1.0 is parched, 0.0 is fine, 1.0 is soaked.
    pub water: f32,
    /// Rain that still stands on the meadow.
    puddles: f32,
    /// How yellow the grass is in each strip, without the newest rain.
    dry: Vec<f32>,
    rain: f32,
    cloud: (f32, f32),
    puffs: Vec<Puff>,
    /// Seconds since 1970 when growing was last counted.
    clock: f64,
}

impl Bump {
    /// Half the width and half the depth on the ground.
    pub fn size(&self) -> (f32, f32) {
        let level = self.level.abs() as f32;
        if self.level > 0 {
            (10.0 + 7.0 * level, 3.0 + 1.6 * level)
        } else {
            (2.0 + 6.5 * level, 0.8 + 1.5 * level)
        }
    }

    fn inside(&self, x: f32, y: f32, margin: f32) -> f32 {
        let (rx, ry) = self.size();
        ((x - self.x) / (rx + margin)).powi(2) + ((y - self.y) / (ry + margin * 0.5)).powi(2)
    }
}

impl Plant {
    /// From 0.0 (nothing to see) to 1.0 (fully grown).
    pub fn size(&self) -> f32 {
        if self.grown * 3600.0 < SPROUT {
            return 0.0;
        }
        let speed = match self.kind {
            Kind::Flowers => 20.0,
            Kind::Bush => 6.0,
            _ => 1.0,
        };
        // A sprout now, a small tree tomorrow, a big one in a week.
        const STEPS: [(f32, f32); 6] = [
            (0.0, 0.05),
            (0.2, 0.12),
            (1.0, 0.18),
            (24.0, 0.42),
            (72.0, 0.7),
            (168.0, 1.0),
        ];
        let hours = self.grown * speed;
        for pair in STEPS.windows(2) {
            let ((h0, s0), (h1, s1)) = (pair[0], pair[1]);
            if hours < h1 {
                return s0 + (s1 - s0) * (hours - h0) / (h1 - h0);
            }
        }
        1.0
    }

    fn is_tree(&self) -> bool {
        matches!(self.kind, Kind::Pine | Kind::Oak)
    }

    /// Makes the picture again when the plant has grown enough.
    fn make(&mut self, season: &Season, again: bool) {
        let size = self.size();
        if !again && (size - self.made).abs() < 0.02 {
            return;
        }
        self.made = size;
        let (x, y) = (self.x as i32, self.y as i32);
        self.tree = match self.kind {
            _ if size < 0.1 => None,
            Kind::Flowers => None,
            Kind::Bush => Some(bush(x, y, size * 1.25, season)),
            Kind::Pine => Some(pine(x, y, size * 1.3, Ramp::Pine, Ramp::BigTrunk, season)),
            Kind::Oak => Some(oak(x, y, size * 1.6, Ramp::BigLeaf, Ramp::BigTrunk, season)),
        };
        if self.kind == Kind::Flowers && size >= 0.15 {
            let count = (size * 10.0).ceil() as usize;
            let winter = season.flowers < 0.05;
            while self.blades.len() < count {
                let i = self.blades.len() as i32;
                let dx = (hash(self.seed + i, 400) - 0.5) * 17.0;
                let dy = (hash(self.seed + i, 401) - 0.5) * 5.0;
                let (x, y) = ((self.x + dx) as i32, (self.y + dy) as i32);
                self.blades.push(Blade::new(x, y, 3, Ramp::Lush, None));
            }
            for (i, b) in self.blades.iter_mut().enumerate() {
                let i = i as i32;
                b.height = 2 + (size * (2.0 + hash(self.seed + i, 402) * 3.0)) as i32;
                // Snowdrops in winter, one or two colours otherwise.
                let colour = hash(self.seed + (i & 1), 403);
                let petal = if winter {
                    Ramp::Petal.nth(2)
                } else {
                    Ramp::Petal.at(colour)
                };
                b.flower = (size > 0.22).then_some(petal);
            }
        }
    }

    /// A seed in the ground or its first leaves.
    pub fn is_sprout(&self) -> bool {
        self.tree.is_none() && self.blades.is_empty()
    }
}

impl Garden {
    pub fn new(field: Field, seed: i32) -> Self {
        Self {
            field,
            dice: Dice::new(seed + 9000),
            plants: Vec::new(),
            bumps: Vec::new(),
            wet: vec![0.0; (field.w / STRIP) as usize + 2],
            pond: 0.0,
            water: 0.0,
            puddles: 0.0,
            dry: vec![0.0; (field.w / STRIP) as usize + 2],
            rain: 0.0,
            cloud: (field.w / 2.0, field.top - 40.0),
            puffs: Vec::new(),
            clock: 0.0,
        }
    }

    /// The same clearing without anything the player made.
    pub fn clear(&mut self, seed: i32) {
        *self = Self::new(self.field, seed);
    }

    pub fn reseed(&mut self, seed: i32) {
        self.dice = Dice::new(seed + 9000);
    }

    /// When growing was last counted, if it ever was.
    pub fn clock(&self) -> Option<f64> {
        (self.clock > 0.0).then_some(self.clock)
    }

    /// Lets time pass up to `now`, also the time while Glade was closed.
    /// `rained` is how many hours of full rain there were.
    pub fn grow(&mut self, now: f64, season: &Season, rained: f32) {
        if self.clock == 0.0 {
            self.clock = now;
        }
        let passed = (now - self.clock).clamp(0.0, 60.0 * 86_400.0) as f32;
        self.clock = now;
        let hours = passed / 3600.0;
        for p in &mut self.plants {
            // Wet ground helps for up to twelve hours.
            let helped = hours.min((p.wet + rained * 2.0) * 12.0);
            p.grown += hours + helped * 1.5;
            p.wet = (p.wet - hours / 12.0).max(0.0);
            p.make(season, false);
        }
        for wet in &mut self.wet {
            *wet = (*wet - hours / 6.0).max(0.0);
        }
        self.pond = (self.pond - hours / 24.0).max(0.0);
        self.balance(hours, season, rained);
        let deep = 0.8 + self.water.min(0.0) * 0.35;
        for b in &mut self.bumps {
            if b.level <= -2 && b.water < deep {
                // Deep hollows reach the water in the ground.
                b.water += (deep - b.water) * (1.0 - (-passed / 30.0).exp());
            } else if b.level < 0 {
                let low = if b.level <= -2 { deep } else { 0.0 };
                b.water = (b.water - hours / 2.0).max(low);
            }
        }
    }

    /// The slow way between dry and soaked ground.
    fn balance(&mut self, hours: f32, season: &Season, rained: f32) {
        let before = self.water;
        // In winter it only goes back to normal. Snow does not flood.
        let (goal, days) = if season.snow > 0.2 {
            (0.0, 6.0)
        } else {
            self.water += rained * 0.6;
            (-1.0, 5.0)
        };
        self.water = goal + (self.water - goal) * (-hours / (days * 24.0)).exp();
        if hours > 36.0 {
            // Nobody comes home to a ruined forest.
            self.water = self.water.clamp(before.min(-0.35), before.max(0.45));
        }
        self.water = self.water.clamp(-1.0, 1.0);
        let dry = if season.snow > 0.2 {
            0.0
        } else {
            ((-self.water - 0.25) / 0.5).clamp(0.0, 1.0)
        };
        for (i, strip) in self.dry.iter_mut().enumerate() {
            // Trees and bushes keep the ground around them green.
            let x = i as f32 * STRIP;
            let shade = self.plants.iter().filter(|p| p.kind != Kind::Flowers);
            let shade: f32 = shade
                .map(|p| p.size() * (1.0 - (p.x - x).abs() / 30.0).max(0.0))
                .sum();
            *strip = (dry - shade * 0.9).max(0.0);
        }
    }

    /// How far the water stands over the meadow. Ponds that the player dug
    /// take up a part of it.
    pub fn flood(&self) -> f32 {
        let dug = self.bumps.iter().filter(|b| b.level <= -2).count().min(3);
        ((self.water - 0.3 - dug as f32 * 0.12) / 0.5).clamp(0.0, 1.0)
    }

    /// How far the forest is from being well, from 0.0 to 1.0.
    pub fn hard(&self) -> f32 {
        let dry = self.dry.iter().sum::<f32>() / self.dry.len() as f32;
        dry.max(self.flood())
    }

    /// Size of the big pond right now.
    pub fn pond_size(&self) -> (f32, f32) {
        let (_, _, rx, ry) = self.field.pond;
        let flood = self.flood();
        let low = ((-self.water - 0.1) / 0.9).clamp(0.0, 1.0) * (1.0 - self.pond);
        (
            rx + self.pond * 3.5 + flood * 13.0 - low * 15.0,
            ry + self.pond * 1.4 + flood * 2.2 - low * 3.2,
        )
    }

    /// Small puddles: middle and size.
    pub fn puddles(&self) -> Vec<((f32, f32), (f32, f32))> {
        let full = self.puddles.max(self.flood());
        let f = &self.field;
        let all = (0..(f.w / 36.0) as i32).filter_map(|i| {
            let x = f.w * hash(i, 420);
            let y = f.top + 4.0 + (f.bottom - f.top - 8.0) * hash(i, 421);
            let size = (full * 1.5 - hash(i, 422) * 0.5).clamp(0.0, 1.0);
            let free = !self.in_water(x, y) && self.height(x, y) == 0.0;
            (size > 0.1 && free).then_some(((x, y), (size * 12.0, size * 2.2)))
        });
        all.collect()
    }

    /// True while the player's own cloud rains.
    pub fn is_raining(&self) -> bool {
        self.rain > 0.0
    }

    /// Where the rain cloud of the player is.
    pub fn cloud_x(&self) -> f32 {
        self.cloud.0
    }

    /// Dry places for animals.
    pub fn shelters(&self) -> impl Iterator<Item = (f32, f32)> {
        let big = |p: &&Plant| p.kind != Kind::Flowers && p.size() > 0.4;
        self.plants.iter().filter(big).map(|p| (p.x, p.y))
    }

    /// Dresses all plants for another season or day.
    pub fn dress(&mut self, season: &Season) {
        for p in &mut self.plants {
            p.make(season, true);
        }
    }

    /// `carried` is the mouse while it carries the rain cloud. `rain` and
    /// `gale` are the weather.
    pub fn update(
        &mut self,
        dt: f32,
        time: f32,
        (rain, gale): (f32, f32),
        mouse: Option<(f32, f32)>,
        carried: Option<(f32, f32)>,
    ) {
        if let Some((mx, my)) = carried {
            let follow = (dt * 7.0).min(1.0);
            self.cloud.0 += (mx - self.cloud.0) * follow;
            self.cloud.1 += (my - 9.0 - self.cloud.1) * follow;
        }
        if rain > 0.05 {
            for wet in &mut self.wet {
                if *wet < 0.7 {
                    *wet += rain * dt / 200.0;
                }
            }
            for p in &mut self.plants {
                p.wet = (p.wet + rain * dt / 120.0).min(1.0);
            }
            for b in self.bumps.iter_mut().filter(|b| b.level < 0) {
                b.water = (b.water + rain * dt / 120.0).min(1.0);
            }
            self.puddles = (self.puddles + rain * dt / 240.0).min(1.0);
        } else {
            self.puddles = (self.puddles - dt / 1500.0).max(0.0);
        }
        if self.rain > 0.0 {
            self.rain -= dt;
            self.water = (self.water + dt / 300.0 * 0.6).min(self.water.max(0.2));
            let x = self.cloud.0;
            for (i, wet) in self.wet.iter_mut().enumerate() {
                let far = ((i as f32 * STRIP) - x).abs();
                let part = (1.0 - (far - 12.0) / 12.0).clamp(0.0, 1.0);
                *wet = (*wet + part * dt / 6.0).min(1.0);
            }
            for p in &mut self.plants {
                if (p.x - x).abs() < 19.0 {
                    p.wet = (p.wet + dt / 6.0).min(1.0);
                }
            }
            for b in &mut self.bumps {
                if b.level < 0 && (b.x - x).abs() < b.size().0 + 15.0 {
                    b.water = (b.water + dt / 8.0).min(1.0);
                }
            }
            if (self.field.pond.0 - x).abs() < self.field.pond.2 {
                self.pond = (self.pond + dt / 12.0).min(1.0);
            }
        }
        for p in &mut self.plants {
            for b in &mut p.blades {
                b.bend(dt, wind(b.x as f32 + 0.5, time, gale), mouse);
            }
        }
        for p in &mut self.puffs {
            p.age += dt;
            p.x += p.vx * dt;
            p.y += p.vy * dt;
            p.vy += 90.0 * dt;
        }
        self.puffs.retain(|p| p.age < 0.6);
    }

    /// Little bits of earth that fly up.
    pub fn puff(&mut self, x: f32, y: f32) {
        for _ in 0..7 {
            let vx = self.dice.roll(-22.0, 22.0);
            let vy = self.dice.roll(-38.0, -14.0);
            self.puffs.push(Puff {
                x,
                y,
                vx,
                vy,
                age: 0.0,
            });
        }
    }

    /// Moves a click to the nearest spot of ground.
    pub fn on_ground(&self, x: f32, y: f32) -> (f32, f32) {
        let f = &self.field;
        (x.clamp(6.0, f.w - 6.0), y.clamp(f.top, f.bottom))
    }

    fn in_big_pond(&self, x: f32, y: f32) -> bool {
        let (px, py, rx, ry) = self.field.pond;
        ((x - px) / (rx + 4.0)).powi(2) + ((y - py) / (ry + 2.0)).powi(2) < 1.0
    }

    pub fn in_water(&self, x: f32, y: f32) -> bool {
        let pool = |b: &Bump| b.level < 0 && b.inside(x, y, 1.0) < 1.0;
        self.in_big_pond(x, y) || self.bumps.iter().any(pool)
    }

    /// Starts a shower. Without a carried cloud it rains at this spot.
    pub fn start_rain(&mut self, x: f32, y: f32, carried: bool) {
        if !carried {
            self.cloud = (x, y - 9.0);
        }
        self.rain = SHOWER;
    }

    /// Plants a surprise. Returns false when there is no room.
    pub fn plant(&mut self, x: f32, y: f32, season: &Season) -> bool {
        let (x, y) = self.on_ground(x, y);
        self.puff(x, y);
        let crowded = self
            .plants
            .iter()
            .any(|p| (p.x - x).abs() < 3.0 && (p.y - y).abs() < 2.0);
        if self.in_water(x, y) || crowded || self.plants.len() >= MOST_PLANTS {
            return false;
        }
        let trees = self.plants.iter().filter(|p| p.is_tree()).count();
        let pick = self.dice.roll(0.0, 1.0) * if trees < MOST_TREES { 1.0 } else { 0.6 };
        let kind = match pick {
            p if p < 0.36 => Kind::Flowers,
            p if p < 0.6 => Kind::Bush,
            p if p < 0.8 => Kind::Pine,
            _ => Kind::Oak,
        };
        let seed = self.dice.roll(0.0, 100_000.0) as i32;
        self.add(kind, (x, y), seed, 0.0, 0.0, season);
        true
    }

    fn add(
        &mut self,
        kind: Kind,
        (x, y): (f32, f32),
        seed: i32,
        grown: f32,
        wet: f32,
        season: &Season,
    ) {
        let mut plant = Plant {
            kind,
            x,
            y,
            seed,
            grown,
            wet,
            made: 0.0,
            tree: None,
            blades: Vec::new(),
        };
        plant.make(season, true);
        self.plants.push(plant);
    }

    /// Digs: first a planted plant at this spot, otherwise the ground.
    pub fn dig(&mut self, x: f32, y: f32) -> bool {
        let hit = |p: &Plant| {
            let size = p.size();
            let (wide, tall) = (4.0 + 4.0 * size, 5.0 + 12.0 * size);
            let lift = self.height(p.x, p.y);
            (p.x - x).abs() < wide && (-4.0..tall).contains(&(p.y - lift - y))
        };
        if let Some(i) = self.plants.iter().rposition(hit) {
            let p = self.plants.remove(i);
            self.puff(p.x, p.y);
            self.puff(p.x, p.y - 3.0);
            return true;
        }
        self.shape(x, y, -1)
    }

    pub fn raise(&mut self, x: f32, y: f32) -> bool {
        self.shape(x, y, 1)
    }

    fn shape(&mut self, x: f32, y: f32, change: i32) -> bool {
        let (x, y) = self.on_ground(x, y);
        self.puff(x, y);
        // Hills and hollows need some room around them.
        let x = x.clamp(14.0, self.field.w - 14.0);
        let y = y.clamp(self.field.top + 4.0, self.field.bottom - 8.0);
        let near = |b: &Bump| b.inside(x, y, 5.0);
        let found = (0..self.bumps.len())
            .filter(|&i| near(&self.bumps[i]) < 1.0)
            .min_by(|&a, &b| near(&self.bumps[a]).total_cmp(&near(&self.bumps[b])));
        if let Some(i) = found {
            let b = &mut self.bumps[i];
            b.level = (b.level + change).clamp(-3, 3);
            if b.level >= 0 {
                b.water = 0.0;
            }
            if b.level == 0 {
                self.bumps.remove(i);
            }
            return true;
        }
        if self.in_big_pond(x, y) || self.bumps.len() >= MOST_BUMPS {
            return false;
        }
        self.bumps.push(Bump {
            x,
            y,
            level: change,
            water: 0.0,
        });
        true
    }

    /// How high the ground is here.
    pub fn height(&self, x: f32, y: f32) -> f32 {
        let hills = self.bumps.iter().filter(|b| b.level > 0);
        let high = |b: &Bump| {
            (4.0 * b.level as f32 + 1.0) * (1.0 - b.inside(x, y, 0.0)).max(0.0).powf(0.6)
        };
        hills.map(high).fold(0.0, f32::max)
    }

    /// True where a hollow or a fresh seed has taken the grass away.
    pub fn is_bare(&self, x: f32, y: f32) -> bool {
        let hollow = |b: &Bump| b.level < 0 && b.inside(x, y, 1.0) < 1.0;
        let sown =
            |p: &Plant| p.is_sprout() && (p.x - x).abs() < 4.5 && (-2.0..6.0).contains(&(y - p.y));
        self.bumps.iter().any(hollow) || self.plants.iter().any(sown)
    }

    /// Water that animals have to walk around.
    pub fn pools(&self) -> Vec<(f32, f32, f32, f32)> {
        let deep = self.bumps.iter().filter(|b| b.level <= -2);
        deep.map(|b| (b.x, b.y, b.size().0, b.size().1)).collect()
    }

    /// How much rain this spot got, from 0.0 to 1.0.
    pub fn wet(&self, x: f32) -> f32 {
        between(&self.wet, x)
    }

    /// The same, but below zero where the grass is yellow.
    pub fn green(&self, x: f32) -> f32 {
        let wet = self.wet(x);
        let dry = between(&self.dry, x) * 0.9 - wet * 1.3;
        if dry > 0.0 { -dry } else { wet }
    }

    /// Greener grass after rain, yellow grass in dry weeks, or fresh snow in
    /// winter.
    pub fn draw_wet_ground(&self, f: &mut Canvas, snowing: bool) {
        for x in 0..f.w {
            let wet = if snowing {
                self.wet(x as f32)
            } else {
                self.green(x as f32)
            };
            if wet.abs() < 0.02 {
                continue;
            }
            for y in self.field.top as i32 - 12..f.h {
                let i = (y * f.w + x) as usize;
                if y < 0 || !Ramp::Meadow.has(f.px[i]) {
                    continue;
                }
                let step = f.px[i] as usize - Ramp::Meadow.range().start;
                if snowing {
                    let patch = noise(x as f32 / 6.0, y as f32 / 2.0) + dither(x, y) * 0.3;
                    if patch < wet * 1.15 {
                        f.px[i] = Ramp::Snow.at(0.75 + dither(x, y) * 0.3);
                    }
                } else if hash(x, y + 500) < wet * 0.85 {
                    f.px[i] = Ramp::Lush.nth(step);
                } else if hash(x >> 1, y + 501) < -wet {
                    f.px[i] = Ramp::Dry.nth(step);
                }
            }
        }
    }

    pub fn draw_hill(&self, f: &mut Canvas, i: usize, snow: f32, snowing: bool) {
        let b = &self.bumps[i];
        let (rx, ry) = b.size();
        // One flat patch of shade, away from the light.
        f.ellipse((b.x - 3.0, b.y + 1.0), (rx + 1.0, ry), |x, y, _, _| {
            if snow > 0.5 {
                Ramp::Snow.at(0.1)
            } else {
                Ramp::Meadow.at(if dither(x, y) < 0.0 { 0.1 } else { 0.0 })
            }
        });
        for x in (b.x - rx) as i32..=(b.x + rx) as i32 {
            let wet = self.wet(x as f32);
            let mut crest = i32::MAX;
            for y in (b.y - ry) as i32..=(b.y + ry).ceil() as i32 {
                let (u, v) = ((x as f32 - b.x) / rx, (y as f32 - b.y) / ry);
                if u * u + v * v >= 1.0 {
                    continue;
                }
                let top = (y as f32 - self.height(x as f32, y as f32)).round() as i32;
                let first = crest == i32::MAX;
                // A dark outline, bright near the top, dark at the foot.
                let edge = if first { -1.0 } else { 0.0 };
                let light = 0.62 + u * 0.35 - v * 0.55 + dither(x, y) * 0.2 + edge;
                crest = crest.min(top);
                let patch = noise(x as f32 / 9.0 + b.x, y as f32 / 2.5) + dither(x, y) * 0.14;
                let fresh = if snowing { wet * 0.6 } else { 0.0 };
                let colour = if patch < (snow * 0.66).max(fresh) {
                    Ramp::Snow.at(light)
                } else if !snowing && hash(x, y + 500) < wet * 0.85 {
                    Ramp::Lush.at(light)
                } else if hash(x >> 1, y + 501) < -self.green(x as f32) {
                    Ramp::Dry.at(light)
                } else {
                    Ramp::Meadow.at(light.max(0.0))
                };
                for py in top..=y {
                    f.set(x, py, colour);
                }
                if first {
                    f.set(x, top - 1, colour);
                }
            }
        }
    }

    /// The earth of all hollows. `water` draws the water in one of them.
    pub fn draw_hollows(
        &self,
        f: &mut Canvas,
        mut water: impl FnMut(&mut Canvas, (f32, f32), (f32, f32)),
    ) {
        for b in self.bumps.iter().filter(|b| b.level < 0) {
            let (rx, ry) = b.size();
            f.ellipse((b.x, b.y), (rx + 1.5, ry + 0.9), |x, y, _, _| {
                Ramp::Bank.at(if hash(x, y) < 0.3 { 0.0 } else { 1.0 })
            });
            f.ellipse((b.x, b.y), (rx, ry), |x, y, _, v| {
                Ramp::Trunk.at(0.45 + v * 0.35 + dither(x, y) * 0.2)
            });
            let full = b.water.sqrt();
            if full > 0.15 {
                let (wx, wy) = (rx * full, (ry * full).max(0.8));
                water(f, (b.x, b.y + (ry - wy) * 0.4), (wx, wy));
            }
        }
    }

    pub fn draw_sprout(&self, f: &mut Canvas, p: &Plant, lift: i32) {
        let (x, y) = (p.x as i32, p.y as i32 - lift);
        for dx in -3..=3 {
            f.set(x + dx, y + 1, Ramp::Trunk.at(0.15));
            if dx.abs() < 3 {
                f.set(x + dx, y, Ramp::Trunk.at(0.5));
            }
        }
        if p.size() == 0.0 {
            return;
        }
        let big = p.size() > 0.075;
        let (dark, light) = (Ramp::Lush.at(0.0), Ramp::Lush.at(0.9));
        f.set(x, y, dark);
        f.set(x, y - 1, dark);
        f.set(x - 1, y - 2, light);
        f.set(x + 1, y - 2, light);
        if big {
            f.set(x, y - 2, dark);
            f.set(x, y - 3, dark);
            f.set(x - 2, y - 3, light);
            f.set(x + 2, y - 3, light);
            f.set(x - 1, y - 4, light);
            f.set(x + 1, y - 4, light);
        }
    }

    /// The cloud, its rain or snow, and flying earth.
    pub fn draw_air(&self, f: &mut Canvas, time: f32, cloud: &Canvas, shown: bool, snowing: bool) {
        for p in &self.puffs {
            f.set(p.x as i32, p.y as i32, Ramp::Trunk.at(0.5));
        }
        let (cx, cy) = self.cloud;
        if self.rain > 0.0 {
            let (speed, count) = if snowing { (0.35, 44) } else { (1.5, 46) };
            for i in 0..count {
                let phase = hash(i, 410);
                let run = time * speed * (0.8 + hash(i, 411) * 0.4) + phase;
                let (turn, t) = (run.floor() as i32, run.fract());
                // The first drops leave the cloud, the last ones still land.
                let age = (SHOWER - self.rain) * speed;
                if t > age || (self.rain < 0.6 && t < 0.5) {
                    continue;
                }
                let from = cy + 4.0;
                let low = self.field.top.max(from + 6.0);
                let to = low + hash(i + turn * 7, 412) * (self.field.bottom - low).max(0.0);
                let x = cx + (hash(i + turn * 3, 413) - 0.5) * 32.0;
                let y = from + (to - from) * t;
                if snowing {
                    let x = x + (time * 1.5 + phase * TAU).sin() * 2.0;
                    f.set(x as i32, y as i32, Ramp::Snow.at(1.0));
                } else {
                    for k in 0..3 {
                        f.set(x as i32, y as i32 - k, Ramp::Water.at(0.9));
                    }
                    if t > 0.93 {
                        f.set(x as i32 - 1, to as i32 - 1, Ramp::Glint.at(0.0));
                        f.set(x as i32 + 1, to as i32 - 1, Ramp::Glint.at(0.0));
                    }
                }
            }
        }
        if shown || self.rain > 0.0 {
            f.stamp(cloud, cx as i32 - cloud.w / 2, cy as i32 - cloud.h / 2);
        }
    }

    /// Everything worth keeping, as lines of text. Places are kept as parts
    /// of the picture, so they still fit on another screen.
    pub fn save(&self, out: &mut String) {
        let f = &self.field;
        let _ = writeln!(out, "time {:.0}", self.clock);
        let _ = writeln!(out, "pond {:.3}", self.pond);
        let _ = writeln!(out, "water {:.4} {:.3}", self.water, self.puddles);
        let _ = write!(out, "rain");
        for wet in &self.wet {
            let _ = write!(out, " {wet:.2}");
        }
        let _ = writeln!(out);
        for b in &self.bumps {
            let (x, y) = (b.x / f.w, b.y / f.open);
            let _ = writeln!(out, "ground {x:.5} {y:.5} {} {:.3}", b.level, b.water);
        }
        for p in &self.plants {
            let (x, y) = (p.x / f.w, p.y / f.open);
            let name = KINDS.iter().find(|k| k.0 == p.kind).map_or("", |k| k.1);
            let (seed, grown, wet) = (p.seed, p.grown, p.wet);
            let _ = writeln!(out, "plant {name} {x:.5} {y:.5} {seed} {grown:.4} {wet:.3}");
        }
    }

    /// Reads one line written by `save`. A damaged line is left out.
    pub fn load_line(&mut self, line: &str, season: &Season) -> Option<()> {
        let mut words = line.split_whitespace();
        let first = words.next()?;
        let kind = if first == "plant" {
            let name = words.next()?;
            KINDS.iter().find(|k| k.1 == name).map(|k| k.0)
        } else {
            None
        };
        let n: Vec<f64> = words.map(|w| w.parse().ok()).collect::<Option<_>>()?;
        if n.iter().any(|v| !v.is_finite()) {
            return None;
        }
        let f = self.field;
        let place = |x: f64, y: f64| {
            let (x, y) = (x as f32 * f.w, y as f32 * f.open);
            (x.clamp(6.0, f.w - 6.0), y.clamp(f.top, f.bottom))
        };
        match (first, n.as_slice()) {
            ("time", [t]) if *t > 0.0 => self.clock = *t,
            ("pond", [v]) => self.pond = v.clamp(0.0, 1.0) as f32,
            ("water", [all, puddles]) => {
                self.water = all.clamp(-1.0, 1.0) as f32;
                self.puddles = puddles.clamp(0.0, 1.0) as f32;
            }
            ("rain", all) if !all.is_empty() => {
                let last = self.wet.len() - 1;
                for (i, wet) in self.wet.iter_mut().enumerate() {
                    let from = i * (all.len() - 1) / last;
                    *wet = all[from].clamp(0.0, 1.0) as f32;
                }
            }
            ("ground", [x, y, level, water]) if self.bumps.len() < MOST_BUMPS => {
                let (x, y) = place(*x, *y);
                let level = (*level as i32).clamp(-3, 3);
                if level != 0 {
                    self.bumps.push(Bump {
                        x,
                        y,
                        level,
                        water: water.clamp(0.0, 1.0) as f32,
                    });
                }
            }
            ("plant", [x, y, seed, grown, wet]) if self.plants.len() < MOST_PLANTS => {
                let seed = (*seed as i32).clamp(0, 1_000_000);
                let (grown, wet) = (grown.max(0.0) as f32, wet.clamp(0.0, 1.0) as f32);
                self.add(kind?, place(*x, *y), seed, grown, wet, season);
            }
            _ => return None,
        }
        Some(())
    }
}

/// The value at `x` in a row of strips.
fn between(strips: &[f32], x: f32) -> f32 {
    let at = (x / STRIP).clamp(0.0, strips.len() as f32 - 1.001);
    let (i, part) = (at as usize, at.fract());
    strips[i] + (strips[i + 1] - strips[i]) * part
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::clock::Day;

    const FIELD: Field = Field {
        w: 320.0,
        open: 173.0,
        top: 133.0,
        bottom: 161.0,
        pond: (212.0, 146.0, 55.0, 10.0),
    };
    const DAY: f64 = 86_400.0;

    fn summer() -> Season {
        Day::from_date(2027, 7, 1).season()
    }

    fn with(kind: Kind) -> Garden {
        let mut g = Garden::new(FIELD, 1);
        g.grow(1000.0, &summer(), 0.0);
        g.add(kind, (80.0, 150.0), 5, 0.0, 0.0, &summer());
        g
    }

    #[test]
    fn a_tree_sprouts_in_a_minute_and_is_big_after_a_week() {
        for kind in [Kind::Pine, Kind::Oak] {
            let mut g = with(kind);
            assert_eq!(g.plants[0].size(), 0.0);
            g.grow(1060.0, &summer(), 0.0);
            assert!(g.plants[0].is_sprout());
            g.grow(1000.0 + DAY, &summer(), 0.0);
            assert!((0.35..0.5).contains(&g.plants[0].size()));
            assert!(g.plants[0].tree.is_some());
            g.grow(1000.0 + 7.1 * DAY, &summer(), 0.0);
            assert_eq!(g.plants[0].size(), 1.0);
        }
        let mut g = with(Kind::Flowers);
        g.grow(1000.0 + 1800.0, &summer(), 0.0);
        assert!(g.plants[0].blades.iter().any(|b| b.flower.is_some()));
    }

    #[test]
    fn rain_helps_plants_and_fills_hollows() {
        let mut dry = with(Kind::Oak);
        let mut wet = with(Kind::Oak);
        for g in [&mut dry, &mut wet] {
            assert!(g.dig(90.0, 140.0));
            assert_eq!(g.bumps[0].level, -1);
        }
        wet.start_rain(84.0, 100.0, false);
        for _ in 0..30 * 11 {
            wet.update(1.0 / 30.0, 0.0, (0.0, 0.0), None, None);
        }
        assert!(!wet.is_raining());
        assert!(wet.bumps[0].water > 0.9 && dry.bumps[0].water == 0.0);
        assert!(wet.wet(84.0) > 0.9 && wet.wet(200.0) == 0.0);
        dry.grow(1000.0 + DAY / 2.0, &summer(), 0.0);
        wet.grow(1000.0 + DAY / 2.0, &summer(), 0.0);
        assert!(wet.plants[0].size() > dry.plants[0].size() + 0.05);
        // The puddle dries up again, and so does the ground.
        assert!(wet.bumps[0].water == 0.0 && wet.wet(84.0) == 0.0);
    }

    #[test]
    fn the_shovel_takes_plants_out_and_undoes_hills() {
        let mut g = with(Kind::Bush);
        assert!(g.dig(81.0, 149.0));
        assert!(g.plants.is_empty() && g.bumps.is_empty());
        for _ in 0..5 {
            assert!(g.raise(60.0, 150.0));
        }
        assert_eq!(g.bumps[0].level, 3);
        assert!(g.height(60.0, g.bumps[0].y) > 9.0);
        for _ in 0..3 {
            g.dig(60.0, 150.0);
        }
        assert!(g.bumps.is_empty());
        // The big pond stays as it is.
        assert!(!g.dig(212.0, 146.0) && !g.raise(212.0, 146.0));
        assert!(!g.plant(212.0, 146.0, &summer()));
        assert!(g.bumps.is_empty() && g.plants.is_empty());
    }

    #[test]
    fn every_spot_gets_deeper_and_fills_with_water() {
        for (x, y) in [(60.0, 110.0), (60.0, 145.0), (60.0, 172.0), (1.0, 161.0)] {
            let mut g = Garden::new(FIELD, 3);
            g.grow(1000.0, &summer(), 0.0);
            for _ in 0..3 {
                assert!(g.dig(x, y));
            }
            assert_eq!((g.bumps.len(), g.bumps[0].level), (1, -3));
            assert_eq!(g.pools().len(), 1);
            g.grow(1060.0, &summer(), 0.0);
            assert!(g.bumps[0].water > 0.6);
        }
    }

    #[test]
    fn dry_weeks_and_wet_weeks_come_and_go() {
        let hour = 3600.0;
        let mut g = Garden::new(FIELD, 3);
        g.grow(1000.0, &summer(), 0.0);
        g.add(Kind::Oak, (80.0, 150.0), 5, 200.0, 0.0, &summer());
        let normal = g.pond_size();
        let mut now = 1000.0;
        let mut days = |g: &mut Garden, n: i32, rained: f32| {
            for _ in 0..n * 24 {
                now += hour;
                g.grow(now, &summer(), rained / 24.0);
            }
        };
        days(&mut g, 1, 0.0);
        assert!(g.hard() < 0.05, "one dry day is nothing");
        days(&mut g, 5, 0.0);
        assert!(g.hard() > 0.3 && g.pond_size().0 < normal.0 - 5.0);
        // A big tree keeps its own ground green, and the cloud helps.
        assert!(g.green(80.0) > -0.05 && g.green(160.0) < -0.3);
        g.start_rain(160.0, 90.0, false);
        for _ in 0..30 * 11 {
            g.update(1.0 / 30.0, 0.0, (0.0, 0.0), None, None);
        }
        assert!(g.green(160.0) > 0.0);
        // A wet week: the pond spills over, unless there are dug ponds.
        days(&mut g, 5, 0.75);
        let flood = g.flood();
        assert!(flood > 0.4 && g.pond_size().0 > normal.0 + 5.0);
        assert!(!g.puddles().is_empty());
        g.dig(40.0, 150.0);
        g.dig(40.0, 150.0);
        assert!(g.flood() < flood - 0.1);
        // And back to normal by itself.
        days(&mut g, 3, 0.1);
        assert!(g.flood() == 0.0);
    }

    #[test]
    fn a_long_break_is_kind() {
        for rained in [0.0, 30.0] {
            let mut g = Garden::new(FIELD, 3);
            g.grow(1000.0, &summer(), 0.0);
            g.grow(1000.0 + 30.0 * DAY, &summer(), rained);
            assert!(g.hard() < 0.35, "{}", g.hard());
        }
    }

    #[test]
    fn there_is_a_limit_to_everything() {
        let mut g = Garden::new(FIELD, 3);
        for i in 0..4000 {
            let (x, y) = (hash(i, 1) * 320.0, 120.0 + hash(i, 2) * 60.0);
            match i % 3 {
                0 => g.raise(x, y),
                _ => g.plant(x, y, &summer()),
            };
        }
        assert!(g.plants.len() <= MOST_PLANTS && g.bumps.len() <= MOST_BUMPS);
        assert!(g.plants.iter().filter(|p| p.is_tree()).count() <= MOST_TREES);
    }

    #[test]
    fn saving_keeps_everything_and_survives_damage() {
        let mut g = Garden::new(FIELD, 4);
        g.grow(5000.0, &summer(), 0.0);
        for i in 0..12 {
            g.plant(
                20.0 + i as f32 * 11.0,
                140.0 + (i % 4) as f32 * 5.0,
                &summer(),
            );
        }
        g.dig(100.0, 158.0);
        g.raise(30.0, 135.0);
        g.start_rain(50.0, 100.0, false);
        g.update(0.05, 0.0, (0.0, 0.0), None, None);
        g.grow(9000.0, &summer(), 0.0);
        let mut text = String::new();
        g.save(&mut text);

        let mut back = Garden::new(FIELD, 9);
        for line in text.lines() {
            assert!(back.load_line(line, &summer()).is_some(), "{line}");
        }
        let mut again = String::new();
        back.save(&mut again);
        assert_eq!(text, again);

        // Broken lines are left out, without taking the rest with them.
        let bad = [
            "",
            "plant",
            "plant tulip 0.1 0.9 1 1 1",
            "plant oak 0.1 0.9 1 NaN 1",
            "ground 1 2",
            "rain",
            "what is this",
            "plant oak 5 -3 99999999999 1e30 7",
            "time -4",
        ];
        let mut g = Garden::new(FIELD, 9);
        for line in bad {
            g.load_line(line, &summer());
        }
        assert!(g.plants.len() == 1 && g.bumps.is_empty());
        assert!(g.plants[0].x <= 320.0 && g.plants[0].y >= 133.0);
    }
}
