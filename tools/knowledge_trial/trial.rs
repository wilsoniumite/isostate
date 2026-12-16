//! Replay full histories from a common warm-up and record decisions and consequences.
use isostate_core::{
    Sim, cli, faults,
    news::{self, Policy},
    sim, sweep, tech,
};
use std::{collections::BTreeSet, fmt::Write, path::Path};

const HEADER: &str = "year,pop,towns,income,gdp_pc,coal,ore,trade,wrong,age_value,discoveries,eligible,made,crossed,needed,tests,redirected,hits,found_coal,found_ore,leased,dug,gained,missed,old_sites\n";

fn play(mut s: Sim, out: &Path, policy: Policy) -> Result<(), String> {
    news::install(&mut s.st, &s.content, policy);
    let mut watcher = faults::Watcher::new(&s);
    let mut csv = String::from(HEADER);
    let mut detail = String::from("year,stage,method,town,origin,discovered\n");
    let mut seen = BTreeSet::new();
    let mut made = BTreeSet::new();
    while s.year <= s.end_year {
        let year = s.year;
        s.st.news.readings = news::Readings::default();
        let mut sums = [0.; 5];
        for m in 0..12 {
            sim::run_month(&mut s, m)?;
            watcher.month(&s, m);
            let series = |field| s.st.series.get(field)[s.t - 1];
            for (dst, x) in sums.iter_mut().zip([
                s.st.engel.real_income / 12.,
                series("gdp_pc") / 12.,
                series("out_coal"),
                series("out_iron_ore"),
                s.st.m_trade_value,
            ]) {
                *dst += x;
            }
            let st = &s.st;
            for f in 0..st.F_count {
                let t = st.f_method[f];
                let i = st.f_town[f];
                if st.tech_way[t] == tech::WAY_FOUND
                    && st.tech_town[t] != i as i64
                    && st.f_out_acc[f] > 0.
                    && made.insert((i, t))
                {
                    writeln!(
                        detail,
                        "{year},made,{},{},{},{}",
                        s.content.method_name[t],
                        st.town_name[i],
                        st.town_name[st.tech_town[t] as usize],
                        st.tech_year[t]
                    )
                    .unwrap();
                }
            }
        }
        sim::end_year(&mut s);
        watcher.year(&s);
        let st = &s.st;
        let c = &s.content;
        let mut eligible = 0;
        for t in 0..c.M {
            if st.tech_way[t] != tech::WAY_FOUND {
                continue;
            }
            for i in 0..st.T_max {
                if st.town_active[i] && st.tech_town[t] != i as i64 && st.know[(i, t)] > 0.02 {
                    eligible += 1;
                    if seen.insert((i, t)) {
                        writeln!(
                            detail,
                            "{year},eligible,{},{},{},{}",
                            c.method_name[t],
                            st.town_name[i],
                            st.town_name[st.tech_town[t] as usize],
                            st.tech_year[t]
                        )
                        .unwrap();
                    }
                }
            }
        }
        let discoveries = (0..c.M)
            .filter(|&t| st.tech_way[t] == tech::WAY_FOUND)
            .count();
        let r = &st.news.readings;
        let (leased, dug) = st.news.workings(st);
        assert!((r.value - sums[4]).abs() < 1e-8 * sums[4].max(1.));
        assert!(r.hits <= r.searches && r.hits <= r.coal + r.ore && r.redirected <= r.searches);
        assert!(
            r.gained + r.missed <= r.redirected
                && r.gained <= r.hits
                && r.missed <= r.searches - r.hits
        );
        let pop: f64 = st.pop.iter().sum();
        let towns = st.town_active.iter().filter(|&&a| a).count();
        write!(csv, "{year},{pop},{towns}").unwrap();
        for x in sums.into_iter().chain([r.wrong, r.age_value]) {
            assert!(x.is_finite() && x >= 0., "{year} {x}");
            write!(csv, ",{x}").unwrap();
        }
        for x in [
            discoveries,
            eligible,
            made.len(),
            r.crossed,
            r.needed,
            r.searches,
            r.redirected,
            r.hits,
            r.coal,
            r.ore,
            leased,
            dug,
            r.gained,
            r.missed,
            r.old_sites,
        ] {
            write!(csv, ",{x}").unwrap();
        }
        csv.push('\n');
    }
    let r = sim::finish(s);
    let report = watcher.finish(&r);
    assert!(report.not_read.is_empty(), "{:?}", report.not_read);
    std::fs::create_dir_all(out).unwrap();
    if matches!(policy, Policy::Game | Policy::Mirror | Policy::Post) {
        std::fs::write(out.join("series.csv"), cli::series_csv(&r)).unwrap();
    }
    let mut faults = String::from("year,kind,account,value,bound\n");
    for f in &report.found {
        if matches!(
            f.kind,
            faults::Kind::Books | faults::Kind::Purse | faults::Kind::MoneyDrift
        ) {
            writeln!(
                faults,
                "{},{},{},{},{}",
                f.year.unwrap(),
                f.kind.word(),
                f.what.replace(',', " "),
                f.value,
                f.bound
            )
            .unwrap();
            assert_ne!(f.kind, faults::Kind::MoneyDrift);
        }
    }
    for (file, text) in [
        ("faults.csv", faults),
        ("methods.csv", detail),
        ("annual.csv", csv),
    ] {
        std::fs::write(out.join(file), text).unwrap();
    }
    eprintln!("{} complete", out.display());
    Ok(())
}
fn main() -> Result<(), String> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [world, seed, start, folder, policies] = &args[..] else {
        return Err("expected world seed start folder policies".into());
    };
    let mut args = vec![
        "--seeds",
        seed,
        "--rules",
        "game",
        "--families",
        "6",
        "--start",
        start,
        "--end-year",
        "1779",
        "--out",
        "unused",
    ];
    match world.as_str() {
        "matter" => args.extend(["--params", "data/worlds/matter/params.toml"]),
        "ordinary" => (),
        _ => return Err(world.clone()),
    }
    let opts = sweep::parse_args(&args.into_iter().map(String::from).collect::<Vec<_>>())?;
    let plan = sweep::plan(&opts)?;
    let mut p = plan.settings.into_iter().next().unwrap().params;
    p.seed = seed.parse().unwrap();
    let mut initial = sim::try_start(&p, plan.content)?;
    assert!(
        initial.check_money
            && initial.st.acct.on
            && initial.params.engel.enabled
            && initial.params.mines.enabled
    );
    initial.st.watch_markets = true;
    assert!(!initial.params.trade.routes && !initial.params.trade.local_first);
    for name in policies.split(',') {
        use Policy::*;
        let policy = match name {
            "game" => Game,
            "mirror" => Mirror,
            "post" => Post,
            "wire" => Wire,
            "carrier" => Carrier,
            "prices" => Prices,
            "skills" => Skills,
            "reports" => Reports,
            "reread" => Reread,
            "local" => Local,
            "upgrade" => Upgrade,
            _ => return Err(name.into()),
        };
        play(initial.clone(), &Path::new(folder).join(name), policy)?;
    }
    Ok(())
}
