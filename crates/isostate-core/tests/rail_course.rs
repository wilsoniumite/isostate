//! The railway's course (`docs/rules/rail-course.md`): switched off, the
//! book stays empty and the record has no rail log; switched on, nothing in
//! the economy, the books or the news moves with it; every cell of line has
//! its point, every course runs from the point of its link's own cell to its
//! neighbour's at the levels those points keep, no course climbs steeper than
//! the grade its search held, and the rail log read back is the book.
//!
//! The case is planet 3's piece of a globe to 1850, played under the game's
//! rules with six families and the switches it leans on set by name
//! (`railways`, whose promoters lay the lines, and `courses`, `squares` and
//! `traffic`, whose ground and town's squares the railway reads); the rule
//! is read by no other, so no other switch matters.
#![allow(non_snake_case)]

use isostate_core::cli::{events_json, series_csv};
use isostate_core::courses::{self, CourseBook};
use isostate_core::*;

fn params(on: bool) -> Params {
    let mut P = default_params();
    P.seed = 3;
    P.n_families = 6;
    P.end_year = Some(1850);
    P.railways.enabled = true;
    P.courses.enabled = true;
    P.squares.enabled = true;
    P.traffic.enabled = true;
    P.ways.rail_course = on;
    // (round the water, on in the game since 15 December 2026, and the least radius, since 16
    // December 2026, act only where the course is laid: off with it, so that the run without
    // the course has every way's switch off)
    P.ways.rail_round_water = on;
    P.ways.rail_radius = on;
    P
}

