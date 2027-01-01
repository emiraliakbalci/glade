//! Rabbits, deer and birds: when they come, what they do and how they learn
//! to trust the mouse.

use crate::art::{Canvas, Dice, Ramp, hash};
use crate::sound::Voice;
use crate::sprites::{self, Sprite};
use std::f32::consts::{PI, TAU};
use std::fmt::Write;

/// The places in the forest that animals know about.
pub struct Place {
    pub w: f32,
    /// Where feet can stand in the clearing, from back to front.
    pub top: f32,
    pub bottom: f32,
    /// Middle and size of the pond.
    pub pond: (f32, f32, f32, f32),
    /// Deep hollows that the player dug.
    pub pools: Vec<(f32, f32, f32, f32)>,
    /// Sleeping places. The first one is for deer.
    pub beds: Vec<(f32, f32)>,
    pub perches: Vec<Perch>,
    /// Dry places under trees and bushes.
    pub shelters: Vec<(f32, f32)>,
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
        self.water_at(x, y).is_some()
    }

    /// The middle line of the water at this spot, if there is any.
    fn water_at(&self, x: f32, y: f32) -> Option<f32> {
        let wet = |(px, py, rx, ry): (f32, f32, f32, f32), side: f32, deep: f32| {
            let far = ((x - px) / (rx + side)).powi(2) + ((y - py) / (ry + deep)).powi(2);
            (far < 1.0).then_some(py)
        };
        let pools = self.pools.iter();
        wet(self.pond, 8.0, 3.0).or_else(|| pools.copied().find_map(|p| wet(p, 5.0, 1.5)))
    }
}

/// What the animals notice about the hour and the season.
#[derive(Clone, Copy)]
pub struct Mood {
    pub dark: f32,
    pub snow: f32,
    /// Around sunset, when the fox comes.
    pub evening: bool,
    pub rain: f32,
    /// How badly dry or flooded the forest is.
    pub hard: f32,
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
    Fox,
    Cat,
    Dog,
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
    /// A nap, or lying down tired.
    Rest,
}

/// A plan that takes more than one step.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Mission {
    None,
    /// The dog runs after the mouse.
    Chase,
    /// The dog runs to the stick.
    Fetch,
    /// The dog brings the stick back.
    Return,
    /// The cat sneaks up on this spot.
    Stalk(f32, f32),
    Crouch(f32, f32),
    Pounce,
    /// On the way to a treat.
    Treat(f32, f32),
}

pub struct Treat {
    pub x: f32,
    pub y: f32,
    look: i32,
    age: f32,
}

/// Names of the kinds in the save file, in the order of `Kind`.
const NAMES: [&str; 6] = ["rabbit", "deer", "bird", "fox", "cat", "dog"];

/// The stick that the dog plays with.
struct Stick {
    from: (f32, f32),
    to: (f32, f32),
    /// Seconds in the air.
    gone: f32,
    held: bool,
    /// Seconds on the ground.
    age: f32,
}

const THROW: f32 = 0.9;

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
    mission: Mission,
    /// Breath left for running after things, from 0.0 to 1.0.
    breath: f32,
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
    trust: [f32; 6],
    stick: Option<Stick>,
    pub treats: Vec<Treat>,
    /// Small things a cat could sneak up on.
    prey: Vec<(f32, f32)>,
    /// How many animals the forest would like to have now.
    wanted: usize,
    /// Few animals (below 1.0) or many.
    pub crowd: f32,
    until_change: f32,
    until_visit: f32,
    tracks: Vec<Track>,
    hearts: Vec<Heart>,
    flock: Option<Flock>,
    until_flock: f32,
    /// Sleeping places that are taken.
    beds: Vec<usize>,
    /// What could be heard, and where.
    pub heard: Vec<(Voice, f32)>,
    until_bark: f32,
    /// Sounds have their own dice, so that they never change what happens.
    bark_dice: Dice,
}

/// Seconds that tracks stay in the snow.
const TRACK_LIFE: f32 = 120.0;
const NIGHT: f32 = 0.6;
/// Rain that sends animals under the trees.
const WET: f32 = 0.3;

