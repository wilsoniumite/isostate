//! The catalogue as the sums read it: ideas, hours and walls in flat lists, one after the
//! other, so that a town can go through every recipe it knows in the time it takes to read
//! them. Made once for a region and shared by all.
//!
//! What a player may change during a game is how much a recipe takes, whether it is
//! forbidden, and what is given. What a recipe takes and whether it may be done is read
//! where it stands. But two things here follow from it (the tonnes that go through a gate,
//! and the order in which recipes are gone through), and some follow from what is given. So
//! a pack bears a mark of all that ([`Packed::mark`]), and fits only a catalogue and givens
//! of the same mark. A game that went on and one that was saved and read back then reckon
//! with the same pack, and so do not part.

use crate::given::{BRIDGE_M, HEAVY_T_HA, ROOTS_DRY, SPOILS_SOON, YEAR_HOURS};
use crate::power::{Mover, movers};
use base::*;
use facts::{Build, BuildKind, Catalogue, FarmWork, Grows, HAND_KW, Helper, Hours, Lies, Made, Task};
use std::collections::BTreeMap;

pub(crate) const TASKS: usize = 5;
pub(crate) const ALL_TASKS: [Task; TASKS] = [Task::Hauling, Task::Tending, Task::Clerking, Task::Judging, Task::BeingThere];

/// The parts of a farm's work in the order in which they are counted, each with what it asks
/// of hands: strength, or minding what one does (design page 6).
const FARM_WORK: [(FarmWork, Task); 13] = [
    (FarmWork::Plough, Task::Hauling),
    (FarmWork::Sow, Task::Tending),
    (FarmWork::Weed, Task::Tending),
    (FarmWork::Water, Task::Tending),
    (FarmWork::Reap, Task::Tending),
    (FarmWork::Lift, Task::Tending),
    (FarmWork::Pick, Task::Tending),
    (FarmWork::Hay, Task::Tending),
    (FarmWork::Thresh, Task::Tending),
    (FarmWork::Beasts, Task::Tending),
    (FarmWork::Fell, Task::Hauling),
    (FarmWork::Cart, Task::Hauling),
    (FarmWork::Other, Task::Tending),
];

/// From where to where in one of the long lists.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Span {
    from: u32,
    to: u32,
}

impl Span {
    pub fn of<T>(self, list: &[T]) -> &[T] {
        &list[self.from as usize..self.to as usize]
    }
}

fn put<T>(list: &mut Vec<T>, more: impl IntoIterator<Item = T>) -> Span {
    let from = list.len() as u32;
    list.extend(more);
    Span { from, to: list.len() as u32 }
}

/// Work of one trade and one task that the same machines can take a share of.
#[derive(Clone, Debug)]
pub(crate) struct Kind {
    pub trade: TradeId,
    pub task: Task,
    /// Numbers of the helpers, known or not.
    pub helps: Box<[u16]>,
}

/// So many hours of a kind, and how much of that work there is in one place in a year:
/// a machine that stands idle most days is dear by the hour ([`SCALES`]).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Work {
    pub kind: u32,
    pub scale: u8,
    pub hours: f64,
}

/// Hours a year of one kind of work in one place, in steps of eight: a pair of hands, a
/// workshop, a works, and so much that a machine is never idle. The board's page of costs
/// is reckoned by these steps; a run by somebody in particular by their own hours.
pub(crate) const SCALES: [f64; 4] = [3.0e3, 2.4e4, 1.92e5, f64::INFINITY];

fn scale(hours_a_year: f64) -> u8 {
    // Halfway between two steps, by ratio, the nearer one changes.
    SCALES[..3].iter().filter(|s| hours_a_year > **s * maths::sqrt(8.0)).count() as u8
}

pub(crate) const NO_FIRE: u32 = u32::MAX;

#[derive(Clone, Debug)]
pub(crate) struct Flat {
    pub knows: Span,
    pub work: Span,
    /// Which list of fuels.
    pub fire: u32,
    pub heat_mj: f64,
    pub kwh: f64,
    /// Of that, what lifts the water of a pit.
    pub pumps: f64,
    pub current_kwh: f64,
    pub plant: Option<BuildId>,
    /// Done at a kitchen table: by hands, and by what the way itself names.
    pub home: bool,
    /// Runs a year in a plant of size 1, or as many as one pair of hands does at home.
    pub runs: f64,
    /// Tonnes that come in and go out with a run.
    pub moves_t: f64,
    pub digs: Option<OreId>,
    pub lies: Option<Lies>,
}

