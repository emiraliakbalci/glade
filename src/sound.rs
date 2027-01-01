//! All the sounds of the forest. Nothing here is a recording: wind and rain
//! are filtered noise, and every song is put together from small parts when
//! it is needed, so nothing repeats exactly.

use std::f32::consts::{PI, TAU};

/// Samples per second.
pub const RATE: u32 = 32_000;
const STEP: f32 = 1.0 / RATE as f32;
/// Loudness and pitch are worked out once for this many samples.
const BLOCK: usize = 32;
const MOST_PARTS: usize = 90;

/// Loudness of the choices Off, Quiet, Normal and Loud.
pub const LEVELS: [f32; 4] = [0.0, 0.4, 0.9, 2.0];

/// A single sound that something in the forest makes.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Voice {
    Dig,
    Pat,
    Plant,
    Treat,
    Splash,
    WheelOpens,
    Wood,
    Thunder,
    Bark,
    Fox,
    Wings,
}

/// A voice and where it comes from: -1.0 is left, 1.0 is right.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Cue {
    pub voice: Voice,
    pub side: f32,
}

/// What can be heard all the time, from 0.0 to 1.0.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Scene {
    pub wind: f32,
    /// Leaves that can rustle.
    pub leaves: f32,
    pub rain: f32,
    /// How much the birds feel like singing.
    pub birds: f32,
    pub crickets: f32,
    pub owls: f32,
    /// Spring, when the cuckoo calls.
    pub spring: bool,
    /// The player's own rain cloud: how strong and where.
    pub pour: (f32, f32),
    /// The cat that is being petted: how strong and where.
    pub purr: (f32, f32),
}

struct Dice(u32);

impl Dice {
    fn next(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0
    }

    /// Between -1.0 and 1.0.
    fn hiss(&mut self) -> f32 {
        self.next() as i32 as f32 / 2_147_483_648.0
    }

    fn roll(&mut self, from: f32, to: f32) -> f32 {
        from + (self.hiss() * 0.5 + 0.5) * (to - from)
    }
}

/// Lets one band of a sound through.
#[derive(Clone, Copy, Default)]
struct Band {
    low: f32,
    band: f32,
}

impl Band {
    /// The setting for a pitch in hertz.
    fn tune(pitch: f32) -> f32 {
        2.0 * (PI * pitch.clamp(20.0, 5200.0) * STEP).sin()
    }

    fn pass(&mut self, input: f32, tuned: f32, width: f32) -> f32 {
        self.low += tuned * self.band;
        let high = input - self.low - width * self.band;
        self.band += tuned * high;
        self.band
    }
}

#[derive(Clone, Copy)]
enum Colour {
    /// A whistle. The number is how strong its overtones are.
    Tone(f32),
    /// Noise. The number is how wide the band is.
    Hiss(f32),
}

/// One small piece of a sound.
#[derive(Clone, Copy)]
struct Part {
    /// Seconds until it starts.
    start: f32,
    length: f32,
    /// Pitch at the start and at the end, in hertz.
    from: f32,
    to: f32,
    gain: f32,
    side: f32,
    /// Seconds until it has its full strength.
    rise: f32,
    /// How fast it dies away. Zero holds it and ends softly.
    fall: f32,
    colour: Colour,
    /// Times per second, and how much the pitch moves.
    wobble: (f32, f32),
    /// Times per second, and how much the loudness moves.
    shake: (f32, f32),
    /// How much comes back from the forest.
    echo: f32,
}

const PART: Part = Part {
    start: 0.0,
    length: 0.1,
    from: 1000.0,
    to: 1000.0,
    gain: 0.1,
    side: 0.0,
    rise: 0.005,
    fall: 0.0,
    colour: Colour::Tone(0.0),
    wobble: (0.0, 0.0),
    shake: (0.0, 0.0),
    echo: 0.2,
};

impl Part {
    fn loudness(&self, t: f32) -> f32 {
        if !(0.0..self.length).contains(&t) {
            return 0.0;
        }
        let soft = |x: f32| {
            let x = x.clamp(0.0, 1.0);
            x * x * (3.0 - 2.0 * x)
        };
        let end = if self.fall > 0.0 {
            (-self.fall * t / self.length).exp() * soft((self.length - t) / 0.006)
        } else {
            soft((self.length - t) / (self.length * 0.4))
        };
        let shake = 1.0 - self.shake.1 * (0.5 + 0.5 * (t * self.shake.0 * TAU).cos());
        self.gain * soft(t / self.rise) * end * shake
    }

    fn pitch(&self, t: f32) -> f32 {
        let way = (t / self.length).clamp(0.0, 1.0);
        let wobble = (t * self.wobble.0 * TAU).sin() * self.wobble.1;
        self.from * (self.to / self.from).powf(way) * (1.0 + wobble)
    }
}

