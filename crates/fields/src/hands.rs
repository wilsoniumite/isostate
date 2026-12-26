//! Hands who are paid in corn.
//!
//! A farm with full ricks and an empty purse is a common thing: nobody buys corn who has no wage,
//! and nobody has a wage because the farm has no coin. In 1750 it paid in kind. A farm servant had
//! his board, a thresher a sheaf in so many, a reaper his dinner and a sack to take home. So
//! whoever hires here counts what lies in the barn beyond the beasts' feed among what he can pay
//! with. The bargain is struck in pounds, like every other. As large a part of the wage as there is
//! no coin for is then written down in corn, at the price of the day of each week, and carried to
//! the family's own store.

use crate::given::*;
use crate::lay::Lay;
use crate::town::*;
use base::*;
use board::{Look, TradeDone, Tray};
use books::{BookAct, Terms, Why};

/// Corn that people can eat, the cheapest first: its place, and what a measure is worth. What the
/// beasts and teams need is left out.
fn corn(look: &Look, lay: &Lay, tf: &TownFarm) -> Vec<(GoodId, f64, f64)> {
    let Some(store) = tf.store else { return Vec::new() };
    let food = cost::eaten_at_home(look.facts);
    let mut list: Vec<(GoodId, f64, f64, f64)> = lay
        .corn
        .iter()
        .filter_map(|(k, _)| {
            let good = lay.goods[*k as usize];
            let (price, feeds) = (tf.price(*k), food[good.index()]);
            let there = look.books.has(store, good).to_f64() - tf.hold[*k as usize] as f64;
            (price > 0.0 && feeds > 0.0 && there > 0.0).then_some((good, there, price, price / feeds))
        })
        .collect();
    list.sort_by(|a, b| a.3.total_cmp(&b.3).then(a.0.cmp(&b.0)));
    list.into_iter().map(|(g, there, price, _)| (g, there, price)).collect()
}

/// Pounds of wages that could still be promised out of the barn, beside what is promised already.
pub fn corn_for_wages(look: &Look, lay: &Lay, tf: &TownFarm) -> f64 {
    let there = corn(look, lay, tf).iter().map(|c| c.1 * c.2).sum::<f64>() * look.given(&CORN_IN_WAGES);
    let goes: f64 = tf.board.iter().filter_map(|(id, corn)| match look.books.get_deal(*id)?.terms {
        Terms::Job { hours_a_day, .. } => Some(hours_a_day.to_f64() * *corn as f64),
        _ => None,
    }).sum();
    (there - goes * look.given(&PAID_AHEAD_DAYS)).max(0.0)
}

/// Somebody was hired today. As much of the wage as the purse will not have by the next weeks is
/// promised in corn.
pub fn hired(look: &Look, town: TownId, tf: &mut TownFarm, trade: &TradeDone, out: &mut Tray) {
    let (Some(deal), Some(purse)) = (trade.deal, tf.purse) else { return };
    let Some(Terms::Job { trade: kind, hours_a_day, wage }) = look.books.get_deal(deal).map(|d| d.terms.clone()) else { return };
    // What all of them cost in the weeks for which a farm looks ahead.
    let whole = (tf.hands as f64 * tf.wage as f64).max(trade.amount.to_f64() * wage.to_f64()) * look.given(&PAID_AHEAD_DAYS);
    let coin = look.books.can_pay(purse).to_f64();
    let part = (1.0 - coin / whole.max(1e-9)).min(look.given(&MOST_IN_CORN));
    if part <= 0.05 { return; }
    let corn = wage.to_f64() * part;
    let terms = Terms::Job { trade: kind, hours_a_day, wage: Price::from_f64(wage.to_f64() - corn) };
    out.book(Party::Farms(town), TAG_DEAL, BookAct::Alter { deal, terms, until: look.books.deal(deal).until });
    tf.board.push((deal, corn as f32));
}

/// Once a week everybody who has a part of his wage in corn carries it home. When the barn has no
/// more for him he has the rest in coin, and from then on the whole of his wage: what is not paid of
/// that is owed to him in the books, and after some weeks without it he goes.
pub fn pays(look: &Look, lay: &Lay, town: TownId, tf: &mut TownFarm, out: &mut Tray) {
    let who = Party::Farms(town);
    tf.board.retain(|(id, _)| look.books.get_deal(*id).is_some_and(|d| d.from == who && d.ended.is_none() && matches!(d.terms, Terms::Job { hours_a_day, .. } if hours_a_day.is_some())));
    if tf.board.is_empty() { return; }
    let Some(store) = tf.store else { return };
    let mut barn = corn(look, lay, tf);
    barn.reverse();
    let mut over: Vec<DealId> = Vec::new();
    for (id, corn) in &tf.board {
        let d = look.books.deal(*id);
        let Terms::Job { trade, hours_a_day, wage } = d.terms else { continue };
        let Some(home) = look.books.store_at(d.to, town) else { continue };
        let mut owed = hours_a_day.to_f64() * *corn as f64 * books::WORKING_DAYS as f64;
        while owed > 0.0 && let Some((good, there, price)) = barn.last_mut() {
            let n = (owed / *price).min(*there);
            owed -= n * *price;
            *there -= n;
            let much = Amount::from_f64(n);
            if much.is_some() { out.book(who, TAG_PAY, BookAct::Move { from: store, to: home, good: *good, most: much, why: Why::Wages }); }
            if *there <= 1e-6 { barn.pop(); } else { break; }
        }
        let lacks = Coin::from_f64(owed);
        if lacks.is_none() { continue; }
        out.book(who, TAG_PAY, BookAct::Pay { from: d.from_purse, to: d.to_purse, most: lacks, why: Why::Wages });
        let terms = Terms::Job { trade, hours_a_day, wage: Price::from_f64(wage.to_f64() + *corn as f64) };
        out.book(who, TAG_DEAL, BookAct::Alter { deal: *id, terms, until: d.until });
        over.push(*id);
    }
    tf.board.retain(|b| !over.contains(&b.0));
}
