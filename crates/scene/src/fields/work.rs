//! Who is at work on the land today, and what stands about because of it (design pages 5, 16, 17).
//!
//! The farms say on the board, crop by crop, how many people and teams were out today, with what, and
//! how far they have come ([`board::Standing`]); and for each town how much lies in the ricks and who
//! threshes, feeds and fells ([`board::YardLine`]). This puts them there: one drawn figure is one of
//! those people, one drawn team is one team, up to a budget for each field ([`MOST_HANDS`] and the
//! like). Where the farms say that nobody was out, nobody is.
//!
//! Machines that are through with a farm in an hour or a day would hardly ever be seen, so they are
//! drawn so many times as often as they are there ([`WEEDS_SEEN`], [`THRESHES_SEEN`]). And some
//! are there with what the farms have told of something else: a wagon where a field is brought in,
//! somebody with the cows and with a flock, somebody at a fire where ground was cleared, and four
//! round a threshing machine.
//!
//! It is done in two steps, as everything that changes with the week is. `survey` goes over the
//! ground once, when a patch is laid: along which lines one can walk on each field, where the rick
//! yard lies, by which way the cows go home. `hands` is asked when the patch is dressed, and only
//! reads those lines. A field belongs to the patch in which its middle lies, and with it everybody on
//! it.
//!
//! From near by everybody is drawn. In the next larger patches every other one of the same people is,
//! and in those beyond nobody: there one sees only the fields change.

use super::crops::{Here, Year};
use super::plan::{Lot, Plan};
use crate::ground::grain::unit;
use crate::ground::lay::{BAND_M, Laid};
use crate::ground::zones::footing;
use crate::ground::{Scope, Taken};
use crate::things::dress;
use crate::{LARGER, Lit, Mover, Placed, Smoke, When};
use base::*;
use board::{AtWork, Growth, ProjectState, ProjectWhat, Standing, Thing, YardLine};
use facts::{Catalogue, FarmWork};
use kit::{AnimalState, FarmPart, FieldPart, Ink, Load, PersonState, Piece, PieceWhat, TreeState, Vehicle, VehicleWhat};
use land::Use;
use record::Sight;
use std::collections::BTreeMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Arc;

type At = [f32; 3];

/// The largest patches in which anybody is drawn.
pub(crate) const SEEN: u8 = 1;
/// Tonnes of threshed corn or of hay in one rick.
const A_RICK_T: f64 = 5.5;
/// With fewer hectares cleared in a month nobody sees a fire.
pub(crate) const CLEARS_HA: f32 = 0.05;
/// Metres from the middle of a clearing to its edge.
const CLEARING_M: f64 = 19.0;
/// Hours that go into one drawn stump before it is out of the ground. It stands for several.
const A_STUMP_H: f32 = 12.0;
/// So many small beasts have somebody with them. His place is looked out for some fewer, since a patch
/// is not laid anew for every lamb (`stage::marks`).
const A_FLOCK: f32 = 25.0;
/// Metres a second at which a team, a sower and a mower go, as they are drawn: larger than life they
/// take larger steps.
const TEAM: f32 = 1.7;
const STROLL: f32 = 1.5;
const MOWS: f32 = 0.45;

/// A field on which somebody may be seen.
pub(crate) struct Acre {
    pub tract: TractId,
    what: Use,
    place: u16,
    key: Key,
    m2: f64,
    /// Lines along its rows, from the side where the work begins to the other.
    rows: Vec<Row>,
    /// Between which two of them the ground is somebody else's strip, with another crop.
    odd: Vec<bool>,
    /// By which way a wagon goes from here to the nearest farmstead, and over which other fields under
    /// the plough.
    home: Option<(Arc<Vec<At>>, Vec<u16>)>,
    /// Of the last ground that was won here: where its stumps stand.
    stumps: Vec<At>,
}

/// A line along the rows of a field, so far through it. Its points stand on the same grid as those of
/// the next, and `first` says at which it begins, for no field is quite a square. In the patch's own
/// metres.
struct Row { within: f64, first: usize, points: Vec<At> }

impl Acre {
    fn bands(&self) -> usize { self.rows.len() - 1 }
    /// The two lines on either side of a band, as far as they run side by side.
    fn band(&self, n: usize) -> (&[At], &[At]) {
        let (a, b) = (&self.rows[n], &self.rows[n + 1]);
        let from = a.first.max(b.first);
        let to = (a.first + a.points.len()).min(b.first + b.points.len());
        (&a.points[from - a.first..to - a.first], &b.points[from - b.first..to - b.first])
    }
    fn middle(&self, n: usize) -> f64 { (self.rows[n].within + self.rows[n + 1].within) / 2.0 }
}

/// A farmstead and what goes on in its yard.
pub(crate) struct Stead {
    pub tract: TractId,
    pub town: Option<TownId>,
    pub key: Key,
    /// Farmsteads on the tract.
    pub many: usize,
    pub at: Spot,
    /// The middle of the rick yard.
    pub stacks: Spot,
    /// Places for ricks, and the way they lie.
    pub ricks: Vec<(At, f32)>,
    /// Before the barn door, where they thresh by hand, and beside the ricks, where a machine stands
    /// when it has come.
    pub floor: At,
    pub beside: At,
    pub turn: f32,
    /// Where a cart is left standing, or whatever else the farm has.
    pub cart: At,
    /// By which way the cows go out to grass and home to be milked.
    pub lane: Option<Arc<Vec<At>>>,
}

/// Where trees are felled on a tract, and where somebody minds a flock.
pub(crate) enum Post { Felling { tract: TractId, at: At, key: Key }, Flock { tract: TractId, at: At, key: Key, herd: HerdId, month: u8 } }

// ---------------------------------------------------------------- once

