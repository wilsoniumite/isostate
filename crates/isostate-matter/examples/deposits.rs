//! The deposits by depth (docs/designs/matter-deposits.md): what each deposit type holds in each band of
//! depth, and where matter's oil and gas come from when the history runs.
//!
//! cargo run --profile work -p isostate-matter --example deposits -- [--land FILE] [--lands DIR] [--out DIR] [--tag NAME]
//! cargo run --profile work -p isostate-matter --example deposits -- --run [--set p.era.NAME=1 ...] [--land FILE] [--out DIR] [--tag NAME]
//! cargo run --profile work -p isostate-matter --example deposits -- --draw-endowment OUT.png CSV ... | --draw-shares OUT.png oil|gas CSV ...
//! cargo run --profile work -p isostate-matter --example deposits -- --draw-types OUT.png coal|iron CSV ... | --draw-coal OUT.png hours|share CSV ... | --draw-cells OUT.png CSV
//!
//! Without `--run` it is plain arithmetic, no solve: for every type, the metal (t of its element) the region
//! holds in each band of `deposits::DEPTHS`, as the history run's ores have it (the generic endowment over
//! 40,000 km2, or with `--land` a played area of stage 2s at the k `data/crust.toml` holds), written to
//! `endowment-TAG.csv`; with `--land`, the bands the land file itself holds each type in (the globe's beds
//! clipped to the type's range when the file was made); with `--lands DIR`, the shallowest band of oil and of
//! gas in every `land-*.bin` there. A played area is only part of its planet.
//!
//! With `--run` it runs the history as `examples/depth.rs` does and prints, for each decade from 1850 to 1920,
//! oil's and gas's shares of energy as history counts it and of the fuels drawn, the band each is drawn from
//! with its share, the rent on each band's sites, and the rulers beside 1870 and 1900; matter's crude oil over
//! its bituminous coal a GJ; and the checks (atoms, books, unmet). It writes `oilgas-TAG.csv`. Then, for every decade, the
//! coals: coal's hours a tonne along the whole chain, its share of energy, iron and steel a head, the coal drawn from each band
//! with the deepest band in use and each rank's share, beside the read rulers; it writes `coal-TAG.csv`.
//!
//! The two `--draw-` forms draw a picture from such CSVs, one panel to a file.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use isostate_matter::deposits::DEPTHS;
use isostate_matter::history::{self, Opts, Solve};
use isostate_matter::menu::Kind;
use isostate_matter::picture::{palette, Image};
use isostate_matter::sites_land::Land;
use isostate_matter::worlds::{self, Setup};
use isostate_matter::{principles, rulers};

const BAND_NAMES: [&str; 5] = ["0-100", "100-500", "500-1500", "1500-3000", "3000-6000"];

fn band_of(depth: f64) -> usize {
    DEPTHS.iter().position(|&(a, b)| depth >= a && depth < b).unwrap_or(DEPTHS.len() - 1)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let get = |k: &str| args.iter().position(|a| a == k).and_then(|i| args.get(i + 1)).cloned();
    for (flag, f) in [("--draw-endowment", draw_endowment as fn(&Path, &[String])), ("--draw-shares", draw_shares), ("--draw-types", draw_types), ("--draw-coal", draw_coal), ("--draw-cells", draw_cells)] {
        if let Some(i) = args.iter().position(|a| a == flag) {
            f(Path::new(&args[i + 1]), &args[i + 2..]);
            return;
        }
    }
    let out = PathBuf::from(get("--out").unwrap_or_else(|| std::env::temp_dir().join("matter-deposits").to_string_lossy().into_owned()));
    std::fs::create_dir_all(&out).ok();
    let tag = get("--tag").unwrap_or_else(|| "run".into());
    let land: Option<Land> = get("--land").map(|f| read_land(&f));
    let mut settings = principles::Settings::default();
    for w in args.windows(2).filter(|w| w[0] == "--set" && w[1].starts_with("p.")) {
        let (k, v) = w[1][2..].split_once('=').expect("--set wants p.name=value");
        settings.set(k, v.parse().unwrap_or_else(|_| panic!("{v} is not a number"))).unwrap_or_else(|e| panic!("{e}"));
    }
    let earth = worlds::load(&worlds::dir().join("others").join("earth.toml"));
    let e = worlds::setup_with(&earth, land.as_ref(), &settings);
    let region = match &land {
        Some(l) => format!("played area of seed {} ({:.0} km2 of land)", l.seed, e.land_km2),
        None => format!("the generic endowment ({:.0} km2)", e.land_km2),
    };
    if args.iter().any(|a| a == "--run") {
        run(&e, &settings, &region, &out, &tag);
    } else {
        endowment(&e, land.as_ref(), &region, &out, &tag);
        if let Some(dir) = get("--lands") {
            lands(&e, Path::new(&dir));
        }
    }
}

fn read_land(f: &str) -> Land {
    Land::from_bytes(&std::fs::read(f).unwrap_or_else(|e| panic!("{f}: {e}"))).expect("not a land")
}

// ------------------------------------------------------------------------------------------ the endowment

/// The metal of each type by band, t: Σ over its ores of tonnes × the element's mass fraction.
fn metal_by_band(e: &Setup) -> Vec<[f64; 5]> {
    let mut m = vec![[0.0; 5]; e.d.deposits.len()];
    for o in &e.d.ores {
        if let Some(t) = o.tonnes {
            m[o.deposit][band_of(o.depth_m)] += t * o.grade_frac;
        }
    }
    m
}

