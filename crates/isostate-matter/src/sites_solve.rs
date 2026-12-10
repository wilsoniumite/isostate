//! Stage 2s: the spatial programme. Stage 1's menu laid over the sites, with
//! haulage between them: where each process stands is what the linear
//! programme chooses, at least hours, to meet every site's demand.
//!
//! **The menu for an area.** Each site's deposits become ores of their own
//! (`S12 porphyry copper ore, rich, 250 m`), three grades a deposit as stage 1
//! cuts them, so that the ores, the crushed ores and the rows that mine, crush
//! and concentrate them belong to their site. The chemistry downstream (the
//! minerals, the mixtures, the metals, heat and work) is shared: a concentrate
//! is the same good wherever it was made. The menu is generated top-down for
//! the basket's elements (stage 1's `generate::top_down`).
//!
//! **Mining by depth** (`mining`, in place of stage 1's mine rows for the
//! area's ores): a pit to 300 m, stripping more waste the deeper it goes; a
//! shaft below, the ore hoisted the whole depth; the water let in pumped from
//! the depth it comes in at, as much as the host rock's permeability and the
//! rain let in. Work is g × height × mass. Richness falls as a deposit is
//! worked, as the core's `mines.rs` has it, through stage 1's grades (the rich
//! ore is a small share of the metal, the lean the most) and through the bands
//! of depth: the programme takes the rich shallow ore first and goes leaner
//! and deeper as demand grows.
//!
//! **Which rows stand at every site.** The rows that can matter (`candidates`):
//! the programme is first solved with the whole area as one place, haulage
//! free; then again with each non-produced input it used taken away in turn
//! (each deposit type, the forest, the falling water, the farmland), so that
//! the second-best ways (charcoal where coke won, coke where charcoal won) are
//! kept too. Every row that runs in any of those solves stands at every site
//! (with that site's own forest, farmland, falling water and wind); the rows
//! of the deposits' own ores stand at their site. Haulage moves every material
//! good but the ores between linked sites, by the cheapest mode allowed.

use std::collections::{BTreeSet, HashMap};

use crate::capability::Capability;
use crate::crust;
use crate::deposits::Ore;
use crate::haul::{Haulage, Mode};
use crate::lp::{self, Problem, Status};
use crate::menu::{Kind, Menu};
use crate::sites::Sites;
use crate::{energy, generate, sites_lp, Data};

/// What the programme is asked: the know-how, each element's kilograms a head a year, the
/// haulage, and the deepest band of ore kept (stage 1's `DEPTHS`).
#[derive(Clone, Debug)]
pub struct Ask {
    pub cap: Capability,
    pub basket: Vec<(String, f64)>,
    pub haul: Haulage,
    pub deepest_band: usize,
}

/// One column of the programme.
#[derive(Clone, Copy, Debug)]
pub enum Col {
    /// A row of the menu at a site.
    Row { row: usize, site: usize },
    /// A good hauled along a link, from site to site.
    Haul { good: usize, from: usize, to: usize, link: usize, mode: Mode, hours_t: f64 },
    /// A good brought from abroad at a site, at a price no works of the area should ever pay.
    Abroad { good: usize, site: usize },
}

/// The hours a kg of the basket as one place (the first pooled solve), for the price from abroad.
fn sp_mean(aspatial: &[(String, f64, f64, usize)], kg: f64) -> f64 {
    aspatial.first().map_or(1.0, |a| (a.1 / kg).max(1e-6))
}

pub struct Spatial {
    pub d: Data,
    pub menu: Menu,
    /// Each ore's site.
    pub ore_site: Vec<usize>,
    pub problem: Problem,
    pub cols: Vec<Col>,
    /// Each goods' constraint: (good, site).
    pub goods: Vec<(usize, usize)>,
    /// Each site constraint: (the menu's site, the area's site).
    pub caps: Vec<(usize, usize)>,
    pub candidates: usize,
    pub footloose: usize,
    pub secs_build: f64,
    pub aspatial: Vec<(String, f64, f64, usize)>,
    /// The basket the area can make, and the elements it cannot make at all.
    pub basket: Vec<(String, f64)>,
    pub cannot: Vec<String>,
}

