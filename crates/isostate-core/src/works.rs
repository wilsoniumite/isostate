//! A life cycle for works (`docs/rules/works.md`).
//!
//! A works has a life:
//!
//! - A. it has finished building when under `built_share` of its capacity is
//!   still on order, so a works that earns its keep can grow every year;
//! - B. it takes land by its hands (`hands_per_cell` fill a cell), grows where it
//!   stands until it would take `cell_limit` of the cell, and after that opens a
//!   sister works the size of the growth it was refused, on a neighbouring cell
//!   with room;
//! - C. entry counts the merchant's spread, so the return a site promises is
//!   the return a works there gets;
//! - D. each trade in each town has a year's room for new capacity, a share
//!   `year_room` of the town's monthly trade in the good: the works already
//!   there take it first, the best earners at the head of the queue, and a new
//!   works takes what is left;
//! - E. a growing family branch extends a works it has before it founds another;
//! - F. hands walk to work: labour per unit rises by `walk` for each unit of
//!   path cost between the works and its market, so light trades stand in and
//!   by the town and only what is tied to coal or clay stays out on it.
//!
//! - G. the works a game starts with stand on cells of their own, not up to six
//!   of a trade on the one best cell (`first_sites`, in `sim::seed_firms`);
//! - H. a works keeps back what its order still costs before it pays a dividend
//!   (`kept_for_order`, read in `econ::step_month`);
//! - I. the ground a works takes is by its method: each hand of
//!   its plant takes the method's square metres where the content gives
//!   history's number (`Content::m_ground`, methods that cannot stand before
//!   1901), fewer hands as it grows more productive, and a works keeps the
//!   ground it holds while its hands leave until it needs under `keep` of it
//!   (`ground_need`, `settle_ground`). The methods of 1750 to 1900 keep
//!   today's 2,000 square metres a hand, history's number written beside it.
//! - J. the works of a street live in the blocks of houses: a
//!   method whose site is floor (history's ground a hand at most `block_m2`)
//!   and whose good is sold where it is made, to the households round it (a
//!   good they buy for a need, carted at `block_weight` or more or not at all),
//!   takes no ground of its own on a town's cells: its ground is floor let in
//!   the blocks (`State::cell_floor`, `floor_in_books`), and on the squares it
//!   holds none (`squares::Table::floor`). Shops, offices, care and the
//!   builders. A works of a method by history's number (part I) is held by
//!   the ground it can get and pay for, not by `cell_limit`.
//!
//! - K. each works is reviewed in its own month (src/by_month.rs).
//!
//! Nothing here pays or charges anyone outside the purses `econ::money_total`
//! counts: an order is paid from the works' cash, its backers' or its family's,
//! and the land a works grows onto is rented at the cell's rent that year.

use serde::{Deserialize, Serialize};

use crate::content::Content;
use crate::families;
use crate::firms;
use crate::mat::Mat;
use crate::params::Params;
use crate::state::{Event, State};

/// The numbers of the life cycle. Each lettered part has its own number, so
/// `--set works.walk=0` (say) measures the rest without it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct WorksParams {
    /// A. A works has finished building when less than this share of its capacity
    /// (built and on order) is still on order. 0: any open order counts, as in the port.
    pub built_share: f64,
    /// B. Hands that fill a cell: a works of capacity K takes `K * labor / hands_per_cell`
    /// of its cell. 0: land by size, a quarter of a cell at the usual size, as in the port.
    pub hands_per_cell: f64,
    /// B. A works grows where it stands until it would take this much of its cell.
    pub cell_limit: f64,
    /// D. The capacity one trade in one town may add in a year, as a share of the
    /// town's monthly trade in the good (never less than one smallest works). 0: no limit.
    pub year_room: f64,
    /// D. The most of a year's room one works' growth may take.
    pub room_share: f64,
    /// D. A new works is sized at this share of the town's monthly trade in the good,
    /// within the room left and the cell (never below the smallest works). 0: the
    /// port's size, doubled where the promise is high.
    pub entry_share: f64,
    /// F. Labour per unit rises by this for each unit of path cost from the works
    /// to its market. 0: hands cost the same anywhere.
    pub walk: f64,
    /// I. A works gives ground back once what its plant needs falls under this
    /// share of what it holds, and then gives back down to what it needs.
    pub keep: f64,
    /// J. The most ground a hand (history's number, `Content::m_ground` or
    /// `m_ground_history`) a method of the blocks may take: the content's 65
    /// for shops, offices and warehouses together.
    pub block_m2: f64,
    /// J. A good is sold where it is made when it is not carted between towns
    /// or is carted at this weight or more (services, at 4).
    pub block_weight: f64,
    /// An order for capacity needs every part of the method's plant bill.
    /// Off, each delivery builds its share of the remaining money value.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub plant_parts: bool,
    /// Require the method's minimum capacity at a new site. For these
    /// methods every part is needed, even with plant_parts off. Fixed at
    /// the start because it affects the works a town can inherit.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub whole_plant: bool,
    /// L. A step whose hands at its least size (`least_hands`) are fewer than
    /// this is counted: the town's shops of it on one cell are one record that
    /// keeps their number (`State::f_shops`), and a new shop there joins it.
    /// The computer's number, not the story's: the same trade counted and
    /// played one by one must come out the same (`tests/works_counted.rs`).
    /// 0: every works is named and played by itself.
    pub counted_hands: f64,
}

impl crate::params::Rule for WorksParams {
    const AT_START: crate::params::AtStart = crate::params::AtStart::These(&["whole_plant"]);
}

impl Default for WorksParams {
    /// The game's numbers.
    fn default() -> WorksParams {
        WorksParams {
            built_share: 0.05,
            hands_per_cell: 2000.0,
            cell_limit: 0.8,
            year_room: 0.15,
            room_share: 0.34,
            entry_share: 0.10,
            walk: 0.02,
            keep: 0.8,
            block_m2: 65.0,
            block_weight: 4.0,
            plant_parts: false,
            whole_plant: false,
            counted_hands: 20.0,
        }
    }
}

impl WorksParams {
    /// The game's life cycle.
    pub fn game() -> WorksParams {
        WorksParams::default()
    }
}

