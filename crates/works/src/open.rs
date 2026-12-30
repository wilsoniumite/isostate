//! The old country on its first day: which works stand in which town.
//!
//! How much of everything is made in a usual year, where and by which way, is said by the one plan
//! of the first day (`first_day`, [`board::TownYear`]). Here it becomes smithies, mills and pits, each
//! as busy as the plan has it, with coin and stock for its first weeks. What the plan leaves to be
//! made at home is made at home (`people`).
//!
//! For a town that is only looked at there is no plan, and for that there is a guess in hours of
//! work ([`of_an_age`]): by which of the ways known then is each thing made with the fewest hours,
//! when everything in it is followed back, and how much of every step does a person take in a year?

use crate::Works;
use crate::edit::{stand_up, take_free_ground};
use crate::found::temper;
use crate::given::*;
use crate::memory::*;
use crate::{mine, roofs};
use base::*;
use board::{Look, Opening, Tray, WorkPlace, WorkYear};
use facts::{BuildKind, Catalogue};

/// Rounds in which the hours in one thing find their way into the others. The longest chain
/// of 1750, from ore to a clock, has fewer links.
const ROUNDS: usize = 16;
/// For a town that is only looked at: from when an engine turns the wheels, and from when a wire.
const STEAM_FROM: i32 = 1800;
const WIRES_FROM: i32 = 1905;

struct Guess<'a> {
    facts: &'a Catalogue,
    givens: &'a Givens,
    /// What was known by then is known.
    year: i32,
    /// Hours in one measure of a good, all told, and the way it is made with the fewest.
    hours: Table<GoodId, f64>,
    way: Table<GoodId, Option<RecipeId>>,
    /// Hours of building that a plant of size 1 uses up in a year.
    plant: Table<BuildId, f64>,
}

/// A works as a town would have it, for one that is looked at and not lived in.
#[derive(Clone, Copy, Debug)]
pub struct Usual { pub recipe: RecipeId, pub build: BuildId, pub size: f64, pub hands: f64, pub runs_a_month: f64 }

/// The works that so many people would keep busy in a year, by the guess of the first day: what
/// they want, made by the ways that took the fewest hours with what was known then. Only those
/// large enough to have a yard of their own, the largest first; and how many shops there are.
pub fn of_an_age(facts: &Catalogue, givens: &Givens, people: f64, year: i32) -> (Vec<Usual>, f64) {
    let mut guess = Guess::new(facts, givens, year);
    guess.from_the_land();
    for _ in 0..ROUNDS { guess.round(); }
    let a_head = guess.needs();
    let mut out = Vec::new();
    let mut shops = 0.0;
    for (good, need) in a_head.iter() {
        let Some(recipe) = guess.way[good].filter(|_| *need > 0.0) else { continue };
        let r = &facts.recipes[recipe];
        if r.digs.is_some() { continue; }
        let Some(build) = crate::sums::plant_in(facts, recipe) else { continue };
        let b = &facts.builds[build];
        let size = people * need * givens.get(&FIRST_FULL) / (r.runs_a_year * r.makes[0].1);
        if b.kind == BuildKind::Shop { shops += size; }
        let (least, most) = (b.sizes[0].max(1e-6), b.sizes[1].max(b.sizes[0]).max(1e-6));
        if size < least * 0.3 { continue; }
        // As many as one owner can oversee would do; a few, so that there is a rival.
        let hands = |size: f64| hands_of(facts, givens, recipe, build, size);
        let many = (size / most).ceil().max((hands(size) / 700.0).ceil()).clamp(1.0, 12.0);
        let one = (size / many).clamp(least, most);
        if hands(one) < givens.get(&SEEN_FROM) || b.kind == BuildKind::Shop { continue; }
        for _ in 0..many as usize { out.push(Usual { recipe, build, size: one, hands: hands(one), runs_a_month: one * r.runs_a_year / 12.0 }); }
    }
    out.sort_by(|a, b| b.hands.total_cmp(&a.hands).then(a.recipe.cmp(&b.recipe)));
    (out, shops)
}

/// Hands that a plant of a size keeps busy, those of its crew among them.
fn hands_of(facts: &Catalogue, givens: &Givens, recipe: RecipeId, build: BuildId, size: f64) -> f64 {
    let (r, b) = (&facts.recipes[recipe], &facts.builds[build]);
    (r.hours.iter().map(|h| h.hours).sum::<f64>() * r.runs_a_year * size + b.crew.iter().map(|h| h.hours).sum::<f64>() * facts::Grows::Skin.at(size)) / givens.get(&YEAR_HOURS)
}

