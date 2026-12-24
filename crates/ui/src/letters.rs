//! Letters: shaped and broken into lines by cosmic-text, inked once, and handed to the
//! card once. A text that has been set before is only looked up.
//!
//! Everything in here is reckoned in dots of the screen, so that letters stand sharp. What
//! goes in and comes out is in points.

use crate::TextLook;
use crate::faces::{self, Face};
use crate::marks;
use cosmic_text::{
    Attrs, Buffer, CacheKey, Ellipsize, EllipsizeHeightLimit, Family, FeatureTag, FontFeatures, FontSystem, LayoutGlyph,
    Metrics, Shaping, SwashCache, SwashContent, Wrap, fontdb,
};
use draw::{Letter, Rgba, Shape, Sheet};
use std::collections::BTreeMap;

/// How much room a text has.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Fit {
    /// One line, as long as it wants to be.
    Free,
    /// As many lines as it needs at this width.
    Wrap(f32),
    /// One line, cut off with an ellipsis.
    Cut(f32),
}

pub(crate) type SetKey = (u64, u32);

/// A text set in a look at a width.
pub(crate) struct Set {
    pub wide: f32,
    pub high: f32,
    /// Its longest word: it cannot be narrower.
    pub least: f32,
    pub lines: Vec<OneLine>,
    glyphs: Vec<Glyph>,
    inked: bool,
    used: u32,
}

/// Where a line begins, how long it is and where its letters stand, in points.
#[derive(Clone, Copy, Debug)]
pub(crate) struct OneLine { pub x: f32, pub wide: f32, pub base: f32 }

#[derive(Clone, Copy)]
struct Glyph {
    key: CacheKey,
    /// Dots from the top left of the text to the letter's own point.
    x: i32,
    y: i32,
    id: u32,
    /// Which letters of the text it stands for, and the ground it takes up along the line.
    start: u32,
    end: u32,
    left: f32,
    wide: f32,
}

/// A figure or a sign by itself.
#[derive(Clone)]
struct Single { glyph: LayoutGlyph, wide: f32, base: f32 }

/// How wide each letter is, in points at the usual size of text. Letters lean on one another
/// a little, so a sum of them is right to a point or two.
#[derive(Clone, Debug, Default)]
pub struct Ruler { wide: BTreeMap<(u8, char), f32> }

impl Ruler {
    const LETTERS: &str = " abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789.,:;'()%£+−-–/·²³°&…äöüåéèß";
    pub fn wide(&self, text: &str, look: TextLook) -> f32 {
        let of = |c: char| self.wide.get(&(look.index(), c)).or_else(|| self.wide.get(&(look.index(), 'n'))).copied().unwrap_or(look.size() * 0.55);
        text.chars().map(of).sum()
    }
    /// How high a line of it is.
    pub fn high(&self, look: TextLook) -> f32 { look.line() }
}

/// A blank, or a letter no face has.
const NO_LETTER: u32 = u32::MAX;
/// Texts not looked at for so many pictures are thrown away.
const FORGET_AFTER: u32 = 900;
/// What may stand in a number. These signs never lean on one another, so a number is put
/// together from single signs without asking anybody to shape it. While the years run,
/// nearly every new text is a number.
const FIGURES: &str = "0123456789.,%£+−-–/ kM";

pub(crate) struct Letters {
    fonts: FontSystem,
    ink: SwashCache,
    buffer: Buffer,
    face: Face,
    features: FontFeatures,
    /// Dots to a point of the window.
    dots: f32,
    /// How much larger than usual the player wants all text.
    times: f32,
    sets: BTreeMap<SetKey, Set>,
    singles: BTreeMap<(u8, char), Option<Single>>,
    ids: BTreeMap<CacheKey, u32>,
    /// For each letter on the card, how far left and above its point the picture begins.
    corners: Vec<[i32; 2]>,
    now: u32,
}

