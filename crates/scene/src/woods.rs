//! Trees, shrubs and flowers (design pages 5, 16 and 17).
//!
//! A wood is as large as the timber in it, and thick: where some was felled there is a gap
//! with stumps and saplings, not a thinner wood. It has a ragged edge, and one or two kinds
//! to a stand. Whatever was planted stands in rows.
//!
//! Each tree has a place of its own for good, drawn from a net of its own that knows neither
//! tracts nor patches. From further off fewer of the same trees are drawn, and larger, so a
//! wood keeps its shape and its shade as one comes nearer.

pub(crate) mod stands;

use crate::fields::plan::{Lot, Plan};
use crate::fields::{On, Seasonal};
use crate::ground::grain::{slow, sway, unit};
use crate::ground::lay::Laid;
use crate::ground::net::LAST_FINE;
use crate::ground::sky::Skies;
use crate::ground::zones::{Footing, footing};
use crate::ground::Scope;
use crate::inner::Tree;
use crate::water::by_month;
use crate::{LARGER, Lit, Placed, When};
use base::*;
use board::Thing;
use facts::{Plant, PlantShape};
use kit::{AnimalState, FieldPart, Ink, Piece, PieceWhat, TreeState};
use land::{Tract, Use};
use record::Sight;
use stands::{SHADE_YEARS, Stand, choose, likes_it, stand_of};
use std::collections::BTreeMap;

/// Metres from one wood to the next where half the land is wooded.
pub(crate) const WAVE_M: f64 = 650.0;
/// Metres between the places where a tree may stand.
const TREE_M: f64 = 17.0;
const SHRUB_M: f64 = 25.0;
/// The largest patch in which one sees that planted trees stand in rows.
const ROWS_TO: u8 = 3;
/// Trees in a wood are of all ages; the usual one is so tall beside a grown one.
const USUAL: f64 = 0.74;
/// What grows as tall as this is a tree to whoever looks down from the hills, and is seen from as far:
/// figs, baobabs and palms have no timber that anybody counts, and so are sown with the shrubs.
const TREE_TALL_M: f64 = 6.0;
/// °C at which what sleeps through the winter wakes, and lets its leaves go again.
const AWAKE_C: f32 = 5.5;

/// What a piece will be once the month is known.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Costume {
    /// The same all year.
    Same(Piece),
    /// A tree under the sky of a tract: in leaf, turning, or bare.
    /// `blooms` is the month of its flowers, for a kind that is seen to flower from afar.
    Tree { key: Key, shape: PlantShape, tall: u16, hard: bool, sheds: bool, blooms: Option<u8>, tract: TractId, turn: u8 },
    /// A beast, which has a thicker coat in the cold and young ones in spring.
    Beast { key: Key, male: bool, state: AnimalState, tract: TractId, turn: u8 },
}

impl Costume {
    pub fn on(&self, sight: &Sight, when: When) -> Piece {
        match self {
            Costume::Same(p) => p.clone(),
            Costume::Tree { key, shape, tall, hard, sheds, blooms, tract, turn } => {
                let t = sight.land.tracts.get(*tract);
                let state = match t {
                    Some(t) if blooms.is_some_and(|m| in_flower(t, m, when, *turn)) => TreeState::InFlower,
                    Some(t) if *sheds => leaves(t, when, *turn),
                    _ => TreeState::Leaf,
                };
                Piece { what: PieceWhat::Tree { key: *key, shape: *shape, tall: *tall, hard: *hard, state }, turn: *turn }
            }
            Costume::Beast { key, male, state, tract, turn } => {
                let state = sight.land.tracts.get(*tract).map_or(*state, |t| coat(t, when, *state, *turn));
                Piece { what: PieceWhat::Animal { key: *key, male: *male, state }, turn: *turn }
            }
        }
    }
}

/// Trees do not all turn in one week: in what month it is for one of them.
fn month_of(when: When, turn: u8) -> f32 { when.season * 12.0 + (turn % 4) as f32 * 0.22 - 0.33 }

/// Leaves come when the days grow warm and go when they grow cold, and in a country without
/// winter they fall in the dry months.
fn leaves(t: &Tract, when: When, turn: u8) -> TreeState {
    let month = month_of(when, turn);
    let now = by_month(&t.warmth_c, month - 0.4);
    let (coldest, warmest) = t.warmth_c.iter().fold((f32::MAX, f32::MIN), |(lo, hi), c| (lo.min(*c), hi.max(*c)));
    if coldest > 9.0 {
        // The rain of three months, or a wet fortnight in the dry time would bring the leaves back. One
        // bears less of it than the next, so no line runs through a wood where a tract ends.
        let rain = [1.8, 0.8, -0.2].map(|ago| by_month(&t.rain_mm, month - ago)).iter().sum::<f32>() / 3.0;
        let bears = 18.0 * (0.7 + 0.2 * (turn % 4) as f32);
        return if rain < bears && now > 12.0 { TreeState::Bare } else { TreeState::Leaf };
    }
    let falling = by_month(&t.warmth_c, month + 0.6) < by_month(&t.warmth_c, month - 0.6);
    // They turn on the last part of the way from summer down to the cold, which is short where the
    // summer is cool: there eleven degrees are as warm as it ever gets.
    let turns = (AWAKE_C + 0.4 * (warmest - AWAKE_C)).min(11.0);
    if now < AWAKE_C { TreeState::Bare } else if falling && now < turns { TreeState::Autumn } else { TreeState::Leaf }
}

