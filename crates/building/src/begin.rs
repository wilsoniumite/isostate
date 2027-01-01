//! From a plan to a project: its place, its outline, its bill. And the same again when the
//! first place is refused.

use crate::account::Account;
use crate::bill::{self, Drawn};
use crate::ground::{self, Ground, Stake};
use crate::names::Named;
use crate::project::{Also, Phase, Project, Reckons};
use crate::{Building, given, links, prices, promote, roads, stretch, water};
use base::*;
use board::{Call, Look, Plan, ProjectWhat, Tray};
use facts::{Build, BuildKind, Medium};
use land::{GroundWork, Plot, PlotWant, SiteUse, Waterside};
use market::Habit;
use ways::{LineAsk, LinePlan};

/// What a plan of this part's own brings beyond what a [`Plan`] can say.
#[derive(Clone, Debug, Default)]
pub struct Extra {
    pub also: Vec<Also>,
    pub toll: [Price; 2],
    pub instead_of: Option<LinkId>,
    /// By what measure it was founded.
    pub reckons: Option<Reckons>,
}

/// About how far a town reaches from its middle.
pub fn radius_m(look: &Look, town: TownId) -> f64 {
    look.board.towns.get(town).map_or(100.0, |t| maths::sqrt(t.built_m2.max(30_000) as f64 / maths::PI))
}

/// The build a project mainly is, and how much of it.
pub fn main_part(look: &Look, what: &ProjectWhat) -> Option<(BuildId, f64)> {
    Some(match what {
        ProjectWhat::Plant { build, size, .. } => (*build, *size as f64),
        ProjectWhat::Homes { build, count, storeys, .. } | ProjectWhat::Farmhouse { build, count, storeys, .. } => {
            // The facts give a house at the middle of its storeys, and more of them are more
            // of the same.
            let b = look.facts.builds.get(*build)?;
            let (lo, hi) = (b.storeys[0].max(1) as f64, b.storeys[1].max(b.storeys[0]).max(1) as f64);
            (*build, *count as f64 * (*storeys).max(1) as f64 / ((lo + hi) / 2.0))
        }
        ProjectWhat::Public { build, size } => (*build, *size as f64),
        ProjectWhat::Ground { build, m2, .. } => {
            // By the hectare, or by the metre of a bank so many metres wide.
            let wide = look.facts.builds.get(*build)?.floor_m2;
            (*build, if wide > 0.0 { *m2 as f64 / wide } else { *m2 as f64 / 10_000.0 })
        }
        ProjectWhat::Dam { build, reach, along_m, high_m, .. } => (*build, water::dam_size(look, *build, *reach, *along_m as f64, *high_m as f64)?),
        ProjectWhat::Net { build, km, .. } => (*build, *km as f64 * 1000.0),
        ProjectWhat::Bore { deep_m, .. } => (Named::of(look.facts).borehole?, *deep_m as f64),
        ProjectWhat::Way { .. } => return None,
    })
}

/// The whole bill, stage by stage, at the prices of today.
pub fn draw(look: &Look, town: TownId, plan: &Plan, also: &[Also]) -> Option<Drawn> {
    let mut all = Drawn::default();
    let patience = cost::patience_of(look, plan.for_whom);
    if let ProjectWhat::Way { line, lanes, .. } = &plan.what {
        // Another track beside the one that lies there is one track; and where rails lie already,
        // wires over them are all that an electric railway wants.
        let under: Vec<&ways::Link> = stretch::lies_under(look, line).into_iter().map(|l| &look.ways.links[l]).collect();
        let same = under.iter().filter(|l| l.kind == line.kind).map(|l| l.lanes).min().filter(|_| under.iter().all(|l| l.kind == line.kind));
        let had = under.first().map(|l| l.kind).filter(|_| same.is_none());
        all.add(bill::way(look, town, line, lanes.saturating_sub(same.unwrap_or(0)).max(1), had)?);
    } else {
        if let Some(p) = &plan.plot { all.add(bill::earth(look, town, &p.work)); }
        let (build, size) = main_part(look, &plan.what)?;
        if let ProjectWhat::Plant { deep_m, .. } = &plan.what { all.add(bill::shaft(look, town, build, size, *deep_m as f64)?); }
        let mut built = bill::built(look, town, build, size, patience)?;
        if let ProjectWhat::Dam { main_m, .. } = &plan.what && let Some(pipe) = main_pipe(look).filter(|_| *main_m > 0.0) { all.add(bill::built(look, town, pipe, *main_m as f64, patience)?); }
        if let ProjectWhat::Plant { onto: Some(works), rooms, .. } = &plan.what { spare_walls(look, town, *works, build, size, *rooms, &mut built); }
        all.add(built);
    }
    for (n, a) in also.iter().enumerate() {
        let from = all.stages.len();
        all.add(beside(look, town, a, patience)?);
        // The station rises while the rails are laid, and not when the last of them lies.
        all.stages[from..].iter_mut().for_each(|s| s.place = n as u8 + 1);
    }
    // What it is thought to cost is what whoever builds it will say it costs on the day he adds up what he
    // needs: each good at what it has usually gone for, each hour at its wage. With the bill at one price
    // and the purse at another every line lacked a tenth of its coin before the first spade, and waited
    // for years for somebody to lend that.
    all.coin = all.stages.iter().map(|s| s.coin(look, town)).sum();
    Some(all)
}

