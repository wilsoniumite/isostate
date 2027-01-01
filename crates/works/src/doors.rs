//! What can happen to a works, one door for each.
//!
//! How a works stands and whether a fire burns in each of its plants are written down here and nowhere else ([`Stand`], [`Fire`]): nobody outside of this
//! file can set them. Whoever wants something to happen to a works goes through the door for it, and each door does all that hangs on it, and says what that is. As long as every
//! place set the marks by hand it had to remember the others, and one in eight of the faults that were found in the last week of 2026 was one of them forgotten: a mill with
//! people in it that was called cold, a works that ran and stood for sale, a loss that was forgotten with the sale.
//!
//! | From | It may become | Through |
//! |---|---|---|
//! | (nothing) | rising | [`Works::new_works`] |
//! | rising | running | [`Works::opens`]: its first plant stands |
//! | running, slack | the other of the two | [`Workplace::goes_as`], once a month, by how much it makes |
//! | | cold | [`Works::close`], [`Works::shut`], [`Works::loses_ground`] while something else is being built for it |
//! | cold, derelict | running | [`Works::light`], [`Works::buy_old`], [`Works::opens`] (a new plant), and what was shut by hand only by [`Works::unshut`] |
//! | | rising | [`Works::refit`]: something else is put into its walls |
//! | | homes | [`Works::walls_taken`]: flats are |
//! | cold | derelict | [`Works::ask_less`], after some years |
//! | all of these, and homes | gone | [`Works::fold`] |
//!
//! What is not in the table does not happen ([`may_follow`]). Whoever tries is refused, and the check at the end of the month says so aloud ([`refused`]).
//!
//! In a works that stands single plants are lit and let go too: [`Works::light`], [`Workplace::lets_go`].

use crate::Works;
use crate::begin::{Founding, first_coin, weight};
use crate::given::*;
use crate::memory::*;
// Also a line on the ground, in `base`. Here it is a plant.
use crate::memory::Line;
use crate::sums::{brings, day_hours};
use crate::year::mend_what_is_due;
use crate::{mend, tag, week};
use base::*;
use board::{Call, Happening, Look, SentBy, Thing, Tray, What, WorksState};
use books::{BookAct, Why};
use land::{GroundAct, Use};
use market::Habit;
use serde::{Deserialize, Serialize};
use std::sync::Mutex;

// ---------------------------------------------------------------- how it stands

/// How a works stands, and since when. What belongs to one way of standing lies in it, so that nothing can be for sale and at work, or shut by hand and lived in.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Stand { how: How, since: Day }

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
enum How {
    /// It is being built, for the first time or anew in old walls.
    Rising,
    Running,
    /// It makes little of what it could.
    Slack,
    Cold(Empty),
    /// Cold for so long that the roof has fallen in.
    Derelict(Empty),
    /// People live in its walls, and nothing is made there any more.
    Homes,
    Gone,
}

/// What is to become of walls in which no fire burns.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
enum Empty {
    /// They are for sale, and so much is asked.
    Asks(Coin),
    /// Nobody would have them: a row of small shops, a hole without ore, a works whose ground is somebody else's.
    Kept,
    /// Closed by the player's hand, and so until the player opens it: nobody lights it again and nobody buys it.
    Shut,
}

impl How {
    fn state(self) -> WorksState {
        match self {
            How::Rising => WorksState::Rising,
            How::Running => WorksState::Running,
            How::Slack => WorksState::Slack,
            How::Cold(_) => WorksState::Cold,
            How::Derelict(_) => WorksState::Derelict,
            How::Homes => WorksState::Homes,
            How::Gone => WorksState::Gone,
        }
    }
    fn empty(self) -> Option<Empty> { if let How::Cold(e) | How::Derelict(e) = self { Some(e) } else { None } }
}

/// The table at the head of this page. Whatever stands goes on standing as it does.
fn may_follow(was: WorksState, then: WorksState) -> bool {
    use WorksState::*;
    was == then || match was {
        Rising => matches!(then, Running | Gone),
        Running => matches!(then, Slack | Cold | Gone),
        Slack => matches!(then, Running | Cold | Gone),
        Cold => matches!(then, Running | Rising | Homes | Derelict | Gone),
        Derelict => matches!(then, Running | Rising | Homes | Gone),
        Homes => then == Gone,
        Gone => false,
    }
}

static REFUSED: Mutex<Vec<String>> = Mutex::new(Vec::new());
/// Steps that somebody tried and that are not in the table, since this was last asked.
pub(crate) fn refused() -> Vec<String> { REFUSED.lock().map(|mut r| std::mem::take(&mut *r)).unwrap_or_default() }

