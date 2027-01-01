//! What a player changes.
//!
//! Most changes belong to a part, and are shown to all of them, because more than one may
//! want to know: a town that is founded concerns whoever founds it and whoever lives there.
//! Some change a ledger, the facts or a given, which are nobody's; those are made here
//! (`TREATIES.md`, 8). A change that nobody can make does nothing and is told as such.
//!
//! Changes are made in the morning, one after another in the order of the list, and what
//! each asks for is carried out before the next is looked at. So two changes at one place on
//! one day do what they would do on two.

use crate::World;
use base::*;
use board::{Done, Edit, EditWhat, Happening, Thing, Tray, What};
use books::{BookAct, Why};
use facts::Catalogue;
use land::{GroundAct, GroundDone};
use planet::Bed;
use serde::{Deserialize, Serialize};

/// A change to the facts of this game alone. Kept as a list, so that a year does not have
/// to hold the whole catalogue.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) enum Changed {
    Forbid { good: Option<GoodId>, recipe: Option<RecipeId>, forbid: bool },
    Takes { recipe: RecipeId, good: GoodId, amount: f64 },
}

impl Changed {
    /// True if there was anything to change.
    pub fn make(&self, all: &mut Catalogue) -> bool {
        match *self {
            Changed::Forbid { good, recipe, forbid } => {
                let mut found = false;
                if let Some(r) = recipe.and_then(|r| all.recipes.get_mut(r)) {
                    r.forbidden = forbid;
                    found = true;
                }
                if let Some(good) = good {
                    // Every way that is gone through for its sake. What falls off beside
                    // something else goes on falling off.
                    for r in all.recipes.rows_mut().iter_mut().filter(|r| r.makes.first().is_some_and(|m| m.0 == good)) {
                        r.forbidden = forbid;
                        found = true;
                    }
                }
                found
            }
            Changed::Takes { recipe, good, amount } => {
                let Some(r) = all.recipes.get_mut(recipe) else { return false };
                if all.goods.get(good).is_none() {
                    return false;
                }
                r.takes.retain(|t| t.0 != good);
                let takes = amount.is_finite() && amount > 0.0;
                if takes {
                    r.takes.push((good, amount));
                }
                // Whoever looks up what a good is used for has to find it there.
                if let Some(users) = all.find.used_by.get_mut(good) {
                    users.retain(|u| *u != recipe);
                    if takes {
                        users.push(recipe);
                        users.sort_unstable();
                    }
                }
                true
            }
        }
    }
}

fn told(day: Day, of: Vec<Thing>, at: Option<Spot>, said: Said) -> Happening {
    Happening { day, what: What::ByHand, of, at, said, because: None, weight: 1.0 }
}

/// What a change was about, so that one which came to nothing can be found by it.
fn meant(what: &EditWhat) -> (Vec<Thing>, Option<Spot>) {
    let thing = match what {
        EditWhat::Rename { thing, .. } | EditWhat::Close { thing } => *thing,
        EditWhat::GiveCoin { to, .. } => return (thing_of(*to), None),
        EditWhat::GiveGoods { town, .. }
        | EditWhat::People { town, .. }
        | EditWhat::Harvest { town, .. }
        | EditWhat::Teach { town, .. }
        | EditWhat::Unteach { town, .. }
        | EditWhat::ForbidTrade { town, .. }
        | EditWhat::GiveTown { town, .. } => Thing::Town(*town),
        EditWhat::FoundTown { at, .. } | EditWhat::FoundWorks { at, .. } | EditWhat::Public { at, .. } | EditWhat::Way { from: at, .. } => {
            return (Vec::new(), Some(*at));
        }
        EditWhat::Shape { edge, .. } | EditWhat::LayOre { edge, .. } | EditWhat::Cover { edge, .. } | EditWhat::Soil { edge, .. } => {
            return (Vec::new(), Some(edge.middle()));
        }
        EditWhat::TakeOre { bed } => Thing::Bed(*bed),
        EditWhat::Clear { site, .. } => Thing::Site(*site),
        EditWhat::Forbid { good: Some(good), .. } => Thing::Good(*good),
        EditWhat::Forbid { recipe: Some(recipe), .. } | EditWhat::Recipe { recipe, .. } => Thing::Recipe(*recipe),
        EditWhat::HoldIdea { idea, .. } | EditWhat::IdeaYear { idea, .. } => Thing::Idea(*idea),
        EditWhat::Law { law, .. } => Thing::Law(*law),
        EditWhat::Forbid { .. } | EditWhat::Given { .. } | EditWhat::OneCoin { .. } => return (Vec::new(), None),
    };
    (vec![thing], None)
}

