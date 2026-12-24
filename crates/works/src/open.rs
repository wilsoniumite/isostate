//! The old country on its first day: which works stand in which town.
//!
//! Nobody has a price yet, so the guess is made in hours of work. What does a person want
//! in a year, if they have a thousand hours to live on? By which of the ways known in 1750
//! is each thing made with the fewest hours, when everything in it is followed back? How
//! much of every step does that take, and so how many smithies, mills and pits? The guess
//! names no trade. A region without iron near the surface begins with other works.
//!
//! It is only a beginning. The years that are lived before the first day put it right.

use crate::Works;
use crate::edit::{stand_up, take_free_ground};
use crate::found::mind;
use crate::given::*;
use crate::memory::*;
use crate::{mine, roofs};
use base::*;
use board::{Look, Opening, Tray};
use facts::load::suits;
use facts::{BuildKind, Catalogue, Travels};

/// Rounds in which the hours in one thing find their way into the others. The longest chain
/// of 1750, from ore to a clock, has fewer links.
const ROUNDS: usize = 16;
/// For a town that is only looked at: from when an engine turns the wheels, and from when a wire.
const STEAM_FROM: i32 = 1800;
const WIRES_FROM: i32 = 1905;
/// Years over which the plants of the old country were paid for, for what they are worth on
/// the first day.
const PAID_OVER: f64 = 25.0;

struct Guess<'a> {
    facts: &'a Catalogue,
    givens: &'a Givens,
    /// What was known by then is known.
    year: i32,
    /// Hours in one measure of a good, all told, and the way it is made with the fewest.
    hours: Table<GoodId, f64>,
    way: Table<GoodId, Option<RecipeId>>,
    /// The best way that was there before anything new, and the hours in it.
    plain: Table<GoodId, Option<(RecipeId, f64)>>,
    /// Hours of building that a plant of size 1 uses up in a year.
    plant: Table<BuildId, f64>,
    /// Where ore that shows lies.
    shows: Vec<Outcrop>,
    /// Which ore each of them is.
    ores: Vec<OreId>,
    /// Ore comes from somewhere else, and only its digging is counted.
    from_afar: bool,
}

/// A works as a town would have it, for one that is looked at and not lived in.
#[derive(Clone, Copy, Debug)]
pub struct Usual { pub recipe: RecipeId, pub build: BuildId, pub size: f64, pub hands: f64, pub runs_a_month: f64 }

