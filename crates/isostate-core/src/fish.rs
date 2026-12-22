//! FISH: what the water holds, and the catch that draws it down
//! (`docs/rules/fish.md`; goods.md, piece 5).
//!
//! Fish are caught from boats within a day's row or sail of a shore or a
//! bank. A fishery is worked as a mine is (`mines.rs`): a landing stands on a
//! shore or a bank square and leases the squares within its reach, and its
//! hands share themselves among them. What a square's water holds is its own:
//!
//! - The sea within `BOAT_REACH` squares of the shore, and a lake's water, is
//!   shared out to the land square nearest it (ties to the first in map
//!   order); a river's channel is the square's own, as wide as Leopold and
//!   Maddock's rule makes its flow (`RIVER_WIDTH_M`). Each holds, unfished,
//!   `SEA_T_KM2` or `RIVER_T_KM2` tonnes a square kilometre. The land's field
//!   `World::fish` is that, against `FULL_T`.
//! - The stock grows back as Schaefer's does, `REGROW s (1 - s)` a year of
//!   what it holds unfished, so that a water fished to half yields most,
//!   `REGROW / 4` of it a year, and a water fished harder yields less the year
//!   after. The year's catch is taken off it (`year`), never below
//!   `LEAST_STOCK`.
//! - The richness a landing's hands meet on a square is its field times the
//!   share of its stock left (`rich`), in place of the mines' wearing.
//!
//! The sea's stock and its growth are read from sources (below); the reach,
//! the rivers' and lakes' stock and the least stock are estimates, said so in
//! RULES.md and in goods-choices.md ("Fish").

use crate::state::State;

/// The squares of sea within a day's row or sail of the shore, out and back:
/// 10 km, five squares of 2 km (an estimate).
pub const BOAT_REACH: usize = 5;

/// Fish a square kilometre of the sea's shallows holds, unfished, tonnes: the
/// North Sea's catch of 1995, 3.5 million tonnes of fish and shellfish over
/// its 570,000 km² (Wikipedia, "North Sea", read 18 December 2026), 6.1 t a
/// km² a year, taken as the most it yields, `REGROW / 4` of what it holds
/// unfished: 4 × 6.14 / 0.51, 48 t a km².
pub const SEA_T_KM2: f64 = 48.0;

/// Fish a square kilometre of a lake or a river holds, unfished, tonnes (an
/// estimate).
pub const RIVER_T_KM2: f64 = 30.0;

/// A river's width, m, for its mean flow Q in m³/s: `RIVER_WIDTH_M * sqrt(Q)`,
/// Leopold and Maddock's form (1953), its factor an estimate.
pub const RIVER_WIDTH_M: f64 = 4.0;

/// How fast a thin stock grows back, a year: Schaefer's r, FishBase's prior
/// for the Atlantic cod, 0.51 (95% from 0.34 to 0.76, from 66 stock
/// assessments; fishbase.se, Gadus morhua, read 18 December 2026), taken for
/// every water's fish.
pub const REGROW: f64 = 0.51;

/// The least share of its unfished stock a water keeps, however hard it is
/// fished: the fish too small or too scattered for the nets (an estimate).
pub const LEAST_STOCK: f64 = 0.02;

/// What a land square's water holds when its field is 1: a straight shore's,
/// the sea out to `BOAT_REACH` squares, tonnes. A headland's is more.
pub const FULL_T: f64 = SEA_T_KM2 * 4.0 * BOAT_REACH as f64;

/// The field of the fish on every land square (`World::fish`): the tonnes its
/// water holds unfished, against `FULL_T` (1 for a straight shore). `sea` and `lake` mark the
/// squares of open sea and of lake, `land` the land, `discharge` each square's
/// largest stream (m³/s) and `river` whether it is a river.
pub fn field(w: usize, h: usize, land: &[bool], sea: &[bool], lake: &[bool], discharge: &[f32], river: &[bool]) -> Vec<f64> {
    let n = w * h;
    let mut tonnes = vec![0.0; n];
    // the open water nearest each land square, square by square outward from the shore (breadth first,
    // eight neighbours, the first land square in map order winning a tie)
    let mut owner = vec![usize::MAX; n];
    let mut depth = vec![0usize; n];
    let mut queue = std::collections::VecDeque::new();
    let near = |c: usize| -> Vec<usize> {
        let (y, x) = ((c / w) as isize, (c % w) as isize);
        crate::world::NEIGH8
            .iter()
            .filter_map(|&(dy, dx)| {
                let (yy, xx) = (y + dy, x + dx);
                (yy >= 0 && xx >= 0 && yy < h as isize && xx < w as isize).then(|| yy as usize * w + xx as usize)
            })
            .collect()
    };
    for c in 0..n {
        if land[c] {
            owner[c] = c;
            queue.push_back(c);
        }
    }
    while let Some(c) = queue.pop_front() {
        if depth[c] >= BOAT_REACH {
            continue;
        }
        for k in near(c) {
            if owner[k] == usize::MAX && (sea[k] || lake[k]) {
                owner[k] = owner[c];
                depth[k] = depth[c] + 1;
                queue.push_back(k);
            }
        }
    }
    for c in 0..n {
        if !land[c] && owner[c] != usize::MAX {
            tonnes[owner[c]] += 4.0 * if lake[c] { RIVER_T_KM2 } else { SEA_T_KM2 };
        }
    }
    for c in 0..n {
        if land[c] && river[c] {
            let width_km = RIVER_WIDTH_M * (discharge[c].max(0.0) as f64).sqrt() / 1000.0;
            tonnes[c] += width_km * 2.0 * RIVER_T_KM2;
        }
    }
    (0..n).map(|c| if land[c] { tonnes[c] / FULL_T } else { 0.0 }).collect()
}

