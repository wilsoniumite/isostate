//! The export (docs/designs/goods.md, pieces 1 to 3): one command writes every file of `data/matter/`, the
//! world the game plays, from matter, the game's tree and one file of choices made by hand.
//!
//! ```text
//! cargo run -p isostate-matter -- compile [--check]
//! ```
//!
//! It runs in two parts. The compile (`compile.rs`) writes the tree's 30 goods and the foundry's six trades
//! from the hand file, as it always has. Then the export takes every further good the game plays from matter:
//! the finished goods a person chose (`[[pick]]` in `data/choices.toml`), and upstream of them every good of
//! matter that changes hands. A good changes hands when two or more works buy it, or a household does; a step
//! that one works alone buys (an ore, a broken ore, a concentrate) is folded into that works' card, which then
//! digs its own ground. Each good's card is matter's first row that makes it, folded down to the world's goods:
//! its hours, its inputs, its heat, the ground it digs, and its plant bill with the hours to build it. Its price
//! is the cards' own cost recursion at the game's wage, the compile's rule. Its name is matter's key.
//!
//! Then it refuses what is false, naming the good: a good with no maker or no buyer, a card that makes mass, a
//! raw good with no ground under it, and a return on plant in the opening year outside the band.
//!
//! The same inputs give the same bytes: `tests/export.rs` fails when the files in git differ from what this
//! writes.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::compile::{self, Acc, Arm, Folder, GGood, GMethod, GSector, Game, Map, Matter, Rule, Scale, HOURS_A_MONTH};
use crate::menu::Kind;

// ------------------------------------------------------------------------------------------------ the choices

/// `crates/isostate-matter/data/choices.toml`: every choice of the export made by hand, each with its reason.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Choices {
    pub base: Base,
    pub opening: BTreeMap<String, f64>,
    pub load: Load,
    pub pick: Vec<Pick>,
    pub skip: Skip,
    pub land: Vec<LandGood>,
    pub field: BTreeMap<String, String>,
    #[serde(default)]
    pub label: BTreeMap<String, String>,
    pub need: Needs,
    pub food: BTreeMap<String, f64>,
    pub group: Vec<GroupRule>,
    pub refuse: Refuse,
    #[serde(default)]
    pub task_use: Vec<TaskUse>,
    #[serde(default)]
    pub buyer: Vec<Buyer>,
    #[serde(default)]
    pub idea: Vec<Idea>,
    #[serde(default)]
    pub way: Vec<Way>,
    pub hand: crate::hand_way::Rule,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Base {
    pub trades: Vec<String>,
    pub plant_bills: Vec<String>,
    pub fixed_inputs: Vec<String>,
    pub land_alone: Vec<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Load {
    /// months of its inputs a works with no plant bill of matter's holds in stock, as its plant beside
    /// its hands' tools
    pub stock_months: f64,
    pub kg: f64,
    pub fold_depth: usize,
    pub massless_hours: f64,
    pub decay: f64,
    pub food_decay: f64,
    /// the least works of a row whose plant no source sizes, in hands at the skill it is found with: a shop
    /// where a hand can work the row (`hand_way::marks`), else a factory (`compile::Sizes`)
    pub shop_hands: f64,
    pub factory_hands: f64,
    /// months of its hands' wages a trade of the hand holds in tools
    pub tool_months: f64,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pick {
    pub need: String,
    pub keys: Vec<String>,
    pub why: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Skip {
    pub kinds: Vec<String>,
    pub keys: Vec<String>,
    pub pieces: Vec<String>,
}

/// A good the export grows on land rather than in a works: its land sector.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LandGood {
    pub key: String,
    pub sector: String,
    pub row: String,
    pub measured: String,
    pub field: String,
    pub class: String,
    pub label: String,
    pub square: String,
    pub district: String,
    pub why: String,
    /// A mine on its deposit (goods.md, piece 4): written by the export for every ore dug, and in the
    /// choices for a works that stands on its ground (a saltern on the brine or the shore). Its sector digs,
    /// is worked as the mines are, and has the tree's iron mine's alpha; the ore of its ground its card takes
    /// is folded, never bought (`Folder::soil`).
    #[serde(default)]
    pub mine: bool,
    /// For a mine: the first decade of matter's row, and the method of its first buyer where no buyer is
    /// known in 1750 (the ore begins with it).
    #[serde(skip)]
    pub year: Option<i32>,
    #[serde(skip)]
    pub begins: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Needs {
    pub quote: BTreeMap<String, f64>,
    pub ration_mcal: f64,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GroupRule {
    pub section: String,
    pub label: String,
    #[serde(default)]
    pub kinds: Vec<String>,
    #[serde(default)]
    pub keys: Vec<String>,
    #[serde(default)]
    pub starts: Vec<String>,
    #[serde(default)]
    pub pieces: Vec<String>,
    #[serde(default)]
    pub need: Vec<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Refuse {
    pub mass_slack: f64,
    pub least_return: f64,
    pub most_return: f64,
}

/// A machine of the tasks' table made by a works of the export: the `[[use]]` block written in place of the
/// compile's, with `{good}` standing for the good's name.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TaskUse {
    pub name: String,
    pub key: String,
    pub text: String,
    /// ideas the machine's works waits on beyond its inputs' (it is then unknown in 1750 whatever matter says)
    #[serde(default)]
    pub needs: Vec<String>,
}

/// A buyer of a good outside the cards: a machine in the tasks' table, which the core's works and carters buy.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Buyer {
    pub key: String,
    pub who: String,
}

/// An idea of the tree (`data/content.toml`: a works, an invention or one of medicine's) as the Matter
/// world finds it (docs/designs/schedule.md): not before history's year, after the ideas it waited on in
/// history, which the export writes as its parents, and while the region makes the goods it waited on, which
/// it names and never counts.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Idea {
    pub name: String,
    #[serde(default)]
    pub needs: Vec<String>,
    /// the goods of its practice, by name: found only while the region makes each of them
    #[serde(default)]
    pub uses: Vec<String>,
    /// what history says it waited on, written above it in the world
    pub why: String,
}

/// Another way of making a good the export already writes (the ores-and-metals piece, 21 December 2026): matter's
/// row `row` for the good, with the goods named in `fold` made by the rows named there in place of the cheapest.
/// A metal history won from several ores is a works for each ore, so a region that holds any of them can make
/// it. The way is written as the method `make_<good>_<name>`; the ores it takes are dug by mines of their own.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Way {
    /// matter's key of the good it makes ("el:Pb")
    pub good: String,
    /// the method's name after the good's ("make_el_pb_" and this)
    pub name: String,
    /// the works' label
    pub label: String,
    /// matter's row that makes the good
    pub row: String,
    /// matter's key of a good on the way down, and the row of matter's that makes it in this works
    #[serde(default)]
    pub fold: BTreeMap<String, String>,
    /// history's year of the way, from its source, where matter's rows allow it earlier: not found before it
    #[serde(default)]
    pub year: Option<i32>,
    /// the source, opened and named, or the words "picked by hand": written above the method
    pub why: String,
}

pub fn read_choices(text: &str) -> Result<Choices, String> {
    toml::from_str(text).map_err(|e| format!("data/choices.toml: {e}"))
}

// ------------------------------------------------------------------------------------------------ the files

/// The files of `data/matter/` the export writes, by name, and what it found on the way.
pub struct Export {
    pub files: Vec<(String, String)>,
    pub notes: Vec<String>,
}

pub const WRITTEN: [&str; 6] = ["content.toml", "tasks.toml", "market_tasks.toml", "groups.toml", "markets.csv", "by_hand.toml"];

/// The repository's root: the folder above `crates/` from this crate.
pub fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

fn read(p: &Path) -> Result<String, String> {
    std::fs::read_to_string(p).map(|s| s.replace("\r\n", "\n")).map_err(|e| format!("{}: {e}", p.display()))
}

// ------------------------------------------------------------------------------------------------ names

/// The game's name of matter's good `g`: matter's key, with `prod:`, `prod:inv:` and `nat:` left off and
/// every other mark a `_`; for an ore, a broken ore or a mixture (`ore:36`, `crushed:36`, `mix:...`), matter's
/// own name of the good, since their keys are places in a list or a make-up. Names stay as long as matter keeps its keys and names, whatever rows are added.
pub fn game_name(mx: &Matter, g: usize) -> String {
    let key = mx.key(g);
    let kind = key.split(':').next().unwrap_or("");
    // an ore's and a broken ore's number is its place in matter's list of deposits, which moves; a mixture's key
    // is its make-up to seven figures: both are named by matter's own name of the good
    let text = if matches!(kind, "ore" | "crushed" | "mix") {
        let name = &mx.hm.goods[g].name;
        if name.starts_with(kind) { name.clone() } else { format!("{kind}_{name}") }
    } else {
        key.strip_prefix("prod:inv:").or_else(|| key.strip_prefix("prod:")).or_else(|| key.strip_prefix("nat:")).unwrap_or(&key).to_string()
    };
    slug(&text)
}

fn slug(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.ends_with('_') && !out.is_empty() {
            out.push('_');
        }
    }
    out.trim_end_matches('_').to_string()
}

// ------------------------------------------------------------------------------------------------ the base

/// The compile's part: the tree's goods and the foundry's trades, with the base flags of the choices.
struct BaseWorld {
    written: compile::Written,
    hand: compile::Hand,
    /// the game as a run plays it with the overlay laid: the tree, then the compile's goods, methods, sectors
    game: Game,
    overlay: String,
    tasks: String,
    /// the tree's inventions by name (`[[tech]]` of data/content.toml), which are ideas of the game as its
    /// works are
    techs: BTreeSet<String>,
    /// those of them known in 1750
    techs_known: BTreeSet<String>,
    /// the year each of the tree's inventions says it is aimed at (`target`), the last it writes, and the first
    /// decade of matter's row for each of the compile's works
    tech_targets: BTreeMap<String, i64>,
    /// history's year of first use of each idea it names (`data/abroad_history.toml`, `[idea]`)
    abroad: BTreeMap<String, i64>,
}

fn base_world(mx: &mut Matter, root: &Path, ch: &Choices) -> Result<BaseWorld, String> {
    let data = root.join("crates").join("isostate-matter").join("data");
    let content = read(&root.join("data").join("content.toml"))?;
    let tasks = read(&root.join("data").join("tasks.toml"))?;
    let mut hand = read(&data.join("hand.toml"))?;
    let list = |v: &[String]| toml::Value::try_from(v).map_err(|e| e.to_string());
    hand.insert_str(0, &format!("fixed_inputs = {}\nland_alone = {}\n", list(&ch.base.fixed_inputs)?, list(&ch.base.land_alone)?));
    for f in ch.base.trades.iter().chain(&ch.base.plant_bills) {
        hand.push('\n');
        hand.push_str(&read(&data.join(f))?);
    }
    if compile::read_hand(&hand)?.trade.iter().any(|t| t.row == crate::soap::ROW) {
        crate::soap::add(mx)?;
    }
    let arm = Arm { sizes: Some(sizes(mx, ch)?), ..Arm::default() };
    let written = compile::compile_with_opening(mx, &content, &tasks, &hand, &arm, "(the tree's own)", None).map_err(|e| format!("the compile: {e}"))?;
    let file = |n: &str| written.files.iter().find(|(k, _)| k == n).map(|(_, t)| t.clone()).ok_or(format!("the compile wrote no {n}"));
    let overlay = file("content.toml")?;
    if let Ok(dir) = std::env::var("ISOSTATE_EXPORT_DEBUG") {
        let _ = std::fs::write(Path::new(&dir).join("overlay.toml"), &overlay);
    }
    let ctasks = file("tasks.toml")?;
    let mut game = compile::read_game(&content)?;
    lay(&mut game, &overlay)?;
    // the hand file as the compile left it: each trade adds its good's and method's entries
    let mut h = compile::read_hand(&hand)?;
    let mut traded = compile::read_game(&content)?;
    for t in std::mem::take(&mut h.trade) {
        t.add(mx, &mut traded, &mut h)?;
    }
    for t in std::mem::take(&mut h.technique) {
        t.add(mx, &mut traded, &mut h)?;
    }
    let tree: Vec<toml::Value> = toml::from_str::<toml::Value>(&content).map_err(|e| format!("data/content.toml: {e}"))?.get("tech").and_then(|t| t.as_array()).cloned().unwrap_or_default();
    let techs = tree.iter().filter_map(|t| t.get("name").and_then(|n| n.as_str()).map(str::to_string)).collect();
    // the year each aims at, and whether it is known in 1750, as the last entry of its name says; and the first
    // decade of matter's row for the compile's own works
    let (mut tech_targets, mut known) = (BTreeMap::new(), BTreeMap::new());
    for t in &tree {
        let Some(n) = t.get("name").and_then(|n| n.as_str()) else { continue };
        if let Some(y) = t.get("target").and_then(|y| y.as_integer()) {
            tech_targets.insert(n.to_string(), y);
        }
        if let Some(k) = t.get("known").and_then(|k| k.as_bool()) {
            known.insert(n.to_string(), k);
        }
    }
    let techs: BTreeSet<String> = techs;
    let techs_known: BTreeSet<String> = known.into_iter().filter(|(_, k)| *k).map(|(n, _)| n).collect();
    for c in &written.cards {
        tech_targets.entry(c.method.clone()).or_insert(c.year as i64);
    }
    let abroad: toml::Value = toml::from_str(&read(&data.join("abroad_history.toml"))?).map_err(|e| format!("data/abroad_history.toml: {e}"))?;
    let abroad = abroad.get("idea").and_then(|t| t.as_table()).ok_or("data/abroad_history.toml: no [idea]")?.iter()
        .map(|(n, y)| y.as_integer().map(|y| (n.clone(), y)).ok_or(format!("data/abroad_history.toml: {n} is no year"))).collect::<Result<_, _>>()?;
    Ok(BaseWorld { written, hand: h, game, overlay, tasks: ctasks, techs, techs_known, tech_targets, abroad })
}

