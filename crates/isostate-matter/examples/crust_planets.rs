//! The crust on whole planets: each planet made and worn as the game makes it,
//! every deposit rule laid over it, the books of the crust (each element in
//! the deposits against its abundance times the crust), a map of the deposits,
//! and the played area handed over with its deposits and kept on disk for the
//! sites (`crust_sites`).
//!
//! cargo run --profile work -p isostate-matter --example crust_planets -- [--seeds 1-8] [--gate]
//!   [--out DIR] [--lands DIR] [--calibrate FILE] [--set name=value ...] [--world FILE] [--old-land]
//!
//! Each planet is made with the game's land, the lowland laid on the globe's default
//! (`crust::game_land`, since 15 December 2026); `--old-land` makes it with the globe's default alone, the
//! land of every game before 14 December 2026.
//!
//! `--gate` adds the gate's eight areas (planets 6, 7, 22, 11, 12 at a radius of 220 km, 21, 13 and
//! 23, as `globeland::GATE_AREAS` in the core has them). `--calibrate FILE` writes the constants k
//! from the planets of `--seeds` (planets 1 to 8 for the record) into FILE (data/crust.toml).

use std::fmt::Write as _;
use std::path::PathBuf;

use isostate_matter::crust::{self, FAMILIES};
use isostate_matter::picture::Image;
use isostate_matter::sites_land::Land;
use isostate_matter::{Data, World};

/// The gate's eight areas: (seed, the radius knob, km).
const GATE: [(u64, Option<f64>); 8] = [(6, None), (7, None), (22, None), (11, None), (12, Some(220.0)), (21, None), (13, None), (23, None)];

fn seeds(s: &str) -> Vec<u64> {
    let mut out = Vec::new();
    for part in s.split(',') {
        if let Some((a, b)) = part.split_once('-') {
            out.extend(a.parse::<u64>().unwrap()..=b.parse::<u64>().unwrap());
        } else {
            out.push(part.parse().unwrap());
        }
    }
    out
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (world, rest) = World::from_args(&args);
    let get = |k: &str| rest.iter().position(|a| a == k).map(|i| rest[i + 1].clone());
    let mut list: Vec<(u64, Option<f64>)> = get("--seeds").map(|s| seeds(&s).into_iter().map(|x| (x, None)).collect()).unwrap_or_default();
    if rest.iter().any(|a| a == "--gate") {
        for g in GATE {
            if !list.contains(&g) {
                list.push(g);
            }
        }
    }
    // --with SEED:RADIUS adds one planet at a radius of its own (12:220 is the gate's)
    if let Some(w) = get("--with") {
        let (s, r) = w.split_once(':').expect("--with SEED:RADIUS");
        list.push((s.parse().unwrap(), Some(r.parse().unwrap())));
    }
    if list.is_empty() {
        list = (1..=8).map(|x| (x, None)).collect();
    }
    let out = PathBuf::from(get("--out").unwrap_or_else(|| std::env::temp_dir().join("matter-crust").to_string_lossy().into()));
    let lands = get("--lands").map(PathBuf::from);
    let old_land = rest.iter().any(|a| a == "--old-land");
    std::fs::create_dir_all(&out).ok();
    if let Some(l) = &lands {
        std::fs::create_dir_all(l).ok();
    }
    let d = Data::load(world);
    // --calibrate-from CSV FILE: the constants k from a kept table of planets (crust-planets.csv), its
    // rows of the planets named by --seeds
    if let Some(csv) = get("--calibrate-from") {
        let f = get("--calibrate").expect("--calibrate-from needs --calibrate FILE");
        let text = std::fs::read_to_string(&csv).unwrap();
        let names: Vec<String> = list.iter().map(|x| x.0.to_string()).collect();
        let mut sums: std::collections::HashMap<String, (f64, f64)> = std::collections::HashMap::new();
        for line in text.lines().skip(1) {
            let v: Vec<&str> = line.split(',').collect();
            if !names.iter().any(|n| n == v[0]) {
                continue;
            }
            let e = sums.entry(v[1].replace(';', ",")).or_insert((0.0, 0.0));
            e.0 += v[4].parse::<f64>().unwrap();
            e.1 += v[6].parse::<f64>().unwrap();
        }
        write_k(&d, &f, &names, &|t: &str| sums.get(t).and_then(|&(xv, target)| (xv > 0.0 && target > 0.0).then(|| target / xv)));
        return;
    }
    let ks = crust::ks(&d);
    let mut done = Vec::new();
    let mut table = String::new();
    let _ = writeln!(table, "planet,type,element,cells,xvol_t,metal_t,target_t,ratio");
    for &(seed, radius) in &list {
        // the game's land (the lowland, arcshore, on since 14 December 2026); --old-land takes the globe's
        // default, the land of every game before then
        let mut s = if old_land { isostate_globe::Settings::default() } else { crust::game_land() };
        if let Some(r) = radius {
            isostate_globe::knobs::knob("radius").unwrap().set(&mut s, r);
        }
        let t0 = std::time::Instant::now();
        let p = isostate_globe::make(seed, &s);
        let w = isostate_globe::wear(&p);
        let made = t0.elapsed().as_secs_f64();
        let pc = crust::planet(&d, &p, &w, &ks);
        let name = match radius {
            Some(r) => format!("{seed}-r{r:.0}"),
            None => format!("{seed}"),
        };
        let laid = pc.cells.iter().filter(|&&c| c > 0).count();
        let unlaid: Vec<&str> = d.deposits.iter().enumerate().filter(|(i, t)| pc.cells[*i] == 0 && t.share > 0.0).map(|(_, t)| t.name.as_str()).collect();
        println!("planet {name}: made and worn in {made:.1} s, crust laid in {:.2} s; land {:.0} km2; {laid} of {} types laid; none of: {}", pc.secs, pc.land_km2, d.deposits.len(), unlaid.join("; "));
        for (i, t) in d.deposits.iter().enumerate() {
            let target = crust::target_metal_t(&d, t, pc.land_km2);
            let _ = writeln!(table, "{name},{},{},{},{:.4e},{:.4e},{:.4e},{:.4}", t.name.replace(',', ";"), t.element, pc.cells[i], pc.xvol_t[i], pc.metal_t[i], target, if target > 0.0 { pc.metal_t[i] / target } else { 0.0 });
        }
        // the books: each element in the deposits against its abundance × the land's crust to 6 km
        let crust_t = |e: usize| pc.land_km2 * 1e6 * crust::DEEPEST_M * crust::RHO * d.el.list[e].crust_ppm * 1e-6 * d.world.abundance_factor(&d.el.list[e].sym);
        let mut books: Vec<(String, f64, f64)> = Vec::new();
        for sym in ["Fe", "Cu", "Pb", "Zn", "Sn", "Au", "Ag", "Al", "Ni", "Cr", "Ti", "U", "Li", "P", "K", "Mo", "W", "Co", "Pt", "Ce", "Hg", "C"] {
            let e = d.el.idx(sym);
            books.push((sym.into(), pc.element_t[e], pc.element_t[e] / crust_t(e).max(1e-30)));
        }
        let worst = (0..d.el.n()).filter(|&e| d.el.list[e].crust_ppm > 0.0).map(|e| (pc.element_t[e] / crust_t(e), e)).fold((0.0, 0), |a, b| if b.0 > a.0 { b } else { a });
        println!(
            "  books, deposits over crust to 6 km: {}; the largest share of any element: {} {:.2e}",
            books.iter().map(|b| format!("{} {:.1e}", b.0, b.2)).collect::<Vec<_>>().join(", "),
            d.el.list[worst.1].sym,
            worst.0
        );
        // the map
        let img = planet_map(&d, &pc, &format!("PLANET {name}: DEPOSITS, RICHEST TYPE BY CELL"));
        img.save(&out.join(format!("crust-planet-{name}.png"))).unwrap();
        if let Some(l) = &lands {
            let t1 = std::time::Instant::now();
            match Land::from_planet(&d, &p, &w) {
                Some(land) => {
                    let path = l.join(format!("land-{name}.bin"));
                    std::fs::write(&path, land.to_bytes()).unwrap();
                    let n_dep: usize = land.deposits.iter().map(|v| v.len()).sum();
                    println!("  area at {:.1} N {:.1} E handed over and laid in {:.1} s: {} deposits in {} cells, kept at {}", land.lat, land.lon, t1.elapsed().as_secs_f64(), n_dep, land.cells(), path.display());
                }
                None => println!("  no played area"),
            }
        }
        done.push(pc);
    }
    std::fs::write(out.join("crust-planets.csv"), table).unwrap();
    if let Some(f) = get("--calibrate") {
        let k = crust::calibrate(&d, &done);
        let names: Vec<String> = list.iter().map(|x| x.0.to_string()).collect();
        write_k(&d, &f, &names, &|t: &str| d.deposits.iter().position(|x| x.name == t).and_then(|i| k[i]));
    }
}

