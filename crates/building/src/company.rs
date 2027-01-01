//! Companies that lay ways for tolls and fares: how they raise their coin, build one piece
//! at a time, pay their owners, and carry on once the first piece earns.
//!
//! A company is a party of the same kind as a project, because it has the same things: a
//! purse, a yard, and debts. Its owners hold it by [`Terms::Owned`] like any other firm.
//!
//! It takes no coin that nobody gave. In every town along the line it lays out a list
//! ([`Call::Stake`]), and in every other as soon as people there have heard of it; and whoever likes
//! what the line should earn pays in and has shares for it. When enough has come together the work begins; if too little has by the last day,
//! everybody has their own back.
//!
//! What it raises has to be enough. A lender lends so much of a bill and no more, and less
//! than that for a line that only just pays; and the last fifth of a line is as dear as the
//! first. So nothing is begun before the owners' coin and what a lender would give are in sight for the
//! whole bill and somewhat more. But nobody had a canal in his drawer: whoever signed for shares paid them in calls, every few months
//! while the work went on, out of his income of those years. So before the first spade there has to be what the first half year takes, and the
//! rest is asked for when what was given has gone into the line ([`Building::ask_again`]). Whoever founds the company reckons with what people have now and with what
//! they lay by in the years of the work ([`savings`]). Nobody has promised it: a line on which nothing comes any more stands half dug.

use crate::project::{Also, Phase, Project, Reckons, tag};
use crate::{Building, begin, bill, given, links, prices, promote};
use base::*;
use board::{Call, Done, Gains, Look, Plan, ProjectWhat, Tray, WorkSort};
use books::{BookAct, Deal, Terms, Why};
use facts::{LoanKind, Medium, Ware};
use market::Habit;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use ways::LinePlan;

/// One piece of a line, as it was drawn up.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Leg {
    pub towns: [TownId; 2],
    pub ends: [Spot; 2],
    pub line: LinePlan,
    pub lanes: u8,
    pub also: Vec<Also>,
    pub cost: f64,
    /// Of that, what has to be there before the first spade ([`crate::begin::Whole::first`]).
    pub first: f64,
    /// The engines that the company has to buy for it, which are on the bill ([`crate::engines`]).
    pub engines: Vec<(GoodId, f64)>,
    /// What it takes to keep in a year.
    pub upkeep: f64,
    /// How long the work takes when nothing is wanting.
    pub weeks: f64,
    /// Tolls less upkeep.
    pub a_year: f64,
    pub toll: [Price; 2],
    pub instead_of: Option<LinkId>,
    /// How those who found it worth its cost reckoned.
    pub reckons: Reckons,
    /// What is left to whoever sends something by it when the toll is paid. None for a public road,
    /// which nobody has to be asked for coin for, and for what no cart goes by.
    pub gains: Option<Gains>,
}

/// A line that looks worth its cost to somebody.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Venture {
    pub home: TownId,
    pub medium: Medium,
    pub leg: Leg,
    /// Pieces to follow, once this one earns.
    pub later: Vec<[TownId; 2]>,
    pub why: Said,
    /// The one company whose business it is: a second track beside its own.
    pub by: Option<ProjectId>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Standing {
    /// Waits for its purse, then for people to put coin in.
    Raising,
    Running,
    Folded,
}

/// A list on which people put down their names, and what has come in on it.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Raising {
    /// Pounds that are asked for, and with how much less one could begin.
    pub wants: f64,
    pub least: f64,
    /// What a pound put in should bring in a year.
    pub earns: f64,
    /// Where it lies open, and for how many shares in all.
    pub towns: Vec<TownId>,
    pub parts: u32,
    /// The last day. None while the company has no purse to pay into.
    pub until: Option<Day>,
    /// The day it was last cried out.
    pub called: Day,
    pub came: Vec<(Party, Coin)>,
    /// What the line would save those who live along it.
    pub gains: Option<Gains>,
}

impl Raising {
    fn new(look: &Look, wants: f64, least: f64, earns: f64, towns: Vec<TownId>, gains: Option<Gains>) -> Raising {
        Raising { wants, least, earns, towns, parts: 0, until: None, called: look.day, came: Vec::new(), gains }
    }
    fn got(&self) -> f64 { self.came.iter().map(|c| c.1.to_f64()).sum() }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Company {
    pub id: ProjectId,
    pub key: Key,
    pub town: TownId,
    pub medium: Medium,
    /// What it was founded to lay, and since it has taken on a longer line, what the pieces of that are to be ([`Company::later`]).
    pub kind: WayKindId,
    pub since: Day,
    pub purse: Option<PurseId>,
    /// The day something was last asked for.
    pub asked: Day,
    pub habit: Habit,
    pub standing: Standing,
    pub raising: Option<Raising>,
    pub next: Option<Box<Leg>>,
    /// Why the next piece is wanted.
    pub next_why: Said,
    /// Pieces that are to follow, in their order: of the line that it took on last, and behind them those of an earlier one.
    pub later: Vec<[TownId; 2]>,
    pub under_way: Option<ProjectId>,
    /// What the piece under way will save those who live along it.
    pub gains: Option<Gains>,
    pub links: Vec<LinkId>,
    /// Engines for its first trains: what is still wanting, and nought for a kind of which it has got all and has some to sell.
    pub engines: Vec<(GoodId, f64)>,
    pub laid_out: f64,
    pub why: Said,
    pub first: ProjectWhat,
}

/// Where a line can begin or end: any company of the same kind may use it.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Stop {
    pub town: TownId,
    pub medium: Medium,
    pub spot: Spot,
    pub site: Option<SiteId>,
    /// At the gate of a pit or a works, and no place for a town's loads.
    pub at_works: bool,
}

/// Shares that a company begins with.
const WHOLE: u32 = 1000;

/// Of what a line is worth, what a lender puts up, who counts on a court.
fn lent_at_most(look: &Look) -> f64 { look.given(&given::LENT_AT_MOST) * cost::by_court(look) }