/// Gives back the clearings that the woodcutters have made, on which no tree is to be planted.
pub(crate) fn survey(scope: &Scope, taken: &[(Ring, crate::GroundInk)], mut steads: Vec<Stead>, out: &mut Laid) -> Vec<Ring> {
    let mut clearings = Vec::new();
    // From afar the fields of a tract are not told from one another (`Year::of`).
    for (id, plan) in scope.plans.iter().filter(|_| scope.size <= crate::ground::net::LAST_FINE) {
        out.order.insert(*id, plan.order());
        if let Some(l) = plan.lots.iter().find(|l| l.newest && l.what == Use::Plough) { out.newest.insert(*id, l.at()); }
    }
    if scope.size > SEEN { return clearings; }
    let side = crate::ground::side_m(scope.size);
    // Fields reach over the edge of the patch, so what stands there is looked up as well.
    let taken = Taken::over(taken, scope.from, [-400.0, -side - 400.0, side + 400.0, 400.0]);
    let free = |at: [f64; 2], room: f64| !taken.near(scope.local(at), room) && !scope.is_beyond(at, room) && !scope.is_wet(at) && scope.courses.bank(at).is_none_or(|b| b.off > room + 1.0);
    // A way over open ground in short steps, if nothing is in it. It ends before the yard and not
    // in the middle of it.
    let way = |a: [f64; 2], b: [f64; 2], before: f64| -> Option<Arc<Vec<At>>> {
        let whole = maths::hypot(b[0] - a[0], b[1] - a[1]);
        let long = whole - before;
        let b = [maths::lerp(a[0], b[0], long / whole.max(1.0)), maths::lerp(a[1], b[1], long / whole.max(1.0))];
        if !(30.0..1100.0).contains(&long) { return None; }
        let n = (long / 14.0).ceil() as usize;
        let mut line = Vec::with_capacity(n + 1);
        for i in 0..=n {
            let t = i as f64 / n as f64;
            let at = [maths::lerp(a[0], b[0], t), maths::lerp(a[1], b[1], t)];
            if long * (1.0 - t) > 8.0 && !free(at, 2.0) { return None; }
            // Nobody drives through a wood or an orchard.
            if scope.lot_at(at).is_some_and(|l| matches!(l.1.what, Use::Wood | Use::Planted | Use::Orchard)) { return None; }
            line.push(scope.stand(at, 0.05));
        }
        Some(Arc::new(line))
    };
    for (id, plan) in &scope.plans {
        let near = |p: [f64; 2]| steads.iter().filter(|s| s.tract == *id).map(|s| { let (x, y) = s.stacks.m(); ([x, y], maths::hypot(x - p[0], y - p[1])) }).min_by(|a, b| a.1.total_cmp(&b.1)).map(|s| s.0);
        for lot in &plan.lots {
            if !scope.is_mine(lot.middle) || lot.m2 < 1200.0 || !(matches!(lot.what, Use::Plough | Use::Meadow) || lot.newest) { continue; }
            let (rows, odd) = rows(scope, plan, lot, &free);
            if rows.len() < 2 { continue; }
            let stumps = if lot.newest { stumps(scope, plan, lot, &free) } else { Vec::new() };
            let home = near(lot.middle).and_then(|s| Some((s, way(lot.middle, s, 42.0)?))).map(|(s, line)| {
                let mut over: Vec<u16> = (1..24).filter_map(|k| scope.lot_at([maths::lerp(lot.middle[0], s[0], k as f64 / 24.0), maths::lerp(lot.middle[1], s[1], k as f64 / 24.0)])).filter(|l| l.0.tract == *id && l.1.what == Use::Plough && l.1.key != lot.key).map(|l| l.1.at()).collect();
                over.dedup();
                (line, over)
            });
            out.acres.push(Acre { tract: *id, what: lot.what, place: lot.at(), key: lot.key, m2: lot.m2, rows, odd, home, stumps });
        }
        clearings.extend(posts(scope, *id, plan, &free, out));
    }
    for s in &mut steads {
        let Some(plan) = scope.plans.get(&s.tract) else { continue };
        let (x, y) = s.at.m();
        let grass = plan.lots.iter().filter(|l| matches!(l.what, Use::Pasture | Use::Common | Use::Meadow)).map(|l| (maths::hypot(l.middle[0] - x, l.middle[1] - y) * if l.what == Use::Meadow { 2.0 } else { 1.0 }, l.middle)).min_by(|a, b| a.0.total_cmp(&b.0));
        s.lane = grass.and_then(|g| way(g.1, [x, y], 46.0));
    }
    // Those beyond the edge were only asked for the way to them.
    steads.retain(|s| { let (x, y) = s.at.m(); scope.is_mine([x, y]) });
    out.steads = steads;
    clearings
}

/// The lines along the rows of a field on which one can walk.
fn rows(scope: &Scope, plan: &Plan, lot: &Lot, free: &dyn Fn([f64; 2], f64) -> bool) -> (Vec<Row>, Vec<bool>) {
    let natural = |p: [f64; 2]| scope.natural(p).map_or(0.0, |n| n.1);
    let [u0, v0, u1, v1] = lot.reach;
    let step = if scope.size == 0 { 9.0 } else { 14.0 };
    let n = lot.bands(BAND_M);
    let mut cuts: Vec<f64> = match lot.strips {
        Some([from, wide]) => {
            let first = ((v0 - from) / wide).ceil() as i64;
            [v0].into_iter().chain((first..first + 60).map(|k| from + k as f64 * wide).take_while(|v| *v < v1)).chain([v1]).collect()
        }
        None => (0..=n).map(|k| maths::lerp(v0, v1, k as f64 / n as f64)).collect(),
    };
    if lot.within(v0) > 0.5 { cuts.reverse(); }
    let (mut out, mut at): (Vec<Row>, Vec<f64>) = (Vec::with_capacity(cuts.len()), Vec::new());
    for v in cuts {
        let (within, line) = (lot.within(v), v);
        // Not on the hedge.
        let v = v.clamp(v0 + 3.0, (v1 - 3.0).max(v0 + 3.0));
        let (mut best, mut run): ((usize, Vec<At>), Vec<At>) = ((0, Vec::new()), Vec::new());
        let many = (((u1 - u0) / step).ceil() as usize).clamp(2, 60);
        for i in 0..=many {
            let uv = [maths::lerp(u0 + 4.0, u1 - 4.0, i as f64 / many as f64), v];
            let at = plan.sheet(uv, natural);
            if plan.lot(uv).is_some_and(|l| l.key == lot.key) && scope.is_of(at, plan.tract) && free(at, 3.0) { run.push(scope.stand(at, 0.0)); continue; }
            if run.len() > best.1.len() { best = (i - run.len(), std::mem::take(&mut run)); }
            run.clear();
        }
        if run.len() > best.1.len() { best = (many + 1 - run.len(), run); }
        let (first, points) = best;
        // Two that do not lie side by side leave no band between them.
        let beside = out.last().is_none_or(|l: &Row| l.first.max(first) + 2 <= (l.first + l.points.len()).min(first + points.len()));
        if points.len() >= 2 && beside {
            out.push(Row { within, first, points });
            at.push(line);
        }
    }
    let odd = at.windows(2).map(|w| lot.odd((w[0] + w[1]) / 2.0).is_some()).collect();
    (out, odd)
}

