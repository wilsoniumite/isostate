//! The order of a day, as the door gives it, and the lists that are kept from one day to the
//! next so that nothing has to be fetched afresh.

use crate::acts::Turn;
use crate::ear::{Ear, Heard};
use crate::joined::Lines;
use crate::market_day::{Hall, Slip, Stalls, in_order};
use crate::paid::Crowd;
use crate::parts::{MANY, take_calls};
use crate::wares::Met;
use crate::{DayPaper, Stopped, World};
use base::*;
use board::{Board, Call, CostLine, Done, Edit, Happening, Night, Received, TradeDone, Tray};
use rayon::prelude::*;
use std::cmp::Reverse;

/// Square metres that go from one town to a new one.
struct Moved { from: TownId, to: TownId, m2: i64 }

/// Room to work in, and what can be worked out again from the rest. None of it is kept with
/// a game, and nothing that anybody decides may hang on whether it was there before.
#[derive(Default)]
pub(crate) struct Bench {
    // Worked out from the board. Made again by [`World::wake`].
    pub stalls: Stalls,
    pub crowd: Crowd,
    /// Worked out from the ways, when it is asked for.
    pub lines: Lines,

    // Emptied every day.
    pub turns: [Vec<Turn>; 3],
    pub asks: Vec<Slip>,
    pub bids: Vec<Slip>,
    pub halls: Vec<Hall>,
    pub trades: Vec<TradeDone>,
    pub received: Vec<Received>,
    pub marks: Vec<(u64, u32)>,
    /// What the first day was planned by, for whoever asks what became of it. A game that was read
    /// back has forgotten it.
    pub planned: Vec<board::TownYear>,
    /// And what had come about before it, for a game that opens later than the calendar begins.
    pub past: board::Past,
    /// Grains of each good that families have used at home since this world was woken ([`World::used_at_home`]).
    pub homes: Vec<i64>,
    /// Whom somebody listens to, and what was heard today.
    pub ear: Option<Ear>,
    pub heard: Heard,
    pub at_stalls: Option<crate::ear::AtStalls>,
    /// Does it go on where only a part's own notes do not add up, and which did not ([`World::goes_on`])?
    pub goes_on: bool,
    pub slips: Vec<String>,
    pub done: Done,
    spare: Vec<Tray>,
}

impl Bench {
    /// So many empty trays, used ones first.
    fn trays(&mut self, many: usize) -> Vec<Tray> { (0..many).map(|_| self.spare.pop().unwrap_or_default()).collect() }

    fn put_away(&mut self, trays: Vec<Tray>) {
        for mut t in trays {
            if self.spare.len() >= 2 * MANY {
                break;
            }
            t.book.clear();
            t.ground.clear();
            t.ways.clear();
            t.asks.clear();
            t.bids.clear();
            t.orders.clear();
            t.calls.clear();
            t.tells.clear();
            self.spare.push(t);
        }
    }
}

