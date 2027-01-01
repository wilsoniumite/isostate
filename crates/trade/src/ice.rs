//! What ice and low water do to trade (design page 4): who has to look for another way today, and what
//! had better be laid in before they come.
//!
//! A town looks over its ways when one that it uses has frozen or run low, on that very day; and in the
//! week after a thaw all of them do, each on its own day of the week. Between those nothing changes, so a
//! winter costs a few looks and not one for every day.

use crate::Trade;
use crate::common::Common;
use base::*;
use board::{AheadLine, Look, Tray, WareLine, What};
use facts::Ware;
use std::collections::{BTreeMap, BTreeSet};
use ways::SHUT;

/// By so much a way has to feel harder or easier before anybody looks for another.
const FELT: f32 = 1.25;
/// Days in which word of a thaw has reached everybody.
const WORD_DAYS: i32 = 7;

/// The towns for which the water is not what it was when they last looked.
pub(crate) fn other_ways(look: &Look, common: &mut Common) -> BTreeSet<TownId> {
    // By link. In a frost every road of every way between two towns is asked for it.
    let mut worse: Vec<bool> = Vec::new();
    let mut waters = std::mem::take(&mut common.waters).into_iter().peekable();
    for (id, l) in look.ways.links.iter().filter(|(_, l)| l.water.is_some() && l.closed.is_none()) {
        while waters.peek().is_some_and(|w| w.0 < id) { waters.next(); }
        let was = waters.next_if(|w| w.0 == id).map_or(l.felt, |w| w.1);
        let (up, down) = (l.now > was * FELT, l.now * FELT < was);
        if up {
            if worse.is_empty() { worse.resize(look.ways.links.len(), false); }
            worse[id.index()] = true;
        }
        if down { common.thaws = Some(look.day); }
        common.waters.push((id, if up || down { l.now } else { was }));
    }
    let mut out = BTreeSet::new();
    if !worse.is_empty() {
        for (town, _) in look.board.towns_alive() {
            let Some(usual) = look.board.routes.get(town) else { continue };
            let uses = |to: TownId| [look.board.load_goes(town, to), look.board.person_goes(town, to)].into_iter().flatten().any(|r| r.links.iter().any(|(l, _)| worse.get(l.index()) == Some(&true)));
            if usual.loads.ids().any(uses) { out.insert(town); }
        }
    }
    if common.thaws.is_some_and(|d| look.day - d < WORD_DAYS) {
        // Always the same one: a day that is drawn afresh in each round can lie before the thaw in the one and after that week in the next, and a town in six went by its winter ways
        // until its turn for all of them came.
        out.extend(look.board.towns_alive().filter(|(_, t)| (t.key.0 % WORD_DAYS as u64) as i32 == look.day.of_week()).map(|t| t.0));
    }
    out
}

/// Tells of the first ice that stops the boats of a town, and of the day on which they go again. `shut`
/// is the part of its usual ways that lies under ice.
pub(crate) fn tell(look: &Look, common: &mut Common, town: TownId, shut: f32, tray: &mut Tray) {
    /// A town that has a mile of ferry among its ways does not live by the river.
    const LIVES_BY_IT: f32 = 0.1;
    let was = common.iced.contains(&town);
    if was == (shut >= if was { LIVES_BY_IT / 2.0 } else { LIVES_BY_IT }) { return; }
    let (said, why) = if was { ("merchant.ice.gone", "merchant.ice.gone.why") } else { ("merchant.ice.shut", "merchant.ice.shut.why") };
    if was { common.iced.remove(&town); } else { common.iced.insert(town); }
    tray.tell(crate::house::told(look, What::Ice, town, Said::new(said).with(Arg::Town(town)), Some(Said::new(why)), shut.max(LIVES_BY_IT).min(1.0)));
}

/// What comes to each town by a way that is dear or shut in some months of a usual year, and what it costs
/// to bring in each of them: for whoever needs it and would lay it in.
pub(crate) fn ahead(trade: &Trade, wares: &Cross<TownId, WareId, WareLine>, facts: &facts::Catalogue) -> Vec<AheadLine> {
    // Pounds by month and today, each by what is sold of it: a town is served from several others.
    let mut all: BTreeMap<(TownId, GoodId), [f64; 14]> = BTreeMap::new();
    for h in trade.houses.iter().filter(|h| h.gone.is_none()) {
        for s in h.shelves.iter().filter(|s| s.sells > 0.0) {
            let town = h.desks[s.desk as usize].town;
            let Some(leg) = s.comes.and_then(|from| trade.common.leg(from, town, false)) else { continue };
            let Some(months) = &leg.by_month else { continue };
            let row = all.entry((town, s.good)).or_default();
            let pays = trade.common.pays_t[s.good] as f64 * s.sells as f64;
            row[0] += s.sells as f64;
            row[1] += leg.tonne as f64 * pays;
            for (sum, m) in row[2..].iter_mut().zip(months.iter()) { *sum += *m as f64 * pays; }
        }
    }
    all.into_iter()
        .map(|((town, good), row)| {
            let sells = row[0];
            let sold = if town.index() < wares.rows() { wares[(town, facts.ware(Ware::Good(good)))].sold.a_week().0 } else { 0.0 };
            AheadLine { town, good, by_month: std::array::from_fn(|m| (row[2 + m] / sells) as f32), today: (row[1] / sells) as f32, part: if sold > 0.0 { (sells / sold).min(1.0) as f32 } else { 1.0 } }
        })
        .collect()
}

/// Weeks of a usual year in which it costs at least as much again to come from one town to another as in
/// the best of its months.
pub(crate) fn shut_weeks(common: &Common, from: TownId, to: TownId) -> f64 {
    let Some(months) = common.leg(from, to, false).and_then(|l| l.by_month.as_ref()) else { return 0.0 };
    let least = months.iter().copied().fold(f32::INFINITY, f32::min);
    months.iter().filter(|m| **m >= 2.0 * least).count() as f64 * rate::WEEKS_IN_YEAR / 12.0
}

/// Is a load that goes over this water caught in the ice today?
pub(crate) fn holds(look: &Look, ice: Option<LinkId>) -> bool { ice.and_then(|id| look.ways.links.get(id)).is_some_and(|l| l.closed.is_none() && l.now >= SHUT) }
