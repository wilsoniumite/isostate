//! What the player changes by hand among works. A works founded so is paid for by nobody;
//! from its first morning on it lives by the same rules as the others.

use crate::Works;
use crate::given::*;
use crate::memory::*;
// Also a line on the ground, in `base`. Here it is a plant.
use crate::memory::Line;
use crate::sums::*;
use crate::{machine, mend, mine};
use base::*;
use board::{EditWhat, Happening, Look, Thing, Tray, What};
use land::{GroundAct, PlotWant, SiteUse};

/// Makes a change that belongs to works. False where there was nothing of ours to change: a
/// works may never have been founded in this history, and then the player has to be told.
pub fn edit(all: &mut Works, look: &Look, what: &EditWhat, tray: &mut Tray) -> bool {
    match what {
        EditWhat::FoundWorks { at, recipe, size } => found(all, look, *at, *recipe, *size as f64, tray).is_some(),
        EditWhat::Close { thing: Thing::Works(id) } => all.shut(*id, look, tray),
        EditWhat::Close { thing: Thing::Firm(id) } => {
            let mut done = false;
            for w in all.firms.get(*id).map(|f| f.works.clone()).unwrap_or_default() { done |= all.shut(w, look, tray); }
            done
        }
        EditWhat::Close { thing: Thing::Site(site) } => on_site(all, *site).is_some_and(|id| all.shut(id, look, tray)),
        EditWhat::Rename { thing: Thing::Works(id), name } => {
            let Some(w) = all.works.get_mut(*id) else { return false };
            w.name.clone_from(name);
            w.touched = look.day;
            true
        }
        EditWhat::Rename { thing: Thing::Firm(id), name } => {
            let Some(f) = all.firms.get_mut(*id) else { return false };
            f.name.clone_from(name);
            f.touched = look.day;
            true
        }
        EditWhat::Clear { site, .. } => {
            // Only if it is one of ours. The ground is then free for whoever is next.
            let Some(id) = on_site(all, *site) else { return false };
            all.fold(id, None, look, tray);
            true
        }
        _ => false,
    }
}

fn on_site(all: &Works, site: SiteId) -> Option<WorksId> { all.works.iter().find(|(_, w)| w.site == Some(site) && !w.is_gone()).map(|(id, _)| id) }

/// None where things are missing in this history. Then the change does nothing.
fn found(all: &mut Works, look: &Look, at: Spot, recipe: RecipeId, size: f64, tray: &mut Tray) -> Option<()> {
    let facts = look.facts;
    // One that was closed by hand and is put there again is the same one, opened. Small ones that are counted together have no ground of their own, and
    // lie in the middle of their town.
    let is_here = |w: &Workplace| match w.site {
        Some(s) => look.land.sites.get(s).is_some_and(|s| s.edge.holds(at)),
        None => look.board.towns.get(w.town).is_some_and(|t| t.middle == at),
    };
    // A town may have several rows of one kind. Where more than one of them was closed all open, for nobody could say which is meant.
    let shut: Vec<WorksId> = all.works.iter().filter(|(_, w)| w.is_shut() && w.lines.iter().any(|l| l.recipe == recipe) && is_here(w)).map(|w| w.0).collect();
    if !shut.is_empty() {
        for id in shut { all.unshut(id, look, tray); }
        return Some(());
    }
    let r = facts.recipes.get(recipe).filter(|r| !r.makes.is_empty())?;
    let build = r.plant?;
    let b = &facts.builds[build];
    let by_tract = look.land.tract_at(at).and_then(|t| look.board.tracts.get(t)).and_then(|t| t.market);
    let nearest = || look.board.towns_alive().min_by(|a, b| a.1.middle.far(at).total_cmp(&b.1.middle.far(at))).map(|t| t.0);
    let town = by_tract.or_else(nearest)?;
    let size = size.clamp(b.sizes[0].max(1e-6), b.sizes[1].max(b.sizes[0]).max(1e-6));
    // Falling water wants a valley: the best one near the spot that was pointed at.
    let dam = if crate::water::is_dam(look, recipe, build) { Some(crate::water::valley_by_hand(look, town, at)?) } else { None };
    let at = dam.as_ref().map_or(at, |d| d.lake.gate);
    let key = key_of("by hand").and(look.day.0 as i64 as u64).and(at.x as u32 as u64).and(at.y as u32 as u64);
    let temper = crate::found::temper(look, key);
    // The list of what is gone is made anew when everybody acts, and changes by hand come before that: in a game that has just been opened it was empty, and a mine could be put where all ore had been dug.
    if r.digs.is_some() { all.dug = mine::Workings::of(all, look.land); }
    let lode = r.digs.and_then(|ore| {
        look.land.beds.iter().filter(|(_, l)| l.bed.ore == ore && l.edge.holds(at)).find_map(|(id, _)| mine::next_ore(look, id, at, all.dug.near(look, id, at))).map(|l| Working { open: mine::from_above(look, build), ..l })
    });
    // A mine without ore under it is a hole in the ground.
    if r.digs.is_some() && lode.is_none() { return None; }
    let firm = all.new_firm(town, key, temper, look, tray);
    let id = all.new_works(firm, town, r.main(), at, false, key, temper.habit, look, tray);
    let cost = cost::build(look, town, build, size).map_or(0.0, |x| x.coin);
    let w = &mut all.works[id];
    w.river = crate::water::river(look, at, look.given(&LEAT));
    w.road = crate::road::look_up(look, at, town, r.main());
    stand_up(all, id, recipe, build, size, 1, cost, lode, None, look);
    all.name_mine(id, look);
    first_of_its_kind(&mut all.works[id], build, size, look);
    match dam {
        Some(d) => {
            let town = Some(town);
            tray.ground(Party::Works(id), crate::tag::of(crate::tag::GROUND, 0), GroundAct::Take { holder: Party::Works(id), what: SiteUse::Works, edge: d.lake.dam, gate: d.lake.gate, level_m: d.lake.level_m, town });
            all.works[id].fills = Some((d.lake.edge, d.lake.level_m));
        }
        None => take_ground(all, id, at, size, recipe, build, look, tray),
    }
    tray.tell(Happening {
        day: look.day,
        what: What::ByHand,
        of: vec![Thing::Works(id), Thing::Town(town)],
        at: Some(at),
        said: Said::new("works.opened").with(Arg::Works(id)).with(Arg::Good(r.main())).with(Arg::Town(town)).with(Arg::Recipe(recipe)),
        because: Some(Said::new("works.why.by_hand")),
        weight: 1.0,
    });
    Some(())
}

