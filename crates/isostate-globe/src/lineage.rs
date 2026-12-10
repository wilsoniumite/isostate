//! The realms of the living things, from the planet's own history (Pink 4,
//! Lexi, 9 December 2026: "see if you can find a way to remove realms by using
//! more values in the core generation"; Stella's suggestion to Lexi,
//! docs/backlog/for-lexi.md, 7: "Living things from the planet's own history").
//!
//! On the Earth the realms are the land as it lay about a hundred million years
//! ago, carried to where it is now: the Americas apart from Africa and from each
//! other, India on its own, Australia with Antarctica, Eurasia and North America
//! across a narrow sea. What lives on a piece of land is what came down on it,
//! changed while it was apart, and the realms' borders are where land long apart
//! has come together, as Wallace's line is. So here a cell's realm is the piece of
//! land its crust was part of `REALM_MYR` ago (`Planet::mass`), and its region,
//! within it, the piece of `REGION_MYR` ago: nothing is set by hand, and a
//! planet's realms are its own. Land that lay under the sea then takes the realm
//! of the land it rose on or was joined to first, by the most of its area, and so
//! does land of a piece too small to keep its own (`REALM_SHARE`); land never
//! joined to a realm's, islands of new crust far out, is the islands' realm, as
//! the Pacific's islands are on the Earth.
//!
//! Each region keeps a few of its climates (`SAMPLES`), so that what reads the
//! realms (the viewer's catalogue) can tell which living things of the Earth's
//! would grow on its land, and so stand for its own.
//!
//! The planet is not changed: this reads its records.

use std::collections::BTreeMap;

use crate::plates::Planet;

/// A cell with no realm: under the sea today.
pub const NONE: u32 = u32::MAX;

/// How long ago the land lay as it is to be the realms, Myr.
pub const REALM_MYR: f64 = 100.0;

/// How long ago the land lay as it is to be the regions within them, Myr.
pub const REGION_MYR: f64 = 50.0;

/// How much of the land of its time a piece is to hold to be a realm, and a
/// region: a smaller piece's living things are those of the land it is joined
/// to after, as an island's are its continent's. The Earth's smallest realms
/// hold about a twentieth of its land, and Madagascar, a region, a two-hundredth.
pub const REALM_SHARE: f64 = 0.03;
pub const REGION_SHARE: f64 = 0.005;

/// How much of the smaller realm's land of an era is to lie on pieces with the
/// other's for the two to count as joined then: a strip of coast or a few
/// islands' worth that came along with a realm's land does not make its living
/// things the other's.
pub const JOINED_SHARE: f64 = 0.25;

/// How many climates each region keeps (`Region::samples`), spread over its
/// land.
pub const SAMPLES: usize = 16;

/// One realm: where it lies today, and its history with the others.
#[derive(Clone, Debug, PartialEq)]
pub struct Realm {
    /// Its land today, km².
    pub area_km2: f64,
    /// Its land's mean latitude today, degrees north, by area.
    pub lat_deg: f64,
    /// The era whose land it is, and that land's number then (`Planet::mass`):
    /// none for the islands' realm, the land that was never part of one.
    pub era: Option<usize>,
    pub mass: u32,
}

/// One region of a realm: its land today and some of its climates.
#[derive(Clone, Debug, PartialEq)]
pub struct Region {
    /// The realm it is of.
    pub realm: u32,
    /// Its land today, km².
    pub area_km2: f64,
    /// Climates of its land, `SAMPLES` or as many cells as it has, spread over it.
    pub samples: Vec<Sample>,
}

/// The climate of a cell of land today: its latitude, and its months' warmth,
/// at its own height, and rain (`climate::Climate`, January first).
#[derive(Clone, Debug, PartialEq)]
pub struct Sample {
    pub lat_deg: f32,
    pub temp_c: [f32; 12],
    pub rain_mm: [f32; 12],
}

