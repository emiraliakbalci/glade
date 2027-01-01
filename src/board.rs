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
    /// Narrow screens show the signs on two pages.
    second_page: bool,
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
    /// Turns to the other page.
    More,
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
    /// The settings on this page: the first one, and one after the last.
    from: usize,
    to: usize,
}

const TITLE: i32 = 17;
const ROW: i32 = 13;
/// Settings on the first page of a narrow screen. The second page has fewer,
/// because it also has the forest buttons.
const FIRST_PAGE: usize = 6;

impl Plan {
    fn new(w: i32, open: i32, second_page: bool) -> Self {
        let narrow = w < 206;
        let wide = if narrow { w - 2 } else { 194 };
        let (from, to) = match (narrow, second_page) {
            (false, _) => (0, ON_BOARD),
            (true, false) => (0, FIRST_PAGE),
            (true, true) => (FIRST_PAGE, ON_BOARD),
        };
        // Both pages are as high as the first one, so nothing jumps.
        let rows = if narrow { FIRST_PAGE } else { ON_BOARD };
        let high_with = |row: i32| TITLE + row * rows as i32 + ROW + 9;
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
            from,
            to,
        }
    }

    fn row(&self, i: usize) -> i32 {
        self.y + TITLE + (i - self.from) as i32 * self.row
    }

    fn right(&self) -> i32 {
        self.x + self.w - 7
    }

    /// The buttons on this page, each with its corner and width.
    fn buttons(&self) -> Vec<(Spot, i32, i32, i32)> {
        let y = self.row(self.to) + 3;
        if self.narrow {
            let all: &[Spot] = match self.from {
                0 => &[Spot::More],
                _ => &[Spot::More, Spot::New, Spot::Old],
            };
            let place = |(i, spot): (usize, &Spot)| {
                let y = y + i as i32 * ROW;
                (*spot, self.x + 4, y, self.w - 8)
            };
            return all.iter().enumerate().map(place).collect();
        }
        let half = (self.w - 17) / 2;
        vec![
            (Spot::New, self.x + 7, y, half),
            (Spot::Old, self.x + 10 + half, y, half),
        ]
    }
}

