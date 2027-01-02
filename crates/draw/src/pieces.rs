//! The shapes of the kit on the card. Equal pieces are made once and drawn many times, nearer
//! ones in finer detail; and one long buffer holds where each of them stands.
//!
//! Shapes are made on other threads. Until a shape is ready a coarser or finer one of the
//! same piece stands in, or nothing for a picture or two: the picture never waits.

use crate::card::Card;
use crate::pipes::PIECE_BYTES;
use bytemuck::{Pod, Zeroable};
use kit::{ALWAYS, Detail, Dye, FieldPart, Kit, Mesh, Piece, PieceWhat, State, TreeState, WayPart};
use std::collections::BTreeMap;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};

/// One thing standing somewhere, as `pieces.wgsl` reads it.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable)]
pub(crate) struct Thing {
    pub at: [f32; 3],
    pub turn: f32,
    pub size: [f32; 3],
    pub top: f32,
    pub slot: u32,
    /// Of what moves, the angle by which it leans up its way as it is drawn; of what stands, how many metres it
    /// climbs in one, as tall as life ([`CLIMBS`]).
    pub tip: f32,
    pub more: u32,
    /// Of a plant that is seen to flower one more than its month; of what moves 1 if it is chosen.
    pub spare: u32,
}
pub(crate) const THING_BYTES: u64 = 48;
/// Marks in `Thing::more`, over its byte of chance, which is the third.
pub(crate) const GROWS_WITH_HILLS: u32 = 1 << 24;
pub(crate) const SOMEBODY_IN: u32 = 1 << 25;
/// And from here two for what the rooms are lit with, in the order of [`scene::Lit`].
pub(crate) const LIT_BY: u32 = 26;
/// A tree, which makes way for a map view when it is seen from so far that it stands for a wood.
pub(crate) const OF_A_WOOD: u32 = 1 << 28;
/// A works whose fires may not go out: its windows are lit all night.
pub(crate) const AT_WORK_ALL_NIGHT: u32 = 1 << 29;
/// It climbs with the ground it hangs over: what stands in `tip` is a slope and not an angle, along itself for what grows with the hills and toward its front for the rest.
pub(crate) const CLIMBS: u32 = 1 << 30;
/// The same of a fence: it climbs along its length, and its posts stay upright.
pub(crate) const CLIMBS_ALONG: u32 = 1 << 31;
/// Higher than anything is built.
pub(crate) const NO_TOP: f32 = 1e6;

/// Room in a long buffer, given out in stretches and taken back.
#[derive(Default)]
pub(crate) struct Room { free: BTreeMap<u32, u32>, size: u32, used: u32 }

impl Room {
    pub fn of(size: u32) -> Room { Room { free: BTreeMap::from([(0, size)]), size, used: 0 } }
    pub fn take(&mut self, many: u32) -> Option<u32> {
        if many == 0 { return Some(0); }
        // The tightest gap that is large enough, so that the large ones stay whole.
        let (&at, &gap) = self.free.iter().filter(|f| *f.1 >= many).min_by_key(|f| *f.1)?;
        self.free.remove(&at);
        if gap > many { self.free.insert(at + many, gap - many); }
        self.used += many;
        Some(at)
    }
    pub fn give(&mut self, at: u32, many: u32) {
        if many == 0 { return; }
        self.used = self.used.saturating_sub(many);
        let (mut from, mut to) = (at, at + many);
        if let Some((&b, &n)) = self.free.range(..at).next_back() {
            if b + n == from { from = b; self.free.remove(&b); }
        }
        if let Some(&n) = self.free.get(&to) { self.free.remove(&to); to += n; }
        self.free.insert(from, to - from);
    }
    pub fn grow(&mut self, size: u32) {
        let more = size - self.size;
        let at = self.size;
        self.size = size;
        self.used += more;
        self.give(at, more);
    }
    pub fn size(&self) -> u32 { self.size }
    pub fn used(&self) -> u32 { self.used }
}

