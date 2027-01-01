//! Colours and the small drawing helpers everything in the world is made with.
//!
//! The world is drawn in palette indexes, not colours, so light and seasons can
//! later change the whole picture by swapping the palette.

/// Marks a pixel that shows whatever is behind it.
pub const CLEAR: u8 = 255;

/// A list of colours from dark to light.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ramp {
    Sky,
    Halo,
    Sun,
    Cloud,
    Far,
    Mid,
    Near,
    Meadow,
    Front,
    BackPine,
    BackTrunk,
    Leaf,
    BigLeaf,
    Autumn,
    Pine,
    Trunk,
    BigTrunk,
    Bank,
    Water,
    Glint,
    Petal,
    Shade,
    Red,
    Gold,
    Snow,
    Ice,
    Star,
    Moon,
    Firefly,
    Deer,
    Rabbit,
    WhiteRabbit,
    BlueBird,
    Robin,
    Detail,
    Wing,
    Dragonfly,
    Snail,
    Fox,
    Cat,
    Dog,
    Lush,
    Storm,
    Wood,
    Tool,
    Dry,
    Mist,
    Rainbow,
    Drop,
}

const RAMPS: [&[u32]; 49] = [
    &[0x4f9fd0, 0x6db8dc, 0x90cde4, 0xb4dfe6, 0xd8eee0, 0xf2f3d6],
    &[0xcfe8dc, 0xf7ecb0],
    &[0xffd75e],
    &[0xb9d3e2, 0xdcebf0, 0xf6fafa, 0xffffff],
    &[0x5d93a3, 0x74a9b0, 0x8fbfbd],
    &[0x3f7f7c, 0x52958a, 0x6aab98],
    &[0x4d8a45, 0x62a04c, 0x7cb956],
    &[0x6b9e41, 0x7fb04a, 0x93c253, 0xa9d160, 0xbfde72],
    &[0x1f5232, 0x2b6a38, 0x3a8340, 0x5ba548, 0x86c658],
    &[0x235a5c, 0x2f706b, 0x43897b],
    &[0x35504f, 0x466460],
    &[0x245238, 0x34703f, 0x4d9148, 0x74b353],
    &[0x1f4a33, 0x2d6a3b, 0x459146, 0x6db551, 0x98d060],
    &[0x94401f, 0xc4662a, 0xe58f39, 0xf6b953, 0xfddc83],
    &[0x173f40, 0x22594f, 0x33775f, 0x4f9a70],
    &[0x4f3226, 0x714a31, 0x936541],
    &[0x43291f, 0x633f2b, 0x85583a, 0xa5764b],
    &[0x8a6b3f, 0xa5834c],
    &[0x2b6ea0, 0x3786b4, 0x4aa2c6, 0x74c3d6],
    &[0x9fdde2, 0xe9fbf4],
    &[0xef6f5e, 0xffd75e, 0xffffff, 0xc98be0],
    &[0x6b9e41],
    &[0x6e1f28, 0x9c2f2e, 0xc8483a, 0xe26d4b, 0xf09a6a],
    &[0x8f6a1c, 0xbd9128, 0xe0b63a, 0xf3d35c, 0xfbe88f],
    &[0x9db6d3, 0xc3d6e8, 0xe4eef7, 0xffffff],
    &[0x86b2cf, 0xaccfe1, 0xd3e9f1],
    &[0x7fa3cf, 0xbdd3ea, 0xffffff],
    &[0xcfccb4, 0xf4f1d8],
    &[0x9c9a3c, 0xfff3a0],
    &[0x4b2c20, 0x8a4f2c, 0xb8703a, 0xd8954f, 0xf6e3c0],
    &[0x85634a, 0xa98462, 0xc09b76, 0xdcc3a2, 0xf8f1e4],
    &[0x9fabc0, 0xcdd6e4, 0xe0e6ef, 0xf8fafc, 0xffffff],
    &[0x24508a, 0x2b5b96, 0x3f7fc4, 0xf2b184],
    &[0x5c3f2c, 0x6a4a33, 0x8f6a4a, 0xe0603a],
    // Eye, pink, beak, heart, ladybug.
    &[0x2a1a18, 0xe9a7a0, 0xf0b83a, 0xe2556b, 0xd0342c],
    &[0xf2a63a, 0xfbf7ea, 0x6fa8ec, 0xf3c33a],
    &[0x1f6f72, 0x2f9c9a, 0xdff4f4],
    &[0x8a5a34, 0xc08a54, 0xd9c6a0],
    &[0x3a2420, 0xa8481f, 0xd8672a, 0xee8a42, 0xfbeedd],
    &[0x3a3a44, 0x5d5f6b, 0x8d8f98, 0xa9abb3, 0xf1efe9],
    &[0x7a4b2c, 0x9a7040, 0xc99a5b, 0xe3bd80, 0xf8efdc],
    &[0x4a9638, 0x5fab44, 0x74bd4e, 0x8bcf5a, 0xa4de6c],
    &[0x5f6f86, 0x7d8ca3, 0x9aa8bb, 0xb9c5d3],
    &[
        0x43291f, 0x633f2b, 0x85583a, 0xb98b58, 0xc99a66, 0xd9b27c, 0xf6dca0,
    ],
    // White, pale blue, blue, green, dark green, brown, orange, dark orange,
    // steel, dark steel, yellow, red.
    &[
        0xffffff, 0xb9d3e2, 0x3786b4, 0x459146, 0x2d6a3b, 0x633f2b, 0xe58f39, 0xc4662a, 0xc3cdd8,
        0x8b98a8, 0xffd75e, 0x94401f,
    ],
    &[0x94833f, 0xab984b, 0xc0ad59, 0xd2c26c, 0xe3d688],
    &[0xb4c8cf, 0xcddcdf, 0xe4edeb],
    &[0xe0645c, 0xf0a050, 0xf5dc6a, 0x7cc46a, 0x5aa0d8, 0x9a7cc8],
    &[0x7fb2cf, 0xa9d0e0, 0xcfe6ec],
];