fn stumps(scope: &Scope, plan: &Plan, lot: &Lot, free: &dyn Fn([f64; 2], f64) -> bool) -> Vec<At> {
    let natural = |p: [f64; 2]| scope.natural(p).map_or(0.0, |n| n.1);
    let [u0, v0, u1, v1] = lot.reach;
    let many = ((lot.m2 / 260.0) as u64).min(90);
    (0..many)
        .filter_map(|i| {
            let uv = [maths::lerp(u0, u1, unit(lot.key, 300 + i)), maths::lerp(v0, v1, unit(lot.key, 500 + i))];
            if plan.lot(uv).is_none_or(|l| l.key != lot.key) { return None; }
            let at = plan.sheet(uv, natural);
            (scope.is_of(at, plan.tract) && free(at, 2.0)).then(|| scope.stand(at, -0.05))
        })
        .collect()
}

/// The work that leaves something standing on the field of a crop: what has straw is reaped, as the
/// farms have it, and hay is made. Roots, flax and cotton leave nothing.
fn left_by(all: &Catalogue, crop: CropId) -> Option<FarmWork> {
    let c = all.crops.get(crop)?;
    if c.hours.iter().any(|(w, _)| *w == facts::FieldWork::Hay) { return Some(FarmWork::Hay); }
    let straw = all.good("straw");
    c.gives.iter().any(|(g, _)| Some(*g) == straw).then_some(FarmWork::Reap)
}

/// Is anybody felling on a tract, so that it can be seen?
pub(crate) fn is_felled(sight: &Sight, tract: TractId) -> bool { sight.board.afield.get(tract).is_some_and(|l| l.felled.0 > 0.02) }

/// Where the woodcutters of a tract are, if there are any, and the shepherd. Gives back the clearing
/// round the first of them.
fn posts(scope: &Scope, id: TractId, plan: &Plan, free: &dyn Fn([f64; 2], f64) -> bool, out: &mut Laid) -> Option<Ring> {
    // At the edge of what is still standing. Every patch has to choose the same spot, so whether
    // anything is in the way there is asked afterwards.
    let mut best: Option<(f64, [f64; 2], Key)> = None;
    let felled = is_felled(scope.sight, id);
    for lot in plan.lots.iter().filter(|l| felled && matches!(l.what, Use::Wood | Use::Planted | Use::Wild | Use::Common)) {
        for i in 0..6 {
            let around = maths::sqrt(lot.m2) * 0.5;
            let at = [lot.middle[0] + around * (unit(lot.key, 70 + i) * 2.0 - 1.0), lot.middle[1] + around * (unit(lot.key, 80 + i) * 2.0 - 1.0)];
            let Some(foot) = footing(scope, at) else { continue };
            let edge = if lot.what == Use::Wood { plan.stock.held as f64 } else { foot.cover };
            let off = foot.grain - edge;
            if off > 0.08 || scope.lot_at(at).is_none_or(|l| l.1.key != lot.key) { continue; }
            let worth = off.abs() + if matches!(lot.what, Use::Wood | Use::Planted) { 0.0 } else { 0.1 };
            if best.is_none_or(|b| worth < b.0) { best = Some((worth, at, lot.key)); }
        }
    }
    let mut clearing = None;
    if let Some((_, at, key)) = best && scope.is_mine(at) && free(at, 8.0) {
        out.posts.push(Post::Felling { tract: id, at: scope.stand(at, 0.0), key });
        clearing = Some(Ring((0..9).map(|k| Spot::from_m(at[0], at[1]).step(maths::TAU * k as f64 / 9.0, CLEARING_M * (0.8 + 0.3 * unit(key, 95 + k)))).collect()));
    }
    let Some(line) = scope.line(id) else { return clearing };
    let all = &scope.sight.facts;
    // Small beasts that live on grass have somebody with them; cattle find their way.
    let flock = line.herds.iter().filter(|(h, heads)| *heads >= A_FLOCK - 5.0 && all.herds.get(*h).is_some_and(|k| is_minded(all, k))).max_by(|a, b| a.1.total_cmp(&b.1));
    let kind = flock.and_then(|f| all.herds.get(f.0)).map_or(Key(0), |k| k.key);
    // The herd is in another field each month, and he with it.
    for month in 0..12u8 {
        let field = crate::wild::grazed(plan, &[Use::Pasture, Use::Common], kind, month).first().copied();
        let (Some((herd, _)), Some(lot)) = (flock, field) else { break };
        let far = (maths::sqrt(lot.m2) * 0.33).min(44.0);
        let angle = unit(lot.key, 90) * maths::TAU;
        let at = [lot.middle[0] + maths::cos(angle) * far, lot.middle[1] + maths::sin(angle) * far];
        if scope.is_mine(at) && free(at, 3.0) { out.posts.push(Post::Flock { tract: id, at: scope.stand(at, 0.0), key: lot.key, herd: *herd, month }); }
    }
    clearing
}

// ---------------------------------------------------------------- every week

/// Everything that is about because of the day's work. Its pieces are numbered after those of the
/// patch.
#[derive(Default)]
pub(crate) struct Work {
    pub placed: Vec<Placed>,
    pub movers: Vec<Mover>,
    pub smoke: Vec<Smoke>,
    pub pieces: Vec<Piece>,
}

impl Work {
    /// Two days on which the same people do the same in the same places have the same mark. It is
    /// taken from what is there and not from the reasons for it, so that nothing can be forgotten: a
    /// patch that has been looked at all spring shows what one shows that is laid today.
    pub fn mark(&self) -> u64 {
        let mut n = DefaultHasher::new();
        let at = |n: &mut DefaultHasher, p: &At| p.iter().for_each(|x| n.write_u32(x.to_bits()));
        self.pieces.hash(&mut n);
        for p in &self.placed {
            n.write_u32(p.piece);
            at(&mut n, &p.at);
            n.write_u32(p.turn.to_bits());
            n.write_u32(p.risen.to_bits());
        }
        for m in &self.movers {
            (&m.pieces, &m.home, m.begins.to_bits(), m.metres_a_second.to_bits(), m.back).hash(&mut n);
            m.line.iter().for_each(|p| at(&mut n, p));
        }
        for s in &self.smoke {
            at(&mut n, &s.at);
            n.write_u32(s.much.to_bits());
        }
        n.finish()
    }
}

struct Crew<'a> { all: &'a Catalogue, out: Work, rows: BTreeMap<Piece, u32>, year: i32, size: u8 }

/// So many of something, when there is half of one now and then: over many places the sum is right.
fn count(x: f32, luck: f64, most: usize) -> usize { ((x.max(0.0) as f64 + luck) as usize).min(most) }

