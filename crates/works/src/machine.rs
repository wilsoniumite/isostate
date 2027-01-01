//! Machines that take work from hands (design page 6): which would pay here, which are
//! there, and how they come.
//!
//! `cost` says what a run comes to with every machine that pays, as if all of them stood
//! there. A plant has only those it has bought. Until the others have come their work is
//! done by hands, as it was before. So a loom changes a weaver's life on the day it is put
//! up, and not on the day on which somebody hears of looms.
//!
//! **What the work is done with.** Some ways of making name a whole thing under what a run wears out:
//! the servers of a data hall, the coach of a post office, the camera of a cinema. No hands can do
//! without. So a first outfit has to be bought before the first run, as many as would be worn out in
//! the years that one serves, and a hall with half of its servers does half of its work. Only new ones
//! for old can be put off. What the plant brings along as it is built (the sewing machines of a
//! clothing factory), and what is used up by weight (salt, tools, the lining of a pot), is bought by
//! the week as it wears.

use crate::given::*;
use crate::memory::*;
// Also a line on the ground, in `base`. Here it is a plant.
use crate::memory::Line;
use crate::sums::{brings_now, day_hours, known, reckon};
use crate::{begin::weight, tag, week};
use base::*;
use board::{Happening, Look, Thing, Tray, What};
use books::{BookAct, Why};
use cost::RunCost;
use facts::{Helper, Measure};

/// The machines in a run as `cost` reckoned it, each with what it does there. How many are
/// wanted and how many there are is for [`as_it_stands`].
/// `but` are ideas that whoever runs it does without.
pub fn in_a_run(look: &Look, town: TownId, recipe: RecipeId, sum: &RunCost, but: &[IdeaId]) -> Vec<Help> {
    let facts = look.facts;
    let r = &facts.recipes[recipe];
    let mut out = Vec::new();
    for (good, wear) in &sum.takes {
        // What the recipe itself takes or wears is bought by the week. An hour of somebody
        // else's machine is hired and not owned.
        let own = r.takes.iter().chain(&r.wears).any(|t| t.0 == *good);
        // Nor is what turns the wheels a help to anybody's hands: a pit has horses at its gin, and others on its roadways.
        let wear = wear - sum.engines.iter().filter(|e| e.good == *good).map(|e| e.wear).sum::<f64>();
        if wear <= 1e-12 || own || fleeting(&facts.goods[*good]) { continue; }
        // Where several ways of using such a machine are known, the best is meant.
        let used = facts
            .helpers
            .iter()
            .filter(|h| h.good == *good && h.does_hours > 0.0 && h.life_hours > 0.0 && known(look, town, &h.knows))
            .filter(|h| !cost::newest(facts, &h.knows).is_some_and(|i| but.contains(&i)))
            .filter_map(|h| Some((h, work_of(look, recipe, h)?)))
            .max_by(|a, b| a.0.share.total_cmp(&b.0.share));
        let Some((h, (trade, most))) = used else { continue };
        let Some(price) = cost::to_have(look, town, *good).filter(|p| *p > 0.0) else { continue };
        // Where it was only just heard of it does less in an hour, for the same wear, and `cost`
        // has reckoned the wear with that. So the hours it stands in for are worked back from
        // the wear by what it does here, and not by what it will do one day.
        let skill = h.knows.iter().map(|i| look.board.known[(town, *i)].skill as f64).fold(1.0, f64::min);
        let here = h.does_hours / maths::pow(look.given(&cost::given::NOVICE).max(1.0), 1.0 - skill);
        let does = (wear * h.life_hours / (1.0 + h.upkeep_share) * here).min(most);
        let hours = does / here;
        let minds: Vec<(TradeId, f64)> = h.minding.iter().map(|m| (m.trade, m.hours * hours)).collect();
        let burns: Vec<(GoodId, f64)> = h.burns.iter().map(|(g, a)| (*g, a * hours)).collect();
        let minding: f64 = minds.iter().map(|(t, n)| n * cost::wage(look, town, *t)).sum();
        let burning: f64 = burns.iter().map(|(g, a)| a * cost::to_have(look, town, *g).unwrap_or(0.0)).sum();
        let saves = does * cost::wage(look, town, trade) - minding - burning;
        out.push(Help { good: *good, hours, wear, instead: (trade, does), minds, burns, saves, price, by: 1.0, wants: 0.0, there: 0.0, must: false, part: 0.0, lifts: false });
    }
    out
}

