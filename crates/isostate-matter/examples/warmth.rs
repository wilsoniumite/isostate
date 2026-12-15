//! Warmth's measure (docs/designs/matter-warmth.md): the history run with `p.era.warmth` off and on, decade by decade, on
//! one region or world, with whatever other switches are given: energy a head (matter's own and as history counts it)
//! against `energy_gj_ew`, coal's share against `coal_share_ew`, wood's share of fuels drawn against `wood_share_fuels_us`,
//! 1750's split by carrier; warmth and cooking by hearth and fuel; heat delivered and fuel burnt a head; the woods (wood
//! cut a head, the forest site's use over its capacity and its rent, timber's hours a cubic metre); and the checks
//! (atoms, books, no NaN taken as a free good, unmet needs, rounds, the run bit-identical on one thread and on all).
//!
//!   cargo run --profile work -p isostate-matter --example warmth -- [--world NAME] [--land FILE] [--set p.era.NAME=V ...] [--out DIR]
//!   cargo run --profile work -p isostate-matter --example warmth -- --woods [--land FILE] [--out DIR]
//!
//! `--world NAME` takes data/worlds/others/NAME.toml (earth by default: no-coal and scant-forest are the brief's); `--land
//! FILE` one played area of stage 2s (a land-N.bin that `crust_planets --lands DIR` keeps), or else the generic endowment.
//! `p.era.warmth` is turned on and off here; `--set p.era.warmth_end=-1` (or 1) runs every estimate at the end of its
//! range that burns least (or most) fuel. `--woods` runs warmth alone on the four (earth's generic endowment, the played
//! area if given, no-coal, scant-forest) and draws the woods' use over their capacity. `--out` gets the CSV files and
//! the pictures.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use isostate_matter::history::{self, Opts, Solve};
use isostate_matter::principles::Settings;
use isostate_matter::rulers;
use isostate_matter::sites_land::Land;
use isostate_matter::warmth;
use isostate_matter::worlds::{self, Setup};

fn take(args: &mut Vec<String>, key: &str) -> Option<String> {
    let i = args.iter().position(|a| a == key)?;
    let v = args.remove(i + 1);
    args.remove(i);
    Some(v)
}

/// One run: the setup, its solves, and the processor-free wall time.
struct Run {
    e: Setup,
    solves: Vec<Solve>,
    secs: f64,
}

fn run(world: &str, land: Option<&Land>, s: &Settings) -> Run {
    let wf = worlds::load(&worlds::dir().join("others").join(format!("{world}.toml")));
    let e = worlds::setup_with(&wf, land, s);
    let t0 = std::time::Instant::now();
    let opts = Opts { era: s.era.clone(), ..Opts::default() };
    let solves = history::run_with(&e.m, &e.top, &e.d, &e.pr, &opts);
    Run { e, solves, secs: t0.elapsed().as_secs_f64() }
}

/// Room and pot heat by hearth and by fuel, MJ a year, from a decade's activities: (hearth, fuel word) -> (MJ, room?).
fn by_hearth(e: &Setup, v: &Solve) -> BTreeMap<(String, String), (f64, bool)> {
    let mut out = BTreeMap::new();
    let mk = warmth::makers();
    for (r, row) in e.m.rows.iter().enumerate() {
        if row.class != "hearth" || v.x[r] <= 0.0 {
            continue;
        }
        let Some(&(_, room)) = mk.get(&row.name) else { continue };
        let (h, f) = row.name.split_once(", ").unwrap_or((&row.name, ""));
        let q: f64 = row.outs.iter().map(|o| o.1).sum::<f64>() * v.x[r];
        let x = out.entry((h.to_string(), f.to_string())).or_insert((0.0, room));
        x.0 += q;
    }
    out
}

