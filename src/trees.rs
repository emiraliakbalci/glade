//! Trees, and how the season dresses them.

use crate::art::{CLEAR, Canvas, Ramp, hash};
use crate::clock::Season;

/// One piece of a tree. Pieces sway a little apart from each other.
pub struct Part {
    pub sprite: Canvas,
    /// Offset of the sprite from the foot of the tree.
    pub dx: i32,
    pub dy: i32,
    pub leaves: bool,
    pub phase: f32,
}

pub struct Tree {
    pub x: i32,
    pub y: i32,
    pub height: f32,
    /// How many pixels the top moves in a strong wind.
    pub sway: f32,
    /// Autumn colour, for trees that lose their leaves.
    pub autumn: Option<Ramp>,
    pub parts: Vec<Part>,
}

/// The round bunches of leaves of an oak: middle and size.
const BLOBS: [(f32, f32, f32, f32); 4] = [
    (-38.0, -116.0, 40.0, 32.0),
    (36.0, -112.0, 42.0, 33.0),
    (0.0, -146.0, 50.0, 40.0),
    (0.0, -108.0, 44.0, 26.0),
];

/// Puts snow on everything that faces up.
fn snow_on_top(c: &mut Canvas, depth: f32, salt: i32) {
    if depth <= 0.0 {
        return;
    }
    for x in 0..c.w {
        let limit = depth * (0.6 + 0.8 * hash((x + salt) >> 1, 70));
        let mut down = 0;
        for y in 0..c.h {
            let i = (y * c.w + x) as usize;
            if c.px[i] == CLEAR {
                down = 0;
                continue;
            }
            let d = down as f32;
            if d + hash(x + salt, down + 71) * 0.9 < limit {
                c.px[i] = Ramp::Snow.at(0.95 - d / (depth + 1.0) * 0.6);
            }
            down += 1;
        }
    }
}

pub fn pine(x: i32, y: i32, scale: f32, leaf: Ramp, trunk: Ramp, season: &Season) -> Tree {
    let s = scale / 4.0;
    let mut foot = Limbs::new(s, 30.0);
    foot.trunk(6.0, 30.0, trunk);
    let mut parts = vec![foot.into_part()];
    for i in 0..4 {
        let half = (46.0 - i as f32 * 9.0) * s;
        let bottom = -(22.0 + i as f32 * 32.0) * s;
        let tall = (54.0 * s).ceil() as i32;
        let w = half.ceil() as i32;
        let mut c = Canvas::new(w * 2 + 1, tall);
        for py in 0..tall {
            let down = (py as f32 + 1.0) / tall as f32;
            let reach = half * down;
            for px in -w..=w {
                if px.abs() as f32 > reach {
                    continue;
                }
                let u = px as f32 / half;
                let light = 0.5 + u * 0.38 + (hash(px + x, (py + y) >> 1) - 0.5) * 0.4;
                let light = if down > 0.86 { 0.0 } else { light };
                c.set(px + w, py, leaf.at(light));
            }
        }
        snow_on_top(&mut c, season.snow * 9.0 * scale, x + i * 17);
        parts.push(Part {
            sprite: c,
            dx: -w,
            dy: bottom.round() as i32 - tall,
            leaves: true,
            phase: x as f32 + i as f32 * 0.5,
        });
    }
    Tree {
        x,
        y,
        height: 172.0 * s,
        sway: 2.4 * scale,
        autumn: None,
        parts,
    }
}

pub fn oak(x: i32, y: i32, scale: f32, leaf: Ramp, trunk: Ramp, season: &Season) -> Tree {
    let s = scale / 4.0;
    let autumn = match (hash(x, 72) * 3.0) as i32 {
        0 => Ramp::Gold,
        1 => Ramp::Red,
        _ => Ramp::Autumn,
    };
    // Some trees are early and some are late.
    let late = hash(x, 73) * 0.5;
    let own = |amount: f32| (amount * 1.5 - late).clamp(0.0, 1.0);
    let (turned, bare) = (own(season.turned), own(season.bare));

    let mut wood = Limbs::new(s, 190.0);
    wood.trunk(11.0, 100.0, trunk);
    for (up, angle, len) in [(56.0, -0.72, 46.0), (52.0, 0.74, 44.0), (94.0, 0.08, 30.0)] {
        wood.branch((0.0, -up), angle, len, 9.0, 4, x + up as i32, trunk);
    }
    snow_on_top(&mut wood.canvas, season.snow * 0.55 * scale, x);
    let mut parts = vec![wood.into_part()];

    for (i, (bx, by, rx, ry)) in BLOBS.into_iter().enumerate() {
        if bare >= 1.0 {
            break;
        }
        let (rx, ry) = (rx * s, ry * s);
        let (w, h) = (rx.ceil() as i32, ry.ceil() as i32);
        let mut c = Canvas::new(w * 2, h * 2);
        let salt = x * 7 + i as i32 * 131;
        c.ellipse((w as f32, h as f32), (rx, ry), |px, py, u, v| {
            let bunch = hash((px >> 1) + salt, (py >> 1) + 300);
            if bunch * 0.8 + hash(px + salt, py + 400) * 0.2 < bare {
                return CLEAR;
            }
            let patch = hash((px >> 1) + salt, py >> 1) * 0.3 + hash(px + salt, py) * 0.12;
            let colour = if hash((px >> 2) + salt, (py >> 1) + 500) < turned {
                autumn
            } else {
                leaf
            };
            colour.at(0.32 + u * 0.16 - v * 0.42 + patch)
        });
        parts.push(Part {
            sprite: c,
            dx: (bx * s) as i32 - w,
            dy: (by * s) as i32 - h,
            leaves: true,
            phase: x as f32 + i as f32 * 1.7,
        });
    }
    Tree {
        x,
        y,
        height: 186.0 * s,
        sway: 1.1 * scale,
        autumn: Some(autumn),
        parts,
    }
}