/// What stands beside the main thing, with its earth and its pipe.
fn beside(look: &Look, town: TownId, a: &Also, patience: f64) -> Option<Drawn> {
    let mut all = bill::earth(look, town, &a.plot.work);
    all.add(bill::built(look, town, a.build, a.size, patience)?);
    if let Some(pipe) = main_pipe(look).filter(|_| a.main_m > 0.0) { all.add(bill::built(look, town, pipe, a.main_m, patience)?); }
    Some(all)
}

/// Of the pounds that a line comes to ([`whole`]), those for some of the stations, yards and basins at its ends, with their ground.
pub fn at_its_ends<'a>(look: &Look, town: TownId, also: impl Iterator<Item = &'a Also>) -> f64 {
    let patience = cost::patience_of(look, Party::Nobody);
    let one = |a: &Also| {
        let built: f64 = beside(look, town, a, patience)?.stages.iter().map(|s| s.coin(look, town)).sum();
        Some(built + ground::price(look, town, std::slice::from_ref(&a.plot.work), Party::Nobody, true)?.0)
    };
    also.filter_map(one).sum()
}

/// The pipe that leads a town its water: what the good that is lifted out of a river is laid as.
fn main_pipe(look: &Look) -> Option<BuildId> { look.facts.build("water_main_metre") }

/// What goes into walls that stand empty needs none of its own: their part comes off the bill, as
/// far as there is floor for it. So it is with what is put into hired `rooms`.
fn spare_walls(look: &Look, town: TownId, works: WorksId, build: BuildId, size: f64, rooms: bool, drawn: &mut Drawn) {
    let (Some(w), b) = (look.board.works.get(works), &look.facts.builds[build]) else { return };
    let needs = board::indoors_m2(b, size);
    if w.walls.is_empty() && !rooms || needs <= 0.0 { return; }
    let stays = if rooms { 0.0 } else { 1.0 - (w.free_m2(look.facts) / needs).min(1.0) };
    for s in drawn.stages.iter_mut().filter(|s| b.parts.iter().any(|p| p.shell && p.name == s.name)) {
        drawn.coin -= crate::links::price_of(look, town, s) * (1.0 - stays);
        for x in s.goods.iter_mut().chain(&mut s.wear) { x.1 *= stays; }
        for x in s.hours.iter_mut().chain(&mut s.by_hand) { x.1 *= stays; }
        s.weeks = (s.weeks * stays).max(0.5);
    }
    drawn.stages.retain(|s| !s.goods.is_empty() && s.goods.iter().any(|g| g.1 >= bill::UNIT) || s.hours.iter().any(|h| h.1 > 0.0));
    drawn.coin = drawn.coin.max(0.0);
}

/// Pounds for all of it, ground and owners too, and pounds a year to keep it up. None where
/// it cannot be built, or somebody will not sell.
pub fn whole_cost(look: &Look, plan: &Plan, also: &[Also]) -> Option<(f64, f64, f64)> { whole(look, plan, also).map(|w| (w.coin, w.upkeep, w.weeks)) }

/// What something comes to.
pub struct Whole {
    pub coin: f64,
    pub upkeep: f64,
    pub weeks: f64,
    /// Of the coin, what has to be there before the first spade: the ground, and the work of the first half year ([`Project::to_begin`]).
    pub first: f64,
}

pub fn whole(look: &Look, plan: &Plan, also: &[Also]) -> Option<Whole> {
    let (_, _, works) = lay_out(look, plan, also)?;
    let drawn = draw(look, plan.town, plan, also)?;
    let (pays, court) = asks(look, plan, &works)?;
    let weeks = bill::weeks_left(&drawn.stages);
    let coin = drawn.coin + pays;
    let takes = crate::stages::Stages::from(drawn.stages).takes_in(look.given(&given::COVERED));
    let goods: f64 = takes.goods.iter().map(|(g, n)| prices::good(look, plan.town, *g).unwrap_or(0.0) * n).sum();
    let hands: f64 = takes.hours.iter().map(|(t, h)| prices::hour(look, plan.town, *t) * h).sum();
    let first = pays * if court { 1.0 + look.given(&given::COURT_COSTS) } else { 1.0 } + goods + hands;
    Some(Whole { coin, upkeep: drawn.upkeep, weeks, first: first.min(coin) })
}

