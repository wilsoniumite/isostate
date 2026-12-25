//! The patches of the stage on the card: made ready on other threads, put down a few at a
//! time, and their memory given back as soon as they go.
//!
//! When a patch is made anew the old one stays until the new one lies ready. The same holds when four near
//! patches take the place of one far one. So no hole is ever seen.
//!
//! They change places by degrees, in [`PASSES_S`]. Each dot of the picture is looked at in four places, and
//! each of these has a number between 0 and 1 of its own (`passing` in `common.wgsl`). While the new patch
//! has come so far as 0.3, it is seen where the number is below that, and the old one everywhere else. If a
//! third takes the place of the new one before it is all there, that one has the numbers from 0 on, the
//! second those above, the first the rest. So every place always sees one of them whole, ground, trees and
//! houses together, and nothing lies in something else.

use crate::card::Card;
use crate::eye::View;
use crate::inks;
use crate::making::{Going, Group, Pool, Ready, Tall, chance_at, make_ready};
use crate::pieces::{Long, Pieces, THING_BYTES};
use board::Thing as Of;
use bytemuck::{Pod, Zeroable};
use glam::Vec3;
use kit::Piece;
use scene::{LARGER, Patch, Stage};
use std::collections::BTreeSet;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};

/// More patches than are ever in view. One more slot is for the face of a cut.
pub(crate) const SLOTS: u32 = 4096;
/// Room for everything that moves, written anew for each picture.
pub(crate) const MOVING: u32 = 24_576;
/// No picture has to carry more new things to the card than this.
const BYTES_A_PICTURE: usize = 20 << 20;
/// A picture by command does wait, but not for ever.
pub(crate) const PATIENCE: Duration = Duration::from_secs(60);
/// Seconds in which patches change places: long enough that nothing leaps, and so short that nobody waits.
const PASSES_S: f64 = 0.25;
/// Something that has been there for as long as anybody remembers.
const LONG_AGO: f64 = f64::NEG_INFINITY;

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
    /// Who each thing belongs to, in the order of the owners.
    owners: Vec<(Of, u32)>,
    pub movers: Vec<Going>,
    pub pools: Vec<Pool>,
    tall: Tall,
    /// Since when it has been drawn. None as long as it waits for others, to change places with an old one.
    came: Option<f64>,
    /// Since when others have been taking its place.
    goes: Option<f64>,
    /// Which of the numbers from 0 to 1 it has in this picture: from here, up to there.
    pub between: [f32; 2],
}

pub(crate) struct Patches {
    pub on_card: Vec<OnCard>,
    pub things: Long,
    pub moving_at: u32,
    pub slot_numbers: wgpu::Buffer,
    free_slots: Vec<u32>,
    asked: BTreeSet<usize>,
    ready: Vec<Ready>,
    wanted: BTreeSet<usize>,
    /// The stage's pieces as they were when they were last looked at.
    rows: Arc<Vec<Piece>>,
    out: Sender<Ready>,
    come: Receiver<Ready>,
    /// Goes up whenever something else is drawn than before.
    pub version: u64,
    since: Instant,
}

fn name_of(patch: &Arc<Patch>) -> usize { Arc::as_ptr(patch) as usize }

impl Patches {
    pub fn new(card: &Card) -> Patches {
        let (out, come) = channel();
        let numbers: Vec<u32> = (0..=SLOTS).collect();
        let mut things = Long::new(card, "things", THING_BYTES, MOVING + (1 << 15), wgpu::BufferUsages::STORAGE);
        let moving_at = things.reserve(card, MOVING).unwrap_or(0);
        Patches {
            on_card: Vec::new(),
            things,
            moving_at,
            slot_numbers: card.buffer("numbers of patches", bytemuck::cast_slice(&numbers), wgpu::BufferUsages::VERTEX),
            free_slots: (0..SLOTS).rev().collect(),
            asked: BTreeSet::new(),
            ready: Vec::new(),
            wanted: BTreeSet::new(),
            rows: Arc::new(Vec::new()),
            out,
            come,
            version: 0,
            since: Instant::now(),
        }
    }

    /// Follows the stage. With `wait` everything lies on the card afterwards, and nothing is half there.
    pub fn follow(&mut self, card: &Card, pieces: &mut Pieces, stage: &Stage, wait: bool) {
        pieces.with_kit(stage.kit());
        let wanted: BTreeSet<usize> = stage.patches().iter().map(name_of).collect();
        if wanted == self.wanted && self.asked.is_empty() && self.ready.is_empty() && !self.is_passing() { return; }
        self.wanted = wanted;

        self.ask(pieces, stage);
        loop {
            let come = if wait && !self.asked.is_empty() { self.come.recv_timeout(PATIENCE).ok() } else { self.come.try_recv().ok() };
            let Some(ready) = come else { break };
            let name = name_of(&ready.patch);
            self.asked.remove(&name);
            if self.wanted.contains(&name) { self.ready.push(ready); }
        }
        let wanted = &self.wanted;
        self.ready.retain(|r| wanted.contains(&name_of(&r.patch)));

        let mut spent = 0;
        while !self.ready.is_empty() && (wait || spent < BYTES_A_PICTURE) {
            let ready = self.ready.remove(0);
            spent += ready.points.len() * 28 + ready.corners.len() * 4 + ready.things.len() * THING_BYTES as usize;
            if !self.put_down(card, pieces, ready) { break; }
        }
        self.change_places(stage, wait);
        self.tidy(card);
    }