/// Labour (h/t), plant (h/t) and work (MJ/t) to raise a tonne of ore from a depth, by the type's
/// method, the host rock's permeability and the rain: a pit to 300 m, a shaft below.
pub fn mining(method: &str, depth: f64, perm: f64, rain_mm: f64, g: f64) -> (f64, f64, f64, &'static str) {
    // water let in, t a t of ore: permeability × the rain in metres × the depth in hundreds of metres ×
    // 2 (a stated round number: a wet mine in limestone under 1.5 m of rain pumps 9 t a t at 300 m, as
    // the deep Cornish mines pumped ten and more)
    let water = perm * rain_mm / 1000.0 * depth / 100.0 * 2.0;
    match method {
        "open_pit" | "quarry" if depth <= 300.0 => {
            // stripping: a tonne of waste for each 50 m of depth on top of one, lifted half the depth
            let strip = 1.0 + depth / 50.0;
            let mj = g * (1.0 + strip) * depth / 2.0 * 1000.0 / 1e6 + g * water * depth * 1000.0 / 1e6;
            (0.05 * (1.0 + strip), 0.03 * (1.0 + strip), mj, "pit")
        }
        "open_pit" | "quarry" | "underground" => {
            let mj = g * depth * (1.0 + water) * 1000.0 / 1e6;
            (1.0 * (1.0 + depth / 1000.0), 0.5, mj, "shaft")
        }
        "placer" => (0.3, 0.05, g * depth * 0.5 * 1000.0 / 1e6, "placer"),
        "bog" => (2.0, 0.02, 0.0, "bog"),
        "well" => (0.05, 0.2, g * depth * 1000.0 / 1e6, "well"),
        "brine" => (0.02, 0.05, g * depth * 1000.0 / 1e6, "brine"),
        "sea" => (0.002, 0.01, 0.0, "sea"),
        _ => (1.0, 0.5, g * depth * 1000.0 / 1e6, "shaft"),
    }
}

/// The area's ores: each site's deposits within the deepest band, three grades each.
pub fn area_ores(d: &Data, sites: &Sites, ks: &[f64], deepest_band: usize) -> (Vec<Ore>, Vec<usize>, Vec<(f64, f64)>) {
    let mut ores = Vec::new();
    let mut site_of = Vec::new();
    let mut water = Vec::new();
    for (s, site) in sites.sites.iter().enumerate() {
        let mut list: Vec<_> = site.deposits.iter().filter(|e| (e.band as usize) <= deepest_band).collect();
        list.sort_by_key(|e| (e.ty, e.band));
        for e in list {
            let ty = &d.deposits[e.ty as usize];
            if ty.share <= 0.0 {
                continue;
            }
            let metal = e.xvol_t * ks[e.ty as usize] * d.world.abundance_factor(&ty.element);
            if metal <= 0.0 {
                continue;
            }
            for o in crust::ores_of(d, e.ty as usize, metal, e.depth_m as f64, &format!("S{s} ")) {
                ores.push(o);
                site_of.push(s);
                water.push((e.perm as f64, site.rain_mm));
            }
        }
    }
    (ores, site_of, water)
}

fn is_world_site(name: &str) -> bool {
    matches!(name, "farmland" | "forest" | "falling water" | "wind")
}

