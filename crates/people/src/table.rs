//! What a group of people has had of each good, year by year, so that its card can say what they went over to when
//! something grew dear.
//!
//! Everything that is eaten, burnt, worn or enjoyed is noted by the head: what they took out of the house in their week, and
//! what is gone on the day on which it is bought, such as milk and an evening of music. Three years are kept, the one that
//! goes on and two that are over, with what each good cost in the town meanwhile. What stands in a house for years is
//! left out, since nobody gives up a chair because chairs grow dear.
//!
//! Nothing here is decided by it. The town's own turn from one good to another is in the record
//! (`record::GaveUp`); this says who turned.

use crate::group::Group;
use crate::town::{Ctx, Town};
use base::*;
use board::{Block, Fact, Value};
use serde::{Deserialize, Serialize};

/// This year so far, the last one and the one before.
const YEARS: usize = 3;

/// Measures a head of one good in each year; and the sum of what it cost in so many weeks of it. One that was first had in
/// spring has no price of the winter before.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
struct Had { good: GoodId, much: [f32; YEARS], cost: [f32; YEARS], weeks: [u8; YEARS] }

impl Had {
    fn new(good: GoodId) -> Had { Had { good, much: [0.0; YEARS], cost: [0.0; YEARS], weeks: [0; YEARS] } }
    /// What it cost in the mean of a year. Nought where nobody sold any.
    fn price(&self, year: usize) -> f32 { if self.weeks[year] > 0 { self.cost[year] / f32::from(self.weeks[year]) } else { 0.0 } }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct Table {
    /// By good.
    had: Vec<Had>,
    /// Years that are over, up to two.
    over: u8,
    /// The day on which the year that goes on began.
    since: Day,
}

impl Table {
    pub fn new(since: Day) -> Table { Table { since, ..Table::default() } }

    /// So much a head was had of a good today.
    pub fn takes(&mut self, good: GoodId, a_head: f64) {
        if a_head <= 0.0 { return; }
        let at = self.had.binary_search_by_key(&good, |h| h.good).unwrap_or_else(|at| { self.had.insert(at, Had::new(good)); at });
        self.had[at].much[0] += a_head as f32;
    }

    /// Once a week: what everything on the list costs these days; and when a year is over, it is put away.
    pub fn week(&mut self, day: Day, price: impl Fn(GoodId) -> Option<f64>) {
        if day - self.since >= calendar::DAYS_IN_YEAR {
            self.since = day;
            self.had.retain(|h| h.much[0] + h.much[1] > 0.0);
            for h in &mut self.had {
                h.much = [0.0, h.much[0], h.much[1]];
                h.cost = [0.0, h.cost[0], h.cost[1]];
                h.weeks = [0, h.weeks[0], h.weeks[1]];
            }
            self.over = (self.over + 1).min(2);
        }
        for h in &mut self.had {
            // In a week in which nobody sells it it has no price.
            let Some(p) = price(h.good) else { continue };
            h.cost[0] += p as f32;
            h.weeks[0] = h.weeks[0].saturating_add(1);
        }
    }

    /// Two groups become one, of which the other is this part. What a thing cost here they knew who were here, and how many years are told.
    pub fn joins(&mut self, other: &Table, part: f32) {
        for o in &other.had { if let Err(at) = self.had.binary_search_by_key(&o.good, |h| h.good) { self.had.insert(at, Had { much: [0.0; YEARS], ..*o }); } }
        for h in &mut self.had {
            let theirs = other.had.binary_search_by_key(&h.good, |o| o.good).map_or([0.0; YEARS], |at| other.had[at].much);
            for (mine, theirs) in h.much.iter_mut().zip(theirs) { *mine += (theirs - *mine) * part; }
        }
    }

