//! Coal a colliery hand, taken apart: a line of CSV a year for one area, under
//! the game's rules with six families (docs/designs/pit-machines.md, "Coal a
//! colliery hand, traced").
//!
//!     cargo run --profile work -p isostate-core --example coal_hand -- SEED OUT.csv
//!         [--start settled|landfall] [--params FILE] [--set key=value]... [--end YEAR]
//!
//! A gate area's own settings (`globeland::GATE_AREAS`, planet 12's radius) are
//! laid as the sweep's `--seeds gate` lays them. Each month, for every
//! colliery the island has, it reads what the monthly loop gave it (`ex_out`,
//! its hands `ex_Lprev`) and what makes the one by the other: a colliery's
//! output is `A * f * work^(1 - alpha)` (alpha 0.3, the deposit's share), with
//! `A` the content's 28 times the town's tools, the land machines' lift and the
//! owners' boost; `f` the working's deposit (the richness of every cell it
//! leases, worn by what has been raised there); and its work its hands over
//! the hands an hour of work takes where machines hold part of it, and over
//! `1 + c` where its square is far from its town. So a colliery's coal a hand
//! is `A * f * hands^(-alpha) * (hands an hour * far)^(alpha - 1)`, and the
//! year's line gives each factor as a mean over the collieries weighted by
//! their output (geometric, so that the factors multiply to the whole but for
//! the spread among the collieries, which the last column carries).
//!
//! The columns: year; coal raised a month and the collieries' hands (both the
//! year's mean of months); coal a hand; the workings with a hand or more;
//! hands a working; then the factors: `A`, of it the tools and the land
//! machines' lift, the deposit `f`, the same deposit as it was before any of
//! it was dug (`f0`: so `f / f0` is what the digging has worn), hands an hour
//! of work, `1 + c`; the share of haul the machines hold at the collieries and
//! the cutter's quality (each weighted by output); coal's price over the wage
//! and the net price's share of the price (less carting and the machines'
//! goods), the island's means weighted by people; and the residual, coal a
//! hand over the product of its factors.
#![allow(non_snake_case)]
use isostate_core::*;
use isostate_globe::m;
use std::io::Write;

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let mut P = default_params();
    P.seed = a[0].parse().unwrap();
    P.n_families = 6;
    let out = a[1].clone();
    let mut i = 2;
    let mut sets: Vec<(String, String)> = Vec::new();
    let mut end = 2050;
    let mut params_file: Option<String> = None;
    let mut start: Option<String> = None;
    while i < a.len() {
        match a[i].as_str() {
            "--start" => start = Some(a[i + 1].clone()),
            "--params" => params_file = Some(a[i + 1].clone()),
            "--set" => {
                let (k, v) = a[i + 1].split_once('=').expect("--set key=value");
                sets.push((k.to_string(), v.to_string()));
            }
            "--end" => end = a[i + 1].parse().unwrap(),
            s => panic!("unknown {s}"),
        }
        i += 2;
    }
    if let Some(file) = &params_file {
        let text = std::fs::read_to_string(file).unwrap();
        let seed = P.seed;
        P = P.with_toml_overrides(&text).unwrap();
        P.seed = seed;
        P.n_families = 6;
    }
    if let Some(s) = &start {
        landfall::set_start(&mut P, s).unwrap();
    }
    for (k, v) in &sets {
        P = sweep::set_field(&P, k, &sweep::parse_value(v)).unwrap();
    }
    P.end_year = Some(end);
    for &(seed, words, _) in globeland::GATE_AREAS.iter() {
        if seed == P.seed && !words.is_empty() && P.land.enabled && P.land.globe.enabled {
            island::Island::parse(words).unwrap().set(&mut P).unwrap();
        }
    }
    P.check().unwrap();
    let mut sim = sim::start(&P, default_content());
    let C = sim.content.clone();
    let P = sim.params.clone();
    let s_coal = (0..C.NS).find(|&s| C.sector_name[s] == "coalmine").unwrap();
    let g_coal = C.gi("coal");
    let alpha = C.sector_alpha[s_coal];
    let cutter = C.tasks.uses.iter().position(|u| u.name == "cutter");
    let mut f = std::fs::File::create(&out).unwrap();
    writeln!(
        f,
        "year,coal,hands,coal_a_hand,workings,hands_a_working,A,tools,lift,f,f0,hands_an_hour,far,haul_held,q_cutter,price_in_wages,net_share,wage,price,residual,hands_geo,deposit_a_hand,leased,island,island_worn"
    )
    .unwrap();
    while sim.year <= sim.end_year {
        let year = sim.year;
        // sums over the year's months
        let (mut coal, mut hands) = (0.0, 0.0);
        let mut lg = [0.0f64; 9]; // output-weighted sums of logs: A, tools, lift, f, f0, hands_an_hour, far, (unused), hands
        let (mut wsum, mut held, mut qc) = (0.0, 0.0, 0.0);
        let (mut piw, mut net, mut wage, mut price, mut popw) = (0.0, 0.0, 0.0, 0.0, 0.0);
        let mut workings = 0.0;
        let (mut leased, mut island_x, mut island_w) = (0.0, 0.0, 0.0);
        for month in 0..12 {
            if let Err(e) = sim::run_month(&mut sim, month) {
                writeln!(f, "failed {year}-{month}: {e}").unwrap();
                return;
            }
            let st = &sim.st;
            let T = st.T_max;
            let N = st.N;
            let boost = families::land_boost(st, &C, &P);
            let far = far::read(st, &P);
            let r = mines::row(st, s_coal);
            let mut tfp: Vec<Option<(f64, f64)>> = vec![None; T];
            let mut n_at_work = 0.0;
            for u in 0..st.ex_cell.len() {
                if st.ex_sector[u] != s_coal {
                    continue;
                }
                let (t, c) = (st.ex_town[u], st.ex_cell[u]);
                let h = st.ex_Lprev[u];
                let y = st.ex_out.get(u).copied().unwrap_or(0.0);
                coal += y;
                hands += h;
                if h >= 1.0 {
                    n_at_work += 1.0;
                }
                if !(y > 0.0 && h > 0.0) {
                    continue;
                }
                let (mult, _) = *tfp[t].get_or_insert_with(|| {
                    let (m, bill) = econ::sector_tfp(st, &C, &P, s_coal, t, &st.price, &st.fill);
                    (m, bill.cost)
                });
                let A = C.sector_A[s_coal] * mult * boost.as_ref().map_or(1.0, |b| b[u]);
                let tools = st.tools_mult[t];
                let lift = mult / tools;
                let fu = st.ex_field[u];
                // the deposit before any of it was dug: the lease's cells at their own richness
                let f0 = match r {
                    Some(r) => {
                        let field = st.world.field(&C.sector_field[s_coal]).unwrap();
                        let (W, hy, hx) = (st.world.W, c / st.world.W, c % st.world.W);
                        let mut x = 0.0;
                        let mut xw = 0.0;
                        for &(cc, _) in st.mine_districts.get(&(r * N + c)).map_or(&[][..], |v| &v[..]) {
                            let (dy, dx) = ((cc / W) as f64 - hy as f64, (cc % W) as f64 - hx as f64);
                            let hxj = 1.0 / (1.0 + P.mines.haul * (dy * dy + dx * dx).sqrt());
                            let fc = field[cc];
                            let dug = st.mine_dug[(r, cc)];
                            let worn = if P.mines.reserve > 0.0 && fc > 0.0 && dug > 0.0 { fc / (1.0 + dug / (P.mines.reserve * fc)) } else { fc };
                            x += m::powf(fc * hxj, 1.0 / alpha);
                            xw += m::powf(worn * hxj, 1.0 / alpha);
                        }
                        // scaled to this year's f, so that the ratio is the wear alone
                        if xw > 0.0 { fu * m::powf(x / xw, alpha) } else { fu }
                    }
                    None => fu,
                };
                let hh = tasks::land_work_parts(st, &C, &P, t, s_coal, &|g| st.price[(t, g)]).0;
                let fa = far::one_plus(far, c);
                let wts = y;
                for (k, v) in [A, tools, lift, fu, f0, hh, fa, 1.0, h].iter().enumerate() {
                    lg[k] += wts * m::ln(v.max(1e-300));
                }
                wsum += wts;
                let hd = st.tasks.land_held.get(t).and_then(|x| x.get(s_coal)).map_or(0.0, |x| x[0]);
                held += wts * hd;
                qc += wts * cutter.map_or(0.0, |cu| if st.tasks.found.get(cu).is_some_and(|&y| y >= 0) { tasks::quality_in(st, &P, t, cu) } else { 0.0 });
            }
            workings += n_at_work;
            // December: the deposit the workings lease (each working's x, the sum of
            // its cells' (f * haul)^(1/alpha), worn), and the island's whole deposit,
            // as it was and worn, in the same units (no haul)
            if month == 11 && let Some(r) = r {
                let field = st.world.field(&C.sector_field[s_coal]).unwrap();
                for c in 0..N {
                    if st.mine_opened[r * N + c] != 0 && st.mine_rich[(r, c)] > 0.0 {
                        leased += m::powf(st.mine_rich[(r, c)], 1.0 / alpha);
                    }
                    if st.world.land[c] && field[c] > 0.0 {
                        let fc = field[c];
                        let dug = st.mine_dug[(r, c)];
                        let worn = if P.mines.reserve > 0.0 && dug > 0.0 { fc / (1.0 + dug / (P.mines.reserve * fc)) } else { fc };
                        island_x += m::powf(fc, 1.0 / alpha);
                        island_w += m::powf(worn, 1.0 / alpha);
                    }
                }
            }
            for t in 0..T {
                if !st.town_active[t] || st.wage[t] <= 0.0 {
                    continue;
                }
                let p = st.price[(t, g_coal)];
                let in_unit = tfp[t].map_or_else(|| econ::sector_tfp(st, &C, &P, s_coal, t, &st.price, &st.fill).1.cost, |v| v.1);
                let pop = st.pop[t];
                piw += pop * p / st.wage[t];
                net += pop * if p > 0.0 { (p - in_unit) / p } else { 0.0 };
                wage += pop * st.wage[t];
                price += pop * p;
                popw += pop;
            }
        }
        let gm = |k: usize| if wsum > 0.0 { m::exp(lg[k] / wsum) } else { f64::NAN };
        let (coal, hands, workings) = (coal / 12.0, hands / 12.0, workings / 12.0);
        let cah = if hands > 0.0 { coal / hands } else { f64::NAN };
        // coal a hand as the product of its factors, each the output-weighted geometric mean
        let prod = gm(0) * gm(3) * m::powf(gm(8), -alpha) * m::powf(gm(5) * gm(6), alpha - 1.0);
        writeln!(
            f,
            "{year},{coal:.1},{hands:.1},{cah:.4},{workings:.1},{:.1},{:.4},{:.4},{:.4},{:.5},{:.5},{:.4},{:.4},{:.4},{:.4},{:.5},{:.4},{:.5},{:.5},{:.4},{:.2},{:.6},{:.4},{:.4},{:.4}",
            if workings > 0.0 { hands / workings } else { f64::NAN },
            gm(0),
            gm(1),
            gm(2),
            gm(3),
            gm(4),
            gm(5),
            gm(6),
            if wsum > 0.0 { held / wsum } else { f64::NAN },
            if wsum > 0.0 { qc / wsum } else { f64::NAN },
            piw / popw.max(1e-9),
            net / popw.max(1e-9),
            wage / popw.max(1e-9),
            price / popw.max(1e-9),
            cah / prod,
            gm(8),
            m::powf(gm(3), 1.0 / alpha) / gm(8),
            leased,
            island_x,
            island_w,
        )
        .unwrap();
        sim::end_year(&mut sim);
    }
}