/// Lays an overlay's goods, sectors and methods over a game by name, as `tree.world` does.
fn lay(game: &mut Game, overlay: &str) -> Result<(), String> {
    let v: toml::Value = toml::from_str(overlay).map_err(|e| format!("overlay: {e}"))?;
    let num = |t: &toml::Value, k: &str| t.get(k).and_then(|x| x.as_float().or(x.as_integer().map(|i| i as f64)));
    let pairs = |t: &toml::Value, k: &str| t.get(k).and_then(|x| x.as_table()).map(|t| t.iter().filter_map(|(k, x)| x.as_float().or(x.as_integer().map(|i| i as f64)).map(|f| (k.clone(), f))).collect::<BTreeMap<_, _>>());
    for t in v["meta"]["goods"].as_array().ok_or("overlay: no goods")? {
        let name = t["name"].as_str().ok_or("overlay: a good with no name")?;
        let i = match game.goods.iter().position(|g| g.name == name) {
            Some(i) => i,
            None => {
                game.goods.push(GGood { name: name.into(), ..GGood::default() });
                game.goods.len() - 1
            }
        };
        let g = &mut game.goods[i];
        if let Some(x) = num(t, "weight") {
            g.weight = x;
        }
        if let Some(x) = num(t, "price") {
            g.price = x;
        }
        if let Some(x) = num(t, "unit_t") {
            g.unit_t = Some(x);
        }
    }
    for t in v.get("sector").and_then(|s| s.as_array()).into_iter().flatten() {
        let name = t["name"].as_str().ok_or("overlay: a sector with no name")?;
        let s = game.sectors.iter_mut().find(|s| s.name == name).ok_or_else(|| format!("overlay: no sector {name} in the tree"))?;
        if let Some(x) = num(t, "alpha") {
            s.alpha = x;
        }
        if let Some(x) = num(t, "A") {
            s.a = x;
        }
    }
    for t in v.get("method").and_then(|s| s.as_array()).into_iter().flatten() {
        let name = t["name"].as_str().ok_or("overlay: a method with no name")?;
        let i = match game.methods.iter().position(|m| m.name == name) {
            Some(i) => i,
            None => {
                game.methods.push(GMethod { name: name.into(), a0: 1.0, ..GMethod::default() });
                game.methods.len() - 1
            }
        };
        let m = &mut game.methods[i];
        if let Some(s) = t.get("output").and_then(|x| x.as_str()) {
            m.output = s.into();
        }
        if let Some(p) = pairs(t, "inputs") {
            m.inputs = p;
        }
        if let Some(p) = pairs(t, "capital") {
            m.capital = p;
        }
        if let Some(b) = t.get("fixed_inputs").and_then(|x| x.as_bool()) {
            m.fixed_inputs = b;
        }
        if let Some(b) = t.get("known").and_then(|x| x.as_bool()) {
            m.known = b;
        }
        for (k, slot) in [("heat", &mut m.heat), ("labor", &mut m.labor), ("K0", &mut m.k0), ("A0", &mut m.a0)] {
            if let Some(x) = num(t, k) {
                *slot = x;
            }
        }
    }
    Ok(())
}

// ------------------------------------------------------------------------------------------------ the goods

/// One of matter's goods the export makes a market of, with its card.
#[derive(Clone, Debug, Default)]
pub struct Good {
    pub g: usize,
    pub key: String,
    pub name: String,
    pub label: String,
    /// the first of matter's decades with a row that makes it, and that row
    pub year: i32,
    pub row: usize,
    /// matter's units in one load, and the load's kilograms (None: the good has no mass)
    pub per: f64,
    pub kg: Option<f64>,
    /// the household need it serves, where it is a finished good
    pub need: Option<String>,
    /// grown on land: its sector
    pub land: Option<LandGood>,
    pub acc: Acc,
    /// as written: worker-months, the world's goods a load, heat
    pub labor: f64,
    pub inputs: BTreeMap<String, f64>,
    pub heat: f64,
    pub capital: BTreeMap<String, f64>,
    pub bill: String,
    pub k0: f64,
    /// the share of the row's cost this good carries, where the row has other outputs
    pub share: f64,
    pub others: Vec<String>,
    /// the ground the card digs or tills, by field, in its site's own units a load
    pub ground: BTreeMap<String, f64>,
    /// kilograms a load in, out (all of the row's outputs, before the split), and dug from the ground
    pub kg_in: f64,
    pub kg_out: f64,
    pub kg_ground: f64,
    pub price: f64,
    pub known: bool,
    /// matter has no plant bill for the works: its plant is so many months of its output (`no_bill_months`)
    pub no_bill: bool,
    pub extra_needs: Vec<String>,
    /// another way of making the good (`[[way]]`): its method's name and label, and its source
    pub way: Option<(String, String, String)>,
}

impl Good {
    /// The name of the method that makes it by this card.
    pub fn method(&self) -> String {
        match &self.way {
            Some((m, _, _)) => m.clone(),
            None => method_name(&self.name),
        }
    }
}

/// Each of matter's goods' first decade and row: the first decade whose cost recursion makes it, by its best
/// row there (capture49's walk, now in the crate).
fn first_rows(mx: &Matter, cache: &std::cell::RefCell<BTreeMap<i32, crate::solve::Prices>>) -> BTreeMap<usize, (usize, i32)> {
    let mut first = BTreeMap::new();
    for y in (1750..=2050).step_by(10) {
        let p = mx.prices_at(cache, y);
        for (g, r) in p.best.iter().enumerate() {
            let Some(r) = *r else { continue };
            if first.contains_key(&g) || !p.p[g].is_finite() {
                continue;
            }
            let row = &mx.hm.rows[r];
            if row.out_of(g) - row.in_of(g) <= 0.0 {
                continue;
            }
            first.insert(g, (r, y));
        }
    }
    first
}

fn skipped(mx: &Matter, ch: &Choices, g: usize) -> bool {
    let key = mx.key(g);
    let good = &mx.hm.goods[g];
    good.is_free() || good.is_energy() || ch.skip.keys.contains(&key) || ch.skip.pieces.iter().any(|p| key.contains(p.as_str()))
        || ch.skip.kinds.iter().any(|k| key.split(':').next() == Some(k.as_str()))
}

// ------------------------------------------------------------------------------------------------ the export

