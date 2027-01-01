//! What a river does that stands over its banks: which streets, yards and bridges the water
//! reaches, and what part of them has to be made good.
//!
//! `towns` takes down what falls, `building` mends the rest and keeps count of what floods have cost,
//! and whoever thinks of a wall asks what would stand behind it. All of them ask here, so they
//! speak of the same houses.
//!
//! How high the water stands is on the board ([`FloodLine`]). A street is as low as its middle
//! lies against the bank of the river beside it.

use crate::given::*;
use base::geo::Bounds;
use base::*;
use board::{FloodLine, Look};
use facts::Medium;
use land::SiteUse;
use ways::PieceWhat;

/// A street, or a yard, that the water stands in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Low<T> {
    pub what: T,
    pub town: Option<TownId>,
    pub deep_m: f64,
    /// Metres along the river, and whether it lies on its left, looking along the line.
    pub along_m: f64,
    pub left: bool,
}

/// The top of the bank between a spot of a river and a place beside it: the bank, and not the bed.
pub fn bank_of(r: &land::Reach, spot: Spot, toward: Spot) -> Spot { spot.toward(toward, ((r.bed_m() as f64 / 2.0 + 4.0) / spot.far(toward).max(1.0)).min(1.0)) }

/// How deep the water stands at a spot when the river stands so high over its bank, how far along
/// the river that is, and on which side. None where it does not come.
fn deep(look: &Look, r: &land::Reach, at: Spot, rise_m: f64) -> Option<(f64, f64, bool)> {
    let (spot, along, far) = r.line.nearest_within(at, look.given(&FLOOD_PLAIN_M))?;
    let bank = bank_of(r, spot, at);
    let deep = look.land.height(bank) as f64 + rise_m - look.land.height(at) as f64;
    // A long way over flat ground takes something off as well.
    let deep = deep.min(rise_m) - far * look.given(&FLOOD_FALLS);
    if deep <= 0.0 { return None; }
    Some((deep, along, is_left(&r.line, spot, along, at)))
}

/// Does a place lie on the left of a river, seen from the spot of it that is nearest? By the way the line runs there, which it has at its last point too: past the lower end, where two
/// rivers meet, there is nothing ahead to look at, and everybody there was taken to live on the right bank.
fn is_left(river: &Line, spot: Spot, along_m: f64, at: Spot) -> bool {
    let angle = river.at(along_m).map_or(0.0, |a| a.1);
    maths::cos(angle) * (at.y as f64 - spot.y as f64) - maths::sin(angle) * (at.x as f64 - spot.x as f64) > 0.0
}

/// Streets with houses that would stand in the water if nothing kept it out.
pub fn low_streets(look: &Look, reach: ReachId, rise_m: f64) -> Vec<Low<StreetId>> {
    let Some(r) = look.land.reaches.get(reach) else { return Vec::new() };
    let around = r.line.bounds().grown(look.given(&FLOOD_PLAIN_M));
    let of = |id: StreetId| {
        let s = &look.land.streets[id];
        if s.houses.is_empty() { return None; }
        let (at, _) = s.line.at(s.line.length_m() / 2.0)?;
        let (deep_m, along_m, left) = deep(look, r, at, rise_m)?;
        Some(Low { what: id, town: Some(s.town), deep_m, along_m, left })
    };
    look.land.streets_in(&around, look.day).into_iter().filter_map(of).collect()
}

/// The same for whatever stands on ground of its own: works, halls, barns.
fn low_sites(look: &Look, reach: ReachId, rise_m: f64) -> Vec<Low<SiteId>> {
    let Some(r) = look.land.reaches.get(reach) else { return Vec::new() };
    let around = r.line.bounds().grown(look.given(&FLOOD_PLAIN_M));
    let of = |id: SiteId| {
        let s = &look.land.sites[id];
        if !matches!(s.what, SiteUse::Works | SiteUse::Public(_) | SiteUse::Station) { return None; }
        let (deep_m, along_m, left) = deep(look, r, s.edge.middle(), rise_m)?;
        Some(Low { what: id, town: s.town, deep_m, along_m, left })
    };
    look.land.sites_in(&around, look.day).into_iter().filter_map(of).collect()
}

/// The streets that a flood got at, with no wall between, for whoever sees on the morning after what it did. Where stretches of a river meet a street lies low to two or three of
/// them, and mostly all of them are out at once. But it is one water that stands in the house: it is counted with the stretch that stood deepest there, and with no other. While each
/// counted for itself, one flood took the houses there two or three times over.
pub fn flooded_streets(look: &Look, f: &FloodLine) -> Vec<Low<StreetId>> {
    let at = |id: StreetId| { let l = &look.land.streets[id].line; l.at(l.length_m() / 2.0).map(|m| m.0) };
    got_at(look, f, low_streets(look, f.reach, f.peak_m as f64), at)
}

/// The same for works, halls and barns.
pub fn flooded_sites(look: &Look, f: &FloodLine) -> Vec<Low<SiteId>> { got_at(look, f, low_sites(look, f.reach, f.peak_m as f64), |id| Some(look.land.sites[id].edge.middle())) }

