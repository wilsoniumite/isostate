//! The patches of the stage on the card: made ready on other threads, put down a few at a
//! time, and their memory given back as soon as they go.
//!
//! When a patch is made anew the old one stays until the new one lies ready. The same holds when four near
//! patches take the place of one far one, or one of the four a quarter of it: the stage says which patch is
//! to be seen in which square of the ground ([`scene::Part`]). So no hole is ever seen.
//!
//! They change places by degrees, in [`PASSES_S`]. Each dot of the picture is looked at in four places, and
//! each of these has a number between 0 and 1 of its own (`passing` in `common.wgsl`). While the new patch
//! has come so far as 0.3, it is seen where the number is below that, and the old one everywhere else. If a
//! third takes the place of the new one before it is all there, that one has the numbers from 0 on, the
//! second those above, the first the rest. So every place always sees one of them whole, ground, trees and
//! houses together, and nothing lies in something else.
//!
//! Where the eye turns to before anything lies there, the largest patches of all are seen, if there are any
//! ([`scene::Stage::under`]): their ground alone, drawn far behind everything else, so that they fill holes and
//! stand in nothing.
//!
//! What goes on upon the land in a week, hands at work, beasts and stooks, lies in patches of its own over those of the land
//! ([`scene::Stage::doings`]), which change places among themselves in the same way.
//!
//! What the fields of a patch wear is a list of its own on the card, for the last week and for the next. When the whole land turns to
//! another week ([`crate::season`]) only these lists are written anew ([`Patches::wear`]).
//!
//! A patch of which all is there is drawn as it is, and that is nearly every one. Of the others the card
//! is told for each eighth of their side, across and down, which numbers they have there.

use crate::card::Card;
use crate::eye::View;
use crate::inks;
use crate::making::{Going, Group, Pool, Ready, Tall, chance_at, make_ready};
use crate::pieces::{ALL, BARE, LEAFY, Long, PETALS, Pieces, THING_BYTES};
use crate::season::Dress;
use board::Thing as Of;
use bytemuck::{Pod, Zeroable};
use glam::Vec3;
use kit::{Ink, Piece};
use scene::season::{AWAKE, DUST, LEAVES, TURNED};
use scene::{LARGER, Part, Patch, Stage, Worn};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};

/// More patches than are ever in view. One more slot is for the face of a cut.
pub(crate) const SLOTS: u32 = 4096;
/// Room for everything that moves, written anew for each picture.
pub(crate) const MOVING: u32 = 24_576;
/// No picture has to carry more new things to the card than this where sixty are painted in a second, and up to
/// twice as much where they are fewer: the land is there as soon.
const BYTES_A_PICTURE: usize = 20 << 20;
/// A picture by command does wait, but not for ever.
pub(crate) const PATIENCE: Duration = Duration::from_secs(60);
/// Seconds in which patches change places: long enough that nothing leaps, and so short that nobody waits.
const PASSES_S: f64 = 0.25;
/// And no more of it between one picture and the next.
const A_STEP_S: f64 = 0.036;
/// Something that has been there for as long as anybody remembers.
const LONG_AGO: f64 = f64::NEG_INFINITY;
/// Squares along a side of a patch, each of which can be seen or not, or be on its way.
pub(crate) const CELLS: usize = 8;

pub(crate) struct OnCard {
    pub patch: Arc<Patch>,
    pub points: wgpu::Buffer,
    pub corners: wgpu::Buffer,
    /// How many corners are ground; those after them are water.
    pub ground: u32,
    pub all: u32,
    pub slot: u32,
    pub things_at: u32,
    things: u32,
    pub groups: Vec<Group>,
    /// Who each thing belongs to, in the order of the owners, and in which cell it stands.
    owners: Vec<(Of, u32, u8)>,
    pub movers: Vec<Going>,
    pub pools: Vec<Pool>,
    /// What its fields wore and what they come to, and where that lies in the long list.
    was: Arc<Vec<Worn>>,
    wears: Arc<Vec<Worn>>,
    worn_at: u32,
    /// It is no land but what goes on upon it.
    doing: bool,
    /// Nobody has looked yet which parts of its plants are there.
    fresh: bool,
    tall: Tall,
    /// Where it is seen, or was a moment ago. Nowhere as long as it waits for others, to change places with
    /// an old one.
    places: Vec<Place>,
    /// Which of the numbers from 0 to 1 it has in this picture in each of its cells, from there, up to there;
    /// row by row from its north-west corner. None if it is there, all of it.
    pub between: Option<Box<[[f32; 2]; CELLS * CELLS]>>,
    /// Is it on its way in or out anywhere in this picture?
    passing: bool,
}

