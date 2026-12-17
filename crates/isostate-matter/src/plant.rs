//! Plant as goods with a life (docs/designs/matter-plant-bills.md, "What matter does with a bill"; the hooks' contract is docs/designs/matter-era.md at v0.6.0):
//! wear made and taken as a product, interest at r charged as hours, and what is built carried from decade to
//! decade. Asleep behind `p.era.plant`. Its build-time rows, which make `prod:plant:<key>` (the plant of a works
//! able to make one unit of its good a year, worn for a year) from a bill's goods and building hours over its
//! life, carry the template `plant`, whose kind `data/kinds.toml` already gives.
//!
//! Four parts, each taking its bills as an argument so that a test can give its own:
//!
//! - **The build** (`build_with`, from `era::build` under the switch): for each bill, a product
//!   `prod:plant:<key>` and its one row, which takes the bill's goods and building hours over the bill's life.
//!   Every atom the goods hold is built into the works and leaves as "built in" waste (as `Ctx::row` does for
//!   every template). A bill is for each unit of the row's own good made a year (`plant_bills::Bill`'s doc), so
//!   nothing here converts a unit.
//! - **The year's pass** (`year_pass_with`, the last of `era::menu_at`'s): a row with a bill takes, for each
//!   unit of its main good, one unit of its plant product (times the least size's factor), in place of its
//!   stated plant hours; its `plant` hours then hold the interest alone, r times the bill's value at the decade
//!   before's prices, a price only. A row of the durable table (`DURABLE`), which already takes its plant's wear
//!   as inputs, gains the interest on the stock behind that wear and nothing else. A row with neither keeps its
//!   stated plant hours, counted (`Census`).
//! - **The reader** (`charge`): what a bill costs a unit, as the product taken and the interest in hours, given
//!   the bill's value at the prices and r. The one convention, which the labour piece calls for machines' plant.
//! - **The carry** (`Carry`): the plant standing by row, from decade to decade; the new plant that growth needs
//!   beyond what stands, added to the next decade's demand; the least size's factor by row.
//!
//! Left as hours, not this module's: the spatial programme's plant (`sites_solve.rs`, `sites_lp.rs`) and the
//! bench's (`bench.rs`). Not in the durable table, each for its reason: a lamp's bulb (its life in hours and no
//! use a year stated; at any use its life is about a year, so the stock behind a unit of light is about one
//! year's wear), the flame lamps' brass and glass (no life stated), an edge cutting wood and a machining tool
//! (a wear a year or a kilogram is stated, the stock behind it is not), boilers, pipes and vessels as such (they
//! are the stock of the rows that take them; a steam engine's boiler is in the table through the engine), the
//! canal's cut and the earth road (no life: an earth road is mended, five hours a metre), and timber's renewals
//! in `materials.rs` (a material's own, read where the material is built in).

use std::cell::Cell;
use std::collections::BTreeMap;
use std::sync::{Arc, OnceLock};

use crate::capability::Req;
use crate::era::EraCtx;
use crate::history::Solve;
use crate::menu::Menu;
use crate::plant_bills::{self, Bill};
use crate::principles::{Ctx, Principles};
use crate::Data;

// ---------------------------------------------------------------- settings of the method

/// The least size's damping: each decade the factor moves this share of the way to its target, in the
/// logarithm. A setting of the method, not a fact. (A step's tolerance, 1e-6 of a price, and its cap of 50
/// rounds are `era::STEP_TOL` and `era::STEP_ROUNDS`, settings of the method too.)
pub const LEAST_DAMPING: f64 = 0.5;

/// The way into a cycle: each plant product has a second row, which buys the plant at this many times its
/// price the decade before. The cost recursion prices from above, starting every good at no price, so it
/// cannot open a cycle such as iron's works being made of iron (no row of either could ever be priced first);
/// this row gives the cycle a price to start from, and the recursion then falls to the cycle's own fixed
/// point, where the row made of goods is the cheaper and the way in is never chosen. Ten makes it dearer by
/// more than the logit's thirty widths (`history::shares`), so that it never takes a share either. A setting
/// of the method, not a fact; the example reports any decade in which a way in is used.
pub const WAY_IN_MARKUP: f64 = 10.0;

/// The years of a decade of the run (`history::decades`), over which new plant is spread.
pub const YEARS_A_DECADE: f64 = 10.0;

/// The traffic a metre of track is written for: carriage.rs :42, "thirty years of a million tonnes a year"
/// (millions of tonnes a year).
pub const TRACK_MT_A_YEAR: f64 = 1.0;

/// The hours a year an engine runs where its writer gives its life in hours and no use a year:
/// machines.rs :427 and :433 (the stationary steam engine, 25 years of 4,000 hours) and :513 (dynamos and
/// motors, 20 years of 4,000 hours). Read for the internal combustion engines, whose writer states none.
pub const ENGINE_HOURS_A_YEAR: f64 = 4000.0;

// ---------------------------------------------------------------- the bills, and where they come from

/// Where the bills come from: every bill there is, and a row's bill. The crate's own are `plant_bills`'
/// (`BILLS`); a test or an example may lend another for the length of a call (`with_source`).
#[derive(Clone, Copy)]
pub struct Source {
    pub name: &'static str,
    pub all: fn() -> Vec<Bill>,
    pub for_row: fn(&Menu, &Data, &Principles, usize) -> Option<Bill>,
}