pub fn open(look: &Look, opening: &Opening, tray: &mut Tray) -> Works {
    let mut all = Works { laid_out: true, ..Works::default() };
    let users = roofs::Users::of(look, opening);
    all.commons = crate::dug_of_old::places(look, opening);
    let old = mine::Workings::of_old(opening);
    for (n, year) in opening.year.iter().enumerate() {
        for work in &one_way(look, opening, &year.work) {
            let (build, size, lode) = match work.place {
                // Homes and farms open their own.
                WorkPlace::Home | WorkPlace::Yard { .. } => continue,
                WorkPlace::Plant { build, size } => (build, size, None),
                WorkPlace::Pit { build, size, bed, at } => {
                    let r = &look.facts.recipes[work.recipe];
                    let a_year = if opening.beginning.start == board::Start::NewLand { 0.0 } else { work.runs * r.makes[0].1 * mine::tonnes(look, r.main()) };
                    let Some(lode) = mine::after_years(look, &old, bed, at, a_year) else { continue };
                    (build, size, Some((Working { open: mine::from_above(look, build), ..lode }, at)))
                }
                WorkPlace::Dam { build, size, reach, along_m, high_m } => {
                    dam_of_old(&mut all, look, n, work, (build, size), (reach, along_m as f64, high_m as f64), tray);
                    continue;
                }
            };
            place(&mut all, &users, &old, look, opening, n, work, build, size, lode, tray);
        }
    }
    if !opening.towns.is_empty() { commons(&mut all, look, opening); }
    all
}

/// The work of a town with everything put together that one plant does. Ways that name one plant and one
/// product and ask for the same hands are one way written out for several stuffs, and the plan
/// shares a thing out among all that cost about the same. In a later year, when a works makes for a
/// whole country, that would be a works for buses with rubber and one for buses without, with one man
/// in each. So the way that does most stands for all; which stuff it is each works sees for itself
/// (`month`, `feed_it_with`).
fn one_way(look: &Look, opening: &Opening, work: &[WorkYear]) -> Vec<WorkYear> {
    if !opening.beginning.is_later() { return work.to_vec(); }
    let facts = look.facts;
    let craft = |r: &facts::Recipe| r.hours.iter().map(|h| h.trade).collect::<Vec<_>>();
    let mut out: Vec<WorkYear> = Vec::new();
    for w in work {
        let r = &facts.recipes[w.recipe];
        let WorkPlace::Plant { build, size } = w.place else { out.push(w.clone()); continue };
        let same = |o: &&mut WorkYear| {
            let x = &facts.recipes[o.recipe];
            matches!(o.place, WorkPlace::Plant { build: b, .. } if b == build) && x.main() == r.main() && x.makes[0].1 == r.makes[0].1 && x.fuels == r.fuels && craft(x) == craft(r) && x.runs_a_year == r.runs_a_year
        };
        let Some(o) = out.iter_mut().find(same) else { out.push(w.clone()); continue };
        let WorkPlace::Plant { size: has, .. } = o.place else { continue };
        // The larger part gives it its name.
        if w.runs > o.runs { (o.recipe, o.takes, o.hours) = (w.recipe, w.takes.clone(), w.hours.clone()); }
        (o.runs, o.place) = (o.runs + w.runs, WorkPlace::Plant { build, size: has + size });
    }
    out
}

/// Works of one kind among which a market of a later year is shared, before they are larger than usual.
const RIVALS: f64 = 3.0;

/// Inns, stages, post offices and exchanges of a later year, by the plan as far as it has got: they stand
/// among the houses, where people go to them, so their ground is kept when the streets are drawn.
/// Everything else has its yard where the last houses stand.
pub fn among_the_houses(look: &Look, opening: &Opening) -> Vec<Vec<board::PublicHouse>> {
    let facts = look.facts;
    let one = |w: &WorkYear| -> Vec<board::PublicHouse> {
        let WorkPlace::Plant { build, size } = w.place else { return Vec::new() };
        let b = &facts.builds[build];
        if !matches!(b.kind, BuildKind::Shop | BuildKind::Office) { return Vec::new(); }
        let (one, many) = in_works(b, size);
        if hands_of(facts, look.givens, w.recipe, build, one) < look.given(&SEEN_FROM) { return Vec::new(); }
        let since = facts.recipes[w.recipe].knows.iter().chain(&b.knows).filter_map(|i| opening.past.ideas.get(*i).copied().flatten()).max().unwrap_or(calendar::FIRST_YEAR);
        // The first by the market place and the others where people came to live.
        (0..many.min(MOST_ROWS)).map(|n| board::PublicHouse { what: build, size: one, since, stands: if n == 0 { board::Stands::Middle } else { board::Stands::Quarter } }).collect()
    };
    opening.year.iter().map(|y| one_way(look, opening, &y.work).iter().flat_map(one).collect()).collect()
}