pub fn export(root: &Path) -> Result<Export, String> {
    let data = root.join("crates").join("isostate-matter").join("data");
    let ch = read_choices(&read(&data.join("choices.toml"))?)?;
    let mut mx = Matter::new();
    let base = base_world(&mut mx, root, &ch)?;
    let cache = std::cell::RefCell::new(BTreeMap::new());
    let first = first_rows(&mx, &cache);
    let (base_map, _) = compile::build_map(&mx, &base.game, &base.hand).map_err(|e| format!("the world's map: {e}"))?;
    let mut notes = Vec::new();

    // ---- the goods picked by hand, and the land's
    let mut need: BTreeMap<usize, String> = BTreeMap::new();
    let mut bad = Vec::new();
    for p in &ch.pick {
        for k in &p.keys {
            let Some(g) = mx.good(k) else {
                bad.push(format!("[[pick]] {}: no good {k:?} in matter", p.need));
                continue;
            };
            if base_map.of.contains_key(&g) {
                bad.push(format!("[[pick]] {}: {k:?} is the game's {} already", p.need, base_map.of[&g].0));
            } else if !first.contains_key(&g) {
                bad.push(format!("[[pick]] {}: no row of matter makes {k:?} in any decade", p.need));
            } else if need.insert(g, p.need.clone()).is_some() {
                bad.push(format!("{k:?} is picked twice"));
            }
        }
    }
    if !bad.is_empty() {
        return Err(format!("data/choices.toml:\n  {}", bad.join("\n  ")));
    }
    let mut lands: BTreeMap<usize, LandGood> = BTreeMap::new();
    for l in &ch.land {
        let g = mx.good(&l.key).ok_or_else(|| format!("data/choices.toml: [[land]] {}: no good {:?}", l.sector, l.key))?;
        lands.insert(g, l.clone());
    }

    // ---- upstream of them, every good of matter a chosen row takes
    let row_of = |g: usize| -> Option<(usize, i32)> {
        if let Some(l) = lands.get(&g) {
            return mx.row(&l.row).map(|r| (r, 1750));
        }
        first.get(&g).copied()
    };
    let mut market: BTreeSet<usize> = need.keys().copied().chain(lands.keys().copied()).collect();
    let mut todo: Vec<usize> = market.iter().copied().collect();
    while let Some(g) = todo.pop() {
        let Some((r, _)) = row_of(g) else { continue };
        for &(i, _) in &mx.hm.rows[r].ins {
            if i == g || base_map.of.contains_key(&i) || skipped(&mx, &ch, i) || market.contains(&i) || !first.contains_key(&i) {
                continue;
            }
            market.insert(i);
            todo.push(i);
        }
    }
    // ---- the other ways of making a good (choices.toml, [[way]]): each its row, its folds by name, and its year,
    // the first decade whose know-how allows them all; and every ore on its way down, dug by a mine of its own
    let mut ways: Vec<(&Way, usize, usize, BTreeMap<usize, usize>, i32)> = Vec::new();
    for w in &ch.way {
        let who = format!("data/choices.toml: [[way]] {} {}", w.good, w.name);
        let g = mx.good(&w.good).ok_or_else(|| format!("{who}: no good {:?} in matter", w.good))?;
        let r = mx.row(&w.row).ok_or_else(|| format!("{who}: no row {:?} in matter", w.row))?;
        if mx.hm.rows[r].out_of(g) - mx.hm.rows[r].in_of(g) <= 0.0 {
            return Err(format!("{who}: the row {:?} does not make it", w.row));
        }
        let mut fold = BTreeMap::new();
        let mut year = mx.first_year(r).ok_or_else(|| format!("{who}: no decade allows the row {:?}", w.row))?;
        for (k, row) in &w.fold {
            let i = mx.good(k).ok_or_else(|| format!("{who}: no good {k:?} in matter"))?;
            let fr = mx.row(row).ok_or_else(|| format!("{who}: no row {row:?} in matter"))?;
            if mx.hm.rows[fr].out_of(i) - mx.hm.rows[fr].in_of(i) <= 0.0 {
                return Err(format!("{who}: the row {row:?} does not make {k:?}"));
            }
            year = year.max(mx.first_year(fr).ok_or_else(|| format!("{who}: no decade allows the row {row:?}"))?);
            fold.insert(i, fr);
        }
        year = year.max(w.year.unwrap_or(1750));
        // the ores on its way down: the folds' rows where it names them, else each good's first row
        let mut seen = BTreeSet::new();
        let mut stack = vec![(r, 0usize)];
        while let Some((x, depth)) = stack.pop() {
            for &(i, _) in &mx.hm.rows[x].ins {
                if !seen.insert(i) || base_map.of.contains_key(&i) || skipped(&mx, &ch, i) {
                    continue;
                }
                if mx.key(i).starts_with("ore:") {
                    if first.contains_key(&i) {
                        market.insert(i);
                    }
                    continue;
                }
                let next = fold.get(&i).copied().or_else(|| first.get(&i).map(|&(fr, _)| fr));
                if let Some(fr) = next.filter(|_| depth < ch.load.fold_depth) {
                    stack.push((fr, depth + 1));
                }
            }
        }
        ways.push((w, g, r, fold, year));
    }

    // ---- every ore dug from a deposit is a good of its own, dug by a mine on its deposit (goods.md, piece
    // 4): it leaves the pit, so it changes hands, and the works that smelts or burns it buys it there. Folded
    // into its buyer it would make that works dig, and a shipyard that folded magnesite would stand on it.
    let mine_of = |g: usize| -> Option<LandGood> {
        if !mx.key(g).starts_with("ore:") {
            return None;
        }
        let &(r, year) = first.get(&g)?;
        let row = &mx.hm.rows[r];
        let ty = row.sites.iter().find_map(|(s, _)| deposit_of(&mx.hm.sites[*s].name))?;
        if ty.method == "sea" {
            return None;
        }
        let what = ty.name.as_str();
        Some(LandGood {
            key: mx.key(g),
            sector: format!("mine_{}", what.replace([' ', ',', '-'], "_").replace("__", "_")),
            row: row.name.clone(),
            measured: "ironmine".into(),
            field: ty.ground.clone(),
            class: if ty.ground == "coal" { "coalmine".into() } else { "ironmine".into() },
            label: format!("{} mine", upper_first(what)),
            square: format!("a {what} mine"),
            district: format!("{what} mines"),
            why: format!("An ore is dug by a mine on its deposit: {what}, which the game digs as {} (data/deposits.toml).", ty.ground),
            mine: true,
            year: Some(year),
            begins: None,
        })
    };
    let dug: Vec<usize> = market.iter().copied().filter(|g| !lands.contains_key(g)).collect();
    for g in dug {
        if let Some(l) = mine_of(g) {
            lands.insert(g, l);
        }
    }
    let row_of = |lands: &BTreeMap<usize, LandGood>, g: usize| -> Option<(usize, i32)> {
        if let Some(l) = lands.get(&g) {
            return mx.row(&l.row).map(|r| (r, l.year.unwrap_or(1750)));
        }
        first.get(&g).copied()
    };
    let picked: BTreeSet<usize> = need.keys().copied().chain(lands.keys().copied()).collect();
    let bought_outside: BTreeSet<usize> = ch.buyer.iter().filter_map(|b| mx.good(&b.key)).collect();

    // ---- a step one works alone buys is no good: fold it into that works, until every good left has two
    // buyers, a household, or a machine's buyer
    let mut loads = BTreeMap::new();
    for &g in &market {
        let (r, y) = row_of(&lands, g).ok_or_else(|| format!("{}: no row", mx.key(g)))?;
        let p = mx.prices_at(&cache, y).p[g];
        loads.insert(g, load(&mx, &ch, g, r, p));
    }
    // tools: what a load of them costs, in hours of wages at its compiled price
    let tools_h = base.game.good(TOOLS).map(|g| g.price).ok_or("no tools")? / base.hand.chosen.wage * HOURS_A_MONTH;
    let mut cards: BTreeMap<usize, Good>;
    loop {
        cards = BTreeMap::new();
        let map = world_map(&mx, &base_map, &market, &loads)?;
        let mut unit_kg: BTreeMap<String, f64> = base.game.goods.iter().filter_map(|x| x.unit_t.map(|t| (x.name.clone(), t * 1000.0))).collect();
        for &g in &market {
            if let (_, Some(kg)) = loads[&g] {
                unit_kg.insert(game_name(&mx, g), kg);
            }
        }
        for &g in &market {
            cards.insert(g, card(&mx, &ch, &map, &unit_kg, tools_h, &cache, &market, g, row_of(&lands, g).ok_or_else(|| format!("{}: no row", mx.key(g)))?, need.get(&g), lands.get(&g), &BTreeMap::new())?);
        }
        // (what lies below the soil's nutrients, a crop's spread of nitrate, phosphate rock or potash, is folded
        // however many buy it: it prices what the soil gives, `Folder::soil`)
        let names: BTreeMap<String, usize> = cards.iter().map(|(&g, c)| (c.name.clone(), g)).collect();
        let mut buyers: BTreeMap<usize, BTreeSet<String>> = BTreeMap::new();
        for (&b, c) in &cards {
            for k in c.inputs.keys().chain(c.capital.keys()) {
                if let Some(&g) = names.get(k) {
                    buyers.entry(g).or_default().insert(mx.key(b));
                }
            }
        }
        let one: Vec<usize> = market.iter().copied().filter(|g| !picked.contains(g) && !bought_outside.contains(g) && buyers.get(g).map_or(0, |b| b.len()) < 2).collect();
        if one.is_empty() {
            break;
        }
        for g in one {
            market.remove(&g);
        }
    }

    // ---- the other ways' cards: folded as a card is, but through the rows each names, which no market may stand in
    // for (a good it folds by name is made in the works, even where the world buys it elsewhere)
    let mut way_cards: Vec<Good> = Vec::new();
    {
        let map = world_map(&mx, &base_map, &market, &loads)?;
        let mut unit_kg: BTreeMap<String, f64> = base.game.goods.iter().filter_map(|x| x.unit_t.map(|t| (x.name.clone(), t * 1000.0))).collect();
        for &g in &market {
            if let (_, Some(kg)) = loads[&g] {
                unit_kg.insert(game_name(&mx, g), kg);
            }
        }
        for (w, g, r, fold, year) in &ways {
            // the good's first card, or the tree's good it stands for (the compile's counterpart: the tree's oil is
            // matter's heavy oil), whose way is a works beside the tree's own
            let (main_name, main_label) = match (cards.get(g), base_map.of.get(g)) {
                (Some(main), _) => (main.name.clone(), main.label.clone()),
                (None, Some((tree, _))) => (tree.clone(), upper_first(tree)),
                (None, None) => return Err(format!("data/choices.toml: [[way]] {} {}: the export writes no good {}", w.good, w.name, w.good)),
            };
            let own = compile::Map { of: map.of.iter().filter(|(i, _)| !fold.contains_key(i)).map(|(i, v)| (*i, v.clone())).collect(), fuel: map.fuel.clone() };
            let mut c = card(&mx, &ch, &own, &unit_kg, tools_h, &cache, &market, *g, (*r, *year), None, None, fold)?;
            c.name = main_name.clone();
            let method = format!("{}_{}", method_name(&main_name), w.name);
            if cards.values().any(|o| o.method() == method) || way_cards.iter().any(|o| o.method() == method) {
                return Err(format!("data/choices.toml: [[way]] {}: the method {method} is written twice", w.name));
            }
            c.label = main_label;
            c.way = Some((method, w.label.clone(), w.why.clone()));
            way_cards.push(c);
        }
    }

    // ---- the ideas a machine's works waits on (choices.toml, [[task_use]])
    for u in &ch.task_use {
        if let Some(c) = mx.good(&u.key).and_then(|g| cards.get_mut(&g)) {
            if !u.needs.is_empty() {
                c.known = false;
                c.year = c.year.max(1751);
                c.extra_needs = u.needs.clone();
            }
        }
    }

    // ---- a works known in 1750 that nobody known in 1750 buys from waits for its first buyer: a metal is
    // smelted for sale once something uses it (cobalt's buyers here are hard metals and batteries, so it
    // waits for them). A household's need, a machine's buyer or a buyer outside (choices.toml) is a buyer.
    // Repeated, since an ore whose only buyer waits waits too.
    loop {
        let known: BTreeMap<String, (bool, i32)> = cards.values().map(|c| (method_name(&c.name), (c.known, c.year))).collect();
        let mut wait: Vec<(usize, String, i32)> = Vec::new();
        for c in cards.values().filter(|c| c.known && c.land.is_none() && !need.contains_key(&c.g) && !bought_outside.contains(&c.g)) {
            let buys = |m: &GMethod| m.inputs.contains_key(&c.name) || m.capital.contains_key(&c.name);
            if base.game.methods.iter().any(|m| m.known && buys(m)) {
                continue;
            }
            let mut first: Option<(i32, String)> = None;
            let mut any_known = false;
            for o in cards.values().filter(|o| o.g != c.g && (o.inputs.contains_key(&c.name) || o.capital.contains_key(&c.name))) {
                let (k, y) = known[&method_name(&o.name)];
                any_known |= k;
                if first.as_ref().is_none_or(|f| (y, method_name(&o.name)) < *f) {
                    first = Some((y, method_name(&o.name)));
                }
            }
            for m in base.game.methods.iter().filter(|m| buys(m)) {
                let y = m.target.unwrap_or(1751) as i32;
                if first.as_ref().is_none_or(|f| (y, m.name.clone()) < *f) {
                    first = Some((y, m.name.clone()));
                }
            }
            if let (false, Some((y, by))) = (any_known, first) {
                wait.push((c.g, by, y));
            }
        }
        if wait.is_empty() {
            break;
        }
        for (g, by, y) in wait {
            let c = cards.get_mut(&g).unwrap();
            c.known = false;
            c.year = c.year.max(y).max(1751);
            c.extra_needs = vec![by];
        }
    }

    // ---- another way waits as its good's first card waits for its first buyer: a metal smelted from a second ore
    // is not made for sale before the first is
    for c in &mut way_cards {
        // (a way of a tree's good waits on nobody's first card)
        let Some(main) = cards.get(&c.g) else { continue };
        if !main.extra_needs.is_empty() {
            c.known = false;
            c.year = c.year.max(main.year);
            c.extra_needs = main.extra_needs.clone();
        }
    }

    // ---- a mine whose ore nobody known in 1750 buys begins with its first buyer, as a works does above
    let known: BTreeMap<String, (bool, i32)> = cards.values().chain(way_cards.iter()).filter(|c| c.land.is_none()).map(|c| (c.method(), (c.known, c.year))).collect();
    let mut begins: Vec<(usize, String)> = Vec::new();
    for c in cards.values().filter(|c| c.land.as_ref().is_some_and(|l| l.mine)) {
        let buys = |m: &GMethod| m.inputs.contains_key(&c.name) || m.capital.contains_key(&c.name);
        if base.game.methods.iter().any(|m| m.known && buys(m)) {
            continue;
        }
        let mut first: Option<(i32, String)> = None;
        let mut any_known = false;
        for o in cards.values().chain(way_cards.iter()).filter(|o| o.g != c.g && o.land.is_none() && (o.inputs.contains_key(&c.name) || o.capital.contains_key(&c.name))) {
            let (k, y) = known[&o.method()];
            any_known |= k;
            if first.as_ref().is_none_or(|f| (y, o.method()) < *f) {
                first = Some((y, o.method()));
            }
        }
        if let (false, Some((_, by))) = (any_known, first) {
            begins.push((c.g, by));
        }
    }
    for (g, by) in begins {
        if let Some(l) = cards.get_mut(&g).and_then(|c| c.land.as_mut()) {
            l.begins = Some(by);
        }
    }

    // ---- prices: the compile's recursion over the whole world, at the game's wage
    let hand = &base.hand;
    let mut world = base.game.clone();
    let land_of = |c: &Good| c.land.is_some();
    for c in cards.values() {
        let unit_t = c.kg.map(|kg| kg / 1000.0);
        world.goods.push(GGood { name: c.name.clone(), weight: unit_t.map_or(1.0, |t| t / 0.0181), price: 0.0, unit_t, no_mass: c.kg.is_none(), opens_dear: false, heat: 0.0 });
        if land_of(c) {
            continue;
        }
        world.methods.push(GMethod {
            name: method_name(&c.name), output: c.name.clone(), inputs: c.inputs.clone(), fixed_inputs: true, heat: c.heat, labor: c.labor,
            capital: c.capital.clone(), min_capacity: 0.0, k0: c.k0, known: c.known, a0: 1.0, target: Some(c.year as i64),
        });
    }
    for c in &way_cards {
        world.methods.push(GMethod {
            name: c.method(), output: c.name.clone(), inputs: c.inputs.clone(), fixed_inputs: true, heat: c.heat, labor: c.labor,
            capital: c.capital.clone(), min_capacity: 0.0, k0: c.k0, known: c.known, a0: 1.0, target: Some(c.year as i64),
        });
    }
    let rule = Rule { wage: hand.chosen.wage, margin: hand.chosen.margin, plant: hand.chosen.hurdle + hand.chosen.wear, scale: Scale::Established };
    let mut fixed: BTreeMap<String, f64> = BTreeMap::new();
    for l in &base.written.land {
        fixed.insert(l.good.clone(), match l.delivered_h {
            Some(v) => v / HOURS_A_MONTH * hand.chosen.wage,
            None => l.h / HOURS_A_MONTH * hand.chosen.wage / (1.0 - l.alpha),
        });
    }
    for (good, h) in &hand.good {
        if let Some(price) = h.import_price {
            fixed.insert(good.clone(), price);
        }
    }
    let mut sectors = Vec::new();
    for c in cards.values().filter(|c| land_of(c)) {
        let l = c.land.as_ref().unwrap();
        let m = hand.measured.get(&l.measured).ok_or_else(|| format!("data/choices.toml: [[land]] {}: no [measured.{}] in hand.toml", l.sector, l.measured))?;
        let h = c.acc.labour_h();
        let alpha = if l.mine {
            base.game.sectors.iter().find(|s| s.name == "ironmine").map(|s| s.alpha).ok_or("the tree has no ironmine")?
        } else {
            c.acc.rent / (c.acc.rent + h)
        };
        // A at the row's own hands a square where it names its hectares (compile::hands_a_square), else at the
        // game's measured 1750; the field and the multiplier are the measured 1750's either way
        let hands = compile::hands_a_square(&c.acc, h).map(|d| sig(d, 4));
        let a = HOURS_A_MONTH * hands.unwrap_or(m.l_over_lam).powf(alpha) / (h * m.f * m.mult);
        let hands = hands.ok_or(m.l_over_lam);
        fixed.insert(c.name.clone(), h / HOURS_A_MONTH * hand.chosen.wage / (1.0 - alpha));
        sectors.push((l.clone(), c.name.clone(), alpha, a, h, c.acc.rent, hands));
        world.sectors.push(GSector { name: l.sector.clone(), good: c.name.clone(), alpha, a });
    }
    let (prices, by) = compile::recursion(&world, &fixed, rule);
    let sizes = sizes(&mx, &ch)?;
    for c in cards.values_mut().chain(way_cards.iter_mut()) {
        c.price = prices[&c.name];
        // the least works where no source names it: a shop of the hand or the least factory, in hands (until
        // 21 December 2026 as many loads as were worth 450 hours at the game's price, which held 204 of the 255
        // rows' least works under one hand)
        if c.k0.is_nan() {
            if let Some((k, words)) = sizes.k0(Some(c.row), !c.no_bill, c.labor, 1.0) {
                c.k0 = k;
                let _ = write!(c.bill, "; K0 from {words}");
            }
        } else {
            c.bill.push_str("; K0 from its own bill's least works");
        }
    }

    // ---- the refusals
    let refusals = refuse(&mx, &ch, &world, &cards, &way_cards, (&prices, &by), rule, &need, &bought_outside, &base);
    if !refusals.is_empty() {
        return Err(format!("the export refuses {} things:\n  {}", refusals.len(), refusals.join("\n  ")));
    }
    let steps: Vec<String> = cards.values().filter(|c| matches!(c.key.split(':').next(), Some("ore" | "crushed" | "mix"))).map(|c| c.label.clone()).collect();
    notes.push(format!("{} goods from matter beside the compile's {}; {} land sectors of the export", cards.len(), base.game.goods.len(), sectors.len()));
    notes.push(format!("ores, broken ores and concentrates left as goods (each has two buyers or more): {}{}", steps.len(), if steps.is_empty() { String::new() } else { format!(": {}", steps.join(", ")) }));

    // ---- the files
    let mut files = write(&mx, &ch, &base, &cards, &way_cards, &prices, &by, &sectors, &need)?;

    // ---- the hand's way of every good a works makes (docs/designs/supply.md, piece 2)
    let map = world_map(&mx, &base_map, &market, &loads)?;
    let (by_hand, hand_notes) = hand_ways(&mx, &ch, &world, &map, tools_h, &cache)?;
    files.push(("by_hand.toml".into(), by_hand));
    notes.extend(hand_notes);
    Ok(Export { files, notes })
}