/// The crate's bills, `plant_bills`'.
pub const BILLS: Source = Source { name: "plant_bills", all: plant_bills::bills, for_row: plant_bills::bill_for };

thread_local! {
    static LENT: Cell<Option<Source>> = const { Cell::new(None) };
}

/// The bills this thread reads: a source lent by `with_source`, or the crate's own.
pub fn source() -> Source {
    LENT.with(|l| l.get()).unwrap_or(BILLS)
}

/// Run `f` with this thread reading the bills from `s` (the build, the year's pass and the carry alike), and
/// the thread's own source back afterwards. For tests and examples: the run is on the calling thread.
pub fn with_source<T>(s: Source, f: impl FnOnce() -> T) -> T {
    struct Back(Option<Source>);
    impl Drop for Back {
        fn drop(&mut self) {
            LENT.with(|l| l.set(self.0));
        }
    }
    let _back = Back(LENT.with(|l| l.replace(Some(s))));
    f()
}

/// Why a bill cannot be used (a life of nought, a number that is not one), or None if it can.
pub fn refusal(b: &Bill) -> Option<String> {
    if b.key.is_empty() {
        return Some("a bill with no key".into());
    }
    if !(b.life_years.is_finite() && b.life_years > 0.0) {
        return Some(format!("a life of {} years", b.life_years));
    }
    if !(b.build_hours.is_finite() && b.build_hours >= 0.0) {
        return Some(format!("{} building hours", b.build_hours));
    }
    if !(b.least.is_finite() && b.least >= 0.0) {
        return Some(format!("a least size of {}", b.least));
    }
    if let Some((k, q)) = b.goods.iter().find(|x| !(x.1.is_finite() && x.1 >= 0.0)) {
        return Some(format!("{q} of {k}"));
    }
    None
}

/// A bill's product key: `prod:plant:<key>`.
pub fn product_key(bill_key: &str) -> String {
    format!("prod:plant:{bill_key}")
}

// ---------------------------------------------------------------- the build

/// The build part, from `era::build` under `p.era.plant`: a product and its row for each bill, from this
/// thread's source.
pub fn build(c: &mut Ctx) {
    build_with(c, &source());
}

/// The build with its bills given: for each bill a row of the menu asks for (each key once, the first row's
/// bill), then each bill the source lists that no row asked for yet (so that rows written later, by the
/// inventions, may find their product), a product `prod:plant:<key>` and its row. Nothing with the switch off.
/// A bill that cannot be used, or that names a good this world lacks, is written to `Principles.failed` and
/// builds nothing; its rows keep their plant hours. Returns the rows written.
pub fn build_with(c: &mut Ctx, src: &Source) -> Vec<usize> {
    if !c.s().era.plant {
        return Vec::new();
    }
    let mut list: Vec<Bill> = Vec::new();
    let mut seen: BTreeMap<String, ()> = BTreeMap::new();
    for r in 0..c.b.m.rows.len() {
        if c.b.m.rows[r].class == "plant" {
            continue;
        }
        if let Some(b) = (src.for_row)(&c.b.m, c.d(), &c.p, r) {
            if seen.insert(b.key.clone(), ()).is_none() {
                list.push(b);
            }
        }
    }
    for b in (src.all)() {
        if seen.insert(b.key.clone(), ()).is_none() {
            list.push(b);
        }
    }
    let mut out = Vec::new();
    for b in &list {
        if let Some(r) = write_bill(c, b) {
            out.push(r);
        }
    }
    out
}

fn write_bill(c: &mut Ctx, b: &Bill) -> Option<usize> {
    if let Some(why) = refusal(b) {
        c.p.failed.push(format!("plant: {}: {why}", b.key));
        return None;
    }
    let mut ins = Vec::new();
    for (k, q) in &b.goods {
        // a pure metal's material is its element's good (`mat:lead`), resolved as inventions.rs and plant_bills::good_of do
        match c.good(k).or_else(|| k.strip_prefix("mat:").and_then(|x| c.p.mat(x)).map(|x| x.good)) {
            Some(g) => ins.push((g, q / b.life_years)),
            None => {
                c.p.failed.push(format!("plant: {}: this world has no {k}", b.key));
                return None;
            }
        }
    }
    let prod = c.product("plant", format!("plant:{}", b.key), format!("the plant of a works making a unit a year, worn a year ({})", b.key),
        vec![("life_years", b.life_years), ("least", b.least)]);
    let has_goods = !ins.is_empty();
    let r = c.row("plant", prod, ins, 0.0, (b.build_hours / b.life_years, 0.0), vec![], Req::default(), None, None, format!("plant of {}", b.key));
    if r.is_none() {
        c.p.failed.push(format!("plant: {}: its row could not be written", b.key));
        return None;
    }
    if has_goods {
        // the way in (`WAY_IN_MARKUP`): no goods, its hours set by each year's pass; closed until then, by taking
        // as much of the product as it gives (a row that gives no more than it takes has no price in either solver)
        c.row("plant", prod, vec![], 1.0, (0.0, 0.0), vec![], Req::default(), None, None, format!("plant of {}{WAY_IN}", b.key));
    }
    r
}

/// The end of a way in's name (`WAY_IN_MARKUP`).
pub const WAY_IN: &str = ": the way in";

// ---------------------------------------------------------------- the durable table

