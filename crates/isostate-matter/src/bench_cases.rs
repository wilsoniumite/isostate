//! The probe's four cases, written by hand, each small enough that the programme's answer is known
//! (`bench_core.rs`; docs/designs/matter-probe.md at v0.6.0). Each is an `lp::Problem` with a named main good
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
    /// step 2: each column's plant and labour hours a unit, where the case is cut from a menu (None:
    /// the hand cases, whose hours are all labour)
    pub plant_h: Option<Vec<f64>>,
    pub labour_h: Option<Vec<f64>>,
    /// step 2: the goods the shock moves under fixed demand
    pub shocked: Vec<usize>,
    /// step 2: which goods serve which need, (good, need index, units of service a unit), and the heads,
    /// where the case can be run with demand by need
    pub serves: Vec<(usize, usize, f64)>,
    pub heads: f64,
    /// step 2: how the case was cut, in words, for the report
    pub how: String,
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
    // the shock moves the main good's final demand: the first good with a final demand among the rows'
    // main goods
    let shocked = main.iter().copied().find(|&g| demand[g] > 0.0).into_iter().collect();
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
        plant_h: None,
        labour_h: None,
        shocked,
        serves: Vec::new(),
        heads: 0.0,
        how: "written by hand".to_string(),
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

// ---- step 2: the hand cases with needs, and matter's own joint rows cut from its menus

/// The need indices step 2 uses: food and clothing, in that order.
pub const FOOD: usize = 0;
pub const CLOTHING: usize = 1;

/// Wool and mutton with a field of grain and a field of flax beside the flocks, as the other way to serve
/// food and clothing, for demand by need. Goods: wool, mutton, grain, flax. Units are units of service,
/// one for one (the bar's lines for step 2), flax two thirds of a unit of clothing. `flocks` 2 is the
/// two flocks of `wool_mutton`, 1 the one flock of `one_sheep`, named for its mutton.
pub fn with_fields(flocks: usize) -> Case {
    let (w, m, gr, fl) = (0, 1, 2, 3);
    let mut rows = if flocks == 2 {
        vec![
            R { name: "wool sheep", outs: vec![(w, 0.2), (m, 1.0)], ins: vec![], hours: 5.0, sites: vec![], main: w },
            R { name: "meat sheep", outs: vec![(w, 0.05), (m, 1.2)], ins: vec![], hours: 5.5, sites: vec![], main: m },
        ]
    } else {
        vec![R { name: "sheep", outs: vec![(w, 0.2), (m, 1.0)], ins: vec![], hours: 5.0, sites: vec![], main: m }]
    };
    // estimated, because a unit of food from grain should cost about what one from the flock does (the
    // sheep's 5 hours for a unit of mutton and a fifth of wool), so that the households' logit shares
    // food between the two: 4.5 hours
    rows.push(R { name: "grain field", outs: vec![(gr, 1.0)], ins: vec![], hours: 4.5, sites: vec![], main: gr });
    // estimated, because a unit of clothing from flax (two thirds a unit) should cost about what wool's
    // does in the two flocks' answer of step 1 (2.6 to 4.8 hours): 2 hours a unit, 3 a unit of clothing
    rows.push(R { name: "flax field", outs: vec![(fl, 1.0)], ins: vec![], hours: 2.0, sites: vec![], main: fl });
    let (key, name) = if flocks == 2 { ("wool-need", "wool and mutton, with grain and flax") } else { ("sheep-need", "one flock, with grain and flax") };
    // the demand is set by the caller from the households' asks at the opening prices
    let mut c = build(key, name, vec!["wool", "mutton", "grain", "flax"], vec![], rows, vec![0.0; 4],
        Answer { x: vec![], prices: vec![], rents: vec![], hours: 0.0, second_could_pay: None });
    c.serves = vec![(m, FOOD, 1.0), (gr, FOOD, 1.0), (w, CLOTHING, 1.0), (fl, CLOTHING, 2.0 / 3.0)];
    c.heads = 20.0;
    c.how = "written by hand, step 1's flocks with a field of grain and one of flax".to_string();
    c
}

