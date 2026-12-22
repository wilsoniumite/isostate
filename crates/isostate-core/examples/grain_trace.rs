//! Why a full country goes hungry: a year's line from `--from` on, of grain's
//! price against the wage, the staple's markets, the kitchens (who went short,
//! what they asked of the market and what they got), the squares by use and
//! each use's bid, the hands on the land and in works, and deaths. The half
//! start, as the game comes (grain-short, 21 December 2026).
//!
//!     cargo run -p isostate-core --profile work --example grain_trace -- --seed 1 --end-year 1960 --from 1890 [--save-at 1925 PATH] [--open PATH] [--towns 1950] [--watch 1945] [--parts 1925,1965] [--set name=value]
//!
//! `--save-at Y PATH` writes the game at the turn into year Y (a save the
//! game opens); `--open PATH` plays on from such a save. `--towns Y` prints,
//! from year Y, the year's hungry towns one by one; `--watch Y` each month's
//! staple markets that ran short; `--parts` the terms of the farm's and the
//! pasture's bid in the five largest towns, and over their squares the field,
//! the carriage over what a load fetches and the share of squares with no bid.
//! `--set` changes a rule's number, from the start or from the save opened.
//! The columns: grain's price and the wage, the wage in rations of grain and
//! grain's price over its reckoned cost, the share living where grain is the
//! staple, farm and pasture squares, the two bids (lam-weighted on their own
//! squares), hands on the land and in works and the share with no place, the
//! hands' and owners' share short of food, what the short hands asked and got a
//! head, the staple markets short and their asks against their stock, rations
//! eaten a head, grain made and got a head a month, the dearth's toll a
//! thousand, the groups' cash over a month's wages, the wage's floor, the price
//! expected over the price, the farm's hands, the farm's and the pasture's bill
//! over what a run fetches, and the people in towns whose own land made under
//! half and under all of their grain last year.
#![allow(non_snake_case)]
use isostate_core::params::Rules;
use isostate_core::save::{Game, Switches};
use isostate_core::sim;
use isostate_core::wants::{HANDS, OWNERS};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let arg = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
    let seed: u64 = arg("--seed").map_or(1, |s| s.parse().expect("a seed"));
    let end: i64 = arg("--end-year").map_or(1960, |s| s.parse().expect("a year"));
    let from: i64 = arg("--from").map_or(1890, |s| s.parse().expect("a year"));
    // `--watch Y`: from year Y, each month's staple markets that ran short, one by one
    let watch_from: i64 = arg("--watch").map_or(i64::MAX, |s| s.parse().expect("a year"));
    // `--parts Y,Y,...`: in those years, the terms of the farm's and the pasture's bid in the five largest towns
    let parts: Vec<i64> = arg("--parts").map_or(Vec::new(), |s| s.split(',').map(|y| y.parse().expect("a year")).collect());
    let towns_from: i64 = arg("--towns").map_or(i64::MAX, |s| s.parse().expect("a year"));
    // `--months T,T,...`: from the `--watch` year, every month of those towns' grain market as the price rule read it
    let month_towns: Vec<usize> = arg("--months").map_or(Vec::new(), |s| s.split(',').map(|t| t.parse().expect("a town")).collect());
    let save_at: Option<(i64, String)> = args.iter().position(|a| a == "--save-at").map(|i| (args[i + 1].parse().expect("a year"), args[i + 2].clone()));
    let mut game = if let Some(path) = arg("--open") {
        isostate_core::save::open_file(std::path::Path::new(&path)).expect("the save").1
    } else {
        Game::begin_with(Rules::Game, seed, 0, 2050, "half", Switches::default(), &isostate_core::island::Island::default()).expect("a game")
    };
    // `--set name=value`: a trial with a rule's number changed (from the start, or from the save opened)
    for (i, a) in args.iter().enumerate() {
        if a == "--set" {
            let (k, v) = args[i + 1].split_once('=').expect("--set name=value");
            game.sim.params = isostate_core::params::set_field(&game.sim.params, k, &isostate_core::params::parse_value(v)).unwrap_or_else(|e| panic!("{e}"));
            println!("set {k} = {v}");
        }
    }
    let C = game.sim.content.clone();
    if !month_towns.is_empty() {
        game.sim.st.watch_markets = true;
    }
    {
        // what a load costs over a unit of path, against what the hands it takes would be paid
        let (st, P) = (&game.sim.st, &game.sim.params);
        let f = isostate_core::longrun::freight(st, P);
        let w = isostate_core::carriage::island_wage(st);
        println!(
            "at {}: freight {f:.4} a unit over a unit of path; the island's wage {w:.3}; freight over the hands' pay (carriage.hands at that wage) {:.2}; the cost of living {:.3}, the wage scale {:.3}",
            game.sim.year,
            f / (isostate_core::carriage::HANDS * w),
            isostate_core::longrun::anchor(st, P),
            st.longrun.wage_scale
        );
    }
    let sec = |n: &str| C.sector_name.iter().position(|x| x == n);
    let farm = sec("farm").expect("a farm");
    let pasture = sec("pasture");
    let grain = C.sector_good[farm];
    let ration = C.subsistence[0];
    let foods = &C.servers[0];
    println!("planet {seed}; sectors: {}", C.sector_name.join(", "));
    println!("foods: {}", foods.iter().map(|&(g, p)| format!("{} {p:.2}", C.good_name[g])).collect::<Vec<_>>().join(", "));
    println!(
        "{:>5} {:>8} {:>7} {:>6} {:>6} {:>6} {:>6} {:>5} {:>6} {:>6} {:>6} {:>6} {:>6} {:>6} {:>5} {:>5} {:>5} {:>5} {:>6} {:>6} {:>6} {:>6} {:>6} {:>6} {:>6} {:>6} {:>5} {:>5} {:>6} {:>6} {:>6} {:>6} {:>6} {:>6} {:>6} {:>6} {:>6} {:>4}",
        "year", "people", "pgrain", "wage", "w/rat", "p/rec", "stapl%", "farm", "past", "bidF", "bidP", "bidF/P", "hndsL", "hndsW", "idle%", "hgrH%", "hgrO%", "ordH", "getH", "shortM", "askS", "stockS", "eatH", "eatO", "grMade", "grHH", "grLord", "toll", "cashH", "cashO", "wlo", "pexp/p", "hndsF", "billF", "billP", "own<.5", "own<1", "mkrs"
    );
    while game.sim.year <= end {
        if let Some((y, path)) = &save_at {
            if game.sim.year == *y && game.month == 0 {
                isostate_core::save::write_file(std::path::Path::new(path), &game, "trace", false, None, 0, &Default::default()).expect("saved");
                println!("saved at {y} to {path}");
            }
        }
        let mut acc = [0.0f64; 40];
        let mut short_towns: std::collections::BTreeMap<usize, (f64, f64, f64, f64, f64, f64, usize)> = Default::default();
        let print = game.sim.year >= from;
        for month in 0..12 {
            // the month's grain market as it opened, for the towns watched
            let tracing = game.sim.year >= watch_from && !month_towns.is_empty();
            let before: Vec<[f64; 4]> = if tracing {
                let st = &game.sim.st;
                month_towns.iter().map(|&t| [st.inv[(t, grain)], st.price[(t, grain)], st.town_prod[(t, grain)], st.price_anchor[(t, grain)]]).collect()
            } else {
                Vec::new()
            };
            sim::run_month(&mut game.sim, month).expect("a month");
            if tracing {
                let (st, P) = (&game.sim.st, &game.sim.params);
                let loss = isostate_core::tree::month_loss(&C, P)[grain];
                for (k, &t) in month_towns.iter().enumerate() {
                    let [inv0, p0, made0, a0] = before[k];
                    let (asked, sold) = (st.month_requests[(t, grain)], st.month_sold[(t, grain)]);
                    let made = st.town_prod[(t, grain)] - made0;
                    let inv1 = st.inv[(t, grain)];
                    // what trade brought less what it took: the stock's change the sale, the spoiling and the make do not explain
                    let net = inv1 - ((inv0 - sold) * (1.0 - loss) + made);
                    let of = st.outflow[(t, grain)];
                    let gap = isostate_core::tree::price_gap(&C, P, grain, inv1, of, asked, made);
                    let arriving = made + net.max(0.0);
                    let imb = if asked.max(arriving) >= 0.01 { (asked - arriving) / (asked + arriving) } else { 0.0 };
                    let imb = isostate_core::prices::read_imbalance(&P.prices, imb, inv1, of);
                    let hh = st.month_stats.hh_got[(t, grain)] + st.month_stats.lord_got[(t, grain)];
                    // the farm's and the pasture's hands on the town's land last month
                    let hands = |s: Option<usize>| s.map_or(0.0, |s| (0..st.ex_town.len()).filter(|&u| st.ex_town[u] == t && st.ex_sector[u] == s).map(|u| st.ex_Lprev[u]).sum::<f64>());
                    // a ration's cost of each food, and the cheapest
                    let rat: Vec<String> = foods.iter().filter(|&&(g, pr)| pr > 0.0 && st.price[(t, g)].is_finite()).map(|&(g, pr)| format!("{} {:.3}", &C.good_name[g][..C.good_name[g].len().min(5)], st.price[(t, g)] / pr * ration)).collect();
                    println!(
                        "  M {} m{month:<2} {:<12} p {p0:.4}>{:.4} anchor {a0:.4}>{:.4} gap {gap:+.2} imb {imb:+.2} | stock {inv0:.0}>{inv1:.0} asked {asked:.0} sold {sold:.0} (homes got {hh:.0}) made {made:.0} trade {net:+.0} outflow {of:.0} | pexp {:.4} wage {:.2} pop {:.0} farm hands {:.0} pasture {:.0} | {}",
                        game.sim.year, st.town_name[t], st.price[(t, grain)], st.price_anchor[(t, grain)], st.pexp[(t, grain)], st.wage[t], st.pop[t], hands(Some(farm)), hands(pasture), rat.join(", ")
                    );
                    // what the month's line found for it, where the line prices it
                    if st.line.on && st.line.made.get(grain).copied().unwrap_or(false) {
                        let f = st.line.found(st, t, grain);
                        println!(
                            "  L {} m{month:<2} {:<12} line {:.4} by {} need {:.0} fixed {:.0} stock {:.0} homes {:.0} | land reckoned {:.0} called {:.4} shelf {:.4} | sent {:.0} brought {:.0} | hands: money {:.2} food held {:.2} lam {:.4} below {:.3}; owners: money {:.2} held {:.2} lam {:.4} below {:.3}",
                            game.sim.year, st.town_name[t], f.price, f.set_by, f.need, f.fixed, f.stock, f.homes, f.reck, f.call, f.shelf, f.sent, f.brought,
                            f.groups[0][1], f.groups[0][2], f.groups[0][3], f.groups[0][4], f.groups[1][1], f.groups[1][2], f.groups[1][3], f.groups[1][4]
                        );
                    }
                }
            }
            if !print {
                continue;
            }
            let st = &game.sim.st;
            let T = st.pop.len();
            let ms = &st.month_stats;
            let pop: f64 = (0..T).filter(|&t| st.town_active[t]).map(|t| st.pop[t]).sum();
            acc[0] += pop;
            let (mut pg, mut w, mut staple_grain, mut rec, mut px) = (0.0, 0.0, 0.0, (0.0, 0.0), 0.0);
            let last = isostate_core::reckoning::last(st);
            for t in (0..T).filter(|&t| st.town_active[t] && st.pop[t] > 0.0) {
                let n = st.pop[t];
                let p = st.price[(t, grain)];
                if p.is_finite() {
                    pg += n * p;
                    px += n * st.pexp[(t, grain)];
                }
                w += n * st.wage[t];
                // the staple: the cheapest food a ration
                let best = foods.iter().filter(|&&(g, pr)| pr > 0.0 && st.price[(t, g)].is_finite()).min_by(|a, b| (st.price[(t, a.0)] / a.1).total_cmp(&(st.price[(t, b.0)] / b.1)));
                if best.is_some_and(|&(g, _)| g == grain) {
                    staple_grain += n;
                }
                if let Some(r) = last.and_then(|y| y.at(C.G, t, grain)).filter(|r| *r > 0.0 && p.is_finite()) {
                    rec.0 += n * p / r;
                    rec.1 += n;
                }
            }
            acc[1] += pg / pop;
            acc[2] += w / pop;
            acc[3] += (w / pop) / (pg / pop * ration);
            acc[4] += if rec.1 > 0.0 { rec.0 / rec.1 } else { f64::NAN };
            acc[5] += staple_grain / pop;
            acc[23] += px / pg;
            acc[24] += ms.ex_labor_by_sector.get(farm).copied().unwrap_or(0.0);
            // the farm's and the pasture's bill a run over what a run fetches, at the prices expected
            let (mut bf_, mut bp_, mut nn) = (0.0, 0.0, 0.0);
            for t in (0..T).filter(|&t| st.town_active[t] && st.pop[t] > 0.0) {
                let n = st.pop[t];
                let share = |s: usize| {
                    let (_, bill) = isostate_core::econ::sector_tfp(st, &C, &game.sim.params, s, t, &st.pexp);
                    bill.cost / isostate_core::econ::sector_revenue(&C, s, t, &st.pexp).max(1e-12)
                };
                bf_ += n * share(farm);
                if let Some(p) = pasture {
                    bp_ += n * share(p);
                }
                nn += n;
            }
            acc[25] += bf_ / nn;
            acc[26] += bp_ / nn;
            // hands on the land and in works, and the hands with no place
            let land: f64 = ms.ex_labor_by_town.iter().sum();
            let works: f64 = ms.firm_labor_by_town.iter().sum();
            let supply: f64 = isostate_core::who_works::supply(st, &game.sim.params).iter().sum();
            let empl: f64 = ms.employment.iter().sum();
            acc[6] += land;
            acc[7] += works;
            acc[8] += (supply - empl) / supply.max(1.0);
            // the kitchens
            let meals = &st.engel.meals.month;
            let (mut hh, mut ho) = (0.0, 0.0);
            let (mut ordH, mut getH) = (0.0, 0.0);
            for s in &meals.short {
                if s.group == HANDS {
                    hh += s.people;
                    ordH += s.ordered * s.people;
                    getH += s.delivered * s.people;
                } else if s.group == OWNERS {
                    ho += s.people;
                }
                let e = short_towns.entry(s.town).or_default();
                e.0 += s.people;
                e.1 += s.ordered * s.people;
                e.2 += s.delivered * s.people;
                e.3 += s.eaten * s.people;
                e.4 += st.wage[s.town] / (st.price[(s.town, grain)] * ration);
                e.5 += st.pop[s.town];
                e.6 += 1;
            }
            acc[9] += hh / meals.heads[HANDS].max(1.0);
            acc[10] += ho / meals.heads[OWNERS].max(1.0);
            acc[11] += ordH;
            acc[12] += getH;
            acc[13] += hh;
            acc[14] += meals.staple.len() as f64;
            acc[15] += meals.staple.iter().map(|m| m.asked).sum::<f64>();
            acc[16] += meals.staple.iter().map(|m| m.stock).sum::<f64>();
            if game.sim.year >= watch_from {
                for mk in meals.staple.iter().take(4) {
                    let t = mk.town;
                    println!(
                        "     {} m{month} town {t} {}: staple {} price {:.3} anchor {:.3} (island mean {:.3}) stock {:.0} asked {:.0} arrived {:.0} sent {:.0} outflow {:.0} wage {:.2} pop {:.0} floor {:.3} ceiling {:.3}",
                        game.sim.year, st.town_name[t], C.good_name[mk.good], st.price[(t, mk.good)], st.price_anchor[(t, mk.good)], pg / pop, mk.stock, mk.asked, mk.arrived, mk.sent, st.outflow[(t, mk.good)], st.wage[t], st.pop[t],
                        isostate_core::longrun::floor(st, &game.sim.params, &C, mk.good), isostate_core::longrun::ceiling_at(st, &game.sim.params, &C, t, mk.good)
                    );
                }
            }
            acc[17] += meals.eaten[HANDS] / meals.heads[HANDS].max(1.0);
            acc[18] += meals.eaten[OWNERS] / meals.heads[OWNERS].max(1.0);
            acc[19] += (0..T).map(|t| ms.hh_got[(t, grain)]).sum::<f64>();
            acc[20] += (0..T).map(|t| ms.lord_got[(t, grain)]).sum::<f64>();
            acc[21] += st.hh_cash.iter().sum::<f64>() / (w / pop * pop).max(1e-9);
            acc[22] += st.lord_cash.iter().sum::<f64>() / (w / pop * pop).max(1e-9);
        }
        let year = game.sim.year;
        let st = &game.sim.st;
        let toll: f64 = (0..st.pop.len()).filter(|&t| st.town_active.get(t).copied().unwrap_or(false)).map(|t| game.sim.params.people.dearth * isostate_core::peopling::town_dearth(st, &game.sim.params, t) * st.pop[t]).sum();
        let made: f64 = (0..st.T_max).map(|t| st.town_prod_year[(t, grain)]).sum();
        let lam = |s: Option<usize>| s.map_or(0.0, |s| (0..st.N).map(|c| st.lam[(s, c)]).sum::<f64>());
        // each use's bid a square on the squares the farms hold, lam-weighted
        let (mut bf, mut bp, mut wsum) = (0.0, 0.0, 0.0);
        if !st.bids.data.is_empty() {
            for c in 0..st.N {
                let l = st.lam[(farm, c)] + pasture.map_or(0.0, |p| st.lam[(p, c)]);
                if l > 0.0 {
                    bf += l * st.bids[(farm, c)];
                    bp += l * pasture.map_or(0.0, |p| st.bids[(p, c)]);
                    wsum += l;
                }
            }
        }
        // the people in towns whose own land made under half, and under all, of a ration a head a month of grain last year
        let (mut under_half, mut under_one, mut all_p, mut makers) = (0.0, 0.0, 0.0, 0);
        for t in (0..st.pop.len()).filter(|&t| st.town_active[t] && st.pop[t] > 0.0) {
            let own = st.town_prod_year[(t, grain)] / (st.pop[t] * 12.0 * ration);
            all_p += st.pop[t];
            if own < 0.5 {
                under_half += st.pop[t];
            }
            if own < 1.0 {
                under_one += st.pop[t];
            }
            if own > 0.05 {
                makers += 1;
            }
        }
        if parts.contains(&year) {
            let P = &game.sim.params;
            let mut big: Vec<usize> = (0..st.pop.len()).filter(|&t| st.town_active[t]).collect();
            big.sort_by(|a, b| st.pop[*b].total_cmp(&st.pop[*a]));
            for &t in big.iter().take(5) {
                for (name, s) in [("farm", Some(farm)), ("pasture", pasture)] {
                    let Some(s) = s else { continue };
                    let (mult, bill) = isostate_core::econ::sector_tfp(st, &C, P, s, t, &st.pbar);
                    let rev = isostate_core::joint::revenue(st, &C.sector_outputs[s], t, |g| st.pbar[(t, g)]);
                    let (hands, machine) = isostate_core::tasks::land_work_parts(st, &C, P, t, s, &|g| st.pbar[(t, g)]);
                    let a = C.sector_alpha[s];
                    let cost = (hands * st.wage[t] + machine).max(1e-6);
                    let npr = rev - bill.cost;
                    let bid = a * isostate_globe::m::powf((1.0 - a) / cost, (1.0 - a) / a) * isostate_globe::m::powf(C.sector_A[s] * mult * npr.max(0.0), 1.0 / a);
                    // over the town's squares that hold farm or pasture: the field, the carriage a unit over its revenue,
                    // the far cost, and the bid the year set, each a mean weighted by the two uses' share of the square
                    let fields = isostate_core::land::sector_fields(st, &C);
                    let far = isostate_core::far::read(st, P);
                    let fr = isostate_core::carriage::freight_at(st, P, t);
                    let (mut wf, mut ff, mut cr, mut fa, mut bd, mut zero) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
                    for c in (0..st.N).filter(|&c| st.catch[c] == t as i64) {
                        let l = st.lam[(farm, c)] + pasture.map_or(0.0, |p| st.lam[(p, c)]);
                        if !(l > 0.0) {
                            continue;
                        }
                        let carriage: f64 = C.sector_outputs[s].iter().map(|&(g, y)| y * fr * C.weight[g] * st.dcatch[c]).sum();
                        wf += l;
                        ff += l * fields[s][c];
                        cr += l * carriage / rev.max(1e-12);
                        fa += l * far.map_or(0.0, |v| v[c]);
                        bd += l * st.bids[(s, c)];
                        zero += l * f64::from(st.bids[(s, c)] <= 0.0);
                    }
                    println!(
                        "   where {year} town {t} {name:<8} field {:.3} carriage/revenue {:.3} far {:.3} bid {:.3e} no bid {:.2}",
                        ff / wf, cr / wf, fa / wf, bd / wf, zero / wf
                    );
                    println!(
                        "   parts {year} town {t} {:<12} {name:<8} revenue {rev:.4} bill {:.4} net {npr:.4} mult {mult:.2} hands {hands:.2} machine {machine:.4} wage {:.3} cost {cost:.3} bid(f=1,d=0) {bid:.3e}",
                        st.town_name[t], bill.cost, st.wage[t]
                    );
                }
            }
        }
        if year >= watch_from {
            for &t in &month_towns {
                let (mut lf, mut lp, mut bf, mut bp, mut bfp, mut bpf) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
                for c in (0..st.N).filter(|&c| st.catch[c] == t as i64) {
                    let (f, p) = (st.lam[(farm, c)], pasture.map_or(0.0, |p| st.lam[(p, c)]));
                    lf += f;
                    lp += p;
                    if !st.bids.data.is_empty() {
                        bf += f * st.bids[(farm, c)];
                        bpf += f * pasture.map_or(0.0, |p| st.bids[(p, c)]);
                        bp += p * pasture.map_or(0.0, |p| st.bids[(p, c)]);
                        bfp += p * st.bids[(farm, c)];
                    }
                }
                println!(
                    "  Y {year} {:<12} squares farm {lf:.0} pasture {lp:.0}; on the farm's squares the farm bids {:.2} and pasture {:.2}; on pasture's the farm {:.2} and pasture {:.2}; year's mean grain {:.4} (pexp {:.4}), made in the year {:.0}, a head a month {:.2}",
                    st.town_name[t], bf / lf.max(1e-9), bpf / lf.max(1e-9), bfp / lp.max(1e-9), bp / lp.max(1e-9), st.pbar[(t, grain)], st.pexp[(t, grain)], st.town_prod_year[(t, grain)], st.town_prod_year[(t, grain)] / (st.pop[t] * 12.0 * ration).max(1e-9)
                );
            }
        }
        let (wlo, _) = isostate_core::longrun::wage_bounds(st, &game.sim.params);
        if print {
            let m = |i: usize| acc[i] / 12.0;
            println!(
                "{:>5} {:>8.0} {:>7.3} {:>6.3} {:>6.1} {:>6.2} {:>6.1} {:>5.0} {:>5.0} {:>6.3} {:>6.3} {:>6.2} {:>6.0} {:>6.0} {:>6.2} {:>5.1} {:>5.1} {:>5.2} {:>5.2} {:>6.0} {:>6.0} {:>6.0} {:>6.2} {:>6.2} {:>6.2} {:>6.2} {:>6.2} {:>5.1} {:>6.2} {:>6.2} {:>6.3} {:>6.3} {:>6.0} {:>6.3} {:>6.3} {:>6.2} {:>6.2} {:>4}",
                year,
                m(0),
                m(1),
                m(2),
                m(3),
                m(4),
                100.0 * m(5),
                lam(Some(farm)),
                lam(pasture),
                bf / wsum.max(1e-9),
                bp / wsum.max(1e-9),
                bf / bp.max(1e-12),
                m(6),
                m(7),
                100.0 * m(8),
                100.0 * m(9),
                100.0 * m(10),
                acc[11] / acc[13].max(1e-9),
                acc[12] / acc[13].max(1e-9),
                acc[14],
                acc[15] / 12.0,
                acc[16] / 12.0,
                m(17),
                m(18),
                made / m(0) / 12.0 / ration,
                acc[19] / m(0) / 12.0 / ration,
                acc[20] / m(0) / 12.0 / ration,
                1000.0 * toll / m(0),
                m(21),
                m(22),
                wlo,
                m(23),
                m(24),
                m(25),
                m(26),
                under_half / all_p,
                under_one / all_p,
                makers,
            );
            if year >= towns_from {
                let mut v: Vec<_> = short_towns.into_iter().collect();
                v.sort_by(|a, b| (b.1).0.total_cmp(&(a.1).0));
                for (t, (people, ord, del, eat, wr, pop, n)) in v.into_iter().take(8) {
                    let k = n as f64;
                    let land: f64 = st.month_stats.ex_labor_by_town.get(t).copied().unwrap_or(0.0);
                    let works: f64 = st.month_stats.firm_labor_by_town.get(t).copied().unwrap_or(0.0);
                    println!(
                        "   town {t} {:<14} pop {:>8.0} short {:>2} months, {:>7.0} heads a month; ordered {:.2} got {:.2} ate {:.2} rations a head; wage {:.1} rations; hands now land {:.0} works {:.0}",
                        st.town_name.get(t).cloned().unwrap_or_default(),
                        pop / k,
                        n,
                        people / k,
                        ord / people,
                        del / people,
                        eat / people,
                        wr / k,
                        land,
                        works
                    );
                }
            }
        }
        sim::end_year(&mut game.sim);
    }
}
