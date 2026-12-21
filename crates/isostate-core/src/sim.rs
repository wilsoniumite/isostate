//! Set up a world and run it.
//!
//! `run(params)` is the whole history in one call. The same loop is also split
//! into `start` (world, warm-up and the 1750 baselines), `run_month`, `run_year`
//! and `finish`, so a game loop can step through it.

use isostate_globe::m;
use crate::content::{Content, default_content, tech_index};
use crate::econ;
use crate::firms;
use crate::harvest;
use crate::land;
use crate::mat::Mat;
use crate::names::town_name;
use crate::ndimage::{self, Mode};
use crate::observer;
use crate::params::Params;
use crate::people;
use crate::record::{self, Record};
use crate::rng::{Rngs, make_rngs};
use crate::state::{Event, State};
use crate::tech;
use crate::towns;
use crate::transport as tr;
use crate::util::{argsort, bincount, pairwise_sum};
use crate::works;
use crate::world::{World, site_context};

/// The initial state: world, towns, the first land allocation and the first firms.
pub fn init_state(P: &Params, C: &Content) -> (State, Rngs) {
    let mut rng = make_rngs(P.seed);
    // land: a piece of a planet, from the land's own stream
    let mut world = crate::landcells::generate_land(P.seed, P.W, P.H, P.n_towns, &P.land);
    // landfall (docs/rules/landfall.md): one town in a corner, chosen after the island is made
    if P.start.landfall {
        crate::landfall::settle(&mut world);
    }
    // half settled (docs/rules/landfall.md): the settled island's towns on the old country's half alone,
    // its people England's to the km² of its open land (`start.density`), shared among its towns as on the
    // settled island
    let half = (P.start.half && !P.start.landfall).then(|| crate::landfall::halve(&mut world));
    let people = match &half {
        Some((old, share)) => crate::landfall::half_people(P, old, *share),
        None => crate::landfall::people(P),
    };
    let (mut st, pbar, wbar) = init_with(P, C, world, &mut rng, people);
    // the old country's land is taken from the first year: no free land there for the frontier's births
    if let Some((old, _)) = &half {
        if P.frontier.claimed {
            st.frontier.claimed = old.iter().map(|&o| if o { P.frontier.full } else { 0.0 }).collect();
        }
    }
    seed_firms(&mut st, C, P, &mut rng, &pbar, &wbar);
    (st, rng)
}

/// How the start's people are shared among the towns of `world.town_sites`:
/// each site's weight, the fertility within 12 cells of it.
pub fn town_weights(world: &World) -> Vec<f64> {
    let (W, N) = (world.W, world.W * world.H);
    world
        .town_sites
        .iter()
        .map(|&c| {
            let (ty, tx) = ((c / W) as f64, (c % W) as f64);
            let masked: Vec<f64> = (0..N)
                .map(|i| {
                    let near = m::hypot((i / W) as f64 - ty, (i % W) as f64 - tx) < 12.0;
                    world.fertility[i] * if near { 1.0 } else { 0.0 }
                })
                .collect();
            pairwise_sum(&masked)
        })
        .collect()
}

/// Everything in `init_state` between generating the world and `seed_firms`:
/// towns, the first roads and the first land allocation. Returns the state and
/// the prices and wages the first firms are planned with.
pub fn init_before_firms(P: &Params, C: &Content, world: World, rng: &mut Rngs) -> (State, Mat, Vec<f64>) {
    let people = crate::landfall::people(P);
    init_with(P, C, world, rng, people)
}