/// Whether a fire burns in a plant, or since when none does.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Fire(Option<Day>);

impl Line {
    /// A plant as it is when it has just been put up: its fire burns. `lasts` is the life of each part of the build in years ([`crate::mend::lasts_of`]).
    pub fn new(recipe: RecipeId, build: BuildId, size: f64, count: u32, year: i32, paid: f64, skill: f64, lasts: Vec<f32>) -> Line {
        Line {
            recipe,
            build,
            size,
            sky: 1.0,
            count: count.max(1),
            year: year as i16,
            worn: vec![0.0; lasts.len()],
            lasts,
            paid,
            fuel: None,
            skill: skill.clamp(0.0, 1.0) as f32,
            fire: Fire(None),
            day: 0,
            sum: RunSum::default(),
            wished: 0.0,
            runs: 0.0,
            asked: 0.0,
            using: Vec::new(),
            able: 1.0,
            fed: 1.0,
            ripening: Vec::new(),
            hired: 0.0,
            poor: 0,
            still: 0,
            machines: Vec::new(),
            fitting: None,
        }
    }
    pub fn is_lit(&self) -> bool { self.fire.0.is_none() }
    pub fn cold_since(&self) -> Option<Day> { self.fire.0 }

    /// Its fire goes out and its hands go home: it means to make nothing, and makes nothing.
    fn goes_out(&mut self, day: Day) {
        self.fire.0.get_or_insert(day);
        self.runs = 0.0;
        self.wished = 0.0;
    }
}

impl Workplace {
    pub fn state(&self) -> WorksState { self.stand.how.state() }
    /// Since when it has stood as it does.
    pub fn since(&self) -> Day { self.stand.since }
    /// What is asked for it, if it is for sale.
    pub fn asks(&self) -> Option<Coin> { if let Some(Empty::Asks(coin)) = self.stand.how.empty() { Some(coin) } else { None } }
    /// Closed by the player's hand.
    pub fn is_shut(&self) -> bool { self.stand.how.empty() == Some(Empty::Shut) }
    /// People live in its walls.
    pub fn has_homes(&self) -> bool { self.stand.how == How::Homes }
    pub fn is_gone(&self) -> bool { self.stand.how == How::Gone }
    /// The fires are out and the walls stand there, whole or fallen in.
    pub fn stands_empty(&self) -> bool { self.stand.how.empty().is_some() }
    pub fn stands(&self) -> bool { !matches!(self.stand.how, How::Rising | How::Gone) }
    pub fn stands_or_rises(&self) -> bool { !self.is_gone() && !self.is_cold() || self.stand.how == How::Rising }
    /// No fire is lit anywhere in it.
    pub fn is_cold(&self) -> bool { self.lines.iter().all(|l| !l.is_lit()) }

    /// The one place at which a works comes to stand otherwise. False, and nothing has happened, where that cannot be.
    fn step(&mut self, how: How, day: Day) -> bool {
        self.touched = day;
        let (was, then) = (self.state(), how.state());
        let by_hand = self.is_shut() && !matches!(then, WorksState::Cold | WorksState::Derelict | WorksState::Gone);
        if by_hand || !may_follow(was, then) {
            if let Ok(mut r) = REFUSED.lock() { r.push(format!("a works in town {} that was founded on day {} is {was:?}{} and was to become {then:?} on day {}", self.town.0, self.founded.0, if by_hand { " by the player's hand" } else { "" }, day.0)); }
            return false;
        }
        if was != then { self.stand.since = day; }
        self.stand.how = how;
        true
    }

    // ------------------------------------------------------------ single plants

    /// The fire is lit in a plant that stood cold. It begins like a new one, with a clear head, means to make what a new one does and reckons its runs by that, and what it makes has waited for no buyer yet. As much as all that are lit mean to make
    /// of it is asked for in the first weeks. By the sales of its last weeks, which were next to none, it made a tenth of what it could and paid a crew for four times that.
    fn warm(&mut self, n: usize, look: &Look) {
        let facts = look.facts;
        let l = &mut self.lines[n];
        l.fire = Fire(None);
        l.clear_head();
        l.wished = look.given(&FIRST_SALES) * l.most(facts);
        let main = l.main(facts);
        let means: f64 = self.lines.iter().filter(|l| l.is_lit() && l.main(facts) == main).map(|l| l.wished * l.out(facts)).sum();
        if let Some(s) = self.shelf(main) {
            let s = &mut self.shelves[s];
            (s.last, s.flow) = (look.day, s.flow.max(means));
        }
        if let Some((sum, fuel)) = crate::sums::reckon(&self.lines[n], self, look) { (self.lines[n].sum, self.lines[n].fuel) = (sum, fuel); }
    }

