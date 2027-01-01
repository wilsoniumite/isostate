//! Goods had on trust: taken home today, and paid for in some months.
//!
//! A tanner lets a shoemaker have hides and writes it in his book. That is a promise like others
//! ([`Terms::Trust`]): all of it falls due on one day, and it bears no interest, since whoever let him wait
//! asked for the wait in the price. Three things are kept here that no other promise needs.
//!
//! * **What is known of whom.** Whoever sells on trust looks at how somebody has paid before: himself
//!   ([`Known`]), and others as far as it is talked about ([`Name`]). Both are written down when a promise falls
//!   due and not when somebody asks, and old stories count for less every year.
//! * **It can be passed on** ([`BookAct::HandOn`](crate::BookAct::HandOn)), whole or a part of it: a merchant pays
//!   with it, a bank gives coin for it. Whoever passes it on puts his name on its back and is good for it.
//! * **It goes back the way it came.** If it is not paid a month after its day, whoever has it goes to the last who passed it on.
//!   He owes it now, has the claim on the one before him again, and has a month to find the coin. So a house that never sold
//!   anything to a bankrupt can be brought down by his promises, and nobody loses a penny twice.

use crate::act::{finish, link, unlink};
use crate::{Books, Deal, Terms};
use base::*;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Days between two attempts on a promise that was not paid on its day.
pub(crate) const AGAIN: i32 = 30;
/// What somebody fetched in the course of a month stands on one bill.
const ONE_BILL: i32 = 30;
/// Days after which a story counts for half.
const HALF: i32 = 730;

/// What people say of somebody in trade. In pounds, those long ago counting for less.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Name {
    /// The first time that anybody let him have something on trust.
    pub since: Day,
    /// Promises of his that were paid on their day, and that were not.
    pub kept: Coin,
    pub late: Coin,
    /// The last day on which he could not pay what was due.
    pub failed_on: Option<Day>,
    /// What he let others have himself, and what of that he never saw again.
    pub gave: Coin,
    pub lost: Coin,
    /// The last day on which this was written on.
    on: Day,
}

/// What a seller has seen of one buyer himself.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Known {
    pub since: Day,
    /// How many promises he kept on their day, and how many he did not, since the last of the other kind. One that he was given time for because he
    /// could not pay it on its day is none that he kept, and one that is paid in parts is one.
    pub kept: u16,
    pub late: u16,
}

/// All of it, by whom it is about. Whoever has none has never had anything on trust.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Names {
    names: BTreeMap<Party, Name>,
    /// By seller, then buyer; and the same pairs by buyer, then seller, so that whoever is no more is forgotten without going through
    /// everybody. The second follows from the first and is made again when a game is read.
    pairs: Pairs,
    #[serde(skip)]
    sellers: BTreeSet<(Party, Party)>,
    /// What each seller let buyers of a kind have (families, works, merchants), and never saw again. Families may pay worse than shops, and
    /// whoever has learnt that asks more of them and not of the others.
    kinds: BTreeMap<(Party, u8), Sold>,
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
struct Sold { gave: Coin, lost: Coin, on: Day }

/// What each seller has seen of his buyers. Before each market every seller is asked of everybody who has come, so all that one
/// of them knows lies side by side, in the order of the buyers. It is written down as one list of pairs.
#[derive(Clone, Debug, Default)]
struct Pairs(BTreeMap<Party, Vec<(Party, Known)>>);

impl Pairs {
    fn of(&self, seller: Party) -> &[(Party, Known)] { self.0.get(&seller).map_or(&[], |l| l.as_slice()) }
    fn all(&self) -> impl Iterator<Item = ((Party, Party), &Known)> + '_ { self.0.iter().flat_map(|(seller, l)| l.iter().map(|(buyer, k)| ((*seller, *buyer), k))) }
    fn remove(&mut self, seller: Party, buyer: Party) {
        let Some(l) = self.0.get_mut(&seller) else { return };
        if let Ok(at) = l.binary_search_by_key(&buyer, |x| x.0) { l.remove(at); }
        if l.is_empty() { self.0.remove(&seller); }
    }
}

impl Serialize for Pairs {
    fn serialize<S: serde::Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeMap;
        let mut map = to.serialize_map(Some(self.0.values().map(Vec::len).sum()))?;
        for (pair, known) in self.all() { map.serialize_entry(&pair, known)?; }
        map.end()
    }
}

impl<'de> Deserialize<'de> for Pairs {
    fn deserialize<D: serde::Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        let mut all = Pairs::default();
        for ((seller, buyer), known) in BTreeMap::<(Party, Party), Known>::deserialize(from)? { all.0.entry(seller).or_default().push((buyer, known)); }
        Ok(all)
    }
}

