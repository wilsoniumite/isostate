//! Who stands in whose list, and which of them are no more.
//!
//! A family that has moved in with another, a market that has ended, a road that was cut in two: whoever goes says so on the board, and still his name may stand
//! in the memory of any of the nine parts, where somebody waits for him. So each part gives out every name that it keeps ([`board::Part::names`]), and which of its
//! lists may name the dead ([`board::Part::remembers`]). Slow, and nothing in the game asks for it.

use crate::World;
use base::*;
use std::collections::BTreeMap;

/// One list of one part, or one kind of name in it.
#[derive(Clone, Debug, Default)]
pub struct Named {
    pub part: &'static str,
    pub list: String,
    /// How many names stand in it, and how many of them are of those who have been gone for longer than was asked.
    pub names: usize,
    pub gone: usize,
    /// The one who has been gone for longest: in which row he stands, who it is and since when.
    pub first: Option<(String, Name, Day)>,
    /// Why the dead may stand there, if they may.
    pub why: Option<&'static str>,
}

impl World {
    /// All lists of the nine parts in which anybody or any place is named, and in each how many have been gone for longer than so many days.
    pub fn named(&self, longer_than: i32) -> Vec<Named> {
        let look = look!(self);
        let merchants = self.gone();
        let mut out = Vec::new();
        for part in self.parts.all() {
            let mut lists: BTreeMap<(String, &'static str), Named> = BTreeMap::new();
            part.names(&mut |list, row, name| {
                let since = look.gone_since(name).or_else(|| matches!(name, Name::Party(who @ Party::Merchant(_)) if merchants(who)).then_some(Day(0)));
                let kind = kind(name);
                let of = match lists.get_mut(&(list.to_string(), kind)) {
                    Some(of) => of,
                    None => lists.entry((list.to_string(), kind)).or_insert_with(|| Named { part: part.name(), list: format!("{list}: {kind}"), why: part.remembers().iter().find(|r| list.starts_with(r.0)).map(|r| r.1), ..Named::default() }),
                };
                of.names += 1;
                let Some(since) = since.filter(|since| self.day - *since > longer_than) else { return };
                of.gone += 1;
                if of.first.as_ref().is_none_or(|f| since < f.2) { of.first = Some((row(), name, since)); }
            });
            out.extend(lists.into_values());
        }
        out
    }
}

fn kind(name: Name) -> &'static str {
    match name {
        Name::Party(who) => match who {
            Party::Group(_) => "families",
            Party::Farms(_) => "farms",
            Party::Works(_) => "works",
            Party::Firm(_) => "firms",
            Party::Merchant(_) => "merchants",
            Party::Bank(_) => "banks",
            Party::Council(_) => "councils",
            Party::Project(_) => "projects",
            Party::Nobody | Party::State | Party::Hand => "others",
        },
        Name::Town(_) => "towns",
        Name::Village(_) => "villages",
        Name::Tract(_) => "land",
        Name::Site(_) => "sites",
        Name::Street(_) => "streets",
        Name::Link(_) => "ways",
    }
}