impl Letters {
    pub(crate) fn new() -> Letters {
        let own = faces::own_files();
        let carried = fontdb::Source::Binary(std::sync::Arc::new(faces::FREDOKA));
        let fonts = FontSystem::new_with_fonts(own.iter().cloned().map(fontdb::Source::File).chain([carried]));
        let face = faces::choose(&fonts, &own);
        let mut features = FontFeatures::new();
        // Figures of one height and one width, so that a column of them lines up and a
        // number that changes does not push its neighbours about.
        features.enable(FeatureTag::new(b"lnum")).enable(FeatureTag::new(b"tnum"));
        Letters {
            fonts,
            ink: SwashCache::new(),
            buffer: Buffer::new_empty(Metrics::new(14.0, 20.0)),
            face,
            features,
            dots: 1.0,
            times: 1.0,
            sets: BTreeMap::new(),
            singles: BTreeMap::new(),
            ids: BTreeMap::new(),
            corners: Vec::new(),
            now: 0,
        }
    }

    pub(crate) fn dots(&self) -> f32 { self.dots }

    pub(crate) fn ruler(&mut self) -> Ruler {
        let mut wide = BTreeMap::new();
        for look in [TextLook::Title, TextLook::Heading, TextLook::Body, TextLook::Small, TextLook::Faint, TextLook::Number, TextLook::OnLand, TextLook::OnWater] {
            // Between two others, because a blank at the end of a line has no width of its own.
            let around = self.shape("nn", look, Fit::Free).wide;
            for c in Ruler::LETTERS.chars() {
                let with = self.shape(&format!("n{c}n"), look, Fit::Free).wide;
                wide.insert((look.index(), c), (with - around) / self.times);
            }
        }
        Ruler { wide }
    }

    /// Another screen or another size of text: everything is set anew when it is next seen.
    pub(crate) fn sized(&mut self, dots: f32, times: f32) {
        if dots != self.dots || times != self.times {
            self.dots = dots;
            self.times = times;
            self.sets.clear();
            self.singles.clear();
        }
    }

    /// Forgets what is on the card, for a new card: every letter is handed over once more.
    pub(crate) fn again(&mut self) {
        self.sets.clear();
        self.ids.clear();
        self.corners.clear();
    }

    pub(crate) fn next_picture(&mut self) {
        self.now += 1;
        if self.now % 256 == 0 {
            let now = self.now;
            self.sets.retain(|_, s| now - s.used < FORGET_AFTER);
        }
    }

    /// Sets a text, or finds it as it was set before.
    pub(crate) fn set(&mut self, text: &str, look: TextLook, fit: Fit) -> SetKey {
        let mark = marks::mark(look.index() as u64 + 1, text);
        let free = (mark, 0);
        let wide = match self.sets.get_mut(&free) {
            Some(s) => { s.used = self.now; s.wide }
            None => {
                let s = self.put_together(text, look).unwrap_or_else(|| self.shape(text, look, Fit::Free));
                let wide = s.wide;
                self.sets.insert(free, s);
                wide
            }
        };
        let key = match fit {
            Fit::Free => return free,
            Fit::Wrap(w) | Fit::Cut(w) if wide <= w + 0.5 => return free,
            Fit::Wrap(w) => (mark, self.in_dots(w) * 2),
            Fit::Cut(w) => (mark, self.in_dots(w) * 2 + 1),
        };
        match self.sets.get_mut(&key) {
            Some(s) => s.used = self.now,
            None => {
                let s = self.shape(text, look, fit);
                self.sets.insert(key, s);
            }
        }
        key
    }

    pub(crate) fn of(&self, key: SetKey) -> &Set { &self.sets[&key] }

    /// How long a text is on one line.
    pub(crate) fn wide(&mut self, text: &str, look: TextLook) -> f32 {
        let key = self.set(text, look, Fit::Free);
        self.of(key).wide
    }

    fn in_dots(&self, points: f32) -> u32 { (points * self.dots).floor().max(1.0) as u32 }

