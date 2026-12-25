//! How much a works keeps of what it works up, and how much coin.
//!
//! It asks as everybody does ([`judging::keeps`]): how often does it run short, for how long, what does a week
//! without it cost, and what does it cost to have it lying? The first two it has lived through at its own
//! stall ([`judging::Short`], one for each shelf and one for the purse), and it fades over the years
//! ([`judging::REMEMBERS`]). Before it has seen much it goes by what the market of its town has lacked, and those of the towns of which
//! it hears ([`board::Board::reckons_in_trade`]). The third
//! is what the runs that stand still would have added to the stuff in them, wages and all, beside what the
//! thing itself costs. So thread lies there for months and leather for some weeks. Coin
//! stands on the same list: a week without it stops everything.
//!
//! What nobody can wait for without a works standing still is bought at any price that a run bears
//! ([`crate::market_day`]). This is about the rest: that is bought when it is cheap, and at a dear
//! price only as the shelf runs low.

use crate::memory::*;
// Also a line on the ground, in `base`. Here it is a plant.
use crate::memory::Line;
use crate::sums::*;
use base::*;
use board::{Block, Fact, Look, Thing, Value};
use judging::{Costs, Lacks, Need, Of, REMEMBERS, divides, keeps_at};

/// How a works thinks of one thing that it keeps.
pub struct Stands { pub lacks: Lacks, pub hurt: f64, pub costs: Costs, by_plan: f64 }

impl Stands {
    /// Weeks' use that it would have beyond the next market at a price so many times the usual.
    pub fn weeks(&self, price: f64) -> f64 { keeps_at(&self.lacks, self.hurt, self.costs, price) * self.by_plan }
}

/// Pounds that a run adds to what goes into it, in usual times: what is left for the owner, and the wages. A mill pays
/// those to hands who sit there. A small shop pays by the piece, but its master is one of the hands, and the
/// others look for something else on Monday. A plant that does not even bring in its wages is not missed for all of them.
fn lost(w: &Workplace, l: &Line, look: &Look) -> f64 { (brings(l, w, look) - l.sum.gross + l.sum.wages).max(0.0) }

/// What a week's use of something is worth to it in a week in which there is none, beside what that usually costs.
fn hurts(w: &Workplace, lost: &[f64], good: GoodId, look: &Look) -> f64 {
    let (mut stops, mut costs) = (0.0, 0.0);
    for (l, lost) in w.lines.iter().zip(lost).filter(|(l, _)| l.cold.is_none()) {
        let amount = of(&l.sum.takes, good);
        if amount <= 0.0 { continue; }
        costs += l.wished * amount * of(&l.sum.at, good);
        // Old tools are mended once more, and nothing stops for them.
        if !needed(look, l.recipe, good) { continue; }
        let mut each = *lost;
        if only_drives(look, l.recipe, good) {
            // Hands go to the crank.
            let hour = l.sum.wages / l.sum.hands.iter().map(|h| h.1).sum::<f64>().max(1e-9);
            each = each.min((by_hand(look, w.town, l, good, 1.0) * hour - amount * of(&l.sum.at, good)).max(0.0));
        }
        stops += l.wished * each;
    }
    if costs > 0.0 { 1.0 + stops / costs } else { 1.0 }
}

/// How it thinks of one thing. Of what spoils within days nobody keeps any for that.
pub fn stands(w: &Workplace, s: usize, usual: f64, look: &Look) -> Stands {
    let shelf = &w.shelves[s];
    Stands {
        lacks: look.board.reckons_in_trade(look.givens, w.town, Of::Good(shelf.good), &shelf.short),
        hurt: shelf.hurt,
        costs: Costs { waits: w.mind.patience.max(0.0) + w.tight, wastes: cost::wastes(look, w.town, shelf.good, usual) },
        by_plan: w.by_plan,
    }
}

/// What a week without coin is worth to it, beside what it lays out in one: all of it stands still.
fn all_stops(w: &Workplace, lost: &[f64], outlay: f64) -> f64 {
    let stops: f64 = w.lines.iter().zip(lost).filter(|(l, _)| l.cold.is_none()).map(|(l, lost)| l.wished * lost).sum();
    1.0 + stops / outlay.max(1e-9)
}

/// Thinks over all of it, when its plants or its sums have changed: what a week without each thing would cost, how
/// many weeks of its outlay stay in the purse, and what a pound more would save it, if it has not enough for all.
/// The week that comes is paid for and worked up whatever happens, so its coin and its stuff are there beside that.
pub fn reckon(w: &mut Workplace, look: &Look) {
    // Where the next cart is told of the day before it is needed, less lies there for the same luck.
    w.by_plan = look.board.effects.times(Some(w.town), "stores.weeks", None);
    let loses: Vec<f64> = w.lines.iter().map(|l| if l.cold.is_none() { lost(w, l, look) } else { 0.0 }).collect();
    for s in 0..w.shelves.len() { w.shelves[s].hurt = hurts(w, &loses, w.shelves[s].good, look); }
    let outlay = w.outlay().max(w.wages());
    if outlay <= 0.0 { (w.tight, w.purse_weeks) = (0.0, 0.0); return; }
    // Without coin all of it stands still. What is to be had for coin is not dearer for that.
    let mut needs = vec![Need { lacks: look.board.reckons_in_trade(look.givens, w.town, Of::Coin, &w.broke), hurt: all_stops(w, &loses, outlay), wastes: 0.0, a_week: outlay }];
    let mut lies = 0.0;
    for (n, s) in w.shelves.iter().enumerate() {
        let need = s.need - w.makes_a_week(s.good, look.facts);
        if need <= 0.0 || s.usual <= 0.0 || quick(&look.facts.goods[s.good]) { continue; }
        let how = stands(w, n, s.usual, look);
        needs.push(Need { lacks: how.lacks, hurt: how.hurt, wastes: how.costs.wastes, a_week: need * s.usual });
        lies += (w.store.map_or(0.0, |store| look.books.has(store, s.good).to_f64()) - need).max(0.0) * s.usual;
    }
    let (tight, coin) = divides(look.givens, &needs, w.mind.patience.max(0.0), w.spare(look) - outlay, lies);
    (w.tight, w.purse_weeks) = (tight, 1.0 + coin / outlay);
}

