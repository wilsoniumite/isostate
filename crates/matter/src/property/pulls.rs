//! What pulls, turns, springs back, cuts, conducts or holds on by itself: wires, ropes,
//! shafts, springs, edges, magnets.

use super::{Need, Place, Size, Stuff};
use base::maths::{PI, cbrt, pow, sqrt};

/// One run of wire that brings `amps` over `long_m` and back is the business of whoever
/// asks; this is one wire, one way.
pub(super) fn wire(stuff: &Stuff, size: &Size, place: &Place) -> Option<Need> {
    let amps = size.get("amps", 5.0);
    let long = size.get("long_m", 100.0);
    let volts = size.get("volts", 230.0);
    let lost = size.get("loss", 0.05) * volts;
    let conducts = stuff.conducts * 1.0e6;
    // Ohm: the thinner, the more of the push is used up on the way.
    let by_loss = amps * long / (conducts * lost);
    // A short wire is sized by its own warmth: what it burns has to leave through its
    // skin, and 400 watts a square metre keep it some 30 degrees over the room.
    let by_warmth = pow(amps * amps / (conducts * 400.0 * 2.0 * sqrt(PI)), 2.0 / 3.0);
    // Between poles it hangs by its own strength: 50 metres apart, sagging a fortieth.
    if long > 50.0 && stuff.density * place.g * 50.0 * 5.0 > stuff.pull {
        return None;
    }
    // Thinner than half a millimetre it breaks in the hand.
    let area = by_loss.max(by_warmth).max(PI / 4.0 * 0.0005 * 0.0005);
    let tonnes = stuff.density * area * long / 1000.0;
    // Fine wire goes through more dies: the work follows its length more than its weight.
    let across = sqrt(4.0 * area / PI);
    Some(Need { tonnes, shaping: 1.0 + 0.001 / across, up_m: if long > 50.0 { 8.0 } else { 1.0 }, thick_m: 0.0 })
}

/// How much more a cable bears that hangs still than one that runs. What `pull` says of a rope
/// has a margin of about seven left on it, for being bent over wheels day after day, for jerks
/// and for wear nobody sees. The cable of a hanging bridge knows none of that and is trusted
/// with a margin of 2.7: the Golden Gate's with 82,000 pounds a square inch of 220,000, from
/// memory.
const HANGS_STILL: f64 = 2.6;

/// One rope that lifts `pull_t` from `long_m` below. It carries itself as well, so there
/// is a depth past which a rope of one stuff lifts nothing: strength over weight. With `still`
/// at 1 it never runs: a stay, or the cable of a bridge.
pub(super) fn rope(stuff: &Stuff, size: &Size, place: &Place) -> Option<Need> {
    let load = size.get("pull_t", 1.0) * 1000.0 * place.g;
    let long = size.get("long_m", 50.0);
    let bears = stuff.pull * if size.get("still", 0.0) > 0.0 { HANGS_STILL } else { 1.0 };
    let left = bears - stuff.density * place.g * long;
    if left <= 0.0 {
        return None;
    }
    // A cord thinner than three millimetres cuts the hand.
    let area = (load / left).max(PI / 4.0 * 0.003 * 0.003);
    Some(Need { tonnes: stuff.density * area * long / 1000.0, shaping: 1.0, up_m: 0.0, thick_m: 0.0 })
}

/// Metres a second at which the skin of something softer than wrought iron may slide in its
/// bearings before it wears oval. Set by the line shafts of oak in the first mills.
const SOFT_SLIDES: f64 = 1.0;
/// Hardness, Mohs, from which a journal keeps its polish.
const KEEPS_TRUE: f64 = 3.0;

