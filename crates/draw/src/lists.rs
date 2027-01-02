//! What is drawn in one picture: which patches are in view, in what detail each kind of
//! piece, and where everything that moves is just now.
//!
//! Hundreds of patches hold hundreds of kinds of pieces each. Drawn one after another that
//! would be a hundred thousand orders to the card. So all equal pieces of all patches in view
//! are listed together, and each shape is ordered once.

use crate::Quality;
use crate::card::{Card, Growing};
use crate::eye::View;
use crate::patches::{MOVING, OnCard, Patches, Plume, Throws, plumes, raised};
use crate::pieces::{ALL, Pieces, Shape, Thing};
use crate::season::Dress;
use crate::sun::Shade;
use glam::Vec3;
use scene::LARGER;
use scene::season::DUST;

/// One order to the card: a shape, and which part of the list says where it stands.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Order { pub shape: Shape, pub from: u32, pub to: u32 }

/// A stretch of equal things that lie next to one another in the long list of things.
/// `passing`: they belong to a patch that comes or goes just now, or of which only a part is seen.
#[derive(Clone, Copy)]
struct Run { row: u32, detail: u8, first: u32, many: u32, passing: bool, /// Which parts of a plant are there ([`Shape::part`]).
    wears: u8 }

impl Run {
    /// In what order they are drawn, in one number: thousands of them are sorted for each picture, five times over.
    fn turn(&self) -> u64 { (self.passing as u64) << 63 | (self.wears as u64 & 7) << 60 | (self.row as u64 & 0x3FF_FFFF) << 34 | (self.detail as u64 & 3) << 32 | self.first as u64 }
}

struct OnTheMove { row: u32, detail: u8, at: Vec3, round: f32, passing: bool }

pub(crate) struct Lists {
    which: Growing,
    numbers: Vec<u32>,
    runs: Vec<Run>,
    pub plumes: Vec<Plume>,
    moving: Vec<Thing>,
    /// What moves, by its row, for the shadows.
    movers: Vec<OnTheMove>,
    /// The rows of what is not there at this hour.
    away: Vec<u32>,
}

/// The orders of one picture. `which` is the buffer they point into.
#[derive(Default)]
pub(crate) struct Orders {
    /// Patches whose ground is in view.
    pub ground: Vec<usize>,
    /// Patches whose ground is seen wherever none of those lies.
    pub under: Vec<usize>,
    /// What stands and what moves; and the same of patches that come or go just now, or of which only a part
    /// is seen: for each thing the card asks where it stands. That costs more, and nearly always there are none.
    pub pieces: Vec<Order>,
    pub passing: Vec<Order>,
    pub shade_ground: [Vec<usize>; 4],
    /// Of the two wide sheets, those of `shade_ground` that throw all of their shadow, though they are seen in
    /// part as yet.
    pub shade_whole: [Vec<usize>; 4],
    pub shade_pieces: [Vec<Order>; 4],
    pub shade_passing: [Vec<Order>; 4],
    pub chosen: Vec<Order>,
    /// Does anything of it move by itself?
    pub moves: bool,
    /// Is water so near that one sees its light wander?
    pub water: bool,
}

/// From how many dots across a piece is drawn finely, usually, and at all.
const FINE: f32 = 85.0;
const USUAL: f32 = 20.0;
const LEAST: f32 = 0.9;

fn detail(dots: f32) -> Option<usize> {
    if dots > FINE { Some(0) } else if dots > USUAL { Some(1) } else if dots > LEAST { Some(2) } else { None }
}

impl Lists {
    pub fn new(card: &Card) -> Lists {
        Lists {
            which: Growing::new(card, "which", 1 << 16, wgpu::BufferUsages::VERTEX),
            numbers: Vec::new(),
            runs: Vec::new(),
            plumes: Vec::new(),
            moving: Vec::new(),
            movers: Vec::new(), away: Vec::new(),
        }
    }
    pub fn which(&self) -> &wgpu::Buffer { &self.which.buffer }

