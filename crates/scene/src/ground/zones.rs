//! Which plain material lies where on open land (design page 16, "Ground and water").
//!
//! Every knot of a patch gets a few scores, each above nought where a material wins. A
//! score runs evenly from knot to knot, so where it passes nought there is a clean line,
//! and the lines follow slope, wetness and climate because the scores do. What climate says
//! is blended over some kilometres, so no line runs where a tract ends.

use super::grain::{patches, sway};
use super::net::{Facet, Knot, LAST_FINE, Net, STREWN};
use super::poly::{Flat, Lean, Poly, Side};
use super::relief::weights;
use super::sky::{HOT, OPEN_SEA, RAINY, TREES};
use super::{Scope, side_m};
use crate::GroundInk;
use crate::woods::{SCRUB, WAVE_M};
use crate::woods::stands::SHADE_YEARS;
use land::Use;
use base::*;

/// Above nought where rock stands bare.
pub(crate) const BARE: usize = 0;
/// Loose stones below it.
pub(crate) const LOOSE: usize = 1;
/// Too cold for trees.
pub(crate) const FROSTY: usize = 2;
pub(crate) const DESERT: usize = 3;
pub(crate) const STEPPE: usize = 4;
pub(crate) const MARSH: usize = 5;
pub(crate) const HEATH: usize = 6;
/// Where trees come first: ground is wooded where this is below the share under trees.
pub(crate) const GRAIN: usize = 7;
pub(crate) const COVER: usize = 8;
/// Metres from the edge of a lake or the sea, and from the edge of a river.
pub(crate) const SHORE: usize = 9;
pub(crate) const BANK: usize = 10;
/// How lush open ground is beside the ground round about: high where it lies wet.
pub(crate) const LUSH: usize = 11;
/// Above nought where ice lies all year and flows, and where it is torn open.
pub(crate) const GLACIER: usize = 12;
pub(crate) const TORN: usize = 13;
/// From so far that the net is wider than a field: the share under trees as above, but the mean of what really lies round about. The
/// drawing holds it against the order of trees for every dot ([`crate::season::Grain`]).
pub(crate) const WOODED: usize = 14;
const HOW_MANY: usize = 15;

/// Further than anybody asks.
pub(crate) const FAR_OFF: f64 = 1.0e4;

pub(crate) struct Traits { pub score: [f64; HOW_MANY], pub rock: GroundInk, pub desert: GroundInk }

/// The scores of every knot.
pub(crate) fn traits(scope: &Scope, net: &Net) -> Vec<Traits> {
    // The rim of the water: how far a knot is from it, by its height and the slope there.
    let mut shore = vec![FAR_OFF; net.knots.len()];
    for f in &net.facets {
        let Some(w) = f.water else { continue };
        for k in f.knots {
            let o = &net.knots[k as usize];
            shore[k as usize] = ((o.up - w.level) / o.steep.max(0.012)).clamp(-FAR_OFF, FAR_OFF);
        }
    }
    net.knots.iter().zip(shore).map(|(k, shore)| of_knot(scope, k, shore)).collect()
}