/// Of a bill, the least that the owners of any line have to have: what no lender gives, and
/// somewhat more, because bricks turn out dearer and interest is added while it rises. By this
/// promoters judge what the purses along a line could bear at most.
pub fn least_ever(look: &Look) -> f64 { (1.0 + look.given(&given::DEARER) - lent_at_most(look)).clamp(0.0, 1.0) }

/// The same for one line, by what it should bring. A lender lends on what the line is worth to
/// lenders. They count on no growth, on no more years than the rails last, and ask the usual
/// price for waiting. So a line that is just worth its bill to hopeful founders is worth less
/// than that to them, and what they hold back has to come from the owners as well.
fn least_own(look: &Look, leg: &Leg) -> f64 {
    let years = look.given(&given::RECKONS);
    let metre = look.facts.way_kinds.get(leg.line.kind).and_then(|k| k.metre.first());
    let lender = cost::Hope {
        a_year: ByYear::of(leg.a_year),
        grows: 0.0,
        years: metre.and_then(|m| bill::life(look, m.0, &[], years)).unwrap_or(years),
        // As many weeks as the line takes, and the quarter of a year before the first spade that
        // its own line on the board speaks of.
        wait: (leg.weeks + 13.0) / rate::WEEKS_IN_YEAR,
        scrap: 0.0,
        patience: look.given(&cost::WAITING),
    };
    let held_back = 1.0 - (lender.worth() / leg.cost.max(1.0)).clamp(0.0, 1.0);
    (least_ever(look) + lent_at_most(look) * held_back).clamp(0.0, 1.0)
}

/// The dearest line that owners can have built with so much of their own, where a bank has so much:
/// a lender gives the most that lenders ever give, or all there is.
pub fn bears_with(look: &Look, own: f64, lent: f64) -> f64 { (own / least_ever(look).max(0.01)).min(own + lent) }

/// The work on a line buys and hires in the larger of the two towns at its ends, and so it is drawn up at
/// the prices of that one.
pub fn builds_in(look: &Look, towns: [TownId; 2]) -> TownId {
    let people = |t: TownId| look.board.towns.get(t).filter(|t| t.gone.is_none()).map_or(0, |t| t.people);
    if people(towns[0]) >= people(towns[1]) { towns[0] } else { towns[1] }
}

/// So often a list is cried out before its last day.
const FORTNIGHT: i32 = 14;
fn cried_out(look: &Look) -> i32 { 1 + ((look.given(&given::ASKS_FOR) - 7.0) / FORTNIGHT as f64).max(0.0) as i32 }

/// Coin in each town that people would put into a company whose shares earn so much. It is their own sum
/// (`people::stakes`), and not a guess at it: the board says what each would put into one thing that earned without end
/// ([`board::GroupLine::stakes`]), and he puts in so much less as it earns less beside what he asks for waiting and for
/// what he has lost by such things. Each time the list is cried out he does so again, of what he has left. And where the work goes on for `years`
/// he is asked again and again while it does ([`Building::ask_again`]), and gives of what he has laid by meanwhile.
pub fn savings(look: &Look, earns: f64, years: f64) -> BTreeMap<TownId, f64> {
    let on = judging::ON.iter().position(|o| *o == judging::On::Share).unwrap_or(0);
    let times = cried_out(look);
    let mut out: BTreeMap<TownId, f64> = BTreeMap::new();
    for (_, g) in look.board.groups_alive().filter(|(_, g)| g.gone.is_none() && g.stakes > 0.0) {
        let asks = judging::asks(g.temper.patience(), g.loses[on] as f64);
        let sees = earns * if g.temper.hopes > 0.0 { g.temper.hopes } else { 1.0 };
        if sees <= asks { continue; }
        let once = g.stakes as f64 * (1.0 - asks / sees);
        let part = (once / g.coin.to_f64().max(1e-9)).clamp(0.0, 1.0);
        let all = if part > 1e-9 { once * (1.0 - maths::pow(1.0 - part, times as f64)) / part } else { 0.0 };
        let one = (look.given(&cost::given::INTO_ONE) * g.temper.bold).min(1.0) * (1.0 - asks / sees);
        let later = g.lays_by.to_f64().0 * years.max(0.0) * (1.0 - maths::pow(1.0 - one, times as f64));
        *out.entry(g.town).or_default() += all + later;
    }
    out
}

/// The towns whose people may put coin into a line: those along it, and every other from which a road leads there. Until the
/// 1830s the shares of a canal were held along its banks; the line from Liverpool to London was paid for in
/// Lancashire, and in 1845 people all over the country signed for lines that they had never seen. Whoever does not live along it
/// gives nothing for what it saves, and only for what a share earns; and he hears of it when news of the place comes to his town.
pub fn whoever_hears(look: &Look, along: &[TownId]) -> Vec<TownId> {
    let there = |t: TownId| along.iter().any(|a| *a == t || look.board.routes.get(t).and_then(|r| r.loads.get(*a)).is_some_and(|r| r.is_some()));
    let mut all: Vec<TownId> = along.iter().copied().chain(look.board.towns_alive().map(|t| t.0).filter(|t| there(*t))).collect();
    all.sort_unstable();
    all.dedup();
    all
}

/// What a group can spare, and lays by in so many years to come.
fn to_spare(g: &board::GroupLine, years: f64) -> f64 { g.to_spare[0] as f64 + g.lays_by.to_f64().0 * years.max(0.0) }

