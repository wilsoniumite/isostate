//! Taxes, rates, pensions and what the government gives: one visit a month to every group of people and one a
//! quarter to every firm, each on a day drawn afresh. What is owed is taken as far as the
//! purse goes; what is not there is not written up against anybody.

use crate::{
    State, council,
    given::*,
    laws::InForce,
    sums::{self, MONTH, QUARTER, Sums},
};
use base::*;
use board::{Look, Tray};
use books::Why;
use land::Use;
use serde::{Deserialize, Serialize};

/// What is counted along the way about firms, their ground and the farms, in rounds of a
/// quarter.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Counting {
    pub earned: f64,
    pub works_ground: Table<TownId, f64>,
    pub farms: Table<TownId, f64>,
    pub hectares: Table<TownId, f64>,
    pub commons: f64,
    /// Begun on the first day of a round. A count begun later has not seen everybody and is
    /// thrown away.
    pub whole: bool,
}

pub(crate) fn today(s: &mut State, look: &Look, tray: &mut Tray, force: &InForce) {
    new_rounds(s, look);
    farms(s, look);
    groups(s, look, tray, force);
    firms(s, look, tray, force);
    crate::relief::today(s, look, tray, force);
}

/// Everybody's means, counted at once on the evening on which an old country is laid out, by what the
/// plan of the first day says they have, buy and live in: its halls have known it for as long as anybody
/// remembers.
pub(crate) fn count_all(s: &mut State, look: &Look, opening: &board::Opening) {
    let towns = look.board.towns.len();
    s.bare.grow_to(towns, 0.0);
    for (t, _) in look.board.towns_alive() { if let Some(b) = sums::bare_living(look, t) { s.bare[t] = b; } }
    let (mut farms, mut hectares) = (Table::filled(towns, 0.0), Table::filled(towns, 0.0));
    for (id, t) in look.board.tracts.iter() {
        let Some(m) = t.market.filter(|m| m.index() < towns) else { continue };
        farms[m] += worth(look, id, t);
        hectares[m] += farmed(look, id, t);
    }
    let commons = look.board.tracts.iter().map(|(id, _)| common(look, id)).sum();
    let mut all = Sums { farms, hectares, commons, ..Sums::default() };
    let mut rooms = vec![0.0; towns];
    let cares: &[GoodId] = look.facts.want(crate::services::CARE).map_or(&[], |w| &look.facts.find.serves[w]);
    for g in look.board.groups_alive().map(|g| g.1).filter(|g| g.gone.is_none()) {
        let folk = opening.year.get(g.town.index()).and_then(|y| y.folk.iter().find(|f| f.lives == g.lives_on && f.trade == g.trade));
        let price = |good: GoodId| crate::hall::price(look, g.town, good).unwrap_or(0.0);
        let bought = folk.map_or(0.0, |f| f.uses.iter().map(|(good, n)| n.0 * price(*good)).sum::<f64>()) * sums::heads(g);
        // What of it goes to doctors and nurses, for where the law pays that back.
        let care = folk.map_or(0.0, |f| f.uses.iter().filter(|u| cares.contains(&u.0)).map(|(good, n)| n.0 * price(*good)).sum::<f64>()) * sums::heads(g);
        let there = council::there(s, look, g.town);
        let due = sums::due(look, g, 0.0, &InForce::default(), 0.0, &s.wide, &there, [0.0; 2]);
        all.count(look, g, &due, [bought, care]);
        rooms[g.town.index()] += folk.map_or(0.0, |f| f.rooms) * sums::heads(g);
    }
    // No more rooms pay than stand.
    let mut stand = vec![[0.0; 2]; towns];
    for (id, s) in look.land.streets.iter().filter(|(_, s)| s.gone.is_none()) {
        let lane = look.board.rooms_of(id) == facts::RoomKind::Lane;
        if let Some(n) = stand.get_mut(s.town.index()) { n[lane as usize] += s.houses.iter().map(|h| cost::rooms_in(look.facts, h.build, h.storeys) * h.count as f64).sum::<f64>(); }
    }
    // Nobody has moved in yet, so as large a part of the streets is lived in as of the villages.
    for (t, sum) in all.towns.iter_mut() {
        let there = stand[t.index()];
        sum.rooms = there.map(|n| n * (rooms[t.index()] / (there[0] + there[1]).max(1e-9)).min(1.0));
    }
    s.sums = all;
    s.wide = sums::wide(look, &s.bare, &s.sums, &s.wide);
    s.students = students(s, look);
}

/// Hectares of a tract that somebody farms: what bears a crop, and the pasture that is his in the book of the land.
fn farmed(look: &Look, id: TractId, t: &board::TractLine) -> f64 {
    let tilled: f64 = t.crops.iter().map(|c| c.1.max(0.0) as f64).sum();
    tilled + look.land.tracts.get(id).map_or(0, |l| l.m2_of(Use::Pasture)) as f64 / HECTARE_M2
}

/// Pounds a year that they are worth in rent.
fn worth(look: &Look, id: TractId, t: &board::TractLine) -> f64 { t.rent.at_least_none().to_f64().0 * farmed(look, id, t) }

