//! A second shop across the street.
//!
//! One house stands for all merchants of a town in one kind of goods when a country begins, and as long as it is alone it asks what it can get. But
//! whoever stands behind its counter sees what it earns. So do the carrier who brings the goods and the drover who
//! hears in the next town what the beasts fetch there that he has just parted with. Each on a day of its own, some times a year, one of them does the sum that a
//! merchant does who looks round ([`House::finds`]), for a house that is not there yet: what could be bought
//! here and sold there, or there and here, less the way, the counter and the wait, shared with all who deal in it already. If that feeds a family and
//! leaves more on the coin laid out than coin asks for elsewhere, which is what every founder asks, he sets up.
//!
//! * A **carrier** who has more coin in his purse than his yard needs puts it in himself, and the house belongs to whoever owns the yard.
//! * A **drover** sets up where beasts are cheap, and takes them to the dear town on their own feet.
//! * A **clerk** or a son of the old house has no coin and asks the town for it, like whoever founds a works, and does not begin where the town
//!   wants more for its coin than he could leave on it ([`cost::partners_ask`]).
//!
//! A house of another town needs none of this: it opens a shelf here when it next looks round.
//!
//! The more there are the less each adds to what a thing cost him (`market::adds_alone`), and the less there is in it for the
//! next. A house that by its own books does not feed its family, where others deal in the same, gives up when it has stood for two years ([`House::stock_taking`]); those
//! who put their coin into it see what is lost, and ask for more the next time ([`cost::partners_ask`]).

use crate::Trade;
use crate::common::{WEEKS_IN_YEAR, wage};
use crate::gaps::neighbours;
use crate::given::*;
use crate::house::{Founder, House, Venture, told};
use base::*;
use board::{Look, Tray, What};
use facts::Travels;
use market::Habit;
use rayon::prelude::*;

/// What somebody has thought out.
pub(crate) struct Thought { town: TownId, family: u8, key: Key, best: GoodId, from: TownId, to: TownId, venture: Venture }

impl Trade {
    pub(crate) fn rivals(&mut self, look: &Look, tray: &mut Tray) {
        // In its first weeks a country has prices that nobody has paid yet.
        if look.day - self.common.begun < look.given(&GIVEN_DAYS) as i32 { return; }
        let every = look.given(&RIVALS_DAYS) as i32;
        let who = |town: Key, family: usize| town.and(key_of("a second shop").0).and(family as u64);
        let due: Vec<(TownId, u8, Key)> = look.board.towns_alive().flat_map(|(t, l)| (0..self.common.families.len()).map(move |f| (t, f, l.key))).map(|(t, f, key)| (t, f as u8, who(key, f))).filter(|(_, _, key)| look.turn(*key, every, "a second shop")).collect();
        let thoughts: Vec<Thought> = due.par_iter().filter_map(|(t, f, key)| self.thinks_of(look, *t, *f, key.and(look.day.0 as i64 as u64))).collect();
        for t in thoughts { self.sets_up(look, t, tray); }
    }

    fn thinks_of(&self, look: &Look, town: TownId, family: u8, key: Key) -> Option<Thought> {
        let common = &self.common;
        // One at a time: whoever waits for his partners is counted with those who are there.
        if self.houses.iter().any(|h| h.gone.is_none() && h.home() == town && h.venture.is_some() && h.families.contains(&family)) { return None; }
        let habit = Habit::draw(look.givens, look.chance.who(key).why("habit"), look.given(&cost::WAITING), look.given(&DIFFER));
        let new = House::new(look, common, MerchantId(u32::MAX), key, town, vec![family], habit);
        let mut found = new.finds(look, common, &neighbours(common, look, town));
        // What he can have in hand after a season.
        found.truncate((look.given(&STARTS) * look.given(&RIVALS_DAYS) / look.given(&LOOKS_DAYS)) as usize);
        let best = found.first()?;
        let (good, from, to) = (best.good, best.from, best.to);
        // A gap is not as wide any more when he has brought his part of what closes it.
        let brings: f64 = found.iter().map(|g| g.gains).sum::<f64>() * (1.0 - look.given(&ENTRY)) * WEEKS_IN_YEAR;
        let living = wage(look, common, town, common.labourer) * cost::year_hours(look, town).0;
        // Some weeks of stock, as many as any merchant begins with, and a quarter of a year in which he lives on his savings.
        let weeks = |g: &crate::looking::Gap| 2.0 + new.safe_new(look, common, g.to, g.good, g.fetches, g.lands_at);
        let coin = found.iter().map(|g| g.a_week * g.lands_at * weeks(g)).sum::<f64>() + living / 4.0;
        let earns = brings - living;
        if earns <= new.habit.patience.max(0.0) * coin { return None; }
        let rich = self.carriers.iter().any(|c| c.town == town && c.stands() && c.spare as f64 >= coin);
        let who = if rich { Founder::Carrier } else if from == town && look.facts.goods[good].travels == Travels::OnFoot { Founder::Drover } else { Founder::Clerk };
        // Whoever has to ask for the coin has to leave more on it than those want who might give it.
        if who != Founder::Carrier && earns <= cost::partners_ask(look, town) * coin { return None; }
        Some(Thought { town, family, key, best: good, from, to, venture: Venture { coin: coin as f32, earns: (earns / coin) as f32, who } })
    }

    fn sets_up(&mut self, look: &Look, t: Thought, tray: &mut Tray) {
        let from = match t.venture.who {
            Founder::Carrier => {
                // What he has over is known since his last week, and he can lay it out once. Two who thought of it in the same week would each have had
                // all of it, and the second would have been set up with the coin for the oats.
                let Some(c) = self.carriers.iter_mut().find(|c| c.town == t.town && c.stands() && c.spare >= t.venture.coin) else { return };
                c.spare -= t.venture.coin;
                Some(c.id)
            }
            _ => None,
        };
        let at = self.new_house(look, t.town, t.key, vec![t.family], from, tray);
        (self.houses[at].venture, self.houses[at].set_up) = (Some(t.venture), Some(t.venture.who));
        let said = match t.venture.who { Founder::Clerk => "merchant.house.second.clerk", Founder::Carrier => "merchant.house.second.carrier", Founder::Drover => "merchant.house.second.drover" };
        let why = Said::new("merchant.house.second.why").with(Arg::Good(t.best)).with(Arg::Town(t.from)).with(Arg::Town(t.to));
        tray.tell(told(look, What::FirmFounded, t.town, Said::new(said).with(Arg::Town(t.town)), Some(why), 0.2));
    }
}
