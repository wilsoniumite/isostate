//! A probe for "nobody pays with money they lack" (docs/designs/market.md, piece 1):
//! which purses go below nothing, how often, and how far.
//!
//!     cargo run --profile work -p isostate-core --example purses -- [--seeds 3,7,11]
//!         [--start settled|landfall|both] [--end-year 1900]
//!
//! For each planet and start it plays the game's rules a month at a time and, after
//! every month, looks at every purse the money check counts: the households', the
//! landlords' and the merchants' cash and incomes by town, each open works' cash,
//! each line's or port's cash while it is built, each family's, the hauliers'
//! tills, the treasury and the common fund. For each kind it prints the months in
//! which some purse of that kind stood below nothing, the first such month, and
//! the worst month's sum of what they lacked as a share of the island's money.
//! Then the most the merchants and the works owed on the debts `money::pay` booked, and the
//! first month in which a group ate under the famine line (with `PURSES_HUNGER` set, who went
//! short where, and that town's grain and purses).

#![allow(non_snake_case)]
use isostate_core::report;
use isostate_core::sim;
use isostate_core::params::Rules;
use isostate_core::money::Holder;
use isostate_core::state::State;

const KINDS: [&str; 11] =
    ["households", "landlords", "merchants", "hh income", "lord income", "works", "projects", "families", "tills", "treasury", "fund"];

fn below(st: &State) -> [(f64, usize); 11] {
    let neg = |v: &mut (f64, usize), x: f64| {
        if x < 0.0 {
            v.0 -= x;
            v.1 += 1;
        }
    };
    let mut out = [(0.0, 0usize); 11];
    for t in 0..st.hh_cash.len() {
        neg(&mut out[0], st.hh_cash[t]);
        neg(&mut out[1], st.lord_cash[t]);
        neg(&mut out[2], st.merch_cash[t]);
        neg(&mut out[3], st.hh_income[t]);
        neg(&mut out[4], st.lord_income[t]);
    }
    for f in 0..st.f_cash.len() {
        if st.f_alive[f] {
            neg(&mut out[5], st.f_cash[f]);
        }
    }
    for pr in &st.projects {
        neg(&mut out[6], pr.cash);
    }
    for fam in &st.families {
        neg(&mut out[7], fam.cash);
    }
    for &x in &st.tasks.cart_till {
        neg(&mut out[8], x);
    }
    neg(&mut out[9], st.purse.treasury);
    neg(&mut out[10], st.fund_cash);
    out
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let arg = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
    let seeds: Vec<u64> = arg("--seeds").unwrap_or_else(|| "3,7,11".into()).split(',').map(|s| s.parse().expect("a seed")).collect();
    let starts: Vec<String> = match arg("--start").as_deref() {
        None | Some("both") => vec!["settled".into(), "landfall".into()],
        Some(s) => vec![s.into()],
    };
    let end: i64 = arg("--end-year").map_or(1900, |s| s.parse().expect("a year"));
    let jobs: Vec<(u64, String)> = seeds.iter().flat_map(|&s| starts.iter().map(move |st| (s, st.clone()))).collect();
    let outs: Vec<String> = std::thread::scope(|scope| {
        let hs: Vec<_> = jobs
            .iter()
            .map(|(seed, start)| {
                let (seed, start) = (*seed, start.clone());
                std::thread::Builder::new()
                    .stack_size(64 << 20)
                    .spawn_scoped(scope, move || one(seed, &start, end))
                    .expect("a thread")
            })
            .collect();
        hs.into_iter().map(|h| h.join().unwrap_or_else(|_| "a panic".into())).collect()
    });
    for o in outs {
        println!("{o}");
    }
}

