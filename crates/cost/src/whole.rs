//! What every good costs to make in one town, for the board. Once a week for each town.
//!
//! What is sold here goes in at its price, and what can be fetched at its price elsewhere
//! with the way. An ore that lies under another town and that nobody sells there yet goes in at
//! what digging it would cost there, by that town's own page of last week, and the way; it comes
//! out of the ground there and not out of this sum, so it holds nothing up that has lost its
//! ground: when that pit is empty its cost is gone within the week. Anything else that nobody
//! sells goes in at its own cost, and that is found from below,
//! each time afresh: first what land and hands give, then what can be made of it, and so
//! on, until nothing gets cheaper any more. So nothing ever has a cost because it had one
//! last week. When a pit is empty and no town within reach sells ore, iron stops having a
//! cost, and with it everything that hung from it.
//!
//! Two goods that go into each other cannot hold each other up either. Costs begin at
//! "cannot be had" and only sink, so one of the two has to be begun without the other.
//!
//! Last week's costs of this town are read in one place only: for machines and what drives them. Hands
//! can always do without, so the worst that can come of it is a week too long of counting
//! on a loom.
//!
//! **Several goods from one run.** The main product bears what the others do not bring in.
//! Of the others each bears the part of the cost that it has in the sales, so that a
//! founder who looks at tar and one who looks at coke see the same gain. What was never
//! sold anywhere has no part in the sales; it bears its part of the weight, which is only a
//! place to begin, and goes as soon as somebody pays for it. That is for slag and offcuts. What is
//! also gone for by itself costs what that takes: a thousandth part of gold in the copper does not
//! make gold as cheap as copper, and nobody can count on it for a roof.

use crate::acres;
use crate::bill::{choices, ground_for, stands_on};
use crate::given::*;
use crate::hands::mix;
use crate::packed::{Flat, SCALES};
use crate::power::{Wheels, arms, pumps};
use crate::run::{Practice, burnt, current, has_office, office};
use crate::sum::{Had, NEVER, Size, Sum};
use crate::town::{Shelf, Town};
use base::*;
use board::{CostLine, Shown};
use facts::Task;
use std::cell::Cell;

/// Costs that sink by less than this share are left. Prices are not known as well as that.
const STILL: f64 = 0.01;
/// How often all recipes may be gone through again before the sum is given up. No chain is
/// this long.
const ROUNDS: usize = 40;

/// What one measure of a good costs by the cheapest way so far.
#[derive(Clone, Copy, Debug)]
struct Made {
    cost: f64,
    recipe: Option<RecipeId>,
    sum: Sum,
    /// How much of a run falls on one measure.
    share: f64,
}

pub(crate) struct Closing<'c> {
    pub town: &'c Town<'c>,
    had: Vec<Had>,
    /// Sold here. Making it may cost less; buying it does not.
    sold: Vec<bool>,
    /// What it is usually sold for, if it is only sold out this week.
    lately: Vec<f64>,
    /// Somebody has reckoned with what it cost at the time.
    read: Vec<Cell<bool>>,
    made: Vec<Option<Made>>,
    hours: Vec<Cell<Option<Sum>>>,
    fires: Vec<Cell<Option<Option<(GoodId, f64, f64)>>>>,
    years: Vec<Cell<Option<Option<Year>>>>,
    wheels: Option<&'c Wheels>,
    pumps: Option<Sum>,
    /// A kilowatt hour by bare hands.
    arms: Option<Sum>,
    /// Recipes that were gone through, and those to go through again.
    seen: Vec<bool>,
    queued: Vec<bool>,
    later: Vec<RecipeId>,
    /// The same as `made` for what a run is done for, if what falls off beside it brought no more than its part ([`Closing::in_earnest`]).
    fair: Vec<Option<Made>>,
    /// And of everything that comes of a run, for whoever shows a cost ([`board::Shown`]).
    shown: Vec<Option<Made>>,
    earnest: bool,
    /// Hand tools and shoes for horses that nobody sells here or brings. Then they stand in no sum, from the first to the last: what the first way
    /// cost without them and the next one with those that could be made here meanwhile would hang on which was asked first.
    bare: Vec<GoodId>,
}

/// A plant of size 1 for a year: its wear, its ground and whoever minds it.
#[derive(Clone, Copy, Debug)]
struct Year {
    sum: Sum,
    hands: f64,
    /// Hours of overseeing and of clerking among those.
    office: [f64; 2],
}

