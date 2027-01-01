//! The forest: what is in it, how it moves and how it is drawn.

use crate::animals::{Hand, Life, Mood, Perch, Place};
use crate::art::{CLEAR, Canvas, Ramp, dither, hash, lighter, noise};
use crate::bugs::{Air, Bugs};
use crate::clock::{Day, Season};
use crate::night::{Fireflies, Shine, Sky};
use crate::trees::{Tree, oak, pine};
use std::f32::consts::TAU;

/// How far from the mouse grass reacts, in world pixels.
const REACH: f32 = 20.0;

struct Cloud {
    sprite: Canvas,
    x: f32,
    y: i32,
    speed: f32,
}

struct Blade {
    x: i32,
    y: i32,
    height: i32,
    ramp: Ramp,
    flower: Option<u8>,
    lean: f32,
    speed: f32,
}

/// Things standing in the clearing, drawn from back to front.
enum Standing {
    Tree(usize),
    Blade(usize),
}

/// A leaf on its way down.
struct Falling {
    x: f32,
    y: f32,
    ground: f32,
    colour: u8,
    wait: f32,
}

pub struct World {
    pub w: i32,
    pub h: i32,
    /// The hour shown in the sky, from 0.0 to 24.0.
    pub hour: f32,
    day: Day,
    season: Season,
    covered: i32,
    time: f32,
    plain_sky: Canvas,
    sky: Sky,
    clouds: Vec<Cloud>,
    hills: Canvas,
    ground: Canvas,
    front: Canvas,
    trees: Vec<Tree>,
    /// Trees up to this index stand behind the clearing.
    behind: usize,
    blades: Vec<Blade>,
    order: Vec<(i32, Standing)>,
    falling: Vec<Falling>,
    fallen: i32,
    fireflies: Fireflies,
    place: Place,
    flowers: Vec<(f32, f32)>,
    hand: Hand,
    life: Life,
    bugs: Bugs,
    pond: Pond,
    lighter: Vec<u8>,
    frame: Canvas,
}

#[derive(Clone, Copy)]
struct Pond {
    x: f32,
    y: f32,
    rx: f32,
    ry: f32,
}

impl Pond {
    fn covers(&self, x: f32, y: f32, margin: f32) -> bool {
        let u = (x - self.x) / (self.rx + margin);
        let v = (y - self.y) / (self.ry + margin);
        u * u + v * v < 1.0
    }
}

/// Turns sketch coordinates (1280 by 720) into world pixels.
#[derive(Clone, Copy)]
struct Layout {
    w: i32,
    /// Height of the part that the taskbar does not cover.
    open: i32,
}

impl Layout {
    fn x(&self, x: f32) -> f32 {
        x / 1280.0 * self.w as f32
    }
    fn y(&self, y: f32) -> f32 {
        y / 720.0 * self.open as f32
    }
    fn ridge(&self, hill: Hill, x: i32) -> f32 {
        let sx = x as f32 / self.w as f32 * 1280.0;
        let a = sx * hill.freq + hill.phase;
        let b = sx * hill.freq * 2.3 + hill.phase * 2.0;
        self.y(hill.y + a.sin() * hill.height + b.sin() * hill.height * 0.4)
    }
}

#[derive(Clone, Copy)]
struct Hill {
    y: f32,
    height: f32,
    freq: f32,
    phase: f32,
    ramp: Ramp,
    depth: f32,
}

const fn hill(y: f32, height: f32, freq: f32, phase: f32, ramp: Ramp, depth: f32) -> Hill {
    Hill {
        y,
        height,
        freq,
        phase,
        ramp,
        depth,
    }
}

const FAR: Hill = hill(330.0, 34.0, 0.006, 1.0, Ramp::Far, 32.0);
const MID: Hill = hill(405.0, 24.0, 0.008, 3.0, Ramp::Mid, 22.0);
const NEAR: Hill = hill(468.0, 16.0, 0.007, 5.0, Ramp::Near, 22.0);
const MEADOW: Hill = hill(530.0, 10.0, 0.005, 2.0, Ramp::Meadow, 50.0);
const FRONT: Hill = hill(688.0, 10.0, 0.009, 4.0, Ramp::Front, 15.0);