/// The steps of a works, in the order its goods pass through them
/// (docs/designs/works.md, W1). A step is one way of making something: a
/// method of the content. Every works holds one step today; the yard that
/// hands goods from one step to the next comes with W5, and the list is kept
/// apart from the methods so that every read of a works' method and of its
/// output already goes through [`State::method`] and [`State::output`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Steps {
    /// The first step, held in place so that a works of one step asks for no
    /// list of its own.
    pub(crate) first: usize,
    /// The steps after the first, in order: none today.
    pub(crate) more: Vec<usize>,
}

impl Steps {
    /// A works of the one step `m`.
    pub fn one(m: usize) -> Steps {
        Steps { first: m, more: Vec::new() }
    }

    /// The steps `list` in order; none where the list is empty.
    pub fn of(list: &[usize]) -> Option<Steps> {
        let (&first, more) = list.split_first()?;
        Some(Steps { first, more: more.to_vec() })
    }

    /// The steps in order.
    pub fn iter(&self) -> impl Iterator<Item = usize> + '_ {
        std::iter::once(self.first).chain(self.more.iter().copied())
    }

    /// How many steps there are.
    pub fn len(&self) -> usize {
        1 + self.more.len()
    }

    /// Never: a works has at least one step.
    pub fn is_empty(&self) -> bool {
        false
    }

    /// The step whose good names the works: the last, whose output leaves
    /// the yard.
    pub fn last(&self) -> usize {
        self.more.last().copied().unwrap_or(self.first)
    }
}

impl State {
    /// The method of works `f`: the step whose good names it and that the
    /// market, the books and the pictures read (its last; its one today).
    pub fn method(&self, f: usize) -> usize {
        self.f_steps[f].last()
    }

    /// The good works `f` is known by: the named output of [`State::method`].
    pub fn output(&self, C: &Content, f: usize) -> usize {
        C.method_out[self.method(f)]
    }
}

// ---------------------------------------------------------------- L. shops are counted

/// The hands a works of method `m` has at its least size: the content's `K0`
/// (which matter's export writes as the least works of the row's plant bill,
/// `plant_bills.rs` `least`, where a source names one, and otherwise as the
/// usual size: `isostate-matter` `export::plant`) times its hands a unit at
/// that size and at a skill of one (`econ::unit_factors`).
pub fn least_hands(C: &Content, m: usize) -> f64 {
    let K0 = C.m_K0[m];
    K0 * crate::econ::unit_factors(C, crate::care::method(C), m, K0, 1.0).2
}

/// L. Whether method `m` is counted: its shops on a cell are one record.
pub fn counted(C: &Content, P: &Params, m: usize) -> bool {
    P.works.counted_hands > 0.0 && least_hands(C, m) < P.works.counted_hands
}

impl State {
    /// The shops works `f` stands for: one for a named works, as many as have
    /// joined it for a counted one (`works::join`).
    pub fn shops(&self, f: usize) -> f64 {
        self.f_shops.get(f).copied().unwrap_or(1.0).max(1.0)
    }

    /// The capacity of one of works `f`'s shops: the size its running costs
    /// are reckoned at (`econ::unit_factors`). The shops that joined it count
    /// at the size they are building (`f_joined`), so that a shop on order
    /// does not make the others look small.
    pub fn shop_K(&self, f: usize) -> f64 {
        (self.f_K[f] + self.f_joined.get(f).copied().unwrap_or(0.0)) / self.shops(f)
    }
}

/// Whether works `f` is a counted one: of a counted step, and its town's (a
/// family's works are named).
pub fn is_counted(st: &State, C: &Content, P: &Params, f: usize) -> bool {
    counted(C, P, st.method(f)) && st.f_owner.get(f).is_none_or(|&o| o < 0)
}

/// L. `share` of counted works `f`'s shops close, a whole number of them and
/// at least one: their capacity, what they had on order and their part of the
/// cash go (the cash to the works' holders, `owners::pay_out`), and the
/// ground they held is given back at the year's settling (`settle_ground`).
/// False, and nothing done, where that would be every shop: the works closes.
pub fn close_shops(st: &mut State, C: &Content, P: &Params, f: usize, share: f64) -> bool {
    let n = st.shops(f);
    let k = (n * share).round().max(1.0);
    if k >= n {
        return false;
    }
    let keep = 1.0 - k / n;
    let _ = C;
    st.f_K[f] *= keep;
    st.f_order_K[f] *= keep;
    st.f_order.row_mut(f).iter_mut().for_each(|v| *v *= keep);
    if let Some(j) = st.f_joined.get_mut(f) {
        *j *= keep;
    }
    st.f_labor[f] *= keep;
    if st.f_cash[f] > 0.0 {
        let out = st.f_cash[f] * (1.0 - keep);
        st.f_cash[f] -= out;
        crate::owners::pay_out(st, P, f, out);
    }
    st.f_shops[f] = n - k;
    true
}

/// The counted records open now, by town, method and cell: where a new shop of
/// a counted trade joins the shops already there. Only the town's own
/// (no family holds them) take shops in.
#[derive(Default)]
pub struct Pools(std::collections::BTreeMap<(usize, usize, usize), usize>);

impl Pools {
    pub fn new(st: &State, C: &Content, P: &Params) -> Pools {
        let mut by = std::collections::BTreeMap::new();
        if P.works.counted_hands <= 0.0 {
            return Pools(by);
        }
        let counted: Vec<bool> = (0..C.M).map(|m| counted(C, P, m)).collect();
        for f in 0..st.F_count {
            if st.f_alive[f] && counted[st.method(f)] && st.f_owner.get(f).is_none_or(|&o| o < 0) {
                by.entry((st.f_town[f], st.method(f), st.f_cell[f])).or_insert(f);
            }
        }
        Pools(by)
    }

    /// The record that shops of method `m` in town `i` on cell `c` join.
    pub fn at(&self, i: usize, m: usize, c: usize) -> Option<usize> {
        self.0.get(&(i, m, c)).copied()
    }

    /// A counted record opened in the pass.
    pub fn opened(&mut self, st: &State, C: &Content, P: &Params, f: usize) {
        if counted(C, P, st.method(f)) && st.f_owner.get(f).is_none_or(|&o| o < 0) {
            self.0.entry((st.f_town[f], st.method(f), st.f_cell[f])).or_insert(f);
        }
    }
}

