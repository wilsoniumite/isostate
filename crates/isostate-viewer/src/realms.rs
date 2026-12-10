//! A planet's realms as the catalogue's (Pink 4, Lexi, 9 December 2026: "see if you can find a way
//! to remove realms by using more values in the core generation"). The core works out a planet's
//! realms and regions from its own history (`lineage`: the land as it lay 100 and 50 million years
//! ago), and keeps some of each region's climates. The catalogue's living things are the Earth's,
//! of its realms and regions (`Realm`, `Region`); so each of the planet's regions is weighed against
//! each of the Earth's by two things: how alike their climates are (`alike`, against the months of
//! the Earth's region's real places and stations), and how much of what could grow on its land
//! that region's living things would grow (`grows`). Each of the planet's realms is then given the
//! Earth's realm its regions fit best, by their land, two of them the same only where that fits
//! far better than any other (`SHARED`), and each of its regions the region that fits it best: of
//! that realm, or less readily of a realm of the Earth's no other of the planet's has (`FOREIGN`),
//! or least of one another has (`SHARED`). As Asia's north is the Palearctic's and its south the
//! Indomalayan's, a realm wide enough to be both cold and hot takes the living things of each; and
//! as the Arctic's are much the same all round the pole, two realms' tundra may be. A planet's
//! realms are its own, where its land has long been apart, and what lives on them is what the
//! catalogue has for such land: no realm is written on the planet by hand.
//!
//! A game's land reads it (conditions.rs `of_land`): each of its cells' living things are those of
//! the Earth's realm and region that stand for its own.

use isostate_core::globeland::lineage::{self, Realms, Sample};

use crate::living::{Catalogue, Climate, Realm, Region, Site};

/// The kinds of ground a region's living things are weighed on: those that most of the land is.
const SITES: [Site; 3] = [Site::Dry, Site::Fresh, Site::Moist];

/// How far apart two climates are to be, in each of what a plant asks of one, to be as unalike as
/// a step: the coldest month's mean, °C, the warmest's, the year's rain over its evaporation (as a
/// ratio, its logarithm), and its dry months (`alike`).
const STEP: [f32; 4] = [9.0, 6.0, 0.6, 3.75];

/// How much less a region of the Earth's is to fit to be taken for a second of a realm's, against
/// one none of them has: so that a realm's regions are the Earth's several where they fit near as
/// well, and its land changes across their borders as the planet's history says it does.
const AGAIN: f32 = 0.1;

/// How much of its fit a realm of the Earth's counts for a realm of the planet's when a larger one
/// has it already, and a region of it for a region of the planet's when another of its realms has
/// it: two realms long apart have their own living things, unless no other of the Earth's would
/// grow half as well on one of them (the Antarctic's on a temperate land, or a third realm's tundra
/// where only two of the Earth's have any).
const SHARED: f32 = 0.5;

/// How much of its fit a region of a realm of the Earth's that is not its realm's, and no other of
/// the planet's realms', counts for a region of the planet's.
const FOREIGN: f32 = 0.8;

/// How many of the planet's continents' realms are given theirs every way there is; the rest, the
/// smallest, take the best for each in turn.
const EVERY_WAY: usize = 7;

/// The Earth's realms and regions that stand for a planet's.
#[derive(Clone, Debug, PartialEq)]
pub struct Matched {
    /// Each of the planet's realms' and regions' (`Realms::realms`, `Realms::regions`).
    pub realm: Vec<Realm>,
    pub region: Vec<Region>,
    /// For each of the planet's regions, how much of what the catalogue could grow on its land its
    /// region of the Earth's would grow (`grows`), and how alike their climates are (`alike`).
    pub grows: Vec<f32>,
    pub alike: Vec<f32>,
}

/// A climate of the planet's, as the catalogue reads one.
pub fn climate_of(s: &Sample) -> Climate {
    Climate::of(s.lat_deg, &s.temp_c, &s.rain_mm)
}

/// How much of a region's climates the living things of a region of the Earth's would grow (on the
/// kinds of ground `SITES`, `Catalogue::shares_on`), against what all of the catalogue's would:
/// 1 where nothing would grow on them at all.
fn grows(cat: &Catalogue, climates: &[Climate], region: Region) -> f32 {
    let grown = |c: &Climate, realm: Option<Realm>, region: Option<Region>| -> f32 {
        let c = Climate { realm, region, ..*c };
        SITES.iter().map(|&s| cat.shares_on(&c, s).iter().sum::<f32>()).sum()
    };
    let all: f32 = climates.iter().map(|c| grown(c, None, None)).sum();
    if all <= 0.0 {
        return 1.0;
    }
    (climates.iter().map(|c| grown(c, Some(region.realm()), Some(region))).sum::<f32>() / all).min(1.0)
}

