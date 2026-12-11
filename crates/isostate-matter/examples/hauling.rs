//! Hauling by hand from physics (docs/designs/matter-haul.md): every row's haul hours, read on Earth's generic
//! endowment (deposits.rs's, not a played area), with every era switch off but what is named.
//!
//! cargo run --profile work -p isostate-matter --example hauling -- [--out DIR] [--set p.NAME=V ...]
//!
//! It prints the menu's census of haul, the rules' checks (the fluids, the solid part of a waste), hand haul
//! hours a tonne for coal, iron ore, stone, clay and copper and tin concentrate, row and full chain at the
//! 1750 and 1900 steps beside the hours matter charges today, the grades of every deposit type, the keyed rows
//! whose haul exceeds their written labour, the spalling check, the stripping beside sites_solve.rs's, the
//! templates' lift, and the rock and earth rates beside the templates' and the core's. A picture of haul hours
//! a tonne by grade for each deposit type goes to --out (default: the system's temporary folder).
//!
//! Haul is one class of five (haul, tend, clerk, judge, presence): wherever a ruler of all the labour is set
//! beside it, haul is a part of it, never the whole.

use std::path::PathBuf;

use isostate_matter::deposits::GRADES;
use isostate_matter::hauling::{self, Face, Haul};
use isostate_matter::kinds::{self, Flag};
use isostate_matter::menu::{Kind, Menu};
use isostate_matter::picture::{palette, Image};
use isostate_matter::principles::{self, Principles, Settings};
use isostate_matter::solve::Prices;
use isostate_matter::{inventions, Data};

/// A man's work kept up, MJ an hour (rules.rs's "a man's work").
const MAN_MJ_H: f64 = 0.27;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (world, s, rest) = Settings::from_args(&args);
    let mut out = std::env::temp_dir();
    let mut i = 0;
    while i < rest.len() {
        if rest[i] == "--out" && i + 1 < rest.len() {
            out = PathBuf::from(&rest[i + 1]);
            i += 2;
        } else {
            i += 1;
        }
    }
    let d = Data::load(world);
    let (m, pr, _) = inventions::build(&d, &s);
    let hw = hauling::handwork();
    let br = hauling::breakdown(&m, &d, &pr);
    let per_main: Vec<f64> = br.iter().map(|h| h.hours()).collect();
    let per_act = hauling::per_activity(&m, &per_main);
    let est_act: Vec<f64> = m.rows.iter().zip(&br).map(|(r, h)| h.estimated_h * r.out_of(r.main)).collect();
    let kinds_of = kinds::of_menu(&m, &d, &pr);
    let ks = kinds::all();
    println!("Hauling by hand, from physics: Earth's generic endowment (deposits.rs), {} rows, {} goods.", m.rows.len(), m.goods.len());
    println!("Haul is one class of five (haul, tend, clerk, judge, presence). Era switches: {:?}", s.era);

    census(&m, &br, &kinds_of);
    checks(&m, &d, &pr);
    let steps = [principles::step("1750"), principles::step("1900")];
    let ps: Vec<Prices> = steps.iter().map(|c| principles::prices(&m, &pr.settings, c)).collect();
    headline(&m, &d, &br, &per_act, &est_act, &ps);
    let grades = grades(&m, &d, &per_act, &ps[1]);
    picture(&grades, &out.join("matter-haul-grades.png"));
    keyed(&m, &br, &kinds_of, ks);
    spalling(&m, &d);
    stripping(&d, hw);
    templates_lift(&m, &d, &pr, &br);
    beside_templates(hw);
}