/// How much of a patch throws its shadow into a wide sheet: what is seen of it, all of it, or nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Throws { AsSeen, Whole, Nothing }

/// A square in which a patch is seen: since when, and since when others have been taking its place.
#[derive(Clone, Copy)]
struct Place { at: Square, came: f64, goes: Option<f64> }

pub(crate) struct Patches {
    pub on_card: Vec<OnCard>,
    pub things: Long,
    /// For each slot where the list of its patch begins, and after that the lists.
    pub worn: Long,
    pub moving_at: u32,
    pub slot_numbers: wgpu::Buffer,
    free_slots: Vec<u32>,
    asked: BTreeSet<usize>,
    ready: Vec<Ready>,
    wanted: BTreeSet<usize>,
    /// Those that are seen wherever nothing else lies.
    under: BTreeSet<usize>,
    /// Which patch is to be seen where, and whether it is land or what goes on upon it.
    next: Vec<(usize, Square, bool)>,
    /// The stage's pieces as they were when they were last looked at.
    rows: Arc<Vec<Piece>>,
    out: Sender<Ready>,
    come: Receiver<Ready>,
    /// Goes up whenever something else is drawn than before.
    pub version: u64,
    /// Seconds for those that change places, and when the last picture was made ready.
    clock: f64,
    last: Instant,
}

fn name_of(patch: &Arc<Patch>) -> usize { Arc::as_ptr(patch) as usize }

impl Patches {
    pub fn new(card: &Card) -> Patches {
        let (out, come) = channel();
        let numbers: Vec<u32> = (0..=SLOTS).collect();
        let mut things = Long::new(card, "things", THING_BYTES, MOVING + (1 << 15), wgpu::BufferUsages::STORAGE);
        let moving_at = things.reserve(card, MOVING).unwrap_or(0);
        let mut worn = Long::new(card, "what fields wear", 4, SLOTS + 1 + (1 << 15), wgpu::BufferUsages::STORAGE);
        // Nothing else has been laid there yet, so it begins at nought.
        worn.reserve(card, SLOTS + 1);
        Patches {
            on_card: Vec::new(),
            things,
            worn,
            moving_at,
            slot_numbers: card.buffer("numbers of patches", bytemuck::cast_slice(&numbers), wgpu::BufferUsages::VERTEX),
            free_slots: (0..SLOTS).rev().collect(),
            asked: BTreeSet::new(),
            ready: Vec::new(),
            wanted: BTreeSet::new(),
            under: BTreeSet::new(),
            next: Vec::new(),
            rows: Arc::new(Vec::new()),
            out,
            come,
            version: 0,
            clock: 0.0,
            last: Instant::now(),
        }
    }

    /// Follows the stage, and first where `view` looks. With `wait` everything lies on the card afterwards,
    /// and nothing is half there.
    pub fn follow(&mut self, card: &Card, pieces: &mut Pieces, stage: &Stage, view: &View, wait: bool) {
        // When a picture takes long, those that change places take so much longer, and do not leap over it.
        let since = self.last.elapsed().as_secs_f64();
        self.clock += since.min(A_STEP_S);
        self.last = Instant::now();
        pieces.with_kit(stage.kit());
        let mut under: BTreeSet<usize> = stage.under().iter().map(name_of).collect();
        // One of the largest stays until what came over it is there, all of it: under what is half there one sees it still.
        if !wait { under.extend(self.on_card.iter().filter(|o| self.under.contains(&name_of(&o.patch)) && is_bare(Square::of(&o.patch), &self.all_there(), &|_| true)).map(|o| name_of(&o.patch))); }
        let wanted: BTreeSet<usize> = stage.patches().iter().chain(stage.doings().iter().map(|d| &d.patch)).map(name_of).chain(under.iter().copied()).collect();
        let next: Vec<(usize, Square, bool)> = stage.parts().iter().map(|p| (p, false)).chain(stage.doings().iter().map(|p| (p, true))).map(|(p, doing)| (name_of(&p.patch), Square::part(p), doing)).collect();
        if next == self.next && under == self.under && self.asked.is_empty() && self.ready.is_empty() && !self.is_passing() { return; }
        if under != self.under { self.version += 1; }
        self.under = under;
        self.next = next;
        self.wanted = wanted;

        self.ask(pieces, stage, view);
        loop {
            let come = if wait && !self.asked.is_empty() { self.come.recv_timeout(PATIENCE).ok() } else { self.come.try_recv().ok() };
            let Some(ready) = come else { break };
            let name = name_of(&ready.patch);
            self.asked.remove(&name);
            if self.wanted.contains(&name) { self.ready.push(ready); }
        }
        let wanted = &self.wanted;
        self.ready.retain(|r| wanted.contains(&name_of(&r.patch)));

        // After a great turn of the wheel hundreds of patches come at once, and it takes a second to lay them all
        // down. Those in view come first, and of them the largest in it.
        if !wait { self.ready.sort_by_cached_key(|r| soon(&r.patch, view)); }

        let most = (BYTES_A_PICTURE as f64 * (since * 60.0).clamp(1.0, 2.0)) as usize;
        let mut spent = 0;
        while !self.ready.is_empty() && (wait || spent < most) {
            let ready = self.ready.remove(0);
            spent += ready.points.len() * 28 + ready.corners.len() * 4 + ready.things.len() * THING_BYTES as usize;
            if !self.put_down(card, pieces, stage, ready) { break; }
        }
        self.change_places(wait);
        self.tidy(card);
    }

