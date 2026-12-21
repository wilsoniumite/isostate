//! A game written down as it stands, and read back as the same game
//! (docs/designs/saves.md).
//!
//! Every part of a run is kept: the state and everything under it, the random
//! streams, the books, the record, the news, the series, where the run stands,
//! its parameters and the content it was begun with. Nothing is worked out
//! again on opening (the paths between towns, made again from the same ground,
//! come out different), so a game opened goes on as the game that was never
//! closed, to the last digit.
//!
//! **Keeping a part.** [`Keep`] writes a value to bytes and reads it back:
//! every number as its bits, little-endian, every list with its length before
//! it, every ordered map in its order. A struct is kept field by field with
//! [`keep!`], whose reader is a struct literal: a field added to a struct and
//! not kept does not compile. A map without an order of its own (a `HashMap`)
//! is written in the order of its keys.
//!
//! **The file.** A save file is, in order:
//!
//! - `ISOSAVE\n` and the layout's number (`LAYOUT`, four bytes);
//! - the head ([`Head`]): one line of JSON, which a person can read and the
//!   Load page lists from without reading the rest;
//! - the picture: a small PNG the viewer takes of its window, or none;
//! - the index of the blocks: for each its length as it stands, its length
//!   packed, and two checks of what it holds (a CRC-32 and a 64-bit FNV);
//! - the blocks, each packed by deflate.
//!
//! The game's bytes are cut into blocks where their content says (a rolling
//! hash, as rsync and restic cut theirs), so that a part that has not changed
//! since the last save is cut into the same blocks wherever it now sits. A
//! closed year never changes: its blocks were packed once and are copied from
//! the last save as they are ([`Packed`]). Only what changed is packed anew,
//! on every processor at once. A file is written beside its name and renamed
//! into place, so there is always a whole one.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::io::{Read, Seek, Write};
use std::path::Path;
use std::sync::{mpsc, Arc, Mutex};

use serde::{Deserialize, Serialize};

/// The first bytes of every save file.
pub const MAGIC: &[u8; 8] = b"ISOSAVE\n";

/// The layout of the file and of what is kept in it. A change to what a
/// struct keeps changes the bytes; a file of another layout is not opened.
/// (Layout 10 followed the save as a list of edits, whose last layout was 9;
/// 11 keeps the debts between purses and which goods have a price; 12 a
/// works' steps for its method, and the shops a counted works stands for; 13
/// every ground the region holds in place of coal and ore, goods.md, piece 4; 14
/// the record without its own copy of each town's prices, `town_price`, which
/// the books hold: map-views.md, piece 5; 15 the paths the goods took,
/// `RouteBook` and the record's `route_log`, piece 7; 16 the movers between towns
/// and the settlers by sea, `moves`, and the squares' owners, `owner_log`, piece 8;
/// 17 the households by group and one rule for every need, the kitchens' `Reading`,
/// `StapleMarket` and `ShortMeal` and the content's `weights`: incomes.md, pieces 1 and 2;
/// 18 the reckoning, `State::reckoning`: docs/rules/reckoning.md;
/// 19 without the great owners of works and land, their records, books and
/// random stream, and the hired managers of their works: incomes.md, piece 1;
/// 20 a crossing read on its road's course, `crossings::Link::wet`, and the
/// canals' points and courses, `CanalState::points` and `courses`: rules/canals.md;
/// 21 where a line buys each material, `Project::buy`: rules/railways.md;
/// 22 the content's `tech_uses`, the goods each idea is found while in use: designs/schedule.md;
/// 23 the gaps' spells and their speed, `Reckoning::open`, `closed` and `speed`,
/// and without the year's room, `works_added` and `ByMonth::room`: reckoning.md, piece 2;
/// 24 the year's room again, `works_added` and `ByMonth::room`, until W3;
/// 25 a field for each crop and the fish the water holds, `World::crops`, `World::fish`
/// and `fish_stock`: goods.md, piece 5;
/// 26 what the land's living things read besides (Lexi's `contrib/lexperimental`): the
/// planet's history and each cell's node of it, the planet's rock and what the waters do,
/// `Landform::history`, `node`, `lith` and `waters`: docs/rules/land.md, "What the living
/// things read";
/// 27 the rate on rent and the parish's relief, `PurseState::tax`, `rent_rate`, `relief`
/// and `rent_town`, their sums in `Month`, `YearSums` and `PurseYear`, the ages' deaths of a dearth, the books' `tax_rent`
/// and `relief`, the kitchens' `Reading::hands_short`, and coverage's two sums, `YearSums::floors` and
/// `living`: docs/rules/state.md, relief.md and gauges.md;
/// 28 the books' two large tables kept sparse, `accounts::Sparse` (docs/designs/memory.md, "The books").)
pub const LAYOUT: u32 = 28;

/// The layout before this one, and its fingerprint: a save of it is opened
/// too, read into this layout's form where the two differ (`Reader::layout`).
/// The only difference is the books' history (`accounts::Hist`), whose two
/// large tables that layout kept laid out whole.
pub const LAYOUT_BEFORE: u32 = 27;
pub const SHAPE_BEFORE: u64 = 0xcef8_b900_4412_ac81;

/// The first layout to keep the books' large tables sparse (`accounts::Sparse`).
pub const SPARSE_BOOKS: u32 = 28;

/// The fingerprint of what a game is kept as in this layout (`fingerprint`
/// of `save::Game`). A test holds the two together: a change to what a
/// struct keeps changes the fingerprint, and then `LAYOUT` is changed too and
/// this set to the new fingerprint. (A fingerprint changed by nothing kept,
/// as a type moved to another module of the same name, or a new compiler's
/// way of naming a type, is set here without changing `LAYOUT`.) A save's
/// head carries it, and a save whose fingerprint is another is not opened.
pub const SHAPE: u64 = 0x4a06_d305_95ed_6add;

// ---------------------------------------------------------------- writing and reading

/// Where kept bytes go: a buffer that is cut into blocks as it grows.
pub struct Writer<'a> {
    buf: Vec<u8>,
    /// where the cutting has got to in `buf`, and the rolling hash there
    scanned: usize,
    roll: u64,
    /// each block as it is cut, with its number
    out: Box<dyn FnMut(Vec<u8>) + 'a>,
    /// bytes written so far, cut or not
    pub written: u64,
    /// the layout written (`LAYOUT`; `LAYOUT_BEFORE` only for the tests that
    /// hold that a save of the layout before opens, `write_in`)
    pub layout: u32,
}

/// The least, usual and greatest length of a block (bytes as they stand).
const BLOCK_MIN: usize = 256 << 10;
const BLOCK_MASK: u64 = (1 << 20) - 1;
const BLOCK_MAX: usize = 4 << 20;
/// How much is gathered before it is cut.
const SPILL: usize = 8 << 20;

/// The rolling hash's table: 256 numbers drawn by SplitMix64 from a fixed seed.
const GEAR: [u64; 256] = {
    let mut t = [0u64; 256];
    let mut x: u64 = 0x1505_2050_1750_1900;
    let mut i = 0;
    while i < 256 {
        x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = x;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        t[i] = z ^ (z >> 31);
        i += 1;
    }
    t
};

impl<'a> Writer<'a> {
    /// A writer that hands every block it cuts to `out`, in order.
    pub fn new(out: impl FnMut(Vec<u8>) + 'a) -> Writer<'a> {
        Writer { buf: Vec::with_capacity(SPILL + BLOCK_MAX), scanned: 0, roll: 0, out: Box::new(out), written: 0, layout: LAYOUT }
    }

    pub fn bytes(&mut self, b: &[u8]) {
        self.buf.extend_from_slice(b);
        self.written += b.len() as u64;
    }

    /// Cut what has gathered, if enough has. Called between parts.
    #[inline]
    pub fn spill(&mut self) {
        if self.buf.len() >= SPILL {
            self.cut(false);
        }
    }

    /// Cut blocks out of the buffer where the rolling hash says (or at the
    /// greatest length), and hand them on; at the end, the rest too.
    fn cut(&mut self, end: bool) {
        let mut start = 0;
        let mut i = self.scanned;
        let mut h = self.roll;
        let n = self.buf.len();
        while i < n {
            h = (h << 1).wrapping_add(GEAR[self.buf[i] as usize]);
            i += 1;
            let len = i - start;
            if (len >= BLOCK_MIN && h & BLOCK_MASK == 0) || len >= BLOCK_MAX {
                (self.out)(self.buf[start..i].to_vec());
                start = i;
                h = 0;
            }
        }
        if end && start < n {
            (self.out)(self.buf[start..n].to_vec());
            start = n;
        }
        self.buf.drain(..start);
        self.scanned = self.buf.len();
        self.roll = h;
    }

    /// Cut the last block.
    pub fn finish(mut self) -> u64 {
        self.cut(true);
        self.written
    }
}

/// Where kept bytes are read from: the blocks, one after another, as they
/// are unpacked.
pub struct Reader<'a> {
    cur: Vec<u8>,
    pos: usize,
    /// the next block, if there is one
    next: Box<dyn FnMut() -> Option<Result<Vec<u8>, String>> + 'a>,
    /// bytes not yet read, in this block and those to come
    left: u64,
    /// the layout the bytes were written in (`LAYOUT`, or `LAYOUT_BEFORE`
    /// for a save of the layout before, which a part kept otherwise now reads
    /// in its old form)
    pub layout: u32,
}

