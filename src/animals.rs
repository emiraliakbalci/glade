//! Rabbits, deer and birds: when they come, what they do and how they learn
//! to trust the mouse.

use crate::art::{Canvas, Dice, Ramp, hash};
use crate::sprites::{self, Sprite};
use std::f32::consts::{PI, TAU};

/// The places in the forest that animals know about.
pub struct Place {
    pub w: f32,
    /// Where feet can stand in the clearing, from back to front.
    pub top: f32,
    pub bottom: f32,
    /// Middle and size of the pond.
    pub pond: (f32, f32, f32, f32),
    /// Sleeping places. The first one is for deer.
    pub beds: Vec<(f32, f32)>,
    pub perches: Vec<Perch>,
    pub horizon: f32,
}

/// The top of a tree where birds can sit.
#[derive(Clone, Copy)]
pub struct Perch {
    pub x: f32,
    pub y: f32,
    pub height: f32,
    pub sway: f32,
}

impl Place {
    pub fn in_pond(&self, x: f32, y: f32) -> bool {
        let (px, py, rx, ry) = self.pond;
        ((x - px) / (rx + 8.0)).powi(2) + ((y - py) / (ry + 3.0)).powi(2) < 1.0
    }
}

/// What the animals notice about the hour and the season.
#[derive(Clone, Copy)]
pub struct Mood {
    pub dark: f32,
    pub snow: f32,
}

/// The mouse as the animals see it.
#[derive(Default)]
pub struct Hand {
    pub at: Option<(f32, f32)>,
    /// World pixels per second, smoothed.
    pub speed: f32,
    /// Seconds since it last moved quickly.
    pub calm: f32,
}

impl Hand {
    pub fn update(&mut self, dt: f32, mouse: Option<(f32, f32)>) {
        if dt <= 0.0 {
            return;
        }
        let now = match (self.at, mouse) {
            (Some(a), Some(b)) => (b.0 - a.0).hypot(b.1 - a.1) / dt,
            _ => 0.0,
        };
        // Quick to notice a fast move, slower to forget it.
        let rate = if now > self.speed { 14.0 } else { 5.0 };
        self.speed += (now - self.speed) * (rate * dt).min(1.0);
        let quiet = mouse.is_some() && self.speed < 30.0;
        self.calm = if quiet { self.calm + dt } else { 0.0 };
        self.at = mouse;
    }