/// A buffer with room that is given out and taken back, and grows when it is full.
pub(crate) struct Long { pub buffer: wgpu::Buffer, room: Room, bytes: u64, usage: wgpu::BufferUsages, name: &'static str, pub version: u64 }

impl Long {
    pub fn new(card: &Card, name: &'static str, bytes: u64, first: u32, usage: wgpu::BufferUsages) -> Long {
        let usage = usage | wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::COPY_SRC;
        Long { buffer: card.room(name, bytes * first as u64, usage), room: Room::of(first), bytes, usage, name, version: 0 }
    }
    fn most(&self, card: &Card) -> u64 {
        let l = card.device.limits();
        if self.usage.contains(wgpu::BufferUsages::STORAGE) { l.max_storage_buffer_binding_size.min(l.max_buffer_size) } else { l.max_buffer_size }
    }
    /// Puts something down. None if even the largest buffer this card can have is full.
    pub fn put(&mut self, card: &Card, data: &[u8]) -> Option<u32> {
        let at = self.reserve(card, (data.len() as u64 / self.bytes) as u32)?;
        self.write(card, at, data);
        Some(at)
    }
    pub fn write(&self, card: &Card, at: u32, data: &[u8]) {
        if !data.is_empty() { card.queue.write_buffer(&self.buffer, at as u64 * self.bytes, data); }
    }
    pub fn reserve(&mut self, card: &Card, many: u32) -> Option<u32> {
        if let Some(at) = self.room.take(many) { return Some(at); }
        let most = (self.most(card) / self.bytes).min(u32::MAX as u64 / 2) as u32;
        let size = (self.room.size().max(1) * 2).max(self.room.size() + many * 2).min(most);
        if size < self.room.size() + many { return None; }
        self.grow_to(card, size);
        self.room.take(many)
    }
    pub fn give(&mut self, at: u32, many: u32) { self.room.give(at, many); }

    /// Is it mostly empty, and large enough for that to matter?
    pub fn is_wasteful(&self) -> bool { self.room.size() as u64 * self.bytes > 8 << 20 && self.room.used() < self.room.size() / 5 }

    /// Moves what is left into a smaller buffer. `kept` are the stretches in use; gives back
    /// where each of them went.
    pub fn tighten(&mut self, card: &Card, kept: &[(u32, u32)]) -> Vec<u32> {
        let need: u32 = kept.iter().map(|k| k.1).sum();
        let mut room = Room::of((need + need / 2).max(1024));
        let went: Vec<u32> = kept.iter().map(|k| room.take(k.1).unwrap_or(0)).collect();
        let moves: Vec<(u32, u32, u32)> = kept.iter().zip(&went).map(|(k, to)| (k.0, *to, k.1)).collect();
        self.moved(card, room.size(), &moves);
        self.room = room;
        went
    }

    /// Everything keeps its place, and behind it there is more room.
    fn grow_to(&mut self, card: &Card, size: u32) {
        self.moved(card, size, &[(0, 0, self.room.size())]);
        self.room.grow(size);
    }

    fn moved(&mut self, card: &Card, size: u32, moves: &[(u32, u32, u32)]) {
        let new = card.room(self.name, size as u64 * self.bytes, self.usage);
        let mut words = card.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("moving house") });
        for (at, to, many) in moves.iter().filter(|m| m.2 > 0) {
            words.copy_buffer_to_buffer(&self.buffer, *at as u64 * self.bytes, &new, *to as u64 * self.bytes, *many as u64 * self.bytes);
        }
        card.queue.submit([words.finish()]);
        self.buffer = new;
        self.version += 1;
    }
}

/// How large a piece is, for whoever must leave out what is not in view.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Measure { pub high: f32, pub round: f32, pub long: f32 }

/// Sizes of pieces found so far, shared with the threads that make patches ready.
#[derive(Clone, Default)]
pub(crate) struct Measures { all: Arc<Mutex<BTreeMap<Piece, Measure>>> }

impl Measures {
    pub fn of(&self, kit: &dyn Kit, piece: &Piece) -> Measure {
        if let Some(m) = self.all.lock().ok().and_then(|all| all.get(piece).copied()) { return m; }
        // The coarsest shape is quickly made and as large as the finest.
        let mesh = kit.make(piece, Detail::Far);
        let mut m = Measure::default();
        for p in &mesh.points {
            m.high = m.high.max(p[1]);
            m.round = m.round.max((p[0] * p[0] + p[2] * p[2]).sqrt());
        }
        let on = kit.stands_on(piece);
        // Whatever goes looks toward -z, so its length lies along z.
        m.long = on[1].max(0.5);
        if let Ok(mut all) = self.all.lock() { all.insert(piece.clone(), m); }
        m
    }
    fn forget(&self) { if let Ok(mut all) = self.all.lock() { all.clear(); } }
}