impl World {
    /// `covered` is how many pixels at the bottom are hidden by the taskbar.
    pub fn new(w: i32, h: i32, covered: i32, day: Day) -> Self {
        let w = w.max(16);
        let h = h.max(16);
        let season = day.season();
        let at = Layout {
            w,
            open: (h - covered).max(h / 2),
        };
        let pond = Pond {
            x: at.x(850.0),
            y: at.y(607.0),
            rx: 55.0,
            ry: 10.0,
        };

        let mut hills = Canvas::new(w, h);
        draw_hill(&mut hills, at, FAR, &season);
        draw_hill(&mut hills, at, MID, &season);
        let count = w / 12;
        for i in 0..count {
            let x = spread(i, count, w, 1);
            let y = at.ridge(MID, x) as i32 + 2;
            let scale = 0.42 + hash(i, 2) * 0.2;
            let tree = pine(x, y, scale, Ramp::BackPine, Ramp::BackTrunk, &season);
            for p in &tree.parts {
                hills.stamp(&p.sprite, x + p.dx, y + p.dy);
            }
        }
        draw_hill(&mut hills, at, NEAR, &season);

        // The middle stays open so that the far hill can be seen.
        let mut trees = Vec::new();
        let count = w / 19;
        for i in 0..count {
            let x = spread(i, count, w, 3);
            let across = x as f32 / w as f32;
            if (0.34..0.66).contains(&across) {
                continue;
            }
            let y = at.ridge(NEAR, x) as i32 + 3;
            let scale = 0.7 + hash(i, 4) * 0.25;
            let make = if hash(i, 5) < 0.6 { pine } else { oak };
            trees.push(make(x, y, scale, Ramp::Leaf, Ramp::Trunk, &season));
        }
        let behind = trees.len();
        let big = [
            (130.0, 606.0, 2.15, Ramp::BigLeaf),
            (300.0, 574.0, 1.35, Ramp::Pine),
            (1180.0, 600.0, 1.9, Ramp::BigLeaf),
            (1040.0, 566.0, 1.2, Ramp::Pine),
        ];
        for (x, y, scale, leaf) in big {
            let (x, y) = (at.x(x) as i32, at.y(y) as i32);
            let make = if leaf == Ramp::Pine { pine } else { oak };
            trees.push(make(x, y, scale, leaf, Ramp::BigTrunk, &season));
        }

        let ground = draw_ground(at, h, pond, &trees[behind..], &season);
        let mut front = Canvas::new(w, h);
        draw_hill(&mut front, at, FRONT, &season);

        let blades = grow_grass(at, pond, &ground, &season);
        let flowers = blades
            .iter()
            .filter(|b| b.flower.is_some())
            .map(|b| (b.x as f32, (b.y - b.height) as f32))
            .collect();
        let place = find_places(at, pond, &trees[behind..], &season);
        let mut order: Vec<_> = (behind..trees.len())
            .map(|i| (trees[i].y, Standing::Tree(i)))
            .chain((0..blades.len()).map(|i| (blades[i].y, Standing::Blade(i))))
            .collect();
        order.sort_by_key(|(y, _)| *y);

        let count = (w / 64).max(3);
        let clouds = (0..count)
            .map(|i| {
                let size = 0.6 + hash(i, 20) * 0.6;
                Cloud {
                    sprite: draw_cloud(size, i),
                    x: spread(i, count, w, 21) as f32,
                    y: at.y(40.0 + hash(i, 22) * 170.0) as i32,
                    speed: 0.5 + size * 0.7,
                }
            })
            .collect();
        let falling = (0..w / 45)
            .map(|i| Falling {
                x: 0.0,
                y: 0.0,
                ground: 0.0,
                colour: 0,
                wait: hash(i, 60) * 8.0,
            })
            .collect();

        Self {
            w,
            h,
            hour: 12.0,
            day,
            season,
            covered,
            time: 0.0,
            plain_sky: draw_sky(at, w, h),
            sky: Sky::new(w, at.y(385.0)),
            clouds,
            hills,
            ground,
            front,
            trees,
            behind,
            blades,
            order,
            falling,
            fallen: 0,
            fireflies: Fireflies::new(w, at.y(520.0), at.y(670.0)),
            place,
            flowers,
            hand: Hand::default(),
            life: Life::empty(),
            bugs: Bugs::empty(),
            pond,
            lighter: lighter(),
            frame: Canvas::new(w, h),
        }
    }