impl Shelf for Closing<'_> {
    fn had(&self, good: GoodId) -> Had {
        self.read[good.index()].set(true);
        self.had[good.index()]
    }
}

pub(crate) fn of_town(town: &Town) -> Vec<CostLine> {
    let facts = town.facts();
    let packed = town.packed;
    let mut closing = Closing::open(town);
    acres::reap(&mut closing);

    let lying = lying(town);
    // How deep the ropes of the day reach in each kind of mine: what lies below that nobody here can have at any cost ([`crate::winds_to`]).
    let mut ropes: Vec<(BuildId, f64)> = Vec::new();
    let mut reaches = |build: Option<BuildId>, deep_m: f64| {
        let Some(b) = build else { return true };
        if !ropes.iter().any(|r| r.0 == b) { ropes.push((b, crate::winds_to(&town.look, town.id, b))); }
        ropes.iter().any(|r| r.0 == b && deep_m <= r.1)
    };
    for id in &packed.order {
        let flat = &packed.recipes[id.index()];
        let r = &facts.recipes[*id];
        let here = match flat.digs {
            None => true,
            // A recipe for digging is written for a depth and a richness. Only what lies
            // under this town's land counts, and only the way that is meant for it.
            Some(ore) => lying.iter().any(|(lode, deep_m, grade)| lode.bed.ore == ore && flat.lies.is_none_or(|at| at.holds(lode.bed.origin, *deep_m, *grade)) && reaches(flat.plant, *deep_m)),
        };
        let known = here
            && !r.forbidden
            && crate::may_spare(&town.look, town.id, &r.spares)
            && !r.makes.is_empty()
            && town.knows(flat.knows.of(&packed.ideas))
            && r.plant.is_none_or(|b| town.knows(packed.builds[b.index()].knows.of(&packed.ideas)));
        if known {
            closing.seen[id.index()] = true;
            closing.go_through(*id);
        }
    }
    closing.settle();
    let mut lines = closing.lines();
    // What a thing would cost in earnest hangs on the ground and on what people can do, and not on this week's market. So it is
    // reckoned once in four weeks, and stands as it was meanwhile, but for what has no cost any more.
    let was = town.last_week();
    let this_week = look_up_week(town) || town.look.board.towns.get(town.id).is_some_and(|t| knows_since_today(t, town.look.day));
    if !this_week && was.iter().any(|c| c.earnest.is_some()) {
        for (line, was) in lines.iter_mut().zip(was).filter(|(line, _)| line.cost.is_some()) { (line.earnest, line.earnest_by) = (was.earnest, was.earnest_by); }
        return lines;
    }
    closing.in_earnest();
    for (line, made) in lines.iter_mut().zip(&closing.made) {
        let Some(made) = made else { continue };
        (line.earnest, line.earnest_by) = (Some(Price::from_f64(made.cost)), made.recipe);
    }
    lines
}

/// Was this town founded yesterday? On its first evening nothing was known there, so that all that takes an idea had no cost.
pub fn knows_since_today(town: &board::TownLine, day: Day) -> bool { day - town.founded == 1 }

/// Is it the week in which this town reckons what things would cost in earnest?
fn look_up_week(town: &Town) -> bool {
    const WEEKS: u64 = 4;
    let own = town.look.board.towns.get(town.id).map_or(0, |t| t.key.0 % WEEKS);
    town.look.day.0.div_euclid(7) as i64 as u64 % WEEKS == own
}

