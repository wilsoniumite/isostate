//! How large a piece of news is: one scale for all of it.
//!
//! What happens is held against the whole country. A thing that happens to people counts by how many it touches and how hard, 1 being hunger, beside
//! all who live there; and one in which coin is lost, lent or shut away counts by that coin beside all the coin there is. A bank that shuts its doors on
//! four tenths of all coin is as large as a hunger of four people in ten. So the largest of a year comes first, whatever its kind, and an ordinary one
//! of its kind is nothing by itself.
//!
//! While each kind was weighed by its teller against others of its kind, a queue of savers had no upper end: more could be asked for than was left in the
//! books. Of 142 headlines from 1800 to 1854 in Stella's long game 137 were such queues, and a bank that shut on eighteen million pounds, more than a third
//! of all coin, was in no paper.
//!
//! What can be counted neither in heads nor in coin, a law, an idea, a new road before anybody has driven on it, has its size by its kind ([`matters`]),
//! which is an editor's judgement and nothing else.

use crate::Sight;
use crate::known::BEGINS;
use base::*;
use board::{Happening, Thing, What};
use serde::{Deserialize, Serialize};

/// From this size on a thing gets a headline.
pub(crate) const NEWS: f32 = 1.0;

/// How large the country was at the end of a month: what everything that happened in it is held against.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Country {
    pub day: Day,
    people: f32,
    /// Pounds in all purses and tills, metal and paper. Nought before they were first counted.
    coin: f32,
    /// People of each town, with those on its land.
    towns: Vec<u32>,
}

impl Country {
    pub fn of(s: &Sight) -> Country {
        let towns: Vec<u32> = s.board.towns.rows().iter().map(|t| if t.gone.is_none() { t.everybody() } else { 0 }).collect();
        Country { day: s.day, people: towns.iter().map(|n| *n as f64).sum::<f64>() as f32, coin: s.board.lies.all() as f32, towns }
    }
    fn town(&self, h: &Happening) -> f64 { h.of.iter().find_map(|t| if let Thing::Town(t) = t { self.towns.get(t.index()) } else { None }).copied().map_or(0.0, f64::from) }
}

/// What a thing touches.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Touches {
    /// So many people, as hard as hunger.
    People(f64),
    Pounds(f64),
}

/// The size of what is so much of the whole country: one in three thousand of it makes a headline (1.0), one in five hundred can slide in (1.6), one in
/// seventy stays in a history (2.2), and all of it would be 3.6. Ten times as much is not ten times the news: it grows with the number of digits.
fn by_share(share: f64) -> f64 { (3.6 + 0.75 * maths::log10(share.clamp(1e-9, 1.0))).max(0.0) }

/// The same for so many people of a country, each as hard as hunger.
pub(crate) fn by_people(many: f64, of: f64) -> f32 { by_share(many / of.max(1.0)) as f32 }

/// The weight with which a happening that is told by the record itself says how many it touches ([`Touches::People`]): in thousands.
pub(crate) fn thousands(people: f64) -> f32 { (people / 1000.0) as f32 }

/// The weight that a happening needs to come out at this size, where it matters as much as others by its kind: the way back through [`size`].
pub(crate) fn weight_of(size: f64) -> f32 { (if size <= 1.0 { size } else { maths::exp(size - 1.0) }) as f32 }

