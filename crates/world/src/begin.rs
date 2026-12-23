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
    let opening = towns::plan(&land, &ways, &facts, &givens, beginning, Chance::new(beginning.seed));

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
    world.first_prices();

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
    /// What everybody goes by until the first markets have met: every good at the hours in it
    /// by the cheapest way known in the first year, everything followed back to land and
    /// hands, and every hour at what common work is paid and learning adds.
    ///
    /// Rooms, ground and loans have no price until somebody lets or lends. Their owners know
    /// what they would take, and what cannot be made with what is known has no price either.
    fn first_prices(&mut self) {
        let facts = Arc::clone(&self.facts);
        let (hour, learning) = (self.givens.get(&cost::FIRST_WAGE), self.givens.get(&cost::LEARNING));
        let (patience, year_hours) = (self.givens.get(&cost::WAITING), self.givens.get(&cost::YEAR_HOURS));
        let terms = matter::Terms { learning, patience, year_hours, ..matter::Terms::default() };
        let hours = matter::costs_in_hours(&facts, &|idea| facts.ideas[idea].year <= FIRST_YEAR, &terms);
        let years = |t: &facts::Trade| t.school_years + t.work_years;
        let least = facts.trades.rows().iter().map(years).fold(f64::INFINITY, f64::min);
        let first: Vec<(WareId, Price)> = facts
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
            .collect();
        for town in (0..self.board.wares.rows()).map(TownId::new) {
            for (ware, price) in &first {
                let line = &mut self.board.wares[(town, *ware)];
                line.price = Some(*price);
                line.slow = Some(*price);
                line.met = self.day;
                self.figures.guess(town, *ware, *price);
            }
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