pub fn method_name(good: &str) -> String {
    format!("make_{good}")
}

/// The world's map: the compile's goods, and each market of the export at its load.
fn world_map(mx: &Matter, base: &Map, market: &BTreeSet<usize>, loads: &BTreeMap<usize, (f64, Option<f64>)>) -> Result<Map, String> {
    let mut of = base.of.clone();
    for &g in market {
        of.insert(g, (game_name(mx, g), loads[&g].0));
    }
    Ok(Map { of, fuel: base.fuel.clone() })
}

/// Matter's units in a load of good `g`, and the load's kilograms: a material's load is the grain load's
/// kilograms; a thing's load is as many as weigh that, and never less than one, its mass the materials its own
/// row `r` takes; a good with no mass (a journey, a message) is as much as `massless_hours` of work buys at
/// its first decade's price `price_h`.
fn load(mx: &Matter, ch: &Choices, g: usize, r: usize, price_h: f64) -> (f64, Option<f64>) {
    if mx.kg(g) > 0.0 {
        return (ch.load.kg, Some(ch.load.kg));
    }
    match mx.row_mass(r, g, 0).filter(|m| m.is_finite() && *m > 0.0) {
        Some(m) => {
            let n = (ch.load.kg / m).max(1.0);
            (n, Some(n * m))
        }
        None => {
            let n = if price_h.is_finite() && price_h > 0.0 { (ch.load.massless_hours / price_h).max(1.0) } else { 1.0 };
            (sig(n, 4), None)
        }
    }
}

fn sig(x: f64, n: i32) -> f64 {
    if x == 0.0 || !x.is_finite() {
        return x;
    }
    let d = n - 1 - x.abs().log10().floor() as i32;
    let f = 10f64.powi(d);
    (x * f).round() / f
}

/// Kilograms in `need` of matter's good `g`: its own for a good of atoms, its materials' for a thing.
fn kg_of(mx: &Matter, g: usize, need: f64) -> f64 {
    let good = &mx.hm.goods[g];
    if good.is_energy() {
        return 0.0;
    }
    need * mx.mass(g, 0).unwrap_or(0.0)
}

fn map_load(map: &Map, unit_kg: &BTreeMap<String, f64>, g: usize, mx: &Matter) -> (f64, Option<f64>) {
    let (name, per) = &map.of[&g];
    let _ = mx;
    (*per, unit_kg.get(name).copied())
}

/// The card of one good: matter's row folded to the world's goods, for one load.
#[allow(clippy::too_many_arguments)]
fn card(mx: &Matter, ch: &Choices, map: &Map, unit_kg: &BTreeMap<String, f64>, tools_h: f64, cache: &std::cell::RefCell<BTreeMap<i32, crate::solve::Prices>>, market: &BTreeSet<usize>, g: usize, (r, year): (usize, i32),
    need: Option<&String>, land: Option<&LandGood>, fold: &BTreeMap<usize, usize>) -> Result<Good, String> {
    let row = &mx.hm.rows[r];
    let q = row.out_of(g) - row.in_of(g);
    let (per, kg) = map_load(map, unit_kg, g, mx);
    let s = per / q;
    let name = game_name(mx, g);
    let mut soil: BTreeSet<usize> = ["nat:N", "nat:K", "nat:P"].iter().filter_map(|k| mx.good(k)).collect();
    // a works that stands on its ground takes the ground's ore where it is dug (a saltern its brine)
    if let Some(l) = land.filter(|l| l.mine) {
        let rows = &mx.hm.rows;
        soil.extend((0..mx.hm.goods.len()).filter(|&o| o != g && mx.key(o).starts_with("ore:") && rows.iter().any(|r| r.main == o && r.sites.iter().any(|(s, _)| deposit_of(&mx.hm.sites[*s].name).is_some_and(|t| t.ground == l.field)))));
    }
    let f = Folder { mx, map, fold: fold.clone(), count: BTreeMap::new(), depth: ch.load.fold_depth, year, best: cache, fold_inv: true, soil };
    let mut acc = Acc::default();
    acc.add_row(mx, r, s);
    let mut inputs: BTreeMap<String, f64> = BTreeMap::new();
    let mut kg_in = 0.0;
    for &(i, a) in &row.ins {
        if i == g {
            continue;
        }
        let key = mx.key(i);
        if key.starts_with("prod:inv:") && market.contains(&i) {
            // a component of matter's top layer the world has as a good: an input, not plant (make_world.py)
            let (pi, _) = map.of[&i].clone();
            *inputs.entry(pi).or_insert(0.0) += a * s / map.of[&i].1;
            kg_in += kg_of(mx, i, a * s);
            continue;
        }
        f.take(&mut acc, i, a * s, false, 1);
    }
    for (k, v) in &acc.inputs {
        *inputs.entry(k.clone()).or_insert(0.0) += v;
        kg_in += v * unit_kg.get(k).copied().unwrap_or(0.0);
    }
    kg_in += acc.free_kg;
    // the ground: every site the card met, by field
    let mut ground = BTreeMap::new();
    let mut kg_ground = 0.0;
    for (site, amount) in &acc.sites {
        let unit = mx.hm.sites.iter().find(|x| &x.name == site).map_or("", |x| x.unit);
        let field = field_of(ch, site).unwrap_or_else(|| format!("?{site}"));
        *ground.entry(field).or_insert(0.0) += amount;
        if unit.starts_with("kg") {
            kg_ground += amount;
        } else if unit.starts_with("ha") || unit.starts_with("m2") {
            // land grows its own mass out of the air, the water and the soil
            kg_ground = f64::INFINITY;
        }
    }
    // the row's other outputs: split off by value at the first decade's prices
    let pr = mx.prices_at(cache, year);
    // a thing (a good with no atoms of its own) weighs what matter's row for it takes in materials (`row_mass`),
    // by definition, so its mass is not checked against its fold; what the fold dropped is refused below
    let mut kg_out = kg.unwrap_or(0.0);
    let (mut v_other, mut others) = (0.0, Vec::new());
    for &(c, a) in &row.outs {
        if c == g {
            continue;
        }
        kg_out += kg_of(mx, c, a * s);
        if pr.p[c].is_finite() && pr.p[c] > 0.0 {
            v_other += a * s * pr.p[c];
            others.push(format!("{} {:.4}", mx.key(c), a * s));
        } else {
            others.push(format!("{} {:.4} (no price)", mx.key(c), a * s));
        }
    }
    let v_main = per * pr.p[g];
    let share = if v_other > 0.0 && v_main.is_finite() && v_main > 0.0 { v_main / (v_main + v_other) } else { 1.0 };
    drop(pr);
    let heat = acc.heat * share / 1.2;
    let labor = compile::labour_at_usual_size((acc.labour_h() + acc.rent) * share, 1.0);
    inputs.values_mut().for_each(|v| *v *= share);
    inputs.retain(|_, v| *v > 0.0);
    // the plant: matter's bills for the rows it runs, their goods folded to the world's
    let no_bill = bill_at(mx, cache, year, r).is_none();
    let (capital, bill, k0) = plant(mx, ch, &f, &acc, tools_h, labor, (r, year), g, per, share)?;
    let label = ch.label.get(&name).cloned().unwrap_or_else(|| display(mx, g));
    Ok(Good {
        g, key: mx.key(g), name, label, year, row: r, per, kg, need: need.cloned(), land: land.cloned(), acc, labor, inputs, heat, capital, bill, k0, share, others,
        ground, kg_in, kg_out, kg_ground, price: f64::NAN, known: year <= 1750, no_bill, extra_needs: Vec::new(), way: None,
    })
}

/// The field a site of matter's lies in: a deposit's ground (`data/deposits.toml`), which the region's
/// crust lays from the planet (goods.md, piece 4); a site that is no deposit by the choices.
fn field_of(ch: &Choices, site: &str) -> Option<String> {
    deposit_of(site).map(|t| t.ground.clone()).or_else(|| ch.field.get(site).cloned())
}

/// The deposit type a site of matter's is an ore of ("porphyry copper ore, rich, 50 m"), if any.
fn deposit_of(site: &str) -> Option<&'static crate::deposits::DepositType> {
    let name = site.split(" ore,").next().unwrap_or(site);
    crate::crust::deposit_types().iter().find(|t| t.name == name)
}

fn upper_first(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
}

/// Row `r`'s plant bill for a works put up in `year` (`plant_bills::bill_at`): of matter's bills that fit the row,
/// those whose every good has a maker in that decade, at matter's own prices then, the most narrowly refined and
/// of those the cheapest, its goods' worth and its hours to build. A mine of 1750 is a timbered shaft under a
/// horse whim and a stamp is timber with an iron head, because the Portland cement of a stamp's block and the
/// steel of a colliery's ropes are not made yet, or cost more.
fn bill_at(mx: &Matter, cache: &std::cell::RefCell<BTreeMap<i32, crate::solve::Prices>>, year: i32, r: usize) -> Option<crate::plant_bills::Bill> {
    let p = mx.prices_at(cache, year);
    let cost = |b: &crate::plant_bills::Bill| -> Option<f64> {
        let mut c = b.build_hours;
        for (k, amt) in &b.goods {
            let (gi, _) = crate::plant_bills::good_of(&mx.hm, &mx.e.pr, k)?;
            let pg = p.p[gi];
            if !pg.is_finite() {
                return None;
            }
            c += amt * pg;
        }
        Some(c)
    };
    crate::plant_bills::bill_at(&mx.e.m, &mx.e.d, &mx.e.pr, r, &cost)
}

/// The core's good of hand tools, which a works of the hand holds (`plant`).
const TOOLS: &str = "tools";