/// What everybody asks who stands where a plan is to go, and whether it takes a court. None
/// where somebody will not sell. Ground that carts have always gone over is another matter:
/// whoever has the field beside it is paid for what the road takes, and has no say.
pub fn asks(look: &Look, plan: &Plan, works: &[GroundWork]) -> Option<(f64, bool)> {
    match &plan.what {
        ProjectWhat::Way { line, .. } if line.in_place => Some((ground::right_of_way(look, plan.town, works, plan.for_whom), false)),
        what => ground::price(look, plan.town, works, plan.for_whom, matches!(what, ProjectWhat::Way { .. })),
    }
}

/// Under what name the ground of something is entered.
pub fn site_use(look: &Look, build: BuildId, recipes: &[RecipeId]) -> SiteUse {
    let named = Named::of(look.facts);
    let Some(b) = look.facts.builds.get(build) else { return SiteUse::Works };
    if named.is_station(build) { return SiteUse::Station; }
    if named.is_harbour(build) { return SiteUse::Harbour; }
    match b.kind {
        BuildKind::Public if b.floor_m2 <= 0.0 => SiteUse::Park,
        BuildKind::Public | BuildKind::WayPiece | BuildKind::Net => SiteUse::Public(build),
        BuildKind::Farm => SiteUse::Farm,
        BuildKind::Mine => {
            // Whoever digs from the grass down opens a hole; a shaft or a well does not.
            let from_the_top = recipes.iter().filter_map(|r| look.facts.recipes.get(*r)).any(|r| {
                r.digs.is_some() && [0.6, 0.2, 0.05, 0.01, 0.001].iter().any(|grade| facts::load::suits(r, 1.0, *grade)) && !facts::load::suits(r, 400.0, 0.2)
            });
            if from_the_top { SiteUse::Pit } else { SiteUse::Mine }
        }
        BuildKind::Plant | BuildKind::Home | BuildKind::Shop | BuildKind::Office | BuildKind::Water => SiteUse::Works,
    }
}

/// Plots near a spot with what their ground comes to in pounds, earth and owners together.
/// Those that cannot be had are left out.
#[allow(clippy::too_many_arguments)]
pub fn plots(look: &Look, town: TownId, b: &Build, size: f64, near: Spot, within_m: f64, on_water: bool, over: Option<BedId>, mine: Party, luck: Chance) -> Vec<(f64, Plot)> {
    plots_by(look, town, b, size, near, within_m, on_water.then_some(Waterside::Any), over, mine, luck)
}

/// The same for whoever knows by which water.
#[allow(clippy::too_many_arguments)]
fn plots_by(look: &Look, town: TownId, b: &Build, size: f64, near: Spot, within_m: f64, on_water: Option<Waterside>, over: Option<BedId>, mine: Party, luck: Chance) -> Vec<(f64, Plot)> {
    let want = PlotWant {
        floor_m2: b.floor_m2 * size,
        yard_m2: b.yard_m2 * size,
        steepest: b.steepest,
        weighs_t_m2: b.weighs_t_m2,
        on_water,
        over,
        within_m,
        mine: Some(mine),
    };
    look.land
        .plots(near, &want, look.facts, luck)
        .into_iter()
        .filter_map(|p| {
            let (clear, _) = ground::price(look, town, std::slice::from_ref(&p.work), mine, false)?;
            Some((clear + cost::ground(look, town, &p.work).coin, p))
        })
        .collect()
}

fn cheapest(plots: Vec<(f64, Plot)>) -> Option<Plot> {
    plots.into_iter().min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.gate.cmp(&b.1.gate))).map(|p| p.1)
}

/// The kind of water that a quay would open on to. None where no boat comes.
pub fn water_at(look: &Look, gate: Spot) -> Option<WayKindId> { look.ways.water_beside(gate).map(|l| look.ways.links[l].kind) }