fn of_knot(scope: &Scope, k: &Knot, shore: f64) -> Traits {
    let land = &scope.sight.land;
    let sky = scope.skies.at(k.at).unwrap_or(OPEN_SEA);
    let (hot, rainy) = (sky[HOT] as f64, sky[RAINY] as f64);
    let (mut damp, mut soil, mut deep, mut rock, mut iced) = (0.5, 0.5, 2.0, None, 0.0);
    if let Some(on) = k.on {
        let t = &land.terrain;
        let (w, c) = (weights(t, on, k.spot), t.triangles[on as usize]);
        let of = |list: &[u8]| (0..3).map(|i| list[c[i] as usize] as f64 / 255.0 * w[i]).sum::<f64>();
        (damp, soil) = (of(&t.damp), of(&t.soil));
        deep = (0..3).map(|i| t.cover_m[c[i] as usize] as f64 * w[i]).sum();
        let most = (0..3).max_by(|a, b| w[*a].total_cmp(&w[*b])).unwrap_or(0);
        rock = Some(t.rock[c[most] as usize]);
        iced = icy(t, &c, &w);
    }
    let family = rock.and_then(|r| scope.rocks.get(r.index()).copied()).unwrap_or(GroundInk::Rock3);
    let salt = rock.and_then(|r| scope.sight.facts.rocks.get(r)).is_some_and(|r| r.wears > 5.0);

    let bare = bareness(k.at, k.steep, deep, hot, rainy);
    let green = greenness(hot, rainy);
    let whim = |wave: f64, name: &str| sway(k.at, wave, key_of(name));

    let mut score = [0.0; HOW_MANY];
    score[BARE] = bare;
    score[LOOSE] = bare + 0.05 + 0.05 * (1.0 - green);
    score[FROSTY] = frost(k.at, hot);
    score[DESERT] = (6.5 - rainy) / 2.5 + 0.35 * whim(1100.0, "dunes");
    score[STEPPE] = (15.0 - rainy) / 5.0 + 0.35 * whim(1100.0, "steppe") - 0.8 * (damp - 0.45).max(0.0);
    // Rushes stand in patches where the water is, with grass between them, and thin out toward dry
    // ground: a marsh has no edge that one could draw.
    score[MARSH] = (damp - 0.90) * 6.0 - k.steep * 12.0 + 0.5 * whim(210.0, "rushes") + 0.25 * whim(90.0, "rushes, small") - 0.36;
    score[HEATH] = ((0.36 - soil) * 4.0).min((19.0 - hot) / 4.0).min((rainy - 24.0) / 8.0) + 0.25 * whim(900.0, "heath");

    // Its edge runs out in tongues, and rock too steep for it looks out of it.
    score[GLACIER] = if iced > 0.0 { iced - 0.5 + 0.20 * whim(1500.0, "tongues of ice") + 0.08 * whim(320.0, "the edge of the ice") - (k.steep - 0.55).max(0.0) * 3.0 } else { -0.5 };
    // A few cracks here and a few there, each group no longer than a street.
    score[TORN] = if iced > 0.0 { whim(150.0, "crevasses, small") + 0.5 * whim(900.0, "crevasses") - 0.60 } else { -1.0 };

    score[COVER] = sky[TREES] as f64 - keeps_off(bare, score[FROSTY]) - 6.0 * iced;
    score[GRAIN] = patches(k.at, WAVE_M, key_of("woods"));

    let wide = if scope.size > LAST_FINE { side_m(scope.size) / 14.0 } else { 620.0 };
    if scope.size > LAST_FINE { score[WOODED] = wooded(scope, k.at, score[COVER]); }
    score[LUSH] = 0.85 * whim(wide, "lush") + 0.45 * whim(wide / 2.9, "lush, small") + 1.2 * (damp - 0.45);

    score[SHORE] = shore;
    score[BANK] = scope.courses.bank(k.at).map_or(FAR_OFF, |b| b.off.min(FAR_OFF));

    let desert = if salt { GroundInk::Salt } else { match family {
        GroundInk::Rock7 => GroundInk::RedEarth,
        GroundInk::Rock2 | GroundInk::Rock4 => GroundInk::Scree,
        _ => GroundInk::Sand,
    } };
    Traits { score, rock: family, desert }
}

/// The share under trees round a knot, seen from so far that a square of the net holds several fields: by what really lies at some
/// spots round about and not by the one field that the square is drawn as.
fn wooded(scope: &Scope, at: [f64; 2], cover: f64) -> f64 {
    let step = side_m(scope.size) / STREWN as f64;
    let share = |p: [f64; 2]| match scope.lot_at(p) {
        Some((plan, lot)) => match lot.what {
            Use::Wood => plan.stock.held as f64,
            Use::Planted if plan.planted >= SHADE_YEARS => 1.0,
            Use::Idle if plan.stock.come_up as f64 <= SCRUB => 0.0,
            Use::Wild | Use::Idle | Use::Common => cover.clamp(0.0, 1.0),
            _ => 0.0,
        },
        None => 0.0,
    };
    [[-0.25, -0.25], [0.25, -0.25], [-0.25, 0.25], [0.25, 0.25]].map(|o: [f64; 2]| share([at[0] + o[0] * step, at[1] + o[1] * step])).iter().sum::<f64>() / 4.0
}

