//! Who bores for ore, where, and for which.
//!
//! While enough is in sight nobody looks. When something runs short, the owner of a piece
//! of land asks now and then whether some of it might lie below him: how likely that is by
//! what he can see, times what the ground would then bring, against the cost of the hole.
//!
//! What keeps this from becoming a stampede: owners think of it on different days, holes
//! already going down for the same ore lower what one more is worth to anybody, and each
//! find puts years of digging back in sight. Every hole is remembered, and a dry one speaks
//! against the ground round about it ([`crate::below::Below::unbored`]).
//!
//! Nobody bores for what shows. Ore whose bed comes up to the grass is seen by whoever walks there
//! (`below::notice`), so a hole is hoped to find only what begins deeper than that; and peat, which
//! never does, is not bored for at all.

use crate::{Knowing, below::Boring, given::*};
use base::*;
use board::{Call, Look, Plan, ProjectWhat, Tray};
use facts::Formed;
use land::Use;
use serde::{Deserialize, Serialize};

/// The page speaks of the borehole itself.
const BOREHOLE: &str = "borehole_metre";

/// An ore of which too little is in sight.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct Wanted {
    pub ore: OreId,
    /// Pounds for a tonne in a town, and tonnes a year that would be taken.
    pub price: f64,
    pub need_t: f64,
    /// Where it is known to lie.
    pub known: Vec<(BedId, Spot)>,
}

/// A hole of which nobody has heard for so long, neither that it is done nor that it was
/// given up, was never begun.
const HEARD_NOTHING_DAYS: i32 = 3 * calendar::DAYS_IN_YEAR;

pub(crate) fn today(k: &mut Knowing, look: &Look, tray: &mut Tray) {
    k.below.boring.retain(|b| look.day - b.since < HEARD_NOTHING_DAYS);
    if look.turn(key_of("ore"), 7, "what is wanted") { k.below.wanted = wanted(k, look); }
    let all = look.land.tracts.len() as u64;
    if k.below.wanted.is_empty() || all == 0 { return; }
    // Drawn afresh each day, so nobody has a place in a row.
    let luck = look.chance.on(look.day).why("who thinks of what lies below");
    let a_day = 1.0 / (look.given(&THINKS_OF_IT) * calendar::DAYS_IN_YEAR as f64).max(1.0);
    let mut metres: Vec<(TownId, Option<f64>)> = Vec::new();
    for i in 0..luck.how_many(all, a_day) {
        let tract = TractId::new(luck.why("which piece").nth(i as i64).below(all) as usize);
        if let Some((plan, hole)) = consider(k, look, tract, &mut metres) {
            k.below.boring.push(hole);
            tray.call(Call::Build(Box::new(plan)));
        }
    }
}