fn census(m: &Menu, br: &[Haul], kinds_of: &[Option<usize>]) {
    let ks = kinds::all();
    println!("\n== The census: rows by kind, those with mass, and their haul ==");
    println!("{:<34} {:>6} {:>9} {:>12} {:>12} {:>10}", "kind", "rows", "with mass", "median h/t", "max h/t", "estimated");
    let mut all_h = 0.0;
    let mut all_e = 0.0;
    let mut with_mass = 0;
    let mut without = 0;
    for (ki, k) in ks.iter().enumerate() {
        let rows: Vec<usize> = (0..m.rows.len()).filter(|&r| kinds_of[r] == Some(ki)).collect();
        if rows.is_empty() {
            continue;
        }
        let mut hs: Vec<f64> = Vec::new();
        let (mut h_sum, mut e_sum) = (0.0, 0.0);
        for &r in &rows {
            let b = &br[r];
            if b.moved_t() > 0.0 || b.hours() > 0.0 {
                // hours a tonne of the main good, where the main good has mass; else hours a unit
                hs.push(b.hours() * 1000.0);
                h_sum += b.hours();
                e_sum += b.estimated_h;
            }
        }
        with_mass += hs.len();
        without += rows.len() - hs.len();
        all_h += h_sum;
        all_e += e_sum;
        hs.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let med = if hs.is_empty() { 0.0 } else { hs[hs.len() / 2] };
        let mx = hs.last().copied().unwrap_or(0.0);
        let share = if h_sum > 0.0 { e_sum / h_sum } else { 0.0 };
        println!("{:<34} {:>6} {:>9} {:>12.3} {:>12.3} {:>9.0}%", k.name, rows.len(), hs.len(), med, mx, 100.0 * share);
    }
    let unkinded = kinds_of.iter().filter(|k| k.is_none()).count();
    println!("rows with mass and haul: {with_mass}; rows with no mass (energy, products of products, fluids only): {without}; rows with no kind: {unkinded}");
    println!("(h/t: hours for 1,000 units of the row's main good: a tonne where the main good is a material)");
    println!("share of the menu's haul hours resting on estimates, each row's hours for one unit of its main good summed: {:.0}%", 100.0 * all_e / all_h.max(1e-300));
}

fn checks(m: &Menu, d: &Data, pr: &Principles) {
    println!("\n== The rules' checks ==");
    let mut fl: Vec<&str> = (0..m.goods.len())
        .filter(|&g| hauling::is_fluid(m, d, g) && m.rows.iter().any(|r| r.ins.iter().chain(&r.outs).any(|x| x.0 == g)))
        .map(|g| m.goods[g].name.as_str())
        .collect();
    fl.sort();
    println!("fluids, not hauled ({}): {}", fl.len(), fl.join("; "));
    // the solid part of a waste: a furnace row (ash only) and a dressing row (tailings, input less output)
    let show = |label: &str, pick: &dyn Fn(&isostate_matter::Row) -> bool| {
        if let Some(r) = m.rows.iter().find(|r| pick(r)) {
            let all: f64 = r.waste.iter().map(|w| d.el.mass_kg(&w.1)).sum();
            let solid = hauling::solid_waste_kg(m, d, r);
            let kin: f64 = r.ins.iter().filter(|x| !m.goods[x.0].atoms.is_empty()).map(|x| x.1).sum();
            let kout: f64 = r.outs.iter().filter(|x| !m.goods[x.0].atoms.is_empty()).map(|x| x.1).sum();
            println!("{label}: {} [{}]: in {:.4} kg, out {:.4} kg, waste {:.4} kg of atoms, of it solid {:.4} kg (hot: {})", r.name, r.class, kin, kout, all, solid, hauling::is_hot(m, r));
        }
    };
    show("furnace, wood", &|r| r.class == "furnace" && r.name.starts_with("burn wood") && r.name.contains("with air"));
    show("furnace, coal", &|r| r.class == "furnace" && r.name.starts_with("burn bituminous coal") && r.name.contains("with air"));
    show("dressing", &|r| r.class == "concentrate" && r.name.starts_with("gravity separation of crushed porphyry copper"));
    show("smelting", &|r| r.class == "smelt");
    if std::env::var("HAUL_DEBUG").is_ok() {
        let br = hauling::breakdown(m, d, pr);
        for (ri, r) in m.rows.iter().enumerate() {
            if r.class == "furnace" && !r.waste.is_empty() && ri % 40 == 0 {
                println!("DEBUG {} [{}] ins {:?} outs {:?} {:?}", r.name, r.class, r.ins, r.outs, br[ri]);
            }
        }
    }
}

/// A good by a prefix of its name.
fn good(m: &Menu, name: &str) -> Option<usize> {
    m.goods.iter().position(|g| g.name == name).or_else(|| m.goods.iter().position(|g| g.name.starts_with(name)))
}