/// How much a kind of thing matters to somebody who reads the paper where nobody can count what it touches, one of ordinary size;
/// and what is added for the first there ever was.
fn matters(what: What) -> (f32, f32) {
    use What::*;
    match what {
        Hunger => (1.6, 0.0),
        Sickness => (1.2, 0.0),
        TownFounded | TownOvertook => (1.1, 0.0),
        TownGone => (1.0, 0.0),
        PostFounded => (0.6, 0.0),
        PostGone => (0.4, 0.0),
        PeopleLeft => (0.8, 0.0),
        Settlers => (0.8, 2.5),
        OnTheRoad => (1.0, 1.5),
        NoRoof => (0.9, 1.0),
        Graduates => (0.4, 2.0),
        IdeaFirst => (1.0, 0.0),
        IdeaForgotten => (0.9, 0.0),
        IdeaSpread => (0.4, 0.0),
        NewsQuicker => (0.6, 1.5),
        GoodFirst => (0.5, 0.6),
        GoodGone | TradeGone => (1.0, 0.0),
        PriceRan => (1.0, 0.0),
        HarvestPoor => (0.8, 0.0),
        HarvestGood => (0.5, 0.0),
        WoodKept => (0.3, 1.2),
        LandSold => (0.3, 0.0),
        LandTaken => (0.6, 1.0),
        Flood => (0.9, 0.0),
        Ice => (0.6, 0.0),
        WayOpened => (0.8, 3.5),
        WayBettered => (0.5, 3.5),
        WayClosed => (0.6, 0.0),
        PublicOpened => (0.6, 1.8),
        HousesBuilt => (0.3, 0.0),
        HousesFell => (0.2, 0.0),
        ProjectStopped => (0.15, 0.0),
        CostsMore => (0.2, 0.0),
        MineSunk => (0.6, 1.2),
        MineSpent => (0.8, 0.0),
        OreFound => (0.7, 0.0),
        HoleDry => (0.3, 0.0),
        WorksOpened => (0.6, 0.0),
        WorksClosed => (0.7, 0.0),
        WorksGrew | WorksChanged | WorksSold | WorksReopened => (0.4, 0.0),
        WorksSlack | WorksIdle => (0.3, 0.0),
        FirmFounded => (0.4, 0.0),
        FirmFailed => (0.7, 0.0),
        FollyFed => (1.0, 1.5),
        BankFailed => (1.0, 1.0),
        BankShort => (0.6, 0.0),
        BankLost => (0.8, 0.0),
        LawChanged => (1.1, 0.0),
        TreasuryShort => (0.8, 0.0),
        ByHand => (1.0, 0.0),
    }
}

/// Told when a parish feeds many (`state::relief`).
pub(crate) const FED: &str = "state.poor.fed";
/// A river that has gone back, with all that it did (`building::walls`).
pub(crate) const FLOOD: &str = "building.told.flood";

