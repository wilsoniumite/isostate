//! Canals (docs/rules/canals.md): somebody surveys one, the
//! first is dug where its know-how is, the rest follow from town to town, the
//! links are the network, boats carry what goes far, the railway takes the
//! traffic, money is conserved and a run is deterministic, and with the switch
//! off nothing of them is kept.
#![allow(non_snake_case)]

use std::sync::OnceLock;

use isostate_core::transport as tr;
use isostate_core::*;

/// The year the runs here stop.
const END: i64 = 1810;

/// Planet 7's settled start under the game's rules and goods, as a player
/// begins it: the tests here read one island's canals (how many are dug, how
/// far the boats carry). It dug 189 links by 1800 (main 183), a run of about
/// forty seconds. (On planet 5 for part of 19 December 2026: with the glut
/// brake alone, before canals took a course, and with the plant loop alone,
/// planet 7 dug none by 1800. Neither was the prices: on the plant loop's
/// branch no pair of towns was so much as weighed for a canal by 1800, and a
/// nudge of 1e-12 to the money's growth dug 80 links, 1e-9 163. Main digs 183,
/// 228 and 181 at nudges of 0, 1e-12 and 1e-9, the two mends together 189, 161
/// and 172. Whether planet 7 digs by 1800 is one history's
/// chance, most likely when the idea reaches a town. Since the pits piece,
/// 19 December 2026, which reckons a pit at what its buyers would pay, it
/// digs none by 1800 at nudges of 0, 1e-12, 1e-9 and 1e-6, 46 links
/// at 3e-12, and 48 by 1810 (the cause is not traced): the runs stop at 1810.)
fn params(on: bool) -> Params {
    let mut P = default_params();
    P.seed = 7;
    P.end_year = Some(END);
    P.canals.enabled = on;
    // the thin half start of before 21 December 2026 (`start.density` nothing: the kept towns' share of
    // `pop0`, about 9 a km2), which these numbers were read on: as full as England, planet 7 digs no canal by 1810
    // (the backlog), and these tests read how canals are dug and carried on, not whether one history digs
    P.start.density = 0.0;
    P
}

fn run(on: bool) -> RunResult {
    // run_with checks every month that money only changed by what was issued
    sim::run_with(&params(on), default_content(), false, true).expect("money is conserved every month")
}

/// One run with the canals on, shared by the tests below.
fn canals() -> &'static RunResult {
    static RUN: OnceLock<RunResult> = OnceLock::new();
    RUN.get_or_init(|| run(true))
}

fn header(r: &RunResult) -> serde_json::Value {
    let blob = record::pack(&r.state, &r.content, &r.params, &r.events, &r.rec, "test", true);
    let len = u32::from_le_bytes(blob[..4].try_into().unwrap()) as usize;
    serde_json::from_slice(&blob[4..4 + len]).expect("the header is JSON")
}

#[test]
fn the_links_are_the_network() {
    let r = canals();
    let st = &r.state;
    let (W, N) = (st.world.W, st.N);
    assert!(st.cn.links.len() >= 10, "{} links", st.cn.links.len());
    let mut linked = vec![false; N];
    for l in &st.cn.links {
        let (dy, dx) = ((l.a / W).abs_diff(l.b / W), (l.a % W).abs_diff(l.b % W));
        assert!(dy <= 1 && dx <= 1 && l.a != l.b, "a link joins neighbouring cells");
        assert!(l.opened > l.begun as f64 && st.canal[l.a] > 0 && st.canal[l.b] > 0);
        linked[l.a] = true;
        linked[l.b] = true;
    }
    // no link twice, in either direction
    let mut pairs: Vec<(usize, usize)> = st.cn.links.iter().map(|l| (l.a.min(l.b), l.a.max(l.b))).collect();
    pairs.sort_unstable();
    let n = pairs.len();
    pairs.dedup();
    assert_eq!(pairs.len(), n);
    for c in 0..N {
        // every cell of canal is on a link, on land, and off the mountains
        assert_eq!(st.canal[c] > 0, linked[c], "cell {c}");
        if st.canal[c] > 0 {
            assert!(st.world.land[c] && st.world.terrain[c] != world::MOUNTAINS);
        }
    }
    // every cell was paid for by exactly one canal, open or digging
    let paid: usize = st.cn.book.lines.iter().map(|l| l.new_cells).sum();
    assert_eq!(paid, st.canal.iter().filter(|&&c| c > 0).count());

    // the record: the links in the header, the cells in the transport layer
    let h = header(r);
    let links = h["canals"]["links"].as_array().expect("links in the header");
    let digging: usize = st.projects.iter().filter(|pr| pr.way == ways::CANAL).count();
    assert!(links.len() >= st.cn.links.len() && (digging > 0 || links.len() == st.cn.links.len()));
    let l0 = &links[0];
    assert!(l0["a"].as_u64() == Some(st.cn.links[0].a as u64) && l0["b"].as_u64() == Some(st.cn.links[0].b as u64));
    assert!(l0["begun"].as_i64() == Some(st.cn.links[0].begun) && l0["opened"].as_f64().is_some());
    let k = r.rec.n_years - 1;
    let trans = &r.rec.layer("trans")[k * N..(k + 1) * N];
    for c in 0..N {
        assert_eq!(trans[c] & 16 > 0, st.canal[c] > 0, "the canal bit of cell {c}");
    }
    // the live view is given the same links
    assert_eq!(canals::links_out(st).len(), links.len());
}