struct Playing {
    part: Part,
    age: f32,
    phase: f32,
    band: Band,
    gain: f32,
}

/// Sound that comes back from between the trees.
struct Echo {
    lines: [Vec<f32>; 4],
    at: [usize; 4],
    dull: [f32; 4],
}

impl Echo {
    fn new() -> Self {
        Self {
            lines: [1543, 1999, 2617, 3301].map(|n| vec![0.0; n]),
            at: [0; 4],
            dull: [0.0; 4],
        }
    }

    fn pass(&mut self, input: f32) -> (f32, f32) {
        let mut out = [0.0; 4];
        for (i, o) in out.iter_mut().enumerate() {
            let old = self.lines[i][self.at[i]];
            self.dull[i] += (old - self.dull[i]) * 0.45;
            *o = self.dull[i];
        }
        let half = out.iter().sum::<f32>() * 0.5;
        for (i, o) in out.iter().enumerate() {
            // The tiny number keeps very quiet sums from getting slow.
            self.lines[i][self.at[i]] = input + (o - half) * 0.74 + 1.0e-15;
            self.at[i] = (self.at[i] + 1) % self.lines[i].len();
        }
        (out[0] + out[2], out[1] + out[3])
    }
}

/// One side of the wind and the rain.
#[derive(Default)]
struct Air {
    deep: f32,
    wind: Band,
    leaves: Band,
    rain: Band,
    rain_low: f32,
}

pub struct Mixer {
    dice: Dice,
    time: f32,
    scene: Scene,
    goal: Scene,
    parts: Vec<Playing>,
    echo: Echo,
    air: [Air; 2],
    purr: Band,
    /// Seconds until the next one.
    until_bird: f32,
    until_owl: f32,
    until_drop: f32,
    crickets: [Cricket; 3],
    /// Loudness now, and where it is going.
    level: f32,
    goal_level: f32,
    /// Seconds for a whole change of loudness.
    slowness: f32,
}

/// Sings for a while and then pauses.
#[derive(Clone, Copy)]
struct Cricket {
    pitch: f32,
    side: f32,
    pace: f32,
    until: f32,
    chirps: i32,
}

impl Mixer {
    pub fn new(seed: u32) -> Self {
        let cricket = |pitch, side, pace, until| Cricket {
            pitch,
            side,
            pace,
            until,
            chirps: 0,
        };
        Self {
            dice: Dice(seed | 1),
            time: (seed % 1000) as f32,
            scene: Scene::default(),
            goal: Scene::default(),
            parts: Vec::new(),
            echo: Echo::new(),
            air: Default::default(),
            purr: Band::default(),
            until_bird: 2.5,
            until_owl: 25.0,
            until_drop: 0.0,
            crickets: [
                cricket(4150.0, -0.6, 0.62, 0.5),
                cricket(4480.0, 0.7, 0.71, 4.0),
                cricket(3890.0, 0.1, 0.83, 9.0),
            ],
            level: 0.0,
            goal_level: 0.0,
            slowness: 1.0,
        }
    }

    pub fn set_scene(&mut self, scene: Scene) {
        self.goal = scene;
    }

    /// Goes to this loudness in about so many seconds.
    pub fn fade(&mut self, level: f32, seconds: f32) {
        self.goal_level = level;
        self.slowness = seconds;
    }

    /// True when nothing can be heard and nothing is coming.
    pub fn is_silent(&self) -> bool {
        self.goal_level == 0.0 && self.level < 0.000_3
    }

    /// Sounds that are still going belong to an older moment.
    pub fn forget(&mut self) {
        self.parts.clear();
        self.scene = self.goal;
    }

    fn add(&mut self, part: Part) {
        if self.parts.len() < MOST_PARTS {
            self.parts.push(Playing {
                age: -part.start,
                part,
                phase: 0.0,
                band: Band::default(),
                gain: 0.0,
            });
        }
    }

    /// Fills `out` with pairs of left and right samples.
    pub fn fill(&mut self, out: &mut [[f32; 2]]) {
        for block in out.chunks_mut(BLOCK) {
            self.fill_block(block);
        }
    }

    fn fill_block(&mut self, out: &mut [[f32; 2]]) {
        let n = out.len();
        let dt = n as f32 * STEP;
        self.time += dt;
        self.glide(dt);
        self.plan(dt);

        let mut sent = [0.0f32; BLOCK];
        out.fill([0.0; 2]);
        self.blow(out);
        self.pour(out);
        self.play(out, &mut sent, dt);

        let before = self.level;
        self.level += (self.goal_level - self.level) * (1.0 - (-4.0 * dt / self.slowness).exp());
        for (i, pair) in out.iter_mut().enumerate() {
            let (left, right) = self.echo.pass(sent[i]);
            let level = before + (self.level - before) * i as f32 / n as f32;
            pair[0] = gentle((pair[0] + left * 0.5) * level);
            pair[1] = gentle((pair[1] + right * 0.5) * level);
        }
    }

