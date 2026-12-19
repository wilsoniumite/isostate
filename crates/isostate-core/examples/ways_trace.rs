//! The railway lines building, year by year: each line's age, the towns it
//! buys in, what it still has on order of each material and what it got last
//! month, and the cells it waits on of lines still building; and, for each
//! material, the towns its lines buy in: price, anchor, ceiling and reckoned
//! cost, the plant fill, what was asked and got, and what was made there.
//!
//!     cargo run -p isostate-core --release --example ways_trace -- --seed 1 --start landfall --nudge 1e-12 --from 1870 --end-year 1900
#![allow(non_snake_case)]
use isostate_core::ledger::{Buyer, Trade};
use isostate_core::params::Rules;
use isostate_core::{report, sim, ways};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let arg = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
    let seed: u64 = arg("--seed").map_or(1, |s| s.parse().expect("a seed"));
    let start = arg("--start").unwrap_or_else(|| "landfall".into());
    let end: i64 = arg("--end-year").map_or(1900, |s| s.parse().expect("a year"));
    let from: i64 = arg("--from").map_or(1860, |s| s.parse().expect("a year"));
    let nudge: f64 = arg("--nudge").map_or(0.0, |s| s.parse().expect("a nudge"));
    let lines = args.iter().any(|a| a == "--lines");
    let way: u8 = arg("--way").map_or(ways::RAILWAY, |s| s.parse().expect("a way's id"));
    let mut P = report::params(seed, &start, Some(end)).expect("the planet");
    P.money.growth *= 1.0 + nudge;
    let mut sim = sim::try_start(&P, Rules::Game.content()).expect("a start");
    let C = sim.content.clone();
    let mats: Vec<usize> = ["rails", "timber", "stone"].iter().map(|n| C.good_index[*n]).collect();
    while sim.year <= end {
        let mut last = None;
        for month in 0..12 {
            let ledger = sim::run_month_ledger(&mut sim, month).expect("a month");
            if month == 11 {
                last = Some(ledger);
            }
        }
        let year = sim.year;
        let ledger = last.unwrap();
        if year >= from {
            print_year(&sim, &C, &ledger, &mats, year, lines, way);
        }
        sim::end_year(&mut sim);
    }
}