/// The whole things with which a recipe is done and that its plant does not bring along, by how much
/// of one a run wears out and for how many years one serves.
pub fn kept<'a>(look: &Look<'a>, recipe: RecipeId) -> impl Iterator<Item = (GoodId, f64, f64)> + 'a {
    let facts = look.facts;
    let r = &facts.recipes[recipe];
    let comes_with_it = move |good: GoodId| r.plant.is_some_and(|b| facts.builds[b].parts.iter().flat_map(|p| &p.ways).any(|w| w.goods.iter().any(|g| g.0 == good)));
    r.wears
        .iter()
        .map(|(good, wear)| (*good, *wear, facts.goods[*good].lasts_years))
        .filter(move |(good, wear, years)| *wear > 0.0 && *years >= 1.0 && facts.goods[*good].measure == Measure::Piece && !comes_with_it(*good))
}

/// The same as a part of what a run was reckoned to take, beside the machines that spare hands.
pub fn outfit(look: &Look, town: TownId, recipe: RecipeId, sum: &RunCost) -> Vec<Help> {
    let of_run = |good: GoodId| sum.takes.iter().find(|t| t.0 == good).map_or(0.0, |t| t.1);
    kept(look, recipe)
        .filter_map(|(good, _, _)| {
            let wear = of_run(good);
            let price = cost::to_have(look, town, good).filter(|p| *p > 0.0 && wear > 0.0)?;
            Some(Help { good, hours: 0.0, wear, instead: (TradeId(0), 0.0), minds: Vec::new(), burns: Vec::new(), saves: 0.0, price, by: 1.0, wants: 0.0, there: 0.0, must: true, part: 0.0, lifts: false })
        })
        .collect()
}

/// What turns the wheels of a run, whole: a works has a mill, a wheel or an engine of its own, as it has its looms. As long as a run bought no more of them than it wore off,
/// a country of two thousand works went by the wind with seven windmills in it, no millwright had an order, and an
/// engine would have found nobody who could buy one.
pub fn engines(look: &Look, town: TownId, sum: &RunCost) -> Vec<Help> {
    let of = |e: &cost::Engine| Some(Help {
        good: e.good,
        hours: e.hours,
        wear: e.wear,
        instead: (e.instead, 0.0),
        minds: Vec::new(),
        burns: Vec::new(),
        saves: 0.0,
        price: cost::to_have(look, town, e.good).filter(|p| *p > 0.0)?,
        by: 1.0,
        wants: 0.0,
        there: 0.0,
        must: true,
        part: e.part,
        lifts: e.lifts,
    });
    sum.engines.iter().filter_map(of).collect()
}

/// What each of them spares a run, before its own wear, beside whatever would turn the wheels without it and is for sale: another engine that nobody has
/// ready either does no work. Whoever has to have an engine would give all that a run leaves over for one,
/// for years, only if nothing else could drive his looms: an engine fetched 11,500 pounds in 1842, forty times what it had cost to make, from works that
/// could have had horses.
pub fn worth_beside(mut engines: Vec<Help>, run: &RunCost, without: &dyn Fn(&[GoodId]) -> Option<RunCost>) -> Vec<Help> {
    if engines.is_empty() { return engines; }
    let these: Vec<GoodId> = engines.iter().map(|e| e.good).collect();
    let spares = without(&these).map_or(f64::INFINITY, |other| ((other.whole - run.whole) / these.len() as f64).max(0.0));
    for e in &mut engines { e.saves = spares + e.wear * e.price; }
    engines
}

/// Is this what turns the wheels ([`engines`]), and no other thing that nobody can do without?
fn is_engine(h: &Help) -> bool { h.must && h.part > 0.0 }

/// Is this an engine that would do better than what turns the wheels today? The run was reckoned without it, and nobody does its work by hand.
fn is_sought(h: &Help) -> bool { !h.must && h.part > 0.0 }

/// Whose work a machine takes in a recipe, and the most hours of it that a run can hold.
pub fn work_of(look: &Look, recipe: RecipeId, h: &Helper) -> Option<(TradeId, f64)> {
    let facts = look.facts;
    let r = &facts.recipes[recipe];
    let takes = |trade: TradeId| h.helps(trade, Some(recipe)) || h.names(recipe);
    if let Some(x) = r.hours.iter().filter(|x| x.task == h.task && takes(x.trade)).max_by(|a, b| a.hours.total_cmp(&b.hours)) {
        return Some((x.trade, x.hours * h.share * look.given(&cost::given::NOVICE).max(1.0)));
    }
    // Those who mind the plant, oversee it and write it all down stand in no recipe.
    let crew = r.plant.and_then(|p| facts.builds[p].crew.iter().find(|x| x.task == h.task && takes(x.trade)).map(|x| x.trade));
    let usual = || facts.trades.iter().find(|(id, t)| t.usual_for.contains(&h.task) && takes(*id)).map(|t| t.0);
    crew.or_else(usual).map(|trade| (trade, f64::INFINITY))
}