/// The works that so many people would keep busy in a year, by the guess of the first day: what
/// they want, made by the ways that took the fewest hours with what was known then. Only those
/// large enough to have a yard of their own, the largest first; and how many shops there are.
pub fn of_an_age(facts: &Catalogue, givens: &Givens, people: f64, year: i32) -> (Vec<Usual>, f64) {
    let mut guess = Guess::new(facts, givens, year);
    guess.from_afar = true;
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
    let mut all = Works::default();
    if opening.towns.is_empty() { return all; }
    let facts = look.facts;
    let mut guess = Guess::new(facts, look.givens, look.day.year());
    guess.shows = ore_that_shows(look, opening);
    guess.ores = guess.shows.iter().map(|s| look.land.beds[s.bed].bed.ore).collect();
    guess.from_the_land();
    for _ in 0..ROUNDS { guess.round(); }
    let a_head = guess.needs();

    // What is too little for a town of its own is made for it in a larger one.
    let mut left_over: Table<GoodId, f64> = Table::filled(facts.goods.len(), 0.0);
    let people = |n: usize| (opening.towns[n].people + opening.towns[n].country_people) as f64;
    let mut by_size: Vec<usize> = (0..opening.towns.len()).collect();
    by_size.sort_by(|a, b| people(*b).total_cmp(&people(*a)).then(a.cmp(b)));
    for (good, need) in a_head.iter() {
        let Some(recipe) = guess.way[good].filter(|_| *need > 0.0) else { continue };
        let r = &facts.recipes[recipe];
        let Some(build) = crate::sums::plant_of(look, recipe) else { continue };
        if r.digs.is_some() {
            let wanted: Vec<f64> = (0..opening.towns.len()).map(|n| people(n) * need * look.given(&FIRST_FULL)).collect();
            pits(&mut all, &guess, look, opening, good, &wanted, tray);
            continue;
        }
        // What is new has not reached everybody: a part of it is still made as it always was, by
        // whoever has not heard of the new way or has his old plant yet.
        let old = guess.plain[good].filter(|p| p.0 != recipe).and_then(|(r, hours)| crate::sums::plant_of(look, r).map(|b| (r, b, hours)));
        let new_in = |n: usize, luck: Chance, plants: f64| {
            let share = guess.gone_over(look, TownId(n as u32), recipe, guess.hours[good], old.map(|o| o.2));
            // One furnace is of the old kind or of the new.
            if plants >= 2.0 { share } else if luck.nth(n as i64).happens(share) { 1.0 } else { 0.0 }
        };
        let luck = look.chance.who(facts.goods[good].key).why("the old way or the new on the first day");
        let mut some = |n: usize, much: f64, forced: bool| {
            let mut left = 0.0;
            let ways = [Some((recipe, build)), old.map(|o| (o.0, o.1))];
            let of = |b: BuildId| facts.builds[b].sizes[0].max(1e-6);
            let one = |r: RecipeId| facts.recipes[r].runs_a_year * facts.recipes[r].makes[0].1;
            let new = new_in(n, luck, much / one(recipe) / of(build));
            for ((recipe, build), part) in ways.into_iter().flatten().zip([new, 1.0 - new]).filter(|x| x.1 > 0.0) {
                let (size, least) = (much * part / one(recipe), of(build));
                if forced || size >= least * 0.5 || (facts.goods[good].travels == Travels::Never && size > least * 0.1) {
                    place(&mut all, &guess, look, opening, n, recipe, build, size.max(least), None, tray);
                } else {
                    left += much * part;
                }
            }
            left
        };
        for n in 0..opening.towns.len() { left_over[good] += some(n, people(n) * need * look.given(&FIRST_FULL), false); }
        let least = facts.builds[build].sizes[0].max(1e-6);
        let one = r.runs_a_year * r.makes[0].1;
        let size = left_over[good] / one;
        if size >= least * 0.3 {
            // A few of the largest towns make it for everybody.
            let towns = ((size / least.max(1.0)).ceil() as usize).clamp(1, 8.min(by_size.len()));
            for n in by_size.iter().take(towns) { some(*n, (size / towns as f64).max(least) * one, true); }
        }
    }
    commons(&mut all, look, opening);
    all
}

