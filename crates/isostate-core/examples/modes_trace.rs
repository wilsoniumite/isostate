//! Why history's freight costs move the colony (docs/rules/modes.md, "Why
//! the colony moves"): the gate's eight areas from one start, each under
//! two or more sets of rules side by side, and for each:
//!
//! - a line a year at the marks: people, towns, the settlers of the year,
//!   the towns that went hungry, and the coasting trade's share of the ton-km;
//! - a line for every town and year whose worst month's food fell under the
//!   famine line (`facts::FAMINE_LINE`, 0.82 of need), as `people::growth`
//!   tells it (a town more than two years old), with what its grain did in
//!   that month: the district's harvest, the grain's price and the merchants'
//!   stock a head, the grain made in the town that year a head, the wage, and
//!   where grain was cheapest landed from another town (its price there plus
//!   the freight and handling the trade between towns charges) and the stock
//!   a head it had.
//!
//!     cargo run --profile work -p isostate-core --example modes_trace -- [--start settled|landfall] [--end-year 2050] [--only SEED] [--arm NAME:key=value,key=value ...] [--marks 10]
//!
//! With no `--arm` the arms are `off` (the game's rules) and `on`
//! (`carting.sourced=true`). Each `--arm` lays its settings over the game's
//! rules by name, as the sweep's `--set` does. Nothing here draws a random
//! number of the run's or changes its state.
#![allow(non_snake_case)]
use std::fmt::Write as _;

use isostate_core::*;

/// One town's month, kept until the year's end.
#[derive(Clone, Copy, Default)]
struct M {
    food: f64,
    harvest: f64,
    price: f64,
    stock: f64,
    wage: f64,
    landed: f64,
    from: usize,
    from_stock: f64,
    income: f64,
    cash: f64,
    work: f64,
}

struct Out {
    towns: String,
    years: String,
    hungry: String,
    famine_years: Vec<i64>,
}

