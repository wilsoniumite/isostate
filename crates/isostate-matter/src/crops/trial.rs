//! A comparison through 1900, before the game's tractor and combine. Both
//! runs keep the compiled world's opening prices, stocks and task file.
//! Replace one improvement on the existing field. Keep one bid for it.

use super::{same, service::Bill, staple::Field};
use isostate_globe::m::powf;
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct Improvement<'a> {
    pub name: &'static str,
    pub known_by: &'a str,
    pub adds: bool,
    pub lift: std::collections::BTreeMap<&'a str, f64>,
    pub buys: std::collections::BTreeMap<&'a str, f64>,
}

impl Improvement<'_> {
    /// Append to a world overlay. Omitting rides keeps a horse reaper a
    /// horse reaper. Both islands can hear of it. Neither has a steam
    /// thresher, and the announcement says nothing about who buys one.
    pub fn text(&self) -> Result<String, String> {
        #[derive(Serialize)]
        struct News<'a> {
            name: &'a str,
            headline: &'static str,
            story: &'static str,
        }
        #[derive(Serialize)]
        struct Sheet<'a> {
            improvement: [&'a Improvement<'a>; 1],
            tech: [News<'a>; 1],
        }
        let news = News {
            name: self.known_by,
            headline: "A new way to bring in the harvest",
            story: "Farmers near {town} hear of machines that cut wheat and thresh it, both driven by horses.",
        };
        let body = toml::to_string(&Sheet { improvement: [self], tech: [news] }).map_err(|e| e.to_string())?;
        Ok(format!("\n# Harvest comparison to 1900. Replaces the game's farm machinery.\n{body}"))
    }
}

/// Labour and land needed for a unit each enter with the power the field
/// gives them. Hold both endowments fixed. If both costs halve, output
/// doubles. More land for horse feed reduces the gain from fewer hands.
/// Machinery is paid for in the market on the share that uses it.
pub fn pair<'a>(field: &'a Field, bill: &'a Bill, alpha: f64) -> Result<[Improvement<'a>; 2], String> {
    let [base, next] = &field.method;
    let idea = next.idea.as_deref().ok_or("the reaper needs an idea")?;
    if field.crop != bill.crop || next.method.key != bill.operation
        || !same(base.method.gross_kg_ha, bill.gross_kg_ha) || !same(next.method.gross_kg_ha, bill.gross_kg_ha)
        || !same(base.method.net_kg_ha, next.method.net_kg_ha)
    {
        return Err("the machinery bill and both harvests must be for the same crop and yield".into());
    }
    let a = field.unit(base);
    let b = field.unit(next);
    if !(alpha > 0.0 && alpha < 1.0)
        || ![a.labour_h, a.land_ha, b.labour_h, b.land_ha, b.wheat_ha, bill.units_ha()].iter().all(|v| v.is_finite() && *v > 0.0)
    {
        return Err("need a land share between zero and one and positive hours, land and machinery".into());
    }
    let gain = powf(a.labour_h / b.labour_h, 1.0 - alpha) * powf(a.land_ha / b.land_ha, alpha) - 1.0;
    let units = b.wheat_ha * bill.units_ha();
    if !(gain.is_finite() && gain > 0.0 && units.is_finite() && units > 0.0) {
        return Err("the pair needs a positive gain on the field and a finite machinery bill".into());
    }
    let line = |lift, cost| Improvement {
        name: "farm machinery",
        known_by: idea,
        adds: true,
        lift: [(field.basket.sector.as_str(), lift)].into(),
        buys: [(bill.good, cost)].into(),
    };
    Ok([line(0.0, 0.0), line(gain, units)])
}