/// How a case is cut from one of matter's menus (bench_cases' doc and the page say why).
pub struct Cut<'a> {
    pub menu: &'a crate::Menu,
    pub allowed: Vec<bool>,
    /// each site's capacity a year (the menu's, or the history run's)
    pub caps: Vec<Option<f64>>,
    /// the rows the case is about (its joint rows), and others named by the brief
    pub seeds: Vec<usize>,
    /// final goods and their demand a month
    pub finals: Vec<(usize, f64)>,
    /// how many of the cheapest makers of each good are kept, and how far upstream
    pub makers: usize,
    pub depth: usize,
    /// a named good for a row, where the case's main good is not the menu's
    pub main_of: Vec<(usize, usize)>,
}

/// The cut, as a case. The rule, stated before any run:
/// 1. the seeds;
/// 2. one step down: for each final good, the `makers` cheapest allowed rows that take a seed's output
///    (not itself final) and make it (at first every such row: on the sheep that kept all ten ways of
///    growing wheat, each sized to grow all the grain, and was changed before the reported runs);
/// 3. for each final good, each seed's output and each input of a row kept (to `depth` steps up from the
///    seeds and the finals), its `makers` cheapest allowed makers at the recursion's whole-cost prices
///    (rents nought), each row's cost a unit of the good being its hours and inputs over its yield of it;
///    the rows that split an animal by a stated rule (class "animal, split") are never kept, or the
///    joint case would vanish;
/// 4. every input no kept row makes is bought from the rest of the menu at its whole-cost price, by a
///    row with no inputs named so;
/// 5. air and water, which the menu gives free, are left out of every row;
/// 6. a site keeps its capacity (a year's, over twelve, for a month) where it is a deposit's (kg a year)
///    and holds less than a thousand times the case's whole final demand by mass a month; every other
///    capacity is lifted, as `bench::lift_caps` lifts them;
/// 7. each row is named for its menu's main good unless `main_of` says otherwise, or, where that good is
///    left out, for its output of most worth at the whole-cost prices.
pub fn cut(c: &Cut, key: &'static str, name: &'static str) -> Case {
    use crate::solve::{self, Joint};
    let m = c.menu;
    let pr = solve::recursion(m, &c.allowed, Joint::Whole, &vec![0.0; m.sites.len()], 50_000);
    let free = |g: usize| m.goods[g].is_free();
    let usable = |ri: usize| c.allowed[ri] && m.rows[ri].class != "animal, split" && m.rows[ri].ins.iter().all(|x| pr.p[x.0].is_finite() || free(x.0));
    // each good's makers, cheapest first
    let unit_cost = |ri: usize, g: usize| -> f64 {
        let r = &m.rows[ri];
        let y = r.out_of(g);
        if y <= 0.0 {
            return f64::INFINITY;
        }
        let mut cost = r.hours();
        for &(i, q) in &r.ins {
            if !free(i) {
                cost += q * pr.p[i];
            }
        }
        cost / y
    };
    let mut makers_of: Vec<Vec<usize>> = vec![Vec::new(); m.goods.len()];
    for (ri, r) in m.rows.iter().enumerate() {
        if usable(ri) {
            for &(g, _) in &r.outs {
                makers_of[g].push(ri);
            }
        }
    }
    let mut kept: Vec<usize> = Vec::new();
    let add = |kept: &mut Vec<usize>, ri: usize| -> bool {
        if kept.contains(&ri) {
            false
        } else {
            kept.push(ri);
            true
        }
    };
    for &s in &c.seeds {
        add(&mut kept, s);
    }
    let is_final = |g: usize| c.finals.iter().any(|f| f.0 == g);
    // 2. one step down from the seeds' outputs: for each final good, the `makers` cheapest rows that take
    // a seed's output (not itself final) and make it
    let seed_out = |g: usize| !is_final(g) && !free(g) && c.seeds.iter().any(|&s| m.rows[s].outs.iter().any(|o| o.0 == g));
    for &(fg, _) in &c.finals {
        let mut cands: Vec<(f64, usize)> = (0..m.rows.len())
            .filter(|&ri| usable(ri) && !c.seeds.contains(&ri) && m.rows[ri].ins.iter().any(|x| seed_out(x.0)) && m.rows[ri].outs.iter().any(|o| o.0 == fg))
            .map(|ri| (unit_cost(ri, fg), ri))
            .collect();
        cands.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        for &(_, ri) in cands.iter().take(c.makers) {
            add(&mut kept, ri);
        }
    }
    // 3. the cheapest makers, level by level
    let mut wanted: Vec<usize> = c.finals.iter().map(|f| f.0).collect();
    for &s in &c.seeds {
        wanted.extend(m.rows[s].outs.iter().map(|o| o.0));
    }
    let mut level: Vec<usize> = kept.clone();
    for d in 0..=c.depth {
        let mut goods: Vec<usize> = if d == 0 { wanted.clone() } else { Vec::new() };
        for &ri in &level {
            goods.extend(m.rows[ri].ins.iter().map(|x| x.0));
        }
        let mut next = Vec::new();
        for g in goods {
            if free(g) {
                continue;
            }
            let mut cands: Vec<(f64, usize)> = makers_of[g].iter().map(|&ri| (unit_cost(ri, g), ri)).filter(|x| x.0.is_finite()).collect();
            cands.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            for &(_, ri) in cands.iter().take(c.makers) {
                if add(&mut kept, ri) {
                    next.push(ri);
                }
            }
        }
        level = next;
        if d == c.depth {
            break;
        }
    }
    // the goods: every non-free good a kept row touches
    let mut gl: Vec<usize> = Vec::new();
    for &ri in &kept {
        for &(g, _) in m.rows[ri].outs.iter().chain(m.rows[ri].ins.iter()) {
            if !free(g) && !gl.contains(&g) {
                gl.push(g);
            }
        }
    }
    for f in &c.finals {
        if !gl.contains(&f.0) {
            gl.push(f.0);
        }
    }
    let gpos = |g: usize| gl.iter().position(|&x| x == g).unwrap();
    // 4. what no kept row makes, from the rest of the menu
    let made: Vec<bool> = gl.iter().map(|&g| kept.iter().any(|&ri| m.rows[ri].outs.iter().any(|o| o.0 == g))).collect();
    let outside: Vec<usize> = (0..gl.len()).filter(|&k| !made[k]).collect();
    // 6. the sites
    let fin_mass: f64 = c.finals.iter().filter(|f| !m.goods[f.0].atoms.is_empty()).map(|f| f.1).sum();
    let mut sites: Vec<(usize, f64)> = Vec::new();
    for &ri in &kept {
        for &(s, _) in &m.rows[ri].sites {
            if let Some(cap) = c.caps[s] {
                let month = cap / 12.0;
                if m.sites[s].unit == "kg a year" && month < 1e3 * fin_mass && !sites.iter().any(|x| x.0 == s) {
                    sites.push((s, month));
                }
            }
        }
    }
    let spos = |s: usize| sites.iter().position(|x| x.0 == s);
    let mut cols = Vec::new();
    let mut site_cols = Vec::new();
    let mut cost = Vec::new();
    let mut main = Vec::new();
    let mut names: Vec<String> = Vec::new();
    let mut plant = Vec::new();
    let mut labour = Vec::new();
    for &ri in &kept {
        let r = &m.rows[ri];
        let mut col: Vec<(usize, f64)> = Vec::new();
        for &(g, q) in &r.outs {
            if !free(g) {
                col.push((gpos(g), q));
            }
        }
        for &(g, q) in &r.ins {
            if !free(g) {
                col.push((gpos(g), -q));
            }
        }
        col.sort_by_key(|x| x.0);
        let mut merged: Vec<(usize, f64)> = Vec::new();
        for (g, q) in col {
            match merged.last_mut() {
                Some(l) if l.0 == g => l.1 += q,
                _ => merged.push((g, q)),
            }
        }
        merged.retain(|x| x.1 != 0.0);
        // 7. the main good
        let named = c.main_of.iter().find(|x| x.0 == ri).map(|x| x.1).unwrap_or(r.main);
        let mg = if !free(named) && merged.iter().any(|x| x.0 == gpos(named) && x.1 > 0.0) {
            gpos(named)
        } else {
            merged.iter().filter(|x| x.1 > 0.0).max_by(|a, b| (a.1 * pr.p[gl[a.0]]).total_cmp(&(b.1 * pr.p[gl[b.0]])).then(b.0.cmp(&a.0))).map(|x| x.0).expect("a row with no output")
        };
        cols.push(merged);
        site_cols.push(r.sites.iter().filter_map(|&(s, q)| spos(s).map(|k| (k, q))).collect::<Vec<_>>());
        cost.push(r.hours());
        main.push(mg);
        names.push(r.name.clone());
        plant.push(r.plant);
        labour.push(r.labour);
    }
    for &k in &outside {
        let g = gl[k];
        cols.push(vec![(k, 1.0)]);
        site_cols.push(Vec::new());
        cost.push(pr.p[g].max(1e-12));
        main.push(k);
        names.push(format!("{} from the rest of the menu, at its whole-cost price", m.goods[g].name));
        plant.push(0.0);
        labour.push(pr.p[g].max(1e-12));
    }
    let mut demand = vec![0.0; gl.len()];
    for f in &c.finals {
        demand[gpos(f.0)] += f.1;
    }
    let problem = Problem { cols, site_cols, cost, demand, cap: sites.iter().map(|x| x.1).collect() };
    let sol = lp::solve(&problem);
    let hours = sol.x.iter().zip(&problem.cost).map(|(x, h)| x * h).sum();
    let leak = |s: String| -> &'static str { Box::leak(s.into_boxed_str()) };
    let ng = gl.len();
    Case {
        key,
        name,
        goods: gl.iter().map(|&g| leak(m.goods[g].name.clone())).collect(),
        rows: names.into_iter().map(leak).collect(),
        sites: sites.iter().map(|x| leak(m.sites[x.0].name.clone())).collect(),
        main,
        loss: vec![0.0; ng],
        answer: Answer { x: sol.x.clone(), prices: sol.prices.clone(), rents: sol.rents.clone(), hours, second_could_pay: None },
        plant_h: Some(plant),
        labour_h: Some(labour),
        shocked: Vec::new(),
        serves: Vec::new(),
        heads: 0.0,
        how: format!(
            "cut from the menu: {} seed rows, the {} cheapest makers of each good to {} steps up, {} rows kept and {} bought from the rest of the menu, {} goods, {} capped sites",
            c.seeds.len(),
            c.makers,
            c.depth,
            kept.len(),
            outside.len(),
            ng,
            sites.len()
        ),
        problem,
    }
}