/// After the market of something it needs: did the town have it for whoever came with his usual coin, and at what price?
pub fn lived(w: &mut Workplace, s: usize, look: &Look) {
    let shelf = &w.shelves[s];
    if shelf.need <= 0.0 { return; }
    let line = ware_line(look.board, w.town, shelf.ware);
    let usual = line.long.or(line.slow).map_or(shelf.usual, Price::to_f64);
    let (had, dear) = cost::runs_short(&line, usual);
    let years = look.given(&REMEMBERS);
    w.shelves[s].short.week(look.givens, look.day, years, had, dear);
}

/// Once a week: is there coin for what it means to do?
pub fn paid_for(w: &mut Workplace, look: &Look) {
    let outlay = w.outlay().max(w.wages());
    if outlay <= 0.0 || w.purse.is_none() { return; }
    let had = w.spare(look) / outlay;
    let first = w.broke == Default::default();
    w.broke.week(look.givens, look.day, look.given(&REMEMBERS), had, 1.0);
    // It had no purse when it was laid out, and thought over what it keeps before there was any coin.
    if first { reckon(w, look); }
}

/// What it keeps of everything, for `iso-run stores` ([`Lacks::told`]).
pub fn thinks(w: &Workplace, look: &Look) -> Vec<(String, f64)> {
    let outlay = w.outlay().max(w.wages());
    let mut out = vec![("keeps.tight".to_string(), w.tight)];
    if outlay <= 0.0 || !w.stands() { return out; }
    let waits = Costs { waits: w.mind.patience.max(0.0) + w.tight, wastes: 0.0 };
    let coin = look.board.reckons_in_trade(look.givens, w.town, Of::Coin, &w.broke);
    let loses: Vec<f64> = w.lines.iter().map(|l| if l.cold.is_none() { lost(w, l, look) } else { 0.0 }).collect();
    out.extend(coin.told("keeps.purse.coin", outlay, w.spare(look) / outlay, w.purse_weeks, all_stops(w, &loses, outlay), waits));
    for (n, s) in w.shelves.iter().enumerate() {
        let need = s.need - w.makes_a_week(s.good, look.facts);
        if need <= 0.0 || s.usual <= 0.0 || fleeting(&look.facts.goods[s.good]) { continue; }
        let how = stands(w, n, s.usual, look);
        let lies = w.store.map_or(0.0, |store| look.books.has(store, s.good).to_f64());
        let now = ware_line(look.board, w.town, s.ware).price.map_or(s.usual, Price::to_f64);
        let would = if quick(&look.facts.goods[s.good]) { 0.0 } else { how.weeks(now / s.usual) };
        out.extend(how.lacks.told(&format!("keeps.works.{}", look.facts.goods[s.good].name), need * s.usual, lies / need, would, how.hurt, how.costs));
    }
    out
}

/// What a card says of it, each in a sentence: the few things without which it would lose most, and its coin.
pub fn card(w: &Workplace, look: &Look) -> Vec<Block> {
    if w.outlay().max(w.wages()) <= 0.0 || !w.stands() { return Vec::new(); }
    let weeks_of = |x: f64| Arg::Number(x.round(), Unit::Weeks);
    let mut told: Vec<(f64, GoodId, Said)> = Vec::new();
    for (n, s) in w.shelves.iter().enumerate() {
        let need = s.need - w.makes_a_week(s.good, look.facts);
        if need <= 0.0 || s.usual <= 0.0 || quick(&look.facts.goods[s.good]) { continue; }
        let weeks = stands(w, n, s.usual, look).weeks(1.0);
        if weeks < 1.0 { continue; }
        let said = match (s.short.since(), look.board.whose_fear(w.town, None, Of::Good(s.good), &Lacks::of_anything(look.givens))) {
            (Some(day), _) => Said::new("works.keeps.since").with(weeks_of(weeks)).with(Arg::Year(day.year())),
            (None, Some((from, day))) if from == w.town => Said::new("works.keeps.told_here").with(weeks_of(weeks)).with(Arg::Year(day.year())),
            (None, Some((from, day))) => Said::new("works.keeps.told").with(weeks_of(weeks)).with(Arg::Town(from)).with(Arg::Year(day.year())),
            (None, None) => Said::new("works.keeps.heard").with(weeks_of(weeks)),
        };
        told.push(((s.hurt - 1.0) * need * s.usual, s.good, said));
    }
    told.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    told.truncate(TOLD);
    let mut card = Vec::new();
    if !told.is_empty() { card.push(Block::Links { term: Word::new("works.keeps"), to: told.into_iter().map(|(_, good, said)| (Thing::Good(good), Some(said))).collect() }); }
    if w.purse_weeks >= 1.0 {
        let said = match w.broke.since() {
            Some(day) => Said::new("works.keeps.coin_since").with(weeks_of(w.purse_weeks)).with(Arg::Year(day.year())),
            None => Said::new("works.keeps.coin").with(weeks_of(w.purse_weeks)),
        };
        card.push(Block::Fact(Fact { term: Word::new("works.keeps_coin"), value: Value::Said(said), parts: Vec::new(), measure: None }));
    }
    card
}
/// So many of the things that it keeps a card names, beside its coin.
const TOLD: usize = 3;