/// L. A new shop of capacity `K` joins counted works `f`: its plant is
/// ordered as the works' own growth is (`ordered`), `cash` goes into the
/// works' cash and `paid` is what each holder paid in (`owners::paid_in`).
pub fn join(st: &mut State, C: &Content, P: &Params, f: usize, K: f64, cash: f64, paid: [f64; 4]) {
    let m = st.method(f);
    crate::owners::paid_in(st, C, P, f, paid);
    st.f_cash[f] += cash;
    for g in 0..C.G {
        st.f_order[(f, g)] += K * C.m_cap[(m, g)];
    }
    st.f_order_K[f] += K;
    ordered(st, C, P, f, K);
    st.f_shops[f] = st.shops(f) + 1.0;
    st.f_joined[f] += K;
    // the new shop has lost no years
    st.f_loss_years[f] = 0;
}

/// The capacity works `f` has on order for its own shops: its order less what
/// the shops that joined it still build (`join`), which is built for them and
/// does not make the rest wait (`building`).
pub fn own_order(st: &State, f: usize) -> f64 {
    (st.f_order_K[f] - st.f_joined.get(f).copied().unwrap_or(0.0)).max(0.0)
}

/// Works `f`'s order fell from `before` to what it is now (`econ`, as plant
/// arrives): the shops that joined it built their part of what arrived, in
/// proportion to what they had on order.
pub fn built(st: &mut State, f: usize, before: f64) {
    if let Some(j) = st.f_joined.get_mut(f) {
        if *j > 0.0 {
            *j = if before > 0.0 { (*j * st.f_order_K[f] / before).min(st.f_order_K[f]).max(0.0) } else { 0.0 };
        }
    }
}

/// Square metres of a cell of two kilometres.
pub const CELL_M2: f64 = 4.0e6;

/// The state's two tables, sized once the run knows its towns and methods
/// (`sim::init_before_firms`).
pub fn init(st: &mut State, C: &Content, P: &Params) {
    st.works_added = Mat::zeros(st.T_max, C.M);
    // no works stands yet when a run starts; a state that takes the life cycle
    // up part-way (`new_year` calls this then) has works already on their land,
    // and their leases cover it
    st.works_lease = (0..st.f_alive.len()).map(|f| if st.f_alive[f] { land_held(st, C, P, f) } else { 0.0 }).collect();
    if st.works_hands.len() != st.f_alive.len() {
        st.works_hands.resize(st.f_alive.len(), 1.0);
    }
    st.works_floor.resize(st.f_alive.len(), false);
    st.cell_floor.resize(st.N, 0.0);
}

// ---------------------------------------------------------------- B. land

/// The share of a cell a works of capacity K takes. This is the one place that
/// says how much land a works needs: the rent bid, the cell's built share, the
/// size limit and the room a newcomer looks for all come from it.
pub fn land_take(C: &Content, P: &Params, m: usize, K: f64) -> f64 {
    let w = &P.works;
    if w.hands_per_cell > 0.0 {
        // by its hands at the method's book labour: a smithy of five men takes a
        // yard, a mill of a thousand hands half a cell
        K * C.m_labor[m] / hands_a_cell(C, P, m)
    } else {
        K / (P.footprint_K_mult * C.m_K0[m])
    }
}

/// I. Whether method m takes ground by history's number (`Content::m_ground`)
/// and keeps it while its hands leave. A method whose content gives no number,
/// or whose books keep today's while history's waits (`m_ground_history`), does
/// not: it takes 2,000 square metres a hand as before.
pub fn by_method(C: &Content, m: usize) -> bool {
    C.m_ground.get(m).is_some_and(|&g| g > 0.0)
        && C.m_ground_history.get(m).is_none_or(|&h| h <= 0.0)
}

/// J. Whether method m is one of the works of a street, which live in the
/// blocks of houses: its site is floor (history's ground a hand, the
/// content's `ground` or, where the books keep today's, `ground_history`, at
/// most `block_m2`) and its good is sold where it is made, to the households
/// round it (they buy it for a need, and it is not carted between towns or is
/// carted at `block_weight` or more). By the content of today: the shops and
/// trades, the emporium, the offices, care, and the builders (the masons,
/// carpenters, bricklayers, contractors and steel-frame builders, whose work
/// is on others' ground). Not a handloom (cloth is light to cart), a smithy
/// (tools), a brewhouse (beer) or a mill. The squares put every such works on
/// a town's cells into the blocks (`squares::Table::floor`); the books only
/// those whose ground is by history's number (`floor_in_books`).
pub fn in_blocks(C: &Content, P: &Params, m: usize) -> bool {
    let w = &P.works;
    let history = match C.m_ground_history.get(m) {
        Some(&h) if h > 0.0 => h,
        _ => C.m_ground.get(m).copied().unwrap_or(0.0),
    };
    let g = C.method_out[m];
    let for_a_need = (0..C.S).any(|s| C.props[(g, s)] > 0.0);
    let sold_here = !C.traded.get(g).copied().unwrap_or(true) || C.weight[g] >= w.block_weight;
    history > 0.0 && history <= w.block_m2 && for_a_need && sold_here
}

/// J. Whether the books let works of method m floor in the blocks on a town's
/// cells: a method of the blocks (`in_blocks`) whose ground is by history's
/// number (`by_method`): the offices, care and the steel-frame builders, none
/// found before 1901. The shops and trades, the emporium and the old builders
/// keep their yards in the books, at today's 2,000 square metres a hand, with
/// the rest of the methods of 1750 to 1900, until the old towns are laid out
/// anew; the squares put them in the blocks already.
pub fn floor_in_books(C: &Content, P: &Params, m: usize) -> bool {
    by_method(C, m) && in_blocks(C, P, m)
}

/// J. The share of its cell that works f's ground counts in: the floor let in
/// the cell's blocks where it is such a works on a town's cell (`State::works_floor`),
/// the works' yards (`cell_K_share`) otherwise.
pub fn ground_mut(st: &mut State, f: usize) -> &mut f64 {
    let c = st.f_cell[f];
    if st.works_floor.get(f).copied().unwrap_or(false) { &mut st.cell_floor[c] } else { &mut st.cell_K_share[c] }
}

