//! What lies in the ground, and what of it people know (design page 14).
//!
//! The land holds every bed from the first day. Here stands which of them somebody has
//! seen: because it shows and people live or pass there, because a shaft or a cutting laid
//! it bare, or because somebody bored for it ([`crate::search`]). Of a find is written down when it was made and in
//! which town. Who has heard of it since says the board (`Board::has_heard_of_bed`).

use crate::{Knowing, given::*, seen::ROUND};
use base::geo::Bounds;
use base::*;
use board::{Call, Happening, LodeLine, Look, Opening, ProjectWhat, Start, Thing, Tray, What, WorksState};
use land::Land;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use ways::PieceWhat;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Below {
    beds: Table<BedId, Vein>,
    /// Holes being bored, for what, and how likely they are thought to be.
    pub boring: Vec<Boring>,
    /// Every hole that was ever sunk. Whoever thinks of another asks what these have told.
    pub sunk: Vec<Sunk>,
    pub wanted: Vec<crate::search::Wanted>,
    /// Beds nobody knows of, by boxes of ten kilometres. Built anew after reading.
    #[serde(skip)]
    boxes: BTreeMap<(i32, i32), Vec<BedId>>,
    #[serde(skip)]
    boxed: usize,
    /// The holes by the same boxes, each by its place in the list, and how many of them are in there.
    #[serde(skip)]
    holes: BTreeMap<(i32, i32), Vec<usize>>,
    #[serde(skip)]
    holed: usize,
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
struct Vein {
    found: Option<Day>,
    by: Option<TownId>,
    /// Share of the bed that has been seen.
    share: f32,
    /// Tonnes there at the last look, and dug in the year before it.
    left_t: f64,
    dug_t: f64,
    /// The heap that it is what lies in, if it is no bed. When that is gone another has its number.
    heap: Option<HeapId>,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub(crate) struct Boring { pub since: Day, pub ore: OreId, pub likely: f32, pub at: Spot, pub holder: Party }

/// A hole that was bored, and of which ores it went into a bed: often into none.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct Sunk { pub day: Day, pub at: Spot, pub deep_m: f32, pub into: Vec<OreId> }

/// Side of a box, in centimetres.
const BOX_CM: i32 = 10 * geo::CM_IN_KM as i32;

fn box_of(s: Spot) -> (i32, i32) { (s.x.div_euclid(BOX_CM), s.y.div_euclid(BOX_CM)) }

fn tonnes(land: &Land, bed: BedId) -> f64 { land.beds[bed].left.iter().map(|a| a.to_f64()).sum() }

fn apart(a: &Bounds, s: Spot) -> f64 {
    Spot::new(s.x.clamp(a.lo.x, a.hi.x.max(a.lo.x)), s.y.clamp(a.lo.y, a.hi.y.max(a.lo.y))).far(s)
}

/// Would a hole so deep at a spot go into this bed, and is there any of it left? Whoever bores into old workings has found nothing.
pub(crate) fn goes_into(land: &Land, bed: BedId, at: Spot, deep_m: f64) -> bool {
    land.beds.get(bed).is_some_and(|l| l.next().is_some() && l.edge.holds(at)) && land.lode_top_m(bed, at).is_some_and(|top| top <= deep_m)
}

impl Below {
    /// Follows the land: beds can be laid down by the player's hand, and what lies in a heap becomes one when it is worth digging.
    ///
    /// People need not find what they have piled up themselves. But it is known as ore from that day, and not from the day on which the first cart was tipped there:
    /// dated by the heap, it stood on the map of a month in which nobody had written it down, and one that had the number of an older heap had its day as well.
    pub fn keep_up(&mut self, land: &Land, day: Day) {
        for bed in land.beds.ids() {
            let heap = land.beds[bed].heap;
            if self.beds.get(bed).is_some_and(|v| v.heap == heap) { continue; }
            let known = heap.and_then(|h| land.heaps.get(h)).map_or(Vein::default(), |h| Vein { found: Some(day), by: h.town, share: 1.0, ..Vein::default() });
            let vein = Vein { left_t: tonnes(land, bed), heap, ..known };
            if let Some(v) = self.beds.get_mut(bed) { *v = vein } else { self.beds.add(vein); }
        }
        for n in self.holed..self.sunk.len() { self.holes.entry(box_of(self.sunk[n].at)).or_default().push(n); }
        self.holed = self.sunk.len();
        if self.boxed == self.beds.len() { return; }
        self.boxes.clear();
        for bed in self.beds.ids().filter(|b| self.beds[*b].found.is_none()) {
            let b = land.beds[bed].edge.bounds();
            if land.beds[bed].edge.0.is_empty() { continue; }
            let (lo, hi) = (box_of(b.lo), box_of(b.hi));
            for x in lo.0..=hi.0 {
                for y in lo.1..=hi.1 { self.boxes.entry((x, y)).or_default().push(bed); }
            }
        }
        self.boxed = self.beds.len();
    }

    pub fn is_known(&self, bed: BedId) -> bool { self.beds.get(bed).is_some_and(|v| v.found.is_some()) }
    pub fn known(&self) -> impl Iterator<Item = BedId> + '_ { self.beds.iter().filter(|(_, v)| v.found.is_some()).map(|(b, _)| b) }
    pub fn known_t(&self, land: &Land, bed: BedId) -> f64 { tonnes(land, bed) * self.beds[bed].share as f64 }
    pub fn dug_t(&self, bed: BedId) -> f64 { self.beds[bed].dug_t }

    /// Beds nobody knows of within so many metres of a spot, seen from above.
    fn hidden_near(&self, land: &Land, at: Spot, within_m: f64) -> Vec<BedId> {
        let around = Bounds::of(&[at]).grown(within_m);
        let (lo, hi) = (box_of(around.lo), box_of(around.hi));
        let mut out = Vec::new();
        for x in lo.0..=hi.0 {
            for y in lo.1..=hi.1 {
                let Some(beds) = self.boxes.get(&(x, y)) else { continue };
                out.extend(beds.iter().copied().filter(|b| !self.is_known(*b) && apart(&land.beds[*b].edge.bounds(), at) <= within_m));
            }
        }
        out.sort_unstable();
        out.dedup();
        out
    }
    /// Beds nobody knows of that a hole of this depth would go into.
    pub fn hidden_under(&self, land: &Land, at: Spot, deep_m: f64) -> Vec<BedId> {
        let mut beds = self.hidden_near(land, at, 0.0);
        beds.retain(|b| goes_into(land, *b, at, deep_m));
        beds
    }

    /// If a bed of an ore, so many square metres across, has its top somewhere between two depths under
    /// a spot, how likely is it that no hole so far would have gone into it?
    ///
    /// Its middle may lie anywhere from which it still reaches under the spot. Of all these places and
    /// of all depths those are left out at which a hole that found none of it would have met it. So a dry
    /// hole says much about the field it stands in and nothing about the next valley, a shallow one says
    /// little about what lies deep, and ten beside one another say hardly more than one.
    pub fn unbored(&self, at: Spot, ore: OreId, across_m2: f64, from_m: f64, to_m: f64) -> f64 {
        const PLACES: usize = 64;
        if to_m <= from_m { return 0.0; }
        let half = maths::sqrt(across_m2.max(1.0) / maths::PI);
        // A country that has bored for a hundred years has twenty thousand holes, and those a day's ride off say nothing here.
        let around = Bounds::of(&[at]).grown(2.0 * half);
        let (lo, hi) = (box_of(around.lo), box_of(around.hi));
        let near = (lo.0..=hi.0).flat_map(|x| (lo.1..=hi.1).filter_map(move |y| self.holes.get(&(x, y)))).flatten().map(|n| &self.sunk[*n]);
        let dry: Vec<&Sunk> = near.chain(&self.sunk[self.holed..]).filter(|s| s.deep_m as f64 > from_m && s.at.far(at) < 2.0 * half && !s.into.contains(&ore)).collect();
        if dry.is_empty() { return 1.0; }
        let left = |i: usize| {
            // Strewn evenly over a disc, like the seeds of a sunflower.
            let out = half * maths::sqrt((i as f64 + 0.5) / PLACES as f64);
            let middle = at.step(i as f64 * maths::TAU * 0.381_966, out);
            let seen_to = dry.iter().filter(|s| s.at.far(middle) <= half).map(|s| s.deep_m as f64).fold(from_m, f64::max);
            (to_m - seen_to).max(0.0) / (to_m - from_m)
        };
        (0..PLACES).map(left).sum::<f64>() / PLACES as f64
    }

    pub fn post(&self, land: &Land, lodes: &mut Table<BedId, LodeLine>) {
        lodes.grow_to(self.beds.len(), LodeLine::default());
        for (bed, v) in self.beds.iter() {
            let known_t = if v.found.is_some() && land.beds.get(bed).is_some() { self.known_t(land, bed) } else { 0.0 };
            lodes[bed] = LodeLine {
                found: v.found,
                by: v.by,
                known_t,
                dug_t: ByYear::of(v.dug_t),
                years_left: (v.dug_t > 0.0 && v.found.is_some()).then(|| (known_t / v.dug_t) as f32),
            };
        }
    }

    pub fn check(&self) -> Vec<String> {
        let odd = |v: &Vein| !(0.0..=1.0).contains(&v.share) || !v.dug_t.is_finite() || v.dug_t < 0.0;
        self.beds.iter().filter(|(_, v)| odd(v)).map(|(b, _)| format!("bed {} is known in a share that cannot be", b.0)).collect()
    }
}

/// What the region knows of its ground on the first day: in old country every bed that
/// shows, on new land those within a day's journey of the landing. Never a hidden seam.
pub(crate) fn first_day(k: &mut Knowing, look: &Look, opening: &Opening) {
    k.below.keep_up(look.land, look.day);
    let mut old = vec![false; look.land.tracts.len()];
    for t in &opening.old_country {
        if let Some(o) = old.get_mut(t.index()) { *o = true; }
    }
    let day = look.given(&DAYS_JOURNEY_KM) * 1000.0;
    let beds: Vec<BedId> = look.land.beds.ids().collect();
    let seen = |bed: &BedId| {
        let lode = &look.land.beds[*bed];
        if !lode.bed.shows || lode.edge.0.is_empty() { return None; }
        let near = opening
            .towns
            .iter()
            .enumerate()
            .map(|(i, t)| (apart(&lode.edge.bounds(), t.at), TownId::new(i)))
            .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        let known = match opening.beginning.start {
            Start::NewLand => near.is_some_and(|n| n.0 <= day),
            _ => look.land.tracts_in(&lode.edge).iter().any(|t| old[t.index()]),
        };
        known.then_some((*bed, near.map(|n| n.1)))
    };
    for (bed, by) in beds.par_iter().map(seen).collect::<Vec<_>>().into_iter().flatten() {
        let v = &mut k.below.beds[bed];
        v.found = Some(look.day);
        v.by = by;
        // People have dug there for longer than anybody remembers.
        v.share = 0.5;
    }
    // And where somebody has bored since, for a game that opens later.
    for (bed, year) in &opening.past.found {
        let Some(v) = k.below.beds.get_mut(*bed) else { continue };
        v.found = Some(Day::of(*year, Month(6), 1).min(look.day));
        v.share = v.share.max(look.given(&KNOWN_AT_FIRST) as f32);
    }
}

/// Somebody has seen it. From tomorrow it is told in that town, and later in the others.
pub(crate) fn find(k: &mut Knowing, look: &Look, tray: &mut Tray, bed: BedId, by: Option<TownId>, at: Option<Spot>, because: Said) {
    if k.below.is_known(bed) || look.land.beds.get(bed).is_none() { return; }
    k.below.keep_up(look.land, look.day);
    let v = &mut k.below.beds[bed];
    v.found = Some(look.day);
    v.by = by;
    v.share = look.given(&KNOWN_AT_FIRST) as f32;
    v.left_t = tonnes(look.land, bed);
    let ore = look.land.beds[bed].bed.ore;
    tray.call(Call::Found { bed, by });
    let mut of = vec![Thing::Bed(bed)];
    of.extend(by.map(Thing::Town));
    let mut said = Said::new(if by.is_some() { "knowing.found.near" } else { "knowing.found" }).with(Arg::Ore(ore));
    if let Some(t) = by { said = said.with(Arg::Town(t)); }
    // Whether it is news goes by whether anybody was looking for it.
    let sought = k.below.wanted.iter().any(|w| w.ore == ore);
    let key = look.facts.ores.get(ore).is_some_and(|o| o.key_ground);
    tray.tell(Happening {
        day: look.day,
        what: What::OreFound,
        of,
        at: Some(at.unwrap_or_else(|| look.land.beds[bed].edge.middle())),
        said,
        because: Some(because),
        weight: if sought { 2.0 } else if key { 1.0 } else { 0.4 },
    });
}

pub(crate) fn today(k: &mut Knowing, look: &Look, tray: &mut Tray) {
    k.below.keep_up(look.land, look.day);
    for bed in k.below.beds.ids() {
        let Some(lode) = look.land.beds.get(bed) else { continue };
        if k.below.is_known(bed) {
            if look.turn(lode.bed.key, ROUND, "what is left of it") { left(k, look, bed); }
        } else if lode.bed.shows && look.turn(lode.bed.key, NOTICED_EVERY, "somebody may see it") {
            notice(k, look, tray, bed);
        }
    }
    mines(k, look, tray);
}

/// Days between two draws of whether a bed that shows is noticed. The likelihood is
/// reckoned for just as long, so it decides nothing.
const NOTICED_EVERY: i32 = 180;

/// How much is known of a bed grows as it is dug.
fn left(k: &mut Knowing, look: &Look, bed: BedId) {
    let now = tonnes(look.land, bed);
    let month = ROUND as f64 / rate::YEAR;
    let shows = 1.0 - maths::exp(-look.given(&KNOWN_BY_DIGGING) * month);
    let v = &mut k.below.beds[bed];
    let dug = (v.left_t - now).max(0.0);
    v.left_t = now;
    // The last year, gliding. What is gone at the first look is what the old mines of the
    // country had brought up before anybody counted.
    if v.found.is_none_or(|day| look.day - day > ROUND) { v.dug_t = (v.dug_t * (1.0 - month) + dug).max(0.0); }
    if dug > 0.0 { v.share += (1.0 - v.share) * shows as f32; }
}

/// Ore that shows, and whoever lives on it or goes by.
fn notice(k: &mut Knowing, look: &Look, tray: &mut Tray, bed: BedId) {
    let lode = &look.land.beds[bed];
    let bounds = lode.edge.bounds();
    let mut eyes = 0.0;
    let mut most: (f64, Option<TownId>) = (0.0, None);
    for t in look.land.tracts_in(&lode.edge) {
        let Some(line) = look.board.tracts.get(t) else { continue };
        let hands = line.hands as f64;
        eyes += hands;
        if hands > most.0 && line.market.is_some() { most = (hands, line.market); }
    }
    for l in look.ways.links_in(&bounds, look.day) {
        let Some(link) = look.ways.links.get(l) else { continue };
        eyes += (link.people[0] + link.people[1]) as f64 * look.given(&PASSER);
    }
    let stroll = look.given(&STROLL_KM).max(1e-6);
    let mut near: (f64, Option<TownId>) = (f64::INFINITY, None);
    for (t, line) in look.board.towns_alive() {
        let km = apart(&bounds, line.middle) / 1000.0;
        // Fewer go so far, the farther it is.
        eyes += line.people as f64 * maths::exp(-km / stroll) * look.given(&PASSER);
        if km < near.0 { near = (km, Some(t)); }
    }
    let likely = 1.0 - maths::exp(-look.given(&NOTICES) * eyes * NOTICED_EVERY as f64 / rate::YEAR);
    if !look.luck(lode.bed.key, "is seen for what it is").happens(likely) { return; }
    let because = Said::new(if most.1.is_some() { "knowing.because.shows" } else { "knowing.because.passed" });
    find(k, look, tray, bed, most.1.or(near.1), None, because);
}

/// A thirtieth of all mines each day: what they dig is known, and their headings show what
/// lies round about, as long as somebody works in them.
fn mines(k: &mut Knowing, look: &Look, tray: &mut Tray) {
    let at = look.day.0.rem_euclid(ROUND) as usize;
    let likely = 1.0 - maths::exp(-look.given(&SHAFT_FINDS) * ROUND as f64 / rate::YEAR);
    for w in look.board.works.rows().iter().skip(at).step_by(ROUND as usize) {
        let Some(bed) = w.lode else { continue };
        let gate = w.site.and_then(|s| look.land.sites.get(s)).map(|s| s.gate);
        if !k.below.is_known(bed) { find(k, look, tray, bed, Some(w.town), gate, Said::new("knowing.because.dug").with(Arg::Town(w.town))); }
        let Some(gate) = gate.filter(|_| matches!(w.state, WorksState::Running | WorksState::Slack)) else { continue };
        for other in k.below.hidden_near(look.land, gate, look.given(&SHAFT_SEES_M)) {
            let Some(top) = look.land.lode_top_m(other, gate) else { continue };
            if top > w.depth_m as f64 { continue; }
            if look.luck(w.key, "a heading shows").who(look.land.beds[other].bed.key).happens(likely) {
                find(k, look, tray, other, Some(w.town), Some(gate), Said::new("knowing.because.shaft").with(Arg::Town(w.town)));
            }
        }
    }
}

/// Something is finished: a cutting lays rock bare, and a borehole tells of one spot.
pub(crate) fn built(k: &mut Knowing, look: &Look, tray: &mut Tray, what: &ProjectWhat, town: TownId, link: Option<LinkId>) {
    match what {
        ProjectWhat::Way { line, .. } => {
            /// Metres between two looks along a cutting.
            const STEP_M: f64 = 200.0;
            for p in line.pieces.iter().filter(|p| matches!(p.what, PieceWhat::Cutting | PieceWhat::Tunnel)) {
                let long = (p.to_m - p.from_m).max(0.0) as f64;
                let looks = (long / STEP_M).ceil().max(1.0) as usize;
                for i in 0..looks {
                    let Some((spot, _)) = line.line.at(p.from_m as f64 + (i as f64 + 0.5) * long / looks as f64) else { continue };
                    for bed in k.below.hidden_under(look.land, spot, p.high_m as f64) {
                        let because = match link {
                            Some(l) => Said::new("knowing.because.cutting").with(Arg::Link(l)),
                            None => Said::new("knowing.because.digging"),
                        };
                        find(k, look, tray, bed, Some(town), Some(spot), because);
                    }
                }
            }
        }
        ProjectWhat::Bore { at, deep_m } => {
            let sought = k.below.boring.iter().position(|b| b.at == *at).map(|i| k.below.boring.remove(i));
            let beds = k.below.hidden_under(look.land, *at, *deep_m as f64);
            let mut into: Vec<OreId> = look.land.beds.iter().filter(|(id, _)| goes_into(look.land, *id, *at, *deep_m as f64)).map(|(_, l)| l.bed.ore).collect();
            into.sort_unstable();
            into.dedup();
            // What lay there as he had hoped and was known by then is no find, and the hole is not dry.
            let met = sought.as_ref().map_or(!into.is_empty(), |b| into.contains(&b.ore));
            k.below.sunk.push(Sunk { day: look.day, at: *at, deep_m: *deep_m, into });
            for bed in &beds {
                let because = Said::new("knowing.because.bore").with(Arg::Number(*deep_m as f64, Unit::Metres));
                find(k, look, tray, *bed, Some(town), Some(*at), because);
            }
            if beds.is_empty() && !met {
                let mut said = Said::new(if sought.is_some() { "knowing.dry.sought" } else { "knowing.dry" }).with(Arg::Number(*deep_m as f64, Unit::Metres));
                if let Some(b) = sought { said = said.with(Arg::Ore(b.ore)); }
                let of = look.land.tract_at(*at).map(Thing::Tract).into_iter().chain([Thing::Town(town)]).collect();
                tray.tell(Happening { day: look.day, what: What::HoleDry, of, at: Some(*at), said, because: None, weight: 0.3 });
            }
        }
        _ => {}
    }
}