/// So much plant in one town: as many small ones as it takes, or works with a gate.
#[allow(clippy::too_many_arguments)]
fn place(all: &mut Works, guess: &Guess, look: &Look, opening: &Opening, n: usize, recipe: RecipeId, build: BuildId, size: f64, lode: Option<(Working, Spot)>, tray: &mut Tray) {
    let facts = look.facts;
    let town = TownId(n as u32);
    let b = &facts.builds[build];
    let r = &facts.recipes[recipe];
    let good = r.main();
    let (least, most) = (b.sizes[0].max(1e-6), b.sizes[1].max(b.sizes[0]).max(1e-6));
    let hands = |size: f64| hands_of(facts, look.givens, recipe, build, size);
    let seen = look.given(&SEEN_FROM);
    // As large as they usually are, and no larger than the few hands of a small place.
    let mut one = 1.0f64.clamp(least, most);
    while one > least && hands(one) >= seen { one = (one * 0.7).max(least); }
    let small = hands(one) < seen;
    if !small { one = size.clamp(least, most); }
    let many = (size / one).round().clamp(1.0, 10_000.0) as u32;
    let key = look.board.towns.get(town).map_or(key_of("old country").and(n as u64), |t| t.key).and(facts.goods[good].key.0).and(lode.map_or(0, |l| l.0.bed.0 as u64 + 1));
    let rows = if small { 1 } else { many.min(6) };
    for k in 0..rows {
        let key = key.and(k as u64);
        if !small && lode.is_none() && let Some(host) = roofs::host(all, look, town, recipe) {
            roofs::add(all, host, recipe, build, one, key, look);
            continue;
        }
        let mind = mind(look, key);
        let with = if small { None } else { roofs::firm_of(all, look, town, recipe) };
        let firm = with.unwrap_or_else(|| all.new_firm(town, key, mind.patience, look, tray));
        let at = lode.map_or(opening.towns[n].at, |l| l.1);
        let id = all.new_works(firm, town, good, at, small, key, mind, look, tray);
        let size = if small { one * many as f64 } else { one };
        let paid = guess.plant[build] * PAID_OVER * size * look.given(&FIRST_WAGE);
        // The small mills of a town stand on the streams of its villages.
        all.works[id].river = if small && lode.is_none() { crate::water::streams(look, opening.towns[n].tracts.iter().copied(), many) } else { crate::water::river(look, at, look.given(&LEAT)) };
        stand_up(all, id, recipe, build, size, if small { many } else { 1 }, paid, lode.map(|l| l.0), look);
        all.name_mine(id, look);
        let luck = look.chance.who(key).why("how old it is on the first day");
        let w = &mut all.works[id];
        let l = &mut w.lines[0];
        // Built in one year or another. Of many the mean has half its life behind it.
        for (p, worn) in l.worn.iter_mut().enumerate() { *worn = if small { 0.5 } else { luck.nth(p as i64).unit() as f32 * 0.9 }; }
        l.year = (look.day.year() - luck.nth(-1).between(0.0, 60.0) as i32) as i16;
        l.skill = l.skill.max(0.8);
        // What it lives on until its first sales: coin for some weeks, and half as much of
        // what goes in.
        let runs = l.wished;
        let weeks = look.given(&FIRST_STOCK);
        let hours = guess.hours_of(recipe).min(1.0e6);
        let gift = Gift {
            coin: (hours * runs * weeks * look.given(&FIRST_WAGE)).max(2.0),
            goods: r.takes.iter().filter(|t| !quick(&facts.goods[t.0])).map(|(g, a)| (*g, a * runs * weeks * 0.5)).chain(std::iter::once((good, r.makes[0].1 * runs * if quick(&facts.goods[good]) { 0.0 } else { 2.0 }))).collect(),
        };
        w.gift = Some(gift);
        if all.works[id].lode.is_some() {
            dug_before(all, id, recipe, size, luck, look, tray);
            all.dug = mine::Workings::of(all);
        }
        if all.works[id].has_ground() {
            // Where the last houses stand, on whichever side there is dry ground, and not where
            // the streets of the town are to lie. A pit is where its ore is.
            let t = &opening.towns[n];
            let side = look.chance.who(key).why("on which side of the town");
            let dry = |s: &Spot| look.land.under(*s).is_some_and(|u| u.wet == land::Wet::Dry);
            let edge = || (0..12).map(|i| t.at.step(side.nth(i).between(0.0, maths::TAU), t.reach_m + 120.0)).find(dry).unwrap_or(t.at);
            let near = if lode.is_some() { at } else { edge() };
            take_free_ground(all, id, near, size, recipe, build, &|e| !t.stands_on(e), look, tray);
        }
    }
}