/// What is dug, asked for and in sight of every ore, and which of them runs short.
fn wanted(k: &Knowing, look: &Look) -> Vec<Wanted> {
    let ores = &look.facts.ores;
    let mut dug: Table<OreId, f64> = Table::filled(ores.len(), 0.0);
    let mut sight = dug.clone();
    let mut known: Table<OreId, Vec<(BedId, Spot)>> = Table::filled(ores.len(), Vec::new());
    for bed in k.below.known() {
        let Some(lode) = look.land.beds.get(bed) else { continue };
        if ores.get(lode.bed.ore).is_none() { continue; }
        dug[lode.bed.ore] += k.below.dug_t(bed);
        sight[lode.bed.ore] += k.below.known_t(look.land, bed);
        known[lode.bed.ore].push((bed, lode.edge.middle()));
    }
    let mut out = Vec::new();
    // Nobody bores for a ruin.
    for (id, ore) in ores.iter().filter(|(_, o)| !o.is_old()) {
        let good = &look.facts.goods[ore.good];
        let weight = good.weight_t.max(1e-9);
        // Several ores can be sold as the same good: whoever has one does without the other.
        let same = |table: &Table<OreId, f64>| ores.iter().filter(|(_, o)| o.good == ore.good).map(|(o, _)| table[o]).sum::<f64>();
        // Whoever asks for coal asks for what is dug as black coal, and has never heard of the difference.
        let sold_as: Vec<(GoodId, f64)> = std::iter::once((ore.good, 1.0)).chain(as_it_is(look, ore.good)).collect();
        // Tonnes a year for which somebody would give something, and pounds for all of them, as every founder reckons (`works::demand`). What is dug fetches what is paid. What is lacking in
        // a town where some is sold is lacking at its old cost there, before the price climbed. Where nobody sells any it fetches what those would give who ask for it, from the part of them that
        // would take it at that ([`judging::would_pay`]): one who lacks a sack says nothing of what a thousand tonnes would fetch.
        let (mut lacking, mut worth) = (0.0, [0.0; 2]);
        if let Some(p) = crate::seen::price(look, ore.good) { worth = [same(&dug), same(&dug) * p / weight]; }
        for (t, _) in look.board.towns_alive() {
            let row = crate::row(&look.board.wares, t);
            for (good, part) in &sold_as {
                let Some(w) = row.get(look.facts.find.good_ware[*good].index()).filter(|w| w.lacking_here().is_some()) else { continue };
                let sold = w.price.and(w.went_for()).map(|p| (w.slow.map_or(p, |s| s.min(p)).to_f64(), 1.0));
                let Some((pounds, buys)) = sold.or_else(|| judging::would_pay(w.users_offer.map(Price::to_f64), w.was(cost::to_have(look, t, *good)))) else { continue };
                let tonnes = w.lacking_here().to_f64() * buys * part * 12.0 * weight;
                lacking += tonnes;
                worth = [worth[0] + tonnes, worth[1] + tonnes * pounds / (part * weight).max(1e-9)];
            }
        }
        let need = same(&dug) + lacking;
        let priced = (worth[0] > 0.0).then(|| worth[1] / worth[0]);
        let (price, need_t) = if need > 0.0 {
            let years = same(&sight) / need;
            let enough = look.given(&ENOUGH_YEARS);
            if years >= enough { continue; }
            let Some(price) = priced.or_else(|| by_its_use(k, look, ore.good).map(|u| u.0)) else { continue };
            // What is still in sight is dug first, so a new bed gets only what that leaves.
            (price, need * (1.0 - years / enough.max(1e-9)))
        } else {
            // Nobody has ever had any. Then it is worth what it would go into.
            if same(&sight) > 0.0 { continue; }
            match by_its_use(k, look, ore.good) { Some(u) => u, None => continue }
        };
        if price > 0.0 && need_t > 0.0 { out.push(Wanted { ore: id, price, need_t, known: std::mem::take(&mut known[id]) }); }
    }
    out
}

/// What a thing from the ground is sold as when nothing has been done to it but to pick it over, and how much of it goes into one of that: coal is dug as black coal, as
/// anthracite and as coking coal.
fn as_it_is<'a>(look: &Look<'a>, good: GoodId) -> impl Iterator<Item = (GoodId, f64)> + 'a {
    let facts = look.facts;
    facts.find.used_by[good].iter().map(|r| &facts.recipes[*r]).filter_map(move |r| {
        let only = r.at_home && !r.forbidden && r.takes.len() == 1 && r.makes.len() == 1 && r.wears.is_empty() && r.heat_mj <= 0.0 && r.knows.is_empty();
        only.then(|| (r.makes[0].0, r.takes[0].1 / r.makes[0].1.max(1e-9)))
    })
}

/// Pounds for a tonne of something that burns and that nobody sells yet, and the tonnes of it that would go in a year: whoever has a fire would give for it what the
/// same heat costs him in what he burns now. In the mean of the towns, by how much is burnt there. None where nothing is burnt
/// that it could stand in for.
fn by_its_fire(look: &Look, good: GoodId) -> Option<(f64, f64)> {
    let goods = &look.facts.goods;
    let mj = |g: GoodId| goods[g].burns.as_ref().map(|b| b.mj).filter(|mj| *mj > 0.0);
    let mut best: Option<(f64, f64)> = None;
    for (sold_as, part) in std::iter::once((good, 1.0)).chain(as_it_is(look, good)) {
        let Some(heat) = mj(sold_as) else { continue };
        let serves = |g: GoodId| goods[g].serves.iter().any(|a| goods[sold_as].serves.iter().any(|b| a.0 == b.0));
        let burnt: Vec<(WareId, f64)> = goods.ids().filter(|g| *g != sold_as && serves(*g)).filter_map(|g| Some((look.facts.find.good_ware[g], mj(g)?))).collect();
        let (mut coin, mut all) = (0.0, 0.0);
        for (t, _) in look.board.towns_alive() {
            let row = crate::row(&look.board.wares, t);
            let fires = burnt.iter().filter_map(|(ware, mj)| { let w = row.get(ware.index())?; Some((w.used.to_f64() * mj, w.going.or(w.slow)?.to_f64() / mj)) });
            let (used, least) = fires.filter(|f| f.0 > 0.0).fold((0.0, f64::INFINITY), |(used, least), (n, each)| (used + n, f64::min(least, each)));
            if used > 0.0 { (coin, all) = (coin + used * least, all + used); }
        }
        if all <= 0.0 { continue; }
        let tonne = heat / (goods[good].weight_t * part).max(1e-9);
        let one = (coin / all * tonne, all * 12.0 / tonne);
        if best.is_none_or(|b| one.0 > b.0) { best = Some(one); }
    }
    best
}

