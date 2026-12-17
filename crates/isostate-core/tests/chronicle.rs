//! The chronicle (docs/rules/chronicle.md): switched off it
//! leaves no trace; switched on it never touches the economy, says why every
//! observer item is news, keeps a handful of items a decade, tells the towns'
//! stories, and ends the flood of the player's own works. A live game's marks
//! end where `sim::finish` puts them.
#![allow(non_snake_case)]

use std::collections::BTreeMap;
use std::sync::OnceLock;

use isostate_core::chronicle::{self, ChronicleParams, Why};
use isostate_core::*;

fn bits(v: &[f64]) -> Vec<u64> {
    v.iter().map(|x| x.to_bits()).collect()
}

/// The game's rules, played with owners off (docs/rules/owners.md): under it
/// island 7 tells only four stories of its first and second towns, where
/// `towns_and_districts_have_stories` asks for five, so the island these tests
/// were set to is the one without it.
///
/// On the island maker's island 7, whose land is frozen: every test here reads
/// the news of one island's history (how many towns it founds, which stories
/// it tells, how many items a year), and a piece of a globe's history moves
/// with every mend of the globe. They were played on planet 7 at stage 5c2 of
/// the globe, three of them with numbers read there, and brought back the
/// same week with the island's own numbers (docs/rules/README.md, "Where a
/// test is played").
fn game(n_families: usize, end_year: i64) -> Params {
    let mut P = test_params();
    isostate_core::params::test_island_land(&mut P);
    P.n_families = n_families;
    P.end_year = Some(end_year);
    P.owners.enabled = false;
    P
}

/// Seed 7 with six families under the game's rules, the whole century and a
/// half: the game the viewer opens with. Run once for the tests that read it.
fn whole_game() -> &'static RunResult {
    static RUN: OnceLock<RunResult> = OnceLock::new();
    RUN.get_or_init(|| sim::run_with(&game(6, 1900), test_content(), false, true).expect("money is conserved every month"))
}

/// The same game with the chronicle switched off: the same economy to the last
/// bit, with the news as the port and the other mechanisms file it.
fn whole_game_untold() -> &'static RunResult {
    static RUN: OnceLock<RunResult> = OnceLock::new();
    RUN.get_or_init(|| {
        let mut P = game(6, 1900);
        P.chronicle = ChronicleParams::default();
        sim::run_with(&P, test_content(), false, true).expect("money is conserved every month")
    })
}

fn decade(e: &Event) -> i64 {
    ((e.year.floor() as i64 - 1750) / 10).min(14)
}

fn class(e: &Event) -> String {
    match e.kind.as_str() {
        "railway" | "rail_plan" => "railway".to_string(),
        "harvest" | "dearth" => "harvest".to_string(),
        "family" if e.family == Some(0) => "own".to_string(),
        kind => kind.to_string(),
    }
}

#[test]
fn switched_off_it_leaves_no_trace() {
    // (until 3 December 2026 this was the port's run, under which it was off)
    assert!(test_params().chronicle.enabled);
    let mut P = test_params();
    P.chronicle = ChronicleParams::default();
    P.n_families = 6;
    P.end_year = Some(1775);
    let r = sim::run_with(&P, test_content(), false, true).unwrap();
    assert!(r.events.iter().all(|e| e.why.is_none() && e.kept.is_none()));
    let json = serde_json::to_string(&r.events).unwrap();
    assert!(!json.contains("\"why\"") && !json.contains("\"kept\""), "events.json has no keys of the chronicle's");
    assert!(!serde_json::to_string(&P).unwrap().contains("\"chronicle\""), "nor has its params.json");
    assert!(r.state.chron.pop.is_empty() && r.state.chron.kinds.is_empty(), "and the chronicle remembers nothing");
    // (the family's own items: 0.6 under the port's rules until 3 December 2026; under the game's
    // the other rules weigh some lower, which this test no longer pins)
    assert!(r.events.iter().filter(|e| e.family == Some(0) && e.kind == "family").all(|e| e.weight > 0.0), "the player's own news has a weight");
}

