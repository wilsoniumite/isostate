//! What is left when something is worn out: who has it, and how it comes to market.
//!
//! Whatever wears away is taken out of a store by its owner, a family, a farm, a carter or a
//! council, with a run that says it was used up. The world puts into the same store what that
//! leaves behind by the facts (`Good::leaves`): scrap of the kettle, rags of the shirt. None of
//! the parts has to know of it.
//!
//! Nobody but a works or a merchant deals in such things. So on the day on which a town trades
//! scrap, whatever lies in its houses and barns is offered there, for what it costs to bring it
//! in. What nobody wants stays where it is. What is not picked up lies on the rubbish of the town (`weighed`), and so does
//! what comes down with a house: whoever wants it out of there digs it.

use crate::World;
use base::*;
use board::{Board, Look, Tray};
use books::{BookAct, Books, Why};
use facts::{Catalogue, Task};
use market::{Ask, Habit};
use std::collections::BTreeSet;

/// Where something lies that was left of something else.
pub(crate) type Heaps = BTreeSet<(TownId, GoodId, StoreId)>;

/// When somebody has thought of a new way to make things, what is left of them may change too, and when the player changes what goes into them.
/// Asked every night, and reckoned only when more is known than the night before or a recipe was changed by hand.
pub(crate) fn reckon(facts: &Catalogue, board: &mut Board) {
    let anywhere: Vec<bool> = (0..board.known.columns()).map(|i| (0..board.known.rows()).any(|t| board.known[(TownId::new(t), IdeaId::new(i))].skill > 0.0)).collect();
    let many = anywhere.iter().filter(|k| **k).count() as u32 + 1;
    if many == board.leaves_by { return; }
    board.leaves_by = many;
    board.stuffs = std::sync::Arc::new(matter::made_of(facts, &|i| anywhere.get(i.index()).copied().unwrap_or(false)));
    board.leaves = std::sync::Arc::new(matter::leavings(facts, &|i| anywhere.get(i.index()).copied().unwrap_or(false)));
}

/// Is something worn out by this run, in a store of `owner`'s? What is used up is, and what goes into work at home of which nothing
/// comes by itself: the needle and the pot. A works says the same of hides that it has put into the pit, or of steel in a machine that
/// takes a month: what comes of them it takes out when it is ready, and nothing of them is worn out.
fn wears_away(why: Why, gives: &[(GoodId, Amount)], owner: Party) -> bool { why == Why::UsedUp || why == Why::Made && gives.is_empty() && matches!(owner, Party::Group(_)) }

/// Adds to a run in which goods wear out what is left of them, and notes where it lies.
pub(crate) fn left(board: &Board, books: &Books, act: &mut BookAct, heaps: &mut Heaps) {
    let BookAct::Run { store, takes, gives, why, .. } = act else { return };
    if !books.get_store(*store).is_some_and(|s| wears_away(*why, gives, s.owner)) { return; }
    let left = left_of(board, takes);
    if left.is_empty() { return; }
    note(books, *store, &left, heaps);
    add(gives, left);
}

/// The same of a run that is carried out beside many others: what it gives with that, if it is more,
/// and where to note it.
pub(crate) fn beside(board: &Board, id: StoreId, store: &books::Store, takes: &[(GoodId, Amount)], gives: &[(GoodId, Amount)], why: Why, notes: &mut Vec<(TownId, GoodId, StoreId)>) -> Option<Vec<(GoodId, Amount)>> {
    // A works sells what it has from its own shelves.
    let mut note = |goods: &[(GoodId, Amount)]| if !matches!(store.owner, Party::Works(_) | Party::Firm(_)) { notes.extend(goods.iter().map(|(g, _)| (store.town, *g, id))); };
    match why {
        Why::Scrapped => {
            note(gives);
            None
        }
        why if wears_away(why, gives, store.owner) => {
            let left = left_of(board, takes);
            if left.is_empty() { return None; }
            note(&left);
            let mut gives = gives.to_vec();
            add(&mut gives, left);
            Some(gives)
        }
        _ => None,
    }
}

/// What is left of goods that are worn out.
fn left_of(board: &Board, takes: &[(GoodId, Amount)]) -> Vec<(GoodId, Amount)> {
    let left = board.leavings(takes.iter().map(|(g, a)| (*g, a.to_f64())));
    left.into_iter().map(|(g, a)| (g, Amount::from_f64(a))).filter(|x| x.1.is_some()).collect()
}