/// More than so many are not drawn on one field, whatever the farm has out there: the budget of the
/// picture. A tract has up to four fields in hand for each crop, so it comes to this only on the
/// largest, where hundreds lift roots.
const MOST_TEAMS: usize = 3;
const MOST_SOWERS: usize = 4;
const MOST_HANDS: usize = 14;
/// A machine that hoes or sprays, and one that threshes, is drawn so many times as often as it is there.
const WEEDS_SEEN: f32 = 3.0;
const THRESHES_SEEN: f64 = 4.0;

/// Those of a crop, dealt out among the gangs at work on it. If they cannot be shared evenly, the odd
/// ones are on one field this week and on another the next.
fn dealt(all: usize, here: &Here, day: Day, most: usize) -> usize {
    let gangs = here.gangs.max(1);
    let turn = (here.gang as i64 + day.0.div_euclid(7) as i64).rem_euclid(gangs as i64) as usize;
    (all / gangs + usize::from(turn < all % gangs)).min(most)
}
/// Whoever was out for half a day or so counts as one.
fn people(hands: f32) -> usize { count(hands, 0.6, usize::MAX) }
/// Somebody was out with a team, if only for a part of the day.
fn teams(of: &AtWork) -> usize { of.teams.round().max(1.0) as usize }

fn lerp(a: At, b: At, t: f32) -> At { [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t] }

/// The spot so far along a line, 0 to 1, its points standing as evenly as they do.
fn along(line: &[At], t: f32) -> At {
    let on = t.clamp(0.0, 1.0) * (line.len() - 1) as f32;
    let i = (on as usize).min(line.len() - 2);
    lerp(line[i], line[i + 1], on - i as f32)
}

/// Which way a line goes there, as an angle on the ground.
fn way_of(line: &[At]) -> f32 { let (a, b) = (line[0], line[line.len() - 1]); (-(b[2] - a[2])).atan2(b[0] - a[0]) }

