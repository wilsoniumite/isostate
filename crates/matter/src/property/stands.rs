//! What stands and carries: walls, beams, arches, piers, roofs, and the panes in between.
//!
//! Every rule here is a list of things that have to hold (it is not crushed, does not
//! bend too far, does not blow over), and `least` looks for the smallest size at which
//! all of them do. Where none is large enough the thing cannot be made of that stuff.

use super::{Need, Place, Size, Stuff, least};
use base::maths::{PI, ln, sqrt};

/// A beam may sag by this share of its span before floors crack and trains notice.
const SAG: f64 = 1.0 / 300.0;
/// Iron lost to rivet holes, laps and splices, or wood to joints and pegs.
const JOINTS: f64 = 1.15;
/// Bracing and lacing of an open tower, beside the legs that carry.
const BRACING: f64 = 1.35;
/// How much of a tower's face the wind finds, front and back together.
const OPENWORK: f64 = 0.5;
/// Wind on what a pier carries, beside its weight: a train of 15 tonnes a metre with
/// five square metres of side for each.
const TOP_CATCHES: f64 = 0.05;
/// Shaped stones and a wooden frame to lay an arch on, beside plain walling.
const CENTRING: f64 = 1.4;
/// Courses that step in on the way up, beside straight ones.
const STEPPED: f64 = 1.25;
/// Rubble or earth over an arch, kilograms a cubic metre.
const FILL: f64 = 1800.0;

/// One square metre of wall, seen from the front.
///
/// A wall that floors lean on is held upright by them (`held_m`). It cannot bow over more than
/// one storey, the wind bends it no further than from floor to floor, and it carries at each
/// level only what stands above that. So it is thickest at its foot and steps in on the way
/// up, as every building act has it. A wall that nothing holds is as thick all the way.
pub(super) fn wall(stuff: &Stuff, size: &Size, place: &Place) -> Option<Need> {
    let load = size.get("load_t_m", 0.0) * 1000.0 * place.g;
    let high = size.get("high_m", 2.7);
    let warmth = size.get("warmth", 0.0);
    let held = size.get("held_m", 0.0);
    if held > 0.0 && high > 1.5 * held {
        return held_wall(stuff, place, load, high, held, warmth);
    }
    let wind = place.wind(high);
    let from = stuff.thinnest(0.0)?;
    // A wall thicker than it is tall is a heap.
    let thick = least(from, high, |t| {
        let own = stuff.density * place.g * high * t;
        let reach = wall_reach(stuff, t);
        let bends_at = t * reach * reach / (reach * sqrt(3.0));
        let pressed = (load + own) / t;
        let middle = (load + 0.5 * own) / t;
        let blown = wind * high * high / 8.0 / bends_at;
        pressed <= stuff.before_it_bows(high, reach)
            && blown <= stuff.bend + middle
            && t >= (warmth - super::SKINS) * stuff.heat
    })?;
    Some(Need { tonnes: stuff.density * thick / 1000.0, shaping: 1.0, up_m: 0.5 * high, thick_m: thick })
}

/// How far the stuff of a wall lies from its middle. Sheet is folded or framed so that it
/// stands: its stuff lies further out than in a solid slab, up to a hand's breadth.
fn wall_reach(stuff: &Stuff, thick: f64) -> f64 {
    if stuff.can(&["rolled"]) { (20.0 * thick).min(0.05) } else { thick / sqrt(12.0) }
}

/// How much of a house wall is wall. The rest is windows and doors, and what would stand on them
/// and the wind on them come on the piers between. London's acts let no more than half be open.
const BETWEEN_WINDOWS: f64 = 0.6;

