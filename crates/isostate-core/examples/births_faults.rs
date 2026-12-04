//! The two faults the births study left (docs/designs/births-compare.md; the
//! study's piece 1): one island under the game's rules with six families, any
//! setting by name, played to TO, printing
//!
//! - every town-year from FROM whose basket at its own prices costs more than
//!   `DEAR` times the same basket at its city's (the sweep's
//!   `town_price_index_vs_city_greatest_A_Z` as it was read until 4 December
//!   2026: `pbar`, the year's mean of the month's prices, and the whole cost of
//!   living's basket, goods not carted among them), with the goods that make
//!   the gap, the town's people that year and the years round it, the year it
//!   was founded and the squares of its district;
//! - every town-year from FROM short of food by `people::growth`'s line (its
//!   worst month under 0.82 of its need, in a town founded more than two years
//!   before), with the town's people, cells, grain price over its city's, grain
//!   stock, its months' food and what its people did at the year's end.
//!
//!     cargo run --profile work -p isostate-core --example births_faults -- SEED FROM TO [watch=TOWN] [key=value ...]
//!
//! With `watch=TOWN` (a town's index) it also prints that town's every month
//! from FROM: its food share, wage, grain made and held a head, grain's price,
//! the share of the month's asking the merchants filled, the hands on its land
//! and the squares of its district; and its land's units by sector (farms,
//! pastures, woods, pits and quarries), their hands, and how many are new or
//! gone since the month before. With it the probe found the hunger after 1901:
//! a new working's crew taken at the year's turn from a hamlet's farms.
//!
//! Nothing here draws a random number of the run's or changes its state.
#![allow(non_snake_case)]

use isostate_core::params::Rules;