fn got_at<T: Copy>(look: &Look, f: &FloodLine, mut low: Vec<Low<T>>, at: impl Fn(T) -> Option<Spot>) -> Vec<Low<T>> {
    let comes = |f: &FloodLine, along_m: f64, left: bool| !f.held && look.board.walled(f.reach, along_m, left) < f.peak_m;
    low.retain(|l| comes(f, l.along_m, l.left));
    if low.is_empty() { return low; }
    let around = |id: ReachId| look.land.reaches.get(id).map(|r| (r, r.line.bounds().grown(look.given(&FLOOD_PLAIN_M))));
    let Some((_, here)) = around(f.reach) else { return low };
    // Those that are out still, and those that went back within the week: they stay on the board so long.
    let others: Vec<(&FloodLine, &land::Reach)> = look.board.floods.iter().filter(|o| o.reach != f.reach && !o.held).filter_map(|o| around(o.reach).filter(|r| r.1.meets(&here)).map(|r| (o, r.0))).collect();
    low.retain(|l| {
        let Some(at) = at(l.what) else { return true };
        let deeper = |(o, r): &(&FloodLine, &land::Reach)| deep(look, r, at, o.peak_m as f64).is_some_and(|(m, along, left)| (m > l.deep_m || (m == l.deep_m && o.reach < f.reach)) && comes(o, along, left));
        !others.iter().any(deeper)
    });
    low
}

/// Of the houses of a street in so much water, the share that falls; and of what the others cost to
/// build, what has to be made good.
pub fn wet_house(look: &Look, deep_m: f64) -> (f64, f64) {
    let falls = deep_m / look.given(&HOUSE_FALLS_M).max(0.1);
    // Below a metre walls get wet and stand.
    let falls = if deep_m < 1.0 { 0.0 } else { (falls * falls / 2.0).min(1.0) };
    (falls, (deep_m * look.given(&HOUSE_WET)).min(look.given(&HOUSE_WET_MOST)))
}

/// How many houses of a row the river takes down, on the morning after. `towns` takes them out of the
/// street and `building` tells what the flood did, and both have to speak of the same ones.
pub fn river_takes(look: &Look, street: &land::Street, h: &land::Houses, falls: f64) -> u32 {
    let many = h.count as f64 * falls;
    let luck = look.luck(street.key, "which houses the river took").who(look.facts.builds[h.build].key).nth(h.built as i64);
    (many.floor() as u32 + u32::from(luck.happens(many - many.floor()))).min(h.count)
}

/// Bridges over a stretch of river: the link, metres of it, and which build carries it there.
pub fn bridges(look: &Look, reach: ReachId) -> Vec<(LinkId, f64, Option<BuildId>)> {
    let Some(r) = look.land.reaches.get(reach) else { return Vec::new() };
    let wide = r.bed_m() as f64 / 2.0 + 30.0;
    let around: Bounds = r.line.bounds().grown(wide);
    let mut out = Vec::new();
    for id in look.ways.links_in(&around, look.day) {
        let l = &look.ways.links[id];
        let Some(k) = look.facts.way_kinds.get(l.kind).filter(|k| matches!(k.medium, Medium::Road | Medium::Rail | Medium::Canal)) else { continue };
        let over = |p: &&ways::Piece| {
            matches!(p.what, PieceWhat::Bridge) && l.line.at((p.from_m + p.to_m) as f64 / 2.0).is_some_and(|m| r.line.nearest_within(m.0, wide).is_some())
        };
        let metres: f64 = l.pieces.iter().filter(over).map(|p| (p.to_m - p.from_m) as f64).sum();
        if metres > 0.0 { out.push((id, metres, l.pieces.iter().find(over).and_then(|p| p.by).or(k.bridge))); }
    }
    out
}

/// What a bridge loses of its soundness when the river stands so high.
pub fn bridge_hurt(look: &Look, rise_m: f64) -> f64 { (rise_m * look.given(&BRIDGE_HURT)).clamp(0.0, 0.8) }

/// How much further gone a house is, in thousandths (`land::Houses::worn`), that has so much of its
/// cost to be made good. `towns` lets the water at it, and `building` takes that off when it is mended.
pub fn wet_wear(wet: f64) -> i32 { (wet * 1000.0).round() as i32 }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn past_the_end_of_a_river_there_are_two_banks() {
        let at = |x: f64, y: f64| Spot::from_m(x, y);
        // It flows east, and then a little to the north.
        let river = Line(vec![at(0.0, 0.0), at(1000.0, 0.0), at(2000.0, 300.0)]);
        let left = |s: Spot| { let (spot, along, _) = river.nearest(s).unwrap(); is_left(&river, spot, along, s) };
        assert!(left(at(500.0, 200.0)) && !left(at(500.0, -200.0)));
        assert!(left(at(1000.0, 200.0)) && !left(at(1000.0, -200.0)));
        // Nearest to the last point of it, and on either side of the way that it came.
        assert!(left(at(2300.0, 600.0)) && !left(at(2300.0, 200.0)));
    }
}