/// How large works of a later year are, and how many of them make up so much plant: as large as the
/// plan reckons, and larger where their market is, so that a few rivals share it.
fn in_works(b: &facts::Build, size: f64) -> (f64, u32) {
    let (least, most) = (b.sizes[0].max(1e-6), b.sizes[1].max(b.sizes[0]).max(1e-6));
    let one = (size / RIVALS).max(size.min(1.0)).clamp(least, most);
    (one, (size.max(least) / one).round().clamp(1.0, 10_000.0) as u32)
}
/// So many works of one kind at the most stand in one town on the first day of a later year.
const MOST_ROWS: u32 = 24;

/// So much plant in one town: as many small ones as it takes, or works with a gate.
#[allow(clippy::too_many_arguments)]
fn place(all: &mut Works, users: &roofs::Users, old: &mine::Workings, look: &Look, opening: &Opening, n: usize, work: &WorkYear, build: BuildId, size: f64, lode: Option<(Working, Spot)>, tray: &mut Tray) {
    let facts = look.facts;
    let recipe = work.recipe;
    let town = TownId(n as u32);
    let b = &facts.builds[build];
    let r = &facts.recipes[recipe];
    let good = r.main();
    let (least, most) = (b.sizes[0].max(1e-6), b.sizes[1].max(b.sizes[0]).max(1e-6));
    let size = size.max(least);
    let hands = |size: f64| hands_of(facts, look.givens, recipe, build, size);
    let seen = look.given(&SEEN_FROM);
    // As large as they usually are, and no larger than the few hands of a small place.
    let mut one = 1.0f64.clamp(least, most);
    while one > least && hands(one) >= seen { one = (one * 0.7).max(least); }
    let later = opening.beginning.is_later();
    if later { one = in_works(b, size).0; }
    let small = hands(one) < seen;
    if !small && !later { one = size.clamp(least, most); }
    let many = (size / one).round().clamp(1.0, 10_000.0) as u32;
    // Two ways of making one thing in one town are two owners, each with a temper and days of his own.
    let key = look.board.towns.get(town).map_or(key_of("old country").and(n as u64), |t| t.key).and(facts.goods[good].key.0).and(r.key.0).and(lode.map_or(0, |l| l.0.bed.0 as u64 + 1));
    let rows = if small { 1 } else { many.min(if later { MOST_ROWS } else { 6 }) };
    // As much work each week as the plan has for all of them.
    let a_week = work.runs / WEEKS_IN_YEAR / rows as f64;
    for k in 0..rows {
        let key = key.and(k as u64);
        if !small && lode.is_none() && let Some(host) = roofs::host(all, users, look, town, recipe) {
            roofs::add(all, host, recipe, build, one, key, a_week, look);
            continue;
        }
        let temper = temper(look, key);
        let with = if small { None } else { roofs::firm_of(all, users, look, town, recipe) };
        let firm = with.unwrap_or_else(|| all.new_firm(town, key, temper, look, tray));
        let at = lode.map_or(opening.towns[n].at, |l| l.1);
        let id = all.new_works(firm, town, good, at, small, key, temper.habit, look, tray);
        let size = if small { one * many as f64 } else { one };
        // Whoever sank the shaft paid for all its metres, down to where the first ore lies.
        let sunk = lode.filter(|l| !l.0.open).and_then(|l| cost::shaft(look, town, build, size, l.0.depth_m as f64)).map_or(0.0, |b| b.coin);
        let paid = cost::build(look, town, build, size).map_or(0.0, |x| x.coin) + sunk;
        // The small mills of a town stand on the streams of its villages.
        all.works[id].river = if small && lode.is_none() { crate::water::streams(look, opening.towns[n].tracts.iter().copied(), many) } else { crate::water::river(look, at, look.given(&LEAT)) };
        stand_up(all, id, recipe, build, size, if small { many } else { 1 }, paid, lode.map(|l| l.0), Some(a_week), look);
        all.name_mine(id, look);
        let luck = look.chance.who(key).why("how old it is on the first day");
        let w = &mut all.works[id];
        let l = &mut w.lines[0];
        // Built in one year or another. Of many the mean has half its life behind it.
        for (p, worn) in l.worn.iter_mut().enumerate() { *worn = if small { 0.5 } else { luck.nth(p as i64).unit() as f32 * 0.9 }; }
        l.year = (look.day.year() - luck.nth(-1).between(0.0, 60.0) as i32) as i16;
        l.skill = l.skill.max(0.8);
        // Coin and stuff for its first weeks it has. Beside that lies what it made lately.
        // As much as it likes to have there: with less all of them would make more at first than anybody buys.
        let made = r.makes[0].1 * l.wished;
        let made = if quick(&facts.goods[good]) { 0.0 } else { made * w.cover_of(good, look) };
        if let Some(gift) = &mut w.gift { put(&mut gift.goods, good, made); }
        if all.works[id].lode.is_some() {
            if opening.beginning.start != board::Start::NewLand { dug_before(all, id, recipe, work.runs / rows as f64, luck, old, look, tray); }
            all.dug = mine::Workings::of(all, look.land);
        }
        if all.works[id].has_ground() {
            // Where the last houses stand, on whichever side there is dry ground, and not where
            // the streets of the town are to lie. A pit is where its ore is.
            let t = &opening.towns[n];
            let side = look.chance.who(key).why("on which side of the town");
            let dry = |s: &Spot| look.land.under(*s).is_some_and(|u| u.wet == land::Wet::Dry);
            let edge = || (0..12).map(|i| t.at.step(side.nth(i).between(0.0, maths::TAU), t.reach_m + 120.0)).find(dry).unwrap_or(t.at);
            // Or in the ground that was kept for it among the houses, if nobody has that yet.
            let has = |edge: &Ring| all.works.rows().iter().any(|w| w.at.far(edge.middle()) < 1.0);
            if lode.is_none() && let Some(kept) = t.kept.iter().filter(|k| later && k.what == build).find(|k| !has(&k.edge)) {
                let (edge, gate) = (kept.edge.clone(), kept.gate);
                all.works[id].at = edge.middle();
                all.works[id].lines[0].year = kept.built as i16;
                let level_m = look.land.ground_work(&edge, b.weighs_t_m2, facts).level_m;
                tray.ground(Party::Works(id), crate::tag::of(crate::tag::GROUND, 0), land::GroundAct::Take { holder: Party::Works(id), what: land::SiteUse::Works, edge, gate, level_m, town: Some(town) });
                continue;
            }
            let near = if lode.is_some() { at } else { edge() };
            take_free_ground(all, id, near, size, recipe, build, &|e| !t.stands_on(e), look, tray);
        }
    }
}