/// `init_before_firms` with `people` shared among the towns.
fn init_with(P: &Params, C: &Content, world: World, rng: &mut Rngs, people: f64) -> (State, Mat, Vec<f64>) {
    let (W, H) = (world.W, world.H);
    let (N, T, G, Fm) = (W * H, P.T_max, C.G, P.F_max);
    let mut st = State { N, T_max: T, ..State::default() };
    // joint (docs/rules/joint.md): the goods made together, none while the rule is off
    st.joint = crate::joint::start(P, C, T);

    // towns
    st.town_active = vec![false; T];
    st.town_node = vec![0; T];
    st.town_founded = vec![-1; T];
    st.town_new = vec![false; T];
    for (k, &c) in world.town_sites.iter().enumerate() {
        st.town_active[k] = true;
        st.town_node[k] = c;
        let name = town_name(&mut rng.names, site_context(&world, c), &mut st.used_names);
        st.town_name.push(name);
        st.town_founded[k] = C.start_year - 1;
    }
    let wts = town_weights(&world);
    let wsum = pairwise_sum(&wts);
    st.pop = vec![0.0; T];
    for (k, &w) in wts.iter().enumerate() {
        st.pop[k] = people * w / wsum;
    }
    // people (docs/rules/people.md): each town's people by single years of age, before the warm-up
    crate::ages::make(&mut st, P, C.start_year);
    // who works (docs/rules/hands.md): with the people kept by age, hands counted by age from here
    crate::who_works::start(&mut st, P, C.start_year - P.warmup_years);

    // cells
    st.land_use = world.land.iter().map(|&l| if l { land::USE_WILD } else { land::USE_SEA }).collect();
    st.uses = land::Uses::of(C);
    st.cover = world.forest0.clone();
    st.road = vec![0; N];
    st.rail = vec![0; N];
    st.road_quiet = vec![0; N];
    st.firm_at = vec![-1; N];
    st.cell_K_share = vec![0.0; N];
    st.land_rent_only = vec![0.0; N];
    st.derelict_timer = vec![0; N];
    st.cell_rent = vec![0.0; N];
    st.cell_flow = vec![0.0; N];
    st.traffic = vec![0.0; N];
    st.urban = vec![false; N];
    st.urban_res = vec![0.0; N];
    st.water = (0..N).map(|c| world.coast[c] || world.river[c]).collect();
    // land: a lake's shore is by the water too
    if let Some(lf) = &world.landform {
        for c in 0..N {
            st.water[c] = st.water[c] || lf.shore[c];
        }
    }
    st.world = world;

    // firms
    st.F_count = 0;
    // Always leave a place for the next firm in an open-ended game.
    firms::size_register(&mut st, Fm.max(1));
    st.f_order = crate::mat::FirmOrders::zeros(0, G); // create_firm adds the rows as the works open
    works::init(&mut st, C, P); // works: its two tables (empty while it is off)

    // money and markets
    let pop = st.pop.clone();
    st.hh_cash = pop.iter().map(|p| 6.0 * p).collect();
    st.lord_cash = pop.iter().map(|p| 6.0 * p).collect();
    st.merch_cash = pop.iter().map(|p| 2.0 * p).collect();
    st.hh_income = vec![0.0; T];
    st.lord_income = vec![0.0; T];
    st.hh_income_prev = pop.iter().map(|p| 1.8 * p).collect();
    st.lord_income_prev = pop.iter().map(|p| 0.4 * p).collect();
    st.fund_cash = 0.0;
    st.issued = 0.0;
    st.price = Mat::zeros(T, G);
    for t in 0..T {
        st.price.row_mut(t).copy_from_slice(&C.base_price);
    }
    st.pexp = st.price.clone();
    st.lam = Mat::zeros(C.NS + 1, N);
    st.inv = Mat::zeros(T, G);
    st.outflow = Mat::zeros(T, G);
    // each good opens with the stock a head its card in the content says
    let guess: Vec<f64> = (0..G).map(|g| crate::tree::stock0(C, g)).collect();
    for t in 0..T {
        for g in 0..G {
            st.inv[(t, g)] = 2.0 * pop[t] * guess[g];
            st.outflow[(t, g)] = pop[t] * guess[g];
        }
    }
    st.fill = Mat::filled(T, G, 1.0);
    st.wage = (0..T).map(|t| if st.town_active[t] { 2.5 } else { 0.0 }).collect();
    st.tools_mult = vec![1.2; T];
    st.imp_pc = vec![0.006; T];
    st.urban_rent = vec![0.0; T];
    st.urban_pop = pop.iter().map(|p| 0.1 * p).collect();
    // who works (docs/rules/hands.md): the hands counted by age on the rows just made
    let hands: Vec<f64> = (0..T).map(|t| crate::who_works::hands(&st, P, t)).collect();
    st.ag_labor = hands.iter().map(|h| 0.7 * h).collect();
    st.ind_labor = hands.iter().map(|h| 0.08 * h).collect();
    st.y_ratio = vec![1.0; T];
    st.subcost = vec![0.0; T];
    st.food_ratio = vec![0.0; T];

    // knowledge
    st.know = Mat::zeros(T, C.NT);
    for t in 0..T {
        for j in 0..C.NT {
            st.know[(t, j)] = if C.tech_known[j] { 1.0 } else { 0.0 };
        }
    }
    st.tech_year = C.tech_known.iter().map(|&k| if k { C.start_year - 100 } else { -1 }).collect();
    st.tech_town = vec![-1; C.NT];
    st.tech_way = C.tech_known.iter().map(|&k| if k { tech::WAY_START } else { tech::WAY_NONE }).collect();
    st.t_pump = tech_index(C, "steam_pumping");
    st.t_wagon = tech_index(C, "wagonway");
    st.t_rail = tech_index(C, "railway");
    st.t_husb = tech_index(C, "improved_husbandry");
    st.t_fmach = tech_index(C, "farm_machinery");
    st.forestry_sector = (0..C.NS).find(|&s| C.wooded(s)).expect("a sector of the woods (a card whose field is \"forest\")");
    st.method_Q = vec![0.0; C.M];
    st.method_A = vec![1.0; C.M];

    // accumulators
    st.y_acc = vec![0.0; T];
    st.price_acc = Mat::zeros(T, G);
    st.wage_acc = vec![0.0; T];
    st.town_prod = Mat::zeros(T, G);
    st.town_prod_year = Mat::zeros(T, G);
    st.cumprod = vec![0.0; G];
    st.trade_F = Mat::zeros(T, T);
    st.trade_F_year = Mat::zeros(T, T);
    st.food_min_acc = vec![9.0; T];
    st.cell_flow_year = vec![0.0; N];
    st.m_rent = 0.0;
    st.m_invest = 0.0;

    // first roads: tracks between each town and its two nearest neighbours
    land::update_transport(&mut st, C, P);
    let act: Vec<usize> = (0..T).filter(|&t| st.town_active[t]).collect();
    for &i in &act {
        let costs: Vec<f64> = act.iter().map(|&j| st.town_cost[(i, j)]).collect();
        for &jj in argsort(&costs).iter().skip(1).take(2) {
            let j = act[jj];
            let path = tr::path_cells(&st.pred[i], st.town_node[i], st.town_node[j]);
            for c in path {
                if st.world.land[c] {
                    st.road[c] = st.road[c].max(1);
                }
            }
        }
    }
    land::update_transport(&mut st, C, P);
    after_transport(&mut st, C, P);

    let pbar = st.price.clone();
    let wbar = st.wage.clone();
    firms::update_productivity(&mut st, C, P);
    land::update_land_use(&mut st, C, P, C.start_year, &pbar, &wbar, true);
    land::delta_fields(&mut st, C, P);
    // The first firms and the markets of the 1740s already serve the groups'
    // kitchens. Food bought in December stays in those same cupboards in January.
    st.engel.meals.pantry = vec![Default::default(); st.T_max];
    (st, pbar, wbar)
}

/// Bookkeeping that depends on catchments.
pub fn after_transport(st: &mut State, C: &Content, P: &Params) {
    let (N, T) = (st.N, st.T_max);
    let alive: Vec<usize> = (0..st.F_count).filter(|&f| st.f_alive[f]).collect();
    for &f in &alive {
        let ct = st.catch[st.f_cell[f]];
        if ct >= 0 {
            st.f_town[f] = ct as usize;
        }
    }
    let mut town_cells: Vec<Vec<usize>> = vec![Vec::new(); T];
    for c in 0..N {
        if st.catch[c] >= 0 {
            town_cells[st.catch[c] as usize].push(c);
        }
    }
    st.town_cells = town_cells;
    let (H, W) = (st.world.H, st.world.W);
    let mut cnt = vec![0.0; N];
    for &f in &alive {
        cnt[st.f_cell[f]] += 1.0;
    }
    st.any_counts = ndimage::uniform_filter(&cnt, H, W, 5, Mode::Constant).iter().map(|v| v * 25.0).collect();
    let foot: Vec<f64> = alive.iter().map(|&f| works::land_held(st, C, P, f)).collect(); // works: the one sum of a works' land
    let mut ks = vec![0.0; N];
    for (k, &f) in alive.iter().enumerate() {
        ks[st.f_cell[f]] += foot[k];
    }
    st.cell_K_share = ks.iter().map(|&v| v.min(1.0)).collect();
    // the firm with the largest footprint on each cell
    let mut main = vec![-1i64; N];
    for &k in &argsort(&foot) {
        main[st.f_cell[alive[k]]] = alive[k] as i64;
    }
    st.firm_at = main;
    st.cell_firms = cnt;
}