/// The island's people, a month's share of a year: kg a head a year to kg a month.
fn a_month(kg_a_head_a_year: f64) -> f64 {
    kg_a_head_a_year * crate::bench::PEOPLE / 12.0
}

fn row_named(m: &crate::Menu, allowed: &[bool], class: &str, name: &str) -> usize {
    m.rows.iter().enumerate().position(|(ri, r)| allowed[ri] && r.class == class && r.name == name).unwrap_or_else(|| panic!("no allowed row {class}: {name}"))
}

fn good_key(m: &crate::Menu, key: &str) -> usize {
    m.good(key).unwrap_or_else(|| panic!("no good {key}"))
}

/// Copper and SO2, then acid, cut from a menu at a capability (the probe runs it on s1-all at 1900).
/// The seed is the matte row of chalcopyrite keyed `converter` and `acids`, the one of its three that
/// keeps the SO2 (about 0.9 of the sulphur) beside the blister copper (chem.rs, `matte_rows`); the
/// roasting rows put the sulphur in waste, so on the real menu copper's co-product is SO2, not sulphur.
/// Chalcopyrite alone of the copper sulphides is kept, to keep the case readable. Beside it, by name:
/// burning sulphur to SO2, the lead chamber and the contact process (industry.rs). The iodine row that
/// takes SO2 is left out: nothing in the case asks for iodine. Copper's demand is the bench's basket,
/// 3 kg a head a year; acid's is estimated, 20 kg a head a year, because it must be more than the
/// converter's SO2 can make (about 2 kg of SO2 a kg of copper), so that burnt sulphur is the marginal
/// maker and SO2 has a price above nought, as sulphur had in step 1's hand case.
pub fn copper_acid(m: &crate::Menu, cap: &crate::capability::Capability) -> Case {
    let allowed = m.allowed(cap);
    let so2 = good_key(m, "cpd:SO2");
    let seed = m
        .rows
        .iter()
        .enumerate()
        .position(|(ri, r)| allowed[ri] && r.class == "matte" && r.name == "smelt to matte and convert: chalcopyrite" && r.outs.iter().any(|o| o.0 == so2))
        .expect("the chalcopyrite converter that keeps its SO2");
    let seeds = vec![
        seed,
        row_named(m, &allowed, "sulfuric acid", "burn sulfur"),
        row_named(m, &allowed, "sulfuric acid", "the lead chamber"),
        row_named(m, &allowed, "sulfuric acid", "the contact process"),
    ];
    let cu = good_key(m, "el:Cu");
    let acid = good_key(m, "cpd:H2SO4");
    let caps: Vec<Option<f64>> = m.sites.iter().map(|s| s.cap).collect();
    let c = Cut { menu: m, allowed, caps, seeds, finals: vec![(cu, a_month(3.0)), (acid, a_month(20.0))], makers: 2, depth: 2, main_of: vec![] };
    let mut case = cut(&c, "copper-acid", "copper and SO2, then acid (s1-all, 1900)");
    case.shocked = vec![good_in(&case, "copper").unwrap()];
    case
}

