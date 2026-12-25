//! For whoever measures: where the hours go that a family means to give to its benches, and what those with
//! hours left over could take up. It decides nothing, and asks the rules of [`crate::making`].

use crate::given::*;
use crate::group::Group;
use crate::making::{Craft, WEEKS_WANTED, hours_of, served, share_of_seats, spare_hours};
use crate::town::{Ctx, Town};
use crate::working::rest;
use base::*;
use board::LivesOn;

/// Why stuff that a bench waits for has not come to it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Lacks {
    /// Nobody has offered any here for a month; there is some, and the bench has not the coin for a week of it nor
    /// anybody's trust; it is dearer than the finished thing can bear; or others were quicker.
    #[default]
    NotSold,
    NoCoin,
    TooDear,
    Outbid,
}

/// Hours a week of one group at one bench: those that are meant for it, and what becomes of them.
#[derive(Clone, Copy, Debug)]
pub struct Seat {
    pub town: TownId,
    pub group: GroupId,
    pub lives: LivesOn,
    pub trade: Option<TradeId>,
    /// None: hours that are left over and meant for no bench.
    pub makes: Option<GoodId>,
    /// The way it goes about it.
    pub recipe: Option<RecipeId>,
    pub meant: f64,
    pub worked: f64,
    /// Not worked, since an hour of it brings less than rest is worth; since no more of it is sold; and since stuff
    /// for it is not there, which one.
    pub rests: f64,
    pub buyers: f64,
    pub stuff: f64,
    pub lacks: Option<GoodId>,
    pub why: Lacks,
    /// Pounds that an hour of it leaves at the prices of the town, those that it has brought, and what rest is worth.
    pub pays: f64,
    pub brought: f64,
    pub rest: f64,
}

/// Something that hands could make in a town and that is asked for there, beside who could do it.
#[derive(Clone, Copy, Debug)]
pub struct OpenBench {
    pub town: TownId,
    pub recipe: RecipeId,
    pub good: GoodId,
    /// Pounds for an hour of practised hands, hours a week asked for, offered and of those asked for in vain.
    pub an_hour: f64,
    pub wanted: f64,
    pub offered: f64,
    pub in_vain: f64,
    /// Hours a day of those who have learnt the trade and have no work in it, and of all who have none.
    pub masters_idle: f64,
    pub idle: f64,
    /// Of those, the hours a day of them to whom it would bring more than what all their hours bring now, and
    /// the hours of a beginner for one of practised hands, in the mean of all who are idle.
    pub would: f64,
    pub slow: f64,
}

/// Hours that benches meant to work on what they had, and those of them that came to nothing since something in the store
/// was gone when the run was carried out; by what was made. Added up while somebody listens, for all worlds of the program.
static CAME_TO_NOTHING: std::sync::Mutex<Option<std::collections::BTreeMap<GoodId, [f64; 2]>>> = std::sync::Mutex::new(None);
pub fn listen_to_runs() -> std::collections::BTreeMap<GoodId, [f64; 2]> { CAME_TO_NOTHING.lock().map(|mut m| m.replace(Default::default()).unwrap_or_default()).unwrap_or_default() }
pub(crate) fn ran(good: GoodId, hours: f64, share: f64) {
    if let Ok(mut m) = CAME_TO_NOTHING.lock() && let Some(m) = m.as_mut() {
        let row = m.entry(good).or_default();
        (row[0], row[1]) = (row[0] + hours, row[1] + hours * (1.0 - share));
    }
}

