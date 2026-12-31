//! What becomes of all that somebody leaves who is no more (`TREATIES.md`, *What is over*).
//!
//! A family dies out or moves in with another, a merchant gives up, a works is torn down, a building site is finished, a town is no more. The part to which they
//! belonged hands on what it knows of on that day: people their rooms and shares, a merchant his shelves to the shop next door. But coin and goods are always
//! on their way to somebody: a rent that falls due next week, a customer's bill, half a house that the builders bring back, the milk of a morning. Each part had a
//! list of its own of those who had still to be seen off, and each forgot some: in a game of a hundred years 39,000 merchant houses and 212,000
//! families that were no more had 1.2 million purses, and in them a fifth of all coin.
//!
//! So there is one place where it is done, for everybody and by one rule. Once a week whoever is no more ([`board::Board::gone_since`]) and still stands in the books
//! is gone through, until nothing of him is left:
//!
//! | Who is no more | Whose it is |
//! |---|---|
//! | one in whose place another goes on: a family that moved in with others, a works, a building site, a bank, the farms and the council of a town that ended | that one's ([`board::now`]) |
//! | a merchant house, a carrier, a firm, a company | what he owes is paid, then those who owned him have it (`books::Books::winds_up`) |
//! | whoever has left nobody, and the council of a town that can pay for none any more | the lenders first, then the council, and where there is none the government |
//!
//! No public purse takes over what the dead owed. Their lenders get what there is.
//!
//! The ground they held goes the same way, houses and ways with it, on the day on which their books are closed: from then on nobody knows of a merchant or a company
//! that it ever was. What comes to the others later is seen to once a month.

use crate::World;
use base::*;
use board::{Board, Call, Look, Tray};
use books::{A_YEAR_AND_A_DAY, After, BookAct, Books, Terms, Why};
use land::GroundAct;
use std::collections::BTreeSet;
use ways::WayAct;

const WEEK: i32 = 7;
const MONTH: i32 = 30;
/// Days that the parts have for what they hand on themselves. Until then builders bring back what they have left, and scrap comes out of a mill that is taken down: the
/// books stay open, though all that is there goes on to whoever has it now.
const GRACE: i32 = 10;
/// And days after which it is shared out what somebody had in whose place nobody goes on. On the third day a merchant's last goods go to the shop next door.
const SHARED_OUT: i32 = 4;

/// The errands of today for everybody who is no more.
pub(crate) fn see_off(world: &World) -> Tray {
    let mut tray = Tray::new();
    let look: Look = look!(world);
    if look.day.0.rem_euclid(WEEK) == 0 {
        let mut closed: Vec<(Party, After)> = Vec::new();
        for who in in_the_books(look.books, look.board) {
            let Some(since) = look.board.gone_since(who) else { continue };
            let late = look.day - since > A_YEAR_AND_A_DAY;
            // Somebody who has only just come here has no purse before tomorrow.
            let Some(after) = after(&look, who) else { continue };
            if look.day - since < SHARED_OUT && matches!(after, After::Nobody(_)) { continue; }
            for act in look.books.winds_up(who, after, late, look.day) {
                if let BookAct::Close { .. } = act {
                    if look.day - since < GRACE { continue; }
                    closed.push((who, after));
                }
                // Whoever has to let go of a claim is told what he has lost. A bank hears it by the number under which it lets go of a debt itself.
                if let BookAct::WriteOff { deal, coin } = act {
                    let d = look.books.deal(deal);
                    let bank = matches!(d.to, Party::Bank(_));
                    match d.terms {
                        Terms::Trust { owed, .. } => tray.call(Call::NotPaid { who, to: d.to, lost: owed.min(coin), lent: None }),
                        Terms::Loan { owed, kind, .. } if !bank => tray.call(Call::NotPaid { who, to: d.to, lost: owed.min(coin), lent: Some(kind) }),
                        _ => {}
                    }
                    if bank {
                        tray.book(d.to, banks::LETS_GO + deal.0, act);
                        continue;
                    }
                }
                tray.book(who, 0, act);
            }
        }
        pass_on(&look, closed, &mut tray);
        bring_home(&look, &mut tray);
    }
    if look.turn(key_of("what the dead leave"), MONTH, "a court sits") { land(&look, &mut tray); }
    tray
}