/// Machines wanted by one plant that runs one of them so many hours in a year. They are
/// bought whole.
pub fn many(look: &Look, town: TownId, hours: f64) -> f64 { (hours / cost::year_hours(look, town).0 - 1e-9).ceil().max(1.0) }

/// How many of a kind a plant wants for all that they do there: horses for the gin of a pit and others for its roadways.
pub fn wants_of(helps: &[Help], good: GoodId) -> f64 { helps.iter().filter(|h| h.good == good).map(|h| h.wants).sum() }

/// How many of a kind a plant wants at some pace. Of small shops that are counted together each that
/// goes by it wants its own, for its own work, and the others want none.
fn wanted(look: &Look, town: TownId, line: &Line, h: &Help, pace: f64) -> f64 {
    // As many as this pace would wear out in the years that one serves. A small post office has the
    // coach on some days of the week.
    if h.must && !is_engine(h) { return h.wear * pace * look.facts.goods[h.good].lasts_years; }
    let n = line.count.max(1) as f64;
    if n <= 1.0 { return many(look, town, h.hours * pace); }
    let by = h.by.clamp(1e-6, 1.0);
    many(look, town, h.hours * pace / n / by) * n * by
}

/// Machines of a kind that can do a full day's work. Of a hall full some are always worn; only
/// when most of them are does the work go slower.
pub fn at_work(line: &Line, good: GoodId, look: &Look) -> f64 {
    let worn_to = look.given(&WORN_TO).clamp(0.0, 0.99);
    line.machines
        .iter()
        .filter(|m| m.good == good && m.count > 0.0)
        .map(|m| m.count * (1.0 - (m.worn / m.count - worn_to) / (1.0 - worn_to)).clamp(0.0, 1.0))
        .sum()
}

/// A run as this plant can do it with the machines it has: what those that have not come yet
/// would do stays with hands. `pace` is runs a year of all its units together. The wear of
/// machines is not bought with the week's goods but a machine at a time, so it leaves the
/// list of what a run takes and stays in what it costs.
pub fn as_it_stands(look: &Look, town: TownId, line: &Line, pace: f64, out: f64, sum: &mut RunCost, mut helps: Vec<Help>) -> Vec<Help> {
    for h in &mut helps { h.wants = wanted(look, town, line, h, pace); }
    // Without the horses at its gin a pit does nothing, so those on its roadways are what is left of all.
    let first: Vec<(GoodId, f64)> = helps.iter().filter(|h| h.must).map(|h| (h.good, h.wants)).collect();
    for h in &mut helps {
        let left = at_work(line, h.good, look) - if h.must { 0.0 } else { of(&first, h.good) };
        h.there = (left / h.wants.max(1e-12)).clamp(0.0, 1.0);
        put(&mut sum.takes, h.good, -h.wear);
        let lacks = 1.0 - h.there;
        if lacks <= 0.0 || h.must || is_sought(h) { continue; }
        put(&mut sum.hands, h.instead.0, h.instead.1 * lacks);
        for (trade, hours) in &h.minds { put(&mut sum.hands, *trade, -hours * lacks); }
        for (good, much) in &h.burns { put(&mut sum.takes, *good, -much * lacks); }
        let (hands, wear) = (h.saves * lacks, h.wear * h.price * lacks);
        sum.whole += hands - wear;
        sum.each += (hands - wear) / out;
        sum.parts.wages += (hands / out) as f32;
        sum.parts.wear -= (wear / out) as f32;
    }
    sum.takes.retain(|t| t.1 > 1e-12);
    helps
}

