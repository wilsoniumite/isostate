//! Where a new town's people come from: each founding on a planet's start,
//! and each town's people year by year split into what came with cells that
//! changed market (`peopling::move_with_cells`), what came or went by the
//! migration rule (`people::migration`), and the rest (births, deaths, ships).
//! Changes no rule.
//!
//!     cargo run --profile work -p isostate-core --example town_lump -- SEED START TO [watch=NAME,...] [csv=FILE]
//!
//! It prints each founding, the town's people and townsfolk at 1, 2, 5 and 10
//! years, the share of the region that changed market that year, and for every
//! year a town gains a tenth or more of its people after its first, the split.
//! `watch=` names towns to follow month by month (people, townsfolk, the wage,
//! the living, the worst dearth).
#![allow(non_snake_case)]
use isostate_core::params::Rules;
use isostate_core::save::{Game, Switches};
use isostate_core::mat::Mat;
use isostate_core::sim;
use isostate_core::state::State;

fn work_by_cell(st: &State) -> Vec<f64> {
    let mut work = vec![0.0; st.N];
    for u in 0..st.ex_cell.len().min(st.ex_labor.len()) {
        work[st.ex_cell[u]] += st.ex_labor[u];
    }
    for f in 0..st.F_count {
        if st.f_alive[f] {
            work[st.f_cell[f]] += st.f_labor[f];
        }
    }
    work
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let named = |key: &str| args.iter().find_map(|a| a.strip_prefix(&format!("{key}=")).map(str::to_string));
    let plain: Vec<&String> = args.iter().filter(|a| !a.contains('=')).collect();
    let seed: u64 = plain.first().map_or(7, |s| s.parse().expect("a seed"));
    let start = plain.get(1).map_or("half".to_string(), |s| s.to_string());
    let to: i64 = plain.get(2).map_or(1900, |s| s.parse().expect("a year"));
    let watch: Vec<String> = named("watch").map_or(Vec::new(), |s| s.split(',').map(str::to_string).collect());
    let island = isostate_core::island::Island::default();
    let mut g = Game::begin_with(Rules::Game, seed, 0, to.max(1900), &start, Switches::default(), &island).unwrap_or_else(|e| panic!("{e}"));
    let T = g.sim.st.T_max;
    // pop by town at each January, by year
    let mut history: Vec<(i64, Vec<f64>, Vec<f64>)> = Vec::new();
    let mut lines: Vec<String> = Vec::new();
    println!("planet {seed}, {start}: {:.0} people in {} towns in {}", g.sim.st.pop.iter().sum::<f64>(), (0..T).filter(|&t| g.sim.st.town_active[t]).count(), g.sim.year);
    while g.sim.year < to {
        let year = g.sim.year;
        let st = &g.sim.st;
        history.push((year, st.pop.clone(), st.urban_pop.clone()));
        let pop0 = st.pop.clone();
        for m in 0..12 {
            sim::run_month(&mut g.sim, m).expect("a month");
            let st = &g.sim.st;
            for t in 0..T {
                if st.town_active[t] && watch.iter().any(|w| *w == st.town_name[t]) {
                    println!(
                        "  {} {year}-{:02}: people {:.0}, townsfolk {:.0}, wage {:.3}, living {:.3}, dearth so far {:.2}",
                        st.town_name[t],
                        m + 1,
                        st.pop[t],
                        st.urban_pop[t],
                        st.wage[t],
                        st.y_acc[t] / (m + 1) as f64,
                        st.engel.meals.peak_dearth(t)
                    );
                }
            }
        }
        // before the year's end: the hands by cell, and the market areas
        let work = work_by_cell(&g.sim.st);
        let catch0 = g.sim.st.catch.clone();
        let towns0: usize = (0..T).filter(|&t| g.sim.st.town_active[t]).count();
        sim::end_year(&mut g.sim);
        let st = &g.sim.st;
        // the migration rule's flows (rows and columns over the towns active then)
        let act: Vec<usize> = (0..T).filter(|&t| pop0[t] > 0.0 && t < T).collect();
        let mut mig = vec![0.0; T];
        if st.migration_flow.rows == act.len() {
            for (a, &i) in act.iter().enumerate() {
                for (b, &j) in act.iter().enumerate() {
                    mig[j] += st.migration_flow[(a, b)];
                    mig[i] -= st.migration_flow[(a, b)];
                }
            }
        }
        // cells: work that left town i for town j, as a share of i's work
        let mut work_town = vec![0.0; T];
        for c in 0..st.N {
            if st.prev_catch[c] >= 0 {
                work_town[st.prev_catch[c] as usize] += work[c];
            }
        }
        let mut cells_in = vec![0.0; T];
        let mut cells_n = vec![0usize; T];
        let mut gave = Mat::zeros(T, T);
        let mut moved_region = 0.0;
        for c in 0..st.N {
            let (i, j) = (st.prev_catch[c], st.catch[c]);
            if i >= 0 && j >= 0 && i != j && work[c] > 0.0 {
                let (i, j) = (i as usize, j as usize);
                let people = (pop0[i] + mig[i]) * work[c] / work_town[i].max(1e-9);
                cells_in[j] += people;
                cells_in[i] -= people;
                cells_n[j] += 1;
                gave[(i, j)] += people;
                moved_region += people;
            }
        }
        let _ = catch0;
        let total: f64 = st.pop.iter().sum();
        if towns0 < (0..T).filter(|&t| st.town_active[t]).count() {
            if let Some(f) = st.pp_foundings.last() {
                lines.push(format!(
                    "FOUNDED {} {} ({}): district {} cells {:.0} people; after the year {:.0} people, {:.0} townsfolk; the region's people that changed market this year {:.0} ({:.2}%)",
                    f.year,
                    st.town_name[f.town],
                    f.kind,
                    f.cells,
                    f.people,
                    st.pop[f.town],
                    st.urban_pop[f.town],
                    moved_region,
                    100.0 * moved_region / total
                ));
                println!("{}", lines.last().unwrap());
            }
        }
        for t in 0..T {
            if !st.town_active[t] || pop0[t] <= 0.0 {
                continue;
            }
            let d = st.pop[t] - pop0[t];
            if d > 0.1 * pop0[t] && year > 1760 {
                println!(
                    "GAIN {year} {} (founded {}): {:.0} -> {:.0} (+{:.1}%): cells {:+.0} ({} cells came), migration {:+.0}, the rest {:+.0}; townsfolk {:.0}",
                    st.town_name[t],
                    st.town_founded[t],
                    pop0[t],
                    st.pop[t],
                    100.0 * d / pop0[t],
                    cells_in[t],
                    cells_n[t],
                    mig[t],
                    d - cells_in[t] - mig[t],
                    st.urban_pop[t]
                );
                // what pulled the movers: the living here against the towns they came from
                let from: Vec<String> = act
                    .iter()
                    .enumerate()
                    .filter_map(|(a, &i)| {
                        let b = act.iter().position(|&j| j == t)?;
                        let f = st.migration_flow[(a, b)];
                        (f > 0.05 * mig[t].max(1.0)).then(|| format!("{} {:.0} (living {:.3})", st.town_name[i], f, st.y_ratio[i]))
                    })
                    .collect();
                let mut by_cells: Vec<(usize, f64)> = (0..T).filter(|&i| gave[(i, t)] > 0.0).map(|i| (i, gave[(i, t)])).collect();
                by_cells.sort_by(|a, b| b.1.total_cmp(&a.1));
                println!(
                    "     living here {:.3}, wage {:.3}; movers from: {}; cells from: {}",
                    st.y_ratio[t],
                    st.wage[t],
                    from.join(", "),
                    by_cells.iter().take(4).map(|(i, p)| format!("{} {:.0}", st.town_name[*i], p)).collect::<Vec<_>>().join(", ")
                );
                if cells_in[t] > 0.2 * pop0[t] {
                    let news: Vec<String> = g.sim.events.iter().filter(|e| e.year.floor() as i64 == year && e.kind != "price").map(|e| format!("[{}] {}", e.kind, e.title)).collect();
                    println!("     the year's news: {}", news.join(" | "));
                }
            }
        }
        g.turn();
    }
    // the news of the foundings and of districts that changed market
    for e in g.sim.events.iter().filter(|e| e.title.contains("takes a district") || e.title.ends_with(" founded")) {
        println!("NEWS {:.0}: {} | {}", e.year.floor(), e.title, e.text);
    }
    let st = &g.sim.st;
    history.push((g.sim.year, st.pop.clone(), st.urban_pop.clone()));
    println!("\nfoundings, the town's people (townsfolk) in January after 1, 2, 5 and 10 years:");
    for f in &st.pp_foundings {
        let at = |k: i64| {
            history.iter().find(|h| h.0 == f.year + k).map_or("-".to_string(), |h| format!("{:.0} ({:.0})", h.1[f.town], h.2[f.town]))
        };
        println!("{} {} {} district {:.0}: {} | {} | {} | {}", f.year, st.town_name[f.town], f.kind, f.people, at(1), at(2), at(5), at(10));
    }
}
