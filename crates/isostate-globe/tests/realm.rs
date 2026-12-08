//! The land sectioned into realms and regions (`realm`): on a made-up planet
//! of two continents, each its own stock, the two take two families of
//! realms, the tropics apart from the temperate lands; every spot of land has
//! a region of its section's realm, the sea none; a region is a stretch of
//! country, not a speckle; and the same land is sectioned the same. On small
//! planets made by the plates, the same holds, and the land takes more than
//! one realm.

use isostate_globe::climate::{self, Sky};
use isostate_globe::grid::{Grid, from_lat_lon};
use isostate_globe::realm::{self, MIN_REGION_KM2, NONE, Realm, Realms, Region};
use isostate_globe::{Settings, Wear, make, wear};

/// Two continents, 40 degrees of longitude wide and from 65 north to 50 south, 300 m high with a
/// ridge down each, one at the map's middle and one half way round, each on a plate of its own.
fn two_continents() -> (Grid, Vec<f32>) {
    let g = Grid::new(64, 350.0);
    let h = (0..g.cells())
        .map(|c| {
            let (lat, lon) = g.lat_lon(c);
            let (lat, lon) = (lat.to_degrees(), lon.to_degrees());
            let off = if lon.abs() < 20.0 { lon } else if (lon.abs() - 180.0).abs() < 20.0 { lon.abs() - 180.0 } else { f64::MAX };
            if (-50.0..65.0).contains(&lat) && off != f64::MAX {
                300.0 + 1500.0 * (-(off / 4.0).powi(2)).exp() as f32
            } else {
                -3000.0
            }
        })
        .collect();
    (g, h)
}

fn stock(q: [f64; 3]) -> u32 {
    if q[0] >= 0.0 { 0 } else { 1 }
}

/// Every spot of land has a region of its section's realm, the sea none.
fn whole(r: &Realms, land: &[bool]) {
    for c in 0..land.len() {
        match (land[c], r.region[c]) {
            (true, Some(g)) => assert_eq!(g.realm(), r.sections[r.section[c] as usize].realm, "cell {c}: {} in a section of {}", g.name(), r.sections[r.section[c] as usize].realm.name()),
            (false, None) => assert_eq!(r.section[c], NONE),
            (l, g) => panic!("cell {c}: land {l}, region {g:?}"),
        }
    }
}

/// No region's patch smaller than `MIN_REGION_KM2` borders another region of its section, and an
/// island's small patch is of a region its section has a larger patch of, where it has one: a
/// region is a stretch of country, not a speckle.
fn no_speckle(r: &Realms) {
    let g = &r.grid;
    let n = g.cells();
    let mut seen = vec![false; n];
    // each patch: its region, section, area and whether it borders another region of its section
    let mut patches = Vec::new();
    for c in 0..n {
        if seen[c] || r.region[c].is_none() {
            continue;
        }
        let (mut km2, mut borders, mut stack) = (0.0, false, vec![c]);
        seen[c] = true;
        while let Some(a) = stack.pop() {
            km2 += g.area_km2(a);
            for &b in g.neighbours(a).all() {
                let b = b as usize;
                if r.region[b].is_none() || r.section[b] != r.section[c] {
                    continue;
                }
                if r.region[b] != r.region[c] {
                    borders = true;
                } else if !seen[b] {
                    seen[b] = true;
                    stack.push(b);
                }
            }
        }
        patches.push((r.region[c].unwrap(), r.section[c], km2, borders));
    }
    for &(region, section, km2, borders) in &patches {
        if km2 >= MIN_REGION_KM2 * 0.999 {
            continue;
        }
        assert!(!borders, "a patch of {} of {km2:.0} km² borders another region of its section", region.name());
        let larger: Vec<Region> = patches.iter().filter(|p| p.1 == section && p.2 >= MIN_REGION_KM2 * 0.999).map(|p| p.0).collect();
        assert!(larger.is_empty() || larger.contains(&region), "an island's patch of {} of {km2:.0} km² in a section of {:?}", region.name(), larger.iter().map(|g| g.name()).collect::<Vec<_>>());
    }
}

#[test]
fn two_continents_take_two_families_of_realms() {
    let (g, h) = two_continents();
    let c = climate::run(&g, &h, &Sky::default(), 0.0);
    let r = realm::section(&c, &stock, &|_| false, 6.5);
    whole(&r, &c.land);
    no_speckle(&r);
    let at = |lat: f64, lon: f64| r.at(from_lat_lon(lat.to_radians(), lon.to_radians()));
    let realm_at = |lat: f64, lon: f64| at(lat, lon).map(Region::realm);
    // the larger stock is the Old World's, the other the New World's, in their norths
    let (old, new) = (realm_at(50.0, 10.0), realm_at(50.0, 170.0));
    assert!(matches!((old, new), (Some(Realm::Palearctic), Some(Realm::Nearctic)) | (Some(Realm::Nearctic), Some(Realm::Palearctic))), "{old:?} and {new:?}");
    // the tropics are not the north's realm, and of the same family
    for lon in [10.0, 170.0] {
        let (north, tropic) = (realm_at(50.0, lon).unwrap(), realm_at(0.0, lon).unwrap());
        assert_ne!(north, tropic, "at {lon}");
        let family = if north == Realm::Palearctic { [Realm::Afrotropic, Realm::Indomalaya] } else { [Realm::Neotropic, Realm::Neotropic] };
        assert!(family.contains(&tropic), "at {lon}: {} with {}", north.name(), tropic.name());
    }
    // the same land is sectioned the same
    let again = realm::section(&c, &stock, &|_| false, 6.5);
    assert_eq!(r.region, again.region);
    assert_eq!(r.section, again.section);
}

