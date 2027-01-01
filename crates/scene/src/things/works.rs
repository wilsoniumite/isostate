//! A works as one sees it over its wall (design page 16): its steps set out along the way
//! the goods take, from the heaps at one end to the carts, wagons, boats or lorries at the
//! other.
//!
//! * **Every part keeps the look of its year.** A mill of 1780 stands by the gate, the
//!   factory of 1935 beside it and the shed of 2000 behind them, because the oldest part
//!   takes the ground next to the gate and each later one what is left.
//! * **Larger is more.** Twice the plant has twice the bays, and then a second shed.
//! * **The heaps are the stocks.** What lies in the yard is what the books say lies there.
//! * **Ground that nobody walks on is green.** A powder works has twenty hectares for four small
//!   mills, so that one can blow up without the next: they stand among trees, with paths between.
//!   In other yards grass grows where no cart turns.
//! * **Nothing leaves the outline** and nothing stands on anything else: every building asks
//!   [`Yard`] for its ground.

use super::index::{Here, Rise};
use super::put::*;
use super::steps::{self, Much, Step};
use super::yard::Yard;
use super::{given, inks, people, public, scaffolds, seen};
use crate::{GroundInk, Placed};
use crate::inner::{Bench, Tree};
use base::*;
use board::{Power, ProjectWhat, SentBy, Thing, WorksLine, WorksState};
use facts::{BuildKind, Good};
use kit::{Detail, Ink, Load, PersonState, Piece, PieceWhat, PlantPart, PlantWhat, Public, State, Vehicle, VehicleWhat, WayPart};
use land::{Site, Wet};
use std::sync::Arc;

/// One part of the plant, as it was built at one time.
struct Wing<'a> {
    build: BuildId,
    size: f64,
    year: i32,
    state: State,
    recipes: Vec<RecipeId>,
    /// Not up yet: how far, and whether in a scaffold.
    rising: Option<Rise>,
    works: Option<&'a WorksLine>,
    of: Thing,
}

impl Wing<'_> {
    fn risen(&self) -> f32 { self.rising.map_or(1.0, |r| r.done) }
    /// How far it has come, where a scaffold stands round it.
    fn in_scaffold(&self) -> Option<f32> { self.rising.filter(|r| r.scaffold).map(|r| r.done) }
}

/// Something that stands, for whoever has to stand beside it.
struct Stood { block: Oblong, what: PlantWhat, turned: bool }

pub(super) fn state_of(w: &WorksLine, year: i32) -> State {
    match w.state {
        WorksState::Rising | WorksState::Running | WorksState::Slack | WorksState::Homes => State::InUse,
        WorksState::Cold => State::Cold,
        WorksState::Derelict | WorksState::Gone => if (year - w.since.year()) as f64 > given::ROOF_YEARS.value { State::Roofless } else { State::Broken },
    }
}

fn wings<'a>(here: &Here<'a>, id: SiteId) -> Vec<Wing<'a>> {
    let sight = here.sight;
    let all = &sight.facts;
    let mut out = Vec::new();
    let part = |wid: WorksId, w: &'a WorksLine, (build, year, size): (BuildId, i16, f32)| {
        let recipes = w.makes.iter().map(|m| m.recipe).filter(|r| all.recipes.get(*r).is_some_and(|r| r.plant == Some(build))).collect();
        Wing { build, size: size as f64, year: year as i32, state: state_of(w, here.year), recipes, rising: None, works: Some(w), of: Thing::Works(wid) }
    };
    if let Some((wid, p)) = here.ix.beside.get(&id) { out.push(part(*wid, &sight.board.works[*wid], *p)); }
    for wid in here.ix.works_on.get(&id).into_iter().flatten() {
        let w = &sight.board.works[*wid];
        // What was put into old walls is not seen from outside, but for the light in the windows.
        if !w.walls.is_empty() {
            for (build, year, size) in &w.walls {
                out.push(Wing { build: *build, size: *size as f64, year: *year as i32, state: if w.state == WorksState::Rising { State::Cold } else { state_of(w, here.year) }, recipes: Vec::new(), rising: None, works: Some(w), of: Thing::Works(*wid) });
            }
            continue;
        }
        out.extend(here.ix.at_first(&sight.board, *wid).map(|p| part(*wid, w, *p)));
    }
    for pid in here.ix.rising_on.get(&id).into_iter().flatten() {
        let p = &sight.board.projects[*pid];
        if out.iter().any(|w| w.works.is_some_and(|w| !w.walls.is_empty())) { continue; }
        if let ProjectWhat::Plant { build, size, recipes, .. } = &p.what {
            out.push(Wing { build: *build, size: *size as f64, year: p.ready.year(), state: State::InUse, recipes: recipes.clone(), rising: Some(Rise::of(p)), works: None, of: Thing::Project(*pid) });
        }
    }
    out.retain(|w| w.size > 0.0 && all.builds.get(w.build).is_some());
    out.sort_by_key(|w| (w.rising.is_some(), w.year, w.build));
    out
}

pub(super) fn put(b: &mut Bench, here: &Here, id: SiteId, site: &Site) { lay_out(b, here, id, site, wings(here, id)); }

/// Below this share of floor a yard is mostly open ground.
const OPEN: f64 = 0.03;

/// From afar the pieces of a yard are fewer, as all that is built: its tallest and widest, and at
/// least one chimney. `first` is the first of them on the bench. One stands for so many as would fill
/// the ground if they were `larger`, and `is` says how much larger than near by they are drawn already.
pub(super) fn from_afar(b: &mut Bench, first: usize, smoke: usize, larger: f64, is: f64) {
    if larger <= 1.0 || b.placed.len() <= first { return; }
    let mut own: Vec<(f64, bool, Placed)> = b
        .placed
        .drain(first..)
        .map(|p| {
            let what = &b.pieces.rows[p.piece as usize].what;
            let [w, d] = b.kit.stands_on(&Piece { what: what.clone(), turn: 0 }).map(|m| (m * p.size[0]) as f64);
            // A chimney says more of a works than its longest shed.
            let tall = matches!(what, PieceWhat::Plant(PlantPart { what: PlantWhat::Chimney | PlantWhat::CoolingTower | PlantWhat::Gasholder | PlantWhat::BlastFurnace, .. }));
            (w * d, tall, p)
        })
        .collect();
    own.sort_by(|a, b| b.1.cmp(&a.1).then(b.0.total_cmp(&a.0)));
    let many = (own.len() as f64 / (larger * larger)).ceil().clamp(1.0, 14.0) as usize;
    // Some of the tall ones and then the broad ones.
    let tall = own.iter().filter(|p| p.1).count();
    // A chimney stands out: by it one knows a town that works from one that trades.
    let stands_out = (super::afar::marks_larger(b.size) / is).max(1.0) as f32;
    for p in own.iter_mut().take(tall) { p.2.size = p.2.size.map(|s| s * stands_out); }
    b.placed.extend(own.iter().take(tall.min(1 + many / 3)).chain(own.iter().skip(tall).take(many.max(1))).map(|p| p.2));
    let from = smoke.min(b.smoke.len());
    b.smoke[from..].sort_by(|a, b| b.much.total_cmp(&a.much));
    b.smoke.truncate(smoke + 1);
    // And its smoke comes out at the top of it as it stands now.
    if let Some(foot) = own.first().filter(|p| p.1).map(|p| p.2.at[1]) {
        for s in &mut b.smoke[from..] { (s.at[1], s.larger) = (foot + (s.at[1] - foot) * stands_out, s.larger * stands_out); }
    }
}

