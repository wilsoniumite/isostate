//! The players' knobs (`knobs::KNOBS`) tried at the ends of their ranges, and drawn.
//!
//!     cargo run --profile work -p isostate-globe --example knobs -- --ends --seeds 1-4
//!
//! makes the default planet of each seed, then each knob alone at its low end
//! and at its high end on each seed, and prints a line for each: how long it
//! took against the default of its seed, the land, the Köppen groups, the ice,
//! whether a played area was found, and anything wrong (`knobs::faults`). A
//! run that panics is caught and printed as one. Other modes:
//!
//! - `--only KEY,KEY` with `--ends`: those knobs alone; `--values 0.1,0.2`: those
//!   values in place of its ends (still clamped into its range);
//! - `--combos 12`: twelve planets with every knob drawn at random (each at its
//!   low end, its high end, or anywhere between, a third of the time each),
//!   combination k on seed k, each against the default of its seed, and a
//!   picture of each, `combo-KK.png`;
//! - `--sheet`: `knobs.png`, a row for each knob at low, default and high on
//!   seed 1, each frame the heights with the sea above and the Köppen classes
//!   below; the plates' knobs and the sky's also on sheets of their own,
//!   `knobs-ground.png` and `knobs-sky.png`, and the rock's on
//!   `knobs-rock.png`, each frame its geology above and its riches below
//!   (`--rock-only` draws that sheet alone);
//! - `--strange "radius=150,rain=4;eras=1,land=0.9"`: `strange.png`, a frame
//!   for each combination (`;` between them), on `--seeds`, one for each;
//! - `--fingerprint`: the default planet's fingerprint on each of `--seeds`;
//! - `--n N`: the plates' grid (256 otherwise); `--out DIR` where pictures go.

use std::path::PathBuf;
use std::time::Instant;

use isostate_globe::area;
use isostate_globe::grid::V3;
use isostate_globe::knobs::{KNOBS, faults, knob};
use isostate_globe::picture::{Image, geology_map, koppen_map, relief_map, riches_map};
use isostate_globe::{Planet, Settings, make};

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

/// Knobs turned from text, `key=value,...`.
fn turned(base: &Settings, spec: &str) -> Settings {
    let mut s = base.clone();
    for kv in spec.split(',').filter(|v| !v.is_empty()) {
        let (k, v) = kv.split_once('=').expect("key=value");
        knob(k).unwrap_or_else(|| panic!("no knob {k}")).set(&mut s, v.parse().unwrap());
    }
    s
}

/// What came of one planet.
struct Run {
    secs: f64,
    area_secs: f64,
    planet: Option<Planet>,
    text: String,
}

fn groups(g: [f64; 5]) -> String {
    format!("A {:>2.0} B {:>2.0} C {:>2.0} D {:>2.0} E {:>3.0}", g[0] * 100.0, g[1] * 100.0, g[2] * 100.0, g[3] * 100.0, g[4] * 100.0)
}

/// Makes a planet, catching a panic, and says what came of it.
fn run(seed: u64, s: &Settings) -> Run {
    let t = Instant::now();
    let made = std::panic::catch_unwind(|| make(seed, s));
    let secs = t.elapsed().as_secs_f64();
    let p = match made {
        Ok(p) => p,
        Err(e) => {
            let why = e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|v| v.to_string())).unwrap_or_default();
            return Run { secs, area_secs: 0.0, planet: None, text: format!("PANIC {why}") };
        }
    };
    let t = Instant::now();
    let lapse = s.climate.lapse_c_km;
    let hf = |q: V3| p.height_at(q);
    let found = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| area::best(&p.climate, &hf, lapse, 240.0, 168.0)));
    let area_secs = t.elapsed().as_secs_f64();
    let area = match &found {
        Ok(Some((a, h))) => format!("area {:>3.0} deg abc {}", a.lat.to_degrees(), if h.abc(1e-9) { "yes" } else { "no " }),
        Ok(None) => "area none       ".to_string(),
        Err(_) => "area PANIC      ".to_string(),
    };
    let bad = faults(&p);
    let hmax = p.height_m.iter().cloned().fold(f32::MIN, f32::max);
    let hmin = p.height_m.iter().cloned().fold(f32::MAX, f32::min);
    let text = format!(
        "land {:.3} | {} | ice {:>4.1}% | heights {:>6.0} to {:>5.0} m | {} | {}",
        p.land_share(),
        groups(p.climate.land_groups()),
        p.climate.ice_share() * 100.0,
        hmin,
        hmax,
        area,
        if bad.is_empty() { "ok".to_string() } else { format!("FAULTS {}", bad.join("; ")) }
    );
    Run { secs, area_secs, planet: Some(p), text }
}

/// A frame: the heights with the sea above, Köppen's classes below, a label on top.
fn frame(p: &Planet, w: usize, h: usize, title: &str) -> Image {
    let mut out = Image::new(w, 2 * h + 18, [250, 248, 240]);
    out.text(3, 3, title, 2, [30, 30, 30]);
    out.blit(&relief_map(&p.grid, &p.height_m, w, h, 3.0), 0, 16);
    out.blit(&koppen_map(p, &p.climate, w, h), 0, h + 18);
    out
}