/// The middle of the weeks in which something flowers here, in months from the first of January. It is the
/// month that the facts give, turned round in the south; or, where it is still too cold for leaves when the
/// first of them should open, so much later. None where no month is warm enough. `half` is half of those weeks.
pub(crate) fn flowers(t: &Tract, month: f32, half: f32) -> Option<f32> {
    const A_DAY: f32 = 1.0 / 30.0;
    let month = month + if crate::fields::crops::is_south(t) { 6.0 } else { 0.0 };
    let later = (0..360).map(|k| k as f32 * A_DAY).find(|k| by_month(&t.warmth_c, month + k - half - 0.4) >= AWAKE_C)?;
    Some((month + later).rem_euclid(12.0))
}

/// Four weeks of it.
fn in_flower(t: &Tract, month: u8, when: When, turn: u8) -> bool {
    const HALF: f32 = 0.5;
    flowers(t, month as f32 + 0.5, HALF).is_some_and(|m| { let off = (month_of(when, turn) - m).rem_euclid(12.0); off.min(12.0 - off) <= HALF })
}

fn coat(t: &Tract, when: When, state: AnimalState, turn: u8) -> AnimalState {
    let month = when.season * 12.0;
    let now = by_month(&t.warmth_c, month);
    if now < 1.0 { return AnimalState::WinterCoat; }
    let rising = by_month(&t.warmth_c, month + 0.6) > by_month(&t.warmth_c, month - 0.6);
    if turn % 3 == 0 && rising && now > 6.0 && now < 15.0 { AnimalState::WithYoung } else { state }
}

/// How wide the crown of a grown tree is beside its height.
fn crown(shape: PlantShape) -> f64 {
    match shape {
        PlantShape::Conifer => 0.34,
        PlantShape::Broadleaf | PlantShape::Mangrove => 0.52,
        PlantShape::Umbrella => 0.9,
        PlantShape::Palm => 0.42,
        PlantShape::Cactus | PlantShape::Reed => 0.45,
        _ => 1.0,
    }
}

/// Height in decimetres, in steps, so that trees nearly alike are one piece.
fn decimetres(metres: f64) -> u16 {
    let step = if metres > 6.0 { 25.0 } else if metres > 2.0 { 8.0 } else { 3.0 };
    ((metres * 10.0 / step).round().max(1.0) * step) as u16
}

/// Which trees are drawn in a patch of a size, and how much larger each. First how many times
/// four of their places are taken together and only one of the four is looked at; then the share
/// of those that are drawn. Whatever is drawn from afar is drawn from near by as well, so a wood
/// keeps its shape as one comes closer, all the way from the whole region down to one tree.
fn drawn(size: u8) -> (u32, f64, f64) {
    match size {
        0 | 1 => (0, 1.0, 1.0),
        2 => (0, 0.55, 1.32),
        n => { let level = n as u32 - 2; (level, 1.0, 0.95 * (1u32 << level) as f64) }
    }
}

/// The giants of a rainforest have crowns two and three times as wide as those of other woods. Where one tree stands for hundreds that made blots of them, larger
/// than the villages beside them, which shrank as one came near. From afar more of them are drawn, and each as wide as any other tree: so much of its width is left.
fn among_others(plant: &Plant, size: u8) -> f64 {
    /// The crown of a usual tree of a wood, in metres of life.
    const USUAL_CROWN_M: f64 = 15.0;
    let wide = crown(plant.shape) * plant.tall_m;
    let share = (USUAL_CROWN_M / wide.max(1.0)).min(1.0);
    // Near by each is as large as it is, and it comes to that by degrees. The higher one of them stands, the wider it spreads beside its height, so from
    // afar more than the share is taken off.
    maths::pow(share, match size { 0..=2 => 0.0, 3 => 0.6, 4 => 1.1, _ => 1.5 })
}

/// The stands met so far in a patch, by their place in the net of stands.
struct Stands<'a, 's> { scope: &'a Scope<'s>, trees: BTreeMap<(i64, i64), Stand>, plants: BTreeMap<(i64, i64), Stand>, likes: BTreeMap<(TractId, bool), Vec<(PlantId, f64)>>, next_door: BTreeMap<(i64, i64), Stand> }

impl Stands<'_, '_> {
    /// The stand or drift that a spot belongs to, and its middle. From high up one stand speaks for all of so wide a square:
    /// more kinds could not be told apart.
    fn place(&self, at: [f64; 2], trees: bool) -> ((i64, i64), [f64; 2]) {
        let square = crate::ground::side_m(self.scope.size) / 32.0;
        stand_of(if square > stands::STAND_M { at.map(|m| ((m / square).floor() + 0.5) * square) } else { at }, !trees)
    }

