//! Stage 2s: sites in a played area. Thirty to a hundred places where works
//! may stand, chosen from the land as a prospector, a harbour master, a
//! millwright and a farmer would choose them, each with the land nearest it
//! (by the cost of hauling, not as the crow flies) as its district:
//!
//! - **Deposits.** The cells richest in some deposit, against that deposit's
//!   own average, at least 12 km apart.
//! - **Harbours.** Coastal cells where the largest rivers meet the sea, at
//!   least 20 km apart.
//! - **Power.** The cells whose rivers fall with the most water (discharge
//!   times fall), at least 12 km apart.
//! - **Towns to be.** The cells with the best farmland within 10 km (warm
//!   enough, wet enough, low and gentle), at least 15 km apart.
//! - The rest spread over the land, each as far as can be from the others.
//!
//! Each site has its district's deposits (by type and band of depth), its land
//! by climate (farmland and forest, hectares), its water power (the fall of its
//! rivers, a share of it usable by weirs and races), whether it is a harbour,
//! and a stand-in for its people: 135,000 people, as on the game's settled
//! island, shared among the sites by their farmland's yield.

use crate::haul::{self, Course, Haulage, Mode};
use crate::sites_land::{CellDeposit, Land};
use crate::Data;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    Deposit,
    Harbour,
    Power,
    Town,
    Spread,
}

