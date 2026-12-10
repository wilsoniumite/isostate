//! Stage 2, principles: materials and templates on stage 1's menu, read in eight ways.
//!
//! cargo run --profile work -p isostate-matter --example principles -- WHAT [--out DIR] [--set name=value ...] [--world FILE]
//!
//! WHAT is one of:
//!   menu          the menu's size, its times, its failures and its atoms
//!   steps         each template's material at each step, 1750 to 2000 (and a picture)
//!   viaduct       the ways' test: walls by pier material and step, the 1,204 m brick viaduct, a valley's crossing
//!   gravity       g from a quarter of Earth's to three times: walls, spans, storeys, needs, haulage (and a picture)
//!   storeys       storeys against land's rent, by material and gravity (and a picture)
//!   substitution  ten elements made ten times scarcer: what each template turns to (and a picture)
//!   mithril       mithril scarce and plentiful against our world (and a picture)
//!   checks        template numbers against real ones
//!   all           every one of them
//!
//! Pictures go to --out (default: the system's temporary folder).

use isostate_matter::capability::Capability;
use isostate_matter::menu::Menu;
use isostate_matter::picture::{palette, Image};
use isostate_matter::principles::{self, Principles, Settings};
use isostate_matter::solve::Prices;
use isostate_matter::templates::{self, Structure, Way, H_GRID};
use isostate_matter::{needs, Data, World};
use std::path::PathBuf;

struct Run {
    world: World,
    s: Settings,
    out: PathBuf,
}

/// A solved world: its menu, its principles and prices at each of the six steps.
struct Solved {
    d: Data,
    m: Menu,
    pr: Principles,
    steps: Vec<Capability>,
    ps: Vec<Prices>,
    rent: Vec<f64>,
}

fn solve_world(w: &World, s: &Settings) -> Solved {
    let d = Data::load(w.clone());
    let (m, pr) = principles::build(&d, s);
    let steps = principles::steps();
    let ps: Vec<Prices> = steps.iter().map(|c| principles::prices(&m, s, c)).collect();
    let rent = principles::rents(&m, s);
    Solved { d, m, pr, steps, ps, rent }
}