/// A shape on the card.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Shape { pub first: u32, pub corners: u32, pub base: u32, points: u32, /// How many of the corners are blossom, and how many the plant in leaf ([`Mesh::stretches`]).
    stretches: [u32; 2] }

/// Which parts of a plant that stands there with all its year are drawn: its blossom, the plant in leaf, and the plant bare.
pub(crate) const PETALS: u8 = 1;
pub(crate) const LEAFY: u8 = 2;
pub(crate) const BARE: u8 = 4;
pub(crate) const ALL: u8 = PETALS | LEAFY | BARE;

impl Shape {
    /// The shape with no more than it needs, for these parts of it and whatever lies between them. Of everything else all of it.
    pub fn part(self, wears: u8) -> Shape {
        let [petals, leafy] = self.stretches;
        if petals + leafy == 0 { return self; }
        let from = if wears & PETALS != 0 { 0 } else if wears & LEAFY != 0 { petals } else { petals + leafy };
        let to = if wears & BARE != 0 { self.corners } else if wears & LEAFY != 0 { petals + leafy } else { petals };
        Shape { first: self.first + from, corners: to.max(from) - from, ..self }
    }
}

#[derive(Clone, Copy, Debug, Default)]
enum Made { #[default] Not, Asked, Ready(Shape), Empty }

struct Kept { piece: Piece, shapes: [Made; 3], seen: u64 }

struct Finished { kit: u64, row: u32, detail: usize, points: Vec<u8>, corners: Vec<u32>, stretches: [u32; 2] }

const DETAILS: [Detail; 3] = [Detail::Near, Detail::Usual, Detail::Far];
/// No more than so many shapes are being made at once, so that the world gets its share of
/// the computer.
const AT_ONCE: usize = 96;

pub(crate) struct Pieces {
    kit: Option<Arc<dyn Kit>>,
    /// Which kit it is, so that shapes of an earlier one that come in late are not mixed up.
    kit_count: u64,
    pub measures: Measures,
    rows: BTreeMap<Piece, u32>,
    kept: Vec<Kept>,
    /// The rows of all that are there only by day or only at night.
    by_the_hour: Vec<u32>,
    pub points: Long,
    pub corners: Long,
    out: Sender<Finished>,
    come: Receiver<Finished>,
    asked: usize,
    /// Goes up whenever a shape has come in.
    pub version: u64,
}

impl Pieces {
    pub fn new(card: &Card) -> Pieces {
        let (out, come) = channel();
        Pieces {
            kit: None,
            kit_count: 0,
            measures: Measures::default(),
            rows: BTreeMap::new(),
            kept: Vec::new(),
            by_the_hour: Vec::new(),
            points: Long::new(card, "corners of pieces", PIECE_BYTES, 1 << 16, wgpu::BufferUsages::VERTEX),
            corners: Long::new(card, "faces of pieces", 4, 1 << 17, wgpu::BufferUsages::INDEX),
            out,
            come,
            asked: 0,
            version: 0,
        }
    }

    /// Another kit puts everything together differently: all shapes are forgotten.
    pub fn with_kit(&mut self, kit: &Arc<dyn Kit>) {
        if self.kit.as_ref().is_some_and(|k| Arc::ptr_eq(k, kit)) { return; }
        for k in &mut self.kept {
            for made in &mut k.shapes {
                if let Made::Ready(s) = *made {
                    self.points.give(s.base, s.points);
                    self.corners.give(s.first, s.corners);
                }
                *made = Made::Not;
            }
        }
        self.kit = Some(kit.clone());
        self.kit_count += 1;
        self.asked = 0;
        self.measures.forget();
        self.version += 1;
    }

    /// The row under which a piece is kept here. It never changes.
    pub fn row(&mut self, piece: &Piece) -> u32 {
        if let Some(n) = self.rows.get(piece) { return *n; }
        let n = self.kept.len() as u32;
        self.rows.insert(piece.clone(), n);
        if piece.hours() != kit::Hours::Always { self.by_the_hour.push(n); }
        self.kept.push(Kept { piece: piece.clone(), shapes: [Made::Not; 3], seen: 0 });
        n
    }

    /// The rows that are not there when it is so dark, in order.
    pub fn away(&self, dark: f32) -> Vec<u32> { self.by_the_hour.iter().copied().filter(|n| !self.kept[*n as usize].piece.is_there(dark)).collect() }

