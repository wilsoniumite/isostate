//! What everybody in `things` asks of a sight again and again, worked out once for each.
//!
//! [`Index`] belongs to a sight and is shared by all patches made from it. [`Here`] belongs
//! to one patch while it is being made, and remembers what was found for the streets and
//! towns in it.

use super::course::Course;
use super::{houses, inks, places, seen};
use crate::GroundInk;
use crate::ground::near::{Box4, Near};
use base::geo::Bounds;
use base::*;
use board::{Board, ProjectLine, ProjectState, ProjectWhat, WorksState};
use facts::{BuildKind, Medium, Travels};
use kit::{Detail, Ink, Kit, Piece};
use land::SiteUse;
use record::Sight;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex, OnceLock, Weak};

/// A part of a plant: what it is, the year it was built and how large it is.
type Part = (BuildId, i16, f32);

#[derive(Default)]
pub(super) struct Index {
    /// By the yard whose gate is theirs, which is the only one that the board names.
    pub works_on: BTreeMap<SiteId, Vec<WorksId>>,
    /// The yards that a works has elsewhere because there was no more room round its first, each with the part that was built there.
    pub beside: BTreeMap<SiteId, (WorksId, Part)>,
    /// What is left for the first yard of those works.
    at_first: BTreeMap<WorksId, Vec<Part>>,
    /// Who digs for a town and has no yard for it: the hands at its pits out in the country, by what they bring up.
    pub diggers: BTreeMap<(TownId, GoodId), f64>,
    /// What is not done yet: on a site, along a street, as a way. On a site also from the day on which it is staked, and what was given up half built, for as
    /// long as its walls stand there. How far it is and whether anybody builds there says [`Here::rise`].
    pub rising_on: BTreeMap<SiteId, Vec<ProjectId>>,
    /// Along a street with how many houses. Rows that were given up stand there as far as they had come, until
    /// somebody goes on from their walls or the frost has them.
    pub rising_in: BTreeMap<StreetId, Vec<(ProjectId, u32)>>,
    /// But for those that are bettered where they lie.
    pub rising_ways: Vec<(ProjectId, Bounds)>,
    /// Rows of houses that are done, by the street for which they were ordered.
    pub built_in: BTreeMap<StreetId, Vec<ProjectId>>,
    /// Which build stands on a site, how much of it and since when, where nobody but its
    /// builders ever said so.
    pub built_on: BTreeMap<SiteId, (BuildId, f32, i32)>,
    pub streets_of: BTreeMap<TownId, Vec<StreetId>>,
    pub reaches: Vec<(ReachId, Bounds)>,
    /// The same, to be found by where they are.
    reaches_near: Option<Near>,
    /// Mines, pits and works whose ground was given back.
    pub left: Vec<(SiteId, Bounds)>,
    /// Railways and canals that were given up, and nothing took their place.
    pub closed: Vec<(Day, LinkId)>,
    /// Shops that every town counts among its small works.
    shops_of: BTreeMap<TownId, u32>,
    junctions: OnceLock<super::junctions::Junctions>,
    carried: OnceLock<BTreeMap<LinkId, [[f32; 12]; 2]>>,
    /// Streets that lie together, and where to find them.
    places: OnceLock<(Vec<(Vec<StreetId>, Bounds)>, Option<Near>)>,
    /// Ways as they are drawn ([`Course::of`]), those that somebody has asked about.
    courses: Mutex<BTreeMap<(LinkId, bool), Option<Arc<Course>>>>,
    /// How tall a piece is made, from its foot.
    talls: Mutex<BTreeMap<Piece, f32>>,
    /// Towns that somebody has asked about.
    faces: Mutex<BTreeMap<TownId, Option<Arc<Face>>>>,
    /// Boats at the wharves of works, as far as somebody has asked (`works::berthed`).
    pub berths: Mutex<BTreeMap<SiteId, Option<Arc<super::works::Berth>>>>,
    /// Streets that have a main under them. It stays there, though in some months the pumps bring less than is wanted.
    pub watered: BTreeSet<StreetId>,
}

