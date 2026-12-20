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
//! - `map-history.png`: the living things' history (`lineage::History`): its
//!   land of 100 million years ago carried to where it lies today, a colour to
//!   each piece, on the history's coarse grid, and its numbers printed;
//! - `globe-six.png`: the globe seen from six sides;
//! - `era-00.png` to `era-NN.png`: the start and the end of each era, and
//!   `eras.png`, all of them on one sheet: the first draft of the film;
//! - the climate (stage 2): `map-koppen.png` with its legend, `map-jan.png` and
//!   `map-jul.png` (temperature), `map-rain.png` (a year's rain),
//!   `map-wind-jan.png` and `map-wind-jul.png` (the winds over the month's
//!   rain), `map-ice.png` (ice today, and at the glacial maximum with its lower
//!   sea), `eras-climate.png` (each era's Köppen map on its own geography), and
//!   `area-NN.png`: the played area of 240 by 168 km that crosses the most
//!   climates, laid flat, with three towns and their climographs;
//!
//! and prints the planet's numbers. Other options:
//!
//! - `--seeds 1-8`: makes each of those planets too, prints a line of numbers for
//!   each, and draws them on one sheet, `seeds.png`, their climates on another,
//!   `seeds-koppen.png`, and the played area of each, `area-NN.png`;
//! - `--squeeze`: draws `squeeze.png`, planet N's climate at the full squeeze
//!   and at none, side by side;
//! - `--n N`: cells along a face's side of the plates' grid (the setting's default
//!   otherwise);
//! - `--knob radius=600,rain=2`: turns the players' knobs (`knobs::KNOBS`),
//!   each clamped into its range;
//! - `--set climate.tilt_deg=40,plates=12`: any setting by its name
//!   (`Settings::set`), unclamped, after the knobs;
//! - `--times 128,256,512,1100`: makes planet N at each of those grids, timing
//!   each, and draws nothing.

use std::path::{Path, PathBuf};
use std::time::Instant;

use isostate_globe::m;
use isostate_globe::area::{self, Area, Holds, Town};
use isostate_globe::climate::{self, Climate, Group, Koppen};
use isostate_globe::grid::V3;
use isostate_globe::lineage::{self, History};
use isostate_globe::picture::{Image, RAIN_STOPS, TEMP_STOPS, age_map, ball, cell_map, field_map, height_colour, koppen_map, map_point, plate_colour, plates_map, relief_map};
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
    // the living things' history: the land of 100 million years ago carried
    // to where it lies today, a colour to each piece, on its coarse grid
    let hist = History::of(p);
    let (k, e) = (hist.era_of(100.0), hist.eras);
    let (node_of, hg) = (hist.node_of_cell(), hist.grid());
    let colour = |c: usize| {
        let a = node_of[hg.cell_of(p.grid.centre(c))];
        (a != lineage::NONE && hist.piece[a as usize * e + k] != lineage::NONE).then(|| plate_colour(hist.piece[a as usize * e + k] as u16).map(|v| v.min(255.0) as u8))
    };
    let mut m = cell_map(&p.grid, &colour, &p.grid, &p.height_m, w, h);
    label(&mut m, &format!("SEED {} HISTORY", p.seed));
    m.save(&out.join("map-history.png")).unwrap();
    let pieces = |k: usize| (0..hist.nodes()).map(|a| hist.piece[a * e + k]).filter(|&m| m != lineage::NONE).collect::<std::collections::BTreeSet<u32>>().len();
    let over_sea = hist.way_sea.iter().filter(|&&s| s > 0.0).count();
    let then = |k: usize| (0..hist.nodes()).filter(|&a| hist.piece[a * e + k] != lineage::NONE).count() as f64 / hist.nodes() as f64;
    // the parts each era's pieces make over today's ways that keep to a piece,
    // and the share of its land in each piece's largest
    let parts = |k: usize| {
        let part = hist.parts(k);
        let mut size = std::collections::BTreeMap::new();
        for a in (0..hist.nodes()).filter(|&a| part[a] != lineage::NONE) {
            *size.entry(part[a]).or_insert(0usize) += 1;
        }
        let mut best = std::collections::BTreeMap::new();
        for (&r, &n) in &size {
            let m = best.entry(hist.piece[r as usize * e + k]).or_insert(0usize);
            *m = (*m).max(n);
        }
        (size.len(), best.values().sum::<usize>() as f64 / size.values().sum::<usize>().max(1) as f64)
    };
    println!("history: by era, the parts its pieces make over today's ways, and the share of its land in each piece's largest: {}", (0..e).map(|k| { let (n, s) = parts(k); format!("{n} {s:.2}") }).collect::<Vec<_>>().join(", "));
    println!(
        "history: {} nodes on a grid of {}, {} ways ({over_sea} over the sea); by era, today last, the pieces of land: {}; and the share of today's land that was land then: {}",
        hist.nodes(),
        hist.n,
        hist.way_to.len(),
        (0..e).map(|k| pieces(k).to_string()).collect::<Vec<_>>().join(" "),
        (0..e).map(|k| format!("{:.2}", then(k))).collect::<Vec<_>>().join(" ")
    );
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

