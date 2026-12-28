//! Why hands sit idle: what becomes of the hours that families mean to give to their benches, and who could take up what is asked for in
//! vain. For every command that asks after hands; how each bench stands is told by those who sit there (`World::benches`).

use base::*;
use board::LivesOn;
use facts::Ware;
use std::collections::BTreeMap;
use world::{AtBench, World};

/// Why stuff that a bench waits for has not come to it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, serde::Serialize)]
pub(crate) enum Lacks {
    /// Nobody has offered any here for a month; there is some, and the bench has not the coin for a week of it nor
    /// anybody's trust; it is dearer than the finished thing can bear; or others were quicker.
    #[default]
    NotSold,
    NoCoin,
    TooDear,
    Outbid,
}

/// Hours a week of one group at one bench: those that are meant for it, and what becomes of them.
#[derive(Clone, Copy, Debug, serde::Serialize)]
pub(crate) struct Seat {
    pub town: TownId,
    pub group: GroupId,
    pub lives: LivesOn,
    pub trade: Option<TradeId>,
    /// None: hours that are left over and meant for no bench.
    pub makes: Option<GoodId>,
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

pub(crate) fn seats(world: &World) -> Vec<Seat> {
    let (benches, spare) = world.benches();
    let mut at = benches.iter().peekable();
    let mut out = Vec::with_capacity(benches.len() + spare.len());
    for s in &spare {
        let g = &world.board().groups[s.group];
        let seat = Seat { town: s.town, group: s.group, lives: g.lives_on, trade: g.trade, makes: None, recipe: None, meant: s.hours, worked: 0.0, rests: 0.0, buyers: 0.0, stuff: 0.0, lacks: None, why: Lacks::NotSold, pays: 0.0, brought: 0.0, rest: s.rest };
        let mut left = s.hours;
        while let Some(b) = at.next_if(|b| b.group == s.group) {
            left -= b.meant;
            let hours = b.meant * b.evenings;
            let worked = b.worked.min(hours);
            let missing = (b.would.min(hours) - worked).max(0.0);
            let stuff = if b.lacks.is_some() { missing.max((hours - worked).max(0.0) * b.held_up) } else { 0.0 };
            out.push(Seat {
                makes: Some(b.makes), recipe: Some(b.recipe), meant: b.meant, worked, rests: b.meant - hours, stuff, buyers: (hours - worked - stuff).max(0.0),
                lacks: b.lacks, why: b.lacks.map_or(Lacks::NotSold, |l| why(world, b, l, s.rest)), pays: b.pays, brought: if b.worked > 0.5 { b.brings / b.worked } else { 0.0 }, ..seat
            });
        }
        if left > 0.5 { out.push(Seat { meant: left, ..seat }); }
    }
    out
}

fn why(world: &World, b: &AtBench, lacks: GoodId, rest: f64) -> Lacks {
    let line = &world.board().wares[(b.town, world.facts().ware(Ware::Good(lacks)))];
    let Some(week) = b.stuff.filter(|_| line.offered.is_some()) else { return Lacks::NotSold };
    if b.spends < week && (!b.trusted || line.sold.is_some()) { return Lacks::NoCoin; }
    if b.pays < rest { Lacks::TooDear } else { Lacks::Outbid }
}

/// Hours a week at the benches of all towns by what they make: meant, worked, held up, and for want of what.
pub(crate) fn waiting(world: &World) -> impl Iterator<Item = (TownId, GroupId, GoodId, [f64; 3], Option<GoodId>)> {
    world.benches().0.into_iter().map(|b| (b.town, b.group, b.makes, [b.meant, b.worked.min(b.meant), (b.meant - b.worked).max(0.0) * b.held_up], b.lacks))
}

/// Something that hands could make in a town and that is asked for there, beside who could do it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct OpenBench {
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

pub(crate) fn open_benches(world: &World) -> Vec<OpenBench> {
    let (benches, spare) = world.benches();
    let mut brings: BTreeMap<GroupId, f64> = BTreeMap::new();
    for b in &benches { *brings.entry(b.group).or_default() += b.brings; }
    // Of each group with hours to spare: those hours, and what an hour has to bring that it does something else.
    struct Idle { town: TownId, trade: Option<TradeId>, hours: f64, asks: f64 }
    let idle: BTreeMap<GroupId, Idle> = spare.iter().filter_map(|s| {
        let hours = world.thinks(Party::Group(s.group)).into_iter().find(|t| t.0 == "own.idle")?.1;
        (hours > 0.0).then(|| (s.group, Idle { town: s.town, trade: world.board().groups[s.group].trade, hours, asks: s.rest.max(brings.get(&s.group).copied().unwrap_or(0.0) / s.hours.max(1.0)) }))
    }).collect();
    world.for_hands().into_iter().map(|c| {
        let here = || idle.values().filter(|i| i.town == c.town);
        let all: f64 = here().map(|i| i.hours).sum();
        let slow: Vec<(&Idle, f64)> = c.slow.iter().filter_map(|(g, slow)| Some((idle.get(g)?, *slow))).collect();
        OpenBench {
            town: c.town, recipe: c.recipe, good: world.facts().recipes[c.recipe].main(), an_hour: c.an_hour, wanted: c.wanted, offered: c.offered, in_vain: c.in_vain,
            masters_idle: here().filter(|i| c.trade.is_some() && i.trade == c.trade).map(|i| i.hours).sum(), idle: all,
            would: slow.iter().filter(|(i, slow)| c.an_hour / slow > i.asks).map(|(i, _)| i.hours).sum(), slow: slow.iter().map(|(i, slow)| slow * i.hours).sum::<f64>() / all.max(1e-9),
        }
    }).collect()
}
