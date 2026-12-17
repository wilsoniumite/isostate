//! Farm size and machines that come whole (docs/designs/matter-farm-size.md at v0.6.0), under `p.era.farms`, born off.
//!
//! A machine is bought whole. Without this module the steam set is bought by the megajoule, as if a farm could
//! own a sliver of one: its price is spread over a working year of 1,200 hours whoever owns it. Here a farm's
//! tillage (a hectare ploughed once and harrowed once) is a good of its own, one for each size class of
//! holding, `prod:tillage:<class>`, and each class's tillage is made in three ways:
//!
//! - by the farm's horses: the draught of ploughing and harrowing, the ploughman's hours and his plough's
//!   fifth of plant, as the crop row carried them before;
//! - by the farm's own steam set: the set ploughs, the horses harrow after it, the farm carts the set's
//!   water; the set's price is charged through `plant::charge` with its factor set by the hectares a holding
//!   of that class can give it (`max(1, the set's hectares a year / the class's tilled hectares a year)`);
//! - by a contractor's set: the same, its factor one, but each visit costs the set the hours of moving in
//!   and setting up, and a visit serves one field: so a small holding pays more a hectare, by a cause.
//!
//! Every crop row of the two horse methods (`draught::movers`) gives up its tillage (its draught, the
//! ploughman's hours and their plant) and takes instead each class's share of a hectare of tillage, the
//! classes' shares of the land of holdings in 1851. The tractor-and-combine rows are left alone. The traction
//! engine's general draught row is given a key no year grants (`NEVER`), so the set does only the work it
//! did. Under `p.era.plant` the horse in harness and the gin pay interest on their value.
//!
//! Everything here is written at build time (`era::build`, after drilling and before plant), only with the
//! switch on. With it off nothing here runs and no number moves. The numbers are data/farms.toml's, each with
//! its source; the set and the horse are data/draught.toml's, read through draught.rs.

use std::sync::OnceLock;

use serde::Deserialize;

use crate::capability::Req;
use crate::draught;
use crate::menu::{Menu, Row};
use crate::principles::Ctx;

/// An acre in hectares.
pub const ACRE_HA: f64 = 0.40468564224;

/// The key no capability grants, which the traction engine's general draught row takes under the switch (a
/// key, not an infinite cost: the row keeps its index and its numbers, and no year allows it).
pub const NEVER: &str = "never: under p.era.farms the steam set does the field's tillage only";

/// The general draught row of the traction engine, by its name in draught.rs.
pub const TRACTION_ROW: &str = "a traction engine's draught";

/// The class of the rows this module writes (its kind, `tillage`, is in data/kinds.toml).
pub const CLASS: &str = "tillage";

