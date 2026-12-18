//! The paths goods took (docs/rules/traffic.md, "Routes"; docs/designs/map-views.md, piece 7).
//!
//! Each year `traffic::year` walks the towns' trees once more, each district's goods to its
//! market and the trade between towns from the seller to the buyer, and lays the weight on the
//! links. Here the walk's steps are kept: for each town, every step of its tree that carried
//! anything in the year, from a square to the square before it toward the town, with the
//! squares the step went over (one link for a step to a neighbour; the railway's or the canal's
//! own squares for a stretch by train or by boat, as `traffic::year` follows them). That is
//! enough to lay any flow of the year again on the paths it took: a good's trade between two
//! towns along the seller's tree from the buyer's square, and a district's goods along its
//! town's tree from the square they grew on.
//!
//! **Kept small.** A step a town's tree has kept since an earlier year is not written again: a
//! year's log (`RouteBook::log`) holds only the steps that are new or went another way. A step
//! no longer walked stays in the book, unwalked: nothing is laid on it unless a flow starts
//! below it, and every step a flow of the year goes through was walked that year, so is as the
//! year left it. A whole book (`whole`) is the same bytes for every step kept.
//!
//! **The log's bytes** (`LOG_LAYOUT`): the number of towns with steps, and for each its slot,
//! the number of its steps and the steps in order of their square, each the gap to its square
//! from the one before (the first's from nought) and its code. A code is one byte 0 to 7 for a
//! step to a neighbour (`world::NEIGH8`'s place); 8, the number of squares and each square's
//! move from the one before (0 to 7, or 8 and the square itself), the step's own square left
//! out, for a step over a way of its own from its square to the square before; 9, the number
//! of squares, every square so, and then the square before, where the way does not run from
//! the one to the other (a step that went over no link has a way of no squares). Numbers are
//! LEB128.
//!
//! It only watches, as the traffic does: nothing the simulation does reads it.

use std::collections::BTreeMap;

use crate::world::NEIGH8;

/// The layout of the log's bytes, written into the record's header.
pub const LOG_LAYOUT: u32 = 1;

/// `TrafficState::routes`: every town's tree as the walks have told it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RouteBook {
    /// By town slot: each square's step toward the town, as the last year that walked it left
    /// it (its code, as the log writes it).
    pub trees: Vec<BTreeMap<u32, Vec<u8>>>,
    /// The last year's log: the steps that are new or changed.
    pub log: Vec<u8>,
    /// Years' ends logged so far.
    pub told: u64,
}

/// One step of a town's tree: the square before (toward the town) and the squares it went over,
/// from the step's own square to the one before, both in.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Step {
    pub to: u32,
    pub way: Vec<u32>,
}

impl RouteBook {
    /// Whether the run keeps its routes: from the first year's end the traffic is kept.
    pub fn kept(&self) -> bool {
        self.told > 0
    }

    /// Put the year's steps in the book, by (town, square), and write the year's log of those
    /// that changed.
    pub fn close(&mut self, steps: BTreeMap<(u32, u32), Vec<u8>>) {
        let mut changed: BTreeMap<u32, Vec<(u32, Vec<u8>)>> = BTreeMap::new();
        for ((t, n), code) in steps {
            let t = t as usize;
            if self.trees.len() <= t {
                self.trees.resize(t + 1, BTreeMap::new());
            }
            if self.trees[t].get(&n) != Some(&code) {
                changed.entry(t as u32).or_default().push((n, code.clone()));
                self.trees[t].insert(n, code);
            }
        }
        self.log = encode(&changed);
        self.told += 1;
    }

    /// Every step the book holds, in the log's bytes: for a reader that missed a year.
    pub fn whole(&self) -> Vec<u8> {
        let all: BTreeMap<u32, Vec<(u32, Vec<u8>)>> =
            self.trees.iter().enumerate().filter(|(_, t)| !t.is_empty()).map(|(t, tree)| (t as u32, tree.iter().map(|(&n, c)| (n, c.clone())).collect())).collect();
        encode(&all)
    }
}