const DEAR: f64 = 1.5;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let seed: u64 = args[1].parse().unwrap();
    let from: i64 = args[2].parse().unwrap();
    let to: i64 = args[3].parse().unwrap();
    let mut P = Rules::Game.params();
    P.seed = seed;
    P.n_families = 6;
    P.end_year = Some(to);
    let mut watch: Option<usize> = None;
    for kv in &args[4..] {
        let (k, v) = kv.split_once('=').expect("key=value");
        if k == "watch" {
            watch = Some(v.parse().unwrap());
            continue;
        }
        P = isostate_core::sweep::set_field(&P, k, &isostate_core::sweep::parse_value(v)).unwrap();
    }
    let C = Rules::Game.content();
    // a town's months this year: its food share, and its grain stock a head
    let mut food: Vec<Vec<f64>> = Vec::new();
    let mut stock: Vec<Vec<f64>> = Vec::new();
    let mut pops: Vec<Vec<f64>> = Vec::new(); // by year, by town, at the year's end
    let mut lines: Vec<(i64, String)> = Vec::new();
    let mut pop_before: Vec<f64> = Vec::new();
    let mut made_before = 0.0;
    // the watched town's land units in the month before: (cell, sector) -> hands
    let mut units_before: std::collections::BTreeMap<(usize, usize), f64> = Default::default();
    let res = isostate_core::edits::play_noting(&P, C.clone(), &[], |sim, month| {
        let st = &sim.st;
        let Cn = &sim.content;
        let T = st.T_max;
        let G = Cn.G;
        let gr = Cn.gi("grain");
        if food.len() != T {
            food = vec![Vec::new(); T];
            stock = vec![Vec::new(); T];
        }
        match month {
            Some(m) => {
                if m == 0 {
                    pop_before = st.pop.clone();
                    made_before = 0.0;
                }
                if let Some(w) = watch.filter(|&w| w < T && sim.year >= from) {
                    let pop = st.pop[w].max(1.0);
                    let made = st.town_prod[(w, gr)] - made_before;
                    made_before = st.town_prod[(w, gr)];
                    let hands: f64 = (0..st.ex_town.len()).filter(|&u| st.ex_town[u] == w && st.ex_sector[u] <= 2).map(|u| st.ex_labor[u]).sum();
                    // the land's units: by sector, and against the month before, those kept, new and gone
                    let units: std::collections::BTreeMap<(usize, usize), f64> = (0..st.ex_town.len()).filter(|&u| st.ex_town[u] == w).map(|u| ((st.ex_cell[u], st.ex_sector[u]), st.ex_labor[u])).collect();
                    let mut by_sector = vec![(0usize, 0.0f64); Cn.NS];
                    for (&(_, sct), &l) in &units {
                        by_sector[sct].0 += 1;
                        by_sector[sct].1 += l;
                    }
                    let new = units.keys().filter(|k| !units_before.contains_key(k)).count();
                    let gone: Vec<f64> = units_before.iter().filter(|(k, _)| !units.contains_key(k)).map(|(_, &l)| l).collect();
                    let sectors: Vec<String> = by_sector.iter().enumerate().filter(|(_, v)| v.0 > 0).map(|(sct, v)| format!("{} {}u {:.1}h", Cn.sector_name[sct], v.0, v.1)).collect();
                    lines.push((sim.year, format!("UNITS {} {:>2} {}: new {} gone {} (with {:.1} hands last month)", sim.year, m + 1, sectors.join(", "), new, gone.len(), gone.iter().sum::<f64>())));
                    units_before = units;
                    lines.push((
                        sim.year,
                        format!(
                            "WATCH {} {:>2} {} people {:.0} food {:.2} wage {:.2} grain made {:.3} held {:.3} a head, price {:.4} fill {:.3} hands on the land {:.1} squares {}",
                            sim.year,
                            m + 1,
                            st.town_name[w],
                            st.pop[w],
                            st.food_ratio[w],
                            st.wage[w],
                            made / pop,
                            st.inv[(w, gr)] / pop,
                            st.price[(w, gr)],
                            st.fill[(w, gr)],
                            hands,
                            st.town_cells.get(w).map_or(0, |c| c.len()),
                        ),
                    ));
                }
                for t in 0..T {
                    let pop = st.pop[t].max(1.0);
                    food[t].push(if st.town_active[t] { st.food_ratio[t] } else { 9.0 });
                    stock[t].push(st.inv[(t, gr)] / pop);
                }
            }
            None => {
                let year = sim.year - 1;
                pops.push(st.pop.clone());
                if year >= from {
                    let lived: Vec<usize> = (0..T).filter(|&t| st.town_active[t] && st.pop[t] > 0.0).collect();
                    let city = *lived.iter().max_by(|&&i, &&j| st.pop[i].total_cmp(&st.pop[j])).unwrap();
                    let basket = &st.cpi_basket;
                    let cost = |t: usize| (0..G).map(|g| basket[g] * st.pbar[(t, g)]).sum::<f64>();
                    let at_city = cost(city);
                    let k = pops.len() - 1;
                    let around = |t: usize| -> String {
                        (k.saturating_sub(3)..pops.len()).map(|j| format!("{:.0}", pops[j].get(t).copied().unwrap_or(0.0))).collect::<Vec<_>>().join(" ")
                    };
                    for &t in lived.iter().filter(|&&t| t != city) {
                        let v = cost(t) / at_city;
                        if v > DEAR {
                            // the goods that make the gap: each good's part of the town's extra cost
                            let mut parts: Vec<(f64, usize)> = (0..G).map(|g| (basket[g] * (st.pbar[(t, g)] - st.pbar[(city, g)]) / at_city, g)).collect();
                            parts.sort_by(|a, b| b.0.total_cmp(&a.0));
                            let top: Vec<String> = parts.iter().take(3).map(|&(p, g)| format!("{} +{:.2} ({:.3} against {:.3})", Cn.good_name[g], p, st.pbar[(t, g)], st.pbar[(city, g)])).collect();
                            lines.push((
                                year,
                                format!(
                                    "DEAR {year} town {t} {} (founded {}, {} cells) people {:.0}, years round it [{}]; city {} people {:.0}; basket {:.2} times the city's; goods {}",
                                    st.town_name[t],
                                    st.town_founded[t],
                                    st.town_cells.get(t).map_or(0, |c| c.len()),
                                    st.pop[t],
                                    around(t),
                                    st.town_name[city],
                                    st.pop[city],
                                    v,
                                    top.join("; ")
                                ),
                            ));
                        }
                    }
                    for t in 0..T {
                        let worst = food[t].iter().cloned().fold(9.0, f64::min);
                        if st.town_active[t] && worst < 0.82 && st.town_founded[t] < year - 2 {
                            let months: Vec<String> = food[t].iter().map(|f| format!("{f:.2}")).collect();
                            let stocks: Vec<String> = stock[t].iter().map(|f| format!("{f:.2}")).collect();
                            lines.push((
                                year,
                                format!(
                                    "HUNGER {year} town {t} {} (founded {}, {} cells) people {:.0} at January, {:.0} at the year's end, years round it [{}]; grain {:.3} against the city's {:.3} ({}); y {:.2}; food by month [{}]; grain a head by month [{}]",
                                    st.town_name[t],
                                    st.town_founded[t],
                                    st.town_cells.get(t).map_or(0, |c| c.len()),
                                    pop_before.get(t).copied().unwrap_or(0.0),
                                    st.pop[t],
                                    around(t),
                                    st.pbar[(t, gr)],
                                    st.pbar[(city, gr)],
                                    st.town_name[city],
                                    st.y_ratio[t],
                                    months.join(" "),
                                    stocks.join(" ")
                                ),
                            ));
                        }
                    }
                }
                food.iter_mut().for_each(|v| v.clear());
                stock.iter_mut().for_each(|v| v.clear());
            }
        }
    });
    let sim = match res {
        Ok(sim) => sim,
        Err(e) => {
            eprintln!("seed {seed}: FAILED {e}");
            std::process::exit(1);
        }
    };
    for (_, l) in &lines {
        println!("{l}");
    }
    for e in sim.events.iter().filter(|e| e.kind == "famine" && e.year >= from as f64) {
        println!("NEWS {:.1} {}: {}", e.year, e.title, e.text);
    }
}
