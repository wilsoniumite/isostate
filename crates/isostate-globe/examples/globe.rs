//! Pictures of a planet and its past, and the numbers that say how it came out.
//!
//!     cargo run --profile work -p isostate-globe --example globe -- --seed N --out DIR
//!
//! writes into DIR, for planet N:
//!
//! - `map-height.png`: the whole planet in latitude and longitude, heights today
//!   with the sea and shaded relief;
//! - `map-plates.png`: the plates, their boundaries coloured by kind, the hotspots;
//! - `map-age.png`: the crust's age;
//! - `globe-six.png`: the globe seen from six sides;
//! - `era-00.png` to `era-NN.png`: the start and the end of each era, and
//!   `eras.png`, all of them on one sheet: the first draft of the film;
//!
//! and prints the planet's numbers. Other options:
//!
//! - `--seeds 1-8`: makes each of those planets too, prints a line of numbers for
//!   each, and draws them on one sheet, `seeds.png`;
//! - `--n N`: cells along a face's side of the plates' grid (the setting's default
//!   otherwise);
//! - `--times 128,256,512,1100`: makes planet N at each of those grids, timing
//!   each, and draws nothing.

use std::path::{Path, PathBuf};
use std::time::Instant;

use isostate_globe::picture::{Image, age_map, ball, plates_map, relief_map};
use isostate_globe::{Kind, Planet, Settings, What, make};

fn parse_seeds(s: &str) -> Vec<u64> {
    let mut out = Vec::new();
    for part in s.split(',') {
        if let Some((a, b)) = part.split_once('-') {
            let (a, b): (u64, u64) = (a.parse().unwrap(), b.parse().unwrap());
            out.extend(a..=b);
        } else {
            out.push(part.parse().unwrap());
        }
    }
    out
}

/// The numbers of one planet, in one line.
fn line(p: &Planet, secs: f64) -> String {
    let masses = p.landmasses();
    let big = masses.iter().filter(|&&a| a > 10_000.0).count();
    let top: Vec<String> = masses.iter().take(6).map(|a| format!("{:.0}", a / 1000.0)).collect();
    let plates = p.plates.iter().filter(|x| x.alive).count();
    let welds: usize = p.log.iter().map(|l| l.welds).sum();
    let splits: usize = p.log.iter().map(|l| l.splits).sum();
    let hmax = p.height_m.iter().cloned().fold(f32::MIN, f32::max);
    let hmin = p.height_m.iter().cloned().fold(f32::MAX, f32::min);
    let share = |k: Kind| (0..p.grid.cells()).filter(|&c| p.kind[c] == k).map(|c| p.grid.area_km2(c)).sum::<f64>() / p.grid.total_area_km2();
    format!(
        "seed {:>2} | land {:.3} | masses>10k {} | largest (1000 km2) {} | collision {:.0}k km2 arc {:.0}k km2 | land once in collision {:.2} arc {:.2} rift {:.2} shelf {:.2} | land once within 15 deg {:.2} | continent {:.2} arc crust {:.2} | plates {} splits {} welds {} | heights {:.0} to {:.0} m | unset {} | {:.1} s",
        p.seed,
        p.land_share(),
        big,
        top.join(" "),
        p.area_with(What::Collision) / 1000.0,
        p.area_with(What::Arc) / 1000.0,
        p.land_with(What::Collision),
        p.land_with(What::Arc),
        p.land_with(What::Rift),
        p.land_with(What::Shelf),
        p.land_once_within(15),
        share(Kind::Continent),
        share(Kind::Arc),
        plates,
        splits,
        welds,
        hmax,
        hmin,
        p.unset_records(),
        secs
    )
}