/// A wall across a valley that has stood for some years, with its lake behind it.
fn dam_of_old(all: &mut Works, look: &Look, n: usize, work: &WorkYear, (build, size): (BuildId, f64), (reach, along_m, high_m): (ReachId, f64, f64), tray: &mut Tray) {
    let town = TownId(n as u32);
    let Some(lake) = cost::lake(look.land, reach, Some(along_m), high_m) else { return };
    let r = &look.facts.recipes[work.recipe];
    let key = look.board.towns.get(town).map_or(key_of("old country").and(n as u64), |t| t.key).and(look.facts.goods[r.main()].key.0).and(key_of("dam").0);
    let temper = temper(look, key);
    let firm = all.new_firm(town, key, temper, look, tray);
    let id = all.new_works(firm, town, r.main(), lake.gate, false, key, temper.habit, look, tray);
    let falls = look.land.reaches.get(reach).map_or(0.0, |x| cost::dam_kw(look, x, high_m, lake.m3));
    all.works[id].river = Some((reach, falls as f32));
    let paid = cost::build(look, town, build, size).map_or(0.0, |x| x.coin);
    stand_up(all, id, work.recipe, build, size, 1, paid, None, Some(work.runs / WEEKS_IN_YEAR), look);
    // Since somebody first knew how.
    let first = look.facts.builds[build].knows.iter().chain(&r.knows).map(|i| look.facts.ideas[*i].year).max().unwrap_or(calendar::FIRST_YEAR);
    let luck = look.chance.who(key).why("how old it is on the first day");
    let w = &mut all.works[id];
    let l = &mut w.lines[0];
    let built = look.day.year() - luck.nth(-1).between(0.0, (look.day.year() - first).clamp(0, 60) as f64) as i32;
    for (p, worn) in l.worn.iter_mut().enumerate() { *worn = luck.nth(p as i64).unit() as f32 * 0.5; }
    l.year = built as i16;
    l.skill = l.skill.max(0.8);
    w.at = lake.gate;
    w.fills = Some((lake.edge, lake.level_m));
    tray.ground(Party::Works(id), crate::tag::of(crate::tag::GROUND, 0), land::GroundAct::Take { holder: Party::Works(id), what: land::SiteUse::Works, edge: lake.dam, gate: lake.gate, level_m: lake.level_m, town: Some(town) });
}

