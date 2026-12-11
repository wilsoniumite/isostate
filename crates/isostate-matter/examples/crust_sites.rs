//! Where works stand: the played areas' sites, haulage between them, and the
//! spatial programme solved over them; the location patterns measured as
//! ratios; maps of the sites, what stands at each, and the flows between them.
//!
//! cargo run --profile work -p isostate-matter --example crust_sites -- --lands DIR [--areas 6,7,22,11,12-r220,21,13,23]
//!   [--sites 60] [--cap "+ chemistry"] [--basket Fe=150,Cu=3,Pb=3,Zn=2,Sn=0.3] [--no-climb]
//!   [--modes pack,cart,canal,rail,sea] [--deepest 2] [--out DIR] [--tag NAME] [--set g=4.9 ...]
//!
//! The lands are kept by `crust_planets --lands DIR`.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::PathBuf;

use isostate_matter::haul::{Haulage, Mode};
use isostate_matter::lp::Status;
use isostate_matter::menu::Kind;
use isostate_matter::picture::{self, Image};
use isostate_matter::sites::{self, Sites};
use isostate_matter::sites_land::Land;
use isostate_matter::sites_solve::{Ask, Col, Spatial};
use isostate_matter::{ages, crust, Data, World};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (world, rest) = World::from_args(&args);
    let get = |k: &str| rest.iter().position(|a| a == k).map(|i| rest[i + 1].clone());
    let lands = PathBuf::from(get("--lands").expect("--lands DIR"));
    let out = PathBuf::from(get("--out").unwrap_or_else(|| std::env::temp_dir().join("matter-crust").to_string_lossy().into()));
    std::fs::create_dir_all(&out).ok();
    let tag = get("--tag").unwrap_or_else(|| "run".into());
    let areas: Vec<String> = get("--areas").unwrap_or_else(|| "6,7,22,11,12-r220,21,13,23".into()).split(',').map(|s| s.to_string()).collect();
    let n_sites: usize = get("--sites").map(|s| s.parse().unwrap()).unwrap_or(60);
    let step = get("--cap").unwrap_or_else(|| "+ chemistry".into());
    let cap = ages::ladder().into_iter().find(|c| c.name == step).expect("no such step");
    let basket: Vec<(String, f64)> = get("--basket")
        .unwrap_or_else(|| "Fe=150,Cu=3,Pb=3,Zn=2,Sn=0.3".into())
        .split(',')
        .map(|kv| {
            let (k, v) = kv.split_once('=').unwrap();
            (k.to_string(), v.parse().unwrap())
        })
        .collect();
    let modes: Vec<Mode> = get("--modes")
        .unwrap_or_else(|| "pack,cart,canal,rail,sea".into())
        .split(',')
        .map(|m| *Mode::ALL.iter().find(|x| x.name() == m).expect("no such mode"))
        .collect();
    let deepest: usize = get("--deepest").map(|s| s.parse().unwrap()).unwrap_or(2);
    let climb = !rest.iter().any(|a| a == "--no-climb");
    let d = Data::load(world);
    let ks = crust::ks(&d);
    let haul = Haulage { g: d.world.g, climb, modes };
    let ask = Ask { cap, basket: basket.clone(), haul: haul.clone(), deepest_band: deepest };
    println!("world: {}; know-how '{}'; climbing {}; modes {}; basket {}", d.world.describe(), step, if climb { "priced" } else { "free" },
        haul.modes.iter().map(|m| m.name()).collect::<Vec<_>>().join(","), basket.iter().map(|(k, v)| format!("{k} {v} kg")).collect::<Vec<_>>().join(", "));
    let mut csv = String::new();
    let _ = writeln!(csv, "area,tag,element,made_t,sites_making,top_share,own_concentrate,own_fuel,bought_where_made,climb_m_per_t_in");
    let mut summary = String::new();
    for name in &areas {
        let path = lands.join(format!("land-{name}.bin"));
        let Some(land) = std::fs::read(&path).ok().and_then(|b| Land::from_bytes(&b)) else {
            println!("{name}: no land at {}", path.display());
            continue;
        };
        let (tally, img) = deposits_map(&d, &land, &ks, deepest, &format!("AREA {name}: DEPOSITS TO {} M, BY FAMILY", isostate_matter::deposits::DEPTHS[deepest].1));
        img.save(&out.join(format!("deposits-{name}.png"))).unwrap();
        println!(
            "\narea {name}: deposits to band {deepest}: {}",
            tally.iter().filter(|t| t.1 > 0).map(|(f, c, m)| format!("{f} {c} cells {m:.1e} t")).collect::<Vec<_>>().join("; ")
        );
        if rest.iter().any(|a| a == "--maps-only") {
            continue;
        }
        let t0 = std::time::Instant::now();
        let st = sites::place(&d, &land, &ks, n_sites, &haul);
        let t_place = t0.elapsed().as_secs_f64();
        eprintln!("  placed {} sites and {} links in {t_place:.1} s", st.sites.len(), st.links.len());
        let sp = Spatial::build(&d, &st, &ks, &ask);
        let (sol, rep) = sp.solve();
        let (worst, active) = if sol.status == Status::Optimal { sp.books(&sol) } else { (f64::NAN, f64::NAN) };
        let n_ores = sp.d.ores.len();
        println!(
            "\narea {name}: {} sites ({}), {} links ({} by sea); {} ores; menu {} goods {} rows; {} candidate rows ({} stand at every site)",
            st.sites.len(),
            count_why(&st),
            st.links.len(),
            st.links.iter().filter(|l| l.course.by_sea).count(),
            n_ores,
            sp.menu.goods.len(),
            sp.menu.rows.len(),
            sp.candidates,
            sp.footloose
        );
        for (label, obj, secs, act) in &sp.aspatial {
            println!("  as one place, {label}: {obj:.4e} hours, {act} rows run, {secs:.2} s");
        }
        println!(
            "  programme: {} rows x {} columns, {} non-zeros; {:?}, {} pivots ({} in phase one), {} reinversions, largest eta file {}, {} restarts; placed in {t_place:.2} s, built in {:.2} s, solved in {:.2} s",
            rep.rows, rep.cols, rep.nonzeros, sol.status, sol.pivots, rep.phase1_pivots, rep.reinversions, rep.eta_nz, rep.retries, sp.secs_build, sol.secs
        );
        let bal = sp.balance(&sol);
        let abroad: f64 = sp.cols.iter().enumerate().filter(|(_, c)| matches!(c, Col::Abroad { .. })).map(|(j, _)| sol.x[j]).sum();
        println!("  books: the largest profit of any column {worst:.1e}, of any that runs {active:.1e}; the largest shortfall of any good at any site {bal:.1e}; demand short {:.1e}, negative {:.1e}; from abroad {abroad:.1e} kg; hours {:.4e}", rep.short, rep.negative, sol.objective);
        let _ = writeln!(summary, "{name},{tag},{},{},{},{},{},{:?},{},{:.2},{:.2},{:.1e},{:.1e},{bal:.1e},{abroad:.3e},{:.4e}", st.sites.len(), st.links.len(), rep.rows, rep.cols, rep.nonzeros, sol.status, sol.pivots, sp.secs_build, sol.secs, worst, active, sol.objective);
        if sol.status != Status::Optimal {
            continue;
        }
        if !sp.cannot.is_empty() {
            println!("  the area cannot make: {}", sp.cannot.join(", "));
        }
        let a = analyse(&sp, &st, &land, &sol.x, &sp.basket);
        for (sym, p) in &a.patterns {
            println!(
                "  {sym}: {:.0} t made at {} sites (the largest {:.2} of it); made with its own concentrate {:.2}, its own fuel {:.2}; bought where made {:.2}; what comes in climbs {:.0} m a tonne",
                p.made_t, p.sites, p.top, p.own_ore, p.own_fuel, p.sold_here, p.climb_in
            );
            let _ = writeln!(csv, "{name},{},{sym},{:.1},{},{:.3},{:.3},{:.3},{:.3},{:.1}", tag, p.made_t, p.sites, p.top, p.own_ore, p.own_fuel, p.sold_here, p.climb_in);
        }
        println!("  haulage: {} ; metres climbed a tonne: {}", a.by_mode.iter().map(|(m, t)| format!("{m} {:.2e} t-km", t)).collect::<Vec<_>>().join(", "),
            a.climb_by_class.iter().map(|(c, v)| format!("{c} {v:.0}")).collect::<Vec<_>>().join(", "));
        println!("  power: work from falling water {:.2} of all work; of the work used, {:.2} at sites with falling water used; mines on slopes: mines stand {:.0} m above their district's mean, works {:.0} m",
            a.water_share, a.work_at_water, a.mine_rel_m, a.works_rel_m);
        let img = draw(&sp, &st, &land, &sol.x, &a, &format!("AREA {name}: {} SITES, {}, {}{}", st.sites.len(), step.to_uppercase(), d.world.describe().to_uppercase(), if climb { "" } else { ", CLIMBING FREE" }));
        img.save(&out.join(format!("sites-{tag}-{name}.png"))).unwrap();
    }
    std::fs::write(out.join(format!("patterns-{tag}.csv")), csv).unwrap();
    std::fs::write(out.join(format!("summary-{tag}.csv")), format!("area,tag,sites,links,rows,cols,nonzeros,status,pivots,build_s,solve_s,books_worst,books_active,shortfall,abroad_kg,hours\n{summary}")).unwrap();
}