    /// Lets the animals and bugs in. The same seed gives the same visitors.
    pub fn wake(&mut self, seed: i32) {
        // A tiny picture has no room for them.
        if self.w < 120 || self.h < 90 {
            return;
        }
        self.life = Life::new(seed, &self.place, self.mood());
        self.bugs = Bugs::new(seed, &self.place);
    }

    /// A click on the bare desktop, in world pixels.
    pub fn click(&mut self, x: f32, y: f32) {
        self.life.click(x, y, &self.place);
    }

    fn mood(&self) -> Mood {
        Mood {
            dark: self.day.darkness(self.hour),
            snow: self.season.snow,
            evening: self.hour > self.day.noon()
                && (-1.2..1.5).contains(&self.day.daylight(self.hour)),
        }
    }

    fn air(&self) -> Air {
        let early = self.hour < self.day.noon();
        let since = self.day.daylight(self.hour);
        Air {
            flowers: self.season.flowers,
            warm: self.season.warm,
            light: 1.0 - self.day.darkness(self.hour),
            morning: if early && (-0.5..3.5).contains(&since) {
                1.0
            } else {
                0.0
            },
        }
    }

    /// Dresses the forest for another day. Clouds and wind carry on.
    pub fn set_day(&mut self, day: Day) {
        if day == self.day {
            return;
        }
        let mut next = World::new(self.w, self.h, self.covered, day);
        next.hour = self.hour;
        next.time = self.time;
        std::mem::swap(&mut next.clouds, &mut self.clouds);
        std::mem::swap(&mut next.sky, &mut self.sky);
        std::mem::swap(&mut next.hand, &mut self.hand);
        std::mem::swap(&mut next.life, &mut self.life);
        std::mem::swap(&mut next.bugs, &mut self.bugs);
        *self = next;
    }

    /// The colours for the picture at this hour.
    pub fn palette(&self) -> Vec<u32> {
        crate::light::palette(&self.day, self.hour)
    }

    /// Moves the world forward. `mouse` is in world pixels, or `None` when the
    /// mouse is not over the desktop.
    pub fn update(&mut self, dt: f32, mouse: Option<(f32, f32)>) {
        let dt = dt.clamp(0.0, 0.05);
        self.time += dt;
        self.sky.update(dt);
        self.fireflies.update(dt, self.time, mouse);
        self.hand.update(dt, mouse);
        let mood = self.mood();
        let butterflies = self.bugs.butterflies(self.air());
        self.life
            .update(dt, &self.place, mood, &self.hand, &butterflies);
        let cat = self.life.pounce();
        self.bugs
            .update(dt, self.time, &self.place, &self.flowers, &self.hand, cat);
        self.drop_leaves(dt);
        for cloud in &mut self.clouds {
            cloud.x += cloud.speed * dt;
            if cloud.x > self.w as f32 {
                cloud.x = -cloud.sprite.w as f32;
            }
        }
        for blade in &mut self.blades {
            let x = blade.x as f32 + 0.5;
            let tall = blade.height as f32;
            let mut target = wind(x, self.time) * tall * 0.35;
            if let Some((mx, my)) = mouse {
                let dx = x - mx;
                let dy = blade.y as f32 - tall * 0.5 - my;
                let near = 1.0 - (dx * dx + dy * dy * 2.0).sqrt() / REACH;
                if near > 0.0 {
                    let side = if dx < 0.0 { -1.0 } else { 1.0 };
                    target += side * tall * 1.5 * near;
                }
            }
            target = target.clamp(-tall, tall);
            blade.speed += ((target - blade.lean) * 90.0 - blade.speed * 9.0) * dt;
            blade.lean += blade.speed * dt;
        }
    }