/// The plant of a card, a unit of monthly capacity: matter's bill for its row and for every row folded into it,
/// each at the throughput the card gives it, the bills' goods folded to the world's. The hours to build and erect
/// them are left out, as the compile leaves them out of its own cards: the core's plant is goods, and its one good
/// of building work is masonry, stone and lime laid, which would turn hours of erecting a hearth or a shaft into
/// tonnes of stone (docs/designs/goods-choices.md, "Plant"). The bill says how many hours were left out.
///
/// Every works holds the tools of its hands, worth `tool_months` of their wages, beside its bills. A works whose
/// own row matter has no bill for is a trade of the hand, which also holds `stock_months` of its inputs
/// (choices.toml, [load]). Matter's generic plant charge for rows with no bill (a fifth of their hours a year) is not
/// taken: a value with no goods named, and one that sized the plant of a weaver at more than a year of his work.
///
/// Its usual size is the least works of its own row's bill, where a source names that works at work in its time
/// (not an estimate, nor copied from another kind's bill); else nought here (NaN), and as many loads as are worth
/// `usual_value` hours at the game's price once the prices are known (`export`).
#[allow(clippy::too_many_arguments)]
fn plant(mx: &Matter, ch: &Choices, f: &Folder, acc: &Acc, tools_h: f64, labor: f64, (r, year): (usize, i32), g: usize, per: f64, share: f64)
    -> Result<(BTreeMap<String, f64>, String, f64), String> {
    let row = &mx.hm.rows[r];
    let s = per / (row.out_of(g) - row.in_of(g));
    // every row the card runs, with how much of it a load takes
    let mut rows = vec![(r, s)];
    for (key, (rname, amount)) in &acc.folds {
        let (Some(fr), Some(fg)) = (mx.row(rname), mx.good(key)) else { continue };
        let frow = &mx.hm.rows[fr];
        let q = frow.out_of(fg) - frow.in_of(fg);
        if q > 0.0 {
            rows.push((fr, amount / q));
        }
    }
    let mut ca = Acc::default();
    let (mut hours, mut named, mut bare, mut k0) = (0.0, Vec::new(), 0usize, None);
    for &(ri, x) in &rows {
        let ri_row = &mx.hm.rows[ri];
        let a_year = x * ri_row.out_of(ri_row.main) * 12.0;
        match bill_at(mx, f.best, year, ri) {
            Some(b) => {
                for (k, amt) in &b.goods {
                    if let Some((gi, _)) = crate::plant_bills::good_of(&mx.hm, &mx.e.pr, k) {
                        f.take(&mut ca, gi, amt * a_year, false, 1);
                    }
                }
                hours += b.build_hours * a_year;
                if ri == r {
                    // the bill's least works, a year, in loads of monthly capacity (until 18 December 2026 divided
                    // by a month's output, which made every least works twelve times its source's), where a source
                    // names it: an estimated least (one furnace of a copper works taken for a tin smelter) or one
                    // copied from another kind's bill (`from`: a brickyard's least is not a porcelain works') is no
                    // works anybody saw, and the card takes the usual size (`export`)
                    let read = crate::plant_bills::data_of(&b.key)
                        .is_none_or(|d| d.from.is_none() && d.least.as_ref().is_some_and(|l| !l.src.is_empty() && l.est.is_empty()));
                    if read && b.least > 0.0 && b.least.is_finite() {
                        k0 = Some(b.least / a_year);
                    }
                    named.insert(0, format!("{} (life {} years{})", b.key, b.life_years, if b.estimated { ", estimated" } else { "" }));
                } else if !named.iter().any(|n: &String| n.starts_with(&b.key)) {
                    named.push(b.key.clone());
                }
            }
            None => bare += 1,
        }
    }
    let mut capital: BTreeMap<String, f64> = ca.inputs.iter().filter(|(_, v)| **v > 0.0).map(|(k, v)| (k.clone(), v * share)).collect();
    let main_billed = bill_at(mx, f.best, year, r).is_some();
    // the hands' tools
    let tools = labor * HOURS_A_MONTH * ch.load.tool_months / tools_h;
    if tools > 0.0 && tools.is_finite() {
        *capital.entry(TOOLS.into()).or_insert(0.0) += tools;
    }
    let mut bill = named.join(", ");
    if !main_billed {
        // a trade of the hand: its materials in hand
        for (k, v) in acc.inputs.iter().filter(|(_, v)| **v > 0.0) {
            *capital.entry(k.clone()).or_insert(0.0) += v * share * ch.load.stock_months;
        }
        let hand = format!("no bill of matter's for its own row: {} months of its inputs in stock", ch.load.stock_months);
        bill = if bill.is_empty() { hand } else { format!("{hand}; the folded rows' {bill}") };
    }
    let _ = write!(bill, "; its hands' tools, {} of their wages", if ch.load.tool_months == 1.0 { "a month".to_string() } else { format!("{} months", ch.load.tool_months) });
    let left = hours + ca.labour_h();
    if left > 0.0 {
        let _ = write!(bill, "; left out: {:.4} hours to build and erect a load of monthly capacity", left * share);
    }
    if bare > 0 && main_billed {
        let _ = write!(bill, "; {bare} folded rows with no bill");
    }
    Ok((capital, bill, k0.map_or(f64::NAN, |k| sig(k, 3))))
}

/// A good's label from matter's name of it (make_world.py's `display`).
fn display(mx: &Matter, g: usize) -> String {
    let key = mx.key(g);
    let name = mx.hm.goods[g].name.clone();
    let k: Vec<&str> = key.split(':').collect();
    let mut s = match k[0] {
        "prod" => match k.get(1).copied() {
            Some("building") => if k.last() == Some(&"1") { "Single-storey floor".into() } else { format!("{}-storey floor", k.last().unwrap()) },
            Some("furnace") => format!("Lining {} °C", k.last().unwrap()),
            Some("cloth") => format!("{} cloth", k.last().unwrap()),
            Some("die") => format!("{} drawing dies", k.last().unwrap()),
            Some("line") => format!("Power line to {}", k.last().unwrap()),
            Some("carriage") => format!("{} freight", k.last().unwrap()),
            Some("machining") => format!("{} metal cutting", k.last().unwrap()),
            Some("light_engine") => format!("Light {} engine", k.last().unwrap()),
            _ => k.last().unwrap().replace('_', " "),
        },
        "mat" => name.split(" (").next().unwrap().split(',').next().unwrap().to_string(),
        "ore" | "crushed" | "mix" | "min" => name.replace("crushed ", "Broken ").replace(" (dry and ash-free)", "").replace("calcine of ", "Roasted ")
            .replace("condensate from ", "Distilled ").split(',').next().unwrap().split(" at ").next().unwrap().to_string(),
        _ => name,
    };
    if let Some(c) = s.get(..1) {
        s = c.to_uppercase() + &s[1..];
    }
    s
}

// ------------------------------------------------------------------------------------------------ refusals

#[allow(clippy::too_many_arguments)]
fn refuse(mx: &Matter, ch: &Choices, world: &Game, cards: &BTreeMap<usize, Good>, ways: &[Good], (prices, by): (&BTreeMap<String, f64>, &BTreeMap<String, String>), rule: Rule, need: &BTreeMap<usize, String>,
    outside: &BTreeSet<usize>, base: &BaseWorld) -> Vec<String> {
    let mut out = Vec::new();
    let names: BTreeSet<&String> = world.goods.iter().map(|g| &g.name).collect();
    let mut seen = BTreeSet::new();
    for c in cards.values() {
        if !seen.insert(&c.name) || base.game.goods.iter().any(|g| g.name == c.name) {
            out.push(format!("{} ({}): its name is taken", c.name, c.key));
        }
    }
    for c in cards.values() {
        let who = format!("{} ({}, {})", c.label, c.name, c.key);
        // a maker and a buyer
        let made = c.land.is_some() || world.methods.iter().any(|m| m.output == c.name);
        if !made {
            out.push(format!("{who}: no maker"));
        }
        let bought = need.contains_key(&c.g) || outside.contains(&c.g) || world.methods.iter().any(|m| m.inputs.contains_key(&c.name) || m.capital.contains_key(&c.name));
        if !bought {
            out.push(format!("{who}: no buyer"));
        }
        for k in c.inputs.keys().chain(c.capital.keys()) {
            if !names.contains(k) {
                out.push(format!("{who}: takes {k}, which is no good of the world"));
            }
        }
        // mass: what comes out weighs no more than what went in, with the air, the water and the ground
        if c.kg.is_some() && mx.kg(c.g) > 0.0 && c.kg_out > (c.kg_in + c.kg_ground) * (1.0 + ch.refuse.mass_slack) && c.land.is_none() {
            out.push(format!("{who}: makes mass: {:.2} kg out of {:.2} kg in and {:.2} kg dug", c.kg_out, c.kg_in, c.kg_ground));
        }
        if c.kg.is_some_and(|kg| !(kg.is_finite() && kg > 0.0 && kg < 1e7)) {
            out.push(format!("{who}: weighs {:?} kg a load", c.kg));
        }
        // nothing of its recipe lost on the way
        let lost: Vec<&String> = c.acc.dropped.keys().filter(|k| !k.contains("a loop")).collect();
        if !lost.is_empty() {
            out.push(format!("{who}: its recipe loses {}", lost.iter().map(|s| s.as_str()).collect::<Vec<_>>().join("; ")));
        }
        // ground: a raw good, one with no goods in, digs or tills a field the game names
        let raw = c.inputs.is_empty();
        if raw && c.ground.is_empty() && c.land.is_none() {
            out.push(format!("{who}: a raw good with no ground under it"));
        }
        for f in c.ground.keys().filter(|f| f.starts_with('?')) {
            out.push(format!("{who}: digs {}, which data/choices.toml gives no field", &f[1..]));
        }
        // the return on plant in the opening year, for a works known then
        if c.known && c.land.is_none() {
            let m = world.methods.iter().find(|m| m.output == c.name).unwrap();
            let (ret, plant) = opening_return(m, prices, rule, world);
            if plant <= 0.0 {
                out.push(format!("{who}: no plant at all ({})", c.bill));
            } else if !(ch.refuse.least_return..=ch.refuse.most_return).contains(&ret) {
                out.push(format!("{who}: returns {:.0} per cent a year on {:.4} of plant in 1750 ({}; price {:.4}, inputs {:?}, labor {:.3e}, capital {:?})", 100.0 * ret, plant, c.bill, prices[&c.name], c.inputs, c.labor, c.capital));
            }
        }
        let _ = mx;
    }
    // the other ways: their recipes whole, their mass held, their ground named; known in 1750, a dearer way beside the
    // first opens no works then, so only a return above the band is refused
    for c in ways {
        let who = format!("{} ({}, the way {})", c.label, c.name, c.method());
        for k in c.inputs.keys().chain(c.capital.keys()) {
            if !names.contains(k) {
                out.push(format!("{who}: takes {k}, which is no good of the world"));
            }
        }
        if c.kg.is_some() && mx.kg(c.g) > 0.0 && c.kg_out > (c.kg_in + c.kg_ground) * (1.0 + ch.refuse.mass_slack) {
            out.push(format!("{who}: makes mass: {:.2} kg out of {:.2} kg in and {:.2} kg dug", c.kg_out, c.kg_in, c.kg_ground));
        }
        let lost: Vec<&String> = c.acc.dropped.keys().filter(|k| !k.contains("a loop")).collect();
        if !lost.is_empty() {
            out.push(format!("{who}: its recipe loses {}", lost.iter().map(|s| s.as_str()).collect::<Vec<_>>().join("; ")));
        }
        if c.inputs.is_empty() && c.ground.is_empty() {
            out.push(format!("{who}: a raw good with no ground under it"));
        }
        for f in c.ground.keys().filter(|f| f.starts_with('?')) {
            out.push(format!("{who}: digs {}, which data/choices.toml gives no field", &f[1..]));
        }
        if c.known {
            let m = world.methods.iter().find(|m| m.name == c.method()).unwrap();
            let (ret, plant) = opening_return(m, prices, rule, world);
            if plant <= 0.0 {
                out.push(format!("{who}: no plant at all ({})", c.bill));
            } else if ret > ch.refuse.most_return {
                out.push(format!("{who}: returns {:.0} per cent a year on {:.4} of plant in 1750", 100.0 * ret, plant));
            }
        }
    }
    // the compile's own cards, known in 1750, under the same band; a loss is refused only for the method that
    // prices its good, since a dearer method known beside it opens no works in 1750 and has no return then (the
    // finery beside the bloomery)
    for m in world.methods.iter().filter(|m| m.known && base.written.cards.iter().any(|c| c.method == m.name)) {
        let (ret, plant) = opening_return(m, prices, rule, world);
        let prices_it = by.get(&m.output) == Some(&m.name);
        if plant > 0.0 && (ret > ch.refuse.most_return || (prices_it && ret < ch.refuse.least_return)) {
            out.push(format!("the compile's {} ({}): returns {:.0} per cent a year on {:.4} of plant in 1750", m.name, m.output, 100.0 * ret, plant));
        }
    }
    out
}

/// A works' yearly return on its plant at the opening prices: what is left of a load's price after labour,
/// inputs and heat, twelve months of a load's capacity, over the plant's value a load of monthly capacity.
fn opening_return(m: &GMethod, p: &BTreeMap<String, f64>, rule: Rule, world: &Game) -> (f64, f64) {
    // the cheapest heat of 1750: a fuel some sector or works known then makes (oil, which a refinery makes cheaply
    // from 1860, is no fuel of 1750's)
    let of_1750 = |n: &str| world.sectors.iter().any(|x| x.good == n) || world.methods.iter().any(|x| x.known && x.output == n);
    let ph = world.goods.iter().filter(|g| g.heat > 0.0 && of_1750(&g.name)).map(|g| p[&g.name] / g.heat).fold(f64::INFINITY, f64::min);
    let mut cost = m.labor / m.a0 * rule.wage + m.heat / m.a0.sqrt() * ph;
    for (k, q) in &m.inputs {
        cost += if m.fixed_inputs { *q } else { q / m.a0.powf(0.35) } * p[k];
    }
    let plant: f64 = m.capital.iter().map(|(k, q)| q * p.get(k).copied().unwrap_or(f64::NAN)).sum();
    ((p[&m.output] - cost) * 12.0 / plant, plant)
}

