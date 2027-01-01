//! From a planet to a land: the order of the work, and what each tract is like.

use crate::border::{Borders, loops};
use crate::drain::{Along, Drain};
use crate::finder::{FINE_BOX_CM, side_cm};
use crate::given::*;
use crate::mesh::Mesh;
use crate::pieces::{self, Pieces, triangle_key, water_of};
use crate::rivers::{self, Runs};
use crate::shapes;
use crate::sheet::{NONE, Sheet, choose, in_boxes, join};
use crate::{Beside, Finder, Holding, Land, Lode, Strata, Terrain, Tract, Use};
use base::*;
use facts::Catalogue;
use planet::{Bed, Planet, Region};
use rayon::prelude::*;
use std::sync::Arc;

/// Since when the land has been there: before anybody counted. Far enough back for every
/// question and near enough that days can still be taken from one another.
pub(crate) const LONG_AGO: Day = Day(-1_000_000);

pub(crate) fn cut(planet: &Planet, region: &Region, all: &Catalogue) -> Land {
    let radius_km = planet.settings.radius_km;
    let mut land = Land { region: region.clone(), radius_km, ..Land::default() };
    let chance = Chance::new(planet.settings.seed).why("the net of a region");

    // The net, halved until its sides are nearest to the length wanted.
    let mut s = Sheet::lay(planet, region);
    if s.triangles.is_empty() { return land; }
    while s.side_m() > NET_M.value * std::f64::consts::SQRT_2 { s.finer(all, chance); }
    s.arrange(FINE_BOX_CM);
    s.dry_the_tips();

    let mesh = Mesh::of(&s);
    let inside: Vec<bool> = mesh.middle.par_iter().map(|m| region.outline.holds(*m)).collect();
    let drain = Drain::find(&s, &mesh);
    let runs = Runs::find(&s, &mesh, &inside);
    let pieces = pieces::cut(&s, &mesh, &drain, &inside, chance);
    let borders = Borders::find(&s, &mesh, &pieces, &|v| runs.through(&s, v));

    let (ponds, first_lake, lake_of) = rivers::lakes(&s, &mesh, &borders, planet);
    let (reaches, reach_of) = rivers::reaches(&s, &runs, &borders, planet, &first_lake);
    let water = rivers::wet(&s, &mesh, &lake_of, &reach_of);

    let maker = Maker { s: &s, mesh: &mesh, drain: &drain, pieces: &pieces, borders: &borders, reach_of: &reach_of, reaches: &reaches, planet };
    let mut tracts: Vec<Tract> = (0..pieces.lists.len()).into_par_iter().map(|p| maker.tract(p)).collect();
    // The coast is known once all are there.
    let sea: Vec<bool> = pieces.lists.iter().map(|l| water_of(&s, l[0] as usize) == 1).collect();
    for (i, t) in tracts.iter_mut().enumerate() {
        t.by_sea = sea[i] || t.beside.iter().any(|b| sea[b.tract.index()]);
    }

    let in_255 = |x: f32| (x.clamp(0.0, 1.0) * 255.0).round() as u8;
    let terrain = Terrain {
        points: s.at.clone(),
        height_m: s.height.iter().map(|h| *h as f32).collect(),
        rock: s.rock.clone(),
        cover_m: s.cover.clone(),
        water,
        soil: s.soil.iter().map(|x| in_255(*x)).collect(),
        damp: s.damp.iter().map(|x| in_255(*x)).collect(),
        triangles: s.triangles.clone(),
        tract: pieces.of.iter().map(|p| if *p == NONE { Terrain::NOWHERE } else { TractId(*p) }).collect(),
        strata: strata(planet, region),
        outer: Some(base::geo::Bounds::of(&s.at)),
        finder: Finder::default(),
    };
    land.terrain = Arc::new(terrain);
    land.tracts = Table::from_vec(tracts);
    land.reaches = reaches;
    land.lakes = ponds;
    land.wake();
    land.beds = lodes(planet, region, &land.terrain);
    // Whoever begins or loads a game waits a moment for this; whoever looks at one does not.
    land.names();
    land
}

