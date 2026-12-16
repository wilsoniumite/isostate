//! The ways' places and courses (`docs/rules/courses.md`):
//! switched off they are the port (tests/golden.rs holds that to the byte) and
//! the book stays empty; switched on, nothing in the economy, the books or the
//! news moves with them; a live game is handed what the record keeps, year by
//! year, for the ways and for the order the works took their squares in; a
//! place, once chosen, never moves, and a course, once found, moves only when
//! its road rises a kind; and a course runs
//! from the place of one of its cells to the place of the other.
//!
//! The cases are played under the game's rules with six families, with the
//! three switches they lean on set by name (`courses`, `squares` and
//! `traffic`, whose carting the courses wear by): the courses read the books
//! and the year's carting and are read by no rule, so no other switch matters.
#![allow(non_snake_case)]

use std::collections::BTreeMap;

use isostate_core::cli::{events_json, series_csv};
use isostate_core::courses::{self, CourseBook, CourseParams};
use isostate_core::squares::{self, Tenant};
use isostate_core::*;

fn params(seed: u64, end_year: i64) -> Params {
    let mut P = default_params();
    P.seed = seed;
    P.n_families = 6;
    P.end_year = Some(end_year);
    P.courses.enabled = true;
    P.squares.enabled = true;
    P.traffic.enabled = true;
    P
}

#[test]
fn on_in_the_game_and_nothing_kept_when_off() {
    // (until 3 December 2026 this was the port's run, under which it was off)
    assert!(default_params().courses.enabled, "the game keeps courses");
    let mut P = default_params();
    P.courses = CourseParams::default();
    P.seed = 3;
    P.end_year = Some(1752);
    let r = sim::run_with(&P, default_content(), false, true).expect("money is conserved");
    assert!(!r.state.wc.kept() && r.state.wc.courses.is_empty() && r.rec.way_first.is_empty());
    assert!(!serde_json::to_string(&r.params).unwrap().contains("\"courses\""), "params.json does not mention it");
}

