//! Hauling by hand from physics (docs/designs/matter-haul.md at v0.6.0): lean ore hauls more than rich, a process with
//! more slag or more fuel hauls more, the solid part of a waste is what its rule says, every row with mass
//! has haul hours and none is NaN or below nought, the atoms are untouched, and with `p.era.hand` off the
//! menu is the menu. Every test plays on Earth's generic endowment with every era switch off but those named.

use std::borrow::Cow;
use std::sync::OnceLock;

use isostate_matter::era::{self, Before, Carry, EraCtx, EraSettings};
use isostate_matter::hauling::{self, Haul};
use isostate_matter::kinds;
use isostate_matter::menu::Kind;
use isostate_matter::principles::{self, Principles, Settings};
use isostate_matter::solve::Prices;
use isostate_matter::{history, inventions, Data, Menu};

struct Built {
    d: Data,
    m: Menu,
    pr: Principles,
    top: inventions::Top,
    br: Vec<Haul>,
    per_act: Vec<f64>,
}

fn built() -> &'static Built {
    static B: OnceLock<Built> = OnceLock::new();
    B.get_or_init(|| {
        let d = Data::earth();
        let (m, pr, top) = inventions::build(&d, &Settings::default());
        let br = hauling::breakdown(&m, &d, &pr);
        let per_main: Vec<f64> = br.iter().map(|h| h.hours()).collect();
        let per_act = hauling::per_activity(&m, &per_main);
        Built { d, m, pr, top, br, per_act }
    })
}

fn prices(b: &Built, step: &str) -> Prices {
    principles::prices(&b.m, &b.pr.settings, &principles::step(step))
}

const METHODS: [&str; 10] = ["froth flotation", "gravity separation", "magnetic separation", "high-intensity magnetic separation", "hand-sorting", "wash coal", "hand-pick coal",
    "gas plant", "gas plant with helium", "separate oil from water"];

#[test]
fn the_file_reads_and_names_real_kinds() {
    let h = hauling::handwork();
    assert!(!h.loose.is_empty(), "the loose deposits were not read (a key under a table?)");
    assert_eq!(h.put.len(), 5, "a putting lead for each band of depth");
    for k in &h.kind {
        assert!(kinds::by_name(&k.name).is_some(), "handwork.toml names no kind {}", k.name);
    }
    for n in &h.loose {
        assert!(built().d.deposits.iter().any(|t| t.name == *n), "handwork.toml names no deposit {n}");
    }
    let r = &h.rates;
    for (name, v) in [("fill", r.fill_h_t), ("wheel", r.wheel_h_tkm), ("put", r.put_h_tkm), ("hew", r.hew_coal_h_t), ("rock", r.rock_soft_h_t), ("lead", r.lead_m)] {
        assert!(v.is_finite() && v > 0.0, "{name}");
    }
    // the rule of hardness passes through its two sourced points
    assert!((h.break_h_t(r.rock_soft_mohs) - r.rock_soft_h_t).abs() < 1e-12 && (h.break_h_t(r.rock_hard_mohs) - r.rock_hard_h_t).abs() < 1e-12);
}

#[test]
fn no_nan_none_below_nought_and_every_row_with_mass_has_haul() {
    let b = built();
    let hh = hauling::haul_hours(&b.m, &b.d, &b.pr);
    assert_eq!(hh.len(), b.m.rows.len());
    let mut without = Vec::new();
    for (ri, r) in b.m.rows.iter().enumerate() {
        assert!(hh[ri].is_finite() && hh[ri] >= 0.0, "{}: {}", r.name, hh[ri]);
        assert!(b.br[ri].estimated_h >= 0.0 && b.br[ri].estimated_h <= b.br[ri].hours() * (1.0 + 1e-12), "{}", r.name);
        // a row with mass: some input or output with atoms that is not energy and not a fluid
        let mass = r.ins.iter().chain(&r.outs).any(|x| {
            let g = &b.m.goods[x.0];
            !g.is_energy() && !g.atoms.is_empty() && !hauling::is_fluid(&b.m, &b.d, x.0)
        });
        if mass && !(hh[ri] > 0.0) && r.out_of(r.main) > 0.0 {
            without.push(r.name.clone());
        }
    }
    assert!(without.is_empty(), "{} rows with mass and no haul, e.g. {:?}", without.len(), &without[..without.len().min(5)]);
    let lift = hauling::lift_mj(&b.m, &b.d, &b.pr);
    assert!(lift.iter().all(|x| x.is_finite() && *x >= 0.0));
}

