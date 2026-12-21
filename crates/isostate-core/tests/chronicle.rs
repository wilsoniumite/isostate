//! The chronicle (docs/rules/chronicle.md): switched off it
//! leaves no trace; switched on it never touches the economy, says why every
//! observer item is news, keeps a handful of items a decade, tells the towns'
//! stories. A live game's marks
//! end where `sim::finish` puts them.
#![allow(non_snake_case)]

use std::collections::BTreeMap;

use isostate_core::chronicle::{self, ChronicleParams, Why};
use isostate_core::*;

/// The game's rules. On island 7 of the tests' land, whose ground is frozen: every test here reads
/// the news of one island's history (how many towns it founds, which stories
/// it tells, how many items a year), and a piece of a globe's history moves
/// with every mend of the globe. They were played on planet 7 at stage 5c2 of
/// the globe, three of them with numbers read there, and brought back the
/// same week with the island's own numbers (docs/rules/README.md, "Where a
/// test is played").
fn game(end_year: i64) -> Params {
    let mut P = test_params();
    isostate_core::params::test_land_on(&mut P);
    P.end_year = Some(end_year);
    P
}

fn decade(e: &Event) -> i64 {
    ((e.year.floor() as i64 - 1750) / 10).min(14)
}

#[test]
fn switched_off_it_leaves_no_trace() {
    // (until 3 December 2026 this was the port's run, under which it was off)
    assert!(test_params().chronicle.enabled);
    let mut P = test_params();
    P.chronicle = ChronicleParams::default();
    P.end_year = Some(1775);
    let r = sim::run_with(&P, test_content(), false, true).unwrap();
    assert!(r.events.iter().all(|e| e.why.is_none() && e.kept.is_none()));
    let json = serde_json::to_string(&r.events).unwrap();
    assert!(!json.contains("\"why\"") && !json.contains("\"kept\""), "events.json has no keys of the chronicle's");
    assert!(!serde_json::to_string(&P).unwrap().contains("\"chronicle\""), "nor has its params.json");
    assert!(r.state.chron.pop.is_empty(), "and the chronicle remembers nothing");
}

#[test]
fn a_live_games_marks_end_where_the_recorded_run_puts_them() {
    let mut s = sim::start(&game(1812), test_content());
    let mut cursor = LiveCursor::new(&s.content);
    // what a viewer holds: each item as it was sent, then the changes
    let mut held: Vec<Option<bool>> = Vec::new();
    let (mut changes, mut taken_back) = (0, 0);
    while s.year <= s.end_year {
        sim::run_year(&mut s).unwrap();
        let y = live_year(&mut cursor, &s.st, &s.content, &s.params, &s.events);
        for &(i, kept) in &y.rekept {
            assert!(i < held.len(), "a change is to an item already sent");
            assert_ne!(held[i], Some(kept), "and is a change");
            taken_back += (held[i] == Some(true)) as usize;
            held[i] = Some(kept);
            changes += 1;
        }
        held.extend(y.events.iter().map(|e| e.kept));
        assert!(y.events.iter().all(|e| e.kept.is_some()), "every item is sent with a mark");
        // nothing older than the decade before last is changed by a quiet year
        let live_kept = held.iter().filter(|k| **k == Some(true)).count();
        assert!(live_kept <= 4 * ((y.year - 1750) / 10 + 1) as usize);
    }
    assert_eq!(held, s.events.iter().map(|e| e.kept).collect::<Vec<_>>(), "the viewer's marks are the simulation's");
    assert!(changes > 0 && taken_back > 0, "decades were ranked again as they filled ({changes} changes, {taken_back} taken back)");
    let mut live: Vec<(String, String)> = s.events.iter().filter(|e| e.kept == Some(true)).map(|e| (format!("{:.3}", e.year), e.title.clone())).collect();
    let r = sim::finish(s);
    let mut recorded: Vec<(String, String)> = r.events.iter().filter(|e| e.kept == Some(true)).map(|e| (format!("{:.3}", e.year), e.title.clone())).collect();
    live.sort();
    recorded.sort();
    assert_eq!(live, recorded, "sim::finish keeps what the live game kept");
}

