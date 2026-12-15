//! Husbandry bought where it pays (step 4, stage 6; docs/rules/machines.md,
//! "Husbandry bought where it pays"; docs/designs/husbandry.md): born asleep
//! behind `machines.husbandry_bought`.
//!
//! Off, the game is main's: the switch is left out of params.json, nothing is
//! laid, and the golden hashes (tests/golden_game.rs) hold. On, the free lift
//! of `econ::sector_tfp` is not read, and husbandry is an improvement of the
//! ground bought on the share of farms where it pays, from its line in the
//! content. The line as built in has no lift yet (its sources are still to
//! read), so the switch is refused for a game; the cases below that play it
//! on lay a line of their own, `TEST_LINE`, whose numbers are this file's and
//! no history's.
#![allow(non_snake_case)]

use isostate_core::machines;
use isostate_core::mat::Mat;
use isostate_core::sim::{self, Sim};
use isostate_core::*;

/// A line in the form of data/content.toml's, for these tests only: today's
/// free lift on the farm, and two goods bought, so that a line of several
/// goods is played. Not history: the game's line is read from sources.
const TEST_LINE: &str = r#"
[[improvement]]
name = "husbandry"
known_by = "improved_husbandry"
lift = { farm = 0.6 }
buys = { grain = 0.02, clay = 0.01 }
"#;

fn sector(C: &Content, name: &str) -> usize {
    C.sector_name.iter().position(|n| n == name).unwrap_or_else(|| panic!("no sector {name}"))
}

/// January 1750 under the game's rules (island 3, six families), and its first
/// active town.
fn at_start() -> (Sim, usize) {
    let mut P = default_params();
    P.seed = 3;
    P.n_families = 6;
    P.end_year = Some(1760);
    let s = sim::start(&P, default_content());
    let town = (0..s.st.T_max).find(|&t| s.st.town_active[t]).expect("a town");
    (s, town)
}

/// The same game with the switch thrown by hand and `TEST_LINE` laid in the
/// place of the content's own husbandry line: what a game would be once the
/// line is read. The land's other lines (its machines, nitrogen, breeding)
/// stay as the content has them.
fn bought(mut s: Sim) -> Sim {
    s.params.machines.husbandry_bought = true;
    let line = machines::improvements_from(&s.content, TEST_LINE).expect("the test line reads");
    s.content.improvements.retain(|i| i.kind != "husbandry");
    s.content.improvements.extend(line);
    s
}

#[test]
fn off_the_switch_is_not_written_and_nothing_is_laid() {
    let P = default_params();
    assert!(P.machines.enabled && !P.machines.husbandry_bought);
    let json = serde_json::to_string(&P).unwrap();
    assert!(!json.contains("husbandry_bought"), "params.json names the sleeping switch");
    assert_eq!(serde_json::to_string(&Params::from_json_str(&json).unwrap()).unwrap(), json);
    let C = tree::content(&P, default_content()).unwrap();
    // the line built in reads, and names the idea it is known by; it is on
    // the content with the land's other lines, and no use reads it while off
    let built = machines::improvements_from(&C, content::DEFAULT_CONTENT_TOML).unwrap();
    let line = built.iter().find(|i| i.kind == "husbandry").expect("husbandry's line");
    assert_eq!(C.tech_name[line.known_by].as_str(), "improved_husbandry");
    assert!(C.improvements.iter().any(|i| i.kind == "husbandry"));
    let (mut s, town) = at_start();
    let t_husb = s.st.t_husb;
    s.st.know[(town, t_husb)] = 1.0;
    let mut on = bought(s.clone());
    on.params.machines.husbandry_bought = false;
    for sec in 0..C.NS {
        assert!(machines::uses(&on.st, &on.content, &on.params, sec, town, &on.st.price).iter().all(|u| u.kind != "husbandry"), "husbandry is read while the switch is off");
    }
    s.st.know[(town, t_husb)] = 0.0;
}