/// The index of the last few sights. A sight never changes, and the board is held here by a
/// thread too thin to keep it alive, but thick enough that no other can take its place.
static KEPT: Mutex<Vec<(Weak<Board>, Arc<OnceLock<Arc<Index>>>)>> = Mutex::new(Vec::new());

fn box_of(b: &Bounds) -> Box4 {
    let ((w, s), (e, n)) = (b.lo.m(), b.hi.m());
    [w, s, e, n]
}

impl Index {
    /// Several threads ask for the same sight at the same moment. One of them makes it, and the others wait for that.
    pub fn of(sight: &Sight) -> Arc<Index> {
        let mine = Arc::as_ptr(&sight.board);
        let Ok(mut kept) = KEPT.lock() else { return Arc::new(Index::made(sight)) };
        kept.retain(|k| k.0.strong_count() > 0);
        let slot = match kept.iter().find(|k| k.0.as_ptr() == mine) {
            Some(k) => k.1.clone(),
            None => {
                let new = Arc::new(OnceLock::new());
                if kept.len() >= 4 { kept.remove(0); }
                kept.push((Arc::downgrade(&sight.board), new.clone()));
                new
            }
        };
        drop(kept);
        slot.get_or_init(|| Arc::new(Index::made(sight))).clone()
    }

