//! Stage 4, computation: menus of every size from a thousand rows to a hundred
//! thousand, a final demand for each, and the pieces the timings need
//! (docs/designs/matter-core.md at v0.6.0, "Computation").
//!
//! A menu grows four ways, as the game's would: by the deposit types it knows
//! (stage 1's elements and processes), by the principles' templates (stage 2),
//! and by sites, a copy of the whole menu for each place on an island with
//! haulage between neighbouring places (`over_sites`). The sizes are a ladder
//! (`SIZES`); each is built afresh in its own process by `examples/bench.rs`, so
//! that its memory can be read alone.
//!
//! The island the bench is played on is the game's: 40,000 km2 of land (84 by
//! 120 cells of 2 km is 40,320) and 135,000 people, the settled start. Its
//! deposits' yearly capacities follow from the land (stage 1's endowment is the
//! land times the crustal abundance times a share, spread over a century), so
//! some fill and carry a rent, and some elements cannot be had on the island at
//! all: a supply from abroad stands at each demanded good at a hundred times the
//! island's own price (as stage 2s did), so that every programme is feasible and
//! says what the island cannot make.

use std::collections::HashMap;

use crate::capability::{Capability, Req};
use crate::menu::{Good, Kind, Menu, Row, Site};
use crate::solve::{self, Joint};
use crate::{deposits, generate, principles, Data, World};

/// The island's land, km2, and its people (the settled start's).
pub const ISLAND_KM2: f64 = 40_000.0;
pub const PEOPLE: f64 = 135_000.0;
/// A cart's hours a tonne-kilometre on a road (stage 2s's haulage: the core's carriage at 0.45 of open
/// ground, 0.347 h a tonne-km on open ground), and the distance between neighbouring sites, km.
pub const CART_H_TKM: f64 = 0.347 * 0.45;
pub const LINK_KM: f64 = 30.0;
/// The supply from abroad's price, as a multiple of the island's own (recursion's) price.
pub const ABROAD: f64 = 100.0;

/// The ladder of sizes: (name, deposit types kept (0 all), with the principles' templates, sites).
pub const SIZES: [(&str, usize, bool, usize); 8] = [
    ("s1-4types", 4, false, 1),
    ("s1-16types", 16, false, 1),
    ("s1-all", 0, false, 1),
    ("s1-all-x4", 0, false, 4),
    ("s2", 0, true, 1),
    ("s2-x2", 0, true, 2),
    ("s2-x5", 0, true, 5),
    ("s2-x10", 0, true, 10),
];

/// A built menu of one size and what it took.
pub struct Built {
    pub name: String,
    pub menu: Menu,
    pub data: Data,
    /// the seconds to generate the base menu and to lay it over the sites
    pub gen_s: f64,
    pub sites: usize,
    pub templates: bool,
}

/// The world of the bench: Earth's constants on the island's land.
pub fn island_world() -> World {
    World { land_km2: ISLAND_KM2, ..World::default() }
}

/// Build the menu of a size by name (see `SIZES`).
pub fn build(name: &str, world: &World) -> Built {
    let &(_, types, templates, sites) = SIZES.iter().find(|s| s.0 == name).unwrap_or_else(|| panic!("no size {name}"));
    let t = std::time::Instant::now();
    let mut d = Data::load(world.clone());
    if types > 0 {
        d.deposits.truncate(types);
        d.ores = deposits::ores(&d.deposits, &d.mins, &d.el, &d.world);
    }
    let m = if templates {
        principles::build(&d, &principles::Settings::default()).0
    } else {
        generate::bottom_up(&d).0
    };
    let m = if sites > 1 { over_sites(&m, sites) } else { m };
    Built { name: name.to_string(), menu: m, data: d, gen_s: t.elapsed().as_secs_f64(), sites, templates }
}

/// A small deterministic hash in [0, 1), for each site's share of each deposit.
pub fn unit_hash(a: u64, b: u64) -> f64 {
    let mut x = a.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ b.wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
    x ^= x >> 31;
    x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x ^= x >> 29;
    (x >> 11) as f64 / (1u64 << 53) as f64
}

/// Whether a good is carried between sites: a pure element, a material, or what grows (`nat:`). Ores,
/// concentrates and the chemistry between are worked where they stand; energy is used where it is made;
/// products (a metre of track, a megajoule of light) are where they are built. Stage 2s found that
/// carrying every good along every link left neither simplex able to finish.
pub fn carried(m: &Menu, key: &str, g: usize) -> bool {
    if m.goods[g].is_energy() || m.goods[g].is_free() {
        return false;
    }
    // (MATTER_BENCH_CARRY=elements carries the pure elements alone)
    if std::env::var("MATTER_BENCH_CARRY").map(|v| v == "elements").unwrap_or(false) {
        return m.goods[g].element().is_some();
    }
    key.starts_with("mat:") || key.starts_with("nat:") || m.goods[g].element().is_some()
}