/// The older, wider net under the region, with its layers.
fn strata(planet: &Planet, region: &Region) -> Strata {
    if planet.layers.len() < planet.old_net.len() || planet.old_net.is_empty() { return Strata::default(); }
    // Three rows of points beyond the border, so that the border itself lies between points.
    let km2 = planet.old_net.area_km2.iter().map(|a| *a as f64).sum::<f64>() / planet.old_net.len() as f64;
    let beyond = 3.0 * maths::sqrt(km2.max(0.01)) * 1000.0 + BEYOND_KM.value * 1000.0;
    let chosen = choose(&planet.old_net, region, planet.settings.radius_km, beyond);
    let points: Vec<Spot> = chosen.iter().map(|c| c.1).collect();
    let triangles = join(&planet.old_net, &chosen);
    let box_cm = side_cm(&points, &triangles);
    Strata {
        layers: chosen.iter().map(|c| planet.layers[c.0 as usize].clone()).collect(),
        triangles: in_boxes(&points, triangles, box_cm),
        points,
        finder: Finder::default(),
    }
}

/// The planet's beds that reach into the region, with the part of their ore that lies in it.
///
/// The middle of a bed may lie further beyond the border than the surface goes. How high the ground is there the planet knows, which put the bed so
/// many metres below it. As long as such ground counted as the level of the sea, coal that comes to the surface in a land 250 metres high lay 250 metres deep.
fn lodes(planet: &Planet, region: &Region, terrain: &Terrain) -> Table<BedId, Lode> {
    let radius = planet.settings.radius_km;
    let mut out = Table::new();
    for (_, bed) in planet.beds.iter() {
        let Some(edge) = outline_of(bed, region, radius) else { continue };
        let share = shapes::common_m2(&edge, &region.outline) / edge.area_m2().max(1.0);
        if share <= 0.001 { continue; }
        // Rounding may not make more of it than there is.
        let share = share.min(1.0);
        let ground = |s: Spot| terrain.height_at(s).unwrap_or_else(|| f64::from(planet.skin.height[planet.net.nearest(bed.middle)]));
        out.add(Lode::lying(bed.clone(), edge, share, region, radius, ground));
    }
    out
}

fn outline_of(bed: &Bed, region: &Region, radius_km: f64) -> Option<Ring> {
    let spots: Option<Vec<Spot>> = bed.edge.iter().map(|w| region.to_spot(*w, radius_km)).collect();
    if let Some(ring) = spots.and_then(|s| shapes::tidy(&Ring(s))) { return Some(ring); }
    // A vein or a pipe that the planet knows only as a point: as wide as it is thick.
    let middle = region.to_spot(bed.middle, radius_km)?;
    let half = (bed.thick_m as f64).max(20.0);
    Some(Ring((0..8).map(|i| middle.step(maths::TAU * i as f64 / 8.0, half)).collect()))
}

struct Maker<'a> {
    s: &'a Sheet,
    mesh: &'a Mesh,
    drain: &'a Drain,
    pieces: &'a Pieces,
    borders: &'a Borders<'a>,
    reach_of: &'a [Option<ReachId>],
    reaches: &'a Table<ReachId, crate::Reach>,
    planet: &'a Planet,
}

