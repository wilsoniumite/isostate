//! Shops and offices that have a house of their own in the middle of a town.
//!
//! A clerk or a counter needs a floor and no garden, and has to be where everybody comes. So those
//! who keep them outbid the families for the ground in the middle, and the quarter that comes of
//! it moves outward as the town grows. How high one builds there follows from two sums: each
//! storey more is dearer to put up than the last, and each takes a share of the ground off all the
//! others. Where the ground is dear many share it; and how many there can be is what is known,
//! stairs, then iron and lifts, and no rule about years.
//!
//! In a game `works` founds them. This is for towns that are laid out with their past (`ages`), where
//! nothing has a price and all is reckoned in hours.

use crate::given::*;
use base::*;
use facts::{Build, BuildKind, Catalogue};

/// What a town wants of them, by the year. Said by whoever asks for the town: a game finds it out.
pub(crate) struct Wanted<'a> {
    /// Square metres of floor for clerks, and for shops that are more than the front room of a
    /// house, in the whole town.
    pub floor: &'a (dyn Fn(i32) -> [f64; 2] + Sync),
    /// Square metres of floor that one owner builds at once.
    pub at_once: &'a (dyn Fn(i32) -> [f64; 2] + Sync),
    pub behind: &'a (dyn Fn(i32) -> f64 + Sync),
}

/// What was built for them.
#[derive(Clone, Debug)]
pub struct Premises { pub what: BuildId, pub built: i32, pub edge: Ring, pub gate: Spot, pub storeys: u8, pub floor_m2: f64 }

/// One kind at one height, for each square metre of its floors.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Kind { pub build: BuildId, pub shop: bool, pub storeys: u32, pub a_year: f64, pub months: f64 }

/// Ground that stays open round a house in the middle, beside what its walls stand on.
const BESIDE: f64 = 0.12;

/// Which are known in a year, and at which heights. What needs an idea of its own to be run is not
/// built before that is known: a shop as large as a street wants somebody to have thought of it.
pub(crate) fn known(all: &Catalogue, hours: &[f64], year: i32, rate: f64, g: &Givens) -> Vec<Kind> {
    let knows = |ideas: &[IdeaId]| ideas.iter().all(|i| all.ideas[*i].year <= year);
    let great = all.ideas.iter().any(|(_, i)| i.name == "department_store" && i.year <= year);
    let of = |good: GoodId, n: f64| hours[good.index()] * n;
    let mut out = Vec::new();
    for (id, b) in all.builds.iter() {
        // A house for clerks, or a hall of many shops. An inn, a stage or a mast is neither.
        let shop = b.name == "shop";
        let desks = b.kind == BuildKind::Office && b.name.starts_with("office");
        if !(desks || shop && great) || !knows(&b.knows) { continue; }
        let (mut cost, mut keep) = (b.hours.iter().map(|h| h.hours).sum::<f64>(), 0.0);
        for p in &b.parts {
            let best = p.ways.iter().filter(|w| knows(&w.knows)).map(|w| {
                let h = w.goods.iter().map(|x| of(x.0, x.1)).sum::<f64>() + w.hours.iter().map(|h| h.hours).sum::<f64>();
                let years = cost::lasts(all, p, w).max(1.0);
                (h / maths::annuity(rate, years), h, years)
            }).min_by(|a, b| a.0.total_cmp(&b.0));
            let Some((_, h, years)) = best else { continue };
            cost += h;
            keep += h / years;
        }
        let years = b.parts.first().map_or(80.0, |p| p.years);
        for storeys in heights(b) {
            let floor = b.floor_m2 * storeys as f64;
            let times = crate::homes::times(b, storeys) * (1.0 + g.get(&STOREY_DEARER) * (storeys - b.storeys[0].max(1)) as f64);
            out.push(Kind { build: id, shop, storeys, a_year: (cost / maths::annuity(rate, years) + keep) * times / floor, months: b.months });
        }
    }
    out
}

fn heights(b: &Build) -> impl Iterator<Item = u32> {
    let (lo, hi) = (b.storeys[0].max(1), b.storeys[1].max(1));
    (lo..=hi).filter(move |n| *n <= 8 || n % 2 == 0)
}

impl Kind {
    /// What a square metre of floor costs a year on ground of that price.
    pub fn asks(&self, ground: f64) -> f64 { self.a_year + ground * (1.0 + BESIDE) / self.storeys as f64 }
    pub fn plot_m2(&self, floor_m2: f64) -> f64 { floor_m2 / self.storeys as f64 * (1.0 + BESIDE) }
}

/// The one that is cheapest to be in there, as somebody reckons it.
pub(crate) fn best(all: &[Kind], shop: bool, ground: f64, luck: Chance, g: &Givens) -> Option<Kind> {
    all.iter()
        .filter(|k| k.shop == shop)
        .map(|k| (k.asks(ground) * luck.why("what they think of such a house").nth(k.build.index() as i64).around(1.0, g.get(&DIFFER)), k))
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|k| *k.1)
}
