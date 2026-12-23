//! What happens where plates meet: floor sinks and fire rises over it, land crumples,
//! a rift opens. Kept for the points of the crust themselves, which carry it with them.

use super::Floats;
use super::plates::{Claim, NOBODY, Plate};
use crate::Net;
use crate::net::LOT;
use crate::net::arrow::*;
use crate::net::grain::Grain;
use crate::net::spread::{Near, nearness};
use base::maths;
use rayon::prelude::*;
use std::cmp::Ordering;
use std::collections::BTreeMap;

base::givens! { pub(crate) GIVENS:
    /// How much thicker an arc's crust grows for each kilometre of floor that sinks beneath it, over a belt some sixteen kilometres wide. Of these 1.8 cubic kilometres for each square kilometre of floor one is new melt, as on the Earth, and the rest is crust pushed together, which the rim before the range loses.
    ARC_GROWS = 0.11, "km of crust a km of floor", Chosen, "so that a range takes an age to stand; new melt: 3 km³ a year over 3 km² of sinking floor, Clift and others 2009";
    /// What the rim before an arc loses for each square kilometre of floor: half a cubic kilometre goes down with the floor, and the rest into the range.
    RIM_GNAWED = 1.25, "km³ a km²", Unchecked, "1.4 to 1.7 km³ a year are dragged down, Clift and Vannucchi 2004; the arc of the Jurassic stands on the coast of Chile";
    GNAWED_WIDE = 11.0, "km", Chosen, "the ground between a trench and its arc, less where it is hidden under water";
    /// The same where the upper plate is itself sea floor: strings of islands.
    ISLES_GROW = 0.17, "km of crust a km of floor", Chosen, "an arc comes out of the sea in one to two ages, as the Marianas and Japan did";
    /// How much thicker two lands grow where they push into each other.
    MEETING_GROWS = 0.30, "km of crust a km of closing", Chosen, "India went 2,000 km into Asia and doubled its crust over a belt as wide";
    /// Where fire stands behind the trench: the floor has to go down a hundred kilometres before it sweats, and slides in at about seventy degrees here.
    ARC_BEHIND = 26.0, "km", Chosen, "110 to 300 on the Earth, drawn in with everything else on a small ball";
    /// From the arc on as far inland as this the rock below the plate is hot.
    HOT_WIDE = 95.0, "km", Chosen, "250 to 900 on the Earth, Hyndman, Currie and Mazzotti 2005; drawn in like the arcs";
    /// Half the width of the folded belt between two lands.
    BELT = 28.0, "km", Chosen, "the Alps are 150 across";
    /// How far a load bends the crust beside it, and how deep for each kilometre of closing.
    BEND_WIDE = 22.0, "km", Chosen, "the Ganges plain is 300 across";
    BEND_DEEP = 14.0, "m a km of closing", Chosen, "basins before ranges hold two to six kilometres of rock; half of it is the rock's own weight";
    /// How far in from a tearing rim the land is stretched.
    RIM_WIDE = 10.0, "km", Chosen, "with the torn ground before it a quarter of the Atlantic's margins, which are 50 to 150 wide; drawn in like the arcs";
    /// Kilometres of pulling that thin the crust by the better part of a half.
    STRETCH = 25.0, "km", Chosen, "the margins of the Atlantic are 50 to 150 wide";
}

/// How a point at the rim of its plate stands to its neighbour.
#[derive(Clone, Copy, Debug)]
pub(super) struct Edge {
    pub at: u32,
    pub mine: u8,
    pub theirs: u8,
    /// Kilometres in a million years: coming together above nought, and sliding past.
    pub closing: f64,
    pub sliding: f64,
    /// Straight out of the plate.
    pub out: Arrow,
    pub my_land: bool,
    /// Is there whole land on both sides, too light to go down?
    pub meet: bool,
    /// Does my side go under?
    pub sinks: bool,
}

