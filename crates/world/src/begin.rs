//! How a region begins (design page 15).
//!
//! The land is cut, the plan of the old country drawn, and every part opens to it with a
//! guess of its own. Then the region lives for some years unseen, until prices, stocks and
//! people have settled on what its own rules make of them. What the guesses were is soon
//! forgotten.
//!
//! The day on which it is laid out is no day like others: nobody acts and no market meets.
//! What the parts ask for as they open (purses, streets, the first churches) is carried out
//! and heard, and the board is written for the first time.

use crate::day::Bench;
use crate::given::REMEMBERED;
use crate::kept::Ground;
use crate::paid::Passed;
use crate::parts::take_calls;
use crate::wares::Figures;
use crate::{Parts, Stopped, Waiting, World};
use base::calendar::{DAYS_IN_YEAR, FIRST_YEAR};
use base::*;
use board::{Beginning, Board, Done, Opening};
use books::Books;
use facts::{Catalogue, Ware};
use land::Land;
use planet::{Planet, Region};
use rayon::prelude::*;
use std::sync::Arc;
use ways::Ways;

/// How far along each piece of the work is when it begins. Only for the bar on the screen:
/// about how the time divides when the years before are twenty.
const CUTTING: f32 = 0.0;
const WATER: f32 = 0.12;
const PLANNING: f32 = 0.15;
const PRICES: f32 = 0.18;
const OPENING: f32 = 0.19;
const LIVING: f32 = 0.22;

/// Hours of common work for which a hectare of ploughland may be let in a town of the old country:
/// a stair from next to nothing to more than anybody would give. The prices of everything are
/// followed back once for each step.
const LET_FOR: f64 = 20.0;
const A_STEP: f64 = 1.6;
const STEPS: usize = 14;
/// How often households and makers are asked what they would use; and how often farmers each time
/// what they would grow, before every price at which they are asked has settled.
const TRIED: usize = 12;
const GROWN: usize = 6;
/// How far a good of the land goes at once to where as much is grown as is wanted: an eleventh of
/// the ratio. A farmer turns over a tenth of his field for one in a hundred.
const TOWARDS: f64 = 0.09;
/// Something that nobody grows though it would fetch so many times what it costs does not grow
/// here at all.
const NEVER_GROWN: f64 = 6.0;
/// Rounds in which the plan of the year follows the prices each time, and those in which it
/// closes when they stand.
const FOLLOWS: usize = 3;
const CLOSES: usize = 40;

/// Whoever waits, and what they are told.
struct Told<'a> { waiting: &'a dyn Waiting, day: Day }

impl Told<'_> {
    /// Says what comes next. An error if nobody waits any more.
    fn next(&self, said: Said, share: f32) -> Result<(), Stopped> {
        if self.waiting.stop() {
            return Err(Stopped { day: self.day, faults: Vec::new(), others: vec![Stopped::LET_GO.to_string()] });
        }
        self.waiting.stage(said, share);
        Ok(())
    }
}