    fn made(sight: &Sight) -> Index {
        let (land, board) = (&sight.land, &sight.board);
        let mut ix = Index::default();
        for (id, w) in board.works.iter() {
            if w.state == WorksState::Gone { continue; }
            match w.site {
                Some(site) => ix.works_on.entry(site).or_default().push(id),
                None => if w.plant.and_then(|b| sight.facts.builds.get(b)).is_some_and(|b| b.kind == BuildKind::Shop) { *ix.shops_of.entry(w.town).or_default() += w.how_many; },
            }
            let dug = w.makes.iter().filter_map(|m| sight.facts.recipes.get(m.recipe)).find(|r| r.digs.is_some());
            if w.site.is_none() && let Some(r) = dug { *ix.diggers.entry((w.town, r.main())).or_default() += super::mines::digging(w); }
        }
        for (id, p) in board.projects.iter() {
            let alive = matches!(p.state, ProjectState::Rising | ProjectState::Stopped);
            if alive {
                match &p.what {
                    ProjectWhat::Homes { street: Some(s), count, .. } => ix.rising_in.entry(*s).or_default().push((id, *count)),
                    ProjectWhat::Way { line, .. } if !line.in_place => ix.rising_ways.push((id, line.line.bounds())),
                    _ => {}
                }
                if let Some(site) = p.site { ix.rising_on.entry(site).or_default().push(id); }
            } else if let (ProjectState::Finished, ProjectWhat::Homes { street: Some(s), .. }) = (p.state, &p.what) {
                ix.built_in.entry(*s).or_default().push(id);
            } else if let (ProjectState::Finished, Some(site)) = (p.state, p.site) {
                if let ProjectWhat::Plant { build, size, .. } | ProjectWhat::Public { build, size } = &p.what {
                    ix.built_on.insert(site, (*build, *size, p.ready.year()));
                }
            }
        }
        ix.watered = board.nets.iter().filter(|n| sight.facts.builds.get(n.build).is_some_and(|b| b.name == "water_main_metre")).flat_map(|n| n.streets.iter().copied()).collect();
        for w in &board.half_built { ix.rising_in.entry(w.street).or_default().push((w.project, w.count)); }
        for (id, s) in land.streets.iter() {
            if s.gone.is_none_or(|g| g > sight.day) && s.laid <= sight.day { ix.streets_of.entry(s.town).or_default().push(id); }
        }
        ix.reaches = land.reaches.iter().map(|(id, r)| (id, r.line.bounds())).collect();
        if let Some(whole) = ix.reaches.iter().map(|r| r.1).reduce(|a, b| Bounds { lo: Spot::new(a.lo.x.min(b.lo.x), a.lo.y.min(b.lo.y)), hi: Spot::new(a.hi.x.max(b.hi.x), a.hi.y.max(b.hi.y)) }) {
            let mut near = Near::over(box_of(&whole), 1000.0);
            for (i, (_, around)) in ix.reaches.iter().enumerate() { near.put(box_of(around), i as u32); }
            ix.reaches_near = Some(near);
        }
        let scar = (super::given::SCAR_YEARS.value * 365.0) as i32;
        for (id, s) in land.sites.iter() {
            let seen = matches!(s.what, SiteUse::Pit | SiteUse::Mine | SiteUse::Works | SiteUse::Tip);
            if seen && s.gone.is_some_and(|g| g <= sight.day && sight.day - g < scar) { ix.left.push((id, s.edge.bounds())); }
            if s.gone.is_none_or(|g| g > sight.day) && let Party::Works(w) = s.holder && let Some((build, size, year)) = ix.built_on.get(&id)
                && let Some(l) = board.works.get(w).filter(|l| l.state != WorksState::Gone && l.site.is_some_and(|first| first != id))
            {
                // A plant that has been pulled down is not on its list any more. Small pits are one part together, of the year of the first, and some of them may be
                // gone: as many yards are dug as there are pits, and one of them is that with the gate.
                let parts = ix.at_first.entry(w).or_insert_with(|| l.parts.clone());
                let one = if l.how_many > 1 { l.size / l.how_many as f32 } else { 0.0 };
                let off = |p: &Part| (p.1 as i32 - year).abs();
                if let Some(p) = parts.iter_mut().filter(|p| p.0 == *build && p.2 > 1.5 * one && (off(p) <= 1 || l.how_many > 1)).min_by_key(|p| off(p)) {
                    let here = size.min(p.2 - one);
                    p.2 -= here;
                    ix.beside.insert(id, (w, (p.0, p.1, here)));
                }
            }
            // Staked ground is held by the work until that is done. The board names one site of each, and a railway has a station and a yard at both of its ends.
            if s.gone.is_none_or(|g| g > sight.day) && !matches!(s.what, SiteUse::Way(_)) && let Party::Project(p) = s.holder && board.projects.get(p).is_some_and(|p| !p.is_over()) {
                let on = ix.rising_on.entry(id).or_default();
                if !on.contains(&p) { on.push(p); }
            }
        }
        // Walls that somebody left, where nobody has gone on from them.
        let left = board.projects.iter().filter(|(_, p)| p.state == ProjectState::GivenUp && p.has_walls()).filter_map(|(id, p)| Some((p.site?, id)));
        let left: BTreeMap<SiteId, ProjectId> = left.filter(|(s, _)| land.sites.get(*s).is_some_and(|s| s.gone.is_none_or(|g| g > sight.day)) && !ix.rising_on.contains_key(s) && !ix.built_on.contains_key(s) && !ix.works_on.contains_key(s)).collect();
        ix.rising_on.extend(left.into_iter().map(|(s, p)| (s, vec![p])));
        for (id, l) in sight.ways.links.iter() {
            let Some(closed) = l.closed.filter(|c| *c <= sight.day && sight.day - *c < scar && l.became.is_none()) else { continue };
            if sight.facts.way_kinds.get(l.kind).is_some_and(|k| matches!(k.medium, Medium::Rail | Medium::Canal) && k.wide_m > 5.0) { ix.closed.push((closed, id)); }
        }
        ix
    }

    /// What of a works stands on its first yard.
    pub fn at_first<'a>(&'a self, board: &'a Board, id: WorksId) -> impl Iterator<Item = &'a Part> { self.at_first.get(&id).unwrap_or(&board.works[id].parts).iter().filter(|p| p.2 > 0.0) }

    /// The largest part on the first yard of a works that has others elsewhere.
    pub fn largest_at_first(&self, id: WorksId) -> Option<&Part> { self.at_first.get(&id)?.iter().filter(|p| p.2 > 0.0).max_by(|a, b| a.2.total_cmp(&b.2)) }

