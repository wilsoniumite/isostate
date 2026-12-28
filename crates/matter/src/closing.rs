//! The chain that closes on itself (design page 6, "What a thing costs").
//!
//! Steel takes a steelworks, a steelworks takes steel. Followed far enough, every good
//! leans on every other, and yet each has a cost in hours. It is found from below: at
//! first nothing can be had at all. Then whatever hands can make from land alone has a
//! cost; then whatever can be made of that; and as each new good opens a cheaper way to an
//! older one, costs sink until nothing sinks any more. What never gets a cost cannot be
//! begun, however simple it would be if one already had it. No price is ever assumed.
//!
//! Costs only ever sink on the way, because everything a run takes is added up and
//! nothing taken off, so the sinking has an end and it does not matter in which order
//! the recipes are gone through.
//!
//! **Several goods from one run** share its cost by what each is worth. This is a convention
//! (page 6 says so); in a region the market decides.
//!
//! * What the run is for bears what is left when the others have borne their part. A cow is
//!   kept for milk, a hen for eggs, a hill bullock for more bullocks.
//! * What falls off beside and can be made for itself as well, gold beside copper, is worth
//!   what that costs, or what it is worth to its users where that is less. And it costs what it
//!   costs when made for itself: a tar burner's charcoal is never enough for the furnaces, and
//!   a thousandth part of gold in the copper does not make gold as cheap as copper.
//! * What only ever falls off, straw and hides, is worth a quarter of the main thing by the
//!   tonne, or what the best of its users would give where that is less. (What they would give
//!   is no measure by itself. Bark and hide both go into leather, and each alone could claim
//!   all that leather is worth; and the best user seldom wants all of it.)
//! * What somebody outside has said, what corn fetches where people are many or what a horse has
//!   to fetch before enough are bred, stands as it was said ([`close`]). It bears that much of
//!   every run that gives it, for whatever reason it is given, and the others are held against it.
//!
//! What a hide is worth is known only when leather has a cost, so the whole is reckoned a
//! few times over, each time with better shares.

use crate::{Terms, spine::hands};
use base::*;
use facts::{Catalogue, Crop, FarmWork, FieldWork, GROUND_HOURS, HAND_KW, Hours, LEARNING, Task, TurnsBy, YEAR_HOURS, load};
use rayon::prelude::*;
use std::collections::BTreeMap;

base::givens! { pub(crate) GIVENS:
    /// Hours to bring in a tonne of what is worn out, scrap or rags or old paper.
    PICKS = 40.0, "hours a tonne", Chosen, "a guess: a man and a barrow from door to door, two or three hundredweight a day and more from a works";
    /// What people ask for waiting.
    PATIENCE = 0.10, "a year", Chosen, "Stella, 19 Dec 2026";
    /// Rent of pasture and woodland beside ploughland.
    ROUGH_GROUND = 0.3, "share", Unchecked, "from memory of rentals: a third, and less on hills";
    /// Dry fodder that a hectare of pasture gives in a year.
    PASTURE = 3.0, "tonnes a hectare", Unchecked, "from memory, without any fertiliser";
    /// What a young beast eats beside a grown one, over the years it grows.
    YOUNG = 0.5, "share", Unchecked, "from memory";
    /// Hours to fell a tree, trim it and drag it to the road.
    FELL = 2.5, "hours a cubic metre", Unchecked, "from memory, with axe and horse";
    /// Hours to kill a beast in the yard and cut it up, for each tonne of what it gives.
    KILL = 25.0, "hours a tonne", Unchecked, "from memory: a man and a boy did an ox in half a day";
    /// What something that only ever falls off is taken to be worth beside the main thing, by
    /// the tonne, unless its users would give less.
    BESIDE = 0.25, "share", Unchecked, "about 1750 straw stood at an eighth of wheat, tallow and hides somewhat above beef, manure and slag at next to nothing: from memory, and the middle of a wide field";
    /// What a store of fodder may lose in a day and still feed a beast in spring.
    KEEPS = 0.004, "a day", Chosen, "leaves half of it after six months";
    /// Tonnes from a hectare above which a crop is lifted out of the ground and not picked.
    HEAVY = 6.0, "tonnes a hectare", Chosen, "between corn and roots; as in fields";
}

/// How often the shares in runs that give several goods are asked for again. Each time they go
/// half of the way, so what was wrong at first is a hundredth of that in the end.
const ASKED_AGAIN: usize = 7;
/// Steps from a thing that somebody wants back to what its stuff was cut from: ox, hide,
/// leather, shoe, and a few to spare.
const CHAIN: usize = 6;
/// What is less than this share of what something costs says nothing of its own worth.
const TRIFLE: f64 = 0.01;
/// Costs that sink by less than this share have stopped sinking.
const STILL: f64 = 1e-9;
/// Rounds before the reckoning is given up. Each round carries a cost one step further up
/// its chain, and no chain is this long.
const ROUNDS: usize = 5000;

/// The same number for others.
pub(crate) const PICKS_UP: f64 = PICKS.value;

const NEVER: f64 = f64::INFINITY;

impl Default for Terms {
    fn default() -> Self {
        Terms { learning: LEARNING.value, patience: PATIENCE.value, hectare_hours: GROUND_HOURS.value, year_hours: YEAR_HOURS.value }
    }
}

pub(crate) struct Closed {
    pub goods: Table<GoodId, Option<f64>>,
    /// Hours for one of the main product of each recipe, everything counted. None for a
    /// recipe that is not known or takes something that cannot be had.
    pub recipes: Table<RecipeId, Option<f64>>,
}

/// `set` are goods whose cost is known from elsewhere, in hours.
pub(crate) fn close(all: &Catalogue, known: &dyn Fn(IdeaId) -> bool, terms: &Terms, set: &[(GoodId, f64)]) -> Closed {
    let page = Page::open(all, known, terms, set, &[]);
    let (book, state) = settled(&page, terms.hectare_hours);
    let mut recipes = Table::filled(all.recipes.len(), None);
    for run in &book.runs {
        if let Some(id) = run.recipe {
            let whole = state.of_run(run);
            let (_, amount) = run.gives[0];
            recipes[id] = Some(whole * book.shares[run.first] / amount).filter(|c| c.is_finite());
        }
    }
    let goods = Table::from_vec(state.cost.rows().iter().map(|c| Some(*c).filter(|c| c.is_finite())).collect());
    Closed { goods, recipes }
}