/// Where nobody sells such a thing yet a new works has no customers on its first day, and gets the
/// coin that a founder would have put by to wait for them ([`Lean`]).
fn first_of_its_kind(w: &mut Workplace, build: BuildId, size: f64, look: &Look) {
    let here = good_line(look, w.town, w.good);
    if here.price.is_some() || here.next.is_some() { return; }
    let few = look.given(&SPARE);
    for l in &mut w.lines { (l.wished, l.runs) = (l.most(look.facts) * few, l.most(look.facts) * few); }
    if let Some(s) = w.shelf(w.good) { w.shelves[s].flow = 0.0; }
    let years = look.given(&FILLS);
    let coin = crate::prospect::crew_a_year(look, w.town, build, size) * years / 2.0;
    let first = w.gift.as_ref().map_or(0.0, |g| g.coin);
    w.lean = Some(Lean { coin: coin + first, years, since: Some(look.day) });
    if let Some(g) = &mut w.gift { g.coin += coin; }
}

/// Puts a plant into a works as if it had always stood there, or so many small ones that are
/// so large together, with coin and stock for the first weeks to come when its purse is open.
#[allow(clippy::too_many_arguments)]
pub fn stand_up(all: &mut Works, id: WorksId, recipe: RecipeId, build: BuildId, size: f64, count: u32, cost: f64, lode: Option<Working>, a_week: Option<f64>, look: &Look) {
    let facts = look.facts;
    let w = &mut all.works[id];
    if lode.is_some() { w.lode = lode; }
    let skill = town_skill(look, w.town, recipe);
    let mut line = Line::new(recipe, build, size, count, look.day.year(), cost, skill, mend::lasts_of(look, w.town, build, w.mind.patience));
    line.sky = cost::by_sky(look, w.at, recipe);
    // It was built for that way, and what is put there today has the machines that belong to it. What
    // stood in the old country has come to them as others have, since the first in its town did.
    if let Some(idea) = cost::newest(look.facts, &crate::taking::ideas_of(look, recipe, Some(build))) { w.takes_up(look, idea, 1.0); }
    let mut new = std::collections::BTreeMap::new();
    for h in look.facts.helpers.iter().filter(|h| known(look, w.town, &h.knows)) {
        let Some(idea) = cost::newest(look.facts, &h.knows) else { continue };
        let years = new.entry(idea).or_insert(0.0f64);
        *years = years.max(cost::all_had_for(look, &h.knows, w.town).unwrap_or(0.0));
    }
    for (idea, years) in new {
        let share = if a_week.is_some() { crate::taking::at_first(look, w.town, w.key, count, idea, years) } else { 1.0 };
        if share > 0.0 { w.takes_up(look, idea, share); }
    }
    line.wished = a_week.map_or(0.6 * line.most(facts), |runs| runs.min(line.most(facts)));
    line.runs = line.wished;
    if a_week.is_some() { line.lies_in(facts, look.day); }
    if a_week.is_some() {
        // As many of its kind burn each fuel as the plan has it.
        let fires = crate::sums::fires(look, w.town, recipe, size);
        let luck = look.chance.who(w.key).why("what its grate was built for").nth(w.lines.len() as i64);
        line.fuel = luck.pick(&fires.iter().map(|f| f.3).collect::<Vec<_>>()).map(|n| fires[n].0);
    }
    w.lines.push(line);
    let n = w.lines.len() - 1;
    // Twice, because only the first sum says which machines belong to it.
    for _ in 0..2 {
        if let Some((sum, fuel)) = reckon(&w.lines[n], w, look) {
            w.lines[n].sum = sum;
            w.lines[n].fuel = fuel;
            machine::as_ever(&mut w.lines[n]);
        }
    }
    let weeks = look.given(&FIRST_STOCK);
    all.opens(id, n, look);
    let w = &mut all.works[id];
    crate::week::set_out(w, look);
    // What it would keep by its own sum, which it goes by from the first market on, and something of the last lot that it bought: one has just been to
    // market and another goes tomorrow. When all of them began with the same four weeks nobody bought anything for a month. The spinners of 1950 sold no yarn for five
    // weeks, sent their hands home, and stood still in March with everybody who had lived by them.
    crate::stores::reckon(w, look);
    w.tight = 0.0;
    let luck = look.chance.who(w.key).why("when it last went to market").nth(n as i64);
    let runs = w.lines[n].wished;
    let takes = w.lines[n].sum.takes.clone();
    let stock: Vec<(GoodId, f64)> = takes.into_iter().filter(|(g, _)| !quick(&facts.goods[*g])).map(|(g, a)| {
        let Some(s) = w.shelf(g) else { return (g, a * runs * weeks * 0.5) };
        let usual = w.shelves[s].usual;
        let safe = crate::stores::stands(w, s, usual, look).weeks(1.0);
        (g, a * runs * (1.0 + safe + luck.who(facts.goods[g].key).unit() * crate::market_day::at_a_time(w, a * runs * usual, look)))
    }).collect();
    let l = &w.lines[n];
    let gift = w.gift.get_or_insert_with(Gift::default);
    gift.coin += (l.sum.gross * runs * weeks).max(1.0);
    for (g, much) in stock { put(&mut gift.goods, g, much); }
    let (main, sells) = (w.lines[n].main(facts), runs * w.lines[n].out(facts));
    if let Some(s) = w.shelf(main) { w.shelves[s].flow += sells; }
}

