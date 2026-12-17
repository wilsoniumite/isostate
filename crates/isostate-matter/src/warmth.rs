//! Warmth (docs/designs/matter-warmth.md at v0.6.0): a home warmed and its food cooked on its own hearth, warmth's level read
//! from the winter, and firewood's numbers. Asleep behind `p.era.warmth`; written at build time by `era::build`
//! (after drilling's, before plant's), and warmth's demand read in `history::solve_year`. Every number is a line of
//! `data/warmth.toml`, read from a source or marked estimated with its range; `p.era.warmth_end` picks the end of
//! each estimate's range (`pick`).
//!
//! **The hearths.** Two goods of the switch's own: `prod:warmth:room`, a megajoule of heat in a room, and
//! `prod:warmth:pot`, a megajoule of heat in a pot. Each kind of hearth in the file (the open hearth, the iron grate,
//! Rumford's fireplace, the cast-iron stove, central heating by boiler and radiators, the boiler of today, the gas
//! fire, the electric fire; and for the pot the open fire, the closed range, the gas cooker and the electric cooker)
//! is a row for each fuel it burns: the fuel at its heating value (`history::heating_value`) over the hearth's
//! efficiency, and the hearth's material over its life (`kg / life / heat a year`), keyed by the hearth's year
//! (`capability::KEYS`, `hearth_*`) and by its fuel's (piped gas, the refinery, electricity). The rows' class is
//! `hearth`, of the household's kind (data/kinds.toml). Each row's name is the hearth's name and its fuel's word, and
//! `source` gives the source history counts it as, from the list this module writes (`makers`), never from a part of
//! a name.
//!
//! **The old rows, changed in place.** The template's warmth rows (templates.rs, `write_buildings`: each wall and
//! lining with an open fire at 0.2, a stove at 0.6 and central heating at 0.8, all taking heat at 200 C from a works'
//! furnace) are changed in place, so that indices hold: the open fire's row of each wall and lining becomes the
//! envelope's row, which takes the heat in the room its walls lose (the template's own physics, the fire taken out)
//! for a square metre kept warm through a thousand degree-days in place of three thousand: its heat is the template's
//! heat at 200 C times 0.2, over three, and its other inputs and its hours are the template's over three. The stove's
//! and central heating's rows of each wall take the same and are made unreachable (they ask for a furnace hotter
//! than any), since a hearth row now stands for each. So no warmth row takes heat at 200 C, nor divides a works'
//! heat by a hearth's efficiency. The food row "butcher and cook" takes heat in the pot in place of heat at 200 C,
//! the same megajoules (the baker's oven of "mill and bake" and the canner stay works: no source said how much bread
//! was baked at home). "cut wood" (rules.rs) takes the file's hours a tonne and weight a hectare.
//!
//! **Heat from outside the home.** No row turns heat at 200 C from a works or a heat pump into heat in a room: no
//! source for what a radiator system loses was read, so the heat pump does not warm homes under the switch.
//!
//! **Cooking's heat in winter** warms the room as well; the rows count it nowhere (neither a joint product nor a
//! share), so warmth's fuel is a little overstated where the cooking fire is the room's fire. Said on the page.
//!
//! **Warmth's level.** `kdd_a_head` is warmth's demand a head in a year, in square metres kept warm through a
//! thousand degree-days: the basket's floor a head (shelter's, left alone) times the share of it warmed (all of it
//! with central heating, `room_share` of it without), times the decade's heating degree-days at the base (the
//! temperature inside less the free gains) from HadCET's monthly means, over a thousand. The region is one place,
//! and a played area's land keeps no months (`sites_land::Land` keeps the year's mean and the Koppen class): every
//! region reads the Central England decade.

use std::collections::HashMap;
use std::sync::OnceLock;

use serde::Deserialize;

use crate::capability::Req;
use crate::era::EraSettings;
use crate::principles::{key, Ctx};

#[derive(Debug, Deserialize)]
pub struct Source {
    pub id: String,
    pub author: String,
    pub title: String,
    pub year: String,
    pub place: String,
    pub url: String,
    pub read: String,
}

