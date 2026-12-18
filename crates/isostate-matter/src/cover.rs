//! A tunnel's cover (docs/designs/matter-cover.md at v0.6.0): the rock's heat and weight under a depth of cover, the
//! cooling and the lining they ask for, how the hours rise in a hot heading, how long a tunnel takes to build,
//! and how its spoil leaves the heading. The figures are data/cover.toml's, each with its source or marked as
//! an estimate; the forms are physics, each stated beside its function.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use serde::Deserialize;

/// One figure of data/cover.toml: its value and unit, and either its source and what it says or why it is
/// estimated.
#[derive(Clone, Debug, Deserialize)]
pub struct Figure {
    pub value: f64,
    pub unit: String,
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub says: String,
    #[serde(default)]
    pub estimated: String,
}

/// How the spoil leaves the heading for one way of digging: the good its haul takes.
#[derive(Clone, Debug, Deserialize)]
pub struct Haul {
    pub way: String,
    pub mover: String,
    pub source: String,
    pub says: String,
}

/// A deep tunnel of history, set beside the card: a ruler, never a rate.
#[derive(Clone, Debug, Deserialize)]
pub struct Ruler {
    pub name: String,
    pub source: String,
    pub rock: String,
    pub cover_m: f64,
    pub length_km: f64,
    pub year: i32,
    pub years: f64,
    pub says: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Source {
    pub id: String,
    pub author: String,
    pub title: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct File {
    pub source: Vec<Source>,
    pub figure: BTreeMap<String, Figure>,
    pub haul: Vec<Haul>,
    pub ruler: Vec<Ruler>,
}

pub fn file() -> &'static File {
    static F: OnceLock<File> = OnceLock::new();
    F.get_or_init(|| toml::from_str(include_str!("../data/cover.toml")).expect("data/cover.toml"))
}

/// A figure's value by its name.
pub fn fig(name: &str) -> f64 {
    file().figure.get(name).unwrap_or_else(|| panic!("data/cover.toml has no figure {name}")).value
}

/// The good the spoil's haul takes for a way of digging, by the way's name as the tunnels write it (its words
/// before any comma: "blasted, drilled by hand" is blasted).
pub fn mover(how: &str) -> &'static str {
    mover_of(how).unwrap_or_else(|| panic!("data/cover.toml has no haul for {how}"))
}

/// The same for any row's name: None for a row that is not a way of digging (a tunnel's ring).
pub fn mover_of(name: &str) -> Option<&'static str> {
    let way = name.split(',').next().unwrap_or(name);
    file().haul.iter().find(|h| h.way == way).map(|h| h.mover.as_str())
}

/// Seconds in a year.
pub const YEAR_S: f64 = 365.25 * 86_400.0;

/// One of the crate's three rocks, as its tunnels need it: density, kg/m3 (templates.rs's), thermal
/// conductivity, W/m K, specific heat, J/kg K, and unconfined compressive strength, Pa (data/cover.toml's).
#[derive(Clone, Copy, Debug)]
pub struct Rock {
    pub rho: f64,
    pub k: f64,
    pub c: f64,
    pub ucs: f64,
}

pub fn rock(name: &str) -> Rock {
    let rho = if name == "clay" { crate::templates::SOIL_RHO } else { crate::templates::ROCK_RHO };
    Rock { rho, k: fig(&format!("k_{name}")), c: fig(&format!("c_{name}")), ucs: fig(&format!("ucs_{name}_mpa")) * 1e6 }
}

/// The rock's temperature under `cover_m` of rock, C: the surface's own (the world's) and the geothermal
/// gradient's rise, straight in proportion to depth. A mountain's cold top and the way isotherms flatten under
/// it are left out, so under high mountains this is warmer than the rock is (the rulers show by how much).
pub fn rock_c(w: &crate::world::World, cover_m: f64) -> f64 {
    w.ambient_c + w.geothermal_k_km * cover_m / 1000.0
}

/// The air's temperature at the foot of a shaft `depth_m` deep, C: air going down is squeezed by the weight of
/// the air above and warms by g / c_p a metre (the dry adiabatic rate, 9.8 K a km on Earth), so gravity enters.
pub fn shaft_air_c(w: &crate::world::World, depth_m: f64) -> f64 {
    w.ambient_c + w.g * depth_m / fig("cp_air")
}

