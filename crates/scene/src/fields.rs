//! Fields, and what stands round and on them (design pages 14, 16 and 17).
//!
//! `plan` lays a tract out, `fence` says what stands on its cuts, `crops` what colour a
//! field has in a month. Here the fences go up, the stooks and haycocks, and the rows of an
//! orchard.

pub(crate) mod crops;
pub(crate) mod fence;
pub(crate) mod plan;

use crate::ground::Scope;
use crate::ground::grain::unit;
use crate::ground::lay::{Laid, Run};
use crate::woods::Costume;
use crate::{LARGER, Lit, Placed};
use base::*;
use board::Thing;
use fence::Fence;
use kit::{FieldPart, Kit, Load, PersonState, Piece, PieceWhat, Vehicle, VehicleWhat};
use land::Use;

/// Something that stands on a field for a few weeks only.
pub(crate) struct Seasonal {
    pub placed: Placed,
    pub on: On,
}

/// When it stands there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum On {
    /// Sheaves in stooks or bales, on ploughland that has this place in the tract, for so
    /// many months after the harvest.
    Reaped { tract: TractId, place: f64, months: f32 },
    /// Hay in cocks.
    Mown { tract: TractId },
    /// Beasts out at grass: not in deep snow.
    Out { tract: TractId },
    /// Flowers, while they are out.
    Blooms { tract: TractId, month: f32 },
    Always,
}

/// Puts the fences along the cuts between fields. Each stretch lies on one plane of the
/// ground. Where that is steep the pieces are short, or their ends would hang in the air.
pub(crate) fn fences(scope: &Scope, kit: &dyn Kit, runs: &[Run], out: &mut Laid) {
    if scope.size > 2 { return; }
    let wanted = match scope.size { 0 => 1.0, 1 => 1.8, _ => 3.0 };
    for r in runs {
        let Some(part) = r.fence.part() else { continue };
        let (dx, dy) = (r.b[0] - r.a[0], r.b[1] - r.a[1]);
        let long = maths::hypot(dx, dy);
        if long < 1.5 { continue; }
        let key = key_of("fence").and((r.a[0] * 8.0) as i64 as u64).and((r.a[1] * 8.0) as i64 as u64);
        let stands = kit.stands_on(&Piece { what: PieceWhat::Field(part.clone()), turn: 0 });
        let natural = (stands[0] * LARGER).max(1.0) as f64;
        let climbs = (r.up[1] - r.up[0]).abs();
        let n = (long / (natural * wanted)).max(climbs / (0.6 * wanted)).ceil().clamp(1.0, 64.0) as usize;
        let size = (long / n as f64 / stands[0].max(0.1) as f64) as f32;
        for i in 0..n {
            let t = (i as f64 + 0.5) / n as f64;
            // A gate here and there, and gaps in an old hedge.
            let whim = unit(key, i as u64);
            if r.fence == Fence::Hedge && whim < 0.035 { continue; }
            let gate = scope.size == 0 && whim > 0.985 && long / n as f64 > 4.0;
            let what = if gate { FieldPart::Gate } else { part.clone() };
            let piece = out.piece(Costume::Same(Piece { what: PieceWhat::Field(what), turn: (whim * 8.0) as u8 }));
            // Sunk a little on a slope, so that its lower end still meets the ground.
            let up = maths::lerp(r.up[0], r.up[1], t) - climbs / n as f64 / 3.0;
            out.patch.placed.push(Placed {
                piece,
                at: [(r.a[0] + dx * t) as f32, up as f32, -(r.a[1] + dy * t) as f32],
                turn: maths::atan2(dy, dx) as f32,
                size: [size, LARGER * (0.85 + 0.3 * unit(key, 90 + i as u64) as f32), LARGER],
                of: Thing::Tract(r.tract),
                risen: 1.0,
                lit: Lit::default(),
            });
        }
    }
}