fn headline(m: &Menu, d: &Data, br: &[Haul], per_act: &[f64], est_act: &[f64], ps: &[Prices]) {
    println!("\n== Hand haul hours a tonne, row and full chain, beside matter's hours today ==");
    println!("Full chain: the cost recursion of Leontief and Sraffa along the rows Prices.best chooses at each step, haul hours in place of hours;");
    println!("joint products share a row's haul by their value at that step's prices. 'today' is matter's own hours (labour and plant) at the row, and the");
    println!("good's price in hours (its whole chain) at the step. No ruler is printed: matter-rulers' command is not on this branch's base.");
    let items: [(&str, &str); 8] = [
        ("coal at the pit, underground, 50 m", "bituminous coal field ore, typical, 50 m"),
        ("coal, washed or picked (the mineral)", "bituminous coal (dry and ash-free)"),
        ("iron ore at the pit, ironstone, 50 m", "ironstone of the coal measures ore, typical, 50 m"),
        ("iron ore at the pit, banded, 50 m", "banded iron formation ore, typical, 50 m"),
        ("stone (limestone at the quarry)", "limestone ore, typical"),
        ("clay (fireclay and kaolin at the pit)", "fireclay and kaolin ore, typical"),
        ("copper concentrate (chalcopyrite)", "chalcopyrite"),
        ("tin concentrate (cassiterite)", "cassiterite"),
    ];
    println!("{:<40} {:>5} {:>9} {:>9} {:>9} {:>11} {:>11} {:>9}  {}", "good", "step", "row haul", "row today", "chain", "chain today", "chain est.", "of which", "the row");
    for (label, name) in items {
        let Some(g) = good(m, name) else {
            println!("{label:<40} (no good named {name})");
            continue;
        };
        for (si, p) in ps.iter().enumerate() {
            let step = if si == 0 { "1750" } else { "1900" };
            let Some(ri) = p.best[g] else {
                println!("{label:<40} {step:>5} (not made at this step)");
                continue;
            };
            let r = &m.rows[ri];
            let q = r.out_of(r.main).max(1e-300);
            let chain = hauling::chain(m, per_act, p, &p.best);
            let chain_e = hauling::chain(m, est_act, p, &p.best);
            let b = &br[ri];
            let parts = format!("fill {:.2} wheel {:.2} again {:.2} break {:.2} put {:.2} over {:.2}", b.fill_h * 1000.0, b.wheel_h * 1000.0, b.rehandle_h * 1000.0,
                b.break_h * 1000.0, b.put_h * 1000.0, b.over_h * 1000.0);
            println!("{label:<40} {step:>5} {:>9.2} {:>9.2} {:>9.2} {:>11.2} {:>10.0}%  {parts}  [{}]", b.hours() * 1000.0, r.hours() / q * 1000.0, chain[g] * 1000.0, p.p[g] * 1000.0,
                100.0 * chain_e[g] / chain[g].max(1e-300), r.name);
        }
    }
    let _ = d;
}

/// Each deposit type's haul a tonne by grade, in its shallowest band: (type, method, [mine row h/t; 3],
/// [h a tonne of concentrate along the ore's own chain; 3], the dressing method).
type GradeLine = (String, String, [f64; 3], [f64; 3], String);

