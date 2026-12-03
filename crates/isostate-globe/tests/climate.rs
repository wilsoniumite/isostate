//! The climate's parts: Köppen's classes of real places from their normals,
//! Thornthwaite's evaporation, and the climate of a made-up planet whose
//! answers are known in kind.

use isostate_globe::climate::{self, Group, Koppen, Past, Sky, classify, thornthwaite};
use isostate_globe::grid::{Grid, from_lat_lon};

/// Monthly normals, rounded, of six places (mean °C and mm), and their class.
#[test]
fn real_places_get_their_classes() {
    let places: [(&str, [f32; 12], [f32; 12], bool, Koppen); 7] = [
        (
            "Singapore",
            [26.5, 27.0, 27.5, 28.0, 28.3, 28.3, 27.9, 27.9, 27.6, 27.6, 27.0, 26.5],
            [234.0, 115.0, 170.0, 154.0, 171.0, 130.0, 158.0, 175.0, 169.0, 193.0, 256.0, 287.0],
            true,
            Koppen::Af,
        ),
        ("Cairo", [14.0, 15.0, 18.0, 21.0, 25.0, 27.0, 28.0, 28.0, 26.0, 24.0, 19.0, 15.0], [5.0, 4.0, 4.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 3.0, 6.0], true, Koppen::BWh),
        ("London", [5.0, 5.0, 7.0, 9.0, 13.0, 16.0, 18.0, 18.0, 15.0, 12.0, 8.0, 6.0], [55.0, 41.0, 42.0, 44.0, 49.0, 45.0, 45.0, 50.0, 49.0, 69.0, 59.0, 55.0], true, Koppen::Cfb),
        ("Rome", [8.0, 9.0, 11.0, 14.0, 18.0, 22.0, 25.0, 25.0, 21.0, 17.0, 12.0, 9.0], [67.0, 73.0, 58.0, 81.0, 53.0, 34.0, 19.0, 37.0, 73.0, 113.0, 115.0, 81.0], true, Koppen::Csa),
        ("Moscow", [-6.5, -6.7, -1.0, 6.0, 13.0, 17.0, 19.0, 17.0, 11.0, 5.0, -1.0, -5.0], [52.0, 41.0, 35.0, 37.0, 49.0, 80.0, 85.0, 82.0, 68.0, 71.0, 55.0, 52.0], true, Koppen::Dfb),
        ("Yakutsk", [-39.0, -34.0, -20.0, -5.0, 7.0, 16.0, 19.0, 15.0, 6.0, -8.0, -28.0, -37.0], [9.0, 8.0, 6.0, 9.0, 18.0, 32.0, 39.0, 39.0, 23.0, 17.0, 15.0, 10.0], true, Koppen::Dfd),
        ("Sydney", [23.0, 23.0, 22.0, 19.0, 16.0, 13.0, 12.0, 14.0, 16.0, 18.0, 20.0, 22.0], [100.0, 120.0, 130.0, 125.0, 120.0, 130.0, 100.0, 80.0, 70.0, 75.0, 85.0, 75.0], false, Koppen::Cfa),
    ];
    for (name, t, p, north, want) in places {
        assert_eq!(classify(&t, &p, north), want, "{name}");
    }
}

#[test]
fn thornthwaite_gives_londons_evaporation() {
    let t = [5.0, 5.0, 7.0, 9.0, 13.0, 16.0, 18.0, 18.0, 15.0, 12.0, 8.0, 6.0];
    let pet: f64 = thornthwaite(&t, 51.5f64.to_radians(), 23.4f64.to_radians()).iter().sum();
    // Thornthwaite's method gives London about 600 to 700 mm a year
    assert!((550.0..750.0).contains(&pet), "London's evaporation {pet:.0} mm");
}

#[test]
fn the_past_byte_keeps_what_it_is_given() {
    let b = Past::new(Koppen::Aw, false, true);
    assert_eq!(b.group(), Some(Group::A));
    assert!(b.dry() && b.sea() && !b.ice() && !b.wet_tropical());
    let b = Past::new(Koppen::Af, false, false);
    assert!(b.wet_tropical() && !b.sea());
    let b = Past::new(Koppen::EF, true, false);
    assert_eq!(b.group(), Some(Group::E));
    assert!(b.ice() && !b.dry());
    assert_eq!(Past::UNSET.group(), None);
}

