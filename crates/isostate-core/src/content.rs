//! Load content (goods, services, sectors, methods, techs) into flat arrays.
//!
//! Everything downstream works with integer indices and plain arrays, so this is
//! the only place that knows about names.

use std::collections::{BTreeMap, HashMap};
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::mat::Mat;

/// The content file shipped with the repository, embedded at compile time: its
/// stage 0 and the production tree's stages laid over it (docs/rules/tree.md).
pub const DEFAULT_CONTENT_TOML: &str = include_str!("../../../data/content.toml");

/// The flat tables the simulation reads. Field names follow the Python content dict `C`.
#[derive(Clone, Debug, Default)]
pub struct Content {
    pub start_year: i64,
    pub end_year: i64,
    pub G: usize,
    /// When each good begins: `Begins::Start` for a good every run has from the
    /// start (no `begins` in the file), or an idea (docs/rules/goods.md).
    pub good_begins: Vec<Begins>,
    /// Household goods that wait on discovery, by good and idea.
    pub shop_when_known: Vec<(usize, usize)>,
    pub good_name: Vec<String>,
    pub good_label: Vec<String>,
    pub good_color: Vec<String>,
    pub good_index: HashMap<String, usize>,
    pub weight: Vec<f64>,
    pub base_price: Vec<f64>,
    /// UNITS (docs/designs/units.md): the tonnes a unit of each good weighs
    /// (`unit_t`), where it has a mass; `None` where it has none. Nothing in
    /// play reads it: the inspector shows it, and matter's bridge reads it.
    pub unit_t: Vec<Option<f64>>,
    /// Why a good has no mass a unit, and what its unit is instead (`no_mass`);
    /// empty for a good with a mass.
    pub no_mass: Vec<String>,
    pub S: usize,
    pub service_name: Vec<String>,
    pub service_label: Vec<String>,
    pub subsistence: Vec<f64>,
    pub shares: Vec<f64>,
    pub lord_shares: Vec<f64>,
    /// engel: the marginal shares of households far above subsistence (`engel.rs`;
    /// read only when that mechanism is on). `shares_rich` in the services table,
    /// or the mechanism's own set for the needs it knows by name.
    pub shares_rich: Vec<f64>,
    /// engel: the richer set once the lean after 1900 is complete (`engel::rich_now`;
    /// read only when the lean is on). `shares_lean` in the services table, or
    /// `shares_rich` itself, which leans nowhere.
    pub shares_lean: Vec<f64>,
    /// (G, S): how much of each service one unit of each good provides.
    pub props: Mat,
    /// For each need, the goods that serve it and how much, in goods order.
    pub servers: Vec<Vec<(usize, f64)>>,
    pub heat: Vec<f64>,
    pub fuel_goods: Vec<usize>,
    pub NS: usize,
    pub sector_name: Vec<String>,
    pub sector_label: Vec<String>,
    /// The sector's named output (`good` on its card): the good its land is
    /// called by in the news, on the card and in the pictures. Words, pictures
    /// and names read it; nothing values a run by it, which `sector_outputs` does.
    pub sector_good: Vec<usize>,
    /// Every good the sector gives and its yield a run, a run being one unit of
    /// its output (`A * f * L^(1 - alpha)`), the named output first and the
    /// rest by name (`outputs` on its card; the named output alone at a yield
    /// of 1 where the card says nothing). A run is valued through [`revenue`],
    /// and its make is each yield times the runs.
    pub sector_outputs: Vec<Outputs>,
    pub sector_alpha: Vec<f64>,
    pub sector_A: Vec<f64>,
    pub sector_field: Vec<String>,
    /// The sector's pits go below ground: pumps and wagonways serve them, and
    /// no town spreads over their ground (`mine` on its card).
    pub sector_mine: Vec<bool>,
    /// The sector works a deposit that tires as it is dug: the mines' rule
    /// keeps its workings, and the map draws its land as diggings (`digs`).
    pub sector_digs: Vec<bool>,
    /// How the map draws the sector's land: its place in `record::DISP` (`class`).
    pub sector_class: Vec<u8>,
    /// What a reader calls a square of the sector's land ("farmland", "a
    /// colliery": `square` on its card; its label in small letters where the
    /// card says none).
    pub sector_square: Vec<String>,
    /// What a district of its land is called, as a line serves it ("farms",
    /// "collieries": `district` on its card; "district" where it says none).
    pub sector_district: Vec<String>,
    /// The trade a district of its land is known for, where more of the
    /// district's hands work it than the island's do ("coal", "iron", "stone":
    /// `trade` on its card; empty for land that is farmed, which is "farm").
    pub sector_trade: Vec<String>,
    pub M: usize,
    pub method_name: Vec<String>,
    pub method_label: Vec<String>,
    /// The method's named output (`output` on its card): the good its works are
    /// called by in the news, on the card and in the pictures. Words, pictures
    /// and names read it; nothing values a run by it, which `method_outputs` does.
    pub method_out: Vec<usize>,
    /// Every good the method makes and its yield a run, the named output first
    /// and the rest by name (`outputs` on its card; the named output alone at
    /// a yield of 1 where the card says nothing). Its inputs, heat, labour and
    /// plant below are a run's; a run is valued through [`revenue`].
    pub method_outputs: Vec<Outputs>,
    /// (M, G): goods per run.
    pub m_in: Mat,
    pub m_heat: Vec<f64>,
    pub m_labor: Vec<f64>,
    /// (M, G): goods per run a month of capacity.
    pub m_cap: Mat,
    pub m_K0: Vec<f64>,
    /// Least capacity (runs a month) that can be commissioned at a new site.
    /// Zero for a divisible plant. K0 remains the reference for running costs.
    pub m_min_capacity: Vec<f64>,
    pub m_A0: Vec<f64>,
    pub m_Q0: Vec<f64>,
    pub m_b: Vec<f64>,
    pub NT: usize,
    pub tech_name: Vec<String>,
    pub tech_label: Vec<String>,
    /// "method" or "tech"
    pub tech_kind: Vec<String>,
    pub tech_known: Vec<bool>,
    /// Whether the idea's label names many things and takes a plural verb in
    /// the news ("Railways come by sea"): the content's `plural` mark, never
    /// guessed from a final s (glass, gas, a brickworks). See `agree`.
    pub tech_plural: Vec<bool>,
    /// (NT, G): cumulative production thresholds counted from the start year, 0 = not needed;
    /// negative values mean "N years of start-year output" and are resolved after warm-up.
    pub tech_disc: Mat,
    pub tech_headline: Vec<String>,
    pub tech_story: Vec<String>,
    // TREE (docs/rules/tree.md): what an overlay may say of a good, a need or a
    // method beyond what the port's file says. All of it is empty or "not said"
    // in the port's content, and then the port's own tables are read instead.
    /// The stage of the game's overlay laid over this content (0: none).
    pub stage: u32,
    /// Monthly loss of stock, where the content says it; `None` is none.
    pub decay: Vec<Option<f64>>,
    /// Opening stock a head (and the opening guess of a month's trade), where the
    /// content says it; `None` is none.
    pub stock0: Vec<Option<f64>>,
    /// Carried between towns. False for a good made where it is used (building
    /// work, town gas): it is left out of the monthly trade.
    pub traded: Vec<bool>,
    /// Months of sales the merchants mean to hold, where the content says it;
    /// `None` is `P.price_target_months`. 0 is a good that does not keep
    /// (electricity): what is not sold in a month is lost at its end, and its
    /// price moves on the month's asking against its making (docs/rules/tree.md,
    /// "After 1900: electricity").
    pub stock_months: Vec<Option<f64>>,
    /// Opens at its ceiling price in every town (the overlay's `opens_dear`): a
    /// good nobody has in 1750 that households and works would otherwise buy
    /// at its base price as if they could get it (`tree::opening_price`).
    pub opens_dear: Vec<bool>,
    /// The logit's width within each need; empty is `P.logit_theta` for all.
    pub theta: Vec<f64>,
    /// WANTS (docs/rules/wants.md): each need's end, the quantity a head a
    /// month at which one more unit is worth nothing (`[services] ends`);
    /// infinite where the content gives none. Read only under `wants.ends`.
    pub ends: Vec<f64>,
    /// WANTS: the life of room in years (`[services.room] life`; nought where
    /// the content says none), and the goods that put up room with the m² of
    /// floor a unit puts up (`builds`). Read only under `wants.room`.
    pub room_life: f64,
    pub room_builds: Vec<(usize, f64)>,
    /// The family trade a method belongs to, by its name ("" where the content
    /// does not say, and the families' own list of the port's methods is used).
    pub method_group: Vec<String>,
    /// Built in 1750 where its good is wanted (the overlay's `seed = true`).
    pub method_seed: Vec<bool>,
    /// The year an invention is aimed at (0: none). Read by nothing in the
    /// engine: it is there for whoever fits thresholds and reads a run.
    pub tech_target: Vec<i64>,
    /// The first year an invention may be found (the overlay's `found_after`;
    /// 0: any year). No number is drawn for it before then (`tech::discovery`).
    /// Nothing in the port's content says it, and nothing is laid under
    /// `tree.causes` (docs/rules/causes.md).
    pub tech_after: Vec<i64>,
    /// The idea's thresholds are read a head (the overlay's `per_head`): what
    /// the island has made of each good since the start over its people at the
    /// year's end. Said only by the ideas of step 4's first stage, the office
    /// machines' three, whose thresholds were a head as uses.
    pub tech_per_head: Vec<bool>,
    /// Laid under step 4's first stage (`tree.causes`, docs/rules/causes.md):
    /// no idea has a floor year, each machine for tasks waits on an idea of its
    /// own and on no thresholds of its own (`tasks::table_from`), and the table
    /// of years abroad is history's.
    pub causes: bool,
    /// Each idea's parents (the overlay's `needs`, by place in `tech_name`):
    /// ideas that must be known on the island before its own chance may find
    /// it (`tech::discovery`). Empty for every idea but the rungs of step 4's
    /// stage 3, which are laid only under `tasks.rungs` (docs/rules/tasks.md,
    /// "Rungs").
    pub tech_needs: Vec<Vec<usize>>,
    /// Laid under step 4's stage 3 (`tasks.rungs`): the rungs' own ideas are
    /// in the content, and each machine for tasks reads its ladder
    /// (`tasks::Use::rungs`).
    pub rungs: bool,
    /// How far an idea of medicine lowers the yearly hazard of children, the
    /// working ages and the old where a town knows it whole and its food is
    /// full (the overlay's `medicine`; nought for every other idea). Laid only
    /// while the people are played (`tree::content`, docs/rules/medicine.md).
    pub tech_medicine: Vec<[f64; 3]>,
    /// Square metres of ground a hand of the method's plant takes, as the books
    /// reckon it (`works::land_take`, docs/rules/works.md, "The ground a works
    /// takes"); 0 where the content does not say, and then `works.hands_per_cell`
    /// fills a cell. Nothing in the port's content says it.
    pub m_ground: Vec<f64>,
    /// History's number for a method whose books still keep the old number
    /// (`m_ground` 2,000, today's books): it waits for the stage that lays the
    /// old towns out anew. 0 where the books already use history's number.
    pub m_ground_history: Vec<f64>,
    /// Water power reserved at the usual capacity K0, gross kW of the
    /// cell's flow and fall. Zero unless a world requires the method's site.
    pub m_water_kw: Vec<f64>,
    /// Where true, each unit takes the ingredients as written. Learning,
    /// scale and management can still save heat, labour and machine time.
    pub m_fixed_inputs: Vec<bool>,
    /// TASKS (docs/rules/tasks.md): the classes of task and the machines for
    /// them (`data/tasks.toml`), filled by `default_content`; empty in a
    /// content read from a file alone.
    pub tasks: crate::tasks::TaskTable,
    /// The year abroad knows each idea and each use (docs/rules/abroad.md):
    /// `data/abroad.toml` as built in, or the file `abroad.file` names, laid
    /// as the run begins (`tree::content`). Read only while ideas come by sea.
    pub abroad: crate::abroad::Table,
    /// MACHINES (docs/rules/machines.md, "The land's machines on the
    /// content's lines"): the land's machines and improvements of the ground,
    /// read from their lines (`[[improvement]]`) in the content's order, each
    /// whose idea and goods the content has. Husbandry's line is among them
    /// and is read only under `machines.husbandry_bought`.
    pub improvements: Vec<crate::machines::Improvement>,
    /// The same lines as the content writes them, every one, for the tree's
    /// later stages to resolve again (`tree::raw_of`).
    pub(crate) improvement_lines: Vec<crate::machines::RawImprovement>,
    /// The goods the land's machines buy (`machines::machine_goods`), a
    /// column each in the month's ledger: machinery and rails in the game.
    pub land_goods: Vec<usize>,
    /// The good the land machines' quality learns on (`[land_machines]`'s
    /// `learns_on`; steel in the game's content), by name.
    pub land_learns_on: String,
    /// The land machines' ladder of ceilings (`[land_machines]`'s `rungs`),
    /// read only under `machines.rungs` (docs/rules/machines.md, "The land's
    /// rungs").
    pub land_rungs: Vec<crate::ladder::Rung>,
    /// `[land_machines]` as written, for `tree::raw_of`.
    pub(crate) land_machines: crate::machines::RawLandMachines,
    /// The news's groups of shares as the content writes them, in its order:
    /// (name, kind, members), kind being "method", "service" or "heat"
    /// (`[[news.group]]`; `tree::port_groups` keeps what the content has).
    pub news_groups: Vec<crate::tree::ShareGroup>,
    /// The crossings the news tells of: (group, member, title, text), `{share}`
    /// in the text being the share as a whole percentage (`[[news.crossing]]`).
    pub news_crossings: Vec<(String, String, String, String)>,
    /// GOODS GROUPS (docs/designs/goods-ui.md): the sections and the goods
    /// groups as the content writes them (`[[goods_section]]`,
    /// `[[goods_group]]`), every member by name, whether the content has it
    /// or not; `goods_groups::Key::of` keeps what it has. No rule reads them.
    pub goods_sections: Vec<crate::goods_groups::SectionLine>,
    pub goods_groups: Vec<crate::goods_groups::GroupLine>,
}