/// What those who hold the ground of a town and its merchants would put into a line for what it saves
/// them, as a promoter guesses it who knows them all by name: each so much that he has for it, with
/// what a share earns, what people ask for waiting, no more than his part of the ground is of all of it,
/// and no more than he can have to spare. It is mostly not the landed who have the coin.
fn along(look: &Look, gains: &Gains, town: TownId, earns: f64, wants: f64, years: f64) -> f64 {
    let a = cost::along(look, gains, town);
    if !(a.land + a.trade).is_some() { return 0.0; }
    let asks = look.given(&cost::WAITING);
    let merchants = cost::would_put_in(a.trade, earns, asks).min(wants * a.trade / (a.land + a.trade));
    if !a.land.is_some() { return merchants; }
    let ground = cost::Ground::of(look, town);
    let landed = look.board.groups_in(town).map(|(id, g)| {
        let part = ground.part(look, id);
        if part <= 0.0 { 0.0 } else { cost::would_put_in(part * a.land, earns, asks).min(part * wants).min(to_spare(g, years)) }
    });
    merchants + landed.sum::<f64>()
}

/// What everybody who lives along a line gains by it in a year, beside what it takes in.
pub fn beside(look: &Look, gains: &Option<Gains>) -> f64 {
    gains.as_ref().map_or(0.0, |g| g.towns.iter().map(|t| { let a = cost::along(look, g, *t); (a.land + a.trade).0 }).sum())
}

/// Coin that would come in for a line while its list lies open, and in so many years after that: from anybody who hears of it, as far as a share earns more than
/// he asks for waiting; or from those along it, for what it saves them, if that is more.
fn would_come(look: &Look, towns: &[TownId], gains: &Option<Gains>, earns: f64, wants: f64, years: f64) -> f64 {
    let for_shares = saved_in(&savings(look, earns, years), &whoever_hears(look, towns));
    let for_the_road: f64 = gains.as_ref().map_or(0.0, |g| g.towns.iter().map(|t| along(look, g, *t, earns, wants, years)).sum());
    for_shares.max(for_the_road)
}

pub fn saved_in(savings: &BTreeMap<TownId, f64>, towns: &[TownId]) -> f64 {
    let mut once = towns.to_vec();
    once.sort_unstable();
    once.dedup();
    once.iter().filter_map(|t| savings.get(t)).sum()
}

/// What lenders ask for a pound a year in a town, of somebody who begins something: by the last
/// loan that was agreed, else by what they offer. In what coin buys, as everything it is held against.
fn lenders_ask(look: &Look, town: TownId) -> Option<f64> {
    prices::line(look, town, look.facts.ware(Ware::Loan(LoanKind::Venture))).and_then(|w| w.price.or(w.next).or(w.slow)).map(|p| p.to_f64() - cost::dearer(look))
}

/// What a pound put in by an owner earns, if the whole earns so much and the rest of it is
/// lent at the price of such loans here. Whoever lends takes less than the line brings, and
/// what is over falls to those who own it. `own` is the part that the owners put up.
pub fn stake_earns(look: &Look, town: TownId, whole: f64, own: f64) -> f64 {
    let own = own.clamp(0.01, 1.0);
    match lenders_ask(look, town) {
        Some(asks) if whole > asks => (whole - (1.0 - own) * asks) / own,
        _ => whole,
    }
}

impl Company {
    pub fn party(&self) -> Party { Party::Project(self.id) }

    /// Lays out the list: how many shares there are for what is asked, and until when.
    fn lay_out_lists(&mut self, look: &Look, tray: &mut Tray, was: f64) {
        let me = self.party();
        let Some(r) = &mut self.raising else { return };
        // The old owners keep the shares they have. The new ones get as many for a pound as a
        // pound's worth of the company has already, so nobody's part is altered.
        let old: u32 = look.books.owners(me).iter().map(|o| o.3).sum();
        let worth = was.max(r.wants * look.given(&given::OLD_HANDS)).max(1e-6);
        r.parts = if old == 0 { WHOLE } else { (old as f64 * r.wants / worth).ceil().clamp(1.0, 1.0e8) as u32 };
        r.until = Some(look.day + look.given(&given::ASKS_FOR) as i32);
        self.asked = look.day;
        self.cry_out(look, tray);
    }

    /// Asks in every town along the line for what is still wanting, each for its part by how
    /// much people there seem to have. Few put in all they would on the first day they hear
    /// of a thing, so it is cried out again every fortnight while the list lies open.
    fn cry_out(&mut self, look: &Look, tray: &mut Tray) {
        let (me, home) = (self.party(), self.town);
        let why = if self.next.is_some() { self.next_why.clone() } else { self.why.clone() };
        let (Some(purse), Some(r)) = (self.purse, &mut self.raising) else { return };
        let Some(until) = r.until else { return };
        r.called = look.day;
        let wanting = (r.wants - r.got()).max(0.0);
        // A share costs the same on every day.
        let left = (r.parts as f64 * wanting / r.wants.max(1e-9)).ceil() as i64;

        let has = savings(look, r.earns, 0.0);
        let along_it: Vec<TownId> = r.towns.iter().copied().filter(|t| prices::stands(look, *t)).collect();
        // Those elsewhere are asked as soon as people there have heard of it.
        let since = until - look.given(&given::ASKS_FOR) as i32;
        let heard = |t: &TownId| along_it.contains(t) || *t != home && has.contains_key(t) && prices::stands(look, *t) && look.board.has_heard(*t, board::LivesOn::Business, home, since);
        let mut towns: Vec<TownId> = whoever_hears(look, &along_it).into_iter().filter(heard).collect();
        if towns.is_empty() { towns.push(home); }
        // Those along the line are asked for their part before it is seen who has coin to spare: they
        // gain by it, and strangers do not.
        let gains = r.gains;
        let theirs: Vec<f64> = towns.iter().map(|t| gains.map_or(0.0, |g| along(look, &g, *t, r.earns, r.wants, 0.0))).collect();
        let mut weights: Vec<f64> = towns.iter().zip(&theirs).map(|(t, along)| has.get(t).copied().unwrap_or(0.0).max(*along)).collect();
        // Nobody seems to have any: then the same is asked everywhere.
        if weights.iter().sum::<f64>() <= 0.0 { weights.iter_mut().for_each(|w| *w = 1.0); }
        let coins = share_out(Coin::from_f64(wanting).0, &weights);
        let parts = share_out(left, &weights);
        for ((town, coin), parts) in towns.iter().zip(coins).zip(parts) {
            if coin <= 0 || parts <= 0 { continue; }
            tray.call(Call::Stake { by: me, purse, town: *town, coin: Coin(coin), earns: r.earns, parts: parts as u32, until, why: why.clone(), gains, whose: None });
        }
    }