/// Runs in a week that a plant can do with the things that nobody can do without, and which of them
/// is lacking most. A plant is planned for a part of what it could do (`USE`), and so is its outfit:
/// in a good month it does somewhat more with the same. An engine is bought whole, and does what it can. Where two of them share the hours, sails and the horses for a calm
/// day, the one goes on where the other is lacking, and so do hands at a crank: the oil mills of 1760 stood still beside their windmills for want of horses.
pub fn allows(line: &Line, town: TownId, look: &Look, wish: f64) -> Option<(f64, GoodId)> {
    let could = |h: &Help, a_run: f64| at_work(line, h.good, look) / (a_run * rate::WEEKS_IN_YEAR).max(1e-12);
    let must = || line.sum.helps.iter().filter(|h| h.must && h.wear > 0.0);
    let things = must().filter(|h| !is_engine(h)).map(|h| (could(h, h.wear * look.facts.goods[h.good].lasts_years * look.given(&USE).max(0.1)), h.good));
    let year = cost::year_hours(look, town).0;
    let turned = [false, true].into_iter().filter_map(|lifts| {
        let lacks = must().filter(|h| is_engine(h) && h.lifts == lifts).map(|h| (h.part * (wish - could(h, h.hours / year)).max(0.0), h.good));
        let (all, most) = lacks.fold((0.0, None::<(f64, GoodId)>), |(all, most), one| (all + one.0, if most.is_none_or(|m| one.0 > m.0) { Some(one) } else { most }));
        // The parts come to one but for the last figure of the sum, and what two of them lack together can be a hair more than all that he wishes.
        Some(((wish - all).max(0.0), most?.1))
    });
    things.chain(turned).filter(|a| a.0 < wish).min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)))
}

/// Pounds for those of the things that nobody can do without which a plant has not got, for a run with these `helps`. None where one
/// of them is not to be had.
pub fn still_to_buy(look: &Look, town: TownId, line: &Line, helps: &[Help]) -> Option<f64> {
    let mut all = 0.0;
    for h in helps.iter().filter(|h| h.must) {
        let more = h.wants - line.machines.iter().find(|m| m.good == h.good).map_or(0.0, |m| m.count);
        if more * (ONE as f64) < 1.0 { continue; }
        if !cost::is_to_be_had(look, town, h.good) { return None; }
        all += more * h.price;
    }
    Some(all)
}

/// Has it nothing yet to do its work with? Then nobody can say that its wares find no buyers.
pub fn waits_for_all(line: &Line) -> bool { line.sum.helps.iter().any(|h| h.must && !line.machines.iter().any(|m| m.good == h.good && m.count > 0.0)) }

/// Of the machines that a works means to have, how large a part has come, for each of the ways that
/// it has taken to. What is still on its way does no work, and until it is there the old
/// machines go on.
pub fn has_come(look: &Look, town: TownId, line: &Line, pace: f64, helps: &[Help], idea: IdeaId) -> f64 {
    let brings = |good: GoodId| look.facts.helpers.iter().any(|h| h.good == good && cost::newest(look.facts, &h.knows) == Some(idea));
    helps.iter().filter(|h| !h.must && brings(h.good)).map(|h| (at_work(line, h.good, look) / wanted(look, town, line, h, pace)).clamp(0.0, 1.0)).fold(1.0, f64::min)
}

/// What is there and what is meant to be, put together: the first is what a run is done with today,
/// and the second is what is sent for. Old machines that nobody would buy again stay for as long
/// as they have work.
pub fn as_meant(look: &Look, town: TownId, line: &Line, pace: f64, there: Vec<Help>, mut meant: Vec<Help>) -> Vec<Help> {
    for h in &mut meant { h.wants = wanted(look, town, line, h, pace); }
    for mut h in there {
        let done = h.wear * h.there;
        match meant.iter_mut().find(|m| m.good == h.good && m.must == h.must) {
            Some(m) => m.there = if m.wear > 0.0 { done / m.wear } else { 0.0 },
            None => {
                let has = line.machines.iter().find(|m| m.good == h.good).map_or(0.0, |m| m.count);
                if has <= 0.0 { continue; }
                h.wants = h.wants.min(has);
                h.saves = 0.0;
                meant.push(h);
            }
        }
    }
    meant
}

/// Pounds for the machines that a plant of some size would buy beside its walls, those among them
/// without which it could not begin.
pub fn outlay(look: &Look, town: TownId, recipe: RecipeId, run: &RunCost, pace: f64, but: &[IdeaId]) -> f64 {
    let first: f64 = outfit(look, town, recipe, run).iter().map(|h| h.wear * pace * look.facts.goods[h.good].lasts_years * h.price).sum();
    let turns = engines(look, town, run);
    first + in_a_run(look, town, recipe, run, but).iter().chain(&turns).map(|h| many(look, town, h.hours * pace) * h.price).sum::<f64>()
}

// ---------------------------------------------------------------- buying them