impl Life {
    pub fn empty() -> Self {
        Self {
            heard: Vec::new(),
            until_bark: 0.0,
            bark_dice: Dice::new(5),
            dice: Dice::new(1),
            animals: Vec::new(),
            // Cats and dogs already know people.
            trust: [0.0, 0.0, 0.0, 0.0, 0.3, 0.45],
            stick: None,
            treats: Vec::new(),
            prey: Vec::new(),
            wanted: 0,
            crowd: 1.0,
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
                if bed == 3 && !life.dice.chance(0.4) {
                    continue;
                }
                let kind = match bed {
                    0 => Kind::Deer,
                    3 => Kind::Fox,
                    _ => Kind::Rabbit,
                };
                let mut a = life.make(kind, spot.0, spot.1);
                a.bed = Some(bed);
                a.act = Act::Sleep;
                a.wait = life.dice.roll(0.0, 20.0);
                life.animals.push(a);
            }
        } else {
            let pick = life.dice.roll(0.0, 1.0);
            let other = match pick {
                _ if pick < 0.4 => Kind::Dog,
                _ if pick < 0.7 => Kind::Cat,
                _ => Kind::Deer,
            };
            for kind in [Kind::Rabbit, other] {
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
            mission: Mission::None,
            breath: 1.0,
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

    /// `butterflies` are the ones a cat could try to catch.
    pub fn update(
        &mut self,
        dt: f32,
        place: &Place,
        mood: Mood,
        hand: &Hand,
        butterflies: &[(f32, f32)],
    ) {
        self.visits(dt, place, mood);
        self.call(dt);
        let mut startled_birds = false;
        self.beds = self.animals.iter().filter_map(|a| a.bed).collect();
        let hunters: Vec<_> = self
            .animals
            .iter()
            .map(|a| (a.kind, a.x, a.y, a.act == Act::Run))
            .collect();
        self.prey.clear();
        self.prey.extend(butterflies);
        let birds = self.animals.iter().filter(|a| a.sits_on_ground());
        self.prey.extend(birds.map(|a| (a.x, a.y)));
        if let Some(stick) = &mut self.stick {
            stick.gone += dt;
            if stick.gone > THROW && !stick.held {
                stick.age += dt;
            }
            if stick.age > 20.0 {
                self.stick = None;
            }
        }
        let mut animals = std::mem::take(&mut self.animals);
        for a in &mut animals {
            a.clock += dt;
            a.stay -= dt;
            a.heart -= dt;
            let mut fled = self.notice(a, dt, place, hand);
            for &(kind, x, y, fast) in &hunters {
                let far = (a.x - x).hypot(a.y - y);
                if a.sits_on_ground() {
                    let close = match kind {
                        Kind::Dog => fast && far < 26.0,
                        Kind::Cat => fast && far < 22.0,
                        _ => false,
                    };
                    if close {
                        self.fly_away(a, place);
                        fled = true;
                    }
                } else if a.kind == Kind::Rabbit
                    && kind == Kind::Fox
                    && far < 38.0
                    && !matches!(a.act, Act::Sleep | Act::Run | Act::Enjoy)
                {
                    self.run_from(a, x, place);
                }
            }
            startled_birds |= fled && a.kind == Kind::Bird;
            self.act(a, dt, place, mood, hand);
        }
        // When one bird flies up, the others follow.
        if startled_birds {
            for a in &mut animals {
                if a.sits_on_ground() {
                    self.fly_away(a, place);
                }
            }
        }
        animals.retain(|a| {
            let outside = a.x < -18.0 || a.x > place.w + 18.0 || a.z > 190.0;
            !(a.leaving && outside)
        });
        self.animals = animals;

        for t in &mut self.treats {
            t.age += dt;
        }
        self.treats.retain(|t| t.age < 600.0);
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

    /// The dog barks a little when it is happy, and the fox calls now and then.
    fn call(&mut self, dt: f32) {
        self.until_bark -= dt;
        for a in &self.animals {
            if a.act == Act::Sleep {
                continue;
            }
            let (voice, often) = match a.kind {
                Kind::Fox => (Voice::Fox, 1.0 / 45.0),
                Kind::Dog if a.mission == Mission::Chase => (Voice::Bark, 0.5),
                Kind::Dog => (Voice::Bark, 1.0 / 50.0),
                _ => continue,
            };
            if self.until_bark <= 0.0 && self.bark_dice.chance(often * dt) {
                self.heard.push((voice, a.x));
                self.until_bark = 5.0;
            }
        }
    }

    /// Where a cat is being petted.
    pub fn purrs(&self) -> Option<f32> {
        let cat = |a: &&Animal| a.kind == Kind::Cat && a.act == Act::Enjoy;
        self.animals.iter().find(cat).map(|a| a.x)
    }

    /// Lets new animals in, and decides how many there should be.
    fn visits(&mut self, dt: f32, place: &Place, mood: Mood) {
        let night = mood.dark > NIGHT;
        self.until_change -= dt;
        if self.until_change <= 0.0 {
            self.until_change = self.dice.roll(50.0, 110.0);
            let most = if mood.snow > 0.3 { 3.99 } else { 5.99 };
            self.wanted =
                (self.dice.roll(0.6, most) * (1.0 - mood.hard * 0.7) * self.crowd) as usize;
        }
        // The smell of food brings guests sooner.
        if !self.treats.is_empty() && !night {
            self.until_visit = self.until_visit.min(5.0);
            let guests = if mood.snow > 0.3 { 3.0 } else { 4.0 } * self.crowd;
            self.wanted = self.wanted.max(guests as usize);
        }
        self.until_visit -= dt;
        if self.until_visit <= 0.0 {
            let slow = if mood.rain > WET { 3.0 } else { 1.0 };
            self.until_visit = self.dice.roll(8.0, 22.0) * slow;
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
        // The fox comes in the evening. Cat and dog drop by on any day.
        let fox = if mood.evening { 0.4 } else { 0.03 };
        for (kind, part) in [(Kind::Fox, fox), (Kind::Dog, 0.18), (Kind::Cat, 0.18)] {
            if self.count(kind) == 0 && self.dice.chance(part) {
                self.walk_in(kind, place);
                return;
            }
        }
        let room = self.wanted - self.animals.len();
        let (rabbits, deer) = if self.crowd > 1.2 { (5, 3) } else { (3, 2) };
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
        } else if pick < 0.65 && self.count(Kind::Deer) < deer {
            self.walk_in(Kind::Deer, place);
        } else if self.count(Kind::Rabbit) < rabbits {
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
        if kind == Kind::Dog {
            self.heard.push((Voice::Bark, from));
        }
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
            Kind::Fox | Kind::Cat | Kind::Dog => 7.0,
        };
        let busy = matches!(a.mission, Mission::Fetch | Mission::Return);
        let far = hand.distance(a.x, a.y - a.z - body);
        let trust = self.trust[a.kind as usize];
        if far.is_infinite() || busy || matches!(a.act, Act::Run | Act::Fly) {
            return false;
        }
        let touching = far < body + 3.0;
        // A hand that moves gently over a friend is petting it.
        if touching && trust > 0.5 && hand.speed < 110.0 && a.act != Act::Sleep {
            if hand.speed > 4.0 {
                a.mission = Mission::None;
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

        if a.kind == Kind::Dog {
            // A dog is never afraid: a fast mouse is an invitation.
            if hand.speed > 45.0 && far < 95.0 && a.breath > 0.4 && !a.leaving {
                a.mission = Mission::Chase;
                a.stay = a.stay.max(25.0);
            }
            if far < 55.0 && hand.calm > 0.5 {
                self.trust[a.kind as usize] = (trust + dt / 15.0).min(1.0);
                a.stay = a.stay.max(15.0);
            }
            return false;
        }

        let shy = 1.0 - trust * 0.8;
        let scared = if a.act == Act::Sleep {
            hand.speed > 200.0 && far < 24.0 * shy
        } else if a.kind == Kind::Cat {
            hand.speed > 130.0 && far < 30.0 * shy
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
            let patience = if a.kind == Kind::Cat { 25.0 } else { 60.0 };
            self.trust[a.kind as usize] = (trust + dt / patience).min(1.0);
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
        self.run_from(a, from, place);
    }

    fn run_from(&mut self, a: &mut Animal, from: f32, place: &Place) {
        a.mission = Mission::None;
        let side = if a.x < from { -1.0 } else { 1.0 };
        let run = self.dice.roll(60.0, 110.0);
        let y = (a.y + self.dice.roll(-10.0, 10.0)).clamp(place.top, place.bottom);
        let x = a.x + side * run;
        // Running out of the picture means leaving for now.
        a.leaving = x < 4.0 || x > place.w - 4.0;
        let x = if a.leaving { x + side * 30.0 } else { x };
        let y = if place.in_pond(x, y) { place.bottom } else { y };
        go(a, (x, y), Act::Run);
    }

    fn fly_away(&mut self, a: &mut Animal, place: &Place) {
        self.heard.push((Voice::Wings, a.x));
        a.leaving = true;
        a.perch = None;
        let side = if a.x < place.w / 2.0 { -1.0 } else { 1.0 };
        let x = a.x + side * self.dice.roll(60.0, 120.0);
        start_flight(a, (x, a.y, 200.0), self.dice.roll(75.0, 95.0));
    }

    fn act(&mut self, a: &mut Animal, dt: f32, place: &Place, mood: Mood, hand: &Hand) {
        if a.mission != Mission::None {
            self.follow_plan(a, dt, place, mood, hand);
            return;
        }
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
                if a.act == Act::Sleep && self.smells(a).is_some() {
                    // Food is worth waking up for.
                    if self.dice.chance(dt * 0.25) {
                        a.act = Act::Look;
                        a.wait = 1.2;
                    }
                } else if a.act == Act::Sleep && mood.dark < 0.3 {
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
            (Kind::Fox, false) => (17.0, 0.0, 0.0, 0.0),
            (Kind::Fox, true) => (72.0, 0.34, 0.0, 3.0),
            (Kind::Cat, false) if a.mission != Mission::None => (8.0, 0.0, 0.0, 0.0),
            (Kind::Cat, false) => (13.0, 0.0, 0.0, 0.0),
            (Kind::Cat, true) => (76.0, 0.36, 0.0, 5.0),
            (Kind::Dog, false) => (20.0, 0.0, 0.0, 0.0),
            (Kind::Dog, true) => (74.0, 0.3, 0.0, 3.0),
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
        if let Some(py) = place.water_at(x, y) {
            // Walk around the water on the nearer side.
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
        if let Some((x, y)) = self.smells(a) {
            if a.kind != Kind::Bird || (a.perch.is_none() && (a.x - x).abs() < 40.0) {
                a.mission = Mission::Treat(x, y);
                return;
            } else if !place.in_pond(x + 9.0, y) {
                a.perch = None;
                start_flight(a, (x + 9.0, y, 0.0), 62.0);
                return;
            }
        }
        let night = mood.dark > NIGHT;
        if mood.rain > WET && (!night || a.owl) && !a.leaving && self.take_shelter(a, place) {
            return;
        }
        if a.kind == Kind::Bird {
            self.decide_bird(a, place, mood);
            return;
        }
        if !night {
            a.bed = None;
        }
        if night && !a.owl {
            let beds = match a.kind {
                Kind::Deer => 0..1,
                Kind::Rabbit => 1..3,
                Kind::Fox => 3..4,
                // Cat and dog go home.
                _ => 0..0,
            };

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

        if a.kind == Kind::Cat && self.dice.chance(0.3) {
            let near = |p: &&(f32, f32)| {
                let far = (p.0 - a.x).hypot(p.1 - a.y);
                (30.0..140.0).contains(&far) && p.0 > 10.0 && p.0 < place.w - 10.0
            };
            if let Some(&(x, y)) = self.prey.iter().find(near) {
                let y = y.clamp(place.top, place.bottom);
                if !place.in_pond(x, y) {
                    a.mission = Mission::Stalk(x, y);
                    return;
                }
            }
        }
        let trust = self.trust[a.kind as usize];
        if let Some((mx, my)) = hand.at {
            let far = hand.distance(a.x, a.y - 6.0);
            let gap = 5.0 + (1.0 - trust) * 30.0;
            let patient = if a.kind == Kind::Dog { 0.2 } else { 2.0 };
            if hand.calm > patient && far < 110.0 && far > gap + 6.0 && self.dice.chance(0.65) {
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

        let naps = matches!(a.kind, Kind::Fox | Kind::Cat | Kind::Dog);
        if naps && self.dice.chance(0.14) {
            a.act = Act::Rest;
            a.wait = self.dice.roll(10.0, 26.0);
            return;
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

    /// Goes under the nearest tree, or waits there for the rain to end.
    fn take_shelter(&mut self, a: &mut Animal, place: &Place) -> bool {
        // Each one has its own side of the tree.
        let side = (a.look % 5 - 2) as f32 * 5.0;
        let far = |p: &(f32, f32)| (p.0 + side - a.x).abs() + (p.1 - a.y).abs() * 2.0;
        let dry = |p: &&(f32, f32)| !place.in_pond(p.0 + side, p.1);
        let near = place.shelters.iter().filter(dry);
        let Some(&spot) = near.min_by(|p, q| far(p).total_cmp(&far(q))) else {
            return false;
        };
        if a.perch.is_none() && far(&spot) < 6.0 {
            a.stay = a.stay.max(30.0);
            let lies = matches!(a.kind, Kind::Fox | Kind::Cat | Kind::Dog);
            a.act = if lies && self.dice.chance(0.6) {
                Act::Rest
            } else if self.dice.chance(0.5) {
                Act::Look
            } else {
                Act::Stand
            };
            a.wait = self.dice.roll(3.0, 8.0);
            return true;
        }
        let (x, y) = (spot.0 + side, spot.1);
        if a.kind == Kind::Bird {
            a.perch = None;
            start_flight(a, (x, y, 0.0), 62.0);
        } else {
            go(a, (x, y), Act::Walk);
        }
        true
    }

    /// Throws the stick when the dog is close to this click.
    pub fn click(&mut self, x: f32, y: f32, place: &Place) {
        let held = self.stick.as_ref().is_some_and(|s| s.held);
        let dog = self.animals.iter_mut().find(|a| a.kind == Kind::Dog);
        let Some(dog) = dog else { return };
        let far = (dog.x - x).hypot(dog.y - 7.0 - y);
        if held || dog.leaving || far > 60.0 {
            return;
        }
        // Towards the side with more room, so that it is a real run.
        let side = if x < place.w / 2.0 { 1.0 } else { -1.0 };
        let reach = self.dice.roll(60.0, 120.0);
        let to_x = (x + side * reach).clamp(12.0, place.w - 12.0);
        let to_y = self.dice.roll(place.top, place.bottom);
        let to_y = if place.in_pond(to_x, to_y) {
            place.bottom
        } else {
            to_y
        };
        self.stick = Some(Stick {
            from: (x, y),
            to: (to_x, to_y),
            gone: 0.0,
            held: false,
            age: 0.0,
        });
        self.heard.push((Voice::Bark, dog.x));
        dog.mission = Mission::Fetch;
        dog.z = 0.0;
        dog.stay = dog.stay.max(40.0);
    }

    /// Puts down a carrot, a nut or some berries.
    pub fn drop_treat(&mut self, x: f32, y: f32) {
        if self.treats.len() >= 8 {
            self.treats.remove(0);
        }
        let look = self.dice.roll(0.0, 2.99) as i32;
        self.treats.push(Treat {
            x,
            y,
            look,
            age: 0.0,
        });
    }

    /// The nearest treat that this animal likes and can smell.
    fn smells(&self, a: &Animal) -> Option<(f32, f32)> {
        if a.kind == Kind::Cat || a.leaving {
            return None;
        }
        let way = |t: &&Treat| (t.x - a.x).hypot(t.y - a.y);
        let near = self.treats.iter().filter(|t| way(t) < 190.0);
        let best = near.min_by(|p, q| way(p).total_cmp(&way(q)))?;
        Some((best.x, best.y))
    }

    pub fn draw_treat(&self, f: &mut Canvas, i: usize, lift: i32) {
        let t = &self.treats[i];
        let (x, y) = (t.x as i32, t.y as i32 - lift);
        let shape: &[(i32, i32, usize)] = match t.look {
            // Tool colours: green 3, brown 5, orange 6, dark orange 7, red 11.
            0 => &[
                (-2, 0, 7),
                (-1, 0, 6),
                (0, 0, 6),
                (0, -1, 6),
                (1, -1, 6),
                (2, -2, 3),
                (3, -1, 3),
            ],
            1 => &[(-1, 0, 7), (0, 0, 7), (-1, -1, 5), (0, -1, 5), (1, 0, 5)],
            _ => &[(-1, 0, 11), (1, 0, 11), (0, -1, 11), (0, -2, 3), (1, -2, 3)],
        };
        for &(dx, dy, c) in shape {
            f.set(x + dx, y + dy, Ramp::Tool.nth(c));
        }
    }

    pub fn save(&self, out: &mut String) {
        for (name, trust) in NAMES.iter().zip(self.trust) {
            let _ = writeln!(out, "trust {name} {trust:.3}");
        }
    }

    /// Reads one line written by `save`. Other lines are left alone.
    pub fn load_line(&mut self, line: &str) -> Option<()> {
        let mut words = line.strip_prefix("trust ")?.split_whitespace();
        let name = words.next()?;
        let i = NAMES.iter().position(|n| *n == name)?;
        let trust: f32 = words.next()?.parse().ok()?;
        if trust.is_finite() {
            self.trust[i] = trust.clamp(0.0, 1.0);
        }
        Some(())
    }

    pub fn feet(&self, i: usize) -> (f32, f32) {
        (self.animals[i].x, self.animals[i].y)
    }

    /// Where a cat is jumping right now.
    pub fn pounce(&self) -> Option<(f32, f32)> {
        let cat = self.animals.iter().find(|a| a.mission == Mission::Pounce);
        cat.map(|a| (a.x, a.y))
    }

    /// Goes on with a plan. Returns to normal life when it is done.
    fn follow_plan(&mut self, a: &mut Animal, dt: f32, place: &Place, mood: Mood, hand: &Hand) {
        let feet = |x: f32, y: f32| {
            let x = x.clamp(8.0, place.w - 8.0);
            let y = (y + 7.0).clamp(place.top, place.bottom);
            (x, if place.in_pond(x, y) { place.bottom } else { y })
        };
        // Goes to the goal, and tells when it is there.
        let travel = |life: &mut Self, a: &mut Animal, goal: (f32, f32), act: Act| {
            a.goal = goal;
            a.act = act;
            a.wait = 60.0;
            life.travel(a, dt, place, mood);
            a.act != act
        };
        let done = |a: &mut Animal, act: Act, wait: f32| {
            a.mission = Mission::None;
            a.z = 0.0;
            a.act = act;
            a.wait = wait;
        };
        match a.mission {
            Mission::None => {}
            Mission::Chase => {
                a.breath -= dt / 12.0;
                let Some((mx, my)) = hand.at else {
                    done(a, Act::Look, 2.0);
                    return;
                };
                if a.breath <= 0.0 {
                    // Out of breath: lie down and rest.
                    done(a, Act::Rest, 9.0);
                    a.breath = 1.0;
                    return;
                }
                if hand.calm > 0.6 {
                    done(a, Act::Stand, 0.6);
                    return;
                }
                if travel(self, a, feet(mx, my), Act::Run) {
                    // Right below the mouse: jump up at it.
                    a.act = Act::Run;
                    a.z = (a.clock * 9.0).sin().abs() * 7.0;
                }
            }
            Mission::Fetch => {
                let Some((to, landed)) = self.stick.as_ref().map(|s| (s.to, s.gone > THROW)) else {
                    done(a, Act::Look, 1.0);
                    return;
                };
                if travel(self, a, to, Act::Run)
                    && landed
                    && let Some(stick) = &mut self.stick
                {
                    stick.held = true;
                    a.mission = Mission::Return;
                }
            }
            Mission::Return => {
                let Some(from) = self.stick.as_ref().map(|s| s.from) else {
                    done(a, Act::Look, 1.0);
                    return;
                };
                let (x, y) = hand.at.unwrap_or(from);
                let (x, y) = feet(x, y);
                let side = if a.x < x { -1.0 } else { 1.0 };
                let goal = feet(x + side * 11.0, y - 7.0);
                if travel(self, a, goal, Act::Run) || (a.x - goal.0).hypot(a.y - goal.1) < 3.0 {
                    a.left = side > 0.0;
                    let spot = (a.x - side * 9.0, a.y);
                    if let Some(stick) = &mut self.stick {
                        stick.held = false;
                        stick.to = spot;
                    }
                    let trust = &mut self.trust[a.kind as usize];
                    *trust = (*trust + 0.1).min(1.0);
                    let (x, y) = (a.x, a.y - 15.0);
                    self.hearts.push(Heart { x, y, age: 0.0 });
                    done(a, Act::Stand, 5.0);
                }
            }
            Mission::Stalk(x, y) => {
                let side = if a.x < x { -1.0 } else { 1.0 };
                let (gx, gy) = (x + side * 26.0, y);
                let goal = feet(gx, gy - 7.0);
                if travel(self, a, goal, Act::Walk) {
                    a.left = side > 0.0;
                    a.wait = self.dice.roll(0.9, 1.8);
                    a.mission = Mission::Crouch(x, y);
                }
            }
            Mission::Crouch(x, y) => {
                a.wait -= dt;
                if a.wait <= 0.0 {
                    go(a, (x, y), Act::Run);
                    a.mission = Mission::Pounce;
                }
            }
            Mission::Treat(x, y) => {
                let here = |t: &Treat| (t.x - x).abs() < 1.0 && (t.y - y).abs() < 1.0;
                let Some(i) = self.treats.iter().position(here) else {
                    // Somebody else was faster.
                    done(a, Act::Look, 1.5);
                    return;
                };
                // Stop beside it, so that the head is above the food.
                let side = if a.x < x { -1.0 } else { 1.0 };
                let goal = feet(x + side * 5.0, y - 7.0);
                let there = (a.x - x).abs() < 7.0 && (a.y - y).abs() < 2.0;
                if there || travel(self, a, goal, Act::Walk) {
                    a.left = side > 0.0;
                    self.treats.remove(i);
                    let trust = &mut self.trust[a.kind as usize];
                    *trust = (*trust + 0.12).min(1.0);
                    a.stay = a.stay.max(40.0);
                    let (x, y) = (a.x, a.y - 15.0);
                    self.hearts.push(Heart { x, y, age: 0.0 });
                    done(a, Act::Eat, 3.5);
                }
            }
            Mission::Pounce => {
                if travel(self, a, a.goal, Act::Run) {
                    done(a, Act::Look, 2.5);
                }
            }
        }
    }

    pub fn draw_stick(&self, f: &mut Canvas) {
        let Some(stick) = &self.stick else { return };
        let dark = Ramp::BigTrunk.nth(0);
        let light = Ramp::BigTrunk.nth(2);
        if stick.held {
            let dog = self.animals.iter().find(|a| a.kind == Kind::Dog);
            let Some(a) = dog else { return };
            let side = if a.left { -1.0 } else { 1.0 };
            let (x, y) = ((a.x + side * 4.0).round() as i32, (a.y - a.z) as i32 - 5);
            for dx in -4..=4 {
                f.set(x + dx, y, if dx > 2 { light } else { dark });
            }
            return;
        }
        let t = (stick.gone / THROW).min(1.0);
        let x = stick.from.0 + (stick.to.0 - stick.from.0) * t;
        let y = stick.from.1 + (stick.to.1 - stick.from.1) * t - (t * PI).sin() * 24.0;
        let turn = if t < 1.0 { (t * 14.0) as i32 % 4 } else { 0 };
        let (dx, dy) = [(1, 0), (1, 1), (0, 1), (1, -1)][turn as usize];
        for k in -2..=2 {
            let c = if k == 2 { light } else { dark };
            f.set(x as i32 + dx * k, y as i32 + dy * k, c);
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
                _ => (7.0, 4.0),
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

    /// `lift` is the height of the ground under its feet.
    pub fn draw_animal(
        &self,
        f: &mut Canvas,
        i: usize,
        mood: Mood,
        wind: impl Fn(f32) -> f32,
        lift: i32,
    ) {
        let a = &self.animals[i];
        let sway = match (a.act, a.perch) {
            (Act::Fly, _) | (_, None) => 0.0,
            (_, Some(p)) => wind(p.x) * p.sway,
        };
        let x = (a.x + sway).round() as i32;
        let on_ground = a.perch.is_none() && a.act != Act::Fly;
        let y = a.y.round() as i32 - if on_ground { lift } else { 0 };
        let (sprite, squash, legs) = a.pose();
        let w = sprites::width(sprite);
        if on_ground {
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
            Kind::Fox => Ramp::Fox,
            Kind::Cat => Ramp::Cat,
            Kind::Dog => Ramp::Dog,
        };
        let blink = (a.clock + a.look as f32).rem_euclid(3.7) < 0.14;
        let nap = a.act == Act::Rest && a.kind != Kind::Dog;
        let shut = blink || nap || matches!(a.act, Act::Sleep | Act::Enjoy);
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
                'k' if shut && (bird || a.kind == Kind::Rabbit) => coat.nth(0),
                'k' if shut => coat.nth(1),
                'K' | 'k' | 'n' => Ramp::Detail.nth(0),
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
                Some(legs) if r >= rows - legs.len() as i32 => {
                    legs[(r - rows + legs.len() as i32) as usize]
                }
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
        if a.act == Act::Sleep || nap {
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
    fn sits_on_ground(&self) -> bool {
        self.kind == Kind::Bird && self.act != Act::Fly && self.perch.is_none()
    }

    /// Legs for an animal that walks or runs.
    fn legs(&self, all: [Sprite; 2]) -> Option<Sprite> {
        let rate = if self.act == Act::Run { 14.0 } else { 7.0 };
        match (self.act, (self.clock * rate) as i32 % 4) {
            (Act::Walk | Act::Run, 1) => Some(all[0]),
            (Act::Walk | Act::Run, 3) => Some(all[1]),
            (Act::Run, step) => Some(all[(step / 2) as usize]),
            _ => None,
        }
    }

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
            Kind::Fox => match self.act {
                Act::Sleep | Act::Rest => (sprites::FOX_CURL, when(breath, 2), None),
                Act::Eat => (sprites::FOX, when(chew, 9), None),
                Act::Walk | Act::Run => (sprites::FOX, None, self.legs(sprites::FOX_LEGS)),
                _ => (sprites::FOX, when(breath, 9), None),
            },
            Kind::Cat => match self.act {
                Act::Sleep | Act::Rest => (sprites::CAT_CURL, when(breath, 2), None),
                _ if matches!(self.mission, Mission::Stalk(..)) => (sprites::CAT_LOW, None, None),
                _ if matches!(self.mission, Mission::Crouch(..)) => {
                    (sprites::CAT_LOW, when((t * 16.0).sin() > 0.0, 4), None)
                }
                Act::Eat => (sprites::CAT, when(chew, 8), None),
                Act::Walk | Act::Run => (sprites::CAT, None, self.legs(sprites::CAT_LEGS)),
                _ => (sprites::CAT, when(breath, 8), None),
            },
            Kind::Dog => match self.act {
                Act::Sleep | Act::Rest => (sprites::DOG_LIE, when(breath, 5), None),
                Act::Walk | Act::Run => (sprites::DOG, None, self.legs(sprites::DOG_LEGS)),
                Act::Eat => (sprites::DOG, when(chew, 9), None),
                _ if (t * 12.0).sin() > 0.0 => (sprites::DOG_WAG, None, None),
                _ => (sprites::DOG, None, None),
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
        evening: false,
        rain: 0.0,
        hard: 0.0,
    };
    const STEP: f32 = 1.0 / 30.0;

    fn place() -> Place {
        Place {
            w: 320.0,
            top: 133.0,
            bottom: 161.0,
            pond: (212.0, 146.0, 55.0, 10.0),
            pools: Vec::new(),
            shelters: vec![(40.0, 148.0), (250.0, 145.0)],
            beds: vec![(105.0, 146.0), (52.0, 150.0), (66.0, 153.0), (290.0, 150.0)],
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
        alone(Kind::Rabbit)
    }

    fn alone(kind: Kind) -> Life {
        let mut life = Life::empty();
        let mut a = life.make(kind, 100.0, 150.0);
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
                    evening: (10.5..12.5).contains(&minute),
                    rain: 0.0,
                    hard: 0.0,
                };
                life.update(STEP, &place, mood, &hand, &[]);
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
            evening: false,
            rain: 0.0,
            hard: 0.0,
        };
        let mut life = Life::new(3, &place, night);
        let all = life.animals.len();
        assert!(all >= 3);
        for _ in 0..30 * 30 {
            life.update(STEP, &place, night, &Hand::default(), &[]);
        }
        let sleeping = |l: &Life| l.animals.iter().filter(|a| a.act == Act::Sleep).count();
        assert_eq!(sleeping(&life), all);
        for _ in 0..30 * 40 {
            life.update(STEP, &place, DAY, &Hand::default(), &[]);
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
            life.update(STEP, &place, DAY, &hand, &[]);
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
            life.update(STEP, &place, DAY, &hand, &[]);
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
            life.update(STEP, &place, DAY, &hand, &[]);
        }
        assert_eq!(life.animals[0].act, Act::Enjoy);
        assert!(!life.hearts.is_empty());
    }

    #[test]
    fn the_dog_brings_the_stick_back() {
        let place = place();
        let mut life = alone(Kind::Dog);
        let mut hand = Hand::default();
        let me = (110.0, 145.0);
        hand.update(STEP, Some(me));
        life.update(STEP, &place, DAY, &hand, &[]);
        life.click(me.0, me.1, &place);
        assert_eq!(life.animals[0].mission, Mission::Fetch);
        let (mut farthest, mut carried) = (0.0f32, false);
        for _ in 0..30 * 12 {
            hand.update(STEP, Some(me));
            life.update(STEP, &place, DAY, &hand, &[]);
            farthest = farthest.max((life.animals[0].x - me.0).abs());
            carried |= life.stick.as_ref().is_some_and(|s| s.held);
            if carried && life.animals[0].mission == Mission::None {
                break;
            }
        }
        assert!(farthest > 45.0 && carried);
        assert!((life.animals[0].x - me.0).abs() < 20.0, "did not come back");
        // A click far away from the dog does nothing.
        life.stick = None;
        life.click(300.0, 145.0, &place);
        assert!(life.stick.is_none());
    }

    #[test]
    fn the_dog_chases_the_mouse_until_it_is_tired() {
        let place = place();
        let mut life = alone(Kind::Dog);
        let mut hand = Hand::default();
        let (mut chased, mut rested) = (false, false);
        for i in 0..30 * 25 {
            let x = 110.0 + (i as f32 * STEP * 2.0).sin() * 60.0;
            hand.update(STEP, Some((x, 145.0)));
            life.update(STEP, &place, DAY, &hand, &[]);
            chased |= life.animals[0].mission == Mission::Chase;
            rested |= life.animals[0].act == Act::Rest;
        }
        assert!(chased && rested, "chased {chased}, rested {rested}");
    }

    #[test]
    fn the_cat_sneaks_up_on_birds_and_always_misses() {
        let place = place();
        let mut pounces = 0;
        for seed in 0..12 {
            let mut life = alone(Kind::Cat);
            life.dice = Dice::new(seed);
            let mut bird = life.make(Kind::Bird, 30.0, 150.0);
            bird.stay = 1e6;
            life.animals.push(bird);
            let mut pounced = false;
            for _ in 0..30 * 60 {
                life.update(STEP, &place, DAY, &Hand::default(), &[]);
                let cat = &life.animals[0];
                pounced |= cat.mission == Mission::Pounce;
                for b in life.animals.iter().filter(|a| a.sits_on_ground()) {
                    let far = (b.x - cat.x).hypot(b.y - cat.y);
                    assert!(cat.mission != Mission::Pounce || far > 8.0, "caught it");
                }
            }
            pounces += i32::from(pounced);
        }
        assert!(pounces >= 6, "only {pounces} cats tried");
    }

    #[test]
    fn rain_sends_them_under_the_trees() {
        let place = place();
        let wet = Mood { rain: 0.8, ..DAY };
        for seed in 0..6 {
            let mut life = Life::new(seed, &place, DAY);
            for _ in 0..30 * 60 {
                life.update(STEP, &place, wet, &Hand::default(), &[]);
            }
            let dry = |a: &&Animal| place.shelters.iter().any(|s| (s.0 - a.x).abs() < 16.0);
            let here = life.animals.iter().filter(|a| !a.leaving && a.stay < 190.0);
            let all = here.clone().count();
            assert!(
                here.filter(dry).count() * 2 >= all,
                "seed {seed} stands in the rain"
            );
        }
    }

    #[test]
    fn fewer_come_when_the_forest_is_not_well() {
        let place = place();
        let count = |hard: f32| {
            let mood = Mood { hard, ..DAY };
            let mut life = Life::new(5, &place, mood);
            let mut sum = 0;
            for i in 0..20 * 60 * 20 {
                life.update(0.05, &place, mood, &Hand::default(), &[]);
                sum += if i > 6000 { life.animals.len() } else { 0 };
            }
            sum
        };
        let (well, ill) = (count(0.0), count(1.0));
        assert!(ill * 3 < well * 2, "{ill} against {well}");
        assert!(ill > 0);
    }

    #[test]
    fn few_and_many_animals_feel_different() {
        let place = place();
        let count = |crowd: f32| {
            let mut life = Life::new(5, &place, DAY);
            life.crowd = crowd;
            let mut sum = 0;
            for i in 0..20 * 60 * 20 {
                life.update(0.05, &place, DAY, &Hand::default(), &[]);
                assert!(life.animals.len() <= 11);
                sum += if i > 6000 { life.animals.len() } else { 0 };
            }
            sum
        };
        let (few, normal, many) = (count(0.5), count(1.0), count(1.8));
        assert!(few > 0 && few * 4 < normal * 3, "{few} {normal}");
        assert!(normal * 5 < many * 4, "{normal} {many}");
    }

    #[test]
    fn treats_are_eaten_and_win_trust() {
        let place = place();
        for mood in [DAY, Mood { dark: 1.0, ..DAY }] {
            let mut life = Life::new(4, &place, mood);
            let before = life.trust;
            life.drop_treat(90.0, 152.0);
            for _ in 0..30 * 90 {
                life.update(STEP, &place, mood, &Hand::default(), &[]);
            }
            assert!(life.treats.is_empty(), "nobody ate it");
            assert!(life.trust.iter().sum::<f32>() > before.iter().sum::<f32>());
        }
    }

    #[test]
    fn animals_walk_around_new_pools() {
        let mut place = place();
        place.pools = vec![(90.0, 150.0, 21.5, 5.3), (140.0, 145.0, 15.0, 3.8)];
        for seed in 0..4 {
            let mut life = Life::new(seed, &place, DAY);
            for i in 0..30 * 60 * 8 {
                if i % 900 == 0 {
                    life.drop_treat(30.0 + (i / 900 * 53 % 120) as f32, 137.0);
                }
                life.update(STEP, &place, DAY, &Hand::default(), &[]);
                for a in &life.animals {
                    let wet = a.act != Act::Fly && place.in_pond(a.x, a.y);
                    assert!(
                        !wet,
                        "{:?} {:?} {:?} at {},{}",
                        a.kind, a.act, a.mission, a.x, a.y
                    );
                }
            }
        }
    }

    #[test]
    fn trust_can_be_saved() {
        let mut life = Life::empty();
        life.trust = [0.1, 0.2, 0.3, 0.4, 0.5, 0.6];
        let mut text = String::new();
        life.save(&mut text);
        let mut back = Life::empty();
        for line in text.lines() {
            assert!(back.load_line(line).is_some());
        }
        assert_eq!(back.trust, life.trust);
        assert!(back.load_line("plant oak 1 2 3").is_none());
    }

    #[test]
    fn rabbits_keep_away_from_the_fox() {
        let place = place();
        let mut life = lonely();
        let mut fox = life.make(Kind::Fox, 120.0, 150.0);
        fox.stay = 1e6;
        fox.act = Act::Rest;
        fox.wait = 1e6;
        life.animals.push(fox);
        for _ in 0..30 * 4 {
            life.update(STEP, &place, DAY, &Hand::default(), &[]);
        }
        let rabbit = life.animals.iter().find(|a| a.kind == Kind::Rabbit);
        assert!(rabbit.is_none_or(|r| (r.x - 120.0).abs() > 38.0));
    }

    #[test]
    fn every_letter_of_every_sprite_is_known() {
        let all: [Sprite; 28] = [
            sprites::FOX,
            sprites::FOX_LEGS[0],
            sprites::FOX_LEGS[1],
            sprites::FOX_CURL,
            sprites::CAT,
            sprites::CAT_LEGS[0],
            sprites::CAT_LEGS[1],
            sprites::CAT_LOW,
            sprites::CAT_CURL,
            sprites::DOG,
            sprites::DOG_WAG,
            sprites::DOG_LEGS[0],
            sprites::DOG_LEGS[1],
            sprites::DOG_LIE,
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
                assert!(row.chars().all(|c| "ohslwdapyKkn.".contains(c)), "{row}");
            }
        }
    }
}
