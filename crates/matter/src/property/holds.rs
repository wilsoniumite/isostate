//! What holds something in or keeps heat where it is: tanks, boilers, furnace linings,
//! warm coats for walls and pipes.

use super::{Need, Place, Size, Stuff};
use base::maths::{PI, pow, sqrt};

/// Kilograms in a cubic metre of water. Most of what stands in vats and tanks is close
/// to it.
const WATER: f64 = 1000.0;
/// One bar in pascals.
const BAR: f64 = 1.0e5;
/// A riveted or welded seam beside the whole plate, the usual figure of boiler rules.
const SEAM: f64 = 0.7;
/// Plate added to what strength asks for, for rust eating it: metres.
const RUST: f64 = 0.0015;
/// Flues or tubes, stays and doors, beside the plain shell of a boiler.
const FLUES: f64 = 1.6;
/// What is narrower than this, in metres, has no room for them: a pipe, a cylinder, a
/// drum. It has flanges.
const ROOM_FOR_FLUES: f64 = 0.6;
const FLANGES: f64 = 1.15;
/// Metres of lining for the root of a watt a metre. Another course is worth laying until it
/// costs as much as the heat it saves, and that point goes with the root of how readily the
/// stuff leaks heat times how hot it is inside. Set by one wall that is known: a brick and
/// a half of firebrick, 35 centimetres, at 1,300 degrees.
const WORTH_LAYING: f64 = 0.0096;

/// One cubic metre of room in a basin dug into the ground, a lock or a dock, five times as long
/// as it is wide. It stands empty as often as full, and then the wet earth behind leans on
/// straight walls that nothing ties together. So no hoop holds it, and each wall has to be
/// heavy enough to stand by itself, as a dam is, and hard enough not to give at its foot.
fn basin(stuff: &Stuff, place: &Place, holds: f64, high: f64) -> Option<Need> {
    let foot = (high * sqrt(WATER / stuff.density)).max(stuff.thinnest(0.0)?);
    // When it leans as far as it may, all its weight comes on the outer third of its foot.
    if foot > high || stuff.crush < 3.0 * stuff.density * place.g * high {
        return None;
    }
    let floor = holds / high;
    let round = 12.0 * sqrt(floor / 5.0);
    // The walls thin toward the top. The floor holds them apart and keeps the springs down.
    let mean = 0.5 * foot;
    let tonnes = stuff.density * mean * (round * high + floor) / 1000.0 / holds;
    Some(Need { tonnes, shaping: 1.0, up_m: 0.5 * high, thick_m: foot })
}

/// One cubic metre of room in an upright round vessel that holds `holds_m3` in all.
/// Full of water unless a pressure is given.
pub(super) fn vessel(stuff: &Stuff, size: &Size, place: &Place) -> Option<Need> {
    let holds = size.get("holds_m3", 1.0);
    let bar = size.get("bar", 0.0);
    let celsius = size.get("celsius", 20.0);
    // As high as it is wide, unless said.
    let high = size.get("high_m", pow(4.0 * holds / PI, 1.0 / 3.0));
    let round = sqrt(holds / (PI * high));
    if !stuff.serves_at(celsius) {
        return None;
    }
    if size.get("dug", 0.0) > 0.0 {
        return basin(stuff, place, holds, high);
    }
    let from = stuff.thinnest(0.0)?;
    let press = WATER * place.g * high + bar * BAR;
    // As a ring in tension; or, for stone and brick, as a wall heavy enough to stand
    // against the push. The rule for a dam with nothing pulling at its heel is
    // t = h √(water / wall) (Rankine 1872).
    let ring = if stuff.pull > 0.0 { press * round / (stuff.pull * SEAM) } else { f64::INFINITY };
    let heavy = if bar > 0.0 { f64::INFINITY } else { high * sqrt(WATER / stuff.density) };
    let foot = ring.min(heavy).max(from);
    if foot > round.max(high) {
        return None;
    }
    // Under water the wall thins toward the top; under steam it does not.
    let mean = if bar > 0.0 { foot } else { (0.5 * foot).max(from) };
    let rust = if stuff.can(&["rolled", "forged", "cast"]) { RUST } else { 0.0 };
    let ends = if bar > 0.0 { 2.0 } else { 1.0 };
    let shell = 2.0 * PI * (round + 0.5 * mean) * high * (mean + rust);
    let bottom = ends * PI * round * round * (mean + rust);
    let tonnes = stuff.density * (shell + bottom) / 1000.0 / holds;
    Some(Need { tonnes, shaping: 1.0, up_m: 0.5 * high, thick_m: foot + rust })
}

/// One boiler with its flues. The shell is a ring in tension, p D / 2 t (Mariotte). A metal
/// that does not serve at the heat of its plates is out, however thick.
pub(super) fn boiler(stuff: &Stuff, size: &Size, _place: &Place) -> Option<Need> {
    let across = size.get("across_m", 1.5);
    let long = size.get("long_m", 5.0);
    let bar = size.get("bar", 1.0);
    // Steam's heat follows its pressure as the fourth root, within a few degrees up to
    // 100 bar. The plate over the fire is some 40 hotter than the water behind it.
    let steam = 100.0 * pow(bar + 1.0, 0.25) + 40.0;
    let celsius = size.get("celsius", steam).max(steam);
    if !stuff.serves_at(celsius) || stuff.pull <= 0.0 {
        return None;
    }
    let from = stuff.thinnest(0.0)?.max(0.004);
    let thick = (bar * BAR * across / (2.0 * stuff.pull * SEAM)).max(from) + RUST;
    // Thicker than a tenth of its width it can neither be bent round nor heated through.
    if thick > 0.1 * across {
        return None;
    }
    let shell = PI * across * long * thick + 2.0 * 1.2 * PI * across * across / 4.0 * thick;
    let beside = if across >= ROOM_FOR_FLUES { FLUES } else { FLANGES };
    Some(Need { tonnes: stuff.density * shell * beside / 1000.0, shaping: 1.5, up_m: 2.0, thick_m: thick })
}

/// So many square metres of furnace lining, as thick as it is worth laying.
pub(super) fn lining(stuff: &Stuff, size: &Size, _place: &Place) -> Option<Need> {
    let celsius = size.get("celsius", 1200.0);
    let area = size.get("m2", 1.0);
    if !stuff.serves_at(celsius) {
        return None;
    }
    let thick = (WORTH_LAYING * sqrt(stuff.heat * (celsius - 100.0).max(0.0))).max(stuff.thinnest(0.0)?);
    Some(Need { tonnes: stuff.density * thick * area / 1000.0, shaping: 1.2, up_m: 3.0, thick_m: thick })
}

/// So many square metres of something that keeps warmth in, until no more than
/// `watts_m2_degree` goes through.
pub(super) fn insulation(stuff: &Stuff, size: &Size, _place: &Place) -> Option<Need> {
    let area = size.get("m2", 1.0);
    let passes = size.get("watts_m2_degree", 0.5);
    if passes <= 0.0 || !stuff.serves_at(size.get("celsius", 20.0)) {
        return None;
    }
    // Where the bare wall already keeps enough in, the thinnest coat will do.
    let thick = (stuff.heat * (1.0 / passes - super::SKINS)).max(stuff.thinnest(0.0)?);
    // A coat thicker than half a metre takes the room it was to keep warm.
    if thick > 0.5 {
        return None;
    }
    Some(Need { tonnes: stuff.density * thick * area / 1000.0, shaping: 1.0, up_m: 2.0, thick_m: thick })
}