/// How much of a triangle's corners lie under ice, by how near they are to a spot in it.
fn icy(t: &land::Terrain, corners: &[u32; 3], weigh: &[f64; 3]) -> f64 { (0..3).filter(|i| t.under_ice(corners[*i] as usize)).map(|i| weigh[i]).sum() }

/// How well the ground is held together by what grows on it, 0 to 1.
fn greenness(hot: f64, rainy: f64) -> f64 { ((rainy - 7.0) / 16.0).clamp(0.0, 1.0) * ((hot - 4.0) / 8.0).clamp(0.0, 1.0) }

/// Above nought where rock stands bare: on steep slopes, sooner where little grows and the
/// soil is thin, and wherever no summer melts the snow.
fn bareness(at: [f64; 2], steep: f64, deep_m: f64, hot: f64, rainy: f64) -> f64 {
    let ragged = 0.05 * sway(at, 330.0, key_of("crags"));
    let thin = 0.10 * (1.0 - maths::ease(0.2, 1.5, deep_m));
    (steep + ragged + thin - (0.32 + 0.38 * greenness(hot, rainy))).max((3.0 - hot) * 0.08)
}
fn frost(at: [f64; 2], hot: f64) -> f64 { (10.4 - hot) / 2.0 + 0.3 * sway(at, 1300.0, key_of("frost")) }
/// No tree stands on bare rock or above the line of frost.
fn keeps_off(bare: f64, frosty: f64) -> f64 { (bare + 0.06).max(0.0) * 8.0 + (frosty - 0.2).max(0.0) * 0.6 }

/// What a plant meets at one spot of open land.
pub(crate) struct Footing {
    /// Water in the ground, 0 dry to 1 marsh.
    pub damp: f64,
    /// Share of the open ground round about under wild trees, less what keeps them off here,
    /// and where in the order of trees this spot stands: there is a wood where the second is
    /// less than the first.
    pub cover: f64,
    pub grain: f64,
}

pub(crate) fn footing(scope: &Scope, at: [f64; 2]) -> Option<Footing> {
    let (on, _) = scope.natural(at)?;
    let t = &scope.sight.land.terrain;
    let (w, c) = (weights(t, on, Spot::from_m(at[0], at[1])), t.triangles[on as usize]);
    let of = |f: &dyn Fn(usize) -> f64| (0..3).map(|i| f(c[i] as usize) * w[i]).sum::<f64>();
    let steep = maths::hypot(of(&|v| scope.relief.lean[v][0] as f64), of(&|v| scope.relief.lean[v][1] as f64));
    let sky = scope.skies.at(at).unwrap_or(OPEN_SEA);
    let (hot, rainy) = (sky[HOT] as f64, sky[RAINY] as f64);
    let bare = bareness(at, steep, of(&|v| t.cover_m[v] as f64), hot, rainy);
    Some(Footing {
        damp: of(&|v| t.damp[v] as f64 / 255.0),
        cover: sky[TREES] as f64 - keeps_off(bare, frost(at, hot)) - 6.0 * icy(t, &c, &w),
        grain: patches(at, WAVE_M, key_of("woods")),
    })
}

/// The scores over one triangle.
pub(crate) struct Spread<'a> { flat: Flat, of: [&'a Traits; 3] }