    fn ask(&mut self, pieces: &Pieces, stage: &Stage, view: &View) {
        let have: BTreeSet<usize> = self.on_card.iter().map(|o| name_of(&o.patch)).chain(self.ready.iter().map(|r| name_of(&r.patch))).collect();
        let mut fresh: Vec<&Arc<Patch>> = {
            let mut met = BTreeSet::new();
            stage.under().iter().chain(stage.patches()).chain(stage.doings().iter().map(|d| &d.patch)).filter(|p| !have.contains(&name_of(p)) && !self.asked.contains(&name_of(p)) && met.insert(name_of(p))).collect()
        };
        if fresh.is_empty() { return; }
        fresh.sort_by_cached_key(|p| soon(p, view));
        if self.rows.as_slice() != stage.pieces() { self.rows = Arc::new(stage.pieces().to_vec()); }
        for patch in fresh {
            self.asked.insert(name_of(patch));
            let (patch, rows, kit, measures, out) = (patch.clone(), self.rows.clone(), stage.kit().clone(), pieces.measures.clone(), self.out.clone());
            rayon::spawn(move || {
                let ready = make_ready(patch, &rows, kit.as_ref(), &measures);
                // Nobody listens any more once the window is closed.
                let _ = out.send(ready);
            });
        }
    }

    /// False if the card is full.
    fn put_down(&mut self, card: &Card, pieces: &mut Pieces, stage: &Stage, mut r: Ready) -> bool {
        let Some(slot) = self.free_slots.pop() else { return false };
        for t in &mut r.things { t.slot = slot; }
        // It comes in what the land wears already, and goes on with it from the next week on.
        let wears = stage.worn(&r.patch).cloned().unwrap_or_default();
        let worn_at = self.worn.reserve(card, wears.len() as u32);
        let things_at = worn_at.and_then(|_| self.things.put(card, bytemuck::cast_slice(&r.things)));
        let (Some(worn_at), Some(things_at)) = (worn_at, things_at) else {
            eprintln!("the graphics card has no room for another patch");
            if let Some(at) = worn_at { self.worn.give(at, wears.len() as u32); }
            self.free_slots.push(slot);
            return false;
        };
        self.worn.write(card, slot, bytemuck::bytes_of(&worn_at));
        self.worn.write(card, worn_at, bytemuck::cast_slice(&packed(&wears, &wears)));
        let doing = self.next.iter().any(|n| n.2 && n.0 == name_of(&r.patch));
        for g in &mut r.groups { g.row = self.rows.get(g.row as usize).map_or(u32::MAX, |p| pieces.row(p)); }
        for m in &mut r.movers {
            for row in m.rows.iter_mut().chain(&mut m.home) { *row = self.rows.get(*row as usize).map_or(u32::MAX, |p| pieces.row(p)); }
        }
        self.on_card.push(OnCard {
            points: card.buffer("ground", bytemuck::cast_slice(&r.points), wgpu::BufferUsages::VERTEX),
            corners: card.buffer("faces of ground", bytemuck::cast_slice(&r.corners), wgpu::BufferUsages::INDEX),
            ground: r.ground,
            all: r.corners.len() as u32,
            slot,
            things_at,
            things: r.things.len() as u32,
            groups: r.groups,
            owners: r.owners,
            movers: r.movers,
            pools: r.pools,
            was: wears.clone(),
            wears,
            worn_at,
            doing,
            fresh: true,
            tall: r.tall,
            places: Vec::new(),
            between: None,
            passing: false,
            patch: r.patch,
        });
        true
    }