/// People have dug there before: on the first day there is a hole, as large as the years make it, and the ore out of it is gone. How deep it is
/// the plan has said ([`mine::after_years`]); `runs` is what the plan has it do in a year.
#[allow(clippy::too_many_arguments)]
fn dug_before(all: &mut Works, id: WorksId, recipe: RecipeId, runs: f64, luck: Chance, old: &mine::Workings, look: &Look, tray: &mut Tray) {
    let r = &look.facts.recipes[recipe];
    let Some(new) = all.works[id].lode else { return };
    // What was dug before any of them is no longer in the bed, and nobody's part of what is.
    let others = mine::Workings::of(all, look.land).near(look, new.bed, all.works[id].at) - old.near(look, new.bed, all.works[id].at);
    // Whoever dug beside it before has taken his part, and must not be left on dry ground.
    let most = crate::prospect::ore_near(look, &new) * look.given(&OLD_TAKEN) - others;
    // One a little longer than the other.
    let years = look.given(&OLD_PACE) * luck.nth(-2).between(0.6, 1.4);
    let ore = (runs * years * r.makes[0].1 * mine::tonnes(look, r.main())).min(most);
    if ore <= 0.0 { return; }
    let mut lode = new;
    // What was dug longer ago has been filled with what came out of the next pit, and is
    // under the plough again.
    let seen = (look.given(&OLD_HOLES) / years).min(1.0);
    mine::brought_up(&mut lode, ore * seen, runs * years * seen * r.waste_t, look);
    lode.dug_t = ore;
    all.works[id].lode = Some(lode);
    // The rich ore went first.
    let (mut from, mut rest) = ([Amount::NONE; 3], Amount::from_f64(ore));
    for (part, left) in from.iter_mut().zip(&look.land.beds[lode.bed].left) {
        *part = rest.min(*left);
        rest -= *part;
    }
    tray.ground(Party::Works(id), 0, land::GroundAct::Dig { bed: lode.bed, tonnes: from });
}

/// A place in the old country where ore comes to the surface, and the town it is nearest to.
#[derive(Clone, Copy, Debug)]
pub struct Outcrop { pub bed: BedId, pub at: Spot, pub town: usize, pub lode: Working }

/// Ore that the old country can get at: of every bed the spot nearest to each town at which a spade gets
/// at it, or else the one where it lies least deep. Anybody can see who walks about what shows; of what
/// does not a country knows only where somebody has bored ([`board::Past::found`]).
pub fn ore_in_reach(look: &Look, opening: &Opening) -> Vec<Outcrop> {
    let (old, lands) = (mine::Workings::of_old(opening), look.land.large_lands());
    let mut out = Vec::new();
    for (bed, lode) in look.land.beds.iter() {
        let mut best: Vec<(usize, f64, Working, Spot)> = Vec::new();
        for (town, far, at) in spots_of(look, opening, &lands, bed, lode).into_iter().filter(|s| s.1 <= FAR_M) {
            // How deep it lies there by now, for somebody may have dug down to it long ago.
            let Some(lode) = look.land.lode_top_m(bed, at).and_then(|_| mine::next_ore(look, bed, at, old.near(look, bed, at))) else { continue };
            // Every five metres of rock on top are worth a kilometre's walk.
            let this = (town, far + lode.depth_m as f64 * 200.0, lode, at);
            match best.iter_mut().find(|b| b.0 == town) {
                Some(b) if this.1 < b.1 => *b = this,
                Some(_) => {}
                None => best.push(this),
            }
        }
        out.extend(best.into_iter().map(|(town, _, lode, at)| Outcrop { bed, at, town, lode }));
    }
    out
}