/// People have dug there before: on the first day there is a hole, as large as the years make it
/// that the place has stood, and the ore out of it is gone.
#[allow(clippy::too_many_arguments)]
fn dug_before(all: &mut Works, id: WorksId, recipe: RecipeId, size: f64, luck: Chance, look: &Look, tray: &mut Tray) {
    let r = &look.facts.recipes[recipe];
    let Some(new) = all.works[id].lode else { return };
    let dug = mine::Workings::of(all);
    // Whoever dug beside it before has taken his part, and must not be left on dry ground.
    let beside: Vec<(Spot, RecipeId, f64)> = all.works.iter().filter(|(k, w)| *k != id && w.lode.is_some_and(|l| l.bed == new.bed)).map(|(_, w)| (w.at, w.lines[0].recipe, dug.near(look, new.bed, w.at))).collect();
    let reach = 2.0 * look.given(&MINE_REACH);
    let w = &mut all.works[id];
    let others = dug.near(look, new.bed, w.at);
    let runs = r.runs_a_year * size;
    let most = crate::prospect::ore_near(look, &new) * look.given(&OLD_TAKEN);
    let mut years = (look.day.year() - w.lines[0].year as i32).max(1) as f64 * luck.nth(-2).between(0.3, 0.8);
    loop {
        let ore = (runs * years * r.makes[0].1 * mine::tonnes(look, r.main())).min(most);
        // Where so much would have led them deeper than they can dig, they came later.
        let Some(now) = mine::next_ore(look, new.bed, w.at, others + ore).filter(|l| {
            let there = |(at, recipe, gone): &(Spot, RecipeId, f64)| mine::is_there(look, Some(new.bed), *recipe, *at, gone + ore * (1.0 - at.far(w.at) / reach).max(0.0));
            suits(r, l.depth_m as f64, l.grade as f64) && beside.iter().all(there)
        }) else {
            years *= 0.5;
            if years < 0.1 { return; }
            continue;
        };
        let mut lode = Working { open: new.open, ..now };
        // What was dug longer ago has been filled with what came out of the next pit, and is
        // under the plough again.
        let seen = (look.given(&OLD_HOLES) / years).min(1.0);
        mine::brought_up(&mut lode, ore * seen, runs * years * seen * r.waste_t, look);
        lode.dug_t = ore;
        w.lode = Some(lode);
        // The rich ore went first.
        let (mut from, mut rest) = ([Amount::NONE; 3], Amount::from_f64(ore));
        for (part, left) in from.iter_mut().zip(&look.land.beds[lode.bed].left) {
            *part = rest.min(*left);
            rest -= *part;
        }
        tray.ground(Party::Works(id), 0, land::GroundAct::Dig { bed: lode.bed, tonnes: from });
        return;
    }
}

/// Pits, quarries and shafts for a good that is dug: for every town the outcrop from which it
/// comes there with the fewest hours, dug and carted. So clay and stone are dug all over the
/// country, and tin where the tin is. No outcrop has more asked of it than it can give for as
/// long as anybody reckons ahead; whoever finds it taken goes on to the next.
fn pits(all: &mut Works, guess: &Guess, look: &Look, opening: &Opening, good: GoodId, wanted: &[f64], tray: &mut Tray) {
    let facts = look.facts;
    let tonne = mine::tonnes(look, good);
    // What a tonne costs at each outcrop, by which way, and how much a year it can give.
    let mut there: Vec<(&Outcrop, RecipeId, BuildId, f64, f64)> = guess
        .shows
        .iter()
        .filter(|s| facts.ores[look.land.beds[s.bed].bed.ore].good == good)
        .filter_map(|s| {
            let (mut recipe, mut hours) = guess.dug_by(good, &s.lode, false)?;
            if let Some((old, more)) = guess.dug_by(good, &s.lode, true) {
                let share = guess.gone_over(look, TownId(s.town as u32), recipe, hours, Some(more));
                if !look.chance.who(look.land.beds[s.bed].bed.key).why("the old way or the new on the first day").happens(share) { (recipe, hours) = (old, more); }
            }
            let could = crate::prospect::ore_near(look, &s.lode) / look.given(&HORIZON) / tonne;
            Some((s, recipe, crate::sums::plant_of(look, recipe)?, hours / tonne, could))
        })
        .collect();
    // The spots of one bed draw on the same ore.
    let mut of_bed: Vec<(BedId, f64)> = Vec::new();
    for t in &there {
        if !of_bed.iter().any(|b| b.0 == t.0.bed) { of_bed.push((t.0.bed, look.land.beds[t.0.bed].bed.tonnes.iter().sum::<f64>() / look.given(&HORIZON) / tonne)); }
    }
    // Coal hardly leaves its valley before there is a boat or a rail for it. The dearer a cart
    // makes it beside what the woods near by give for the same warmth, the fewer burn it.
    let burns = |g: GoodId| facts.goods[g].burns.map(|b| b.mj).filter(|mj| *mj > 0.0);
    let wood = facts
        .goods
        .ids()
        .filter(|g| !facts.find.made_by[*g].iter().any(|r| facts.recipes[*r].digs.is_some()))
        .filter_map(|g| Some((guess.hours[g] + facts.goods[g].weight_t * look.given(&WOODS_KM) * look.given(&FIRST_CART)) / burns(g)?))
        .fold(f64::INFINITY, f64::min);
    let as_wood = burns(good).map(|mj| wood * mj / tonne).filter(|h| h.is_finite());
    let swaps = facts.want("warmth").map_or(1.0, |w| facts.wants[w].swaps.max(1.0));
    let burnt = |hours: f64| as_wood.map_or(1.0, |w| 1.0 / (1.0 + maths::pow(hours / w.max(1e-9), swaps)));
    let mut asked: Vec<f64> = vec![0.0; there.len()];
    for (n, much) in wanted.iter().enumerate() {
        let far = |s: &Outcrop| s.at.far(opening.towns[n].at) / 1000.0 * look.given(&FIRST_CART);
        let mut order: Vec<usize> = (0..there.len()).collect();
        order.sort_by(|a, b| (there[*a].3 + far(there[*a].0)).total_cmp(&(there[*b].3 + far(there[*b].0))).then(a.cmp(b)));
        let mut left = *much * order.first().map_or(1.0, |k| burnt(there[*k].3 + far(there[*k].0)));
        for k in order {
            if left <= 0.0 { break; }
            let Some(bed) = of_bed.iter_mut().find(|b| b.0 == there[k].0.bed) else { continue };
            let takes = left.min(there[k].4).min(bed.1);
            asked[k] += takes;
            there[k].4 -= takes;
            bed.1 -= takes;
            left -= takes;
        }
    }
    for ((s, recipe, build, ..), much) in there.into_iter().zip(asked).filter(|x| x.1 > 0.0) {
        let r = &facts.recipes[recipe];
        let size = (much / (r.runs_a_year * r.makes[0].1)).max(facts.builds[build].sizes[0].max(1e-6));
        let lode = Working { open: mine::from_above(look, build), ..s.lode };
        place(all, guess, look, opening, s.town, recipe, build, size, Some((lode, s.at)), tray);
    }
}