impl Board {
    pub fn open(&mut self, has_old: bool) {
        *self = Self {
            open: true,
            sure: false,
            has_old,
            second_page: false,
        };
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Corner and size in world pixels.
    pub fn area(w: i32, open: i32) -> (i32, i32, i32, i32) {
        let p = Plan::new(w, open, false);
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
        for (spot, bx, by, bw) in p.buttons() {
            if (bx..bx + bw).contains(&x) && (by..by + ROW).contains(&y) {
                let there = spot != Spot::Old || self.has_old;
                return if there { spot } else { Spot::Nothing };
            }
        }
        let i = p.from + ((y - p.row(p.from)).max(0) / p.row) as usize;
        if i < p.to {
            // Only the left arrow goes back.
            let back = (p.choice - 2..(p.choice + p.right()) / 2 - 14).contains(&x);
            return Spot::Row(i, !back);
        }
        Spot::Nothing
    }

    pub fn click(
        &mut self,
        at: (f32, f32),
        (w, open): (i32, i32),
        settings: &mut Settings,
    ) -> Option<Action> {
        let spot = self.spot(&Plan::new(w, open, self.second_page), at);
        let sure = std::mem::take(&mut self.sure);
        match spot {
            Spot::Outside | Spot::Close => self.open = false,
            Spot::Nothing => {}
            Spot::More => self.second_page = !self.second_page,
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
        let p = Plan::new(f.w, open, self.second_page);
        let on = mouse.map_or(Spot::Outside, |m| self.spot(&p, m));
        let wood = |i: usize| Ramp::Wood.nth(i);
        let middle = p.x + p.w / 2;
        for py in p.y..open.max(p.y + p.h) {
            for px in -3..=3i32 {
                let shade = if px.abs() == 3 { 0 } else { (px + 4) / 2 + 1 };
                f.set(middle + px, py, wood(shade as usize));
            }
        }
        let from = if p.narrow { 0 } else { 30 };
        plank(f, (p.x + from, p.y, p.w - from - 3, TITLE - 2), 1, false);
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
        for (i, item) in ITEMS.iter().enumerate().take(p.to).skip(p.from) {
            let y = p.row(i);
            let lit = matches!(on, Spot::Row(at, _) if at == i);
            // Narrow signs have no room to hang crooked.
            let lean = [0, 3, -2, 2, -3, 1, -1, 3, 0][i % 9];
            let (x, w) = match p.narrow {
                true => (p.x, p.w),
                false => (p.x + 2 + lean, p.w - 4),
            };
            plank(f, (x, y, w, p.row), i as i32 + 3, lit);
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
        for (spot, x, y, w) in p.buttons() {
            if spot == Spot::Old && !self.has_old {
                continue;
            }
            plank(f, (x, y, w, ROW), 40, on == spot);
            let name = match (spot, self.sure) {
                (Spot::More, _) if self.second_page => "Back",
                (Spot::More, _) => "More signs",
                (Spot::Old, _) => "Old forest back",
                (_, true) => "Sure? Click again",
                _ => "New forest",
            };
            text::write(f, name, x + w / 2 - text::width(name) / 2, y + 3, ink);
        }
    }
}

/// One wooden sign: its corner and its size.
fn plank(f: &mut Canvas, (x, y, w, h): (i32, i32, i32, i32), salt: i32, lit: bool) {
    let wood = |i: usize| Ramp::Wood.nth(i);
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
}

/// A small sign that tells about the sounds, once.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Hint {
    /// Seconds that it was seen.
    pub age: f32,
}

const HINT: [&str; 4] = [
    "The forest has",
    "sound. Click the",
    "pine tree by",
    "the clock.",
];

impl Hint {
    /// How long it stays.
    pub const LIFE: f32 = 120.0;

    /// Corner and size. `foot` is where its pole stands.
    fn area(foot: (f32, f32), w: i32) -> (i32, i32, i32, i32) {
        let wide = HINT.iter().map(|t| text::width(t)).max().unwrap_or(0) + 11;
        let high = HINT.len() as i32 * 9 + 7;
        let x = (foot.0 as i32 - wide / 2).clamp(0, (w - wide).max(0));
        (x, foot.1 as i32 - high - 9, wide, high)
    }

    pub fn is_at(foot: (f32, f32), w: i32, (x, y): (f32, f32)) -> bool {
        let (left, top, wide, high) = Self::area(foot, w);
        (left..left + wide).contains(&(x as i32)) && (top..top + high).contains(&(y as i32))
    }

    pub fn draw(f: &mut Canvas, foot: (f32, f32)) {
        let (x, y, w, h) = Self::area(foot, f.w);
        let middle = x + w / 2;
        for py in y + h..=foot.1 as i32 {
            for (px, shade) in [(-2, 0), (-1, 1), (0, 2), (1, 2), (2, 0)] {
                f.set(middle + px, py, Ramp::Wood.nth(shade));
            }
        }
        plank(f, (x, y, w, h), 7, false);
        for (i, line) in HINT.iter().enumerate() {
            let at = middle - text::width(line) / 2;
            text::write(f, line, at, y + 4 + i as i32 * 9, Ramp::Wood.nth(0));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::SEASON;

    #[test]
    fn everything_fits_and_can_be_read() {
        let wide = [(320, 173), (341, 182), (430, 173), (206, 164)];
        let upright = [(98, 166), (96, 166), (103, 178), (110, 170)];
        for (w, open) in wide.into_iter().chain(upright) {
            let mut seen = 0;
            for second_page in [false, true] {
                let p = Plan::new(w, open, second_page);
                assert!(p.x >= 0 && p.x + p.w <= w);
                assert!(p.h <= open, "{} is too high for {open}", p.h);
                assert!(p.buttons().iter().all(|b| b.2 + ROW <= p.y + p.h));
                seen += p.to - p.from;
                for item in &ITEMS[p.from..p.to] {
                    assert!(text::knows(item.label) && text::width(item.label) + 4 < p.w - 2);
                    if !p.narrow {
                        assert!(p.x + 10 + text::width(item.label) < p.choice - 2);
                    }
                    for option in item.options {
                        assert!(text::knows(option));
                        assert!(text::width(option) < p.right() - p.choice - 18);
                    }
                }
                for name in [
                    "New forest",
                    "Sure? Click again",
                    "Old forest back",
                    "More signs",
                    "Back",
                ] {
                    let fits = |b: &(Spot, i32, i32, i32)| text::width(name) < b.3 - 2;
                    assert!(text::knows(name) && p.buttons().iter().all(fits));
                }
            }
            assert_eq!(seen, if w < 206 { ON_BOARD } else { ON_BOARD * 2 });
        }
    }

    #[test]
    fn the_hint_fits_everywhere() {
        assert!(HINT.iter().all(|t| text::knows(t)));
        for w in [96, 320] {
            let (x, y, wide, _) = Hint::area((w as f32 * 0.42, 140.0), w);
            assert!(x >= 0 && x + wide <= w && y > 40);
            assert!(Hint::is_at(
                (w as f32 * 0.42, 140.0),
                w,
                (x as f32 + 2.0, y as f32 + 2.0)
            ));
        }
    }

    #[test]
    fn clicks_turn_settings_and_ask_before_a_new_forest() {
        for size in [(320, 173), (98, 166)] {
            let p = Plan::new(size.0, size.1, false);
            let (mut board, mut s) = (Board::default(), Settings::default());
            board.open(false);
            let low = if p.narrow { 12.0 } else { 4.0 };
            let y = p.row(SEASON) as f32 + low;
            let (back, next) = (p.choice as f32 + 2.0, p.right() as f32 - 4.0);
            board.click((next, y), size, &mut s);
            assert_eq!(s.get(SEASON), 1);
            board.click((back, y), size, &mut s);
            board.click((back, y), size, &mut s);
            assert_eq!(s.get(SEASON), 4);

            let middle = |p: &Plan, spot| {
                let all = p.buttons();
                let (_, x, y, w) = all.into_iter().find(|b| b.0 == spot).unwrap();
                ((x + w / 2) as f32, y as f32 + 5.0)
            };
            let p = if p.narrow {
                board.click(middle(&p, Spot::More), size, &mut s);
                Plan::new(size.0, size.1, true)
            } else {
                p
            };
            // Every sign on this page turns its own setting.
            for i in p.from..p.to {
                let before = s;
                board.click((next, p.row(i) as f32 + low), size, &mut s);
                let changed = |at: &usize| s.get(*at) != before.get(*at);
                assert_eq!((0..ITEMS.len()).filter(changed).collect::<Vec<_>>(), [i]);
            }
            let (new, old) = (middle(&p, Spot::New), middle(&p, Spot::Old));
            // Nothing to bring back yet.
            assert_eq!(board.click(old, size, &mut s), None);
            assert_eq!(board.click(new, size, &mut s), None);
            // Another click in between takes the question back.
            board.click((next, p.row(p.from) as f32 + low), size, &mut s);
            assert_eq!(board.click(new, size, &mut s), None);
            let action = board.click(new, size, &mut s);
            assert_eq!(action, Some(Action::NewForest));
            let action = board.click(old, size, &mut s);
            assert_eq!(action, Some(Action::OldForest));
            if p.narrow {
                board.click(middle(&p, Spot::More), size, &mut s);
                assert!(!board.second_page);
            }

            assert!(board.is_open());
            let corner = ((p.x + p.w - 8) as f32, p.y as f32 + 6.0);
            board.click(corner, size, &mut s);
            assert!(!board.is_open());
        }
    }
}
