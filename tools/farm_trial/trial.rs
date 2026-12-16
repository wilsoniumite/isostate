//! Play a single world and start. All rules inherit the same warm-up.
use isostate_core::{Sim, cli, faults, households::Policy, sim, sweep};
use std::fmt::Write;
use std::path::Path;

const HEADER: &str = "year,month,pop,income,price,output,hands,shops,sold,asked,delivered,brewed,eaten,extra,opening,rot,closing,hungry,town,gap,bottom,top,bottom_hungry,basics\n";

fn record(s: &Sim, m: usize, farm: usize, csv: &mut String) {
    let st = &s.st;
    let g = s.content.gi("grain");
    let r = &st.trial.month;
    let total = |table: &isostate_core::mat::Mat| (0..st.T_max).map(|t| table[(t, g)]).sum::<f64>();
    let hands: f64 = st
        .ex_sector
        .iter()
        .zip(&st.ex_Lprev)
        .filter(|&(&sector, _)| sector == farm)
        .map(|(_, x)| x)
        .sum();
    let series = |name| st.series.get(name)[s.t - 1];
    let row = [
        r.people,
        st.engel.real_income,
        series("price_grain"),
        series("out_grain"),
        hands,
        total(&st.inv),
        total(&st.month_sold),
        r.asked,
        r.delivered,
        r.other_grain,
        r.ate,
        r.upgraded,
        r.open,
        r.lost,
        r.close,
        r.hungry,
        r.town_hungry,
        r.gap,
        r.bottom,
        r.top,
        r.bottom_hungry,
        r.basics,
    ];
    write!(csv, "{},{}", s.year, m + 1).unwrap();
    for x in row {
        assert!(
            x.is_finite() && x >= 0.,
            "invalid reading in {}-{}: {x}",
            s.year,
            m + 1
        );
        write!(csv, ",{x}").unwrap();
    }
    csv.push('\n');
}

fn play(
    mut s: Sim,
    mut watcher: faults::Watcher,
    out: &Path,
    harvest: Option<u32>,
    until: i64,
) -> Result<(), String> {
    let cut = harvest.unwrap_or(0);
    let mut csv = String::from(HEADER);
    let farm = s
        .content
        .sector_name
        .iter()
        .position(|k| k == "farm")
        .unwrap();
    let normal = s.content.sector_A[farm];
    while s.year <= until {
        if s.year == 1760 && harvest.is_some() {
            if cut == 0 {
                let switch = match s.st.trial.policy {
                    Policy::Split => Some((Policy::Meals, "late")),
                    Policy::Rich => Some((Policy::Pantry, "simple")),
                    _ => None,
                };
                if let Some((new_rule, name)) = switch {
                    let mut switched = s.clone();
                    switched.st.trial.policy = new_rule;
                    play(
                        switched,
                        watcher.clone(),
                        &out.with_file_name(name),
                        Some(0),
                        1764,
                    )?;
                }
                for shock in [25, 50] {
                    play(s.clone(), watcher.clone(), out, Some(shock), 1764)?;
                }
            } else {
                s.content.sector_A[farm] = normal * (1. - f64::from(cut) / 100.);
            }
        }
        for m in 0..12 {
            sim::run_month(&mut s, m)?;
            watcher.month(&s, m);
            record(&s, m, farm, &mut csv);
        }
        sim::end_year(&mut s);
        watcher.year(&s);
        if cut > 0 && s.year == 1761 {
            s.content.sector_A[farm] = normal;
        }
    }
    let control = s.st.trial.policy == Policy::Game && cut == 0;
    let r = sim::finish(s);
    let report = watcher.finish(&r);
    assert!(report.not_read.is_empty(), "{:?}", report.not_read);
    std::fs::create_dir_all(out).unwrap();
    if control {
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
    std::fs::write(out.join(format!("faults-{cut}.csv")), violations).unwrap();
    std::fs::write(out.join(format!("{cut}.csv")), csv).unwrap();
    eprintln!("{} (-{cut}%)", out.display());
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
        "1769",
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
    initial.st.watch_markets = true;
    for name in policies.split(',') {
        let mut s = initial.clone();
        // Population comparisons change the two dearth responses after
        // warm-up. Keep the two original histories with neither response.
        let (rule, deaths, exits, harvest) = match name.split_once('_') {
            Some(("nodearth", rule)) => (rule, false, false, None),
            Some(("mortality", rule)) => (rule, true, false, None),
            Some(("emigration", rule)) => (rule, false, true, None),
            Some(("both", rule)) => (rule, true, true, None),
            _ => (name, true, true, Some(0)),
        };
        if !deaths {
            s.params.people.dearth = 0.;
        }
        if !exits {
            s.params.people.emigration = 0.;
        }
        if harvest.is_none() && !matches!(rule, "split" | "rich") {
            return Err(name.into());
        }
        s.st.trial.policy = match rule {
            "game" => Policy::Game,
            "counted" => Policy::Counted,
            "split" => Policy::Split,
            "meals" => Policy::Meals,
            "pantry" => Policy::Pantry,
            "rich" => Policy::Rich,
            "pooled" => Policy::Pooled,
            _ => return Err(name.into()),
        };
        let watcher = faults::Watcher::new(&s);
        play(s, watcher, &Path::new(folder).join(name), harvest, 1769)?;
    }
    Ok(())
}