/// Those who bring a field in, on the days on which it is brought in: a row of hands with scythes
/// and rakes, then a machine behind horses, then one that does all of it.
#[allow(clippy::too_many_arguments)]
fn reapers(scope: &Scope, id: TractId, what: Use, place: f64, key: Key, middle: [f64; 2], machines: f32, out: &mut Laid) {
    let year = scope.when.day.year();
    let on = if what == Use::Meadow { On::Mown { tract: id } } else { On::Reaped { tract: id, place, months: 0.5 } };
    let look = unit(key, 7) * 6.28;
    let (c, s) = (maths::cos(look), maths::sin(look));
    // So many in a line across the field, each a little behind the last as they swing.
    let list: Vec<(PieceWhat, f64, f64)> = if machines > 0.7 && year >= 1950 && what == Use::Plough {
        vec![(PieceWhat::Vehicle(Vehicle { what: VehicleWhat::Combine, decade: ((year - 6) / 10).clamp(195, 205) as u8, load: Load::Empty }), 0.0, 0.0)]
    } else if machines > 0.35 && year >= 1865 {
        let machine = if machines > 0.7 { VehicleWhat::Tractor } else { VehicleWhat::Reaper };
        vec![(PieceWhat::Vehicle(Vehicle { what: machine, decade: ((year - 6) / 10).clamp(186, 205) as u8, load: Load::Empty }), 0.0, 0.0)]
    } else {
        let dress = crate::things::dress(year);
        (0..5).map(|i| (PieceWhat::Person { dress, state: PersonState::Reaping }, 5.5 * (i as f64 - 2.0), 3.0 * i as f64)).collect()
    };
    for (i, (what, along, behind)) in list.into_iter().enumerate() {
        let at = [middle[0] + c * along - s * behind, middle[1] + s * along + c * behind];
        if !scope.is_mine(at) || !scope.is_free(at, 3.0) { continue; }
        let piece = out.piece(Costume::Same(Piece { what, turn: (unit(key, 20 + i as u64) * 8.0) as u8 }));
        let placed = Placed { piece, at: scope.stand(at, 0.0), turn: look as f32, size: [LARGER; 3], of: Thing::Tract(id), risen: 1.0, lit: Lit::default() };
        out.seasonal.push(Seasonal { placed, on });
    }
}

/// Stooks, bales and haycocks. They are laid with the field and shown when it is reaped.
pub(crate) fn harvest(scope: &Scope, out: &mut Laid) {
    if scope.size > 1 { return; }
    let machines = |t: TractId| scope.line(t).map_or(0.0, |l| l.machines);
    let step = if scope.size == 0 { 26.0 } else { 40.0 };
    for (id, plan) in &scope.plans {
        for lot in &plan.lots {
            if !matches!(lot.what, Use::Plough | Use::Meadow) || lot.m2 < 1500.0 { continue; }
            // In rows, as they were bound: along the longer way of the field.
            let half = maths::sqrt(lot.m2) * 0.8;
            let natural = |p: [f64; 2]| scope.natural(p).map_or(0.0, |n| n.1);
            let middle = plan.uv(lot.middle, natural(lot.middle));
            let n = (half / step).floor().min(6.0) as i32;
            if scope.size == 0 { reapers(scope, *id, lot.what, lot.place, lot.key, plan.sheet(middle, natural), machines(*id), out); }
            for j in -n..=n {
                for i in -n..=n {
                    let uv = [middle[0] + i as f64 * step, middle[1] + j as f64 * step * 0.8];
                    if plan.lot(uv).is_none_or(|l| l.key != lot.key) { continue; }
                    let at = plan.sheet(uv, natural);
                    if !scope.is_mine(at) || !scope.is_free(at, 4.0) { continue; }
                    let key = lot.key.and(i as u32 as u64).and(j as u32 as u64);
                    let (part, on) = match lot.what {
                        Use::Meadow => (if machines(*id) > 0.7 { FieldPart::Bale } else { FieldPart::HayCock }, On::Mown { tract: *id }),
                        _ if machines(*id) > 0.7 => (FieldPart::Bale, On::Reaped { tract: *id, place: lot.place, months: 1.4 }),
                        _ => (FieldPart::Stook, On::Reaped { tract: *id, place: lot.place, months: 0.9 }),
                    };
                    let piece = out.piece(Costume::Same(Piece { what: PieceWhat::Field(part), turn: (unit(key, 1) * 8.0) as u8 }));
                    let placed = Placed { piece, at: scope.stand(at, 0.0), turn: (unit(key, 2) * 6.28) as f32, size: [LARGER; 3], of: Thing::Tract(*id), risen: 1.0, lit: Lit::default() };
                    out.seasonal.push(Seasonal { placed, on });
                }
            }
        }
    }
}