/// Index of the first colour of each ramp.
const START: [u8; RAMPS.len()] = {
    let mut start = [0; RAMPS.len()];
    let mut i = 1;
    while i < RAMPS.len() {
        start[i] = start[i - 1] + RAMPS[i - 1].len() as u8;
        i += 1;
    }
    start
};

impl Ramp {
    /// Picks a colour: 0.0 is the darkest, 1.0 the lightest.
    pub fn at(self, light: f32) -> u8 {
        let len = RAMPS[self as usize].len();
        let step = (light * len as f32).floor().clamp(0.0, len as f32 - 1.0);
        START[self as usize] + step as u8
    }

    /// The colour with this number, counted from the darkest.
    pub fn nth(self, i: usize) -> u8 {
        self.range().nth(i).expect("no such colour") as u8
    }

    /// The place of this ramp's colours in the palette.
    pub fn range(self) -> std::ops::Range<usize> {
        let start = START[self as usize] as usize;
        start..start + RAMPS[self as usize].len()
    }

    pub fn has(self, colour: u8) -> bool {
        self.range().contains(&(colour as usize))
    }
}

/// Every colour in index order, as 0x00RRGGBB.
pub fn palette() -> Vec<u32> {
    RAMPS.concat()
}

/// For each colour, the next lighter one in its own ramp.
pub fn lighter() -> Vec<u8> {
    let mut out = Vec::new();
    for ramp in RAMPS {
        for i in 0..ramp.len() {
            let next = if i + 1 < ramp.len() { 1 } else { 0 };
            out.push(out.len() as u8 + next);
        }
    }
    out
}

/// A steady random number from 0.0 to 1.0 for a spot.
pub fn hash(x: i32, y: i32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
    ((h ^ (h >> 15)) & 0xFF_FFFF) as f32 / 0x100_0000 as f32
}

/// Smooth random hills and valleys from 0.0 to 1.0.
pub fn noise(x: f32, y: f32) -> f32 {
    let (ix, iy) = (x.floor() as i32, y.floor() as i32);
    let ease = |t: f32| t * t * (3.0 - 2.0 * t);
    let (u, v) = (ease(x - x.floor()), ease(y - y.floor()));
    let mix = |a: f32, b: f32, t: f32| a + (b - a) * t;
    mix(
        mix(hash(ix, iy), hash(ix + 1, iy), u),
        mix(hash(ix, iy + 1), hash(ix + 1, iy + 1), u),
        v,
    )
}

/// The same as `noise`, but quick for many places with the same `y`.
pub struct NoiseRow {
    iy: i32,
    v: f32,
    /// The corners between which the last place was.
    cell: Option<i32>,
    left: f32,
    right: f32,
}

impl NoiseRow {
    pub fn new(y: f32) -> Self {
        let v = y - y.floor();
        Self {
            iy: y.floor() as i32,
            v: v * v * (3.0 - 2.0 * v),
            cell: None,
            left: 0.0,
            right: 0.0,
        }
    }

