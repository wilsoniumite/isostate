//! What a hall has to do this month: a list, the most pressing first, cut off where the
//! money ends.
//!
//! How many teachers a school needs, or what a hospital burns, stands in the recipes whose
//! plant it is, and is reckoned by `cost` like everybody's. Nothing here knows a teacher.

use crate::{
    given::*,
    hall::{self, Chore, Doing, Hall, Place},
    laws::InForce,
    roads::Mending,
    services::{self, SERVICES, Service, Size, Whose},
};
use base::*;
use board::Look;
use facts::{Grows, Task};

/// Whom a hall serves.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Reach {
    /// Those it plans for: a council for who lives in the town itself (`TREATIES.md`, 36), the
    /// government for everybody.
    pub people: f64,
    /// Pounds a year they live on.
    pub income: f64,
    /// Children of the age the law sends to school, students wanted here, people in need of
    /// a bed in the workhouse. The law asks for these on the land as well as in the streets.
    pub pupils: f64,
    pub older: f64,
    pub students: f64,
    pub paupers: f64,
    /// Cars that belong to people of the town itself.
    pub cars: f64,
    pub streets_m: f64,
    /// Dues asked for and paid out in a year. Only the government's clerks see to those.
    pub dues: f64,
    /// Seats in the churches of its villages, where children of the country can be taught.
    pub seats: f64,
    /// Share of the sickness of crowds that people have learnt to keep off.
    pub know_why: f64,
}

/// How much of a service would be enough, in sizes of its build.
pub(crate) fn enough(look: &Look, hall: &Hall, s: &Service, force: &InForce, reach: &Reach) -> f64 {
    let Some(build) = look.facts.build(s.build).map(|b| &look.facts.builds[b]) else { return 0.0 };
    // Counted in rooms where it has any, and else in sizes.
    let one = if build.rooms > 0.0 { build.rooms } else { 1.0 };
    match s.size {
        Size::Heads(each) => look.given(each) * reach.people / 1000.0 / one,
        Size::Cars(part) => look.given(part) * reach.cars / 100.0,
        Size::Streets(each) => look.given(each) * reach.streets_m / 1000.0,
        Size::Clerks => services::usual(look.facts, Task::Clerking).map_or(0.0, |t| hall.hired(t)) / cost::usual_day(look.givens, look.board) / one,
        Size::Pupils => reach.pupils * force.school_paid.clamp(0.0, 1.0) / one,
        Size::Older => reach.older * force.school_paid.clamp(0.0, 1.0) / one,
        Size::Students => reach.students / one,
        Size::Paupers => if force.relief_to == 2 { reach.paupers * look.given(&ENTERS) / one } else { 0.0 },
    }
}

/// Is this service one for this hall to keep?
pub(crate) fn is_ours(hall: &Hall, s: &Service) -> bool {
    match hall.who {
        // The government has clerks like a town, and sits in a house like a town's.
        Party::State => s.whose == Whose::Seat || matches!(s.size, Size::Clerks),
        _ => s.whose == Whose::Town,
    }
}

/// Hours a day for each trade that minds the house itself. A house twice as large in each
/// direction holds eight times as much and has four times the floor to sweep.
fn crew(look: &Look, build: BuildId, size: f64, out: &mut Vec<(TradeId, f64)>) {
    for h in &look.facts.builds[build].crew { add(out, h.trade, h.hours * Grows::Skin.at(size) / cost::WORK_DAYS); }
}

fn add<K: PartialEq>(list: &mut Vec<(K, f64)>, what: K, much: f64) {
    if much <= 0.0 { return; }
    match list.iter_mut().find(|l| l.0 == what) {
        Some(l) => l.1 += much,
        None => list.push((what, much)),
    }
}

/// The cheapest known way to do in a building what it is for, of those for which everything can be had here. Where there is none of
/// these it is the cheapest by what things would cost: somebody may bring them yet.
pub(crate) fn way_known(look: &Look, town: TownId, build: BuildId) -> Option<RecipeId> { way_without(look, town, build, &[]) }