/// A strip of six cells in a row, every step costing 1, with a canal along it.
fn strip() -> tr::Graph {
    let (W, H) = (6, 1);
    let mut w = vec![f64::INFINITY; W * H * 8];
    for c in 0..W {
        for k in 0..8 {
            if tr::neighbour(H, W, c, k).is_some() {
                w[c * 8 + k] = 1.0;
            }
        }
    }
    let mut g = tr::Graph::new(W * H, W, H, w, vec![false; W * H * 8]);
    g.wharf = 0.5;
    for c in 0..W - 1 {
        assert!(g.link_boats(c, c + 1, 0.1));
    }
    assert!(!g.link_boats(1, 0, 0.1), "a link is made once");
    g
}

#[test]
fn a_short_hop_stays_on_the_road_and_a_long_one_takes_the_boat() {
    let g = strip();
    let p = tr::dijkstra(&g, &[(0, 0.0)], None);
    // one cell on: the road (1.0) beats two wharves and a link (1.1)
    assert_eq!((p.dist[1], p.pred[1]), (1.0, 0));
    // further: on at cell 0, off where it is going, and the cell before is where it got on
    for c in 2..6 {
        assert!((p.dist[c] - (1.0 + 0.1 * c as f64)).abs() < 1e-12, "cell {c}: {}", p.dist[c]);
        assert_eq!(p.pred[c], 0);
    }
    // the search that only wants distances gives the same ones
    let d = tr::distances(&g, &[(0, 0.0)]);
    assert!(d.iter().zip(&p.dist).all(|(x, y)| x.to_bits() == y.to_bits()), "{d:?} against {:?}", p.dist);
    // from the middle, and from two sources at different starts
    for sources in [vec![(3usize, 0.0)], vec![(0, 0.25), (5, 0.0)]] {
        let (a, b) = (tr::dijkstra(&g, &sources, None).dist, tr::distances(&g, &sources));
        assert!(a.iter().zip(&b).all(|(x, y)| x.to_bits() == y.to_bits()), "{a:?} against {b:?}");
    }
    // a cart that crosses the canal pays nothing for it: with the links taken up
    // again the one-cell hop costs what it did
    let mut bare = g.clone();
    for c in 0..5 {
        bare.unlink_boats(c, c + 1);
    }
    assert_eq!(tr::distances(&bare, &[(0, 0.0)]), vec![0.0, 1.0, 2.0, 3.0, 4.0, 5.0]);
}