/// Hectares of a tract that are everybody's grass.
fn common(look: &Look, id: TractId) -> f64 { look.land.tracts.get(id).map_or(0, |l| l.m2_of(Use::Common)) as f64 / HECTARE_M2 }

fn new_rounds(s: &mut State, look: &Look) {
    let towns = look.board.towns.len();
    if look.day.0.rem_euclid(QUARTER) == 0 {
        let c = std::mem::take(&mut s.quarter);
        s.quarter.whole = true;
        if c.whole {
            s.sums.earned = c.earned;
            s.sums.farms = c.farms;
            s.sums.hectares = c.hectares;
            s.sums.commons = c.commons;
            s.works_ground = c.works_ground;
        }
    }
    s.quarter.works_ground.grow_to(towns, 0.0);
    s.quarter.farms.grow_to(towns, 0.0);
    s.quarter.hectares.grow_to(towns, 0.0);
    if look.day.0.rem_euclid(MONTH) == 0 {
        let new = std::mem::take(&mut s.counting);
        s.counting.whole = true;
        if new.whole && new.heads() > 0.0 {
            // What is counted by the quarter stays until the quarter is over.
            let (earned, farms, hectares, commons) = (s.sums.earned, std::mem::take(&mut s.sums.farms), std::mem::take(&mut s.sums.hectares), s.sums.commons);
            s.sums = Sums { earned, farms, hectares, commons, ..new };
        }
        s.wide = sums::wide(look, &s.bare, &s.sums, &s.wide);
        s.students = students(s, look);
    }
}

/// The places each town needs at a university. Where there are students that is counted: all who
/// live there, for whoever asks for a place in vain is one of them. Beside them stands what a town would have if
/// it had a university: as many as replace, in a working life, those who work or are wanted in the
/// learned trades. What is too little for a university anywhere else goes to the town with most
/// learned people.
fn students(s: &State, look: &Look) -> Table<TownId, f64> {
    let towns = look.board.towns.len();
    let mut out = Table::filled(towns, 0.0);
    for g in look.board.groups_alive().map(|g| g.1).filter(|g| g.gone.is_none() && g.lives_on == board::LivesOn::Study) {
        if let Some(n) = out.get_mut(g.town) { *n += (g.women + g.men) as f64; }
    }
    let learned: f64 = s.sums.towns.rows().iter().map(|t| t.learned).sum();
    if learned <= 0.0 { return out; }
    let need = (learned + crate::chores::learned_wanted(look)) * look.given(&STUDIES) / look.given(&WORKS_ON).max(1.0);
    let service = crate::services::Service::find("university").map(|n| &crate::services::SERVICES[n]);
    let least = service.and_then(|v| look.facts.build(v.build)).map_or(f64::INFINITY, |b| look.facts.builds[b].sizes[0] * look.facts.builds[b].rooms);
    let first = look
        .board
        .towns_alive()
        .map(|(t, _)| t)
        .max_by(|a, b| s.sums.town(*a).learned.total_cmp(&s.sums.town(*b).learned).then(b.cmp(a)));
    let Some(first) = first else { return out };
    let mut would = Table::filled(towns, 0.0);
    for (t, _) in look.board.towns_alive() {
        let here = need * s.sums.town(t).learned / learned;
        would[if here >= least { t } else { first }] += here;
    }
    // A town that has students needs no more than they are, and room for one in ten more.
    for (t, n) in out.iter_mut() { *n = if *n > 0.0 { *n * 1.1 } else { would[t] }; }
    out
}

/// What the farmland of each town is worth in rent: a ninetieth or so of all tracts a day.
/// Farmland is what bears a crop, and the pasture that is somebody's in the book of the land.
fn farms(s: &mut State, look: &Look) {
    let at = look.day.0.rem_euclid(QUARTER) as usize;
    for (id, t) in look.board.tracts.iter().skip(at).step_by(QUARTER as usize) {
        let Some(sum) = t.market.and_then(|m| s.quarter.farms.get_mut(m)) else { continue };
        *sum += worth(look, id, t);
        if let Some(ha) = t.market.and_then(|m| s.quarter.hectares.get_mut(m)) { *ha += farmed(look, id, t); }
        s.quarter.commons += common(look, id);
    }
}

const HECTARE_M2: f64 = 10_000.0;