/// Only the costs of the goods, for each of some rents of a hectare. Everything else is the same for all of
/// them and written out once.
pub(crate) fn close_at(all: &Catalogue, known: &dyn Fn(IdeaId) -> bool, terms: &Terms, rents: &[f64], set: &[(GoodId, f64)]) -> Vec<Table<GoodId, Option<f64>>> {
    let page = Page::open(all, known, terms, set, &[]);
    let one = |rent: &f64| Table::from_vec(settled(&page, *rent).1.cost.rows().iter().map(|c| Some(*c).filter(|c| c.is_finite())).collect());
    rents.par_iter().with_max_len(1).map(one).collect()
}

/// Hours to put up one of each of these.
pub(crate) fn raised(all: &Catalogue, known: &dyn Fn(IdeaId) -> bool, terms: &Terms, builds: &[BuildId], of: Option<MaterialId>) -> Vec<Option<crate::Raised>> {
    let page = Page::open(all, known, terms, &[], builds);
    let (book, state) = settled(&page, terms.hectare_hours);
    let bill = |id: BuildId| {
        let r = &book.raised.iter().find(|r| r.0 == id)?.1;
        // Of each part the way that is cheapest to own is built, and paid for in full.
        let part = |(part, ways): (&facts::BuildPart, &Vec<Way>)| {
            let asked = of.is_some() && ways.iter().any(|w| w.material == of);
            let (a_year, way) = ways.iter().filter(|w| !asked || w.material == of).map(|w| (state.of_way(w), w)).filter(|w| w.0.is_finite()).min_by(|a, b| a.0.total_cmp(&b.0))?;
            Some((part.name.clone(), way.material, a_year / way.a_year))
        };
        let parts = all.builds[id].parts.iter().zip(&r.parts).map(part).collect::<Option<Vec<_>>>()?;
        let work = state.of_work(&r.work);
        Some(crate::Raised { hours: work + parts.iter().map(|p| p.2).sum::<f64>(), work, parts })
    };
    builds.iter().map(|id| bill(*id)).collect()
}

/// The book with all costs sunk as far as they go, where a hectare is let for so much.
fn settled<'p>(page: &'p Page<'p>, rent: f64) -> (Book<'p>, State) {
    let none = Table::filled(page.all.goods.len(), false);
    let mut book = Book { page, rent, shares: page.runs.iter().flat_map(|r| &r.shares).copied().collect(), for_itself: none.clone(), firm: none.clone(), steady: none };
    let mut state = book.settle();
    if book.runs.iter().any(|r| r.gives.len() > 1) {
        book.for_itself = book.made_for_itself(&state);
        book.firm = book.on_firm_ground(&state);
        let firm_runs = book.runs.iter().filter(|run| book.is_firm(run, &book.firm) && state.of_run(run).is_finite());
        let steady: Vec<GoodId> = firm_runs
            .flat_map(|run| run.gives.iter().enumerate().filter(|(n, (good, _))| *n == 0 || !book.for_itself[*good]).map(|(_, (good, _))| *good))
            .collect();
        steady.into_iter().for_each(|good| book.steady[good] = true);
        book.let_begin(&state);
        for _ in 0..ASKED_AGAIN {
            state = book.settle();
            book.share_again(&state);
        }
        state = book.settle();
    }
    (book, state)
}

// ---------------------------------------------------------------- what is reckoned with

/// Work of one trade and one task that the same machines can take a share of.
type Kind = usize;

/// So many hours of a kind.
#[derive(Clone, Copy)]
struct Work {
    hours: f64,
    kind: Kind,
}

/// Anything that takes some goods and gives others: a run of a recipe, a hectare under a
/// crop, a cow for a year.
#[derive(Default)]
struct Run {
    recipe: Option<RecipeId>,
    /// The main product first, for the sake of which it is done, and what share of the cost
    /// each bears before anybody has asked what they are worth. From `first` on the book has what
    /// they bear by now.
    gives: Vec<(GoodId, f64)>,
    shares: Vec<f64>,
    first: usize,
    /// How many of `takes` go in. The others wear out.
    goes_in: usize,
    takes: Vec<(GoodId, f64)>,
    work: Vec<Work>,
    heat_mj: f64,
    /// Fuels that serve, with the megajoules in one measure.
    fuels: Vec<(GoodId, f64)>,
    power_kwh: f64,
    electric_kwh: f64,
    fodder_t: f64,
    /// A plant, and how much of its year a run takes.
    plant: Option<(BuildId, f64)>,
    /// Hectares, and whether it is rough ground, that is let for less.
    ground: (f64, bool),
    /// What waiting adds, as a share.
    waits: f64,
}

/// A plant as its owner sees it: each part with the ways of building it.
struct Raised {
    parts: Vec<Vec<Way>>,
    work: Vec<Work>,
    work_a_year: f64,
    crew: Vec<Work>,
    hectares: f64,
}

struct Way {
    material: Option<MaterialId>,
    goods: Vec<(GoodId, f64)>,
    work: Vec<Work>,
    power_kwh: f64,
    /// What it costs a year for each hour that was put into it: the longer it lasts, the less.
    a_year: f64,
}

/// Something that turns a wheel.
struct Mover {
    /// What it is, and the share of its price that goes with each hour it turns. None for bare
    /// hands.
    good: Option<(GoodId, f64)>,
    /// What a beast eats for each hour at work, its rest days counted.
    eats: Vec<(GoodId, f64)>,
    /// Megajoules burnt for each hour, and what can be burnt.
    burns_mj: f64,
    fuels: Vec<(GoodId, f64)>,
    minding: f64,
    kw: f64,
}

struct Machine {
    good: GoodId,
    /// Share of the machine's price that goes with each hour it runs.
    wear: f64,
    power_kwh: f64,
    burns: Vec<(GoodId, f64)>,
    /// Hours of its minders, at their pay.
    minding: f64,
    does_hours: f64,
    share: f64,
}