/// One setting by its name, for trying settings without building again.
fn set(s: &mut Settings, k: &str, v: &str) {
    let f = || v.parse::<f64>().unwrap();
    let u = || v.parse::<usize>().unwrap();
    match k {
        "radius_km" => s.radius_km = f(),
        "plates" => s.plates = u(),
        "eras" => s.eras = u(),
        "steps" => s.steps = u(),
        "continental_share" => s.continental_share = f(),
        "land_share" => s.land_share = f(),
        "supercontinents" => s.supercontinents = u(),
        "hotspots" => s.hotspots = u(),
        "speed_min_km" => s.speed_min_km = f(),
        "speed_max_km" => s.speed_max_km = f(),
        "split_chance" => s.split_chance = f(),
        "belt_km" => s.belt_km = f(),
        "belt_keep" => s.belt_keep = f(),
        "arc_km" => s.arc_km = f(),
        "arc_width_km" => s.arc_width_km = f(),
        "arc_yield_km" => s.arc_yield_km = f(),
        "rift_km" => s.rift_km = f(),
        "weld_km2" => s.weld_km2 = f(),
        "weld_step_km2" => s.weld_step_km2 = f(),
        "relax_myr" => s.relax_myr = f(),
        "swell_m" => s.swell_m = f(),
        "disperse" => s.disperse = f(),
        _ => panic!("no setting {k}"),
    }
}

fn timed(seed: u64, s: &Settings) -> (Planet, f64) {
    let t = Instant::now();
    let p = make(seed, s);
    (p, t.elapsed().as_secs_f64())
}

fn frame_image(p: &Planet, k: usize, w: usize, h: usize) -> Image {
    let f = &p.frames[k];
    let hs: Vec<f32> = f.height_m.iter().map(|&v| v as f32).collect();
    relief_map(&p.frame_grid, &hs, w, h, 3.0)
}

fn label(img: &mut Image, s: &str) {
    let (w, sz) = (s.len() * 8 + 6, 2);
    for y in 0..16 {
        for x in 0..w {
            img.set(x, y, [250, 248, 240]);
        }
    }
    img.text(4, 3, s, sz, [30, 30, 30]);
}