/// The land's share in each Köppen group, A to E, as percentages.
fn groups_text(g: [f64; 5]) -> String {
    format!("A {:.0} B {:.0} C {:.0} D {:.0} E {:.0}", g[0] * 100.0, g[1] * 100.0, g[2] * 100.0, g[3] * 100.0, g[4] * 100.0)
}

/// The climate's numbers of one planet, in one line.
fn climate_line(p: &Planet, found: &Option<(Area, Holds)>) -> String {
    let c = &p.climate;
    let area = match found {
        Some((a, h)) => format!(
            "area at lat {:.0} lon {:.0} land {:.2} of it lowland A {:.2} C {:.2}, all A {:.2} B {:.2} C {:.2} D {:.2} E {:.2} classes {} abc {}",
            a.lat.to_degrees(),
            a.lon.to_degrees(),
            h.land,
            h.low_group(Group::A),
            h.low_group(Group::C),
            h.group(Group::A),
            h.group(Group::B),
            h.group(Group::C),
            h.group(Group::D),
            h.group(Group::E),
            h.count(0.02),
            if h.abc(1e-9) { "yes" } else { "no" }
        ),
        None => "no area half land".to_string(),
    };
    format!(
        "seed {:>2} climate | land % {} | ice today {:.3} glacial {:.3} | land once wet tropical {:.2} once dry {:.2} once ice {:.2} | warmth {} | unset climates {} | {}",
        p.seed,
        groups_text(c.land_groups()),
        c.ice_share(),
        p.glacial.ice_share(),
        p.land_once(|r| !r.sea() && r.wet_tropical()),
        p.land_once(|r| !r.sea() && r.group() == Some(Group::B)),
        p.land_once(|r| !r.sea() && r.ice()),
        p.era_warmth_c.iter().map(|v| format!("{:+.1}", v)).collect::<Vec<_>>().join(" "),
        p.unset_climates(),
        area
    )
}

/// The land's mean temperature and rain by bands of 10 degrees, north first.
fn bands_text(c: &Climate) -> String {
    let mut out = String::new();
    let mut hsum = [0.0f64; 18];
    for q in 0..c.grid.cells() {
        if c.land[q] {
            let lat = m::asin(c.grid.centre(q)[2].clamp(-1.0, 1.0)).to_degrees();
            hsum[(((lat + 90.0) / 10.0) as usize).min(17)] += c.grid.area_km2(q) * c.height_m[q] as f64;
        }
    }
    for (k, &(a, t, r)) in c.land_bands(10.0).iter().enumerate().rev() {
        let lo = -90 + 10 * k as i32;
        if a > 0.0 {
            out += &format!("  {:>3} to {:>3}: land {:>7.0} km2, {:>6.1} C, {:>5.0} mm, mean height {:>4.0} m\n", lo, lo + 10, a, t, r, hsum[k] / a);
        } else {
            out += &format!("  {:>3} to {:>3}: no land\n", lo, lo + 10);
        }
    }
    out
}