/// All that is known before anything is reckoned: who takes what, and what it is made in.
struct Page<'a> {
    all: &'a Catalogue,
    runs: Vec<Run>,
    raised: Vec<(BuildId, Raised)>,
    movers: Vec<Mover>,
    machines: Vec<Machine>,
    /// For each kind of work its pay, and the machines that can take a share.
    kinds: Vec<(f64, Vec<usize>)>,
    /// Goods that are electricity, and goods that keep through a winter and feed a beast.
    current: Vec<GoodId>,
    fodder: Vec<(GoodId, f64)>,
    /// Goods whose cost somebody has said, whatever it takes to make them.
    set: Table<GoodId, Option<f64>>,
    /// What it takes to pick one up. Nothing is cheaper.
    picked: Table<GoodId, f64>,
}

struct Book<'p> {
    page: &'p Page<'p>,
    /// Hours for which a hectare is let.
    rent: f64,
    /// What each good that a run gives bears of its cost, run after run ([`Run::first`]).
    shares: Vec<f64>,
    /// Goods that can be made for themselves. These are not to be had as what falls off beside
    /// something else.
    for_itself: Table<GoodId, bool>,
    /// Goods that can be followed down to a field, a herd, a wood or a mine, or to something
    /// whose cost is `set`, without passing by anything that only falls off beside something
    /// else. What these cost can be known before anybody asks what a hide is worth.
    firm: Table<GoodId, bool>,
    /// Goods that such a way gives, beside or for their own sake. Hides fall off a bullock, and
    /// nobody has to wait for an old ewe.
    steady: Table<GoodId, bool>,
}

impl<'p> std::ops::Deref for Book<'p> {
    type Target = Page<'p>;
    fn deref(&self) -> &Page<'p> { self.page }
}

/// Costs as far as they have sunk.
struct State {
    cost: Table<GoodId, f64>,
    /// By the kilowatt hour.
    power: f64,
    electric: f64,
    /// By the tonne.
    fodder: f64,
    /// An hour of each kind of work, machines doing their share.
    hour: Vec<f64>,
    /// A year of each plant.
    year: Table<BuildId, f64>,
    /// A hectare for a year, of good ground and of rough.
    hectare: [f64; 2],
}

fn sum(goods: &[(GoodId, f64)], cost: &Table<GoodId, f64>) -> f64 {
    goods.iter().map(|(g, n)| n * cost[*g]).sum()
}

fn least(of: impl Iterator<Item = f64>) -> f64 {
    of.fold(NEVER, f64::min)
}

/// What a megajoule costs by the cheapest of these fuels.
fn heat(fuels: &[(GoodId, f64)], cost: &Table<GoodId, f64>) -> f64 {
    least(fuels.iter().map(|(g, mj)| cost[*g] / mj))
}

/// Nought times never is no number, so what is not wanted is not asked for.
fn want(amount: f64, each: f64) -> f64 {
    if amount > 0.0 { amount * each } else { 0.0 }
}

impl State {
    fn of_work(&self, work: &[Work]) -> f64 {
        work.iter().map(|w| w.hours * self.hour[w.kind]).sum()
    }

    /// A year of one way of building a part.
    fn of_way(&self, way: &Way) -> f64 {
        way.a_year * (sum(&way.goods, &self.cost) + self.of_work(&way.work) + want(way.power_kwh, self.power))
    }

    fn of_run(&self, run: &Run) -> f64 {
        let goes_in = sum(&run.takes, &self.cost)
            + want(run.heat_mj, heat(&run.fuels, &self.cost))
            + want(run.power_kwh, self.power)
            + want(run.electric_kwh, self.electric)
            + want(run.fodder_t, self.fodder)
            + self.of_work(&run.work);
        let plant = run.plant.map_or(0.0, |(build, share)| share * self.year[build]);
        (goes_in + run.ground.0 * self.hectare[usize::from(run.ground.1)]) * (1.0 + run.waits) + plant
    }
}

// ---------------------------------------------------------------- opening the book

struct Kinds<'a> {
    all: &'a Catalogue,
    pay: &'a Table<TradeId, f64>,
    /// Numbers of the helpers known, in the order of `machines`.
    known: Vec<usize>,
    found: BTreeMap<(TradeId, Task, Vec<usize>), Kind>,
    kinds: Vec<(f64, Vec<usize>)>,
}

impl Kinds<'_> {
    fn work(&mut self, hours: &[Hours], recipe: Option<RecipeId>) -> Vec<Work> {
        hours.iter().filter(|h| h.hours > 0.0).map(|h| Work { hours: h.hours, kind: self.of(h.trade, h.task, recipe, None) }).collect()
    }

    /// So many hours of one part of a farm's work, where a reaper is of no use to whoever milks.
    fn on_farm(&mut self, hand: TradeId, work: FarmWork, hours: f64) -> Work {
        // Ploughing, carting and felling are strength; the rest is minding what one does
        // (design page 6).
        let task = if matches!(work, FarmWork::Plough | FarmWork::Cart | FarmWork::Fell) { Task::Hauling } else { Task::Tending };
        Work { hours, kind: self.of(hand, task, None, Some(work)) }
    }

    fn of(&mut self, trade: TradeId, task: Task, recipe: Option<RecipeId>, farm: Option<FarmWork>) -> Kind {
        // The machines of a trade stand in works. At a kitchen table there are only those that
        // name this very way of making, as in `cost`.
        let at_home = recipe.map(|r| &self.all.recipes[r]).is_some_and(|r| r.at_home && r.plant.is_none());
        let helps = |n: usize| {
            let h = &self.all.helpers[n];
            let anywhere = h.trades.is_empty() && h.recipes.is_empty();
            h.task == task
                && (!at_home && (anywhere || h.trades.contains(&trade)) || recipe.is_some_and(|r| h.recipes.binary_search(&r).is_ok()))
                && farm.is_none_or(|work| h.does.is_empty() || h.does.contains(&work))
        };
        let machines: Vec<usize> = self.known.iter().enumerate().filter(|(_, n)| helps(**n)).map(|(at, _)| at).collect();
        let next = self.kinds.len();
        let kind = *self.found.entry((trade, task, machines.clone())).or_insert(next);
        if kind == next {
            self.kinds.push((self.pay[trade], machines));
        }
        kind
    }
}