fn endowment(e: &Setup, land: Option<&Land>, region: &str, out: &Path, tag: &str) {
    let m = metal_by_band(e);
    println!("the endowment by type and band, {region}: metal of the type's element, t, and each band's share of it");
    println!("{:<44} {:>8} {:>9} {:>11} | {}", "type", "element", "range m", "metal t", BAND_NAMES.map(|b| format!("{b:>9}")).join(" "));
    let mut csv = String::from("type,element,top_m,foot_m,metal_t,b0,b1,b2,b3,b4\n");
    for (i, t) in e.d.deposits.iter().enumerate() {
        let tot: f64 = m[i].iter().sum();
        let unbounded = e.d.ores.iter().any(|o| o.deposit == i && o.tonnes.is_none());
        let shares: Vec<String> = m[i].iter().map(|x| if tot > 0.0 && *x > 0.0 { format!("{:>9.4}", x / tot) } else { format!("{:>9}", "-") }).collect();
        let total = if unbounded { "unbounded".to_string() } else { format!("{tot:.4e}") };
        println!("{:<44} {:>8} {:>9} {:>11} | {}", t.name, t.element, format!("{:.0}-{:.0}", t.depth_m[0], t.depth_m[1]), total, shares.join(" "));
        let _ = writeln!(csv, "{},{},{},{},{:.6e},{}", t.name.replace(',', ";"), t.element, t.depth_m[0], t.depth_m[1], if unbounded { f64::NAN } else { tot }, m[i].iter().map(|x| format!("{x:.6e}")).collect::<Vec<_>>().join(","));
    }
    std::fs::write(out.join(format!("endowment-{tag}.csv")), csv).unwrap();
    // the shallow band's share for oil and gas, as the run's ores have it
    for name in ["oil field", "natural gas field"] {
        if let Some(i) = e.d.deposits.iter().position(|t| t.name == name) {
            let tot: f64 = m[i].iter().sum();
            println!("  {name}: the band 0-100 m holds {:.4} of the type's metal, 100-500 m {:.4} ({})", m[i][0] / tot.max(1e-300), m[i][1] / tot.max(1e-300),
                if e.d.deposits[i].depth_share.is_empty() { "spread evenly over each metre of the range" } else { "split by the type's depth_share" });
        }
    }
    if let Some(l) = land {
        println!("\nthe land file's own deposits by band (Σ intensity × rock, t; the globe's beds clipped to each type's range when the file was made):");
        let xv = land_bands(l, e.d.deposits.len());
        for (i, t) in e.d.deposits.iter().enumerate() {
            let tot: f64 = xv[i].iter().sum();
            if tot <= 0.0 {
                continue;
            }
            let shallow = xv[i].iter().position(|x| *x > 0.0).map(|b| BAND_NAMES[b]).unwrap_or("-");
            println!("  {:<44} shallowest band {:>9} m; {}", t.name, shallow, xv[i].iter().map(|x| format!("{:.2e}", x / tot)).collect::<Vec<_>>().join(" "));
        }
    }
    println!("\nwritten: {}", out.join(format!("endowment-{tag}.csv")).display());
}

/// Σ xvol_t of each type in each band of a land file.
fn land_bands(l: &Land, n: usize) -> Vec<[f64; 5]> {
    let mut xv = vec![[0.0; 5]; n];
    for cell in &l.deposits {
        for c in cell {
            if (c.ty as usize) < n {
                xv[c.ty as usize][(c.band as usize).min(4)] += c.xvol_t;
            }
        }
    }
    xv
}

fn lands(e: &Setup, dir: &Path) {
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir).unwrap().filter_map(|f| f.ok().map(|f| f.path())).filter(|p| p.file_name().is_some_and(|n| n.to_string_lossy().starts_with("land-") && n.to_string_lossy().ends_with(".bin"))).collect();
    files.sort();
    println!("\nthe shallowest band in which each land file holds oil and gas, and each band's share of the type's rock (a played area is only part of its planet):");
    for f in files {
        let l = read_land(&f.to_string_lossy());
        let xv = land_bands(&l, e.d.deposits.len());
        let mut parts = Vec::new();
        for name in ["oil field", "natural gas field"] {
            let i = e.d.deposits.iter().position(|t| t.name == name).unwrap();
            let tot: f64 = xv[i].iter().sum();
            let shallow = xv[i].iter().position(|x| *x > 0.0).map(|b| BAND_NAMES[b]).unwrap_or("none");
            parts.push(format!("{name}: from {shallow} m ({})", if tot > 0.0 { xv[i].iter().map(|x| format!("{:.2e}", x / tot)).collect::<Vec<_>>().join(" ") } else { "-".into() }));
        }
        println!("  seed {:>3} at {:.1} N {:.1} E: {}", l.seed, l.lat, l.lon, parts.join("; "));
    }
}

// ------------------------------------------------------------------------------------------ the run

const FLUIDS: [(&str, &str); 2] = [("oil", "oil field"), ("gas", "natural gas field")];