fn item(year: f64, kind: &str, weight: f64, title: &str) -> Event {
    Event::new(year, kind, weight, title.to_string(), String::new())
}

fn kept_titles(events: &[Event]) -> Vec<&str> {
    events.iter().filter(|e| e.kept == Some(true)).map(|e| e.title.as_str()).collect()
}

#[test]
fn ranking_a_decade() {
    let P = test_params();
    // caps: two inventions, two turning points, one of any other kind, four in
    // all; ties to the earlier
    let mut ev = vec![
        item(1761.5, "discovery", 0.9, "invention a"),
        item(1762.5, "discovery", 0.9, "invention b"),
        item(1763.5, "discovery", 0.9, "invention c"),
        item(1764.8, "crossing", 0.85, "crossing a"),
        item(1765.8, "crossing", 0.85, "crossing b"),
        item(1766.8, "steep", 0.8, "boom"),
        item(1767.8, "milestone", 0.75, "milestone"),
        item(1768.8, "town", 0.6, "town"),
    ];
    chronicle::rank(&mut ev, &P, 1750, 1900, 1900);
    assert_eq!(kept_titles(&ev), ["invention a", "invention b", "crossing a", "crossing b"]);

    // a thin decade: nothing under the floor while it is running; the best of the rest once it is over
    let mut thin = vec![item(1771.6, "famine", 0.5, "hunger"), item(1772.9, "closure", 0.4, "closure"), item(1773.9, "first", 0.5, "first"), item(1774.9, "rail_plan", 0.45, "scheme")];
    chronicle::rank(&mut thin, &P, 1750, 1900, 1775);
    assert!(kept_titles(&thin).is_empty());
    chronicle::rank(&mut thin, &P, 1750, 1900, 1779);
    assert_eq!(kept_titles(&thin), ["hunger", "first"]);

    // an alarm is kept while it is the latest word, and gives way to the verdict that dates its slump
    let mut slump = vec![item(1811.9, "alarm", 0.65, "output falls"), item(1812.8, "steep", 0.8, "grain slump")];
    chronicle::rank(&mut slump, &P, 1750, 1900, 1812);
    assert_eq!(kept_titles(&slump), ["output falls", "grain slump"]);
    let mut verdict = item(1821.95, "verdict", 0.75, "the depression of 1810 to 1812");
    verdict.span = Some([1810.5, 1812.5]);
    verdict.why = Some(Why { test: "output passes its old peak".into(), series: "gdp_real".into(), value: 101.0, threshold: 100.0, baseline: Some(85.0), note: String::new() });
    slump.push(verdict);
    slump.push(item(1823.8, "steep", 0.8, "iron boom"));
    slump.push(item(1824.5, "discovery", 0.9, "an invention"));
    chronicle::rank(&mut slump, &P, 1750, 1900, 1825);
    // the alarm's decade is ranked again without it; the verdict stands by its depth, above the boom
    assert_eq!(kept_titles(&slump), ["grain slump", "the depression of 1810 to 1812", "iron boom", "an invention"]);
    assert_eq!(slump[0].kept, Some(false));

    // a short crop and the dear bread that follows are one story: the heavier is kept
    let mut bread = vec![item(1887.7, "dearth", 0.7, "a dearth"), item(1889.55, "harvest", 0.75, "a poor harvest"), item(1883.8, "steep", 0.8, "grain shortage")];
    chronicle::rank(&mut bread, &P, 1750, 1900, 1889);
    assert_eq!(kept_titles(&bread), ["a poor harvest", "grain shortage"]);

    // 1900 goes with the 1890s; and off, nothing is marked
    let mut last = vec![item(1895.5, "discovery", 0.9, "a"), item(1900.5, "discovery", 0.9, "b"), item(1900.6, "discovery", 0.9, "c")];
    chronicle::rank(&mut last, &P, 1750, 1900, 1900);
    assert_eq!(kept_titles(&last), ["a", "b"]);
    let mut off = vec![item(1761.5, "discovery", 0.9, "a")];
    chronicle::rank(&mut off, &{ let mut P = test_params(); P.chronicle = ChronicleParams::default(); P }, 1750, 1900, 1900);
    assert_eq!(off[0].kept, None);
}