/// The menu laid over `k` sites on a ring, each joined to the two on either side (one on either side
/// for fewer than five). Every good and every row is copied at each site; a capped site of the menu (a
/// deposit, the forest, falling water) is copied at each site with a share of its capacity, and is
/// missing at two sites in five, so the sites differ as places do; rows that need a missing deposit are
/// not written there. Each carried good has a row each way along each link at a cart's hours.
pub fn over_sites(m: &Menu, k: usize) -> Menu {
    let ng = m.goods.len();
    let mut out = Menu::default();
    let mut keys: Vec<String> = vec![String::new(); ng];
    for (key, &g) in &m.index {
        keys[g] = key.clone();
    }
    for s in 0..k {
        for g in 0..ng {
            let gd = &m.goods[g];
            out.add_good(format!("{}@{s}", keys[g]), Good { name: format!("{} @{s}", gd.name), kind: gd.kind.clone(), atoms: gd.atoms.clone() });
        }
    }
    // sites: (menu site, place) -> the copy, or None where the place has none of it
    let mut site_map: Vec<Vec<Option<usize>>> = vec![vec![None; m.sites.len()]; k];
    for s in 0..k {
        for (si, st) in m.sites.iter().enumerate() {
            let cap = match st.cap {
                Some(c) => {
                    let h = unit_hash(si as u64 + 1, s as u64 + 7);
                    if h < 0.4 {
                        continue;
                    }
                    // shares that sum to about the whole over the places that have it
                    Some(c * (h - 0.4) / 0.3 / k as f64)
                }
                None => None,
            };
            let i = out.sites.len();
            let name = format!("{} @{s}", st.name);
            out.sites.push(Site { name: name.clone(), cap, unit: st.unit });
            out.site_index.insert(name, i);
            site_map[s][si] = Some(i);
        }
    }
    for s in 0..k {
        let base = s * ng;
        'rows: for r in &m.rows {
            let mut sites = Vec::with_capacity(r.sites.len());
            for &(si, q) in &r.sites {
                match site_map[s][si] {
                    Some(i) => sites.push((i, q)),
                    None => continue 'rows,
                }
            }
            out.rows.push(Row {
                class: r.class,
                name: r.name.clone(),
                ins: r.ins.iter().map(|&(g, q)| (base + g, q)).collect(),
                outs: r.outs.iter().map(|&(g, q)| (base + g, q)).collect(),
                waste: Vec::new(),
                labour: r.labour,
                plant: r.plant,
                sites,
                req: r.req.clone(),
                main: base + r.main,
            });
        }
    }
    let links: Vec<(usize, usize)> = ring_links(k);
    let hours_kg = CART_H_TKM * LINK_KM / 1000.0;
    for g in 0..ng {
        if !carried(m, &keys[g], g) {
            continue;
        }
        for &(a, b) in &links {
            for (from, to) in [(a, b), (b, a)] {
                out.rows.push(Row {
                    class: "haul",
                    name: format!("carry {} from {from} to {to}", m.goods[g].name),
                    ins: vec![(from * ng + g, 1.0)],
                    outs: vec![(to * ng + g, 1.0)],
                    waste: Vec::new(),
                    labour: hours_kg * 0.7,
                    plant: hours_kg * 0.3,
                    sites: Vec::new(),
                    req: Req::default(),
                    main: to * ng + g,
                });
            }
        }
    }
    out
}

/// The links of a ring of `k` places: each to the next, and for five or more to the one after.
pub fn ring_links(k: usize) -> Vec<(usize, usize)> {
    let mut l = Vec::new();
    if k < 2 {
        return l;
    }
    for s in 0..k {
        let n = (s + 1) % k;
        if k > 2 || s == 0 {
            l.push((s.min(n), s.max(n)));
        }
        if k >= 5 {
            let n2 = (s + 2) % k;
            l.push((s.min(n2), s.max(n2)));
        }
    }
    l.sort();
    l.dedup();
    l
}

