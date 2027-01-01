//! By which ways a thing is made: at a bench, in a plant, in a yard of the farms or behind a dam, what each costs, and how the makers of a country are
//! parted among them.
//!
//! What a run costs is asked of `cost`, how far a new way has got of `works`, and what can be made at home of `people`. Here they are held against
//! each other. Nobody plans a ring that eats what it makes, or a plant that would stand idle more than half of the time where anything else does the same for less.

use super::harvests::Harvests;
use super::{OldYear, Plan};
use base::*;
use board::{Households, Look, Takes, YearAsks};
use cost::{FIRST_WAGE, WAITING};
use facts::{BuildKind, Catalogue, Recipe, Task, Travels};
use rayon::prelude::*;
use works::USE;
use works::plan::{Fall, HARDLY, SHARPLY, fall_for, fires, gone_over, ideas_of, is_dam, known, of, plant_of, put};

/// One way of making a good in one town, by the run.
#[derive(Clone, Debug)]
pub(super) struct Way {
    pub(super) recipe: RecipeId,
    pub(super) place: Place,
    pub(super) takes: Vec<(GoodId, f64)>,
    pub(super) hours: Vec<(TradeId, f64)>,
    /// Pounds for a measure of the main thing, everything counted.
    pub(super) each: f64,
    /// Does what falls off beside it pay for all of it? Then that is what somebody takes for carrying it off, whatever goes into it.
    pub(super) paid_for: bool,
    /// Which part of all that is made here is made in this way. Where it `hangs` on something that only falls off beside
    /// something else that is as far as there is enough of that ([`OldYear::fed`]), and the shares of the others are among themselves.
    pub(super) share: f64,
    pub(super) hangs: bool,
    /// Turbines behind a wall: which valley, and measures a year that it gives. No more than that is made so, and as much of it
    /// as is wanted, for it was only built where it costs less than any other way.
    pub(super) dam: Option<(Fall, f64)>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Place { Home, Plant(BuildId), Yard(BuildId) }

/// What a thing is made of: of all that goes into a run, what weighs most.
pub(super) fn made_of(facts: &facts::Catalogue, recipe: RecipeId) -> Option<GoodId> {
    let weighs = |t: &(GoodId, f64)| facts.goods[t.0].weight_t * t.1;
    facts.recipes[recipe].takes.iter().max_by(|a, b| weighs(a).total_cmp(&weighs(b)).then(b.0.cmp(&a.0))).map(|t| t.0)
}

/// Measures a year under which the smallest plant for a way would stand idle more than half of the time.
pub(super) fn least_of(facts: &facts::Catalogue, way: &Way) -> f64 {
    let Place::Plant(b) = way.place else { return 0.0 };
    let r = &facts.recipes[way.recipe];
    facts.builds[b].sizes[0] * r.runs_a_year * r.makes[0].1 * 0.5
}

/// Does it work up a crop that is sour within days? Cane is cut in one month and sour in the next week. Whoever presses it works for some weeks of the year, and the plan
/// of a whole one cannot live by him: it had half a hundredweight of sugar a head in 1900, a fifth of all food, and lived
/// not a stalk of it came to a mill.
fn sours_first(facts: &Catalogue, r: &Recipe) -> bool {
    r.takes.iter().any(|t| facts.goods[t.0].spoils_a_day > books::FRESH[0] && facts.crops.rows().iter().any(|c| c.gives.first().is_some_and(|g| g.0 == t.0)))
}

/// The ways of making a good in a town, each with what it costs, everything counted, the cheapest first: at
/// somebody's bench, in a plant, or in a yard of the farms. None for what is only dug or grown.
///
/// What falls off beside it brings something in as far as somebody takes it (`taken`, by good). In the country of 1900 oil out of cotton
/// seed cost nothing once, since the cake that is left was sold, eleven times as much of it as the beasts could eat.
pub(super) fn ways_of(look: &Look, asks: &YearAsks, town: TownId, good: GoodId, taken: &[f64], harvests: &Harvests) -> Vec<Way> {
    let facts = look.facts;
    let common = facts.trades.iter().find(|(_, t)| t.usual_for.contains(&Task::Hauling)).map_or(look.given(&FIRST_WAGE), |(id, _)| cost::wage(look, town, id));
    let mut out: Vec<Way> = Vec::new();
    let mut dams: Vec<(RecipeId, BuildId)> = Vec::new();
    for id in &facts.find.made_by[good] {
        let r = &facts.recipes[*id];
        // Beasts are killed in the yards of the farms, which send meat, hides and tallow.
        let killed = |g: GoodId| facts.goods[g].travels == Travels::OnFoot || facts.herds.rows().iter().any(|h| h.good == g && !h.killed.is_empty());
        if r.takes.iter().any(|t| killed(t.0)) { continue; }
        if sours_first(facts, r) || r.forbidden || r.digs.is_some() || r.makes.is_empty() || r.main() != good || r.makes[0].1 <= 0.0 || !known(look, town, &r.knows) { continue; }
        let place = if asks.folk.at_a_bench(*id) {
            Place::Home
        } else if let Some(b) = plant_of(look, *id).filter(|b| known(look, town, &facts.builds[*b].knows)) {
            // What a river gives hangs on its valley, and is held against the others below.
            if is_dam(look, *id, b) { dams.push((*id, b)); continue; }
            Place::Plant(b)
        } else if let Some(b) = r.plant.filter(|b| r.runs_a_year > 0.0 && asks.land[town.index()].yards.iter().any(|y| y.0 == *id) && known(look, town, &facts.builds[*b].knows)) {
            Place::Yard(b)
        } else {
            continue;
        };
        let size = match place { Place::Home => 1.0, Place::Plant(b) | Place::Yard(b) => 1.0f64.clamp(facts.builds[b].sizes[0], facts.builds[b].sizes[1].max(facts.builds[b].sizes[0])) };
        let ask = cost::RunAsk { recipe: *id, town, runs_a_year: 0.0, size, skill: None, but: &[], patience: look.given(&WAITING), river_kw: 0.0, ground: None, only_run: false, has: &[], lacks: &[] };
        let Some(mut run) = cost::run(look, &ask) else { continue };
        if let Some(one) = run.fuel {
            let fires = fires(look, town, *id, size);
            if let Some((_, much, pounds, _)) = fires.iter().find(|f| f.0 == one).copied() {
                if let Some(t) = run.takes.iter_mut().find(|t| t.0 == one) { t.1 = (t.1 - much).max(0.0); }
                for (g, n, coin, part) in fires {
                    match run.takes.iter_mut().find(|t| t.0 == g) { Some(t) => t.1 += n * part, None => run.takes.push((g, n * part)) }
                    run.whole += (coin - pounds) * part;
                    run.each += (coin - pounds) * part / r.makes[0].1;
                }
                run.takes.retain(|t| t.1 > 0.0);
            }
        }
        // What is laid in at the harvest, and goes bad before it is worked up.
        let mut rots = 0.0;
        for (g, n) in &mut run.takes {
            let more = *n * (harvests.laid_in(*g, r.campaign_months) - 1.0);
            if more > 0.0 { (*n, rots) = (*n + more, rots + more * cost::to_have(look, town, *g).unwrap_or(0.0)); }
        }
        let in_vain: f64 = rots + r.makes[1..].iter().map(|(g, n)| n * cost::fetches(look, town, *g) * (1.0 - taken.get(g.index()).copied().unwrap_or(1.0))).sum::<f64>();
        let mut each = if in_vain > 0.0 { ((run.whole + in_vain) / r.makes[0].1).max(run.each) } else { run.each };
        if place == Place::Home {
            // Whoever makes it does all of it himself, in hours between meals that cost little, or in those of
            // somebody who has learnt it and would be paid for them elsewhere.
            let paid: f64 = run.hands.iter().map(|(t, h)| h * cost::wage(look, town, *t)).sum();
            run.hands = asks.folk.by_one(&run.hands);
            let worth: f64 = run.hands.iter().map(|(t, h)| h * asks.folk.at_home(look, *t, cost::wage(look, town, *t), common)).sum();
            each += (worth - paid) / r.makes[0].1;
        }
        if each.is_finite() && each > 0.0 { out.push(Way { recipe: *id, place, takes: run.takes, hours: run.hands, each, paid_for: run.whole + in_vain < run.each * r.makes[0].1 * 0.999, share: 0.0, hangs: false, dam: None }); }
    }
    out.sort_by(|a, b| a.each.total_cmp(&b.each).then(a.recipe.cmp(&b.recipe)));
    // Ways that differ only in what they do without are one: where stainless steel is to be had nobody
    // plans a second row of works without it.
    let mut seen: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    out.retain(|w| seen.insert(facts::load::kind_name(&facts.recipes[w.recipe].name)));
    let Some(least) = out.first().map(|w| w.each) else { return out };
    for w in &mut out { w.share = maths::pow(least / w.each, look.given(&SHARPLY)); }
    for (id, build) in dams {
        let Some(fall) = fall_for(look, town, id, build, least) else { continue };
        let r = &facts.recipes[id];
        let gives = fall.size * r.runs_a_year * r.makes[0].1 * look.given(&USE);
        out.push(Way { recipe: id, place: Place::Plant(build), takes: fall.run.takes.clone(), hours: fall.run.hands.clone(), each: fall.each, paid_for: false, share: 0.0, hangs: false, dam: Some((fall, gives)) });
    }
    out
}

/// Two towns may have found the same valley. It is the one's for whom it gives the most for its cost.
pub(super) fn one_dam_to_a_valley(ways: &mut [Vec<Vec<Way>>]) {
    /// Nearer than this two walls stand in one another's water.
    const APART_M: f64 = 3000.0;
    let mut all: Vec<(f64, usize, usize, Spot, ReachId)> = Vec::new();
    for (t, town) in ways.iter().enumerate() {
        for (g, list) in town.iter().enumerate() { all.extend(list.iter().filter_map(|w| w.dam.as_ref().map(|(f, _)| (w.each, t, g, f.gate, f.reach)))); }
    }
    all.sort_by(|a, b| a.0.total_cmp(&b.0).then((a.1, a.2).cmp(&(b.1, b.2))));
    let mut kept: Vec<(Spot, ReachId)> = Vec::new();
    for (_, t, g, gate, reach) in all {
        if kept.iter().any(|(at, r)| *r == reach || at.far(gate) < APART_M) { ways[t][g].retain(|w| w.dam.is_none()); } else { kept.push((gate, reach)); }
    }
}

/// Leaves out every way that takes as much of a thing as it makes, once all that goes into it is
/// followed down: zinc ore sorted out of lead ore that was sorted out of zinc ore. Priced by the
/// tonne each half of such a ring looks cheap, and a plan that went by it would grow without end.
pub(super) fn leave_out_rings(facts: &facts::Catalogue, ways: &mut [Vec<Way>]) {
    let goods = ways.len();
    // Each thing once, however many of the ways take it.
    let takes = |ways: &[Way]| -> Vec<(usize, f64)> {
        let all: f64 = ways.iter().map(|w| w.share).sum();
        let mut out = std::collections::BTreeMap::<usize, f64>::new();
        for w in ways { for (x, n) in &w.takes { *out.entry(x.index()).or_default() += n * w.share / all / facts.recipes[w.recipe].makes[0].1; } }
        out.into_iter().collect()
    };
    // Which goods lead back to themselves at all: those that are left when whatever takes none of the
    // others, and whatever none of the others takes, has been put aside.
    let mut edges: Vec<Vec<(usize, f64)>> = ways.iter().map(|w| takes(w)).collect();
    let mut in_ring: Vec<bool> = edges.iter().map(|e| !e.is_empty()).collect();
    loop {
        let mut taken = vec![false; goods];
        for g in (0..goods).filter(|g| in_ring[*g]) { for (x, _) in &edges[g] { taken[*x] = true; } }
        let less: Vec<usize> = (0..goods).filter(|g| in_ring[*g] && (!taken[*g] || edges[*g].iter().all(|(x, _)| !in_ring[*x]))).collect();
        if less.is_empty() { break; }
        for g in less { in_ring[g] = false; }
    }
    // Longer than any ring of real making.
    const STEPS: usize = 12;
    for g in 0..goods {
        if !in_ring[g] { continue; }
        let comes_back = |way: &Way| -> f64 {
            let mut now: Vec<(usize, f64)> = way.takes.iter().map(|(x, n)| (x.index(), n / facts.recipes[way.recipe].makes[0].1)).collect();
            let mut back = 0.0;
            for _ in 0..STEPS {
                let mut next = std::collections::BTreeMap::<usize, f64>::new();
                for (x, n) in now {
                    if x == g { back += n; continue; }
                    if !in_ring[x] || n < 1e-9 { continue; }
                    for (y, m) in &edges[x] { *next.entry(*y).or_default() += n * m; }
                }
                now = next.into_iter().collect();
                if back >= 1.0 || now.is_empty() { break; }
            }
            back
        };
        let keeps: Vec<bool> = ways[g].iter().map(|w| comes_back(w) < 1.0).collect();
        if keeps.iter().all(|k| *k) { continue; }
        let mut keeps = keeps.into_iter();
        ways[g].retain(|_| keeps.next().unwrap_or(true));
        edges[g] = takes(&ways[g]);
    }
}

/// What is new has not reached everybody, and each has come as far as he has and no further. Of all makers so many have the
/// cheapest way of all; of those who have not, so many the next, and only whom none of it has reached does as was always done
/// (`taking`). Each takes what costs him least of the ways he has, or one that costs about as little.
///
/// Whoever had not got the newest was once put back to the oldest. By that a third of the cotton of 1900 was spun
/// at the wheel, since a third of the mills had mules and no rings yet, and a quarter of a country lived by it.
pub(super) fn new_and_plain(look: &Look, town: TownId, ways: &mut [Way]) {
    let ideas = |w: &Way| ideas_of(look, w.recipe, match w.place { Place::Home => None, Place::Plant(b) | Place::Yard(b) => Some(b) });
    let new: Vec<Vec<IdeaId>> = ways.iter().map(ideas).collect();
    // The cheapest stands first.
    let plain = ways.iter().zip(&new).find(|w| w.1.is_empty()).map(|w| w.0.each);
    if plain.is_none() || new.iter().all(|i| i.is_empty()) { return; }
    let gone: Vec<f64> = ways.iter().zip(&new).map(|(w, ideas)| if ideas.is_empty() { 1.0 } else { gone_over(look, town, ideas, plain, w.each).clamp(0.0, 1.0) }).collect();
    let sharply = look.given(&SHARPLY);
    let (mut shares, mut have) = (vec![0.0f64; ways.len()], 0.0f64);
    for n in 0..ways.len() {
        let part = gone[n] - have;
        if part <= 0.0 { continue; }
        have = gone[n];
        let likes = |m: usize| maths::pow(ways[n].each / ways[m].each, sharply) * (gone[m] / gone[n]).min(1.0);
        let all: f64 = (n..ways.len()).map(likes).sum();
        for m in n..ways.len() { shares[m] += part * likes(m) / all; }
    }
    for (w, share) in ways.iter_mut().zip(shares) { w.share = share; }
}

/// Of the ways of making everything in each town (`ways`) those that are ways of the country, with the part of each. Tells by town and good how much of it comes by
/// those that stand (`stands`): all of it but on new land, where the works are left out.
pub(super) fn ways_of_the_country(look: &Look, ways: &mut [Vec<Vec<Way>>], falls_off: &[bool], new_land: bool, stands: impl Fn(&Way) -> bool + Sync) -> Vec<Vec<f64>> {
    let facts = look.facts;
    // What costs far more than the cheapest is no way of the country. But where the cheapest hangs on what falls off beside
    // something else, the others are held against one another alone, for most of the good will have to come by them.
    let (hardly, sharply) = (look.given(&HARDLY), look.given(&SHARPLY));
    let here = ways.par_iter_mut().enumerate().map(|(t, town)| {
        let common = |list: &mut Vec<Way>| {
            let Some(least) = list.first().map(|w| w.each) else { return };
            for w in list.iter_mut() { w.share = maths::pow(least / w.each, sharply); }
            new_and_plain(look, TownId::new(t), list);
            let all: f64 = list.iter().map(|w| w.share).sum();
            for w in list.iter_mut() { w.share /= all.max(1e-12); }
        };
        let mut dams: Vec<(usize, Way)> = Vec::new();
        for (g, list) in town.iter_mut().enumerate() {
            dams.extend(list.extract_if(.., |w| w.dam.is_some()).map(|w| (g, w)));
            for w in list.iter_mut() { w.hangs = made_of(facts, w.recipe).is_some_and(|g| falls_off[g.index()]); }
            let mut firm: Vec<Way> = if list.iter().any(|w| w.hangs) { list.iter().filter(|w| !w.hangs).cloned().collect() } else { Vec::new() };
            common(list);
            common(&mut firm);
            let most = |list: &[Way]| list.iter().map(|w| w.share).fold(0.0, f64::max);
            let (of_all, of_firm) = (most(list) * hardly, most(&firm) * hardly);
            let small: Vec<Way> = if firm.is_empty() { list.clone() } else { firm.clone() };
            if !firm.is_empty() { list.retain(|w| w.hangs); }
            list.retain(|w| w.share >= of_all);
            list.extend(firm.into_iter().filter(|w| w.share >= of_firm));
            // Where few live the great plants would stand idle. For them the best of the ways stays that does with much less, however
            // dear it is: four thousand people had a power station for a hundred thousand.
            let least = list.iter().map(|w| least_of(facts, w)).fold(f64::INFINITY, f64::min);
            if least.is_finite() && least > 0.0 && let Some(w) = small.into_iter().filter(|w| least_of(facts, w) < least * 0.5).min_by(|a, b| a.each.total_cmp(&b.each).then(a.recipe.cmp(&b.recipe))) { list.push(w); }
            list.sort_by(|a, b| a.each.total_cmp(&b.each).then(a.recipe.cmp(&b.recipe)));
        }
        let here = town.iter_mut().map(|list| {
            let all: f64 = list.iter().map(|w| w.share).sum();
            list.retain(&stands);
            if all > 0.0 { list.iter().map(|w| w.share).sum::<f64>() / all } else { 1.0 }
        }).collect();
        leave_out_rings(facts, town);
        if !new_land { for (g, w) in dams { town[g].push(w); } }
        here
    }).collect();
    one_dam_to_a_valley(ways);
    here
}

/// What a plant of size 1 wears away in a year, each part made anew by what is cheapest to own.
/// Whoever minds it is counted with its runs. None for what is no plant.
pub(super) fn wears(look: &Look, town: TownId, build: BuildId) -> Option<Takes<f64>> {
    let b = &look.facts.builds[build];
    if !matches!(b.kind, BuildKind::Plant | BuildKind::Mine | BuildKind::Shop | BuildKind::Office | BuildKind::Water | BuildKind::Farm) { return None; }
    let price = |g: GoodId| cost::to_have(look, town, g).unwrap_or(f64::INFINITY);
    let mut out = Takes::default();
    for part in b.parts.iter().filter(|p| p.years > 0.0) {
        let a_year = |w: &facts::PartWay| {
            let goods: f64 = w.goods.iter().map(|(g, a)| a * price(*g)).sum();
            (goods + w.hours.iter().map(|h| h.hours * cost::wage(look, town, h.trade)).sum::<f64>()) / cost::lasts(look.facts, part, w)
        };
        let Some(way) = part.ways.iter().filter(|w| known(look, town, &w.knows)).min_by(|x, y| a_year(x).total_cmp(&a_year(y))) else { continue };
        let years = cost::lasts(look.facts, part, way);
        for (g, a) in &way.goods { put(&mut out.goods, *g, a / years); }
        for h in &way.hours { put(&mut out.hours, h.trade, h.hours / years); }
    }
    Some(out)
}

impl OldYear {
    /// For every way of making something at a bench at home: the hours of a run as one pair of hands does it,
    /// counted at what they are paid for hire.
    pub fn at_home(&self, look: &Look, folk: &dyn Households) -> Vec<(RecipeId, TradeId, f64)> {
        let wage = |k: TradeId| cost::wage(look, TownId(0), k);
        let common = look.facts.trades.iter().find(|(_, t)| t.usual_for.contains(&Task::Hauling)).map_or(look.given(&FIRST_WAGE), |(id, _)| wage(id));
        let one = |(id, r): (RecipeId, &facts::Recipe)| {
            let hours: Vec<(TradeId, f64)> = r.hours.iter().map(|h| (h.trade, h.hours)).collect();
            let (k, h) = folk.by_one(&hours).into_iter().next()?;
            folk.at_a_bench(id).then(|| (id, k, h * folk.at_home(look, k, wage(k), common) / wage(k).max(1e-12)))
        };
        look.facts.recipes.iter().filter_map(one).collect()
    }
}

impl Plan<'_> {
    /// Nobody presses seed that is not there. Whatever only falls off beside something else is shared among the ways that take it, and what
    /// they cannot make of it is made in another way.
    ///
    /// By its price such a thing says nothing of how little of it there is: the seed that a gin leaves over is worth some part of the cotton. So
    /// the country of 1900 pressed four fifths of its oil out of cotton seed, of which it had a tenth, and a quarter of all that people
    /// meant to eat was in that oil. Its current came of diesel that nobody had boiled out of anything.
    pub(super) fn ration(&mut self) {
        let there = self.y.there(self.asks);
        let need = |g: usize| self.y.need.iter().map(|t| t[g]).sum::<f64>();
        let part: Vec<f64> = (0..there.len()).map(|g| if self.falls_off[g] { (there[g] / need(g).max(1e-9)).clamp(0.05, 4.0) } else { f64::INFINITY }).collect();
        for (n, fed) in self.y.fed.iter_mut().enumerate() {
            let Some(least) = made_of(self.look.facts, RecipeId::new(n)).map(|g| part[g.index()]).filter(|p| p.is_finite()) else { continue };
            *fed = (*fed * maths::sqrt(least)).clamp(1e-9, 1.0);
        }
    }