    pub fn at(&mut self, x: f32) -> f32 {
        let ix = x.floor() as i32;
        if self.cell != Some(ix) {
            let edge = |x: i32| {
                let (a, b) = (hash(x, self.iy), hash(x, self.iy + 1));
                a + (b - a) * self.v
            };
            (self.left, self.right) = (edge(ix), edge(ix + 1));
            self.cell = Some(ix);
        }
        let t = x - x.floor();
        self.left + (self.right - self.left) * (t * t * (3.0 - 2.0 * t))
    }
}

/// A row of random numbers. The same seed gives the same row.
pub struct Dice {
    seed: i32,
    count: i32,
}

impl Dice {
    pub fn new(seed: i32) -> Self {
        Self { seed, count: 0 }
    }

    /// A number from `a` to `b`.
    pub fn roll(&mut self, a: f32, b: f32) -> f32 {
        self.count = self.count.wrapping_add(1);
        a + (b - a) * hash(self.count, self.seed)
    }

    pub fn chance(&mut self, part: f32) -> bool {
        self.roll(0.0, 1.0) < part
    }
}

/// Ordered dither value from -0.5 to 0.5.
pub fn dither(x: i32, y: i32) -> f32 {
    const BAYER: [u8; 16] = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];
    (BAYER[((y & 3) * 4 + (x & 3)) as usize] as f32 + 0.5) / 16.0 - 0.5
}

#[derive(Clone)]
pub struct Canvas {
    pub w: i32,
    pub h: i32,
    pub px: Vec<u8>,
}

impl Canvas {
    pub fn new(w: i32, h: i32) -> Self {
        Self {
            w,
            h,
            px: vec![CLEAR; (w * h) as usize],
        }
    }

    pub fn set(&mut self, x: i32, y: i32, c: u8) {
        if x >= 0 && y >= 0 && x < self.w && y < self.h {
            self.px[(y * self.w + x) as usize] = c;
        }
    }

    /// Draws another canvas on top with its top left corner at `x`, `y`.
    pub fn stamp(&mut self, src: &Canvas, x: i32, y: i32) {
        for sy in 0..src.h {
            self.stamp_row(src, sy, x, y + sy, |_, c| c);
        }
    }

    /// Draws one row of another canvas, with a chance to change each colour.
    pub fn stamp_row(
        &mut self,
        src: &Canvas,
        sy: i32,
        x: i32,
        y: i32,
        mut recolour: impl FnMut(i32, u8) -> u8,
    ) {
        if y < 0 || y >= self.h {
            return;
        }
        let from = (-x).max(0);
        let to = (self.w - x).min(src.w);
        if from >= to {
            return;
        }
        let row = (sy * src.w) as usize;
        let source = &src.px[row + from as usize..row + to as usize];
        let start = (y * self.w + x + from) as usize;
        let target = &mut self.px[start..start + source.len()];
        for (i, (to, &c)) in target.iter_mut().zip(source).enumerate() {
            let new = recolour(x + from + i as i32, c);
            *to = if c == CLEAR { *to } else { new };
        }
    }

    /// Calls `f(x, y, u, v)` for each pixel in an ellipse, with `u` and `v` from -1 to 1.
    pub fn ellipse(
        &mut self,
        (cx, cy): (f32, f32),
        (rx, ry): (f32, f32),
        f: impl Fn(i32, i32, f32, f32) -> u8,
    ) {
        for y in (cy - ry).floor() as i32..=(cy + ry).ceil() as i32 {
            for x in (cx - rx).floor() as i32..=(cx + rx).ceil() as i32 {
                let u = (x as f32 + 0.5 - cx) / rx;
                let v = (y as f32 + 0.5 - cy) / ry;
                if u * u + v * v < 1.0 {
                    self.set(x, y, f(x, y, u, v));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quick_noise_is_the_same_noise() {
        for y in [-3.2, 0.0, 7.7] {
            let mut row = NoiseRow::new(y);
            for i in 0..400 {
                let x = i as f32 * 0.07 - 9.0;
                assert!((row.at(x) - noise(x, y)).abs() < 0.0001);
            }
        }
    }

    #[test]
    fn ramps_stay_inside_their_own_colours() {
        let all = palette();
        assert!(all.len() < CLEAR as usize);
        assert_eq!(all[Ramp::Leaf.at(-5.0) as usize], 0x245238);
        assert_eq!(all[Ramp::Leaf.at(5.0) as usize], 0x74b353);
        assert_eq!(all[Ramp::Shade.at(0.5) as usize], 0x6b9e41);
    }

    #[test]
    fn lighter_stops_at_the_lightest() {
        let next = lighter();
        assert_eq!(next[Ramp::Leaf.at(0.0) as usize], Ramp::Leaf.at(0.3));
        assert_eq!(next[Ramp::Leaf.at(1.0) as usize], Ramp::Leaf.at(1.0));
    }
}
