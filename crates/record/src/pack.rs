//! A page in bytes, and one figure or one tile out of it again.
//!
//! ```text
//! columns       how many (every number is four bytes, the lowest first)
//! each column   rows, columns, its first tile
//! tiles         how many
//! each tile     where it ends
//! the tiles
//! ```
//!
//! A tile holds the difference between each of its codes and the one in the same place of
//! the page this one is based on, the first bytes of all of them together, then the second
//! bytes, pressed. A tile in which nothing differs has no bytes at all: that is how land
//! that stays as it is, wares nobody trades and groups long gone cost nothing.

use crate::codes::{apart, read, together, wide, write};
use crate::place::{self, LEVELS, Level};
use crate::{Grain, Measure, MeasureId, Over};
use lz4_flex::block::{compress, decompress_into};

const HEAD: usize = 12;

/// How a column is cut and written. Follows from the measure and never from a page.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Kind { pub grain: Grain, pub wide: usize, pub high: usize, pub broad: usize }

pub(crate) fn kind(measure: &Measure, level: Level) -> Kind {
    // Means and sums want more room than shares and kinds do, and there are few of them.
    let grain = match level {
        Level::Place => measure.grain,
        Level::Town if measure.grain == Grain::Fine => Grain::Fine,
        Level::Town => Grain::Ratio,
        Level::Whole => Grain::Fine,
    };
    let (high, broad) = place::tile(measure.over, level);
    Kind { grain, wide: wide(grain), high, broad }
}

/// A column before it becomes part of a page.
#[derive(Clone, Debug, Default)]
pub(crate) struct Packed { pub rows: u32, pub cols: u32, pub ends: Vec<u32>, pub bytes: Vec<u8> }

impl Packed {
    pub fn push(&mut self, tile: &[u8]) {
        self.bytes.extend_from_slice(tile);
        self.ends.push(self.bytes.len() as u32);
    }
}

/// The corner and the size of one tile.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Tile { pub down: usize, pub across: usize, pub row: usize, pub col: usize, pub high: usize, pub broad: usize }

/// The tiles of a column, row by row.
pub(crate) fn tiles(rows: usize, cols: usize, kind: Kind) -> impl Iterator<Item = Tile> {
    (0..rows.div_ceil(kind.high)).flat_map(move |down| {
        (0..cols.div_ceil(kind.broad)).map(move |across| {
            let (row, col) = (down * kind.high, across * kind.broad);
            Tile { down, across, row, col, high: kind.high.min(rows - row), broad: kind.broad.min(cols - col) }
        })
    })
}

/// Packs a column. `fill` writes the figures of a tile, row by row, into a list that says
/// "nothing" everywhere.
pub(crate) fn pack(rows: usize, cols: usize, kind: Kind, base: Option<(Sheet, usize)>, mut fill: impl FnMut(Tile, &mut [f32])) -> Packed {
    let mut out = Packed { rows: rows as u32, cols: cols as u32, ..Packed::default() };
    let (mut figures, mut raw, mut codes) = (Vec::new(), Vec::new(), Vec::new());
    for t in tiles(rows, cols, kind) {
        let n = t.high * t.broad;
        figures.clear();
        figures.resize(n, f32::NAN);
        fill(t, &mut figures);
        codes.clear();
        codes.resize(n, 0u32);
        if let Some((sheet, column)) = base { sheet.lay(column, kind, None, t, &mut codes); }
        raw.clear();
        raw.resize(n * kind.wide, 0u8);
        let mut any = false;
        for (i, (v, from)) in figures.iter().zip(&codes).enumerate() {
            let d = apart(write(kind.grain, *v), *from, kind.wide);
            if d == 0 { continue; }
            any = true;
            for k in 0..kind.wide { raw[k * n + i] = (d >> (8 * k)) as u8; }
        }
        if any { out.push(&press(&raw)); } else { out.push(&[]); }
    }
    out
}

/// Pressed, or as it is where that is no longer. Whoever unpacks it knows how long it was.
pub(crate) fn press(raw: &[u8]) -> Vec<u8> {
    let small = compress(raw);
    if small.len() < raw.len() { small } else { raw.to_vec() }
}

/// Unpacks into `raw`, which must have the length of what was packed. False if it cannot
/// be read.
pub(crate) fn unpress(tile: &[u8], raw: &mut [u8]) -> bool {
    if tile.len() == raw.len() {
        raw.copy_from_slice(tile);
        return true;
    }
    decompress_into(tile, raw).is_ok_and(|n| n == raw.len())
}

/// All columns of a page, in their order, as one.
pub(crate) fn bind(columns: &[Packed]) -> Vec<u8> {
    let tiles: usize = columns.iter().map(|c| c.ends.len()).sum();
    let bytes: usize = columns.iter().map(|c| c.bytes.len()).sum();
    let mut out = Vec::with_capacity(8 + columns.len() * HEAD + tiles * 4 + bytes);
    let put = |n: usize, out: &mut Vec<u8>| out.extend_from_slice(&(n as u32).to_le_bytes());
    put(columns.len(), &mut out);
    let mut first = 0;
    for c in columns {
        put(c.rows as usize, &mut out);
        put(c.cols as usize, &mut out);
        put(first, &mut out);
        first += c.ends.len();
    }
    put(tiles, &mut out);
    let mut before = 0;
    for c in columns {
        for end in &c.ends { put(before + *end as usize, &mut out); }
        before += c.bytes.len();
    }
    for c in columns { out.extend_from_slice(&c.bytes); }
    out
}

