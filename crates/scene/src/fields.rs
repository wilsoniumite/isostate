//! Fields, and what stands round and on them (design pages 14, 16 and 17).
//!
//! `plan` lays a tract out, `fence` says what stands on its cuts, `crops` what a field looks like
//! on a day, `work` who is out there and what they leave standing. Here the fences go up.

pub(crate) mod crops;
pub(crate) mod fence;
pub(crate) mod plan;
pub(crate) mod work;

use crate::ground::Scope;
use crate::ground::grain::unit;
use crate::ground::lay::{Cloth, Laid, Run};
use crate::woods::Costume;
use crate::{LARGER, Lit, Placed};
use base::*;
use board::Thing;
use fence::Fence;
use kit::{FieldPart, Kit, Piece, PieceWhat};

/// Something that stands on a field for a few weeks only.
pub(crate) struct Seasonal {
    pub placed: Placed,
    pub on: On,
}

/// When it stands there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum On {
    /// Beasts out at grass: not in deep snow.
    Out { tract: TractId },
    /// Flowers, while they are out.
    Blooms { tract: TractId, month: f32 },
    /// Whatever goes on this water, while it is not ice.
    Open(Cloth),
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
                lit: Lit::default(), climbs: 0.0,
            });
        }
    }
}