    /// Lets old patches go and shows new ones, so that at each spot there is always one.
    fn change_places(&mut self, at_once: bool) {
        let now = self.clock;
        let mut changed = false;
        for o in &mut self.on_card {
            let before = o.places.len();
            o.places.retain(|p| p.goes.is_none_or(|t| !at_once && now - t < PASSES_S));
            if at_once { for p in &mut o.places { p.came = LONG_AGO; } }
            changed |= o.places.len() != before;
        }
        // Whoever is wanted and lies here can come. One that is still on its way out there does not turn round:
        // it goes, and comes again after that.
        let here: BTreeMap<usize, usize> = self.on_card.iter().enumerate().map(|(n, o)| (name_of(&o.patch), n)).collect();
        let on_card = &self.on_card;
        let can: Vec<bool> = self.next.iter().map(|(name, at, _)| here.get(name).is_some_and(|n| !on_card[*n].places.iter().any(|p| p.goes.is_some() && p.at.meets(at)))).collect();

        // What is no longer wanted where it is goes as soon as everybody can come who is wanted there.
        for o in &mut self.on_card {
            let name = name_of(&o.patch);
            let least = o.patch.wide_m as f64 / CELLS as f64 * 0.9;
            let mut open: Vec<Place> = std::mem::take(&mut o.places);
            while let Some(mut p) = open.pop() {
                if p.goes.is_some() { o.places.push(p); continue; }
                let there: Vec<usize> = (0..self.next.len()).filter(|i| self.next[*i].2 == o.doing && self.next[*i].1.meets(&p.at)).collect();
                if there.iter().any(|i| self.next[*i].0 == name && self.next[*i].1.holds(&p.at)) { o.places.push(p); continue; }
                let own = there.iter().any(|i| self.next[*i].0 == name);
                if !own && there.iter().all(|i| can[*i]) {
                    changed = true;
                    // What nobody takes the place of is out of view and goes at once.
                    if !there.is_empty() && !at_once { p.goes = Some(now); o.places.push(p); }
                } else if p.at.side() * 0.5 > least && there.iter().any(|i| self.next[*i].1.side() < p.at.side() * 0.9) {
                    // Of a part of it that may be so, and not of the rest.
                    open.extend(p.at.quarters().map(|at| Place { at, ..p }));
                } else {
                    o.places.push(p);
                }
            }
        }
        // One comes where nothing lies any more that has to stay. Where nothing lies at all it is there at once:
        // nobody wants to look into a hole for longer than he has to.
        let lies: Vec<(Square, bool, bool)> = self.on_card.iter().flat_map(|o| o.places.iter().map(|p| (p.at, p.goes.is_some(), o.doing))).collect();
        for ((name, at, doing), _) in self.next.iter().zip(&can).filter(|c| *c.1) {
            let Some(o) = here.get(name).map(|n| &mut self.on_card[*n]) else { continue };
            let mut open = vec![*at];
            while let Some(at) = open.pop() {
                let mut own = o.places.iter().filter(|p| p.goes.is_none() && p.at.meets(&at)).peekable();
                if own.peek().is_some() {
                    if !own.any(|p| p.at.holds(&at)) { open.extend(at.quarters()); }
                    continue;
                }
                let mut under = lies.iter().filter(|q| q.2 == *doing && q.0.meets(&at)).peekable();
                let came = if at_once || under.peek().is_none() { LONG_AGO } else if under.all(|q| q.1) { now } else { continue };
                o.places.push(Place { at, came, goes: None });
                changed = true;
            }
        }
        let mut kept = Vec::with_capacity(self.on_card.len());
        for mut o in std::mem::take(&mut self.on_card) {
            if o.places.is_empty() && !self.wanted.contains(&name_of(&o.patch)) {
                // Its buffers go with it.
                self.things.give(o.things_at, o.things);
                self.worn.give(o.worn_at, o.wears.len() as u32);
                self.free_slots.push(o.slot);
                changed = true;
            } else {
                o.reckon(now);
                kept.push(o);
            }
        }
        self.on_card = kept;
        if changed { self.version += 1; }
    }