/// What can be pointed at when a purse is meant.
fn thing_of(who: Party) -> Vec<Thing> {
    match who {
        Party::Group(id) => vec![Thing::Group(id)],
        Party::Farms(town) | Party::Council(town) => vec![Thing::Town(town)],
        Party::Works(id) => vec![Thing::Works(id)],
        Party::Firm(id) => vec![Thing::Firm(id)],
        Party::Bank(id) => vec![Thing::Bank(id)],
        Party::Project(id) => vec![Thing::Project(id)],
        Party::State => vec![Thing::Region],
        Party::Merchant(_) | Party::Nobody | Party::Hand => Vec::new(),
    }
}

impl World {
    /// Makes today's changes.
    pub(crate) fn by_hand(&mut self, edits: &[Edit], done: &mut Done, news: &mut Vec<Happening>) {
        for edit in edits.iter().filter(|e| !e.off) {
            let mut tray = Tray::new();
            let made = match self.of_nobody(&edit.what, &mut tray) {
                Some(made) => made,
                None => {
                    let look = look!(self);
                    // What nobody here can lay yet is put there as everybody will know it.
                    let ahead = match &edit.what {
                        EditWhat::Way { kind, from, via, to, .. } => crate::drawn::board_for(&look, *kind, &[*from].iter().chain(via).chain([to]).copied().collect::<Vec<_>>()),
                        _ => None,
                    };
                    let look = ahead.as_ref().map_or(look, |board| board::Look { board, ..look });
                    self.parts.edit(&look, &edit.what, &mut tray)
                }
            };
            if !made {
                let (of, at) = meant(&edit.what);
                news.push(told(self.day, of, at, Said::new("world.hand.nobody_could")));
            }
            news.append(&mut tray.tells);
            // Called before anybody acts today, so it is heard tonight.
            self.calls.append(&mut tray.calls);
            let mut trays = [tray];
            self.carry_out(&mut trays, done);
            let [tray] = trays;
            if !tray.asks.is_empty() || !tray.bids.is_empty() {
                self.carried.push(tray);
            }
        }
    }