/// For one decade: the fluid's tonnes drawn from each band (Σ over mine rows of the ore made × its valuable
/// minerals' share), and each band's typical site's rent (h a tonne of ore) and use over capacity.
fn drawn_by_band(e: &Setup, v: &Solve, ty: &str) -> ([f64; 5], [Option<(f64, f64)>; 5]) {
    let mut t = [0.0; 5];
    let mut rent = [None; 5];
    for (r, row) in e.m.rows.iter().enumerate() {
        if row.class != "mine" || v.x[r] <= 0.0 {
            continue;
        }
        if let Kind::Ore(i) = e.m.goods[row.main].kind {
            let o = &e.d.ores[i];
            if e.d.deposits[o.deposit].name == ty {
                let val: f64 = o.minerals.iter().take(o.n_valuable).map(|m| m.1).sum();
                t[band_of(o.depth_m)] += v.x[r] * row.out_of(row.main) * val;
            }
        }
    }
    for o in &e.d.ores {
        if e.d.deposits[o.deposit].name != ty || o.grade != "typical" {
            continue;
        }
        if let Some(s) = e.m.sites.iter().position(|s| s.name == o.name) {
            let fill = v.caps[s].map_or(f64::NAN, |c| v.used[s] / c.max(1e-300));
            rent[band_of(o.depth_m)] = Some((v.rent[s] * 1000.0, fill));
        }
    }
    (t, rent)
}

fn run(e: &Setup, settings: &principles::Settings, region: &str, out: &Path, tag: &str) {
    let s = &settings.era;
    let on: Vec<&str> = [("hand", s.hand), ("tasks", s.tasks), ("plant", s.plant), ("carting", s.carting), ("back", s.back), ("reach", s.reach), ("drilling", s.drilling)]
        .iter().filter(|x| x.1).map(|x| x.0).collect();
    println!("region: {region}; switches on: {}", if on.is_empty() { "none".into() } else { on.join(", ") });
    let opts = Opts { era: settings.era.clone(), ..Opts::default() };
    let t0 = std::time::Instant::now();
    let solves = history::run_with(&e.m, &e.top, &e.d, &e.pr, &opts);
    println!("the run: {} decades in {:.1} s of wall time", solves.len(), t0.elapsed().as_secs_f64());
    let ru = rulers::table();
    let point = |key: &str, y: i32| ru.ruler(key).and_then(|r| r.points().into_iter().find(|p| p.0 == y)).map(|p| p.1);
    let mut csv = String::from("year,oil_hist,gas_hist,oil_drawn,gas_drawn,oil_b0,oil_b1,oil_b2,oil_b3,oil_b4,gas_b0,gas_b1,gas_b2,gas_b3,gas_b4\n");
    println!("\noil and gas, 1850 to 1920: share of energy as history counts it (oil_share_hist, gas_share_hist) and of the fuels drawn");
    println!("(oil_share_of_drawn, gas_share_of_drawn); then, for each, the share drawn from each band (0-100, 100-500, 500-1500, 1500-3000, 3000-6000 m)");
    println!("and each band's typical site's rent, h a tonne of ore, with its use over capacity");
    for v in solves.iter().filter(|v| (1850..=1920).contains(&v.year)) {
        let me = rulers::measures(e, v);
        let g = |k: &str| me.get(k).unwrap_or(f64::NAN);
        println!("  {}: energy oil {:.5} gas {:.5}; fuels drawn oil {:.5} gas {:.5}", v.year, g("oil_share_hist"), g("gas_share_hist"), g("oil_share_of_drawn"), g("gas_share_of_drawn"));
        let mut row = format!("{},{},{},{},{}", v.year, g("oil_share_hist"), g("gas_share_hist"), g("oil_share_of_drawn"), g("gas_share_of_drawn"));
        for (fluid, ty) in FLUIDS {
            let (t, rent) = drawn_by_band(e, v, ty);
            let tot: f64 = t.iter().sum();
            let bands: Vec<String> = (0..5).map(|b| {
                let sh = if tot > 0.0 { t[b] / tot } else { 0.0 };
                let r = rent[b].map_or("no site".into(), |(r, f)| format!("rent {r:.3} h, use {f:.2}"));
                format!("{} m {:.3} ({r})", BAND_NAMES[b], sh)
            }).collect();
            println!("      {fluid}: {}", bands.join("; "));
            for b in 0..5 {
                let _ = write!(row, ",{}", if tot > 0.0 { t[b] / tot } else { 0.0 });
            }
        }
        let _ = writeln!(csv, "{row}");
    }
    println!("\nbeside the rulers (reported, never required):");
    for y in [1870, 1900] {
        let Some(v) = solves.iter().find(|v| v.year == y) else { continue };
        let me = rulers::measures(e, v);
        let g = |k: &str| me.get(k).unwrap_or(f64::NAN);
        let fmt = |x: Option<f64>| x.map_or("no point".to_string(), |x| format!("{x}"));
        println!("  {y}: oil of all energy {:.5} (oil_share_ew, England and Wales: {}); oil of fuels drawn {:.5} (oil_share_fuels_us, the United States: {}); gas {:.5} of all energy, {:.5} of fuels drawn: no ruler",
            g("oil_share_hist"), fmt(point("oil_share_ew", y)), g("oil_share_of_drawn"), fmt(point("oil_share_fuels_us", y)), g("gas_share_hist"), g("gas_share_of_drawn"));
        // crude oil over bituminous coal a GJ at the source, by the crate's own heats (history::heating_value)
        let crude = e.m.good("min:crude oil");
        let coal_ore = rulers::coal_good(e);
        let coal_min = e.m.good("min:bituminous coal (dry and ash-free)");
        let gj = |g: Option<usize>| g.map(|g| v.p.p[g] / history::heating_value(&e.d, &e.m, g) * 1000.0);
        let (c, o, m) = (gj(crude), gj(coal_ore), gj(coal_min));
        let ratio = |a: Option<f64>, b: Option<f64>| match (a, b) { (Some(a), Some(b)) if a.is_finite() && b.is_finite() && b > 0.0 => format!("{:.3}", a / b), _ => "-".into() };
        println!("     crude oil {} h a GJ; bituminous coal as mined {} h a GJ, as the mineral {} h a GJ; crude over coal as mined {} (over the mineral {}); oil_over_coal_gj_us {} (the ruler is unchecked, its value unread): not counted",
            c.map_or("-".into(), |x| format!("{x:.4}")), o.map_or("-".into(), |x| format!("{x:.4}")), m.map_or("-".into(), |x| format!("{x:.4}")), ratio(c, o), ratio(c, m), fmt(point("oil_over_coal_gj_us", y)));
        // what takes the crude oil and the methane: the five rows taking most, with their share of the good taken
        for key in ["min:crude oil", "min:methane"] {
            let Some(g) = e.m.good(key) else { continue };
            let mut takes: Vec<(String, f64)> = e.m.rows.iter().enumerate().filter(|(r, _)| v.x[*r] > 0.0).map(|(r, row)| (row.name.clone(), v.x[r] * row.in_of(g))).filter(|t| t.1 > 0.0).collect();
            let tot: f64 = takes.iter().map(|t| t.1).sum();
            takes.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
            println!("     {} is taken by: {}", &key[4..], takes.iter().take(5).map(|t| format!("{} {:.3}", t.0, t.1 / tot.max(1e-300))).collect::<Vec<_>>().join("; "));
        }
    }
    coal(e, &solves, out, tag);
    let n_el = e.d.el.n();
    let atoms = history::atoms(&e.m, n_el);
    let books = solves.iter().map(|v| v.books.0.max(v.books.1)).fold(0.0, f64::max);
    let unmet: Vec<String> = solves.iter().filter(|v| !v.unmet.is_empty()).map(|v| format!("{}: {}", v.year, v.unmet.iter().map(|&g| e.m.goods[g].name.clone()).collect::<Vec<_>>().join(", "))).collect();
    let rounds: usize = solves.iter().map(|v| v.rounds).sum();
    let capped: Vec<i32> = solves.iter().filter(|v| !v.settled).map(|v| v.year).collect();
    println!("\nchecks: atoms {atoms:.1e} mol on the built menu; books, worst of every decade {books:.1e}; unmet {}; rounds {rounds} in all, not settled in {:?}",
        if unmet.is_empty() { "none".into() } else { unmet.join("; ") }, capped);
    std::fs::write(out.join(format!("oilgas-{tag}.csv")), csv).unwrap();
    println!("written: {}", out.join(format!("oilgas-{tag}.csv")).display());
}