fn groups(s: &mut State, look: &Look, tray: &mut Tray, force: &InForce) {
    let all = look.board.groups_alive().filter(|(_, g)| g.gone.is_none()).map(|(id, g)| (id, g.key));
    let today = s.people.today(look, MONTH, "tax day", all);
    if today.is_empty() { return; }
    // Everybody of one town reckons with the same few figures: asked for once a day.
    let mut towns: Vec<Option<sums::There>> = vec![None; look.board.towns.len()];
    let all_heads = s.sums.heads();
    // Where no government stands nothing is taken or paid by it, but people are counted.
    let level = if s.stands { s.level } else { 0.0 };
    // Its clerks knock at as many doors as they can: what nobody comes for is not paid, and what nobody writes
    // down is not paid out either.
    let seen = s.seen_to();
    let mut pot = s.pot.to_f64();
    let left = crate::treasury::for_everybody(s, look, force);
    let months = rate::YEAR / MONTH as f64;
    for id in today {
        let g = &look.board.groups[id];
        let Some(slot) = towns.get_mut(g.town.index()) else { continue };
        let there = *slot.get_or_insert_with(|| council::there(s, look, g.town));
        let bought = s.bought.get_mut(id).map(std::mem::take).unwrap_or_default().map(Coin::to_f64);
        let holds = look.board.holds(id).map_or(0.0, |h| h.ha.max(0.0) as f64);
        let due = sums::due(look, g, holds, force, level, &s.wide, &there, bought);
        s.counting.count(look, g, &due, bought.map(|b| b * months));
        let Some(purse) = look.books.purses_of(Party::Group(id)).first().copied() else { continue };
        let me = Party::State;
        if let (true, Some(chest)) = (s.stands, s.hall.purse) {
            let of_all = if due.to_state > 0.0 { maths::lerp(left, 1.0, due.for_all / due.to_state) } else { 0.0 };
            s.slips.pay(tray, look.day, me, [purse, chest], due.to_state * seen, Why::Tax, of_all);
            s.hall.asks += due.to_state * seen;
            // What is everybody's, by head: each gets his part of what lies there on his day. It
            // fills again before he comes round.
            if pot > 0.0 && all_heads > 0.0 {
                let part = (pot * sums::heads(g) / all_heads).min(pot);
                pot -= part;
                s.pot = Coin::from_f64(pot);
                s.slips.pay(tray, look.day, me, [chest, purse], part, Why::Dividend, 0.0);
            }
            // And what the government gives back because it has too much goes by the same rounds.
            for (much, why) in [(due.pension, Why::Pension), (due.from_state, Why::Relief), (s.hall.hands_back(sums::heads(g), all_heads), Why::Dividend)] {
                let pays = s.can_pay(much * s.able * seen);
                s.slips.pay(tray, look.day, me, [chest, purse], pays, why, 0.0);
            }
        }
        if let Some(c) = s.councils.get_mut(g.town).filter(|c| c.stands) {
            let (hers, council) = (c.hall.purse, Party::Council(g.town));
            c.hall.asks += due.to_town;
            if let Some(chest) = hers {
                s.slips.pay(tray, look.day, council, [purse, chest], due.to_town, Why::Tax, 0.0);
                let back = c.hall.hands_back(sums::heads(g), s.sums.town(g.town).heads).min(c.hall.at_hand(look));
                s.slips.pay(tray, look.day, council, [chest, purse], back, Why::Dividend, 0.0);
            }
        }
    }
}

/// The purse out of which a firm pays for what it has in any town: the fullest. It keeps one at home, and none where its other works stand.
pub(crate) fn pays_from(look: &Look, firm: FirmId) -> Option<PurseId> {
    look.books.purses_of(Party::Firm(firm)).into_iter().max_by(|a, b| look.books.can_pay(*a).cmp(&look.books.can_pay(*b)).then(b.cmp(a)))
}

/// What a firm earned is taxed where it has its purse; the ground its works stand on pays
/// the rate of the town it lies in.
fn firms(s: &mut State, look: &Look, tray: &mut Tray, force: &InForce) {
    let all = look.board.firms.iter().filter(|(_, f)| f.gone.is_none()).map(|(id, f)| (id, f.key));
    let quarter = QUARTER as f64 / rate::YEAR;
    let left = crate::treasury::for_everybody(s, look, force);
    for id in s.firms.today(look, QUARTER, "tax day", all) {
        let f = &look.board.firms[id];
        let earned = f.earned.to_f64().0.max(0.0);
        s.quarter.earned += earned;
        let purse = pays_from(look, id);
        if let (Some(purse), Some(chest), true) = (purse, s.hall.purse, s.stands) {
            let tax = sums::brings(look, force.tax_works * s.level) * earned * quarter * s.seen_to();
            s.slips.pay(tray, look.day, Party::State, [purse, chest], tax, Why::Tax, left);
            s.hall.asks += tax;
        }
        for w in f.works.iter().filter_map(|w| look.board.works.get(*w)) {
            let Some(site) = w.site.and_then(|x| look.land.sites.get(x)).filter(|x| x.gone.is_none()) else { continue };
            let Some(town) = look.board.towns.get(w.town) else { continue };
            let worth = site.edge.area_m2() * town.ground[1].to_f64().0;
            if let Some(sum) = s.quarter.works_ground.get_mut(w.town) { *sum += worth; }
            let Some(c) = s.councils.get_mut(w.town).filter(|c| c.stands) else { continue };
            if let (Some(purse), Some(chest)) = (purse, c.hall.purse) {
                let (due, council) = (worth * sums::brings(look, c.rate) * quarter, Party::Council(w.town));
                c.hall.asks += due;
                s.slips.pay(tray, look.day, council, [purse, chest], due, Why::Tax, 0.0);
            }
        }
    }
}