/// How alike a region's climates are to those a region of the Earth's is known by (`known`), 0 to
/// 1: for each, as alike as the likest of them, a step apart (`STEP`) in all four things together
/// being 0.6, two 0.14; on the mean.
fn alike(climates: &[Climate], known: &[Climate]) -> f32 {
    if climates.is_empty() || known.is_empty() {
        return 0.0;
    }
    let apart = |a: &Climate, b: &Climate| {
        let d = [a.coldest - b.coldest, a.warmest - b.warmest, ((a.wetness + 0.05) / (b.wetness + 0.05)).ln(), a.dry_months - b.dry_months];
        d.iter().zip(STEP).map(|(x, s)| (x / s).powi(2)).sum::<f32>()
    };
    climates.iter().map(|c| (-0.5 * known.iter().map(|k| apart(c, k)).fold(f32::MAX, f32::min)).exp()).sum::<f32>() / climates.len() as f32
}

/// The months each of the Earth's regions is known by, in `Region::ALL`'s order: its real places'
/// and stations', or where it has none, those of the rest of its realm.
fn known(cat: &Catalogue) -> Vec<Vec<Climate>> {
    let of = |keep: &dyn Fn(Region) -> bool| -> Vec<Climate> { cat.places.iter().chain(&cat.stations).filter(|p| p.region.is_some_and(keep)).map(|p| p.climate()).collect() };
    Region::ALL
        .iter()
        .map(|&g| {
            let own = of(&|h| h == g);
            if own.is_empty() { of(&|h| h.realm() == g.realm()) } else { own }
        })
        .collect()
}

impl Matched {
    /// The Earth's realms and regions for a planet's realms `r`, by the catalogue `cat`.
    pub fn of(r: &Realms, cat: &Catalogue) -> Matched {
        use rayon::prelude::*;
        let known = known(cat);
        // how well each of the Earth's regions fits each of the planet's: as far as it is alike,
        // and as far as its living things would grow there
        let fit: Vec<Vec<[f32; 2]>> = r
            .regions
            .par_iter()
            .map(|g| {
                let climates: Vec<Climate> = g.samples.iter().map(climate_of).collect();
                Region::ALL.iter().zip(&known).map(|(&e, k)| [alike(&climates, k), grows(cat, &climates, e)]).collect()
            })
            .collect();
        let score = |q: usize, i: usize| fit[q][i][0] * fit[q][i][1];
        // each of the Earth's realms for each of the planet's: its regions each the best of the
        // realm's for them, by their land
        let realm_fit: Vec<Vec<f64>> = (0..r.realms.len())
            .map(|a| {
                let mine: Vec<usize> = (0..r.regions.len()).filter(|&q| r.regions[q].realm == a as u32).collect();
                let land: f64 = mine.iter().map(|&q| r.regions[q].area_km2).sum();
                Realm::ALL
                    .iter()
                    .map(|&e| {
                        let best = |q: usize| (0..Region::ALL.len()).filter(|&i| Region::ALL[i].realm() == e).map(|i| score(q, i)).fold(0.0f32, f32::max);
                        mine.iter().map(|&q| r.regions[q].area_km2 * best(q) as f64).sum::<f64>() / land.max(1e-9)
                    })
                    .collect()
            })
            .collect();
        // the continents' realms, the largest first (`Realms::realms`' order), each given a realm of
        // the Earth's, every way tried for the largest, a realm a larger one has counting `SHARED`;
        // the islands' the best for them, a continent's or not, as an island near a continent has
        // its living things (Britain's are Europe's)
        let mut chosen = vec![Realm::Oceania; r.realms.len()];
        let main: Vec<usize> = (0..r.realms.len()).filter(|&a| r.realms[a].era.is_some()).collect();
        let worth = |a: usize, e: Realm, before: &[Realm]| r.realms[a].area_km2 * realm_fit[a][e as usize] * if before.contains(&e) { SHARED as f64 } else { 1.0 };
        let first = &main[..main.len().min(EVERY_WAY)];
        let mut most = f64::MIN;
        every_way(first.len(), &mut vec![0; first.len()], &mut |way: &[usize]| {
            let ways: [Realm; EVERY_WAY] = std::array::from_fn(|i| Realm::ALL[way.get(i).copied().unwrap_or(0)]);
            let sum: f64 = (0..first.len()).map(|i| worth(first[i], ways[i], &ways[..i])).sum();
            if sum > most {
                most = sum;
                for (&a, &w) in first.iter().zip(way) {
                    chosen[a] = Realm::ALL[w];
                }
            }
        });
        for i in first.len()..main.len() {
            let before: Vec<Realm> = main[..i].iter().map(|&b| chosen[b]).collect();
            chosen[main[i]] = Realm::ALL.into_iter().filter(|&e| e != Realm::Oceania).max_by(|&x, &y| worth(main[i], x, &before).total_cmp(&worth(main[i], y, &before))).unwrap();
        }
        for a in (0..r.realms.len()).filter(|&a| r.realms[a].era.is_none()) {
            chosen[a] = Realm::ALL.into_iter().max_by(|&x, &y| realm_fit[a][x as usize].total_cmp(&realm_fit[a][y as usize])).unwrap();
        }
        // each region the best for it, the largest first: of its realm's realm of the Earth's, or
        // `FOREIGN` of one no other of the planet's has (which is its realm's after), or `SHARED` of
        // one another has; a region of the Earth's another of the planet's realms has taken fitting
        // `SHARED` again, and one its own realm has, `AGAIN` less
        let mut has: Vec<Vec<Realm>> = chosen.iter().map(|&e| vec![e]).collect();
        let mut region = vec![Region::Pacific; r.regions.len()];
        let mut at = vec![0usize; r.regions.len()];
        let mut order: Vec<usize> = (0..r.regions.len()).collect();
        order.sort_by(|&p, &q| r.regions[q].area_km2.total_cmp(&r.regions[p].area_km2).then(p.cmp(&q)));
        let mut used = vec![vec![0u32; Region::ALL.len()]; r.realms.len()];
        for &q in &order {
            let a = r.regions[q].realm as usize;
            let by = |e: Realm| match () {
                _ if e == chosen[a] => 1.0,
                _ if (0..has.len()).any(|b| b != a && has[b].contains(&e)) => SHARED,
                _ => FOREIGN,
            };
            let elsewhere = |i: usize| if (0..used.len()).any(|b| b != a && used[b][i] > 0) { SHARED } else { 1.0 };
            let worth = |i: usize| score(q, i) * by(Region::ALL[i].realm()) * elsewhere(i) - AGAIN * used[a][i] as f32;
            let i = (0..Region::ALL.len()).max_by(|&i, &j| worth(i).total_cmp(&worth(j)).then(j.cmp(&i))).unwrap();
            used[a][i] += 1;
            (region[q], at[q]) = (Region::ALL[i], i);
            if !has[a].contains(&region[q].realm()) {
                has[a].push(region[q].realm());
            }
        }
        Matched { realm: chosen, region, grows: (0..r.regions.len()).map(|q| fit[q][at[q]][1]).collect(), alike: (0..r.regions.len()).map(|q| fit[q][at[q]][0]).collect() }
    }