/// How long the climate takes on its own: today's, the glacial maximum's and
/// each past era's on its coarser grid (on today's heights, as stand-ins).
fn climate_secs(p: &Planet) -> (f64, f64, f64) {
    let sky = &p.settings.climate;
    let t = Instant::now();
    let c = climate::run(&p.climate.grid, &p.climate.height_m, sky, 0.0);
    let today = t.elapsed().as_secs_f64();
    let t = Instant::now();
    let _ = climate::glacial(&c.grid, &c.height_m, sky);
    let glacial = t.elapsed().as_secs_f64();
    let eg = &p.era_climates[0].grid;
    let h = p.climate.grid.resample(&p.climate.height_m, eg);
    let t = Instant::now();
    for _ in 0..p.eras().saturating_sub(1) {
        let _ = climate::run(eg, &h, sky, 3.0);
    }
    (today, glacial, t.elapsed().as_secs_f64())
}

/// The thirty classes as swatches, ten to a row, under a map.
fn with_legend(map: &Image) -> Image {
    let rows = 3;
    let mut out = Image::new(map.w, map.h + rows * 26 + 12, [250, 248, 240]);
    out.blit(map, 0, 0);
    let col_w = map.w / 10;
    for (i, k) in Koppen::ALL.iter().enumerate() {
        let (x, y) = (8 + (i % 10) * col_w, map.h + 8 + (i / 10) * 26);
        out.rect(x as isize, y as isize, 28, 18, k.colour());
        out.text(x + 34, y + 2, k.name(), 3, [30, 30, 30]);
    }
    out
}

/// Arrows of a month's wind on a map, every `gap` pixels: a line along the
/// wind with a square at its head.
fn wind_arrows(img: &mut Image, c: &Climate, m: usize, gap: usize) {
    let (w, h) = (img.w, img.h);
    for y in (gap / 2..h).step_by(gap) {
        for x in (gap / 2..w).step_by(gap) {
            let k = c.grid.cell_of(map_point(x, y, w, h));
            let v = c.wind[m][k];
            let len = ((v[0] * v[0] + v[1] * v[1]).sqrt() as f64).min(1.6);
            if len < 0.05 {
                continue;
            }
            let s = gap as f64 * 0.45;
            let mag = m::hypot(v[0] as f64, v[1] as f64);
            let (dx, dy) = (v[0] as f64 / mag * len * s, -(v[1] as f64) / mag * len * s);
            let (x0, y0) = (x as f64 - dx / 2.0, y as f64 - dy / 2.0);
            img.line(x0, y0, x0 + dx, y0 + dy, 2, [20, 20, 30]);
            img.rect((x0 + dx) as isize - 2, (y0 + dy) as isize - 2, 5, 5, [20, 20, 30]);
        }
    }
}

/// Relief with ice white: ice where the climate's cell holds it, or where the
/// ground stands above the snowline read smoothly. `sea_drop` lowers the sea.
fn ice_map(p: &Planet, c: &Climate, ice: &[bool], sea_drop: f32, w: usize, h: usize) -> Image {
    let hs: Vec<f32> = p.height_m.iter().map(|&v| v + sea_drop).collect();
    let mut img = relief_map(&p.grid, &hs, w, h, 3.0);
    for y in 0..h {
        for x in 0..w {
            let q = map_point(x, y, w, h);
            let hh = p.grid.sample(&hs, q);
            if hh <= 0.0 {
                continue;
            }
            if ice[c.grid.cell_of(q)] || hh > c.grid.sample(&c.snowline_m, q) + sea_drop {
                let o = img.get(x, y);
                let k = (o[0] as f64 + o[1] as f64 + o[2] as f64) / 3.0 / 150.0;
                let v = (238.0 * k.clamp(0.8, 1.07)) as u8;
                img.set(x, y, [v, v, v.saturating_add(14)]);
            }
        }
    }
    img
}

