//! The forest: what is in it, how it moves and how it is drawn.

use crate::animals::{Hand, Life, Mood, Perch, Place};
use crate::art::{CLEAR, Canvas, Ramp, dither, hash, lighter, noise};
use crate::board::{Action, Board, Hint};
use crate::bugs::{Air, Bugs};
use crate::clock::{Day, Season};
use crate::garden::{Field, Garden};
use crate::grass::{Blade, wind};
use crate::light::Gloom;
use crate::night::{Fireflies, Shine, Sky};
use crate::settings::{self, Settings};
use crate::sound::{Cue, Scene, Voice};
use crate::trees::{Tree, oak, pine};
use crate::weather::{self, Choice, Show, Weather};
use crate::wheel::{Tool, Wheel};
use std::f32::consts::TAU;

struct Cloud {
    sprite: Canvas,
    x: f32,
    y: i32,
    speed: f32,
}

/// Things standing in the clearing, drawn from back to front.
enum Standing {
    Tree(usize),
    Blade(usize),
}

/// Standing things that move or change, drawn in between.
#[derive(Clone, Copy)]
enum Extra {
    Hill(usize),
    Plant(usize),
    PlantBlade(usize, usize),
    Treat(usize),
    Animal(usize),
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
    garden: Garden,
    wheel: Wheel,
    pub board: Board,
    /// Tells about the sounds, once.
    pub hint: Option<Hint>,
    pub settings: Settings,
    /// What the player asked for on the board.
    pub action: Option<Action>,
    storm: Canvas,
    pub choice: Choice,
    weather: Weather,
    show: Show,
    /// Big grey clouds that come down when the weather turns.
    deck: Vec<Cloud>,
    now: f64,
    /// Counts what the player did, to know when to save.
    pub changes: u32,
    /// Sounds since the last picture.
    pub cues: Vec<Cue>,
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