impl<'a> Reader<'a> {
    /// A reader of `total` bytes that come in blocks from `next`.
    pub fn new(total: u64, next: impl FnMut() -> Option<Result<Vec<u8>, String>> + 'a) -> Reader<'a> {
        Reader { cur: Vec::new(), pos: 0, next: Box::new(next), left: total, layout: LAYOUT }
    }

    /// A reader of bytes in hand.
    pub fn of(bytes: &'a [u8]) -> Reader<'a> {
        let mut once = Some(bytes.to_vec());
        Reader::new(bytes.len() as u64, move || once.take().map(Ok))
    }

    /// Bytes left in the block in hand; the next block is taken if none are.
    fn avail(&mut self) -> Result<usize, String> {
        while self.pos == self.cur.len() {
            match (self.next)() {
                Some(block) => {
                    self.cur = block?;
                    self.pos = 0;
                }
                None => return Err("the file ends before the game does".to_string()),
            }
        }
        Ok(self.cur.len() - self.pos)
    }

    /// Fill `out` from the blocks.
    pub fn fill(&mut self, out: &mut [u8]) -> Result<(), String> {
        let mut done = 0;
        while done < out.len() {
            let k = self.avail()?.min(out.len() - done);
            out[done..done + k].copy_from_slice(&self.cur[self.pos..self.pos + k]);
            self.pos += k;
            done += k;
        }
        self.left = self.left.saturating_sub(out.len() as u64);
        Ok(())
    }

    /// A length, refused where the file has not that many bytes left for it
    /// (each element at least `each` bytes): a damaged file asks for no more
    /// memory than it could fill.
    pub fn len(&mut self, each: usize) -> Result<usize, String> {
        let n = u64::get(self)?;
        if n.saturating_mul(each.max(1) as u64) > self.left {
            return Err(format!("a list of {n} that the file has no room for"));
        }
        Ok(n as usize)
    }

    /// Whether every byte has been read.
    pub fn done(&self) -> bool {
        self.left == 0
    }
}

// ---------------------------------------------------------------- the trait

/// A value written to bytes and read back as itself.
pub trait Keep: Sized {
    fn put(&self, w: &mut Writer);
    fn get(r: &mut Reader) -> Result<Self, String>;

    /// The least bytes one value takes, for `Reader::len`.
    const LEAST: usize = 0;

    /// What a value is kept as, for the layout's fingerprint (`Shape`): a
    /// struct its fields, by name and type, and an enum its kinds. A number,
    /// or a type kept by hand, adds nothing: its parent names its type.
    fn shape(_: &mut Shape) {}

    /// A struct's fields by name, each as its bytes: to find what differs
    /// between two values, and what each part weighs. Empty for anything else.
    fn parts(&self) -> Vec<(&'static str, Vec<u8>)> {
        Vec::new()
    }

    /// A run of values; numbers override it to go faster.
    fn put_many(xs: &[Self], w: &mut Writer) {
        for x in xs {
            x.put(w);
        }
    }

    fn get_many(r: &mut Reader, n: usize) -> Result<Vec<Self>, String> {
        let mut v = Vec::with_capacity(n);
        for _ in 0..n {
            v.push(Self::get(r)?);
        }
        Ok(v)
    }
}

macro_rules! keep_number {
    ($($t:ty),*) => {$(
        impl Keep for $t {
            const LEAST: usize = std::mem::size_of::<$t>();
            #[inline]
            fn put(&self, w: &mut Writer) {
                w.bytes(&self.to_le_bytes());
            }
            #[inline]
            fn get(r: &mut Reader) -> Result<Self, String> {
                let mut b = [0u8; std::mem::size_of::<$t>()];
                r.fill(&mut b)?;
                Ok(<$t>::from_le_bytes(b))
            }
            fn put_many(xs: &[Self], w: &mut Writer) {
                const S: usize = std::mem::size_of::<$t>();
                for piece in xs.chunks(1 << 16) {
                    w.buf.reserve(piece.len() * S);
                    for x in piece {
                        w.buf.extend_from_slice(&x.to_le_bytes());
                    }
                    w.written += (piece.len() * S) as u64;
                    w.spill();
                }
            }
            fn get_many(r: &mut Reader, n: usize) -> Result<Vec<Self>, String> {
                const S: usize = std::mem::size_of::<$t>();
                let mut v = Vec::with_capacity(n);
                while v.len() < n {
                    let k = (r.avail()? / S).min(n - v.len());
                    if k == 0 {
                        // a number cut across two blocks
                        v.push(Self::get(r)?);
                        continue;
                    }
                    let bytes = &r.cur[r.pos..r.pos + k * S];
                    v.extend(bytes.chunks_exact(S).map(|c| <$t>::from_le_bytes(c.try_into().unwrap())));
                    r.pos += k * S;
                    r.left = r.left.saturating_sub((k * S) as u64);
                }
                Ok(v)
            }
        }
    )*};
}
keep_number!(f64, f32, i64, i32, i16, i8, u128, u64, u32, u16, u8);

impl Keep for usize {
    const LEAST: usize = 8;
    fn put(&self, w: &mut Writer) {
        (*self as u64).put(w);
    }
    fn get(r: &mut Reader) -> Result<Self, String> {
        usize::try_from(u64::get(r)?).map_err(|_| "a number too large for this machine".to_string())
    }
    fn put_many(xs: &[Self], w: &mut Writer) {
        for piece in xs.chunks(1 << 16) {
            let wide: Vec<u64> = piece.iter().map(|&x| x as u64).collect();
            u64::put_many(&wide, w);
        }
    }
    fn get_many(r: &mut Reader, n: usize) -> Result<Vec<Self>, String> {
        u64::get_many(r, n)?.into_iter().map(|x| usize::try_from(x).map_err(|_| "a number too large for this machine".to_string())).collect()
    }
}

impl Keep for isize {
    const LEAST: usize = 8;
    fn put(&self, w: &mut Writer) {
        (*self as i64).put(w);
    }
    fn get(r: &mut Reader) -> Result<Self, String> {
        isize::try_from(i64::get(r)?).map_err(|_| "a number too large for this machine".to_string())
    }
}

impl Keep for bool {
    const LEAST: usize = 1;
    fn put(&self, w: &mut Writer) {
        w.bytes(&[*self as u8]);
    }
    fn get(r: &mut Reader) -> Result<Self, String> {
        match u8::get(r)? {
            0 => Ok(false),
            1 => Ok(true),
            b => Err(format!("a yes or no that is {b}")),
        }
    }
    fn put_many(xs: &[Self], w: &mut Writer) {
        let b: Vec<u8> = xs.iter().map(|&x| x as u8).collect();
        u8::put_many(&b, w);
    }
    fn get_many(r: &mut Reader, n: usize) -> Result<Vec<Self>, String> {
        u8::get_many(r, n)?.into_iter().map(|b| if b <= 1 { Ok(b == 1) } else { Err(format!("a yes or no that is {b}")) }).collect()
    }
}

impl Keep for char {
    const LEAST: usize = 4;
    fn put(&self, w: &mut Writer) {
        (*self as u32).put(w);
    }
    fn get(r: &mut Reader) -> Result<Self, String> {
        char::from_u32(u32::get(r)?).ok_or_else(|| "a letter that is none".to_string())
    }
}

impl Keep for () {
    fn put(&self, _: &mut Writer) {}
    fn get(_: &mut Reader) -> Result<Self, String> {
        Ok(())
    }
}

impl Keep for String {
    const LEAST: usize = 8;
    fn put(&self, w: &mut Writer) {
        self.len().put(w);
        w.bytes(self.as_bytes());
    }
    fn get(r: &mut Reader) -> Result<Self, String> {
        let n = r.len(1)?;
        let mut b = vec![0u8; n];
        r.fill(&mut b)?;
        String::from_utf8(b).map_err(|_| "words that are not UTF-8".to_string())
    }
}

impl<T: Keep> Keep for Vec<T> {
    fn shape(s: &mut Shape) {
        T::shape(s);
    }
    const LEAST: usize = 8;
    fn put(&self, w: &mut Writer) {
        self.len().put(w);
        T::put_many(self, w);
        w.spill();
    }
    fn get(r: &mut Reader) -> Result<Self, String> {
        let n = r.len(T::LEAST)?;
        T::get_many(r, n)
    }
}

impl<T: Keep> Keep for Box<[T]> {
    fn shape(s: &mut Shape) {
        T::shape(s);
    }
    const LEAST: usize = 8;
    fn put(&self, w: &mut Writer) {
        self.len().put(w);
        T::put_many(self, w);
    }
    fn get(r: &mut Reader) -> Result<Self, String> {
        Ok(Vec::<T>::get(r)?.into_boxed_slice())
    }
}

impl<T: Keep> Keep for Box<T> {
    fn shape(s: &mut Shape) {
        T::shape(s);
    }
    const LEAST: usize = T::LEAST;
    fn put(&self, w: &mut Writer) {
        (**self).put(w);
    }
    fn get(r: &mut Reader) -> Result<Self, String> {
        Ok(Box::new(T::get(r)?))
    }
}

/// Kept as the value it points to. Two `Arc`s of one value come back as two
/// values: where sharing matters (the books' history) one `Arc` is kept.
impl<T: Keep> Keep for Arc<T> {
    fn shape(s: &mut Shape) {
        T::shape(s);
    }
    const LEAST: usize = T::LEAST;
    fn put(&self, w: &mut Writer) {
        (**self).put(w);
    }
    fn get(r: &mut Reader) -> Result<Self, String> {
        Ok(Arc::new(T::get(r)?))
    }
}

impl<T: Keep> Keep for Option<T> {
    fn shape(s: &mut Shape) {
        T::shape(s);
    }
    const LEAST: usize = 1;
    fn put(&self, w: &mut Writer) {
        match self {
            None => w.bytes(&[0]),
            Some(x) => {
                w.bytes(&[1]);
                x.put(w);
            }
        }
    }
    fn get(r: &mut Reader) -> Result<Self, String> {
        match u8::get(r)? {
            0 => Ok(None),
            1 => Ok(Some(T::get(r)?)),
            b => Err(format!("a maybe that is {b}")),
        }
    }
}

impl<T: Keep, E: Keep> Keep for Result<T, E> {
    fn shape(s: &mut Shape) {
        T::shape(s);
        E::shape(s);
    }
    const LEAST: usize = 1;
    fn put(&self, w: &mut Writer) {
        match self {
            Ok(x) => {
                w.bytes(&[0]);
                x.put(w);
            }
            Err(e) => {
                w.bytes(&[1]);
                e.put(w);
            }
        }
    }
    fn get(r: &mut Reader) -> Result<Self, String> {
        match u8::get(r)? {
            0 => Ok(Ok(T::get(r)?)),
            1 => Ok(Err(E::get(r)?)),
            b => Err(format!("an outcome that is {b}")),
        }
    }
}

impl<T: Keep, const K: usize> Keep for [T; K] {
    fn shape(s: &mut Shape) {
        T::shape(s);
    }
    const LEAST: usize = T::LEAST * K;
    fn put(&self, w: &mut Writer) {
        T::put_many(self, w);
    }
    fn get(r: &mut Reader) -> Result<Self, String> {
        let v = T::get_many(r, K)?;
        v.try_into().map_err(|_| "an array of the wrong length".to_string())
    }
}

macro_rules! keep_tuple {
    ($($n:tt $t:ident),*) => {
        impl<$($t: Keep),*> Keep for ($($t,)*) {
            const LEAST: usize = 0 $(+ $t::LEAST)*;
            fn shape(s: &mut Shape) {
                $( $t::shape(s); )*
            }
            fn put(&self, w: &mut Writer) {
                $( self.$n.put(w); )*
            }
            fn get(r: &mut Reader) -> Result<Self, String> {
                Ok(($( $t::get(r)?, )*))
            }
        }
    };
}
keep_tuple!(0 A, 1 B);
keep_tuple!(0 A, 1 B, 2 C);
keep_tuple!(0 A, 1 B, 2 C, 3 D);
keep_tuple!(0 A, 1 B, 2 C, 3 D, 4 E);
keep_tuple!(0 A, 1 B, 2 C, 3 D, 4 E, 5 F);

impl<K: Keep + Ord, V: Keep> Keep for BTreeMap<K, V> {
    fn shape(s: &mut Shape) {
        K::shape(s);
        V::shape(s);
    }
    const LEAST: usize = 8;
    fn put(&self, w: &mut Writer) {
        self.len().put(w);
        for (k, v) in self {
            k.put(w);
            v.put(w);
        }
        w.spill();
    }
    fn get(r: &mut Reader) -> Result<Self, String> {
        let n = r.len(K::LEAST + V::LEAST)?;
        let mut m = BTreeMap::new();
        for _ in 0..n {
            let k = K::get(r)?;
            m.insert(k, V::get(r)?);
        }
        Ok(m)
    }
}

impl<K: Keep + Ord> Keep for BTreeSet<K> {
    fn shape(s: &mut Shape) {
        K::shape(s);
    }
    const LEAST: usize = 8;
    fn put(&self, w: &mut Writer) {
        self.len().put(w);
        for k in self {
            k.put(w);
        }
    }
    fn get(r: &mut Reader) -> Result<Self, String> {
        let n = r.len(K::LEAST)?;
        let mut m = BTreeSet::new();
        for _ in 0..n {
            m.insert(K::get(r)?);
        }
        Ok(m)
    }
}

/// A map with no order of its own, written in the order of its keys, so that
/// the same map is the same bytes.
impl<K: Keep + Ord + std::hash::Hash + Eq, V: Keep, S: std::hash::BuildHasher + Default> Keep for HashMap<K, V, S> {
    fn shape(s: &mut Shape) {
        K::shape(s);
        V::shape(s);
    }
    const LEAST: usize = 8;
    fn put(&self, w: &mut Writer) {
        let mut pairs: Vec<(&K, &V)> = self.iter().collect();
        pairs.sort_by(|a, b| a.0.cmp(b.0));
        pairs.len().put(w);
        for (k, v) in pairs {
            k.put(w);
            v.put(w);
        }
    }
    fn get(r: &mut Reader) -> Result<Self, String> {
        let n = r.len(K::LEAST + V::LEAST)?;
        let mut m = HashMap::with_capacity_and_hasher(n, S::default());
        for _ in 0..n {
            let k = K::get(r)?;
            m.insert(k, V::get(r)?);
        }
        Ok(m)
    }
}

impl<K: Keep + Ord + std::hash::Hash + Eq, S: std::hash::BuildHasher + Default> Keep for std::collections::HashSet<K, S> {
    fn shape(s: &mut Shape) {
        K::shape(s);
    }
    const LEAST: usize = 8;
    fn put(&self, w: &mut Writer) {
        let mut keys: Vec<&K> = self.iter().collect();
        keys.sort();
        keys.len().put(w);
        for k in keys {
            k.put(w);
        }
    }
    fn get(r: &mut Reader) -> Result<Self, String> {
        let n = r.len(K::LEAST)?;
        let mut m = std::collections::HashSet::with_capacity_and_hasher(n, S::default());
        for _ in 0..n {
            m.insert(K::get(r)?);
        }
        Ok(m)
    }
}

impl<T: Keep> Keep for std::collections::VecDeque<T> {
    fn shape(s: &mut Shape) {
        T::shape(s);
    }
    const LEAST: usize = 8;
    fn put(&self, w: &mut Writer) {
        self.len().put(w);
        for x in self {
            x.put(w);
        }
    }
    fn get(r: &mut Reader) -> Result<Self, String> {
        Ok(Vec::<T>::get(r)?.into())
    }
}

/// A struct kept field by field. The reader is a struct literal, so a field
/// that is not named here does not compile: the list is the whole struct.
/// Called in the struct's own module where its fields are private.
///
/// ```ignore
/// keep!(Mat { rows, cols, data });
/// ```
macro_rules! keep {
    // the fields after `else` are not kept and come back at their default:
    // only a probe's (`wage-trace`)
    ($t:ident { $($f:ident),* $(,)? } else { $($d:ident),* $(,)? }) => {
        impl $crate::state_file::Keep for $t {
            fn put(&self, w: &mut $crate::state_file::Writer) {
                $( $crate::state_file::Keep::put(&self.$f, w); )*
                w.spill();
            }
            fn get(r: &mut $crate::state_file::Reader) -> Result<Self, String> {
                Ok($t { $( $f: $crate::state_file::Keep::get(r).map_err(|e| format!("{}.{}: {e}", stringify!($t), stringify!($f)))?, )* $( $d: Default::default(), )* })
            }
            fn shape(s: &mut $crate::state_file::Shape) {
                if s.new_kind(stringify!($t)) {
                    let fields = vec![ $( (stringify!($f), $crate::state_file::Shape::field(s, |x: &$t| &x.$f)), )* ];
                    s.kind(stringify!($t), &fields);
                }
            }
        }
    };
    ($t:ident { $($f:ident),* $(,)? }) => {
        impl $crate::state_file::Keep for $t {
            fn put(&self, w: &mut $crate::state_file::Writer) {
                $( $crate::state_file::Keep::put(&self.$f, w); )*
                w.spill();
            }
            fn get(r: &mut $crate::state_file::Reader) -> Result<Self, String> {
                Ok($t { $( $f: $crate::state_file::Keep::get(r).map_err(|e| format!("{}.{}: {e}", stringify!($t), stringify!($f)))?, )* })
            }
            fn shape(s: &mut $crate::state_file::Shape) {
                if s.new_kind(stringify!($t)) {
                    let fields = vec![ $( (stringify!($f), $crate::state_file::Shape::field(s, |x: &$t| &x.$f)), )* ];
                    s.kind(stringify!($t), &fields);
                }
            }
            fn parts(&self) -> Vec<(&'static str, Vec<u8>)> {
                vec![ $( (stringify!($f), $crate::state_file::bytes_of(&self.$f)), )* ]
            }
        }
    };
}
pub(crate) use keep;

/// An enum or small value kept as the JSON it already writes and reads (a
/// rule's switch, a kind of thing): for values whose numbers are all finite.
macro_rules! keep_json {
    ($($t:ty),* $(,)?) => {$(
        impl $crate::state_file::Keep for $t {
            fn put(&self, w: &mut $crate::state_file::Writer) {
                let text = serde_json::to_string(self).expect("a value with a JSON form");
                $crate::state_file::Keep::put(&text, w);
            }
            fn get(r: &mut $crate::state_file::Reader) -> Result<Self, String> {
                let text: String = $crate::state_file::Keep::get(r)?;
                serde_json::from_str(&text).map_err(|e| format!("{}: {e}", stringify!($t)))
            }
            fn shape(s: &mut $crate::state_file::Shape) {
                if s.new_kind(stringify!($t)) {
                    s.kind(stringify!($t), &[("as", "JSON".to_string())]);
                }
            }
        }
    )*};
}
#[allow(unused_imports)]
pub(crate) use keep_json;

/// A fieldless enum kept as its place in the list given.
macro_rules! keep_enum {
    ($t:ident { $($v:ident),* $(,)? }) => {
        impl $crate::state_file::Keep for $t {
            const LEAST: usize = 1;
            fn put(&self, w: &mut $crate::state_file::Writer) {
                let all = [$($t::$v),*];
                let k = all.iter().position(|x| x == self).expect("one of the kinds") as u8;
                $crate::state_file::Keep::put(&k, w);
            }
            fn get(r: &mut $crate::state_file::Reader) -> Result<Self, String> {
                let all = [$($t::$v),*];
                let k: u8 = $crate::state_file::Keep::get(r)?;
                all.get(k as usize).copied().ok_or_else(|| format!("{} of kind {k}", stringify!($t)))
            }
            fn shape(s: &mut $crate::state_file::Shape) {
                if s.new_kind(stringify!($t)) {
                    s.kind(stringify!($t), &[ $( (stringify!($v), String::new()), )* ]);
                }
            }
        }
    };
}
pub(crate) use keep_enum;

/// An enum whose kinds may carry values, kept as its kind's place in the list
/// given and then what it carries. Every kind must be named: a kind added and
/// not named here does not compile.
///
/// ```ignore
/// keep_variants!(Post { Child, Learning { path, until }, Manager { group }, Head, Unposted });
/// keep_variants!(Amount { Is(x), Setting(i) });
/// ```
macro_rules! keep_variants {
    ($t:ident { $( $v:ident $( ( $($x:ident),* ) )? $( { $($f:ident),* } )? ),* $(,)? }) => {
        impl $crate::state_file::Keep for $t {
            const LEAST: usize = 1;
            #[allow(unused_assignments)]
            fn put(&self, w: &mut $crate::state_file::Writer) {
                let mut k = 0u8;
                $(
                    #[allow(unused_variables)]
                    if let $t::$v $( ( $($x),* ) )? $( { $($f),* } )? = self {
                        $crate::state_file::Keep::put(&k, w);
                        $( $( $crate::state_file::Keep::put($x, w); )* )?
                        $( $( $crate::state_file::Keep::put($f, w); )* )?
                        return;
                    }
                    k += 1;
                )*
                // every kind is named above: a kind that is not is an error below
                match self { $( $t::$v { .. } => {} ),* }
            }
            #[allow(unused_assignments)]
            fn get(r: &mut $crate::state_file::Reader) -> Result<Self, String> {
                let tag: u8 = $crate::state_file::Keep::get(r)?;
                let mut k = 0u8;
                $(
                    if tag == k {
                        return Ok($t::$v $( ( $( { let _ = stringify!($x); $crate::state_file::Keep::get(r)? } ),* ) )? $( { $( $f: $crate::state_file::Keep::get(r)? ),* } )?);
                    }
                    k += 1;
                )*
                Err(format!("{} of kind {tag}", stringify!($t)))
            }
            fn shape(s: &mut $crate::state_file::Shape) {
                if s.new_kind(stringify!($t)) {
                    let mut kinds: Vec<(&'static str, String)> = Vec::new();
                    $(
                        #[allow(unused_mut)]
                        let mut carries: Vec<String> = Vec::new();
                        $( $( carries.push(stringify!($x).to_string()); )* )?
                        $( $( carries.push(format!("{}: {}", stringify!($f), $crate::state_file::Shape::field(s, |x: &$t| match x { $t::$v { $f, .. } => $f, _ => unreachable!() }))); )* )?
                        kinds.push((stringify!($v), carries.join(", ")));
                    )*
                    s.kind(stringify!($t), &kinds);
                }
            }
        }
    };
}
pub(crate) use keep_variants;

/// What a game is kept as, struct by struct, for the fingerprint of the
/// layout (`fingerprint`): each struct's fields by name and type, and each
/// enum's kinds. A field added, taken away, moved or given another type
/// changes it, and so the bytes of every save; a test holds it to `SHAPE`,
/// so that `LAYOUT` is changed with it and an earlier save is refused in a
/// sentence, not read into the wrong places.
#[derive(Default)]
pub struct Shape {
    kinds: BTreeMap<&'static str, String>,
}

impl Shape {
    /// Whether the kind of that name is yet to be described (and it is now
    /// taken as described, so that a kind that holds itself ends).
    pub fn new_kind(&mut self, name: &'static str) -> bool {
        if self.kinds.contains_key(name) {
            return false;
        }
        self.kinds.insert(name, String::new());
        true
    }

    pub fn kind(&mut self, name: &'static str, parts: &[(&'static str, String)]) {
        let words: Vec<String> = parts.iter().map(|(n, t)| if t.is_empty() { n.to_string() } else { format!("{n}: {t}") }).collect();
        self.kinds.insert(name, words.join("; "));
    }

    /// The type of a field, without the paths of its modules, and what it
    /// is kept as described too.
    pub fn field<S, T: Keep>(&mut self, _: impl Fn(&S) -> &T) -> String {
        T::shape(self);
        let mut out = String::new();
        // (the last name of each path: `alloc::vec::Vec<f64>` is `Vec<f64>`)
        for piece in std::any::type_name::<T>().split_inclusive(|c: char| !(c.is_alphanumeric() || c == '_' || c == ':')) {
            let (name, rest) = piece.split_at(piece.find(|c: char| !(c.is_alphanumeric() || c == '_' || c == ':')).unwrap_or(piece.len()));
            out.push_str(name.rsplit("::").next().unwrap_or(name));
            out.push_str(rest);
        }
        out
    }

    /// Every kind described, one to a line, in the order of their names.
    pub fn words(&self) -> String {
        self.kinds.iter().map(|(k, v)| format!("{k} {{ {v} }}\n")).collect()
    }
}

/// The fingerprint of what a `T` is kept as (`Shape`): FNV-1a of its words.
pub fn fingerprint<T: Keep>() -> u64 {
    let mut s = Shape::default();
    T::shape(&mut s);
    s.words().bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x0000_0100_0000_01b3))
}

