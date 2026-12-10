//! Stage 2s: the played area as the sites read it. The area the game takes on a
//! planet (`isostate_globe::flat::played`, 240 km north to south by 168 east to
//! west) handed over on the core's grid of 2 km cells (`flat::hand_over`), and
//! for each cell what the sites need: its ground and how much of it is sea or
//! lake, its climate, the water power of its rivers (the discharge times the
//! fall, summed over the river's 500 m nodes in the cell), the widest river in
//! it (a bridge's span), and the deposits the crust's rules lay under it, read
//! at four points a cell (1 km apart) so that the strata's boundaries wander as
//! the globe draws them.
//!
//! A `Land` is kept on disk (`save`, `load`) so that the planet, which takes a
//! minute or two to make and wear, is made once for many runs of the sites.

use isostate_globe::flat::{self, Flat};
use isostate_globe::rock::Rich;
use isostate_globe::wear::{Strat, Worn};
use isostate_globe::Planet;
use rayon::prelude::*;

use crate::crust::{self, Types};
use crate::Data;

/// A deposit under a cell: its type, the band of depth (stage 1's `DEPTHS`), the middle of the
/// band's overlap, m, its intensity times its rock, t (the metal is this × the type's k × the
/// element's abundance), and how readily its host rock lets water in, 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CellDeposit {
    pub ty: u16,
    pub band: u8,
    pub depth_m: f32,
    pub xvol_t: f64,
    pub perm: f32,
}

/// The area, cell by cell (row-major, `h` rows of `w`, north up).
#[derive(Clone, Debug, PartialEq)]
pub struct Land {
    pub seed: u64,
    pub radius_km: f64,
    /// The area's middle, degrees north and east.
    pub lat: f64,
    pub lon: f64,
    pub w: usize,
    pub h: usize,
    pub cell_km: f64,
    /// The ground, m against the sea: the mean of the cell's dry nodes (the sea's floor where none).
    pub ground_m: Vec<f32>,
    /// The share of the cell's nodes that are sea, and lake.
    pub sea: Vec<f32>,
    pub lake: Vec<f32>,
    /// The Köppen class (`Koppen as u8`), the year's mean temperature, °C, rain and runoff, mm.
    pub koppen: Vec<u8>,
    pub t_ann_c: Vec<f32>,
    pub rain_mm: Vec<f32>,
    pub runoff_mm: Vec<f32>,
    /// The rivers' water power: Σ over the cell's river nodes of discharge × the fall to the next
    /// node, m³/s × m (× ρ g is watts).
    pub qh: Vec<f32>,
    /// The largest discharge in the cell, m³/s, and the widest river, m.
    pub q_max: Vec<f32>,
    pub river_w_m: Vec<f32>,
    pub deposits: Vec<Vec<CellDeposit>>,
}

/// How readily a rock lets water into a working, 0 to 1 (a stated ranking: karst and sandstone
/// let most in, granite and gneiss least).
pub fn permeability(r: isostate_globe::rock::Rock) -> f32 {
    use isostate_globe::rock::Rock::*;
    match r {
        Limestone | Chalk => 1.0,
        Sandstone | RedBeds | Alluvium | Outwash | Moraine => 0.8,
        CoalMeasures => 0.6,
        Evaporite => 0.1,
        Shale | Slate | Till | Tillite | Loess => 0.2,
        Basalt | Andesite => 0.4,
        Marble | Quartzite | Schist => 0.3,
        Granite | Gneiss => 0.15,
    }
}

impl Land {
    pub fn cells(&self) -> usize {
        self.w * self.h
    }
    pub fn is_land(&self, c: usize) -> bool {
        self.sea[c] < 0.5 && self.lake[c] < 0.5
    }
    /// The cell's middle, km east and north of the north-west corner (x across, y down).
    pub fn xy(&self, c: usize) -> (f64, f64) {
        (((c % self.w) as f64 + 0.5) * self.cell_km, ((c / self.w) as f64 + 0.5) * self.cell_km)
    }

    /// The area handed over from a made and worn planet, its deposits laid.
    pub fn from_planet(d: &Data, p: &Planet, w: &Worn) -> Option<Land> {
        let (area, _) = flat::played(p, w)?;
        let f = flat::hand_over(p, w, &area, &flat::Frame::CORE_GLOBE);
        Some(Land::from_flat(d, p, w, &f))
    }

