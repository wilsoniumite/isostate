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
use facts::BuildPart;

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
pub(crate) fn cheapest_to_own(look: &Look, town: TownId, part: &BuildPart, times: f64, patience: f64) -> Option<PartBill> {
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
    // The roof over hired rooms is mended by whoever lets them.
    let own = if p.shell { 1.0 - line.hired as f64 } else { 1.0 };
    cheapest_to_own(look, town, p, p.grows.at(line.size / n) * n * share * own, patience)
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
    let there = |w: &Workplace, g: GoodId| w.shelf(g).map_or(0.0, |s| w.at_hand(s, look));
    for n in 0..w.mends.len() {
        if !w.mends[n].goods.iter().all(|(g, a)| there(w, *g) >= a * 0.999) { continue; }
        // The hands do it beside their work, as far as there are hands.
        let hands = w.mends[n]
            .hours
            .iter()
            .map(|(t, _)| w.post(*t).map_or(0.0, |p| if w.posts[p].want > 0.0 { (w.posts[p].have / w.posts[p].want).min(1.0) } else { 1.0 }))
            .fold(1.0, f64::min);
        // Where one trade is missing the others do what they can.
        let anybody = w.posts.iter().any(|p| p.have > 0.0);
        let hands = if anybody { hands.max(look.given(&WRONG_HAND)) } else { hands };
        w.mends[n].done += hands / weeks;
        if w.mends[n].hours.is_empty() || w.mends[n].done >= 1.0 {
            w.mends[n].done = 1.0;
            let takes = w.mends[n].goods.iter().map(|(g, a)| (*g, Amount::from_f64(a.min(there(w, *g))))).filter(|x| x.1.is_some()).collect();
            tray.book(who, tag::of(tag::MEND, n), BookAct::Run { store, takes, gives: Vec::new(), why: Why::Built, rest: books::Rest::Replaces });
            // One at a time: the answers are told apart by their place in the list.
            return;
        }
    }
}

/// Which mending is done, if the one that was at this place this morning is there no more: with a plant that is let go or pulled down its mendings leave the list, and one part is put in at a time.
pub fn done_now(w: &Workplace, n: usize) -> Option<usize> {
    let done = |m: &Mend| m.done >= 1.0;
    if w.mends.get(n).is_some_and(done) { Some(n) } else { w.mends.iter().position(done) }
}

/// How worn a part is when so large a share of it is new. One that was replaced whole is new, however long it had been used beyond its time; of many some are, and they are those that were worn out.
fn worn_after(worn: f32, share: f64) -> f32 { if share >= 1.0 { 0.0 } else { (worn - share as f32).max(0.0) } }

/// The new part is in. The old one is sold for what is in it.
pub fn finished(id: WorksId, w: &mut Workplace, n: usize, look: &Look, tray: &mut Tray) {
    if n >= w.mends.len() || w.mends[n].done < 1.0 { return; }
    let mend = w.mends.remove(n);
    let Some(line) = w.lines.get_mut(mend.line) else { return };
    if let Some(worn) = line.worn.get_mut(mend.part) { *worn = worn_after(*worn, mend.share); }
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
    let found: Vec<(GoodId, Amount)> = look.board.leavings(goods.iter().copied()).into_iter().map(|(g, a)| (g, Amount::from_f64(a))).filter(|x| x.1.is_some()).collect();
    if found.is_empty() { return; }
    tray.book(Party::Works(id), 0, BookAct::Run { store, takes: Vec::new(), gives: found, why: Why::Scrapped, rest: books::Rest::Usual });
}

