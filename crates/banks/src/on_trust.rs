//! When goods that were had on trust are not paid for.
//!
//! Whoever sold them waits two months beyond the day. Then he goes to the house of the town where papers are written, the bank or the
//! attorney, and that sits down with the debtor's books as it does for a loan (`fail`). One question for all who wait for
//! him, and one answer:
//!
//! * **He has the coin by now,** in whatever purse of his. Then he pays.
//! * **He has more than he owes,** and only no coin. He is given three months more, once, and everybody has heard of it. If he cannot pay then
//!   either, what all his things would bring if they had to go now is shared out like that of one who has less.
//! * **He has less.** Then what there is goes round by one share, his hands and his landlord first. Each who had let him have
//!   goods loses the rest (`Call::NotPaid`), is owed it by those who owned the house, by the old law, and may not be able to pay
//!   himself when his own day comes. Who was taken along by whom is remembered here for some time, and told.
//!
//! A promise that was passed on goes back first to whoever is good for it (`BookAct::GoesBack`), so the loss lands on him who
//! once sold the goods, and not on a bank that never saw them, for as long as he is there.

use crate::memory::Hurt;
use crate::worth;
use base::*;
use board::{Call, Done, Door, Look};
use books::Terms;
use std::collections::BTreeMap;
use std::collections::btree_map::Entry;

/// How often it has been asked for in vain, the first time on its day and then a month apart, before anybody goes to law.
pub(crate) const IN_VAIN: u16 = 3;
/// Days that somebody is given who has more than he owes; and for what is left of a debt once it has been shared out.
pub(crate) const GIVEN_TIME: i32 = 91;
/// Years for which it is remembered who took whom along.
const REMEMBERED: f64 = 2.0;

/// The town in whose house it is judged what somebody of this one owes: its own, or if it has given up its market the nearest that has a
/// house. Seven of the sixteen largest debts that stood unpaid in a country of 1799 were of merchants of one town that was given up in 1769, each asked
/// for 122 times. Dead houses owed one another for thirty years, and the living counted such claims as worth.
pub(crate) fn judged_in(look: &Look, town: TownId) -> TownId {
    let towns = &look.board.towns;
    let Some(of_old) = towns.get(town).filter(|t| t.gone.is_some()) else { return town };
    let houses = look.board.banks.iter().filter(|(_, b)| b.gone.is_none() && b.door != Door::Shut && towns.get(b.town).is_some_and(|t| t.gone.is_none()));
    houses.map(|(_, b)| (towns[b.town].middle.far(of_old.middle), b.town)).min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1))).map_or(town, |h| h.1)
}

/// Those who have been waited for in vain, by the town in which they were to pay, each once.
pub(crate) fn late(look: &Look) -> Vec<(TownId, DealId)> {
    let mut late = Vec::new();
    for (who, name) in look.books.names() {
        if name.failed_on.is_none_or(|d| look.day - d > 70) { continue; }
        let one = look.books.owes(who).into_iter().find(|id| {
            let d = look.books.deal(*id);
            matches!(d.terms, Terms::Trust { .. }) && d.behind.is_some() && d.missed >= IN_VAIN
        });
        if let Some(id) = one { late.push((judged_in(look, look.books.purse(look.books.deal(id).from_purse).home), id)); }
    }
    late.sort_unstable();
    late
}

/// Is this the house of its town that sees to such things? One that has shut its doors does not.
pub(crate) fn on_duty(look: &Look, me: BankId, town: TownId) -> bool {
    look.board.banks.iter().find(|(_, b)| b.town == town && b.gone.is_none() && b.door != Door::Shut).is_some_and(|b| b.0 == me)
}

/// Whoever is good for a promise when it is not paid: the last who passed it on and is still there; or, where there is nobody, whoever
/// has it.
pub(crate) fn stands_for(look: &Look, id: DealId) -> (Party, PurseId) {
    let d = look.books.deal(id);
    let Terms::Trust { backs, .. } = &d.terms else { return (d.to, d.to_purse) };
    let home = look.books.purse(d.to_purse).home;
    backs
        .iter()
        .rev()
        .filter(|b| **b != d.to)
        .find_map(|b| Some((*b, look.books.purse_at(*b, home).or_else(|| look.books.purses_of(*b).first().copied())?)))
        .unwrap_or((d.to, d.to_purse))
}

/// Of those who failed it in the last years, the one that cost somebody most, if it was a good part of what is now lacking and no trifle
/// beside all he owes.
pub(crate) fn taken_along<'h>(hurt: &'h [Hurt], who: Party, lacking: f64, owes: f64) -> Option<&'h Hurt> {
    hurt.iter().filter(|h| h.who == who && h.coin.to_f64() > (lacking / 4.0).max(owes / 20.0)).max_by_key(|h| (h.coin, std::cmp::Reverse(h.by)))
}

/// Who lost what by whom today. What is long ago is forgotten on the same evening.
pub(crate) fn remember(hurt: &mut Vec<Hurt>, look: &Look, done: &Done) {
    let mut lost = done.calls.iter().filter_map(|c| if let Call::NotPaid { who, to, lost, lent: None } = c { Some((worth::head(look, *to), worth::head(look, *who), *lost)) } else { None }).peekable();
    if lost.peek().is_none() { return; }
    hurt.retain(|h| look.day.years_since(h.day) < REMEMBERED);
    let mut at: BTreeMap<(Party, Party), usize> = hurt.iter().enumerate().map(|(n, h)| ((h.who, h.by), n)).collect();
    for (who, by, coin) in lost {
        match at.entry((who, by)) {
            Entry::Occupied(n) => { let h = &mut hurt[*n.get()]; (h.coin, h.day) = (h.coin + coin, look.day); }
            Entry::Vacant(n) => { n.insert(hurt.len()); hurt.push(Hurt { who, by, coin, day: look.day }); }
        }
    }
}