    /// The parts of all plants that stand on a yard.
    pub fn parts_on<'a>(&'a self, board: &'a Board, id: SiteId) -> impl Iterator<Item = &'a Part> {
        self.works_on.get(&id).into_iter().flatten().flat_map(|w| self.at_first(board, *w)).chain(self.beside.get(&id).map(|b| &b.1))
    }

    /// A way as it is drawn. It is laid out once for all patches that it runs through, and for whatever goes on it.
    pub fn course(&self, id: LinkId, near: bool, made: impl FnOnce() -> Option<Course>) -> Option<Arc<Course>> {
        if let Ok(all) = self.courses.lock() && let Some(c) = all.get(&(id, near)) { return c.clone(); }
        let new = made().map(Arc::new);
        if let Ok(mut all) = self.courses.lock() { all.insert((id, near), new.clone()); }
        new
    }

    pub fn tall(&self, kit: &dyn Kit, piece: &Piece) -> f32 {
        if let Ok(all) = self.talls.lock() && let Some(t) = all.get(piece) { return *t; }
        let tall = kit.make(piece, Detail::Far).points.iter().map(|p| p[1]).fold(0.0, f32::max);
        if let Ok(mut all) = self.talls.lock() { all.insert(piece.clone(), tall); }
        tall
    }

    /// Where motorways end, meet and are crossed.
    pub fn junctions(&self, here: &Here) -> &super::junctions::Junctions { self.junctions.get_or_init(|| super::junctions::Junctions::find(here)) }

    /// The rivers whose box may touch another.
    pub fn reaches_in(&self, around: &Bounds) -> Vec<(ReachId, Bounds)> {
        self.reaches_near.as_ref().map_or(Vec::new(), |n| n.meeting(box_of(around)).into_iter().map(|i| self.reaches[i as usize]).filter(|r| r.1.meets(around)).collect())
    }

    /// Which share of what passes on a link is which kind of load, there and back, from where
    /// every good goes and the way it takes.
    pub fn carried(&self, sight: &Sight, link: LinkId) -> Option<&[[f32; 12]; 2]> {
        self.carried
            .get_or_init(|| {
                let mut all: BTreeMap<LinkId, [[f32; 12]; 2]> = BTreeMap::new();
                let year = sight.day.year();
                for f in &sight.board.flows {
                    let Some(good) = sight.facts.goods.get(f.good) else { continue };
                    let Some(route) = sight.board.load_goes(f.from, f.to) else { continue };
                    let kind = inks::load(&sight.facts, f.good, year) as usize;
                    let tonnes = (f.a_month.to_f64().0 * good.weight_t.max(1e-6)) as f32;
                    for (link, forth) in &route.links { all.entry(*link).or_default()[if *forth { 0 } else { 1 }][kind] += tonnes; }
                }
                for way in all.values_mut().flatten() {
                    let sum: f32 = way.iter().sum();
                    for t in way.iter_mut() { *t = if sum > 0.0 { seen::share(*t / sum) } else { 0.0 }; }
                }
                all
            })
            .get(&link)
    }
}

/// What a town gives to every street and works in it.
pub(super) struct Face {
    pub middle: Spot,
    pub luck: Chance,
    /// In the town and on its land, for its market serves both.
    pub people: u32,
    /// Shops along each street, the nearest to the market first.
    pub shops: BTreeMap<StreetId, u32>,
    /// Cars to a head, and what people have of their own that goes behind horses.
    pub cars: f32,
    pub coaches: f32,
    /// What its streets are laid with: the same as the best road that comes to it.
    pub paving: GroundInk,
    pub lamp: Option<u8>,
    /// A council has laid water on: what runs in the market place stays there, though in a month the pumps bring less than is wanted.
    pub runs: bool,
    /// Roofs are split from slate here and not fired from clay.
    pub slates: bool,
    /// What a works of an age before steel is built of, as its houses are.
    pub wall: Ink,
}

