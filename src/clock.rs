//! The calendar: sun times, the shape of the moon and how far each season is.
//! Made for the northern half of the world.

use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Day {
    /// 1 is the first of January.
    pub of_year: i32,
    /// 0.0 is a new moon, 0.5 a full moon.
    pub moon: f32,
}

/// How much of each thing there is today, from 0.0 to 1.0.
#[derive(Clone, Copy, Debug)]
pub struct Season {
    /// Leaves that have changed colour.
    pub turned: f32,
    /// Leaves that have fallen off the trees.
    pub bare: f32,
    /// Fallen leaves still lying on the ground.
    pub litter: f32,
    pub snow: f32,
    /// How pale the grass is.
    pub wither: f32,
    pub flowers: f32,
    /// Warm nights, for fireflies.
    pub warm: f32,
}

/// Days since 1970-01-01.
fn day_number(year: i32, month: i32, day: i32) -> i32 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let doy = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
    era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468
}

/// Rises from day `a` to `b`, falls from `c` to `d`, and may pass new year.
fn window(day: i32, a: i32, b: i32, c: i32, d: i32) -> f32 {
    let after = |x: i32| (x - a).rem_euclid(365) as f32;
    let now = after(day);
    let up = (now / after(b)).min(1.0);
    let down = ((now - after(c)) / (after(d) - after(c))).clamp(0.0, 1.0);
    up.min(1.0 - down)
}

impl Day {
    pub fn from_date(year: i32, month: i32, day: i32) -> Self {
        let number = day_number(year, month, day);
        // A known new moon: 6 January 2000, 18:14. Evenings count here.
        let since = (number - day_number(2000, 1, 6)) as f64 + 0.1;
        Self {
            of_year: number - day_number(year, 1, 1) + 1,
            moon: (since / 29.530_588_853).rem_euclid(1.0) as f32,
        }
    }

    /// Hours of daylight, typical for the middle latitudes.
    fn length(&self) -> f32 {
        12.15 - 3.0 * ((self.of_year as f32 + 10.0) / 365.25 * TAU).cos()
    }

    pub fn sunrise(&self) -> f32 {
        self.noon() - self.length() / 2.0
    }

    pub fn sunset(&self) -> f32 {
        self.noon() + self.length() / 2.0
    }

    pub fn noon(&self) -> f32 {
        12.5
    }

    /// Hours to the nearest sunrise or sunset. Below zero at night.
    pub fn daylight(&self, hour: f32) -> f32 {
        (hour - self.sunrise()).min(self.sunset() - hour)
    }

    /// How dark it is: 0.0 by day, 1.0 when the night is complete.
    pub fn darkness(&self, hour: f32) -> f32 {
        ((-self.daylight(hour) - 0.1) / 1.1).clamp(0.0, 1.0)
    }

    /// The way of the sun over the sky, 0.0 at sunrise and 1.0 at sunset.
    pub fn sun_way(&self, hour: f32) -> f32 {
        (hour - self.sunrise()) / self.length()
    }

    /// The way of the moon over the sky, 0.0 at sunset and 1.0 at sunrise.
    pub fn moon_way(&self, hour: f32) -> f32 {
        // Counted from noon, so that midnight is not a jump.
        let since_noon = (hour - self.noon()).rem_euclid(24.0);
        (since_noon - self.length() / 2.0) / (24.0 - self.length())
    }

    /// The highest point of the sun: lower in winter.
    pub fn sun_height(&self) -> f32 {
        0.62 + 0.38 * ((self.length() - 9.15) / 6.0)
    }

    /// How much of the moon is lit.
    pub fn moonlight(&self) -> f32 {
        (self.moon * PI).sin().powi(2)
    }

    pub fn season(&self) -> Season {
        let d = self.of_year;
        Season {
            turned: window(d, 255, 305, 60, 61),
            bare: window(d, 283, 335, 74, 120),
            litter: window(d, 288, 325, 60, 90),
            snow: window(d, 339, 15, 40, 74),
            wither: window(d, 293, 345, 69, 105),
            flowers: window(d, 79, 121, 253, 298),
            warm: window(d, 130, 150, 243, 263),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn moon(y: i32, m: i32, d: i32) -> f32 {
        Day::from_date(y, m, d).moon
    }

    #[test]
    fn the_moon_matches_known_nights() {
        // Solar eclipses are new moons, lunar eclipses are full moons.
        for (y, m, d) in [(2017, 8, 21), (2024, 4, 8), (2026, 8, 12)] {
            let phase = moon(y, m, d);
            assert!(phase.min(1.0 - phase) < 0.04, "{y}-{m}-{d}: {phase}");
        }
        for (y, m, d) in [(2018, 7, 27), (2022, 11, 8), (2025, 9, 7)] {
            let phase = moon(y, m, d);
            assert!((phase - 0.5).abs() < 0.04, "{y}-{m}-{d}: {phase}");
        }
    }

    #[test]
    fn days_are_long_in_summer_and_short_in_winter() {
        let summer = Day::from_date(2027, 6, 21);
        let winter = Day::from_date(2027, 12, 21);
        assert!((summer.sunset() - summer.sunrise() - 15.1).abs() < 0.2);
        assert!((winter.sunset() - winter.sunrise() - 9.1).abs() < 0.2);
        assert!(summer.darkness(12.0) == 0.0 && summer.darkness(1.0) == 1.0);
        assert_eq!(Day::from_date(2028, 12, 31).of_year, 366);
    }

    #[test]
    fn seasons_change_slowly_all_year() {
        let all = |d: i32| {
            let s = Day {
                of_year: d,
                moon: 0.0,
            }
            .season();
            [s.bare, s.litter, s.snow, s.wither, s.flowers, s.warm]
        };
        for d in 1..=366 {
            for (a, b) in all(d).into_iter().zip(all(d % 366 + 1)) {
                assert!((0.0..=1.0).contains(&a));
                assert!((a - b).abs() < 0.06, "jump on day {d}");
            }
        }
        let july = Day::from_date(2027, 7, 10).season();
        assert!(july.snow == 0.0 && july.bare == 0.0 && july.flowers == 1.0);
        let january = Day::from_date(2027, 1, 20).season();
        assert!(january.snow == 1.0 && january.bare == 1.0 && january.flowers == 0.0);
    }
}