    /// A second track, or a better surface on what is its own already, and no piece of a plan. A toll road is laid where the old road of the parish lies, and that is one.
    pub(crate) fn betters_its_own(&self, look: &Look, line: &LinePlan) -> bool { line.in_place && line.on.iter().all(|l| look.ways.links.get(*l).is_some_and(|l| l.owner == self.party())) }

    /// Nobody had the coin for this piece. If more of the line lies there already the plan is kept, with this piece at its head: what follows would join nothing without it.
    /// But not for ever. Neither for a second track nor for a branch into the yard of a works: whoever thinks of such things thinks of them again.
    fn puts_off(&mut self, look: &Look, leg: &Leg) {
        if self.links.is_empty() || self.betters_its_own(look, &leg.line) || leg.towns[0] == leg.towns[1] { return; }
        if look.day.years_since(self.since) > look.given(&given::PLAN_KEPT) { return self.later.clear(); }
        self.kind = leg.line.kind;
        self.later.insert(0, leg.towns);
    }

    /// Pounds a year that its loans take.
    fn debts(&self, look: &Look) -> f64 {
        look.books.owes(self.party()).into_iter().map(|d| look.books.deal(d)).filter(|d| matches!(d.terms, Terms::Loan { .. })).map(|d| d.a_year().0).sum()
    }

    /// Pounds that it owes to lenders.
    fn owes(&self, look: &Look) -> f64 {
        look.books.owes(self.party()).into_iter().map(|d| if let Terms::Loan { owed, .. } = look.books.deal(d).terms { owed.to_f64() } else { 0.0 }).sum()
    }

    /// Coin in its purse that is not needed to run what it has. All of it, while it has
    /// nothing yet.
    fn free(&self, look: &Look, upkeep: f64) -> f64 {
        // What its engines will cost is spoken for.
        let coin = (self.purse.map_or(0.0, |p| look.books.can_pay(p).to_f64()) - crate::engines::costs(look, self.town, &self.engines)).max(0.0);
        if self.links.is_empty() { return coin; }
        (coin - look.given(&given::KEEPS_RUNNING) * (upkeep + self.debts(look))).max(0.0)
    }

    /// Coin that is not needed to run the line goes to the owners, each by their part. While
    /// there are pieces to follow, some of it is kept for them.
    fn share_out(&self, look: &Look, tray: &mut Tray, upkeep: f64) {
        let mut free = self.free(look, upkeep);
        if !self.later.is_empty() { free *= 1.0 - look.given(&given::FOR_THE_NEXT); }
        let owners = look.books.owners(self.party());
        let weights: Vec<f64> = owners.iter().map(|o| o.3 as f64).collect();
        for (o, n) in owners.iter().zip(share_out(Coin::from_f64(free).0, &weights)) {
            if n > 0 { tray.book(self.party(), tag::OTHER, BookAct::Settle { deal: o.0, coin: Coin(n) }); }
        }
    }
}

/// A holding. The company pays its owners itself, when there is something to pay; the
/// promise only says who they are, so it never falls due by the calendar.
fn owned(c: &Company, me: Party, purse: PurseId, who: Party, to: PurseId, parts: u32, day: Day) -> Deal {
    const NEVER: i32 = i32::MAX / 4;
    Deal {
        key: c.key.and(to.0 as u64).and(day.0 as i64 as u64),
        from: me,
        from_purse: purse,
        to: who,
        to_purse: to,
        terms: Terms::Owned { of: me, parts },
        since: day,
        until: None,
        every: NEVER,
        behind: Coin::NONE,
        missed: 0,
        ended: None,
    }
}

/// Shares of a company of old for those who live from what they own in some towns, to each by the coin
/// in his purse. A dozen of them hold all of it.
pub fn shares_of_old(look: &Look, c: &Company, purse: PurseId, towns: &[TownId], tray: &mut Tray) {
    const HOLDERS: usize = 12;
    let mut who: Vec<(GroupId, PurseId, f64)> = look
        .board
        .groups_alive()
        .filter(|(_, g)| towns.contains(&g.town) && matches!(g.lives_on, board::LivesOn::Property | board::LivesOn::Business))
        .filter_map(|(id, g)| Some((id, *look.books.purses_of(Party::Group(id)).first()?, g.coin.to_f64().max(0.0) + (g.women + g.men) as f64 * 0.01)))
        .collect();
    who.sort_by(|a, b| b.2.total_cmp(&a.2).then(a.0.cmp(&b.0)));
    who.truncate(HOLDERS);
    let all: f64 = who.iter().map(|w| w.2).sum();
    for (id, to, weight) in who {
        let parts = (WHOLE as f64 * weight / all.max(1e-9)).round() as u32;
        if parts > 0 { tray.book(c.party(), tag::OTHER, BookAct::Agree(owned(c, c.party(), purse, Party::Group(id), to, parts, look.day))); }
    }
}

impl Building {
    /// What the ways of a company take to keep, in pounds a year.
    fn upkeep_of(&self, c: &Company) -> f64 { c.links.iter().filter_map(|l| self.costs_a_year.get(l)).map(|u| *u as f64).sum() }

    /// What a company would be sold for: its lines by what they leave, its coin, and what
    /// its owners have put into the piece under way and have not had back, less its debts.
    fn worth_of(&self, look: &Look, c: &Company) -> f64 {
        let leaves = c.links.iter().map(|l| links::income(look, *l)).sum::<f64>() - self.upkeep_of(c);
        let lines = leaves.max(0.0) * maths::annuity(c.habit.patience.max(0.01), look.given(&given::RECKONS));
        let rising = c.under_way.and_then(|p| self.project(p)).map_or(0.0, |p| (p.paid_in - p.at_home).at_least_none().to_f64());
        c.purse.map_or(0.0, |p| look.books.can_pay(p).to_f64()) + lines + rising - c.owes(look)
    }