/// One number: read (`source`, `at`) or estimated (`status = "estimated"`, `why`), with its range and the value it
/// is run at, and which end burns the least fuel.
#[derive(Debug, Deserialize)]
pub struct Num {
    #[serde(default)]
    pub key: String,
    #[serde(default)]
    pub unit: String,
    pub source: Option<String>,
    pub at: Option<String>,
    pub status: Option<String>,
    pub why: Option<String>,
    pub low: f64,
    pub high: f64,
    pub run: f64,
    pub least: Option<String>,
    #[serde(default)]
    pub year: i32,
}

impl Num {
    pub fn estimated(&self) -> bool {
        self.status.as_deref() == Some("estimated")
    }
    /// The value at `end` (`p.era.warmth_end`): below nought the end that burns least fuel, above nought the other,
    /// nought the run value.
    pub fn pick(&self, end: f64) -> f64 {
        let (least, most) = match self.least.as_deref() {
            Some("low") => (self.low, self.high),
            Some("high") => (self.high, self.low),
            _ => (self.run, self.run),
        };
        if end < 0.0 { least } else if end > 0.0 { most } else { self.run }
    }
}

#[derive(Debug, Deserialize)]
pub struct Hearth {
    pub key: String,
    pub name: String,
    pub gives: String,
    pub fuels: Vec<String>,
    pub eff: String,
    pub material: String,
    /// low, high, run
    pub kg: [f64; 3],
    pub life: [f64; 3],
    #[serde(default)]
    pub year: i32,
    pub source: Option<String>,
    pub at: Option<String>,
    pub status: Option<String>,
    pub why: Option<String>,
    /// under `p.era.warmth_air`, a room's hearth: the key of its air changes an hour (a number of the file), and the
    /// year of the houses it warmed (a line of `[[house]]` gives their ceiling); empty and nought for the pot's
    #[serde(default)]
    pub ach: String,
    #[serde(default)]
    pub house: i32,
}

#[derive(Debug, Deserialize)]
pub struct Winter {
    pub year: i32,
    pub months: [f64; 12],
    pub source: String,
    pub at: String,
}

#[derive(Debug, Deserialize)]
pub struct Inside {
    pub source: String,
    pub at: String,
    pub first_year: i32,
    pub c: Vec<f64>,
}

#[derive(Debug, Deserialize)]
pub struct Table {
    pub source: Vec<Source>,
    pub n: Vec<Num>,
    pub inside: Inside,
    pub central: Vec<Num>,
    pub hearth: Vec<Hearth>,
    pub winter: Vec<Winter>,
    /// the ceiling's height of the houses from a year, m (under `p.era.warmth_air`)
    #[serde(default)]
    pub house: Vec<Num>,
}

impl Table {
    pub fn num(&self, k: &str) -> &Num {
        self.n.iter().find(|n| n.key == k).unwrap_or_else(|| panic!("data/warmth.toml: no [[n]] {k}"))
    }
    /// A hearth's efficiency at `end`: a number's key, or two keys divided ("a / b").
    pub fn eff(&self, h: &Hearth, end: f64) -> f64 {
        match h.eff.split_once(" / ") {
            Some((a, b)) => self.num(a).pick(end) / self.num(b).pick(end),
            None => self.num(&h.eff).pick(end),
        }
    }
    /// Does a hearth's efficiency rest on an estimate?
    pub fn eff_estimated(&self, h: &Hearth) -> bool {
        h.eff.split(" / ").any(|k| self.num(k).estimated())
    }
}

pub fn table() -> &'static Table {
    static T: OnceLock<Table> = OnceLock::new();
    T.get_or_init(|| toml::from_str(include_str!("../data/warmth.toml")).expect("data/warmth.toml"))
}

/// The fuels a hearth may burn, by the word the file uses: (the word in a row's name, the good's key, the source
/// history counts it as). Charcoal is the kiln's carbon (`el:C`), counted as wood's.
pub const FUELS: [(&str, &str, &str, &str); 10] = [
    ("wood", "wood", "min:wood (air-dry)", "wood and peat"),
    ("peat", "peat", "min:peat (dry and ash-free)", "wood and peat"),
    ("charcoal", "charcoal", "el:C", "wood and peat"),
    ("coal", "bituminous coal", "min:bituminous coal (dry and ash-free)", "coal"),
    ("coal", "anthracite", "min:anthracite (dry and ash-free)", "coal"),
    ("coal", "sub-bituminous coal", "min:sub-bituminous coal (dry and ash-free)", "coal"),
    ("coal", "lignite", "min:lignite (dry and ash-free)", "coal"),
    ("gas", "gas", "cpd:CH4", "gas"),
    ("oil", "paraffin", "cpd:C12H26", "oil"),
    ("electricity", "electricity", "electricity", "electricity"),
];