/// The trades that feed the artisans of 1750, by the content's own recipes: in each
/// town, the need of each good on the plan goes up its cheapest known maker at the
/// opening prices (`maker_cost`) to that maker's inputs that a known method makes,
/// and those join the plan after the goods they feed. A smithy of matter's world
/// works wrought iron, so the opening has bloomeries, and the bloomeries' charcoal
/// counts their need. (Until 19 December 2026 the chain was stage 0's, written in:
/// cast iron at 0.55 of the tools and charcoal at 2.3 of the iron, so the opening
/// had charcoal furnaces whose cast iron nobody bought and no maker of the wrought
/// iron its smiths worked: their stock was gone in half a year, and tools stood at
/// forty times their cost for the next fifty; docs/DEVLOG.md, the plant loop.)
/// A good the land gives (ore, timber, stone) is the mines' and the land's.
fn opening_chain(st: &State, C: &Content, pbar: &Mat, wbar: &[f64], plan: &mut Vec<usize>, need: &mut Mat) {
    let made: Vec<bool> = (0..C.G).map(|g| (0..C.M).any(|m| C.tech_known[m] && C.method_makes(m, g))).collect();
    // a good's place in the chain: the longest way down to it from a good on the plan
    // (the content's recipes of 1750 have no loop; a way longer than the goods is one)
    let mut order: Vec<usize> = plan.clone();
    for t in 0..st.T_max {
        if !st.town_active[t] {
            continue;
        }
        let mut level = vec![usize::MAX; C.G];
        let mut stack: Vec<(usize, usize)> = plan.iter().map(|&g| (g, 0)).collect();
        while let Some((g, d)) = stack.pop() {
            if d > C.G || (level[g] != usize::MAX && level[g] >= d) {
                continue;
            }
            level[g] = d;
            if let Some(m) = cheapest_maker(C, pbar.row(t), wbar[t], g) {
                stack.extend((0..C.G).filter(|&h| C.m_in[(m, h)] > 0.0 && made[h] && h != g).map(|h| (h, d + 1)));
            }
        }
        let mut goods: Vec<usize> = (0..C.G).filter(|&g| level[g] != usize::MAX).collect();
        goods.sort_by_key(|&g| (level[g], g));
        for &g in &goods {
            if let Some(m) = cheapest_maker(C, pbar.row(t), wbar[t], g) {
                for h in (0..C.G).filter(|&h| C.m_in[(m, h)] > 0.0 && made[h] && h != g && level[h] > level[g]) {
                    need[(t, h)] += C.m_in[(m, h)] * need[(t, g)];
                }
            }
            if !order.contains(&g) {
                order.push(g);
            }
        }
    }
    *plan = order;
}

/// The known method that makes g most cheaply at the prices `p` and the wage `w`:
/// its inputs, its heat at the cheapest fuel and its hands, a unit (`maker_cost`).
fn cheapest_maker(C: &Content, p: &[f64], w: f64, g: usize) -> Option<usize> {
    (0..C.M).filter(|&m| C.tech_known[m] && C.method_makes(m, g)).min_by(|&a, &b| maker_cost(C, p, w, a).total_cmp(&maker_cost(C, p, w, b)).then(a.cmp(&b)))
}

/// What a unit of method m's run costs at the prices `p` and the wage `w`.
fn maker_cost(C: &Content, p: &[f64], w: f64, m: usize) -> f64 {
    let heat = C.fuel_goods.iter().map(|&f| p[f] / C.heat[f]).filter(|x| x.is_finite() && *x > 0.0).fold(f64::INFINITY, f64::min);
    let heat = if C.m_heat[m] > 0.0 { C.m_heat[m] * heat } else { 0.0 };
    crate::util::pairwise_sum_by(C.G, |h| C.m_in[(m, h)] * p[h]) + heat + C.m_labor[m] * w
}

/// The artisans of 1750: enough smiths, weavers, colliers and furnaces for local demand.
/// A town's need for a trade is split into up to six works, each sited in turn at the
/// best of its candidate cells, each a cell no works of its trade in its town has
/// (`works::first_sites`).
pub fn seed_firms(st: &mut State, C: &Content, P: &Params, rng: &mut Rngs, pbar: &Mat, wbar: &[f64]) {
    let T = st.T_max;
    // what a head of 1750 buys at 2.1 a month by the one rule (wants.rs), at the opening prices
    let servers = C.household_servers(&st.tech_year).into_owned();
    let needs = crate::wants::needs(C, P);
    let mut need = Mat::zeros(T, C.G);
    let (mut low, mut more, mut each) = (vec![0.0; C.S], vec![0.0; C.S], Vec::new());
    for t in 0..T {
        let shop = crate::wants::Shop::at(pbar.row(t), &servers, &needs);
        crate::wants::choose(2.1, &needs, &C.weights, &shop, &vec![0.0; C.S], &mut low, &mut more);
        crate::wants::goods_of(&shop, &low, &more, &mut each);
        for &(_, g, q, _) in &each {
            need[(t, g)] += q * st.pop[t];
        }
    }
    let bricks = C.gi("bricks");
    for t in 0..T {
        need[(t, bricks)] += 0.03 * st.pop[t];
    }
    let mut plan: Vec<usize> = ["tools", "cloth", "iron", "charcoal", "bricks", "services"].iter().map(|n| C.gi(n)).collect();
    // the trades that feed them, by the content's own recipes (`opening_chain`)
    opening_chain(st, C, pbar, wbar, &mut plan, &mut need);
    // tree: the 1750 trades of the goods the port does not have (none under the port)
    for g in crate::tree::seed_plan(C, &mut need) {
        if !plan.contains(&g) {
            plan.push(g);
        }
    }
    let fits = |st: &State, cell, m, K| {
        if works::minimum(C, P, m) > 0.0 { works::cell_fits(st, C, P, cell, m, K) } else { works::water_fits(st, C, cell, m, K) }
    };
    for i in 0..T {
        if !st.town_active[i] {
            continue;
        }
        for &g in &plan {
            let target = need[(i, g)] * 1.25;
            let meths: Vec<usize> = (0..C.M).filter(|&m| C.method_makes(m, g) && C.tech_known[m]).collect();
            let mut best: Option<(f64, usize, usize, f64)> = None;
            for &m in &meths {
                // Split the opening trade between fewer sites where needed.
                // Never give the town extra plant to meet a method's floor.
                let min = works::minimum(C, P, m);
                if target < min {
                    continue;
                }
                let mut n = (target / (2.0 * C.m_K0[m])).ceil().clamp(1.0, 6.0) as usize;
                while n > 1 && target / (n as f64) < min {
                    n -= 1;
                }
                let each = target / n as f64;
                let K = if min > 0.0 { each } else { target.min(2.0 * C.m_K0[m]) };
                let mut cells = firms::candidate_cells(st, C, P, i, m, &mut rng.firms);
                cells.retain(|&c| fits(st, c, m, K));
                if cells.is_empty() {
                    continue;
                }
                let ev = firms::evaluate_sites(st, C, P, i, m, &cells, K, pbar, wbar);
                let j = crate::util::argmax(&ev.roi);
                if best.is_none() || ev.roi[j] > best.unwrap().0 {
                    best = Some((ev.roi[j], m, n, each));
                }
            }
            let Some((_, m, n_firms, K_each)) = best else { continue };
            // works (docs/rules/works.md, part G): the cells this trade has taken in this town
            let mut taken: Vec<usize> = Vec::new();
            for _ in 0..n_firms {
                let mut cells = firms::candidate_cells(st, C, P, i, m, &mut rng.firms);
                if cells.is_empty() {
                    break;
                }
                cells = crate::works::first_sites(st, i, cells, &taken);
                cells.retain(|&c| fits(st, c, m, K_each));
                if cells.is_empty() {
                    break;
                }
                let ev = firms::evaluate_sites(st, C, P, i, m, &cells, K_each, pbar, wbar);
                let j = crate::util::argmax(&ev.roi);
                let rent_bid_one = ev.rent_bid[j];
                let reason = firms::reason_record(st, i, m, cells[j], &ev, j, K_each, C.start_year - 1, "old");
                let cost_m = K_each * crate::content::revenue(&C.method_outputs[m], |g| pbar[(i, g)]);
                let Some(fid) = firms::create_firm(
                    st,
                    C,
                    P,
                    &mut rng.firms,
                    i,
                    m,
                    cells[j],
                    K_each,
                    rent_bid_one,
                    reason,
                    C.start_year - 1,
                    6.0 * cost_m,
                    None,
                    None,
                ) else {
                    break;
                };
                st.f_K[fid] = K_each;
                st.f_order.clear_row(fid);
                st.f_order_K[fid] = 0.0;
                st.f_u[fid] = 0.8;
                taken.push(cells[j]);
            }
            st.same_counts = firms::same_method_counts(st, C);
        }
    }
    after_transport(st, C, P);
    land::delta_fields(st, C, P);
}