/// A frame of the rock: the geological map above, the riches below.
fn rock_frame(p: &Planet, w: usize, h: usize, title: &str) -> Image {
    let mut out = Image::new(w, 2 * h + 18, [250, 248, 240]);
    out.text(3, 3, title, 2, [30, 30, 30]);
    out.blit(&geology_map(p, w, h), 0, 16);
    out.blit(&riches_map(p, w, h), 0, h + 18);
    out
}

/// Whether a knob is the rock's, drawn on the rock's sheet.
fn rocky(k: &isostate_globe::Knob) -> bool {
    k.moves.starts_with("rock.")
}

fn value_text(v: f64) -> String {
    if v == v.round() && v.abs() < 1e6 { format!("{}", v as i64) } else { format!("{:.2}", v) }
}

/// A sheet with a row for each knob given: low, default, high.
fn sheet(base: &Settings, seed: u64, ks: &[usize], fw: usize, fh: usize) -> Image {
    let label_w = 190;
    let row_h = 2 * fh + 18 + 10;
    let mut img = Image::new(label_w + 3 * (fw + 8) + 4, ks.len() * row_h + 36, [236, 233, 224]);
    let what = if ks.iter().all(|&k| rocky(&KNOBS[k])) { "GEOLOGY ABOVE, RICHES BELOW" } else { "HEIGHTS ABOVE, KOPPEN BELOW" };
    img.text(8, 8, &format!("SEED {}: EACH KNOB AT LOW, DEFAULT, HIGH. {}", seed, what), 2, [30, 30, 30]);
    for (r, &k) in ks.iter().enumerate() {
        let kn = &KNOBS[k];
        let y = 32 + r * row_h;
        img.text(8, y + 6, kn.name, 3, [30, 30, 30]);
        img.text(8, y + 30, &format!("{} {}-{}", kn.key, value_text(kn.low), value_text(kn.high)), 2, [80, 80, 80]);
        // the supercontinents' low end is the seed's choice, which is its default:
        // draw one, the seed's choice, two
        let vals = if kn.key == "supercontinents" { [1.0, 0.0, 2.0] } else { [kn.low, kn.default, kn.high] };
        for (j, &v) in vals.iter().enumerate() {
            let mut s = base.clone();
            kn.set(&mut s, v);
            let r = run(seed, &s);
            let title = format!("{} {}{}", kn.key, value_text(v), if j == 1 { " DEFAULT" } else { "" });
            println!("sheet {:<16} {:>8} | {:>5.1} s | {}", kn.key, value_text(v), r.secs, r.text);
            let f = match &r.planet {
                Some(p) if rocky(kn) => rock_frame(p, fw, fh, &title),
                Some(p) => frame(p, fw, fh, &title),
                None => Image::new(fw, 2 * fh + 18, [200, 60, 60]),
            };
            img.blit(&f, label_w + j * (fw + 8), y);
        }
    }
    img
}

/// A small random draw, so that the combinations are the same every time.
struct Draw(u64);

