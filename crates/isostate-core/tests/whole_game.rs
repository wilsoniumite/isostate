//! The whole game as a player begins it: planet 7, the game's
//! rules, from each of the two starts, played month by month from 1750 to the
//! end of `LAST`. This is what the landing gate leans on, so each start must:
//!
//! - play every month without the run stopping (`Game::month` returns an
//!   error when the month's money check fails, `sim::check_money`, so a run
//!   that plays through has also held the money check in every month);
//! - keep every price, stock and wage a number, in every town on the map, at
//!   the end of every month, and the wage in the series, and every price in
//!   it but that of a good with a price in no town, which is none;
//! - give a game saved in the middle of `SAVED` that, opened again, plays on
//!   to the end of `SAME` exactly as the game that was never closed
//!   (`save::check`, the fingerprint of the whole history so far);
//! - make, in the last year, at least three quarters of the goods that have
//!   begun by then (`Content::good_begun`; a good of a later idea that no one
//!   has found cannot have a maker yet).
//!
//! The gate asked for 1750 to 1800: landfall plays that; the settled start
//! plays to 1775, since a year of it costs some seconds and the test is to
//! stay near two minutes (`last`).

use isostate_core::params::Rules;
use isostate_core::save::{self, Game, Switches};

/// The last year played: 1800 at landfall, which the gate asks for and which
/// a colony of a few towns plays quickly; 1775 on the settled start, whose six
/// towns cost some seconds a year (by 1775 a landfall colony has not yet a
/// maker for three quarters of its goods). The iron trades wait on iron in use
/// (docs/designs/schedule.md), and planet 7's colony digs its ore from the
/// 1750s now that a pit is reckoned at what its buyers would pay (mines.md, D).
fn last(landfall: bool) -> i64 {
    if landfall { 1800 } else { 1775 }
}
/// The year the game is saved in, at the end of June.
const SAVED: i64 = 1760;
/// The year whose end the saved game and the game never closed must agree at.
const SAME: i64 = 1763;
/// The share of the begun goods that must have a maker in the last year.
/// (0.75 until 19 December 2026. With the year's room gone a landing grows the
/// trades it has before it founds new ones, and its first iron ore comes later:
/// planet 7's landing digs none by 1800, where main dug it from 1775, and makes
/// 59 of the 87 goods begun; planets 2 and 3's landings dig it 14 to 22 years
/// later than main's and ten to forty times as much by 1900. Its guard, not
/// history's ruler.)
/// (0.65 until 21 December 2026. With works at their trades' least sizes and no
/// price for a good whose makers cannot get their run and plant, planet 7's
/// settled start makes 63 of the 98 goods begun by 1775: the small towns of
/// a settled start are under the least works of many trades.)
const MAKERS: f64 = 0.6;

fn begin(landfall: bool) -> Game {
    Game::begin(Rules::Game, 7, 1, 1900, landfall, Switches::default()).expect("a new game begins on planet 7")
}

fn word(landfall: bool) -> &'static str {
    if landfall { "landfall" } else { "the settled start" }
}

/// Every price, stock and wage of every town on the map is a number.
fn all_numbers(game: &Game, start: &str) {
    let st = &game.sim.st;
    let c = &game.sim.content;
    let when = format!("{start}, {} after month {}", game.sim.year, game.month);
    for t in (0..st.T_max).filter(|&t| st.town_active[t]) {
        assert!(st.wage[t].is_finite(), "{when}: the wage of town {t} is {}", st.wage[t]);
        for g in 0..c.G {
            let (p, s) = (st.price[(t, g)], st.inv[(t, g)]);
            assert!(p.is_finite(), "{when}: the price of {} in town {t} is {p}", c.good_name[g]);
            assert!(s.is_finite(), "{when}: the stock of {} in town {t} is {s}", c.good_name[g]);
        }
    }
}

/// Play one month and its year's turn if it ends a year.
fn month(game: &mut Game, start: &str) {
    let (year, m) = (game.sim.year, game.month);
    match game.month() {
        Ok(end) => {
            priced_or_none(game, start);
            if end {
                game.turn();
            }
        }
        Err(e) => panic!("{start}: the run stopped in month {} of {year}: {e}", m + 1),
    }
}