/// A row that already takes its plant's wear as inputs, written by `machines.rs` or `carriage.rs`: it gains
/// the interest on the stock behind that wear (r times each input's amount times its life in years, at the
/// decade before's prices) and never a second wear. Each entry's lives are its writer's, cited by file and line
/// at the hooks' commit; a life its writer gives in hours, kilometres or tonnes becomes years only by a use a
/// year that is stated, and where none is, the entry says "estimated, because ...".
pub struct Durable {
    pub name: &'static str,
    /// the row's class (a template's rows have the template's name)
    pub class: &'static str,
    /// the key of the good the row is written for, or a prefix ending in `*`
    pub makes: &'static str,
    pub writer: &'static str,
    /// "" where every life is the writer's own; otherwise why it is estimated
    pub estimated: &'static str,
    /// the row's durable inputs: (index into the row's inputs, life in years); empty where the entry does not
    /// claim the row
    pub stock: fn(&Seen, usize) -> Vec<(usize, f64)>,
}

/// What a durable entry may read of a row.
pub struct Seen<'a> {
    pub m: &'a Menu,
    pub pr: &'a Principles,
    /// each good's key in the menu
    pub keys: &'a [String],
}

impl Seen<'_> {
    fn mat(&self, g: usize) -> Option<&crate::materials::Mat> {
        self.pr.mat_of_good.get(&g).map(|&i| &self.pr.mats[i])
    }
    /// The row's inputs that are materials, each at one life.
    fn materials(&self, r: usize, life: f64) -> Vec<(usize, f64)> {
        self.m.rows[r].ins.iter().enumerate().filter(|(_, x)| self.mat(x.0).is_some()).map(|(i, _)| (i, life)).collect()
    }
    /// The row's inputs that are not energy goods (work, heat, electricity), each at one life.
    fn not_energy(&self, r: usize, life: f64) -> Vec<(usize, f64)> {
        self.m.rows[r].ins.iter().enumerate().filter(|(_, x)| !self.m.goods[x.0].is_energy()).map(|(i, _)| (i, life)).collect()
    }
    /// The row's inputs whose key starts with `prefix`, each at one life.
    fn keyed(&self, r: usize, prefix: &str, life: f64) -> Vec<(usize, f64)> {
        self.m.rows[r].ins.iter().enumerate().filter(|(_, x)| self.keys[x.0].starts_with(prefix)).map(|(i, _)| (i, life)).collect()
    }
}

fn steam_engine(s: &Seen, r: usize) -> Vec<(usize, f64)> {
    s.not_energy(r, 25.0)
}

fn ic_engine(s: &Seen, r: usize) -> Vec<(usize, f64)> {
    let n = &s.m.rows[r].name;
    let hours = if n.starts_with("petrol") { 3000.0 } else if n.starts_with("diesel") { 10_000.0 } else { return Vec::new() };
    s.materials(r, hours / ENGINE_HOURS_A_YEAR)
}

fn dynamo_or_motor(s: &Seen, r: usize) -> Vec<(usize, f64)> {
    s.not_energy(r, 20.0)
}

fn water(s: &Seen, r: usize) -> Vec<(usize, f64)> {
    s.not_energy(r, 30.0)
}

fn wind(s: &Seen, r: usize) -> Vec<(usize, f64)> {
    let mut v = s.keyed(r, "prod:canvas", 10.0);
    v.extend(s.materials(r, 30.0));
    v
}

fn implement(s: &Seen, r: usize) -> Vec<(usize, f64)> {
    let Some(m) = s.pr.info.get(&r).and_then(|i| i.mat).map(|i| &s.pr.mats[i]) else { return Vec::new() };
    let brittle = m.tens < 0.5 * m.comp;
    let life = 3.0 * (m.hv / 1500.0).sqrt() * if brittle { 0.5 } else { 1.0 };
    s.materials(r, life)
}

fn track(s: &Seen, r: usize) -> Vec<(usize, f64)> {
    let row = &s.m.rows[r];
    let Some(a) = s.keys[row.main].strip_prefix("prod:track:").and_then(|a| a.parse::<f64>().ok()) else { return Vec::new() };
    let Some(m) = s.pr.info.get(&r).and_then(|i| i.mat).map(|i| &s.pr.mats[i]) else { return Vec::new() };
    if row.ins.len() < 2 || row.ins[0].0 != m.good {
        return Vec::new();
    }
    // the rail: its life in millions of tonnes (carriage.rs :66), renewed at thirty years if sooner (:67)
    let brittle = m.tens < 0.5 * m.comp;
    let life_mt = 30.0 * (m.hv / 1000.0).powi(2) * (10.0 / a) * if m.family == "wood" { 0.02 } else if brittle { 0.1 } else { 1.0 };
    let mut v = vec![(0, life_mt.min(30.0) / TRACK_MT_A_YEAR)];
    // the sleepers, by their material (carriage.rs :53)
    let sleeper = match s.mat(row.ins[1].0).map(|x| x.key.as_str()) {
        Some("hardwood") => 15.0,
        Some("reinforced_concrete") => 50.0,
        Some("steel_025") => 40.0,
        _ => return Vec::new(),
    };
    v.push((1, sleeper));
    // the ballast, 1.5 t a metre for each 30 million tonnes (carriage.rs :72)
    if row.ins.len() >= 3 {
        v.push((2, 30.0 / TRACK_MT_A_YEAR));
    }
    v
}