    fn at(&mut self, at: [f64; 2], trees: bool) -> Stand {
        let (id, middle) = self.place(at, trees);
        let known = if trees { &mut self.trees } else { &mut self.plants };
        if let Some(s) = known.get(&id) { return *s; }
        let likes = &mut self.likes;
        // The ground in the middle of a stand decides, or the ground here if that is water.
        let mut ground = |p: [f64; 2]| {
            let of = self.scope.sight.land.tract_at(Spot::from_m(p[0], p[1]))?;
            let t = self.scope.sight.land.tracts.get(of).filter(|t| !t.is_water())?;
            let (on, _) = self.scope.natural(p)?;
            let terrain = &self.scope.sight.land.terrain;
            let c = terrain.triangles[on as usize].map(|c| c as usize);
            let damp = c.iter().map(|v| terrain.damp[*v] as f64 / 255.0).sum::<f64>() / 3.0;
            let steep = c.iter().map(|v| { let l = self.scope.relief.lean[*v]; maths::hypot(l[0] as f64, l[1] as f64) }).sum::<f64>() / 3.0;
            let likes = likes.entry((of, trees)).or_insert_with(|| likes_it(&self.scope.sight.facts, t, trees));
            Some(choose(&self.scope.sight.facts, t, likes, id, terrain.rock[c[0]], damp, steep, trees))
        };
        let Some(stand) = ground(middle) else { return ground(at).unwrap_or_default() };
        known.insert(id, stand);
        stand
    }

    /// The trees of a wood at a spot. A wood runs on over the edge of its tract (`Skies`). Where none of its trees would do on
    /// the ground next door they are of the kinds that grow nearest, or there would be the floor of a wood and nothing on it.
    fn of_a_wood(&mut self, at: [f64; 2]) -> Stand {
        let own = self.at(at, true);
        if own.kinds[0].is_some() { return own; }
        let (id, middle) = self.place(at, true);
        if let Some(s) = self.next_door.get(&id) { return *s; }
        let (all, here) = (&self.scope.sight.land.tracts, Spot::from_m(middle[0], middle[1]));
        let mut round: Vec<(f64, &Tract)> = self.scope.tracts.iter().map(|t| &all[*t]).filter(|t| !t.is_water()).map(|t| (t.middle.far(here), t)).filter(|t| t.0 < Skies::margin_m()).collect();
        round.sort_by(|a, b| a.0.total_cmp(&b.0));
        let kinds = |t: &Tract| choose(&self.scope.sight.facts, t, &likes_it(&self.scope.sight.facts, t, true), id, t.rock, t.wet as f64, t.slope as f64, true);
        let stand = round.into_iter().map(|(_, t)| kinds(t)).find(|s| s.kinds[0].is_some()).unwrap_or(own);
        self.next_door.insert(id, stand);
        stand
    }
}

/// Metres from the middle of a stack of logs to its end, as it is drawn.
const STACK_M: f64 = 8.5;

/// One plant about to be put down.
struct Growing<'a> { id: PlantId, plant: &'a Plant, at: [f64; 2], key: Key, tall_m: f64, state: Option<TreeState>, tract: TractId, larger: f64 }

fn put(scope: &Scope, g: Growing, out: &mut Laid) {
    let tall = decimetres(g.tall_m);
    // A kind has a leaf of its own, and few of it are of another shade: a stand is one green
    // and not a chequerboard.
    let turn = ((g.plant.key.0 >> 7) % 4) as u8;
    let turn = if unit(g.key, 81) < 0.12 { (turn + 1) % 4 } else { turn };
    let costume = match g.state {
        Some(state) => Costume::Same(Piece { what: PieceWhat::Tree { key: g.plant.key, shape: g.plant.shape, tall, hard: g.plant.hard, state }, turn }),
        None => {
            // What only shows in its month is put down in its month, below. The rest keep standing
            // and change what they wear.
            let blooms = g.plant.flowers.filter(|_| g.plant.shape != PlantShape::Flower).map(|m| m.0);
            Costume::Tree { key: g.plant.key, shape: g.plant.shape, tall, hard: g.plant.hard, sheds: g.plant.sheds, blooms, tract: g.tract, turn }
        }
    };
    let piece = out.piece(costume);
    let own = 0.88 + 0.26 * unit(g.key, 82);
    // Seen from afar one crown stands for several: it is wider and not as much taller.
    let (wide, high) = ((LARGER as f64 * own * g.larger) as f32, (LARGER as f64 * own * maths::sqrt(g.larger)) as f32);
    let placed = Placed {
        piece,
        at: scope.stand(g.at, -0.15),
        turn: (unit(g.key, 83) * maths::TAU) as f32,
        size: [wide, high, wide],
        of: Thing::Plant(g.id),
        risen: 1.0,
        lit: Lit::default(), climbs: 0.0,
    };
    // What only shows while it is out comes and goes with its month.
    match g.plant.flowers.filter(|_| g.plant.shape == PlantShape::Flower) {
        Some(m) => out.seasonal.push(Seasonal { placed, on: On::Blooms { tract: g.tract, month: m.0 as f32 + 0.5 } }),
        None => out.patch.placed.push(placed),
    }
}

/// Everything that grows in a patch and is not a crop. Of the woods of a whole country, seen from so high that nobody can
/// tell one field from the next, the trees are the same that stand there from near by, but few and each for hundreds.
pub(crate) fn plant(scope: &Scope, planted: &[Tree], out: &mut Laid) {
    gardens(scope, planted, out);
    let mut stands = Stands { scope, trees: BTreeMap::new(), plants: BTreeMap::new(), likes: BTreeMap::new(), next_door: BTreeMap::new() };
    trees(scope, &mut stands, out);
    if scope.size <= ROWS_TO { rows(scope, &mut stands, out); }
    if scope.size <= LAST_FINE { shrubs(scope, &mut stands, out); }
}

