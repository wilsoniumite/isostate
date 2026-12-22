//! What is given and does not come out: patience, how long a body lives, what a
//! horse eats. Each part declares its own, beside the rule that uses it, with its
//! unit, its source and how sure it is. The screen of rules is all of them together,
//! and the player can change any.
//!
//! ```ignore
//! base::givens! { pub GIVENS:
//!     /// What people who risk their own money ask for a year's waiting.
//!     PATIENCE = 0.10, "a year", Chosen, "Stella, 19 Dec 2026";
//! }
//! let ask = look.givens.get(&PATIENCE);
//! ```

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// How a number was come by (design page 6).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mark {
    /// Read in a source, which is named.
    Read,
    /// Read in a source for the earlier version of the game, and not opened again for this one.
    ReadBefore,
    /// Worked out from other numbers; the source says which.
    WorkedOut,
    /// Written down from memory, or taken from the nearest kin. Not yet checked.
    #[default]
    Unchecked,
    /// Chosen by hand. A guess.
    Chosen,
}

#[derive(Debug)]
pub struct Given {
    /// Where it stands: "people.PATIENCE".
    pub key: &'static str,
    pub value: f64,
    pub unit: &'static str,
    pub mark: Mark,
    pub source: &'static str,
    /// What it means, for the builder. The player's words are kept with the others.
    pub says: &'static str,
}

/// The values in force: the game's own, except where the player changed one.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Givens {
    changed: BTreeMap<String, f64>,
}

impl Givens {
    pub fn get(&self, given: &Given) -> f64 {
        if self.changed.is_empty() {
            return given.value;
        }
        self.changed.get(given.key).copied().unwrap_or(given.value)
    }
    pub fn set(&mut self, key: &str, value: f64) {
        self.changed.insert(key.to_string(), value);
    }
    pub fn put_back(&mut self, key: &str) {
        self.changed.remove(key);
    }
    pub fn changed(&self) -> impl Iterator<Item = (&str, f64)> {
        self.changed.iter().map(|(k, v)| (k.as_str(), *v))
    }
}

/// Declares givens and the list that holds them.
#[macro_export]
macro_rules! givens {
    ($vis:vis $list:ident: $( $(#[doc = $says:literal])* $name:ident = $value:expr, $unit:literal, $mark:ident, $source:literal; )*) => {
        $( $(#[doc = $says])*
           $vis static $name: $crate::Given = $crate::Given {
               key: concat!(module_path!(), "::", stringify!($name)),
               value: $value, unit: $unit, mark: $crate::Mark::$mark, source: $source,
               says: concat!($($says),*),
           }; )*
        $vis static $list: &[&$crate::Given] = &[ $( &$name ),* ];
    };
}