impl World {
    pub(crate) fn live(&mut self, edits: &[Edit]) -> Result<DayPaper, Stopped> {
        self.day = self.day + 1;
        let day = self.day;
        let mut news = std::mem::take(&mut self.before);
        let mut done = std::mem::take(&mut self.bench.done);

        // 1. Morning: what falls due, what spoils, what the player changes.
        let morning = watch!("morning");
        {
            let _step = watch!("morning/notes fade");
            self.coin.fade();
        }
        done.kept = {
            let _step = watch!("morning/what falls due");
            self.books.fall_due(day)
        };
        {
            let _step = watch!("morning/noted");
            self.note_kept(&done.kept);
        }
        {
            let _step = watch!("morning/spoiling");
            let (before, went) = (self.weigh_stores(), self.went());
            self.books.spoil(&self.facts);
            self.note_spoiled(before);
            self.weigh_spoiled(&went);
        }
        self.by_hand(edits, &mut done, &mut news);
        drop(morning);

        // 2. Everybody acts, on last night's board. What was asked for while hearing
        //    yesterday lies on the first trays.
        let mut trays = std::mem::take(&mut self.carried);
        let new = trays.len();
        trays.append(&mut self.bench.trays(MANY));
        {
            let _step = watch!("act");
            let look = look!(self);
            {
                let _step = watch!("act/who sells what where");
                cost::make_ready(&look);
            }
            self.parts.act(&look, &mut trays[new..]);
        }
        let mut tomorrow = Vec::new();
        take_calls(&mut trays, &mut tomorrow);
        trays.iter_mut().for_each(|t| news.append(&mut t.tells));

        // 3. It is carried out, and then today's markets meet.
        done.calls.append(&mut self.calls);
        let mut errands = crate::over::see_off(self);
        tomorrow.append(&mut errands.calls);
        trays.push(errands);
        {
            let _step = watch!("carrying out");
            self.carry_out(&mut trays, &mut done);
        }
        {
            let _step = watch!("scrap offered");
            trays.push(crate::leavings::offer(self));
        }
        {
            let _step = watch!("markets");
            self.markets(&trays, &mut done);
        }
        {
            let _step = watch!("what sours");
            let (before, went) = (self.weigh_stores(), self.went());
            let fresh = |good: GoodId| self.facts.goods.get(good).is_some_and(|g| books::sours(g.spoils_a_day));
            let mut bought: Vec<(Party, TownId, GoodId, Amount)> = done.trades.iter().filter_map(|t| match self.facts.wares[t.ware] { facts::Ware::Good(g) if fresh(g) => Some((t.buyer, t.town, g, t.amount)), _ => None }).collect();
            bought.sort_unstable_by_key(|b| (b.0, b.1, b.2));
            let look = look!(self);
            let goods: Vec<GoodId> = self.facts.goods.ids().filter(|g| fresh(*g)).collect();
            let met: Vec<(TownId, GoodId)> = self.board.towns.ids().flat_map(|t| goods.iter().map(move |g| (t, *g))).filter(|(t, g)| look.meets(*t, self.facts.ware(facts::Ware::Good(*g)))).collect();
            self.books.sour(&self.facts, &|town, good| met.binary_search(&(town, good)).is_ok(), &bought);
            self.note_spoiled(before);
            self.weigh_spoiled(&went);
        }
        {
            let _step = watch!("trays put away");
            self.hear_trays(&trays);
            self.hear_done();
            self.bench.put_away(trays);
        }

        // 4. and 5. Everybody hears of it, and the board is written.
        self.evening(done, tomorrow, &mut news, false);

        let month_end = day.is_month_end();
        self.sweep();
        if month_end {
            self.month_of_heaps();
            self.books.tidy(day);
        }
        if self.ledger_waits() { self.begin_to_weigh(); }
        // On its first day as well: what is wrong with how a country was set down is found there, and not under another name a month later.
        if month_end || self.books.tally().since == day {
            let _step = watch!("the month's check");
            self.month().or_else(|why| self.lets_pass(why))?;
        }
        Ok(DayPaper { day, happenings: news, month_end })
    }

    /// The end of a day: everybody hears what came of it and posts. `tomorrow` holds what was
    /// called while acting. On the day on which a region is laid out no market was held.
    pub(crate) fn evening(&mut self, mut done: Done, mut tomorrow: Vec<Call>, news: &mut Vec<Happening>, first: bool) {
        {
            let _step = watch!("payments sorted");
            in_order(&self.bench.received, |r| books::key_of_party(r.to).0, &mut self.bench.marks, &mut done.received);
            self.bench.received.clear();
        }

        let mut trays = self.bench.trays(MANY);
        {
            let _step = watch!("hear");
            let look = look!(self);
            self.parts.hear(&look, &done, &mut trays);
        }
        // What somebody tells or calls because of today is out tonight; what they want done
        // waits until tomorrow.
        take_calls(&mut trays, &mut tomorrow);
        trays.iter_mut().for_each(|t| news.append(&mut t.tells));
        let moved = self.land_of_new_towns(done.calls.iter().chain(&tomorrow));
        self.calls = tomorrow;
        self.carried = trays;

        let clearing = watch!("answers put away");
        done.book.clear();
        done.ground.clear();
        done.ways.clear();
        done.calls.clear();
        done.kept.clear();
        done.ended.clear();
        done.errands.clear();
        self.bench.done = done;
        drop(clearing);

        let _step = watch!("night");
        self.night(news, first, &moved);
    }

