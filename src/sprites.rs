//! The animals, drawn as letters. They all look to the left.
//!
//! `o` fur, `h` light fur, `s` dark fur, `l` belly, `w` tail, `d` hooves,
//! `a` antlers, `p` pink, `y` beak, `K` and `k` the upper and lower eye,
//! `n` nose.

pub type Sprite = &'static [&'static str];

pub const DEER: Sprite = &[
    "..a.....a........",
    ".aa.a.a.aa.......",
    "..aaa.aaa........",
    "...a...a.........",
    "oo.ooooo.oo......",
    ".ooooooooo.......",
    "..oKooKoo........",
    "..okookoo........",
    "..oolllo.........",
    "..olnnlo.........",
    "...llllo.........",
    "....looooooooo...",
    "....llooohoohool.",
    "....llooooohoooll",
    "....loohoooooooll",
    "....looooooooooo.",
    ".....oolllloooss.",
    ".....oo.ss.oo.ss.",
    ".....oo.ss.oo.ss.",
    ".....o..s..o..s..",
    ".....d..d..d..d..",
];

/// Legs for walking, drawn over the last four rows.
pub const DEER_LEGS: [Sprite; 2] = [
    &[
        ".....oo.ss.oo.ss.",
        "....oo..ss.oo..ss",
        "....o....s.o....s",
        "....d....d.d....d",
    ],
    &[
        ".....oo.ss.oo.ss.",
        ".....ooss..ooss..",
        "......os....os...",
        "......dd....dd...",
    ],
];

pub const DEER_EAT: Sprite = &[
    "......ooooooooo..",
    ".....loohoohoool.",
    "a..a.oooohoooooll",
    "aa.aooohoooooooll",
    "oaaooooooooooooo.",
    "oooooooolllloss..",
    ".oKooKo.ss.oo.ss.",
    ".okooko.ss.oo.ss.",
    ".olnnlo.s..o..s..",
    "..llll..d..d..d..",
];

pub const DEER_LIE: Sprite = &[
    "..a.....a........",
    ".aa.a.a.aa.......",
    "..aaa.aaa........",
    "oo.ooooo.oo......",
    ".ooooooooo.......",
    "..oooooooooooo...",
    "..oKooKoohoohoo..",
    "..okookoooohoool.",
    "..olnnlooooooool.",
    "...llll.sooosss..",
];

pub const RABBIT: Sprite = &[
    "...oo..oo...",
    "...op..po...",
    "...op..po...",
    "...oo..oo...",
    "..oooooooo..",
    ".oooooooooo.",
    ".oKooooKooo.",
    ".okooppokoo.",
    ".oollllloooo",
    "..olllloooow",
    "..oooooooooo",
    "..ollllooo..",
    "..ll..llll..",
];

pub const RABBIT_HOP: Sprite = &[
    "....oo..oo....",
    "....op..po....",
    "....oo..oo....",
    "..oooooooo....",
    ".oooooooooo...",
    ".oKooooKoooo..",
    ".okooppokoooo.",
    ".oollllooooooo",
    "..llllooooooow",
    ".ll...oo..lll.",
];

pub const RABBIT_UP: Sprite = &[
    "...oo..oo...",
    "...op..po...",
    "...op..po...",
    "...op..po...",
    "..oooooooo..",
    ".oooooooooo.",
    ".oKooooKooo.",
    ".okooppokoo.",
    "..ollllooo..",
    "..oolllloo..",
    "..oolllloo..",
    "..oolllloo..",
    "..oolllloow.",
    "..ooollooow.",
    "...ll..ll...",
];

pub const RABBIT_LIE: Sprite = &[
    ".....sss.....",
    "....ssooooo..",
    "..oosoooooooo",
    ".ooooooooooow",
    ".okookoooooow",
    ".olppllooooo.",
    "..llllllllll.",
];

pub const BIRD: Sprite = &[
    "..ooo...", ".koooo..", "yoooooh.", ".llooohh", ".lllooo.", "..lll...", "..d.d...",
];

pub const BIRD_PECK: Sprite = &[
    "....oooh", "..ooooh.", ".kooohh.", ".ooooo..", "yllloo..", "...d.d..",
];

pub const BIRD_FLY: [Sprite; 2] = [
    &[
        ".....hh..",
        "....hhh..",
        "..oohhh..",
        ".koooho..",
        "yoooooohh",
        ".lloooo..",
    ],
    &[
        "..oo.....",
        ".koooo...",
        "yoooooohh",
        ".llhhoo..",
        "...hhh...",
        "....hh...",
    ],
];