/// What the woods did in a decade: wood cut, kg a year; the forest site's use over its capacity, and its rent.
fn woods(e: &Setup, v: &Solve) -> (f64, f64, f64) {
    let cut: f64 = e.m.rows.iter().enumerate().filter(|(_, r)| r.class == "forest" && r.name == "cut wood").map(|(i, _)| v.x[i]).sum();
    let (use_cap, rent) = match e.m.site_index.get("forest") {
        Some(&s) => (v.caps[s].map(|c| v.used[s] / c).unwrap_or(f64::NAN), v.rent[s]),
        None => (f64::NAN, f64::NAN),
    };
    (cut, use_cap, rent)
}

/// Timber's hours a cubic metre: sawn softwood's price a kg times its density (kg a m3).
fn timber_h_m3(e: &Setup, v: &Solve) -> f64 {
    e.pr.mat("softwood").map(|m| v.p.p[m.good] * m.rho).unwrap_or(f64::NAN)
}

/// Cooking at home in a decade: the food row that cooks at home ("butcher and cook"), Mcal a year, and the food made
/// of animals by every row, Mcal a year.
fn cooking(e: &Setup, v: &Solve) -> (f64, f64) {
    let animal = e.m.good("prod:food:animal");
    let mut cooked = 0.0;
    let mut all = 0.0;
    for (r, row) in e.m.rows.iter().enumerate() {
        if v.x[r] <= 0.0 {
            continue;
        }
        if let Some(a) = animal {
            let q: f64 = row.outs.iter().filter(|o| o.0 == a).map(|o| o.1).sum::<f64>() * v.x[r];
            all += q;
            if row.name == "butcher and cook" {
                cooked += q;
            }
        }
    }
    (cooked, all)
}

/// The checks on a run: atoms (rows not of nature), books, NaN prices taken as inputs by rows run, unmet goods.
fn checks(e: &Setup, solves: &[Solve]) -> (f64, f64, usize, usize) {
    let n_el = e.d.el.n();
    let atoms = e.m.rows.iter().filter(|r| !e.m.from_nature(r)).map(|r| e.m.imbalance(r, n_el).iter().fold(0.0f64, |a, x| a.max(x.abs()))).fold(0.0, f64::max);
    let mut books = 0.0f64;
    let mut nan = 0;
    let mut unmet = 0;
    for v in solves {
        books = books.max(v.books.0).max(v.books.1);
        unmet += v.unmet.len();
        for (r, row) in e.m.rows.iter().enumerate() {
            if v.x[r] > 0.0 && row.ins.iter().any(|i| v.p.p[i.0].is_nan()) {
                nan += 1;
            }
        }
    }
    (atoms, books, nan, unmet)
}

fn bits(solves: &[Solve]) -> Vec<u64> {
    solves.iter().flat_map(|v| v.x.iter().chain(&v.p.p).chain(&v.rent).map(|x| x.to_bits())).collect()
}

