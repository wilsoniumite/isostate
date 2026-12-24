//! Tooltips, and tooltips inside tooltips.
//!
//! The pointer rests on a word, and after a moment its tooltip opens. While the pointer
//! stays, a small ring fills; when it is full the tooltip is locked. Then the pointer can
//! go into it, and a word inside opens the next. Leaving them all closes them, a breath
//! later, so that a hand that slips off an edge has time to come back. Escape closes all.

use crate::form::{Across, Form, Laid};
use crate::graph::Graph;
use crate::hand::{Does, bridge, top};
use crate::inside::{Inside, Show};
use crate::look::{Look, grown, rect, with_alpha};
use crate::make::peel;
use crate::marks::mix;
use crate::words::{Named, Words};
use crate::{El, TextLook, Tip};
use draw::Rect;

/// Design page 18 leaves these open. The first is long enough that crossing a page with the
/// mouse opens nothing, and short enough that nobody who stops has to wait. The second is
/// about as long as it takes to read the term and its value. All in seconds.
const REST: f64 = 0.35;
const LOCK: f32 = 0.9;
/// How long everything stays after the pointer has left.
const GRACE: f64 = 0.3;
/// Whoever has just read one tooltip, or is inside one, is reading: the next comes sooner.
const REST_WHILE_READING: f64 = 0.12;

const WIDE: f32 = 330.0;

pub(crate) struct OpenTip {
    /// The mark of the word it belongs to.
    pub id: u64,
    pub tip: Tip,
    pub laid: Option<Laid>,
    /// The word, as it stood when the tooltip opened. The tooltip keeps its place by it.
    from: Rect,
    at: Rect,
    /// How far the ring is full. Locked at 1.
    ring: f32,
    left: Option<f64>,
    above: Option<bool>,
}

impl Inside {
    /// Lets rings fill, closes what has been left, and says which word's tooltip is wanted
    /// now.
    pub(crate) fn watch_tips(&mut self, seconds: f32) -> Option<u64> {
        let quiet = self.hand.held.is_none() && !self.hand.maps && self.memory.dropped.is_none();
        let p = self.hand.at;
        let word = p.filter(|_| quiet).and_then(|p| top(&self.zones, p, |z| z.tells));

        let mut keep = self.tips.len();
        let mut inner_held = false;
        for n in (0..self.tips.len()).rev() {
            let clock = self.clock;
            let t = &mut self.tips[n];
            let locked = t.ring >= 1.0;
            let on_word = word.is_some_and(|w| w.id == t.id);
            let near = |r: Rect, by: f32| p.is_some_and(|p| grown(r, by).holds(p));
            let on_tip = locked && (near(t.at, 6.0) || near(t.from, 3.0) || near(bridge(t.from, t.at), 0.0));
            let held = inner_held || on_word || on_tip;
            if held {
                t.left = None;
                t.ring = (t.ring + seconds / LOCK).min(1.0);
            } else if locked {
                let since = *t.left.get_or_insert(clock);
                if clock - since > GRACE {
                    keep = n;
                }
            } else {
                keep = n;
            }
            inner_held = held;
        }
        self.close_from(keep);

        let wanted = word.filter(|w| w.level <= self.tips.len() && !self.tips.iter().any(|t| t.id == w.id));
        let Some(w) = wanted else {
            self.rest = None;
            return None;
        };
        let since = match self.rest {
            Some((id, since)) if id == w.id => since,
            _ => {
                self.rest = Some((w.id, self.clock));
                self.clock
            }
        };
        let reading = w.level > 0 || self.clock - self.closed < 0.5;
        (self.clock - since >= if reading { REST_WHILE_READING } else { REST }).then_some(w.id)
    }

    /// Opens the tooltip that was wanted, now that its word has been met on the page, and lets
    /// those that are open say what their words say by now. True while something is still
    /// about to happen.
    pub(crate) fn open_tip(&mut self, asked: Option<u64>, found: Vec<(u64, Tip, Rect)>) -> bool {
        let mut opened = false;
        for (id, tip, at) in found {
            if let Some(t) = self.tips.iter_mut().find(|t| t.id == id) {
                t.tip = tip;
            } else if asked == Some(id) && !opened {
                let level = self.zones.iter().rev().find(|z| z.id == id).map_or(0, |z| z.level);
                if level > self.tips.len() {
                    continue;
                }
                self.close_from(level);
                self.tips.push(OpenTip { id, tip, laid: None, from: at, at, ring: 0.0, left: None, above: None });
                self.rest = None;
                opened = true;
            }
        }
        opened || self.rest.is_some() || self.tips.iter().any(|t| t.ring < 1.0 || t.left.is_some())
    }

    pub(crate) fn close_tips(&mut self) {
        self.close_from(0);
        self.rest = None;
    }

