//! Wheat on a hectare and in the game's mixed staple. The dates ask only
//! which rows meet their knowledge requirements. The optional trial
//! writes two worlds for the core to run with its own discoveries.
//!
//!     cargo run -p isostate-matter --example crops
//!     cargo run -p isostate-matter --example crops -- --out field.toml
//!     cargo run -p isostate-matter --example crops -- --out field.toml --service-out equipment.toml
//!     cargo run -p isostate-matter --example crops -- --trial runs/harvest

use isostate_matter::compile::{self, Matter};
use isostate_matter::crops::{self, Names, service, staple};
use isostate_matter::history;
use std::path::PathBuf;

const CONTENT: &str = include_str!("../../../data/content.toml");

fn main() -> Result<(), String> {
    const USAGE: &str = "usage: crops [--out FILE] [--service-out FILE] [--trial DIR]";
    let mut args = std::env::args_os().skip(1);
    let (mut out, mut service_out) = (None, None);
    let mut trial = None;
    while let Some(flag) = args.next() {
        let file = PathBuf::from(args.next().filter(|x| !x.to_string_lossy().starts_with("--")).ok_or(USAGE)?);
        match flag.to_str() {
            Some("--out") if out.is_none() => out = Some(file),
            Some("--service-out") if service_out.is_none() => service_out = Some(file),
            Some("--trial") if trial.is_none() => trial = Some(file),
            _ => return Err(USAGE.into()),
        }
    }
    if out.is_some() && out == service_out {
        return Err("give the field and the machinery bill different files".into());
    }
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
    let field = staple::field(&mx, &names, &rows, CONTENT)?;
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
    if service_out.is_some() || trial.is_some() {
        let bill = service::bill(&mx, &field, &compile::read_game(CONTENT)?)?;
        let area = field.unit(&field.method[1]).wheat_ha;
        println!("{} per wheat hectare, {:.9} for renewal and {:.9} equivalent for repairs. Together {:.9} per mixed staple.",
            bill.good, bill.renewal_units_ha, bill.repair_equivalent_units_ha, bill.units_ha() * area);
        if let Some(path) = service_out {
            std::fs::write(&path, bill.text()?).map_err(|e| format!("{}: {e}", path.display()))?;
        }
        if let Some(dir) = trial {
            trials(&dir, &field, &bill)?;
        }
    }
    if let Some(path) = out {
        std::fs::write(&path, field.text()?).map_err(|e| format!("{}: {e}", path.display()))?;
    }
    Ok(())
}

/// Paths in the two parameter files, like those of the compiled world,
/// are read from the repository root. Leave the source world untouched.
fn trials(dir: &std::path::Path, field: &staple::Field, bill: &service::Bill) -> Result<(), String> {
    use std::fs;
    let read = |file: &str| fs::read_to_string(format!("data/worlds/matter/{file}")).map_err(|e| format!("{file}: {e}"));
    let content = read("content.toml")?;
    let table = |s: &str| toml::from_str::<toml::Table>(s).map_err(|e| e.to_string());
    let world = table(&content)?;
    let sector = field.basket.sector.as_str();
    let alpha = world.get("sector").and_then(|v| v.as_array())
        .and_then(|rows| rows.iter().find(|r| r.get("name").and_then(|x| x.as_str()) == Some(sector)))
        .and_then(|r| r.get("alpha")).and_then(|v| v.as_float()).ok_or_else(|| format!("no land share for {sector}"))?;
    if world.get("improvement").and_then(|v| v.as_array()).is_some_and(|rows|
        rows.iter().any(|r| r.get("name").and_then(|x| x.as_str()) == Some("farm machinery"))) {
        return Err("this world already replaces farm machinery".into());
    }
    let mut params = table(&read("params.toml")?)?;
    params.insert("end_year".into(), 1900.into());
    for (name, line) in ["sickle", "reaper"].into_iter().zip(crops::trial::pair(field, bill, alpha)?) {
        let root = dir.join(name);
        let path = root.join("content.toml");
        let text = path.to_str().ok_or("the trial needs a path that TOML can write")?.replace('\\', "/");
        let tree = params.get_mut("tree").and_then(|v| v.as_table_mut()).ok_or("no tree in the compiled world")?;
        tree.insert("world".into(), text.into());
        let settings = toml::to_string(&params).map_err(|e| e.to_string())?;
        let body = content.clone() + &line.text()?;
        fs::create_dir_all(&root).map_err(|e| format!("{}: {e}", root.display()))?;
        fs::write(&path, body).map_err(|e| format!("{}: {e}", path.display()))?;
        fs::write(root.join("params.toml"), settings).map_err(|e| format!("{}: {e}", root.display()))?;
        println!("{name}: {}", root.display());
    }
    Ok(())
}