impl<'a> Page<'a> {
    /// `also` are builds to be reckoned beside the plants that the ways of making stand in.
    fn open(all: &'a Catalogue, known: &dyn Fn(IdeaId) -> bool, terms: &Terms, set: &[(GoodId, f64)], also: &[BuildId]) -> Page<'a> {
        let knows = |ideas: &[IdeaId]| ideas.iter().all(|i| known(*i));
        // A machine or a wall is paid for once and used for years. Each year has to bring
        // back its share with what was asked for waiting.
        let a_year = |years: f64| 1.0 / maths::annuity(terms.patience, years.max(0.1));
        let at_work = terms.year_hours.max(1.0);

        // An hour of each trade, in hours of the one that is learnt soonest.
        let years = |t: &facts::Trade| t.school_years + t.work_years;
        let common = least(all.trades.rows().iter().map(years)).min(1e6);
        let pay: Table<TradeId, f64> =
            Table::from_vec(all.trades.rows().iter().map(|t| maths::pow(1.0 + terms.learning, years(t) - common)).collect());

        let helpers: Vec<usize> = (0..all.helpers.len()).filter(|n| knows(&all.helpers[*n].knows)).collect();
        let machines = helpers
            .iter()
            .map(|n| {
                let h = &all.helpers[*n];
                Machine {
                    good: h.good,
                    wear: a_year(h.life_hours / at_work) / at_work + h.upkeep_share / h.life_hours,
                    power_kwh: h.power_kwh,
                    burns: h.burns.clone(),
                    minding: h.minding.iter().map(|m| m.hours * pay[m.trade]).sum(),
                    does_hours: h.does_hours,
                    share: h.share,
                }
            })
            .collect();
        let mut kinds = Kinds { all, pay: &pay, known: helpers, found: BTreeMap::new(), kinds: Vec::new() };

        let mut runs = Vec::new();
        for (id, r) in all.recipes.iter().filter(|(_, r)| !r.forbidden && !r.makes.is_empty() && knows(&r.knows) && ordinary(all, r)) {
            if r.plant.is_some_and(|b| !knows(&all.builds[b].knows)) {
                continue;
            }
            let mut takes = r.takes.clone();
            takes.extend(&r.wears);
            runs.push(Run {
                recipe: Some(id),
                goes_in: r.takes.len(),
                shares: first_shares(all, &r.makes),
                gives: r.makes.clone(),
                takes,
                work: kinds.work(&r.hours, Some(id)),
                heat_mj: r.heat_mj,
                fuels: burning_in(all, r.fuels.iter().copied()),
                power_kwh: r.power_kwh,
                electric_kwh: r.electric_kwh,
                plant: r.plant.map(|b| (b, 1.0 / r.runs_a_year)),
                waits: terms.patience * r.days / DAYS as f64,
                ..Default::default()
            });
        }
        on_the_land(all, &knows, terms, &mut kinds, &mut runs);

        let mut wanted: Vec<BuildId> = runs.iter().filter_map(|r| r.plant.map(|(b, _)| b)).chain(also.iter().copied()).collect();
        wanted.sort_unstable();
        wanted.dedup();
        let raised = wanted
            .into_iter()
            .map(|id| {
                let b = &all.builds[id];
                // Half the money lies idle for as long as the building takes.
                let idle = 1.0 + 0.5 * terms.patience * b.months / 12.0;
                let longest = b.parts.iter().map(|p| p.years).fold(1.0, f64::max);
                let parts = b
                    .parts
                    .iter()
                    .map(|part| {
                        let known_ways = part.ways.iter().filter(|w| knows(&w.knows));
                        let way = |w: &facts::PartWay| Way {
                            material: w.material,
                            goods: w.goods.clone(),
                            work: kinds.work(&w.hours, None),
                            power_kwh: w.power_kwh,
                            a_year: idle * a_year(w.years),
                        };
                        known_ways.map(way).collect()
                    })
                    .collect();
                let raised = Raised {
                    parts,
                    work: kinds.work(&b.hours, None),
                    work_a_year: idle * a_year(longest),
                    crew: kinds.work(&b.crew, None),
                    hectares: (b.floor_m2 + b.yard_m2) / HECTARE_M2,
                };
                (id, raised)
            })
            .collect();

        let mut movers = vec![Mover {
            good: None,
            eats: Vec::new(),
            burns_mj: 0.0,
            fuels: Vec::new(),
            minding: 1.0,
            kw: HAND_KW.value,
        }];
        for (id, good) in all.goods.iter() {
            // What only lifts water turns no mill, and by what it gives nobody reckons power.
            let Some(t) = good.turns.as_ref().filter(|t| t.kw > 0.0 && t.life_hours > 0.0 && !t.only_pumps) else { continue };
            // Here nobody waits for the wind, but a year with fewer hours in it spreads the
            // waiting, and the feed of idle days, over fewer.
            let year = if t.year_hours > 0.0 { t.year_hours } else { at_work };
            let feed: Vec<GoodId> = if t.feed.is_empty() && t.uses > 0.0 {
                all.goods.iter().filter(|(_, g)| g.burns.is_some() && !g.is_current()).map(|(id, _)| id).collect()
            } else {
                t.feed.clone()
            };
            movers.push(Mover {
                good: Some((id, a_year(t.life_hours / year) / year + t.upkeep_share / t.life_hours)),
                eats: if t.by == TurnsBy::Beast { good.uses.iter().map(|(g, n)| (*g, n / year)).collect() } else { Vec::new() },
                burns_mj: if t.uses > 0.0 { t.kw * 3.6 / t.uses } else { 0.0 },
                fuels: burning_in(all, feed.into_iter()),
                minding: t.minding,
                kw: t.kw,
            });
        }

        let current = all.goods.iter().filter(|(_, g)| g.is_current()).map(|(id, _)| id).collect();
        let kinds = kinds.kinds;
        let mut said = Table::filled(all.goods.len(), None);
        for (good, hours) in set { said[*good] = Some(*hours); }
        let mut first = 0;
        for run in &mut runs { (run.first, first) = (first, first + run.shares.len()); }
        let picked = Table::from_vec(all.goods.rows().iter().map(|g| g.weight_t * hands::UP.value).collect());
        Page { all, runs, raised, movers, machines, kinds, current, fodder: fodder(all), set: said, picked }
    }
}

impl Book<'_> {
    /// Lets costs sink from "cannot be had" until they sink no further.
    fn settle(&self) -> State {
        let all = self.all;
        let mut state = State {
            cost: Table::from_vec(self.set.rows().iter().map(|hours| hours.unwrap_or(NEVER)).collect()),
            power: NEVER,
            electric: NEVER,
            fodder: NEVER,
            hour: self.kinds.iter().map(|(pay, _)| *pay).collect(),
            year: Table::filled(all.builds.len(), NEVER),
            hectare: [self.rent, self.rent * ROUGH_GROUND.value],
        };
        let mut rounds = 0;
        loop {
            self.look_up(&mut state);
            let mut sank = false;
            for run in &self.runs {
                let whole = state.of_run(run);
                if !whole.is_finite() {
                    continue;
                }
                for (n, ((good, amount), share)) in run.gives.iter().zip(&self.shares[run.first..]).enumerate() {
                    let new = (whole * share / amount).max(self.picked[*good]);
                    let old = state.cost[*good];
                    // A furnace can live on scrap and paper on rags, but not all of them. And
                    // what has been said about a good is not said again by whoever makes it.
                    let is_shut = || self.set[*good].is_some() || (n > 0 && self.for_itself[*good]) || (self.steady[*good] && !self.is_firm(run, &self.firm));
                    if new < old && !is_shut() {
                        sank |= !old.is_finite() || old - new > STILL * old;
                        state.cost[*good] = new;
                    }
                }
            }
            rounds += 1;
            if !sank {
                return state;
            }
            if rounds >= ROUNDS {
                limit::hold("matter.closing.rounds", rounds as f64 + 1.0, 0.0, ROUNDS as f64);
                return state;
            }
        }
    }

