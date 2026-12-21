//! What the game makes, and when, good by good: a history played to its end
//! with each good's decade written as a row (never-made, 21 December 2026;
//! docs/designs/made-when.md).
//!
//!     cargo run --profile work -p isostate-core --example made_when -- \
//!         --seed 7 --start half --to 2050 --out DIR [--at 1900,1950,2000]
//!
//! It writes into DIR:
//!
//! - `goods.tsv`: one row a good and decade. The year the good's idea is
//!   found (the first of its methods' ideas, or `land` for a good the ground
//!   gives, or `start` for one known in 1750); the year the first works named
//!   for it was founded; made, sold and held that decade (made and sold
//!   summed over the decade's years, held at its last); its price that last
//!   year at the cheapest town that has one, the dearest, and the mean by
//!   people, beside the mean wage by people; how many towns have no price for
//!   it (held at the ceiling, `prices::hold_unpriced`), and how many have one
//!   that nobody has ever bought at there; the works named for it standing at
//!   the decade's end, and those of them that made nothing in the ten years
//!   before it (founded ten years before or more).
//! - `works-YEAR.tsv` for each year of `--at`: every works standing, what it
//!   makes, when it last made anything, what its founder reckoned it would
//!   sell at (`Reason::pout`) beside the price now, what it holds (hands,
//!   plant on order, money), and the goods of its inputs and plant that have
//!   no price in its town or were made nowhere on the island that year.
//! - `ways.tsv`: each method, the year its idea came, its inputs and plant,
//!   the works ever founded on it and all they made; and each land sector,
//!   its outputs and how much of it was worked in the last year.
//!
//! `--ground` writes `ways.tsv` as the start has it and plays no history.
//!
//! It changes nothing: it reads the state between months.
#![allow(non_snake_case)]
use std::io::Write;