/// Traffic wears tracks; busy tracks become roads, roads become turnpikes.
pub fn update_roads(st: &mut State, C: &Content, P: &Params, year: i64) {
    let N = st.N;
    let mut traffic = vec![0.0; N];
    for i in 0..st.T_max {
        if !st.town_active[i] {
            continue;
        }
        let fl: Vec<f64> = (0..N).map(|c| if st.catch[c] == i as i64 { st.cell_flow[c] } else { 0.0 }).collect();
        if pairwise_sum(&fl) <= 0.0 {
            continue;
        }
        // Python walks the reachable cells by falling distance; the search's settle
        // order backwards is also children before parents (sums agree to rounding)
        let order: Vec<usize> = st.settle[i].iter().rev().map(|&c| c as usize).collect();
        tr::tree_traffic(&st.pred[i], &order, &fl, &mut traffic);
    }
    let mut F = st.trade_F_year.clone();
    for (f, c) in F.data.iter_mut().zip(&st.town_cost.data) {
        if !c.is_finite() {
            *f = 0.0;
        }
    }
    tr::pair_traffic(&st.pred, &st.town_node, &F, &mut traffic);
    for c in 0..N {
        if !st.world.land[c] {
            traffic[c] = 0.0;
        }
    }
    // haulage (docs/rules/haulage.md): the squares a train passed between where it
    // was boarded and left are laid with its weight, and from 1901 a road is worn
    // by what went over it by road
    let wear = crate::haulage::wear(st, P, year, &mut traffic);
    let mut wear = wear.unwrap_or_else(|| traffic.clone());
    for c in 0..N {
        if !st.world.land[c] {
            wear[c] = 0.0;
        }
    }
    let worn = &wear;
    // highways (docs/rules/highways.md): the weight by road, which the state's sums read
    crate::highways::note_wear(st, worn);
    let [t1, t2, t3] = P.road_thresholds;
    let thr = [0.0, t1, t2, t3];
    let keeping = crate::lorry::keeping(st, C, P, year);
    for c in 0..N {
        let lvl = (worn[c] >= t1) as u8 + (worn[c] >= t2) as u8 + (worn[c] >= t3) as u8;
        if lvl > st.road[c] {
            st.road[c] = lvl;
        }
        let quiet = st.road[c] > 0 && worn[c] < 0.2 * thr[st.road[c] as usize];
        st.road_quiet[c] = if quiet { st.road_quiet[c] + 1 } else { 0 };
        // the lorry (docs/rules/tasks.md, "The lorry"): from 1901 (`lorry.keep_from`), or from the
        // motor vehicle's find (`lorry.from_motor`), a made road or a turnpike is kept
        if st.road_quiet[c] >= 6 && !crate::lorry::kept(keeping, st.road[c]) {
            st.road[c] -= 1;
            st.road_quiet[c] = 0;
        }
    }
    st.traffic = traffic;
    st.cell_flow.iter_mut().for_each(|v| *v = 0.0);
}

