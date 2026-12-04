//! Stage 3: the column laid from made-up pasts whose answers are known in
//! kind, and every land cell of a planet with its column.

use isostate_globe::climate::{Koppen, Past};
use isostate_globe::knobs::faults;
use isostate_globe::rock::{ERODED, Fold, Ground, Layer, MAX_LAYERS, Rich, Rock, Strata, lay};
use isostate_globe::{Era, Kind, Settings, What, make};

/// One era's record: latitude, what happened, height in m, its climate, crust added in km.
fn era(lat: i8, what: What, height_m: i32, k: Koppen, gain_km: f32) -> Era {
    Era { lat, what, height_hm: (height_m / 100) as i8, climate: Past::new(k, false, height_m <= 0), gain_qkm: (gain_km * 4.0) as u8 }
}

/// Lays a column from a past, everything round it the same in every era.
fn column(past: &[Era], kind: Kind, around: f32, belt: f32, noise: [f32; 2], s: &Strata) -> Vec<Layer> {
    let e = past.len();
    let warmth = vec![0.0f32; e];
    let around = vec![around; e];
    let belt = vec![belt; e];
    let hollow = vec![0.0f32; e];
    let scale = vec![1.0f32; e];
    let noise = vec![noise; e];
    let last_h = past[e - 1].height_hm as f32 * 100.0;
    let g = Ground { past, kind, born_myr: -800.0, warmth_c: &warmth, around: &around, belt_near: &belt, hollow: &hollow, land_scale: &scale, noise: &noise, height_m: last_h, era_myr: 50.0 };
    lay(&g, s)
}

fn rocks(col: &[Layer]) -> Vec<Rock> {
    col.iter().map(|l| l.rock).collect()
}

#[test]
fn a_warm_open_shelf_lays_limestone_and_a_collision_bakes_it_to_marble() {
    let s = Strata::default();
    let shelf = era(5, What::Shelf, -200, Koppen::Af, 0.0);
    let col = column(&[shelf, shelf, shelf], Kind::Continent, 0.2, 0.0, [0.5, 0.5], &s);
    assert_eq!(col[0].rock, Rock::Gneiss, "a continent stands on its basement");
    assert!(rocks(&col).contains(&Rock::Limestone), "a warm open shelf lays limestone: {:?}", rocks(&col));
    let laid: f64 = col[1..].iter().map(|l| l.thick_m as f64).sum();
    assert!((1000.0..2000.0).contains(&laid), "three eras on a shelf lay {laid} m");
    // then the same crust is caught in a collision that adds 12 km
    let belt = era(20, What::Collision, 3000, Koppen::Cfb, 12.0);
    let col = column(&[shelf, shelf, shelf, belt], Kind::Continent, 0.2, 0.0, [0.5, 0.5], &s);
    assert!(rocks(&col).contains(&Rock::Marble), "baked hard, limestone is marble: {:?}", rocks(&col));
    assert!(!rocks(&col).contains(&Rock::Limestone));
    assert!(col[1..].iter().all(|l| l.fold == Fold::Folded || l.rock == Rock::Granite), "what lay in the belt's path is folded");
    assert_eq!(col[0].fold, Fold::Flat, "the basement is not drawn as folded");
}

#[test]
fn a_mark_with_little_crust_added_only_tilts() {
    let s = Strata::default();
    let shelf = era(30, What::Shelf, -300, Koppen::Cfb, 0.0);
    let edge = era(30, What::Collision, 200, Koppen::Cfb, 0.5);
    let col = column(&[shelf, shelf, edge], Kind::Continent, 0.5, 0.5, [0.5, 0.5], &s);
    assert!(col[1..].iter().all(|l| l.fold == Fold::Tilted), "{:?}", col);
    assert!(!rocks(&col).iter().any(|r| matches!(r, Rock::Slate | Rock::Schist | Rock::Marble | Rock::Quartzite)), "half a km of crust bakes nothing");
}

#[test]
fn high_land_wears_its_top_and_leaves_an_unconformity() {
    let s = Strata::default();
    let shelf = era(5, What::Shelf, -200, Koppen::Af, 0.0);
    let high = era(5, What::Nothing, 3000, Koppen::Cfb, 0.0);
    let low = column(&[shelf, shelf], Kind::Continent, 0.2, 0.0, [0.5, 0.5], &s);
    let worn = column(&[shelf, shelf, high], Kind::Continent, 0.2, 0.0, [0.5, 0.5], &s);
    let t = |c: &[Layer]| c[1..].iter().map(|l| l.thick_m as f64).sum::<f64>();
    assert!(t(&worn) < t(&low) - 500.0, "an era at 3 km wears much away: {} against {}", t(&worn), t(&low));
    assert!(worn.last().unwrap().marks & ERODED != 0, "the worn top is marked");
}

#[test]
fn wet_tropical_lowland_lays_coal_and_a_dry_shut_in_sea_salt() {
    let s = Strata::default();
    let swamp = era(3, What::Nothing, 100, Koppen::Af, 0.0);
    let col = column(&[swamp, swamp], Kind::Continent, 0.8, 0.0, [0.8, 0.5], &s);
    let coal = col.iter().find(|l| l.rock == Rock::CoalMeasures).expect("coal measures in a tropical swamp");
    assert!(coal.holds(Rich::Coal) > 100, "rich coal: {}", coal.holds(Rich::Coal));
    let none = column(&[swamp], Kind::Continent, 0.8, 0.0, [0.8, 0.5], &Strata { coal: 0.0, ..Strata::default() });
    assert!(none.iter().all(|l| l.holds(Rich::Coal) == 0 && l.rock != Rock::CoalMeasures), "the coal knob at 0 lays none");
    let lagoon = era(22, What::Shelf, -100, Koppen::BWh, 0.0);
    let col = column(&[lagoon], Kind::Continent, 0.85, 0.0, [0.5, 0.5], &s);
    let salt = col.iter().find(|l| l.rock == Rock::Evaporite).expect("evaporite in a dry shut-in sea");
    assert!(salt.holds(Rich::Salt) > 0);
}