    fn ask(&mut self, pieces: &Pieces, stage: &Stage) {
        // One that is on its way out does not turn round. Whoever wants it back gets another.
        let have: BTreeSet<usize> = self.on_card.iter().filter(|o| o.goes.is_none()).map(|o| name_of(&o.patch)).chain(self.ready.iter().map(|r| name_of(&r.patch))).collect();
        let fresh: Vec<&Arc<Patch>> = stage.patches().iter().filter(|p| !have.contains(&name_of(p)) && !self.asked.contains(&name_of(p))).collect();
        if fresh.is_empty() { return; }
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
    fn put_down(&mut self, card: &Card, pieces: &mut Pieces, mut r: Ready) -> bool {
        let Some(slot) = self.free_slots.pop() else { return false };
        for t in &mut r.things { t.slot = slot; }
        let Some(things_at) = self.things.put(card, bytemuck::cast_slice(&r.things)) else {
            eprintln!("the graphics card has no room for another patch");
            self.free_slots.push(slot);
            return false;
        };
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
            tall: r.tall,
            came: None,
            goes: None,
            between: [0.0, 1.0],
            patch: r.patch,
        });
        true
    }

    /// Lets old patches go and shows new ones, so that at each spot there is always one.
    fn change_places(&mut self, stage: &Stage, at_once: bool) {
        let now = self.since.elapsed().as_secs_f64();
        let have: BTreeSet<usize> = self.on_card.iter().filter(|o| o.goes.is_none()).map(|o| name_of(&o.patch)).collect();
        // Squares that are wanted and not here yet. Whatever old patch lies under them stays.
        let missing: Vec<Square> = stage.patches().iter().filter(|p| !have.contains(&name_of(p))).map(|p| Square::of(p)).collect();
        let next: Vec<Square> = stage.patches().iter().map(|p| Square::of(p)).collect();
        let mut kept = Vec::with_capacity(self.on_card.len());
        let mut changed = false;
        for mut o in std::mem::take(&mut self.on_card) {
            let own = Square::of(&o.patch);
            if o.goes.is_none() && !self.wanted.contains(&name_of(&o.patch)) && !missing.iter().any(|m| m.meets(&own)) {
                changed = true;
                // What was never seen, and what nobody takes the place of, goes at once.
                o.goes = Some(if o.came.is_some() && next.iter().any(|n| n.meets(&own)) { now } else { LONG_AGO });
            }
            if o.goes.is_some_and(|t| at_once || now - t >= PASSES_S) {
                changed = true;
                // Its buffers go with it.
                self.things.give(o.things_at, o.things);
                self.free_slots.push(o.slot);
            } else {
                kept.push(o);
            }
        }
        // One comes when nothing lies there any more that has to stay. Where nothing lies at all it is there
        // at once: nobody wants to look into a hole for longer than he has to.
        let there: Vec<(Square, bool)> = kept.iter().filter(|o| o.came.is_some()).map(|o| (Square::of(&o.patch), o.goes.is_some())).collect();
        for o in kept.iter_mut().filter(|o| o.came.is_none()) {
            let own = Square::of(&o.patch);
            let mut under = there.iter().filter(|q| q.0.meets(&own)).peekable();
            if under.peek().is_none() { o.came = Some(LONG_AGO); } else if under.all(|q| q.1) { o.came = Some(now); }
            changed |= o.came.is_some();
        }
        let come = |t: Option<f64>| t.map_or(0.0, |t| if at_once { 1.0 } else { ((now - t) / PASSES_S).min(1.0) as f32 });
        for o in &mut kept { o.between = [come(o.goes), come(o.came)]; }
        self.on_card = kept;
        if changed { self.version += 1; }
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

    /// Are any patches just changing places?
    pub fn is_passing(&self) -> bool { self.on_card.iter().any(OnCard::is_passing) }

    /// Which patches are drawn: metres east and south of their corner and along a side, and a number that
    /// is another when one was made anew. For whoever looks at a film for what jumps.
    pub fn told(&self) -> Vec<[f64; 4]> {
        self.shown().filter(|o| o.goes.is_none()).map(|o| [o.patch.from[0], -o.patch.from[1], o.patch.wide_m as f64, (name_of(&o.patch) >> 4 & 0xFFFF_FFFF) as f64]).collect()
    }

    /// Is anything still on its way?
    pub fn is_waiting(&self) -> bool { !self.asked.is_empty() || !self.ready.is_empty() || self.is_passing() }

    /// How high the ground is at a place, as tall as life. A near patch and a far one do not follow the land
    /// equally closely. While they change places it is between the two, or the whole picture would leap: the
    /// eye stands on it.
    pub fn height(&self, east: f64, north: f64) -> Option<f32> {
        let (mut sum, mut all) = (0.0, 0.0);
        for o in self.shown() {
            let (u, v) = o.share(east, north);
            if !(0.0..=1.0).contains(&u) || !(0.0..=1.0).contains(&v) { continue; }
            sum += o.tall.at(u, v) * o.much();
            all += o.much();
        }
        (all > 0.0).then(|| sum / all)
    }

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
        for o in self.shown().filter(|o| o.goes.is_none()) {
            let from = o.owners.partition_point(|w| w.0 < of);
            for (_, n) in o.owners[from..].iter().take_while(|w| w.0 == of) {
                let group = o.groups.partition_point(|g| g.first + g.many <= *n);
                if let Some(g) = o.groups.get(group) { out.push((g.row, o.things_at + n)); }
            }
        }
        out
    }
}

