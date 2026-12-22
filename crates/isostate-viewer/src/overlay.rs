//! Map views: the numbers behind the picture, laid over the ground so the
//! map can answer "why is that there". A view is a stack of layers
//! (`stack.rs`), each row holding a measure of one table (`measure.rs`): land
//! rent, each town's market area, how far every square is from its market,
//! what a good costs across the region, where a good is made, what a month's
//! work pays, the towns' ground, what the ground holds, what the ways carry,
//! and the workers on the land.
//!
//! The Colour row is one tint per square of the simulation's grid, in a few
//! muted inks, written to a texture the ground shader reads (terrain.wesl,
//! `overlay_wash`). The Borders row rules the market areas round in ink, and
//! the Flows row lays the traffic's ribbons (`traffic.rs`). The column says
//! what is shown, with round figures along each scale, and the inspector says
//! the value in the square that was clicked. Nothing is shown that the
//! simulation does not record. Where the clock stands in a month of a live
//! game, the price and wage maps show that month's figures (the last month
//! that is over), which the viewer has kept since the game was opened
//! (`live::Months`); everywhere else they show the year's average, and the
//! rest of the measures are the year's, as the map is.
//!
//! Where a measure colours by a number, its palest and darkest tints stand at
//! ends taken one of three ways, this year's, thirty years' gliding, or the
//! whole run's (`ranges.rs`), chosen on the legend for each measure. A year's
//! ends are reckoned once and kept (`EndsCache`), off the main thread when
//! many years want them at once.
//!
//! Five of the measures (residents, wages, rent, prices, output) have a Trend
//! switch on the legend: coloured by how their figure changed over the last
//! 5, 10 or 30 years, with the towns that rose and fell fastest named under
//! the legend. The reckoning is `trend.rs`, apart from the painting here.

// see the note at the top of ui.rs
#![allow(deprecated)]

#[path = "trend.rs"]
pub mod trend;
#[path = "measure.rs"]
pub mod measure;
#[path = "stack.rs"]
pub mod stack;

use std::collections::HashMap;

use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;
use bevy::tasks::Task;
use bevy::ui::FocusPolicy;

use crate::ui::chip_button;
use crate::live::Months;
use crate::ranges::{self, Ends, Range};
use crate::replay::{self, Replay};
use crate::ui::{self, text, INK, MUTED};
use crate::{terrain, Data, SeasonMats, Timeline, UiFont};
use trend::{Since, Span};
pub use measure::{Ctx, Spec, Takes, M};
pub use stack::{Base, Row, Stack, NROWS, READY};

/// How much of the ground's own colour the wash replaces.
const STRENGTH: f32 = 0.88;

/// A figure in its scale's measure (`ranges.rs`): its logarithm on a scale by ratio.
fn measured(v: f32, log: bool) -> f32 {
    if log { v.max(1e-9).ln() } else { v }
}

fn unmeasured(m: f32, log: bool) -> f32 {
    if log { m.exp() } else { m }
}

// ------------------------------------------------------------------ what the ground holds

/// One kind of thing the ground holds, as the deposits view steps through them.
pub struct Kind {
    pub word: &'static str,
    pub label: &'static str,
    /// the ground's field it reads (`replay::Holds::fields`), or "cover" for the standing timber
    pub(crate) field: &'static str,
    pub(crate) stops: [u32; 5],
}

/// Coal in soot, iron ore in haematite (a purple-red: until Lexi 26 it was rust,
/// and hard to tell from the clay beside it), clay in terracotta, stone in slate
/// grey, timber in pine (a blue-green, not the fields' green), the soil in umber
/// and the grazing in straw.
pub const KINDS: [Kind; 67] = [
    Kind { word: "coal", label: "Coal", field: "coal", stops: [0xf0eee9, 0xcfc9c0, 0x9d958c, 0x64605c, 0x2e2c2c] },
    Kind { word: "ore", label: "Iron ore", field: "ore", stops: [0xf3e6ea, 0xdcb2c0, 0xb5758d, 0x864462, 0x522540] },
    Kind { word: "clay", label: "Clay", field: "clay", stops: [0xf6ebe3, 0xecc7b0, 0xd99c7c, 0xb86f50, 0x834633] },
    Kind { word: "stone", label: "Stone", field: "rock", stops: [0xeeeeea, 0xd3d6d6, 0xaeb4b8, 0x828b93, 0x545d68] },
    Kind { word: "timber", label: "Standing timber", field: "cover", stops: [0xebf0ea, 0xc3d7cf, 0x8fb5aa, 0x5a8a80, 0x2f5c56] },
    Kind { word: "soil", label: "Soil", field: "fertility", stops: [0xf4ecd8, 0xe2cfa2, 0xc7a56a, 0x9b773f, 0x664a24] },
    Kind { word: "grazing", label: "Grazing", field: "pasture", stops: [0xf3f0dc, 0xe2ddae, 0xc7bf79, 0xa19a4f, 0x6d6a33] },
    // every other ground the mines dig (goods.md, piece 4), by data/deposits.toml's grounds in their
    // order, each from paper to the colour of its family on matter's maps (`crust::FAMILIES`) and down
    // to its shade; a region shows those it holds (`kind_held`)
    Kind { word: "copper", label: "Copper", field: "copper", stops: [0xf2f0ea, 0xf0c8a3, 0xeda05b, 0xeb7d1e, 0x763e0f] },
    Kind { word: "copper and zinc", label: "Copper and zinc", field: "copper and zinc", stops: [0xf2f0ea, 0xb9c2d4, 0x8195bd, 0x506eaa, 0x283755] },
    Kind { word: "copper and cobalt", label: "Copper and cobalt", field: "copper and cobalt", stops: [0xf2f0ea, 0xb2e2c2, 0x73d49a, 0x3cc878, 0x1e643c] },
    Kind { word: "titaniferous magnetite", label: "Titaniferous magnetite", field: "titaniferous magnetite", stops: [0xf2f0ea, 0xd8b2a3, 0xbe755d, 0xa84020, 0x542010] },
    Kind { word: "nickel", label: "Nickel", field: "nickel", stops: [0xf2f0ea, 0xb2e2c2, 0x73d49a, 0x3cc878, 0x1e643c] },
    Kind { word: "platinum", label: "Platinum", field: "platinum", stops: [0xf2f0ea, 0xb2e2c2, 0x73d49a, 0x3cc878, 0x1e643c] },
    Kind { word: "chromite", label: "Chromite", field: "chromite", stops: [0xf2f0ea, 0xb2e2c2, 0x73d49a, 0x3cc878, 0x1e643c] },
    Kind { word: "bauxite", label: "Bauxite", field: "bauxite", stops: [0xf2f0ea, 0xeeb8cd, 0xea80af, 0xe65096, 0x73284b] },
    Kind { word: "gold placer", label: "Gold placer", field: "gold placer", stops: [0xf2f0ea, 0xf3e6a6, 0xf4db62, 0xf5d228, 0x7a6914] },
    Kind { word: "tin placer", label: "Tin placer", field: "tin placer", stops: [0xf2f0ea, 0xd2bcde, 0xb287d2, 0x965ac8, 0x4b2d64] },
    Kind { word: "heavy mineral sands", label: "Heavy mineral sands", field: "heavy mineral sands", stops: [0xf2f0ea, 0xeaa6e5, 0xe35de0, 0xdc1edc, 0x6e0f6e] },
    Kind { word: "tin", label: "Tin", field: "tin", stops: [0xf2f0ea, 0xd2bcde, 0xb287d2, 0x965ac8, 0x4b2d64] },
    Kind { word: "tungsten", label: "Tungsten", field: "tungsten", stops: [0xf2f0ea, 0xd2bcde, 0xb287d2, 0x965ac8, 0x4b2d64] },
    Kind { word: "lead and zinc", label: "Lead and zinc", field: "lead and zinc", stops: [0xf2f0ea, 0xb9c2d4, 0x8195bd, 0x506eaa, 0x283755] },
    Kind { word: "zinc oxide", label: "Zinc oxide", field: "zinc oxide", stops: [0xf2f0ea, 0xb9c2d4, 0x8195bd, 0x506eaa, 0x283755] },
    Kind { word: "silver", label: "Silver", field: "silver", stops: [0xf2f0ea, 0xf3e6a6, 0xf4db62, 0xf5d228, 0x7a6914] },
    Kind { word: "gold", label: "Gold", field: "gold", stops: [0xf2f0ea, 0xf3e6a6, 0xf4db62, 0xf5d228, 0x7a6914] },
    Kind { word: "cobalt arsenide", label: "Cobalt arsenide", field: "cobalt arsenide", stops: [0xf2f0ea, 0xb2e2c2, 0x73d49a, 0x3cc878, 0x1e643c] },
    Kind { word: "mercury", label: "Mercury", field: "mercury", stops: [0xf2f0ea, 0xd2bcde, 0xb287d2, 0x965ac8, 0x4b2d64] },
    Kind { word: "antimony", label: "Antimony", field: "antimony", stops: [0xf2f0ea, 0xd2bcde, 0xb287d2, 0x965ac8, 0x4b2d64] },
    Kind { word: "molybdenum", label: "Molybdenum", field: "molybdenum", stops: [0xf2f0ea, 0xf0c8a3, 0xeda05b, 0xeb7d1e, 0x763e0f] },
    Kind { word: "pegmatite", label: "Pegmatite", field: "pegmatite", stops: [0xf2f0ea, 0xc7cdd5, 0x9daac1, 0x788caf, 0x3c4658] },
    Kind { word: "carbonatite", label: "Carbonatite", field: "carbonatite", stops: [0xf2f0ea, 0xeaa6e5, 0xe35de0, 0xdc1edc, 0x6e0f6e] },
    Kind { word: "rare-earth clay", label: "Rare-earth clay", field: "rare-earth clay", stops: [0xf2f0ea, 0xeaa6e5, 0xe35de0, 0xdc1edc, 0x6e0f6e] },
    Kind { word: "uranium", label: "Uranium", field: "uranium", stops: [0xf2f0ea, 0xeaa6e5, 0xe35de0, 0xdc1edc, 0x6e0f6e] },
    Kind { word: "phosphate", label: "Phosphate", field: "phosphate", stops: [0xf2f0ea, 0xd2e2b1, 0xb2d477, 0x96c846, 0x4b6423] },
    Kind { word: "salt and potash", label: "Salt and potash", field: "salt and potash", stops: [0xf2f0ea, 0xc7cdd5, 0x9daac1, 0x788caf, 0x3c4658] },
    Kind { word: "lithium brine", label: "Lithium brine", field: "lithium brine", stops: [0xf2f0ea, 0xc7cdd5, 0x9daac1, 0x788caf, 0x3c4658] },
    Kind { word: "nitrate", label: "Nitrate", field: "nitrate", stops: [0xf2f0ea, 0xd2e2b1, 0xb2d477, 0x96c846, 0x4b6423] },
    Kind { word: "borates", label: "Borates", field: "borates", stops: [0xf2f0ea, 0xc7cdd5, 0x9daac1, 0x788caf, 0x3c4658] },
    Kind { word: "peat", label: "Peat", field: "peat", stops: [0xf2f0ea, 0xa6a5a1, 0x5a5a58, 0x191919, 0x0c0c0c] },
    Kind { word: "oil shale", label: "Oil shale", field: "oil shale", stops: [0xf2f0ea, 0xa4c2b1, 0x579577, 0x146e46, 0x0a3723] },
    Kind { word: "oil", label: "Oil", field: "oil", stops: [0xf2f0ea, 0xa4c2b1, 0x579577, 0x146e46, 0x0a3723] },
    Kind { word: "gas", label: "Gas", field: "gas", stops: [0xf2f0ea, 0xa4c2b1, 0x579577, 0x146e46, 0x0a3723] },
    Kind { word: "limestone", label: "Limestone", field: "limestone", stops: [0xf2f0ea, 0xe0d8c6, 0xcebfa1, 0xbeaa82, 0x5f5541] },
    Kind { word: "dolomite", label: "Dolomite", field: "dolomite", stops: [0xf2f0ea, 0xe0d8c6, 0xcebfa1, 0xbeaa82, 0x5f5541] },
    Kind { word: "sand", label: "Sand", field: "sand", stops: [0xf2f0ea, 0xe0d8c6, 0xcebfa1, 0xbeaa82, 0x5f5541] },
    Kind { word: "fireclay", label: "Fireclay", field: "fireclay", stops: [0xf2f0ea, 0xe0d8c6, 0xcebfa1, 0xbeaa82, 0x5f5541] },
    Kind { word: "fluorspar", label: "Fluorspar", field: "fluorspar", stops: [0xf2f0ea, 0xe0d8c6, 0xcebfa1, 0xbeaa82, 0x5f5541] },
    Kind { word: "barite", label: "Barite", field: "barite", stops: [0xf2f0ea, 0xe0d8c6, 0xcebfa1, 0xbeaa82, 0x5f5541] },
    Kind { word: "magnesite", label: "Magnesite", field: "magnesite", stops: [0xf2f0ea, 0xe0d8c6, 0xcebfa1, 0xbeaa82, 0x5f5541] },
    Kind { word: "gypsum", label: "Gypsum", field: "gypsum", stops: [0xf2f0ea, 0xe0d8c6, 0xcebfa1, 0xbeaa82, 0x5f5541] },
    Kind { word: "sulfur", label: "Sulfur", field: "sulfur", stops: [0xf2f0ea, 0xd2e2b1, 0xb2d477, 0x96c846, 0x4b6423] },
    Kind { word: "graphite", label: "Graphite", field: "graphite", stops: [0xf2f0ea, 0xe0d8c6, 0xcebfa1, 0xbeaa82, 0x5f5541] },
    Kind { word: "cryolite", label: "Cryolite", field: "cryolite", stops: [0xf2f0ea, 0xeaa6e5, 0xe35de0, 0xdc1edc, 0x6e0f6e] },
    Kind { word: "celestine", label: "Celestine", field: "celestine", stops: [0xf2f0ea, 0xe0d8c6, 0xcebfa1, 0xbeaa82, 0x5f5541] },
    Kind { word: "beryllium", label: "Beryllium", field: "beryllium", stops: [0xf2f0ea, 0xeaa6e5, 0xe35de0, 0xdc1edc, 0x6e0f6e] },
    Kind { word: "scandium", label: "Scandium", field: "scandium", stops: [0xf2f0ea, 0xeaa6e5, 0xe35de0, 0xdc1edc, 0x6e0f6e] },
    // the crops (goods.md, piece 5): how well each square's year fits each crop of the table, times its
    // soil, slope and silt, each from paper to the colour of its field in flower or in ear; and the fish
    // the water by each square holds unfished (docs/rules/fish.md), in the sea's blue
    Kind { word: "wheat", label: "Wheat", field: "wheat", stops: [0xf2f0ea, 0xead7a8, 0xe1be63, 0xd9a521, 0x6c5210] },
    Kind { word: "barley", label: "Barley", field: "barley", stops: [0xf2f0ea, 0xe4dcba, 0xd7c888, 0xc9b458, 0x645a2c] },
    Kind { word: "oats", label: "Oats", field: "oats", stops: [0xf2f0ea, 0xdfdbc5, 0xcbc59f, 0xb8b07a, 0x5c583d] },
    Kind { word: "rye", label: "Rye", field: "rye", stops: [0xf2f0ea, 0xd6cebc, 0xb8ac8c, 0x9c8a5e, 0x4e452f] },
    Kind { word: "maize", label: "Maize", field: "maize", stops: [0xf2f0ea, 0xefdea1, 0xebca55, 0xe8b80c, 0x745c06] },
    Kind { word: "rice", label: "Rice", field: "rice", stops: [0xf2f0ea, 0xc7d8b5, 0x9ac07f, 0x6fa84a, 0x385425] },
    Kind { word: "sorghum", label: "Sorghum", field: "sorghum", stops: [0xf2f0ea, 0xdebdac, 0xc9896c, 0xb5562e, 0x5a2b17] },
    Kind { word: "pearl millet", label: "Pearl millet", field: "millet", stops: [0xf2f0ea, 0xdcceb5, 0xc6ac7f, 0xb08a4a, 0x584525] },
    Kind { word: "cotton", label: "Cotton", field: "cotton", stops: [0xf2f0ea, 0xd0d0da, 0xacafc8, 0x8a8fb8, 0x45485c] },
    Kind { word: "flax", label: "Flax", field: "flax", stops: [0xf2f0ea, 0xc0cbdf, 0x8da4d4, 0x5b7fc9, 0x2e4064] },
    Kind { word: "hemp", label: "Hemp", field: "hemp", stops: [0xf2f0ea, 0xbcceb1, 0x85ac75, 0x4f8a3c, 0x28451e] },
    Kind { word: "fish", label: "Fish", field: "fish", stops: [0xf2f0ea, 0xb2cbd4, 0x6fa4bc, 0x2f7fa6, 0x184053] },
];

/// Whether the record holds kind `i` of the ground: the first seven always (the land's own fields, and
/// coal and iron ore, none where the region has none), a ground of the mines where the region holds it.
pub fn kind_held(r: &Replay, i: usize) -> bool {
    i < 7 || KINDS.get(i).is_some_and(|k| r.holds.field(k.field).is_some())
}

fn find_kind(t: &str) -> Option<usize> {
    KINDS.iter().position(|k| k.word.eq_ignore_ascii_case(t) || k.label.eq_ignore_ascii_case(t) || k.field.eq_ignore_ascii_case(t))
}

// ------------------------------------------------------------------ naming a view

/// A map view as the command line, a `--view` or a script names it: a stack
/// ready made (`READY`; None for the plain map), the good or the kind of
/// ground it shows if one is named, the range if one is named, and the trend
/// if one is named (Some(None) for "+trendoff"). The range, the trend and the
/// scale are its first measure's (`Stack::main`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Choice {
    pub stack: Option<usize>,
    pub which: Option<usize>,
    pub range: Option<Range>,
    pub trend: Option<Option<Since>>,
    /// whether the change is in the measure's own unit ("+unit"), not per cent a year
    pub own: bool,
    /// "+even" (true) or "+ratio" (false): how the view's figures lie on its tints
    pub even: Option<bool>,
}

/// The parts after a view's name: "+year", "+30" or "+all" for its range,
/// "+trend5", "+trend10", "+trend30", "+since1820" or "+trendoff" for its
/// change, "+unit" for the change in the measure's own unit, and "+even" or
/// "+ratio" for its scale, in any order. None if one is none of them.
fn suffixes<'a>(parts: impl Iterator<Item = &'a str>, y0: i32) -> Option<(Option<Range>, Option<Option<Since>>, Option<bool>, bool)> {
    let (mut range, mut trend, mut even, mut own) = (None, None, None, false);
    for p in parts {
        if p == "unit" {
            own = true;
        } else if let Some(t) = trend::parse_word(p, y0) {
            trend = Some(t);
        } else if p == "even" || p == "ratio" {
            even = Some(p == "even");
        } else {
            range = Some(Range::parse(p)?);
        }
    }
    Some((range, trend, even, own))
}

/// For the command line: "rent", "areas", "reach", "price", "price:coal",
/// "made:grain", "wages", "growth", "residents", "deposits:coal", "traffic",
/// "workers", or "plain" for no view, each with "+year", "+30" or "+all" after it for its range
/// and "+trend10" (5, 10, 30 or off) for its trend, and "+even" or "+ratio"
/// for its scale where it can turn (`switches_scale`). The good is by name or
/// label, and stays as it was if none is given. None if the word is not an
/// overlay at all.
pub fn parse(word: &str, r: &Replay) -> Option<Choice> {
    let w = word.to_ascii_lowercase();
    let mut parts = w.split('+');
    let w = parts.next().unwrap_or("");
    let (range, trend, even, own) = suffixes(parts, r.y0)?;
    let (head, tail) = w.split_once(':').map_or((w, None), |(a, b)| (a, Some(b)));
    let stack = if head == "plain" { None } else { Some(stack::ready(head)?) };
    let takes = stack.and_then(|s| READY[s].stack.main()).map(|m| m.row().takes);
    let which = match takes {
        Some(Takes::Ground) => tail.and_then(find_kind),
        _ => tail.and_then(|t| find_good(&r.header.goods, t)),
    };
    Some(Choice { stack, which, range, trend, own, even })
}

/// The good a word names, by its name or its label, whatever its case.
fn find_good(goods: &[replay::Good], t: &str) -> Option<usize> {
    goods.iter().position(|g| g.name.eq_ignore_ascii_case(t) || g.label.eq_ignore_ascii_case(t))
}

/// What is wrong with a word given for an overlay on the command line, if
/// anything: a name that is no overlay, or a good the run does not have. Such
/// a word is otherwise passed over (the plain map, or the good as it was).
pub fn complaint(word: &str, r: &Replay) -> Option<String> {
    complaint_among(word, &r.header.goods)
}

/// `complaint`, for a run whose goods are these: a game's are known from the
/// rules it is played under before its island is made.
pub fn complaint_among(word: &str, goods: &[replay::Good]) -> Option<String> {
    if !is_word(word) {
        return Some(format!("\"{word}\" is not a map view: {}", VIEWS_WORDS));
    }
    let w = word.split('+').next().unwrap_or("");
    let (head, tail) = w.split_once(':')?;
    if head.eq_ignore_ascii_case("deposits") {
        if find_kind(tail).is_some() {
            return None;
        }
        let names: Vec<&str> = KINDS.iter().map(|k| k.word).collect();
        return Some(format!("\"{tail}\" is not a kind of ground: use one of {}", names.join(", ")));
    }
    if find_good(goods, tail).is_some() {
        return None;
    }
    let names: Vec<&str> = goods.iter().map(|g| g.name.as_str()).collect();
    Some(format!("\"{tail}\" is not a good of this run: use one of {}", names.join(", ")))
}

/// The words a map view takes, for the messages that refuse one.
pub const VIEWS_WORDS: &str = "use rent, areas, reach, price, price:GOOD, made, made:GOOD, wages, growth, residents, deposits, deposits:KIND, traffic, workers, market, market:GOOD, methods, density, made_km2:GOOD, made_head:GOOD or plain, each with +year, +30 or +all after it for its range if wanted, +trend5, +trend10, +trend30, +since1820 or +trendoff for its change and +unit for it in the measure's own unit, and +even or +ratio for the scale of rent, residents, made and traffic";

/// Whether a word of a `--view` names an overlay (before the run is loaded).
pub fn is_word(word: &str) -> bool {
    let w = word.to_ascii_lowercase();
    let mut parts = w.split('+');
    let w = parts.next().unwrap_or("");
    if suffixes(parts, i32::MIN).is_none() {
        return false;
    }
    let head = w.split(':').next().unwrap_or("");
    head == "plain" || stack::ready(head).is_some()
}

// ------------------------------------------------------------------ the resource

/// Each year's own ends of each view, reckoned once (`ranges::year_ends`), and
/// the reckoning of many years at once while it goes on off the main thread.
#[derive(Default)]
struct EndsCache {
    /// by view, the good or kind it shows, and its trend if it shows one: for
    /// each year, its ends once reckoned
    years: HashMap<EndsKey, Vec<Option<Option<Ends>>>>,
    /// the years being reckoned off the main thread, for one view
    task: Option<(EndsKey, Task<Vec<(usize, Option<Ends>)>>)>,
    /// raised when a reckoning off the main thread lands
    version: u64,
    /// how many years were reckoned on the main thread, and off it (for the notes)
    pub inline: u64,
    pub away: u64,
}

/// A view's ends are kept by the view, its good or kind of ground, its trend,
/// and whether they are measured by ratio.
type EndsKey = (M, usize, Option<Since>, bool);

/// At most this many years' ends are reckoned in the frame; more go off the main thread.
const INLINE_YEARS: usize = 3;

/// Year `k`'s own ends of a view, or of its trend over `span`; `log` for a
/// view's figures by ratio (a trend has its own scale, and reads no `log`).
pub fn ends_of(r: &Replay, k: usize, kind: M, which: usize, span: Option<Since>, log: bool) -> Option<Ends> {
    match span {
        Some(s) => trend::trend_ends(r, k, kind, which, s),
        None => year_ends_as(r, k, kind, which, log),
    }
}