/// The planet's realms and regions.
#[derive(Clone, Debug, PartialEq)]
pub struct Realms {
    /// Each cell's realm and region, `NONE` for a cell under the sea today.
    pub realm: Vec<u32>,
    pub region: Vec<u32>,
    /// The realms, the largest first, and the regions.
    pub realms: Vec<Realm>,
    pub regions: Vec<Region>,
    /// For each two realms, the eras at whose end they were joined: at least
    /// `JOINED_SHARE` of the smaller's land then on pieces with the other's
    /// (bit `k` for era `k`, the last today), `joined[a * n + b]`; and for a
    /// realm with itself, the eras it had land at.
    pub joined: Vec<u32>,
}

/// Each land cell's piece of land at era `k0`, where that piece held `share` of
/// the land then or more; or else the first piece after it that its crust was
/// part of that holds land of such a piece, by the most area; or else the
/// islands' (the last key, era `e`): numbered from 0 in the order first met,
/// and `NONE` under the sea today.
fn pieces(p: &Planet, k0: usize, share: f64) -> (Vec<u32>, Vec<(usize, u32)>) {
    let e = p.settings.eras;
    let n = p.grid.cells();
    let land: Vec<bool> = p.height_m.iter().map(|&h| h > 0.0).collect();
    let mut out = vec![NONE; n];
    let mut keys: Vec<(usize, u32)> = Vec::new();
    let mut ids: BTreeMap<(usize, u32), u32> = BTreeMap::new();
    let mut id_of = |key: (usize, u32), keys: &mut Vec<(usize, u32)>| {
        *ids.entry(key).or_insert_with(|| {
            keys.push(key);
            keys.len() as u32 - 1
        })
    };
    // the pieces of era k0 and their land then, as much of it as is still on the planet
    let mut then: BTreeMap<u32, f64> = BTreeMap::new();
    for c in 0..n {
        let m = p.mass[c * e + k0];
        if m != NONE {
            *then.entry(m).or_default() += p.grid.area_km2(c);
        }
    }
    let all: f64 = then.values().sum();
    for c in 0..n {
        let m = p.mass[c * e + k0];
        if land[c] && m != NONE && then[&m] >= share * all {
            out[c] = id_of((k0, m), &mut keys);
        }
    }
    for k in k0 + 1..e {
        // what each piece of era k holds already, by area
        let mut held: BTreeMap<u32, BTreeMap<u32, f64>> = BTreeMap::new();
        for c in 0..n {
            let m = p.mass[c * e + k];
            if land[c] && out[c] != NONE && m != NONE {
                *held.entry(m).or_default().entry(out[c]).or_default() += p.grid.area_km2(c);
            }
        }
        for c in 0..n {
            let m = p.mass[c * e + k];
            if !land[c] || out[c] != NONE || m == NONE {
                continue;
            }
            if let Some(by) = held.get(&m) {
                out[c] = by.iter().fold((NONE, -1.0), |best, (&id, &a)| if a > best.1 { (id, a) } else { best }).0;
            }
        }
    }
    // the land never part of such a piece: the islands'
    for c in 0..n {
        if land[c] && out[c] == NONE {
            out[c] = id_of((e, 0), &mut keys);
        }
    }
    (out, keys)
}

