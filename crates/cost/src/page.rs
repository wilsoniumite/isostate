//! The sheet of the day: what every town's sums have in common, kept while the day lasts.
//!
//! This crate has no memory, and still it is asked thousands of times a day what an hour
//! of digging costs in the same town. Two things keep that cheap.
//!
//! * **By the week, on the board.** What each good costs to make in a town is worked out
//!   once a week by [`crate::of_town`] and stands on the board like everything else. It is
//!   saved with the game, and all other sums read it there.
//! * **By the day, here.** What follows from the board without a choice (where a good that
//!   nobody sells here is fetched from, the wage of a trade that has none, what a wall
//!   costs) is worked out when somebody first asks and read by all others that day.
//!
//! The second is no memory in the sense that matters: throw a sheet away at any moment and
//! the same answers come out again. For that a sheet must never be read by anybody who is
//! looking at another board. Each is known by the days, the board's place and two pieces
//! of it that no other world shares, and it goes when any of them differ. As a last guard
//! a few of the busiest lines of the board are compared, since no market day leaves those
//! as they were.
//!
//! The recipes in flat lists ([`Packed`]) belong to the ground a region was cut from, and
//! go from one day's sheet to the next, for as long as nobody changes what a recipe takes or
//! a given that they were made with. Histories of one beginning share that ground and not
//! their changes, so each finds the lists that bear its own mark.

use crate::given::{FIRST_WAGE, LEARNING};
use crate::packed::Packed;
use crate::town::{Sheet, line, paid};
use base::*;
use board::{Board, Look, WareLine};
use land::Terrain;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock, PoisonError, Weak};
use ways::Reaching;

/// Sheets kept at once: one for each world that lives at the same time (two histories side
/// by side, and a handful to measure how far they part by themselves).
const KEPT: usize = 8;
/// How many towns have their busiest line watched.
const WATCHED: usize = 3;

static PAGES: Mutex<Vec<Arc<Page>>> = Mutex::new(Vec::new());

thread_local! {
    /// The sheet this thread used last, so that it need not ask the others.
    static OPEN: RefCell<Option<Rc<Arc<Page>>>> = const { RefCell::new(None) };
}

pub(crate) struct Page {
    day: Day,
    night: Day,
    board: usize,
    /// Held weakly: the rows can go, and their address is not given to anybody else.
    reach: Weak<Table<TractId, Reaching>>,
    terrain: Weak<Terrain>,
    givens: Givens,
    watched: Vec<(TownId, WareId, WareLine)>,

    pub packed: Arc<Packed>,
    /// What an hour of each trade is worth for its years of learning, beside common work.
    pub learnt: Vec<f64>,
    common: OnceLock<f64>,
    /// By trade: every town that has paid for an hour of it, and what.
    payers: Box<[OnceLock<Box<[(TownId, f64)]>>]>,
    sellers: Box<[OnceLock<Box<[(TownId, f64, bool)]>>]>,
    works_at: OnceLock<Vec<(SiteId, WorksId)>>,
    /// One for every town on the board, and one for places that are no town yet.
    towns: Box<[OnceLock<Box<Sheet>>]>,
}

/// The sheet for this look.
pub(crate) fn of(look: &Look) -> Rc<Arc<Page>> {
    OPEN.with(|open| {
        let mut open = open.borrow_mut();
        if let Some(page) = open.as_ref()
            && page.is_for(look)
        {
            return Rc::clone(page);
        }
        let page = Rc::new(shared(look));
        *open = Some(Rc::clone(&page));
        page
    })
}

fn shared(look: &Look) -> Arc<Page> {
    let mut pages = PAGES.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(page) = pages.iter().find(|p| p.is_for(look)) {
        return Arc::clone(page);
    }
    let same_ground = |p: &&Arc<Page>| std::ptr::eq(p.terrain.as_ptr(), Arc::as_ptr(&look.land.terrain)) && p.packed.fits(look.facts, look.givens);
    let packed = pages.iter().find(same_ground).map(|p| Arc::clone(&p.packed));
    let page = Arc::new(Page::new(look, packed.unwrap_or_else(|| Arc::new(Packed::of(look.facts, look.givens)))));
    // Yesterday's sheet of the same world.
    pages.retain(|p| p.board != page.board);
    if pages.len() >= KEPT {
        pages.remove(0);
    }
    pages.push(Arc::clone(&page));
    page
}

fn slots<T>(n: usize) -> Box<[OnceLock<T>]> {
    (0..n).map(|_| OnceLock::new()).collect()
}

fn place(board: &Board) -> usize {
    std::ptr::from_ref(board) as usize
}

impl Page {
    fn new(look: &Look, packed: Arc<Packed>) -> Page {
        let trades = look.facts.trades.rows();
        let years = |t: &facts::Trade| t.school_years + t.work_years;
        let least = trades.iter().map(years).fold(f64::INFINITY, f64::min);
        let a_year = 1.0 + look.given(&LEARNING);
        Page {
            day: look.day,
            night: look.board.day,
            board: place(look.board),
            reach: Arc::downgrade(&look.board.reach),
            terrain: Arc::downgrade(&look.land.terrain),
            givens: look.givens.clone(),
            watched: watch(look),
            packed,
            learnt: trades.iter().map(|t| maths::pow(a_year, years(t) - least)).collect(),
            common: OnceLock::new(),
            payers: slots(trades.len()),
            sellers: slots(look.facts.goods.len()),
            works_at: OnceLock::new(),
            towns: slots(look.board.towns.len() + 1),
        }
    }

