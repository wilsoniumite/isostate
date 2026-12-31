//! Sicknesses that go from town to town, and the news of them and of hunger.
//!
//! Now and then a fever breaks out where many people live close together. It lasts for some
//! weeks, and travels as people and goods do: along the roads, the canals and the railways, soon
//! to a town a day away, seldom over the mountains; and where a railway has made a day out of a
//! week, sooner. Those who have lived through it are safe for some years, so it burns out by
//! itself and comes again with the children who have never had it.
//!
//! There are several (`facts/people/sicknesses.toml`), and what stops one does not stop another.
//! What goes by the pump ends with clean water and drains. What goes from mouth to mouth does not
//! care about either, and is held off by a vaccine where people have had it. An antibiotic
//! stops neither, and saves most of those who lie ill.
//!
//! **Hunger and fever go together** (`by_hunger`). Where many go hungry a fever begins sooner, in
//! clothes that nobody has the strength to boil; it finds bodies that cannot fight it; and those who
//! take to the roads for bread carry it from town to town ([`brought`]). Of those who died in the
//! Irish famine about half died of such fevers and few of hunger itself.
//!
//! **Whoever comes from the country** has not had what the town had as a child, and is struck like
//! one ([`crate::memory::Means::fresh`]).

use crate::given::*;
use crate::group::Group;
use crate::town::{Ctx, Out, Town};
use crate::{cures, dying};
use base::*;
use board::{Happening, Thing, What};
use serde::{Deserialize, Serialize};

/// One sickness in one town.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct Fever {
    /// How bad it is now, 0 to 1.
    pub now: f64,
    /// The share of the town that had it and is safe.
    pub immune: f64,
    /// The share that a vaccine keeps from it.
    pub held: f64,
    /// The town has been told that it is here, and when it last was. A sickness that comes back within
    /// the year is no news.
    pub told: bool,
    pub news: Option<Day>,
}

impl Fever {
    fn open(&self) -> f64 { (1.0 - self.immune) * (1.0 - self.held) }
    /// A week more, and so many more have had it.
    fn meets(&mut self, about: f64) { self.immune = (self.immune + 0.12 * self.now * about.max(0.2) * (1.0 - self.held)).min(1.0); }
    /// What is left of it after a week, where nobody starves.
    fn burns_out(&self) -> f64 { 1.0 - (1.0 - self.open()) * 0.6 }
    fn wears_off(&mut self, safe_years: f64) { self.immune *= 1.0 - 7.0 / (rate::YEAR * safe_years.max(0.1)); }
}

/// How often in a year it begins by itself where nobody has had it.
fn by_itself(ctx: &Ctx, s: &facts::Sickness, people: f64, crowd: f64, about: f64) -> f64 { ctx.given(&FEVERS) * s.often * people / 10_000.0 * crowd * about * (1.0 - s.by_hunger) }

/// The fevers that a town had before anybody looked, and who is safe from the next one by them: the same weeks as everywhere else,
/// over three times as many years as one is safe, with the town as it is today and without what other towns and hunger sent. On the first
/// day nobody had ever had one, in a country that had stood for centuries, and the first years of 1950 lost five in a thousand by it.
fn lived_through(ctx: &Ctx, town: &Town, people: f64, crowd: f64, had: &[f64]) -> Vec<Fever> {
    let luck = ctx.luck(town.key, "fevers before the first day");
    ctx.look.facts.sicknesses.iter().enumerate().map(|(n, s)| {
        let (luck, about) = (luck.nth(n as i64), goes_about(town, s.by_water));
        let mut f = Fever { held: if holds(ctx, town, s) { s.held_by.and_then(|g| cures::place(ctx.kit, g)).map_or(0.0, |n| had[n]) } else { 0.0 }, ..Fever::default() };
        for week in 0..(3.0 * s.safe_years * rate::WEEKS_IN_YEAR) as i64 {
            f.wears_off(s.safe_years);
            if f.now <= 0.0 && luck.why("begins").nth(week).happens(by_itself(ctx, s, people, crowd, about) * f.open() * rate::WEEK_IN_YEARS) { f.now = luck.why("how bad").nth(week).between(0.3, 1.0); }
            if f.now <= 0.0 { continue; }
            f.meets(about);
            f.now *= f.burns_out();
            if f.now < 0.03 { f.now = 0.0; }
        }
        Fever { now: 0.0, ..f }
    }).collect()
}