/// The view on the map: its stack of layers, the good and the kind of ground
/// its measures take, and what each row was last painted with.
#[derive(Resource)]
pub struct MapOverlay {
    /// the stack shown (`Stack::PLAIN` for the plain map)
    pub stack: Stack,
    /// the good the measures that take one show: the trail's (`follow_trail`)
    pub good: usize,
    /// the kind of ground the deposits show (`KINDS`)
    pub deposit: usize,
    /// the ready stack the pill and M bring back
    last: usize,
    /// the range chosen on each measure's legend, while the viewer is open
    ranges: HashMap<M, Range>,
    /// the measures by ratio whose figures were laid evenly by the legend's chip
    /// (`switches_scale`), while the viewer is open
    even: std::collections::HashSet<M>,
    /// the change since a year: one setting for every measure that has one
    /// (`trend::trends`), shown by the Colour row
    pub trend: Option<Since>,
    /// the year set with Shift and a click on the timeline, as an index: the Since chip's
    pub since_year: Option<usize>,
    /// a span is playing (graph.rs `Play`): the base is paper, whatever the stack's
    pub paper: bool,
    /// what the rows were painted with
    painted: Option<Painted>,
    /// each row's legend, as painted
    legends: [Option<Legend>; NROWS],
    /// bumped when the column must be rebuilt
    version: u64,
    card: Option<u64>,
    ends: EndsCache,
    /// each row's scale as painted, where its measure goes by a number: the
    /// traffic's ribbons are laid on the Flows row's (`traffic.rs`)
    pub scales: [Option<Scale>; NROWS],
    /// GROUND-BRUSH: the brush's strokes of the year in progress, painted over
    /// the Deposits view at once (ground.rs) until the year's end brings them
    pub preview: Preview,
    /// what stands on the map at points of it (marks.rs): the Towns row's discs, the Labels
    /// row's figures and the Contours row's labels
    pub marks: Marks,
    /// the column lists the stacks (ready made and kept) in place of the rows of the one shown
    pub list: bool,
    /// the column shows the stack's rows, its base and the legend's choices, to be changed one
    /// by one (its Layers button); shut, it shows the view's key over the list of views
    pub layers: bool,
    /// the column's list shows the views folded under More views
    pub more: bool,
    /// the row the column's search puts its answer in
    pub target: Row,
    /// each row's measure while the row is turned off, to come back when it is turned on
    off_rows: [Option<M>; NROWS],
    /// the stacks the player kept, by name, with the good they showed
    pub kept: Vec<Kept>,
    /// whether the kept stacks have been read from the saves' folder
    kept_read: bool,
    /// the year (as an index) the Colour row is compared with across the swipe (swipe.rs), and
    /// where the swipe stands, a share of the window's width from its left
    pub compare: Option<usize>,
    pub swipe_at: f32,
    /// the sheet of years side by side is open (sheet.rs)
    pub sheet: bool,
    /// the camera is near enough to tell a town's works apart (`NEAR`)
    pub near: bool,
}

/// A stack the player kept under a name (`KEPT_FILE`).
#[derive(Clone, Debug, PartialEq)]
pub struct Kept {
    pub name: String,
    pub stack: Stack,
    /// the good, by its name, where a row takes one
    pub good: Option<String>,
}

/// Where the kept stacks are written, in the saves' folder: a line each.
pub const KEPT_FILE: &str = "map-stacks.txt";

impl Kept {
    /// Its line: name, base, the rows' measures from the bottom ("-" for none) and the good, split by tabs.
    pub fn line(&self) -> String {
        let base = match self.stack.base {
            Base::Diorama => "diorama",
            Base::Faded => "faded",
            Base::Paper => "paper",
        };
        let rows: Vec<&str> = Row::ALL.iter().map(|&row| self.stack.get(row).map_or("-", |m| m.word())).collect();
        format!("{}\t{base}\t{}\t{}", self.name.replace('\t', " "), rows.join(","), self.good.as_deref().unwrap_or("-"))
    }

    /// A line read back; None for one that is not a kept stack (a measure gone, a row it cannot lie in).
    pub fn parse(line: &str) -> Option<Kept> {
        let mut parts = line.split('\t');
        let (name, base, rows, good) = (parts.next()?, parts.next()?, parts.next()?, parts.next()?);
        let base = match base {
            "diorama" => Base::Diorama,
            "faded" => Base::Faded,
            "paper" => Base::Paper,
            _ => return None,
        };
        let mut stack = Stack::PLAIN.on(base);
        let words: Vec<&str> = rows.split(',').collect();
        // (a stack kept before the Works row names six rows)
        let order: &[Row] = match words.len() {
            NROWS => &Row::ALL,
            6 => &Row::BEFORE_WORKS,
            _ => return None,
        };
        if name.trim().is_empty() {
            return None;
        }
        for (w, &row) in words.iter().zip(order) {
            if *w != "-" {
                let m = M::all().find(|m| m.word() == *w).filter(|m| m.row().rows.contains(&row))?;
                stack.set(row, Some(m));
            }
        }
        Some(Kept { name: name.to_string(), stack, good: (good != "-").then(|| good.to_string()) })
    }
}

/// The stacks kept in the saves' folder.
pub fn read_kept() -> Vec<Kept> {
    std::fs::read_to_string(crate::saves::folder().join(KEPT_FILE)).map(|s| s.lines().filter_map(Kept::parse).collect()).unwrap_or_default()
}

fn write_kept(kept: &[Kept]) {
    let text: String = kept.iter().map(|k| k.line() + "\n").collect();
    let path = crate::saves::folder().join(KEPT_FILE);
    if let Err(e) = std::fs::write(&path, text) {
        eprintln!("the map's stacks could not be kept in {}: {e}", path.display());
    }
}

/// What the rows put at points of the map, drawn by marks.rs.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Marks {
    /// each town with a disc, and its radius in pixels
    pub discs: Vec<(usize, f32)>,
    /// the same of the year compared across the swipe, drawn left of its line (swipe.rs), on one
    /// scale with `discs`; empty while nothing is compared
    pub discs_then: Vec<(usize, f32)>,
    /// each town with a figure under its name
    pub figures: Vec<(usize, String)>,
    /// the contours' labels: where each stands, in the map's cells, and its words
    pub contours: Vec<((f32, f32), String)>,
    /// the Works row's symbols: the square, the half of its side in pixels, and its colour
    pub works: Vec<(usize, f32, [u8; 3])>,
    /// the Migration's rings: each town that gained or lost people in the year, the ring's width
    /// in pixels, and whether it gained (`arcs::rings`)
    pub rings: Vec<(usize, f32, bool)>,
    /// discs at squares in place of towns, where the camera is near enough to tell a town's works
    /// apart (`MapOverlay::near`): the square and the radius in pixels
    pub spots: Vec<(usize, f32)>,
    /// Where it goes's rings: each town that used the good, and the ring's radius in pixels, on
    /// one scale with the discs
    pub uses: Vec<(usize, f32)>,
}

/// The widest a town's disc is drawn, in pixels: the radius of the greatest figure on its scale.
pub const DISC_MAX: f32 = 24.0;
/// The least a disc or a ring is drawn, in pixels, however small its figure.
pub const DISC_LEAST: f32 = 3.0;
/// Nearer than this many squares the camera tells a town's works apart, and a good's discs stand
/// at its works and pits; farther than `FAR_AGAIN` they go back to the towns (between, they stay
/// as they were, so a camera resting at the line does not flicker). Picked by hand: at 40 squares
/// a square is some 30 pixels across in a window 1,000 high.
pub const NEAR: f32 = 40.0;
pub const FAR_AGAIN: f32 = 46.0;
/// Half the side of the greatest works' symbol, in pixels.
pub const WORKS_MAX: f32 = 9.0;

/// What the rows were painted with: the stack; each row's good or kind, range
/// and whether by ratio; the year index, the years filled, the month whose
/// prices or wages it shows in place of the year's, the trend, and the
/// version of the ends.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Painted {
    stack: Stack,
    base: Base,
    rows: [(usize, Option<Range>, bool); NROWS],
    k: usize,
    filled: usize,
    month: Option<usize>,
    span: Option<Since>,
    ends: u64,
    compare: Option<usize>,
    near: bool,
}

/// What the brush has painted since the last year came, until the next one
/// brings the island's own figures for it: the year (as an index) they are
/// laid over and every year after it, and for each square a kind (`KINDS`)
/// and what it holds.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Preview {
    pub from: usize,
    pub cells: Vec<(usize, usize, f32)>,
}

impl MapOverlay {
    /// The view shown, as `--overlay` takes it ("rent", "price:coal",
    /// "deposits:clay"), or None for the plain map (for a note: note.rs). A
    /// stack of the player's own is named by its first measure.
    pub fn word(&self, r: &Replay) -> Option<String> {
        let main = self.stack.main()?;
        let word = stack::ready_of(&self.stack).map_or(main.word(), |i| READY[i].word);
        Some(match main.row().takes {
            Takes::Good => format!("{word}:{}", r.header.goods.get(self.good).map_or("", |g| g.name.as_str())),
            Takes::Ground => format!("{word}:{}", KINDS.get(self.deposit).map_or("coal", |k| k.word)),
            Takes::Nothing => word.to_string(),
        })
    }

    /// An edit taken back (back.rs): the ends reckoned for the years from
    /// `filled` on are forgotten, a reckoning on its way (of the run that is
    /// gone) is let go, and the map is painted again.
    pub fn forget(&mut self, filled: usize) {
        for years in self.ends.years.values_mut() {
            years.truncate(filled);
        }
        self.ends.task = None;
        self.ends.version += 1;
        self.painted = None;
        self.version += 1;
        self.preview = Preview::default();
    }

    /// A ready stack (`READY`), or the plain map.
    pub fn new(ready: Option<usize>, good: usize) -> MapOverlay {
        MapOverlay {
            stack: ready.map_or(Stack::PLAIN, |i| READY[i].stack),
            good,
            deposit: 0,
            last: ready.unwrap_or(0),
            ranges: HashMap::new(),
            even: Default::default(),
            trend: None,
            since_year: None,
            paper: false,
            painted: None,
            legends: Default::default(),
            version: 0,
            card: None,
            ends: EndsCache::default(),
            scales: [None; NROWS],
            preview: Preview::default(),
            marks: Marks::default(),
            list: false,
            layers: false,
            more: false,
            target: Row::Colour,
            off_rows: [None; NROWS],
            kept: Vec::new(),
            kept_read: false,
            compare: None,
            swipe_at: 0.5,
            sheet: false,
            near: false,
        }
    }

    /// Compare the Colour row with year `k` across the swipe, or stop (`None`).
    pub fn set_compare(&mut self, k: Option<usize>) {
        if self.compare != k {
            self.compare = k;
            self.version += 1;
        }
    }

    /// Open or shut the sheet of years.
    pub fn set_sheet(&mut self, on: bool) {
        if self.sheet != on {
            self.sheet = on;
            self.version += 1;
        }
    }

    /// What the map shows, for a system to see whether it changed: the
    /// stack, the good and the kind of ground.
    pub fn seen(&self) -> (Stack, usize, usize) {
        (self.stack, self.good, self.deposit)
    }

    /// Whether anything is laid over the plain map.
    pub fn on(&self) -> bool {
        !self.stack.is_plain()
    }

    /// The base drawn: the stack's, or paper while a span plays.
    pub fn base(&self) -> Base {
        if self.paper { Base::Paper } else { self.stack.base }
    }

    /// The measure in the Colour row.
    pub fn colour(&self) -> Option<M> {
        self.stack.get(Row::Colour)
    }

    /// The ready stack shown, if the stack is one.
    pub fn ready(&self) -> Option<usize> {
        stack::ready_of(&self.stack)
    }

    /// The legend of the stack's first measure (`Stack::main`).
    pub fn legend(&self) -> Option<&Legend> {
        let main = self.stack.main()?;
        let row = self.stack.layers().find(|l| l.1 == main)?.0;
        self.legends[row as usize].as_ref()
    }

    /// The scale the Flows row was painted on: the traffic's ribbons are laid on it.
    pub fn flow_scale(&self) -> Option<Scale> {
        self.scales[Row::Flows as usize]
    }

    /// The town in place `i` among the movers the legend shows: 0 to 2 the
    /// rising, 3 to 5 the falling (for a script's `mover:`).
    pub fn mover(&self, i: usize) -> Option<usize> {
        let (up, down) = self.legends[Row::Colour as usize].as_ref()?.movers.as_ref()?;
        if i < trend::MOVERS { up.get(i) } else { down.get(i - trend::MOVERS) }.map(|m| m.town)
    }

    /// The change the Colour row shows, if one is set and its measure has one.
    pub fn trend_shown(&self) -> Option<Since> {
        self.trend.filter(|_| self.colour().is_some_and(trend::trends))
    }

    /// The year a change is counted since, as Shift and a click on the timeline sets it (an
    /// index), or let go (None): the Colour row shows its change since then, in the unit it
    /// showed a change in before; let go, a change since a held year goes off.
    pub fn set_since(&mut self, k: Option<usize>) {
        self.since_year = k;
        let own = self.trend.is_some_and(|t| t.own);
        match k {
            Some(k) => self.trend = Some(Since::year(k).in_own(own)),
            None if self.trend.is_some_and(|t| t.span().is_none()) => self.trend = None,
            None => {}
        }
        self.version += 1;
    }

    /// GROUND-BRUSH: the brush's preview put in place, and the map painted again.
    pub fn set_preview(&mut self, p: Preview) {
        if self.preview != p {
            self.preview = p;
            self.painted = None;
        }
    }

    /// The view a `Choice` names, with its good, kind of ground and range.
    pub fn choose(&mut self, c: &Choice) {
        self.set(c.stack);
        let main = self.stack.main();
        if let (Some(m), Some(w)) = (main, c.which) {
            match m.row().takes {
                Takes::Ground => self.deposit = w.min(KINDS.len() - 1),
                Takes::Good => self.good = w,
                Takes::Nothing => {}
            }
        }
        if let (Some(m), Some(range)) = (main, c.range) {
            self.ranges.insert(m, range);
        }
        if let Some(t) = c.trend {
            self.trend = t.map(|t| t.in_own(c.own));
        }
        if let (Some(m), Some(even)) = (main, c.even) {
            self.set_even(m, even);
        }
    }

    /// Whether a measure's figures lie on its tints by ratio now: as it
    /// comes, unless the legend's chip laid them evenly.
    pub fn log(&self, kind: M) -> bool {
        kind.spec().log && !self.even.contains(&kind)
    }

    /// Lay a measure's figures evenly, or by ratio again; nothing for one that cannot turn.
    pub fn set_even(&mut self, kind: M, even: bool) {
        if !kind.switches_scale() {
            return;
        }
        if even {
            self.even.insert(kind);
        } else {
            self.even.remove(&kind);
        }
    }

    /// A ready stack, or the plain map.
    pub fn set(&mut self, ready: Option<usize>) {
        self.stack = ready.map_or(Stack::PLAIN, |i| READY[i].stack);
        self.list = false;
        self.layers = false;
        self.target = Row::Colour;
        if let Some(i) = ready {
            self.last = i;
        }
    }

    /// One of a good's parts turned on or off (`GOOD_ASKS`), the others staying; from a view that
    /// is not the good's, the part alone. With none left on, the map is plain.
    pub fn toggle_part(&mut self, i: usize) {
        let mut parts = stack::good_parts(&self.stack).filter(|_| self.on()).unwrap_or([false; stack::GOOD_PARTS]);
        if let Some(p) = parts.get_mut(i) {
            *p = !*p;
        }
        self.stack = if parts.contains(&true) { stack::good_stack(parts) } else { Stack::PLAIN };
        self.list = false;
        self.layers = false;
        self.target = Row::Colour;
        if let Some(j) = self.ready() {
            self.last = j;
        }
    }

    /// The column lists the stacks, as its Stacks button does.
    pub fn list_stacks(&mut self) {
        if !self.list {
            self.list = true;
            self.version += 1;
        }
    }

    /// A row turned on, with the measure it last held or the first that lies in it; or off.
    pub fn toggle(&mut self, row: Row) {
        match self.stack.get(row) {
            Some(m) => {
                self.off_rows[row as usize] = Some(m);
                self.stack.set(row, None);
            }
            None => {
                let m = self.off_rows[row as usize].or_else(|| M::all().find(|m| m.row().rows.contains(&row)));
                self.stack.set(row, m);
            }
        }
    }

    /// A measure put on the map by itself, as the search's answer does: the
    /// ready stack whose first measure it is, or else a stack of the measure
    /// in its Colour row.
    pub fn show(&mut self, m: M) {
        match READY.iter().position(|r| r.word == m.word()) {
            Some(i) => self.set(Some(i)),
            None => {
                self.stack = Stack::PLAIN.with(m.row().rows[0], m);
                self.list = false;
            }
        }
    }

    /// A measure sent to the map from a panel's number (its map mark): into the Colour row, or the
    /// Contours row with Shift, where it may lie there, else into the first row it may lie in, with
    /// the good or kind of ground the number was of; the rest of the stack stays.
    pub fn send(&mut self, m: M, which: Option<usize>, contours: bool) {
        let rows = m.row().rows;
        let row = if contours && rows.contains(&Row::Contours) {
            Row::Contours
        } else if rows.contains(&Row::Colour) {
            Row::Colour
        } else {
            rows[0]
        };
        if !self.on() {
            self.stack = Stack::PLAIN;
        }
        self.stack.set(row, Some(m));
        if let Some(w) = which {
            match m.row().takes {
                Takes::Good => self.good = w,
                Takes::Ground => self.deposit = w.min(KINDS.len() - 1),
                Takes::Nothing => {}
            }
        }
        self.list = false;
        self.version += 1;
    }

    /// The range a measure's colours are spread over now.
    pub fn range(&self, kind: M) -> Range {
        let stack = self.ready().filter(|_| self.stack.get(Row::Colour) == Some(kind)).and_then(|i| READY[i].range).or_else(|| stack::good_parts(&self.stack).map(|_| Range::Year));
        self.ranges.get(&kind).copied().or(stack).unwrap_or(kind.row().range)
    }

    /// The good or the kind of ground a measure shows (nought for the others).
    pub fn which(&self, kind: M) -> usize {
        match kind.row().takes {
            Takes::Good => self.good,
            Takes::Ground => self.deposit,
            Takes::Nothing => 0,
        }
    }

    /// The ready stack after this one, round through the plain map; `back` goes the other way.
    fn step(&mut self, back: bool) {
        let all: Vec<Option<usize>> = std::iter::once(None).chain((0..READY.len()).map(Some)).collect();
        let i = all.iter().position(|&o| o == self.ready()).unwrap_or(0);
        let n = all.len();
        self.set(all[if back { (i + n - 1) % n } else { (i + 1) % n }]);
    }

    /// A measure of the stack goes by market towns, so the map should name them all.
    pub fn names_towns(&self) -> bool {
        self.stack.layers().any(|(_, m)| m.row().towns)
    }

    /// The month whose prices or wages the map shows in place of the year's, if it shows one.
    pub fn month(&self) -> Option<usize> {
        self.painted.and_then(|p| p.month)
    }

    /// What the stack says of a square, for the inspector: a line for each
    /// measure of its rows (the market areas only where no Colour is shown),
    /// of the month the map shows, if it shows one.
    pub fn said(&self, r: &Replay, months: &Months, k: usize, c: usize) -> Option<String> {
        let month = self.month().map(|t| Month::of(r, months, t));
        let colour = self.colour();
        let lines: Vec<String> = self
            .stack
            .layers()
            .filter(|&(row, _)| row != Row::Borders || colour.is_none())
            // (the names written with the measure painted under them say what the paint says: one
            // line, not the same twice, 21 December 2026)
            .filter(|&(row, kind)| row != Row::Labels || colour != Some(kind))
            .filter_map(|(row, kind)| {
                let now = said(r, k, c, kind, self.which(kind), month.as_ref().filter(|_| kind.row().monthly))?;
                if row != Row::Colour {
                    return Some(now);
                }
                // under a trend, what became of the square, or of its town, over the span
                match self.trend_shown().and_then(|s| trend::trend_map(r, k, kind, self.which(kind), s)) {
                    Some(m) if c < r.n => {
                        let y0 = r.y0 + m.from as i32;
                        let whose = if m.by_town { market(r, k, c).map_or(String::new(), |t| format!(", {}", town_name(r, t))) } else { String::new() };
                        let change = match m.cells[c] {
                            trend::Change::Rate(v) => format!("\nSince {y0}{whose}\t{}", change_words(kind, m.since.own, v)),
                            trend::Change::New => format!("\nSince {y0}{whose}\tnew"),
                            trend::Change::Gone => format!("\nSince {y0}{whose}\tgone"),
                            trend::Change::Nothing => String::new(),
                        };
                        Some(now + &change)
                    }
                    _ => Some(now),
                }
            })
            .collect();
        (!lines.is_empty()).then(|| lines.join("\n"))
    }

    /// For a script's `map` step: the first measure's range and its ends as
    /// painted, in words, with the least and the greatest of what year `k` shows.
    pub fn range_said(&self, r: &Replay, k: usize) -> String {
        match (self.stack.main(), self.legend()) {
            (Some(kind), Some(l)) if Some(kind) == self.colour() && self.trend_shown().is_some() && l.range.is_some() => {
                // the trend: its span, its ends in per cent a year, and the movers with their rates
                let since = self.trend_shown();
                let own = since.is_some_and(|s| s.own);
                let names = |m: &[trend::Mover]| m.iter().map(|m| format!("{} {}", m.name, change_words(kind, own, m.rate))).collect::<Vec<_>>().join(", ");
                let (up, down) = l.movers.as_ref().map_or((String::new(), String::new()), |(a, b)| (names(a), names(b)));
                let when = match since.map(|s| s.when) {
                    Some(trend::When::Back(s)) => format!("{} years", s.years()),
                    Some(trend::When::Year(y)) => format!("since {}", r.y0 + y as i32),
                    None => String::new(),
                };
                format!(
                    "trend: {when}{} range: {} ({}) ticks: {} keys: {} rising: [{up}] falling: [{down}]",
                    if own { ", in its own unit" } else { "" },
                    self.range(kind).word(),
                    l.ends,
                    l.ticks.iter().map(|t| t.1.as_str()).collect::<Vec<_>>().join(" "),
                    l.keys.iter().map(|k| k.1.as_str()).collect::<Vec<_>>().join(", ")
                )
            }
            (Some(kind), Some(l)) if kind.scaled() && l.range.is_some() => {
                let tick = kind.row().tick;
                let extremes = sample(r, k, kind, self.which(kind)).map(|v| v.iter().fold((f32::MAX, f32::MIN), |a, &x| (a.0.min(x), a.1.max(x))));
                let ext = extremes.map_or(String::new(), |(a, b)| format!(" the year's least and greatest: {} to {}", tick(a), tick(b)));
                let scale = match l.ratio {
                    Some(true) => " scale: by ratio",
                    Some(false) => " scale: even",
                    None => "",
                };
                format!("range: {} ({}){ext}{scale} ticks: {}", self.range(kind).word(), l.ends, l.ticks.iter().map(|t| t.1.as_str()).collect::<Vec<_>>().join(" "))
            }
            _ => "range: none".to_string(),
        }
    }
}

/// A month whose prices and wages a map shows in place of the year's averages.
pub struct Month<'a> {
    pub months: &'a Months,
    /// the month's place in the run (0 is the first January)
    pub t: usize,
    /// "March 1784"
    pub label: String,
}

impl Month<'_> {
    pub fn of<'a>(r: &Replay, months: &'a Months, t: usize) -> Month<'a> {
        Month { months, t, label: format!("{} {}", crate::clock::MONTHS[t % 12], r.y0 + (t / 12) as i32) }
    }
}