fn grades(m: &Menu, d: &Data, per_act: &[f64], p: &Prices) -> Vec<GradeLine> {
    println!("\n== Grades: hand haul hours a tonne, each deposit type in its shallowest band, at the 1900 step ==");
    println!("(mine: the mine row, a tonne of ore; conc: a tonne of the dressing row's main mineral along the ore's own chain, by the dressing method the");
    println!(" typical grade's cheapest row uses at 1900, or the first it has; element: a tonne of the freed element along the same chain, where its best chain");
    println!(" passes through the ore's minerals)");
    println!("{:<46} {:<12} {:>24} {:>30} {:>30}  {}", "type", "method", "mine rich/typ/lean", "conc rich/typ/lean", "element rich/typ/lean", "dressing");
    let mut lines = Vec::new();
    for (di, dt) in d.deposits.iter().enumerate() {
        // the shallowest band's ores of each grade
        let depth = d.ores.iter().filter(|o| o.deposit == di).map(|o| o.depth_m).fold(f64::INFINITY, f64::min);
        let ores: Vec<usize> = GRADES.iter().filter_map(|gr| d.ores.iter().position(|o| o.deposit == di && o.grade == gr.0 && o.depth_m == depth)).collect();
        if ores.len() != 3 {
            continue;
        }
        // the dressing method: the cheapest at 1900 for the typical grade's main mineral, among this ore's rows
        let methods = ["froth flotation", "gravity separation", "magnetic separation", "high-intensity magnetic separation", "hand-sorting", "wash coal", "hand-pick coal",
            "gas plant", "gas plant with helium", "separate oil from water"];
        let cand: Vec<&str> = methods.iter().copied().filter(|mm| ores.iter().all(|&o| hauling::ore_chain(m, d, o, mm).is_some())).collect();
        let method = cand.iter().copied().min_by(|a, b| {
            let c = |mm: &str| hauling::ore_chain(m, d, ores[1], mm).map(|oc| principles::unit_cost(m, &m.rows[oc.dress], &p.p, &vec![0.0; m.sites.len()])).unwrap_or(f64::INFINITY);
            c(a).partial_cmp(&c(b)).unwrap_or(std::cmp::Ordering::Equal)
        });
        let mut mine = [0.0; 3];
        let mut conc = [f64::NAN; 3];
        let mut el = [f64::NAN; 3];
        for (k, &o) in ores.iter().enumerate() {
            let og = m.goods.iter().position(|g| g.kind == Kind::Ore(o));
            if let Some(mr) = og.and_then(|og| m.rows.iter().position(|r| r.class == "mine" && r.main == og)) {
                mine[k] = per_act[mr] / m.rows[mr].out_of(m.rows[mr].main) * 1000.0;
            }
            if let Some(mm) = method {
                if let Some(oc) = hauling::ore_chain(m, d, o, mm) {
                    let h = hauling::along_ore(m, &oc, per_act, p);
                    conc[k] = h[oc.conc] * 1000.0;
                    if let Some(e) = oc.element {
                        let base = hauling::chain(m, per_act, p, &p.best);
                        if (h[e] - base[e]).abs() > 1e-12 * base[e].abs().max(1e-300) || k == 1 {
                            el[k] = h[e] * 1000.0;
                        }
                    }
                }
            }
        }
        let f3 = |v: [f64; 3]| if v.iter().all(|x| x.is_finite()) { format!("{:.2}/{:.2}/{:.2}", v[0], v[1], v[2]) } else { "-".to_string() };
        println!("{:<46} {:<12} {:>24} {:>30} {:>30}  {}", format!("{} ({:.0} m)", dt.name, depth), dt.method, f3(mine), f3(conc), f3(el), method.unwrap_or("-"));
        lines.push((dt.name.clone(), dt.method.clone(), mine, conc, method.unwrap_or("-").to_string()));
    }
    lines
}

