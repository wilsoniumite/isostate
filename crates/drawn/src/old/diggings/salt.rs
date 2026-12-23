//! Salt won from the sea or from brine: pans laid out over flat ground.

use super::parts::{Pen, Stuff, LAYER, LIFT};
use super::{many, scrub, Working, STANDS};
use crate::old::trees::Greenery;
use crate::old::colour::{lerp, shade};
use crate::old::mesh::MeshBuf;
use crate::old::palette::Palette;
use crate::old::scale::STOREY;
use crate::old::site::Site;

/// A saltern to draw.
#[derive(Clone, Copy, Debug)]
pub struct Saltern {
    /// it stands by the sea and takes the sea's water (its cell has a shore;
    /// matter lays the salt ground on every shore); otherwise its brine is pumped from below
    pub shore: bool,
    /// it boils its brine over a fire: only where its card burns a fuel,
    /// which today's does not (its pans dry in the sun)
    pub boiled: bool,
    pub at: Working,
}

/// A pan, from bank to bank, and how many stand side by side.
pub(crate) const PAN: (f32, f32) = (0.043, 0.029);
pub(crate) const ACROSS: usize = 5;

impl Saltern {
    /// How many rows of pans it has laid out.
    pub fn rows(&self) -> usize {
        many(self.at.out, 1_500.0, 2.0, 1, 8)
    }

    /// Half its breadth and half its depth.
    pub fn reach(&self) -> (f32, f32) {
        (ACROSS as f32 * PAN.0 * 0.5 + 0.014, self.rows() as f32 * PAN.1 * 0.5 + 0.055)
    }
}