    pub fn from_flat(d: &Data, p: &Planet, w: &Worn, f: &Flat) -> Land {
        let types = Types::new(d);
        let (cw, ch) = (f.frame.w, f.frame.h);
        let fine = f.frame.fine;
        let n = cw * ch;
        let cell_km = f.frame.cell_m / 1000.0;
        let node_cell = |k: usize| -> usize { (k / f.fw / fine) * cw + (k % f.fw) / fine };
        let mut ground = vec![0.0f64; n];
        let mut dry = vec![0usize; n];
        let mut floor = vec![0.0f64; n];
        let mut sea = vec![0.0f32; n];
        let mut lake = vec![0.0f32; n];
        let mut qh = vec![0.0f32; n];
        let mut qmax = vec![0.0f32; n];
        let per = (fine * fine) as f32;
        for k in 0..f.fw * f.fh {
            let c = node_cell(k);
            if f.sea[k] {
                sea[c] += 1.0 / per;
                floor[c] += f.ground_m[k] as f64;
            } else {
                if f.is_lake(k) {
                    lake[c] += 1.0 / per;
                } else {
                    ground[c] += f.ground_m[k] as f64;
                    dry[c] += 1;
                }
                if f.is_river(k) {
                    qmax[c] = qmax[c].max(f.q[k]);
                    let r = f.rcv[k];
                    if r != isostate_globe::wear::NONE {
                        let drop = (f.surface_m[k] - f.surface_m[r as usize]).max(0.0) as f32;
                        qh[c] += f.q[k] * drop;
                    }
                }
            }
        }
        let ground_m: Vec<f32> = (0..n)
            .map(|c| if dry[c] > 0 { (ground[c] / dry[c] as f64) as f32 } else if sea[c] > 0.0 { (floor[c] / (sea[c] * per) as f64) as f32 } else { 0.0 })
            .collect();
        let mut river_w = vec![0.0f32; n];
        for r in &f.rivers {
            for i in 0..r.x.len() {
                let (x, y) = (r.x[i].floor() as isize, r.y[i].floor() as isize);
                if x >= 0 && y >= 0 && (x as usize) < cw && (y as usize) < ch {
                    let c = y as usize * cw + x as usize;
                    river_w[c] = river_w[c].max(r.width_m[i]);
                }
            }
        }
        // the placers' source: gold and tin within a mine's reach, brought down the rivers node by
        // node (nine tenths kept at each 500 m step), read where the loose cover lies a metre deep
        let nn = f.fw * f.fh;
        let gi = Rich::ALL.iter().position(|&r| r == Rich::Gold).unwrap();
        let ti = Rich::ALL.iter().position(|&r| r == Rich::Tin).unwrap();
        let mut up = vec![[0.0f64; 2]; nn];
        for k in 0..nn {
            up[k] = [f.riches[k][gi] as f64 / 255.0, f.riches[k][ti] as f64 / 255.0];
        }
        for &k in f.order.iter().rev() {
            let k = k as usize;
            let r = f.rcv[k];
            if r != isostate_globe::wear::NONE {
                let v = up[k];
                let t = &mut up[r as usize];
                t[0] += 0.9 * v[0];
                t[1] += 0.9 * v[1];
            }
        }
        let mut placer = vec![[0.0f64; 2]; n];
        let mut placer_n = vec![0usize; n];
        for k in 0..nn {
            if f.sea[k] || f.laid_m[k] < 1.0 {
                continue;
            }
            let c = node_cell(k);
            placer[c][0] += (up[k][0] / 3.0).min(1.0);
            placer[c][1] += (up[k][1] / 3.0).min(1.0);
            placer_n[c] += 1;
        }
        for c in 0..n {
            if placer_n[c] > 0 {
                placer[c][0] /= placer_n[c] as f64;
                placer[c][1] /= placer_n[c] as f64;
            }
        }
        let koppen: Vec<u8> = f.koppen.iter().map(|k| *k as u8).collect();
        let t_ann: Vec<f32> = f.temp_c.iter().map(|m| m.iter().sum::<f32>() / 12.0).collect();
        let rain: Vec<f32> = f.rain_mm.iter().map(|m| m.iter().sum::<f32>()).collect();
        let runoff: Vec<f32> = f.runoff_mm.iter().map(|m| m.iter().sum::<f32>()).collect();
        // the deposits: four points a cell, each a quarter of the cell's area
        let strat = Strat::new(p);
        let sea_km = crust::sea_distance(p, w);
        let deposits: Vec<Vec<CellDeposit>> = (0..n)
            .into_par_iter()
            .map(|c| {
                let (i, j) = (c % cw, c / cw);
                let mut acc: Vec<CellDeposit> = Vec::new();
                if !(sea[c] < 0.5 && lake[c] < 0.5) {
                    return acc;
                }
                for (dx, dy) in [(0.25, 0.25), (0.75, 0.25), (0.25, 0.75), (0.75, 0.75)] {
                    let (fx, fy) = ((i as f64 + dx) * cell_km, (j as f64 + dy) * cell_km);
                    let q = f.point(fx, fy);
                    let pc = p.grid.cell_of(q);
                    let clim = Some((f.koppen[c], t_ann[c], rain[c]));
                    let area = cell_km * cell_km / 4.0;
                    let Some(ctx) = crust::ctx_at(p, w, &strat, pc, q, sea_km[pc], placer[c], area, clim) else { continue };
                    for x in crust::lay(&ctx, &types) {
                        let ty = &d.deposits[x.ty];
                        // the host rock: the bed at the deposit's top
                        let host = ctx.beds.iter().find(|b| b.bot > x.top).map_or(0.3, |b| permeability(b.l.rock));
                        for (band, mid, thick) in crust::in_bands(ty, x.top, x.bot) {
                            let xvol = x.x * thick * area * 1e6 * crust::RHO;
                            if let Some(e) = acc.iter_mut().find(|e| e.ty as usize == x.ty && e.band as usize == band) {
                                let tot = e.xvol_t + xvol;
                                e.depth_m = ((e.depth_m as f64 * e.xvol_t + mid * xvol) / tot) as f32;
                                e.perm = ((e.perm as f64 * e.xvol_t + host as f64 * xvol) / tot) as f32;
                                e.xvol_t = tot;
                            } else {
                                acc.push(CellDeposit { ty: x.ty as u16, band: band as u8, depth_m: mid as f32, xvol_t: xvol, perm: host });
                            }
                        }
                    }
                }
                acc
            })
            .collect();
        Land {
            seed: p.seed,
            radius_km: p.settings.radius_km,
            lat: f.area.lat.to_degrees(),
            lon: f.area.lon.to_degrees(),
            w: cw,
            h: ch,
            cell_km,
            ground_m,
            sea,
            lake,
            koppen,
            t_ann_c: t_ann,
            rain_mm: rain,
            runoff_mm: runoff,
            qh,
            q_max: qmax,
            river_w_m: river_w,
            deposits,
        }
    }