/// Trees that somebody planted by his house: apples and pears where it is cool, and whatever is
/// broad and gives shade elsewhere.
fn gardens(scope: &Scope, planted: &[Tree], out: &mut Laid) {
    for t in planted {
        let (x, y) = t.at.m();
        if !scope.is_mine([x, y]) || scope.is_beyond([x, y], 2.0 * t.larger) || scope.is_wet([x, y]) || scope.courses.bank([x, y]).is_some_and(|b| b.off < 2.0 * t.larger) { continue; }
        let Some(tract) = scope.sight.land.tract_at(t.at) else { continue };
        let costume = Costume::Tree { key: Key(0), shape: PlantShape::Broadleaf, tall: decimetres(t.tall_m), hard: true, sheds: true, blooms: (unit(t.key, 5) < 0.4).then_some(3), tract, turn: (unit(t.key, 2) * 4.0) as u8 };
        let piece = out.piece(costume);
        let size = LARGER as f64 * (0.8 + 0.25 * unit(t.key, 3));
        let (wide, high) = ((size * t.larger) as f32, (size * maths::pow(t.larger, 0.7)) as f32);
        out.patch.placed.push(Placed { piece, at: scope.stand([x, y], -0.1), turn: (unit(t.key, 4) * maths::TAU) as f32, size: [wide, high, wide], of: Thing::Tract(tract), risen: 1.0, lit: Lit::default(), climbs: 0.0 });
    }
}

/// Every place of a net of places that falls in this patch. With a level of one, only one place
/// of every four neighbours, with two one of sixteen, and always the same ones.
fn places(scope: &Scope, step: f64, level: u32, of: Key, mut f: impl FnMut([f64; 2], Key)) {
    let [w, s, e, n] = scope.area;
    let cell = |v: f64| (v / (step * (1u32 << level) as f64)).floor() as i64;
    for j in cell(s)..=cell(n) {
        for i in cell(w)..=cell(e) {
            let (mut i, mut j) = (i, j);
            for l in 0..level {
                let one = (of.and(77 + (level - l) as u64).and(i as u64).and(j as u64).0 >> 40) & 3;
                (i, j) = (i * 2 + (one & 1) as i64, j * 2 + (one >> 1) as i64);
            }
            let key = of.and(i as u64).and(j as u64);
            let at = [(i as f64 + unit(key, 1)) * step, (j as f64 + unit(key, 2)) * step];
            if scope.is_mine(at) { f(at, key); }
        }
    }
}

/// What may stand at a spot of a lot.
enum Grown {
    Nothing,
    /// A tree of the wood, so tall beside a grown one; and how thick they stand round it, beside a wood.
    Tree(f64, f64),
    /// One of those that somebody planted in rows.
    Planted,
    Sapling,
    Stump,
    Stack,
}

/// How tall the trees of planted ground are by now beside grown ones of their kind.
fn since_planted(plan: &Plan, plant: &Plant) -> f64 { ((plan.planted + 1.5) / plant.grown_years.max(5.0)).clamp(0.06, USUAL) }

/// For how many years the ground of a tract has been used so: the mean of its hectares.
pub(crate) fn years(t: &Tract, what: Use, day: Day) -> f64 {
    let (m2, all) = t.held.iter().filter(|h| h.what == what).fold((0.0, 0.0), |(m2, all), h| (m2 + h.m2 as f64, all + h.m2 as f64 * day.years_since(h.since)));
    if m2 > 0.0 { all / m2 } else { 0.0 }
}

/// How tall the trees have grown that come up on ground which a tract has given up, beside grown ones. Scrub comes first, and it is a lifetime
/// before there is a wood again.
pub(crate) fn come_up(t: &Tract, day: Day) -> f64 { maths::ease(2.0, 40.0, years(t, Use::Idle, day)) }
/// Lower than this it is scrub.
pub(crate) const SCRUB: f64 = 0.3;

/// Trees on open ground stand near one another, with wide clearings between: where one seeds
/// itself there will be more. The mean over the land is one.
fn clumps(at: [f64; 2], wave_m: f64, of: Key) -> f64 { THICKEST * maths::ease(0.52, 0.86, slow(at, wave_m, of)) }
const THICKEST: f64 = 4.2;

fn grown(size: u8, plan: &Plan, lot: &Lot, foot: &Footing, at: [f64; 2], key: Key) -> Grown {
    let luck = unit(key, 9);
    let clump = || clumps(at, 230.0, key_of("trees by themselves"));
    // How thick they stand where one does, and at least so many. Nearly nobody has such luck, and only he is asked where he stands.
    let by_itself = |share: f64, least: f64| (luck < (share * THICKEST).max(least)).then(|| (share * clump()).max(least)).filter(|thick| luck < *thick);
    let age = USUAL * (0.8 + 0.4 * unit(key, 10));
    match lot.what {
        Use::Wood => {
            if foot.grain < plan.stock.held as f64 { return Grown::Tree(age, 1.0); }
            // What is missing from a wood that somebody keeps was felled.
            felled(luck)
        }
        Use::Idle => {
            let (up, wood) = (plan.stock.come_up as f64, foot.grain < foot.cover);
            if wood && up > SCRUB { return Grown::Tree(age * up, 1.0); }
            // What stood in the field stays.
            if luck < ALONE { return Grown::Tree(age, ALONE); }
            let scrub = if wood { 4.0 * up } else if foot.cover > 0.02 { 0.4 * up * clump() } else { 0.0 };
            if luck < scrub { Grown::Sapling } else { Grown::Nothing }
        }
        Use::Wild | Use::Common => {
            if foot.grain < foot.cover { return Grown::Tree(age, 1.0); }
            // Trees stood here until last month.
            if foot.grain < foot.cover + plan.stock.cut as f64 { return felled(luck); }
            // A few stand by themselves on open ground.
            match by_itself(0.05 * foot.cover.max(0.0), 0.0) { Some(thick) => Grown::Tree(age * 0.85, thick), None => Grown::Nothing }
        }
        // In the hedges, over the cattle, and in gardens. One that stood in a field stays when that is laid down to grass.
        Use::Pasture => by_itself(0.012, ALONE).map_or(Grown::Nothing, |thick| Grown::Tree(age, thick)),
        Use::Town => by_itself(0.012, 0.0).map_or(Grown::Nothing, |thick| Grown::Tree(age * 0.8, thick)),
        Use::Meadow | Use::Plough if luck < ALONE && lot.strips.is_none() => Grown::Tree(age, ALONE),
        // Near by they stand in their rows.
        Use::Planted if size > ROWS_TO && plan.planted >= SHADE_YEARS => Grown::Planted,
        _ => Grown::Nothing,
    }
}