#[test]
fn a_works_ordered_by_hand_is_told_as_it_was() {
    let mut s = sim::start(&game(3, 1770), test_content());
    let C = s.content.clone();
    let d = pending(&s.st, 0);
    let textiles = d[0].options.iter().position(|o| o.choice == Choice::Trade { group: Group::Textiles }).unwrap();
    decide(&mut s.st, &C, &s.params, 0, d[0].id, textiles, &mut s.events).unwrap();
    sim::run_year(&mut s).unwrap();
    // cash from nowhere, so the order cannot fail for want of it (the money check is off from here)
    s.check_money = false;
    s.st.families[0].cash += 1e6;
    let seat = s.st.families[0].seat;
    let (cell, method) = (0..s.st.N)
        .filter(|&c| s.st.catch[c] == seat as i64)
        .find_map(|c| site_options(&s.st, &C, &s.params, 0, c).ok()?.into_iter().find(|o| o.group == Some(Group::Textiles) && o.allowed.is_ok()).map(|o| (c, o.method)))
        .expect("a textile works can be built at the seat");
    let before = s.events.len();
    let fid = found_works(&mut s.st, &C, &s.params, 0, method, cell, s.year, &mut s.events).unwrap();
    assert_eq!(s.events.len(), before + 1);
    let e = s.events.last().unwrap().clone();
    assert!(e.family == Some(0) && e.firm == Some(fid) && e.weight == 0.6 && e.title.contains(" opens a"), "{e:?}");
    // a second one the same year is told as well: by hand, every works is news
    let cell2 = (0..s.st.N)
        .filter(|&c| s.st.catch[c] == seat as i64 && c != cell)
        .find(|&c| site_options(&s.st, &C, &s.params, 0, c).is_ok_and(|o| o.iter().any(|o| o.method == method && o.allowed.is_ok())))
        .unwrap();
    found_works(&mut s.st, &C, &s.params, 0, method, cell2, s.year, &mut s.events).unwrap();
    assert_eq!(s.events.len(), before + 2);
    assert!(s.st.chron.branch_opened.is_empty(), "and neither waits for the branches' summary");
    sim::run_year(&mut s).unwrap();
    assert!(s.events[before].kept.is_some(), "the year's ranking marks it");
}