    fn drop_leaves(&mut self, dt: f32) {
        let s = &self.season;
        let busy = s.turned > 0.3 && s.bare > 0.02 && s.bare < 0.98;
        let oaks: Vec<&Tree> = self.trees.iter().filter(|t| t.autumn.is_some()).collect();
        for leaf in &mut self.falling {
            if leaf.wait > 0.0 {
                leaf.wait -= dt;
                if leaf.wait <= 0.0 && busy && !oaks.is_empty() {
                    self.fallen += 1;
                    let n = self.fallen;
                    let tree = oaks[(hash(n, 61) * oaks.len() as f32) as usize];
                    let wide = tree.height * 0.4;
                    leaf.x = tree.x as f32 + (hash(n, 62) - 0.5) * 2.0 * wide;
                    leaf.y = tree.y as f32 - tree.height * (0.45 + hash(n, 63) * 0.3);
                    leaf.ground = tree.y as f32 + hash(n, 64) * 5.0;
                    let ramp = tree.autumn.unwrap_or(Ramp::Autumn);
                    leaf.colour = ramp.at(0.4 + hash(n, 65) * 0.5);
                } else if leaf.wait <= 0.0 {
                    leaf.wait = 2.0;
                }
                continue;
            }
            let breeze = wind(leaf.x, self.time);
            leaf.x += (breeze * 14.0 + (self.time * 2.4 + leaf.ground).sin() * 5.0) * dt;
            leaf.y += (5.0 + (self.time * 3.1 + leaf.x * 0.2).sin() * 2.5) * dt;
            if leaf.y > leaf.ground {
                leaf.wait = 1.0 + hash(self.fallen, 66) * 7.0;
            }
        }
    }

    /// Draws the world and returns it as palette indexes.
    pub fn draw(&mut self) -> &Canvas {
        let mut f = std::mem::replace(&mut self.frame, Canvas::new(0, 0));
        f.px.copy_from_slice(&self.plain_sky.px);
        let shine = self
            .sky
            .draw(&mut f, &self.plain_sky, &self.day, self.hour, self.time);
        for cloud in &self.clouds {
            f.stamp(&cloud.sprite, cloud.x as i32, cloud.y);
        }
        self.life.draw_flock(&mut f, self.time);
        f.stamp(&self.hills, 0, 0);
        for tree in &self.trees[..self.behind] {
            self.draw_tree(&mut f, tree);
        }
        f.stamp(&self.ground, 0, 0);
        self.draw_water(&mut f, &shine);
        self.life.draw_tracks(&mut f);

        let mut front_drawn = false;
        let front_line = self.h_front();
        let mood = self.mood();
        let mut animals = self.life.order().into_iter().peekable();
        for (y, thing) in &self.order {
            while let Some((_, i)) = animals.next_if(|(feet, _)| feet < y) {
                self.life
                    .draw_animal(&mut f, i, mood, |x| wind(x, self.time));
            }
            if !front_drawn && *y >= front_line {
                f.stamp(&self.front, 0, 0);
                front_drawn = true;
            }
            match *thing {
                Standing::Tree(i) => self.draw_tree(&mut f, &self.trees[i]),
                Standing::Blade(i) => {
                    // Animals press down the grass right in front of them.
                    let b = &self.blades[i];
                    if b.ramp != Ramp::Meadow || !self.life.presses(b.x, b.y) {
                        draw_blade(&mut f, b);
                    }
                }
            }
        }
        if !front_drawn {
            f.stamp(&self.front, 0, 0);
        }
        for leaf in self.falling.iter().filter(|l| l.wait <= 0.0) {
            let (x, y) = (leaf.x as i32, leaf.y as i32);
            f.set(x, y, leaf.colour);
            if (self.time * 3.0 + leaf.ground).sin() > 0.0 {
                f.set(x + 1, y, leaf.colour);
            }
        }
        let out = self.season.warm * self.day.darkness(self.hour);
        self.fireflies.draw(&mut f, self.time, out);
        let air = self.air();
        self.bugs.draw(&mut f, self.time, air, &self.hand);
        self.life.draw_stick(&mut f);
        self.life.draw_hearts(&mut f);
        self.frame = f;
        &self.frame
    }