fn print_year(sim: &sim::Sim, C: &isostate_core::content::Content, ledger: &isostate_core::ledger::Ledger, mats: &[usize], year: i64, lines: bool, way: u8) {
    let st = &sim.st;
    let P = &sim.params;
    let rail = if way == ways::RAILWAY { &st.rail } else { &st.canal };
    let ways = ledger.line((Buyer::Ways, Trade::Plant));
    let mut waiting_cells = 0;
    let mut waiting_mat = 0;
    let mut done = 0;
    let prs: Vec<(usize, &isostate_core::state::Project)> = st.projects.iter().enumerate().filter(|(_, pr)| pr.way == way).collect();
    for &(_, pr) in &prs {
        let owed = C.sum_goods_of(&pr.order) > 0.01 * C.sum_goods_of(&pr.need);
        let others = pr.cells.iter().filter(|c| rail[**c] == 0 && !pr.new.contains(c)).count();
        if owed {
            waiting_mat += 1;
        } else if others > 0 {
            waiting_cells += 1;
        } else {
            done += 1;
        }
    }
    let sections = sim.events.iter().filter(|e| e.text.contains("in sections")).count();
    println!("   news so far of lines opened in sections: {sections}");
    let km: f64 = st.rail.iter().filter(|&&r| r > 0).count() as f64 * 2.0;
    let rw = isostate_core::railways::way(st, C, P);
    let know = (0..st.T_max).filter(|&t| st.town_active[t]).map(|t| (rw.knows)(st, t)).fold(0.0, f64::max);
    println!("== {year}: railway known {know:.3} (needs {:.2}); {} lines building, {waiting_mat} owed materials, {waiting_cells} wait on others' cells, {done} ready; {km:.0} km of cells", rw.know, prs.len());
    for &g in mats {
        // the towns lines buy this in
        let mut towns: Vec<usize> = prs.iter().map(|(_, pr)| pr.sellers(g)[0].0).collect();
        towns.sort();
        towns.dedup();
        let made_all: f64 = (0..st.T_max).map(|t| st.town_prod_year[(t, g)]).sum();
        print!("  {:<7} made {:>10.0} a year;", C.good_name[g], made_all);
        for t in towns {
            let ceil = isostate_core::longrun::ceiling_at(st, P, C, t, g);
            let reck = isostate_core::reckoning::last(st).and_then(|y| y.at(C.G, t, g)).unwrap_or(f64::NAN);
            let fp = if ledger.fill_plant.rows > t { ledger.fill_plant[(t, g)] } else { f64::NAN };
            let fd = if ledger.fill.rows > t { ledger.fill[(t, g)] } else { f64::NAN };
            let owed: f64 = prs.iter().filter(|(_, pr)| pr.sellers(g).iter().any(|s| s.0 == t)).map(|(_, pr)| pr.order[g]).sum();
            print!(
                " | {}: p {:.5} anc {:.5} ceil {:.5} reck {:.5} fill day {:.2} plant {:.2} asked {:.0} stock {:.0} made {:.0}/yr owed {:.0}",
                st.town_name[t],
                st.price[(t, g)],
                st.price_anchor[(t, g)],
                ceil,
                reck,
                fd,
                fp,
                ledger.asked[(t, g)],
                st.inv[(t, g)],
                st.town_prod_year[(t, g)],
                owed
            );
            if g == mats[2] {
                // what bringing it from the cheapest town listed costs, as the merchants are charged
                let src = (0..st.T_max).filter(|&s| st.town_active[s]).min_by(|&x, &y| st.price[(x, g)].total_cmp(&st.price[(y, g)])).unwrap();
                let carry = isostate_core::carriage::freight_at(st, P, src) * C.weight[g] * st.town_cost[(src, t)] + P.handling * st.price[(src, g)];
                print!(" brought from {} at {:.5} + {:.5}", st.town_name[src], st.price[(src, g)], carry);
                print!(" [");
                for kind in isostate_core::ledger::ORDER {
                    let Some(line) = ledger.line(kind) else { continue };
                    let cols: Vec<usize> = match &line.goods {
                        Some(gs) => gs.iter().enumerate().filter(|&(_, &x)| x == g).map(|(j, _)| j).collect(),
                        None => vec![g],
                    };
                    let (mut a, mut got) = (0.0, 0.0);
                    for r in 0..line.ask.rows {
                        if line.town[r] != t { continue; }
                        for &j in &cols {
                            a += line.ask[(r, j)];
                            if line.got.rows == line.ask.rows { got += line.got[(r, j)]; }
                        }
                    }
                    if a > 1.0 { print!("{:?} {:.0}/{:.0}; ", kind, a, got); }
                }
                print!("]");
            }
        }
        println!();
    }
    if !lines {
        return;
    }
    for &(k, pr) in &prs {
        let others = pr.cells.iter().filter(|c| rail[**c] == 0 && !pr.new.contains(c)).count();
        let parts: Vec<String> = mats
            .iter()
            .map(|&g| {
                let (mut asked, mut got) = (0.0, 0.0);
                if let Some(l) = ways {
                    for r in 0..l.ask.rows {
                        if l.who[r] == k && l.got.rows > r {
                            asked += l.ask[(r, g)];
                            got += l.got[(r, g)];
                        }
                    }
                }
                format!("{} {:.0}/{:.0} ({:.1}/{:.1}) in {}", C.good_name[g], pr.order[g], pr.need[g], asked, got, pr.sellers(g).iter().map(|s| format!("{} {:.2}", st.town_name[s.0], s.1)).collect::<Vec<_>>().join("+"))
            })
            .collect();
        println!(
            "    line {}-{} from {} serves {} buys in {}: {} cells new {} on others' {others}; cash {:.1}; {}",
            st.town_name[pr.a],
            st.town_name[pr.b],
            pr.start,
            pr.serves,
            st.town_name[pr.town],
            pr.cells.len(),
            pr.new.len(),
            pr.cash,
            parts.join(", ")
        );
    }
}