/// What a method or a sector gives in one run: each good and its yield, the
/// named output first (docs/designs/core-interfaces.md, interface 1). Every
/// list in the game has one entry today, at a yield of 1.
pub type Outputs = Vec<(usize, f64)>;

/// What one run brings in, its revenue: the sum over its outputs of the yield
/// times what the good fetches, `fetch(g)`, which the caller says (the price
/// less the carriage to market for a works, the town's price for the land's
/// machines). Every place that values a run reads it here. The sum begins with
/// the named output's term, not with nought, so that with one output at a
/// yield of 1 it is `fetch` of that good to the last bit.
pub fn revenue(outputs: &[(usize, f64)], mut fetch: impl FnMut(usize) -> f64) -> f64 {
    let (&(g, y), rest) = outputs.split_first().expect("a method or a sector has its named output");
    rest.iter().fold(y * fetch(g), |r, &(g, y)| r + y * fetch(g))
}

/// What one run weighs: the same sum as [`revenue`], with each good's weight.
pub fn weight_of_run(C: &Content, outputs: &[(usize, f64)]) -> f64 {
    revenue(outputs, |g| C.weight[g])
}

/// What `runs` runs make of each good: its yield times the runs.
pub fn made(outputs: &[(usize, f64)], runs: f64) -> impl Iterator<Item = (usize, f64)> + '_ {
    outputs.iter().map(move |&(g, y)| (g, y * runs))
}

