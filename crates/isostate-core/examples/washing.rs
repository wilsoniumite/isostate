//! A matched trial of washing at home. No change to a game or its saves.
//!
//! Use the Matter compiler with data/trades/hard_soap.toml minus its
//! `wares` line and `--fixed-inputs soap_works`. Measure its opening
//! stocks. From the repository root, with the three files in WORLD,
//!
//! cargo run --profile work -p isostate-core --example washing -- WORLD 7 settled 1900
//! Append 0.01 to test half the starting weight of 0.02.
//!
//! Annual CSV goes to stdout. The arms share one history until the
//! island learns to boil hard bars. Both then withdraw the old general
//! wares credit of chemicals. Only one transfers part of the household
//! goods budget to a specific purchase of soap for washing.
//! If there is no full year after discovery, only the common history
//! is written. The reason is reported on stderr.

use isostate_core::{Content, Params, Sim, accounts, ages, content, default_content, default_params,
    globeland, island, landfall, mat::Mat, sim, tech, tree};
use std::path::Path;

// isostate-matter/src/soap.rs, kg tallow per kg settled bar, and
// data/inventions.toml, kg tallow used to wash a kg of cloth by hand.
// This counts the soap portion of washing, leaving time and heat out.
const CLOTH_PER_KG: f64 = 0.6528640450781064 / 0.015;
// Matter's high illustrative annual amount in history::services_at.
const END: f64 = 300.0 / 12.0;
// A trial weight. The Family Economist, vol. 5 (1852), p. 52 gives
// 3d a week for soap against £29 17s 7d a year including rent, 2.18%.
// See Melanie Dubber, Making Ends Meet, Oxford Brookes PhD (1997),
// pp. 149–150, fig. 13. The budget includes two adults and three children.
// The share of the next penny above the floors is unknown.
const SHARE: f64 = 0.02;

fn kg(c: &Content, g: usize) -> f64 {
    c.unit_t[g].expect("the soap comparison needs measured loads") * 1000.0
}

/// Add the service once, before the simulation sizes its tables. A
/// supplier keeps the unit price finite even while the weight is zero.
fn register(c: &mut Content) -> Result<(), String> {
    let soap = *c.good_index.get("hard_soap").ok_or("compile the hard soap trade first")?;
    let method = c.method_name.iter().position(|n| n == "soap_works").ok_or("missing soap works")?;
    if !c.m_fixed_inputs[method] || c.method_out[method] != soap {
        return Err("compile with --fixed-inputs soap_works".into());
    }
    if c.service_name.iter().any(|s| s == "washing") || c.props.row(soap).iter().any(|&x| x != 0.0) {
        return Err("use a new washing need and a hard soap trade without the wares line".into());
    }
    let per = kg(c, soap) * CLOTH_PER_KG;
    let mut props = Mat::zeros(c.G, c.S + 1);
    for g in 0..c.G {
        props.row_mut(g)[..c.S].copy_from_slice(c.props.row(g));
    }
    props[(soap, c.S)] = per;
    c.props = props;
    c.servers.push(vec![(soap, per)]);
    c.service_name.push("washing".into());
    c.service_label.push("Soap for washing".into());
    c.subsistence.push(0.0);
    c.ends.push(END);
    c.theta.push(0.25);
    for v in [&mut c.shares, &mut c.shares_rich, &mut c.shares_lean, &mut c.lord_shares] {
        v.push(0.0);
    }
    c.S += 1;
    Ok(())
}

fn need(c: &Content, key: &str) -> usize {
    c.service_name.iter().position(|s| s == key).unwrap()
}

fn switch(c: &mut Content, share: f64) {
    let (bulk, wares, wash) = (c.gi("chemicals"), need(c, "wares"), need(c, "washing"));
    assert!(c.props[(bulk, wares)] > 0.0);
    c.props[(bulk, wares)] = 0.0;
    c.servers[wares].retain(|&(g, _)| g != bulk);
    assert!(!c.servers[wares].is_empty());
    for v in [&mut c.shares, &mut c.shares_rich, &mut c.shares_lean, &mut c.lord_shares] {
        assert!(v[wash] == 0.0 && (0.0..=v[wares]).contains(&share));
        v[wares] -= share;
        v[wash] = share;
    }
}