fn ruler_pts(k: &str) -> Vec<(i32, f64)> {
    rulers::table().ruler(k).map(|r| r.points()).unwrap_or_default()
}

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let land_file = take(&mut args, "--land");
    let land: Option<Land> = land_file.as_ref().map(|f| Land::from_bytes(&std::fs::read(f).unwrap_or_else(|e| panic!("{f}: {e}"))).expect("not a land"));
    let world = take(&mut args, "--world").unwrap_or_else(|| "earth".into());
    let out = PathBuf::from(take(&mut args, "--out").unwrap_or_else(|| std::env::temp_dir().join("matter-warmth").to_string_lossy().into_owned()));
    let woods_only = args.iter().any(|a| a == "--woods");
    args.retain(|a| a != "--woods");
    let (_, s, rest) = Settings::from_args(&args);
    if !rest.is_empty() {
        panic!("not understood: {rest:?}");
    }
    std::fs::create_dir_all(&out).ok();
    if woods_only {
        woods_picture(&out, land.as_ref(), &s);
        return;
    }
    let region = match &land {
        Some(l) => format!("played area of seed {}", l.seed),
        None if world == "earth" => "the generic endowment (40,000 km2)".into(),
        None => format!("world {world}, the generic endowment"),
    };
    let on: Vec<&str> = [("hand", s.era.hand), ("tasks", s.era.tasks), ("plant", s.era.plant), ("carting", s.era.carting), ("back", s.era.back), ("reach", s.era.reach),
        ("drilling", s.era.drilling), ("farms", s.era.farms)].iter().filter(|x| x.1).map(|x| x.0).collect();
    let others = if on.is_empty() { "none".to_string() } else { on.join(", ") };
    println!("warmth's measure; region {region}; other switches on: {others}; p.era.warmth_end {}", s.era.warmth_end);

    let mut s_off = s.clone();
    s_off.era.warmth = false;
    let mut s_on = s.clone();
    s_on.era.warmth = true;
    let off = run(&world, land.as_ref(), &s_off);
    let on_run = run(&world, land.as_ref(), &s_on);
    println!("menus: warmth off {} goods, {} rows; on {} goods, {} rows; the runs took {:.1} s and {:.1} s of wall time", off.e.m.goods.len(), off.e.m.rows.len(),
        on_run.e.m.goods.len(), on_run.e.m.rows.len(), off.secs, on_run.secs);

    // ------------------------------------------------------------------ warmth's level
    let t = warmth::table();
    println!("\n== warmth's level a head (warmth.rs): the floor kept warm, the temperature inside, the base, the degree-days, and the demand");
    println!("  {:>4} {:>7} {:>8} {:>7} {:>6} {:>7} {:>10}", "year", "floor", "central", "inside", "base", "HDD", "m2 x kDD");
    for v in &on_run.solves {
        if v.year % 50 != 0 && v.year != 1970 {
            continue;
        }
        let e = s_on.era.warmth_end;
        let base = warmth::base_c(v.year, e);
        println!("  {:>4} {:>7.2} {:>8.2} {:>7.1} {:>6.1} {:>7.0} {:>10.2}", v.year, warmth::floor_kept(v.year, e), warmth::central(v.year, e), warmth::t_inside(v.year, e), base,
            warmth::hdd(v.year, base, e), warmth::kdd_a_head(v.year, &s_on.era));
    }

    // ------------------------------------------------------------------ energy against the rulers
    let (r_e, r_c, r_w) = (ruler_pts("energy_gj_ew"), ruler_pts("coal_share_ew"), ruler_pts("wood_share_fuels_us"));
    let pt = |pts: &[(i32, f64)], y: i32| pts.iter().find(|p| p.0 == y).map(|p| format!("{:.3}", p.1)).unwrap_or_default();
    println!("\n== energy a head, GJ (matter's own at first conversion; as history counts it, the fuel drawn), coal's share of energy as history counts it,");
    println!("   and wood's share of the fuels drawn, warmth off and on, beside the rulers (energy_gj_ew, coal_share_ew: England and Wales; wood_share_fuels_us: the United States)");
    println!("  {:>4} | {:>6} {:>6} {:>6} {:>6} | {:>6} {:>6} {:>6} {:>6} | {:>6} {:>6} {:>6}", "year", "own", "hist", "coal", "wood", "own", "hist", "coal", "wood", "E ew", "coal ew", "wood us");
    println!("  {:>4} | {:^27} | {:^27} |", "", "warmth off", "warmth on");
    let mut csv = String::from("year,off_own_gj,off_hist_gj,off_coal_share,off_wood_share_drawn,on_own_gj,on_hist_gj,on_coal_share,on_wood_share_drawn,on_room_mj,on_pot_mj,on_hearth_fuel_mj,wood_cut_t,forest_use_cap,forest_rent,timber_h_m3,unmet,rounds\n");
    let mut series_on: BTreeMap<&'static str, Vec<f64>> = BTreeMap::new();
    let mut series_off: BTreeMap<&'static str, Vec<f64>> = BTreeMap::new();
    let mut years = Vec::new();
    for (a, b) in off.solves.iter().zip(&on_run.solves) {
        let n = history::people(a.year);
        let (ma, mb) = (rulers::measures(&off.e, a), rulers::measures(&on_run.e, b));
        let g = |m: &rulers::Measures, k: &str| m.get(k).unwrap_or(f64::NAN);
        println!("  {:>4} | {:>6.2} {:>6.2} {:>6.3} {:>6.3} | {:>6.2} {:>6.2} {:>6.3} {:>6.3} | {:>6} {:>6} {:>6}", a.year, ma.energy_gj, ma.energy_hist_gj, g(&ma, "coal_share_hist"),
            g(&ma, "wood_share_of_drawn"), mb.energy_gj, mb.energy_hist_gj, g(&mb, "coal_share_hist"), g(&mb, "wood_share_of_drawn"), pt(&r_e, a.year), pt(&r_c, a.year), pt(&r_w, a.year));
        let hb = by_hearth(&on_run.e, b);
        let room: f64 = hb.values().filter(|x| x.1).map(|x| x.0).sum();
        let pot: f64 = hb.values().filter(|x| !x.1).map(|x| x.0).sum();
        let fc = history::fuel_by_source(&on_run.e.m, &on_run.e.d, &b.p, &b.x);
        let hearth_fuel = fc.burnt_by_kind.get("hearths").copied().unwrap_or(0.0);
        let (cut, uc, rent) = woods(&on_run.e, b);
        let _ = writeln!(csv, "{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}", a.year, ma.energy_gj, ma.energy_hist_gj, g(&ma, "coal_share_hist"), g(&ma, "wood_share_of_drawn"),
            mb.energy_gj, mb.energy_hist_gj, g(&mb, "coal_share_hist"), g(&mb, "wood_share_of_drawn"), room / n, pot / n, hearth_fuel / n, cut / n / 1000.0, uc, rent,
            timber_h_m3(&on_run.e, b), b.unmet.len(), b.rounds);
        if a.year <= 1900 {
            years.push(a.year);
            let hist = |e: &Setup, v: &Solve| history::energy_as_history(&e.m, &e.d, &v.p, &v.x);
            for (store, e, v) in [(&mut series_off, &off.e, a), (&mut series_on, &on_run.e, b)] {
                let h = hist(e, v);
                for (k, x) in &h.parts {
                    store.entry(*k).or_default().push(x / n / 1000.0);
                }
            }
        }
    }
    std::fs::write(out.join("warmth.csv"), &csv).ok();

    // ------------------------------------------------------------------ 1750's split by carrier
    for y in [1750, 1850] {
        let i = on_run.solves.iter().position(|v| v.year == y).unwrap();
        let n = history::people(y);
        let split = |e: &Setup, v: &Solve| -> String {
            let h = history::energy_as_history(&e.m, &e.d, &v.p, &v.x);
            h.parts.iter().filter(|x| *x.1 > 0.0).map(|(k, x)| format!("{k} {:.2}", x / n / 1000.0)).collect::<Vec<_>>().join(", ")
        };
        println!("\n== {y}, energy as history counts it by carrier, GJ a head\n  warmth off: {}\n  warmth on:  {}", split(&off.e, &off.solves[i]), split(&on_run.e, &on_run.solves[i]));
    }

    // ------------------------------------------------------------------ warmth and cooking by hearth
    println!("\n== warmth (heat in the room) and cooking (heat in the pot) by hearth and fuel, MJ a head, warmth on");
    let mut hearth_series: BTreeMap<String, Vec<f64>> = BTreeMap::new();
    let all_years: Vec<i32> = on_run.solves.iter().map(|v| v.year).collect();
    for (k, v) in on_run.solves.iter().enumerate() {
        let n = history::people(v.year);
        let hb = by_hearth(&on_run.e, v);
        for ((h, _), (q, room)) in &hb {
            let key = format!("{} {h}", if *room { "room:" } else { "pot:" });
            let s = hearth_series.entry(key).or_insert_with(|| vec![0.0; all_years.len()]);
            s[k] += q / n;
        }
        if v.year % 20 == 10 || v.year == 1750 || v.year == 2050 {
            let parts: Vec<String> = hb.iter().filter(|x| x.1 .0 / n >= 1.0).map(|((h, f), (q, room))| format!("{}{h} on {f} {:.0}", if *room { "" } else { "pot: " }, q / n)).collect();
            let fc = history::fuel_by_source(&on_run.e.m, &on_run.e.d, &v.p, &v.x);
            let (cooked, animal) = cooking(&on_run.e, v);
            println!("  {}: {}; hearths' fuel burnt {:.0} MJ a head; food of animals {:.0} Mcal a head, {:.0} of it butchered and cooked at home", v.year, parts.join("; "),
                fc.burnt_by_kind.get("hearths").copied().unwrap_or(0.0) / n, animal / n, cooked / n);
        }
    }

    // ------------------------------------------------------------------ what rests on estimates
    println!("\n== what rests on estimates (data/warmth.toml), warmth on");
    for y in [1750, 1850] {
        let i = on_run.solves.iter().position(|v| v.year == y).unwrap();
        let hb = by_hearth(&on_run.e, &on_run.solves[i]);
        let (mut all, mut est) = (0.0, 0.0);
        for ((h, _), (q, room)) in &hb {
            if !room {
                continue;
            }
            all += q;
            if t.hearth.iter().find(|x| &x.name == h).map(|x| t.eff_estimated(x)).unwrap_or(true) {
                est += q;
            }
        }
        let level_est = y < t.inside.first_year;
        println!("  {y}: of the heat in rooms, {:.2} comes from hearths whose efficiency is estimated; warmth's level rests on estimates: {} (the temperature inside before {}, the share of the floor warmed, the free gains)",
            if all > 0.0 { est / all } else { f64::NAN }, if level_est { "all of it" } else { "in part" }, t.inside.first_year);
    }
    println!("  wood's hours: the share resting on estimates is 1.00 (cut_h_t is estimated: no source read gave the hours)");

    // ------------------------------------------------------------------ the woods
    println!("\n== the woods, warmth off and on: wood cut a head (t, GJ at its heating value), the forest's use over its capacity, its rent (h a ha), timber's hours a m3");
    let wood_hv = |e: &Setup| e.m.good("min:wood (air-dry)").map(|g| history::heating_value(&e.d, &e.m, g)).unwrap_or(f64::NAN);
    for (a, b) in off.solves.iter().zip(&on_run.solves) {
        if a.year % 20 != 10 && a.year != 1750 && a.year != 2050 {
            continue;
        }
        let n = history::people(a.year);
        let (ca, ua, ra) = woods(&off.e, a);
        let (cb, ub, rb) = woods(&on_run.e, b);
        println!("  {}: off {:.3} t ({:.2} GJ), use {:.2}, rent {:.3}, timber {:.1} h/m3 | on {:.3} t ({:.2} GJ), use {:.2}, rent {:.3}, timber {:.1} h/m3", a.year, ca / n / 1000.0,
            ca * wood_hv(&off.e) / n / 1000.0, ua, ra, timber_h_m3(&off.e, a), cb / n / 1000.0, cb * wood_hv(&on_run.e) / n / 1000.0, ub, rb, timber_h_m3(&on_run.e, b));
    }

    // ------------------------------------------------------------------ the labouring household
    println!("\n== a labouring household's fuel against Davies (1795) and Eden (1797): not read in this sitting, so not set beside");

    // ------------------------------------------------------------------ checks
    println!("\n== checks, warmth on: unmet goods and rounds by decade");
    let line: Vec<String> = on_run.solves.iter().map(|v| format!("{} {}/{}", v.year, v.unmet.len(), v.rounds)).collect();
    println!("  {}", line.join(", "));
    for (name, r) in [("off", &off), ("on", &on_run)] {
        let (atoms, books, nan, unmet) = checks(&r.e, &r.solves);
        println!("  warmth {name}: atoms (rows not of nature) {atoms:.1e} mol; books {books:.1e}; rows run with a NaN input price {nan}; unmet goods, all decades {unmet}");
    }
    if std::env::var("WARMTH_THREADS_CHECK").is_ok() {
        let one = rayon::ThreadPoolBuilder::new().num_threads(1).build().unwrap().install(|| run(&world, land.as_ref(), &s_on));
        println!("  warmth on: the run on one thread and on all is bit-identical: {}", bits(&one.solves) == bits(&on_run.solves));
    }

    // ------------------------------------------------------------------ pictures
    // energy a head as history counts it, 1750 to 1900: each carrier with warmth on, the totals off and on, and the ruler
    let total = |store: &BTreeMap<&'static str, Vec<f64>>| -> Vec<f64> { (0..years.len()).map(|i| store.values().map(|v| v[i]).sum()).collect() };
    // a carrier's line stops below 0.05 GJ a head, so the log axis keeps to what is drawn on
    let xy = |v: &[f64]| -> Vec<(f64, f64)> { years.iter().zip(v).filter(|p| *p.1 >= 0.05).map(|(y, x)| (*y as f64, *x)).collect() };
    let mut series: Vec<(String, Vec<(f64, f64)>)> = vec![("all, warmth off".to_string(), xy(&total(&series_off))), ("all, warmth on".to_string(), xy(&total(&series_on)))];
    for (k, v) in &series_on {
        if v.iter().any(|x| *x >= 0.05) {
            series.push((format!("{k}, warmth on"), xy(v)));
        }
    }
    if let Some(v) = series_off.get("coal") {
        series.push(("coal, warmth off".to_string(), xy(v)));
    }
    series.push(("ruler: energy_gj_ew (England and Wales)".to_string(), r_e.iter().filter(|p| p.0 <= 1900).map(|p| (p.0 as f64, p.1)).collect()));
    history::lines(&out.join("energy-by-source.png"), &format!("Energy a head as history counts it, GJ: {region}, others: {others}"), "year", "GJ a head a year", &series, false, true,
        "a ruler, never a target");
    let palette = [[150, 110, 60], [196, 110, 80], [60, 60, 70], [90, 90, 100], [200, 120, 40], [90, 140, 200], [220, 200, 60], [70, 110, 170], [130, 170, 80], [170, 170, 160],
        [120, 60, 140], [200, 160, 60]];
    let hs: Vec<(String, [u8; 3], Vec<f64>)> = hearth_series.iter().enumerate().map(|(i, (k, v))| (k.clone(), palette[i % palette.len()], v.clone())).collect();
    history::stacked(&out.join("warmth-by-hearth.png"), &format!("Heat a head by hearth, MJ (rooms and pots): {region}, others: {others}"), &all_years, &hs,
        "heat given to the room or the pot, after the hearth's loss");
    println!("\nfiles in {}", out.display());
}