impl Name {
    /// Old stories fade before a new one is told.
    fn fade(&mut self, day: Day) {
        let days = (day - self.on).max(0);
        self.on = day;
        if days == 0 { return; }
        let left = |c: &mut Coin| c.0 = (c.0 as i128 * HALF as i128 / (HALF + days) as i128) as i64;
        for c in [&mut self.kept, &mut self.late, &mut self.gave, &mut self.lost] { left(c); }
    }
}

impl Names {
    fn of(&mut self, who: Party, day: Day) -> &mut Name {
        let name = self.names.entry(who).or_insert(Name { since: day, on: day, ..Name::default() });
        name.fade(day);
        name
    }
    pub fn all(&self) -> impl Iterator<Item = (Party, &Name)> + '_ { self.names.iter().map(|(who, n)| (*who, n)) }
    pub fn name(&self, who: Party) -> Option<&Name> { self.names.get(&who) }
    pub fn known(&self, seller: Party, buyer: Party) -> Option<&Known> { let l = self.pairs.of(seller); l.binary_search_by_key(&buyer, |x| x.0).ok().map(|at| &l[at].1) }
    pub fn knows(&self, seller: Party) -> &[(Party, Known)] { self.pairs.of(seller) }

    /// What these two know of each other, as strangers if they never met.
    fn pair(&mut self, seller: Party, buyer: Party, since: Day) -> &mut Known {
        let his = self.pairs.0.entry(seller).or_default();
        let at = his.binary_search_by_key(&buyer, |x| x.0).unwrap_or_else(|at| {
            self.sellers.insert((buyer, seller));
            his.insert(at, (buyer, Known { since, ..Known::default() }));
            at
        });
        &mut his[at].1
    }
    /// A game was read, and holds only the first of the two lists.
    pub fn find_sellers(&mut self) { self.sellers = self.pairs.all().map(|((seller, buyer), _)| (buyer, seller)).collect(); }

    /// Somebody let somebody else have so much.
    pub fn gives(&mut self, seller: Party, buyer: Party, much: Coin, day: Day) {
        self.of(seller, day).gave += much;
        self.sold(seller, buyer, day).gave += much;
        self.of(buyer, day);
        self.pair(seller, buyer, day);
    }

    /// The day had come. `first` is true if it is the first time that this one falls due, and `again` if he could not pay it once before and was given
    /// time.
    fn due(&mut self, seller: Party, buyer: Party, due: Coin, paid: Coin, [first, again]: [bool; 2], day: Day) {
        let name = self.of(buyer, day);
        if paid >= due {
            if first { name.kept += due; }
        } else {
            if first { name.late += due - paid; }
            name.failed_on = Some(day);
        }
        if !first { return; }
        if paid < due {
            let known = self.pair(seller, buyer, day);
            (known.kept, known.late) = (known.kept / 2, known.late.saturating_add(1));
        } else if !again {
            self.keeps(seller, buyer, day);
        }
    }

    /// He has kept a promise, all of it.
    fn keeps(&mut self, seller: Party, buyer: Party, day: Day) {
        let known = self.pair(seller, buyer, day);
        (known.kept, known.late) = (known.kept.saturating_add(1), 0);
    }

    pub fn loses(&mut self, seller: Party, buyer: Party, much: Coin, day: Day) {
        self.of(seller, day).lost += much;
        self.sold(seller, buyer, day).lost += much;
    }

    fn sold(&mut self, seller: Party, buyer: Party, day: Day) -> &mut Sold {
        let sold = self.kinds.entry((seller, crate::index::place(buyer).0 as u8)).or_insert(Sold { on: day, ..Sold::default() });
        let days = (day - sold.on).max(0);
        sold.on = day;
        for c in [&mut sold.gave, &mut sold.lost] { c.0 = (c.0 as i128 * HALF as i128 / (HALF + days) as i128) as i64; }
        sold
    }
    /// What a seller let buyers of the same kind have, and what of that he lost.
    pub fn with_such(&self, seller: Party, buyer: Party) -> [Coin; 2] { self.kinds.get(&(seller, crate::index::place(buyer).0 as u8)).map_or([Coin::NONE; 2], |s| [s.gave, s.lost]) }
    pub fn let_have(&self, seller: Party) -> [Coin; 2] {
        self.kinds.range((seller, 0)..).take_while(|k| k.0.0 == seller).fold([Coin::NONE; 2], |sum, (_, s)| [sum[0] + s.gave, sum[1] + s.lost])
    }

    /// Somebody else has the shop now, and what was said of the last one is no story about him.
    pub fn anew(&mut self, who: Party) {
        self.names.remove(&who);
        for seller in others(self.sellers.range((who, Party::Nobody)..), who) {
            self.sellers.remove(&(who, seller));
            self.pairs.remove(seller, who);
        }
    }