    /// Lets the fields go on to what the stage says they wear now, where the whole land does (`turns`), and plants to the parts of them that
    /// are there in another weather (`weather`).
    pub fn wear(&mut self, card: &Card, stage: &Stage, dress: &Dress, [weather, turns]: [bool; 2]) {
        // Until the land turns to the next week what the stage says already is not worn yet.
        let as_told = dress.fields.0 == stage.fields().0;
        for o in &mut self.on_card {
            if as_told && !o.doing && !o.wears.is_empty() {
                let now = stage.worn(&o.patch).filter(|w| w.len() == o.wears.len()).unwrap_or(&o.wears).clone();
                let another = !Arc::ptr_eq(&now, &o.wears);
                if another || turns && !Arc::ptr_eq(&o.was, &o.wears) {
                    let before = std::mem::replace(&mut o.wears, now);
                    o.was = if turns { before } else { o.wears.clone() };
                    self.worn.write(card, o.worn_at, bytemuck::cast_slice(&packed(&o.was, &o.wears)));
                    if another { self.version += 1; }
                }
            }
            if weather || o.fresh {
                o.fresh = false;
                let from = o.patch.from;
                for g in o.groups.iter_mut().filter(|g| g.year.is_some()) { g.wears = parts_of(g, from, dress); }
            }
        }
    }

    /// After a crowded view the long list of things is mostly empty: give the room back.
    fn tidy(&mut self, card: &Card) {
        if !self.things.is_wasteful() { return; }
        let kept: Vec<(u32, u32)> = std::iter::once((self.moving_at, MOVING)).chain(self.on_card.iter().map(|o| (o.things_at, o.things))).collect();
        let went = self.things.tighten(card, &kept);
        self.moving_at = went[0];
        for (o, at) in self.on_card.iter_mut().zip(&went[1..]) { o.things_at = *at; }
        self.version += 1;
    }

    pub fn shown(&self) -> impl Iterator<Item = &OnCard> + '_ { self.on_card.iter().filter(|o| o.is_shown()) }

    /// Those of the largest that are to be seen in this picture because something in view has nothing else yet.
    pub fn under(&self, view: &View) -> Vec<usize> {
        if self.under.is_empty() { return Vec::new(); }
        let there = self.all_there();
        // By the land of that square alone: the whole patch has valleys and summits.
        let in_view = |o: &OnCard, at: Square| {
            let (own, side) = (Square::of(&o.patch), o.patch.wide_m as f64);
            let share = |p: [f64; 2]| [0, 1].map(|i| ((p[i] - own.lo[i]) / side) as f32);
            let (middle, round) = ball_round(at, o.tall.of_part(share(at.lo), share(at.hi)), view);
            view.sees(middle, round)
        };
        self.on_card
            .iter()
            .enumerate()
            .filter(|(_, o)| self.under.contains(&name_of(&o.patch)) && is_bare(Square::of(&o.patch), &there, &|at| in_view(o, at)))
            .map(|(n, _)| n)
            .collect()
    }

    /// Where something lies that has come all the way: also under what is just taking its place no hole is seen.
    fn all_there(&self) -> Vec<Square> { self.shown().filter(|o| !o.doing).flat_map(|o| &o.places).filter(|p| self.clock - p.came >= PASSES_S).map(|p| p.at).collect() }

    /// Does something of this stage lie wherever it has anything to show? What another one has left here does not count.
    /// While nothing is painted, since there is no window or it is folded away, no stage is followed and nothing will come:
    /// then nobody is to wait for it.
    pub fn is_laid(&self, stage: &Stage) -> bool {
        if !self.next.iter().filter(|n| !n.2).map(|n| n.0).eq(stage.parts().iter().map(|p| name_of(&p.patch))) { return true; }
        let own = self.on_card.iter().filter(|o| !o.doing && self.wanted.contains(&name_of(&o.patch)));
        let lies: Vec<Square> = own.flat_map(|o| if self.under.contains(&name_of(&o.patch)) { vec![Square::of(&o.patch)] } else { o.places.iter().map(|p| p.at).collect() }).collect();
        self.next.iter().filter(|n| !n.2).all(|(_, at, _)| !is_bare(*at, &lies, &|_| true))
    }

    /// Are any patches just changing places?
    pub fn is_passing(&self) -> bool { self.on_card.iter().any(|o| o.passing) }

    /// What is seen where: metres east and south of the corner of each square and along its side, a number that
    /// is another when the patch was made anew, and the side of the patch. For whoever looks at a film for what jumps.
    pub fn told(&self) -> Vec<[f64; 5]> {
        let mut out = Vec::new();
        for o in self.on_card.iter().filter(|o| !o.doing) {
            for p in o.places.iter().filter(|p| p.goes.is_none()) { out.push([p.at.lo[0], p.at.lo[1], p.at.side(), (name_of(&o.patch) >> 4 & 0xFFFF_FFFF) as f64, o.patch.wide_m as f64]); }
        }
        out
    }