fn add(gives: &mut Vec<(GoodId, Amount)>, left: Vec<(GoodId, Amount)>) {
    for (good, much) in left {
        match gives.iter_mut().find(|g| g.0 == good) {
            Some(g) => g.1 += much,
            None => gives.push((good, much)),
        }
    }
}

/// Whoever puts scrap into a store of his own accord, as when a house is pulled down.
pub(crate) fn thrown_down(books: &Books, act: &BookAct, heaps: &mut Heaps) {
    if let BookAct::Run { store, gives, why: Why::Scrapped, .. } = act { note(books, *store, gives, heaps); }
}

fn note(books: &Books, store: StoreId, goods: &[(GoodId, Amount)], heaps: &mut Heaps) {
    let Some(s) = books.get_store(store) else { return };
    // A works sells what it has from its own shelves.
    if matches!(s.owner, Party::Works(_) | Party::Firm(_)) { return; }
    for (good, _) in goods { heaps.insert((s.town, *good, store)); }
}

/// Offers what lies in the houses of every town that trades it today.
pub(crate) fn offer(world: &mut World) -> Tray {
    let mut tray = Tray::new();
    let look = look!(world);
    let mut gone: Vec<(TownId, GoodId, StoreId)> = Vec::new();
    let mut moved: Vec<(TownId, GoodId, StoreId)> = Vec::new();
    let mut last: Option<(TownId, GoodId, Option<Price>)> = None;
    for heap @ (town, good, store) in world.heaps.iter().copied() {
        let least = match last {
            Some((t, g, least)) if (t, g) == (town, good) => least,
            _ => {
                let least = asks(&look, town, good);
                last = Some((town, good, least));
                least
            }
        };
        let Some(least) = least else { continue };
        let there = look.books.get_store(store).filter(|s| !s.closed).map(|s| (s.owner, s.town, look.books.has(store, good)));
        let Some((who, now_in, amount)) = there.filter(|t| t.2.is_some()) else {
            gone.push(heap);
            continue;
        };
        if now_in != town {
            // Its owner has moved, and took it along.
            gone.push(heap);
            moved.push((now_in, good, store));
            continue;
        }
        // A trading house sells from its own shelf what it deals in, and knows what lies under seal beside it. As long as the same was offered here as well, all that lay in the store, a
        // load that was still on its way was sold too: in January 1885 of Stella's game a house had none left of the copper that was to come, and the world stopped (30 December 2026).
        if let Party::Merchant(house) = who && world.parts.trade.sells_itself(house, store, good) { continue; }
        let Some(purse) = look.books.purse_at(who, town) else { continue };
        tray.ask(town, look.facts.find.good_ware[good], Ask { who, purse, store: Some(store), amount, least, each: None, what: None });
    }
    for heap in gone { world.heaps.remove(&heap); }
    world.heaps.extend(moved);
    tray
}

/// What a household asks for a measure of it in a town that trades it today: what it is worth to keep it ([`cost::if_kept`]), and no less than bringing it in costs. None on
/// other days, and where the town is no more.
fn asks(look: &Look, town: TownId, good: GoodId) -> Option<Price> {
    look.board.towns.get(town).filter(|t| t.gone.is_none())?;
    if !look.meets(town, look.facts.find.good_ware[good]) { return None; }
    let hauler = look.facts.trades.iter().find(|(_, t)| t.usual_for.contains(&Task::Hauling)).map(|t| t.0)?;
    let hours = matter::PICKS_UP * look.facts.goods[good].weight_t;
    let usual = Habit::draw(look.givens, look.chance, look.given(&cost::WAITING), 0.0);
    let ahead = judging::Ahead::of(&usual, &look.board.wares[(town, look.facts.find.good_ware[good])].seen(), None);
    let kept = ahead.map_or(0.0, |a| cost::if_kept(look, town, good, a, usual.patience.max(0.0), cost::lies(look, town, good)));
    Some(Price::from_f64((hours * cost::wage(look, town, hauler)).max(kept)).max(Price(1)))
}

/// Whoever takes over what somebody had takes over the heap in the yard as well.
pub(crate) fn passed_on(facts: &Catalogue, books: &Books, to: Party, heaps: &mut Heaps) {
    for store in books.stores_of(to) {
        let left: Vec<(GoodId, Amount)> = facts.goods.iter().filter(|(_, g)| g.left_of.is_some()).map(|(g, _)| (g, books.has(store, g))).filter(|x| x.1.is_some()).collect();
        if !left.is_empty() { note(books, store, &left, heaps); }
    }
}