/// Where one gets at a bed that somebody can see or has bored into: of every spot the town to which it is nearest, and how far that is. Not over
/// a sea: nobody has gone there yet (`lands` are [`land::Land::large_lands`]).
pub(crate) fn spots_of(look: &Look, opening: &Opening, lands: &[Option<TractId>], bed: BedId, lode: &land::Lode) -> Vec<(usize, f64, Spot)> {
    let bored = || opening.past.found.binary_search_by_key(&bed, |f| f.0).is_ok();
    let spots = if lode.bed.shows { crate::commons::spots(look, bed) } else if bored() { under_towns(lode, opening) } else { return Vec::new() };
    let nearest = |s: Spot| (0..opening.towns.len()).min_by(|a, b| opening.towns[*a].at.far(s).total_cmp(&opening.towns[*b].at.far(s)).then(a.cmp(b)));
    spots.into_iter().filter_map(|at| nearest(at).filter(|t| one_walks(look, lands, opening.towns[*t].at, at)).map(|t| (t, opening.towns[t].at.far(at), at))).collect()
}

/// Is there no sea between two spots? An island is of any coast.
pub(crate) fn one_walks(look: &Look, lands: &[Option<TractId>], a: Spot, b: Spot) -> bool {
    let on = |s: Spot| look.land.tract_at(s).and_then(|t| lands.get(t.index()).copied().flatten());
    on(a).is_none_or(|here| on(b).is_none_or(|there| here == there))
}

/// Where a shaft would go down to a bed that shows nowhere: on the side of each town near by, a little
/// inside its edge, and in its middle.
fn under_towns(lode: &land::Lode, opening: &Opening) -> Vec<Spot> {
    let middle = lode.edge.middle();
    let mut out: Vec<Spot> = opening
        .towns
        .iter()
        .filter_map(|t| {
            let corner = lode.edge.0.iter().copied().min_by(|a, b| a.far(t.at).total_cmp(&b.far(t.at)).then(a.cmp(b)))?;
            let inside = corner.toward(middle, 0.3);
            (inside.far(t.at) < FAR_M && lode.edge.holds(inside)).then_some(inside)
        })
        .collect();
    out.push(middle);
    out
}

/// The way to market from the farthest villages (TOY.md).
pub(crate) const FAR_M: f64 = 35_000.0;

/// Where the villages dig for themselves on the first day.
fn commons(all: &mut Works, look: &Look, opening: &Opening) {
    // Nothing has been found yet, by the board. What shows is known all the same.
    let beds: Vec<(BedId, Vec<Spot>)> = look.land.beds.iter().filter(|(_, l)| l.bed.shows).map(|(id, _)| (id, crate::commons::spots(look, id))).collect();
    let mut goods: Vec<GoodId> = beds.iter().map(|b| look.facts.ores[look.land.beds[b.0].bed.ore].good).collect();
    goods.sort_unstable();
    goods.dedup();
    let dug = mine::Workings::of(all, look.land);
    for n in 0..opening.towns.len() {
        let here = opening.towns[n].at;
        let cart = |at: Spot| {
            let far = here.far(at);
            let ours = far <= FAR_M && opening.towns.iter().enumerate().all(|(m, t)| m == n || t.at.far(at) >= far);
            ours.then(|| far / 1000.0 * look.given(&FIRST_CART) * look.given(&FIRST_WAGE))
        };
        for good in &goods { all.commons.extend(Works::best_common(look, &dug, *good, TownId(n as u32), &beds, &cart)); }
    }
}