    pub fn distance(&self, x: f32, y: f32) -> f32 {
        self.at
            .map_or(f32::INFINITY, |(mx, my)| (mx - x).hypot(my - y))
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Kind {
    Rabbit,
    Deer,
    Bird,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Act {
    Stand,
    /// Listening or looking around.
    Look,
    Eat,
    Walk,
    Run,
    Fly,
    Sleep,
    /// Being petted.
    Enjoy,
}

struct Flight {
    from: (f32, f32, f32),
    to: (f32, f32, f32),
    length: f32,
    gone: f32,
}

struct Animal {
    kind: Kind,
    /// Number for colours and small differences.
    look: i32,
    x: f32,
    y: f32,
    /// Height above the ground.
    z: f32,
    left: bool,
    act: Act,
    /// Seconds left of what it is doing.
    wait: f32,
    goal: (f32, f32),
    flight: Option<Flight>,
    perch: Option<Perch>,
    /// Seconds until it wants to go home.
    stay: f32,
    leaving: bool,
    /// Awake at night.
    owl: bool,
    bed: Option<usize>,
    clock: f32,
    heart: f32,
}

struct Track {
    x: i32,
    y: i32,
    age: f32,
}

struct Heart {
    x: f32,
    y: f32,
    age: f32,
}

/// Far birds that cross the sky.
struct Flock {
    x: f32,
    y: f32,
    speed: f32,
    size: i32,
}

pub struct Life {
    dice: Dice,
    animals: Vec<Animal>,
    /// How much each kind trusts the mouse, from 0.0 to 1.0.
    trust: [f32; 3],
    /// How many animals the forest would like to have now.
    wanted: usize,
    until_change: f32,
    until_visit: f32,
    tracks: Vec<Track>,
    hearts: Vec<Heart>,
    flock: Option<Flock>,
    until_flock: f32,
    /// Sleeping places that are taken.
    beds: Vec<usize>,
}

/// Seconds that tracks stay in the snow.
const TRACK_LIFE: f32 = 120.0;
const NIGHT: f32 = 0.6;

impl Life {
    pub fn empty() -> Self {
        Self {
            dice: Dice::new(1),
            animals: Vec::new(),
            trust: [0.0; 3],
            wanted: 0,
            until_change: f32::INFINITY,
            until_visit: f32::INFINITY,
            tracks: Vec::new(),
            hearts: Vec::new(),
            flock: None,
            until_flock: f32::INFINITY,
            beds: Vec::new(),
        }
    }

    /// A forest that already has some animals in it.
    pub fn new(seed: i32, place: &Place, mood: Mood) -> Self {
        let mut life = Self {
            dice: Dice::new(seed),
            wanted: 3,
            until_change: 60.0,
            until_visit: 12.0,
            until_flock: 20.0,
            ..Self::empty()
        };
        if mood.dark > NIGHT {
            for (bed, spot) in place.beds.iter().enumerate() {
                if mood.snow > 0.3 && bed == 2 {
                    continue;
                }
                let kind = if bed == 0 { Kind::Deer } else { Kind::Rabbit };
                let mut a = life.make(kind, spot.0, spot.1);
                a.bed = Some(bed);
                a.act = Act::Sleep;
                a.wait = life.dice.roll(0.0, 20.0);
                life.animals.push(a);
            }
        } else {
            for kind in [Kind::Rabbit, Kind::Deer] {
                let (x, y) = life.free_spot(place);
                let mut a = life.make(kind, x, y);
                a.act = Act::Eat;
                a.wait = life.dice.roll(1.0, 4.0);
                life.animals.push(a);
            }
        }
        life
    }

    fn make(&mut self, kind: Kind, x: f32, y: f32) -> Animal {
        Animal {
            kind,
            look: self.dice.roll(0.0, 1000.0) as i32,
            x,
            y,
            z: 0.0,
            left: self.dice.chance(0.5),
            act: Act::Stand,
            wait: 1.0,
            goal: (x, y),
            flight: None,
            perch: None,
            stay: self.dice.roll(70.0, 200.0),
            leaving: false,
            owl: false,
            bed: None,
            clock: self.dice.roll(0.0, 10.0),
            heart: 0.0,
        }
    }

    fn free_spot(&mut self, place: &Place) -> (f32, f32) {
        for _ in 0..20 {
            let x = self.dice.roll(0.12, 0.88) * place.w;
            let y = self.dice.roll(place.top, place.bottom);
            if !place.in_pond(x, y) {
                return (x, y);
            }
        }
        (place.w * 0.3, place.bottom)
    }

    pub fn update(&mut self, dt: f32, place: &Place, mood: Mood, hand: &Hand) {
        self.visits(dt, place, mood);
        let mut startled_birds = false;
        self.beds = self.animals.iter().filter_map(|a| a.bed).collect();
        let mut animals = std::mem::take(&mut self.animals);
        for a in &mut animals {
            a.clock += dt;
            a.stay -= dt;
            a.heart -= dt;
            let fled = self.notice(a, dt, place, hand);
            startled_birds |= fled && a.kind == Kind::Bird;
            self.act(a, dt, place, mood, hand);
        }
        // When one bird flies up, the others follow.
        if startled_birds {
            for a in &mut animals {
                if a.kind == Kind::Bird && a.act != Act::Fly {
                    self.fly_away(a, place);
                }
            }
        }
        animals.retain(|a| {
            let outside = a.x < -18.0 || a.x > place.w + 18.0 || a.z > 190.0;
            !(a.leaving && outside)
        });
        self.animals = animals;

        for t in &mut self.tracks {
            t.age += dt;
        }
        self.tracks.retain(|t| t.age < TRACK_LIFE);
        for h in &mut self.hearts {
            h.age += dt;
            h.y -= 7.0 * dt;
        }
        self.hearts.retain(|h| h.age < 1.2);
    }

    /// Lets new animals in, and decides how many there should be.
    fn visits(&mut self, dt: f32, place: &Place, mood: Mood) {
        let night = mood.dark > NIGHT;
        self.until_change -= dt;
        if self.until_change <= 0.0 {
            self.until_change = self.dice.roll(50.0, 110.0);
            let most = if mood.snow > 0.3 { 3.99 } else { 5.99 };
            self.wanted = self.dice.roll(0.6, most) as usize;
        }
        self.until_visit -= dt;
        if self.until_visit <= 0.0 {
            self.until_visit = self.dice.roll(8.0, 22.0);
            self.visit(place, mood, night);
        }

        self.until_flock -= dt;
        if self.until_flock <= 0.0 {
            self.until_flock = self.dice.roll(60.0, 180.0);
            if !night && self.flock.is_none() {
                let right = self.dice.chance(0.5);
                self.flock = Some(Flock {
                    x: if right { -40.0 } else { place.w + 40.0 },
                    y: place.horizon * self.dice.roll(0.2, 0.6),
                    speed: if right { 1.0 } else { -1.0 } * self.dice.roll(9.0, 14.0),
                    size: self.dice.roll(3.0, 7.9) as i32,
                });
            }
        }
        if let Some(f) = &mut self.flock {
            f.x += f.speed * dt;
            if f.x < -60.0 || f.x > place.w + 60.0 {
                self.flock = None;
            }
        }
    }

    fn count(&self, kind: Kind) -> usize {
        self.animals.iter().filter(|a| a.kind == kind).count()
    }

    fn visit(&mut self, place: &Place, mood: Mood, night: bool) {
        if night {
            // Now and then one rabbit cannot sleep.
            let awake = self.animals.iter().any(|a| a.owl);
            if !awake && self.count(Kind::Rabbit) < 3 && self.dice.chance(0.12) {
                self.walk_in(Kind::Rabbit, place);
                if let Some(a) = self.animals.last_mut() {
                    a.owl = true;
                }
            }
            return;
        }
        if self.animals.len() >= self.wanted {
            return;
        }
        let room = self.wanted - self.animals.len();
        let pick = self.dice.roll(0.0, 1.0);
        if pick < 0.35 && self.count(Kind::Bird) == 0 && mood.dark < 0.1 {
            let many = (self.dice.roll(1.0, 3.99) as usize).min(room);
            let from = if self.dice.chance(0.5) {
                -14.0
            } else {
                place.w + 14.0
            };
            let (x, y) = self.free_spot(place);
            let look = self.dice.roll(0.0, 100.0) as i32;
            for i in 0..many {
                let mut a = self.make(Kind::Bird, from - 12.0 * i as f32 * from.signum(), y);
                a.look = look;
                a.z = 80.0 + i as f32 * 5.0;
                let to = self.landing(place, x + i as f32 * 13.0 - 13.0, y);
                start_flight(&mut a, to, 62.0);
                self.animals.push(a);
            }
        } else if pick < 0.65 && self.count(Kind::Deer) < 2 {
            self.walk_in(Kind::Deer, place);
        } else if self.count(Kind::Rabbit) < 3 {
            self.walk_in(Kind::Rabbit, place);
        }
    }

    fn walk_in(&mut self, kind: Kind, place: &Place) {
        let (x, y) = self.free_spot(place);
        let from = if x < place.w / 2.0 {
            -14.0
        } else {
            place.w + 14.0
        };
        let mut a = self.make(kind, from, y);
        go(&mut a, (x, y), Act::Walk);
        self.animals.push(a);
    }

    fn landing(&mut self, place: &Place, x: f32, y: f32) -> (f32, f32, f32) {
        let x = x.clamp(10.0, place.w - 10.0);
        let y = (y + self.dice.roll(-3.0, 3.0)).clamp(place.top, place.bottom);
        if place.in_pond(x, y) {
            (x, place.bottom, 0.0)
        } else {
            (x, y, 0.0)
        }
    }

    /// Reacts to the mouse. Returns true when the animal got scared.
    fn notice(&mut self, a: &mut Animal, dt: f32, place: &Place, hand: &Hand) -> bool {
        let body = match a.kind {
            Kind::Deer => 11.0,
            Kind::Rabbit => 6.0,
            Kind::Bird => 4.0,
        };
        let far = hand.distance(a.x, a.y - a.z - body);
        let trust = self.trust[a.kind as usize];
        if far.is_infinite() || matches!(a.act, Act::Run | Act::Fly) {
            return false;
        }
        let touching = far < body + 3.0;
        // A hand that moves gently over a friend is petting it.
        if touching && trust > 0.5 && hand.speed < 110.0 && a.act != Act::Sleep {
            if hand.speed > 4.0 {
                a.act = Act::Enjoy;
                a.wait = 1.6;
                self.trust[a.kind as usize] = (trust + dt * 0.03).min(1.0);
                if a.heart <= 0.0 {
                    a.heart = 0.9;
                    let x = a.x + self.dice.roll(-5.0, 5.0);
                    let y = a.y - a.z - body * 2.0;
                    self.hearts.push(Heart { x, y, age: 0.0 });
                }
            }
            a.stay = a.stay.max(20.0);
            return false;
        }

        let shy = 1.0 - trust * 0.8;
        let scared = if a.act == Act::Sleep {
            hand.speed > 200.0 && far < 24.0 * shy
        } else {
            (hand.speed > 110.0 && far < 46.0 * shy)
                || (hand.speed > 40.0 && far < 24.0 * shy)
                || (far < body + 2.0 && trust < 0.2)
        };
        if scared {
            self.trust[a.kind as usize] = (trust - 0.04).max(0.0);
            self.flee(a, place, hand);
            return true;
        }
        if hand.calm > 0.5 && far < 55.0 {
            // Sitting quietly together is how they learn.
            self.trust[a.kind as usize] = (trust + dt / 60.0).min(1.0);
            a.stay = a.stay.max(15.0);
        }
        false
    }

    fn flee(&mut self, a: &mut Animal, place: &Place, hand: &Hand) {
        if a.kind == Kind::Bird {
            self.fly_away(a, place);
            return;
        }
        let from = hand.at.map_or(a.x, |p| p.0);
        let side = if a.x < from { -1.0 } else { 1.0 };
        let run = self.dice.roll(60.0, 110.0);
        let y = (a.y + self.dice.roll(-10.0, 10.0)).clamp(place.top, place.bottom);
        let x = a.x + side * run;
        // Running out of the picture means leaving for now.
        a.leaving = x < 4.0 || x > place.w - 4.0;
        let x = if a.leaving { x + side * 30.0 } else { x };
        go(a, (x, y), Act::Run);
    }

    fn fly_away(&mut self, a: &mut Animal, place: &Place) {
        a.leaving = true;
        a.perch = None;
        let side = if a.x < place.w / 2.0 { -1.0 } else { 1.0 };
        let x = a.x + side * self.dice.roll(60.0, 120.0);
        start_flight(a, (x, a.y, 200.0), self.dice.roll(75.0, 95.0));
    }

    fn act(&mut self, a: &mut Animal, dt: f32, place: &Place, mood: Mood, hand: &Hand) {
        match a.act {
            Act::Fly => {
                let Some(f) = &mut a.flight else {
                    a.act = Act::Stand;
                    return;
                };
                f.gone += dt;
                let t = (f.gone / f.length).min(1.0);
                let ease = t * t * (3.0 - 2.0 * t);
                let mix = |from: f32, to: f32, t: f32| from + (to - from) * t;
                a.x = mix(f.from.0, f.to.0, t);
                a.y = mix(f.from.1, f.to.1, t);
                a.z = mix(f.from.2, f.to.2, ease) + (t * PI).sin() * 4.0;
                if t >= 1.0 {
                    a.z = f.to.2;
                    a.flight = None;
                    a.act = Act::Stand;
                    a.wait = self.dice.roll(0.5, 2.0);
                }
            }
            Act::Walk | Act::Run => self.travel(a, dt, place, mood),
            _ => {
                a.wait -= dt;
                if a.act == Act::Sleep && mood.dark < 0.3 {
                    if a.wait <= 0.0 {
                        a.bed = None;
                        a.act = Act::Look;
                        a.wait = 2.0;
                    }
                } else if a.act == Act::Sleep {
                    // Used as a small delay, so they do not all wake at once.
                    a.wait = a.wait.max(5.0 + (a.look % 20) as f32);
                } else if a.wait <= 0.0 {
                    self.decide(a, place, mood, hand);
                }
            }
        }
    }

    fn travel(&mut self, a: &mut Animal, dt: f32, place: &Place, mood: Mood) {
        let run = a.act == Act::Run;
        a.wait -= dt;
        let (dx, dy) = (a.goal.0 - a.x, a.goal.1 - a.y);
        let far = dx.hypot(dy);
        if far < 1.0 || a.wait <= 0.0 {
            a.z = 0.0;
            a.act = if run { Act::Look } else { Act::Stand };
            a.wait = self.dice.roll(0.4, 2.0);
            if a.bed.is_some() && far < 1.0 {
                a.act = Act::Sleep;
                a.left = true;
            }
            return;
        }
        // Rabbits and birds hop: they move in the air and rest in between.
        let (speed, hop, rest, height) = match (a.kind, run) {
            (Kind::Deer, false) => (11.0, 0.0, 0.0, 0.0),
            (Kind::Deer, true) => (62.0, 0.42, 0.0, 5.0),
            (Kind::Rabbit, false) => (30.0, 0.34, 0.45, 3.0),
            (Kind::Rabbit, true) => (78.0, 0.28, 0.0, 5.0),
            (Kind::Bird, _) => (24.0, 0.18, 0.3, 2.0),
        };
        let mut step = speed * dt;
        if hop > 0.0 {
            let t = a.clock % (hop + rest);
            let before = (a.clock - dt) % (hop + rest);
            a.z = if t < hop {
                (t / hop * PI).sin() * height
            } else {
                step = 0.0;
                0.0
            };
            if t < before {
                self.leave_track(a, mood);
            }
        } else if a.clock % 0.5 < dt {
            self.leave_track(a, mood);
        }
        let step = step.min(far);
        let (mut x, mut y) = (a.x + dx / far * step, a.y + dy / far * step);
        if place.in_pond(x, y) {
            // Walk around the water on the nearer side.
            let (_, py, _, _) = place.pond;
            let down = if a.y < py - 2.0 { -1.0 } else { 1.0 };
            x = a.x + dx.signum() * step * 0.5;
            y = a.y + down * step;
            let mut tries = 0;
            while place.in_pond(x, y) && tries < 40 {
                y += down * 0.5;
                tries += 1;
            }
        }
        if dx.abs() > 1.0 {
            a.left = dx < 0.0;
        }
        (a.x, a.y) = (x, y);
    }

    fn leave_track(&mut self, a: &Animal, mood: Mood) {
        if mood.snow > 0.05 {
            self.tracks.push(Track {
                x: a.x as i32,
                y: a.y as i32,
                age: 0.0,
            });
        }
    }

    /// Chooses what to do next.
    fn decide(&mut self, a: &mut Animal, place: &Place, mood: Mood, hand: &Hand) {
        let night = mood.dark > NIGHT;
        if a.kind == Kind::Bird {
            self.decide_bird(a, place, mood);
            return;
        }
        if !night {
            a.bed = None;
        }
        if night && !a.owl {
            let beds = if a.kind == Kind::Deer { 0..1 } else { 1..3 };

            let bed = a
                .bed
                .or_else(|| beds.clone().find(|b| !self.beds.contains(b)));
            if let Some(&spot) = bed.and_then(|b| place.beds.get(b)) {
                a.bed = bed;
                self.beds.extend(bed);
                go(a, spot, Act::Walk);
                return;
            }
            a.stay = 0.0;
        }
        if a.stay <= 0.0 || (a.owl && !night && mood.dark < 0.1) {
            a.leaving = true;
            a.owl = false;
            let x = if a.x < place.w / 2.0 {
                -30.0
            } else {
                place.w + 30.0
            };
            go(a, (x, a.y), Act::Walk);
            return;
        }

        let trust = self.trust[a.kind as usize];
        if let Some((mx, my)) = hand.at {
            let far = hand.distance(a.x, a.y - 6.0);
            let gap = 5.0 + (1.0 - trust) * 30.0;
            if hand.calm > 2.0 && far < 110.0 && far > gap + 6.0 && self.dice.chance(0.65) {
                // Curious: come a part of the way, then look.
                let feet = (my + 6.0).clamp(place.top, place.bottom);
                let side = if a.x < mx { -1.0 } else { 1.0 };
                let to = mx + side * gap;
                let part = self.dice.roll(0.35, 0.8);
                let goal = (a.x + (to - a.x) * part, a.y + (feet - a.y) * part);
                if !place.in_pond(goal.0, goal.1) {
                    go(a, goal, Act::Walk);
                    return;
                }
            }
            if far < 60.0 && self.dice.chance(0.5) {
                a.left = mx < a.x;
                a.act = Act::Look;
                a.wait = self.dice.roll(1.5, 3.5);
                return;
            }
        }

        let pick = self.dice.roll(0.0, 1.0);
        if pick < 0.42 {
            a.act = Act::Eat;
            a.wait = self.dice.roll(3.0, 8.0);
        } else if pick < 0.62 {
            a.act = Act::Look;
            a.wait = self.dice.roll(1.5, 4.0);
        } else if pick < 0.72 && a.kind == Kind::Deer && a.x < place.pond.0 {
            let (px, py, rx, _) = place.pond;
            let shore = (px - rx - 12.0, py + 2.0);
            if (a.x - shore.0).abs() < 2.0 {
                a.left = false;
                a.act = Act::Eat;
                a.wait = self.dice.roll(4.0, 7.0);
            } else {
                go(a, shore, Act::Walk);
            }
        } else {
            let x = (a.x + self.dice.roll(-65.0, 65.0)).clamp(14.0, place.w - 14.0);
            let y = (a.y + self.dice.roll(-14.0, 14.0)).clamp(place.top, place.bottom);
            if place.in_pond(x, y) {
                a.act = Act::Look;
                a.wait = 1.0;
            } else {
                go(a, (x, y), Act::Walk);
            }
        }
    }

    fn decide_bird(&mut self, a: &mut Animal, place: &Place, mood: Mood) {
        if a.stay <= 0.0 || mood.dark > 0.2 {
            self.fly_away(a, place);
            return;
        }
        let pick = self.dice.roll(0.0, 1.0);
        if let Some(perch) = a.perch {
            if pick < 0.3 {
                a.perch = None;
                let (x, y) = self.free_spot(place);
                let to = self.landing(place, x, y);
                start_flight(a, to, 62.0);
            } else {
                a.act = Act::Look;
                a.left = self.dice.chance(0.5);
                a.wait = self.dice.roll(1.5, 5.0);
                a.y = perch.y;
            }
        } else if pick < 0.45 {
            a.act = Act::Eat;
            a.wait = self.dice.roll(1.5, 4.0);
        } else if pick < 0.6 {
            a.act = Act::Look;
            a.wait = self.dice.roll(0.8, 2.5);
        } else if pick < 0.7 && !place.perches.is_empty() {
            let i = self.dice.roll(0.0, place.perches.len() as f32) as usize;
            let perch = place.perches[i.min(place.perches.len() - 1)];
            a.perch = Some(perch);
            start_flight(a, (perch.x, perch.y, perch.height), 62.0);
        } else {
            let x = (a.x + self.dice.roll(-18.0, 18.0)).clamp(8.0, place.w - 8.0);
            let y = (a.y + self.dice.roll(-4.0, 4.0)).clamp(place.top, place.bottom);
            if place.in_pond(x, y) {
                a.wait = 0.5;
            } else {
                go(a, (x, y), Act::Walk);
            }
        }
    }

    /// True when an animal stands or lies on the grass at this spot.
    pub fn presses(&self, x: i32, y: i32) -> bool {
        self.animals.iter().any(|a| {
            let (wide, deep) = match (a.kind, a.act) {
                (Kind::Deer, Act::Sleep) => (9.0, 6.0),
                (Kind::Deer, _) => (7.0, 3.0),
                (Kind::Rabbit, Act::Sleep) => (7.0, 6.0),
                (Kind::Rabbit, _) => (5.0, 4.0),
                (Kind::Bird, _) => (3.0, 3.0),
            };
            let (dx, dy) = ((x as f32 - a.x).abs(), y as f32 - a.y);
            a.z < 1.0 && dx < wide && (-1.0..deep).contains(&dy)
        })
    }

    /// Feet lines of all animals, for drawing them between the grass.
    pub fn order(&self) -> Vec<(i32, usize)> {
        let all = self.animals.iter().enumerate();
        let mut order: Vec<_> = all.map(|(i, a)| (a.y as i32, i)).collect();
        order.sort_unstable();
        order
    }

    pub fn draw_flock(&self, f: &mut Canvas, time: f32) {
        let Some(flock) = &self.flock else { return };
        for i in 0..flock.size {
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            let row = ((i + 1) / 2) as f32;
            let back = -flock.speed.signum() * row * 7.0;
            let x = (flock.x + back) as i32;
            let y = (flock.y + side * row * 3.0 + (time * 0.9 + row).sin()) as i32;
            let up = (time * 6.0 + i as f32 * 0.9).sin() > 0.0;
            let wing = if up { -1 } else { 1 };
            let colour = Ramp::BackTrunk.at(0.0);
            f.set(x, y, colour);
            for side in [-1, 1] {
                f.set(x + side, y, colour);
                f.set(x + side * 2, y + wing, colour);
            }
        }
    }

    /// Footprints only show where there is snow.
    pub fn draw_tracks(&self, f: &mut Canvas) {
        for t in &self.tracks {
            let gone = t.age / TRACK_LIFE;
            for (k, dx) in [0, 2].into_iter().enumerate() {
                let (x, y) = (t.x + dx, t.y - k as i32);
                if x < 0 || y < 0 || x >= f.w || y >= f.h || hash(x, y + 200) < gone {
                    continue;
                }
                if Ramp::Snow.has(f.px[(y * f.w + x) as usize]) {
                    f.set(x, y, Ramp::Snow.at(0.0));
                }
            }
        }
    }

    pub fn draw_animal(&self, f: &mut Canvas, i: usize, mood: Mood, wind: impl Fn(f32) -> f32) {
        let a = &self.animals[i];
        let sway = match (a.act, a.perch) {
            (Act::Fly, _) | (_, None) => 0.0,
            (_, Some(p)) => wind(p.x) * p.sway,
        };
        let x = (a.x + sway).round() as i32;
        let y = a.y.round() as i32;
        let (sprite, squash, legs) = a.pose();
        let w = sprites::width(sprite);
        if a.perch.is_none() && a.act != Act::Fly {
            let half = w / 2 - 2;
            for dx in -half..=half {
                shade(f, x + dx, y);
                if dx.abs() < half {
                    shade(f, x + dx, y + 1);
                }
            }
        }

        let coat = match a.kind {
            Kind::Deer => Ramp::Deer,
            Kind::Rabbit if mood.snow > 0.3 => Ramp::WhiteRabbit,
            Kind::Rabbit => Ramp::Rabbit,
            Kind::Bird if a.look % 2 == 0 => Ramp::BlueBird,
            Kind::Bird => Ramp::Robin,
        };
        let blink = (a.clock + a.look as f32).rem_euclid(3.7) < 0.14;
        let shut = blink || matches!(a.act, Act::Sleep | Act::Enjoy);
        let antlers = a.look % 2 == 0;
        let colour = |c: char| -> Option<u8> {
            let bird = a.kind == Kind::Bird;
            Some(match c {
                'o' if a.kind == Kind::Rabbit => coat.nth(1),
                'o' => coat.nth(2),
                'h' if bird => coat.nth(1),
                'h' => coat.nth(3),
                's' if bird || a.kind == Kind::Rabbit => coat.nth(0),
                's' => coat.nth(1),
                'l' if bird || a.kind == Kind::Rabbit => coat.nth(3),
                'l' | 'w' => coat.nth(4),
                'd' if bird => Ramp::Detail.nth(0),
                'd' => coat.nth(0),
                'a' if antlers => coat.nth(0),
                'K' if shut && a.kind == Kind::Rabbit => coat.nth(1),
                'K' if shut => coat.nth(2),
                'k' if shut && a.kind == Kind::Deer => coat.nth(1),
                'k' if shut => coat.nth(0),
                'K' | 'k' => Ramp::Detail.nth(0),
                'p' => Ramp::Detail.nth(1),
                'y' => Ramp::Detail.nth(2),
                _ => return None,
            })
        };
        let rows = sprite.len() as i32;
        let foot = y - a.z.round() as i32;
        for (r, row) in sprite.iter().enumerate() {
            let r = r as i32;
            let row = match legs {
                Some(legs) if r >= rows - 4 => legs[(r - rows + 4) as usize],
                _ => row,
            };
            // Leaving out one row of the body makes it breathe or chew.
            let down = match squash {
                Some(out) if r == out => continue,
                Some(out) if r < out => 1,
                _ => 0,
            };
            let py = foot - rows + 1 + r + down;
            for (c, letter) in row.chars().enumerate() {
                if let Some(ink) = colour(letter) {
                    let c = c as i32;
                    let c = if a.left { c } else { w - 1 - c };
                    f.set(x - w / 2 + c, py, ink);
                }
            }
        }
        if a.act == Act::Sleep {
            self.draw_sleep(f, a, x, foot - rows);
        }
    }

    /// Small letters that rise from a sleeping animal.
    fn draw_sleep(&self, f: &mut Canvas, a: &Animal, x: i32, top: i32) {
        let t = (a.clock * 0.35 + a.look as f32 * 0.1).rem_euclid(2.0);
        if t > 1.0 {
            return;
        }
        let x = x - 3 + ((t * TAU).sin() * 1.5) as i32;
        let y = top - 1 - (t * 8.0) as i32;
        for (dx, dy) in [(0, -2), (1, -2), (2, -2), (1, -1), (0, 0), (1, 0), (2, 0)] {
            f.set(x + dx, y + dy, Ramp::Star.at(0.5));
        }
    }

    pub fn draw_hearts(&self, f: &mut Canvas) {
        for h in &self.hearts {
            let x = h.x + (h.age * 5.0).sin();
            for (r, row) in sprites::HEART.iter().enumerate() {
                for (c, letter) in row.chars().enumerate() {
                    if letter == 'x' {
                        let (px, py) = (x as i32 + c as i32 - 1, h.y as i32 + r as i32);
                        f.set(px, py, Ramp::Detail.nth(3));
                    }
                }
            }
        }
    }
}

fn shade(f: &mut Canvas, x: i32, y: i32) {
    if x < 0 || y < 0 || x >= f.w || y >= f.h {
        return;
    }
    let under = f.px[(y * f.w + x) as usize];
    let colour = if Ramp::Snow.has(under) {
        Ramp::Snow
    } else {
        Ramp::Shade
    };
    f.set(x, y, colour.at(0.0));
}

fn go(a: &mut Animal, goal: (f32, f32), act: Act) {
    a.goal = goal;
    a.act = act;
    a.clock = 0.0;
    // Long enough for any way, so that nobody walks on the spot forever.
    a.wait = 60.0;
}

fn start_flight(a: &mut Animal, to: (f32, f32, f32), speed: f32) {
    let from = (a.x, a.y, a.z);
    let far = (to.0 - from.0).hypot(to.2 - from.2);
    if (to.0 - from.0).abs() > 1.0 {
        a.left = to.0 < from.0;
    }
    a.flight = Some(Flight {
        from,
        to,
        length: (far / speed).max(0.4),
        gone: 0.0,
    });
    a.act = Act::Fly;
}

impl Animal {
    /// The sprite for this moment, a row to leave out, and other legs.
    fn pose(&self) -> (Sprite, Option<i32>, Option<Sprite>) {
        let t = self.clock;
        let breath = (t * 1.6).sin() > 0.3;
        let chew = (t * 9.0).sin() > 0.0 && (t * 0.9).sin() > -0.3;
        let when = |on: bool, row: i32| on.then_some(row);
        match self.kind {
            Kind::Deer => match self.act {
                Act::Eat => (sprites::DEER_EAT, when(chew, 3), None),
                Act::Sleep => (sprites::DEER_LIE, when(breath, 5), None),
                Act::Walk => {
                    let step = (t * 5.0) as i32 % 4;
                    let legs = match step {
                        1 => Some(sprites::DEER_LEGS[0]),
                        3 => Some(sprites::DEER_LEGS[1]),
                        _ => None,
                    };
                    (sprites::DEER, None, legs)
                }
                Act::Run => {
                    let legs = sprites::DEER_LEGS[usize::from(self.z < 2.0)];
                    (sprites::DEER, None, Some(legs))
                }
                _ => (sprites::DEER, when(breath, 15), None),
            },
            Kind::Rabbit => match self.act {
                Act::Sleep => (sprites::RABBIT_LIE, when(breath, 3), None),
                Act::Look => (sprites::RABBIT_UP, None, None),
                Act::Eat => (sprites::RABBIT, when(chew, 10), None),
                Act::Walk | Act::Run if self.z > 0.5 => (sprites::RABBIT_HOP, None, None),
                _ => (sprites::RABBIT, when(breath, 10), None),
            },
            Kind::Bird => match self.act {
                Act::Fly => {
                    let flap = (t * 14.0) as usize % 2;
                    (sprites::BIRD_FLY[flap], None, None)
                }
                Act::Eat if (t * 5.0).sin() > 0.0 => (sprites::BIRD_PECK, None, None),
                _ => (sprites::BIRD, None, None),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DAY: Mood = Mood {
        dark: 0.0,
        snow: 0.0,
    };
    const STEP: f32 = 1.0 / 30.0;

    fn place() -> Place {
        Place {
            w: 320.0,
            top: 133.0,
            bottom: 161.0,
            pond: (212.0, 146.0, 55.0, 10.0),
            beds: vec![(105.0, 146.0), (52.0, 150.0), (66.0, 153.0)],
            perches: vec![Perch {
                x: 75.0,
                y: 138.0,
                height: 58.0,
                sway: 3.0,
            }],
            horizon: 92.0,
        }
    }

    /// Only one rabbit, in the middle of a quiet meadow.
    fn lonely() -> Life {
        let mut life = Life::empty();
        let mut a = life.make(Kind::Rabbit, 100.0, 150.0);
        a.stay = 1e6;
        life.animals.push(a);
        life
    }

    #[test]
    fn long_days_and_nights_stay_in_order() {
        let place = place();
        for seed in 0..6 {
            let mut life = Life::new(seed, &place, DAY);
            let hand = Hand::default();
            let (mut total, mut steps, mut flew) = (0, 0, false);
            for i in 0..30 * 60 * 24 {
                // Twelve minutes of day, twelve of night, in snow or not.
                let minute = i as f32 / 1800.0;
                let mood = Mood {
                    dark: ((minute - 12.0) * 2.0).clamp(0.0, 1.0),
                    snow: if seed % 2 == 0 { 0.0 } else { 0.8 },
                };
                life.update(STEP, &place, mood, &hand);
                assert!(life.animals.len() <= 5, "too many animals");
                for a in &life.animals {
                    let wet = a.act != Act::Fly && place.in_pond(a.x, a.y);
                    assert!(
                        !wet,
                        "{:?} {:?} in the pond at {},{}",
                        a.kind, a.act, a.x, a.y
                    );
                    flew |= a.act == Act::Fly;
                }
                if minute < 12.0 {
                    total += life.animals.len();
                    steps += 1;
                }
            }
            let usual = total as f32 / steps as f32;
            assert!((1.0..4.5).contains(&usual), "seed {seed}: {usual}");
            assert!(flew, "no birds came");
            let asleep = life.animals.iter().filter(|a| a.act == Act::Sleep);
            let awake = life.animals.iter().filter(|a| a.act != Act::Sleep);
            assert!(awake.count() <= 1);
            assert!(asleep.count() <= place.beds.len());
        }
    }

    #[test]
    fn they_sleep_at_night_and_wake_in_the_morning() {
        let place = place();
        let night = Mood {
            dark: 1.0,
            snow: 0.0,
        };
        let mut life = Life::new(3, &place, night);
        assert_eq!(life.animals.len(), 3);
        for _ in 0..30 * 30 {
            life.update(STEP, &place, night, &Hand::default());
        }
        let sleeping = |l: &Life| l.animals.iter().filter(|a| a.act == Act::Sleep).count();
        assert_eq!(sleeping(&life), 3);
        for _ in 0..30 * 40 {
            life.update(STEP, &place, DAY, &Hand::default());
        }
        assert_eq!(sleeping(&life), 0);
    }

    #[test]
    fn a_fast_mouse_scares_them() {
        let place = place();
        let mut life = lonely();
        let mut hand = Hand::default();
        for i in 0..30 {
            let x = 200.0 - i as f32 * 7.0;
            hand.update(STEP, Some((x, 145.0)));
            life.update(STEP, &place, DAY, &hand);
        }
        let ran = life.animals.first().is_none_or(|a| a.act == Act::Run);
        assert!(ran, "the rabbit did not run");
    }

    #[test]
    fn a_patient_mouse_makes_a_friend_to_pet() {
        let place = place();
        let mut life = lonely();
        let mut hand = Hand::default();
        for _ in 0..30 * 120 {
            hand.update(STEP, Some((130.0, 144.0)));
            life.update(STEP, &place, DAY, &hand);
        }
        assert!(life.trust[0] > 0.5, "trust {}", life.trust[0]);
        // Move slowly over to it, then stroke it.
        for i in 0..30 * 12 {
            let (ax, ay) = (life.animals[0].x, life.animals[0].y - 6.0);
            let (mx, my) = hand.at.unwrap();
            let (dx, dy) = (ax - mx, ay - my);
            let far = dx.hypot(dy).max(0.01);
            let go = (20.0 * STEP).min(far);
            let wiggle = (i as f32 * 0.4).sin() * 0.5;
            hand.update(
                STEP,
                Some((mx + dx / far * go + wiggle, my + dy / far * go)),
            );
            life.update(STEP, &place, DAY, &hand);
        }
        assert_eq!(life.animals[0].act, Act::Enjoy);
        assert!(!life.hearts.is_empty());
    }

    #[test]
    fn every_letter_of_every_sprite_is_known() {
        let all: [Sprite; 14] = [
            sprites::DEER,
            sprites::DEER_LEGS[0],
            sprites::DEER_LEGS[1],
            sprites::DEER_EAT,
            sprites::DEER_LIE,
            sprites::RABBIT,
            sprites::RABBIT_HOP,
            sprites::RABBIT_UP,
            sprites::RABBIT_LIE,
            sprites::BIRD,
            sprites::BIRD_PECK,
            sprites::BIRD_FLY[0],
            sprites::BIRD_FLY[1],
            sprites::SNAIL,
        ];
        for sprite in all {
            for row in sprite {
                assert_eq!(row.len() as i32, sprites::width(sprite), "{row}");
                assert!(row.chars().all(|c| "ohslwdapyKk.".contains(c)), "{row}");
            }
        }
    }
}