/// Pounds for a tonne of something nobody sells yet, by the best thing known to be made of
/// it, and the tonnes that one plant would take in a year; or by the fires in which it would be burnt.
fn by_its_use(k: &Knowing, look: &Look, good: GoodId) -> Option<(f64, f64)> {
    let made = made_of_it(k, look, good);
    let burnt = by_its_fire(look, good);
    made.into_iter().chain(burnt).max_by(|a, b| (a.0 * a.1).total_cmp(&(b.0 * b.1)))
}

fn made_of_it(k: &Knowing, look: &Look, good: GoodId) -> Option<(f64, f64)> {
    let weight = look.facts.goods[good].weight_t.max(1e-9);
    look.facts.find.used_by[good]
        .iter()
        .filter_map(|r| {
            let r = &look.facts.recipes[*r];
            if r.forbidden || !r.knows.iter().all(|i| k.ideas[*i].towns > 0) { return None; }
            let t = r.takes.iter().find(|x| x.0 == good)?.1 * weight;
            let made: f64 = r.makes.iter().filter_map(|(g, n)| Some(crate::seen::price(look, *g)? * n)).sum();
            (t > 0.0 && made > 0.0).then(|| (made * look.given(&ORE_IN_PRICE) / t, t * r.runs_a_year.max(1.0)))
        })
        .max_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)))
}

/// Share of the places with an ore in which a hole of this depth would reach it.
fn reached(f: &Formed, deep: f64) -> f64 {
    let [from, to] = f.depth_m;
    if to > from { ((deep - from) / (to - from)).clamp(0.0, 1.0) } else if deep >= from { 1.0 } else { 0.0 }
}

/// Of what lies in reach of a hole, only that which begins deeper than this has not been seen by whoever
/// ploughs, ditches and digs wells there. What of a planet's beds shows is settled by the same depth.
fn seen_to(ore: &facts::Ore) -> f64 { if ore.shows { land::SHOWS_TO_M } else { 0.0 } }

struct Hole { net: f64, ore: OreId, deep: f64, likely: f64, cost: f64, a_year: f64 }

