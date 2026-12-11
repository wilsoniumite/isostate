//! Needs to final demand: the game's needs (data/content.toml: food, warmth,
//! shelter, clothing, implements, table, wares; warmth is shown in the game as
//! fuel and light) as a basket a head a year by era, each met through templates.
//!
//! The basket is a stated stand-in, not history: round numbers of the right size
//! for a British head near each date (food in megacalories, a dwelling's floor
//! growing from 8 to 40 m2 a head, light from ten thousand lumen-hours a year to
//! forty million, carriage in tonne-kilometres by road, rail, sea and air). Stage 3
//! writes demand properly; what matters here is that each need reaches down
//! through templates to hours, so that a world's constants move its hours.

use crate::capability::Req;
use crate::menu::Menu;
use crate::principles::{build_hours, Ctx};
use crate::templates::STOREYS_MAX;

pub const NEEDS: [&str; 9] = ["food", "warmth", "light", "shelter", "clothing", "implements", "table", "wares", "carriage"];
pub const ERAS: [&str; 6] = ["1750", "1800", "1850", "1900", "1950", "2000"];

/// The basket of an era: (need, product key, quantity a head a year).
pub fn basket(era: &str) -> Vec<(&'static str, &'static str, f64)> {
    let i = ERAS.iter().position(|e| *e == era).unwrap_or(5);
    let pick = |v: [f64; 6]| v[i];
    let floor = pick([8.0, 9.0, 10.0, 12.0, 20.0, 40.0]);
    vec![
        ("food", "prod:food:cereal", pick([700.0, 700.0, 680.0, 650.0, 600.0, 550.0])),
        ("food", "prod:food:animal", pick([150.0, 150.0, 170.0, 250.0, 350.0, 450.0])),
        ("food", "prod:food:kept", pick([30.0, 30.0, 40.0, 60.0, 100.0, 150.0])),
        ("warmth", "prod:warmth", floor),
        ("light", "prod:light", pick([10.0, 15.0, 50.0, 300.0, 5000.0, 40000.0])),
        ("shelter", "prod:shelter", floor),
        ("clothing", "prod:clothing", 0.5),
        ("clothing", "prod:cloth", pick([3.0, 4.0, 8.0, 15.0, 25.0, 30.0])),
        ("implements", "prod:implement", pick([1.0, 1.0, 1.5, 2.0, 3.0, 5.0])),
        ("table", "prod:tableware", pick([1.0, 1.0, 1.5, 2.0, 3.0, 4.0])),
        ("wares", "prod:wares", pick([1.0, 2.0, 4.0, 10.0, 30.0, 60.0])),
        ("carriage", "prod:carriage:road", pick([50.0, 80.0, 150.0, 300.0, 1500.0, 3000.0])),
        ("carriage", "prod:carriage:rail", pick([0.0, 0.0, 300.0, 1500.0, 2000.0, 1500.0])),
        ("carriage", "prod:carriage:sea", pick([100.0, 150.0, 500.0, 2000.0, 4000.0, 8000.0])),
        ("carriage", "prod:carriage:air", pick([0.0, 0.0, 0.0, 0.0, 1.0, 30.0])),
    ]
}

/// Each need's full-chain hours a head a year at solved prices; infinite if some part cannot be had.
pub fn hours(m: &Menu, p: &[f64], era: &str) -> Vec<(&'static str, f64)> {
    let mut out: Vec<(&'static str, f64)> = NEEDS.iter().map(|n| (*n, 0.0)).collect();
    for (need, k, q) in basket(era) {
        if q <= 0.0 {
            continue;
        }
        let v = m.good(k).map(|g| p[g]).unwrap_or(f64::INFINITY) * q;
        if let Some(x) = out.iter_mut().find(|x| x.0 == need) {
            x.1 += v;
        }
    }
    out
}

pub fn write(c: &mut Ctx) {
    // shelter: a square metre of dwelling for a year, a sixtieth of a built square metre in a building of
    // any height (the solver chooses the storeys against the town's rent)
    let shelter = c.product("needs", "shelter".into(), "a square metre of dwelling for a year".into(), vec![]);
    for n in 1..=STOREYS_MAX {
        let Some(b) = c.good(&format!("prod:building:{n}")) else { continue };
        c.row("needs", shelter, vec![(b, 1.0 / 60.0)], 0.0, (0.05, 0.0), vec![], Req::default(), None, Some(b), format!("{n} storeys"));
    }
    // a household's table for a year (a kilogram's worth of plates, cups and spoons), and a kilogram of wares
    // (pots, pans, pails) for a year: material over its life in years, shaped at the material's hours
    let table = c.product("needs", "tableware".into(), "a year of a table's ware".into(), vec![]);
    for (k, life) in [("fired_clay", 1.0), ("porcelain", 3.0), ("pewter", 15.0), ("glass_potash", 1.0), ("glass", 1.5), ("stainless", 25.0), ("polyethylene", 3.0)] {
        let Some(mi) = c.p.mat_index.get(k).copied() else { continue };
        let m = c.p.mats[mi].clone();
        let (l, p) = build_hours(&m, 1.0 / life);
        c.row("needs", table, vec![(m.good, 1.0 / life)], 0.0, (l * 5.0, p), vec![], Req::default(), Some(mi), None, format!("{} ware", m.name));
    }
    let wares = c.product("needs", "wares".into(), "a year of a kilogram of household wares".into(), vec![]);
    let tin = c.good("el:Sn");
    for (k, life) in [("cast_iron", 20.0), ("wrought_iron", 15.0), ("copper", 30.0), ("brass", 30.0), ("steel_010", 5.0), ("aluminium", 20.0), ("stainless", 40.0),
        ("polyethylene", 5.0), ("fired_clay", 2.0)] {
        let Some(mi) = c.p.mat_index.get(k).copied() else { continue };
        let m = c.p.mats[mi].clone();
        let mut ins = vec![(m.good, 1.0 / life)];
        let mut name = format!("{} ware", m.name);
        if k == "steel_010" {
            // tinplate: mild steel sheet with a coat of tin, a hundredth of its weight
            if let Some(t) = tin {
                ins.push((t, 0.01 / life));
            }
            name = "tinplate ware".into();
        }
        let (l, p) = build_hours(&m, 1.0 / life);
        c.row("needs", wares, ins, 0.0, (l * 3.0, p), vec![], Req::default(), Some(mi), None, name);
    }
}