fn count_why(st: &Sites) -> String {
    let mut m: BTreeMap<&str, usize> = BTreeMap::new();
    for s in &st.sites {
        *m.entry(s.why.name()).or_default() += 1;
    }
    m.iter().map(|(k, v)| format!("{v} {k}")).collect::<Vec<_>>().join(", ")
}

#[derive(Default)]
struct Pattern {
    made_t: f64,
    sites: usize,
    /// Weighted by each site's make: the share of the concentrate and of the fuel it uses that it made
    /// itself (from its own district's ground), and the share of the make its own people buy.
    own_ore: f64,
    own_fuel: f64,
    sold_here: f64,
    /// The largest site's share of the make.
    top: f64,
    climb_in: f64,
}

struct Analysis {
    patterns: Vec<(String, Pattern)>,
    by_mode: Vec<(String, f64)>,
    climb_by_class: Vec<(String, f64)>,
    water_share: f64,
    work_at_water: f64,
    mine_rel_m: f64,
    works_rel_m: f64,
    /// For the map: each site's main product (element index into the basket), and the flows (from, to, t, class).
    main: Vec<Option<usize>>,
    mines: Vec<bool>,
    flows: Vec<(usize, usize, f64, usize, usize, bool)>,
}

/// A good's class for the flows: 0 an ore's concentrate or a mineral, 1 a fuel, 2 a metal, 3 anything else.
fn class_of(sp: &Spatial, g: usize) -> usize {
    let gd = &sp.menu.goods[g];
    if gd.element().is_some() && gd.element() != Some(sp.d.el.idx("C")) {
        return 2;
    }
    let c = sp.d.el.idx("C");
    let carbon = gd.atoms.get(c).copied().unwrap_or(0.0) * 0.012;
    if carbon > 0.5 || matches!(gd.kind, Kind::Mineral(i) if sp.d.mins.list[i].is_fuel()) {
        return 1;
    }
    if matches!(gd.kind, Kind::Mineral(_)) {
        return 0;
    }
    3
}