fn area(seed: u64, words: &str, start: &str, end: i64, arm: &(String, Vec<(String, String)>), every: i64) -> Out {
    let mut P = default_params();
    landfall::set_start(&mut P, start).unwrap();
    P.seed = seed;
    P.n_families = 6;
    P.end_year = Some(end);
    if !words.is_empty() {
        island::Island::parse(words).unwrap().set(&mut P).unwrap();
    }
    for (k, v) in &arm.1 {
        P = sweep::set_field(&P, k, &sweep::parse_value(v)).unwrap_or_else(|e| panic!("{k}={v}: {e}"));
    }
    let name = &arm.0;
    let mut months: Vec<Vec<M>> = Vec::new();
    let mut years = String::new();
    let mut towns = String::new();
    let mut hungry = String::new();
    let mut famine_years = Vec::new();
    let res = edits::play_noting(&P, default_content(), &[], |sim, month| {
        let st = &sim.st;
        let C = &sim.content;
        let g = C.gi("grain");
        let T = st.T_max;
        match month {
            Some(m) => {
                if m == 0 {
                    months = vec![Vec::new(); T];
                }
                months.resize(T, Vec::new());
                for t in 0..T {
                    if !st.town_active[t] {
                        months[t].push(M { food: 9.0, ..M::default() });
                        continue;
                    }
                    let pop = st.pop[t].max(1.0);
                    let (mut landed, mut from, mut from_stock) = (f64::INFINITY, t, 0.0);
                    for j in (0..T).filter(|&j| j != t && st.town_active[j]) {
                        let c = st.town_cost[(j, t)];
                        if !c.is_finite() {
                            continue;
                        }
                        let p = st.price[(j, g)];
                        let l = p + carriage::freight_at(st, &sim.params, j) * C.weight[g] * c + sim.params.handling * p;
                        if l < landed {
                            landed = l;
                            from = j;
                            from_stock = st.inv[(j, g)] / st.pop[j].max(1.0);
                        }
                    }
                    months[t].push(M {
                        food: st.food_ratio[t],
                        harvest: st.harvest_town_now.get(t).copied().unwrap_or(f64::NAN),
                        price: st.price[(t, g)],
                        stock: st.inv[(t, g)] / pop,
                        wage: st.wage[t],
                        landed,
                        from,
                        from_stock,
                        income: st.hh_income_prev[t] / pop,
                        cash: st.hh_cash[t] / pop,
                        work: (st.ag_labor[t] + st.ind_labor[t]) / pop,
                    });
                }
            }
            None => {
                let y = sim.year - 1;
                let mut n_hungry = 0;
                for t in 0..T.min(months.len()) {
                    let ms = &months[t];
                    if ms.len() < 12 {
                        continue;
                    }
                    let (k, worst) = ms.iter().enumerate().fold((0, 9.0), |a, (k, m)| if m.food < a.1 { (k, m.food) } else { a });
                    if worst >= facts::FAMINE_LINE {
                        continue;
                    }
                    let told = st.town_founded[t] < y - 2;
                    n_hungry += told as usize;
                    let m = ms[k];
                    // the year's making, as sim::end_year keeps it
                    let made = if st.town_prod_year.rows > t { st.town_prod_year[(t, g)] } else { f64::NAN };
                    let short: Vec<String> = ms.iter().enumerate().filter(|(_, m)| m.food < facts::FAMINE_LINE).map(|(k, _)| (k + 1).to_string()).collect();
                    let n = st.town_node[t];
                    let _ = writeln!(
                        hungry,
                        "{seed:>3} {name:>8} {y} {t:>3} {:<14} {:>5} {:>8.0} {} {:>5.2} {:>2} {:<12} {:>5.2} {:>7.3} {:>7.3} {:>7.3} {:>6.3} {:>7.3} {:<14} {:>6.3} {:>6.3} {:>6.3} {:>6.3} {:>6.3} {}",
                        st.town_name[t],
                        st.town_founded[t],
                        st.pop[t],
                        if st.world.coast[n] { "coast" } else { "inland" },
                        worst,
                        k + 1,
                        short.join("+"),
                        m.harvest,
                        m.price,
                        m.stock,
                        made / st.pop[t].max(1.0),
                        m.wage,
                        m.landed,
                        if m.from != t { st.town_name[m.from].clone() } else { "-".into() },
                        m.from_stock,
                        m.income,
                        m.cash,
                        m.work,
                        st.y_ratio.get(t).copied().unwrap_or(f64::NAN),
                        if told { "news" } else { "young" },
                    );
                }
                if n_hungry > 0 {
                    famine_years.push(y);
                }
                if y % every == 0 || y == sim.end_year {
                    let pop: f64 = (0..T).filter(|&t| st.town_active[t]).map(|t| st.pop[t]).sum();
                    let towns = (0..T).filter(|&t| st.town_active[t]).count();
                    let came = st.immigration.years.iter().find(|&&(yy, _)| yy == y).map_or(0.0, |&(_, n)| n);
                    let sea = st.tf.years.iter().find(|t| t.year == y).map_or(f64::NAN, |t| {
                        let all: f64 = t.weight_squares.iter().sum();
                        if all > 0.0 { t.weight_squares[3] / all } else { f64::NAN }
                    });
                    // weighed by people over the active towns: baskets a head, the frontier's lift, the grain's price
                    let wavg = |f: &dyn Fn(usize) -> f64| -> f64 { (0..T).filter(|&t| st.town_active[t]).map(|t| st.pop[t] * f(t)).sum::<f64>() / pop.max(1.0) };
                    let yb = wavg(&|t| st.y_ratio.get(t).copied().unwrap_or(f64::NAN));
                    let lift = wavg(&|t| st.frontier.lifted.get(t).copied().unwrap_or(f64::NAN));
                    let free = wavg(&|t| st.frontier.free.get(t).copied().unwrap_or(f64::NAN));
                    let pg = wavg(&|t| st.price[(t, g)]);
                    let wage = wavg(&|t| st.wage[t]);
                    // the founding of towns (peopling::found_towns): the best district's carting
                    // saved over its wages, and how many districts pass `found_saving`
                    let cands = peopling::candidates(st, C, &sim.params);
                    let ratio = |c: &peopling::Candidate| if c.wages > 0.0 { c.saved / c.wages } else { 0.0 };
                    let best = cands.iter().map(ratio).fold(0.0, f64::max);
                    let pass = cands.iter().filter(|c| ratio(c) >= sim.params.people.found_saving).count();
                    let _ = writeln!(years, "{seed:>3} {name:>8} {y} {pop:>10.0} {towns:>3} {came:>8.0} {n_hungry:>3} {sea:>6.3} {yb:>6.3} {free:>6.3} {lift:>6.3} {pg:>7.4} {wage:>7.4} {best:>6.3} {pass:>2}");
                }
            }
        }
    });
    let sim = res.unwrap_or_else(|e| panic!("planet {seed} {name}: {e}"));
    // the towns at the run's end: founded, on the coast or inland, and people
    let st = &sim.st;
    for t in (0..st.T_max).filter(|&t| st.town_active[t]) {
        let n = st.town_node[t];
        let _ = writeln!(towns, "{seed:>3} {name:>8} {:>3} {:<14} {:>5} {:<6} {:>9.0}", t, st.town_name[t], st.town_founded[t], if st.world.coast[n] { "coast" } else { "inland" }, st.pop[t]);
    }
    Out { towns, years, hungry, famine_years }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut start = "landfall".to_string();
    let mut end = 2050;
    let mut only: Vec<u64> = Vec::new();
    let mut every = 10;
    let mut arms: Vec<(String, Vec<(String, String)>)> = Vec::new();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--start" => start = args[i + 1].clone(),
            "--end-year" => end = args[i + 1].parse().unwrap(),
            "--only" => only = args[i + 1].split(',').map(|s| s.parse().unwrap()).collect(),
            "--marks" => every = args[i + 1].parse().unwrap(),
            "--arm" => {
                let (name, rest) = args[i + 1].split_once(':').unwrap_or((&args[i + 1], ""));
                let kv = rest.split(',').filter(|s| !s.is_empty()).map(|s| {
                    let (k, v) = s.split_once('=').expect("key=value");
                    (k.to_string(), v.to_string())
                });
                arms.push((name.to_string(), kv.collect()));
            }
            a => panic!("unknown argument {a}"),
        }
        i += 2;
    }
    if arms.is_empty() {
        arms.push(("off".into(), Vec::new()));
        arms.push(("on".into(), vec![("carting.sourced".into(), "true".into())]));
    }
    let areas: Vec<(u64, &str, &str)> = globeland::GATE_AREAS.iter().copied().filter(|a| only.is_empty() || only.contains(&a.0)).collect();
    let jobs: Vec<(u64, &str, usize)> = areas.iter().flat_map(|&(s, w, _)| (0..arms.len()).map(move |a| (s, w, a))).collect();
    let outs: Vec<((u64, usize), Out)> = std::thread::scope(|sc| {
        let hs: Vec<_> = jobs
            .iter()
            .map(|&(seed, words, a)| {
                let (start, arm) = (start.clone(), arms[a].clone());
                ((seed, a), sc.spawn(move || area(seed, words, &start, end, &arm, every)))
            })
            .collect();
        hs.into_iter().map(|(k, h)| (k, h.join().unwrap())).collect()
    });
    println!("# start {start}, to {end}; arms: {}", arms.iter().map(|a| format!("{} [{}]", a.0, a.1.iter().map(|(k, v)| format!("{k}={v}")).collect::<Vec<_>>().join(", "))).collect::<Vec<_>>().join("; "));
    println!("\n## the marks: seed arm year people towns settlers hungry_towns sea_share baskets_a_head free_share births_lift price_grain wage (those five weighed by people) best_saved_over_wages districts_passing");
    for (_, o) in &outs {
        print!("{}", o.years);
    }
    println!("\n## hungry town-years: seed arm year town name founded people coast worst_food worst_month short_months harvest price_grain stock_a_head made_a_head wage landed_price cheapest_from its_stock_a_head income_a_head cash_a_head hands_a_head baskets_a_head");
    for (_, o) in &outs {
        print!("{}", o.hungry);
    }
    println!("\n## the towns at the end: seed arm town name founded coast people");
    for (_, o) in &outs {
        print!("{}", o.towns);
    }
    println!("\n## famine years (a town more than two years old under the line), by area and arm");
    for ((seed, a), o) in &outs {
        println!("{seed:>3} {:>8} {:>3} {:?}", arms[*a].0, o.famine_years.len(), o.famine_years);
    }
}
