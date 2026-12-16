//! What a game's land grows and keeps, written out with no window by `--wilds`, for choosing the
//! planets a game comes with (Lexi, 16 December 2026: "I'd also like to include biomes and biota
//! in that"): its land by biome and by kind of ground, and the catalogue's plants, the woods'
//! second layer, flowers and animals its places grow and keep, each with how much of the land it
//! is on, the most first. A plant is on a place's kind of ground where the place grows it there
//! (`Catalogue::living_kept_on`, or `under_kept_on` under the trees), a flower on all of a place's
//! land where it is one of the place's year's (`Catalogue::flowers_of`), and an animal on all of
//! it where the place keeps it (`Keeps::of_land`, as a game's animals are kept: wildlife.rs). The
//! land is read at four spots a cell, each its cell's place and its own kind of ground
//! (`sites::site_at`), the towns' and the fields' land with the rest. Rows of one name are one
//! kind. The last line has the counts alone, a tab between them, for a table of many planets.

use std::collections::BTreeMap;

use rayon::prelude::*;

use crate::living::{Catalogue, Site};
use crate::showcase::wilds::Keeps;
use crate::world::Ground;

/// How many spots across a cell the land is read at, and so down it.
const SPOTS: usize = 2;

/// What one place grows and keeps, on how much of its land.
struct OnPlace {
    land: f32,
    plants: Vec<f32>,
    under: Vec<f32>,
    flowers: Vec<(String, f32)>,
    animals: Vec<usize>,
}

/// The report of a game's land (`--wilds`); none where its land is not a planet's.
pub fn of(g: &Ground, cat: &Catalogue) -> String {
    let field = &g.conditions;
    let km2 = crate::island_map::CELL_KM2 as f32 / (SPOTS * SPOTS) as f32;
    // each place's land by its kinds of ground
    let mut grounds: BTreeMap<usize, [f32; 6]> = BTreeMap::new();
    for c in 0..field.w * field.h {
        let Some((k, _)) = field.cells[c] else { continue };
        let waters = field.places[k].waters();
        for s in 0..SPOTS * SPOTS {
            let x = (c % field.w) as f32 + ((s % SPOTS) as f32 + 0.5) / SPOTS as f32;
            let z = (c / field.w) as f32 + ((s / SPOTS) as f32 + 0.5) / SPOTS as f32;
            if let Some(site) = crate::sites::site_at(g, x, z, waters) {
                grounds.entry(k).or_insert([0.0; 6])[site.index()] += km2;
            }
        }
    }
    // (a few thousand places, each its own: on every core)
    let on: Vec<OnPlace> = grounds
        .par_iter()
        .map(|(&k, ground)| {
            let p = &field.places[k];
            let c = p.climate();
            let (mut plants, mut under) = (vec![0.0; cat.plants.len()], vec![0.0; cat.plants.len()]);
            for site in Site::ALL {
                let here = ground[site.index()];
                if here <= 0.0 {
                    continue;
                }
                for (i, &ch) in cat.living_kept_on(&c, site).iter().enumerate() {
                    if ch > 0.0 {
                        plants[i] += here;
                    }
                }
                for (i, &ch) in cat.under_kept_on(&c, site).iter().enumerate() {
                    if ch > 0.0 {
                        under[i] += here;
                    }
                }
            }
            let land = ground.iter().sum::<f32>();
            let flowers = cat.flowers_of(p).into_iter().filter(|&(_, w)| w > 0.0).map(|(f, _)| (f.name.clone(), land)).collect();
            let animals = Keeps::of_land(cat, k, p, ground).animals().collect();
            OnPlace { land, plants, under, flowers, animals }
        })
        .collect();
    let land: f32 = on.iter().map(|o| o.land).sum();
    let mut biomes: BTreeMap<String, f32> = BTreeMap::new();
    let mut sites = [0.0f32; 6];
    for (&k, ground) in &grounds {
        *biomes.entry(field.places[k].biome.title()).or_default() += ground.iter().sum::<f32>();
        for (s, &a) in sites.iter_mut().zip(ground) {
            *s += a;
        }
    }
    let (mut plants, mut under) = (vec![0.0f32; cat.plants.len()], vec![0.0f32; cat.plants.len()]);
    let (mut flowers, mut animals): (BTreeMap<String, f32>, Vec<f32>) = (BTreeMap::new(), vec![0.0; cat.animals.len()]);
    for o in &on {
        for i in 0..cat.plants.len() {
            plants[i] += o.plants[i];
            under[i] += o.under[i];
        }
        for (name, a) in &o.flowers {
            *flowers.entry(name.clone()).or_default() += a;
        }
        for &i in &o.animals {
            animals[i] += o.land;
        }
    }
    // (rows of one name, as the golden wolf of Africa's and of Asia's, are one kind: their lands
    // are apart, so their areas add up)
    let named = |areas: &[f32], name: &dyn Fn(usize) -> String| -> Vec<(String, f32)> {
        let mut by: BTreeMap<String, f32> = BTreeMap::new();
        for (i, &a) in areas.iter().enumerate().filter(|&(_, &a)| a > 0.0) {
            *by.entry(name(i)).or_default() += a;
        }
        by.into_iter().collect()
    };
    let plants = named(&plants, &|i| cat.plants[i].name.clone());
    let under = named(&under, &|i| cat.plants[i].name.clone());
    let animals = named(&animals, &|i| cat.animals[i].name.clone());
    let flowers: Vec<(String, f32)> = flowers.into_iter().collect();
    let biomes: Vec<(String, f32)> = biomes.into_iter().collect();
    let even = spread(&biomes);
    let mut s = String::new();
    s.push_str(&format!("the land: {} km² over {} places\n", thousands(land), on.len()));
    s.push_str(&format!("biomes: {} ({:.1} as evenly spread)\n  {}\n", biomes.len(), even, shares(&biomes, land)));
    let grounds: Vec<(String, f32)> = Site::ALL.iter().map(|s| (s.name().to_string(), sites[s.index()])).collect();
    s.push_str(&format!("kinds of ground:\n  {}\n", shares(&grounds, land)));
    for (what, list) in [("plants", &plants), ("under the trees", &under), ("flowers", &flowers), ("animals", &animals)] {
        s.push_str(&format!("{what}: {}\n  {}\n", list.len(), shares(list, land)));
    }
    s.push_str(&format!("in a line:\t{:.0}\t{}\t{}\t{:.2}\t{}\t{}\t{}\t{}\n", land, on.len(), biomes.len(), even, plants.len(), under.len(), flowers.len(), animals.len()));
    s
}