/// What a thing touches, out of the numbers that whoever told it said. None where they say nothing of the kind: a law, an idea.
pub(crate) fn touches(h: &Happening, c: &Country) -> Option<Touches> {
    use Touches::*;
    use What::*;
    /// Whoever works feeds so many, himself among them; and so many live in a house, and mourn one of
    /// their own.
    const A_FAMILY: f64 = 4.0;
    /// Years of one pair of hands that `building` calls a large bill (`cost::LARGE`, which this crate does not know).
    const LARGE: f64 = 10.0;
    // `works` tells a size as the root of its hands in twenties, and `building` as the root of the years of one man's pay that a bill is, in tens.
    let squared = (h.weight as f64) * (h.weight as f64);
    let (hands, years) = (squared * 20.0 * A_FAMILY, squared * LARGE);
    let count = |n: usize| h.said.args.iter().filter_map(|a| if let Arg::Number(n, Unit::Count) = a { Some(*n) } else { None }).nth(n);
    let share = || h.said.args.iter().find_map(|a| if let Arg::Number(n, Unit::Share) = a { Some(*n) } else { None });
    let pounds: Vec<f64> = h.said.args.iter().filter_map(|a| if let Arg::Coin(n) = a { Some(n.to_f64().max(0.0)) } else { None }).collect();
    let word = &*h.said.word.0;
    let coin = |n: usize, hard: f64| pounds.get(n).filter(|_| c.coin > 0.0).map(|p| Pounds(p * hard));
    let last = |hard: f64| pounds.last().filter(|_| c.coin > 0.0).map(|p| Pounds(p * hard));
    match h.what {
        // Of each that died a family is left.
        Hunger | Sickness if word.starts_with("record.died") => Some(People(count(0)? * A_FAMILY * 1.3)),
        // Whoever is given bread goes hungry no more, and has to ask for it. That nobody gives any is told of the same people who are hungry already.
        Hunger if word.starts_with("state.poor") => Some(People(count(0)? * 0.2)),
        Hunger => Some(People(count(0)?)),
        // One in five thousand is what its teller calls ordinary.
        Sickness => Some(People(h.weight as f64 * 5000.0 * 0.7)),
        OnTheRoad => Some(People(count(0)?)),
        Settlers => Some(People(count(0)? * 0.8)),
        NoRoof => Some(People(count(0)? * 0.9)),
        // Told by the record itself, with how many it touches as its weight ([`thousands`]).
        PeopleLeft | WorksIdle | TradeGone => Some(People(h.weight as f64 * 1000.0)),
        PriceRan if word.starts_with("record.price_") || word.starts_with("world.price_ran") => Some(People(h.weight as f64 * 1000.0)),
        TownOvertook if word.starts_with(BEGINS) => None,
        // A mark that a town or a country passes is nobody's luck or loss, and everybody there speaks of it.
        TownOvertook if word.starts_with("record.once.region_") => Some(People(count(0)? * 0.05)),
        TownOvertook if word.starts_with("record.once.town_passes") || word.starts_with("record.once.town_falls") => Some(People(count(0)? * 0.2)),
        // From how many it fell to how many.
        TownOvertook if count(1).is_some() => Some(People((count(0)? - count(1)?).max(1.0) * 1.1)),
        HousesFell => Some(People(count(0)? * A_FAMILY * 0.4)),
        // Nobody loses by a new house or by a sale: whoever lives there has a better roof, and the coin has another owner. Weighed as a loss, a field for a
        // hundred pounds stood in the paper of a small country every eleventh day.
        HousesBuilt => Some(People(count(0)? * A_FAMILY * 0.1)),
        LandSold => last(0.1),
        // By what it cost, which its teller gives as the root of years of pay in tens: water in the street
        // is mended with a broom and some lime, and whoever loses a year's pay has a family to feed.
        Flood if word == FLOOD => Some(People(years * A_FAMILY)),
        // The same flood, told by the town whose houses it took. The paper has them under the other.
        Flood if word == "towns.told.river_took" => Some(People(0.0)),
        WorksClosed | MineSpent if h.weight > 0.3 => Some(People(hands * 0.9)),
        WorksOpened | WorksReopened | MineSunk => Some(People(hands * 0.7)),
        WorksGrew => Some(People(hands * 0.4)),
        FirmFounded if word == "works.firm_founded" => Some(People(hands * 0.4)),
        // A dealer and his family, or all those together whom a month's line tells of. What a line touches is no sum of weights: ten of them who gave up in
        // one town came out as a headline by that, and in the long game that would have been thirteen thousand of them.
        FirmFounded | FirmFailed if word.starts_with("merchant.house") || word.starts_with("record.many.merchants") => Some(People(count(0).unwrap_or(1.0) * A_FAMILY * if h.what == FirmFailed { 0.5 } else { 0.4 })),
        FirmFounded => coin(0, 0.3),
        FirmFailed if word == "works.firm_failed" => Some(People(hands * 0.5)),
        // What was lost by it, which stands behind what was owed.
        FirmFailed | TreasuryShort if word.starts_with("banks.") || word.starts_with("record.many") => last(1.0),
        // A year's work that is begun and not finished is lost to whoever paid for it; one that costs more is only dearer.
        ProjectStopped if word.starts_with("building.told") => Some(People(years * 0.5)),
        CostsMore => Some(People(years * 0.3)),
        WayOpened | WayBettered if word != "building.told.buses" => Some(People(years * 2.0)),
        PublicOpened if word == "building.told.opened" || word == "building.told.wall" => Some(People(years * 2.0)),
        // Savings behind a shut door are not gone, and nobody can buy bread with them; what is gone is gone.
        BankFailed if matches!(word, "banks.shut" | "banks.closed") => coin(0, 0.3 + 0.7 * share().unwrap_or(0.0).clamp(0.0, 1.0)),
        BankFailed => coin(0, 0.3),
        // Savers who wait at the counter, and a bank that waits at the door of another.
        BankShort => coin(0, 0.3),
        BankLost => coin(0, 1.0),
        // Beside a year of which each family has its bread from its own town: what is missing of it, and what is over.
        HarvestPoor | HarvestGood if word.starts_with("fields.harvest.") => Some(People(c.town(h) * (1.0 - share()?).abs() * if h.what == HarvestPoor { 0.5 } else { 0.25 })),
        // Of the fields that wait for seed today. What comes of it is told again at the harvest.
        HarvestPoor if word.starts_with("fields.seed") => Some(People(c.town(h) * share()? * 0.1)),
        HarvestPoor => Some(People(c.town(h) * share()? * 0.2)),
        LandTaken => last(1.0),
        // By how much a tax or a rate moved: what it brings now, less what it brought.
        LawChanged if word.starts_with("state.rate") || word.starts_with("state.taxes") => {
            let times = h.said.args.iter().find_map(|a| if let Arg::Number(n, Unit::Ratio) = a { Some(*n) } else { None }).filter(|t| *t > 0.0)?;
            coin(0, 0.5 * (1.0 - 1.0 / times).abs().min(1.0))
        }
        LawChanged if word == "state.lends" => coin(0, 0.5),
        LawChanged if word.starts_with("state.council") || word.ends_with(".town") => Some(People(c.town(h) * 0.05)),
        TreasuryShort if word == "state.borrows" => coin(0, 0.5),
        TreasuryShort if word == "state.short.town" => Some(People(c.town(h) * 0.05)),
        _ => None,
    }
}