/// The same with a floor every `held` metres. Each floor and the roof bring their even part of
/// the load. Storey by storey from the top.
fn held_wall(stuff: &Stuff, place: &Place, load: f64, high: f64, held: f64, warmth: f64) -> Option<Need> {
    let storeys = (high / held).round().max(1.0) as usize;
    let tall = high / storeys as f64;
    let each = load / storeys as f64 / BETWEEN_WINDOWS;
    let wind = place.wind(high) / BETWEEN_WINDOWS;
    let mut thick = stuff.thinnest(0.0)?.max((warmth - super::SKINS) * stuff.heat);
    let (mut above, mut volume) = (0.0, 0.0);
    for _ in 0..storeys {
        above += each;
        // No storey is thinner than the one it carries, nor thicker than it is tall.
        thick = least(thick, thick.max(tall), |t| {
            let own = stuff.density * place.g * tall * t;
            let reach = wall_reach(stuff, t);
            let bends_at = t * reach * reach / (reach * sqrt(3.0));
            let blown = wind * tall * tall / 8.0 / bends_at;
            (above + own) / t <= stuff.before_it_bows(tall, reach) && blown <= stuff.bend + (above + 0.5 * own) / t
        })?;
        above += stuff.density * place.g * tall * thick;
        volume += tall * thick;
    }
    Some(Need { tonnes: stuff.density * volume / high / 1000.0, shaping: 1.0, up_m: 0.5 * high, thick_m: thick })
}

/// One beam, floor joist, lintel or bridge girder with its ends on supports.
pub(super) fn beam(stuff: &Stuff, size: &Size, place: &Place) -> Option<Need> {
    let span = size.get("span_m", 5.0);
    let load = size.get("load_t_m", 0.5) * 1000.0 * place.g;
    let tonnes = beam_of(stuff, place, span, load, span / 8.0)?;
    Some(Need { tonnes, shaping: 1.0, up_m: size.get("high_m", 4.0), thick_m: 0.0 })
}

/// The lightest beam over a span: a solid piece, or one opened up into flanges and web.
/// `load` in newtons a metre, without its own weight.
fn beam_of(stuff: &Stuff, place: &Place, span: f64, load: f64, deepest: f64) -> Option<f64> {
    let solid = solid_beam(stuff, place, span, load, deepest);
    let open = open_beam(stuff, place, span, load, deepest);
    match (solid, open) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (a, b) => a.or(b),
    }
}

fn solid_beam(stuff: &Stuff, place: &Place, span: f64, load: f64, deepest: f64) -> Option<f64> {
    let wide = |d: f64| 0.4 * d;
    let from = stuff.thinnest(span)? * 2.0;
    let to = stuff.largest_piece().min(deepest).max(from);
    let deep = least(from, to, |d| {
        let all = load + stuff.density * place.g * wide(d) * d;
        let stress = all * span * span / 8.0 / (wide(d) * d * d / 6.0);
        stress <= stuff.bend && sag(all, span, stuff.stiff, wide(d) * d * d * d / 12.0) <= SAG
    })?;
    Some(stuff.density * wide(deep) * deep * span / 1000.0)
}

/// Top and bottom carry the bending, the web between them the shear. The deeper it is
/// the less the flanges need and the more the web does, so depths are tried in turn.
fn open_beam(stuff: &Stuff, place: &Place, span: f64, load: f64, deepest: f64) -> Option<f64> {
    if !stuff.can(&["riveted", "welded", "forged", "cast", "sawn"]) || !stuff.pulls() || stuff.stiff <= 0.0 {
        return None;
    }
    let plate = stuff.thinnest(span)?;
    // Wood is joined end to end by pegs and bolts, which hold about half of what it does.
    let whole = if stuff.has_grain() { 0.5 } else { 1.0 };
    let bears = stuff.pull.min(stuff.crush) * whole;
    let mut lightest: Option<f64> = None;
    for step in 0..16 {
        let deep = base::maths::lerp(span / 30.0, deepest, step as f64 / 15.0).max(6.0 * plate);
        let mut own = 0.0;
        // The beam carries itself, so its weight is found by going round.
        for _ in 0..60 {
            let all = load + own;
            let turning = all * span * span / 8.0;
            let by_strength = turning / (deep * bears);
            let by_sag = 5.0 * all * span * span * span / (384.0 * stuff.stiff * SAG) * 2.0 / (deep * deep);
            let flange = by_strength.max(by_sag).max(10.0 * plate * plate);
            let web = 1.5 * 0.5 * all * span / (0.5 * bears) + plate * deep.min(1.0);
            own = stuff.density * place.g * (2.0 * flange + web) * JOINTS;
            if own > 1000.0 * (load + 1.0) {
                break;
            }
        }
        // Past the longest span the round never closes: each time it needs more.
        if own <= 100.0 * (load + 1.0) {
            let tonnes = own / place.g * span / 1000.0;
            lightest = Some(lightest.map_or(tonnes, |t| t.min(tonnes)));
        }
    }
    lightest
}

