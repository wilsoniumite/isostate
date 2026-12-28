//! Why something that is asked for in vain is not made: of each way of making it what stops it here, and what
//! came of every thought that a founder gave it. For `iso-run wanted`; nothing in the game reads it.

use crate::Works;
use crate::demand::*;
use crate::found::{lacks, town_puts_in};
use crate::given::*;
use crate::memory::*;
use crate::mine;
use crate::overview::lodes_of;
use crate::prospect::*;
use crate::sums::*;
use base::*;
use board::Look;
use std::sync::Mutex;

/// One thought of somebody who looked about: what it was of, and what came of it.
#[derive(Clone, Debug, PartialEq)]
pub struct Thought {
    pub day: Day,
    pub town: TownId,
    pub good: GoodId,
    pub recipe: Option<RecipeId>,
    pub came: &'static str,
    /// Pounds: what it would cost and what is there, or what a measure costs and what it fetches.
    pub sums: [f64; 2],
}

static THOUGHTS: Mutex<Option<Vec<Thought>>> = Mutex::new(None);

/// From now on every thought of a founder is written down.
pub fn listen() { *THOUGHTS.lock().unwrap() = Some(Vec::new()); }

/// All that were written down since this was last asked, in an order that no thread decides.
pub fn thoughts() -> Vec<Thought> {
    let mut all = THOUGHTS.lock().unwrap().as_mut().map(std::mem::take).unwrap_or_default();
    all.sort_by(|a, b| (a.day, a.town, a.good, a.recipe, a.came).cmp(&(b.day, b.town, b.good, b.recipe, b.came)).then(a.sums[0].total_cmp(&b.sums[0])).then(a.sums[1].total_cmp(&b.sums[1])));
    all
}

pub(crate) fn note(look: &Look, town: TownId, good: GoodId, recipe: Option<RecipeId>, came: &'static str, sums: [f64; 2]) {
    if let Some(all) = THOUGHTS.lock().unwrap().as_mut() { all.push(Thought { day: look.day, town, good, recipe, came, sums }); }
}

impl Not {
    pub fn word(&self) -> &'static str {
        match self {
            Not::Lacks => "stuff or plant not to be had",
            Not::River => "river too weak",
            Not::Dear => "costs more than it fetches",
            Not::Few => "too few buyers for a plant",
            Not::Coin(..) => "no coin",
            Not::Step => "a step before it cannot be made",
            Not::Makers => "nobody makes the machines",
            Not::Closed => "the trade lets nobody in",
            Not::Small => "a shop for one family and not for a firm",
        }
    }
}

/// One way in which a good could be made in a town, and what stops it: a word for it and the rest in a line.
#[derive(Clone, Debug)]
pub struct Way {
    pub kind: &'static str,
    pub recipe: RecipeId,
    pub stops: String,
    pub says: String,
}

/// A plant that stands in a town, and hours of its hands in a week: with all it could do, as it wishes, and as it goes.
#[derive(Clone, Copy, Debug, serde::Serialize)]
pub struct Plant { pub id: WorksId, pub town: TownId, pub good: GoodId, pub recipe: RecipeId, pub count: u32, pub runs: [f64; 3], pub river: Option<ReachId>, pub hired: f64, pub hours: [f64; 3], pub lacks: Option<GoodId>, pub cold: bool, pub no_coin: bool, pub no_hands: bool, pub poor: bool }

/// What a plant has to turn its wheels with: how many are there and are wanted, and for how many weeks it has asked in vain. `must` is what
/// it goes by; otherwise it would do better with it than with what stands there.
#[derive(Clone, Copy, Debug)]
pub struct Drives { pub works: WorksId, pub town: TownId, pub recipe: RecipeId, pub good: GoodId, pub must: bool, pub there: f64, pub wants: f64, pub vain: u8 }

