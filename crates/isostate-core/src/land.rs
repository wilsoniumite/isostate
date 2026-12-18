//! Yearly spatial update: transport, catchments, delivered prices and land use.
//!
//! Land goes to whoever bids the most rent for it. For land-based sectors the bid
//! is the Cobb-Douglas land rent a cell would earn at the town's prices and wage,
//! after carting costs. Industry and towns outbid farms near markets; farms push
//! outward; forests survive where nobody can pay for the land.

use crate::content::Content;
use crate::econ::sector_tfp;
use crate::mat::Mat;
use crate::params::Params;
use crate::state::State;
use crate::transport as tr;
use crate::util::bool_f;

pub const USE_SEA: u8 = 0;
pub const USE_WILD: u8 = 1;
pub const USE_SECTOR0: u8 = 2;

/// The land uses a cell may have (`State::land_use`), numbered from the
/// content's sectors: sea 0, wild 1, then each sector in the content's order
/// from `USE_SECTOR0`, then works, town ground and derelict ground. The game's
/// seven sectors put works at 9, town ground at 10 and derelict ground at 11,
/// as they were written by hand until 10 December 2026; a world with another
/// count of sectors numbers its last three on from its own.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Uses {
    pub industry: u8,
    pub urban: u8,
    pub derelict: u8,
    /// Each use's name, by its number: "sea", "wild", the sectors' names,
    /// "industry", "urban", "derelict" (the record's `uses`).
    pub names: Vec<String>,
    /// What a reader calls a square of each use, by its number: the map's own
    /// below (`OWN_WORDS`), each sector's from its card (`square`).
    pub square: Vec<String>,
    /// What a district of each use is called when a line serves it: "works"
    /// for the works, each sector's from its card (`district`), "district"
    /// for the rest.
    pub district: Vec<String>,
}

/// The map's own uses, their words for a square and for a district served:
/// sea and wild land before the sectors, then works, town and derelict ground.
const OWN_WORDS: [(&str, &str); 5] = [("sea", "district"), ("wild land", "district"), ("works", "works"), ("town", "district"), ("derelict ground", "district")];

impl Uses {
    pub fn of(C: &Content) -> Uses {
        let industry = USE_SECTOR0 + u8::try_from(C.NS).ok().filter(|&n| n <= 250).expect("at most 250 land sectors");
        let mut names = vec!["sea".to_string(), "wild".to_string()];
        names.extend(C.sector_name.iter().cloned());
        names.extend(["industry", "urban", "derelict"].map(String::from));
        // the map's own two first, the sectors' cards, then the map's own three
        let words = |sector: &[String], pick: fn(&(&str, &str)) -> String| -> Vec<String> {
            let mut v: Vec<String> = OWN_WORDS[..2].iter().map(pick).collect();
            v.extend(sector.iter().cloned());
            v.extend(OWN_WORDS[2..].iter().map(pick));
            v
        };
        let square = words(&C.sector_square, |w| w.0.to_string());
        let district = words(&C.sector_district, |w| w.1.to_string());
        Uses { industry, urban: industry + 1, derelict: industry + 2, names, square, district }
    }

    /// The name of use `u`, if a use has that number.
    pub fn name(&self, u: u8) -> Option<&str> {
        self.names.get(u as usize).map(String::as_str)
    }

    /// The sector whose land use `u` is, if it is a sector's.
    pub fn sector(&self, u: u8) -> Option<usize> {
        (u >= USE_SECTOR0 && u < self.industry).then(|| (u - USE_SECTOR0) as usize)
    }
}

/// Whether use `u` is the land of a sector whose card says `mine`: ground no
/// town spreads over (until 10 December 2026, the uses of sectors 5 and 6).
pub fn mine_use(C: &Content, u: u8) -> bool {
    u >= USE_SECTOR0 && C.sector_mine.get((u - USE_SECTOR0) as usize).copied().unwrap_or(false)
}