    /// Of everything that can only fall off beside something else and is parted among those who make a thing of it ([`Plan::ration`]): at how many times its price they
    /// would as soon make their thing in another way, or buy it where it is made for less. Whoever only wants a fire goes by its price, so what burns is not among them.
    pub(super) fn rationed(&self) -> Vec<(GoodId, f64)> {
        let look = self.look;
        (0..self.falls_off.len()).filter(|g| self.falls_off[*g] && self.look.facts.goods[GoodId::new(*g)].burns.is_none()).filter_map(|g| {
            let good = GoodId::new(g);
            let (mut sum, mut towns, mut fed) = (0.0, 0.0, 0.0f64);
            for (t, ways) in self.ways.iter().enumerate() {
                let price = self.price(t, good);
                if price <= 0.0 { continue; }
                let worth = |(makes, list): (usize, &Vec<Way>)| {
                    let other = list.iter().filter(|w| !w.hangs).map(|w| w.each).fold(f64::INFINITY, f64::min);
                    let other = if other.is_finite() && self.travels(makes) { other.min(self.price(t, GoodId::new(makes))) } else { other };
                    let by = list.iter().filter(|w| w.hangs && made_of(look.facts, w.recipe) == Some(good) && other.is_finite());
                    by.filter_map(|w| { let n = of(&w.takes, good); (n > 0.0).then(|| (1.0 + (other - w.each) * look.facts.recipes[w.recipe].makes[0].1 / (n * price), self.y.fed[w.recipe.index()])) }).max_by(|a, b| a.0.total_cmp(&b.0))
                };
                if let Some((times, gets)) = ways.iter().enumerate().filter_map(worth).max_by(|a, b| a.0.total_cmp(&b.0)) { (sum, towns, fed) = (sum + times.clamp(0.1, 10.0), towns + 1.0, fed.max(gets)); }
            }
            (towns > 0.0 && fed < 0.95).then(|| (good, sum / towns))
        }).collect()
    }

