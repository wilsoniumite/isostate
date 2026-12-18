//! Gauges on the books: work's share of income and of spending, what ownership
//! costs and who owns what (`docs/rules/gauges.md`).
//!
//! The books (`accounts.rs`) say who was paid what in a year. The gauges read
//! a closed year of them and reckon what the books alone cannot say: of a unit
//! of each good's price, how much comes to rest as wages, as rent and as the
//! owners' and merchants' part once every good it was made from is followed
//! back through its own makers; work's share of income net of the plant worn
//! out; the share of what the island spends that is paid out as wages; a floor
//! under work's share; the labour inside a machine; what a wage buys of made
//! goods and of raw ones; and the families' part of the works and the land.
//!
//! It is an observer of an observer. Nothing in the economy reads
//! `State::gauges`, no random number is drawn, and a run with the gauges on is
//! the same run, number for number, as one with them off (`tests/gauges.rs`).
//! It needs the books: with `accounts.enabled` off it does nothing at all.

use serde::{Deserialize, Serialize};

use crate::accounts::{self, KG, KL, KM, KT};
use crate::content::Content;
use crate::families;
use crate::observer::Series;
use crate::params::Params;
use crate::state::State;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct GaugesParams {
    /// Read the gauges off each year's books (needs `accounts.enabled`).
    pub enabled: bool,
}

impl crate::params::Rule for GaugesParams {
    const SWITCH: Option<&'static str> = Some("enabled");
}

impl Default for GaugesParams {
    /// Off: the game without this rule.
    fn default() -> GaugesParams {
        GaugesParams { enabled: false }
    }
}

impl GaugesParams {
    /// The game's gauges.
    pub fn game() -> GaugesParams {
        GaugesParams { enabled: true }
    }
}

/// Years a method counts as new work after it is found.
pub const NEW_WORK_YEARS: i64 = 40;

/// A good worth less than this share of everything made in the year is taken
/// as not made, and its price is not followed back (`reckon`).
pub const MADE_AT_LEAST: f64 = 1e-5;

/// The gauges' series: the year's figure in all twelve of its months, written
/// when the year's books close (NaN until then), as the books' own are.
pub const SERIES: [(&str, &str, &str); 17] = [
    ("gauge_work_net", "Work's share of income net of wear", "share"),
    ("gauge_invest_share", "Investment's share of spending", "share"),
    ("gauge_spend_work", "Share of spending paid out as wages", "share"),
    ("gauge_basket_work", "Share of households' spending paid out as wages", "share"),
    ("gauge_spend_by_pay", "Share of spending paid for out of pay", "share"),
    ("gauge_floor", "Floor under work's share", "share"),
    ("gauge_plant_years", "Works in years of income", "years"),
    ("gauge_labour_in_machinery", "Labour inside machinery", "share"),
    ("gauge_labour_in_plant", "Labour inside new plant", "share"),
    ("gauge_fork_made", "What a wage buys of made goods (first year = 1)", "ratio"),
    ("gauge_fork_raw", "What a wage buys of raw goods (first year = 1)", "ratio"),
    ("gauge_fork_all", "What a wage buys of all goods (first year = 1)", "ratio"),
    ("gauge_hand_hours", "Hours worked over hours by hand", "share"),
    ("gauge_new_work", "Hands in methods found in forty years", "share"),
    ("gauge_lost_services", "Services made and lost", "share"),
    ("gauge_families_works", "Families' share of the works", "share"),
    ("gauge_families_land", "Families' share of the land", "share"),
];

/// One good's place in the year's cost system, island-wide. Shares are of
/// the value of what was made (at the prices of the towns it was made in) and
/// of the carting paid to take it between towns.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct GoodCost {
    pub good: usize,
    pub name: String,
    /// What it was worth, made and carted between towns, in the year.
    pub value: f64,
    /// Of a unit of its price: wages (its carters' and managers' pay among
    /// them), rent, and the rest (the owners' profit after wear, and the
    /// merchants' spread). With `inputs` they add up to one.
    pub wages: f64,
    pub rent: f64,
    pub rest: f64,
    /// Of a unit of its price, each good it was made from, in the content's
    /// order: materials, fuel, the land's machinery and rails, and the plant
    /// worn out (`wear`, which is among them).
    pub inputs: Vec<f64>,
    pub wear: f64,
    /// The same unit followed back through every good it was made from, as the
    /// reckoning has it (docs/rules/reckoning.md): of its reckoned price in each
    /// town, hours and carriage as wages, ground as rent and waiting as the
    /// rest, weighted by what the towns spent on it. They add up to one.
    pub chain_wages: f64,
    pub chain_rent: f64,
    pub chain_rest: f64,
    /// Spoiled in store over made, by quantity.
    pub lost: f64,
    /// Worker-months a unit in works now, over worker-months a unit by the
    /// good's hand method (the method of the first year that takes the most
    /// work). NaN for a good made on the land or with no hand method.
    pub hand_hours: f64,
}