/// Of the first of its kind, how much of a first it is. A way is one as far as it leads somewhere: the first railway from town to town
/// changes a country, and eighty metres of paving before a mill do not.
fn leads_somewhere(h: &Happening) -> f32 {
    /// About half a day's walk there and back.
    const FAR_KM: f64 = 10.0;
    if !matches!(h.what, What::WayOpened | What::WayBettered) { return 1.0; }
    h.said.args.iter().find_map(|a| if let Arg::Number(km, Unit::Kilometres) = a { Some((km / FAR_KM).min(1.0) as f32) } else { None }).unwrap_or(1.0)
}

/// What share of the whole country a thing touches, of its people or of its coin.
pub(crate) fn share_of(t: Touches, c: &Country) -> f64 { match t { Touches::People(n) => n / f64::from(c.people).max(1.0), Touches::Pounds(p) => p / f64::from(c.coin).max(1.0) } }

/// How large a piece of news it is in the country as it was then.
pub(crate) fn size(h: &Happening, first: bool, c: &Country) -> f32 {
    let (much, for_the_first) = matters(h.what);
    let by_kind = || {
        let w = h.weight.max(0.0) as f64;
        much * (if w <= 1.0 { w } else { 1.0 + maths::ln(w) }) as f32
    };
    let size = touches(h, c).map_or_else(by_kind, |t| by_share(share_of(t, c)) as f32) + if first { for_the_first * leads_somewhere(h) } else { 0.0 };
    // Whatever the player does is told, however small, and never pushes aside what the region did by itself.
    if h.what == What::ByHand { size.clamp(NEWS, 1.4) } else { size }
}

/// Of a thing that goes on, by what it is known again: the same is said of the same thing, by the same name where it has one, as each sickness has. By the kind
/// alone the end of a government went on with its beginning, a toll of the dead with the hunger that took them, and the best harvest with the worst.
/// None where each is an event of its own, such as a road or a mark that is passed once, or already counts for a whole year.
pub(crate) fn thread(h: &Happening) -> Option<(&str, Thing, Option<&str>)> {
    use What::*;
    let goes_on = matches!(h.what, Hunger | Sickness | OnTheRoad | NoRoof | PeopleLeft | WorksIdle | PriceRan | HarvestPoor | HarvestGood | Flood | Ice | BankFailed | BankShort | BankLost | TreasuryShort | LawChanged | WorksSlack | WorksClosed | WorksReopened | WorksSold)
        && !h.said.word.0.starts_with(OF_A_YEAR);
    let name = h.said.args.iter().find_map(|a| if let Arg::Phrase(w) = a { Some(&*w.0) } else { None });
    h.of.first().filter(|_| goes_on).map(|t| (&*h.said.word.0, *t, name))
}