/// Waterworks and the like, which belong to a council and stand on no works' list.
pub(super) fn vessels(b: &mut Bench, here: &Here, id: SiteId, site: &Site, build: BuildId, size: f64, year: i32) {
    lay_out(b, here, id, site, vec![Wing { build, size, year, state: State::InUse, recipes: Vec::new(), rising: here.rise(id), works: None, of: Thing::Site(id) }]);
}

/// The making of one yard, for the parts of it to work on together.
struct Making<'a, 'b, 'k> {
    b: &'a mut Bench<'k>,
    here: &'a Here<'b>,
    site: &'a Site,
    yard: Yard,
    whole: Oblong,
    stood: Vec<Stood>,
    old_wall: Ink,
}

/// Floors of a plant of a size at its usual height, all of them together.
fn floors_m2(all: &facts::Catalogue, w: &Wing) -> f64 {
    let b = &all.builds[w.build];
    b.floor_m2 * w.size * (b.storeys[0].max(1) + b.storeys[1].max(1)) as f64 / 2.0
}

/// A shop or an office in a street of the middle: one house that stands on all of its ground, wall to
/// wall with the next. As many storeys as its floors need on so much ground, which is how dear
/// ground is seen from afar.
fn premises(b: &mut Bench, here: &Here, site: &Site, w: &Wing) {
    let all = &here.sight.facts;
    b.taken.push((site.edge.clone(), GroundInk::Paving));
    let Some(yard) = Yard::of(site, 0.0) else { return };
    let (whole, frame, level) = (yard.span(), yard.frame, site.level_m);
    let own = luck(site.key, "a house of business");
    let town_wall = site.town.and_then(|t| here.face(t)).map_or(Ink::RedBrick, |f| f.wall);
    let storeys = floors_m2(all, w) / (site.edge.area_m2() * 0.89).max(1.0);
    let faces = frame.angle - QUARTER;
    let state = w.state;
    let size_of_store = takes(b, &PieceWhat::Public(Public::DepartmentStore { decade: decade(w.year) }));
    let mut stand = |what: PieceWhat, u: f64, v: f64, fit: f64, size: [f64; 3]| {
        Item::new(what, frame.spot(u, v), faces, w.of).turn(turn_of(own.nth((u * 10.0) as i64))).scaled(fit).level(level).risen(w.risen()).put(b);
        if let Some(done) = w.in_scaffold() {
            scaffolds::round(b, frame.spot(u, v), faces, size, level, done, here.year, w.of);
        }
    };
    let (along, deep) = (whole.wide(), whole.deep());
    let middle = [(whole.u0 + whole.u1) / 2.0, (whole.v0 + whole.v1) / 2.0];
    if all.builds[w.build].kind == BuildKind::Shop {
        let what = PieceWhat::Public(Public::DepartmentStore { decade: decade(w.year) });
        let [wide, back] = size_of_store;
        // Side by side, if there is ground for more than one.
        let many = (along / wide).round().max(1.0);
        let fit = (along * 0.97 / many / wide).min(deep * 0.95 / back);
        if fit > 0.62 {
            for i in 0..many as usize { stand(what.clone(), whole.u0 + along * (i as f64 + 0.5) / many, middle[1], fit.min(1.2), [wide * fit / LARGE, back * fit / LARGE, 17.0]); }
            return;
        }
    }
    let (wide, back) = ((along - 1.0) / LARGE, (deep - 1.5) / LARGE);
    // It is drawn taller than it is broad, for its ground is not enlarged. Where that would make a
    // pencil of it, it has fewer storeys.
    let most = (wide.min(back) * 0.95).max(3.0);
    let storeys = storeys.round().clamp(1.0, most);
    let what = if all.builds[w.build].kind == BuildKind::Shop {
        PieceWhat::House(kit::House { style: kit::Style::OverShops, decade: decade(w.year), wide: dm(wide, 0.5), deep: dm(back, 0.5), storeys: storeys.clamp(3.0, 7.0) as u8, wall: town_wall, roof: Ink::Slate, joined: [false; 2], shop: true, state })
    } else {
        let wall = match w.year { ..1930 => if own.why("of stone").happens(0.45) { Ink::PaleStone } else { town_wall }, _ => if own.why("glass").happens(0.5) { Ink::Glass } else { Ink::Concrete } };
        PieceWhat::Plant(PlantPart { what: PlantWhat::Office, decade: decade(w.year), wide: dm(wide, 0.5), deep: dm(back, 0.5), tall: dm(storeys * 3.4, 1.0), wall, state })
    };
    stand(what, middle[0], middle[1], 1.0, [wide, back, storeys * 3.4 + 1.0]);
}

fn lay_out(b: &mut Bench, here: &Here, id: SiteId, site: &Site, wings: Vec<Wing>) {
    let all = &here.sight.facts;
    let area = site.edge.area_m2().max(1.0);
    if let [w] = &wings[..] {
        if matches!(all.builds[w.build].kind, BuildKind::Office | BuildKind::Shop) && all.builds[w.build].name != "studio" && floors_m2(all, w) > area * 0.8 { return premises(b, here, site, w); }
    }
    let floor_m2: f64 = wings.iter().map(|w| all.builds[w.build].floor_m2 * w.size).sum();
    let open = floor_m2 < area * OPEN && !wings.is_empty();
    let paved = wings.iter().all(|w| matches!(all.builds[w.build].kind, BuildKind::Office | BuildKind::Shop));
    b.taken.push((site.edge.clone(), if open { GroundInk::Grass } else if paved { GroundInk::Paving } else { GroundInk::Yard }));
    let Some(mut yard) = Yard::of(site, 1.4) else { return };
    let whole = yard.span();
    let old_wall = site.town.and_then(|t| here.face(t)).map_or(Ink::RedBrick, |f| f.wall);
    // Hands, heaps and carts are at the first gate of a works, and on a yard that it has elsewhere stands only its plant.
    let lines: Vec<&WorksLine> = here.ix.works_on.get(&id).into_iter().flatten().map(|w| &here.sight.board.works[*w]).collect();
    let hands: f32 = lines.iter().map(|w| seen::steps(w.hands as f64) as f32).fold(0.0, f32::max);
    let runs = lines.iter().copied().chain(wings.iter().filter_map(|w| w.works)).any(|w| matches!(w.state, WorksState::Running | WorksState::Slack));

    // Carts come in at the gate and turn before the first building.
    let (long, deep) = (whole.wide(), whole.deep());
    let turn_m = (deep * 0.22).min(18.0);
    let gate_m = (long * 0.35).min(15.0);
    yard.close(Oblong::about(0.0, turn_m / 2.0, gate_m, turn_m));
    let mut m = Making { b, here, site, yard, whole, stood: Vec::new(), old_wall };

    let rail = lines.iter().any(|w| w.makes.iter().any(|o| o.sent == SentBy::Rail)) || m.has_rails();
    if rail { m.siding(&lines, id, runs); }
    if hands > 25.0 { m.office(hands as f64, &wings, id); }

    let weigh = |w: &Wing| { let b = &all.builds[w.build]; (b.floor_m2 + b.yard_m2).max(1.0) * w.size };
    let sum: f64 = wings.iter().map(weigh).sum::<f64>().max(1.0);
    let mut before = 0.0;
    for (n, w) in wings.iter().enumerate() {
        let share = weigh(w) / sum;
        // The oldest stands next to the gate.
        let v = whole.v0 + deep * (before + share * if wings.len() == 1 { 0.6 } else { 0.5 });
        before += share;
        m.wing(w, n, v, site.edge.area_m2() * share);
    }
    m.stocks(&lines, id);
    if runs && m.b.detail != Detail::Far {
        m.wharf(id);
        m.sending(&lines, id);
    }
    if runs && m.b.detail != Detail::Far { m.cars(hands as f64, id); }
    // An outline with hardly anything in it, like a field of panels, has no wall.
    // Whoever writes and sells has a door on the street and no wall.
    let houses = wings.iter().all(|w| matches!(all.builds[w.build].kind, BuildKind::Office | BuildKind::Shop));
    // A country mill stands by its stream or on its hill, and there is no wall round it either.
    let mill = !m.stood.is_empty() && m.stood.iter().all(|s| matches!(s.what, PlantWhat::Watermill | PlantWhat::Windmill));
    if !open && !houses && !mill { m.wall(&wings, id, gate_m, runs); }
    if m.b.size <= 2 && !houses { m.green(open, runs); }
    if runs && m.b.detail == Detail::Near && hands > 10.0 {
        let gate = m.yard.frame.spot(0.0, turn_m * 0.6);
        people::about(m.b, gate, 1.5, turn_m * 0.4, (hands as f64 / 30.0).clamp(1.0, 7.0) as usize, PersonState::Carrying, site.key, Some(site.level_m), Thing::Site(id));
    }
}

