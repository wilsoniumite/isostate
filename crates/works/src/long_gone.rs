//! What is let go of when a works or a firm has been gone for a year and more.
//!
//! Its row stays, because its number does, and for its card and for whoever counts what became of all that was ever founded (`iso-run ventures`) it keeps its name, its place, its
//! firm, who began it and what was promised of it. What it only needed while it was there goes: its road to market, its shelves and its accounts, the founder's sums, how its owner reckoned.
//! After a hundred years three works in four are gone, and five firms in six.

use crate::Works;
use board::{Look, WorksState, is_long_gone};
use judging::{Lived, Temper};

impl Works {
    /// On each New Year.
    pub(crate) fn forget_the_long_gone(&mut self, look: &Look) {
        if look.day.of_year() != 0 { return; }
        for w in self.works.rows_mut().iter_mut().filter(|w| w.state == WorksState::Gone && is_long_gone(w.since, look.day)) {
            (w.road, w.accounts, w.tab, w.mind, w.told, w.told_own, w.broke) = Default::default();
            (w.shelves, w.posts, w.jobs, w.took, w.would_have, w.loans, w.leases) = Default::default();
            (w.mends, w.old, w.sits, w.joined, w.gift, w.lean) = Default::default();
        }
        for f in self.firms.rows_mut().iter_mut().filter(|f| f.gone.is_some_and(|d| is_long_gone(d, look.day))) {
            (f.temper, f.lived) = (Temper::default(), Lived::default());
            (f.owners, f.given_up, f.sells) = Default::default();
        }
    }
}