/// Rebuild the cost graph, the shortest paths from every town, catchments and
/// town-to-town costs.
///
/// Python ends this function with `delta_fields`, but every caller (`init_state`
/// and `yearly`) recomputes the delta fields before anything reads them, so that
/// pass (one Dijkstra per good) is left to the callers here.
pub fn update_transport(st: &mut State, _C: &Content, _P: &Params) {
    // the turn timed (`turn_times`, off unless asked): every call of the year
    let _timed = crate::turn_times::timer(crate::turn_times::Step::Transport);
    let N = st.N;
    let T = st.T_max;
    let mut port = vec![false; N];
    for i in 0..T {
        if st.town_active[i] {
            let n = st.town_node[i];
            port[n] = st.world.coast[n];
            // land: a town on a lake's shore has a harbour on the lake
            if let Some(lf) = &st.world.landform {
                port[n] = port[n] || lf.shore[n];
            }
        }
    }
    // the lorry (docs/rules/tasks.md, "The lorry"): a land square cheaper where lorries run
    let mult = crate::lorry::road_mult(st, _P);
    // haulage (docs/rules/haulage.md): from 1901 the railway a layer of its own, with a station's charge
    let mut graph = crate::haulage::build_graph(st, _P, &port, &mult);
    // ports (docs/rules/ports.md): each shore edge costs its berth's charge of the year
    crate::ports::charges(st, &mut graph);
    // canals (docs/rules/canals.md): the canals open so far, as a layer of water over the cells
    crate::canals::float(st, _P, &mut graph);
    // crossings (docs/rules/crossings.md): a way over water with no bridge costs a ford or a ferry
    crate::crossings::charges(st, _P, &mut graph);
    let first = (0..T).find(|&i| st.town_active[i]).expect("no active town");
    let nodes: Vec<usize> = (0..T).map(|i| if st.town_active[i] { st.town_node[i] } else { st.town_node[first] }).collect();
    let (dist, pred, settle, by) = tr::town_paths_by(&graph, &nodes, &st.town_active);
    let (catch, dmin) = tr::catchments(&dist, &st.town_active, &st.world.land);
    let mut tc = Mat::filled(T, T, f64::INFINITY);
    for i in 0..T {
        for j in 0..T {
            if st.town_active[i] && st.town_active[j] {
                tc[(i, j)] = dist[(i, nodes[j])];
            }
        }
    }
    st.graph = graph;
    st.dist = dist;
    st.pred = pred;
    st.settle = settle;
    st.hl.by = by;
    st.catch = catch;
    st.dcatch = dmin;
    st.town_cost = tc;
}

/// Delivered price of each good at each cell relative to its town price.
///
/// A cell next to a colliery gets coal cheaper than the town price; a cell far
/// out pays carting from town. One shortest-path pass per good, from a virtual
/// source joined to every producing cell.
pub fn delta_fields(st: &mut State, C: &Content, P: &Params) {
    let (G, N) = (C.G, st.N);
    let d = &st.dcatch;
    let mut delta = Mat::zeros(G, N);
    let mut is_src = vec![false; N];
    // tree: with the overlay laid, the pass is run only for the goods some works
    // buys to work with (an input or a fuel). Nothing reads the others' fields,
    // and they are left at the price of carting from the market
    let read = crate::tree::delivered_goods(C);
    for g in 0..G {
        is_src.iter_mut().for_each(|x| *x = false);
        let mut any = false;
        for (u, &s) in st.ex_sector.iter().enumerate() {
            if C.sector_makes(s, g) {
                is_src[st.ex_cell[u]] = true;
                any = true;
            }
        }
        for f in 0..st.F_count {
            if st.f_alive[f] && C.method_makes(st.method(f), g) && st.f_K[f] > 0.0 {
                is_src[st.f_cell[f]] = true;
                any = true;
            }
        }
        let mut base: Vec<f64> = d.iter().map(|&x| if x.is_finite() { x } else { 1e6 }).collect();
        if any && read[g] {
            // np.unique: ascending cells; only cells with a market
            let s: Vec<usize> = (0..N).filter(|&c| is_src[c] && d[c].is_finite()).collect();
            if !s.is_empty() {
                let offsets: Vec<f64> = s.iter().map(|&c| -d[c]).collect();
                let E = tr::multi_source_field(&st.graph, &s, &offsets);
                for c in 0..N {
                    let e = if E[c].is_finite() { E[c] } else { 1e6 };
                    base[c] = base[c].min(e);
                }
            }
        }
        let k = crate::longrun::freight(st, P) * C.weight[g];
        for c in 0..N {
            // carriage (docs/rules/carting.md): the cell's own market's wage under `carriage.wage = "town"`
            let kc = if st.catch[c] >= 0 { crate::carriage::freight_at(st, P, st.catch[c] as usize) * C.weight[g] } else { k };
            delta[(g, c)] = kc * base[c];
        }
    }
    st.delta = delta;
}

/// Each sector's resource field: the world's, or the current tree cover for forestry.
pub fn sector_fields(st: &State, C: &Content) -> Vec<Vec<f64>> {
    // a field the world does not make gives no riches (and is refused when the game is made)
    C.sector_field.iter().map(|name| if name == crate::world::FOREST { st.cover.clone() } else { st.world.field(name).map_or_else(|| vec![0.0; st.N], <[f64]>::to_vec) }).collect()
}

