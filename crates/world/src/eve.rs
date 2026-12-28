//! The evening before the first day: what this world lends to whoever lays out its country (`first_day`), and what an evening is here. And the
//! years that a region lives unseen before anybody plays, if it is asked to, until its own rules have put right what the plan has wrong.

use crate::day::Bench;
use crate::given::REMEMBERED;
use crate::kept::Ground;
use crate::market_day::in_order;
use crate::paid::Passed;
use crate::parts::{MANY, take_calls};
use crate::wares::Figures;
use crate::{Parts, Stopped, Waiting, World};
use base::calendar::DAYS_IN_YEAR;
use base::*;
use board::{Beginning, Done, Happening, Opening, TradeDone, Tray};
use books::Books;
use facts::Catalogue;
use first_day::{Drawn, Eve, Evening};
use planet::{Planet, Region};
use std::sync::Arc;

/// Where years are lived beforehand they take most of the time, so all that comes before them is no more than this part of the bar on the screen.
const LIVING: f32 = 0.22;

/// Whoever waits, while the first part of the bar fills.
struct AtFirst<'a> { waiting: &'a dyn Waiting, part: f32 }

impl Waiting for AtFirst<'_> {
    fn stage(&self, said: Said, share: f32) { self.waiting.stage(said, share * self.part); }
    fn stop(&self) -> bool { self.waiting.stop() }
}

pub(crate) fn begin(planet: &Planet, region: &Region, facts: Arc<Catalogue>, beginning: &Beginning, givens: Givens, waiting: &dyn Waiting) -> Result<World, Stopped> {
    let let_go = |day: Day| Stopped { day, faults: Vec::new(), others: vec![Stopped::LET_GO.to_string()] };
    let days = beginning.years_before.max(0) * DAYS_IN_YEAR;
    let at_first = AtFirst { waiting, part: if days > 0 { LIVING } else { 1.0 } };
    let mut world: World = first_day::begin(planet, region, facts, beginning, givens, &at_first).map_err(|_| let_go(beginning.eve()))?;

    let least = world.givens.get(&REMEMBERED) as f32;
    let mut before: Vec<_> = std::mem::take(&mut world.before);
    for n in 0..days {
        // A word every month: often enough to see it move, and to be let go of soon.
        if n % 30 == 0 {
            if waiting.stop() { return Err(let_go(world.day)); }
            waiting.stage(Said::new("world.begin.living").with(Arg::Year((world.day + 1).year())), LIVING + (1.0 - LIVING) * n as f32 / days as f32);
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

/// An empty tray for each part.
fn trays() -> Vec<Tray> { (0..MANY).map(|_| Tray::new()).collect() }

impl Evening for World {
    fn of(drawn: Drawn) -> World {
        let Drawn { seed, day, board, facts, givens, land, ways } = drawn;
        let mut figures = Figures::default();
        figures.make_room(board.wares.rows(), &facts);
        World {
            seed,
            day,
            ground: Arc::new(Ground { land: land.clone(), facts: Arc::clone(&facts) }),
            books: Books::new(&facts),
            coin: Passed::new(facts.wares.len()),
            board,
            figures,
            facts,
            givens,
            land,
            ways,
            parts: Parts::default(),
            calls: Vec::new(),
            carried: Vec::new(),
            changed: Vec::new(),
            heaps: Default::default(),
            ledger: Default::default(),
            before: Vec::new(),
            bench: Bench::default(),
        }
    }

    fn eve(&mut self) -> Eve<'_> {
        Eve {
            seed: self.seed,
            day: self.day,
            facts: Arc::clone(&self.facts),
            givens: &self.givens,
            land: &mut self.land,
            ways: &mut self.ways,
            books: &mut self.books,
            board: &mut self.board,
            figures: &mut self.figures,
            trade: &mut self.parts.trade,
            building: &mut self.parts.building,
            carried: &mut self.carried,
            before: &mut self.before,
            planned: &mut self.bench.planned,
            past: &mut self.bench.past,
        }
    }

    fn open(&mut self, opening: &Opening) -> Vec<Tray> {
        let (parts, trays) = Parts::open(&look!(self), opening);
        self.parts = parts;
        trays
    }

    fn engage(&mut self, opening: &Opening) -> Vec<Tray> {
        let mut trays = trays();
        let look = look!(self);
        cost::make_ready(&look);
        self.parts.engage(&look, opening, &mut trays);
        trays
    }

    fn house(&mut self, opening: &Opening) -> Vec<Tray> {
        let mut trays = trays();
        self.parts.house(&look!(self), opening, &mut trays);
        trays
    }

    fn round(&mut self, mut trays: Vec<Tray>, trades: Vec<TradeDone>, news: &mut Vec<Happening>) {
        trays.append(&mut self.carried);
        let mut done = Done::default();
        done.calls.append(&mut self.calls);
        in_order(&trades, |t| books::key_of_party(t.buyer).0, &mut self.bench.marks, &mut done.trades);
        let mut tomorrow = Vec::new();
        take_calls(&mut trays, &mut tomorrow);
        trays.iter_mut().for_each(|t| news.append(&mut t.tells));
        self.carry_out(&mut trays, &mut done);
        self.evening(done, tomorrow, news, true);
    }

    fn quiet_round(&mut self, mut trays: Vec<Tray>, dates: &mut dyn FnMut(&mut Eve)) -> Vec<Happening> {
        let mut told = Vec::new();
        let mut tomorrow = Vec::new();
        take_calls(&mut trays, &mut tomorrow);
        trays.iter_mut().for_each(|t| told.append(&mut t.tells));
        let mut done = Done { calls: std::mem::take(&mut self.calls), ..Done::default() };
        self.carry_out(&mut trays, &mut done);
        dates(&mut self.eve());
        let mut out = self::trays();
        self.parts.hear(&look!(self), &done, &mut out);
        take_calls(&mut out, &mut tomorrow);
        out.iter_mut().for_each(|t| told.append(&mut t.tells));
        self.bench.received.clear();
        self.calls = tomorrow;
        self.carried = out;
        self.post_quietly();
        told
    }
}