/// The same for a house that has asked for some things in vain.
fn way_without(look: &Look, town: TownId, build: BuildId, without: &[GoodId]) -> Option<RecipeId> {
    // Can everything be had without which a run stands still? The pumps of 1900 stood for a year for a powder that nobody within
    // reach made, with a bed of sand beside them that needs none.
    // And what it has asked for in vain itself weighs more than what somebody else could not find.
    let lacks = |id: RecipeId, run: &cost::RunCost| {
        let needs = || run.takes.iter().map(|t| t.0).filter(|g| cost::needed(look.facts, id, *g));
        if needs().any(|g| without.contains(&g)) { 2 } else { i32::from(!needs().all(|g| cost::is_to_be_had(look, town, g))) }
    };
    look.facts
        .recipes
        .iter()
        .filter(|(_, r)| r.plant == Some(build) && !r.forbidden && r.knows.iter().all(|i| look.board.knows(town, *i)))
        .filter_map(|(id, _)| { let run = run_without(look, town, id, without)?; Some((lacks(id, &run), run.each, id)) })
        .min_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)).then(a.2.cmp(&b.2)))
        .map(|r| r.2)
}

/// What a house stands still for: things it cannot go without, that it has gone to market for week after week and has nothing of.
/// Such a thing is not to be had, whatever others may say who never asked. Nobody waits with dry taps until the next yearly look.
fn asks_in_vain(look: &Look, hall: &Hall, p: &Place) -> Vec<GoodId> {
    /// Half of what it means to do is not standing still.
    const STILL: f32 = 0.25;
    let (Some(now), Some(c)) = (p.recipe, hall.chores.iter().find(|c| c.what == Doing::Place(p.site))) else { return Vec::new() };
    // Only what is handed over as a thing stands still for want of one ([`Hall::work`]). A school goes on without paper.
    let is_thing = look.facts.recipes[now].makes.first().is_some_and(|m| look.facts.goods[m.0].travels != facts::Travels::Never);
    if c.share > STILL || !is_thing { return Vec::new(); }
    let lies = |g: GoodId| hall.store.map_or(0.0, |s| look.books.has(s, g).to_f64()) + hall.had.iter().find(|h| h.0 == g).map_or(0.0, |h| h.1);
    c.goods.iter().filter(|(g, m)| *m > 0.0 && !p.without.contains(g) && cost::needed(look.facts, now, *g) && lies(*g) < m * 0.02).map(|g| g.0).collect()
}

/// What serves a want is sold in the market. The rest is for whoever it is meant for.
pub(crate) fn is_sold(all: &facts::Catalogue, good: GoodId) -> bool { !all.goods[good].serves.is_empty() }

/// One run of what is done in a public house. Whoever minds the house is not in it ([`crew`]).
pub(crate) fn one_run(look: &Look, town: TownId, recipe: RecipeId) -> Option<cost::RunCost> { run_without(look, town, recipe, &[]) }

fn run_without(look: &Look, town: TownId, recipe: RecipeId, without: &[GoodId]) -> Option<cost::RunCost> {
    let ask = cost::RunAsk {
        recipe,
        town,
        runs_a_year: look.facts.recipes[recipe].runs_a_year,
        size: 1.0,
        skill: None, but: &[],
        patience: look.given(&cost::PUBLIC_WAITS),
        river_kw: 0.0,
        ground: None,
        only_run: true,
        has: &[],
        lacks: without,
    };
    cost::run_in_house(look, &ask)
}

/// Of the water that the works of a town could lift, the part that there is: all works drink of one river.
pub(crate) fn river_has(look: &Look, hall: &Hall, p: &Place, town: TownId) -> f64 {
    let lifts = cost::lifts_m3_s(look, p.build, hall.has(p.service as usize));
    if lifts <= 0.0 { return 1.0; }
    (cost::town_drinks(look, town).has() / lifts).min(1.0)
}