    /// Measures of a good that can be made in a town in a year: without end in plants and at benches, but
    /// not of what a yard of its farms takes from nature.
    pub(super) fn could(&self, t: usize, g: usize) -> f64 {
        if self.ways[t][g].iter().any(|w| w.dam.is_none() && !matches!(w.place, Place::Yard(_))) { return f64::INFINITY; }
        let gives = |y: &(RecipeId, ByYear<f64>)| { let r = &self.look.facts.recipes[y.0]; if r.main().index() == g { y.1.0 * r.makes[0].1 } else { 0.0 } };
        self.asks.land[t].yards.iter().map(gives).fold(0.0, f64::max)
    }

    /// Measures a year under which the smallest plant for a way would stand idle more than half of
    /// the time.
    pub(super) fn least(&self, way: &Way) -> f64 { least_of(self.look.facts, way) }

    /// What a measure costs in a plant that has to live by making so few of them, standing idle for the rest of the year.
    fn for_so_few(&self, way: &Way, much: f64) -> f64 { way.each * (self.least(way) / much.max(f64::MIN_POSITIVE)).max(1.0) }

    /// What is made of a good in a town, parted among the ways of making it. One that would hardly
    /// keep its plant busy leaves its part to the others, unless it costs less than they do even so: first that which has least of it, and of two alike the dearer.
    ///
    /// A press that stood idle more than half of the time once left every book to those who copy them by hand, at thirty times the price, and at that price nobody
    /// asked for enough books to keep a press busy.
    pub(super) fn parts(&self, t: usize, g: usize, much: f64) -> Vec<(&Way, f64)> {
        let (dams, mut list): (Vec<&Way>, Vec<&Way>) = self.ways[t][g].iter().partition(|w| w.dam.is_some());
        // The river first: it is there day and night.
        let mut out: Vec<(&Way, f64)> = Vec::new();
        let mut much = much;
        for w in dams {
            let gives = w.dam.as_ref().map_or(0.0, |d| d.1).min(much);
            if gives < self.least(w) { continue; }
            much -= gives;
            out.push((w, gives));
        }
        if list.is_empty() || much <= 0.0 { return out; }
        loop {
            let sum = |hangs: bool| list.iter().filter(|w| w.hangs == hangs).map(|w| if hangs { w.share * self.y.fed[w.recipe.index()] } else { w.share }).sum::<f64>();
            let (hang, firm) = (sum(true), sum(false));
            let of_hang = if firm > 0.0 { hang.min(1.0) } else { 1.0 };
            let part = |w: &Way| if w.hangs { w.share * self.y.fed[w.recipe.index()] / hang.max(f64::MIN_POSITIVE) * of_hang } else { w.share / firm.max(f64::MIN_POSITIVE) * (1.0 - of_hang) };
            // The one goes first that has least of it, the dearer of two.
            // For whom another would make it for less, with what he makes already.
            let leaves = |n: usize| { let has = part(list[n]); (0..list.len()).filter(|m| *m != n).any(|m| self.for_so_few(list[m], much * (part(list[m]) + has)) <= self.for_so_few(list[n], much * has)) };
            match (0..list.len()).filter(|n| much * part(list[*n]) < self.least(list[*n]) && leaves(*n)).min_by(|a, b| part(list[*a]).total_cmp(&part(list[*b])).then(b.cmp(a))) {
                Some(n) if list.len() > 1 => { list.remove(n); }
                _ => { out.extend(list.iter().map(|w| (*w, much * part(w)))); return out; }
            }
        }
    }