    /// The scene changes softly.
    fn glide(&mut self, dt: f32) {
        let (slow, fast) = (1.0 - (-dt / 1.5).exp(), 1.0 - (-dt / 0.25).exp());
        let (s, g) = (&mut self.scene, &self.goal);
        for (a, b) in [
            (&mut s.wind, g.wind),
            (&mut s.leaves, g.leaves),
            (&mut s.rain, g.rain),
            (&mut s.birds, g.birds),
            (&mut s.crickets, g.crickets),
            (&mut s.owls, g.owls),
        ] {
            *a += (b - *a) * slow;
        }
        for (a, b) in [(&mut s.pour, g.pour), (&mut s.purr, g.purr)] {
            a.0 += (b.0 - a.0) * fast;
            a.1 += (b.1 - a.1) * fast;
        }
        s.spring = g.spring;
    }

    /// Wind, the leaves in it, and the cat.
    fn blow(&mut self, out: &mut [[f32; 2]]) {
        let s = self.scene;
        for side in 0..2 {
            let t = self.time + side as f32 * 1.7;
            // Gusts come and go, and in between it is nearly still.
            let gust = (t * 0.11).sin() * 0.5 + (t * 0.27 + 1.3).sin() * 0.3;
            let gust = (gust + (t * 0.63 + 4.0).sin() * 0.2) * 0.5 + 0.5;
            let calm = 0.16 + 0.3 * gust * gust;
            let strong = calm + s.wind * (0.5 + 1.1 * gust);
            let tuned = Band::tune(190.0 + 230.0 * gust + 260.0 * s.wind * gust);
            let leafy = Band::tune(2600.0 + 900.0 * gust);
            let rustle = s.leaves * (gust * gust * (0.006 + 0.05 * s.wind));
            let air = &mut self.air[side];
            for pair in out.iter_mut() {
                let hiss = self.dice.hiss();
                air.deep += (hiss - air.deep) * 0.12;
                pair[side] += air.wind.pass(air.deep, tuned, 1.1) * strong * 0.17;
                pair[side] += air.leaves.pass(hiss, leafy, 1.3) * rustle;
            }
        }
        if s.purr.0 > 0.01 {
            let (left, right) = sides(s.purr.1);
            // In and out, about once in two seconds.
            let breath = 0.65 + 0.35 * (self.time * 3.4).sin();
            let tuned = Band::tune(150.0 + 50.0 * breath);
            for (i, pair) in out.iter_mut().enumerate() {
                let t = self.time + i as f32 * STEP;
                let beat = (0.5 + 0.5 * (t * 25.0 * TAU).sin()).powi(3);
                let hiss = self.dice.hiss() * beat;
                let v = self.purr.pass(hiss, tuned, 0.9) * breath * s.purr.0 * 0.42;
                pair[0] += v * left;
                pair[1] += v * right;
            }
        }
    }

    /// The soft noise of many drops far away.
    fn pour(&mut self, out: &mut [[f32; 2]]) {
        let s = self.scene;
        if s.rain < 0.004 && s.pour.0 < 0.004 {
            return;
        }
        let own = sides(s.pour.1);
        for side in 0..2 {
            let t = self.time * 0.4 + side as f32 * 2.0;
            let wave = 0.88 + 0.12 * (t.sin() * 0.6 + (t * 2.3).sin() * 0.4);
            let own = if side == 0 { own.0 } else { own.1 };
            let strong = (s.rain * s.rain * 0.4 + s.rain * 0.6) * wave * 0.07;
            let strong = strong + s.pour.0 * own * 0.042;
            let tuned = Band::tune(1500.0 + 900.0 * s.rain.max(s.pour.0));
            let air = &mut self.air[side];
            for pair in out.iter_mut() {
                let v = air.rain.pass(self.dice.hiss(), tuned, 1.7);
                // Takes the sharpness away.
                air.rain_low += (v - air.rain_low) * 0.55;
                pair[side] += air.rain_low * strong;
            }
        }
    }

