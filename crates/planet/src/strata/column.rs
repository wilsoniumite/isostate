//! The layers under one point, from the surface down: laying on, wearing off, pushing
//! molten rock in between, folding and baking.
//!
//! The first layer always begins at nought and the last always reaches to [`DEEP`], so a
//! column is never empty and never has a hole.

use super::Rocks;
use crate::Layer;
use base::RockId;

/// Metres to which the ground is told. No shaft and no cut goes near it.
pub(crate) const DEEP: f32 = 30_000.0;
/// Layers kept under one point. Beyond that the thinnest is counted with the one beside
/// it: five metres of sand between two muds say nothing on a map of kilometres.
const KEPT: usize = 18;

pub(crate) fn plain(rock: RockId, age: u8) -> Vec<Layer> { vec![Layer { rock, from_m: 0.0, to_m: DEEP, age }] }

/// Wears so many metres off the top.
pub(crate) fn wear_off(column: &mut Vec<Layer>, metres: f32) {
    if metres <= 0.0 || column.is_empty() { return; }
    let gone = column.iter().take_while(|l| l.to_m <= metres).count().min(column.len() - 1);
    column.drain(..gone);
    for l in column.iter_mut() {
        l.from_m = (l.from_m - metres).max(0.0);
        l.to_m = (l.to_m - metres).max(l.from_m);
    }
    ends_deep(column);
}

/// Lays so many metres on the top.
pub(crate) fn lay_on(column: &mut Vec<Layer>, rock: RockId, metres: f32, age: u8) {
    // Less than this is dust on a map.
    if metres < 2.0 { return; }
    for l in column.iter_mut() {
        l.from_m += metres;
        l.to_m += metres;
    }
    match column.first_mut() {
        Some(top) if top.rock == rock && top.age == age => top.from_m = 0.0,
        _ => column.insert(0, Layer { rock, from_m: 0.0, to_m: metres, age }),
    }
    ends_deep(column);
    tidy(column);
}

/// Molten rock takes the place of what lay between two depths.
pub(crate) fn push_in(column: &mut Vec<Layer>, rock: RockId, from_m: f32, to_m: f32, age: u8) {
    let to_m = to_m.min(DEEP - 1.0);
    if to_m - from_m < 5.0 { return; }
    let new = Layer { rock, from_m, to_m, age };
    let mut out = Vec::with_capacity(column.len() + 2);
    let mut put = false;
    for l in column.iter() {
        if l.to_m <= from_m {
            out.push(*l);
            continue;
        }
        if l.from_m < from_m { out.push(Layer { to_m: from_m, ..*l }); }
        if !put {
            out.push(new);
            put = true;
        }
        if l.to_m > to_m { out.push(Layer { from_m: l.from_m.max(to_m), ..*l }); }
    }
    *column = out;
    ends_deep(column);
    tidy(column);
}

/// Folding heaps layers on themselves: everything above the oldest gets thicker.
pub(crate) fn heap_up(column: &mut [Layer], times: f32) {
    let last = column.len().saturating_sub(1);
    let mut at = 0.0;
    for (i, l) in column.iter_mut().enumerate() {
        let thick = l.to_m - l.from_m;
        l.from_m = at;
        at += if i < last { thick * times } else { thick };
        l.to_m = at;
    }
    ends_deep(column);
}

/// What heat and weight make of rock. `more_m` is how much deeper a place seems to a rock
/// than it is, because a range is hot below.
pub(crate) fn bake(column: &mut Vec<Layer>, more_m: f32, rocks: &Rocks) {
    // A thick layer bakes from below: it is parted where one kind passes into the next.
    let mut out: Vec<Layer> = Vec::with_capacity(column.len() + 3);
    for l in column.iter() {
        let mut from = l.from_m;
        while from < l.to_m {
            let (rock, until) = rocks.baked(l.rock, from + more_m);
            let to = if until.is_finite() { (until - more_m).clamp(from + 1.0, l.to_m.max(from + 1.0)).min(l.to_m) } else { l.to_m };
            let to = if to <= from { l.to_m } else { to };
            out.push(Layer { rock, from_m: from, to_m: to, age: l.age });
            from = to;
        }
    }
    *column = out;
    ends_deep(column);
    tidy(column);
}

/// The rock and its age at a depth.
pub(crate) fn at_depth(column: &[Layer], metres: f32) -> Option<&Layer> {
    column.iter().find(|l| metres < l.to_m).or(column.last())
}

/// Where what an age laid down begins and ends under this point, if any of it is left.
/// The last layer is what everything was laid on and holds no beds.
pub(crate) fn of_age(column: &[Layer], age: u8) -> Option<(f32, f32)> {
    let mut found: Option<(f32, f32)> = None;
    for l in column[..column.len().saturating_sub(1)].iter().filter(|l| l.age == age) {
        found = Some(match found {
            None => (l.from_m, l.to_m),
            Some((a, b)) => (a.min(l.from_m), b.max(l.to_m)),
        });
    }
    found
}

/// The topmost layer of one of some rocks, of an age if one is given.
pub(crate) fn of_rock<'a>(column: &'a [Layer], rocks: &[RockId], age: Option<u8>) -> Option<&'a Layer> {
    column.iter().find(|l| rocks.contains(&l.rock) && age.is_none_or(|a| l.age == a))
}

fn ends_deep(column: &mut [Layer]) {
    if let Some(l) = column.last_mut() { l.to_m = DEEP.max(l.from_m + 1.0); }
}

/// Counts equal neighbours as one, and the thinnest with its neighbour while there are
/// too many.
fn tidy(column: &mut Vec<Layer>) {
    column.dedup_by(|below, above| {
        let same = below.rock == above.rock && below.age == above.age;
        if same { above.to_m = below.to_m; }
        same
    });
    while column.len() > KEPT {
        let thinnest = (0..column.len() - 1)
            .min_by(|a, b| {
                let thick = |i: usize| column[i].to_m - column[i].from_m;
                thick(*a).total_cmp(&thick(*b)).then(a.cmp(b))
            })
            .unwrap_or(0);
        let gone = column.remove(thinnest);
        // Of the two beside it the one nearer in age takes its place.
        let above = thinnest.checked_sub(1);
        match above {
            Some(i) if column[i].age.abs_diff(gone.age) <= column[thinnest].age.abs_diff(gone.age) => column[i].to_m = gone.to_m,
            _ => column[thinnest].from_m = gone.from_m,
        }
    }
}