// ------------------------------------------------------------------------------------------------ writing

#[allow(clippy::too_many_arguments)]
fn write(mx: &Matter, ch: &Choices, base: &BaseWorld, cards: &BTreeMap<usize, Good>, ways: &[Good], prices: &BTreeMap<String, f64>, by: &BTreeMap<String, String>,
    sectors: &[(LandGood, String, f64, f64, f64, f64, Result<f64, f64>)], need: &BTreeMap<usize, String>) -> Result<Vec<(String, String)>, String> {
    let names: BTreeMap<usize, &Good> = cards.iter().map(|(&g, c)| (g, c)).collect();
    let fmt = |x: f64| format!("{}", sig(x, 9));
    let table = |m: &BTreeMap<String, f64>| format!("{{ {} }}", m.iter().filter(|(_, v)| **v > 0.0).map(|(k, v)| format!("{k} = {}", fmt(*v))).collect::<Vec<_>>().join(", "));
    // ---- content.toml: the compile's overlay with the opening's stocks, then the export's goods
    let mut ct = String::new();
    let _ = writeln!(ct, "# THE MATTER WORLD the game plays: {} goods. Written by the export; do not edit it by hand:", base.game.goods.len() + cards.len());
    let _ = writeln!(ct, "#\n#   cargo run -p isostate-matter -- compile\n#");
    let _ = writeln!(ct, "# Every choice made by hand is in crates/isostate-matter/data/choices.toml and hand.toml, each with its reason;");
    let _ = writeln!(ct, "# docs/designs/goods-choices.md lists them. The first goods, sectors and methods are the compile's, below its own");
    let _ = writeln!(ct, "# header; the goods after them are the export's, each named by matter's key.\n");
    let overlay = base.overlay.replace("cargo run --profile work -p isostate-matter --example compile -- --out data/worlds/matter", "cargo run -p isostate-matter -- compile (its first part)");
    let (head, rest) = overlay.split_once("\n[meta]\ngoods = [\n").ok_or("the compile's overlay has no goods")?;
    let (goods, tail) = rest.split_once("\n]\n").ok_or("the compile's overlay has no end to its goods")?;
    let mut tail = tail.to_string();
    let mut props: BTreeMap<String, String> = BTreeMap::new();
    if let Some(i) = tail.find("\n[services.props]\n") {
        let after = &tail[i + "\n[services.props]\n".len()..];
        let end = after.find("\n\n").map_or(after.len(), |e| e + 1);
        for line in after[..end].lines().filter(|l| !l.trim().is_empty()) {
            let (k, v) = line.split_once(" = ").ok_or("services.props")?;
            props.insert(k.to_string(), v.to_string());
        }
        tail = format!("{}{}", &tail[..i + 1], &after[end..]);
    }
    let _ = writeln!(ct, "{head}");
    let _ = writeln!(ct, "# Opening stocks (stock0) of the compile's goods: measured (data/choices.toml, [opening]).");
    let _ = writeln!(ct, "[meta]\ngoods = [");
    for line in goods.lines() {
        let name = line.split("name = \"").nth(1).and_then(|s| s.split('"').next()).ok_or("a good with no name")?;
        let stock = ch.opening.get(name).ok_or_else(|| format!("data/choices.toml: no [opening] stock for {name}"))?;
        let (a, b) = line.split_once(" },").ok_or("a good's line")?;
        let _ = writeln!(ct, "{a}, stock0 = {stock:.12e} }},{b}");
    }
    let hues: BTreeMap<&str, f64> = [("coal", 0.105), ("iron", 0.026), ("engineering", 0.575), ("estates", 0.27), ("textiles", 0.82), ("building", 0.46)].into_iter().collect();
    for c in cards.values() {
        let group = method_group(c);
        let h = hues[group.as_str()] + ((c.g % 11) as f64 - 5.0) * 0.006;
        let l = 0.49 + (c.g % 7) as f64 * 0.035;
        let (r, gg, b) = hls_to_rgb(h, l, 0.42);
        let color = format!("#{:02x}{:02x}{:02x}", (r * 255.0) as u8, (gg * 255.0) as u8, (b * 255.0) as u8);
        let mut keys = vec![format!("name = {:?}", c.name), format!("label = {:?}", c.label)];
        let unit_t = c.kg.map_or(ch.load.kg / 1000.0, |kg| kg / 1000.0);
        keys.push(format!("weight = {}", fmt(unit_t / 0.0181)));
        keys.push(format!("price = {}", fmt(prices[&c.name])));
        keys.push(format!("color = {color:?}"));
        let food = ch.food.contains_key(&c.key);
        keys.push(format!("decay = {}", if food { ch.load.food_decay } else { ch.load.decay }));
        keys.push("stock0 = 0.0".into());
        keys.push(format!("unit_t = {}", fmt(unit_t)));
        if c.kg.is_none() {
            keys.push(format!("no_mass = {:?}", format!("matter counts it by the {}, {} to a load", mx.hm.goods[c.g].name, fmt(c.per))));
        }
        if let Some(by) = c.land.as_ref().and_then(|l| l.begins.as_ref()) {
            keys.push(format!("begins = {by:?}"));
        }
        if !c.known && c.land.is_none() {
            keys.push(format!("begins = {:?}", method_name(&c.name)));
            if c.need.as_ref().is_some_and(|n| n != "works") {
                keys.push("shop_when_known = true".into());
            }
        }
        let _ = writeln!(ct, "  {{ {} }},  # {}; price by the cards' recursion ({})", keys.join(", "), c.key, by.get(&c.name).map_or("-", |s| s.as_str()));
    }
    let _ = writeln!(ct, "]");
    // the household's needs
    for c in cards.values() {
        // a machine picked for the works is bought by them, not by households
        let Some(n) = c.need.as_ref().filter(|n| *n != "works") else { continue };
        let value = match ch.food.get(&c.key) {
            Some(mcal) => mcal / ch.need.ration_mcal,
            None => prices[&c.name] / ch.need.quote.get(n).ok_or_else(|| format!("data/choices.toml: no [need.quote] for {n}"))?,
        };
        let family = if ch.food.contains_key(&c.key) { "food" } else { n.as_str() };
        props.insert(c.name.clone(), format!("{{ {family} = {} }}", fmt(value.max(1e-6))));
    }
    let _ = write!(ct, "\n[services.props]\n");
    for (k, v) in &props {
        let _ = writeln!(ct, "{k} = {v}");
    }
    ct.push_str(&tail);
    for (l, good, alpha, a, h, rent, hands) in sectors {
        let at = match hands {
            Ok(d) => format!("the row's own hectares, {} hands a square, with the field and multiplier of the game's measured 1750 on {}", fmt(*d), l.measured),
            Err(_) => format!("the game's measured 1750 on {}", l.measured),
        };
        let _ = writeln!(ct, "\n# {}: matter's {:?}; {:.4} hours a load, rent {:.4} hours; A at {at} (hand.toml). {}", l.sector, l.row, h, rent, l.why);
        let _ = writeln!(ct, "[[sector]]\nname = {:?}\nlabel = {:?}\ngood = {good:?}\nalpha = {}\nA = {}\nfield = {:?}\nclass = {:?}\nsquare = {:?}\ndistrict = {:?}",
            l.sector, l.label, fmt(*alpha), sig(*a, 5), l.field, l.class, l.square, l.district);
        if l.mine {
            let _ = writeln!(ct, "digs = true\nmine = true");
        }
    }
    for c in cards.values().chain(ways.iter()).filter(|c| c.land.is_none()) {
        if let Some((_, _, why)) = &c.way {
            ct.push('\n');
            for line in why.trim().lines() {
                let _ = writeln!(ct, "# {}", line.trim());
            }
        }
        let folds: Vec<String> = c.acc.folds.iter().map(|(g, (r, q))| format!("{g} {q:.4} by {r:?}")).collect();
        let _ = writeln!(ct, "\n# {}: matter's {:?} (from {}), {} of its units a load; {:.4} hours a load{}", c.key, mx.hm.rows[c.row].name, c.year, fmt(c.per), c.acc.labour_h(),
            if c.share < 1.0 { format!("; {:.1} per cent of the row's cost, beside {}", 100.0 * c.share, c.others.join(", ")) } else { String::new() });
        if !folds.is_empty() {
            let _ = writeln!(ct, "# folded: {}", folds.join("; "));
        }
        if !c.ground.is_empty() {
            let _ = writeln!(ct, "# ground: {}", c.ground.iter().map(|(f, a)| format!("{f} {a:.4}")).collect::<Vec<_>>().join(", "));
        }
        if !c.acc.dropped.is_empty() {
            let _ = writeln!(ct, "# dropped: {}", c.acc.dropped.keys().cloned().collect::<Vec<_>>().join("; "));
        }
        let _ = writeln!(ct, "# plant: {}", c.bill);
        let _ = writeln!(ct, "[[method]]\nname = {:?}\nlabel = {:?}\noutput = {:?}\ninputs = {}\nheat = {}\nlabor = {}\ncapital = {}\nK0 = {}\nA0 = 1.0\nknown = {}\ngroup = {:?}",
            c.method(), c.way.as_ref().map_or_else(|| format!("{} works", c.label), |w| w.1.clone()), c.name, table(&c.inputs), fmt(c.heat), fmt(c.labor.max(1e-5)), table(&c.capital), fmt(c.k0), c.known, method_group(c));
        if !c.inputs.is_empty() {
            let _ = writeln!(ct, "fixed_inputs = true");
        }
        if !c.known {
            // An input's works is a parent when it comes earlier in the order of finding; but not a works
            // of old know-how that waits for this one as its first buyer (above): copper drawn into wire
            // was made long before the telegraph, and is made for sale once the telegraph buys it, so it
            // is found with the telegraph and cannot also be what the telegraph waits for. Until 19
            // December 2026 it was both: nine such rings, and 71 ideas in or behind them never found.
            let me = c.method();
            let mut parents: BTreeSet<String> = c.inputs.keys().filter_map(|k| names.values().find(|o| &o.name == k))
                .filter(|o| !o.known && o.land.is_none() && (o.year, o.g) < (c.year, c.g) && !o.extra_needs.contains(&me)).map(|o| method_name(&o.name)).collect();
            let n = parents.len();
            parents.extend(c.extra_needs.iter().cloned());
            if !parents.is_empty() {
                let _ = writeln!(ct, "needs = {:?}", parents.iter().collect::<Vec<_>>());
            }
            // a works that waits on named ideas alone is found with the last of them; any other uses the goods of
            // its practice (docs/designs/schedule.md), named and never counted
            if n > 0 || c.extra_needs.is_empty() {
                let _ = writeln!(ct, "uses = [{:?}]", practice(c));
            }
        }
    }
    // the tree's ideas on their causes: their parents and the goods of their practice, and no count of goods (the
    // tree's, in the thirty goods' units, is replaced whole); each parent must be an idea of the game not known in
    // 1750, or the core would leave the idea out, or let it wait on nothing
    let works: BTreeMap<String, bool> = base.game.methods.iter().map(|m| (m.name.clone(), m.known)).chain(cards.values().chain(ways.iter()).filter(|c| c.land.is_none()).map(|c| (c.method(), c.known))).collect();
    let goods: BTreeSet<&str> = base.game.goods.iter().map(|g| g.name.as_str()).chain(cards.values().map(|c| c.name.as_str())).collect();
    if !ch.idea.is_empty() {
        let _ = writeln!(ct, "\n# The tree's ideas (data/content.toml), found as the world's own ideas are: not before history's year ([history],");
        let _ = writeln!(ct, "# below), after the ideas each waited on in history, its parents, and while the region makes the goods of its");
        let _ = writeln!(ct, "# practice (`uses`), never on a count of goods (crates/isostate-matter/data/choices.toml, [[idea]];");
        let _ = writeln!(ct, "# docs/designs/schedule.md).");
    }
    let mut seen = BTreeSet::new();
    for m in &ch.idea {
        let tech = base.techs.contains(&m.name);
        if !seen.insert(&m.name) || (!tech && !works.contains_key(&m.name)) {
            return Err(format!("data/choices.toml: [[idea]] {:?} is no idea of the tree, or is written twice", m.name));
        }
        if tech && works.contains_key(&m.name) {
            return Err(format!("data/choices.toml: [[idea]] {:?} is both a works and an invention", m.name));
        }
        if works.get(&m.name) == Some(&true) {
            return Err(format!("data/choices.toml: [[idea]] {:?} is known in 1750", m.name));
        }
        if m.needs.is_empty() && m.uses.is_empty() {
            return Err(format!("data/choices.toml: [[idea]] {} waits on nothing, and would be found at its year alone", m.name));
        }
        for p in &m.needs {
            let idea = base.techs.contains(p) || works.contains_key(p);
            if !idea {
                return Err(format!("data/choices.toml: [[idea]] {} waits on {p:?}, which is no idea of the game", m.name));
            }
            if works.get(p) == Some(&true) {
                return Err(format!("data/choices.toml: [[idea]] {} waits on {p:?}, which is known in 1750 and so no wait", m.name));
            }
        }
        for g in &m.uses {
            if !goods.contains(g.as_str()) {
                return Err(format!("data/choices.toml: [[idea]] {} uses {g:?}, which is no good of the game", m.name));
            }
        }
        ct.push('\n');
        for line in m.why.trim().lines() {
            let _ = writeln!(ct, "# {}", line.trim());
        }
        let _ = writeln!(ct, "[[{}]]\nname = {:?}\ncauses = true", if tech { "tech" } else { "method" }, m.name);
        if !m.needs.is_empty() {
            let _ = writeln!(ct, "needs = {:?}", m.needs);
        }
        // the tree's count, in the thirty goods' units, is cleared, and the goods are named
        let _ = writeln!(ct, "discover = {{}}\nuses = {:?}", m.uses);
    }
    // history's year of every idea of the game not known in 1750 (docs/designs/schedule.md): no idea is found
    // before it. From data/abroad_history.toml where it has the idea, else matter's row's first decade (or its
    // first buyer's year, for a works that waits on one), else the year the tree's entry aims at
    let row_year: BTreeMap<String, i64> = cards.values().chain(ways.iter()).filter(|c| c.land.is_none() && !c.known).map(|c| (c.method(), c.year as i64)).collect();
    let target: BTreeMap<String, i64> = base.game.methods.iter().filter_map(|m| m.target.map(|y| (m.name.clone(), y))).chain(base.tech_targets.iter().map(|(n, y)| (n.clone(), *y))).collect();
    let ideas: BTreeSet<String> = works.iter().filter(|(_, k)| !**k).map(|(n, _)| n.clone()).chain(base.techs.iter().filter(|n| !base.techs_known.contains(*n)).cloned()).collect();
    let _ = writeln!(ct, "\n# History's year of each idea not known in 1750, before which no region finds it (docs/designs/schedule.md):");
    let _ = writeln!(ct, "# crates/isostate-matter/data/abroad_history.toml's where it has the idea, else the first decade of matter's row");
    let _ = writeln!(ct, "# (a works that waits on its first buyer: the buyer's), else the year the tree's entry aims at. One table, to be");
    let _ = writeln!(ct, "# edited as one; `tree.pace` moves every year of it at once.\n[history]");
    let mut none = Vec::new();
    for n in &ideas {
        match base.abroad.get(n).copied().or_else(|| row_year.get(n).copied()).or_else(|| target.get(n).copied()) {
            Some(y) => {
                let _ = writeln!(ct, "{n} = {y}");
            }
            None => none.push(n.as_str()),
        }
    }
    if !none.is_empty() {
        return Err(format!("the export has no year for the ideas {}: neither data/abroad_history.toml, matter's rows nor the tree gives one", none.join(", ")));
    }
    let content = ct;
    // what the core will read must read
    let read = toml::from_str::<toml::Value>(&content).map_err(|e| format!("the export wrote a content.toml that does not read: {e}"))?;
    // and no idea of it waits on itself
    no_wait_in_a_ring(&read)?;

    // ---- tasks.toml: the compile's, the meadow beside the pasture, the machines the export's works make
    let mut tasks = base.tasks.replace("names = [\"pasture\"]", "names = [\"pasture\", \"meadow\"]").replace("\"pasture\", \"forestry\"", "\"pasture\", \"meadow\", \"forestry\"")
        .replace("on = [\"farm\", \"pasture\"]", "on = [\"farm\", \"pasture\", \"meadow\"]");
    for u in &ch.task_use {
        let g = mx.good(&u.key).ok_or_else(|| format!("data/choices.toml: [[task_use]] {}: no good {:?}", u.name, u.key))?;
        let c = cards.get(&g).ok_or_else(|| format!("data/choices.toml: [[task_use]] {}: {} is no good of the export", u.name, u.key))?;
        let start = tasks.find(&format!("[[use]]\nname = {:?}\n", u.name)).ok_or_else(|| format!("tasks: no [[use]] {}", u.name))?;
        // the block and the comment above it
        let from = tasks[..start].trim_end_matches('\n').rfind("\n\n").map_or(0, |i| i + 2);
        let end = tasks[start + 8..].find("\n[[").map_or(tasks.len(), |e| start + 8 + e + 1);
        let end = tasks[..end].trim_end_matches('\n').rfind("\n\n").filter(|&e| e > start).map_or(end, |e| e + 2);
        tasks.replace_range(from..end, &format!("{}\n\n", u.text.replace("{good}", &c.name).replace("{plant}", &fmt(1.0 / c.per)).trim()));
        if !tasks[from..].starts_with('#') && !tasks[from..].starts_with('[') {
            return Err(format!("tasks: [[use]] {} replaced badly", u.name));
        }
    }
    // the works buy the hoist from its makers even after electric drives are devised (its block above): the
    // tree's own table has the drive replace it, which the matter world's never did
    if ch.task_use.iter().any(|u| u.name == "hoist") {
        tasks = tasks.replace("\nreplaces = \"hoist\"\n", "\n");
    }
    // ---- market_tasks.toml: each export method's hours by class
    let mut mt = String::from("# Written by the export (cargo run -p isostate-matter -- compile) from matter's hours by class at 1750.\n# Shares in order of haul, tend, clerk, judge and presence.\n\n");
    for c in cards.values().chain(ways.iter()) {
        if let Some(l) = &c.land {
            let _ = writeln!(mt, "# {} grown on land (sector {})", c.name, l.sector);
            continue;
        }
        let m = c.method();
        let hours = &mx.split[c.row];
        let keyed = hours.kind.map(|k| !crate::labour::through_rule(&crate::kinds::all()[k]));
        match keyed {
            None => {
                let _ = writeln!(mt, "# {m} kept as written (no kind)");
            }
            Some(true) => {
                let _ = writeln!(mt, "# {m} kept as written (keyed)");
            }
            Some(false) if hours.split.iter().sum::<f64>() == 0.0 => {
                let _ = writeln!(mt, "# {m} kept as written (no hours)");
            }
            Some(false) => {
                let _ = writeln!(mt, "[[kind]]\nname = {m:?}\ntasks = {}\nmethods = [{m:?}]\n", compile::shares_text(&compile::shares(&hours.split)));
            }
        }
    }
    let mt = mt.trim_end().to_string() + "\n";
    // ---- groups.toml
    let mut groups: BTreeMap<(String, String), Vec<String>> = BTreeMap::new();
    for c in cards.values() {
        let rule = ch.group.iter().find(|r| group_matches(r, c)).ok_or_else(|| format!("data/choices.toml: no [[group]] takes {} ({})", c.name, c.key))?;
        groups.entry((rule.section.clone(), rule.label.clone())).or_default().push(c.name.clone());
    }
    for (section, label, good) in [("fuel_power", "Refined fuels", "coke"), ("metals", "Metalworking", "bar_iron"), ("metals", "Metalworking", "firebrick"),
        ("stone_clay", "Minerals", "crushed_limestone"), ("chemicals", "Salts and acids", "calcium_carbonate"), ("made_goods", "Household goods", "hard_soap")] {
        groups.entry((section.into(), label.into())).or_default().push(good.into());
    }
    let mut gt = String::new();
    for ((section, label), members) in &groups {
        let _ = writeln!(gt, "[[goods_group]]\nname = {:?}\nlabel = {label:?}\nsection = {section:?}\nmembers = {members:?}\n", format!("matter_{}", slug(label)));
    }
    // ---- markets.csv
    let mut csv = String::from("name,label,matter,row,year,amount_per_load,kg_per_load,need,price,shop_size,labour_hours,heat,known,ground,plant\n");
    for c in cards.values() {
        let q = |s: &str| if s.contains(',') || s.contains('"') { format!("\"{}\"", s.replace('"', "\"\"")) } else { s.to_string() };
        let _ = writeln!(csv, "{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}", c.name, q(&c.label), q(&c.key), q(&mx.hm.rows[c.row].name), c.year, fmt(c.per), c.kg.map_or(String::new(), fmt),
            need.get(&c.g).map_or("", |s| s.as_str()), fmt(prices[&c.name]), fmt(c.k0), fmt(c.acc.labour_h()), fmt(c.heat), c.known,
            q(&c.ground.keys().cloned().collect::<Vec<_>>().join(" ")), q(&c.bill));
    }
    Ok(vec![("content.toml".into(), content), ("tasks.toml".into(), tasks), ("market_tasks.toml".into(), mt), ("groups.toml".into(), gt), ("markets.csv".into(), csv)])
}