/// The woods' use over their capacity by decade, warmth alone on, on earth's generic endowment, the played area (if given),
/// no-coal and scant-forest.
fn woods_picture(out: &Path, land: Option<&Land>, s: &Settings) {
    let mut s_on = s.clone();
    s_on.era.warmth = true;
    let mut series = Vec::new();
    let mut cases: Vec<(String, String, Option<&Land>)> = vec![("generic endowment".into(), "earth".into(), None)];
    if let Some(l) = land {
        cases.push((format!("played area {}", l.seed), "earth".into(), Some(l)));
    }
    cases.push(("no-coal".into(), "no-coal".into(), None));
    cases.push(("scant-forest".into(), "scant-forest".into(), None));
    println!("== the woods' use over their capacity, warmth alone on (wood cut a head, t; use; rent), by decade");
    for (name, world, l) in cases {
        let r = run(&world, l, &s_on);
        let mut pts = Vec::new();
        let mut line = Vec::new();
        for v in &r.solves {
            let (cut, uc, rent) = woods(&r.e, v);
            pts.push((v.year as f64, uc));
            if v.year % 50 == 0 {
                line.push(format!("{} {:.3} t, {:.2}, {:.3}", v.year, cut / history::people(v.year) / 1000.0, uc, rent));
            }
        }
        println!("  {name}: {}", line.join("; "));
        series.push((name, pts));
    }
    history::lines(&out.join("woods-use.png"), "The forest's use over its capacity, warmth on", "year", "use over capacity", &series, false, false, "1 is a forest cut to its yield");
    println!("files in {}", out.display());
}