/// Stakes out ground for a works that is put there and not built. The answer is not
/// waited for: where it is refused the works stands without a place of its own.
#[allow(clippy::too_many_arguments)]
pub fn take_ground(all: &mut Works, id: WorksId, near: Spot, size: f64, recipe: RecipeId, build: BuildId, look: &Look, tray: &mut Tray) {
    take_free_ground(all, id, near, size, recipe, build, &|_| true, look, tray)
}

/// The same, where some of the ground is spoken for by those who have not staked it out yet.
#[allow(clippy::too_many_arguments)]
pub fn take_free_ground(all: &mut Works, id: WorksId, near: Spot, size: f64, recipe: RecipeId, build: BuildId, free: &dyn Fn(&Ring) -> bool, look: &Look, tray: &mut Tray) {
    let b = &look.facts.builds[build];
    let w = &mut all.works[id];
    // An old mine has its hole and its tip there already.
    let ground = (b.yard_m2 * size).max(w.lode.map_or(0.0, |l| mine::takes_m2(&l, look)));
    // A pit is where the ore comes up, and a mile off it lies deep.
    let far = crate::prospect::hands_come_from(look, w.town).max(4.0 * maths::sqrt((b.floor_m2 + b.yard_m2) * size));
    let at_the_ore = 4.0 * maths::sqrt(b.floor_m2 * size + ground);
    let want = |within_m: f64| PlotWant {
        floor_m2: b.floor_m2 * size,
        yard_m2: ground,
        steepest: b.steepest,
        weighs_t_m2: b.weighs_t_m2,
        on_water: None,
        over: w.lode.map(|l| l.bed),
        within_m,
    };
    let luck = look.luck(w.key, "ground by hand");
    let bed = w.lode.map(|l| l.bed);
    // Close by first: nobody walks over the hill to his work while there is ground at the gate.
    let tries = bed.map(|_| at_the_ore).into_iter().chain([0.15, 0.4, 1.0].map(|share| far * share));
    let suits = |p: &land::Plot| free(&p.edge) && mine::is_there(look, bed, recipe, p.gate, all.dug.near_of(look, w.lode, p.gate));
    let Some(plot) = tries.into_iter().find_map(|within_m| look.land.plots(near, &want(within_m), look.facts, luck).into_iter().find(|p| suits(p))) else { return };
    let what = match w.lode {
        Some(l) if l.open => SiteUse::Pit,
        Some(_) => SiteUse::Mine,
        None => SiteUse::Works,
    };
    w.at = plot.gate;
    tray.ground(Party::Works(id), crate::tag::of(crate::tag::GROUND, 0), GroundAct::Take { holder: Party::Works(id), what, edge: plot.edge, gate: plot.gate, level_m: plot.work.level_m, town: Some(w.town) });
}