pub(super) struct Here<'a> {
    pub sight: &'a Sight,
    pub ix: Arc<Index>,
    /// The year as this patch knows it.
    pub year: i32,
}

/// How far something has come that is not done, and whether it stands in a scaffold: it does not where the ground is only staked, nor where the work was given up.
#[derive(Clone, Copy)]
pub(super) struct Rise { pub done: f32, pub scaffold: bool }

impl Rise {
    pub fn of(p: &ProjectLine) -> Rise { Rise { done: seen::done(p.share_done), scaffold: matches!(p.state, ProjectState::Rising | ProjectState::Stopped) } }
    /// Nothing of it stands, and nobody is at it.
    pub fn is_paper(&self) -> bool { self.done <= 0.0 && !self.scaffold }
}

impl<'a> Here<'a> {
    /// None where all that belongs on a site stands.
    pub fn rise(&self, id: SiteId) -> Option<Rise> { self.ix.rising_on.get(&id)?.first().map(|p| Rise::of(&self.sight.board.projects[*p])) }

    /// What a site is drawn as. A works that is a dam lies across its valley like any other, whoever has it. What is put beside a works that stands makes it nothing else.
    pub fn looks(&self, id: SiteId) -> SiteUse {
        let all = &self.sight.facts;
        let what = self.sight.land.sites[id].what;
        if what != SiteUse::Works { return what; }
        let mut works = self.ix.works_on.get(&id).into_iter().flatten().filter_map(|w| self.sight.board.works[*w].plant).peekable();
        let is_dam = |b: BuildId| all.builds[b].kind == BuildKind::Water;
        let mut rising = self.ix.rising_on.get(&id).into_iter().flatten().filter_map(|p| match &self.sight.board.projects[*p].what { ProjectWhat::Plant { build, .. } => Some(*build), _ => None });
        if if works.peek().is_some() { works.any(is_dam) } else { rising.any(is_dam) } { SiteUse::Reservoir } else { what }
    }