/// A place for what was asked for without one, or whose place is gone.
fn seek(look: &Look, town: TownId, plan: &Plan, key: Key, tries: i64) -> Option<Plot> {
    let (build, size, over) = match &plan.what {
        ProjectWhat::Plant { build, size, lode, .. } => (*build, *size as f64, *lode),
        ProjectWhat::Public { build, size } => (*build, *size as f64, None),
        _ => return None,
    };
    let b = look.facts.builds.get(build)?;
    let near = plan
        .plot
        .as_ref()
        .map(|p| p.edge.middle())
        .or_else(|| over.and_then(|o| look.land.beds.get(o)).map(|l| l.edge.middle()))
        .or_else(|| look.board.towns.get(town).map(|t| t.middle))?;
    let within = radius_m(look, town) + 1200.0 * (1.0 + tries as f64);
    let quay = Named::of(look.facts).is_harbour(build);
    // A mill that was to stand on the bank of a river is turned by that one, and by no other.
    let river = || plan.plot.as_ref().filter(|_| over.is_none() && b.kind == BuildKind::Plant).and_then(|p| look.land.river_along(&p.edge));
    let on_water = if quay { Some(Waterside::Any) } else { river().map(|r| Waterside::Rivers(vec![r])) };
    let mut found = plots_by(look, town, b, size, near, within, on_water, over, plan.for_whom, look.luck(key, "which plot").nth(tries));
    if quay {
        // It was reckoned for the boats of one water, and on another it is no use to them.
        let meant = plan.plot.as_ref().and_then(|p| water_at(look, p.gate));
        found.retain(|(_, p)| water_at(look, p.gate).is_some_and(|kind| meant.is_none_or(|m| m == kind)));
    }
    if let Some(bed) = over { found.retain_mut(|(coin, p)| dug_from(look, town, plan, bed, p.gate).map(|shaft| *coin += shaft).is_some()); }
    cheapest(found)
}

/// Pounds to sink what is planned down to a bed from another spot than the one that was thought of. None where the bed lies so deep
/// that this way of digging wins nothing. A bed that comes to the surface here is 300 metres down some kilometres on, and rows
/// of small coal pits were put there, over ore that nobody could reach with a spade.
fn dug_from(look: &Look, town: TownId, plan: &Plan, bed: BedId, at: Spot) -> Option<f64> {
    let ProjectWhat::Plant { build, size, recipes, .. } = &plan.what else { return Some(0.0) };
    let lode = look.land.beds.get(bed)?;
    let deep = look.land.lode_top_m(bed, at)?;
    let rich = lode.next()?.1;
    let digs = recipes.iter().map(|r| &look.facts.recipes[*r]).any(|r| facts::load::suits(r, deep, rich));
    if digs { cost::shaft(look, town, *build, *size as f64, deep).map(|b| b.coin) } else { None }
}

/// A plan has got its plot, and its shaft goes down to where the bed lies there.
fn dig_there(look: &Look, plan: &mut Plan) {
    if let (ProjectWhat::Plant { lode: Some(bed), deep_m, .. }, Some(plot)) = (&mut plan.what, &plan.plot) && let Some(top) = look.land.lode_top_m(*bed, plot.gate) { *deep_m = top as f32; }
}

/// Outlines, lakes and everybody who stands there.
type LaidOut = (Vec<Stake>, Vec<(u32, Ring, f32)>, Vec<GroundWork>);

pub(crate) fn lay_out(look: &Look, plan: &Plan, also: &[Also]) -> Option<LaidOut> {
    let mut stakes = Vec::new();
    let mut floods = Vec::new();
    let mut works = Vec::new();
    let stake = |p: &Plot, what: SiteUse, grows: Option<SiteId>| Stake { what, edge: p.edge.clone(), gate: p.gate, level_m: p.work.level_m, site: None, for_now: false, grows, stood: false };
    match &plan.what {
        ProjectWhat::Plant { build, size, recipes, onto, .. } => {
            if let Some(p) = &plan.plot {
                // It grows round its own yard. A plot found elsewhere, because a neighbour has built there meanwhile, is a second one beside that: it was once entered as the yard itself, which moved there, and
                // a gasworks of 1917 stood on open field while its thirty square metres lay under a shed three kilometres away.
                let round_it = |s: &SiteId| look.land.sites.get(*s).is_some_and(|s| s.gone.is_none() && p.edge.holds(s.edge.middle()));
                let grows = onto.and_then(|w| look.board.works.get(w)).and_then(|w| w.site).filter(round_it);
                stakes.push(stake(p, site_use(look, *build, recipes), grows));
                works.push(p.work.clone());
                // A works that is a dam has its lake behind it, and that land is bought first.
                if let Some(lake) = water::behind_a_works(look, *build, p) {
                    works.push(drowned(look, &lake.edge));
                    works.push(lake.beyond_the_bill(look, *size as f64));
                    floods.push((0, lake.edge, lake.level_m));
                }
            }
        }
        ProjectWhat::Public { build, .. } => {
            if let Some(p) = &plan.plot {
                stakes.push(stake(p, site_use(look, *build, &[]), None));
                works.push(p.work.clone());
            }
        }
        ProjectWhat::Homes { .. } | ProjectWhat::Farmhouse { .. } => works.extend(plan.plot.iter().map(|p| p.work.clone())),
        ProjectWhat::Way { line, .. } => {
            if !line.in_place {
                let yards: Vec<Ring> = also.iter().map(|a| a.plot.edge.clone()).collect();
                stakes = ground::stakes_along(look, line, &yards);
                works.push(line.work.clone());
                works.push(ground::crossed(look, line));
            } else {
                works.push(ground::under_a_track(look, line));
            }
        }
        ProjectWhat::Dam { reach, along_m, high_m, .. } => {
            let lake = cost::lake(look.land, *reach, Some(*along_m as f64), *high_m as f64)?;
            let (s, w) = dam(look, &lake);
            stakes.push(s);
            works.push(lake.beyond_the_bill(look, lake.m3 / 1.0e6));
            floods.push((0, lake.edge, lake.level_m));
            works.extend(w);
        }
        ProjectWhat::Ground { .. } | ProjectWhat::Net { .. } | ProjectWhat::Bore { .. } => {}
    }
    for a in also {
        works.push(a.plot.work.clone());
        if let Some((edge, level)) = &a.lake {
            floods.push((stakes.len() as u32, edge.clone(), *level));
            works.push(drowned(look, edge));
        }
        stakes.push(stake(&a.plot, a.what, None));
    }
    Some((stakes, floods, works))
}