fn one(seed: u64, start: &str, end: i64) -> String {
    let P = match report::params(seed, start, Some(end)) {
        Ok(p) => p,
        Err(e) => return format!("planet {seed}, {start}: {e}"),
    };
    let mut sim = match sim::try_start(&P, Rules::Game.content()) {
        Ok(s) => s,
        Err(e) => return format!("planet {seed}, {start}: {e}"),
    };
    let mut months = [0usize; 11];
    let mut first: [Option<(i64, usize)>; 11] = [None; 11];
    let mut worst = [(0.0f64, 0i64); 11];
    let mut hungry: Option<String> = None;
    let mut owe = [0.0f64; 2];
    let mut shown = 0;
    sim.st.watch_merchants = std::env::var_os("PURSES_WHY").is_some();
    let mut stopped = None;
    let mut yearly = String::new();
    'run: while sim.year <= sim.end_year {
        for month in 0..12 {
            if let Err(e) = sim::run_month(&mut sim, month) {
                stopped = Some(e);
                break 'run;
            }
            let st = &sim.st;
            let money = st.money_now.max(f64::MIN_POSITIVE);
            for (k, (lack, n)) in below(st).into_iter().enumerate() {
                if n > 0 {
                    months[k] += 1;
                    first[k].get_or_insert((sim.year, month + 1));
                    if lack / money > worst[k].0 {
                        worst[k] = (lack / money, sim.year);
                    }
                }
            }
            if std::env::var_os("PURSES_WHY").is_some() && shown < 8 {
                let C = &sim.content;
                for t in 0..st.merch_cash.len() {
                    if st.merch_cash[t] < 0.0 && shown < 8 {
                        shown += 1;
                        let h = Holder::Merchants(t);
                        eprintln!("{}-{:02} merchants of {t}: cash {:.3e}, owe {:.3e}, limit {:.3e}, lords {:.3e}, hh {:.3e}", sim.year, month + 1, st.merch_cash[t], isostate_core::money::owed(st, h), isostate_core::money::limit(st, C, h), st.lord_cash[t], st.hh_cash[t]);
                        if st.month_merchants.rows > t {
                            let row: Vec<String> = isostate_core::econ::MERCHANT_TERMS.iter().enumerate().map(|(k, n)| format!("{n} {:.3e}", st.month_merchants[(t, k)])).collect();
                            eprintln!("    {}", row.join(", "));
                        }
                    }
                }
                for f in 0..if std::env::var_os("PURSES_WORKS").is_some() { st.f_cash.len() } else { 0 } {
                    if st.f_alive[f] && st.f_cash[f] < 0.0 && shown < 8 {
                        shown += 1;
                        let h = Holder::Works(f);
                        let t = st.f_town[f];
                        eprintln!("{}-{:02} works {f} of {t}: cash {:.3e}, owe {:.3e}, limit {:.3e}, K {:.3e}, lords {:.3e}, hh {:.3e}", sim.year, month + 1, st.f_cash[f], isostate_core::money::owed(st, h), isostate_core::money::limit(st, C, h), st.f_K[f], st.lord_cash[t], st.hh_cash[t]);
                    }
                }
            }
            let (mut om, mut ow) = (0.0, 0.0);
            for d in &st.debts {
                match d.borrower {
                    Holder::Merchants(_) => om += d.owed,
                    _ => ow += d.owed,
                }
            }
            owe[0] = owe[0].max(om / money);
            owe[1] = owe[1].max(ow / money);
            if hungry.is_none() && st.engel.meals.month.hungry > 0.0 {
                hungry = Some(format!("{}-{:02}", sim.year, month + 1));
                if std::env::var_os("PURSES_HUNGER").is_some() {
                    // the first hungry month: who went short where, and the town's grain and merchants
                    let C = &sim.content;
                    let grain = C.gi("grain");
                    let m = &st.engel.meals.month;
                    for s in m.short.iter().take(6) {
                        eprintln!("  short: town {} ({}), group {}, {:.0} people, opening {:.3}, ordered {:.3}, delivered {:.3}, eaten {:.3}", s.town, st.town_name[s.town], s.group, s.people, s.opening, s.ordered, s.delivered, s.eaten);
                    }
                    for g in m.staple.iter().filter(|g| g.good == grain) {
                        let t = g.town;
                        let h = Holder::Merchants(t);
                        eprintln!(
                            "  grain at {} ({}): stock {:.1}, asked {:.1}, arrived {:.1}, sent {:.1}; price {:.3} (base {:.3}); wage {:.3}; merchants' cash {:.1}, owe {:.1}, may borrow {:.1}; households' cash {:.1}, landlords' {:.1}; people {:.0}",
                            t, st.town_name[t], g.stock, g.asked, g.arrived, g.sent, st.price[(t, grain)], C.base_price[grain], st.wage[t],
                            st.merch_cash[t], isostate_core::money::owed(st, h), isostate_core::money::room(st, C, &sim.params, h), st.hh_cash[t], st.lord_cash[t], st.pop[t]
                        );
                    }
                }
            }
        }
        if sim.year % 50 == 0 {
            let st = &sim.st;
            let people: f64 = st.pop.iter().sum();
            let works = (0..st.f_alive.len()).filter(|&f| st.f_alive[f]).count();
            let (mc, mo): (f64, f64) = (st.merch_cash.iter().sum(), isostate_core::money::merchants_owe(st).iter().sum());
            let money = st.money_now.max(f64::MIN_POSITIVE);
            yearly += &format!("  {}: people {:.0}, works {}, merchants' cash {:.1}%, owe {:.1}%, landlords' {:.1}%, households' {:.1}%\n", sim.year, people, works, 100.0 * mc / money, 100.0 * mo / money, 100.0 * st.lord_cash.iter().sum::<f64>() / money, 100.0 * st.hh_cash.iter().sum::<f64>() / money);
        }
        sim::end_year(&mut sim);
    }
    let mut out = format!("planet {seed}, {start}, to {end}{}\n", stopped.map(|e| format!(" (STOPPED: {e})")).unwrap_or_default());
    out += &format!("  {:<12} {:>7} {:>9} {:>12} {:>6}\n", "purse", "months", "first", "worst lack", "in");
    for k in 0..11 {
        let f = first[k].map_or("-".into(), |(y, m)| format!("{y}-{m:02}"));
        out += &format!("  {:<12} {:>7} {:>9} {:>11.3}% {:>6}\n", KINDS[k], months[k], f, 100.0 * worst[k].0, if months[k] > 0 { worst[k].1.to_string() } else { "-".into() });
    }
    out += &format!("  booked debts at their most: merchants {:.3}%, works {:.3}% of the money\n", 100.0 * owe[0], 100.0 * owe[1]);
    out += &format!("  first hungry month: {}\n", hungry.unwrap_or_else(|| "none".into()));
    out += &yearly;
    out
}
