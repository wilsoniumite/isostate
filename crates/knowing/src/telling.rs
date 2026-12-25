//! What people tell of what they have been through, and what is heard of it (design page 22, "Fear and hope").
//!
//! Each town has a day of its own in the week for it. Its homes say on the board what they ran short of and what they
//! lost (`LivingLine::lived`), its works, banks and firms say so on their lines, and whoever sells on trust has it in the
//! books. What stuff the market lacked is known to everybody who trades there, whether or not anybody works it up yet, and
//! is kept here ([`Knowing::lacked`]). All of it together is what the town tells ([`board::Telling`]), and it stands for as
//! long as somebody somewhere may still be told of it. Then the town listens: to its own people, and to those of the towns
//! of which it hears, as things stood there when the news left ([`board::Board::hears_today`]).
//!
//! Told is what somebody lived through, and never what he was told: see [`judging::Told`].

use crate::Knowing;
use base::*;
use board::{Board, HasHeard, LIVINGS, LivesOn, Look, Telling};
use facts::Ware;
use judging::{Of, On, REMEMBERS, Short, Tells};

const WEEK: i32 = 7;

/// The towns whose day it is, and those that are new.
pub(crate) fn today(k: &mut Knowing, look: &Look) {
    k.tells.clear();
    let towns = look.board.towns.len();
    k.lacked.grow_to(towns, Vec::new());
    let new = |t: TownId| look.board.hearing.heard.get(t).is_none();
    let all: Vec<TownId> = look.board.towns_alive().filter(|(t, l)| look.turn(l.key, WEEK, "what people tell") || new(*t)).map(|t| t.0).collect();
    if all.is_empty() { return; }
    let sold = on_trust(look, &all);
    for (t, sold) in all.into_iter().zip(sold) {
        market(k, look, t);
        let telling = Telling { lives: homes_and_houses(look, t, sold), trade: trade(k, look, t) };
        k.tells.push((t, telling, look.board.hears_today(look.givens, t)));
    }
}

/// One more week at the market of a town: which goods were to be had, and at what price?
fn market(k: &mut Knowing, look: &Look, t: TownId) {
    if t.index() >= look.board.wares.rows() { return; }
    let years = look.given(&REMEMBERS);
    let list = &mut k.lacked[t];
    for (n, line) in look.board.wares.row(t).iter().enumerate() {
        let (Ware::Good(good), Some(usual)) = (look.facts.wares[WareId::new(n)], line.slow) else { continue };
        let (had, dear) = cost::runs_short(line, usual.to_f64());
        let of = Of::Good(good);
        let n = match list.binary_search_by_key(&of, |s| s.0) { Ok(n) => n, Err(n) => { list.insert(n, (of, Short::default())); n } };
        list[n].1.week(look.givens, look.day, years, had, dear);
    }
}

/// What those say who trade: which goods the market lacked, and how often a works here had no coin.
fn trade(k: &Knowing, look: &Look, t: TownId) -> judging::Told {
    let mut tells = Tells::default();
    for w in look.board.works.rows().iter().filter(|w| w.town == t && w.state != board::WorksState::Gone) { tells.short(Of::Coin, &w.broke, if w.broke.seen()[0] > 0.0 { w.how_many.max(1) as f64 } else { 0.0 }); }
    for (of, short) in &k.lacked[t] { tells.short(*of, short, 1.0); }
    tells.told()
}

/// What the homes say, by way of living; and those who live on business say as well what banks, firms and shops have lost.
fn homes_and_houses(look: &Look, t: TownId, sold: Vec<(judging::Risked, f64)>) -> [judging::Told; LIVINGS.len()] {
    let Some(line) = look.board.living.get(t) else { return Default::default() };
    let (givens, day, business) = (look.givens, look.day, LivesOn::Business as usize);
    let mut lives = line.lived.clone();
    let mut tells = Tells::beside(&lives[business], line.lives[business] as f64);
    for b in look.board.banks.rows().iter().filter(|b| b.town == t) {
        for (on, risked) in [On::Safe, On::Venture].into_iter().zip(b.lived) { tells.risked(givens, day, on, risked, b.put_in.to_f64()); }
    }
    for f in look.board.firms.rows().iter().filter(|f| f.home == t) { tells.risked(givens, day, On::Share, f.lived, f.had as f64); }
    for (risked, had) in sold { tells.risked(givens, day, On::Trust, risked, had); }
    lives[business] = tells.told();
    lives
}

/// What everybody in these towns has let others have on trust, and lost.
fn on_trust(look: &Look, towns: &[TownId]) -> Vec<Vec<(judging::Risked, f64)>> {
    let mut out = vec![Vec::new(); towns.len()];
    for (seller, line) in &look.board.trust {
        let Some(n) = towns.iter().position(|t| *t == line.town) else { continue };
        out[n].extend(cost::let_have(look, *seller));
    }
    out
}

/// At night all of it goes on the board, for whoever hears of it next.
pub(crate) fn post(k: &Knowing, day: Day, board: &mut Board) {
    let towns = board.towns.len();
    board.hearing.told.grow_to(towns, Default::default());
    board.hearing.heard.grow_to(towns, HasHeard::default());
    let until = day - (board.hearing.oldest().ceil() as i32 + WEEK);
    for (t, told, heard) in &k.tells {
        let stood = &mut board.hearing.told[*t];
        stood.write(day, told.clone());
        stood.forget_before(until);
        board.hearing.heard[*t] = heard.clone();
    }
}
