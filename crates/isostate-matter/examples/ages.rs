//! The metal ages: full-chain hours per kilogram of every element the menu frees,
//! at each step of the ladder of capabilities (ages.rs), the step at which each
//! first becomes possible beside history's year, the ratios of iron, copper, tin,
//! silver and gold beside history's prices, and four pictures: the periodic table
//! coloured by the step that frees each element, an Ellingham chart from the
//! crate's own data with the furnace steps, hours against step, and copper's chain.
//!
//! cargo run --profile work -p isostate-matter --example ages -- [--out DIR] [--set name=value ...] [--world FILE]

use isostate_matter::ages::{self, Ages};
use isostate_matter::picture::{palette, ramp, Image};
use isostate_matter::solve::{self, Joint};
use isostate_matter::{generate, Capability, Data, Menu, World};

fn main() {
    let t0 = std::time::Instant::now();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (world, rest) = World::from_args(&args);
    // the pictures and the table go to --out, or to a folder in the system's temporary folder
    let out = rest.iter().position(|a| a == "--out").map(|i| rest[i + 1].clone())
        .unwrap_or_else(|| std::env::temp_dir().join("isostate-matter-ages").to_string_lossy().into_owned());
    std::fs::create_dir_all(&out).unwrap();
    let d = Data::load(world);
    let (m, st) = generate::bottom_up(&d);
    println!("world: {}; menu {} goods, {} rows in {:.3} s", d.world.describe(), st.goods, st.rows, st.secs);
    let steps = ages::ladder();
    let a = ages::run(&m, steps);
    let hist = ages::history(&d);
    let year = |e: usize| hist.iter().find(|h| h.0 == e).map(|h| h.1);
    // the table
    let mut csv = String::from("element,first_step");
    for s in &a.steps {
        csv.push_str(&format!(",{}", s.name));
    }
    csv.push_str(",history_year\n");
    println!("\n{:<4} {:<14} {:>10} {:>10} {:>10} {:>10} {:>10}  {}", "el", "first step", "first h/kg", "1400 C", "+chem", "+elec", "+Kroll", "history");
    let col = |name: &str| a.steps.iter().position(|s| s.name == name).unwrap();
    let (c1400, cchem, celec, ckroll) = (col("1400 C"), col("+ chemistry"), col("+ electricity"), col("+ Kroll"));
    let mut ranked = Vec::new();
    for (i, &(e, _)) in a.elements.iter().enumerate() {
        let first = a.first(i);
        let sym = &d.el.list[e].sym;
        csv.push_str(&format!("{sym},{}", first.map(|f| a.steps[f].name.clone()).unwrap_or_else(|| "never".into())));
        for h in &a.hours[i] {
            csv.push_str(&format!(",{}", if h.is_finite() { format!("{h:.6e}") } else { "".into() }));
        }
        csv.push_str(&format!(",{}\n", year(e).map(|y| y.to_string()).unwrap_or_default()));
        let Some(f) = first else { continue };
        let fmt = |h: f64| if h.is_finite() { format!("{h:.3e}") } else { "-".into() };
        println!("{:<4} {:<14} {:>10} {:>10} {:>10} {:>10} {:>10}  {}", sym, a.steps[f].name, fmt(a.hours[i][f]), fmt(a.hours[i][c1400]), fmt(a.hours[i][cchem]), fmt(a.hours[i][celec]), fmt(a.hours[i][ckroll]),
            year(e).map(|y| y.to_string()).unwrap_or_default());
        if let Some(y) = year(e) {
            ranked.push((e, f, y, a.hours[i][f]));
        }
    }
    std::fs::write(format!("{out}/ages.csv"), csv).unwrap();
    let freed = a.elements.iter().enumerate().filter(|(i, _)| a.first(*i).is_some()).count();
    let metals = a.elements.iter().enumerate().filter(|(i, (e, _))| a.first(*i).is_some() && d.el.list[*e].is_metal()).count();
    println!("\nelements freed at some step: {freed} ({metals} of them metals and metalloids)");
    // the emergent order against history's: the first step's index, ties broken by the hours at it
    let model: Vec<f64> = ranked.iter().map(|r| r.1 as f64 + (r.3.max(1e-9)).log10() / 100.0).collect();
    let hy: Vec<f64> = ranked.iter().map(|r| r.2 as f64).collect();
    let rho = ages::spearman(&model, &hy);
    let model_step: Vec<f64> = ranked.iter().map(|r| r.1 as f64).collect();
    let rho_step = ages::spearman(&model_step, &hy);
    println!("rank correlation with history's year over {} elements: {:.3} (by step and hours), {:.3} (by step alone)", ranked.len(), rho, rho_step);
    let mranked: Vec<&(usize, usize, i32, f64)> = ranked.iter().filter(|r| d.el.list[r.0].is_metal()).collect();
    let mm: Vec<f64> = mranked.iter().map(|r| r.1 as f64 + (r.3.max(1e-9)).log10() / 100.0).collect();
    let mh: Vec<f64> = mranked.iter().map(|r| r.2 as f64).collect();
    println!("the same over the {} metals and metalloids: {:.3}", mranked.len(), ages::spearman(&mm, &mh));
    // the ratios
    let fe = a.elements.iter().position(|x| d.el.list[x.0].sym == "Fe").unwrap();
    println!("\nhours a kg against iron's, beside history's prices against iron's:");
    println!("{:<4} {:>12} {:>10} {:>12} {:>10}", "", "model 1400 C", "1750", "model +elec", "1900");
    for (e, p1750, p1900) in ages::prices(&d) {
        let i = a.elements.iter().position(|x| x.0 == e).unwrap();
        let r = |c: usize| a.hours[i][c] / a.hours[fe][c];
        println!("{:<4} {:>12.3e} {:>10} {:>12.3e} {:>10}", d.el.list[e].sym, r(c1400), p1750, r(celec), p1900);
    }
    // each key on its own
    let w1 = ages::run(&m, ages::without_one());
    println!("\nwhat each named key is worth at 2000 C (elements lost without it, and hours a kg of some that stay):");
    let all = ages::run(&m, vec![{ let mut c = Capability::all(); c.hottest_c = 2000.0; c.named("all at 2000 C") }]);
    for (s, cap) in w1.steps.iter().enumerate() {
        let lost: Vec<&str> = w1.elements.iter().enumerate().filter(|(i, _)| all.hours[*i][0].is_finite() && !w1.hours[*i][s].is_finite()).map(|(_, x)| d.el.list[x.0].sym.as_str()).collect();
        let dear: Vec<String> = w1.elements.iter().enumerate().filter(|(i, _)| all.hours[*i][0].is_finite() && w1.hours[*i][s].is_finite() && w1.hours[*i][s] > 1.5 * all.hours[*i][0])
            .map(|(i, x)| format!("{} x{:.1}", d.el.list[x.0].sym, w1.hours[i][s] / all.hours[i][0])).collect();
        println!("  {:<22} lost: {} | dearer by half or more: {}", cap.name, if lost.is_empty() { "none".into() } else { lost.join(" ") }, if dear.is_empty() { "none".into() } else { dear.join(", ") });
    }
    println!("recursion sweeps per step: {:?} (all converged: {})", a.sweeps, a.converged.iter().all(|c| *c));
    // pictures
    periodic(&d, &a, &format!("{out}/periodic.png"));
    ellingham(&d, &format!("{out}/ellingham.png"));
    hours_chart(&d, &a, &format!("{out}/hours.png"));
    chain(&d, &m, "Cu", &format!("{out}/chain_copper.png"));
    println!("\npictures and ages.csv in {out}; {:.1} s in all", t0.elapsed().as_secs_f64());
}