/// A round bush with berries, green all year.
pub fn bush(x: i32, y: i32, scale: f32, season: &Season) -> Tree {
    let mut parts = Vec::new();
    for (i, (bx, by, rx, ry)) in [
        (-5.0, -4.0, 6.0, 4.5),
        (5.0, -4.0, 6.5, 5.0),
        (0.0, -6.5, 7.0, 5.0),
    ]
    .into_iter()
    .enumerate()
    {
        let (rx, ry) = (rx * scale, ry * scale);
        let (w, h) = (rx.ceil() as i32, ry.ceil() as i32);
        let mut c = Canvas::new(w * 2, h * 2);
        let salt = x * 5 + i as i32 * 77;
        c.ellipse((w as f32, h as f32), (rx, ry), |px, py, u, v| {
            if scale > 0.5 && hash(px + salt, py + 600) < 0.08 {
                return Ramp::Detail.nth(4);
            }
            let patch = hash((px >> 1) + salt, py >> 1) * 0.35;
            Ramp::Leaf.at(0.35 + u * 0.16 - v * 0.42 + patch)
        });
        snow_on_top(&mut c, season.snow * 2.2 * scale, salt);
        parts.push(Part {
            sprite: c,
            dx: (bx * scale) as i32 - w,
            dy: (by * scale) as i32 - h,
            leaves: true,
            phase: x as f32 + i as f32,
        });
    }
    Tree {
        x,
        y,
        height: 13.0 * scale,
        sway: 0.6 * scale,
        autumn: None,
        parts,
    }
}

/// Draws the wood of a tree, with the foot in the middle of the bottom row.
struct Limbs {
    canvas: Canvas,
    s: f32,
    mid: i32,
}

impl Limbs {
    fn new(s: f32, tall: f32) -> Self {
        let mid = (84.0 * s).ceil() as i32 + 1;
        Self {
            canvas: Canvas::new(mid * 2 + 1, (tall * s).ceil() as i32),
            s,
            mid,
        }
    }

    fn bark(ramp: Ramp, x: i32, y: i32, u: f32) -> u8 {
        ramp.at(0.5 + u * 0.35 + (hash(x, y >> 2) - 0.5) * 0.3)
    }

    /// A trunk that is wider at the foot.
    fn trunk(&mut self, half: f32, tall: f32, ramp: Ramp) {
        let rows = (tall * self.s).ceil() as i32;
        for row in 0..rows {
            let up = row as f32 / rows as f32;
            let flare = 0.5 + 0.5 * (1.0 - up).powi(3);
            let wide = (half * self.s * flare).round().max(0.0) as i32;
            let y = self.canvas.h - 1 - row;
            for x in -wide..=wide {
                let u = x as f32 / (wide as f32 + 0.5);
                self.canvas.set(x + self.mid, y, Self::bark(ramp, x, y, u));
            }
        }
    }

    /// A branch that splits into smaller ones. It stays inside the leaves, so
    /// that it only shows once they have fallen. Angle 0.0 points up.
    #[allow(clippy::too_many_arguments)]
    fn branch(
        &mut self,
        from: (f32, f32),
        angle: f32,
        len: f32,
        thick: f32,
        splits: i32,
        seed: i32,
        ramp: Ramp,
    ) {
        let (dx, dy) = (angle.sin(), -angle.cos());
        let steps = (len * self.s * 1.5).ceil() as i32 + 1;
        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            let (x, y) = (from.0 + dx * len * t, from.1 + dy * len * t);
            let in_leaves = BLOBS.iter().any(|(bx, by, rx, ry)| {
                let (u, v) = ((x - bx) / (rx * 0.92), (y - by) / (ry * 0.92));
                u * u + v * v < 1.0
            });
            if !in_leaves && y < -88.0 {
                return;
            }
            let wide = ((thick * (1.0 - 0.4 * t)) * self.s).round().max(1.0) as i32;
            let px = (x * self.s).round() as i32 - wide / 2;
            let py = self.canvas.h - 1 + (y * self.s).round() as i32;
            for k in 0..wide {
                let u = (k as f32 + 0.5) / wide as f32 * 2.0 - 1.0;
                let c = Self::bark(ramp, px + k, py, u);
                self.canvas.set(self.mid + px + k, py, c);
            }
        }
        if splits == 0 {
            return;
        }
        let end = (from.0 + dx * len, from.1 + dy * len);
        for (k, side) in [-1.0, 1.0].into_iter().enumerate() {
            let seed = seed * 3 + k as i32 + 1;
            let turn = side * (0.28 + hash(seed, 74) * 0.4);
            let len = len * (0.62 + hash(seed, 75) * 0.22);
            self.branch(end, angle + turn, len, thick * 0.6, splits - 1, seed, ramp);
        }
    }

    fn into_part(self) -> Part {
        Part {
            dx: -self.mid,
            dy: -self.canvas.h + 1,
            sprite: self.canvas,
            leaves: false,
            phase: 0.0,
        }
    }
}