/// The month the price and wage maps show for a clock at `t`: the last month
/// that is over, if the viewer holds it or an earlier one of the same year.
/// None where the date shows no month, and where nothing is held (a recorded
/// run; a year a game played before it was opened).
pub fn month_shown(months: &Months, t: f32, dated: bool) -> Option<usize> {
    if !dated {
        return None;
    }
    months.at_or_before(crate::clock::series_month(t).checked_sub(1)?)
}

// ------------------------------------------------------------------ the tints

/// Five stops from low to high, in sRGB. Inks that sit on the paper: sepia for
/// rent, slate for distance, madder for prices, mulberry for wages, ochre for
/// what is made. None is the green of the fields, so a map view never reads as
/// the land itself.
const SEPIA: [u32; 5] = [0xf4ead0, 0xe6cf9c, 0xd2aa6a, 0xb07e45, 0x80552e];
const SLATE: [u32; 5] = [0xeeeee2, 0xc9d6d2, 0x9bb3ba, 0x6d8d9e, 0x45647a];
const MADDER: [u32; 5] = [0xf5eadc, 0xe8cfbb, 0xd2aa96, 0xb28171, 0x86574d];
const MULBERRY: [u32; 5] = [0xf2ebe6, 0xdccbd2, 0xbfa3b8, 0x9a7b9b, 0x6f557c];
const OCHRE: [u32; 5] = [0xf7efd2, 0xf0d98f, 0xe0b34f, 0xb98227, 0x7d5417];
/// (task A) Town ground by the year it joined, from the oldest (dark brick)
/// to the newest (straw), and its residents from few (pale) to many (indigo).
const BRICK: [u32; 5] = [0x5e2f2b, 0x9c4a3a, 0xcf7b4c, 0xe6ae5e, 0xf2d98a];
const INDIGO: [u32; 5] = [0xc9d4ee, 0xaebde0, 0x8497c9, 0x5a6dab, 0x333f7d];
/// The workers on the land: a dusk violet, between the wages' mulberry and the residents' indigo.
const DUSK: [u32; 5] = [0xf0eef2, 0xd4cfe0, 0xa9a1c4, 0x7b71a0, 0x4f4775];
/// (task A) The low end of the scale of when town ground joined: the middles
/// of the first towns are dated a century before the record opens.
const OLDEST_GROUND: f32 = 1650.0;
/// Market areas: six soft tints, so that no two neighbours share one. Straw,
/// sage, clay, slate, heather and lichen: washes, not flags.
const AREAS: [u32; 6] = [0xe8d3a6, 0xb9cdb0, 0xdcb5a2, 0xb3c3cf, 0xc8b8c6, 0xd3d29a];
/// Land that trades in no market, or that the year has no figure for.
const BLANK: u32 = 0xd9d3c4;

fn rgb(h: u32) -> [u8; 3] {
    [(h >> 16) as u8, (h >> 8) as u8, h as u8]
}

/// The tint at `t` from 0 (low) to 1 (high) along five stops.
fn ramp(stops: &[u32; 5], t: f32) -> [u8; 3] {
    let x = t.clamp(0.0, 1.0) * 4.0;
    let i = (x.floor() as usize).min(3);
    let f = x - i as f32;
    let (a, b) = (rgb(stops[i]), rgb(stops[i + 1]));
    [0, 1, 2].map(|j| (a[j] as f32 + (b[j] as f32 - a[j] as f32) * f).round() as u8)
}

// ------------------------------------------------------------------ the figures

/// A scale between two figures: where a value falls from 0 (at or below the
/// low end) to 1 (at or above the high end), evenly or by ratio.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Scale {
    pub lo: f32,
    pub hi: f32,
    pub log: bool,
}

impl Scale {
    pub fn at(&self, v: f32) -> f32 {
        if !(self.hi > self.lo) {
            return 0.5;
        }
        let t = if self.log { (v.max(1e-9) / self.lo).ln() / (self.hi / self.lo).ln() } else { (v - self.lo) / (self.hi - self.lo) };
        t.clamp(0.0, 1.0)
    }

    fn of(e: Ends, log: bool) -> Scale {
        Scale { lo: unmeasured(e.lo, log), hi: unmeasured(e.hi, log), log }
    }
}

/// `v` to two significant figures.
pub fn round_sig(v: f32) -> f32 {
    if v <= 0.0 || !v.is_finite() {
        return 0.0;
    }
    let mag = 10f32.powf(v.log10().floor() - 1.0);
    (v / mag).round() * mag
}

/// Money, small sums to the penny: prices and wages are near one.
pub fn coin(v: f32) -> String {
    if v >= 9999.5 {
        ui::money(v)
    } else if v >= 99.95 {
        format!("\u{00a3}{}", ui::thousands(v))
    } else if v >= 9.995 {
        format!("\u{00a3}{v:.1}")
    } else {
        format!("\u{00a3}{v:.2}")
    }
}

/// A sum that is only known roughly, to two figures and without pence it does
/// not have: £97 where `coin` would write £97.0.
fn about(v: f32) -> String {
    let v = round_sig(v);
    if (9.995..99.95).contains(&v) { format!("\u{00a3}{v:.0}") } else { coin(v) }
}

/// An amount of a good, in its own units: 0.4, 12, 3,400, 1.2m.
fn amount(v: f32) -> String {
    if v >= 999_500.0 {
        format!("{:.1}m", v / 1e6)
    } else if v >= 99.5 {
        ui::thousands(v)
    } else if v >= 9.95 {
        format!("{v:.0}")
    } else if v >= 0.995 {
        format!("{v:.1}").trim_end_matches(".0").to_string()
    } else {
        format!("{v:.2}")
    }
}

pub fn land(r: &Replay, c: usize) -> bool {
    r.terrain[c] > 0
}

/// The town whose market a square trades in.
pub fn market(r: &Replay, k: usize, c: usize) -> Option<usize> {
    (r.catch[k * r.n + c] as usize).checked_sub(1).filter(|&t| t < r.header.towns.len())
}

fn town_name(r: &Replay, t: usize) -> &str {
    r.header.towns.get(t).map_or("a town", |t| t.name.as_str())
}

/// Whether any of a good has been made by the month a map shows, or by the
/// end of the year it shows (`replay::made_by`).
fn made(r: &Replay, k: usize, good: usize, month: Option<&Month>) -> bool {
    r.header.goods.get(good).is_none_or(|g| replay::made_by(r, &g.name, month.map_or(k * 12 + 11, |m| m.t)))
}

/// The towns with a market area this year.
fn markets(r: &Replay, k: usize) -> Vec<usize> {
    let mut seen = vec![false; r.header.towns.len()];
    for c in 0..r.n {
        if land(r, c) {
            if let Some(t) = market(r, k, c) {
                seen[t] = true;
            }
        }
    }
    (0..seen.len()).filter(|&t| seen[t]).collect()
}

/// A tint for every market town so that no two towns whose areas touch share
/// one. Towns are taken in order and keep the tint of their number where they
/// can, so a town changes colour only when an older neighbour forces it to.
fn area_tints(r: &Replay, k: usize) -> Vec<usize> {
    let nt = r.header.towns.len();
    let mut touch = vec![false; nt * nt];
    for c in 0..r.n {
        let Some(a) = market(r, k, c).filter(|_| land(r, c)) else { continue };
        for d in [1, r.w] {
            let e = c + d;
            if e >= r.n || (d == 1 && e % r.w == 0) || !land(r, e) {
                continue;
            }
            if let Some(b) = market(r, k, e).filter(|&b| b != a) {
                touch[a * nt + b] = true;
                touch[b * nt + a] = true;
            }
        }
    }
    let mut tint = vec![0usize; nt];
    for t in 0..nt {
        let taken: Vec<usize> = (0..t).filter(|&u| touch[t * nt + u]).map(|u| tint[u]).collect();
        tint[t] = (0..AREAS.len()).map(|i| (t + i) % AREAS.len()).find(|i| !taken.contains(i)).unwrap_or(t % AREAS.len());
    }
    tint
}

/// Whether a square is a town's own ground in year `k`: kept town ground, or
/// a square the record calls town or works.
fn town_ground(r: &Replay, k: usize, c: usize) -> bool {
    r.joined(k, c).is_some() || r.use_.get(k * r.n + c).is_some_and(|&u| u == r.header.works_use() || u == r.header.urban_use())
}

/// The share of a square a display class takes, as the record keeps it: its
/// two largest classes and the first's share.
fn class_share(r: &Replay, k: usize, c: usize, class: u8) -> f32 {
    let i = k * r.n + c;
    let (a, b, s) = (r.mix_a[i], r.mix_b[i], r.mix_s[i] as f32 / 255.0);
    (if a == class { s } else { 0.0 }) + (if b == class { 1.0 - s } else { 0.0 })
}

// ------------------------------------------------------------------ where a good is made

/// What was made of one good in one year, square by square, as far as the run knows.
pub struct MadeMap {
    /// a figure for every square (nought where none was made, or none is known)
    pub cells: Vec<f32>,
    /// whether the figures are the land's, square by square (a crop, wool,
    /// timber, the pits), or each town's, laid over its own ground (a works' good)
    pub by_land: bool,
    /// whether the land's figures are each working's own, as the record keeps them
    pub from_workings: bool,
    /// what each town made, and what the island made
    pub towns: Vec<f32>,
    pub total: f32,
}

/// Where good `g` was made in year `k`. None where the run keeps no books.
///
/// A good of the works is drawn as each town's figure over the town's own
/// ground. A good of the land is drawn square by square: a pit's or a mine's
/// from the workings, each with what it raised; a crop's, wool's or timber's
/// by sharing each town's figure among the squares of its market by how much
/// of each its class takes and how rich its ground is for it (the record keeps
/// no figure of a farm square by square).
pub fn made_map(r: &Replay, k: usize, g: usize) -> Option<MadeMap> {
    let h = &r.holds;
    let ng = r.header.goods.len();
    if h.made.is_empty() || h.made_towns == 0 || k >= r.filled.min(r.ny) || g >= ng {
        return None;
    }
    let nt = h.made_towns.min(r.header.towns.len());
    let towns: Vec<f32> = (0..nt).map(|t| h.made(k, t, g, ng).unwrap_or(0.0).max(0.0)).collect();
    let total: f32 = towns.iter().sum();
    let mut cells = vec![0.0f32; r.n];
    let sectors: Vec<&replay::Sector> = h.sectors.iter().filter(|s| s.good == g).collect();
    let mut from_workings = false;
    if !sectors.is_empty() {
        let mut weight = vec![0.0f32; r.n];
        for sector in &sectors {
            let class = sector.class;
            let workings = r.workings.get(k).filter(|w| !w.is_empty() && sector.digs);
            if let Some(ws) = workings {
                // a pit's or a mine's figure is its own
                for w in ws.iter().filter(|w| w.class == class && w.out > 0.0) {
                    if let Some(c) = cells.get_mut(w.cell as usize) {
                        *c += w.out;
                    }
                }
                from_workings = true;
                continue;
            }
            // the woods (the card's field "forest"): the trees standing that year, where the record keeps them
            let timber = sector.field == "forest" && h.cover.len() == r.ny * r.n;
            let field = if timber { Some(&h.cover[k * r.n..(k + 1) * r.n]) } else { h.field(replay::record_field(&sector.field)) };
            for c in (0..r.n).filter(|&c| land(r, c)) {
                let rich = field.map_or(1.0, |f| f[c] as f32 / 255.0);
                // a wood's figure is its standing timber already; the record's class share would count it twice
                weight[c] += if timber { rich } else { class_share(r, k, c, class) * rich };
            }
        }
        if !from_workings {
            let mut sum = vec![0.0f32; nt];
            for c in 0..r.n {
                if let Some(t) = market(r, k, c).filter(|&t| t < nt) {
                    sum[t] += weight[c];
                }
            }
            for c in 0..r.n {
                if let Some(t) = market(r, k, c).filter(|&t| t < nt && sum[t] > 0.0) {
                    cells[c] = towns[t] * weight[c] / sum[t];
                }
            }
            // a town whose market shows none of the ground its figure came from keeps it at its middle
            for t in (0..nt).filter(|&t| sum[t] <= 0.0 && towns[t] > 0.0) {
                if let Some(c) = r.header.towns.get(t).map(|tw| tw.node).filter(|&c| c < r.n) {
                    cells[c] += towns[t];
                }
            }
        }
        return Some(MadeMap { cells, by_land: true, from_workings, towns, total });
    }
    for c in (0..r.n).filter(|&c| land(r, c)) {
        if let Some(t) = market(r, k, c).filter(|&t| t < nt) {
            if town_ground(r, k, c) || r.header.towns[t].node == c {
                cells[c] = towns[t];
            }
        }
    }
    for t in 0..nt {
        if let Some(c) = Some(r.header.towns[t].node).filter(|&c| c < r.n) {
            cells[c] = cells[c].max(towns[t]);
        }
    }
    Some(MadeMap { cells, by_land: false, from_workings: false, towns, total })
}

// ------------------------------------------------------------------ what the ground holds

/// What the ground holds of one kind in one year, square by square.
pub struct GroundMap {
    /// a figure for every square, on the fields' scale of 0 to 1
    pub cells: Vec<f32>,
    /// the squares whose deposit of this kind has been worked
    pub worked: Vec<bool>,
    /// the share of the island's first deposit of this kind that is left, where known
    pub share_left: Option<f32>,
    /// for timber: whether the figure is the timber standing (a game) or a guess from the woods' share
    pub standing: bool,
    /// GROUND-BRUSH: whether the hand has laid down or taken away any of it by this year
    pub by_hand: bool,
}

/// What the ground holds of kind `i` (`KINDS`) in year `k`. None where the
/// run keeps nothing of it.
pub fn ground_map(r: &Replay, k: usize, i: usize) -> Option<GroundMap> {
    ground_map_worn(r, k, i, true)
}

/// The same, with the deposits as the hands have worn them (`worn`), or as
/// the island was made with the hand's strokes laid over it, before any
/// working: the ground the core's brush reckons on (`edits::ground_plan`
/// reads the world's field, which wear does not touch).
fn ground_map_worn(r: &Replay, k: usize, i: usize, worn: bool) -> Option<GroundMap> {
    let kind = KINDS.get(i)?;
    let h = &r.holds;
    let mut cells = vec![0.0f32; r.n];
    let mut worked = vec![false; r.n];
    if kind.field == "cover" {
        let standing = h.cover.len() == r.ny * r.n && k < r.filled;
        let pot = h.field("forest_pot");
        if !standing && pot.is_none() {
            return None;
        }
        for c in (0..r.n).filter(|&c| land(r, c)) {
            cells[c] = if standing { h.cover[k * r.n + c] as f32 / 255.0 } else { pot.map_or(0.0, |p| p[c] as f32 / 255.0) * class_share(r, k, c, 3) };
        }
        return Some(GroundMap { cells, worked, share_left: None, standing, by_hand: false });
    }
    let field = h.field(kind.field)?;
    let deposit = replay::DEPOSIT_FIELDS.iter().position(|&f| f == kind.field);
    let left_known = deposit.is_some() && !h.left.is_empty();
    let mut left = vec![1.0f32; r.n];
    if let (Some(d), Some(year)) = (deposit.filter(|_| worn), h.left.get(k)) {
        for &(c, kd, b) in year {
            if kd as usize == d && (c as usize) < r.n {
                left[c as usize] = b as f32 / 255.0;
                worked[c as usize] = true;
            }
        }
    }
    // GROUND-BRUSH: a square whose deposit the hand changed holds what the year says, in place of the field
    let mut laid: Vec<Option<f32>> = Vec::new();
    if let (Some(d), Some(year)) = (deposit, h.now.get(k).filter(|y| !y.is_empty())) {
        laid = vec![None; r.n];
        for &(c, kd, b) in year {
            if kd as usize == d && (c as usize) < r.n {
                laid[c as usize] = Some(b as f32 / 255.0);
            }
        }
    }
    let (mut first, mut now) = (0.0f32, 0.0f32);
    for c in (0..r.n).filter(|&c| land(r, c)) {
        let f = field[c] as f32 / 255.0;
        cells[c] = laid.get(c).copied().flatten().unwrap_or(f) * left[c];
        first += f;
        now += cells[c];
    }
    let share_left = (left_known && first > 0.0).then(|| now / first);
    let by_hand = laid.iter().any(|v| v.is_some());
    Some(GroundMap { cells, worked, share_left, standing: false, by_hand })
}

/// GROUND-BRUSH: what a stroke of the brush would leave on the squares it
/// changes, by the core's own reckoning (`edits::stroke`), on the ground of
/// kind `i` as the viewer holds it in year `k` with the strokes already
/// previewed laid over it: the squares and their new figures, and how rich it
/// lays. `rich` is the richness a stroke under way lays at (None: reckoned
/// from the ground as it stands, as the core reckons it). None where the run
/// keeps nothing of the kind. The viewer's figures are worn and rounded to
/// the fields' 256 steps, so this is a preview: the year's end brings the
/// island's own.
#[allow(clippy::too_many_arguments)]
pub fn preview_stroke(r: &Replay, k: usize, i: usize, preview: &Preview, lay: bool, size: u8, squares: &[usize], rich: Option<f64>) -> Option<(Vec<(usize, f32)>, f64)> {
    // the ground as the core's brush reckons on it: as made, with the hand's strokes, unworn (until
    // 21 December 2026 the worn ground, whose richest squares the pits had dug down, so the preview
    // laid poorer than the year did once carting in hands set more pits going)
    let g = ground_map_worn(r, k, i, false)?;
    let mut old: Vec<f64> = g.cells.iter().map(|&v| v as f64).collect();
    if k >= preview.from {
        for &(_, c, v) in preview.cells.iter().filter(|x| x.0 == i && x.1 < r.n) {
            old[c] = v as f64;
        }
    }
    let lands: Vec<bool> = (0..r.n).map(|c| land(r, c)).collect();
    let (changed, rich) = if KINDS[i].field == "cover" {
        let pot = r.holds.field("forest_pot")?;
        // where woods may stand: the wood's and the heath's share, as the core asks of the wood's and the wild's
        let top = |c: usize| if lands[c] && class_share(r, k, c, 3) + class_share(r, k, c, 4) > 0.02 { pot[c] as f64 / 255.0 } else { 0.0 };
        (isostate_core::edits::stroke(&old, r.w, lay, size, squares, top), 0.0)
    } else {
        let rich = rich.unwrap_or_else(|| isostate_core::edits::richness(&old, &lands));
        (isostate_core::edits::stroke(&old, r.w, lay, size, squares, |c| if lands[c] { rich } else { 0.0 }), rich)
    };
    Some((changed.into_iter().map(|(c, v)| (c, v as f32)).collect(), rich))
}

/// GROUND-BRUSH: the brush's preview painted over the Deposits view's tints,
/// on the view's own scale: a deposit's square as one not worked, a square
/// of timber keeping its market.
fn paint_preview(cells: &mut [u8], p: &Preview, k: usize, which: usize, sc: &Scale) {
    if k < p.from || p.cells.is_empty() {
        return;
    }
    let i = which.min(KINDS.len() - 1);
    let deposit = replay::DEPOSIT_FIELDS.contains(&KINDS[i].field);
    for &(_, c, v) in p.cells.iter().filter(|x| x.0 == i) {
        let Some(px) = cells.get_mut(c * 4..c * 4 + 4) else { continue };
        let col = if v > 0.0 { ramp(&KINDS[i].stops, sc.at(v)) } else { rgb(BLANK) };
        px[..3].copy_from_slice(&col);
        if deposit {
            px[3] = 1;
        }
    }
}

// ------------------------------------------------------------------ one year's figures

/// The figures of year `k` a measure's ends are taken over (in the figures'
/// own units): the towns' for those by area and a works' good, the squares'
/// or the ways' for the rest. None where the year shows nothing.
fn sample(r: &Replay, k: usize, kind: M, which: usize) -> Option<Vec<f32>> {
    (kind.row().sample)(r, k, which)
}

/// On a scale by ratio, figures under the year's greatest over this set no end.
const TRACE: f32 = 1e4;

/// Year `k`'s own ends for a view, in its scale's measure, as the view comes.
#[cfg(test)]
pub fn year_ends(r: &Replay, k: usize, kind: M, which: usize) -> Option<Ends> {
    year_ends_as(r, k, kind, which, kind.spec().log)
}

/// The same, by ratio (`log`) or evenly.
pub fn year_ends_as(r: &Replay, k: usize, kind: M, which: usize, log: bool) -> Option<Ends> {
    let spec = Spec { log, ..kind.spec() };
    let mut vals: Vec<f32> = sample(r, k, kind, which)?.into_iter().map(|v| measured(v, spec.log)).collect();
    if spec.log {
        // on a scale by ratio a trace (a town that made a ten-thousandth of what the most
        // did) would stretch the scale over powers of ten nobody can see: it is drawn in
        // the palest tint and sets no end
        let top = vals.iter().copied().fold(f32::MIN, f32::max);
        vals.retain(|&m| m >= top - TRACE.ln());
    }
    // (the views of towns whose scale begins at the lowest of them: `M::from_lowest`)
    let least = vals.iter().copied().filter(|v| v.is_finite()).reduce(f32::min).filter(|_| kind.from_lowest() && !spec.log);
    ranges::year_ends(vals, least.or(spec.pinned.map(|p| measured(p, spec.log))))
}

/// The ends a view is painted with: the range chosen, and the ends it gives,
/// if any year has figures.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Scaling {
    pub range: Range,
    pub ends: Option<Ends>,
    /// whether the ends are measured by ratio (their logarithms) or evenly
    pub log: bool,
}

impl Scaling {
    /// The ends of a range reckoned from scratch, every year that wants them,
    /// for the tests: the viewer keeps the years (`scaling_for`).
    #[cfg(test)]
    pub fn reckon(r: &Replay, k: usize, kind: M, which: usize, range: Range) -> Scaling {
        Scaling::reckon_trend(r, k, kind, which, range, None)
    }

    /// The same, of a view's trend over `span` where one is given.
    #[cfg(test)]
    pub fn reckon_trend(r: &Replay, k: usize, kind: M, which: usize, range: Range, span: Option<Since>) -> Scaling {
        let upto = match range {
            Range::Year => k + 1,
            Range::Thirty => k + 1,
            Range::Whole => r.filled.min(r.ny),
        };
        let log = Scaling::log_of(kind, span, kind.spec().log);
        let years: Vec<Option<Ends>> = (0..upto).map(|j| if range == Range::Year && j != k { None } else { ends_of(r, j, kind, which, span, log) }).collect();
        Scaling { range, ends: ranges::ends(range, &years, k), log }
    }

    /// The same, laid evenly where `even` (for the tests of the legend's chip).
    #[cfg(test)]
    pub fn reckon_even(r: &Replay, k: usize, kind: M, which: usize, range: Range, even: bool) -> Scaling {
        let log = kind.spec().log && !even;
        let years: Vec<Option<Ends>> = (0..k + 1).map(|j| if range == Range::Year && j != k { None } else { year_ends_as(r, j, kind, which, log) }).collect();
        Scaling { range, ends: ranges::ends(range, &years, k), log }
    }

    /// Whether a view's ends are measured by ratio: never under a trend, whose
    /// figures are rates of change on a scale of their own.
    fn log_of(kind: M, span: Option<Since>, log: bool) -> bool {
        span.is_none() && kind.spec().log && log
    }
}

// ------------------------------------------------------------------ one year's overlay

