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
//! **Several goods from one run** share its cost by what each is worth to whoever uses it.
//! What a hide is worth is known only when leather has a cost, so the whole is reckoned
//! a few times over, each time with better shares. This is a convention (page 6 says so).
//! In a region the market decides.

use crate::{Terms, spine::hands};
use base::*;
use facts::{Catalogue, Crop, FarmWork, FieldWork, HAND_KW, Hours, Measure, Task, TurnsBy, load};
use std::collections::BTreeMap;

base::givens! { pub(crate) GIVENS:
    /// What a year of learning adds to an hour's pay, as a share, before any region has
    /// wages of its own.
    LEARNING = 0.06, "a year", Unchecked, "what later studies of schooling find, six to ten in a hundred, from memory";
    /// What people ask for waiting.
    PATIENCE = 0.10, "a year", Chosen, "Stella, 19 Dec 2026";
    /// Hours of common work that a hectare of ploughland is let for by the year.
    HECTARE = 200.0, "hours", Unchecked, "England about 1750: twelve shillings an acre, at sixteen pence a day of ten hours, from memory";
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
    /// Hours in a year that hands are at work, and a machine beside them. A region goes by
    /// the working year of `cost`; this is for whoever asks before there is one.
    AT_WORK = 2576.0, "hours a year", Read, "men in England in 1760: Voth 2001, table 5 (comparison/numbers/world.csv), as in cost";
    /// What a by-product is taken to be worth beside the main one, by the tonne, before
    /// anybody has asked who uses it.
    BESIDE = 0.25, "share", Chosen, "only where the reckoning begins; it hardly shows in the end";
    /// What a store of fodder may lose in a day and still feed a beast in spring.
    KEEPS = 0.004, "a day", Chosen, "leaves half of it after six months";
    /// Tonnes from a hectare above which a crop is lifted out of the ground and not picked.
    HEAVY = 6.0, "tonnes a hectare", Chosen, "between corn and roots; as in fields";
}

/// How often the shares in runs that give several goods are asked for again. They settle
/// by the third time or not at all: two goods with no other use may lean on each other.
const ASKED_AGAIN: usize = 4;
/// Costs that sink by less than this share have stopped sinking.
const STILL: f64 = 1e-9;
/// Rounds before the reckoning is given up. Each round carries a cost one step further up
/// its chain, and no chain is this long.
const ROUNDS: usize = 5000;

const NEVER: f64 = f64::INFINITY;