fn dam(look: &Look, lake: &cost::Lake) -> (Stake, Vec<GroundWork>) {
    let s = Stake { what: SiteUse::Reservoir, edge: lake.dam.clone(), gate: lake.gate, level_m: lake.level_m, site: None, for_now: false, grows: None, stood: false };
    let at_dam = GroundWork { clears: look.land.clears(&lake.dam), ..GroundWork::default() };
    (s, vec![at_dam, drowned(look, &lake.edge)])
}

/// Everybody whose land will be under water, and the roads over it.
pub fn drowned(look: &Look, lake: &Ring) -> GroundWork {
    GroundWork { clears: look.land.clears(lake), ..GroundWork::default() }
}

/// Years the parts of a thing last, taken together. Nobody reckons further than a lifetime.
fn life(look: &Look, what: &ProjectWhat, made_of: &[(String, facts::Made)]) -> f64 {
    let years = look.given(&given::RECKONS);
    main_part(look, what).and_then(|(b, _)| bill::life(look, b, made_of, years * 1.5)).unwrap_or(years)
}

fn make(look: &Look, id: ProjectId, key: Key, mut plan: Plan, extra: Extra) -> Result<Project, Said> {
    let town = plan.town;
    if !prices::stands(look, town) { return Err(Said::new("building.why.no_town")); }
    if matches!(&plan.what, ProjectWhat::Net { streets, .. } if streets.is_empty()) { return Err(Said::new("building.why.no_street")); }
    // What goes under the roof of a works that stands has its ground already.
    let under_a_roof = matches!(plan.what, ProjectWhat::Plant { onto: Some(_), .. });
    let on_the_farms = matches!(plan.what, ProjectWhat::Plant { build, .. } if Some(build) == Named::of(look.facts).farmyard);
    if plan.plot.is_none() && !under_a_roof && !on_the_farms && matches!(plan.what, ProjectWhat::Plant { .. } | ProjectWhat::Public { .. }) {
        plan.plot = seek(look, town, &plan, key, 0);
        if plan.plot.is_none() { return Err(Said::new("building.why.no_ground")); }
        dig_there(look, &mut plan);
    }
    let (stakes, floods, works) = lay_out(look, &plan, &extra.also).ok_or_else(|| Said::new("building.why.no_ground"))?;
    let drawn = draw(look, town, &plan, &extra.also).ok_or_else(|| Said::new("building.why.not_known"))?;
    // What an owner wants is asked again on the day it is staked. Somebody who will not
    // sell today is no reason to stop here.
    let (pays, needs_court) = asks(look, &plan, &works).unwrap_or((0.0, false));
    Ok(assemble(look, id, key, plan, extra, (stakes, floods, works), (pays, needs_court), drawn))
}

