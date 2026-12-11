//! Deposit types and a generic world's endowment of them: ore by type, grade and
//! depth, scaled from crustal abundance by the rule stated in
//! `data/deposits.toml` (stage 2s replaces this with deposits read from the
//! planet).

use serde::Deserialize;

use crate::elements::Elements;
use crate::minerals::Minerals;
use crate::world::World;

#[derive(Clone, Debug, Deserialize)]
pub struct DepositType {
    pub name: String,
    pub method: String,
    pub depth_m: [f64; 2],
    pub tonnage_mt: f64,
    pub element: String,
    pub share: f64,
    pub minerals: Vec<(String, f64)>,
    pub gangue: Vec<(String, f64)>,
    #[serde(default)]
    pub water: f64,
    #[serde(default)]
    pub src: String,
    #[serde(default)]
    pub note: String,
}

#[derive(Deserialize)]
pub struct DepositFile {
    #[serde(default)]
    pub deposit: Vec<DepositType>,
}

/// The three grades and their names: a multiple of the typical grade, and the share of the
/// type's metal at that grade (tonnage above a grade varies as the grade to the power -2).
pub const GRADES: [(&str, f64, f64); 3] = [("rich", 2.0, 0.125), ("typical", 1.0, 0.25), ("lean", 0.4, 0.625)];

/// The bands of depth, m: a deposit type is cut into those its range overlaps.
pub const DEPTHS: [(f64, f64); 5] = [(0.0, 100.0), (100.0, 500.0), (500.0, 1500.0), (1500.0, 3000.0), (3000.0, 6000.0)];

/// One ore: a deposit type at a grade and a band of depth.
#[derive(Clone, Debug)]
pub struct Ore {
    pub deposit: usize,
    pub name: String,
    pub grade: &'static str,
    /// the middle of the band's overlap with the type's range, m
    pub depth_m: f64,
    /// (mineral, weight fraction), the valuable minerals first
    pub minerals: Vec<(usize, f64)>,
    /// how many of `minerals` are the valuable ones
    pub n_valuable: usize,
    /// the world's endowment of this ore, tonnes; None where it is taken as unbounded
    pub tonnes: Option<f64>,
    /// the mass fraction of the type's element in the ore
    pub grade_frac: f64,
}

/// Every ore of every type in a world.
pub fn ores(types: &[DepositType], mins: &Minerals, el: &Elements, w: &World) -> Vec<Ore> {
    let mut out = Vec::new();
    for (di, d) in types.iter().enumerate() {
        let ei = el.idx(&d.element);
        let bands: Vec<(f64, f64)> = if d.depth_m[1] <= d.depth_m[0] {
            vec![(d.depth_m[0], 0.0)]
        } else {
            DEPTHS
                .iter()
                .filter_map(|&(a, b)| {
                    let lo = a.max(d.depth_m[0]);
                    let hi = b.min(d.depth_m[1]);
                    if hi > lo { Some(((lo + hi) / 2.0, hi - lo)) } else { None }
                })
                .collect()
        };
        let val0: f64 = d.minerals.iter().map(|m| m.1).sum();
        for &(gname, gmul, gshare) in GRADES.iter() {
            // the valuable minerals scaled, never past nine tenths of the rock
            let k = (gmul).min(0.9 / val0.max(1e-12));
            let val: Vec<(usize, f64)> = d.minerals.iter().map(|(n, f)| (mins.idx(n), f * k)).collect();
            let vsum: f64 = val.iter().map(|v| v.1).sum();
            let gsum: f64 = d.gangue.iter().map(|g| g.1).sum();
            let mut list = val.clone();
            for (n, f) in &d.gangue {
                list.push((mins.idx(n), f / gsum * (1.0 - vsum)));
            }
            // the element's mass fraction in the ore
            let grade_frac: f64 = list.iter().map(|&(m, f)| {
                let mm = &mins.list[m];
                f * mm.atoms[ei] * el.list[ei].mass / 1000.0 / mm.molar_kg
            }).sum();
            for &(depth, thick) in &bands {
                let tonnes = if d.share <= 0.0 || thick <= 0.0 {
                    None
                } else {
                    let crust_t = w.land_km2 * 1e6 * thick * 2.7;
                    let metal = crust_t * el.list[ei].crust_ppm * 1e-6 * w.abundance_factor(&d.element) * d.share * gshare;
                    Some(metal / grade_frac.max(1e-30))
                };
                out.push(Ore {
                    deposit: di,
                    name: if bands.len() > 1 { format!("{} ore, {}, {:.0} m", d.name, gname, depth) } else { format!("{} ore, {}", d.name, gname) },
                    grade: gname,
                    depth_m: depth,
                    minerals: list.clone(),
                    n_valuable: val.len(),
                    tonnes,
                    grade_frac,
                });
            }
        }
    }
    out
}