/// So many of the places in a field have a tree.
const ALONE: f64 = 0.0035;

/// What is found at a spot where the woodcutters have been.
fn felled(luck: f64) -> Grown {
    match luck {
        l if l < 0.20 => Grown::Stump,
        l if l < 0.44 => Grown::Sapling,
        l if l > 0.985 => Grown::Stack,
        _ => Grown::Nothing,
    }
}

/// How much larger a tree is drawn where they stand so thick: from afar it stands for as many as there are
/// round it, and one in the middle of a field for none but itself.
fn stands_for(larger: f64, thick: f64) -> f64 { if larger > 1.0 { (larger * maths::sqrt(thick.min(1.0))).max(1.0) } else { larger } }

/// Is there room for a crown? It may hang over a stream but not over a road, or the road is gone from sight.
fn has_room(scope: &Scope, at: [f64; 2], room: f64, larger: f64) -> bool {
    !scope.taken.near(scope.local(at), 1.0 + room * larger.min(2.0) * 0.4) && scope.is_free(at, 2.0 + room * 0.22)
}

/// Is there a wood a stone's throw from here, across a line that somebody drew, and how tall is it beside a
/// grown one? A wood that borders on grass has no straight edge: it steps over the line here and there.
fn spills_over(scope: &Scope, at: [f64; 2], foot: &Footing) -> Option<f64> {
    const OVER_M: f64 = 42.0;
    let by = |why: &str| OVER_M * sway(at, 85.0, key_of(why));
    let there = [at[0] + by("edge of a wood, east"), at[1] + by("edge of a wood, north")];
    let (plan, lot) = scope.lot_at(there)?;
    match lot.what {
        Use::Wood => (foot.grain < plan.stock.held as f64).then_some(1.0),
        Use::Wild | Use::Common => (foot.grain < foot.cover).then_some(1.0),
        Use::Idle => Some(plan.stock.come_up as f64).filter(|up| foot.grain < foot.cover && *up > SCRUB),
        _ => None,
    }
}

fn trees(scope: &Scope, stands: &mut Stands, out: &mut Laid) {
    let (level, few, larger) = drawn(scope.size);
    let all = &scope.sight.facts;
    let (mut stacks, mut low): (Vec<[f64; 2]>, Vec<Growing>) = (Vec::new(), Vec::new());
    places(scope, TREE_M, level, key_of("trees"), |at, key| {
        if few < 1.0 && unit(key, 5) >= few { return; }
        let Some((plan, lot)) = scope.field_at(at) else { return };
        if matches!(lot.what, Use::Orchard | Use::Site | Use::Way | Use::Water) { return; }
        let wooded = matches!(lot.what, Use::Wood | Use::Wild | Use::Common | Use::Idle);
        // How the edge of a wood steps over a line cannot be seen from afar.
        let spills = scope.size <= LAST_FINE;
        let foot = if wooded || spills { let Some(f) = footing(scope, at) else { return }; f } else { Footing { damp: 0.0, cover: 0.0, grain: 1.0 } };
        let mut what = grown(scope.size, plan, lot, &foot, at, key);
        if matches!(what, Grown::Nothing) && spills && matches!(lot.what, Use::Pasture | Use::Common | Use::Wild | Use::Idle) {
            // And onto a field that was given up yesterday no wood has stepped yet.
            let up = spills_over(scope, at, &foot).map(|up| if lot.what == Use::Idle { up.min(plan.stock.come_up as f64) } else { up });
            if let Some(up) = up.filter(|up| *up > SCRUB) { what = Grown::Tree(USUAL * (0.7 + 0.4 * unit(key, 10)) * up, 1.0); }
        }
        if matches!(what, Grown::Nothing) { return; }
        let stand = if wooded || lot.what == Use::Planted { stands.of_a_wood(at) } else { stands.at(at, true) };
        let Some(id) = stand.kind(key) else { return };
        let plant = &all.plants[id];
        // Large crowns leave fewer places for others.
        let slim = among_others(plant, scope.size);
        let room = crown(plant.shape) * plant.tall_m * USUAL * LARGER as f64 * slim;
        let spread = (TREE_M / room.max(1.0)).min(1.0);
        if unit(key, 6) >= (spread * spread * 1.25).max(0.12) { return; }
        let larger = slim * if let Grown::Tree(_, thick) = what { stands_for(larger, thick) } else { larger };
        // From afar it is so large that it would hide the roofs of a town it stands by.
        if scope.near_town(at, 6.0) || !has_room(scope, at, room, larger) { return; }
        let (tall, state) = match what {
            Grown::Tree(age, _) => (plant.tall_m * age, None),
            Grown::Planted => (plant.tall_m * since_planted(plan, plant), None),
            Grown::Sapling => (plant.tall_m * (0.18 + 0.12 * unit(key, 11)), Some(TreeState::Young)),
            Grown::Stump => (plant.tall_m * USUAL, Some(TreeState::Stump)),
            Grown::Stack => (plant.tall_m * USUAL, Some(TreeState::Stack)),
            Grown::Nothing => return,
        };
        // Stumps and saplings are nothing to be seen from afar.
        if state.is_some() && scope.size > 2 { return; }
        let growing = Growing { id, plant, at, key, tall_m: tall, state, tract: plan.tract, larger };
        match state {
            None => put(scope, growing, out),
            // Nobody piles logs across a wall.
            Some(TreeState::Stack) => {
                if scope.by_a_fence(at, STACK_M) { return; }
                stacks.push(at);
                put(scope, growing, out);
            }
            Some(_) => low.push(growing),
        }
    });
    // Nor onto the stumps.
    for g in low {
        if stacks.iter().all(|s| maths::hypot(s[0] - g.at[0], s[1] - g.at[1]) > STACK_M + 2.0) { put(scope, g, out); }
    }
}