/// Something the player puts there: no bill, no purse and nobody to ask.
pub fn by_hand(look: &Look, id: ProjectId, key: Key, plan: Plan, also: Vec<Also>) -> Project {
    let laid_out = but_for_the_line(lay_out(look, &plan, &also).unwrap_or_default());
    // Nobody is asked, and still whatever stands in its way has to go. A railway of 1874 was once laid through nineteen works and eleven streets that way, and as they stood on its ground none of it was ever
    // entered as its own: for seventy years people went on building on the rails.
    assemble(look, id, key, plan, Extra { also, ..Extra::default() }, laid_out, (0.0, false), Drawn::default())
}

/// The same for a way that was laid before anybody can remember, with its toll.
pub fn of_old(look: &Look, id: ProjectId, key: Key, plan: Plan, extra: Extra) -> Project {
    let (stakes, floods, _) = but_for_the_line(lay_out(look, &plan, &extra.also).unwrap_or_default());
    assemble(look, id, key, plan, extra, (stakes, floods, Vec::new()), (0.0, false), Drawn::default())
}

/// The ground of a line that is laid in a day is entered when it is there, and nothing has to be held for it before. Without those stakes a dam has another number among the others,
/// and its lake goes by that.
fn but_for_the_line((stakes, mut floods, works): LaidOut) -> LaidOut {
    for f in &mut floods { f.0 -= stakes.iter().take(f.0 as usize).filter(|s| s.for_now).count() as u32; }
    (stakes.into_iter().filter(|s| !s.for_now).collect(), floods, works)
}

#[allow(clippy::too_many_arguments)]
fn assemble(look: &Look, id: ProjectId, key: Key, plan: Plan, extra: Extra, (stakes, floods, works): LaidOut, (pays, needs_court): (f64, bool), drawn: Drawn) -> Project {
    let luck = look.chance.who(key).why("how a builder reckons");
    let mut habit = Habit::draw(look.givens, luck, cost::patience_of(look, plan.for_whom), look.given(&given::PATIENCE_SPREAD));
    if let Some(r) = extra.reckons { habit.patience = r.patience; }
    let years = life(look, &plan.what, &drawn.made_of);
    Project {
        id,
        key,
        town: plan.town,
        since: look.day,
        phase: Phase::Opening,
        asked: look.day,
        moved: look.day,
        purse: None,
        yard: None,
        habit,
        grows: extra.reckons.map_or(0.0, |r| r.grows),
        beside: extra.reckons.map_or(0.0, |r| r.beside),
        uses: extra.reckons.map_or([0.0; 2], |r| r.uses),
        doing: Vec::new(),
        rested: Vec::new(),
        in_hand: Default::default(),
        jobs: Default::default(),
        ground: Ground { works, pays, needs_court, ..Ground::default() },
        stakes,
        floods,
        bill: drawn.coin + pays,
        upkeep: drawn.upkeep,
        years,
        stages: drawn.stages.into(),
        made_of: drawn.made_of,
        rather: drawn.rather,
        spent: Coin::NONE,
        unforeseen: Default::default(),
        paid_in: Coin::NONE,
        at_home: Coin::NONE,
        risen: None,
        low_since: None,
        used: Vec::new(),
        hours: 0.0,
        top_hands: 0.0,
        debts: 0.0,
        why: None,
        halted: false,
        must: None,
        nodes: [None, None],
        link: None,
        links: Vec::new(),
        toll: extra.toll,
        instead_of: extra.instead_of,
        cut: Vec::new(),
        over: None,
        fresh: true,
        also: extra.also,
        plan,
    }
}

/// How far from the first building at an end of a line the second is looked for.
pub const BESIDE_M: f64 = 600.0;

/// So many places for a station or a quay are tried before a line is given up.
const QUAYS: i64 = 4;
/// And each so far from the one before.
pub const SHUNS_M: f64 = 300.0;