/// A place in the old country where ore comes to the surface, and the town it is nearest to.
struct Outcrop { bed: BedId, at: Spot, town: usize, lode: Working }

/// Ore that anybody can see who walks about in the old country: of every bed the spot nearest
/// to each town at which a spade gets at it, or else the one where it lies least deep.
fn ore_that_shows(look: &Look, opening: &Opening) -> Vec<Outcrop> {
    let nearest = |s: Spot| (0..opening.towns.len()).min_by(|a, b| opening.towns[*a].at.far(s).total_cmp(&opening.towns[*b].at.far(s)).then(a.cmp(b)));
    let mut out = Vec::new();
    for (bed, _) in look.land.beds.iter().filter(|(_, l)| l.bed.shows) {
        let mut best: Vec<(usize, f64, f64, Spot)> = Vec::new();
        for at in crate::commons::spots(look, bed) {
            let Some(town) = nearest(at) else { continue };
            let far = opening.towns[town].at.far(at);
            let Some(deep) = look.land.lode_top_m(bed, at) else { continue };
            if far > FAR_M { continue; }
            // Every five metres of rock on top are worth a kilometre's walk.
            let this = (town, far + deep.max(0.0) * 200.0, deep, at);
            match best.iter_mut().find(|b| b.0 == town) {
                Some(b) if this.1 < b.1 => *b = this,
                Some(_) => {}
                None => best.push(this),
            }
        }
        out.extend(best.into_iter().filter_map(|(town, _, _, at)| Some(Outcrop { bed, at, town, lode: mine::next_ore(look, bed, at, 0.0)? })));
    }
    out
}

/// The way to market from the farthest villages (TOY.md).
const FAR_M: f64 = 35_000.0;