fn fmt_h(h: f64) -> String {
    if !h.is_finite() {
        return "-".into();
    }
    if h < 0.01 { format!("{:.0e}", h) } else if h < 10.0 { format!("{h:.2}") } else if h < 1e4 { format!("{h:.0}") } else if h < 1e7 { format!("{:.0}K", h / 1e3) } else { format!("{:.0}M", h / 1e6) }
}

/// Where an element sits in the periodic table: (column 0..18, row 0..9), the lanthanides and
/// actinides in rows 8 and 9.
fn place(z: usize) -> (usize, usize) {
    match z {
        1 => (0, 0),
        2 => (17, 0),
        3..=4 => (z - 3, 1),
        5..=10 => (z - 5 + 12, 1),
        11..=12 => (z - 11, 2),
        13..=18 => (z - 13 + 12, 2),
        19..=36 => (z - 19, 3),
        37..=54 => (z - 37, 4),
        55..=56 => (z - 55, 5),
        57..=71 => (z - 57 + 2, 8),
        72..=86 => (z - 72 + 3, 5),
        87..=88 => (z - 87, 6),
        89..=103 => (z - 89 + 2, 9),
        _ => (0, 9),
    }
}

fn periodic(d: &Data, a: &Ages, path: &str) {
    let cw = 74;
    let ch = 74;
    let (x0, y0) = (20, 90);
    let mut img = Image::new(18 * cw + 40, 10 * ch + y0 + 140, [250, 248, 242]);
    img.text(20, 20, "WHEN EACH ELEMENT CAN FIRST BE FREED, AND ITS FULL-CHAIN HOURS A KG AT THE LAST STEP", 3, [30, 30, 30]);
    img.text(20, 52, "COLOUR: THE FIRST STEP OF THE LADDER AT WHICH A ROW MAKES IT PURE. GREY: NO STEP. EARTH'S CRUST AND CHEMISTRY.", 2, [80, 80, 80]);
    let n = a.steps.len();
    let stops = [[178, 24, 43], [239, 138, 98], [253, 219, 199], [209, 229, 240], [103, 169, 207], [33, 102, 172], [40, 40, 120]];
    for &(e, _) in &a.elements {
        let _ = e;
    }
    for z in 1..=92usize {
        let e = z - 1;
        let (c, r) = place(z);
        let x = x0 + c * cw;
        let y = y0 + r * ch + if r >= 8 { 20 } else { 0 };
        let i = a.elements.iter().position(|x| x.0 == e);
        let first = i.and_then(|i| a.first(i));
        let fill = match first {
            Some(f) => ramp(&stops, f as f64 / (n - 1) as f64),
            None => [205, 205, 205],
        };
        img.rect(x as i64, y as i64, (x + cw - 3) as i64, (y + ch - 3) as i64, fill);
        let ink = match first {
            Some(f) if f as f64 / (n - 1) as f64 > 0.75 => [255, 255, 255],
            _ => [20, 20, 20],
        };
        img.text(x + 5, y + 6, &d.el.list[e].sym, 3, ink);
        if let (Some(i), Some(_)) = (i, first) {
            let h = a.hours[i][n - 1];
            img.text(x + 5, y + 36, &fmt_h(h), 2, ink);
            img.text(x + 5, y + 54, &format!("{}", z), 2, ink);
        } else {
            img.text(x + 5, y + 54, &format!("{}", z), 2, ink);
        }
    }
    // the key
    let ky = y0 + 10 * ch + 40;
    for (s, cap) in a.steps.iter().enumerate() {
        let x = 20 + s * 90;
        img.rect(x as i64, ky as i64, (x + 80) as i64, (ky + 24) as i64, ramp(&stops, s as f64 / (n - 1) as f64));
        let label = cap.name.to_uppercase();
        img.text(x, ky + 30, &label.chars().take(13).collect::<String>(), 1, [30, 30, 30]);
    }
    img.text(20, ky + 60, "NUMBERS: HOURS OF LABOUR AND PLANT FOR A KG OF THE PURE ELEMENT AT THE LAST STEP (K THOUSAND, M MILLION), AND Z", 2, [60, 60, 60]);
    img.save(std::path::Path::new(path)).unwrap();
}

