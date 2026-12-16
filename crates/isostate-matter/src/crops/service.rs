//! One shared reaper and one horse thresher for the 1.5 t/ha wheat pair.
//! Matter has a material bill for each machine, but the field operation in
//! living.rs supplies neither. Keep the two bills visible for a world that
//! can make the machines separately. Only the small game's buyer converts
//! their mass to the general machinery good.

use super::{WHEAT, same, staple::Field};
use crate::compile::{self, Matter};
use serde::Serialize;

const GOOD: &str = "machinery";
const REAPER: &str = "inv:reaper";
const THRESHER: &str = "inv:threshing_machine";
const ACRE_HA: f64 = 0.40468564224;

/// One hiring circle's actual throughput, assumed. Each machine works the
/// same 100 acres in a season, however many farms divide them.
pub const SHARED_HA_YEAR: f64 = 100.0 * ACRE_HA;

#[derive(Debug, Serialize)]
pub struct Item {
    pub machine: &'static str,
    pub kg_machine: f64,
    /// Full replacement at zero salvage, in equivalent years of service.
    pub life_years: f64,
    pub renewal_units_year: f64,
    /// Oil, parts and repairs valued in machinery units. The sources give
    /// costs, not the weight of the spares or a second wage bill.
    pub repair_equivalent_units_ha: f64,
}

#[derive(Debug, Serialize)]
pub struct Bill {
    pub version: u32,
    pub crop: &'static str,
    pub operation: &'static str,
    pub gross_kg_ha: f64,
    pub good: &'static str,
    pub kg_unit: f64,
    pub shared_ha_year: f64,
    pub renewal_units_ha: f64,
    pub repair_equivalent_units_ha: f64,
    pub item: [Item; 2],
}

impl Bill {
    pub fn units_ha(&self) -> f64 {
        self.renewal_units_ha + self.repair_equivalent_units_ha
    }

    pub fn text(&self) -> Result<String, String> {
        let body = toml::to_string(self).map_err(|e| e.to_string())?;
        Ok(format!("# Horse reaper and thresher, one shared pair. Estimates in game machinery units.
# Per wheat hectare add renewal_units_ha and repair_equivalent_units_ha once.
# The two items explain the totals. Excludes horse keep, field plant estimates and interest.
{body}"))
    }
}

/// A row in the menu may make a fraction of a machine. Use the mass for
/// one whole machine and reject unaccounted inputs in these simple bills.
fn machine_kg(mx: &Matter, key: &str) -> Result<f64, String> {
    let inv = key.strip_prefix("inv:").and_then(|k| mx.e.top.invention(k)).ok_or_else(|| format!("no {key}"))?;
    let i = inv.row.ok_or_else(|| format!("no row makes {key}"))?;
    let row = &mx.m().rows[i];
    if row.main != inv.good || !row.req.keys.contains(&key) || row.outs.len() != 1
        || row.ins.iter().any(|&(g, q)| !q.is_finite() || q <= 0.0 || mx.kg(g) <= 0.0)
    {
        return Err(format!("expected a bill of weighed materials for {key}"));
    }
    mx.row_mass(i, inv.good, 0).filter(|kg| kg.is_finite() && *kg > 0.0).ok_or_else(|| format!("no mass for {key}"))
}

/// Rates for this particular pair only. Changing the yield would also
/// change the work of threshing. No plant hours, driver or horse gear are
/// bought here. The field already has its workers and draught.
pub fn bill(mx: &Matter, field: &Field, game: &compile::Game) -> Result<Bill, String> {
    let [first, second] = &field.method;
    let m = &second.method;
    if field.crop != WHEAT || first.method.key != "sickle" || m.key != "reaper" || m.machine.as_deref() != Some(REAPER)
        || !same(first.method.gross_kg_ha, 1500.0) || !same(m.gross_kg_ha, 1500.0)
    {
        return Err("the equipment bill covers only the sickle and reaper pair at 1.5 t/ha".into());
    }
    let kg_unit = game.unit_kg(GOOD).filter(|x| x.is_finite() && *x > 0.0).ok_or("no mass for machinery")?;
    let item = |machine, life_years, repair_fraction| -> Result<Item, String> {
        let kg_machine = machine_kg(mx, machine)?;
        let units = kg_machine / kg_unit;
        Ok(Item { machine, kg_machine, life_years, renewal_units_year: units / life_years,
            repair_equivalent_units_ha: units * repair_fraction / SHARED_HA_YEAR })
    };

    // John Jones, Delaware, 21 July 1845, on Vandergrift's machine. After
    // about 700 acres it was still sound. Take that much service as a
    // conservative allowance, at $1.25 in repairs per 100 acres. Use the
    // smaller Hussey's 1845 list price ($100) as the denominator.
    // https://www.gutenberg.org/cache/epub/19547/pg19547-images.html
    // https://ldsgenealogy.com/MD/books/The-Baltimore-directory-for-containing-the-names-of-the-inhabitants-their-places-of-business-and-dwelling-houses-the-City-register-1845-part-41.htm
    let reaper = item(REAPER, 700.0 * ACRE_HA / SHARED_HA_YEAR, 1.25 / 100.0)?;

    // T. Sullivan, Farmer's Magazine 14 (1846), p. 230, horse power.
    // £90 outfit, £3 3s annual deterioration and £1 5s oil and repairs.
    // Apply those annual fractions to our circle. His example dressed
    // 440 quarters of oats. The wheat acreage here is an assumption.
    // https://electricscotland.com/agriculture/aberdeenshire04.pdf#page=8
    let thresher = item(THRESHER, 90.0 / (3.0 + 3.0 / 20.0), (1.0 + 5.0 / 20.0) / 90.0)?;
    let renewal_units_ha = (reaper.renewal_units_year + thresher.renewal_units_year) / SHARED_HA_YEAR;
    let repair_equivalent_units_ha = reaper.repair_equivalent_units_ha + thresher.repair_equivalent_units_ha;
    Ok(Bill { version: 1, crop: WHEAT, operation: "reaper", gross_kg_ha: m.gross_kg_ha, good: GOOD, kg_unit,
        shared_ha_year: SHARED_HA_YEAR, renewal_units_ha, repair_equivalent_units_ha, item: [reaper, thresher] })
}