/// How much of what a place could do is asked for: as much of each house as of all that the hall has for the same. This one is `size` of `all`, and makes `a_month` at the most;
/// `each` is what a measure of it costs the hall.
#[allow(clippy::too_many_arguments)]
fn asked(look: &Look, hall: &Hall, town: TownId, s: &Service, good: GoodId, sells: bool, a_month: f64, each: f64, reach: &Reach, force: &InForce, [size, all]: [f64; 2]) -> f64 {
    if a_month <= 0.0 { return 0.0; }
    if !sells {
        // As full as there are children for it.
        return if all > 0.0 { (enough(look, hall, s, force, reach) / all).min(1.0) } else { 0.0 };
    }
    let sold = hall.sold.iter().find(|x| x.0 == good).map_or(0.0, |x| x.1);
    // What people go without who would have it at what the hall asks.
    let ware = crate::ware(look, town, look.facts.find.good_ware[good]);
    let lacking = ware.map_or(ByMonth::NONE, |w| w.lacking_at(w.lacking(), each));
    // And what they buy of others for more than the hall would have for it: whoever pays a carrier for ten pails takes it from the tap. But
    // only so many as have a main before the door. A hall that looked at nothing but its own sales went on for years giving a twentieth of what it could,
    // while a town of 35,000 bought its water by the pail at five times the price.
    let from_others = ware.filter(|w| w.price.is_some_and(|p| p.to_f64() > each)).map_or(ByMonth::NONE, |w| (w.used.to_f64() - ByMonth::of(sold)).at_least_none());
    let before = s.net.and_then(|b| look.facts.build(b)).map_or(1.0, |pipes| crate::build::lies_before(look, town, pipes));
    let from_others = from_others * before.clamp(0.0, 1.0);
    /// It offers a little more than it sold, and never less than a twentieth of what it
    /// could, so that somebody may find out.
    const MORE: f64 = 1.15;
    const LEAST: f64 = 0.05;
    // People buy of the hall and not of one of its houses. When each was held against the whole of it, four care homes of which one would do kept nurses for four.
    ((ByMonth::of(sold * MORE) + from_others + lacking).0 / (a_month * all / size)).clamp(LEAST, 1.0)
}

/// Is a good of what the recipe is made of? What else a run takes is burnt for its heat or its power.
fn takes_itself(r: &facts::Recipe, good: GoodId) -> bool { r.takes.iter().any(|t| t.0 == good) }

/// Whose hours a run of something public really takes. A head of a school who would cost more than two teachers is one of the teachers: he
/// needs longer for it than a manager would, and the town still has a school. In a town of 1,700 people where the great farm bid
/// seven pounds for an hour of a manager the 48 hours of them for its schools came to 105,000 pounds a year, fifty times the teachers.
fn who_does_it(look: &Look, town: TownId, r: &facts::Recipe, run: &cost::RunCost) -> Vec<(TradeId, f64)> {
    let Some(main) = r.hours.iter().max_by(|a, b| a.hours.total_cmp(&b.hours)).map(|h| h.trade) else { return run.hands.clone() };
    let help = look.given(&cost::WRONG_HAND).clamp(0.05, 1.0);
    let most = hall::usual_wage(look, town, main) / help;
    let mut out = Vec::with_capacity(run.hands.len());
    for (t, h) in &run.hands {
        if hall::usual_wage(look, town, *t) > most { add(&mut out, main, h / help); } else { add(&mut out, *t, *h); }
    }
    out
}