/// The keys a fuel's row needs beyond its hearth's: piped gas, the refinery's paraffin, electricity.
fn fuel_keys(group: &str) -> Vec<&'static str> {
    match group {
        "gas" => vec![key("gas_light")],
        "oil" => vec![key("refinery")],
        "electricity" => vec![key("electricity")],
        _ => vec![],
    }
}

/// A hearth row's name: the hearth's name and its fuel's word.
pub fn row_name(h: &Hearth, word: &str) -> String {
    format!("{}, {}", h.name, word)
}

/// The list this module writes its hearth rows under: each row's name, the source history counts it as (coal, wood
/// and peat, gas, oil, electricity), and whether it gives a room or a pot. `history::energy_by_source` and
/// `history::fuel_by_source` read it, never a part of a name.
pub fn makers() -> &'static HashMap<String, (&'static str, bool)> {
    static M: OnceLock<HashMap<String, (&'static str, bool)>> = OnceLock::new();
    M.get_or_init(|| {
        let mut m = HashMap::new();
        for h in &table().hearth {
            for f in &h.fuels {
                for &(g, word, _, src) in FUELS.iter().filter(|x| x.0 == f) {
                    let _ = g;
                    m.insert(row_name(h, word), (src, h.gives == "room"));
                }
            }
        }
        m
    })
}

/// The source a hearth row is counted as, by its whole name: None for a row this module did not write.
pub fn source(name: &str) -> Option<&'static str> {
    makers().get(name).map(|x| x.0)
}

/// The year a hearth's key is known from, read from the file (tests/warmth.rs holds it equal to `capability::KEYS`).
pub fn hearth_year(k: &str) -> Option<i32> {
    table().hearth.iter().find(|h| h.key == k).map(|h| h.year)
}

// ------------------------------------------------------------------------------------------ warmth's level

/// Days in each month (February a quarter-day long, for leap years).
pub const DAYS: [f64; 12] = [31.0, 28.25, 31.0, 30.0, 31.0, 30.0, 31.0, 31.0, 30.0, 31.0, 30.0, 31.0];

/// Heating degree-days in a year's decade at a base temperature, C day: each month's days times how far the decade's
/// mean month falls below the base, times the day-by-day count over the month-by-month (`daily_over_monthly`).
/// Decades after the last in the file are held at it.
pub fn hdd(year: i32, base: f64, end: f64) -> f64 {
    let t = table();
    let w = t.winter.iter().rev().find(|w| w.year <= year).unwrap_or(&t.winter[0]);
    let monthly: f64 = w.months.iter().zip(DAYS).map(|(m, d)| d * (base - m).max(0.0)).sum();
    monthly * t.num("daily_over_monthly").pick(end)
}

/// The warmed floor's mean temperature through the winter, C: before 1970 `t_inside_early`; from 1970 the mean of the
/// fact file's centrally heated homes over the decade's years in its table; after its last year, the mean of its last
/// whole decade.
pub fn t_inside(year: i32, end: f64) -> f64 {
    let t = table();
    let i = &t.inside;
    if year < i.first_year {
        return t.num("t_inside_early").pick(end);
    }
    let last = i.first_year + i.c.len() as i32 - 1;
    let d0 = if year > last { (last / 10) * 10 - 10 } else { (year / 10) * 10 };
    let vals: Vec<f64> = (d0..d0 + 10).filter(|y| *y >= i.first_year && *y <= last).map(|y| i.c[(y - i.first_year) as usize]).collect();
    vals.iter().sum::<f64>() / vals.len() as f64
}

/// The share of homes with central heating in a year, in a line between the file's points (held past its ends).
pub fn central(year: i32, end: f64) -> f64 {
    let pts: Vec<(i32, f64)> = table().central.iter().map(|c| (c.year, c.pick(end))).collect();
    crate::history::lerp(&pts, year)
}