/// J. Where a works opened on `cell` keeps its ground: floor in the blocks
/// where its method lets floor in the books and the cell is a town's.
pub fn opened_on_floor(st: &mut State, C: &Content, P: &Params, f: usize) {
    if f < st.works_floor.len() {
        st.works_floor[f] = floor_in_books(C, P, st.method(f)) && st.urban.get(st.f_cell[f]).copied().unwrap_or(false);
    }
}

/// The hands of method m's plant that fill a cell: `hands_per_cell`, or with
/// the ground by method a cell over the method's square metres a hand.
pub fn hands_a_cell(C: &Content, P: &Params, m: usize) -> f64 {
    if by_method(C, m) { CELL_M2 / C.m_ground[m] } else { P.works.hands_per_cell }
}

/// The share of its cell works f holds. Under the port that is its built
/// capacity alone. Here the ground is taken when the building starts, so
/// capacity on order counts too: the works pays rent on it from that day, and
/// nobody else can plan on the same yard meanwhile. With the ground by method
/// (I) a works of such a method holds what it leases, which it keeps while
/// its hands leave (`give_back`), and never less than its plant needs.
pub fn land_held(st: &State, C: &Content, P: &Params, f: usize) -> f64 {
    let need = ground_need(st, C, P, f);
    match st.works_lease.get(f) {
        Some(&lease) if by_method(C, st.method(f)) => need.max(lease),
        _ => need,
    }
}

/// The ground works f's plant needs now. For a method that keeps today's
/// books, `land_take` of its capacity. For a method that takes
/// ground by history's number (I), the ground of its hands at full work: its
/// plant's hands at the method's book labour, fewer as the works' productivity
/// rises (a works twice as productive does the book's work with half the
/// hands), and never more than the book's.
pub fn ground_need(st: &State, C: &Content, P: &Params, f: usize) -> f64 {
    let K = st.f_K[f] + st.f_order_K[f];
    let m = st.method(f);
    let book = land_take(C, P, m, K);
    if by_method(C, m) {
        book * machines_factor(st, f) / st.f_prod[f].max(1.0)
    } else {
        book * hands_kept(st, f)
    }
}

/// Works f's hands a unit over its hands a unit by hand: less than 1 where
/// machines do some of their tasks (`tasks::works_month`), 1 where none do,
/// and so in every year before the first machine for a task is found.
fn machines_factor(st: &State, f: usize) -> f64 {
    st.tasks.f_factor.get(f).copied().unwrap_or(1.0).min(1.0)
}

/// I. The share of its plant's hands works f of a method that keeps today's
/// books holds ground for (`State::works_hands`): 1 until machines take some of
/// their tasks.
pub fn hands_kept(st: &State, f: usize) -> f64 {
    st.works_hands.get(f).copied().unwrap_or(1.0)
}

/// I. Once a year, before the review, each works settles the ground it holds
/// with what its hands at work need now. Buildings do not vanish in a month: a
/// works whose hands leave keeps its sheds and pays for them, and only one
/// that has lost a fifth of its hands lets the ground go, back down to what
/// they need, its rent falling with it. One whose hands need more takes it at
/// the cell's rent (`lease_more`).
///
/// A works of a method by history's number holds the ground of its plant's
/// hands at full work, at its productivity and less what machines do of their
/// tasks (`ground_need`), and settles its lease with that. A works of a method
/// that keeps today's books holds 2,000 square metres a hand of its plant, as
/// before, less the hands machines took: its share of hands kept
/// (`State::works_hands`) follows the machines' cut a fifth at a time. No
/// machine for a task stands before 1901, so in the years to 1900 the share is
/// 1 and such a works holds what it held before this rule.
pub fn settle_ground(st: &mut State, C: &Content, P: &Params) {
    if st.works_lease.len() != st.f_alive.len() {
        return;
    }
    if st.works_hands.len() != st.f_alive.len() {
        st.works_hands.resize(st.f_alive.len(), 1.0);
    }
    for f in 0..st.F_count {
        if !st.f_alive[f] {
            continue;
        }
        let m = st.method(f);
        let c = st.f_cell[f];
        let lease = st.works_lease[f];
        if by_method(C, m) {
            // J. a works of the blocks whose cell joined its town or left it
            // since last year moves its ground between the floor let in the
            // blocks and the yards
            if f < st.works_floor.len() {
                let now = floor_in_books(C, P, m) && st.urban[c];
                if now != st.works_floor[f] {
                    let held = land_held(st, C, P, f);
                    let from = ground_mut(st, f);
                    *from = (*from - held).max(0.0);
                    st.works_floor[f] = now;
                    *ground_mut(st, f) += held;
                }
            }
            let need = ground_need(st, C, P, f);
            if lease > 0.0 && need < P.works.keep * lease {
                st.f_rent[f] *= need / lease;
                st.works_lease[f] = need;
                let g = ground_mut(st, f);
                *g = (*g - (lease - need)).max(0.0);
            } else if need > lease {
                *ground_mut(st, f) += need - lease;
                lease_more(st, f, need);
            }
            continue;
        }
        let (kept, now) = (st.works_hands[f], machines_factor(st, f));
        if now < P.works.keep * kept || now > kept {
            let plant = land_take(C, P, m, st.f_K[f] + st.f_order_K[f]);
            st.works_hands[f] = now;
            if now < kept {
                st.f_rent[f] *= now / kept;
                st.works_lease[f] *= now / kept;
                st.cell_K_share[c] = (st.cell_K_share[c] - plant * (kept - now)).max(0.0);
            } else {
                st.cell_K_share[c] += plant * (now - kept);
                lease_more(st, f, plant * now);
            }
        }
    }
}

/// The largest a works grows where it stands. Beyond it, more capacity means a
/// sister works on another cell.
pub fn max_K(C: &Content, P: &Params, m: usize) -> f64 {
    let w = &P.works;
    if by_method(C, m) {
        // J. held by the ground it can get and pay for (`cell_fits`, the rent of
        // `ordered`), not by a share of its cell
        f64::INFINITY
    } else if w.hands_per_cell > 0.0 {
        let per_unit = land_take(C, P, m, 1.0);
        if per_unit > 0.0 { w.cell_limit / per_unit } else { f64::INFINITY }
    } else {
        P.footprint_K_mult * C.m_K0[m]
    }
}