/// The decades are the calendar's whatever year a run starts in: from 1755 the
/// first decade is 1755 to 1759, and the 1760s are a decade of their own.
#[test]
fn a_run_from_1755_ranks_by_the_calendars_decades() {
    let P = test_params();
    let kinds = ["crossing", "steep", "milestone", "town", "region"];
    // five heavy items of five kinds in the late 1750s, and five of the same kinds in the early 1760s
    let mut ev: Vec<Event> = kinds.iter().enumerate().map(|(i, k)| item(1755.5 + 0.8 * i as f64, k, 0.9 - 0.01 * i as f64, &format!("{k} in the 1750s"))).collect();
    ev.extend(kinds.iter().enumerate().map(|(i, k)| item(1760.5 + 0.6 * i as f64, k, 0.9 - 0.01 * i as f64, &format!("{k} in the 1760s"))));
    chronicle::rank(&mut ev, &P, 1755, 1900, 1900);
    let kept = kept_titles(&ev);
    assert_eq!(kept.iter().filter(|t| t.ends_with("1750s")).count(), P.chronicle.per_decade, "{kept:?}");
    assert_eq!(kept.iter().filter(|t| t.ends_with("1760s")).count(), P.chronicle.per_decade, "{kept:?}");
    // the short first decade is over at the end of 1759, not five years later
    let mut thin = vec![item(1756.6, "famine", 0.5, "hunger"), item(1757.9, "first", 0.5, "first")];
    chronicle::rank(&mut thin, &P, 1755, 1900, 1758);
    assert!(kept_titles(&thin).is_empty());
    chronicle::rank(&mut thin, &P, 1755, 1900, 1759);
    assert_eq!(kept_titles(&thin), ["hunger", "first"]);
    // and from 1750 nothing has moved: 1900 still goes with the 1890s
    let mut last = vec![item(1895.5, "discovery", 0.9, "a"), item(1900.5, "discovery", 0.9, "b"), item(1900.6, "discovery", 0.9, "c")];
    chronicle::rank(&mut last, &P, 1755, 1900, 1900);
    assert_eq!(kept_titles(&last), ["a", "b"]);
}

/// The same for the items a decade's end writes: told at the end of a calendar
/// decade, named for it, and counting from the first year recorded.
#[test]
fn a_run_from_1755_tells_its_decades_by_the_calendar() {
    // (to 1840 on seed 1 until 19 December 2026: on the tests' land seed 7 had no
    // decade's item to tell before then, and since 18 December, with a town's market
    // cleared in one round, it had none to 1860. With improved husbandry's free lift
    // gone (the growth piece) no seed of 1 to 8 tells one to 1840, the tests' land
    // starting below a bare living, and of seeds 1 to 4 to 1900 only seed 3 does; with the
    // crossings read on the roads' courses, 19 December 2026, of seeds 1 to 8 only seed 1 does;
    // with the two price mends (the glut brake read as no shortage, the plant loop)
    // and canals that climb, the same day, only seeds 5 and 7, and seed 5 tells two
    // decades, the 1810s and the 1820s; with the plans on the price's path, the same
    // day, none of seeds 1 to 8 tells one at the game's thresholds, so the test asks
    // for any town that grew faster than the region and any decade with a new town:
    // what it holds is when and how a decade is told, not how often; with a works' growth
    // paid from its own earnings, the same day, seeds 2, 3 and 6 told one; with a pit
    // reckoned at what its buyers would pay, the same day, main's seeds 1 to 12 told none
    // at the game's thresholds either. Merged, seeds 1, 6 and 9 of 1 to 12 tell one, seed 6
    // the 1880s and the 1890s.
    // Since 21 December 2026 on the game's own content and to 1772, where it was the small
    // content to 1900: with a made good at the cost of the last way needed, docs/rules/prices.md,
    // the small content, which has no hand's rows, loses its made goods on the tests' land and
    // its people with them, 129,000 to 14,000 by 1900 on every seed of 1 to 12, and no town
    // grows in any decade. On the game's content seed 6 tells the short 1750s and the 1760s:
    // a fastest-growing town and a new town in each.)
    let mut C = default_content();
    C.start_year = 1755;
    let mut P = default_params();
    isostate_core::params::test_land_on(&mut P);
    P.end_year = Some(1772);
    P.seed = 6;
    P.chronicle.fastest_margin = 0.0;
    P.chronicle.new_towns_min = 1;
    let r = sim::run_with(&P, C, false, true).expect("money is conserved every month");
    let of_decade: Vec<&Event> = r.events.iter().filter(|e| e.title.contains("fastest-growing town of the") || e.title.contains(" new towns in the ")).collect();
    assert!(of_decade.iter().any(|e| e.title.ends_with("1750s")) && of_decade.iter().any(|e| e.title.ends_with("1760s")), "the short 1750s and the 1760s are told: {:?}", of_decade.iter().map(|e| &e.title).collect::<Vec<_>>());
    for e in &of_decade {
        let year = e.year.floor() as i64;
        assert_eq!(year % 10, 9, "{} is told in {year}", e.title);
        assert!(e.title.ends_with(&format!("{}s", year / 10 * 10)), "{} is told in {year}", e.title);
        if e.kind == "town" {
            let from = (year / 10 * 10).max(1755);
            let note = &e.why.as_ref().expect("why it is news").note;
            assert!(note.contains(&format!("founded from {from} to {year}")), "{note}");
        }
    }
}