pub(crate) fn begin(planet: &Planet, region: &Region, facts: Arc<Catalogue>, beginning: &Beginning, givens: Givens, waiting: &dyn Waiting) -> Result<World, Stopped> {
    let days = beginning.years_before.max(0) * DAYS_IN_YEAR;
    // The day before the first that is lived.
    let day = Day::FIRST - (days + 1);
    let mut told = Told { waiting, day };

    told.next(Said::new("world.begin.cutting"), CUTTING)?;
    let land = Land::cut(planet, region, &facts);
    told.next(Said::new("world.begin.water"), WATER)?;
    let ways = Ways::from_water(&land, &facts);
    told.next(Said::new("world.begin.planning"), PLANNING)?;
    let mut opening = towns::plan(&land, &ways, &facts, &givens, beginning, Chance::new(beginning.seed));

    told.next(Said::new("world.begin.prices"), PRICES)?;
    let towns = opening.towns.len();
    let mut world = World {
        seed: beginning.seed,
        day,
        ground: Arc::new(Ground { land: land.clone(), facts: Arc::clone(&facts) }),
        books: Books::new(&facts),
        board: Board {
            // As if it had been written last night, though there is little on it yet.
            day: day - 1i32,
            wares: Cross::new(towns, facts.wares.len()),
            costs: Cross::new(towns, facts.goods.len()),
            ..Board::default()
        },
        coin: Passed::new(facts.wares.len()),
        figures: Figures::default(),
        facts,
        givens,
        land,
        ways,
        parts: Parts::default(),
        calls: Vec::new(),
        carried: Vec::new(),
        changed: Vec::new(),
        heaps: Default::default(),
        before: Vec::new(),
        bench: Bench::default(),
    };
    world.figures.make_room(towns, &world.facts);
    // While the first day is being thought out its towns stand on the board already, with what is
    // known in them, so that everybody's sums are those of later days.
    world.board.towns = Table::from_vec(towns::lines(&world.land, &opening));
    world.what_is_known(&opening);
    opening.year = world.think_out(&opening);

    told.next(Said::new("world.begin.opening").with(Arg::Number(towns as f64, Unit::Count)), OPENING)?;
    world.lay_out(&opening);
    world.bench.planned = std::mem::take(&mut opening.year);

    let least = world.givens.get(&REMEMBERED) as f32;
    let mut before: Vec<_> = std::mem::take(&mut world.before);
    for n in 0..days {
        // A word every month: often enough to see it move, and to be let go of soon.
        if n % 30 == 0 {
            let share = LIVING + (1.0 - LIVING) * n as f32 / days as f32;
            told.day = world.day;
            told.next(Said::new("world.begin.living").with(Arg::Year((world.day + 1).year())), share)?;
        }
        before.append(&mut world.live(&[])?.happenings);
        // Kept short as it grows, since most of it is small.
        if n % DAYS_IN_YEAR == 0 {
            before.retain(|h| h.weight >= least);
        }
    }
    before.retain(|h| h.weight >= least);
    world.before = before;
    waiting.stage(Said::new("world.begin.ready"), 1.0);
    Ok(world)
}

/// What each part says of a usual year, at one set of prices.
struct Asks { folk: people::Folk, land: Vec<board::LandYear>, upkeep: Vec<board::Takes>, carts: board::Takes }

impl Asks {
    fn with(&self) -> board::YearAsks<'_> { board::YearAsks { folk: &self.folk, land: &self.land, upkeep: &self.upkeep, carts: &self.carts } }
}

/// What a row of steps says at a place between two of them, by ratio; and the place where it says so
/// much.
fn between(steps: &[f64], at: f64) -> f64 {
    let at = at.clamp(0.0, (steps.len() - 1) as f64);
    let n = (at as usize).min(steps.len() - 2);
    steps[n] * maths::pow(steps[n + 1] / steps[n], at - n as f64)
}
fn back(steps: &[f64], x: f64) -> f64 {
    let n = steps.partition_point(|s| *s < x).clamp(1, steps.len() - 1) - 1;
    (n as f64 + maths::ln(x / steps[n]) / maths::ln(steps[n + 1] / steps[n]).max(1e-9)).clamp(0.0, (steps.len() - 1) as f64)
}

