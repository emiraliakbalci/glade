//! Makes the icon and the moving picture for the GitHub page. Only built for
//! tests, so none of this is in the program:
//! `cargo test --release film -- --ignored`

use crate::art::CLEAR;
use crate::clock::Day;
use crate::weather::Choice;
use crate::wheel::Tool;
use crate::world::World;
use std::fs;

/// Packs colour numbers the way GIF wants it (LZW with 8 bits).
fn pack(pixels: &[u8]) -> Vec<u8> {
    const START: u16 = 256;
    let (mut out, mut bits, mut count) = (Vec::new(), 0u32, 0);
    let mut put = |code: u16, size: u32, flush: bool| {
        bits |= u32::from(code) << count;
        count += size;
        while count >= 8 || (flush && count > 0) {
            out.push(bits as u8);
            bits >>= 8;
            count = count.saturating_sub(8);
        }
    };
    let fresh = || vec![[0u16; 256]; 4096];
    let (mut table, mut next, mut size) = (fresh(), 258u16, 9);
    put(START, size, false);
    let mut word = u16::from(pixels[0]);
    for &p in &pixels[1..] {
        let known = table[word as usize][p as usize];
        if known != 0 {
            word = known;
            continue;
        }
        put(word, size, false);
        if next < 4096 {
            table[word as usize][p as usize] = next;
            if u32::from(next) == 1 << size && size < 12 {
                size += 1;
            }
            next += 1;
        } else {
            put(START, size, false);
            (table, next, size) = (fresh(), 258, 9);
        }
        word = u16::from(p);
    }
    put(word, size, false);
    if u32::from(next) == 1 << size && size < 12 {
        size += 1;
    }
    put(START + 1, size, true);
    out
}

struct Film {
    file: Vec<u8>,
    scale: usize,
    last: (Vec<u8>, Vec<u32>),
}

impl Film {
    fn new(w: usize, h: usize, scale: usize) -> Self {
        let mut file = b"GIF89a".to_vec();
        for side in [w * scale, h * scale] {
            file.extend((side as u16).to_le_bytes());
        }
        file.extend([0x70, 0, 0]);
        file.extend(b"\x21\xFF\x0BNETSCAPE2.0\x03\x01\x00\x00\x00");
        Self {
            file,
            scale,
            last: (Vec::new(), Vec::new()),
        }
    }

    /// `wait` is in hundredths of a second.
    fn add(&mut self, world: &mut World, wait: u16) {
        let (w, h) = (world.w as usize, world.h as usize);
        let colours = world.palette();
        let now = world.draw().px.clone();
        // What stayed the same is left out, which makes the file smaller.
        let same = colours == self.last.1;
        let part: Vec<u8> = (0..now.len())
            .map(|i| {
                if same && self.last.0[i] == now[i] {
                    CLEAR
                } else {
                    now[i]
                }
            })
            .collect();
        let s = self.scale;
        let big: Vec<u8> = (0..w * h * s * s)
            .map(|i| part[i / (w * s) / s * w + i % (w * s) / s])
            .collect();
        self.file.extend([0x21, 0xF9, 4, 0x05]);
        self.file.extend(wait.to_le_bytes());
        self.file.extend([CLEAR, 0, 0x2C, 0, 0, 0, 0]);
        for side in [w * s, h * s] {
            self.file.extend((side as u16).to_le_bytes());
        }
        self.file.push(0x87);
        for i in 0..256 {
            let c = colours.get(i).copied().unwrap_or(0);
            self.file.extend([(c >> 16) as u8, (c >> 8) as u8, c as u8]);
        }
        self.file.push(8);
        for piece in pack(&big).chunks(255) {
            self.file.push(piece.len() as u8);
            self.file.extend(piece);
        }
        self.file.push(0);
        self.last = (now, colours);
    }
}