fn road(s: &Seen, r: usize) -> Vec<(usize, f64)> {
    let row = &s.m.rows[r];
    // lives in millions of tonnes carried, carriage.rs :97-100; the earth road has none (it is mended)
    let mt = match s.keys[row.main].as_str() {
        "prod:road:macadam" => 3.0,
        "prod:road:setts" => 20.0,
        "prod:road:tarmac" => 10.0,
        "prod:road:concrete" => 50.0,
        _ => return Vec::new(),
    };
    let traffic = s.pr.settings.traffic_mt;
    if !(traffic.is_finite() && traffic > 0.0) {
        return Vec::new();
    }
    s.not_energy(r, mt / traffic)
}

fn wagon(s: &Seen, r: usize) -> Vec<(usize, f64)> {
    s.materials(r, 30.0)
}

fn cart(s: &Seen, r: usize) -> Vec<(usize, f64)> {
    if s.m.rows[r].name.starts_with("a horse and cart") { s.materials(r, 10.0) } else { Vec::new() }
}

fn lorry(s: &Seen, r: usize) -> Vec<(usize, f64)> {
    if s.m.rows[r].name.starts_with("a lorry") { s.materials(r, 10.0) } else { Vec::new() }
}

fn ship(s: &Seen, r: usize) -> Vec<(usize, f64)> {
    s.keyed(r, "prod:ship:", 25.0)
}

fn aeroplane(s: &Seen, r: usize) -> Vec<(usize, f64)> {
    s.keyed(r, "prod:aircraft:", 20.0)
}

/// The durable table: the rows that already take their plant's wear as inputs, each life its writer's.
pub const DURABLE: &[Durable] = &[
    Durable { name: "steam engine: its boiler and its body", class: "engine", makes: "prod:work:steam",
        writer: "machines.rs :427-428 and :433 (a boiler and a body for 25 years of 4,000 hours), :456-457 (the take)",
        estimated: "", stock: steam_engine },
    Durable { name: "internal combustion engine: its body", class: "engine", makes: "prod:work:ic",
        writer: "machines.rs :463-468 (petrol 3,000 hours, diesel 10,000)",
        estimated: "estimated, because write_engines states no hours a year for these engines: the 4,000 hours a year it states for the stationary steam engine (:427) and for dynamos and motors (:513) is taken, so the petrol engine lasts 0.75 years and the diesel 2.5",
        stock: ic_engine },
    Durable { name: "dynamo", class: "engine", makes: "prod:electricity:dynamo",
        writer: "machines.rs :513 (20 years of 4,000 hours)", estimated: "", stock: dynamo_or_motor },
    Durable { name: "motor", class: "engine", makes: "prod:work:motor",
        writer: "machines.rs :513 (20 years of 4,000 hours)", estimated: "", stock: dynamo_or_motor },
    Durable { name: "water wheel and water turbine", class: "water", makes: "prod:work:water:*",
        writer: "machines.rs :550 and :556 (30 years of 4,000 hours), :577 (the take)", estimated: "", stock: water },
    Durable { name: "windmill and wind turbine", class: "wind", makes: "prod:work:wind",
        writer: "machines.rs :582 (the frame over 30 years), :584 (the canvas over 10)", estimated: "", stock: wind },
    Durable { name: "implement", class: "tool", makes: "prod:implement",
        writer: "machines.rs :405-406 (3 kg lasting 3 sqrt(hardness / 1,500 MPa) years, half that if brittle)", estimated: "", stock: implement },
    Durable { name: "track: rails, sleepers and ballast", class: "track", makes: "prod:track:*",
        writer: "carriage.rs :42 (a million tonnes a year, renewed at thirty years), :53 (sleepers' years), :66-67 (the rail's life), :72 (ballast over 30 million tonnes)",
        estimated: "", stock: track },
    Durable { name: "road surface", class: "road", makes: "prod:road:*",
        writer: "carriage.rs :97-100 (macadam 3, setts 20, tarmac 10 and concrete 50 million tonnes carried)",
        estimated: "estimated, because carriage.rs states no traffic a year for a road: the settings' traffic over a way, p.traffic_mt (principles.rs :161, a million tonnes a year, the traffic write_track states for track at carriage.rs :42), is taken",
        stock: road },
    Durable { name: "railway wagon", class: "carriage", makes: "prod:carriage:rail",
        writer: "carriage.rs :122-123 and :148 (thirty years of 50,000 km)", estimated: "", stock: wagon },
    Durable { name: "cart", class: "carriage", makes: "prod:carriage:road",
        writer: "carriage.rs :122-123 (a cart ten years of 5,000 km), :160", estimated: "", stock: cart },
    Durable { name: "lorry", class: "carriage", makes: "prod:carriage:road",
        writer: "carriage.rs :161 (10.0 * 50_000.0 km)",
        estimated: "estimated, because the doc at carriage.rs :122-123 gives no years for a lorry: its literal at :161 is read, in the doc's own pattern of years times kilometres a year, as ten years of 50,000 km",
        stock: lorry },
    Durable { name: "ship", class: "carriage", makes: "prod:carriage:sea",
        writer: "carriage.rs :188-189 (a hull lasts 25 years at sea half its days), :233", estimated: "", stock: ship },
    Durable { name: "aeroplane", class: "carriage", makes: "prod:carriage:air",
        writer: "carriage.rs :254 (3,000 hours a year for 20 years), :291", estimated: "", stock: aeroplane },
];

fn names(pattern: &str, key: &str) -> bool {
    match pattern.strip_suffix('*') {
        Some(p) => key.starts_with(p),
        None => pattern == key,
    }
}

