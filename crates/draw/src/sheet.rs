//! The flat sheet over the picture on which `ui` draws: boxes, lines, letters, pictures.

use std::sync::Arc;

/// Points from the top left of the window.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect { pub x: f32, pub y: f32, pub w: f32, pub h: f32 }
impl Rect {
    pub fn holds(&self, p: [f32; 2]) -> bool { p[0] >= self.x && p[0] < self.x + self.w && p[1] >= self.y && p[1] < self.y + self.h }
}

/// Red, green, blue and how solid, 0 to 1, as they are written on a page (sRGB).
pub type Rgba = [f32; 4];

/// The dots of a small picture are handed over like those of a letter, in
/// [`Sheet::new_letters`], under this number and its own together: `ICON | id`. It is one ink,
/// and takes its colour from its tint. Until it comes a quiet square stands in its place.
pub const ICON: u32 = 1 << 31;

#[derive(Clone, Debug, Default)]
pub struct Sheet {
    pub shapes: Vec<Shape>,
    /// Letters seen for the first time, to be put on the card.
    pub new_letters: Vec<Letter>,
    /// Pictures in many colours seen for the first time, or changed since.
    pub new_pictures: Vec<Picture>,
    /// Points to dots of the screen.
    pub scale: f32,
}

#[derive(Clone, Debug)]
pub enum Shape {
    Box { at: Rect, fill: Rgba, round: f32, edge: Option<(f32, Rgba)>, shadow: f32 },
    /// A line of joined points; dashed if `dash` is above nought.
    Line { points: Vec<[f32; 2]>, wide: f32, colour: Rgba, dash: f32 },
    /// The space between two lines of points, for shares and shades.
    Band { upper: Vec<[f32; 2]>, lower: Vec<[f32; 2]>, fill: Rgba },
    /// A disc, or the slice of one: `from` and `to` are shares of the whole round, begun at
    /// the top and going with the clock. 0 to 1 is all of it.
    Disc { at: [f32; 2], across: f32, fill: Rgba, edge: Option<(f32, Rgba)>, from: f32, to: f32 },
    /// Its top left corner. Letters stand on whole dots and are as large as their own dots.
    Letter { id: u32, at: [f32; 2], colour: Rgba },
    /// A small picture, by its place among the icons.
    Icon { id: u32, at: Rect, tint: Rgba },
    /// One of [`Sheet::new_pictures`], this one's or an earlier sheet's, with round corners. It
    /// fills the box, and what is too long or too high for it is left out at both sides alike.
    Picture { id: u32, at: Rect, round: f32 },
    /// Everything until the matching `Unclip` is cut off at this box.
    Clip(Rect),
    Unclip,
}

/// A picture in many colours: a kept game as it was left, a planet, what a setting does.
#[derive(Clone, Debug)]
pub struct Picture { pub id: u32, pub wide: u32, pub high: u32, /** Red, green and blue of each dot. */ pub dots: Arc<Vec<u8>> }

impl Picture {
    /// A piece of it as a picture of its own.
    pub fn part(&self, id: u32, from: [u32; 2], size: [u32; 2]) -> Picture {
        let mut dots = Vec::with_capacity((size[0] * size[1] * 3) as usize);
        for y in from[1]..(from[1] + size[1]).min(self.high) {
            let at = |x: u32| ((y * self.wide + x.min(self.wide)) * 3) as usize;
            dots.extend_from_slice(&self.dots[at(from[0])..at(from[0] + size[0])]);
        }
        dots.resize((size[0] * size[1] * 3) as usize, 0);
        Picture { id, wide: size[0], high: size[1], dots: Arc::new(dots) }
    }
}

#[derive(Clone, Debug)]
pub struct Letter { pub id: u32, pub wide: u32, pub high: u32, /** One byte a dot: how much ink. */ pub dots: Vec<u8> }