fn picture(lines: &[GradeLine], path: &std::path::Path) {
    let rows: Vec<&GradeLine> = lines.iter().filter(|l| l.3.iter().all(|x| x.is_finite() && *x > 0.0)).collect();
    let (x0, rh, w) = (330usize, 16usize, 1180usize);
    let h = 90 + rh * rows.len() + 50;
    let mut img = Image::new(w, h, [255, 255, 255]);
    img.text(10, 10, "Hand haul hours a tonne of concentrate, along each ore's own chain, by grade (1900 step)", 2, [0, 0, 0]);
    img.text(10, 34, "Earth's generic endowment, each type's shallowest band. Log scale. Haul is one class of five.", 1, [60, 60, 60]);
    let lo = 1.0f64.ln();
    let hi = 1e7f64.ln();
    let xw = (w - x0 - 30) as f64;
    let xp = |v: f64| x0 as i64 + ((v.clamp(1.0, 1e7).ln() - lo) / (hi - lo) * xw) as i64;
    for t in [1.0, 10.0, 100.0, 1e3, 1e4, 1e5, 1e6, 1e7] {
        let x = xp(t);
        img.line(x, 60, x, (80 + rh * rows.len()) as i64, [210, 210, 210]);
        img.text(x as usize - 8, 64, &format!("{t:e}"), 1, [80, 80, 80]);
    }
    for (k, gr) in ["rich", "typical", "lean"].iter().enumerate() {
        let c = palette(k);
        let lx = 10 + 120 * k;
        img.rect(lx as i64, (h - 30) as i64, lx as i64 + 12, (h - 18) as i64, c);
        img.text(lx + 18, h - 30, gr, 1, [0, 0, 0]);
    }
    img.text(400, h - 30, "hours a tonne (bars: rich, typical, lean, top to bottom)", 1, [0, 0, 0]);
    for (i, l) in rows.iter().enumerate() {
        let y = 80 + rh * i;
        let label: String = format!("{} ({})", l.0, l.4).chars().take(52).collect();
        img.text(10, y + 4, &label, 1, [0, 0, 0]);
        for k in 0..3 {
            let yy = (y + 1 + 5 * k) as i64;
            img.rect(x0 as i64, yy, xp(l.3[k]), yy + 4, palette(k));
        }
    }
    match img.save(path) {
        Ok(()) => println!("\npicture: {}", path.display()),
        Err(e) => println!("\npicture not written ({e})"),
    }
}

fn keyed(m: &Menu, br: &[Haul], kinds_of: &[Option<usize>], ks: &[kinds::ProcessKind]) {
    println!("\n== Keyed rows whose haul from physics exceeds their written labour (both a unit of the main good) ==");
    let mut n_keyed = 0;
    let mut over: Vec<(f64, String, String, f64)> = Vec::new();
    for (ri, r) in m.rows.iter().enumerate() {
        let Some(k) = kinds_of[ri] else { continue };
        if ks[k].flag != Flag::Keyed {
            continue;
        }
        n_keyed += 1;
        let q = r.out_of(r.main);
        if !(q > 0.0) {
            continue;
        }
        let lab = r.labour / q;
        let h = br[ri].hours();
        if h > lab {
            over.push((h / lab.max(1e-300), r.name.clone(), ks[k].name.clone(), h * 1000.0));
        }
    }
    over.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
    println!("keyed rows: {n_keyed}; with haul above their written labour: {}", over.len());
    let mut by_kind: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
    for o in &over {
        *by_kind.entry(o.2.clone()).or_default() += 1;
    }
    println!("by kind: {by_kind:?}");
    for o in over.iter().take(15) {
        println!("  {:>8.1} times  {:>9.3} h haul a 1,000 units  [{}] {}", o.0, o.3, o.2, o.1);
    }
}

fn spalling(m: &Menu, d: &Data) {
    println!("\n== Spalling: a man's work at {MAN_MJ_H} MJ an hour against each crush row's Bond's-law work ==");
    println!("(no spalling rate was found in the sitting (handwork.toml), so the sourced side of the check is empty; the face's boring and blasting rate is printed beside)");
    let hw = hauling::handwork();
    let mut v: Vec<(f64, String, f64)> = Vec::new();
    for r in m.rows.iter().filter(|r| r.class == "crush") {
        let work: f64 = r.ins.iter().filter(|x| matches!(m.goods[x.0].kind, Kind::Work)).map(|x| x.1).sum();
        let q = r.out_of(r.main);
        let mj_t = work / q * 1000.0;
        let face = match m.goods[r.ins[0].0].kind {
            Kind::Ore(i) => match hauling::face(d, i) {
                Face::Blasted(mohs) => hw.break_h_t(mohs),
                Face::Hewn => hw.rates.hew_coal_h_t,
                Face::Dug => 0.0,
            },
            _ => 0.0,
        };
        v.push((mj_t, r.name.clone(), face));
    }
    v.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    let pick = [0, v.len() / 4, v.len() / 2, 3 * v.len() / 4, v.len().saturating_sub(1)];
    println!("{:>10} {:>14} {:>14}  {}", "MJ/t", "man-hours/t", "face h/t", "row");
    for &i in pick.iter() {
        if let Some(x) = v.get(i) {
            println!("{:>10.2} {:>14.1} {:>14.2}  {}", x.0, x.0 / MAN_MJ_H, x.2, x.1);
        }
    }
}