impl OnCard {
    pub fn is_shown(&self) -> bool { self.between[1] > self.between[0] }
    /// Is it on its way in or out?
    pub fn is_passing(&self) -> bool { self.came.is_some() && self.between != [0.0, 1.0] }
    /// Which share of what is seen there is seen of it.
    pub fn much(&self) -> f32 { self.between[1] - self.between[0] }
    /// The same two numbers in one, as `slots` hands them to the card.
    pub fn between_in_one(&self) -> f32 { let [a, b] = self.between.map(|v| (v * 255.0).round()); a * 256.0 + b }
    fn share(&self, east: f64, north: f64) -> (f32, f32) {
        let wide = self.patch.wide_m.max(1.0) as f64;
        (((east - self.patch.from[0]) / wide) as f32, ((self.patch.from[1] - north) / wide) as f32)
    }
    /// Its corner, measured from the eye, with nought metres above the sea.
    pub fn corner(&self, view: &View) -> Vec3 { view.from_eye(self.patch.from[0], 0.0, self.patch.from[1]) }
    /// The ball round all of it, measured from the eye.
    pub fn round(&self, view: &View) -> (Vec3, f32) {
        let [low, high] = self.patch.tall_m;
        let half = self.patch.wide_m * 0.5;
        // Towers and trees stand higher than the ground.
        let (low, high) = (low * view.hills, high * view.hills + 90.0 * LARGER);
        let middle = self.corner(view) + Vec3::new(half, (low + high) * 0.5, half);
        (middle, (2.0 * half * half + ((high - low) * 0.5).powi(2)).sqrt())
    }
}

/// The ground a patch covers, metres east and south.
#[derive(Clone, Copy)]
struct Square { lo: [f64; 2], hi: [f64; 2] }
impl Square {
    fn of(p: &Patch) -> Square {
        let (lo, wide) = ([p.from[0], -p.from[1]], p.wide_m as f64);
        Square { lo, hi: [lo[0] + wide, lo[1] + wide] }
    }
    /// Touching along an edge is not meeting.
    fn meets(&self, o: &Square) -> bool {
        (0..2).all(|i| self.lo[i] + 0.5 < o.hi[i] && o.lo[i] + 0.5 < self.hi[i])
    }
}

/// Smoke of all patches in view, as `smoke.wgsl` reads it.
#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub(crate) struct Plume { at: [f32; 3], much: f32, ink: [f32; 3], chance: f32, larger: f32, thinner: f32, spare: [f32; 2] }

/// The smoke of one patch. From far off a plume is less than a dot and is left out.
pub(crate) fn plumes(o: &OnCard, view: &View, out: &mut Vec<Plume>) {
    let corner = o.corner(view);
    let wide = o.patch.wide_m.max(1.0);
    for s in &o.patch.smoke {
        // The chimney stands on stretched ground and is not stretched itself. Its smoke comes
        // out at its top, so the height above the ground is taken as it is.
        let ground = o.tall.at(s.at[0] / wide, s.at[2] / wide);
        let at = corner + Vec3::new(s.at[0], ground * view.hills + (s.at[1] - ground), s.at[2]);
        if s.much <= 0.0 || !view.sees(at, 90.0 * s.larger) || view.dots_a_metre(at.length()) * 10.0 * s.larger < 1.5 { continue; }
        out.push(Plume { at: at.to_array(), much: s.much, ink: inks::of_piece(s.ink), chance: chance_at(s.at) as f32 / 255.0, larger: s.larger, thinner: 1.0 - o.much(), spare: [0.0; 2] });
    }
}