/// Every place whose neighbour belongs to another plate.
pub(super) fn edges(net: &Net, plates: &[Plate], claims: &[Claim], owner: &[u8], floats: &[Floats], rank: &[[f64; 2]], radius_km: f64) -> Vec<Edge> {
    let lies = |x: usize| if claims[x].top == NOBODY { Floats::Floor } else { floats[claims[x].from as usize] };
    (0..net.len())
        .into_par_iter()
        .with_min_len(LOT)
        .filter_map(|x| {
            let mine = owner[x];
            let at = net.arrow(x);
            let (mut out, mut theirs, mut count, mut sorts) = ([0.0; 3], NOBODY, 0, [0; 3]);
            for y in net.around(x) {
                let b = owner[*y as usize];
                if b == mine { continue; }
                if theirs == NOBODY { theirs = b; }
                if b != theirs { continue; }
                out = add(out, sub(net.arrow(*y as usize), at));
                sorts[lies(*y as usize) as usize] += 1;
                count += 1;
            }
            if theirs == NOBODY { return None; }
            let out = unit(along_ground(at, out));
            let v = sub(plates[mine as usize].moves(at, radius_km), plates[theirs as usize].moves(at, radius_km));
            let closing = dot(v, out);
            let here = lies(x);
            let there = if sorts[2] * 2 > count { Floats::Land } else if sorts[0] * 2 < count { Floats::ThinLand } else { Floats::Floor };
            let my_land = here != Floats::Floor;
            let sinks = match here.cmp(&there) {
                Ordering::Greater => false,
                Ordering::Less => true,
                Ordering::Equal => rank[mine as usize][my_land as usize] < rank[theirs as usize][my_land as usize],
            };
            let meet = here == Floats::Land && there == Floats::Land;
            Some(Edge { at: x as u32, mine, theirs, closing, sliding: long(sub(v, times(out, closing))), out, my_land, meet, sinks })
        })
        .collect()
}

/// What an age has done to each point of the crust.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Deed {
    /// Kilometres of crust gained.
    pub thick: f32,
    /// How much fire rose over sinking floor, about 1 for a full age of it.
    pub arc: f32,
    /// How hard it was folded, about 1 in the heart of a range.
    pub fold: f32,
    /// Of that, by two lands meeting.
    pub met: f32,
    /// Kilometres it was pulled apart.
    pub rift: f32,
    /// Metres bent down by a load beside it, or up on the shoulder of a rift.
    pub bend: f32,
    /// Sea floor scraped up on land.
    pub scraped: f32,
    /// How much hotter it grew below, about 1 for a full age behind an arc.
    pub heat: f32,
}

/// A hill of height 1 and half-width 1.
#[inline]
pub(super) fn hill(x: f64) -> f64 {
    let t = 1.0 - x * x;
    if t > 0.0 { t * t } else { 0.0 }
}

pub(super) struct Step<'a> {
    pub net: &'a Net,
    pub radius_km: f64,
    pub plates: &'a [Plate],
    /// As the age began.
    pub plate: &'a [u8],
    pub land: &'a [bool],
    pub owner: &'a [u8],
    pub edges: &'a [Edge],
    pub years: f64,
    pub last: bool,
    pub stiff: f64,
    pub islands: f64,
    pub grain: Grain,
}

/// One step of an age: every point looks how far the rim of its plate is, and what
/// happens there.
pub(super) fn work(s: &Step, deeds: &mut [Deed]) {
    let places: Vec<u32> = s.edges.iter().map(|e| e.at).collect();
    let wide = s.stiff.sqrt();
    let near = nearness(s.net, s.radius_km, &places, 95.0 * wide, |a, b| s.owner[a] == s.owner[b]);
    deeds.par_chunks_mut(LOT).enumerate().for_each(|(lot, deeds)| {
        let mut last = usize::MAX;
        for (i, deed) in deeds.iter_mut().enumerate() {
            let q = lot * LOT + i;
            let k = s.plate[q];
            if k == NOBODY { continue; }
            let home = s.net.arrow(q);
            let there = s.plates[k as usize].turned.on(home);
            let x = if last == usize::MAX { s.net.nearest_to(there) } else { s.net.nearest_from(there, last) };
            last = x;
            // Under another plate, or far inside its own.
            if s.owner[x] != k || !near[x].is_some() { continue; }
            touch(s, &s.edges[near[x].from as usize], near[x], home, s.land[q], wide, deed);
        }
    });
}

