//! The signpost with the settings. Every setting is a sign of its own.

use crate::art::{Canvas, Ramp, hash};
use crate::settings::{ITEMS, ON_BOARD, Settings};
use crate::text;

/// What the board asks for that the forest cannot do alone.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Action {
    NewForest,
    OldForest,
}

#[derive(Default)]
pub struct Board {
    open: bool,
    /// The player clicked "New forest" once.
    sure: bool,
    has_old: bool,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Spot {
    Outside,
    Nothing,
    Close,
    /// A setting, and whether it turns forward.
    Row(usize, bool),
    New,
    Old,
}

/// Where everything is. Narrow screens put the choice under its name.
struct Plan {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    row: i32,
    /// Left end of the choices.
    choice: i32,
    narrow: bool,
}

const TITLE: i32 = 17;
const ROW: i32 = 13;

impl Plan {
    fn new(w: i32, open: i32) -> Self {
        let narrow = w < 206;
        let wide = if narrow { w - 4 } else { 194 };
        let buttons = if narrow { ROW * 2 } else { ROW };
        let high_with = |row: i32| TITLE + row * ON_BOARD as i32 + buttons + 9;
        // A low screen gets thinner signs.
        let row = match narrow {
            true => 21,
            false if high_with(ROW) > open => ROW - 1,
            false => ROW,
        };
        let high = high_with(row);
        let x = (w - wide) / 2;
        Self {
            x,
            y: ((open - high) / 2).max(0),
            w: wide,
            h: high,
            row,
            choice: if narrow { x + 6 } else { x + wide - 84 },
            narrow,
        }
    }

    fn row(&self, i: usize) -> i32 {
        self.y + TITLE + i as i32 * self.row
    }

    fn right(&self) -> i32 {
        self.x + self.w - 7
    }

