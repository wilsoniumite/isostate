//! Wells drilled by the methods of their time (docs/designs/matter-depth.md), filling the era's hook
//! (docs/designs/matter-era.md). Asleep behind `p.era.drilling`; written at build time by `era::build`.
//!
//! **The products.** `prod:drilling:<method>` is a metre of well by the spring pole, the cable tool or the
//! rotary rig, each keyed by its method (`capability::KEYS`, at the method's first use). A metre takes the
//! method's hours (its crew for the rig's hours a metre: the day's hours over the metres a day), its plant
//! (a share of those hours), its work (the rig's power times its load over those hours; a man's kick on the
//! spring pole is work too) bought from muscle or engines by price, the bits worn in the bore's rock
//! (`prod:drill_bits`, a cubic metre of hard rock's worth) and its casing (cast iron for the cable tool,
//! steel for the rotary), whose atoms are built in. Every number is a line of `data/reach.toml`. The rows
//! carry the template `drilling`, whose kind `data/kinds.toml` gives (keyed: its methods are its variants).
//!
//! **The well rows.** Every row that mines an ore of method `well` (oil, gas, native sulphur) or `brine`
//! (lithium) takes metres drilled a kilogram of ore: the band's depth over the well's lifetime output in
//! the method's years (`[[output]]`, a well's tonnes of its fluid's valuable part, over that part's share of
//! the deposit type's ore at its typical grade; a brine's tonnes are of brine). A product carries no atoms,
//! so a well stays nature's. Each well row comes in one variant a method, written here: the row
//! `rules::mine_rows` wrote becomes the first method's that reaches its depth (changed in place, its
//! inputs and its keys only, so indices hold), and the others are added after it. A method's variant is
//! written only for a depth the method ever reached (its `deepest_m`), and is allowed in a year when its
//! key is known and the depth is within the year's well reach (`reach.rs`). So no well row is free of
//! drilling while the switch is on, and gas no longer flows free.
//!
//! **The dedup key** (menu.rs) is left as `mine_rows` wrote it for the row changed in place: it still
//! points at that row, so a later writer of the same free well row would be given the drilled one, and
//! nothing after this writes a drilled well row. The variants are added through `add_row`, so theirs are
//! true; each differs from its sister in its input alone, which the key reads.
//!
//! **Two ways machines come.** Drilling's methods are its hand and machine variants, keyed, so the tasks
//! rule leaves them alone, and their work is energy bought by price: the matter session's decision of 11
//! December on two ways machines come, which the designer may overrule.

use crate::capability::Dug;
use crate::menu::Kind;
use crate::principles::{key, Ctx};
use crate::reach::{self, METHODS};
use crate::Data;

/// The casing each method lines its well with, as a material's good (none for the spring pole).
pub fn casing_of(method: &str) -> Option<&'static str> {
    match method {
        "cable_tool" => Some("mat:cast_iron"),
        "rotary" => Some("mat:steel_025"),
        _ => None,
    }
}

/// A metre of well by a method: (labour h, plant h, work MJ, bits m3 of rock, casing kg), from
/// `data/reach.toml`.
pub fn metre(method: &str) -> (f64, f64, f64, f64, f64) {
    let f = reach::file();
    let r = |w: &str| f.rate(method, w).unwrap_or_else(|| panic!("reach.toml: no {w} for {method}"));
    let rig_h = r("hours_a_day") / r("metres_a_day");
    let labour = r("crew") * rig_h;
    let plant = r("plant_share") * labour;
    let work = r("power_kw") * f.rate(method, "load").unwrap_or(1.0) * rig_h * 3.6;
    let bore = r("bore_m");
    let bits = std::f64::consts::PI * bore * bore / 4.0;
    (labour, plant, work, bits, r("casing_kg_m"))
}

/// The fluid a well's ore is drawn for: "brine" for a brine, otherwise "oil", "gas" or "sulphur" by its
/// first valuable mineral (oil where none of these: a well's fluid this table does not name).
pub fn fluid_of(d: &Data, ore: usize) -> &'static str {
    let o = &d.ores[ore];
    if d.deposits[o.deposit].method == "brine" {
        return "brine";
    }
    let m = &d.mins.list[o.minerals[0].0];
    if m.name == "native sulfur" {
        "sulphur"
    } else if m.class == "gas" {
        "gas"
    } else {
        "oil"
    }
}

/// Metres of well drilled for a kilogram of an ore by a method: the ore's depth over the well's lifetime
/// output of ore, kg. None where the method has no output for the fluid or never reached the depth.
pub fn metres_a_kg(d: &Data, ore: usize, method: &str) -> Option<f64> {
    let o = &d.ores[ore];
    if o.depth_m > reach::deepest_ever(method) {
        return None;
    }
    let fluid = fluid_of(d, ore);
    let out = reach::file().output(method, fluid)?;
    // the valuable part's share of the deposit type's ore at its typical grade (a brine's output is brine)
    let share = if fluid == "brine" { 1.0 } else { d.deposits[o.deposit].minerals.iter().map(|m| m.1).sum::<f64>().clamp(1e-9, 1.0) };
    let ore_kg = out.lifetime_t() * 1000.0 / share;
    Some(o.depth_m.max(0.0) / ore_kg)
}

/// The build part, from `era::build` under `p.era.drilling`: the products and their rows, then every well
/// row's variants by method.
pub fn build(c: &mut Ctx) {
    let d = c.d();
    let work = c.need("work");
    let bits = c.good("prod:drill_bits");
    let mut product = Vec::new();
    for &m in METHODS.iter() {
        let g = c.product("drilling", format!("drilling:{m}"), format!("a metre of well drilled by {}", words(m)), vec![]);
        let (labour, plant, mj, rock, kg) = metre(m);
        let mut ins = vec![(work, mj)];
        if let Some(b) = bits {
            ins.push((b, rock));
        }
        if let Some(cg) = casing_of(m).and_then(|k| c.good(k)) {
            ins.push((cg, kg));
        }
        let req = crate::capability::Req::new(0.0, &[key(m)]);
        c.row("drilling", g, ins, 0.0, (labour, plant), vec![], req, None, None, format!("drill a metre by {}", words(m)));
        product.push(g);
    }
    // the well rows mine_rows wrote, before any variant is added
    let wells: Vec<usize> = (0..c.b.m.rows.len()).filter(|&r| c.b.m.rows[r].class == "mine" && c.b.m.rows[r].req.dug == Dug::Well).collect();
    for r in wells {
        let row = c.b.m.rows[r].clone();
        let Kind::Ore(oi) = c.b.m.goods[row.main].kind else { continue };
        let q = row.out_of(row.main);
        let mut first = true;
        for (k, &m) in METHODS.iter().enumerate() {
            let Some(per_kg) = metres_a_kg(d, oi, m) else { continue };
            let mut v = row.clone();
            v.ins.push((product[k], per_kg * q));
            v.req.keys.push(key(m));
            v.name = format!("{}, drilled by {}", row.name, words(m));
            if first {
                c.b.m.rows[r] = v;
                first = false;
            } else {
                c.b.add(v);
            }
        }
        assert!(!first, "drilling: no method can drill {} (its fluid has no output in data/reach.toml)", row.name);
    }
}

/// A method's name in words.
pub fn words(m: &str) -> &'static str {
    match m {
        "spring_pole" => "the spring pole",
        "cable_tool" => "the cable tool",
        "rotary" => "the rotary rig",
        _ => "an unknown method",
    }
}