// ------------------------------------------------------------------------------------------ the coals

const COALS: [&str; 4] = ["lignite field", "sub-bituminous coal field", "bituminous coal field", "anthracite field"];
const IRONS: [&str; 4] = ["banded iron formation", "ironstone of the coal measures", "oolitic ironstone", "titaniferous magnetite"];

/// Every decade of the run: coal's hours a tonne (the whole chain's, `coal_hours_chain`), coal's share of all energy as history
/// counts it and of the fuels drawn, iron and steel a head; the coal drawn from each band (the four coals together, t of coal as
/// the mineral) and the deepest band any coal is drawn from; each coal's share of the coal drawn; and the read rulers at their
/// years (reported, never required). It writes `coal-TAG.csv`.
fn coal(e: &Setup, solves: &[Solve], out: &Path, tag: &str) {
    let ru = rulers::table();
    let points = |pick: &dyn Fn(&rulers::Ruler) -> bool| -> Vec<(i32, f64, String)> {
        let mut v: Vec<(i32, f64, String)> = ru.ruler.iter().filter(|r| r.is_compared() && pick(r)).flat_map(|r| r.points().into_iter().map(move |p| (p.0, p.1, r.key.clone()))).collect();
        v.sort_by_key(|x| x.0);
        v
    };
    let coal_hours = points(&|r| r.kind == "coal");
    let coal_share = points(&|r| r.key == "coal_share_ew" || r.key == "coal_share_fuels_us");
    let iron = points(&|r| r.measure == "iron_steel_kg");
    let mut csv = String::from("year,coal_hours_chain,coal_share_hist,coal_share_of_drawn,iron_steel_kg,coal_t,b0,b1,b2,b3,b4,deepest,lignite,sub_bituminous,bituminous,anthracite\n");
    println!("\nthe coals, every decade: coal's hours a tonne, the whole chain's (coal_hours_chain); coal's share of all energy as history counts it");
    println!("(coal_share_hist) and of the fuels drawn (coal_share_of_drawn); iron and steel a head, kg; then the coal drawn from each band");
    println!("(0-100, 100-500, 500-1500, 1500-3000, 3000-6000 m; the four coals together, as the mineral), the deepest band in use, and each rank's share");
    for v in solves {
        let me = rulers::measures(e, v);
        let g = |k: &str| me.get(k).unwrap_or(f64::NAN);
        let mut t = [0.0; 5];
        let mut by = [0.0; 4];
        let mut kb = [[0.0; 5]; 4];
        for (r, row) in e.m.rows.iter().enumerate() {
            if row.class != "mine" || v.x[r] <= 0.0 {
                continue;
            }
            if let Kind::Ore(i) = e.m.goods[row.main].kind {
                let o = &e.d.ores[i];
                if let Some(k) = COALS.iter().position(|c| *c == e.d.deposits[o.deposit].name) {
                    let val: f64 = o.minerals.iter().take(o.n_valuable).map(|m| m.1).sum();
                    let q = v.x[r] * row.out_of(row.main) * val;
                    t[band_of(o.depth_m)] += q;
                    by[k] += q;
                    kb[k][band_of(o.depth_m)] += q;
                }
            }
        }
        let tot: f64 = t.iter().sum();
        let deepest = t.iter().rposition(|x| *x > 1e-9 * tot.max(1e-300)).filter(|_| tot > 0.0);
        let sh = |x: f64| if tot > 0.0 { x / tot } else { 0.0 };
        let here: Vec<String> = coal_hours.iter().chain(coal_share.iter()).chain(iron.iter()).filter(|p| (p.0 - v.year).abs() < 5).map(|p| format!("{} {} ({})", p.2, fmt4(p.1), p.0)).collect();
        println!("  {}: coal {} h/t, {} of energy, {} of fuels drawn; iron and steel {} kg; coal drawn {:.4e} t: {}; deepest {}; lignite {:.3} sub-bituminous {:.3} bituminous {:.3} anthracite {:.3}{}",
            v.year, fmt4(g("coal_hours_chain")), fmt4(g("coal_share_hist")), fmt4(g("coal_share_of_drawn")), fmt4(g("iron_steel_kg")), tot,
            (0..5).map(|b| format!("{:.3}", sh(t[b]))).collect::<Vec<_>>().join(" "), deepest.map_or("none", |b| BAND_NAMES[b]),
            sh(by[0]), sh(by[1]), sh(by[2]), sh(by[3]), if here.is_empty() { String::new() } else { format!("\n      beside: {}", here.join("; ")) });
        // each rank's coal by band, a share of all the coal drawn
        let ranks: Vec<String> = (0..4).filter(|&k| by[k] > 0.0).map(|k| format!("{} {}", COALS[k].replace(" field", ""), (0..5).map(|b| format!("{:.3}", sh(kb[k][b]))).collect::<Vec<_>>().join("/"))).collect();
        if !ranks.is_empty() {
            println!("      by rank and band: {}", ranks.join("; "));
        }
        let _ = writeln!(csv, "{},{},{},{},{},{},{},{},{},{},{},{}", v.year, g("coal_hours_chain"), g("coal_share_hist"), g("coal_share_of_drawn"), g("iron_steel_kg"), tot,
            (0..5).map(|b| format!("{}", sh(t[b]))).collect::<Vec<_>>().join(","), deepest.map_or(-1, |b| b as i64), sh(by[0]), sh(by[1]), sh(by[2]), sh(by[3]));
    }
    std::fs::write(out.join(format!("coal-{tag}.csv")), csv).unwrap();
    println!("written: {}", out.join(format!("coal-{tag}.csv")).display());
}