    /// What each patch throws into the two wide sheets of shadow while patches change places. There one sees no
    /// more of a tree than that it is dark under it, and a patch and the one that takes its place have their
    /// trees and houses on the same spots: so one of the two is enough, and it is the one that comes, all of it
    /// from its first moment on.
    pub fn throws(&self) -> Vec<Throws> {
        let whole: Vec<bool> = self.on_card.iter().map(|o| {
            let side = o.patch.wide_m as f64;
            o.is_in_part() && o.places.iter().filter(|p| p.goes.is_none()).map(|p| p.at.side() * p.at.side()).sum::<f64>() > side * side * 0.999
        }).collect();
        self.on_card.iter().enumerate().map(|(n, o)| {
            if whole[n] { return Throws::Whole; }
            // It goes, all of it, and only such come in its place as throw the whole of their own.
            let gone = o.places.iter().all(|p| p.goes.is_some() && self.on_card.iter().zip(&whole).all(|(c, whole)| *whole || c.doing != o.doing || !c.is_in_part() || !c.places.iter().any(|q| q.goes.is_none() && q.at.meets(&p.at))));
            if gone && !o.places.is_empty() { Throws::Nothing } else { Throws::AsSeen }
        }).collect()
    }

    /// Is anything still on its way?
    pub fn is_waiting(&self) -> bool { !self.asked.is_empty() || !self.ready.is_empty() || self.is_passing() }

    /// The square of land that patches cover: its corner in the north-west and its side.
    pub fn reach(&self) -> Option<([f64; 2], f64)> {
        let (mut lo, mut hi) = ([f64::MAX; 2], [f64::MIN; 2]);
        for o in self.shown() {
            let q = Square::of(&o.patch);
            lo = [lo[0].min(q.lo[0]), lo[1].min(q.lo[1])];
            hi = [hi[0].max(q.hi[0]), hi[1].max(q.hi[1])];
        }
        (lo[0] < hi[0]).then(|| (lo, (hi[0] - lo[0]).max(hi[1] - lo[1])))
    }

    /// Where the lowest of all this land lies, measured from the eye.
    pub fn lowest(&self, view: &View) -> f32 {
        self.shown().map(|o| o.patch.tall_m[0]).fold(0.0, f32::min) * view.hills - view.stands.y as f32
    }

    /// Everything on the card that belongs to somebody: which piece, and where it stands.
    pub fn owned_by(&self, of: Of) -> Vec<(u32, u32)> {
        let mut out = Vec::new();
        for o in self.shown() {
            let from = o.owners.partition_point(|w| w.0 < of);
            for (_, n, cell) in o.owners[from..].iter().take_while(|w| w.0 == of) {
                if o.between.as_ref().is_some_and(|b| b[*cell as usize][0] > 0.0 || b[*cell as usize][1] <= 0.0) { continue; }
                let group = o.groups.partition_point(|g| g.first + g.many <= *n);
                if let Some(g) = o.groups.get(group) { out.push((g.row, o.things_at + n)); }
            }
        }
        out
    }
}

/// What fields wear now and next, and how high it stands, in the way `ground.wgsl` reads it.
fn packed(was: &[Worn], wears: &[Worn]) -> Vec<u32> {
    let high = |w: &Worn| (w.high * 64.0).round().clamp(0.0, 255.0) as u32;
    was.iter().zip(wears).map(|(a, b)| a.ink as u32 | (b.ink as u32) << 8 | high(a) << 16 | high(b) << 24).collect()
}

/// Which parts of the plants of a group may be seen on the way from the last week to the next. The card finds out for each leaf
/// whether it is there; here one only leaves out what is there nowhere.
fn parts_of(g: &Group, from: [f64; 2], dress: &Dress) -> u8 {
    let Some((sheds, blooms)) = g.year else { return ALL };
    let (x, y, r) = (from[0] + g.middle.x as f64, from[1] - g.middle.z as f64, g.round as f64);
    let (mut leaves, mut turned, mut out) = ([1.0f32, 0.0f32], 0.0f32, 0);
    for season in [&dress.from, &dress.to] {
        for p in [[x, y], [x - r, y - r], [x + r, y - r], [x - r, y + r], [x + r, y + r]] {
            let a = season.airs.at(p);
            leaves = [leaves[0].min(a[LEAVES]), leaves[1].max(a[LEAVES])];
            turned = turned.max(a[TURNED]);
            // A little more than the fortnight and the weeks that `in_flower` and `is_there` give it.
            let off = |m: u8| ((season.month - m as f32 - 0.5 + 6.0).rem_euclid(12.0) - 6.0).min(a[AWAKE] - 0.9);
            if blooms.is_some_and(|m| off(m).abs() < 1.6) { out |= PETALS; }
        }
    }
    if !sheds { return out | LEAFY; }
    if leaves[1] > 0.005 { out |= LEAFY; }
    if leaves[0] < 0.995 || turned > 0.005 { out |= BARE; }
    out
}