    /// Takes a line on: a company that is there already, or a new one, if it looks as if
    /// enough people would put coin in. False when nobody would.
    pub(crate) fn undertake(&mut self, look: &Look, v: Venture, tray: &mut Tray) -> bool {
        let least = least_own(look, &v.leg);
        // What a lender holds back of the most that lenders give is asked of the owners too, and so
        // is what no bank here has.
        let could = cost::lent_to_one(look, builds_in(look, v.leg.towns)) / v.leg.cost.max(1.0);
        let least = least.max(1.0 + look.given(&given::DEARER) - could).min(1.0);
        // What the last lines came to beyond their bills is what this one is asked to have in hand,
        // or in the hands of those who own it. No lender gives it.
        let came_to = look.board.came_to(WorkSort::Way(v.leg.line.kind));
        let least = least + came_to - 1.0;
        let own = (look.given(&given::OWNERS_PUT) + least - least_ever(look)).max(least).min(came_to);
        // Where a lender asks more for a pound than the line will earn on it, each pound that is lent
        // is paid for out of the owners' part. Then they put up all of it, or leave it.
        let hope = cost::Hope {
            a_year: ByYear::of(v.leg.a_year),
            grows: v.leg.reckons.grows,
            years: look.given(&given::RECKONS),
            wait: 1.0,
            scrap: 0.0,
            patience: v.leg.reckons.patience,
        };
        let earns = hope.earns_on(v.leg.cost * came_to);
        let too_dear = lenders_ask(look, v.home).is_some_and(|asks| asks >= earns);
        let (least, own) = if too_dear { (came_to, came_to + look.given(&given::DEARER)) } else { (least, own) };
        let (put, need) = (v.leg.cost * own, v.leg.cost * least);
        // Nobody has the coin for a canal in his drawer, nor does he need it there. What the first half year takes has to come before the first spade; for the
        // rest people are asked while the work goes on, and pay out of what they lay by in those years. All of it has to be in sight.
        let first = v.leg.first.min(need);
        let years = ((v.leg.weeks - promote::FIRST_WEEKS) / rate::WEEKS_IN_YEAR).max(0.0);
        let enough = |has: f64, towns: &[TownId]| would_come(look, towns, &v.leg.gains, stake_earns(look, v.home, earns, own), need - has, years) >= need - has && would_come(look, towns, &v.leg.gains, stake_earns(look, v.home, earns, own), need - has, 0.0) >= first - has;
        let is_free = |c: &Company| c.standing == Standing::Running && c.under_way.is_none() && c.next.is_none() && c.purse.is_some();
        let near = |c: &Company| c.town == v.home || v.leg.towns.contains(&c.town) || c.links.iter().filter_map(|l| self.link_towns.get(l)).any(|t| t.iter().any(|t| v.leg.towns.contains(t)));
        // A company that has a lesser line there lays this one itself, or nobody does.
        let bed = match links::whose_bed(look, &v.leg.line)[..] { [] => None, [Party::Project(id)] => Some(id), _ => return false };
        if v.by.is_some_and(|by| bed.is_some_and(|bed| bed != by)) { return false; }
        let there = match v.by.or(bed) {
            // Nobody else lays a second track beside theirs.
            Some(id) => match self.companies.iter().position(|c| c.id == id && is_free(c)) {
                Some(i) => Some(i),
                None => return false,
            },
            // Whoever has pieces of a line still to lay goes on with that, and takes on no other but of the same kind.
            None => self.companies.iter().position(|c| is_free(c) && c.medium == v.medium && near(c) && (c.later.is_empty() || c.kind == v.leg.line.kind)),
        };
        let mut towns: Vec<TownId> = v.leg.towns.iter().chain(v.later.iter().flatten()).chain([&v.home]).copied().collect();
        let earns = stake_earns(look, v.home, earns, own);
        let gains = v.leg.gains;
        // No more is called for at once than a year's work takes. The rest may lie with those who own it until it is wanted.
        let call = (put / years.max(1.0)).max(first * (1.0 + look.given(&given::DEARER))).min(put);
        let list = |has: f64, towns: Vec<TownId>| Raising::new(look, (call - has).max(0.0), (first - has).max(0.0), earns, towns, gains);
        if let Some(i) = there {
            let c = &self.companies[i];
            let has = c.free(look, self.upkeep_of(c));
            towns.push(c.town);
            if !enough(has, &towns) { return false; }
            // Those who own it hear of it too, wherever its other lines lie.
            towns.extend(c.links.iter().filter_map(|l| self.link_towns.get(l)).flatten());
            let c = &mut self.companies[i];
            if !v.later.is_empty() { c.kind = v.leg.line.kind; }
            c.later.splice(0..0, v.later);
            c.next = Some(Box::new(v.leg));
            c.next_why = v.why;
            if has < call {
                c.standing = Standing::Raising;
                c.raising = Some(list(has, towns));
            }
            c.asked = look.day;
            let id = c.id;
            self.fresh.push(id);
            return true;
        }
        if !enough(0.0, &towns) { return false; }
        let mut key = look.board.towns.get(v.home).map_or(key_of("company"), |t| t.key).and(key_of("company").0).and(look.day.0 as i64 as u64);
        while self.companies.iter().any(|c| c.key == key) { key = key.and(1); }
        let id = self.new_id();
        tray.book(Party::Project(id), tag::OPEN, BookAct::Open { owner: Party::Project(id), town: v.home });
        self.companies.push(Company {
            id,
            key,
            town: v.home,
            medium: v.medium,
            kind: v.leg.line.kind,
            since: look.day,
            purse: None,
            asked: look.day,
            habit: Habit::draw(look.givens, look.chance.who(key).why("how a promoter reckons"), look.given(&cost::WAITING), look.given(&given::PATIENCE_SPREAD)),
            standing: Standing::Raising,
            raising: Some(list(0.0, towns)),
            first: ProjectWhat::Way { line: Box::new(v.leg.line.clone()), lanes: v.leg.lanes, ends: v.leg.ends },
            next: Some(Box::new(v.leg)),
            next_why: v.why.clone(),
            later: v.later,
            under_way: None,
            gains: None,
            links: Vec::new(),
            engines: Vec::new(),
            laid_out: 0.0,
            why: v.why,
        });
        self.fresh.push(id);
        true
    }