impl Maker<'_> {
    fn tract(&self, p: usize) -> Tract {
        let (s, mesh) = (self.s, self.mesh);
        let list = &self.pieces.lists[p];
        let round = loops(s, mesh, list, |o| self.pieces.of[o as usize] == p as u32);
        let edge = self.borders.ring(&round[0]);
        let area_m2 = shapes::whole_m2(&edge);
        let middle = shapes::inner_spot(&edge);

        // What it is like, triangle by triangle
        let (mut all, mut soil, mut damp, mut height) = (0.0f64, 0.0, 0.0, 0.0);
        let mut slopes: Vec<(f32, f64)> = Vec::with_capacity(list.len());
        let mut rocks: Vec<(RockId, f64)> = Vec::new();
        let mut lands: Vec<(u8, f64)> = Vec::new();
        let (mut warm, mut rain, mut sky_height) = ([0.0f64; 12], [0.0f64; 12], 0.0f64);
        fn count<T: PartialEq>(list: &mut Vec<(T, f64)>, what: T, m2: f64) {
            match list.iter_mut().find(|r| r.0 == what) {
                Some(r) => r.1 += m2,
                None => list.push((what, m2)),
            }
        }
        let skin = &self.planet.skin;
        for t in list {
            let t = *t as usize;
            let m2 = mesh.m2[t];
            all += m2;
            slopes.push((mesh.slope[t], m2));
            for v in s.triangles[t] {
                let v = v as usize;
                let part = m2 / 3.0;
                soil += s.soil[v] as f64 * part;
                damp += s.damp[v] as f64 * part;
                height += s.surface(v) * part;
                count(&mut rocks, s.rock[v], part);
                let sky = s.sky[v] as usize;
                count(&mut lands, skin.old_land[sky], part);
                sky_height += (skin.height[sky] as f64).max(0.0) * part;
                for m in 0..12 {
                    warm[m] += skin.warmth[sky][m] as f64 * part;
                    // Kept by the planet in steps of 4 mm.
                    rain[m] += skin.rain[sky][m] as f64 * 4.0 * part;
                }
            }
        }
        let all = all.max(1.0);
        let height = height / all;
        let colder = LAPSE_C_KM.value * (height.max(0.0) - sky_height / all) / 1000.0;
        let most = |l: &[(RockId, f64)]| l.iter().max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0))).map(|r| r.0);
        let old_land = lands.iter().max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0))).map_or(0, |r| r.0);
        slopes.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut half = all / 2.0;
        let slope = slopes.iter().find(|x| { half -= x.1; half <= 0.0 }).map_or(0.0, |x| x.0);

        // Who lies beside it, and which water between
        let mut sides: Vec<(u32, Option<ReachId>, f64)> = Vec::new();
        for t in list {
            let c = s.triangles[*t as usize];
            for k in 0..3 {
                let o = mesh.across[*t as usize][k];
                let other = if o == NONE { NONE } else { self.pieces.of[o as usize] };
                if other == p as u32 { continue; }
                let (a, b) = (c[k], c[(k + 1) % 3]);
                let over = match self.drain.along(s, a, b) {
                    Along::River(up) => self.reach_of[up as usize],
                    _ => None,
                };
                let m = s.at[a as usize].far(s.at[b as usize]);
                match sides.iter_mut().find(|x| x.0 == other && x.1 == over) {
                    Some(x) => x.2 += m,
                    None => sides.push((other, over, m)),
                }
            }
        }
        sides.sort_by_key(|x| (x.0, x.1));
        let mut beside: Vec<Beside> = Vec::new();
        let mut i = 0;
        while i < sides.len() {
            let other = sides[i].0;
            let same: Vec<_> = sides[i..].iter().take_while(|x| x.0 == other).copied().collect();
            i += same.len();
            if other == NONE { continue; }
            let whole: f64 = same.iter().map(|x| x.2).sum();
            // A river counts as lying between them when it does so for half the way.
            let over = same.iter().filter(|x| x.1.is_some()).max_by(|a, b| a.2.total_cmp(&b.2)).filter(|x| x.2 * 2.0 >= whole).and_then(|x| x.1);
            beside.push(Beside { tract: TractId(other), border_m: whole as f32, over });
        }
        // The largest river on its border is the one it is said to lie on.
        let river = sides.iter().filter_map(|x| x.1).max_by(|a, b| {
            let size = |r: &ReachId| self.reaches[*r].wide_m;
            size(a).total_cmp(&size(b)).then(b.cmp(a))
        });

        let under_water = water_of(s, list[0] as usize) > 0;
        // Half the river's width lies on each side of the line between two banks.
        let river_m2: f64 = sides.iter().filter_map(|x| x.1.map(|r| x.2 * self.reaches[r].wide_m as f64 / 2.0)).sum();
        let water = if under_water { area_m2 } else { (river_m2.round() as i64).clamp(0, Tract::most_river(area_m2)) };
        let mut held = Vec::with_capacity(2);
        for (what, m2) in [(Use::Wild, area_m2 - water), (Use::Water, water)] {
            if m2 > 0 { held.push(Holding { what, m2, holder: Party::Nobody, since: LONG_AGO }); }
        }

        Tract {
            key: key_of("tract").and(list.iter().map(|t| triangle_key(s, *t)).min().map_or(0, |k| k.0)),
            edge,
            area_m2,
            middle,
            beside,
            rock: most(&rocks).unwrap_or(RockId(0)),
            soil: if under_water { 0.0 } else { (soil / all) as f32 },
            slope,
            height_m: height as f32,
            wet: (damp / all) as f32,
            warmth_c: warm.map(|w| (w / all - colder) as f32),
            rain_mm: rain.map(|r| (r / all) as f32),
            river,
            by_sea: false,
            old_land,
            held,
            homes: Vec::new(),
            from: None,
            since: LONG_AGO,
            into: Vec::new(),
        }
    }
}