impl Draw {
    fn next(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let opt = |name: &str| a.iter().position(|x| x == name).and_then(|i| a.get(i + 1)).cloned();
    let has = |name: &str| a.iter().any(|x| x == name);
    let out = PathBuf::from(opt("--out").unwrap_or_else(|| ".".into()));
    std::fs::create_dir_all(&out).unwrap();
    let seeds = parse_seeds(&opt("--seeds").unwrap_or_else(|| "1-4".into()));
    let mut base = Settings::default();
    if let Some(n) = opt("--n") {
        base.n = n.parse().unwrap();
    }
    // a panic is caught and printed in the line; keep the hook's own message short
    std::panic::set_hook(Box::new(|info| eprintln!("  (panic: {info})")));

    if has("--fingerprint") {
        for &seed in &seeds {
            let t = Instant::now();
            let p = make(seed, &base);
            println!("seed {} n {} fingerprint {:016x} {:.1} s", seed, base.n, p.fingerprint(), t.elapsed().as_secs_f64());
        }
    }

    let mut reference = std::collections::BTreeMap::new();
    let mut default_secs = |seed: u64| -> f64 {
        *reference.entry(seed).or_insert_with(|| {
            let r = run(seed, &base);
            println!("default seed {} | {:>5.1} s, area {:.1} s | {}", seed, r.secs, r.area_secs, r.text);
            r.secs + r.area_secs
        })
    };

    if has("--ends") {
        for &seed in &seeds {
            default_secs(seed);
        }
        let only = opt("--only");
        let values: Option<Vec<f64>> = opt("--values").map(|v| v.split(',').map(|x| x.parse().unwrap()).collect());
        for kn in KNOBS.iter().filter(|k| only.as_deref().is_none_or(|o| o.split(',').any(|x| x == k.key))) {
            let vals = values.clone().unwrap_or_else(|| vec![kn.low, kn.high]);
            for &v in &vals {
                for &seed in &seeds {
                    let mut s = base.clone();
                    kn.set(&mut s, v);
                    let r = run(seed, &s);
                    let ratio = (r.secs + r.area_secs) / default_secs(seed);
                    println!(
                        "{:<16} {:>8} seed {} | {:>5.1} s, area {:>4.1} s, x{:.2}{} | {}",
                        kn.key,
                        value_text(v),
                        seed,
                        r.secs,
                        r.area_secs,
                        ratio,
                        if ratio > 3.0 { " SLOW" } else { "" },
                        r.text
                    );
                }
            }
        }
    }

    if let Some(k) = opt("--combos") {
        let k: u64 = k.parse().unwrap();
        let mut d = Draw(0x9E37_79B9_7F4A_7C15);
        for c in 1..=k {
            let mut s = base.clone();
            let mut spec = Vec::new();
            for kn in KNOBS.iter() {
                let pick = d.next();
                let v = if pick < 1.0 / 3.0 { kn.low } else if pick < 2.0 / 3.0 { kn.high } else { kn.low + (kn.high - kn.low) * d.next() };
                let v = kn.set(&mut s, v);
                spec.push(format!("{}={}", kn.key, value_text(v)));
            }
            let r = run(c, &s);
            let ratio = (r.secs + r.area_secs) / default_secs(c);
            println!("combo {:>2} seed {} | {:>5.1} s, area {:>4.1} s, x{:.2}{} | {}", c, c, r.secs, r.area_secs, ratio, if ratio > 3.0 { " SLOW" } else { "" }, r.text);
            println!("  {}", spec.join(","));
            if let Some(p) = &r.planet {
                frame(p, 720, 360, &format!("COMBO {} SEED {}", c, c)).save(&out.join(format!("combo-{:02}.png", c))).unwrap();
            }
        }
    }

    if has("--sheet") {
        let seed = seeds[0];
        let (fw, fh) = (288, 144);
        let all: Vec<usize> = (0..KNOBS.len()).collect();
        let ground: Vec<usize> = all.iter().copied().filter(|&k| !KNOBS[k].moves.starts_with("climate.") && !rocky(&KNOBS[k])).collect();
        let sky: Vec<usize> = all.iter().copied().filter(|&k| KNOBS[k].moves.starts_with("climate.")).collect();
        let rock: Vec<usize> = all.iter().copied().filter(|&k| rocky(&KNOBS[k])).collect();
        if has("--rock-only") {
            sheet(&base, seed, &rock, fw, fh).save(&out.join("knobs-rock.png")).unwrap();
            println!("wrote {}", out.display());
            return;
        }
        let g = sheet(&base, seed, &ground, fw, fh);
        let s = sheet(&base, seed, &sky, fw, fh);
        sheet(&base, seed, &rock, fw, fh).save(&out.join("knobs-rock.png")).unwrap();
        g.save(&out.join("knobs-ground.png")).unwrap();
        s.save(&out.join("knobs-sky.png")).unwrap();
        // both on one sheet
        let mut both = Image::new(g.w.max(s.w), g.h + s.h - 32, [236, 233, 224]);
        both.blit(&g, 0, 0);
        let mut rest = Image::new(s.w, s.h - 32, [236, 233, 224]);
        for y in 32..s.h {
            for x in 0..s.w {
                rest.set(x, y - 32, s.get(x, y));
            }
        }
        both.blit(&rest, 0, g.h);
        both.save(&out.join("knobs.png")).unwrap();
    }

    if let Some(list) = opt("--strange") {
        let specs: Vec<&str> = list.split(';').collect();
        let (fw, fh) = (540, 270);
        let cols = 2;
        let rows = specs.len().div_ceil(cols);
        let mut img = Image::new(cols * (fw + 8) + 8, rows * (2 * fh + 18 + 60) + 8, [236, 233, 224]);
        for (k, spec) in specs.iter().enumerate() {
            let seed = seeds[k % seeds.len()];
            let s = turned(&base, spec);
            let r = run(seed, &s);
            println!("strange {} seed {} | {:>5.1} s | {}\n  {}", k + 1, seed, r.secs, r.text, spec);
            let (x, y) = (8 + (k % cols) * (fw + 8), 8 + (k / cols) * (2 * fh + 18 + 60));
            if let Some(p) = &r.planet {
                img.blit(&frame(p, fw, fh, &format!("{} SEED {}", k + 1, seed)), x, y);
            }
            // the knobs under the frame as they were set (clamped), in lines of
            // about 60 letters
            let mut line = String::new();
            let mut ly = y + 2 * fh + 22;
            let named: Vec<&str> = spec.split(',').filter_map(|kv| kv.split_once('=').map(|(k, _)| k)).collect();
            let shown: Vec<String> = KNOBS.iter().filter(|k| named.contains(&k.key)).map(|k| format!("{}={}", k.key, value_text(k.get(&s)))).collect();
            for part in shown.iter() {
                if line.len() + part.len() > 64 {
                    img.text(x + 2, ly, &line, 2, [40, 40, 40]);
                    ly += 13;
                    line.clear();
                }
                line += part;
                line += " ";
            }
            img.text(x + 2, ly, &line, 2, [40, 40, 40]);
        }
        img.save(&out.join("strange.png")).unwrap();
    }
    println!("wrote {}", out.display());
}
