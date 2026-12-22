//! The month's line (docs/designs/supply.md, piece 3; docs/rules/prices.md),
//! played as one sweep: what a month promises. Every load a town took cost it
//! no more than its price, and every way with some left costs no less than the
//! price of any town it reaches, at the month's own costs; the money balances
//! every month; and a game saved and opened plays on as the same game.
//!
//! Until 21 December 2026 the line was searched for, pass after pass, and its
//! test was that the answer put back in gave itself again within a
//! ten-thousandth. The sweep gives that up on purpose: it reckons every way's
//! cost from the prices the last month left and finds each good once, so the
//! line found again from its own prices is next month's line, not the same.
#![allow(non_snake_case)]

use isostate_core::*;

/// Play `years` with the line checked every month, and give back the worst
/// month of each measure and the months played.
fn checked(P: &params::Params, C: content::Content, years: i64) -> (isostate_core::line::Held, usize, i64) {
    isostate_core::line::set_check(true);
    let mut s = sim::start(P, C);
    let end = s.year + years;
    let mut worst = isostate_core::line::Held::default();
    let mut months = 0;
    while s.year < end {
        for month in 0..12 {
            sim::run_month(&mut s, month).expect("money is conserved every month");
            let h = s.st.line.held.expect("the line was checked");
            worst.used = worst.used.max(h.used);
            worst.idle = worst.idle.max(h.idle);
            worst.prices += h.prices;
            months += 1;
        }
        sim::end_year(&mut s);
    }
    isostate_core::line::set_check(false);
    (worst, months, s.year)
}

#[test]
fn a_month_holds_at_its_own_costs() {
    let mut P = test_params();
    P.end_year = Some(1760);
    let (h, months, year) = checked(&P, tree::test_content(), 6);
    assert!(months >= 60 && year > 1755, "{months} months to {year}");
    assert!(h.prices > 0, "the line set prices");
    assert!(h.used <= 1e-9, "a town took a load dearer than its price, by {} of it", h.used);
    assert!(h.idle <= 1e-9, "a way with some left cost less than a town's price, by {} of it", h.idle);
}

/// The game's own content, the hand's ways laid, for a few years.
#[test]
fn a_month_holds_with_the_hands() {
    let mut P = default_params();
    P.end_year = Some(1754);
    let C = tree::content(&P, content::default_content()).expect("the game's content");
    assert!(C.hand.iter().any(|h| h.is_some()), "the game lays the hand's ways");
    let (h, _, _) = checked(&P, C, 2);
    assert!(h.prices > 0, "the line set prices");
    assert!(h.used <= 1e-9, "a town took a load dearer than its price, by {} of it", h.used);
    assert!(h.idle <= 1e-9, "a way with some left cost less than a town's price, by {} of it", h.idle);
}