    pub fn old_custom(&mut self, seller: Party, buyer: Party, kept: u16, much: Coin, since: Day) {
        let known = self.pair(seller, buyer, since);
        known.kept = known.kept.max(kept);
        if let Some(name) = self.names.get_mut(&buyer) { name.kept += much.times(kept as f64); }
    }

    /// Whoever is no more is forgotten.
    pub fn forget(&mut self, who: Party) {
        self.anew(who);
        for (buyer, _) in self.pairs.0.remove(&who).into_iter().flatten() { self.sellers.remove(&(buyer, who)); }
        let kinds: Vec<u8> = self.kinds.range((who, 0)..).map(|k| k.0).take_while(|k| k.0 == who).map(|k| k.1).collect();
        for kind in kinds { self.kinds.remove(&(who, kind)); }
    }
}

/// Everybody who stands beside somebody in a list of pairs that begins with him.
fn others<'a>(from_him: impl Iterator<Item = &'a (Party, Party)>, who: Party) -> Vec<Party> { from_him.take_while(|p| p.0 == who).map(|p| p.1).collect() }

/// The bill on which so much more could be written: agreed between the same two, out of the same purses, in the last
/// month, and not passed on to anybody.
pub(crate) fn open_bill(b: &Books, deal: &Deal, day: Day) -> Option<DealId> {
    let Terms::Trust { .. } = deal.terms else { return None };
    b.index.of(deal.from)?.on_trust[0].iter().copied().find(|id| {
        let d = &b.deals[*id];
        let plain = matches!(&d.terms, Terms::Trust { backs, .. } if backs.is_empty());
        plain && d.to == deal.to && d.from_purse == deal.from_purse && d.to_purse == deal.to_purse && (deal.since - d.since).abs() < ONE_BILL && d.until.is_some_and(|u| u > day + ONE_BILL / 2) && d.behind.is_none()
    })
}

/// A promise fell due this morning, and so much was paid on it. `again` says that it had been asked for in vain before.
pub(crate) fn fell_due(b: &mut Books, id: DealId, due: Coin, paid: Coin, again: bool, on: Day) {
    let d = &b.deals[id];
    let (seller, buyer, first) = (d.to, d.from, d.until == Some(on));
    b.trust.due(seller, buyer, due, paid, [first, again], on);
    if paid < due && !first { send_back(b, id, on); }
}

/// Somebody brings what he owes before anybody asks for it. That is as good as on the day, and the promise is kept with the last of it. It is off what is owed already.
pub(crate) fn paid_before(b: &mut Books, id: DealId, paid: Coin, day: Day) {
    let d = &b.deals[id];
    let (seller, buyer, whole) = (d.to, d.from, d.missed == 0 && crate::act::owed(d) == 0);
    if d.until.is_some_and(|u| day > u) || !paid.is_some() { return; }
    b.trust.of(buyer, day).kept += paid;
    if whole { b.trust.keeps(seller, buyer, day); }
}

/// Nobody paid it, a month after its day. Whoever has it goes to the one from whom he got it.
pub(crate) fn send_back(b: &mut Books, id: DealId, on: Day) {
    let holder = (b.deals[id].to, b.deals[id].to_purse);
    let Terms::Trust { owed, good, backs } = &mut b.deals[id].terms else { return };
    let (owed, good) = (*owed, *good);
    // One who is no more is good for nothing, and the one before him is asked.
    let last = loop {
        let Some(last) = backs.pop() else { return };
        if last != holder.0 && b.index.of(last).is_some_and(|o| !o.purses.is_empty()) { break last; }
    };
    let rest = backs.clone();
    let town = b.purses[holder.1].home;
    let Some(purse) = b.purse_at(last, town).or_else(|| b.purses_of(last).first().copied()) else { return };
    unlink(b, id);
    (b.deals[id].to, b.deals[id].to_purse) = (last, purse);
    link(b, id);
    let deal = Deal {
        key: b.deals[id].key.and(on.0 as i64 as u64),
        from: last,
        from_purse: purse,
        to: holder.0,
        to_purse: holder.1,
        terms: Terms::Trust { owed, good, backs: rest },
        since: on,
        until: Some(on + AGAIN),
        every: AGAIN,
        behind: Coin::NONE,
        missed: 0,
        ended: None,
    };
    crate::act::write(b, deal, on);
}