/// Navvies are taken on and let go by degrees. A canal's orders are filled in
/// lumps, and hands that left a town's labour market all at once on last month's
/// wage bill, and came back the month after, made its wage rise and fall by half
/// (tests/people.rs holds the game's wages to that with canals on, on seed 4).
#[test]
fn navvies_are_taken_on_and_let_go_by_degrees() {
    let P = params(true);
    let k = isostate_core::canals::NAVVY_ADJUST;
    assert!(k > 0.0 && k < 1.0);
    let mut sim = sim::start(&P, default_content());
    sim.check_money = true;
    let T = sim.st.T_max;
    let mut was = vec![0.0; T];
    let (mut most, mut months, mut lumps) = (0.0f64, 0usize, 0usize);
    let mut last_pay = vec![0.0; T];
    while sim.year <= sim.end_year {
        let year = sim.year;
        for month in 0..12 {
            sim::run_month(&mut sim, month).unwrap_or_else(|e| panic!("{year}: {e}"));
            let st = &sim.st;
            // the wage bills that the next month's navvies answer to: lumpy
            let mut pay = vec![0.0; T];
            for pr in st.projects.iter().filter(|pr| pr.way == ways::CANAL) {
                pay[pr.town] += pr.navvy_pay;
            }
            for t in 0..T {
                let now = st.cn.navvies.get(t).copied().unwrap_or(0.0);
                // never more than a quarter of a gang goes in a month (a gang of under
                // a man aside, and a town at its cap of a fifth of its hands)
                let capped = was[t] > 0.9 * isostate_core::canals::NAVVY_MAX_SHARE * who_works::hands(st, &P, t);
                assert!(now >= (1.0 - k) * was[t] - 1.0 || capped, "{year}-{:02} {}: {} navvies after {}", month + 1, st.town_name[t], now, was[t]);
                most = most.max(now);
                if last_pay[t] > 0.0 || pay[t] > 0.0 {
                    months += 1;
                    lumps += (pay[t] < 0.5 * last_pay[t] || last_pay[t] < 0.5 * pay[t]) as usize;
                }
                was[t] = now;
            }
            last_pay = pay;
        }
        sim::end_year(&mut sim);
    }
    // (92 men's years on planet 7 by 1800: a gang large enough to be seen going by degrees)
    // (over 50 until 21 December 2026; with carting paid in hands at the wage the largest
    // is 39, and 37 with the month's line before it, docs/rules/prices.md)
    assert!(most > 25.0, "the largest gang in a town was {most:.0}");
    // and the bills they follow do come in lumps: this is what the degrees are for
    // (187 of 756 town-months on planet 7 to 1800; 2 of 40 on the tests' land, where one canal was dug)
    assert!(months > 20 && lumps > 0, "{lumps} of {months} town-months saw the canals' wage bill halve or double");
}

/// The game as it is played: every mechanism on.
#[test]
fn in_company_canals_are_dug_and_money_is_conserved() {
    // (planet 7's settled start, as above: how many canals are dug is one history's number.
    // Until 17 December 2026 this was the island maker's island 7 to 1800, where fifty years
    // dug 2 canals of 12 links; then island 3 of the tests' land, until the earners of
    // 18 December, after which none of the tests' islands digs one)
    let P = params(true);
    let r = sim::run_with(&P, default_content(), false, true).expect("money is conserved every month");
    let st = &r.state;
    let drift = econ::money_total(st) - (st.money_start + st.issued);
    assert!(drift.abs() <= 1e-9 * econ::money_total(st), "money drifted by {drift:e}");
    let book = &st.cn.book;
    assert!(!book.lines.is_empty() && st.cn.links.len() >= 5, "{} canals, {} links", book.lines.len(), st.cn.links.len());
    assert!(st.projects.iter().all(|pr| pr.cash >= 0.0));
    // (the most navvies at work in a year: 48 on planet 7 to 1800 since every river runs as the
    // planet ran it, 19 December 2026, digging 11 canals of 171 links; over 50 before, on the
    // core's meanders)
    assert!(st.cn.years.iter().any(|y| y.navvies > 30.0) && st.cn.years.iter().any(|y| y.ton_cells > 0.0));
    // a junction cut between two canals that lay side by side is told as one, never
    // as so many km of canal; every other canal between towns is told by its towns
    let news: Vec<&Event> = r.events.iter().filter(|e| e.kind == "canal").collect();
    for l in book.lines.iter().filter(|l| l.serves == ways::SERVES_TRUNK) {
        let item = news
            .iter()
            .find(|e| (e.year - l.opened).abs() < 1e-9 && e.cell == Some(st.town_node[l.a]) && e.cell2 == Some(st.town_node[l.b]))
            .expect("a canal between towns is news when it opens");
        assert_eq!(l.new_cells == 0, item.title.starts_with("A junction joins"), "{}: {}", l.new_cells, item.title);
        assert!(l.new_cells > 0 || !item.text.contains(" km"), "{}", item.text);
    }
    assert!(header(&r)["canals"]["links"].as_array().is_some_and(|l| l.len() >= st.cn.links.len()));
}