    #[allow(clippy::too_many_arguments)]
    pub fn gather(
        &mut self,
        card: &Card,
        patches: &Patches,
        pieces: &mut Pieces,
        view: &View,
        shades: Option<&[Shade; 4]>,
        // Sheets that stay as they were in the last picture.
        stays: [bool; 4],
        quality: &Quality,
        seconds: f64,
        // From 0 by day to 1 at night.
        dark: f32,
        chosen: Option<board::Thing>,
        now: u64,
        dress: &Dress,
    ) -> Orders {
        let mut out = Orders::default();
        self.numbers.clear();
        self.away = pieces.away(dark);
        self.plumes.clear();
        self.moving.clear();
        self.movers.clear();
        self.runs.clear();

        for (n, o) in patches.on_card.iter().enumerate().filter(|(_, o)| o.is_shown()) {
            let (middle, round) = o.round(view);
            let in_view = view.sees(middle, round);
            if in_view {
                if o.all > 0 { out.ground.push(n); }
                plumes(o, view, dress, &mut self.plumes);
                self.see(o, view, quality);
                out.water |= o.all > o.ground;
            }
            self.go(o, view, seconds, chosen, in_view, dress);
        }
        out.water &= view.far < 9000.0;
        out.under = patches.under(view);
        out.moves = !self.movers.is_empty();
        patches.things.write(card, patches.moving_at, bytemuck::cast_slice(&self.moving));
        for (k, m) in self.movers.iter().enumerate() {
            self.runs.push(Run { row: m.row, detail: m.detail, first: patches.moving_at + k as u32, many: 1, passing: m.passing, wears: 0 });
        }
        [out.pieces, out.passing] = self.order(pieces, now);

        if let Some(shades) = shades {
            let throws = if patches.on_card.iter().any(|o| o.is_in_part()) { patches.throws() } else { Vec::new() };
            for (i, shade) in shades.iter().enumerate() {
                if stays[i] { continue; }
                self.runs.clear();
                let smaller = &shades[..i];
                for (n, o) in patches.on_card.iter().enumerate().filter(|(_, o)| o.is_shown()) {
                    let (middle, round) = o.round(view);
                    let throws = if i < 2 { Throws::AsSeen } else { throws.get(n).copied().unwrap_or(Throws::AsSeen) };
                    if throws == Throws::Nothing || !shade.wants(view, smaller, middle, round) { continue; }
                    if o.all > 0 { if throws == Throws::Whole { out.shade_whole[i].push(n); } else { out.shade_ground[i].push(n); } }
                    self.throw_shade(o, view, shade, smaller, quality, throws == Throws::Whole);
                }
                // From further off a cart's shadow is not seen.
                if i < 2 {
                    for (k, m) in self.movers.iter().enumerate() {
                        if shade.wants(view, smaller, m.at, m.round) { self.runs.push(Run { row: m.row, detail: m.detail.max(1), first: patches.moving_at + k as u32, many: 1, passing: m.passing, wears: 0 }); }
                    }
                }
                [out.shade_pieces[i], out.shade_passing[i]] = self.order(pieces, now);
            }
        }

        if let Some(of) = chosen {
            self.runs.clear();
            for (row, first) in patches.owned_by(of) { if self.away.binary_search(&row).is_ok() { continue; } self.runs.push(Run { row, detail: 1, first, many: 1, passing: false, wears: ALL }); }
            for (k, m) in self.movers.iter().enumerate() {
                if self.moving[k].spare == 1 { self.runs.push(Run { row: m.row, detail: m.detail, first: patches.moving_at + k as u32, many: 1, passing: false, wears: ALL }); }
            }
            [out.chosen, _] = self.order(pieces, now);
        }
        self.which.write(card, bytemuck::cast_slice(&self.numbers));
        out
    }

    /// The standing things of one patch that are in view and large enough to be seen.
    fn see(&mut self, o: &OnCard, view: &View, quality: &Quality) {
        let corner = o.corner(view);
        let tall = view.hills.max(1.0);
        for g in &o.groups {
            if g.row == u32::MAX || (g.small_life && !quality.grass_and_people) || !o.sees_quarter(g.quarter) || self.away.binary_search(&g.row).is_ok() { continue; }
            let middle = corner + Vec3::new(g.middle.x, g.middle.y * view.hills, g.middle.z);
            let round = g.round * tall;
            if !view.sees(middle, round) { continue; }
            // By how large it looks where it is nearest.
            let nearest = (middle.length() - round).max(view.near);
            if let Some(d) = detail(2.0 * g.looks * view.dots_a_metre(nearest)) {
                self.runs.push(Run { row: g.row, detail: d as u8, first: o.things_at + g.first, many: g.many, passing: o.is_in_part(), wears: g.wears });
            }
        }
    }