pub const HEART: Sprite = &["x.x", "xxx", ".x."];

pub const SNAIL: Sprite = &["...ss.", "s.sos.", "llssss", ".llll."];
pub const SNAIL_HIDDEN: Sprite = &["...ss.", "..sos.", "..ssss"];

pub fn width(sprite: Sprite) -> i32 {
    sprite.iter().map(|row| row.len()).max().unwrap_or(0) as i32
}

pub const FOX: Sprite = &[
    "..d.....d.........",
    "..oo...oo.........",
    "..ooo.ooo......oo.",
    "..ooooooo.....oooo",
    ".oKoooooKoo..ooooo",
    ".okoooookoooooooll",
    ".llloollloooooolll",
    "..llnnllooooooolll",
    "...llllooooooos.l.",
    "...olllooooooos...",
    "...oollooooooss...",
    "...dd.dd.dd.dd....",
    "...dd.dd.dd.dd....",
];

pub const FOX_LEGS: [Sprite; 2] = [
    &["..dd..dd.dd..dd...", "..d....d.d....d..."],
    &["....dddd..ddd.....", "....dd.d..dd......"],
];

pub const FOX_CURL: Sprite = &[
    "....d...d.....",
    "...oo..ooooo..",
    "..oooooooooooo",
    ".okooookoooooo",
    ".llllllooollll",
    "..lnnlloolllll",
    "..ooooooollll.",
    "...oooooooo...",
];

pub const CAT: Sprite = &[
    "..o....o........",
    "..oo..oo......o.",
    "..oooooo.......o",
    ".oosoosoo......o",
    ".oKoooKoo.....oo",
    ".okoookoooooooo.",
    ".llopolloosooso.",
    "..llllloosoosoo.",
    "...oooooooooooo.",
    "...ollooosoosoo.",
    "...olloooooooos.",
    "...oo.oo..oo.oo.",
    "...ll.ll..ll.ll.",
];

pub const CAT_LEGS: [Sprite; 2] = [
    &["..oo...oo.oo..oo", "..ll...ll.ll..ll"],
    &["....oooo...ooo..", "....llll...lll.."],
];

/// Sneaking up on something.
pub const CAT_LOW: Sprite = &[
    "..o....o........",
    "..oo..oo.......o",
    ".oosoosoo.....oo",
    ".oKoooKoooooooo.",
    ".okoookoosoosoo.",
    ".llopolloosoosoo",
    "..llllooooooooo.",
    "...ll.ll..ll.ll.",
];

pub const CAT_CURL: Sprite = &[
    "...o...o......",
    "...oo.oooooo..",
    "..oosooosooso.",
    "..okookoosooso",
    "..lopoloosooso",
    "..llllooooooo.",
    "...ooooosssoo.",
];

pub const DOG: Sprite = &[
    "...oooooo.........",
    ".ddoooooodd......o",
    ".dddoooodddd....oo",
    ".ddoKooKodd.....o.",
    ".ddokookodd....oo.",
    "..dollllodooooooo.",
    "...llnnllooooohoo.",
    "...lllllloooohhoo.",
    "....pplooooooooos.",
    "....llooooooooos..",
    "....llloooooooss..",
    "....oo.oo..oo.oo..",
    "....ll.ll..ll.ll..",
];

/// The same dog with its tail on the other side.
pub const DOG_WAG: Sprite = &[
    "...oooooo.........",
    ".ddoooooodd...oo..",
    ".dddoooodddd..oo..",
    ".ddoKooKodd....oo.",
    ".ddokookodd....oo.",
    "..dollllodooooooo.",
    "...llnnllooooohoo.",
    "...lllllloooohhoo.",
    "....pplooooooooos.",
    "....llooooooooos..",
    "....llloooooooss..",
    "....oo.oo..oo.oo..",
    "....ll.ll..ll.ll..",
];

pub const DOG_LEGS: [Sprite; 2] = [
    &["...oo..oo..oo..oo.", "...ll..ll..ll..ll."],
    &[".....oooo...ooo...", ".....llll...lll..."],
];

pub const DOG_LIE: Sprite = &[
    "...oooooo.........",
    ".ddoooooodd.......",
    ".dddoooodddd......",
    ".ddoKooKodd.......",
    ".ddokookodooooo...",
    "..dollllooooohoooo",
    "...llnnllooohhoooo",
    "...lllllooooooooo.",
    "..llll.llooosss...",
];