    pub fn of(sight: &'a Sight, bounds: &Bounds) -> Here<'a> { Here { sight, ix: Index::of(sight), year: seen::year(bounds, sight.day) } }

    /// The places whose streets come near a box, each with the box round it.
    pub fn places_in(&self, around: &Bounds) -> Vec<(Vec<StreetId>, Bounds)> {
        let (list, near) = self.ix.places.get_or_init(|| {
            let list = places::together(&self.sight.land, self.sight.day);
            let whole = list.iter().map(|p| p.1).reduce(|a, b| Bounds { lo: Spot::new(a.lo.x.min(b.lo.x), a.lo.y.min(b.lo.y)), hi: Spot::new(a.hi.x.max(b.hi.x), a.hi.y.max(b.hi.y)) });
            let near = whole.map(|w| {
                let mut near = Near::over(box_of(&w), 2000.0);
                for (i, p) in list.iter().enumerate() { near.put(box_of(&p.1), i as u32); }
                near
            });
            (list, near)
        });
        let Some(near) = near else { return Vec::new() };
        near.meeting(box_of(around)).into_iter().map(|i| &list[i as usize]).filter(|p| p.1.meets(around)).cloned().collect()
    }

    pub fn face(&self, id: TownId) -> Option<Arc<Face>> {
        if let Ok(faces) = self.ix.faces.lock() {
            if let Some(f) = faces.get(&id) { return f.clone(); }
        }
        let face = self.make_face(id).map(Arc::new);
        if let Ok(mut faces) = self.ix.faces.lock() { faces.insert(id, face.clone()); }
        face
    }

    fn make_face(&self, id: TownId) -> Option<Face> {
        let (sight, all) = (self.sight, &*self.sight.facts);
        let board = &sight.board;
        let t = board.towns.get(id)?;
        let empty = Vec::new();
        let mut streets: Vec<StreetId> = self.ix.streets_of.get(&id).unwrap_or(&empty).clone();
        let near = |s: &StreetId| sight.land.streets[*s].line.0.iter().map(|p| p.far(t.middle)).fold(f64::INFINITY, f64::min);
        streets.sort_by(|a, b| near(a).total_cmp(&near(b)).then(a.cmp(b)));

        // As many shops as the town holds, from the market place outward.
        let mut left = seen::steps(self.ix.shops_of.get(&id).copied().unwrap_or(0) as f64) as u32;
        let mut shops = BTreeMap::new();
        for s in &streets {
            if left == 0 { break; }
            let fits: u32 = sight.land.streets[*s].houses.iter().filter(|h| houses::may_have_shop(all, h.build)).map(|h| h.count).sum();
            let n = left.min(fits);
            if n > 0 { shops.insert(*s, n); }
            left -= n;
        }

        // Whoever lives on the land buys in the town as well.
        let people = seen::steps((t.people + t.country) as f64);
        // Cars, and coaches: they want no car park, tar and petrol.
        let [cars, coaches] = board.living.get(id).map_or([0.0; 2], |l| l.about.owns).map(|n| seen::steps(n as f64).min(0.7) as f32);

        let mut paving = GroundInk::Dirt;
        if let Some(node) = sight.ways.nodes.get(t.node) {
            for l in &node.links {
                let l = &sight.ways.links[*l];
                if l.closed.is_some_and(|c| c <= sight.day) { continue; }
                let Some(k) = all.way_kinds.get(l.kind).filter(|k| k.medium == Medium::Road) else { continue };
                let ink = inks::surface(all, k);
                if inks::worth(ink) > inks::worth(paving) { paving = ink; }
            }
        }

        let council = board.councils.get(id);
        let lamp = council.and_then(|c| c.lamps).and_then(|g| all.goods.get(g)).map(|g| {
            // What is burnt in them: gas and current themselves, or a bulb that takes current.
            let by = |t: Travels| g.travels == t || g.uses.iter().any(|u| all.goods[u.0].travels == t);
            if by(Travels::Wire) { if g.common.is_some_and(|y| y >= 1990) { 3 } else { 2 } } else if by(Travels::Pipe) { 1 } else { 0 }
        });

        // Split from slate where a bed of it comes to the surface within a day's cart of the town, and fired
        // from clay elsewhere. The ground says so and not what tiles cost today: in one dear week every
        // roof of a town turned from red to blue.
        const CARTED_M: f64 = 20_000.0;
        let split: Vec<GoodId> = all.good("roof_tiles").map_or(Vec::new(), |tiles| all.recipes.iter().filter(|(_, r)| r.makes.iter().any(|m| m.0 == tiles)).flat_map(|(_, r)| r.takes.iter().map(|x| x.0)).filter(|g| all.goods[*g].family == "ore").collect());
        let slates = sight.land.beds.iter().any(|(_, l)| l.bed.shows && split.contains(&all.ores[l.bed.ore].good) && l.edge.middle().far(t.middle) < CARTED_M);

        // The commonest wall among its older houses.
        let mut walls: BTreeMap<Option<MaterialId>, u32> = BTreeMap::new();
        for s in streets.iter().take(40) {
            for h in &sight.land.streets[*s].houses { *walls.entry(h.material).or_default() += h.count; }
        }
        let material = walls.into_iter().max_by_key(|w| w.1).and_then(|w| w.0);
        let luck = Chance::new(0x100c).who(t.key);
        let under = sight.land.under(t.middle).map_or(RockId(0), |u| u.rock);
        let wall = match inks::wall(all, material, under, 1840, luck, luck) {
            // No works is built of daub.
            Ink::Limewash | Ink::Plaster | Ink::DarkTimber | Ink::Timber => Ink::RedBrick,
            other => other,
        };
        Some(Face { middle: t.middle, luck, people: people as u32, shops, cars, coaches, paving, lamp, runs: council.is_some_and(|c| c.public.iter().any(|p| all.builds[p.0].name == "water_works")), slates, wall })
    }
}