#[test]
fn a_live_games_marks_end_where_the_recorded_run_puts_them() {
    let mut s = sim::start(&game(6, 1812), test_content());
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
    // the player's own great moment has a place, whatever else happened
    let mut own = item(1769.95, "family", 0.7, "the family takes up iron");
    own.family = Some(0);
    let mut rival = item(1763.95, "family", 0.7, "a rival's moment");
    rival.family = Some(2);
    ev.push(own);
    ev.push(rival);
    chronicle::rank(&mut ev, &P, 1750, 1900, 1900);
    assert_eq!(kept_titles(&ev), ["invention a", "invention b", "crossing a", "the family takes up iron"]);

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

/// The player's place in the feed is kept for the family's own items at
/// `floor` or above, and its great moments weigh `own_great`. So `floor` has
/// to stay under `own_great`: above it the place is empty, and a full decade
/// keeps none of the family's news (docs/designs/rules-pass.md, section 4.5,
/// where both numbers are kept as settings on that condition). No run is
/// played; the rules of the chronicle alone.
#[test]
fn the_floor_stays_under_the_players_great_moments() {
    for P in [test_params(), test_params()] {
        let Q = &P.chronicle;
        assert!(Q.floor < Q.own_great, "chronicle.floor {} is not under own_great {}: the player's place in the feed would be empty", Q.floor, Q.own_great);
    }
    // what it guards: a full decade, and the family's great moment at own_great
    let P = test_params();
    let full = || {
        let mut ev = vec![
            item(1761.5, "discovery", 0.9, "invention a"),
            item(1762.5, "discovery", 0.9, "invention b"),
            item(1764.8, "crossing", 0.85, "crossing a"),
            item(1765.8, "crossing", 0.85, "crossing b"),
        ];
        let mut own = item(1769.95, "family", P.chronicle.own_great, "the family takes up iron");
        own.family = Some(0);
        ev.push(own);
        ev
    };
    let mut ev = full();
    chronicle::rank(&mut ev, &P, 1750, 1900, 1900);
    assert!(kept_titles(&ev).contains(&"the family takes up iron"), "{:?}", kept_titles(&ev));
    let mut above = P.clone();
    above.chronicle.floor = P.chronicle.own_great + 0.05;
    let mut ev = full();
    chronicle::rank(&mut ev, &above, 1750, 1900, 1900);
    assert!(!kept_titles(&ev).contains(&"the family takes up iron"), "with the floor above own_great the place is lost: {:?}", kept_titles(&ev));
}

/// The succession is told from the facts the families hand over, not read back
/// out of the burial's sentence: a burial worded any way at all still gives
/// way to the succession, which says whom the new head follows.
#[test]
fn a_succession_holds_to_the_facts_not_to_the_burials_wording() {
    let P = test_params();
    let own = |title: &str, text: &str| -> Option<Event> {
        let mut e = item(1801.95, "family", P.chronicle.own_great, title);
        e.text = text.to_string();
        e.family = Some(0);
        Some(e)
    };
    let year = |place: &str| -> Vec<Option<Event>> {
        vec![
            own("Anne Ashby is born to the Ashby family", "A child at Fenmere."),
            own("Henry Ashby passes away aged 71", &format!("Laid to rest in {place}, as he wished.")),
            own("Mary Ashby heads the family", "The Ashbys are led from Fenmere."),
        ]
    };
    let burial = |place: &str, at_seat: bool| chronicle::Burial { item: 1, who: "Henry Ashby".into(), age: 71, place: place.into(), at_seat };
    // buried at the seat
    let mut items = year("Fenmere");
    chronicle::succession(&P, 0, &mut items, "Mary", Some(&burial("Fenmere", true)));
    assert_eq!(items[2].as_ref().unwrap().text, "Mary follows Henry Ashby, who died at 71 and is buried at Fenmere, the family's seat.");
    assert_eq!(items[1].as_ref().unwrap().weight, P.chronicle.own_small, "the burial is everyday news");
    assert_eq!(items[0].as_ref().unwrap().weight, P.chronicle.own_great, "nothing else is touched");
    // buried elsewhere: the new head's own sentence follows
    let mut items = year("Kirkby");
    chronicle::succession(&P, 0, &mut items, "Mary", Some(&burial("Kirkby", false)));
    assert_eq!(items[2].as_ref().unwrap().text, "Mary follows Henry Ashby, who died at 71 and is buried at Kirkby. The Ashbys are led from Fenmere.");
    // a rival's, the chronicle off, or nobody buried: as filed
    for (P, family, b) in [(test_params(), 2, Some(burial("Fenmere", true))), ({ let mut P = test_params(); P.chronicle = ChronicleParams::default(); P }, 0, Some(burial("Fenmere", true))), (test_params(), 0, None)] {
        let mut items = year("Fenmere");
        chronicle::succession(&P, family, &mut items, "Mary", b.as_ref());
        assert_eq!(items[2].as_ref().unwrap().text, "The Ashbys are led from Fenmere.");
        assert_eq!(items[1].as_ref().unwrap().weight, test_params().chronicle.own_great);
    }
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
    let mut C = test_content();
    C.start_year = 1755;
    // (to 1800: with the hands rationed, docs/rules/hands.md, seed 7 has no
    // decade's item to tell before the 1790s; with the works' two mends,
    // docs/rules/works.md, parts G and H, it has none to 1800 either, so the
    // case is played with them off)
    let mut P = game(0, 1800);
    P.works.spread_first = false;
    P.works.keep_order = false;
    let r = sim::run_with(&P, C, false, true).expect("money is conserved every month");
    let of_decade: Vec<&Event> = r.events.iter().filter(|e| e.title.contains("fastest-growing town of the") || e.title.contains(" new towns in the ")).collect();
    assert!(!of_decade.is_empty(), "no decade's end was told in 1755 to 1800");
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
fn a_first_of_its_kind_is_the_first_ever() {
    let (mut off, on) = (test_params(), test_params());
    off.chronicle = ChronicleParams::default();
    let mut st = State::default();
    assert!(chronicle::first_of_kind(&st, &on, 2, 5), "nothing held yet");
    // the family held a works of method 5 once, and has sold it
    st.chron.kinds.insert((2, 5));
    assert!(!chronicle::first_of_kind(&st, &on, 2, 5), "the chronicle remembers");
    assert!(chronicle::first_of_kind(&st, &on, 2, 6) && chronicle::first_of_kind(&st, &on, 3, 5));
    assert!(chronicle::first_of_kind(&st, &off, 2, 5), "switched off, it asks only what is owned today");
    // the works the families start with are remembered from the first day
    let s = sim::start(&game(6, 1751), test_content());
    let held = (0..s.st.F_count).filter(|&f| s.st.f_owner[f] >= 0).count();
    assert!(held > 0 && !s.st.chron.kinds.is_empty());
    for f in (0..s.st.F_count).filter(|&f| s.st.f_owner[f] >= 0) {
        assert!(s.st.chron.kinds.contains(&(s.st.f_owner[f] as usize, s.st.f_method[f])));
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
fn a_run_without_families_has_its_history_too() {
    // seed 2 with nobody playing, the whole run. (It once stopped in mid-century:
    // a coal boom looked for its busiest pit in last month's output, which no
    // longer lines up with the pits once the year's land has been shared out.)
    let mut P = test_params();
    P.seed = 2;
    let r = sim::run_with(&P, test_content(), false, true).expect("the run finishes and money is conserved");
    assert!(r.state.chron.kinds.is_empty() && r.events.iter().all(|e| e.kind != "family"), "no families, none of their news");
    let booms: Vec<&Event> = r.events.iter().filter(|e| e.title.starts_with("Coal boom around")).collect();
    assert!(!booms.is_empty(), "seed 2 has a coal boom");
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

/// A decade of new towns is one item, filed for exactly the decades of the
/// eighteenth century that have the towns for one, with each town's year, and
/// kept unless the decade is full of heavier things (the player's place aside).
/// Gives the number of digests there are.
fn digests_of_new_towns(r: &RunResult) -> usize {
    let digests: Vec<&Event> = r.events.iter().filter(|e| e.kind == "town" && e.title.contains("new towns in the 17")).collect();
    let min = r.params.chronicle.new_towns_min.max(1);
    let founded_in = |d: i64| (0..r.state.T_max).filter(|&t| r.state.town_active[t] && (1750 + 10 * d..1760 + 10 * d).contains(&r.state.town_founded[t])).count();
    let due: std::collections::BTreeSet<i64> = (0..5).filter(|&d| founded_in(d) >= min).collect();
    assert_eq!(digests.iter().map(|e| decade(e)).collect::<std::collections::BTreeSet<i64>>(), due, "a digest for each decade of new towns, and no other");
    let mut decades = std::collections::BTreeSet::new();
    for digest in &digests {
        assert!(decades.insert(decade(digest)), "one digest a decade: {}", digest.title);
        let years = format!("({}", 175 + decade(digest));
        assert!(digest.text.contains(&years) && digest.why.is_some(), "{}: {}", digest.title, digest.text);
        let kept: Vec<&Event> = r.events.iter().filter(|e| e.kept == Some(true) && decade(e) == decade(digest)).collect();
        // the player's place: the heaviest of the family's own items that were kept, the earlier of equals
        let own = kept.iter().enumerate().filter(|(_, e)| class(e) == "own").fold(None, |best: Option<usize>, (k, e)| match best {
            Some(b) if kept[b].weight >= e.weight => Some(b),
            _ => Some(k),
        });
        let outweighed = kept.len() == r.params.chronicle.per_decade && kept.iter().enumerate().all(|(k, e)| Some(k) == own || e.weight > digest.weight);
        assert!(digest.kept == Some(true) || outweighed, "{} is kept, or the decade's {} are all heavier, the player's place aside", digest.title, kept.len());
    }
    digests.len()
}
