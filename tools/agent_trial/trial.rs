//! Run from the repository root using run.py. Each invocation plays one
//! place and start. All policies inherit the very same warmed-up Sim.
#[cfg(test)]
#[path = "agent_trial/checks.rs"]
mod checks;

use isostate_core::{Sim, cli, decision::Policy, faults, sim, sweep};
use std::fmt::Write;
use std::path::Path;
use std::time::Instant;

fn cpu() -> Option<f64> {
    // The scenario thread, excluding time waiting to run.
    let s = std::fs::read_to_string("/proc/thread-self/schedstat").ok()?;
    Some(s.split_whitespace().next()?.parse::<u64>().ok()? as f64 * 1e-9)
}

fn month(s: &Sim, month: usize, csv: &mut String) {
    let st = &s.st;
    let g = s.content.gi("grain");
    let (mut exposed, mut people, mut asked, mut sold) = (0., 0., 0., 0.);
    for t in 0..st.T_max {
        if st.town_active[t] {
            assert!(st.food_ratio[t].is_finite());
            people += st.pop[t];
            if st.food_ratio[t] < 0.82 {
                exposed += st.pop[t];
            }
            asked += st.month_requests[(t, g)];
            sold += st.month_sold[(t, g)];
        }
    }
    let series = |name| st.series.get(name)[s.t - 1];
    let row = [
        people,
        exposed,
        st.engel.real_income,
        asked,
        sold,
        series("price_grain"),
        series("out_grain"),
        series("out_cloth"),
        series("out_lumber"),
        series("out_iron"),
        st.m_trade_value,
        series("ag_share"),
        series("firms"),
        series("towns"),
    ];
    write!(csv, "{},{}", s.year, month + 1).unwrap();
    for x in row {
        assert!(
            x.is_finite(),
            "non-finite reading in {}-{}",
            s.year,
            month + 1
        );
        write!(csv, ",{x}").unwrap();
    }
    csv.push('\n');
}

#[derive(Clone, Copy)]
enum Run {
    Original,
    Holdout,
    Harvest(f64),
}

fn play(
    mut s: Sim,
    mut watcher: faults::Watcher,
    out: &Path,
    run: Run,
    until: i64,
) -> Result<(), String> {
    let mut csv = String::from(
        "year,month,pop,exposed,income,asked,sold,price,grain,cloth,lumber,iron,trade,ag,works,towns\n",
    );
    let farm = s
        .content
        .sector_name
        .iter()
        .position(|k| k == "farm")
        .unwrap();
    let normal = s.content.sector_A[farm];
    let mut seconds = 0.;
    let mut processor = 0.;
    while s.year <= until {
        if s.year == 1760 {
            if let Run::Harvest(factor) = run {
                s.content.sector_A[farm] = normal * factor;
            } else {
                play(
                    s.clone(),
                    watcher.clone(),
                    &out.join("shock"),
                    Run::Harvest(0.5),
                    1764,
                )?;
                if matches!(run, Run::Holdout) {
                    play(
                        s.clone(),
                        watcher.clone(),
                        &out.join("mild"),
                        Run::Harvest(0.75),
                        1764,
                    )?;
                }
            }
        }
        let start = Instant::now();
        let before = cpu();
        for m in 0..12 {
            sim::run_month(&mut s, m)?;
            watcher.month(&s, m);
            month(&s, m, &mut csv);
        }
        sim::end_year(&mut s);
        watcher.year(&s);
        if matches!(run, Run::Harvest(_)) && s.year == 1761 {
            s.content.sector_A[farm] = normal;
        }
        seconds += start.elapsed().as_secs_f64();
        if let (Some(a), Some(b)) = (before, cpu()) {
            processor += b - a;
        }
    }
    let r = sim::finish(s);
    let report = watcher.finish(&r);
    assert!(report.not_read.is_empty(), "{:?}", report.not_read);
    std::fs::create_dir_all(out).unwrap();
    std::fs::write(out.join("monthly.csv"), csv).unwrap();
    if !matches!(run, Run::Harvest(_)) {
        std::fs::write(out.join("series.csv"), cli::series_csv(&r)).unwrap();
    }
    let mut violations = String::from("year,kind,account,value,bound\n");
    for f in &report.found {
        if matches!(
            f.kind,
            faults::Kind::Books | faults::Kind::Purse | faults::Kind::MoneyDrift
        ) {
            writeln!(
                violations,
                "{},{},{},{},{}",
                f.year.unwrap(),
                f.kind.word(),
                f.what.replace(',', " "),
                f.value,
                f.bound
            )
            .unwrap();
        }
    }
    std::fs::write(out.join("violations.csv"), violations).unwrap();
    let mut audit = String::from("kind,count,worst\n");
    for kind in faults::Kind::ALL {
        let count = report.found.iter().filter(|f| f.kind == kind).count();
        let worst = report
            .measured
            .iter()
            .chain(&report.found)
            .filter(|f| f.kind == kind)
            .max_by(|a, b| a.badness().total_cmp(&b.badness()))
            .map_or(0., |f| f.value);
        writeln!(audit, "{},{count},{worst}", kind.word()).unwrap();
    }
    std::fs::write(out.join("audit.csv"), audit).unwrap();
    std::fs::write(out.join("seconds"), format!("{processor} {seconds}\n")).unwrap();
    eprintln!("{} {processor:.2} cpu {seconds:.2} wall", out.display());
    Ok(())
}

fn main() -> Result<(), String> {
    let mut a: Vec<_> = std::env::args().skip(1).collect();
    let run = if a.last().is_some_and(|s| s == "--holdout") {
        a.pop();
        Run::Holdout
    } else {
        Run::Original
    };
    let [world, seed, start, end, folder, policies] = &a[..] else {
        return Err("expected world seed start end folder policies [--holdout]".into());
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
        end,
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
    assert!(initial.check_money && initial.st.acct.on && initial.params.engel.enabled);
    assert!(!initial.params.wants.enabled, "this comparison needs the original household budgets");
    initial.st.watch_markets = true;
    for name in policies.split(',') {
        let mut s = initial.clone();
        s.st.policy = match name {
            "control" => Policy::Control,
            "shared" => Policy::Shared,
            "matched" => Policy::Matched,
            "surplus" => Policy::Surplus,
            "bridge" => Policy::Bridge,
            "replica" => Policy::Replica,
            "works" => Policy::Works,
            "consumption" => Policy::Consumption,
            "trade" => Policy::Trade,
            _ => return Err(name.into()),
        };
        let watcher = faults::Watcher::new(&s);
        let last = s.end_year;
        play(s, watcher, &Path::new(folder).join(name), run, last)?;
    }
    Ok(())
}