/// How the words begin of what the record adds up at the end of each year.
pub(crate) const OF_A_YEAR: &str = "record.died.year";

#[cfg(test)]
mod tests {
    use super::*;

    fn country() -> Country { Country { day: Day(0), people: 2.8e6, coin: 41.0e6, towns: vec![27_000, 900] } }
    fn told(what: What, word: &'static str, args: Vec<Arg>, weight: f32) -> f32 {
        let h = Happening { day: Day(0), what, of: vec![Thing::Town(TownId(0))], at: None, said: args.into_iter().fold(Said::new(word), Said::with), because: None, weight };
        size(&h, false, &country())
    }
    fn coin(pounds: f64) -> Arg { Arg::Coin(Coin::from_f64(pounds)) }

    /// The paper of 1851 (Stella's long game): the bank of Windheath shut on 18.2 million of 41 million pounds, twenty thousand died of hunger in the
    /// country, and savers waited for 178 pounds at a counter where three were left. In this order, and the last is no news.
    #[test]
    fn the_largest_comes_first_whatever_its_kind() {
        let bank = told(What::BankFailed, "banks.shut", vec![Arg::Town(TownId(0)), coin(18.2e6), Arg::Number(0.02, Unit::Share)], 5.08);
        let hunger = told(What::Hunger, "record.died.region.hunger", vec![Arg::Number(20_135.0, Unit::Count), Arg::Number(0.0072, Unit::Share)], 201.0);
        let small = told(What::BankFailed, "banks.shut", vec![Arg::Town(TownId(0)), coin(0.49e6), Arg::Number(0.0, Unit::Share)], 4.74);
        let queue = told(What::BankShort, "banks.short", vec![Arg::Town(TownId(0)), coin(178.0)], 636_120.0);
        assert!(bank > hunger && hunger > small && small > NEWS && queue < NEWS, "{bank} {hunger} {small} {queue}");
        // Thirty dealers of one town who gave up in a month, each with 0.2 by his teller.
        let dealers = told(What::FirmFailed, "record.many.merchants_ended", vec![Arg::Town(TownId(0)), Arg::Number(30.0, Unit::Count)], 6.0);
        assert!(dealers < NEWS, "{dealers}");
    }

    /// One year a good harvest and the next a poor one, a hunger and then its toll, smallpox and then typhus: each is news of its own.
    #[test]
    fn what_ends_does_not_go_on() {
        let of = |what: What, word: &'static str, args: Vec<Arg>| Happening { day: Day(0), what, of: vec![Thing::Town(TownId(0))], at: None, said: args.into_iter().fold(Said::new(word), Said::with), because: None, weight: 1.0 };
        let named = |name: &'static str| of(What::Sickness, "people.sickness", vec![Arg::Phrase(Word::new(name))]);
        let all = [
            of(What::HarvestGood, "fields.harvest.good", vec![]), of(What::HarvestPoor, "fields.harvest.poor", vec![]), of(What::Hunger, "people.hunger", vec![]), of(What::Hunger, "record.died.hunger", vec![]),
            of(What::LawChanged, "state.begins", vec![]), of(What::LawChanged, "state.ends", vec![]), named("sickness.smallpox"), named("sickness.typhus"),
        ];
        let threads: std::collections::BTreeSet<_> = all.iter().filter_map(thread).collect();
        assert_eq!(threads.len(), all.len());
        assert_eq!(thread(&all[2]), thread(&of(What::Hunger, "people.hunger", vec![Arg::Number(9000.0, Unit::Count)])));
    }
}
