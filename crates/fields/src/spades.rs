//! The spades, forks, scythes and axes of the farms of a town.
//!
//! What teams and machines wear out stands with them ([`crate::tools`]). Here is what is in the hands of those who hoe, reap, thresh, fell and
//! break new ground: so much of it is used up by the hour (`facts::Catalogue::kit_worn`), on the farm that hires as on the ground of families. The
//! farms buy it for a season ahead at the week's market, and families owe for their part of it, as for the teams, and pay in sheaves.
//!
//! Nobody stands idle for want of a spade. What wore out and could not be made good is owed, and after half a year of that everything done by hand
//! gets on a little slower (*What only wears*, treaty 158). So a settler digs on his first day with what he has brought, or with less.

use crate::given::SHED_DAYS;
use crate::lay::Lay;
use crate::town::{Load, TownFarm, Want};
use base::*;
use board::Look;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct Spades {
    /// Tonnes that are used up in a day, gliding over a season.
    pub a_day: f32,
    /// Tonnes that were used up and have not been made good.
    pub owed: f32,
    /// Pounds a tonne, as last seen.
    pub each: f32,
}

impl Spades {
    /// The part of a day's work that hands get done.
    pub fn does(&self, look: &Look) -> f32 {
        match look.facts.find.kit {
            Some(kit) if self.owed > self.a_day * 7.0 * look.given(&cost::PUT_OFF) as f32 => cost::blunt(look, kit) as f32,
            _ => 1.0,
        }
    }

    /// So many hours were worked today on the farm that hires and by families. What there is of new tools goes for the old ones. Tells how many pounds of
    /// it the families have used.
    pub fn wears(&mut self, look: &Look, lay: &Lay, store: StoreId, [farm, own]: [f32; 2], used: &mut Load) -> f32 {
        let Some((kit, worn)) = lay.ids.farmhand.and_then(|t| look.facts.kit_worn(&[(t, (farm + own).max(0.0) as f64)])) else { return 0.0 };
        self.a_day += (worn as f32 - self.a_day) / look.given(&SHED_DAYS) as f32;
        let all = worn as f32 + self.owed;
        let now = all.min((look.books.has(store, kit).to_f64() as f32 - used.of(kit)).max(0.0));
        used.add(kit, now);
        self.owed = all - now;
        now * own / (farm + own).max(1e-6) * self.each
    }

    /// A share of the land goes to another market, and its sheds with it.
    pub fn hand_over(&mut self, new: &mut Spades, share: f32) {
        for (from, to) in [(&mut self.a_day, &mut new.a_day), (&mut self.owed, &mut new.owed)] {
            let n = *from * share;
            (*from, *to) = (*from - n, *to + n);
        }
        if new.each <= 0.0 { new.each = self.each; }
    }
}

/// Once a week: what is missing of a season's use is sent for. For the usual price and a haggle; and when work has begun to suffer for it, for as much as an hour
/// that is lost costs, as far as anybody goes for anything.
pub(crate) fn week(look: &Look, lay: &Lay, town: TownId, tf: &mut TownFarm) {
    let (Some(kit), Some(hand)) = (look.facts.find.kit, lay.ids.farmhand) else { return };
    let Some(price) = cost::to_have(look, town, kit) else { return };
    tf.spades.each = price as f32;
    let amount = tf.spades.a_day * look.given(&SHED_DAYS) as f32 + tf.spades.owed;
    let does = tf.spades.does(look) as f64;
    let saves = (1.0 - cost::blunt(look, kit)) * tf.wage as f64 / look.facts.trades[hand].kit_t_h.max(1e-12);
    let worth = if does < 1.0 { (price * crate::teams::DEARLY as f64).min(saves.max(price)) } else { price * 1.35 };
    if amount <= 0.0 || worth <= 0.0 { return; }
    // A landing of theirs may have sent for some already.
    match tf.wants.iter_mut().find(|w| w.good == kit) {
        Some(w) => (w.amount, w.worth) = (w.amount + amount, w.worth.max(worth as f32)),
        None => tf.wants.push(Want { good: kit, amount, worth: worth as f32, day: 0, sows: false }),
    }
}