/// The place in a yard nearest to a river, a lake or the sea, if one is close.
fn water_side(land: &land::Land, site: &Site) -> Option<Spot> {
    let r = &site.edge.0;
    let middle = site.edge.middle();
    let mut best: Option<(f64, Spot)> = None;
    for i in 0..r.len() {
        let half = r[i].toward(r[(i + 1) % r.len()], 0.5);
        let out = toward(middle, half);
        for k in 1..=6 {
            let m = 6.0 * k as f64;
            let wet = land.under(half.step(out, m)).is_some_and(|u| u.wet != Wet::Dry);
            if wet && best.is_none_or(|b| m < b.0) { best = Some((m, half)); }
        }
    }
    Some(best?.1.toward(middle, 0.06))
}

/// The berth of the boat at the wharf of a works: her middle and the way she lies, along the bank, in water from stem to stern
/// and nowhere else.
fn berth(land: &land::Land, site: &Site, [wide, long]: [f64; 2]) -> Option<(Spot, f64)> {
    let edge = water_side(land, site)?;
    let out = toward(site.edge.middle(), edge);
    let wet = |s: Spot| land.under(s).is_some_and(|u| u.wet != Wet::Dry);
    let floats = |at: &Spot| [-0.48, -0.25, 0.0, 0.25, 0.48].iter().all(|t| { let s = at.step(out + QUARTER, long * t); wet(s) && wet(s.step(out, -wide / 2.0)) && wet(s.step(out, wide / 2.0)) });
    (1..32).map(|m| edge.step(out, 2.5 * m as f64)).find(floats).map(|at| (at, out + QUARTER))
}

/// The barge that a works sends its goods by, and what she carries, if it sends any by water.
fn barge(here: &Here, id: SiteId) -> Option<PieceWhat> {
    let all = &here.sight.facts;
    let sent = here.ix.works_on.get(&id)?.iter().map(|w| &here.sight.board.works[*w]).filter(|w| matches!(w.state, WorksState::Running | WorksState::Slack));
    let first = sent.filter_map(|w| w.makes.iter().max_by(|a, b| a.a_month.total_cmp(&b.a_month))).find(|m| m.sent == SentBy::Boat)?;
    Some(PieceWhat::Vehicle(Vehicle { what: VehicleWhat::Barge, decade: decade(here.year.min(1949)), load: inks::load(all, all.recipes.get(first.recipe)?.main(), here.year) }))
}

/// A boat at the wharf of a works: her middle, the way she lies, and how broad and long she is.
pub(super) struct Berth { boat: PieceWhat, at: Spot, along: f64, size: [f64; 2] }

impl Berth {
    fn hull(&self) -> Ring { Frame::new(self.at, self.along).ring(Oblong::about(0.0, 0.0, self.size[1] + 2.0, self.size[0] + 2.0)) }
}

/// Where the boat of a works lies. Works that stand side by side on a bank have one berth between them where there is no room for
/// two, and she that lies there belongs to the one that came first. Each asks those before it, and so is asked once and remembered:
/// along a river front of a dozen works everybody would ask everybody over again.
fn berthed(b: &Bench, here: &Here, id: SiteId) -> Option<Arc<Berth>> {
    if let Ok(known) = here.ix.berths.lock() && let Some(found) = known.get(&id) { return found.clone(); }
    let land = &here.sight.land;
    let found = barge(here, id).and_then(|boat| {
        let size = takes(b, &boat);
        let (at, along) = berth(land, &land.sites[id], size)?;
        let mine = Berth { boat, at, along, size };
        let hull = mine.hull();
        let taken = land.sites_in(&hull.bounds().grown(size[1]), here.sight.day).into_iter().filter(|o| *o < id).any(|o| berthed(b, here, o).is_some_and(|o| o.hull().overlaps(&hull)));
        (!taken).then(|| Arc::new(mine))
    });
    if let Ok(mut known) = here.ix.berths.lock() { known.insert(id, found.clone()); }
    found
}

/// How deep a building of a kind is in life, and how long one may get before another is
/// put beside it.
fn span(what: PlantWhat, area_m2: f64) -> (f64, f64) {
    match what {
        PlantWhat::Workshop => (6.0, 24.0),
        PlantWhat::Mill => (11.0, 48.0),
        PlantWhat::Hall => (14.0, 90.0),
        PlantWhat::PaleFactory => (14.0, 80.0),
        PlantWhat::Office => (10.0, 44.0),
        PlantWhat::BoilerHouse => (8.0, 26.0),
        PlantWhat::EngineHouse => (6.0, 9.0),
        // Under a roof in many teeth, or on posts, one can go on in both directions.
        PlantWhat::SawRoof | PlantWhat::Shed | PlantWhat::CleanHall => ((area_m2 / 1.9).sqrt().clamp(7.0, 60.0), 120.0),
        _ => (10.0, 60.0),
    }
}