    fn close_from(&mut self, n: usize) {
        if n >= self.tips.len() {
            return;
        }
        for t in self.tips.split_off(n) {
            if let Some(laid) = t.laid {
                self.layouts.forget(laid);
            }
        }
        self.closed = self.clock;
    }
}

impl<Act: Clone> Show<'_, Act> {
    pub(crate) fn draw_tips(&mut self, tips: &mut [OpenTip], tell: &mut dyn FnMut(&Tip) -> El<Act>) {
        let z = self.z;
        for (n, t) in tips.iter_mut().enumerate() {
            let told = tell(&t.tip);
            // The paper is ours, whether or not the page brings a panel of its own.
            let inner = match peel(&told).0 {
                El::Panel { kid, .. } => &**kid,
                _ => &told,
            };
            let form = Form {
                wide: Some((WIDE * z).min(self.window[0] - 8.0)),
                pad: [13.0 * z, 10.0 * z, 13.0 * z, 11.0 * z],
                across: Across::Start,
                ..Form::default()
            };
            let (laid, [wide, high]) = self.alone(inner, t.laid.take(), form);

            let gap = 6.0 * z;
            let below = t.from.y + t.from.h + gap;
            let over = t.from.y - gap - high;
            // It opens below its word, or above where there is more room, and then stays there.
            let above = *t.above.get_or_insert(below + high > self.window[1] - 4.0 && t.from.y > self.window[1] - below);
            let y = if above { over } else { below };
            let y = y.min(self.window[1] - high - 4.0).max(4.0);
            let x = (t.from.x - 10.0 * z).min(self.window[0] - wide - 4.0).max(4.0);
            t.at = rect(x, y, wide, high);

            let (level, depth) = (std::mem::replace(&mut self.level, n + 1), std::mem::replace(&mut self.depth, 1));
            self.pen.raised(t.at, Look::cream(), Look::ROUND * z, Look::SHADOW * 1.4 * z);
            self.pen.frame(t.at, with_alpha(Look::cream(), 0.0), Look::ROUND * z, self.pen.hair(), Look::edge());
            self.zone(mix(t.id, 0x71), t.at, Does::Stops, None);
            self.pen.on_paper(t.at, n + 1);
            self.ring(t.ring, [x + wide - 9.0 * z, y + 9.0 * z]);
            self.kids(std::slice::from_ref(inner), &laid, [x, y], mix(t.id, 0x72));
            self.level = level;
            self.depth = depth;
            t.laid = Some(laid);
        }
    }

    /// The ring in the corner: how long until the tooltip stays. A dot when it does.
    fn ring(&mut self, full: f32, middle: [f32; 2]) {
        let z = self.z;
        if full < 1.0 {
            self.pen.circle(middle, 9.0 * z, 1.6 * z, Look::hair());
            self.pen.arc(middle, 7.4 * z, full, 1.6 * z, Look::orange());
        } else {
            self.pen.disc(middle, 4.0 * z, Look::edge());
        }
    }
}

/// A tooltip in the one order they all have: the term, its value here and now, its line over
/// the years, the parts it is made of, one to three sentences, links. For `tell`, which has
/// only to find the line and the links.
pub fn tip_page<Act: Clone>(tip: &Tip, words: &Words, named: &dyn Named, line: Option<Graph>, links: Vec<El<Act>>) -> El<Act> {
    let text = |text: String, look: TextLook| El::Text { text, look };
    let mut kids = vec![text(words.get(&tip.term.0).to_string(), TextLook::Heading)];
    if let Some(value) = &tip.value {
        kids.push(text(words.say(value, named), TextLook::Body));
    }
    if let Some(mut graph) = line {
        graph.small = true;
        kids.push(El::Graph { graph, high: 84.0, pick: None });
    }
    if !tip.parts.is_empty() {
        let shares = tip.parts.iter().enumerate().map(|(n, p)| (p.1 as f32, Look::kind(n), None)).collect();
        kids.push(El::Bar { parts: shares, high: 8.0 });
        for (n, (term, value, unit)) in tip.parts.iter().enumerate() {
            let mark = El::Bar { parts: vec![(1.0, Look::kind(n), None)], high: 9.0 };
            kids.push(El::Row {
                gap: 6.0,
                kids: vec![
                    El::Sized { wide: Some(9.0), high: Some(9.0), kid: Box::new(mark) },
                    text(words.get(&term.0).to_string(), TextLook::Small),
                    El::Fill(Box::new(El::Nothing)),
                    text(words.number(*value, *unit), TextLook::Number),
                ],
            });
        }
    }
    for (term, said) in &tip.about {
        // A sentence about the term itself stands alone; one about something else says about
        // what.
        if *term != tip.term && !term.0.is_empty() {
            kids.push(text(words.get(&term.0).to_string(), TextLook::Faint));
        }
        kids.push(text(words.say(said, named), TextLook::Small));
    }
    if !links.is_empty() {
        kids.push(El::Row { gap: 12.0, kids: links });
    }
    El::Column { gap: 6.0, kids }
}