/// How many of a kind one plant waits for: those that would pay and are not there, and new
/// ones for those that are worn out.
fn lacks_in(line: &Line, good: GoodId, look: &Look) -> f64 {
    let wants = wants_of(&line.sum.helps, good);
    let (count, worn) = line.machines.iter().find(|m| m.good == good).map_or((0.0, 0.0), |m| (m.count, m.worn));
    let more = (wants - count).max(0.0);
    // Those that nobody needs any more wear out unreplaced.
    let anew = if worn > count * look.given(&WORN_FROM) { (worn - (count - wants).max(0.0)).max(0.0) } else { 0.0 };
    more + anew
}

/// The same for all the plants of a works.
pub fn lacking(w: &Workplace, good: GoodId, look: &Look) -> f64 {
    w.lines.iter().filter(|l| l.is_lit()).map(|l| lacks_in(l, good, look)).sum()
}

/// What one is worth to a works: what it saves in a year for as long as it lasts, at its
/// owner's own patience. One without which nothing is done saves all that a run leaves over.
///
/// **What turns the wheels is worth its price where the next best way comes to the same,** and so much more as it spares, or as much less as a run loses. In the cost of a run stands beside its wear the waiting for the coin that is
/// in it, and that is nearly all for an engine that turns two hours a day. As long as only the wear was added again here, one was worth to a small pit a tenth of what it cost, and the pit had been founded because with one it would
/// pay: of 133 works that opened in a country of 1839 the middle one never ran in its first year, with engines for sale in its own town, and laid out its coin for hands who had nothing to do.
pub fn worth(w: &Workplace, good: GoodId, look: &Look) -> f64 {
    let mut best = 0.0f64;
    for l in w.lines.iter().filter(|l| l.is_lit()) {
        for h in l.sum.helps.iter().filter(|h| h.good == good && h.wants > 0.0) {
            let runs = l.wished.max(l.runs) * rate::WEEKS_IN_YEAR / h.wants;
            let years = (1.0 / (h.wear * runs).max(1e-9)).min(look.given(&HORIZON));
            let leaves = brings_now(l, w, look) - l.sum.gross;
            let for_years = runs * maths::annuity(w.mind.patience.max(0.01), years);
            best = best.max(if h.part > 0.0 {
                let spares = h.saves - h.wear * h.price;
                h.price + if is_engine(h) { spares.min(leaves) } else { spares } * for_years
            } else if h.must {
                (leaves.max(0.0) + h.wear * h.price) * for_years
            } else {
                h.saves * for_years
            });
        }
    }
    best
}

/// Pounds that all the machines a works waits for would come to.
pub fn to_pay(w: &Workplace, look: &Look) -> f64 {
    let kinds = |l: &Line| -> f64 {
        let helps = &l.sum.helps;
        helps.iter().enumerate().filter(|(n, h)| helps[..*n].iter().all(|o| o.good != h.good)).map(|(_, h)| lacks_in(l, h.good, look) * h.price).sum()
    };
    w.lines.iter().filter(|l| l.is_lit()).map(kinds).sum()
}

// ---------------------------------------------------------------- putting them up

/// Puts up what has come, once a week: it leaves the store and becomes a part of the plant.
pub fn put_up(id: WorksId, w: &mut Workplace, look: &Look, tray: &mut Tray) {
    let Some(store) = w.store else { return };
    let mut taken: Vec<(GoodId, f64)> = Vec::new();
    for n in 0..w.lines.len() {
        let l = &w.lines[n];
        if !l.is_lit() || l.fitting.is_some() { continue; }
        let ready = l.sum.helps.iter().find_map(|h| {
            let lies = look.books.has(store, h.good).to_f64() - w.mending_of(h.good) - of(&taken, h.good);
            let takes = lies.min(lacks_in(l, h.good, look));
            (takes * ONE as f64 >= 1.0).then_some((h.good, takes))
        });
        let Some((good, takes)) = ready else { continue };
        put(&mut taken, good, takes);
        w.lines[n].fitting = Some((good, takes));
        tray.book(Party::Works(id), tag::of(tag::FIT, n), BookAct::Run { store, takes: vec![(good, Amount::from_f64(takes))], gives: Vec::new(), why: Why::Built, rest: books::Rest::Stands });
    }
}