    fn play(&mut self, out: &mut [[f32; 2]], sent: &mut [f32; BLOCK], dt: f32) {
        let n = out.len() as f32;
        for p in &mut self.parts {
            p.age += dt;
            if p.age <= 0.0 {
                continue;
            }
            let (from, to) = (p.gain, p.part.loudness(p.age));
            p.gain = to;
            let (left, right) = sides(p.part.side);
            let pitch = p.part.pitch(p.age);
            let tuned = Band::tune(pitch);
            let turn = pitch * STEP;
            for (i, pair) in out.iter_mut().enumerate() {
                let gain = from + (to - from) * i as f32 / n;
                let v = gain
                    * match p.part.colour {
                        Colour::Tone(over) => {
                            p.phase += turn;
                            p.phase -= p.phase.floor();
                            let a = p.phase * TAU;
                            if over > 0.0 {
                                let more = (a * 2.0).sin() + (a * 3.0).sin() * 0.5;
                                a.sin() + over * more
                            } else {
                                a.sin()
                            }
                        }
                        Colour::Hiss(width) => p.band.pass(self.dice.hiss(), tuned, width),
                    };
                pair[0] += v * left;
                pair[1] += v * right;
                sent[i] += v * p.part.echo;
            }
        }
        self.parts.retain(|p| p.age < p.part.length);
    }

    /// Decides who sings next.
    fn plan(&mut self, dt: f32) {
        let s = self.scene;
        if s.birds > 0.02 {
            // The more they like to sing, the shorter the pauses.
            self.until_bird -= dt * s.birds;
            if self.until_bird <= 0.0 {
                self.until_bird = self.dice.roll(3.0, 9.0);
                self.sing();
            }
        }
        if s.owls > 0.3 {
            self.until_owl -= dt;
            if self.until_owl <= 0.0 {
                self.until_owl = self.dice.roll(50.0, 150.0);
                self.hoot();
            }
        }
        if s.crickets > 0.05 {
            for i in 0..self.crickets.len() {
                self.chirp(i, dt);
            }
        }
        // Single drops close by, on leaves and in the pond.
        let drops = s.rain * 16.0 + s.pour.0 * 12.0;
        if drops > 0.2 {
            self.until_drop -= dt * drops;
            while self.until_drop <= 0.0 {
                self.until_drop += self.dice.roll(0.2, 1.8);
                self.drip();
            }
        }
    }

    fn drip(&mut self) {
        let s = self.scene;
        let own = self.dice.roll(0.0, 1.0) * (s.pour.0 + s.rain) < s.pour.0;
        let side = self.dice.roll(-0.9, 0.9);
        let side = if own { s.pour.1 + side * 0.2 } else { side };
        let gain = self.dice.roll(0.1, 1.0).powi(2);
        let part = if self.dice.roll(0.0, 1.0) < 0.3 {
            // In the water: a small bubble that rises.
            let pitch = self.dice.roll(700.0, 1700.0);
            Part {
                length: 0.05,
                from: pitch,
                to: pitch * 1.5,
                gain: gain * 0.018,
                rise: 0.003,
                fall: 4.0,
                side,
                ..PART
            }
        } else {
            Part {
                length: 0.022,
                from: self.dice.roll(1400.0, 3600.0),
                to: 1200.0,
                gain: gain * 0.07,
                rise: 0.001,
                fall: 5.0,
                colour: Colour::Hiss(0.6),
                side,
                ..PART
            }
        };
        self.add(part);
    }

    fn chirp(&mut self, i: usize, dt: f32) {
        let mut c = self.crickets[i];
        c.until -= dt;
        if c.until <= 0.0 {
            if c.chirps <= 0 {
                c.chirps = self.dice.roll(8.0, 26.0) as i32;
            }
            c.chirps -= 1;
            c.until = if c.chirps > 0 {
                c.pace * self.dice.roll(0.97, 1.03)
            } else {
                self.dice.roll(4.0, 14.0)
            };
            // A few come in softly and leave softly.
            let edge = (c.chirps.min(4) as f32 + 1.0) / 5.0;
            self.add(Part {
                length: 0.125,
                from: c.pitch,
                to: c.pitch * 0.99,
                gain: 0.011 * edge * self.scene.crickets,
                side: c.side,
                rise: 0.02,
                shake: (24.0, 1.0),
                echo: 0.3,
                ..PART
            });
        }
        self.crickets[i] = c;
    }

