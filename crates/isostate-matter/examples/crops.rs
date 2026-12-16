//! Wheat on a hectare and in the game's mixed staple. The dates ask only
//! which rows meet their knowledge requirements. No historical run.
//!
//!     cargo run -p isostate-matter --example crops
//!     cargo run -p isostate-matter --example crops -- --out field.toml

use isostate_matter::compile::Matter;
use isostate_matter::crops::{self, Names, staple};
use isostate_matter::history;
use std::path::PathBuf;

fn main() -> Result<(), String> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let out = match args.as_slice() {
        [] => None,
        [flag, file] if flag == "--out" => Some(PathBuf::from(file)),
        _ => return Err("usage: crops [--out FILE]".into()),
    };
    let mx = Matter::new();
    let names: Names = toml::from_str(crops::NAMES).map_err(|e| e.to_string())?;
    let rows = names.wheat(mx.m(), &mx.e.top)?;
    println!("Wheat rows meeting their own requirements, out of {}", rows.len());
    for y in [1750, 1828, 1831, 1842, 1915, 1917, 1960] {
        let cap = history::capability(y, &mx.e.top);
        println!("{y}  {}", rows.iter().filter(|r| r.known(&cap)).count());
    }
    println!("Direct quantities per hectare-year");
    println!("gross_kg seed_kg net_kg labour_h plant_h draught_MJ engine_MJ N_kg P_kg K_kg   operation   knowledge   machine");
    for r in &rows {
        for x in [r.gross_kg_ha, r.seed_kg_ha, r.net_kg_ha, r.labour_h_ha, r.plant_h_ha, r.draught_mj_ha, r.engine_mj_ha, r.n_kg_ha, r.p_kg_ha, r.k_kg_ha] {
            print!("{x:.2} ");
        }
        let keys = r.operation_keys.iter().chain(&r.yield_keys).cloned().collect::<Vec<_>>().join("+");
        println!("  {}   {}   {}", r.key, if keys.is_empty() { "none" } else { &keys }, r.machine.as_deref().unwrap_or("none"));
    }
    let field = staple::field(&mx, &names, &rows, include_str!("../../../data/content.toml"))?;
    let horse = &field.draught;
    println!("A horse supplies a MJ at {:.9} hours, {:.9} plant hours and {:.12} hectare-years of feed.",
        horse.labour_h_mj, horse.plant_h_mj, horse.feed_ha_mj);
    println!("Per food unit, {:.12} kg of wheat and its stand-ins. Other labour {:.12} h, other land {:.12} ha.",
        field.basket.wheat_kg, field.basket.other_labour_h, field.basket.other_land_ha);
    for c in &field.method {
        let b = field.unit(c);
        println!("{}  field {:.12} ha, feed {:.12} ha, wheat with draught {:.12} h, whole basket {:.12} h and {:.12} ha",
            c.method.key, b.wheat_ha, b.feed_ha, b.wheat_labour_h, b.labour_h, b.land_ha);
    }
    if let Some(path) = out {
        std::fs::write(&path, field.text()?).map_err(|e| format!("{}: {e}", path.display()))?;
    }
    Ok(())
}