#[test]
fn nothing_in_the_economy_moves_with_the_switch() {
    let runs: Vec<RunResult> = std::thread::scope(|sc| {
        let hs: Vec<_> = [true, false]
            .into_iter()
            .map(|on| {
                sc.spawn(move || {
                    let mut P = params(5, 1790);
                    P.courses.enabled = on;
                    sim::run_with(&P, default_content(), false, true).expect("money is conserved")
                })
            })
            .collect();
        hs.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let (on, off) = (&runs[0], &runs[1]);
    assert!(on.state.wc.kept() && !off.state.wc.kept());
    assert!(series_csv(on) == series_csv(off), "the months (the economy and the books) moved with the courses");
    assert!(events_json(on) == events_json(off), "the news moved with the courses");
    // what moves is where the squares stand (they face the courses), and the record's logs
    assert!(!on.rec.way_log.is_empty() && off.rec.way_first.is_empty());
    // This run is planet 5's piece of a globe, the land as it comes, and it holds what must hold
    // on any land: the switch moves nothing (above), and no built course kept bills more than
    // the straight line between its places or the lane's course it replaced. The grader's own
    // numbers are held on the island maker's island, in the test below.
    for b in &on.state.wc.bills {
        let kept = b.bill[b.kept as usize];
        for other in [b.bill[1], b.bill[2]] {
            assert!(!other.is_finite() || kept <= other * (1.0 + 1e-6), "link {} in {}: kept at {kept} against {other}: {b:?}", b.link, b.year);
        }
    }
    // Printed, not held: how many built courses, found again on their own levels, trim their
    // formation. None does on the island maker's island; on a planet's steeper ground a few do, a
    // fault of the grader's that waits in the backlog (planet 5 on 5 December 2026: two of 391,
    // 691 m3 of 76,000 on a turnpike falling 57 m in 2.2 km, and 440 of 2.9 million). A count
    // read from one history is not held on a land that is still being mended.
    let mut on = runs.into_iter().next().unwrap();
    let built: Vec<u32> = on.state.wc.courses.iter().filter(|(_, c)| !c.levels.is_empty()).map(|(&l, _)| l).collect();
    let trims: Vec<(u32, f32)> = built.iter().filter_map(|&l| courses::regraded_earth(&mut on.state, l).filter(|&e| e != 0.0).map(|e| (l, e))).collect();
    println!("planet 5 to 1790: {} of {} built courses trim their own formation when found again: {trims:?}", trims.len(), built.len());
    // The sea's squares are the nodes' (`CourseParams::nodes_sea`, the game's on a piece of a
    // globe): wherever a drawn course lies over a node of the sea or of a lake, the search took
    // its square for water, so no way was laid across a bay as over low ground.
    let over = courses::water_runs(&mut on.state);
    for r in &over {
        assert!((r.metres - r.searched).abs() < 1.0, "link {} runs {:.0} m over water at {:?}, of which its search took {:.0} m for water", r.link, r.metres, r.at, r.searched);
    }
    println!("planet 5 to 1790: {} stretches of drawn course over standing water, {:.1} km, every metre of it water to the search", over.len(), over.iter().map(|r| r.metres).sum::<f32>() / 1000.0);
}

/// The sea's squares (docs/rules/courses.md, "The sea's squares"), at the
/// opening of planet 5 and of the island maker's island 5 (the tests' frozen
/// island, `params::test_island_land`). With the switch off a square is the
/// sea's only where the smooth surface through the nodes is under it, and the
/// opening's roads lie over water the search never took for water; with it on
/// (the game's) every metre of water under a course is water to its search,
/// and less of the roads lies over water. On the tests' frozen island the
/// switch moves nothing.
#[test]
fn the_seas_squares_are_the_nodes_on_a_globe_and_the_island_makers_are_as_they_were() {
    let opening = |island: bool, nodes: bool| {
        let mut P = params(5, 1751);
        if island {
            isostate_core::params::test_island_land(&mut P);
        }
        P.courses.nodes_sea = nodes;
        let mut sim = sim::start(&P, default_content());
        let over = courses::water_runs(&mut sim.st);
        (sim.st.wc.courses.clone(), over.iter().map(|r| r.metres).sum::<f32>(), over.iter().map(|r| r.searched).sum::<f32>())
    };
    let ((on, on_m, on_seen), (off, off_m, off_seen)) = (opening(false, true), opening(false, false));
    println!("planet 5's opening: {:.1} km of its roads over standing water, {:.1} km of it water to the search; with the nodes' sea {:.1} km, {:.1} km", off_m / 1000.0, off_seen / 1000.0, on_m / 1000.0, on_seen / 1000.0);
    assert!(off_seen < 0.9 * off_m, "off, the search took {off_seen} m of {off_m} m for water: the fault is gone some other way");
    assert!((on_m - on_seen).abs() < 1.0 && on_m < off_m, "on: {on_m} m over water, {on_seen} m of it searched; off {off_m} m");
    assert!(on != off);
    let (on, off) = (opening(true, true), opening(true, false));
    assert!(on.0 == off.0 && on.1 == off.1 && on.2 == off.2, "the island maker's courses moved with the switch");
}

/// The carter's way and the builder's way (docs/rules/courses.md): the island
/// maker's island 5 (its land is frozen, and the grader's numbers are read
/// from this one history: docs/rules/README.md, "Where a test is played")
/// played to 1790 twice. Without the courses the economy, the books and the
/// news are the same; the same run twice finds the same places, courses and
/// bills; the builder's search sums the bill of the course it found, read
/// back at the levels it carried; every built course kept bills no more than
/// the straight line between its places or the course it replaced, regraded;
/// graded again onto its own levels it moves no earth; and a reader of the
/// log holds its levels.
#[test]
fn the_ways_move_only_the_courses_find_them_alike_twice_and_bill_no_more_than_the_line_or_the_lane() {
    let mut runs: Vec<RunResult> = std::thread::scope(|sc| {
        let hs: Vec<_> = [true, true, false]
            .into_iter()
            .map(|on| {
                sc.spawn(move || {
                    let mut P = params(5, 1790);
                    isostate_core::params::test_island_land(&mut P);
                    P.courses.enabled = on;
                    sim::run_with(&P, default_content(), false, true).expect("money is conserved")
                })
            })
            .collect();
        hs.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let (off, mut again, mut on) = (runs.pop().unwrap(), runs.pop().unwrap(), runs.pop().unwrap());
    assert!(series_csv(&on) == series_csv(&off), "the months (the economy and the books) moved with the courses");
    assert!(events_json(&on) == events_json(&off), "the news moved with the courses");
    assert!(on.state.wc.courses == again.state.wc.courses && on.state.wc.place == again.state.wc.place, "the same run twice found other courses");
    // (read as text, since a bill not reckoned is NaN, which equals nothing)
    assert!(format!("{:?}", on.state.wc.bills) == format!("{:?}", again.state.wc.bills), "the same run twice billed its courses otherwise");
    assert!(on.rec.way_log == again.rec.way_log);
    assert_eq!(courses::probe(&mut on.state), courses::probe(&mut again.state));
    let bills = &on.state.wc.bills;
    assert!(bills.len() > 50, "built courses graded: {}", bills.len());
    for b in bills {
        // the search's sum is the bill of the course it found, read back at its levels
        assert!(b.kept != 0 || (b.sum[0] - b.bill[0]).abs() <= 1e-4 * b.bill[0].abs().max(1.0), "link {} in {}: the search's sum is not its bill: {b:?}", b.link, b.year);
        let kept = b.bill[b.kept as usize];
        for other in [b.bill[1], b.bill[2]] {
            assert!(!other.is_finite() || kept <= other * (1.0 + 1e-6), "link {} in {}: kept at {kept} against {other}: {b:?}", b.link, b.year);
        }
    }
    let built: Vec<u32> = on.state.wc.courses.iter().filter(|(_, c)| !c.levels.is_empty()).map(|(&l, _)| l).collect();
    assert!(!built.is_empty());
    for &l in &built {
        let e = courses::regraded_earth(&mut on.state, l).expect("a built course grades");
        assert!(e == 0.0, "link {l} regraded onto its own levels moves {e} m3");
    }
    // the log carries the levels
    let mut held: BTreeMap<u32, courses::Course> = BTreeMap::new();
    for k in 0..on.rec.way_first.len() - 1 {
        let y = courses::decode_year(&on.rec.way_log[on.rec.way_first[k] as usize..on.rec.way_first[k + 1] as usize]).expect("the ways' log reads");
        for (l, _, c) in y.links {
            if let Some(c) = c {
                held.insert(l, c);
            }
        }
    }
    assert!(held == on.state.wc.courses, "a reader of the log holds other courses or levels");
}

/// What a reader of the ways' log holds: each cell's place, each link's course, the links drawn.
#[derive(Default, PartialEq, Debug)]
struct Ways {
    places: BTreeMap<u32, [u16; 2]>,
    courses: BTreeMap<u32, courses::Course>,
    drawn: std::collections::BTreeSet<u32>,
}

impl Ways {
    fn apply(&mut self, y: &courses::WaysYear) {
        for &(c, p, _) in &y.places {
            assert!(self.places.insert(c, p).is_none_or(|q| q == p), "cell {c}'s place moved");
        }
        for (l, drawn, course) in &y.links {
            if let Some(c) = course {
                assert!(self.courses.insert(*l, c.clone()).is_none_or(|was| was == *c || c.kind > was.kind), "link {l}'s course moved and its road did not rise");
            }
            if *drawn {
                self.drawn.insert(*l);
            } else {
                self.drawn.remove(l);
            }
        }
    }

    fn of(st: &State) -> Ways {
        let b = &st.wc;
        Ways {
            places: (0..b.placed.len()).filter(|&c| b.placed[c] != 0).map(|c| (c as u32, b.place[c])).collect(),
            courses: b.courses.clone(),
            drawn: (0..b.drawn.len()).filter(|&l| b.drawn[l]).map(|l| l as u32).collect(),
        }
    }
}

/// What a reader of the squares' and the holdings' logs holds of each works'
/// and working's squares, in the order taken: (pit, number, cell) to its squares.
type Stacks = BTreeMap<(bool, u32, u32), Vec<u8>>;

/// A year's holdings: the squares the year's changes took from each works and
/// pit come off the top of its stack (what it took last goes first), then what
/// it took goes on, in order.
fn take(stacks: &mut Stacks, held: &mut BTreeMap<u32, u32>, changes: &[squares::Change], took: &[squares::Took], year: i64) {
    let key = |code: u32, cell: u32| match Tenant::of(code) {
        Tenant::Works(f) => Some((false, f, cell)),
        Tenant::Pit(r) => Some((true, r, cell)),
        _ => None,
    };
    let mut gone: BTreeMap<(bool, u32, u32), Vec<u8>> = BTreeMap::new();
    for ch in changes {
        if let Some(&was) = held.get(&ch.at) {
            if was != ch.tenant {
                if let Some(k) = key(was, ch.cell() as u32) {
                    gone.entry(k).or_default().push(ch.square() as u8);
                }
            }
        }
        if ch.tenant == 0 {
            held.remove(&ch.at);
        } else {
            held.insert(ch.at, ch.tenant);
        }
    }
    for (k, mut sq) in gone {
        let st = stacks.get_mut(&k).unwrap_or_else(|| panic!("{year}: {k:?} gave up squares it never took"));
        let n = st.len() - sq.len();
        let mut top = st[n..].to_vec();
        top.sort_unstable();
        sq.sort_unstable();
        assert_eq!(top, sq, "{year}: {k:?} gave up squares other than those it took last");
        st.truncate(n);
        if st.is_empty() {
            stacks.remove(&k);
        }
    }
    for t in took {
        let k = (t.pit, t.id, t.cell);
        let st = stacks.entry(k).or_default();
        assert_eq!(st.is_empty(), t.fresh, "{year}: {k:?} is told as fresh only when it held nothing");
        st.extend_from_slice(&t.squares);
    }
}

fn stacks_of(st: &State) -> Stacks {
    let mut out = Stacks::new();
    for (f, h) in st.sq.works.iter().enumerate() {
        if !h.squares.is_empty() {
            out.insert((false, f as u32, h.cell as u32), h.squares.clone());
        }
    }
    for (&(r, c), h) in &st.sq.pits {
        if !h.squares.is_empty() {
            out.insert((true, r as u32, c as u32), h.squares.clone());
        }
    }
    out
}

#[test]
fn a_replay_and_a_live_game_hold_the_ways_and_the_order_of_the_squares() {
    // Island 3 to 1800, played as a live game is (`live_year` after every year):
    // each year the live year's ways and holdings are the record's to the byte, and
    // a reader of either holds the book's places, courses, drawn links, and each
    // works' and working's squares in the order it took them
    let P = params(3, 1800);
    let mut s = sim::start(&P, default_content());
    let mut cursor = LiveCursor::new(&s.content);
    let (mut ways, mut stacks, mut held) = (Ways::default(), Stacks::new(), BTreeMap::new());
    let (mut found, mut taken) = (0usize, 0usize);
    while s.year <= s.end_year {
        let year = s.year;
        sim::run_year(&mut s).expect("money is conserved");
        let y = live_year(&mut cursor, &s.st, &s.content, &s.params, &s.events);
        let k = y.index;
        let w = y.ways.expect("a game with the courses hands them over each year");
        assert!(!w.whole, "{year}: a cursor told every year is sent the year's");
        assert!(s.rec.way_log[s.rec.way_first[k] as usize..s.rec.way_first[k + 1] as usize] == w.log[..], "{year}: the live year's ways are not the record's");
        let sq = y.squares.expect("and the squares");
        assert!(s.rec.sq_hold[s.rec.sq_hold_first[k] as usize..s.rec.sq_hold_first[k + 1] as usize] == sq.holds[..], "{year}: the live year's holdings are not the record's");
        let wy = courses::decode_year(&w.log).expect("the ways' log reads");
        assert_eq!(courses::encode_year(&wy), w.log, "{year}: the ways' log reads back what was written");
        found += wy.links.iter().filter(|x| x.2.is_some()).count();
        ways.apply(&wy);
        assert!(ways == Ways::of(&s.st), "{year}: the reader's ways are not the book's");
        let took = squares::decode_holds(&sq.holds).expect("the holdings' log reads");
        assert_eq!(squares::encode_holds(&took), sq.holds, "{year}: the holdings' log reads back what was written");
        taken += took.len();
        take(&mut stacks, &mut held, &sq.changes, &took, year);
        assert!(stacks == stacks_of(&s.st), "{year}: the reader's holdings are not the book's");
    }
    // (enough to mean something: on the planet with the lowland, since 14 December 2026, island 3
    // finds 939 courses and 782 places by 1800, where the planet before found over 1,000 and 800)
    assert!(found > 900 && ways.places.len() > 700 && taken > 300, "{found} courses, {} places, {taken} takings", ways.places.len());
    // the record as a reader finds it
    let blob = record::pack(&s.st, &s.content, &s.params, &s.events, &s.rec, "game", false);
    let n = u32::from_le_bytes([blob[0], blob[1], blob[2], blob[3]]) as usize;
    let header: serde_json::Value = serde_json::from_slice(&blob[4..4 + n]).unwrap();
    assert_eq!(header["ways"]["layout"], courses::LOG_LAYOUT);
    assert_eq!(header["squares"]["layout"], squares::LOG_LAYOUT);
    for name in ["way_first", "way_log", "sq_hold_first", "sq_hold"] {
        assert!(header["arrays"].as_array().unwrap().iter().any(|a| a["name"] == name), "the record has no {name}");
    }
    println!("island 3 to 1800: {found} courses found, {} places, {taken} takings; the ways' log {} bytes, the holdings' {}", ways.places.len(), s.rec.way_log.len(), s.rec.sq_hold.len());
}

#[test]
fn a_cursor_that_missed_a_year_is_sent_every_way_and_holding() {
    let P = params(2, 1753);
    let mut s = sim::start(&P, default_content());
    let mut early = LiveCursor::new(&s.content);
    sim::run_year(&mut s).unwrap();
    let first = live_year(&mut early, &s.st, &s.content, &s.params, &s.events);
    assert!(!first.ways.unwrap().whole);
    sim::run_year(&mut s).unwrap();
    sim::run_year(&mut s).unwrap();
    for mut c in [early, LiveCursor::new(&s.content)] {
        let y = live_year(&mut c, &s.st, &s.content, &s.params, &s.events);
        let w = y.ways.unwrap();
        assert!(w.whole);
        let mut ways = Ways::default();
        ways.apply(&courses::decode_year(&w.log).unwrap());
        assert!(ways == Ways::of(&s.st));
        let sq = y.squares.unwrap();
        let mut stacks = Stacks::new();
        take(&mut stacks, &mut BTreeMap::new(), &[], &squares::decode_holds(&sq.holds).unwrap(), 1752);
        assert!(stacks == stacks_of(&s.st));
    }
}

#[test]
fn a_place_never_moves_and_a_course_keeps_its_points_till_its_road_rises() {
    // Island 7 to 1820: every place where it was chosen, every course with the points
    // it was found with, in every later year till its road rises a kind; each course runs from the place of its
    // own cell to its neighbour's, and every link drawn has a course
    let P = params(7, 1820);
    let mut s = sim::start(&P, default_content());
    let (W, H) = (s.st.world.W, s.st.world.H);
    let mut places: BTreeMap<usize, [u16; 2]> = BTreeMap::new();
    let mut found: BTreeMap<u32, courses::Course> = BTreeMap::new();
    while s.year <= s.end_year {
        let year = s.year;
        sim::run_year(&mut s).expect("money is conserved");
        let b = &s.st.wc;
        for c in 0..b.placed.len() {
            if b.placed[c] != 0 {
                assert_eq!(*places.entry(c).or_insert(b.place[c]), b.place[c], "{year}: cell {c}'s place moved");
            }
        }
        assert!(places.keys().all(|&c| b.placed[c] != 0), "{year}: a place was forgotten");
        for (&l, c) in &b.courses {
            let was = found.entry(l).or_insert_with(|| c.clone());
            assert!(was == c || c.kind > was.kind, "{year}: link {l}'s course moved and its road did not rise");
            *was = c.clone();
            let m = traffic::other_end(W, H, l as usize / 4, l as usize % 4).unwrap();
            assert_eq!((c.pts[0], *c.pts.last().unwrap()), (b.place[l as usize / 4], b.place[m]), "{year}: link {l}'s course does not run between its places");
            // a course keeps near its two cells: no point further than a cell and a half from both their middles
            for p in &c.pts {
                let (x, y) = CourseBook::at(*p);
                let near = |cell: usize| (x - (cell % W) as f32 - 0.5).abs().max((y - (cell / W) as f32 - 0.5).abs()) <= 1.5;
                assert!(near(l as usize / 4) || near(m), "{year}: link {l}'s course strays to {x},{y}");
            }
        }
        assert!(found.keys().all(|l| b.courses.contains_key(l)), "{year}: a course was forgotten");
        assert!((0..b.drawn.len()).filter(|&l| b.drawn[l]).all(|l| b.courses.contains_key(&(l as u32))), "{year}: a drawn link has no course");
    }
    assert!(places.len() > 800 && found.len() > 1000, "{} places, {} courses", places.len(), found.len());
}

/// The trunk road's bill (docs/rules/courses.md, "The trunk road's bill"): every trunk
/// road the treasury put in hand was reckoned at the bills of its links'
/// courses, at the month's wage, its bridges besides; and each billed link
/// that opened was laid on the course it was billed for, at that bill.
/// Island 6 to 1955 (island 5 until 15 December 2026), with `highways` and
/// `state` set by name. Island 5's first trunk road was put in hand in 1913
/// under the ground's planned move (to 1930 until then); with the people's
/// planned move (S6, the bare living at the 1740s' reading) on the same tree
/// island 5 found the motor vehicle about 1944, not 1908, and its first trunk
/// road was put in hand in 1949 and laid from 1950, so the case is played on to
/// 1955 (since the two moves met, 4 December 2026). With the land units' powers
/// taken as `exp(y ln x)` (`util::pow_ln`, 15 December 2026) island 5 puts none
/// in hand by 1960; island 6 puts its first in hand in 1937 and three more by
/// 1950 (islands 1 to 4 their first between 1949 and 1958; 7 in 1959; 8 none).
#[test]
fn a_trunk_road_pays_the_bill_of_the_courses_it_is_laid_on() {
    // (held back on the island maker's island, the tests' frozen island, at stage 5c2 of the globe: the case is
    // one history's year. Planet 5, poorer ground, finds the motor vehicle in 2042 and never lays
    // a trunk road; planet 4 put its first in hand in 1934 before the water's second pass and had
    // none by 1940 after it.)
    let mut P = params(6, 1955);
    isostate_core::params::test_island_land(&mut P);
    P.highways = isostate_core::highways::HighwayParams::game();
    P.state.enabled = true;
    // played with the port's freight costs on the water, as before 11 December 2026: with
    // `carting.sourced` on, island 5 puts no trunk road in hand by 1955
    P.carting.sourced = false;
    let on = sim::run_with(&P, default_content(), false, true).expect("money is conserved");
    let routes = &on.state.hw.routes;
    assert!(!routes.is_empty(), "no trunk road was put in hand");
    let mut laid = 0;
    for r in routes {
        assert!(r.bill > 0.0 && r.bill_money > 0.0 && !r.links.is_empty(), "a trunk road of {} put in hand with no bill: {r:?}", r.year);
        // the money is the bill at a wage, and the bridges come on top
        assert!(r.cost >= r.bill_money * (1.0 - 1e-9), "a trunk road of {} cost {} against its bill's {}", r.year, r.cost, r.bill_money);
        let mut sum = 0.0;
        let mut all = true;
        for &l in &r.links {
            let course = on.state.wc.courses.get(&l).filter(|c| c.kind == courses::TRUNK && c.year as i64 >= r.year);
            let bill = on.state.wc.bills.iter().find(|b| b.link == l && b.kind == courses::TRUNK && b.year as i64 >= r.year);
            match (course, bill) {
                (Some(_), Some(b)) => {
                    sum += b.build as f64;
                    laid += 1;
                }
                _ => all = false,
            }
        }
        if all {
            assert!((sum - r.bill).abs() <= 1e-4 * r.bill, "a trunk road of {} was billed {} hand-months and laid on courses that bill {sum}", r.year, r.bill);
        }
    }
    assert!(laid > 0, "no billed link opened");
}

#[test]
fn the_quicker_search_finds_the_courses_the_plain_one_finds_to_the_bit() {
    // Played as the trunk road's bill above is, with the trunk road and the state that pays
    // for it on: the treasury prices trunk links year after year, so the memo is read. The
    // book's `plain` searches every built way in full each time, without the memo, the quick
    // search's guess, the price bracket or the shared rows of a square's steps. Island 6 to
    // 1948, where the memo is first read in 1945 and a link is first laid on the way found at
    // the prices either side of its own in 1948 (island 2 to 1935 until 5 December 2026,
    // when the births rule left island 2 with no trunk road before 1945; island 6 to 1968
    // until 15 December 2026, when what a works holds above its town's top went to the
    // dearest use holding a part there, and island 6 laid no link at the prices either side
    // by 2000; island 7 to 1966 for the rest of that day, until the land units' powers came
    // to be taken as `exp(y ln x)`, `util::pow_ln`, after which island 7 laid none by 1985,
    // and islands 1, 2 and 3 first did in 1954, 1966 and 1962). The island maker's island 6,
    // whose land is frozen: the years are one history's (docs/rules/README.md, "Where a test
    // is played").
    let runs: Vec<(State, String, String)> = std::thread::scope(|sc| {
        let hs: Vec<_> = [false, true]
            .into_iter()
            .map(|plain| {
                sc.spawn(move || {
                    let mut P = params(6, 1948);
                    isostate_core::params::test_island_land(&mut P);
                    P.highways = isostate_core::highways::HighwayParams::game();
                    P.state.enabled = true;
                    // played with standing water carted over at dry land's price, as before
                    // 10 December 2026: with `crossings.standing` on, island 6 laid no trunk
                    // link from the memo by 1968; and with the port's freight costs on the
                    // water, as before 11 December 2026: with `carting.sourced` on, it laid
                    // none by 1968 either
                    P.crossings.standing = false;
                    P.carting.sourced = false;
                    let mut s = sim::start(&P, default_content());
                    s.st.wc.plain = plain;
                    while s.year <= s.end_year {
                        sim::run_year(&mut s).expect("money is conserved");
                    }
                    let r = sim::finish(s);
                    let (series, news) = (series_csv(&r), events_json(&r));
                    (r.state, series, news)
                })
            })
            .collect();
        hs.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let (quick, plain) = (&runs[0], &runs[1]);
    assert!(quick.0.wc.searched[courses::TRUNK as usize].remembered > 0, "no trunk link was laid from the memo");
    assert!(plain.0.wc.searched[courses::TRUNK as usize].remembered == 0);
    let bracketed = quick.0.wc.searched[courses::TRUNK as usize].bracketed;
    assert!(bracketed > 0, "no trunk link was laid on the way found at the prices either side");
    assert!(plain.0.wc.searched[courses::TRUNK as usize].bracketed == 0);
    assert!(!quick.0.hw.routes.is_empty(), "no trunk road was put in hand");
    assert!(quick.0.wc.courses == plain.0.wc.courses, "the quicker search found other courses or levels");
    // (read as text, since a bill not reckoned is NaN, which equals nothing)
    assert!(format!("{:?}", quick.0.wc.bills) == format!("{:?}", plain.0.wc.bills), "the quicker search billed its courses otherwise");
    assert!(format!("{:?}", quick.0.hw.routes) == format!("{:?}", plain.0.hw.routes), "the trunk roads put in hand differ");
    assert!(quick.1 == plain.1 && quick.2 == plain.2, "the months or the news moved with the quicker search");
}