// ---------------------------------------------------------------- packing

/// A block as it stands in a file: its two checks, its length unpacked, and
/// its bytes packed.
#[derive(Clone, Debug)]
pub struct Block {
    pub raw: u32,
    pub crc: u32,
    pub fnv: u64,
    pub packed: Arc<[u8]>,
}

/// The blocks of the last file written or read, to be copied as they are
/// into the next where the same bytes come again.
#[derive(Clone, Debug, Default)]
pub struct Packed {
    by_key: HashMap<(u32, u32, u64), Arc<[u8]>>,
}

impl Packed {
    pub fn of(blocks: &[Block]) -> Packed {
        Packed { by_key: blocks.iter().map(|b| ((b.raw, b.crc, b.fnv), b.packed.clone())).collect() }
    }

    /// The bytes it holds packed.
    pub fn size(&self) -> usize {
        self.by_key.values().map(|p| p.len()).sum()
    }

    /// The bytes of its blocks that `other` holds too: what was copied.
    pub fn shared_with(&self, other: &Packed) -> usize {
        self.by_key.iter().filter(|(k, _)| other.by_key.contains_key(k)).map(|(_, p)| p.len()).sum()
    }
}

/// FNV-1a over eight bytes at a time: the second check of a block.
fn fnv(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let mut words = bytes.chunks_exact(8);
    for c in &mut words {
        h = (h ^ u64::from_le_bytes(c.try_into().unwrap())).wrapping_mul(0x0000_0100_0000_01b3);
    }
    for &b in words.remainder() {
        h = (h ^ b as u64).wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

/// How hard a block is packed: deflate's first of nine, its fastest. A save
/// of 1900 is 1.26 GB of bytes before it is packed: at the sixth, deflate's
/// usual, it packed to 155 MB in 16.9 processor seconds, more than the year
/// it follows took to play, and at the first to 183 MB in 2.6 (year-fast, 21
/// December 2026, docs/designs/speed.md). Any level reads back with the same
/// unpacking, so a save written at one opens in a build that writes at another.
const LEVEL: u32 = 1;

fn pack(raw: &[u8]) -> Vec<u8> {
    let mut e = flate2::write::DeflateEncoder::new(Vec::with_capacity(raw.len() / 4), flate2::Compression::new(LEVEL));
    e.write_all(raw).expect("packing into memory");
    e.finish().expect("packing into memory")
}

fn unpack(packed: &[u8], raw: usize) -> Result<Vec<u8>, String> {
    let mut out = Vec::with_capacity(raw);
    flate2::read::DeflateDecoder::new(packed).read_to_end(&mut out).map_err(|e| format!("a block that does not unpack: {e}"))?;
    Ok(out)
}

/// How many threads pack and unpack.
fn threads() -> usize {
    std::thread::available_parallelism().map_or(4, |n| n.get()).clamp(1, 16)
}

/// Keep `value`, cut into blocks and packed on every processor, each block
/// that `last` already holds copied from it.
pub fn pack_value<T: Keep>(value: &T, last: &Packed) -> (Vec<Block>, u64) {
    pack_value_in(value, last, LAYOUT)
}

/// `pack_value` in `layout`.
fn pack_value_in<T: Keep>(value: &T, last: &Packed, layout: u32) -> (Vec<Block>, u64) {
    let n = threads();
    std::thread::scope(|s| {
        let (jobs_tx, jobs_rx) = mpsc::sync_channel::<(usize, Vec<u8>)>(n * 2);
        let jobs_rx = Arc::new(Mutex::new(jobs_rx));
        let (done_tx, done_rx) = mpsc::channel::<(usize, Block)>();
        for _ in 0..n {
            let jobs_rx = jobs_rx.clone();
            let done_tx = done_tx.clone();
            s.spawn(move || loop {
                let job = jobs_rx.lock().unwrap().recv();
                let Ok((i, raw)) = job else { break };
                let (crc, h) = (crc32fast::hash(&raw), fnv(&raw));
                let key = (raw.len() as u32, crc, h);
                let packed = match last.by_key.get(&key) {
                    Some(p) => p.clone(),
                    None => pack(&raw).into(),
                };
                if done_tx.send((i, Block { raw: key.0, crc, fnv: h, packed })).is_err() {
                    break;
                }
            });
        }
        drop(done_tx);
        let mut count = 0;
        let written = {
            let mut w = Writer::new(|block| {
                jobs_tx.send((count, block)).expect("the packers wait");
                count += 1;
            });
            w.layout = layout;
            value.put(&mut w);
            w.finish()
        };
        drop(jobs_tx);
        let mut blocks: Vec<Option<Block>> = Vec::new();
        for (i, b) in done_rx {
            if blocks.len() <= i {
                blocks.resize(i + 1, None);
            }
            blocks[i] = Some(b);
        }
        (blocks.into_iter().map(|b| b.expect("every block packed")).collect(), written)
    })
}

/// Read a value back from its blocks, unpacked a few ahead on every
/// processor, so that no more than a few blocks are in hand beside the value
/// being made.
pub fn unpack_value<T: Keep>(blocks: &[Block]) -> Result<T, String> {
    unpack_value_of(blocks, LAYOUT)
}

/// `unpack_value` of blocks written in `layout`.
pub fn unpack_value_of<T: Keep>(blocks: &[Block], layout: u32) -> Result<T, String> {
    let n = threads();
    let ahead = n * 2;
    let total: u64 = blocks.iter().map(|b| b.raw as u64).sum();
    std::thread::scope(|s| {
        let (jobs_tx, jobs_rx) = mpsc::channel::<(usize, mpsc::SyncSender<Result<Vec<u8>, String>>)>();
        let jobs_rx = Arc::new(Mutex::new(jobs_rx));
        for _ in 0..n {
            let jobs_rx = jobs_rx.clone();
            s.spawn(move || loop {
                let job = jobs_rx.lock().unwrap().recv();
                let Ok((i, back)) = job else { break };
                let b = &blocks[i];
                // (damaged either way: its packing no longer unpacks, or what it unpacks to is not
                // what was written)
                let raw = unpack(&b.packed, b.raw as usize).map_err(|_| format!("block {i} is damaged: it no longer unpacks")).and_then(|raw| {
                    if raw.len() != b.raw as usize || crc32fast::hash(&raw) != b.crc || fnv(&raw) != b.fnv {
                        Err(format!("block {i} is damaged: what it holds is not what was written"))
                    } else {
                        Ok(raw)
                    }
                });
                let _ = back.send(raw);
            });
        }
        let mut waiting = std::collections::VecDeque::new();
        let mut asked = 0;
        let mut ask = |waiting: &mut std::collections::VecDeque<mpsc::Receiver<Result<Vec<u8>, String>>>| {
            while asked < blocks.len() && waiting.len() < ahead {
                let (tx, rx) = mpsc::sync_channel(1);
                jobs_tx.send((asked, tx)).expect("the unpackers wait");
                waiting.push_back(rx);
                asked += 1;
            }
        };
        ask(&mut waiting);
        let value = {
            let mut r = Reader::new(total, || {
                let rx = waiting.pop_front()?;
                let got = rx.recv().unwrap_or_else(|_| Err("an unpacker stopped".to_string()));
                ask(&mut waiting);
                Some(got)
            });
            r.layout = layout;
            let v = T::get(&mut r)?;
            if !r.done() {
                return Err("the file goes on after the game".to_string());
            }
            v
        };
        drop(jobs_tx);
        Ok(value)
    })
}

// ---------------------------------------------------------------- the file

/// What the head of a save says: one line of JSON, read by the Load page
/// without opening the game.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Head {
    /// the version of the game that wrote it
    pub version: String,
    /// the name the player gave it, or the one the game gave it
    pub name: String,
    /// when it was written, as `save::utc` says it
    pub saved: String,
    /// seconds since 1970 when it was written, for ordering
    #[serde(default)]
    pub written: u64,
    /// the planet's number
    pub planet: u64,
    /// the planet's settings, where they are not as the planet comes
    #[serde(default, skip_serializing_if = "crate::island::Island::plain")]
    pub settings: crate::island::Island,
    /// the land's model the game stands on (`GlobeParams::model`)
    pub land_model: u32,
    /// the region of the planet: where its piece is cut, in degrees
    pub region: String,
    /// "half", "settled" or "landfall" (`landfall::word`)
    pub start: String,
    /// the year and month the game stands at: the last year played and the
    /// months played of the next
    pub year: i64,
    pub month: usize,
    /// the last year it is played to
    pub to: i64,
    /// people on the island
    pub people: u64,
    /// when the game was begun, seconds since 1970: one game from another
    pub started: u64,
    /// edits made by hand: carried out, and waiting to be
    pub edits: usize,
    /// the edits carried out (`save::Game::orders`), and the mark of their
    /// list (`save::order_marks`): whether another save's list begins with
    /// this one's, so that a game taken back and played another way is known
    #[serde(default)]
    pub orders: usize,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub mark: String,
    /// the fingerprint of what the game is kept as (`fingerprint`, `SHAPE`)
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub shape: String,
    /// the fingerprint of the run (`save::check`)
    pub check: String,
    /// the rules' fingerprint (`save::rules_fingerprint`)
    pub rules: String,
    /// an autosave, one of the few kept, or a save the player made
    #[serde(default)]
    pub auto: bool,
    /// the switches the game was begun with (`save::Switches`), where they
    /// are not as the start has them
    #[serde(default)]
    pub settlers: Option<bool>,
    #[serde(default)]
    pub ideas_by_sea: Option<bool>,
    #[serde(default)]
    pub experimental: bool,
}

impl Head {
    /// The date in the game: "1900" at a year's turn, "June 1900" within one.
    pub fn date(&self) -> String {
        const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
        if self.month == 0 {
            format!("{}", self.year + 1)
        } else {
            format!("{} {}", MONTHS[self.month], self.year + 1)
        }
    }
}

fn u32_of(r: &mut impl Read) -> Result<u32, String> {
    let mut b = [0u8; 4];
    r.read_exact(&mut b).map_err(|_| "the file ends too soon".to_string())?;
    Ok(u32::from_le_bytes(b))
}

/// The file's start: the head and the picture, and where the index begins.
fn read_start(r: &mut impl Read) -> Result<(Head, Option<Vec<u8>>, u32), String> {
    let mut magic = [0u8; 8];
    r.read_exact(&mut magic).map_err(|_| "not a saved game: the file is too short".to_string())?;
    if &magic != MAGIC {
        return Err("not a saved game of this kind".to_string());
    }
    let layout = u32_of(r)?;
    if layout != LAYOUT && layout != LAYOUT_BEFORE {
        return Err(if layout > LAYOUT {
            format!("saved by a later version of the game (layout {layout}; this one reads layout {LAYOUT})")
        } else {
            format!("saved by an earlier version of the game in layout {layout}, which this one does not open")
        });
    }
    let n = u32_of(r)? as usize;
    if n > 1 << 20 {
        return Err("a head too long to be one".to_string());
    }
    let mut head = vec![0u8; n];
    r.read_exact(&mut head).map_err(|_| "the file ends in its head".to_string())?;
    let head: Head = serde_json::from_slice(&head).map_err(|e| format!("a head that does not read: {e}"))?;
    let n = u32_of(r)? as usize;
    if n > 64 << 20 {
        return Err("a picture too large to be one".to_string());
    }
    let mut png = vec![0u8; n];
    r.read_exact(&mut png).map_err(|_| "the file ends in its picture".to_string())?;
    Ok((head, (n > 0).then_some(png), layout))
}

/// Why a file could not be opened or read, in a clause (the caller names the
/// file): no sentence of the system's own, with its full stop, inside ours.
fn cannot(what: &str, e: &std::io::Error) -> String {
    match e.kind() {
        std::io::ErrorKind::NotFound => "there is no such file".to_string(),
        _ => format!("it cannot be {what}: {}", e.to_string().replace(". (os error", " (os error").trim_end_matches('.')),
    }
}

/// The head and picture of a save, without reading the game.
/// A file cut short (a write that died, a copy that stopped) is refused here,
/// by its length against its index.
pub fn read_head(path: &Path) -> Result<(Head, Option<Vec<u8>>), String> {
    let f = std::fs::File::open(path).map_err(|e| cannot("opened", &e))?;
    let len = f.metadata().map_err(|e| cannot("opened", &e))?.len();
    let mut r = std::io::BufReader::new(f);
    let (head, png, _) = read_start(&mut r)?;
    let n = u32_of(&mut r)? as u64;
    let mut body = 0u64;
    for _ in 0..n {
        let mut entry = [0u8; 20];
        r.read_exact(&mut entry).map_err(|_| "the file ends in its index".to_string())?;
        body += u32::from_le_bytes(entry[4..8].try_into().unwrap()) as u64;
    }
    let at = r.stream_position().map_err(|e| e.to_string())?;
    if at + body != len {
        return Err(format!("the file is {} bytes and its index says {}: it was cut short or added to", len, at + body));
    }
    Ok((head, png))
}

/// A save file's bytes: the head, the picture and the blocks.
pub fn file_bytes(head: &Head, png: Option<&[u8]>, blocks: &[Block]) -> Vec<u8> {
    file_bytes_in(head, png, blocks, LAYOUT)
}

fn file_bytes_in(head: &Head, png: Option<&[u8]>, blocks: &[Block], layout: u32) -> Vec<u8> {
    let head = serde_json::to_string(head).expect("a head is plain data");
    let png = png.unwrap_or(&[]);
    let body: usize = blocks.iter().map(|b| b.packed.len()).sum();
    let mut out = Vec::with_capacity(32 + head.len() + png.len() + blocks.len() * 20 + body);
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(&layout.to_le_bytes());
    out.extend_from_slice(&(head.len() as u32).to_le_bytes());
    out.extend_from_slice(head.as_bytes());
    out.extend_from_slice(&(png.len() as u32).to_le_bytes());
    out.extend_from_slice(png);
    out.extend_from_slice(&(blocks.len() as u32).to_le_bytes());
    for b in blocks {
        out.extend_from_slice(&b.raw.to_le_bytes());
        out.extend_from_slice(&(b.packed.len() as u32).to_le_bytes());
        out.extend_from_slice(&b.crc.to_le_bytes());
        out.extend_from_slice(&b.fnv.to_le_bytes());
    }
    for b in blocks {
        out.extend_from_slice(&b.packed);
    }
    out
}

/// The head, the picture and the blocks of a file's bytes, and the layout
/// they were written in. The blocks are pieces of `bytes`, which they keep.
pub fn split_file(bytes: Arc<[u8]>) -> Result<(Head, Option<Vec<u8>>, Vec<Block>, u32), String> {
    let mut r: &[u8] = &bytes;
    let (head, png, layout) = read_start(&mut r)?;
    let n = u32_of(&mut r)? as usize;
    if n.saturating_mul(20) > r.len() {
        return Err("an index longer than the file".to_string());
    }
    let mut index = Vec::with_capacity(n);
    for _ in 0..n {
        let raw = u32_of(&mut r)?;
        let packed = u32_of(&mut r)? as usize;
        let crc = u32_of(&mut r)?;
        let mut f = [0u8; 8];
        r.read_exact(&mut f).map_err(|_| "the file ends in its index".to_string())?;
        index.push((raw, packed, crc, u64::from_le_bytes(f)));
    }
    let mut at = bytes.len() - r.len();
    let mut blocks = Vec::with_capacity(n);
    for (raw, packed, crc, fnv) in index {
        if at + packed > bytes.len() {
            return Err("the file is cut short".to_string());
        }
        blocks.push(Block { raw, crc, fnv, packed: bytes[at..at + packed].into() });
        at += packed;
    }
    if at != bytes.len() {
        return Err("the file goes on after its last block".to_string());
    }
    Ok((head, png, blocks, layout))
}

/// Write `bytes` to `path`: beside it first, then renamed into place, so that
/// there is a whole file there at every moment.
pub fn write_beside(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".writing");
    let tmp = std::path::PathBuf::from(tmp);
    let written = (|| -> std::io::Result<()> {
        let mut f = std::fs::File::create(&tmp)?;
        f.write_all(bytes)?;
        f.sync_all()?;
        drop(f);
        std::fs::rename(&tmp, path)
    })();
    written.map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        format!("cannot write {}: {e}", path.display())
    })
}