    /// One song of a bird somewhere between the trees.
    fn sing(&mut self) {
        let side = self.dice.roll(-0.95, 0.95);
        // Far birds are softer and come with more echo.
        let far = self.dice.roll(0.0, 1.0);
        let gain = 0.05 * (1.0 - far * 0.72);
        let own = self.dice.roll(0.93, 1.07);
        let base = Part {
            gain,
            side,
            rise: 0.012,
            echo: 0.25 + far * 0.25,
            ..PART
        };
        let pick = self.dice.roll(0.0, 1.0);
        let mut start = 0.0;
        if self.scene.birds < 0.2 {
            // Winter: only a few thin notes.
            for _ in 0..self.dice.roll(2.0, 4.0) as i32 {
                self.add(Part {
                    start,
                    length: 0.09,
                    from: 5200.0 * own,
                    to: 4700.0 * own,
                    gain: gain * 0.6,
                    ..base
                });
                start += self.dice.roll(0.16, 0.3);
            }
        } else if self.scene.spring && pick < 0.1 {
            // The cuckoo, always far away.
            for _ in 0..self.dice.roll(2.0, 5.0) as i32 {
                for (after, pitch, length) in [(0.0, 690.0, 0.17), (0.36, 560.0, 0.27)] {
                    self.add(Part {
                        start: start + after,
                        length,
                        from: pitch,
                        to: pitch * 0.985,
                        gain: 0.018,
                        rise: 0.04,
                        echo: 0.5,
                        ..base
                    });
                }
                start += 1.35;
            }
        } else if pick < 0.24 {
            // A pigeon.
            for (length, high) in [
                (0.22, 1.0),
                (0.55, 1.08),
                (0.4, 1.0),
                (0.2, 1.02),
                (0.3, 0.97),
            ] {
                self.add(Part {
                    start,
                    length,
                    from: 430.0 * high * own,
                    to: 405.0 * high * own,
                    gain: gain * 0.6,
                    rise: 0.06,
                    wobble: (21.0, 0.012),
                    ..base
                });
                start += length + 0.1;
            }
        } else if pick < 0.46 {
            // A tit: two notes, over and over.
            for _ in 0..self.dice.roll(3.0, 6.0) as i32 {
                for (pitch, length) in [(4300.0, 0.11), (3250.0, 0.15)] {
                    self.add(Part {
                        start,
                        length,
                        from: pitch * own * 1.02,
                        to: pitch * own * 0.97,
                        gain: gain * 0.7,
                        ..base
                    });
                    start += length + 0.045;
                }
            }
        } else if pick < 0.6 {
            // A warbler that goes down the stairs.
            let steps = self.dice.roll(8.0, 13.0) as i32;
            for i in 0..steps {
                let pitch = 4900.0 * own * 0.935f32.powi(i);
                self.add(Part {
                    start,
                    length: 0.085 + i as f32 * 0.006,
                    from: pitch * 1.16,
                    to: pitch * 0.94,
                    gain: gain * (0.35 + 0.5 * i as f32 / steps as f32),
                    ..base
                });
                start += 0.13 + i as f32 * 0.008;
            }
        } else {
            // A blackbird: slow round notes, and a small scribble at the end.
            let notes = self.dice.roll(3.0, 7.0) as i32;
            for _ in 0..notes {
                let pitch = self.dice.roll(1750.0, 2850.0) * own;
                let length = self.dice.roll(0.1, 0.34);
                let bend = self.dice.roll(0.84, 1.2);
                let wobble = if self.dice.roll(0.0, 1.0) < 0.35 {
                    (self.dice.roll(14.0, 30.0), 0.05)
                } else {
                    (0.0, 0.0)
                };
                self.add(Part {
                    start,
                    length,
                    from: pitch,
                    to: pitch * bend,
                    rise: 0.03,
                    wobble,
                    colour: Colour::Tone(0.05),
                    ..base
                });
                start += length + self.dice.roll(0.02, 0.12);
            }
            for _ in 0..self.dice.roll(0.0, 6.0) as i32 {
                let pitch = self.dice.roll(3600.0, 5600.0);
                let to = pitch * self.dice.roll(0.8, 1.25);
                self.add(Part {
                    start,
                    length: 0.05,
                    from: pitch,
                    to,
                    gain: gain * 0.3,
                    ..base
                });
                start += 0.065;
            }
        }
    }

    fn hoot(&mut self) {
        let side = self.dice.roll(-0.9, 0.9);
        let own = self.dice.roll(0.94, 1.05);
        // One long call, a pause, and the trembling answer.
        for (start, length, shake) in [
            (0.0, 0.75, (0.0, 0.0)),
            (2.3, 0.16, (0.0, 0.0)),
            (2.75, 1.25, (8.0, 0.55)),
        ] {
            self.add(Part {
                start,
                length,
                from: 640.0 * own,
                to: 590.0 * own,
                gain: 0.026,
                side,
                rise: 0.09,
                shake,
                echo: 0.55,
                colour: Colour::Tone(0.03),
                ..PART
            });
        }
    }