impl<'c> Closing<'c> {
    fn open(town: &'c Town<'c>) -> Closing<'c> {
        let facts = town.facts();
        let packed = town.packed;
        let sold: Vec<bool> = facts.goods.ids().map(|g| town.price(g).is_some()).collect();
        let lately: Vec<f64> = facts.goods.ids().map(|g| town.lately(g).unwrap_or(NEVER)).collect();
        let fetched = |g: GoodId| {
            let mut brought = town.brought(g);
            let dug = town.dug_elsewhere(g);
            if dug.each < brought.each { brought = dug; }
            if let Some(asked) = town.offered(g).filter(|a| *a < brought.each) { brought = Had::here(asked); }
            if brought.can() && lately[g.index()] < brought.each { Had::here(lately[g.index()]) } else { brought }
        };
        let had: Vec<Had> = facts.goods.ids().map(|g| town.price(g).map_or_else(|| fetched(g), |p| town.or_brought(g, p))).collect();
        fn blank<T>(n: usize) -> Vec<Cell<Option<T>>> {
            (0..n).map(|_| Cell::new(None)).collect()
        }
        Closing {
            town,
            sold,
            lately,
            read: vec![Cell::new(false); facts.goods.len()],
            made: vec![None; facts.goods.len()],
            hours: blank(packed.kinds.len() * SCALES.len()),
            fires: blank(packed.fires.len()),
            years: blank(packed.builds.len()),
            wheels: town.wheels(),
            pumps: pumps(&town.reckon(town.waiting), f64::INFINITY).map(|w| w.cost),
            arms: arms(&town.reckon(town.waiting)),
            seen: vec![false; facts.recipes.len()],
            queued: vec![false; facts.recipes.len()],
            later: Vec::new(),
            fair: vec![None; facts.goods.len()],
            shown: vec![None; facts.goods.len()],
            earnest: false,
            bare: facts.goods.ids().filter(|g| facts.is_kit(*g) && !had[g.index()].can()).collect(),
            had,
        }
    }

    /// Goes through all recipes again of which something has got cheaper, until nothing does.
    fn settle(&mut self) {
        let mut at = 0;
        while at < self.later.len() {
            let id = self.later[at];
            at += 1;
            self.queued[id.index()] = false;
            self.go_through(id);
            if at > ROUNDS * self.town.packed.recipes.len().max(1) {
                limit::hold("cost.whole.rounds", at as f64, 0.0, 0.0);
                break;
            }
        }
        self.later.clear();
    }

    /// The same once more for whoever does not take the prices of today as given: what is sold here for more than
    /// a proper plant would ask goes in at what that would ask, and so does an ore that a little is sold of near by.
    /// What only falls off beside something else is left at its price: nobody can make more of it
    /// without the rest. But the price of a few hides is not that of a thousand, so where all that comes of a run would fetch more
    /// than the run costs everything gets cheaper alike, and the meat is not had for nothing.
    fn in_earnest(&mut self) {
        self.earnest = true;
        for (made, fair) in self.made.iter_mut().zip(&self.fair) { if fair.is_some() { *made = *fair; } }
        let facts = self.town.facts();
        for good in facts.goods.ids() {
            let at = good.index();
            let own = match &self.made[at] {
                Some(m) if m.recipe.is_some_and(|r| facts.recipes[r].main() == good) => Had::here(m.cost),
                _ => Had::NEVER,
            };
            let dug = self.town.dug_in_earnest(good);
            let least = if dug.each < own.each { dug } else { own };
            let before = self.had[at].each;
            if !least.can() || least.each >= before * (1.0 - STILL) { continue; }
            self.had[at] = least;
            self.sold[at] = false;
            self.lately[at] = NEVER;
            if self.read[at].get() { self.tell(good); }
        }
        self.settle();
    }

    /// An hour of a kind of work where there is so much of it in a year.
    pub fn hour(&self, kind: u32, scale: u8) -> Sum {
        let cell = &self.hours[kind as usize * SCALES.len() + scale as usize];
        if let Some(known) = cell.get() {
            return known;
        }
        let by = self.town.reckon(self.town.waiting);
        let cost = mix(&by, kind, SCALES[scale as usize], self.wheels, |_, _, _| {}).cost;
        cell.set(Some(cost));
        cost
    }

    fn fire(&self, flat: &Flat) -> Option<(GoodId, f64, f64)> {
        let Some(cell) = self.fires.get(flat.fire as usize) else { return None };
        if let Some(known) = cell.get() {
            return known;
        }
        let found = burnt(self.town, self, flat);
        cell.set(Some(found));
        found
    }

    fn year(&self, build: BuildId) -> Option<Year> {
        let cell = &self.years[build.index()];
        if let Some(known) = cell.get() {
            return known;
        }
        let year = self.stand(build);
        cell.set(Some(year));
        year
    }

    /// Hours of a clerk for one of the facts, with the desks and machines that are known.
    fn office_hour(&self, task: Task) -> f64 { if task == Task::Clerking { self.town.sheet.office } else { 1.0 } }

    fn stand(&self, id: BuildId) -> Option<Year> {
        let town = self.town;
        let build = &town.facts().builds[id];
        let size = Size::new(1.0);
        let raised = choices(self, |kind| town.hired(kind), town, id, None)?.by(&town.waiting);
        let mut sum = Sum::default();
        (sum.wear, sum.waiting) = raised.a_year(&size, &town.waiting, build.months);
        let mut hands = 0.0;
        let crew = town.packed.builds[id.index()].crew.of(&town.packed.work);
        for w in crew {
            sum += self.hour(w.kind, w.scale).times(w.hours * self.office_hour(town.packed.kinds[w.kind as usize].task));
            hands += w.hours;
        }
        let [floor, yard] = stands_on(build, &size);
        sum.ground = (floor + yard) * town.rent(ground_for(build.kind));
        Some(Year { sum, hands, office: has_office(town.packed, crew, 1.0) })
    }

    /// A run at size 1 by whoever does it as well as this town can. The same sum as in
    /// `run.rs`, from figures that were worked out once for all recipes.
    fn run(&self, id: RecipeId) -> Option<Sum> {
        let town = self.town;
        let packed = town.packed;
        let r = &town.facts().recipes[id];
        let flat = &packed.recipes[id.index()];
        let practice = Practice::of(&town.look, town.skill(flat.knows.of(&packed.ideas)));
        let mut sum = Sum::default();
        for (good, much) in &r.takes {
            let had = self.had(*good);
            if !had.can() {
                return None;
            }
            sum.goods += much * practice.takes * (had.each - had.way);
            sum.carriage += much * practice.takes * had.way;
        }
        for (good, much) in &r.wears {
            if self.bare.contains(good) { continue; }
            let had = self.had(*good);
            if !had.can() {
                return None;
            }
            sum.wear += much * (had.each - had.way);
            sum.carriage += much * had.way;
        }
        if flat.heat_mj > 0.0 {
            let (_, each, way) = self.fire(flat)?;
            sum.fuel += flat.heat_mj * (each - way);
            sum.carriage += flat.heat_mj * way;
        }
        if flat.current_kwh > 0.0 {
            sum.fuel += current(town, self)?.1 * flat.current_kwh / 1000.0;
        }
        let others = sum.wages;
        let mut hours = 0.0;
        for w in flat.work.of(&packed.work) {
            let much = w.hours * practice.hours;
            sum += self.hour(w.kind, w.scale).times(much * self.office_hour(packed.kinds[w.kind as usize].task));
            hours += much;
        }
        let mut lies = r.days;
        let mut plant = Sum::default();
        if let Some(build) = r.plant {
            let year = self.year(build)?;
            let runs = flat.runs * crate::run::by_sky(town, id);
            plant = year.sum.times(1.0 / runs);
            let hands = (hours * runs + year.hands) / town.year;
            let [judging, clerking] = office(town, hands, flat.moves_t * runs, year.office);
            for (task, much) in [(Task::Judging, judging), (Task::Clerking, clerking)] {
                if let Some(who) = packed.usual[task as usize] {
                    sum += self.hour(packed.general(who, task), 0).times(much / runs * self.office_hour(task));
                }
            }
            lies += town.look.given(&LIES);
        }
        if flat.kwh > 0.0 {
            // Those who stand there may wait for the wind with it.
            let turn = if flat.home { self.arms? } else { self.wheels?.for_a_crew((sum.wages - others + plant.wages) / flat.kwh) };
            // The water of a pit does not wait for the wind, and what only lifts it may do that for less.
            let steady = if flat.home { turn } else { self.wheels?.cost };
            let pump = self.pumps.filter(|p| !flat.home && p.total() < steady.total()).unwrap_or(steady);
            sum += turn.times(flat.kwh - flat.pumps);
            sum += pump.times(flat.pumps);
        }
        sum.waiting += sum.paid() * town.waiting.rate * lies / rate::YEAR;
        sum += plant;
        Some(sum)
    }

    fn go_through(&mut self, id: RecipeId) {
        if let Some(sum) = self.run(id) {
            let facts = self.town.facts();
            self.offer(&facts.recipes[id].makes, true, sum, Some(id));
        }
    }

    /// Something can be had for so much, with other things beside it. `named` says that
    /// the first is what it is done for.
    pub fn offer(&mut self, gives: &[(GoodId, f64)], named: bool, sum: Sum, recipe: Option<RecipeId>) {
        let town = self.town;
        let all = sum.total();
        if !all.is_finite() || all <= 0.0 || gives.is_empty() {
            return;
        }
        // What the land gives together parts its cost by what each fetches, or has fetched for years where nobody bought any on the last market day. By its
        // weight alone a cow cost two hundredths of a pound as long as nobody had bought one, where the plan of 1950 had her at six: every founder
        // in the country reckoned with meat for nothing, and 90 put up a slaughterhouse beside their cannery in the first weeks.
        let worth = |good: GoodId| { let now = town.fetches(good); if named || now > 0.0 { now } else { town.for_years(good) } };
        let brings = |g: &(GoodId, f64)| g.1 * worth(g.0);
        let weighs = |g: &(GoodId, f64)| g.1 * town.facts().goods[g.0].weight_t;
        let from = if named { 1 } else { 0 };
        let beside: f64 = gives[from..].iter().map(brings).sum();
        let left = (all - beside).max(0.0);
        let fetches = if named { brings(&gives[0]) } else { 0.0 };
        let fair = if fetches > 0.0 && fetches + beside > all { all * fetches / (fetches + beside) } else { left };
        let left = if self.earnest { fair } else { left };
        // What the main product is worth in this sum: its price, or else what is left for it
        // to bear.
        let main = if named { Some(brings(&gives[0])).filter(|b| *b > 0.0).unwrap_or(left) } else { 0.0 };
        let weight: f64 = gives.iter().map(weighs).sum();
        for (n, one) in gives.iter().enumerate().filter(|(_, g)| g.1 > 0.0) {
            let bears = if n < from {
                left
            } else if brings(one) > 0.0 {
                all * brings(one) / (main + beside)
            } else if weight > 0.0 && weighs(one) > 0.0 && !(recipe.is_some() && town.packed.sought[one.0.index()]) {
                all * weighs(one) / weight
            } else {
                continue;
            };
            let cost = (bears / one.1).max(town.least(one.0));
            let made = |cost: f64| Made { cost, recipe, sum: sum.times(cost / all), share: cost / all };
            if !self.earnest {
                let lower = |known: &mut Option<Made>, bears: f64| {
                    let its_part = made((bears / one.1).max(town.least(one.0)));
                    if known.is_none_or(|m| its_part.cost < m.cost) { *known = Some(its_part); }
                };
                if n < from { lower(&mut self.fair[one.0.index()], fair); }
                // The parts of all of them are the whole cost, also of a run that brings less than it takes.
                lower(&mut self.shown[one.0.index()], if n < from && main > 0.0 { all * main / (main + beside) } else { bears });
            }
            self.sinks(one.0, made(cost));
        }
    }

    fn sinks(&mut self, good: GoodId, made: Made) {
        let at = good.index();
        if self.made[at].is_some_and(|m| m.cost <= made.cost) {
            return;
        }
        self.made[at] = Some(made);
        let before = self.had[at].each;
        let now = self.town.as_ever(good, made.cost).min(self.lately[at]);
        if self.sold[at] || now >= before {
            return;
        }
        self.had[at] = Had::here(now);
        let sank = !before.is_finite() || before - now > STILL * before;
        if sank && self.read[at].get() {
            self.tell(good);
        }
    }

    /// Whoever reckoned with a dearer one reckons again.
    fn tell(&mut self, good: GoodId) {
        let facts = self.town.facts();
        let packed = self.town.packed;
        if facts.goods[good].burns.is_some() {
            self.fires.iter().for_each(|f| f.set(None));
        }
        for id in &facts.find.used_by[good] {
            self.again(*id);
        }
        for build in &packed.built_of[good.index()] {
            self.years[build.index()].set(None);
            for id in &packed.done_in[build.index()] {
                self.again(*id);
            }
        }
        if packed.current.contains(&good) {
            for id in facts.recipes.ids().filter(|id| packed.recipes[id.index()].current_kwh > 0.0) {
                self.again(id);
            }
        }
    }

    fn again(&mut self, id: RecipeId) {
        let at = id.index();
        if self.seen[at] && !self.queued[at] {
            self.queued[at] = true;
            self.later.push(id);
        }
    }

    fn lines(&self) -> Vec<CostLine> {
        let town = self.town;
        let facts = town.facts();
        // Hours of common work in a pound's worth of things here, by last week's page. At
        // the very beginning everything is taken to be work, and each week the ground and
        // the waiting in it drop out a step further down the chain.
        //
        // A thing brings along as many hours as there are in what was paid for it, and not all that it would take to make
        // it here: gravel that is had for a tenth of that holds a tenth of the hours. So there are never more hours in a pound's worth of
        // anything than a pound pays for. Counted by the measure the hours of what is sold far under its cost went into whatever is made
        // of it, from there into the mean, and from the mean into everything, more each week and without end.
        let (hours, pounds) = facts.goods.ids().fold((0.0, 0.0), |(h, p), g| {
            let (hours, own) = (town.hours_in(g), town.own(g));
            if hours > 0.0 && own.is_finite() && own > 0.0 { (h + hours / own, p + 1.0) } else { (h, p) }
        });
        let a_pound = if pounds > 0.0 { hours / pounds } else { 1.0 / town.sheet.common };
        let hours_in = |good: GoodId| {
            let (known, own, had) = (town.hours_in(good), town.own(good), self.had[good.index()]);
            let paid = had.each - had.way;
            if known > 0.0 && own.is_finite() && own > 0.0 { known / own * paid } else { paid * a_pound }
        };
        let soon = town.within_a_season(&|g| self.made[g.index()].is_some());
        let hours = |m: &Made| {
            let goods = match m.recipe {
                Some(id) => facts.recipes[id].takes.iter().map(|(g, n)| n * hours_in(*g)).sum::<f64>() * m.share,
                None => m.sum.goods * a_pound,
            };
            let bought = (m.sum.fuel + m.sum.wear + m.sum.carriage) * a_pound;
            (goods + bought + m.sum.wages / town.sheet.common) as f32
        };
        let line = |((made, shown), soon): ((&Option<Made>, &Option<Made>), bool)| {
            let Some(m) = made else { return CostLine { soon, ..CostLine::default() } };
            let shown = shown.as_ref().map_or(Shown::default(), |m| Shown { cost: Some(Price::from_f64(m.cost)), recipe: m.recipe, parts: m.sum.parts(), hours: hours(m) });
            CostLine { cost: Some(Price::from_f64(m.cost)), recipe: m.recipe, parts: m.sum.parts(), hours: hours(m), shown, soon, ..CostLine::default() }
        };
        self.made.iter().zip(&self.shown).zip(soon).map(line).collect()
    }
}