    /// Works out from the costs of goods what everything costs that is no good: power,
    /// fodder, an hour with its machines, a year of a plant.
    fn look_up(&self, state: &mut State) {
        state.electric = least(self.current.iter().map(|g| state.cost[*g])) / 1000.0;
        state.fodder = least(self.fodder.iter().map(|(g, a_tonne)| state.cost[*g] * a_tonne));
        state.power = least(self.movers.iter().map(|m| {
            let itself = m.good.map_or(0.0, |(g, wear)| state.cost[g] * wear);
            let burnt = if m.burns_mj > 0.0 { m.burns_mj * heat(&m.fuels, &state.cost) } else { 0.0 };
            (itself + burnt + sum(&m.eats, &state.cost) + m.minding) / m.kw
        }));
        // What each machine asks for an hour of the work it takes over.
        let asks: Vec<f64> = self
            .machines
            .iter()
            .map(|m| {
                let turned = if m.power_kwh > 0.0 { m.power_kwh * state.power } else { 0.0 };
                (state.cost[m.good] * m.wear + turned + sum(&m.burns, &state.cost) + m.minding) / m.does_hours
            })
            .collect();
        for ((pay, machines), hour) in self.kinds.iter().zip(&mut state.hour) {
            let mut cheaper: Vec<usize> = machines.iter().copied().filter(|m| asks[*m] < *pay).collect();
            cheaper.sort_by(|a, b| asks[*a].total_cmp(&asks[*b]).then(a.cmp(b)));
            // The easiest work goes to a machine first. The cheapest one takes all that it
            // can do, the next what is left that it can do and the first cannot.
            let (mut done, mut whole) = (0.0, 0.0);
            for m in cheaper {
                let share = self.machines[m].share;
                if share > done {
                    whole += (share - done) * asks[m];
                    done = share;
                }
            }
            *hour = whole + (1.0 - done) * pay;
        }
        for (id, r) in &self.raised {
            // Of each part the way that is cheapest to own (`TREATIES.md`, 40).
            let parts: f64 = r.parts.iter().map(|ways| least(ways.iter().map(|w| state.of_way(w)))).sum();
            state.year[*id] = parts + r.work_a_year * state.of_work(&r.work) + state.of_work(&r.crew) + r.hectares * state.hectare[0];
        }
    }

    /// Goods for the sake of which something can be done, and that can still be had when they
    /// are never taken from what falls off beside another thing.
    fn made_for_itself(&mut self, state: &State) -> Table<GoodId, bool> {
        let mut own = Table::filled(self.all.goods.len(), false);
        for run in self.runs.iter().filter(|r| state.of_run(r).is_finite()) {
            own[run.gives[0].0] = true;
        }
        // Some can be begun only with what another run left over. Those stay with the others.
        loop {
            self.for_itself = own.clone();
            let alone = self.settle();
            let lost: Vec<GoodId> = own.iter().filter(|(g, own)| **own && !alone.cost[*g].is_finite()).map(|(g, _)| g).collect();
            if lost.is_empty() {
                return own;
            }
            lost.into_iter().for_each(|g| own[g] = false);
        }
    }

    /// A good that can be had on firm ground is not taken from anywhere else. But the firm way
    /// may come late and want a whole industry before it: when leather could be made of
    /// plastics, hides were forgotten, and without leather there was no belt to turn the works
    /// that make plastics. Whatever nobody could begin any more is let go again, and only that.
    fn let_begin(&mut self, before: &State) {
        loop {
            let now = self.settle();
            let lost = |g: GoodId| before.cost[g].is_finite() && !now.cost[g].is_finite();
            let mut freed: Vec<GoodId> = self
                .runs
                .iter()
                .filter(|run| !self.is_firm(run, &self.firm) && now.of_run(run).is_finite())
                .flat_map(|run| run.gives.iter().map(|g| g.0))
                .filter(|g| self.steady[*g] && lost(*g))
                .collect();
            // Where that opens nothing, everything that is lost has to be let go.
            if freed.is_empty() { freed = self.all.goods.ids().filter(|g| self.steady[*g] && lost(*g)).collect(); }
            if freed.is_empty() { return; }
            freed.into_iter().for_each(|g| self.steady[g] = false);
        }
    }

    /// Whether a run takes in nothing but firm goods. Then the first that it gives is firm.
    fn is_firm(&self, run: &Run, firm: &Table<GoodId, bool>) -> bool {
        run.takes[..run.goes_in].iter().all(|(g, _)| firm[*g])
    }

    fn on_firm_ground(&self, state: &State) -> Table<GoodId, bool> {
        // Nothing stands firmer than what has been said from outside.
        let mut firm = Table::from_vec(self.set.rows().iter().map(|hours| hours.is_some()).collect());
        loop {
            let more: Vec<GoodId> = self
                .runs
                .iter()
                .filter(|run| self.for_itself[run.gives[0].0] && !firm[run.gives[0].0] && self.is_firm(run, &firm) && state.of_run(run).is_finite())
                .map(|run| run.gives[0].0)
                .collect();
            if more.is_empty() {
                return firm;
            }
            more.into_iter().for_each(|good| firm[good] = true);
        }
    }