/// One round shaft that carries `kw` at `turns` a minute, two metres long unless said.
pub(super) fn shaft(stuff: &Stuff, size: &Size, _place: &Place) -> Option<Need> {
    let kw = size.get("kw", 10.0);
    let turns = size.get("turns", 100.0).max(0.1);
    let long = size.get("long_m", 2.0);
    if stuff.stiff <= 0.0 {
        return None;
    }
    let twist = kw * 1000.0 * 60.0 / (2.0 * PI * turns);
    // Coulomb: stress at the skin is 16 T / π d³. What turns is bent to and fro at every
    // turn as well, so it is trusted with four tenths of what it bears when pulled. Wood
    // splits along the grain long before that.
    let (shears, twists) = if stuff.has_grain() { (0.1, 0.06) } else { (0.4, 0.38) };
    let by_strength = cbrt(16.0 * twist / (PI * shears * stuff.pull));
    // No more than a quarter of a degree of twist in a metre, or the gears chatter.
    let quarter_degree = 0.25 * PI / 180.0;
    let by_twist = pow(32.0 * twist / (PI * twists * stuff.stiff * quarter_degree), 0.25);
    let across = by_strength.max(by_twist).max(2.0 * stuff.thinnest(0.0)?);
    let slides = PI * across * turns / 60.0;
    // A wheel flies apart when its rim runs too fast, however little it carries.
    let flung = 0.41 * stuff.density * slides * slides;
    // A shaft thicker than half its length is a drum.
    if flung > stuff.pull || (stuff.hard < KEEPS_TRUE && slides > SOFT_SLIDES) || across > 0.5 * long.max(2.0) {
        return None;
    }
    Some(Need { tonnes: stuff.density * PI / 4.0 * across * across * long / 1000.0, shaping: 1.5, up_m: 1.0, thick_m: 0.0 })
}

/// One spring that stores so many joules. A cubic metre pulled to its limit holds
/// strength² / 2 stiffness; a leaf or a coil gets at about a third of that, because only
/// its skin works to the full.
pub(super) fn spring(stuff: &Stuff, size: &Size, _place: &Place) -> Option<Need> {
    let joules = size.get("joules", 10.0);
    if stuff.stiff <= 0.0 {
        return None;
    }
    let holds = stuff.pull * stuff.pull / (2.0 * stuff.stiff) / 3.0;
    let tonnes = stuff.density * joules / holds / 1000.0;
    Some(Need { tonnes: tonnes.max(1.0e-6), shaping: 2.0, up_m: 0.0, thick_m: 0.0 })
}

/// One edge: a bit of 20 cubic centimetres, ground until it is gone. It has to be harder
/// than what it cuts, at the heat of the cut, and what is harder still lasts longer.
/// Wear goes about as the inverse of hardness (Archard 1953); a step of Mohs is near half
/// as hard again, so each step in hand makes two edges do the work of three.
pub(super) fn cutting_edge(stuff: &Stuff, size: &Size, _place: &Place) -> Option<Need> {
    const BIT_M3: f64 = 20.0e-6;
    let spare = stuff.hard - size.get("hardness", 5.0);
    if spare < 0.0 || !stuff.serves_at(size.get("celsius", 100.0)) {
        return None;
    }
    let used = BIT_M3 / pow(1.5, spare);
    Some(Need { tonnes: stuff.density * used / 1000.0, shaping: 3.0, up_m: 0.0, thick_m: 0.0 })
}

/// Joules that a cubic metre of a magnet holds outside itself (its energy product) where the
/// facts do not say it: that of hardened steel, the weakest of the made ones.
const WEAKEST: f64 = 1600.0;

/// One magnet that keeps up a field of so many joules in a gap. The field in the gap
/// holds half of the product at best, and leaks leave about half of that.
pub(super) fn magnet(stuff: &Stuff, size: &Size, _place: &Place) -> Option<Need> {
    let joules = size.get("joules", 1.0);
    let product = if stuff.magnet > 0.0 { stuff.magnet } else { WEAKEST };
    if !stuff.serves_at(size.get("celsius", 60.0)) {
        return None;
    }
    Some(Need { tonnes: stuff.density * joules / (0.25 * product) / 1000.0, shaping: 1.0, up_m: 0.0, thick_m: 0.0 })
}