/// What a whole square of each land sector gives and costs a month at the
/// year's prices: its runs (`y`), what a run fetches at the town less its
/// carriage to market and its inputs (`npr`), and the bill for its work
/// (`bill`). The rent it can pay there is `npr * y - bill`; at a price `mu`
/// higher a run it is `(npr + mu) * y - bill`, which is how the land rule
/// asks what its planned make would fetch (`ration`).
pub struct Terms {
    pub y: Mat,
    pub npr: Mat,
    pub bill: Mat,
}

impl Terms {
    /// The rent sector s can pay for a whole square c at the year's prices.
    pub fn rent(&self, s: usize, c: usize) -> f64 {
        self.npr[(s, c)] * self.y[(s, c)] - self.bill[(s, c)]
    }
}

/// [`Terms`] for every land sector on every square. A sector whose card names
/// the hands a square of its row (`Content::sector_hands`) works a square by
/// those hands: a field gives what its row's hectares give, at the square's
/// field and the town's husbandry, tools and machines (`sector_tfp`). One
/// whose card names none works it by the hands that pay best at the year's
/// prices and wage, `((1 - alpha) A f npr / w)^(1 / alpha)` of them, and no
/// more than its town has (`who_works::supply`).
pub fn sector_terms(st: &State, C: &Content, P: &Params, pbar: &Mat, wbar: &[f64]) -> Terms {
    // At the town before allowing for the journey to each cell. The
    // same mix gives both the price of work and how much can be done.
    #[derive(Clone, Copy)]
    struct Town {
        A: f64,
        in_unit: f64,
        hands: f64,
        machine: f64,
        cost: f64,
    }

    let (N, NS, T) = (st.N, C.NS, st.T_max);
    let catch = &st.catch;
    let d = &st.dcatch;
    let mut terms = Terms { y: Mat::zeros(NS, N), npr: Mat::zeros(NS, N), bill: Mat::zeros(NS, N) };
    let fields = sector_fields(st, C);
    // the far cost (docs/rules/far-cost.md): a hand on a square far from its town
    // does 1/(1 + c) of a hand's work, so the hands' part of an hour's work costs
    // 1 + c times as much there (None while the rule is off)
    let far = crate::far::read(st, P);
    // A hypothetical whole cell may bid for every hand in its town.
    // Which employers actually get them is settled each month.
    let supply = crate::who_works::supply(st, P);
    for s in 0..NS {
        let outs = &C.sector_outputs[s];
        let a = C.sector_alpha[s];
        let row_hands = C.sector_hands[s];
        let mut per_town = vec![None; T];
        let f = &fields[s];
        for c in 0..N {
            if catch[c] < 0 || !(f[c] > 0.0) {
                continue;
            }
            let t = catch[c] as usize;
            let Town { A, in_unit, hands, machine, cost } = *per_town[t].get_or_insert_with(|| {
                let (mult, bill) = sector_tfp(st, C, P, s, t, pbar);
                let (hands, machine) = crate::tasks::land_work_parts(st, C, P, t, s, &|g| pbar[(t, g)]);
                Town { A: C.sector_A[s] * mult, in_unit: bill.cost, hands, machine, cost: (hands * wbar[t] + machine).max(1e-6) }
            });
            // a run's revenue here: each output's price less its carriage to market
            // (joint, docs/rules/joint.md: at the merchants' take of each)
            let npr = crate::joint::revenue(st, outs, t, |g| pbar[(t, g)] - crate::carriage::freight_at(st, P, t) * C.weight[g] * d[c]) - in_unit;
            let away = far.map_or(0.0, |cv| cv[c].max(0.0));
            // the cost of a unit of work on this square
            let w = if away > 0.0 { crate::far::work_cost(hands * wbar[t].max(1e-6), machine, 1.0 + away).max(1e-6) } else { cost };
            let work = if row_hands > 0.0 {
                row_hands
            } else {
                if !(npr > 0.0) {
                    continue;
                }
                let best = crate::util::pow_ln((1.0 - a) * A * f[c] * npr / w, 1.0 / a);
                let limit = if hands > 0.0 { supply[t] / (hands * (1.0 + away)) } else { f64::INFINITY };
                best.min(limit).max(0.0)
            };
            terms.npr[(s, c)] = npr;
            terms.y[(s, c)] = A * f[c] * crate::util::pow_ln(work, 1.0 - a);
            terms.bill[(s, c)] = w * work;
        }
    }
    terms
}

/// Monthly land rent each land-based sector could pay on every cell at the
/// year's prices, or nothing where it would lose (`Terms::rent`).
pub fn sector_bids(st: &State, C: &Content, P: &Params, pbar: &Mat, wbar: &[f64]) -> Mat {
    let terms = sector_terms(st, C, P, pbar, wbar);
    let mut bids = Mat::zeros(C.NS, st.N);
    for s in 0..C.NS {
        for c in 0..st.N {
            if terms.y[(s, c)] > 0.0 {
                bids[(s, c)] = terms.rent(s, c).max(0.0);
            }
        }
    }
    bids
}