fn encode(towns: &BTreeMap<u32, Vec<(u32, Vec<u8>)>>) -> Vec<u8> {
    let mut out = Vec::new();
    put_varint(&mut out, towns.len() as u64);
    for (&t, steps) in towns {
        put_varint(&mut out, t as u64);
        put_varint(&mut out, steps.len() as u64);
        let mut last = 0u32;
        for (n, code) in steps {
            put_varint(&mut out, (n - last) as u64);
            last = *n;
            out.extend_from_slice(code);
        }
    }
    out
}

/// The move from square `a` to square `b` (`NEIGH8`'s place), if they are neighbours.
fn move_of(W: usize, a: usize, b: usize) -> Option<u8> {
    crate::traffic::direction(W, a, b).map(|d| d as u8)
}

/// The square a move from `a` comes to.
fn moved(W: usize, a: usize, d: u8) -> usize {
    let (dy, dx) = NEIGH8[d as usize];
    (a as isize + dy * W as isize + dx) as usize
}

/// The code of the step from square `n` to `p` over the squares `way` (`n` first and, where it
/// reaches it, `p` last; empty for a step over no link).
pub fn code(W: usize, n: usize, p: usize, way: &[usize]) -> Vec<u8> {
    if way.len() == 2 && way[0] == n && way[1] == p {
        if let Some(d) = move_of(W, n, p) {
            return vec![d];
        }
    }
    let ends = way.first() == Some(&n) && way.last() == Some(&p);
    let mut out = vec![if ends { 8 } else { 9 }];
    put_varint(&mut out, way.len() as u64);
    // (a way that ends at the square before begins at the step's own, which is not written)
    for (i, &c) in way.iter().enumerate().skip(ends as usize) {
        match (i > 0).then(|| move_of(W, way[i - 1], c)).flatten() {
            Some(d) => out.push(d),
            None => {
                out.push(8);
                put_varint(&mut out, c as u64);
            }
        }
    }
    if !ends {
        put_varint(&mut out, p as u64);
    }
    out
}

/// Read one step's code at `bytes[*i..]`, of the step from square `n`.
fn read_step(W: usize, n: usize, bytes: &[u8], i: &mut usize) -> Result<Step, String> {
    let Some(&b) = bytes.get(*i) else { return Err("the routes' log ends in the middle of a step".into()) };
    *i += 1;
    if b < 8 {
        return Ok(Step { to: moved(W, n, b) as u32, way: vec![n as u32, moved(W, n, b) as u32] });
    }
    if b > 9 {
        return Err(format!("the routes' log has a step of a kind it does not know ({b})"));
    }
    let len = get_varint(bytes, i)? as usize;
    let mut way: Vec<u32> = Vec::with_capacity(len.min(4096));
    if b == 8 && len > 0 {
        way.push(n as u32);
    }
    for j in way.len()..len {
        let Some(&d) = bytes.get(*i) else { return Err("the routes' log ends in the middle of a way".into()) };
        *i += 1;
        let c = if d < 8 && j > 0 {
            moved(W, way[j - 1] as usize, d)
        } else if d == 8 {
            get_varint(bytes, i)? as usize
        } else {
            return Err(format!("the routes' log has a way that moves as it cannot ({d})"));
        };
        way.push(c as u32);
    }
    let to = if b == 8 { *way.last().ok_or("the routes' log has a way of no squares that names no end")? } else { get_varint(bytes, i)? as u32 };
    Ok(Step { to, way })
}

/// A year's log read: by town slot, each square's step.
pub fn decode_year(W: usize, bytes: &[u8]) -> Result<Vec<(usize, Vec<(u32, Step)>)>, String> {
    let mut i = 0;
    let mut out = Vec::new();
    if bytes.is_empty() {
        return Ok(out);
    }
    let towns = get_varint(bytes, &mut i)?;
    for _ in 0..towns {
        let t = get_varint(bytes, &mut i)? as usize;
        let n_steps = get_varint(bytes, &mut i)?;
        let mut steps = Vec::with_capacity((n_steps as usize).min(1 << 16));
        let mut n = 0u64;
        for _ in 0..n_steps {
            n += get_varint(bytes, &mut i)?;
            steps.push((n as u32, read_step(W, n as usize, bytes, &mut i)?));
        }
        out.push((t, steps));
    }
    if i != bytes.len() {
        return Err(format!("the routes' log has {} bytes left over", bytes.len() - i));
    }
    Ok(out)
}