fn analyse(sp: &Spatial, st: &Sites, land: &Land, x: &[f64], basket: &[(String, f64)]) -> Analysis {
    let ns = st.sites.len();
    let m = &sp.menu;
    let d = &sp.d;
    let work_g = m.goods.iter().position(|g| matches!(g.kind, Kind::Work));
    // per site: ore of each element mined (kg of the element), fuel made (kg), work from water, work used
    let ne = basket.len();
    let el: Vec<usize> = basket.iter().map(|(s, _)| d.el.idx(s)).collect();
    let el_good: Vec<Option<usize>> = el.iter().map(|&e| m.elements().into_iter().find(|x| x.0 == e).map(|x| x.1)).collect();
    let mut ore_kg = vec![vec![0.0; ne]; ns];
    let mut fuel = vec![0.0; ns];
    let mut made = vec![vec![0.0; ne]; ns];
    let mut water_work = vec![0.0; ns];
    let mut work_used = vec![0.0; ns];
    let mut all_work = 0.0;
    let mut mine_t = vec![0.0; ns];
    let mut works_t = vec![0.0; ns];
    // each site's make of concentrates (class 0) and fuel (class 1), and what it hauls in and out, kg
    let mut made_class = vec![[0.0f64; 4]; ns];
    let mut in_class = vec![[0.0f64; 4]; ns];
    let mut out_class = vec![[0.0f64; 4]; ns];
    for (j, c) in sp.cols.iter().enumerate() {
        if x[j] <= 0.0 {
            continue;
        }
        if let Col::Row { row, site } = *c {
            let r = &m.rows[row];
            if r.class == "mine" {
                let og = r.outs[0].0;
                for k in 0..ne {
                    ore_kg[site][k] += x[j] * r.outs[0].1 * m.element_kg(d, og, el[k]);
                }
                if let Kind::Ore(i) = m.goods[og].kind {
                    if crust::family(&d.deposits[d.ores[i].deposit]) == 0 {
                        fuel[site] += x[j];
                    }
                }
                mine_t[site] += x[j];
            }
            if r.class == "forest" || r.class == "charcoal" {
                fuel[site] += x[j];
            }
            for &(g, q) in &r.outs {
                let net = q - r.in_of(g);
                if net > 0.0 {
                    made_class[site][class_of(sp, g)] += x[j] * net;
                }
            }
            for k in 0..ne {
                if let Some(g) = el_good[k] {
                    let q = r.out_of(g) - r.in_of(g);
                    if q > 0.0 {
                        made[site][k] += x[j] * q;
                        works_t[site] += x[j] * q;
                    }
                }
            }
            if let Some(w) = work_g {
                let out = r.out_of(w);
                if out > 0.0 {
                    all_work += x[j] * out;
                    if r.sites.iter().any(|&(s, _)| m.sites[s].name == "falling water") {
                        water_work[site] += x[j] * out;
                    }
                }
                work_used[site] += x[j] * r.in_of(w);
            }
        }
    }
    // the flows
    let mut by_mode: BTreeMap<String, f64> = BTreeMap::new();
    let mut climb: BTreeMap<usize, (f64, f64)> = BTreeMap::new();
    let mut flows: BTreeMap<(usize, usize, usize, usize, bool), f64> = BTreeMap::new();
    let mut climb_into = vec![(0.0, 0.0); ns];
    for (j, c) in sp.cols.iter().enumerate() {
        if x[j] <= 0.0 {
            continue;
        }
        if let Col::Haul { good, from, to, link, mode, .. } = *c {
            let l = &st.links[link];
            let course = if mode == Mode::Rail { l.rail.as_ref().unwrap_or(&l.course) } else { &l.course };
            let up = if from == l.a { course.up_m } else { course.down_m };
            let t = x[j] / 1000.0;
            *by_mode.entry(mode.name().to_string()).or_default() += t * course.length_km;
            let cl = class_of(sp, good);
            let e = climb.entry(cl).or_default();
            e.0 += t * up;
            e.1 += t;
            *flows.entry((from, to, cl, link, mode == Mode::Rail)).or_default() += t;
            climb_into[to].0 += t * up;
            climb_into[to].1 += t;
            in_class[to][cl] += x[j];
            out_class[from][cl] += x[j];
        }
    }
    let class_names = ["ores' concentrates", "fuel", "metal", "other"];
    let mut patterns = Vec::new();
    // the share of what a site uses of a class that it made itself
    let own = |made: f64, out: f64, inn: f64| -> f64 {
        let kept = (made - out).max(0.0);
        if kept + inn > 0.0 { kept / (kept + inn) } else { 0.0 }
    };
    for k in 0..ne {
        let mut p = Pattern::default();
        let tot: f64 = made.iter().map(|v| v[k]).sum();
        p.made_t = tot / 1000.0;
        let mut cl = (0.0, 0.0);
        for s in 0..ns {
            let q = made[s][k];
            if q <= 0.0 {
                continue;
            }
            p.sites += 1;
            let share = q / tot;
            p.top = p.top.max(share);
            p.own_ore += share * own(made_class[s][0], out_class[s][0], in_class[s][0]);
            p.own_fuel += share * own(made_class[s][1], out_class[s][1], in_class[s][1]);
            p.sold_here += q.min(basket[k].1 * st.sites[s].people) / tot;
            cl.0 += climb_into[s].0 * share;
            cl.1 += climb_into[s].1 * share;
        }
        p.climb_in = if cl.1 > 0.0 { cl.0 / cl.1 } else { 0.0 };
        patterns.push((basket[k].0.clone(), p));
    }
    let water_share = water_work.iter().sum::<f64>() / all_work.max(1e-30);
    let used: f64 = work_used.iter().sum();
    let at_water: f64 = (0..ns).filter(|&s| water_work[s] > 0.0).map(|s| work_used[s]).sum();
    // where mines and works stand against their district's mean ground
    let rel = |s: usize| -> f64 {
        let site = &st.sites[s];
        let mean: f64 = site.cells.iter().map(|&c| land.ground_m[c as usize] as f64).sum::<f64>() / site.cells.len().max(1) as f64;
        site.height_m - mean
    };
    let wmean = |w: &[f64]| -> f64 {
        let t: f64 = w.iter().sum();
        if t <= 0.0 { 0.0 } else { (0..ns).map(|s| w[s] * rel(s)).sum::<f64>() / t }
    };
    let main: Vec<Option<usize>> = (0..ns)
        .map(|s| {
            // the product the site makes most of, by its share of the area's make of it
            (0..ne).filter(|&k| made[s][k] > 0.0).max_by(|&a, &b| {
                let fa = made[s][a] / made.iter().map(|v| v[a]).sum::<f64>();
                let fb = made[s][b] / made.iter().map(|v| v[b]).sum::<f64>();
                fa.total_cmp(&fb)
            })
        })
        .collect();
    Analysis {
        patterns,
        by_mode: by_mode.into_iter().collect(),
        climb_by_class: climb.into_iter().map(|(c, (a, b))| (class_names[c].to_string(), if b > 0.0 { a / b } else { 0.0 })).collect(),
        water_share,
        work_at_water: at_water / used.max(1e-30),
        mine_rel_m: wmean(&mine_t),
        works_rel_m: wmean(&works_t),
        main,
        mines: (0..ns).map(|s| mine_t[s] > 0.0).collect(),
        flows: flows.into_iter().map(|((a, b, c, l, r), t)| (a, b, t, c, l, r)).collect(),
    }
}

