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

/// What a million kilocalories may fetch in a town of the old country, in hours of common work:
/// a stair from far under the field work in it to more than a third of a year for what feeds one
/// person. The prices of everything else are followed back once for each step.
const FOOD_HOURS: f64 = 40.0;
const A_STEP: f64 = 1.12;
const STEPS: usize = 32;
/// How often the farmers are asked what they would grow, before what every town fetches has
/// settled.
const FOOD_TRIED: usize = 16;
/// Each time they go so much less far, or all would sow at one price and none at the next.
const FOOD_CALMS: f64 = 0.85;
/// The same for beasts of work, which are asked about when corn is settled: so much dearer at a
/// time, and so often at most.
const BEASTS_DEARER: f64 = 1.25;
const BEASTS_TRIED: usize = 14;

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
    let opening = towns::plan(&land, &ways, &facts, beginning, Chance::new(beginning.seed));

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
        before: Vec::new(),
        bench: Bench::default(),
    };
    world.figures.make_room(towns, &world.facts);
    world.settle_prices(&opening);

    told.next(Said::new("world.begin.opening").with(Arg::Number(towns as f64, Unit::Count)), OPENING)?;
    world.lay_out(&opening);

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

impl World {
    /// Finds what a meal is worth in each town of the old country, and with it the first price
    /// of everything.
    ///
    /// Where people are many beside the good ground, corn has to be dear before the poorer
    /// fields are sown too, and what it leaves on the better ones is their rent. So the farmers
    /// are asked what they would grow at one price after another, until every town is fed by its
    /// own land or by a neighbour's ([`fields::Country::next_worth`]).
    fn settle_prices(&mut self, opening: &Opening) {
        let mut country = {
            let look = look!(self);
            fields::Country::draw(&look, opening)
        };
        let steps: Vec<(f64, f64)> = (0..STEPS)
            .map(|n| {
                let hours = FOOD_HOURS * maths::pow(A_STEP, n as f64);
                (hours, country.rent(&look!(self), hours))
            })
            .collect();
        let stair = |world: &World, beasts: &[(GoodId, f64)]| -> Vec<Vec<(WareId, Price)>> { steps.par_iter().map(|(food, rent)| world.first_prices(*food, *rent, beasts)).collect() };
        // Between two steps by ratio.
        let put = |world: &mut World, prices: &[Vec<(WareId, Price)>], worth: &[f64]| {
            for (t, hours) in worth.iter().enumerate() {
                let at = (maths::ln(hours / FOOD_HOURS) / maths::ln(A_STEP)).clamp(0.0, (STEPS - 1) as f64);
                let n = (at as usize).min(STEPS - 2);
                world.put_prices(TownId::new(t), &prices[n], &prices[n + 1], at - n as f64);
            }
        };
        let mut worth = vec![steps[STEPS / 2].0; opening.towns.len()];
        let mut prices = stair(self, &[]);
        let mut pace = 1.0;
        for _ in 0..FOOD_TRIED {
            put(self, &prices, &worth);
            let grown = country.grows(&look!(self));
            eprintln!("FEEDS {:.3} worth {:.0}..{:.0}", country.feeds(&grown), worth.iter().copied().fold(f64::INFINITY, f64::min), worth.iter().copied().fold(0.0, f64::max));
            worth = country.next_worth(&worth, &grown, pace).into_iter().map(|w| w.clamp(steps[0].0, steps[STEPS - 1].0)).collect();
            pace *= FOOD_CALMS;
        }

        // The same with the beasts that draw ploughs and carts. At what their keep costs a
        // farmer does better with sheep, and nobody would breed any.
        let people = opening.towns.iter().map(|t| (t.people + t.country_people) as f64).sum();
        // Of each that was short: what it fetches, and the dearest at which there were still too
        // few and the cheapest at which there were enough, all in hours.
        let hour = self.givens.get(&cost::FIRST_WAGE);
        let mut beasts: Vec<(GoodId, f64)> = Vec::new();
        let mut between: Vec<(f64, f64)> = Vec::new();
        for _ in 0..BEASTS_TRIED {
            let bred = {
                let look = look!(self);
                let roads = trade::old_hauls(&look, people);
                country.breeds(&look, &roads)
            };
            for (good, born, worn) in bred {
                let n = match beasts.iter().position(|b| b.0 == good) {
                    Some(n) => n,
                    None if born < worn => {
                        let Some(now) = self.board.wares[(TownId(0), self.facts.find.good_ware[good])].price else { continue };
                        beasts.push((good, now.to_f64() / hour));
                        between.push((0.0, f64::INFINITY));
                        beasts.len() - 1
                    }
                    None => continue,
                };
                let ((low, high), now) = (&mut between[n], &mut beasts[n].1);
                if born < worn { *low = low.max(*now) } else { *high = high.min(*now) }
                *now = if high.is_finite() { 0.5 * (*low + *high) } else { *now * BEASTS_DEARER };
            }
            if beasts.is_empty() { break; }
            prices = stair(self, &beasts);
            put(self, &prices, &worth);
        }
        for (b, (_, enough)) in beasts.iter_mut().zip(&between) { if enough.is_finite() { b.1 = *enough; } }
        prices = stair(self, &beasts);
        put(self, &prices, &worth);
        for (g, born, worn) in country.breeds(&look!(self), &trade::old_hauls(&look!(self), people)) { eprintln!("BREED {} born {born:.1} worn {worn:.1} price {:.2}", self.facts.goods[g].name, self.board.wares[(TownId(0), self.facts.find.good_ware[g])].price.map_or(0.0, |p| p.to_f64())); }
    }