/// The floor kept warm a head, m2: shelter's floor a head (the basket's) times the share warmed.
pub fn floor_kept(year: i32, end: f64) -> f64 {
    let floor = crate::history::basket_at(year).iter().find(|x| x.1 == "prod:shelter").map(|x| x.2).unwrap_or(0.0);
    let c = central(year, end);
    floor * (c + (1.0 - c) * table().num("room_share").pick(end))
}

/// The base the year's degree-days are counted at, C: the temperature inside less the free gains.
pub fn base_c(year: i32, end: f64) -> f64 {
    t_inside(year, end) - table().num("free_gain_k").pick(end)
}

/// Warmth's demand a head in a year: square metres kept warm through a thousand degree-days.
pub fn kdd_a_head(year: i32, s: &EraSettings) -> f64 {
    let e = s.warmth_end;
    floor_kept(year, e) * hdd(year, base_c(year, e), e) / 1000.0
}

/// The good warmth's demand is laid on, where the menu was built with the switch (it has the room's heat): None for
/// a menu built without it, which has no hearths to meet such a demand.
pub fn warmth_good(m: &crate::menu::Menu) -> Option<usize> {
    m.good("prod:warmth:room")?;
    m.good("prod:warmth")
}

// ------------------------------------------------------------------------------------------ the air

/// The ceiling's height of the houses of a year, m: the file's `[[house]]` line at or before it (the first before
/// its first).
pub fn height(year: i32, end: f64) -> f64 {
    let t = table();
    t.house.iter().rev().find(|h| h.year <= year).unwrap_or(&t.house[0]).pick(end)
}

/// The heat a room's air takes, MJ, for a square metre of floor kept warm through a thousand degree-days by a hearth:
/// air's heat a cubic metre a kelvin (Wh) times the hearth's air changes an hour times the ceiling's height of its
/// houses (the cubic metres over a square metre) times 24 hours a degree-day times a thousand, in MJ. Nought for a
/// hearth that names no air changes (the pot's).
pub fn air_mj(h: &Hearth, end: f64) -> f64 {
    if h.ach.is_empty() {
        return 0.0;
    }
    let t = table();
    t.num("air_wh_m3k").pick(end) * t.num(&h.ach).pick(end) * height(h.house, end) * 24.0 * 1000.0 * 3600.0 / 1e6
}

/// The good of the heat in a room one hearth gives, under `p.era.warmth_air`: `prod:warmth:room:<key>` (the open
/// hearth, which has no key, `open`).
pub fn room_key(h: &Hearth) -> String {
    format!("warmth:room:{}", if h.key.is_empty() { "open" } else { h.key.as_str() })
}

// ------------------------------------------------------------------------------------------ the build