    /// Of a good: measures a head and its mean price in the year before the last one and in the last.
    fn two(&self, good: GoodId) -> Option<([f32; 2], [f32; 2])> {
        let h = &self.had[self.had.binary_search_by_key(&good, |h| h.good).ok()?];
        Some(([h.much[2], h.much[1]], [h.price(2), h.price(1)]))
    }
}

impl Table {
    /// Pounds a head for everything that it had in the year before the last, and what the same would have cost in the last.
    fn all(&self) -> [f32; 2] {
        let both = self.had.iter().filter(|h| h.price(2) > 0.0 && h.price(1) > 0.0);
        both.fold([0.0; 2], |s, h| [s[0] + h.much[2] * h.price(2), s[1] + h.much[2] * h.price(1)])
    }
}

/// So much of what met one want has to have gone with a good, and it has to have grown so many times as dear, also beside all that
/// they have. When every price rises by a quarter nobody goes from one good to another for it.
const LOST: f32 = 0.05;
const DEARER: f32 = 1.15;
/// And of all that they spend at least so much has to be in it: a letter in ten years is nobody's sacrifice.
const PART: f32 = 0.002;

/// What this group had less of in its last year because it had grown dear, beside the year before, and what it had more of
/// for the same want: for the card.
pub(crate) fn turned(ctx: &Ctx, town: &Town, g: &Group) -> Vec<Block> {
    let t = &g.means.table;
    // Two whole years, or nobody can say that anything has changed.
    if t.over < 2 { return Vec::new(); }
    struct Turn { less: usize, more: Option<usize>, coin: f32 }
    let [then, now] = t.all();
    let all = if then > 0.0 { (now / then).max(1.0) } else { 1.0 };
    let mut turns: Vec<Turn> = Vec::new();
    for (w, want) in ctx.kit.wants.iter().enumerate() {
        let met: Vec<(usize, [f32; 2], [f32; 2], f32)> = want
            .goods
            .iter()
            .map(|h| *h as usize)
            .filter(|h| ctx.kit.goods[*h].lasts <= 0.0)
            .filter_map(|h| {
                let (_, gives) = town.shelf.main(ctx.kit, h).filter(|m| m.0 == w)?;
                let (much, price) = t.two(ctx.kit.goods[h].good)?;
                Some((h, much, price, gives as f32))
            })
            .collect();
        let whole: f32 = met.iter().map(|m| m.1[0] * m.3).sum();
        if whole <= 0.0 { continue; }
        let lost = |m: &(usize, [f32; 2], [f32; 2], f32)| (m.1[0] - m.1[1]) * m.3;
        let Some(less) = met.iter().filter(|m| lost(m) / whole >= LOST && m.2[0] > 0.0 && m.2[1] / m.2[0] >= DEARER * all).max_by(|a, b| lost(a).total_cmp(&lost(b))) else { continue };
        let more = met.iter().filter(|m| m.0 != less.0 && -lost(m) >= 0.2 * lost(less)).max_by(|a, b| lost(b).total_cmp(&lost(a)));
        let coin = (less.1[0] - less.1[1]) * less.2[0];
        if coin >= PART * then { turns.push(Turn { less: less.0, more: more.map(|m| m.0), coin }); }
    }
    // What took most out of the purse first.
    turns.sort_by(|a, b| b.coin.total_cmp(&a.coin));
    turns.truncate(4);
    if turns.is_empty() { return Vec::new(); }
    let line = |h: usize, word: &'static str, dear: bool| {
        let good = ctx.kit.goods[h].good;
        let ([was, is], [before, now]) = t.two(good).unwrap_or_default();
        let much = |n: f32| Arg::Amount(good, Amount::from_f64(n as f64));
        let said = Said::new(word).with(much(was)).with(much(is));
        Block::Fact(Fact {
            term: Word::from(format!("good.{}", ctx.look.facts.goods[good].name)),
            value: Value::Said(if dear { said.with(Arg::Number((now / before.max(1e-9)) as f64, Unit::Ratio)) } else { said }),
            parts: Vec::new(),
            measure: None,
        })
    };
    let mut out = vec![Block::Heading(Word::new("people.card.turned"))];
    for turn in turns {
        out.push(line(turn.less, "people.turned.less", true));
        out.push(match turn.more {
            Some(more) => line(more, "people.turned.more", false),
            None => Block::Fact(Fact { term: Word::new("people.turned.instead"), value: Value::Said(Said::new("people.turned.nothing")), parts: Vec::new(), measure: None }),
        });
    }
    out
}