/// What the legend card says.
#[derive(Clone, Debug, PartialEq)]
pub struct Legend {
    pub title: String,
    pub note: String,
    /// the tints from low to high; empty where there is no scale
    pub ramp: Vec<[u8; 3]>,
    /// round figures along the scale: where each stands from 0 to 1, and its words
    pub ticks: Vec<(f32, String)>,
    /// what the two ends of the bar stand for: "and below" and "and above",
    /// or the view's own word where its nature sets an end ("at the market")
    pub low: String,
    pub high: String,
    /// the two ends in figures, for a script's `map` line
    pub ends: String,
    /// the range the colours are spread over, where the view has one to choose
    pub range: Option<Range>,
    /// tints that stand for a word and not a figure, named beside a swatch
    /// under the bar: under a trend, "new since 1890" and "gone since 1890"
    pub keys: Vec<([u8; 3], String)>,
    /// under a trend, the towns rising fastest and falling fastest
    pub movers: Option<(Vec<trend::Mover>, Vec<trend::Mover>)>,
    /// where the view's figures can lie by ratio or evenly (`switches_scale`):
    /// Some(true) by ratio, Some(false) evenly
    pub ratio: Option<bool>,
    /// the Deposits view's "Missing": each ground the region lacks that stops
    /// a good, and the goods it stops (`Holds::missing`)
    pub missing: Vec<(String, Vec<String>)>,
    /// the marks a row puts on the map at three sizes, as large as they are drawn, each with the
    /// figure it stands for: the discs' and rings' radius, the lines' width, in pixels
    pub shapes: Vec<(Shape, f32, String)>,
    /// the Migration view's reason: what draws people, and for each of the largest arcs its two
    /// towns with that figure at each
    pub ways: (String, Vec<(String, String)>),
}

/// A mark of the map as its legend shows it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    /// a white disc with an ink edge, as large in area as its figure (a town's or a works' output)
    Disc,
    /// a ring, as large in area as its figure (what a town used)
    Ring,
    /// a line, as wide as its figure (what went from one town to another)
    Line,
    /// a line of people who moved, in the migration's ink
    Moves,
}

/// A legend of the Deposits view, with the grounds the region lacks below it.
pub fn with_missing(mut l: Legend, r: &Replay) -> Legend {
    l.missing = r.holds.missing.clone();
    l
}

pub struct Wash {
    /// a tint for every cell and, in alpha, its region (0: leave the ground alone)
    pub cells: Vec<u8>,
    /// for a view of town ground, how each cell's tint lies and the country's
    /// tint under a built one (`lie_built`); empty where every tint lies over
    /// all of its square's land
    pub under: Vec<u8>,
    pub legend: Legend,
    /// how far the tints blend across a square's edge
    pub soft: f32,
    /// ink lines where regions meet
    pub lines: bool,
}

/// How a cell's tint lies on the ground, in the lower half of the overlay's
/// texture (`terrain.wesl`, `overlay_lie`). Until 26 November 2026 every view
/// painted one tint a square of 2 km, so a view of town ground drew each town
/// as a staircase of squares with lone squares standing off it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lie {
    /// over all of its square's land, as every view's did before
    Land = 0,
    /// over its built ground only (town, works and derelict ground), by that
    /// ground's own outline, faded at its edge; the rest of its land takes
    /// the country's tint round it
    Built = 1,
    /// as a soft patch over any ground of its warped square: ground gone
    /// under a trend, which no longer has built ground to lie on
    Patch = 2,
}

/// What the land of a built cell that is not built takes: paper, or the
/// tints of the country round it.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Under {
    Blank,
    Round,
}

/// The lower half of the texture for a view of town ground: for each cell,
/// how its tint lies, and under a built one the country's tint (the mean of
/// its land neighbours' within two squares that lie over their land, or its
/// own where it has none).
fn lie_built(r: &Replay, cells: &[u8], lie: impl Fn(usize) -> Lie, under: Under) -> Vec<u8> {
    let lies: Vec<Lie> = (0..r.n).map(|c| if cells[c * 4 + 3] == 0 { Lie::Land } else { lie(c) }).collect();
    let mut out = vec![0u8; r.n * 4];
    let blank = rgb(BLANK);
    for c in (0..r.n).filter(|&c| lies[c] != Lie::Land) {
        let own = [cells[c * 4], cells[c * 4 + 1], cells[c * 4 + 2]];
        let col = match under {
            Under::Blank => blank,
            Under::Round => {
                let (x, y) = ((c % r.w) as isize, (c / r.w) as isize);
                let mut found = None;
                for reach in 1..=2isize {
                    let (mut sum, mut n) = ([0u32; 3], 0u32);
                    for dy in -reach..=reach {
                        for dx in -reach..=reach {
                            let (xx, yy) = (x + dx, y + dy);
                            if xx < 0 || yy < 0 || xx as usize >= r.w || yy as usize >= r.h {
                                continue;
                            }
                            let m = yy as usize * r.w + xx as usize;
                            if lies[m] == Lie::Land && cells[m * 4 + 3] != 0 {
                                for i in 0..3 {
                                    sum[i] += cells[m * 4 + i] as u32;
                                }
                                n += 1;
                            }
                        }
                    }
                    if n > 0 {
                        found = Some(sum.map(|v| (v / n) as u8));
                        break;
                    }
                }
                found.unwrap_or(own)
            }
        };
        out[c * 4..c * 4 + 4].copy_from_slice(&[lies[c] as u8, col[0], col[1], col[2]]);
    }
    out
}

fn ramp_bar(stops: &[u32; 5]) -> Vec<[u8; 3]> {
    (0..24).map(|i| ramp(stops, i as f32 / 23.0)).collect()
}

/// The legend's figures for a scale: its round figures, where each stands,
/// and the two ends in words.
fn scale_words(kind: M, sc: &Scale) -> (Vec<(f32, String)>, String) {
    let values = ranges::ticks(sc.lo, sc.hi, sc.log);
    // money is written alike along one scale: £2 among £1.80 and £2.20 is £2.00
    let whole = values.iter().all(|v| v.fract().abs() < 1e-3);
    let tick = kind.row().tick;
    let words = |v: f32| if kind.row().money && !whole { coin(v) } else { tick(v) };
    let ticks = values.iter().map(|&v| (sc.at(v), words(v))).collect();
    (ticks, format!("{} to {}", tick(sc.lo), tick(sc.hi)))
}

/// A measure's colours for year index `k`: tints, and the legend that
/// explains them. With `month`, prices and wages are that month's and not the
/// year's. `which` is the good or the kind of ground, and `scaling` the range
/// and its ends, for the measures that colour by a number.
pub fn wash(r: &Replay, k: usize, kind: M, which: usize, month: Option<&Month>, scaling: Scaling) -> Wash {
    (kind.row().paint)(&Ctx { r, k, m: kind, which, month, scaling })
}

/// The land as plain paper, under a stack whose base is paper and whose Colour row holds nothing.
pub fn paper(r: &Replay, k: usize) -> Vec<u8> {
    let mut cells = vec![0u8; r.n * 4];
    for c in (0..r.n).filter(|&c| land(r, c)) {
        let reg = market(r, k, c).map_or(255, |t| (t + 1).min(254) as u8);
        let col = rgb(TRAFFIC_PAPER);
        cells[c * 4..c * 4 + 4].copy_from_slice(&[col[0], col[1], col[2], reg]);
    }
    cells
}

/// The paper the Traffic view lays its ribbons on, and its scale's ink (the ribbons' own by cart).
const TRAFFIC_PAPER: u32 = 0xe9e1d0;
const TRAFFIC_INK: [u32; 5] = [0xe6dccb, 0xd1b496, 0xb58763, 0x9e6640, 0x8a4f2a];

// ------------------------------------------------------------------ the trend, painted

/// A trend's tints: pale where nothing moves, Prussian blue as it rises and
/// brick red as it falls, the two sides alike in how fast they darken. Ground
/// new in the span is saffron and ground gone is charcoal, neither on the scale.
const CALM: u32 = 0xf1ede3;
const RISE: [u32; 5] = [CALM, 0xc8d9df, 0x92b5c6, 0x5a87a6, 0x2f5a80];
const FALL: [u32; 5] = [CALM, 0xeacdbb, 0xd89c80, 0xb8664c, 0x84392c];
pub const NEW: u32 = 0xe2b43c;
pub const GONE: u32 = 0x4f4a47;

/// The tint at `t` from 0 (falling fastest) through 0.5 (still) to 1 (rising fastest).
fn diverge(t: f32) -> [u8; 3] {
    if t >= 0.5 { ramp(&RISE, (t - 0.5) * 2.0) } else { ramp(&FALL, (0.5 - t) * 2.0) }
}

/// A change in words: in per cent a year ("+7.2% a year"), or in the measure's own unit
/// ("+£0.40", "-12 km").
pub fn change_words(kind: M, own: bool, v: f32) -> String {
    if !own {
        return format!("{} a year", trend::rate_words(v));
    }
    let size = if kind.row().money { measure::money_tick(v.abs()) } else { (kind.row().tick)(v.abs()) };
    if v > 0.0 {
        format!("+{size}")
    } else if v < 0.0 {
        format!("-{size}")
    } else {
        size
    }
}

/// A square's tint under a trend on scale `sc`, BLANK where nothing was there at either end.
pub fn change_tint(c: trend::Change, sc: &Scale) -> [u8; 3] {
    match c {
        trend::Change::Nothing => rgb(BLANK),
        trend::Change::New => rgb(NEW),
        trend::Change::Gone => rgb(GONE),
        trend::Change::Rate(v) => diverge(sc.at(v)),
    }
}

/// A view coloured by its change to year `k` since a year, from the
/// reckoning in `trend.rs`, with the movers for the card. `scaling` holds the
/// ends, in per cent a year or in the measure's own unit, even about nought
/// (`trend::trend_ends`), taken under the view's range as its plain colours are.
pub fn trend_wash(r: &Replay, k: usize, kind: M, which: usize, since: impl Into<Since>, scaling: Scaling) -> Wash {
    let since = since.into();
    let year = r.y0 + k as i32;
    let mut cells = vec![0u8; r.n * 4];
    let region = |c: usize| market(r, k, c).map_or(255, |t| (t + 1).min(254) as u8);
    let label = r.header.goods.get(which).map_or("goods".to_string(), |g| g.label.to_lowercase());
    let none = measure::no_scale;
    if !trend::trends(kind) {
        let blank = wash(r, k, kind, which, None, Scaling { range: scaling.range, ends: None, log: scaling.log });
        return Wash { under: Vec::new(), legend: none(kind.row().term.to_string(), blank.legend.note), ..blank };
    }
    let blank = |cells: &mut Vec<u8>| {
        for c in (0..r.n).filter(|&c| land(r, c)) {
            let b = rgb(BLANK);
            cells[c * 4..c * 4 + 4].copy_from_slice(&[b[0], b[1], b[2], region(c)]);
        }
    };
    let Some(from) = since.first(k) else {
        let tw = trend::how(kind, &label, year, year, false);
        let (soft, lines) = (tw.soft, false);
        blank(&mut cells);
        let (title, note) = match since.when {
            trend::When::Back(s) => {
                let n = s.years();
                (format!("{}: change over {n} years", tw.what), format!("A change over {n} years can be shown from {}: the run begins in {}.", r.y0 + n as i32, r.y0))
            }
            trend::When::Year(y) => {
                let y = r.y0 + y as i32;
                (format!("{}: change since {y}", tw.what), format!("The change since {y} is shown once the clock is past {y}. Shift and a click on the timeline sets the year it is counted since."))
            }
        };
        return Wash { under: Vec::new(), cells, legend: none(title, note), soft, lines };
    };
    let y0 = r.y0 + from as i32;
    let n = k - from;
    let Some(m) = trend::trend_map(r, k, kind, which, since) else {
        // nothing this year (no record of it, a good not made): the plain view's words say why
        let tw = trend::how(kind, &label, year, y0, false);
        blank(&mut cells);
        let plain = wash(r, k, kind, which, None, Scaling { range: scaling.range, ends: None, log: scaling.log });
        return Wash { under: Vec::new(), cells, legend: none(format!("{}: change, {y0} to {year}", tw.what), plain.legend.note), soft: tw.soft, lines: false };
    };
    let tw = trend::how(kind, &label, year, y0, m.by_town);
    // (the market areas are ruled round by the Borders row, not here)
    let (soft, lines) = (tw.soft, false);
    let title = if since.own { format!("{}: change, {y0} to {year}", tw.what) } else { format!("{}: change a year, {y0} to {year}", tw.what) };
    let least = if since.own { 1e-6 } else { trend::LEAST_END };
    let e = scaling.ends.unwrap_or(Ends { lo: -least, hi: least });
    let sc = Scale { lo: e.lo, hi: e.hi, log: false };
    for c in (0..r.n).filter(|&c| land(r, c)) {
        let col = change_tint(m.cells[c], &sc);
        cells[c * 4..c * 4 + 4].copy_from_slice(&[col[0], col[1], col[2], region(c)]);
    }
    // the views of town ground lie on the built ground; ground gone has none, and is a soft patch
    let under = match tw.lie {
        measure::TrendLie::Built | measure::TrendLie::BuiltByTown if tw.lie == measure::TrendLie::Built || m.by_town => lie_built(
            r,
            &cells,
            |c| match m.cells[c] {
                trend::Change::Nothing => Lie::Land,
                trend::Change::Gone => Lie::Patch,
                _ => Lie::Built,
            },
            Under::Blank,
        ),
        measure::TrendLie::Joined => lie_built(r, &cells, |c| if r.joined(k, c).is_some() { Lie::Built } else { Lie::Land }, Under::Round),
        _ => Vec::new(),
    };
    let words = |v: f32| if since.own { change_words(kind, true, v) } else { trend::rate_words(v) };
    let ticks = ranges::ticks(sc.lo, sc.hi, false).into_iter().map(|v| (sc.at(v), words(v))).collect();
    let (new, gone) = m.new_and_gone();
    let unit = if m.by_town { "town" } else { "square" };
    let s = |n: usize| if n == 1 { "" } else { "s" };
    let how = if since.own { format!("as the change in its own unit over {n} year{}", s(n)) } else { "as a rate in per cent a year".to_string() };
    let note = format!("{}, {how}: blue where it rose, red where it fell, pale where it held. {new} {unit}{} new since {y0}, {gone} gone.", tw.lead, s(new));
    let keys = vec![(rgb(NEW), format!("new since {y0}")), (rgb(GONE), format!("gone since {y0}"))];
    let legend = Legend {
        title,
        note,
        ramp: (0..24).map(|i| diverge(i as f32 / 23.0)).collect(),
        ticks,
        low: "and falling faster".to_string(),
        high: "and rising faster".to_string(),
        ends: if since.own { format!("{} to {}", words(sc.lo), words(sc.hi)) } else { format!("{} to {} a year", words(sc.lo), words(sc.hi)) },
        range: Some(scaling.range),
        keys,
        movers: Some(trend::movers(r, &m)),
        ratio: None,
        missing: Vec::new(),
        shapes: Vec::new(),
        ways: Default::default(),
    };
    Wash { under, cells, legend, soft, lines }
}

/// What a measure says of square `c` in year index `k`, for the note of what was clicked: a
/// term and its figure, split by a tab (`main::inspect_panel` draws it as a row), and a second
/// row for the traffic's next way. None where it has nothing to say (the sea, or no record).
pub fn said(r: &Replay, k: usize, c: usize, kind: M, which: usize, month: Option<&Month>) -> Option<String> {
    if c >= r.n || !land(r, c) {
        return None;
    }
    (kind.row().said)(r, k, c, which, month)
}

// ------------------------------------------------------------------ the legend card

#[derive(Component)]
struct LegendCard;

/// The column's list, which scrolls inside its card (`ui::scroll_list`) when the chosen view's
/// legend is longer than the room under the clock (a window 720 tall, the Deposits view and its brush).
#[derive(Component)]
struct LegendBody;

/// The chosen view's row and its legend under it, which the list scrolls to when a view is chosen.
#[derive(Component)]
struct Chosen;

/// The card's padding either side: its figures are laid out to the column's width less this.
const CARD_PAD: f32 = 14.0;

/// Choose a ready stack (`READY`), or the plain map.
#[derive(Component, Clone, Copy)]
pub struct StackChip(pub Option<usize>);

/// An answer of the column's search: a measure, and the good or kind of ground it takes; or with
/// `Whole`, a good's whole map, its three forms at once (`stack::good_stack`).
#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub struct SearchHit(pub M, pub Option<usize>, pub Answer);

/// What an answer of the search puts on the map.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Answer {
    Measure,
    Whole,
}

/// A row of the stack turned on or off.
#[derive(Component, Clone, Copy)]
pub struct RowToggle(pub Row);

/// A row's measure pressed: the search then puts its answer in that row.
#[derive(Component, Clone, Copy)]
pub struct RowPick(pub Row);

/// The base under the rows.
#[derive(Component, Clone, Copy)]
pub struct BaseChip(pub Base);

/// The column's Layers: the rows of the view shown, its base and the legend's choices, or (Done)
/// its key over the list of views again.
#[derive(Component, Clone, Copy)]
pub struct LayersButton;

/// The column's More views, which unfolds the views that answer rarer questions.
#[derive(Component)]
pub struct MoreViews;

/// The column's Keep: name the stack shown and keep it.
#[derive(Component, Clone, Copy)]
pub struct KeepButton;

/// A stack the player kept, by its place in `MapOverlay::kept`.
#[derive(Component, Clone, Copy)]
pub struct KeptChip(pub usize);

/// A kind of ground the Deposits view can map, by its place in `KINDS`: a press maps it.
#[derive(Component, Clone, Copy)]
pub struct GroundChip(pub usize);

/// Where the crops and the fish begin in `KINDS`: before them the land's own fields and the mines.
fn crops_from() -> usize {
    KINDS.iter().position(|k| k.word == "wheat").unwrap_or(KINDS.len())
}

/// The kinds of ground the region holds, by their places in `KINDS`.
pub fn grounds_held(r: &Replay) -> Vec<usize> {
    (0..KINDS.len()).filter(|&i| kind_held(r, i)).collect()
}

/// One of a good's three questions on the column (`GOOD_ASKS`), by its place: a press turns its
/// form on the map on or off, the others staying as they are.
#[derive(Component, Clone, Copy)]
pub struct GoodPart(pub usize);

/// The good the map's column asks of, named over its three questions as a button: it opens the
/// good's card over the goods list (goods_card.rs), whose Made from and Goes into walk the chain
/// with the map following (`follow_trail`), and whose trail's first step is the list, with its
/// search and its chain. In place of a step back and a step on through 300 goods (Stella, 20
/// December 2026: "back and next when we have 300 goods ain't gonna work"); the column's own search
/// finds a good by its name, and G and Shift and G still step (`input`).
#[derive(Component, Clone, Copy)]
pub struct FindGood;

/// The good the column asks of, by its name: a press opens its card over the goods list.
fn good_button(p: &mut bevy::ecs::hierarchy::ChildSpawnerCommands, f: &Handle<Font>, good: &str) {
    let says = format!("Opens the card of {}: what it is made from and what it goes into, each a click away. The search above finds another; G steps to the next, Shift and G back.", good.to_lowercase());
    ui::small_button(p, f, good, (FindGood, small_tip(good, &says)));
}

/// A short tooltip of plain words.
fn small_tip(term: &str, says: &str) -> crate::tips::Tip {
    crate::tips::Tip::new(term, crate::tips::TipBody { term: term.into(), says: crate::words::plain(says.to_string()), small: true, ..default() })
}

/// The good's button in the map's column: the good's card, over the goods list. (Not the list's
/// search with the keyboard as well: the card stands over the list, and a search that has the
/// keyboard takes every key, seen or not.)
fn open_good_card(
    data: Res<Data>,
    ov: Res<MapOverlay>,
    buttons: Query<&Interaction, (Changed<Interaction>, With<FindGood>)>,
    mut ui: ResMut<crate::ui::UiState>,
    mut search: ResMut<crate::search::Search>,
    mut picked: ResMut<crate::Picked>,
) {
    if !buttons.iter().any(|i| *i == Interaction::Pressed) {
        return;
    }
    ui.tab = Some(crate::ui::Tab::Markets);
    ui.markets = crate::ui::MarketsShow::Prices;
    // (the page of what was clicked stands where the card would: it goes, and the card opens
    // afresh, its trail beginning at this good)
    (picked.what, picked.at) = (None, None);
    ui.card = default();
    ui.dirty += 1;
    if let Some(b) = data.r.goods.of_real(ov.good) {
        ui.card.open(isostate_core::goods_groups::Set::Good(b));
        ui.good = Some(b);
    } else {
        // a good the list does not hold: the list, its search ready
        search.focus = Some(crate::search::GOODS);
        search.version += 1;
    }
}

/// Choose how a measure's colours are spread.
#[derive(Component, Clone, Copy)]
pub struct RangeChip(pub M, pub Range);

/// How a measure's figures lie on its tints: evenly (true) or by ratio (false).
#[derive(Component, Clone, Copy)]
pub struct ScaleChip(pub M, pub bool);

/// The Trend switch: off, or the years it looks back over.
#[derive(Component, Clone, Copy)]
pub struct TrendChip(pub Option<Span>);

/// The legend's Compare chips (swipe.rs): off, or on, with the year held or thirty years back.
#[derive(Component, Clone, Copy)]
pub struct CompareChip(pub bool);

/// The legend's Sheet chip: the sheet of years side by side (sheet.rs).
#[derive(Component, Clone, Copy)]
pub struct SheetChip;

/// The change in per cent a year (false) or in the measure's own unit (true).
#[derive(Component, Clone, Copy)]
pub struct UnitChip(pub bool);

/// The year held for the change let go, back to none.
#[derive(Component, Clone, Copy)]
pub struct SinceOff;

/// The change since the year held, set with Shift and a click on the timeline.
#[derive(Component, Clone, Copy)]
pub struct SinceChip;

/// A row of a panel whose number a measure gives: resting on it shows its map mark.
#[derive(Component, Clone, Copy)]
#[require(Interaction)]
pub struct MarkRow;

/// What a map mark sends to the map: a panel's term, read as a measure when it is pressed
/// (`measure::of_term`), or a measure named outright with its good.
#[derive(Clone, Debug, PartialEq)]
pub enum Sends {
    Term(String),
    Measure(M, Option<usize>),
}

/// The small map mark beside a panel's number: a click puts its measure in the Colour row, or with
/// Shift in the Contours row (map-views.md, "Measures").
#[derive(Component, Clone, Debug)]
pub struct MapMark(pub Sends);

/// A map mark in a row: hidden until the pointer rests on the row.
pub fn map_mark(p: &mut bevy::ecs::hierarchy::ChildSpawnerCommands, f: &Handle<Font>, sends: Sends) {
    let tip = crate::tips::Tip::new("Map mark", crate::tips::TipBody { term: "On the map".into(), says: crate::words::glossary().pieces("A click shows this figure on the map, in colour; with Shift, as contours.", None), small: true, ..default() });
    p.spawn((
        Node { padding: UiRect::axes(Val::Px(5.0), Val::Px(0.0)), margin: UiRect::left(Val::Px(6.0)), border_radius: BorderRadius::all(Val::Px(6.0)), border: UiRect::all(Val::Px(1.0)), align_items: AlignItems::Center, ..default() },
        BackgroundColor(ui::PAPER),
        BorderColor::all(MUTED.with_alpha(0.6)),
        Interaction::default(),
        Visibility::Hidden,
        tip,
        MapMark(sends),
    ))
    .with_children(|m| {
        m.spawn((text(f, "Map", 11.0, MUTED), TextLayout::default().with_no_wrap()));
    });
}

/// Resting on a row with a map mark shows the mark; a click on it sends its measure to the map.
#[allow(clippy::type_complexity)]
fn map_marks(
    rows: Query<(&Interaction, &Children), (With<MarkRow>, Changed<Interaction>)>,
    mut marks: Query<(&mut Visibility, &mut BorderColor), With<MapMark>>,
    pressed: Query<(&Interaction, &MapMark), Changed<Interaction>>,
    keys: Res<ButtonInput<KeyCode>>,
    data: Res<Data>,
    mut ov: ResMut<MapOverlay>,
) {
    for (i, children) in &rows {
        for c in children.iter() {
            if let Ok((mut v, _)) = marks.get_mut(c) {
                v.set_if_neq(if *i == Interaction::None { Visibility::Hidden } else { Visibility::Inherited });
            }
        }
    }
    let shift = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
    for (i, mark) in &pressed {
        if *i != Interaction::Pressed {
            continue;
        }
        let sent = match &mark.0 {
            Sends::Term(term) => measure::of_term(&data.r, term),
            Sends::Measure(m, which) => Some((*m, *which)),
        };
        if let Some((m, which)) = sent {
            ov.send(m, which, shift);
        }
    }
}

