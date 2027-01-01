//! The colours of the whole picture for an hour and a season.

use crate::art::{self, Ramp};
use crate::clock::Day;

#[derive(Clone, Copy)]
struct Look {
    sky: [u32; 6],
    halo: [u32; 2],
    sun: u32,
    glint: [u32; 2],
    /// What the light does to everything that does not shine by itself.
    tint: [f32; 3],
    grey: f32,
    lift: [f32; 3],
    cloud: f32,
    /// Extra light on animals, so that they can be found in the dark.
    fur: f32,
    /// The same as `tint`, for white things: snow, ice and petals.
    white: [f32; 3],
}

const DAY: Look = Look {
    sky: [0x4f9fd0, 0x6db8dc, 0x90cde4, 0xb4dfe6, 0xd8eee0, 0xf2f3d6],
    halo: [0xcfe8dc, 0xf7ecb0],
    sun: 0xffd75e,
    glint: [0x9fdde2, 0xe9fbf4],
    tint: [1.0, 1.0, 1.0],
    grey: 0.0,
    lift: [0.0, 0.0, 0.0],
    cloud: 1.0,
    fur: 1.0,
    white: [1.0, 1.0, 1.0],
};

const DAWN: Look = Look {
    sky: [0x5b86bf, 0x86a3cf, 0xb6b9d6, 0xe3c3cf, 0xf7d3bd, 0xfce6bf],
    halo: [0xf6d6bd, 0xffeab8],
    sun: 0xffc46b,
    glint: [0xf0cfc4, 0xfff2d8],
    tint: [0.90, 0.80, 0.84],
    grey: 0.12,
    lift: [6.0, 4.0, 8.0],
    cloud: 1.0,
    fur: 1.0,
    white: [0.94, 0.86, 0.90],
};

const DUSK: Look = Look {
    sky: [0x3f5b96, 0x6f6fa8, 0xb57fa0, 0xe8928a, 0xf6b184, 0xfbd49a],
    halo: [0xf3a27c, 0xffd08a],
    sun: 0xff9a4d,
    glint: [0xf3b78e, 0xffe7bd],
    tint: [0.92, 0.70, 0.68],
    grey: 0.1,
    lift: [6.0, 0.0, 10.0],
    cloud: 1.0,
    fur: 1.0,
    white: [0.92, 0.72, 0.74],
};

const NIGHT: Look = Look {
    sky: [0x101d45, 0x16285a, 0x1f3870, 0x2b4b85, 0x3c6299, 0x527dab],
    halo: [0x3c6299, 0x527dab],
    sun: 0xff9a4d,
    glint: [0x8fb8dc, 0xeef4e6],
    tint: [0.34, 0.50, 0.80],
    grey: 0.35,
    lift: [4.0, 10.0, 26.0],
    cloud: 0.55,
    fur: 1.25,
    white: [0.44, 0.55, 0.66],
};

/// Grass colours in the middle of winter.
const PALE: [(Ramp, &[u32]); 4] = [
    (
        Ramp::Meadow,
        &[0x8a8a55, 0x9c9a62, 0xaca971, 0xbbb780, 0xcac692],
    ),
    (
        Ramp::Front,
        &[0x4a5238, 0x5f6643, 0x77794e, 0x938f60, 0xb0a878],
    ),
    (Ramp::Near, &[0x6f7f55, 0x839062, 0x98a171]),
    (Ramp::Shade, &[0x8a8a55]),
];

fn split(c: u32) -> [f32; 3] {
    [16, 8, 0].map(|s| (c >> s & 255) as f32)
}

fn join(c: [f32; 3]) -> u32 {
    c.iter()
        .fold(0, |all, v| all << 8 | v.round().clamp(0.0, 255.0) as u32)
}

fn mix(a: u32, b: u32, t: f32) -> u32 {
    let (a, b) = (split(a), split(b));
    join([0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t))
}

fn blend(a: &Look, b: &Look, t: f32) -> Look {
    let t = t.clamp(0.0, 1.0);
    let t = t * t * (3.0 - 2.0 * t);
    let num = |a: f32, b: f32| a + (b - a) * t;
    Look {
        sky: std::array::from_fn(|i| mix(a.sky[i], b.sky[i], t)),
        halo: std::array::from_fn(|i| mix(a.halo[i], b.halo[i], t)),
        sun: mix(a.sun, b.sun, t),
        glint: std::array::from_fn(|i| mix(a.glint[i], b.glint[i], t)),
        tint: std::array::from_fn(|i| num(a.tint[i], b.tint[i])),
        grey: num(a.grey, b.grey),
        lift: std::array::from_fn(|i| num(a.lift[i], b.lift[i])),
        cloud: num(a.cloud, b.cloud),
        fur: num(a.fur, b.fur),
        white: std::array::from_fn(|i| num(a.white[i], b.white[i])),
    }
}