/// What there is to do in one house, and what a year of it costs.
pub(crate) fn place(look: &Look, hall: &Hall, n: usize, p: &Place, town: TownId, force: &InForce, reach: &Reach) -> Chore {
    let s = &SERVICES[p.service as usize];
    let build = &look.facts.builds[p.build];
    let mut hands = Vec::new();
    let mut goods: Vec<(GoodId, f64)> = Vec::new();
    let mut gives = None;
    let mut could_make = 0.0;
    let size = p.size;
    crew(look, p.build, size, &mut hands);
    let mut needs: Vec<TradeId> = Vec::new();
    let days = cost::WORK_DAYS;
    if let Some((recipe, run)) = p.recipe.and_then(|r| Some((r, run_without(look, town, r, &p.without)?))) {
        let r = &look.facts.recipes[recipe];
        let (good, makes) = r.makes[0];
        // A place at a university is for whoever pays for it.
        let sells = is_sold(look.facts, good) || matches!(s.size, Size::Students);
        // Pumps lift no more than the river has today, and the lake.
        let could = r.runs_a_year * size / 12.0 * if r.water_m3 > 0.0 { river_has(look, hall, p, town) } else { 1.0 };
        could_make = could * makes;
        let runs = could * asked(look, hall, town, s, good, sells, could * makes, run.each, reach, force, [size, hall.has(p.service as usize).max(size)]);
        for (t, h) in who_does_it(look, town, r, &run) { add(&mut hands, t, h * runs * 12.0 / days); }
        // Whoever does most of what the recipe is about. The rest can be left to others.
        needs.extend(r.hours.iter().max_by(|a, b| a.hours.total_cmp(&b.hours)).map(|h| h.trade));
        // Where the only fuel to be had costs more than all who work there, children keep their coats on. One town paid 340,000
        // pounds a year for the lessons of a thousand when somebody asked 1,289 for a tonne of coal.
        let paid: f64 = hands.iter().map(|(t, h)| h * days * hall::usual_wage(look, town, *t)).sum();
        let too_dear = |g: GoodId, a: f64| r.heat_mj > 0.0 && r.heat_c < 100.0 && !takes_itself(r, g) && a * runs * 12.0 * hall::price(look, town, g).unwrap_or(0.0) > paid;
        for (g, a) in run.takes.iter().filter(|(g, a)| !too_dear(*g, *a)) { add(&mut goods, *g, a * runs); }
        if sells && runs > 0.0 {
            gives = Some((good, makes * runs, run.each));
        }
    }
    if let Some((trade, hours)) = s.staff.and_then(|(t, h)| Some((look.facts.trade(t)?, look.given(h)))) {
        let full = (enough(look, hall, s, force, reach) / hall.has(p.service as usize).max(1e-9)).min(1.0);
        add(&mut hands, trade, hours * build.rooms * size * full / days);
        if let Some((good, each)) = s.buys.and_then(|(g, each)| Some((look.facts.good(g)?, look.given(each)))) { add(&mut goods, good, hours * build.rooms * size * full * each / 12.0); }
        needs.push(trade);
    }
    // A house in which nobody does anything but mind it needs whoever minds it.
    if needs.is_empty() { needs = hands.iter().map(|h| h.0).collect(); }
    if s.key == "lamps" {
        if let Some((g, month)) = lamp_light(look, town, p.size) { add(&mut goods, g, month); }
    }
    let on = match gives {
        Some((g, _, _)) => hall::market_day(look, town, look.facts.find.good_ware[g]),
        None => look.chance.who(hall.key).why("a weekday of its own").nth(n as i64).below(7) as i32,
    };
    let mut c = Chore { what: Doing::Place(p.site), hands, needs, goods, gives, cost: 0.0, paid: s.paid(force), on, share: 0.0 };
    // What is sold pays for what goes into it; the house and its crew are the town's.
    c.cost = price_of(look, town, &c);
    if let Some((_, made, least)) = &mut c.gives {
        if matches!(s.size, Size::Students) {
            // A university lives on what its students pay, for their teachers and for their part of
            // the house and its porters, and on what the law pays for them. While it is half empty
            // the town keeps the rest of the house.
            let (by_law, all, taught) = (c.paid, c.cost, *made * *least * 12.0);
            let fee = *least + (all - taught).max(0.0) / (could_make * 12.0).max(1e-9);
            *least = fee * (1.0 - by_law);
            c.cost = (all - *made * *least * 12.0).max(0.0);
            c.paid = (by_law * all / c.cost.max(1e-9)).min(1.0);
        } else {
            c.cost = (c.cost - *made * *least * 12.0).max(0.0);
        }
    }
    c
}