impl<'a> Spread<'a> {
    pub fn over(facet: &Facet, flat: Flat, all: &'a [Traits]) -> Spread<'a> {
        Spread { flat, of: facet.knots.map(|k| &all[k as usize]) }
    }
    pub fn lean(&self, what: usize) -> Lean { self.flat.lean(self.of.map(|t| t.score[what])) }
    /// The rock of the first corner: near enough for a rim or a wall.
    pub fn rock(&self) -> GroundInk { self.of[0].rock }
    fn least_and_most(&self, what: usize) -> (f64, f64) {
        self.of.iter().fold((f64::MAX, f64::MIN), |(lo, hi), t| (lo.min(t.score[what]), hi.max(t.score[what])))
    }
    /// Does a score pass nought here, or lie above it throughout?
    pub fn touches(&self, what: usize) -> bool { self.least_and_most(what).1 > 0.0 }

    /// Parts a piece among the inks of its three corners, along clean lines.
    fn by_corner(&self, piece: Poly, ink: impl Fn(&Traits) -> GroundInk, put: &mut dyn FnMut(Poly, GroundInk)) {
        let inks = self.of.map(&ink);
        if inks[0] == inks[1] && inks[1] == inks[2] { return put(piece, inks[0]); }
        let mut left = Some(piece);
        for i in 0..2 {
            if inks[..i].contains(&inks[i]) { continue; }
            let Some(p) = left else { return };
            // It has the ground on which its corners weigh more than half.
            let own = self.flat.lean([0, 1, 2].map(|k| if inks[k] == inks[i] { 0.5 } else { -0.5 }));
            let (mine, rest) = p.cut(&own, Side::Zone);
            if let Some(m) = mine { put(m, inks[i]); }
            left = rest;
        }
        if let Some(p) = left { put(p, inks[2]); }
    }

    /// Open ground nobody has touched, or has left: parts a piece among its materials. The
    /// score of the woods is given, for a wood that somebody keeps is thicker than the wild.
    pub fn open(&self, piece: Poly, woods: Option<Lean>, put: &mut dyn FnMut(Poly, GroundInk)) {
        let mut left = Some(piece);
        // One material after another takes what is its own; the rest goes on.
        let take = |left: &mut Option<Poly>, score: Lean, touches: bool| -> Option<Poly> {
            if !touches { return None; }
            let p = left.take()?;
            let (mine, rest) = p.cut(&score, Side::Zone);
            *left = rest;
            mine
        };
        if self.touches(GLACIER) {
            // Snow that fell on it lies the whole year where no month melts it, and becomes ice further down.
            const NO_MELTING: f64 = -4.9;
            if let Some(p) = take(&mut left, self.lean(GLACIER), true) {
                let (high, tongue) = p.cut(&self.lean(FROSTY).plus(NO_MELTING), Side::Zone);
                if let Some(p) = high { put(p, GroundInk::Ice); }
                if let Some(p) = tongue { put(p, GroundInk::Glacier); }
            }
            // And the stones that it has brought down lie along its edge.
            if let Some(p) = take(&mut left, self.lean(GLACIER).plus(0.06), true) { put(p, GroundInk::Scree); }
        }
        if let Some(p) = take(&mut left, self.lean(BARE), self.touches(BARE)) { self.by_corner(p, |t| t.rock, put); }
        if let Some(p) = take(&mut left, self.lean(LOOSE), self.touches(LOOSE)) { put(p, GroundInk::Scree); }
        if let Some(w) = woods {
            if let Some(p) = take(&mut left, w, true) { put(p, GroundInk::ForestFloor); }
        }
        if let Some(p) = take(&mut left, self.lean(FROSTY), self.touches(FROSTY)) { put(p, GroundInk::Tundra); }
        if let Some(p) = take(&mut left, self.lean(MARSH), self.touches(MARSH)) { put(p, GroundInk::Marsh); }
        if let Some(p) = take(&mut left, self.lean(DESERT), self.touches(DESERT)) { self.by_corner(p, |t| t.desert, put); }
        if let Some(p) = take(&mut left, self.lean(STEPPE), self.touches(STEPPE)) { put(p, GroundInk::DryGrass); }
        if let Some(p) = take(&mut left, self.lean(HEATH), self.touches(HEATH)) { put(p, GroundInk::Heath); }
        if let Some(p) = left { put(p, GroundInk::Grass); }
    }

    /// Where wild trees stand on this triangle: above nought in the wood.
    pub fn wild_woods(&self) -> Option<Lean> {
        let score = self.of.map(|t| t.score[COVER] - t.score[GRAIN]);
        score.iter().any(|s| *s > 0.0).then(|| self.flat.lean(score))
    }
    /// The same for a wood that covers so much of its lot.
    pub fn kept_woods(&self, cover: f64) -> Option<Lean> {
        let score = self.of.map(|t| cover - t.score[GRAIN]);
        score.iter().any(|s| *s > 0.0).then(|| self.flat.lean(score))
    }
}
