//! Sizes and inks: everything about the look that is a number stands here.

use crate::TextLook;
use draw::{Rect, Rgba};
use std::sync::atomic::{AtomicU8, Ordering};

/// Cream panels, brown and navy ink, one orange for what wants attention: the look of
/// the earlier version's screens, which Stella liked. The inks were read off the pictures
/// in the design folder. They are screen colours, not premultiplied.
///
/// There are two sets of papers and inks, one for the day and one for a dark room, and for
/// either a set of inks for eyes that see red and green alike. Which of them holds is a
/// setting of the program ([`Look::choose`]), and everything asks for its ink by what the ink
/// is for: `Look::brown()` is what is written with, also where that is pale on dark.
pub struct Look;

const fn ink(r: u8, g: u8, b: u8) -> Rgba { [r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, 1.0] }

struct Paper {
    cream: Rgba, sand: Rgba, tan: Rgba, tan_warm: Rgba, hair: Rgba, edge: Rgba, brown: Rgba, faint: Rgba,
    navy: Rgba, orange: Rgba, term: Rgba, place: Rgba, web: Rgba, gold: Rgba,
}

const DAY: Paper = Paper {
    cream: ink(251, 247, 235),
    sand: ink(246, 238, 219),
    tan: ink(240, 230, 207),
    tan_warm: ink(231, 215, 184),
    hair: ink(228, 220, 202),
    edge: ink(196, 182, 156),
    brown: ink(62, 54, 43),
    faint: ink(116, 102, 83),
    navy: ink(34, 61, 112),
    orange: ink(201, 96, 42),
    term: ink(45, 88, 148),
    place: ink(146, 78, 36),
    web: ink(122, 62, 116),
    gold: ink(206, 176, 98),
};
/// The same warm papers with the light turned down. What is chosen is pale here, because the
/// words on it are written in the colour of the panel.
const DARK: Paper = Paper {
    cream: ink(38, 36, 34),
    sand: ink(48, 45, 41),
    tan: ink(62, 58, 52),
    tan_warm: ink(82, 76, 66),
    hair: ink(68, 63, 56),
    edge: ink(116, 107, 92),
    brown: ink(238, 230, 214),
    faint: ink(180, 169, 149),
    navy: ink(146, 180, 232),
    orange: ink(238, 146, 88),
    term: ink(146, 184, 236),
    place: ink(230, 168, 118),
    web: ink(214, 158, 208),
    gold: ink(206, 176, 98),
};

/// Rising and falling, and soft inks for parts of a whole and for lines beside one another. The
/// soft ones differ in lightness as well as in hue, and nothing is told by them alone.
struct Kinds { rises: Rgba, falls: Rgba, kinds: [Rgba; 8] }

const USUAL: [Kinds; 2] = [
    Kinds {
        rises: ink(46, 95, 150),
        falls: ink(172, 60, 44),
        kinds: [ink(34, 61, 112), ink(161, 121, 86), ink(91, 147, 115), ink(141, 110, 161), ink(168, 88, 62), ink(206, 176, 98), ink(98, 148, 178), ink(112, 104, 85)],
    },
    Kinds {
        rises: ink(132, 178, 232),
        falls: ink(238, 134, 112),
        kinds: [ink(134, 168, 224), ink(204, 164, 126), ink(130, 192, 154), ink(188, 158, 210), ink(222, 138, 108), ink(224, 196, 120), ink(140, 194, 224), ink(170, 160, 138)],
    },
];
/// For eyes that see red and green alike: no green that could be a red, and every ink in a
/// lightness of its own. After the eight that Okabe and Ito chose for this in 2002.
const APART: [Kinds; 2] = [
    Kinds {
        rises: ink(0, 84, 166),
        falls: ink(204, 78, 0),
        kinds: [ink(16, 44, 92), ink(230, 159, 0), ink(86, 180, 233), ink(0, 132, 100), ink(194, 82, 0), ink(196, 116, 160), ink(0, 104, 172), ink(98, 96, 92)],
    },
    Kinds {
        rises: ink(98, 184, 240),
        falls: ink(244, 146, 60),
        kinds: [ink(186, 208, 240), ink(236, 170, 30), ink(86, 180, 233), ink(60, 176, 140), ink(228, 116, 30), ink(222, 150, 188), ink(70, 146, 210), ink(168, 164, 156)],
    },
];

/// Which of them the program is set to: the lowest bit for dark papers, the next for inks that
/// are told apart without red and green.
static SET: AtomicU8 = AtomicU8::new(0);

fn paper() -> &'static Paper { if Look::is_dark() { &DARK } else { &DAY } }
fn kinds() -> &'static Kinds {
    let set = SET.load(Ordering::Relaxed);
    let all = if set & 2 == 0 { &USUAL } else { &APART };
    &all[usize::from(set & 1)]
}

impl Look {
    /// Sets the papers and inks of the whole program.
    pub fn choose(dark: bool, apart: bool) { SET.store(u8::from(dark) | u8::from(apart) << 1, Ordering::Relaxed); }
    pub fn is_dark() -> bool { SET.load(Ordering::Relaxed) & 1 != 0 }