/// A town among the movers: a click takes the camera there.
#[derive(Component, Clone, Copy)]
pub struct MoverRow(pub usize);

pub fn plugin(app: &mut App) {
    app.add_systems(Update, map_marks.before(paint));
    app.add_systems(PostStartup, setup).add_systems(Update, (follow_trail, watch_near, column_input, input, open_good_card, paint, base_scenery, legend_card, reveal).chain());
}

/// Whether the camera is near enough to tell a town's works apart (`NEAR`, `FAR_AGAIN`).
fn watch_near(orbit: Res<crate::Orbit>, mut ov: ResMut<MapOverlay>) {
    let near = if ov.near { orbit.dist < FAR_AGAIN } else { orbit.dist < NEAR };
    if near != ov.near {
        ov.near = near;
    }
}

/// The good follows the trail (docs/designs/map-views.md, "One state"): a
/// good opened on the panel is the good the measures that take one show. A
/// good chosen on the map's own search stays until the trail opens another.
fn follow_trail(ui: Res<crate::ui::UiState>, data: Res<Data>, mut ov: ResMut<MapOverlay>, mut seen: Local<Option<isostate_core::goods_groups::Set>>) {
    let here = ui.card.here();
    if here == *seen {
        return;
    }
    *seen = here;
    if let Some(isostate_core::goods_groups::Set::Good(b)) = here {
        if let Some(real) = data.r.goods.real.get(b).copied().flatten() {
            if ov.good != real {
                ov.good = real;
            }
        }
    }
}

fn setup(mut commands: Commands) {
    // the map's column, under the clock (layout.rs); its list scrolls under the wheel (ui.rs's
    // `wheel_lists`), and its contents are made by legend_card
    commands
        .spawn((
            ui::card(Node {
                flex_direction: FlexDirection::Column,
                padding: UiRect::new(Val::Px(CARD_PAD), Val::Px(CARD_PAD - ui::THUMB_ROOM), Val::Px(10.0), Val::Px(10.0)),
                border_radius: BorderRadius::all(Val::Px(16.0)),
                ..default()
            }),
            bevy::ui::RelativeCursorPosition::default(),
            crate::layout::Place::fit(crate::layout::Slot::Column),
            LegendCard,
            crate::showcase::NotInShowcase,
        ))
        .with_children(|p| {
            let card = p.target_entity();
            ui::scroll_list(p, card, Node::default(), Node { row_gap: Val::Px(2.0), padding: UiRect::right(Val::Px(ui::THUMB_ROOM)), ..default() }, LegendBody, |_| {});
        });
}

/// A view chosen, or its legend grown (the ground's brush taken up on the Deposits view), the list
/// scrolls as little as it must to show the view's row and its legend whole, or its row at the top
/// where the legend is longer than the room.
#[allow(clippy::type_complexity)]
fn reveal(
    ov: Res<MapOverlay>,
    mut last: Local<Option<Stack>>,
    mut pending: Local<bool>,
    mut last_h: Local<f32>,
    chosen: Query<(&ComputedNode, &bevy::ui::UiGlobalTransform), (With<Chosen>, Without<LegendBody>)>,
    mut body: Query<(&mut bevy::ui::ScrollPosition, &ComputedNode, &bevy::ui::UiGlobalTransform, Option<&Children>), With<LegendBody>>,
    pieces: Query<(&ComputedNode, Has<Chosen>), Without<LegendBody>>,
) {
    if Some(ov.stack) != *last {
        *last = Some(ov.stack);
        *pending = ov.on();
        *last_h = 0.0;
    }
    if !ov.on() {
        return;
    }
    let Ok((mut s, list, at, children)) = body.single_mut() else { return };
    // what stands above the view's legend where the legend leads the list: the head, Map and its
    // buttons, the cut's key if it is on, and the view's name (`legend_card`); none where the first
    // piece chosen is further down, a row of the list
    let lead: Vec<(f32, bool)> = children.map_or(Vec::new(), |c| c.iter().take(4).filter_map(|h| pieces.get(h).ok()).map(|(n, chosen)| (n.size().y, chosen)).collect());
    let head = lead.iter().position(|l| l.1).map_or(f32::NEG_INFINITY, |at| lead[..at].iter().map(|l| l.0).sum());
    let spans: Vec<(f32, f32)> = chosen.iter().filter(|(c, _)| c.size().y > 0.0).map(|(c, t)| (t.translation.y - c.size().y / 2.0, t.translation.y + c.size().y / 2.0)).collect();
    // (laid out the frame after the card was made again)
    if spans.len() < 2 || list.size().y <= 0.0 {
        return;
    }
    let (top, bottom) = (spans.iter().map(|s| s.0).fold(f32::MAX, f32::min), spans.iter().map(|s| s.1).fold(f32::MIN, f32::max));
    let grown = *last_h > 0.0 && bottom - top > *last_h + 1.0;
    *last_h = bottom - top;
    if !*pending && !grown {
        return;
    }
    *pending = false;
    let k = list.inverse_scale_factor;
    let (view_top, room) = (at.translation.y - list.size().y / 2.0, list.size().y);
    let now = list.scroll_position.y;
    // in the list's own pixels, from the top of what it holds
    let (top, bottom) = (top - view_top + now, bottom - view_top + now);
    // a legend that stands right under the head and the view's name is shown with them: the list
    // is not scrolled past its own title to show it (21 December 2026: at 1280 by 720 the card lost
    // "Map" and the view's name that way)
    let top = if top <= head + 24.0 { 0.0 } else { top };
    let most = (list.content_size().y - room).max(0.0);
    let want = now.max(bottom - room).min(top).clamp(0.0, most);
    if (want - now).abs() > 0.5 {
        s.0.y = want * k;
    }
}

/// M steps through the ready stacks (with Shift, backwards) and G through
/// the goods of the measures that take one, or the kinds of ground; the chips
/// on the column do the same by hand, choose each measure's range, and the
/// search's answers put a measure on the map.
/// The column's rows, its stacks and its search: a row on or off, the row the
/// search fills, the base; the list of stacks, keeping one and one kept; and
/// an answer of the search.
#[allow(clippy::too_many_arguments)]
fn column_input(
    data: Res<Data>,
    mut ov: ResMut<MapOverlay>,
    mut search: ResMut<crate::search::Search>,
    hits: Query<(&Interaction, &SearchHit), Changed<Interaction>>,
    rows: (Query<(&Interaction, &RowToggle), Changed<Interaction>>, Query<(&Interaction, &RowPick), Changed<Interaction>>, Query<(&Interaction, &BaseChip), Changed<Interaction>>),
    buttons: (Query<&Interaction, (Changed<Interaction>, With<LayersButton>)>, Query<&Interaction, (Changed<Interaction>, With<KeepButton>)>, Query<(&Interaction, &KeptChip), Changed<Interaction>>),
    more: Query<&Interaction, (Changed<Interaction>, With<MoreViews>)>,
    good_parts: Query<(&Interaction, &GoodPart), Changed<Interaction>>,
) {
    // (the column is drawn again when what it shows changes here)
    let before = (ov.stack, ov.list, ov.target, ov.layers, ov.more);
    // the rows: on and off, the row the search fills, the base
    let (toggles, picks, bases) = rows;
    for (i, t) in &toggles {
        if *i == Interaction::Pressed {
            ov.toggle(t.0);
        }
    }
    for (i, p) in &picks {
        if *i == Interaction::Pressed {
            ov.target = p.0;
            search.focus = Some(crate::search::MAP);
            search.version += 1;
        }
    }
    for (i, b) in &bases {
        if *i == Interaction::Pressed && ov.stack.base != b.0 {
            ov.stack.base = b.0;
        }
    }
    // the list of stacks, keeping one, and one kept
    let (stacks, keeps, kepts) = buttons;
    if stacks.iter().any(|i| *i == Interaction::Pressed) {
        ov.layers = !ov.layers;
    }
    if more.iter().any(|i| *i == Interaction::Pressed) {
        ov.more = !ov.more;
    }
    for (i, part) in &good_parts {
        if *i == Interaction::Pressed {
            ov.toggle_part(part.0);
        }
    }
    if keeps.iter().any(|i| *i == Interaction::Pressed) {
        let name = ov.ready().map_or("", |i| READY[i].name).to_string();
        search.set(crate::search::NAME, &name);
        search.focus = Some(crate::search::NAME);
    }
    for (i, k) in &kepts {
        if *i == Interaction::Pressed {
            if let Some(kept) = ov.kept.get(k.0).cloned() {
                ov.stack = kept.stack;
                ov.list = false;
                if let Some(g) = kept.good.and_then(|g| data.r.header.goods.iter().position(|x| x.name == g)) {
                    ov.good = g;
                }
            }
        }
    }
    // an answer of the search, pressed or taken by Enter: the measure in the row the search
    // fills, or with the stacks listed or the map plain, on the map by itself; with its good
    let fits = (ov.layers && ov.on()).then_some(ov.target);
    let enter = search.enter.take();
    let mut hit = hits.iter().find(|(i, _)| **i == Interaction::Pressed).map(|(_, h)| *h);
    if enter == Some(crate::search::MAP) {
        hit = hit.or_else(|| search_hits(&data.r, search.of(crate::search::MAP), fits).first().copied());
    }
    if let Some(SearchHit(m, which, answer)) = hit {
        match (fits, answer) {
            (_, Answer::Whole) => ov.set(stack::ready("good")),
            (Some(row), _) => ov.stack.set(row, Some(m)),
            (None, _) => ov.show(m),
        }
        match (m.row().takes, which) {
            (Takes::Good, Some(g)) => ov.good = g,
            (Takes::Ground, Some(i)) => ov.deposit = i,
            _ => {}
        }
        search.clear(crate::search::MAP);
    }
    // a stack named and kept: in place of one of the same name
    if enter == Some(crate::search::NAME) {
        let name = search.of(crate::search::NAME).trim().to_string();
        if !name.is_empty() && ov.on() {
            let good = ov.stack.layers().any(|(_, m)| m.row().takes == Takes::Good).then(|| data.r.header.goods.get(ov.good).map(|g| g.name.clone())).flatten();
            let kept = Kept { name: name.clone(), stack: ov.stack, good };
            ov.kept.retain(|k| k.name != name);
            ov.kept.push(kept);
            write_kept(&ov.kept);
            ov.version += 1;
        }
        search.clear(crate::search::NAME);
    }
    if (ov.stack, ov.list, ov.target, ov.layers, ov.more) != before {
        ov.version += 1;
    }
}

#[allow(clippy::too_many_arguments)]
fn input(
    keys: Res<ButtonInput<KeyCode>>,
    data: Res<Data>,
    mut ov: ResMut<MapOverlay>,
    chips: Query<(&Interaction, &StackChip), Changed<Interaction>>,
    ranges: Query<(&Interaction, &RangeChip), Changed<Interaction>>,
    scales: Query<(&Interaction, &ScaleChip), Changed<Interaction>>,
    trends: Query<(&Interaction, &TrendChip), Changed<Interaction>>,
    compares: Query<(&Interaction, Option<&CompareChip>, Option<&SheetChip>), (Changed<Interaction>, Or<(With<CompareChip>, With<SheetChip>)>)>,
    units: Query<(&Interaction, &UnitChip), Changed<Interaction>>,
    since_chips: Query<(&Interaction, Option<&SinceChip>, Option<&SinceOff>), (Changed<Interaction>, Or<(With<SinceChip>, With<SinceOff>)>)>,
    mut movers: Query<(&Interaction, &MoverRow, &mut BackgroundColor), Changed<Interaction>>,
    ground_chips: Query<(&Interaction, &GroundChip), Changed<Interaction>>,
    cards: Res<crate::game::CardOpen>,
    tl: Res<Timeline>,
    mut o: ResMut<crate::Orbit>,
    mut picked: ResMut<crate::Picked>,
) {
    for (i, c, sheet) in &compares {
        if *i != Interaction::Pressed {
            continue;
        }
        if let Some(c) = c {
            let k = (tl.t.floor() as usize).min(data.r.ny - 1);
            let with = ov.since_year.filter(|&y| y != k).unwrap_or(k.saturating_sub(30));
            ov.set_compare(c.0.then_some(with));
        }
        if sheet.is_some() {
            let open = !ov.sheet;
            ov.set_sheet(open);
        }
    }
    let own = ov.trend.is_some_and(|t| t.own);
    for (i, t) in &trends {
        let want = t.0.map(|s| Since::from(s).in_own(own));
        if *i == Interaction::Pressed && ov.trend != want {
            ov.trend = want;
        }
    }
    for (i, u) in &units {
        if *i == Interaction::Pressed {
            if let Some(t) = ov.trend.filter(|t| t.own != u.0) {
                ov.trend = Some(t.in_own(u.0));
            }
        }
    }
    for (i, on, off) in &since_chips {
        if *i != Interaction::Pressed {
            continue;
        }
        if on.is_some() {
            if let Some(y) = ov.since_year {
                ov.trend = Some(Since::year(y).in_own(own));
            }
        }
        if off.is_some() {
            ov.set_since(None);
        }
    }
    // a town among the movers takes the camera there and opens its note, as a town's row in the
    // panels does; from a little higher than they take it (22 squares, not 9), so that the town's
    // ground and its market's tints read round the houses
    for (i, row, mut bg) in &mut movers {
        bg.0 = if *i == Interaction::None { Color::NONE } else { ui::PAPER_2 };
        if *i == Interaction::Pressed {
            if let Some(&(x, z)) = data.r.header.towns.get(row.0).and_then(|t| data.cen.get(t.node)) {
                o.target = Vec3::new(x, crate::world::height_at(&data.g, x, z).max(0.0), z);
                o.dist = o.dist.min(22.0);
                picked.what = Some(crate::Pick::Town(row.0));
            }
        }
    }

    let shift = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
    // while a card wants an answer the keys are the card's, as with the panels' keys
    if keys.just_pressed(KeyCode::KeyM) && !cards.0 {
        ov.step(shift);
    }
    let main = ov.stack.main();
    let takes = main.map_or(Takes::Nothing, |m| m.row().takes);
    let mut turn = 0;
    // G steps the good named at the column's head, or the kind of ground a view of the ground
    // maps, and Shift and G back
    if keys.just_pressed(KeyCode::KeyG) && !cards.0 {
        turn = if shift { -1 } else { 1 };
    }
    for (i, g) in &ground_chips {
        if *i == Interaction::Pressed && ov.deposit != g.0 {
            ov.deposit = g.0;
        }
    }
    for (i, chip) in &chips {
        if *i == Interaction::Pressed {
            // the stack shown, pressed again, leaves the map plain
            let want = if chip.0 == ov.ready() && ov.on() { None } else { chip.0 };
            ov.set(want);
        }
    }
    for (i, c) in &ranges {
        if *i == Interaction::Pressed && ov.range(c.0) != c.1 {
            ov.ranges.insert(c.0, c.1);
        }
    }
    for (i, c) in &scales {
        if *i == Interaction::Pressed && ov.log(c.0) == c.1 {
            ov.set_even(c.0, c.1);
        }
    }
    if turn != 0 {
        if takes == Takes::Ground {
            // a kind the record holds none of is stepped over (a region holds a few of the grounds)
            let n = KINDS.len() as i32;
            for _ in 0..n {
                ov.deposit = (ov.deposit as i32 + turn).rem_euclid(n) as usize;
                if kind_held(&data.r, ov.deposit) {
                    break;
                }
            }
        } else {
            let n = data.r.header.goods.len() as i32;
            // a good that has not begun by the year on the clock is stepped over (docs/rules/tree.md)
            let month = (tl.t.max(0.0).floor() as usize).min(data.r.ny.saturating_sub(1)) * 12 + 11;
            for _ in 0..n {
                ov.good = (ov.good as i32 + turn).rem_euclid(n) as usize;
                if replay::begun(&data.r, ov.good, month) {
                    break;
                }
            }
        }
    }
}

/// The answers to a search over the measures: each measure whose term the
/// words begin, then for a measure that takes a good or a kind of ground,
/// each good or kind the words begin, the measure's term with it ("Prices ·
/// Coal"). At most `HITS`.
pub fn search_hits(r: &Replay, words: &str, fits: Option<Row>) -> Vec<SearchHit> {
    let words = words.trim();
    if words.is_empty() {
        return Vec::new();
    }
    let mut out = search_all(r, words);
    if let Some(row) = fits {
        out.retain(|h| h.2 == Answer::Measure && h.0.row().rows.contains(&row));
    }
    out.truncate(HITS);
    out
}

fn search_all(r: &Replay, words: &str) -> Vec<SearchHit> {
    let mut out: Vec<SearchHit> = M::all().filter(|m| crate::search::matches(words, m.row().term) || crate::search::matches(words, m.word())).map(|m| SearchHit(m, None, Answer::Measure)).collect();
    // a good named alone: first its whole map, who makes it, where it goes and what it costs
    if out.is_empty() {
        for (g, good) in r.header.goods.iter().enumerate() {
            if crate::search::matches(words, &good.label) || crate::search::matches(words, &good.name) {
                out.push(SearchHit(M::MADE, Some(g), Answer::Whole));
            }
        }
    }
    // the words may name the measure and the good together ("price coal"), or the good alone
    let split = |m: M| -> Vec<String> {
        let mut rest = Vec::new();
        for w in words.split_whitespace() {
            if !(crate::search::matches(w, m.row().term) || crate::search::matches(w, m.word())) {
                rest.push(w.to_string());
            }
        }
        rest
    };
    for m in M::all() {
        let rest = split(m).join(" ");
        if rest.is_empty() {
            continue;
        }
        match m.row().takes {
            Takes::Good => {
                for (g, good) in r.header.goods.iter().enumerate() {
                    if crate::search::matches(&rest, &good.label) || crate::search::matches(&rest, &good.name) {
                        out.push(SearchHit(m, Some(g), Answer::Measure));
                    }
                }
            }
            Takes::Ground => {
                // (the grounds the region holds: a region holds a few of them)
                for (i, k) in KINDS.iter().enumerate().filter(|&(i, _)| kind_held(r, i)) {
                    if crate::search::matches(&rest, k.label) {
                        out.push(SearchHit(m, Some(i), Answer::Measure));
                    }
                }
            }
            Takes::Nothing => {}
        }
    }
    out
}

/// The most answers the search lists.
pub const HITS: usize = 8;

/// An answer's words: the measure's term, and the good or kind it takes.
pub fn hit_words(r: &Replay, h: &SearchHit) -> String {
    let term = h.0.row().term;
    if let (Answer::Whole, Some(g)) = (h.2, h.1) {
        return r.header.goods.get(g).map_or(String::new(), |g| g.label.clone());
    }
    match (h.0.row().takes, h.1) {
        (Takes::Good, Some(g)) => format!("{term} \u{00b7} {}", r.header.goods.get(g).map_or("", |g| g.label.as_str())),
        (Takes::Ground, Some(i)) => format!("{term} \u{00b7} {}", KINDS.get(i).map_or("", |k| k.label)),
        _ => term.to_string(),
    }
}

/// A reckoning of years' ends off the main thread that has come back: kept,
/// and the version raised so that the map is painted again.
fn collect_ends(ov: &mut MapOverlay) {
    if let Some((_, task)) = ov.ends.task.as_mut() {
        if let Some(done) = bevy::tasks::futures::check_ready(task) {
            let (tkey, _) = ov.ends.task.take().unwrap();
            let years = ov.ends.years.entry(tkey).or_default();
            for (j, e) in done {
                if years.len() <= j {
                    years.resize(j + 1, None);
                }
                years[j] = Some(e);
            }
            ov.ends.version += 1;
        }
    }
}

/// The ends of a view in year `k` under its range, from the years' own ends
/// kept in the cache: those the cache lacks are reckoned here when they are
/// few (a year that has just arrived) or every year must be (a still), and
/// otherwise off the main thread, the year's own ends standing in until they
/// come. Returns the scaling, and whether it is the one asked for.
#[allow(clippy::too_many_arguments)]
fn scaling_for(ov: &mut MapOverlay, data: &Data, k: usize, kind: M, which: usize, range: Range, span: Option<Since>, stills: bool) -> Scaling {
    let r = &data.r;
    let log = Scaling::log_of(kind, span, ov.log(kind));
    let key = (kind, which, span, log);
    let filled = r.filled.min(r.ny);
    collect_ends(ov);
    // the town ground's whole run is its own scale, and needs no years
    if kind == M::GROWTH && range == Range::Whole && span.is_none() {
        return Scaling { range, ends: None, log };
    }
    let want = match range {
        Range::Year => k..k + 1,
        Range::Thirty => 0..k + 1,
        Range::Whole => 0..filled.max(k + 1),
    };
    let have = |ov: &MapOverlay, j: usize| ov.ends.years.get(&key).and_then(|v| v.get(j)).is_some_and(|e| e.is_some());
    let missing: Vec<usize> = want.clone().filter(|&j| !have(ov, j)).collect();
    let keep = |ov: &mut MapOverlay, j: usize, e: Option<Ends>| {
        let years = ov.ends.years.entry(key).or_default();
        if years.len() <= j {
            years.resize(j + 1, None);
        }
        years[j] = Some(e);
    };
    if missing.len() <= INLINE_YEARS || stills {
        for &j in &missing {
            let e = ends_of(r, j, kind, which, span, log);
            keep(ov, j, e);
            ov.ends.inline += 1;
        }
    } else {
        // many years at once: off the main thread, on the run as it stands (a copy of a pointer)
        let busy = ov.ends.task.as_ref().is_some_and(|t| t.0 == key);
        if !busy && ov.ends.task.is_none() {
            let run = data.r.clone();
            let years = missing.clone();
            ov.ends.away += years.len() as u64;
            ov.ends.task = Some((key, bevy::tasks::AsyncComputeTaskPool::get().spawn(async move { years.into_iter().map(|j| (j, ends_of(&run, j, kind, which, span, log))).collect() })));
        }
        // meanwhile this year's own ends stand in
        if !have(ov, k) {
            let e = ends_of(r, k, kind, which, span, log);
            keep(ov, k, e);
            ov.ends.inline += 1;
        }
        let own = ov.ends.years.get(&key).and_then(|v| v.get(k)).copied().flatten().flatten();
        return Scaling { range, ends: own, log };
    }
    let years: Vec<Option<Ends>> = ov.ends.years.get(&key).map_or(Vec::new(), |v| v[..want.end.min(v.len())].iter().map(|e| e.flatten()).collect());
    Scaling { range, ends: ranges::ends(range, &years, k), log }
}

