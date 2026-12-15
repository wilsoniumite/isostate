//! The air's measure (docs/designs/matter-warmth.md, "The air"): the history run three times on one region or world,
//! warmth off, warmth on with its walls alone, and warmth on with the air as well (`p.era.warmth_air`), with whatever
//! other switches are given, decade by decade from 1750 to 1950: energy a head as history counts it
//! (`history::energy_as_history`, through `rulers::measures`) against Warde's `energy_gj_ew`, coal's and wood's shares of
//! it against `coal_share_ew` and Warde's 1750 shares, the heat in rooms a head split between the walls and the air, and
//! the hearths that gave it. First the air's own numbers, hearth by hearth: air changes an hour, the ceiling, and the
//! heat a square metre's air takes through a thousand degree-days. Last the checks (atoms, books, unmet needs).
//!
//!   cargo run --profile work -p isostate-matter --example warmth_air -- [--world NAME] [--land FILE] [--set p.era.NAME=V ...] [--out DIR]
//!
//! `--world NAME` takes data/worlds/others/NAME.toml (earth, the generic endowment, by default); `--land FILE` one played
//! area (a land-N.bin that `crust_planets --lands DIR` keeps). `p.era.warmth` and `p.era.warmth_air` are set here.
//! `--out` gets air.csv, a line a decade and a run.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::PathBuf;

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

fn run(world: &str, land: Option<&Land>, s: &Settings) -> (Setup, Vec<Solve>) {
    let wf = worlds::load(&worlds::dir().join("others").join(format!("{world}.toml")));
    let e = worlds::setup_with(&wf, land, s);
    let opts = Opts { era: s.era.clone(), ..Opts::default() };
    let solves = history::run_with(&e.m, &e.top, &e.d, &e.pr, &opts);
    (e, solves)
}

/// Heat in rooms in a decade, MJ a year: (walls, air), and by hearth. A warmth row of the air's (one taking a hearth's
/// own heat) splits its heat by the hearth's air; a row on the room's heat (warmth without the air) is walls alone.
fn room_heat(e: &Setup, v: &Solve, end: f64) -> (f64, f64, BTreeMap<String, f64>) {
    let t = warmth::table();
    let room = e.m.good("prod:warmth:room");
    let own: Vec<(usize, &warmth::Hearth)> = t.hearth.iter().filter_map(|h| e.m.good(&format!("prod:{}", warmth::room_key(h))).map(|g| (g, h))).collect();
    let (mut walls, mut air) = (0.0, 0.0);
    let mut by = BTreeMap::new();
    for (r, row) in e.m.rows.iter().enumerate() {
        if row.class != "warmth" || v.x[r] <= 0.0 {
            continue;
        }
        let out: f64 = row.outs.iter().map(|o| o.1).sum::<f64>() * v.x[r];
        for &(i, q) in &row.ins {
            if Some(i) == room {
                walls += q * v.x[r];
                *by.entry("(the room's heat)".to_string()).or_insert(0.0) += q * v.x[r];
            } else if let Some(&(_, h)) = own.iter().find(|x| x.0 == i) {
                let a = warmth::air_mj(h, end) * out;
                air += a;
                walls += q * v.x[r] - a;
                *by.entry(h.name.clone()).or_insert(0.0) += q * v.x[r];
            }
        }
    }
    (walls, air, by)
}