/// How long one piece of a row of bushes is, in metres of life.
const BUSHES_M: f64 = 10.0;

/// How one owner set his fruit trees. No two orchards side by side are alike: one stands in a square,
/// one with every second row moved by half, one in close rows with wide lanes for a cart between
/// them, and an old one that sheep graze has gaps and wide crowns.
struct Orchard { along: f64, across: f64, by_half: bool, turned: bool, gaps: f64, strays: f64, tall: f64, wide: f64, shade: u8, /** Nobody sees it on every kind of fruit, nor on every tree of those. */ blooms: Option<u8> }

impl Orchard {
    fn of(lot: &Lot, bush: bool) -> Orchard {
        let own = |why: u64| unit(lot.key, 700 + why);
        let tall = 3.9 + 1.7 * own(1);
        let one = Orchard { along: 19.0, across: 21.0, by_half: false, turned: own(2) < 0.5, gaps: 0.03, strays: 0.0, tall, wide: 1.0, shade: (own(3) * 4.0) as u8, blooms: match own(4) { o if o < 0.35 => Some(3), o if o < 0.65 => Some(4), _ => None } };
        // A row of vines or of tea is one piece after another, end to end.
        if bush { return Orchard { along: BUSHES_M * LARGER as f64, across: 9.0, turned: false, ..one }; }
        match (own(7) * 10.0) as u32 {
            0..=2 => Orchard { along: 17.0 + 4.0 * own(5), across: 18.0 + 5.0 * own(6), ..one },
            3..=5 => Orchard { along: 21.0 + 4.0 * own(5), across: 17.0 + 3.0 * own(6), by_half: true, ..one },
            6..=7 => Orchard { along: 10.5 + 2.0 * own(5), across: 25.0 + 7.0 * own(6), tall: tall * 0.8, wide: 0.82, ..one },
            _ => Orchard { along: 25.0 + 6.0 * own(5), across: 26.0 + 6.0 * own(6), gaps: 0.24, strays: 3.2, tall: tall * 1.25, wide: 1.15, ..one },
        }
    }
}