/// The island's final demand a year at a capability: 150 kg of iron, 3 of copper, 3 of lead, 2 of zinc
/// and 0.3 of tin a head (stage 2s's basket), with `every_element` a hundredth of a kilogram a head of
/// every other element the capability can free at all (a demand both simplexes fail on: see
/// docs/designs/matter-core.md at v0.6.0), and, where the menu has the principles' templates, the needs' basket of
/// the era (`needs::basket`). Spread over the sites by a share each (from the same hash). Returns the
/// demand by good.
pub fn demand(b: &Built, cap: &Capability, era: &str, every_element: bool) -> Vec<f64> {
    let m = &b.menu;
    let k = b.sites.max(1);
    let ng0 = m.goods.len() / k;
    let allowed = m.allowed(cap);
    let p = solve::recursion(m, &allowed, Joint::Whole, &vec![0.0; m.sites.len()], 20_000);
    let mut dem = vec![0.0; m.goods.len()];
    let shares: Vec<f64> = (0..k).map(|s| 0.5 + unit_hash(99, s as u64)).collect();
    let tot: f64 = shares.iter().sum();
    let main: HashMap<&str, f64> = [("Fe", 150.0), ("Cu", 3.0), ("Pb", 3.0), ("Zn", 2.0), ("Sn", 0.3)].into_iter().collect();
    let site_key = |key: &str, s: usize| if k > 1 { format!("{key}@{s}") } else { key.to_string() };
    for s in 0..k {
        let all: f64 = std::env::var("MATTER_BENCH_PEOPLE").ok().and_then(|v| v.parse().ok()).unwrap_or(PEOPLE);
        let people = all * shares[s] / tot;
        for (e, el) in b.data.el.list.iter().enumerate() {
            let key = format!("el:{}", el.sym);
            let _ = e;
            let q = match main.get(el.sym.as_str()) {
                Some(&q) => q,
                None if every_element => 0.01,
                None => continue,
            };
            if let Some(g) = m.good(&site_key(&key, s)) {
                if p.p[g].is_finite() {
                    dem[g] += people * q;
                }
            }
        }
        if b.templates && std::env::var("MATTER_BENCH_NO_NEEDS").is_err() {
            for (_, key, q) in crate::needs::basket(era) {
                if q > 0.0 {
                    if let Some(g) = m.good(&site_key(key, s)) {
                        if p.p[g].is_finite() {
                            dem[g] += people * q;
                        }
                    }
                }
            }
        }
    }
    let _ = ng0;
    dem
}

/// Capacities that cannot bind, lifted: every site that is not a deposit (farmland, forest, falling
/// water, wind, salt pans, whales: their capacities are the world's whole land in round shares, to 1e14
/// tonne-metres of falling water a year), and every deposit holding more than a thousand times the
/// island's whole demand by mass in a year. Left in, their size defeats the home-made simplexes'
/// absolute tolerances (both lose their feasibility on stage 1's full menu at 1e14 on the scaled
/// sides): itself a finding, the one stage 2s made. Returns the capacities lifted.
pub fn lift_caps(m: &mut Menu, dem: &[f64]) -> usize {
    let mass: f64 = dem.iter().enumerate().filter(|(g, _)| !m.goods[*g].atoms.is_empty()).map(|(_, q)| q).sum();
    let mut n = 0;
    for s in m.sites.iter_mut() {
        if let Some(c) = s.cap {
            if s.unit != "kg a year" || c > 1e3 * mass {
                s.cap = None;
                n += 1;
            }
        }
    }
    n
}

/// A supply from abroad at each demanded good, at `ABROAD` times the island's own price: a row with no
/// inputs (class "abroad"). Returns the rows added.
pub fn add_abroad(m: &mut Menu, cap: &Capability, dem: &[f64]) -> usize {
    let allowed = m.allowed(cap);
    let p = solve::recursion(m, &allowed, Joint::Whole, &vec![0.0; m.sites.len()], 20_000);
    let mut n = 0;
    for g in 0..m.goods.len() {
        if dem[g] > 0.0 && p.p[g].is_finite() {
            let h = (ABROAD * p.p[g]).max(1e-6);
            m.rows.push(Row { class: "abroad", name: format!("{} from abroad", m.goods[g].name), ins: vec![], outs: vec![(g, 1.0)], waste: Vec::new(),
                labour: h, plant: 0.0, sites: Vec::new(), req: Req::default(), main: g });
            n += 1;
        }
    }
    n
}

/// Next year's sides: each good's demand 2 per cent higher and moved by up to 5 per cent either way, and
/// each capped site's capacity 3 per cent lower (a year of depletion).
pub fn next_year(demand: &[f64], cap: &[f64], year: u64) -> (Vec<f64>, Vec<f64>) {
    // (MATTER_BENCH_JITTER sets the spread of demand, 0.1 by default, and a capacity's fall, 0.03)
    let jit: f64 = std::env::var("MATTER_BENCH_JITTER").ok().and_then(|v| v.parse().ok()).unwrap_or(0.1);
    let d = demand.iter().enumerate().map(|(i, &q)| q * 1.02 * (1.0 + jit * (unit_hash(i as u64, 1000 + year) - 0.5))).collect();
    let c = cap.iter().enumerate().map(|(k, &q)| q * (1.0 - 0.3 * jit * (0.5 + unit_hash(k as u64, 2000 + year)))).collect();
    (d, c)
}