/// A card's list of outputs read against its named output: the named output
/// first, at the yield the list gives it, and the rest by name; the named
/// output alone at a yield of 1 where the list is empty. A list that leaves
/// out the named output, or gives a yield of nought or less, is refused.
fn outputs_of(card: &str, named: &str, list: &BTreeMap<String, f64>, good: &dyn Fn(&str) -> Result<usize, String>) -> Result<Outputs, String> {
    if list.is_empty() {
        return Ok(vec![(good(named)?, 1.0)]);
    }
    let Some(&y) = list.get(named) else {
        return Err(format!("content: {card} lists its outputs without its named output {named:?}"));
    };
    if let Some((g, y)) = list.iter().find(|(_, y)| !(**y > 0.0)) {
        return Err(format!("content: {card} gives {g:?} a yield of {y}, where a yield is above nought"));
    }
    let mut out = vec![(good(named)?, y)];
    for (g, &y) in list.iter().filter(|(g, _)| *g != named) {
        out.push((good(g)?, y));
    }
    Ok(out)
}

/// The list of outputs as a card writes it: nothing for the named output alone
/// at a yield of 1, which is what a card that says nothing means.
pub(crate) fn outputs_card(C: &Content, outputs: &[(usize, f64)]) -> BTreeMap<String, f64> {
    match outputs {
        [(_, y)] if *y == 1.0 => BTreeMap::new(),
        _ => outputs.iter().map(|&(g, y)| (C.good_name[g].clone(), y)).collect(),
    }
}

/// Refused, not run wrong: a game is not made from a content in which any
/// method or sector has more than one output while the market for goods made
/// together is off (`joint.enabled`, docs/rules/joint.md; under it
/// `joint::check_content` is read instead). Read by every way a game is made
/// (`tree::files`).
pub fn one_output_each(C: &Content) -> Result<(), String> {
    let cards = (0..C.NS).map(|s| ("sector", &C.sector_name[s], &C.sector_outputs[s])).chain((0..C.M).map(|m| ("method", &C.method_name[m], &C.method_outputs[m])));
    for (kind, name, outs) in cards {
        if outs.len() > 1 {
            let goods: Vec<&str> = outs.iter().map(|&(g, _)| C.good_name[g].as_str()).collect();
            return Err(format!(
                "content: the {kind} {name:?} makes {}, and a game is not made from a content in which a {kind} makes more than one good while the market for goods made together is off: joint.enabled turns it on (docs/rules/joint.md; docs/designs/core-interfaces.md, interface 2)",
                goods.join(" and ")
            ));
        }
    }
    Ok(())
}

/// When a good begins (the content's `begins`, docs/rules/goods.md).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Begins {
    /// Every run has it from the start: the goods with no `begins`.
    #[default]
    Start,
    /// Once this idea, a method or an invention, is found anywhere on the
    /// island (`begins = "motor_works"`): an index into `tech_name`.
    Idea(usize),
}

impl Content {
    /// Of two words, the one that agrees with idea `t`'s label: `one` for a
    /// label that names one thing or a mass, `many` for one marked `plural`
    /// ("Offices come by sea", "Glass comes by sea"). A method's index is its
    /// idea's, since the ideas list the methods first.
    pub fn agree<'a>(&self, t: usize, one: &'a str, many: &'a str) -> &'a str {
        if self.tech_plural.get(t).copied().unwrap_or(false) { many } else { one }
    }

    /// Index of a good by name; panics on a name the content does not have.
    pub fn gi(&self, name: &str) -> usize {
        match self.good_index.get(name) {
            Some(&g) => g,
            None => panic!("unknown good {name:?}"),
        }
    }