    /// Pounds for a measure of a good where so much of it is made in a town, on the mean of the ways that are gone there. Never where nobody knows how.
    pub(super) fn costs_in(&self, t: usize, g: usize, much: f64) -> f64 {
        let (sum, all) = self.parts(t, g, much).iter().fold((0.0, 0.0), |s, (w, n)| (s.0 + w.each * n, s.1 + n));
        if all > 0.0 { sum / all } else { f64::INFINITY }
    }

    /// What a measure of each good costs in each town by the ways in which this plan makes it: the mean of them all, each by how much comes that way, so that whoever makes it has
    /// his costs and no more. Current out of a dam costs next to nothing, and there is only so much of it, so its price is made by those who burn coal; whoever lives by the cheaper
    /// way has the difference. What is sent from town to town costs the same in all of them, and the rest what it costs where it is used. What nobody makes yet costs
    /// what the cheapest way would. What a hall sells ([`board::Sold`]) is one of those ways: when it was left out the water of a town with
    /// pumps at work stood at what carriers ask for it by the pail, ten times as much, and hardly anybody opened a tap. Nought for what nobody here knows how to make.
    ///
    /// The first prices once went by the cheapest way that was known in any town, as if there were as much as one likes of all that goes into it, and nobody heard what the plan
    /// itself made it for. Paper stood at a pound, by the wood pulp that one town knew, while the others made it of hemp at thirteen thousand pounds and wanted more hemp at any price.
    ///
    /// Whoever reckons for the first time takes each thing at what it costs where enough of it is bought: at the price of a copyist nobody asks for so many books that one could see
    /// whether a press would live.
    ///
    /// Beside it stands what goes into a measure of each, on the mean of the country. What falls off beside it is heard of a round later and not at once: indium pays for the zinc
    /// beside it and the zinc for the indium, 25,000 measures of the one for each of the other, and followed round at once nothing would make that less each time.
    pub(super) fn costs(&self) -> (Vec<Vec<f64>>, Vec<Vec<(GoodId, f64)>>) {
        let (towns, facts) = (self.towns(), self.look.facts);
        let first = self.y.costs.iter().all(|t| t.iter().all(|x| *x <= 0.0));
        let one = |g: usize| {
            // By each way that is gone: pounds and measures.
            let gone: Vec<Vec<(&Way, f64)>> = (0..towns).map(|t| {
                let much = if first || self.felled[g] > 0.0 { 0.0 } else { self.y.make[t][g] };
                let mut parts = if much > 0.0 { self.parts(t, g, much) } else { Vec::new() };
                if parts.iter().any(|p| p.0.dam.is_none()) { parts.retain(|p| p.0.dam.is_none()); }
                parts
            }).collect();
            let could: Vec<Option<&Way>> = self.ways.iter().map(|t| t[g].iter().min_by(|a, b| a.each.total_cmp(&b.each))).collect();
            // And by the halls: pounds for one, and measures.
            let halls: Vec<Option<(f64, f64)>> = self.asks.sold.iter().zip(&self.y.halls).map(|(sold, n)| {
                let (sum, all) = sold.iter().filter(|s| s.good.index() == g).fold((0.0, 0.0), |x, s| (x.0 + s.each * s.much.0, x.1 + s.much.0));
                (all > 0.0).then(|| (sum / all, if first { 0.0 } else { n[g] }))
            }).collect();
            // Whoever has a plant and few customers asks for it what those who need none would ask at the most. Where nobody can do without one nobody reckons with that.
            let benches: Vec<bool> = self.ways.iter().map(|t| t[g].iter().any(|w| self.least(w) <= 0.0)).collect();
            let gone: Vec<Vec<(&Way, f64, f64)>> = gone.into_iter().zip(&benches).map(|(p, bench)| p.into_iter().map(|(w, n)| (w, n, if *bench { self.for_so_few(w, n) } else { w.each })).collect()).collect();
            let mean = |parts: &mut dyn Iterator<Item = &(&Way, f64, f64)>| { let (sum, all) = parts.fold((0.0, 0.0), |s, (_, n, each)| (s.0 + each * n, s.1 + n)); (all > 0.0).then(|| sum / all) };
            let best = could.iter().flatten().min_by(|a, b| a.each.total_cmp(&b.each)).copied();
            let Some(country) = mean(&mut gone.iter().flatten()).or(best.map(|w| w.each)) else { return (vec![0.0; towns], Vec::new()) };
            let in_town = |t: usize| {
                let (made, much) = (mean(&mut gone[t].iter()), gone[t].iter().map(|p| p.1).sum::<f64>());
                let Some((each, n)) = halls[t] else { return made.or(could[t].map(|w| w.each)).unwrap_or(country) };
                if much + n > 0.0 { (made.unwrap_or(0.0) * much + each * n) / (much + n) } else { could[t].map_or(each, |w| w.each.min(each)) }
            };
            let here = (0..towns).map(|t| if self.travels(g) { country } else { in_town(t) }).collect();
            let all: Vec<(&Way, f64, f64)> = if gone.iter().all(|p| p.is_empty()) { best.map(|w| (w, 1.0, w.each)).into_iter().collect() } else { gone.into_iter().flatten().collect() };
            let (mut goes_in, much) = (Vec::new(), all.iter().map(|p| p.1).sum::<f64>());
            for (w, n, _) in all.into_iter().filter(|p| !p.0.paid_for) {
                let makes = &facts.recipes[w.recipe].makes;
                let runs = n / much / makes[0].1;
                for (x, n) in &w.takes { put(&mut goes_in, *x, n * runs); }
            }
            (here, goes_in)
        };
        let (costs, goes_in): (Vec<Vec<f64>>, Vec<_>) = facts.goods.ids().map(|g| g.index()).collect::<Vec<_>>().into_par_iter().map(one).unzip();
        ((0..towns).map(|t| costs.iter().map(|g| g[t]).collect()).collect(), goes_in)
    }
}
