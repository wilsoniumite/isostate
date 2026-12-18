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
    /// What the game digs it as (goods.md, piece 4): the deposits one mine of the game works alike, named
    /// for the ore (`data/deposits.toml`'s header says which hold more than one type, and why). A world's
    /// own file may leave it out (its types are matter's alone, and the game never digs them): none then.
    #[serde(default)]
    pub ground: String,
    pub share: f64,
    pub minerals: Vec<(String, f64)>,
    pub gangue: Vec<(String, f64)>,
    #[serde(default)]
    pub water: f64,
    /// The type's metal split by band of depth, where an open source gives it: (the top of a band of
    /// `DEPTHS`, m; that band's share of the type's metal), one pair for each band the range overlaps,
    /// the shares summing to 1. Absent, the metal is spread evenly over each metre of the range. Read
    /// only by `ores`, for the generic endowment: a played area's split is the globe's.
    #[serde(default)]
    pub depth_share: Vec<(f64, f64)>,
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

/// The bands of `DEPTHS` a range overlaps: (the band's index, the middle of the overlap, m, the overlap's
/// thickness, m).
pub fn bands_of(depth_m: [f64; 2]) -> Vec<(usize, f64, f64)> {
    DEPTHS
        .iter()
        .enumerate()
        .filter_map(|(k, &(a, b))| {
            let lo = a.max(depth_m[0]);
            let hi = b.min(depth_m[1]);
            if hi > lo { Some((k, (lo + hi) / 2.0, hi - lo)) } else { None }
        })
        .collect()
}

/// A type's `depth_share` checked: each band its range overlaps named once by its top, with a share
/// above nought, no other band named, and the shares summing to 1 (within 1e-9). Ok for a type with
/// none.
pub fn check_depth_share(d: &DepositType) -> Result<(), String> {
    if d.depth_share.is_empty() {
        return Ok(());
    }
    let bands = bands_of(d.depth_m);
    let mut named = vec![false; DEPTHS.len()];
    for &(top, share) in &d.depth_share {
        let k = DEPTHS.iter().position(|b| b.0 == top).ok_or_else(|| format!("{}: depth_share names {top} m, the top of no band", d.name))?;
        if !bands.iter().any(|b| b.0 == k) {
            return Err(format!("{}: depth_share names the band from {top} m, which its range {:?} does not overlap", d.name, d.depth_m));
        }
        if named[k] {
            return Err(format!("{}: depth_share names the band from {top} m twice", d.name));
        }
        named[k] = true;
        if !(share > 0.0) {
            return Err(format!("{}: depth_share gives the band from {top} m a share of {share}", d.name));
        }
    }
    if let Some(b) = bands.iter().find(|b| !named[b.0]) {
        return Err(format!("{}: depth_share leaves out the band from {} m", d.name, DEPTHS[b.0].0));
    }
    let sum: f64 = d.depth_share.iter().map(|x| x.1).sum();
    if (sum - 1.0).abs() > 1e-9 {
        return Err(format!("{}: depth_share sums to {sum}", d.name));
    }
    Ok(())
}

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
        // each band's middle depth and the thickness of crust its metal is reckoned on: the overlap's own,
        // or, where a split by depth is given, the range's whole thickness times the band's share of it
        check_depth_share(d).unwrap_or_else(|e| panic!("deposits.toml: {e}"));
        let bands: Vec<(f64, f64)> = if d.depth_m[1] <= d.depth_m[0] {
            vec![(d.depth_m[0], 0.0)]
        } else if d.depth_share.is_empty() {
            bands_of(d.depth_m).into_iter().map(|b| (b.1, b.2)).collect()
        } else {
            let whole: f64 = bands_of(d.depth_m).iter().map(|b| b.2).sum();
            bands_of(d.depth_m)
                .into_iter()
                .map(|(k, mid, _)| (mid, whole * d.depth_share.iter().find(|x| x.0 == DEPTHS[k].0).map_or(0.0, |x| x.1)))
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