const PRODUCT: [[u8; 3]; 6] = [[200, 40, 40], [240, 140, 20], [60, 90, 200], [150, 150, 170], [160, 80, 200], [30, 160, 90]];

fn draw(sp: &Spatial, st: &Sites, land: &Land, _x: &[f64], a: &Analysis, title: &str) -> Image {
    let px = 6usize;
    let (w, h) = (land.w * px, land.h * px);
    let legend = 90;
    let mut img = Image::new(w, h + 22 + legend, [255, 255, 255]);
    for c in 0..land.cells() {
        let (cx, cy) = (c % land.w, c / land.w);
        let col = if land.sea[c] >= 0.5 {
            [90, 130, 180]
        } else if land.lake[c] >= 0.5 {
            [120, 160, 210]
        } else {
            let t = (land.ground_m[c] as f64 / 2000.0).clamp(0.0, 1.0);
            picture::ramp(&[[200, 215, 170], [170, 170, 120], [140, 120, 100], [230, 230, 230]], t)
        };
        img.rect((cx * px) as i64, (cy * px + 22) as i64, ((cx + 1) * px) as i64, ((cy + 1) * px + 22) as i64, col);
        if land.q_max[c] > 20.0 && land.sea[c] < 0.5 {
            img.rect((cx * px + 2) as i64, (cy * px + 24) as i64, (cx * px + 4) as i64, (cy * px + 26) as i64, [60, 100, 200]);
        }
    }
    // districts' edges
    for c in 0..land.cells() {
        let (cx, cy) = (c % land.w, c / land.w);
        if cx + 1 < land.w && st.owner[c] != st.owner[c + 1] && st.owner[c] != u32::MAX && st.owner[c + 1] != u32::MAX {
            img.line(((cx + 1) * px) as i64, (cy * px + 22) as i64, ((cx + 1) * px) as i64, ((cy + 1) * px + 22) as i64, [150, 150, 150]);
        }
        if cy + 1 < land.h && st.owner[c] != st.owner[c + land.w] && st.owner[c] != u32::MAX && st.owner[c + land.w] != u32::MAX {
            img.line((cx * px) as i64, ((cy + 1) * px + 22) as i64, ((cx + 1) * px) as i64, ((cy + 1) * px + 22) as i64, [150, 150, 150]);
        }
    }
    let centre = |s: usize| -> (i64, i64) {
        let c = st.sites[s].cell;
        (((c % land.w) * px + px / 2) as i64, ((c / land.w) * px + px / 2 + 22) as i64)
    };
    let flow_col = [[140, 90, 40], [20, 20, 20], [40, 70, 200], [120, 120, 120]];
    let tmax = a.flows.iter().map(|f| f.2).fold(1e-9, f64::max);
    let cell_xy = |c: u32| -> (i64, i64) { (((c as usize % land.w) * px + px / 2) as i64, ((c as usize / land.w) * px + px / 2 + 22) as i64) };
    for &(fa, fb, t, cl, li, rail) in &a.flows {
        let l = &st.links[li];
        let course = if rail { l.rail.as_ref().unwrap_or(&l.course) } else { &l.course };
        // along the course the haul takes, from site to site (a sea course from the sea by one
        // harbour to the sea by the other)
        let mut pts: Vec<(i64, i64)> = vec![centre(l.a)];
        pts.extend(course.cells.iter().map(|&c| cell_xy(c)));
        pts.push(centre(l.b));
        if fa != l.a {
            pts.reverse();
        }
        let wdt = 1 + (5.0 * (t / tmax).sqrt()) as i64;
        for w in pts.windows(2) {
            img.thick(w[0].0, w[0].1, w[1].0, w[1].1, wdt, flow_col[cl]);
        }
        // an arrowhead's dot four fifths of the way
        let k = (pts.len() * 4 / 5).min(pts.len() - 1);
        let (ax, ay) = pts[k];
        img.rect(ax - 2, ay - 2, ax + 3, ay + 3, flow_col[cl]);
        let _ = fb;
    }
    for (s, site) in st.sites.iter().enumerate() {
        let (cx, cy) = centre(s);
        let col = match a.main[s] {
            Some(k) => PRODUCT[k % PRODUCT.len()],
            None => [255, 255, 255],
        };
        img.rect(cx - 5, cy - 5, cx + 6, cy + 6, col);
        img.frame(cx - 5, cy - 5, cx + 5, cy + 5, [0, 0, 0]);
        if a.mines[s] {
            img.rect(cx - 2, cy - 2, cx + 3, cy + 3, [0, 0, 0]);
        }
        let _ = site;
        img.text((cx + 7) as usize, (cy - 3).max(0) as usize, &format!("{s}"), 1, [0, 0, 0]);
    }
    img.text(4, 4, title, 2, [0, 0, 0]);
    let y0 = h + 28;
    let basket: Vec<String> = sp.menu.goods.iter().filter_map(|g| g.element()).map(|e| sp.d.el.list[e].sym.clone()).collect();
    let _ = basket;
    let mut x = 6usize;
    for (k, (sym, _)) in a.main.iter().zip(0..).filter_map(|(_, k)| a_patterns_name(a, k)).enumerate() {
        img.rect(x as i64, y0 as i64, x as i64 + 10, y0 as i64 + 10, PRODUCT[k % PRODUCT.len()]);
        img.text(x + 14, y0 + 2, &format!("MAKES MOST {sym}"), 1, [0, 0, 0]);
        x += 98;
    }
    let y1 = y0 + 18;
    let labels = ["ORE'S CONCENTRATE", "FUEL", "METAL", "OTHER"];
    for (k, l) in labels.iter().enumerate() {
        let xx = 6 + k * 120;
        img.rect(xx as i64, (y1 + 4) as i64, xx as i64 + 12, (y1 + 7) as i64, flow_col[k]);
        img.text(xx + 16, y1 + 2, &format!("FLOW: {l}"), 1, [0, 0, 0]);
    }
    img.text(6, y1 + 18, "BLACK DOT: A MINE AT WORK. WHITE: NOTHING OF THE BASKET MADE. GREY LINES: DISTRICTS.", 1, [0, 0, 0]);
    img.text(6, y1 + 32, "LINE WIDTH: TONNES A YEAR (SQUARE ROOT). BLUE SPECKS: RIVERS OVER 20 M3/S.", 1, [0, 0, 0]);
    img
}