impl Crew<'_> {
    fn row(&mut self, what: PieceWhat, turn: u8) -> u32 {
        let piece = Piece { what, turn };
        if let Some(n) = self.rows.get(&piece) { return *n; }
        let n = self.out.pieces.len() as u32;
        self.out.pieces.push(piece.clone());
        self.rows.insert(piece, n);
        n
    }
    /// Turned as the drawing has it: at nought its front looks north.
    fn put(&mut self, what: PieceWhat, turn: u8, at: At, angle: f32, of: Thing) { self.risen(what, turn, at, angle, 1.0, of); }
    fn risen(&mut self, what: PieceWhat, turn: u8, at: At, angle: f32, risen: f32, of: Thing) {
        let piece = self.row(what, turn);
        self.out.placed.push(Placed { piece, at, turn: angle, size: [LARGER; 3], of, risen, lit: Lit::default(), climbs: 0.0 });
    }
    fn go(&mut self, pieces: Vec<u32>, line: Arc<Vec<At>>, pace: f32, begins: f64, back: bool, home: Vec<u32>, of: Thing) {
        if line.len() < 2 { return; }
        self.out.movers.push(Mover { pieces, line, metres_a_second: pace, begins: begins.rem_euclid(1.0) as f32, back, fades: [false; 2], larger: 1.0, home, dust: 0.0, of });
    }
    fn person(&self, state: PersonState) -> PieceWhat { PieceWhat::Person { dress: dress(self.year), state } }
    /// Is one of several drawn from as far off as this patch is seen?
    fn seen(&self, n: usize) -> bool { self.size == 0 || n % 2 == 0 }
    fn vehicle(&self, what: VehicleWhat, load: Load) -> PieceWhat { PieceWhat::Vehicle(Vehicle { what, decade: ((self.year - 6) / 10).clamp(174, 205) as u8, load }) }

    /// What a helper of the facts looks like at this kind of work. By the thing that it wears out and
    /// by what it eats.
    fn team(&self, helper: Option<u16>, kind: FarmWork) -> Option<VehicleWhat> {
        let h = self.all.helpers.get(helper? as usize)?;
        let eats = |name: &str| h.burns.iter().any(|(g, _)| self.all.goods[*g].name == name);
        Some(match self.all.goods[h.good].name.as_str() {
            "plough" if kind == FarmWork::Plough && !eats("horses") => VehicleWhat::OxPlough,
            "plough" => VehicleWhat::Plough,
            "seed_drill" => VehicleWhat::Drill,
            "reaper" => VehicleWhat::Reaper,
            "combine" => VehicleWhat::Combine,
            "threshing_machine" => VehicleWhat::Thresher,
            "tractor" if eats("pesticides") => VehicleWhat::Sprayer,
            _ => VehicleWhat::Tractor,
        })
    }

    /// Round and round between two lines of a field, there on one side and back on the other.
    fn lane(acre: &Acre, band: usize, from: f32, to: f32) -> Arc<Vec<At>> {
        let (a, b) = acre.band(band.min(acre.bands() - 1));
        let n = a.len().max(b.len()).clamp(3, 24);
        let at = |i: usize, t: f32| { let s = i as f32 / (n - 1) as f32; lerp(along(a, s), along(b, s), t) };
        let mut line: Vec<At> = (0..n).map(|i| at(i, from)).collect();
        line.extend((0..n).rev().map(|i| at(i, to)));
        line.push(line[0]);
        Arc::new(line)
    }
    fn long(line: &[At]) -> f64 { line.windows(2).map(|w| maths::hypot((w[1][0] - w[0][0]) as f64, (w[1][2] - w[0][2]) as f64)).sum::<f64>().max(1.0) }

    /// People or teams one behind the other along a lane, so many metres apart.
    fn file(&mut self, what: PieceWhat, many: usize, line: &Arc<Vec<At>>, pace: f32, apart: f64, key: Key, of: Thing) {
        let begins = unit(key, 1);
        let long = Self::long(line);
        for i in 0..many {
            if !self.seen(i) { continue; }
            let turn = (unit(key, 10 + i as u64) * 8.0) as u8;
            let piece = self.row(what.clone(), turn);
            self.go(vec![piece], line.clone(), pace, begins - i as f64 * apart / long, false, Vec::new(), of);
        }
    }

    // ------------------------------------------------------------ on a field

    /// Those who are on this field today, if the work of the tract has come to it.
    #[allow(clippy::too_many_arguments)]
    fn field(&mut self, acre: &Acre, here: &Here, s: &Standing, year: &Year, yard: Option<&YardLine>, day: Day, snow: f32) {
        let of = Thing::Tract(acre.tract);
        let with = |kind: FarmWork| yard.and_then(|y| y.with[kind as usize]);
        let key = acre.key.and(0xf1e1d).and(here.crop as u64);
        let bands = acre.bands();
        let is_on = (0.0..1.0).contains(&here.gone) && (here.growth != Growth::Ripe || here.gone < here.sown);
        // The band that the work has come to.
        let band = acre.rows.iter().rposition(|r| r.within <= here.gone).unwrap_or(0).min(bands - 1);
        match here.growth {
            Growth::Sowing if is_on => {
                let lane = Self::lane(acre, band, 0.22, 0.78);
                if let Some(w) = s.work[0] {
                    match self.team(with(w.kind), w.kind).filter(|_| w.teams > 0.005) {
                        Some(team) => { let v = self.vehicle(team, Load::Empty); self.file(v, dealt(teams(&w), here, day, MOST_TEAMS), &lane, TEAM, 44.0, key, of) }
                        None => self.abreast(acre, band, PersonState::Digging, dealt(people(w.hands), here, day, MOST_HANDS), key, of),
                    }
                }
                if let Some(w) = s.work[1] && band > 0 {
                    let lane = Self::lane(acre, band - 1, 0.3, 0.7);
                    match self.team(with(w.kind), w.kind).filter(|_| w.teams > 0.005) {
                        Some(team) => { let v = self.vehicle(team, Load::Empty); self.file(v, dealt(teams(&w), here, day, 1), &lane, TEAM, 40.0, key.and(1), of) }
                        None => { let p = self.person(PersonState::Sowing); self.file(p, dealt(people(w.hands), here, day, MOST_SOWERS), &lane, STROLL, 16.0, key.and(1), of) }
                    }
                }
            }
            Growth::Growing => {
                let Some(w) = s.work[0].filter(|_| snow < 0.3 && (0.1..0.75).contains(&s.season)) else { return };
                // They are now on one field and now on another, a week on each.
                let week = key.and(day.0.div_euclid(7) as u64);
                let share = (acre.m2 * here.sown / 10_000.0 / (s.ha * s.stands).max(0.1) as f64).min(1.0) as f32;
                let at = (unit(week, 3) * here.sown * bands as f64) as usize;
                match self.team(with(w.kind), w.kind).filter(|_| w.teams > 0.0) {
                    Some(team) => if count(w.teams * share * WEEDS_SEEN, unit(week, 4), 1) > 0 {
                        let v = self.vehicle(team, Load::Empty);
                        self.file(v, 1, &Self::lane(acre, at, 0.3, 0.7), TEAM * 1.3, 40.0, week, of);
                    },
                    None => {
                        let n = count(w.hands * share, unit(week, 4), 8);
                        if n > 0 { self.abreast(acre, at, PersonState::Hoeing, n, week, of); }
                    }
                }
            }
            Growth::Ripe => {
                let Some(w) = s.work[0] else {
                    // The last of it was cut some days ago, and what was cut still stands there as
                    // they left it.
                    let Some(kind) = left_by(self.all, s.crop) else { return };
                    return self.left_over(acre, here, self.team(with(kind), kind), kind, key, of);
                };
                let team = self.team(with(w.kind), w.kind).filter(|_| w.teams > 0.005);
                if is_on { self.bring_in(acre, here, year, w, team, band, key, day, of); }
                self.left_over(acre, here, team, w.kind, key, of);
            }
            _ => {}
        }
    }

    /// Side by side across a band, each with ground of his own before him.
    fn abreast(&mut self, acre: &Acre, band: usize, state: PersonState, many: usize, key: Key, of: Thing) {
        let (a, b) = acre.band(band.min(acre.bands() - 1));
        // They look across the rows, to where nothing is done yet.
        let angle = way_of(&[along(a, 0.5), along(b, 0.5)]) - std::f32::consts::FRAC_PI_2;
        let what = self.person(state);
        let begins = 0.1 + 0.4 * unit(key, 6) as f32;
        let apart = (7.0 / Self::long(a) as f32).min(0.8 / many.max(1) as f32);
        for i in 0..many {
            if !self.seen(i) { continue; }
            let own = key.and(40 + i as u64);
            let s = begins + i as f32 * apart;
            let at = lerp(along(a, s), along(b, s), 0.35 + 0.3 * unit(own, 1) as f32);
            self.put(what.clone(), (unit(own, 2) * 8.0) as u8, at, angle + 0.3 * (unit(own, 3) as f32 - 0.5), of);
        }
    }

    /// Mowers in a slanting line with those who gather and bind behind them, or a machine; and the
    /// wagon.
    #[allow(clippy::too_many_arguments)]
    fn bring_in(&mut self, acre: &Acre, here: &Here, year: &Year, w: AtWork, team: Option<VehicleWhat>, band: usize, key: Key, day: Day, of: Thing) {
        // They walk where it has just been cut, along what is still standing.
        let middle = acre.middle(band);
        let begun = band > 0 || here.gone >= middle;
        let edge = if here.gone >= middle { band } else { band.saturating_sub(1) };
        let along_it = if begun { [0.7, 0.93] } else { [0.0, 0.12] };
        // Whoever drives is drawn with his machine.
        let hands = if team.is_some() { w.hands - w.teams } else { w.hands };
        if let Some(team) = team {
            let v = self.vehicle(team, Load::Empty);
            self.file(v, dealt(teams(&w), here, day, MOST_TEAMS), &Self::lane(acre, edge, along_it[0], along_it[1]), TEAM, 40.0, key, of);
        }
        let state = if matches!(w.kind, FarmWork::Lift | FarmWork::Pick) { PersonState::Digging } else { PersonState::Reaping };
        let n = dealt(people(hands), here, day, MOST_HANDS);
        if state == PersonState::Digging { return self.abreast(acre, band, state, n, key, of); }
        // An even one has the scythe and an odd one the rake.
        let (cut, gather) = if team.is_some() { (0, n) } else { (n.div_ceil(2), n / 2) };
        for (many, odd, band, from, to, apart) in [(cut, 0, edge, along_it[0], along_it[1], 7.5), (gather, 1, edge, if begun { 0.2 } else { 0.0 }, if begun { 0.5 } else { 0.1 }, 9.0)] {
            let line = Self::lane(acre, band, from, to);
            let (long, begins) = (Self::long(&line), 0.35 + 0.3 * unit(key, 1));
            for i in 0..many {
                if !self.seen(i) { continue; }
                let what = self.person(PersonState::Reaping);
                let piece = self.row(what, (unit(key, 60 + i as u64) * 4.0) as u8 * 2 + odd);
                self.go(vec![piece], line.clone(), MOWS, begins - i as f64 * apart / long - odd as f64 * 0.03, false, Vec::new(), of);
            }
        }
        // One wagon goes to and fro as long as something lies there. While corn stands in its way it is
        // only loaded.
        if here.gone * here.days > 0.6 {
            let (full, empty) = if self.year >= 1935 && team.is_some_and(|t| matches!(t, VehicleWhat::Combine | VehicleWhat::Tractor)) {
                (self.vehicle(VehicleWhat::Lorry, Load::Sacks), self.vehicle(VehicleWhat::Lorry, Load::Empty))
            } else {
                (self.vehicle(VehicleWhat::HarvestWagon, Load::Sacks), self.vehicle(VehicleWhat::HarvestWagon, Load::Empty))
            };
            let turn = (unit(key, 8) * 8.0) as u8;
            let (full, empty) = (self.row(full, turn), self.row(empty, turn));
            let open = |home: &&(Arc<Vec<At>>, Vec<u16>)| here.gone > 0.55 && home.1.iter().all(|p| year.ploughland(*p, 0.5).high < 0.5);
            match acre.home.as_ref().filter(open) {
                Some((line, _)) => self.go(vec![full], line.clone(), TEAM, unit(key, 9), true, vec![empty], of),
                None => {
                    let (a, b) = acre.band(edge.saturating_sub(1));
                    let at = lerp(along(a, 0.2 + 0.6 * unit(key, 9) as f32), along(b, 0.2 + 0.6 * unit(key, 9) as f32), 0.5);
                    if begun { self.out.placed.push(Placed { piece: full, at, turn: way_of(a) - std::f32::consts::FRAC_PI_2, size: [LARGER; 3], of, risen: 1.0, lit: Lit::default(), climbs: 0.0 }); }
                }
            }
        }
    }

    /// Stooks, cocks and bales on what has been cut, for as long as they stand there.
    fn left_over(&mut self, acre: &Acre, here: &Here, team: Option<VehicleWhat>, kind: FarmWork, key: Key, of: Thing) {
        let machine = team.is_some_and(|t| matches!(t, VehicleWhat::Combine | VehicleWhat::Tractor));
        let (part, days, apart) = match (kind, machine) {
            (FarmWork::Lift | FarmWork::Pick, _) => return,
            (FarmWork::Hay, false) => (FieldPart::HayCock, 1.6..7.0, 15.0),
            (_, true) => (FieldPart::Bale, 0.3..16.0, 27.0),
            _ => (FieldPart::Stook, 0.3..8.0, 15.0),
        };
        let apart = if self.size == 0 { apart } else { apart * 2.0 };
        for j in 0..acre.bands() {
            let middle = acre.middle(j);
            let since = (here.gone - middle) * here.days;
            if here.gone < middle || here.sown < middle || !days.contains(&since) || acre.odd[j] { continue; }
            let (a, b) = acre.band(j);
            let long = Self::long(a);
            let n = (long / apart).floor() as usize;
            for i in 0..n {
                let own = key.and(900 + j as u64).and(i as u64);
                let s = ((i as f64 + 0.35 + 0.3 * unit(own, 1)) / n as f64) as f32;
                let at = lerp(along(a, s), along(b, s), 0.4 + 0.2 * unit(own, 2) as f32);
                let turn = match part {
                    // Square ones, then round ones, and hay in white wrapping.
                    FieldPart::Bale if self.year < 1972 => 0,
                    FieldPart::Bale if self.year >= 1988 && kind == FarmWork::Hay => 3,
                    FieldPart::Bale => 1,
                    _ => (unit(own, 3) * 8.0) as u8,
                };
                self.put(PieceWhat::Field(part.clone()), turn, at, (unit(own, 4) * 6.28) as f32, of);
            }
        }
    }

    /// Brush burns and stumps stand where ground was won for the plough.
    fn won(&mut self, acre: &Acre, cleared: f32, stumps: f32) {
        if acre.stumps.is_empty() || stumps <= 0.0 { return; }
        let of = Thing::Tract(acre.tract);
        let left = ((stumps / A_STUMP_H).ceil() as usize).min(acre.stumps.len());
        for (i, at) in acre.stumps.iter().take(left).enumerate() {
            if !self.seen(i) { continue; }
            self.put(PieceWhat::Tree { key: Key(0), shape: facts::PlantShape::Conifer, tall: 180, hard: false, state: TreeState::Stump }, (i % 8) as u8, *at, i as f32, of);
        }
        if cleared < CLEARS_HA { return; }
        // Whoever cleared a hectare in the last month was at it for all of the month.
        for (i, at) in acre.stumps.iter().rev().take((cleared * 2.0).ceil().clamp(1.0, 4.0) as usize).enumerate() {
            self.put(PieceWhat::Heap { ink: Ink::DarkTimber, wide: 30 }, i as u8, *at, i as f32 * 1.7, of);
            self.out.smoke.push(Smoke { at: [at[0], at[1] + 1.5, at[2]], ink: Ink::Smoke, much: 0.5, larger: 1.0 });
            let by = [at[0] + 9.0, at[1], at[2] + 3.0];
            self.put(self.person(PersonState::Digging), (i * 2) as u8, by, 2.6, of);
        }
    }

    /// Sheep on ground that rests.
    fn flock(&mut self, acre: &Acre, herd: Key, many: usize) {
        let of = Thing::Tract(acre.tract);
        for i in 0..many {
            if !self.seen(i) { continue; }
            let own = acre.key.and(0x5ee9).and(i as u64);
            let band = (unit(own, 1) * acre.bands() as f64) as usize;
            let (a, b) = acre.band(band);
            let s = (0.5 + (unit(acre.key, 77) - 0.5) * 0.4 + (unit(own, 2) - 0.5) * 0.5) as f32;
            let at = lerp(along(a, s), along(b, s), unit(own, 3) as f32);
            let state = if unit(own, 4) < 0.7 { AnimalState::Grazing } else { AnimalState::Standing };
            self.put(PieceWhat::Animal { key: herd, male: false, state }, (unit(own, 5) * 8.0) as u8, at, (unit(own, 6) * 6.28) as f32, of);
        }
    }

    // ------------------------------------------------------------ in a yard

    fn stead(&mut self, s: &Stead, yard: &YardLine, share: f64, milks: Option<(Key, f64)>, day: Day, snow: f32) {
        let of = Thing::Tract(s.tract);
        // What lies in the ricks of this farm. One that is half built or half eaten is half as high.
        let mine = share / s.many.max(1) as f64;
        let mut n = 0;
        for tonnes in [yard.ricks_t as f64 * mine, yard.hay_t as f64 * mine] {
            // A large farm builds larger ones, for want of ground.
            let mut left = tonnes / A_RICK_T;
            let most = (s.ricks.len() / 2) as f64;
            if left > most { left = most; }
            while left > 0.12 && n < s.ricks.len() {
                let up = left.min(1.0);
                let (at, angle) = s.ricks[n];
                let up = (up * 6.0).ceil() / 6.0;
                self.risen(PieceWhat::Farm(FarmPart::Rick), (unit(s.key, 200 + n as u64) * 8.0) as u8, at, angle, up as f32, of);
                left -= 1.0;
                n += 1;
            }
            n = n.max(s.ricks.len() / 2).min(s.ricks.len());
        }
        // Of the machines of a town each farm has its share, one farm in twelve a reaper.
        let has = |good: &str| yard.owns.iter().find(|o| self.all.goods[o.0].name == good).is_some_and(|o| unit(s.key, key_of(good).0) < o.1 as f64 * mine);
        let left = [("combine", VehicleWhat::Combine), ("tractor", VehicleWhat::Tractor), ("reaper", VehicleWhat::Reaper), ("seed_drill", VehicleWhat::Drill)].into_iter().find(|m| has(m.0)).map_or(VehicleWhat::Cart, |m| m.1);
        let loaded = left == VehicleWhat::Cart && unit(s.key, 62) < 0.4;
        let left = self.vehicle(left, if loaded { Load::Sacks } else { Load::Empty });
        self.put(left, (unit(s.key, 63) * 8.0) as u8, s.cart, s.turn + std::f32::consts::FRAC_PI_2, of);

        // Threshing goes on in one barn this week and in another the next.
        let week = s.key.and(0x7e5).and(day.0.div_euclid(7) as u64);
        let t = yard.threshing;
        let engine = self.team(yard.with[FarmWork::Thresh as usize], FarmWork::Thresh);
        let step = |a: f32, along: f32, out: f32| [s.beside[0] + a.cos() * along - a.sin() * out, s.beside[1], s.beside[2] - a.sin() * along - a.cos() * out];
        match engine {
            Some(VehicleWhat::Thresher) => if count((t.teams as f64 * mine * THRESHES_SEEN) as f32, unit(week, 1), 1) > 0 {
                let machine = self.vehicle(VehicleWhat::Thresher, Load::Empty);
                // Its nose, where the strap goes round, is to the engine.
                self.put(machine, 0, step(s.turn, -10.0, 0.0), s.turn - std::f32::consts::FRAC_PI_2, of);
                let steam = yard.with[FarmWork::Thresh as usize].and_then(|h| self.all.helpers.get(h as usize)).is_some_and(|h| h.power_kwh > 0.0);
                if steam {
                    let (engine, at) = (self.vehicle(VehicleWhat::PortableEngine, Load::Empty), step(s.turn, 17.0, 0.0));
                    self.put(engine, 0, at, s.turn + std::f32::consts::FRAC_PI_2, of);
                    self.out.smoke.push(Smoke { at: [at[0], at[1] + 3.6 * LARGER / 1.6, at[2]], ink: Ink::Smoke, much: 0.45, larger: 1.0 });
                }
                for i in 0..4 { let what = self.person(if i % 2 == 0 { PersonState::Reaping } else { PersonState::Carrying }); self.put(what, (i * 2 + 1) as u8, step(s.turn, -17.0 + 5.0 * i as f32, if i % 2 == 0 { 6.0 } else { -6.0 }), s.turn + i as f32 * 1.6, of); }
            },
            Some(_) => {}
            None => {
                let n = count((t.hands as f64 * mine) as f32, unit(week, 1), 4);
                for i in 0..n {
                    let a = i as f32 * 6.28 / n as f32 + 0.4;
                    let at = [s.floor[0] + a.cos() * 3.6, s.floor[1], s.floor[2] - a.sin() * 3.6];
                    self.put(self.person(PersonState::Flailing), (unit(week, 20 + i as u64) * 8.0) as u8, at, a + std::f32::consts::FRAC_PI_2, of);
                }
            }
        }
        // Twice a day the cows come home to be milked, with a girl or a boy behind them.
        if let (Some((key, heads)), Some(line)) = (milks, &s.lane) {
            let own = heads / s.many.max(1) as f64;
            if own < 1.5 || snow > 0.4 { return; }
            let n = (own.round() as usize).clamp(2, if self.size == 0 { 9 } else { 4 });
            let mut pieces: Vec<u32> = (0..n).map(|i| self.row(PieceWhat::Animal { key, male: false, state: AnimalState::Walking }, ((s.key.0 >> i) % 8) as u8)).collect();
            pieces.push(self.row(self.person(PersonState::Herding), ((s.key.0 >> 9) % 8) as u8));
            self.go(pieces, line.clone(), 0.9, unit(s.key, 61), true, Vec::new(), of);
        }
    }

    fn fells(&mut self, at: At, key: Key, tract: TractId, hands: f32, day: Day) {
        let of = Thing::Tract(tract);
        let week = key.and(day.0.div_euclid(7) as u64);
        let n = count(hands, unit(week, 1), 6);
        if n == 0 { return; }
        for i in 0..n {
            let a = (i as f32 + unit(week, 30 + i as u64) as f32 * 0.6) * 6.28 / n as f32;
            let far = 6.0 + 7.0 * unit(week, 40 + i as u64) as f32;
            let at = [at[0] + a.cos() * far, at[1], at[2] - a.sin() * far];
            self.put(self.person(PersonState::Felling), (unit(week, 50 + i as u64) * 8.0) as u8, at, a - std::f32::consts::FRAC_PI_2, of);
        }
        let stack = PieceWhat::Tree { key: Key(0), shape: facts::PlantShape::Conifer, tall: 180, hard: false, state: TreeState::Stack };
        self.put(stack, 1, at, unit(key, 3) as f32 * 6.28, of);
        for i in 0..5 { self.put(PieceWhat::Tree { key: Key(0), shape: facts::PlantShape::Conifer, tall: 180, hard: false, state: TreeState::Stump }, i, [at[0] + (i as f32 * 2.2).cos() * 11.0, at[1], at[2] + (i as f32 * 2.2).sin() * 11.0], i as f32, of); }
    }
}

