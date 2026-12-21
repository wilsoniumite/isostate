//! The purse's years, one line each, for reading coverage and the parish's
//! relief beside a run (docs/rules/relief.md, docs/rules/gauges.md "Coverage"):
//!
//! ```text
//! cargo run -p isostate-core --profile work --example purse_years -- SEED TO [relief] [rent] [landfall]
//! ```
//!
//! plays the game on planet SEED to the year TO (relief: the parish from 1751;
//! rent: the state taxes rent from 1751) and writes CSV to stdout: the year, the
//! people, deaths of a dearth a thousand people, the land's rent, coverage, the
//! rates on rent and on pay, what the rate on rent took and the owners' part,
//! the relief paid and wanted, the owners' part of the poor rate, the months it
//! paid in, and the region's income. With `trace=YEAR` it plays that year a
//! month at a time and writes, to stderr, each month's workers below the
//! famine line, the rations they asked a head and got a head, the staple
//! markets that ran short, and the relief paid: whether money or the shelf
//! was what they lacked.
#![allow(non_snake_case)]

use isostate_core::edits::Edit;
use isostate_core::params::Rules;
use isostate_core::save::{Game, Order, Switches};
use serde_json::json;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let seed: u64 = args.first().and_then(|s| s.parse().ok()).unwrap_or(7);
    let to: i64 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(1900);
    let has = |w: &str| args.iter().any(|a| a == w);
    let mut g = Game::begin(Rules::Game, seed, 0, to, has("landfall"), Switches::default()).expect("a game");
    for (on, name) in [(has("relief"), "state.relief"), (has("rent"), "state.tax")] {
        if on {
            g.give(Order::ByHand { edit: Edit::Rule { name: name.into(), value: json!(1.0) } }).expect(name);
        }
    }
    println!("year,people,dearth_k,rent,coverage,over_floors,rent_rate,pay_rate,rent_tax,rent_tax_owners,relief,relief_want,relief_owners,relief_months,income");
    let trace: Option<i64> = args.iter().find_map(|a| a.strip_prefix("trace=")).and_then(|y| y.parse().ok());
    let mut said = 0;
    loop {
        if trace == Some(g.last_year() + 1) {
            let yr = g.last_year() + 1;
            for m in 0..12 {
                if g.month().is_err() {
                    break;
                }
                let st = &g.sim.st;
                let r = &st.engel.meals.month;
                let hands: Vec<_> = r.short.iter().filter(|s| s.group == 0).collect();
                let people: f64 = hands.iter().map(|s| s.people).sum();
                let per = |f: &dyn Fn(&isostate_core::preview_meals::ShortMeal) -> f64| if people > 0.0 { hands.iter().map(|s| s.people * f(s)).sum::<f64>() / people } else { f64::NAN };
                let short_markets = r.staple.len();
                let (stock, asked): (f64, f64) = r.staple.iter().fold((0.0, 0.0), |(a, b), x| (a + x.stock, b + x.asked));
                eprintln!(
                    "{} month {}: workers below the line {:.0} in {} towns, asked {:.2} got {:.2} ate {:.2} a head; {} staple markets short, stock {:.0} of {:.0} asked; relief {:.0}",
                    yr, m + 1, people, hands.len(), per(&|s| s.ordered), per(&|s| s.delivered), per(&|s| s.eaten), short_markets, stock, asked, st.purse.month.relief
                );
            }
            if g.month < 12 && g.month != 0 {
                break;
            }
        } else if g.year().is_err() {
            break;
        }
        g.turn();
        let st = &g.sim.st;
        for y in &st.purse.years[said..] {
            let a = st.ages.years.iter().find(|a| a.year == y.year);
            println!(
                "{},{:.0},{:.3},{:.6e},{:.5},{:.5},{:.5},{:.5},{:.6e},{:.6e},{:.6e},{:.6e},{:.6e},{},{:.6e}",
                y.year,
                a.map_or(f64::NAN, |a| a.people),
                a.map_or(f64::NAN, |a| a.dearth_k),
                y.rent,
                y.coverage,
                y.over_floors,
                y.rent_rate,
                y.rate,
                y.rent_tax,
                y.rent_tax_owners,
                y.relief,
                y.relief_want,
                y.relief_owners,
                y.relief_months,
                y.income
            );
        }
        said = st.purse.years.len();
        if g.last_year() >= to || trace.is_some_and(|y| g.last_year() >= y) {
            break;
        }
    }
}