/// The build part, from `era::build` under `p.era.warmth`: the room's and the pot's heat, the hearth rows, and the old
/// warmth rows, the cooking row and the cut of wood changed in place.
pub fn build(c: &mut Ctx) {
    let t = table();
    let end = c.s().era.warmth_end;
    let d = c.d();
    let room = c.product("warmth", "warmth:room".into(), "a megajoule of heat in a room".into(), vec![]);
    let pot = c.product("warmth", "warmth:pot".into(), "a megajoule of heat in a pot".into(), vec![]);
    let heat_room = t.num("hearth_heat_mj_a_year").pick(end);
    let heat_boiler = t.num("boiler_heat_mj_a_year").pick(end);
    let air = c.s().era.warmth_air;
    // under the air's switch each room's hearth gives heat of its own, so that the room warmed by it loses its air
    let mut own: Vec<(usize, usize)> = Vec::new();
    for (hi, h) in t.hearth.iter().enumerate() {
        let eff = t.eff(h, end);
        let out = if h.gives != "room" {
            pot
        } else if air {
            let g = c.product("warmth", room_key(h), format!("a megajoule of heat in a room from {}", h.name), vec![]);
            own.push((hi, g));
            g
        } else {
            room
        };
        let heat_a_year = if h.key == "hearth_central" || h.key == "hearth_condensing" { heat_boiler } else { heat_room };
        let mat = if h.material.is_empty() { None } else { Some(c.p.mat(&h.material).unwrap_or_else(|| panic!("warmth: no material {}", h.material)).good) };
        let mat_kg = h.kg[2] / h.life[2] / heat_a_year;
        for f in &h.fuels {
            for &(_, word, gk, _) in FUELS.iter().filter(|x| x.0 == f) {
                let g = if gk == "electricity" { Some(c.need("electricity")) } else { c.b.m.good(gk) };
                let Some(g) = g else { continue };
                let per_mj = if gk == "electricity" { 1.0 } else { crate::history::heating_value(d, &c.b.m, g) };
                if !(per_mj > 0.0) {
                    continue;
                }
                let mut ins = vec![(g, 1.0 / (eff * per_mj))];
                if let Some(m) = mat {
                    ins.push((m, mat_kg));
                }
                let mut keys = fuel_keys(f);
                if !h.key.is_empty() {
                    keys.push(key(&h.key));
                }
                c.make("hearth", row_name(h, word), ins, vec![(out, 1.0)], (0.0, 0.0), vec![], Req::new(0.0, &keys), None);
            }
        }
    }
    // the template's warmth rows, in place: per a thousand degree-days, the fire taken out
    let h200 = c.b.heat(200);
    let n = c.b.m.rows.len();
    for r in 0..n {
        let row = &c.b.m.rows[r];
        if row.class != "warmth" || !row.ins.iter().any(|i| i.0 == h200) {
            continue;
        }
        let open = row.name.ends_with(", an open fire");
        let mut v = row.clone();
        for i in v.ins.iter_mut() {
            if i.0 == h200 {
                *i = (room, i.1 * 0.2 / 3.0);
            } else {
                i.1 /= 3.0;
            }
        }
        v.waste.iter_mut().for_each(|w| w.1.iter_mut().for_each(|a| *a /= 3.0));
        v.labour /= 3.0;
        v.plant /= 3.0;
        if !open {
            // the stove and central heating now stand as hearths: this wall's row for them is unreachable
            v.req.t_c = f64::INFINITY;
        }
        c.b.m.rows[r] = v;
    }
    // the air (p.era.warmth_air): each envelope's row is written again for each room's hearth, taking that hearth's own
    // heat for the walls' loss and the air's, and the envelope's row on the room's heat is made unreachable (no hearth
    // gives that heat now). A row for each pair, so that the room's air is lost by the hearth that warms the room: the
    // recursion picks the pair whose heat costs least, walls and air together.
    if air {
        let envelopes: Vec<usize> = (0..c.b.m.rows.len()).filter(|&r| c.b.m.rows[r].class == "warmth" && c.b.m.rows[r].in_of(room) > 0.0).collect();
        for r in envelopes {
            let row = c.b.m.rows[r].clone();
            let per_unit: f64 = row.outs.iter().map(|o| o.1).sum();
            let mat = c.p.info.get(&r).and_then(|i| i.mat);
            let base = row.name.strip_suffix(", an open fire").unwrap_or(&row.name).to_string();
            for &(hi, g) in &own {
                let h = &t.hearth[hi];
                let ins: Vec<(usize, f64)> = row.ins.iter().map(|&(i, q)| if i == room { (g, q + air_mj(h, end) * per_unit) } else { (i, q) }).collect();
                let mut req = row.req.clone();
                if !h.key.is_empty() {
                    req.keys.push(key(&h.key));
                }
                c.make("warmth", format!("{base}, {}", h.name), ins, row.outs.clone(), (row.labour, row.plant), row.sites.clone(), req, mat);
            }
            c.b.m.rows[r].req.t_c = f64::INFINITY;
        }
    }
    // cooking at home: heat in the pot in place of heat at 200 C
    if let Some(r) = c.b.m.rows.iter().position(|r| r.class == "food" && r.name == "butcher and cook") {
        for i in c.b.m.rows[r].ins.iter_mut() {
            if i.0 == h200 {
                i.0 = pot;
            }
        }
    }
    // firewood: hours a tonne and weight a hectare from the file
    let (cut_h_t, t_ha) = (t.num("cut_h_t").pick(end), t.num("wood_t_ha").pick(end));
    if let Some(r) = c.b.m.rows.iter().position(|r| r.class == "forest" && r.name == "cut wood") {
        let forest = c.b.m.site_index["forest"];
        let row = &mut c.b.m.rows[r];
        row.labour = cut_h_t / 1000.0;
        for s in row.sites.iter_mut() {
            if s.0 == forest {
                s.1 = 1.0 / (t_ha * 1000.0);
            }
        }
    }
}