/// Sag in the middle under an even load, as a share of the span.
fn sag(load: f64, span: f64, stiff: f64, against: f64) -> f64 {
    if stiff <= 0.0 { return 0.0; }
    5.0 * load * span * span * span / (384.0 * stiff * against)
}

/// One arch, a quarter as high as it is wide, `wide_m` from face to face.
pub(super) fn arch(stuff: &Stuff, size: &Size, place: &Place) -> Option<Need> {
    let span = size.get("span_m", 10.0);
    let wide = size.get("wide_m", 1.0);
    let load = size.get("load_t_m", 1.0) * 1000.0 * place.g;
    let rise = span / 4.0;
    // Length of the ring over its span, for this rise.
    let round = 1.0 + 8.0 / 3.0 * (rise / span) * (rise / span);
    let from = stuff.thinnest(0.0)?.max(0.002);
    let laid = !stuff.pulls();
    let ring = least(from, span / 4.0, |t| {
        // Iron ribs are spread to a fortieth of the span in depth; stone is as deep as it is thick.
        let deep = if laid { t } else { (span / 40.0).max(t) };
        let filling = if laid { FILL * place.g * wide * (rise / 3.0 + 0.3) } else { 0.0 };
        let all = load + filling + stuff.density * place.g * wide * t * round;
        let push = all * span / sqrt(2.0);
        // A train on one half pushes the line of thrust out of the middle.
        let sway = load * span * span / 64.0;
        let area = wide * t;
        if laid {
            let off = sway / (0.5 * all * span);
            let bearing = t - 2.0 * off;
            bearing > 0.0 && push / (wide * bearing) <= stuff.crush
        } else {
            push / area / stuff.crush + sway / (0.4 * area * deep) / stuff.bend <= 1.0
        }
    })?;
    let joints = if laid { 1.0 } else { JOINTS };
    let tonnes = stuff.density * wide * ring * round * span * joints / 1000.0;
    Some(Need { tonnes, shaping: CENTRING, up_m: size.get("high_m", rise), thick_m: 0.0 })
}

/// One pier or pillar standing free, with a load on top.
///
/// Three ways of building it are tried and the one with the least work is taken: straight
/// up, which ends where the stuff crushes its own foot (`Stuff::crushes_itself_at`);
/// widening toward the foot, which has no end and doubles with every 0.7 of that height;
/// and, for what can be pulled as well as pressed, an open tower of legs and bracing.
/// Masonry comes out as one of the first two and halves with gravity. Tall steel comes out
/// as the third, and there the wind decides more than the weight.
pub(super) fn pier(stuff: &Stuff, size: &Size, place: &Place) -> Option<Need> {
    let high = size.get("high_m", 5.0);
    let load = size.get("load_t", 10.0) * 1000.0 * place.g;
    let top_wind = size.get("load_t", 10.0) * 1000.0 * super::EARTH_G * TOP_CATCHES * place.air;
    let straight = straight_pier(stuff, place, high, load, top_wind).map(|t| (t, 1.0));
    let widening = widening_pier(stuff, place, high, load, top_wind).map(|t| (t, STEPPED));
    let tower = open_tower(stuff, place, high, load, top_wind).map(|t| (t, 1.0));
    let (tonnes, shaping) =
        [straight, widening, tower].into_iter().flatten().min_by(|a, b| (a.0 * a.1).total_cmp(&(b.0 * b.1)))?;
    Some(Need { tonnes, shaping, up_m: 0.5 * high, thick_m: 0.0 })
}