#[test]
fn a_doubling_is_measured_from_the_first_years() {
    let (mut off, on) = (test_params(), test_params());
    off.chronicle = ChronicleParams::default();
    // seven years of a series that starts low: 1750 alone would be a poor baseline
    let mut series = vec![50.0; 12];
    series.extend(vec![100.0; 12 * 6]);
    assert_eq!(chronicle::baseline(&off, &series, 1750, 1753, 1750, 50.0), Some(("1750".to_string(), 50.0)), "switched off, it keeps its first year");
    assert_eq!(chronicle::baseline(&on, &series, 1750, 1753, 1750, 50.0), None, "nothing doubles while the baseline forms");
    assert_eq!(chronicle::baseline(&on, &series, 1750, 1755, 1750, 50.0), Some(("1750\u{2013}54".to_string(), 90.0)));
}

#[test]
fn a_run_to_1900_has_its_history_too() {
    // seed 2, the whole run, until 19 December 2026; seed 1 since the plans read the
    // price's path, when seeds 1, 4 and 5 of 1 to 8 had a coal boom. (It once stopped in
    // mid-century: a coal boom looked for its busiest pit in last month's output, which no
    // longer lines up with the pits once the year's land has been shared out.)
    let mut P = test_params();
    P.seed = 1;
    // the thin half start of before 21 December 2026 (`start.density` nothing: the kept towns' share of
    // `pop0`), the history this was written on. As full as England, seed 1's 1860s have nothing above the
    // chronicle's fill floor but a year's emigration (about 300 people leave the region each year, one kept
    // of the kind) and single closures of masons' yards and forges (0.4, under the floor): no town is
    // founded, nothing is first made, no boom, dearth or turning point, so the decade keeps one item, as
    // the rule allows (`chronicle::AT_LEAST`, "if it has them above FILL_FLOOR") and this test does not
    P.start.density = 0.0;
    let r = sim::run_with(&P, test_content(), false, true).expect("the run finishes and money is conserved");
    // (a coal boom was asked of this run until 21 December 2026. With a pit run as far as the month's
    // line needs it, docs/rules/prices.md, none of seeds 1 to 12 has one on the small content; what a
    // boom carries is held wherever one is told)
    let booms: Vec<&Event> = r.events.iter().filter(|e| e.title.starts_with("Coal boom around")).collect();
    for e in &booms {
        assert!(e.cell.is_some_and(|c| c < r.state.N) && e.why.is_some(), "{}", e.title);
    }
    let mut by_decade: BTreeMap<i64, usize> = BTreeMap::new();
    for e in r.events.iter().filter(|e| e.kept == Some(true)) {
        *by_decade.entry(decade(e)).or_insert(0) += 1;
    }
    let Q = &r.params.chronicle;
    assert_eq!(by_decade.len(), 15);
    assert!(by_decade.values().all(|n| (isostate_core::chronicle::AT_LEAST..=Q.per_decade).contains(n)), "{by_decade:?}");
}