#[test]
fn an_arc_that_adds_much_intrudes_granite_with_copper() {
    let s = Strata::default();
    let arc = era(10, What::Arc, 1500, Koppen::Cfb, 10.0);
    let col = column(&[arc], Kind::Continent, 0.6, 0.0, [0.95, 0.9], &s);
    let g = col.iter().find(|l| l.rock == Rock::Granite).expect("granite under a strong arc");
    assert!(g.holds(Rich::Copper) > 0, "copper with the granite");
    assert!(rocks(&col).contains(&Rock::Andesite));
    // a mere touch of an arc lays nothing
    let weak = era(10, What::Arc, 1500, Koppen::Cfb, 0.5);
    let col = column(&[weak], Kind::Continent, 0.6, 0.0, [0.95, 0.9], &s);
    assert!(!rocks(&col).iter().any(|r| matches!(r, Rock::Granite | Rock::Andesite)), "{:?}", rocks(&col));
}

#[test]
fn black_shale_buried_deep_gives_oil_to_the_sandstone_above() {
    let s = Strata::default();
    // a warm muddy shut-in sea lays black shale, then a cool shelf sandstone,
    // then shale on shale buries it past 2 km
    let black = era(10, What::Shelf, -300, Koppen::Af, 0.0);
    let sand = era(45, What::Shelf, -100, Koppen::Cfb, 0.0);
    let mud = era(45, What::Shelf, -400, Koppen::Cfb, 0.0);
    let past = [black, black, sand, mud, mud, mud, mud];
    let col = column(&past, Kind::Continent, 0.7, 0.0, [0.5, 0.5], &s);
    let oil: u32 = col.iter().map(|l| l.holds(Rich::Oil) as u32 + l.holds(Rich::Gas) as u32).sum();
    assert!(oil > 0, "oil or gas from black shale buried {} m: {:?}", col[1..].iter().map(|l| l.thick_m as u32).sum::<u32>(), rocks(&col));
    let host = col.iter().find(|l| l.holds(Rich::Oil) > 0 || l.holds(Rich::Gas) > 0).unwrap();
    assert!(matches!(host.rock, Rock::Sandstone | Rock::Limestone | Rock::Chalk), "held in a reservoir rock");
    let dry = column(&past, Kind::Continent, 0.7, 0.0, [0.5, 0.5], &Strata { oil: 0.0, ..Strata::default() });
    assert!(dry.iter().all(|l| l.holds(Rich::Oil) == 0 && l.holds(Rich::Gas) == 0), "the oil knob at 0 gives none");
}

#[test]
fn ocean_floor_is_basalt_and_a_column_keeps_few_layers() {
    let s = Strata::default();
    let deep = era(0, What::Nothing, -5000, Koppen::Af, 0.0);
    let unmade = Era { what: What::Unmade, ..deep };
    let col = column(&[unmade, deep, deep], Kind::Ocean, 0.0, 0.0, [0.5, 0.5], &s);
    assert_eq!(col[0].rock, Rock::Basalt);
    assert_eq!(col[0].era, 2, "the floor was made in the second era");
    // a long and busy past stays within the bound
    let mut past = Vec::new();
    for k in 0..40 {
        past.push(match k % 4 {
            0 => era(5, What::Shelf, -200, Koppen::Af, 0.0),
            1 => era(20, What::Nothing, 100, Koppen::BWh, 0.0),
            2 => era(40, What::Shelf, -400, Koppen::Cfb, 0.0),
            _ => era(3, What::Nothing, 50, Koppen::Af, 0.0),
        });
    }
    let col = column(&past, Kind::Continent, 0.6, 0.0, [0.8, 0.8], &s);
    assert!(col.len() <= MAX_LAYERS, "{} layers", col.len());
}

#[test]
fn every_land_cell_of_a_planet_has_a_column_and_the_riches_are_there() {
    let s = Settings { n: 64, eras: 6, steps: 4, ..Settings::default() };
    let p = make(2, &s);
    let bad = faults(&p);
    assert!(bad.is_empty(), "{}", bad.join("; "));
    let land: Vec<usize> = (0..p.grid.cells()).filter(|&c| p.is_land(c)).collect();
    assert!(land.iter().all(|&c| p.rock.count(c) > 0 && p.rock.surface(c).is_some()));
    for r in [Rich::Coal, Rich::Iron] {
        assert!(land.iter().any(|&c| p.rock.near(c, r)), "some land near {}", r.name());
    }
    // with every rich knob at 0 there are none
    let none = Settings { rock: Strata { coal: 0.0, riches: 0.0, oil: 0.0, ..Strata::default() }, ..s.clone() };
    let q = make(2, &none);
    assert!(q.rock.layers.iter().all(|l| l.rich == [Rich::None; 2] || l.rich.contains(&Rich::Salt)), "only salt is left with the knobs at 0");
    assert_eq!(p.fingerprint(), q.fingerprint(), "the rock's knobs move nothing of stages 1 and 2");
}
