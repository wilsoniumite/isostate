//! The 1750 mixed staple. Keep the other foods and the common inputs of
//! wheat in the existing compile. Vary only the field work and its draught.

use super::{LAND, Method, Names, WHEAT, same};
use crate::compile::{self, Matter};
use crate::draught;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Aliases {
    sector: String,
    good: String,
    gross_kg_ha: f64,
    first: String,
    second: String,
    ideas: BTreeMap<String, String>,
}

#[derive(Debug, Serialize)]
pub struct Draught {
    pub labour_h_mj: f64,
    pub feed_ha_mj: f64,
    pub plant_h_mj: f64,
}

impl Draught {
    /// Direct field hours plus the horses' keep, and the land used to feed
    /// them. The area of the wheat itself is separate.
    fn work(&self, method: &Method, area: f64) -> (f64, f64) {
        let mj = area * method.draught_mj_ha;
        (area * method.labour_h_ha + mj * self.labour_h_mj, mj * self.feed_ha_mj)
    }
}

#[derive(Debug, Serialize)]
pub struct Basket {
    pub sector: String,
    pub good: String,
    pub wheat_kg: f64,
    pub other_labour_h: f64,
    pub other_land_ha: f64,
}

#[derive(Debug, Serialize)]
pub struct Choice {
    #[serde(flatten)]
    pub method: Method,
    pub idea: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct Field {
    pub version: u32,
    pub crop: &'static str,
    pub land: &'static str,
    /// Reference wage hours per hectare-year, never a price for the buyer.
    pub rent_h_ha: f64,
    pub draught: Draught,
    pub method: [Choice; 2],
    pub basket: Basket,
}

/// Per game unit. Feed for the field horses is separate from the wheat area.
#[derive(Debug)]
pub struct Unit {
    pub wheat_ha: f64,
    pub feed_ha: f64,
    pub wheat_labour_h: f64,
    pub labour_h: f64,
    pub land_ha: f64,
}

impl Field {
    pub fn unit(&self, choice: &Choice) -> Unit {
        let m = &choice.method;
        let wheat_ha = self.basket.wheat_kg / m.net_kg_ha;
        let (wheat_labour_h, feed_ha) = self.draught.work(m, wheat_ha);
        Unit { wheat_ha, feed_ha, wheat_labour_h, labour_h: self.basket.other_labour_h + wheat_labour_h,
            land_ha: self.basket.other_land_ha + wheat_ha + feed_ha }
    }