#[test]
fn lean_ore_hauls_more_than_rich() {
    // for each deposit type's three grades in one band of depth, along each ore's own chain (mine, crush,
    // dressing by one method) and the best rows at the 1900 step for the rest: a kilogram of concentrate, and a
    // kilogram of the freed element where its best chain passes through the ore's minerals, hauls more the
    // leaner the ore (by its main valuable mineral's share of the rock)
    let b = built();
    let p = prices(b, "1900");
    let base = hauling::chain(&b.m, &b.per_act, &p, &p.best);
    let (mut conc_pairs, mut el_pairs) = (0, 0);
    for di in 0..b.d.deposits.len() {
        // a well's, a brine's and the sea's ore is pumped, a fluid: it hauls nothing at any grade
        if matches!(b.d.deposits[di].method.as_str(), "well" | "brine" | "sea") {
            continue;
        }
        let mut depths: Vec<f64> = b.d.ores.iter().filter(|o| o.deposit == di).map(|o| o.depth_m).collect();
        depths.sort_by(|a, c| a.partial_cmp(c).unwrap());
        depths.dedup();
        for depth in depths {
            let ores: Vec<usize> = (0..b.d.ores.len()).filter(|&i| b.d.ores[i].deposit == di && b.d.ores[i].depth_m == depth).collect();
            for method in METHODS {
                let chains: Vec<(f64, f64, Option<f64>)> = ores.iter().filter_map(|&o| {
                    let oc = hauling::ore_chain(&b.m, &b.d, o, method)?;
                    let h = hauling::along_ore(&b.m, &oc, &b.per_act, &p);
                    let el = oc.element.filter(|&e| (h[e] - base[e]).abs() > 1e-9 * base[e].abs().max(1e-300)).map(|e| h[e]);
                    Some((b.d.ores[o].minerals[0].1, h[oc.conc], el))
                }).collect();
                for x in &chains {
                    for y in &chains {
                        if x.0 < y.0 * (1.0 - 1e-9) {
                            assert!(x.1 > y.1, "{} at {depth} m by {method}: leaner ore ({:.4}) hauls {} a kg of concentrate, richer ({:.4}) {}", b.d.deposits[di].name, x.0, x.1, y.0, y.1);
                            conc_pairs += 1;
                            if let (Some(ex), Some(ey)) = (x.2, y.2) {
                                assert!(ex > ey, "{} at {depth} m by {method}: the freed element", b.d.deposits[di].name);
                                el_pairs += 1;
                            }
                        }
                    }
                }
            }
        }
    }
    println!("lean against rich: {conc_pairs} pairs of concentrate, {el_pairs} of the freed element");
    assert!(conc_pairs > 300 && el_pairs > 30, "too few pairs tested: {conc_pairs} of concentrate, {el_pairs} of the element");
}

/// A row's whole-chain haul for a unit of its main good, as if it were chosen, the rest at `h`.
fn row_chain(m: &Menu, ri: usize, h: &[f64], per_act: &[f64]) -> f64 {
    let r = &m.rows[ri];
    let mut c = per_act[ri];
    for &(i, a) in &r.ins {
        if i != r.main {
            c += a * h[i];
        }
    }
    c / (r.out_of(r.main) - r.in_of(r.main))
}