/// Write a value to `path` as a save with `head` and `png`, copying from
/// `last` the blocks it already holds. Says the blocks written, to copy from
/// the next time.
pub fn write<T: Keep>(path: &Path, head: &Head, png: Option<&[u8]>, value: &T, last: &Packed) -> Result<Packed, String> {
    let (blocks, _) = pack_value(value, last);
    write_beside(path, &file_bytes(head, png, &blocks))?;
    Ok(Packed::of(&blocks))
}

/// FOR THE TESTS: `write` in the layout before (`LAYOUT_BEFORE`), with that
/// layout's fingerprint in the head, as a save of the version before wrote
/// it: to hold that such a save opens and plays on as the same game.
pub fn write_before<T: Keep>(path: &Path, head: &Head, value: &T) -> Result<(), String> {
    let (blocks, _) = pack_value_in(value, &Packed::default(), LAYOUT_BEFORE);
    let head = Head { shape: format!("{SHAPE_BEFORE:016x}"), ..head.clone() };
    write_beside(path, &file_bytes_in(&head, None, &blocks, LAYOUT_BEFORE))
}

/// Read a save written by `write`: its head, its picture, the value, and its
/// blocks to copy from when it is next saved.
pub fn read<T: Keep>(path: &Path) -> Result<(Head, Option<Vec<u8>>, T, Packed), String> {
    let bytes: Arc<[u8]> = std::fs::read(path).map_err(|e| cannot("read", &e))?.into();
    let (head, png, blocks, layout) = split_file(bytes)?;
    // (a head with no fingerprint was written before heads carried one; a save
    // of the layout before carries that layout's)
    let shape = if layout == LAYOUT { fingerprint::<T>() } else { SHAPE_BEFORE };
    if !head.shape.is_empty() && head.shape != format!("{shape:016x}") {
        return Err(format!("saved by version {}, which keeps a game otherwise than this one does in the same layout, so it is not opened", head.version));
    }
    let value = unpack_value_of(&blocks, layout)?;
    Ok((head, png, value, Packed::of(&blocks)))
}

