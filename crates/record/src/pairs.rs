//! What goes from one town to another. Of all pairs of towns and all wares only one in some
//! thousands has anything, so here the names are written down beside the figures: ware,
//! from, to, in that order, sorted.
//!
//! The first tile of the column holds the first name in each of the tiles that follow, so
//! that a good is found without unpacking the others.

use crate::codes::{read, write};
use crate::pack::{Packed, Sheet, press, unpress};
use crate::{ALL, At, Grain};
use base::*;

/// How many stand in one tile, and the bytes of each: three names of two and a figure of
/// two.
const IN_ONE: usize = 2048;
const EACH: usize = 8;
const NO_WARE: u64 = 0xffff;

/// A pair and its ware as one number, in the order in which they are kept.
pub(crate) fn key(from: TownId, to: TownId, ware: WareId) -> Option<u64> {
    let ware = if ware == ALL { NO_WARE } else { Some(ware.0 as u64).filter(|w| *w < NO_WARE)? };
    if from.0 > 0xffff || to.0 > 0xffff { return None; }
    Some(ware << 32 | (from.0 as u64) << 16 | to.0 as u64)
}
pub(crate) fn name(key: u64) -> At {
    let ware = (key >> 32) & 0xffff;
    At::Between(TownId((key >> 16) as u32 & 0xffff), TownId(key as u32 & 0xffff), if ware == NO_WARE { ALL } else { WareId(ware as u32) })
}
/// All names of one ware lie between these two.
pub(crate) fn of_ware(ware: WareId) -> Option<(u64, u64)> {
    let first = key(TownId(0), TownId(0), ware)?;
    Some((first, first | 0xffff_ffff))
}

/// `list` is sorted by its names, and no name stands in it twice.
pub(crate) fn pack(list: &[(u64, f32)]) -> Packed {
    let mut out = Packed { rows: 1, cols: list.len() as u32, ..Packed::default() };
    if list.is_empty() { return out; }
    let firsts: Vec<u8> = list.chunks(IN_ONE).flat_map(|c| c[0].0.to_le_bytes()).collect();
    out.push(&firsts);
    for some in list.chunks(IN_ONE) {
        let n = some.len();
        let mut raw = vec![0u8; n * EACH];
        for (i, (key, v)) in some.iter().enumerate() {
            // The parts of the name that hardly change stand first.
            for k in 0..6 { raw[k * n + i] = (key >> (8 * (5 - k))) as u8; }
            let code = write(Grain::Ratio, *v);
            raw[6 * n + i] = (code >> 8) as u8;
            raw[7 * n + i] = code as u8;
        }
        out.push(&press(&raw));
    }
    out
}

fn first_of(sheet: Sheet, tile: usize, n: usize) -> u64 {
    sheet.bytes(tile).get(n * 8..n * 8 + 8).map_or(u64::MAX, |b| u64::from_le_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]]))
}

/// Everything between two names, both included.
pub(crate) fn each(sheet: Sheet, column: usize, lo: u64, hi: u64, mut put: impl FnMut(u64, f32)) {
    let (_, many, first) = sheet.head(column);
    let tiles = many.div_ceil(IN_ONE);
    // The last tile that begins at or before `lo`.
    let (mut a, mut b) = (0, tiles);
    while a < b {
        let mid = (a + b) / 2;
        if first_of(sheet, first, mid) <= lo { a = mid + 1; } else { b = mid; }
    }
    let mut raw = Vec::new();
    for t in a.saturating_sub(1)..tiles {
        if first_of(sheet, first, t) > hi { break; }
        let n = if t + 1 == tiles { many - t * IN_ONE } else { IN_ONE };
        raw.clear();
        raw.resize(n * EACH, 0u8);
        if !unpress(sheet.bytes(first + 1 + t), &mut raw) { continue; }
        for i in 0..n {
            let key = (0..6).fold(0u64, |key, k| key << 8 | raw[k * n + i] as u64);
            if key < lo { continue; }
            if key > hi { return; }
            put(key, read(Grain::Ratio, (raw[6 * n + i] as u32) << 8 | raw[7 * n + i] as u32));
        }
    }
}

pub(crate) fn one(sheet: Sheet, column: usize, key: u64) -> f32 {
    let mut found = f32::NAN;
    each(sheet, column, key, key, |_, v| found = v);
    found
}