    /// Corner and width of the two buttons.
    fn button(&self, second: bool) -> (i32, i32, i32) {
        let y = self.row(ON_BOARD) + 3;
        let half = (self.w - 17) / 2;
        match (self.narrow, second) {
            (true, _) => (self.x + 6, y + if second { ROW } else { 0 }, self.w - 12),
            (false, true) => (self.x + 10 + half, y, half),
            (false, false) => (self.x + 7, y, half),
        }
    }
}

impl Board {
    pub fn open(&mut self, has_old: bool) {
        *self = Self {
            open: true,
            sure: false,
            has_old,
        };
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Corner and size in world pixels.
    pub fn area(w: i32, open: i32) -> (i32, i32, i32, i32) {
        let p = Plan::new(w, open);
        (p.x, p.y, p.w, p.h)
    }

    fn spot(&self, p: &Plan, (x, y): (f32, f32)) -> Spot {
        let (x, y) = (x as i32, y as i32);
        if x < p.x || y < p.y || x >= p.x + p.w || y >= p.y + p.h {
            return Spot::Outside;
        }
        if y < p.y + TITLE - 2 {
            let close = x >= p.x + p.w - 18;
            return if close { Spot::Close } else { Spot::Nothing };
        }
        for (second, spot) in [(false, Spot::New), (true, Spot::Old)] {
            let (bx, by, bw) = p.button(second);
            if (bx..bx + bw).contains(&x) && (by..by + ROW).contains(&y) {
                let there = !second || self.has_old;
                return if there { spot } else { Spot::Nothing };
            }
        }
        let i = (y - p.row(0)).max(0) / p.row;
        if i < ON_BOARD as i32 {
            // Only the left arrow goes back.
            let back = (p.choice - 2..(p.choice + p.right()) / 2 - 14).contains(&x);
            return Spot::Row(i as usize, !back);
        }
        Spot::Nothing
    }

    pub fn click(
        &mut self,
        at: (f32, f32),
        (w, open): (i32, i32),
        settings: &mut Settings,
    ) -> Option<Action> {
        let spot = self.spot(&Plan::new(w, open), at);
        let sure = std::mem::take(&mut self.sure);
        match spot {
            Spot::Outside | Spot::Close => self.open = false,
            Spot::Nothing => {}
            Spot::Row(i, forward) => settings.turn(i, forward),
            Spot::New if sure => {
                self.has_old = true;
                return Some(Action::NewForest);
            }
            Spot::New => self.sure = true,
            Spot::Old => return Some(Action::OldForest),
        }
        None
    }

    pub fn draw(&self, f: &mut Canvas, open: i32, settings: &Settings, mouse: Option<(f32, f32)>) {
        if !self.open {
            return;
        }
        let p = Plan::new(f.w, open);
        let on = mouse.map_or(Spot::Outside, |m| self.spot(&p, m));
        let wood = |i: usize| Ramp::Wood.nth(i);
        let plank = |f: &mut Canvas, x: i32, y: i32, w: i32, h: i32, salt: i32, lit: bool| {
            for py in y..y + h {
                for px in x..x + w {
                    let edge = px == x || py == y || px == x + w - 1 || py == y + h - 1;
                    let corner = (px == x || px == x + w - 1) && (py == y || py == y + h - 1);
                    if corner {
                        continue;
                    }
                    let grain = hash((px + salt * 13) / 9, py * 3 + salt) < 0.16;
                    f.set(
                        px,
                        py,
                        match () {
                            _ if edge => wood(0),
                            _ if py == y + 1 => wood(if lit { 6 } else { 5 }),
                            _ if py == y + h - 2 => wood(2),
                            _ if lit => wood(6),
                            _ if grain => wood(3),
                            _ => wood(4),
                        },
                    );
                }
            }
        };
        let middle = p.x + p.w / 2;
        for py in p.y..open.max(p.y + p.h) {
            for px in -3..=3i32 {
                let shade = if px.abs() == 3 { 0 } else { (px + 4) / 2 + 1 };
                f.set(middle + px, py, wood(shade as usize));
            }
        }
        let from = if p.narrow { 0 } else { 30 };
        plank(f, p.x + from, p.y, p.w - from - 3, TITLE - 2, 1, false);
        let ink = wood(0);
        let title = "Settings";
        text::write(f, title, middle - text::width(title) / 2, p.y + 4, ink);
        let red = Ramp::Tool.nth(if on == Spot::Close { 7 } else { 11 });
        let (cx, cy) = (p.x + p.w - 11, p.y + 7);
        for k in -3..=3 {
            for (dx, dy) in [(k, k), (k, -k), (k + 1, k), (k + 1, -k)] {
                f.set(cx + dx, cy + dy, red);
            }
        }
        for (i, item) in ITEMS[..ON_BOARD].iter().enumerate() {
            let y = p.row(i);
            let lit = matches!(on, Spot::Row(at, _) if at == i);
            let lean = [0, 3, -2, 2, -3, 1, -1, 3, 0][i % 9];
            plank(f, p.x + 2 + lean, y, p.w - 4, p.row, i as i32 + 3, lit);
            text::write(
                f,
                item.label,
                p.x + if p.narrow { 4 } else { 10 },
                y + 3,
                ink,
            );
            let cy = if p.narrow { y + 11 } else { y + 3 };
            let option = item.options[settings.get(i)];
            let (left, right) = (p.choice, p.right() - 7);
            text::write(f, "<", left, cy, wood(1));
            text::write(f, ">", right, cy, wood(1));
            let x = (left + 4 + right) / 2 - text::width(option) / 2;
            text::write(f, option, x, cy, Ramp::Tool.nth(11));
        }
        for second in [false, true] {
            if second && !self.has_old {
                continue;
            }
            let (x, y, w) = p.button(second);
            let lit = on == if second { Spot::Old } else { Spot::New };
            plank(f, x, y, w, ROW, 40, lit);
            let name = match (second, self.sure) {
                (true, _) => "Old forest back",
                (_, true) => "Sure? Click again",
                _ => "New forest",
            };
            text::write(f, name, x + w / 2 - text::width(name) / 2, y + 3, ink);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::SEASON;

    #[test]
    fn everything_fits_and_can_be_read() {
        for (w, open) in [(320, 173), (341, 182), (430, 173), (98, 170), (206, 164)] {
            let p = Plan::new(w, open);
            assert!(p.x >= 0 && p.x + p.w <= w);
            if w > 200 {
                assert!(p.h <= open, "{} is too high for {open}", p.h);
            }
            for item in &ITEMS[..ON_BOARD] {
                assert!(text::knows(item.label) && text::width(item.label) + 5 < p.w);
                if !p.narrow {
                    assert!(p.x + 10 + text::width(item.label) < p.choice - 2);
                }
                for option in item.options {
                    assert!(text::knows(option));
                    assert!(text::width(option) < p.right() - p.choice - 18);
                }
            }
            for name in ["New forest", "Sure? Click again", "Old forest back"] {
                assert!(text::knows(name) && text::width(name) < p.button(true).2);
            }
        }
    }

    #[test]
    fn clicks_turn_settings_and_ask_before_a_new_forest() {
        for size in [(320, 173), (98, 173)] {
            let p = Plan::new(size.0, size.1);
            let (mut board, mut s) = (Board::default(), Settings::default());
            board.open(false);
            let y = p.row(SEASON) as f32 + if p.narrow { 12.0 } else { 4.0 };
            let (back, next) = (p.choice as f32 + 2.0, p.right() as f32 - 4.0);
            board.click((next, y), size, &mut s);
            assert_eq!(s.get(SEASON), 1);
            board.click((back, y), size, &mut s);
            board.click((back, y), size, &mut s);
            assert_eq!(s.get(SEASON), 4);

            let middle = |second| {
                let (x, y, w) = p.button(second);
                ((x + w / 2) as f32, y as f32 + 5.0)
            };
            // Nothing to bring back yet.
            assert_eq!(board.click(middle(true), size, &mut s), None);
            assert_eq!(board.click(middle(false), size, &mut s), None);
            // Another click in between takes the question back.
            board.click((next, y), size, &mut s);
            assert_eq!(board.click(middle(false), size, &mut s), None);
            let action = board.click(middle(false), size, &mut s);
            assert_eq!(action, Some(Action::NewForest));
            let action = board.click(middle(true), size, &mut s);
            assert_eq!(action, Some(Action::OldForest));

            assert!(board.is_open());
            let corner = ((p.x + p.w - 8) as f32, p.y as f32 + 6.0);
            board.click(corner, size, &mut s);
            assert!(!board.is_open());
        }
    }
}