/// The ore that is known of under this town's land and round it: in which bed, how deep where it
/// is nearest, and how rich what is left of it.
fn lying<'a>(town: &Town<'a>) -> Vec<(&'a land::Lode, f64, f64)> {
    let look = &town.look;
    let Some(here) = look.board.towns.get(town.id) else { return Vec::new() };
    // As if its land were round, and somewhat further.
    let reach_m = maths::sqrt(here.area_km2.max(1.0) as f64 / maths::PI) * 1000.0 * look.given(&DIGS_TO);
    let mut found = Vec::new();
    for lies in look.board.beds_left(look.land).iter() {
        let (id, line) = (lies.bed, &look.board.lodes[lies.bed]);
        // A metre more than the reach, so that nothing hangs on how the circle was rounded.
        if lies.off_m(here.middle) > reach_m + 1.0 || line.known_t <= 0.0 || !look.board.has_heard_of_bed(town.id, board::LivesOn::Business, id) {
            continue;
        }
        let Some(lode) = look.land.beds.get(id) else { continue };
        // What a thing costs is what the next one costs, and the one after it. Three old doors in a ruin make no door cheaper
        // for a town that hangs a hundred in a year.
        if lode.heap.is_some() {
            let good = look.facts.ores[lode.bed.ore].good;
            let lies = lode.left.iter().map(|a| a.to_f64()).sum::<f64>() / look.facts.goods[good].weight_t.max(1e-12);
            if town.id.index() >= look.board.wares.rows() { continue; }
            if lies < look.board.wares[(town.id, look.facts.find.good_ware[good])].sold.to_f64().0 * rate::MONTHS_IN_YEAR { continue; }
        }
        let at = if lode.edge.holds(here.middle) {
            here.middle
        } else {
            // Compared in whole centimetres, and measured only where it may be the nearest.
            let far = |s: &Spot| {
                let (x, y) = (s.x as i64 - here.middle.x as i64, s.y as i64 - here.middle.y as i64);
                x * x + y * y
            };
            let least = lode.edge.0.iter().map(far).min().unwrap_or(i64::MAX);
            if maths::sqrt(least as f64) / geo::CM_IN_M > reach_m * (1.0 + 1.0e-9) {
                continue;
            }
            let most = least.saturating_add(least / 1_000_000_000 + 1);
            let nearest = lode.edge.0.iter().filter(|s| far(s) <= most).map(|s| (s.far(here.middle), *s)).fold((NEVER, here.middle), |a, b| if b.0 < a.0 { b } else { a });
            if nearest.0 > reach_m {
                continue;
            }
            nearest.1
        };
        let Some(depth) = look.land.lode_top_m(id, at) else { continue };
        // The best of what is left. Whoever digs takes that first.
        // Where people have dug for centuries the ore no longer lies where the bed comes to the surface.
        if let Some((_, grade)) = lode.next() { found.push((lode, depth + lode.dug_to_m(look.given(&crate::MINE_REACH)), grade)); }
    }
    found
}