/// Other places for whatever stands at the ends of a line, and the line between them. Without a
/// line only the places. False when no line leads from the one to the other. It keeps away from
/// where it was tried in vain.
fn ends_again(look: &Look, p: &mut Project, tries: i64, shuns: &[Spot]) -> bool {
    let named = Named::of(look.facts);
    let medium = match &p.plan.what { ProjectWhat::Way { line, .. } => look.facts.way_kinds.get(line.kind).map(|k| k.medium), _ => None };
    let is_canal = medium == Some(Medium::Canal);
    // First whatever stands beside it, since rails end at the gate of their station.
    let luck = look.luck(p.key, "which plot for a station").nth(tries);
    let beside = p.plan.plot.as_ref().map(|m| m.gate);
    let mut gates: [Option<Spot>; 2] = [None, None];
    let mut without: Vec<usize> = Vec::new();
    // What has its place already: nothing of a line stands on another part of it.
    let mut placed: Vec<Ring> = Vec::new();
    for (i, a) in p.also.iter_mut().enumerate() {
        if a.lake.is_some() { continue; }
        // The rails go to the first thing at an end. What else belongs to that end, a goods
        // yard, stands beside it and not where it was to stand before.
        let first = a.end.and_then(|e| gates.get(e as usize).copied().flatten());
        if let Some(b) = look.facts.builds.get(a.build) {
            // The quay of a canal brings its own water.
            let water = named.is_harbour(a.build) && !is_canal;
            let near = first.or(beside).unwrap_or(a.plot.edge.middle());
            let within = if first.is_some() { BESIDE_M } else { 1500.0 };
            let mut all = plots(look, a.town, b, a.size, near, within, water, None, p.plan.for_whom, luck.nth(i as i64));
            // Nobody drives over a runway, wherever it comes to lie.
            if medium == Some(Medium::Air) { all.retain(|(_, p)| !promote::is_crossed(look, &p.edge)); }
            all.retain(|(_, p)| !placed.iter().any(|r| r.overlaps(&p.edge)));
            let new = all.iter().filter(|(_, p)| !shuns.iter().any(|s| s.far(p.gate) < SHUNS_M)).cloned().collect::<Vec<_>>();
            match cheapest(if new.is_empty() { all } else { new }) {
                Some(plot) => a.plot = plot,
                // Room for the platforms and none for the goods yard: then without it, unless
                // its old place is near enough.
                None => if first.is_some_and(|gate| a.plot.gate.far(gate) > BESIDE_M) || placed.iter().any(|r| r.overlaps(&a.plot.edge)) { without.push(i); },
            }
        }
        if let Some(gate) = a.end.and_then(|e| gates.get_mut(e as usize)) { gate.get_or_insert(a.plot.gate); }
        if !without.contains(&i) { placed.push(a.plot.edge.clone()); }
    }
    let mut i = 0;
    p.also.retain(|_| {
        i += 1;
        !without.contains(&(i - 1))
    });

    if let ProjectWhat::Way { line, lanes, ends } = &p.plan.what {
        let ends = [gates[0].unwrap_or(ends[0]), gates[1].unwrap_or(ends[1])];
        let brings = p.plan.a_year.to_f64().0 * maths::annuity(p.patience(), look.given(&given::RECKONS));
        let km = (line.length_m / 1000.0).max(0.1);
        // A road that was to keep clear of the houses does so wherever else it lies.
        let clear = medium == Some(Medium::Road) && roads::houses_along(look, &line.line, line.length_m).is_empty();
        let around = line.line.bounds().grown(1000.0);
        let shuns = if clear { look.ways.links_in(&around, look.day).into_iter().filter(|l| !look.ways.links[*l].among.is_empty()).collect() } else { Vec::new() };
        let ask = LineAsk {
            rough: false,
            shuns,
            kind: line.kind,
            from: ends[0],
            via: line.via.clone(),
            to: ends[1],
            // What it brings says nothing of what a detour costs those who go there. As long as it stood for that, a railway that lost its
            // place to a barn came back with tunnels under every hill, at eight times its bill, and was given up.
            use_km: if p.uses[0] > 0.0 { p.uses[0] } else { brings / km },
            use_m_up: if p.uses[0] > 0.0 { p.uses[1] } else { brings / km / 25.0 },
            // As it was looked for the first time: along the old track where there is one.
            reuse: look.facts.way_kinds.get(line.kind).is_some_and(|k| matches!(k.medium, Medium::Road | Medium::Rail)),
            // What nobody expects to bring anything is wanted for itself.
            most: if brings > 0.0 { brings } else { f64::INFINITY },
            known: roads::known_builds(look, p.town),
        };
        let seen = cost::Prices::new(*look, p.town);
        let Some(new) = look.ways.find_line(look.land, look.facts, &ask, &seen).filter(|new| !new.on.iter().any(|id| links::is_anothers_to_better(look, *id, new.kind))) else { return false };
        p.plan.what = ProjectWhat::Way { lanes: *lanes, ends, line: Box::new(new) };
    }
    true
}

