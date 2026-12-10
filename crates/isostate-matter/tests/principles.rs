//! Stage 2's invariants on the menu with materials and templates: atoms conserved, nothing failed,
//! every template writing rows, the same menu every time, the books balanced at the programme's prices,
//! and the walls found by the solver where the physics puts them.

use isostate_matter::lp::Status;
use isostate_matter::principles::{self, Settings};
use isostate_matter::solve;
use isostate_matter::{Data, Menu};

fn built() -> (Data, Menu, principles::Principles) {
    let d = Data::earth();
    let (m, pr) = principles::build(&d, &Settings::default());
    (d, m, pr)
}

#[test]
fn atoms_are_conserved_and_nothing_failed() {
    let (d, m, pr) = built();
    assert!(pr.failed.is_empty(), "failed: {:?}", pr.failed);
    let mut worst = 0.0f64;
    let mut name = String::new();
    for r in &m.rows {
        if m.from_nature(r) {
            assert!(matches!(r.class, "mine" | "forest" | "free" | "farm"), "{} brings atoms in", r.name);
            continue;
        }
        let x = m.imbalance(r, d.el.n()).iter().fold(0.0f64, |a, b| a.max(b.abs()));
        if x > worst {
            worst = x;
            name = r.name.clone();
        }
    }
    assert!(worst <= 1e-9, "row '{name}' loses or makes {worst:e} mol of some element");
}

#[test]
fn every_template_writes_rows() {
    let (_, _, pr) = built();
    for t in ["column", "pier", "tie", "cable", "beam", "arch", "anchorage", "bridge", "viaduct", "tower", "building", "warmth", "earthworks", "embankment", "cutting",
        "tunnel", "lock", "line", "boiler", "pipe", "vessel", "tool", "engine", "water", "wind", "light", "track", "road", "canal", "carriage", "ship", "aircraft",
        "needs", "crop", "cloth", "food", "explosive", "die", "blast furnace"] {
        let n = pr.info.values().filter(|i| i.template == t).count();
        assert!(n > 0, "template {t} wrote no rows");
    }
    assert!(pr.mats.len() >= 90, "{} materials", pr.mats.len());
}

#[test]
fn the_same_menu_every_time() {
    let (_, a, _) = built();
    let (_, b, _) = built();
    assert_eq!(a.rows.len(), b.rows.len());
    for (x, y) in a.rows.iter().zip(&b.rows) {
        assert_eq!(x.name, y.name);
        assert_eq!(x.ins.len(), y.ins.len());
        for (p, q) in x.ins.iter().zip(&y.ins) {
            assert_eq!(p.0, q.0);
            assert_eq!(p.1.to_bits(), q.1.to_bits());
        }
    }
}

/// A brick column's wall is rho g H / sigma = 1: the solver prices it below and not above, and the
/// wall halves when gravity doubles; the tapered pier has a price at any height.
#[test]
fn the_solver_finds_the_walls() {
    let s = Settings::default();
    let wall = |g: f64| {
        let mut d = Data::earth();
        d.world.g = g;
        let (m, pr) = principles::build(&d, &s);
        let cap = principles::step("1850");
        let p = principles::prices(&m, &s, &cap);
        let mi = pr.mat_index["brickwork_lime"];
        let rows: Vec<usize> = pr.info.iter().filter(|(_, i)| i.template == "column" && i.mat == Some(mi) && m.goods[i.product].name.contains(" 100 m")).map(|(r, _)| *r).collect();
        let a = principles::self_share(&m.rows[rows[0]]);
        let h = 100.0 / a;
        let rent = principles::rents(&m, &s);
        let price_at = |hh: f64| {
            let key = format!("prod:column:{}", hh);
            let gk = m.good(&key).unwrap();
            pr.info.iter().filter(|(_, i)| i.product == gk && i.mat == Some(mi)).map(|(r, _)| principles::unit_cost(&m, &m.rows[*r], &p.p, &rent)).fold(f64::INFINITY, f64::min)
        };
        (h, price_at(50.0), price_at(100.0), m.good("prod:pier:1204").map(|g| p.p[g]).unwrap())
    };
    let (h1, below, above, pier) = wall(9.81);
    assert!(h1 > 50.0 && h1 < 100.0, "brick's wall at {h1} m");
    assert!(below.is_finite() && !above.is_finite());
    assert!(pier.is_finite());
    let (h2, _, _, _) = wall(19.62);
    assert!((h1 / h2 - 2.0).abs() < 1e-9, "{h1} {h2}");
}

/// Dearer land, taller buildings.
#[test]
fn storeys_rise_with_rent() {
    let d = Data::earth();
    let mut s = Settings::default();
    let (m, _) = principles::build(&d, &s);
    let cap = principles::step("2000");
    let best = |s: &Settings| {
        let p = principles::prices(&m, s, &cap);
        (1..=150).map(|n| (n, m.good(&format!("prod:building:{n}")).map(|g| p.p[g]).unwrap())).fold((0, f64::INFINITY), |a, x| if x.1 < a.1 { x } else { a }).0
    };
    s.town_rent_h_m2 = 10.0;
    let low = best(&s);
    s.town_rent_h_m2 = 3000.0;
    let high = best(&s);
    assert!(high > 3 * low, "{low} storeys at 10 h/m2, {high} at 3,000");
}

/// The linear programme on the whole menu at 1750, a metre of 30 m viaduct wanted: optimal, the books
/// balanced, and no dearer than the recursion.
#[test]
fn the_books_balance_on_the_principles_menu() {
    let (_, m, _) = built();
    let s = Settings::default();
    let cap = principles::step("1750");
    let allowed = m.allowed(&cap);
    let g = m.good("prod:viaduct:30").unwrap();
    let mut demand = vec![0.0; m.goods.len()];
    demand[g] = 1.0;
    let (sol, rows) = solve::activity(&m, &allowed, &demand, true);
    assert_eq!(sol.status, Status::Optimal);
    let (pmax, active) = solve::books(&m, &allowed, &sol.prices, &sol.rents, &sol.x, &rows);
    assert!(pmax < 1e-7 && active < 1e-7, "books {pmax:e} {active:e}");
    let p = principles::prices(&m, &s, &cap);
    assert!(sol.objective <= p.p[g] * (1.0 + 1e-6), "{} {}", sol.objective, p.p[g]);
}
