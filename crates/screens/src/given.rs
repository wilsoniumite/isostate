//! Names that the player gave. Towns, villages, works and firms carry their names on the board, and the
//! parts they belong to change them. A river, a range of hills, a road, a street, a bank or the country
//! itself has a name that nobody in the region works with, so the new one is read from the list of edits
//! by whoever writes it on the screen.

use base::*;
use board::{Edit, EditWhat, Thing};
use land::Land;
use record::Sight;
use std::collections::BTreeMap;

#[derive(Default)]
pub(crate) struct Given {
    /// What lies in the land, by the name that it had of old: a river has many stretches and a wood many
    /// fields, and all of them are it.
    lies: BTreeMap<String, String>,
    things: BTreeMap<Thing, String>,
}

impl Given {
    /// Those given up to a day, the last of several for one thing.
    pub fn of(edits: &[Edit], land: &Land, day: Day) -> Given {
        let mut out = Given::default();
        let mut list: Vec<&Edit> = edits.iter().filter(|e| !e.off && e.day <= day).collect();
        list.sort_by_key(|e| e.day);
        for e in list {
            let EditWhat::Rename { thing, name } = &e.what else { continue };
            match (*thing, thing.name_in(land)) {
                (Thing::Town(_) | Thing::Village(_) | Thing::Works(_) | Thing::Firm(_), _) => {}
                (_, Some(old)) => { out.lies.insert(old.to_string(), name.clone()); }
                (thing, None) => { out.things.insert(thing, name.clone()); }
            }
        }
        out
    }
    /// The name of a river, a range or the region, which had this one of old.
    pub fn lie<'a>(&'a self, old: &'a str) -> &'a str { self.lies.get(old).map_or(old, String::as_str) }
    pub fn thing(&self, sight: &Sight, thing: Thing) -> Option<&str> {
        if self.things.is_empty() { return None; }
        if let Some(n) = self.things.get(&thing) { return Some(n); }
        // One stretch of a road was clicked, and the whole road was named.
        let Thing::Link(id) = thing else { return None };
        if !self.things.keys().any(|t| matches!(t, Thing::Link(_))) { return None; }
        let through = crate::through::through(sight, id)?;
        through.run.iter().find_map(|l| self.things.get(&Thing::Link(l.0))).map(String::as_str)
    }
}