impl World {
    /// Thinks out the first day: what everything fetches in each town of the old country, and what
    /// is grown, made and used there in a usual year ([`board::TownYear`]).
    ///
    /// Neither can be known without the other. Where people are many beside the good ground, corn
    /// has to be dear before the poorer fields are sown too, and what it leaves on the better ones
    /// is their rent. Whatever is worn, burnt and drunk is grown on the same land. So farmers are
    /// asked what they would grow at one price after another, and households and makers what they
    /// would use, until every town has what it needs from its own land or by a neighbour's
    /// ([`fields::Country::next_worth`]) and of no good of the land there is more or less than is
    /// wanted. A country that has lived so for centuries has long found that out.
    ///
    /// What nobody can have in this country, because it does not grow in its climate or lies in no
    /// hill of it, has no price, and nobody asks for it (design page 10).
    fn think_out(&mut self, opening: &Opening) -> Vec<board::TownYear> {
        let goods = self.facts.goods.len();
        // Every sum of a day goes by one sheet of prices (`cost`). Here they are tried one after
        // another on the same day, so each trial is a night of its own, and the last of them is the
        // night before the first day.
        let last_night = self.board.day;
        self.board.day = last_night - (TRIED * GROWN + 12) as i32;
        let on_table = cost::food_in(&self.facts);
        let (mut country, mut year) = {
            let look = look!(self);
            (fields::Country::draw(&look, opening), works::OldYear::begin(&look, opening, &people::Folk::of(&look, opening)))
        };
        let of_the_land = country.goods(&self.facts);
        let corn_of = self.corn(&on_table);
        // For how much a hectare is let in each town, by the steps of the stair.
        let mut lets = vec![STEPS as f64 / 2.0; opening.towns.len()];
        // How many times what it costs each good of the land fetches, and what is not to be had.
        let mut dear = vec![1.0f64; goods];
        let mut never = vec![false; goods];
        for _ in 0..TRIED {
            let corn = self.put_worth(&lets, &dear, &never, &corn_of);
            let asks = self.asks(opening, &mut country, false);
            year.go_on(&look!(self), opening, &asks.with(), FOLLOWS);
            let asked = year.asks_of_the_land();
            let mut uses = vec![0.0f64; goods];
            for g in &of_the_land { uses[g.index()] = asked.iter().map(|t| t[g.index()]).sum(); }
            let mut land = asks.land;
            for n in 0..GROWN {
                let mut gives = vec![0.0f64; goods];
                for (g, n) in land.iter().flat_map(|l| &l.gives) { gives[g.index()] += n; }
                let was = dear.clone();
                for k in of_the_land.iter().map(|g| g.index()) {
                    if never[k] || uses[k] <= 0.0 && gives[k] <= 0.0 { continue; }
                    let lacks = (uses[k].max(gives[k] * 1e-3) / gives[k].max(uses[k] * 1e-3)).clamp(0.3, 3.0);
                    dear[k] *= maths::pow(lacks, TOWARDS);
                    if gives[k] < 0.02 * uses[k] && dear[k] > NEVER_GROWN { never[k] = true; }
                }
                if n + 1 == GROWN {
                    // Between the towns corn is dearer where the land round about does not feed the
                    // people.
                    let table = |give: &dyn Fn(usize) -> f64| -> Vec<f64> { (0..land.len()).map(give).collect() };
                    let grown = table(&|t| land[t].gives.iter().map(|(g, n)| n * on_table[g.index()]).sum());
                    let eaten = table(&|t| of_the_land.iter().map(|g| asked[t][g.index()] * on_table[g.index()]).sum());
                    let worth: Vec<f64> = lets.iter().map(|at| between(&corn, *at)).collect();
                    for (at, hours) in lets.iter_mut().zip(country.next_worth(&worth, &grown, &eaten, 0.5)) { *at = back(&corn, hours); }
                    break;
                }
                self.dearer(&was, &dear, &never);
                land = country.year(&look!(self), false);
            }
            // What all corn has become dearer or cheaper by is said by what ground is let for, so that
            // whatever else stands on it feels it too.
            let (sum, all) = corn_of.iter().filter(|k| !never[**k]).fold((0.0, 0.0), |s, k| (s.0 + maths::ln(dear[*k]) * uses[*k] * on_table[*k], s.1 + uses[*k] * on_table[*k]));
            let mean = maths::exp(sum / f64::max(all, 1e-9));
            for k in &corn_of { dear[*k] /= mean; }
            for at in &mut lets { *at = back(&corn, between(&corn, *at) * mean); }
            { let mut gives = vec![0.0f64; goods]; for (g, n) in land.iter().flat_map(|l| &l.gives) { gives[g.index()] += n; } eprintln!("TRY let {:.2} corn {:.0} owners {:.0} worst {}", lets[0], between(&corn, lets[0]), year.owners_have(), of_the_land.iter().map(|g| g.index()).filter(|k| !never[*k] && uses[*k] > 0.0 && !(0.7..1.4).contains(&(gives[*k] / uses[*k]))).map(|k| format!("{} {:.2}/{:.1}", self.facts.goods[GoodId::new(k)].name, gives[k] / uses[k], dear[k])).collect::<Vec<_>>().join(", ")); }
        }
        // What hangs from something that is not to be had is not to be had either.
        loop {
            self.put_worth(&lets, &dear, &never, &corn_of);
            let asks = self.asks(opening, &mut country, true);
            let lost = year.not_to_be_had(&look!(self), opening, &asks.with());
            eprintln!("LOST {}", lost.iter().map(|g| self.facts.goods[*g].name.clone()).collect::<Vec<_>>().join(", "));
            if lost.is_empty() { break; }
            lost.into_iter().for_each(|g| never[g.index()] = true);
        }
        self.board.day = last_night;
        let asks = self.asks(opening, &mut country, true);
        let look = look!(self);
        year.go_on(&look, opening, &asks.with(), CLOSES);
        year.write(&look, opening, &asks.with())
    }