    /// A day of the companies. Most of them do nothing on most days.
    pub(crate) fn run_companies(&mut self, look: &Look, tray: &mut Tray) {
        for i in 0..self.companies.len() {
            match self.companies[i].standing {
                Standing::Folded => {}
                Standing::Raising => self.raise(look, tray, i),
                Standing::Running => {
                    let c = &self.companies[i];
                    if c.links.is_empty() && c.under_way.is_none() && c.next.is_none() && look.day - c.asked > 3 {
                        // Its first piece came to nothing, and what was left has come back.
                        self.wind_up(look, i);
                        continue;
                    }
                    if self.companies[i].next.is_some() && self.companies[i].under_way.is_none() { self.start_leg(look, tray, i); }
                    if look.turn(self.companies[i].key, 365, "what would go there now") { self.reckons_anew(look, i); }
                    if look.turn(self.companies[i].key, 30, "how the work comes on") { self.ask_again(look, tray, i); }
                    if look.turn(self.companies[i].key, 30, "does anybody come") { self.look_who_comes(look, tray, i); }
                    if look.turn(self.companies[i].key, 91, "what is left for the owners") { self.pay_owners(look, tray, i); }
                    if look.turn(self.companies[i].key, 182, "the next piece") { self.next_piece(look, tray, i); }
                }
            }
        }
    }

    /// The list lies open: is there enough on it, and is its last day over?
    fn raise(&mut self, look: &Look, tray: &mut Tray, i: usize) {
        let was = self.worth_of(look, &self.companies[i]);
        let c = &mut self.companies[i];
        if c.purse.is_none() {
            if look.day - c.asked > 4 {
                tray.book(Party::Project(c.id), tag::OPEN, BookAct::Open { owner: Party::Project(c.id), town: c.town });
                c.asked = look.day;
            }
            return;
        }
        let Some(r) = &c.raising else {
            c.standing = Standing::Running;
            return;
        };
        let Some(until) = r.until else { return c.lay_out_lists(look, tray, was) };
        let got = r.got();
        // Whoever decides on the last day pays on that day, and it is seen on the next.
        if got < r.wants * 0.999 && look.day <= until + 1 {
            // Everybody has thought about it within a week of hearing it.
            if look.day - r.called >= FORTNIGHT && until - look.day > 7 { c.cry_out(look, tray); }
            return;
        }
        let enough = got >= r.least * 0.999;
        let r = c.raising.take();
        c.standing = Standing::Running;
        c.asked = look.day;
        let id = c.id;
        self.fresh.push(id);
        if let Some(p) = self.companies[i].under_way {
            // It was for work that had run short. Whatever has come goes on with it.
            self.pay_in(look, tray, i, p);
        } else if !enough {
            if let Some(r) = r { self.give_back(look, tray, i, &r); }
        }
    }

    /// Too few came. Everybody has their own back, and their shares end.
    fn give_back(&mut self, look: &Look, tray: &mut Tray, i: usize, r: &Raising) {
        let c = &mut self.companies[i];
        let me = c.party();
        if let Some(leg) = c.next.take() { c.puts_off(look, &leg); }
        let owners = look.books.owners(me);
        let mut each: BTreeMap<Party, Coin> = BTreeMap::new();
        for (who, coin) in &r.came { *each.entry(*who).or_default() += *coin; }
        for (who, coin) in each {
            if let (Some(from), Some(to)) = (c.purse, prices::purse_of(look.books, who, c.town)) {
                tray.book(me, tag::OTHER, BookAct::Pay { from, to, most: coin, why: Why::WoundUp });
            }
            // The shares they had for it. Whoever owned some before keeps those.
            let mut bought = (r.parts as f64 * coin.to_f64() / r.wants.max(1e-9)).ceil() as u32;
            for o in owners.iter().filter(|o| o.1 == who) {
                let goes = bought.min(o.3);
                bought -= goes;
                if goes == 0 { continue; }
                let act = if goes == o.3 {
                    BookAct::End { deal: o.0 }
                } else {
                    BookAct::Alter { deal: o.0, terms: Terms::Owned { of: me, parts: o.3 - goes }, until: None }
                };
                tray.book(me, tag::OTHER, act);
            }
        }
        if c.links.is_empty() {
            c.standing = Standing::Folded;
            c.later.clear();
            let id = c.id;
            self.ended.push((id, look.day));
        }
    }

    /// What came into the purses of companies today, by who put it in.
    pub(crate) fn hear_stakes(&mut self, look: &Look, done: &Done, tray: &mut Tray) {
        for c in &mut self.companies {
            let me = c.party();
            for r in done.came_to(me) {
                // Its own projects pay it too, and that is no stake.
                if r.why != Why::Founded || matches!(r.from, Party::Project(_) | Party::Nobody) { continue; }
                if let Some(list) = &mut c.raising {
                    list.came.push((r.from, r.coin));
                } else if c.standing == Standing::Folded {
                    // Too late: there is nothing left to own a part of.
                    if let Some(to) = prices::purse_of(look.books, r.from, c.town) { tray.book(me, tag::OTHER, BookAct::Pay { from: r.purse, to, most: r.coin, why: Why::WoundUp }); }
                }
            }
        }
    }