    /// Changes that are no part's to make. None for all the others.
    fn of_nobody(&mut self, what: &EditWhat, tray: &mut Tray) -> Option<bool> {
        let day = self.day;
        Some(match what {
            // Towns, villages, works and firms have their names from the parts they belong to. Nobody
            // here goes by the name of a river, a road or a bank: whoever writes it on a screen reads it
            // from the list of edits.
            EditWhat::Rename { thing, name } if !matches!(thing, Thing::Town(_) | Thing::Village(_) | Thing::Works(_) | Thing::Firm(_)) => {
                let to = Arg::Name(name.clone());
                let said = match thing.name_in(&self.land) { Some(old) => Said::new("world.hand.renamed").with(Arg::Name(old.to_string())).with(to), None => Said::new("world.hand.named").with(to) };
                tray.tell(told(day, vec![*thing], None, said));
                true
            }
            EditWhat::Shape { edge, to } => {
                let done = self.land.act(GroundAct::Shape { edge: edge.clone(), to: *to }, day).is_ok();
                if done {
                    tray.tell(told(day, Vec::new(), Some(edge.middle()), Said::new("world.hand.shaped")));
                }
                done
            }
            EditWhat::LayOre { ore, origin, edge, top_m, thick_m, grade } => {
                let Some(kind) = self.facts.ores.get(*ore) else { return Some(false) };
                let grade = grade.clamp(0.0, 1.0);
                // Tonnes of clean ore: rock of that size, by its weight, and the share of it.
                let clean = edge.area_m2() * thick_m.max(0.0) as f64 * kind.density.max(0.0) * grade as f64;
                let (region, radius) = (&self.land.region, self.land.radius_km);
                let bed = Bed {
                    key: key_of("ore laid by hand").and(day.0 as i64 as u64).and(self.land.beds.len() as u64),
                    ore: *ore,
                    origin: *origin,
                    age: 0,
                    middle: region.to_way(edge.middle(), radius),
                    edge: edge.0.iter().map(|s| region.to_way(*s, radius)).collect(),
                    top_m: top_m.max(0.0),
                    dips_m_km: 0.0,
                    dips_to: 0.0,
                    thick_m: thick_m.max(0.0),
                    // The same all through, as it was asked for: nothing richer to begin with.
                    grade: [grade; 3],
                    tonnes: [0.0, clean, 0.0],
                    shows: *top_m <= 0.0,
                };
                self.by_hand_into_the_ground(*ore, clean);
                match self.land.act(GroundAct::Lay { bed: Box::new(bed), edge: edge.clone() }, day) {
                    Ok(GroundDone::Bed(id)) => {
                        tray.tell(told(day, vec![Thing::Bed(id)], Some(edge.middle()), Said::new("world.hand.ore_laid").with(Arg::Ore(*ore))));
                        true
                    }
                    _ => false,
                }
            }
            EditWhat::TakeOre { bed } => {
                // What lies in a heap is no ore in the ground: the bed of it is laid out anew every month by what the heap holds.
                let Some(lode) = self.land.beds.get(*bed).filter(|l| l.heap.is_none()) else { return Some(false) };
                let (ore, at, tonnes) = (lode.bed.ore, lode.edge.middle(), lode.left);
                self.by_hand_into_the_ground(ore, -tonnes.iter().map(|a| a.to_f64()).sum::<f64>());
                let done = self.land.act(GroundAct::Dig { bed: *bed, tonnes }, day).is_ok();
                tray.tell(told(day, vec![Thing::Bed(*bed)], Some(at), Said::new("world.hand.ore_taken").with(Arg::Ore(ore))));
                done
            }
            EditWhat::Forbid { good, recipe, forbid } => {
                if !self.change(Changed::Forbid { good: *good, recipe: *recipe, forbid: *forbid }) {
                    return Some(false);
                }
                let key = if *forbid { "world.hand.forbidden" } else { "world.hand.allowed" };
                let things = good.iter().map(|g| (Thing::Good(*g), Arg::Good(*g))).chain(recipe.iter().map(|r| (Thing::Recipe(*r), Arg::Recipe(*r))));
                for (thing, arg) in things {
                    tray.tell(told(day, vec![thing], None, Said::new(key).with(arg)));
                }
                true
            }
            EditWhat::Recipe { recipe, takes, amount } => {
                let done = self.change(Changed::Takes { recipe: *recipe, good: *takes, amount: *amount });
                if done {
                    let said = Said::new("world.hand.recipe").with(Arg::Recipe(*recipe)).with(Arg::Amount(*takes, Amount::from_f64(*amount)));
                    tray.tell(told(day, vec![Thing::Recipe(*recipe), Thing::Good(*takes)], None, said));
                }
                done
            }
            EditWhat::Given { key, value } => {
                if !value.is_finite() || !crate::all_givens().iter().any(|g| g.key == key) {
                    return Some(false);
                }
                self.givens.set(key, *value);
                self.parts.think_afresh();
                tray.tell(told(day, vec![Thing::Region], None, Said::new("world.hand.given").with(Arg::Name(key.clone())).with(Arg::Number(*value, Unit::Count))));
                true
            }
            EditWhat::GiveCoin { to, coin } => {
                let Some(purse) = self.books.purses_of(*to).first().copied() else { return Some(false) };
                // Only what is there can be taken away, and only that is told.
                let coin = Coin(coin.0.max(-self.books.coin(purse).0));
                if coin.is_none() {
                    return Some(false);
                }
                tray.book(Party::Hand, 0, BookAct::Coin { purse, coin });
                let (key, coin) = if coin.0 < 0 { ("world.hand.coin_taken", -coin) } else { ("world.hand.coin_given", coin) };
                tray.tell(told(day, thing_of(*to), None, Said::new(key).with(Arg::Coin(coin))));
                true
            }
            EditWhat::GiveTown { town, coin } => {
                let groups: Vec<(GroupId, f64)> = self.board.groups_in(*town).map(|(id, g)| (id, f64::from(g.women + g.men + g.children))).filter(|g| g.1 > 0.0).collect();
                let parts = share_out(coin.0.abs(), &groups.iter().map(|g| g.1).collect::<Vec<f64>>());
                let mut all = Coin(0);
                for ((group, _), part) in groups.iter().zip(parts) {
                    let Some(purse) = self.books.purses_of(Party::Group(*group)).first().copied() else { continue };
                    let coin = Coin((part * coin.0.signum()).max(-self.books.coin(purse).0));
                    if coin.is_none() { continue; }
                    tray.book(Party::Hand, 0, BookAct::Coin { purse, coin });
                    all = Coin(all.0 + coin.0);
                }
                if all.is_none() {
                    return Some(false);
                }
                let (key, coin) = if all.0 < 0 { ("world.hand.coin_taken", -all) } else { ("world.hand.coin_given", all) };
                tray.tell(told(day, vec![Thing::Town(*town)], None, Said::new(key).with(Arg::Coin(coin))));
                true
            }
            EditWhat::OneCoin { luck } => {
                // On the very first morning no purse has a pound in it, and then there is nothing
                // to move. Two histories that ought to part and do not are worth a word.
                let Some((from, to)) = self.two_purses(Chance::new(*luck)) else { return Some(false) };
                tray.book(Party::Hand, 0, BookAct::Pay { from, to, most: Coin(ONE), why: Why::ByHand });
                // Nobody is told, because nothing else is to differ from the other history.
                true
            }
            _ => return None,
        })
    }

