//! Butterflies, bees, dragonflies, ladybugs and snails.

use crate::animals::{Hand, Place};
use crate::art::{Canvas, Dice, Ramp, hash};
use crate::sprites;
use std::f32::consts::TAU;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Kind {
    Butterfly,
    Bee,
    Dragonfly,
    Ladybug,
    Snail,
}

struct Bug {
    kind: Kind,
    look: i32,
    x: f32,
    y: f32,
    goal: (f32, f32),
    /// Seconds to rest at the goal.
    rest: f32,
    resting: bool,
    /// Resting on the mouse.
    on_hand: bool,
    left: bool,
}

/// How many bugs the hour and the season allow, each from 0.0 to 1.0.
#[derive(Clone, Copy)]
pub struct Air {
    pub flowers: f32,
    pub warm: f32,
    pub light: f32,
    /// Early in the day, when snails are out.
    pub morning: f32,
}

pub struct Bugs {
    dice: Dice,
    all: Vec<Bug>,
}

impl Bugs {
    pub fn empty() -> Self {
        Self {
            dice: Dice::new(2),
            all: Vec::new(),
        }
    }

    pub fn new(seed: i32, place: &Place) -> Self {
        let mut dice = Dice::new(seed + 5000);
        let mut all = Vec::new();
        let size = place.w / 320.0;
        for (kind, count) in [
            (Kind::Butterfly, 4.0),
            (Kind::Bee, 3.0),
            (Kind::Dragonfly, 2.0),
            (Kind::Ladybug, 3.0),
            (Kind::Snail, 2.0),
        ] {
            for _ in 0..(count * size).ceil() as i32 {
                let x = dice.roll(0.05, 0.95) * place.w;
                let y = dice.roll(place.top, place.bottom);
                let (x, y) = if kind == Kind::Dragonfly {
                    (place.pond.0, place.pond.1 - 6.0)
                } else if place.in_pond(x, y) {
                    (x, place.bottom)
                } else {
                    (x, y)
                };
                all.push(Bug {
                    kind,
                    look: dice.roll(0.0, 1000.0) as i32,
                    x,
                    y,
                    goal: (x, y),
                    rest: dice.roll(0.5, 6.0),
                    resting: true,
                    on_hand: false,
                    left: dice.chance(0.5),
                });
            }
        }
        Self { dice, all }
    }

    /// `flowers` are the tops of all flowers that are open.
    pub fn update(
        &mut self,
        dt: f32,
        time: f32,
        place: &Place,
        flowers: &[(f32, f32)],
        hand: &Hand,
        cat: Option<(f32, f32)>,
    ) {
        let dice = &mut self.dice;
        for b in &mut self.all {
            let far = hand.distance(b.x, b.y);
            let flies = matches!(b.kind, Kind::Butterfly | Kind::Bee | Kind::Dragonfly);
            let from_cat = cat.filter(|c| (c.0 - b.x).hypot(c.1 - b.y) < 24.0);
            let from_hand = hand.at.filter(|_| hand.speed > 70.0 && far < 22.0);
            if flies && let Some((fx, _)) = from_cat.or(from_hand) {
                // Up and away from a fast mouse.
                let side = if fx > b.x { -1.0 } else { 1.0 };
                let x = (b.x + side * dice.roll(25.0, 50.0)).clamp(4.0, place.w - 4.0);
                b.goal = (x, b.y - dice.roll(8.0, 24.0));
                b.resting = false;
                b.on_hand = false;
                b.rest = 0.2;
            }
            if b.on_hand {
                match hand.at {
                    Some((mx, my)) if hand.speed < 25.0 => (b.x, b.y) = (mx, my - 2.0),
                    _ => b.rest = 0.0,
                }
            }
            if b.resting {
                b.rest -= dt;
                if b.rest > 0.0 {
                    continue;
                }
                b.resting = false;
                b.on_hand = false;
                choose(b, dice, place, flowers, hand);
                continue;
            }

            if b.on_hand_goal(hand) && hand.speed > 25.0 {
                choose(b, dice, place, flowers, &Hand::default());
            }
            let (dx, dy) = (b.goal.0 - b.x, b.goal.1 - b.y);
            let way = dx.hypot(dy);
            let speed = match b.kind {
                Kind::Butterfly => 15.0,
                Kind::Bee => 26.0,
                Kind::Dragonfly => 95.0,
                Kind::Ladybug => 1.6,
                // A snail hides in its house when the mouse is close.
                Kind::Snail if far < 9.0 => 0.0,
                Kind::Snail => 0.5,
            };
            if way < 1.2 {
                b.resting = true;
                b.on_hand = b.kind == Kind::Butterfly && hand.calm > 2.0 && far < 5.0;
                b.rest = match b.kind {
                    _ if b.on_hand => dice.roll(6.0, 14.0),
                    Kind::Butterfly => dice.roll(2.0, 7.0),
                    Kind::Bee => dice.roll(0.8, 2.2),
                    Kind::Dragonfly => dice.roll(0.4, 2.2),
                    _ => dice.roll(1.0, 6.0),
                };
                continue;
            }
            let step = (speed * dt).min(way);
            b.x += dx / way * step;
            b.y += dy / way * step;
            if b.kind == Kind::Butterfly && way > 6.0 {
                let p = b.look as f32;
                b.x += (time * 2.1 + p).sin() * 9.0 * dt;
                b.y += (time * 5.3 + p).sin() * 16.0 * dt;
            }
            if dx.abs() > 0.5 {
                b.left = dx < 0.0;
            }
        }
    }