/// What each land sector asks of town t's land for the coming year, in runs
/// a month: what the town's buyers asked of its good last month, whether or
/// not they got it (`State::requests`: households, works, mines, builders).
/// Each town's market is fed from its own land, and the merchants carry what
/// one has over to another short. The shelves are not counted: a harvest is
/// laid up once a year, so the stock as the year turns is most of a year's
/// eating. A sector that digs asks for no surface (its workings are given
/// theirs, `mines::review`). Sectors that give the same good share what is
/// asked of it. None for every sector before anyone has asked for anything
/// (the first allocation): then each square goes to the sector that bids
/// most for it.
pub fn asks(st: &State, C: &Content, t: usize) -> Vec<Option<f64>> {
    let NS = C.NS;
    if st.requests.rows <= t {
        return vec![None; NS];
    }
    let open = |s: usize| !crate::mines::is_extractive(C, s);
    (0..NS)
        .map(|s| {
            if !open(s) {
                return Some(0.0);
            }
            let g = C.sector_good[s];
            let a_run = C.sector_outputs[s].iter().find(|o| o.0 == g).map_or(1.0, |o| o.1);
            let sharing = (0..NS).filter(|&r| open(r) && C.sector_good[r] == g).count().max(1) as f64;
            Some(st.requests[(t, g)].max(0.0) / a_run.max(1e-12) / sharing)
        })
        .collect()
}

/// [`ration`] in each town's market area: its land against what its buyers
/// ask (`asks`). Returns the shares and the rents, every square's.
fn ration_towns(st: &State, C: &Content, b: &Mat, y: &Mat, wild: &[f64], room: &[f64]) -> (Mat, Mat) {
    let (NS, N) = (b.rows, b.cols);
    let mut share = Mat::zeros(NS + 1, N);
    let mut rent = Mat::zeros(NS, N);
    let mut cells: Vec<Vec<usize>> = vec![Vec::new(); st.T_max];
    for c in 0..N {
        if st.catch[c] >= 0 {
            cells[st.catch[c] as usize].push(c);
        } else {
            share[(NS, c)] = room[c];
        }
    }
    for (t, cs) in cells.iter().enumerate().filter(|(_, cs)| !cs.is_empty()) {
        let n = cs.len();
        let (mut bt, mut yt) = (Mat::zeros(NS, n), Mat::zeros(NS, n));
        for s in 0..NS {
            for (k, &c) in cs.iter().enumerate() {
                bt[(s, k)] = b[(s, c)];
                yt[(s, k)] = y[(s, c)];
            }
        }
        let wt: Vec<f64> = cs.iter().map(|&c| wild[c]).collect();
        let rt: Vec<f64> = cs.iter().map(|&c| room[c]).collect();
        let (sh, re) = ration(&bt, &yt, &asks(st, C, t), &wt, &rt);
        for (k, &c) in cs.iter().enumerate() {
            for s in 0..=NS {
                share[(s, c)] = sh[(s, k)];
            }
            for s in 0..NS {
                rent[(s, c)] = re[(s, k)];
            }
        }
    }
    (share, rent)
}

/// The rounds the land market is given to settle each year (`ration`); it
/// settles in a few.
const ROUNDS: usize = 60;

/// The least a square may give a sector, against the best open square of its
/// market, to be its field (`ration`).
const POOREST: f64 = 0.01;

