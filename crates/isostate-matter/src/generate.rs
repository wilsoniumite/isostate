//! The menu, generated two ways.
//!
//! Bottom-up: every row the rules allow. The energy rows, the mines, crushing and
//! concentration are written first; then every rule runs on every good, and on
//! every good a rule makes, until no rule makes a new good; the furnaces last, for
//! every fuel there is.
//!
//! Top-down: only what is reachable from a set of wanted elements. The rules run
//! only on goods holding an element in a working set, which starts as the wanted
//! elements and grows by the elements of every input that no row yet makes, until
//! it stops growing; then every row that does not lead, through its outputs, to a
//! wanted element (or to an input of one that does) is dropped.

use std::time::Instant;

use crate::menu::{Kind, Menu};
use crate::rules::{self, Builder};
use crate::{chem, industry, Data};

pub struct Stats {
    pub goods: usize,
    pub rows: usize,
    pub secs: f64,
    /// a rough count of the bytes the menu holds
    pub bytes: usize,
    pub passes: usize,
}

pub fn bytes(m: &Menu) -> usize {
    let mut b = 0;
    for g in &m.goods {
        b += 64 + g.name.len() + g.atoms.len() * 8;
    }
    for r in &m.rows {
        b += 160 + r.name.len() + (r.ins.len() + r.outs.len() + r.sites.len()) * 16 + r.waste.iter().map(|w| w.0.len() + w.1.len() * 8).sum::<usize>();
    }
    b
}

fn run_rules(b: &mut Builder) -> usize {
    let mut passes = 0;
    let mut done = 0;
    loop {
        let todo: Vec<usize> = (done..b.m.goods.len()).collect();
        if todo.is_empty() {
            break;
        }
        done = b.m.goods.len();
        passes += 1;
        for g in todo {
            if !b.in_scope(g) {
                continue;
            }
            rules::open_rows(b, g);
            rules::reduce_rows(b, g);
            chem::refine_rows(b, g);
            chem::leach_rows(b, g);
            chem::alkali_rows(b, g);
            chem::chlorinate_rows(b, g);
            chem::halide_rows(b, g);
            chem::hydrogen_rows(b, g);
            chem::metallothermic_rows(b, g);
            chem::electro_rows(b, g);
            chem::cement_rows(b, g);
            chem::matte_rows(b, g);
            chem::precious_rows(b, g);
            chem::purify_rows(b, g);
            chem::salts_rows(b, g);
            industry::phosphate_rows(b, g);
        }
    }
    passes
}

fn build(d: &Data, only: Option<Vec<bool>>) -> (Menu, usize) {
    let mut b = Builder::new(d);
    b.only = only;
    rules::energy_rows(&mut b);
    rules::fuel_rows(&mut b);
    rules::mine_rows(&mut b);
    rules::crush_rows(&mut b);
    rules::concentrate_rows(&mut b);
    industry::fuel_split_rows(&mut b);
    industry::named_rows(&mut b);
    industry::air_rows(&mut b);
    let passes = run_rules(&mut b);
    rules::furnace_rows(&mut b);
    (b.m, passes)
}

/// Every row the rules allow.
pub fn bottom_up(d: &Data) -> (Menu, Stats) {
    let t = Instant::now();
    let (m, passes) = build(d, None);
    let s = Stats { goods: m.goods.len(), rows: m.rows.len(), secs: t.elapsed().as_secs_f64(), bytes: bytes(&m), passes };
    (m, s)
}

/// Only what is reachable from the wanted elements (see the module's head).
pub fn top_down(d: &Data, wanted: &[usize]) -> (Menu, Stats) {
    let t = Instant::now();
    let n = d.el.n();
    let mut keep = vec![false; n];
    for &e in wanted {
        keep[e] = true;
    }
    // the fuels and the reductants every furnace and reduction needs
    for s in ["C", "H", "O", "N"] {
        keep[d.el.idx(s)] = true;
    }
    let mut passes = 0;
    let m = loop {
        let (m, p) = build(d, Some(keep.clone()));
        passes += p;
        let made: Vec<bool> = {
            let mut v = vec![false; m.goods.len()];
            for r in &m.rows {
                for o in &r.outs {
                    v[o.0] = true;
                }
            }
            v
        };
        let mut grew = false;
        for r in &m.rows {
            for &(g, _) in &r.ins {
                if made[g] || m.goods[g].is_energy() {
                    continue;
                }
                for (e, a) in m.goods[g].atoms.iter().enumerate() {
                    if *a > 0.0 && !keep[e] && !crate::thermo::is_anion_element(&d.el.list[e].sym) {
                        keep[e] = true;
                        grew = true;
                    }
                }
            }
        }
        if !grew {
            break m;
        }
    };
    let m = prune(&m, wanted);
    let s = Stats { goods: m.goods.len(), rows: m.rows.len(), secs: t.elapsed().as_secs_f64(), bytes: bytes(&m), passes };
    (m, s)
}

/// Keep only the rows from which a wanted element can be reached: a row is kept if it makes a
/// wanted element or an input of a kept row. Goods no kept row touches are dropped.
pub fn prune(m: &Menu, wanted: &[usize]) -> Menu {
    let mut need = vec![false; m.goods.len()];
    for (i, g) in m.goods.iter().enumerate() {
        if g.element().is_some_and(|e| wanted.contains(&e)) || g.is_energy() || g.is_free() {
            need[i] = true;
        }
    }
    let mut keep_row = vec![false; m.rows.len()];
    loop {
        let mut changed = false;
        for (ri, r) in m.rows.iter().enumerate() {
            if keep_row[ri] || !r.outs.iter().any(|o| need[o.0]) {
                continue;
            }
            keep_row[ri] = true;
            changed = true;
            for &(g, _) in &r.ins {
                if !need[g] {
                    need[g] = true;
                }
            }
        }
        if !changed {
            break;
        }
    }
    let mut used = vec![false; m.goods.len()];
    for (ri, r) in m.rows.iter().enumerate() {
        if keep_row[ri] {
            for x in r.ins.iter().chain(&r.outs) {
                used[x.0] = true;
            }
        }
    }
    let mut map = vec![usize::MAX; m.goods.len()];
    let mut out = Menu::default();
    let mut keys = vec![String::new(); m.goods.len()];
    for (k, v) in &m.index {
        keys[*v] = k.clone();
    }
    for (i, g) in m.goods.iter().enumerate() {
        if used[i] {
            let key = keys[i].clone();
            map[i] = out.add_good(key, g.clone()).0;
        }
    }
    out.sites = m.sites.clone();
    out.site_index = m.site_index.clone();
    for (ri, r) in m.rows.iter().enumerate() {
        if keep_row[ri] {
            let mut r2 = r.clone();
            for x in r2.ins.iter_mut().chain(r2.outs.iter_mut()) {
                x.0 = map[x.0];
            }
            r2.main = map[r2.main];
            if r2.main == usize::MAX {
                r2.main = r2.outs[0].0;
            }
            out.rows.push(r2);
        }
    }
    out
}

/// The goods a menu has that are fuels a furnace burns (for reports).
pub fn is_ore(m: &Menu, g: usize) -> bool {
    matches!(m.goods[g].kind, Kind::Ore(_))
}