    /// Puts what a company has into the work under way.
    fn pay_in(&mut self, look: &Look, tray: &mut Tray, i: usize, project: ProjectId) {
        let c = &self.companies[i];
        let most = Coin::from_f64(c.free(look, self.upkeep_of(c)));
        let Some(from) = c.purse else { return };
        let Some(to) = self.project(project).and_then(|p| p.purse) else { return };
        // In the project's name, so that it hears how much has come.
        if most.is_some() { tray.book(Party::Project(project), tag::OWN, BookAct::Pay { from, to, most, why: Why::Founded }); }
    }

    /// Has the work under way run short, or not even begun because lenders gave too little,
    /// with nothing left in the company's own purse? Then its owners, and whoever else likes
    /// what the rest would earn, are asked for more before it stands still for good or is
    /// dropped. What has been spent is spent, so the nearer the end, the better the terms.
    fn ask_again(&mut self, look: &Look, tray: &mut Tray, i: usize) {
        let c = &self.companies[i];
        let Some(p) = c.under_way.and_then(|p| self.project(p)) else { return };
        let Some(mut wants) = short_by(look, p) else { return };
        let (project, on_paper, earns) = (p.id, p.phase == Phase::Gathering, p.return_on_rest(look));
        let bill = p.bill;
        let came_out = p.unforeseen.came_out.last().map(|c| c.day);
        let moved = p.moved;
        let free = c.free(look, self.upkeep_of(c));
        // Work that has begun asks its company by itself when it runs low. A plan does not, so
        // what its company has earned meanwhile goes to it here, before anybody is asked.
        if on_paper { self.pay_in(look, tray, i, project); }
        let c = &self.companies[i];
        // Whoever is asked for the last few planks of a line that is all but there is asked at once.
        let crumb = !on_paper && wants <= bill * look.given(&given::DEARER);
        // And whoever has struck water since they were last asked need not wait to say so.
        let news = came_out.is_some_and(|d| d > c.asked);
        // Calls came every two or three months for as long as the work went on. Where the last coin has gone into the line, and everybody
        // can walk out and see it there, the next is asked for as soon as it is wanted; only where nothing came of it they wait a year. A pipe of five
        // weeks' work lay open for three years because its company asked once in twelve months.
        let built = !on_paper && moved > c.asked;
        if !crumb && !news && !built && look.day.years_since(c.asked) < look.given(&given::ASKS_AGAIN) || free >= wants * 0.5 { return; }
        if on_paper { wants -= free; }
        // What stood still for want of coin turns out dearer once more.
        wants *= 1.0 + look.given(&given::DEARER);
        let mut towns: Vec<TownId> = self.leg_towns.get(&project).into_iter().flatten().copied().collect();
        towns.push(c.town);
        let c = &mut self.companies[i];
        c.standing = Standing::Raising;
        c.raising = Some(Raising::new(look, wants, 0.0, earns, towns, c.gains));
        c.asked = look.day;
        let id = c.id;
        self.fresh.push(id);
    }

    /// Once a year, while it is being laid: what would go by it today, and what should be asked for it? A line takes years, and what was carried when it was drawn up
    /// is an old story by then: one stood still as not worth its rest by the loads of five years before, while a third more went that way.
    ///
    /// Each year's answer counts as much as every one before it, and no more. Carting is dear in one year and cheap in the next, and a line serves for forty: one that was
    /// two thirds dug was given up for what a tonne cost by the road in one spring.
    fn reckons_anew(&mut self, look: &Look, i: usize) {
        let c = &self.companies[i];
        let Some(p) = c.under_way.and_then(|p| self.project(p)) else { return };
        // Of a longer line only the whole can say what its first piece will bring. What joins this one is to follow it.
        let ends = self.leg_towns.get(&p.id).copied().unwrap_or([p.town; 2]);
        if c.later.iter().flatten().any(|t| ends.contains(t)) { return; }
        let Some((tolls, gains, toll)) = promote::brings_now(self, look, p) else { return };
        let Some(upkeep) = p.draw(look).map(|d| d.upkeep) else { return };
        let (id, beside) = (p.id, beside(look, &Some(gains)));
        self.companies[i].gains = Some(gains);
        let Some(p) = self.project_mut(id) else { return };
        let years = 1.0 + look.day.years_since(p.since).floor().max(1.0);
        let on = |was: f64, now: f64| was + (now - was) / years;
        // Whatever it is, it is not nothing: a plan without a yearly sum is one of which nobody can say what it brings.
        (p.plan.a_year, p.beside, p.toll, p.fresh) = (ByYear::of(on(p.plan.a_year.to_f64().0, tolls - upkeep).max(1.0)).kept(), on(p.beside, beside), toll, true);
    }

    /// Begins the next piece, with all the coin there is for it.
    fn start_leg(&mut self, look: &Look, tray: &mut Tray, i: usize) {
        let own = self.companies[i].free(look, self.upkeep_of(&self.companies[i]));
        let c = &mut self.companies[i];
        let (Some(purse), Some(leg)) = (c.purse, c.next.take()) else { return };
        // Its row on the board told of what that would cost.
        self.fresh.push(c.id);
        let leg = *leg;
        if own < leg.first * 0.99 {
            // What there was for it has gone elsewhere meanwhile. A work that would stop
            // before its end is not begun.
            c.puts_off(look, &leg);
            c.asked = look.day;
            return;
        }
        let town = builds_in(look, leg.towns);
        let engines = crate::engines::costs(look, c.town, &leg.engines);
        let bill = (leg.cost - engines).max(0.0);
        let own = (own - engines).max(0.0);
        let put = bill * (look.board.came_to(WorkSort::Way(leg.line.kind)) + look.given(&given::DEARER));
        for (good, n) in leg.engines { bill::put(&mut c.engines, good, n); }
        let plan = Plan {
            for_whom: Party::Project(c.id),
            purse,
            town,
            what: ProjectWhat::Way { line: Box::new(leg.line), lanes: leg.lanes, ends: leg.ends },
            plot: None,
            cost: Coin::from_f64(bill),
            a_year: ByYear::of(leg.a_year).kept(),
            // With what was asked for beyond the bill, because the last ones came to more. It is for this
            // piece that people gave it.
            own: Coin::from_f64(own.min(put)),
            why: c.next_why.clone(),
        };
        c.gains = leg.gains;
        let is_a_piece = matches!(&plan.what, ProjectWhat::Way { line, .. } if !c.betters_its_own(look, line));
        let extra = begin::Extra { also: leg.also, toll: leg.toll, instead_of: leg.instead_of, reckons: Some(leg.reckons) };
        let project = self.begin(look, plan, extra, tray);
        let c = &mut self.companies[i];
        c.under_way = project;
        c.asked = look.day;
        // There is no ground for it. What was to follow would join nothing.
        if project.is_none() && is_a_piece { c.later.clear(); }
        if let Some(p) = project { self.leg_towns.insert(p, leg.towns); }
    }