/// Each good's key in a menu.
pub fn good_keys(m: &Menu) -> Vec<String> {
    let mut k = vec![String::new(); m.goods.len()];
    for (key, &g) in &m.index {
        k[g] = key.clone();
    }
    k
}

/// The durable entry that claims row `r`, and the row's durable inputs (index, life in years), or None.
pub fn durable_of(s: &Seen, r: usize) -> Option<(usize, Vec<(usize, f64)>)> {
    let row = &s.m.rows[r];
    for (e, d) in DURABLE.iter().enumerate() {
        if d.class != row.class || !names(d.makes, &s.keys[row.main]) {
            continue;
        }
        let v = (d.stock)(s, r);
        if !v.is_empty() {
            return Some((e, v));
        }
    }
    None
}

// ---------------------------------------------------------------- each row's plan

/// A row's bill as the pass reads it.
#[derive(Clone, Debug)]
pub struct RowBill {
    pub key: String,
    /// the product `prod:plant:<key>`, and the row that makes it
    pub prod: usize,
    pub maker: usize,
    pub life: f64,
    pub least: f64,
    pub estimated: bool,
}

/// What the pass does to a row.
#[derive(Clone, Debug)]
pub enum Plan {
    /// nothing: the row keeps its stated plant hours
    Plain,
    /// it takes its plant product and pays the interest on its bill
    Billed(RowBill),
    /// a row of the durable table: (entry, the stock a unit of the row's activity: good, amount, life in years)
    Durable(usize, Vec<(usize, f64, f64)>),
    /// a bill the build did not write a product for (written to `Principles.failed`, or a row written after
    /// the build under a key no earlier row had): the row keeps its plant hours
    Unbuilt(String),
}

/// Every row's plan, a side table beside `m.rows`.
#[derive(Clone, Debug, Default)]
pub struct RowBills {
    pub plan: Vec<Plan>,
    /// rows of the durable table that the source gave a bill too: the bill is set aside (no plant is charged
    /// both ways)
    pub set_aside: usize,
    pub source: &'static str,
    /// each plant product's way in (`WAY_IN_MARKUP`): (its row, the product)
    pub ways_in: Vec<(usize, usize)>,
}

impl RowBills {
    /// The plans from this thread's source.
    pub fn of(m: &Menu, d: &Data, pr: &Principles) -> RowBills {
        RowBills::with(m, d, pr, &source())
    }

    /// The plans from a given source. A row of class `plant` (the build's own) has none.
    pub fn with(m: &Menu, d: &Data, pr: &Principles, src: &Source) -> RowBills {
        let keys = good_keys(m);
        let seen = Seen { m, pr, keys: &keys };
        let mut maker: BTreeMap<usize, usize> = BTreeMap::new();
        let mut ways_in = Vec::new();
        for (r, row) in m.rows.iter().enumerate() {
            if row.class == "plant" {
                if row.name.ends_with(WAY_IN) {
                    ways_in.push((r, row.main));
                } else {
                    maker.entry(row.main).or_insert(r);
                }
            }
        }
        let mut out = RowBills { plan: Vec::with_capacity(m.rows.len()), set_aside: 0, source: src.name, ways_in };
        for r in 0..m.rows.len() {
            let row = &m.rows[r];
            if row.class == "plant" {
                out.plan.push(Plan::Plain);
                continue;
            }
            let bill = (src.for_row)(m, d, pr, r);
            if let Some((e, v)) = durable_of(&seen, r) {
                if bill.is_some() {
                    out.set_aside += 1;
                }
                out.plan.push(Plan::Durable(e, v.into_iter().map(|(i, life)| (row.ins[i].0, row.ins[i].1, life)).collect()));
                continue;
            }
            let Some(b) = bill else {
                out.plan.push(Plan::Plain);
                continue;
            };
            if let Some(why) = refusal(&b) {
                out.plan.push(Plan::Unbuilt(format!("{}: {why}", b.key)));
                continue;
            }
            let prod = m.good(&product_key(&b.key));
            match prod.and_then(|g| maker.get(&g).map(|&mk| (g, mk))) {
                Some((prod, mk)) => out.plan.push(Plan::Billed(RowBill { key: b.key, prod, maker: mk, life: b.life_years, least: b.least, estimated: b.estimated })),
                None => out.plan.push(Plan::Unbuilt(format!("{}: no product built", b.key))),
            }
        }
        out
    }

    /// Rows with a bill whose product stands.
    pub fn billed(&self) -> usize {
        self.plan.iter().filter(|p| matches!(p, Plan::Billed(_))).count()
    }
}

// ---------------------------------------------------------------- the reader

/// What a bill costs each unit of the row's good (`charge`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Charge {
    /// the plant product taken, units of `prod:plant:<key>` (one unit: the plant of a works making a unit a
    /// year, worn for a year): the least size's factor, one where least size does not bind
    pub take: f64,
    /// the wear's cost at the prices, hours: what the product taken costs (value over life, times the factor)
    pub wear_h: f64,
    /// the interest, hours: r times the bill's value, times the factor; a price only
    pub interest_h: f64,
}