    /// Shares the cost of each run among its goods by what they were worth with the last
    /// costs. Half of the way, so that two goods do not chase each other.
    fn share_again(&mut self, state: &State) {
        // The most that each thing which only falls off can be worth: by the run that says least.
        let mut most = Table::filled(self.all.goods.len(), NEVER);
        for run in self.runs.iter().filter(|r| r.gives.len() > 1) {
            let whole = state.of_run(run);
            if !whole.is_finite() { continue; }
            let tonne = self.main_tonne(run, whole);
            for (good, _) in &run.gives[1..] {
                if !self.for_itself[*good] && self.set[*good].is_none() { most[*good] = f64::min(most[*good], BESIDE.value * tonne * self.all.goods[*good].weight_t); }
            }
        }
        let (users, silent) = self.worth(state, &most);
        let page = self.page;
        let mut shares = std::mem::take(&mut self.shares);
        for run in page.runs.iter().filter(|r| r.gives.len() > 1) {
            let whole = state.of_run(run);
            if !whole.is_finite() {
                continue;
            }
            let tonne = self.tonne(run, whole * shares[run.first]);
            let values: Vec<f64> = run
                .gives
                .iter()
                .enumerate()
                .map(|(n, (good, amount))| match (n == 0, self.for_itself[*good]) {
                    _ if self.set[*good].is_some() => amount * users[*good],
                    // Or more where its users would give more: bark does not make boards free.
                    (true, _) => (whole * shares[run.first]).max(amount * users[*good]),
                    (false, true) => amount * users[*good].min(state.cost[*good]),
                    (false, false) => {
                        let g = &self.all.goods[*good];
                        let most = BESIDE.value * tonne * g.weight_t;
                        let worth = if silent[*good] { most } else { users[*good].min(most) };
                        // Scrap and rags lie about in houses too. Nobody sells what his works cut
                        // off for less than it costs to go round with a barrow, since the next man
                        // has to go round. But that is no reason to pay more for scrap than for
                        // iron: when a tonne of steel costs twenty hours nobody goes round.
                        amount * if g.left_of.is_some() { worth.max(PICKS.value * g.weight_t).min(most) } else { worth }
                    }
                })
                .collect();
            let all: f64 = values.iter().sum();
            if all <= 0.0 || !all.is_finite() {
                continue;
            }
            for (share, value) in shares[run.first..].iter_mut().zip(&values) {
                *share = 0.5 * (*share + value / all);
            }
        }
        self.shares = shares;
    }

    /// What the main thing of a run costs by the tonne, when the others bear their part of the
    /// whole.
    fn main_tonne(&self, run: &Run, whole: f64) -> f64 { self.tonne(run, whole * self.shares[run.first]) }
    /// The same if it bears so much.
    fn tonne(&self, run: &Run, bears: f64) -> f64 {
        let (main, much) = run.gives[0];
        self.set[main].unwrap_or(bears / much) / self.all.goods[main].weight_t
    }

    /// What one of each good is worth to the best of its users: what they save by it. And of which
    /// goods their users say nothing.
    ///
    /// It must never be asked what a hide costs to find out what a hide is worth. So everything
    /// is held against firm goods. A good that serves a want is worth what the cheapest *other*
    /// firm good costs that serves as well. One that goes into a recipe is worth what the
    /// product costs by the cheapest firm way that does without it, or what that product is worth
    /// to its own users if that is less, less everything else the recipe takes. Where a good is
    /// a trifle in what is made of it, that says nothing of its worth; whether it is one is asked
    /// at the most that it could be worth (`most`), or a thing that has once become cheap would be
    /// a trifle for ever after. Only where all of this says nothing, as with what goes into walls,
    /// is it left at what it costs. What only falls off beside something has no such cost, since
    /// that is what is being asked: it is silent. One that nobody uses is worth nothing. A beast or a machine is worth what it saves in hands' hours before
    /// it is worn out, and what is `set` is worth just that.
    fn worth(&self, state: &State, most: &Table<GoodId, f64>) -> (Table<GoodId, f64>, Table<GoodId, bool>) {
        let all = self.all;
        let at_home = self.worth_at_home(state);
        // Every firm way to a good, with what one of it costs that way.
        let mut made: Table<GoodId, Vec<(usize, f64)>> = Table::filled(all.goods.len(), Vec::new());
        let whole: Vec<f64> = self.runs.iter().map(|run| state.of_run(run)).collect();
        for (n, run) in self.runs.iter().enumerate().filter(|(n, run)| whole[*n].is_finite() && self.is_firm(run, &self.firm)) {
            let (good, amount) = run.gives[0];
            made[good].push((n, whole[n] * self.shares[run.first] / amount));
        }
        let without = |product: GoodId, good: GoodId| {
            least(made[product].iter().filter(|(n, _)| self.runs[*n].takes.iter().all(|(g, _)| *g != good)).map(|(_, cost)| *cost))
        };
        let mut worth = at_home.clone();
        let mut silent = Table::filled(all.goods.len(), false);
        let mut heard = Table::filled(all.goods.len(), false);
        // From the shoe to the leather to the hide to the ox: one step of the chain each time.
        for _ in 0..CHAIN {
            let mut users = at_home.clone();
            for (n, run) in self.runs.iter().enumerate().filter(|(n, _)| whole[*n].is_finite()) {
                for (good, amount) in &run.takes[..run.goes_in] {
                    let asked = if most[*good].is_finite() { most[*good].max(state.cost[*good]) } else { state.cost[*good] };
                    if amount * asked < TRIFLE * whole[n] {
                        silent[*good] = true;
                        continue;
                    }
                    heard[*good] = true;
                    let brings = |(product, much): &(GoodId, f64)| {
                        if let Some(hours) = self.set[*product] {
                            return much * hours;
                        }
                        let users = if worth[*product] > 0.0 { worth[*product] } else { state.cost[*product] };
                        much * users.min(without(*product, *good))
                    };
                    let waits = 1.0 + run.waits;
                    let other = whole[n] - amount * state.cost[*good] * waits;
                    let much = (run.gives.iter().map(brings).sum::<f64>() - other) / (amount * waits);
                    if much.is_finite() {
                        users[*good] = users[*good].max(much);
                    }
                }
            }
            worth = users;
        }
        // By its cost alone nobody could tell what a horse is worth beside its dung. This is not
        // asked in the chain above: what a machine saves is the whole machine's, and each thing
        // that goes into it could claim all of it.
        for (n, machine) in self.machines.iter().enumerate().filter(|(_, m)| m.wear > 0.0) {
            let pay = self.kinds.iter().filter(|(_, helpers)| helpers.contains(&n)).map(|(pay, _)| *pay).fold(0.0, f64::max);
            let turned = if machine.power_kwh > 0.0 { machine.power_kwh * state.power } else { 0.0 };
            let saves = machine.does_hours * pay - turned - sum(&machine.burns, &state.cost) - machine.minding;
            if saves.is_finite() {
                worth[machine.good] = worth[machine.good].max(saves / machine.wear);
            }
        }
        // What walls and machines are made of, and what turns and feeds them.
        let built = self.raised.iter().flat_map(|(_, r)| r.parts.iter().flatten()).flat_map(|w| &w.goods).map(|(good, _)| *good);
        let burnt = self.machines.iter().flat_map(|m| &m.burns).chain(self.movers.iter().flat_map(|m| &m.eats)).map(|(good, _)| *good);
        let turned = self.movers.iter().filter_map(|m| m.good.map(|(good, _)| good));
        for good in built.chain(burnt).chain(turned).chain(self.machines.iter().map(|m| m.good)) {
            if worth[good] <= 0.0 && state.cost[good].is_finite() {
                worth[good] = state.cost[good];
                (silent[good], heard[good]) = (true, false);
            }
        }
        for (good, silent) in silent.iter_mut() { *silent &= !heard[good] && at_home[good] <= 0.0; }
        for (good, hours) in self.set.iter() {
            if let Some(hours) = hours {
                worth[good] = *hours;
            }
        }
        (worth, silent)
    }