impl<'a> Guess<'a> {
    fn new(facts: &'a Catalogue, givens: &'a Givens, year: i32) -> Guess<'a> {
        Guess {
            facts,
            givens,
            year,
            hours: Table::filled(facts.goods.len(), f64::INFINITY),
            way: Table::filled(facts.goods.len(), None),
            plant: Table::filled(facts.builds.len(), 0.0),
        }
    }
    fn known(&self, ideas: &[IdeaId]) -> bool { ideas.iter().all(|i| self.facts.ideas[*i].year <= self.year) }

    /// What fields, herds and woods give, by the hours of hands in it.
    fn from_the_land(&mut self) {
        let facts = self.facts;
        let year = self.year;
        let mut least = |good: GoodId, hours: f64| {
            if hours < self.hours[good] { self.hours[good] = hours; }
        };
        for (_, c) in facts.crops.iter() {
            if c.yields_t_ha <= 0.0 || !c.knows.iter().all(|i| facts.ideas[*i].year <= year) { continue; }
            let hectare: f64 = c.hours.iter().map(|h| h.1).sum();
            for (n, (good, amount)) in c.gives.iter().enumerate() {
                // What comes along with the main thing costs only the carrying.
                let share = if n == 0 { 1.0 } else { 0.1 };
                least(*good, share * hectare / (c.yields_t_ha * amount).max(1e-6));
            }
        }
        for (_, h) in facts.herds.iter() {
            if !h.knows.iter().all(|i| facts.ideas[*i].year <= year) { continue; }
            for (good, amount) in &h.gives { least(*good, h.hours_a_year / amount.max(1e-6)); }
            let raised = h.hours_a_year * h.grown_years.max(1.0) * 0.5;
            least(h.good, raised);
            let tonnes: f64 = h.killed.iter().map(|k| k.1).sum();
            for (good, _) in &h.killed { least(*good, raised / tonnes.max(1e-6)); }
        }
        if let Some(timber) = facts.good(facts::load::TIMBER) { least(timber, 4.0); }
    }

    /// Hours in one run, everything followed back as far as it is known by now.
    fn hours_of(&self, recipe: RecipeId) -> f64 {
        let f = self.facts;
        let r = &f.recipes[recipe];
        // On the first day current comes from a wire nobody has, and turning is horses' and
        // water's work. Later an hour of a stoker's makes some hundred units.
        if r.electric_kwh > 0.0 && self.year < WIRES_FROM { return f64::INFINITY; }
        let turning = if self.year >= WIRES_FROM { r.power_kwh * 0.02 } else if self.year >= STEAM_FROM { r.power_kwh * 0.2 } else { r.power_kwh };
        let current = r.electric_kwh * 0.01;
        let goods = |list: &[(GoodId, f64)]| list.iter().filter(|x| x.1 > 0.0).map(|(g, a)| a * self.hours[*g]).sum::<f64>();
        let heat = if r.heat_mj > 0.0 {
            r.fuels.iter().filter_map(|g| f.goods[*g].burns.filter(|b| b.mj > 0.0).map(|b| self.hours[*g] / b.mj)).fold(f64::INFINITY, f64::min) * r.heat_mj
        } else {
            0.0
        };
        let hands: f64 = r.hours.iter().map(|h| h.hours).sum();
        let plant = r.plant.map_or(0.0, |b| if r.runs_a_year > 0.0 { self.plant[b] / r.runs_a_year } else { 0.0 });
        goods(&r.takes) + goods(&r.wears) + heat + hands + turning + current + plant
    }

    /// Goes over every way once, with what the round before found.
    fn round(&mut self) {
        let f = self.facts;
        for (id, b) in f.builds.iter() {
            let a_year: f64 = b
                .parts
                .iter()
                .filter(|p| p.years > 0.0)
                .map(|p| p.ways.iter().map(|w| w.goods.iter().map(|(g, a)| a * self.hours[*g]).sum::<f64>() + w.hours.iter().map(|h| h.hours).sum::<f64>()).fold(f64::INFINITY, f64::min) / p.years)
                .sum();
            let hands: f64 = b.hours.iter().map(|h| h.hours).sum::<f64>() / 30.0 + b.crew.iter().map(|h| h.hours).sum::<f64>();
            self.plant[id] = a_year + hands;
        }
        for (id, r) in f.recipes.iter() {
            if r.forbidden || r.makes.is_empty() || !self.known(&r.knows) { continue; }
            if let Some(b) = r.plant
                && (!self.known(&f.builds[b].knows) || matches!(f.builds[b].kind, BuildKind::Public))
            {
                continue;
            }
            let hours = self.hours_of(id);
            if !hours.is_finite() { continue; }
            let weigh = |g: GoodId, a: f64| a * f.goods[g].weight_t.max(1e-6);
            let all: f64 = r.makes.iter().map(|(g, a)| weigh(*g, *a)).sum();
            for (n, (good, amount)) in r.makes.iter().enumerate() {
                if *amount <= 0.0 { continue; }
                // The main thing bears the whole of it; what falls off beside it is worth
                // its share by weight where nobody makes it for itself.
                let each = if n == 0 { hours / amount } else { hours * weigh(*good, *amount) / all / amount };
                if each < self.hours[*good] * 0.999 {
                    self.hours[*good] = each;
                    if n == 0 { self.way[*good] = Some(id); }
                }
            }
        }
    }

    /// Measures of every good for one person in a year: first what people want for
    /// themselves, bought where an hour of work does most good, and then everything that
    /// goes into it.
    fn needs(&self) -> Table<GoodId, f64> {
        let f = self.facts;
        let budget = self.givens.get(&FIRST_BUDGET);
        // For each want the goods that serve it and the hours for one unit of it.
        let wants: Vec<(WantId, f64, Vec<(GoodId, f64)>)> = f
            .wants
            .iter()
            .filter_map(|(id, want)| {
                let mut serve: Vec<(GoodId, f64)> = f.find.serves[id]
                    .iter()
                    .filter_map(|g| {
                        let good = &f.goods[*g];
                        let units = of(&good.serves, id) * good.lasts_years.max(1.0);
                        let ready = good.needs_at_home.iter().all(|n| self.hours[*n].is_finite());
                        (units > 0.0 && self.hours[*g].is_finite() && self.hours[*g] > 0.0 && ready).then(|| (*g, units / self.hours[*g]))
                    })
                    .collect();
                let best = serve.iter().map(|s| s.1).fold(0.0, f64::max);
                if best <= 0.0 { return None; }
                // Each good by how well it serves for an hour, as sharply as people swap.
                let mut sum = 0.0;
                for s in &mut serve {
                    s.1 = maths::pow(s.1 / best, want.swaps.max(1.0));
                    sum += s.1;
                }
                serve.iter_mut().for_each(|s| s.1 /= sum);
                Some((id, 1.0 / best, serve))
            })
            .collect();
        // The worth of an hour at which exactly the budget is spent (facts/people/wants.toml
        // says how a unit more is valued).
        let units = |worth: f64, id: WantId, hours: f64| {
            let w = &f.wants[id];
            let enough = w.enough.max(1e-9);
            let had = enough * maths::pow(1.0 + worth * hours * enough / w.weight.max(1e-9), -1.0 / w.sates.max(0.1));
            had.max(w.least)
        };
        let (mut lo, mut hi) = (1.0e-6, 1.0e6);
        for _ in 0..60 {
            let mid = maths::sqrt(lo * hi);
            let spent: f64 = wants.iter().map(|(id, hours, _)| units(mid, *id, *hours) * hours).sum();
            if spent > budget { lo = mid } else { hi = mid }
        }
        let mut wanted: Table<GoodId, f64> = Table::filled(f.goods.len(), 0.0);
        for (id, hours, serve) in &wants {
            let many = units(hi, *id, *hours);
            for (g, share) in serve {
                let good = &f.goods[*g];
                wanted[*g] += many * share / (of(&good.serves, *id) * good.lasts_years.max(1.0)).max(1e-12);
            }
        }
        // Houses last a lifetime or two, and somebody makes their bricks.
        if let Some((_, home)) = f.builds.iter().filter(|(_, b)| b.kind == BuildKind::Home && b.rooms > 0.0 && !b.for_oneself && self.known(&b.knows)).min_by(|a, b| (self.plant[a.0] / a.1.rooms).total_cmp(&(self.plant[b.0] / b.1.rooms)).then(a.0.cmp(&b.0))) {
            for part in home.parts.iter().filter(|p| p.years > 0.0) {
                let Some(way) = part.ways.iter().min_by(|a, b| self.weight_of(a).total_cmp(&self.weight_of(b))) else { continue };
                for (g, a) in &way.goods { wanted[*g] += a / part.years / home.rooms; }
            }
        }
        // Then step by step down to the ground.
        let mut all = wanted.clone();
        for _ in 0..ROUNDS {
            let mut next = wanted.clone();
            for (good, need) in all.iter() {
                let Some(r) = self.way[good].map(|r| &f.recipes[r]) else { continue };
                if *need <= 0.0 { continue; }
                let runs = need / r.makes[0].1.max(1e-9);
                for (g, a) in r.takes.iter().chain(&r.wears) { next[*g] += a.max(0.0) * runs; }
                if r.heat_mj > 0.0 {
                    let fuel = r.fuels.iter().filter_map(|g| f.goods[*g].burns.filter(|b| b.mj > 0.0).map(|b| (*g, b.mj))).min_by(|a, b| (self.hours[a.0] / a.1).total_cmp(&(self.hours[b.0] / b.1)));
                    if let Some((g, mj)) = fuel { next[g] += r.heat_mj / mj * runs; }
                }
                if let Some(b) = r.plant.filter(|_| r.runs_a_year > 0.0) {
                    for part in f.builds[b].parts.iter().filter(|p| p.years > 0.0) {
                        let Some(way) = part.ways.iter().min_by(|a, b| self.weight_of(a).total_cmp(&self.weight_of(b))) else { continue };
                        for (g, a) in &way.goods { next[*g] += a / part.years / r.runs_a_year * runs; }
                    }
                }
            }
            all = next;
        }
        for x in all.rows_mut() {
            if !x.is_finite() { *x = 0.0; }
        }
        all
    }

    fn weight_of(&self, way: &facts::PartWay) -> f64 {
        way.goods.iter().map(|(g, a)| a * self.hours[*g]).sum::<f64>() + way.hours.iter().map(|h| h.hours).sum::<f64>()
    }
}