#[test]
fn one_stock_alone_is_one_family() {
    let (g, h) = two_continents();
    let c = climate::run(&g, &h, &Sky::default(), 0.0);
    // both continents on one plate are still two landmasses, and two stocks
    let r = realm::section(&c, &|_| 0, &|_| false, 6.5);
    whole(&r, &c.land);
    assert_ne!(r.landmass[c.at(from_lat_lon(0.5, 0.1))], r.landmass[c.at(from_lat_lon(0.5, 3.1))]);
    let north: Vec<Realm> = r.sections.iter().filter(|s| s.belt == 0).map(|s| s.realm).collect();
    assert!(north.contains(&Realm::Palearctic) && north.contains(&Realm::Nearctic), "{north:?}");
}

#[test]
fn a_small_volcanic_island_far_out_is_oceanias() {
    let g = Grid::new(64, 350.0);
    let centre = from_lat_lon(10f64.to_radians(), 90f64.to_radians());
    let h: Vec<f32> = (0..g.cells())
        .map(|c| {
            let (lat, lon) = g.lat_lon(c);
            let (lat, lon) = (lat.to_degrees(), lon.to_degrees());
            let island = isostate_globe::grid::angle(g.centre(c), centre) * 350.0 < 25.0;
            if island || (lat.abs() < 50.0 && lon.abs() < 20.0) { 400.0 } else { -3000.0 }
        })
        .collect();
    let c = climate::run(&g, &h, &Sky::default(), 0.0);
    let volcanic = |q: [f64; 3]| isostate_globe::grid::angle(q, centre) * 350.0 < 40.0;
    let r = realm::section(&c, &|_| 0, &volcanic, 6.5);
    whole(&r, &c.land);
    assert_eq!(r.at(centre), Some(Region::Pacific));
    assert_ne!(r.at(from_lat_lon(40f64.to_radians(), 0.0)).map(Region::realm), Some(Realm::Oceania));
}

#[test]
fn the_names_are_the_catalogues() {
    for g in Region::ALL {
        assert_eq!(Region::named(g.name()), Some(g));
        assert_eq!(Region::of_u8(g as u8), Some(g));
    }
    // every realm has a region, and its regions' colours are its hue's and apart
    for r in Realm::ALL {
        let mine: Vec<Region> = Region::ALL.into_iter().filter(|g| g.realm() == r).collect();
        assert!(!mine.is_empty(), "{}", r.name());
        for (i, a) in mine.iter().enumerate() {
            for b in &mine[i + 1..] {
                assert_ne!(a.colour(), b.colour(), "{} and {}", a.name(), b.name());
            }
        }
    }
}

/// A small planet and a short wear, as `tests/flat.rs` has it.
fn small() -> Settings {
    Settings { n: 48, eras: 5, steps: 4, wear: Wear { n_mid: 72, n_fine: 96, steps_coarse: 10, steps_mid: 4, steps_fine: 2, ..Wear::default() }, ..Settings::default() }
}

#[test]
fn planets_made_by_the_plates_are_sectioned() {
    for seed in [1, 3, 7] {
        let p = make(seed, &small());
        let w = wear(&p);
        let t = std::time::Instant::now();
        let r = realm::of(&p, &w.climate);
        let took = t.elapsed().as_secs_f64();
        whole(&r, &w.climate.land);
        no_speckle(&r);
        let km2 = r.region_km2();
        let land: f64 = km2.iter().sum();
        let mut realms: Vec<(Realm, f64)> = Realm::ALL.iter().map(|&x| (x, Region::ALL.iter().filter(|g| g.realm() == x).map(|&g| km2[g as usize]).sum())).filter(|&(_, a)| a > 0.0).collect();
        realms.sort_by(|a, b| b.1.total_cmp(&a.1));
        println!(
            "planet {seed}: {} landmasses, {} sections in {took:.2} s; {}",
            r.landmass_km2.len(),
            r.sections.len(),
            realms.iter().map(|(x, a)| format!("{} {:.0}%", x.name(), 100.0 * a / land)).collect::<Vec<_>>().join(", ")
        );
        println!(
            "  regions: {}",
            Region::ALL.iter().filter(|&&g| km2[g as usize] > 0.0).map(|&g| format!("{} {:.0}%", g.name(), 100.0 * km2[g as usize] / land)).collect::<Vec<_>>().join(", ")
        );
        assert!(realms.len() >= 2, "planet {seed}: one realm only");
        assert!(took < 5.0, "planet {seed}: {took:.2} s");
    }
}
