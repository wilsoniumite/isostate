//! What was asked for on the tray and is not answered yet. Each asking carries a number;
//! the answer comes back under it the same evening, or a day later for what was asked in
//! the evening.

use base::*;
use board::Tray;
use books::{BookAct, Why};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Slips { last: u32, open: Vec<Slip> }

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Slip { tag: u32, day: Day, what: Option<Asked> }

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) enum Asked {
    /// A payment into the chest of which so large a share belongs to everybody by head.
    ForAll(f32),
    /// Silver to be melted down.
    Silver(Amount),
    /// The rest of the price of somebody's silver, into his purse.
    ForSilver(PurseId, Coin),
    /// Ground for a public building of the old country.
    Ground { whose: Party, build: BuildId, size: f64, built: i16 },
    /// The same for a church out in a village.
    Church { build: BuildId, built: i16 },
}

/// For what needs no answer.
pub(crate) const NO_ANSWER: u32 = 0;

impl Slips {
    pub fn write(&mut self, day: Day, what: Asked) -> u32 {
        self.last = self.last.checked_add(1).unwrap_or(1);
        self.open.push(Slip { tag: self.last, day, what: Some(what) });
        self.last
    }
    pub fn answer(&mut self, tag: u32) -> Option<Asked> {
        let at = self.open.binary_search_by_key(&tag, |s| s.tag).ok()?;
        self.open[at].what.take()
    }
    /// Throws away what is answered, and what nobody will answer any more.
    pub fn tidy(&mut self, day: Day) { self.open.retain(|s| s.what.is_some() && day - s.day <= 3); }

    /// Asks for a payment. Too little to bother with is not asked for. What was really paid,
    /// and to whom, everybody hears in the evening (`Done::received`); an answer is waited for
    /// only where a share of it is everybody's.
    #[allow(clippy::too_many_arguments)]
    pub fn pay(&mut self, tray: &mut Tray, day: Day, who: Party, purses: [PurseId; 2], pounds: f64, why: Why, for_all: f64) {
        /// A tenth of a farthing or so.
        const LEAST: f64 = 0.0001;
        if !(pounds > LEAST) { return; }
        let tag = if for_all > 0.0 { self.write(day, Asked::ForAll(for_all as f32)) } else { NO_ANSWER };
        tray.book(who, tag, BookAct::Pay { from: purses[0], to: purses[1], most: Coin::from_f64(pounds), why });
    }
}