/// What street lamps burn: whatever gives most light for a pound and can be had here. The
/// lamp itself is part of the post.
pub(crate) fn lamp_light(look: &Look, town: TownId, tens: f64) -> Option<(GoodId, f64)> {
    let light = look.facts.want(services::LIGHT)?;
    // Lights of ten lamps for a month.
    let wants = look.given(&LAMP_LIGHT) * 10.0 * tens / 12.0;
    look.facts.find.serves[light]
        .iter()
        .filter_map(|g| {
            let good = &look.facts.goods[*g];
            let gives = good.serves.iter().find(|s| s.0 == light)?.1;
            // Candles and gas are burnt. A bulb lasts, and it is the current that is used up.
            let (burnt, much) = match (good.lasts_years > 0.0, good.uses.first()) {
                (true, Some((power, a_year))) => (*power, a_year / gives),
                (true, None) => return None,
                (false, _) => (*g, 1.0 / gives),
            };
            let lamp = if good.lasts_years > 0.0 { hall::price(look, town, *g)? / good.lasts_years / gives } else { 0.0 };
            Some((hall::price(look, town, burnt)? * much + lamp, burnt, much * wants))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)))
        .map(|x| (x.1, x.2))
}

/// Pounds a year for the hands and goods of a chore.
pub(crate) fn price_of(look: &Look, town: TownId, c: &Chore) -> f64 {
    let hands: f64 = c.hands.iter().map(|(t, h)| h * hall::usual_wage(look, town, *t)).sum();
    let goods: f64 = c.goods.iter().map(|(g, a)| a * hall::price(look, town, *g).unwrap_or(0.0)).sum();
    hands * cost::WORK_DAYS + goods * 12.0
}

/// Writes the list anew, once a month. `means` is the most this hall could have in a year
/// for whatever the law does not have everybody pay.
pub(crate) fn plan(hall: &mut Hall, look: &Look, force: &InForce, reach: &Reach, roads: &Mending, means: f64) {
    let Some(town) = hall.town else { return };
    let (days, a_day) = (cost::WORK_DAYS, cost::day_hours(look, town));
    let weekday = |n: i64| look.chance.who(hall.key).why("a weekday of its own").nth(n).below(7) as i32;
    let simple = |what: Doing, hands: Vec<(TradeId, f64)>, paid: f64, on: i32| {
        let needs = hands.iter().map(|h| h.0).collect();
        let mut c = Chore { what, hands, needs, goods: Vec::new(), gives: None, cost: 0.0, paid, on, share: 0.0 };
        c.cost = price_of(look, town, &c);
        c
    };
    let mut list: Vec<Chore> = Vec::new();

    // Somebody has to write it all down.
    let government = hall.who == Party::State;
    let clerks = if government {
        reach.dues * look.given(&HOURS_A_DUE) * look.board.effects.times(Some(town), "office.hours", None) / days
    } else {
        look.given(&CLERKS) * reach.people / 1000.0 * a_day * look.board.effects.times(Some(town), "office.hours", None)
    };
    // Whoever has no desk writes on his knee.
    let clerking = services::usual(look.facts, Task::Clerking);
    // Before anybody sits there no desk is wanting.
    let desks = if clerking.is_some_and(|t| hall.hired(t) > 0.0) { met(look, hall, "hall", force, reach) } else { 1.0 };
    let clerks = clerks * (1.0 + look.given(&NO_DESK) * (1.0 - desks));
    if let Some(t) = clerking { list.push(simple(Doing::Clerks, vec![(t, clerks)], 0.0, weekday(-1))); }
    if !government {
        let watch = look.given(&CONSTABLES) * reach.people / 1000.0 * a_day;
        if let Some(t) = services::usual(look.facts, Task::BeingThere) { list.push(simple(Doing::Watch, vec![(t, watch)], 0.0, weekday(-2))); }
    }
    for n in 0..hall.places.len() {
        let lacks = asks_in_vain(look, hall, &hall.places[n]);
        if lacks.is_empty() { continue; }
        let p = &mut hall.places[n];
        p.without.extend(lacks);
        p.recipe = way_without(look, town, p.build, &p.without).or(p.recipe);
    }
    let places: Vec<Chore> = hall.places.iter().enumerate().map(|(n, p)| place(look, hall, n, p, town, force, reach)).collect();
    hall.in_an_inn = 0.0;
    if government && let Some((size, c)) = in_an_inn(look, hall, town, force, reach, weekday(-6)) {
        hall.in_an_inn = size;
        list.push(c);
    }
    hall.in_church = 0.0;
    if !government && let Some((size, c)) = in_church(look, hall, town, force, reach, weekday(-5)) {
        hall.in_church = size;
        list.push(c);
    }
    // What the law asks for goes before what the town only likes to have.
    let (asked, liked): (Vec<Chore>, Vec<Chore>) = places.into_iter().partition(|c| c.paid > 0.0);
    list.extend(asked);
    if !roads.links.is_empty() {
        let hands = roads.hours.iter().map(|(t, h)| (*t, h * 12.0 / days)).collect();
        list.push(simple(Doing::Roads, hands, if force.roads == 2 { 1.0 } else { 0.0 }, weekday(-4)));
    }
    list.extend(liked);

    // As far as the money goes.
    let wanted = list.len();
    let mut sum = 0.0;
    list.retain(|c| {
        let own = c.cost * (1.0 - c.paid);
        let fits = sum + own <= means;
        if fits { sum += own; }
        fits
    });
    hall.cut = (wanted - list.len()) as u16;
    for c in &mut list {
        if let Some(old) = hall.chores.iter().find(|o| o.what == c.what) { c.share = old.share; }
    }
    hall.need = list.iter().map(|c| c.cost).sum();
    hall.of_law = list.iter().map(|c| c.cost * c.paid).sum();
    hall.chores = list;
    hall.reckon_wants(look);
}