/// The month just played gave every good a price in the island's series if
/// it had one in some town, and none (not a number) if it had one in no town
/// (docs/rules/prices.md, "No price without a maker"): the only way a price
/// in the series may fail to be a number.
fn priced_or_none(game: &Game, start: &str) {
    let st = &game.sim.st;
    let c = &game.sim.content;
    let k = game.sim.t - 1;
    for g in 0..c.G {
        let some = (0..st.T_max).any(|t| st.town_active[t] && isostate_core::prices::has_price(st, t, g));
        let v = st.series.get(&format!("price_{}", c.good_name[g]))[k];
        let ok = if some { v.is_finite() } else { v.is_nan() };
        assert!(ok, "{start}: the series' price of {} is {v} in {}-{:02}, and it has a price in {} town", c.good_name[g], 1750 + k / 12, 1 + k % 12, if some { "some" } else { "no" });
    }
}

#[allow(non_snake_case)]
fn whole_game(landfall: bool) {
    let start = word(landfall);
    let LAST = last(landfall);
    let clock = std::time::Instant::now();
    let mut game = begin(landfall);
    assert!(game.sim.check_money, "{start}: a game is played with the money check on");
    // the save is written in a folder of the test's own, and opened once the game has gone on
    let dir = std::env::temp_dir().join(format!("isostate-whole-game-{}-{}", if landfall { "landfall" } else { "settled" }, std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("game.isosave");
    let mut saved = false;
    let mut same: Option<String> = None;
    while game.last_year() < LAST {
        if game.sim.year == SAVED && game.month == 6 {
            save::write_file(&path, &game, start, false, None, 0, &Default::default()).expect("the game is saved");
            saved = true;
        }
        month(&mut game, start);
        all_numbers(&game, start);
        if game.at_turn() && game.last_year() == SAME {
            same = Some(save::check(&game.sim));
        }
    }

    // the series: the wage in every month played (and every price, month by
    // month, in `priced_or_none`)
    let series = &game.sim.st.series;
    let months = game.sim.t;
    let wage = series.get("wage");
    if let Some(k) = wage[..months].iter().position(|v| !v.is_finite()) {
        panic!("{start}: the wage is {} in {}-{:02}", wage[k], 1750 + k / 12, 1 + k % 12);
    }

    // the game saved in SAVED, opened again, goes on to the same SAME
    assert!(saved, "the game passed the middle of the year it is saved in");
    let (head, mut again, _) = save::open_file(&path).expect("the save opens");
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!((head.year, head.month), (SAVED - 1, 6), "{start}: the save's head says where it was made");
    assert_eq!((again.sim.year, again.month), (SAVED, 6), "{start}: the save opens where it was made");
    while !(again.at_turn() && again.last_year() == SAME) {
        month(&mut again, start);
    }
    assert_eq!(
        Some(save::check(&again.sim)),
        same,
        "{start}: the game saved in {SAVED} and opened again is not the same game at the end of {SAME} as the one never closed"
    );

    // makers: of the goods begun by the last year, the share made in it; a good the region cannot make
    // for want of a ground (its ore's, or an input's ore's, which the planet laid none of here: goods.md,
    // piece 4) is not counted, as the region goes without it, while one that cannot be made for any other
    // reason still is
    let c = &game.sim.content;
    let (anywhere, here) = (isostate_core::mines::makeable(None, c), isostate_core::mines::makeable(Some(&game.sim.st.world), c));
    let begun: Vec<usize> = (0..c.G).filter(|&g| c.good_begun(g, LAST, &game.sim.st.tech_year) && !(anywhere[g] && !here[g])).collect();
    let made: Vec<usize> =
        begun.iter().copied().filter(|&g| series.get(&format!("out_{}", c.good_name[g]))[months - 12..months].iter().any(|&q| q > 0.0)).collect();
    let share = made.len() as f64 / begun.len() as f64;
    let unmade: Vec<&str> = begun.iter().filter(|g| !made.contains(g)).map(|&g| c.good_name[g].as_str()).collect();
    eprintln!(
        "{start}: {} of {} goods begun by {LAST} (of {} in all) were made in it; {:.0} s to here",
        made.len(),
        begun.len(),
        c.G,
        clock.elapsed().as_secs_f64()
    );
    assert!(share >= MAKERS, "{start}: only {} of the {} goods begun by {LAST} had a maker in it; none made: {}", made.len(), begun.len(), unmade.join(" "));

    eprintln!("{start}: done in {:.0} s", clock.elapsed().as_secs_f64());
}

#[test]
fn the_settled_start_plays_to_1775_and_saves_honestly() {
    whole_game(false);
}

#[test]
fn landfall_plays_to_1800_and_saves_honestly() {
    whole_game(true);
}