/// Machines for which a works has no use any more go back into its store as far as they still run, and are sold as what they are. Of many those are as many as have still that part of their life before them. Gives the others, which are old iron.
pub fn taken_out(id: WorksId, w: &Workplace, machines: &[Machines], tray: &mut Tray) -> Vec<(GoodId, f64)> {
    let mut runs: Vec<(GoodId, Amount)> = Vec::new();
    let mut old = Vec::new();
    for m in machines {
        let whole = if w.store.is_some() { Amount::from_f64(m.count * (1.0 - m.worn / m.count.max(1e-9)).clamp(0.0, 1.0)) } else { Amount::NONE };
        if whole.is_some() { runs.push((m.good, whole)); }
        old.push((m.good, m.count - whole.to_f64()));
    }
    old.retain(|o| o.1 > 0.0);
    if let (Some(store), false) = (w.store, runs.is_empty()) {
        tray.book(Party::Works(id), 0, BookAct::Run { store, takes: Vec::new(), gives: runs, why: Why::Moved, rest: books::Rest::TakenOut });
    }
    old
}

/// Takes down what a line stood in and what was bought for it since, all of it, or all but the walls, the floors
/// and the roof. Nothing of it is gone: a loom that still runs is sold as a loom, and all the rest lies there, on ground
/// that is somebody's. What is worth the hours is picked out by whoever wants it.
pub fn take_down(id: WorksId, w: &mut Workplace, line: &Line, shell_stays: bool, look: &Look, tray: &mut Tray) {
    let mut down: Vec<land::Down> = taken_out(id, w, &line.machines, tray).into_iter().map(|(good, measures)| land::Down { good, measures, sound: 0.0 }).collect();
    for part in 0..line.worn.len() {
        let shell = look.facts.builds[line.build].parts.get(part).is_some_and(|p| p.shell);
        if shell && (shell_stays || line.hired > 0.99) { continue; }
        let Some(bill) = bill_of(look, w.town, line, part, 1.0, w.mind.patience) else { continue };
        let sound = (1.0 - line.worn[part]).clamp(0.0, 1.0);
        down.extend(bill.goods.into_iter().map(|(good, measures)| land::Down { good, measures, sound }));
    }
    pile(id, w, down, tray);
}

/// Behind the works, where it has ground of its own; else with the rubbish of its town.
fn pile(id: WorksId, w: &Workplace, goods: Vec<land::Down>, tray: &mut Tray) {
    if goods.is_empty() { return; }
    let place = if w.site.is_some() { land::HeapPlace::Works(id) } else { land::HeapPlace::Town(w.town) };
    tray.ground(Party::Works(id), 0, land::GroundAct::Pile { place, at: w.at, town: Some(w.town), owner: Party::Works(id), goods });
}

/// What a line would be built of today, with all that was bought for it since: what is in it.
pub fn all_of(look: &Look, town: TownId, line: &Line, patience: f64) -> Vec<(GoodId, f64)> {
    let mut all: Vec<(GoodId, f64)> = line.machines.iter().map(|m| (m.good, m.count)).collect();
    for part in 0..line.worn.len() {
        if look.facts.builds[line.build].parts.get(part).is_some_and(|p| p.shell) && line.hired > 0.99 { continue; }
        if let Some(bill) = bill_of(look, town, line, part, 1.0, patience) {
            for (g, a) in bill.goods { put(&mut all, g, a); }
        }
    }
    all
}

/// Once a month: worn tools and machines go to whoever melts them, and what he does not pick up lies on the tip.
pub fn sell_worn(id: WorksId, w: &mut Workplace, look: &Look, tray: &mut Tray) {
    if w.store.is_none() || w.old.is_empty() { return; }
    let old = std::mem::take(&mut w.old);
    pile(id, w, old.iter().map(|(good, measures)| land::Down { good: *good, measures: *measures, sound: 0.0 }).collect(), tray);
    sell_old(id, w, &old, look, tray);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The lining of a kiln that stood cold for years was worn to 1.4 of its life. The new one is not two fifths worn on its first day.
    #[test]
    fn a_part_replaced_whole_is_new() {
        assert_eq!(worn_after(1.4, 1.0), 0.0);
        assert_eq!(worn_after(0.95, 1.0), 0.0);
        assert!((worn_after(0.5, 0.1) - 0.4).abs() < 1e-6);
    }
}