/// The yearly step: people, knowledge, roads, transport, land, firms and railways.
/// With `warm`, the 1740s warm-up: no growth, discoveries, new towns or railways.
#[allow(clippy::too_many_arguments)]
pub fn yearly(st: &mut State, C: &Content, P: &Params, rng: &mut Rngs, year: i64, events: &mut Vec<Event>, warm: bool) {
    let (N, T) = (st.N, st.T_max);
    let mut pbar = st.price_acc.clone();
    pbar.data.iter_mut().for_each(|v| *v /= 12.0);
    let mut wbar: Vec<f64> = st.wage_acc.iter().map(|v| v / 12.0).collect();
    st.pbar = pbar.clone();
    st.wbar = wbar.clone();
    st.price_acc.fill(0.0);
    st.wage_acc.iter_mut().for_each(|v| *v = 0.0);
    st.trade_F_year = st.trade_F.clone();
    st.trade_F.fill(0.0);
    st.town_prod_year = st.town_prod.clone();
    st.town_prod.fill(0.0);
    let ag_w: Vec<f64> = (0..st.ex_cell.len()).map(|u| if st.ex_sector[u] <= 2 { st.ex_labor[u] } else { 0.0 }).collect();
    st.ag_labor = bincount(&st.ex_town, &ag_w, T);
    let ind_w: Vec<f64> = (0..st.f_alive.len()).map(|f| if st.f_alive[f] { st.f_labor[f] } else { 0.0 }).collect();
    st.ind_labor = bincount(&st.f_town, &ind_w, T);
    st.cell_labor = bincount(&st.ex_cell, &st.ex_labor, N);

    // the turn timed (`turn_times`, off unless asked): the yearly step part by part
    use crate::turn_times::{time, Step};
    let mut founded = Vec::new();
    if !warm {
        time(Step::YearlyPeople, || {
            people::growth(st, C, P, year, events);
            people::migration(st, C, P, year);
        });
        time(Step::YearlyTech, || tech::discovery(st, C, P, &mut rng.tech, year, events));
        // towns founded (docs/rules/towns-founded.md): the founding rule runs below, once the year's roads are known
    } else {
        st.y_ratio = st.y_acc.iter().map(|v| v / 12.0).collect();
        st.y_acc.iter_mut().for_each(|v| *v = 0.0);
        st.food_min_acc.iter_mut().for_each(|v| *v = 9.0);
        st.engel.meals.new_year();
    }
    time(Step::YearlyTech, || tech::diffusion(st, C, P));
    st.cell_flow_year = st.cell_flow.clone();
    time(Step::YearlyRoads, || update_roads(st, C, P, year));
    // traffic (docs/rules/traffic.md): the same carting once more, link by link; it only watches
    time(Step::YearlyTraffic, || crate::traffic::year(st, P, year, warm));
    // crossings (docs/rules/crossings.md): the year's traffic over water, and the bridges it pays for
    time(Step::YearlyCrossings, || crate::crossings::yearly(st, C, P, year, warm));
    // ports (docs/rules/ports.md): the year's weight through the shore, and the berths it pays for
    time(Step::YearlyPorts, || crate::ports::yearly(st, C, P, year, warm));
    // highways (docs/rules/highways.md): the year's through traffic, and the state's ways that pay
    time(Step::YearlyHighways, || crate::highways::yearly(st, C, P, year, warm));
    // canals (docs/rules/canals.md): what the year's goods put on the water, on the
    // paths they took (before the paths are worked out again)
    time(Step::YearlyCanals, || crate::canals::year_traffic(st, C, P, year, warm));
    if !warm {
        founded = time(Step::YearlyFounding, || crate::peopling::found_towns(st, C, P, year, events));
        // people: what each cell paid to reach its market, before the paths are worked out again
        st.pp_dcatch_was = st.dcatch.clone();
    }
    // towns: a new town's year is its donor's. Here, after the founding rule has
    // run and while the market areas are still last year's
    towns::new_town_year(st, P, &founded, &mut pbar, &mut wbar);
    crate::machines::new_towns(st, &founded);
    // by month: a new town's last twelve months are that year, as just set
    crate::by_month::new_towns(st, &founded);
    st.prev_catch = st.catch.clone();
    // haulage (docs/rules/haulage.md): the year the cost graph is made at the close of
    crate::haulage::year(st, year);
    land::update_transport(st, C, P);
    // people: households go with their cells every year, not only at a founding
    if !warm {
        let changed = time(Step::YearlyFounding, || crate::peopling::move_with_cells(st, C, P));
        // the news when a district changes its market town (docs/rules/towns-founded.md)
        crate::peopling::district_news(st, P, year, &changed, events);
    }
    time(Step::YearlyAfterTransport, || after_transport(st, C, P));
    // city (docs/rules/ground.md): after 1900, works are more productive in larger towns
    crate::city::year_scale(st, P, year);
    crate::turn_times::time(crate::turn_times::Step::Productivity, || firms::update_productivity(st, C, P));
    // the turn timed (`turn_times`, off unless asked): one refresh of
    // `same_counts` on its own, read by nothing
    if crate::turn_times::on() {
        crate::turn_times::time(crate::turn_times::Step::SameCounts, || std::hint::black_box(firms::same_method_counts(st, C)));
    }
    crate::turn_times::time(crate::turn_times::Step::LandUse, || {
        land::update_land_use(st, C, P, year, &pbar, &wbar, false);
        time(Step::LandDelta, || land::delta_fields(st, C, P));
    });
    // the far cost (docs/rules/far-cost.md): c on every land square, read by nothing (nothing while off)
    time(Step::YearlyFar, || crate::far::year(st, C, P, year, &pbar, &wbar));
    // by month (src/by_month.rs): each works was reviewed, and each town's
    // entrants came, in its own month, and the year's lists hold what its months
    // did; only the ground turns here (and the year's tally of what was added,
    // which the room's store no longer reads). The warm-up reviews and enters
    // at the year's end, as ever.
    let by_month = !warm;
    let closed = if by_month {
        crate::works::year_room(st, C, P);
        st.bm.closed.clone()
    } else {
        st.new_firms_year.clear();
        st.closed_year.clear();
        crate::turn_times::time(crate::turn_times::Step::Review, || firms::review(st, C, P, &mut rng.firms, year, &pbar, &wbar))
    };
    if !by_month {
        crate::turn_times::time(crate::turn_times::Step::Entry, || firms::entry(st, C, P, &mut rng.firms, year, &pbar, &wbar, None));
    }
    time(Step::YearlyAfterTransport, || after_transport(st, C, P));
    // harvest: the books close on the year's crop and the coming year's weather is
    // drawn, on the land as it has just been shared out
    time(Step::YearlyHarvest, || harvest::yearly(st, C, P, &mut rng.harvest, year, events, warm));
    if !warm {
        crate::turn_times::time(crate::turn_times::Step::RailPlan, || crate::railways::plan(st, C, P, year, &pbar, events));
        // canals (docs/rules/canals.md): their promoters look round too
        time(Step::YearlyCanals, || crate::canals::plan(st, C, P, year, &pbar, events));
        notable_closures(st, C, P, &closed, year, events);
    }
}

pub fn notable_closures(st: &State, C: &Content, _P: &Params, closed: &[usize], year: i64, events: &mut Vec<Event>) {
    let big: Vec<usize> = closed.iter().copied().filter(|&f| st.f_K[f] > 1.5 * C.m_K0[st.method(f)]).collect();
    for &fid in big.iter().take(2) {
        let i = st.f_town[fid];
        let title = format!("{} closes", st.f_name[fid]);
        let mut ev = Event::new(
            year as f64 + 0.9,
            "closure",
            0.4,
            title,
            format!(
                "The {} near {}, open since {}{}, can no longer cover its costs.",
                C.method_label[st.method(fid)].to_lowercase(),
                st.town_name[i],
                st.f_born[fid],
                // chronicle: a works named after another town says why (nothing while it is off)
                crate::chronicle::named_when(st, C, _P, fid, i)
            ),
        );
        ev.town = Some(i);
        ev.cell = Some(st.f_cell[fid]);
        ev.firm = Some(fid);
        events.push(ev);
    }
}