    fn metrics(&self, look: TextLook) -> Metrics {
        let by = self.dots * self.times;
        Metrics::new((look.size() * self.face.grows * by).max(1.0), (look.line() * by).round().max(1.0))
    }

    fn shape(&mut self, text: &str, look: TextLook, fit: Fit) -> Set {
        let metrics = self.metrics(look);
        let (wide, wrap, cut) = match fit {
            Fit::Free => (None, Wrap::None, Ellipsize::None),
            Fit::Wrap(w) => (Some(self.in_dots(w) as f32), Wrap::WordOrGlyph, Ellipsize::None),
            Fit::Cut(w) => (Some(self.in_dots(w) as f32), Wrap::None, Ellipsize::End(EllipsizeHeightLimit::Lines(1))),
        };
        let family = self.face.name.as_deref().map_or(Family::SansSerif, Family::Name);
        let attrs = Attrs::new()
            .family(family)
            .weight(self.face.weight(look.weigh()))
            .font_features(self.features.clone());
        self.buffer.set_metrics_and_size(metrics, wide, None);
        self.buffer.set_wrap(wrap);
        self.buffer.set_ellipsize(cut);
        self.buffer.set_text(text, &attrs, Shaping::Advanced, None);
        self.buffer.shape_until_scroll(&mut self.fonts, false);

        let mut set = Set { wide: 0.0, high: 0.0, least: 0.0, lines: Vec::new(), glyphs: Vec::with_capacity(text.len()), inked: false, used: self.now };
        for run in self.buffer.layout_runs() {
            let base = run.line_y.round();
            for g in run.glyphs {
                let on = g.physical((0.0, base), 1.0);
                set.glyphs.push(Glyph {
                    key: on.cache_key, x: on.x, y: on.y, id: NO_LETTER,
                    start: g.start as u32, end: g.end as u32, left: g.x, wide: g.w,
                });
            }
            let x = run.glyphs.first().map_or(0.0, |g| g.x);
            set.lines.push(OneLine { x: x / self.dots, wide: run.line_w / self.dots, base: base / self.dots });
            set.wide = set.wide.max(run.line_w / self.dots);
            set.high += run.line_height / self.dots;
        }
        if set.lines.is_empty() {
            set.high = metrics.line_height / self.dots;
        }
        for line in &self.buffer.lines {
            let Some(shape) = line.shape_opt() else { continue };
            for word in shape.spans.iter().flat_map(|s| &s.words).filter(|w| !w.blank) {
                set.least = set.least.max(word.width(metrics.font_size) / self.dots);
            }
        }
        set
    }

    /// A number, set sign by sign.
    fn put_together(&mut self, text: &str, look: TextLook) -> Option<Set> {
        if text.is_empty() || !text.chars().all(|c| FIGURES.contains(c)) {
            return None;
        }
        let high = self.metrics(look).line_height;
        let mut glyphs = Vec::with_capacity(text.len());
        let (mut x, mut base) = (0.0f32, 0.0f32);
        for (at, c) in text.char_indices() {
            let single = self.single(c, look)?;
            let on = single.glyph.physical((x, single.base), 1.0);
            glyphs.push(Glyph {
                key: on.cache_key, x: on.x, y: on.y, id: NO_LETTER,
                start: at as u32, end: (at + c.len_utf8()) as u32, left: x, wide: single.wide,
            });
            x += single.wide;
            base = base.max(single.base);
        }
        let wide = x / self.dots;
        Some(Set {
            wide,
            high: high / self.dots,
            least: wide,
            lines: vec![OneLine { x: 0.0, wide, base: base / self.dots }],
            glyphs,
            inked: false,
            used: self.now,
        })
    }