    /// One plant is let go cold, whatever becomes of the others: on the day for large decisions, or because its ore has gone deeper than it can follow. Nothing is made there from today, its hands go home when the hours are counted again
    /// ([`crate::week::set_out`]), and what was being mended of it is left.
    pub(crate) fn lets_go(&mut self, n: usize, day: Day) {
        self.lines[n].goes_out(day);
        self.mends.retain(|m| m.line != n);
    }

    /// Its firm means to build on, and nobody can buy it meanwhile.
    pub(crate) fn off_the_market(&mut self, day: Day) {
        if self.asks().is_none() { return; }
        self.step(if self.state() == WorksState::Derelict { How::Derelict(Empty::Kept) } else { How::Cold(Empty::Kept) }, day);
    }

    // ------------------------------------------------------------ what it can see to by itself

    /// Once a month: is it at work, or does it make little of what it could? One that has just begun has half a year. Told of a larger one that has gone slack.
    pub(crate) fn goes_as(&mut self, id: WorksId, busy: f64, look: &Look, tray: &mut Tray) {
        match self.stand.how {
            How::Running if busy < look.given(&SLACK) && look.day - self.since() > 180 => {
                self.step(How::Slack, look.day);
                if self.small { return; }
                tray.tell(Happening {
                    day: look.day,
                    what: What::WorksSlack,
                    of: vec![Thing::Works(id), Thing::Town(self.town)],
                    at: Some(self.at),
                    said: Said::new("works.slack").with(Arg::Works(id)).with(Arg::Number(busy, Unit::Share)),
                    because: match self.lines.iter().find(|l| l.is_lit() && !crate::sums::may_run(look, self.town, l.recipe)) {
                        Some(l) => Some(Said::new("works.why.barred").with(Arg::Good(l.main(look.facts)))),
                        None => crate::card::holds_back(self, look).or_else(|| self.lacks.map(|g| Said::new("works.why.lacks").with(Arg::Good(g)))),
                    },
                    weight: 0.5,
                });
            }
            How::Slack if busy > look.given(&SLACK) * 1.4 => { self.step(How::Running, look.day); }
            _ => {}
        }
    }
}

/// What stood in it is sold, and the rest lies behind it.
fn clear_out(id: WorksId, w: &mut Workplace, walls: Vec<Walls>, look: &Look, tray: &mut Tray) {
    for line in std::mem::take(&mut w.lines) {
        mend::take_down(id, w, &line, true, look, tray);
    }
    w.mends.clear();
    w.walls = walls;
    // It needs nothing for a trade that is over.
    week::set_out(w, look);
}

