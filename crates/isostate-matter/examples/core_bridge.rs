//! Stage 4, the bridge: the game's sixteen goods of `data/content.toml` and their
//! methods, set beside what matter makes of the same things at the know-how of
//! 1750 and of 1900 (docs/designs/matter-core.md at v0.6.0, "The bridge").
//!
//!   cargo run --profile work -p isostate-matter --example core_bridge -- [--out DIR]
//!   cargo test --profile work -p isostate-matter --test core_bridge -- --nocapture
//!
//! The test (tests/core_bridge.rs) runs the same and prints the table; it fails only
//! if a good of the content has no unit (docs/designs/units.md).
//!
//! With `--heads FILE` (a CSV of good, year, game_kg, game_min, game_max, britain_kg, ...,
//! as docs/designs/units.md describes) it also draws the island's make a head over
//! Britain's, `matter-m2-heads.png` in `--out`.
//!
//! For each good and each date it prints, from the game's content: the method
//! the game would use (the one with the fewest full-chain hours among those known
//! by then), its direct inputs a unit, its full-chain inputs of the land's goods
//! (ore, coal, timber, clay, stone) and its full-chain hours, with and without a
//! charge for its plant; from matter: the cheapest row's chain at the step's
//! prices, the same full-chain inputs, and its full-chain hours. A table of the
//! two, and the ratio of matter's hours to the game's, are written to `--out` as
//! CSV, markdown and a picture.
//!
//! **The era's switches** (docs/designs/matter-mended.md at v0.6.0). Each step's prices are read through era's entry,
//! `era::step_prices`, so `--set p.era.*` reaches the bridge: with every switch off that is
//! `principles::prices` itself, to the bit. With carting on, coal, iron ore, stone and clay are priced at the
//! works (matter-carting's lead is in their mine rows), and the table says so. Machinery is matter-machines'
//! `prod:machinery:general`, machinery in general, the kind docs/designs/matter-machines.md names for the
//! game's machinery good (until 15 December 2026 it was cast iron or mild steel shaped, a stand-in).
//!
//! **Units.** Since 11 December 2026 every good of the content says what a unit
//! weighs, `unit_t` in tonnes, or why it has none, `no_mass` (docs/designs/units.md):
//! grain's unit is a month's bread grain for one, 18.1 kg, and every carted good
//! weighs its `weight` times grain's (a unit of iron 18.1 kg, of ore 32.7 kg, of
//! coal 29 kg, of cloth 5.4 kg). Until then this bridge took a unit to weigh its
//! `weight` in tonnes, as stage 2s took it for haulage (`haul.rs`), and its table on
//! docs/designs/matter-core.md at v0.6.0 is at those units; the column "a unit that would
//! agree" does not depend on the unit chosen. A hand-month is 208 hours (26 days of 8, `haul::HOURS_A_MONTH`). The game's land
//! goods (grain, wool, timber, stone, clay, iron ore, coal) come from Cobb-Douglas
//! sectors with no recipe: their hours a unit are the labour's share of the base
//! price over the base wage, (1 - alpha) p / w, at the content's 1750 numbers for
//! both dates. The game's heat is bought as coal at 2.4 units of heat a unit (the
//! content's own note: heat costs 0.376 a unit at base prices, nearly all coal).

use std::collections::{BTreeMap, HashMap};
use std::io::Write;

use isostate_matter::era;
use isostate_matter::menu::{Kind, Menu};
use isostate_matter::picture::Image;
use isostate_matter::principles::{self, Principles, Settings};
use isostate_matter::solve::Prices;
use isostate_matter::Data;

const HOURS_A_MONTH: f64 = 208.0;
const WAGE: f64 = 2.5;
/// The plant's charge in the game's full-chain hours, a share of the plant a year (the works' hurdle,
/// `hurdle` 0.12, about a tenth).
const PLANT_A_YEAR: f64 = 0.1;
/// The land's goods, whose full-chain inputs are counted on both sides.
const RAW: [&str; 7] = ["iron_ore", "coal", "timber", "charcoal", "clay", "stone", "grain"];

struct Method {
    name: String,
    output: String,
    inputs: Vec<(String, f64)>,
    heat: f64,
    labor: f64,
    capital: Vec<(String, f64)>,
    known: bool,
    target: Option<i64>,
}