fn draw_one(p: &Planet, out: &Path) {
    let (w, h) = (1440, 720);
    let mut m = relief_map(&p.grid, &p.height_m, w, h, 3.0);
    label(&mut m, &format!("SEED {} TODAY", p.seed));
    m.save(&out.join("map-height.png")).unwrap();
    let mut m = plates_map(p, w, h);
    label(&mut m, &format!("SEED {} PLATES", p.seed));
    m.save(&out.join("map-plates.png")).unwrap();
    let mut m = age_map(p, w, h);
    label(&mut m, &format!("SEED {} CRUST AGE", p.seed));
    m.save(&out.join("map-age.png")).unwrap();
    // six sides: four round the equator from 20 degrees north, and the two poles
    let size = 420;
    let mut sheet = Image::new(3 * size + 40, 2 * size + 30, [22, 24, 30]);
    let views: [(&str, [f64; 3]); 6] = [
        ("LON 0", isostate_globe::grid::from_lat_lon(0.35, 0.0)),
        ("LON 90", isostate_globe::grid::from_lat_lon(0.35, std::f64::consts::FRAC_PI_2)),
        ("LON 180", isostate_globe::grid::from_lat_lon(0.35, std::f64::consts::PI)),
        ("LON 270", isostate_globe::grid::from_lat_lon(0.35, -std::f64::consts::FRAC_PI_2)),
        ("NORTH POLE", [0.0, 0.0, 1.0]),
        ("SOUTH POLE", [0.0, 0.0, -1.0]),
    ];
    for (k, (name, v)) in views.iter().enumerate() {
        let b = ball(&p.grid, &p.height_m, *v, size);
        let (x, y) = (10 + (k % 3) * (size + 10), 10 + (k / 3) * (size + 10));
        sheet.blit(&b, x, y);
        sheet.text(x + 4, y + 4, name, 2, [230, 230, 230]);
    }
    sheet.save(&out.join("globe-six.png")).unwrap();
    // the eras, one frame each and all on one sheet
    let (fw, fh) = (720, 360);
    let frames = p.frames.len();
    let cols = 3;
    let rows = frames.div_ceil(cols);
    let (sw, sh) = (fw / 2, fh / 2);
    let mut strip = Image::new(cols * (sw + 6) + 6, rows * (sh + 6) + 6, [240, 238, 230]);
    for k in 0..frames {
        let mut f = frame_image(p, k, fw, fh);
        let name = if k == 0 { "START".to_string() } else if k == frames - 1 { format!("ERA {} TODAY", k) } else { format!("ERA {}", k) };
        label(&mut f, &name);
        f.save(&out.join(format!("era-{:02}.png", k))).unwrap();
        strip.blit(&f.shrink(2), 6 + (k % cols) * (sw + 6), 6 + (k / cols) * (sh + 6));
    }
    strip.save(&out.join("eras.png")).unwrap();
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let opt = |name: &str| a.iter().position(|x| x == name).and_then(|i| a.get(i + 1)).cloned();
    let seed: u64 = opt("--seed").map_or(1, |v| v.parse().unwrap());
    let out = PathBuf::from(opt("--out").unwrap_or_else(|| ".".into()));
    std::fs::create_dir_all(&out).unwrap();
    let mut s = Settings::default();
    if let Some(n) = opt("--n") {
        s.n = n.parse().unwrap();
    }
    if let Some(list) = opt("--set") {
        for kv in list.split(',') {
            let (k, v) = kv.split_once('=').expect("--set name=value,...");
            set(&mut s, k, v);
        }
    }
    if let Some(list) = opt("--times") {
        for n in list.split(',').map(|v| v.parse::<usize>().unwrap()) {
            let mut s = s.clone();
            s.n = n;
            let (p, secs) = timed(seed, &s);
            println!("n {:>5} ({:.2} km cells, {} cells) | {}", n, p.grid.cell_km(), p.grid.cells(), line(&p, secs));
        }
        return;
    }
    let (p, secs) = timed(seed, &s);
    println!("{}", line(&p, secs));
    for (k, l) in p.log.iter().enumerate() {
        println!(
            "  era {:>2}: plates {} splits {} welds {} absorbed {} | collision {:.0} km2, subducted {:.0} km2, new ocean {:.0} km2, rift {:.0} km2 | floating {:.3} sea {:.0} m",
            k + 1,
            l.plates,
            l.splits,
            l.welds,
            l.absorbed,
            l.collision_km2,
            l.subducted_km2,
            l.new_ocean_km2,
            l.rift_km2,
            l.floating_share,
            l.sea_m
        );
    }
    let masses = p.landmasses();
    println!("  landmasses over 1,000 km2 (km2): {}", masses.iter().filter(|&&m| m > 1000.0).map(|m| format!("{:.0}", m)).collect::<Vec<_>>().join(", "));
    for wh in What::ALL {
        println!("  crust whose past holds {:<9} {:>9.0} km2", wh.name(), p.area_with(wh));
    }
    draw_one(&p, &out);
    if let Some(list) = opt("--seeds") {
        let seeds = parse_seeds(&list);
        let (w, h) = (720, 360);
        let cols = 2;
        let rows = seeds.len().div_ceil(cols);
        let mut sheet = Image::new(cols * (w + 8) + 8, rows * (h + 8) + 8, [240, 238, 230]);
        for (k, &sd) in seeds.iter().enumerate() {
            let (q, secs) = if sd == seed { (p.clone(), secs) } else { timed(sd, &s) };
            println!("{}", line(&q, secs));
            let mut m = relief_map(&q.grid, &q.height_m, w, h, 3.0);
            label(&mut m, &format!("SEED {}", sd));
            sheet.blit(&m, 8 + (k % cols) * (w + 8), 8 + (k / cols) * (h + 8));
        }
        sheet.save(&out.join("seeds.png")).unwrap();
    }
    println!("wrote {}", out.display());
}