/// Everybody who is out in the fields and yards of a patch on a day.
pub(crate) fn hands(laid: &Laid, sight: &Sight, when: When, years: &BTreeMap<TractId, Option<Year>>, snow: &dyn Fn(TractId) -> f32) -> Work {
    let size = laid.patch.key.size;
    let mut crew = Crew { all: &sight.facts, out: Work::default(), rows: BTreeMap::new(), year: when.day.year(), size };
    if size > SEEN { return crew.out; }
    let board = &sight.board;
    let yard_of = |t: TractId| board.tracts.get(t).and_then(|l| l.market).and_then(|m| board.yards.get(m));
    let m2_of = |t: TractId, u: Use| sight.land.tracts.get(t).map_or(0.0, |t| t.m2_of(u) as f64);
    for acre in &laid.acres {
        let Some(Some(year)) = years.get(&acre.tract) else { continue };
        let snow = snow(acre.tract);
        crew.won(acre, year.line.cleared.0, year.line.stumps);
        let here = match acre.what { Use::Plough => year.plough(acre.place), Use::Meadow => year.meadow(acre.place), _ => continue };
        let Some(here) = here.filter(|h| h.sown > 0.0 || !matches!(h.growth, Growth::Growing | Growth::Ripe)) else {
            // It rests, and whatever grazes here goes over it. A third of a pasture's grass grows on it.
            if snow > 0.4 || acre.what != Use::Plough { continue; }
            if let Some((herd, heads)) = grazes(sight, acre.tract) {
                let grass = m2_of(acre.tract, Use::Pasture) + m2_of(acre.tract, Use::Common);
                let rests = resting_m2(sight, acre.tract);
                let many = heads / 11.0 * REST_GRASS * acre.m2 / (grass + REST_GRASS * rests).max(1.0);
                crew.flock(acre, herd, count(many as f32, unit(acre.key, 78), 12));
            }
            continue;
        };
        if let Some(s) = year.state(here.crop) { crew.field(acre, &here, s, year, yard_of(acre.tract), when.day, snow); }
    }
    // Whoever digs drains, a ditch or the steps of a hillside is at it on one field of the tract after
    // the other.
    for (_, p) in board.projects.iter() {
        let (ProjectState::Rising, ProjectWhat::Ground { tract, .. }) = (p.state, &p.what) else { continue };
        let Some(fields) = laid.order.get(tract).filter(|_| snow(*tract) <= 0.4) else { continue };
        let week = p.key.and(when.day.0.div_euclid(14) as u64);
        // Which field it is every patch finds out for itself, and only one of them has the field.
        let (what, of) = if fields[0].is_empty() { (Use::Meadow, &fields[1]) } else { (Use::Plough, &fields[0]) };
        let Some((place, _)) = of.get(week.0 as usize % of.len().max(1)) else { continue };
        let n = count(p.hands, 0.5, 9);
        for acre in laid.acres.iter().filter(|a| n > 0 && a.tract == *tract && a.what == what && a.place == *place) {
            crew.abreast(acre, (unit(week, 2) * acre.bands() as f64) as usize, PersonState::Digging, n, week, Thing::Tract(*tract));
        }
    }
    for s in &laid.steads {
        let Some(yard) = s.town.and_then(|t| board.yards.get(t)) else { continue };
        let share = m2_of(s.tract, Use::Plough) / 10_000.0 / yard.tilled_ha.max(0.1) as f64;
        let milks = board.tracts.get(s.tract).and_then(|l| {
            l.herds.iter().filter_map(|(h, heads)| sight.facts.herds.get(*h).filter(|k| k.gives.iter().any(|g| sight.facts.goods[g.0].name == "milk")).map(|k| (k.key, *heads as f64))).max_by(|a, b| a.1.total_cmp(&b.1))
        });
        crew.stead(s, yard, share.min(1.0), milks, when.day, snow(s.tract));
    }
    for p in &laid.posts {
        match p {
            Post::Felling { tract, at, key } => {
                let (Some(yard), Some(l)) = (yard_of(*tract), board.afield.get(*tract)) else { continue };
                if l.felled.0 > 0.01 { crew.fells(*at, *key, *tract, yard.felling.hands * l.felled.0 / yard.felled_ha.max(l.felled).0, when.day); }
            }
            Post::Flock { tract, at, key, herd, month } => {
                if *month != sight.day.month().0 || snow(*tract) > 0.4 || !board.tracts.get(*tract).is_some_and(|l| l.herds.iter().any(|h| h.0 == *herd && h.1 >= A_FLOCK)) { continue; }
                crew.put(crew.person(PersonState::Herding), (unit(*key, 91) * 8.0) as u8, *at, (unit(*key, 92) * 6.28) as f32, Thing::Tract(*tract));
            }
        }
    }
    crew.out
}