#[derive(Clone, Debug)]
pub(crate) struct Built {
    pub knows: Span,
    pub parts: Span,
    /// Putting it all together, and the hands that mind it for a year.
    pub labour: Span,
    pub crew: Span,
    /// The heights it is written for, lowest first, with the build for each.
    pub rungs: Vec<(f64, BuildId)>,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Part {
    pub ways: Span,
    pub grows: Grows,
    /// Carries what is above it, so it grows with height.
    pub pier: bool,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Way {
    pub goods: Span,
    pub work: Span,
    pub knows: Span,
    /// Which of the part's ways it is.
    pub made: Made,
    /// To raise it to its place.
    pub kwh: f64,
    /// Years that the part stands when it is made so ([`crate::lasts`]).
    pub years: f64,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Packed {
    /// Of all that a player can change and that something in here was made from.
    mark: u64,
    /// First one for every trade and task, whatever is made; then earth; behind them those
    /// of recipes that have machines of their own.
    pub kinds: Vec<Kind>,
    /// Digging, carting and laying earth, by whoever usually carries and by the machines
    /// that dig. None in a world where nobody carries.
    pub earth: Option<u32>,
    /// The kinds of work on a farm, in the order of [`FARM_WORK`]. Empty in a world without
    /// farmhands.
    farm: Vec<u32>,
    pub ideas: Vec<IdeaId>,
    pub work: Vec<Work>,
    pub pairs: Vec<(GoodId, f64)>,
    pub parts: Vec<Part>,
    pub ways: Vec<Way>,
    pub fires: Vec<Span>,
    pub recipes: Vec<Flat>,
    /// Recipes so that whatever goes into one can be made by those before it, as far as
    /// that is possible.
    pub order: Vec<RecipeId>,
    pub builds: Vec<Built>,
    /// By good: the builds it goes into. By build: the recipes done in it.
    pub built_of: Vec<Vec<BuildId>>,
    pub done_in: Vec<Vec<RecipeId>>,
    /// By good: is there a way that is gone for its own sake? Gold is dug, though a little falls
    /// off beside copper; slag is not.
    pub sought: Vec<bool>,
    pub movers: Vec<Mover>,
    /// Goods that are electricity.
    pub current: Vec<GoodId>,
    /// What keeps through a winter and feeds a beast, with its measures in a tonne.
    pub fodder: Vec<(GoodId, f64)>,
    /// Who does a task when nobody is named.
    pub usual: [Option<TradeId>; TASKS],
    pub farmhand: Option<TradeId>,
    pub mason: Option<TradeId>,
}

impl Packed {
    /// The kind of work of a trade and task, whatever is being made.
    pub fn general(&self, trade: TradeId, task: Task) -> u32 {
        (trade.index() * TASKS + task as usize) as u32
    }

    /// The kind of work of one part of a farm's year.
    pub fn on_farm(&self, work: FarmWork) -> Option<u32> {
        let at = FARM_WORK.iter().position(|w| w.0 == work)?;
        self.farm.get(at).copied()
    }

    /// Was it made from a catalogue and givens like these?
    pub fn fits(&self, all: &Catalogue, givens: &Givens) -> bool {
        self.recipes.len() == all.recipes.len()
            && self.builds.len() == all.builds.len()
            && self.built_of.len() == all.goods.len()
            && self.mark == Self::mark(all, givens)
    }

    /// One number for everything in here that a player can change: what each recipe takes,
    /// and the givens that are read while packing.
    fn mark(all: &Catalogue, givens: &Givens) -> u64 {
        // Asked twice a day of every recipe there is, so each number gets one turn of the
        // scramble and not four.
        let and = |mark: u64, n: u64| (mark ^ n).wrapping_mul(0xff51_afd7_ed55_8ccd).rotate_left(31);
        let given = [&YEAR_HOURS, &HEAVY_T_HA, &ROOTS_DRY, &SPOILS_SOON, &BRIDGE_M, &HAND_KW];
        let first = given.iter().fold(key_of("packed").0, |mark, g| and(mark, givens.get(g).to_bits()));
        let takes = |mark: u64, r: &facts::Recipe| {
            let begins = and(mark, r.takes.len() as u64);
            r.takes.iter().fold(begins, |mark, (good, much)| and(and(mark, good.0 as u64), much.to_bits()))
        };
        all.recipes.rows().iter().fold(first, takes)
    }

    pub fn of(all: &Catalogue, givens: &Givens) -> Packed {
        let mut named: Vec<Vec<u16>> = vec![Vec::new(); all.recipes.len()];
        for (n, h) in all.helpers.iter().enumerate() {
            h.recipes.iter().for_each(|r| named[r.index()].push(n as u16));
        }
        let usual = ALL_TASKS.map(|task| who(all, task));
        let hauler = usual[Task::Hauling as usize];
        let farmhand = all.trade("farmhand").or(hauler);
        let packed = Packed { usual, farmhand, ..Packed::default() };
        let mut making = Making { all, givens, hauler, named, found: BTreeMap::new(), fire_of: BTreeMap::new(), packed };
        making.kinds();
        making.recipes();
        making.builds();
        let mut packed = making.packed;
        packed.mark = Self::mark(all, givens);

        packed.built_of = vec![Vec::new(); all.goods.len()];
        packed.done_in = vec![Vec::new(); all.builds.len()];
        packed.sought = vec![false; all.goods.len()];
        for (_, r) in all.recipes.iter() { if let Some((g, _)) = r.makes.first() { packed.sought[g.index()] = true; } }
        for (id, build) in all.builds.iter() {
            for (good, _) in build.parts.iter().flat_map(|p| &p.ways).flat_map(|w| &w.goods) {
                let of = &mut packed.built_of[good.index()];
                if of.last() != Some(&id) {
                    of.push(id);
                }
            }
        }
        for (id, recipe) in all.recipes.iter() {
            if let Some(build) = recipe.plant {
                packed.done_in[build.index()].push(id);
            }
        }

        packed.mason = all.trade("mason").or(usual[Task::Tending as usize]);
        packed.current = all.goods.iter().filter(|(_, g)| g.is_current()).map(|(id, _)| id).collect();
        packed.fodder = fodder(all, givens);
        packed.movers = movers(all, givens);
        packed.order = order(all);
        packed
    }
}

/// Who does a task when nobody is named: whoever usually does, or else whoever does it best.
fn who(all: &Catalogue, task: Task) -> Option<TradeId> {
    let usual = all.trades.iter().find(|(_, t)| t.usual_for.contains(&task)).map(|(id, _)| id);
    let skill = |t: &facts::Trade| t.does.iter().find(|d| d.0 == task).map_or(0.0, |d| d.1);
    usual.or_else(|| {
        let able = all.trades.iter().filter(|(_, t)| skill(t) > 0.0);
        able.max_by(|a, b| skill(a.1).total_cmp(&skill(b.1)).then(b.0.cmp(&a.0))).map(|(id, _)| id)
    })
}

struct Making<'a> {
    all: &'a Catalogue,
    givens: &'a Givens,
    /// Whoever carries when nobody else is named.
    hauler: Option<TradeId>,
    /// By recipe: the helpers that name it.
    named: Vec<Vec<u16>>,
    found: BTreeMap<(TradeId, Task, Vec<u16>), u32>,
    fire_of: BTreeMap<Vec<GoodId>, u32>,
    packed: Packed,
}

impl Making<'_> {
    /// Does a machine dig? It helps where ground is opened, and it helps whoever usually
    /// carries. In the facts a shovel stands at the trade of the labourer so that a cutting
    /// can have one; that does not make it carry bricks up a wall.
    fn digs(&self, h: &Helper) -> bool {
        h.task == Task::Hauling
            && self.hauler.is_some_and(|who| h.trades.contains(&who))
            && h.recipes.iter().any(|r| self.all.recipes[*r].digs.is_some())
    }

    fn kinds(&mut self) {
        for trade in self.all.trades.ids() {
            for task in ALL_TASKS {
                let helps = self.all.helpers.iter().enumerate().filter(|(_, h)| {
                    // What takes one part of a farm's year is no help in the rest of it. The
                    // same machine may help another trade at anything.
                    h.task == task
                        && (h.does.is_empty() || self.packed.farmhand != Some(trade))
                        && h.helps(trade, None)
                        && !(self.hauler == Some(trade) && self.digs(h))
                });
                let helps = helps.map(|(n, _)| n as u16).collect();
                self.packed.kinds.push(Kind { trade, task, helps });
            }
        }
        // Earth is work of its own: what digs is of use there, and neither a crane nor a
        // forklift is.
        if let Some(trade) = self.hauler {
            let helps = self.all.helpers.iter().enumerate().filter(|(_, h)| self.digs(h)).map(|(n, _)| n as u16).collect();
            self.packed.earth = Some(self.packed.kinds.len() as u32);
            self.packed.kinds.push(Kind { trade, task: Task::Hauling, helps });
        }
        let Some(trade) = self.packed.farmhand else { return };
        for (work, task) in FARM_WORK {
            let takes = |h: &Helper| if h.does.is_empty() { h.task == task } else { h.does.contains(&work) };
            let helps = self.all.helpers.iter().enumerate().filter(|&(_, h)| {
                takes(h) && !self.digs(h) && h.helps(trade, None)
            });
            let helps = helps.map(|(n, _)| n as u16).collect();
            self.packed.farm.push(self.packed.kinds.len() as u32);
            self.packed.kinds.push(Kind { trade, task, helps });
        }
    }

    /// `home` is for what is made at a kitchen table. The machines of the trade stand in
    /// works, so there only those help that name this very way of making. And in works only those that are of use for what is
    /// made: a spinning machine twists no rope.
    fn kind(&mut self, trade: TradeId, task: Task, recipe: Option<RecipeId>, home: bool) -> u32 {
        let general = self.packed.general(trade, task);
        let Some(recipe) = recipe else { return general };
        let usual = &self.packed.kinds[general as usize].helps;
        let mut helps = if home { Vec::new() } else { usual.iter().copied().filter(|n| self.all.helpers[*n as usize].helps(trade, Some(recipe))).collect() };
        helps.extend(self.named[recipe.index()].iter().filter(|n| self.all.helpers[**n as usize].task == task));
        helps.sort_unstable();
        helps.dedup();
        if helps[..] == usual[..] {
            return general;
        }
        let next = self.packed.kinds.len() as u32;
        let kind = *self.found.entry((trade, task, helps.clone())).or_insert(next);
        if kind == next {
            self.packed.kinds.push(Kind { trade, task, helps: helps.into_boxed_slice() });
        }
        kind
    }

    /// `a_year` is how often in a year the hours are worked in one place.
    fn hours(&mut self, hours: &[Hours], recipe: Option<RecipeId>, home: bool, a_year: f64) -> Span {
        let mut work = Vec::with_capacity(hours.len());
        for h in hours.iter().filter(|h| h.hours > 0.0) {
            work.push(Work { kind: self.kind(h.trade, h.task, recipe, home), scale: scale(h.hours * a_year), hours: h.hours });
        }
        put(&mut self.packed.work, work)
    }

    fn recipes(&mut self) {
        let all = self.all;
        let year = self.givens.get(&YEAR_HOURS);
        for (id, r) in all.recipes.iter() {
            let hands: f64 = r.hours.iter().map(|h| h.hours).sum();
            let runs = if r.plant.is_some() && r.runs_a_year > 0.0 { r.runs_a_year } else { year / hands.max(0.01) };
            let home = r.at_home && r.plant.is_none();
            let fire = if r.heat_mj > 0.0 { self.fire(&r.fuels) } else { NO_FIRE };
            let weight = |list: &[(GoodId, f64)]| list.iter().map(|(g, n)| n * all.goods[*g].weight_t).sum::<f64>();
            let flat = Flat {
                knows: put(&mut self.packed.ideas, r.knows.iter().copied()),
                work: self.hours(&r.hours, Some(id), home, runs),
                fire,
                heat_mj: r.heat_mj,
                // What turns a dam's own turbines is the river, and that is no engine of anybody's.
                kwh: if r.plant.is_some_and(|b| crate::is_dam(all, id, b)) { 0.0 } else { r.power_kwh },
                pumps: r.pumps_kwh,
                current_kwh: r.electric_kwh,
                plant: r.plant,
                home,
                runs,
                moves_t: weight(&r.takes) + weight(&r.makes),
                digs: r.digs,
                lies: r.lies,
            };
            self.packed.recipes.push(flat);
        }
    }

    fn fire(&mut self, fuels: &[GoodId]) -> u32 {
        if let Some(known) = self.fire_of.get(fuels) {
            return *known;
        }
        let span = put(&mut self.packed.pairs, burning(self.all, fuels.iter().copied()));
        self.packed.fires.push(span);
        let number = self.packed.fires.len() as u32 - 1;
        self.fire_of.insert(fuels.to_vec(), number);
        number
    }

    fn builds(&mut self) {
        let all = self.all;
        for (id, b) in all.builds.iter() {
            let mut parts = Vec::with_capacity(b.parts.len());
            for part in &b.parts {
                let mut ways = Vec::with_capacity(part.ways.len());
                for (n, way) in part.ways.iter().enumerate() {
                    ways.push(Way {
                        goods: put(&mut self.packed.pairs, way.goods.iter().copied()),
                        // Whoever builds hires a machine for the days it is needed.
                        work: self.hours(&way.hours, None, false, f64::INFINITY),
                        knows: put(&mut self.packed.ideas, way.knows.iter().copied()),
                        made: Made { way: n as u16, material: way.material },
                        kwh: way.power_kwh.max(0.0),
                        years: crate::lasts(all, part, way),
                    });
                }
                parts.push(Part {
                    ways: put(&mut self.packed.ways, ways),
                    grows: part.grows,
                    pier: b.kind == BuildKind::WayPiece && CARRIES.iter().any(|name| part.name.contains(name)),
                });
            }
            let built = Built {
                knows: put(&mut self.packed.ideas, b.knows.iter().copied()),
                parts: put(&mut self.packed.parts, parts),
                labour: self.hours(&b.hours, None, false, f64::INFINITY),
                crew: self.hours(&b.crew, None, false, 1.0),
                rungs: rungs(all, self.givens, id),
            };
            self.packed.builds.push(built);
        }
    }
}

/// Those of some goods that burn, with the megajoules in a measure.
pub(crate) fn burning(all: &Catalogue, goods: impl Iterator<Item = GoodId>) -> Vec<(GoodId, f64)> {
    goods.filter_map(|g| Some((g, all.goods.get(g)?.burns?.mj))).filter(|(_, mj)| *mj > 0.0).collect()
}

/// What a beast is fed beside grass and hay, by the farms' own list ([`crate::feed`]): measures for a dry tonne.
fn fodder(all: &Catalogue, givens: &Givens) -> Vec<(GoodId, f64)> { crate::feed(all, givens).corn.into_iter().map(|(g, dry)| (g, 1.0 / dry)).collect() }

/// The parts of a bridge that stand on the ground and carry the rest, by the names they have
/// in the facts.
const CARRIES: [&str; 3] = ["pier", "trestle", "tower"];

/// How high something stands that carries a way. One that is written at several heights bears
/// its own in its name (`viaduct_40_metre`), should its entry not say it.
fn stands_m(b: &Build, givens: &Givens) -> f64 {
    let named = || b.name.strip_suffix(METRE)?.rsplit('_').next()?.parse::<f64>().ok();
    let high = if b.high_m > 0.0 { b.high_m } else { named().unwrap_or(givens.get(&BRIDGE_M)) };
    high.max(1.0)
}

const METRE: &str = "_metre";

/// A viaduct is written at several heights under names that differ by a number
/// (`viaduct_metre`, `viaduct_40_metre`). Whoever asks for the plain one gets all of them.
pub(crate) fn rungs(all: &Catalogue, givens: &Givens, id: BuildId) -> Vec<(f64, BuildId)> {
    let build = &all.builds[id];
    let mut rungs = vec![(stands_m(build, givens), id)];
    let Some(stem) = build.name.strip_suffix(METRE) else { return rungs };
    for (other, b) in all.builds.iter() {
        let number = b.name.strip_suffix(METRE).and_then(|s| s.strip_prefix(stem)).and_then(|s| s.strip_prefix('_'));
        if number.is_some_and(|n| n.parse::<f64>().is_ok()) {
            rungs.push((stands_m(b, givens), other));
        }
    }
    rungs.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    rungs
}

/// Goes up from what the land gives, a storey at a time, and notes which recipes can be
/// done on each: everything they take can be made on the storeys below.
fn order(all: &Catalogue) -> Vec<RecipeId> {
    let mut had = vec![false; all.goods.len()];
    let mut have = |g: GoodId| had[g.index()] = true;
    for crop in all.crops.rows() {
        crop.gives.iter().for_each(|g| have(g.0));
    }
    for herd in all.herds.rows() {
        have(herd.good);
        herd.leaves().for_each(&mut have);
    }
    all.good(facts::load::TIMBER).into_iter().for_each(&mut have);

    let mut order = Vec::with_capacity(all.recipes.len());
    let mut left: Vec<RecipeId> = all.recipes.ids().collect();
    let mut stands = vec![false; all.builds.len()];
    loop {
        for (id, build) in all.builds.iter() {
            let way = |w: &facts::PartWay| w.goods.iter().all(|g| had[g.0.index()]);
            stands[id.index()] = stands[id.index()] || build.parts.iter().all(|p| p.ways.iter().any(way));
        }
        let can = |id: &RecipeId| {
            let r = &all.recipes[*id];
            r.takes.iter().chain(&r.wears).all(|g| had[g.0.index()])
                && (r.heat_mj <= 0.0 || r.fuels.iter().any(|g| had[g.index()]))
                && r.plant.is_none_or(|b| stands[b.index()])
        };
        let (now, later): (Vec<RecipeId>, Vec<RecipeId>) = left.iter().copied().partition(can);
        if now.is_empty() {
            // Nobody could ever begin these from the ground. A region may still have what
            // they take: a player can give it.
            order.extend(later);
            return order;
        }
        for id in &now {
            all.recipes[*id].makes.iter().for_each(|g| had[g.0.index()] = true);
        }
        order.extend(now);
        left = later;
    }
}