use isostate_core::content::Begins;
use isostate_core::params::Rules;
use isostate_core::prices::{has_price, UNIT_CRUMB};
use isostate_core::save::{Game, Switches};
use isostate_core::sim;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let arg = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
    let seed: u64 = arg("--seed").map_or(7, |s| s.parse().expect("a seed"));
    let start = arg("--start").unwrap_or_else(|| "half".into());
    let to: i64 = arg("--to").map_or(2050, |s| s.parse().expect("a year"));
    let at: Vec<i64> = arg("--at").map_or_else(|| vec![1900, 1950, 2000], |s| s.split(',').map(|y| y.parse().expect("a year")).collect());
    let out = std::path::PathBuf::from(arg("--out").expect("--out DIR"));
    std::fs::create_dir_all(&out).expect("the folder");
    let g = Game::begin_with(Rules::Game, seed, 0, to, &start, Switches::default(), &Default::default()).expect("a start");
    let mut sim = g.sim;
    sim.st.watch_markets = true;
    let G = sim.content.G;
    let M = sim.content.M;
    // each method's idea, by name (as `edits.rs` finds it)
    let idea_of: Vec<Option<usize>> = (0..M)
        .map(|m| (0..sim.content.NT).find(|&t| sim.content.tech_kind[t] == "method" && sim.content.tech_name[t] == sim.content.method_name[m]))
        .collect();
    if args.iter().any(|a| a == "--ground") {
        // the ways and the ground as the start has them, and no history
        write_ways(&out, &sim, &idea_of, &vec![0.0; M]);
        let (st, C) = (&sim.st, &sim.content);
        for (what, r) in [("ground", isostate_core::can_make::region(st, C)), ("known at the start", isostate_core::can_make::region_known(st, C))] {
            let roots: Vec<String> = r.roots.iter().map(|x| format!("{} {}", C.good_name[x.good], x.opens.len())).collect();
            println!("planet {seed}, {what}: {} of {} goods; roots: {}", r.count, C.G, roots.join(", "));
            if what == "ground" {
                let mut f = std::io::BufWriter::new(std::fs::File::create(out.join("roots.tsv")).expect("roots"));
                writeln!(f, "root\tsectors\tcount\topens").unwrap();
                for x in &r.roots {
                    let s: Vec<&str> = x.sectors.iter().map(|&s| C.sector_name[s].as_str()).collect();
                    let o: Vec<&str> = x.opens.iter().map(|&g| C.good_name[g].as_str()).collect();
                    writeln!(f, "{}\t{}\t{}\t{}", C.good_name[x.good], s.join(","), x.opens.len(), o.join(",")).unwrap();
                }
            }
        }
        return;
    }
    let T = sim.st.price.rows;
    let mut ever_sold = vec![false; T * G];
    let mut last_made: Vec<i64> = Vec::new();
    let mut prev_acc: Vec<f64> = Vec::new();
    let mut made_dec = vec![0.0; G];
    let mut sold_dec = vec![0.0; G];
    let mut by_method = vec![0.0; M];
    let mut goods = std::io::BufWriter::new(std::fs::File::create(out.join("goods.tsv")).expect("goods.tsv"));
    writeln!(goods, "good\tlabel\tdecade\tidea\tfirst_works\tmade\tsold\theld\tp_min\tp_max\tp_mean\twage\tbase\tunpriced_towns\tnever_traded_towns\ttowns\tworks\tidle10\topens_dear").unwrap();
    while sim.year <= to {
        let year = sim.year;
        for month in 0..12 {
            sim::run_month(&mut sim, month).expect("a month");
            let st = &sim.st;
            let n = st.F_count.min(st.f_alive.len()).min(st.f_steps.len());
            if last_made.len() < n {
                last_made.resize(n, i64::MIN);
                prev_acc.resize(n, 0.0);
            }
            for f in 0..n {
                let acc = st.f_out_acc[f];
                // (a review in the month sets the sum back to nought)
                let made = if acc >= prev_acc[f] { acc - prev_acc[f] } else { acc };
                if st.f_alive[f] && made > 1e-9 {
                    last_made[f] = year;
                    by_method[st.method(f)] += made;
                }
                prev_acc[f] = acc;
            }
            if st.month_sold.rows == T {
                for t in 0..T {
                    for g in 0..G {
                        let s = st.month_sold[(t, g)];
                        sold_dec[g] += s;
                        if s > UNIT_CRUMB {
                            ever_sold[t * G + g] = true;
                        }
                    }
                }
            }
        }
        sim::end_year(&mut sim);
        let st = &sim.st;
        let C = &sim.content;
        for (f, p) in prev_acc.iter_mut().enumerate() {
            *p = st.f_out_acc[f];
        }
        for g in 0..G {
            made_dec[g] += (0..st.T_max).map(|t| st.town_prod_year[(t, g)]).sum::<f64>();
        }
        let active: Vec<usize> = (0..st.town_active.len()).filter(|&t| st.town_active[t]).collect();
        let n = st.F_count.min(st.f_alive.len()).min(st.f_steps.len());
        if year % 10 == 9 || year == to {
            let wage_pop: f64 = active.iter().map(|&t| st.pop[t]).sum::<f64>().max(1e-9);
            let wage = active.iter().map(|&t| st.wbar.get(t).copied().unwrap_or(0.0) * st.pop[t]).sum::<f64>() / wage_pop;
            let mut works = vec![0usize; G];
            let mut idle = vec![0usize; G];
            for f in (0..n).filter(|&f| st.f_alive[f]) {
                let o = st.output(C, f);
                works[o] += 1;
                if st.f_born[f] <= year - 10 && last_made[f] <= year - 10 {
                    idle[o] += 1;
                }
            }
            for g in 0..G {
                let idea = idea_year(st, C, &idea_of, g);
                let first = (0..n).filter(|&f| st.output(C, f) == g).map(|f| st.f_born[f]).min().map_or(String::new(), |y| y.to_string());
                let held: f64 = active.iter().map(|&t| st.inv[(t, g)]).sum();
                let priced: Vec<usize> = active.iter().copied().filter(|&t| has_price(st, t, g)).collect();
                let pb = |t: usize| if st.pbar.rows == st.T_max { st.pbar[(t, g)] } else { st.price[(t, g)] };
                let (lo, hi) = priced.iter().map(|&t| pb(t)).fold((f64::INFINITY, 0.0f64), |(a, b), p| (a.min(p), b.max(p)));
                let pp: f64 = priced.iter().map(|&t| st.pop[t]).sum();
                let mean = if pp > 0.0 { priced.iter().map(|&t| pb(t) * st.pop[t]).sum::<f64>() / pp } else { f64::NAN };
                let never = priced.iter().filter(|&&t| !ever_sold[t * G + g]).count();
                writeln!(
                    goods,
                    "{}\t{}\t{}\t{idea}\t{first}\t{:.4}\t{:.4}\t{held:.4}\t{}\t{}\t{mean:.4}\t{wage:.4}\t{:.4}\t{}\t{never}\t{}\t{}\t{}\t{}",
                    C.good_name[g],
                    C.good_label[g],
                    year - year % 10,
                    made_dec[g],
                    sold_dec[g],
                    if lo.is_finite() { format!("{lo:.4}") } else { String::new() },
                    if priced.is_empty() { String::new() } else { format!("{hi:.4}") },
                    C.base_price[g],
                    active.len() - priced.len(),
                    active.len(),
                    works[g],
                    idle[g],
                    C.opens_dear[g] as u8,
                )
                .unwrap();
            }
            goods.flush().unwrap();
            made_dec.iter_mut().for_each(|x| *x = 0.0);
            sold_dec.iter_mut().for_each(|x| *x = 0.0);
        }
        if at.contains(&year) {
            write_works(&out, st, C, year, &last_made);
        }
        let alive = (0..n).filter(|&f| st.f_alive[f]).count();
        println!("{year}: {} towns, {alive} works", active.len());
    }
    write_ways(&out, &sim, &idea_of, &by_method);
}

