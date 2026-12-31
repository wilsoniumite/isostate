//! What each merchant house lives on, for `iso-run shops` and whoever wants to know whether a town has too many of them.

use crate::Trade;
use crate::common::{WEEKS_IN_YEAR, wage};
use crate::house::Founder;
use base::*;
use board::Look;

/// One house as it stands today. Pounds a year where nothing else is said.
#[derive(Clone, Debug)]
#[derive(serde::Serialize)]
pub struct Shop {
    pub id: MerchantId,
    pub town: TownId,
    /// The families of goods that it deals in, by their names in the facts.
    pub families: Vec<String>,
    /// Who opened it on his own: `clerk`, `carrier` or `drover`. None for those of the first day and what came out of them.
    pub set_up: Option<&'static str>,
    pub since: Day,
    /// It has stood long enough to be given up if it earns too little.
    pub tried: bool,
    /// While it has not found its partners yet: pounds that it asks for, and what whoever set it up thinks that it will earn in a year.
    pub asks: Option<[f64; 2]>,
    /// What it means to sell, and to add to the price of that; what it really gained by its last reckonings, which is what it goes by when
    /// it takes stock; and what feeds one family there.
    pub sells: f64,
    pub adds: f64,
    pub gains: f64,
    pub living: f64,
    /// What it has to gain in a year, or it is given up where others deal in the same (`House::has_to_gain`).
    pub least: f64,
    /// Pounds that lie in its purses and on its shelves, and all it has less what it owes.
    pub coin: f64,
    /// Of that coin what it keeps for the purchases of the weeks that come and what it owes soon; and what it means to have of its own for the stock of the year.
    pub keeps: f64,
    pub own: f64,
    pub stock: f64,
    pub worth: f64,
    /// Desks, shelves, and those among them on which it sells.
    pub desks: u32,
    pub shelves: u32,
    pub selling: u32,
}

impl Trade {
    /// The houses and carriers that have not ended, by their numbers.
    pub fn there(&self) -> Vec<MerchantId> {
        let mut all: Vec<MerchantId> = self.houses.iter().filter(|h| h.gone.is_none()).map(|h| h.id).chain(self.carriers.iter().filter(|c| c.gone.is_none()).map(|c| c.id)).collect();
        all.sort_unstable();
        all
    }
    /// Every house that stands, in the order in which they began.
    pub fn shops(&self, look: &Look) -> Vec<Shop> {
        self.houses.iter().filter(|h| h.gone.is_none()).map(|h| {
            let sells: f64 = h.shelves.iter().map(|s| s.sells as f64 * s.worth as f64).sum::<f64>() * WEEKS_IN_YEAR;
            Shop {
                id: h.id,
                town: h.home(),
                families: h.families.iter().filter_map(|f| self.common.families.get(*f as usize)).map(|f| f.name.clone()).collect(),
                set_up: h.set_up.map(|f| match f { Founder::Clerk => "clerk", Founder::Carrier => "carrier", Founder::Drover => "drover" }),
                since: h.since,
                tried: h.is_tried(look),
                asks: h.venture.map(|v| [v.coin as f64, (v.coin * v.earns) as f64]),
                sells,
                adds: sells * h.habit.margin.max(0.0),
                gains: h.gains as f64,
                living: wage(look, &self.common, h.home(), self.common.labourer) * cost::year_hours(look, h.home()).0,
                least: h.has_to_gain(look, &self.common),
                coin: h.coin(look).to_f64(),
                keeps: h.desks.iter().map(|d| (d.outlay * h.purse_weeks + d.bound) as f64).sum(),
                own: h.most_stock(look, &self.common) * look.given(&crate::given::OWN_PART),
                stock: h.stock(look),
                worth: h.worth as f64,
                desks: h.desks.len() as u32,
                shelves: h.shelves.len() as u32,
                selling: h.shelves.iter().filter(|s| s.sells > 0.0).count() as u32,
            }
        }).collect()
    }
}
