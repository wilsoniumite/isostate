//! The trades: the industries a works belongs to, as the content names them
//! (its `group` key). The island's ideas and a town's are listed by trade, and
//! the news of a works founded says its trade.

use serde::Serialize;

use crate::content::Content;

/// A trade. Shops and services belong to none.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Trade {
    Iron,
    Textiles,
    CoalMining,
    Engineering,
    Building,
    Estates,
}

pub const N_TRADES: usize = 6;

impl Trade {
    pub const ALL: [Trade; N_TRADES] =
        [Trade::Iron, Trade::Textiles, Trade::CoalMining, Trade::Engineering, Trade::Building, Trade::Estates];

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn name(self) -> &'static str {
        match self {
            Trade::Iron => "iron",
            Trade::Textiles => "textiles",
            Trade::CoalMining => "coal_mining",
            Trade::Engineering => "engineering",
            Trade::Building => "building",
            Trade::Estates => "estates",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Trade::Iron => "Iron and steel",
            Trade::Textiles => "Textiles",
            Trade::CoalMining => "Coal and mining",
            Trade::Engineering => "Engineering",
            Trade::Building => "Building materials",
            Trade::Estates => "Estates",
        }
    }

    /// The trade of this name, as the content's `group` key writes it.
    pub fn from_name(name: &str) -> Option<Trade> {
        match name {
            "coal" => Some(Trade::CoalMining),
            _ => Trade::ALL.into_iter().find(|g| g.name() == name),
        }
    }

    /// The trade a method's works belong to; shops and services belong to none.
    pub fn of_method(C: &Content, m: usize) -> Option<Trade> {
        // tree: a method the port does not have says its own trade in the content
        if let Some(g) = C.method_group.get(m).and_then(|g| Trade::from_name(g)) {
            return Some(g);
        }
        match C.method_name[m].as_str() {
            "bloomery" | "charcoal_furnace" | "coke_furnace" | "crucible_steel" | "bessemer" | "forge_rails"
            | "rolling_mill" | "steel_rolling" => Some(Trade::Iron),
            "hand_loom" | "textile_mill" => Some(Trade::Textiles),
            "charcoal_burning" => Some(Trade::CoalMining),
            "smithy" | "millwright" | "engine_works" => Some(Trade::Engineering),
            "brickworks" => Some(Trade::Building),
            _ => None,
        }
    }
}