    /// The highest point of the front hill.
    fn h_front(&self) -> i32 {
        let first = self.front.px.iter().position(|&c| c != CLEAR);
        first.map_or(self.h, |i| i as i32 / self.w)
    }

    fn draw_tree(&self, f: &mut Canvas, tree: &Tree) {
        let t = self.time;
        let gust = wind(tree.x as f32, t);
        for part in &tree.parts {
            let wobble = if part.leaves {
                (t * 1.1 + part.phase).sin() * gust * 0.8
            } else {
                0.0
            };
            for sy in 0..part.sprite.h {
                let y = tree.y + part.dy + sy;
                let up = ((tree.y - y) as f32 / tree.height).clamp(0.0, 1.0);
                let shift = (gust * tree.sway * up.powf(1.5) + wobble * up).round() as i32;
                let x = tree.x + part.dx + shift;
                f.stamp_row(&part.sprite, sy, x, y, |px, c| {
                    // Waves of light run through the leaves with the wind.
                    let spot = hash((px - shift) >> 1, y >> 1);
                    let wave = (px as f32 * 0.16 - y as f32 * 0.07 - t * 1.7).sin();
                    if part.leaves && wave * gust + spot * 0.6 > 1.0 {
                        self.lighter[c as usize]
                    } else {
                        c
                    }
                });
            }
        }
    }

    fn draw_water(&self, f: &mut Canvas, shine: &Shine) {
        let t = self.time;
        let pond = self.pond;
        // The light of the moon or a low sun lies on the water as a path.
        let side = pond.rx * 0.6;
        let path = shine.x.clamp(pond.x - side, pond.x + side);
        let ice = ((self.season.snow - 0.2) / 0.8).max(0.0);
        f.ellipse((pond.x, pond.y), (pond.rx, pond.ry), |x, y, u, v| {
            let edge = (u * u + v * v).sqrt();
            let rim = 1.0 - ice * 0.55 + (noise(x as f32 / 7.0, y as f32 / 2.5) - 0.5) * 0.3;
            if ice > 0.0 && edge > rim {
                let crack = hash((x + y * 2) >> 2, y) > 0.9;
                let light = if crack {
                    0.0
                } else {
                    0.6 + dither(x, y) * 0.5 - v * 0.2
                };
                return Ramp::Ice.at(light);
            }
            // Each row of glints drifts at its own speed and slowly changes.
            let drift = t * (1.5 + hash(y, 30) * 2.5) * if y & 1 == 0 { 1.0 } else { -1.0 };
            let cell = (x as f32 + drift).floor() as i32 >> 3;
            let blink = (t * 0.9 + hash(cell, y + 40) * TAU).sin();
            let glint = hash(cell, y);
            let lit = (1.0 - (x as f32 - path).abs() / 13.0).max(0.0) * shine.strength;
            if (glint > 0.93 || hash(cell, y + 90) < lit * 0.9) && blink > -lit {
                Ramp::Glint.at(1.0)
            } else if glint > 0.78 && blink > -0.4 {
                Ramp::Glint.at(0.0)
            } else {
                let swell = (t * 0.8 + y as f32 * 0.9 + x as f32 * 0.05).sin() * 0.08;
                Ramp::Water.at(0.45 - v * 0.35 + dither(x, y) * 0.2 + swell)
            }
        });
    }
}

/// Wind strength at a spot, from 0.0 (still) to about 1.0 (strong gust).
fn wind(x: f32, t: f32) -> f32 {
    let gust = (t * 0.45 - x * 0.018).sin() * 0.5 + 0.5;
    let slow = (t * 0.11).sin() * 0.5 + 0.5;
    let flutter = (t * 2.6 - x * 0.11).sin() * 0.12;
    (0.12 + gust * gust * (0.4 + slow * 0.5) + flutter).max(0.0)
}