    /// What goods are worth to those who eat, wear and burn them, and to beasts.
    fn worth_at_home(&self, state: &State) -> Table<GoodId, f64> {
        let all = self.all;
        let mut users = Table::filled(all.goods.len(), 0.0);
        // The cheapest of some goods for what each gives, leaving one out: of the firm ones if
        // there are any, or else of all.
        let other = |among: &[(GoodId, f64)], but: GoodId| {
            let cheapest = |firm: bool| {
                let others = among.iter().filter(|(g, _)| *g != but && (!firm || self.firm[*g]));
                least(others.map(|(g, gives)| state.cost[*g] / gives))
            };
            let firm = cheapest(true);
            if firm.is_finite() { firm } else { cheapest(false) }
        };
        // What lasts serves again in each of its years.
        let mut serving: Table<WantId, Vec<(GoodId, f64)>> = Table::filled(all.wants.len(), Vec::new());
        for (id, good) in all.goods.iter() {
            for (want, much) in &good.serves {
                serving[*want].push((id, much * good.lasts_years.max(1.0)));
            }
        }
        let burning = burning_in(all, all.goods.ids());
        let fodder: Vec<(GoodId, f64)> = self.fodder.iter().map(|(g, a_tonne)| (*g, 1.0 / a_tonne)).collect();
        for among in serving.rows().iter().chain([&burning, &fodder]) {
            for (good, gives) in among {
                let much = gives * other(among, *good);
                if much.is_finite() {
                    users[*good] = f64::max(users[*good], much);
                }
            }
        }
        users
    }
}

/// Square metres.
const HECTARE_M2: f64 = 10_000.0;
const DAYS: i32 = calendar::DAYS_IN_YEAR;

/// Before anybody has asked what things are worth, shares go by weight, and what falls off
/// beside counts for less. Where nothing weighs anything the main product bears it all.
fn first_shares(all: &Catalogue, gives: &[(GoodId, f64)]) -> Vec<f64> {
    let mut shares: Vec<f64> = gives
        .iter()
        .enumerate()
        .map(|(n, (good, amount))| amount * all.goods[*good].weight_t * if n == 0 { 1.0 } else { BESIDE.value })
        .collect();
    let whole: f64 = shares.iter().sum();
    if shares.first().is_some_and(|s| *s > 0.0) {
        shares.iter_mut().for_each(|s| *s /= whole);
    } else {
        shares.iter_mut().enumerate().for_each(|(n, s)| *s = if n == 0 { 1.0 } else { 0.0 });
    }
    shares
}

/// Digging is reckoned for the ordinary richness of the commonest kind of an ore. There is a
/// richer lode somewhere, and it is soon gone.
fn ordinary(all: &Catalogue, r: &facts::Recipe) -> bool {
    let (Some(ore), Some(lies)) = (r.digs.map(|o| &all.ores[o]), r.lies) else { return true };
    // What people left lying is no way of making a thing: there is as much of it as there is.
    if ore.is_old() { return false; }
    let washed = |f: &facts::Formed| matches!(f.origin, facts::Origin::RiverGravel | facts::Origin::Beach);
    let within = |grade: f64| grade >= lies.from_grade && grade <= lies.to_grade;
    // Each way of digging is for lodes or for gravel, and is held against its own.
    let commonest = |gravel: bool| ore.formed.iter().filter(|f| washed(f) == gravel).max_by(|a, b| a.share.total_cmp(&b.share));
    let kinds: Vec<&facts::Formed> = [commonest(false), commonest(true)].into_iter().flatten().collect();
    kinds.is_empty() || kinds.iter().any(|f| within(f.grade[1]))
}

/// Those of some goods that burn, with the megajoules in a measure.
fn burning_in(all: &Catalogue, goods: impl Iterator<Item = GoodId>) -> Vec<(GoodId, f64)> {
    goods.filter_map(|g| Some((g, all.goods[g].burns?.mj))).filter(|(_, mj)| *mj > 0.0).collect()
}

/// Fodder is whatever a field gives that keeps through a winter: grain, hay, roots in a
/// clamp. With each, how many of its measures weigh a tonne.
fn fodder(all: &Catalogue) -> Vec<(GoodId, f64)> {
    let mut goods: Vec<GoodId> = all.crops.rows().iter().filter_map(|c| c.gives.first()).map(|(g, _)| *g).collect();
    goods.sort_unstable();
    goods.dedup();
    let eaten = |g: &facts::Good| g.family == "food" && g.weight_t > 0.0 && g.spoils_a_day < KEEPS.value;
    goods.into_iter().filter(|g| eaten(&all.goods[*g])).map(|g| (g, 1.0 / all.goods[g].weight_t)).collect()
}