    /// The shape to draw a piece with at a detail, 0 the finest: the one wished for, or the
    /// nearest to it that is ready. The number says which it is.
    pub fn shape(&mut self, row: u32, detail: usize, now: u64) -> Option<(usize, Shape)> {
        let kept = self.kept.get_mut(row as usize)?;
        kept.seen = now;
        let made = kept.shapes[detail];
        match made {
            Made::Ready(s) => return Some((detail, s)),
            Made::Empty => return None,
            Made::Not => self.ask(row, detail),
            Made::Asked => {}
        }
        let kept = &self.kept[row as usize];
        for off in 1..3usize {
            for other in [detail + off, detail.wrapping_sub(off)] {
                if let Some(Made::Ready(s)) = kept.shapes.get(other) { return Some((other, *s)); }
            }
        }
        None
    }

    fn ask(&mut self, row: u32, detail: usize) {
        if self.asked >= AT_ONCE { return; }
        let Some(kit) = self.kit.clone() else { return };
        let kept = &mut self.kept[row as usize];
        kept.shapes[detail] = Made::Asked;
        self.asked += 1;
        let (piece, out, kit_count) = (kept.piece.clone(), self.out.clone(), self.kit_count);
        rayon::spawn(move || {
            let mesh = kit.make(&piece, DETAILS[detail]);
            let (points, corners) = packed(&mesh);
            // Nobody listens any more once the window is closed.
            let _ = out.send(Finished { kit: kit_count, row, detail, points, corners, stretches: mesh.stretches });
        });
    }

    /// Takes in what has become ready.
    pub fn take_in(&mut self, card: &Card) {
        while let Ok(f) = self.come.try_recv() { self.settle(card, f); }
    }
    fn settle(&mut self, card: &Card, f: Finished) {
        if f.kit != self.kit_count { return; }
        self.asked = self.asked.saturating_sub(1);
        self.version += 1;
        let many = f.corners.len() as u32;
        let made = if many == 0 {
            Made::Empty
        } else {
            match (self.points.put(card, &f.points), self.corners.put(card, bytemuck::cast_slice(&f.corners))) {
                (Some(base), Some(first)) => Made::Ready(Shape { first, corners: many, base, points: (f.points.len() as u64 / PIECE_BYTES) as u32, stretches: f.stretches }),
                _ => Made::Empty,
            }
        };
        self.kept[f.row as usize].shapes[f.detail] = made;
    }
    /// Waits for everything that was asked for. Only for pictures taken by command.
    pub fn wait(&mut self, card: &Card) {
        while self.asked > 0 {
            match self.come.recv_timeout(crate::patches::PATIENCE) { Ok(f) => self.settle(card, f), Err(_) => return }
        }
    }
    pub fn is_waiting(&self) -> bool { self.asked > 0 }