/// Trees in rows: planted to be felled, or to bear fruit.
fn rows(scope: &Scope, stands: &mut Stands, out: &mut Laid) {
    let all = &scope.sight.facts;
    let natural = |p: [f64; 2]| scope.natural(p).map_or(0.0, |n| n.1);
    let every = match scope.size { 0 | 1 => 1.0, 2 => 1.4, _ => 2.6 };
    for (id, plan) in &scope.plans {
        let planted = plan.lots.iter().any(|l| l.what == Use::Planted);
        let fruit = plan.lots.iter().any(|l| l.what == Use::Orchard);
        if !planted && !fruit { continue; }
        let timber = if planted { stands.of_a_wood(plan.lots[0].middle).kinds[0] } else { None };
        // What bears within a few years is a bush, a vine or tea; the rest are trees.
        let bush = scope.line(*id).is_some_and(|l| {
            l.crops.iter().filter_map(|c| all.crops.get(c.0)).find(|c| c.waits_years > 0.0 && crate::fields::crops::stands_on(all, c) == Use::Orchard).is_some_and(|c| c.waits_years < 4.0)
        });
        for lot in plan.lots.iter().filter(|l| matches!(l.what, Use::Planted | Use::Orchard)) {
            let set = Orchard::of(lot, bush);
            let fruit = lot.what == Use::Orchard;
            let (step, across) = if fruit { (set.along * every, set.across * every) } else { (13.0 * every, 17.0 * every) };
            let turned = fruit && set.turned;
            let middle = plan.uv(lot.middle, natural(lot.middle));
            let middle = if turned { [middle[1], middle[0]] } else { middle };
            let half = maths::sqrt(lot.m2) * 0.95 + step;
            let (n, m) = ((half / step) as i64, (half / across) as i64);
            for j in -m..=m {
                for i in -n..=n {
                    // Rows of the whole tract, so that they run on from one field to the next.
                    let row = (middle[1] / across).round() + j as f64;
                    let by_half = if fruit && set.by_half && row as i64 % 2 != 0 { 0.5 } else { 0.0 };
                    let set_at = [((middle[0] / step).round() + i as f64 + by_half) * step, row * across];
                    let uv = if turned { [set_at[1], set_at[0]] } else { set_at };
                    let uv = if fruit && set.strays > 0.0 { let k = lot.key.and(set_at[0] as i64 as u64).and(set_at[1] as i64 as u64); [uv[0] + (unit(k, 7) - 0.5) * 2.0 * set.strays, uv[1] + (unit(k, 8) - 0.5) * 2.0 * set.strays] } else { uv };
                    if plan.lot(uv).is_none_or(|l| l.key != lot.key) { continue; }
                    let at = plan.sheet(uv, natural);
                    if !scope.is_mine(at) || !scope.is_free(at, 3.0) || !scope.is_of(at, *id) { continue; }
                    let key = lot.key.and(uv[0] as i64 as u64).and(uv[1] as i64 as u64);
                    if unit(key, 1) < if fruit { set.gaps } else { 0.03 } { continue; }
                    if lot.what == Use::Planted {
                        let Some(kind) = timber else { continue };
                        let plant = &all.plants[kind];
                        let grown = since_planted(plan, plant);
                        let state = (grown < 0.25).then_some(TreeState::Young);
                        put(scope, Growing { id: kind, plant, at, key, tall_m: plant.tall_m * grown, state, tract: *id, larger: every }, out);
                    } else if bush {
                        // A piece is as long as the way to the next, and each half of it is set where it has room
                        // to its end: no road, no bank and no other field under it.
                        let ends = [-0.48, 0.48].map(|u| [uv[0] + u * step, uv[1]]);
                        let [a, b] = ends.map(|uv| plan.sheet(uv, natural));
                        let between = |a: [f64; 2], b: [f64; 2]| [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0];
                        let fits = |uv: [f64; 2], end: [f64; 2]| plan.lot(uv).is_some_and(|l| l.key == lot.key) && [end, between(at, end)].into_iter().all(|p| scope.is_free(p, 2.0) && scope.is_of(p, *id));
                        let along = maths::atan2(b[1] - a[1], b[0] - a[0]);
                        let (long, at) = match [fits(ends[0], a), fits(ends[1], b)] { [true, true] => (1.0, at), [true, false] => (0.5, between(at, a)), [false, true] => (0.5, between(at, b)), _ => continue };
                        let piece = out.piece(Costume::Same(Piece { what: PieceWhat::Field(FieldPart::Row { ink: Ink::DarkLeaf, tall: 13 }), turn: (unit(key, 2) * 8.0) as u8 }));
                        let size = (LARGER as f64 * every) as f32;
                        out.patch.placed.push(Placed { piece, at: scope.stand(at, -0.1), turn: along as f32, size: [size * long, size * (0.9 + 0.2 * unit(key, 3)) as f32, size], of: Thing::Tract(*id), risen: 1.0, lit: Lit::default(), climbs: 0.0 });
                    } else {
                        let costume = Costume::Tree { key: Key(0), shape: PlantShape::Broadleaf, tall: decimetres(set.tall), hard: true, sheds: true, blooms: set.blooms.filter(|_| unit(key, 5) < 0.75), tract: *id, turn: if unit(key, 2) < 0.8 { set.shade } else { (set.shade + 1) % 4 } };
                        let piece = out.piece(costume);
                        let size = LARGER as f64 * every * (0.9 + 0.2 * unit(key, 3));
                        let (wide, high) = ((size * set.wide) as f32, size as f32);
                        out.patch.placed.push(Placed { piece, at: scope.stand(at, -0.1), turn: (unit(key, 4) * maths::TAU) as f32, size: [wide, high, wide], of: Thing::Tract(*id), risen: 1.0, lit: Lit::default(), climbs: 0.0 });
                    }
                }
            }
        }
    }
}