fn prepare(world: &Path, seed: u64, start: &str, end: i64) -> Result<(Params, Content), String> {
    let read = |file| std::fs::read_to_string(world.join(file)).map_err(|e| format!("{file}: {e}"));
    let mut p = default_params();
    landfall::set_start(&mut p, start)?;
    p = p.with_toml_overrides(&read("params.toml")?)?;
    p.seed = seed;
    if let Some((_, words, _)) = globeland::GATE_AREAS.iter().find(|x| x.0 == seed && !x.1.is_empty()) {
        island::Island::parse(words)?.set(&mut p)?;
    }
    p.n_families = 6;
    p.end_year = Some(end);
    p.wants.enabled = true;
    p.wants.ends = true;
    p.wants.room = true;
    p.accounts.enabled = true;
    p.accounts.works = false;
    // Lay the neighbouring files even if the compiled world has moved.
    let mut c = tree::lay_all(&default_content(), content::DEFAULT_CONTENT_TOML, p.tree.stage,
        (ages::played(&p), p.tree.causes, p.tasks.rungs), &p.tree.leave_out, Some(&read("content.toml")?))?;
    p.tree.world.clear();
    p.tree.leave_out.clear();
    p.tasks.file = world.join("tasks.toml").to_str().ok_or("invalid tasks path")?.into();
    p.check()?;
    register(&mut c)?;
    Ok((p, c))
}

fn year(run: &mut Sim, arm: &str) -> Result<(), String> {
    let year = run.year;
    let mut pop = 0.0;
    for month in 0..12 {
        pop += run.st.pop.iter().sum::<f64>() / 12.0;
        sim::run_month(run, month)?;
    }
    sim::end_year(run);
    let c = &run.content;
    let book = &run.st.acct;
    let rec = book.year(book.years.len() - 1).ok_or("missing annual account")?;
    let y = book.years.last().unwrap();
    let (soap, bulk, lime) = (c.gi("hard_soap"), c.gi("chemicals"), c.gi("lime"));
    let (wash, wares) = (need(c, "washing"), need(c, "wares"));
    let method = c.method_name.iter().position(|n| n == "soap_works").unwrap();
    // kg bought a head by each group. Orders include every buyer.
    let flow = |g, name| {
        let j = accounts::GOODS_FIELDS.iter().position(|&s| s == name).unwrap();
        rec.goods.chunks_exact(c.G * accounts::KG)
            .map(|r| r[g * accounts::KG + j] as f64).sum::<f64>() * kg(c, g) / pop
    };
    let private = |g| flow(g, "households") + flow(g, "landlords") + flow(g, "families");
    let used = |g| rec.uses.iter().filter(|x| x.method as usize == method && x.good as usize == g)
        .map(|x| x.used as f64).sum::<f64>() * kg(c, g) / pop;
    let hh = &y.need_households;
    let paid = |s: usize| hh[s] / hh.iter().sum::<f64>().max(1e-12);
    let bought = flow(soap, "households");
    let values = [
        pop, c.props[(bulk, wares)], c.shares[wares], c.shares[wash], c.shares_rich[wash], c.shares_lean[wash],
        c.lord_shares[wash], c.props[(soap, wash)], c.ends[wash],
        flow(bulk, "asked"), flow(bulk, "made"), private(bulk), flow(bulk, "households"),
        flow(bulk, "works_inputs"), flow(bulk, "land"), used(bulk), used(lime),
        flow(soap, "asked"), flow(soap, "made"), private(soap), bought, flow(soap, "landlords"), flow(soap, "families"),
        bought * CLOTH_PER_KG, paid(wash), paid(wares),
    ];
    println!("{arm},{year},{}", values.map(|x| x.to_string()).join(","));
    Ok(())
}