/// The whole sheep, cut from s2 at a capability: "keep sheep (a sheep a year)" (living.rs), named for its
/// wool, as matter names it (the bar says why it is not named for its meat); the rows that split an animal by a stated
/// rule are left out. Food is served by meat and grain, clothing by wool and flax. The demand is set by
/// the caller from the households' asks at the opening prices (here a placeholder of a kilogram each).
/// `food_kg` and `clothing_kg` are the game's units of food and clothing in kilograms of grain and of
/// wool, read by the caller from `data/content.toml` (a unit's `unit_t`, over wool's clothing a unit).
pub fn whole_sheep(m: &crate::Menu, cap: &crate::capability::Capability, food_kg: f64, clothing_kg: f64) -> Case {
    let allowed = m.allowed(cap);
    let sheep = row_named(m, &allowed, "animal", "keep sheep (a sheep a year)");
    let (wool, meat, grain, flax) = (good_key(m, "mat:wool"), good_key(m, "nat:meat"), good_key(m, "nat:grain"), good_key(m, "mat:flax"));
    let caps: Vec<Option<f64>> = m.sites.iter().map(|s| s.cap).collect();
    let c = Cut { menu: m, allowed, caps, seeds: vec![sheep], finals: vec![(wool, 1.0), (meat, 1.0), (grain, 1.0), (flax, 1.0)], makers: 2, depth: 2, main_of: vec![] };
    let mut case = cut(&c, "sheep-real", "the whole sheep (s2, 1900)");
    let (gm, gg, gw, gf) = (good_in(&case, "meat").unwrap(), good_in(&case, "grain (wheat)").unwrap(), good_in(&case, "wool").unwrap(), good_in(&case, "flax (linen)").unwrap());
    // the game's units of service brought to matter's (the bar's lines for step 2): a unit of food is
    // `food_kg` kg of grain (18.1 as content.toml stands), at 3.4 Mcal a kg (living.rs, `write_food`);
    // meat is 2.5 Mcal a kg (the same); a unit of clothing is `clothing_kg` kg of wool (31.1 as it
    // stands); flax's warmth a kg against wool's is matter's cloth's (0.4 / 0.18 against 1.0 / 0.30)
    let food_mcal = food_kg * 3.4;
    case.serves = vec![(gm, FOOD, 2.5 / food_mcal), (gg, FOOD, 1.0 / food_kg), (gw, CLOTHING, 1.0 / clothing_kg), (gf, CLOTHING, 1.0 / clothing_kg * (0.4 / 0.18) / (1.0 / 0.30))];
    case.heads = crate::bench::PEOPLE;
    case.shocked = vec![gm];
    case
}