    /// Changes the facts of this game, and lets everybody think afresh about what they had
    /// worked out from them.
    fn change(&mut self, what: Changed) -> bool {
        // The game holds the facts too, so they are copied before the first change.
        if !what.make(std::sync::Arc::make_mut(&mut self.facts)) {
            return false;
        }
        self.changed.push(what);
        self.parts.think_afresh();
        // What everything is made of and leaves behind follows from what goes into it: it is reckoned anew tonight (`leavings::reckon`).
        self.board.leaves_by = 0;
        true
    }

    /// Two different purses that are open, the first with a pound in it.
    fn two_purses(&self, luck: Chance) -> Option<(PurseId, PurseId)> {
        let open: Vec<(PurseId, Coin)> = self.books.purses().map(|(id, p)| (id, p.coin)).collect();
        let find = |why: &str, fits: &dyn Fn(&(PurseId, Coin)) -> bool| {
            // From a place drawn by luck round the whole list, so that one is found if there
            // is one.
            let first = luck.why(why).below(open.len() as u64) as usize;
            open[first..].iter().chain(&open[..first]).find(|p| fits(p)).map(|p| p.0)
        };
        let from = find("whose coin", &|p| p.1 >= Coin(ONE))?;
        let to = find("who gets it", &|p| p.0 != from)?;
        Some((from, to))
    }
}