    fn is_for(&self, look: &Look) -> bool {
        self.board == place(look.board)
            && self.day == look.day
            && self.night == look.board.day
            && std::ptr::eq(self.reach.as_ptr(), Arc::as_ptr(&look.board.reach))
            && std::ptr::eq(self.terrain.as_ptr(), Arc::as_ptr(&look.land.terrain))
            && self.towns.len() == look.board.towns.len() + 1
            && self.sellers.len() == look.facts.goods.len()
            && self.givens == *look.givens
            && self.watched.iter().all(|(town, ware, was)| line(look, *town, *ware) == Some(was))
    }

    pub fn sheet(&self, look: &Look, town: TownId) -> &Sheet {
        let row = town.index().min(self.towns.len() - 1);
        self.towns[row].get_or_init(|| Box::new(Sheet::new(look, town, self)))
    }

    /// Every town where a good can be had, at what, and whether anybody bought it at the last
    /// market: whoever stands there with it and found no buyer sells it too.
    pub fn sellers(&self, look: &Look, good: GoodId) -> &[(TownId, f64, bool)] {
        self.sellers[good.index()].get_or_init(|| {
            let ware = look.facts.find.good_ware[good];
            look.board
                .towns_alive()
                .filter_map(|(town, _)| {
                    let line = line(look, town, ware)?;
                    Some((town, line.price.or(line.next)?.to_f64(), line.price.is_some()))
                })
                .collect()
        })
    }

    /// Every town where somebody was paid for an hour of a trade, and how much.
    pub fn payers(&self, look: &Look, trade: TradeId) -> &[(TownId, f64)] {
        self.payers[trade.index()].get_or_init(|| look.board.towns_alive().filter_map(|(town, _)| Some((town, paid(look, town, trade)?))).collect())
    }

    /// An hour of common work where nobody anywhere was ever paid for carrying: what the
    /// trade that is learnt soonest is paid, less what the learning is worth, as the mean of
    /// the towns by their people. The first wage of all where nobody was ever paid.
    pub fn common(&self, look: &Look) -> f64 {
        *self.common.get_or_init(|| {
            let mut trades: Vec<TradeId> = look.facts.trades.ids().collect();
            trades.sort_by(|a, b| self.learnt[a.index()].total_cmp(&self.learnt[b.index()]).then(a.cmp(b)));
            for trade in trades {
                let (mut sum, mut people) = (0.0, 0.0);
                for (town, wage) in self.payers(look, trade) {
                    let n = look.board.towns[*town].everybody().max(1) as f64;
                    sum += wage * n;
                    people += n;
                }
                if people > 0.0 {
                    return sum / people / self.learnt[trade.index()];
                }
            }
            look.given(&FIRST_WAGE)
        })
    }

    /// The works that stands on a site.
    pub fn works_at(&self, look: &Look, site: SiteId) -> Option<WorksId> {
        let list = self.works_at.get_or_init(|| {
            let mut list: Vec<(SiteId, WorksId)> = look.board.works.iter().filter_map(|(id, w)| Some((w.site?, id))).collect();
            list.sort_unstable();
            list
        });
        // The last one, if a new works took over the site of an old one.
        let end = list.partition_point(|l| l.0 <= site);
        list[..end].last().filter(|l| l.0 == site).map(|l| l.1)
    }
}

/// The most sold ware in each of the largest towns, as it stands on the board now.
fn watch(look: &Look) -> Vec<(TownId, WareId, WareLine)> {
    let mut towns: Vec<(TownId, u32)> = look.board.towns_alive().map(|(id, t)| (id, t.people)).collect();
    towns.sort_unstable_by_key(|t| (std::cmp::Reverse(t.1), t.0));
    towns
        .into_iter()
        .take(WATCHED)
        .filter_map(|(town, _)| {
            let ware = look.facts.wares.ids().max_by_key(|w| (line(look, town, *w).map(|l| l.sold), std::cmp::Reverse(*w)))?;
            Some((town, ware, *line(look, town, ware)?))
        })
        .collect()
}

/// Numbers worked out when first asked for, each a cost and the part of it that is the way.
/// Two threads that ask at the same moment both work it out and write the same.
pub(crate) struct Slots(Box<[AtomicU64]>);

impl Slots {
    /// A pair of things that are no numbers.
    const EMPTY: u64 = u64::MAX;

    pub fn new(n: usize) -> Slots {
        Slots((0..n).map(|_| AtomicU64::new(Self::EMPTY)).collect())
    }

    pub fn get(&self, at: usize, work_out: impl FnOnce() -> (f64, f64)) -> (f64, f64) {
        let slot = &self.0[at];
        let mut bits = slot.load(Ordering::Relaxed);
        if bits == Self::EMPTY {
            let (a, b) = work_out();
            bits = ((a as f32).to_bits() as u64) << 32 | (b as f32).to_bits() as u64;
            slot.store(bits, Ordering::Relaxed);
        }
        (f32::from_bits((bits >> 32) as u32) as f64, f32::from_bits(bits as u32) as f64)
    }
}