/// And whoever is there still himself, and has coin or goods in a town that is not: they go to where he has his others, in the town to which people go now if he has any there. A family that was
/// joined with one of the next town had its loft left where nobody lived any more. A merchant sees to his desks himself, for he knows what is under seal there (`trade`),
/// and a bank to its tills (`banks/together.rs`): one that shuts its doors with its town is wound up where it stood, and pays its savers out of that very till.
fn bring_home(look: &Look, tray: &mut Tray) {
    let ended: BTreeSet<TownId> = look.board.towns.iter().filter(|(_, t)| t.gone.is_some_and(|since| look.day - since > GRACE)).map(|t| t.0).collect();
    if ended.is_empty() { return; }
    let is_there = |who: Party| !matches!(who, Party::Nobody | Party::Merchant(_) | Party::Bank(_)) && look.board.gone_since(who).is_none();
    // The first of his that is in the next town, or in any that stands.
    let other = |town: TownId, all: Vec<TownId>| { let next = look.town_now(town); all.iter().position(|t| Some(*t) == next).or_else(|| all.iter().position(|t| !ended.contains(t))) };
    let mut moves: BTreeSet<(Party, TownId)> = BTreeSet::new();
    for (from, p) in look.books.purses().filter(|(_, p)| p.coin.is_some() && ended.contains(&p.home) && is_there(p.owner)) {
        let his = look.books.purses_of(p.owner);
        match other(p.home, his.iter().map(|p| look.books.purse(*p).home).collect()) {
            Some(to) => tray.book(p.owner, 0, BookAct::Pay { from, to: his[to], most: p.coin, why: Why::Moved }),
            // All that he has is there, and goes with him.
            None => { moves.insert((p.owner, p.home)); }
        }
    }
    for (from, s) in look.books.stores().filter(|(_, s)| ended.contains(&s.town) && is_there(s.owner) && s.goods.iter().any(|g| g.1.is_some())) {
        let his = look.books.stores_of(s.owner);
        match other(s.town, his.iter().map(|s| look.books.store(*s).town).collect()) {
            Some(to) => for (good, much) in &s.goods { tray.book(s.owner, 0, BookAct::Move { from, to: his[to], good: *good, most: *much, why: Why::Moved }); },
            None => {}
        }
    }
    for (owner, town) in moves { if let Some(home) = look.town_now(town) { tray.book(owner, 0, BookAct::Rehome { owner, home }); } }
}

/// Those who are no more and still have a purse, a store or a promise.
fn in_the_books(books: &Books, board: &Board) -> BTreeSet<Party> {
    books.purses().map(|(_, p)| p.owner).chain(books.stores().map(|(_, s)| s.owner)).filter(|who| board.gone_since(*who).is_some()).collect()
}

/// Ground, houses and ways that have come to those who are no more since their books were closed.
fn land(look: &Look, tray: &mut Tray) {
    let sites = look.land.sites.iter().filter(|(_, s)| s.gone.is_none()).map(|(_, s)| s.holder);
    let houses = look.land.streets.iter().filter(|(_, s)| s.gone.is_none()).flat_map(|(_, s)| s.houses.iter().map(|h| h.owner));
    let gone = |who: &Party| look.board.gone_since(*who).is_some_and(|since| look.day - since > GRACE);
    let who: BTreeSet<Party> = sites.chain(houses).filter(gone).collect();
    pass_on(look, who.into_iter().filter_map(|from| Some((from, after(look, from)?))).collect(), tray);
}