/// The peak working set of this process, bytes (Windows; nought elsewhere).
pub fn peak_bytes() -> usize {
    #[cfg(windows)]
    {
        #[repr(C)]
        #[allow(non_snake_case)]
        struct Counters {
            cb: u32,
            PageFaultCount: u32,
            PeakWorkingSetSize: usize,
            WorkingSetSize: usize,
            QuotaPeakPagedPoolUsage: usize,
            QuotaPagedPoolUsage: usize,
            QuotaPeakNonPagedPoolUsage: usize,
            QuotaNonPagedPoolUsage: usize,
            PagefileUsage: usize,
            PeakPagefileUsage: usize,
        }
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn GetCurrentProcess() -> isize;
            fn K32GetProcessMemoryInfo(process: isize, counters: *mut Counters, cb: u32) -> i32;
        }
        let mut c = Counters { cb: std::mem::size_of::<Counters>() as u32, PageFaultCount: 0, PeakWorkingSetSize: 0, WorkingSetSize: 0,
            QuotaPeakPagedPoolUsage: 0, QuotaPagedPoolUsage: 0, QuotaPeakNonPagedPoolUsage: 0, QuotaNonPagedPoolUsage: 0, PagefileUsage: 0, PeakPagefileUsage: 0 };
        // SAFETY: the struct is PROCESS_MEMORY_COUNTERS as Windows lays it out, its size given; the
        // handle is the pseudo-handle of this process, which needs no closing
        let ok = unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), &mut c, c.cb) };
        if ok != 0 { c.PeakWorkingSetSize } else { 0 }
    }
    #[cfg(not(windows))]
    {
        0
    }
}

/// The goods of a kind, counted (for the size's line).
pub fn count_kinds(m: &Menu) -> (usize, usize) {
    let energy = m.goods.iter().filter(|g| matches!(g.kind, Kind::Heat(_) | Kind::Work | Kind::Electricity)).count();
    (m.goods.len(), energy)
}

/// One step's programme, built as `examples/bench.rs`'s `size` builds it, from its own copy of the menu
/// (so that rows from abroad are added once a step): the demand at the step (times `demand_times`), the
/// rows near their wall left out, the capacities that cannot bind lifted, a row from abroad at each
/// demanded good, and the programme solved. The textbook market reads it (docs/designs/matter-market.md at v0.6.0).
pub struct Step {
    pub name: String,
    /// the step's menu: the base menu less the rows near their wall, with its rows from abroad at the end
    pub menu: Menu,
    /// the menu's rows before the rows from abroad: a row index below it is the same row at every step
    pub base_rows: usize,
    pub problem: crate::lp::Problem,
    /// the programme's goods, rows and capped sites, by the menu's numbers
    pub goods: Vec<usize>,
    pub rows: Vec<usize>,
    pub capped: Vec<usize>,
    /// each column's main good, as a row of the problem's goods (`usize::MAX` if it is not among them)
    pub main: Vec<usize>,
    pub solution: crate::lp::Solution,
    /// the rows from abroad added
    pub abroad: usize,
}

/// Build a step's programme at a capability's step (`principles::step`'s names) and solve it.
pub fn step_programme(b: &Built, step: &str, demand_times: f64) -> Step {
    let cap = principles::step(step);
    let mut dem = demand(b, &cap, step, false);
    for q in dem.iter_mut() {
        *q *= demand_times;
    }
    let mut m = b.menu.clone();
    m.rows.retain(|r| principles::self_share(r) <= 0.9);
    let base_rows = m.rows.len();
    lift_caps(&mut m, &dem);
    let abroad = add_abroad(&mut m, &cap, &dem);
    let allowed = m.allowed(&cap);
    let (problem, goods, rows, capped) = crate::sites_lp::menu_problem(&m, &allowed, &dem);
    let (solution, _) = crate::sites_lp::solve_limited(&problem, None);
    let mut gpos = vec![usize::MAX; m.goods.len()];
    for (k, &g) in goods.iter().enumerate() {
        gpos[g] = k;
    }
    let main = rows.iter().map(|&ri| gpos[m.rows[ri].main]).collect();
    Step { name: step.to_string(), menu: m, base_rows, problem, goods, rows, capped, main, solution, abroad }
}