fn draw_climate(p: &Planet, out: &Path) {
    let (w, h) = (1440, 720);
    let c = &p.climate;
    let mut m = koppen_map(p, c, w, h);
    label(&mut m, &format!("SEED {} KOPPEN TODAY  LAND % {}", p.seed, groups_text(c.land_groups())));
    with_legend(&m).save(&out.join("map-koppen.png")).unwrap();
    for (mm, name) in [(0usize, "jan"), (6, "jul")] {
        let mut t = field_map(&c.grid, &c.temp_c[mm], &c.land, &TEMP_STOPS, &p.grid, &p.height_m, w, h);
        label(&mut t, &format!("SEED {} {} TEMPERATURE C: -40 PURPLE, 0 WHITE, 16 YELLOW, 32 RED", p.seed, name.to_uppercase()));
        t.save(&out.join(format!("map-{}.png", name))).unwrap();
        let rain12: Vec<f32> = c.rain_mm[mm].iter().map(|v| v * 12.0).collect();
        let mut r = field_map(&c.grid, &rain12, &c.land, &RAIN_STOPS, &p.grid, &p.height_m, w, h);
        wind_arrows(&mut r, c, mm, 36);
        label(&mut r, &format!("SEED {} {} WIND, AND RAIN OF THE MONTH AS MM A YEAR", p.seed, name.to_uppercase()));
        r.save(&out.join(format!("map-wind-{}.png", name))).unwrap();
    }
    let mut r = field_map(&c.grid, &c.rain_ann, &c.land, &RAIN_STOPS, &p.grid, &p.height_m, w, h);
    label(&mut r, &format!("SEED {} RAIN MM A YEAR: 0 BROWN, 400 PALE, 1500 GREEN, 4000 BLUE", p.seed));
    r.save(&out.join("map-rain.png")).unwrap();
    let mut a = ice_map(p, c, &c.ice, 0.0, w, h);
    label(&mut a, &format!("SEED {} ICE TODAY: {:.1}% OF LAND", p.seed, c.ice_share() * 100.0));
    let g = &p.glacial;
    let mut b = ice_map(p, &g.climate, &g.ice, p.settings.climate.glacial_sea_m as f32, w, h);
    label(&mut b, &format!("GLACIAL MAXIMUM: SEA 120 M LOWER, ICE {:.1}% OF LAND", g.ice_share() * 100.0));
    let mut sheet = Image::new(w, 2 * h + 8, [240, 238, 230]);
    sheet.blit(&a, 0, 0);
    sheet.blit(&b, 0, h + 8);
    sheet.save(&out.join("map-ice.png")).unwrap();
    // the eras, each on its own geography
    let (fw, fh) = (720, 360);
    let e = p.era_climates.len();
    let cols = 2;
    let rows = e.div_ceil(cols);
    let mut strip = Image::new(cols * (fw + 6) + 6, rows * (fh + 6) + 6, [240, 238, 230]);
    let fg = &p.frame_grid;
    for (k, ec) in p.era_climates.iter().enumerate() {
        let hs: Vec<f32> = p.frames[k + 1].height_m.iter().map(|&v| v as f32).collect();
        let mut f = cell_map(&ec.grid, &|q| if ec.land[q] { Some(if ec.ice[q] { [245, 248, 252] } else { ec.koppen[q].colour() }) } else { None }, fg, &hs, fw, fh);
        let name = if k + 1 == e { "TODAY".to_string() } else { format!("ERA {}", k + 1) };
        label(&mut f, &format!("{}  {:+.1} C", name, ec.warmth_c));
        strip.blit(&f, 6 + (k % cols) * (fw + 6), 6 + (k / cols) * (fh + 6));
    }
    strip.save(&out.join("eras-climate.png")).unwrap();
}