fn a_patterns_name(a: &Analysis, k: usize) -> Option<(String, ())> {
    a.patterns.get(k).map(|p| (p.0.clone(), ()))
}

/// The area's deposits by family: each land cell in the colour of the deposit richest against its
/// own type's average (the bulk rocks only where nothing else lies), and each family's cells and metal.
fn deposits_map(d: &Data, land: &Land, ks: &[f64], deepest: usize, title: &str) -> (Vec<(&'static str, usize, f64)>, Image) {
    let px = 6usize;
    let nf = crust::FAMILIES.len();
    let mut tally: Vec<(&'static str, usize, f64)> = crust::FAMILIES.iter().map(|f| (f.0, 0, 0.0)).collect();
    let cell_km2 = land.cell_km * land.cell_km;
    let avg: Vec<f64> = d.deposits.iter().map(|t| crust::target_metal_t(d, t, cell_km2).max(1e-12)).collect();
    let legend = 14 * (nf / 3 + 1) + 8;
    let mut img = Image::new(land.w * px, land.h * px + 22 + legend, [255, 255, 255]);
    for c in 0..land.cells() {
        let (cx, cy) = (c % land.w, c / land.w);
        let mut seen = vec![false; nf];
        let mut best: Option<(f64, usize)> = None;
        for e in land.deposits[c].iter().filter(|e| (e.band as usize) <= deepest) {
            let ty = &d.deposits[e.ty as usize];
            let metal = e.xvol_t * ks[e.ty as usize] * d.world.abundance_factor(&ty.element);
            let f = crust::family(ty);
            tally[f].2 += metal;
            if !seen[f] {
                seen[f] = true;
                tally[f].1 += 1;
            }
            let score = if f == 12 { 1e-9 * metal / avg[e.ty as usize] } else { metal / avg[e.ty as usize] };
            if best.is_none_or(|b| score > b.0) {
                best = Some((score, f));
            }
        }
        let col = if land.sea[c] >= 0.5 {
            [175, 205, 230]
        } else if land.lake[c] >= 0.5 {
            [195, 220, 240]
        } else {
            match best {
                Some((_, f)) => crust::FAMILIES[f].1,
                None => {
                    let t = (land.ground_m[c] as f64 / 2000.0).clamp(0.0, 1.0);
                    picture::ramp(&[[225, 230, 215], [200, 200, 190]], t)
                }
            }
        };
        img.rect((cx * px) as i64, (cy * px + 22) as i64, ((cx + 1) * px) as i64, ((cy + 1) * px + 22) as i64, col);
    }
    img.text(4, 4, title, 2, [0, 0, 0]);
    let y0 = land.h * px + 28;
    for (k, f) in crust::FAMILIES.iter().enumerate() {
        let (x, y) = (6 + (k % 3) * 168, y0 + (k / 3) * 14);
        img.rect(x as i64, y as i64, x as i64 + 10, y as i64 + 10, f.1);
        img.frame(x as i64, y as i64, x as i64 + 10, y as i64 + 10, [0, 0, 0]);
        img.text(x + 14, y + 2, &f.0.to_uppercase(), 1, [0, 0, 0]);
    }
    (tally, img)
}