/// A school act is in force on the day on which it is passed, and a school of bricks takes years. Until there is a desk for
/// every child whom the law sends, they are taught where the parish has a roof and benches already: in the church of the town and
/// in those of its villages, as many as sit there on a Sunday, by teachers whom everybody pays. How many that is, in sizes of a school, and what there is to do.
fn in_church(look: &Look, hall: &Hall, town: TownId, force: &InForce, reach: &Reach, on: i32) -> Option<(f64, Chore)> {
    let (school, church) = (Service::find("school")?, Service::find("church")?);
    let s = &SERVICES[school];
    let paid = s.paid(force);
    let build = look.facts.build(s.build)?;
    let desks = look.facts.builds[build].rooms.max(1.0);
    let seats: f64 = reach.seats + hall.places.iter().filter(|p| p.service as usize == church).map(|p| p.size * look.facts.builds[p.build].rooms).sum::<f64>();
    let size = (enough(look, hall, s, force, reach) - hall.has(school)).min(seats / desks);
    if paid <= 0.0 || size <= 0.0 { return None; }
    let recipe = way_known(look, town, build)?;
    let run = one_run(look, town, recipe)?;
    let runs = look.facts.recipes[recipe].runs_a_year * size;
    let hands: Vec<(TradeId, f64)> = who_does_it(look, town, &look.facts.recipes[recipe], &run).into_iter().map(|(t, h)| (t, h * runs / cost::WORK_DAYS)).collect();
    let needs = look.facts.recipes[recipe].hours.iter().max_by(|a, b| a.hours.total_cmp(&b.hours)).map(|h| h.trade).into_iter().collect();
    // What they write on. Nobody heats a church.
    let goods = run.takes.iter().filter(|(g, _)| takes_itself(&look.facts.recipes[recipe], *g)).map(|(g, a)| (*g, a * runs / 12.0)).collect();
    let mut c = Chore { what: Doing::Lessons, hands, needs, goods, gives: None, cost: 0.0, paid, on, share: 0.0 };
    c.cost = price_of(look, town, &c);
    Some((size, c))
}