/// The land market (docs/rules/land.md, "The land market"). Sector s asks
/// for `q[s]` runs a month, and a whole square c gives it `y[(s, c)]` runs
/// for a rent `b[(s, c)]` at the year's prices. Each square goes to the
/// sector that pays most for it, or stays wild where none pays more than
/// `wild[c]`; `room[c]` is the part of it that is open. Each sector's price
/// for a run is raised (or lowered) by `mu[s]` until the squares it wins give
/// what it asks, so that a square's rent `b + mu y` is set where what is asked
/// of the land equals its area: von Thünen's rings round a town come from it,
/// the good dearest to cart nearest. A sector that asks for nothing gets no
/// land; `None` asks for no amount, and the sector takes every square it pays
/// most for at the year's prices. The last square a sector takes is shared:
/// it takes the part it needs, and the rest goes to the next bidder.
///
/// Returns each square's shares, by sector and then the wild (rows NS + 1,
/// summing to `room`), and each sector's rent on each square at its `mu`
/// (nothing where it would lose).
pub fn ration(b: &Mat, y: &Mat, q: &[Option<f64>], wild: &[f64], room: &[f64]) -> (Mat, Mat) {
    let (NS, N) = (b.rows, b.cols);
    // a square that gives a sector under `POOREST` of what its best open square
    // gives is no field of its: asked more than its land can give, a sector
    // would otherwise raise its price without end to win the last of them
    let mut yy = y.clone();
    for s in 0..NS {
        let best = (0..N).filter(|&c| room[c] > 0.0).map(|c| y[(s, c)]).fold(0.0, f64::max);
        for c in 0..N {
            if !(yy[(s, c)] >= POOREST * best) {
                yy[(s, c)] = 0.0;
            }
        }
    }
    let y = &yy;
    let mut mu = vec![0.0; NS];
    let in_market = |s: usize| q[s].map_or(true, |v| v > 0.0);
    let value = |mu: &[f64], s: usize, c: usize| -> f64 {
        if in_market(s) && y[(s, c)] > 0.0 { b[(s, c)] + mu[s] * y[(s, c)] } else { f64::NEG_INFINITY }
    };
    let rationed: Vec<usize> = (0..NS).filter(|&s| q[s].is_some_and(|v| v > 0.0)).collect();
    let mut order: Vec<(f64, usize)> = Vec::with_capacity(N);
    for _ in 0..ROUNDS {
        let mut moved = false;
        for &s in &rationed {
            let want = q[s].unwrap_or(0.0);
            // what each square would take of its price to win it from the rest
            order.clear();
            for c in 0..N {
                if !(room[c] > 0.0 && y[(s, c)] > 0.0) {
                    continue;
                }
                let mut other = wild[c];
                for r in (0..NS).filter(|&r| r != s) {
                    other = other.max(value(&mu, r, c));
                }
                order.push(((other - b[(s, c)]) / y[(s, c)], c));
            }
            order.sort_by(|x, z| x.0.total_cmp(&z.0).then(x.1.cmp(&z.1)));
            let mut got = 0.0;
            let mut m = order.last().map_or(0.0, |o| o.0);
            for &(theta, c) in &order {
                got += room[c] * y[(s, c)];
                if got >= want {
                    m = theta;
                    break;
                }
            }
            if m != mu[s] {
                moved = moved || (m - mu[s]).abs() > 1e-12 * (1.0 + m.abs());
                mu[s] = m;
            }
        }
        if !moved {
            break;
        }
    }

    // each square to the sector that pays most for it at its price, the
    // squares it pays most for by the widest margin first, until it has what
    // it asks. A square two pay the same for (a sector's last, where its
    // price was set) is shared between them; what no sector needs is wild.
    let tol = |v: f64| 1e-9 * (1.0 + v.abs());
    let mut pairs: Vec<(f64, usize, usize)> = Vec::new();
    let mut vs = vec![0.0; NS];
    for c in (0..N).filter(|&c| room[c] > 0.0) {
        let mut top = wild[c];
        for (s, v) in vs.iter_mut().enumerate() {
            *v = value(&mu, s, c);
            top = top.max(*v);
        }
        for s in 0..NS {
            if vs[s] > f64::NEG_INFINITY && vs[s] >= top - tol(top) {
                let rest = (0..NS).filter(|&r| r != s).map(|r| vs[r]).fold(wild[c], f64::max);
                let margin = vs[s] - rest;
                pairs.push((if margin.abs() <= tol(top) { 0.0 } else { margin }, s, c));
            }
        }
    }
    pairs.sort_by(|x, z| z.0.total_cmp(&x.0).then(x.1.cmp(&z.1)).then(x.2.cmp(&z.2)));
    let mut left = room.to_vec();
    let mut need: Vec<f64> = q.iter().map(|v| v.unwrap_or(f64::INFINITY)).collect();
    let mut share = Mat::zeros(NS + 1, N);
    for &(_, s, c) in &pairs {
        if !(need[s] > 0.0) || !(left[c] > 0.0) {
            continue;
        }
        let take = left[c].min(need[s] / y[(s, c)]);
        share[(s, c)] += take;
        left[c] -= take;
        need[s] -= take * y[(s, c)];
    }
    for c in 0..N {
        share[(NS, c)] = left[c];
    }
    let mut rent = Mat::zeros(NS, N);
    for s in 0..NS {
        for c in 0..N {
            let v = value(&mu, s, c);
            rent[(s, c)] = if v > 0.0 { v } else { 0.0 };
        }
    }
    (share, rent)
}