impl Works {
    pub fn engines(&self, look: &Look) -> Vec<Drives> {
        let lines = self.works.iter().filter(|(_, w)| w.stands()).flat_map(|(id, w)| w.lines.iter().filter(|l| l.cold.is_none()).map(move |l| (id, w, l)));
        lines.flat_map(|(id, w, l)| {
            l.sum.helps.iter().filter(|h| look.facts.goods[h.good].turns.is_some()).map(move |h| Drives {
                works: id, town: w.town, recipe: l.recipe, good: h.good, must: h.must, wants: h.wants,
                there: l.machines.iter().find(|m| m.good == h.good).map_or(0.0, |m| m.count),
                vain: w.shelf(h.good).map_or(0, |s| w.shelves[s].vain.min(255) as u8),
            })
        }).collect()
    }
    /// Every plant that stands, for whoever asks what holds it up.
    pub fn plants(&self, look: &Look) -> Vec<Plant> {
        let mut out = Vec::new();
        for (id, w) in self.works.iter().filter(|(_, w)| w.stands()) {
            let (want, have) = w.posts.iter().fold((0.0, 0.0), |a, p| (a.0 + p.want, a.1 + p.have));
            for l in &w.lines {
                let hours: f64 = l.sum.hands.iter().map(|h| h.1).sum();
                out.push(Plant {
                    id, town: w.town, good: l.main(look.facts), recipe: l.recipe, count: l.count, runs: [l.most(look.facts), l.wished, l.runs], river: w.river.map(|r| r.0), hired: if w.lines.len() == 1 { have } else { have / w.lines.len() as f64 }, hours: [l.most(look.facts) * hours, l.wished * hours, l.runs * hours], cold: l.cold.is_some(),
                    lacks: w.lacks.filter(|_| l.fed < 0.8), no_coin: w.free(look) < w.keeps(look) * 0.25, no_hands: have < 0.5 * want, poor: l.poor > 4,
                });
            }
        }
        out
    }
    /// Every way by which somebody here could make a good for sale, but for the benches at home.
    pub fn ways_to(&self, look: &Look, town: TownId, good: GoodId) -> Vec<Way> {
        let facts = look.facts;
        let mut out = Vec::new();
        // What stands here already and makes it.
        for id in self.works_in(town) {
            let w = &self.works[*id];
            for l in w.lines.iter().filter(|l| facts.recipes[l.recipe].makes.iter().any(|m| m.0 == good)) {
                let main = l.main(facts) == good;
                let s = w.shelf(good).map(|s| &w.shelves[s]);
                let hands: (f64, f64) = w.posts.iter().fold((0.0, 0.0), |a, p| (a.0 + p.want, a.1 + p.have));
                let stops = if !w.stands() || l.cold.is_some() { "stands cold" }
                    else if l.fed < 0.5 { "no stuff" }
                    else if w.free(look) < w.keeps(look) * 0.25 { "no coin" }
                    else if hands.1 < 0.5 * hands.0 { "no hands" }
                    else if l.poor > 4 { "a run does not pay" }
                    else if l.wished < 0.5 * l.most(facts) { "does not want to make more" }
                    else { "works" };
                out.push(Way {
                    kind: "stands",
                    recipe: l.recipe,
                    stops: match (stops, w.lacks) { ("no stuff", Some(g)) => format!("no stuff: {}", facts.goods[g].name), (s, _) => s.to_string() },
                    says: format!(
                        "{}{} x{}{}: wishes {:.2} and runs {:.2} of {:.2} a week, fed {:.2} able {:.2} poor {}; a run brings {:.2} of {:.2}; coin {:.0} of {:.0}, hands {:.0} of {:.0} hours; asks {:.4}, costs {:.4}, whole {:.4}",
                        facts.builds[l.build].name, if main { "" } else { " (beside)" }, l.count, if w.small { " small" } else { "" }, l.wished, l.runs, l.most(facts), l.fed, l.able, l.poor,
                        brings_now(l, w, look), l.sum.gross, w.free(look), w.keeps(look), hands.1, hands.0, s.map_or(0.0, |s| s.tag.to_f64()), l.sum.each, l.sum.full,
                    ),
                });
            }
        }
        let Some(home) = Place::town(look, town) else { return out };
        let key = look.board.towns[town].key;
        let mind = crate::found::temper(look, key).habit;
        let (coin, asks) = town_puts_in(look, town);
        let eye = Eye { all: self, look, mind, coin, asks: Some(asks), luck: look.luck(key, "who would be the first"), but: None, unheard: Vec::new(), hoped: Vec::new(), itself: look.given(&MAKES_ITSELF) as usize, far: false, alone: false };
        let plain = buyers(self, look, &mind, &home.towns, good, None);
        let of_new = if plain.best() > 0.0 { vec![plain] } else { who_would(self, look, &mind, &home.towns, good) };
        // A founder looks at some lodes of all that are known here, whichever catch his eye. So each way of digging is asked of those that it could dig.
        let over: Vec<(Place, Vec<RecipeId>)> = if facts.find.made_by[good].iter().all(|r| facts.recipes[*r].digs.is_none()) { Vec::new() } else {
            lodes_of(self, look, good, &home.towns).iter().filter_map(|(bed, t, at)| Place::over(self, look, *t, *bed, *at)).map(|p| { let ways = p.lode.as_ref().map_or(Vec::new(), |l| mine::ways_to_dig(look, p.town, l).into_iter().map(|w| w.0).collect()); (p, ways) }).collect()
        };
        for recipe in facts.find.made_by[good].iter().copied() {
            let r = &facts.recipes[recipe];
            if r.main() != good || r.at_home && r.digs.is_none() { continue; }
            let Some(build) = plant_of(look, recipe) else {
                let kind = r.plant.map_or("none", |b| if facts.builds[b].kind == facts::BuildKind::Farm { "farms" } else { "councils" });
                out.push(Way { kind, recipe, stops: "not for a founder".into(), says: String::new() });
                continue;
            };
            let kind = if r.digs.is_some() { "pit" } else { "found" };
            if plant_for(look, town, recipe).is_none() {
                let ideas: Vec<&str> = r.knows.iter().chain(&facts.builds[build].knows).filter(|i| !known(look, town, &[**i])).map(|i| facts.ideas[*i].name.as_str()).collect();
                out.push(Way { kind, recipe, stops: "not known".into(), says: ideas.join(", ") });
                continue;
            }
            let places: Vec<Place> = if r.digs.is_some() { over.iter().filter(|p| p.1.contains(&recipe)).take(3).map(|p| p.0.clone()).collect() } else { vec![home.clone()] };
            if places.is_empty() { out.push(Way { kind, recipe, stops: "no ore in reach".into(), says: String::new() }); continue; }
            if of_new.iter().all(|b| b.best() <= 0.0) { out.push(Way { kind, recipe, stops: "nobody seems to want it".into(), says: String::new() }); continue; }
            for place in &places {
                for b in &of_new {
                    let sizes = facts.builds[build].sizes;
                    let least = sizes[0].max(1e-6);
                    let each = |size: f64| run_of(look, place.town, recipe, size, r.runs_a_year * size * look.given(&USE), None, None, mind.patience, place.river_kw, false).map_or(f64::NAN, |x| x.each);
                    let said = weighed(&eye, place, b, recipe, build);
                    let least_a_month = least * r.runs_a_year * r.makes[0].1 * look.given(&USE) / 12.0;
                    let sum = format!(
                        "costs {:.4} small, {:.4} ordinary, fetches {:.4}; room for {:.2} a month at the least cost, the smallest plant makes {:.2}",
                        each(least), each(1.0f64.clamp(least, sizes[1].max(least))), b.best(), b.room(each(least).min(each(1.0f64.clamp(least, sizes[1].max(least))))), least_a_month
                    );
                    let (stops, more) = match &said {
                        Ok(p) => ("PAYS".to_string(), format!("; size {:.3}, {:.0} hands, bill {:.0}, back {:.2} a year, town would put in {:.0}", p.size, p.hands, p.outlay(), p.back, eye.could_pay(p.back))),
                        Err(Not::Coin(needs, has)) => (Not::Coin(0.0, 0.0).word().to_string(), format!("; needs {needs:.0}, town has {has:.0}")),
                        Err(Not::Lacks) => (Not::Lacks.word().to_string(), format!("; {}", lacks(look, town, recipe, build))),
                        Err(n) => (n.word().to_string(), String::new()),
                    };
                    out.push(Way { kind, recipe, stops, says: sum + &more });
                }
            }
        }
        out
    }

    /// Plants on their way that will make a good in a town: since when, and whether the builders have been called.
    pub fn on_the_way(&self, look: &Look, town: TownId, good: GoodId) -> Vec<(Day, Option<ProjectId>)> {
        self.works_in(town).iter().flat_map(|w| &self.works[*w].coming).filter(|c: &&Coming| look.facts.recipes[c.recipe].main() == good).map(|c| (c.since, c.project)).collect()
    }
}
