//! The living of 1750 taken apart, year by year: the living a head (the hands'
//! budget a head over the floors a head, the report's `living`), Allen's welfare
//! ratio (`allen`: a hand's year over a family's three bare-bones baskets and 5%
//! for rent, basket.rs), what a farm
//! hand makes, the farms' share of the work, the workers a head, what a month's
//! wage buys in grain, food's share of the budget, the hands' income against the
//! wage bill (`inc/w`, the books' `to_households / wage_bill`; `spd/w`, what they
//! spent on goods and house rent over it; `div/w`, `mer/w` and `new/w`, the
//! works' dividends to the households, the merchants' dividends and the new money
//! and the fund over it), births and deaths a thousand, life at birth, the goods
//! made and the hungry months; and the farms' bushels of grain an acre in the year
//! and acres a farm hand (`bu/ac`, `ac/hd`). After the table, a line a printed
//! year: the floors by need and Allen's two baskets by item, as rations of grain a
//! head a month at the towns' prices, both of Allen's ratios, and what the
//! baskets' goods cost over grain.
//!
//!     cargo run -p isostate-core --release --example living -- --seed 1 --start settled --end-year 1850 [--people N]
//!
//! `--density D` sets the half start's old country at D people a km2 of its open
//! land (`start.density`; England's of 1751 as the game comes). `--people` sets the people of 1750 past the island setting's range (a trial of
//! the start's density, not a setting a player has). `--set name=value`, as
//! often as wanted, changes a rule's number for a trial (`params::set_field`).
#![allow(non_snake_case)]
use isostate_core::params::Rules;
use isostate_core::{basket, report, sim};

/// A ration of grain, kg: matter's wheat unit (`data/matter/content.toml`, the farm's row).
const GRAIN_KG: f64 = 18.1;
/// A bushel of wheat, kg (Clark's, as matter's `living.rs` takes it).
const BUSHEL_KG: f64 = 27.2;
/// A square of 2 km a side in acres: 400 ha at 2.471 acres a hectare.
const SQUARE_ACRES: f64 = 400.0 * 2.471;