impl Default for Terms {
    fn default() -> Self {
        Terms { learning: LEARNING.value, patience: PATIENCE.value, hectare_hours: HECTARE.value, year_hours: AT_WORK.value }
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
    let mut book = Book::open(all, known, terms);
    for (good, hours) in set { book.set[*good] = Some(*hours); }
    let mut state = book.settle();
    if book.runs.iter().any(|r| r.gives.len() > 1) {
        for _ in 0..ASKED_AGAIN {
            book.share_again(&state);
            state = book.settle();
        }
    }
    let mut recipes = Table::filled(all.recipes.len(), None);
    for run in &book.runs {
        if let Some(id) = run.recipe {
            let whole = state.of_run(run);
            let (_, amount) = run.gives[0];
            recipes[id] = Some(whole * run.shares[0] / amount).filter(|c| c.is_finite());
        }
    }
    let goods = Table::from_vec(state.cost.rows().iter().map(|c| Some(*c).filter(|c| c.is_finite())).collect());
    Closed { goods, recipes }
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
    /// The main product first, and what share of the cost each bears.
    gives: Vec<(GoodId, f64)>,
    shares: Vec<f64>,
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
    /// Hours that ground is let for.
    ground: f64,
    /// What waiting adds, as a share.
    waits: f64,
}

/// A plant as its owner sees it: each part with the ways of building it.
struct Raised {
    parts: Vec<Vec<Way>>,
    work: Vec<Work>,
    work_a_year: f64,
    crew: Vec<Work>,
    ground: f64,
}

struct Way {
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

struct Book<'a> {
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
        (goes_in + run.ground) * (1.0 + run.waits) + plant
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

impl<'a> Book<'a> {
    fn open(all: &'a Catalogue, known: &dyn Fn(IdeaId) -> bool, terms: &Terms) -> Book<'a> {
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
        for (id, r) in all.recipes.iter().filter(|(_, r)| !r.forbidden && !r.makes.is_empty() && knows(&r.knows)) {
            if r.plant.is_some_and(|b| !knows(&all.builds[b].knows)) {
                continue;
            }
            let mut takes = r.takes.clone();
            takes.extend(&r.wears);
            runs.push(Run {
                recipe: Some(id),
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

        let mut wanted: Vec<BuildId> = runs.iter().filter_map(|r| r.plant.map(|(b, _)| b)).collect();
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
                    ground: (b.floor_m2 + b.yard_m2) / HECTARE_M2 * terms.hectare_hours,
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
            let Some(t) = good.turns.as_ref().filter(|t| t.kw > 0.0 && t.life_hours > 0.0) else { continue };
            // Here nobody waits for the wind, but a year with fewer hours in it spreads the
            // waiting, and the feed of idle days, over fewer.
            let year = if t.year_hours > 0.0 { t.year_hours } else { at_work };
            let feed: Vec<GoodId> = if t.feed.is_empty() && t.uses > 0.0 {
                all.goods.iter().filter(|(_, g)| g.burns.is_some() && g.measure != Measure::Mwh).map(|(id, _)| id).collect()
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

        let current = all.goods.iter().filter(|(_, g)| g.measure == Measure::Mwh).map(|(id, _)| id).collect();
        let kinds = kinds.kinds;
        Book { all, runs, raised, movers, machines, kinds, current, fodder: fodder(all), set: Table::filled(all.goods.len(), None) }
    }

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
                for ((good, amount), share) in run.gives.iter().zip(&run.shares).filter(|((good, _), _)| self.set[*good].is_none()) {
                    // Nothing is cheaper than picking it up.
                    let new = (whole * share / amount).max(all.goods[*good].weight_t * hands::UP.value);
                    let old = state.cost[*good];
                    if new < old {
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
            state.year[*id] = parts + r.work_a_year * state.of_work(&r.work) + state.of_work(&r.crew) + r.ground;
        }
    }

    /// Shares the cost of each run among its goods by what they were worth with the last
    /// costs. Half of the way, by ratio, so that two goods do not chase each other.
    fn share_again(&mut self, state: &State) {
        let worth = self.worth(state);
        for run in self.runs.iter_mut().filter(|r| r.gives.len() > 1) {
            let values: Vec<f64> = run.gives.iter().map(|(g, n)| n * worth[*g]).collect();
            let all: f64 = values.iter().sum();
            if all <= 0.0 || !all.is_finite() {
                continue;
            }
            for (share, value) in run.shares.iter_mut().zip(&values) {
                *share = maths::sqrt(*share * value / all);
            }
            let whole: f64 = run.shares.iter().sum();
            if whole > 0.0 {
                run.shares.iter_mut().for_each(|s| *s /= whole);
            } else {
                run.shares = first_shares(self.all, &run.gives);
            }
        }
    }

    /// What one of each good is worth to the best of its users: what they save by it. A
    /// good that serves a want is worth what the cheapest other good costs that serves as
    /// well. One that goes into a recipe is worth what the product costs by its cheapest
    /// way, less everything else the recipe takes. One that nobody uses is worth nothing.
    fn worth(&self, state: &State) -> Table<GoodId, f64> {
        let all = self.all;
        let mut worth = Table::filled(all.goods.len(), 0.0);
        let mut at_least = |good: GoodId, much: f64| {
            if much.is_finite() && much > worth[good] {
                worth[good] = much;
            }
        };
        // What lasts serves again in each of its years.
        let serves = |g: &facts::Good, much: f64| much * g.lasts_years.max(1.0);
        let mut unit: Table<WantId, f64> = Table::filled(all.wants.len(), NEVER);
        for (id, good) in all.goods.iter() {
            for (want, much) in &good.serves {
                unit[*want] = unit[*want].min(state.cost[id] / serves(good, *much));
            }
        }
        let burning = burning_in(all, all.goods.ids());
        let hearth = heat(&burning, &state.cost);
        for (id, good) in all.goods.iter() {
            for (want, much) in &good.serves {
                at_least(id, unit[*want] * serves(good, *much));
            }
        }
        for (id, mj) in &burning {
            at_least(*id, mj * hearth);
        }
        for run in &self.runs {
            let whole = state.of_run(run);
            if !whole.is_finite() {
                continue;
            }
            let brings: f64 = run.gives.iter().map(|(g, n)| n * state.cost[*g]).sum();
            for (good, amount) in &run.takes {
                let other = whole - amount * state.cost[*good] * (1.0 + run.waits);
                at_least(*good, (brings - other) / (amount * (1.0 + run.waits)));
            }
        }
        // What walls and machines are made of is worth its cost to whoever builds.
        for (_, raised) in &self.raised {
            for (good, _) in raised.parts.iter().flatten().flat_map(|w| &w.goods) {
                at_least(*good, state.cost[*good]);
            }
        }
        for (n, machine) in self.machines.iter().enumerate() {
            at_least(machine.good, state.cost[machine.good]);
            // And a team or a machine what it saves in hands' hours before it is worn out. By
            // its cost alone nobody could tell what a horse is worth beside its dung.
            let pay = self.kinds.iter().filter(|(_, m)| m.contains(&n)).map(|(pay, _)| *pay).fold(0.0, f64::max);
            let turned = if machine.power_kwh > 0.0 { machine.power_kwh * state.power } else { 0.0 };
            let saves = machine.does_hours * pay - turned - sum(&machine.burns, &state.cost) - machine.minding;
            if machine.wear > 0.0 { at_least(machine.good, saves / machine.wear); }
            for (good, _) in &machine.burns {
                at_least(*good, state.cost[*good]);
            }
        }
        for (good, a_tonne) in &self.fodder {
            at_least(*good, state.fodder / a_tonne);
        }
        for (good, hours) in self.set.iter() {
            if let Some(hours) = hours { worth[good] = *hours; }
        }
        worth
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
    let rough = terms.hectare_hours * ROUGH_GROUND.value;
    let mut push = |gives: Vec<(GoodId, f64)>, run: Run| {
        let gives: Vec<(GoodId, f64)> = gives.into_iter().filter(|(_, n)| *n > 0.0).collect();
        if !gives.is_empty() {
            runs.push(Run { shares: first_shares(all, &gives), gives, ..run });
        }
    };

    let straw = all.good("straw");
    for crop in all.crops.rows().iter().filter(|c| knows(&c.knows)) {
        let work = crop.hours.iter().map(|(work, much)| kinds.on_farm(farmhand, on_farm(*work, crop, straw), *much)).collect();
        let gives = crop
            .gives
            .iter()
            .enumerate()
            .map(|(n, (good, each))| (*good, crop.yields_t_ha * each * if n == 0 { 1.0 - crop.seed } else { 1.0 }))
            .collect();
        // A vineyard is let and tended for years before it bears.
        push(gives, Run { work, ground: terms.hectare_hours, waits: terms.patience * crop.waits_years, ..Default::default() });
    }

    for herd in all.herds.rows().iter().filter(|h| knows(&h.knows)) {
        // Whoever keeps a grown beast keeps its young until they are grown.
        let mouths = 1.0 + herd.young_a_year * herd.grown_years * YOUNG.value;
        let eats = herd.eats_t * mouths;
        let mut gives = herd.gives.clone();
        gives.push((herd.good, herd.young_a_year));
        let run = Run {
            work: vec![kinds.on_farm(farmhand, FarmWork::Beasts, herd.hours_a_year)],
            fodder_t: eats * (1.0 - herd.grass),
            ground: eats * herd.grass / PASTURE.value * rough,
            waits: terms.patience * herd.grown_years * 0.5,
            ..Default::default()
        };
        push(gives, run);
        let meat_t: f64 = herd.killed.iter().map(|(g, n)| n * all.goods[*g].weight_t).sum();
        let killing = kinds.on_farm(farmhand, FarmWork::Other, KILL.value * meat_t);
        let run = Run { takes: vec![(herd.good, 1.0)], work: vec![killing], ..Default::default() };
        push(herd.killed.clone(), run);
    }

    // Of all trees the one that gives most timber for the ground it stands on. A wood of
    // every age is cut a little each year, so nobody waits eighty years for a beam.
    let years_m3 = least(all.plants.rows().iter().filter(|p| p.timber_m3_ha > 0.0).map(|p| p.grown_years.max(1.0) / p.timber_m3_ha));
    if let Some(timber) = all.good(load::TIMBER).filter(|_| years_m3.is_finite()) {
        let felling = kinds.on_farm(farmhand, FarmWork::Fell, FELL.value);
        let run = Run { work: vec![felling], ground: years_m3 * rough, ..Default::default() };
        push(vec![(timber, 1.0)], run);
    }
}
