//! The wooden tool wheel, and the tool that hangs at the mouse.

use crate::art::{Canvas, Ramp};
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tool {
    Rain,
    Seeds,
    Treats,
    Dig,
    Raise,
}

/// The tools in the order of the wheel, from the top to the right.
pub const TOOLS: [Tool; 5] = [
    Tool::Rain,
    Tool::Seeds,
    Tool::Treats,
    Tool::Dig,
    Tool::Raise,
];

const RADIUS: i32 = 34;
const MIDDLE: f32 = 11.0;
/// Seconds without the mouse before tool and wheel go away.
const QUIET: f32 = 10.0;

type Icon = &'static [&'static str];

const ICONS: [Icon; 5] = [
    &[
        "...www.....",
        "..wwwww....",
        ".wwwwwwww..",
        "wwwwwwwwwww",
        ".ccccccccc.",
        "..b..b..b..",
        ".b..b..b...",
    ],
    &[
        "..g...gg.",
        ".ggg.ggg.",
        "..ggggg..",
        "....G....",
        "....G....",
        "..ddddd..",
        ".ddddddd.",
    ],
    &[
        "......g.g",
        ".....ggg.",
        "....oogg.",
        "...oooo..",
        "..oOoo...",
        ".ooo.....",
        "oo.......",
    ],
    &[
        ".......dd",
        "......dd.",
        ".....d...",
        "....d....",
        ".s.d.....",
        "sssd.....",
        "ssSs.....",
        ".sSs.....",
    ],
    &[
        "....y....",
        "...yyy...",
        "..yyyyy..",
        "....y....",
        ".........",
        "...ggg...",
        ".ggggggg.",
        "GGGGGGGGG",
    ],
];

#[derive(Default)]
pub struct Wheel {
    /// Middle of the open wheel, and where the mouse was pressed.
    open: Option<((f32, f32), (f32, f32))>,
    pub tool: Option<Tool>,
    quiet: f32,
}

/// What a place on the wheel means.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Spot {
    Outside,
    Middle,
    Tool(usize),
}

fn spot(middle: (f32, f32), at: (f32, f32)) -> Spot {
    let (dx, dy) = (at.0 - middle.0, at.1 - middle.1);
    let far = dx.hypot(dy);
    if far < MIDDLE {
        Spot::Middle
    } else if far > RADIUS as f32 + 3.0 {
        Spot::Outside
    } else {
        let part = TAU / TOOLS.len() as f32;
        let turn = (dy.atan2(dx) + PI / 2.0 + part / 2.0).rem_euclid(TAU);
        Spot::Tool(((turn / part) as usize).min(TOOLS.len() - 1))
    }
}

impl Wheel {
    /// Opens the wheel around the mouse, but inside the picture.
    pub fn open(&mut self, at: (f32, f32), w: f32, h: f32) {
        let room = RADIUS as f32 + 2.0;
        let x = at.0.clamp(room, (w - room).max(room));
        let y = at.1.clamp(room, (h - room).max(room));
        self.open = Some(((x, y), at));
        self.quiet = 0.0;
    }

    pub fn is_open(&self) -> bool {
        self.open.is_some()
    }

    pub fn keep(&mut self) {
        self.quiet = 0.0;
    }

    /// The mouse button was let go after holding it. Letting go in the same
    /// place keeps the wheel open for a click.
    pub fn let_go(&mut self, at: (f32, f32)) {
        if let Some((_, from)) = self.open
            && (at.0 - from.0).hypot(at.1 - from.1) > 6.0
        {
            self.choose(at);
        }
    }

    pub fn choose(&mut self, at: (f32, f32)) {
        let Some((middle, _)) = self.open.take() else {
            return;
        };
        self.quiet = 0.0;
        match spot(middle, at) {
            Spot::Outside => {}
            Spot::Middle => self.tool = None,
            Spot::Tool(i) => self.tool = Some(TOOLS[i]),
        }
    }

    pub fn update(&mut self, dt: f32, moving: bool) {
        self.quiet = if moving { 0.0 } else { self.quiet + dt };
        if self.quiet > QUIET {
            self.open = None;
            self.tool = None;
        }
    }

    pub fn draw(&self, f: &mut Canvas, mouse: Option<(f32, f32)>) {
        if let Some((middle, _)) = self.open {
            draw_ring(f, middle, mouse.map(|m| spot(middle, m)));
            return;
        }
        // The rain cloud is drawn by the garden.
        if let (Some(tool), Some((x, y))) = (self.tool, mouse)
            && tool != Tool::Rain
        {
            let i = TOOLS.iter().position(|t| *t == tool).unwrap_or(0);
            draw_icon(f, ICONS[i], x as i32 + 8, y as i32 + 8);
        }
    }
}