#[test]
fn more_slag_or_more_fuel_hauls_more() {
    let b = built();
    let p = prices(b, "1750");
    let h = hauling::chain(&b.m, &b.per_act, &p, &p.best);
    // in the menu: pairs of rows making one metal, of one kind, where one takes at least as much of every input
    // and throws away at least as much solid waste for each kilogram, and more of something hauled or burnt
    let kinds_of = kinds::of_menu(&b.m, &b.d, &b.pr);
    let metal_rows: Vec<usize> = (0..b.m.rows.len()).filter(|&r| b.m.goods[b.m.rows[r].main].element().is_some() && b.m.rows[r].out_of(b.m.rows[r].main) > b.m.rows[r].in_of(b.m.rows[r].main)).collect();
    let per_kg = |ri: usize, g: usize| b.m.rows[ri].in_of(g) / b.m.rows[ri].out_of(b.m.rows[ri].main);
    let waste_kg = |ri: usize| b.br[ri].t_waste;
    let mut pairs = 0;
    for &a in &metal_rows {
        for &c in &metal_rows {
            let (ra, rc) = (&b.m.rows[a], &b.m.rows[c]);
            if a == c || ra.main != rc.main || kinds_of[a] != kinds_of[c] {
                continue;
            }
            let dominates = rc.ins.iter().all(|x| per_kg(a, x.0) >= per_kg(c, x.0) * (1.0 - 1e-12)) && waste_kg(a) >= waste_kg(c) * (1.0 - 1e-12)
                && b.br[a].t_out >= b.br[c].t_out * (1.0 - 1e-12);
            let more = waste_kg(a) > waste_kg(c) * (1.0 + 1e-6) + 1e-12
                || ra.ins.iter().any(|x| h[x.0] > 0.0 && per_kg(a, x.0) > per_kg(c, x.0) * (1.0 + 1e-6) + 1e-12 && x.0 != ra.main);
            if dominates && more && b.br[a].rehandle == b.br[c].rehandle && b.br[a].lead_m == b.br[c].lead_m {
                assert!(row_chain(&b.m, a, &h, &b.per_act) > row_chain(&b.m, c, &h, &b.per_act), "{} hauls no more than {}", ra.name, rc.name);
                pairs += 1;
            }
        }
    }
    println!("more slag or fuel: {pairs} pairs of rows making one metal");
    assert!(pairs > 0, "no pair of rows making one metal where one takes more slag or fuel");
    // and one row made to throw away more slag, and to burn more fuel: a hot row that makes iron
    let ri = metal_rows.iter().copied().find(|&r| {
        let row = &b.m.rows[r];
        b.m.goods[row.main].name == "iron" && hauling::is_hot(&b.m, row) && row.ins.iter().any(|x| matches!(b.m.goods[x.0].kind, Kind::Heat(_)) && h[x.0] > 0.0)
    }).expect("a hot row making iron that burns a hauled fuel at 1750");
    let mut m2 = b.m.clone();
    let si = b.d.el.idx("Si");
    m2.rows[ri].waste.push(("slag, gas and losses".into(), { let mut w = vec![0.0; b.d.el.n()]; w[si] = 1.0; w }));
    let more_slag = hauling::breakdown(&m2, &b.d, &b.pr);
    assert!(more_slag[ri].hours() > b.br[ri].hours(), "more slag hauls no more");
    let mut m3 = b.m.clone();
    for x in m3.rows[ri].ins.iter_mut() {
        if matches!(b.m.goods[x.0].kind, Kind::Heat(_)) {
            x.1 *= 2.0;
        }
    }
    let per_act3 = hauling::per_activity(&m3, &hauling::haul_hours(&m3, &b.d, &b.pr));
    let h3 = hauling::chain(&m3, &per_act3, &p, &p.best);
    assert!(row_chain(&m3, ri, &h3, &per_act3) > row_chain(&b.m, ri, &h, &b.per_act), "more fuel hauls no more");
}