fn ellingham(d: &Data, path: &str) {
    let th = d.thermo();
    let (w, h) = (1400usize, 980usize);
    let mut img = Image::new(w, h, [250, 248, 242]);
    let (px0, py0, px1, py1) = (110i64, 90i64, 1180i64, 900i64);
    let (t0, t1) = (0.0, 2200.0);
    let (g0, g1) = (-1300.0, 200.0);
    let xp = |t: f64| px0 + ((t - t0) / (t1 - t0) * (px1 - px0) as f64) as i64;
    let yp = |g: f64| py1 - ((g - g0) / (g1 - g0) * (py1 - py0) as f64) as i64;
    img.text(20, 20, "ELLINGHAM CHART FROM THE CRATE'S OWN TABLES: FREE ENERGY OF FORMING EACH LOWEST OXIDE, KJ PER MOL O2", 3, [30, 30, 30]);
    img.text(20, 52, "A METAL'S OXIDE CARBON CAN REDUCE LIES ABOVE THE C-CO LINE. DASHED: THE LADDER'S FURNACE STEPS. KINKS: THE METAL MELTS OR BOILS.", 2, [80, 80, 80]);
    for g in (-1200..=200).step_by(200) {
        let y = yp(g as f64);
        img.line(px0, y, px1, y, [225, 222, 215]);
        img.text(20, (y - 6) as usize, &format!("{g}"), 2, [60, 60, 60]);
    }
    for t in (0..=2200).step_by(200) {
        let x = xp(t as f64);
        img.line(x, py0, x, py1, [225, 222, 215]);
        img.text((x - 12) as usize, (py1 + 10) as usize, &format!("{t}"), 2, [60, 60, 60]);
    }
    img.text(560, (py1 + 40) as usize, "TEMPERATURE, C", 2, [60, 60, 60]);
    for t in [800.0, 1000.0, 1200.0, 1400.0, 1600.0, 1800.0, 2000.0] {
        let x = xp(t);
        let mut y = py0;
        while y < py1 {
            img.line(x, y, x, (y + 6).min(py1), [150, 120, 90]);
            y += 14;
        }
    }
    img.line(px0, yp(0.0), px1, yp(0.0), [120, 120, 120]);
    let metals = ["Au", "Ag", "Hg", "Cu", "Pb", "Ni", "Co", "Sn", "Fe", "Zn", "W", "Mo", "Cr", "Mn", "Na", "Si", "Ti", "U", "Al", "Mg", "Ca", "Li", "V", "Nb"];
    let mut labels: Vec<(i64, String, [u8; 3])> = Vec::new();
    for (k, s) in metals.iter().enumerate() {
        let e = d.el.idx(s);
        let c = palette(k);
        let mut last: Option<(i64, i64)> = None;
        let mut t = 0.0;
        while t <= t1 {
            if let Some(g) = th.ellingham(e, t + 273.15) {
                let p = (xp(t), yp(g.clamp(g0, g1)));
                if let Some(l) = last {
                    img.thick(l.0, l.1, p.0, p.1, 2, c);
                }
                last = Some(p);
            }
            t += 10.0;
        }
        if let Some(l) = last {
            labels.push((l.1, format!("{s} {}", d.cp.list[d.cp.canonical(e, "low").unwrap()].name), c));
        }
    }
    // carbon's lines
    for (k, name) in [(0, "2C+O2=2CO"), (1, "C+O2=CO2")] {
        let mut last: Option<(i64, i64)> = None;
        let mut t = 0.0;
        while t <= t1 {
            let (a, b) = th.carbon_lines(t + 273.15);
            let g = if k == 0 { a } else { b };
            let p = (xp(t), yp(g));
            if let Some(l) = last {
                img.thick(l.0, l.1, p.0, p.1, 4, [0, 0, 0]);
            }
            last = Some(p);
            t += 10.0;
        }
        labels.push((last.unwrap().1, name.into(), [0, 0, 0]));
    }
    labels.sort_by_key(|l| l.0);
    let mut prev = -100;
    for (y, s, c) in labels {
        let yy = y.max(prev + 14);
        img.text((px1 + 10) as usize, (yy - 5).max(0) as usize, &s, 2, c);
        prev = yy;
    }
    img.save(std::path::Path::new(path)).unwrap();
}

