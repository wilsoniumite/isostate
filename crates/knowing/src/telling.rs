//! What people tell of what they have been through, and what is heard of it (design page 22, "Fear and hope").
//!
//! Each town has a day of its own in the week for it. Its homes say on the board what they ran short of and what they
//! lost (`LivingLine::lived`), its works, banks and firms say so on their lines, and firms say there too what their works brought beside what was promised
//! when they were founded; whoever sells on trust has it in the
//! books. What stuff the market lacked is known to everybody who trades there, whether or not anybody works it up yet, and
//! is kept here ([`Knowing::lacked`]). All of it together is what the town tells ([`board::Telling`]), and it stands for as
//! long as somebody somewhere may still be told of it. Then the town listens: to its own people, and to those of the towns
//! of which it hears, as things stood there when the news left ([`board::Board::hears_today`]).
//!
//! Told is what somebody lived through, and never what he was told: see [`judging::Told`].

use crate::Knowing;
use base::*;
use board::{BankLine, HasHeard, Hearing, LIVINGS, LivesOn, Look, Telling};
use facts::Ware;
use judging::{Of, On, REMEMBERS, Risked, Short, Tells, Told};
use rayon::prelude::*;

const WEEK: i32 = 7;

/// The towns whose day it is, and those that are new.
pub(crate) fn today(k: &mut Knowing, look: &Look) {
    k.tells.clear();
    let towns = look.board.towns.len();
    k.lacked.grow_to(towns, Vec::new());
    let new = |t: TownId| look.board.hearing.heard.get(t).is_none();
    let all: Vec<TownId> = look.board.towns_alive().filter(|(t, l)| look.turn(l.key, WEEK, "what people tell") || new(*t)).map(|t| t.0).collect();
    if all.is_empty() { return; }
    for t in &all { market(k, look, *t); }
    let houses = houses(look, &all);
    // Each town by itself: what it tells tonight nobody hears before tomorrow.
    let lacked = &k.lacked;
    let of_town = |(t, houses): (TownId, Houses)| {
        let lives = homes_and_houses(look, t, &houses);
        let mut trade = houses.purses;
        for (of, short) in &lacked[t] { trade.short(*of, short, 1.0); }
        let heads = look.board.living.get(t).map_or([0.0; LIVINGS.len()], |l| l.lives.map(f64::from));
        let everybody = heads.iter().sum::<f64>().max(1.0);
        let telling = Telling { all: Told::in_one(look.givens, look.day, &lives, &heads.map(|n| n / everybody)), lives, trade: trade.told() };
        (t, telling, look.board.hears_today(look.givens, t))
    };
    k.tells = all.into_par_iter().zip(houses).map(of_town).collect();
}

/// What the works, banks, firms and shops of a town have been through: how often a works had no coin; what each had out in which
/// way, what of that was lost, and what it was worth before; and the firms, for what came of what they began.
#[derive(Default)]
struct Houses { purses: Tells, lost: Vec<(On, Risked, f64)>, firms: Vec<FirmId> }

/// Of these towns, everybody gone through once. What a house has lost is told for some years after it has shut its doors. So is how often its purse was empty: a works that stands cold learns nothing new of that, and is heard less and less as it is forgotten. In
/// one where people live now nobody remembers it.
fn houses(look: &Look, towns: &[TownId]) -> Vec<Houses> {
    let mut slot = vec![None; look.board.towns.len()];
    for (n, t) in towns.iter().enumerate() { slot[t.index()] = Some(n); }
    let of = |t: TownId| slot.get(t.index()).copied().flatten();
    let mut out: Vec<Houses> = towns.iter().map(|_| Houses::default()).collect();
    for w in look.board.works.rows().iter().filter(|w| !matches!(w.state, board::WorksState::Gone | board::WorksState::Homes) && w.broke.seen()[0] > 0.0) {
        let Some(n) = of(w.town) else { continue };
        let (broke, left) = w.broke.on(look.day, look.given(&REMEMBERS));
        out[n].purses.short(Of::Coin, &broke, w.how_many.max(1) as f64 * left);
    }
    for b in look.board.banks.rows() {
        if let Some(n) = of(b.town) { out[n].lost.extend(BankLine::RISKS.into_iter().zip(b.lived).map(|(on, risked)| (on, risked, b.put_in.to_f64()))); }
    }
    for (id, f) in look.board.firms.iter() {
        if let Some(n) = of(f.home) {
            out[n].lost.push((On::Share, f.lived, f.had as f64));
            out[n].firms.push(id);
        }
    }
    for (seller, line) in &look.board.trust {
        if let Some(n) = of(line.town) { out[n].lost.extend(cost::let_have(look, *seller).map(|(risked, had)| (On::Trust, risked, had))); }
    }
    out
}

/// One more week at the market of a town: which goods were to be had, and at what price?
fn market(k: &mut Knowing, look: &Look, t: TownId) {
    if t.index() >= look.board.wares.rows() { return; }
    let years = look.given(&REMEMBERS);
    let list = &mut k.lacked[t];
    for (n, line) in look.board.wares.row(t).iter().enumerate() {
        let (Ware::Good(good), Some(usual)) = (look.facts.wares[WareId::new(n)], line.long.or(line.slow)) else { continue };
        // Of what nobody came for and nobody had to sell there is nothing to tell.
        if !line.sold.is_some() && !line.unmet.is_some() { continue; }
        let (had, dear) = cost::runs_short(line, usual.to_f64());
        let of = Of::Good(good);
        let n = match list.binary_search_by_key(&of, |s| s.0) { Ok(n) => n, Err(n) => { list.insert(n, (of, Short::default())); n } };
        list[n].1.week(look.givens, look.day, years, had, dear);
    }
}

/// What the homes say, by way of living; and those who live on business say as well what banks, firms and shops have lost, and what came of
/// the works that were founded.
fn homes_and_houses(look: &Look, t: TownId, houses: &Houses) -> [Told; LIVINGS.len()] {
    let Some(line) = look.board.living.get(t) else { return Default::default() };
    let (givens, day, business) = (look.givens, look.day, LivesOn::Business as usize);
    let mut lives = line.lived.clone();
    let mut tells = Tells::beside(&lives[business], line.lives[business] as f64);
    for (on, risked, had) in &houses.lost { tells.risked(givens, day, *on, *risked, *had); }
    // Of all firms, those too that never founded anything: they have as much of the talk as others, and nothing to say of it.
    for f in &houses.firms { let f = &look.board.firms[*f]; tells.began(givens, &f.came, f.had as f64); }
    lives[business] = tells.told();
    lives
}

/// At night all of it goes on the board, for whoever hears of it next.
pub(crate) fn post(k: &Knowing, day: Day, hearing: &mut Hearing, towns: usize) {
    hearing.told.grow_to(towns, Default::default());
    hearing.heard.grow_to(towns, HasHeard::default());
    let until = day - (hearing.oldest().ceil() as i32 + WEEK);
    for (t, told, heard) in &k.tells {
        let stood = &mut hearing.told[*t];
        stood.write(day, told.clone());
        stood.forget_before(until);
        hearing.heard[*t] = heard.clone();
    }
}
