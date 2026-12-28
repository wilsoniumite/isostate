//! Coin that lies still. For every purse the least that lay in it in each month of four weeks: what never went out in all that time nobody had a use for.
//!
//! By it whoever has more than he needs for some weeks takes it to a bank (`banks::savers`), and by it one can see where coin is stuck
//! (`board::CoinLies`, `iso-run coin`). Looked at every morning, when what fell due is paid; what comes and goes within one day is not seen.

use crate::Purse;
use base::*;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};

const MONTH: i32 = 28;
/// Purses looked into by one thread at a time. Everybody else waits while this is done.
const PIECE: usize = 16_384;
/// A year of such months, and the one that has begun.
const MONTHS: usize = 14;
/// The months of a year.
pub const A_YEAR: usize = 13;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Still {
    /// Pounds, a row a purse; the months go round in it.
    lows: Table<PurseId, [f32; MONTHS]>,
    now: u32,
    since: Day,
}

impl Still {
    pub(crate) fn note(&mut self, purses: &Table<PurseId, Purse>, day: Day) {
        let new = self.lows.len() == 0 || day - self.since >= MONTH;
        if new {
            self.now = (self.now + 1) % MONTHS as u32;
            self.since = day;
        }
        // Whoever has a purse only since today has had nothing in it until now.
        self.lows.grow_to(purses.len(), [0.0; MONTHS]);
        let now = self.now as usize;
        self.lows.rows_mut().par_iter_mut().zip(purses.rows()).with_min_len(PIECE).for_each(|(low, p)| {
            let coin = p.coin.to_f64() as f32;
            low[now] = if new { coin } else { low[now].min(coin) };
        });
    }

    /// Somebody else has this purse now, and nothing has ever lain in it.
    pub(crate) fn anew(&mut self, purse: PurseId) { if let Some(low) = self.lows.get_mut(purse) { *low = [0.0; MONTHS]; } }

    /// Of what lies in a purse, so much has not gone out since so many months ago.
    pub(crate) fn lay(&self, purse: PurseId, months: usize) -> Coin {
        let Some(low) = self.lows.get(purse) else { return Coin::NONE };
        let least = (0..=months.min(MONTHS - 1)).map(|m| low[(self.now as usize + MONTHS - m) % MONTHS]).fold(f32::INFINITY, f32::min);
        Coin::from_f64(least as f64).at_least_none()
    }
}