/// A stream is shared by the works on its cell. Reserve the method's
/// site rating at K0, scaled by the capacity already built and ordered.
/// Read the live books so closure, growth and a second order this month
/// all count immediately, without a second ledger of reservations.
pub fn water_fits(st: &State, C: &Content, cell: usize, m: usize, K: f64) -> bool {
    let kw = C.m_water_kw.get(m).copied().unwrap_or(0.0);
    if kw == 0.0 {
        return true;
    }
    let Some(&power) = st.world.landform.as_ref().and_then(|lf| lf.power.get(cell)) else { return false };
    let mut load = kw * K / C.m_K0[m];
    if !(power > 0.0 && load <= power as f64) {
        return false;
    }
    for (f, &c) in st.f_cell[..st.F_count].iter().enumerate() {
        if c == cell && st.f_alive[f] {
            let other = st.method(f);
            let kw = C.m_water_kw[other];
            if kw > 0.0 {
                load += kw * (st.f_K[f] + st.f_order_K[f]) / C.m_K0[other];
            }
        }
    }
    load <= power as f64
}

/// Whether `cell` has room for K more capacity of method m. A required
/// water site binds even when the works' land rule is off.
pub fn cell_fits(st: &State, C: &Content, P: &Params, cell: usize, m: usize, K: f64) -> bool {
    // J. the floor let in the cell's blocks is ground taken too
    let floor = st.cell_floor.get(cell).copied().unwrap_or(0.0);
    st.cell_K_share[cell] + floor + land_take(C, P, m, K) <= 1.0
        && water_fits(st, C, cell, m, K)
}

/// `cell_fits` for someone who will be told why not (the family's site list).
pub fn room_on_cell(st: &State, C: &Content, P: &Params, cell: usize, m: usize, K: f64) -> Result<(), String> {
    if cell_fits(st, C, P, cell, m, K) {
        Ok(())
    } else if !water_fits(st, C, cell, m, K) {
        Err(format!("the cell has too little water power left for {} of this size", C.method_label[m].to_lowercase()))
    } else {
        Err(format!("the cell has no room left for {} of this size", C.method_label[m].to_lowercase()))
    }
}

/// Whether a works that closes leaves its cell derelict: one that took the
/// quarter of a cell that makes the cell industrial on the map (with no land by
/// hands, one of at least the usual size).
pub fn leaves_derelict(C: &Content, P: &Params, m: usize, K: f64) -> bool {
    let w = &P.works;
    if w.hands_per_cell > 0.0 { land_take(C, P, m, K) >= 0.25 } else { K >= C.m_K0[m] }
}

/// The first plant that will work at a new site, in runs a month.
/// After commissioning, wear and further growth remain continuous.
pub fn minimum(C: &Content, P: &Params, m: usize) -> f64 {
    if P.works.whole_plant { C.m_min_capacity[m] } else { 0.0 }
}

/// The ordinary smallest order may already be larger than one plant.
fn entry_floor(C: &Content, P: &Params, m: usize) -> f64 {
    (P.entry_K_frac * C.m_K0[m]).max(minimum(C, P, m))
}

/// The capacity of a sister works that stands in for a growth step of dK: the
/// step itself, and never less than the smallest works anyone builds.
pub fn sister_K(C: &Content, P: &Params, m: usize, dK: f64) -> f64 {
    dK.max(entry_floor(C, P, m))
}

/// The works a concern is traced back to: the first of its line of sister works.
fn root(st: &State, mut f: usize) -> usize {
    for _ in 0..st.F_count {
        match st.f_parent[f] {
            p if p >= 0 => f = p as usize,
            _ => break,
        }
    }
    f
}

/// The works that could take a sister's growth, by town and method: those
/// open with plant (`f_K` above nothing) when a review begins, in the order of
/// their numbers, so that `extend_sister` reads a town's works of one method
/// and not every works ever opened. Made once at the start of the review's
/// pass (`firms::review_these`) and good for the whole of it: in the pass no
/// works moves town or changes its method, a works opened in it (a sister,
/// `firms::spawn_sister`) has no plant yet, and plant only shrinks (wear, a
/// cut of the idle). `extend_sister`'s own test still reads every works it is
/// given, so the list need only hold every one that could pass it.
pub struct Sisters {
    methods: usize,
    by: Vec<Vec<usize>>,
}

impl Sisters {
    pub fn new(st: &State, C: &Content) -> Sisters {
        let mut by = vec![Vec::new(); st.T_max * C.M];
        for f in 0..st.F_count {
            if st.f_alive[f] && st.f_K[f] > 0.0 {
                by[st.f_town[f] * C.M + st.method(f)].push(f);
            }
        }
        Sisters { methods: C.M, by }
    }

    fn of(&self, i: usize, m: usize) -> &[usize] {
        self.by.get(i * self.methods + m).map_or(&[], |v| &v[..])
    }
}