    fn throw_shade(&mut self, o: &OnCard, view: &View, shade: &Shade, smaller: &[Shade], quality: &Quality, whole: bool) {
        let corner = o.corner(view);
        let tall = view.hills.max(1.0);
        for g in &o.groups {
            if g.row == u32::MAX || (g.small_life && !quality.grass_and_people) || !(whole || o.sees_quarter(g.quarter)) || self.away.binary_search(&g.row).is_ok() { continue; }
            // A shadow of less than two dots of the map is not worth drawing, and its outline
            // needs no more corners than a middling detail has.
            let dots = 2.0 * g.looks / shade.dot;
            if dots < 2.0 { continue; }
            let middle = corner + Vec3::new(g.middle.x, g.middle.y * view.hills, g.middle.z);
            if !shade.wants(view, smaller, middle, g.round * tall) { continue; }
            self.runs.push(Run { row: g.row, detail: if dots > 24.0 { 1 } else { 2 }, first: o.things_at + g.first, many: g.many, passing: o.is_in_part() && !whole, wears: g.wears });
        }
    }

    /// Whatever moves in one patch, where it is by now.
    fn go(&mut self, o: &OnCard, view: &View, seconds: f64, chosen: Option<board::Thing>, in_view: bool, dress: &Dress) {
        if o.movers.is_empty() || (!in_view && view.far > 4000.0) { return; }
        let corner = o.corner(view);
        // A cart that is less than a dot is no cart.
        let (middle, round) = o.round(view);
        if view.dots_a_metre((middle.length() - round).max(view.near)) * 6.0 * LARGER < LEAST { return; }
        for m in &o.movers {
            let mark = u32::from(chosen == Some(m.of));
            let (moving, movers, plumes, away) = (&mut self.moving, &mut self.movers, &mut self.plumes, &self.away);
            m.now(seconds, view.hills, o.slot, |n, row, mut thing| {
                if row == u32::MAX || moving.len() as u32 >= MOVING || away.binary_search(&row).is_ok() { return; }
                let much = o.much_at(thing.at[0] / o.patch.wide_m, thing.at[2] / o.patch.wide_m);
                if much <= 0.0 { return; }
                let at = corner + Vec3::new(thing.at[0], thing.at[1] * view.hills, thing.at[2]);
                let own = 9.0 * thing.size[0];
                let dots = own * view.dots_a_metre(at.length());
                let Some(d) = detail(dots) else { return };
                if !view.sees(at, own * 4.0) && view.far > 1500.0 { return; }
                // Its dust is seen as long as the cart is more than a few dots.
                let dust = if n == 0 && m.dust > 0.02 && in_view && dots > 7.0 { m.dust * dress.at([o.patch.from[0] + thing.at[0] as f64, o.patch.from[1] - thing.at[2] as f64], DUST) } else { 0.0 };
                if dust > 0.02 {
                    let way = thing.turn + std::f32::consts::FRAC_PI_2;
                    plumes.push(raised(at, Vec3::new(way.cos(), 0.0, -way.sin()) * m.pace(), dust, thing.size[0] / LARGER, (thing.more >> 16 & 0xFF) as f32 / 255.0, 1.0 - much));
                }
                thing.spare = mark;
                moving.push(thing);
                movers.push(OnTheMove { row, detail: d as u8, at, round: own, passing: o.is_in_part() });
            });
        }
    }

    /// Puts equal shapes together and writes down whose turn it is: first of what is there, then of what
    /// comes or goes.
    fn order(&mut self, pieces: &mut Pieces, now: u64) -> [Vec<Order>; 2] {
        self.runs.sort_unstable_by_key(Run::turn);
        let mut out = [Vec::new(), Vec::new()];
        let mut last: Option<(u32, u8, bool, u8, Option<Shape>)> = None;
        for r in &self.runs {
            let orders: &mut Vec<Order> = &mut out[r.passing as usize];
            let same = last.is_some_and(|l| (l.0, l.1, l.2, l.3) == (r.row, r.detail, r.passing, r.wears));
            if !same {
                let shape = pieces.shape(r.row, r.detail as usize, now).map(|s| s.1.part(r.wears)).filter(|s| s.corners > 0);
                last = Some((r.row, r.detail, r.passing, r.wears, shape));
                if let Some(shape) = shape {
                    let at = self.numbers.len() as u32;
                    orders.push(Order { shape, from: at, to: at });
                }
            }
            if last.is_some_and(|l| l.4.is_none()) { continue; }
            self.numbers.extend(r.first..r.first + r.many);
            if let Some(o) = orders.last_mut() { o.to = self.numbers.len() as u32; }
        }
        out
    }
}