/// The goods whose prices the baskets' lines print, over grain's.
const WATCH: [&str; 10] = ["meat", "milk", "grass", "beer", "tallow", "hard_soap", "cloth", "timber", "coal", "food_kept"];

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let arg = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
    let seed: u64 = arg("--seed").map_or(1, |s| s.parse().expect("a seed"));
    let start = arg("--start").unwrap_or_else(|| "settled".into());
    let end: i64 = arg("--end-year").map_or(1900, |s| s.parse().expect("a year"));
    let every: i64 = arg("--every").map_or(10, |s| s.parse().expect("years"));
    // every year printed to `--first` (the first ten years' reading)
    let first: i64 = arg("--first").map_or(1760, |s| s.parse().expect("a year"));
    // `--lands FROM`: from that year on, a line a year of the squares each sector holds, the town ground and the grain made
    let lands_from: i64 = arg("--lands").map_or(i64::MAX, |s| s.parse().expect("a year"));
    let mut P = report::params(seed, &start, Some(end)).expect("the planet");
    // `--density D`: the half start's old country at D people a km2 of its open land (`start.density`)
    if let Some(d) = arg("--density") {
        P.start.density = d.parse().expect("people a km2");
    }
    // the half start's old country: its open land, as `landfall::halve` cuts it
    let old_mask = if P.start.half && !P.start.landfall {
        let mut world = isostate_core::landcells::generate_land(P.seed, P.W, P.H, P.n_towns, &P.land);
        let (old, share) = isostate_core::landfall::halve(&mut world);
        let n = isostate_core::landfall::half_people(&P, &old, share);
        println!("old country: {} open squares of 4 km2, {n:.0} people at {:.1} a km2", old.iter().filter(|&&o| o).count(), P.start.density);
        old
    } else {
        Vec::new()
    };
    let old_cells = if old_mask.is_empty() { f64::NAN } else { old_mask.iter().filter(|&&o| o).count() as f64 };
    if let Some(n) = arg("--people") {
        let n: f64 = n.parse().expect("people");
        if P.start.landfall {
            P.start.people = n;
        } else {
            P.pop0 = n.round() as i64;
        }
    }
    // `--set name=value`, as often as wanted: a trial with a rule's number changed
    for (i, a) in args.iter().enumerate() {
        if a == "--set" {
            let kv = args.get(i + 1).expect("--set name=value");
            let (k, v) = kv.split_once('=').expect("--set name=value");
            P = isostate_core::params::set_field(&P, k, &isostate_core::params::parse_value(v)).unwrap_or_else(|e| panic!("{e}"));
            println!("set {k} = {v}");
        }
    }
    let mut sim = sim::try_start(&P, Rules::Game.content()).expect("a start");
    let C = sim.content.clone();
    let farm = C.sector_name.iter().position(|n| n == "farm").expect("a farm sector");
    let grain = C.sector_good[farm];
    let land_cells = sim.st.world.land.iter().filter(|&&l| l).count() as f64;
    println!("planet {seed}, {start}, {} people in 1750 on {land_cells} land squares of 4 km2", P.pop0);
    println!(
        "{:>5} {:>9} {:>6} {:>7} {:>6} {:>7} {:>6} {:>6} {:>6} {:>7} {:>7} {:>7} {:>5} {:>5} {:>6} {:>6} {:>5} {:>6} {:>6} {:>5} {:>5} {:>5} {:>5} {:>5} {:>5} {:>5} {:>5} {:>5} {:>5} {:>5} {:>5} {:>7} {:>7} {:>5} {:>6} {:>7} {:>6}",
        "year", "people", "a km2", "living", "allen", "wage/gr", "wk/hd", "farm%", "land%", "make/hd", "L/sq", "farmsq", "bu/ac", "ac/hd", "food%", "rwage", "hungr", "wage", "school", "kids", "bth/k", "dth/k", "life", "spd/w", "inc/w", "div/w", "mer/w", "new/w", "goods", "secs", "towns", "largst", "old/km2", "new%", "linked", "works", "toll/k"
    );
    let mut slowest = (0.0f64, 0i64);
    let mut hungry_total = 0usize;
    // the baskets' lines, kept to print after the year's table
    let mut lines: Vec<String> = Vec::new();
    while sim.year <= end {
        let (mut fo, mut fl, mut fa, mut emp, mut ag) = (0.0, 0.0, 0.0, 0.0, 0.0);
        let mut hungry = 0;
        // a year's sums, weighted by the towns' people: the floors by need, the
        // baskets by item, grain's price, the wage
        let mut sums = basket::Sums::default();
        let mut w_pop = 0.0;
        // the prices of the basket's goods over grain's, weighted by the people of the towns that price them
        let mut rel = vec![(0.0, 0.0); WATCH.len()];
        let t0 = std::time::Instant::now();
        for month in 0..12 {
            sim::run_month(&mut sim, month).expect("a month");
            let st = &sim.st;
            hungry += (st.engel.meals.month.hungry > 0.0) as usize;
            sums.add_month(st, &C, &sim.params);
            let offered = isostate_core::prices::offered(st);
            for t in 0..st.pop.len() {
                let n = st.pop[t];
                let pg = offered.row(t)[grain];
                if !(n > 0.0) || !st.town_active.get(t).copied().unwrap_or(true) || !pg.is_finite() {
                    continue;
                }
                for (k, name) in WATCH.iter().enumerate() {
                    if let Some(&g) = C.good_index.get(*name) {
                        let p = offered.row(t)[g];
                        if p.is_finite() {
                            rel[k].0 += n * p / pg;
                            rel[k].1 += n;
                        }
                    }
                }
                w_pop += n;
            }
            for u in 0..st.ex_sector.len().min(st.ex_out.len()).min(st.ex_labor.len()) {
                if st.ex_sector[u] == farm {
                    fo += isostate_core::content::made(&C.sector_outputs[farm], st.ex_out[u]).filter(|&(g, _)| g == grain).map(|(_, q)| q).sum::<f64>();
                    fl += st.ex_labor[u];
                    fa += st.ex_lam[u];
                }
            }
            let ms = &st.month_stats;
            emp += ms.employment.iter().sum::<f64>();
            ag += ms.ex_labor_by_sector.iter().zip(&C.sector_digs).filter_map(|(&h, &d)| (!d).then_some(h)).sum::<f64>();
        }
        hungry_total += hungry;
        let year = sim.year;
        if year >= lands_from {
            let st = &sim.st;
            let rows: Vec<String> = (0..C.NS.min(st.lam.rows)).map(|s| (C.sector_name[s].clone(), (0..st.N).map(|c| st.lam[(s, c)]).sum::<f64>())).filter(|(_, v)| *v > 0.5).map(|(n, v)| format!("{n} {v:.0}")).collect();
            let urban = st.urban.iter().filter(|&&u| u).count();
            println!("lands {year}: {} | town squares {urban} | grain made {:.0} | pop {:.0}", rows.join(", "), (0..st.T_max).map(|t| st.town_prod_year[(t, grain)]).sum::<f64>(), st.pop.iter().sum::<f64>());
        }
        // the dearth's toll, as `ages::year` takes it: deaths a head in a complete dearth times the
        // worst month's depth, over the towns' people (read before the year's end clears it)
        let toll: f64 = (0..sim.st.pop.len())
            .filter(|&t| sim.st.town_active.get(t).copied().unwrap_or(false))
            .map(|t| sim.params.people.dearth * isostate_core::peopling::town_dearth(&sim.st, &sim.params, t) * sim.st.pop[t])
            .sum();
        sim::end_year(&mut sim);
        // (by the clock: the core works part of a year on threads of its own, `threads`)
        let secs = t0.elapsed().as_secs_f64();
        if secs > slowest.0 {
            slowest = (secs, year);
        }
        let st = &sim.st;
        let t1 = sim.t;
        let mean = |name: &str| {
            let v = st.series.get(name);
            let y: Vec<f64> = v[t1.saturating_sub(12)..t1.min(v.len())].iter().copied().filter(|x| x.is_finite()).collect();
            if y.is_empty() { f64::NAN } else { y.iter().sum::<f64>() / y.len() as f64 }
        };
        let pop = mean("pop");
        let last = |name: &str| st.series.get(name).get(t1.wrapping_sub(1)).copied().unwrap_or(f64::NAN);
        // the books' year: what the hands received over the wage bill
        let inc_w = st.acct.years.last().map_or(f64::NAN, |y| y.to_households / y.wage_bill);
        // and its parts past pay: the works' dividends, the merchants', the new money and the fund
        let part = |f: fn(&isostate_core::accounts::IslandYear) -> f64| st.acct.years.last().map_or(f64::NAN, |y| f(y) / y.wage_bill);
        let mut is_made = vec![false; C.G];
        for f in (0..st.f_alive.len()).filter(|&f| st.f_alive[f] && st.f_K[f] > 0.0) {
            for &(g, _) in &C.method_outputs[st.method(f)] {
                is_made[g] = true;
            }
        }
        let made = is_made.iter().filter(|&&m| m).count();
        // the towns, the largest, the old country's people and the new land's share of them
        let active: Vec<usize> = (0..st.pop.len().min(st.town_active.len())).filter(|&t| st.town_active[t] && st.pop[t] > 0.0).collect();
        let largest = active.iter().map(|&t| st.pop[t]).fold(0.0, f64::max);
        let all_pop: f64 = active.iter().map(|&t| st.pop[t]).sum();
        let old_pop: f64 = if old_mask.is_empty() { all_pop } else { active.iter().filter(|&&t| old_mask.get(st.town_node[t]).copied().unwrap_or(false)).map(|&t| st.pop[t]).sum() };
        let works: f64 = (0..st.F_count).filter(|&f| st.f_alive[f]).map(|f| st.shops(f)).sum();
        let linked = mean(isostate_core::observer::wage_series(&sim.params, &st.series));
        if (year - 1750) % every == 0 || year == end || year <= first {
            // the baskets in rations of grain a head a month, and Allen's welfare ratio: a hand's
            // pay for a year over three baskets and 5% for rent, a family's (FAMILY)
            let gr = |v: f64| sums.rations(v);
            let floors: f64 = sums.floors.iter().sum();
            let mut line = format!(
                "{year} floors {:.3} [{}] | bare {:.3} [{}] | respectable {:.3} [{}] | Allen: bare {:.2}, respectable {:.2}; floors as a family's {:.2} | a head: living {:.2}",
                gr(floors),
                (0..C.S).filter(|&s| sums.floors[s] > 0.0).map(|s| format!("{} {:.3}", C.service_name[s], gr(sums.floors[s]))).collect::<Vec<_>>().join(", "),
                gr(sums.bare.iter().sum()),
                basket::BARE.iter().zip(&sums.bare).map(|(it, &v)| format!("{} {:.3}", it.what, gr(v))).collect::<Vec<_>>().join(", "),
                gr(sums.respectable.iter().sum()),
                basket::RESPECTABLE.iter().zip(&sums.respectable).map(|(it, &v)| format!("{} {:.3}", it.what, gr(v))).collect::<Vec<_>>().join(", "),
                sums.bare_ratio(),
                sums.respectable_ratio(),
                sums.wage / (3.0 * floors),
                mean("real_income"),
            );
            line.push_str(&format!(" | wage {:.2} rations", sums.rations(sums.wage)));
            line.push_str(" | over grain: ");
            line.push_str(&WATCH.iter().zip(&rel).map(|(n, &(a, b))| if b > 0.0 { format!("{n} {:.2} ({:.0}%)", a / b, 100.0 * b / w_pop) } else { format!("{n} -") }).collect::<Vec<_>>().join(", "));
            // the market's price over the reckoning's cost to make or bring, the year's, by the towns' people
            if let Some(y) = isostate_core::reckoning::last(st) {
                line.push_str(" | market over reckoned: ");
                let parts: Vec<String> = WATCH.iter().filter_map(|name| {
                    let &g = C.good_index.get(*name)?;
                    let (mut a, mut b) = (0.0, 0.0);
                    for t in 0..st.pop.len() {
                        let (p, n) = (st.price[(t, g)], st.pop[t]);
                        if let Some(r) = y.at(C.G, t, g).filter(|r| *r > 0.0 && p.is_finite() && n > 0.0) {
                            a += n * p / r;
                            b += n;
                        }
                    }
                    (b > 0.0).then(|| format!("{name} {:.2}", a / b))
                }).collect();
                line.push_str(&parts.join(", "));
            }
            line.push_str(" | made: ");
            line.push_str(&WATCH.iter().filter(|n| C.good_index.get(**n).is_some_and(|&g| is_made[g])).copied().collect::<Vec<_>>().join(" "));
            lines.push(line);
            println!(
                "{:>5} {:>9.0} {:>6.1} {:>7.2} {:>6.2} {:>7.2} {:>6.3} {:>6.1} {:>6.1} {:>7.1} {:>7.1} {:>7.0} {:>5.1} {:>5.1} {:>6.1} {:>6.2} {:>5} {:>6.2} {:>6.1} {:>5.2} {:>5.1} {:>5.1} {:>5.1} {:>5.2} {:>5.2} {:>5.2} {:>5.2} {:>5.2} {:>5} {:>5.2} {:>5} {:>7.0} {:>7.1} {:>5.1} {:>6.2} {:>7.0} {:>6.2}",
                year,
                pop,
                pop / (4.0 * land_cells),
                mean("real_income"),
                sums.bare_ratio(),
                mean("wage") / (mean("price_grain") * C.subsistence[0]),
                emp / 12.0 / pop,
                100.0 * fl / emp,
                100.0 * ag / emp,
                fo / fl.max(1e-9),
                fl / fa.max(1e-9),
                fa / 12.0,
                fo * GRAIN_KG / BUSHEL_KG / (fa / 12.0 * SQUARE_ACRES).max(1e-9),
                fa * SQUARE_ACRES / fl.max(1e-9),
                100.0 * mean("budget_food"),
                mean("real_wage"),
                hungry,
                mean("wage"),
                last("ages_school"),
                last("ages_children"),
                mean("ages_births_k"),
                mean("ages_deaths_k"),
                mean("ages_life"),
                part(|y| y.spend_households + y.rent_town),
                inc_w,
                part(|y| y.div_households),
                part(|y| y.merchants_div),
                part(|y| y.issue + y.fund_div),
                made,
                secs,
                active.len(),
                largest,
                old_pop / (4.0 * old_cells),
                100.0 * (1.0 - old_pop / all_pop.max(1e-9)),
                linked,
                works,
                1000.0 * toll / all_pop.max(1e-9),
            );
        }
    }
    println!("hungry months in all: {hungry_total}; slowest year {} at {:.2} s by the clock", slowest.1, slowest.0);
    println!("the baskets, rations of grain a head a month (Allen's: a man's a year over twelve); Allen's welfare ratio, a hand's year over a family's baskets:");
    for l in &lines {
        println!("{l}");
    }
}