/// Pays a debt with somebody else's promise. The two have to be between the same people: he who owes the one has the other.
pub(crate) fn pay_with(b: &mut Books, debt: DealId, with: DealId, worth: Price, day: Day) -> Option<Coin> {
    let stands = |id: DealId| b.deals.get(id).filter(|d| d.ended.is_none());
    let (owes, has) = (stands(debt)?, stands(with)?);
    let (Terms::Trust { owed: due, .. }, Terms::Trust { owed: there, .. }) = (&owes.terms, &has.terms) else { return None };
    if debt == with || owes.from != has.to || has.behind.is_some() || worth.0 <= 0 || worth.0 > ONE { return None; }
    let (due, purse) = (*due, owes.to_purse);
    // As many pounds of the promise as make up the debt, in whole coins; whoever takes it gives nothing for the rounding.
    let needs = Coin(((due.0 as i128 * ONE as i128 + worth.0 as i128 - 1) / worth.0 as i128) as i64);
    let much = needs.min(*there);
    let off = Coin((much.0 as i128 * worth.0 as i128 / ONE as i128) as i64).min(due);
    if !off.is_some() { return None; }
    hand_on(b, with, purse, much, day)?;
    crate::act::owe(b, debt, -off.0);
    paid_before(b, debt, off, day);
    if crate::act::owed(&b.deals[debt]) == 0 { finish(b, debt, day); }
    Some(off)
}

/// Passes a promise on, or so much of it. The rest stays with whoever has it. Tells which promise the other has now.
pub(crate) fn hand_on(b: &mut Books, id: DealId, purse: PurseId, much: Coin, day: Day) -> Option<DealId> {
    let to = b.purses.get(purse).filter(|p| !p.closed)?.owner;
    let d = b.deals.get(id).filter(|d| d.ended.is_none() && d.behind.is_none() && d.to != to)?;
    let Terms::Trust { owed, good, backs } = &d.terms else { return None };
    let much = much.min(*owed);
    if !much.is_some() { return None; }
    let mut with = backs.clone();
    with.push(d.to);
    let deal = Deal { key: d.key.and(much.0 as u64), to, to_purse: purse, terms: Terms::Trust { owed: much, good: *good, backs: with }, ..d.clone() };
    // Whoever is paid with his own promise has kept it.
    let (own, all) = (d.from == to, much >= *owed);
    if own { b.trust.of(to, day).kept += much; }
    if all {
        if own {
            crate::act::owe(b, id, -much.0);
            finish(b, id, day);
            return Some(id);
        }
        unlink(b, id);
        let d = &mut b.deals[id];
        (d.to, d.to_purse, d.terms) = (deal.to, deal.to_purse, deal.terms);
        link(b, id);
        return Some(id);
    }
    crate::act::owe(b, id, -much.0);
    if own { return Some(id); }
    Some(crate::act::write(b, deal, day))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::BookAct;

    /// Whoever could not pay on the day and is given time has not kept his promise when he pays at last, in however many parts.
    #[test]
    fn a_promise_is_kept_once_and_on_its_day() {
        let (seller, buyer) = (Party::Works(WorksId(0)), Party::Works(WorksId(1)));
        let sells = |b: &mut Books, [from_purse, to_purse]: [PurseId; 2], day: i32| {
            let terms = Terms::Trust { owed: Coin(10 * ONE), good: GoodId(0), backs: Vec::new() };
            let deal = Deal { key: Key(7), from: buyer, from_purse, to: seller, to_purse, terms, since: Day(day), until: Some(Day(day + 90)), every: 30, behind: Coin::NONE, missed: 0, ended: None };
            let crate::BookDone::Agreed(id) = b.act(BookAct::Agree(deal), Day(day)) else { panic!("the books refuse a bill") };
            id
        };
        let mut b = Books::default();
        let purses = [buyer, seller].map(|p| b.open_purse(p, TownId(0)));
        let has = |b: &mut Books, pounds: i64| b.act(BookAct::Coin { purse: purses[0], coin: Coin(pounds * ONE) }, Day(0));
        let seen = |b: &Books| b.known(seller, buyer).map(|k| (k.kept, k.late));

        // In two parts before its day: one promise.
        let first = sells(&mut b, purses, 0);
        has(&mut b, 10);
        b.act(BookAct::Settle { deal: first, coin: Coin(4 * ONE) }, Day(20));
        assert_eq!(seen(&b), Some((0, 0)));
        b.act(BookAct::Settle { deal: first, coin: Coin(6 * ONE) }, Day(30));
        assert_eq!(seen(&b), Some((1, 0)));

        // Not on its day. He is given time, and pays a part at once and the rest when it has gone by.
        let second = sells(&mut b, purses, 40);
        b.fall_due(Day(130));
        assert_eq!(seen(&b), Some((0, 1)));
        let terms = b.deal(second).terms.clone();
        b.act(BookAct::Alter { deal: second, terms, until: Some(Day(220)) }, Day(131));
        has(&mut b, 10);
        b.act(BookAct::Settle { deal: second, coin: Coin(3 * ONE) }, Day(140));
        b.fall_due(Day(220));
        assert!(b.deal(second).ended.is_some());
        assert_eq!(seen(&b), Some((0, 1)));
    }
}