/// They stand. From today the plant needs fewer hands, and where it needs many fewer the
/// place hears of it.
pub fn stands(id: WorksId, w: &mut Workplace, n: usize, share: f64, look: &Look, tray: &mut Tray) {
    let Some(line) = w.lines.get_mut(n) else { return };
    let Some((good, came)) = line.fitting.take() else { return };
    let came = came * share;
    if came <= 0.0 { return; }
    let help = line.sum.helps.iter().find(|h| h.good == good).cloned();
    let wants = wants_of(&line.sum.helps, good);
    let k = line.machines.iter().position(|m| m.good == good).unwrap_or_else(|| {
        line.machines.push(Machines { good, count: 0.0, worn: 0.0 });
        line.machines.len() - 1
    });
    let m = &mut line.machines[k];
    let first = m.count <= 0.0;
    // Those that were lacking first, and then new ones where worn ones stood.
    let anew = if help.is_some() { (came - (wants - m.count).max(0.0)).clamp(0.0, m.worn) } else { 0.0 };
    m.count += came - anew;
    m.worn -= anew;
    let runs = line.wished.max(line.runs);
    // The books cut an engine into hundredths. It is told of when most of the first one stands there.
    let turns = m.count - (came - anew) < 0.5 && m.count >= 0.5 && look.facts.goods[good].turns.is_some();
    if anew > 0.0 { put(&mut w.old, good, anew); }
    if first && !w.small
        && let Some(h) = &help
    {
        let (trade, does) = h.instead;
        let fewer = does - of(&h.minds, trade);
        if fewer > of(&w.lines[n].sum.hands, trade) * look.given(&MACHINE_NEWS) {
            let hands = fewer * runs / DAYS / day_hours(look, w.town);
            tray.tell(Happening {
                day: look.day,
                what: What::WorksChanged,
                of: vec![Thing::Works(id), Thing::Town(w.town), Thing::Good(good), Thing::Trade(trade)],
                at: Some(w.at),
                said: Said::new("works.machine").with(Arg::Works(id)).with(Arg::Good(good)).with(Arg::Trade(trade)).with(Arg::Number(hands.round(), Unit::Count)),
                because: Some(
                    Said::new("works.why.machine_cheaper")
                        .with(Arg::Good(good))
                        .with(Arg::Price(Price::from_f64(h.price)))
                        .with(Arg::Trade(trade))
                        .with(Arg::Price(Price::from_f64(cost::wage(look, w.town, trade)))),
                ),
                weight: weight(hands),
            });
        }
    }
    if let Some((sum, fuel)) = reckon(&w.lines[n], w, look) {
        w.lines[n].sum = sum;
        w.lines[n].fuel = fuel;
    }
    week::count(w, look);
    if turns && !w.small {
        let hands = w.lines[n].sum.hands.iter().map(|h| h.1).sum::<f64>() * runs / DAYS / day_hours(look, w.town);
        tray.tell(Happening {
            day: look.day,
            what: What::WorksChanged,
            of: vec![Thing::Works(id), Thing::Town(w.town), Thing::Good(good)],
            at: Some(w.at),
            said: Said::new("works.engine").with(Arg::Works(id)).with(Arg::Good(good)),
            because: None,
            weight: weight(hands),
        });
    }
    w.touched = look.day;
}

/// So many runs have worn them.
pub fn wear(line: &mut Line, runs: f64) {
    for h in &line.sum.helps {
        if let Some(m) = line.machines.iter_mut().find(|m| m.good == h.good) { m.worn = (m.worn + h.wear * if h.must { 1.0 } else { h.there } * runs).min(m.count); }
    }
}

/// Once a year: machines that no run here would use any more are pulled out and sold, those that are worn out for
/// what is in them. As long as all of them went to whoever melts them, a mill that had bought an engine had its horses thrown on the rubbish, and not a penny for them.
pub fn clear_out(id: WorksId, w: &mut Workplace, tray: &mut Tray) {
    let mut out: Vec<Machines> = Vec::new();
    for l in w.lines.iter_mut().filter(|l| l.is_lit()) { out.extend(l.machines.extract_if(.., |m| !l.sum.helps.iter().any(|h| h.good == m.good))); }
    for (good, many) in crate::mend::taken_out(id, w, &out, tray) { put(&mut w.old, good, many); }
}

/// A plant that has always stood there has the machines that belong to it.
pub fn as_ever(line: &mut Line) {
    let mut all: Vec<(GoodId, f64)> = Vec::new();
    for h in &line.sum.helps { put(&mut all, h.good, h.wants); }
    line.machines = all.into_iter().map(|(good, count)| Machines { good, count, worn: 0.0 }).collect();
}
