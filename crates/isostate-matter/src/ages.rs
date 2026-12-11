//! The metal ages: full-chain hours per kilogram of each element at each step of
//! a ladder of capabilities, the step at which each first becomes possible, and
//! history's dates and prices beside them as a ruler.

use crate::capability::Capability;
use crate::csv::Table;
use crate::menu::Menu;
use crate::solve::{self, Joint};
use crate::Data;

/// The ladder: the hottest furnace from 800 to 2000 C with the oldest crafts only, then the
/// keys the brief names one by one at 2000 C (condensers; the nineteenth century's chemistry, which
/// the brief does not name but without which no acid or soda exists; electricity; flotation; the
/// Bayer process; the Kroll process with the twentieth century's other separations), then the arc's
/// 3000 C.
pub fn ladder() -> Vec<Capability> {
    let mut out = Vec::new();
    for t in [800.0, 1000.0, 1200.0, 1400.0, 1600.0, 1800.0, 2000.0] {
        out.push(Capability::ancient(t).named(&format!("{t:.0} C")));
    }
    let mut c = Capability::ancient(2000.0).with("condenser").named("+ condensers");
    out.push(c.clone());
    for k in ["acids", "alkali", "coking", "steam_engine", "hot_blast", "parkes", "metallothermy", "fractional_crystallisation", "converter", "pgm_refining", "refinery", "solvay", "contact_acid"] {
        c = c.with(k);
    }
    c = c.named("+ chemistry");
    out.push(c.clone());
    c = c.with("electricity").with("turbine").with("magnetic_separation").named("+ electricity");
    c.engine_eff = 0.25;
    out.push(c.clone());
    c = c.with("flotation").named("+ flotation");
    out.push(c.clone());
    c = c.with("bayer").named("+ Bayer");
    out.push(c.clone());
    for k in ["kroll", "cyanide", "cryogenics", "chlorination", "hydrogen_reduction", "solvent_extraction", "haber"] {
        c = c.with(k);
    }
    c = c.named("+ Kroll");
    c.engine_eff = 0.38;
    out.push(c.clone());
    let mut all = c.clone().named("arc, 3000 C");
    all.hottest_c = 3000.0;
    out.push(all);
    out
}

/// Everything at 2000 C but one key: what each key the brief names is worth on its own.
pub fn without_one() -> Vec<Capability> {
    let mut full = Capability::all();
    full.hottest_c = 2000.0;
    ["electricity", "condenser", "flotation", "bayer", "kroll"].iter().map(|k| full.clone().without(k).named(&format!("all but {k}"))).collect()
}

pub fn history(d: &Data) -> Vec<(usize, i32)> {
    let t = Table::parse(include_str!("../data/history.csv"));
    t.rows.iter().map(|r| (d.el.idx(t.get(r, "sym")), t.num(r, "year").unwrap() as i32)).collect()
}

pub fn prices(d: &Data) -> Vec<(usize, f64, f64)> {
    let t = Table::parse(include_str!("../data/prices.csv"));
    t.rows.iter().map(|r| (d.el.idx(t.get(r, "sym")), t.num(r, "p1750").unwrap(), t.num(r, "p1900").unwrap())).collect()
}

pub struct Ages {
    pub steps: Vec<Capability>,
    /// (element, its good)
    pub elements: Vec<(usize, usize)>,
    /// hours per kg, element by step (infinite where it cannot be made)
    pub hours: Vec<Vec<f64>>,
    pub sweeps: Vec<usize>,
    pub converged: Vec<bool>,
}

impl Ages {
    pub fn first(&self, i: usize) -> Option<usize> {
        self.hours[i].iter().position(|h| h.is_finite())
    }
}

pub fn run(m: &Menu, steps: Vec<Capability>) -> Ages {
    let mut elements = m.elements();
    elements.sort();
    let rent = vec![0.0; m.sites.len()];
    let mut hours = vec![vec![f64::INFINITY; steps.len()]; elements.len()];
    let mut sweeps = Vec::new();
    let mut converged = Vec::new();
    for (s, cap) in steps.iter().enumerate() {
        let allowed = m.allowed(cap);
        let p = solve::recursion(m, &allowed, Joint::Whole, &rent, 20_000);
        sweeps.push(p.sweeps);
        converged.push(p.converged);
        for (i, &(_, g)) in elements.iter().enumerate() {
            hours[i][s] = p.p[g];
        }
    }
    Ages { steps, elements, hours, sweeps, converged }
}

/// Spearman's rank correlation of two lists (average ranks for ties).
pub fn spearman(a: &[f64], b: &[f64]) -> f64 {
    fn ranks(v: &[f64]) -> Vec<f64> {
        let mut idx: Vec<usize> = (0..v.len()).collect();
        idx.sort_by(|&i, &j| v[i].partial_cmp(&v[j]).unwrap());
        let mut r = vec![0.0; v.len()];
        let mut i = 0;
        while i < idx.len() {
            let mut j = i;
            while j + 1 < idx.len() && v[idx[j + 1]] == v[idx[i]] {
                j += 1;
            }
            let avg = (i + j) as f64 / 2.0 + 1.0;
            for k in i..=j {
                r[idx[k]] = avg;
            }
            i = j + 1;
        }
        r
    }
    let (ra, rb) = (ranks(a), ranks(b));
    let n = a.len() as f64;
    let ma = ra.iter().sum::<f64>() / n;
    let mb = rb.iter().sum::<f64>() / n;
    let cov: f64 = ra.iter().zip(&rb).map(|(x, y)| (x - ma) * (y - mb)).sum();
    let va: f64 = ra.iter().map(|x| (x - ma).powi(2)).sum();
    let vb: f64 = rb.iter().map(|y| (y - mb).powi(2)).sum();
    cov / (va * vb).sqrt()
}
