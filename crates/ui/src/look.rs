//! Sizes and inks: everything about the look that is a number stands here.

use crate::TextLook;
use draw::{Rect, Rgba};

/// Cream panels, brown and navy ink, one orange for what wants attention: the look of
/// the earlier version's screens, which Stella liked. The inks were read off the pictures
/// in the design folder. They are screen colours, not premultiplied.
pub struct Look;

const fn ink(r: u8, g: u8, b: u8) -> Rgba { [r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, 1.0] }

impl Look {
    /// A panel, and the paler ground of a box that lies in a panel.
    pub const CREAM: Rgba = ink(251, 247, 235);
    pub const SAND: Rgba = ink(246, 238, 219);
    /// A button at rest, and one under the pointer.
    pub const TAN: Rgba = ink(240, 230, 207);
    pub const TAN_WARM: Rgba = ink(231, 215, 184);
    /// Hairlines, and the edge of a box that is typed in.
    pub const HAIR: Rgba = ink(228, 220, 202);
    pub const EDGE: Rgba = ink(196, 182, 156);
    /// The brown everything is written in, and the paler one for what matters less. The
    /// paler one still stands out five to one from the cream.
    pub const BROWN: Rgba = ink(62, 54, 43);
    pub const FAINT: Rgba = ink(116, 102, 83);
    /// What is chosen, pressed or on.
    pub const NAVY: Rgba = ink(34, 61, 112);
    /// The one colour that calls: a warning, an edit, what is within reach.
    pub const ORANGE: Rgba = ink(201, 96, 42);
    /// Rising is blue and falling is red, on every map and graph.
    pub const RISES: Rgba = ink(46, 95, 150);
    pub const FALLS: Rgba = ink(172, 60, 44);
    /// The three kinds of link: a term, a thing in the region, a page of Wikipedia.
    pub const TERM: Rgba = ink(45, 88, 148);
    pub const PLACE: Rgba = ink(146, 78, 36);
    pub const WEB: Rgba = ink(122, 62, 116);
    pub const GOLD: Rgba = ink(206, 176, 98);

    /// Soft inks for parts of a whole and for lines beside one another. They differ in
    /// lightness as well as in hue, and nothing is told by them alone.
    pub const KINDS: [Rgba; 8] = [
        ink(34, 61, 112),
        ink(161, 121, 86),
        ink(91, 147, 115),
        ink(141, 110, 161),
        ink(168, 88, 62),
        ink(206, 176, 98),
        ink(98, 148, 178),
        ink(112, 104, 85),
    ];

    /// How round corners are, in points: a panel, a button, a small thing.
    pub const ROUND: f32 = 10.0;
    pub const ROUND_BUTTON: f32 = 7.0;
    pub const ROUND_SMALL: f32 = 3.0;
    pub const SHADOW: f32 = 10.0;

    /// The colour for the n-th thing of several, over and over.
    pub const fn kind(n: usize) -> Rgba { Self::KINDS[n % Self::KINDS.len()] }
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
        }
    }
    pub(crate) const fn line(self) -> f32 {
        match self {
            TextLook::Title => 28.0,
            TextLook::Heading => 21.0,
            TextLook::Body | TextLook::Number | TextLook::Good | TextLook::Bad => 19.0,
            TextLook::Small | TextLook::Faint => 16.0,
        }
    }
    pub(crate) const fn weigh(self) -> Weigh {
        match self {
            TextLook::Title | TextLook::Heading => Weigh::Head,
            _ => Weigh::Text,
        }
    }
    pub(crate) const fn ink(self) -> Rgba {
        match self {
            TextLook::Faint => Look::FAINT,
            TextLook::Good => Look::RISES,
            TextLook::Bad => Look::FALLS,
            _ => Look::BROWN,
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
