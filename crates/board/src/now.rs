//! Who is that now?

use crate::Look;
use base::*;

/// What a part says to [`crate::Part::names`]: whoever is named in what it keeps.
pub fn names_in<T: serde::Serialize>(part: &T, each: &mut dyn FnMut(&str, &dyn Fn() -> String, Name)) {
    leaves::names(part, &mut |place, name| each(&place.list(), &|| place.row(), name));
}

impl Look<'_> {
    /// Since when somebody or some place is no more, if it is not. A piece of land that was cut is no more, and its pieces are.
    pub fn gone_since(&self, name: Name) -> Option<Day> {
        match name {
            Name::Party(who) => self.board.gone_since(who),
            Name::Town(id) => self.board.towns.get(id)?.gone,
            Name::Village(id) => self.board.villages.get(id)?.gone,
            Name::Tract(id) => self.land.tracts.get(*self.land.tracts.get(id)?.into.first()?).map(|t| t.since),
            Name::Site(id) => self.land.sites.get(id)?.gone,
            Name::Street(id) => self.land.streets.get(id)?.gone,
            Name::Link(id) => self.ways.links.get(id)?.closed,
        }
    }
}