fn group_matches(r: &GroupRule, c: &Good) -> bool {
    let kind = c.key.split(':').next().unwrap_or("");
    let rest = c.key.split_once(':').map_or("", |x| x.1);
    let tail = c.key.rsplit(':').next().unwrap_or("");
    (r.kinds.is_empty() || r.kinds.iter().any(|k| k == kind))
        && (r.keys.is_empty() || r.keys.iter().any(|k| k == &c.key || k == tail))
        && (r.starts.is_empty() || r.starts.iter().any(|s| rest.starts_with(s.as_str())))
        && (r.pieces.is_empty() || r.pieces.iter().any(|p| c.key.contains(p.as_str()) || c.name.contains(&slug(p))))
        && (r.need.is_empty() || c.need.as_ref().is_some_and(|n| r.need.contains(n)))
}

/// The method's trade group (make_world.py's): what kind of works it is.
fn method_group(c: &Good) -> String {
    let kind = c.key.split(':').next().unwrap_or("");
    let class = c.acc.folds.is_empty();
    let _ = class;
    if c.need.as_deref() == Some("table") || kind == "nat" || c.key.starts_with("prod:svc:") {
        return "estates".into();
    }
    if c.need.as_deref() == Some("shelter") {
        return "building".into();
    }
    if c.need.as_deref() == Some("clothing") || ["prod:dye", "mat:cotton", "mat:flax", "mat:hemp", "mat:silk", "mat:leather"].contains(&c.key.as_str()) {
        return "textiles".into();
    }
    if kind == "el" {
        return "iron".into();
    }
    if matches!(kind, "ore" | "crushed" | "min" | "mix" | "cp" | "cpd") {
        return "coal".into();
    }
    "engineering".into()
}

fn practice(c: &Good) -> &'static str {
    match method_group(c).as_str() {
        "engineering" if c.inputs.contains_key("electricity") => "electricity",
        "engineering" => "machinery",
        "textiles" => "cloth",
        "iron" | "coal" => "iron",
        _ => "tools",
    }
}

/// No idea of the content written waits on itself through its parents (`needs`), which would leave it never
/// found, and every idea behind it. (Borrowed from the branch `who-knows-how`, 19 December 2026.)
pub fn no_wait_in_a_ring(content: &toml::Value) -> Result<(), String> {
    let mut needs: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for t in ["method", "tech"].iter().flat_map(|k| content.get(*k).and_then(|m| m.as_array()).into_iter().flatten()) {
        if let Some(n) = t.get("name").and_then(|n| n.as_str()) {
            let ps = needs.entry(n).or_default();
            ps.extend(t.get("needs").and_then(|x| x.as_array()).into_iter().flatten().filter_map(|x| x.as_str()));
        }
    }
    // the ideas reached from each, depth first; a name met again on the path is a ring
    fn walk<'a>(n: &'a str, needs: &BTreeMap<&'a str, Vec<&'a str>>, path: &mut Vec<&'a str>, done: &mut BTreeSet<&'a str>) -> Result<(), String> {
        if done.contains(n) {
            return Ok(());
        }
        if let Some(i) = path.iter().position(|p| *p == n) {
            return Err(format!("the export's ideas wait on each other in a ring: {} -> {n}", path[i..].join(" -> ")));
        }
        path.push(n);
        for p in needs.get(n).into_iter().flatten() {
            walk(p, needs, path, done)?;
        }
        path.pop();
        done.insert(n);
        Ok(())
    }
    let mut done = BTreeSet::new();
    for n in needs.keys() {
        walk(n, &needs, &mut Vec::new(), &mut done)?;
    }
    Ok(())
}

fn hls_to_rgb(h: f64, l: f64, s: f64) -> (f64, f64, f64) {
    let m2 = if l <= 0.5 { l * (1.0 + s) } else { l + s - l * s };
    let m1 = 2.0 * l - m2;
    let v = |hue: f64| {
        let hue = hue.rem_euclid(1.0);
        if hue < 1.0 / 6.0 {
            m1 + (m2 - m1) * hue * 6.0
        } else if hue < 0.5 {
            m2
        } else if hue < 2.0 / 3.0 {
            m1 + (m2 - m1) * (2.0 / 3.0 - hue) * 6.0
        } else {
            m1
        }
    };
    (v(h + 1.0 / 3.0), v(h), v(h - 1.0 / 3.0))
}

/// The kind of a good of matter's, for the choices' rules.
pub fn kind_of(mx: &Matter, g: usize) -> &'static str {
    match mx.hm.goods[g].kind {
        Kind::Ore(_) => "ore",
        Kind::Crushed(_) => "crushed",
        Kind::Mineral(_) => "mineral",
        Kind::Compound(_) => "compound",
        Kind::Mix(_) => "mix",
        Kind::Heat(_) | Kind::Work | Kind::Electricity => "energy",
        Kind::Air | Kind::Water => "free",
    }
}

