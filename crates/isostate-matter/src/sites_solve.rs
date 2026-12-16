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
//! **Which rows stand at every site.** The rows that can matter: stage 1's
//! cost recursion over the area as one place picks each good's cheapest row,
//! and each basket element's chain is traced back through the rows' inputs;
//! again with each of the world's inputs (the forest, the falling water) and
//! each family of deposits taken away in turn, so that the second-best ways
//! (coke where charcoal won) are kept too. Every row of those chains that is
//! not an ore's stands at every site, with that site's own forest, farmland,
//! falling water and wind; every row of an ore of a type a chain mined, or of
//! the fuels' and the basket's families, stands at its own site.
//!
//! **Haulage** moves what the ground gives (the outputs of the ores' rows past
//! the ore: concentrates, coal, limestone), what the world's sites give (wood)
//! and the basket's elements between linked sites, both ways, by the cheapest
//! mode allowed; the goods between stay where they are made. A supply from
//! abroad at a hundred times the area's mean hours a kg stands at each site
//! with a demand, both a start for the simplex (a crash basis) and a measure
//! of what the area cannot make.

use std::collections::{BTreeSet, HashMap};

use crate::capability::Capability;
use crate::crust;
use crate::deposits::Ore;
use crate::haul::{Haulage, Mode};
use crate::lp::{self, Problem};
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
/// method, the host rock's permeability and the rain: a pit to 300 m, a shaft below (`mining_to` at 300 m).
pub fn mining(method: &str, depth: f64, perm: f64, rain_mm: f64, g: f64) -> (f64, f64, f64, &'static str) {
    mining_to(method, depth, perm, rain_mm, g, 300.0)
}

/// As `mining`, with pits worked open down to `pit_to_m` and by shaft below it. One table: the hours a
/// tonne and the share of the depth the ore is lifted are stage 1's (`rules::mining`, which the history
/// run reads); this programme adds only its own two terms, each set against stage 1's numbers so:
///
/// - **water**: the water let in, t a t of ore, is permeability × the rain in metres × the depth in
///   hundreds of metres × 2 (a stated round number: a wet mine in limestone under 1.5 m of rain pumps 9 t a
///   t at 300 m, as the deep Cornish mines pumped ten and more), in place of stage 1's water of the deposit
///   type; it is lifted the whole depth, in pits and shafts alike;
/// - **stripping**: a pit moves a tonne of waste for each 50 m of depth on top of one, lifted with the ore
///   (stage 1's half the depth); stage 1's hours a tonne of ore are a pit's at the surface, where the ore
///   and its one tonne of waste are two tonnes moved, so they are scaled by the tonnes moved over two.
pub fn mining_to(method: &str, depth: f64, perm: f64, rain_mm: f64, g: f64, pit_to_m: f64) -> (f64, f64, f64, &'static str) {
    let water = perm * rain_mm / 1000.0 * depth / 100.0 * 2.0;
    let (lab, plant, lift) = crate::rules::mining(method, depth);
    let mj = |tonnes_lifted: f64, lift: f64, wet: bool| g * tonnes_lifted * depth * lift * 1000.0 / 1e6 + if wet { g * water * depth * 1000.0 / 1e6 } else { 0.0 };
    match method {
        "open_pit" | "quarry" if depth <= pit_to_m => {
            let strip = 1.0 + depth / 50.0;
            let moved = (1.0 + strip) / 2.0;
            (lab * moved, plant * moved, mj(1.0 + strip, lift, true), "pit")
        }
        "open_pit" | "quarry" | "underground" => {
            let (lab, plant, lift) = crate::rules::mining("underground", depth);
            (lab, plant, mj(1.0, lift, true), "shaft")
        }
        "placer" => (lab, plant, mj(1.0, lift, false), "placer"),
        "bog" => (lab, plant, mj(1.0, lift, false), "bog"),
        "well" => (lab, plant, mj(1.0, lift, false), "well"),
        "brine" => (lab, plant, mj(1.0, lift, false), "brine"),
        "sea" => (lab, plant, mj(1.0, lift, false), "sea"),
        _ => (lab, plant, mj(1.0, lift, false), "shaft"),
    }
}