/// A climograph as in an atlas: rain as bars (mm, scale on the right) and
/// temperature as a line (°C, on the left), January to December.
fn climograph(t: &Town, w: usize, h: usize) -> Image {
    let mut img = Image::new(w, h, [252, 250, 244]);
    let (x0, x1, y0, y1) = (44.0, w as f64 - 44.0, 44.0, h as f64 - 26.0);
    let (tlo, thi) = (-20.0, 40.0);
    let pmax = t.rain_mm.iter().cloned().fold(0.0f32, f32::max).max(150.0) as f64;
    let pmax = (pmax / 100.0).ceil() * 100.0;
    let ty = |v: f64| y1 - (v - tlo) / (thi - tlo) * (y1 - y0);
    let py = |v: f64| y1 - v / pmax * (y1 - y0);
    let bw = (x1 - x0) / 12.0;
    for m in 0..12 {
        let x = x0 + m as f64 * bw;
        let top = py(t.rain_mm[m] as f64);
        img.rect((x + 2.0) as isize, top as isize, (bw - 4.0) as usize, (y1 - top).max(0.0) as usize, [120, 165, 225]);
        img.text((x + bw / 2.0 - 2.0) as usize, y1 as usize + 8, &"JFMAMJJASOND"[m..m + 1], 2, [60, 60, 60]);
    }
    // lines every 10 °C, the scale of temperature on the left and of rain on the right
    let mut v = tlo;
    while v <= thi {
        let y = ty(v);
        img.line(x0, y, x1, y, 1, if v == 0.0 { [120, 120, 150] } else { [215, 212, 204] });
        img.text(4, y as usize - 4, &format!("{:>3}", v as i32), 2, [170, 40, 40]);
        v += 10.0;
    }
    for k in 0..=4 {
        let pv = pmax * k as f64 / 4.0;
        img.text(x1 as usize + 4, py(pv) as usize - 4, &format!("{}", pv as i32), 2, [40, 80, 170]);
    }
    for m in 0..11 {
        let xa = x0 + (m as f64 + 0.5) * bw;
        img.line(xa, ty(t.temp_c[m] as f64), xa + bw, ty(t.temp_c[m + 1] as f64), 3, [200, 40, 40]);
    }
    let tann = t.temp_c.iter().sum::<f32>() / 12.0;
    let pann: f32 = t.rain_mm.iter().sum();
    img.text(6, 6, &format!("{} {}", t.name, t.koppen.name()), 3, [30, 30, 30]);
    img.text(6, 28, &format!("{:.1} C  {:.0} MM A YEAR  {:.0} M UP", tann, pann, t.height_m), 2, [60, 60, 60]);
    img
}

/// The played area laid flat at 3 pixels a km, its Köppen colours read point
/// by point at the ground's own height and shaded by the relief, the towns
/// marked, and their climographs beside it.
fn area_picture(p: &Planet, a: &Area, towns: &[Town]) -> Image {
    use rayon::prelude::*;
    let px = 3.0;
    let (w, h) = ((a.ew_km * px) as usize, (a.ns_km * px) as usize);
    let lapse = p.settings.climate.lapse_c_km;
    let pts: Vec<V3> = (0..w * h).map(|i| a.point(-a.ew_km / 2.0 + ((i % w) as f64 + 0.5) / px, a.ns_km / 2.0 - ((i / w) as f64 + 0.5) / px)).collect();
    let hs: Vec<f32> = pts.par_iter().map(|&q| p.height_at(q)).collect();
    let cols: Vec<[u8; 3]> = pts
        .par_iter()
        .zip(hs.par_iter())
        .map(|(&q, &hh)| {
            if hh <= 0.0 {
                let c = height_colour(hh as f64);
                return [c[0] as u8, c[1] as u8, c[2] as u8];
            }
            area::months_here(&p.climate, q, hh, lapse).2.colour()
        })
        .collect();
    let mut img = Image::new(w, h, [0, 0, 0]);
    let light = isostate_globe::grid::unit([-1.0, 1.0, 1.4]);
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            let at = |xx: isize, yy: isize| hs[(yy.clamp(0, h as isize - 1) as usize) * w + xx.clamp(0, w as isize - 1) as usize].max(0.0) as f64;
            let (xi, yi) = (x as isize, y as isize);
            let dzdx = (at(xi + 1, yi) - at(xi - 1, yi)) / (2.0 * 1000.0 / px) * 3.0;
            let dzdy = (at(xi, yi + 1) - at(xi, yi - 1)) / (2.0 * 1000.0 / px) * 3.0;
            let nrm = isostate_globe::grid::unit([-dzdx, dzdy, 1.0]);
            let k = if hs[i] > 0.0 { (isostate_globe::grid::dot(nrm, light) / light[2]).clamp(0.4, 1.4) } else { 1.0 };
            let c = cols[i];
            img.set(x, y, [(c[0] as f64 * k).min(255.0) as u8, (c[1] as f64 * k).min(255.0) as u8, (c[2] as f64 * k).min(255.0) as u8]);
        }
    }
    // the latitude every 5 degrees down the left
    let r = a.radius_km;
    for d in (-90i32..=90).step_by(5) {
        let y_km = ((d as f64).to_radians() - a.lat) * r;
        if y_km.abs() < a.ns_km / 2.0 - 4.0 {
            let y = (a.ns_km / 2.0 - y_km) * px;
            img.line(0.0, y, 14.0, y, 2, [20, 20, 20]);
            img.label(16, (y as usize).saturating_sub(7), &format!("{}", d), 2);
        }
    }
    for (k, t) in towns.iter().enumerate() {
        let (x, y) = ((t.x + a.ew_km / 2.0) * px, (a.ns_km / 2.0 - t.y) * px);
        img.rect(x as isize - 7, y as isize - 7, 15, 15, [20, 20, 20]);
        img.rect(x as isize - 5, y as isize - 5, 11, 11, [255, 255, 255]);
        img.label((x as usize + 10).min(w.saturating_sub(24)), (y as usize).saturating_sub(8), &format!("{}", k + 1), 2);
    }
    let (gw, gh) = (420, 230);
    let mut sheet = Image::new(w + gw + 24, h.max(3 * (gh + 8) + 50) + 16, [240, 238, 230]);
    sheet.blit(&img, 8, 8);
    for (k, t) in towns.iter().enumerate() {
        let mut g = climograph(t, gw, gh);
        g.text(gw - 20, 6, &format!("{}", k + 1), 3, [30, 30, 30]);
        sheet.blit(&g, w + 16, 8 + k * (gh + 8));
    }
    let y = 8 + 3 * (gh + 8) + 4;
    sheet.text(w + 16, y, &format!("SEED {} AREA 240 KM N-S BY 168 KM E-W", p.seed), 2, [30, 30, 30]);
    sheet.text(w + 16, y + 16, &format!("MIDDLE LAT {:.0} LON {:.0}, KOPPEN COLOURS", a.lat.to_degrees(), a.lon.to_degrees()), 2, [30, 30, 30]);
    sheet.text(w + 16, y + 32, "DEGREES OF LATITUDE AT LEFT, NORTH UP", 2, [30, 30, 30]);
    sheet
}