struct Game {
    /// Tonnes a unit (the content's `unit_t`); `None` for a good with no mass.
    unit_t: HashMap<String, Option<f64>>,
    /// Why a good has no mass, where it says (the content's `no_mass`).
    no_mass: HashMap<String, String>,
    /// Every good of the content, in its order.
    names: Vec<String>,
    price: HashMap<String, f64>,
    /// land goods: (sector, alpha)
    land: HashMap<String, f64>,
    methods: Vec<Method>,
}

fn table_pairs(v: Option<&toml::Value>) -> Vec<(String, f64)> {
    v.and_then(|t| t.as_table()).map(|t| t.iter().filter_map(|(k, x)| x.as_float().or(x.as_integer().map(|i| i as f64)).map(|f| (k.clone(), f))).collect()).unwrap_or_default()
}

fn num(v: &toml::Value, k: &str) -> Option<f64> {
    v.get(k).and_then(|x| x.as_float().or(x.as_integer().map(|i| i as f64)))
}

/// The game's content, stages 0 to 6 laid as the tree lays them (a later entry of a name changes the
/// keys it writes).
fn read_game() -> Game {
    let v: toml::Value = toml::from_str(include_str!("../../../data/content.toml")).expect("content.toml");
    let mut unit_t = HashMap::new();
    let mut no_mass = HashMap::new();
    let mut names = Vec::new();
    let mut price = HashMap::new();
    for g in v["meta"]["goods"].as_array().unwrap() {
        let n = g["name"].as_str().unwrap().to_string();
        unit_t.insert(n.clone(), num(g, "unit_t"));
        if let Some(why) = g.get("no_mass").and_then(|x| x.as_str()) {
            no_mass.insert(n.clone(), why.to_string());
        }
        names.push(n.clone());
        price.insert(n, num(g, "price").unwrap());
    }
    let mut land = HashMap::new();
    for s in v["sector"].as_array().unwrap() {
        land.insert(s["good"].as_str().unwrap().to_string(), num(s, "alpha").unwrap());
    }
    let mut merged: Vec<toml::map::Map<String, toml::Value>> = Vec::new();
    for m in v["method"].as_array().unwrap() {
        let t = m.as_table().unwrap();
        let name = t["name"].as_str().unwrap();
        if let Some(old) = merged.iter_mut().find(|o| o["name"].as_str() == Some(name)) {
            for (k, x) in t {
                old.insert(k.clone(), x.clone());
            }
        } else {
            merged.push(t.clone());
        }
    }
    let methods = merged.iter().map(|t| {
        let tv = toml::Value::Table(t.clone());
        Method {
            name: t["name"].as_str().unwrap().into(),
            output: t["output"].as_str().unwrap().into(),
            inputs: table_pairs(t.get("inputs")),
            heat: num(&tv, "heat").unwrap_or(0.0),
            labor: num(&tv, "labor").unwrap_or(0.0),
            capital: table_pairs(t.get("capital")),
            known: t.get("known").and_then(|x| x.as_bool()).unwrap_or(false),
            target: t.get("target").and_then(|x| x.as_integer()),
        }
    }).collect();
    Game { unit_t, no_mass, names, price, land, methods }
}

/// The game's full-chain numbers for one date: for each good, the method chosen, its full-chain
/// hand-months (labour only, and with the plant's charge), and its full-chain units of each raw good.
struct GameChain {
    chosen: HashMap<String, Option<usize>>,
    months: HashMap<String, f64>,
    months_plant: HashMap<String, f64>,
    raw: HashMap<String, BTreeMap<String, f64>>,
}

fn known_by(m: &Method, year: i64) -> bool {
    if m.known {
        return true;
    }
    match m.target {
        Some(t) => t <= year,
        // a method found by the island's own thresholds, with no year written: by 1900, not in 1750
        None => year >= 1900,
    }
}