    /// The sum of `f(g)` over the goods, in the goods' order, one term at a time
    /// (`util::sum_in_order`): a good that is nothing in the sum moves it not at
    /// all, so a good added later moves nothing while nothing of it is made,
    /// bought or held (docs/rules/goods.md).
    pub fn sum_goods(&self, f: impl Fn(usize) -> f64) -> f64 {
        crate::util::sum_in_order(self.G, f)
    }

    /// `sum_goods` of a slice with a value for each good.
    pub fn sum_goods_of(&self, v: &[f64]) -> f64 {
        crate::util::sum_in_order(v.len(), |g| v[g])
    }

    /// The same for a slice with a value for each method.
    pub fn sum_methods_of(&self, v: &[f64]) -> f64 {
        crate::util::sum_in_order(v.len(), |m| v[m])
    }

    /// The sector tills its ground: its card's `field` is "fertility" (the
    /// farm). Husbandry, farm machinery and nitrogen are for it, and the
    /// weather strikes it whole.
    pub fn tilled(&self, s: usize) -> bool {
        self.sector_field[s] == "fertility"
    }

    /// The sector grazes its ground: its card's `field` is "pasture".
    pub fn grazed(&self, s: usize) -> bool {
        self.sector_field[s] == "pasture"
    }

    /// The sector works the woods: its card's `field` is "forest", the tree
    /// cover (`land::sector_fields`).
    pub fn wooded(&self, s: usize) -> bool {
        self.sector_field[s] == "forest"
    }

    /// The sector digs and is no mine (the quarry, the clay pit): it has the
    /// quarry's machinery, and its families are the builders'.
    pub fn quarried(&self, s: usize) -> bool {
        self.sector_digs[s] && !self.sector_mine[s]
    }

    /// Whether method `m` makes good `g`, among any of its outputs.
    pub fn method_makes(&self, m: usize, g: usize) -> bool {
        self.method_outputs[m].iter().any(|&(o, _)| o == g)
    }

    /// Whether sector `s` gives good `g`, among any of its outputs.
    pub fn sector_makes(&self, s: usize, g: usize) -> bool {
        self.sector_outputs[s].iter().any(|&(o, _)| o == g)
    }

    fn not_yet_for_sale<'a>(&'a self, tech_year: &'a [i64]) -> impl Iterator<Item = usize> + 'a {
        self.shop_when_known.iter().filter_map(move |&(g, t)| {
            (!self.tech_known[t] && !tech_year.get(t).is_some_and(|&y| y >= 0)).then_some(g)
        })
    }

    /// The household basket at this point in the island's history. A new
    /// product can enter the choice of goods only once its idea is known.
    /// Borrow the ordinary table unless a row actually has to be left out.
    pub fn household_props(&self, tech_year: &[i64]) -> std::borrow::Cow<'_, Mat> {
        let mut props = std::borrow::Cow::Borrowed(&self.props);
        for g in self.not_yet_for_sale(tech_year) {
            props.to_mut().row_mut(g).fill(0.0);
        }
        props
    }

    /// The same basket in list form for the comparison of rural and town prices.
    pub fn household_servers(&self, tech_year: &[i64]) -> std::borrow::Cow<'_, [Vec<(usize, f64)>]> {
        let mut lists = std::borrow::Cow::Borrowed(self.servers.as_slice());
        for g in self.not_yet_for_sale(tech_year) {
            for list in lists.to_mut() {
                list.retain(|&(i, _)| i != g);
            }
        }
        lists
    }

    /// Whether good `g` has begun by `year` (with the ideas found so far in
    /// `tech_year`, `State::tech_year`: a year, or -1 while not found). The
    /// goods every run has from the start always have.
    pub fn good_begun(&self, g: usize, year: i64, tech_year: &[i64]) -> bool {
        match self.good_begins.get(g).copied().unwrap_or_default() {
            Begins::Start => true,
            Begins::Idea(t) => self.tech_known.get(t).copied().unwrap_or(false) || tech_year.get(t).is_some_and(|&y| y >= 0 && y <= year),
        }
    }
}

// The file as it is written. The tree's overlay (`tree.rs`) is laid over these
// by name, so they are open to the crate; the keys marked "tree" are the ones
// the port's file never uses.
#[derive(Clone, Deserialize, Serialize)]
pub(crate) struct RawContent {
    pub(crate) meta: RawMeta,
    pub(crate) services: RawServices,
    pub(crate) heat: BTreeMap<String, f64>,
    pub(crate) sector: Vec<RawSector>,
    pub(crate) method: Vec<RawMethod>,
    #[serde(default)]
    pub(crate) tech: Vec<RawMethod>,
    /// The news's shares (`[[news.group]]`, `[[news.crossing]]`).
    #[serde(default)]
    pub(crate) news: RawNews,
    /// The land's machines and improvements (`[[improvement]]`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) improvement: Vec<crate::machines::RawImprovement>,
    /// The land machines' quality: what it learns on and its ladder.
    #[serde(default)]
    pub(crate) land_machines: crate::machines::RawLandMachines,
    /// The goods' sections and groups (`[[goods_section]]`, `[[goods_group]]`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) goods_section: Vec<crate::goods_groups::SectionLine>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) goods_group: Vec<crate::goods_groups::GroupLine>,
}

/// The news's shares as the content writes them (`Content::news_groups`,
/// `Content::news_crossings`).
#[derive(Clone, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RawNews {
    #[serde(default)]
    pub(crate) group: Vec<RawNewsGroup>,
    #[serde(default)]
    pub(crate) crossing: Vec<RawCrossing>,
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RawNewsGroup {
    pub(crate) name: String,
    pub(crate) kind: String,
    pub(crate) members: Vec<String>,
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RawCrossing {
    pub(crate) group: String,
    pub(crate) member: String,
    pub(crate) title: String,
    pub(crate) text: String,
}

#[derive(Clone, Deserialize, Serialize)]
pub(crate) struct RawMeta {
    pub(crate) start_year: i64,
    pub(crate) end_year: i64,
    /// The stage of the production tree a content written out was laid to
    /// (docs/rules/tree.md); none (0) for `data/content.toml`, whose stage 0 is
    /// read and whose tree is laid over it when a run begins.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) stage: Option<u32>,
    pub(crate) goods: Vec<RawGood>,
}

#[derive(Clone, Deserialize, Serialize)]
pub(crate) struct RawGood {
    pub(crate) name: String,
    pub(crate) label: String,
    pub(crate) weight: f64,
    pub(crate) price: f64,
    pub(crate) color: String,
    /// units (docs/designs/units.md): tonnes a unit, or why there is no mass
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) unit_t: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) no_mass: Option<String>,
    // tree
    pub(crate) decay: Option<f64>,
    pub(crate) stock0: Option<f64>,
    pub(crate) traded: Option<bool>,
    pub(crate) stock_months: Option<f64>,
    pub(crate) opens_dear: Option<bool>,
    pub(crate) shop_when_known: Option<bool>,
    /// goods (docs/rules/goods.md): the name of an idea
    #[serde(default)]
    pub(crate) begins: Option<RawBegins>,
}