/// The area's ores: each site's deposits within the deepest band, three grades each.
pub fn area_ores(d: &Data, sites: &Sites, ks: &[f64], deepest_band: usize) -> (Vec<Ore>, Vec<usize>, Vec<(f64, f64)>) {
    let mut ores = Vec::new();
    let mut site_of = Vec::new();
    let mut water = Vec::new();
    let metal_of = |e: &crate::sites_land::CellDeposit| e.xvol_t * ks[e.ty as usize] * d.world.abundance_factor(&d.deposits[e.ty as usize].element);
    // each type's largest deposit in the area: scraps under a ten-thousandth of it are left in the
    // ground (they add nothing a programme would take, and their capacities, ten orders of magnitude
    // below the largest, made the spatial programme's basis ill-conditioned at sixty sites)
    let mut largest = vec![0.0f64; d.deposits.len()];
    for site in &sites.sites {
        for e in site.deposits.iter().filter(|e| (e.band as usize) <= deepest_band) {
            largest[e.ty as usize] = largest[e.ty as usize].max(metal_of(e));
        }
    }
    for (s, site) in sites.sites.iter().enumerate() {
        let mut list: Vec<_> = site.deposits.iter().filter(|e| (e.band as usize) <= deepest_band).collect();
        list.sort_by_key(|e| (e.ty, e.band));
        for e in list {
            let ty = &d.deposits[e.ty as usize];
            if ty.share <= 0.0 {
                continue;
            }
            let metal = metal_of(e);
            if metal <= 1e-4 * largest[e.ty as usize] {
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
        // the deepest band kept: the caller's, or the deepest any of the capability's reaches touches, if shallower
        let band = ask.deepest_band.min(crate::reach::deepest_band(&ask.cap));
        let (ores, ore_site, water) = area_ores(base, sites, ks, band);
        d.ores = ores;
        let wanted: Vec<usize> = ask.basket.iter().map(|(s, _)| d.el.idx(s)).collect();
        let (mut m, _) = generate::top_down(&d, &wanted);
        if std::env::var("MATTER_SPARSE_TRACE").is_ok() {
            eprintln!("menu: {} ores, {} goods, {} rows, {:.1} s", d.ores.len(), m.goods.len(), m.rows.len(), t0.elapsed().as_secs_f64());
        }
        // mining by depth, in place of stage 1's rows for these ores; pits worked open to 300 m, or to the
        // era's pits where the reach is on (an open-pit band deeper than its era's pits is not worked: `allows`)
        let pit_to = if ask.cap.deepest_pit_m.is_finite() { ask.cap.deepest_pit_m } else { 300.0 };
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
            let (lab, plant, mj, _) = mining_to(&ty.method, o.depth_m, perm, rain, d.world.g, pit_to);
            // an oil well's care, as stage 1's row has it (rules::well_care)
            let lab = lab + crate::rules::well_care(&d, o);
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
        let _ = &pooled;
        // The candidates, by stage 1's cost recursion (the choice of technique: each good's cheapest
        // row at the prices it sets), not by the programme: each basket element's cheapest chain,
        // traced from the element back through each row's inputs, with everything allowed and again
        // with each of the world's inputs and each family of deposits taken away in turn, so that
        // the second-best ways (coke where charcoal won, one copper ore's chemistry where another's
        // did) are kept too. (The area as one place was first solved as a programme with
        // knock-outs; at thirty to sixty sites the sparse simplex lost its feasibility on those
        // programmes, made hematite from nothing, and stalled past 80,000 pivots on each knock-out.
        // The recursion takes milliseconds and cannot make anything from nothing.)
        let el_good = |sym: &str| m.elements().into_iter().find(|x| x.0 == d.el.idx(sym)).map(|x| x.1);
        let rent = vec![0.0; m.sites.len()];
        let chains = |al: &[bool]| -> (Vec<usize>, Vec<f64>) {
            let pr = crate::solve::recursion(&m, al, crate::solve::Joint::Whole, &rent, 20_000);
            let mut rows = BTreeSet::new();
            let mut seen = vec![false; m.goods.len()];
            let mut stack: Vec<usize> = ask.basket.iter().filter_map(|(s, _)| el_good(s)).collect();
            while let Some(g) = stack.pop() {
                if seen[g] {
                    continue;
                }
                seen[g] = true;
                if let Some(ri) = pr.best[g] {
                    rows.insert(ri);
                    for &(h, _) in &m.rows[ri].ins {
                        stack.push(h);
                    }
                }
            }
            let prices = ask.basket.iter().map(|(s, _)| el_good(s).map_or(f64::INFINITY, |g| pr.p[g])).collect();
            (rows.into_iter().collect(), prices)
        };
        let t_r = std::time::Instant::now();
        let (first, first_p) = chains(&allowed);
        let mut cand: BTreeSet<usize> = first.iter().copied().collect();
        let mut aspatial = Vec::new();
        let mut basket = Vec::new();
        let mut cannot = Vec::new();
        let mut whole_h = 0.0;
        for ((sym, kg), p) in ask.basket.iter().zip(&first_p) {
            if p.is_finite() {
                basket.push((sym.clone(), *kg));
                whole_h += p * kg * people;
            } else {
                cannot.push(sym.clone());
            }
        }
        aspatial.push(("the area as one place, by the recursion".to_string(), whole_h, t_r.elapsed().as_secs_f64(), first.len()));
        // the inputs the chains use: the world's sites, and the deposits' families
        let mut used_world: BTreeSet<String> = BTreeSet::new();
        let mut used_fams: BTreeSet<usize> = BTreeSet::new();
        let mut used_types: BTreeSet<usize> = BTreeSet::new();
        for &ri in &first {
            for &(s, _) in &m.rows[ri].sites {
                if is_world_site(&m.sites[s].name) {
                    used_world.insert(m.sites[s].name.clone());
                }
            }
            if m.rows[ri].class == "mine" {
                if let Kind::Ore(i) = m.goods[m.rows[ri].outs[0].0].kind {
                    used_fams.insert(crust::family(&d.deposits[d.ores[i].deposit]));
                    used_types.insert(d.ores[i].deposit);
                }
            }
        }
        let mut outs: Vec<(String, Vec<bool>)> = Vec::new();
        for name in &used_world {
            let mut al = allowed.clone();
            for (ri, r) in m.rows.iter().enumerate() {
                if r.sites.iter().any(|&(s, _)| &m.sites[s].name == name) {
                    al[ri] = false;
                }
            }
            outs.push((name.clone(), al));
        }
        for &f in &used_fams {
            let mut al = allowed.clone();
            for (ri, r) in m.rows.iter().enumerate() {
                if r.class == "mine" {
                    if let Kind::Ore(i) = m.goods[r.outs[0].0].kind {
                        if crust::family(&d.deposits[d.ores[i].deposit]) == f {
                            al[ri] = false;
                        }
                    }
                }
            }
            outs.push((crust::FAMILIES[f].0.to_string(), al));
        }
        for (name, al) in &outs {
            let t = std::time::Instant::now();
            let (rows, p) = chains(al);
            let h: f64 = basket.iter().zip(&p).map(|((_, kg), p)| p * kg * people).sum();
            for &ri in &rows {
                cand.insert(ri);
                if m.rows[ri].class == "mine" {
                    if let Kind::Ore(i) = m.goods[m.rows[ri].outs[0].0].kind {
                        used_types.insert(d.ores[i].deposit);
                    }
                }
            }
            aspatial.push((format!("without {name}"), h, t.elapsed().as_secs_f64(), rows.len()));
        }
        // the site-bound rows: every row of an ore of a type any chain mined
        let ore_of_good = |g: usize| -> Option<usize> {
            match m.goods[g].kind {
                Kind::Ore(i) | Kind::Crushed(i) => Some(i),
                _ => None,
            }
        };
        let row_ore = |r: &crate::menu::Row| -> Option<usize> { r.ins.iter().chain(&r.outs).find_map(|x| ore_of_good(x.0)) };
        // (the fuels', and the families of the basket's elements, whether the pooled solves mined them
        // or not)
        let mut keep_fams: BTreeSet<usize> = [0usize].into_iter().collect();
        for (sym, _) in &basket {
            if let Some(t) = d.deposits.iter().find(|t| &t.element == sym) {
                keep_fams.insert(crust::family(t));
            }
        }
        let mut bound: Vec<(usize, usize)> = Vec::new();
        for (ri, r) in m.rows.iter().enumerate() {
            if !allowed[ri] {
                continue;
            }
            if let Some(i) = row_ore(r) {
                let ty = d.ores[i].deposit;
                if used_types.contains(&ty) || keep_fams.contains(&crust::family(&d.deposits[ty])) {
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
            // a row that needs what its site has none of (forest in a desert) does not stand there: a
            // capacity of nought is a degenerate row of the programme and nothing else
            if r.sites.iter().any(|&(ms, q)| q > 0.0 && site_cap(ms, s).is_some_and(|c| c <= 0.0)) {
                return;
            }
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
        // what is hauled: what the ground gives (the outputs of the rows of the site-bound ores, past
        // the ore itself: the concentrates, coal, limestone), what the world's sites give (wood,
        // charcoal's wood), and the basket's elements. The goods between (a matte, a blister, a
        // slag) stay where they are made: a chain of works stands together. Hauling every good
        // both ways made the programme so degenerate that neither solver finished at thirty sites
        // (the sparse one 670,000 pivots, stage 1's dense one 40,000 in 220 s).
        let mut primary: BTreeSet<usize> = BTreeSet::new();
        for &(ri, _) in &bound {
            for &(g, _) in &m.rows[ri].outs {
                primary.insert(g);
            }
        }
        for (ri, r) in m.rows.iter().enumerate() {
            if allowed[ri] && r.sites.iter().any(|&(s, _)| is_world_site(&m.sites[s].name)) {
                for &(g, _) in &r.outs {
                    primary.insert(g);
                }
            }
        }
        for (sym, _) in &basket {
            if let Some(g) = el_good(sym) {
                primary.insert(g);
            }
        }
        let haulable: BTreeSet<usize> = goods
            .iter()
            .map(|x| x.0)
            .filter(|&g| {
                let gd = &m.goods[g];
                primary.contains(&g) && !gd.is_energy() && !gd.is_free() && ore_of_good(g).is_none()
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
        if std::env::var("MATTER_SPARSE_TRACE").is_ok() {
            let mut v: Vec<(f64, String)> = caps.iter().zip(&cap_val).map(|(&(ms, s), &c)| (c, format!("{} at S{s}", m.sites[ms].name))).collect();
            v.sort_by(|a, b| a.0.total_cmp(&b.0));
            eprintln!("caps: {} from {:?} to {:?}; demand total {:.3e}", v.len(), v.first(), v.last(), dem.iter().sum::<f64>());
            for x in v.iter().rev().take(5) {
                eprintln!("  cap {:.3e} {}", x.0, x.1);
            }
        }
        let problem = Problem { cols: pcols, site_cols: scols, cost, demand: dem, cap: cap_val };
        Spatial { d, menu: m, ore_site, problem, cols, goods, caps, candidates: cand.len(), footloose: footloose.len(), secs_build: t0.elapsed().as_secs_f64(), aspatial, basket, cannot }
    }

    pub fn solve(&self) -> (lp::Solution, sites_lp::Report) {
        if std::env::var("MATTER_DENSE").is_ok() {
            let sol = lp::solve(&self.problem);
            let rep = sites_lp::Report { rows: self.problem.demand.len() + self.problem.cap.len(), cols: self.problem.cost.len(), ..Default::default() };
            return (sol, rep);
        }
        sites_lp::solve(&self.problem)
    }

    /// The balance of every good at every site at a solution: the largest shortfall of what is made
    /// and hauled in against what is used, hauled out and bought, relative to the good's
    /// throughput there (nought if nothing anywhere comes from nothing).
    pub fn balance(&self, sol: &lp::Solution) -> f64 {
        let ng = self.problem.demand.len();
        let mut net = vec![0.0; ng];
        let mut thru = vec![0.0; ng];
        for (j, col) in self.problem.cols.iter().enumerate() {
            if sol.x[j] != 0.0 {
                for &(k, a) in col {
                    net[k] += a * sol.x[j];
                    thru[k] += (a * sol.x[j]).abs();
                }
            }
        }
        // (against a millionth of the whole demand at least: the solver lets a good no one buys run a
        // part in a thousand million of the whole demand short, to break ties, and such a crumb is
        // not a good from nothing)
        let floor = 1e-6 * self.problem.demand.iter().sum::<f64>();
        (0..ng).map(|k| (self.problem.demand[k] - net[k]).max(0.0) / thru[k].max(self.problem.demand[k]).max(floor).max(1e-300)).fold(0.0, f64::max)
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