    /// What everybody goes by until the first markets have met: every good at the hours in it
    /// by the cheapest way known in the first year, everything followed back to land and
    /// hands, and every hour at what common work is paid and learning adds.
    ///
    /// Rooms, ground and loans have no price until somebody lets or lends. Their owners know
    /// what they would take, and what cannot be made with what is known has no price either.
    ///
    /// Whatever feeds people is worth what the others are that do, by the kilocalories on the
    /// table (`cost::food_in`): `food` says how many hours of common work a million of them
    /// fetch. `rent` is what a hectare of ploughland is let for in a year, in hours too.
    /// Of `beasts` it is known already what they fetch, in hours.
    fn first_prices(&self, food: f64, rent: f64, beasts: &[(GoodId, f64)]) -> Vec<(WareId, Price)> {
        let facts = Arc::clone(&self.facts);
        let (hour, learning) = (self.givens.get(&cost::FIRST_WAGE), self.givens.get(&cost::LEARNING));
        let (patience, year_hours) = (self.givens.get(&cost::WAITING), self.givens.get(&cost::YEAR_HOURS));
        let terms = matter::Terms { learning, patience, year_hours, hectare_hours: rent };
        let on_table = cost::food_in(&facts);
        let off_the_land = facts.crops.rows().iter().flat_map(|c| &c.gives).chain(facts.herds.rows().iter().flat_map(|h| h.gives.iter().chain(&h.killed)));
        let mut eaten: Vec<(GoodId, f64)> = off_the_land.map(|(good, _)| (*good, on_table[good.index()] * food)).filter(|g| g.1 > 0.0).collect();
        eaten.retain(|g| beasts.iter().all(|b| b.0 != g.0));
        eaten.extend_from_slice(beasts);
        eaten.sort_by_key(|g| g.0);
        eaten.dedup_by_key(|g| g.0);
        let hours = matter::costs_beside(&facts, &|idea| facts.ideas[idea].year <= FIRST_YEAR, &terms, &eaten);
        let years = |t: &facts::Trade| t.school_years + t.work_years;
        let least = facts.trades.rows().iter().map(years).fold(f64::INFINITY, f64::min);
        facts
            .wares
            .iter()
            .filter_map(|(id, ware)| {
                let pounds = match ware {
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
