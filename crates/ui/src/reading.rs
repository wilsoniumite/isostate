//! What a picture says, read back in words: for the command that looks at screens without
//! a person. It can ask where something is written and put the pointer there, and it can
//! find what a picture does wrong that needs no eye to see: a word cut short, two texts in
//! one another's way, a key where a word should be.
//!
//! Nothing is noted unless somebody asks for it, so a player pays nothing.

use crate::look::shared;
use crate::{TextLook, Ui};
use draw::Rect;

/// A text of the last picture.
#[derive(Clone, Debug)]
pub struct Written {
    pub text: String,
    pub look: TextLook,
    /// Where it stands, and what of that can be seen.
    pub at: Rect,
    pub seen: Rect,
    /// How long it would have been on one line.
    pub wants: f32,
    /// It ends in an ellipsis.
    pub cut: bool,
    /// A word of it was too long for its room and was broken in two.
    pub broken: bool,
    /// The place it stands in, counted through the picture, and the ground of that place.
    pub place: usize,
    pub paper: Rect,
    /// 0 for the page, 1 for the first tooltip, 2 for one opened from inside it.
    pub level: usize,
}

/// Something wrong with a picture, in words for whoever builds the screens.
#[derive(Clone, Debug, PartialEq)]
pub struct Wrong { pub what: &'static str, pub text: String, pub at: Rect }

impl Ui {
    /// From now on every text that is drawn is noted as well.
    pub fn note(&mut self, on: bool) { self.inside.noted = on.then(Vec::new); }
    /// Every text of the last picture, in the order in which they were drawn.
    pub fn written(&self) -> &[Written] { self.inside.noted.as_deref().unwrap_or(&[]) }

    /// The middle of the topmost text that says this: first one that says nothing else, then
    /// one that begins with it, then one that holds it. `nth` counts from nought.
    pub fn find_text(&self, text: &str, nth: usize) -> Option<[f32; 2]> {
        let low = text.to_lowercase();
        let is: [&dyn Fn(&str) -> bool; 3] = [&|t| t == low, &|t| t.starts_with(&low), &|t| t.contains(&low)];
        let seen = |w: &&Written| w.seen.w > 1.0 && w.seen.h > 1.0;
        is.iter().find_map(|is| {
            let mut all: Vec<&Written> = self.written().iter().filter(seen).filter(|w| is(&w.text.to_lowercase())).collect();
            // What lies on top was drawn last, and is what a person would mean.
            all.sort_by_key(|w| std::cmp::Reverse(w.level));
            all.get(nth).map(|w| [w.seen.x + w.seen.w.min(60.0) / 2.0, w.seen.y + w.seen.h / 2.0])
        })
    }

    pub fn faults(&self) -> Vec<Wrong> {
        let all = self.written();
        let window = self.inside.window;
        let mut out = Vec::new();
        let mut wrong = |what, w: &Written| out.push(Wrong { what, text: w.text.clone(), at: w.at });
        for w in all {
            if w.cut { wrong("cut short", w); }
            if w.broken { wrong("a word broken in two", w); }
            if is_key(&w.text) { wrong("a key and no word", w); }
            // A word by itself, for Rainford has an "inf" in it.
            let says = |x: &str| w.text.split(|c: char| !c.is_alphanumeric()).any(|word| word == x);
            if ["{0}", "{1}", "{2}", "Some("].iter().any(|x| w.text.contains(x)) || ["NaN", "inf", "None"].iter().any(|x| says(x)) { wrong("not a thing to say", w); }
            let p = w.paper;
            let on_paper = p.w > 0.0 && p.h > 0.0;
            if on_paper && (w.at.x < p.x - 2.0 || w.at.x + w.at.w > p.x + p.w + 2.0) { wrong("wider than its panel", w); }
            if w.seen.w > 1.0 && w.seen.h > 1.0 && (w.at.x < -1.0 || w.at.x + w.at.w > window[0] + 1.0 || w.at.y + w.at.h > window[1] + 1.0) && w.look != TextLook::Title { wrong("over the edge of the window", w); }
        }
        for (n, a) in all.iter().enumerate() {
            for b in &all[n + 1..] {
                if a.level != b.level || a.place != b.place { continue; }
                let both = shared(a.seen, b.seen);
                if both.w > 3.0 && both.h > 5.0 {
                    out.push(Wrong { what: "two texts on one another", text: format!("{} | {}", a.text, b.text), at: both });
                }
            }
        }
        out
    }
}

/// "works.closed.no_buyers": small letters with points between them and no blank.
fn is_key(text: &str) -> bool {
    let parts: Vec<&str> = text.split('.').collect();
    parts.len() > 1 && parts.iter().all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_lowercase() || c == '_' || c.is_ascii_digit()) && p.chars().any(|c| c.is_ascii_lowercase()))
}