/// The convention, one reader: what a bill whose value at the prices is `value_h` (its goods at the prices and
/// its building hours, for each unit of the row's good made a year) and whose life is `life` years costs each
/// unit of the row's good, at a rate `r` and a least size's factor `factor` (one or more). The wear is goods,
/// taken as the product; the interest is r times the whole bill's value, a price only, entered as hours. So
/// a unit pays (r + 1/life) of the bill. A value, life, factor or rate that is not a number never makes the
/// charge nought: the interest is then infinite and the row cannot be chosen. A negative rate is taken as
/// nought.
pub fn charge(value_h: f64, life: f64, r: f64, factor: f64) -> Charge {
    let f = if factor.is_finite() && factor >= 1.0 { factor } else { 1.0 };
    if !(value_h.is_finite() && value_h >= 0.0 && life.is_finite() && life > 0.0 && r.is_finite()) {
        return Charge { take: f, wear_h: f64::INFINITY, interest_h: f64::INFINITY };
    }
    Charge { take: f, wear_h: f * value_h / life, interest_h: f * r.max(0.0) * value_h }
}

/// A bill's value at prices `p`, hours, from its goods by key: each good's amount at its price, and its
/// building hours. Infinite where a good is not in the menu or has no price. Goods are found as
/// `plant_bills::good_of` finds them (a pure metal's material is its element's good).
pub fn bill_value(m: &Menu, pr: &Principles, b: &Bill, p: &[f64]) -> f64 {
    let mut v = b.build_hours;
    for (k, q) in &b.goods {
        let x = plant_bills::good_of(m, pr, k).and_then(|(g, _)| p.get(g).copied()).unwrap_or(f64::INFINITY);
        if !x.is_finite() {
            return f64::INFINITY;
        }
        v += q * x;
    }
    v
}

/// The same value from the product's price: one unit of `prod:plant:<key>` is a year's wear of the bill, so
/// the bill is worth its life times the product's price.
pub fn product_value(life: f64, p_product: f64) -> f64 {
    if p_product.is_finite() { life * p_product } else { f64::INFINITY }
}

/// The value of a durable row's stock a unit of its activity at prices `p`: each durable input's amount
/// times its life times its price. Infinite where an input has no price.
pub fn stock_value(stock: &[(usize, f64, f64)], p: &[f64]) -> f64 {
    let mut v = 0.0;
    for &(g, q, life) in stock {
        let x = p.get(g).copied().unwrap_or(f64::INFINITY);
        if !x.is_finite() {
            return f64::INFINITY;
        }
        v += q * life * x;
    }
    v
}

// ---------------------------------------------------------------- the year's pass

/// What a pass did, by row.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Census {
    /// rows taking their plant product and paying interest on its bill
    pub billed: usize,
    /// rows of the durable table paying interest on their stock
    pub durable: usize,
    /// rows of either that the year allows, held this decade (they keep their stated plant hours and take no
    /// product): a good of the bill or the stock had no price the decade before (a row the year does not allow
    /// is not counted)
    pub held: usize,
    /// rows with a bill the build did not write: they keep their plant hours
    pub unbuilt: usize,
    /// rows with no bill keeping stated plant hours above nought
    pub plain: usize,
    /// rows whose least size's factor is above one
    pub least: usize,
}

/// The plant pass of the year's menu, the last of `era::menu_at`'s, from this thread's source and the carry's
/// least sizes.
pub fn year_pass(cx: &EraCtx, m: &mut Menu) {
    let rb = cx.carry.plant.bills_for(cx, m);
    year_pass_with(cx, m, &rb, &cx.carry.plant.least);
}

/// The pass with its plans and least sizes given (`least` by row; empty, or at a step, for none): each row
/// with a bill takes its plant product for each unit it makes, in place of its plant hours, which then hold
/// its interest at `cx.s.r` on the bill's value at the decade before's prices (`cx.before.p`); each row of the
/// durable table adds the interest on its stock to its plant hours. Nothing with the switch off.
pub fn year_pass_with(cx: &EraCtx, m: &mut Menu, rb: &RowBills, least: &[f64]) -> Census {
    let mut c = Census::default();
    if !cx.s.plant {
        return c;
    }
    let p = &cx.before.p;
    let r = cx.s.r;
    for &(w, prod) in &rb.ways_in {
        // opened at ten times the product's price the decade before; left closed where it had none
        let x = p.get(prod).copied().unwrap_or(f64::INFINITY);
        if x.is_finite() {
            let row = &mut m.rows[w];
            row.ins.retain(|i| i.0 != prod);
            row.labour = WAY_IN_MARKUP * x * row.out_of(prod);
        }
    }
    for (i, plan) in rb.plan.iter().enumerate().take(m.rows.len()) {
        let row = &mut m.rows[i];
        match plan {
            Plan::Billed(b) => {
                let f = if cx.at_step { 1.0 } else { least.get(i).copied().unwrap_or(1.0) };
                let ch = charge(product_value(b.life, p.get(b.prod).copied().unwrap_or(f64::INFINITY)), b.life, r, f);
                if !ch.interest_h.is_finite() {
                    // held: the bill had no price the decade before, so this decade the row keeps its stated plant
                    // hours and takes no product (pricing it out would close the cycle through its own goods for
                    // good: an ore crushed in works of steel, steel made of crushed ore)
                    if cx.cap.allows(&row.req) {
                        c.held += 1;
                    }
                    continue;
                }
                let q = row.out_of(row.main);
                row.ins.push((b.prod, q * ch.take));
                row.plant = q * ch.interest_h;
                c.billed += 1;
                if ch.take > 1.0 {
                    c.least += 1;
                }
            }
            Plan::Durable(_, stock) => {
                let v = stock_value(stock, p);
                if v.is_finite() {
                    row.plant += r.max(0.0) * v;
                    c.durable += 1;
                } else {
                    // held as a row with a bill is: its stated plant hours stand this decade
                    if cx.cap.allows(&row.req) {
                        c.held += 1;
                    }
                }
            }
            Plan::Unbuilt(_) => c.unbuilt += 1,
            Plan::Plain => {
                if row.plant > 0.0 {
                    c.plain += 1;
                }
            }
        }
    }
    c
}

