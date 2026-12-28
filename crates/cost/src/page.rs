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
use board::{Board, Look, WareLine, WorksState};
use facts::{Medium, Travels};
use land::Terrain;
use rayon::prelude::*;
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
    /// Hours a day of one hand ([`crate::a_whole_hand`]).
    pub hand: f64,
    /// What an hour of each trade is worth for its years of learning, beside common work.
    pub learnt: Vec<f64>,
    common: OnceLock<f64>,
    /// By trade every town that has paid for an hour of it, by good every town where it can be
    /// had, and at what.
    towns_by_ware: OnceLock<Lists>,
    works_at: OnceLock<Vec<(SiteId, WorksId)>>,
    /// What is made in which town by a works that stands, whether it is at work today or cold;
    /// and what its villages dig.
    done: OnceLock<(Vec<Vec<RecipeId>>, Vec<Vec<GoodId>>)>,
    /// Whether a pipe stands anywhere, and whether a wire does.
    led: [OnceLock<bool>; 2],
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

/// A town that can say what an hour of a trade costs, and how much that is.
type Payer = (TownId, f64);
/// A town where a good can be had, at what, and whether anybody bought it there.
type Seller = (TownId, f64, bool);
/// A town over an ore, what a measure of it would cost to dig there, and whether it is sold there.
type Digger = (TownId, f64, bool);

/// What was paid in a town for an hour of each trade, what each good can be had for, and what lies
/// in its ground.
struct Rows { payers: Vec<(u32, Payer)>, sellers: Vec<(u32, Seller)>, diggers: Vec<(u32, Digger)> }

impl Rows {
    fn of(look: &Look, town: TownId, hand: f64) -> Rows {
        let facts = look.facts;
        let sells = |g: GoodId| {
            let line = line(look, town, facts.find.good_ware[g])?;
            Some((g.0, (town, line.price.and(line.going).or(line.price).or(line.next)?.to_f64(), line.price.is_some())))
        };
        let costs = crate::town::costs(look, town);
        let digs = |g: GoodId| {
            let c = costs.get(g.index())?;
            facts.recipes[c.recipe?].digs?;
            Some((g.0, (town, c.cost?.to_f64(), false)))
        };
        let sellers: Vec<(u32, Seller)> = facts.goods.ids().filter_map(sells).collect();
        let sold = |g: u32| sellers.binary_search_by_key(&g, |s| s.0).is_ok();
        let diggers = facts.goods.ids().filter_map(digs).map(|(g, (town, cost, _))| (g, (town, cost, sold(g)))).collect();
        Rows {
            diggers,
            payers: facts.trades.ids().filter_map(|t| Some((t.0, (town, paid(look, town, hand, t)?)))).collect(),
            sellers,
        }
    }
}

struct Lists { payers: ByWare<Payer>, sellers: ByWare<Seller>, diggers: ByWare<Digger> }

impl Lists {
    fn of(look: &Look, rows: Vec<Rows>) -> Lists {
        Lists {
            payers: ByWare::of(look.facts.trades.len(), (TownId(0), 0.0), || rows.iter().flat_map(|r| &r.payers)),
            sellers: ByWare::of(look.facts.goods.len(), (TownId(0), 0.0, false), || rows.iter().flat_map(|r| &r.sellers)),
            diggers: ByWare::of(look.facts.goods.len(), (TownId(0), 0.0, false), || rows.iter().flat_map(|r| &r.diggers)),
        }
    }
}

/// For each trade or good its towns, in the order of their ids, one list behind the other.
struct ByWare<T> { from: Vec<u32>, towns: Vec<T> }