/// Where the villages dig for themselves on the first day.
fn commons(all: &mut Works, look: &Look, opening: &Opening) {
    // Nothing has been found yet, by the board. What shows is known all the same.
    let beds: Vec<(BedId, Vec<Spot>)> = look.land.beds.iter().filter(|(_, l)| l.bed.shows).map(|(id, _)| (id, crate::commons::spots(look, id))).collect();
    let mut goods: Vec<GoodId> = beds.iter().map(|b| look.facts.ores[look.land.beds[b.0].bed.ore].good).collect();
    goods.sort_unstable();
    goods.dedup();
    let dug = mine::Workings::of(all);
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
            plain: Table::filled(facts.goods.len(), None),
            plant: Table::filled(facts.builds.len(), 0.0),
            shows: Vec::new(),
            ores: Vec::new(),
            from_afar: false,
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
            if r.digs.is_some() && !self.from_afar && !self.shows.iter().zip(&self.ores).any(|(s, ore)| Some(*ore) == r.digs && suits(r, s.lode.depth_m as f64, s.lode.grade as f64)) { continue; }
            let hours = self.hours_of(id);
            if !hours.is_finite() { continue; }
            let weigh = |g: GoodId, a: f64| a * f.goods[g].weight_t.max(1e-6);
            let all: f64 = r.makes.iter().map(|(g, a)| weigh(*g, *a)).sum();
            for (n, (good, amount)) in r.makes.iter().enumerate() {
                if *amount <= 0.0 { continue; }
                // The main thing bears the whole of it; what falls off beside it is worth
                // its share by weight where nobody makes it for itself.
                let each = if n == 0 { hours / amount } else { hours * weigh(*good, *amount) / all / amount };
                // The plainest way is reckoned afresh in every round, by what the goods in it take now.
                if n == 0 && !self.is_new(id) && self.plain[*good].is_none_or(|p| p.0 == id || each < p.1 * 0.999) { self.plain[*good] = Some((id, each)); }
                if each < self.hours[*good] * 0.999 {
                    self.hours[*good] = each;
                    if n == 0 { self.way[*good] = Some(id); }
                }
            }
        }
    }

    /// Does it take anything that has been thought of since men began to write such things down?
    fn is_new(&self, recipe: RecipeId) -> bool {
        let r = &self.facts.recipes[recipe];
        !r.knows.is_empty() || r.plant.is_some_and(|b| !self.facts.builds[b].knows.is_empty())
    }

    /// Of all who could go by a way on the first day, the share that does in a town. It has been on
    /// its way there since somebody first had it, sooner where it saves much; and some towns have
    /// not heard of it. Everybody, where there is no other way.
    fn gone_over(&self, look: &Look, town: TownId, recipe: RecipeId, new: f64, old: Option<f64>) -> f64 {
        let (Some(old), true) = (old, self.is_new(recipe)) else { return 1.0 };
        let Some(idea) = cost::newest(self.facts, &crate::taking::ideas_of(look, recipe, None)) else { return 1.0 };
        let Some(years) = cost::had_for(look, idea, town) else { return 0.0 };
        // No prices yet, so what it saves is told by the hours, and all that is bought first is
        // among them.
        let gain = cost::Gain::of(look.givens, old, new, 0.0, 0.0);
        cost::share_after(look.givens, cost::pace(look, Some(town), &self.facts.ideas[idea].branch, gain), years)
    }

    /// The way with the fewest hours that wins this ore from where it lies. `plain`: of those that
    /// need nothing new.
    fn dug_by(&self, good: GoodId, lode: &Working, plain: bool) -> Option<(RecipeId, f64)> {
        let f = self.facts;
        f.find.made_by[good]
            .iter()
            .filter(|r| !plain || !self.is_new(**r))
            .filter(|r| {
                let r = &f.recipes[**r];
                r.digs.is_some() && r.plant.is_some() && !r.at_home && self.known(&r.knows) && r.plant.is_none_or(|b| self.known(&f.builds[b].knows)) && suits(r, lode.depth_m as f64, lode.grade as f64)
            })
            .map(|r| (*r, self.hours_of(*r) / f.recipes[*r].makes[0].1.max(1e-9)))
            .min_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)))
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
        if let Some((_, home)) = f.builds.iter().filter(|(_, b)| b.kind == BuildKind::Home && b.rooms > 0.0 && self.known(&b.knows)).min_by(|a, b| (self.plant[a.0] / a.1.rooms).total_cmp(&(self.plant[b.0] / b.1.rooms)).then(a.0.cmp(&b.0))) {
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