impl Solved {
    fn price(&self, si: usize, key: &str) -> f64 {
        self.m.good(key).map(|g| self.ps[si].p[g]).unwrap_or(f64::INFINITY)
    }
    fn mat_of(&self, si: usize, key: &str) -> String {
        self.m.good(key).and_then(|g| principles::material_of(&self.m, &self.pr, &self.ps[si], g)).map(|i| self.pr.mats[i].key.clone()).unwrap_or("-".into())
    }
    fn mat(&self, key: &str) -> Option<usize> {
        self.pr.mat_index.get(key).copied()
    }
    /// The rows of a product made of a material.
    fn rows_of(&self, key: &str, mat: usize) -> Vec<usize> {
        let Some(g) = self.m.good(key) else { return vec![] };
        let mut v: Vec<usize> = self.pr.info.iter().filter(|(_, i)| i.product == g && i.mat == Some(mat)).map(|(r, _)| *r).collect();
        v.sort();
        v
    }
    /// A product's price if made of one material, its other inputs at the step's prices.
    fn price_as(&self, si: usize, key: &str, mat: usize) -> f64 {
        let p = &self.ps[si].p;
        let allowed = self.m.allowed(&self.steps[si]);
        self.rows_of(key, mat).into_iter().filter(|&r| allowed[r]).map(|r| principles::unit_cost(&self.m, &self.m.rows[r], p, &self.rent)).fold(f64::INFINITY, f64::min)
    }
    /// The self-input share of a product's row of a material (the first such row).
    fn self_share(&self, key: &str, mat: usize) -> Option<f64> {
        self.rows_of(key, mat).first().map(|&r| principles::self_share(&self.m.rows[r]))
    }
    /// A structure's price with its member made of one material: each row of the structure, its member
    /// good priced as that material, the rest at the step's prices.
    fn structure_as(&self, si: usize, key: &str, mat: usize) -> f64 {
        let Some(g) = self.m.good(key) else { return f64::INFINITY };
        let p = &self.ps[si].p;
        let allowed = self.m.allowed(&self.steps[si]);
        let mut best = f64::INFINITY;
        for (&ri, info) in &self.pr.info {
            if info.product != g || !allowed[ri] || (info.mat.is_some() && info.mat != Some(mat)) {
                continue;
            }
            let r = &self.m.rows[ri];
            let mut c = r.hours();
            for &(gi, q) in &r.ins {
                let v = if Some(gi) == info.member {
                    let mk = &self.m.goods[gi];
                    let _ = mk;
                    let k = self.pr.products.iter().find(|x| x.good == gi).map(|x| x.key.clone()).unwrap_or_default();
                    self.price_as(si, &k, mat)
                } else {
                    p[gi]
                };
                c += q * v;
            }
            for &(s, q) in &r.sites {
                c += q * self.rent.get(s).copied().unwrap_or(0.0);
            }
            best = best.min(c / r.out_of(g));
        }
        best
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (world, s, rest) = Settings::from_args(&args);
    let mut out = std::env::temp_dir();
    let mut what = Vec::new();
    let mut i = 0;
    while i < rest.len() {
        if rest[i] == "--out" && i + 1 < rest.len() {
            out = PathBuf::from(&rest[i + 1]);
            i += 2;
        } else {
            what.push(rest[i].clone());
            i += 1;
        }
    }
    std::fs::create_dir_all(&out).ok();
    let run = Run { world, s, out };
    let all = what.iter().any(|w| w == "all");
    let has = |k: &str| all || what.iter().any(|w| w == k);
    if what.is_empty() {
        println!("say what: menu, steps, viaduct, gravity, storeys, substitution, mithril, checks or all");
        return;
    }
    let base = solve_world(&run.world, &run.s);
    if has("menu") {
        menu(&run, &base);
    }
    if has("steps") {
        steps(&run, &base);
    }
    if has("viaduct") {
        viaduct(&run, &base);
    }
    if has("gravity") {
        gravity(&run);
    }
    if has("storeys") {
        storeys(&run);
    }
    if has("substitution") {
        substitution(&run, &base);
    }
    if has("mithril") {
        mithril(&run, &base);
    }
    if has("checks") {
        checks(&base);
    }
}

// ------------------------------------------------------------------------------------------ menu

fn menu(run: &Run, b: &Solved) {
    let t = std::time::Instant::now();
    let (m, pr) = principles::build(&b.d, &run.s);
    let tb = t.elapsed().as_secs_f64();
    let t = std::time::Instant::now();
    let ps: Vec<Prices> = b.steps.iter().map(|c| principles::prices(&m, &run.s, c)).collect();
    let tp = t.elapsed().as_secs_f64();
    println!("== the menu\nworld: {}", b.d.world.describe());
    let stage1 = isostate_matter::generate::bottom_up(&b.d).0;
    println!("stage 1's menu: {} goods, {} rows; with this stage's: {} goods, {} rows ({} materials, {} products, {} rows of templates)",
        stage1.goods.len(), stage1.rows.len(), m.goods.len(), m.rows.len(), pr.mats.len(), pr.products.len(), pr.info.len());
    println!("built in {tb:.2} s; the recursion at six steps in {tp:.2} s ({:.3} s a step)", tp / 6.0);
    for (i, p) in ps.iter().enumerate() {
        println!("  step {}: {} sweeps, converged {}", b.steps[i].name, p.sweeps, p.converged);
    }
    println!("rows that failed to be written: {}", pr.failed.len());
    for f in pr.failed.iter().take(20) {
        println!("  {f}");
    }
    let mut worst = 0.0f64;
    let mut wn = String::new();
    for r in &m.rows {
        let x = m.imbalance(r, b.d.el.n()).iter().fold(0.0f64, |a, v| a.max(v.abs()));
        if x > worst {
            worst = x;
            wn = r.name.clone();
        }
    }
    println!("atoms: the worst row is out by {worst:.1e} mol ({wn})");
    let mut by: std::collections::BTreeMap<&str, (usize, usize)> = Default::default();
    let mut chosen = vec![false; m.rows.len()];
    for p in &ps {
        for r in p.best.iter().flatten() {
            chosen[*r] = true;
        }
    }
    for (ri, info) in &pr.info {
        let e = by.entry(info.template).or_default();
        e.0 += 1;
        if chosen[*ri] {
            e.1 += 1;
        }
    }
    println!("templates: rows written, and chosen for their product at some step");
    for (t, (n, k)) in &by {
        println!("  {t:<12} {n:>6} {k:>6}");
    }
}

// ------------------------------------------------------------------------------------------ steps

/// The products the matrix shows, with a name each.
const MATRIX: [(&str, &str); 30] = [
    ("prod:column:10", "a column 10 m"),
    ("prod:pier:100", "a pier 100 m"),
    ("prod:beam:6:12", "a floor beam 6 m"),
    ("prod:beam:30:12", "a girder 30 m"),
    ("prod:arch:30:0.25", "an arch 30 m"),
    ("prod:tie:100", "a tie 100 m"),
    ("prod:cable:1000", "a cable 1,000 m"),
    ("prod:viaduct:30", "viaduct 30 m"),
    ("prod:viaduct:100", "viaduct 100 m"),
    ("prod:envelope", "outer wall"),
    ("prod:building:3", "3 storeys"),
    ("prod:building:20", "20 storeys"),
    ("prod:warmth", "warmth"),
    ("prod:tunnel:clay:60:5", "tunnel lining"),
    ("prod:lock:8", "lock walls"),
    ("prod:line:house", "house wiring"),
    ("prod:line:grid", "a grid line"),
    ("prod:boiler:1", "boiler 1 MPa"),
    ("prod:pipe:water_main", "water main"),
    ("prod:edge:wood", "an axe's edge"),
    ("prod:implement", "an implement"),
    ("prod:machining:medium", "a lathe's tool"),
    ("prod:work:steam", "a steam engine"),
    ("prod:electricity:dynamo", "a dynamo's field"),
    ("prod:track:18", "rails"),
    ("prod:ship:80:sail", "a ship's hull"),
    ("prod:carriage:air", "an aeroplane"),
    ("prod:clothing", "clothing"),
    ("prod:tableware", "the table"),
    ("prod:wares", "wares"),
];

fn family_colour(f: &str) -> [u8; 3] {
    match f {
        "metal" => [120, 140, 170],
        "masonry" => [196, 110, 80],
        "concrete" => [170, 170, 160],
        "wood" => [150, 110, 60],
        "fibre" => [210, 190, 120],
        "plastic" => [120, 190, 200],
        "rubber" => [80, 80, 80],
        "glass" | "ceramic" => [180, 210, 230],
        "magnet" => [160, 80, 160],
        _ => [220, 220, 220],
    }
}

fn steps(run: &Run, b: &Solved) {
    println!("\n== each template's material at each step (hours a unit; the material of its chosen row, down its members)");
    print!("{:<22}", "");
    for st in &b.steps {
        print!(" {:>24}", st.name);
    }
    println!();
    let cw = 150usize;
    let rh = 22usize;
    let x0 = 190usize;
    let mut img = Image::new(x0 + cw * 6 + 10, 60 + rh * MATRIX.len() + 10, [255, 255, 255]);
    img.text(10, 10, "Each template's material at each step (the solver's choice at that step's prices)", 2, [0, 0, 0]);
    for (j, st) in b.steps.iter().enumerate() {
        img.text(x0 + j * cw + 50, 38, &st.name, 2, [0, 0, 0]);
    }
    for (i, (k, name)) in MATRIX.iter().enumerate() {
        print!("{name:<22}");
        img.text(10, 60 + i * rh + 6, name, 1, [0, 0, 0]);
        for j in 0..b.steps.len() {
            let p = b.price(j, k);
            let mk = b.mat_of(j, k);
            print!(" {:>14} {:>9.3e}", mk, p);
            let y = (60 + i * rh) as i64;
            let x = (x0 + j * cw) as i64;
            let col = if !p.is_finite() { [245, 245, 245] } else { b.mat(&mk).map(|mi| family_colour(&b.pr.mats[mi].family)).unwrap_or([230, 230, 200]) };
            img.rect(x, y, x + cw as i64 - 2, y + rh as i64 - 2, col);
            let label = if !p.is_finite() { "none".to_string() } else if mk == "-" { "(no material)".into() } else { mk.clone() };
            img.text(x as usize + 4, y as usize + 6, &label, 1, [0, 0, 0]);
        }
        println!();
    }
    let path = run.out.join("matter-2-steps.png");
    img.save(&path).ok();
    println!("picture: {}", path.display());
}

// ------------------------------------------------------------------------------------------ the ways

const PIERS: [&str; 10] = ["ashlar", "brickwork_lime", "brickwork_cement", "softwood", "cast_iron", "wrought_iron", "steel_025", "concrete", "reinforced_concrete", "mithril"];

fn viaduct(run: &Run, b: &Solved) {
    println!("\n== the viaduct test (Earth's gravity unless set): piers by material");
    println!("wall: the height at which a prismatic pier's own weight crushes its foot (the solver's: rows above it have no price);");
    println!("half: where it spends half its strength on itself; cost: hours a km of viaduct on piers of each height");
    for (si, st) in b.steps.iter().enumerate() {
        println!("step {}", st.name);
        println!("  {:<38} {:>8} {:>8} {:>10} {:>10} {:>10} {:>10} {:>10} {:>10}", "pier", "wall m", "half m", "20 m", "50 m", "100 m", "300 m", "1000 m", "1204 m");
        let allowed = b.m.allowed(st);
        for k in PIERS {
            let Some(mi) = b.mat(k) else { continue };
            let rows = b.rows_of("prod:column:100", mi);
            let Some(&r) = rows.first() else { continue };
            if !allowed[r] || !b.ps[si].p[b.pr.mats[mi].good].is_finite() {
                println!("  {:<38} not yet", b.pr.mats[mi].name);
                continue;
            }
            let a = principles::self_share(&b.m.rows[r]);
            let wall = 100.0 / a;
            // the solver's wall: the first grid height whose column has no price
            let solver_wall = H_GRID.iter().copied().find(|&h| !b.price_as(si, &format!("prod:column:{}", fmt(h)), mi).is_finite()).unwrap_or(f64::INFINITY);
            let costs: Vec<String> = [20.0, 50.0, 100.0, 300.0, 1000.0, 1204.0].iter().map(|&h| {
                format!("{:>10.3e}", 1000.0 * b.structure_as(si, &format!("prod:viaduct:{}", fmt(h)), mi))
            }).collect();
            println!("  {:<38} {:>8.0} {:>8.0} {}   (solver: none at {} m)", b.pr.mats[mi].name, wall, wall / 2.0, costs.join(" "), fmt(solver_wall));
        }
    }
    // the verdict
    let si = 1;
    if let Some(mi) = b.mat("brickwork_lime") {
        let a = b.self_share("prod:column:100", mi).unwrap_or(f64::NAN);
        let wall = 100.0 / a;
        let tap = b.structure_as(si, "prod:viaduct:1204", mi);
        let steel = b.mat("steel_025").map(|s| b.structure_as(5, "prod:viaduct:1204", s)).unwrap_or(f64::NAN);
        let t1204 = 1000.0 * ((1204.0 / wall).exp() - 1.0);
        println!("\nverdict: brickwork in lime stands as a prismatic pier to {wall:.0} m at {:.2} m/s2, so a 1,204 m prismatic brick pier", b.d.world.g);
        println!("  cannot stand; tapered to carry only what is above, it stands, at {t1204:.0} kg of brick for each tonne carried");
        println!("  (e^(1204/{wall:.0}) - 1), and a km of viaduct on such piers costs {:.3e} hours in 1800 against {:.3e} on steel piers in 2000.", 1000.0 * tap, 1000.0 * steel);
    }
    valley(run, b);
}

fn fmt(x: f64) -> String {
    if x == x.round() { format!("{x:.0}") } else { format!("{x}") }
}

/// A valley crossing, a km wide at the top, its sides at 1 in 3: viaduct, embankment, or down and up at
/// the ruling grade (a detour of 2 depth / grade); a ridge of the same height: cutting, tunnel, or over.
/// Each priced by the card, building and fifty years of a million tonnes a year carried over it.
fn valley(run: &Run, b: &Solved) {
    let years_mt = run.s.traffic_mt * run.s.traffic_years;
    println!("\n== a valley's crossing by depth, a railway: thousand hours (building + {:.0} Mt carried), by step", years_mt);
    let g = b.d.world.g;
    let grade = 0.01;
    for si in [0usize, 2, 3, 5] {
        let st = &b.steps[si];
        let p = &b.ps[si].p;
        println!("step {}", st.name);
        println!("  {:>7} {:>12} {:>12} {:>12} | {:>12} {:>12} {:>12}  {:<10} {:<10}", "depth m", "viaduct", "embankment", "down & up", "cutting", "tunnel", "over", "valley", "ridge");
        for &dep in &[5.0, 10.0, 20.0, 50.0, 100.0, 200.0] {
            let width = 6.0 * dep + 100.0;
            let seg = |kind: &str| -> Vec<Structure> {
                (0..4).map(|k| {
                    let h = dep * (2 * k + 1) as f64 / 8.0;
                    Structure { kind: kind.into(), span_m: 0.0, height_m: h.max(1.0), length_m: width / 4.0 }
                }).collect()
            };
            let price = |w: &Way| -> f64 {
                let c = templates::card(&b.m, p, g, w, years_mt);
                (c.build_h + c.per_tonne_h * years_mt * 1e6) / 1000.0
            };
            let via = price(&Way { mode: "railway".into(), length_m: width, structures: seg("viaduct"), ..Default::default() });
            let emb = price(&Way { mode: "railway".into(), length_m: width, structures: seg("embankment"), ..Default::default() });
            let det = price(&Way { mode: "railway".into(), length_m: width + 2.0 * dep / grade, climb_m: dep, ..Default::default() });
            let cut = price(&Way { mode: "railway".into(), length_m: width, structures: seg("cutting"), ..Default::default() });
            let tun = price(&Way { mode: "railway".into(), length_m: width, structures: vec![Structure { kind: "tunnel".into(), span_m: 0.0, height_m: dep, length_m: width }], ..Default::default() });
            let over = price(&Way { mode: "railway".into(), length_m: width + 2.0 * dep / grade, climb_m: dep, ..Default::default() });
            let best = |xs: &[(&str, f64)]| xs.iter().fold(("none", f64::INFINITY), |a, x| if x.1 < a.1 { *x } else { a }).0.to_string();
            println!("  {:>7} {:>12.4e} {:>12.4e} {:>12.4e} | {:>12.4e} {:>12.4e} {:>12.4e}  {:<10} {:<10}", dep, via, emb, det, cut, tun, over,
                best(&[("viaduct", via), ("embankment", emb), ("down&up", det)]), best(&[("cutting", cut), ("tunnel", tun), ("over", over)]));
        }
    }
}

// ------------------------------------------------------------------------------------------ gravity

const GS: [f64; 6] = [0.25, 0.5, 1.0, 1.5, 2.0, 3.0];
const WALL_MATS: [&str; 8] = ["ashlar", "brickwork_lime", "softwood", "cast_iron", "wrought_iron", "steel_025", "concrete", "reinforced_concrete"];

fn gravity(run: &Run) {
    println!("\n== gravity: walls, spans, storeys, needs and haulage at 2000 (and 1850) as g changes");
    let mut walls: Vec<Vec<(f64, f64)>> = vec![vec![]; WALL_MATS.len()];
    let mut needs_rows = Vec::new();
    let mut blow: Vec<(String, Vec<(f64, f64)>)> = Vec::new();
    for &gf in GS.iter() {
        let mut w = run.world.clone();
        w.g = 9.81 * gf;
        let b = solve_world(&w, &run.s);
        let si = 5;
        println!("\ng = {:.2} m/s2 ({gf} x Earth's)", w.g);
        println!("  {:<38} {:>9} {:>9} {:>9} {:>9} {:>9}", "material", "wall m", "beam m", "arch m", "tie m", "storeys");
        for (wi, k) in WALL_MATS.iter().enumerate() {
            let Some(mi) = b.mat(k) else { continue };
            let wall = b.self_share("prod:column:100", mi).map(|a| 100.0 / a).unwrap_or(f64::NAN);
            // the solver's walls: the longest span or height on the grid with a price
            let longest = |keys: Vec<(f64, String)>| keys.into_iter().filter(|(_, k)| b.price_as(si, k, mi).is_finite()).map(|x| x.0).fold(0.0, f64::max);
            let beam = longest(templates::L_BEAM.iter().map(|&l| (l, format!("prod:beam:{}:12", fmt(l)))).collect());
            let arch = longest(templates::L_ARCH.iter().map(|&l| (l, format!("prod:arch:{}:0.25", fmt(l)))).collect());
            let tie = longest(templates::L_TIE.iter().map(|&l| (l, format!("prod:tie:{}", fmt(l)))).collect());
            let storeys = (1..=templates::STOREYS_MAX).filter(|n| b.price_as(si, &format!("prod:building:{n}"), mi).is_finite()).max().unwrap_or(0);
            println!("  {:<38} {:>9.0} {:>9} {:>9} {:>9} {:>9}", b.pr.mats[mi].name, wall, fmt(beam), fmt(arch), if tie > 0.0 { fmt(tie) } else { "-".into() }, storeys);
            walls[wi].push((gf, wall));
        }
        // the cheapest building at the default rent
        let best_n = |si: usize| (1..=templates::STOREYS_MAX).map(|n| (n, b.price(si, &format!("prod:building:{n}")))).fold((0, f64::INFINITY), |a, x| if x.1 < a.1 { x } else { a });
        let (n18, p18) = best_n(2);
        let (n20, p20) = best_n(5);
        println!("  cheapest building at {} h/m2 of town land: {n18} storeys ({p18:.1} h/m2) in 1850, {n20} storeys ({p20:.1} h/m2) in 2000", run.s.town_rent_h_m2);
        let span = |si: usize| templates::BRIDGE_SPANS.iter().copied().filter(|&s| ["beam", "arch", "truss", "suspension"].iter().any(|k| b.price(si, &format!("prod:bridge:{}:{k}", fmt(s))).is_finite())).fold(0.0, f64::max);
        println!("  the longest bridge on the grid: {} m in 1850, {} m in 2000", fmt(span(2)), fmt(span(5)));
        for wk in ["wire_steel_120", "wire_wrought_iron", "hemp"] {
            if let Some(mi) = b.mat(wk) {
                if let Some(a) = b.self_share("prod:cable:1000", mi) {
                    println!("  a suspension cable of {} carries nothing but itself at a span of {:.0} m (the solver's wall)", b.pr.mats[mi].name, 1000.0 / a);
                }
            }
        }
        // needs
        if [0.5, 1.0, 2.0].contains(&gf) {
            for k in ["brickwork_lime", "concrete", "steel_025"] {
                if let Some(mi) = b.mat(k) {
                    let pts: Vec<(f64, f64)> = H_GRID.iter().map(|&h| (h, b.price_as(5, &format!("prod:column:{}", fmt(h)), mi))).filter(|x| x.1.is_finite()).collect();
                    blow.push((format!("{k}, g x {gf}"), pts));
                }
            }
        }
        let h18 = needs::hours(&b.m, &b.ps[2].p, "1850");
        let h20 = needs::hours(&b.m, &b.ps[5].p, "2000");
        let line = |h: &[(&str, f64)]| h.iter().map(|(n, v)| format!("{n} {v:.0}")).collect::<Vec<_>>().join(", ");
        println!("  needs, hours a head a year, 1850's basket: {}", line(&h18));
        println!("  needs, hours a head a year, 2000's basket: {}", line(&h20));
        needs_rows.push((gf, h18.iter().map(|x| x.1).sum::<f64>(), h20.iter().map(|x| x.1).sum::<f64>()));
        // haulage
        haulage(&b, w.g);
    }
    println!("\nneeds' full-chain hours a head a year by g: (g, 1850's basket at 1850, 2000's at 2000)");
    for (g, a, c) in &needs_rows {
        println!("  {g:>5} {a:>10.0} {c:>10.0}");
    }
    let path = run.out.join("matter-2-gravity-prices.png");
    chart(&path, "A column's price a tonne carried against its height, 2000: it rises without bound at the wall", "height, m", "hours a tonne carried", &blow, true, true);
    println!("picture: {}", path.display());
    // the picture: walls against g
    let series: Vec<(String, Vec<(f64, f64)>)> = WALL_MATS.iter().zip(walls).map(|(k, v)| (k.to_string(), v)).collect();
    let path = run.out.join("matter-2-gravity-walls.png");
    chart(&path, "The wall: how tall a prismatic pier stands before its own weight crushes it", "gravity, times Earth's", "wall, m", &series, true, true);
    println!("picture: {}", path.display());
}

/// The steepest grade a locomotive climbs (its grip mu m_loco g against (m_loco + m_train) g (grade +
/// c_rr)): g cancels; the power to climb a grade at a speed goes as g; a horse pulls with its weight's
/// share and its own muscles' power, so it climbs less steep as g grows but its grip grows with it.
fn haulage(b: &Solved, g: f64) {
    let mu = 0.25;
    let loco = 100.0;
    let train = 1000.0;
    let crr = 0.002;
    let steepest = mu * loco / (loco + train) - crr;
    let p_kw = |grade: f64| (loco + train) * 1000.0 * g * (grade + crr) * 15.0 / 1000.0;
    // a horse: 750 W at a walk of 1 m/s, pulling a cart of 1 t on a made road (c_rr 0.03)
    let horse_grade = 750.0 / (1000.0 * g * 1.0) - 0.03;
    println!("  haulage: a locomotive's steepest grade {:.4} (1 in {:.0}) whatever g; power for 1,100 t at 15 m/s on 1 in 100: {:.0} kW, on 1 in 37.7: {:.0} kW; {}",
        steepest, 1.0 / steepest, p_kw(0.01), p_kw(1.0 / 37.7),
        if horse_grade > 0.0 { format!("a horse walking a 1 t cart climbs at most 1 in {:.0}", 1.0 / horse_grade) } else { "a horse cannot walk a 1 t cart on a made road at all".into() });
    let _ = b;
}

// ------------------------------------------------------------------------------------------ storeys

const RENTS: [f64; 10] = [1.0, 3.0, 10.0, 30.0, 100.0, 300.0, 1000.0, 3000.0, 10000.0, 30000.0];
const STOREY_MATS: [&str; 6] = ["softwood", "brickwork_lime", "cast_iron", "steel_025", "reinforced_concrete", "mithril"];

fn storeys(run: &Run) {
    println!("\n== storeys against the town's rent (hours a m2 of land), by the building's material, at 2000 and 1850");
    let mut panels = Vec::new();
    for &gf in &[0.5, 1.0, 2.0] {
        let mut w = run.world.clone();
        w.g = 9.81 * gf;
        let d = Data::load(w.clone());
        let (m, pr) = principles::build(&d, &run.s);
        let steps = principles::steps();
        let mut series: Vec<(String, Vec<(f64, f64)>)> = Vec::new();
        for (si, sk) in [(5usize, "2000"), (2, "1850")] {
            println!("g = {gf} x Earth's, {sk}");
            for k in STOREY_MATS {
                let Some(&mi) = pr.mat_index.get(k) else { continue };
                let mut pts = Vec::new();
                let mut line = format!("  {:<22}", k);
                for &rent in RENTS.iter() {
                    let mut s = run.s.clone();
                    s.town_rent_h_m2 = rent;
                    let b = Solved { d: Data::load(w.clone()), m: m.clone(), pr: pr.clone(), steps: steps.clone(), ps: vec![], rent: principles::rents(&m, &s) };
                    let p = principles::prices(&m, &s, &steps[si]);
                    let b = Solved { ps: vec![p.clone(), p.clone(), p.clone(), p.clone(), p.clone(), p], ..b };
                    let best = (1..=templates::STOREYS_MAX).map(|n| (n, b.price_as(si, &format!("prod:building:{n}"), mi))).fold((0usize, f64::INFINITY), |a, x| if x.1 < a.1 { x } else { a });
                    line += &format!(" {:>4}", if best.1.is_finite() { best.0.to_string() } else { "-".into() });
                    if best.1.is_finite() {
                        pts.push((rent, best.0 as f64));
                    }
                }
                println!("{line}");
                if si == 5 || k == "brickwork_lime" {
                    series.push((format!("{k} {sk}"), pts));
                }
            }
        }
        panels.push((gf, series));
    }
    println!("  (rents across: {:?})", RENTS);
    for (gf, series) in panels {
        let path = run.out.join(format!("matter-2-storeys-g{gf}.png"));
        chart(&path, &format!("Storeys chosen against land's rent, g = {gf} x Earth's"), "rent of town land, hours a m2", "storeys", &series, true, true);
        println!("picture: {}", path.display());
    }
}

// ------------------------------------------------------------------------------------------ substitution

const SCARCE: [(&str, &str); 10] = [("Cu", "copper"), ("Sn", "tin"), ("Fe", "iron"), ("C", "coal"), ("S", "sulfur"), ("P", "phosphorus"), ("N", "nitrogen sources"), ("Al", "aluminium ore"), ("W", "tungsten"), ("Li", "lithium")];

/// The CES elasticity sigma at which a unit cost rises by y when an input of base cost share s rises in
/// price by x: y = (s x^(1 - sigma) + 1 - s)^(1 / (1 - sigma)) (x^s at sigma = 1), which falls as sigma
/// grows; found by bisection between 0 (fixed proportions) and 20.
fn elasticity(s: f64, x: f64, y: f64) -> f64 {
    if !(s > 0.01) || !(x > 1.01) || !y.is_finite() || !x.is_finite() {
        return f64::NAN;
    }
    let pred = |sg: f64| {
        let e = 1.0 - sg;
        if e.abs() < 1e-6 { x.powf(s) } else { (s * x.powf(e) + 1.0 - s).powf(1.0 / e) }
    };
    if y >= pred(0.0) {
        return 0.0;
    }
    if y <= pred(20.0) {
        return 20.0;
    }
    let (mut lo, mut hi) = (0.0f64, 20.0f64);
    for _ in 0..80 {
        let mid = 0.5 * (lo + hi);
        if pred(mid) > y { lo = mid } else { hi = mid }
    }
    0.5 * (lo + hi)
}

/// Each template's products whose chosen material (at 2000) holds the element, made ten times scarcer.
fn substitution(run: &Run, b: &Solved) {
    println!("\n== substitution: each element ten times scarcer in every deposit (2000's step)");
    println!("for each template product whose material holds the element: the material before and after, the material's price ratio x,");
    println!("the product's y, and the elasticity of substitution sigma (0: no substitution; 1: Cobb-Douglas; above: substitutes)");
    let mut pic: Vec<(String, Vec<(f64, f64)>)> = Vec::new();
    for (sym, what) in SCARCE {
        let Some(&e) = b.d.el.by_sym.get(sym) else { continue };
        let mut d = Data::load(run.world.clone());
        for dep in d.deposits.iter_mut() {
            for (_, share) in dep.minerals.iter_mut() {
                let _ = share;
            }
        }
        scarcer(&mut d, sym, 10.0);
        let (m2, pr2) = principles::build(&d, &run.s);
        let mut sigmas = Vec::new();
        for si in [2usize, 5] {
        let p2 = principles::prices(&m2, &run.s, &b.steps[si]);
        let eg = b.m.elements().iter().find(|x| x.0 == e).map(|x| x.1);
        let ep1 = eg.map(|g| b.ps[si].p[g]).unwrap_or(f64::NAN);
        let ep2 = eg.and_then(|g| m2.good(&format!("el:{sym}")).map(|g2| { let _ = g; p2.p[g2] })).unwrap_or(f64::NAN);
        println!("\n{what} ({sym}) at {}: the element's price {:.3e} -> {:.3e} h/kg (x {:.2})", b.steps[si].name, ep1, ep2, ep2 / ep1);
        let era = b.steps[si].name.clone();
        let h1 = needs::hours(&b.m, &b.ps[si].p, &era);
        let h2 = needs::hours(&m2, &p2.p, &era);
        let ch: Vec<String> = h1.iter().zip(&h2).filter(|(x, y)| (y.1 / x.1 - 1.0).abs() > 0.005).map(|(x, y)| format!("{} {:+.1}%", x.0, 100.0 * (y.1 / x.1 - 1.0))).collect();
        println!("  the needs' hours a head ({era}'s basket): {}", if ch.is_empty() { "no change above half a per cent".to_string() } else { ch.join(", ") });
        let mut n = 0;
        for prd in &b.pr.products {
            let Some(mi) = principles::material_of(&b.m, &b.pr, &b.ps[si], prd.good) else { continue };
            let mat = &b.pr.mats[mi];
            let atoms = &b.m.goods[mat.good].atoms;
            let tot: f64 = atoms.iter().enumerate().map(|(k, a)| a * b.d.el.list[k].mass).sum();
            if tot <= 0.0 || atoms[e] * b.d.el.list[e].mass / tot < 0.05 {
                continue;
            }
            let Some(g2) = m2.good(&prd.key) else { continue };
            let y = p2.p[g2] / b.ps[si].p[prd.good];
            let mg2 = pr2.mat_index.get(&mat.key).map(|&i| pr2.mats[i].good);
            let x = mg2.map(|g| p2.p[g] / b.ps[si].p[mat.good]).unwrap_or(f64::NAN);
            // the material's cost share in the product's chosen row (direct, or through its member)
            let sh = share_of(b, si, prd.good, mat.good);
            let after = principles::material_of(&m2, &pr2, &p2, g2).map(|i| pr2.mats[i].key.clone()).unwrap_or("-".into());
            let sg = elasticity(sh, x, y);
            if sg.is_finite() {
                sigmas.push(sg);
            }
            if n < 14 {
                println!("  {:<34} {:<18} -> {:<18} x {:>6.2} y {:>6.3} share {:>5.2} sigma {:>5.2}", prd.key, mat.key, after, x, y, sh, sg);
            }
            n += 1;
        }
        println!("  {n} products hold it at {}", b.steps[si].name);
        }
        sigmas.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let med = if sigmas.is_empty() { f64::NAN } else { sigmas[sigmas.len() / 2] };
        println!("  median sigma {med:.2} over {} products at 1850 and 2000", sigmas.len());
        pic.push((format!("{sym}"), sigmas.iter().enumerate().map(|(i, s)| ((i + 1) as f64 / sigmas.len().max(1) as f64, *s)).collect()));
    }
    let path = run.out.join("matter-2-substitution.png");
    chart(&path, "Elasticity of substitution by product, each element ten times scarcer (sorted)", "share of the element's products", "sigma", &pic, false, false);
    println!("picture: {}", path.display());
}

/// A material's cost share in a good's chosen row, through members.
fn share_of(b: &Solved, si: usize, good: usize, matg: usize) -> f64 {
    let p = &b.ps[si].p;
    let mut g = good;
    let mut mult = 1.0;
    for _ in 0..6 {
        let Some(r) = b.ps[si].best[g] else { return 0.0 };
        let row = &b.m.rows[r];
        let q = row.out_of(g) - row.in_of(g);
        if let Some(&(_, x)) = row.ins.iter().find(|x| x.0 == matg) {
            return (mult * x * p[matg] / q / p[good]).min(1.0);
        }
        let Some(info) = b.pr.info.get(&r) else { return 0.0 };
        let Some(mem) = info.member else { return 0.0 };
        mult *= row.in_of(mem) / q;
        g = mem;
    }
    0.0
}

/// Make an element scarcer by a factor: every deposit worked for it (its `element`) holds a tenth of
/// the minerals that carry it, its gangue and the other deposits unchanged (coal's deposits for carbon,
/// the nitrate beds for nitrogen; the air's nitrogen, the nitre bed and the clover are left alone).
fn scarcer(d: &mut Data, sym: &str, f: f64) {
    let Some(&e) = d.el.by_sym.get(sym) else { return };
    for dep in d.deposits.iter_mut() {
        if dep.element != sym {
            continue;
        }
        for (mname, share) in dep.minerals.iter_mut() {
            let holds = d.mins.list.iter().find(|m| &m.name == mname).map(|m| m.atoms.get(e).copied().unwrap_or(0.0) > 0.0).unwrap_or(false);
            if holds {
                *share /= f;
            }
        }
    }
    d.ores = isostate_matter::deposits::ores(&d.deposits, &d.mins, &d.el, &d.world);
}

// ------------------------------------------------------------------------------------------ mithril

fn mithril(run: &Run, b: &Solved) {
    println!("\n== mithril: scarce (copper's abundance and grades) and plentiful (iron's) against our world");
    let worlds = [("ours", None), ("scarce", Some("crates/isostate-matter/data/worlds/mithril-scarce.toml")), ("plentiful", Some("crates/isostate-matter/data/worlds/mithril-plentiful.toml"))];
    let keys = ["prod:column:100", "prod:pier:1000", "prod:viaduct:300", "prod:viaduct:1204", "prod:beam:100:12", "prod:cable:2000", "prod:bridge:2000:suspension", "prod:building:20", "prod:tower:1000",
        "prod:boiler:10", "prod:line:grid", "prod:edge:wood", "prod:ship:300:diesel", "prod:carriage:air", "prod:light_engine:jet"];
    let mut rows: Vec<(String, Vec<(String, f64)>)> = keys.iter().map(|k| (k.to_string(), vec![])).collect();
    for (name, f) in worlds {
        let mut w = run.world.clone();
        if let Some(f) = f {
            w.extras.push(f.into());
        }
        let s = if f.is_none() { None } else { Some(solve_world(&w, &run.s)) };
        let sw = s.as_ref().unwrap_or(b);
        let mp = sw.m.good("el:Mi").map(|g| (sw.ps[3].p[g], sw.ps[5].p[g]));
        println!("\n{name}: mithril {}", mp.map(|(a, c)| format!("{a:.3e} h/kg in 1900, {c:.3e} in 2000")).unwrap_or("does not exist".into()));
        for (i, k) in keys.iter().enumerate() {
            let p = sw.price(5, k);
            let mk = sw.mat_of(5, k);
            println!("  {:<32} {:>10.3e} {}", k, p, mk);
            rows[i].1.push((mk, p));
        }
    }
    // the picture: a bar for each product and world, its length the price against ours, labelled with the material
    let rh = 26usize;
    let mut img = Image::new(1100, 60 + rh * keys.len() + 20, [255, 255, 255]);
    img.text(10, 10, "Mithril's worlds against ours, 2000: price against ours (log), and the material chosen", 2, [0, 0, 0]);
    let x0 = 260i64;
    let scale = 120.0;
    let cx = x0 + 400;
    img.line(cx, 40, cx, (60 + rh * keys.len()) as i64, [0, 0, 0]);
    for (i, (k, v)) in rows.iter().enumerate() {
        let y = (60 + i * rh) as i64;
        img.text(10, y as usize + 6, k.trim_start_matches("prod:"), 1, [0, 0, 0]);
        let base = v[0].1;
        for (j, (mk, p)) in v.iter().enumerate().skip(1) {
            let r = (p / base).ln() / 10f64.ln();
            let len = if r.is_finite() { (r * scale) as i64 } else { 0 };
            let yy = y + (j as i64 - 1) * 11;
            let col = if j == 1 { [214, 39, 40] } else { [31, 119, 180] };
            if len < 0 { img.rect(cx + len, yy, cx, yy + 9, col) } else { img.rect(cx, yy, cx + len.max(1), yy + 9, col) }
            img.text((cx + 250) as usize, yy as usize, &format!("{} {}", if j == 1 { "scarce" } else { "plentiful" }, mk), 1, col);
        }
    }
    img.text(cx as usize - 140, 44, "cheaper   |   dearer (a tenfold each 120 px)", 1, [0, 0, 0]);
    let path = run.out.join("matter-2-mithril.png");
    img.save(&path).ok();
    println!("picture: {}", path.display());
}

// ------------------------------------------------------------------------------------------ checks

fn checks(b: &Solved) {
    println!("\n== template numbers against real ones (a miss is outside a factor of three)");
    let mut res: Vec<(String, f64, f64, String)> = Vec::new();
    let g = b.d.world.g;
    let mat = |k: &str| b.pr.mats[b.mat(k).unwrap()].clone();
    // 1. a suspension cable: the Golden Gate's (1,280 m, sag 1/9, two cables of 1.04 m2 of wire in all: 8.2 t a metre),
    //    its deck, hangers and traffic 29 t a metre (the design's pull of about 280 MN a cable, less the cables)
    {
        let w = mat("wire_steel_080");
        let t = 1.35 * 1000.0 * g * 1280.0 * (9.0 / 10.0);
        let kg = 1.026 * w.rho * t / w.st();
        let a = kg / 1000.0;
        res.push(("Golden Gate's cables, t a metre of span".into(), 29.0 * a / (1.0 - a), 8.2, "cable template, deck 29 t/m".into()));
    }
    // 2-3. brick bearing walls: a wall carrying floors of 6 m each side and itself, at the strength of brickwork in lime
    for (n, real, name) in [(5.0, 0.56, "a five-storey brick wall at its foot (London's building acts: 2 1/2 bricks), m"), (16.0, 1.83, "the Monadnock's wall at its foot (16 storeys), m")] {
        let m = mat("brickwork_lime");
        let h = 3.5 * n;
        let load = 0.75 * 1000.0 * g * 6.0 * n;
        let t = load / (m.sc() - m.rho * g * h);
        res.push((name.into(), t, real, "column template by strength alone".into()));
    }
    // 4. aluminium in a km of a 400 kV trunk line (four Zebra conductors a phase: 3 x 4 x 1.62 kg/m = 19.5 t/km)
    if let (Some(gk), Some(al)) = (b.m.good("prod:line:trunk"), b.mat("wire_aluminium")) {
        let r = b.pr.info.iter().find(|(_, i)| i.product == gk && i.mat == Some(al)).map(|(r, _)| *r);
        if let Some(r) = r {
            let q = b.m.rows[r].in_of(b.pr.mats[al].good) / b.m.rows[r].out_of(gk);
            res.push(("aluminium in a km of a 400 kV line (1,000 MW), t".into(), q / 1000.0, 19.5, "line template".into()));
        }
    }
    // 5. copper in a house's wiring (3 kW at 230 V: two 2.5 mm2 cores and an earth, about 0.06 kg a metre)
    if let (Some(gk), Some(cu)) = (b.m.good("prod:line:house"), b.mat("wire_copper")) {
        if let Some((&r, _)) = b.pr.info.iter().find(|(_, i)| i.product == gk && i.mat == Some(cu)) {
            let q = b.m.rows[r].in_of(b.pr.mats[cu].good) / b.m.rows[r].out_of(gk);
            res.push(("copper in a metre of a house's wiring, kg".into(), q / 1000.0, 0.06, "line template".into()));
        }
    }
    // 6-7. boiler shells
    let shell = |k: &str, p: f64, d: f64, eff: f64, tc: f64| { let m = mat(k); p * 1e6 * d / (2.0 * m.st() / 1.6 * m.at_temp(tc) * eff) * 1000.0 };
    res.push(("a locomotive's barrel, wrought iron, 0.83 MPa, 1.2 m, riveted, mm".into(), shell("wrought_iron", 0.83, 1.2, 0.7, 172.0), 12.7, "boiler template".into()));
    res.push(("a Lancashire boiler's shell, mild steel, 1.0 MPa, 2.1 m, riveted, mm".into(), shell("steel_025", 1.0, 2.1, 0.7, 180.0), 20.0, "boiler template".into()));
    // 8. a cast-iron main, 300 mm at 60 m of head and 100 of surge
    {
        let m = mat("cast_iron");
        let t = 1000.0 * g * 160.0 * 0.3 / (2.0 * m.st()) + 0.003;
        res.push(("a cast-iron main 300 mm across, wall, mm".into(), t * 1000.0, 13.0, "pipe template".into()));
    }
    // 9. the Empire State: 57,000 t of steel over 257,000 m2 of floor, 102 storeys
    if let Some(st) = b.mat("steel_025") {
        let gk = b.m.good("prod:building:102").unwrap();
        let r = b.pr.info.iter().find(|(_, i)| i.product == gk && i.mat == Some(st)).map(|(r, _)| *r).unwrap();
        let row = &b.m.rows[r];
        let vert = row.in_of(b.pr.mats[st].good) / (row.out_of(gk) - row.in_of(gk));
        let floor_steel = 0.45 * 1000.0 * 1.1 * 7850.0 * (2.5 * 1000.0 * g * 36.0 / 8.0 / (b.pr.mats[st].sb() * 6.0 / 12.0)) / 1000.0;
        res.push(("the Empire State's steel a m2 of floor, t".into(), (vert + floor_steel) / 1000.0, 0.22, "building and beam templates".into()));
    }
    // 10. concrete in a ten-storey reinforced frame, m3 a m2 (handbooks: 0.3 to 0.4)
    if let Some(rc) = b.mat("reinforced_concrete") {
        let m = &b.pr.mats[rc];
        let gk = b.m.good("prod:building:10").unwrap();
        let r = b.pr.info.iter().find(|(_, i)| i.product == gk && i.mat == Some(rc)).map(|(r, _)| *r).unwrap();
        let row = &b.m.rows[r];
        let vert = row.in_of(m.good) / (row.out_of(gk) - row.in_of(gk));
        let slab = 0.45 * 1000.0 * 1.1 * m.rho * (6.0 * 1000.0 * g * 36.0 / 8.0 / (m.sb() * 6.0 / 20.0)).max(0.0) / 1000.0;
        res.push(("concrete in a ten-storey frame, m3 a m2".into(), (vert + slab.max(0.15 * m.rho)) / m.rho, 0.35, "building and beam templates; slab at least 0.15 m".into()));
    }
    // 11. the Eiffel tower: 7,300 t of wrought iron, 300 m, carrying its platforms (taken as 1,000 t)
    {
        let m = mat("wrought_iron");
        let a = m.rho * g * 300.0 / m.sc_member();
        let self_kg = 1_000_000.0 * (a.exp() - 1.0);
        let q = 0.5 * 1.225 * 40f64.powi(2) * 1.3;
        let moment = q * 0.25 * 50.0 / 2.0 * 300.0 * 300.0 / 3.0;
        let wind = 3.0 * moment / 50.0 / m.st().min(m.sc()) * 300.0 * 0.5 * m.rho * 1.5;
        res.push(("the Eiffel tower's iron, t".into(), (self_kg + wind) / 1000.0, 7300.0, "tower template, 1,000 t carried".into()));
    }
    // 12-14. rails a metre: 1830 (5 t axles, 17 kg/m), 1900 (18 t, 45 kg/m), 2000 (25 t, 60 kg/m)
    for (axle, k, real) in [(5.0, "wrought_iron", 17.0), (18.0, "steel_045", 45.0), (25.0, "steel_080", 60.0)] {
        let m = mat(k);
        let w = axle / 2.0 * 1000.0 * g * 1.5;
        let z = w * 0.75 / 4.0 / m.sb();
        let area = (z / 0.56).powf(2.0 / 3.0);
        res.push((format!("a rail for {axle} t axles, {k}, kg a metre"), area * m.rho, real, "track template".into()));
    }
    // 15-16. a blast furnace's fuel, t a t of iron: 1750 (charcoal 1.8, early coke 3 to 4: 2.5) and 1900 (coke, 1.0)
    for (si, fuel, real) in [(0usize, "fuel (charcoal or coke)", 2.5), (3, "coke", 1.0)] {
        if let Some(fe) = b.mat("cast_iron") {
            let gp = b.pr.mats[fe].good;
            // the cheapest blast furnace at the step (pig may also be had by remelting bloomery iron)
            let allowed = b.m.allowed(&b.steps[si]);
            let best = b.pr.info.iter().filter(|(r, i)| i.template == "blast furnace" && allowed[**r])
                .map(|(r, _)| (*r, principles::unit_cost(&b.m, &b.m.rows[*r], &b.ps[si].p, &b.rent)))
                .fold((None, f64::INFINITY), |a, x| if x.1 < a.1 { (Some(x.0), x.1) } else { a }).0;
            if let Some(r) = best {
                let row = &b.m.rows[r];
                let fg = b.m.good(&format!("nat:{fuel}"));
                let _ = fg;
                let q: f64 = ["nat:charcoal", "nat:coke"].iter().filter_map(|k| b.m.good(k)).map(|f| row.in_of(f) / row.out_of(gp)).sum();
                res.push((format!("{fuel} a tonne of pig iron, {} ({})", b.steps[si].name, row.name), q, real, "blast furnace template".into()));
            }
        }
    }
    // 17. limestone a tonne of Portland cement, t (1.55)
    if let Some(pc) = b.mat("portland") {
        let gp = b.pr.mats[pc].good;
        if let Some(r) = b.ps[5].best[gp] {
            let row = &b.m.rows[r];
            let q: f64 = row.ins.iter().filter(|(g, _)| b.m.goods[*g].name.contains("calcite")).map(|x| x.1).sum::<f64>() / row.out_of(gp);
            res.push(("calcite a tonne of Portland cement, t".into(), q, 1.55, "material's route".into()));
        }
    }
    // 18. electricity a kg of metallurgical silicon (11 to 13 kWh)
    if let Some(si) = b.mat("silicon_met") {
        let gp = b.pr.mats[si].good;
        if let (Some(r), Some(e)) = (b.ps[5].best[gp], b.m.good("electricity")) {
            let row = &b.m.rows[r];
            res.push(("electricity a kg of metallurgical silicon, kWh".into(), row.in_of(e) / row.out_of(gp) / 3.6, 12.0, "material's route".into()));
        }
    }
    // 19. tallow a thousand lumen-hours (a candle of 13 lm burns 8 g an hour: 0.6 kg)
    res.push(("tallow a thousand lumen-hours, kg".into(), 3.6 / 0.1 / 38.0, 0.6, "light template".into()));
    // 20-21. light's price in hours: 1800 (5.4 h a thousand lumen-hours) and 2000 (0.00012)
    res.push(("light's price in 1800, hours a thousand lumen-hours".into(), b.price(1, "prod:light"), 5.4, "the recursion".into()));
    res.push(("light's price in 2000, hours a thousand lumen-hours".into(), b.price(5, "prod:light"), 0.00012, "the recursion".into()));
    // 22. a 24 mm hemp rope breaks at 45 kN (a rope's fibres fill 0.6 of its section)
    {
        let m = mat("hemp");
        res.push(("a 24 mm hemp rope's breaking load, kN".into(), m.tens * 1e6 * std::f64::consts::PI * 0.012f64.powi(2) * 0.6 / 1000.0, 45.0, "the material".into()));
    }
    // 23-25. steam engines' efficiency: Newcomen 0.7%, Watt 2.5%, a compound of 1900 12%
    for (lab, p, share, real) in [("Newcomen", 0.1, 0.06, 0.007), ("Watt", 0.15, 0.17, 0.025), ("a compound", 2.0, 0.45, 0.12)] {
        let tc = isostate_matter::machines::steam_c(p);
        let eta = (1.0 - 313.15 / (tc + 273.15)) * share;
        res.push((format!("{lab} engine's efficiency"), eta, real, "engine template".into()));
    }
    // 26. a wooden sailing ship's hull a tonne of displacement (0.35) and a steel cargo ship's (0.2)
    for (k, l, real) in [("hardwood", 40.0, 0.35), ("steel_025", 150.0, 0.2)] {
        let m = mat(k);
        let disp = 5.29 * l * l * l;
        let mo = disp * g * l / 30.0;
        let a_g = 3.0 * mo / (m.sb() * l / 12.0);
        let skin = if m.family == "wood" { 0.08 } else { 0.008 };
        let hull = (1.6 * m.rho * a_g * l).max(3.2 * l * l / 7.0 * skin * m.rho);
        res.push((format!("a {l} m ship's hull of {k} a tonne of displacement"), hull / disp, real, "ship template".into()));
    }
    // 27. the DC-3's power a tonne of aircraft: 1,800 kW for 11.4 t (158 W/kg)
    {
        let v = (2.0 * 2000.0f64 / (1.225 * 0.5)).sqrt();
        let pw = g * v / (15.0 * 0.8);
        res.push(("a metal propeller aeroplane's power, W a kg".into(), pw, 158.0, "aircraft template".into()));
    }
    // 28. wheat yields, t a hectare: 1750 (1.0) and 2000 (8.0)
    for (si, real) in [(0usize, 1.0), (5, 8.0)] {
        if let (Some(gr), Some(land)) = (b.m.good("nat:grain"), b.m.good("nat:land")) {
            if let Some(r) = b.ps[si].best[gr] {
                let row = &b.m.rows[r];
                let y = row.out_of(gr) / row.in_of(land) / 1000.0;
                res.push((format!("wheat a hectare, {}, t ({})", b.steps[si].name, row.name), y, real, "crop template".into()));
            }
        }
    }
    let mut miss = 0;
    for (name, model, real, how) in &res {
        let r = model / real;
        let ok = r.is_finite() && r > 1.0 / 3.0 && r < 3.0;
        if !ok {
            miss += 1;
        }
        println!("  {:<4} {:<74} model {:>10.4} real {:>10.4}  x{:>6.2}  ({how})", if ok { "ok" } else { "MISS" }, name, model, real, r);
    }
    println!("{} of {} within a factor of three; misses: {}", res.len() - miss, res.len(), miss);
}

// ------------------------------------------------------------------------------------------ a chart

fn chart(path: &std::path::Path, title: &str, xl: &str, yl: &str, series: &[(String, Vec<(f64, f64)>)], logx: bool, logy: bool) {
    let (w, h) = (1000usize, 640usize);
    let (l, r, t, bm) = (90i64, 230i64, 50i64, 60i64);
    let mut img = Image::new(w, h, [255, 255, 255]);
    img.text(10, 10, title, 2, [0, 0, 0]);
    let pts: Vec<(f64, f64)> = series.iter().flat_map(|s| s.1.iter().copied()).filter(|p| p.0.is_finite() && p.1.is_finite() && (!logx || p.0 > 0.0) && (!logy || p.1 > 0.0)).collect();
    if pts.is_empty() {
        img.save(path).ok();
        return;
    }
    let tx = |x: f64| if logx { x.log10() } else { x };
    let ty = |y: f64| if logy { y.log10() } else { y };
    let (mut x0, mut x1, mut y0, mut y1) = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
    for p in &pts {
        x0 = x0.min(tx(p.0));
        x1 = x1.max(tx(p.0));
        y0 = y0.min(ty(p.1));
        y1 = y1.max(ty(p.1));
    }
    if logy {
        y0 = y0.floor();
        y1 = y1.ceil();
    } else {
        y0 = y0.min(0.0);
        y1 *= 1.05;
    }
    if logx {
        x0 = x0.floor();
        x1 = x1.ceil();
    }
    if x1 <= x0 {
        x1 = x0 + 1.0;
    }
    if y1 <= y0 {
        y1 = y0 + 1.0;
    }
    let (pw, ph) = (w as i64 - l - r, h as i64 - t - bm);
    let px = |x: f64| l + ((tx(x) - x0) / (x1 - x0) * pw as f64) as i64;
    let py = |y: f64| t + ph - ((ty(y) - y0) / (y1 - y0) * ph as f64) as i64;
    img.frame(l, t, l + pw, t + ph, [0, 0, 0]);
    // ticks
    let ticks = |a: f64, b: f64, log: bool| -> Vec<f64> {
        if log {
            (a as i64..=b as i64).map(|e| 10f64.powi(e as i32)).collect()
        } else {
            (0..=5).map(|i| a + (b - a) * i as f64 / 5.0).collect()
        }
    };
    for v in ticks(x0, x1, logx) {
        let x = if logx { px(v) } else { l + ((v - x0) / (x1 - x0) * pw as f64) as i64 };
        img.line(x, t + ph, x, t + ph + 5, [0, 0, 0]);
        img.text(x as usize, (t + ph + 10) as usize, &short(v), 1, [0, 0, 0]);
    }
    for v in ticks(y0, y1, logy) {
        let y = if logy { py(v) } else { t + ph - ((v - y0) / (y1 - y0) * ph as f64) as i64 };
        img.line(l - 5, y, l, y, [0, 0, 0]);
        img.line(l, y, l + pw, y, [235, 235, 235]);
        img.text(10, y as usize - 4, &short(v), 1, [0, 0, 0]);
    }
    img.text((l + pw / 2) as usize - 80, h - 22, xl, 1, [0, 0, 0]);
    img.text(10, (t - 14) as usize, yl, 1, [0, 0, 0]);
    for (i, (name, s)) in series.iter().enumerate() {
        let c = palette(i);
        let ok: Vec<&(f64, f64)> = s.iter().filter(|p| p.0.is_finite() && p.1.is_finite() && (!logx || p.0 > 0.0) && (!logy || p.1 > 0.0)).collect();
        for wnd in ok.windows(2) {
            img.thick(px(wnd[0].0), py(wnd[0].1), px(wnd[1].0), py(wnd[1].1), 3, c);
        }
        for p in &ok {
            img.rect(px(p.0) - 3, py(p.1) - 3, px(p.0) + 3, py(p.1) + 3, c);
        }
        let ly = (t + 10 + 18 * i as i64) as usize;
        img.rect(l + pw + 15, ly as i64, l + pw + 35, ly as i64 + 8, c);
        img.text((l + pw + 42) as usize, ly, name, 1, [0, 0, 0]);
    }
    img.save(path).ok();
}

fn short(v: f64) -> String {
    if v.abs() >= 1e4 || (v.abs() < 1e-2 && v != 0.0) { format!("{v:.0e}") } else if v == v.round() { format!("{v:.0}") } else { format!("{v:.2}") }
}