fn hours_chart(d: &Data, a: &Ages, path: &str) {
    let (w, h) = (1500usize, 900usize);
    let mut img = Image::new(w, h, [250, 248, 242]);
    let (px0, py0, px1, py1) = (120i64, 90i64, 1260i64, 720i64);
    let n = a.steps.len();
    let (l0, l1) = (-2.0f64, 7.0f64);
    let xp = |s: usize| px0 + (s as f64 / (n - 1) as f64 * (px1 - px0) as f64) as i64;
    let yp = |hh: f64| py1 - ((hh.log10() - l0) / (l1 - l0) * (py1 - py0) as f64) as i64;
    img.text(20, 20, "FULL-CHAIN HOURS A KG OF EACH METAL AT EACH STEP OF THE LADDER (LOG SCALE)", 3, [30, 30, 30]);
    img.text(20, 52, "A LINE BEGINS AT THE STEP THAT FIRST FREES THE METAL; IT FALLS WHERE A NEW STEP OPENS A CHEAPER ROUTE.", 2, [80, 80, 80]);
    for k in (l0 as i64)..=(l1 as i64) {
        let y = yp(10f64.powi(k as i32));
        img.line(px0, y, px1, y, [225, 222, 215]);
        img.text(30, (y - 6) as usize, &format!("1E{k}"), 2, [60, 60, 60]);
    }
    for (s, cap) in a.steps.iter().enumerate() {
        let x = xp(s);
        img.line(x, py0, x, py1, [225, 222, 215]);
        let label = cap.name.to_uppercase();
        for (k, ch) in label.chars().collect::<Vec<_>>().chunks(8).enumerate() {
            img.text((x - 20).max(0) as usize, (py1 + 12 + k as i64 * 12) as usize, &ch.iter().collect::<String>(), 1, [60, 60, 60]);
        }
    }
    let show = ["Fe", "Cu", "Sn", "Pb", "Ag", "Au", "Zn", "Hg", "Ni", "Al", "Mg", "Ti", "W", "U", "Cr", "Nd"];
    for (k, s) in show.iter().enumerate() {
        let e = d.el.idx(s);
        let Some(i) = a.elements.iter().position(|x| x.0 == e) else { continue };
        let c = palette(k);
        let mut last: Option<(i64, i64)> = None;
        for st in 0..n {
            let hh = a.hours[i][st];
            if !hh.is_finite() {
                last = None;
                continue;
            }
            let p = (xp(st), yp(hh.clamp(10f64.powf(l0), 10f64.powf(l1))));
            if let Some(l) = last {
                img.thick(l.0, l.1, p.0, p.1, 3, c);
            } else {
                img.rect(p.0 - 4, p.1 - 4, p.0 + 5, p.1 + 5, c);
            }
            last = Some(p);
        }
        if let Some(l) = last {
            img.text((px1 + 14) as usize, (l.1 - 5 + (k as i64 % 3) * 4) as usize, s, 2, c);
        }
    }
    img.save(std::path::Path::new(path)).unwrap();
}