/// Paint each row of the stack for the year on the clock: the Colour row (or
/// the paper of the base) into the ground's texture with the Borders row's
/// lines, and the legends and scales of the rest; and turn the wash on or
/// off. Runs only when one of them changes.
#[allow(clippy::too_many_arguments)]
pub(crate) fn paint(
    mut ov: ResMut<MapOverlay>,
    tl: Res<Timeline>,
    data: Res<Data>,
    months: Res<Months>,
    live: Option<Res<crate::live::Live>>,
    stills: Option<Res<crate::ShotPlanArgs>>,
    sm: Option<Res<SeasonMats>>,
    mut mats: ResMut<Assets<terrain::GroundMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let _frames = crate::frames::span(crate::frames::Sys::MapView);
    let Some(sm) = sm else { return };
    let r = &data.r;
    let k = (tl.t.floor() as usize).min(r.ny - 1);
    let good = ov.good.min(r.header.goods.len().saturating_sub(1));
    if good != ov.good {
        ov.good = good;
    }
    let stack = ov.stack;
    let colour = stack.get(Row::Colour);
    // prices and wages go by the month where the clock shows one and the month is held
    let month = match colour {
        Some(m) if m.row().monthly => month_shown(&months, tl.t, crate::shown_date(&tl, &data, live.as_deref(), stills.is_some()).is_some()),
        _ => None,
    };
    let span = ov.trend_shown();
    // (a trend is of whole years, and takes no month)
    let month = if span.is_some() { None } else { month };
    // a reckoning off the main thread that has landed moves the version, and the map is painted again
    collect_ends(&mut ov);
    // GROUND-BRUSH: the brush's preview is let go once the year after its strokes has come with them
    if !ov.preview.cells.is_empty() && r.filled > ov.preview.from + 1 {
        ov.preview = Preview::default();
    }
    let base_drawn = ov.base();
    let key = |ov: &MapOverlay| Painted {
        stack,
        base: base_drawn,
        rows: Row::ALL.map(|row| stack.get(row).map_or((0, None, false), |m| (ov.which(m), m.scaled().then(|| ov.range(m)), ov.log(m)))),
        k,
        filled: r.filled,
        month,
        span,
        ends: ov.ends.version,
        compare: ov.compare,
        near: ov.near && stack.get(Row::Towns) == Some(M::MADE),
    };
    if ov.painted == Some(key(&ov)) {
        return;
    }
    let month = month.map(|t| Month::of(r, &months, t));
    let mut legends: [Option<Legend>; NROWS] = Default::default();
    let mut scales = [None; NROWS];
    let mut w: Option<Wash> = None;
    // the compared year's wash, across the swipe (swipe.rs)
    let mut other: Option<Wash> = None;
    let mut marks = Marks::default();
    let mut band: Option<Vec<u8>> = None;
    // a good's discs and rings, on one scale (map-read): what each town made, or each works where
    // the camera is near, and what each town used
    let good = GoodMarks::of(r, k, good, stack.get(Row::Towns) == Some(M::MADE), stack.get(Row::Flows) == Some(M::TRADE), ov.near);
    for (row, m) in stack.layers() {
        let which = ov.which(m);
        let here = |want: bool| if want { month.as_ref() } else { None };
        let scaling = m.scaled().then(|| ov.range(m)).map(|range| scaling_for(&mut ov, &data, k, m, which, range, span.filter(|_| row == Row::Colour), stills.is_some()));
        match row {
            Row::Colour => {
                let painted = match (scaling, span) {
                    (Some(scaling), Some(span)) => trend_wash(r, k, m, which, span, scaling),
                    (Some(scaling), None) => match ov.compare.filter(|&j| j != k && j < r.filled.min(r.ny)) {
                        // compared across the swipe: both years on one scale, from the lower
                        // end of either to the higher, so a colour is the same figure on both sides
                        Some(j) => {
                            let theirs = scaling_for(&mut ov, &data, j, m, which, scaling.range, None, stills.is_some());
                            let ends = match (scaling.ends, theirs.ends) {
                                (Some(a), Some(b)) => Some(Ends { lo: a.lo.min(b.lo), hi: a.hi.max(b.hi) }),
                                (a, b) => a.or(b),
                            };
                            let both = Scaling { ends, ..scaling };
                            scales[row as usize] = ends.map(|e| Scale::of(e, both.log));
                            let mut painted = wash(r, k, m, which, here(m.row().monthly), both);
                            other = Some(wash(r, j, m, which, None, both));
                            painted.legend.note = format!("{} Left of the line, {}; right of it, {}, on one scale.", painted.legend.note, r.y0 + j as i32, r.y0 + k as i32);
                            painted
                        }
                        None => {
                            scales[row as usize] = scaling.ends.map(|e| Scale::of(e, scaling.log));
                            wash(r, k, m, which, here(m.row().monthly), scaling)
                        }
                    },
                    (None, _) => wash(r, k, m, which, here(m.row().monthly), Scaling { range: Range::Year, ends: None, log: false }),
                };
                legends[row as usize] = Some(painted.legend.clone());
                w = Some(painted);
            }
            Row::Contours => {
                let sc = scaling.and_then(|s| s.ends.map(|e| Scale::of(e, s.log)));
                let grid = m.row().grid.and_then(|g| g(r, k, which));
                let title = format!("{} in {}", m.row().term, r.y0 + k as i32);
                match (sc, grid) {
                    (Some(sc), Some(grid)) => {
                        let (levels, words) = contour_levels(m, &sc);
                        let (cells, labels) = contour_band(r, &grid, &levels, &words);
                        band = Some(cells);
                        marks.contours = labels;
                        scales[row as usize] = Some(sc);
                        let every = if levels.len() >= 2 && !sc.log { format!("every {}", (m.row().tick)(levels[1] - levels[0])) } else { "at round figures".to_string() };
                        let note = format!("{} as lines {every}, each labelled with its figure.", m.row().term);
                        legends[row as usize] = Some(Legend { ends: format!("{} lines", levels.len()), ..measure::no_scale(title, note) });
                    }
                    _ => legends[row as usize] = Some(measure::no_scale(title, "No figures to draw lines through this year.".into())),
                }
            }
            Row::Towns | Row::Labels => {
                let Some(town) = m.row().town else { continue };
                let values_in = |k: usize| -> Vec<(usize, f32)> { (0..r.n_towns.min(r.header.towns.len())).filter(|&t| r.town_active.get(k * r.n_towns + t).is_some_and(|&a| a > 0)).filter_map(|t| town(r, k, which, t).map(|v| (t, v))).filter(|v| v.1.is_finite() && v.1 > 0.0).collect() };
                let values = values_in(k);
                // the year compared across the swipe, where the Colour row is compared (its wash is laid)
                let then = ov.compare.filter(|_| other.is_some() && row == Row::Towns);
                let then_values = then.map(values_in).unwrap_or_default();
                let label = r.header.goods.get(which).map_or(String::new(), |g| g.label.to_lowercase());
                let term = match m.row().takes {
                    Takes::Good => format!("{} \u{00b7} {label}", m.row().term),
                    _ => m.row().term.to_string(),
                };
                if row == Row::Towns && m == M::MADE && then.is_none() {
                    if let Some(gm) = good.as_ref() {
                        marks.discs = gm.discs.clone();
                        marks.spots = gm.spots.clone();
                        legends[row as usize] = Some(gm.disc_legend(r, k));
                        continue;
                    }
                }
                if row == Row::Towns {
                    // a disc's area is its figure: the greatest this year is the widest, or of
                    // either year where two are compared, so a disc's size is one figure on both sides
                    let top = values.iter().chain(&then_values).map(|v| v.1).fold(0.0f32, f32::max);
                    let hi = round_up(top);
                    let disc = |&(t, v): &(usize, f32)| (t, (DISC_MAX * (v / hi.max(1e-9)).sqrt()).max(3.0));
                    marks.discs = values.iter().map(disc).collect();
                    marks.discs_then = then_values.iter().map(disc).collect();
                    let tick = m.row().tick;
                    let mut note = format!("{term} at each town, as a disc whose area is the figure. The widest stands for {}.", tick(hi));
                    if let Some(j) = then {
                        note = format!("{note} Left of the line, {}; right of it, {}.", r.y0 + j as i32, r.y0 + k as i32);
                    }
                    let sizes = vec![(DISC_MAX * 0.5, tick(hi / 4.0)), (DISC_MAX, tick(hi))];
                    legends[row as usize] = Some(Legend { ticks: sizes.iter().map(|s| (s.0, s.1.clone())).collect(), ends: format!("{} to {}", tick(hi / 4.0), tick(hi)), ..measure::no_scale(term, note) });
                } else {
                    let words = |v: f32| if m.row().money { coin(v) } else if m.row().takes == Takes::Good { measure::good_amount(r, which, v) } else { (m.row().tick)(v) };
                    marks.figures = values.iter().map(|&(t, v)| (t, words(v))).collect();
                    let note = format!("{term}, written under each town's name.");
                    legends[row as usize] = Some(measure::no_scale(term, note));
                }
            }
            Row::Works => {
                // a symbol's area is what the works and pits of its square can make in a year
                let all = crate::arcs::works_and_pits(r, k);
                let top = all.iter().map(|w| w.1).fold(0.0f32, f32::max);
                let hi = round_up(top);
                marks.works = all.iter().map(|&(c, v, rgb)| (c, (WORKS_MAX * (v / hi.max(1e-9)).sqrt()).max(2.5), rgb)).collect();
                let title = format!("Works and pits in {}", r.y0 + k as i32);
                let note = format!("Each square with works or pits, as a small square whose area is what they can make in a year at the goods' first prices, in the colour of the goods group most of it is. The widest stands for {}.", coin(hi));
                let sizes = vec![(WORKS_MAX * 0.5, coin(hi / 4.0)), (WORKS_MAX, coin(hi))];
                legends[row as usize] = Some(Legend { ticks: sizes.iter().map(|s| (s.0, s.1.clone())).collect(), ends: format!("{} to {}", coin(hi / 4.0), coin(hi)), ..measure::no_scale(title, note) });
            }
            Row::Flows | Row::Borders => {
                let painted = match scaling {
                    Some(scaling) => {
                        scales[row as usize] = scaling.ends.map(|e| Scale::of(e, scaling.log));
                        wash(r, k, m, which, None, scaling)
                    }
                    None => wash(r, k, m, which, None, Scaling { range: Range::Year, ends: None, log: false }),
                };
                let mut l = painted.legend;
                if row == Row::Flows && m == M::MIGRATION {
                    marks.rings = crate::arcs::rings(r, k);
                }
                if row == Row::Flows && m == M::TRADE {
                    if let Some(gm) = good.as_ref() {
                        marks.uses = gm.uses.clone();
                        l = gm.line_legend(r, k, l, stack.get(Row::Towns) == Some(M::MADE));
                    }
                }
                // (the flows are laid on the ground as meshes of the year on the clock, and are
                // not cut at the swipe's line as the ground's tints and the towns' discs are)
                if row == Row::Flows && other.is_some() {
                    l.note = format!("{} The flows are {}'s on both sides of the line.", l.note, r.y0 + k as i32);
                }
                if row == Row::Borders && m == M::AREAS {
                    l = measure::no_scale(format!("{} in {}", m.row().term, r.y0 + k as i32), "Lines where one town's market area meets the next.".into());
                }
                legends[row as usize] = Some(l);
            }
        }
    }
    // the base: paper where no Colour lies over it
    if w.is_none() && base_drawn == Base::Paper {
        w = Some(Wash { cells: paper(r, k), under: Vec::new(), legend: measure::no_scale(String::new(), String::new()), soft: 0.5, lines: false });
    }
    // the Borders row: each square's market is its region, and the regions are ruled round; with
    // nothing under them the lines alone are drawn over the ground as it is
    let tint = if w.is_some() { 1.0 } else { 0.0 };
    let borders = stack.get(Row::Borders) == Some(M::AREAS);
    if borders {
        let w = w.get_or_insert_with(|| Wash { cells: vec![0u8; r.n * 4], under: Vec::new(), legend: measure::no_scale(String::new(), String::new()), soft: 0.06, lines: true });
        for c in (0..r.n).filter(|&c| land(r, c)) {
            w.cells[c * 4 + 3] = market(r, k, c).map_or(255, |t| (t + 1).min(254) as u8);
        }
        w.lines = true;
    }
    if let (Some(w), Some(m), Some(sc)) = (w.as_mut(), colour, scales[Row::Colour as usize]) {
        if m.row().takes == Takes::Ground && span.is_none() {
            paint_preview(&mut w.cells, &ov.preview, k, ov.which(m), &sc);
        }
    }
    ov.scales = scales;
    if ov.marks != marks {
        ov.marks = marks;
    }
    let handle = mats.get(&sm.terrain).map(|m| m.extension.overlay.clone());
    // the tints, under them how each lies (`Lie`: nothing but the land for most measures), and
    // under that the Contours row's field
    let lies = |w: &Wash| w.under.chunks(4).any(|t| t[0] != 0);
    let built = w.as_ref().is_some_and(lies) || other.as_ref().is_some_and(lies);
    if w.is_some() || band.is_some() {
        if let Some(mut img) = handle.as_ref().and_then(|h| images.get_mut(h)) {
            // five bands: the tints, how they lie, the contours' field, and the compared year's
            // tints and how they lie (`blank`)
            let mut data = Vec::with_capacity(r.n * 20);
            let tints = |data: &mut Vec<u8>, w: Option<&Wash>, at: usize| {
                match w {
                    Some(w) => data.extend_from_slice(&w.cells),
                    None => data.resize(at + r.n * 4, 0),
                }
                match w.filter(|_| built).filter(|w| w.under.len() == r.n * 4) {
                    Some(w) => data.extend_from_slice(&w.under),
                    None => data.resize(at + r.n * 8, 0),
                }
            };
            tints(&mut data, w.as_ref(), 0);
            match &band {
                Some(b) => data.extend_from_slice(b),
                None => data.resize(r.n * 12, 0),
            }
            tints(&mut data, other.as_ref().or(w.as_ref()), r.n * 12);
            img.data = Some(data);
        }
    }
    // the material is touched only when the wash goes on or off or changes its
    // kind; a new year of the same measure is new texels and nothing more
    let Some(now) = mats.get(&sm.terrain).map(|m| m.extension.params) else { return };
    let base = match base_drawn {
        Base::Diorama => 0.0,
        Base::Faded => 1.0,
        Base::Paper => 2.0,
    };
    let contours = if band.is_some() { 1.0 } else { 0.0 };
    let want = match &w {
        // (2 for the Borders row's dashed boundaries, 1 for a view's own solid lines)
        Some(w) => (STRENGTH, w.soft, if borders { 2.0 } else if w.lines { 1.0 } else { 0.0 }, if built { 1.0 } else { 0.0 }, tint, base, contours),
        None => (0.0, now.overlay_soft, now.overlay_lines, 0.0, 1.0, base, contours),
    };
    if (now.overlay, now.overlay_soft, now.overlay_lines, now.overlay_built, now.overlay_tint, now.base, now.contours) != want {
        if let Some(mut m) = mats.get_mut(&sm.terrain) {
            let p = &mut m.extension.params;
            (p.overlay, p.overlay_soft, p.overlay_lines, p.overlay_built, p.overlay_tint, p.base, p.contours) = want;
        }
    }
    // the woods would hide the wash under their leaves, so on a map view the trees
    // stand aside; towns, works, roads and railways stay, being what the figures follow.
    // Nothing is hidden here: `show_trees` in main.rs reads the stack and settles what shows
    // of the trees together with the season, which used to put the leaves back
    // (the key is taken again: the ends' version may have moved while they were reckoned)
    ov.painted = Some(key(&ov));
    if ov.legends != legends {
        ov.legends = legends;
        ov.version += 1;
    }
}

/// A figure rounded down to one, two or five times a power of ten: the smaller discs' and lines'
/// of a legend.
pub fn round_down(v: f32) -> f32 {
    if !(v > 0.0) || !v.is_finite() {
        return 0.0;
    }
    let p = 10f32.powf(v.log10().floor());
    [5.0, 2.0, 1.0].into_iter().map(|m| m * p).find(|&x| x <= v * 1.0001).unwrap_or(p)
}

/// A good's discs and rings of a year, on one scale: the discs at the towns by their output, or
/// at the works and pits where the camera is near, and the rings at the towns by their use
/// (docs/designs/map-views.md, "A good's map"). Their figures are in the good's unit on the map (`good_unit`).
pub struct GoodMarks {
    pub g: usize,
    /// the greatest figure, rounded up: a disc or ring of it is `DISC_MAX` in radius, in the unit on the map
    pub hi: f32,
    pub discs: Vec<(usize, f32)>,
    pub spots: Vec<(usize, f32)>,
    pub uses: Vec<(usize, f32)>,
    /// the year's whole output and use, in the unit on the map, the towns making and using, and
    /// the works and pits drawn
    pub made: f32,
    pub used: f32,
    pub makers: usize,
    pub users: usize,
    pub works: usize,
    /// whether the rings are on
    pub show_used: bool,
}

impl GoodMarks {
    pub fn of(r: &Replay, k: usize, g: usize, show_made: bool, show_used: bool, near: bool) -> Option<GoodMarks> {
        if !show_made && !show_used || g >= r.header.goods.len() {
            return None;
        }
        let ng = r.header.goods.len();
        let (_, per) = measure::good_unit(r, g);
        let active = |t: usize| r.town_active.get(k * r.n_towns + t).is_some_and(|&a| a > 0);
        let towns = 0..r.n_towns.min(r.header.towns.len());
        let made: Vec<(usize, f32)> = towns.clone().filter(|&t| active(t)).filter_map(|t| r.holds.made(k, t, g, ng).filter(|v| v.is_finite() && *v > 0.0).map(|v| (t, v * per))).collect();
        let used: Vec<(usize, f32)> = towns.filter(|&t| active(t)).filter_map(|t| r.holds.used(k, t, g, ng).filter(|v| v.is_finite() && *v > 0.0).map(|v| (t, v * per))).collect();
        let spots: Vec<(usize, f32)> = if near && show_made { works_making(r, k, g).into_iter().map(|(c, v)| (c, v * per)).collect() } else { Vec::new() };
        let mut top = 0.0f32;
        // (near, the discs are the firms' and pits', on a scale of their own with the rings)
        if show_made {
            top = if spots.is_empty() { &made } else { &spots }.iter().map(|v| v.1).fold(top, f32::max);
        }
        if show_used {
            top = used.iter().map(|v| v.1).fold(top, f32::max);
        }
        let hi = round_up(top);
        let radius = |v: f32| (DISC_MAX * (v / hi.max(1e-9)).sqrt()).max(DISC_LEAST);
        let sized = |v: &[(usize, f32)]| v.iter().map(|&(t, q)| (t, radius(q))).collect::<Vec<_>>();
        Some(GoodMarks {
            g,
            hi,
            discs: if show_made && spots.is_empty() { sized(&made) } else { Vec::new() },
            spots: sized(&spots),
            uses: if show_used { sized(&used) } else { Vec::new() },
            made: made.iter().map(|v| v.1).sum(),
            used: used.iter().map(|v| v.1).sum(),
            makers: made.len(),
            users: used.len(),
            works: spots.len(),
            show_used,
        })
    }

    /// Three figures of the discs' scale, the greatest first, each with its radius in pixels.
    fn sizes(&self, r: &Replay) -> Vec<(f32, String)> {
        let (unit, _) = measure::good_unit(r, self.g);
        [self.hi, round_down(self.hi / 4.0), round_down(self.hi / 20.0)].into_iter().map(|v| ((DISC_MAX * (v / self.hi.max(1e-9)).sqrt()).max(DISC_LEAST), measure::with_unit(amount(v), unit))).collect()
    }

    /// The Towns row's legend: three nested discs with their figures.
    pub fn disc_legend(&self, r: &Replay, k: usize) -> Legend {
        let label = measure::good_label(r, self.g);
        let (unit, _) = measure::good_unit(r, self.g);
        let year = r.y0 + k as i32;
        let title = format!("Output \u{00b7} {unit} /yr \u{00b7} {year}");
        let mut note = if self.spots.is_empty() {
            format!("A disc at each town that made {label} in {year}, its area the town's output in the year. {} towns made {} in all.", self.makers, measure::with_unit(amount(self.made), unit))
        } else {
            format!("A disc at each firm and pit that made {label} in {year}, its area the output in the year. A town's output is shared among its firms by their capacity.")
        };
        // a year in which nobody made it has no disc to scale (21 December 2026: sulphuric acid, made
        // nowhere by 1899, had a key of "1 unit" beside no disc at all)
        if self.makers == 0 && self.spots.is_empty() {
            let note = format!("No {label} was made in the region in {year}.");
            return Legend { ends: "none made".to_string(), ..measure::no_scale(title, note) };
        }
        if self.show_used {
            note += " The rings of use are on the same scale.";
        }
        let shapes = self.sizes(r).into_iter().map(|(rad, w)| (Shape::Disc, rad, w)).collect();
        Legend { shapes, ends: format!("{} towns, {} works, widest {}", self.makers, self.works, amount(self.hi)), ..measure::no_scale(title, note) }
    }

    /// The Flows row's legend of the trade: three line widths, and the rings, nested where no
    /// discs show their scale.
    pub fn line_legend(&self, r: &Replay, k: usize, l: Legend, discs_shown: bool) -> Legend {
        let (unit, per) = measure::good_unit(r, self.g);
        let year = r.y0 + k as i32;
        let label = measure::good_label(r, self.g);
        let mut shapes = Vec::new();
        if let Some(hi) = crate::arcs::trade_hi(r, k, self.g) {
            let hi = hi * per;
            for v in [hi, round_down(hi / 2.0), round_down(hi / 10.0)] {
                shapes.push((Shape::Line, (crate::arcs::LINE_MAX * v / hi).max(crate::arcs::LINE_LEAST), measure::with_unit(amount(v), unit)));
            }
        }
        if discs_shown {
            // one ring says the rings share the discs' scale
            shapes.push((Shape::Ring, DISC_MAX * 0.5, "Use".to_string()));
        } else {
            shapes.extend(self.sizes(r).into_iter().map(|(rad, w)| (Shape::Ring, rad, w)));
        }
        let note = format!("{} A ring at each town that used {label}, its area what the town's households, firms and farms bought in the year. {} towns used {} in all.", l.note, self.users, measure::with_unit(amount(self.used), unit));
        Legend { title: format!("Trade \u{00b7} {unit} /yr \u{00b7} {year}"), note, shapes, ..l }
    }
}

/// The works and pits that made good `g` in year `k`, each square's with what it made, in the
/// good's own units: a town's output shared among its works of the good by their capacity, and a
/// pit's own raising.
pub fn works_making(r: &Replay, k: usize, g: usize) -> Vec<(usize, f32)> {
    let ng = r.header.goods.len();
    let mut by: std::collections::BTreeMap<usize, f32> = Default::default();
    // the works: each one's capacity, by its town
    let mut cap: Vec<(usize, usize, f32)> = Vec::new();
    for (f, firm) in r.header.firms.iter().enumerate() {
        if r.header.methods.get(firm.method).map(|m| m.out) != Some(g) {
            continue;
        }
        let (Some(&first), Some(&len), Some(&off)) = (r.firm_first.get(f), r.firm_len.get(f), r.firm_off.get(f)) else { continue };
        if (k as i32) < first || k as i32 >= first + len {
            continue;
        }
        let Some(&c) = r.firm_k.get(off.max(0) as usize + (k as i32 - first) as usize) else { continue };
        let Some(t) = market(r, k, firm.cell) else { continue };
        if c > 0.0 {
            cap.push((firm.cell, t, c));
        }
    }
    let mut town_cap: std::collections::BTreeMap<usize, f32> = Default::default();
    for &(_, t, c) in &cap {
        *town_cap.entry(t).or_default() += c;
    }
    for &(cell, t, c) in &cap {
        let made = r.holds.made(k, t, g, ng).unwrap_or(0.0).max(0.0);
        if made > 0.0 {
            *by.entry(cell).or_default() += made * c / town_cap[&t];
        }
    }
    // the pits, quarries and mines: their own raising
    let year = r.y0 + k as i32;
    for sector in r.holds.sectors.iter().filter(|s| s.good == g && s.digs) {
        for w in r.workings.get(k).into_iter().flatten().filter(|w| w.class == sector.class && w.opened > 0 && w.opened <= year && w.out > 0.0) {
            *by.entry(w.cell as usize).or_default() += w.out;
        }
    }
    by.into_iter().filter(|v| v.1 > 0.0).collect()
}

/// A figure rounded up to one, two or five times a power of ten: the widest disc's.
pub fn round_up(v: f32) -> f32 {
    if !(v > 0.0) || !v.is_finite() {
        return 1.0;
    }
    let p = 10f32.powf(v.log10().floor());
    [1.0, 2.0, 5.0, 10.0].into_iter().map(|m| m * p).find(|&x| x >= v * 0.9999).unwrap_or(10.0 * p)
}