fn game_chain(g: &Game, year: i64) -> GameChain {
    let goods: Vec<String> = ["grain", "wool", "timber", "stone", "clay", "iron_ore", "coal", "charcoal", "iron", "steel", "tools", "cloth", "bricks",
        "machinery", "rails", "services"].iter().map(|s| s.to_string()).collect();
    let mut months: HashMap<String, f64> = HashMap::new();
    let mut plant: HashMap<String, f64> = HashMap::new();
    let mut chosen: HashMap<String, Option<usize>> = HashMap::new();
    for (good, alpha) in &g.land {
        let v = (1.0 - alpha) * g.price[good] / WAGE;
        months.insert(good.clone(), v);
        plant.insert(good.clone(), v);
        chosen.insert(good.clone(), None);
    }
    // the cost recursion over the game's methods: each good's least full-chain months, swept to a fixed point
    for _ in 0..50 {
        for (mi, m) in g.methods.iter().enumerate() {
            if !known_by(m, year) || !goods.contains(&m.output) || g.land.contains_key(&m.output) {
                continue;
            }
            let at = |map: &HashMap<String, f64>, k: &str| map.get(k).copied();
            let mut c = m.labor;
            let mut cp = m.labor;
            let mut ok = true;
            for (k, q) in m.inputs.iter().chain(std::iter::once(&("coal".to_string(), m.heat / 2.4))) {
                if *q == 0.0 {
                    continue;
                }
                match (at(&months, k), at(&plant, k)) {
                    (Some(a), Some(b)) => {
                        c += q * a;
                        cp += q * b;
                    }
                    _ => ok = false,
                }
            }
            for (k, q) in &m.capital {
                match at(&plant, k) {
                    Some(b) => cp += q * b * PLANT_A_YEAR / 12.0,
                    None => {}
                }
            }
            if ok && months.get(&m.output).is_none_or(|&old| c < old - 1e-12) {
                months.insert(m.output.clone(), c);
                plant.insert(m.output.clone(), cp);
                chosen.insert(m.output.clone(), Some(mi));
            }
        }
    }
    // full-chain raw goods by the chosen methods
    let mut raw: HashMap<String, BTreeMap<String, f64>> = HashMap::new();
    for good in &goods {
        let mut need: BTreeMap<String, f64> = BTreeMap::new();
        let mut stack = vec![(good.clone(), 1.0)];
        let mut guard = 0;
        while let Some((k, q)) = stack.pop() {
            guard += 1;
            if guard > 10_000 {
                break;
            }
            if &k != good && RAW.contains(&k.as_str()) {
                *need.entry(k.clone()).or_insert(0.0) += q;
            }
            if let Some(Some(mi)) = chosen.get(&k) {
                let m = &g.methods[*mi];
                for (i, a) in &m.inputs {
                    stack.push((i.clone(), q * a));
                }
                if m.heat > 0.0 {
                    stack.push(("coal".into(), q * m.heat / 2.4));
                }
            }
        }
        raw.insert(good.clone(), need);
    }
    GameChain { chosen, months, months_plant: plant, raw }
}

/// Matter's counterpart of a game's good at a step: the good, a kilogram of which stands for the game's
/// tonne, and the hours added a kilogram for shaping (a tool, a machine, a rail).
fn counterpart(m: &Menu, pr: &Principles, d: &Data, good: &str, year: i64, carted: bool) -> Option<(usize, f64, String)> {
    // with matter-carting's lead on, a mine row's good is the good at the works or the water
    let at = if carted { ", carted to the works" } else { "" };
    let ore = |dep: &str| principles::shallow_typical(d, dep).and_then(|i| m.good(&format!("ore:{i}")));
    let mat = |k: &str| m.good(&format!("mat:{k}"));
    let shaped = |k: &str| -> Option<(usize, f64, String)> {
        let mi = *pr.mat_index.get(k)?;
        let (l, p) = principles::build_hours(&pr.mats[mi], 1.0);
        Some((pr.mats[mi].good, l + p, format!("{} shaped ({:.3} h a kg)", pr.mats[mi].name, l + p)))
    };
    let plain = |g: Option<usize>, label: &str| g.map(|g| (g, 0.0, label.to_string()));
    match good {
        "grain" => plain(m.good("nat:grain"), "grain (wheat), kg"),
        "wool" => plain(mat("wool"), "wool, kg"),
        "timber" => plain(m.good("min:wood (air-dry)"), "wood (air-dry), as cut"),
        "stone" => plain(ore("limestone"), &format!("limestone as quarried{at}")),
        "clay" => plain(ore("fireclay and kaolin"), &format!("fireclay as dug{at}")),
        "iron_ore" => plain(ore("ironstone of the coal measures"), &format!("ironstone of the coal measures, as mined{at}")),
        "coal" => plain(ore("bituminous coal field"), &format!("bituminous coal, as mined{at}")),
        "charcoal" => plain(m.good("nat:charcoal"), "lump charcoal"),
        "iron" => plain(mat("cast_iron"), "cast (pig) iron"),
        "steel" => plain(if year < 1850 { mat("steel_080") } else { mat("steel_025") }, if year < 1850 { "steel of 0.8 % carbon" } else { "steel of 0.25 % carbon" }),
        "tools" => {
            // an implement for a year, a kilogram of the metal it wears
            let g = m.good("prod:implement")?;
            Some((g, f64::NAN, "an implement's kilogram (prod:implement over its metal)".into()))
        }
        "cloth" => {
            let g = m.good("prod:cloth")?;
            Some((g, f64::NAN, "cloth, a kilogram of its fibre woven (prod:cloth over its fibre)".into()))
        }
        "bricks" => plain(mat("brick"), "brick, kg"),
        // matter-machines' machinery in general, a kilogram finished (the game's machinery good, by its page)
        "machinery" => plain(m.good("prod:machinery:general"), "machinery in general, a kg finished (prod:machinery:general)"),
        "rails" => shaped(if year < 1850 { "wrought_iron" } else { "steel_045" }),
        _ => None,
    }
}