/// `begins = "motor_works"`. A good began on a year too (`begins = 1950`)
/// until 10 December 2026, when step 4 of the order toward a stable core took
/// the form away: nothing in the content said it, and a good begins with its
/// cause, an idea, not with a date.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(untagged)]
pub(crate) enum RawBegins {
    Idea(String),
}

#[derive(Clone, Deserialize, Serialize)]
pub(crate) struct RawServices {
    pub(crate) names: Vec<String>,
    pub(crate) labels: Vec<String>,
    pub(crate) subsistence: Vec<f64>,
    pub(crate) shares: Vec<f64>,
    pub(crate) lord_shares: Option<Vec<f64>>,
    pub(crate) shares_rich: Option<Vec<f64>>,
    pub(crate) shares_lean: Option<Vec<f64>>,
    // tree
    pub(crate) theta: Option<Vec<f64>>,
    pub(crate) props: BTreeMap<String, BTreeMap<String, f64>>,
    // wants (docs/rules/wants.md)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) ends: Option<BTreeMap<String, f64>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) room: Option<RawRoom>,
}

/// WANTS: room's table (`[services.room]`): its life in years and the m² of
/// floor a unit of each good that builds puts up.
#[derive(Clone, Debug, Default, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RawRoom {
    pub(crate) life: f64,
    pub(crate) builds: BTreeMap<String, f64>,
}

#[derive(Clone, Deserialize, Serialize)]
pub(crate) struct RawSector {
    pub(crate) name: String,
    pub(crate) label: String,
    pub(crate) good: String,
    pub(crate) alpha: f64,
    #[serde(rename = "A")]
    pub(crate) a: f64,
    pub(crate) field: String,
    /// How the map draws it: a name of `record::DISP`.
    pub(crate) class: String,
    #[serde(default)]
    pub(crate) digs: bool,
    #[serde(default)]
    pub(crate) mine: bool,
    /// What a reader calls a square of it, and a district of them, and the
    /// trade a district of it is known for (`Content::sector_square`,
    /// `sector_district`, `sector_trade`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) square: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) district: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) trade: Option<String>,
    /// Each good it gives and its yield a run, its `good` among them
    /// (`Content::sector_outputs`); empty is its `good` alone at a yield of 1.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub(crate) outputs: BTreeMap<String, f64>,
}

/// The place in `record::DISP` of a sector's display class, or why it has none:
/// sea, industry, urban and derelict ground are the map's own, not a sector's.
fn sector_class(sector: &str, class: &str) -> Result<u8, String> {
    let own = ["sea", "industry", "urban", "derelict"];
    match crate::record::DISP.iter().position(|d| *d == class).filter(|_| !own.contains(&class)) {
        Some(k) => Ok(k as u8),
        None => Err(format!(
            "content: sector {sector:?} has class {class:?}, where a sector's is one of {}",
            crate::record::DISP.iter().filter(|d| !own.contains(d)).copied().collect::<Vec<_>>().join(", ")
        )),
    }
}

/// A threshold is either a number of units or "xN", N years of start-year output.
#[derive(Clone, Deserialize, Serialize)]
#[serde(untagged)]
pub(crate) enum Threshold {
    Num(f64),
    Text(String),
}

/// Methods and extra techs share this shape; techs leave the firm fields out.
#[derive(Clone, Default, Deserialize, Serialize)]
pub(crate) struct RawMethod {
    pub(crate) name: String,
    pub(crate) label: String,
    pub(crate) output: Option<String>,
    /// Each good it makes and its yield a run, its `output` among them
    /// (`Content::method_outputs`); empty is its `output` alone at a yield of 1.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub(crate) outputs: BTreeMap<String, f64>,
    #[serde(default)]
    pub(crate) inputs: BTreeMap<String, f64>,
    pub(crate) heat: Option<f64>,
    pub(crate) labor: Option<f64>,
    #[serde(default)]
    pub(crate) capital: BTreeMap<String, f64>,
    #[serde(rename = "K0")]
    pub(crate) k0: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) min_capacity: Option<f64>,
    #[serde(default)]
    pub(crate) known: bool,
    #[serde(rename = "A0")]
    pub(crate) a0: Option<f64>,
    #[serde(rename = "Q0")]
    pub(crate) q0: Option<f64>,
    pub(crate) b: Option<f64>,
    #[serde(default)]
    pub(crate) discover: BTreeMap<String, Threshold>,
    /// The label names many things and takes a plural verb ("Railways",
    /// "Masons and carpenters"); false, the default, for one thing or a mass.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) plural: bool,
    #[serde(default)]
    pub(crate) headline: String,
    #[serde(default)]
    pub(crate) story: String,
    // tree
    pub(crate) group: Option<String>,
    #[serde(default)]
    pub(crate) seed: bool,
    pub(crate) target: Option<i64>,
    pub(crate) found_after: Option<i64>,
    #[serde(default)]
    pub(crate) per_head: bool,
    /// Its parents, by name (`Content::tech_needs`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) needs: Vec<String>,
    // medicine (docs/rules/medicine.md)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) medicine: Option<[f64; 3]>,
    // works' ground (docs/rules/works.md, "The ground a works takes")
    pub(crate) ground: Option<f64>,
    pub(crate) ground_history: Option<f64>,
    pub(crate) site: Option<toml::Value>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) require_site: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) fixed_inputs: bool,
}

/// Parse content from TOML text: its stage 0 (`tree::content_of`). An entry
/// that says no stage is of stage 0, so a file with no stages is read whole.
pub fn content_from_str(text: &str) -> Result<Content, String> {
    crate::tree::content_of(text)
}