/// All that the land and the ways have in the name of each of these goes to whoever goes on in his place. Where nobody does it is the council's or the government's,
/// whoever had parts in him: that is who keeps up a station on whose line nobody runs any more.
fn pass_on(look: &Look, gone: Vec<(Party, After)>, tray: &mut Tray) {
    if gone.is_empty() { return; }
    let ways: BTreeSet<Party> = look.ways.links.iter().filter(|(_, l)| l.closed.is_none()).map(|(_, l)| l.owner).collect();
    for (from, after) in gone {
        // The houses of a council stand where they are, though it can pay for nobody who minds them, as long as there is the town.
        if matches!(from, Party::Council(town) if look.board.towns.get(town).is_some_and(|t| t.gone.is_none())) { continue; }
        let (After::GoesOn(to, _) | After::Nobody(Some((to, _)))) = after else { continue };
        tray.ground(from, 0, GroundAct::PassOn { from, to });
        if ways.contains(&from) { tray.way(from, 0, WayAct::PassOn { from, to }); }
    }
}

/// Whose it is what somebody leaves. None as long as he who goes on in his place has no purse to put it in.
fn after(look: &Look, who: Party) -> Option<After> {
    // Whoever took his place may be gone himself by now.
    let to = look.last_of(who);
    // One who is being wound up himself has it as long as his books are open: it is paid out with the rest.
    if to != who && !look.books.purses_of(to).is_empty() { return Some(After::GoesOn(to, home_of(look, to))); }
    if to != who && look.board.gone_since(to).is_none() { return None; }
    Some(After::Nobody(public(look, who)))
}

/// The council of the town where they had their own, or the nearest, or the government.
fn public(look: &Look, who: Party) -> Option<(Party, TownId)> {
    let town = home_of(look, who);
    let state = || { let seat = look.board.treasury.seat?; (!look.books.purses_of(Party::State).is_empty()).then_some((Party::State, seat)) };
    // What a town could not keep a council with is the government's before it is the next town's.
    if matches!(who, Party::Council(_)) && let Some(state) = state() { return Some(state); }
    let has_council = |t: TownId| look.board.has_council(t, &|who| !look.books.purses_of(who).is_empty());
    if has_council(town) { return Some((Party::Council(town), town)); }
    look.board.next_town(town, has_council).map(|t| (Party::Council(t), t)).or_else(state)
}

fn home_of(look: &Look, who: Party) -> TownId {
    match who {
        Party::Group(id) => look.board.groups[id].town,
        Party::Works(id) => look.board.works[id].town,
        Party::Firm(id) => look.board.firms[id].home,
        Party::Farms(town) | Party::Council(town) => town,
        _ => look.books.purses_of(who).first().map_or(TownId(0), |p| look.books.purse(*p).home),
    }
}

/// What still stands in the books of those who are no more.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Left {
    /// How many of them, and their open purses and stores, and promises between them and anybody.
    pub who: usize,
    pub purses: usize,
    pub stores: usize,
    pub promises: usize,
    /// What lies in their purses, and what they owe.
    pub coin: Coin,
    pub owes: Coin,
}

impl World {
    /// Counted over all who have been gone for longer than so many days. For the watch over what never ends: in a game that is well nobody is on it who has been gone
    /// for more than a year and some weeks, and hardly any coin.
    pub fn left(&self, longer_than: i32) -> Left {
        let (books, gone_at_all) = (&self.books, self.gone());
        let gone = |who: Party| who != Party::Nobody && gone_at_all(who) && self.board.gone_since(who).is_none_or(|since| self.day - since > longer_than);
        let mut out = Left::default();
        let mut who: BTreeSet<Party> = BTreeSet::new();
        for (_, p) in books.purses().filter(|(_, p)| gone(p.owner)) {
            who.insert(p.owner);
            out.purses += 1;
            out.coin += p.coin;
        }
        for (_, s) in books.stores().filter(|(_, s)| gone(s.owner)) {
            who.insert(s.owner);
            out.stores += 1;
        }
        for (_, d) in books.deals().filter(|(_, d)| gone(d.from) || gone(d.to)) {
            out.promises += 1;
            if let (true, Terms::Loan { owed, .. } | Terms::Trust { owed, .. }) = (gone(d.from), &d.terms) { out.owes += *owed; }
        }
        out.who = who.len();
        out
    }
}