fn fmt4(x: f64) -> String {
    if !x.is_finite() { "-".into() } else if x.abs() >= 100.0 { format!("{x:.1}") } else { format!("{x:.4}") }
}

// ------------------------------------------------------------------------------------------ pictures

fn read_csv(path: &str) -> (Vec<String>, Vec<Vec<String>>) {
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let mut lines = text.lines();
    let head: Vec<String> = lines.next().unwrap().split(',').map(String::from).collect();
    (head, lines.map(|l| l.split(',').map(String::from).collect()).collect())
}

fn label_of(path: &str) -> String {
    Path::new(path).file_stem().unwrap().to_string_lossy().splitn(2, '-').nth(1).unwrap_or("").to_uppercase()
}

/// Oil's and gas's metal by band, one group of bars for each CSV (an `endowment-TAG.csv`), t on a log scale.
fn draw_endowment(png: &Path, csvs: &[String]) {
    let (w, h) = (1200usize, 760usize);
    let mut img = Image::new(w, h, [250, 248, 240]);
    img.text(40, 16, "OIL AND GAS BY BAND OF DEPTH, T OF CARBON IN DEPOSITS", 3, [40, 40, 40]);
    let data: Vec<(String, Vec<f64>, Vec<f64>)> = csvs.iter().map(|p| {
        let (_, rows) = read_csv(p);
        let get = |n: &str| rows.iter().find(|r| r[0] == n).map(|r| r[5..10].iter().map(|x| x.parse::<f64>().unwrap_or(0.0)).collect()).unwrap_or_else(|| vec![0.0; 5]);
        (label_of(p), get("oil field"), get("natural gas field"))
    }).collect();
    let all: Vec<f64> = data.iter().flat_map(|d| d.1.iter().chain(d.2.iter()).cloned()).filter(|x| *x > 0.0).collect();
    let lo = all.iter().cloned().fold(f64::INFINITY, f64::min).log10().floor();
    let hi = all.iter().cloned().fold(0.0, f64::max).log10().ceil().max(lo + 1.0);
    let (l, r, t, b) = (120i64, 1170i64, 70i64, 620i64);
    let yv = |x: f64| b - ((x.log10() - lo) / (hi - lo) * (b - t) as f64) as i64;
    for dec in (lo as i32)..=(hi as i32) {
        let y = yv(10f64.powi(dec));
        img.line(l, y, r, y, [215, 210, 200]);
        img.text(10, (y - 4).max(0) as usize, &format!("1E{dec} T"), 2, [90, 90, 90]);
    }
    let groups = 5 * 2;
    let gw = (r - l) / groups as i64;
    let bw = (gw - 12) / data.len().max(1) as i64;
    for (k, &(fluid, idx)) in [("OIL", 1usize), ("GAS", 2usize)].iter().enumerate() {
        for band in 0..5 {
            let g0 = l + ((k * 5 + band) as i64) * gw + 6;
            for (j, d) in data.iter().enumerate() {
                let v = if idx == 1 { d.1[band] } else { d.2[band] };
                if v > 0.0 {
                    img.rect(g0 + j as i64 * bw, yv(v), g0 + (j as i64 + 1) * bw - 2, b, palette(j));
                }
            }
            img.text(g0 as usize, (b + 8) as usize, BAND_NAMES[band], 1, [60, 60, 60]);
            img.text(g0 as usize, (b + 20) as usize, fluid, 2, [60, 60, 60]);
        }
    }
    img.text(l as usize, (b + 40) as usize, "BANDS IN METRES; NO BAR: NONE IN THAT BAND", 2, [60, 60, 60]);
    for (j, d) in data.iter().enumerate() {
        let x = l as usize + j * 260;
        img.rect(x as i64, (b + 70) as i64, x as i64 + 24, (b + 82) as i64, palette(j));
        img.text(x + 32, b as usize + 72, &d.0, 2, [40, 40, 40]);
    }
    img.save(png).unwrap();
    println!("drawn: {}", png.display());
}