/// A value's bytes as they stand, for the tests: the same value, the same bytes.
pub fn bytes_of<T: Keep>(value: &T) -> Vec<u8> {
    let mut out = Vec::new();
    {
        let mut w = Writer::new(|b| out.extend_from_slice(&b));
        value.put(&mut w);
        w.finish();
    }
    out
}

/// A value read from its bytes as they stand.
pub fn from_bytes<T: Keep>(bytes: &[u8]) -> Result<T, String> {
    let mut r = Reader::of(bytes);
    let v = T::get(&mut r)?;
    if !r.done() {
        return Err("bytes left after the value".to_string());
    }
    Ok(v)
}

// ---------------------------------------------------------------- what a run holds

use crate::state::*;
use crate::sim::Sim;

#[cfg(not(feature = "wage-trace"))]
keep!(State { market_news, world, N, T_max, town_active, town_node, town_founded, town_new, town_name, used_names, pop, land_use, uses, cover, road, rail, road_quiet, firm_at, cell_K_share, land_rent_only, derelict_timer, cell_rent, cell_flow, traffic, urban, urban_res, water, F_count, f_alive, f_steps, f_cell, f_town, f_born, f_died, f_loss_years, f_parent, f_K, f_shops, f_joined, f_order_K, f_cash, f_rent, f_u, f_fill, f_prod, f_profit_acc, f_out_acc, f_cost_m, f_labor, f_order, f_name, f_reason, new_firms_year, closed_year, hh_cash, lord_cash, merch_cash, debts, hh_income, lord_income, hh_income_prev, lord_income_prev, fund_cash, issued, price, priced, pexp, lam, inv, outflow, fill, wage, tools_mult, imp_pc, urban_rent, urban_pop, ag_labor, ind_labor, y_ratio, know, tech_year, tech_town, tech_way, t_pump, t_wagon, t_rail, t_husb, t_fmach, forestry_sector, method_Q, method_A, y_acc, price_acc, wage_acc, town_prod, town_prod_year, cumprod, trade_F, trade_F_year, food_min_acc, projects, cell_flow_year, rail_opened, m_rent, m_invest, m_merch_margin, m_trade_value, ex_cell, ex_sector, ex_town, ex_lam, ex_field, ex_tau, ex_Lprev, ex_labor, ex_out, graph, dist, pred, settle, catch, dcatch, town_cost, delta, town_cells, any_counts, cell_firms, same_counts, bids, cell_urban_rent, urban_density, month_stats, subcost, food_ratio, pbar, wbar, prev_catch, cell_labor, migration_flow, cumprod_1750, disc_X0, cpi_basket, cpi_base_prices, wage_base, money_start, money_now, series, obs, requests, price_anchor, watch_markets, month_requests, month_sold, watch_merchants, month_merchants, month_merchants_goods, plain_bisection, engel, far, machine_stock, machine_cap_lift, harvest_mult, harvest_now, harvest_town_now, harvest_year, harvest_town, harvest_past, harvest_dearth_year, chron, works_added, works_lease, works_hands, works_floor, cell_floor, rw, cart_bill, carters, cart_months, cart_years, pp_growth, pp_emigrants, pp_foundings, pp_gave, pp_dcatch_was, pp_moved, pp_rng, pp_found_next, pp_found_name, town_built, town_room, town_ground, town_peak, town_low_years, town_ground_rent, mine_sectors, mine_opened, mine_left, mine_idle, mine_head, mine_heap, mine_districts, mine_dug, mine_share, mine_promise, mine_rich, mine_surface, mine_hands, mine_out, mine_royalty, mine_acc, mine_months, mine_wages, mine_crew_each, mine_year, fish_stock, canal, cn, acct, gauges, reckoning, menders, xs, ports, longrun, by_hand, owners, tasks, ground, linked, joint, city, ages, purse, tf, who_works, hl, hw, frontier, immigration, care, sq, wc, bm, rc });
#[cfg(feature = "wage-trace")]
keep!(State { market_news, world, N, T_max, town_active, town_node, town_founded, town_new, town_name, used_names, pop, land_use, uses, cover, road, rail, road_quiet, firm_at, cell_K_share, land_rent_only, derelict_timer, cell_rent, cell_flow, traffic, urban, urban_res, water, F_count, f_alive, f_steps, f_cell, f_town, f_born, f_died, f_loss_years, f_parent, f_K, f_shops, f_joined, f_order_K, f_cash, f_rent, f_u, f_fill, f_prod, f_profit_acc, f_out_acc, f_cost_m, f_labor, f_order, f_name, f_reason, new_firms_year, closed_year, hh_cash, lord_cash, merch_cash, debts, hh_income, lord_income, hh_income_prev, lord_income_prev, fund_cash, issued, price, priced, pexp, lam, inv, outflow, fill, wage, tools_mult, imp_pc, urban_rent, urban_pop, ag_labor, ind_labor, y_ratio, know, tech_year, tech_town, tech_way, t_pump, t_wagon, t_rail, t_husb, t_fmach, forestry_sector, method_Q, method_A, y_acc, price_acc, wage_acc, town_prod, town_prod_year, cumprod, trade_F, trade_F_year, food_min_acc, projects, cell_flow_year, rail_opened, m_rent, m_invest, m_merch_margin, m_trade_value, ex_cell, ex_sector, ex_town, ex_lam, ex_field, ex_tau, ex_Lprev, ex_labor, ex_out, graph, dist, pred, settle, catch, dcatch, town_cost, delta, town_cells, any_counts, cell_firms, same_counts, bids, cell_urban_rent, urban_density, month_stats, subcost, food_ratio, pbar, wbar, prev_catch, cell_labor, migration_flow, cumprod_1750, disc_X0, cpi_basket, cpi_base_prices, wage_base, money_start, money_now, series, obs, requests, price_anchor, watch_markets, month_requests, month_sold, watch_merchants, month_merchants, month_merchants_goods, plain_bisection, engel, far, machine_stock, machine_cap_lift, harvest_mult, harvest_now, harvest_town_now, harvest_year, harvest_town, harvest_past, harvest_dearth_year, chron, works_added, works_lease, works_hands, works_floor, cell_floor, rw, cart_bill, carters, cart_months, cart_years, pp_growth, pp_emigrants, pp_foundings, pp_gave, pp_dcatch_was, pp_moved, pp_rng, pp_found_next, pp_found_name, town_built, town_room, town_ground, town_peak, town_low_years, town_ground_rent, mine_sectors, mine_opened, mine_left, mine_idle, mine_head, mine_heap, mine_districts, mine_dug, mine_share, mine_promise, mine_rich, mine_surface, mine_hands, mine_out, mine_royalty, mine_acc, mine_months, mine_wages, mine_crew_each, mine_year, fish_stock, canal, cn, acct, gauges, reckoning, menders, xs, ports, longrun, by_hand, owners, tasks, ground, linked, joint, city, ages, purse, tf, who_works, hl, hw, frontier, immigration, care, sq, wc, bm, rc } else { wage_trace });
keep!(Reason { kind, year, town, cell, K, roi, margin, pout, inputs, heat, labor, rent, displaced, agglo, dist, n_cand });
keep!(Project { a, b, spur, target, town, cells, new, need, order, cash, start, roi, cost, length_km, way, months, serves, paid_in, subs, wages, navvy_pay, buy });
keep!(RailOpened { year, a, b, km });
keep!(Event { year, kind, clock, weight, title, text, span, series, town, cell, cell2, tech, firm, why, kept });
keep!(MonthStats { prod, method_out, hh_got, lord_got, hh_spend, lord_spend, urban_rent, employment, ex_labor_by_town, firm_labor_by_town, ex_labor_by_sector, firm_labor_by_method, heat_use, supply });
keep!(Sim { st, content, params, rngs, events, rec, year, end_year, t, check_money });

