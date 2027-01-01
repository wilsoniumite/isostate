//! Keeping a world and fetching it again, exactly as it was.
//!
//! A world is two things. The **ground** is the land as it was cut and the facts as they
//! were on the first day: hundreds of millions of bytes that never change. The **year** is
//! all the rest: what has changed on the land, the ways, the books, the board, what every
//! part remembers, and what waits on the trays for tomorrow. Whoever keeps every year keeps
//! the ground once.
//!
//! Each piece is written by itself, all at the same time. What the world has at hand only
//! to be quick is not written; [`World::wake`] makes it again.

use crate::edits::Changed;
use crate::paid::Passed;
use crate::parts::MANY;
use crate::wares::Figures;
use crate::{Parts, World};
use base::keep::{Unreadable, from_bytes, to_bytes};
use base::*;
use board::{Board, Call, Happening, Tray};
use books::{BookAct, Books};
use facts::Catalogue;
use land::{GroundAct, Land};
use market::{Ask, Bid};
use serde::de::{Error, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::sync::Arc;
use ways::{WayAct, Ways};

/// Goes up by one when what is written below changes its form. A game of another form is
/// not opened, instead of being misread.
pub const FORM: u32 = 85;

// ---------------------------------------------------------------- short ways to write

/// Bytes written as they are, and not as a list of small numbers.
struct Bytes(Vec<u8>);

impl Serialize for Bytes {
    fn serialize<S: Serializer>(&self, to: S) -> Result<S::Ok, S::Error> { to.serialize_bytes(&self.0) }
}
impl<'de> Deserialize<'de> for Bytes {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Bytes, D::Error> { from.deserialize_bytes(Whole).map(Bytes) }
}

struct Whole;

impl Visitor<'_> for Whole {
    type Value = Vec<u8>;
    fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str("bytes") }
    fn visit_bytes<E: Error>(self, bytes: &[u8]) -> Result<Vec<u8>, E> { Ok(bytes.to_vec()) }
}

/// Numbers of two bytes each. There are some millions of them in the prices of last year.
#[derive(Clone, Debug, Default)]
pub(crate) struct Weeks(pub Vec<u16>);

impl Serialize for Weeks {
    fn serialize<S: Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
        let bytes: Vec<u8> = self.0.iter().flat_map(|n| n.to_le_bytes()).collect();
        to.serialize_bytes(&bytes)
    }
}
impl<'de> Deserialize<'de> for Weeks {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Weeks, D::Error> {
        let bytes = from.deserialize_bytes(Whole)?;
        Ok(Weeks(bytes.chunks_exact(2).map(|b| u16::from_le_bytes([b[0], b[1]])).collect()))
    }
}

// ---------------------------------------------------------------- the ground

/// What a region was cut from and never changes: the land as it was cut, before anybody
/// lived there, and the facts before a player touched them.
#[derive(Serialize, Deserialize)]
pub struct Ground {
    pub land: Land,
    pub facts: Arc<Catalogue>,
}

impl Ground {
    pub fn keep(&self) -> Vec<u8> { to_bytes(self) }
    pub fn fetch(bytes: &[u8]) -> Result<Arc<Ground>, Unreadable> {
        let mut ground: Ground = from_bytes(bytes)?;
        // Until then nothing on it can be found by place.
        ground.land.wake();
        Ok(Arc::new(ground))
    }
}

// ---------------------------------------------------------------- a year

type Asked<A> = Vec<(Party, u32, A)>;

#[derive(Serialize)]
pub(crate) struct Laying<'a> {
    book: &'a Asked<BookAct>,
    ground: &'a Asked<GroundAct>,
    ways: &'a Asked<WayAct>,
    asks: &'a Vec<(TownId, WareId, Ask)>,
    bids: &'a Vec<(TownId, WareId, Bid)>,
    orders: &'a Vec<board::Order>,
    calls: &'a Vec<Call>,
    tells: &'a Vec<Happening>,
}

#[derive(Deserialize)]
struct Laid {
    book: Asked<BookAct>,
    ground: Asked<GroundAct>,
    ways: Asked<WayAct>,
    asks: Vec<(TownId, WareId, Ask)>,
    bids: Vec<(TownId, WareId, Bid)>,
    orders: Vec<board::Order>,
    calls: Vec<Call>,
    tells: Vec<Happening>,
}

/// The fields of these two stand in the same order; that is what makes one the other.
#[derive(Serialize)]
struct Writing<'a> {
    seed: u64,
    day: Day,
    givens: &'a Givens,
    changed: &'a [Changed],
    land: Bytes,
    ways: Bytes,
    books: Bytes,
    board: Bytes,
    figures: Bytes,
    coin: Bytes,
    parts: Vec<Bytes>,
    calls: &'a [Call],
    carried: Vec<Laying<'a>>,
    heaps: &'a crate::leavings::Heaps,
    ledger: &'a crate::weighed::Ledger,
    before: &'a [Happening],
}

#[derive(Deserialize)]
struct Written {
    seed: u64,
    day: Day,
    givens: Givens,
    changed: Vec<Changed>,
    land: Bytes,
    ways: Bytes,
    books: Bytes,
    board: Bytes,
    figures: Bytes,
    coin: Bytes,
    parts: Vec<Bytes>,
    calls: Vec<Call>,
    carried: Vec<Laid>,
    heaps: crate::leavings::Heaps,
    ledger: crate::weighed::Ledger,
    before: Vec<Happening>,
}