/// Each square's land goes to the sector that pays most rent for it, each
/// sector taking the land its planned make needs (`asks`, `ration`).
///
/// The land changes its use once a year, at the sowing (this yearly update):
/// a field is sown for a year. The last share is "wild": land not worth the
/// fixed cost of working it.
pub fn update_land_use(st: &mut State, C: &Content, P: &Params, year: i64, pbar: &Mat, wbar: &[f64], initial: bool) {
    let (N, NS) = (st.N, C.NS);
    let terms = sector_terms(st, C, P, pbar, wbar);
    let open_rent = |s: usize, c: usize| -> f64 { if terms.y[(s, c)] > 0.0 { terms.rent(s, c) } else { 0.0 } };
    // mines (docs/rules/mines.md): a working bids for no surface
    let mut raw = Mat::zeros(NS, N);
    for s in 0..NS {
        for c in 0..N {
            raw[(s, c)] = open_rent(s, c);
        }
    }
    let raw = crate::mines::surface_bids(C, raw);
    let ct: Vec<usize> = st.catch.iter().map(|&c| if c >= 0 { c as usize } else { 0 }).collect();
    let wild_bid: Vec<f64> = ct.iter().map(|&t| P.land_fixed_cost * wbar[t].max(1e-6)).collect();
    // the far cost (docs/rules/far-cost.md): the wild's bid is a cost in hands,
    // and a hand there does 1/(1 + c) of a hand's work
    let wild_bid: Vec<f64> = match crate::far::read(st, P) {
        Some(cv) => wild_bid.iter().enumerate().map(|(c, &b)| b * (1.0 + cv[c])).collect(),
        None => wild_bid,
    };
    let land = st.world.land.clone();
    let open_room = |st: &State, taken: &dyn Fn(usize) -> bool, less: &[f64]| -> Vec<f64> {
        (0..N).map(|c| if taken(c) { 0.0 } else { (1.0 - st.cell_K_share[c] - less[c]).max(0.0) }).collect()
    };

    // towns: a town keeps its ground and grows from it, against what the
    // land would pay
    // the rent each sector would pay for a square at the year's prices, what the
    // land earns; `mu` only says which squares it takes
    let mut bids = raw.clone();
    bids.data.iter_mut().for_each(|v| *v = v.max(0.0));
    crate::towns::update_urban(st, C, P, year, wbar, &bids, initial);

    for t in st.derelict_timer.iter_mut() {
        *t = (*t - 1).max(0);
    }
    let ks = st.cell_K_share.clone();
    let taken: Vec<bool> = (0..N)
        .map(|c| st.urban[c] || ks[c] >= 0.6 || st.derelict_timer[c] > 0 || !land[c] || st.catch[c] < 0)
        .collect();
    // mines: the year's review of the workings, and the surface they take of each
    // cell (zeros while the mechanism is off), left out of what the rest share
    let ms = crate::mines::review(st, C, P, year, pbar, wbar, &taken, initial);

    // the market: what is asked of the land against its area
    let room = open_room(st, &|c| taken[c], &ms);
    let (target, _) = ration_towns(st, C, &raw, &terms.y, &wild_bid, &room);
    let mut target = target;
    for c in 0..N {
        if taken[c] && land[c] && !st.urban[c] && ks[c] < 0.6 {
            target[(NS, c)] = 1.0;
        }
    }
    let lam = st.lam.clone();
    let mut lam_new = Mat::zeros(NS + 1, N);
    for c in 0..N {
        for r in 0..=NS {
            let v = target[(r, c)];
            lam_new[(r, c)] = if v < 0.01 { 0.0 } else { v };
        }
        let mut tot = 0.0;
        for r in 0..=NS {
            tot += lam_new[(r, c)];
        }
        // (mines: a pit head may stand on a cell left derelict, whose waste is then the rest)
        let room = if taken[c] { 1.0 - ms[c] } else { 1.0 - ks[c] - ms[c] };
        for r in 0..=NS {
            lam_new[(r, c)] = if tot > 0.0 { lam_new[(r, c)] / tot.max(1e-12) * room } else { 0.0 };
        }
    }
    // mines: the workings' surface goes into the shares, which sum as before
    crate::mines::write_surface(st, &mut lam_new);

    // forest: cover lives on the woodland and wild share; clearing yields timber
    let fi = st.forestry_sector;
    let timber = C.gi("timber");
    let mut c_new = vec![0.0; N];
    let mut cleared = vec![0.0; N];
    let mut wood_share = vec![0.0; N];
    // woods (docs/rules/woods.md): where its market town knows managed woodland,
    // the woods grow back faster; with the rule off the rate is the port's
    let managed = crate::woods::managed(C, P);
    for c in 0..N {
        let pot = st.world.forest_pot[c];
        wood_share[c] = lam_new[(fi, c)] + lam_new[(NS, c)];
        let old_wood = if initial { wood_share[c] } else { lam[(fi, c)] + lam[(NS, c)] };
        let cv = st.cover[c];
        let regrow = crate::woods::regrow(st, P, managed, c) * cv * (1.0 - cv / pot.max(1e-6)) + 0.01 * (pot - cv);
        c_new[c] = (cv + regrow * bool_f(wood_share[c] > 0.0)).max(0.0).min(pot);
        cleared[c] = (old_wood - wood_share[c]).max(0.0) * c_new[c];
    }
    if !initial && cleared.iter().any(|&x| x > 0.0) {
        for c in 0..N {
            if st.catch[c] >= 0 && cleared[c] > 0.0 {
                st.inv[(st.catch[c] as usize, timber)] += cleared[c] * P.clearing_timber;
                // accounts: timber that no woodman cut goes into the town's books as made
                crate::accounts::note_cleared(st, st.catch[c] as usize, timber, cleared[c] * P.clearing_timber);
            }
        }
    }
    for c in 0..N {
        if !(wood_share[c] > 0.02) {
            c_new[c] = if taken[c] { 0.0 } else { c_new[c] * 0.5 };
        }
    }
    st.cover = c_new;

    // dominant use for the map
    let mut land_use = vec![0u8; N];
    for c in 0..N {
        let mut dom = 0;
        for r in 1..=NS {
            if lam_new[(r, c)] > lam_new[(dom, c)] {
                dom = r;
            }
        }
        let mut u = if dom == NS { USE_WILD } else { USE_SECTOR0 + dom as u8 };
        if st.derelict_timer[c] > 0 {
            u = st.uses.derelict;
        }
        if st.urban[c] {
            u = st.uses.urban;
        }
        if ks[c] >= 0.25 && !st.urban[c] {
            u = st.uses.industry;
        }
        if !(land[c] && st.catch[c] >= 0) {
            u = if land[c] { USE_WILD } else { USE_SEA };
        }
        land_use[c] = u;
    }
    st.land_use = land_use;
    st.lam = lam_new;

    // extractive units (cell, sector) used by the monthly loop, ordered by cell then sector
    let mut old_lprev = vec![f64::NAN; NS * N];
    let mut old_lam = vec![0.0; NS * N];
    // the hands each town's land of each sector had, and the land they worked
    let T = st.T_max;
    let (mut was_hands, mut was_land) = (vec![0.0; T * NS], vec![0.0; T * NS]);
    if !st.ex_cell.is_empty() && st.ex_Lprev.len() == st.ex_cell.len() {
        for u in 0..st.ex_cell.len() {
            let (s, c) = (st.ex_sector[u], st.ex_cell[u]);
            old_lprev[s * N + c] = st.ex_Lprev[u];
            old_lam[s * N + c] = st.ex_lam[u];
            if let Some(t) = st.ex_town.get(u).copied().filter(|&t| t < T) {
                was_hands[t * NS + s] += st.ex_Lprev[u];
                was_land[t * NS + s] += st.ex_lam[u];
            }
        }
    }
    let fields = sector_fields(st, C);
    let (mut ex_cell, mut ex_sector, mut ex_lam, mut ex_town, mut ex_field, mut ex_tau, mut carried) =
        (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for c in 0..N {
        for s in 0..NS {
            // mines: a working's fixed factor is its cell's deposit, less what it has gone through
            let l = crate::mines::unit_share(st, s, c, st.lam[(s, c)]);
            if l > 0.0 {
                ex_cell.push(c);
                ex_sector.push(s);
                ex_lam.push(l);
                ex_town.push(st.catch[c] as usize);
                ex_field.push(crate::mines::unit_field(st, s, c, fields[s][c]));
                // a run's carriage to market: the same sum as its revenue, of each output's carriage
                ex_tau.push(crate::content::revenue(&C.sector_outputs[s], |g| crate::carriage::freight_at(st, P, st.catch[c] as usize) * C.weight[g] * st.dcatch[c]));
                // the hands go with the land at the sowing: a square the sector
                // held keeps its hands, as many more or fewer as its share has
                // grown or shrunk; a square new to it is worked by as many a
                // square as the sector's land in its town had (a working's
                // hands are its own, `mines::review`)
                let prev = old_lprev[s * N + c];
                let t = st.catch[c] as usize;
                let held = old_lam[s * N + c];
                carried.push(if crate::mines::row(st, s).is_some() {
                    if prev.is_nan() { 0.0 } else { prev }
                } else if !prev.is_nan() && held > 0.0 {
                    prev * l / held
                } else if was_land[t * NS + s] > 0.0 {
                    l * was_hands[t * NS + s] / was_land[t * NS + s]
                } else {
                    0.0
                });
            }
        }
    }
    st.ex_Lprev = carried;
    st.ex_cell = ex_cell;
    st.ex_sector = ex_sector;
    st.ex_lam = ex_lam;
    st.ex_town = ex_town;
    st.ex_field = ex_field;
    st.ex_tau = ex_tau;

    // rent on every cell, for firms deciding where to locate and for the map
    let mut rent = vec![0.0; N];
    for c in 0..N {
        let mut r = 0.0;
        for s in 0..NS {
            r += st.lam[(s, c)] * bids[(s, c)];
        }
        rent[c] = if st.urban[c] { st.cell_urban_rent[c] } else { r };
    }
    st.land_rent_only = rent.clone();
    crate::mines::add_royalties(st, &mut rent); // mines: the map's rent counts the royalties
    for f in 0..st.F_count {
        if st.f_alive[f] {
            rent[st.f_cell[f]] += st.f_rent[f];
        }
    }
    st.cell_rent = rent;
    st.bids = bids;
    crate::towns::price_ground(st, P, wbar); // towns: what ground costs a works, on town ground and where works hold the cell
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A line of squares out from a town at square 0, each a whole square
    /// open. Two sectors give a run a square; a run of each fetches its
    /// price at the town less its carting, `cart` a run a square out, and
    /// costs `bill` of work a square. Returns the shares and the rents.
    fn line(n: usize, price: [f64; 2], cart: [f64; 2], bill: f64, q: [Option<f64>; 2], wild: f64) -> (Mat, Mat) {
        let mut b = Mat::zeros(2, n);
        let y = Mat::filled(2, n, 1.0);
        for s in 0..2 {
            for c in 0..n {
                b[(s, c)] = (price[s] - cart[s] * c as f64) - bill;
            }
        }
        ration(&b, &y, &q, &vec![wild; n], &vec![1.0; n])
    }

    #[test]
    fn two_sectors_on_a_line_from_a_town_give_von_thunens_rings() {
        // milk is dear to cart and grain cheap; the town asks 4.6 runs of milk
        // and 9.7 of grain. Whatever their
        // prices, the milk lies nearest the town, the grain beyond it, each
        // makes what is asked, to within a square, and the rest is wild
        for price in [[2.0, 2.0], [1.5, 2.2], [3.0, 1.2]] {
            let (share, _) = line(40, price, [0.6, 0.1], 1.0, [Some(4.6), Some(9.7)], 0.05);
            let milk: Vec<usize> = (0..40).filter(|&c| share[(0, c)] > 0.0).collect();
            let grain: Vec<usize> = (0..40).filter(|&c| share[(1, c)] > 0.0).collect();
            assert!(milk.iter().max() <= grain.iter().min(), "{price:?}: milk {milk:?}, grain {grain:?}");
            assert!(milk[0] == 0 && (13..=14).contains(grain.last().unwrap()), "{price:?}: milk {milk:?}, grain {grain:?}");
            assert!((15..40).all(|c| share[(2, c)] == 1.0), "{price:?}");
            let made = |s: usize| (0..40).map(|c| share[(s, c)]).sum::<f64>();
            // to within the last square, which two sectors may tie for
            assert!((made(0) - 4.6).abs() <= 1.0 && (made(1) - 9.7).abs() <= 1.0, "{price:?}: {} {}", made(0), made(1));
        }
    }

    #[test]
    fn the_last_square_is_shared_and_a_crop_nobody_asks_for_holds_none() {
        // 2.5 runs of milk: two whole squares and half the third, the grain
        // beyond them
        let (share, _) = line(10, [1.5, 1.5], [0.6, 0.1], 1.0, [Some(2.5), Some(3.0)], 0.05);
        assert_eq!((share[(0, 0)], share[(0, 1)], share[(0, 2)], share[(0, 3)]), (1.0, 1.0, 0.5, 0.0));
        assert!(((0..10).map(|c| share[(1, c)]).sum::<f64>() - 3.0).abs() <= 1.0 && share[(1, 1)] == 0.0);
        assert!((0..10).all(|c| ((0..3).map(|r| share[(r, c)]).sum::<f64>() - 1.0).abs() < 1e-12), "each square's shares fill it");
        // nobody asks for grain at all
        let (share, rent) = line(10, [1.5, 1.5], [0.6, 0.1], 1.0, [Some(2.0), Some(0.0)], 0.05);
        assert!((0..10).all(|c| share[(1, c)] == 0.0 && rent[(1, c)] == 0.0));
        // before anyone has asked, each square goes to its best bid
        let (share, _) = line(10, [10.0, 10.0], [0.6, 0.1], 1.0, [None, None], 0.05);
        assert!(share[(0, 0)] == 1.0 && share[(1, 9)] == 1.0);
    }
}