/// How many of a list's parts it is as if it were spread evenly over: the exponent of its
/// entropy (Hill's number of order one), 1 for one part alone and the parts' count for even
/// shares.
fn spread(parts: &[(String, f32)]) -> f32 {
    let all: f32 = parts.iter().map(|(_, a)| a).sum();
    if all <= 0.0 {
        return 0.0;
    }
    parts.iter().map(|(_, a)| a / all).filter(|&p| p > 0.0).map(|p| -p * p.ln()).sum::<f32>().exp()
}

/// A list's parts, the most first, each with its share of the land in per cent.
fn shares(parts: &[(String, f32)], land: f32) -> String {
    let mut by: Vec<&(String, f32)> = parts.iter().collect();
    by.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    by.iter().map(|(name, a)| format!("{name} {:.0}%", 100.0 * a / land.max(1e-6))).collect::<Vec<_>>().join(", ")
}

/// A number of square kilometres with its thousands set apart.
fn thousands(v: f32) -> String {
    let n = v.round() as i64;
    let s = n.to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An even spread counts its parts, and one part far the largest counts as little over one.
    #[test]
    fn a_spread_counts_its_parts_as_evenly_shared() {
        let even = vec![("a".to_string(), 1.0), ("b".to_string(), 1.0), ("c".to_string(), 1.0)];
        assert!((spread(&even) - 3.0).abs() < 1e-4);
        let one = vec![("a".to_string(), 98.0), ("b".to_string(), 1.0), ("c".to_string(), 1.0)];
        assert!(spread(&one) < 1.15 && spread(&one) > 1.0);
        assert_eq!(spread(&[]), 0.0);
        assert_eq!(thousands(13400.4), "13,400");
        assert_eq!(shares(&[("a".to_string(), 1.0), ("b".to_string(), 3.0)], 4.0), "b 75%, a 25%");
    }
}