    /// Butterflies that are out now, for the cat to dream of.
    pub fn butterflies(&self, air: Air) -> Vec<(f32, f32)> {
        let out = |(i, b): &(usize, &Bug)| {
            b.kind == Kind::Butterfly && hash(*i as i32, 210) < air.flowers * air.light
        };
        let all = self.all.iter().enumerate().filter(out);
        all.map(|(_, b)| (b.x, b.y)).collect()
    }

    pub fn draw(&self, f: &mut Canvas, time: f32, air: Air, hand: &Hand) {
        for (i, b) in self.all.iter().enumerate() {
            let amount = match b.kind {
                Kind::Butterfly | Kind::Bee => air.flowers * air.light,
                Kind::Dragonfly => air.warm * air.light,
                Kind::Ladybug => air.flowers * air.light,
                Kind::Snail => air.flowers * air.morning,
            };
            if hash(i as i32, 210) >= amount {
                continue;
            }
            let (x, y) = (b.x.round() as i32, b.y.round() as i32);
            let side = if b.left { 1 } else { -1 };
            let dark = Ramp::Detail.nth(0);
            match b.kind {
                Kind::Butterfly => {
                    let wing = Ramp::Wing.nth((b.look % 3) as usize);
                    let rate = if b.resting { 1.5 } else { 11.0 };
                    let open = (time * rate + b.look as f32).sin() > 0.0;
                    let shape: &[(i32, i32)] = if open {
                        &[(1, 0), (1, -1), (2, -1), (2, -2)]
                    } else {
                        &[(1, -1), (1, -2)]
                    };
                    for &(dx, dy) in shape {
                        f.set(x + dx, y + dy, wing);
                        f.set(x - dx, y + dy, wing);
                    }
                    f.set(x, y, dark);
                    f.set(x, y - 1, dark);
                }
                Kind::Bee => {
                    let bob = (time * 9.0 + b.look as f32).sin();
                    let y = if b.resting { y } else { y + bob as i32 };
                    f.set(x, y, Ramp::Wing.nth(3));
                    f.set(x + side, y, dark);
                    f.set(x + side * 2, y, Ramp::Wing.nth(3));
                    if (time * 20.0) as i32 % 2 == 0 {
                        f.set(x + side, y - 1, Ramp::Wing.nth(1));
                    }
                }
                Kind::Dragonfly => {
                    for k in 0..5 {
                        f.set(x + side * k, y, Ramp::Dragonfly.nth(1));
                    }
                    f.set(x - side, y, Ramp::Dragonfly.nth(0));
                    let up = (time * 24.0) as i32 % 2 == 0;
                    for k in 1..3 {
                        let dy = if up { -k } else { -1 };
                        f.set(x + side * k, y + dy, Ramp::Dragonfly.nth(2));
                    }
                    f.set(x + side, y + 1, Ramp::Dragonfly.nth(2));
                }
                Kind::Ladybug => {
                    let red = Ramp::Detail.nth(4);
                    f.set(x, y, dark);
                    for k in 1..3 {
                        f.set(x + side * k, y, red);
                        f.set(x + side * k, y - 1, red);
                    }
                }
                Kind::Snail => {
                    let hidden = hand.distance(b.x, b.y) < 9.0;
                    let sprite = if hidden {
                        sprites::SNAIL_HIDDEN
                    } else {
                        sprites::SNAIL
                    };
                    let rows = sprite.len() as i32;
                    for (r, row) in sprite.iter().enumerate() {
                        for (c, letter) in row.chars().enumerate() {
                            let ink = match letter {
                                's' if r == 1 && c == 0 => 2,
                                's' => 0,
                                'o' => 1,
                                'l' => 2,
                                _ => continue,
                            };
                            let c = c as i32;
                            let px = if b.left { x - 3 + c } else { x + 3 - c };
                            f.set(px, y - rows + 1 + r as i32, Ramp::Snail.nth(ink));
                        }
                    }
                }
            }
        }
    }
}