    pub fn text(&self) -> Result<String, String> {
        let body = toml::to_string(self).map_err(|e| e.to_string())?;
        Ok(format!("# Per hectare-year of crop. Reserve the seed once. Rent is a reference in wage hours only.
# Plant hours are estimates. The buyer pays its own bill for machinery.
# Per unit of food add wheat_kg / net_kg_ha times the field and its draught to the other quantities.
{body}"))
    }
}

/// Read the same quantities the compiler actually used for the horses. Meat
/// and milk also use draught through hay. Leave that part of the fold alone.
fn horses(mx: &Matter, card: &compile::Land) -> Result<Draught, String> {
    let (source, _) = card.acc.folds.get("draught").ok_or("the basket did not fold draught")?;
    if source != draught::HORSE_DRAUGHT.0 {
        return Err(format!("the basket's draught came from {source}, expected horses"));
    }
    let i = mx.row(source).ok_or("missing horse row")?;
    let row = &mx.hm.rows[i];
    let mj = row.out_of(row.main);
    let farm = mx.hm.site_index["farmland"];
    let feed = row.sites.iter().filter(|(s, _)| *s == farm).map(|(_, ha)| ha).sum::<f64>() / mj;
    let labour = mx.split[i].split.iter().sum::<f64>() / mj;
    let (l, p, a) = draught::harness();
    if !same(labour, l) || !same(row.plant / mj, p) || !same(feed, a) {
        return Err("the draught in the compile differs from the horse's own bill".into());
    }
    Ok(Draught { labour_h_mj: labour, feed_ha_mj: feed, plant_h_mj: p })
}

impl Aliases {
    fn pair(&self, rows: &[Method], content: &str) -> Result<[Choice; 2], String> {
        let at_yield = |key: &str| rows.iter().find(|r| r.key == key && same(r.gross_kg_ha, self.gross_kg_ha))
            .ok_or_else(|| format!("no {key} at {} kg/ha", self.gross_kg_ha));
        let base = at_yield(&self.first)?;
        let other = at_yield(&self.second)?;
        if !base.operation_keys.is_empty() || base.machine.is_some() || !base.yield_keys.is_empty()
            || other.operation_keys.len() != 1 || other.machine.is_none() || !other.yield_keys.is_empty()
            || base.engine_mj_ha != 0.0 || other.engine_mj_ha != 0.0 || !same(base.seed_kg_ha, other.seed_kg_ha)
            || !same(base.n_kg_ha, other.n_kg_ha) || !same(base.p_kg_ha, other.p_kg_ha) || !same(base.k_kg_ha, other.k_kg_ha)
        {
            return Err("expected two horse methods at one yield with the same seed and nutrients, only the second mechanised".into());
        }
        let key = &other.operation_keys[0];
        let idea = self.ideas.get(key).ok_or_else(|| format!("no game idea for {key}"))?;
        let data: toml::Table = toml::from_str(content).map_err(|e| e.to_string())?;
        if !data.get("tech").and_then(|v| v.as_array()).is_some_and(|ts| ts.iter().any(|t| t.get("name").and_then(|s| s.as_str()) == Some(idea))) {
            return Err(format!("unknown game idea {idea}"));
        }
        Ok([Choice { method: base.clone(), idea: None }, Choice { method: other.clone(), idea: Some(idea.clone()) }])
    }
}

/// Assemble the two choices for the staple, using the original hand file,
/// diet and 1750 land card. No price or amount is read from the printed world.
pub fn field(mx: &Matter, names: &Names, rows: &[Method], content: &str) -> Result<Field, String> {
    let a = &names.staple;
    let method = a.pair(rows, content)?;
    let base = &method[0].method;
    let game = compile::read_game(content)?;
    let hand = compile::read_hand(include_str!("../../data/hand.toml"))?;
    let sector = game.sectors.iter().find(|s| s.name == a.sector && s.good == a.good).ok_or("missing staple sector")?;
    let (map, _) = compile::build_map(mx, &game, &hand)?;
    let card = compile::land_card(mx, &game, &hand, &map, &Default::default(), sector)?;
    let diet = compile::read_diet(compile::DIET)?;
    let key = hand.good.get(&a.good).and_then(|g| g.diet.as_ref()).ok_or("missing diet key")?;
    let b = diet.basket.get(key).ok_or("missing basket")?;
    let mcal = game.unit_kg(&a.good).ok_or("no mass for the staple")? * b.unit_mcal_kg;
    let mut wheat_kg = 0.0;
    for (part, share) in diet.shares(b)? {
        if part.good == WHEAT {
            if part.row != base.row {
                return Err(format!("the diet uses {} in place of {}", part.row, base.row));
            }
            wheat_kg += share * mcal / part.mcal_kg;
        }
    }
    let draught = horses(mx, &card)?;
    let rent_h_ha = mx.rents[mx.hm.site_index["farmland"]];
    let land = *card.acc.sites.get("farmland").ok_or("no farmland in the staple")?;
    let area = wheat_kg / base.net_kg_ha;
    let (field_h, feed_ha) = draught.work(base, area);
    let other_labour_h = card.h - field_h;
    let other_land_ha = land - (area + feed_ha);
    if !same(land * rent_h_ha, card.rent) || wheat_kg <= 0.0
        || ![wheat_kg, rent_h_ha, other_labour_h, other_land_ha].iter().all(|x| x.is_finite() && *x >= 0.0)
    {
        return Err("invalid area, rent or labour in the staple".into());
    }
    let basket = Basket { sector: a.sector.clone(), good: a.good.clone(), wheat_kg, other_labour_h, other_land_ha };
    Ok(Field { version: 1, crop: WHEAT, land: LAND, rent_h_ha, draught, method, basket })
}