impl Realms {
    /// The realms and regions of planet `p`: its land as it lay `realm_myr` and
    /// `region_myr` ago (the nearest era's end).
    pub fn of(p: &Planet, realm_myr: f64, region_myr: f64) -> Realms {
        let e = p.settings.eras;
        let n = p.grid.cells();
        let era_of = |myr: f64| (e - 1).saturating_sub((myr / p.settings.era_myr).round() as usize);
        let (raw, keys) = pieces(p, era_of(realm_myr), REALM_SHARE);
        // the realms, the largest first
        let mut area = vec![0.0f64; keys.len()];
        let mut lat = vec![0.0f64; keys.len()];
        for c in 0..n {
            if raw[c] != NONE {
                let a = p.grid.area_km2(c);
                area[raw[c] as usize] += a;
                lat[raw[c] as usize] += a * p.grid.centre(c)[2].clamp(-1.0, 1.0).asin().to_degrees();
            }
        }
        let mut order: Vec<usize> = (0..keys.len()).collect();
        order.sort_by(|&a, &b| area[b].total_cmp(&area[a]).then(a.cmp(&b)));
        let mut rank = vec![0u32; keys.len()];
        for (r, &i) in order.iter().enumerate() {
            rank[i] = r as u32;
        }
        let realm: Vec<u32> = raw.iter().map(|&r| if r == NONE { NONE } else { rank[r as usize] }).collect();
        let realms: Vec<Realm> = order.iter().map(|&i| Realm { area_km2: area[i], lat_deg: lat[i] / area[i].max(1e-9), era: (keys[i].0 < e).then_some(keys[i].0), mass: keys[i].1 }).collect();
        // the regions: the pieces of the later era, each within one realm
        let (raw_region, _) = pieces(p, era_of(region_myr), REGION_SHARE);
        let mut region_ids: BTreeMap<(u32, u32), u32> = BTreeMap::new();
        let mut regions: Vec<Region> = Vec::new();
        let mut cells: Vec<Vec<usize>> = Vec::new();
        let region: Vec<u32> = (0..n)
            .map(|c| {
                if realm[c] == NONE {
                    return NONE;
                }
                let g = *region_ids.entry((realm[c], raw_region[c])).or_insert_with(|| {
                    regions.push(Region { realm: realm[c], area_km2: 0.0, samples: Vec::new() });
                    cells.push(Vec::new());
                    regions.len() as u32 - 1
                });
                regions[g as usize].area_km2 += p.grid.area_km2(c);
                cells[g as usize].push(c);
                g
            })
            .collect();
        // each region's climates, at cells spread through it in the grid's order
        let clim = &p.climate;
        let lapse = p.settings.climate.lapse_c_km as f32 / 1000.0;
        for (g, cs) in regions.iter_mut().zip(&cells) {
            let k = SAMPLES.min(cs.len());
            g.samples = (0..k)
                .map(|i| {
                    let c = cs[(2 * i + 1) * cs.len() / (2 * k)];
                    let at = p.grid.centre(c);
                    let q = clim.grid.cell_of(at);
                    let up = (p.height_m[c].max(0.0) - clim.height_m[q].max(0.0)) * lapse;
                    Sample { lat_deg: at[2].clamp(-1.0, 1.0).asin().to_degrees() as f32, temp_c: std::array::from_fn(|m| clim.temp_c[m][q] - up), rain_mm: std::array::from_fn(|m| clim.rain_mm[m][q]) }
                })
                .collect();
        }
        // which eras each two realms were joined at: each realm's land on each
        // piece of the era, and of two realms, the land of the smaller's that
        // lay with as much of the other's
        let r = realms.len();
        let mut joined = vec![0u32; r * r];
        for k in 0..e.min(32) {
            let mut on: BTreeMap<u32, Vec<f64>> = BTreeMap::new();
            let mut then = vec![0.0f64; r];
            for c in 0..n {
                let m = p.mass[c * e + k];
                if realm[c] != NONE && m != NONE {
                    let a = p.grid.area_km2(c);
                    on.entry(m).or_insert_with(|| vec![0.0; r])[realm[c] as usize] += a;
                    then[realm[c] as usize] += a;
                }
            }
            for a in 0..r {
                for b in 0..r {
                    let shared: f64 = on.values().map(|by| by[a].min(by[b])).sum();
                    if then[a] > 0.0 && then[b] > 0.0 && shared >= JOINED_SHARE * then[a].min(then[b]) {
                        joined[a * r + b] |= 1 << k;
                    }
                }
            }
        }
        Realms { realm, region, realms, regions, joined }
    }

    /// Whether realms `a` and `b` were joined at the end of era `k`, or for
    /// `a == b`, whether it had land then.
    pub fn joined_at(&self, a: usize, b: usize, k: usize) -> bool {
        self.joined[a * self.realms.len() + b] >> k & 1 == 1
    }
}