    // ------------------------------------------------------------ kept on disk

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut b = Vec::new();
        b.extend_from_slice(b"MATLAND1");
        b.extend_from_slice(&self.seed.to_le_bytes());
        for v in [self.radius_km, self.lat, self.lon, self.cell_km] {
            b.extend_from_slice(&v.to_le_bytes());
        }
        b.extend_from_slice(&(self.w as u32).to_le_bytes());
        b.extend_from_slice(&(self.h as u32).to_le_bytes());
        for f in [&self.ground_m, &self.sea, &self.lake, &self.t_ann_c, &self.rain_mm, &self.runoff_mm, &self.qh, &self.q_max, &self.river_w_m] {
            for v in f.iter() {
                b.extend_from_slice(&v.to_le_bytes());
            }
        }
        b.extend_from_slice(&self.koppen);
        for list in &self.deposits {
            b.extend_from_slice(&(list.len() as u32).to_le_bytes());
            for e in list {
                b.extend_from_slice(&e.ty.to_le_bytes());
                b.push(e.band);
                b.extend_from_slice(&e.depth_m.to_le_bytes());
                b.extend_from_slice(&e.xvol_t.to_le_bytes());
                b.extend_from_slice(&e.perm.to_le_bytes());
            }
        }
        b
    }

    pub fn from_bytes(b: &[u8]) -> Option<Land> {
        if b.len() < 8 || &b[..8] != b"MATLAND1" {
            return None;
        }
        let mut at = 8usize;
        let mut take = |k: usize| -> Option<&[u8]> {
            let s = b.get(at..at + k)?;
            at += k;
            Some(s)
        };
        let seed = u64::from_le_bytes(take(8)?.try_into().ok()?);
        let mut f64s = [0.0; 4];
        for v in f64s.iter_mut() {
            *v = f64::from_le_bytes(take(8)?.try_into().ok()?);
        }
        let w = u32::from_le_bytes(take(4)?.try_into().ok()?) as usize;
        let h = u32::from_le_bytes(take(4)?.try_into().ok()?) as usize;
        let n = w * h;
        let mut fields: Vec<Vec<f32>> = Vec::new();
        for _ in 0..9 {
            let mut v = Vec::with_capacity(n);
            for _ in 0..n {
                v.push(f32::from_le_bytes(take(4)?.try_into().ok()?));
            }
            fields.push(v);
        }
        let koppen = take(n)?.to_vec();
        let mut deposits = Vec::with_capacity(n);
        for _ in 0..n {
            let k = u32::from_le_bytes(take(4)?.try_into().ok()?) as usize;
            let mut list = Vec::with_capacity(k);
            for _ in 0..k {
                let ty = u16::from_le_bytes(take(2)?.try_into().ok()?);
                let band = take(1)?[0];
                let depth_m = f32::from_le_bytes(take(4)?.try_into().ok()?);
                let xvol_t = f64::from_le_bytes(take(8)?.try_into().ok()?);
                let perm = f32::from_le_bytes(take(4)?.try_into().ok()?);
                list.push(CellDeposit { ty, band, depth_m, xvol_t, perm });
            }
            deposits.push(list);
        }
        let mut it = fields.into_iter();
        Some(Land {
            seed,
            radius_km: f64s[0],
            lat: f64s[1],
            lon: f64s[2],
            cell_km: f64s[3],
            w,
            h,
            ground_m: it.next()?,
            sea: it.next()?,
            lake: it.next()?,
            t_ann_c: it.next()?,
            rain_mm: it.next()?,
            runoff_mm: it.next()?,
            qh: it.next()?,
            q_max: it.next()?,
            river_w_m: it.next()?,
            koppen,
            deposits,
        })
    }
}