/// Spreads things evenly over the width, with a little disorder.
fn spread(i: i32, count: i32, w: i32, salt: i32) -> i32 {
    let step = w as f32 / count as f32;
    ((i as f32 + 0.5 + (hash(i, salt) - 0.5) * 0.7) * step) as i32
}

/// Where animals can walk, drink, sleep and sit.
fn find_places(at: Layout, pond: Pond, trees: &[Tree], season: &Season) -> Place {
    let line = |hill: Hill| (0..at.w).map(move |x| at.ridge(hill, x));
    let top = line(MEADOW).fold(0.0, f32::max) + 5.0;
    let bottom = line(FRONT).fold(f32::INFINITY, f32::min) - 1.0;
    let leafy = season.bare < 0.3;
    Place {
        w: at.w as f32,
        top,
        bottom: bottom.max(top + 1.0),
        pond: (pond.x, pond.y, pond.rx, pond.ry),
        beds: [
            (430.0, 594.0),
            (215.0, 604.0),
            (275.0, 622.0),
            (1100.0, 604.0),
        ]
        .map(|(x, y)| (at.x(x), at.y(y)))
        .to_vec(),
        perches: trees
            .iter()
            .filter(|t| t.autumn.is_none() || leafy)
            .map(|t| Perch {
                x: t.x as f32,
                y: t.y as f32 + 1.0,
                height: t.height - 2.0,
                sway: t.sway,
            })
            .collect(),
        horizon: at.y(385.0),
    }
}

fn draw_sky(at: Layout, w: i32, h: i32) -> Canvas {
    let mut c = Canvas::new(w, h);
    let low = at.y(416.0);
    for y in 0..h {
        for x in 0..w {
            c.set(x, y, Ramp::Sky.at(y as f32 / low + dither(x, y) * 0.13));
        }
    }
    c
}

fn draw_cloud(size: f32, seed: i32) -> Canvas {
    let (w, h) = ((40.0 * size) as i32 + 2, (21.0 * size) as i32 + 2);
    let mut c = Canvas::new(w, h);
    let lean = 0.85 + hash(seed, 23) * 0.3;
    let puffs = [
        (13.0 * lean, 9.5, 8.0, 6.5),
        (25.5 * lean, 8.5, 9.5, 8.0),
        (20.0, 15.0, 19.0, 5.5),
    ];
    for (x, y, rx, ry) in puffs {
        c.ellipse(
            (x * size, y * size),
            (rx * size, ry * size),
            |px, py, _, _| {
                let down = py as f32 / h as f32;
                Ramp::Cloud.at(1.05 - down * 0.95 + dither(px, py) * 0.2)
            },
        );
    }
    c
}

fn draw_hill(c: &mut Canvas, at: Layout, hill: Hill, season: &Season) {
    for x in 0..c.w {
        let top = at.ridge(hill, x);
        for y in top as i32..c.h {
            let down = (y as f32 - top) / hill.depth;
            // Snow lies in patches, and a little more on the top of a hill.
            let patch = noise(x as f32 / 13.0 + hill.phase * 9.0, y as f32 / 3.5);
            let cover = patch + dither(x, y) * 0.14 - (0.15 - down * 0.5).max(0.0);
            if season.snow > 0.0 && cover < season.snow * 0.66 {
                let light = 0.85 - down * 0.35 + dither(x, y) * 0.3;
                c.set(x, y, Ramp::Snow.at(light));
                continue;
            }
            let light = if down < 0.05 {
                1.0
            } else {
                0.85 - down * 0.8 + dither(x, y) * 0.3 + (hash(x >> 2, y) - 0.5) * 0.12
            };
            // The darkest meadow colour is kept for shadows and grass.
            let light = if hill.ramp == Ramp::Meadow {
                light.max(0.2)
            } else {
                light
            };
            c.set(x, y, hill.ramp.at(light));
        }
    }
}