    /// The Earth's realm and region standing for a cell's of the planet's (`Realms::realm`,
    /// `Realms::region`), none under the sea.
    pub fn at(&self, r: &Realms, cell: usize) -> Option<(Realm, Region)> {
        let (a, q) = (*r.realm.get(cell)?, *r.region.get(cell)?);
        (a != lineage::NONE).then(|| (self.realm[a as usize], self.region[q as usize]))
    }
}

/// Every way of giving `n` things each one of the Earth's realms but Oceania (`way[i]` the `i`th's,
/// its index in `Realm::ALL`), each way handed to `try_it` in turn.
fn every_way(n: usize, way: &mut [usize], try_it: &mut dyn FnMut(&[usize])) {
    let of: Vec<usize> = (0..Realm::ALL.len()).filter(|&i| Realm::ALL[i] != Realm::Oceania).collect();
    let ways = of.len().pow(n as u32);
    for k in 0..ways {
        let mut left = k;
        for w in way.iter_mut() {
            *w = of[left % of.len()];
            left /= of.len();
        }
        try_it(way);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use isostate_core::globeland::lineage::{Realm as Piece, Region as Part};

    /// The Earth matched to itself: each of the catalogue's realms one of a planet's, its regions
    /// that realm's regions, each region's climates its real places' and stations' months. Each
    /// comes back as itself, realms and regions alike, but where a region's months are as like
    /// another's of its realm and its living things would grow as much there.
    #[test]
    fn the_earth_matched_to_itself_is_the_earth() {
        let cat = Catalogue::standard();
        let of = |g: Region| -> Vec<Sample> { cat.places.iter().chain(&cat.stations).filter(|p| p.region == Some(g)).map(|p| Sample { lat_deg: p.latitude, temp_c: p.temperature, rain_mm: p.rain }).collect() };
        // (the realms with some months to read)
        let realms: Vec<Realm> = Realm::ALL.into_iter().filter(|&e| e != Realm::Oceania && Region::ALL.iter().any(|&g| g.realm() == e && !of(g).is_empty())).collect();
        let (mut regions, mut parts) = (vec![], vec![]);
        for (a, &e) in realms.iter().enumerate() {
            for g in Region::ALL.into_iter().filter(|g| g.realm() == e) {
                let samples = of(g);
                if !samples.is_empty() {
                    regions.push(g);
                    parts.push(Part { realm: a as u32, area_km2: 1.0, samples });
                }
            }
        }
        let n = realms.len();
        let r = Realms { realm: vec![], region: vec![], realms: (0..n).map(|_| Piece { area_km2: 1.0, lat_deg: 0.0, era: Some(0), mass: 0 }).collect(), regions: parts, joined: vec![0; n * n] };
        let m = Matched::of(&r, cat);
        let lines: Vec<String> = (0..regions.len()).map(|q| format!("{} as {} ({:.2}, {:.2})", regions[q].name(), m.region[q].name(), m.alike[q], m.grows[q])).collect();
        assert_eq!(m.realm, realms, "{}", lines.join(", "));
        let right = regions.iter().zip(&m.region).filter(|(g, h)| g == h).count();
        assert!(right * 5 >= regions.len() * 4, "{right} of {} regions their own: {}", regions.len(), lines.join(", "));
    }

    /// A planet's own: each of its realms one of the Earth's, and of what the catalogue would grow
    /// on the planet's land, most grown by the living things standing for it there; and every cell
    /// of the played area with land the Earth's realm and region of its own.
    #[test]
    fn a_planet_s_realms_are_the_earth_s_that_grow_on_them() {
        let cat = Catalogue::standard();
        let a = isostate_core::globeland::make(1, &isostate_core::globeland::small_planet()).unwrap();
        let r = &a.realms;
        let m = Matched::of(r, cat);
        assert_eq!((m.realm.len(), m.region.len()), (r.realms.len(), r.regions.len()));
        let land: f64 = r.regions.iter().map(|g| g.area_km2).sum();
        let mut grown = 0.0;
        for (q, g) in r.regions.iter().enumerate() {
            grown += g.area_km2 * m.grows[q] as f64;
        }
        let lines: Vec<String> = (0..r.regions.len()).map(|q| format!("{q} of {:.0} km² as {} ({:.2}, {:.2})", r.regions[q].area_km2, m.region[q].name(), m.alike[q], m.grows[q])).collect();
        assert!(grown >= 0.5 * land, "{:.2} of the land grown: {}", grown / land, lines.join(", "));
        // the played area's cells read theirs
        let mut seen = 0;
        for c in 0..a.w * a.h {
            if let Some((e, g)) = m.at(r, c) {
                assert_eq!(g.realm(), e);
                seen += 1;
            }
        }
        assert!(seen > 0, "no cell of the played area has a realm");
    }

    /// The game's own planets, made in full (a minute or two each, or read where kept), their
    /// realms and regions and what stands for each written out, for the notes:
    /// `cargo test -p isostate-viewer --profile work realms::tests::the_game_s_planets -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn the_game_s_planets() {
        let cat = Catalogue::standard();
        for seed in [1, 2, 3, 7] {
            let a = isostate_core::globeland::area(seed, &isostate_core::globeland::GlobeParams::game()).unwrap();
            planet(seed, &a, cat);
        }
    }

    /// The small planets of the tests, the same written out.
    #[test]
    #[ignore]
    fn the_small_planets() {
        let cat = Catalogue::standard();
        for seed in [1, 2, 3] {
            planet(seed, &isostate_core::globeland::make(seed, &isostate_core::globeland::small_planet()).unwrap(), cat);
        }
    }

    fn planet(seed: u64, a: &isostate_core::globeland::Area, cat: &Catalogue) {
        let r = &a.realms;
        let m = Matched::of(r, cat);
        println!("seed {seed}: {} realms, {} regions", r.realms.len(), r.regions.len());
        for (i, x) in r.realms.iter().enumerate() {
            let parts: Vec<String> = (0..r.regions.len())
                .filter(|&q| r.regions[q].realm == i as u32)
                .map(|q| {
                    let cs: Vec<Climate> = r.regions[q].samples.iter().map(climate_of).collect();
                    let mean = |f: &dyn Fn(&Climate) -> f32| cs.iter().map(f).sum::<f32>() / cs.len().max(1) as f32;
                    format!("{} {:.0}k km² ({:.0} to {:.0} °C, wetness {:.2}; alike {:.2}, grows {:.2})", m.region[q].name(), r.regions[q].area_km2 / 1000.0, mean(&|c| c.coldest), mean(&|c| c.warmest), mean(&|c| c.wetness), m.alike[q], m.grows[q])
                })
                .collect();
            println!("  {:.0}k km² at {:+.0}°{}: {}: {}", x.area_km2 / 1000.0, x.lat_deg, if x.era.is_none() { ", the islands'" } else { "" }, m.realm[i].name(), parts.join("; "));
        }
        let mut here: Vec<(Realm, Region)> = (0..a.w * a.h).filter_map(|c| m.at(r, c)).collect();
        here.sort_by_key(|&(e, g)| (e as usize, g as usize));
        here.dedup();
        println!("  the played area: {}", here.iter().map(|(_, g)| g.name()).collect::<Vec<_>>().join(", "));
    }
}