impl Bug {
    fn on_hand_goal(&self, hand: &Hand) -> bool {
        let near = |p: (f32, f32)| (p.0 - self.goal.0).hypot(p.1 - 2.0 - self.goal.1) < 3.0;
        self.kind == Kind::Butterfly && hand.at.is_some_and(near)
    }
}

/// Picks the next place to go to.
fn choose(b: &mut Bug, dice: &mut Dice, place: &Place, flowers: &[(f32, f32)], hand: &Hand) {
    let (px, py, rx, ry) = place.pond;
    b.goal = match b.kind {
        Kind::Butterfly | Kind::Bee => {
            let far = hand.distance(b.x, b.y);
            if let Some((mx, my)) = hand.at
                && b.kind == Kind::Butterfly
                && hand.calm > 3.0
                && far < 60.0
                && dice.chance(0.5)
            {
                (mx, my - 2.0)
            } else if flowers.is_empty() {
                (
                    dice.roll(0.05, 0.95) * place.w,
                    dice.roll(place.top - 10.0, place.bottom),
                )
            } else {
                // The nearest of a few flowers, so that the way is not too long.
                let mut best = flowers[0];
                let mut best_way = f32::INFINITY;
                for _ in 0..6 {
                    let i = dice.roll(0.0, flowers.len() as f32) as usize;
                    let spot = flowers[i.min(flowers.len() - 1)];
                    let way = (spot.0 - b.x).hypot(spot.1 - b.y);
                    if way > 4.0 && way < best_way {
                        (best, best_way) = (spot, way);
                    }
                }
                (best.0, best.1 - 1.0)
            }
        }
        Kind::Dragonfly => {
            let turn = dice.roll(0.0, TAU);
            let out = dice.roll(0.2, 1.15);
            let high = dice.roll(4.0, 14.0);
            (
                px + turn.cos() * rx * out,
                py + turn.sin() * ry * out - high,
            )
        }
        Kind::Ladybug | Kind::Snail => {
            let x = (b.x + dice.roll(-14.0, 14.0)).clamp(6.0, place.w - 6.0);
            let y = (b.y + dice.roll(-4.0, 4.0)).clamp(place.top, place.bottom);
            if place.in_pond(x, y) {
                (b.x, b.y)
            } else {
                (x, y)
            }
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    fn place() -> Place {
        Place {
            w: 320.0,
            top: 133.0,
            bottom: 161.0,
            pond: (212.0, 146.0, 55.0, 10.0),
            pools: Vec::new(),
            shelters: Vec::new(),
            beds: Vec::new(),
            perches: Vec::new(),
            horizon: 92.0,
        }
    }

    #[test]
    fn a_butterfly_lands_on_a_still_mouse_and_leaves_a_fast_one() {
        let place = place();
        let flowers = [(60.0, 140.0), (90.0, 150.0), (120.0, 145.0)];
        let mut bugs = Bugs::new(1, &place);
        let mut hand = Hand::default();
        let mut landed = false;
        for i in 0..30 * 90 {
            hand.update(1.0 / 30.0, Some((95.0, 135.0)));
            bugs.update(1.0 / 30.0, i as f32 / 30.0, &place, &flowers, &hand, None);
            landed |= bugs.all.iter().any(|b| b.on_hand);
        }
        assert!(landed);
        for i in 0..20 {
            hand.update(1.0 / 30.0, Some((95.0 + i as f32 * 8.0, 135.0)));
            bugs.update(1.0 / 30.0, 0.0, &place, &flowers, &hand, None);
        }
        assert!(bugs.all.iter().all(|b| !b.on_hand));
    }

    #[test]
    fn bugs_stay_in_the_forest() {
        let place = place();
        for flowers in [vec![], vec![(60.0, 140.0), (300.0, 150.0)]] {
            let mut bugs = Bugs::new(7, &place);
            for i in 0..30 * 300 {
                let time = i as f32 / 30.0;
                bugs.update(1.0 / 30.0, time, &place, &flowers, &Hand::default(), None);
            }
            for b in &bugs.all {
                assert!((-5.0..325.0).contains(&b.x), "{:?} at {}", b.kind, b.x);
                assert!((60.0..175.0).contains(&b.y), "{:?} at {}", b.kind, b.y);
            }
        }
    }
}