fn draw_ring(f: &mut Canvas, middle: (f32, f32), on: Option<Spot>) {
    let (cx, cy) = (middle.0 as i32, middle.1 as i32);
    let wood = |i: usize| Ramp::Wood.nth(i);
    let part = TAU / TOOLS.len() as f32;
    let r = RADIUS + 1;
    for y in -r..=r + 1 {
        for x in -r..=r {
            let shadow = x * x + (y - 1) * (y - 1) < r * r;
            let far = ((x * x + y * y) as f32).sqrt();
            let colour = if far > RADIUS as f32 + 0.3 {
                if shadow { wood(0) } else { continue }
            } else if far > 32.5 {
                wood(0)
            } else if far > 30.5 {
                wood(1)
            } else if far < MIDDLE {
                match on {
                    _ if far > MIDDLE - 1.5 => wood(0),
                    Some(Spot::Middle) => wood(6),
                    _ => wood(5),
                }
            } else {
                let turn = ((y as f32).atan2(x as f32) + PI / 2.0 + part / 2.0).rem_euclid(TAU);
                let i = ((turn / part) as usize).min(TOOLS.len() - 1);
                if (turn % part) * far < 1.0 {
                    wood(2)
                } else if on == Some(Spot::Tool(i)) {
                    wood(6)
                } else if (far * 0.9).round() as i32 % 5 == 0 {
                    wood(3)
                } else {
                    wood(4)
                }
            };
            f.set(cx + x, cy + y, colour);
        }
    }
    for (i, icon) in ICONS.iter().enumerate() {
        let turn = -PI / 2.0 + i as f32 * part;
        let x = cx + (turn.cos() * 22.0).round() as i32;
        let y = cy + (turn.sin() * 22.0).round() as i32;
        draw_icon(f, icon, x, y);
    }
    for k in -2..=2 {
        f.set(cx + k, cy + k, Ramp::Tool.nth(11));
        f.set(cx + k, cy - k, Ramp::Tool.nth(11));
    }
}

fn draw_icon(f: &mut Canvas, icon: Icon, x: i32, y: i32) {
    let (w, h) = (icon[0].len() as i32, icon.len() as i32);
    for (r, row) in icon.iter().enumerate() {
        for (c, letter) in row.chars().enumerate() {
            let Some(i) = "wcbgGdoOsSy".find(letter) else {
                continue;
            };
            let (px, py) = (x - w / 2 + c as i32, y - h / 2 + r as i32);
            f.set(px, py, Ramp::Tool.nth(i));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_part_gives_its_own_tool() {
        for (i, tool) in TOOLS.iter().enumerate() {
            let turn = -PI / 2.0 + i as f32 * TAU / 5.0;
            let mut wheel = Wheel::default();
            wheel.open((100.0, 90.0), 320.0, 173.0);
            wheel.choose((100.0 + turn.cos() * 22.0, 90.0 + turn.sin() * 22.0));
            assert_eq!(wheel.tool, Some(*tool));
            assert!(!wheel.is_open());
        }
    }

    #[test]
    fn letting_go_in_place_keeps_it_open() {
        let mut wheel = Wheel::default();
        // Close to the corner, the wheel moves away from the mouse.
        wheel.open((3.0, 3.0), 320.0, 173.0);
        wheel.let_go((4.0, 3.0));
        assert!(wheel.is_open() && wheel.tool.is_none());
        wheel.let_go((36.0, 14.0));
        assert_eq!(wheel.tool, Some(Tool::Rain));
    }

    #[test]
    fn the_middle_and_a_quiet_time_put_the_tool_away() {
        let mut wheel = Wheel {
            tool: Some(Tool::Dig),
            ..Wheel::default()
        };
        wheel.open((100.0, 90.0), 320.0, 173.0);
        wheel.choose((101.0, 91.0));
        assert_eq!(wheel.tool, None);
        wheel.tool = Some(Tool::Dig);
        for _ in 0..30 * 9 {
            wheel.update(1.0 / 30.0, false);
        }
        assert!(wheel.tool.is_some());
        for _ in 0..40 {
            wheel.update(1.0 / 30.0, false);
        }
        assert!(wheel.tool.is_none());
    }
}