/// One town's gauges.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct TownGauge {
    pub town: usize,
    /// Pay over the income earned in the town (pay, its works' profit, its
    /// merchants' takings, its rents).
    pub work_gross: f64,
    /// The share of what was bought in the town that comes to rest as wages,
    /// through the town's own chain (the reckoning's).
    pub spend_work: f64,
}

/// The gauges of one year. Shares are of the year's totals.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct GaugeYear {
    pub year: i64,
    // ---- work's share of income
    /// The books' `share_work`: the wage bill over income.
    pub work_gross: f64,
    /// The plant worn out in the year: every works' capacity times
    /// `depreciation` times what a unit of capacity costs at the year's prices.
    pub wear: f64,
    /// The wage bill over income less wear.
    pub work_net: f64,
    /// Works' and railways' and canals' outlay over spending.
    pub invest_share: f64,
    // ---- the share of spending paid out as wages
    /// Everything bought for use (by households, landlords and families, by
    /// works being built, by railways and canals, house rent), weighted by each
    /// good's wages through its whole chain.
    pub spend_work: f64,
    pub spend_rent: f64,
    pub spend_rest: f64,
    /// The same for what households bought, house rent among it.
    pub basket_work: f64,
    /// Households' spending times the part of their income that was pay, over
    /// all spending: the part of spending paid for out of pay.
    pub spend_by_pay: f64,
    /// Work's share of spending if every hand's work but that which no
    /// machine may do (the class of presence, `tasks`) cost nothing, each good's price falling
    /// with it, with recipes and the money shares of spending held.
    pub floor: f64,
    /// That work's part of spending at today's prices.
    pub presence_today: f64,
    // ---- plant
    /// Every works at its book value over the year's income.
    pub plant_years: f64,
    /// The land's rent (farms' and pits') split in two: the return on the
    /// land's machines for tasks (`hurdle` a year on their plant), and the
    /// ground's part, the rest; each over income (`tasks`, "On the land";
    /// none while no machine reaches the land).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rent_machines: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rent_ground: Option<f64>,
    /// Of a unit of machinery's price, what comes to rest as wages and as rent.
    pub labour_in_machinery: f64,
    pub land_in_machinery: f64,
    /// The same for what works being built bought, as one bundle.
    pub labour_in_plant: f64,
    // ---- what a wage buys
    /// The people-weighted mean wage over the first year's.
    pub wage_index: f64,
    /// Chained Fisher price indexes of what households bought, first year = 1:
    /// goods made in works, goods of the land, and all of them.
    pub price_made: f64,
    pub price_raw: f64,
    pub price_all: f64,
    /// `wage_index` over each.
    pub fork_made: f64,
    pub fork_raw: f64,
    pub fork_all: f64,
    /// ground (docs/rules/ground.md): the wage over the rent of a unit of town
    /// room (house rent over the room the towns have), first year = 1. Given
    /// only while the room rule acts (`ground::acts_in`): before it rent is a
    /// fixed share of the wage a head, and the fork would say nothing of room.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fork_room: Option<f64>,
    // ---- hands
    /// Worker-months in works over what the goods they made would have taken
    /// by each good's hand method, before learning.
    pub hand_hours: f64,
    /// Hands in methods found in the last `NEW_WORK_YEARS` years over all hands.
    pub new_work: f64,
    /// Spoiled over made: services, and every good by value.
    pub lost_services: f64,
    pub lost_all: f64,
    // ---- who owns what
    /// Each family's share of all works' book value, and of all land's value
    /// (the books' `years_purchase` times the rent it was paid).
    pub families_works: Vec<f64>,
    pub families_land: Vec<f64>,
    // ---- the reckoning
    pub goods: Vec<GoodCost>,
    pub towns: Vec<TownGauge>,
    /// The worst town and good's |chain wages + chain rent + chain rest - 1|:
    /// the reckoning's parts adding up to its price (NaN without it).
    pub chain_error: f64,
}