// ---------------------------------------------------------------- the carry

/// What one decade's carry did.
#[derive(Clone, Debug, Default)]
pub struct Built {
    pub year: i32,
    /// new plant by row, in units of the row's activity it can serve
    pub new: Vec<(usize, f64)>,
    /// the demand added to each year of the next decade, by good: (good, amount a year, from a bill (true) or
    /// from the durable table (false))
    pub demand: Vec<(usize, f64, bool)>,
    /// least sizes that swung: (row, output of the decade, its factor before, its target, its factor after),
    /// where the factor turned back, moving the other way from the decade before by more than a hundredth of
    /// itself each time (a factor moving steadily toward its target is no swing)
    pub swings: Vec<(usize, f64, f64, f64, f64)>,
}

/// Plant's part of the carry: the plant standing by row, the new plant the next decade must build, and the
/// least size's factor by row. Its accounting, for a row with a bill or of the durable table, in units of the
/// row's activity: what stands at a decade's start is S; the decade runs at X; the plant in use, min(S, X), is
/// renewed through the product (or the durable inputs) as it wears, so the carry adds only growth, max(0, X -
/// S), built over the next decade's years (one decade late: the carry sees a decade's activities only once it
/// is solved); what stands idle, max(0, S - X), wears 1/life a year with nothing renewing it. So S' = X +
/// max(0, S - X) (1 - 1/life)^10. The run's first decade starts with what it needs (S = X). A steady activity
/// adds no new plant after its first decade.
#[derive(Clone, Debug, Default)]
pub struct Carry {
    bills: OnceLock<Arc<RowBills>>,
    /// the plant standing by row, after the last decade told (empty before the first)
    pub standing: Vec<f64>,
    /// the least size's factor by row, for the next decade (empty: one), and its last move, in the logarithm
    pub least: Vec<f64>,
    pub least_moved: Vec<f64>,
    /// the demand to add to each year of the next decade, by good (empty: none)
    pub pending: Vec<f64>,
    /// what each decade built
    pub log: Vec<Built>,
}

impl Carry {
    /// The plans this carry reads: computed once, from this thread's source, on the first menu it is shown
    /// (or taken from the decade's snapshot that computed them). One carry serves one menu's run.
    pub fn bills_for(&self, cx: &EraCtx, m: &Menu) -> Arc<RowBills> {
        if let Some(b) = self.bills.get() {
            return b.clone();
        }
        if let Some(b) = cx.carry.plant.bills.get() {
            return self.bills.get_or_init(|| b.clone()).clone();
        }
        self.bills.get_or_init(|| Arc::new(RowBills::of(m, cx.d, cx.pr))).clone()
    }

    /// New plant for growth, as demand by good, or None.
    pub fn extra_demand(&self, cx: &EraCtx, m: &Menu) -> Option<Vec<f64>> {
        let _ = (cx, m);
        self.extra_demand_with()
    }

    /// The pending demand, or None where it is nought everywhere.
    pub fn extra_demand_with(&self) -> Option<Vec<f64>> {
        if self.pending.iter().any(|&x| x > 0.0) { Some(self.pending.clone()) } else { None }
    }

    /// Told what the year did.
    pub fn after_year(&mut self, cx: &EraCtx, m: &Menu, s: &Solve) {
        let rb = self.bills_for(cx, m);
        // a row held this decade (its bill had no price the decade before) took no product: what it adds is built
        // as its stated plant hours say, as with plant off, so no product is demanded for it
        let held: Vec<bool> = (0..m.rows.len()).map(|i| matches!(rb.plan.get(i), Some(Plan::Billed(b)) if m.rows[i].in_of(b.prod) <= 0.0)).collect();
        self.after_year_held(cx.year, m, &rb, &s.x, &held);
    }

    /// Told a decade's activities `x` (by row) on its menu `m`, with the plans `rb`: the new plant for its growth
    /// becomes the next decade's pending demand, what stands is carried on, and each least size's factor moves
    /// toward its target.
    pub fn after_year_with(&mut self, year: i32, m: &Menu, rb: &RowBills, x: &[f64]) {
        self.after_year_held(year, m, rb, x, &[]);
    }