/// The refinery's crude split and the coke ovens, cut from s1-all at a capability (industry.rs,
/// `fuel_split_rows`). The refinery is named for its lamp oil (C12H26; the bar says why); the coke oven for its
/// coke (carbon). The demands are estimated, because they are round figures of the size such goods had
/// about 1900, read from no source: coke 100 kg a head a year (about what the bench's 150 kg of iron
/// would take), lamp oil (C12H26) 10, gas (CH4) 20, tar and fuel oil (C30H62) 5, petrol (C8H18) 2;
/// diesel (C16H34) and hydrogen none, so that some co-products are unwanted.
pub fn fuels(m: &crate::Menu, cap: &crate::capability::Capability) -> Case {
    let allowed = m.allowed(cap);
    let refinery = row_named(m, &allowed, "refinery", "refine crude oil");
    let coke = row_named(m, &allowed, "coke", "coke bituminous coal (dry and ash-free)");
    let k = |s: &str| good_key(m, s);
    let finals = vec![(k("el:C"), a_month(100.0)), (k("cpd:C12H26"), a_month(10.0)), (k("cpd:CH4"), a_month(20.0)), (k("cpd:C30H62"), a_month(5.0)), (k("cpd:C8H18"), a_month(2.0))];
    let caps: Vec<Option<f64>> = m.sites.iter().map(|s| s.cap).collect();
    let c = Cut { menu: m, allowed, caps, seeds: vec![refinery, coke], finals, makers: 2, depth: 2, main_of: vec![(refinery, k("cpd:C12H26"))] };
    let mut case = cut(&c, "fuels", "the refinery's crude split and the coke ovens (s1-all, 1900)");
    case.shocked = vec![good_in(&case, "C8H18").unwrap()];
    case
}