/// How far foul water carries it here beside a town with neither main nor drain, and how far it
/// goes at all. What people do for themselves once they know why (`deaths.crowding`) counts for
/// the water: they boil it.
fn goes_about(town: &Town, by_water: f64) -> f64 { by_water * dying::foul(town) * town.times.crowding + 1.0 - by_water }

/// How much likelier the young, the grown and the old of a group die of what goes about now, as a
/// share of the dangers of a quiet year.
pub(crate) fn kills(ctx: &Ctx, town: &Town, g: &Group) -> [f64; 3] {
    let mut out = [0.0; 3];
    let short = (1.0 - g.means.body as f64).max(0.0);
    for (s, f) in ctx.look.facts.sicknesses.iter().zip(&town.fevers) {
        if f.now <= 0.0 { continue; }
        let has = |good: Option<GoodId>| good.and_then(|g| cures::place(ctx.kit, g)).map_or(0.0, |n| cures::reach(ctx, g, n));
        let held = if holds(ctx, town, s) { has(s.held_by) } else { 0.0 };
        // It cures from the day somebody here knows how to make or to give it: before that nobody
        // has any.
        let left = (1.0 - held) * (1.0 - ctx.given(&CURED) * has(s.cured_by));
        // Whoever has never met it is struck like a child.
        let fresh = g.means.fresh as f64;
        let hits = s.hits.map(|n| maths::lerp(n, n.max(s.hits[0]), fresh));
        // A fever of the hungry strikes the hungry.
        let weak = 1.0 - s.by_hunger + s.by_hunger * (ctx.given(&FED_FALL_ILL) + ctx.given(&HUNGER_WEAKENS) * short);
        // And any fever those who lie in the wet.
        let weak = weak * (1.0 + (1.0 - g.roofed()) * (ctx.given(&WET_WEAKENS) - 1.0));
        for (all, hits) in out.iter_mut().zip(hits) { *all += ctx.given(&FEVER_KILLS) * f.now * hits * left * weak; }
    }
    out
}

fn holds(ctx: &Ctx, town: &Town, s: &facts::Sickness) -> bool {
    s.held_by.is_some() && s.held_from.is_none_or(|i| town.id.index() < ctx.look.board.known.rows() && ctx.look.board.knows(town.id, i))
}