#[test]
fn the_solid_part_of_a_waste() {
    let b = built();
    let d = &b.d;
    // a dressing row: cold, its tailings all solid, the input less the output
    let r = b.m.rows.iter().find(|r| r.class == "concentrate" && r.name.starts_with("gravity separation of crushed porphyry copper")).unwrap();
    let kin: f64 = r.ins.iter().filter(|x| !b.m.goods[x.0].atoms.is_empty()).map(|x| x.1).sum();
    let kout: f64 = r.outs.iter().map(|x| x.1).sum();
    assert!(!hauling::is_hot(&b.m, r));
    assert!((hauling::solid_waste_kg(&b.m, d, r) - (kin - kout)).abs() < 1e-9, "tailings are input less output");
    // a furnace row: its flue gas leaves, only ash stays; the crate's fuels are dry and ash-free, so give one ash
    let fr = b.m.rows.iter().position(|r| r.class == "furnace" && r.name.starts_with("burn bituminous coal") && !r.waste.is_empty()).unwrap();
    let mut row = b.m.rows[fr].clone();
    assert!(hauling::is_hot(&b.m, &row));
    let gas: f64 = row.waste.iter().map(|w| d.el.mass_kg(&w.1)).sum();
    assert!(gas > 0.5 && hauling::solid_waste_kg(&b.m, d, &row) == 0.0, "the flue gas is not hauled");
    let (si, al) = (d.el.idx("Si"), d.el.idx("Al"));
    row.waste[0].1[si] += 0.001;
    row.waste[0].1[al] += 0.002;
    let ash = 0.001 * 0.0600843 + 0.002 * 0.101961 / 2.0; // SiO2 and half an Al2O3 a mole of Al, kg
    assert!((hauling::solid_waste_kg(&b.m, d, &row) - ash).abs() < 2e-7, "the ash stays as its oxides");
    // waste built into a structure is not hauled again
    let tr = b.m.rows.iter().find(|r| r.waste.iter().any(|w| w.0 == "built in")).unwrap();
    assert_eq!(hauling::solid_waste_kg(&b.m, d, tr), 0.0);
    // the fluids: air, water, a gas, a liquid acid, a brine's ore; not ore, coal or a metal
    let is = |name: &str| b.m.goods.iter().position(|g| g.name == name).map(|g| hauling::is_fluid(&b.m, d, g));
    assert_eq!(is("air"), Some(true));
    assert_eq!(is("water"), Some(true));
    assert_eq!(is("crude oil"), Some(true));
    assert_eq!(is("iron"), Some(false));
    assert_eq!(is("bituminous coal (dry and ash-free)"), Some(false));
}

#[test]
fn atoms_are_untouched_and_hand_off_is_the_menu() {
    let b = built();
    let n_el = b.d.el.n();
    let before: Vec<Vec<f64>> = b.m.rows.iter().map(|r| b.m.imbalance(r, n_el)).collect();
    let _ = hauling::breakdown(&b.m, &b.d, &b.pr);
    for (r, im) in b.m.rows.iter().zip(&before) {
        assert!(im.iter().all(|x| x.abs() < 1e-9), "{}: atoms", r.name);
    }
    // the hand switch builds the same menu, and off, the year's menu is the menu itself
    let mut s = Settings::default();
    s.set("era.hand", 1.0).unwrap();
    let (m_on, _, _) = inventions::build(&b.d, &s);
    assert_eq!(m_on.rows.len(), b.m.rows.len());
    assert!(m_on.rows.iter().zip(&b.m.rows).all(|(x, y)| x.name == y.name && x.ins == y.ins && x.outs == y.outs && x.labour.to_bits() == y.labour.to_bits()));
    let cap = history::capability(1800, &b.top);
    let before = Before::at_step(&b.m, &b.pr, &cap);
    let carry = Carry::default();
    let off = EraSettings::default();
    let cx = EraCtx { year: 1800, at_step: false, cap: &cap, d: &b.d, pr: &b.pr, s: &off, before: &before, carry: &carry };
    assert!(matches!(era::menu_at(&b.m, &cx), Cow::Borrowed(_)));
    // on, the hand pass changes hours only: atoms, inputs and outputs stay
    let on = EraSettings { hand: true, ..EraSettings::default() };
    let cx = EraCtx { s: &on, ..cx };
    let y = era::menu_at(&b.m, &cx);
    assert!(y.rows.iter().zip(&b.m.rows).all(|(x, z)| x.ins == z.ins && x.outs == z.outs && x.waste == z.waste));
}