/// `State::gauges`: empty while the mechanism is off.
#[derive(Clone, Debug, Default)]
pub struct Gauges {
    /// Set by `init` when `gauges.enabled` and `accounts.enabled`.
    pub on: bool,
    /// Every complete year's gauges.
    pub years: Vec<GaugeYear>,
    /// The chain of prices: last year's island prices and households'
    /// quantities by good, the three levels, and the first year's wage.
    last: Option<(Vec<f64>, Vec<f64>)>,
    level: [f64; 3],
    wage0: f64,
    /// The first year's rent of a unit of town room, and the wage over that
    /// rent of every year (1750 = 1), kept from the first year.
    room0: f64,
    room_forks: Vec<(i64, f64)>,
    /// The methods that hold any presence, and their share (for the run file).
    presence: Vec<(String, f64)>,
}

/// The share of a method's hands whose work no machine may do: its share of
/// the class of presence in the content's classes of task (`tasks`,
/// `data/tasks.toml`; the shops and trades hold a tenth). A content without
/// them, as the port's, has none.
fn presence(C: &Content, m: usize) -> f64 {
    C.tasks.method.get(m).map_or(0.0, |s| s[crate::tasks::PRESENCE])
}

/// Each method that holds any presence, with its share, for the run file.
fn presence_list(C: &Content) -> Vec<(String, f64)> {
    (0..C.M).filter(|&m| presence(C, m) > 0.0).map(|m| (C.method_name[m].clone(), presence(C, m))).collect()
}

/// The hand method of each good: of the methods known in the first year that
/// make it, the one that takes the most work a unit. (When the production
/// tree's overlay lands, its `hand` mark on a method says this instead.)
pub fn hand_methods(C: &Content) -> Vec<Option<usize>> {
    (0..C.G)
        .map(|g| {
            (0..C.M)
                .filter(|&m| C.method_makes(m, g) && C.tech_known[m])
                .max_by(|&a, &b| C.m_labor[a].total_cmp(&C.m_labor[b]))
        })
        .collect()
}

/// Make ready (`sim::start_from`, after the books open). Does nothing unless
/// both the gauges and the books are on.
pub fn init(st: &mut State, P: &Params) {
    if !(P.gauges.enabled && P.accounts.enabled) {
        return;
    }
    st.gauges = Gauges { on: true, level: [1.0; 3], ..Gauges::default() };
}

/// The series, after the books' own (`observer::init`), only when the gauges are on.
pub fn add_series(reg: &mut Series, P: &Params, n_months: usize) {
    if !(P.gauges.enabled && P.accounts.enabled) {
        return;
    }
    for (name, label, unit) in SERIES {
        reg.add(name, label, "distribution", unit, n_months);
    }
}

fn ratio(a: f64, b: f64) -> f64 {
    if b.abs() > 1e-12 { a / b } else { f64::NAN }
}

/// Read the gauges off the year the books have just closed (`sim::end_year`,
/// after `accounts::close_year`).
pub fn close_year(st: &mut State, C: &Content, P: &Params, year: i64) {
    if !st.gauges.on || !st.acct.on || st.acct.hist.n == 0 {
        return;
    }
    let mut ga = std::mem::take(&mut st.gauges);
    if ga.presence.is_empty() {
        ga.presence = presence_list(C);
    }
    let y = reckon(st, C, P, year, &mut ga);
    let k0 = ((year - st.acct.start_year).max(0) as usize) * 12;
    for (name, v) in headline(&y) {
        if let Some(&s) = st.series.index.get(name) {
            for d in st.series.data[s].iter_mut().skip(k0).take(12) {
                *d = v;
            }
        }
    }
    ga.years.push(y);
    st.gauges = ga;
}

