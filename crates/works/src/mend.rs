//! What wears out, what it takes to replace it, and what becomes of the old iron.
//!
//! Every part of a plant wears at its own pace. A works buys the bricks for a new lining in
//! the same market as its clay, pays its own hands to lay them, and sells the old metal.

use crate::given::*;
use crate::memory::*;
// Also a line on the ground, in `base`. Here it is a plant.
use crate::memory::Line;
use crate::sums::*;
use crate::tag;
use base::*;
use board::{Look, Tray};
use books::{BookAct, Why};
use facts::{BuildPart, Catalogue};

/// What a part takes, by the way known here that is cheapest to own.
pub struct PartBill {
    pub goods: Vec<(GoodId, f64)>,
    pub hours: Vec<(TradeId, f64)>,
    pub coin: f64,
    /// How long it lasts.
    pub years: f64,
}

/// So much of one part, by the way that costs least for each year it lasts at its owner's own
/// patience. None when nobody here knows how, or something for it is not to be had.
fn cheapest_to_own(look: &Look, town: TownId, part: &BuildPart, times: f64, patience: f64) -> Option<PartBill> {
    let rate = patience.max(0.01);
    part.ways
        .iter()
        .filter(|way| known(look, town, &way.knows))
        .filter_map(|way| {
            let mut coin = 0.0;
            let mut goods = Vec::with_capacity(way.goods.len());
            for (g, a) in &way.goods {
                coin += a * times * cost::to_have(look, town, *g)?;
                goods.push((*g, a * times));
            }
            let mut hours: Vec<(TradeId, f64)> = Vec::with_capacity(way.hours.len());
            for h in &way.hours {
                coin += h.hours * times * cost::wage(look, town, h.trade);
                put(&mut hours, h.trade, h.hours * times);
            }
            // Somebody or something lifts it to its place.
            if way.power_kwh > 0.0 { coin += way.power_kwh * times * cost::power(look, town, false, 0.0, rate).map_or(0.0, |p| p.1); }
            Some(PartBill { goods, hours, coin, years: cost::lasts(look.facts, part, way) })
        })
        .min_by(|a, b| {
            let a_year = |x: &PartBill| x.coin / maths::annuity(rate, x.years.max(0.1));
            a_year(a).total_cmp(&a_year(b))
        })
}

/// To replace a share of one part of a plant.
pub fn bill_of(look: &Look, town: TownId, line: &Line, part: usize, share: f64, patience: f64) -> Option<PartBill> {
    let p = look.facts.builds[line.build].parts.get(part)?;
    let n = line.count.max(1) as f64;
    cheapest_to_own(look, town, p, p.grows.at(line.size / n) * n * share, patience)
}

/// How many years each part of a build would last, as it would be built here today.
pub fn lasts_of(look: &Look, town: TownId, build: BuildId, patience: f64) -> Vec<f32> {
    look.facts.builds[build].parts.iter().map(|p| cheapest_to_own(look, town, p, 1.0, patience).map_or(p.years, |b| b.years) as f32).collect()
}

/// How much of a part is due now. A single plant replaces a part whole when it will not
/// last until its owner looks at it again; of many small ones some are always due.
pub fn due(line: &Line, part: usize, small: bool) -> f64 {
    let years = line.lasts.get(part).map_or(0.0, |y| *y as f64);
    if years <= 0.0 { return 0.0; }
    let worn = line.worn[part] as f64;
    if small && line.count > 1 {
        // Of plants of all ages half their life is gone on the mean, and one in so many
        // is worn out in a year.
        (worn * 2.0 / years).min(worn).min(1.0)
    } else if worn + 1.0 / years >= 1.0 {
        1.0
    } else {
        0.0
    }
}

/// A week's work on what is being mended, and the end of it when everything is there.
pub fn week(id: WorksId, w: &mut Workplace, look: &Look, tray: &mut Tray) {
    let Some(store) = w.store else { return };
    if w.mends.is_empty() { return; }
    let weeks = look.given(&MEND_WEEKS);
    let who = Party::Works(id);
    for n in 0..w.mends.len() {
        let there = w.mends[n].goods.iter().all(|(g, a)| look.books.has(store, *g).to_f64() >= a * 0.999);
        if !there { continue; }
        // The hands do it beside their work, as far as there are hands.
        let hands = w.mends[n]
            .hours
            .iter()
            .map(|(t, _)| w.post(*t).map_or(0.0, |p| if w.posts[p].want > 0.0 { (w.posts[p].have / w.posts[p].want).min(1.0) } else { 1.0 }))
            .fold(1.0, f64::min);
        // Where one trade is missing the others do what they can.
        let anybody = w.posts.iter().any(|p| p.have > 0.0);
        let hands = if anybody { hands.max(look.given(&HELP)) } else { hands };
        w.mends[n].done += hands / weeks;
        if w.mends[n].hours.is_empty() || w.mends[n].done >= 1.0 {
            w.mends[n].done = 1.0;
            let takes = w.mends[n].goods.iter().map(|(g, a)| (*g, Amount::from_f64(*a).min(look.books.has(store, *g)))).filter(|x| x.1.is_some()).collect();
            tray.book(who, tag::of(tag::MEND, n), BookAct::Run { store, takes, gives: Vec::new(), why: Why::Built });
            // One at a time: the answers are told apart by their place in the list.
            return;
        }
    }
}