/// Which part of a farm's work something is that a crop asks for. Whatever leaves straw is
/// cut as corn is, what weighs many tonnes is lifted, and the rest is picked. As in `fields`.
fn on_farm(work: FieldWork, crop: &Crop, straw: Option<GoodId>) -> FarmWork {
    match work {
        FieldWork::Plough => FarmWork::Plough,
        FieldWork::Sow => FarmWork::Sow,
        FieldWork::Weed => FarmWork::Weed,
        FieldWork::Thresh => FarmWork::Thresh,
        FieldWork::Hay => FarmWork::Hay,
        FieldWork::Water => FarmWork::Water,
        FieldWork::Reap if crop.gives.iter().any(|(g, _)| Some(*g) == straw) => FarmWork::Reap,
        FieldWork::Reap if crop.yields_t_ha > HEAVY.value && crop.waits_years <= 0.0 => FarmWork::Lift,
        FieldWork::Reap => FarmWork::Pick,
    }
}

/// Fields, herds and woods, each written as a run for a year.
fn on_the_land(all: &Catalogue, knows: &dyn Fn(&[IdeaId]) -> bool, terms: &Terms, kinds: &mut Kinds<'_>, runs: &mut Vec<Run>) {
    // The files name who works in the fields. Without that trade it is whoever hauls.
    let usual = |task: Task| all.trades.iter().find(|(_, t)| t.usual_for.contains(&task)).map(|(id, _)| id);
    let Some(farmhand) = all.trade("farmhand").or_else(|| usual(Task::Hauling)) else { return };
    let mut push = |gives: Vec<(GoodId, f64)>, run: Run| {
        let gives: Vec<(GoodId, f64)> = gives.into_iter().filter(|(_, n)| *n > 0.0).collect();
        if !gives.is_empty() {
            runs.push(Run { shares: first_shares(all, &gives), gives, ..run });
        }
    };

    let straw = all.good("straw");
    for crop in all.crops.rows().iter().filter(|c| knows(&c.knows)) {
        let work = crop.hours.iter().map(|(work, much)| kinds.on_farm(farmhand, on_farm(*work, crop, straw), *much)).collect();
        let gives = crop.leaves(crop.yields_t_ha);
        // A vineyard is let and tended for years before it bears.
        push(gives, Run { work, ground: (1.0, false), waits: terms.patience * crop.waits_years, ..Default::default() });
    }

    let manure = all.good("manure");
    let heaviest_first = |gives: &mut Vec<(GoodId, f64)>| {
        let weight = |(good, n): &(GoodId, f64)| if Some(*good) == manure { 0.0 } else { n * all.goods[*good].weight_t };
        let at = (0..gives.len()).max_by(|a, b| weight(&gives[*a]).total_cmp(&weight(&gives[*b])).then(b.cmp(a)));
        if let Some(at) = at.filter(|at| weight(&gives[*at]) > 0.0) {
            gives[..=at].rotate_right(1);
        }
    };
    for herd in all.herds.rows().iter().filter(|h| knows(&h.knows)) {
        let eats = herd.eats_t * herd.mouths(herd.reared, YOUNG.value);
        // It is kept for what it gives alive, and if that is nothing but dung, for its young.
        let mut gives = herd.gives.clone();
        let for_young = gives.iter().all(|(good, _)| Some(*good) == manure);
        heaviest_first(&mut gives);
        gives.insert(if for_young { 0 } else { gives.len() }, (herd.good, herd.young_a_year * herd.reared));
        // The others go to the butcher in their first weeks. What each good comes to is one line.
        for (good, n) in &herd.calf {
            let n = n * herd.young_a_year * (1.0 - herd.reared);
            match gives.iter_mut().find(|g| g.0 == *good) {
                Some(g) => g.1 += n,
                None => gives.push((*good, n)),
            }
        }
        let run = Run {
            work: vec![kinds.on_farm(farmhand, FarmWork::Beasts, herd.hours_a_year)],
            fodder_t: eats * (1.0 - herd.grass),
            ground: (eats * herd.grass / PASTURE.value, true),
            waits: terms.patience * herd.grown_years * 0.5,
            ..Default::default()
        };
        push(gives, run);
        let meat_t: f64 = herd.killed.iter().map(|(g, n)| n * all.goods[*g].weight_t).sum();
        let killing = kinds.on_farm(farmhand, FarmWork::Other, KILL.value * meat_t);
        let run = Run { takes: vec![(herd.good, 1.0)], goes_in: 1, work: vec![killing], ..Default::default() };
        let mut killed = herd.killed.clone();
        heaviest_first(&mut killed);
        push(killed, run);
    }

    // Old paper lies about wherever things wear out, and costs the walk from door to door. What
    // works cut off as well, like scrap iron, is left to them: there is never enough of it, and
    // a price as if there were would close every mine.
    let picked: Vec<GoodId> = all.goods.iter().filter(|(id, g)| g.left_of.is_some() && all.find.made_by[*id].is_empty()).map(|(id, _)| id).collect();
    if let Some(hauler) = usual(Task::Hauling) {
        for scrap in picked {
            let work = kinds.on_farm(hauler, FarmWork::Other, PICKS.value * all.goods[scrap].weight_t);
            push(vec![(scrap, 1.0)], Run { work: vec![work], ..Default::default() });
        }
    }

    // Of all trees one in the middle: the quickest grow in few places. A wood of every age is
    // cut a little each year, so nobody waits eighty years for a beam.
    let mut years: Vec<f64> = all.plants.rows().iter().filter(|p| p.timber_m3_ha > 0.0).map(|p| p.grown_years.max(1.0) / p.timber_m3_ha).collect();
    years.sort_by(f64::total_cmp);
    let years_m3 = years.get(years.len() / 2).copied().unwrap_or(NEVER);
    if let Some(timber) = all.good(load::TIMBER).filter(|_| years_m3.is_finite()) {
        let felling = kinds.on_farm(farmhand, FarmWork::Fell, FELL.value);
        let run = Run { work: vec![felling], ground: (years_m3, true), ..Default::default() };
        push(vec![(timber, 1.0)], run);
    }
}