    /// `after_year_with`, with the rows held this decade (`held` by row; empty for none): what stands is carried
    /// for them as for any row, but their new plant is not demanded as their product.
    pub fn after_year_held(&mut self, year: i32, m: &Menu, rb: &RowBills, x: &[f64], held: &[bool]) {
        let n = m.rows.len();
        let first = self.standing.is_empty();
        if first {
            self.standing = vec![0.0; n];
            self.least = vec![1.0; n];
            self.least_moved = vec![0.0; n];
        }
        let mut pending = vec![0.0; m.goods.len()];
        let mut built = Built { year, ..Built::default() };
        for (i, plan) in rb.plan.iter().enumerate().take(n) {
            let life = match plan {
                Plan::Billed(b) => b.life,
                Plan::Durable(_, st) => mean_life(st),
                _ => continue,
            };
            let xi = x.get(i).copied().filter(|v| v.is_finite() && *v > 0.0).unwrap_or(0.0);
            let s = self.standing[i];
            let new = if first { 0.0 } else { (xi - s).max(0.0) };
            let keep = if life.is_finite() && life >= 1.0 { (1.0 - 1.0 / life).powf(YEARS_A_DECADE) } else { 0.0 };
            self.standing[i] = xi + (s - xi).max(0.0) * keep;
            let row = &m.rows[i];
            if new > 0.0 {
                built.new.push((i, new));
                match plan {
                    Plan::Billed(_) if held.get(i).copied().unwrap_or(false) => {}
                    Plan::Billed(b) => {
                        // the works for `new` more of activity: new x q units of the good a year, at the least size's
                        // factor, worth `life` years of the product
                        let units = new * row.out_of(row.main) * self.least[i] * b.life / YEARS_A_DECADE;
                        pending[b.prod] += units;
                        built.demand.push((b.prod, units, true));
                    }
                    Plan::Durable(_, st) => {
                        for &(g, q, l) in st {
                            let amt = new * q * l / YEARS_A_DECADE;
                            pending[g] += amt;
                            built.demand.push((g, amt, false));
                        }
                    }
                    _ => {}
                }
            }
            if let Plan::Billed(b) = plan {
                // the least size: the decade's output against one least works, lagged into the next decade and damped
                let out = xi * row.out_of(row.main);
                let target = if b.least > 0.0 && out > 0.0 { (b.least / out).max(1.0) } else { 1.0 };
                let f0 = self.least[i];
                let f1 = (f0.ln() + LEAST_DAMPING * (target.ln() - f0.ln())).exp();
                let f1 = if f1.is_finite() && f1 >= 1.0 { f1 } else { 1.0 };
                let moved = f1.ln() - f0.ln();
                let last = self.least_moved[i];
                if moved * last < 0.0 && moved.abs() > 0.01 && last.abs() > 0.01 {
                    built.swings.push((i, out, f0, target, f1));
                }
                self.least[i] = f1;
                self.least_moved[i] = moved;
            }
        }
        self.pending = pending;
        self.log.push(built);
    }
}

/// A durable stock's life, its parts weighted by amount times life (the longest-lived parts are most of
/// what stands).
fn mean_life(st: &[(usize, f64, f64)]) -> f64 {
    let w: f64 = st.iter().map(|x| x.1 * x.2).sum();
    if w > 0.0 { st.iter().map(|x| x.1 * x.2 * x.2).sum::<f64>() / w } else { 1.0 }
}

// ---------------------------------------------------------------- test values

/// Bills for tests and examples: TEST VALUES, NOT THE GAME'S, read against no source. They give a few kinds
/// a bill of iron, stone and timber so that the mechanism can be seen working before the real bills land.
pub mod test_values {
    use super::*;

    /// (kind, goods for each kg of the row's good made a year, building hours for each kg a year, life in
    /// years, least works in kg a year). Test values.
    pub const BILLS: &[(&str, &[(&str, f64)], f64, f64, f64)] = &[
        ("ironworks", &[("mat:cast_iron", 0.2), ("mat:ashlar", 1.0), ("mat:softwood", 0.1)], 0.05, 30.0, 1.0e6),
        ("steelmaking", &[("mat:wrought_iron", 0.2), ("mat:fireclay_brick", 0.5)], 0.05, 25.0, 1.0e7),
        ("underground mines", &[("mat:softwood", 0.02), ("mat:wrought_iron", 0.005)], 0.002, 20.0, 1.0e7),
        ("roasting and smelting", &[("mat:cast_iron", 0.05), ("mat:fireclay_brick", 0.3)], 0.02, 20.0, 1.0e5),
        ("food", &[("mat:ashlar", 0.05), ("mat:softwood", 0.01)], 0.001, 40.0, 1.0e5),
    ];

    fn bill(i: usize) -> Bill {
        let (k, goods, h, life, least) = BILLS[i];
        let least = if NO_LEAST.with(|c| c.get()) { 0.0 } else { least };
        Bill { key: k.into(), goods: goods.iter().map(|&(g, q)| (g.to_string(), q)).collect(), build_hours: h, life_years: life, least, estimated: true }
    }

    fn all() -> Vec<Bill> {
        (0..BILLS.len()).map(bill).collect()
    }

    fn for_row(m: &Menu, d: &Data, pr: &Principles, r: usize) -> Option<Bill> {
        let k = crate::kinds::kind_of(m, d, pr, r)?;
        let name = &crate::kinds::all()[k].name;
        BILLS.iter().position(|b| b.0 == name).map(bill)
    }

    /// The test bills as a source. Test values, not the game's.
    pub const SOURCE: Source = Source { name: "test values", all, for_row };

    thread_local! {
        static NO_LEAST: Cell<bool> = const { Cell::new(false) };
    }

    fn all_no_least() -> Vec<Bill> {
        NO_LEAST.with(|c| c.set(true));
        let v = all();
        NO_LEAST.with(|c| c.set(false));
        v
    }

    fn for_row_no_least(m: &Menu, d: &Data, pr: &Principles, r: usize) -> Option<Bill> {
        NO_LEAST.with(|c| c.set(true));
        let b = for_row(m, d, pr, r);
        NO_LEAST.with(|c| c.set(false));
        b
    }

    /// The same test bills with no least size, so that the wear and the interest can be seen apart from it.
    /// Test values, not the game's.
    pub const SOURCE_NO_LEAST: Source = Source { name: "test values, no least size", all: all_no_least, for_row: for_row_no_least };
}