fn ruler_pts(k: &str) -> Vec<(i32, f64)> {
    rulers::table().ruler(k).map(|r| r.points()).unwrap_or_default()
}

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let land_file = take(&mut args, "--land");
    let land: Option<Land> = land_file.as_ref().map(|f| Land::from_bytes(&std::fs::read(f).unwrap_or_else(|e| panic!("{f}: {e}"))).expect("not a land"));
    let world = take(&mut args, "--world").unwrap_or_else(|| "earth".into());
    let out = PathBuf::from(take(&mut args, "--out").unwrap_or_else(|| std::env::temp_dir().join("matter-warmth-air").to_string_lossy().into_owned()));
    let (_, s, rest) = Settings::from_args(&args);
    if !rest.is_empty() {
        panic!("not understood: {rest:?}");
    }
    std::fs::create_dir_all(&out).ok();
    let region = match &land {
        Some(l) => format!("played area of seed {}", l.seed),
        None if world == "earth" => "the generic endowment".into(),
        None => format!("world {world}, the generic endowment"),
    };
    let on: Vec<&str> = [("hand", s.era.hand), ("tasks", s.era.tasks), ("plant", s.era.plant), ("carting", s.era.carting), ("back", s.era.back), ("reach", s.era.reach),
        ("drilling", s.era.drilling), ("farms", s.era.farms)].iter().filter(|x| x.1).map(|x| x.0).collect();
    let others = if on.is_empty() { "none".to_string() } else { on.join(", ") };
    let end = s.era.warmth_end;
    println!("the air's measure; region {region}; other switches on: {others}; p.era.warmth_end {end}");

    // ------------------------------------------------------------------ the air's numbers, hearth by hearth
    let t = warmth::table();
    println!("\n== the air by hearth: air changes an hour while the room is kept warm, the ceiling (m) of the houses of its era,");
    println!("   the heat the air of a square metre takes through a thousand degree-days (MJ), and the hearth's efficiency");
    for h in t.hearth.iter().filter(|h| h.gives == "room") {
        println!("  {:<42} {:>5.2} ach {:>5.2} m (houses of {}) {:>7.1} MJ   eff {:.3}", h.name, t.num(&h.ach).pick(end), warmth::height(h.house, end), h.house, warmth::air_mj(h, end), t.eff(h, end));
    }

    let mut s_off = s.clone();
    s_off.era.warmth = false;
    s_off.era.warmth_air = false;
    let mut s_walls = s.clone();
    s_walls.era.warmth = true;
    s_walls.era.warmth_air = false;
    let mut s_air = s.clone();
    s_air.era.warmth = true;
    s_air.era.warmth_air = true;
    let t0 = std::time::Instant::now();
    let runs = [("off", run(&world, land.as_ref(), &s_off)), ("walls", run(&world, land.as_ref(), &s_walls)), ("air", run(&world, land.as_ref(), &s_air))];
    println!("\nmenus: {}; three runs {:.1} s of wall time", runs.iter().map(|(k, (e, _))| format!("{k} {} goods, {} rows", e.m.goods.len(), e.m.rows.len())).collect::<Vec<_>>().join("; "),
        t0.elapsed().as_secs_f64());

    // ------------------------------------------------------------------ energy against the rulers
    let (r_e, r_c, r_w) = (ruler_pts("energy_gj_ew"), ruler_pts("coal_share_ew"), ruler_pts("wood_share_ew_1750"));
    let pt = |pts: &[(i32, f64)], y: i32| pts.iter().find(|p| p.0 == y).map(|p| format!("{:.3}", p.1)).unwrap_or_default();
    println!("\n== energy a head as history counts it (GJ), coal's and wood's shares of it, warmth off, on with walls alone, on with the air;");
    println!("   beside Warde's energy_gj_ew, coal_share_ew and his 1750 wood share (England and Wales)");
    println!("  {:>4} | {:>6} {:>5} {:>5} | {:>6} {:>5} {:>5} | {:>6} {:>5} {:>5} | {:>6} {:>6} {:>6}", "year", "GJ", "coal", "wood", "GJ", "coal", "wood", "GJ", "coal", "wood", "E ew", "coal", "wood");
    println!("  {:>4} | {:^18} | {:^18} | {:^18} |", "", "warmth off", "walls", "walls and air");
    let mut csv = String::from("year,run,energy_hist_gj,coal_share_hist,wood_share_hist,wood_share_of_drawn,room_walls_mj,room_air_mj,unmet\n");
    let n_dec = runs[0].1 .1.len();
    for i in 0..n_dec {
        let y = runs[0].1 .1[i].year;
        if y > 1950 {
            break;
        }
        let mut line = format!("  {y:>4} |");
        for (k, (e, sv)) in &runs {
            let v = &sv[i];
            let m = rulers::measures(e, v);
            let g = |k: &str| m.get(k).unwrap_or(f64::NAN);
            write!(line, " {:>6.2} {:>5.3} {:>5.3} |", m.energy_hist_gj, g("coal_share_hist"), g("wood_share_hist")).unwrap();
            let (w, a, _) = room_heat(e, v, end);
            let n = history::people(y);
            writeln!(csv, "{y},{k},{:.6},{:.6},{:.6},{:.6},{:.4},{:.4},{}", m.energy_hist_gj, g("coal_share_hist"), g("wood_share_hist"), g("wood_share_of_drawn"), w / n, a / n, v.unmet.len()).unwrap();
        }
        write!(line, " {:>6} {:>6} {:>6}", pt(&r_e, y), pt(&r_c, y), pt(&r_w, y)).unwrap();
        println!("{line}");
    }

    // ------------------------------------------------------------------ the room's heat, walls and air, and the hearths
    println!("\n== heat in rooms a head (MJ), walls and air, warmth on with walls alone and with the air; and the hearths that gave it with the air");
    for i in 0..n_dec {
        let y = runs[0].1 .1[i].year;
        if y > 1950 || y % 20 != 10 && y % 50 != 0 {
            continue;
        }
        let n = history::people(y);
        let (w1, _, _) = room_heat(&runs[1].1 .0, &runs[1].1 .1[i], end);
        let (w2, a2, by) = room_heat(&runs[2].1 .0, &runs[2].1 .1[i], end);
        let tot: f64 = by.values().sum();
        let mix: Vec<String> = by.iter().filter(|x| *x.1 > 0.01 * tot).map(|(k, q)| format!("{k} {:.2}", q / tot)).collect();
        println!("  {y}: walls alone {:>6.0}; with the air: walls {:>6.0} air {:>6.0} (air {:.2} of it); {}", w1 / n, w2 / n, a2 / n, a2 / (w2 + a2).max(1e-12), mix.join(", "));
    }

    // ------------------------------------------------------------------ checks
    println!("\n== checks: atoms on rows not of nature, books, unmet goods over every decade");
    for (k, (e, sv)) in &runs {
        let n_el = e.d.el.n();
        let atoms = e.m.rows.iter().filter(|r| !e.m.from_nature(r)).map(|r| e.m.imbalance(r, n_el).iter().fold(0.0f64, |a, x| a.max(x.abs()))).fold(0.0, f64::max);
        let books = sv.iter().map(|v| v.books.0.max(v.books.1)).fold(0.0, f64::max);
        let unmet: usize = sv.iter().map(|v| v.unmet.len()).sum();
        let nan = sv.iter().map(|v| e.m.rows.iter().enumerate().filter(|(r, row)| v.x[*r] > 0.0 && row.ins.iter().any(|i| v.p.p[i.0].is_nan())).count()).sum::<usize>();
        println!("  {k:<6} atoms {atoms:.1e} books {books:.1e} unmet {unmet} NaN-priced inputs taken {nan}");
    }
    let f = out.join("air.csv");
    std::fs::write(&f, csv).unwrap();
    println!("\nwrote {}", f.display());
}