/// A works with no room where it stands puts its growth of dK into a works of
/// the same concern (its sisters, their sisters, the works they came from)
/// that has room: the largest such in its town. The money is found as for a
/// new sister works: four fifths of the parent's cash first, then its backers.
/// False if there is no such works, and then a new sister works is tried.
/// True when there is one, whether or not the money was found. `unit_cap` is
/// a unit of capacity's plant with its machines for tasks, as a new sister
/// works is costed (`firms::spawn_sister`).
pub fn extend_sister(st: &mut State, C: &Content, P: &Params, sisters: &Sisters, parent: usize, dK: f64, unit_cap: f64) -> bool {
    let (i, m, owner) = (st.f_town[parent], st.method(parent), st.f_owner.get(parent).copied().unwrap_or(-1));
    let line = root(st, parent);
    // (the tie is settled by plant and then by number, so the list's order does not matter)
    let target = sisters
        .of(i, m)
        .iter()
        .copied()
        .filter(|&f| {
            f != parent
                && st.f_alive[f]
                && st.method(f) == m
                && st.f_town[f] == i
                && st.f_owner.get(f).copied().unwrap_or(-1) == owner
                && st.f_K[f] > 0.0
                && st.f_K[f] + st.f_order_K[f] + dK <= max_K(C, P, m)
                && cell_fits(st, C, P, st.f_cell[f], m, dK)
                && root(st, f) == line
        })
        .max_by(|&a, &b| st.f_K[a].total_cmp(&st.f_K[b]).then(b.cmp(&a)));
    let Some(f) = target else { return false };
    let cost = dK * unit_cap * 1.15;
    let own = (st.f_cash[parent].max(0.0) * 0.8).min(cost);
    // what its backers could add: the family's cash, or what the town's savers offer
    let offered = match families::owner_of_firm(st, parent) {
        Some(k) => st.families[k].cash.max(0.0),
        None => firms::town_pool(st, P, i),
    };
    if own + offered.min(cost - own) < 0.6 * cost {
        // the concern cannot pay for the growth this year. Nobody's money is
        // touched, and a new sister works, which would cost no less, is not
        // tried either.
        return true;
    }
    let backed = if families::owner_of_firm(st, parent).is_none() {
        // owners (docs/rules/owners.md): the works that grows is paid into by
        // the parent's holders, for the parent's cash, and by the pool; the
        // parent's own shares do not move
        let s = crate::owners::shares(st, P, parent);
        let mut x = s.map(|v| v * own);
        let (got, y) = if own < cost { firms::draw_pool_parts(st, P, i, cost - own) } else { (0.0, [0.0; 4]) };
        (0..4).for_each(|h| x[h] += y[h]);
        crate::owners::paid_in(st, C, P, f, x);
        got
    } else if own < cost {
        firms::back_firm(st, C, P, parent, cost - own)
    } else {
        0.0
    };
    st.f_cash[parent] -= own;
    st.f_cash[f] += own + backed;
    for g in 0..C.G {
        st.f_order[(f, g)] += dK * C.m_cap[(m, g)];
    }
    st.f_order_K[f] += dK;
    ordered(st, C, P, f, dK);
    true
}

// ---------------------------------------------------------------- A. building

/// The unstarted-works limit, in years.
const BUILD_YEARS: i64 = 6;

/// Whether a works with nothing built is past the unstarted-works limit at `age`.
pub fn unbuilt_too_long(age: i64) -> bool {
    age > BUILD_YEARS
}

/// The first plant has to arrive in finite time. Ask for the usual
/// monthly share of the original bill until it is in, capped by what
/// is left. A share of the remainder alone would never finish, even
/// with every material in stock, before the unbuilt works review.
pub fn first_instalment(on_order: f64, share: f64, part: f64, due: f64) -> f64 {
    (on_order * part * share).min(due)
}

/// The first plant can start when each part still due belongs to
/// capacity beyond the minimum. Compare in material units: a tiny
/// missing part on an exact order must not round away on subtraction.
pub fn first_ready(min: f64, on_order: f64, bill: &[f64], left: &[f64]) -> f64 {
    if on_order < min || bill.iter().zip(left).any(|(&part, &due)| due > (on_order - min) * part) {
        return 0.0;
    }
    // At very different scales, subtracting min can leave on_order
    // unchanged. Never round a missing delivery up to a whole plant.
    let ready = plant_ready(on_order, bill, left);
    if ready >= min { ready } else { 0.0 }
}

/// Capacity ready after deliveries have come off the order. The most
/// outstanding units of capacity for any one part must wait. The rest can
/// start. Parts ahead of the others are already paid for and on site:
/// adding to the same order increases both the bill and the capacity due.
pub fn plant_ready(on_order: f64, bill: &[f64], left: &[f64]) -> f64 {
    let mut waiting = 0.0_f64;
    for (&per_unit, &due) in bill.iter().zip(left) {
        if per_unit > 0.0 {
            // Compare a wholly missing part in its own units. Dividing a
            // large untouched order back can round down by more than 1e-9.
            if due >= on_order * per_unit {
                return 0.0;
            }
            waiting = waiting.max(due / per_unit);
        }
    }
    // A round trip through quantity and back may leave a trace with no
    // delivery at all. The month only runs works above 1e-9 capacity.
    // Keep smaller gains on the order until they add up, so a trace
    // cannot rescue a never-built works at its review.
    let ready = on_order - waiting;
    if ready > 1e-9 { ready } else { 0.0 }
}

/// Whether a works with K built and `on_order` still to come counts as building
/// (and so may not grow, shrink or be judged idle).
pub fn building(P: &Params, K: f64, on_order: f64) -> bool {
    let w = &P.works;
    // a works with nothing built yet is building whatever the share
    on_order > 0.0 && (K <= 0.0 || on_order > w.built_share * (K + on_order))
}

// ---------------------------------------------------------------- C. the spread

/// What entry takes off a unit's price for the merchant, where the town's
/// price is p: his spread, as the works' revenue will have it taken
/// (`econ::step_month`).
pub fn entry_spread(P: &Params, p: f64) -> f64 {
    P.merchant_spread * p
}

// ---------------------------------------------------------------- F. the walk

/// How much more labour a unit of output takes on `cell` than in the town
/// itself: hands live in the town and walk out, and the walk is paid for.
pub fn walk(st: &State, P: &Params, cell: usize) -> f64 {
    let d = st.dcatch[cell];
    if P.works.walk > 0.0 && d.is_finite() { 1.0 + P.works.walk * d } else { 1.0 }
}

/// `walk` applied to the labour per unit of works standing on `cells`.
pub fn walk_to_work(st: &State, P: &Params, cells: &[usize], l: &mut [f64]) {
    if !(P.works.walk > 0.0) {
        return;
    }
    for (x, &c) in l.iter_mut().zip(cells) {
        *x *= walk(st, P, c);
    }
}

// ---------------------------------------------------------------- D. the year's room

pub(crate) fn rationed(P: &Params) -> bool {
    P.works.year_room > 0.0
}

/// Whether new works are sized to their market (and so come one at a time, with
/// no doubling where the promise is high).
pub fn sized_entry(P: &Params) -> bool {
    P.works.entry_share > 0.0
}

/// The town's monthly trade in what method m makes: what its market sold and
/// shipped out, smoothed over the last months (`st.outflow`).
pub fn town_trade(st: &State, C: &Content, i: usize, m: usize) -> f64 {
    st.outflow[(i, C.method_out[m])]
}