/// Everything a run produces. Python: the dict `run()` returns.
#[derive(Clone, Debug)]
pub struct RunResult {
    pub state: State,
    pub content: Content,
    pub params: Params,
    pub events: Vec<Event>,
    pub rec: Record,
}

/// A run in progress: the state plus what the loop around it keeps.
#[derive(Clone, Debug)]
pub struct Sim {
    pub st: State,
    pub content: Content,
    pub params: Params,
    pub rngs: Rngs,
    pub events: Vec<Event>,
    pub rec: Record,
    /// The next year to simulate.
    pub year: i64,
    pub end_year: i64,
    /// Months recorded so far (the observer's time index).
    pub t: usize,
    /// Check every month that money only changed by what was issued (as Python's run does).
    pub check_money: bool,
}

/// The founders' sums of each works at work at the start, counted again at the
/// warm-up's last year of prices and wages (`st.pbar`, `st.wbar`) on its own site
/// and capacity. Only the card reads them: nothing in the history moves.
fn reprice_old_reasons(st: &mut State, C: &Content, P: &Params) {
    if st.pbar.rows != st.T_max || st.wbar.len() != st.T_max {
        return;
    }
    let (pbar, wbar) = (st.pbar.clone(), st.wbar.clone());
    for f in 0..st.f_alive.len() {
        if !st.f_alive[f] || st.f_reason[f].kind != "old" || st.f_K[f] <= 0.0 {
            continue;
        }
        let (i, m, cell, K) = (st.f_town[f], st.method(f), st.f_cell[f], st.f_K[f]);
        let ev = firms::evaluate_sites(st, C, P, i, m, &[cell], K, &pbar, &wbar);
        st.f_reason[f] = firms::reason_record(st, i, m, cell, &ev, 0, K, C.start_year - 1, "old");
    }
}

/// World, warm-up and the 1750 baselines: everything before the first recorded month.
/// Panics where `try_start` refuses.
pub fn start(P: &Params, content: Content) -> Sim {
    try_start(P, content).unwrap_or_else(|e| panic!("{e}"))
}

/// `start`, refusing with an error a content no game is made from
/// (`tree::content`: a method or a sector that makes two goods among them).
pub fn try_start(P: &Params, content: Content) -> Result<Sim, String> {
    // tree: the content a run is played on is the one given with the game's
    // overlay laid over it as far as P.tree.stage says (not at all under the port)
    let content = crate::tree::content(P, content)?;
    let (st, rngs) = init_state(P, &content);
    Ok(start_from(P, content, st, rngs))
}

/// `start` from a given initial state and streams (the replay test uses
/// Python's world and draws).
pub fn start_from(P: &Params, content: Content, mut st: State, mut rngs: Rngs) -> Sim {
    let mut C = content;
    let y0 = C.start_year;
    let y1 = P.end_year.unwrap_or(C.end_year);
    C.end_year = y1;
    // warm-up: the 1740s settle into an equilibrium nobody records
    for wy in 0..P.warmup_years {
        for _ in 0..12 {
            econ::step_month(&mut st, &C, P);
        }
        yearly(&mut st, &C, P, &mut rngs, y0 - P.warmup_years + wy, &mut Vec::new(), true);
    }
    st.cumprod_1750 = st.cumprod.clone();
    // the works at work in 1750 were placed on the start's table, where a good
    // nobody had yet traded is priced at nothing; their sums shown on a works'
    // card are counted again at the warm-up's last prices, as the market had them
    reprice_old_reasons(&mut st, &C, P);
    // joint: the warm-up threw nothing away that any year counts
    crate::joint::after_warmup(&mut st);
    let rate: Vec<f64> = st.cumprod.iter().map(|v| v / P.warmup_years.max(1) as f64).collect();
    let mut disc = C.tech_disc.clone();
    for t in 0..C.NT {
        for g in 0..C.G {
            let v = disc[(t, g)];
            if v < 0.0 {
                let x = -v * rate[g];
                disc[(t, g)] = if x <= 0.0 { 1e18 } else { x };
            }
        }
    }
    st.disc_X0 = disc;
    st.cumprod.iter_mut().for_each(|v| *v = 0.0);
    let ms = &st.month_stats;
    let mut basket = vec![0.0; C.G];
    let mut lord = vec![0.0; C.G];
    for t in 0..st.T_max {
        for g in 0..C.G {
            basket[g] += ms.hh_got[(t, g)];
            lord[g] += ms.lord_got[(t, g)];
        }
    }
    for g in 0..C.G {
        basket[g] += lord[g];
    }
    st.cpi_basket = basket;
    st.cpi_base_prices = observer::national_prices(&st);
    let T = st.T_max;
    let w: Vec<f64> = (0..T).map(|t| st.wage[t] * st.pop[t] * if st.town_active[t] { 1.0 } else { 0.0 }).collect();
    let pa: Vec<f64> = (0..T).map(|t| if st.town_active[t] { st.pop[t] } else { 0.0 }).collect();
    st.wage_base = pairwise_sum(&w) / pairwise_sum(&pa).max(1.0);
    // longrun: the chain and the wage scale start here, at 1
    crate::longrun::start(&mut st, P, y0);
    // linked (docs/rules/gauges.md): the first link is the warm-up's last month, as the basket is
    crate::linked::start(&mut st, &C, P);
    // ages (docs/rules/people.md): each town's schooling bought with the warm-up's incomes
    let y_start = st.y_ratio.clone();
    crate::ages::start(&mut st, P, &y_start);
    // who works: the first year counted on the warm-up's incomes
    crate::who_works::start(&mut st, P, y0);
    let n_years = (y1 - y0 + 1) as usize;
    observer::init(&mut st, &C, P, n_years * 12);
    let rec = record::init(&st, &C, P, n_years);
    // accounts: the books open on the warmed-up economy
    crate::accounts::init(&mut st, &C, P);
    // gauges: read off the books at each year's end (docs/rules/gauges.md)
    crate::gauges::init(&mut st, P);
    // reckoning: what each good costs to make here, at each year's end (docs/rules/reckoning.md)
    crate::reckoning::init(&mut st, P);
    // owners: the year's sums begin here, as the books do (the warm-up's shares stand)
    crate::owners::start(&mut st);
    // squares (docs/rules/squares.md): the place of what stands as the run opens
    // courses (docs/rules/courses.md): the places and courses of the roads that stand
    crate::courses::open(&mut st, &C, P, y0);
    crate::squares::open(&mut st, &C, P, y0);
    // by month (src/by_month.rs): each works standing takes its month, and the
    // ring of prices and wages opens on the warm-up's last year
    crate::by_month::start(&mut st, &C, P);
    st.money_start = econ::money_total(&st);
    st.issued = 0.0;
    // state: the warm-up's rents are nobody's to tax
    st.purse.rent_town.clear();
    // the turn timed (`turn_times`, off unless asked): from the first recorded month
    crate::turn_times::start_run();
    // engel: the lean's date (the warm-up's months ran with none, and lean nowhere)
    st.engel.year_now = y0;
    if P.market_news.enabled {
        crate::market_news::start(&mut st, &C);
    }
    Sim { st, content: C, params: P.clone(), rngs, events: Vec::new(), rec, year: y0, end_year: y1, t: 0, check_money: true }
}