/// The played area of a planet and its three towns.
fn find_area(p: &Planet) -> (Option<(Area, Holds)>, Vec<Town>) {
    let lapse = p.settings.climate.lapse_c_km;
    let hf = |q: V3| p.height_at(q);
    let found = area::best(&p.climate, &hf, lapse, 240.0, 168.0);
    let towns = match &found {
        Some((a, _)) => area::towns(a, &p.climate, &hf, lapse),
        None => Vec::new(),
    };
    (found, towns)
}

fn town_text(t: &Town) -> String {
    format!(
        "    town {} {} at {:.0} km E {:.0} km N, {:.0} m: T {} | P {}",
        t.name,
        t.koppen.name(),
        t.x,
        t.y,
        t.height_m,
        t.temp_c.iter().map(|v| format!("{:.0}", v)).collect::<Vec<_>>().join(" "),
        t.rain_mm.iter().map(|v| format!("{:.0}", v)).collect::<Vec<_>>().join(" ")
    )
}

/// A planet's climate and its area: the line, the towns, the picture.
fn climate_report(p: &Planet, out: &Path) -> String {
    let (found, towns) = find_area(p);
    let mut s = climate_line(p, &found);
    for t in &towns {
        s += "\n";
        s += &town_text(t);
    }
    if let Some((a, _)) = &found {
        area_picture(p, a, &towns).save(&out.join(format!("area-{:02}.png", p.seed))).unwrap();
    }
    s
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
    if let Some(list) = opt("--knob") {
        for kv in list.split(',') {
            let (k, v) = kv.split_once('=').expect("--knob key=value,...");
            let knob = isostate_globe::knobs::knob(k).unwrap_or_else(|| panic!("no knob {k}"));
            knob.set(&mut s, v.parse().unwrap());
        }
    }
    if let Some(list) = opt("--set") {
        for kv in list.split(',') {
            let (k, v) = kv.split_once('=').expect("--set name=value,...");
            s.set(k, v).unwrap();
        }
    }
    if let Some(list) = opt("--times") {
        for n in list.split(',').map(|v| v.parse::<usize>().unwrap()) {
            let mut s = s.clone();
            s.n = n;
            let (p, secs) = timed(seed, &s);
            println!("n {:>5} ({:.2} km cells, {} cells) | {}", n, p.grid.cell_km(), p.grid.cells(), line(&p, secs));
            let (ct, cg, ce) = climate_secs(&p);
            println!("  climate alone: today {:.2} s, glacial maximum {:.2} s, {} past eras {:.2} s, together {:.2} s", ct, cg, p.eras() - 1, ce, ct + cg + ce);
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
    let (ct, cg, ce) = climate_secs(&p);
    println!("  climate alone: today {:.2} s (n {}), glacial maximum {:.2} s, {} past eras {:.2} s (n {})", ct, p.climate.grid.n, cg, p.eras() - 1, ce, p.era_climates[0].grid.n);
    println!("  land by 10 degrees of latitude today:\n{}", bands_text(&p.climate));
    for (k, ec) in p.era_climates.iter().enumerate() {
        let mut g = [0.0; 5];
        let mut all = 0.0;
        for q in 0..ec.grid.cells() {
            if ec.land[q] {
                let a = ec.grid.area_km2(q);
                g[ec.koppen[q].group() as usize - 1] += a;
                all += a;
            }
        }
        println!("  era {:>2} warmth {:+.1} C: land % {}", k + 1, ec.warmth_c, groups_text(g.map(|v| v / all)));
    }
    draw_one(&p, &out);
    draw_climate(&p, &out);
    let report = climate_report(&p, &out);
    println!("{}", report);
    if a.iter().any(|x| x == "--squeeze") {
        let (w, h) = (1080, 540);
        let mut sheet = Image::new(w, 2 * h + 8, [240, 238, 230]);
        for (k, sq) in [1.0, 0.0].iter().enumerate() {
            let mut sky = p.settings.climate.clone();
            sky.squeeze = *sq;
            let c = climate::run(&p.climate.grid, &p.climate.height_m, &sky, 0.0);
            println!("  squeeze {}: land % {} | sky distances divided by {:.1}", sq, groups_text(c.land_groups()), sky.shrink(p.grid.radius_km));
            let mut m = koppen_map(&p, &c, w, h);
            label(&mut m, &format!("SEED {} SQUEEZE {}: SKY DISTANCES / {:.1}  {}", p.seed, sq, sky.shrink(p.grid.radius_km), groups_text(c.land_groups())));
            sheet.blit(&m, 0, k * (h + 8));
        }
        sheet.save(&out.join("squeeze.png")).unwrap();
    }
    if let Some(list) = opt("--seeds") {
        let seeds = parse_seeds(&list);
        let (w, h) = (720, 360);
        let cols = 2;
        let rows = seeds.len().div_ceil(cols);
        let mut sheet = Image::new(cols * (w + 8) + 8, rows * (h + 8) + 8, [240, 238, 230]);
        let mut ksheet = sheet.clone();
        let mut lines = Vec::new();
        for (k, &sd) in seeds.iter().enumerate() {
            let (q, secs) = if sd == seed { (p.clone(), secs) } else { timed(sd, &s) };
            println!("{}", line(&q, secs));
            let mut m = relief_map(&q.grid, &q.height_m, w, h, 3.0);
            label(&mut m, &format!("SEED {}", sd));
            sheet.blit(&m, 8 + (k % cols) * (w + 8), 8 + (k / cols) * (h + 8));
            let mut m = koppen_map(&q, &q.climate, w, h);
            label(&mut m, &format!("SEED {}  {}", sd, groups_text(q.climate.land_groups())));
            ksheet.blit(&m, 8 + (k % cols) * (w + 8), 8 + (k / cols) * (h + 8));
            lines.push(if sd == seed { report.clone() } else { climate_report(&q, &out) });
            lines.push(bands_text(&q.climate));
        }
        for l in &lines {
            println!("{}", l);
        }
        sheet.save(&out.join("seeds.png")).unwrap();
        with_legend(&ksheet).save(&out.join("seeds-koppen.png")).unwrap();
    }
    println!("wrote {}", out.display());
}