/// The new part is in. The old one is sold for what is in it.
pub fn finished(id: WorksId, w: &mut Workplace, n: usize, look: &Look, tray: &mut Tray) {
    if n >= w.mends.len() || w.mends[n].done < 1.0 { return; }
    let mend = w.mends.remove(n);
    let Some(line) = w.lines.get_mut(mend.line) else { return };
    if let Some(worn) = line.worn.get_mut(mend.part) { *worn = (*worn - mend.share as f32).max(0.0); }
    // The new one may be of better stuff than the old.
    if let Some(lasts) = line.lasts.get_mut(mend.part) { *lasts += (mend.years as f32 - *lasts) * mend.share.min(1.0) as f32; }
    let spent: f64 = mend.goods.iter().map(|(g, a)| a * cost::to_have(look, w.town, *g).unwrap_or(0.0)).sum();
    // It was bought like any other good, and is told apart from them in the books.
    w.accounts.month.goods -= spent;
    w.accounts.month.mending += spent;
    sell_old(id, w, &mend.goods, look, tray);
    w.touched = look.day;
}

/// Puts what can be melted again out of a list of goods into the store.
pub fn sell_old(id: WorksId, w: &mut Workplace, goods: &[(GoodId, f64)], look: &Look, tray: &mut Tray) {
    let Some(store) = w.store else { return };
    let found: Vec<(GoodId, Amount)> = scrap_in(look, goods).into_iter().map(|(g, a)| (g, Amount::from_f64(a))).filter(|x| x.1.is_some()).collect();
    if found.is_empty() { return; }
    tray.book(Party::Works(id), 0, BookAct::Run { store, takes: Vec::new(), gives: found, why: Why::Scrapped });
}

/// Everything a line was built of and all that was bought for it since, for the day it is
/// pulled down.
pub fn all_of(look: &Look, town: TownId, line: &Line, patience: f64) -> Vec<(GoodId, f64)> {
    let mut all: Vec<(GoodId, f64)> = line.machines.iter().map(|m| (m.good, m.count)).collect();
    for part in 0..line.worn.len() {
        if let Some(bill) = bill_of(look, town, line, part, 1.0, patience) {
            for (g, a) in bill.goods { put(&mut all, g, a); }
        }
    }
    all
}

/// Once a month: worn tools and machines go to whoever melts them.
pub fn sell_worn(id: WorksId, w: &mut Workplace, look: &Look, tray: &mut Tray) {
    if w.store.is_none() || w.old.is_empty() { return; }
    let old = std::mem::take(&mut w.old);
    sell_old(id, w, &old, look, tray);
}

/// The scrap in a heap of old things, by kind.
pub fn scrap_in(look: &Look, goods: &[(GoodId, f64)]) -> Vec<(GoodId, f64)> {
    let facts = look.facts;
    let saved = look.given(&SCRAP_SAVED);
    let mut out = Vec::new();
    for (scrap, metals) in scraps(facts) {
        let tonnes: f64 = goods.iter().map(|(g, a)| a * metal_in(facts, *g, &metals, 3)).sum();
        let one = facts.goods[scrap].weight_t.max(1e-9);
        if tonnes > 0.0 { out.push((scrap, tonnes * saved / one)); }
    }
    out
}

/// The kinds of scrap there are (design pages 6 and 7 name them), and what is melted from
/// each: whatever a furnace makes mostly of it.
fn scraps(facts: &Catalogue) -> Vec<(GoodId, Vec<GoodId>)> {
    facts
        .find
        .good
        .iter()
        .filter(|(name, _)| name.starts_with("scrap_"))
        .map(|(_, id)| {
            let weigh = |list: &[(GoodId, f64)]| list.iter().map(|(g, a)| a * facts.goods[*g].weight_t).sum::<f64>();
            let mut metals: Vec<GoodId> = facts.find.used_by[*id]
                .iter()
                .map(|r| &facts.recipes[*r])
                .filter(|r| !r.makes.is_empty() && of(&r.takes, *id) * facts.goods[*id].weight_t > 0.5 * weigh(&r.takes))
                .map(|r| r.main())
                .collect();
            metals.sort_unstable();
            metals.dedup();
            (*id, metals)
        })
        .collect()
}

/// Tonnes of a metal in one measure of a good, followed back through what it is made of.
fn metal_in(facts: &Catalogue, good: GoodId, metals: &[GoodId], deep: u8) -> f64 {
    let own = facts.goods[good].weight_t;
    if metals.contains(&good) { return own; }
    if deep == 0 { return 0.0; }
    let Some(recipe) = facts.find.made_by[good].iter().map(|r| &facts.recipes[*r]).find(|r| r.main() == good) else { return 0.0 };
    let out = recipe.makes[0].1.max(1e-9);
    let within: f64 = recipe.takes.iter().map(|(g, a)| a / out * metal_in(facts, *g, metals, deep - 1)).sum();
    // The chips stayed behind when it was made.
    within.min(own)
}