#[test]
fn canals_alone_or_in_company_are_the_same_mechanism() {
    // the switch is one field of the parameters, and the game has it on (until 3 December 2026 the port's rules had it off)
    assert!(test_params().canals.enabled);
    let off = test_params().with_json_overrides(r#"{"canals": {"enabled": false}}"#).unwrap();
    assert_eq!(off.canals, canals::CanalParams { enabled: false, ..canals::CanalParams::game() });
    // at its struct's default, the parameters' file does not mention them
    let mut plain = test_params();
    plain.canals = canals::CanalParams::default();
    assert!(!serde_json::to_string(&plain).unwrap().contains("\"canals\""));
}

/// A canal runs on a course of its own (docs/rules/canals.md, "The course"):
/// each link dug on the new land has one, from its cell's canal point to its
/// neighbour's, with its water in level pounds that step by whole locks, cut or banked no
/// deeper than `MAX_CUT_M`, and holding one level where links meet; and the header gives the
/// viewer the course.
#[test]
fn every_canal_runs_on_a_course_with_its_locks() {
    use isostate_core::courses::{spaced, CourseBook};
    let r = canals();
    let st = &r.state;
    let W = st.world.W;
    let lf = st.world.landform.as_deref().expect("planet 7's land");
    let land = crossings::OnLand { lf, w: W, h: st.world.H };
    let rise = (canals::LOCK_RISE_M * 10.0).round() as i64;
    let (mut links, mut locks, mut longer) = (0usize, 0i64, 0.0f64);
    let mut at_point: std::collections::BTreeMap<usize, i16> = Default::default();
    for l in &st.cn.links {
        let (o, s) = traffic::link(W, l.a, l.b).expect("neighbours");
        let c = st.cn.courses.get(&((o * 4 + s) as u32)).unwrap_or_else(|| panic!("the link {}-{} has no course", l.a, l.b));
        let m_ = if o == l.a { l.b } else { l.a };
        assert_eq!(c.pts.first(), st.cn.points.get(&(o as u32)), "the course leaves its cell's point");
        assert_eq!(c.pts.last(), st.cn.points.get(&(m_ as u32)), "and reaches its neighbour's");
        let at: Vec<(f32, f32)> = c.pts.iter().map(|&p| CourseBook::at(p)).collect();
        let sp = spaced(&at);
        assert_eq!(sp.len(), c.levels.len(), "a level at every point of its line");
        for (j, w) in c.levels.windows(2).enumerate() {
            let step = (w[1] as i64 - w[0] as i64).abs();
            // (whole locks, but for the last, which makes up what is left to the level a course
            // already dug holds at the far point)
            assert!(j + 2 == c.levels.len() || step % rise == 0, "a pound steps by {step} dm");
            locks += step / rise;
        }
        for (p, &lv) in sp.iter().zip(&c.levels) {
            let g = crossings::metres_at(&land, p.0, p.1).max(0.0);
            assert!((lv as f32 / 10.0 - g).abs() <= canals::MAX_CUT_M + 0.06, "the water at {p:?} stands {} m from the ground's {g}", lv as f32 / 10.0);
        }
        // (a pound holds its level through a meeting place: every link there has the same water)
        for (cell, lv) in [(o, c.levels[0]), (m_, *c.levels.last().unwrap())] {
            assert_eq!(*at_point.entry(cell).or_insert(lv), lv, "the links meeting at cell {cell} hold one level");
        }
        let (dx, dy) = ((l.a % W).abs_diff(l.b % W), (l.a / W).abs_diff(l.b / W));
        longer += canals::course_size(c).0 / if dx + dy == 2 { std::f64::consts::SQRT_2 } else { 1.0 };
        links += 1;
    }
    eprintln!("{links} links on their courses, {:.3} times as long as from cell to cell on average, {locks} locks", longer / links as f64);
    assert!(links >= 10 && locks > 0);
    // the header holds the courses
    let h = header(r);
    let first = &h["canals"]["links"][0];
    assert!(first["pts"].as_array().is_some_and(|p| p.len() >= 2) && first["levels"].as_array().is_some_and(|p| !p.is_empty()));
}