/// One month of the recorded run: the economy, railway construction, the money check, the observer.
pub fn run_month(sim: &mut Sim, month: usize) -> Result<(), String> {
    run_month_ledger(sim, month).map(|_| ())
}

/// `run_month`, giving back the month's ledger of buyers (ledger.rs): what each
/// line asked and got. For the examples that trace a market (`examples/plant_loop.rs`).
pub fn run_month_ledger(sim: &mut Sim, month: usize) -> Result<crate::ledger::Ledger, String> {
    // the turn timed (`turn_times`, off unless asked)
    let _timed = crate::turn_times::timer(crate::turn_times::Step::Months);
    let Sim { st, content: C, params: P, events, year, rngs, .. } = sim;
    // state (docs/rules/state.md): last year's acts are news as they come into force
    if month == 0 {
        crate::purse::announce(st, P, *year, events);
    }
    let ledger = econ::month_ledger(st, C, P);
    // state (docs/rules/state.md, "The rate on rent"; docs/rules/relief.md): the rate on
    // rent and the parish's poor rate, each taken of the month's rents
    crate::purse::rents(st, C, P);
    // the turn timed (`turn_times`, off unless asked): what follows the market, apart
    let mut laps = crate::turn_times::laps();
    // longrun (docs/rules/longrun.md): the month goes into the year's link of the
    // chain, and December's closes it and sets next year's anchor
    crate::longrun::note_month(st, C, P);
    crate::railways::progress(st, C, P, sim.year as f64 + (month as f64 + 0.5) / 12.0, events);
    // canals (docs/rules/canals.md): canals that are dug open
    crate::canals::progress(st, C, P, sim.year as f64 + (month as f64 + 0.5) / 12.0, events);
    // crossings (docs/rules/crossings.md): bridges that are built open
    crate::crossings::month(st, C, P, sim.year as f64 + (month as f64 + 0.5) / 12.0, events);
    // ports (docs/rules/ports.md): berths that are built open
    crate::ports::month(st, C, sim.year as f64 + (month as f64 + 0.5) / 12.0, events);
    // highways (docs/rules/highways.md): the treasury pays its works, and finished ones open
    crate::highways::month(st, C, P, sim.year as f64 + (month as f64 + 0.5) / 12.0, events);
    crate::turn_times::lap(&mut laps, crate::turn_times::Step::MonthAfter);
    // by month (src/by_month.rs): the works whose month it is are reviewed on their own twelve months
    crate::turn_times::time(crate::turn_times::Step::MonthByMonth, || crate::by_month::month(st, C, P, &mut rngs.firms, sim.year, month));
    laps = crate::turn_times::laps();
    st.money_now = econ::money_total(st);
    if sim.check_money {
        check_money(st, sim.year, month)?;
    }
    observer::record_month(st, C, P, sim.t);
    crate::turn_times::lap(&mut laps, crate::turn_times::Step::MonthAfter);
    sim.t += 1;
    Ok(ledger)
}

/// The month's money check, on `st.money_now` as `run_month` has just counted it:
/// the island's money is what it started with, and what was issued, and what the
/// hand made or unmade, and nothing else.
pub fn check_money(st: &State, year: i64, month: usize) -> Result<(), String> {
    // run_month counts from zero. Show the calendar month in the report.
    let month = month + 1;
    // A value that is not a number (NaN) compares false with everything, so the
    // two tests below would let it through, and an island whose money had become
    // one would run on with it. Every term is looked at first, and a purse that
    // is not a finite number is named.
    if !st.money_now.is_finite() {
        let place = money_not_finite(st).unwrap_or_else(|| "the region's money".into());
        return Err(format!("{place} is {} in {year}-{month:02}, and a run cannot go on from there", not_finite(st.money_now)));
    }
    for (what, v) in [("the region's money at the start", st.money_start), ("the money issued", st.issued), ("the hand's account of money", st.by_hand.money)] {
        if !v.is_finite() {
            return Err(format!("{what} is {} in {year}-{month:02}, and a run cannot go on from there", not_finite(v)));
        }
    }
    // A money stock below nothing cannot come of the issue of new money, a
    // share of the money as the month began (`money.rs`), so it is a purse
    // driven under nought by what it paid. An island in that state is past
    // saving, so the run stops here and says so, where the check below would
    // allow a millionth of one unit and read the purses' rounding as money
    // lost.
    if st.money_now < 0.0 {
        return Err(format!(
            "the region's money went below nothing in {year}-{month:02} ({:.6e}), and a run cannot go on from there",
            st.money_now
        ));
    }
    // the hand (docs/designs/sandbox.md at v0.6.0): money made or unmade by an edit is
    // booked in its own account, which is 0.0 in a run with no edits
    let drift = st.money_now - (st.money_start + st.issued + st.by_hand.money);
    if drift.abs() >= 1e-6 * st.money_now.max(1.0) {
        return Err(format!("money not conserved: drift {drift:.6e} in {year}-{month:02}"));
    }
    Ok(())
}

/// "not a number (NaN)" or "infinite (inf)", for a value that is not finite.
fn not_finite(v: f64) -> String {
    if v.is_nan() { "not a number (NaN)".into() } else { format!("infinite ({v})") }
}