/// The heat a metre of heading gives up while it stands open `open_s` seconds with its air held `dt` K below the
/// rock, MJ. The rock around the bore cools to a depth of a cooled slab's, 2 sqrt(alpha t / pi) (alpha = k /
/// (rho c), the rock's diffusivity), and the ring of that depth gives up rho c dt over its area: within a fifth
/// of the exact answer for a cylinder (the line source's) at a few years' opening, a stated simplification.
pub fn heat_mj(r: &Rock, bore_m2: f64, dt: f64, open_s: f64) -> f64 {
    if dt <= 0.0 || open_s <= 0.0 {
        return 0.0;
    }
    let a = (bore_m2 / std::f64::consts::PI).sqrt();
    let delta = 2.0 * (r.k / (r.rho * r.c) * open_s / std::f64::consts::PI).sqrt();
    r.rho * r.c * dt * std::f64::consts::PI * ((a + delta).powi(2) - a * a) / 1e6
}

/// The hottest the heading's air may be for a full hour's heavy work, and the wall at which no one can work
/// at all, C wet bulb (data/cover.toml).
pub fn workable_c() -> f64 {
    fig("work_wet_bulb_c")
}
pub fn wall_c() -> f64 {
    fig("wall_wet_bulb_c")
}

/// The share of an hour a man can work at the face with its air at `t_c`: 1 to the workable limit, falling in a
/// straight line (stated, data/cover.toml) to nought at the wall. Physics sets the wall: above 35 C wet bulb the
/// body gains heat from the air, as a column's foot is crushed by its own weight above a height.
pub fn share_worked(t_c: f64) -> f64 {
    ((wall_c() - t_c) / (wall_c() - workable_c())).clamp(0.0, 1.0)
}

/// The work to carry `heat` MJ away with air drawn from the surface and blown `d_km` along pipes to the face,
/// MJ, the air arriving at `t_in` C and leaving at the workable limit; None where the air comes in too warm to
/// take up any heat. Each cubic metre takes up rho_air c_p (t_work - t_in); the fan pushes it against a pipe's
/// friction (Darcy: f / D rho v^2 / 2 a metre) at the fan's efficiency. The world's air density enters both.
pub fn air_work_mj(w: &crate::world::World, heat: f64, t_in: f64, d_km: f64) -> Option<f64> {
    let take = w.air_density * fig("cp_air") * (workable_c() - t_in);
    if !(take > 0.0) {
        return None;
    }
    let v = fig("duct_speed_m_s");
    let j_m3_km = fig("duct_friction") / fig("duct_m") * w.air_density * v * v / 2.0 * 1000.0 / fig("fan_efficiency");
    Some(heat * 1e6 / take * j_m3_km * d_km / 1e6)
}

/// A refrigerating plant's heat taken away for each unit of work: a share of the ideal (Carnot) coefficient
/// between chilled water below the workable limit and a condenser above the surface's air.
pub fn cop(w: &crate::world::World) -> f64 {
    let tc = workable_c() - fig("chill_below_work_k") + 273.15;
    let th = (w.ambient_c + fig("reject_above_ambient_k") + 273.15).max(tc + 1.0);
    fig("plant_share_of_ideal") * tc / (th - tc)
}

/// The rock's vertical stress under `cover_m`, Pa: its weight above, rho g z.
pub fn stress_pa(r: &Rock, g: f64, cover_m: f64) -> f64 {
    r.rho * g * cover_m
}

/// The pressure a ring must give the bore so that the rock round it stays whole, Pa: for a round bore in
/// ground pressed equally on all sides (the vertical stress), the wall's stresses differ by twice the
/// pressure less the ring's; the ground holds while that difference is within its strength (Tresca's rule,
/// the strength in shear half the unconfined strength), so the ring gives what the rock cannot:
/// max(0, sigma_v - UCS / 2). Rock bolts and a ring that yields, which let a bore through squeezing ground at
/// less, are left out.
pub fn support_pa(r: &Rock, g: f64, cover_m: f64) -> f64 {
    (stress_pa(r, g, cover_m) - r.ucs / 2.0).max(0.0)
}

/// The thickness of a ring of inner radius `a` m that carries an outer pressure `p` Pa at a design stress
/// `sd` Pa, m, at least `t_min`: Lame's thick cylinder, whose inner face bears 2 p b^2 / (b^2 - a^2). None
/// where no thickness can (sd at or below 2 p): the ring's wall, physics.
pub fn ring_m(a: f64, p: f64, sd: f64, t_min: f64) -> Option<f64> {
    if p <= 0.0 {
        return Some(t_min);
    }
    if sd <= 2.0 * p {
        return None;
    }
    let b = a * (sd / (sd - 2.0 * p)).sqrt();
    Some((b - a).max(t_min))
}

