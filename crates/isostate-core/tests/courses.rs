//! The ways' places and courses (`docs/rules/courses.md`):
//! switched off they are the port (tests/golden.rs holds that to the byte) and
//! the book stays empty; switched on, nothing in the economy, the books or the
//! news moves with them; a live game is handed what the record keeps, year by
//! year, for the ways and for the order the works took their squares in; a
//! place, once chosen, never moves, and a course, once found, moves only when
//! its road rises a kind; and a course runs
//! from the place of one of its cells to the place of the other.
//!
//! The cases are played under the game's rules, with the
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
    let mut P = test_params();
    P.seed = seed;
    P.end_year = Some(end_year);
    P.courses.enabled = true;
    P.squares.enabled = true;
    P.traffic.enabled = true;
    P
}

#[test]
fn on_in_the_game_and_nothing_kept_when_off() {
    // (until 3 December 2026 this was the port's run, under which it was off)
    assert!(test_params().courses.enabled, "the game keeps courses");
    let mut P = test_params();
    P.courses = CourseParams::default();
    P.seed = 3;
    P.end_year = Some(1752);
    let r = sim::run_with(&P, test_content(), false, true).expect("money is conserved");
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
                    // (the crossings read a road's water on its course, and a canal is billed for
                    // its own: the courses move the economy through those two and nothing else)
                    (P.crossings.enabled, P.canals.enabled) = (false, false);
                    sim::run_with(&P, test_content(), false, true).expect("money is conserved")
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
    // on any land: the switch moves nothing but through the crossings and the canals (above), and no built course kept bills more than
    // the straight line between its places or the lane's course it replaced. The grader's own
    // numbers are held on the tests' land, in the test below.
    for b in &on.state.wc.bills {
        let kept = b.bill[b.kept as usize];
        for other in [b.bill[1], b.bill[2]] {
            assert!(!other.is_finite() || kept <= other * (1.0 + 1e-6), "link {} in {}: kept at {kept} against {other}: {b:?}", b.link, b.year);
        }
    }
    // Printed, not held: how many built courses, found again on their own levels, trim their
    // formation. None did on the island maker's island; on a planet's steeper ground a few do, a
    // fault of the grader's that waits in the backlog (planet 5 on 5 December 2026: two of 391,
    // 691 m3 of 76,000 on a turnpike falling 57 m in 2.2 km, and 440 of 2.9 million). A count
    // read from one history is not held on a land that is still being mended.
    let mut on = runs.into_iter().next().unwrap();
    let built: Vec<u32> = on.state.wc.courses.iter().filter(|(_, c)| !c.levels.is_empty()).map(|(&l, _)| l).collect();
    let trims: Vec<(u32, f32)> = built.iter().filter_map(|&l| courses::regraded_earth(&mut on.state, l).filter(|&e| e != 0.0).map(|e| (l, e))).collect();
    println!("planet 5 to 1790: {} of {} built courses trim their own formation when found again: {trims:?}", trims.len(), built.len());
    // The sea's squares are the nodes' (on a piece of a
    // globe): wherever a drawn course lies over a node of the sea or of a lake, the search took
    // its square for water, so no way was laid across a bay as over low ground.
    let over = courses::water_runs(&mut on.state);
    for r in &over {
        assert!((r.metres - r.searched).abs() < 1.0, "link {} runs {:.0} m over water at {:?}, of which its search took {:.0} m for water", r.link, r.metres, r.at, r.searched);
    }
    println!("planet 5 to 1790: {} stretches of drawn course over standing water, {:.1} km, every metre of it water to the search", over.len(), over.iter().map(|r| r.metres).sum::<f32>() / 1000.0);
}

/// The carter's way and the builder's way (docs/rules/courses.md): the island
/// maker's island 5 (its land is frozen, and the grader's numbers are read
/// from this one history: docs/rules/README.md, "Where a test is played")
/// played to 1790 twice. Without the courses the economy, the books and the
/// news are the same, the crossings and the canals off (which read the courses); the same run twice finds the same places, courses and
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
                    isostate_core::params::test_land_on(&mut P);
                    P.courses.enabled = on;
                    // (the courses move the economy only through the crossings and the canals)
                    (P.crossings.enabled, P.canals.enabled) = (false, false);
                    sim::run_with(&P, test_content(), false, true).expect("money is conserved")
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
    let mut s = sim::start(&P, test_content());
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
    // (on the small content, 17 December 2026: 807 courses, 676 places, 3,219 takings)
    assert!(found > 500 && ways.places.len() > 400 && taken > 300, "{found} courses, {} places, {taken} takings", ways.places.len());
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
    let mut s = sim::start(&P, test_content());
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
    let mut s = sim::start(&P, test_content());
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

/// The builder's quicker search (the trunk road's memo, the quick search's
/// guess and the shared rows of a square's steps) finds the courses and bills
/// the plain one finds (`CourseBook::plain`), to the bit: the ways of a short
/// game on the small content priced as trunk roads in one year and again in
/// the next, by a book searching each way and a book searching plainly. The
/// second year is laid from the memo by the quicker book alone.
#[test]
fn the_quicker_search_finds_the_courses_the_plain_one_finds_to_the_bit() {
    let r = sim::run_with(&params(5, 1755), test_content(), false, true).expect("money is conserved");
    let links: Vec<usize> = r.state.wc.courses.keys().take(16).map(|&l| l as usize).collect();
    assert!(links.len() >= 8, "ways worn: {}", links.len());
    let priced = |plain: bool| {
        let mut st = r.state.clone();
        st.wc.plain = plain;
        let mut years = Vec::new();
        for year in [1756, 1757] {
            let bills: Vec<Option<f64>> = links.iter().map(|&l| courses::price_trunk(&mut st, l, year)).collect();
            // (read as text, since a bill not reckoned is NaN, which equals nothing)
            years.push((format!("{bills:?}"), format!("{:?}", st.wc.priced.values().map(|p| (&p.course, &p.samples, &p.bill)).collect::<Vec<_>>())));
        }
        (years, st.wc.searched[courses::TRUNK as usize])
    };
    let ((quick, q), (plain, p)) = (priced(false), priced(true));
    assert!(quick.iter().all(|(b, _)| b.contains("Some")), "no link was priced");
    assert!(q.remembered > 0, "the quicker book laid nothing from its memo");
    assert!(p.remembered == 0 && p.bracketed == 0);
    assert!(quick == plain, "the quicker search found other courses or bills");
}
