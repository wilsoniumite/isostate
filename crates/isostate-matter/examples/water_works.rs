//! A water site for the edge-tool works. Hold the opening, other works,
//! materials and task shares fixed to separate the site and hours effects.
//! Run at the repository root. An alternative base can be, for instance,
//! either params.toml from the wheat comparison. Run each world to 1900.
//!
//!     cargo run -p isostate-matter --example water_works -- --trial runs/water
//!     cargo run -p isostate-matter --example water_works -- --trial runs/both --base runs/harvest/reaper/params.toml

use isostate_matter::compile;
use std::path::PathBuf;

#[path = "common/trials.rs"]
mod trials;

const METHOD: &str = "edge_tool_works";

// US Commissioner of Labor, Hand and Machine Labor (1898), unit 262.
// Vol I pp. 42–43 and 230, vol II pp. 1000–1001. American grass scythes
// in 1835. Five dozen reduced to one. The 19 workers' combined time for
// a dozen includes packing and oversight. Four operations used water.
// https://fraser.stlouisfed.org/files/docs/publications/dol/ar_laborcomm/ar_laborcomm_1898_vol1.pdf#page=230
// https://fraser.stlouisfed.org/files/docs/publications/dol/ar_laborcomm/ar_laborcomm_1898_vol2.pdf#page=578
const HOURS_PER_DOZEN: f64 = 20.0 + 24.0 / 60.0;

// No mass in the return. Estimate 1 kg for a 42-inch (106.68 cm) blade.
// Myrdal (2005), pp. 11–14, figures 4, 5 and 7. Swedish examples of
// similar length from around 1900 cluster near 1 kg. Try 700 g too,
// from the lighter long blades in the farm collection. Both are proxies
// for the island's mix of tools. The game's unit is a weight of metal.
// https://www.su.se/download/18.11777a0b1993704a0586b52/1758028100524/MyrdalJ15J15_myrdal.pdf#page=7
const MASSES: [(&str, f64); 2] = [("kilogram", 1.0), ("light", 0.70)];

/// Interpret the game's site rating as gross water power at K0.
/// Reserve that water once, with the original plant and no other drive.
fn comparisons(world: &toml::Table) -> Result<Vec<(&'static str, String)>, String> {
    let game = compile::read_game(include_str!("../../../data/content.toml"))?;
    let method = game.methods.iter().find(|m| m.name == METHOD).ok_or("no edge-tool works in the game")?;
    let kg = game.unit_kg(&method.output).ok_or("no unit mass for the edge-tool output")?;
    let mut rows = world.get("method").and_then(|v| v.as_array()).ok_or("no methods in the base")?
        .iter().filter(|row| row.get("name").and_then(|v| v.as_str()) == Some(METHOD));
    let row = rows.next().ok_or("no edge-tool works in the base")?;
    // Only the compiled hand card has the steel input on its own. Do
    // not silently replace a later workshop which buys a drive or fuel.
    if rows.next().is_some() || row.get("require_site").is_some() || row.get("site").is_some()
        || row.get("A0").is_some() || row.get("K0").is_some() || row.get("output").is_some()
        || row.get("heat").and_then(|v| v.as_float()) != Some(0.0)
        || !row.get("inputs").and_then(|v| v.as_table()).is_some_and(|t| t.len() == 1 && t.contains_key("steel"))
        || !row.get("labor").and_then(|v| v.as_float()).is_some_and(|v| v.is_finite() && v > 0.0)
    {
        return Err("expected one unpowered edge-tool card from the compiled world".into());
    }
    let site = format!("\n# Water trial through 1900. Use the existing power site at K0.\n[[method]]\nname = \"{METHOD}\"\nrequire_site = true\n");
    let mut trials = vec![("old", String::new()), ("site", site.clone())];
    for (name, mass) in MASSES {
        let rate = HOURS_PER_DOZEN / (12.0 * mass);
        let hours = kg * rate;
        let labor = compile::labour_at_usual_size(hours, method.a0);
        let note = format!("# US Labor, unit 262 (1835). Assumed {mass} kg a piece, {rate:.4} hours/kg, {hours:.4} hours per {kg} kg.");
        trials.push((name, format!("{site}{note}\nlabor = {labor}\n")));
    }
    Ok(trials)
}

fn main() -> Result<(), String> {
    const USAGE: &str = "usage: water_works --trial DIR [--base PARAMS]";
    let mut args = std::env::args_os().skip(1);
    let (mut dir, mut base) = (None, None);
    while let Some(flag) = args.next() {
        let file = PathBuf::from(args.next().ok_or(USAGE)?);
        if flag == "--trial" && dir.is_none() {
            dir = Some(file);
        } else if flag == "--base" && base.is_none() {
            base = Some(file);
        } else {
            return Err(USAGE.into());
        }
    }
    let dir = dir.ok_or(USAGE)?;
    let base = trials::Frozen::read(&base.unwrap_or_else(|| "data/worlds/matter/params.toml".into()))?;
    for (name, change) in comparisons(&base.world)? {
        base.write(&dir, name, &change)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_site_and_two_mass_estimates_leave_the_other_cards_alone() {
        let mut world = toml::from_str::<toml::Table>(include_str!("../../../data/worlds/matter/content.toml")).unwrap();
        let runs = comparisons(&world).unwrap();
        assert_eq!(runs.len(), 4);
        assert!(runs[0].1.is_empty());
        for ((_, text), expected) in runs.iter().skip(1).zip([None, Some(12.342), Some(12.342 / 0.70)]) {
            let change = toml::from_str::<toml::Table>(text).unwrap();
            assert_eq!(change.len(), 1);
            let rows = change["method"].as_array().unwrap();
            assert_eq!(rows.len(), 1);
            let row = rows[0].as_table().unwrap();
            assert_eq!(row["name"].as_str(), Some(METHOD));
            assert_eq!(row["require_site"].as_bool(), Some(true));
            assert_eq!(row.len(), 2 + usize::from(expected.is_some()));
            if let Some(hours) = expected {
                let recovered = row["labor"].as_float().unwrap() * 208.0 * 1.8 / 0.9;
                assert!((recovered - hours).abs() < 1e-10);
            }
        }
        let row = world["method"].as_array_mut().unwrap().iter_mut()
            .find(|r| r["name"].as_str() == Some(METHOD)).unwrap();
        row["heat"] = 1.0.into();
        assert!(comparisons(&world).is_err());
    }
}
