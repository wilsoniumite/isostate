//! The probe's four cases, written by hand, each small enough that the programme's answer is known
//! (`bench_core.rs`; docs/designs/matter-probe.md). Each is an `lp::Problem` with a named main good
//! for every row, and its answer is written here and checked against `lp::solve` by the tests
//! (`tests/probe.rs`): every activity the answer runs is strictly above nought, and every row it
//! leaves idle is strictly dearer than its outputs are worth at the answer's prices.
//!
//! A month's figures, in hours at a wage of one. There is no door abroad: each case can be met on
//! its own rows. Every number is the crate's own stand-in, chosen so that the answer is unique and
//! plain; none is read from a source, and each says why it is what it is.
//!
//! 1. **Copper and sulphur.** A sulphide smelter gives copper and sulphur together on a capped
//!    site; an oxide smelter gives copper alone, dearer; pyrite gives sulphur alone; an acid works
//!    turns sulphur into acid. The answer: the sulphide smelter runs to its cap of 8, the oxide
//!    smelter makes the other 2 of copper and sets its price at 14, pyrite makes the other 7 of
//!    sulphur and sets its price at 3, acid is 5, and the site's rent is 14 + 3 - 6 = 11. 127 hours.
//! 2. **Wool and mutton.** Two flocks of different splits, both needed: wool 50/19 = 2.632 and
//!    mutton 85/19 = 4.474, the wool sheep at 260/19 = 13.68 and the meat sheep at 100/19 = 5.263.
//!    1,850/19 = 97.37 hours. Its control, **one sheep**: a single flock meets the mutton and makes
//!    more wool than is wanted, so wool's dual is nought and mutton's 5. 100 hours.
//! 3. **The refinery's fixed split.** Crude at an hour; refining a unit of crude into 0.45 petrol,
//!    0.30 diesel and 0.25 heavy oil at half an hour. Petrol's demand needs 20 of refining, which
//!    makes 6 of diesel against 4 wanted and 5 of heavy oil against 2: both at a dual of nought,
//!    petrol at 1.5 / 0.45 = 3.333, crude at 1. 30 hours.
//! 4. **A full deposit wanted by three works.** Three works of lead on one deposit of 10 a month, at
//!    4, 6 and 8 hours a unit, and a dearer works off it, uncapped, at 10. The best works takes the
//!    whole deposit, the works off it makes the other 5 and sets the price at 10, and the deposit's
//!    rent is the best works' whole surplus against that dearer maker, 10 - 4 = 6. Interface 2's
//!    words say the rent should be "near what the second could pay": 10 - 6 = 4. Both are reported.
//!    90 hours.

use crate::lp::{self, Problem};

/// A case: its programme, its names, each row's main good, each good's share lost a month, and the
/// programme's answer as written by hand.
pub struct Case {
    pub key: &'static str,
    pub name: &'static str,
    pub goods: Vec<&'static str>,
    pub rows: Vec<&'static str>,
    pub sites: Vec<&'static str>,
    pub problem: Problem,
    pub main: Vec<usize>,
    pub loss: Vec<f64>,
    pub answer: Answer,
}

/// The programme's answer, as worked by hand.
pub struct Answer {
    pub x: Vec<f64>,
    pub prices: Vec<f64>,
    pub rents: Vec<f64>,
    pub hours: f64,
    /// what the second best works on a full site could pay a unit of it (the deposit only)
    pub second_could_pay: Option<f64>,
}

/// A row: (outputs, inputs, hours, sites, main good).
struct R {
    name: &'static str,
    outs: Vec<(usize, f64)>,
    ins: Vec<(usize, f64)>,
    hours: f64,
    sites: Vec<(usize, f64)>,
    main: usize,
}

fn build(key: &'static str, name: &'static str, goods: Vec<&'static str>, sites: Vec<(&'static str, f64)>, rows: Vec<R>, demand: Vec<f64>, answer: Answer) -> Case {
    let mut cols = Vec::new();
    let mut site_cols = Vec::new();
    let mut cost = Vec::new();
    let mut main = Vec::new();
    let mut names = Vec::new();
    for r in rows {
        let mut c: Vec<(usize, f64)> = r.outs.clone();
        c.extend(r.ins.iter().map(|&(g, a)| (g, -a)));
        cols.push(c);
        site_cols.push(r.sites);
        cost.push(r.hours);
        main.push(r.main);
        names.push(r.name);
    }
    let ng = goods.len();
    Case {
        key,
        name,
        goods,
        rows: names,
        sites: sites.iter().map(|s| s.0).collect(),
        problem: Problem { cols, site_cols, cost, demand, cap: sites.iter().map(|s| s.1).collect() },
        main,
        loss: vec![0.0; ng],
        answer,
    }
}