/// The capacity method m may add in town i in a year: `year_room` of the trade,
/// and never less than one smallest works, so a trade nobody is in yet can start.
pub fn year_budget(st: &State, C: &Content, P: &Params, i: usize, m: usize) -> f64 {
    (P.works.year_room * town_trade(st, C, i, m)).max(entry_floor(C, P, m))
}

/// What is left of the year's room (without limit under the port). By month
/// (src/by_month.rs), what the room's store holds.
pub fn room_left(st: &State, C: &Content, P: &Params, i: usize, m: usize) -> f64 {
    if rationed(P) && st.bm.room.rows > 0 {
        st.bm.room[(i, m)].max(0.0)
    } else if rationed(P) && st.works_added.rows > 0 {
        (year_budget(st, C, P, i, m) - st.works_added[(i, m)]).max(0.0)
    } else {
        f64::INFINITY
    }
}

/// The capacity a new works of method m in town i is built with. Under the port,
/// `entry_K_frac` of the usual size; here a share of the town's trade in the good,
/// within the year's room and what a cell holds, and never below the port's size.
/// Families found works of this size too, and their site sums are for it.
pub fn entry_K(st: &State, C: &Content, P: &Params, i: usize, m: usize) -> f64 {
    let base = entry_floor(C, P, m);
    if sized_entry(P) {
        (P.works.entry_share * town_trade(st, C, i, m)).min(room_left(st, C, P, i, m)).min(max_K(C, P, m)).max(base)
    } else {
        base
    }
}

/// A new works of capacity K cut down to what `purse` pays for, where a unit of
/// capacity costs `unit_cost` in capital goods (and founding 15 per cent over
/// that), but never below the smallest works. A family that cannot afford a
/// works sized to its market founds the one it can afford. Under the port, K.
pub fn within_purse(C: &Content, P: &Params, m: usize, K: f64, purse: f64, unit_cost: f64) -> f64 {
    if !sized_entry(P) {
        return K;
    }
    K.min(0.999 * purse.max(0.0) / (1.15 * unit_cost).max(1e-12)).max(entry_floor(C, P, m))
}

/// The candidate cells entry may propose a works of capacity K on: none if the
/// works already there took the year's room, otherwise those with room for it.
pub fn sites_with_room(st: &State, C: &Content, P: &Params, i: usize, m: usize, K: f64, mut cells: Vec<usize>) -> Vec<usize> {
    if room_left(st, C, P, i, m) < (0.999 * P.entry_K_frac * C.m_K0[m]).max(0.999 * minimum(C, P, m)) {
        cells.clear();
    } else {
        cells.retain(|&c| cell_fits(st, C, P, c, m, K));
    }
    cells
}

/// The start of the yearly review: the year's room is whole again, and the
/// works are put in the order they will be served, the best return on capacity
/// over the past year first (the port reviews them in the order they were founded).
pub fn new_year(st: &mut State, C: &Content, P: &Params, pbar: &Mat, alive: &mut [usize]) {
    year_room(st, C, P);
    best_first(st, C, P, pbar, alive);
}

/// The year's turn for the works' room: the year's room is whole again, and
/// the ground works no longer need goes back (part I). With the review by
/// month (src/by_month.rs) this alone stays at the year's end.
pub fn year_room(st: &mut State, C: &Content, P: &Params) {
    if st.works_added.rows != st.T_max || st.works_lease.len() != st.f_alive.len() {
        init(st, C, P);
    }
    st.works_added.fill(0.0);
    // I. the ground works no longer need goes back before anyone asks for more
    settle_ground(st, C, P);
}

/// The works to be reviewed put in the order they will be served, the best
/// return on capacity over the books they hold first (the port reviews them
/// in the order they were founded).
pub fn best_first(st: &State, C: &Content, P: &Params, pbar: &Mat, alive: &mut [usize]) {
    if !rationed(P) {
        return;
    }
    let mut r = vec![0.0; st.f_alive.len()];
    for &f in alive.iter() {
        let unit_cap = C.sum_goods(|g| C.m_cap[(st.method(f), g)] * pbar[(st.f_town[f], g)]);
        r[f] = st.f_profit_acc[f] / (st.f_K[f].max(1e-9) * unit_cap).max(1e-9);
    }
    alive.sort_by(|&a, &b| r[b].total_cmp(&r[a]).then(a.cmp(&b)));
}

/// The growth a works may order this year when it would like dK more: what the
/// year's room in its town and trade still allows, and no more than `room_share`
/// of the whole room. Zero when that is nothing worth an order.
pub fn growth_allowed(st: &State, C: &Content, P: &Params, f: usize, dK: f64) -> f64 {
    if !rationed(P) {
        return dK;
    }
    let (i, m) = (st.f_town[f], st.method(f));
    // (L: a counted works takes the shares its shops would each take)
    let share = (P.works.room_share * st.shops(f)).min(1.0);
    let allowed = dK.min(room_left(st, C, P, i, m)).min(share * year_budget(st, C, P, i, m));
    if allowed < 1e-6 * st.f_K[f] { 0.0 } else { allowed }
}

/// A works was opened with capacity K on order: the capacity counts against
/// the year's room, and its lease covers the land that capacity takes.
pub fn opened(st: &mut State, C: &Content, P: &Params, f: usize, K: f64) {
    let (i, m) = (st.f_town[f], st.method(f));
    if st.works_added.rows > 0 {
        st.works_added[(i, m)] += K;
    }
    crate::by_month::draw_room(st, i, m, K); // by month: the room's store
    if f < st.works_lease.len() {
        st.works_lease[f] = land_take(C, P, m, K);
    }
}