fn consider(k: &Knowing, look: &Look, id: TractId, metres: &mut Vec<(TownId, Option<f64>)>) -> Option<(Plan, Boring)> {
    let tract = look.land.tracts.get(id)?;
    if !tract.into.is_empty() || tract.is_water() { return None; }
    let line = look.board.tracts.get(id)?;
    let town = line.market?;
    let at = tract.middle;
    if k.below.boring.iter().any(|b| b.at == at) { return None; }
    // Whoever holds most of it. Nobody bores in ground that is nobody's.
    let holder = tract
        .held
        .iter()
        .filter(|h| h.holder != Party::Nobody && h.what != Use::Way)
        .max_by(|a, b| a.m2.cmp(&b.m2).then(b.holder.cmp(&a.holder)))?
        .holder;
    let purse = look.books.purses_of(holder).into_iter().max_by(|a, b| look.books.can_pay(*a).cmp(&look.books.can_pay(*b)).then(b.cmp(a)))?;
    let has = look.books.can_pay(purse).to_f64();
    let asked = metres.iter().find(|m| m.0 == town).map(|m| m.1);
    let metre = match asked {
        Some(m) => m,
        None => {
            // A hundred metres at a time, so that nothing is lost in the least size.
            const AT_ONCE_M: f64 = 100.0;
            let m = look.facts.build(BOREHOLE).and_then(|b| cost::build(look, town, b, AT_ONCE_M)).map(|b| b.coin / AT_ONCE_M);
            metres.push((town, m));
            m
        }
    }?;
    let effects = &look.board.effects;
    let limit = effects.to(Some(town), "find.depth_m", None).unwrap_or(look.given(&HAND_BORER_M));
    // How far the signs can be trusted: not at all before anybody can read strata, and the
    // better the more is known.
    let telling = 1.0 - 1.0 / effects.times(Some(town), "find.chance", None).max(1.0);
    let below: Vec<(OreId, f64)> = k
        .below
        .hidden_under(look.land, at, limit)
        .into_iter()
        .filter(|b| !look.land.beds[*b].bed.shows)
        .filter_map(|b| Some((look.land.beds[b].bed.ore, look.land.lode_top_m(b, at)?)))
        .collect();
    // Owners differ in what they ask for waiting, each the same for life and in whatever he does.
    let asks = look.board.temper(holder).map_or_else(|| cost::patience_of(look, holder), |t| t.patience());
    let wait = maths::discount(asks, look.given(&MINE_WAITS)) * maths::annuity(asks, look.given(&MINE_RUNS));

    let mut best: Option<Hole> = None;
    for w in &k.below.wanted {
        let ore = &look.facts.ores[w.ore];
        let pit = w.price - line.reach as f64;
        let deepest = ore.formed.iter().map(|f| f.depth_m[1]).fold(0.0, f64::max).min(limit);
        if pit <= 0.0 || deepest < 1.0 { continue; }
        // Whoever has not heard of a find thinks no better of his own ground for it: the rush begins next door. A
        // dry hole says something only of the ground round it, and there everybody has seen the derrick.
        let near = w.known.iter().filter(|k| look.board.has_heard_of_bed(town, board::LivesOn::Property, k.0)).map(|k| k.1.far(at) / 1000.0).fold(f64::INFINITY, f64::min);
        let field = 1.0 + look.given(&LIKELIER_NEAR) * maths::exp(-near / look.given(&FIELD_KM).max(1e-6));
        let others: f64 = k.below.boring.iter().filter(|b| b.ore == w.ore).map(|b| b.likely as f64).sum();
        for part in [1.0 / 3.0, 2.0 / 3.0, 1.0] {
            let deep = deepest * part;
            let seen = seen_to(ore);
            let chances = |f: &Formed| f.share * (reached(f, deep) - reached(f, seen)).max(0.0);
            let before = (ore.formed.iter().map(chances).sum::<f64>() * field).clamp(0.0, 0.99);
            if before <= 0.0 { continue; }
            // What the holes round about have not gone into, of each way it could lie here.
            let unbored = |f: &Formed| {
                let across = (f.across_km2[0] + f.across_km2[1]) / 2.0 * 1.0e6;
                chances(f) * k.below.unbored(at, w.ore, across, seen.max(f.depth_m[0]), deep.min(f.depth_m[1]))
            };
            let left = ore.formed.iter().map(unbored).sum::<f64>() / ore.formed.iter().map(chances).sum::<f64>();
            let prior = before * left / (1.0 - before * (1.0 - left));
            let Some(usual) = ore.formed.iter().max_by(|a, b| chances(a).total_cmp(&chances(b))) else { continue };
            if prior <= 0.0 { continue; }
            // The ground looks promising or it does not. Where ore lies it does so more
            // often, by as much as the signs can be read; he reckons with just that.
            let false_signs = look.given(&FALSE_SIGNS).clamp(1e-6, 1.0 - 1e-6);
            let true_signs = telling + (1.0 - telling) * false_signs;
            let there = below.iter().any(|b| b.0 == w.ore && b.1 <= deep);
            let promising = look.luck(tract.key, "the look of the ground").who(ore.key).happens(if there { true_signs } else { false_signs });
            let odds = prior / (1.0 - prior) * if promising { true_signs / false_signs } else { (1.0 - true_signs) / (1.0 - false_signs) };
            let likely = odds / (1.0 + odds);

            let across_m2 = (usual.across_km2[0] + usual.across_km2[1]) / 2.0 * 1.0e6;
            let thick = (usual.thick_m[0] + usual.thick_m[1]) / 2.0;
            let bed_t = across_m2 * thick * ore.density * usual.grade[1];
            // He is paid for what comes from under his own land.
            let own = if across_m2 > 0.0 { (tract.area_m2 as f64 / across_m2).min(1.0) } else { 1.0 };
            let a_year = cost::royalty(look, w.ore) * pit * w.need_t.min(bed_t / look.given(&MINE_RUNS).max(1.0)) * own;
            let cost = metre * (deep + deep * deep / (2.0 * look.given(&TWICE_AT_M).max(1.0)));
            let net = likely * a_year * wait / (1.0 + others) - cost;
            if net > 0.0 && cost <= has && best.as_ref().is_none_or(|b| net > b.net) {
                best = Some(Hole { net, ore: w.ore, deep, likely, cost, a_year });
            }
        }
    }
    let h = best?;
    let cost = Coin::from_f64(h.cost);
    let plan = Plan {
        for_whom: holder,
        purse,
        town,
        what: ProjectWhat::Bore { at, deep_m: h.deep as f32 },
        plot: None,
        cost,
        a_year: Coin::from_f64(h.likely * h.a_year),
        own: cost,
        why: Said::new("knowing.bore.why").with(Arg::Ore(h.ore)).with(Arg::Number(h.likely, Unit::Share)),
    };
    Some((plan, Boring { since: look.day, ore: h.ore, likely: h.likely as f32, at, holder }))
}