    /// A panel, and the paler ground of a box that lies in a panel.
    pub fn cream() -> Rgba { paper().cream }
    pub fn sand() -> Rgba { paper().sand }
    /// A button at rest, and one under the pointer.
    pub fn tan() -> Rgba { paper().tan }
    pub fn tan_warm() -> Rgba { paper().tan_warm }
    /// Hairlines, and the edge of a box that is typed in.
    pub fn hair() -> Rgba { paper().hair }
    /// Behind every other row, so that the eye finds the number that belongs to a name.
    pub fn stripe() -> Rgba { blend(Self::cream(), Self::tan(), 0.45) }
    /// Behind what is out of the ordinary.
    pub fn warning() -> Rgba { blend(Self::cream(), Self::falls(), 0.16) }
    pub fn edge() -> Rgba { paper().edge }
    /// The brown everything is written in, and the paler one for what matters less. The
    /// paler one still stands out five to one from its paper.
    pub fn brown() -> Rgba { paper().brown }
    pub fn faint() -> Rgba { paper().faint }
    /// What is chosen, pressed or on.
    pub fn navy() -> Rgba { paper().navy }
    /// The one colour that calls: a warning, an edit, what is within reach.
    pub fn orange() -> Rgba { paper().orange }
    /// Rising is blue and falling is red, on every map and graph.
    pub fn rises() -> Rgba { kinds().rises }
    pub fn falls() -> Rgba { kinds().falls }
    /// The three kinds of link: a term, a thing in the region, a page of Wikipedia.
    pub fn term() -> Rgba { paper().term }
    pub fn place() -> Rgba { paper().place }
    pub fn web() -> Rgba { paper().web }
    pub fn gold() -> Rgba { paper().gold }

    /// How round corners are, in points: a panel, a button, a small thing.
    pub const ROUND: f32 = 10.0;
    pub const ROUND_BUTTON: f32 = 7.0;
    pub const ROUND_SMALL: f32 = 3.0;
    pub const SHADOW: f32 = 10.0;

    /// The colour for the n-th thing of several, over and over.
    pub fn kind(n: usize) -> Rgba { kinds().kinds[n % Self::KINDS_THERE_ARE] }
    pub const KINDS_THERE_ARE: usize = 8;
}

pub(crate) fn with_alpha(c: Rgba, alpha: f32) -> Rgba { [c[0], c[1], c[2], c[3] * alpha] }

/// Between two inks: 0 is the first.
pub(crate) fn blend(a: Rgba, b: Rgba, t: f32) -> Rgba {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Weigh { Text, Head }

impl TextLook {
    pub(crate) const fn index(self) -> u8 { self as u8 }
    /// In points, before the player's own text size.
    pub(crate) const fn size(self) -> f32 {
        match self {
            TextLook::Title => 21.0,
            TextLook::Heading => 15.5,
            TextLook::Body | TextLook::Number | TextLook::Good | TextLook::Bad => 13.5,
            TextLook::Small | TextLook::Faint => 11.5,
            TextLook::OnLand | TextLook::OnWater => 13.0,
        }
    }
    pub(crate) const fn line(self) -> f32 {
        match self {
            TextLook::Title => 28.0,
            TextLook::Heading => 21.0,
            TextLook::Body | TextLook::Number | TextLook::Good | TextLook::Bad => 19.0,
            TextLook::Small | TextLook::Faint => 16.0,
            TextLook::OnLand | TextLook::OnWater => 18.0,
        }
    }
    pub(crate) const fn weigh(self) -> Weigh {
        match self {
            TextLook::Title | TextLook::Heading | TextLook::OnLand | TextLook::OnWater => Weigh::Head,
            _ => Weigh::Text,
        }
    }
    pub(crate) fn ink(self) -> Rgba {
        match self {
            TextLook::Faint => Look::faint(),
            TextLook::Good => Look::rises(),
            TextLook::Bad => Look::falls(),
            TextLook::OnLand => [1.0, 0.97, 0.86, 1.0],
            TextLook::OnWater => [0.86, 0.95, 1.0, 1.0],
            _ => Look::brown(),
        }
    }
    /// What lies round letters that have no paper, so that they can be read over snow and over
    /// woods alike. The same in both themes: the land is no darker for a dark page.
    pub(crate) fn halo(self) -> Option<Rgba> {
        match self {
            TextLook::OnLand => Some([0.18, 0.13, 0.07, 0.42]),
            TextLook::OnWater => Some([0.05, 0.14, 0.26, 0.46]),
            _ => None,
        }
    }
}

// ---------------------------------------------------------------- boxes on the sheet

pub(crate) const fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect { Rect { x, y, w, h } }

/// What two boxes share. Nothing wide or high when they do not meet.
pub(crate) fn shared(a: Rect, b: Rect) -> Rect {
    let x = a.x.max(b.x);
    let y = a.y.max(b.y);
    rect(x, y, ((a.x + a.w).min(b.x + b.w) - x).max(0.0), ((a.y + a.h).min(b.y + b.h) - y).max(0.0))
}

/// Larger by so much on every side; smaller if it is below nought.
pub(crate) fn grown(a: Rect, by: f32) -> Rect {
    rect(a.x - by, a.y - by, (a.w + 2.0 * by).max(0.0), (a.h + 2.0 * by).max(0.0))
}

/// The smallest box round both.
pub(crate) fn around(a: Rect, b: Rect) -> Rect {
    let x = a.x.min(b.x);
    let y = a.y.min(b.y);
    rect(x, y, (a.x + a.w).max(b.x + b.w) - x, (a.y + a.h).max(b.y + b.h) - y)
}