/// Oil's or gas's share of energy as history counts it, 1850 to 1920, one line for each CSV (an
/// `oilgas-TAG.csv`), on a log scale from 1e-5.
fn draw_shares(png: &Path, args: &[String]) {
    let (fluid, csvs) = (args[0].as_str(), &args[1..]);
    let col = if fluid == "gas" { 2usize } else { 1usize };
    let (w, h) = (1200usize, 800usize);
    let mut img = Image::new(w, h, [250, 248, 240]);
    img.text(40, 16, &format!("{}: SHARE OF ALL ENERGY AS HISTORY COUNTS IT", fluid.to_uppercase()), 3, [40, 40, 40]);
    let (l, r, t, b) = (120i64, 1170i64, 70i64, 640i64);
    let (lo, hi) = (-5.0f64, 0.0f64);
    let xv = |y: f64| l + ((y - 1850.0) / 70.0 * (r - l) as f64) as i64;
    let yv = |x: f64| b - ((x.max(1e-5).log10() - lo) / (hi - lo) * (b - t) as f64) as i64;
    for dec in (lo as i32)..=(hi as i32) {
        let y = yv(10f64.powi(dec));
        img.line(l, y, r, y, [215, 210, 200]);
        img.text(10, (y - 4).max(0) as usize, &format!("1E{dec}"), 2, [90, 90, 90]);
    }
    for y in (1850..=1920).step_by(10) {
        img.line(xv(y as f64), t, xv(y as f64), b, [225, 220, 210]);
        img.text((xv(y as f64) - 14) as usize, (b + 8) as usize, &y.to_string(), 2, [90, 90, 90]);
    }
    // the ruler: England and Wales 1870, oil of all energy (gas has none)
    if col == 1 {
        let ew = (xv(1870.0), yv(0.00037));
        img.rect(ew.0 - 5, ew.1 - 5, ew.0 + 5, ew.1 + 5, [0, 0, 0]);
        img.text((ew.0 + 10) as usize, (ew.1 - 4) as usize, "THE RULER: ENGLAND AND WALES, 1870", 2, [0, 0, 0]);
    }
    for (j, p) in csvs.iter().enumerate() {
        let (_, rows) = read_csv(p);
        let c = palette(j);
        let pts: Vec<(i64, i64)> = rows.iter().map(|r| (xv(r[0].parse().unwrap()), yv(r[col].parse().unwrap_or(0.0)))).collect();
        for w2 in pts.windows(2) {
            img.thick(w2[0].0, w2[0].1, w2[1].0, w2[1].1, if j < 3 { 2 } else { 4 }, c);
        }
        let x = l as usize + (j % 3) * 350;
        let y = b as usize + 40 + (j / 3) * 22;
        img.rect(x as i64, y as i64, x as i64 + 24, y as i64 + 12, c);
        img.text(x + 32, y + 2, &label_of(p), 2, [40, 40, 40]);
    }
    img.text(l as usize, (b + 100) as usize, "A SHARE BELOW 1E-5 IS DRAWN AT 1E-5", 2, [60, 60, 60]);
    img.save(png).unwrap();
    println!("drawn: {}", png.display());
}