/// Copper and sulphur. Goods: copper, sulphur, acid. One site, the sulphide ore.
pub fn copper_sulphur() -> Case {
    let (cu, s, acid) = (0, 1, 2);
    build(
        "copper",
        "copper and sulphur",
        vec!["copper", "sulphur", "acid"],
        // estimated, because 8 is below the copper wanted (10), so the oxide smelter must run, and below the
        // sulphur the acid needs (15), so pyrite must run too: both marginal makers are then in the answer
        vec![("sulphide ore", 8.0)],
        vec![
            // estimated, because the sulphide smelter must be far cheaper than its two outputs are worth at
            // the marginal makers' costs (14 + 3), so that the programme runs it to its cap with a plain rent
            R { name: "sulphide smelter", outs: vec![(cu, 1.0), (s, 1.0)], ins: vec![], hours: 6.0, sites: vec![(0, 1.0)], main: cu },
            // estimated, because the oxide smelter must cost more a unit of copper than the sulphide one, so
            // that it is the marginal maker and sets copper's price
            R { name: "oxide smelter", outs: vec![(cu, 1.0)], ins: vec![], hours: 14.0, sites: vec![], main: cu },
            // estimated, because sulphur from pyrite must be cheap beside copper and cost something, so that
            // it sets sulphur's price above nought
            R { name: "sulphur from pyrite", outs: vec![(s, 1.0)], ins: vec![], hours: 3.0, sites: vec![], main: s },
            // estimated, because any hours do: two keep acid's price near sulphur's, so the weighted error
            // is not ruled by acid alone
            R { name: "acid works", outs: vec![(acid, 1.0)], ins: vec![(s, 1.0)], hours: 2.0, sites: vec![], main: acid },
        ],
        // estimated, because copper 10 overruns the site's 8 and acid 15 needs sulphur beyond the
        // smelter's 8, so every row runs
        vec![10.0, 0.0, 15.0],
        Answer { x: vec![8.0, 2.0, 7.0, 15.0], prices: vec![14.0, 3.0, 5.0], rents: vec![11.0], hours: 127.0, second_could_pay: None },
    )
}

/// Wool and mutton: two flocks of different splits, both in the answer.
pub fn wool_mutton() -> Case {
    let (w, m) = (0, 1);
    build(
        "wool",
        "wool and mutton",
        vec!["wool", "mutton"],
        vec![],
        vec![
            // estimated, because the two flocks need splits different enough that both run and the duals
            // are unique: a fifth of a unit of wool to a unit of mutton here, a twentieth below
            R { name: "wool sheep", outs: vec![(w, 0.2), (m, 1.0)], ins: vec![], hours: 5.0, sites: vec![], main: w },
            // estimated, because the meat flock must cost a little more a head and give more mutton, so
            // that neither flock is dearer for both goods
            R { name: "meat sheep", outs: vec![(w, 0.05), (m, 1.2)], ins: vec![], hours: 5.5, sites: vec![], main: m },
        ],
        // estimated, because 3 of wool to 20 of mutton lies between the two flocks' splits (0.2 and 0.042),
        // which is what makes both run
        vec![3.0, 20.0],
        Answer { x: vec![260.0 / 19.0, 100.0 / 19.0], prices: vec![50.0 / 19.0, 85.0 / 19.0], rents: vec![], hours: 1850.0 / 19.0, second_could_pay: None },
    )
}

/// The control of wool and mutton: one flock alone, so that one good's dual is nought.
pub fn one_sheep() -> Case {
    let (w, m) = (0, 1);
    build(
        "sheep",
        "wool and mutton, one flock (control)",
        vec!["wool", "mutton"],
        vec![],
        // the wool sheep's numbers, named for its mutton: kept alone on an island, a flock is kept for its
        // meat, and arm A then has a co-product, the wool, to stock
        vec![R { name: "sheep", outs: vec![(w, 0.2), (m, 1.0)], ins: vec![], hours: 5.0, sites: vec![], main: m }],
        vec![3.0, 20.0],
        Answer { x: vec![20.0], prices: vec![0.0, 5.0], rents: vec![], hours: 100.0, second_could_pay: None },
    )
}

/// The refinery's fixed split.
pub fn refinery() -> Case {
    let (cr, pe, di, hv) = (0, 1, 2, 3);
    build(
        "refinery",
        "the refinery's fixed split",
        vec!["crude", "petrol", "diesel", "heavy oil"],
        vec![],
        vec![
            // estimated, because crude is the cheap input and an hour a unit makes its price one
            R { name: "crude well", outs: vec![(cr, 1.0)], ins: vec![], hours: 1.0, sites: vec![], main: cr },
            // estimated, because the split must make diesel and heavy oil beyond their demand once petrol's
            // is met (0.30 and 0.25 against 0.45), and half an hour keeps refining cheaper than its crude
            R { name: "refinery", outs: vec![(pe, 0.45), (di, 0.30), (hv, 0.25)], ins: vec![(cr, 1.0)], hours: 0.5, sites: vec![], main: pe },
        ],
        // estimated, because 9 of petrol needs 20 of refining, which makes 6 of diesel and 5 of heavy oil,
        // more than the 4 and 2 wanted
        vec![0.0, 9.0, 4.0, 2.0],
        Answer { x: vec![20.0, 20.0], prices: vec![1.0, 1.5 / 0.45, 0.0, 0.0], rents: vec![], hours: 30.0, second_could_pay: None },
    )
}