impl Works {
    /// A works begins: somebody means to build it, and it rises until its first plant stands. It stands in the lists of its firm and of its town from today, and asks for a purse and a store.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn new_works(&mut self, firm: FirmId, town: TownId, good: GoodId, at: Spot, small: bool, key: Key, mind: Habit, look: &Look, tray: &mut Tray) -> WorksId {
        let luck = look.chance.who(key);
        let w = Workplace {
            key: key.and(2),
            // Small ones are called by what they make; that is written by whoever shows them.
            name: if small { String::new() } else { self.firms[firm].name.clone() },
            firm,
            town,
            at,
            site: None,
            small,
            good,
            purse: None,
            store: None,
            stand: Stand { how: How::Rising, since: look.day },
            founded: look.day,
            lines: Vec::new(),
            walls: Vec::new(),
            shelves: Vec::new(),
            posts: Vec::new(),
            jobs: Default::default(),
            loans: Vec::new(),
            tab: crate::trust::Tab { line: board::TrustLine { since: look.day, ..Default::default() }, ..Default::default() },
            mind,
            cover: luck.why("how full a shelf").around(look.given(&COVER), look.given(&HABIT_SPREAD)),
            purse_weeks: 0.0,
            broke: Default::default(),
            tight: 0.0,
            by_plan: 1.0,
            lean: None,
            coming: Vec::new(),
            took: Vec::new(),
            would_have: Vec::new(),
            studies: None,
            // Of many small ones that are counted together the good and the bad are one.
            knack: if small { 0.0 } else { (luck.why("how good it is at its trade").bell() * look.given(&KNACKS)) as f32 },
            later: Vec::new(),
            mends: Vec::new(),
            pledged: Coin::NONE,
            lode: None,
            river: None,
            fills: None,
            road: Road::default(),
            passed: [0.0; 2],
            sent: SentBy::Cart,
            accounts: Accounts::default(),
            held_to: None,
            gift: None,
            told: None,
            origin: None,
            promised: None,
            lacks: None,
            old: Vec::new(),
            short: 0,
            sits: Vec::new(),
            boys: 0.0,
            boy_does: 0.0,
            keep: 0.0,
            told_own: Default::default(),
            rents: 0.0,
            leases: Vec::new(),
            joined: Vec::new(),
            touched: look.day,
        };
        let id = self.works.add(w);
        self.firms[firm].works.push(id);
        self.firms[firm].touched = look.day;
        if self.by_town.len() <= town.index() { self.by_town.resize(town.index() + 1, Vec::new()); }
        self.by_town[town.index()].push(id);
        tray.book(Party::Works(id), tag::of(tag::OPEN, 0), BookAct::Open { owner: Party::Works(id), town });
        id
    }

    /// A plant of it stands, the first or one more. If it was still rising or stood cold it runs from today, is for sale no more, and what its firm had given up is back. Where the player has closed the place, what
    /// stands there now stands cold with the rest. Tells how it stood before, or nothing if it goes on standing shut.
    pub(crate) fn opens(&mut self, id: WorksId, n: usize, look: &Look) -> Option<WorksState> {
        let w = &mut self.works[id];
        let was = w.state();
        if w.is_shut() {
            w.lets_go(n, look.day);
            week::set_out(w, look);
            w.touched = look.day;
            return None;
        }
        if matches!(was, WorksState::Rising | WorksState::Cold | WorksState::Derelict) {
            w.step(How::Running, look.day);
            self.is_back(id, look);
        }
        Some(was)
    }

    /// A cold plant of a works is lit again. If all of it stood cold it runs from today, is for sale no more, its firm has back what it had given up, and it is told.
    pub(crate) fn light(&mut self, id: WorksId, line: usize, look: &Look, tray: &mut Tray) {
        let was_empty = self.works[id].stands_empty();
        if was_empty && !self.works[id].step(How::Running, look.day) { return; }
        self.is_back(id, look);
        let w = &mut self.works[id];
        w.warm(line, look);
        if was_empty {
            let good = w.good;
            let l = &w.lines[line];
            // At the pace by which it was thought over, and not at that of its first weeks: these two are what it was lit for.
            let [price, each] = [brings(l, w, look), l.costs_at(look.given(&USE), look.facts)].map(|run| Price::from_f64(run / l.out(look.facts)));
            if !w.small {
                tray.tell(Happening {
                    day: look.day,
                    what: What::WorksReopened,
                    of: vec![Thing::Works(id), Thing::Firm(w.firm), Thing::Town(w.town), Thing::Good(good)],
                    at: Some(w.at),
                    said: Said::new("works.reopened").with(Arg::Works(id)).with(Arg::Town(w.town)),
                    because: Some(Said::new("works.why.pays_again").with(Arg::Good(good)).with(Arg::Price(price)).with(Arg::Price(each))),
                    weight: 1.0,
                });
            }
        }
        mend_what_is_due(w, look);
        // A cold plant wants nothing and nobody. Without this a works that a new coin had lit had no shelf for its stuff and no post for its hands until it next sat down with its books, and what it does not know that it lacks holds up no run: it made its cloth out of nothing for some weeks.
        week::set_out(w, look);
    }

    /// The fires go out. Everybody goes home, nothing more is bought or mended and what is on the shelves is sold off; its first coin is kept for nothing any more, and the walls stand there
    /// for whoever wants them. Its firm gives up what still stood there.
    pub(crate) fn close(&mut self, id: WorksId, why: Said, look: &Look, tray: &mut Tray) { self.goes_cold(id, why, false, look, tray) }

    fn goes_cold(&mut self, id: WorksId, why: Said, by_hand: bool, look: &Look, tray: &mut Tray) {
        // A worked-out hole is of no use to anybody, what the player has closed is not for sale, and neither is what its firm is building on.
        let spent = why.word == Word::new("works.closed.spent");
        let built_on = self.is_built_on(id);
        let w = &mut self.works[id];
        let asked = Coin::from_f64(w.standing());
        let for_sale = !w.small && !spent && !by_hand && !built_on;
        if !w.step(How::Cold(if by_hand { Empty::Shut } else if for_sale { Empty::Asks(asked) } else { Empty::Kept }), look.day) { return; }
        self.gives_up(id, look);
        let shops = if self.works[id].small { self.works[id].lines.iter().filter(|l| l.count > 0).map(|l| l.count).sum() } else { 1 };
        if shops > 0 { self.ended(look.day, self.works[id].small, why.word.clone(), 1, shops); }
        let w = &mut self.works[id];
        let hands = w.hours() / day_hours(look, w.town);
        for l in &mut w.lines { l.goes_out(look.day); }
        w.mends.clear();
        // Its first coin was there to begin with. Now it is for its lenders and its owners, and whoever lights it again brings his own.
        w.lean = None;
        crate::market_day::let_all_go(id, w, tray);
        week::set_out(w, look);
        let firm = w.firm;
        if !w.small {
            tray.tell(Happening {
                day: look.day,
                what: if spent { What::MineSpent } else { What::WorksClosed },
                of: vec![Thing::Works(id), Thing::Firm(firm), Thing::Town(w.town), Thing::Good(w.good)],
                at: Some(w.at),
                said: Said::new("works.closed").with(Arg::Works(id)).with(Arg::Town(w.town)).with(Arg::Number(hands.round(), Unit::Count)),
                because: Some(why.clone()),
                weight: weight(hands),
            });
        }
        tray.call(Call::WorksClosed { works: id, firm, town: w.town, hands: hands as f32, why });
    }

    /// No plant of it is lit any more, whatever put out the last one: a poor year, or ore that has gone deeper than the pit can follow, or a last shop that has shut while the next one there is still being fitted out. Then all of it closes that day, and is not said to be at work until somebody next thinks about it.
    pub(crate) fn closes_with_its_last_fire(&mut self, id: WorksId, why: Option<Said>, look: &Look, tray: &mut Tray) {
        let w = &self.works[id];
        if !matches!(w.stand.how, How::Running | How::Slack) || !w.is_cold() { return; }
        let why = crate::mine::why_no_more(w, &self.dug, look).or(why).unwrap_or_else(|| Said::new("works.closed.no_pay").with(Arg::Good(w.good)));
        self.close(id, why, look, tray);
    }

    /// Closed by the player's hand. It stays closed, so nothing more is built for it and nobody may buy it. One in which no fire burned already stands as it did, for as long as it has, and only its gate is
    /// locked: it has let nobody go and ends nothing today. One that is still rising comes to nothing, for there is nothing in it that could be opened again. False where there is nothing to close: also in a mill in which people live, for no fire burns there.
    pub(crate) fn shut(&mut self, id: WorksId, look: &Look, tray: &mut Tray) -> bool {
        if self.works.get(id).is_none_or(|w| w.is_gone() || w.is_shut() || w.has_homes()) { return false; }
        let why = Said::new("works.closed.by_hand");
        self.call_off(id, &why, look, tray);
        let w = &mut self.works[id];
        match w.stand.how {
            How::Rising => {
                if !w.small {
                    tray.tell(Happening {
                        day: look.day,
                        what: What::ProjectStopped,
                        of: vec![Thing::Works(id), Thing::Town(w.town), Thing::Firm(w.firm)],
                        at: Some(w.at),
                        said: Said::new("works.given_up").with(Arg::Works(id)),
                        because: Some(why),
                        weight: 0.7,
                    });
                }
                self.fold(id, None, look, tray);
            }
            How::Cold(_) => { w.step(How::Cold(Empty::Shut), look.day); }
            How::Derelict(_) => { w.step(How::Derelict(Empty::Shut), look.day); }
            _ => self.goes_cold(id, why, true, look, tray),
        }
        true
    }

    /// Opened again by the player's hand: all its plants are lit, and from tomorrow on it lives
    /// by the same rules as the others.
    pub(crate) fn unshut(&mut self, id: WorksId, look: &Look, tray: &mut Tray) {
        let w = &mut self.works[id];
        if !w.is_shut() { return; }
        w.stand.how = How::Cold(Empty::Kept);
        w.step(How::Running, look.day);
        self.is_back(id, look);
        let w = &mut self.works[id];
        for n in 0..w.lines.len() { w.warm(n, look); }
        mend_what_is_due(w, look);
        week::set_out(w, look);
        tray.tell(Happening {
            day: look.day,
            what: What::WorksReopened,
            of: vec![Thing::Works(id), Thing::Firm(w.firm), Thing::Town(w.town), Thing::Good(w.good)],
            at: Some(w.at),
            said: Said::new("works.reopened").with(Arg::Works(id)).with(Arg::Town(w.town)),
            because: Some(Said::new("works.why.by_hand_again")),
            weight: 1.0,
        });
    }

    /// Once a year an empty works grows older: after some years its roof falls in. Less is asked for it, and if its firm had meant to build on and has thought better of it, it is for sale again. What was dug out is cleared away on that day
    /// and comes to no buyer ([`crate::year::look`]).
    pub(crate) fn ask_less(&mut self, id: WorksId, coin: Coin, look: &Look) {
        let built_on = self.is_built_on(id);
        let w = &mut self.works[id];
        let Some(empty) = w.stand.how.empty() else { return };
        let for_sale = !w.small && !w.is_shut() && !built_on;
        let empty = if for_sale { Empty::Asks(coin.max(Coin(ONE))) } else { empty };
        let falls_in = w.state() == WorksState::Derelict || look.day.years_since(w.since()) > look.given(&RUIN_YEARS);
        w.step(if falls_in { How::Derelict(empty) } else { How::Cold(empty) }, look.day);
    }

    /// An old works is bought by whoever means to run it. The plant that he wants is lit, what has to be mended of it is, and it runs from today under his firm. Whoever built it has lost it.
    pub(crate) fn buy_old(&mut self, b: Founding, had: Coin, from: PurseId, look: &Look, tray: &mut Tray) {
        let w = &mut self.works[b.works];
        let Some(asked) = w.asks() else { return };
        if !w.step(How::Running, look.day) { return; }
        let old = w.firm;
        w.mind = Habit { patience: self.firms[b.firm].temper.patience(), ..w.mind };
        // While his coin came in a pit may have gone over to another way of digging, for its ore lies deeper by now ([`crate::mine::follow`]). It is the same plant.
        let p = &b.prospect;
        let as_seen = w.lines.iter().any(|l| l.recipe == p.recipe);
        let his: Vec<usize> = (0..w.lines.len()).filter(|n| if as_seen { w.lines[*n].recipe == p.recipe } else { w.lines[*n].build == p.build }).collect();
        for n in his { w.warm(n, look); }
        if let Some(o) = &mut w.origin { o.ruined.get_or_insert(look.day); }
        w.lean = Some(first_coin(&b.prospect, Some(look.day), look));
        mend_what_is_due(w, look);
        week::set_out(w, look);
        let hands = b.prospect.hands;
        // What is over when it is paid for is its first coin.
        let paid = self.pays_for(b.works, (b.firm, from), asked, had, look, tray);
        if let Some(to) = self.works[b.works].purse { tray.book(Party::Firm(b.firm), 0, BookAct::Pay { from, to, most: had - paid, why: Why::Moved }); }
        self.passes_to(b.works, b.firm, look, tray);
        tray.tell(Happening {
            day: look.day,
            what: What::WorksSold,
            of: vec![Thing::Works(b.works), Thing::Firm(b.firm), Thing::Firm(old), Thing::Town(self.works[b.works].town)],
            at: Some(self.works[b.works].at),
            said: Said::new("works.sold").with(Arg::Works(b.works)).with(Arg::Firm(b.firm)).with(Arg::Coin(paid)),
            because: Some(b.prospect.why("works.why.founded")),
            weight: weight(hands),
        });
    }

    /// The old works is bought. Its machines go to whoever melts them, the walls stay, and the
    /// builders come for what goes inside.
    pub(crate) fn refit(&mut self, mut b: Founding, had: Coin, from: PurseId, look: &Look, tray: &mut Tray) {
        let id = b.works;
        let w = &mut self.works[id];
        let Some(asked) = w.asks() else { return };
        if !w.step(How::Rising, look.day) { return; }
        let (old, was) = (w.firm, w.good);
        let walls = crate::refit::walls_of(w, look);
        clear_out(id, w, walls, look, tray);
        w.good = b.prospect.good;
        // Of the old works only the walls are left, and what was hoped of it is no concern of the new one.
        w.origin = Some(b.prospect.origin(look.day));
        w.accounts = Accounts::default();
        w.mind = Habit { patience: self.firms[b.firm].temper.patience(), ..w.mind };
        let (town, at) = (w.town, w.at);
        let paid = self.pays_for(id, (b.firm, from), asked, had, look, tray);
        self.passes_to(id, b.firm, look, tray);
        tray.tell(Happening {
            day: look.day,
            what: What::WorksSold,
            of: vec![Thing::Works(id), Thing::Firm(b.firm), Thing::Firm(old), Thing::Town(town), Thing::Good(b.prospect.good)],
            at: Some(at),
            said: Said::new("works.refitted").with(Arg::Works(id)).with(Arg::Town(town)).with(Arg::Build(b.prospect.build)),
            because: Some(Said::new("works.why.old_walls").with(Arg::Coin(paid)).with(Arg::Good(was))),
            weight: weight(b.prospect.hands),
        });
        b.prospect.ground = 0.0;
        self.call_builders(b, had - paid, from, look, tray);
    }

    /// Somebody has bought the walls to let rooms in them ([`Call::TakeWalls`]). Whoever else meant to buy them goes home with his coin. What stood in them is sold, its firm has back what was paid of what it had given up, and
    /// has no more to do with the ground under them: nobody pays rent for that but those who live there. Whoever built the works has lost it, and nothing is made there any more.
    ///
    /// Where a founder has bought it on the same day, or its own fire has been lit again, it is not for sale any more when that is heard. Then he has his coin back, and nobody builds flats in it.
    pub(crate) fn walls_taken(&mut self, id: WorksId, by: Party, (from, to, coin): (PurseId, Option<PurseId>, Coin), look: &Look, tray: &mut Tray) {
        let Some(asked) = self.works.get(id).and_then(Workplace::asks) else {
            // Out of the purse into which he paid: that of the firm that had it then, and not of the founder who has it now.
            if let Some(paid) = to { tray.book(look.books.purse(paid).owner, 0, BookAct::Pay { from: paid, to: from, most: coin, why: Why::Moved }); }
            self.too_late.push(by);
            return;
        };
        self.call_off(id, &Said::new("works.why.lived_in").with(Arg::Good(self.works[id].good)), look, tray);
        let w = &mut self.works[id];
        if !w.step(How::Homes, look.day) { return; }
        if let Some(o) = &mut w.origin { o.ruined.get_or_insert(look.day); }
        crate::premises::gives_back(id, w, look, tray);
        let walls = crate::refit::walls_of(w, look);
        clear_out(id, w, walls, look, tray);
        let firm = w.firm;
        tray.tell(Happening {
            day: look.day,
            what: What::WorksSold,
            of: vec![Thing::Works(id), Thing::Town(w.town)],
            at: Some(w.at),
            said: Said::new("works.lived_in").with(Arg::Works(id)).with(Arg::Town(w.town)),
            because: Some(Said::new("works.why.lived_in").with(Arg::Good(w.good))),
            weight: 1.0,
        });
        self.has_back(firm, id, asked, look);
    }

    /// Is something being put up in it, or meant to be? What somebody means to do with it who would buy it first is not its own.
    pub(crate) fn is_built_on(&self, id: WorksId) -> bool {
        let w = &self.works[id];
        let buyers = || self.begun.iter().filter(|b| b.works == id && b.prospect.buys.is_some());
        !w.later.is_empty() || self.begun.iter().any(|b| b.works == id && b.prospect.buys.is_none()) || w.coming.iter().any(|c| c.project.is_some() || !buyers().any(|b| b.since == c.since))
    }

    /// Somebody has bought the ground from under it, or the law did, and paid for all that stood there. The walls are down: what they were of lies there for whoever wants it, everybody goes home, and it is no more. Where something is still being put
    /// up for it, on other ground, it waits for that. What a mine has dug there is gone all the same ([`crate::mine::Workings`]).
    pub(crate) fn loses_ground(&mut self, id: WorksId, look: &Look, tray: &mut Tray) {
        let w = &mut self.works[id];
        w.site = None;
        w.touched = look.day;
        if w.stand.how == How::Rising { return; }
        let hands = w.hours() / day_hours(look, w.town);
        for line in std::mem::take(&mut w.lines) { mend::take_down(id, w, &line, false, look, tray); }
        w.mends.clear();
        w.lean = None;
        crate::market_day::let_all_go(id, w, tray);
        let (small, homes) = (w.small, w.has_homes());
        if !small && !homes {
            tray.tell(Happening {
                day: look.day,
                what: What::WorksClosed,
                of: vec![Thing::Works(id), Thing::Firm(w.firm), Thing::Town(w.town), Thing::Good(w.good)],
                at: Some(w.at),
                said: Said::new("works.pulled_down").with(Arg::Works(id)).with(Arg::Town(w.town)),
                because: Some(Said::new("works.why.ground_bought")),
                weight: weight(hands),
            });
        }
        if homes || !self.is_built_on(id) { return self.fold(id, None, look, tray); }
        let w = &mut self.works[id];
        w.step(How::Cold(if w.is_shut() { Empty::Shut } else { Empty::Kept }), look.day);
        week::set_out(w, look);
    }

    /// The last shutters of a row are closed, or the last plant of a works has been pulled down or will not be built after all. What still lies there goes to whoever had it, and it is no more; unless something is
    /// being built there, for then it stands cold until that is ready. Of a works in which people live the walls are enough.
    pub(crate) fn ends_with_its_last(&mut self, id: WorksId, look: &Look, tray: &mut Tray) {
        if self.works[id].has_homes() { return; }
        if self.is_built_on(id) { self.closes_with_its_last_fire(id, None, look, tray) } else { self.fold(id, None, look, tray) }
    }

    /// The end of a works: whoever builds for it is called off, the ground is given back, what
    /// is in its store and its purse and what it owes goes to its firm, and a firm without any
    /// works is wound up. What still stood there is lost to it.
    pub(crate) fn fold(&mut self, id: WorksId, to: Option<Party>, look: &Look, tray: &mut Tray) {
        let who = Party::Works(id);
        if self.works[id].is_gone() { return; }
        self.call_off(id, &Said::new("works.why.gone"), look, tray);
        self.gives_up(id, look);
        let w = &mut self.works[id];
        crate::market_day::let_all_go(id, w, tray);
        crate::premises::gives_back(id, w, look, tray);
        mend::sell_worn(id, w, look, tray);
        for line in std::mem::take(&mut w.lines) {
            mend::take_down(id, w, &line, false, look, tray);
        }
        w.mends.clear();
        // One that has grown over its first yard has a second beside it, and a mill its pond, and it knows by heart only the first. Every other was once left to its firm and then to the council, fence and all: in a country
        // of 1836 nine hundred yards stood in and about the towns with nothing in them, 640 hectares, and nobody could build there.
        let first = w.site.take();
        let mut others: Vec<SiteId> = look.land.sites.iter().filter(|(id, s)| s.gone.is_none() && s.holder == who && Some(*id) != first).map(|(id, _)| id).collect();
        // Where somebody else is at work in halls of his, the ground goes with them to whoever has them now.
        if !others.is_empty() { for w in self.works.rows().iter().filter(|w| w.stands_or_rises()) { others.retain(|s| w.site != Some(*s)); } }
        for site in first.into_iter().chain(others) { tray.ground(who, 0, GroundAct::Leave { site, to: (Use::Idle, to.unwrap_or(Party::Nobody)) }); }
        let w = &mut self.works[id];
        let was = w.state();
        w.step(How::Gone, look.day);
        (w.purse, w.store) = (None, None);
        let (firm, town, at, small, good) = (w.firm, w.town, w.at, w.small, w.good);
        // Scrap and coin take their last way in some days, when everything that was asked
        // for until now has been done and the builders have brought back what they have left.
        self.leaving.push(id);
        if let Some(list) = self.by_town.get_mut(town.index()) { list.retain(|x| *x != id); }
        let f = &mut self.firms[firm];
        f.works.retain(|x| *x != id);
        // The loss stays with the firm, and what it was lost on is no more.
        f.given_up.retain(|g| g.0 != id);
        f.touched = look.day;
        if was == WorksState::Derelict && !small {
            tray.tell(Happening {
                day: look.day,
                what: What::WorksClosed,
                of: vec![Thing::Works(id), Thing::Town(town), Thing::Good(good)],
                at: Some(at),
                said: Said::new("works.cleared").with(Arg::Works(id)),
                because: None,
                weight: 0.3,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What is gone stays gone, nobody lives in walls in which something is made, and nothing falls in that has not stood empty.
    #[test]
    fn only_what_is_in_the_table_may_follow() {
        use WorksState::*;
        const ALL: [WorksState; 7] = [Rising, Running, Slack, Cold, Derelict, Gone, Homes];
        for s in ALL { assert!(may_follow(s, s)); }
        let after = |was: WorksState| ALL.into_iter().filter(|s| *s != was && may_follow(was, *s)).collect::<Vec<_>>();
        assert_eq!(after(Rising), [Running, Gone]);
        assert_eq!(after(Running), [Slack, Cold, Gone]);
        assert_eq!(after(Slack), [Running, Cold, Gone]);
        assert_eq!(after(Cold), [Rising, Running, Derelict, Gone, Homes]);
        assert_eq!(after(Derelict), [Rising, Running, Gone, Homes]);
        assert_eq!(after(Homes), [Gone]);
        assert_eq!(after(Gone), []);
    }
}