/// A page to read from. Whatever is not there reads as nothing.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Sheet<'a>(pub &'a [u8]);

impl<'a> Sheet<'a> {
    fn number(self, at: usize) -> usize {
        self.0.get(at..at + 4).map_or(0, |b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize)
    }
    /// Rows, columns and the first tile of a column.
    pub fn head(self, column: usize) -> (usize, usize, usize) {
        if column >= self.number(0) { return (0, 0, 0); }
        let at = 4 + column * HEAD;
        (self.number(at), self.number(at + 4), self.number(at + 8))
    }
    /// The bytes of a tile, counted through the whole page.
    pub fn bytes(self, tile: usize) -> &'a [u8] {
        let ends = 4 + self.number(0) * HEAD + 4;
        let many = self.number(ends - 4);
        if tile >= many { return &[]; }
        let from = if tile == 0 { 0 } else { self.number(ends + (tile - 1) * 4) };
        let to = self.number(ends + tile * 4);
        let data = ends + many * 4;
        self.0.get(data + from..data + to).unwrap_or(&[])
    }
    /// The tile a cell lies in: its number in the page, and the cell's place in it.
    fn seek(self, column: usize, kind: Kind, row: usize, col: usize) -> Option<(usize, usize, usize)> {
        let (rows, cols, first) = self.head(column);
        if row >= rows || col >= cols { return None; }
        let (down, across) = (row / kind.high, col / kind.broad);
        let broad = kind.broad.min(cols - across * kind.broad);
        let high = kind.high.min(rows - down * kind.high);
        let tile = first + down * cols.div_ceil(kind.broad) + across;
        Some((tile, (row - down * kind.high) * broad + (col - across * kind.broad), high * broad))
    }
    /// How far one figure lies from the same one in the page below. None where the page has
    /// no such place at all.
    pub fn one(self, column: usize, kind: Kind, row: usize, col: usize, raw: &mut Vec<u8>) -> Option<u32> {
        let (tile, i, n) = self.seek(column, kind, row, col)?;
        let bytes = self.bytes(tile);
        if bytes.is_empty() { return Some(0); }
        raw.clear();
        raw.resize(n * kind.wide, 0);
        if !unpress(bytes, raw) { return Some(0); }
        Some((0..kind.wide).fold(0, |d, k| d | (raw[k * n + i] as u32) << (8 * k)))
    }
    /// Lays the codes of a tile into `codes`, which has the size of `t`. This page may have
    /// had fewer rows and columns then; what it does not reach is left as it is. `base` is
    /// the page below this one.
    pub fn lay(self, column: usize, kind: Kind, base: Option<Sheet>, t: Tile, codes: &mut [u32]) {
        if let Some(base) = base { base.lay(column, kind, None, t, codes); }
        let (rows, cols, first) = self.head(column);
        if t.row >= rows || t.col >= cols { return; }
        let (high, broad) = (kind.high.min(rows - t.row), kind.broad.min(cols - t.col));
        let bytes = self.bytes(first + t.down * cols.div_ceil(kind.broad) + t.across);
        if bytes.is_empty() { return; }
        let n = high * broad;
        let mut raw = vec![0u8; n * kind.wide];
        if !unpress(bytes, &mut raw) { return; }
        for r in 0..high.min(t.high) {
            for c in 0..broad.min(t.broad) {
                let i = r * broad + c;
                let d = (0..kind.wide).fold(0, |d, k| d | (raw[k * n + i] as u32) << (8 * k));
                let to = &mut codes[r * t.broad + c];
                *to = together(d, *to, kind.wide);
            }
        }
    }
    /// The figures of a tile.
    pub fn figures(self, column: usize, kind: Kind, base: Option<Sheet>, t: Tile) -> Vec<f32> {
        let mut codes = vec![0; t.high * t.broad];
        self.lay(column, kind, base, t, &mut codes);
        codes.into_iter().map(|c| read(kind.grain, c)).collect()
    }
}

/// Every column of a page: its number, whose it is and how it is written. Pairs of towns
/// stand in the column of their places, in a way of their own.
pub(crate) fn columns() -> impl Iterator<Item = (usize, MeasureId, &'static Measure, Level)> {
    crate::measures().iter().enumerate().flat_map(|(i, m)| {
        let id = MeasureId(i as u16);
        LEVELS.into_iter().map(move |level| (place::column(id, level), id, m, level))
    })
}

/// Is this measure kept, and not worked out from two others?
pub(crate) fn is_kept(m: &Measure) -> bool { m.two.is_none() }
pub(crate) fn is_pairs(m: &Measure, level: Level) -> bool { m.over == Over::Pairs && level == Level::Place }