    /// Plays a sound that something in the forest makes now.
    pub fn cue(&mut self, cue: Cue) {
        let side = cue.side;
        let own = self.dice.roll(0.92, 1.08);
        let hiss = |start, length, from: f32, to: f32, gain, width| Part {
            start,
            length,
            from: from * own,
            to: to * own,
            gain,
            side,
            rise: 0.006,
            fall: 3.5,
            colour: Colour::Hiss(width),
            ..PART
        };
        let tone = |start, length, from: f32, to: f32, gain| Part {
            start,
            length,
            from: from * own,
            to: to * own,
            gain,
            side,
            rise: 0.003,
            fall: 5.0,
            ..PART
        };
        let mut parts: Vec<Part> = Vec::new();
        match cue.voice {
            Voice::Dig => parts.extend([
                // The blade goes in, and the earth falls.
                Part {
                    rise: 0.05,
                    ..hiss(0.0, 0.2, 2300.0, 1100.0, 0.12, 0.8)
                },
                tone(0.16, 0.16, 120.0, 62.0, 0.2),
                hiss(0.3, 0.16, 900.0, 500.0, 0.09, 0.9),
                hiss(0.38, 0.12, 1300.0, 700.0, 0.05, 0.9),
            ]),
            Voice::Pat => {
                for (start, gain) in [(0.0, 1.0), (0.19, 0.75)] {
                    parts.push(tone(start, 0.14, 130.0, 75.0, 0.2 * gain));
                    parts.push(hiss(start, 0.08, 700.0, 450.0, 0.1 * gain, 0.9));
                }
            }
            Voice::Plant => parts.extend([
                hiss(0.0, 0.07, 1500.0, 900.0, 0.08, 0.8),
                tone(0.05, 0.09, 260.0, 420.0, 0.1),
                tone(0.17, 0.12, 150.0, 90.0, 0.12),
                hiss(0.17, 0.09, 800.0, 500.0, 0.06, 0.9),
            ]),
            Voice::Treat => parts.extend([
                tone(0.0, 0.05, 520.0, 380.0, 0.09),
                hiss(0.0, 0.05, 2600.0, 2000.0, 0.05, 0.8),
                tone(0.1, 0.04, 600.0, 450.0, 0.045),
            ]),
            Voice::Splash => {
                parts.push(hiss(0.0, 0.28, 1500.0, 900.0, 0.1, 1.2));
                for i in 0..4 {
                    let pitch = self.dice.roll(420.0, 980.0);
                    let start = 0.05 + i as f32 * self.dice.roll(0.05, 0.09);
                    parts.push(tone(start, 0.08, pitch, pitch * 1.6, 0.05));
                }
            }
            Voice::WheelOpens | Voice::Wood => {
                let big = cue.voice == Voice::WheelOpens;
                let knocks: &[(f32, f32, f32)] = if big {
                    &[(0.0, 0.8, 0.7), (0.085, 1.0, 1.0)]
                } else {
                    &[(0.0, 1.35, 0.8)]
                };
                for &(start, high, gain) in knocks {
                    // Wood rings on a few pitches that do not fit together.
                    for (pitch, g, length) in [
                        (310.0, 0.11, 0.11),
                        (790.0, 0.06, 0.07),
                        (1430.0, 0.03, 0.04),
                    ] {
                        let pitch = pitch * high;
                        parts.push(tone(start, length, pitch, pitch * 0.98, g * gain));
                    }
                    parts.push(hiss(start, 0.02, 2200.0, 1500.0, 0.06 * gain, 0.9));
                }
            }
            Voice::Thunder => {
                // Light is faster than sound.
                let mut start = self.dice.roll(1.8, 3.8);
                for i in 0..6 {
                    let gain = self.dice.roll(0.5, 1.0) * 0.86f32.powi(i);
                    parts.push(Part {
                        rise: self.dice.roll(0.15, 0.6),
                        fall: 2.6,
                        side: side + self.dice.roll(-0.35, 0.35),
                        echo: 0.35,
                        ..hiss(start, 2.9, 130.0, 55.0, gain * 0.6, 1.1)
                    });
                    start += self.dice.roll(0.15, 0.75);
                }
            }
            Voice::Bark => {
                for i in 0..self.dice.roll(1.0, 2.99) as i32 {
                    let start = i as f32 * 0.27;
                    for (from, to, colour, gain) in [
                        (390.0, 215.0, Colour::Tone(0.55), 0.05),
                        (900.0, 520.0, Colour::Hiss(0.7), 0.11),
                    ] {
                        parts.push(Part {
                            length: 0.15,
                            rise: 0.014,
                            fall: 3.0,
                            colour,
                            ..tone(start, 0.0, from, to, gain)
                        });
                    }
                }
            }
            Voice::Fox => {
                for i in 0..3 {
                    for (colour, gain) in [(Colour::Tone(0.4), 0.02), (Colour::Hiss(0.35), 0.035)] {
                        parts.push(Part {
                            length: 0.2,
                            rise: 0.03,
                            fall: 2.0,
                            echo: 0.55,
                            colour,
                            wobble: (38.0, 0.05),
                            ..tone(i as f32 * 0.36, 0.0, 850.0, 560.0, gain)
                        });
                    }
                }
            }
            Voice::Wings => {
                for i in 0..9 {
                    let gain = 0.1 * 0.8f32.powi(i);
                    parts.push(Part {
                        rise: 0.018,
                        fall: 1.5,
                        ..hiss(i as f32 * 0.068, 0.055, 1300.0, 800.0, gain, 1.0)
                    });
                }
            }
        }
        for part in parts {
            self.add(part);
        }
    }
}