#[test]
fn the_railways_course_moves_nothing_and_holds_its_points_levels_and_grade() {
    assert!(default_params().ways.rail_course, "on in the game since roads stage 5c");
    assert!(!params::test_island().ways.rail_course, "off on the tests' island");
    let runs: Vec<RunResult> = std::thread::scope(|sc| {
        let hs: Vec<_> = [true, false].into_iter().map(|on| sc.spawn(move || sim::run_with(&params(on), default_content(), false, true).expect("money is conserved"))).collect();
        hs.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let (on, off) = (&runs[0], &runs[1]);
    // off: nothing kept, nothing recorded, nothing said in params.json
    assert!(!off.state.rc.kept() && off.state.rc.courses.is_empty() && off.rec.rail_first.is_empty());
    assert!(!serde_json::to_string(&off.params).unwrap().contains("\"ways\""), "params.json does not mention it");
    // on: the economy, the books and the news are the same to the bit
    assert!(series_csv(on) == series_csv(off), "the months (the economy and the books) moved with the railway's course");
    assert!(events_json(on) == events_json(off), "the news moved with the railway's course");
    let (st, rc) = (&on.state, &on.state.rc);
    assert!(rc.kept() && !rc.courses.is_empty(), "planet 3 has railways by 1850");
    let (w, h) = (st.world.W, st.world.H);
    // every cell of line, opened or building, has its point
    for c in 0..st.N {
        if st.rail[c] > 0 || st.projects.iter().any(|pr| pr.way == ways::RAILWAY && pr.cells.contains(&c)) {
            assert!(rc.pointed[c] != 0, "cell {c} carries a line and has no point");
        }
    }
    let dm = |k: i32| (k as f32 * 0.25 * 10.0).round() as i16;
    let (mut found, mut steep) = (0, 0);
    for (&l, course) in &rc.courses {
        let (c, m) = ((l / 4) as usize, traffic::other_end(w, h, (l / 4) as usize, (l % 4) as usize).unwrap());
        assert_eq!(course.pts.first(), Some(&rc.point[c]), "link {l} starts at its own cell's point");
        assert_eq!(course.pts.last(), Some(&rc.point[m]), "link {l} ends at its neighbour's point");
        assert_eq!(course.levels.len(), course.pts.len());
        assert_eq!((course.levels[0], *course.levels.last().unwrap()), (dm(rc.level[c]), dm(rc.level[m])), "link {l} meets its points at their kept levels");
        let q = &course.q;
        if q.found {
            found += 1;
            // the formation sample by sample: no two points further apart than the search's
            // samples are (half its longest step, 140 m, and the rounding of the points to 8 m)
            for i in 1..course.pts.len() {
                let (a, b) = (CourseBook::at(course.pts[i - 1]), CourseBook::at(course.pts[i]));
                let run = (b.0 - a.0).hypot(b.1 - a.1) * 2000.0;
                assert!(run <= 152.0, "link {l}'s points {} and {i} lie {run} m apart", i - 1);
            }
            let (a, b) = (CourseBook::at(rc.point[c]), CourseBook::at(rc.point[m]));
            assert!(q.length >= (b.0 - a.0).hypot(b.1 - a.1) * 2000.0 * (1.0 - 1e-3), "link {l} is shorter than the straight line");
            assert!(q.steepest <= q.held * (1.0 + 1e-3) + 1e-4, "link {l} climbs at {} where its search held {}", q.steepest, q.held);
            steep += (q.held > railways::RULING as f32 + 1e-4) as usize;
            assert!(q.bill.is_finite() && q.bill >= q.build * (1.0 - 1e-4), "link {l}'s bill");
        }
    }
    // the rail log, read back year by year, holds the points and the courses the book holds
    let n = on.rec.rail_first.len() - 1;
    let (mut points, mut links) = (0usize, 0usize);
    for k in 0..n {
        let bytes = &on.rec.rail_log[on.rec.rail_first[k] as usize..on.rec.rail_first[k + 1] as usize];
        let year = courses::decode_year(bytes).expect("the rail log reads back");
        for (c, p, _) in &year.places {
            assert_eq!(rc.point[*c as usize], *p);
            points += 1;
        }
        for (l, drawn, course) in &year.links {
            let kept = &rc.courses[l];
            let course = course.as_ref().expect("a course with every link told");
            assert!(*drawn && course.pts == kept.pts && course.levels == kept.levels, "link {l} as the log tells it");
            links += 1;
        }
    }
    assert_eq!(links, rc.courses.len(), "every course told once");
    assert_eq!(points, rc.pointed.iter().filter(|&&y| y != 0).count(), "every point told once");
    println!("planet 3 to 1850: {} courses, {found} found, {steep} held steeper than 1 in 100, {} links sought, {} levels carried", rc.courses.len(), rc.sought, rc.states);
}

/// Each corner of a formation `s` (`[x, y, level]`, cells and metres), its
/// samples along a straight piece merged (a turn under 2 milliradians is the
/// rounding of f32): the radius it turns at, metres
/// (half its two pieces over its turn), where both pieces are a quarter
/// square (31 m) or longer.
fn corner_radii(s: &[[f32; 3]]) -> Vec<f32> {
    let mut pts: Vec<(f32, f32)> = Vec::new();
    for p in s {
        let q = (p[0], p[1]);
        if pts.last() == Some(&q) {
            continue;
        }
        if pts.len() >= 2 {
            let (a, b) = (pts[pts.len() - 2], pts[pts.len() - 1]);
            let cross = (b.0 - a.0) * (q.1 - b.1) - (b.1 - a.1) * (q.0 - b.0);
            let dot = (b.0 - a.0) * (q.0 - b.0) + (b.1 - a.1) * (q.1 - b.1);
            if cross.atan2(dot).abs() < 2e-3 {
                pts.pop();
            }
        }
        pts.push(q);
    }
    let short = 0.25 / 16.0;
    pts.windows(3)
        .filter_map(|w| {
            let (ix, iy, ox, oy) = (w[1].0 - w[0].0, w[1].1 - w[0].1, w[2].0 - w[1].0, w[2].1 - w[1].1);
            let (li, lo) = (ix.hypot(iy), ox.hypot(oy));
            let turn = (ix * oy - iy * ox).atan2(ix * ox + iy * oy).abs();
            (li >= short && lo >= short && turn > 2e-3).then(|| 0.5 * (li + lo) * 2000.0 / turn)
        })
        .collect()
}

/// Planet 3 to 1850 as above, with `ways.rail_radius` on as well: every
/// course found turns no tighter than the least radius, read on the
/// formation as graded (`RailBook::made`, unrounded), within a thousandth;
/// and none comes back within 60 m of a sample of its own three or more
/// samples before (the measure of a coil) unless it is a spiral, climbing or
/// falling one way between the two and passing over itself 5 m or more
/// apart (a link sought again in a wider corridor, `rail_course::WIDER`, has
/// room for a ring of the radius), the piece from or to a point
/// that lies within a quarter square (31 m) of its square's middle left out
/// (the search gives it no direction: its turn is the point's). Played under
/// the switches `params` sets by name, and this one.
#[test]
fn with_its_least_radius_no_course_turns_tighter_or_coils_but_in_spirals() {
    assert!(!params::test_island().ways.rail_radius, "off on the tests' island");
    let mut P = params(true);
    P.ways.rail_radius = true;
    let run = sim::run_with(&P, default_content(), false, true).expect("money is conserved");
    let rc = &run.state.rc;
    let r = rail_course::RADIUS_M;
    let short = 0.25 / 16.0;
    let (mut found, mut least, mut spirals) = (0, f32::INFINITY, 0);
    for (&l, course) in &rc.courses {
        if !course.q.found {
            continue;
        }
        found += 1;
        let s = &rc.made[&l];
        for rad in corner_radii(s) {
            least = least.min(rad);
            assert!(rad >= r * (1.0 - 1e-3), "link {l} turns at a radius of {rad} m: {s:?}");
        }
        let d = |p: &[f32; 3], q: &[f32; 3]| (p[0] - q[0]).hypot(p[1] - q[1]);
        let lo = if s.len() > 2 && d(&s[0], &s[1]) < short { 1 } else { 0 };
        let hi = if s.len() > 2 && d(&s[s.len() - 1], &s[s.len() - 2]) < short { s.len() - 1 } else { s.len() };
        for i in lo..hi {
            for j in lo..i.saturating_sub(2) {
                if d(&s[i], &s[j]) * 2000.0 >= 60.0 {
                    continue;
                }
                // a spiral: from the one sample to the other the level climbs, or falls, the
                // same way throughout, and passes over itself with a bridge's room or more
                let dz: Vec<f32> = s[j..=i].windows(2).map(|w| w[1][2] - w[0][2]).collect();
                let one_way = dz.iter().all(|&z| z >= -0.05) || dz.iter().all(|&z| z <= 0.05);
                assert!(one_way && (s[i][2] - s[j][2]).abs() >= 5.0, "link {l} comes back over itself and is no spiral: samples {j} and {i}: {s:?}");
                spirals += 1;
                break;
            }
        }
    }
    assert!(found > 0, "planet 3 lays courses by 1850");
    println!("planet 3 to 1850 with the least radius: {found} courses found, the tightest corner {least:.0} m, {} steps refused, {} sought again wider, {spirals} samples on a spiral", rc.refused, rc.wider);
}

/// Planet 3 to 1850 as above, with `ways.rail_bank_price` on: every course
/// meets its points at their kept levels (above, as without it); no two
/// neighbouring points lie further apart in level than the bank climbs over
/// the straight line between them, unless the link is held past the bank,
/// which the levelling does only on the links between two points kept by
/// earlier lines that the bank cannot join over the points between them; and
/// a link's bill is its search's sum with its ruling price in it (within a
/// thousandth, the sums' order). Played under the switches `params` sets by
/// name, and this one, with the least radius off: the case as this rule
/// landed, before the radius was the game's (16 December 2026). With the
/// radius on, one link's bill parts from its search's sum by 0.12 per cent
/// (link 39058), a fault of the bank's price under the radius, for it to
/// trace before it is switched on (docs/backlog/for-the-bugfix-round.md).
#[test]
fn with_the_banks_price_points_keep_their_levels_and_a_bill_is_its_searchs_sum() {
    assert!(!params::test_island().ways.rail_bank_price, "off on the tests' island");
    assert!(!default_params().ways.rail_bank_price, "born off in the game");
    let mut P = params(true);
    P.ways.rail_bank_price = true;
    P.ways.rail_radius = false;
    let run = sim::run_with(&P, default_content(), false, true).expect("money is conserved");
    let (st, rc) = (&run.state, &run.state.rc);
    let (w, h) = (st.world.W, st.world.H);
    let dm = |k: i32| (k as f32 * 0.25 * 10.0).round() as i16;
    let bank = railways::BANK as f32;
    let (mut found, mut priced, mut kept_apart) = (0, 0, 0);
    for (&l, course) in &rc.courses {
        let (c, m) = ((l / 4) as usize, traffic::other_end(w, h, (l / 4) as usize, (l % 4) as usize).unwrap());
        assert_eq!((course.levels[0], *course.levels.last().unwrap()), (dm(rc.level[c]), dm(rc.level[m])), "link {l} meets its points at their kept levels");
        let (a, b) = (CourseBook::at(rc.point[c]), CourseBook::at(rc.point[m]));
        let dist = (b.0 - a.0).hypot(b.1 - a.1) * 2000.0;
        let apart = (rc.level[c] - rc.level[m]).abs() as f32 * 0.25;
        if course.q.held > bank * 1.001 {
            kept_apart += (apart > bank * dist + 0.25) as usize;
        } else {
            assert!(apart <= bank * dist + 0.25, "link {l}'s points lie {apart} m apart over {dist} m (pointed {} and {}, laid {}, levels {} and {})", rc.pointed[c], rc.pointed[m], course.year, rc.level[c], rc.level[m]);
        }
        let q = &course.q;
        if q.found {
            found += 1;
            priced += (q.ruling > 0.0 || q.rise > 0.0 || q.cover > 0.0) as usize;
            assert!((q.bill - q.ruling - q.sum).abs() <= 1e-3 * q.bill.max(1.0), "link {l}: bill {} less its ruling price {} against the search's sum {}", q.bill, q.ruling, q.sum);
            assert!(q.build <= q.bill * (1.0 + 1e-4), "link {l}'s bill");
        }
    }
    assert!(found > 0, "planet 3 lays courses by 1850");
    println!("planet 3 to 1850 with the bank's price: {found} courses found, {priced} with a price of working, {kept_apart} held past the bank between points kept further apart than it climbs");
}

/// Planet 17 from landfall to 1852, with `ways.rail_round_water` on and off:
/// the economy, the books and the news are the same either way (only the rail
/// log moves), with it no fewer courses are found than without it (a link
/// whose straight line crosses a lake is sought at the steeper grade the land
/// on either side needs, `finder::least_grade`, and not left unfound: one was
/// before 15 December 2026), and with it no course found climbs or falls between its two
/// points more than its grade climbs over the straight line between them and
/// 750 m more (the search's reach is read from the squares' middles, and its
/// first step may end a knight's move and half a square from the point, 364
/// m): the standing water a railway refuses no longer lets its course coil to
/// lose height. Without it such coils are counted and printed: one on this
/// island when the test was written, in 1851, two points 3 km and 77 m apart
/// with a lake across the straight line between them, laid as 7.7 km of line
/// at 1 in 100 coiled in a corridor 500 m wide, whose search took two seconds
/// (docs/rules/rail-course.md, "Round the water"). Played under the game's
/// rules from landfall with six families, the switches the course leans on set
/// by name as `params` sets them.
#[test]
fn round_water_no_course_coils_to_lose_height_and_nothing_else_moves() {
    assert!(!params::test_island().ways.rail_round_water, "off on the tests' island");
    assert!(default_params().ways.rail_round_water, "on in the game since 15 December 2026");
    let runs: Vec<RunResult> = std::thread::scope(|sc| {
        let hs: Vec<_> = [true, false]
            .into_iter()
            .map(|round| {
                sc.spawn(move || {
                    let mut P = params(true);
                    P.seed = 17;
                    landfall::landfall(&mut P);
                    P.end_year = Some(1852);
                    P.ways.rail_round_water = round;
                    sim::run_with(&P, default_content(), false, true).expect("money is conserved")
                })
            })
            .collect();
        hs.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let (on, off) = (&runs[0], &runs[1]);
    assert!(series_csv(on) == series_csv(off), "the months (the economy and the books) moved with the switch");
    assert!(events_json(on) == events_json(off), "the news moved with the switch");
    // the fall between a found course's two points, in metres, beyond what its grade
    // climbs over the straight line between them and 750 m more
    let beyond = |run: &RunResult| -> (usize, usize, f32) {
        let (st, rc) = (&run.state, &run.state.rc);
        let (w, h) = (st.world.W, st.world.H);
        let (mut found, mut coils, mut worst) = (0, 0, 0.0f32);
        for (&l, course) in &rc.courses {
            if !course.q.found {
                continue;
            }
            found += 1;
            let (c, m) = ((l / 4) as usize, traffic::other_end(w, h, (l / 4) as usize, (l % 4) as usize).unwrap());
            let (a, b) = (CourseBook::at(rc.point[c]), CourseBook::at(rc.point[m]));
            let dist = (b.0 - a.0).hypot(b.1 - a.1) * 2000.0;
            let apart = (rc.level[c] - rc.level[m]).abs() as f32 * 0.25;
            let over = apart - course.q.held * (dist + 750.0) - 0.25;
            if over > 0.0 {
                coils += 1;
                worst = worst.max(over);
            }
        }
        (found, coils, worst)
    };
    let ((found, coils, worst), (found_off, coils_off, worst_off)) = (beyond(on), beyond(off));
    assert!(found > 0, "planet 17 lays courses by 1852");
    assert!(coils == 0, "{coils} courses fall further than their grade allows, by up to {worst} m");
    assert!(found >= found_off, "round the water {found} courses found, without it {found_off}");
    println!("planet 17 from landfall to 1852: round the water {found} courses found, none coils; without it {found_off} found, {coils_off} coil, by up to {worst_off:.0} m");
}