/// The Contours row's lines: at the legend's round figures, and on an even
/// scale halfway between them too; each with its words.
fn contour_levels(m: M, sc: &Scale) -> (Vec<f32>, Vec<String>) {
    let ticks = ranges::ticks(sc.lo, sc.hi, sc.log);
    let mut levels = Vec::new();
    for (i, &t) in ticks.iter().enumerate() {
        if i > 0 && !sc.log {
            levels.push(0.5 * (ticks[i - 1] + t));
        }
        levels.push(t);
    }
    let words = levels.iter().map(|&v| (m.row().tick)(v)).collect();
    (levels, words)
}

/// The third band of the overlay's texture (terrain.wesl `contour_tap`): for
/// each square, where its figure lies among the contours' `levels`, 0 at the
/// first and 1 at each next, plus one, in sixteen bits of r and g, and in b
/// whether it has a figure. And where the contours' labels stand: along each
/// line, apart from the others and from the map's edge.
pub fn contour_band(r: &Replay, grid: &[f32], levels: &[f32], words: &[String]) -> (Vec<u8>, Vec<((f32, f32), String)>) {
    let mut cells = vec![0u8; r.n * 4];
    if levels.len() < 2 {
        return (cells, Vec::new());
    }
    let n = levels.len();
    let at = |v: f32| -> f32 {
        let i = levels.partition_point(|&l| l <= v).clamp(1, n - 1);
        let (a, b) = (levels[i - 1], levels[i]);
        (i - 1) as f32 + (v - a) / (b - a).max(1e-9)
    };
    // (a figure right on a level is put a little above it: a plateau at a round figure, as reach
    // often is, would otherwise be one line all over)
    let lift = |u: f32| if (u - u.round()).abs() < 0.02 { u.round() + 0.03 } else { u };
    let u: Vec<Option<f32>> = grid.iter().map(|&v| v.is_finite().then(|| lift(at(v)).clamp(-0.99, n as f32 - 0.01))).collect();
    for (c, u) in u.iter().enumerate() {
        if let Some(u) = u {
            let q = ((u + 1.0) * 256.0).round().clamp(0.0, 65535.0) as u16;
            cells[c * 4..c * 4 + 4].copy_from_slice(&[(q >> 8) as u8, q as u8, 255, 255]);
        }
    }
    // the labels: where a line crosses between two squares' middles, kept nine squares from any
    // other and three from the edge, at most four to a line
    let mut labels: Vec<((f32, f32), String)> = Vec::new();
    let mut per = vec![0usize; n];
    let (w, h) = (r.w, r.h);
    for y in 3..h.saturating_sub(3) {
        for x in 3..w.saturating_sub(4) {
            let (c, d) = (y * w + x, y * w + x + 1);
            let (Some(a), Some(b)) = (u[c], u[d]) else { continue };
            let (lo, hi) = (a.min(b), a.max(b));
            let Some(i) = (lo.floor() as i64 + 1..=hi.floor() as i64).find(|&i| i >= 0 && (i as usize) < n && (i as f32) > lo && (i as f32) <= hi) else { continue };
            let i = i as usize;
            let f = (i as f32 - a) / (b - a);
            let p = (x as f32 + 0.5 + f, y as f32 + 0.5);
            if per[i] >= 4 || labels.iter().any(|(q, _)| (q.0 - p.0).hypot(q.1 - p.1) < 9.0) {
                continue;
            }
            per[i] += 1;
            labels.push((p, words[i].clone()));
        }
    }
    (cells, labels)
}

/// An empty overlay texture, for the ground material to start with: a texel
/// a cell, the tints in its first band, how each lies in its second (`Lie`),
/// the Contours row's field in its third, and in its fourth and fifth the
/// compared year's tints and how they lie, for the swipe (swipe.rs); so five
/// times as tall as the map.
pub fn blank(r: &Replay) -> Image {
    let mut img = terrain::cell_image(r, vec![0; r.n * 4], TextureFormat::Rgba8Unorm);
    let size = bevy::render::render_resource::Extent3d { width: r.w as u32, height: BANDS * r.h as u32, depth_or_array_layers: 1 };
    img.texture_descriptor.size = size;
    img.data = Some(vec![0; r.n * 4 * BANDS as usize]);
    img
}

/// The bands of the overlay's texture (`blank`).
pub const BANDS: u32 = 5;

/// What the legend's Scale says.
pub const SCALE_SAYS: &str = "How the figures lie on the colours. By ratio, each step of colour is so many times the one before. Even, each step adds the same amount, so the largest stand out.";

fn scale_tip() -> crate::tips::Tip {
    let g = crate::words::glossary();
    crate::tips::Tip::new("Scale", crate::tips::TipBody { term: "Scale".to_string(), says: g.pieces(SCALE_SAYS, None), ..default() })
}

#[allow(clippy::too_many_arguments)]
/// The three questions the column asks first of the good in hand (the trail's): who makes it,
/// where it goes, what it costs, each a ready stack by its word (Stella, 20 December 2026: "you
/// have a good. What do you want to know? You want to know which cities produce that good. You
/// want to see the trade flows. You want to see how much does it cost.").
pub const GOOD_ASKS: [(&str, &str); 3] = [("makers", "Who makes it"), ("trade", "Where it goes"), ("costs", "What it costs")];

/// The column's other groups of views, by the ready stacks' words; every other stack is under
/// More views.
pub const GROUPS: [(&str, &[&str]); 2] = [
    ("The land", &["deposits", "rent", "reach", "workers", "areas", "traffic"]),
    ("The people", &["residents", "growth", "wages", "income", "density", "migration"]),
];

fn legend_card(
    mut commands: Commands,
    mut ov: ResMut<MapOverlay>,
    data: Res<Data>,
    font: Res<UiFont>,
    icons: Res<crate::icons::Icons>,
    search: Res<crate::search::Search>,
    sheet: Option<Res<crate::shots::Sheet>>,
    layout: Res<crate::layout::Layout>,
    cut: Res<crate::cut::Cut>,
    mut drawn: Local<(f32, u64, bool)>,
    mut card: Query<&mut Visibility, With<LegendCard>>,
    body: Query<(Entity, Option<&Children>), With<LegendBody>>,
) {
    let _frames = crate::frames::span(crate::frames::Sys::MapView);
    // the stacks kept, read once (and not in the standard shots, which are the same everywhere)
    if !ov.kept_read {
        ov.kept_read = true;
        if sheet.is_none() {
            ov.kept = read_kept();
        }
        ov.version += 1;
    }
    // the legend's figures are laid out to the column's width, which a narrower window narrows
    let card_w = (layout.rects.column.w - 2.0 * CARD_PAD).max(160.0);
    if ov.card == Some(ov.version) && *drawn == (card_w, search.version, cut.on) {
        return;
    }
    let (Ok(mut vis), Ok((e, children))) = (card.single_mut(), body.single()) else { return };
    // the standard shots are of the island: the map's column is left out of them while the map is plain, as the news is
    vis.set_if_neq(if sheet.is_some() && !ov.on() { Visibility::Hidden } else { Visibility::Inherited });
    ov.card = Some(ov.version);
    *drawn = (card_w, search.version, cut.on);
    if let Some(ch) = children {
        for c in ch.iter() {
            commands.entity(c).despawn();
        }
    }
    let f = font.0.clone();
    let accent = Color::srgb(0.55, 0.42, 0.30);
    let r = &data.r;
    let ready = ov.ready();
    let typed = search.of(crate::search::MAP).trim().to_string();
    let naming = search.focus == Some(crate::search::NAME);
    let rows_shown = ov.on() && ov.layers;
    // a good's parts on the map, where the stack is made of them alone
    let parts = stack::good_parts(&ov.stack);
    let held = ov.since_year.map(|y| r.y0 + y as i32);
    let compare = ov.compare.map(|y| r.y0 + y as i32);
    let grounds = grounds_held(r);
    let good_of = |m: M| match m.row().takes {
        Takes::Ground => KINDS.get(ov.deposit).map(|k| k.label.to_string()),
        Takes::Good => r.header.goods.get(ov.good).map(|g| g.label.clone()),
        Takes::Nothing => None,
    };
    commands.entity(e).with_children(|p| {
        // the head: Map, the list of stacks, and Plain map while a view is on
        // (the keys are told in the tooltips, which leaves the head its title and two buttons)
        p.spawn(Node { width: Val::Px(card_w), align_items: AlignItems::Center, column_gap: Val::Px(7.0), margin: UiRect::bottom(Val::Px(2.0)), ..default() }).with_children(|row| {
            row.spawn((Node { align_items: AlignItems::Center, column_gap: Val::Px(7.0), ..default() }, Interaction::default(), small_tip("Map", "M turns to the next view, Shift and M to the one before."))).with_children(|t| {
                t.spawn(crate::icons::icon(&icons.map, 17.0, INK));
                t.spawn(text(&f, "Map", 19.0, INK));
            });
            row.spawn(Node { flex_grow: 1.0, ..default() });
            // the cut through the land (cut.rs), lit while it is made
            let says = if cut.on { "C, or this, puts the land back." } else { "C, or this, cuts the land away along a line through the middle of the view, to show what lies under it and the pits at work." };
            chip_button(row, &f, "Cut", cut.on, accent, (crate::cut::CutButton, small_tip("Cut", says)));
            if ov.on() {
                ui::small_button(row, &f, "Plain map", StackChip(None));
            }
        });
        if cut.on {
            crate::cut::key(p, &f, r, card_w);
        }
        if ov.on() && !rows_shown {
            // the view shown: its name, its key, and Layers to change it row by row
            p.spawn(Node { width: Val::Px(card_w), align_items: AlignItems::Center, column_gap: Val::Px(6.0), margin: UiRect::top(Val::Px(2.0)), ..default() }).with_children(|row| {
                // (a good's map is named by its good: its parts are ticked in the list below)
                let name = match parts {
                    Some(_) => r.header.goods.get(ov.good).map_or(String::new(), |g| g.label.clone()),
                    None => ready.map_or_else(|| ov.kept.iter().find(|k| k.stack == ov.stack).map_or("Own".to_string(), |k| k.name.clone()), |i| READY[i].name.to_string()),
                };
                row.spawn((text(&f, &name, 15.0, INK), Node { flex_grow: 1.0, ..default() }));
                ui::small_button(row, &f, "Layers", LayersButton);
            });
            let main = [Row::Colour, Row::Flows, Row::Works, Row::Towns].into_iter().find_map(|row| ov.stack.get(row).zip(ov.legends[row as usize].as_ref()));
            if parts.is_some() {
                // a good's map: each form's key, the paint's, the lines', the discs', from the bottom
                p.spawn((Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(4.0), padding: UiRect::new(Val::Px(2.0), Val::Px(0.0), Val::Px(1.0), Val::Px(6.0)), ..default() }, Chosen)).with_children(|p| {
                    for row in [Row::Colour, Row::Flows, Row::Towns] {
                        let (Some(m), Some(l)) = (ov.stack.get(row), ov.legends[row as usize].as_ref()) else { continue };
                        legend_head(p, &f, l);
                        if row == Row::Colour {
                            legend_body(p, &f, m, l, card_w - 2.0, accent, ov.trend, held, compare, ov.sheet, "", true, false, &grounds);
                        } else {
                            legend_shapes(p, &f, l, card_w - 2.0);
                        }
                    }
                });
            } else if let Some((m, l)) = main {
                let chosen_good = good_of(m).unwrap_or_default();
                p.spawn((Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(5.0), padding: UiRect::new(Val::Px(2.0), Val::Px(0.0), Val::Px(1.0), Val::Px(6.0)), ..default() }, Chosen)).with_children(|p| {
                    // what the key counts and in which year: its title, its sentences in the tooltip
                    legend_head(p, &f, l);
                    legend_body(p, &f, m, l, card_w - 2.0, accent, ov.trend, held, compare, ov.sheet, &chosen_good, ov.stack.get(Row::Colour) == Some(m), false, &grounds);
                    legend_shapes(p, &f, l, card_w - 2.0);
                });
            }
        }
        if rows_shown {
            // the stack's name, and Keep, which names it and keeps it
            p.spawn(Node { width: Val::Px(card_w), align_items: AlignItems::Center, column_gap: Val::Px(6.0), ..default() }).with_children(|row| {
                let name = ready.map_or_else(|| ov.kept.iter().find(|k| k.stack == ov.stack).map_or("Own".to_string(), |k| k.name.clone()), |i| READY[i].name.to_string());
                row.spawn(text(&f, "Stack", 12.0, MUTED));
                row.spawn((text(&f, &name, 13.0, INK), Node { flex_grow: 1.0, ..default() }));
                if !naming {
                    ui::small_button(row, &f, "Keep", KeepButton);
                }
                ui::small_button(row, &f, "Done", LayersButton);
            });
            if naming {
                p.spawn(Node { margin: UiRect::vertical(Val::Px(2.0)), ..default() }).with_children(|row| {
                    crate::search::field(row, &f, crate::search::NAME, card_w, "Name of the stack", &search);
                });
            }
        }
        // the search over the measures, and while it holds words, its answers in place of the list
        let fits = rows_shown.then_some(ov.target);
        p.spawn(Node { margin: UiRect::vertical(Val::Px(3.0)), ..default() }).with_children(|row| {
            let hint = match fits {
                Some(row) => format!("Search {}", row_word(row).to_lowercase()),
                None => "Search a good or a view".to_string(),
            };
            crate::search::field(row, &f, crate::search::MAP, card_w, &hint, &search);
        });
        if !typed.is_empty() {
            let hits = search_hits(r, &typed, fits);
            if hits.is_empty() {
                p.spawn(text(&f, "No measure", 13.0, MUTED));
            }
            for h in hits {
                p.spawn((
                    Node { width: Val::Px(card_w), align_items: AlignItems::Center, padding: UiRect::axes(Val::Px(6.0), Val::Px(3.0)), border_radius: BorderRadius::all(Val::Px(8.0)), ..default() },
                    BackgroundColor(Color::NONE),
                    Interaction::default(),
                    FocusPolicy::Block,
                    ui::Hoverable,
                    ui::ClearAtRest,
                    h,
                ))
                .with_children(|row| {
                    row.spawn((text(&f, &hit_words(r, &h), 14.0, INK), TextLayout::default().with_no_wrap()));
                });
            }
            return;
        }
        if rows_shown {
            // the rows, from the top as they lie on the map, and the base under them
            for row in Row::ALL.into_iter().rev() {
                let m = ov.stack.get(row);
                if !M::all().any(|m| m.row().rows.contains(&row)) {
                    continue;
                }
                let line = p.spawn((Node { width: Val::Px(card_w), align_items: AlignItems::Center, column_gap: Val::Px(7.0), padding: UiRect::axes(Val::Px(2.0), Val::Px(1.0)), ..default() },)).id();
                let on = m.is_some();
                let chosen = rows_shown && ov.target == row;
                p.commands().entity(line).with_children(|line| {
                    // the box that turns it on and off
                    line.spawn((
                        Node { width: Val::Px(13.0), height: Val::Px(13.0), border: UiRect::all(Val::Px(2.0)), border_radius: BorderRadius::all(Val::Px(3.0)), ..default() },
                        BackgroundColor(if on { accent } else { Color::NONE }),
                        BorderColor::all(if on { accent } else { MUTED }),
                        Interaction::default(),
                        FocusPolicy::Block,
                        RowToggle(row),
                    ));
                    line.spawn((text(&f, row_word(row), 12.5, MUTED), Node { width: Val::Px(66.0), ..default() }));
                    // its measure, which a press makes the row the search fills
                    let words = m.map_or("none".to_string(), |m| match good_of(m) {
                        Some(g) => format!("{} \u{00b7} {}", m.row().term, g.to_lowercase()),
                        None => m.row().term.to_string(),
                    });
                    line.spawn((
                        Node { flex_grow: 1.0, padding: UiRect::axes(Val::Px(5.0), Val::Px(1.0)), border_radius: BorderRadius::all(Val::Px(6.0)), ..default() },
                        BackgroundColor(if chosen { ui::PAPER_2 } else { Color::NONE }),
                        Interaction::default(),
                        FocusPolicy::Block,
                        ui::Hoverable,
                        RowPick(row),
                    ))
                    .with_children(|b| {
                        let mut t = b.spawn((text(&f, &words, 13.5, if on { INK } else { MUTED }), TextLayout::default().with_no_wrap()));
                        if let Some(l) = ov.legends[row as usize].as_ref().filter(|l| !l.note.is_empty()) {
                            t.insert(crate::tips::Tip::new(&l.title, crate::tips::TipBody { term: l.title.clone(), says: crate::words::glossary().pieces(&l.note, None), ..default() }));
                        }
                    });
                });
                let (Some(m), Some(l)) = (m, ov.legends[row as usize].as_ref()) else { continue };
                // under the row, what its marks stand for
                match row {
                    Row::Colour | Row::Flows => {
                        let chosen_good = good_of(m).unwrap_or_default();
                        let mut b = p.spawn(Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(5.0), padding: UiRect::new(Val::Px(22.0), Val::Px(0.0), Val::Px(1.0), Val::Px(6.0)), ..default() });
                        if row == Row::Colour {
                            b.insert(Chosen);
                        }
                        b.with_children(|p| {
                            legend_body(p, &f, m, l, card_w - 22.0, accent, if row == Row::Colour { ov.trend } else { None }, held, compare, ov.sheet, &chosen_good, row == Row::Colour, true, &grounds);
                            legend_shapes(p, &f, l, card_w - 22.0);
                        });
                    }
                    Row::Contours if !l.low.is_empty() => {
                        p.spawn((text(&f, &l.low, 12.0, MUTED), Node { margin: UiRect::new(Val::Px(22.0), Val::Px(0.0), Val::Px(0.0), Val::Px(4.0)), ..default() }));
                    }
                    Row::Works => {
                        // two symbols, as large as the figures they stand for
                        p.spawn(Node { align_items: AlignItems::Center, column_gap: Val::Px(6.0), margin: UiRect::new(Val::Px(22.0), Val::Px(0.0), Val::Px(1.0), Val::Px(5.0)), ..default() }).with_children(|row| {
                            for (half, words) in &l.ticks {
                                let d = 2.0 * half * 0.8;
                                row.spawn((Node { width: Val::Px(d), height: Val::Px(d), border: UiRect::all(Val::Px(1.0)), ..default() }, BackgroundColor(Color::srgb(0.55, 0.42, 0.30)), BorderColor::all(INK)));
                                row.spawn((text(&f, words, 12.0, INK), Node { margin: UiRect::right(Val::Px(6.0)), ..default() }));
                            }
                        });
                    }
                    Row::Towns if !l.shapes.is_empty() => {
                        p.spawn(Node { flex_direction: FlexDirection::Column, margin: UiRect::new(Val::Px(22.0), Val::Px(0.0), Val::Px(1.0), Val::Px(5.0)), ..default() }).with_children(|p| legend_shapes(p, &f, l, card_w - 22.0));
                    }
                    Row::Towns => {
                        // two discs, as large as the figures they stand for
                        p.spawn(Node { align_items: AlignItems::Center, column_gap: Val::Px(6.0), margin: UiRect::new(Val::Px(22.0), Val::Px(0.0), Val::Px(1.0), Val::Px(5.0)), ..default() }).with_children(|row| {
                            for (radius, words) in &l.ticks {
                                let d = 2.0 * radius * 0.6;
                                row.spawn((Node { width: Val::Px(d), height: Val::Px(d), border: UiRect::all(Val::Px(1.5)), border_radius: BorderRadius::all(Val::Px(d / 2.0)), ..default() }, BackgroundColor(Color::WHITE), BorderColor::all(INK)));
                                row.spawn((text(&f, words, 12.0, INK), Node { margin: UiRect::right(Val::Px(6.0)), ..default() }));
                            }
                        });
                    }
                    _ => {}
                }
            }
            // the base: the diorama, faded, or paper
            p.spawn(Node { align_items: AlignItems::Center, column_gap: Val::Px(5.0), margin: UiRect::top(Val::Px(3.0)), ..default() }).with_children(|row| {
                row.spawn((text(&f, "Base", 12.5, MUTED), Node { width: Val::Px(66.0 + 20.0), ..default() }));
                for (b, word) in [(Base::Diorama, "Diorama"), (Base::Faded, "Faded"), (Base::Paper, "Paper")] {
                    chip_button(row, &f, word, ov.stack.base == b, accent, BaseChip(b));
                }
            });
            return;
        }
        // the views: three questions of the good in hand, the land, the people, the rest folded
        // under More views; then those the player kept
        let good = r.header.goods.get(ov.good).map_or(String::new(), |g| g.label.clone());
        let head = |p: &mut bevy::ecs::hierarchy::ChildSpawnerCommands, words: &str| {
            p.spawn((text(&f, words, 12.0, MUTED), Node { margin: UiRect::new(Val::Px(6.0), Val::Px(0.0), Val::Px(5.0), Val::Px(1.0)), ..default() }));
        };
        let mut listed = vec![false; READY.len()];
        // (a good's stacks are its parts' boxes, not rows of the list)
        for word in GOOD_ASKS.iter().map(|a| a.0).chain(["good"]) {
            if let Some(j) = stack::ready(word) {
                listed[j] = true;
            }
        }
        let mut item = |p: &mut bevy::ecs::hierarchy::ChildSpawnerCommands, word: &str, name: &str| {
            if let Some(i) = stack::ready(word) {
                listed[i] = true;
                list_row(p, &f, card_w, accent, ov.on() && Some(i) == ready, name, StackChip(Some(i)));
            }
        };
        p.spawn(Node { width: Val::Px(card_w), align_items: AlignItems::Center, column_gap: Val::Px(8.0), margin: UiRect::new(Val::Px(6.0), Val::Px(0.0), Val::Px(5.0), Val::Px(2.0)), ..default() }).with_children(|row| {
            row.spawn(text(&f, "A good", 12.0, MUTED));
            if !good.is_empty() {
                good_button(row, &f, &good);
            }
        });
        // the good's three questions: boxes, each a form on the map that can be on with the others
        for (i, (_, name)) in GOOD_ASKS.iter().enumerate() {
            part_row(p, &f, card_w, accent, ov.on() && parts.is_some_and(|x| x[i]), name, GoodPart(i));
        }
        for (title, words) in GROUPS {
            head(p, title);
            for word in words {
                let name = stack::ready(word).map_or("", |i| READY[i].name);
                item(p, word, name);
            }
        }
        let shown_more = ov.more || ready.is_some_and(|i| !listed[i]);
        p.spawn((
            Node { width: Val::Px(card_w), align_items: AlignItems::Center, column_gap: Val::Px(6.0), padding: UiRect::axes(Val::Px(6.0), Val::Px(3.0)), margin: UiRect::top(Val::Px(4.0)), border_radius: BorderRadius::all(Val::Px(8.0)), ..default() },
            BackgroundColor(Color::NONE),
            Interaction::default(),
            FocusPolicy::Block,
            ui::Hoverable,
            ui::ClearAtRest,
            MoreViews,
        ))
        .with_children(|row| {
            row.spawn(text(&f, if shown_more { "Fewer views" } else { "More views" }, 13.0, MUTED));
        });
        if shown_more {
            for i in 0..READY.len() {
                if !listed[i] {
                    list_row(p, &f, card_w, accent, ov.on() && Some(i) == ready, READY[i].name, StackChip(Some(i)));
                }
            }
        }
        if !ov.kept.is_empty() {
            p.spawn((text(&f, "Kept", 12.0, MUTED), Node { margin: UiRect::new(Val::Px(6.0), Val::Px(0.0), Val::Px(4.0), Val::Px(1.0)), ..default() }));
            for (i, k) in ov.kept.iter().enumerate() {
                let on = ov.on() && ready.is_none() && k.stack == ov.stack;
                list_row(p, &f, card_w, accent, on, &k.name, KeptChip(i));
            }
        }
    });
}