/// How loud a sound is on the left and on the right.
fn sides(side: f32) -> (f32, f32) {
    let a = (side.clamp(-1.0, 1.0) * 0.8 + 1.0) * PI / 4.0;
    (a.cos() * 1.3, a.sin() * 1.3)
}

/// Loud moments get rounder instead of breaking.
fn gentle(x: f32) -> f32 {
    x / (1.0 + x * x * 0.6).sqrt().max(1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Voice; 11] = [
        Voice::Dig,
        Voice::Pat,
        Voice::Plant,
        Voice::Treat,
        Voice::Splash,
        Voice::WheelOpens,
        Voice::Wood,
        Voice::Thunder,
        Voice::Bark,
        Voice::Fox,
        Voice::Wings,
    ];

    fn mixer(scene: Scene, seed: u32) -> Mixer {
        let mut m = Mixer::new(seed);
        m.set_scene(scene);
        m.forget();
        m.fade(1.0, 0.01);
        m
    }

    fn listen(m: &mut Mixer, seconds: f32) -> Vec<[f32; 2]> {
        let mut out = vec![[0.0; 2]; (seconds * RATE as f32) as usize];
        m.fill(&mut out);
        out
    }

    fn loudness(all: &[[f32; 2]]) -> f32 {
        let sum: f32 = all.iter().map(|p| p[0] * p[0] + p[1] * p[1]).sum();
        (sum / (all.len() * 2) as f32).sqrt()
    }

    fn peak(all: &[[f32; 2]]) -> f32 {
        all.iter().flatten().fold(0.0, |a, v| v.abs().max(a))
    }

    fn summer_day() -> Scene {
        Scene {
            leaves: 1.0,
            birds: 0.5,
            ..Scene::default()
        }
    }

    fn scenes() -> Vec<(&'static str, Scene)> {
        let day = summer_day();
        let night = Scene {
            birds: 0.0,
            crickets: 1.0,
            owls: 1.0,
            ..day
        };
        vec![
            ("Calm summer day", day),
            (
                "Spring morning",
                Scene {
                    birds: 1.0,
                    spring: true,
                    ..day
                },
            ),
            ("Warm night with crickets and an owl", night),
            (
                "Light rain",
                Scene {
                    rain: 0.4,
                    birds: 0.1,
                    ..day
                },
            ),
            (
                "Heavy rain and wind",
                Scene {
                    rain: 1.0,
                    wind: 0.7,
                    birds: 0.0,
                    ..day
                },
            ),
            (
                "Windy day",
                Scene {
                    wind: 1.0,
                    birds: 0.25,
                    ..day
                },
            ),
            (
                "Winter day",
                Scene {
                    leaves: 0.1,
                    birds: 0.1,
                    ..day
                },
            ),
            (
                "Your rain cloud",
                Scene {
                    pour: (1.0, -0.3),
                    ..day
                },
            ),
            (
                "The cat purrs",
                Scene {
                    purr: (1.0, 0.2),
                    ..day
                },
            ),
        ]
    }

    #[test]
    fn every_scene_is_clean_and_never_too_loud() {
        for (name, scene) in scenes() {
            let mut m = mixer(scene, 5);
            let all = listen(&mut m, 20.0);
            assert!(all.iter().flatten().all(|v| v.is_finite()), "{name}");
            assert!(peak(&all) < 0.6, "{name}: {}", peak(&all));
            assert!(loudness(&all) > 0.0003, "{name} cannot be heard");
            let middle = all.iter().map(|p| p[0]).sum::<f32>() / all.len() as f32;
            assert!(middle.abs() < 0.002, "{name} leans to one side");
        }
    }

    #[test]
    fn every_voice_is_heard_and_ends() {
        for voice in ALL {
            let mut m = mixer(Scene::default(), 9);
            let quiet = peak(&listen(&mut m, 3.0));
            m.cue(Cue { voice, side: -1.0 });
            let all = listen(&mut m, 12.0);
            assert!(peak(&all) > quiet * 1.3, "{voice:?} cannot be heard");
            assert!(peak(&all) < 0.5, "{voice:?} is too loud");
            assert!(m.parts.is_empty(), "{voice:?} never ends");
        }
    }

    #[test]
    fn weather_and_seasons_sound_different() {
        let loud = |scene| loudness(&listen(&mut mixer(scene, 3), 20.0));
        let day = summer_day();
        let winter = Scene {
            leaves: 0.1,
            birds: 0.1,
            ..day
        };
        let light = Scene { rain: 0.4, ..day };
        let storm = Scene {
            rain: 1.0,
            wind: 0.7,
            ..day
        };
        assert!(loud(winter) < loud(day));
        assert!(loud(day) < loud(light));
        assert!(loud(light) * 1.5 < loud(storm));
    }

    #[test]
    fn birds_leave_quiet_pauses() {
        let mut m = mixer(summer_day(), 7);
        let (mut busy, mut songs) = (0, 0);
        for _ in 0..1800 {
            let before = m.parts.len();
            listen(&mut m, 0.1);
            busy += i32::from(!m.parts.is_empty());
            songs += i32::from(before == 0 && !m.parts.is_empty());
        }
        // Three minutes: some songs, but mostly none.
        assert!((6..40).contains(&songs), "{songs} songs");
        assert!(busy < 720, "busy for {busy} of 1800");
    }

    #[test]
    fn it_fades_to_real_silence() {
        let mut m = mixer(summer_day(), 7);
        listen(&mut m, 1.0);
        assert!(!m.is_silent());
        m.fade(0.0, 1.0);
        listen(&mut m, 3.0);
        assert!(m.is_silent());
        assert!(peak(&listen(&mut m, 0.5)) < 0.000_3);
    }

    /// Makes sound files and a page to listen to them, in `target/sounds`:
    /// `cargo test --release sounds_to_hear -- --ignored`
    #[test]
    #[ignore]
    fn sounds_to_hear() {
        use std::fmt::Write;
        let folder = std::path::Path::new("target/sounds");
        std::fs::create_dir_all(folder).unwrap();
        let mut page = String::from(
            "<!doctype html><meta charset=utf-8><title>Glade sounds</title><style>body{font:16px \
             sans-serif;max-width:700px;margin:30px auto;background:#1d2b24;color:#eee}div{display:\
             flex;justify-content:space-between;align-items:center;margin:8px 0}</style>\
             <h1>Glade sounds</h1><p>This is as loud as the choice Normal.</p>",
        );
        let mut save = |file: String, name: &str, all: &[[f32; 2]]| {
            let size = (all.len() * 4) as u32;
            let mut out = b"RIFF".to_vec();
            out.extend((size + 36).to_le_bytes());
            out.extend(b"WAVEfmt ");
            for v in [16, 0x2_0001, RATE, RATE * 4, 0x10_0004] {
                out.extend(u32::to_le_bytes(v));
            }
            out.extend(b"data");
            out.extend(size.to_le_bytes());
            for v in all.iter().flatten() {
                out.extend(((v * 32767.0) as i16).to_le_bytes());
            }
            std::fs::write(folder.join(&file), out).unwrap();
            let db = |v: f32| 20.0 * v.log10();
            println!(
                "{name}: {:.0} dB, peak {:.0} dB",
                db(loudness(all)),
                db(peak(all))
            );
            write!(
                page,
                "<div>{name}<audio controls preload=none src='{file}'></audio></div>"
            )
            .unwrap();
        };
        for (i, (name, scene)) in scenes().into_iter().enumerate() {
            let mut m = mixer(scene, 11 + i as u32);
            m.fade(LEVELS[2], 0.01);
            m.until_owl = 6.0;
            save(format!("scene{i}.wav"), name, &listen(&mut m, 40.0));
        }
        for (i, voice) in ALL.into_iter().enumerate() {
            let mut m = mixer(Scene::default(), 31 + i as u32);
            m.fade(LEVELS[2], 0.01);
            listen(&mut m, 0.3);
            m.cue(Cue { voice, side: 0.0 });
            let long = if voice == Voice::Thunder { 9.0 } else { 2.5 };
            save(
                format!("voice{i}.wav"),
                &format!("{voice:?}"),
                &listen(&mut m, long),
            );
        }
        std::fs::write(folder.join("index.html"), page).unwrap();
        let mut m = mixer(
            Scene {
                rain: 1.0,
                wind: 1.0,
                crickets: 1.0,
                ..summer_day()
            },
            1,
        );
        let start = std::time::Instant::now();
        listen(&mut m, 60.0);
        println!(
            "storm: {:.2}% of one core",
            start.elapsed().as_secs_f32() / 0.6
        );
    }
}