/// Clouds take the colour out of the light. `flash` is far lightning.
#[derive(Clone, Copy, Default)]
pub struct Gloom {
    pub clouds: f32,
    pub thunder: f32,
    pub flash: f32,
}

fn overcast(look: &mut Look, g: Gloom) {
    let dim = 1.0 - g.clouds * 0.2 - g.thunder * 0.16;
    for c in &mut look.sky {
        let v = split(*c);
        let grey = v[0] * 0.3 + v[1] * 0.59 + v[2] * 0.11;
        let cold = join([grey * 0.84 * dim, grey * 0.92 * dim, grey * dim]);
        // Dark skies keep more of their blue.
        let fade = (0.15 + grey / 255.0).min(0.85);
        *c = mix(mix(*c, cold, g.clouds * fade), 0xcfd8ea, g.flash * 0.3);
    }
    for c in &mut look.glint {
        *c = mix(*c, look.sky[3], g.clouds * 0.35);
    }
    for tint in look.tint.iter_mut().chain(&mut look.white) {
        *tint *= dim;
    }
    look.tint[0] *= 1.0 - g.clouds * 0.06;
    look.grey += g.clouds * 0.2;
    look.cloud *= 1.0 - g.clouds * 0.12;
}

/// Every colour in index order for this moment, as 0x00RRGGBB.
pub fn palette(day: &Day, hour: f32, gloom: Gloom) -> Vec<u32> {
    let glow = if hour < day.noon() { DAWN } else { DUSK };
    let light = day.daylight(hour);
    let mut look = if light < 0.2 {
        blend(&NIGHT, &glow, (light + 1.3) / 1.2)
    } else {
        blend(&glow, &DAY, (light - 0.4) / 1.5)
    };

    overcast(&mut look, gloom);

    let mut all = art::palette();
    let wither = day.season().wither * 0.9;
    for (ramp, pale) in PALE {
        for (c, p) in all[ramp.range()].iter_mut().zip(pale) {
            *c = mix(*c, *p, wither);
        }
    }
    for (i, c) in all.iter_mut().enumerate() {
        let shines = [
            Ramp::Star,
            Ramp::Moon,
            Ramp::Firefly,
            Ramp::Wood,
            Ramp::Tool,
        ];
        if shines.iter().any(|r| r.has(i as u8)) {
            continue;
        }
        let v = split(*c);
        let grey = v[0] * 0.3 + v[1] * 0.59 + v[2] * 0.11;
        let white = [Ramp::Snow, Ramp::Ice, Ramp::Petal, Ramp::WhiteRabbit];
        let white = white.iter().any(|r| r.has(i as u8));
        let fur = [
            Ramp::Deer,
            Ramp::Rabbit,
            Ramp::WhiteRabbit,
            Ramp::BlueBird,
            Ramp::Robin,
            Ramp::Fox,
            Ramp::Cat,
            Ramp::Dog,
        ];
        let fur = fur.iter().any(|r| r.has(i as u8));
        let tint = if white || fur { look.white } else { look.tint };
        let dim = if fur {
            look.fur
        } else if Ramp::Cloud.has(i as u8) || Ramp::Storm.has(i as u8) {
            look.cloud
        } else {
            1.0
        };
        *c = join(
            [0, 1, 2].map(|k| (v[k] + (grey - v[k]) * look.grey) * tint[k] * dim + look.lift[k]),
        );
    }
    all[Ramp::Sky.range()].copy_from_slice(&look.sky);
    all[Ramp::Halo.range()].copy_from_slice(&look.halo);
    all[Ramp::Sun.range()].copy_from_slice(&[look.sun]);
    all[Ramp::Glint.range()].copy_from_slice(&look.glint);
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summer_noon_keeps_the_plain_colours() {
        let clear = palette(&Day::from_date(2027, 7, 1), 12.5, Gloom::default());
        assert_eq!(clear, art::palette());
    }

    #[test]
    fn light_never_jumps() {
        for month in [1, 4, 7, 10] {
            let day = Day::from_date(2027, month, 1);
            for minute in 0..24 * 60 {
                let a = palette(&day, minute as f32 / 60.0, Gloom::default());
                let b = palette(&day, ((minute + 1) % 1440) as f32 / 60.0, Gloom::default());
                for (a, b) in a.iter().zip(&b) {
                    let (a, b) = (split(*a), split(*b));
                    let step = (0..3).map(|i| (a[i] - b[i]).abs()).fold(0.0, f32::max);
                    assert!(step < 8.0, "month {month}, minute {minute}: {step}");
                }
            }
        }
    }
}
