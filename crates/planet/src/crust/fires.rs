//! Fires from far below that stand still while plates pass over them, and rifts that
//! began to tear a land and stopped.

use super::{AGE_MY, Crust, DOME, STEPS};
use super::edges::Deed;
use crate::{Net, Settings};
use crate::net::LOT;
use crate::net::arrow::*;
use crate::net::grain::Grain;
use crate::net::spread::round_about;
use crate::work::Work;
use base::*;
use rayon::prelude::*;

/// A fire from far below: where one of its volcanoes stands on its plate.
pub(super) struct Spot {
    plate: u8,
    home: Arrow,
    wide_km: f64,
    high_m: f64,
}

/// Where a fire stands. It stays there while the plates pass.
fn place_of(fire: Chance) -> Arrow {
    let z = fire.why("z").between(-1.0, 1.0);
    let lon = fire.why("lon").between(0.0, maths::TAU);
    let c = (1.0 - z * z).sqrt();
    [c * maths::cos(lon), c * maths::sin(lon), z]
}

impl Crust {
    /// Volcanoes over fires that stand still, with a life of some ages each. A new fire
    /// that breaks out under land drowns the country in lava first.
    pub(super) fn fires(&self, work: &Work, owner: &[u8], step: usize, spots: &mut Vec<Spot>, said: &mut Vec<Said>) {
        let s = &work.settings;
        for (fire, since) in self.burning(s, work.age as i64) {
            let place = place_of(fire);
            let x = work.net.nearest_to(place);
            let plate = owner[x];
            let home = self.plates[plate as usize].turned.off(place);
            let luck = fire.nth((since as usize * STEPS + step) as i64);
            let strong = fire.why("strong").between(0.7, 1.3);
            if since == 0 && step == 0 && work.age > 0 {
                spots.push(Spot { plate, home, wide_km: 60.0 * strong, high_m: 1500.0 * strong });
                if work.land_crust[work.net.nearest_to(home)] {
                    let floods = Said::new("planet.happens.lava");
                    if !said.contains(&floods) { said.push(floods); }
                }
            }
            if luck.why("breaks out").happens(0.8) {
                spots.push(Spot {
                    plate,
                    home: unit(add(home, times(ground(home).0, luck.why("beside").between(-4.0, 4.0) / s.radius_km))),
                    wide_km: luck.why("wide").between(8.0, 15.0) * strong,
                    high_m: luck.why("high").between(3200.0, 6200.0) * strong,
                });
            }
        }
    }

    /// The fires of an age, and how many ages each has burned. Each place in the list holds
    /// one fire after another, four ages long.
    fn burning(&self, s: &Settings, age: i64) -> Vec<(Chance, i64)> {
        let luck = self.chance.why("fires");
        let count = (5.0 * s.hotspots + luck.why("how many").between(0.0, 0.999)) as i64;
        (0..count)
            .map(|i| {
                let slot = luck.nth(i);
                let turn = age + slot.why("begins").below(4) as i64;
                (slot.nth(turn / 4), turn % 4)
            })
            .collect()
    }

    /// The domes that the fires hold up at a time: where, and how many metres. The hot rock
    /// comes up within a quarter of an age, and the dome sinks again through the last one.
    pub(super) fn domes(&self, s: &Settings, million_years: f64) -> Vec<(Arrow, f64)> {
        let ages = million_years / AGE_MY.value;
        // The end of an age belongs to it.
        let age = (ages - 1e-6).max(0.0).floor();
        self.burning(s, age as i64)
            .into_iter()
            .map(|(fire, since)| {
                let burns = since as f64 + ages - age;
                let stands = maths::ease(0.0, 0.25, burns) * (1.0 - maths::ease(3.0, 4.0, burns));
                (place_of(fire), DOME.value * fire.why("strong").between(0.7, 1.3) * stands)
            })
            .filter(|(_, high)| *high > 1.0)
            .collect()
    }

    /// Now and then a land begins to tear and stops again. A long valley is left, filled
    /// with red sand, lava and the mud of lakes.
    pub(super) fn failed_rifts(&self, work: &Work, deeds: &mut [Deed]) {
        let net = &work.net;
        for (k, plate) in self.plates.iter().enumerate() {
            let luck = self.chance.who(plate.key).nth(work.age as i64).why("tears");
            if !plate.alive() || plate.land_km2 < 20_000.0 || !luck.happens(0.35) { continue; }
            let (e, f) = ground(plate.land_middle);
            let off = |why: &str| luck.why(why).between(-0.35, 0.35);
            let middle = unit(add(plate.land_middle, add(times(e, off("east")), times(f, off("north")))));
            let (e, f) = ground(middle);
            let angle = luck.why("angle").between(0.0, maths::PI);
            let along = add(times(e, maths::cos(angle)), times(f, maths::sin(angle)));
            let across = cross(middle, along);
            let half = luck.why("long").between(40.0, 130.0);
            let rag = Grain::new(luck.why("ragged"));
            deeds.par_iter_mut().enumerate().with_min_len(LOT).for_each(|(q, d)| {
                if work.plate[q] as usize != k || !work.land_crust[q] { return; }
                let v = times(sub(net.arrow(q), middle), work.settings.radius_km);
                let (a, b) = (dot(v, along), dot(v, across) + 9.0 * rag.heap(times(v, 1.0 / 40.0), 4, 0.5));
                if a.abs() > half || b.abs() > 30.0 || dot(net.arrow(q), middle) < 0.0 { return; }
                let deep = (1.0 - (b / 13.0) * (b / 13.0)).max(0.0) * (1.0 - (a / half) * (a / half));
                let shoulder = (1.0 - ((b.abs() - 19.0) / 8.0) * ((b.abs() - 19.0) / 8.0)).max(0.0) * (1.0 - (a / half) * (a / half));
                d.rift += (11.0 * deep) as f32;
                d.bend += (-650.0 * deep + 260.0 * shoulder) as f32;
            });
        }
    }

    /// Metres of lava at every point, from the fires that passed below it in this age.
    pub(super) fn lava(&self, net: &Net, radius_km: f64, owner: &[u8], land: &[bool], spots: &[Spot]) -> Vec<f32> {
        let mut lava = vec![0.0f32; net.len()];
        let rough = Grain::new(self.chance.why("lava"));
        for spot in spots {
            let at = self.plates[spot.plate as usize].turned.on(spot.home);
            let place = net.nearest_to(at) as u32;
            for (x, km) in round_about(net, radius_km, place, spot.wide_km * 1.3) {
                if owner[x] != spot.plate { continue; }
                let ragged = 1.0 + 0.35 * rough.heap(times(net.arrow(x), radius_km / 9.0), 3, 0.6);
                let t = 1.0 - km / (spot.wide_km * ragged.max(0.3));
                if t > 0.0 { lava[x] += (spot.high_m * t * t.sqrt() * if land[x] { 0.4 } else { 1.0 }) as f32; }
            }
        }
        lava
    }
}