    /// Everybody who knows a part of a usual year says it, at the prices on the board. `whole` asks
    /// every farmer and not some of them.
    fn asks(&self, opening: &Opening, country: &mut fields::Country, whole: bool) -> Asks {
        let look = look!(self);
        cost::make_ready(&look);
        let mut upkeep = state::usual(&look, opening);
        for (all, more) in upkeep.iter_mut().zip(building::usual(&look, opening)) {
            all.goods.extend(more.goods);
            all.hours.extend(more.hours);
        }
        Asks { folk: people::Folk::of(&look, opening), land: country.year(&look, whole), upkeep, carts: trade::usual_carts(&look) }
    }

    /// Whatever of the plough feeds people, itself or as flour.
    fn corn(&self, on_table: &[f64]) -> Vec<usize> {
        let mut out: Vec<usize> = self.facts.crops.rows().iter().filter(|c| c.waits_years <= 0.0).filter_map(|c| c.gives.first()).map(|g| g.0.index()).filter(|k| on_table[*k] > 0.0).collect();
        out.sort_unstable();
        out.dedup();
        out
    }

    /// Some goods of the land have become dearer or cheaper than they were, in every town alike.
    /// What is made of them follows when the prices are worked out afresh.
    fn dearer(&mut self, was: &[f64], now: &[f64], never: &[bool]) {
        self.board.day = self.board.day + 1;
        for g in self.facts.goods.ids().filter(|g| was[g.index()] != now[g.index()] || never[g.index()]) {
            let ware = self.facts.find.good_ware[g];
            for t in 0..self.board.wares.rows() {
                let line = &mut self.board.wares[(TownId::new(t), ware)];
                let price = line.price.filter(|_| !never[g.index()]).map(|p| p.times(now[g.index()] / was[g.index()]).max(Price(1)));
                (line.price, line.slow) = (price, price);
            }
        }
    }

    /// Puts on the board what everything fetches in each town where a hectare is let for so much
    /// (a place on the stair), what comes off the land is so many times dearer than it costs, and
    /// some of it is not to be had. It is another night then. Tells what a million kilocalories of
    /// corn cost at each step, in hours.
    fn put_worth(&mut self, lets: &[f64], dear: &[f64], never: &[bool], corn_of: &[usize]) -> Vec<f64> {
        self.board.day = self.board.day + 1;
        let world = &*self;
        let stair: Vec<Vec<(WareId, Price)>> = (0..STEPS).into_par_iter().map(|n| world.first_prices(LET_FOR * maths::pow(A_STEP, n as f64), dear, never)).collect();
        let on_table = cost::food_in(&self.facts);
        let hour = self.givens.get(&cost::FIRST_WAGE);
        let costs = stair.iter().map(|step| {
            let price = |k: &usize| step.iter().find(|w| w.0 == self.facts.find.good_ware[GoodId::new(*k)]).map(|w| w.1.to_f64() / hour / on_table[*k]);
            let mut all: Vec<f64> = corn_of.iter().filter(|k| !never[**k]).filter_map(price).collect();
            all.sort_by(f64::total_cmp);
            all.get(all.len() / 4).copied().unwrap_or(1.0)
        }).collect();
        for (t, at) in lets.iter().enumerate() {
            let at = at.clamp(0.0, (STEPS - 1) as f64);
            let n = (at as usize).min(STEPS - 2);
            self.put_prices(TownId::new(t), &stair[n], &stair[n + 1], at - n as f64);
        }
        costs
    }

    /// What each town has always known, on the board before anybody asks what a thing costs.
    fn what_is_known(&mut self, opening: &Opening) {
        let knowing = {
            let look = look!(self);
            knowing::Knowing::open(&look, opening, &mut board::Tray::new())
        };
        let night = board::Night {
            day: self.day,
            facts: &self.facts,
            givens: &self.givens,
            books: &self.books,
            land: &self.land,
            ways: &self.ways,
            chance: Chance::new(self.seed),
        };
        board::Part::post(&knowing, &night, &mut self.board);
    }