#[derive(Clone, Debug, Deserialize)]
pub struct Class {
    pub key: String,
    pub name: String,
    pub farms: f64,
    pub acres: f64,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Tilled {
    pub arable_acres: f64,
    pub under_crops_and_grass_acres: f64,
    pub rotation_grass_acres: f64,
}

/// One operation by horses: its acres in a day of so many hours, by so many horses and men.
#[derive(Clone, Debug, Deserialize)]
pub struct Op {
    pub acres_a_day: f64,
    pub hours_a_day: f64,
    pub horses: f64,
    pub men: f64,
}

impl Op {
    /// (horse hours, man hours) a hectare.
    pub fn hours_ha(&self) -> (f64, f64) {
        let d = self.hours_a_day / (self.acres_a_day * ACRE_HA);
        (self.horses * d, self.men * d)
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct Steam {
    pub acres_an_hour: f64,
    pub water_men: f64,
    pub water_horses: f64,
    pub coal_t_a_day: f64,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Hire {
    pub set_up_minutes: f64,
    pub take_up_minutes: f64,
    pub field_acres: f64,
    pub serves_all: bool,
}

#[derive(Clone, Debug, Deserialize)]
pub struct HorseValue {
    pub dollars: f64,
}

/// A ruler's points: (year, number).
#[derive(Clone, Debug, Deserialize)]
pub struct Horses {
    pub name: String,
    pub source: String,
    pub says: String,
    pub region: String,
    pub points: Vec<(i32, f64)>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct People {
    pub region: String,
    pub source: String,
    pub points: Vec<(i32, f64)>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Sets {
    pub name: String,
    pub source: String,
    pub says: String,
    pub year: i32,
    pub sets: f64,
    pub region: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Table {
    pub class: Vec<Class>,
    pub tilled: Tilled,
    pub plough: Op,
    pub harrow: Op,
    pub steam: Steam,
    pub hire: Hire,
    pub horse_value: HorseValue,
    #[serde(default)]
    pub horses: Vec<Horses>,
    #[serde(default)]
    pub people: Vec<People>,
    #[serde(default)]
    pub sets: Vec<Sets>,
    #[serde(default)]
    pub ruler: Vec<draught::Ruler>,
}

pub fn table() -> &'static Table {
    static T: OnceLock<Table> = OnceLock::new();
    T.get_or_init(|| toml::from_str(include_str!("../data/farms.toml")).expect("data/farms.toml"))
}

/// Who tills a class's hectare.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Maker {
    Horse,
    Own,
    Hire,
}

impl Maker {
    pub const ALL: [Maker; 3] = [Maker::Horse, Maker::Own, Maker::Hire];
    pub fn word(&self) -> &'static str {
        match self {
            Maker::Horse => "by horses",
            Maker::Own => "by its own steam set",
            Maker::Hire => "by a contractor's steam set",
        }
    }
}

/// The share of a holding's land tilled each year: arable less rotation grass, over the land under crops and grass.
pub fn tilled_share() -> f64 {
    let t = &table().tilled;
    (t.arable_acres - t.rotation_grass_acres) / t.under_crops_and_grass_acres
}

/// Each class's share of the land of holdings, summing to one.
pub fn shares() -> Vec<f64> {
    let c = &table().class;
    let tot: f64 = c.iter().map(|x| x.acres).sum();
    c.iter().map(|x| x.acres / tot).collect()
}

/// A class's mean holding, ha, and its tilled hectares a year.
pub fn tilled_ha(c: &Class) -> f64 {
    c.acres / c.farms * ACRE_HA * tilled_share()
}

/// The horse's tillage a hectare: (draught MJ before `draft`, man hours, plant hours), ploughing and harrowing.
/// The plant is the fifth of the man's hours the crop row carried (living.rs's `h`).
pub fn horse_ha() -> (f64, f64, f64) {
    let t = table();
    let mj_h = draught::table().horse_draught.mj_an_hour();
    let (ph, pm) = t.plough.hours_ha();
    let (hh, hm) = t.harrow.hours_ha();
    ((ph + hh) * mj_h, pm + hm, 0.2 * (pm + hm))
}

/// Ploughing's share of the horse's tillage: the draught MJ a hectare the steam set's ploughing stands for,
/// before `draft` (the measure counts steam's tillage at it, beside the horse on one scale).
pub fn plough_mj_ha() -> f64 {
    table().plough.hours_ha().0 * draught::table().horse_draught.mj_an_hour()
}

/// The set: (its hours a hectare ploughed, its MJ of steam aboard an hour, its hectares a working year, its
/// value as hours of man labour, its life in years, its hours a working year).
pub fn set() -> (f64, f64, f64, f64, f64, f64) {
    let tr = &draught::table().traction;
    let k = &draught::table().keep;
    let h_ha = 1.0 / (table().steam.acres_an_hour * ACRE_HA);
    let mj_h = tr.nominal_hp * 745.7 * 3600.0 / 1e6;
    let hours = tr.days_a_year * tr.hours_a_day;
    let value_h = tr.price_pounds * tr.dollars_a_pound / k.man_labour_dollars_an_hour;
    (h_ha, mj_h, hours / h_ha, value_h, tr.life_years, hours)
}

/// A class's own set's factor: the set's hectares a year over the class's tilled hectares a year, at least one.
pub fn factor(c: &Class) -> f64 {
    let (_, _, ha_year, ..) = set();
    (ha_year / tilled_ha(c)).max(1.0)
}

/// The hectares a contractor's visit serves on a holding of the class: one field, or the year's tillage if less.
pub fn ha_a_visit(c: &Class) -> f64 {
    (table().hire.field_acres * ACRE_HA).min(tilled_ha(c))
}

/// One way of tilling a hectare of a class: what the row takes, before `draft` is laid on the field's draught.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Way {
    /// draught MJ in the field (ploughing and harrowing), times `draft` in the row
    pub field_mj: f64,
    /// draught MJ on the road (the water-cart's horse), not times `draft`
    pub road_mj: f64,
    /// steam aboard, MJ
    pub steam_mj: f64,
    pub labour: f64,
    pub plant: f64,
    /// the set's hours a hectare (working and moving), and its plant charge's parts a hectare: wear and interest
    pub set_h: f64,
    pub wear: f64,
    pub interest: f64,
}

impl Way {
    /// The row's cost a hectare in hours at a price of draught, steam aboard and land (for the measure's table):
    /// labour, plant, and the goods at their prices.
    pub fn cost(&self, df: f64, p_draught: f64, p_steam: f64) -> f64 {
        self.labour + self.plant + (self.field_mj * df + self.road_mj) * p_draught + self.steam_mj * p_steam
    }
}

/// A class's hectare tilled by a maker, at the rate `r` with the plant's interest on (`plant`) or not.
pub fn way(c: &Class, maker: Maker, r: f64, plant: bool) -> Way {
    let t = table();
    let (hmj, hman, hplant) = horse_ha();
    if maker == Maker::Horse {
        return Way { field_mj: hmj, labour: hman, plant: hplant, ..Way::default() };
    }
    let mj_horse_h = draught::table().horse_draught.mj_an_hour();
    let crew = draught::table().traction.crew;
    let (set_h_ha, set_mj_h, ha_year, value_h, life, hours_year) = set();
    let (hh, hm) = t.harrow.hours_ha();
    // the harrowing after the set, by horses, with the harrower's plough-fifth of plant
    let mut w = Way { field_mj: hh * mj_horse_h, labour: hm, plant: 0.2 * hm, ..Way::default() };
    // the water-cart for the set's working hours
    w.road_mj = t.steam.water_horses * set_h_ha * mj_horse_h;
    w.labour += t.steam.water_men * set_h_ha;
    let set_h = match maker {
        Maker::Own => set_h_ha,
        _ => set_h_ha + (t.hire.set_up_minutes + t.hire.take_up_minutes) / 60.0 / ha_a_visit(c),
    };
    w.set_h = set_h;
    w.labour += crew * set_h;
    w.steam_mj = set_mj_h * set_h;
    let ch = match maker {
        // the farm's own set: its year's charge over the class's tilled hectares (or the set's, if more)
        Maker::Own => {
            let ch = crate::plant::charge(value_h, life, r, factor(c));
            (ch.wear_h / ha_year, ch.interest_h / ha_year)
        }
        // the contractor's: its year's charge over its working hours, a hectare taking its hours, moves and all
        _ => {
            let ch = crate::plant::charge(value_h, life, r, 1.0);
            (ch.wear_h / hours_year * set_h, ch.interest_h / hours_year * set_h)
        }
    };
    w.wear = ch.0;
    w.interest = if plant { ch.1 } else { 0.0 };
    w.plant += w.wear + w.interest;
    w
}

/// Does a class's holding take hire? (every class, by the source; data/farms.toml's `serves_all`)
pub fn hire_serves(_c: &Class) -> bool {
    table().hire.serves_all
}

/// The horse's interest a MJ it gives, hours: r times its value (Bulletin 560) over the MJ of its working year.
pub fn horse_interest_mj(m: &draught::Mover, r: f64) -> f64 {
    let k = &draught::table().keep;
    let value_h = table().horse_value.dollars / k.man_labour_dollars_an_hour;
    // a horse's life is not needed for its interest; the keep's depreciation over its value gives one
    let life = value_h / (k.depreciation / k.man_labour_dollars_an_hour);
    crate::plant::charge(value_h, life, r, 1.0).interest_h / (m.mj_an_hour() * k.hours_worked_a_year)
}

/// The tillage good of a class, by its key in the menu.
pub fn good_key(c: &Class) -> String {
    format!("prod:tillage:{}", c.key)
}

/// A row of tillage written here: (its class's index, its maker), from its name; None for any other row.
pub fn row_of(row: &Row) -> Option<(usize, Maker)> {
    if row.class != CLASS {
        return None;
    }
    let t = table();
    for (i, c) in t.class.iter().enumerate() {
        for mk in Maker::ALL {
            if row.name == row_name(c, mk) {
                return Some((i, mk));
            }
        }
    }
    None
}

fn row_name(c: &Class, mk: Maker) -> String {
    format!("tillage of a holding of {}, {}", c.name, mk.word())
}

/// The crop rows that take tillage under the switch: the two horse methods (`draught::movers`).
pub fn is_horse_crop(row: &Row) -> bool {
    row.class == "crop" && draught::movers(row.class, &row.name) == Some("draught")
}

/// Tilled hectares a year by class and maker, from a solve's activities on the menu built with the switch on.
pub fn tilled_by(m: &Menu, x: &[f64]) -> Vec<[f64; 3]> {
    let mut v = vec![[0.0; 3]; table().class.len()];
    for (r, row) in m.rows.iter().enumerate() {
        if x[r] <= 0.0 {
            continue;
        }
        if let Some((i, mk)) = row_of(row) {
            v[i][mk as usize] += x[r] * row.out_of(row.main);
        }
    }
    v
}

/// The build, under `p.era.farms` only (era.rs calls it): the goods, the three ways for each class, the crops
/// taking tillage, the traction engine's general row closed, and the horse's interest under plant.
pub fn build(c: &mut Ctx) {
    let s = c.s().era.clone();
    if !s.farms {
        return;
    }
    let t = table();
    // living.rs's `draft` (private there), the same arithmetic: the field's draught moves with gravity
    let df = draft(c.g());
    let draught_g = c.b.draught();
    let aboard = c.b.steam_aboard();
    let shares = shares();
    let mut goods = Vec::new();
    for cl in &t.class {
        let g = c.product("tillage", format!("tillage:{}", cl.key), format!("a hectare tilled on a holding of {}", cl.name),
            vec![("tilled_ha_a_year", tilled_ha(cl)), ("factor", factor(cl))]);
        goods.push(g);
        for mk in Maker::ALL {
            if mk == Maker::Hire && !hire_serves(cl) {
                continue;
            }
            let w = way(cl, mk, s.r, s.plant);
            let mut ins = vec![(draught_g, w.field_mj * df + w.road_mj)];
            if w.steam_mj > 0.0 {
                ins.push((aboard, w.steam_mj));
            }
            let req = if mk == Maker::Horse { Req::default() } else { Req::new(0.0, &["traction_engine"]) };
            c.b.add(Row { class: CLASS, name: row_name(cl, mk), ins, outs: vec![(g, 1.0)], waste: vec![], labour: w.labour, plant: w.plant, sites: vec![],
                req, main: g });
        }
    }
    // the crops of the two horse methods give up their tillage and take it as each class's share of a hectare
    // (the menu keeps each row at a unit of its mass, menu.rs's `add_row`, so a crop row's hectares are its land taken)
    let (hmj, hman, hplant) = horse_ha();
    let land = c.need("nat:land");
    for row in c.b.m.rows.iter_mut().filter(|r| is_horse_crop(r)) {
        let ha = row.in_of(land);
        assert!(ha > 0.0, "the crop '{}' takes no land", row.name);
        let d = row.ins.iter_mut().find(|i| i.0 == draught_g).unwrap_or_else(|| panic!("the crop '{}' takes no draught", row.name));
        d.1 -= ha * hmj * df;
        row.labour -= ha * hman;
        row.plant -= ha * hplant;
        assert!(d.1 >= 0.0 && row.labour >= 0.0 && row.plant >= 0.0, "the crop '{}' would take less than nought after its tillage", row.name);
        for (g, sh) in goods.iter().zip(&shares) {
            row.ins.push((*g, ha * sh));
        }
    }
    // the traction engine's general draught: a key no year grants, so the set does only the field's tillage
    for row in c.b.m.rows.iter_mut().filter(|r| r.name == TRACTION_ROW) {
        row.req.keys.push(NEVER);
    }
    // the horse's interest under plant: the horse in harness (its keep's factor for its own oats' draught) and the gin
    if s.plant {
        let dt = draught::table();
        let (_, _, _, oats) = draught::fed(&dt.horse_draught);
        let harness = horse_interest_mj(&dt.horse_draught, s.r) / (1.0 - oats);
        let gin = horse_interest_mj(&dt.horse_gin, s.r);
        for row in c.b.m.rows.iter_mut() {
            if row.name == draught::HORSE_DRAUGHT.0 {
                row.plant += harness;
            } else if row.name == crate::rules::HORSE_GIN.0 {
                row.plant += gin;
            }
        }
    }
}

// ---------------------------------------------------------------- reading a run (the measure, examples/farms.rs)

/// living.rs's `draft` at a gravity: the share of the field's work that pushes against weight.
pub fn draft(g: f64) -> f64 {
    0.5 + 0.5 * g / 9.81
}

/// The MJ of draught a working horse gives others in a year (its hours worked at its draught an hour), the unit
/// examples/draught.rs counts horses in.
pub fn horse_year_mj() -> f64 {
    let t = draught::table();
    t.horse_draught.mj_an_hour() * t.keep.hours_worked_a_year
}

/// Steam's tillage in a solve, MJ a year: the hectares tilled by a steam set (own and hired) at ploughing's draught
/// a hectare (`plough_mj_ha`, times `draft`), the work it stands for beside the horse on one scale (the harrowing
/// after it is the horses', counted in their draught). Nought on a menu built with the switch off.
pub fn steam_tillage_mj(m: &Menu, x: &[f64], g: f64) -> f64 {
    let ha: f64 = tilled_by(m, x).iter().map(|v| v[Maker::Own as usize] + v[Maker::Hire as usize]).sum();
    ha * plough_mj_ha() * draft(g)
}

/// The horse's tillage a hectare at its working cost only, hours: the ploughman and his plough's fifth, and the
/// horse's draught at its feed and care (`draught::harness`'s labour and land at the farmland's rent `rent_ha`),
/// leaving out the standing keep of a team kept for the harvest anyway (stabling, harness, shoes, depreciation).
/// Arithmetic for the measure's table, not a row.
pub fn horse_working_cost(g: f64, rent_ha: f64) -> f64 {
    let (mj, man, plant) = horse_ha();
    let (l, _, ha) = draught::harness();
    man + plant + mj * draft(g) * (l + ha * rent_ha)
}

/// A ruler's point at a decade: the point within five years of it, if any.
pub fn point_at(points: &[(i32, f64)], y: i32) -> Option<(i32, f64)> {
    points.iter().copied().filter(|p| (p.0 - y).abs() <= 5).min_by_key(|p| (p.0 - y).abs())
}

/// People of a region at a census within five years of a decade ("ew", "scotland", or "gb" as their sum).
pub fn people_at(region: &str, y: i32) -> Option<f64> {
    let t = table();
    let of = |r: &str| t.people.iter().find(|p| p.region == r).and_then(|p| point_at(&p.points, y)).map(|p| p.1);
    match region {
        "gb" => Some(of("ew")? + of("scotland")?),
        r => of(r),
    }
}

/// Great Britain's tilled land, ha: the returns' arable less rotation grass (data/farms.toml's [tilled]).
pub fn gb_tilled_ha() -> f64 {
    let t = &table().tilled;
    (t.arable_acres - t.rotation_grass_acres) * ACRE_HA
}