/// The pace of a heading at one face by a way of digging, m a day (data/cover.toml), and the pace a shaft is
/// sunk at for that way: a share of the heading's by the same method (a tunnelling machine's shafts are sunk
/// with machine drills).
pub fn pace(how: &str) -> f64 {
    match how {
        "dug by hand" => fig("pace_clay_hand"),
        "dug in a shield" => fig("pace_shield"),
        "blasted, drilled by hand" => fig("pace_blasted_hand"),
        "blasted, drilled by machine" => fig("pace_blasted_machine"),
        "bored by machine" => fig("pace_tbm"),
        _ => panic!("no pace for {how}"),
    }
}
pub fn sink_pace(how: &str) -> f64 {
    let p = match how {
        "dug in a shield" => fig("pace_clay_hand"),
        "bored by machine" => fig("pace_blasted_machine"),
        _ => pace(how),
    };
    p * fig("sink_share")
}

/// The years of building a tunnel `len_km` long under `cover_m` by a way of digging, by shafts or from the
/// portals: (all the years, the years of driving the heading). From the portals two faces drive half the
/// length each. By shafts, one at each kilometre (`len_km - 1` of them) is sunk first, all at once, and then
/// two faces at each shaft and portal drive half a kilometre each.
pub fn years(how: &str, len_km: f64, cover_m: f64, shafts: bool) -> (f64, f64) {
    let p = pace(how);
    let (sink, drive) = if shafts { (cover_m / sink_pace(how), 500.0 / p) } else { (0.0, len_km * 1000.0 / (2.0 * p)) };
    ((sink + drive) / 365.25, drive / 365.25)
}

/// Interest on the money laid out while a work is built, as a share of its cost: half the cost laid out on
/// average, over the years of building, at r compounded, (1 + r)^(years / 2) - 1 (reported, not charged:
/// interest on plant is matter-plant's pass).
pub fn interest_share(r: f64, years: f64) -> f64 {
    (1.0 + r).powf(years / 2.0) - 1.0
}

/// A row of a cover-graded tunnel read back from its product and name: the side table the crate's rules ask
/// for (`Row` is left alone). Its rock, bore, length and cover; its way of digging; by shafts or from the
/// portals; how it is cooled ("" where the rock is cool enough, "cooled by air and water", "cooled by
/// refrigerating plant" or "its hours risen in the heat").
#[derive(Clone, Debug, PartialEq)]
pub struct CoverRow {
    pub rock: String,
    pub bore_m2: f64,
    pub len_km: f64,
    pub cover_m: f64,
    pub how: String,
    pub shafts: bool,
    pub cooling: String,
}

impl CoverRow {
    /// (all the years of building, the years of driving the heading)
    pub fn years(&self) -> (f64, f64) {
        years(&self.how, self.len_km, self.cover_m, self.shafts)
    }
}

/// The access words of a row's name.
pub const BY_SHAFTS: &str = "by shafts";
pub const FROM_PORTALS: &str = "from the portals";

/// Each row of the menu that is a cover-graded tunnel's, by index (None for every other row).
pub fn rows(m: &crate::menu::Menu, pr: &crate::principles::Principles) -> Vec<Option<CoverRow>> {
    let key_of: std::collections::HashMap<usize, &str> = pr.products.iter().map(|p| (p.good, p.key.as_str())).collect();
    let mut out = vec![None; m.rows.len()];
    for (&ri, info) in &pr.info {
        let Some(k) = key_of.get(&info.product) else { continue };
        let parts: Vec<&str> = k.split(':').collect();
        if parts.len() != 6 || parts[1] != "tunnel" {
            continue;
        }
        let num = |s: &str| s.parse::<f64>().unwrap_or(f64::NAN);
        let words: Vec<&str> = info.label.split(", ").collect();
        let Some(at) = words.iter().position(|w| *w == BY_SHAFTS || *w == FROM_PORTALS) else { continue };
        out[ri] = Some(CoverRow { rock: parts[2].to_string(), bore_m2: num(parts[3]), len_km: num(parts[4]), cover_m: num(parts[5]),
            how: words[..at].join(", "), shafts: words[at] == BY_SHAFTS, cooling: words[at + 1..].join(", ") });
    }
    out
}