/// The gross output of every good the chain to one unit of `t` needs, by each good's cheapest row
/// (by-products thrown away, as the recursion's whole-cost prices take them).
fn gross(m: &Menu, p: &Prices, t: usize) -> Vec<f64> {
    let n = m.goods.len();
    let mut level: HashMap<usize, f64> = HashMap::new();
    let mut need = vec![0.0; n];
    for _ in 0..200 {
        need.iter_mut().for_each(|v| *v = 0.0);
        need[t] = 1.0;
        for (&ri, &x) in &level {
            for &(g, q) in &m.rows[ri].ins {
                need[g] += q * x;
            }
        }
        let mut moved = 0.0f64;
        let mut new_level: HashMap<usize, f64> = HashMap::new();
        for g in 0..n {
            if need[g] <= 0.0 {
                continue;
            }
            if let Some(ri) = p.best[g] {
                let r = &m.rows[ri];
                let q = r.out_of(g) - r.in_of(g);
                if q > 0.0 {
                    *new_level.entry(ri).or_insert(0.0) += need[g] / r.out_of(g).max(1e-300) * (r.out_of(g) / q);
                }
            }
        }
        for (&ri, &x) in &new_level {
            moved = moved.max((x - level.get(&ri).copied().unwrap_or(0.0)).abs());
        }
        level = new_level;
        if moved < 1e-12 {
            break;
        }
    }
    need
}

/// The game's raw good a matter good counts as, for the full-chain inputs (mined or grown, as it leaves
/// the ground: ores, wood, charcoal, grain).
fn raw_of(m: &Menu, d: &Data, g: usize) -> Option<&'static str> {
    match &m.goods[g].kind {
        Kind::Ore(i) => {
            let dep = &d.deposits[d.ores[*i].deposit].name;
            if dep.contains("coal") || dep.contains("anthracite") || dep.contains("lignite") {
                Some("coal")
            } else if dep.contains("iron") || dep.contains("magnetite") {
                Some("iron_ore")
            } else if dep.contains("clay") || dep.contains("kaolin") {
                Some("clay")
            } else if dep.contains("limestone") || dep.contains("dolomite") || dep.contains("sand") {
                Some("stone")
            } else {
                None
            }
        }
        _ => {
            let key = m.index.iter().find(|(_, v)| **v == g).map(|(k, _)| k.as_str()).unwrap_or("");
            match key {
                "nat:charcoal" => Some("charcoal"),
                "min:wood (air-dry)" => Some("timber"),
                "nat:grain" => Some("grain"),
                _ => None,
            }
        }
    }
}

/// One good at one date: matter's hours a unit, the game's, and history's where a read ruler gives one.
#[derive(Clone, Debug)]
pub struct Line {
    pub year: i64,
    pub good: String,
    pub matter: Option<f64>,
    pub game: Option<f64>,
    pub history: Option<f64>,
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let b = run(&args);
    println!("{}", b.md);
    if !b.without_unit.is_empty() {
        eprintln!("goods with no unit and no reason for none: {}", b.without_unit.join(", "));
        std::process::exit(1);
    }
}