    fn pay_owners(&mut self, look: &Look, tray: &mut Tray, i: usize) {
        let c = &self.companies[i];
        let open = c.purse.is_some_and(|p| !look.books.purse(p).closed);
        if !open {
            // Whoever took it over closed its purse with the old owners' accounts.
            let (id, town) = (c.id, c.town);
            tray.book(Party::Project(id), tag::OPEN, BookAct::Open { owner: Party::Project(id), town });
            return;
        }
        // Its lines may have been cut in two where others joined them.
        let links = links::pieces_of(look, self.companies[i].party());
        for x in &links { self.enter_piece(look, *x); }
        self.companies[i].links = links;
        let c = &self.companies[i];
        // While a piece is being raised or built, its coin is not the owners' to take. But where the work stands because it is not worth its rest they have back what
        // has not been laid out.
        let halted = c.under_way.and_then(|p| self.project(p)).is_some_and(|p| p.halted);
        if (c.links.is_empty() || c.next.is_some() || c.under_way.is_some()) && !halted { return; }
        c.share_out(look, tray, self.upkeep_of(c));
    }

    /// The first piece earns: is the next one worth laying, by the traffic there is now?
    fn next_piece(&mut self, look: &Look, tray: &mut Tray, i: usize) {
        let c = &self.companies[i];
        if c.later.is_empty() || c.under_way.is_some() || c.next.is_some() || c.links.is_empty() { return; }
        let earns = c.links.iter().map(|l| links::income(look, *l)).sum::<f64>() - self.upkeep_of(c);
        if earns <= 0.0 { return; }
        let (home, kind, medium, why) = (c.town, c.kind, c.medium, c.why.clone());
        let towns = c.later[0];
        let rest = c.later[1..].to_vec();
        // The purse first: its own, and what people along the line could put to it.
        let whole = earns / c.laid_out.max(1.0);
        let shares = saved_in(&savings(look, stake_earns(look, home, whole, look.given(&given::OWNERS_PUT)), look.given(&given::LINE_TAKES)), &whoever_hears(look, &[towns[0], towns[1], home]));
        let bears = bears_with(look, c.free(look, self.upkeep_of(c)) + shares, cost::lent_to_one(look, builds_in(look, towns)));
        match promote::leg_between(self, look, home, kind, towns, bears) {
            Some(leg) => {
                self.companies[i].later.clear();
                let by = Some(self.companies[i].id);
                if !self.undertake(look, Venture { home, medium, leg, later: rest.clone(), why, by }, tray) {
                    // Nobody has the coin this year. The plan is kept.
                    self.companies[i].later = [vec![towns], rest].concat();
                }
            }
            // After some years of looking at a piece that does not pay, the plan is let go.
            None if look.day.years_since(self.companies[i].since) > look.given(&given::PLAN_KEPT) => self.companies[i].later.clear(),
            None => {}
        }
    }

    /// It ends. Its lenders are paid, and its owners have what is left (`world::over`).
    pub(crate) fn wind_up(&mut self, look: &Look, i: usize) {
        let c = &mut self.companies[i];
        c.standing = Standing::Folded;
        c.raising = None;
        c.next = None;
        c.later.clear();
        let id = c.id;
        self.fresh.push(id);
        self.ended.push((id, look.day));
    }

    /// A lender or somebody else has taken a company over. The trains run the next day, and
    /// what was being built for it goes on: only those who own it are others.
    pub(crate) fn new_owner(&mut self, look: &Look, tray: &mut Tray, i: usize, to: Party) {
        let c = &self.companies[i];
        let me = c.party();
        for o in look.books.owners(me) { tray.book(me, tag::OTHER, BookAct::End { deal: o.0 }); }
        if let (Some(purse), Some(theirs)) = (c.purse, prices::purse_of(look.books, to, c.town)) {
            tray.book(me, tag::OTHER, BookAct::Agree(owned(c, me, purse, to, theirs, WHOLE, look.day)));
        }
        let id = c.id;
        self.fresh.push(id);
        for n in 0..self.live.len() {
            if self.live[n].plan.for_whom != me { continue; }
            let p = self.wake(n);
            // Read again as anybody would who had just come to it.
            p.halted = false;
            p.moved = look.day;
            p.fresh = true;
        }
    }
}

/// How much is wanting for another year of some work whose purse is nearly empty, or for one that cannot begin
/// with what has come together for it. None while it has enough for its next step, or while
/// something else than coin holds it up.
fn short_by(look: &Look, p: &Project) -> Option<f64> {
    if p.halted { return None; }
    let next = match p.phase {
        Phase::Gathering => p.to_begin(look) * 0.99,
        Phase::Rising | Phase::Stopped => p.takes(look, look.given(&given::RUNS_LOW)),
        _ => return None,
    };
    let has = look.books.can_pay(p.purse?).to_f64();
    if has >= next { return None; }
    let soon = p.takes(look, rate::WEEKS_IN_YEAR).max(next).min(p.still_to_pay(look));
    Some((soon - has).max(0.0)).filter(|w| *w > 0.0)
}