/// A full deposit wanted by three works, and a dearer works off it.
pub fn deposit() -> Case {
    let pb = 0;
    build(
        "deposit",
        "a full deposit wanted by three works",
        vec!["lead"],
        // estimated, because 10 is below the lead wanted (15), so the deposit is full and a works off it
        // must run
        vec![("the deposit", 10.0)],
        vec![
            // estimated, because the three works must differ in cost so that the best is plain and the
            // second's bid differs from the first's: 4, 6 and 8 hours a unit
            R { name: "works A on the deposit", outs: vec![(pb, 1.0)], ins: vec![], hours: 4.0, sites: vec![(0, 1.0)], main: pb },
            R { name: "works B on the deposit", outs: vec![(pb, 1.0)], ins: vec![], hours: 6.0, sites: vec![(0, 1.0)], main: pb },
            R { name: "works C on the deposit", outs: vec![(pb, 1.0)], ins: vec![], hours: 8.0, sites: vec![(0, 1.0)], main: pb },
            // estimated, because it must be dearer than every works on the deposit, so that it is the
            // marginal maker and sets the price
            R { name: "works off the deposit", outs: vec![(pb, 1.0)], ins: vec![], hours: 10.0, sites: vec![], main: pb },
        ],
        vec![15.0],
        Answer { x: vec![10.0, 0.0, 0.0, 5.0], prices: vec![10.0], rents: vec![6.0], hours: 90.0, second_could_pay: Some(4.0) },
    )
}

/// The four cases and the control, in the order the probe prints them.
pub fn all() -> Vec<Case> {
    vec![copper_sulphur(), wool_mutton(), one_sheep(), refinery(), deposit()]
}

/// Check a case's written answer against the programme: `lp::solve` reaches it, every activity it
/// runs is strictly above nought, every row it leaves idle is strictly dearer than its outputs are
/// worth, and every good priced at nought is made beyond its use. Err says what is wrong.
pub fn check(c: &Case) -> Result<lp::Solution, String> {
    let sol = lp::solve(&c.problem);
    if sol.status != lp::Status::Optimal {
        return Err(format!("{}: the programme is {:?}", c.name, sol.status));
    }
    let close = |a: f64, b: f64| (a - b).abs() <= 1e-7 * b.abs().max(1.0);
    for (j, (&x, &w)) in sol.x.iter().zip(&c.answer.x).enumerate() {
        if !close(x, w) {
            return Err(format!("{}: {} runs at {x}, the answer says {w}", c.name, c.rows[j]));
        }
    }
    for (g, (&p, &w)) in sol.prices.iter().zip(&c.answer.prices).enumerate() {
        if !close(p, w) {
            return Err(format!("{}: {} is priced {p}, the answer says {w}", c.name, c.goods[g]));
        }
    }
    for (s, (&r, &w)) in sol.rents.iter().zip(&c.answer.rents).enumerate() {
        if !close(r, w) {
            return Err(format!("{}: {}'s rent is {r}, the answer says {w}", c.name, c.sites[s]));
        }
    }
    let hours: f64 = sol.x.iter().zip(&c.problem.cost).map(|(x, h)| x * h).sum();
    if !close(hours, c.answer.hours) {
        return Err(format!("{}: {hours} hours, the answer says {}", c.name, c.answer.hours));
    }
    let p = &c.problem;
    for j in 0..p.cost.len() {
        let worth: f64 = p.cols[j].iter().map(|&(g, a)| a * c.answer.prices[g]).sum();
        let rent: f64 = p.site_cols[j].iter().map(|&(s, a)| a * c.answer.rents[s]).sum();
        let reduced = p.cost[j] + rent - worth;
        if c.answer.x[j] > 0.0 {
            if c.answer.x[j] <= 1e-9 || reduced.abs() > 1e-9 {
                return Err(format!("{}: {} runs but its cost and worth differ by {reduced}", c.name, c.rows[j]));
            }
        } else if reduced <= 1e-9 {
            return Err(format!("{}: {} is idle but not strictly dearer than its outputs are worth ({reduced})", c.name, c.rows[j]));
        }
    }
    for g in 0..p.demand.len() {
        let made: f64 = (0..p.cost.len()).map(|j| p.cols[j].iter().filter(|x| x.0 == g).map(|x| x.1).sum::<f64>() * c.answer.x[j]).sum();
        if c.answer.prices[g] <= 1e-12 && made - p.demand[g] <= 1e-9 {
            return Err(format!("{}: {} is priced at nought but not made beyond its use", c.name, c.goods[g]));
        }
    }
    Ok(sol)
}