/// The flat tables from the file as written.
pub(crate) fn content_from_raw(raw: &RawContent) -> Result<Content, String> {
    // goods and methods in the file's order (docs/rules/goods.md)
    let goods: Vec<&RawGood> = raw.meta.goods.iter().collect();
    let gname: Vec<String> = goods.iter().map(|g| g.name.clone()).collect();
    let gi: HashMap<String, usize> = gname.iter().enumerate().map(|(i, n)| (n.clone(), i)).collect();
    let G = goods.len();
    let good = |name: &str| -> Result<usize, String> {
        gi.get(name).copied().ok_or_else(|| format!("content: unknown good {name:?}"))
    };

    let svc = &raw.services;
    let sname = svc.names.clone();
    let S = sname.len();
    let mut props = Mat::zeros(G, S);
    for (g, d) in &svc.props {
        for (s, v) in d {
            let si = sname.iter().position(|x| x == s).ok_or_else(|| format!("content: unknown service {s:?}"))?;
            props[(good(g)?, si)] = *v;
        }
    }

    // engel: the richer set must be a set of shares over the same needs, adding up to the same
    let shares_rich = match &svc.shares_rich {
        None => crate::engel::default_shares_rich(&sname, &svc.shares),
        Some(rich) => {
            let (want, got) = (svc.shares.iter().sum::<f64>(), rich.iter().sum::<f64>());
            if rich.len() != S || rich.iter().any(|&v| !(v >= 0.0)) {
                return Err(format!("content: shares_rich must be {S} shares, none negative (one for each need)"));
            }
            if (got - want).abs() > 1e-9 {
                return Err(format!("content: shares_rich adds up to {got}, but shares adds up to {want}"));
            }
            rich.clone()
        }
    };
    // engel's lean: the same, and the richer set where there is none
    let shares_lean = match &svc.shares_lean {
        None => shares_rich.clone(),
        Some(lean) => {
            let (want, got) = (svc.shares.iter().sum::<f64>(), lean.iter().sum::<f64>());
            if lean.len() != S || lean.iter().any(|&v| !(v >= 0.0)) {
                return Err(format!("content: shares_lean must be {S} shares, none negative (one for each need)"));
            }
            if (got - want).abs() > 1e-9 {
                return Err(format!("content: shares_lean adds up to {got}, but shares adds up to {want}"));
            }
            lean.clone()
        }
    };

    // wants (docs/rules/wants.md): each need's end, above its floor; and where
    // any need has one, some need with no end keeps a share in every set
    let mut ends = vec![f64::INFINITY; S];
    if let Some(e) = &svc.ends {
        for (name, &v) in e {
            let Some(s) = sname.iter().position(|n| n == name) else {
                return Err(format!("content: [services] ends names {name:?}, which is not a need"));
            };
            if !(v.is_finite() && v > svc.subsistence[s]) {
                return Err(format!("content: the end of {name} ({v}) must be above its floor ({})", svc.subsistence[s]));
            }
            ends[s] = v;
        }
    }
    if ends.iter().any(|e| e.is_finite()) {
        let lord = svc.lord_shares.clone().unwrap_or_else(|| svc.shares.clone());
        for (what, set) in [("shares", &svc.shares), ("shares_rich", &shares_rich), ("shares_lean", &shares_lean), ("lord_shares", &lord)] {
            // Room takes shelter out of the flow budget. It cannot be the
            // sole open need carrying a share when there are ends.
            if !(0..S).any(|s| (svc.room.is_none() || sname[s] != "shelter") && !ends[s].is_finite() && set.get(s).is_some_and(|&v| v > 0.0)) {
                return Err(format!("content: every need with a share in {what} has an end, so its money would have nowhere to go"));
            }
        }
    }
    let (room_life, room_builds) = match &svc.room {
        None => (0.0, Vec::new()),
        Some(r) => {
            if !(r.life.is_finite() && r.life > 0.0) {
                return Err(format!("content: [services.room] life must be above nought, not {}", r.life));
            }
            let mut b = Vec::new();
            for (g, &m2) in &r.builds {
                if !(m2.is_finite() && m2 > 0.0) {
                    return Err(format!("content: [services.room] builds {g} at {m2} m2 a unit; it must be above nought"));
                }
                b.push((good(g)?, m2));
            }
            if b.is_empty() {
                return Err("content: [services.room] names no good that builds room".to_string());
            }
            (r.life, b)
        }
    };

    let mut heat = vec![0.0; G];
    for (g, v) in &raw.heat {
        heat[good(g)?] = *v;
    }
    let fuel_goods: Vec<usize> = (0..G).filter(|&g| heat[g] > 0.0).collect();

    let sectors = &raw.sector;
    let methods: Vec<&RawMethod> = raw.method.iter().collect();
    let M = methods.len();
    let mut m_in = Mat::zeros(M, G);
    let mut m_cap = Mat::zeros(M, G);
    let mut method_out = Vec::with_capacity(M);
    let mut method_outputs = Vec::with_capacity(M);
    for (m, d) in methods.iter().enumerate() {
        for (g, v) in &d.inputs {
            m_in[(m, good(g)?)] = *v;
        }
        for (g, v) in &d.capital {
            m_cap[(m, good(g)?)] = *v;
        }
        let out = d.output.as_deref().ok_or_else(|| format!("content: method {:?} has no output", d.name))?;
        method_out.push(good(out)?);
        method_outputs.push(outputs_of(&format!("the method {:?}", d.name), out, &d.outputs, &good)?);
    }
    let need = |v: Option<f64>, what: &str, name: &str| v.ok_or_else(|| format!("content: method {name:?} has no {what}"));

    // Knowledge items: every firm method, then the extra techs.
    let tech_list: Vec<(&RawMethod, &str)> =
        methods.iter().map(|d| (*d, "method")).chain(raw.tech.iter().map(|d| (d, "tech"))).collect();
    let NT = tech_list.len();
    let mut t_disc = Mat::zeros(NT, G);
    for (t, (d, _)) in tech_list.iter().enumerate() {
        for (g, v) in &d.discover {
            let x = match v {
                Threshold::Num(x) => *x,
                Threshold::Text(s) if s.starts_with('x') => {
                    -s[1..].trim().parse::<f64>().map_err(|e| format!("content: threshold {s:?}: {e}"))?
                }
                Threshold::Text(s) => s.trim().parse::<f64>().map_err(|e| format!("content: threshold {s:?}: {e}"))?,
            };
            t_disc[(t, good(g)?)] = x;
        }
    }

    // each idea's parents, by name among the ideas (`tree::lay_all` has left out
    // an idea whose parent the content lacks)
    let mut tech_needs = Vec::with_capacity(NT);
    for (d, _) in &tech_list {
        let mut ps = Vec::with_capacity(d.needs.len());
        for n in &d.needs {
            match tech_list.iter().position(|(e, _)| &e.name == n) {
                Some(p) if tech_list[p].0.name != d.name => ps.push(p),
                _ => return Err(format!("content: the idea {:?} needs {n:?}, which is no other idea of the content", d.name)),
            }
        }
        tech_needs.push(ps);
    }

    let mut good_begins = Vec::with_capacity(G);
    for g in &goods {
        good_begins.push(match &g.begins {
            None => Begins::Start,
            Some(RawBegins::Idea(name)) => match tech_list.iter().position(|(d, _)| &d.name == name) {
                Some(t) => Begins::Idea(t),
                None => return Err(format!("content: the good {:?} begins with {name:?}, which is neither a method nor an invention", g.name)),
            },
        });
    }

    let mut shop_when_known = Vec::new();
    for (g, item) in goods.iter().enumerate().filter(|(_, item)| item.shop_when_known == Some(true)) {
        let Begins::Idea(t) = good_begins[g] else {
            return Err(format!("content: {:?} needs begins for shop_when_known", item.name));
        };
        shop_when_known.push((g, t));
    }
    // The household price divides by the sum of the weights. Leave at
    // least one choice for each need before the first discovery.
    for &(g, _) in &shop_when_known {
        for s in 0..S {
            if props[(g, s)] > 0.0 && !(0..G).any(|i| props[(i, s)] > 0.0
                && !shop_when_known.iter().any(|&(j, t)| i == j && !tech_list[t].0.known))
            {
                return Err(format!("content: shop_when_known leaves {:?} without a supplier at the opening", sname[s]));
            }
        }
    }

    let mut c = Content {
        start_year: raw.meta.start_year,
        end_year: raw.meta.end_year,
        G,
        good_begins,
        shop_when_known,
        good_name: gname.clone(),
        good_label: goods.iter().map(|g| g.label.clone()).collect(),
        good_color: goods.iter().map(|g| g.color.clone()).collect(),
        good_index: gi.clone(),
        weight: goods.iter().map(|g| g.weight).collect(),
        base_price: goods.iter().map(|g| g.price).collect(),
        unit_t: goods.iter().map(|g| g.unit_t).collect(),
        no_mass: goods.iter().map(|g| g.no_mass.clone().unwrap_or_default()).collect(),
        S,
        service_name: sname,
        service_label: svc.labels.clone(),
        subsistence: svc.subsistence.clone(),
        shares: svc.shares.clone(),
        lord_shares: svc.lord_shares.clone().unwrap_or_else(|| svc.shares.clone()),
        shares_rich,
        shares_lean,
        servers: (0..S).map(|s| (0..G).filter(|&g| props[(g, s)] > 0.0).map(|g| (g, props[(g, s)])).collect()).collect(),
        props,
        heat,
        fuel_goods,
        NS: sectors.len(),
        sector_name: sectors.iter().map(|s| s.name.clone()).collect(),
        sector_label: sectors.iter().map(|s| s.label.clone()).collect(),
        sector_good: Vec::new(),
        sector_outputs: Vec::new(),
        sector_alpha: sectors.iter().map(|s| s.alpha).collect(),
        sector_A: sectors.iter().map(|s| s.a).collect(),
        sector_field: sectors.iter().map(|s| s.field.clone()).collect(),
        sector_mine: sectors.iter().map(|s| s.mine).collect(),
        sector_digs: sectors.iter().map(|s| s.digs).collect(),
        sector_class: sectors.iter().map(|s| sector_class(&s.name, &s.class)).collect::<Result<_, _>>()?,
        sector_square: sectors.iter().map(|s| s.square.clone().unwrap_or_else(|| s.label.to_lowercase())).collect(),
        sector_district: sectors.iter().map(|s| s.district.clone().unwrap_or_else(|| "district".to_string())).collect(),
        sector_trade: sectors.iter().map(|s| s.trade.clone().unwrap_or_default()).collect(),
        M,
        method_name: methods.iter().map(|d| d.name.clone()).collect(),
        method_label: methods.iter().map(|d| d.label.clone()).collect(),
        method_out,
        method_outputs,
        m_in,
        m_heat: methods.iter().map(|d| d.heat.unwrap_or(0.0)).collect(),
        m_labor: Vec::with_capacity(M),
        m_cap,
        m_K0: Vec::with_capacity(M),
        m_A0: methods.iter().map(|d| d.a0.unwrap_or(1.0)).collect(),
        m_Q0: methods.iter().map(|d| d.q0.unwrap_or(1e12)).collect(),
        m_b: methods.iter().map(|d| d.b.unwrap_or(0.0)).collect(),
        NT,
        tech_name: tech_list.iter().map(|(d, _)| d.name.clone()).collect(),
        tech_label: tech_list.iter().map(|(d, _)| d.label.clone()).collect(),
        tech_kind: tech_list.iter().map(|(_, k)| k.to_string()).collect(),
        tech_known: tech_list.iter().map(|(d, _)| d.known).collect(),
        tech_plural: tech_list.iter().map(|(d, _)| d.plural).collect(),
        tech_disc: t_disc,
        tech_headline: tech_list.iter().map(|(d, _)| d.headline.clone()).collect(),
        tech_story: tech_list.iter().map(|(d, _)| d.story.clone()).collect(),
        // tree
        stage: raw.meta.stage.unwrap_or(0),
        decay: goods.iter().map(|g| g.decay).collect(),
        stock0: goods.iter().map(|g| g.stock0).collect(),
        traded: goods.iter().map(|g| g.traded.unwrap_or(true)).collect(),
        stock_months: goods.iter().map(|g| g.stock_months).collect(),
        opens_dear: goods.iter().map(|g| g.opens_dear.unwrap_or(false)).collect(),
        theta: svc.theta.clone().unwrap_or_default(),
        ends,
        room_life,
        room_builds,
        method_group: methods.iter().map(|d| d.group.clone().unwrap_or_default()).collect(),
        method_seed: methods.iter().map(|d| d.seed).collect(),
        tech_target: tech_list.iter().map(|(d, _)| d.target.unwrap_or(0)).collect(),
        tech_after: tech_list.iter().map(|(d, _)| d.found_after.unwrap_or(0)).collect(),
        tech_per_head: tech_list.iter().map(|(d, _)| d.per_head).collect(),
        causes: false,
        tech_needs,
        rungs: false,
        tech_medicine: tech_list.iter().map(|(d, _)| d.medicine.unwrap_or([0.0; 3])).collect(),
        m_ground: methods.iter().map(|d| d.ground.unwrap_or(0.0)).collect(),
        m_ground_history: methods.iter().map(|d| d.ground_history.unwrap_or(0.0)).collect(),
        m_water_kw: Vec::with_capacity(M),
        m_fixed_inputs: Vec::with_capacity(M),
        m_min_capacity: Vec::with_capacity(M),
        tasks: Default::default(),
        abroad: crate::abroad::table().clone(),
        improvements: Vec::new(),
        improvement_lines: raw.improvement.clone(),
        land_goods: Vec::new(),
        land_learns_on: raw.land_machines.learns_on.clone(),
        land_rungs: Vec::new(),
        land_machines: raw.land_machines.clone(),
        news_groups: raw.news.group.iter().map(|g| (g.name.clone(), g.kind.clone(), g.members.clone())).collect(),
        news_crossings: raw.news.crossing.iter().map(|c| (c.group.clone(), c.member.clone(), c.title.clone(), c.text.clone())).collect(),
        goods_sections: raw.goods_section.clone(),
        goods_groups: raw.goods_group.clone(),
    };
    for s in sectors {
        c.sector_good.push(good(&s.good)?);
        c.sector_outputs.push(outputs_of(&format!("the sector {:?}", s.name), &s.good, &s.outputs, &good)?);
    }
    for d in methods {
        c.m_labor.push(need(d.labor, "labor", &d.name)?);
        let k0 = need(d.k0, "K0", &d.name)?;
        c.m_K0.push(k0);
        let min = d.min_capacity.unwrap_or(0.0);
        // The month ignores capacity at or below 1e-9.
        if min != 0.0 && !(min.is_finite() && min > 1e-9) {
            return Err(format!("method {:?} requires min_capacity zero or a finite number above 1e-9", d.name));
        }
        c.m_min_capacity.push(min);
        let kw = if d.require_site {
            #[derive(Deserialize)]
            #[serde(deny_unknown_fields)]
            struct Site {
                field: String,
                kw: f64,
            }
            let err = || format!("method {:?} requires a power site with positive kW and K0", d.name);
            let site: Site = d.site.clone().ok_or_else(err)?.try_into().map_err(|_| err())?;
            if site.field != "power" || !(site.kw.is_finite() && site.kw > 0.0 && k0.is_finite() && k0 > 0.0) {
                return Err(err());
            }
            site.kw
        } else {
            0.0
        };
        c.m_water_kw.push(kw);
        c.m_fixed_inputs.push(d.fixed_inputs);
    }
    // machines (docs/rules/machines.md): the land's lines, and its ladder
    c.improvements = crate::machines::lines_of(&c, &raw.improvement)?;
    c.land_goods = crate::machines::machine_goods(&c.improvements);
    c.land_rungs = crate::ladder::resolve(&raw.land_machines.rungs, &c.tech_name, "[land_machines]")?;
    Ok(c)
}