impl Why {
    pub fn name(self) -> &'static str {
        match self {
            Why::Deposit => "deposit",
            Why::Harbour => "harbour",
            Why::Power => "power",
            Why::Town => "town",
            Why::Spread => "spread",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Site {
    pub cell: usize,
    pub why: Why,
    /// The district's cells.
    pub cells: Vec<u32>,
    pub land_km2: f64,
    pub farm_ha: f64,
    pub forest_ha: f64,
    /// The usable fall of water, tonne-metres a year (stage 1's unit for falling water).
    pub fall_tm: f64,
    /// The cell where a ship ties up, if the district touches the sea.
    pub harbour: Option<usize>,
    pub people: f64,
    /// (type, band, depth m, intensity × rock t, permeability)
    pub deposits: Vec<CellDeposit>,
    pub height_m: f64,
    pub rain_mm: f64,
}

/// A link between two sites, by land or by sea, with its course.
#[derive(Clone, Debug)]
pub struct Link {
    pub a: usize,
    pub b: usize,
    pub course: Course,
    /// For the railway, its own course (a train climbs at a fiftieth of a cart's grade).
    pub rail: Option<Course>,
}

pub struct Sites {
    pub sites: Vec<Site>,
    pub links: Vec<Link>,
    /// Each land cell's site.
    pub owner: Vec<u32>,
}

/// The share of a cell's land that grows trees, and the share good for farms, by its climate
/// (Köppen class) and height: stated round numbers by biome.
pub fn land_shares(koppen: u8, height_m: f32, t_ann: f32, rain: f32) -> (f64, f64) {
    use isostate_globe::Koppen;
    let k = Koppen::ALL.get(koppen as usize).copied().unwrap_or(Koppen::ET);
    use Koppen::*;
    // the globe's biomes by class (climate.rs, `Biome::of`): rainforest, temperate and boreal forest,
    // savanna, scrub, steppe, desert, tundra
    let forest: f64 = match k {
        Af | Am => 0.9,
        Cwa | Cwb | Cwc | Cfa | Cfb | Cfc | Dwa | Dwb | Dfa | Dfb => 0.7,
        Dsc | Dsd | Dwc | Dwd | Dfc | Dfd => 0.7,
        Aw => 0.3,
        Csa | Csb | Csc | Dsa | Dsb => 0.35,
        BSh | BSk => 0.05,
        _ => 0.0,
    };
    let high = (1.0 - (height_m as f64 - 400.0).max(0.0) / 1600.0).clamp(0.0, 1.0);
    let warm = ((t_ann as f64 - 2.0) / 10.0).clamp(0.0, 1.0);
    let wet = ((rain as f64 - 250.0) / 450.0).clamp(0.0, 1.0);
    let farm = 0.5 * high * warm * wet;
    (forest * (1.0 - farm), farm)
}

fn far_enough(chosen: &[(usize, Why)], land: &Land, c: usize, km: f64) -> bool {
    let (x, y) = land.xy(c);
    chosen.iter().all(|&(o, _)| {
        let (ox, oy) = land.xy(o);
        (x - ox).hypot(y - oy) >= km
    })
}

/// The sites of an area: `n` of them, about two fifths at deposits, an eighth harbours, a tenth at
/// power, a fifth towns to be, the rest spread.
pub fn place(d: &Data, land: &Land, ks: &[f64], n: usize, haul: &Haulage) -> Sites {
    let nc = land.cells();
    let inner = |c: usize| {
        let (x, y) = (c % land.w, c / land.w);
        x >= 1 && y >= 1 && x + 1 < land.w && y + 1 < land.h && land.is_land(c)
    };
    // a deposit's richness against its own type's average: the type's metal over what stage 1's
    // share gives a cell's area
    let cell_km2 = land.cell_km * land.cell_km;
    let avg: Vec<f64> = d.deposits.iter().map(|t| crate::crust::target_metal_t(d, t, cell_km2).max(1e-12)).collect();
    let rich: Vec<f64> = (0..nc)
        .map(|c| {
            if !inner(c) {
                return 0.0;
            }
            let mut by_ty = std::collections::HashMap::new();
            for e in &land.deposits[c] {
                *by_ty.entry(e.ty).or_insert(0.0) += e.xvol_t * ks[e.ty as usize] * d.world.abundance_factor(&d.deposits[e.ty as usize].element);
            }
            // the bulk rocks lie everywhere: they never make a place a mine's site
            by_ty.iter().filter(|(t, _)| crate::crust::family(&d.deposits[**t as usize]) != 12).map(|(t, m)| m / avg[*t as usize]).fold(0.0, f64::max)
        })
        .collect();
    let coastal = |c: usize| -> bool {
        let (x, y) = ((c % land.w) as i64, (c / land.w) as i64);
        land.is_land(c)
            && [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|(dx, dy)| {
                let (nx, ny) = (x + dx, y + dy);
                nx >= 0 && ny >= 0 && (nx as usize) < land.w && (ny as usize) < land.h && land.sea[ny as usize * land.w + nx as usize] >= 0.5
            })
    };
    let farm: Vec<f64> = (0..nc)
        .map(|c| if land.is_land(c) { land_shares(land.koppen[c], land.ground_m[c], land.t_ann_c[c], land.rain_mm[c]).1 } else { 0.0 })
        .collect();
    // farmland within 10 km
    let r = (10.0 / land.cell_km).round() as i64;
    let farm10: Vec<f64> = (0..nc)
        .map(|c| {
            if !inner(c) {
                return 0.0;
            }
            let (x, y) = ((c % land.w) as i64, (c / land.w) as i64);
            let mut s = 0.0;
            for dy in -r..=r {
                for dx in -r..=r {
                    let (nx, ny) = (x + dx, y + dy);
                    if dx * dx + dy * dy <= r * r && nx >= 0 && ny >= 0 && (nx as usize) < land.w && (ny as usize) < land.h {
                        s += farm[ny as usize * land.w + nx as usize];
                    }
                }
            }
            s
        })
        .collect();
    let mut chosen: Vec<(usize, Why)> = Vec::new();
    let pick = |score: &dyn Fn(usize) -> f64, why: Why, k: usize, km: f64, chosen: &mut Vec<(usize, Why)>| {
        let mut order: Vec<usize> = (0..nc).filter(|&c| inner(c) && score(c) > 0.0).collect();
        order.sort_by(|&a, &b| score(b).total_cmp(&score(a)).then(a.cmp(&b)));
        let mut got = 0;
        for c in order {
            if got >= k {
                break;
            }
            if far_enough(chosen, land, c, km) {
                chosen.push((c, why));
                got += 1;
            }
        }
    };
    let n_dep = n * 2 / 5;
    let n_harb = (n / 8).max(2);
    let n_pow = (n / 10).max(2);
    let n_town = n / 5;
    pick(&|c| if coastal(c) { 1.0 + land.q_max[c] as f64 + farm10[c] } else { 0.0 }, Why::Harbour, n_harb, 20.0, &mut chosen);
    pick(&|c| farm10[c], Why::Town, n_town, 15.0, &mut chosen);
    pick(&|c| rich[c], Why::Deposit, n_dep, 12.0, &mut chosen);
    pick(&|c| land.qh[c] as f64, Why::Power, n_pow, 12.0, &mut chosen);
    // the rest: each as far as can be from those chosen
    while chosen.len() < n {
        let best = (0..nc)
            .filter(|&c| inner(c))
            .map(|c| {
                let (x, y) = land.xy(c);
                let d = chosen.iter().map(|&(o, _)| {
                    let (ox, oy) = land.xy(o);
                    (x - ox).hypot(y - oy)
                }).fold(f64::INFINITY, f64::min);
                (d, c)
            })
            .max_by(|a, b| a.0.total_cmp(&b.0).then(b.1.cmp(&a.1)));
        match best {
            Some((dist, c)) if dist > 4.0 => chosen.push((c, Why::Spread)),
            _ => break,
        }
    }
    // the districts: each land cell to the site nearest by the pack animal's cost
    let mut owner = vec![u32::MAX; nc];
    let mut best = vec![f64::INFINITY; nc];
    let searches: Vec<(Vec<f64>, Vec<u32>)> = {
        use rayon::prelude::*;
        chosen.par_iter().map(|&(c, _)| haul::search(land, c, false, 0.094, haul.climb)).collect()
    };
    for (s, (dist, _)) in searches.iter().enumerate() {
        for c in 0..nc {
            if dist[c] < best[c] {
                best[c] = dist[c];
                owner[c] = s as u32;
            }
        }
    }
    let usable_fall = 0.3;
    let year_s = 365.25 * 86400.0;
    let mut sites: Vec<Site> = chosen
        .iter()
        .map(|&(c, why)| Site { cell: c, why, cells: Vec::new(), land_km2: 0.0, farm_ha: 0.0, forest_ha: 0.0, fall_tm: 0.0, harbour: None, people: 0.0, deposits: Vec::new(), height_m: land.ground_m[c] as f64, rain_mm: land.rain_mm[c] as f64 })
        .collect();
    let mut yield_ = vec![0.0; sites.len()];
    for c in 0..nc {
        let o = owner[c];
        if o == u32::MAX {
            continue;
        }
        let s = &mut sites[o as usize];
        s.cells.push(c as u32);
        s.land_km2 += cell_km2;
        let (fo, fa) = land_shares(land.koppen[c], land.ground_m[c], land.t_ann_c[c], land.rain_mm[c]);
        s.forest_ha += fo * cell_km2 * 100.0;
        s.farm_ha += fa * cell_km2 * 100.0;
        yield_[o as usize] += fa * cell_km2;
        s.fall_tm += land.qh[c] as f64 * usable_fall * year_s;
        if s.harbour.is_none() && coastal(c) {
            s.harbour = Some(c);
        }
        for e in &land.deposits[c] {
            if let Some(x) = s.deposits.iter_mut().find(|x| x.ty == e.ty && x.band == e.band) {
                let tot = x.xvol_t + e.xvol_t;
                x.depth_m = ((x.depth_m as f64 * x.xvol_t + e.depth_m as f64 * e.xvol_t) / tot) as f32;
                x.perm = ((x.perm as f64 * x.xvol_t + e.perm as f64 * e.xvol_t) / tot) as f32;
                x.xvol_t = tot;
            } else {
                s.deposits.push(*e);
            }
        }
    }
    // a harbour site ties up at its own cell if coastal, else at its district's nearest coast
    for s in sites.iter_mut() {
        if coastal(s.cell) {
            s.harbour = Some(s.cell);
        }
    }
    let total: f64 = yield_.iter().sum::<f64>().max(1e-9);
    for (s, y) in sites.iter_mut().zip(&yield_) {
        s.people = 135_000.0 * y / total;
    }
    // the links: sites whose districts touch, by land; harbours within 150 km by sea
    let mut pairs = std::collections::BTreeSet::new();
    for c in 0..nc {
        let a = owner[c];
        if a == u32::MAX {
            continue;
        }
        let (x, y) = (c % land.w, c / land.w);
        for (dx, dy) in [(1usize, 0usize), (0, 1), (1, 1)] {
            let (nx, ny) = (x + dx, y + dy);
            if nx < land.w && ny < land.h {
                let b = owner[ny * land.w + nx];
                if b != u32::MAX && b != a {
                    pairs.insert((a.min(b) as usize, a.max(b) as usize));
                }
            }
        }
    }
    let mut links = Vec::new();
    let rail_on = haul.modes.contains(&Mode::Rail);
    for &(a, b) in &pairs {
        let (_, prev) = &searches[a];
        // the search above is the pack animal's; the cart and the canal share its course
        if let Some(course) = haul::trace(land, prev, sites[a].cell, sites[b].cell, false) {
            let rail = if rail_on {
                let (_, rp) = haul::search(land, sites[a].cell, false, 0.002, haul.climb);
                haul::trace(land, &rp, sites[a].cell, sites[b].cell, false)
            } else {
                None
            };
            links.push(Link { a, b, course, rail });
        }
    }
    if haul.modes.contains(&Mode::Sea) {
        let harbours: Vec<(usize, usize)> = sites.iter().enumerate().filter_map(|(i, s)| s.harbour.map(|h| (i, h))).collect();
        for (k, &(a, ha)) in harbours.iter().enumerate() {
            // the sea next to the harbour
            let Some(start) = sea_next(land, ha) else { continue };
            let (dist, prev) = haul::search(land, start, true, 1.0, false);
            for &(b, hb) in &harbours[k + 1..] {
                let Some(end) = sea_next(land, hb) else { continue };
                if dist[end] <= 150.0 {
                    if let Some(mut c) = haul::trace(land, &prev, start, end, true) {
                        c.length_km += 2.0 * land.cell_km / 2.0;
                        links.push(Link { a, b, course: c, rail: None });
                    }
                }
            }
        }
    }
    Sites { sites, links, owner }
}

fn sea_next(land: &Land, c: usize) -> Option<usize> {
    let (x, y) = ((c % land.w) as i64, (c / land.w) as i64);
    for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
        let (nx, ny) = (x + dx, y + dy);
        if nx >= 0 && ny >= 0 && (nx as usize) < land.w && (ny as usize) < land.h {
            let k = ny as usize * land.w + nx as usize;
            if land.sea[k] >= 0.5 {
                return Some(k);
            }
        }
    }
    None
}