/// Does a square foot of side `foot` stand under this weight and this sideways push?
fn foot_holds(stuff: &Stuff, high: f64, foot: f64, weight: f64, turning: f64) -> bool {
    let bears = stuff.before_it_bows(2.0 * high, foot / sqrt(12.0));
    if stuff.pulls() {
        return weight / (foot * foot) / bears + turning * 6.0 / (foot * foot * foot) / stuff.bend <= 1.0;
    }
    // Masonry cannot be pulled, so it opens on the windward side and stands on the rest.
    let bearing = foot - 2.0 * turning / weight;
    bearing > 0.0 && weight / (foot * bearing) <= bears
}

fn straight_pier(stuff: &Stuff, place: &Place, high: f64, load: f64, top_wind: f64) -> Option<f64> {
    if high >= stuff.crushes_itself_at(place) || (stuff.has_grain() && high > MAST) {
        return None;
    }
    let widest = if stuff.has_grain() { STICK_SIDE } else { high.max(1.0) };
    let side = least(stuff.thinnest(high)?.max(0.05), widest, |b| {
        let weight = load + stuff.density * place.g * b * b * high;
        let turning = 1.3 * place.wind(high) * b * high * high / 2.0 + top_wind * high;
        foot_holds(stuff, high, b, weight, turning)
    })?;
    Some(stuff.density * side * side * high / 1000.0)
}

fn widening_pier(stuff: &Stuff, place: &Place, high: f64, load: f64, top_wind: f64) -> Option<f64> {
    // A tree is as thick as it is. Trunks side by side are the legs of a tower and no pier.
    if stuff.has_grain() {
        return None;
    }
    let top = sqrt(load / stuff.crush).max(stuff.thinnest(high)?).max(0.05);
    // Every level carries what is above it at the same stress, so the area grows by the
    // same share with every metre down.
    let volume = |foot: f64| {
        let (a, b) = (top * top, foot * foot);
        if b / a < 1.001 { a * high } else { (b - a) / ln(b / a) * high }
    };
    let foot = least(top, top * 1e4, |b| {
        let weight = load + stuff.density * place.g * volume(b);
        // The wind finds the pier narrower where it blows hardest.
        let turning = 1.3 * place.wind(high) * (0.65 * top + 0.35 * b) * high * high / 2.0 + top_wind * high;
        foot_holds(stuff, high, b, weight, turning)
    })?;
    Some(stuff.density * volume(foot) / 1000.0)
}

/// The longest squared stick of timber to be had, and its side, in metres: American white oak
/// of 40 feet by 28 inches, yellow pine of 40 by 26 (T. Laslett, Timber and Timber Trees, 1875,
/// pp. 103 and 277).
const STICK_LONG: f64 = 12.2;
const STICK_SIDE: f64 = 0.66;
/// And the longest mast in one piece: 80 feet from Riga (T. Tredgold 1853, p. 272).
const MAST: f64 = 24.4;
/// What a scarf passes on of the pull that a whole stick bears (T. Tredgold, Elementary
/// Principles of Carpentry, ed. Barlow, 1853, art. 283: not quite half).
const SCARF: f64 = 0.5;

