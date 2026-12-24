//! What stands under one roof on the first day, and what belongs to one firm.
//!
//! A step of work has a works of its own where what comes out of it can be sold to many. Where
//! only one trade has a use for it there is nobody to sell to and nobody to buy from but the one
//! next door, and history knows such steps as parts of one works: the furnace and the finery beside
//! it, the calamine and the brass. So the old country begins that way:
//!
//! * two steps **share a roof** where both can (`joins` in the facts), and what passes between
//!   them has no market;
//! * a pit and whoever smelts what comes up are two places, since the ore lies where it lies, but
//!   they are **of one firm**.
//!
//! From then on nothing here has a say. Each works looks once a year whether a step more would
//! save it something, and whether one of its own could be bought for less (`year`): so steps join
//! where the good between them loses its market, and part where it finds one. A founder begins with
//! every step before his own that nobody sells (`prospect::steps_before`).

use crate::Works;
use crate::edit::stand_up;
use crate::given::*;
use base::*;
use board::Look;

/// Has a good so few users that whoever makes it has nobody to sell it to but his neighbour?
/// Nothing that homes want is meant: that has a market everywhere.
fn has_no_market(look: &Look, good: GoodId) -> bool {
    let facts = look.facts;
    if !facts.goods[good].serves.is_empty() { return false; }
    let known = |r: &facts::Recipe| r.knows.iter().all(|i| facts.ideas[*i].year <= base::calendar::FIRST_YEAR);
    let mut users: Vec<GoodId> = facts.find.used_by[good].iter().map(|r| &facts.recipes[*r]).filter(|r| !r.forbidden && r.plant.is_some() && of(&r.takes, good) > 0.0 && known(r)).map(|r| r.main()).collect();
    users.sort_unstable();
    users.dedup();
    !users.is_empty() && users.len() as f64 <= look.given(&FEW_USERS)
}

/// Does what the one makes go into the other, and nowhere else?
fn are_steps(look: &Look, a: RecipeId, b: RecipeId) -> bool {
    let facts = look.facts;
    let goes = |from: RecipeId, to: RecipeId| {
        let good = facts.recipes[from].main();
        of(&facts.recipes[to].takes, good) > 0.0 && has_no_market(look, good)
    };
    goes(a, b) || goes(b, a)
}

/// The works of a town under whose roof a step belongs.
pub(crate) fn host(all: &Works, look: &Look, town: TownId, recipe: RecipeId) -> Option<WorksId> {
    let facts = look.facts;
    if !facts.recipes[recipe].joins || facts.recipes[recipe].digs.is_some() { return None; }
    let fits = |w: &crate::memory::Workplace| {
        w.town == town && !w.small && w.lode.is_none() && w.lines.iter().all(|l| l.recipe != recipe) && w.lines.iter().any(|l| facts.recipes[l.recipe].joins && are_steps(look, l.recipe, recipe))
    };
    all.works.iter().find(|(_, w)| fits(w)).map(|(id, _)| id)
}

/// The firm of a town that has the step before or after this one, whether they share a roof or not.
pub(crate) fn firm_of(all: &Works, look: &Look, town: TownId, recipe: RecipeId) -> Option<FirmId> {
    let next = |w: &crate::memory::Workplace| w.town == town && !w.small && w.lines.iter().any(|l| are_steps(look, l.recipe, recipe));
    all.works.iter().find(|(_, w)| next(w)).map(|(_, w)| w.firm)
}

/// One step more in a works that stands, as old as if it had always been there.
pub(crate) fn add(all: &mut Works, id: WorksId, recipe: RecipeId, build: BuildId, size: f64, key: Key, a_week: f64, look: &Look) {
    let town = all.works[id].town;
    let cost = cost::build(look, town, build, size).map_or(0.0, |b| b.coin);
    stand_up(all, id, recipe, build, size, 1, cost, None, Some(a_week), look);
    let luck = look.chance.who(key).why("how old it is on the first day");
    let Some(l) = all.works[id].lines.last_mut() else { return };
    for (p, worn) in l.worn.iter_mut().enumerate() { *worn = luck.nth(p as i64).unit() as f32 * 0.9; }
    l.year = (look.day.year() - luck.nth(-1).between(0.0, 60.0) as i32) as i16;
    l.skill = l.skill.max(0.8);
}

fn of(list: &[(GoodId, f64)], good: GoodId) -> f64 { list.iter().find(|x| x.0 == good).map_or(0.0, |x| x.1) }