fn stripping(d: &Data, hw: &hauling::Handwork) {
    println!("\n== Stripping: handwork.toml's (by method) beside sites_solve.rs's stated rule (1 + depth / 50 t a t, pits to 300 m) ==");
    let mut seen: Vec<(String, f64)> = Vec::new();
    for o in &d.ores {
        let dt = &d.deposits[o.deposit];
        if !matches!(dt.method.as_str(), "open_pit" | "quarry") || seen.iter().any(|s| s.0 == dt.method && s.1 == o.depth_m) {
            continue;
        }
        seen.push((dt.method.clone(), o.depth_m));
    }
    seen.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.partial_cmp(&b.1).unwrap()));
    for (mm, depth) in seen {
        let ss = if depth <= 300.0 { format!("{:.2}", 1.0 + depth / 50.0) } else { "a shaft".to_string() };
        println!("  {mm:<9} {depth:>6.0} m: here {:.2} t a t; sites_solve.rs {ss}", hw.strip(&mm));
    }
}

fn templates_lift(m: &Menu, d: &Data, pr: &Principles, br: &[Haul]) {
    println!("\n== The templates' lift (lift_mj): material lifted into place, MJ and a man's hours at {MAN_MJ_H} MJ/h, beside haul hours (one unit of the product) ==");
    let lift = hauling::lift_mj(m, d, pr);
    let mut by_t: std::collections::BTreeMap<&str, Vec<usize>> = std::collections::BTreeMap::new();
    for (ri, info) in &pr.info {
        by_t.entry(info.template).or_default().push(*ri);
    }
    println!("{:<12} {:>6} {:>14} {:>16} {:>14} {:>14}  {}", "template", "rows", "rows w/ lift", "median MJ", "median man-h", "median haul h", "buys its lift?");
    for (t, rows) in by_t {
        let mut l: Vec<f64> = rows.iter().map(|&r| lift[r]).filter(|x| *x > 0.0).collect();
        l.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let mut hh: Vec<f64> = rows.iter().map(|&r| br[r].hours()).collect();
        hh.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let med = |v: &Vec<f64>| if v.is_empty() { 0.0 } else { v[v.len() / 2] };
        let buys = if hauling::BUY_THEIR_LIFT.contains(&t) { "yes" } else if l.is_empty() { "no height known" } else { "no: a fault for templates.rs" };
        println!("{:<12} {:>6} {:>14} {:>16.4} {:>14.4} {:>14.4}  {}", t, rows.len(), l.len(), med(&l), med(&l) / MAN_MJ_H, med(&hh), buys);
    }
}

fn beside_templates(hw: &hauling::Handwork) {
    let r = &hw.rates;
    println!("\n== Rock and earth by hand, here beside templates.rs and the core ==");
    // earth: a cubic metre at Rankine's 3,000 lb a cubic yard (gravel to clay): 1.78 t
    let t_m3 = 3000.0 * 0.45359237 / 1000.0 / 0.764555;
    let earth_500 = t_m3 * (r.fill_h_t + r.wheel_h_tkm * 0.5);
    println!("earth dug and filled, a m3 ({t_m3:.2} t): {:.2} h; wheeled 500 m by barrow besides: {:.1} h a m3 in all", t_m3 * r.fill_h_t, earth_500);
    println!("  templates.rs: earth moved by hand, 1 h a m3 carried 500 m; the core (docs/rules/courses.md): 5 m3 a man-day, about 2 h a m3 dug and loaded (10-h day)");
    let granite_m3 = 2.7 * r.rock_hard_h_t;
    println!("rock bored and blasted by hand, granite (2.7 t a m3): {:.2} h a m3 (boring only; loading {:.2} h more)", granite_m3, 2.7 * r.fill_h_t);
    println!("  templates.rs: hand drilling 4.5 h a m3 (with the blast and mucking out), fire-setting 15 h a m3; Gauthey's quarrying by wedges here: {:.2} h a m3 of limestone", r.quarry_stone_h_t * 2.105 / 0.764555);
}