/// The first purse `econ::money_total` counts whose value is not a finite number, named.
fn money_not_finite(st: &State) -> Option<String> {
    let town = |t: usize| st.town_name.get(t).cloned().unwrap_or_else(|| format!("{t}"));
    let pools: [(&str, &[f64]); 6] = [
        ("the households' cash", &st.hh_cash),
        ("the hauliers' till", &st.tasks.cart_till),
        ("the landlords' cash", &st.lord_cash),
        ("the merchants' cash", &st.merch_cash),
        ("the households' income", &st.hh_income),
        ("the landlords' income", &st.lord_income),
    ];
    for (what, v) in pools {
        if let Some(t) = v.iter().position(|x| !x.is_finite()) {
            return Some(format!("{what} of town {t} ({})", town(t)));
        }
    }
    if let Some(f) = st.f_cash.iter().position(|x| !x.is_finite()) {
        return Some(format!("the cash of works {f}"));
    }
    if !st.fund_cash.is_finite() {
        return Some("the fund's cash".into());
    }
    if let Some(k) = st.projects.iter().position(|pr| !pr.cash.is_finite()) {
        return Some(format!("the cash of project {k}"));
    }
    None
}

/// Twelve months, then the yearly step, the observer's detectors and the yearly snapshot.
pub fn run_year(sim: &mut Sim) -> Result<(), String> {
    for month in 0..12 {
        run_month(sim, month)?;
    }
    end_year(sim);
    Ok(())
}

/// The year's end, once its twelve months have been played with `run_month`:
/// the yearly step, the observer's detectors and the yearly snapshot. A game
/// played a month at a time (`save::Game::month`) calls this after December.
pub fn end_year(sim: &mut Sim) {
    let year = sim.year;
    // the turn timed (`turn_times`, off unless asked): the year's line goes to stderr at its end
    let timed = crate::turn_times::timer(crate::turn_times::Step::YearEnd);
    let Sim { st, content: C, params: P, rngs, events, rec, .. } = sim;
    // each system of the year's end timed on its own (`turn_times`, off unless asked)
    use crate::turn_times::{time, Step};
    // (the towns the year's hunger tells of, before the yearly step clears the month's measure)
    let hungry = people::hungry_towns(st, year);
    crate::turn_times::time(crate::turn_times::Step::Yearly, || yearly(st, C, P, rngs, year, events, false));
    // accounts: the year's books close on the year's prices, works and owners
    // joint (docs/rules/joint.md): the year's table of goods thrown away, timed with the books
    time(Step::EndBooks, || {
        crate::accounts::close_year(st, C, P, year);
        crate::joint::close_year(st, year);
    });
    // the year's hunger says what carting took of what the hungry towns bought, from the books just closed
    if !hungry.is_empty() {
        people::famine_carting(st, year, &hungry, events);
    }
    // tasks (docs/rules/tasks.md): the year's machines, before the gauges read
    // their book; and what is found for the next year
    time(Step::EndTasks, || crate::tasks::close_year(st, C, P, year));
    // machines: the ceiling's ramp for the next year (a stand-in, off unless set)
    time(Step::EndMachines, || crate::machines::close_year(st, P, year + 1));
    // reckoning: what each good costs to make or bring in each town, read by the gauges
    time(Step::EndReckoning, || crate::reckoning::close_year(st, C, P, year));
    // gauges: read off the books just closed
    time(Step::EndGauges, || crate::gauges::close_year(st, C, P, year));
    // owners: who holds the works and who was paid by them (docs/rules/owners.md)
    time(Step::EndOwners, || crate::owners::close_year(st, C, P, year));
    // pay (docs/rules/pay.md): each class's pay reckoned from the tasks' record, watched only
    time(Step::EndPay, || crate::pay::close_year(st, C, P, year));
    // ages (docs/rules/people.md): every row held to its town's people, and the year's figures
    time(Step::EndAges, || crate::ages::close_year(st, C, P, year));
    // state (docs/rules/state.md): the year put away, the book read, and next
    // year's laws, teachers, pensioners and rate on pay, on the ages just closed
    time(Step::EndPurse, || crate::purse::close_year(st, C, P, year));
    // laws by voice (docs/rules/voice.md): the rent's part the voice holds, which the month reads
    crate::voice::mirror(st, P);
    // who works (docs/rules/hands.md): each town's people in work for next
    // year, counted by age on the ages, the schools and the pension just set
    time(Step::EndWhoWorks, || crate::who_works::close_year(st, P, year));
    // care (docs/rules/care.md): the watcher's year, after December's month
    time(Step::EndCare, || crate::care::end_year(st, C, P, year));
    // squares (docs/rules/squares.md): the place of what the books now hold; read by no rule
    // courses (docs/rules/courses.md): the ways the carts wore, their places and courses; read by no rule
    time(Step::EndCourses, || crate::courses::close_year(st, C, P, year));
    // the railway's course (docs/rules/railways.md): the year's points and courses; read by no rule
    time(Step::EndRailCourse, || crate::rail_course::close_year(st, year));
    time(Step::EndSquares, || crate::squares::close_year(st, C, P, year));
    time(Step::EndObserver, || observer::yearly(st, C, P, year, events));
    // engel: the date the lean reads in next year's months, whatever the switches
    st.engel.year_now = year + 1;
    // chronicle: the towns' stories, and the decades ranked with what the year added
    time(Step::EndChronicle, || crate::chronicle::yearly(st, C, P, year, events));
    time(Step::EndRecord, || {
        record::snapshot(rec, st, C, P, (year - C.start_year) as usize);
        harvest::snapshot(rec, st, P, (year - C.start_year) as usize);
        crate::mines::snapshot(rec, st, (year - C.start_year) as usize); // mines: the year's workings
    });
    sim.year += 1;
    drop(timed);
    crate::turn_times::year_done(year);
}

pub fn finish(sim: Sim) -> RunResult {
    crate::turn_times::run_done();
    let mut events = sim.events;
    events.sort_by(|a, b| a.year.total_cmp(&b.year));
    // chronicle: the marks a live game has reached, on the sorted list
    crate::chronicle::rank(&mut events, &sim.params, sim.content.start_year, sim.content.end_year, sim.year - 1);
    RunResult { state: sim.st, content: sim.content, params: sim.params, events, rec: sim.rec }
}

/// The whole history, with progress on stderr if asked. Errors if money is not conserved.
pub fn run_with(P: &Params, content: Content, progress: bool, check_money: bool) -> Result<RunResult, String> {
    let mut sim = try_start(P, content)?;
    sim.check_money = check_money;
    while sim.year <= sim.end_year {
        run_year(&mut sim)?;
        if progress && (sim.year % 10 == 0 || sim.year > sim.end_year) {
            eprintln!("year {} of {}", sim.year - 1, sim.end_year);
        }
    }
    Ok(finish(sim))
}

/// `run(params)`: the whole history in one call, with the content shipped in `data/content.toml`.
pub fn run(P: &Params) -> RunResult {
    run_with(P, default_content(), false, true).unwrap_or_else(|e| panic!("{e}"))
}