    /// What everybody goes by until the first markets have met: every good at the hours in it
    /// by the cheapest way known in the first year, everything followed back to land and
    /// hands, and every hour at what common work is paid and learning adds.
    ///
    /// Rooms, ground and loans have no price until somebody lets or lends. Their owners know
    /// what they would take, and what cannot be made with what is known has no price either.
    ///
    /// `rent` is what a hectare of ploughland is let for in a year, in hours of common work. Where
    /// people are many beside the good ground it is high, and everything is dear that takes much
    /// ground: beef more than bread, and bread more than what bears well here. `dear` says by how
    /// much a good of the land fetches more or less than that, and `never` what is not to be had.
    fn first_prices(&self, rent: f64, dear: &[f64], never: &[bool]) -> Vec<(WareId, Price)> {
        let facts = &self.facts;
        let (hour, learning) = (self.givens.get(&cost::FIRST_WAGE), self.givens.get(&cost::LEARNING));
        let (patience, year_hours) = (self.givens.get(&cost::WAITING), self.givens.get(&cost::YEAR_HOURS));
        let terms = matter::Terms { learning, patience, year_hours, hectare_hours: rent };
        let known = |idea: IdeaId| facts.ideas[idea].year <= FIRST_YEAR;
        let plain = matter::costs_beside(facts, &known, &terms, &[]);
        let set: Vec<(GoodId, f64)> = facts.goods.ids().filter(|g| (dear[g.index()] - 1.0).abs() > 1e-6).filter_map(|g| Some((g, plain.get(g).copied().flatten()? * dear[g.index()]))).collect();
        let hours = if set.is_empty() { plain } else { matter::costs_beside(facts, &known, &terms, &set) };
        let years = |t: &facts::Trade| t.school_years + t.work_years;
        let least = facts.trades.rows().iter().map(years).fold(f64::INFINITY, f64::min);
        facts
            .wares
            .iter()
            .filter_map(|(id, ware)| {
                let pounds = match ware {
                    Ware::Good(good) if never[good.index()] => return Some((id, Price(0))),
                    Ware::Good(good) => hours.get(*good).copied().flatten()? * hour,
                    Ware::Hours(trade) => hour * maths::pow(1.0 + learning, years(&facts.trades[*trade]) - least),
                    Ware::Room(_) | Ware::Ground(_) | Ware::Loan(_) => return None,
                };
                Some((id, Price::from_f64(pounds).max(Price(1))))
            })
            .collect()
    }

    /// Writes on a town's page what stands between two steps, `share` of the way from the one to
    /// the other.
    fn put_prices(&mut self, town: TownId, low: &[(WareId, Price)], high: &[(WareId, Price)], share: f64) {
        for ((ware, a), (_, b)) in low.iter().zip(high) {
            if a.0 <= 0 {
                // Not to be had in this country.
                let line = &mut self.board.wares[(town, *ware)];
                (line.price, line.slow) = (None, None);
                continue;
            }
            let price = Price::from_f64(a.to_f64() * maths::pow(b.to_f64() / a.to_f64(), share)).max(Price(1));
            let line = &mut self.board.wares[(town, *ware)];
            line.price = Some(price);
            line.slow = Some(price);
            line.met = self.day;
            self.figures.guess(town, *ware, price);
        }
    }

    /// Opens every part, carries out what they ask for and lets them hear of it.
    fn lay_out(&mut self, opening: &Opening) {
        let (parts, mut trays) = {
            let look = look!(self);
            Parts::open(&look, opening)
        };
        self.parts = parts;
        // From tonight on `towns` writes them itself.
        self.board.towns = Table::default();
        let mut news = Vec::new();
        let mut tomorrow = Vec::new();
        take_calls(&mut trays, &mut tomorrow);
        trays.iter_mut().for_each(|t| news.append(&mut t.tells));
        let mut done = Done::default();
        self.carry_out(&mut trays, &mut done);
        self.evening(done, tomorrow, &mut news, true);
        self.before = news;
    }
}