/// Load content from a TOML file.
pub fn load_content(path: &Path) -> Result<Content, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    content_from_str(&text)
}

/// The content the game is played with: stage 0 of `data/content.toml`
/// (embedded at build time), with the machines' changes to it and the classes
/// of task and their machines (`data/tasks.toml`). The tree's stages of the
/// same file are laid over it when a run starts (`tree::content`).
pub fn default_content() -> Content {
    default_content_of(DEFAULT_CONTENT_TOML).expect("embedded data/content.toml is valid")
}

/// [`default_content`] made from another text in the form of `data/content.toml`:
/// its stage 0, with the machines' changes and the classes of task. A scratch
/// copy of the content with a good added among those of stage 0 needs it
/// (tests/new_good.rs); `tree::lay` of the same text then gives its game.
pub fn default_content_of(text: &str) -> Result<Content, String> {
    let mut c = content_from_str(text)?;
    machines_content(&mut c);
    // tasks (docs/rules/tasks.md): the classes of task and their machines
    crate::tasks::fill(&mut c);
    Ok(c)
}

/// MACHINES (docs/rules/machines.md): the content the machines mechanism changes,
/// all of it here. A converter that costs what its steel can carry, a steel rail
/// that is worth the iron rails it outlasts, and thresholds that let both be found
/// while there is a century left to use them.
fn machines_content(c: &mut Content) {
    let (Some(bessemer), Some(steel_rolling)) =
        (c.method_name.iter().position(|n| n == "bessemer"), c.method_name.iter().position(|n| n == "steel_rolling"))
    else {
        return; // another content file without them
    };
    let good = |c: &Content, name: &str| c.good_index.get(name).copied();
    // The port's converter needs 150 bricks and 2 machinery for each unit of monthly
    // capacity, about a thousand in money, five times what a rolling mill costs for
    // the same capacity: at the hurdle rate that is 12 a unit of steel in capital
    // alone, where crucible steel carries 2. Three tenths of it is still the dearest
    // plant on the island, and one its steel can pay for.
    for m in [bessemer, steel_rolling] {
        for g in 0..c.G {
            c.m_cap[(m, g)] *= MACHINES_PLANT_SCALE;
        }
    }
    // A steel rail outlasts iron ones several times over. There is one good,
    // "rails", counted in iron rails, so a ton of steel rail is entered as the
    // iron rails it stands in for: the mill uses that much less steel per rail.
    if let Some(steel) = good(c, "steel") {
        c.m_in[(steel_rolling, steel)] /= MACHINES_STEEL_RAIL_WORTH;
    }
    // Discovery thresholds, in cumulative output since 1750.
    for (m, name, x) in MACHINES_THRESHOLDS {
        let (Some(t), Some(g)) = (c.method_name.iter().position(|n| n == m), good(c, name)) else { continue };
        c.tech_disc[(t, g)] = x;
    }
}

/// The converter's and the steel rail mill's plant, as a share of the port's.
pub const MACHINES_PLANT_SCALE: f64 = 0.3;

/// Iron rails one steel rail of the same weight stands in for.
pub const MACHINES_STEEL_RAIL_WORTH: f64 = 3.0;

/// (method, good, cumulative output needed): the thresholds the game changes.
pub const MACHINES_THRESHOLDS: [(&str, &str, f64); 5] = [
    ("bessemer", "steel", 2_800_000.0),
    ("bessemer", "machinery", 90_000.0),
    ("steel_rolling", "steel", 3_300_000.0),
    ("steel_rolling", "rails", 350_000.0),
    ("steel_rolling", "machinery", 150_000.0),
];

pub fn tech_index(c: &Content, name: &str) -> usize {
    c.tech_name.iter().position(|n| n == name).unwrap_or_else(|| panic!("unknown tech {name:?}"))
}

pub fn method_index(c: &Content, name: &str) -> usize {
    c.method_name.iter().position(|n| n == name).unwrap_or_else(|| panic!("unknown method {name:?}"))
}