/// What the bridge found: its table as markdown, and the goods of the content with
/// neither a mass a unit nor a reason for none.
pub struct Bridge {
    pub md: String,
    pub without_unit: Vec<String>,
    /// every good at each date, for the route's list (examples/mended.rs)
    pub lines: Vec<Line>,
}

/// The bridge at the content's units, written to `--out` where the arguments say.
pub fn run(args: &[String]) -> Bridge {
    let (world, settings, rest) = Settings::from_args(args);
    let out = rest.iter().position(|a| a == "--out").and_then(|i| rest.get(i + 1)).cloned();
    let heads = rest.iter().position(|a| a == "--heads").and_then(|i| rest.get(i + 1)).cloned();
    let d = Data::load(world);
    let t = std::time::Instant::now();
    let (m, pr) = principles::build(&d, &settings);
    eprintln!("menu: {} goods, {} rows, {:.2} s", m.goods.len(), m.rows.len(), t.elapsed().as_secs_f64());
    let game = read_game();
    let goods = ["grain", "wool", "timber", "stone", "clay", "iron_ore", "coal", "charcoal", "iron", "steel", "tools", "cloth", "bricks", "machinery", "rails", "services"];
    let mut csv = String::from("year,good,unit_t,game_method,game_direct,game_raw,game_hours_unit,game_hours_plant_unit,matter_good,matter_row,matter_raw,matter_hours_unit,ratio,ratio_plant,within_two,implied_unit_kg,history_hours_unit,history_ruler\n");
    let mut md = String::from("Matter's hours a unit beside the game's, at the content's units (`unit_t`).\n");
    let without_unit: Vec<String> = game.names.iter().filter(|n| game.unit_t[*n].is_none() && !game.no_mass.contains_key(*n)).cloned().collect();
    let mut ratios: Vec<(i64, &str, f64, f64)> = Vec::new();
    let mut lines: Vec<Line> = Vec::new();
    // the matter good keys of the land's raw goods, for the raw table
    for year in [1750i64, 1900] {
        // the step's prices through era's entry: principles::prices itself with every switch off, else the
        // year's menu priced to its fixed point (its rows' hours and inputs are the year's)
        let cap = era::step_capability(principles::step(&year.to_string()), &settings.era);
        let at = era::step_prices(&m, &d, &pr, &cap);
        let p = at.p;
        let m: &Menu = &at.menu;
        let gc = game_chain(&game, year);
        md.push_str(&format!("\n### {year}\n"));
        if settings.era.any() {
            md.push_str(&format!("\nprices through era's entry: {:?}; {} rounds, {}\n", settings.era, at.rounds, if at.settled { "settled" } else { "not settled" }));
        }
        md.push_str(&format!("\n| good | a unit | the game: method | its inputs a unit | full chain, land's goods a unit | hours a unit (with plant) | matter: what stands for it | its row | full chain, land's goods a unit | hours a unit | matter / game | a unit that would agree | history's hours a unit (its ruler, data/rulers.toml) |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|\n"));
        for good in goods {
            // a good with no mass has no hours a kilogram to set beside its own
            let unit_kg = game.unit_t[good].map(|t| t * 1000.0).unwrap_or(f64::NAN);
            let w = match (game.unit_t[good], game.no_mass.get(good)) {
                (Some(t), _) => format!("{:.1} kg", t * 1000.0),
                (None, Some(why)) => format!("no mass: {why}"),
                (None, None) => "no unit".to_string(),
            };
            let gm = gc.chosen.get(good).copied().flatten();
            let (gname, gdirect) = match gm {
                Some(mi) => {
                    let mm = &game.methods[mi];
                    let mut s: Vec<String> = mm.inputs.iter().map(|(k, q)| format!("{q} {k}")).collect();
                    if mm.heat > 0.0 {
                        s.push(format!("{} heat", mm.heat));
                    }
                    s.push(format!("{} hand-months", mm.labor));
                    (mm.name.clone(), s.join(", "))
                }
                None if game.land.contains_key(good) => (format!("land (alpha {})", game.land[good]), "labour and land".into()),
                None => ("none known".into(), String::new()),
            };
            let graw = gc.raw.get(good).map(|r| r.iter().filter(|x| *x.1 > 1e-9).map(|(k, q)| format!("{q:.2} {k}")).collect::<Vec<_>>().join(", ")).unwrap_or_default();
            let gh = gc.months.get(good).map(|v| v * HOURS_A_MONTH).filter(|_| gm.is_some() || game.land.contains_key(good));
            let ghp = gc.months_plant.get(good).map(|v| v * HOURS_A_MONTH).filter(|_| gm.is_some() || game.land.contains_key(good));
            // matter
            let cp = counterpart(m, &pr, &d, good, year, settings.era.carting);
            let (mlabel, mrow, mraw, mh) = match &cp {
                Some((g, extra, label)) => {
                    let g = *g;
                    let price = p.p[g];
                    // per kilogram of the thing: a product's price over the material it holds
                    let (per_kg, kg_of_thing) = if extra.is_nan() {
                        let r = p.best[g].map(|ri| &m.rows[ri]);
                        let kg: f64 = r.map(|r| {
                            // the material (with atoms) the best row and its member's row take
                            let mut kg = 0.0;
                            for &(i, q) in &r.ins {
                                if !m.goods[i].atoms.is_empty() {
                                    kg += q;
                                } else if let Some(ri2) = p.best[i] {
                                    let r2 = &m.rows[ri2];
                                    kg += q * r2.ins.iter().filter(|x| !m.goods[x.0].atoms.is_empty()).map(|x| x.1).sum::<f64>() / r2.out_of(i).max(1e-300);
                                }
                            }
                            kg
                        }).unwrap_or(f64::NAN);
                        (price / kg, kg)
                    } else {
                        (price + extra, 1.0)
                    };
                    let row = p.best[g].map(|ri| m.rows[ri].name.clone()).unwrap_or("none".into());
                    // land's goods the chain takes, a unit of the game's good
                    let need = gross(m, &p, g);
                    let mut raw: BTreeMap<&str, f64> = BTreeMap::new();
                    for (i, &q) in need.iter().enumerate() {
                        if q > 0.0 && i != g {
                            if let Some(rk) = raw_of(m, &d, i) {
                                if rk != good {
                                    *raw.entry(rk).or_insert(0.0) += q / kg_of_thing * unit_kg / (game.unit_t[rk].unwrap_or(f64::NAN) * 1000.0);
                                }
                            }
                        }
                    }
                    let raws = raw.iter().filter(|x| *x.1 > 1e-4).map(|(k, q)| format!("{q:.2} {k}")).collect::<Vec<_>>().join(", ");
                    (label.clone(), row, raws, if per_kg.is_finite() { Some(per_kg * unit_kg) } else { None })
                }
                None => ("no counterpart".into(), String::new(), String::new(), None),
            };
            let ratio = match (mh, gh) {
                (Some(a), Some(b)) if b > 0.0 => a / b,
                _ => f64::NAN,
            };
            let ratio_p = match (mh, ghp) {
                (Some(a), Some(b)) if b > 0.0 => a / b,
                _ => f64::NAN,
            };
            let within = ratio.is_finite() && (0.5..=2.0).contains(&ratio);
            ratios.push((year, good, ratio, ratio_p));
            let f = |v: Option<f64>| v.map(|x| if x.abs() < 10.0 { format!("{x:.3}") } else { format!("{x:.1}") }).unwrap_or("-".into());
            // the unit's weight at which the two would agree: the game's hours over matter's hours a kg
            let implied = if ratio.is_finite() { unit_kg / ratio } else { f64::NAN };
            let imp = if implied.is_finite() { if implied >= 1000.0 { format!("{:.2} t", implied / 1000.0) } else { format!("{implied:.0} kg") } } else { "-".into() };
            // history's hours a unit: the read ruler of data/rulers.toml marked for this good, nearest the date
            let (hh, hkey) = match isostate_matter::rulers::bridge_hours(good, year as i32) {
                Some((h_t, key, y)) => (Some(h_t * unit_kg / 1000.0), format!("{key} {y}")),
                None => (None, String::new()),
            };
            lines.push(Line { year, good: good.to_string(), matter: mh, game: gh, history: hh });
            md.push_str(&format!("| {good} | {w} | {gname} | {gdirect} | {graw} | {} ({}) | {mlabel} | {mrow} | {mraw} | {} | {} | {imp} | {} |\n", f(gh), f(ghp), f(mh),
                if ratio.is_finite() { format!("{}{}", if ratio < 0.1 { format!("{ratio:.4}") } else { format!("{ratio:.2}") }, if within { "" } else { " (far)" }) } else { "-".into() },
                if hh.is_some() { format!("{} ({hkey})", f(hh)) } else { "-".into() }));
            csv.push_str(&format!("{year},{good},{},{gname},\"{gdirect}\",\"{graw}\",{},{},\"{mlabel}\",\"{mrow}\",\"{mraw}\",{},{ratio:.4},{ratio_p:.4},{within},{implied:.1},{},{hkey}\n",
                unit_kg / 1000.0, f(gh), f(ghp), f(mh), f(hh)));
        }
    }
    if let Some(dir) = out {
        let dir = std::path::Path::new(&dir);
        std::fs::create_dir_all(dir).unwrap();
        std::fs::write(dir.join("bridge.csv"), &csv).unwrap();
        std::fs::write(dir.join("bridge.md"), &md).unwrap();
        picture(&ratios, &dir.join("matter-4-bridge.png"));
        if let Some(h) = &heads {
            heads_picture(&std::fs::read_to_string(h).expect("--heads"), &dir.join("matter-m2-heads.png"));
        }
        let mut f = std::fs::File::create(dir.join("bridge-done.txt")).unwrap();
        writeln!(f, "written").unwrap();
    }
    Bridge { md, without_unit, lines }
}