fn headline(y: &GaugeYear) -> [(&'static str, f64); 17] {
    let fam = |v: &[f64]| v.iter().sum::<f64>();
    [
        ("gauge_work_net", y.work_net),
        ("gauge_invest_share", y.invest_share),
        ("gauge_spend_work", y.spend_work),
        ("gauge_basket_work", y.basket_work),
        ("gauge_spend_by_pay", y.spend_by_pay),
        ("gauge_floor", y.floor),
        ("gauge_plant_years", y.plant_years),
        ("gauge_labour_in_machinery", y.labour_in_machinery),
        ("gauge_labour_in_plant", y.labour_in_plant),
        ("gauge_fork_made", y.fork_made),
        ("gauge_fork_raw", y.fork_raw),
        ("gauge_fork_all", y.fork_all),
        ("gauge_hand_hours", y.hand_hours),
        ("gauge_new_work", y.new_work),
        ("gauge_lost_services", y.lost_services),
        ("gauge_families_works", fam(&y.families_works)),
        ("gauge_families_land", fam(&y.families_land)),
    ]
}

/// The gauges' series' figures for `year`, each with its place in the series
/// registry, as `accounts::year_series` gives the books' (`live::live_year`).
pub fn year_series(st: &State, year: i64) -> Vec<(usize, f64)> {
    let Some(y) = st.gauges.years.iter().rev().find(|g| g.year == year) else { return Vec::new() };
    headline(y).iter().filter_map(|&(name, v)| st.series.index.get(name).map(|&s| (s, v))).collect()
}

/// The gauges of the last complete year (None while they are off or empty).
pub fn gauge_year(st: &State) -> Option<GaugeYear> {
    st.gauges.years.last().cloned()
}

/// Everything for one year, from the books' last complete year.
fn reckon(st: &State, C: &Content, P: &Params, year: i64, ga: &mut Gauges) -> GaugeYear {
    let b = &st.acct;
    let rec = b.year(b.hist.n - 1).expect("the year the books have just closed");
    let isl = b.years.last().expect("the island's account of that year");
    let (T, G, NS, M, _) = (st.T_max, C.G, C.NS, C.M, C.S);
    let f = |v: f32| v as f64;
    let good = |t: usize, g: usize, c: usize| f(rec.goods[(t * G + g) * KG + c]);
    let gcol = |name: &str| accounts::GOODS_FIELDS.iter().position(|&n| n == name).expect("a goods column");
    let tcol = |name: &str| accounts::TOWN_FIELDS.iter().position(|&n| n == name).expect("a town column");
    let mcol = |name: &str| accounts::METHOD_FIELDS.iter().position(|&n| n == name).expect("a method column");
    let lcol = |name: &str| accounts::LAND_FIELDS.iter().position(|&n| n == name).expect("a land column");
    let (g_price, g_made, g_spoiled, g_land) = (gcol("price"), gcol("made"), gcol("spoiled"), gcol("land"));
    let buyers = [gcol("households"), gcol("landlords"), gcol("families"), gcol("building"), gcol("projects")];
    let (g_hh, g_build) = (gcol("households"), gcol("building"));
    let towns: Vec<usize> = (0..T.min(st.town_active.len())).filter(|&t| st.town_active[t]).collect();
    let price = |t: usize, g: usize| good(t, g, g_price);
    let tf = |t: usize, c: usize| f(rec.towns[t * KT + c]);

    // ---- the cost system: for each good, its value and what went into it
    let mut value = vec![0.0; G];
    let mut wages = vec![0.0; G];
    let mut rent = vec![0.0; G];
    let mut rest = vec![0.0; G];
    let mut inputs = vec![0.0; G * G]; // [made good][input good], money
    let mut wear_g = vec![0.0; G];
    let mut wear_total = 0.0;
    // the land's machinery and rails, where the content has them: a content without
    // one shares the land's inputs among the goods it has
    let (gm, gr) = (C.good_index.get("machinery").copied(), C.good_index.get("rails").copied());
    let spread = P.merchant_spread;
    for &t in &towns {
        // the land: value = spread + wages + carting + machinery and rails + rent
        let bought = |o: Option<usize>| o.map_or(0.0, |g| good(t, g, g_land) * price(t, g));
        let (mq, rq) = (bought(gm), bought(gr));
        let mshare = ratio(mq, mq + rq);
        // tasks (docs/rules/tasks.md, "On the land"): where the land's machines
        // for tasks bought other goods too (the hoist's coal), the inputs are
        // shared among all the goods the land bought, by what each cost
        let others: Vec<(usize, f64)> = (0..G).filter(|&g| Some(g) != gm && Some(g) != gr).map(|g| (g, good(t, g, g_land) * price(t, g))).filter(|x| x.1 > 0.0).collect();
        let all_land = mq + rq + others.iter().map(|x| x.1).sum::<f64>();
        for s in 0..NS {
            let r = &rec.land[(t * NS + s) * KL..(t * NS + s + 1) * KL];
            let g = C.sector_good[s];
            let v = f(r[lcol("value")]);
            value[g] += v;
            wages[g] += f(r[lcol("wages")]) + f(r[lcol("carting")]);
            rent[g] += f(r[lcol("rent")]);
            rest[g] += v * spread;
            let inp = f(r[lcol("inputs")]);
            if inp != 0.0 && !others.is_empty() {
                if let Some(gm) = gm {
                    inputs[g * G + gm] += inp * ratio(mq, all_land);
                }
                if let Some(gr) = gr {
                    inputs[g * G + gr] += inp * ratio(rq, all_land);
                }
                for &(h, v) in &others {
                    inputs[g * G + h] += inp * ratio(v, all_land);
                }
            } else if inp != 0.0 {
                match (gm, gr) {
                    (Some(gm), Some(gr)) => {
                        let ms = if mshare.is_finite() { mshare } else { 1.0 };
                        inputs[g * G + gm] += inp * ms;
                        inputs[g * G + gr] += inp * (1.0 - ms);
                    }
                    (Some(one), None) | (None, Some(one)) => inputs[g * G + one] += inp,
                    // nothing the land bought to put its inputs on
                    (None, None) => {}
                }
            }
        }
        // the works: value = spread + carting out + materials and fuel + carting in
        // + wages + rent + managers + profit, and of the profit the plant worn out
        for m in 0..M {
            let r = &rec.methods[(t * M + m) * KM..(t * M + m + 1) * KM];
            if r[mcol("works")] <= 0.0 && r[mcol("value")] == 0.0 {
                continue;
            }
            let g = C.method_out[m];
            let v = f(r[mcol("value")]);
            value[g] += v;
            let w = f(r[mcol("wages")]);
            wages[g] += w + f(r[mcol("cart_in")]) + f(r[mcol("cart_out")]) + f(r[mcol("managers")]);
            rent[g] += f(r[mcol("rent")]);
            // materials and fuel by good, in proportion to what each cost delivered
            let paid = f(r[mcol("inputs")]) + f(r[mcol("fuel")]);
            let uses: Vec<&accounts::Use> = rec.uses.iter().filter(|u| u.town as usize == t && u.method as usize == m).collect();
            let delivered: f64 = uses.iter().map(|u| f(u.cost)).sum();
            for u in &uses {
                inputs[g * G + u.good as usize] += paid * ratio(f(u.cost), delivered).max(0.0);
            }
            // the plant worn out, in its goods at the town's prices
            let cap = f(r[mcol("capacity")]);
            let mut wear = 0.0;
            for h in 0..G {
                let x = cap * P.depreciation * C.m_cap[(m, h)] * price(t, h);
                if x != 0.0 {
                    inputs[g * G + h] += x;
                    wear += x;
                }
            }
            wear_g[g] += wear;
            wear_total += wear;
            rest[g] += v * spread + f(r[mcol("profit")]) - wear;
        }
    }
    // carting between towns: the receiving town's merchants pay the sending town's carters
    for fl in rec.trade {
        let g = fl.good as usize;
        value[g] += fl.carting as f64;
        wages[g] += fl.carting as f64;
    }

    // A good made in next to no quantity (charcoal in its last years, when a few
    // works stand at work and make almost nothing) would carry the whole of its
    // works' wear on a value of almost nothing. Under a hundred-thousandth of all
    // that was made, a good is taken as not made and has no direct shares.
    let made_total: f64 = value.iter().sum();
    let is_made: Vec<bool> = (0..G).map(|g| value[g] > MADE_AT_LEAST * made_total).collect();

    // ---- the whole chain, town by town: the reckoning's parts of each good's
    // reckoned price there (docs/rules/reckoning.md). Hours and carriage are
    // work, ground is rent and waiting is the rest; the presence among the hours
    // makes the floor. A good with no reckoned price in a town is all the rest.
    // Without the reckoning (`reckoning.enabled` off) the chain is not known,
    // and every figure read through it is no number.
    let rk = crate::reckoning::last(st).filter(|y| y.year == year);
    let share = |t: usize, g: usize| -> [f64; 4] {
        let Some(y) = rk else { return [f64::NAN; 4] };
        match y.at(G, t, g).filter(|&p| p > 0.0) {
            Some(p) => {
                let x = y.parts_at(G, t, g);
                [(x[0] + x[3]) / p, x[1] / p, x[2] / p, y.presence[t * G + g] / p]
            }
            None => [0.0, 0.0, 1.0, 0.0],
        }
    };
    let chain_error = rk.map_or(f64::NAN, |y| {
        let mut worst: f64 = 0.0;
        for &t in &towns {
            for g in 0..G {
                if y.at(G, t, g).is_some() {
                    let x = share(t, g);
                    worst = worst.max((x[0] + x[1] + x[2] - 1.0).abs());
                }
            }
        }
        worst
    });

    // ---- spending, through each town's chain
    let mut final_g = vec![0.0; G];
    let mut hh_g = vec![0.0; G];
    let mut build_g = vec![0.0; G];
    // island sums of spending times each share: [work, rent, rest]; the households'
    // work and what was built's; the floor's spending and today's presence
    let (mut sp, mut hh_work, mut build_work, mut floor_sum, mut presence_sum) = ([0.0; 3], 0.0, 0.0, 0.0, 0.0);
    // each good's island chain, weighted by what the towns spent on it (by what
    // they made of it where nothing was spent, and alike where nothing was made)
    let (mut chain_w, mut chain_x) = (vec![0.0; G], vec![[0.0; 4]; G]);
    let (mut made_w, mut made_sum) = (vec![[0.0; 4]; G], vec![0.0; G]);
    let (mut navvies, mut house_rent) = (0.0, 0.0);
    let (c_proj, c_rent_town) = (tcol("pay_projects"), tcol("rent_town"));
    let mut town_gauges = Vec::with_capacity(towns.len());
    // a town's income: what its households were paid for work, its works'
    // profit, its merchants' takings and the rents paid in it
    let pay_cols: Vec<usize> = ["pay_works", "pay_land", "pay_projects", "cart_works", "cart_land", "cart_trade", "managers"].iter().map(|n| tcol(n)).collect();
    let other_cols: Vec<usize> = ["merchants_net", "rent_land", "rent_sites", "rent_town"].iter().map(|n| tcol(n)).collect();
    for &t in &towns {
        let (mut spent, mut work) = (0.0, 0.0);
        for g in 0..G {
            let p = price(t, g);
            let x = share(t, g);
            let q: f64 = buyers.iter().map(|&c| good(t, g, c)).sum();
            let v = q * p;
            final_g[g] += v;
            hh_g[g] += good(t, g, g_hh) * p;
            build_g[g] += good(t, g, g_build) * p;
            spent += v;
            work += v * x[0];
            for j in 0..3 {
                sp[j] += v * x[j];
            }
            hh_work += good(t, g, g_hh) * p * x[0];
            build_work += good(t, g, g_build) * p * x[0];
            // the floor: with the money shares of spending held, each good's spending
            // buys more of it as its price falls, and its wages in it are its floor
            // wages over its new price
            let pf = x[3] + x[1] + x[2];
            if pf > 1e-9 {
                floor_sum += v * x[3] / pf;
            }
            presence_sum += v * x[3];
            if v > 0.0 {
                chain_w[g] += v;
                for j in 0..4 {
                    chain_x[g][j] += v * x[j];
                }
            }
            let mv = good(t, g, g_made) * p;
            if mv > 0.0 {
                made_sum[g] += mv;
                for j in 0..4 {
                    made_w[g][j] += mv * x[j];
                }
            }
        }
        let (nv, hr) = (tf(t, c_proj), tf(t, c_rent_town));
        navvies += nv;
        house_rent += hr;
        let pay: f64 = pay_cols.iter().map(|&c| tf(t, c)).sum();
        let profit: f64 = (0..M).map(|m| f(rec.methods[(t * M + m) * KM + mcol("profit")])).sum();
        let others: f64 = other_cols.iter().map(|&c| tf(t, c)).sum::<f64>() + profit;
        town_gauges.push(TownGauge { town: t, work_gross: ratio(pay, pay + others), spend_work: ratio(work + nv, spent + nv + hr) });
    }
    let chain: Vec<[f64; 4]> = (0..G)
        .map(|g| {
            if chain_w[g] > 0.0 {
                chain_x[g].map(|v| v / chain_w[g])
            } else if made_sum[g] > 0.0 {
                made_w[g].map(|v| v / made_sum[g])
            } else {
                // (a good nobody bought or made, as machinery before its first mill: the
                // plain mean of the towns that reckon it)
                let at: Vec<[f64; 4]> = rk.map_or(Vec::new(), |y| towns.iter().filter(|&&t| y.at(G, t, g).is_some()).map(|&t| share(t, g)).collect());
                if at.is_empty() {
                    [f64::NAN; 4]
                } else {
                    let n = at.len() as f64;
                    at.iter().fold([0.0; 4], |a, x| [a[0] + x[0] / n, a[1] + x[1] / n, a[2] + x[2] / n, a[3] + x[3] / n])
                }
            }
        })
        .collect();
    let lam = |g: usize| chain[g][0];
    let rho = |g: usize| chain[g][1];
    let omg = |g: usize| chain[g][2];
    let total_final: f64 = final_g.iter().sum::<f64>() + navvies + house_rent;
    let spend_work = ratio(sp[0] + navvies, total_final);
    let spend_rent = ratio(sp[1] + house_rent, total_final);
    let spend_rest = ratio(sp[2], total_final);
    let basket_work = ratio(hh_work, hh_g.iter().sum::<f64>() + house_rent);
    // (the navvies' work and house rent hold no such work)
    let floor = if rk.is_some() { ratio(floor_sum, total_final) } else { f64::NAN };
    let presence_today = ratio(presence_sum, total_final);

    // ---- plant
    let mut works_value = isl.works_value;
    // tasks (docs/rules/tasks.md): the machines for tasks are plant too, at
    // their book, and what of them wore out in the year is wear
    if let Some((book, wear)) = crate::tasks::book_of(st, year) {
        works_value += book;
        wear_total += wear;
    }
    let net_income = isl.income - wear_total;
    // tasks: the land's rent, the return on its machines and the ground's part
    let land_split = crate::tasks::land_return_of(st, year).map(|(ret, _)| (ratio(ret, isl.income), ratio(isl.rent_farm + isl.rent_pits - ret, isl.income)));
    let build_total: f64 = build_g.iter().sum();

    // ---- what a wage buys: chained Fisher indexes on what households bought
    let raw: Vec<bool> = (0..G).map(|g| (0..C.NS).any(|s| C.sector_makes(s, g))).collect();
    let mut qty = vec![0.0; G];
    let mut pr = vec![f64::NAN; G];
    for g in 0..G {
        let (q, v): (f64, f64) = towns.iter().map(|&t| (good(t, g, g_hh), good(t, g, g_hh) * price(t, g))).fold((0.0, 0.0), |(a, b), (c, d)| (a + c, b + d));
        qty[g] = q;
        if q > 0.0 {
            pr[g] = v / q;
        }
    }
    let pop: f64 = towns.iter().map(|&t| tf(t, tcol("pop"))).sum();
    let wage = ratio(towns.iter().map(|&t| tf(t, tcol("wage")) * tf(t, tcol("pop"))).sum(), pop);
    if let Some((p0, q0)) = &ga.last {
        for k in 0..3 {
            // 0: goods made in works, 1: goods of the land, 2: all of them; each good
            // bought in both years
            let kind = |g: usize| match k {
                0 => !raw[g],
                1 => raw[g],
                _ => true,
            };
            let pick = |g: usize| kind(g) && pr[g].is_finite() && p0[g].is_finite() && qty[g] > 0.0 && q0[g] > 0.0;
            let (mut l, mut p) = ([0.0; 2], [0.0; 2]);
            for g in (0..G).filter(|&g| pick(g)) {
                l[0] += pr[g] * q0[g];
                l[1] += p0[g] * q0[g];
                p[0] += pr[g] * qty[g];
                p[1] += p0[g] * qty[g];
            }
            let link = (ratio(l[0], l[1]) * ratio(p[0], p[1])).sqrt();
            if link.is_finite() && link > 0.0 {
                ga.level[k] *= link;
            }
        }
    } else {
        ga.wage0 = wage;
    }
    ga.last = Some((pr.clone(), qty.clone()));
    let wage_index = ratio(wage, ga.wage0);
    // ground: the rent of a unit of town room, the year's house rent over the
    // room the towns have built (each cell's room for people, `towns::room`)
    let room: f64 = (0..st.N.min(st.town_room.len())).filter(|&c| st.urban[c]).map(|c| st.town_room[c]).sum();
    let room_rent = ratio(house_rent, room);
    if ga.room_forks.is_empty() {
        ga.room0 = room_rent;
    }
    let fork_room = wage_index / ratio(room_rent, ga.room0);
    ga.room_forks.push((year, fork_room));

    // ---- hands: by hand, and in new methods
    let hand = hand_methods(C);
    let mut goods_out = Vec::with_capacity(G);
    let (mut worked, mut by_hand) = (0.0, 0.0);
    let mut hands_new = 0.0;
    let (mut spoiled_v, mut made_v) = (0.0, 0.0);
    for g in 0..G {
        let (mut wm, mut out) = (0.0, 0.0);
        for &t in &towns {
            for m in (0..M).filter(|&m| C.method_makes(m, g)) {
                let r = &rec.methods[(t * M + m) * KM..(t * M + m + 1) * KM];
                wm += 12.0 * f(r[mcol("hands")]);
                out += f(r[mcol("out")]);
                let found = st.tech_year.get(m).copied().unwrap_or(-1);
                if !C.tech_known[m] && found >= 0 && found <= year && year - found < NEW_WORK_YEARS {
                    hands_new += f(r[mcol("hands")]);
                }
            }
        }
        let hh = hand[g].map_or(f64::NAN, |m| ratio(wm, out * C.m_labor[m]));
        if hh.is_finite() && out > 0.0 {
            worked += wm;
            by_hand += out * C.m_labor[hand[g].expect("a hand method")];
        }
        let (made, spoiled): (f64, f64) = towns.iter().map(|&t| (good(t, g, g_made), good(t, g, g_spoiled))).fold((0.0, 0.0), |(a, b), (c, d)| (a + c, b + d));
        let pmean = ratio(towns.iter().map(|&t| good(t, g, g_made) * price(t, g)).sum(), made);
        if pmean.is_finite() {
            spoiled_v += spoiled * pmean;
            made_v += made * pmean;
        }
        // (a good taken as not made has no direct shares)
        let vm = if is_made[g] { value[g] } else { f64::NAN };
        goods_out.push(GoodCost {
            good: g,
            name: C.good_name[g].clone(),
            value: value[g],
            wages: ratio(wages[g], vm),
            rent: ratio(rent[g], vm),
            rest: ratio(rest[g], vm),
            inputs: (0..G).map(|h| ratio(inputs[g * G + h], vm)).collect(),
            wear: ratio(wear_g[g], vm),
            chain_wages: lam(g),
            chain_rent: rho(g),
            chain_rest: omg(g),
            lost: ratio(spoiled, made),
            hand_hours: hh,
        });
    }
    let all_hands: f64 = towns.iter().map(|&t| ["hands_land", "hands_works", "carters", "navvies"].iter().map(|n| tf(t, tcol(n))).sum::<f64>()).sum();
    let services = C.good_name.iter().position(|n| n == "services");

    // ---- who owns what
    let nf = st.families.len();
    let mut fam_works = vec![0.0; nf];
    for fi in 0..st.F_count {
        if st.f_alive[fi] {
            if let Some(o) = families::owner_of_firm(st, fi) {
                fam_works[o] += families::works_value(st, C, fi);
            }
        }
    }
    let families_works = fam_works.iter().map(|&v| ratio(v, isl.works_value)).collect();
    let families_land = isl.to_families.iter().map(|fam| ratio(P.years_purchase * fam.rents, isl.land_value)).collect();

    GaugeYear {
        year,
        work_gross: isl.share_work,
        wear: wear_total,
        work_net: ratio(isl.wage_bill, net_income),
        invest_share: ratio(isl.invest + isl.projects, isl.spending),
        spend_work,
        spend_rent,
        spend_rest,
        basket_work,
        spend_by_pay: ratio((isl.spend_households + isl.rent_town) * isl.pay_share, isl.spending),
        floor,
        presence_today,
        plant_years: ratio(works_value, isl.income),
        rent_machines: land_split.map(|(m, _)| m),
        rent_ground: land_split.map(|(_, g)| g),
        labour_in_machinery: gm.map_or(f64::NAN, &lam),
        land_in_machinery: gm.map_or(f64::NAN, &rho),
        labour_in_plant: ratio(build_work, build_total),
        wage_index,
        price_made: ga.level[0],
        price_raw: ga.level[1],
        price_all: ga.level[2],
        fork_made: wage_index / ga.level[0],
        fork_raw: wage_index / ga.level[1],
        fork_all: wage_index / ga.level[2],
        fork_room: crate::ground::acts_in(st, P, year).then_some(fork_room),
        hand_hours: ratio(worked, by_hand),
        new_work: ratio(hands_new, all_hands),
        lost_services: services.map_or(f64::NAN, |g| goods_out[g].lost),
        lost_all: ratio(spoiled_v, made_v),
        families_works,
        families_land,
        goods: goods_out,
        towns: town_gauges,
        chain_error,
    }
}

/// The part common to all years. The record writer appends the years one at a time.
pub(crate) fn header_fields(st: &State) -> Option<serde_json::Value> {
    if !st.gauges.on || st.gauges.years.is_empty() {
        return None;
    }
    Some(serde_json::json!({"presence": st.gauges.presence}))
}

/// The gauges' part of the run file's header: every year's. None unless the
/// run kept them.
pub fn header(st: &State) -> Option<serde_json::Value> {
    let mut fields = header_fields(st)?;
    fields["years"] = serde_json::to_value(&st.gauges.years).expect("the gauges serialise");
    Some(fields)
}

// kept in a saved game (state_file.rs)
crate::state_file::keep!(Gauges { on, years, last, level, wage0, room0, room_forks, presence });