/// A game saved and opened plays on as the same game: the month's line reads
/// nothing a save does not keep (`line::Was`: a month at home's price, the
/// other buyers' asks, the year's line, what the works expect of the land's
/// goods; and what the works reckon they pay, `State::price_anchor`).
#[test]
fn a_game_saved_and_opened_is_the_same_game() {
    use isostate_core::save::{self, Game};
    use isostate_core::state_file::Packed;
    let mut g = Game::small(7, 0);
    while g.last_year() + 1 < 1753 {
        g.year().unwrap();
        g.turn();
    }
    for _ in 0..5 {
        g.month().unwrap();
    }
    let dir = std::env::temp_dir().join(format!("isostate-line-save-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("game.isosave");
    save::write_file(&path, &g, "line", false, None, 0, &Packed::default()).unwrap();
    let (_, mut h, _) = save::open_file(&path).unwrap();
    for _ in 0..2 {
        g.year().unwrap();
        g.turn();
        h.year().unwrap();
        h.turn();
    }
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(save::check(&g.sim), save::check(&h.sim), "two years on, the history differs");
}

/// What the land grows is on the line (21 December 2026): every good of a use
/// that tills its ground or grazes it. What is dug or felled, and the
/// fishery's catch, keep the merchants' rule.
#[test]
fn what_the_land_grows_is_on_the_line() {
    let P = default_params();
    let C = tree::content(&P, content::default_content()).expect("the game's content");
    let (land, made) = (isostate_core::line::land_goods(&C), isostate_core::line::made_goods(&C));
    for name in ["grain", "wool", "grass", "mat_flax", "mat_hemp", "mat_cotton"] {
        let g = C.gi(name);
        assert!(land[g] && made[g], "{name} is a good the land grows, and the line prices it");
    }
    for name in ["timber", "stone", "clay", "coal", "iron_ore", "fish"] {
        let g = C.gi(name);
        assert!(!land[g] && !made[g], "{name} is dug, felled or caught: the merchants' rule keeps it");
    }
    assert!((0..C.G).all(|g| !land[g] || made[g]));
}

/// A small game some months in, and the town whose households ate most grain.
fn small_game() -> (sim::Sim, usize, usize) {
    let mut P = test_params();
    P.end_year = Some(1760);
    let mut s = sim::start(&P, tree::test_content());
    for month in 0..12 {
        sim::run_month(&mut s, month).expect("money is conserved");
    }
    sim::end_year(&mut s);
    for month in 0..4 {
        sim::run_month(&mut s, month).expect("money is conserved");
    }
    let grain = s.content.gi("grain");
    let st = &s.st;
    let t = (0..st.T_max).filter(|&t| st.town_active[t]).max_by(|&a, &b| st.month_stats.hh_got[(a, grain)].total_cmp(&st.month_stats.hh_got[(b, grain)])).expect("a town");
    assert!(st.month_stats.hh_got[(t, grain)] > 0.0, "town {t}'s households buy grain");
    (s, t, grain)
}

/// The buyers who read the price take what is there (the brief of 21 December
/// 2026: a price that does not ration is a queue). A town whose shelf of grain
/// holds a third of what its buyers took the month before has two prices for
/// it that month. Its households pay the one at which they ask no more than
/// the shelf holds (`line::kitchen`): nobody is sent away from an empty shelf
/// with the money in his pocket. The town's price, which the works pay, the
/// land hires on and the books read, stays the cost of the last way needed.
#[test]
fn a_short_shelf_is_rationed_by_the_kitchens_price() {
    let (s, t, grain) = small_game();
    let (C, P) = (&s.content, &s.params);
    let mut plain = s.st.clone();
    let lg = econ::month_ledger(&mut plain, C, P);
    let sold = lg.sold[(t, grain)];
    assert!(sold > 0.0, "grain sells in town {t}");
    let mut short = s.st.clone();
    short.inv[(t, grain)] = sold / 3.0;
    let before = short.hh_cash[t] + short.lord_cash[t];
    let ls = econ::month_ledger(&mut short, C, P);
    let asked = ls.asked[(t, grain)];
    assert!(asked <= sold / 3.0 * (1.0 + 1e-6), "town {t}'s buyers ask {asked} of a shelf of {}", sold / 3.0);
    let k = t * C.G + grain;
    let kitchens = short.line.shelf_price[k];
    assert!(kitchens > short.line.price[k] * 1.01, "the kitchens pay {kitchens}, over the line's {}", short.line.price[k]);
    // the town's price is the line's, a cost: the short shelf did not move it far
    assert!(short.price[(t, grain)] < kitchens, "the town's price is not the kitchens'");
    assert!(short.price[(t, grain)] < plain.price[(t, grain)] * 2.0 && short.pexp[(t, grain)] < kitchens, "the works and the land read a cost: {} against {} with the shelf full", short.price[(t, grain)], plain.price[(t, grain)]);
    let both = isostate_core::line::kitchen(&short, &short.price).expect("a shelf is short");
    assert_eq!(both[(t, grain)].to_bits(), kitchens.to_bits());
    assert!(before.is_finite());
}

/// A price is a function of the shelf (nothing integrates: no anchor moves it,
/// docs/rules/prices.md): the same town with six months of grain on its shelf
/// sells it for less the same month, and its land is called at less.
#[test]
fn a_full_shelf_is_cheaper_the_same_month() {
    let (s, t, grain) = small_game();
    let (C, P) = (&s.content, &s.params);
    let mut plain = s.st.clone();
    let lg = econ::month_ledger(&mut plain, C, P);
    let mut full = s.st.clone();
    full.inv[(t, grain)] = 6.0 * lg.sold[(t, grain)].max(lg.asked[(t, grain)]);
    // (and with what its works reckon they pay for grain thrown about: the price does not read it)
    full.price_anchor[(t, grain)] *= 3.0;
    econ::month_ledger(&mut full, C, P);
    assert!(full.price[(t, grain)] < plain.price[(t, grain)] * 0.999, "six months on the shelf: {} against {}", full.price[(t, grain)], plain.price[(t, grain)]);
    assert_eq!(full.line.set_by[t * C.G + grain], 6, "the shelf sets a glut's price");
}