/// Judges need a table and a bench. Where there is no court house they ride to the seat all the same and sit in the largest room of an
/// inn, as the assizes did for centuries: a country is not without law because its court house burned down, or is still
/// waiting for its beams.
fn in_an_inn(look: &Look, hall: &Hall, town: TownId, force: &InForce, reach: &Reach, on: i32) -> Option<(f64, Chore)> {
    let court = Service::find("court")?;
    let s = &SERVICES[court];
    let size = enough(look, hall, s, force, reach) - hall.has(court);
    let desks = look.facts.build(s.build).map(|b| look.facts.builds[b].rooms.max(1.0))?;
    let (trade, each) = s.staff.and_then(|(t, h)| Some((look.facts.trade(t)?, look.given(h))))?;
    // A house that is a little too small for a grown country is no reason to go to the inn.
    if hall.has(court) > 0.0 || size <= 0.0 { return None; }
    let hours = each * desks * size;
    let goods = s.buys.and_then(|(g, n)| Some((look.facts.good(g)?, hours * look.given(n) / 12.0))).into_iter().collect();
    let mut c = Chore { what: Doing::Assizes, hands: vec![(trade, hours / cost::WORK_DAYS)], needs: vec![trade], goods, gives: None, cost: 0.0, paid: 0.0, on, share: 0.0 };
    c.cost = price_of(look, town, &c);
    Some((size, c))
}

/// Children of a town between two ages, by its own count of ages.
pub(crate) fn children(look: &Look, t: TownId, from: f64, to: f64) -> f64 {
    let Some(l) = look.board.living.get(t) else { return 0.0 };
    l.ages.iter().enumerate().map(|(i, n)| {
        let (a, b) = (i as f64 * 5.0, i as f64 * 5.0 + 5.0);
        let part = ((b.min(to) - a.max(from)) / 5.0).clamp(0.0, 1.0);
        (n[0] + n[1]) as f64 * part
    }).sum()
}

/// People wanted in vain, all over the region, in trades that are learnt at a university: as many as at one market, for whoever finds nobody asks for the same
/// hours again at the next.
pub(crate) fn learned_wanted(look: &Look) -> f64 {
    let years = look.given(&LEARNED_YEARS);
    let mut hours = ByMonth::NONE;
    for (id, _) in look.facts.trades.iter().filter(|(_, t)| t.school_years >= years) {
        let ware = look.facts.find.trade_ware[id];
        for (t, _) in look.board.towns_alive() { hours += crate::ware(look, t, ware).map_or(ByMonth::NONE, |w| w.lacking().to_f64()); }
    }
    hours.a_week().0 / cost::usual_day(look.givens, look.board)
}

/// The share of a service's need that is met, 1 being all of it.
pub(crate) fn met(look: &Look, hall: &Hall, service: &str, force: &InForce, reach: &Reach) -> f64 {
    let Some(n) = Service::find(service) else { return 0.0 };
    let s = &SERVICES[n];
    let enough = enough(look, hall, s, force, reach);
    if enough <= 0.0 { return 0.0; }
    // In a dry month pumps lift what there is.
    let river = hall.town.and_then(|t| Some(river_has(look, hall, hall.places.iter().find(|p| p.service as usize == n)?, t))).unwrap_or(1.0);
    // Forty to a teacher in a cold nave with a slate on their knees learn less than at a desk.
    let beside = match service {
        "school" => hall.share_of(Doing::Lessons) * hall.in_church * look.given(&TAUGHT_IN_CHURCH),
        // A judgement is worth as much from a table in an inn.
        "court" => hall.share_of(Doing::Assizes) * hall.in_an_inn,
        _ => 0.0,
    };
    let works = ((hall.at_work(n) * river + beside) / enough).min(1.0);
    match s.net.and_then(|b| look.facts.build(b)) {
        // Water is for the streets that have a main under them.
        Some(pipes) => works.min(hall.town.map_or(0.0, |t| crate::build::lies_before(look, t, pipes))),
        _ => works,
    }
}

