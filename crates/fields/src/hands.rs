//! Hands who are paid in corn.
//!
//! A farm with full ricks and an empty purse is a common thing: nobody buys corn who has no wage,
//! and nobody has a wage because the farm has no coin. In 1750 it paid in kind. A farm servant had
//! his board, a thresher a sheaf in so many, a reaper his dinner and a sack to take home. So
//! whoever hires here counts what lies in the barn beyond the beasts' feed and the seed among what he can pay
//! with. The bargain is struck in pounds, like every other. As large a part of the wage as there is
//! no coin for is then written down in corn, at the price of the day of each week, and carried to
//! the family's own store.

use crate::given::*;
use crate::lay::Lay;
use crate::town::*;
use base::*;
use board::{Look, TradeDone, Tray};
use books::{BookAct, Why};
use cost::roll::Place;

/// Corn that people can eat, the cheapest first: its place, and what a measure is worth. What the
/// beasts and teams need is left out, and so is the seed: nobody pays this week's wages with next year's field.
fn corn(look: &Look, lay: &Lay, tf: &TownFarm) -> Vec<(GoodId, f64, f64)> {
    let Some(store) = tf.store else { return Vec::new() };
    let food = cost::eaten_at_home(look.facts);
    let mut list: Vec<(GoodId, f64, f64, f64)> = lay
        .corn
        .iter()
        .filter_map(|(k, _)| {
            let good = lay.goods[*k as usize];
            let (price, feeds) = (tf.price(*k), food[good.index()]);
            let there = look.books.has(store, good).to_f64() - tf.hold[*k as usize] as f64 - crate::seed::in_barn(lay, tf, *k) as f64;
            (price > 0.0 && feeds > 0.0 && there > 0.0).then_some((good, there, price, price / feeds))
        })
        .collect();
    list.sort_by(|a, b| a.3.total_cmp(&b.3).then(a.0.cmp(&b.0)));
    list.into_iter().map(|(g, there, price, _)| (g, there, price)).collect()
}

/// Pounds of wages that could still be promised out of the barn, beside what is promised already.
pub fn corn_for_wages(look: &Look, lay: &Lay, tf: &TownFarm) -> f64 {
    let there = corn(look, lay, tf).iter().map(|c| c.1 * c.2).sum::<f64>() * look.given(&CORN_IN_WAGES);
    // For as many hours as stand in the books today.
    let goes: f64 = tf.in_corn.iter().filter_map(|p| Some(Place::in_books(look.books, p.deal)?.hours * p.in_kind)).sum();
    (there - goes * look.given(&PAID_AHEAD_DAYS)).max(0.0)
}

/// Somebody was hired today. As much of the wage as the purse will not have by the next weeks is
/// promised in corn.
pub fn hired(look: &Look, town: TownId, tf: &mut TownFarm, trade: &TradeDone, out: &mut Tray) {
    let (Some(mut new), Some(purse)) = (Place::of(look, trade), tf.purse) else { return };
    // What all of them cost in the weeks for which a farm looks ahead.
    let whole = (tf.hands as f64 * tf.wage as f64).max(new.hours * new.wage) * look.given(&PAID_AHEAD_DAYS);
    let coin = look.books.can_pay(purse).to_f64();
    let part = (1.0 - coin / whole.max(1e-9)).min(look.given(&MOST_IN_CORN));
    if part <= 0.05 { return; }
    new.in_kind = new.wage * part;
    out.book(Party::Farms(town), TAG_DEAL, BookAct::Alter { deal: new.deal, terms: new.terms(), until: new.until });
    // Everybody is told of it on the board, where it has seven figures.
    new.in_kind = new.in_kind as f32 as f64;
    tf.in_corn.comes(new);
}

/// Once a week everybody who has a part of his wage in corn carries it home. When the barn has no
/// more for him he has the rest in coin, and from then on the whole of his wage: what is not paid of
/// that is owed to him in the books, and after some weeks without it he goes.
pub fn pays(look: &Look, lay: &Lay, town: TownId, tf: &mut TownFarm, out: &mut Tray) {
    let who = Party::Farms(town);
    tf.in_corn.still_here(look.books, who, |_| true);
    if tf.in_corn.is_empty() { return; }
    let Some(store) = tf.store else { return };
    let mut barn = corn(look, lay, tf);
    barn.reverse();
    for p in tf.in_corn.iter_mut() {
        let d = look.books.deal(p.deal);
        let Some(home) = look.books.store_at(d.to, town) else { continue };
        let mut owed = p.hours * p.in_kind * books::WORKING_DAYS as f64;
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
        p.in_kind = 0.0;
        out.book(who, TAG_DEAL, BookAct::Alter { deal: p.deal, terms: p.terms(), until: p.until });
    }
    tf.in_corn.retain(|p| p.in_kind > 0.0);
}