/// A saltern: rows of shallow pans going from sea green to white as the
/// brine grows strong, white cones of salt raked up beside them, and a store.
/// The oldest row is by the store and new ones are laid out toward the water.
pub fn saltern(solid: &mut MeshBuf, smoke: &mut MeshBuf, green: &mut Greenery, flat: &mut MeshBuf, site: &Site, s: &Saltern, pal: &Palette) {
    let idle = s.at.idle();
    let mut p = Pen { solid, smoke, flat, site: *site, pal, detail: s.at.detail, dead: idle.is_some() };
    let gone = idle.map_or(0.0, |y| (0.16 + y as f32 / 60.0).min(0.94));
    let standing = idle.is_none_or(|y| y <= STANDS);
    let (rows, seed) = (s.rows(), s.at.seed);
    let hw = ACROSS as f32 * PAN.0 * 0.5;
    let (hx, hz) = s.reach();
    let late = s.at.fitted(25.0, 3) >= s.at.learnt.tractor;
    let weeds = *pal.ground.yard_weeds;
    // the pans, from the store out to the water
    let z0 = -hz + 0.052;
    let bank = lerp(if late { *pal.modern.concrete } else { *pal.ground.yard_earth }, weeds, gone);
    for j in 0..rows {
        // two pans in five are thrown together where machines rake them
        let mut i = 0;
        while i < ACROSS {
            let wide = if late && i + 1 < ACROSS { 2 } else { 1 };
            let x0 = -hw + i as f32 * PAN.0;
            let strong = 1.0 - (j as f32 + 0.35 * seed.pick((j * ACROSS + i) as i32)) / rows as f32;
            let strong = if rows == 1 { i as f32 / ACROSS as f32 } else { strong };
            let floor = lerp(*pal.ground.brine, *pal.ground.salt, (strong * 1.15 - 0.15).clamp(0.0, 1.0));
            let (z, x1) = (z0 + j as f32 * PAN.1, x0 + wide as f32 * PAN.0);
            p.pan(x0 + 0.0014, x1 - 0.0014, z + 0.0014, z + PAN.1 - 0.0014, bank, lerp(floor, weeds, gone));
            // salt raked together in the strongest pans
            if idle.is_none() && p.near() && strong > 0.72 {
                for k in 0..3 * wide {
                    let x = x0 + (k as f32 + 0.5) / (3 * wide) as f32 * wide as f32 * PAN.0;
                    p.heap(x, z + PAN.1 * 0.5, 0.0046, 0.0072, seed, *pal.ground.salt, 0.0);
                }
            }
            i += wide;
        }
    }
    let front = z0 + rows as f32 * PAN.1;
    // the channel along the front that fills them
    p.way((-hw, front + 0.004), (hw, front + 0.004), 0.005, LIFT + LAYER, lerp(*pal.water.river, weeds, gone));
    // bushes come up on the banks between the pans
    scrub(green, &p, idle, (0..rows * 3).map(|i| (-hw + PAN.0 * (1 + (i % 3) * 2 - i / 3 % 2) as f32, z0 + PAN.1 * (i / 3) as f32)), seed);
    if !standing {
        if s.at.idle().is_some_and(|y| y < 40) {
            p.ruin(-hw * 0.45, -hz + 0.024, 0.05, 0.021, 0.012, seed, *pal.stone.shed);
        }
        return;
    }
    // the store, and the salt that waits before it
    let stuff = if late { Stuff::Sheet } else { Stuff::Boards };
    let long = 0.044 + 0.0055 * rows as f32;
    p.shed(-hw + long * 0.5, -hz + 0.022, 0.0, long, 0.024, STOREY * if rows > 4 { 1.5 } else { 1.0 }, stuff);
    if idle.is_none() {
        let k = (s.at.out / 4_000.0).cbrt().clamp(0.6, 2.0);
        let r = (0.0125 * k).min(0.021);
        for i in 0..2 {
            p.heap(hw - r - i as f32 * r * 1.7, -hz + 0.023, r, r * 0.95, crate::old::hash::Seed::new(seed.pick(i), 0.4), *pal.ground.salt, 0.0);
        }
        if late && !p.far() {
            // the belt that builds the stack
            let steel = *pal.iron.steelwork;
            p.beam([hw - r - 0.05, 0.004, -hz + 0.023], [hw - r, r * 0.95 + 0.007, -hz + 0.023], 0.003, steel);
            p.beam([hw - r - 0.02, 0.0, -hz + 0.023], [hw - r - 0.02, r * 0.6 + 0.004, -hz + 0.023], 0.0022, shade(steel, 0.8));
        }
    }
    if !s.shore {
        // the brine is drawn up from below: a small timber tower over the pit
        let wood = p.tone(if late { *pal.iron.steelwork } else { *pal.timber.boards });
        p.lattice(hw - 0.012, front + 0.021, 0.0092, 0.0046, 0.046, 0.0024, 3, wood);
        p.boxy(hw - 0.012, front + 0.021, 0.0125, 0.0125, 0.046, 0.0085, wood, shade(*pal.roofs.barn, 1.0));
        p.way((hw - 0.012, front + 0.021), (hw - 0.012, front + 0.004), 0.004, LIFT + LAYER, *pal.ground.brine);
    } else if p.near() {
        // the gate that lets the tide in
        for x in [-0.006, 0.006] {
            p.beam([x, -0.004, front + 0.0085], [x, 0.0135, front + 0.0085], 0.0018, *pal.timber.fence);
        }
        p.beam([-0.007, 0.0125, front + 0.0085], [0.007, 0.0125, front + 0.0085], 0.0016, *pal.timber.fence);
        p.boxy(0.0, front + 0.0085, 0.0102, 0.0012, 0.0, 0.0085, *pal.timber.boards, *pal.timber.boards);
    }
    if s.boiled {
        boiling(&mut p, s, late, hx, -hz + 0.022, -hw + long);
    }
}

/// Where the brine is boiled: a long low house steaming at its ridge, or tall closed vessels.
pub(crate) fn boiling(p: &mut Pen, s: &Saltern, late: bool, _hx: f32, z: f32, from: f32) {
    let pal = p.pal;
    let x = from + 0.031;
    let phase = s.at.seed.pick(9);
    if late {
        let pale = p.tone(*pal.iron.oil_tank);
        for i in 0..3 {
            let x = x - 0.018 + i as f32 * 0.0165;
            p.drum(x, z, 0.0, 0.0064, 0.044, 0.005, pale, shade(pale, 1.1));
        }
        p.steam(x + 0.015, 0.05, z, 0.8, phase);
        p.chimney(x + 0.026, z, 0.07, 0.0042, *pal.modern.concrete, 0.7, phase);
    } else {
        p.shed(x, z, 0.0, 0.044, 0.021, 0.0135, Stuff::Boards);
        p.steam(x - 0.008, 0.02, z, 0.7, phase);
        p.steam(x + 0.01, 0.02, z, 0.6, (phase + 0.4).fract());
        p.chimney(x + 0.0275, z, 0.052, 0.0046, *pal.brick.chimney, 0.8, phase);
    }
}