    /// Gives back the shapes nobody has seen for so many pictures.
    pub fn tidy(&mut self, now: u64, after: u64) {
        for k in &mut self.kept {
            if now.saturating_sub(k.seen) < after { continue; }
            for made in &mut k.shapes {
                if let Made::Ready(s) = *made {
                    self.points.give(s.base, s.points);
                    self.corners.give(s.first, s.corners);
                    *made = Made::Not;
                }
            }
        }
    }
}

/// Colours of their own come after all inks in the byte that says which of them it is, in the
/// order of [`kit::Behaves`]. `pieces.wgsl` knows the same number.
const OWN: u8 = 128;

/// Twenty bytes a corner: where it is, which way it faces, its ink or how it behaves, its
/// own colour if it has one, and when it is there.
fn packed(mesh: &Mesh) -> (Vec<u8>, Vec<u32>) {
    let mut points = Vec::with_capacity(mesh.points.len() * PIECE_BYTES as usize);
    for (i, p) in mesh.points.iter().enumerate() {
        let face = mesh.faces.get(i).copied().unwrap_or([0.0, 1.0, 0.0]);
        let (which, [r, g, b]) = match mesh.dyes.get(i).copied().unwrap_or_default() {
            Dye::Ink(ink) => (ink as u8, [255; 3]),
            Dye::Own(colour, behaves) => (OWN + behaves as u8, colour),
        };
        points.extend_from_slice(bytemuck::bytes_of(p));
        points.extend(face.map(|v| snorm(v) as u8));
        points.extend([which, r, g, b, mesh.numbers.get(i).copied().unwrap_or(ALWAYS)]);
    }
    let last = mesh.points.len() as u32;
    let whole = mesh.corners.len() / 3 * 3;
    let corners = if mesh.corners[..whole].iter().all(|c| *c < last) { mesh.corners[..whole].to_vec() } else { Vec::new() };
    (points, corners)
}
pub(crate) fn snorm(v: f32) -> i8 { (v.clamp(-1.0, 1.0) * 127.0).round() as i8 }

/// Bridges and piers stand between two heights of the land, and the mouth of a tunnel under one, so they grow with the hills.
/// Everything else is as tall as it is.
pub(crate) fn grows_with_hills(piece: &Piece) -> bool {
    matches!(
        &piece.what,
        PieceWhat::Way(
            WayPart::StoneArch { .. } | WayPart::TimberBridge { .. } | WayPart::IronBridge { .. } | WayPart::Truss { .. } | WayPart::ConcreteBridge { .. } | WayPart::Cable { .. }
                | WayPart::Pier { .. } | WayPart::Lock { .. } | WayPart::TunnelMouth { .. }
        )
    )
}

/// A piece is drawn by how large it looks. What is long and all of thin wires counts as less than it is,
/// or one would see them where each is a tenth of a dot, coming and going.
pub(crate) fn how_fine(piece: &Piece) -> f32 { if matches!(&piece.what, PieceWhat::Way(WayPart::Overhead { .. })) { 0.22 } else { 1.0 } }

/// Is somebody living or working in it, so that a window may be lit at night?
pub(crate) fn is_lived_in(piece: &Piece) -> bool {
    match &piece.what {
        PieceWhat::House(h) => h.state == State::InUse,
        PieceWhat::Plant(p) => p.state == State::InUse,
        PieceWhat::Public(_) | PieceWhat::Farm(_) => true,
        PieceWhat::Way(w) => matches!(w, WayPart::Station { .. } | WayPart::SignalBox | WayPart::LockCottage | WayPart::TollHouse | WayPart::PetrolStation { .. } | WayPart::Lighthouse),
        _ => false,
    }
}

/// Does it hold a fire that takes days to bring to heat, or turn out what cannot wait for the
/// morning? Such works go on through the night, whatever there is to see by.
pub(crate) fn never_rests(piece: &Piece) -> bool {
    use kit::PlantWhat::*;
    match &piece.what {
        PieceWhat::Plant(p) if p.state == State::InUse => {
            matches!(p.what, BlastFurnace | BottleKiln | RoundKiln | LongKiln | CokeOvens | Converter | ArcFurnace | Flare | Gasholder | Column | CoolingTower | Reactor)
        }
        _ => false,
    }
}

/// People and single plants: the first to go on a slow computer.
pub(crate) fn is_tree(piece: &Piece) -> bool { matches!(&piece.what, PieceWhat::Tree { .. }) }
/// Of a plant that stands there with all its year: does it shed its leaves, and in which month does it flower?
pub(crate) fn year(piece: &Piece) -> Option<(bool, Option<u8>)> {
    if let PieceWhat::Tree { state: TreeState::Year { sheds, blooms }, .. } = piece.what { Some((sheds, blooms)) } else { None }
}
pub(crate) fn is_fence(piece: &Piece) -> bool {
    matches!(&piece.what, PieceWhat::Field(FieldPart::Hedge | FieldPart::StoneWall | FieldPart::Rails | FieldPart::Wire | FieldPart::Gate))
}
pub(crate) fn is_small_life(piece: &Piece) -> bool {
    matches!(&piece.what, PieceWhat::Person { .. } | PieceWhat::Field(FieldPart::Row { .. }))
}

/// The light a street lamp throws on the ground: how wide, and its ink. Oil is a small warm
/// spot, gas wider and yellower, electric light the widest and whitest.
pub(crate) fn lamp(piece: &Piece) -> Option<(f32, [f32; 3])> {
    match &piece.what {
        PieceWhat::Way(WayPart::Lamp { kind }) => Some(lamp_light(*kind)),
        _ => None,
    }
}
/// The same of a lamp of oil, of gas or of electric light.
pub(crate) fn lamp_light(kind: u8) -> (f32, [f32; 3]) {
    match kind {
        0 => (5.0, [1.0, 0.52, 0.20]),
        1 => (7.5, [1.0, 0.72, 0.34]),
        _ => (11.0, [1.0, 0.86, 0.62]),
    }
}