impl Making<'_, '_, '_> {
    fn level(&self) -> f32 { self.site.level_m }
    fn year(&self) -> i32 { self.here.year }

    fn piece(&mut self, what: PieceWhat, block: Oblong, turned: bool, of: Thing, turn: u8, risen: f32) {
        let [u, v] = block.middle();
        // Fronts look back towards the gate; what was turned looks along the yard.
        let faces = self.yard.frame.angle - QUARTER + if turned { QUARTER } else { 0.0 };
        Item::new(what, self.yard.frame.spot(u, v), faces, of).turn(turn).level(self.level()).risen(risen).put(self.b);
    }

    // ------------------------------------------------------------ the steps

    fn wing(&mut self, w: &Wing, n: usize, v: f64, ground_m2: f64) {
        let all = &self.here.sight.facts;
        let build = &all.builds[w.build];
        if build.kind == BuildKind::Shop && w.size >= 4.0 && self.great_shop(w, v) { return; }
        let mut plan = steps::of(all, build, &w.recipes, w.year);
        self.power(w, &mut plan);
        let floors: f64 = plan.iter().map(|s| if let Much::Floor(f) = s.much { f } else { 0.0 }).sum::<f64>().max(1.0);
        let drawn_m2 = (build.floor_m2 * w.size * given::SPREADS.value).min(ground_m2 * given::COVERED.value);
        let luck = luck(self.site.key, "a part of a works").nth(w.year as i64 * 31 + n as i64);
        let many = plan.len() as f64;
        for (k, step) in plan.iter().enumerate() {
            let near = [self.whole.u0 + self.whole.wide() * (k as f64 + 0.5) / many, v];
            let luck = luck.nth(k as i64);
            match step.much {
                Much::Floor(share) => self.building(w, step, drawn_m2 * share / floors, near, luck),
                Much::Each { size, wide, deep } => {
                    let real = (w.size / size).ceil().max(1.0);
                    let most = match step.what { PlantWhat::PanelRow => 400.0, PlantWhat::Turbine => 120.0, _ => 20.0 };
                    let count = (real / LARGE).ceil().clamp(1.0, most) as usize;
                    // What is the whole of its works, like a mill, takes most of the ground there is.
                    self.vessels(w, step, count, [wide, deep], near, luck, if plan.len() == 1 { 0.8 } else { 0.45 });
                }
            }
        }
    }

    /// A shop large enough for a site of its own: a department store on dear ground, and
    /// where people come by car a shopping centre with their cars before it.
    fn great_shop(&mut self, w: &Wing, v: f64) -> bool {
        let cars = self.site.town.and_then(|t| self.here.face(t)).map_or(0.0, |f| f.cars);
        let by_car = w.year >= 1955 && cars > 0.15;
        let what = PieceWhat::Public(if by_car { Public::ShoppingCentre } else { Public::DepartmentStore { decade: decade(w.year) } });
        let [wide, deep] = takes(self.b, &what);
        // It has one shape, so a small one is the same one smaller.
        let share = if by_car { 0.5 } else { 0.85 };
        let fit = (self.whole.wide() * 0.92 / wide).min(self.whole.deep() * share / deep).min(1.0);
        if fit < 0.2 { return false; }
        let back = if by_car { self.whole.v1 } else { v };
        let Some(o) = self.yard.take(wide * fit, deep * fit, [(self.whole.u0 + self.whole.u1) / 2.0, back], 1.0) else { return false };
        let [u, v] = o.middle();
        let (at, faces, level) = (self.yard.frame.spot(u, v), self.yard.frame.angle - QUARTER, self.level());
        Item::new(what, at, faces, w.of).turn(turn_of(luck(self.site.key, "a great shop"))).scaled(fit).level(level).risen(w.risen()).put(self.b);
        self.stood.push(Stood { block: o, what: PlantWhat::Shed, turned: false });
        if let Some(done) = w.in_scaffold() { self.scaffold(o, false, [wide * fit / LARGE, deep * fit / LARGE, 11.0], done, w.of, true); }
        true
    }

    /// What turns the wheels, where the steps do not have it already.
    fn power(&self, w: &Wing, plan: &mut Vec<Step>) {
        let Some(works) = w.works else { return };
        let has = |plan: &[Step], what: PlantWhat| plan.iter().any(|s| s.what == what);
        let vessel = |what, wide, deep, tall, burns| Step { what, much: Much::Each { size: 1.0e9, wide, deep }, tall, burns };
        match works.power {
            Power::Water if !has(plan, PlantWhat::Dam) && !has(plan, PlantWhat::Watermill) => plan.push(vessel(PlantWhat::WaterWheel, 1.8, 6.0, 6.0, false)),
            Power::Wind if !has(plan, PlantWhat::Windmill) => plan.push(vessel(PlantWhat::Windmill, 6.0, 6.0, 11.0, false)),
            Power::Steam => {
                if !has(plan, PlantWhat::EngineHouse) && !has(plan, PlantWhat::BoilerHouse) { plan.push(vessel(PlantWhat::EngineHouse, 7.0, 6.0, 8.0, false)); }
                if !has(plan, PlantWhat::Chimney) { plan.push(vessel(PlantWhat::Chimney, 3.0, 3.0, 26.0, true)); }
                // Boilers of a size want more water than a pump brings when it is wanted.
                if (1875..1965).contains(&w.year) && w.size >= 4.0 { plan.push(vessel(PlantWhat::WaterTower, 6.0, 6.0, 19.0, false)); }
            }
            Power::Wire if w.year >= 1910 && w.size >= 1.0 && !has(plan, PlantWhat::Transformers) => plan.push(vessel(PlantWhat::Transformers, 6.0, 4.0, 3.5, false)),
            _ => {}
        }
        // A plant that burns nothing any more keeps its chimney but no smoke comes out.
        if matches!(works.power, Power::Wire | Power::Hands | Power::Horses) && w.recipes.iter().all(|r| self.here.sight.facts.recipes.get(*r).is_none_or(|r| r.heat_mj <= 0.0)) {
            for s in plan.iter_mut() { s.burns = false; }
        }
    }

    fn wall_of(&self, what: PlantWhat, year: i32, luck: Chance) -> Ink {
        let paints = [Ink::Paint1, Ink::Paint2, Ink::Paint3, Ink::Tin, Ink::Tin];
        match (what, year) {
            (PlantWhat::Furnace | PlantWhat::BlastFurnace, y) if y > 1870 => Ink::Iron,
            (PlantWhat::Chimney | PlantWhat::Silo | PlantWhat::CoolingTower, y) if y >= 1930 => Ink::Concrete,
            (PlantWhat::Shed | PlantWhat::Hall, y) if y >= 1960 => paints[luck.why("its paint").below(5) as usize],
            (PlantWhat::Shed, y) if y < 1900 => Ink::DarkTimber,
            (PlantWhat::CleanHall, _) => Ink::Limewash,
            (PlantWhat::PaleFactory, _) => if luck.why("rendered").happens(0.5) { Ink::Limewash } else { Ink::Concrete },
            (PlantWhat::Office, y) if y >= 1930 => if luck.why("glass").happens(0.5) { Ink::Glass } else { Ink::Concrete },
            (_, y) if y >= 1930 => if luck.why("brick still").happens(0.4) { Ink::RedBrick } else { Ink::Concrete },
            _ => self.old_wall,
        }
    }

    fn building(&mut self, w: &Wing, step: &Step, area_m2: f64, near: [f64; 2], luck: Chance) {
        // In metres of life from here on; the ground is taken as drawn.
        let life_m2 = area_m2 / (LARGE * LARGE);
        let (deep, longest) = span(step.what, life_m2);
        let room = (self.whole.wide().max(self.whole.deep()) * 0.86 / LARGE).max(5.0);
        let deep = deep.min(self.whole.wide().min(self.whole.deep()) * 0.8 / LARGE).max(3.5);
        let whole = (life_m2 / deep).max(5.0);
        let count = (whole / longest.min(room)).ceil().clamp(1.0, 8.0) as usize;
        let each = whole / count as f64;
        let wall = self.wall_of(step.what, w.year, luck);
        for i in 0..count {
            // Side by side, each a little further into the yard.
            let near = [near[0], near[1] + (i as f64 - (count - 1) as f64 / 2.0) * (deep * LARGE + 4.0)];
            let (mut wide, mut narrow) = ((each / 1.5).round().max(3.0) * 1.5, deep);
            let found = loop {
                if let Some(f) = self.yard.take_either(wide * LARGE, narrow * LARGE, near, 1.5) { break Some(f); }
                // Where it does not fit it is shorter, and then it is narrower.
                if wide > narrow * 1.2 && wide > 6.0 { wide = (wide * 0.7).max(5.0); } else if narrow > 4.5 { (wide, narrow) = (wide * 0.85, narrow * 0.8); } else { break None; }
            };
            let Some((block, turned)) = found else { return };
            let what = PieceWhat::Plant(PlantPart { what: step.what, decade: decade(w.year), wide: dm(wide, 0.5), deep: dm(narrow, 0.5), tall: dm(step.tall, 0.5), wall, state: w.state });
            self.piece(what, block, turned, w.of, turn_of(luck.nth(i as i64)), w.risen());
            if let Some(done) = w.in_scaffold() { self.scaffold(block, turned, [wide, narrow, step.tall + 2.0], done, w.of, i == 0); }
            self.stood.push(Stood { block, what: step.what, turned });
            if step.burns && w.rising.is_none() { self.smokes(w, block, step.tall + 3.0, 0.35); }
        }
    }

    /// Vessels stand in rows, as whoever laid their pipes would have them.
    #[allow(clippy::too_many_arguments)]
    fn vessels(&mut self, w: &Wing, step: &Step, count: usize, size: [f64; 2], near: [f64; 2], luck: Chance, share: f64) {
        // In a small works everything that comes in one piece is smaller too: no wider than this share
        // of the yard.
        let small = self.whole.wide().min(self.whole.deep());
        let fit = (small * share / (size[0].min(size[1]) * LARGE)).min(self.whole.wide().max(self.whole.deep()) * 0.8 / (size[0].max(size[1]) * LARGE)).min(1.0);
        if fit < 0.18 { return; }
        let [wide, deep] = [size[0] * fit, size[1] * fit];
        let tall = if step.what == PlantWhat::Chimney { step.tall * (0.65 + 0.35 * w.size.max(0.1).cbrt()).min(1.6) } else { step.tall } * fit.max(0.6);
        // From afar the small ones are left out, but they keep their places: nothing moves
        // when one comes nearer.
        let seen = self.b.detail != Detail::Far || wide.max(deep).max(tall) >= 7.0;
        // A wheel stands in the water; a chimney and an engine house beside what they serve.
        let near = match step.what {
            PlantWhat::WaterWheel | PlantWhat::Watermill | PlantWhat::Slipway => self.water_side().unwrap_or(near),
            PlantWhat::Chimney | PlantWhat::BoilerHouse | PlantWhat::EngineHouse => self.beside(near),
            _ => near,
        };
        // What stands alone needs no way round it.
        let air = if share > 0.5 { 0.3 } else { 1.2 };
        let (cw, cd) = (wide * LARGE + 2.0 * air, deep * LARGE + 2.0 * air);
        // As many to a row as makes the block about twice as wide as deep.
        let across = ((count as f64 * 1.8 * cd / cw).sqrt().ceil() as usize).clamp(1, count);
        let rows = count.div_ceil(across);
        let mut spots: Vec<(Oblong, bool)> = Vec::new();
        if step.what == PlantWhat::Turbine {
            // A turbine has a small foot and a great reach. In life there are fields between them; here as
            // many stand as can turn in this yard without striking one another.
            let rotor = tall * 0.66 * LARGE;
            let places = |m: f64| 1 + ((m - cw).max(0.0) / rotor) as usize;
            let place = |k: usize, n: usize, from: f64, to: f64| if n > 1 { from + cw / 2.0 + (to - from - cw) * k as f64 / (n - 1) as f64 } else { (from + to) / 2.0 };
            let (along, back) = (places(self.whole.wide()), places(self.whole.deep()));
            for i in 0..count.min(along * back) {
                let want = [place(i % along, along, self.whole.u0, self.whole.u1), place(i / along, back, self.whole.v0, self.whole.v1)];
                let Some(o) = self.yard.take(wide * LARGE, deep * LARGE, want, air) else { break };
                let clear = |s: &(Oblong, bool)| { let (a, b) = (s.0.middle(), o.middle()); maths::hypot(a[0] - b[0], a[1] - b[1]) > rotor * 0.95 };
                if spots.iter().all(clear) { spots.push((o, false)); }
            }
        } else if count > 1 {
            if let Some((all, turned)) = self.yard.take_either(cw * across as f64, cd * rows as f64, near, 0.5) {
                let (sw, sd) = if turned { (cd, cw) } else { (cw, cd) };
                for i in 0..count {
                    let (x, y) = if turned { (i / across, i % across) } else { (i % across, i / across) };
                    spots.push((Oblong::about(all.u0 + sw * (x as f64 + 0.5), all.v0 + sd * (y as f64 + 0.5), sw - 2.0 * air, sd - 2.0 * air), turned));
                }
            }
        }
        if spots.is_empty() {
            for _ in 0..count {
                let Some(s) = self.yard.take_either(wide * LARGE, deep * LARGE, near, air) else { break };
                spots.push(s);
            }
        }
        // By its gasholder one knows a gasworks. Where the halls have left too little room it is a smaller
        // one, and not none.
        if spots.is_empty() && share > 0.2 { return self.vessels(w, step, count, size, near, luck, share * 0.85); }
        let wall = self.wall_of(step.what, w.year, luck);
        let what = PieceWhat::Plant(PlantPart { what: step.what, decade: decade(w.year), wide: dm(wide, 0.2), deep: dm(deep, 0.2), tall: dm(tall, 1.0), wall, state: w.state });
        for (i, (block, turned)) in spots.into_iter().enumerate() {
            // A slip runs down to the water and not to the gate.
            let turned = if step.what == PlantWhat::Slipway { false } else { turned };
            self.stood.push(Stood { block, what: step.what, turned });
            if !seen { continue; }
            if step.what == PlantWhat::Slipway { self.slip(what.clone(), block, w); } else { self.piece(what.clone(), block, turned, w.of, turn_of(luck.nth(i as i64)), w.risen()); }
            if w.rising.is_some() { continue; }
            match step.what {
                PlantWhat::CoolingTower => self.steams(w, block, tall),
                _ if step.burns => self.smokes(w, block, tall, if step.what == PlantWhat::Chimney { 1.0 } else { 0.25 }),
                _ => {}
            }
        }
        if let Some(done) = w.in_scaffold() {
            if let Some(block) = self.stood.last().map(|s| s.block) { self.scaffold(block, false, [wide, deep, tall.min(24.0)], done, w.of, false); }
        }
    }

    fn slip(&mut self, what: PieceWhat, block: Oblong, w: &Wing) {
        let [u, v] = block.middle();
        let at = self.yard.frame.spot(u, v);
        let to = self.water_side().map_or(self.yard.frame.angle + QUARTER, |p| toward(at, self.yard.frame.spot(p[0], p[1])));
        // Square to the yard, on whichever side the water is.
        let turns = (off(to, self.yard.frame.angle) / QUARTER).round();
        Item::new(what, at, self.yard.frame.angle + turns * QUARTER, w.of).level(self.level()).risen(w.risen()).put(self.b);
    }

    fn scaffold(&mut self, block: Oblong, turned: bool, size: [f64; 3], done: f32, of: Thing, crane: bool) {
        let [u, v] = block.middle();
        let faces = self.yard.frame.angle - QUARTER + if turned { QUARTER } else { 0.0 };
        let (at, level, year) = (self.yard.frame.spot(u, v), self.level(), self.year());
        scaffolds::round(self.b, at, faces, size, level, done, year, of);
        if crane {
            if let Some(c) = self.yard.take(8.0, 8.0, [u, block.v0 - 6.0], 0.3) {
                let [u, v] = c.middle();
                scaffolds::crane(self.b, self.yard.frame.spot(u, v), faces, size[2], level, year, of);
            }
        }
    }

    // ------------------------------------------------------------ smoke

    /// How hard the fires are driven, and whether what they burn smokes.
    fn fire(&self, w: &Wing) -> (f32, f64) {
        let Some(works) = w.works else { return (0.6, 0.6) };
        if !matches!(works.state, WorksState::Running | WorksState::Slack) { return (0.0, 0.0); }
        let all = &self.here.sight.facts;
        let burnt: Vec<GoodId> = w.recipes.iter().filter_map(|r| all.recipes.get(*r)).flat_map(|r| r.fuels.iter().copied()).collect();
        // The fuel that lies in the yard is the one that is burnt.
        let smokes = works.heap.iter().filter(|h| burnt.contains(&h.0) || works.power == Power::Steam).filter_map(|h| all.goods.get(h.0)?.burns).map(|x| x.smoke).fold(f64::NAN, f64::max);
        let smokes = if smokes.is_nan() { if self.year() < 1960 { 0.7 } else { 0.25 } } else { smokes };
        (seen::share(works.busy).clamp(0.15, 1.0), smokes)
    }
    fn smokes(&mut self, w: &Wing, block: Oblong, tall: f64, share: f32) {
        let (busy, smoke_) = self.fire(w);
        if busy <= 0.0 { return; }
        let [u, v] = block.middle();
        let ink = if smoke_ > 0.3 { Ink::Smoke } else { Ink::Steam };
        let much = busy * share * (0.35 + 0.65 * smoke_.min(1.0) as f32) * (0.5 + 0.5 * w.size.min(4.0) as f32 / 4.0);
        let at = self.yard.frame.spot(u, v);
        let level = self.level();
        smoke(self.b, at, level, tall, ink, much);
    }
    fn steams(&mut self, w: &Wing, block: Oblong, tall: f64) {
        let (busy, _) = self.fire(w);
        let [u, v] = block.middle();
        let (at, level) = (self.yard.frame.spot(u, v), self.level());
        smoke(self.b, at, level, tall, Ink::Steam, busy);
    }

    // ------------------------------------------------------------ open ground

    /// Where nothing stands and nobody walks. In an open yard paths lead to every building and
    /// trees stand between them; in a crowded one grass grows along the wall.
    fn green(&mut self, open: bool, runs: bool) {
        let frame = self.yard.frame;
        let own = luck(self.site.key, "open ground in a yard");
        // Panels lie in the open in grass, and nobody plants a tree that would stand in their light.
        let panels = self.stood.iter().any(|s| s.what == PlantWhat::PanelRow);
        if open {
            let blocks: Vec<Oblong> = self.stood.iter().filter(|s| s.what != PlantWhat::PanelRow).map(|s| s.block).collect();
            for (i, o) in blocks.iter().enumerate() {
                let [u, v] = o.middle();
                let round = Oblong { u0: o.u0 - 6.0, v0: o.v0 - 6.0, u1: o.u1 + 6.0, v1: o.v1 + 6.0 };
                self.b.taken.push((frame.ring(round), GroundInk::Yard));
                let bend = frame.spot(u * 0.5 + own.nth(i as i64).between(-12.0, 12.0), v * 0.55);
                self.b.taken.push((Line(vec![frame.spot(0.0, 0.0), bend, frame.spot(u, v)]).strip(5.0), GroundInk::Dirt));
                self.yard.close(Oblong { u0: round.u0 - 3.0, v0: round.v0 - 3.0, u1: round.u1 + 3.0, v1: round.v1 + 3.0 });
            }
        }
        // Patches of grass, the largest first, from the far corners inward.
        if !open {
            let far = [[self.whole.u0, self.whole.v1], [self.whole.u1, self.whole.v1], [self.whole.u0, (self.whole.v0 + self.whole.v1) / 2.0], [self.whole.u1, (self.whole.v0 + self.whole.v1) / 2.0]];
            let side = self.whole.wide().min(self.whole.deep());
            for share in [0.5, 0.34, 0.22] {
                let size = side * share;
                if size < 12.0 { break; }
                for (k, near) in far.iter().enumerate() {
                    if runs && own.nth(k as i64).why("paved all the same").happens(0.25) { continue; }
                    let Some((o, _)) = self.yard.take_either(size * 1.4, size, *near, 1.5) else { continue };
                    self.b.taken.push((frame.ring(o), if runs { GroundInk::Grass } else { GroundInk::DryGrass }));
                    self.plant(o, own.nth(10 + k as i64), if runs { 900.0 } else { 350.0 });
                }
            }
            return;
        }
        let whole = self.whole;
        if !panels { self.plant(whole, own, 260.0); }
    }

    /// Trees on so much ground, one to so many square metres, where nothing stands.
    fn plant(&mut self, o: Oblong, own: Chance, each_m2: f64) {
        let many = ((o.wide() * o.deep() / each_m2) as i64).min(400);
        for i in 0..many {
            let own = own.why("a tree").nth(i);
            let (u, v) = (own.why("along").between(o.u0, o.u1), own.why("across").between(o.v0, o.v1));
            let at = self.yard.frame.spot(u, v);
            if !self.site.edge.holds(at) || self.stood.iter().any(|s| u > s.block.u0 - 6.0 && u < s.block.u1 + 6.0 && v > s.block.v0 - 6.0 && v < s.block.v1 + 6.0) { continue; }
            self.b.trees.push(Tree { at, key: self.site.key.and(0x9a7).and(i as u64), tall_m: own.why("how tall").between(5.0, 11.0), larger: 1.0 });
        }
    }

    // ------------------------------------------------------------ places

    /// Just beside the largest building nearest to a place.
    fn beside(&self, near: [f64; 2]) -> [f64; 2] {
        let far = |s: &&Stood| { let m = s.block.middle(); (m[0] - near[0]).powi(2) + (m[1] - near[1]).powi(2) - s.block.wide() * s.block.deep() };
        let roofed = |w: PlantWhat| matches!(w, PlantWhat::Mill | PlantWhat::Hall | PlantWhat::SawRoof | PlantWhat::Shed | PlantWhat::PaleFactory | PlantWhat::Workshop | PlantWhat::CleanHall | PlantWhat::BoilerHouse);
        self.stood.iter().filter(|s| roofed(s.what)).min_by(|a, b| far(a).total_cmp(&far(b))).map_or(near, |s| [s.block.u1 + 4.0, (s.block.v0 + s.block.v1) / 2.0])
    }

    /// The place in the yard nearest to a river, a lake or the sea, if one is close.
    fn water_side(&self) -> Option<[f64; 2]> { water_side(&self.here.sight.land, self.site).map(|s| self.yard.frame.uv(s)) }

    /// Does a railway end here?
    fn has_rails(&self) -> bool {
        let ways = &self.here.sight.ways;
        ways.links_in(&base::geo::Bounds::of(&[self.site.gate]).grown(30.0), self.here.sight.day).into_iter().any(|l| {
            let l = &ways.links[l];
            let rail = self.here.sight.facts.way_kinds.get(l.kind).is_some_and(|k| k.medium == facts::Medium::Rail && k.wide_m > 5.0);
            rail && l.ends.iter().any(|n| ways.nodes[*n].at.far(self.site.gate) < 30.0)
        })
    }

    // ------------------------------------------------------------ the yard

    /// A track in from the gate along the wall, with wagons on it and a stop at its end.
    fn siding(&mut self, lines: &[&WorksLine], id: SiteId, runs: bool) {
        const TRACK_M: f64 = 8.5;
        let long = (self.whole.u1 - 4.0).min(150.0).max(self.whole.wide() * 0.3).min(self.whole.wide() * 0.8);
        let Some((o, turned)) = self.yard.take_either(long, TRACK_M, [self.whole.u1 - long / 2.0, self.whole.v0 + TRACK_M / 2.0 + 2.0], 0.3) else { return };
        self.b.taken.push((self.yard.frame.ring(o), GroundInk::Ballast));
        if self.b.detail == Detail::Far { return; }
        let year = self.year();
        let of = Thing::Site(id);
        let load = lines.first().and_then(|w| w.makes.first()).and_then(|m| self.here.sight.facts.recipes.get(m.recipe)).map_or(Load::Empty, |r| inks::load(&self.here.sight.facts, r.main(), year));
        let wagon = |load| PieceWhat::Vehicle(Vehicle { what: VehicleWhat::Truck, decade: decade(year - 8), load });
        let each = takes(self.b, &wagon(load))[1] + 1.5;
        let run = if turned { o.deep() } else { o.wide() };
        let many = if runs { ((run - 4.0) / each).floor().max(0.0) as usize } else { 0 };
        let [u, v] = o.middle();
        let angle = self.yard.frame.angle + if turned { QUARTER } else { 0.0 };
        let level = self.level();
        for i in 0..many.min(9) {
            let along = -run / 2.0 + 2.0 + each * (i as f64 + 0.5);
            let at = if turned { self.yard.frame.spot(u, v + along) } else { self.yard.frame.spot(u + along, v) };
            // Some are loaded, some wait.
            let full = luck(self.site.key, "a wagon").nth(i as i64).happens(0.6);
            Item::new(wagon(if full { load } else { Load::Empty }), at, angle, of).level(level).put(self.b);
        }
        // A works of a size has an engine of its own to push them about.
        let hands = lines.iter().map(|w| seen::steps(w.hands as f64)).sum::<f64>();
        if runs && hands > 300.0 && (1850..1985).contains(&year) && many > 3 {
            let along = -run / 2.0 + 2.0 + each * (many.min(9) as f64 + 0.3);
            let engine = PieceWhat::Vehicle(Vehicle { what: VehicleWhat::PitEngine, decade: decade(year - 15), load: Load::Empty });
            if along < run / 2.0 - 4.0 { Item::new(engine, if turned { self.yard.frame.spot(u, v + along) } else { self.yard.frame.spot(u + along, v) }, angle, of).turn(turn_of(luck(self.site.key, "the works' own engine"))).level(level).put(self.b); }
        }
        let end = if turned { self.yard.frame.spot(u, o.v1 - 1.0) } else { self.yard.frame.spot(o.u1 - 1.0, v) };
        Item::new(PieceWhat::Way(WayPart::BufferStop), end, angle + maths::PI, of).level(level).put(self.b);
    }

    fn office(&mut self, hands: f64, wings: &[Wing], id: SiteId) {
        let year = wings.iter().filter(|w| w.rising.is_none()).map(|w| w.year).max().unwrap_or(self.year());
        let state = wings.first().map_or(State::InUse, |w| w.state);
        let wide = (5.0 + hands.sqrt() * 0.45).clamp(6.0, 26.0).min(self.whole.wide() * 0.25 / LARGE).max(4.0);
        let deep = (wide * 0.6).clamp(3.5, 10.0);
        let tall = if hands > 500.0 { 9.6 } else { 6.4 };
        let luck = luck(self.site.key, "the office");
        let wall = self.wall_of(PlantWhat::Office, year, luck);
        if let Some(o) = self.yard.take(wide * LARGE, deep * LARGE, [-self.whole.wide() * 0.22, self.whole.v0 + deep * LARGE / 2.0 + 3.0], 1.2) {
            self.piece(PieceWhat::Plant(PlantPart { what: PlantWhat::Office, decade: decade(year), wide: dm(wide, 1.0), deep: dm(deep, 0.5), tall: dm(tall, 0.1), wall, state }), o, false, Thing::Site(id), turn_of(luck), 1.0);
        }
        if hands > 80.0 {
            if let Some(o) = self.yard.take(11.0, 9.0, [12.0, self.whole.v0 + 7.0], 0.5) {
                self.piece(PieceWhat::Plant(PlantPart { what: PlantWhat::Gatehouse, decade: decade(year), wide: 44, deep: 36, tall: 30, wall, state }), o, false, Thing::Site(id), turn_of(luck), 1.0);
            }
        }
    }

    /// Heaps as large as the stocks: what the works takes near its beginning, what it makes
    /// near its end.
    fn stocks(&mut self, lines: &[&WorksLine], id: SiteId) {
        let all = &self.here.sight.facts;
        for w in lines {
            let takes: Vec<GoodId> = w.makes.iter().filter_map(|m| all.recipes.get(m.recipe)).flat_map(|r| r.takes.iter().map(|t| t.0).chain(r.fuels.iter().copied())).collect();
            let much = |g: &Good, n: f32| seen::steps(n as f64) * g.bulk_m3.max(g.weight_t * 0.5);
            let mut piles: Vec<(f64, Ink, bool, u64)> = w.heap.iter().filter(|h| all.goods.get(h.0).is_none_or(|g| inks::stacked(g, self.year()).is_none())).filter_map(|(g, n)| { let good = all.goods.get(*g)?; Some((seen::steps(*n as f64) * good.bulk_m3.max(good.weight_t * 0.5), inks::heap(good)?, takes.contains(g), good.key.0)) }).filter(|p| p.0 > 2.0).collect();
            piles.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.3.cmp(&b.3)));
            for (m3, ink, comes, key) in piles.into_iter().take(if self.b.detail == Detail::Far { 2 } else { 7 }) {
                self.pile(m3, ink, comes, luck(self.site.key, "a heap").who(Key(key)), id);
            }
            // What is not poured out is stacked, each as such things are.
            let mut stacks: Vec<(f64, Ink, bool, u64)> = w.heap.iter().filter_map(|(g, n)| { let good = all.goods.get(*g)?; Some((much(good, *n), inks::stacked(good, self.year())?, takes.contains(g), good.key.0)) }).filter(|p| p.0 > 2.0).collect();
            stacks.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.3.cmp(&b.3)));
            for (m3, ink, comes, key) in stacks.into_iter().take(if self.b.detail == Detail::Far { 1 } else { 6 }) {
                self.stack(m3, ink, comes, luck(self.site.key, "goods in the open").who(Key(key)), id);
            }
        }
    }

    fn pile(&mut self, m3: f64, ink: Ink, comes: bool, luck: Chance, id: SiteId) {
        // A cone half as high as its foot is wide from the middle.
        let wide = |m3: f64| 2.0 * (6.0 * m3 / maths::PI).cbrt();
        const WIDEST: f64 = 15.0;
        let count = (m3 / (maths::PI * (WIDEST / 2.0).powi(3) / 6.0)).ceil().clamp(1.0, 6.0);
        let mut each = wide(m3 / count).min(WIDEST);
        let u = if comes { self.whole.u0 + self.whole.wide() * 0.08 } else { self.whole.u1 - self.whole.wide() * 0.1 };
        for i in 0..count as usize {
            let v = self.whole.v0 + self.whole.deep() * luck.nth(i as i64).between(0.3, 0.75);
            let block = loop {
                if let Some(o) = self.yard.take(each * LARGE, each * LARGE, [u, v], 0.6) { break Some(o); }
                each *= 0.7;
                if each < 1.2 { break None; }
            };
            let Some(o) = block else { return };
            self.piece(PieceWhat::Heap { ink, wide: dm(each, 1.0) }, o, false, Thing::Site(id), turn_of(luck.nth(i as i64)), 1.0);
        }
    }

    /// Boards, bales, barrels, ingots: in rows about as high as a man reaches, under the open sky.
    fn stack(&mut self, m3: f64, ink: Ink, comes: bool, luck: Chance, id: SiteId) {
        let tall = if matches!(ink, Ink::Paint1 | Ink::Paint2) { 1.8 } else { 2.2 };
        // Half of the ground between them is air and a way through.
        let whole = m3 / (tall * 0.5);
        const LARGEST_M2: f64 = 40.0;
        let count = (whole / LARGEST_M2).ceil().clamp(1.0, 5.0);
        let each = (whole / count).min(LARGEST_M2).max(4.0);
        let (mut wide, mut deep) = ((each * 1.7).sqrt(), (each / 1.7).sqrt());
        let u = if comes { self.whole.u0 + self.whole.wide() * 0.14 } else { self.whole.u1 - self.whole.wide() * 0.16 };
        for i in 0..count as usize {
            let v = self.whole.v0 + self.whole.deep() * luck.nth(i as i64).between(0.25, 0.8);
            let found = loop {
                if let Some(o) = self.yard.take_either(wide * LARGE, deep * LARGE, [u, v], 0.8) { break Some(o); }
                (wide, deep) = (wide * 0.75, deep * 0.75);
                if deep < 1.3 { break None; }
            };
            let Some((o, turned)) = found else { return };
            let part = PlantPart { what: PlantWhat::Stacks, decade: decade(self.year()), wide: dm(wide, 0.5), deep: dm(deep, 0.5), tall: dm(tall, 0.1), wall: ink, state: State::InUse };
            self.piece(PieceWhat::Plant(part), o, turned, Thing::Site(id), turn_of(luck.nth(i as i64)), 1.0);
        }
    }

    /// Carts, lorries or boats that are being loaded.
    fn sending(&mut self, lines: &[&WorksLine], id: SiteId) {
        let sight = self.here.sight;
        let all = &sight.facts;
        let year = self.year();
        for w in lines {
            let Some(first) = w.makes.iter().max_by(|a, b| a.a_month.total_cmp(&b.a_month)) else { continue };
            let Some(recipe) = all.recipes.get(first.recipe) else { continue };
            let good = &all.goods[recipe.main()];
            let tonnes = seen::steps(first.a_month.to_f64().0) * good.weight_t;
            let load = inks::load(all, recipe.main(), year);
            let (what, carries) = match first.sent {
                // What a works sends in small lots goes out by the van.
                SentBy::Lorry if tonnes < 60.0 && matches!(load, Load::Crates | Load::Sacks) => (VehicleWhat::Van, 1.0),
                SentBy::Lorry => (VehicleWhat::Lorry, if year < 1955 { 4.0 } else { 14.0 }),
                SentBy::Cart => (if year < 1790 { VehicleWhat::Cart } else { VehicleWhat::Wagon }, if year < 1790 { 0.5 } else { 2.0 }),
                SentBy::Boat | SentBy::Rail | SentBy::Pipe => continue,
            };
            // Each stands there for about two hours of a working day.
            let there = (tonnes / 26.0 / carries / 5.0).ceil().clamp(1.0, 7.0) as usize;
            let vehicle = PieceWhat::Vehicle(Vehicle { what, decade: decade(year - 4), load });
            let [wide, long] = takes(self.b, &vehicle);
            // Backed against the last roof that the goods pass under.
            let front = self.stood.iter().rev().find(|s| matches!(s.what, PlantWhat::Shed | PlantWhat::Mill | PlantWhat::PaleFactory | PlantWhat::Hall | PlantWhat::CleanHall | PlantWhat::Workshop | PlantWhat::SawRoof) && !s.turned).map(|s| s.block);
            let near = front.map_or([self.whole.u1 * 0.5, self.whole.v0 + long], |o| [(o.u0 + o.u1) / 2.0, o.v0 - long / 2.0 - 1.0]);
            for i in 0..there {
                let Some(o) = self.yard.take(wide, long, near, 0.7) else { break };
                self.piece(vehicle.clone(), o, false, Thing::Site(id), turn_of(luck(self.site.key, "a cart in the yard").nth(i as i64)), 1.0);
            }
        }
    }

    /// The crane on the bank, and the boat under it.
    fn wharf(&mut self, id: SiteId) {
        if barge(self.here, id).is_none() { return; }
        let Some(near) = self.water_side() else { return };
        let year = self.year();
        let of = Thing::Site(id);
        if let Some(o) = self.yard.take(12.0, 8.0, near, 0.0) {
            // The great crane for steel boxes belongs to a port and to no works.
            self.piece(PieceWhat::Way(WayPart::HarbourCrane { decade: decade((year - 10).min(1960)) }), o, false, of, 0, 1.0);
        }
        // Her sails are furled, as they are drawn in the second half of the turns.
        let Some(her) = berthed(self.b, self.here, id) else { return };
        let level = afloat(self.b, her.at).unwrap_or(0.0);
        Item::new(her.boat.clone(), her.at, her.along, of).turn(4 + turn_of(luck(self.site.key, "the boat at the wharf")) % 4).level(level).put(self.b);
    }

    /// Those who come to work by car leave it by the gate.
    fn cars(&mut self, hands: f64, id: SiteId) {
        let share = self.site.town.and_then(|t| self.here.face(t)).map_or(0.0, |f| f.cars as f64);
        let many = (hands * share * 0.8 / LARGE).round() as usize;
        if many == 0 { return; }
        let across = (many as f64 / 2.0).ceil().min(self.whole.wide() * 0.4 / 6.0).max(1.0) * 6.0;
        let near = [-self.whole.wide() * 0.2, self.whole.v0 + 20.0];
        let block = self.yard.take(across, 34.0, near, 0.5).or_else(|| self.yard.take(across.min(30.0), 13.0, near, 0.5));
        let Some(o) = block else { return };
        let (frame, level, key) = (self.yard.frame, self.level(), self.site.key);
        public::cars_in(self.b, self.here, frame, o, 0.8, level, key, Thing::Site(id), many);
    }

    /// One wall round everything, with one gate in it.
    fn wall(&mut self, wings: &[Wing], id: SiteId, gate_m: f64, runs: bool) {
        if self.b.detail == Detail::Far { return; }
        let of = Thing::Site(id);
        let first = wings.first().map_or(self.year(), |w| w.year);
        let ink = if first >= 1950 { Ink::Concrete } else { self.old_wall };
        let state = if runs { State::InUse } else { State::Cold };
        let part = |what, wide: f64, tall: f64| PieceWhat::Plant(PlantPart { what, decade: decade(first), wide: dm(wide / LARGE, 0.1), deep: 3, tall: dm(tall, 0.1), wall: ink, state });
        let level = self.level();
        let r = self.site.edge.0.clone();
        let gate = self.site.gate;
        // The side with the gate is the one whose line passes nearest to it.
        let nearest = (0..r.len()).min_by(|a, b| {
            let far = |i: usize| super::around::off_stretch(r[i], r[(i + 1) % r.len()], gate);
            far(*a).total_cmp(&far(*b))
        });
        const LONGEST_M: f64 = 30.0;
        // Its foot stands on the works' own ground.
        const INSIDE_M: f64 = 0.7;
        for i in 0..r.len() {
            let (a, c) = (r[i], r[(i + 1) % r.len()]);
            let (long, angle) = (a.far(c), toward(a, c));
            if long < 2.0 { continue; }
            let f = Frame::new(a, angle);
            let runs = if Some(i) == nearest {
                let m = f.uv(gate)[0].clamp(gate_m / 2.0, (long - gate_m / 2.0).max(gate_m / 2.0));
                let g = f.spot(m, INSIDE_M);
                Item::new(part(PlantWhat::Gate, gate_m, 2.8), g, angle - QUARTER, of).level(level).put(self.b);
                vec![(0.0, m - gate_m / 2.0), (m + gate_m / 2.0, long)]
            } else {
                vec![(0.0, long)]
            };
            for (from, to) in runs {
                if to - from < 1.0 { continue; }
                let n = ((to - from) / LONGEST_M).ceil().max(1.0);
                let each = (to - from) / n;
                for k in 0..n as usize {
                    Item::new(part(PlantWhat::Wall, each, 2.0), f.spot(from + each * (k as f64 + 0.5), INSIDE_M), angle - QUARTER, of).level(level).put(self.b);
                }
            }
        }
    }
}