    fn single(&mut self, c: char, look: TextLook) -> Option<Single> {
        let key = (look.index(), c);
        if let Some(known) = self.singles.get(&key) {
            return known.clone();
        }
        // Set between two figures, because a blank at the end of a line has no width of its own.
        let set = self.shape(&format!("0{c}0"), look, Fit::Free);
        let base = set.lines.first().map_or(0.0, |l| (l.base * self.dots).round());
        let made = self.buffer.layout_runs().next().and_then(|run| {
            let mine = run.glyphs.iter().position(|g| g.start == 1)?;
            let (mut glyph, next) = (run.glyphs[mine].clone(), run.glyphs.get(mine + 1)?);
            let wide = next.x - glyph.x;
            glyph.x = 0.0;
            // Three signs in, three glyphs out; anything else is not as simple as it looks.
            (run.glyphs.len() == 3).then_some(Single { glyph, wide, base })
        });
        self.singles.insert(key, made.clone());
        made
    }

    /// Puts a set text down with its top left corner here.
    pub(crate) fn draw(&mut self, key: SetKey, at: [f32; 2], colour: Rgba, sheet: &mut Sheet) {
        if self.sets.get(&key).is_some_and(|s| !s.inked) {
            if let Some(mut set) = self.sets.remove(&key) {
                for g in &mut set.glyphs {
                    g.id = self.letter(g.key, sheet);
                }
                set.inked = true;
                self.sets.insert(key, set);
            }
        }
        let Some(set) = self.sets.get(&key) else { return };
        // Whole dots, or every letter would be blurred.
        let (ox, oy) = ((at[0] * self.dots).round() as i32, (at[1] * self.dots).round() as i32);
        for g in set.glyphs.iter().filter(|g| g.id != NO_LETTER) {
            let corner = self.corners[g.id as usize];
            let x = (ox + g.x + corner[0]) as f32 / self.dots;
            let y = (oy + g.y - corner[1]) as f32 / self.dots;
            sheet.shapes.push(Shape::Letter { id: g.id, at: [x, y], colour });
        }
    }

    /// The number of a letter on the card. One not seen before is inked and goes along with
    /// this sheet.
    fn letter(&mut self, key: CacheKey, sheet: &mut Sheet) -> u32 {
        if let Some(&id) = self.ids.get(&key) {
            return id;
        }
        let image = self.ink.get_image_uncached(&mut self.fonts, key);
        let id = match image {
            Some(image) if image.placement.width > 0 && image.placement.height > 0 => {
                let dots = match image.content {
                    SwashContent::Mask => image.data,
                    // A coloured sign keeps its shape and takes the ink of the text.
                    SwashContent::Color => image.data.chunks_exact(4).map(|d| d[3]).collect(),
                    SwashContent::SubpixelMask => image.data.chunks_exact(4).map(|d| ((d[0] as u16 + d[1] as u16 + d[2] as u16) / 3) as u8).collect(),
                };
                let id = self.corners.len() as u32;
                self.corners.push([image.placement.left, image.placement.top]);
                sheet.new_letters.push(Letter { id, wide: image.placement.width, high: image.placement.height, dots });
                id
            }
            _ => NO_LETTER,
        };
        self.ids.insert(key, id);
        id
    }

    /// How far along the line a place in the text lies, for the stroke that shows where one
    /// is typing.
    pub(crate) fn along(&self, key: SetKey, byte: usize) -> f32 {
        let set = self.of(key);
        set.glyphs
            .iter()
            .find(|g| (g.start as usize) <= byte && byte < g.end as usize)
            .map(|g| g.left / self.dots)
            .unwrap_or_else(|| set.glyphs.iter().map(|g| g.left + g.wide).fold(0.0, f32::max) / self.dots)
    }

    /// The place in the text nearest to a point on the line.
    pub(crate) fn nearest(&self, key: SetKey, x: f32) -> usize {
        let x = x * self.dots;
        let set = self.of(key);
        set.glyphs
            .iter()
            .find(|g| x < g.left + g.wide / 2.0)
            .map(|g| g.start as usize)
            .unwrap_or_else(|| set.glyphs.iter().map(|g| g.end as usize).max().unwrap_or(0))
    }
}