/// One element's cheapest chain at the last step but the arc, drawn as boxes: each row on a line,
/// indented by its depth, its inputs below it, its by-products beside.
fn chain(d: &Data, m: &Menu, sym: &str, path: &str) {
    let steps = ages::ladder();
    let cap = steps.iter().find(|s| s.name == "+ Kroll").unwrap().clone();
    let allowed = m.allowed(&cap);
    let p = solve::recursion(m, &allowed, Joint::Whole, &vec![0.0; m.sites.len()], 20_000);
    let e = d.el.idx(sym);
    let g = m.elements().iter().find(|x| x.0 == e).unwrap().1;
    let mut lines: Vec<(usize, String, String, [u8; 3])> = Vec::new();
    fn walk(m: &Menu, p: &solve::Prices, g: usize, depth: usize, lines: &mut Vec<(usize, String, String, [u8; 3])>, seen: &mut Vec<usize>) {
        if depth > 14 || seen.contains(&g) {
            return;
        }
        seen.push(g);
        let Some(ri) = p.best[g] else { return };
        let r = &m.rows[ri];
        let q = r.out_of(g);
        let by: Vec<String> = r.outs.iter().filter(|o| o.0 != g).map(|o| format!("{} {}", m.goods[o.0].name, fmt_kg(o.1 / q))).collect();
        let col = match r.class {
            "mine" => [120, 90, 60],
            "crush" | "concentrate" => [90, 120, 90],
            "furnace" | "engine" | "work" => [180, 100, 40],
            _ => [40, 70, 140],
        };
        lines.push((depth, format!("[{}] {}: {} H A KG", r.class, r.name, fmt_h(p.p[g])), if by.is_empty() { String::new() } else { format!("ALSO GIVES: {}", by.join(", ")) }, col));
        for &(gi, _) in &r.ins {
            if m.goods[gi].is_free() {
                continue;
            }
            if m.goods[gi].is_energy() && depth > 0 {
                continue;
            }
            walk(m, p, gi, depth + 1, lines, seen);
        }
    }
    fn fmt_kg(x: f64) -> String {
        if x >= 0.01 { format!("{x:.2} KG") } else { format!("{:.1} G", x * 1000.0) }
    }
    let mut seen = Vec::new();
    walk(m, &p, g, 0, &mut lines, &mut seen);
    let lh = 44;
    let mut img = Image::new(1900, 110 + lines.len() * lh + 40, [250, 248, 242]);
    img.text(20, 20, &format!("THE CHEAPEST CHAIN TO A KG OF {} AT THE STEP '+ KROLL' (HOURS OF LABOUR AND PLANT, EVERY BY-PRODUCT THROWN AWAY)", d.el.list[e].name.to_uppercase()), 3, [30, 30, 30]);
    img.text(20, 52, "EACH LINE A ROW; ITS INPUTS BELOW IT, INDENTED. ENERGY IS DRAWN AT THE TOP ROW ONLY.", 2, [80, 80, 80]);
    for (k, (depth, s, by, c)) in lines.iter().enumerate() {
        let y = 100 + k * lh;
        let x = 20 + depth * 40;
        img.rect(x as i64 - 6, y as i64 - 4, x as i64 - 2, y as i64 + 26, *c);
        img.text(x, y, &s.to_uppercase().chars().take(140).collect::<String>(), 2, *c);
        if !by.is_empty() {
            img.text(x + 10, y + 18, &by.to_uppercase().chars().take(170).collect::<String>(), 1, [110, 110, 110]);
        }
    }
    img.save(std::path::Path::new(path)).unwrap();
}
