//! What passed between people in the last year that a law has a say in, by how they live: what owners were called on for
//! by those to whom a failed firm owed something, what such firms left unpaid, and what was paid for houses and ground
//! that stood in somebody's way. For `would`, who reckons what another law would have changed.

use crate::services::KINDS;
use base::*;
use board::{Call, Done, Look};
use books::Why;
use serde::{Deserialize, Serialize};

/// Pounds over the last year, gliding.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Passed {
    /// Paid by owners for what they owned, and to whom it went.
    pub called: [f64; KINDS],
    pub called_to: [f64; KINDS],
    /// Lost for good by those who had let a firm have something.
    pub lost: [f64; KINDS],
    /// Had for a house or a field that somebody wanted for a road, a railway or a public building.
    pub cleared: [f64; KINDS],
}

/// Whoever a party is: a family by how it lives, and for a firm or a bank those who live on what they own.
fn whose(look: &Look, who: Party) -> Option<usize> {
    match who {
        Party::Group(g) => look.board.groups.get(g).map(|g| g.lives_on as usize),
        Party::Firm(_) | Party::Works(_) | Party::Merchant(_) | Party::Bank(_) => Some(board::LivesOn::Property as usize),
        Party::Farms(_) => Some(board::LivesOn::Land as usize),
        _ => None,
    }
}

impl Passed {
    pub fn hear(&mut self, look: &Look, done: &Done) {
        let fades = 1.0 - 1.0 / rate::YEAR;
        for list in [&mut self.called, &mut self.called_to, &mut self.lost, &mut self.cleared] { list.iter_mut().for_each(|x| *x *= fades); }
        for r in &done.received {
            let pounds = r.coin.to_f64();
            match r.why {
                Why::Called => {
                    if let Some(k) = whose(look, r.from) { self.called[k] += pounds; }
                    if let Some(k) = whose(look, r.to) { self.called_to[k] += pounds; }
                }
                Why::Compensation => if let Some(k) = whose(look, r.to) { self.cleared[k] += pounds; },
                _ => {}
            }
        }
        for call in &done.calls {
            // A family that owed for bread has no owners on whom anybody could call. The great farm of a town has, and they are called on for what its land did not cover (`banks`).
            if let Call::NotPaid { who: Party::Farms(_) | Party::Firm(_) | Party::Works(_) | Party::Merchant(_) | Party::Project(_), to, lost, .. } = call && let Some(k) = whose(look, *to) { self.lost[k] += lost.to_f64(); }
        }
    }
}