/// What waits on the trays for tomorrow.
pub(crate) fn laying(w: &World) -> Vec<Laying<'_>> {
    w.carried.iter().map(|t| Laying { book: &t.book, ground: &t.ground, ways: &t.ways, asks: &t.asks, bids: &t.bids, orders: &t.orders, calls: &t.calls, tells: &t.tells }).collect()
}

pub(crate) fn keep_year(w: &World) -> Vec<u8> {
    let mut out = FORM.to_le_bytes().to_vec();
    out.append(&mut year(w));
    out
}

/// All of a year without the number of its form, which is no part of any history.
pub(crate) fn year(w: &World) -> Vec<u8> {
    let _step = watch!("a year kept");
    let land = || {
        let _step = watch!("a year kept/land");
        w.land.keep_year(&w.ground.land)
    };
    let ways = || {
        let _step = watch!("a year kept/ways");
        to_bytes(&w.ways)
    };
    let books = || {
        let _step = watch!("a year kept/books");
        to_bytes(&w.books)
    };
    let board = || {
        let _step = watch!("a year kept/board");
        to_bytes(&w.board)
    };
    let figures = || {
        let _step = watch!("a year kept/wares");
        to_bytes(&w.figures)
    };
    let parts = || {
        let _step = watch!("a year kept/parts");
        w.parts.keep()
    };
    let ((land, ways), ((books, board), (figures, parts))) =
        rayon::join(|| rayon::join(land, ways), || rayon::join(|| rayon::join(books, board), || rayon::join(figures, parts)));
    let writing = Writing {
        seed: w.seed,
        day: w.day,
        givens: &w.givens,
        changed: &w.changed,
        land: Bytes(land),
        ways: Bytes(ways),
        books: Bytes(books),
        board: Bytes(board),
        figures: Bytes(figures),
        coin: Bytes(to_bytes(&w.coin)),
        parts: parts.into_iter().map(Bytes).collect(),
        calls: &w.calls,
        carried: laying(w),
        heaps: &w.heaps,
        ledger: &w.ledger,
        before: &w.before,
    };
    to_bytes(&writing)
}

pub(crate) fn fetch_year(ground: &Arc<Ground>, bytes: &[u8]) -> Result<World, Unreadable> {
    let (form, bytes) = bytes.split_first_chunk::<4>().ok_or_else(|| Unreadable("nothing is there".to_string()))?;
    let form = u32::from_le_bytes(*form);
    if form != FORM {
        return Err(Unreadable(format!("it was kept in form {form}, and this program reads form {FORM}")));
    }
    let year: Written = from_bytes(bytes)?;
    if year.parts.len() != MANY {
        return Err(Unreadable(format!("{} parts were kept and there are {MANY}", year.parts.len())));
    }
    let parts: Vec<Vec<u8>> = year.parts.into_iter().map(|b| b.0).collect();
    let ((land, ways), ((books, board), (figures, parts))) = rayon::join(
        || rayon::join(|| Land::fetch_year(&ground.land, &year.land.0), || from_bytes::<Ways>(&year.ways.0)),
        || {
            rayon::join(
                || rayon::join(|| from_bytes::<Books>(&year.books.0), || from_bytes::<Board>(&year.board.0)),
                || rayon::join(|| from_bytes::<Figures>(&year.figures.0), || Parts::fetch(&parts)),
            )
        },
    );
    let mut facts = Arc::clone(&ground.facts);
    if !year.changed.is_empty() {
        let all = Arc::make_mut(&mut facts);
        for changed in &year.changed {
            changed.make(all);
        }
    }
    let mut world = World {
        seed: year.seed,
        day: year.day,
        facts,
        givens: year.givens,
        land: land?,
        ways: ways?,
        books: books?,
        board: board?,
        parts: parts?,
        calls: year.calls,
        carried: year
            .carried
            .into_iter()
            .map(|t| Tray { book: t.book, ground: t.ground, ways: t.ways, asks: t.asks, bids: t.bids, orders: t.orders, calls: t.calls, tells: t.tells })
            .collect(),
        ground: Arc::clone(ground),
        changed: year.changed,
        figures: figures?,
        coin: from_bytes::<Passed>(&year.coin.0)?,
        heaps: year.heaps,
        ledger: year.ledger,
        before: year.before,
        bench: Default::default(),
    };
    world.wake();
    Ok(world)
}

// ---------------------------------------------------------------- the whole

pub(crate) fn keep(w: &World) -> Vec<u8> {
    let (mut ground, mut year) = rayon::join(|| w.ground.keep(), || keep_year(w));
    let mut out = (ground.len() as u64).to_le_bytes().to_vec();
    out.append(&mut ground);
    out.append(&mut year);
    out
}

pub(crate) fn fetch(bytes: &[u8]) -> Result<World, Unreadable> {
    let short = || Unreadable("it breaks off".to_string());
    let (long, rest) = bytes.split_first_chunk::<8>().ok_or_else(short)?;
    let (ground, year) = rest.split_at_checked(u64::from_le_bytes(*long) as usize).ok_or_else(short)?;
    fetch_year(&Ground::fetch(ground)?, year)
}

impl World {
    /// Makes again whatever follows from the rest and is not kept.
    pub(crate) fn wake(&mut self) {
        self.board.look_over(&self.land);
        self.bench.crowd.read(&self.board.groups);
        let look = look!(self);
        self.bench.stalls.learn(&look);
        self.bench.stalls.write(&mut self.board.today);
    }
}