/// Dues that all taxes and payments of the day make in a year among so many people.
pub(crate) fn dues(look: &Look, heads: f64, force: &InForce) -> f64 {
    let taxes = [force.tax_pay, force.tax_rent, force.tax_sales, force.rent_to_all, force.pension, force.care_paid];
    let kinds = taxes.iter().filter(|t| **t > 0.0).count() + usize::from(force.relief_to == 3) + usize::from(force.left_over == 1);
    heads / look.given(&HOUSEHOLD).max(1.0) * look.given(&DUES_A_YEAR) * kinds as f64
}

/// How the water works of a town stands, for whoever follows its pumps.
#[derive(Clone, Debug)]
pub struct Pumps {
    pub town: TownId,
    /// Sizes of the build, the way it works by, and what it could lift in a month with what the river has.
    pub size: f64,
    pub recipe: Option<RecipeId>,
    pub could: f64,
    /// Measures that it means to lift in a month, for how little a measure, and what it sold in the last month.
    pub means: f64,
    pub least: f64,
    pub sold: f64,
    /// Of each good that it burns or uses: what a month takes, and what lies there.
    pub goods: Vec<(GoodId, f64, f64)>,
    /// How much of the work is done.
    pub share: f64,
}

pub(crate) fn pumps(hall: &Hall, look: &Look) -> Option<Pumps> {
    let town = hall.town?;
    let n = Service::find("water")?;
    let size = hall.has(n);
    if size <= 0.0 { return None; }
    let p = hall.places.iter().find(|p| p.service as usize == n)?;
    let r = p.recipe.map(|r| &look.facts.recipes[r]);
    let good = r?.makes[0].0;
    let chores = || hall.chores.iter().filter(|c| hall.places.iter().any(|p| p.service as usize == n && c.what == Doing::Place(p.site)));
    let mut goods: Vec<(GoodId, f64, f64)> = Vec::new();
    for (g, m) in chores().flat_map(|c| &c.goods) {
        let lies = hall.store.map_or(0.0, |s| look.books.has(s, *g).to_f64());
        match goods.iter_mut().find(|x| x.0 == *g) { Some(x) => x.1 += m, None => goods.push((*g, *m, lies)) }
    }
    let gives = || chores().filter_map(|c| c.gives);
    Some(Pumps {
        town,
        size,
        recipe: p.recipe,
        could: r?.runs_a_year * size / 12.0 * r?.makes[0].1 * river_has(look, hall, p, town),
        means: gives().map(|g| g.1).sum(),
        least: gives().map(|g| g.2).fold(0.0, f64::max),
        sold: hall.sold.iter().find(|x| x.0 == good).map_or(0.0, |x| x.1),
        goods,
        share: chores().map(|c| c.share as f64).sum::<f64>() / chores().count().max(1) as f64,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A town bought thirty measures last month, and its hall has two houses that make them, one twice as large as the other. Both together make a little more than that, and not
    /// each of them.
    #[test]
    fn two_houses_serve_one_town() {
        let mut facts = facts::Catalogue::default();
        facts.find.good_ware.add(WareId(0));
        let (givens, board, books, land, ways) = (Givens::default(), board::Board::default(), books::Books::default(), land::Land::default(), ways::Ways::default());
        let look = Look { day: Day(0), facts: &facts, givens: &givens, board: &board, books: &books, land: &land, ways: &ways, chance: Chance::new(1) };
        let hall = Hall { sold: vec![(GoodId(0), 30.0)], ..Hall::new(Party::Council(TownId(0)), Key(1), TownId(0)) };
        let water = &SERVICES[Service::find("water").unwrap()];
        let makes = |size: f64| 40.0 * size * asked(&look, &hall, TownId(0), water, GoodId(0), true, 40.0 * size, 1.0, &Reach::default(), &InForce::default(), [size, 1.5]);
        assert!((makes(1.0) + makes(0.5) - 34.5).abs() < 1e-9, "{} and {}", makes(1.0), makes(0.5));
    }
}