fn main() -> Result<(), String> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [world, seed, start, end, extra @ ..] = args.as_slice() else {
        return Err("expected WORLD SEED settled|landfall END_YEAR [WEIGHT]".into());
    };
    let weight = match extra {
        [] => SHARE,
        [v] => v.parse::<f64>().map_err(|_| "bad washing weight")?,
        _ => return Err("supply at most one washing weight".into()),
    };
    let (p, c) = prepare(Path::new(world), seed.parse().map_err(|_| "bad seed")?, start, end.parse().map_err(|_| "bad end year")?)?;
    let wares = need(&c, "wares");
    if !(weight > 0.0 && [&c.shares, &c.shares_rich, &c.shares_lean, &c.lord_shares].iter().all(|v| weight <= v[wares])) {
        return Err("the washing weight must be positive and fit within every wares budget".into());
    }
    let idea = c.tech_name.iter().position(|s| s == "soap_works").ok_or("no soap works idea")?;
    let mut run = sim::try_start(&p, c)?;
    if run.end_year < run.year {
        return Err(format!("end year precedes the opening in {}", run.year));
    }
    run.check_money = true;
    println!("arm,year,heads,chemical_wares,wares_weight,wash_weight,rich_wash,lean_wash,lord_wash,cloth_kg_load,end_month,\
        chemical_orders_kg_pc,chemical_made_kg_pc,chemical_private_kg_pc,chemical_hh_kg_pc,chemical_works_kg_pc,chemical_land_kg_pc,\
        soda_for_soap_kg_pc,lime_for_soap_kg_pc,bar_orders_kg_pc,bar_made_kg_pc,bar_private_kg_pc,bar_hh_kg_pc,bar_lord_kg_pc,\
        bar_families_kg_pc,cloth_hh_kg_pc,wash_paid_share_hh,wares_paid_share_hh");
    while run.year <= run.end_year && !tech::parent_known(&run.st, &run.content, idea) {
        year(&mut run, "common")?;
    }
    if run.year > run.end_year {
        // The island can reach the requested year without an invention.
        // Those years still count in a survey of how often the trade begins.
        if tech::parent_known(&run.st, &run.content, idea) {
            eprintln!("{} {start}, common history only. Soap works learned in the last year, {}.", p.seed, run.end_year);
        } else {
            eprintln!("{} {start}, common history only. No soap works idea by {}.", p.seed, run.end_year);
        }
        return Ok(());
    }
    eprintln!("{} {start}, six families. Soap works learned in {}, split before {}.", p.seed, run.st.tech_year[idea], run.year);
    let mut control = run.clone();
    for (arm, sim, weight) in [("control", &mut control, 0.0), ("washing", &mut run, weight)] {
        switch(&mut sim.content, weight);
        while sim.year <= sim.end_year {
            year(sim, arm)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use isostate_core::{econ, wants};

    fn world() -> Content {
        let mut c = Content::default();
        c.G = 3;
        c.S = 1;
        c.good_index = [("chemicals".into(), 0), ("hard_soap".into(), 1), ("pottery".into(), 2)].into();
        c.unit_t = vec![Some(0.0163), Some(0.0163), Some(0.029)];
        c.method_name = vec!["soap_works".into()];
        c.method_out = vec![1];
        c.m_fixed_inputs = vec![true];
        c.service_name = vec!["wares".into()];
        c.service_label = vec!["Household goods".into()];
        c.shares = vec![1.0];
        c.shares_rich = vec![1.0];
        c.shares_lean = vec![1.0];
        c.lord_shares = vec![1.0];
        c.subsistence = vec![0.0];
        c.ends = vec![f64::INFINITY];
        c.theta = vec![2.0];
        c.props = Mat::from_vec(3, 1, vec![1.3, 0.0, 1.0]);
        c.servers = vec![vec![(0, 1.3), (2, 1.0)]];
        c
    }

    fn orders(c: &Content, money: f64) -> [f64; 3] {
        let prices = Mat::filled(1, c.G, 1.0);
        let (mix, unit) = econ::service_mix_widths(&prices, &c.props, &c.theta);
        let (q, _) = wants::choose(&[money], &unit, &c.subsistence, &c.shares, wants::Rich::Off,
            &Default::default(), Some(&c.ends));
        let got = econ::goods_from_services(&q, &mix, &c.props);
        assert!((got.data.iter().sum::<f64>() - money).abs() < 1e-10);
        got.row(0).try_into().unwrap()
    }

    #[test]
    fn only_the_active_budget_buys_bars_and_it_approaches_the_end() {
        let mut c = world();
        register(&mut c).unwrap();
        let initial = orders(&c, 1.0);
        assert!(initial[0] > 0.0 && initial[2] > 0.0);
        assert_eq!(initial[1], 0.0);
        let mut control = c.clone();
        switch(&mut control, 0.0);
        assert_eq!(orders(&control, 10.0), [0.0, 0.0, 10.0]);
        switch(&mut c, SHARE);
        let low = orders(&c, 1.0);
        let high = orders(&c, 1000.0);
        assert_eq!(low[0], 0.0);
        assert!(low[1] > 0.0 && high[1] > low[1]);
        let cloth = high[1] * c.props[(1, 1)];
        assert!(cloth < END && cloth > 0.99 * END);
        for s in 0..c.S {
            let from_props: Vec<_> = (0..c.G).filter(|&g| c.props[(g, s)] > 0.0).map(|g| (g, c.props[(g, s)])).collect();
            assert_eq!(from_props, c.servers[s]);
        }
    }

    #[test]
    fn a_world_with_double_credit_or_changing_ingredients_is_refused() {
        let mut c = world();
        c.props[(1, 0)] = 1.3;
        assert!(register(&mut c).is_err());
        let mut c = world();
        c.m_fixed_inputs[0] = false;
        assert!(register(&mut c).is_err());
    }
}