/// How soon a patch is to lie on the card: those in view before the rest, and first what fills the most of it.
fn soon(p: &Patch, view: &View) -> (bool, i64) {
    let (middle, round) = ball_round(Square::of(p), p.tall_m, view);
    (!view.sees(middle, round), (middle.length() / p.wide_m.max(1.0) * 1000.0) as i64)
}

/// Is there a spot in a square on which none of these lies, and which is in view?
///
/// The ball round a wide square reaches into view where nothing of the square does. So one that is empty is looked at in
/// parts as well: for a piece of sea far beside the picture the coarse ground stood before a mountain in the middle of
/// it, until that sea was made as well.
fn is_bare(at: Square, there: &[Square], in_view: &dyn Fn(Square) -> bool) -> bool {
    if !in_view(at) { return false; }
    let here: Vec<Square> = there.iter().filter(|q| q.meets(&at)).copied().collect();
    if here.iter().any(|q| q.holds(&at)) { return false; }
    const SMALL_M: f64 = 1100.0;
    here.is_empty() && at.side() < SMALL_M || at.quarters().into_iter().any(|q| is_bare(q, &here, in_view))
}

/// The ball round what stands on a square, measured from the eye.
fn ball_round(at: Square, [low, high]: [f32; 2], view: &View) -> (Vec3, f32) {
    let half = at.side() as f32 * 0.5;
    // Towers and trees stand higher than the ground.
    let (low, high) = (low * view.hills, high * view.hills + 90.0 * LARGER);
    let middle = view.from_eye(at.lo[0], 0.0, -at.lo[1]) + Vec3::new(half, (low + high) * 0.5, half);
    (middle, (2.0 * half * half + ((high - low) * 0.5).powi(2)).sqrt())
}

impl OnCard {
    pub fn is_shown(&self) -> bool { !self.places.is_empty() }
    /// Is only a part of it to be seen, or all of it only in a part of the places of a dot?
    pub fn is_in_part(&self) -> bool { self.between.is_some() }

    /// Works out which numbers it has where.
    fn reckon(&mut self, now: f64) {
        self.passing = self.places.iter().any(|p| p.goes.is_some() || now - p.came < PASSES_S);
        if self.passing || self.places.iter().map(|p| p.at.side() * p.at.side()).sum::<f64>() < (self.patch.wide_m as f64).powi(2) * 0.999 {
            let come = |t: f64| ((now - t) / PASSES_S).min(1.0) as f32;
            let mut out = Box::new([[0.0; 2]; CELLS * CELLS]);
            let (from, cell) = (Square::of(&self.patch).lo, self.patch.wide_m as f64 / CELLS as f64);
            for p in &self.places {
                let at = |i: usize| ((p.at.lo[i] - from[i]) / cell).round() as usize;
                let many = ((p.at.side() / cell).round() as usize).max(1);
                for j in at(1)..(at(1) + many).min(CELLS) {
                    for i in at(0)..(at(0) + many).min(CELLS) { out[j * CELLS + i] = [p.goes.map_or(0.0, come), come(p.came)]; }
                }
            }
            self.between = Some(out);
        } else {
            self.between = None;
        }
    }
    /// Which share of what is seen at a spot is seen of it, by shares of the way across and down.
    pub fn much_at(&self, u: f32, v: f32) -> f32 {
        let Some(b) = &self.between else { return 1.0 };
        let k = |x: f32| ((x * CELLS as f32) as usize).min(CELLS - 1);
        let [from, to] = b[k(v) * CELLS + k(u)];
        (to - from).max(0.0)
    }
    /// Is any of a quarter of its side, across and down, seen? By the cells of [`crate::making`].
    pub fn sees_quarter(&self, quarter: u8) -> bool {
        let Some(b) = &self.between else { return true };
        let (i, j) = (quarter as usize % 4 * 2, quarter as usize / 4 * 2);
        [0, 1, CELLS, CELLS + 1].into_iter().any(|n| { let [from, to] = b[j * CELLS + i + n]; to > from })
    }
    /// The numbers as the card is told them: a word for each cell.
    pub fn cells(&self) -> [u32; CELLS * CELLS] {
        let Some(b) = &self.between else { return [255; CELLS * CELLS] };
        std::array::from_fn(|n| { let [from, to] = b[n].map(|v| (v * 255.0).round() as u32); from << 8 | to })
    }

