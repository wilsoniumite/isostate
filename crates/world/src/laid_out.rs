//! Everything a world holds, handed over piece by piece under its name, for whoever takes a kept
//! country apart (`iso-run opened`). What a part remembers is its own affair, and nobody in the
//! game may read it here.

use crate::World;
use serde::Serialize;

/// Takes one thing after another.
pub trait Takes { fn take<T: Serialize>(&mut self, name: &str, what: &T); }

impl World {
    pub fn hand_over(&self, to: &mut impl Takes) {
        to.take("board", &self.board);
        to.take("books", &self.books);
        to.take("ways", &self.ways);
        to.take("land.tracts", &self.land.tracts);
        to.take("land.sites", &self.land.sites);
        to.take("land.streets", &self.land.streets);
        to.take("land.beds", &self.land.beds);
        to.take("land.heaps", &self.land.heaps);
        to.take("figures", &self.figures);
        to.take("coin", &self.coin);
        to.take("heaps", &self.heaps);
        to.take("ledger", &self.ledger);
        to.take("people", &self.parts.people);
        to.take("works", &self.parts.works);
        to.take("fields", &self.parts.fields);
        to.take("trade", &self.parts.trade);
        to.take("building", &self.parts.building);
        to.take("towns", &self.parts.towns);
        to.take("banks", &self.parts.banks);
        to.take("state", &self.parts.state);
        to.take("knowing", &self.parts.knowing);
    }
}