/// Another place for a project that was refused its first. False when there is none.
pub fn find_place_again(look: &Look, p: &mut Project) -> bool {
    let tries = p.ground.tries as i64;
    match &p.plan.what {
        ProjectWhat::Plant { .. } | ProjectWhat::Public { .. } => {
            let Some(plot) = seek(look, p.town, &p.plan, p.key, tries) else { return false };
            p.plan.plot = Some(plot);
            dig_there(look, &mut p.plan);
        }
        ProjectWhat::Homes { street: None, .. } => {
            // Without the plot it goes on from the edge of the town.
            p.plan.plot = None;
            return true;
        }
        // A road is made where it lies or not at all.
        ProjectWhat::Way { line, .. } if !line.in_place => {}
        _ => return false,
    }

    // A quay can be put where no canal gets to. Whoever finds that out looks for another quay, and
    // does not give up the canal.
    let had = p.also.clone();
    let mut shuns: Vec<Spot> = Vec::new();
    let found = (0..QUAYS).any(|n| {
        p.also = had.clone();
        let there = ends_again(look, p, tries + n * 100, &shuns);
        shuns.extend(p.also.iter().filter(|a| a.end.is_some()).map(|a| a.plot.gate));
        there
    });
    if !found { return false; }

    let Some((stakes, floods, works)) = lay_out(look, &p.plan, &p.also) else { return false };
    let Some((pays, court)) = asks(look, &p.plan, &works) else { return false };
    p.stakes = stakes;
    p.floods = floods;
    // A court that has let a line through lets it swerve a little.
    let forced = p.ground.forced && matches!(p.plan.what, ProjectWhat::Way { .. });
    p.ground = Ground { works, pays, needs_court: court, forced, costs: p.ground.costs, tries: p.ground.tries, ..Ground::default() };
    true
}

/// What tells one plan from another that is made on the same day in the same town.
pub fn key_of_plan(look: &Look, plan: &Plan) -> Key {
    let town = look.board.towns.get(plan.town).map_or(key_of("nowhere"), |t| t.key);
    let what = match &plan.what {
        ProjectWhat::Way { line, .. } => look.facts.way_kinds.get(line.kind).map(|k| k.key),
        other => main_part(look, other).and_then(|(b, _)| look.facts.builds.get(b)).map(|b| b.key),
    };
    town.and(look.day.0 as i64 as u64).and(what.map_or(0, |k| k.0))
}

impl Building {
    /// Takes a plan on. A plan that cannot be done at all is given up on the spot, with
    /// its reason.
    pub(crate) fn begin(&mut self, look: &Look, mut plan: Plan, extra: Extra, tray: &mut Tray) -> Option<ProjectId> {
        let town = plan.town;
        if let ProjectWhat::Way { line, .. } = &mut plan.what { choose_bridges(look, town, line); }
        let id = self.new_id();
        let mut key = key_of_plan(look, &plan);
        while self.live.iter().rev().take_while(|p| p.since == look.day).any(|p| p.key == key) { key = key.and(1); }
        let ruin = self.ruin_for(look, &plan);
        self.its_street(&mut plan, ruin);
        let (for_whom, what, town, why) = (plan.for_whom, plan.what.clone(), plan.town, plan.why.clone());
        match make(look, id, key, plan, extra) {
            Ok(mut p) => {
                if let Some(at) = ruin { self.take_on(look, &mut p, at, tray); }
                (p.unforeseen.sort, p.unforeseen.unsure) = self.unsure(look, &p);
                p.ask_for_purse(look.day, tray);
                self.add_project(p);
                Some(id)
            }
            Err(because) => {
                self.past.insert(id, Account::never_begun(key, for_whom, town, what.clone(), look.day, why, because.clone()));
                self.fresh.push(id);
                tray.call(Call::GivenUp { project: id, for_whom, what, town, why: because });
                None
            }
        }
    }
}

/// Which bridge goes over each water on the way is settled when the line is, by what can be built and costs
/// least there ([`cost::bridge_for`]). It stands in the plan from then on, for the bill, the menders and the eye.
pub(crate) fn choose_bridges(look: &Look, town: TownId, line: &mut LinePlan) {
    let Some(kind) = look.facts.way_kinds.get(line.kind).filter(|k| !k.wider.is_empty()) else { return };
    for p in line.pieces.iter_mut().filter(|p| p.what == ways::PieceWhat::Bridge && p.by.is_none()) {
        p.by = cost::bridge_for(look, town, kind, (p.to_m - p.from_m).max(1.0) as f64, p.high_m.max(0.0) as f64).filter(|b| Some(*b) != kind.bridge);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lake_keeps_its_dam() {
        let stake = |what: SiteUse, for_now: bool| Stake { what, edge: Ring::default(), gate: Spot::default(), level_m: 0.0, site: None, for_now, grows: None, stood: false };
        let line = || stake(SiteUse::Way(LinkId(0)), true);
        let (stakes, floods, _) = but_for_the_line((vec![line(), line(), stake(SiteUse::Harbour, false), stake(SiteUse::Reservoir, false)], vec![(3, Ring::default(), 1.0)], Vec::new()));
        assert_eq!(stakes.len(), 2);
        assert_eq!(stakes[floods[0].0 as usize].what, SiteUse::Reservoir);
    }
}