#[test]
fn the_switch_is_refused_with_the_machines_off() {
    let mut P = default_params();
    P.machines.enabled = false;
    P.machines.husbandry_bought = true;
    let e = P.check().unwrap_err();
    assert!(e.contains("machines.enabled"), "{e}");
    let e = tree::content(&P, default_content()).unwrap_err();
    assert!(e.contains("machines.enabled"), "{e}");
    let e = default_params().with_json_overrides(r#"{"machines": {"enabled": false, "husbandry_bought": true}}"#).unwrap_err();
    assert!(e.contains("machines.enabled"), "{e}");
}

/// The line built in has no lift until its sources are read
/// (docs/designs/husbandry.md, "What is still to read"), and no stand-in is
/// put in its place: the switch is refused. When the lift is read and written
/// on the line, this case turns round: the switch is then taken.
#[test]
fn the_switch_is_refused_while_the_line_has_no_lift() {
    let e = default_params().with_json_overrides(r#"{"machines": {"husbandry_bought": true}}"#).unwrap_err();
    assert!(e.contains("no lift read from a source"), "{e}");
    let mut P = default_params();
    P.machines.husbandry_bought = true;
    assert!(tree::content(&P, default_content()).unwrap_err().contains("no lift read from a source"));
}

/// On, `husbandry_boost` is not read: 0 and 5 give the same lift on the farm and
/// the pasture, month by month, and two years of the island come out the same.
/// Off, they do not.
#[test]
fn on_the_free_lift_is_not_read() {
    let (s, town) = at_start();
    let C = s.content.clone();
    let (farm, pasture) = (sector(&C, "farm"), sector(&C, "pasture"));
    let with_boost = |s: &Sim, b: f64, on: bool| -> Sim {
        let mut s = if on { bought(s.clone()) } else { s.clone() };
        s.params.husbandry_boost = b;
        // every town knows husbandry, so that its lift is in play
        let t_husb = s.st.t_husb;
        for t in 0..s.st.T_max {
            s.st.know[(t, t_husb)] = 1.0;
        }
        s
    };
    for on in [false, true] {
        let (a, b) = (with_boost(&s, 0.0, on), with_boost(&s, 5.0, on));
        for sec in [farm, pasture] {
            let ta = econ::sector_tfp(&a.st, &a.content, &a.params, sec, town, &a.st.price, &a.st.fill);
            let tb = econ::sector_tfp(&b.st, &b.content, &b.params, sec, town, &b.st.price, &b.st.fill);
            assert_eq!(ta == tb, on, "{}: switch {on}: {ta:?} and {tb:?}", C.sector_name[sec]);
        }
    }
    let (mut a, mut b) = (with_boost(&s, 0.0, true), with_boost(&s, 5.0, true));
    for _ in 0..2 {
        sim::run_year(&mut a).expect("money conserved");
        sim::run_year(&mut b).expect("money conserved");
    }
    assert_eq!(a.st.price, b.st.price);
    assert_eq!(a.st.wage, b.st.wage);
    assert_eq!(a.st.machine_stock, b.st.machine_stock);
    // and husbandry stands on the farms of the towns that took it up
    let column = machines::column_named(&a.content, farm, "husbandry").expect("husbandry's column");
    assert_eq!(column, 3);
    assert!((0..a.st.T_max).any(|t| a.st.town_active[t] && a.st.machine_stock[(t, farm * machines::SLOTS + column)] > 0.0));
}

/// On, no farm keeps husbandry where its gain is below its cost; every farm that
/// knows it keeps it where its gain is `1 + adopt_span` times its cost; in
/// between, a share in proportion. A town that does not know it keeps none.
/// Its cost is the sum of every good on its line, and what it buys is each of
/// them for the improved farms' own output.
#[test]
fn farms_keep_husbandry_only_where_it_pays() {
    let (s, town) = at_start();
    let mut s = bought(s);
    let (C, P) = (s.content.clone(), s.params.clone());
    let farm = sector(&C, "farm");
    let (grain, clay) = (C.gi("grain"), C.gi("clay"));
    let span = P.machines.adopt_span;
    s.st.machine_stock = Mat::default(); // no month counted yet: what stands is what is kept up
    let t_husb = s.st.t_husb;
    let husbandry = |s: &Sim, price: &Mat| machines::uses(&s.st, &C, &P, farm, town, price).into_iter().find(|u| u.kind == "husbandry");
    // not known here: no use, nothing kept, nothing bought
    s.st.know[(town, t_husb)] = 0.0;
    assert!(husbandry(&s, &s.st.price).is_none());
    s.st.know[(town, t_husb)] = 1.0;
    // a unit of grain's gain is grain's price times 0.6 / 1.6; its cost is
    // 0.02 grain and 0.01 clay; set clay's price so that gain over cost is r
    let with_ratio = |r: f64| -> Mat {
        let mut price = s.st.price.clone();
        let p = price[(town, grain)];
        let gain = p * 0.6 / 1.6;
        price[(town, clay)] = (gain / r - 0.02 * p) / 0.01;
        price
    };
    for (r, kept) in [(0.5, 0.0), (1.0, 0.0), (1.0 + span / 2.0, 0.5), (1.0 + span, 1.0), (2.0 * (1.0 + span), 1.0)] {
        let price = with_ratio(r);
        let u = husbandry(&s, &price).expect("husbandry is known");
        assert!((u.gain / u.cost - r).abs() < 1e-9, "gain over cost {} for {r}", u.gain / u.cost);
        assert!((u.kept() - kept).abs() < 1e-9, "at {r} times its cost {} of the farms keep it", u.kept());
        // what is bought: each good of the line for the improved farms' own output
        let more = machines::bought_more(&s.st, &C, &P, farm, town, &price);
        let of = |g: usize| more.iter().find(|m| m.0 == g).map_or(0.0, |m| m.1);
        let own = (1.0 + 0.6) / (1.0 + 0.6 * kept);
        assert!((of(grain) - 0.02 * kept * own).abs() < 1e-12, "grain {} at {r}", of(grain));
        assert!((of(clay) - 0.01 * kept * own).abs() < 1e-12, "clay {} at {r}", of(clay));
        // and the farms' output is lifted by what is kept, no more
        let lift = econ::sector_tfp(&s.st, &C, &P, farm, town, &price, &s.st.fill).0 / s.st.tools_mult[town];
        let machinery = machines::uses(&s.st, &C, &P, farm, town, &price).iter().filter(|u| !u.improves).map(|u| u.boost * u.kept()).sum::<f64>();
        assert!((lift - (1.0 + machinery) * (1.0 + 0.6 * kept)).abs() < 1e-9, "lift {lift} at {r}");
    }
    // the pasture: the test line lifts the farm alone, so the pasture has no husbandry
    assert!(machines::uses(&s.st, &C, &P, sector(&C, "pasture"), town, &s.st.price).iter().all(|u| u.kind != "husbandry"));
}

/// A month on, husbandry stands as far as the least supplied of its goods
/// allows.
#[test]
fn husbandry_stands_as_far_as_its_scarcest_good() {
    let (s, town) = at_start();
    let mut s = bought(s);
    let (C, P) = (s.content.clone(), s.params.clone());
    let farm = sector(&C, "farm");
    let t_husb = s.st.t_husb;
    for t in 0..s.st.T_max {
        s.st.know[(t, t_husb)] = 1.0;
    }
    let column = farm * machines::SLOTS + machines::column_named(&C, farm, "husbandry").unwrap();
    s.st.pexp = s.st.price.clone();
    s.st.fill[(town, C.gi("grain"))] = 1.0;
    s.st.fill[(town, C.gi("clay"))] = 0.25;
    s.st.machine_stock = Mat::default(); // the first month: what stands is the target
    machines::end_month(&mut s.st, &C, &P);
    let kept = machines::uses(&s.st, &C, &P, farm, town, &s.st.pexp).into_iter().find(|u| u.kind == "husbandry").map_or(0.0, |u| u.kept());
    assert!(kept > 0.0, "the test needs a town that keeps some");
    assert!((s.st.machine_stock[(town, column)] - 0.25 * kept).abs() < 1e-12, "{} against {}", s.st.machine_stock[(town, column)], 0.25 * kept);
}