// The rules' numbers, as the JSON they are written in (every one finite).
keep_json!(crate::params::Params);
use crate::rng::Rngs;
keep!(Rngs { world, names, firms, tech, people, harvest });
use crate::by_month::ByMonth;
keep!(ByMonth { month, f_month, f_held, price_ring, wage_ring, closed, room });
use crate::canals::CanalState;
keep!(CanalState { book, links, traffic, pair_cells, trade_acc, years, navvies, navvy_acc, know, found, rng, points, courses });
use crate::care::CareState;
keep!(CareState { acc_hands, acc_spend, acc_goods, acc_care_paid, acc_care_got, acc_goods_paid, acc_goods_base, acc_wage, months, basket, basket_p, first_care_p, first_bought, years });
use crate::chronicle::ChronicleState;
keep!(ChronicleState { city_passed, pop, urban, coal, wage, moved, prices, peak, decline_told, leaders, challenger, lead_years, held, held_since, ousted, fell, told, redrawn });
use crate::city::CityState;
keep!(CityState { hands_was, scale });
use crate::content::Content;
keep!(Content { start_year, end_year, G, good_begins, shop_when_known, good_name, good_label, good_color, good_index, weight, base_price, unit_t, no_mass, S, service_name, service_label, subsistence, weights, props, servers, heat, fuel_goods, NS, sector_name, sector_label, sector_good, sector_outputs, sector_alpha, sector_A, sector_field, sector_mine, sector_digs, sector_class, sector_square, sector_district, sector_trade, M, method_name, method_label, method_out, method_outputs, m_in, m_heat, m_labor, m_cap, m_K0, m_min_capacity, m_A0, m_Q0, m_b, NT, tech_name, tech_label, tech_kind, tech_known, tech_plural, tech_disc, tech_headline, tech_story, stage, decay, stock0, traded, stock_months, opens_dear, theta, ends, method_group, method_seed, tech_target, tech_after, tech_per_head, tech_uses, causes, tech_needs, rungs, tech_medicine, m_ground, m_ground_history, m_water_kw, m_fixed_inputs, tasks, improvements, improvement_lines, land_goods, land_learns_on, land_rungs, land_machines, news_groups, news_crossings, goods_sections, goods_groups });
use crate::crossings::CrossingState;
keep!(CrossingState { table, built, traffic, works, bridges, begun });
use crate::engel::EngelState;
keep!(EngelState { meals, year_now, need_spend, real_income, chain, base_p, base_q, acc_p, acc_q, months });
use crate::far::FarState;
keep!(FarState { need_acc, shares, prices, unit, c, journey, go, walk, by_journey, journey_weight, farm_alpha, year });
use crate::peopling::Founding;
keep!(Founding { town, year, kind, port, rail, cells, people, saving });
use crate::frontier::FrontierState;
keep!(FrontierState { free, lifted, claimed });
use crate::transport::Graph;
keep!(Graph { N, W, H, w, railed, min_w, max_w, boat, wharf, train, handling, river });
use crate::haulage::HaulageState;
keep!(HaulageState { year, by });
use crate::highways::HighwayState;
keep!(HighwayState { trunk, bypass, widened, wear, thru, town_thru, routes, bypasses, works, now, years });
use crate::immigration::ImmigrationState;
keep!(ImmigrationState { came, years, total, hungry, shunned });
use crate::joint::JointState;
keep!(JointState { together, take, land_offered, thrown, offered, years });
use crate::linked::LinkedState;
keep!(LinkedState { basket, prices, level, made_prices, made_scale, years, year });
use crate::longrun::LongrunState;
keep!(LongrunState { anchor, wage_scale, chain, levels, wages, wage0, base_p, base_q, acc_p, acc_q, acc_w, months, years, y0, freight_base });
use crate::mat::Mat;
keep!(Mat { rows, cols, data });
use crate::observer::ObserverState;
keep!(ObserverState { cross_state, milestones, last_alarm, peak, in_slump, slump_start, trough, first_output, base, groups, crossings });
use crate::ports::PortState;
keep!(PortState { berth, year, traffic, works, built, begun, years });
use crate::purse::PurseState;
keep!(PurseState { treasury, rate, school_law, school_level, pension_age, pension_share, cut, schools_step, schools_year, pension_step, acts, teachers_want, teachers, pupils, pensioners, level_hist, month, now, base_last, base_hist, news, years, uni, tax, rent_rate, relief, rent_town });
use crate::record::Record;
keep!(Record { n_years, N, T, layers, town_active, town_pop, town_urban, town_wage, town_y, town_know, firm_K, projects, town_harvest, harvest, town_layers, workings, town_bytes, rent_scale, ground_layers, way_goods, way_mode, squares, squares_first, sq_hold, sq_hold_first, way_log, way_first, rail_log, rail_first, hands, town_births, town_rent, town_y_raised, use_rungs, use_quality, route_log, route_first, moves, moves_first });
use crate::firms::SameCounts;
keep!(SameCounts { w, rows });