pub(crate) fn week(ctx: &Ctx, town: &mut Town, groups: &[Group], out: &mut Out) {
    let luck = ctx.luck(town.key, "fever");
    // Those who live in the streets. Whoever farms round the town comes on market days.
    let people = ctx.look.board.towns[town.id].people as f64;
    let crowd = town.crowd / (town.crowd + ctx.given(&CROWDED));
    let had = cures::reach_in(ctx, groups);
    let all = &ctx.look.facts.sicknesses;
    if town.fevers.is_empty() {
        // On the evening on which a country is laid out nobody has measured its streets yet, and where nobody lives close together no fever
        // begins: reckoned on that evening nobody in any town had ever had one.
        if town.crowd <= 0.0 { return; }
        town.fevers = lived_through(ctx, town, people, crowd, &had);
    }
    town.fevers.resize(all.len(), Fever::default());
    for (n, s) in all.iter().enumerate() {
        let luck = luck.nth(n as i64);
        let mut f = town.fevers[n];
        f.wears_off(s.safe_years);
        f.held = if holds(ctx, town, s) { s.held_by.and_then(|g| cures::place(ctx.kit, g)).map_or(0.0, |n| had[n]) } else { 0.0 };
        let about = goes_about(town, s.by_water);
        // What another town sent is here already ([`travels`]).
        let came = f.now > 0.0;
        if !came {
            // The more people, the likelier that it begins among them.
            // A fever of the hungry begins among the hungry, wherever they live.
            let starve = town.face.hungry * town.face.people / 1000.0;
            let a_year = (by_itself(ctx, s, people, crowd, about) + ctx.given(&HUNGER_BREEDS) * s.often * starve * s.by_hunger) * f.open();
            if luck.why("begins").happens(a_year * rate::WEEK_IN_YEARS) { f.now = luck.why("how bad").between(0.3, 1.0); }
        }
        if f.now > 0.0 {
            if !f.told && f.news.is_none_or(|d| ctx.day - d > calendar::DAYS_IN_YEAR) {
                out.tray.tell(news(ctx, town, s, f.now, people, came));
                f.news = Some(ctx.day);
            }
            f.told = true;
            travels(ctx, town, n, s, f.now * (1.0 + s.by_hunger * ctx.given(&HUNGER_SPREADS) * town.face.hungry), out);
            // It finds fewer every week who have not had it.
            f.meets(about);
            // While people starve there are always more whom it finds: a fever of hunger ends with
            // the hunger.
            f.now *= maths::lerp(f.burns_out(), 1.0, s.by_hunger * (town.face.hungry / ctx.given(&HUNGER_HOLDS)).min(1.0));
            if f.now < 0.03 { (f.now, f.told) = (0.0, false); }
        }
        town.fevers[n] = f;
    }
}

/// On the road. A town three hours away meets it within weeks.
fn travels(ctx: &Ctx, town: &Town, n: usize, s: &facts::Sickness, now: f64, out: &mut Out) {
    let Some(routes) = ctx.look.board.routes.get(town.id) else { return };
    let luck = ctx.luck(town.key, "a fever travels").who(s.key);
    for (id, route) in routes.people.iter() {
        let (Some(route), Some(face)) = (route, ctx.faces.get(id.index())) else { continue };
        let there = face.fevers.get(n).copied().unwrap_or_default();
        if id == town.id || !face.alive || there.now > 0.0 || route.hours > 200.0 { continue; }
        let near = maths::exp(-(route.hours as f64) / 12.0);
        let likely = ctx.given(&FEVER_TRAVELS) * now * near * (face.people / (face.people + 5000.0)) * there.open();
        if luck.nth(id.0 as i64).happens(likely) { out.fevers.push((id, n, now.min(1.0) * 0.9)); }
    }
}

/// So many people came into a town from one where fevers go about. Some of them carry one. And those
/// who have not met the town's own fevers make it that much readier for the next.
pub(crate) fn brought(look: &board::Look, from: &[Fever], into: &mut Town, n: f64, fresh: f64, luck: Chance) {
    let people = into.face.people.max(n).max(1.0);
    for (i, f) in into.fevers.iter_mut().enumerate() {
        f.immune *= people / (people + n * fresh);
        let there = from.get(i).map_or(0.0, |f| f.now);
        let carried = 1.0 - maths::exp(-n * there * look.given(&CARRY_IT) * look.facts.sicknesses[i].by_hunger);
        if f.now <= 0.0 && there > 0.0 && luck.nth(i as i64).happens(carried * f.open()) { f.now = 0.5 * there; }
    }
}

fn news(ctx: &Ctx, town: &Town, s: &facts::Sickness, now: f64, people: f64, came: bool) -> Happening {
    let why = if s.by_hunger > 0.5 && came { "people.sickness.brought" } else if s.by_hunger > 0.5 { "people.sickness.hunger" } else if s.by_water > 0.5 && town.water.min(town.drains) < 0.3 { "people.sickness.water" } else if !came { "people.sickness.began" } else if town.crowd > ctx.given(&CROWDED) { "people.sickness.crowded" } else { "people.sickness.road" };
    Happening {
        day: ctx.day,
        what: What::Sickness,
        of: vec![Thing::Town(town.id)],
        at: Some(ctx.look.board.towns[town.id].middle),
        said: Said::new("people.sickness").with(Arg::Town(town.id)).with(Arg::Phrase(word(s))),
        because: Some(Said::new(why).with(if why == "people.sickness.hunger" { Arg::Number(town.face.hungry, Unit::Share) } else { Arg::Number(town.crowd, Unit::PerSquareKm) })),
        weight: (now * people / 5000.0) as f32,
    }
}

