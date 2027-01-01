//! What the player can choose. Everything is a small list of options.

use crate::clock::Day;

pub struct Item {
    /// Name in the settings file.
    key: &'static str,
    pub label: &'static str,
    pub options: &'static [&'static str],
    normal: usize,
}

const fn item(
    key: &'static str,
    label: &'static str,
    options: &'static [&'static str],
    normal: usize,
) -> Item {
    Item {
        key,
        label,
        options,
        normal,
    }
}

pub const ANIMALS: usize = 0;
pub const PACE: usize = 1;
pub const DRAWING: usize = 2;
pub const BATTERY: usize = 3;
pub const SEASON: usize = 4;
pub const HALF: usize = 5;
pub const DOUBLE_CLICK: usize = 6;
pub const TASKBAR: usize = 7;
pub const HOLD: usize = 8;
pub const SEE_MOUSE: usize = 9;
/// Settings up to here are on the board. The others are in the tray menu.
pub const ON_BOARD: usize = 10;
pub const TIME: usize = 10;
pub const WEATHER: usize = 11;
pub const SOUND: usize = 12;

pub const ITEMS: [Item; 13] = [
    item("animals", "Animals", &["Few", "Normal", "Many"], 1),
    item("pace", "Weather changes", &["Rarely", "Normal", "Often"], 1),
    item("drawing", "Movement", &["Saving", "Normal", "Smooth"], 1),
    item("battery", "On battery", &["No change", "Save", "Rest"], 1),
    item(
        "season",
        "Season",
        &["Calendar", "Spring", "Summer", "Autumn", "Winter"],
        0,
    ),
    item("half", "Half of the world", &["North", "South"], 0),
    item("hide-icons", "Hide icons", &["Never", "Double-click"], 1),
    item("taskbar", "Taskbar", &["Normal", "Clear"], 0),
    item(
        "hold",
        "Hold for the wheel",
        &["Short", "Normal", "Long"],
        1,
    ),
    item("see-mouse", "Animals see mouse", &["No", "Yes"], 1),
    item(
        "time",
        "",
        &["clock", "morning", "day", "evening", "night"],
        0,
    ),
    item(
        "weather",
        "",
        &["own", "clear", "rain", "storm", "fog", "windy"],
        0,
    ),
    item("sound", "", &["off", "quiet", "normal", "loud"], 0),
];

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Settings([usize; ITEMS.len()]);

impl Default for Settings {
    fn default() -> Self {
        Self(std::array::from_fn(|i| ITEMS[i].normal))
    }
}

impl Settings {
    pub fn get(&self, item: usize) -> usize {
        self.0[item]
    }

    pub fn set(&mut self, item: usize, choice: usize) {
        if choice < ITEMS[item].options.len() {
            self.0[item] = choice;
        }
    }

    /// The next or the previous option, round and round.
    pub fn turn(&mut self, item: usize, forward: bool) {
        let count = ITEMS[item].options.len();
        let step = if forward { 1 } else { count - 1 };
        self.0[item] = (self.0[item] + step) % count;
    }

    pub fn save(&self) -> String {
        let line = |(item, &at): (&Item, &usize)| format!("{} {}\n", item.key, item.options[at]);
        ITEMS.iter().zip(&self.0).map(line).collect()
    }

    /// Lines that make no sense keep their normal choice.
    pub fn load(text: &str) -> Self {
        let mut all = Self::default();
        for line in text.lines() {
            let Some((key, choice)) = line.trim().split_once(' ') else {
                continue;
            };
            if let Some(i) = ITEMS.iter().position(|item| item.key == key)
                && let Some(at) = ITEMS[i].options.iter().position(|o| *o == choice)
            {
                all.0[i] = at;
            }
        }
        all
    }

    /// The day that the forest shows for a real date.
    pub fn day(&self, (year, month, day): (i32, i32, i32)) -> Day {
        let mut shown = Day::from_date(year, month, day);
        match self.get(SEASON) {
            // The middle of each season, where it looks its best.
            1 => shown.of_year = 122,
            2 => shown.of_year = 190,
            3 => shown.of_year = 296,
            4 => shown.of_year = 20,
            _ if self.get(HALF) == 1 => shown.of_year = (shown.of_year + 181) % 365 + 1,
            _ => {}
        }
        shown
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_choice_can_be_saved() {
        for (i, item) in ITEMS.iter().enumerate() {
            for choice in 0..item.options.len() {
                let mut s = Settings::default();
                s.set(i, choice);
                assert_eq!(Settings::load(&s.save()), s);
            }
        }
    }

    #[test]
    fn a_damaged_file_does_no_harm() {
        let text = "animals Many\nseason Monsoon\nhello\n\ntime night\nhold";
        let s = Settings::load(text);
        assert_eq!((s.get(ANIMALS), s.get(SEASON), s.get(TIME)), (2, 0, 4));
        assert_eq!(s.get(HOLD), 1);
    }

    #[test]
    fn turning_goes_round() {
        let mut s = Settings::default();
        s.turn(SEASON, false);
        assert_eq!(s.get(SEASON), 4);
        s.turn(SEASON, true);
        assert_eq!(s.get(SEASON), 0);
    }

    #[test]
    fn the_south_has_summer_in_january() {
        let mut s = Settings::default();
        s.set(HALF, 1);
        assert!(s.day((2027, 1, 10)).season().warm > 0.9);
        assert!(s.day((2027, 7, 20)).season().snow > 0.9);
        for month in 1..=12 {
            assert!((1..=366).contains(&s.day((2028, month, 28)).of_year));
        }
        s.set(SEASON, 3);
        assert!(s.day((2027, 1, 10)).season().turned > 0.7);
    }
}