/// Four legs leaning together, laced across. Reckoned from the top down in slices, each
/// carrying what is above it and the turning of the wind.
///
/// A leg of timber taller than a tree is spliced from trunks. Pressed together the ends bear on
/// one another; but where the wind would lift the windward legs, their whole pull goes through
/// one stick's splice, and there is a height past which none is strong enough.
fn open_tower(stuff: &Stuff, place: &Place, high: f64, load: f64, top_wind: f64) -> Option<f64> {
    const SLICES: usize = 40;
    // A leg between two braces is short enough to use this much of its strength.
    const SHORT: f64 = 0.6;
    if !stuff.pulls() || !stuff.can(&["riveted", "welded", "forged", "cast", "sawn"]) {
        return None;
    }
    let plate = stuff.thinnest(high)?;
    let bears = SHORT * stuff.crush.min(stuff.pull);
    let foot = (high / 6.0).max(1.0);
    let top = (foot / 4.0).max(0.8);
    let slice = high / SLICES as f64;
    let (mut weight, mut own, mut push, mut turning) = (load, 0.0, top_wind, 0.0);
    for at in 0..SLICES {
        let down = (at as f64 + 0.5) / SLICES as f64;
        let wide = top + (foot - top) * down;
        turning += push * slice;
        push += place.wind(high * (1.0 - down)) * OPENWORK * wide * slice;
        if stuff.has_grain() && high > STICK_LONG {
            let lifts = (turning / wide - 0.5 * weight) / 2.0;
            if lifts > SCARF * stuff.pull * STICK_SIDE * STICK_SIDE {
                return None;
            }
        }
        let area = (weight / bears + 2.0 * turning / (wide * bears)).max(4.0 * 20.0 * plate * plate);
        let more = stuff.density * area * slice * BRACING * JOINTS;
        weight += more * place.g;
        own += more;
        if own * place.g > 1e4 * load.max(1.0) {
            return None;
        }
    }
    Some(own / 1000.0)
}

/// What carries one square metre of roof: rafters or trusses with the battens across.
/// The tiles, slates or sheets on it are a load, and are bought by name.
pub(super) fn roof(stuff: &Stuff, size: &Size, place: &Place) -> Option<Need> {
    let span = size.get("span_m", 6.0);
    // Wind presses on one slope while it sucks at the other; half of it counts as load.
    let load = size.get("load_kg_m2", 120.0) * place.g + 0.5 * place.wind(size.get("high_m", 8.0));
    let mut lightest: Option<f64> = None;
    for apart in [0.4, 0.6, 1.0, 2.0, 3.0, 4.5, 6.0] {
        let Some(rafter) = beam_of(stuff, place, span, load * apart, span / 5.0) else { continue };
        // Battens reach from one rafter to the next, one in every metre and a half of slope
        // or closer.
        let every = 1.5f64.min(2.0 * apart);
        let Some(batten) = beam_of(stuff, place, apart, load * every, apart / 4.0) else { continue };
        let tonnes = rafter / (span * apart) + batten / (apart * every);
        lightest = Some(lightest.map_or(tonnes, |t| t.min(tonnes)));
    }
    Some(Need { tonnes: lightest?, shaping: 1.0, up_m: size.get("high_m", 8.0), thick_m: 0.0 })
}

/// So many square metres of window. A pane held on four sides is stressed by about
/// 0.3 q (b/t)², b its shorter side (Timoshenko, *Theory of Plates and Shells*).
pub(super) fn window(stuff: &Stuff, size: &Size, place: &Place) -> Option<Need> {
    let area = size.get("m2", 1.0);
    let wind = place.wind(size.get("high_m", 6.0));
    // Unless one says how large the panes are, they are cut as large as the thinnest
    // sheet allows and set in bars.
    let thin = stuff.thinnest(0.0)?;
    let pane = size.get("pane_m", 0.0);
    let thick = if pane > 0.0 { (pane * sqrt(0.3 * wind / stuff.bend)).max(thin) } else { thin };
    let across = if pane > 0.0 { pane } else { thin * sqrt(stuff.bend / (0.3 * wind)) };
    // Small panes are more edge to cut and more bar to fill.
    let shaping = 1.0 + 0.3 / across.max(0.05);
    Some(Need { tonnes: stuff.density * thick * area / 1000.0, shaping, up_m: 0.0, thick_m: thick })
}

/// Euler's load for a pillar and plain crushing joined into one curve (Rankine and
/// Gordon). `bears` already has an engineer's margin of about three off it, which is put
/// back for the part that depends on stiffness.
pub(super) fn bowed(bears: f64, stiff: f64, long: f64, reach: f64) -> f64 {
    if stiff <= 0.0 {
        return bears;
    }
    let slender = long / reach;
    bears / (1.0 + 3.0 * bears / (PI * PI * stiff) * slender * slender)
}