/// The year good `g`'s first idea came: its earliest method's, `land` for a
/// good the ground gives, `start` for one that begins with the run and has a
/// method known from it, or empty while none has come.
fn idea_year(st: &isostate_core::state::State, C: &isostate_core::content::Content, idea_of: &[Option<usize>], g: usize) -> String {
    if (0..C.NS).any(|s| C.sector_outputs[s].iter().any(|&(o, _)| o == g)) {
        return "land".into();
    }
    let mut best: Option<i64> = None;
    for m in (0..C.M).filter(|&m| C.method_outputs[m].iter().any(|&(o, y)| o == g && y > 0.0)) {
        if let Some(t) = idea_of[m] {
            if st.tech_year[t] >= 0 {
                best = Some(best.map_or(st.tech_year[t], |b: i64| b.min(st.tech_year[t])));
            }
        }
    }
    let begun = match C.good_begins[g] {
        Begins::Start => true,
        Begins::Idea(t) => st.tech_year[t] >= 0,
    };
    match best {
        Some(y) if y < C.start_year => "start".into(),
        Some(y) if begun => y.to_string(),
        Some(y) => format!("{y}*"),
        None => String::new(),
    }
}

fn write_works(out: &std::path::Path, st: &isostate_core::state::State, C: &isostate_core::content::Content, year: i64, last_made: &[i64]) {
    let mut w = std::io::BufWriter::new(std::fs::File::create(out.join(format!("works-{year}.tsv"))).expect("works"));
    writeln!(w, "works\tgood\tmethod\ttown\tborn\tlast_made\tidle\tkind\tpout\tprice\tpriced\tbase\twage\tK\tshops\torder_K\tcash\thands\tlacks").unwrap();
    let made: Vec<f64> = (0..C.G).map(|g| (0..st.T_max).map(|t| st.town_prod_year[(t, g)]).sum()).collect();
    for f in (0..st.F_count.min(st.f_alive.len()).min(st.f_steps.len())).filter(|&f| st.f_alive[f]) {
        let (t, m) = (st.f_town[f], st.method(f));
        let o = C.method_out[m];
        let lm = last_made.get(f).copied().unwrap_or(i64::MIN);
        let idle = if lm == i64::MIN { year - st.f_born[f] + 1 } else { year - lm };
        let mut lacks = Vec::new();
        for x in 0..C.G {
            let need_in = C.m_in[(m, x)] > 0.0;
            let need_cap = C.m_cap[(m, x)] > 0.0;
            if !(need_in || need_cap) {
                continue;
            }
            let side = if need_in { "in" } else { "plant" };
            if !has_price(st, t, x) {
                lacks.push(format!("{}:{side}:unpriced", C.good_name[x]));
            } else if made[x] <= UNIT_CRUMB && st.inv[(t, x)] <= UNIT_CRUMB {
                lacks.push(format!("{}:{side}:none", C.good_name[x]));
            }
        }
        let r = &st.f_reason[f];
        writeln!(
            w,
            "{f}\t{}\t{}\t{t}\t{}\t{}\t{idle}\t{}\t{:.4}\t{:.4}\t{}\t{:.4}\t{:.4}\t{:.4}\t{:.2}\t{:.4}\t{:.4}\t{:.4}\t{}",
            C.good_name[o],
            C.method_name[m],
            st.f_born[f],
            if lm == i64::MIN { String::new() } else { lm.to_string() },
            r.kind,
            r.pout,
            st.price[(t, o)],
            has_price(st, t, o) as u8,
            C.base_price[o],
            st.wbar.get(t).copied().unwrap_or(0.0),
            st.f_K[f],
            st.shops(f),
            st.f_order_K[f],
            st.f_cash[f],
            st.f_labor[f],
            lacks.join(","),
        )
        .unwrap();
    }
}