/// The four coals' or the four iron ores' metal by band, one group of bars for each CSV (an `endowment-TAG.csv`), t on a log scale.
fn draw_types(png: &Path, args: &[String]) {
    let (group, csvs) = (args[0].as_str(), &args[1..]);
    let (names, title) = if group == "iron" { (IRONS, "THE IRON ORES BY BAND OF DEPTH, T OF FE (V FOR TITANIFEROUS MAGNETITE)") } else { (COALS, "THE COALS BY BAND OF DEPTH, T OF CARBON IN DEPOSITS") };
    let short = |n: &str| n.replace(" field", "").replace(" of the coal measures", " (coal measures)").to_uppercase();
    let (w, h) = (1400usize, 800usize);
    let mut img = Image::new(w, h, [250, 248, 240]);
    img.text(40, 16, title, 3, [40, 40, 40]);
    let data: Vec<(String, Vec<Vec<f64>>)> = csvs.iter().map(|p| {
        let (_, rows) = read_csv(p);
        let get = |n: &str| rows.iter().find(|r| r[0] == n.replace(',', ";")).map(|r| r[5..10].iter().map(|x| x.parse::<f64>().unwrap_or(0.0)).collect()).unwrap_or_else(|| vec![0.0; 5]);
        (label_of(p), names.iter().map(|n| get(n)).collect())
    }).collect();
    let all: Vec<f64> = data.iter().flat_map(|d| d.1.iter().flatten().cloned()).filter(|x| *x > 0.0).collect();
    let lo = all.iter().cloned().fold(f64::INFINITY, f64::min).log10().floor();
    let hi = all.iter().cloned().fold(0.0, f64::max).log10().ceil().max(lo + 1.0);
    let (l, r, t, b) = (120i64, 1380i64, 70i64, 620i64);
    let yv = |x: f64| b - ((x.log10() - lo) / (hi - lo) * (b - t) as f64) as i64;
    for dec in (lo as i32)..=(hi as i32) {
        let y = yv(10f64.powi(dec));
        img.line(l, y, r, y, [215, 210, 200]);
        img.text(10, (y - 4).max(0) as usize, &format!("1E{dec} T"), 2, [90, 90, 90]);
    }
    let gw = (r - l) / 20;
    let bw = (gw - 6) / data.len().max(1) as i64;
    for k in 0..4 {
        let x0 = l + (k * 5) as i64 * gw;
        img.line(x0, t, x0, b + 40, [180, 175, 165]);
        img.text(x0 as usize + 4, (b + 32) as usize, &short(names[k]), 2, [40, 40, 40]);
        for band in 0..5 {
            let g0 = x0 + band as i64 * gw + 3;
            for (j, d) in data.iter().enumerate() {
                let v = d.1[k][band];
                if v > 0.0 {
                    img.rect(g0 + j as i64 * bw, yv(v), g0 + (j as i64 + 1) * bw - 1, b, palette(j));
                }
            }
            img.text(g0 as usize, (b + 8) as usize, BAND_NAMES[band], 1, [60, 60, 60]);
        }
    }
    img.text(l as usize, (b + 60) as usize, "BANDS IN METRES (0-100, 100-500, 500-1500, 1500-3000, 3000-6000); NO BAR: NONE IN THAT BAND", 2, [60, 60, 60]);
    for (j, d) in data.iter().enumerate() {
        let x = l as usize + j * 300;
        img.rect(x as i64, (b + 90) as i64, x as i64 + 24, (b + 102) as i64, palette(j));
        img.text(x + 32, b as usize + 92, &d.0, 2, [40, 40, 40]);
    }
    img.save(png).unwrap();
    println!("drawn: {}", png.display());
}

/// Coal's hours a tonne along the whole chain (`hours`, log scale) or coal's share of all energy as history counts it (`share`),
/// every decade from 1750 to 2050, one line for each CSV (a `coal-TAG.csv`), with the read rulers' points as black squares
/// (coal's share: England and Wales as squares, the United States's share of the fuels drawn as diamonds, which the lines do
/// not draw: set beside them by eye only).
fn draw_coal(png: &Path, args: &[String]) {
    let (what, csvs) = (args[0].as_str(), &args[1..]);
    let ru = rulers::table();
    let (w, h) = (1300usize, 820usize);
    let mut img = Image::new(w, h, [250, 248, 240]);
    let hours = what == "hours";
    img.text(40, 16, if hours { "COAL: HOURS A TONNE ALONG THE WHOLE CHAIN (BITUMINOUS, AS MINED)" } else { "COAL: SHARE OF ALL ENERGY AS HISTORY COUNTS IT" }, 3, [40, 40, 40]);
    let (l, r, t, b) = (120i64, 1270i64, 70i64, 640i64);
    let (lo, hi) = if hours { (-1.0f64, 2.0f64) } else { (-3.0, 0.0) };
    let xv = |y: f64| l + ((y - 1750.0) / 300.0 * (r - l) as f64) as i64;
    let yv = |x: f64| b - (((x.max(10f64.powf(lo))).log10() - lo) / (hi - lo) * (b - t) as f64).min((b - t) as f64) as i64;
    for dec in (lo as i32)..=(hi as i32) {
        let y = yv(10f64.powi(dec));
        img.line(l, y, r, y, [215, 210, 200]);
        img.text(10, (y - 4).max(0) as usize, &format!("1E{dec}{}", if hours { " H" } else { "" }), 2, [90, 90, 90]);
    }
    for y in (1750..=2050).step_by(50) {
        img.line(xv(y as f64), t, xv(y as f64), b, [225, 220, 210]);
        img.text((xv(y as f64) - 14) as usize, (b + 8) as usize, &y.to_string(), 2, [90, 90, 90]);
    }
    let col = if hours { 1usize } else { 2usize };
    for (j, p) in csvs.iter().enumerate() {
        let (_, rows) = read_csv(p);
        let c = palette(j);
        let pts: Vec<(i64, i64)> = rows.iter().filter_map(|r| r[col].parse::<f64>().ok().filter(|v| v.is_finite()).map(|v| (xv(r[0].parse().unwrap()), yv(v)))).collect();
        for w2 in pts.windows(2) {
            img.thick(w2[0].0, w2[0].1, w2[1].0, w2[1].1, if j < 3 { 2 } else { 4 }, c);
        }
        let x = l as usize + (j % 3) * 380;
        let y = b as usize + 40 + (j / 3) * 22;
        img.rect(x as i64, y as i64, x as i64 + 24, y as i64 + 12, c);
        img.text(x + 32, y + 2, &label_of(p), 2, [40, 40, 40]);
    }
    for rl in ru.ruler.iter().filter(|rl| rl.is_compared() && if hours { rl.kind == "coal" } else { rl.key == "coal_share_ew" || rl.key == "coal_share_fuels_us" }) {
        let us = rl.key == "coal_share_fuels_us";
        for (y, v) in rl.points() {
            let (x, yy) = (xv(y as f64), yv(v));
            if us {
                for d in 0..6i64 {
                    img.line(x - d, yy - 6 + d, x + d, yy - 6 + d, [0, 0, 0]);
                    img.line(x - d, yy + 6 - d, x + d, yy + 6 - d, [0, 0, 0]);
                }
            } else {
                img.rect(x - 5, yy - 5, x + 5, yy + 5, [0, 0, 0]);
            }
        }
    }
    img.text(l as usize, (b + 100) as usize, if hours { "BLACK SQUARES: THE READ COAL LINES (HOURS A TONNE)" } else { "SQUARES: ENGLAND AND WALES, ALL ENERGY; DIAMONDS: THE UNITED STATES, OF FUELS DRAWN" }, 2, [0, 0, 0]);
    img.save(png).unwrap();
    println!("drawn: {}", png.display());
}