/// What a sickness is called.
pub(crate) fn word(s: &facts::Sickness) -> Word { Word::from(format!("sickness.{}", s.name)) }

/// Tells of hunger when it begins in a town, with what is short.
pub(crate) fn hunger_news(ctx: &Ctx, town: &mut Town, groups: &[Group], out: &mut Out) {
    let hungry = town.face.hungry;
    if hungry < ctx.given(&HUNGER_TOLD) * 0.5 {
        town.hungry_since = None;
        return;
    }
    if hungry < ctx.given(&HUNGER_TOLD) || town.hungry_since.is_some() {
        return;
    }
    town.hungry_since = Some(ctx.day);
    let people: f64 = groups.iter().map(|g| g.heads() as f64).sum();
    let because = ctx.kit.food.and_then(|w| why_hungry(ctx, town, groups, w));
    out.tray.tell(Happening {
        day: ctx.day,
        what: What::Hunger,
        of: vec![Thing::Town(town.id)],
        at: Some(ctx.look.board.towns[town.id].middle),
        said: Said::new("people.hunger").with(Arg::Town(town.id)).with(Arg::Number(hungry * people, Unit::Count)),
        because,
        weight: (hungry * people / 500.0) as f32,
    });
}

/// What is lacking where people go hungry: food, and then coin for it. First how long all that lies in the stores of
/// the town and its land would last, whoever it belongs to; then whether what people mostly eat has grown dear; then
/// whether there is no work to buy it with. A pound of tallow at a mad price has starved nobody.
fn why_hungry(ctx: &Ctx, town: &Town, groups: &[Group], food: usize) -> Option<Said> {
    let line = |good: GoodId| &ctx.look.board.wares[(town.id, ctx.look.facts.ware(facts::Ware::Good(good)))];
    let need: f64 = groups.iter().map(|g| g.sums.wants[food].least as f64).sum();
    let fills = cost::eaten_at_home(ctx.look.facts);
    let stored: f64 = ctx.look.facts.goods.ids().map(|g| line(g).stored.to_f64() * fills[g.index()]).sum();
    let weeks = stored * rate::WEEKS_IN_YEAR / need.max(1e-9);
    if weeks < ctx.given(&STORES_BARE) { return Some(Said::new("people.hunger.stores").with(Arg::Number(weeks, Unit::Weeks))); }
    // Of all that fills here, what most of it came of.
    let mostly = ctx.kit.wants[food].goods.iter().filter_map(|h| {
        let k = &ctx.kit.goods[*h as usize];
        let l = line(k.good);
        // By what the last market says, and not by a crumb that went at a mad price.
        let (now, slow) = (l.told.or(l.price)?.to_f64(), l.slow?.to_f64());
        let ate = l.sold.to_f64().0 * k.serves.iter().find(|s| s.0 == food).map_or(0.0, |s| s.1);
        (slow > 0.0 && ate > 0.0).then_some((k.ware, now / slow, ate))
    });
    let Some((ware, times, _)) = mostly.max_by(|a, b| a.2.total_cmp(&b.2)) else { return Some(Said::new("people.hunger.no_food")) };
    if times > 1.25 { return Some(Said::new("people.hunger.dear").with(Arg::Ware(ware)).with(Arg::Number(times, Unit::Ratio))); }
    let able: f64 = groups.iter().map(|g| (g.sums.able.own + g.sums.able.other) as f64).sum();
    let free: f64 = groups.iter().map(|g| g.idle()).sum();
    if able > 0.0 && free / able > 0.15 { return Some(Said::new("people.hunger.no_work").with(Arg::Number(free / able, Unit::Share))); }
    Some(Said::new("people.hunger.no_coin").with(Arg::Number(weeks, Unit::Weeks)))
}