fn write_k(d: &Data, f: &str, planets: &[String], k: &dyn Fn(&str) -> Option<f64>) {
    let mut text = include_str!("../data/crust.toml").lines().take_while(|l| l.starts_with('#') && !l.starts_with("# Calibrated")).collect::<Vec<_>>().join("\n");
    let _ = writeln!(text, "\n# Calibrated on planets {}.\n", planets.join(", "));
    let mut n = 0;
    for t in &d.deposits {
        if let Some(k) = k(&t.name) {
            let _ = writeln!(text, "[[k]]\nname = {:?}\nk = {:.6e}\n", t.name, k);
            n += 1;
        }
    }
    std::fs::write(f, text).unwrap();
    println!("calibrated {n} types of {} into {f}", d.deposits.len());
}

/// The planet on a map of latitude and longitude, 2 pixels a degree: sea blue, land grey, each cell
/// with a deposit in its richest type's family's colour; a legend below.
fn planet_map(d: &Data, pc: &crust::PlanetCrust, title: &str) -> Image {
    let (w, h) = (720usize, 360usize);
    let legend = 26 + 14 * FAMILIES.len().div_ceil(3);
    let mut img = Image::new(w, h + legend + 20, [255, 255, 255]);
    img.rect(0, 20, w as i64, (h + 20) as i64, [70, 110, 160]);
    for &(la, lo, land, best) in &pc.map {
        let x = (((lo as f64).to_degrees() + 180.0) * 2.0) as i64;
        let y = ((90.0 - (la as f64).to_degrees()) * 2.0) as i64 + 20;
        let c = match (land, best) {
            (false, _) => continue,
            (true, None) => [150, 150, 140],
            (true, Some(t)) => FAMILIES[crust::family(&d.deposits[t as usize])].1,
        };
        img.rect(x, y, x + 2, y + 2, c);
    }
    img.text(4, 4, title, 2, [0, 0, 0]);
    for (i, (name, c)) in FAMILIES.iter().enumerate() {
        let (x, y) = (6 + (i % 3) * 238, h + 28 + (i / 3) * 14);
        img.rect(x as i64, y as i64, x as i64 + 10, y as i64 + 10, *c);
        img.frame(x as i64, y as i64, x as i64 + 10, y as i64 + 10, [0, 0, 0]);
        img.text(x + 14, y + 2, name, 1, [0, 0, 0]);
    }
    img
}