/// The clearing, with the shadows of the big trees and the edge of the pond.
fn draw_ground(at: Layout, h: i32, pond: Pond, trees: &[Tree], season: &Season) -> Canvas {
    let mut ground = Canvas::new(at.w, h);
    draw_hill(&mut ground, at, MEADOW, season);
    let open = ground.clone();
    let snowy = |x: i32, y: i32| {
        let inside = x >= 0 && y >= 0 && x < open.w && y < open.h;
        inside && Ramp::Snow.has(open.px[(y * open.w + x) as usize])
    };
    for tree in trees {
        let spot = (tree.x as f32, tree.y as f32);
        ground.ellipse(spot, (tree.height * 0.3 + 5.0, 2.8), |x, y, _, _| {
            if snowy(x, y) {
                Ramp::Snow.at(0.0)
            } else {
                Ramp::Shade.at(0.0)
            }
        });
        let Some(ramp) = tree.autumn else { continue };
        for i in 0..90 {
            let n = tree.x * 100 + i;
            if hash(n, 67) < season.litter {
                let side = (hash(n, 68) + hash(n, 69) - 1.0) * tree.height * 0.6;
                let x = tree.x + side as i32;
                let y = tree.y - 3 + (hash(n, 76) * 10.0) as i32;
                if !snowy(x, y) {
                    ground.set(x, y, ramp.at(0.2 + hash(n, 77) * 0.6));
                }
            }
        }
    }
    ground.ellipse(
        (pond.x, pond.y - 0.5),
        (pond.rx + 4.0, pond.ry + 2.0),
        |x, y, _, _| {
            if hash(x >> 1, y + 78) < season.snow * 0.7 {
                Ramp::Snow.at(0.5)
            } else {
                Ramp::Bank.at(if hash(x, y) < 0.3 { 0.0 } else { 1.0 })
            }
        },
    );
    ground
}

fn grow_grass(at: Layout, pond: Pond, ground: &Canvas, season: &Season) -> Vec<Blade> {
    let mut blades = Vec::new();
    let mut add = |x: i32, y: i32, height: i32, ramp: Ramp, flower: Option<u8>| {
        blades.push(Blade {
            x,
            y,
            height,
            ramp,
            flower,
            lean: 0.0,
            speed: 0.0,
        });
    };
    let flower = |seed: i32, chance: f32| {
        (hash(seed, 50) < chance * season.flowers).then(|| Ramp::Petal.at(hash(seed, 51)))
    };

    // Tufts in the clearing: taller and closer together near the viewer.
    for i in 0..at.w * 2 {
        let x = (hash(i, 52) * at.w as f32) as i32;
        let top = at.ridge(MEADOW, x) + 3.0;
        let bottom = at.ridge(FRONT, x);
        let near = hash(i, 53).sqrt();
        let y = top + (bottom - top) * near;
        if pond.covers(x as f32, y, 6.0) {
            continue;
        }
        // Only some tufts are tall enough to look out of the snow.
        let spot = ground.px[(y as i32 * at.w + x) as usize];
        if Ramp::Snow.has(spot) && hash(i, 56) > 0.3 {
            continue;
        }
        let height = 2.0 + near * 3.0 + hash(i, 54) * 2.0;
        for j in 0..1 + (near * 2.5) as i32 {
            let grow = height as i32 - (j & 1);
            let bloom = if j == 0 { flower(i, 0.05) } else { None };
            add(x + j, y as i32, grow, Ramp::Meadow, bloom);
        }
    }
    // A thick edge of tall grass at the front. Snow presses some of it down.
    for x in -2..at.w + 2 {
        if hash(x, 57) < season.snow * 0.4 {
            continue;
        }
        let y = at.ridge(FRONT, x) as i32 + 1;
        let height = 4 + (hash(x, 55) * 9.0) as i32;
        add(x, y, height, Ramp::Front, flower(x + 9000, 0.07));
    }
    blades
}