impl<T: Copy> ByWare<T> {
    /// `rows` are in the order of the towns. `none` holds the places until they are filled.
    fn of<'r, R: Iterator<Item = &'r (u32, T)>>(many: usize, none: T, rows: impl Fn() -> R) -> ByWare<T>
    where
        T: 'r,
    {
        let mut from = vec![0u32; many + 1];
        for r in rows() { from[r.0 as usize + 1] += 1; }
        for n in 0..many { from[n + 1] += from[n]; }
        let mut next = from.clone();
        let mut towns = vec![none; from[many] as usize];
        for (which, town) in rows() {
            let at = &mut next[*which as usize];
            towns[*at as usize] = *town;
            *at += 1;
        }
        ByWare { from, towns }
    }
    fn of_one(&self, which: usize) -> &[T] { &self.towns[self.from[which] as usize..self.from[which + 1] as usize] }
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
            hand: crate::a_whole_hand(look.givens, look.board),
            learnt: trades.iter().map(|t| maths::pow(a_year, years(t) - least)).collect(),
            common: OnceLock::new(),
            towns_by_ware: OnceLock::new(),
            works_at: OnceLock::new(),
            done: OnceLock::new(),
            led: Default::default(),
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
            && self.packed.built_of.len() == look.facts.goods.len()
            && self.givens == *look.givens
            && self.watched.iter().all(|(town, ware, was)| line(look, *town, *ware) == Some(was))
    }

    /// Has anybody ever sold anything? Not on the first morning.
    pub fn has_traded(&self, look: &Look) -> bool { !self.towns_by_ware(look).sellers.towns.is_empty() }

    /// What the works of a town do, those that are at work and those that stand cold; and what its
    /// villages dig for themselves.
    pub fn done_in(&self, look: &Look, town: TownId) -> (&[RecipeId], &[GoodId]) {
        let (made, dug) = self.done.get_or_init(|| {
            let towns = look.board.towns.len();
            let (mut made, mut dug) = (vec![Vec::new(); towns], vec![Vec::new(); towns]);
            for (_, w) in look.board.works.iter().filter(|(_, w)| matches!(w.state, WorksState::Running | WorksState::Slack | WorksState::Cold)) {
                if let Some(list) = made.get_mut(w.town.index()) { list.extend(w.makes.iter().map(|m| m.recipe)); }
            }
            for c in &look.board.commons {
                let good = look.land.beds.get(c.bed).and_then(|b| look.facts.ores.get(b.bed.ore)).map(|o| o.good);
                if let (Some(good), Some(list)) = (good, dug.get_mut(c.town.index())) { list.push(good); }
            }
            made.iter_mut().for_each(|l: &mut Vec<RecipeId>| { l.sort_unstable(); l.dedup(); });
            (made, dug)
        });
        (made.get(town.index()).map_or(&[], |l| l), dug.get(town.index()).map_or(&[], |l| l))
    }

    pub fn sheet(&self, look: &Look, town: TownId) -> &Sheet {
        let row = town.index().min(self.towns.len() - 1);
        self.towns[row].get_or_init(|| Box::new(Sheet::new(look, town, self)))
    }

    /// Every town where a good can be had, at what, and whether anybody bought it at the last
    /// market: whoever stands there with it and found no buyer sells it too.
    pub fn sellers(&self, look: &Look, good: GoodId) -> &[Seller] {
        self.towns_by_ware(look).sellers.of_one(good.index())
    }

    /// Every town with an ore in its ground, what a measure of it would cost to dig, by that town's page
    /// of last week, and whether anybody sells it there.
    pub fn diggers(&self, look: &Look, good: GoodId) -> &[Digger] {
        self.towns_by_ware(look).diggers.of_one(good.index())
    }

    /// All lists are made in one go. The page of wares is long and has a row for each town, so
    /// it is read town by town and not once from top to bottom for each ware.
    fn towns_by_ware(&self, look: &Look) -> &Lists {
        self.towns_by_ware.get_or_init(|| Lists::of(look, look.board.towns_alive().map(|(town, _)| Rows::of(look, town, self.hand)).collect()))
    }

    /// Makes these lists before anybody asks. Whoever asks first would otherwise make them
    /// alone, while all others wait for them.
    pub fn make_ready(&self, look: &Look) {
        if self.towns_by_ware.get().is_none() {
            let towns: Vec<TownId> = look.board.towns_alive().map(|t| t.0).collect();
            let rows = towns.par_iter().map(|town| Rows::of(look, *town, self.hand)).collect();
            self.towns_by_ware.get_or_init(|| Lists::of(look, rows));
        }
    }

    /// Every town that can say what an hour of a trade costs, and how much that is.
    pub fn payers(&self, look: &Look, trade: TradeId) -> &[Payer] {
        self.towns_by_ware(look).payers.of_one(trade.index())
    }

    /// An hour of common work where no town can say what carrying costs: what the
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

    /// Is there any way at all for what goes by pipe or by wire?
    pub fn is_led(&self, look: &Look, travels: Travels) -> bool {
        let (slot, medium) = if travels == Travels::Wire { (&self.led[1], Medium::Wire) } else { (&self.led[0], Medium::Pipe) };
        *slot.get_or_init(|| look.ways.links.rows().iter().any(|l| l.closed.is_none() && look.facts.way_kinds.get(l.kind).is_some_and(|k| k.medium == medium)))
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