    /// Its corner, measured from the eye, with nought metres above the sea.
    pub fn corner(&self, view: &View) -> Vec3 { view.from_eye(self.patch.from[0], 0.0, self.patch.from[1]) }
    /// The ball round all of it, measured from the eye.
    pub fn round(&self, view: &View) -> (Vec3, f32) { ball_round(Square::of(&self.patch), self.patch.tall_m, view) }
}

/// The ground a patch covers, metres east and south.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Square { lo: [f64; 2], hi: [f64; 2] }
impl Square {
    fn of(p: &Patch) -> Square {
        let (lo, wide) = ([p.from[0], -p.from[1]], p.wide_m as f64);
        Square { lo, hi: [lo[0] + wide, lo[1] + wide] }
    }
    fn part(p: &Part) -> Square { let lo = [p.from[0], -p.from[1]]; Square { lo, hi: [lo[0] + p.wide_m, lo[1] + p.wide_m] } }
    fn side(&self) -> f64 { self.hi[0] - self.lo[0] }
    fn quarters(&self) -> [Square; 4] {
        let half = self.side() / 2.0;
        [[0.0, 0.0], [half, 0.0], [0.0, half], [half, half]].map(|by| { let lo = [self.lo[0] + by[0], self.lo[1] + by[1]]; Square { lo, hi: [lo[0] + half, lo[1] + half] } })
    }
    /// Does all of the other lie in it?
    fn holds(&self, o: &Square) -> bool { (0..2).all(|i| self.lo[i] < o.lo[i] + 0.5 && self.hi[i] > o.hi[i] - 0.5) }
    /// Touching along an edge is not meeting.
    fn meets(&self, o: &Square) -> bool {
        (0..2).all(|i| self.lo[i] + 0.5 < o.hi[i] && o.lo[i] + 0.5 < self.hi[i])
    }
}

/// Smoke of all patches in view, as `smoke.wgsl` reads it.
#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub(crate) struct Plume { at: [f32; 3], much: f32, ink: [f32; 3], chance: f32, larger: f32, thinner: f32, trail: [f32; 2], low: f32, spare: [f32; 3] }

/// The smoke of one patch. From far off a plume is less than a dot and is left out.
pub(crate) fn plumes(o: &OnCard, view: &View, dress: &Dress, out: &mut Vec<Plume>) {
    let corner = o.corner(view);
    let wide = o.patch.wide_m.max(1.0);
    for s in &o.patch.smoke {
        let much = o.much_at(s.at[0] / wide, s.at[2] / wide);
        if much <= 0.0 { continue; }
        // The chimney stands on stretched ground and is not stretched itself. Its smoke comes
        // out at its top, so the height above the ground is taken as it is.
        let ground = o.tall.at(s.at[0] / wide, s.at[2] / wide);
        let at = corner + Vec3::new(s.at[0], ground * view.hills + (s.at[1] - ground), s.at[2]);
        // What is raised at a dig is none in the wet.
        let puffs = if s.ink == Ink::Dust { s.much * dress.at([o.patch.from[0] + s.at[0] as f64, o.patch.from[1] - s.at[2] as f64], DUST) } else { s.much };
        if puffs <= 0.0 || !view.sees(at, 90.0 * s.larger) || view.dots_a_metre(at.length()) * 10.0 * s.larger < 1.5 { continue; }
        out.push(Plume { at: at.to_array(), much: puffs, ink: inks::of_piece(s.ink), chance: chance_at(s.at) as f32 / 255.0, larger: s.larger, thinner: 1.0 - much, trail: [0.0; 2], low: if s.ink == Ink::Dust { 1.0 } else { 0.0 }, spare: [0.0; 3] });
    }
}

/// What the wheels raise behind something that goes along a dry road: puffs that hang where they came up,
/// while it goes on. `at` is its foot, measured from the eye, and `goes` the way it goes, metres a second.
pub(crate) fn raised(at: Vec3, goes: Vec3, much: f32, larger: f32, chance: f32, thinner: f32) -> Plume {
    // The faster it goes the sooner the dust is left behind. `smoke.wgsl` counts the breaths alike.
    let low = (goes.length() / 5.0).round().clamp(1.0, 4.0);
    let lives = 600.0 / ((34.0 + chance * 16.0).floor() * low);
    Plume { at: at.to_array(), much, ink: inks::of_piece(Ink::Dust), chance, larger, thinner, trail: [-goes.x * lives, -goes.z * lives], low, spare: [0.0; 3] }
}