fn write_ways(out: &std::path::Path, sim: &sim::Sim, idea_of: &[Option<usize>], by_method: &[f64]) {
    let (st, C) = (&sim.st, &sim.content);
    let mut w = std::io::BufWriter::new(std::fs::File::create(out.join("ways.tsv")).expect("ways"));
    writeln!(w, "kind\tname\toutputs\tidea_year\tinputs\tplant\tworks_ever\tworks_now\tmade_all").unwrap();
    let n = st.F_count.min(st.f_alive.len()).min(st.f_steps.len());
    for m in 0..C.M {
        let outs: Vec<String> = C.method_outputs[m].iter().map(|&(o, y)| format!("{}:{y:.3}", C.good_name[o])).collect();
        let ins: Vec<String> = (0..C.G).filter(|&x| C.m_in[(m, x)] > 0.0).map(|x| format!("{}:{:.4}", C.good_name[x], C.m_in[(m, x)])).collect();
        let cap: Vec<String> = (0..C.G).filter(|&x| C.m_cap[(m, x)] > 0.0).map(|x| C.good_name[x].clone()).collect();
        let idea = idea_of[m].map_or("?".to_string(), |t| if st.tech_year[t] >= 0 { st.tech_year[t].to_string() } else { String::new() });
        let ever = (0..n).filter(|&f| st.method(f) == m).count();
        let now = (0..n).filter(|&f| st.f_alive[f] && st.method(f) == m).count();
        let heat = if C.m_heat[m] > 0.0 { ",heat" } else { "" };
        writeln!(w, "method\t{}\t{}\t{idea}\t{}{heat}\t{}\t{ever}\t{now}\t{:.4}", C.method_name[m], outs.join(","), ins.join(","), cap.join(","), by_method[m]).unwrap();
    }
    // each sector's ground: the squares whose field has any, those of them a
    // survey has proved (`MarketNews::proved`), and those ever worked
    let fields = isostate_core::land::sector_fields(st, C);
    writeln!(w, "kind\tname\toutputs\tfield\tground_cells\tproved_cells\tworked_ever\tunits_now\tmade_last_year").unwrap();
    for s in 0..C.NS {
        let outs: Vec<String> = C.sector_outputs[s].iter().map(|&(o, y)| format!("{}:{y:.3}", C.good_name[o])).collect();
        // (the units' tables may stand at different lengths after a year's end)
        let nu = st.ex_sector.len().min(st.ex_lam.len()).min(st.ex_out.len());
        let units = (0..nu).filter(|&u| st.ex_sector[u] == s && st.ex_lam[u] > 0.0).count();
        let made: f64 = (0..nu).filter(|&u| st.ex_sector[u] == s).map(|u| st.ex_out[u]).sum();
        let ground: Vec<usize> = (0..st.N).filter(|&c| fields[s].get(c).copied().unwrap_or(0.0) > 0.0).collect();
        let row = st.mine_sectors.iter().position(|&x| x == s);
        let (proved, worked) = match row {
            Some(r) => (
                st.market_news.as_ref().map_or(String::new(), |n| ground.iter().filter(|&&c| n.proved(r, c)).count().to_string()),
                (0..st.N).filter(|&c| st.mine_opened.get(r * st.N + c).copied().unwrap_or(0) > 0 || st.mine_left.get(r * st.N + c).copied().unwrap_or(0) > 0).count().to_string(),
            ),
            None => ("-".into(), "-".into()),
        };
        writeln!(w, "sector\t{}\t{}\t{}\t{}\t{proved}\t{worked}\t{units}\t{made:.4}", C.sector_name[s], outs.join(","), C.sector_field[s], ground.len()).unwrap();
    }
}