fn draw_blade(f: &mut Canvas, b: &Blade) {
    let tall = b.height as f32;
    let bend = (b.lean / tall).clamp(-1.0, 1.0);
    let mut last = b.x;
    let mut tip = (b.x, b.y);
    for j in 0..=b.height {
        let up = j as f32 / tall;
        let x = b.x + (b.lean * up.powf(1.5)).round() as i32;
        let y = b.y - (j as f32 * (1.0 - 0.4 * bend * bend)).round() as i32;
        let colour = match b.ramp {
            // Meadow tufts are dark at the foot and bright at the tip.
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
    if let Some(petal) = b.flower {
        let (x, y) = tip;
        for (dx, dy) in [(0, -1), (0, 1), (-1, 0), (1, 0)] {
            f.set(x + dx, y + dy, petal);
        }
        f.set(x, y, Ramp::Autumn.at(0.2));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SUMMER: Day = Day {
        of_year: 190,
        moon: 0.5,
    };

    fn run(world: &mut World, seconds: f32, mouse: Option<(f32, f32)>) {
        for _ in 0..(seconds * 30.0) as i32 {
            world.update(1.0 / 30.0, mouse);
        }
    }

    #[test]
    fn every_pixel_is_painted_on_any_screen() {
        for (w, h, covered) in [(320, 180, 7), (430, 180, 0), (180, 320, 8), (16, 16, 20)] {
            let mut world = World::new(w, h, covered, SUMMER);
            world.wake(1);
            run(&mut world, 1.0, Some((w as f32 / 2.0, h as f32 - 15.0)));
            let frame = world.draw();
            assert_eq!(frame.px.len(), (w * h) as usize);
            assert!(frame.px.iter().all(|&c| c != CLEAR), "{w}x{h} has holes");
        }
    }

    #[test]
    fn every_day_and_hour_can_be_drawn() {
        for of_year in (1..=366).step_by(13) {
            let moon = of_year as f32 / 367.0;
            let mut world = World::new(200, 120, 5, Day { of_year, moon });
            world.wake(of_year);
            for hour in 0..24 {
                world.hour = hour as f32 + 0.5;
                run(&mut world, 0.3, None);
                let colours = world.palette().len();
                let frame = world.draw();
                assert!(frame.px.iter().all(|&c| (c as usize) < colours));
            }
        }
    }

    #[test]
    fn a_new_day_keeps_clouds_and_wind_going() {
        let mut world = World::new(320, 180, 7, SUMMER);
        world.hour = 23.9;
        run(&mut world, 5.0, None);
        let (cloud, time) = (world.clouds[0].x, world.time);
        world.set_day(Day {
            of_year: 191,
            moon: 0.53,
        });
        assert_eq!((world.clouds[0].x, world.time), (cloud, time));
        assert_eq!((world.hour, world.day.of_year), (23.9, 191));
    }

    #[test]
    fn grass_leans_away_from_the_mouse_and_recovers() {
        for of_year in [190, 15] {
            let day = Day { of_year, moon: 0.5 };
            let mut calm = World::new(320, 180, 7, day);
            let mut touched = World::new(320, 180, 7, day);
            let mouse = (160.0, 166.0);
            run(&mut calm, 3.0, None);
            run(&mut touched, 3.0, Some(mouse));
            let push = |a: &World, b: &World, side: f32| -> f32 {
                a.blades
                    .iter()
                    .zip(&b.blades)
                    .filter(|(a, _)| (a.x as f32 - mouse.0 - side * 6.0).abs() < 4.0)
                    .filter(|(a, _)| a.ramp == Ramp::Front)
                    .map(|(a, b)| a.lean - b.lean)
                    .sum()
            };
            assert!(push(&touched, &calm, 1.0) > 5.0);
            assert!(push(&touched, &calm, -1.0) < -5.0);
            run(&mut calm, 4.0, None);
            run(&mut touched, 4.0, None);
            assert!(push(&touched, &calm, 1.0).abs() < 0.1);
        }
    }

    #[test]
    fn the_world_moves_and_stays_steady_for_hours() {
        let mut world = World::new(320, 180, 7, SUMMER);
        world.wake(5);
        let first = world.draw().px.clone();
        run(&mut world, 2.0, None);
        assert_ne!(first, world.draw().px);
        world.time = 6.0 * 3600.0;
        run(&mut world, 60.0, None);
        let steady = |b: &Blade| b.lean.abs() <= b.height as f32 * 1.5;
        assert!(world.blades.iter().all(steady));
        assert!(world.draw().px.iter().all(|&c| c != CLEAR));
    }
}