    /// Land that goes to towns which are not on the board yet, and whose it was. Called today,
    /// or heard today where a player founded the town this morning.
    fn land_of_new_towns<'c>(&self, calls: impl Iterator<Item = &'c Call>) -> Vec<Moved> {
        let known = self.board.towns.len();
        calls
            .filter_map(|call| match call {
                Call::District { tract, from: Some(from), to } if to.index() >= known => {
                    Some(Moved { from: *from, to: *to, m2: self.land.tracts.get(*tract).map_or(0, |t| t.area_m2) })
                }
                _ => None,
            })
            .collect()
    }

    /// The town that most of a new one's land came from; of a town in the wild, the nearest.
    /// None where it is the first of all.
    fn mother_of(&self, new: TownId, moved: &[Moved]) -> Option<TownId> {
        let mut gave: Vec<(TownId, i64)> = Vec::new();
        for m in moved.iter().filter(|m| m.to == new && m.from < new) {
            match gave.iter_mut().find(|g| g.0 == m.from) {
                Some(g) => g.1 += m.m2,
                None => gave.push((m.from, m.m2)),
            }
        }
        let most = gave.into_iter().max_by_key(|g| (g.1, Reverse(g.0))).map(|g| g.0);
        let at = self.board.towns[new].middle;
        let nearest = || self.board.nearest_town(at, |t| t < new);
        most.or_else(nearest)
    }

    /// Lets every part write its pages again on an evening on which no market was held.
    pub(crate) fn post_quietly(&mut self) {
        self.board.day = self.day;
        let night = Night { day: self.day, facts: &self.facts, givens: &self.givens, books: &self.books, land: &self.land, ways: &self.ways, chance: Chance::new(self.seed) };
        self.parts.post(&night, &mut self.board);
        self.wake();
    }

    /// Writes the board for tomorrow.
    fn night(&mut self, news: &mut Vec<Happening>, first: bool, moved: &[Moved]) {
        let day = self.day;
        if !first {
            let _step = watch!("night/wares met");
            let met: Vec<&[(WareId, Met)]> = self.bench.halls.iter().map(|h| h.met.as_slice()).collect();
            let hand = cost::a_whole_hand(&self.givens, &self.board);
            self.figures.evening(&mut self.board.wares, &met, day, &self.facts, &self.givens, hand, news);
        }

        self.board.day = day;
        let night = Night {
            day,
            facts: &self.facts,
            givens: &self.givens,
            books: &self.books,
            land: &self.land,
            ways: &self.ways,
            chance: Chance::new(self.seed),
        };
        {
            let _step = watch!("night/post");
            self.parts.post(&night, &mut self.board);
        }
        crate::leavings::reckon(&self.facts, &mut self.board);
        crate::purses::count(&self.books, &mut self.board, day);

        // Rows for the towns that were founded today. They have a market from tomorrow, and
        // begin with the prices of the town their land came from, the older town first.
        let (had, towns) = (self.board.costs.rows(), self.board.towns.len());
        self.board.wares.grow_to(towns);
        self.board.costs.grow_to(towns);
        // `knowing` hears of a new town tomorrow. Until then it stands there and knows nothing.
        self.board.known.grow_to(towns);
        self.figures.make_room(towns, &self.facts);
        for new in (had..towns).map(TownId::new) {
            if let Some(old) = self.mother_of(new, moved) {
                self.figures.go_by(&mut self.board.wares, new, old);
            }
        }
        {
            let _step = watch!("night/told elsewhere later");
            let Board { hearing, wares, .. } = &mut self.board;
            hearing.note(day, wares);
        }
        {
            let _step = watch!("night/known by heart");
            self.wake();
        }

        // Each town is counted and reckoned once a week, on a weekday of its own, and a new one at once; and again on the
        // evening after, when `knowing` has said what its people brought along.
        let chance = Chance::new(self.seed);
        let due: Vec<bool> = self
            .board
            .towns
            .iter()
            .map(|(id, t)| {
                let weekday = chance.who(t.key).why("the day on which its costs are reckoned").below(7) as i32;
                t.gone.is_none() && (first || id.index() >= had || cost::knows_since_today(t, day) || day.of_week() == weekday)
            })
            .collect();
        {
            let _step = watch!("night/stores counted");
            self.figures.count(&mut self.board.wares, &self.books, &due, &self.facts);
        }
        {
            let _step = watch!("night/payments page");
            self.coin.page(&mut self.board.paid);
        }

        // Last, because it reads what all the others have written.
        let _step = watch!("night/costs");
        let reckoned: Vec<(TownId, Vec<CostLine>)> = {
            let look = look!(self);
            {
                let _step = watch!("night/costs/who sells what where");
                cost::make_ready(&look);
            }
            let today: Vec<TownId> = due.iter().enumerate().filter(|(_, due)| **due).map(|(n, _)| TownId::new(n)).collect();
            let of_town = |town| {
                let _step = watch!("night/costs/of a town");
                (town, cost::of_town(&look, town))
            };
            today.into_par_iter().with_max_len(1).map(of_town).collect()
        };
        for (town, row) in reckoned {
            for (line, new) in self.board.costs.row_mut(town).iter_mut().zip(row) {
                *line = new;
            }
        }
    }
}