fn touch(s: &Step, e: &Edge, near: Near, home: Arrow, land: bool, wide: f64, deed: &mut Deed) {
    let km = times(home, s.radius_km);
    // Ranges are not drawn with a ruler: nearness is uneven, and so is strength along
    // the belt, which leaves passes between the high parts.
    let d = (near.km as f64 + 7.0 * wide * s.grain.heap(times(km, 1.0 / 34.0), 3, 0.5)).max(0.0);
    let vary = (1.0 + 0.8 * s.grain.other(1).heap(times(km, 1.0 / 55.0), 3, 0.5)).max(0.15);
    let mut give = |thick: f64, arc: f64, fold: f64, met: f64, bend: f64| {
        deed.thick += thick as f32;
        deed.arc += arc as f32;
        deed.fold += fold as f32;
        deed.met += met as f32;
        deed.bend += bend as f32;
    };
    if e.closing > 0.0 {
        let c = e.closing * s.years;
        if land && e.meet {
            let half = BELT.value * wide * s.stiff.sqrt();
            let b = hill(d / half);
            give(MEETING_GROWS.value * c * b * vary, 0.0, c * b / 45.0, c * b / 45.0, 0.0);
            // Behind the belt the high country goes on, lower; before it the crust bends
            // down under the load and makes a trough that rivers fill.
            let away = d - half - BEND_WIDE.value * wide;
            give(0.03 * c * hill(d / (85.0 * wide)), 0.0, 0.0, 0.0, -BEND_DEEP.value * c * hill(away / (BEND_WIDE.value * wide)));
        } else if e.sinks {
            // The floor bends down into its trench. Only the last of it is there to see.
            if s.last { give(0.0, 0.0, 0.0, 0.0, -1800.0 * (1.0 - d / 13.0).max(0.0)); }
        } else if land {
            let b = hill((d - ARC_BEHIND.value * wide) / (15.0 * wide));
            give(ARC_GROWS.value * c * b * vary, c * b / 100.0, c * b / 320.0, 0.0, -5.0 * c * hill((d - 72.0 * wide) / (BEND_WIDE.value * wide)));
            let hot = maths::ease(0.4 * ARC_BEHIND.value * wide, ARC_BEHIND.value * wide, d) * (1.0 - maths::ease(0.65 * HOT_WIDE.value * wide, HOT_WIDE.value * wide, d));
            deed.heat += (c / 100.0 * hot) as f32;
            // Slivers of the sinking floor are scraped off at the rim, and the rim itself is
            // gnawed: some of it is dragged down, some is pushed together into the range.
            if d < GNAWED_WIDE.value {
                give(-c * (1.0 / GNAWED_WIDE.value) * RIM_GNAWED.value, 0.0, c / 400.0, 0.0, 0.0);
                deed.scraped += (c / 100.0) as f32;
            }
        } else if !e.my_land {
            // Single volcanoes along a line, and islands where one has grown tall.
            let b = hill((d - 21.0) / 10.0);
            let peak = (s.grain.other(2).at(times(km, 1.0 / 12.0)) * 2.2).max(0.0);
            give(s.islands * ISLES_GROW.value * c * b * (0.30 + 1.3 * peak), c * b / 100.0, 0.0, 0.0, 0.0);
        }
    } else if land {
        let o = -e.closing * s.years;
        deed.rift += (o * hill(d / RIM_WIDE.value)) as f32;
        if s.last { give(0.0, 0.0, 0.0, 0.0, 380.0 * hill((d - 15.0) / 9.0) * vary); }
    }
    if land && e.sliding > e.closing.abs() {
        // Sliding past each other two lands tear into short ridges and hollows.
        let o = e.sliding * s.years * hill(d / 12.0);
        give(0.02 * o * s.grain.other(3).at(times(km, 1.0 / 9.0)), 0.0, o / 400.0, 0.0, 0.0);
    }
}

/// What the rims do to the plates: a sinking floor pulls its plate along, and two lands
/// that meet hold each other fast. Gives how many kilometres of land each pair has in
/// touch.
pub(super) fn push_and_pull(plates: &mut [Plate], edges: &[Edge], net: &Net, spacing_km: f64, speed: f64, years: f64) -> BTreeMap<(u8, u8), f64> {
    let mut pull = vec![([0.0; 3], 0.0f64); plates.len()];
    let mut touch: BTreeMap<(u8, u8), f64> = BTreeMap::new();
    for e in edges {
        if e.closing <= 0.0 { continue; }
        if e.meet {
            // Each pair is seen from both sides; half to each.
            *touch.entry((e.mine.min(e.theirs), e.mine.max(e.theirs))).or_default() += spacing_km / 2.0;
        } else if e.sinks {
            let p = &mut pull[e.mine as usize];
            p.0 = add(p.0, cross(net.arrow(e.at as usize), e.out));
            p.1 += 1.0;
        }
    }
    for (k, (toward, count)) in plates.iter_mut().zip(&pull) {
        if !k.alive() { continue; }
        k.spin = add(k.spin, times(sub(k.drive, k.spin), 1.0 - maths::exp(-years / 14.0)));
        if *count > 0.0 {
            let strong = (count * spacing_km / 350.0).min(1.0) * 0.4 * speed * (years / 6.25).min(1.0);
            k.spin = add(k.spin, times(times(*toward, 1.0 / count), strong));
        }
    }
    for ((a, b), km) in &touch {
        let (a, b) = (*a as usize, *b as usize);
        let hold = 1.0 - maths::exp(-km / 110.0 * years / 6.25);
        let (wa, wb) = (plates[a].area_km2, plates[b].area_km2);
        let mean = |p: Arrow, q: Arrow| times(add(times(p, wa), times(q, wb)), 1.0 / (wa + wb));
        let (spin, drive) = (mean(plates[a].spin, plates[b].spin), mean(plates[a].drive, plates[b].drive));
        for k in [a, b] {
            let p = &mut plates[k];
            p.spin = add(p.spin, times(sub(spin, p.spin), hold));
            p.drive = add(p.drive, times(sub(drive, p.drive), hold * 0.7));
        }
    }
    touch
}