/// The base under the rows, on the scenery: faded pales what is built and the ways toward the
/// paper; paper hides the houses, works, smoke, yards and lanes, leaving the ground's relief with
/// its water, roads, railways and canals (the trees stand aside on any map view: canopy.rs
/// `trees_aside`). Done on two materials and the entities that draw four of the year's meshes,
/// and only when the base changes or those entities do (a game hands its meshes over in pieces).
fn base_scenery(
    ov: Res<MapOverlay>,
    mats: Option<Res<crate::year::Materials>>,
    handles: Option<Res<crate::Handles>>,
    mut built: ResMut<Assets<crate::built::BuiltMaterial>>,
    mut last: Local<Option<(Base, usize)>>,
    mut q: Query<&mut Visibility>,
) {
    let (Some(mats), Some(handles)) = (mats, handles) else { return };
    let base = if ov.on() { ov.base() } else { Base::Diorama };
    let list = crate::year::list(crate::year::MESHES);
    let hidden: Vec<usize> = (0..list.len()).filter(|&i| ["houses", "works", "smoke", "yards and lanes"].contains(&crate::year::MESHES[list[i].row].name)).collect();
    let drawers = &handles.drawers.0;
    let count = hidden.iter().map(|&i| drawers.get(i).map_or(0, Vec::len)).sum();
    if *last == Some((base, count)) {
        return;
    }
    let was = last.map(|l| l.0);
    *last = Some((base, count));
    if was != Some(base) {
        // the paper, linear, as the ground's shader has it (terrain.wesl `BASE_PAPER`)
        let paper = Vec3::new(0.914, 0.882, 0.816);
        for (h, w) in [(&mats.built, 0.55), (&mats.flat, 0.4)] {
            let fade = if base == Base::Faded { w } else { 0.0 };
            if let Some(mut m) = built.get_mut(h) {
                m.extension.params.fade = paper.extend(fade);
            }
        }
    }
    let vis = if base == Base::Paper { Visibility::Hidden } else { Visibility::Inherited };
    for &i in &hidden {
        for &e in drawers.get(i).into_iter().flatten() {
            if let Ok(mut v) = q.get_mut(e) {
                v.set_if_neq(vis);
            }
        }
    }
}

/// A row's word on the column.
pub fn row_word(row: Row) -> &'static str {
    match row {
        Row::Colour => "Colour",
        Row::Contours => "Contours",
        Row::Borders => "Borders",
        Row::Flows => "Flows",
        Row::Works => "Works",
        Row::Towns => "Towns",
        Row::Labels => "Labels",
    }
}

/// One of a good's three questions on the column's list: a box, ticked where its form is on the
/// map, and its name.
fn part_row<C: Component>(p: &mut bevy::ecs::hierarchy::ChildSpawnerCommands, f: &Handle<Font>, card_w: f32, accent: Color, on: bool, name: &str, marker: C) {
    let mut row = p.spawn((
        Node { width: Val::Px(card_w), align_items: AlignItems::Center, column_gap: Val::Px(8.0), padding: UiRect::axes(Val::Px(6.0), Val::Px(2.0)), border_radius: BorderRadius::all(Val::Px(8.0)), ..default() },
        BackgroundColor(Color::NONE),
        Interaction::default(),
        FocusPolicy::Block,
        ui::Hoverable,
        ui::ClearAtRest,
        marker,
    ));
    row.with_children(|row| {
        row.spawn((
            Node { width: Val::Px(12.0), height: Val::Px(12.0), border: UiRect::all(Val::Px(2.0)), border_radius: BorderRadius::all(Val::Px(3.0)), ..default() },
            BackgroundColor(if on { accent } else { Color::NONE }),
            BorderColor::all(if on { accent } else { MUTED }),
        ));
        row.spawn((text(f, name, 14.0, INK), Node { flex_shrink: 1.0, ..default() }));
    });
}

/// A key's head: its title, what it counts and the year, with its sentences in the tooltip.
fn legend_head(p: &mut bevy::ecs::hierarchy::ChildSpawnerCommands, f: &Handle<Font>, l: &Legend) {
    if l.title.is_empty() {
        return;
    }
    let tip = crate::tips::Tip::new(&l.title, crate::tips::TipBody { term: l.title.clone(), says: crate::words::glossary().pieces(&l.note, None), ..default() });
    p.spawn((text(f, &l.title, 12.0, MUTED), Interaction::default(), tip, Node { margin: UiRect::top(Val::Px(3.0)), ..default() }));
}

/// A legend's marks at their sizes on the map (`Legend::shapes`): the discs and rings nested,
/// each figure on a short line from its top; the lines one over another, each beside its figure.
fn legend_shapes(p: &mut bevy::ecs::hierarchy::ChildSpawnerCommands, f: &Handle<Font>, l: &Legend, card_w: f32) {
    legend_marks(p, f, l, card_w);
    legend_ways(p, f, l, card_w);
}

fn legend_marks(p: &mut bevy::ecs::hierarchy::ChildSpawnerCommands, f: &Handle<Font>, l: &Legend, card_w: f32) {
    let is_line = |s: &&(Shape, f32, String)| matches!(s.0, Shape::Line | Shape::Moves);
    let round: Vec<&(Shape, f32, String)> = l.shapes.iter().filter(|s| !is_line(s)).collect();
    let lines: Vec<&(Shape, f32, String)> = l.shapes.iter().filter(is_line).collect();
    if !lines.is_empty() {
        p.spawn(Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(3.0), margin: UiRect::vertical(Val::Px(2.0)), ..default() }).with_children(|col| {
            for (shape, w, words) in &lines {
                col.spawn(Node { align_items: AlignItems::Center, column_gap: Val::Px(8.0), height: Val::Px(w.max(14.0)), ..default() }).with_children(|row| {
                    // tapered as on the map: full width where it leaves, a fifth where it arrives
                    row.spawn(Node { width: Val::Px(LEGEND_LINE), height: Val::Px(*w), ..default() }).with_children(|bar| {
                        bar.spawn((Node { width: Val::Percent(100.0), height: Val::Percent(100.0), border_radius: BorderRadius::all(Val::Px(w / 2.0)), ..default() }, BackgroundColor(line_ink(*shape))));
                    });
                    row.spawn((text(f, words, 12.0, INK), TextLayout::default().with_no_wrap()));
                });
            }
        });
    }
    if round.len() == 1 {
        // one ring alone: the rings lie on the discs' scale
        let (shape, rad, words) = round[0];
        p.spawn(Node { align_items: AlignItems::Center, column_gap: Val::Px(8.0), margin: UiRect::vertical(Val::Px(2.0)), ..default() }).with_children(|row| {
            row.spawn(circle(*shape, *rad));
            row.spawn((text(f, words, 12.0, INK), TextLayout::default().with_no_wrap()));
        });
    } else if !round.is_empty() {
        let big = round.iter().map(|s| s.1).fold(0.0f32, f32::max);
        let (w, h) = ((card_w - 4.0).max(2.0 * big + 80.0), 2.0 * big + 2.0);
        p.spawn(Node { width: Val::Px(w), height: Val::Px(h), margin: UiRect::vertical(Val::Px(3.0)), ..default() }).with_children(|b| {
            let mut last_top = f32::MIN;
            for (shape, rad, words) in &round {
                let top = h - 1.0 - 2.0 * rad;
                let (mut node, bg, edge) = circle(*shape, *rad);
                (node.position_type, node.left, node.top) = (PositionType::Absolute, Val::Px(big - rad), Val::Px(top));
                b.spawn((node, bg, edge));
                // a fine line from the circle's top to its figure (a figure that would touch the
                // one above it is left out; its circle stays)
                let y = top.max(last_top + 13.0);
                if y > h - 8.0 {
                    continue;
                }
                last_top = y;
                b.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(big), top: Val::Px(top), width: Val::Px(big + 10.0), height: Val::Px(1.0), ..default() }, BackgroundColor(INK.with_alpha(0.45))));
                b.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(2.0 * big + 14.0), top: Val::Px(y - 7.0), ..default() },)).with_children(|t| {
                    t.spawn((text(f, words, 12.0, INK), TextLayout::default().with_no_wrap()));
                });
            }
        });
    }
}

/// Why people went: what draws them, and that figure at the two ends of each of the largest arcs.
fn legend_ways(p: &mut bevy::ecs::hierarchy::ChildSpawnerCommands, f: &Handle<Font>, l: &Legend, card_w: f32) {
    let (term, ways) = &l.ways;
    if ways.is_empty() {
        return;
    }
    p.spawn(Node { flex_direction: FlexDirection::Column, width: Val::Px(card_w), row_gap: Val::Px(1.0), margin: UiRect::vertical(Val::Px(2.0)), ..default() }).with_children(|col| {
        let row = |col: &mut bevy::ecs::hierarchy::ChildSpawnerCommands, a: &str, b: &str, ink: Color| {
            col.spawn(Node { justify_content: JustifyContent::SpaceBetween, column_gap: Val::Px(8.0), ..default() }).with_children(|row| {
                row.spawn((text(f, a, 12.0, ink), TextLayout::default().with_no_wrap(), Node { flex_shrink: 1.0, overflow: Overflow::clip_x(), ..default() }));
                row.spawn((text(f, b, 12.0, ink), TextLayout::default().with_no_wrap(), Node { flex_shrink: 0.0, ..default() }));
            });
        };
        row(col, "Largest moves", term, MUTED);
        for (towns, figures) in ways {
            row(col, towns, figures, INK);
        }
    });
}

/// How long a line of the legend is drawn, in pixels.
const LEGEND_LINE: f32 = 44.0;

/// The lines' ink on the legend, as the map draws them over the paper: the trade's, or the people's.
fn line_ink(shape: Shape) -> Color {
    let i = if shape == Shape::Moves { crate::arcs::PEOPLE_INK } else { crate::arcs::INK };
    Color::srgba(i[0], i[1], i[2], i[3])
}

/// A disc or a ring of the legend, of this radius in pixels.
fn circle(shape: Shape, rad: f32) -> (Node, BackgroundColor, BorderColor) {
    let d = 2.0 * rad;
    match shape {
        Shape::Ring => (Node { width: Val::Px(d), height: Val::Px(d), border: UiRect::all(Val::Px(crate::marks::USE_RING)), border_radius: BorderRadius::all(Val::Px(rad)), ..default() }, BackgroundColor(Color::NONE), BorderColor::all(crate::marks::USE_INK)),
        _ => (Node { width: Val::Px(d), height: Val::Px(d), border: UiRect::all(Val::Px(1.5)), border_radius: BorderRadius::all(Val::Px(rad)), ..default() }, BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.78)), BorderColor::all(INK.with_alpha(0.85))),
    }
}

/// A stack on the column's list: a dot, lit where it is the one shown, and its name.
fn list_row<C: Component>(p: &mut bevy::ecs::hierarchy::ChildSpawnerCommands, f: &Handle<Font>, card_w: f32, accent: Color, on: bool, name: &str, marker: C) {
    let mut row = p.spawn((
        Node { width: Val::Px(card_w), align_items: AlignItems::Center, column_gap: Val::Px(8.0), padding: UiRect::axes(Val::Px(6.0), Val::Px(2.0)), border_radius: BorderRadius::all(Val::Px(8.0)), ..default() },
        BackgroundColor(if on { ui::PAPER_2 } else { Color::NONE }),
        Interaction::default(),
        FocusPolicy::Block,
        marker,
    ));
    if on {
        row.insert(Chosen);
    } else {
        row.insert((ui::Hoverable, ui::ClearAtRest));
    }
    row.with_children(|row| {
        row.spawn((
            Node { width: Val::Px(12.0), height: Val::Px(12.0), border: UiRect::all(Val::Px(2.0)), border_radius: BorderRadius::all(Val::Px(6.0)), ..default() },
            BackgroundColor(if on { accent } else { Color::NONE }),
            BorderColor::all(if on { accent } else { MUTED }),
        ));
        row.spawn((text(f, name, 14.0, INK), Node { flex_shrink: 1.0, ..default() }));
    });
}

/// Under the view shown: its scale, the words of its tints, the movers, and
/// the chips for how its colours are taken and which good it maps.
#[allow(clippy::too_many_arguments)]
fn legend_body(p: &mut bevy::ecs::hierarchy::ChildSpawnerCommands, f: &Handle<Font>, kind: M, l: &Legend, card_w: f32, accent: Color, trend_on: Option<Since>, held: Option<i32>, compare: Option<i32>, sheet: bool, chosen: &str, colour: bool, options: bool, grounds: &[usize]) {
    if kind.row().takes == Takes::Good && options {
        // which good, where the rows are laid out (the list that names it otherwise is put away)
        p.spawn(Node { align_items: AlignItems::Center, column_gap: Val::Px(6.0), ..default() }).with_children(|row| {
            row.spawn(text(f, "Good", 12.0, MUTED));
            good_button(row, f, chosen);
        });
    }
    if kind.row().takes == Takes::Ground {
        // which kind of ground: each kind the region holds a chip, in three groups, the one mapped
        // lit (in place of a step back and a step on: Stella, 20 December 2026, "back and next when
        // we have 300 goods ain't gonna work"); G and Shift and G still step
        let crops = crops_from();
        for (head, part) in [("Land", 0..7), ("Mines", 7..crops), ("Crops", crops..KINDS.len())] {
            let these: Vec<usize> = grounds.iter().copied().filter(|i| part.contains(i)).collect();
            if these.is_empty() {
                continue;
            }
            p.spawn(Node { width: Val::Px(card_w), flex_wrap: FlexWrap::Wrap, align_items: AlignItems::Center, column_gap: Val::Px(4.0), row_gap: Val::Px(3.0), ..default() }).with_children(|row| {
                row.spawn((text(f, head, 12.0, MUTED), Node { margin: UiRect::right(Val::Px(2.0)), ..default() }));
                for i in these {
                    let label = KINDS[i].label;
                    chip_button(row, f, label, label == chosen, accent, GroundChip(i));
                }
            });
        }
    }
    if !l.ramp.is_empty() {
        // the scale: the tints as they lie on the map, a fine mark at each round figure,
        // the figures under their marks, and what the two ends stand for
        p.spawn(Node { width: Val::Px(card_w), height: Val::Px(12.0), margin: UiRect::top(Val::Px(2.0)), border_radius: BorderRadius::all(Val::Px(6.0)), overflow: Overflow::clip(), ..default() }).with_children(|bar| {
            for c in &l.ramp {
                bar.spawn((Node { flex_grow: 1.0, ..default() }, BackgroundColor(Color::srgb_u8(c[0], c[1], c[2]))));
            }
            for (at, _) in &l.ticks {
                bar.spawn((Node { position_type: PositionType::Absolute, left: Val::Px((at * card_w - 0.5).clamp(0.0, card_w - 1.0)), top: Val::Px(0.0), width: Val::Px(1.0), height: Val::Px(12.0), ..default() }, BackgroundColor(INK.with_alpha(0.45))));
            }
        });
        p.spawn(Node { width: Val::Px(card_w), height: Val::Px(15.0), ..default() }).with_children(|row| {
            // (a figure that would touch the one before it is left out: its mark stays on the bar)
            let mut right = f32::MIN;
            for (at, words) in &l.ticks {
                // the words centred on their mark, kept inside the card (about 6.5 px a letter)
                let w = 6.5 * words.chars().count() as f32 + 4.0;
                let left = (at * card_w - w / 2.0).clamp(0.0, (card_w - w).max(0.0));
                if left < right + 4.0 {
                    continue;
                }
                right = left + w;
                row.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(left), width: Val::Px(w), justify_content: JustifyContent::Center, ..default() },)).with_children(|t| {
                    t.spawn((text(f, words, 12.0, INK), TextLayout::default().with_no_wrap()));
                });
            }
        });
        p.spawn(Node { width: Val::Px(card_w), justify_content: JustifyContent::SpaceBetween, ..default() }).with_children(|ends| {
            ends.spawn(text(f, &l.low, 11.5, MUTED));
            // the unit the figures are read in, between the ends (a trend's figures carry their own)
            let unit = if trend_on.is_none() { measure::unit_words(kind) } else { "" };
            if !unit.is_empty() {
                ends.spawn(text(f, unit, 11.5, INK));
            }
            ends.spawn(text(f, &l.high, 11.5, MUTED));
        });
    }
    if !l.keys.is_empty() {
        // the tints that stand for a word: a swatch and its word each
        p.spawn(Node { align_items: AlignItems::Center, column_gap: Val::Px(6.0), row_gap: Val::Px(3.0), flex_wrap: FlexWrap::Wrap, width: Val::Px(card_w), ..default() }).with_children(|row| {
            for (c, words) in &l.keys {
                row.spawn((Node { width: Val::Px(14.0), height: Val::Px(10.0), border_radius: BorderRadius::all(Val::Px(3.0)), ..default() }, BackgroundColor(Color::srgb_u8(c[0], c[1], c[2]))));
                row.spawn((text(f, words, 12.0, INK), Node { margin: UiRect::right(Val::Px(8.0)), ..default() }));
            }
        });
    }
    if !l.missing.is_empty() {
        // the grounds the region lacks: each a term, its tooltip the goods it stops
        p.spawn(Node { width: Val::Px(card_w), flex_wrap: FlexWrap::Wrap, align_items: AlignItems::Center, column_gap: Val::Px(6.0), row_gap: Val::Px(2.0), margin: UiRect::top(Val::Px(2.0)), ..default() }).with_children(|row| {
            row.spawn(text(f, "Missing", 12.0, MUTED));
            for (ground, stops) in &l.missing {
                let term = ground.chars().next().map_or(String::new(), |c| c.to_uppercase().chain(ground.chars().skip(1)).collect());
                let says = format!("The region holds no {ground} within a working's reach, so it goes without {}.", stops.join(", ").to_lowercase());
                // (its value the count the new game's card summed, start_page/can_make.rs)
                let body = crate::tips::TipBody { term: term.clone(), value: Some(crate::clock::count(stops.len(), "good")), says: crate::words::plain(says), small: true, ..default() };
                row.spawn((text(f, &term, 12.5, INK), Interaction::default(), crate::tips::Tip::new(format!("missing {ground}"), body)));
            }
        });
    }
    if let Some((rising, falling)) = &l.movers {
        // the movers: two columns of three towns, each row taking the camera there
        let floor = ui::thousands(trend::FLOOR_PEOPLE);
        let tip = crate::tips::Tip::new("Movers", crate::tips::TipBody { term: "Movers".into(), says: crate::words::glossary().pieces(&format!("Towns of {floor} people or more at the start; a click takes you there."), None), ..default() });
        p.spawn((Node { width: Val::Px(card_w), column_gap: Val::Px(10.0), margin: UiRect::top(Val::Px(2.0)), ..default() }, tip)).with_children(|cols| {
            for (head, list, ink) in [("Rising", rising, rgb(RISE[4])), ("Falling", falling, rgb(FALL[4]))] {
                cols.spawn(Node { flex_direction: FlexDirection::Column, flex_grow: 1.0, flex_basis: Val::Px(0.0), row_gap: Val::Px(1.0), ..default() }).with_children(|col| {
                    col.spawn(text(f, head, 12.0, MUTED));
                    if list.is_empty() {
                        col.spawn(text(f, "none", 12.5, MUTED));
                    }
                    for m in list {
                        col.spawn((
                            Node { justify_content: JustifyContent::SpaceBetween, column_gap: Val::Px(4.0), padding: UiRect::axes(Val::Px(4.0), Val::Px(1.0)), border_radius: BorderRadius::all(Val::Px(5.0)), ..default() },
                            BackgroundColor(Color::NONE),
                            Interaction::default(),
                            FocusPolicy::Block,
                            MoverRow(m.town),
                        ))
                        .with_children(|row| {
                            row.spawn((text(f, &m.name, 12.5, INK), TextLayout::default().with_no_wrap(), Node { flex_shrink: 1.0, overflow: Overflow::clip_x(), ..default() }));
                            row.spawn((text(f, &change_words(kind, trend_on.is_some_and(|t| t.own), m.rate).trim_end_matches(" a year").to_string(), 12.5, Color::srgb_u8(ink[0], ink[1], ink[2])), TextLayout::default().with_no_wrap()));
                        });
                    }
                });
            }
        });
    }
    if kind.row().takes == Takes::Ground && colour {
        // in a game, the ground's brush (sandbox.rs draws it here)
        p.spawn((Node { flex_direction: FlexDirection::Column, ..default() }, crate::sandbox::BrushSlot));
    }
    if !options {
        return;
    }
    if let Some(range) = l.range {
        // how the ends are taken: three small chips, the one in use lit
        p.spawn(Node { align_items: AlignItems::Center, column_gap: Val::Px(5.0), row_gap: Val::Px(4.0), flex_wrap: FlexWrap::Wrap, ..default() }).with_children(|row| {
            row.spawn(text(f, "Colours", 12.0, MUTED));
            for r in Range::ALL {
                chip_button(row, f, r.chip(), r == range, accent, RangeChip(kind, r));
            }
        });
    }
    if let Some(ratio) = l.ratio {
        // how the figures lie on the tints, on the four views that lie by ratio as they come
        p.spawn(Node { align_items: AlignItems::Center, column_gap: Val::Px(5.0), ..default() }).with_children(|row| {
            row.spawn((text(f, "Scale", 12.0, MUTED), scale_tip()));
            chip_button(row, f, "By ratio", ratio, accent, ScaleChip(kind, false));
            chip_button(row, f, "Even", !ratio, accent, ScaleChip(kind, true));
        });
    }
    if trend::trends(kind) && colour {
        // the change: off, over 5, 10 or 30 years back from the clock, or since the year held
        let tip = crate::tips::Tip::new("Change", crate::tips::TipBody { term: "Change".into(), says: crate::words::glossary().pieces("The colours show how the figure changed: over the last 5, 10 or 30 years, moving with the clock, or since a year held. Shift and a click on the timeline holds a year.", None), ..default() });
        p.spawn((Node { align_items: AlignItems::Center, column_gap: Val::Px(5.0), row_gap: Val::Px(4.0), flex_wrap: FlexWrap::Wrap, ..default() }, Interaction::default(), tip)).with_children(|row| {
            row.spawn(text(f, "Change", 12.0, MUTED));
            let span = trend_on.and_then(|t| t.span());
            chip_button(row, f, "Off", trend_on.is_none(), accent, TrendChip(None));
            for s in Span::ALL {
                chip_button(row, f, s.chip(), span == Some(s), accent, TrendChip(Some(s)));
            }
            if let Some(y) = held {
                chip_button(row, f, &format!("Since {y}"), trend_on.is_some_and(|t| t.span().is_none()), accent, SinceChip);
                ui::small_button(row, f, "\u{00d7}", SinceOff);
            }
        });
        if trend_on.is_none() && l.range.is_some() {
            // the year compared across a swipe, and the sheet of years side by side
            let tip = crate::tips::Tip::new("Compare", crate::tips::TipBody { term: "Compare".into(), says: crate::words::glossary().pieces("A line across the map with another year's colours on its left, on one scale with the clock's year: drag it. The year held, or thirty years back. The sheet shows twelve years side by side.", None), ..default() });
            p.spawn((Node { align_items: AlignItems::Center, column_gap: Val::Px(5.0), row_gap: Val::Px(4.0), flex_wrap: FlexWrap::Wrap, ..default() }, Interaction::default(), tip)).with_children(|row| {
                row.spawn(text(f, "Compare", 12.0, MUTED));
                chip_button(row, f, "Off", compare.is_none(), accent, CompareChip(false));
                let with = compare.or(held).map_or("30 years back".to_string(), |y| format!("With {y}"));
                chip_button(row, f, &with, compare.is_some(), accent, CompareChip(true));
                chip_button(row, f, "Sheet", sheet, accent, SheetChip);
            });
        }
        if let Some(t) = trend_on {
            // in per cent a year, or in the measure's own unit
            let unit = if kind.row().money { "\u{00a3}" } else if kind.row().unit.trim().is_empty() { "Own unit" } else { kind.row().unit.trim() };
            p.spawn(Node { align_items: AlignItems::Center, column_gap: Val::Px(5.0), ..default() }).with_children(|row| {
                row.spawn(text(f, "In", 12.0, MUTED));
                chip_button(row, f, "% a year", !t.own, accent, UnitChip(false));
                chip_button(row, f, unit, t.own, accent, UnitChip(true));
            });
        }
    }
}

#[cfg(test)]
#[path = "overlay_tests.rs"]
pub(crate) mod tests;