/// The bridge as a picture: for each good, matter's full-chain hours a unit over the game's, on a log
/// scale from a hundredth to a hundred, at 1750 and 1900; the band of a factor of two shaded.
fn picture(ratios: &[(i64, &str, f64, f64)], path: &std::path::Path) {
    let goods: Vec<&str> = {
        let mut v: Vec<&str> = Vec::new();
        for r in ratios {
            if !v.contains(&r.1) {
                v.push(r.1);
            }
        }
        v
    };
    let (w, h) = (1300usize, 140 + goods.len() * 46);
    let mut img = Image::new(w, h, [255, 255, 255]);
    let (x0, x1) = (260i64, 1240i64);
    let lx = |r: f64| x0 + ((r.log10().clamp(-3.0, 3.0) + 3.0) / 6.0 * (x1 - x0) as f64) as i64;
    img.text(20, 16, "MATTER'S FULL-CHAIN HOURS A UNIT OVER THE GAME'S (LOG), 1750 AND 1900", 3, [20, 20, 20]);
    img.text(20, 42, "SHADED: WITHIN A FACTOR OF TWO. ROUND: 1750, SQUARE: 1900. HOLLOW: THE GAME'S HOURS WITH ITS PLANT CHARGED", 2, [80, 80, 80]);
    let top = 80i64;
    let bottom = top + goods.len() as i64 * 46;
    img.rect(lx(0.5), top, lx(2.0), bottom, [222, 240, 222]);
    for e in -3..=3 {
        let x = lx(10f64.powi(e));
        img.line(x, top, x, bottom, if e == 0 { [90, 90, 90] } else { [215, 215, 215] });
        let label = match e {
            -3 => "1/1000".to_string(),
            -2 => "1/100".into(),
            -1 => "1/10".into(),
            0 => "1".into(),
            _ => format!("{}", 10i64.pow(e as u32)),
        };
        img.text(x as usize - 10, bottom as usize + 8, &label, 2, [60, 60, 60]);
    }
    for (gi, g) in goods.iter().enumerate() {
        let y = top + gi as i64 * 46 + 23;
        img.text(20, y as usize - 6, &g.to_uppercase().replace('_', " "), 3, [30, 30, 30]);
        img.line(x0, y, x1, y, [240, 240, 240]);
        for r in ratios.iter().filter(|r| r.1 == *g) {
            let c = if r.0 == 1750 { [196, 90, 40] } else { [40, 90, 170] };
            let dy = if r.0 == 1750 { -8 } else { 8 };
            if r.2.is_finite() {
                let x = lx(r.2);
                if r.0 == 1750 {
                    for yy in -6i64..=6 {
                        for xx in -6i64..=6 {
                            if xx * xx + yy * yy <= 36 {
                                img.set((x + xx) as usize, (y + dy + yy) as usize, c);
                            }
                        }
                    }
                } else {
                    img.rect(x - 6, y + dy - 6, x + 6, y + dy + 6, c);
                }
            }
            if r.3.is_finite() {
                let x = lx(r.3);
                img.frame(x - 7, y + dy - 7, x + 7, y + dy + 7, c);
            }
        }
    }
    img.save(path).unwrap();
    eprintln!("{}", path.display());
}