/// Every town's tree as the years' logs leave it: what a reader lays a year's flows on.
#[derive(Clone, Debug, Default)]
pub struct Trees {
    pub towns: Vec<BTreeMap<u32, Step>>,
}

impl Trees {
    /// Take in a year's log, after the years before it (or alone, where it is the whole book).
    pub fn take(&mut self, W: usize, bytes: &[u8], whole: bool) -> Result<(), String> {
        if whole {
            self.towns.clear();
        }
        for (t, steps) in decode_year(W, bytes)? {
            if self.towns.len() <= t {
                self.towns.resize(t + 1, BTreeMap::new());
            }
            self.towns[t].extend(steps);
        }
        Ok(())
    }

    /// The path in town `t`'s tree from square `from` to the town's square `root`: each step's
    /// squares from `from` on, in turn, `each(a, b)` for every pair of squares the step went
    /// between (neighbours or not; `traffic::link` finds the link of neighbours). Returns
    /// whether it reached the town: a square the tree does not hold stops it.
    pub fn walk(&self, t: usize, from: usize, root: usize, mut each: impl FnMut(usize, usize)) -> bool {
        let Some(tree) = self.towns.get(t) else { return false };
        let mut n = from as u32;
        let mut count = 0;
        while n as usize != root {
            let Some(s) = tree.get(&n) else { return false };
            for w in s.way.windows(2) {
                each(w[0] as usize, w[1] as usize);
            }
            n = s.to;
            count += 1;
            if count > 100_000 {
                return false;
            }
        }
        true
    }
}

pub(crate) fn put_varint(out: &mut Vec<u8>, mut v: u64) {
    while v >= 0x80 {
        out.push((v as u8) | 0x80);
        v >>= 7;
    }
    out.push(v as u8);
}

pub(crate) fn get_varint(bytes: &[u8], i: &mut usize) -> Result<u64, String> {
    let mut v = 0u64;
    for shift in (0..64).step_by(7) {
        let Some(&b) = bytes.get(*i) else { return Err("the routes' log ends in the middle of a number".into()) };
        *i += 1;
        v |= ((b & 0x7f) as u64) << shift;
        if b < 0x80 {
            return Ok(v);
        }
    }
    Err("the routes' log has a number too long to be one".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_year_read_back_is_the_steps_written_and_only_changes_are_logged() {
        let W = 10;
        // a step to a neighbour, a stretch by train over three squares, a step over no link,
        // and a way that does not reach its end
        let mut steps = BTreeMap::new();
        steps.insert((0u32, 11u32), code(W, 11, 12, &[11, 12]));
        steps.insert((0, 45), code(W, 45, 12, &[45, 34, 23, 12]));
        steps.insert((2, 7), code(W, 7, 90, &[]));
        steps.insert((2, 8), code(W, 8, 60, &[8, 18, 55]));
        let mut book = RouteBook::default();
        book.close(steps.clone());
        let mut trees = Trees::default();
        trees.take(W, &book.log, false).unwrap();
        assert_eq!(trees.towns[0][&11], Step { to: 12, way: vec![11, 12] });
        assert_eq!(trees.towns[0][&45], Step { to: 12, way: vec![45, 34, 23, 12] });
        assert_eq!(trees.towns[2][&7], Step { to: 90, way: vec![] });
        assert_eq!(trees.towns[2][&8], Step { to: 60, way: vec![8, 18, 55] });
        // the same steps again log nothing; one changed logs one
        book.close(steps.clone());
        assert_eq!(decode_year(W, &book.log).unwrap().len(), 0);
        steps.insert((0, 11), code(W, 11, 21, &[11, 21]));
        book.close(steps);
        let year = decode_year(W, &book.log).unwrap();
        assert_eq!(year.len(), 1);
        assert_eq!(year[0].1.len(), 1);
        trees.take(W, &book.log, false).unwrap();
        // the walk from 45 goes 45 > 34 > 23 > 12, and stops at the town's square 12
        let mut pairs = Vec::new();
        assert!(trees.walk(0, 45, 12, |a, b| pairs.push((a, b))));
        assert_eq!(pairs, vec![(45, 34), (34, 23), (23, 12)]);
        // the whole book is the same trees
        let mut again = Trees::default();
        again.take(W, &book.whole(), true).unwrap();
        assert_eq!(again.towns, trees.towns);
    }
}