/// The export's files against those in `data/matter/`: the names of those that differ.
pub fn differ(root: &Path, files: &[(String, String)]) -> Vec<String> {
    files.iter().filter(|(n, text)| read(&root.join("data").join("matter").join(n)).ok().as_deref() != Some(text.as_str())).map(|(n, _)| n.clone()).collect()
}

// ------------------------------------------------------------------------------------------------ the hand's ways

/// One good's hand's way, as `by_hand.toml` writes it.
struct HandWay {
    good: String,
    year: i32,
    row: String,
    /// hours a load by hand: this step and the steps folded into it, matter's own, with the rents of their ground
    hours: f64,
    inputs: BTreeMap<String, f64>,
    heat: f64,
    tools: f64,
    ground: BTreeMap<String, f64>,
    /// hours a load made wholly by hand from what the ground gives, every step by hand (`hand_way::prices`)
    whole: f64,
    /// hours a load by matter's cheapest way in the same decade, by hand or not
    cheapest: f64,
    folds: Vec<String>,
}

/// The hand's way of every good a works of the world makes (docs/designs/supply.md, piece 2), and the file that
/// writes them, `by_hand.toml`. For each such good: the first decade, from its own first year, in which a person with
/// hand tools and a hearth could make it (`hand_way`); of matter's goods that stand for it, the one cheapest by hand
/// then; its cheapest hand's way, and every good of matter it takes that is none of the world's folded through that
/// good's own cheapest hand's way, as a card folds (`card`). What is a good of the world is bought. A good with no
/// hand's way in any decade, or whose fold would need a step that is none, has none, and is listed.
fn hand_ways(mx: &Matter, ch: &Choices, world: &Game, map: &Map, tools_h: f64, cache: &std::cell::RefCell<BTreeMap<i32, crate::solve::Prices>>)
    -> Result<(String, Vec<String>), String> {
    let marks = crate::hand_way::marks(&mx.hm, &ch.hand)?;
    let hand_menu = crate::hand_way::menu(&mx.hm);
    let n = mx.hm.rows.len();
    // each decade: the rows it allows, its prices with the world's goods bought at matter's cheapest way of the
    // decade and the rest made by hand, and the prices with everything made by hand
    let decade: std::cell::RefCell<BTreeMap<i32, (Vec<bool>, crate::solve::Prices, crate::solve::Prices)>> = std::cell::RefCell::new(BTreeMap::new());
    let at = |y: i32| -> std::cell::Ref<'_, (Vec<bool>, crate::solve::Prices, crate::solve::Prices)> {
        if !decade.borrow().contains_key(&y) {
            let cap = crate::history::capability(y, &mx.e.top);
            let allowed = mx.hm.allowed(&cap);
            let bought: Vec<(usize, f64)> = {
                let p = mx.prices_at(cache, y);
                map.of.keys().filter(|&&g| p.p[g].is_finite()).map(|&g| (g, p.p[g])).collect()
            };
            let mixed = crate::hand_way::prices(&hand_menu, &marks, &allowed, &mx.rents, &bought);
            let whole = crate::hand_way::prices(&hand_menu, &marks, &allowed, &mx.rents, &[]);
            decade.borrow_mut().insert(y, (allowed, mixed, whole));
        }
        std::cell::Ref::map(decade.borrow(), |c| &c[&y])
    };
    // the goods a works makes, each with the first year one of its works is known
    let land: BTreeSet<&str> = world.sectors.iter().map(|s| s.good.as_str()).collect();
    let mut made: BTreeMap<String, i32> = BTreeMap::new();
    for m in world.methods.iter().filter(|m| !m.output.is_empty() && !land.contains(m.output.as_str())) {
        let y = if m.known { 1750 } else { m.target.unwrap_or(1751) as i32 };
        let e = made.entry(m.output.clone()).or_insert(y);
        *e = (*e).min(y);
    }
    let mut stands: BTreeMap<&str, Vec<(usize, f64)>> = BTreeMap::new();
    for (&g, (w, per)) in &map.of {
        stands.entry(w.as_str()).or_default().push((g, *per));
    }
    let soil: BTreeSet<usize> = ["nat:N", "nat:K", "nat:P"].iter().filter_map(|k| mx.good(k)).collect();
    let mut bought = vec![false; mx.hm.goods.len()];
    for &g in map.of.keys() {
        bought[g] = true;
    }
    let (mut ways, mut none) = (Vec::new(), Vec::new());
    'good: for (w, &first) in &made {
        let Some(gs) = stands.get(w.as_str()) else {
            none.push(format!("{w} (no good of matter's stands for it)"));
            continue;
        };
        let from = (first.max(1750) + 9) / 10 * 10;
        for year in (from..=2050).step_by(10) {
            let d = at(year);
            let (allowed, mixed, whole_p) = (&d.0, &d.1, &d.2);
            // of matter's goods that stand for it, the one cheapest a load by its best hand's way
            let Some((g, per, r)) = gs.iter().filter(|(_, per)| *per > 0.0)
                .filter_map(|&(g, per)| crate::hand_way::best_row(&mx.hm, &marks, allowed, &mixed.p, &mx.rents, &bought, g).map(|(r, c)| (g, per, r, c * per)))
                .min_by(|a, b| a.3.total_cmp(&b.3)).map(|(g, per, r, _)| (g, per, r)) else { continue };
            let fold: BTreeMap<usize, usize> = mixed.best.iter().enumerate().filter_map(|(i, b)| b.filter(|&b| b < n).map(|b| (i, b))).collect();
            let whole = whole_p.p[g] * per;
            let ph = mixed.p.clone();
            drop(d);
            let row = &mx.hm.rows[r];
            let q = row.out_of(g) - row.in_of(g);
            let s = per / q;
            let f = Folder { mx, map, fold, count: BTreeMap::new(), depth: ch.load.fold_depth, year, best: cache, fold_inv: true, soil: soil.clone() };
            let mut acc = Acc::default();
            acc.add_row(mx, r, s);
            for &(i, a) in &row.ins {
                if i != g {
                    f.take(&mut acc, i, a * s, false, 1);
                }
            }
            // every step folded must be a hand's way: a good with none at the year fell back on matter's best
            for (key, (rname, _)) in &acc.folds {
                let ok = mx.good(key).and_then(|fg| f.fold.get(&fg)).is_some_and(|&fr| mx.hm.rows[fr].name == *rname);
                if !ok {
                    none.push(format!("{w} (its hand's way of {year} takes {key}, which no hand's way makes)"));
                    continue 'good;
                }
            }
            if !acc.dropped.is_empty() {
                none.push(format!("{w} (its hand's way of {year} drops {})", acc.dropped.keys().cloned().collect::<Vec<_>>().join(", ")));
                continue 'good;
            }
            // the row's other outputs take their share of its cost by their worth made by hand
            let v_main = per * ph[g];
            let v_other: f64 = row.outs.iter().filter(|o| o.0 != g && ph[o.0].is_finite()).map(|o| o.1 * s * ph[o.0]).sum();
            let share = if v_other > 0.0 && v_main > 0.0 { v_main / (v_main + v_other) } else { 1.0 };
            let hours = (acc.labour_h() + acc.rent) * share;
            let inputs: BTreeMap<String, f64> = acc.inputs.iter().filter(|(_, v)| **v > 0.0).map(|(k, v)| (k.clone(), v * share)).collect();
            let mut ground = BTreeMap::new();
            for (site, amount) in &acc.sites {
                *ground.entry(field_of(ch, site).unwrap_or_else(|| format!("?{site}"))).or_insert(0.0) += amount * share;
            }
            let cheapest = mx.prices_at(cache, year).p[g] * per;
            ways.push(HandWay {
                good: w.clone(), year, row: row.name.clone(), hours, inputs, heat: acc.heat * share, tools: hours * ch.load.tool_months / tools_h, ground, whole, cheapest,
                folds: acc.folds.iter().map(|(k, (rn, a))| format!("{k} {} by {rn:?}", sig(*a, 5))).collect(),
            });
            continue 'good;
        }
        none.push(format!("{w} (no hand's way in any decade from {from})"));
    }

    // ---- the file
    let in_1750: Vec<&String> = made.iter().filter(|(_, y)| **y <= 1750).map(|(w, _)| w).collect();
    let by_hand_1750 = ways.iter().filter(|h| h.year == 1750 && in_1750.contains(&&h.good)).count();
    let fmt = |x: f64| format!("{}", sig(x, 9));
    let table = |m: &BTreeMap<String, f64>| format!("{{ {} }}", m.iter().filter(|(_, v)| **v > 0.0).map(|(k, v)| format!("{k} = {}", fmt(*v))).collect::<Vec<_>>().join(", "));
    let mut t = String::new();
    let _ = writeln!(t, "# MADE AT HOME: each good a works makes, made by hand (docs/designs/supply.md, piece 2). Written by the export; do not");
    let _ = writeln!(t, "# edit it by hand:\n#\n#   cargo run -p isostate-matter -- compile\n#");
    let _ = writeln!(t, "# A hand's way is a row of matter a person can work with hand tools and a hearth: no engine, no current, no heat over");
    let _ = writeln!(t, "# {} C, no key but the hearth's crafts, no shaft or well, and the work of a wheel or a horse done by hand at {:?}", ch.hand.hearth_c, ch.hand.work_row);
    let _ = writeln!(t, "# (crates/isostate-matter/src/hand_way.rs; the choices in data/choices.toml, [hand]). It has no plant bill and no least");
    let _ = writeln!(t, "# size: a works' card is written for a works at its usual size, and this is not one. Each entry is a load of the good,");
    let _ = writeln!(t, "# made in the first decade a hand could, from the good's first year:");
    let _ = writeln!(t, "#   hours    matter's hours by hand, this step and every step of a good that is none of the world's, folded in");
    let _ = writeln!(t, "#   labor    the same in worker-months ({HOURS_A_MONTH} hours a month)");
    let _ = writeln!(t, "#   inputs   the world's goods it takes, bought; heat, the core's units of heat (timber's 1.0), at a hearth");
    let _ = writeln!(t, "#   tools    the hands' tools it holds a load of monthly making: {} of their wages, as every works holds", if ch.load.tool_months == 1.0 { "a month".to_string() } else { format!("{} months", ch.load.tool_months) });
    let _ = writeln!(t, "#   ground   what it digs or tills itself, by field");
    let _ = writeln!(t, "#   whole    hours a load with every step from the ground by hand, rents in (matter's recursion over the hand's ways);");
    let _ = writeln!(t, "#            none where some step down the chain has no hand's way (a crop ploughed by a beast)");
    let _ = writeln!(t, "#   cheapest hours a load by matter's cheapest way in that decade, by hand or not, its plant charged as matter charges it");
    let _ = writeln!(t, "#\n# Goods a works makes: {}; with a hand's way: {}. Known in 1750: {}; with a hand's way in 1750: {}.", made.len(), ways.len(), in_1750.len(), by_hand_1750);
    let _ = writeln!(t, "# With none ({}):", none.len());
    for n in &none {
        let _ = writeln!(t, "#   {n}");
    }
    for h in &ways {
        let _ = writeln!(t, "\n# {}: matter's {:?} ({}); by hand {:.4} hours a load, wholly by hand {:.4}, by the cheapest way {:.4}", h.good, h.row, h.year, h.hours, h.whole, h.cheapest);
        if !h.folds.is_empty() {
            let _ = writeln!(t, "# folded: {}", h.folds.join("; "));
        }
        let _ = writeln!(t, "[[hand]]\ngood = \"{}\"\nyear = {}\nhours = {}\nlabor = {}", h.good, h.year, fmt(h.hours), fmt(h.hours / HOURS_A_MONTH));
        if h.inputs.values().any(|v| *v > 0.0) {
            let _ = writeln!(t, "inputs = {}", table(&h.inputs));
        }
        if h.heat > 0.0 {
            let _ = writeln!(t, "heat = {}", fmt(h.heat));
        }
        if h.tools > 0.0 && h.tools.is_finite() {
            let _ = writeln!(t, "tools = {}", fmt(h.tools));
        }
        if !h.ground.is_empty() {
            let _ = writeln!(t, "ground = {}", table(&h.ground));
        }
        if h.whole.is_finite() {
            let _ = writeln!(t, "whole = {}", fmt(h.whole));
        }
        let _ = writeln!(t, "cheapest = {}", fmt(h.cheapest));
    }
    let notes = vec![format!("hand's ways: {} of the {} goods a works makes; {} of the {} known in 1750 ({} with none)", ways.len(), made.len(), by_hand_1750, in_1750.len(), none.len())];
    Ok((t, notes))
}

/// The least works where no source names it (`compile::Sizes`): matter's marks of the rows a hand can work.
fn sizes(mx: &Matter, ch: &Choices) -> Result<compile::Sizes, String> {
    Ok(compile::Sizes { by_hand: crate::hand_way::marks(&mx.hm, &ch.hand)?, shop_hands: ch.load.shop_hands, factory_hands: ch.load.factory_hands })
}