/// Shrubs, reeds, cactus, heather and flowers, in drifts: seen from close by only, but for those that are
/// as tall as a tree. Of these the same ones are there from afar, fewer and larger, as in a wood.
fn shrubs(scope: &Scope, stands: &mut Stands, out: &mut Laid) {
    let all = &scope.sight.facts;
    let near = scope.size == 0;
    let (level, few, larger) = drawn(scope.size);
    places(scope, SHRUB_M, level, key_of("shrubs"), |at, key| {
        if few < 1.0 && unit(key, 5) >= few { return; }
        // In drifts, with bare ground between them.
        let drift = clumps(at, 95.0, key_of("drifts of shrubs"));
        let luck = unit(key, 9) / drift.max(0.02);
        if luck > 0.5 { return; }
        // From further off there is no need to ask for the field where nothing tall would stand.
        if scope.size > 1 && stands.at(at, false).kind(key).is_none_or(|id| all.plants[id].tall_m < TREE_TALL_M) { return; }
        let Some((plan, lot)) = scope.lot_at(at) else { return };
        let much = match lot.what {
            Use::Wild => 0.5,
            Use::Idle => 0.5 * (plan.stock.come_up as f64 / SCRUB).min(1.0),
            Use::Common => 0.4,
            Use::Wood => 0.25,
            Use::Pasture => 0.12,
            Use::Meadow => 0.10,
            _ => return,
        };
        if luck > much { return; }
        let stand = stands.at(at, false);
        let Some(id) = stand.kind(key) else { return };
        let plant = &all.plants[id];
        // Grass is the ground itself; only what stands up out of it is drawn.
        let stands_up = match plant.shape {
            _ if plant.tall_m >= TREE_TALL_M => true,
            PlantShape::Grass => near && plant.tall_m > 0.9,
            PlantShape::Flower | PlantShape::Fern | PlantShape::Heath => near,
            _ => near || plant.tall_m > 1.4 && luck < 0.2 && scope.size == 1,
        };
        // Nobody lets thorns grow in his grass.
        let tame = !matches!(lot.what, Use::Pasture | Use::Meadow) || plant.shape == PlantShape::Flower;
        if !stands_up || !tame { return; }
        let larger = stands_for(larger, much * drift);
        let room = if plant.tall_m < TREE_TALL_M { scope.is_free(at, 1.5) } else { has_room(scope, at, crown(plant.shape) * plant.tall_m * USUAL * LARGER as f64, larger) };
        if !room { return; }
        let up = if lot.what == Use::Idle && plant.tall_m >= TREE_TALL_M { plan.stock.come_up as f64 } else { 1.0 };
        let tall_m = plant.tall_m * (0.7 + 0.4 * unit(key, 10)) * up;
        put(scope, Growing { id, plant, at, key, tall_m, state: None, tract: plan.tract, larger }, out);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn under(warmth_c: [f32; 12], rain_mm: [f32; 12]) -> Tract {
        Tract {
            key: Key(0), edge: Ring(Vec::new()), area_m2: 0, middle: Spot::default(), beside: Vec::new(), rock: RockId(0), soil: 0.5, slope: 0.0, height_m: 0.0, wet: 0.0, warmth_c, rain_mm,
            river: None, by_sea: false, old_land: 0, held: Vec::new(), homes: Vec::new(), from: None, since: Day(0), into: Vec::new(),
        }
    }
    const DAYS: i32 = calendar::DAYS_IN_YEAR;
    fn on(day: i32) -> When { When { day: Day(day), season: day as f32 / DAYS as f32, hour: None } }
    /// What a tree goes through in a year, one state after the other, and for how many days.
    fn year(state: impl Fn(When) -> TreeState) -> Vec<(TreeState, i32)> {
        let mut out: Vec<(TreeState, i32)> = Vec::new();
        for day in 0..DAYS {
            let now = state(on(day));
            match out.last_mut() { Some(l) if l.0 == now => l.1 += 1, _ => out.push((now, 1)) }
        }
        // The turn of the year is in the middle of something.
        if out.len() > 1 && out[0].0 == out[out.len() - 1].0 { let last = out.remove(out.len() - 1); out[0].1 += last.1; }
        out
    }

    /// In cold high country the warmest month has ten degrees. The woods turned orange in July.
    #[test]
    fn leaves_turn_in_the_last_weeks_before_the_cold() {
        let cold = under([-9.0, -8.0, -4.0, 0.0, 4.0, 8.0, 10.0, 9.5, 6.0, 1.0, -4.0, -8.0], [50.0; 12]);
        for turn in 0..4 {
            let of = year(|when| leaves(&cold, when, turn));
            let days = |s| of.iter().filter(|o| o.0 == s).map(|o| o.1).sum::<i32>();
            assert_eq!(of.len(), 3, "{of:?}");
            assert!(days(TreeState::Leaf) > 2 * days(TreeState::Autumn) && days(TreeState::Autumn) > 7, "{of:?}");
        }
    }

    /// Months that lie close to one another about what a tree can bear brought its leaves back between them.
    #[test]
    fn leaves_fall_once_in_a_dry_time() {
        let dry = under([22.0; 12], [90.0, 80.0, 60.0, 40.0, 21.0, 15.0, 20.0, 16.0, 19.0, 14.0, 35.0, 70.0]);
        for turn in 0..4 { assert!(year(|when| leaves(&dry, when, turn)).len() <= 2); }
    }

    /// An apple tree flowers in April, and where there is still snow then it waits for the warmth that brings its leaves.
    #[test]
    fn nothing_flowers_in_the_snow() {
        let cold = under([-9.0, -8.0, -4.0, 0.0, 4.0, 8.0, 10.0, 9.5, 6.0, 1.0, -4.0, -8.0], [50.0; 12]);
        let mild = under([6.0, 7.0, 9.0, 11.0, 14.0, 17.0, 19.0, 19.0, 16.0, 13.0, 9.0, 7.0], [50.0; 12]);
        let first = |t: &Tract| (0..DAYS).find(|d| in_flower(t, 3, on(*d), 1));
        for day in 0..DAYS { assert!(!in_flower(&cold, 3, on(day), 1) || leaves(&cold, on(day + 2), 1) != TreeState::Bare, "{day}"); }
        // The first of April is the ninetieth day, and no tree is a fortnight off its month.
        assert!(first(&cold) > Some(120) && first(&mild).is_some_and(|d| (80..104).contains(&d)));
        assert_eq!(flowers(&under([1.0; 12], [50.0; 12]), 3.5, 0.5), None);
    }
}