/// A full deposit: the four sites the history run finds binding in 1750 (lode tin, rich, 50 m; native
/// copper in basalt, rich, 50 m; zinc oxide, rich; lithium brine, rich, 50 m), cut from the menu that
/// run uses (the generic endowment, `worlds::setup` of Earth) at 1750's capability, with the history
/// run's capacities. The seeds are every allowed row on the four sites; the final goods are the four
/// metals, each at what the history run's own solve of 1750 made of it, a month; the three cheapest
/// makers of each good are kept to four steps up, so that poorer deposits stand beside the full ones.
pub fn full_deposit(m: &crate::Menu, top: &crate::inventions::Top) -> Case {
    let y = 1750;
    let cap = crate::history::capability(y, top);
    let allowed = m.allowed(&cap);
    let caps = crate::history::caps(m, y);
    let names = ["lode tin ore, rich, 50 m", "native copper in basalt ore, rich, 50 m", "zinc oxide ore ore, rich", "lithium brine ore, rich, 50 m"];
    let sites: Vec<usize> = names.iter().map(|n| *m.site_index.get(*n).unwrap_or_else(|| panic!("no site {n}"))).collect();
    let seeds: Vec<usize> = (0..m.rows.len()).filter(|&ri| allowed[ri] && m.rows[ri].sites.iter().any(|s| sites.contains(&s.0))).collect();
    let solve = crate::history::solve_year(m, top, y, &crate::history::Opts::default());
    let metals: Vec<usize> = ["el:Sn", "el:Cu", "el:Zn", "el:Li"].iter().map(|k| good_key(m, k)).collect();
    let finals: Vec<(usize, f64)> = metals
        .iter()
        .map(|&g| {
            let made: f64 = m.rows.iter().enumerate().map(|(ri, r)| solve.x[ri] * r.out_of(g)).sum();
            (g, made / 12.0)
        })
        .filter(|f| f.1 > 0.0)
        .collect();
    let c = Cut { menu: m, allowed, caps, seeds, finals, makers: 3, depth: 4, main_of: vec![] };
    let mut case = cut(&c, "deposit-real", "a full deposit: 1750's four binding sites (the history run's menu, 1750)");
    case.shocked = case.problem.demand.iter().enumerate().filter(|x| *x.1 > 0.0).map(|x| x.0).collect();
    case
}

/// A good's index in a case by its name.
pub fn good_in(c: &Case, name: &str) -> Option<usize> {
    c.goods.iter().position(|&g| g == name)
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
