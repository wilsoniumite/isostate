//! What stands under one roof on the first day, and what belongs to one firm.
//!
//! Who has a use for what is said by the plan of the first day ([`Users`]).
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

/// By good: which plants of the old country use it up in a usual year, and how much of all that is used
/// that is. What homes, farms and builders take is nobody's here.
#[derive(Default)]
pub(crate) struct Users { by_plant: Vec<Vec<(RecipeId, f64)>>, all: Vec<f64> }

impl Users {
    pub fn of(look: &Look, opening: &board::Opening) -> Users {
        let goods = look.facts.goods.len();
        let mut u = Users { by_plant: vec![Vec::new(); goods], all: vec![0.0; goods] };
        for year in &opening.year {
            for (g, n) in &year.uses { u.all[g.index()] += n.0; }
            for w in year.work.iter().filter(|w| matches!(w.place, board::WorkPlace::Plant { .. })) {
                for (g, n) in &w.takes {
                    let list = &mut u.by_plant[g.index()];
                    match list.iter_mut().find(|x| x.0 == w.recipe) { Some(x) => x.1 += n * w.runs.0, None => list.push((w.recipe, n * w.runs.0)) }
                }
            }
        }
        u
    }

    /// Does nearly all that there is of a good go into what this one plant makes?
    fn goes_only_into(&self, look: &Look, good: GoodId, to: RecipeId) -> bool {
        let (Some(list), Some(all)) = (self.by_plant.get(good.index()), self.all.get(good.index())) else { return false };
        // By what is made of it: two ways of making iron are one customer.
        let main = look.facts.recipes[to].main();
        let takes: f64 = list.iter().filter(|x| look.facts.recipes[x.0].main() == main).map(|x| x.1).sum();
        *all > 0.0 && list.iter().any(|x| x.0 == to) && takes >= all * (1.0 - look.given(&FEW_OTHERS))
    }

    /// Does what the one makes go into the other, and hardly anywhere else?
    fn are_steps(&self, look: &Look, a: RecipeId, b: RecipeId) -> bool {
        let goes = |from: RecipeId, to: RecipeId| self.goes_only_into(look, look.facts.recipes[from].main(), to);
        goes(a, b) || goes(b, a)
    }
}

/// The works of a town under whose roof a step belongs.
pub(crate) fn host(all: &Works, users: &Users, look: &Look, town: TownId, recipe: RecipeId) -> Option<WorksId> {
    let facts = look.facts;
    if !facts.recipes[recipe].joins || facts.recipes[recipe].digs.is_some() { return None; }
    let fits = |w: &crate::memory::Workplace| {
        w.town == town && !w.small && w.lode.is_none() && w.lines.iter().all(|l| l.recipe != recipe) && w.lines.iter().any(|l| facts.recipes[l.recipe].joins && users.are_steps(look, l.recipe, recipe))
    };
    all.works.iter().find(|(_, w)| fits(w)).map(|(id, _)| id)
}

/// The firm of a town that has the step before or after this one, whether they share a roof or not.
pub(crate) fn firm_of(all: &Works, users: &Users, look: &Look, town: TownId, recipe: RecipeId) -> Option<FirmId> {
    let next = |w: &crate::memory::Workplace| w.town == town && !w.small && w.lines.iter().any(|l| users.are_steps(look, l.recipe, recipe));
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