#[test]
#[ignore]
fn film_of_a_day() {
    let day = Day {
        of_year: 172,
        moon: 0.42,
    };
    let mut world = World::new(320, 180, 0, day);
    world.wake(11);
    world.grow(1.0e6);
    for (x, y) in [(30.0, 156.0), (62.0, 150.0), (108.0, 139.0), (300.0, 152.0)] {
        world.use_tool(Tool::Seeds, x, y);
    }
    world.grow(1.0e6 + 9.0 * 86_400.0);
    let mut film = Film::new(320, 180, 2);
    let mut run = |world: &mut World,
                   frames: i32,
                   steps: i32,
                   hours: (f32, f32),
                   hand: &dyn Fn(f32) -> Option<(f32, f32)>| {
        for i in 0..frames {
            let t = i as f32 / (frames - 1).max(1) as f32;
            world.hour = hours.0 + (hours.1 - hours.0) * t;
            for _ in 0..steps {
                world.update(0.04, hand(t));
            }
            film.add(world, 9);
        }
    };
    let away = |_: f32| None;
    // Sunrise, and a walk through the grass.
    run(&mut world, 26, 2, (4.6, 9.5), &away);
    run(&mut world, 16, 2, (9.5, 10.5), &|t| {
        Some((60.0 + t * 90.0, 152.0))
    });
    // The wheel opens, and seeds are planted.
    world.hold(150.0, 100.0);
    run(&mut world, 14, 2, (10.5, 10.5), &|t| {
        Some((150.0 + t * 21.0, 100.0 - t * 7.0))
    });
    world.click(171.0, 93.0);
    run(&mut world, 8, 2, (10.5, 10.6), &|t| {
        Some((171.0 - t * 30.0, 93.0 + t * 56.0))
    });
    world.click(141.0, 149.0);
    run(&mut world, 6, 2, (10.6, 10.7), &|_| Some((141.0, 149.0)));
    world.grow(1.0e6 + 9.02 * 86_400.0);
    world.wheel_away();
    // Rain comes, goes, and leaves a rainbow.
    world.choice = Choice::Rain;
    run(&mut world, 26, 11, (10.7, 14.5), &away);
    world.choice = Choice::Clear;
    run(&mut world, 26, 9, (14.5, 16.5), &away);
    // Evening and night.
    run(&mut world, 34, 2, (16.5, 23.5), &away);
    run(&mut world, 14, 2, (23.5, 23.6), &away);
    film.file.push(0x3B);
    fs::create_dir_all("docs/images").unwrap();
    fs::write("docs/images/glade.gif", &film.file).unwrap();
    println!("{} KB", film.file.len() / 1024);
}

/// The tray icon in the sizes that Windows wants.
#[test]
#[ignore]
fn film_icon_file() {
    let icon = crate::tray_icon();
    let mut colours = vec![0u32];
    for c in icon {
        if !colours.contains(&c) {
            colours.push(c);
        }
    }
    let sizes = [16usize, 32, 48, 256];
    let mut pictures = Vec::new();
    for size in sizes {
        let mut p = Vec::new();
        p.extend(40u32.to_le_bytes());
        p.extend((size as u32).to_le_bytes());
        p.extend((size as u32 * 2).to_le_bytes());
        p.extend([1, 0, 8, 0]);
        p.extend([0; 24]);
        for i in 0..256 {
            let c = colours.get(i).copied().unwrap_or(0) & 0xFF_FFFF;
            p.extend(c.to_le_bytes());
        }
        // The icon is made of 16 by 16 big pixels. Rows go from the bottom up.
        let at = |x: usize, y: usize| icon[(y * 16 / size) * 2 * 32 + (x * 16 / size) * 2];
        for y in (0..size).rev() {
            p.extend((0..size).map(|x| colours.iter().position(|c| *c == at(x, y)).unwrap() as u8));
        }
        for y in (0..size).rev() {
            let mut row = vec![0u8; size.div_ceil(32) * 4];
            for x in (0..size).filter(|x| at(*x, y) == 0) {
                row[x / 8] |= 0x80 >> (x % 8);
            }
            p.extend(row);
        }
        pictures.push(p);
    }
    let mut file = vec![0, 0, 1, 0, sizes.len() as u8, 0];
    let mut at = 6 + 16 * sizes.len();
    for (size, p) in sizes.iter().zip(&pictures) {
        // 256 is written as 0.
        file.extend([*size as u8, *size as u8, 0, 0, 1, 0, 8, 0]);
        file.extend((p.len() as u32).to_le_bytes());
        file.extend((at as u32).to_le_bytes());
        at += p.len();
    }
    file.extend(pictures.concat());
    fs::create_dir_all("assets").unwrap();
    fs::write("assets/glade.ico", file).unwrap();
}