/// The tonnes square c's water holds unfished.
fn unfished_t(st: &State, c: usize) -> f64 {
    st.world.fish.get(c).copied().unwrap_or(0.0) * FULL_T
}

/// The share of its unfished stock square c's water holds now (1 before any
/// catch, and on a world made before the fish).
pub fn left(st: &State, c: usize) -> f64 {
    st.fish_stock.get(c).copied().unwrap_or(1.0)
}

/// The richness a landing's hands meet on square c, whose field is `f`.
pub fn rich(st: &State, c: usize, f: f64) -> f64 {
    f * left(st, c)
}

/// The year's catch, loads of `unit_t` tonnes a square, taken off each
/// square's stock, and the stock grown back (`mines::review`, after the books
/// of the year are closed).
pub fn year(st: &mut State, caught: &[f64], unit_t: f64) {
    let n = st.N;
    if st.fish_stock.len() != n {
        st.fish_stock = vec![1.0; n];
    }
    for c in 0..n {
        let full = unfished_t(st, c);
        if full <= 0.0 {
            continue;
        }
        let s = st.fish_stock[c];
        let taken = caught.get(c).copied().unwrap_or(0.0) * unit_t / full;
        st.fish_stock[c] = (s + REGROW * s * (1.0 - s) - taken).clamp(LEAST_STOCK, 1.0);
        crate::caps!(FishLeast, 0, 1.0, (s + REGROW * s * (1.0 - s) - taken).min(1.0), st.fish_stock[c]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_headland_holds_more_than_a_bay_and_a_river_holds_some() {
        // a 7 by 5 map: land on the left three columns, sea on the right; one river square inland
        let (w, h) = (7, 5);
        let land: Vec<bool> = (0..w * h).map(|c| c % w < 3).collect();
        let sea: Vec<bool> = land.iter().map(|l| !l).collect();
        let lake = vec![false; w * h];
        let mut discharge = vec![0.0f32; w * h];
        let mut river = vec![false; w * h];
        discharge[2 * w] = 100.0;
        river[2 * w] = true;
        let f = field(w, h, &land, &sea, &lake, &discharge, &river);
        // the shore column owns the sea; the inland squares none but the river's
        assert!(f[2 * w + 2] > 0.0 && f[2 * w + 1] == 0.0);
        assert!(f[2 * w] > 0.0 && f[2 * w] < f[2 * w + 2]);
        let total: f64 = f.iter().sum::<f64>() * FULL_T;
        let sea_t = 4.0 * SEA_T_KM2 * (4 * h) as f64;
        let river_t = RIVER_WIDTH_M * 10.0 / 1000.0 * 2.0 * RIVER_T_KM2;
        assert!((total - sea_t - river_t).abs() < 1e-9, "{total} against {}", sea_t + river_t);
    }

    #[test]
    fn a_stock_fished_at_half_holds_and_fished_harder_falls() {
        let mut st = State::default();
        st.N = 1;
        st.world.fish = vec![1.0];
        let msy_t = REGROW / 4.0 * FULL_T;
        st.fish_stock = vec![0.5];
        year(&mut st, &[msy_t], 1.0);
        assert!((st.fish_stock[0] - 0.5).abs() < 1e-12);
        year(&mut st, &[2.0 * msy_t], 1.0);
        assert!(st.fish_stock[0] < 0.5);
        let was = st.fish_stock[0];
        year(&mut st, &[0.0], 1.0);
        assert!(st.fish_stock[0] > was);
        year(&mut st, &[100.0 * FULL_T], 1.0);
        assert_eq!(st.fish_stock[0], LEAST_STOCK);
    }
}