        let field = Field {
            w: w as f32,
            open: at.open as f32,
            top: place.top,
            bottom: place.bottom,
            pond: place.pond,
        };
        let count = (w / 64).max(3);
        let clouds = (0..count)
            .map(|i| {
                let size = 0.6 + hash(i, 20) * 0.6;
                Cloud {
                    sprite: draw_cloud(size, i, Ramp::Cloud),
                    x: spread(i, count, w, 21) as f32,
                    y: at.y(40.0 + hash(i, 22) * 170.0) as i32,
                    speed: 0.5 + size * 0.7,
                }
            })
            .collect();
        let count = (w / 20).max(4);
        let deck = (0..count)
            .map(|i| {
                let size = 1.3 + hash(i, 24) * 0.9;
                Cloud {
                    sprite: draw_cloud(size, i + 50, Ramp::Storm),
                    x: spread(i, count, w, 25) as f32 - 20.0,
                    y: (hash(i, 26) * at.y(150.0)) as i32 - 24,
                    speed: 1.2 + hash(i, 27),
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
            garden: Garden::new(field, 0),
            wheel: Wheel::default(),
            board: Board::default(),
            hint: None,
            settings: Settings::default(),
            action: None,
            storm: draw_cloud(0.85, 3, Ramp::Storm),
            choice: Choice::Clear,
            weather: Weather::default(),
            show: Show::new(),
            deck,
            now: 0.0,
            changes: 0,
            cues: Vec::new(),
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
        self.garden.reseed(seed);
    }

    /// The mouse button is held still on the bare desktop.
    pub fn hold(&mut self, x: f32, y: f32) {
        if !self.board.is_open() {
            self.wheel.open((x, y), self.w as f32, self.open());
            self.sound(Voice::WheelOpens, x);
        }
    }

    /// The button was let go after holding it.
    pub fn let_go(&mut self, x: f32, y: f32) {
        let open = self.wheel.is_open();
        self.wheel.let_go((x, y));
        if open && !self.wheel.is_open() {
            self.sound(Voice::Wood, x);
        }
    }

    /// True while clicks belong to the wheel or to a tool.
    pub fn is_busy(&self) -> bool {
        self.board.is_open() || self.wheel.is_open() || self.wheel.tool.is_some()
    }

    /// A click on the bare desktop, in world pixels.
    pub fn click(&mut self, x: f32, y: f32) {
        if self.board.is_open() {
            let size = (self.w, self.open() as i32);
            self.action = self.board.click((x, y), size, &mut self.settings);
            self.sound(Voice::Wood, x);
        } else if self.wheel.is_open() {
            self.wheel.choose((x, y));
            self.sound(Voice::Wood, x);
        } else if let Some(tool) = self.wheel.tool {
            self.wheel.keep();
            self.use_tool(tool, x, y);
        } else if self.hint.is_some() && Hint::is_at(self.hint_foot(), self.w, (x, y)) {
            self.hint = None;
            self.sound(Voice::Wood, x);
        } else {
            self.life.click(x, y, &self.place);
        }
    }

    pub fn use_tool(&mut self, tool: Tool, x: f32, y: f32) {
        let carried = self.wheel.tool == Some(Tool::Rain);
        match tool {
            Tool::Rain => self.garden.start_rain(x, y, carried),
            Tool::Seeds => {
                let grows = self.garden.plant(x, y, &self.season);
                let (gx, gy) = self.garden.on_ground(x, y);
                let wet = !grows && self.garden.in_water(gx, gy);
                self.sound(if wet { Voice::Splash } else { Voice::Plant }, x);
            }
            Tool::Dig => {
                self.garden.dig(x, y);
                self.sound(Voice::Dig, x);
            }
            Tool::Raise => {
                self.garden.raise(x, y);
                self.sound(Voice::Pat, x);
            }
            Tool::Treats => {
                let (x, y) = self.garden.on_ground(x, y);
                if self.garden.in_water(x, y) {
                    self.garden.puff(x, y);
                    self.sound(Voice::Splash, x);
                } else {
                    self.life.drop_treat(x, y);
                    self.sound(Voice::Treat, x);
                }
            }
        }
        self.look_around();
        self.changes += 1;
    }

    /// Where the hint stands.
    fn hint_foot(&self) -> (f32, f32) {
        (self.w as f32 * 0.42, self.place.top + 10.0)
    }

    fn sound(&mut self, voice: Voice, x: f32) {
        // Nobody takes them away in tests and pictures.
        if self.cues.len() < 20 {
            let side = self.side(x);
            self.cues.push(Cue { voice, side });
        }
    }

    /// Where this is for the ears: -1.0 is left, 1.0 is right.
    fn side(&self, x: f32) -> f32 {
        (x / self.w as f32 * 2.0 - 1.0).clamp(-1.0, 1.0)
    }

    /// What can be heard all the time.
    pub fn scene(&self) -> Scene {
        let (day, season) = (&self.day, &self.season);
        let snowing = self.is_snowing();
        let dry = (1.0 - self.weather.rain * 1.6).max(0.0);
        let calm = 1.0 - self.weather.wind * 0.5;
        let light = day.daylight(self.hour);
        // They sing most around sunrise, and once more before the evening.
        let near = |middle: f32, wide: f32| (1.0 - ((light - middle) / wide).abs()).max(0.0);
        let morning = self.hour < day.noon();
        let song = if morning {
            near(0.6, 2.2)
        } else {
            near(0.9, 1.5) * 0.5
        };
        let awake = ((light + 0.8) / 0.6).clamp(0.0, 1.0);
        let birds = awake * (0.5 + song) * (1.0 - season.snow * 0.8) * dry * calm;
        let dark = day.darkness(self.hour);
        let mild = 1.0 - season.snow;
        let pour = self.garden.is_raining() && !snowing;
        let purr = self.life.purrs();
        let at = |x: Option<f32>| x.map_or((0.0, 0.0), |x| (1.0, self.side(x)));
        Scene {
            wind: self.weather.wind * if snowing { 0.75 } else { 1.0 },
            leaves: 1.0 - season.bare * 0.9,
            rain: if snowing { 0.0 } else { self.weather.rain },
            birds,
            crickets: dark * season.warm * dry * calm,
            owls: dark * dry * (0.4 + 0.6 * mild),
            spring: (100..175).contains(&day.of_year),
            pour: at(pour.then(|| self.garden.cloud_x())),
            purr: at(purr),
        }
    }

    /// Opens the board with the settings. `has_old` is whether there is an old
    /// forest to bring back.
    pub fn open_board(&mut self, has_old: bool) {
        self.wheel = Wheel::default();
        self.board.open(has_old);
        self.sound(Voice::WheelOpens, self.w as f32 / 2.0);
    }

    /// For films: puts the tool away.
    #[cfg(test)]
    pub fn wheel_away(&mut self) {
        self.wheel = Wheel::default();
    }

    /// Begins with a new forest, or with a saved one.
    pub fn start_over(&mut self, seed: i32, saved: Option<&str>) {
        self.garden.clear(seed);
        self.life = Life::new(seed, &self.place, self.mood());
        if let Some(text) = saved {
            self.load(text);
        }
        self.grow(self.now);
        self.changes += 1;
    }

    /// Lets plants grow up to this time, in seconds since 1970.
    pub fn grow(&mut self, now: f64) {
        self.now = now;
        let since = self.garden.clock().unwrap_or(now);
        let passed = now - since;
        let pace = self.settings.get(settings::PACE);
        let rained = if passed > 120.0 {
            weather::rain_between(since, now, &self.season, pace)
        } else {
            // Weather from the menu is mostly for the eye.
            let part = if self.choice == Choice::Own { 1.0 } else { 0.2 };
            self.weather.rain * part * passed.max(0.0) as f32 / 3600.0
        };
        let rained = rained * weather::gain(pace);
        self.garden.grow(now, &self.season, rained);
        self.look_around();
    }

    /// Shows the chosen weather at once, and lets it work for a while.
    pub fn set_weather(&mut self, choice: Choice) {
        self.choice = choice;
        let sky = (choice, self.settings.get(settings::PACE));
        self.weather = Weather::of(sky, self.now, self.hour, &self.day, &self.season);
    }

    /// For pictures: how dry or wet the ground is, and mist in the air.
    pub fn set_water(&mut self, water: f32, haze: f32) {
        self.garden.water = water.clamp(-1.0, 1.0);
        self.show.haze = haze.clamp(0.0, 1.0);
        self.grow(self.now);
    }

    /// Tells the animals about new water and new trees.
    fn look_around(&mut self) {
        self.place.pools = self.garden.pools();
        let (top, bottom) = (self.place.top, self.place.bottom);
        let first = self.trees[self.behind..].iter();
        let first = first.map(|t| (t.x as f32, t.y as f32));
        self.place.shelters.clear();
        self.place.shelters.extend(
            first
                .chain(self.garden.shelters())
                .map(|(x, y)| (x, (y + 2.0).clamp(top, bottom))),
        );
    }

    /// Everything that should be there next time, as text.
    pub fn save(&self) -> String {
        let mut out = String::from("glade 1\n");
        self.life.save(&mut out);
        self.garden.save(&mut out);
        out
    }

    /// Brings back what `save` wrote. Returns false for any other text.
    pub fn load(&mut self, text: &str) -> bool {
        let mut lines = text.lines();
        if lines.next().map(str::trim) != Some("glade 1") {
            return false;
        }
        for line in lines {
            if self.life.load_line(line).is_none() {
                self.garden.load_line(line, &self.season);
            }
        }
        self.look_around();
        true
    }

    /// Height of the picture above the taskbar.
    fn open(&self) -> f32 {
        (self.h - self.covered).max(self.h / 2) as f32
    }

    fn mood(&self) -> Mood {
        Mood {
            dark: self.day.darkness(self.hour),
            snow: self.season.snow,
            evening: self.hour > self.day.noon()
                && (-1.2..1.5).contains(&self.day.daylight(self.hour)),
            rain: self.weather.rain,
            hard: self.garden.hard(),
        }
    }

    fn air(&self) -> Air {
        let early = self.hour < self.day.noon();
        let since = self.day.daylight(self.hour);
        // Small wings stay at home in the rain.
        let fine = (1.0 - self.weather.rain * 2.0).max(0.0);
        Air {
            flowers: self.season.flowers * fine,
            warm: self.season.warm * fine,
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
        std::mem::swap(&mut next.garden, &mut self.garden);
        std::mem::swap(&mut next.wheel, &mut self.wheel);
        std::mem::swap(&mut next.board, &mut self.board);
        next.hint = self.hint;
        next.settings = self.settings;
        next.action = self.action;
        next.garden.dress(&next.season);
        std::mem::swap(&mut next.show, &mut self.show);
        std::mem::swap(&mut next.deck, &mut self.deck);
        next.weather = self.weather;
        next.choice = self.choice;
        next.now = self.now;
        next.look_around();
        next.changes = self.changes;
        std::mem::swap(&mut next.cues, &mut self.cues);
        *self = next;
    }

    /// The colours for the picture at this hour.
    pub fn palette(&self) -> Vec<u32> {
        let gloom = Gloom {
            clouds: self.weather.clouds,
            thunder: self.thunder(),
            flash: self.show.flash(),
        };
        crate::light::palette(&self.day, self.hour, gloom)
    }

    /// Snow clouds make no lightning.
    fn thunder(&self) -> f32 {
        if self.is_snowing() {
            0.0
        } else {
            self.weather.thunder
        }
    }

    /// Moves the world forward. `mouse` is in world pixels, or `None` when the
    /// mouse is not over the desktop.
    pub fn update(&mut self, dt: f32, mouse: Option<(f32, f32)>) {
        let dt = dt.clamp(0.0, 0.05);
        self.time += dt;
        if let Some(hint) = &mut self.hint {
            hint.age += dt;
            if hint.age > Hint::LIFE {
                self.hint = None;
            }
        }
        let (day, season) = (&self.day, &self.season);
        let sky = (self.choice, self.settings.get(settings::PACE));
        let next = Weather::of(sky, self.now, self.hour, day, season);
        self.weather.glide(&next, 1.0 - (-dt / 4.0).exp());
        let wet = if self.garden.is_raining() {
            1.0
        } else {
            self.weather.rain
        };
        let before = self.show.strikes().0;
        self.show.update(dt, &self.weather, self.thunder(), wet);
        let (strikes, across) = self.show.strikes();
        if strikes != before {
            self.sound(Voice::Thunder, across * self.w as f32);
        }
        let gale = self.weather.wind;
        self.sky.update(dt);
        self.fireflies.update(dt, self.time, mouse);
        self.hand.update(dt, mouse);
        let mood = self.mood();
        let butterflies = self.bugs.butterflies(self.air());
        // While the board is open, the mouse belongs to the board.
        let nobody = Hand::default();
        let seen = self.settings.get(settings::SEE_MOUSE) == 1 && !self.board.is_open();
        let hand = if seen { &self.hand } else { &nobody };
        self.life.crowd = [0.5, 1.0, 1.8][self.settings.get(settings::ANIMALS)];
        self.life.update(dt, &self.place, mood, hand, &butterflies);
        for (voice, x) in std::mem::take(&mut self.life.heard) {
            self.sound(voice, x);
        }
        let cat = self.life.pounce();
        self.bugs
            .update(dt, self.time, &self.place, &self.flowers, &self.hand, cat);
        self.drop_leaves(dt);
        for cloud in self.clouds.iter_mut().chain(&mut self.deck) {
            cloud.x += cloud.speed * (1.0 + gale * 6.0) * dt;
            if cloud.x > self.w as f32 {
                cloud.x = -cloud.sprite.w as f32;
            }
        }
        // The wind is the same for all blades above each other.
        let breeze: Vec<f32> = (0..self.w)
            .map(|x| wind(x as f32 + 0.5, self.time, gale))
            .collect();
        for blade in &mut self.blades {
            let here = breeze.get(blade.x as usize).copied();
            let here = here.unwrap_or_else(|| wind(blade.x as f32 + 0.5, self.time, gale));
            blade.bend(dt, here, mouse);
        }
        self.wheel.update(dt, self.hand.speed > 3.0);
        let rain = self.wheel.tool == Some(Tool::Rain);
        let carried = mouse.filter(|_| rain && !self.wheel.is_open());
        let sky = (self.weather.rain, gale);
        self.garden.update(dt, self.time, sky, mouse, carried);
    }

    /// True when rain falls as snow.
    fn is_snowing(&self) -> bool {
        self.season.snow > 0.2
    }

    /// The moving and changing things in the clearing, from back to front.
    fn extras(&self) -> Vec<(i32, Extra)> {
        let mut all = Vec::new();
        for (i, b) in self.garden.bumps.iter().enumerate() {
            if b.level > 0 {
                all.push(((b.y - b.size().1) as i32, Extra::Hill(i)));
            }
        }
        for (i, p) in self.garden.plants.iter().enumerate() {
            all.push((p.y as i32, Extra::Plant(i)));
            for (k, b) in p.blades.iter().enumerate() {
                all.push((b.y, Extra::PlantBlade(i, k)));
            }
        }
        for (i, t) in self.life.treats.iter().enumerate() {
            all.push((t.y as i32, Extra::Treat(i)));
        }
        let animals = self.life.order().into_iter();
        all.extend(animals.map(|(y, i)| (y, Extra::Animal(i))));
        all.sort_by_key(|(y, _)| *y);
        all
    }

    fn draw_extra(&self, f: &mut Canvas, extra: Extra) {
        let lift = |x: f32, y: f32| self.garden.height(x, y).round() as i32;
        match extra {
            Extra::Hill(i) => {
                self.garden
                    .draw_hill(f, i, self.season.snow, self.is_snowing());
            }
            Extra::Plant(i) => {
                let p = &self.garden.plants[i];
                let up = lift(p.x, p.y);
                if let Some(tree) = &p.tree {
                    self.draw_tree(f, tree, up);
                } else if p.is_sprout() {
                    self.garden.draw_sprout(f, p, up);
                }
            }
            Extra::PlantBlade(i, k) => {
                let b = &self.garden.plants[i].blades[k];
                b.draw(f, lift(b.x as f32, b.y as f32), 0.0);
            }
            Extra::Treat(i) => {
                let t = &self.life.treats[i];
                self.life.draw_treat(f, i, lift(t.x, t.y));
            }
            Extra::Animal(i) => {
                let (x, y) = self.life.feet(i);
                let breeze = |x| wind(x, self.time, self.weather.wind);
                self.life.draw_animal(f, i, self.mood(), breeze, lift(x, y));
            }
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
            let breeze = wind(leaf.x, self.time, self.weather.wind);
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
        let now = (&self.day, self.hour);
        let shine = self
            .sky
            .draw(&mut f, &self.plain_sky, now, self.time, self.weather.clouds);
        for cloud in &self.clouds {
            f.stamp(&cloud.sprite, cloud.x as i32, cloud.y);
        }
        let horizon = self.place.horizon;
        let sun = self.day.daylight(self.hour).clamp(0.0, 1.0);
        let bow = self.show.haze * sun * (1.0 - self.weather.clouds).powi(2);
        if !self.is_snowing() {
            let left = self.day.sun_way(self.hour) < 0.5;
            weather::draw_rainbow(&mut f, horizon, left, bow);
        }
        if self.thunder() > 0.3 {
            self.show.draw_bolt(&mut f, horizon);
        }
        if self.weather.clouds > 0.0 {
            let up = ((1.0 - self.weather.clouds) * 80.0) as i32;
            for cloud in &self.deck {
                f.stamp(&cloud.sprite, cloud.x as i32, cloud.y - up);
            }
        }
        if self.weather.clouds < 0.4 {
            self.life.draw_flock(&mut f, self.time);
        }
        f.stamp(&self.hills, 0, 0);
        for tree in &self.trees[..self.behind] {
            self.draw_tree(&mut f, tree, 0);
        }
        f.stamp(&self.ground, 0, 0);
        let snowing = self.is_snowing();
        self.garden.draw_wet_ground(&mut f, snowing);
        self.garden.draw_hollows(&mut f, |f, middle, size| {
            self.draw_water(f, middle, size, &shine);
        });
        let middle = (self.pond.x, self.pond.y);
        let full = self.garden.pond_size();
        if !snowing {
            for (middle, size) in self.garden.puddles() {
                self.draw_water(&mut f, middle, size, &shine);
            }
        }
        self.draw_water(&mut f, middle, full, &shine);
        if !snowing && self.weather.rain > 0.05 {
            weather::draw_rings(&mut f, self.weather.rain, self.time, middle, full);
        }
        self.life.draw_tracks(&mut f);

        let mut front_drawn = false;
        let front_line = self.h_front();
        let mut extras = self.extras().into_iter().peekable();
        for (y, thing) in &self.order {
            while let Some((_, extra)) = extras.next_if(|(feet, _)| feet < y) {
                self.draw_extra(&mut f, extra);
            }
            if !front_drawn && *y >= front_line {
                f.stamp(&self.front, 0, 0);
                front_drawn = true;
            }
            match *thing {
                Standing::Tree(i) => {
                    let tree = &self.trees[i];
                    let up = self.garden.height(tree.x as f32, tree.y as f32);
                    self.draw_tree(&mut f, tree, up.round() as i32);
                }
                Standing::Blade(i) => {
                    // Animals press down the grass right in front of them.
                    let b = &self.blades[i];
                    let (x, y) = (b.x as f32, b.y as f32);
                    let meadow = b.ramp == Ramp::Meadow;
                    if meadow && (self.life.presses(b.x, b.y) || self.garden.is_bare(x, y)) {
                        continue;
                    }
                    let wet = if snowing { 0.0 } else { self.garden.green(x) };
                    let up = if meadow {
                        self.garden.height(x, y)
                    } else {
                        0.0
                    };
                    b.draw(&mut f, up.round() as i32, wet);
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
        if self.hint.is_some() && !self.board.is_open() {
            Hint::draw(&mut f, self.hint_foot());
        }
        let air = self.air();
        let out = air.warm * self.day.darkness(self.hour);
        self.fireflies.draw(&mut f, self.time, out);
        self.bugs.draw(&mut f, self.time, air, &self.hand);
        let (top, bottom) = (self.place.top, self.place.bottom);
        weather::draw_fog(
            &mut f,
            self.weather.fog,
            self.time,
            horizon - 12.0,
            bottom + 2.0,
        );
        if self.weather.wind > 0.3 {
            let ramp = match self.season {
                s if s.snow > 0.2 => Ramp::Snow,
                s if s.turned > 0.2 => Ramp::Autumn,
                s if s.warm < 0.3 && s.flowers > 0.1 => Ramp::Petal,
                _ => Ramp::Leaf,
            };
            self.show
                .draw_flying(&mut f, self.weather.wind, self.time, ramp, bottom);
        }
        if self.weather.rain > 0.0 {
            let land = (top - 20.0, bottom + 12.0);
            weather::draw_rain(&mut f, &self.weather, self.time, snowing, land);
        }
        self.life.draw_stick(&mut f);
        self.life.draw_hearts(&mut f);
        let cloud = self.wheel.tool == Some(Tool::Rain) && self.hand.at.is_some();
        let cloud = cloud && !self.wheel.is_open();
        self.garden
            .draw_air(&mut f, self.time, &self.storm, cloud, snowing);
        self.wheel.draw(&mut f, self.hand.at);
        self.board
            .draw(&mut f, self.open() as i32, &self.settings, self.hand.at);
        self.frame = f;
        &self.frame
    }

    /// The highest point of the front hill.
    fn h_front(&self) -> i32 {
        let first = self.front.px.iter().position(|&c| c != CLEAR);
        first.map_or(self.h, |i| i as i32 / self.w)
    }

    /// `lift` is the height of the ground.
    fn draw_tree(&self, f: &mut Canvas, tree: &Tree, lift: i32) {
        /// Sine and cosine of 0.16, the step of a wave from pixel to pixel.
        const STEP: (f32, f32) = (0.159_318_21, 0.987_227_26);
        let t = self.time;
        let gust = wind(tree.x as f32, t, self.weather.wind);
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
                if !part.leaves || gust <= 0.4 {
                    f.stamp_row(&part.sprite, sy, x, y - lift, |_, c| c);
                    continue;
                }
                // Waves of light run through the leaves with the wind. The
                // sine is carried from pixel to pixel instead of counted anew.
                let first = (x + (-x).max(0)) as f32;
                let (mut sin, mut cos) = (first * 0.16 - y as f32 * 0.07 - t * 1.7).sin_cos();
                f.stamp_row(&part.sprite, sy, x, y - lift, |px, c| {
                    let wave = sin;
                    (sin, cos) = (sin * STEP.1 + cos * STEP.0, cos * STEP.1 - sin * STEP.0);
                    if wave * gust > 0.4
                        && c != CLEAR
                        && (wave * gust > 1.0
                            || wave * gust + hash((px - shift) >> 1, y >> 1) * 0.6 > 1.0)
                    {
                        self.lighter[c as usize]
                    } else {
                        c
                    }
                });
            }
        }
    }

    fn draw_water(&self, f: &mut Canvas, middle: (f32, f32), size: (f32, f32), shine: &Shine) {
        let t = self.time;
        // The light of the moon or a low sun lies on the water as a path.
        let side = size.0 * 0.6;
        let path = shine.x.clamp(middle.0 - side, middle.0 + side);
        let ice = ((self.season.snow - 0.2) / 0.8).max(0.0);
        f.ellipse(middle, size, |x, y, u, v| {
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
        pools: Vec::new(),
        beds: [
            (430.0, 594.0),
            (215.0, 604.0),
            (275.0, 622.0),
            (1100.0, 604.0),
        ]
        .map(|(x, y)| (at.x(x), at.y(y)))
        .to_vec(),
        shelters: Vec::new(),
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

fn draw_cloud(size: f32, seed: i32, ramp: Ramp) -> Canvas {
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
                ramp.at(1.05 - down * 0.95 + dither(px, py) * 0.2)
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
    let mut add = |x, y, height, ramp, flower, bud| {
        let mut blade = Blade::new(x, y, height, ramp, flower);
        blade.bud = bud;
        blades.push(blade);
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
            let (bloom, bud) = if j == 0 {
                (flower(i, 0.05), flower(i, 0.17))
            } else {
                (None, None)
            };
            add(x + j, y as i32, grow, Ramp::Meadow, bloom, bud);
        }
    }
    // A thick edge of tall grass at the front. Snow presses some of it down.
    for x in -2..at.w + 2 {
        if hash(x, 57) < season.snow * 0.4 {
            continue;
        }
        let y = at.ridge(FRONT, x) as i32 + 1;
        let height = 4 + (hash(x, 55) * 9.0) as i32;
        add(x, y, height, Ramp::Front, flower(x + 9000, 0.07), None);
    }
    blades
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
    fn the_board_changes_the_forest_and_brings_an_old_one_back() {
        let mut world = World::new(320, 180, 7, SUMMER);
        world.wake(2);
        world.grow(1.0e6);
        for i in 0..5 {
            world.use_tool(Tool::Seeds, 20.0 + i as f32 * 14.0, 140.0);
        }
        let old = world.save();
        world.open_board(false);
        world.hold(50.0, 50.0);
        assert!(world.is_busy() && !world.wheel.is_open());
        run(&mut world, 1.0, Some((200.0, 80.0)));
        assert!(world.draw().px.iter().all(|&c| c != CLEAR));
        // The board stays open while the season changes behind it.
        world.set_day(Day {
            of_year: 20,
            moon: 0.2,
        });
        assert!(world.board.is_open());
        world.start_over(9, None);
        assert!(world.garden.plants.is_empty());
        world.start_over(9, Some(&old));
        assert_eq!(world.garden.plants.len(), 5);
        world.click(2.0, 2.0);
        assert!(!world.is_busy());
    }

    #[test]
    fn the_forest_sounds_like_its_hour_and_season() {
        let at = |of_year, hour| {
            let mut world = World::new(320, 180, 7, Day { of_year, moon: 0.5 });
            world.hour = hour;
            world.scene()
        };
        let (dawn, noon, night) = (at(150, 5.5), at(150, 12.5), at(190, 1.0));
        assert!(dawn.birds > noon.birds && noon.birds > 0.3);
        assert!(night.birds == 0.0 && night.crickets > 0.6 && night.owls > 0.5);
        let (winter, cold) = (at(20, 12.5), at(20, 1.0));
        assert!(winter.birds < 0.2 && cold.crickets < 0.05);

        let mut world = World::new(320, 180, 7, SUMMER);
        world.hour = 12.5;
        world.set_weather(Choice::Rain);
        assert!(world.scene().rain > 0.5 && world.scene().birds < 0.1);
        world.set_weather(Choice::Storm);
        run(&mut world, 30.0, None);
        assert!(world.cues.iter().any(|c| c.voice == Voice::Thunder));
        world.cues.clear();
        world.hold(50.0, 60.0);
        world.use_tool(Tool::Dig, 20.0, 140.0);
        let voices: Vec<_> = world.cues.iter().map(|c| c.voice).collect();
        assert_eq!(voices, [Voice::WheelOpens, Voice::Dig]);
        assert!(world.cues[1].side < -0.5);
        world.use_tool(Tool::Rain, 300.0, 60.0);
        run(&mut world, 0.2, None);
        assert!(world.scene().pour.0 == 1.0 && world.scene().pour.1 > 0.5);
    }

    #[test]
    fn every_weather_can_be_drawn_in_every_season() {
        for of_year in [15, 100, 190, 300] {
            for choice in weather::CHOICES {
                let mut world = World::new(320, 180, 7, Day { of_year, moon: 0.5 });
                world.wake(3);
                world.grow(1.0e6);
                world.choice = choice;
                for water in [-1.0, 1.0] {
                    world.set_water(water, 1.0);
                    run(&mut world, 20.0, None);
                    let colours = world.palette().len();
                    let frame = world.draw();
                    assert!(frame.px.iter().all(|&c| (c as usize) < colours));
                }
            }
        }
    }

    #[test]
    fn what_you_make_is_still_there_next_time() {
        let mut world = World::new(320, 180, 7, SUMMER);
        world.wake(2);
        world.grow(1.0e6);
        for i in 0..8 {
            world.use_tool(Tool::Seeds, 20.0 + i as f32 * 14.0, 140.0 + i as f32);
        }
        for _ in 0..2 {
            world.use_tool(Tool::Dig, 60.0, 158.0);
            world.use_tool(Tool::Raise, 110.0, 136.0);
        }
        world.grow(1.3e6);
        let text = world.save();
        // The same forest, also on a screen of another shape.
        for (w, h) in [(320, 180), (430, 180), (180, 320)] {
            let mut next = World::new(w, h, 7, SUMMER);
            next.wake(3);
            assert!(next.load(&text));
            assert_eq!(next.garden.plants.len(), world.garden.plants.len());
            assert_eq!(next.garden.bumps.len(), world.garden.bumps.len());
            next.set_day(Day {
                of_year: 15,
                moon: 0.1,
            });
            run(&mut next, 1.0, None);
            assert!(next.draw().px.iter().all(|&c| c != CLEAR));
        }
        assert!(!World::new(320, 180, 7, SUMMER).load("something else"));
        assert!(!World::new(320, 180, 7, SUMMER).load(""));
    }

    #[test]
    fn hold_pick_and_click_uses_a_tool() {
        let mut world = World::new(320, 180, 7, SUMMER);
        world.wake(2);
        world.hold(100.0, 100.0);
        world.let_go(100.0, 100.0);
        // The second part, on the right, holds the seeds.
        world.click(121.0, 93.0);
        assert_eq!(world.wheel.tool, Some(Tool::Seeds));
        world.click(60.0, 150.0);
        world.click(80.0, 150.0);
        assert_eq!((world.garden.plants.len(), world.changes), (2, 2));
        run(&mut world, 11.0, None);
        world.click(90.0, 150.0);
        assert_eq!(world.garden.plants.len(), 2, "the tool should be gone");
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

#[cfg(test)]
mod speed {
    use super::*;
    use std::time::Instant;

    /// `cargo test --release speed -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn where_the_time_goes() {
        for (name, of_year, choice, busy) in [
            ("summer", 190, Choice::Clear, false),
            ("full garden", 190, Choice::Clear, true),
            ("storm", 190, Choice::Storm, true),
            ("windy", 190, Choice::Windy, true),
            ("windy autumn", 290, Choice::Windy, true),
            ("fog", 120, Choice::Fog, true),
            ("winter", 15, Choice::Rain, true),
        ] {
            let mut world = World::new(320, 180, 7, Day { of_year, moon: 0.5 });
            world.wake(3);
            world.grow(1.0e6);
            for i in 0..if busy { 50 } else { 0 } {
                let (x, y) = (hash(i, 1) * 320.0, 135.0 + hash(i, 2) * 25.0);
                world.use_tool(Tool::Seeds, x, y);
            }
            world.grow(1.0e6 + 8.0 * 86_400.0);
            world.set_weather(choice);
            let mut spent = [0.0; 4];
            let mut before = world.draw().clone();
            let (mut changed, mut rows) = (0, 0);
            for i in 0..400 {
                let a = Instant::now();
                world.grow(1.7e6 + i as f64 * 0.066);
                let b = Instant::now();
                world.update(0.033, Some((i as f32, 120.0)));
                world.update(0.033, Some((i as f32, 120.0)));
                let c = Instant::now();
                let palette = world.palette();
                let d = Instant::now();
                let frame = world.draw();
                let e = Instant::now();
                std::hint::black_box(&palette);
                for (sum, (x, y)) in spent.iter_mut().zip([(a, b), (b, c), (c, d), (d, e)]) {
                    *sum += (y - x).as_secs_f64() * 1000.0 / 400.0;
                }
                let w = frame.w as usize;
                for (new, old) in frame.px.chunks(w).zip(before.px.chunks(w)) {
                    changed += new.iter().zip(old).filter(|(a, b)| a != b).count();
                    rows += usize::from(new != old);
                }
                before.px.copy_from_slice(&frame.px);
            }
            let [grow, update, palette, draw] = spent;
            println!(
                "{name:12} grow {grow:.3} update {update:.3} palette {palette:.3} draw {draw:.3} ms; changed pixels {:.1}%, rows {:.0}%",
                changed as f64 / 400.0 / 576.0,
                rows as f64 / 400.0 / 1.8
            );
        }
    }
}