use crate::works::Steps;
keep!(Steps { first, more });
use crate::observer::Series;
keep!(Series { names, meta, data, index });
use crate::traffic::TrafficState;
keep!(TrafficState { goods, mode, through, years, routes });
use crate::routes::RouteBook;
keep!(RouteBook { trees, log, told });
use crate::land::Uses;
keep!(Uses { industry, urban, derelict, names, square, district });
use crate::ways::WayBook;
keep!(WayBook { links, pair_cooldown, spot_cooldown, lines, unreported, years });
use crate::who_works::WhoState;
keep!(WhoState { share, island, years });
use crate::chronicle::Why;
keep!(Why { test, series, value, threshold, baseline, note });
use crate::world::World;
keep!(World { W, H, land, h, terrain, down, acc, river, navigable, coast, fertility, pasture, forest_pot, rock, clay, ores, crops, fish, jitter, town_sites, forest0, landform });
use crate::world::OreField;
keep!(OreField { ground, field });
use crate::world::CropField;
keep!(CropField { crop, field });
use crate::edits::Ledger;
keep!(Ledger { money, people, count, pins, forbidden, ground });
use crate::purse::Act;
keep!(Act { year, what, at, share });
use crate::ages::AgesYear;
keep!(AgesYear { year, people, groups, births_k, deaths_k, dearth_k, children, life, under15, working, over64, school });
use crate::courses::BuildPrices;
keep!(BuildPrices { surface, haul });
use crate::highways::Bypass;
keep!(Bypass { town, route, year, opened, widen, cells, through, rank, gain, cost });
use crate::canals::CanalYear;
keep!(CanalYear { year, boarded, ton_cells, trade, land, works, busy_cells, cells, navvies });
use crate::care::CareYear;
keep!(CareYear { year, hands, spend, price_wage, price_goods, kept });
use crate::gauges::GaugeYear;
keep!(GaugeYear { year, work_gross, wear, work_net, invest_share, spend_work, spend_rent, spend_rest, basket_work, spend_by_pay, floor, presence_today, plant_years, rent_machines, rent_ground, labour_in_machinery, land_in_machinery, labour_in_plant, wage_index, price_made, price_raw, price_all, fork_made, fork_raw, fork_all, fork_room, hand_hours, new_work, lost_services, lost_all, goods, towns, chain_error });
use crate::ground::GroundYear;
keep!(GroundYear { year, burden, burden_largest, burden_worst, largest, dens_largest, dens_largest_max, rent_largest, town_cells, joined, joined_most, joined_farthest });
use crate::goods_groups::GroupLine;
keep!(GroupLine { name, label, section, members });
use crate::squares::Holding;
keep!(Holding { cell, squares, face, along, year, annexes });
use crate::highways::HwYear;
keep!(HwYear { year, trunk_squares, bypass_squares, bypasses, widened, paid, spent, menders, through, through_top });
use crate::machines::Improvement;
use crate::machines::{Amount, Priced, Rides};
// (its kind is a word of the code's, said by `adds`)
impl Keep for Improvement {
    fn put(&self, w: &mut Writer) {
        let Improvement { name, kind: _, known_by, lift, buys, adds, rides, priced } = self;
        name.put(w);
        known_by.put(w);
        lift.put(w);
        buys.put(w);
        adds.put(w);
        rides.put(w);
        priced.put(w);
    }
    fn get(r: &mut Reader) -> Result<Self, String> {
        let (name, known_by, lift, buys): (String, usize, Vec<(usize, Amount)>, Vec<(usize, Amount)>) = Keep::get(r)?;
        let (adds, rides, priced): (bool, Rides, Priced) = Keep::get(r)?;
        Ok(Improvement { name, kind: if adds { "machine" } else { "improvement" }, known_by, lift, buys, adds, rides, priced })
    }
}
use crate::accounts::IslandYear;
keep!(IslandYear { year, pay_works, pay_land, pay_projects, carting, div_households, div_landlords, works_kept, merchants_div, merchants_kept, rent_farm, rent_pits, rent_sites, rent_town, rent_by_sector, issue, fund_div, pay_state, pensions, tax_pay, tax_rent, relief, to_households, to_landlords, to_fund, spend_households, spend_landlords, need_households, need_landlords, invest, projects, income, spending, share_work, share_works, share_merchants, share_land, pay_share, wage_bill, works_value, land_value, money, works_years, land_years, ownership_years, balance_goods, balance_goods_at, balance_goods_units, balance_income, balance_spending, oversold_share });
use crate::joint::JointYear;
keep!(JointYear { year, thrown, offered });
use crate::landcells::Landform;
keep!(Landform { fine, fw, fh, height, rock, lake_id, flow, wet, rivers, oxbows, lakes, outlets, wind, drowned, h_ref, metres, lake, shore, lake_share, rain, runoff, estuary, discharge, basin, stream, power, floodplain, marsh, wetness, slope, relief, site_kind, site, wild, climate, history, node, lith, waters, deposits });
// what the land's living things read, since layout 26 (docs/rules/land.md, "What the
// living things read"): the history and each cell's node of it, and what the waters do
use crate::globeland::lineage::{History, Sample};
keep!(History { n, radius_km, eras, era_myr, cell, area_km2, climate, piece, way_at, way_to, way_rad, way_sea });
keep!(Sample { lat_deg, temp_c, rain_mm });
use crate::waters::Waters;
keep!(Waters { stage, tide_m, tidal, hardpan, shade });
use crate::owners::OwnersYear;
keep!(OwnersYear { year, book, div, lords_income });
use crate::courses::Planned;
keep!(Planned { course, samples, bill });
use crate::ports::PortYear;
keep!(PortYear { year, used, weight, top3, tenth, by_kind, standing });
use crate::record::ProjectSnap;
keep!(ProjectSnap { a, b, done });
use crate::rail_course::Promoted;
keep!(Promoted { year, new_cells, paid, links });
use crate::purse::PurseYear;
keep!(PurseYear { year, rate, tax, schools, pensions, base, treasury, months_held, income, teachers, teachers_want, hands, pensioners, pupils, school_law, school_level, pension_age, pension_share, cut, short_months, university, net_old_many, net_old_few, net_pupils_many, net_pupils_few, services_share, rent_rate, rent_tax, rent_tax_owners, rent, coverage, over_floors, relief_law, relief, relief_owners, relief_want, relief_months });
use crate::rail_course::RailCourse;
keep!(RailCourse { year, pts, levels, q });
use crate::machines::RawLandMachines;
keep!(RawLandMachines { learns_on, rungs });
use crate::ladder::Rung;
keep!(Rung { known, idea, ceiling, source });
use crate::courses::Searched;
keep!(Searched { links, states, secs, remembered, bracketed });
use crate::goods_groups::SectionLine;
keep!(SectionLine { name, label, hue });
use crate::observer::SeriesMeta;
keep!(SeriesMeta { label, group, unit });
use crate::tasks::TaskTable;
keep!(TaskTable { spread, closed, method, sector, carting, uses, plant_goods, whole_method, whole_sector, whole_carting });
use crate::tasks::TasksYear;
keep!(TasksYear { year, work, held, aim, hands, minders, target, waterline, margin_gap, book, wear, town_work, town_held, town_wage, land_work, land_held, land_aim, land_hands, land_minders, carters, land_return, land_book, run_used, use_run, use_at_one, farm_out, farm_hands, nitrogen_out, breeding_out, land_ceiling, cart_work, cart_held, cart_aim, cart_hands, cart_kappa, cart_book } else { town_aim, town_next, next_over, town_unsplit });
use crate::squares::Took;
keep!(Took { cell, pit, id, fresh, along, squares });
use crate::record::TownBytes;
keep!(TownBytes { version, step });
use crate::traffic::TrafficYear;
keep!(TrafficYear { year, weight_squares, trade_weight_squares, sent_district, sent_trade, road_squares, rail_squares, canal_squares, by_haul, rail_stretch, boarded });
use crate::university::UniState;
keep!(UniState { seat, seat_year, unis, book_step, share, students, staff_want, staff, rooms, been, month_pay, month_rooms, sum_pay, sum_rooms, sum_students, sum_staff, sum_months, years });
use crate::who_works::WhoYear;
keep!(WhoYear { year, people, hands, at_work, of_age, cost_school, cost_university, cost_pension, at_school, students, pensioned, working_free });
use crate::mines::Working;
keep!(Working { cell, sector, opened, left, hands, out, heap, surface, royalty, cells });
use crate::highways::Works;
keep!(Works { serves, town, target, cells, links, bypass });
use crate::ways::YearNote;
keep!(YearNote { year, km, fares, capital, building });
use crate::courses::Bill;
keep!(Bill { link, year, kind, km, weight, sum, bill, earth, kept, build, steep_ends });
use crate::courses::Course;
keep!(Course { year, kind, pts, levels });
use crate::edits::Pin;
keep!(Pin { idea, year, when });
use crate::linked::Sums;
keep!(Sums { bought, price, island_price, made, months });
use crate::prospect::Deposits;
keep!(Deposits { fine, fw, fh, kinds });
use crate::accounts::Flow;
keep!(Flow { from, to, good, qty, value, carting });
use crate::gauges::GoodCost;
keep!(GoodCost { good, name, value, wages, rent, rest, inputs, wear, chain_wages, chain_rent, chain_rest, lost, hand_hours });
use crate::accounts::Money;
keep!(Money { households, landlords, merchants, works, projects, fund, treasury });
use crate::landcells::Outlet;
keep!(Outlet { cell, area_km2, flow });
use crate::landwater::Oxbow;
keep!(Oxbow { x, y, width, level });
use crate::rail_course::Quantities;
keep!(Quantities { length, climbed, fallen, cut, banked, steepest, held, structures, bill, build, found, sum });
use crate::ladder::RawRung;
keep!(RawRung { idea, ceiling, source });
use crate::preview_meals::Reading;
keep!(Reading { people, heads, opening, ordered, delivered, eaten, hungry, short, staple, dearer, lost, closing, hands_short });
use crate::gauges::TownGauge;
keep!(TownGauge { town, work_gross, spend_work } else { spend_rent, spend_rest });
use crate::university::Uni;
keep!(Uni { town, cell, founded, closed, by_hand, intake, history });
use crate::university::UniYear;
keep!(UniYear { year, share, students, staff, staff_pay, rooms_paid, rooms, been, intake, moved });
use crate::crossings::Crossing;
keep!(Crossing { x, y, river, seg, t, drawn, width });
use crate::landwater::Lake;
keep!(Lake { level, area_km2, depth, x, y, outlet, outflow });
use crate::landwater::River;
keep!(River { x, y, width, level, flow, braided, end });
use crate::prospect::Deposit;
keep!(Deposit { ground, floor, nodes, grade, top_m, shown });
use crate::preview_meals::StapleMarket;
keep!(StapleMarket { town, good, stock, asked, arrived, sent });
use crate::preview_meals::ShortMeal;
keep!(ShortMeal { town, group, people, opening, ordered, delivered, eaten });
use crate::rail_course::Structure;
keep!(Structure { kind, from, length, height });
use crate::canals::Link;
keep!(Link { a, b, begun, opened });
use crate::accounts::Use;
keep!(Use { town, method, good, used, burnt, cost });