/// A standing works ordered dK more capacity: it counts against the year's
/// room, and if the works now needs more land than its lease covers, it rents
/// the rest at what the cell's land earns this year (the same bid a new works
/// makes, without its floor), and never for less than it pays for the ground
/// it has: once the works have taken most of a cell no other use is left there
/// to set a price, and the ground would come free. The rent is paid monthly
/// like the rest.
///
/// In the year a town is founded its mean wage is zero and the land bids around
/// it are astronomical (FAMILIES.md, "Surprises"); a new works would see that
/// and stay away, and a standing one extends its lease at the rate it already
/// pays.
pub fn ordered(st: &mut State, C: &Content, P: &Params, f: usize, dK: f64) {
    let (i, m, c) = (st.f_town[f], st.method(f), st.f_cell[f]);
    if st.works_added.rows > 0 {
        st.works_added[(i, m)] += dK;
    }
    crate::by_month::draw_room(st, i, m, dK); // by month: the room's store
    // the ground is taken now, so the next works to ask this year finds the cell
    // that much fuller; a works that kept ground while its hands left (I) builds
    // on that first
    if by_method(C, m) && f < st.works_lease.len() {
        let after = ground_need(st, C, P, f);
        let before = (land_take(C, P, m, st.f_K[f] + st.f_order_K[f] - dK) * machines_factor(st, f) / st.f_prod[f].max(1.0)).max(st.works_lease[f]);
        *ground_mut(st, f) += (after - before).max(0.0);
    } else {
        st.cell_K_share[c] += land_take(C, P, m, dK) * hands_kept(st, f);
    }
    if f < st.works_lease.len() {
        let need = ground_need(st, C, P, f);
        lease_more(st, f, need);
    }
}

/// Works f's lease grows to `need` where it is less: the new ground is rented
/// at what the cell's land earns this year, and never for less than the works
/// pays for the ground it has (`ordered` says why).
fn lease_more(st: &mut State, f: usize, need: f64) {
    let lease = st.works_lease[f];
    if need > lease {
        let (i, c) = (st.f_town[f], st.f_cell[f]);
        let priced = st.wbar.get(i).is_some_and(|&w| w > 0.0);
        // a cell's worth of ground a month: at the rate it pays now, at the cell's rent this year
        let own = if lease > 0.0 { st.f_rent[f] / lease } else { 0.0 };
        let cell = if priced { 1.25 * st.land_rent_only[c] } else { 0.0 };
        st.f_rent[f] += own.max(cell) * (need - lease);
        st.works_lease[f] = need;
    }
}

// ---------------------------------------------------------------- E. families extend

/// The works a growing branch of family k would extend by K in town t instead
/// of founding another of method m: its largest there that would still fit its
/// cell.
pub fn family_extension(st: &State, C: &Content, P: &Params, k: usize, t: usize, m: usize, K: f64) -> Option<usize> {
    (0..st.F_count)
        .filter(|&f| {
            st.f_alive[f]
                && st.f_owner[f] == k as i64
                && st.f_town[f] == t
                && st.method(f) == m
                && st.f_K[f] + st.f_order_K[f] + K <= max_K(C, P, m)
                && cell_fits(st, C, P, st.f_cell[f], m, K)
        })
        .max_by(|&a, &b| st.f_K[a].total_cmp(&st.f_K[b]).then(b.cmp(&a)))
}

/// Family k orders K more capacity for its works f and pays `cost` into the
/// works' cash for it, as it would have paid to found a works of that size. The
/// player hears of it: at once, or with the chronicle in the year's summary of
/// what the branches did (`chronicle::branch_summary`).
#[allow(clippy::too_many_arguments)]
pub fn extend_for_family(st: &mut State, C: &Content, P: &Params, k: usize, f: usize, K: f64, cost: f64, year: i64, events: &mut Vec<Event>) {
    let m = st.method(f);
    st.families[k].cash -= cost;
    st.families[k].income.invested += cost;
    st.f_cash[f] += cost;
    for g in 0..C.G {
        st.f_order[(f, g)] += K * C.m_cap[(m, g)];
    }
    st.f_order_K[f] += K;
    ordered(st, C, P, f, K);
    // chronicle: an extension is a branch's own doing and goes into the year's summary
    if k == 0 && !crate::chronicle::works_extended(st, P, k, f, cost) {
        let fam = &st.families[k];
        let title = format!("The {} family extends {}", fam.surname, st.f_name[f]);
        let text = format!("More capacity is ordered for {cost:.0}.");
        let mut e = Event::new(year as f64 + 0.95, "family", 0.4, title, text);
        e.town = Some(st.f_town[f]);
        e.cell = Some(st.f_cell[f]);
        e.firm = Some(f);
        e.family = Some(k);
        events.push(e);
    }
}

// ---------------------------------------------------------------- G. the works of 1749 spread out

/// The sites one of the works of 1749 may take in town i (`sim::seed_firms`),
/// given its candidates and the cells its trade has already `taken` in the
/// town: the candidates no works of its trade stands on; if every candidate
/// has one, the town's other cells where a works could stand that none has
/// taken; and only if the town has no such cell left, the candidates as they
/// were, so that it shares a cell rather than going unbuilt. No chance is
/// drawn here, so the rule is the same in every run of an island.
pub fn first_sites(st: &State, i: usize, candidates: Vec<usize>, taken: &[usize]) -> Vec<usize> {
    if taken.is_empty() {
        return candidates;
    }
    let free: Vec<usize> = candidates.iter().copied().filter(|c| !taken.contains(c)).collect();
    if !free.is_empty() {
        return free;
    }
    let others: Vec<usize> = st.town_cells[i].iter().copied().filter(|&c| firms::can_stand(st, c) && !taken.contains(&c)).collect();
    if !others.is_empty() {
        return others;
    }
    candidates
}

// ---------------------------------------------------------------- H. the order is paid for first

/// What works f keeps back from its dividend for the capacity it has on order:
/// the goods still to come, at its town's prices as they stand. A works'
/// capital goods arrive a part of what is left each month (`pace::share`) and
/// are paid for as they arrive, so the money for an order (a family's extension, a new
/// works' founding money) sits in the works' cash for a year or two; without
/// this the dividend, which pays out 0.4 a month of all the cash above four
/// months of costs, sends it back to the owners while the plant is still to be
/// paid for, and the works ends below nothing (`docs/rules/works.md`, part H).
/// Under `tasks` the works also keeps back what the plant of its machines on
/// order still costs (`docs/rules/tasks.md`).
pub fn kept_for_order(st: &State, C: &Content, f: usize) -> f64 {
    let machines = crate::tasks::order_value(st, C, f);
    if st.f_order_K[f] <= 0.0 {
        return machines;
    }
    let t = st.f_town[f];
    let plant = C.sum_goods(|g| st.f_order[(f, g)] * st.price[(t, g)]);
    if machines > 0.0 { plant + machines } else { plant }
}