impl Spatial {
    pub fn build(base: &Data, sites: &Sites, ks: &[f64], ask: &Ask) -> Spatial {
        let t0 = std::time::Instant::now();
        let mut d = base.clone();
        let (ores, ore_site, water) = area_ores(base, sites, ks, ask.deepest_band);
        d.ores = ores;
        let wanted: Vec<usize> = ask.basket.iter().map(|(s, _)| d.el.idx(s)).collect();
        let (mut m, _) = generate::top_down(&d, &wanted);
        // mining by depth, in place of stage 1's rows for these ores
        let work = m.goods.iter().position(|g| matches!(g.kind, Kind::Work));
        for r in m.rows.iter_mut() {
            if r.class != "mine" {
                continue;
            }
            let Some(&(og, q)) = r.outs.first() else { continue };
            let Kind::Ore(i) = m.goods[og].kind else { continue };
            let o = &d.ores[i];
            let ty = &d.deposits[o.deposit];
            let (perm, rain) = water[i];
            let (lab, plant, mj, _) = mining(&ty.method, o.depth_m, perm, rain, d.world.g);
            r.labour = lab / 1000.0 * q;
            r.plant = plant / 1000.0 * q;
            r.ins.retain(|x| Some(x.0) != work);
            if let Some(w) = work {
                if mj > 0.0 {
                    r.ins.push((w, mj / 1000.0 * q));
                }
            }
        }
        let allowed = m.allowed(&ask.cap);
        let people: f64 = sites.sites.iter().map(|s| s.people).sum();
        // the area as one place: the world's sites at the area's totals
        let mut pooled = m.clone();
        let tot = |f: &dyn Fn(&crate::sites::Site) -> f64| sites.sites.iter().map(f).sum::<f64>();
        let hydro_unit = energy::hydro_mj_per_unit(&d);
        let _ = hydro_unit;
        for (k, s) in pooled.sites.iter_mut().enumerate() {
            let _ = k;
            match s.name.as_str() {
                "farmland" => s.cap = Some(tot(&|x| x.farm_ha)),
                "forest" => s.cap = Some(tot(&|x| x.forest_ha)),
                "falling water" => s.cap = Some(tot(&|x| x.fall_tm)),
                "wind" => s.cap = Some(tot(&|x| x.land_km2) * 1e6 * 1e-3),
                _ => {}
            }
        }
        // an isolated state makes only what its own ground holds: each element of the basket is tried
        // alone, and one the area cannot make at all is left out of the demand (and named)
        let mut basket = Vec::new();
        let mut cannot = Vec::new();
        for (sym, kg) in &ask.basket {
            let e = d.el.idx(sym);
            let Some((_, g)) = m.elements().into_iter().find(|x| x.0 == e) else {
                cannot.push(sym.clone());
                continue;
            };
            let mut one = vec![0.0; m.goods.len()];
            one[g] = kg * people;
            let (p, _, _, _) = sites_lp::menu_problem(&pooled, &allowed, &one);
            if p.cost.is_empty() || sites_lp::solve(&p).0.status != Status::Optimal {
                cannot.push(sym.clone());
            } else {
                basket.push((sym.clone(), *kg));
            }
        }
        let mut demand = vec![0.0; m.goods.len()];
        for (sym, kg) in &basket {
            let e = d.el.idx(sym);
            if let Some((_, g)) = m.elements().into_iter().find(|x| x.0 == e) {
                demand[g] += kg * people;
            }
        }
        let mut cand: BTreeSet<usize> = BTreeSet::new();
        let mut aspatial = Vec::new();
        let mut solve_pooled = |pm: &Menu, label: String, cand: &mut BTreeSet<usize>| -> Vec<usize> {
            let (mut p, goods, rows, _capped) = sites_lp::menu_problem(pm, &allowed, &demand);
            // each demanded good from abroad at 100 hours a kg (some thousand times what the area pays
            // for iron): a feasible start, and a knock-out that leaves an element unmakeable still
            // tells which rows stand in for the others
            for (k, &g) in goods.iter().enumerate() {
                if demand[g] > 0.0 {
                    p.cols.push(vec![(k, 1.0)]);
                    p.site_cols.push(Vec::new());
                    p.cost.push(100.0);
                }
            }
            // (a knock-out that stalls past 40,000 pivots is let go: it adds no candidates, and is counted)
            let (sol, _) = sites_lp::solve_limited(&p, Some(40_000));
            let mut active = Vec::new();
            if sol.status == Status::Optimal {
                for (k, &ri) in rows.iter().enumerate() {
                    if sol.x[k] > 1e-9 * people {
                        cand.insert(ri);
                        active.push(ri);
                    }
                }
            }
            if std::env::var("MATTER_SPARSE_TRACE").is_ok() {
                eprintln!("{label}: {:?}, {} pivots, {} x {}, {:.1} s", sol.status, sol.pivots, p.demand.len() + p.cap.len(), p.cost.len(), sol.secs);
            }
            let label = if sol.status == Status::Optimal { label } else { format!("{label} [{:?} after {} pivots]", sol.status, sol.pivots) };
            aspatial.push((label, sol.objective, sol.secs, active.len()));
            active
        };
        let first = solve_pooled(&pooled, "the area as one place".into(), &mut cand);
        // the inputs it used: each deposit type, and the world's sites
        let mut used_types: BTreeSet<usize> = BTreeSet::new();
        let mut used_world: BTreeSet<String> = BTreeSet::new();
        for &ri in &first {
            for &(s, _) in &m.rows[ri].sites {
                let name = &m.sites[s].name;
                if is_world_site(name) {
                    used_world.insert(name.clone());
                }
            }
            if m.rows[ri].class == "mine" {
                if let Kind::Ore(i) = m.goods[m.rows[ri].outs[0].0].kind {
                    used_types.insert(d.ores[i].deposit);
                }
            }
        }
        for name in used_world.clone() {
            let mut pm = pooled.clone();
            for s in pm.sites.iter_mut() {
                if s.name == name {
                    s.cap = Some(0.0);
                }
            }
            solve_pooled(&pm, format!("without {name}"), &mut cand);
        }
        for &ty in &used_types.clone() {
            let mut pm = pooled.clone();
            for (i, o) in d.ores.iter().enumerate() {
                if o.deposit == ty {
                    if let Some(&s) = pm.site_index.get(&o.name) {
                        pm.sites[s].cap = Some(0.0);
                    }
                    let _ = i;
                }
            }
            let active = solve_pooled(&pm, format!("without {}", d.deposits[ty].name), &mut cand);
            for ri in active {
                if m.rows[ri].class == "mine" {
                    if let Kind::Ore(i) = m.goods[m.rows[ri].outs[0].0].kind {
                        used_types.insert(d.ores[i].deposit);
                    }
                }
            }
        }
        // the site-bound rows: every row of an ore of a type any solve mined
        let ore_of_good = |g: usize| -> Option<usize> {
            match m.goods[g].kind {
                Kind::Ore(i) | Kind::Crushed(i) => Some(i),
                _ => None,
            }
        };
        let row_ore = |r: &crate::menu::Row| -> Option<usize> { r.ins.iter().chain(&r.outs).find_map(|x| ore_of_good(x.0)) };
        let mut bound: Vec<(usize, usize)> = Vec::new();
        for (ri, r) in m.rows.iter().enumerate() {
            if !allowed[ri] {
                continue;
            }
            if let Some(i) = row_ore(r) {
                if used_types.contains(&d.ores[i].deposit) {
                    bound.push((ri, ore_site[i]));
                }
            }
        }
        let footloose: Vec<usize> = cand.iter().copied().filter(|&ri| row_ore(&m.rows[ri]).is_none()).collect();
        // the goods: a site's copy of each good its rows touch
        let ns = sites.sites.len();
        let mut gidx: HashMap<(usize, usize), usize> = HashMap::new();
        let mut goods: Vec<(usize, usize)> = Vec::new();
        let mut cidx: HashMap<(usize, usize), usize> = HashMap::new();
        let mut caps: Vec<(usize, usize)> = Vec::new();
        let mut cap_val: Vec<f64> = Vec::new();
        let mut cols: Vec<Col> = Vec::new();
        let mut pcols: Vec<Vec<(usize, f64)>> = Vec::new();
        let mut scols: Vec<Vec<(usize, f64)>> = Vec::new();
        let mut cost: Vec<f64> = Vec::new();
        let site_cap = |ms: usize, s: usize| -> Option<f64> {
            let site = &sites.sites[s];
            match m.sites[ms].name.as_str() {
                "farmland" => Some(site.farm_ha),
                "forest" => Some(site.forest_ha),
                "falling water" => Some(site.fall_tm),
                "wind" => Some(site.land_km2 * 1e6 * 1e-3),
                _ => m.sites[ms].cap,
            }
        };
        let mut add_row = |ri: usize, s: usize, gidx: &mut HashMap<(usize, usize), usize>, goods: &mut Vec<(usize, usize)>, cidx: &mut HashMap<(usize, usize), usize>, caps: &mut Vec<(usize, usize)>, cap_val: &mut Vec<f64>| {
            let r = &m.rows[ri];
            let mut c: Vec<(usize, f64)> = Vec::new();
            for &(g, q) in &r.outs {
                let k = *gidx.entry((g, s)).or_insert_with(|| {
                    goods.push((g, s));
                    goods.len() - 1
                });
                c.push((k, q));
            }
            for &(g, q) in &r.ins {
                let k = *gidx.entry((g, s)).or_insert_with(|| {
                    goods.push((g, s));
                    goods.len() - 1
                });
                c.push((k, -q));
            }
            c.sort_by_key(|x| x.0);
            let mut merged: Vec<(usize, f64)> = Vec::new();
            for (k, q) in c {
                match merged.last_mut() {
                    Some(l) if l.0 == k => l.1 += q,
                    _ => merged.push((k, q)),
                }
            }
            merged.retain(|x| x.1 != 0.0);
            let mut sc = Vec::new();
            for &(ms, q) in &r.sites {
                if let Some(cv) = site_cap(ms, s) {
                    let key = (ms, if is_world_site(&m.sites[ms].name) { s } else { usize::MAX });
                    let k = *cidx.entry(key).or_insert_with(|| {
                        caps.push((ms, s));
                        cap_val.push(cv);
                        caps.len() - 1
                    });
                    sc.push((k, q));
                }
            }
            cols.push(Col::Row { row: ri, site: s });
            pcols.push(merged);
            scols.push(sc);
            cost.push(r.hours());
        };
        for &(ri, s) in &bound {
            add_row(ri, s, &mut gidx, &mut goods, &mut cidx, &mut caps, &mut cap_val);
        }
        for &ri in &footloose {
            for s in 0..ns {
                add_row(ri, s, &mut gidx, &mut goods, &mut cidx, &mut caps, &mut cap_val);
            }
        }
        // haulage: every material good but the ores, along every link, both ways, by its cheapest mode
        let haulable: BTreeSet<usize> = goods
            .iter()
            .map(|x| x.0)
            .filter(|&g| {
                let gd = &m.goods[g];
                !gd.is_energy() && !gd.is_free() && ore_of_good(g).is_none()
            })
            .collect();
        for (li, l) in sites.links.iter().enumerate() {
            let mut best = ask.haul.best(&l.course);
            if let Some(rc) = &l.rail {
                if let Some(h) = ask.haul.price(rc, Mode::Rail) {
                    if best.is_none_or(|b| h < b.1) {
                        best = Some((Mode::Rail, h));
                    }
                }
            }
            let Some((mode, h)) = best else { continue };
            for &g in &haulable {
                for (from, to) in [(l.a, l.b), (l.b, l.a)] {
                    // only between copies that exist: a good made or used at both ends
                    let (Some(&ka), Some(&kb)) = (gidx.get(&(g, from)), gidx.get(&(g, to))) else { continue };
                    cols.push(Col::Haul { good: g, from, to, link: li, mode, hours_t: h });
                    pcols.push(vec![(ka.min(kb), if ka < kb { -1.0 } else { 1.0 }), (ka.max(kb), if ka < kb { 1.0 } else { -1.0 })]);
                    scols.push(Vec::new());
                    cost.push(h / 1000.0);
                }
            }
        }
        // the demand at each site
        let mut dem = vec![0.0; goods.len()];
        for (sym, kg) in &basket {
            let e = d.el.idx(sym);
            if let Some((_, g)) = m.elements().into_iter().find(|x| x.0 == e) {
                for (s, site) in sites.sites.iter().enumerate() {
                    let k = match gidx.get(&(g, s)) {
                        Some(&k) => k,
                        None => {
                            goods.push((g, s));
                            gidx.insert((g, s), goods.len() - 1);
                            dem.push(0.0);
                            goods.len() - 1
                        }
                    };
                    dem[k] += kg * site.people;
                }
            }
        }
        // a supply from abroad at each site with a demand, at a hundred times the basket's mean hours a
        // kg as one place: dear enough that the programme never takes it while the area can make the
        // good, and a feasible start for the simplex (without it the first phase crawls through tens of
        // thousands of degenerate hauls)
        let whole_kg: f64 = dem.iter().sum::<f64>().max(1e-9);
        let abroad = 100.0 * sp_mean(&aspatial, whole_kg);
        for (k, &q) in dem.iter().enumerate() {
            if q > 0.0 {
                cols.push(Col::Abroad { good: goods[k].0, site: goods[k].1 });
                pcols.push(vec![(k, 1.0)]);
                scols.push(Vec::new());
                cost.push(abroad);
            }
        }
        let problem = Problem { cols: pcols, site_cols: scols, cost, demand: dem, cap: cap_val };
        Spatial { d, menu: m, ore_site, problem, cols, goods, caps, candidates: cand.len(), footloose: footloose.len(), secs_build: t0.elapsed().as_secs_f64(), aspatial, basket, cannot }
    }

    pub fn solve(&self) -> (lp::Solution, sites_lp::Report) {
        sites_lp::solve(&self.problem)
    }

    /// The books at a solution: every column's profit at the prices and rents, relative to its
    /// cost (the largest of any column, and of any column that runs).
    pub fn books(&self, sol: &lp::Solution) -> (f64, f64) {
        let mut worst: f64 = 0.0;
        let mut active: f64 = 0.0;
        for j in 0..self.cols.len() {
            let rev: f64 = self.problem.cols[j].iter().filter(|x| x.1 > 0.0).map(|&(k, q)| q * sol.prices[k]).sum();
            let inp: f64 = self.problem.cols[j].iter().filter(|x| x.1 < 0.0).map(|&(k, q)| -q * sol.prices[k]).sum();
            let rent: f64 = self.problem.site_cols[j].iter().map(|&(k, q)| q * sol.rents[k]).sum();
            let c = self.problem.cost[j] + inp + rent;
            let scale = c.abs().max(rev.abs()).max(1e-300);
            let profit = (rev - c) / scale;
            worst = worst.max(profit);
            if sol.x[j] > 0.0 {
                active = active.max(profit.abs());
            }
        }
        (worst, active)
    }
}