/// The deposits' cells of the open check, before and after: one row to a cell, matter's value over the source's on a log
/// scale from a hundredth to a hundred times, a hollow square before and a filled one after (a filled diamond where the
/// value after was written from the snapshot itself, a transcription, which agrees by construction). The CSV
/// (`cell,before,after,kind`, kind `t` for a transcription, `r` for a reading) is written from open_check's report.
fn draw_cells(png: &Path, args: &[String]) {
    let (_, rows) = read_csv(&args[0]);
    let (w, h) = (1300usize, 140 + 24 * rows.len());
    let mut img = Image::new(w, h, [250, 248, 240]);
    img.text(20, 16, "THE DEPOSITS' CELLS OF THE OPEN CHECK: MATTER OVER THE 1993 DATA", 3, [40, 40, 40]);
    let (l, r, t) = (520i64, 1260i64, 70i64);
    let xv = |x: f64| l + ((x.max(0.01).min(100.0).log10() + 2.0) / 4.0 * (r - l) as f64) as i64;
    let b = t + 24 * rows.len() as i64;
    for (v, lab) in [(0.01, "0.01"), (0.1, "0.1"), (0.95, ""), (1.0, "1"), (1.05, ""), (10.0, "10"), (100.0, "100")] {
        let c = if lab.is_empty() { [235, 225, 200] } else { [210, 205, 195] };
        img.line(xv(v), t - 6, xv(v), b, c);
        if !lab.is_empty() {
            img.text((xv(v) - 8).max(0) as usize, (b + 6) as usize, lab, 2, [90, 90, 90]);
        }
    }
    for (i, row) in rows.iter().enumerate() {
        let y = t + 24 * i as i64 + 8;
        img.text(10, (y - 5) as usize, &row[0].to_uppercase(), 1, [40, 40, 40]);
        let before: f64 = row[1].parse().unwrap_or(f64::NAN);
        let after: f64 = row[2].parse().unwrap_or(f64::NAN);
        if before.is_finite() {
            let x = xv(before);
            img.line(x - 5, y - 5, x + 5, y - 5, [31, 119, 180]);
            img.line(x - 5, y + 5, x + 5, y + 5, [31, 119, 180]);
            img.line(x - 5, y - 5, x - 5, y + 5, [31, 119, 180]);
            img.line(x + 5, y - 5, x + 5, y + 5, [31, 119, 180]);
        }
        if after.is_finite() {
            let x = xv(after);
            if row[3] == "t" {
                for d in 0..6i64 {
                    img.line(x - d, y - 6 + d, x + d, y - 6 + d, [214, 39, 40]);
                    img.line(x - d, y + 6 - d, x + d, y + 6 - d, [214, 39, 40]);
                }
            } else {
                img.rect(x - 5, y - 5, x + 5, y + 5, [214, 39, 40]);
            }
        }
    }
    let y = (b + 34) as usize;
    img.text(20, y, "HOLLOW BLUE: BEFORE; RED SQUARE: AFTER, READ; RED DIAMOND: AFTER, A TRANSCRIPTION OF THE 1993 DATA ITSELF", 2, [40, 40, 40]);
    img.text(20, y + 22, "PALE LINES: WITHIN 5 PER CENT; ENDS CLIPPED AT 0.01 AND 100", 2, [40, 40, 40]);
    img.save(png).unwrap();
    println!("drawn: {}", png.display());
}