pub(crate) fn seats(ctx: &Ctx, town: &Town, g: &Group, out: &mut Vec<Seat>) {
    let spare = spare_hours(g);
    let share = share_of_seats(g, spare);
    let asks = rest(town.times.rest, g);
    let seat = |makes, meant| Seat { town: town.id, group: g.id, lives: g.kind.lives, trade: g.kind.trade, makes, recipe: None, meant, worked: 0.0, rests: 0.0, buyers: 0.0, stuff: 0.0, lacks: None, why: Lacks::NotSold, pays: 0.0, brought: 0.0, rest: asks };
    let mut left = spare;
    for b in &g.benches {
        let Some(first) = b.steps.first() else { continue };
        let main = first.gives[0];
        let mut s = seat(Some(main.0), b.seats * share);
        s.recipe = Some(first.recipe);
        left -= s.meant;
        (s.pays, s.brought) = (b.pays(ctx, town), b.an_hour());
        let hours = if s.pays < asks { s.meant * maths::pow((s.pays / asks).max(0.0), 1.0 / ctx.given(&REST_BENDS)) } else { s.meant };
        s.rests = s.meant - hours;
        let lot = hours * ctx.given(&FIRST_LOT);
        let (pace, stock) = b.outs.iter().find(|o| o.good == main.0).map_or((0.0, 0.0), |o| (o.pace, o.stock.to_f64()));
        let would = if served(ctx, main.0) { (pace * 1.25 / main.1 * b.run_hours).max(lot) } else { ((pace * (WEEKS_WANTED + 1.0)).max(lot / b.run_hours * main.1) - stock).max(0.0) / main.1 * b.run_hours };
        s.worked = b.hours.min(hours);
        let missing = (would.min(hours) - s.worked).max(0.0);
        s.lacks = b.lacks;
        if let Some(l) = b.lacks { s.why = why(ctx, town, g, b, l); }
        s.stuff = if b.lacks.is_some() { missing.max((hours - s.worked).max(0.0) * b.held_up as f64) } else { 0.0 };
        s.buyers = (hours - s.worked - s.stuff).max(0.0);
        out.push(s);
    }
    if left > 0.5 { out.push(seat(None, left)); }
}

fn why(ctx: &Ctx, town: &Town, g: &Group, b: &crate::making::Bench, lacks: GoodId) -> Lacks {
    let line = &ctx.look.board.wares[(town.id, ctx.look.facts.ware(facts::Ware::Good(lacks)))];
    let price = crate::shelf::costs_here(ctx, town.id, lacks);
    let (Some(price), true) = (price, line.offered.is_some()) else { return Lacks::NotSold };
    // What a week of its seats would take of it, and what is in the purse for all stuff.
    let per = b.needs.iter().find(|n| n.0 == lacks).map_or(0.0, |n| n.1);
    let week = b.seats * ctx.given(&FIRST_LOT) / b.run_hours.max(1e-9) * per * price;
    let coin = g.purse.map_or(0.0, |p| ctx.look.books.coin(p).to_f64());
    let free = (coin - g.bound as f64).max(0.0);
    let spends = free.min(g.turns as f64) + (free - free.min(g.turns as f64)) * 0.5;
    if spends < week && !(g.trust.a_month.is_some() && g.trust.slate > 0) { return Lacks::NoCoin; }
    if spends < week && line.sold.is_some() { return Lacks::NoCoin; }
    if b.pays(ctx, town) < rest(town.times.rest, g) { return Lacks::TooDear; }
    Lacks::Outbid
}

pub(crate) fn open(ctx: &Ctx, town: &Town, out: &mut Vec<OpenBench>) {
    let recipes = &ctx.look.facts.recipes;
    for c in &town.crafts {
        let mut o = OpenBench { town: town.id, recipe: c.recipe, good: recipes[c.recipe].main(), an_hour: c.an_hour, wanted: c.wanted, offered: c.offered, in_vain: c.in_vain, masters_idle: 0.0, idle: 0.0, would: 0.0, slow: 0.0 };
        for g in &town.groups {
            let idle = g.idle();
            if idle <= 0.0 { continue; }
            o.idle += idle;
            if c.trade.is_some() && g.kind.trade == c.trade { o.masters_idle += idle; }
            let Some(slow) = slow(ctx, g, c) else { continue };
            o.slow += slow * idle;
            let now = g.benches.iter().map(|b| b.brings()).sum::<f64>() / spare_hours(g).max(1.0);
            if c.an_hour / slow > f64::max(now, rest(town.times.rest, g)) { o.would += idle; }
        }
        o.slow /= o.idle.max(1e-9);
        out.push(o);
    }
}

/// Hours of these hands for one of practised ones.
fn slow(ctx: &Ctx, g: &Group, c: &Craft) -> Option<f64> { Some(hours_of(ctx, g, c.recipe)? / ctx.look.facts.recipes[c.recipe].hours.iter().map(|h| h.hours).sum::<f64>()) }