/// A made-up planet: sea everywhere but one continent, a band 50 degrees wide
/// in longitude from 60 north to 60 south, 300 m high, with a ridge of 2,500 m
/// running north and south down its middle.
fn banded() -> (Grid, Vec<f32>) {
    let g = Grid::new(64, 350.0);
    let h: Vec<f32> = (0..g.cells())
        .map(|c| {
            let (lat, lon) = g.lat_lon(c);
            let (lat, lon) = (lat.to_degrees(), lon.to_degrees());
            if lat.abs() < 60.0 && lon.abs() < 25.0 {
                300.0 + 2200.0 * (-(lon / 4.0).powi(2)).exp() as f32
            } else {
                -3000.0
            }
        })
        .collect();
    (g, h)
}

#[test]
fn a_made_up_continent_has_its_belts() {
    let (g, h) = banded();
    let c = climate::run(&g, &h, &Sky::default(), 0.0);
    let at = |lat: f64, lon: f64| c.at(from_lat_lon(lat.to_radians(), lon.to_radians()));
    // the equator is warmer than 50 degrees, and wetter than the subtropics
    assert!(c.t_ann[at(0.0, 15.0)] > c.t_ann[at(50.0, 15.0)] + 15.0);
    assert!(c.rain_ann[at(2.0, 20.0)] > 2.0 * c.rain_ann[at(25.0, 15.0)], "equator {} against 25 degrees {}", c.rain_ann[at(2.0, 20.0)], c.rain_ann[at(25.0, 15.0)]);
    // the southern hemisphere's seasons are the other way
    assert!(c.temp_c[6][at(45.0, 15.0)] > c.temp_c[0][at(45.0, 15.0)] + 5.0);
    assert!(c.temp_c[0][at(-45.0, 15.0)] > c.temp_c[6][at(-45.0, 15.0)] + 5.0);
    // the land's year swings more than the sea's at the same latitude
    let swing = |k: usize| (0..12).map(|m| c.temp_c[m][k]).fold(f32::MIN, f32::max) - (0..12).map(|m| c.temp_c[m][k]).fold(f32::MAX, f32::min);
    assert!(swing(at(50.0, 15.0)) > swing(at(50.0, 90.0)) + 5.0);
    // in the westerlies the ridge's west side, facing the wind, is wetter than its east
    assert!(c.rain_ann[at(48.0, -4.0)] > 1.5 * c.rain_ann[at(48.0, 6.0)], "west {} against east {}", c.rain_ann[at(48.0, -4.0)], c.rain_ann[at(48.0, 6.0)]);
    // in the trades, the other way about
    assert!(c.rain_ann[at(-12.0, 6.0)] > 1.5 * c.rain_ann[at(-12.0, -4.0)], "east {} against west {}", c.rain_ann[at(-12.0, 6.0)], c.rain_ann[at(-12.0, -4.0)]);
    // the poles are cold and dry
    assert!(c.t_ann[at(85.0, 0.0)] < -5.0);
    // there is tropical, dry and temperate land
    let g3 = c.land_groups();
    assert!(g3[0] > 0.05 && g3[1] > 0.05 && g3[2] > 0.05, "groups {g3:?}");
}

#[test]
fn the_glacial_maximum_is_colder_with_more_land_and_ice() {
    let (g, h) = banded();
    let sky = Sky::default();
    let now = climate::run(&g, &h, &sky, 0.0);
    let ice = climate::glacial(&g, &h, &sky);
    let land = |l: &[bool]| l.iter().filter(|&&v| v).count();
    assert!(land(&ice.land) >= land(&now.land));
    for k in 0..g.cells() {
        if now.land[k] {
            assert!(ice.climate.t_ann[k] < now.t_ann[k]);
        }
    }
    assert!(ice.ice_share() >= now.ice_share());
}

#[test]
fn less_squeeze_carries_the_rain_farther_inland() {
    let (g, h) = banded();
    let full = climate::run(&g, &h, &Sky::default(), 0.0);
    let none = climate::run(&g, &h, &Sky { squeeze: 0.0, ..Sky::default() }, 0.0);
    // in the westerlies, the continent's east edge lies 50 degrees of longitude
    // (about 200 km) downwind of the sea
    let k = full.at(from_lat_lon(45f64.to_radians(), 22f64.to_radians()));
    assert!(none.rain_ann[k] > 1.3 * full.rain_ann[k], "none {} against full {}", none.rain_ann[k], full.rain_ann[k]);
}