/// Beside a pasture so much grows on ground that rests (`fields::grow`).
pub(crate) const REST_GRASS: f64 = 0.35;

/// Ploughland on which nothing stands this year: no crop is meant for it, or it was not sown.
pub(crate) fn resting_m2(sight: &Sight, tract: TractId) -> f64 {
    let all = &sight.facts;
    let sown: f64 = sight.board.afield.get(tract).map_or(0.0, |l| l.crops.iter().filter(|s| all.crops.get(s.crop).is_some_and(|c| super::crops::stands_on(all, c) == Use::Plough)).map(|s| (s.ha * if matches!(s.growth, Growth::Growing | Growth::Ripe) { s.stands } else { 1.0 }) as f64).sum());
    (sight.land.tracts.get(tract).map_or(0.0, |t| t.m2_of(Use::Plough) as f64) - sown * 10_000.0).max(0.0)
}

/// The same in eighths of the ploughland, for what is only laid anew when it has changed by a step.
pub(crate) fn resting_eighths(sight: &Sight, tract: TractId) -> u8 {
    let whole = sight.land.tracts.get(tract).map_or(0.0, |t| t.m2_of(Use::Plough) as f64);
    if whole > 0.0 { (resting_m2(sight, tract) / whole * 8.0).round() as u8 } else { 0 }
}

/// Sheep, goats and their like: small beasts that live on grass and go over it on their own feet. Bees
/// live on what grows there as well.
fn is_minded(all: &Catalogue, k: &facts::Herd) -> bool { k.grass > 0.4 && k.walks_km > 0.0 && all.goods.get(k.good).is_some_and(|g| (0.01..0.2).contains(&g.weight_t)) }

/// The small beasts that live on the grass of a tract, if it has any.
fn grazes(sight: &Sight, tract: TractId) -> Option<(Key, f64)> {
    let all = &sight.facts;
    sight.board.tracts.get(tract)?.herds.iter().filter_map(|(h, heads)| all.herds.get(*h).filter(|k| is_minded(all, k)).map(|k| (k.key, *heads as f64))).max_by(|a, b| a.1.total_cmp(&b.1))
}