/// The island's make a head a year over Britain's at the content's units, on a log scale, for each good
/// and year of the CSV (good, year, game_kg, game_min, game_max, britain_kg, ...): a dot for the eight
/// areas' mean and a bar from the least to the greatest. A row with no British figure is left empty.
fn heads_picture(csv: &str, path: &std::path::Path) {
    let rows: Vec<Vec<&str>> = csv.lines().skip(1).map(|l| l.split(',').collect()).filter(|r: &Vec<&str>| r.len() >= 6).collect();
    let mut goods: Vec<&str> = Vec::new();
    for r in &rows {
        if !goods.contains(&r[0]) {
            goods.push(r[0]);
        }
    }
    let years = ["1760", "1800", "1850", "1900"];
    let colours = [[196u8, 90, 40], [200, 160, 30], [60, 140, 80], [40, 90, 170]];
    let band = 22i64 * years.len() as i64 + 16;
    let (w, h) = (1300usize, 150 + goods.len() * band as usize);
    let mut img = Image::new(w, h, [255, 255, 255]);
    let (x0, x1) = (260i64, 1240i64);
    let lx = |r: f64| x0 + ((r.log10().clamp(-3.0, 1.0) + 3.0) / 4.0 * (x1 - x0) as f64) as i64;
    img.text(20, 16, "WHAT THE ISLAND MAKES A HEAD OVER WHAT BRITAIN MADE, AT THE CONTENT'S UNITS (LOG)", 3, [20, 20, 20]);
    img.text(20, 42, "SETTLED START, THE GATE'S EIGHT AREAS: DOT THE MEAN, BAR THE LEAST TO THE GREATEST. SHADED: WITHIN A FACTOR OF TWO", 2, [80, 80, 80]);
    let mut lx_key = 20usize;
    for (y, c) in years.iter().zip(colours) {
        img.rect(lx_key as i64, 62, lx_key as i64 + 12, 74, c);
        img.text(lx_key + 18, 64, y, 2, [60, 60, 60]);
        lx_key += 90;
    }
    let top = 90i64;
    let bottom = top + goods.len() as i64 * band;
    img.rect(lx(0.5), top, lx(2.0), bottom, [222, 240, 222]);
    for e in -3..=1 {
        let x = lx(10f64.powi(e));
        img.line(x, top, x, bottom, if e == 0 { [90, 90, 90] } else { [215, 215, 215] });
        let label = match e {
            -3 => "1/1000",
            -2 => "1/100",
            -1 => "1/10",
            0 => "1",
            _ => "10",
        };
        img.text(x as usize - 10, bottom as usize + 8, label, 2, [60, 60, 60]);
    }
    for (gi, g) in goods.iter().enumerate() {
        let y0 = top + gi as i64 * band;
        img.text(20, (y0 + band / 2 - 6) as usize, &g.to_uppercase(), 3, [30, 30, 30]);
        img.line(x0, y0, x1, y0, [235, 235, 235]);
        for (yi, (yr, c)) in years.iter().zip(colours).enumerate() {
            let y = y0 + 12 + yi as i64 * 22;
            let Some(r) = rows.iter().find(|r| r[0] == *g && r[1] == *yr) else { continue };
            let num = |i: usize| r.get(i).and_then(|v| v.trim().parse::<f64>().ok());
            let (Some(mean), Some(lo), Some(hi), Some(b)) = (num(2), num(3), num(4), num(5)) else { continue };
            if b <= 0.0 {
                continue;
            }
            img.rect(lx(lo / b), y - 1, lx(hi / b), y + 1, c);
            let x = lx(mean / b);
            for yy in -6i64..=6 {
                for xx in -6i64..=6 {
                    if xx * xx + yy * yy <= 36 {
                        img.set((x + xx) as usize, (y + yy) as usize, c);
                    }
                }
            }
        }
    }
    img.save(path).unwrap();
    eprintln!("{}", path.display());
}
