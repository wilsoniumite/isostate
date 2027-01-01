//! Where a good is dearer in one town than carrying it there from another would make it, and what
//! each merchant with a desk in one of the two says to that. For `iso-run gaps` and for the page of
//! a good: nobody decides anything by it. The answers come from the sums by which merchants act
//! ([`crate::looking`], [`crate::sack`]), so what is told here is what kept them.

use crate::Trade;
use crate::common::{Common, alive, line, wage};
use crate::given::*;
use crate::house::{Founder, House, Seat};
use crate::looking::closes;
use crate::sack::{counter, keeping};
use base::*;
use board::{Look, WareLine};
use facts::Ware;
use market::Habit;

/// What a merchant says to a gap in prices.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Says {
    /// He has some lying where it is cheap, and it goes on the next cart; or a cart went lately.
    Sends,
    /// He would begin to deal in it when he next looks round, or to fetch it from there as well.
    Begins,
    /// He sells some there already, and means to send more from the next market day.
    Grows,
    /// He has better things to begin, as many as he can see to in a month.
    Busy,
    /// He has as much there, or on the road, as he sells there in some weeks at what he asks.
    ShelfFull,
    /// What others have on the road fills it.
    OthersAtIt,
    /// By what he expects it to fetch when it comes it does not pay.
    WontLast,
    /// He bids for it and gets none.
    Outbid,
    /// Nobody offers any where it is cheap, or nobody asks for it where it is dear.
    NoneOffered,
    NoPrice,
    NoCoin,
    WaitsForCarter,
    /// He has some lying there, and the carters have room for only a part of it: less than would close the gap.
    FewCarts,
    /// His part of it would not pay for the waybill.
    TooLittle,
    /// His desk there is not open yet.
    NoDesk,
    /// He deals in other things.
    OtherTrade,
    /// He has a desk in one of the two, and his home is neither; or he does not keep an eye on the other.
    LooksElsewhere,
    NoWay,
    MayNot,
}

/// What the two prices are worth.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    /// Paid in both towns in the last month.
    Paid,
    /// Nothing was sold for a month in the dear town: a price that nobody pays.
    NotThere,
    /// Nothing was sold for a month in the cheap one.
    NotHere,
    /// Paid, but in one of the two for less than a cartload in a month.
    Crumb,
}

/// A good that is dearer in one town than bringing it from another would make it.
#[derive(Clone, Debug)]
pub struct Between {
    pub good: GoodId,
    pub from: TownId,
    pub to: TownId,
    pub kind: Kind,
    /// Pounds for one measure in the cheap town and in the dear one.
    pub here: f64,
    pub there: f64,
    /// Pounds for one measure: freight without tolls, tolls, what spoils and is stolen, the wait for the
    /// coin and the room, and the work of a merchant and his shop.
    pub way: [f64; 5],
    pub km: f64,
    /// What is left of the price there when all that is paid.
    pub left: f64,
    /// Measures a week: what is offered in the cheap town, and what would bring the two prices together.
    pub had: f64,
    pub taken: f64,
    /// On the road to the dear town already, in anybody's cart.
    pub road: f64,
    /// Each house with a desk in one of the two: who, where its home is, what it says, and how much of
    /// this good it sells there in a week.
    pub says: Vec<(MerchantId, TownId, Says, f64)>,
}

impl Between {
    /// Pounds a week that are lost by it.
    pub fn worth(&self) -> f64 { self.left * self.had.min(self.taken) }
}

/// How the carriers of a town stand to one kind of way.
#[derive(Clone, Copy, Debug)]
#[derive(serde::Serialize)]
pub struct Yard {
    pub town: TownId,
    pub way: WayKindId,
    /// Tonne-kilometres a day, by the month's mean, and pounds for one of them.
    pub km: f64,
    pub asks: f64,
    /// How many times its cost that is.
    pub dear: f64,
    /// Days that a load waits, and that a drove does.
    pub waits: f64,
    pub drove_waits: f64,
    /// Which part of the vehicles and beasts it needs stands in the yard, and of the feed.
    pub sound: f64,
    pub fed: f64,
    /// Whatever it has least of.
    pub lacks: Option<GoodId>,
    /// Hours of hands a day that are hired and that it would have, and coin in the purse.
    pub hired: f64,
    pub wants: f64,
    pub coin: f64,
    /// Tonnes a day that go home in its half empty carts, and what part of the fare is asked for that; and which part of the hours of its loads has
    /// paid for a better place on the cart. These are of the whole yard, on every line of it.
    pub homeward: f64,
    pub home_part: f64,
    pub hurried: f64,
    /// Which part of the work its beasts do that are no horses.
    pub others: f64,
    /// The town whose trains or boats take its loads, where that is another. Tonne-kilometres a day that went by a dearer way or stayed at home because nobody had room for them
    /// here; and those of last week for which it had neither a vehicle nor a neighbour's: none on rails or at sea, or something is wrong.
    pub by: Option<TownId>,
    pub lost: f64,
    pub bare: f64,
}

/// The merchant houses of a country: how many there are, who set up those that somebody opened on his own, how many have ended, and how many
/// families of goods have more than one house in a town.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Houses { pub there: u32, pub clerks: u32, pub carriers: u32, pub drovers: u32, pub ended: u32, pub shared: u32, pub alone: u32 }

impl Trade {
    /// What each town's carriers are doing and what they lack.
    pub fn yards(&self, look: &Look) -> Vec<Yard> {
        let mut out = Vec::new();
        for c in self.carriers.iter().filter(|c| c.stands()) {
            let (hired, wants) = c.hands(look, &self.common);
            let coin = c.purse.map_or(0.0, |p| look.books.can_pay(p).to_f64());
            let back: f64 = c.homes.iter().map(|h| h.back as f64).sum();
            let home_part = if back > 0.0 { c.homes.iter().map(|h| (h.back * h.part) as f64).sum::<f64>() / back } else { 1.0 };
            let (all, better) = c.work.iter().flat_map(|w| w.comes.iter().enumerate()).fold((0.0, 0.0), |s, (n, h)| (s.0 + *h as f64, s.1 + if n > 0 { *h as f64 } else { 0.0 }));
            let hurried = if all > 0.0 { better / all } else { 0.0 };
            let others = c.drawn(look, &self.common).iter().skip(1).sum();
            for (k, w) in c.work.iter().enumerate() {
                let by = self.common.driver(c.town, WayKindId::new(k)).filter(|t| *t != c.town);
                let goes = self.common.legs.get(c.town).is_some_and(|l| l.iter().any(|l| l.on.iter().any(|on| on.0.index() == k && on.1 > 0.0)));
                if !(w.km > 0.5 || w.lost > 0.5 || by.is_some() && goes) { continue; }
                let asks = c.fares.get(k).map_or(0.0, |f| f.rate.tonne_km);
                out.push(Yard { town: c.town, way: WayKindId::new(k), km: w.km as f64, asks, dear: w.dear as f64, waits: w.wait_days as f64, drove_waits: c.drove_days as f64, sound: w.sound as f64, fed: c.fed_on[k] as f64, lacks: c.lacks(look, &self.common, k), hired, wants, coin, homeward: back, home_part, hurried, others, by, lost: w.lost as f64, bare: w.bare as f64 / 7.0 });
            }
        }
        out
    }

    pub fn houses(&self, look: &Look) -> Houses {
        // Those that ended more than a year ago are struck off, and only their number is left.
        let mut out = Houses { ended: self.seats.rows().iter().filter(|s| **s == Seat::Ended).count() as u32, ..Houses::default() };
        for h in &self.houses {
            match h.set_up { Some(Founder::Clerk) => out.clerks += 1, Some(Founder::Carrier) => out.carriers += 1, Some(Founder::Drover) => out.drovers += 1, None => {} }
            if h.gone.is_none() { out.there += 1 } else { out.ended += 1 }
        }
        for (town, _) in look.board.towns_alive() {
            for f in 0..self.common.families.len() as u8 {
                // Those that sell something of it here, wherever their home is.
                let sells = |h: &&House| h.gone.is_none() && h.shelves.iter().any(|s| s.sells > 0.0 && self.common.family_of[s.good] == f && h.desks[s.desk as usize].town == town);
                match self.houses.iter().filter(sells).count() { 0 => {} 1 => out.alone += 1, _ => out.shared += 1 }
            }
        }
        out
    }

    /// Every gap between neighbouring towns that is left when the way is paid, `least` being the part
    /// of the price there that has to be left over. In the order of goods and towns.
    pub fn gaps(&self, look: &Look, least: f64) -> Vec<Between> {
        let mut out = Vec::new();
        let towns: Vec<TownId> = look.board.towns_alive().map(|t| t.0).collect();
        let usual = Habit::draw(look.givens, look.chance, look.given(&cost::WAITING), 0.0);
        // What each would take in hand if it looked round today.
        let will: Vec<Vec<(GoodId, TownId, TownId)>> = self.houses.iter().map(|h| h.will_take(look, &self.common)).collect();
        for good in look.facts.goods.ids().filter(|g| self.common.deals_in(*g)) {
            for &from in &towns {
                for to in neighbours(&self.common, look, from) {
                    let Some(mut b) = between(look, &self.common, &usual, good, from, to) else { continue };
                    if b.left <= least * b.there { continue; }
                    b.says = self.houses.iter().zip(&will).filter(|(h, _)| h.gone.is_none()).filter_map(|(h, will)| {
                        let mut s = h.says(look, &self.common, &b)?;
                        if s.2 == Says::Begins && !will.contains(&(b.good, b.from, b.to)) { s.2 = Says::Busy; }
                        Some(s)
                    }).collect();
                    out.push(b);
                }
            }
        }
        out
    }

    /// How many measures of a good are on their way to a town today: as many as merchants who are at home in another have heard of, and all.
    pub fn heard_of(&self, look: &Look, home: TownId, to: TownId, good: GoodId) -> [f64; 2] { self.common.heard_of(look, home, to, good) }

    /// The same for one good and two towns, whether anything is left over or not.
    pub fn gap_between(&self, look: &Look, good: GoodId, from: TownId, to: TownId) -> Option<Between> {
        let usual = Habit::draw(look.givens, look.chance, look.given(&cost::WAITING), 0.0);
        let mut b = between(look, &self.common, &usual, good, from, to)?;
        b.says = self.houses.iter().filter(|h| h.gone.is_none()).filter_map(|h| h.says(look, &self.common, &b)).collect();
        Some(b)
    }
}

/// The towns that merchants of a town keep an eye on.
pub(crate) fn neighbours(common: &Common, look: &Look, home: TownId) -> Vec<TownId> {
    let mut near: Vec<TownId> = common.legs.get(home).map_or(Vec::new(), |l| l.iter().map(|l| TownId(l.to)).filter(|t| alive(look, *t) && *t != home).collect());
    near.sort();
    near.dedup();
    near
}

/// What the last month paid; what was paid of late, or is asked or offered in vain, where it paid nothing.
fn goes_by(l: &WareLine, there: bool) -> Option<f64> {
    let quoted = if there { l.price.or_else(|| l.would_pay().map(Price::from_f64)).or(l.slow) } else { l.price.or(l.next).or(l.slow) };
    l.going.or(quoted).map(Price::to_f64).filter(|p| *p > 0.0)
}

fn between(look: &Look, common: &Common, usual: &Habit, good: GoodId, from: TownId, to: TownId) -> Option<Between> {
    let line = |t: TownId| line(look, t, look.facts.ware(Ware::Good(good)));
    between_at(look, common, usual, good, [from, to], [goes_by(&line(from), false)?, goes_by(&line(to), true)?])
}

/// The same at two prices that somebody has before his eyes.
fn between_at(look: &Look, common: &Common, usual: &Habit, good: GoodId, [from, to]: [TownId; 2], [here, there]: [f64; 2]) -> Option<Between> {
    let ware = look.facts.ware(Ware::Good(good));
    let (h, t) = (line(look, from, ware), line(look, to, ware));
    let leg = common.goes(look, from, to, good)?;
    let way = common.way(look, from, to, good, there)?;
    let g = &look.facts.goods[good];
    let cartload = |l: &WareLine| l.sold.to_f64().0 * g.weight_t >= 0.5 || l.sold.to_f64().0 * there >= 5.0;
    let kind = match (h.going, t.going) {
        (Some(_), Some(_)) if cartload(&h) && cartload(&t) => Kind::Paid,
        (Some(_), Some(_)) => Kind::Crumb,
        (_, None) => Kind::NotThere,
        (None, _) => Kind::NotHere,
    };
    let toll = leg.toll as f64 * common.pays_t[good] as f64;
    let laid_out = here + way.pounds;
    let safe = crate::stores::usual(look, common, usual, to, good, there, laid_out);
    let weeks = way.weeks + safe;
    let keeps = keeping(look, usual, to, good, there) * weeks;
    let spoils = (7.0 * g.spoils_a_day + crate::thieves::take(look, to) / rate::WEEKS_IN_YEAR) * weeks;
    let shop = counter(look, common, to, good);
    let had = h.offered.a_week().0;
    let before = there - laid_out * (1.0 + keeps) - shop;
    let taken = if before > 0.0 {
        let (wants, uses) = (common.wanted(&t, there - before), common.wanted(&h, here));
        closes(before, there, wants, here, uses, h.offered, [common.bends(look, to, good, wants[0]), common.bends(look, from, good, uses[0])]).0
    } else { 0.0 };
    // Each load has its waybill, and goes when there is some weeks' worth of it.
    let a_load = had.min(taken) * (2.0 + safe);
    let papers = if a_load > 0.0 { look.given(&LOT_HOURS) * wage(look, common, from, common.labourer) / a_load } else { 0.0 };
    let left = before - papers;
    Some(Between {
        good, from, to, kind, here, there,
        way: [way.pounds - toll, toll, laid_out * spoils, laid_out * (keeps - spoils), shop + papers],
        km: leg.km as f64,
        left, had, taken,
        road: common.crowd(to, good).road,
        says: Vec::new(),
    })
}

impl House {
    fn will_take(&self, look: &Look, common: &Common) -> Vec<(GoodId, TownId, TownId)> {
        if self.gone.is_some() { return Vec::new(); }
        let mut found = self.finds(look, common, &neighbours(common, look, self.home()));
        found.truncate(self.starts(look, common));
        found.into_iter().map(|g| (g.good, g.from, g.to)).collect()
    }

    /// What this house says to a gap, and what it has sold of it there in a week. None if it has no desk in either town.
    fn says(&self, look: &Look, common: &Common, b: &Between) -> Option<(MerchantId, TownId, Says, f64)> {
        let (from, to) = (self.desk_in(b.from), self.desk_in(b.to));
        if from.is_none() && to.is_none() { return None; }
        let sells = to.and_then(|d| self.find(b.good, d as u8).ok()).map_or(0.0, |s| self.shelves[s].goes as f64);
        Some((self.id, self.home(), self.why_not(look, common, b, from, to), sells))
    }

    fn why_not(&self, look: &Look, common: &Common, b: &Between, from: Option<usize>, to: Option<usize>) -> Says {
        let home = self.home();
        let other = if home == b.from { b.to } else { b.from };
        if home != b.from && home != b.to { return Says::LooksElsewhere; }
        if common.is_forbidden(b.from, b.good) || common.is_forbidden(b.to, b.good) { return Says::MayNot; }
        let ware = look.facts.ware(Ware::Good(b.good));
        let (here, there) = (line(look, b.from, ware), line(look, b.to, ware));
        let shelf = |d: Option<usize>| d.and_then(|d| self.find(b.good, d as u8).ok());
        let looks = || match self.gap(look, common, b.good, b.from, &here, b.to, &there) {
            Err(why) => Err(why),
            Ok(g) => {
                let (worth, coin) = self.first_weeks(&g, self.lays_out(look) / look.given(&STARTS).max(1.0), look, common);
                Err(if worth >= 1.0 && coin < 0.1 { Says::NoCoin } else if worth * coin < 1.0 { Says::TooLittle } else { return Ok(()) })
            }
        };
        let dealing = shelf(to).filter(|s| self.shelves[*s].sells > 0.0).zip(shelf(from).filter(|s| self.shelves[*s].buys));
        let Some((sells, buys)) = dealing else {
            // He does not bring it from there yet.
            if !self.families.iter().any(|f| common.families.get(*f as usize).is_some_and(|f| f.goods.contains(&b.good))) { return Says::OtherTrade; }
            if !neighbours(common, look, home).contains(&other) { return Says::LooksElsewhere; }
            return looks().map_or_else(|why| why, |_| Says::Begins);
        };
        let (Some(f), Some(t)) = (from, to) else { return Says::NoDesk };
        if self.desks[f].open().is_none() || self.desks[t].open().is_none() { return Says::NoDesk }
        let Some(way) = common.way(look, b.from, b.to, b.good, b.there) else { return Says::NoWay };
        if way.waits > look.given(&CLEARS_DAYS) { return Says::WaitsForCarter; }
        let Some(p) = self.pull(sells, b.from, look, common) else { return Says::NoWay };
        // A shelf that is full there says more than what he means to do: he has it, and asks what the others ask.
        if self.lies(look, sells) >= look.given(&AS_GOOD_AS_ALL) * self.shelves[sells].want.max(1e-9) as f64 { return Says::ShelfFull; }
        if p.lacks <= 0.5 * p.lot || p.lacks <= 0.0 { return looks().map_or_else(|why| if why == Says::OthersAtIt { why } else { Says::ShelfFull }, |_| Says::Grows); }
        let s = &self.shelves[buys];
        let Some(costs) = here.price.or(here.next).map(Price::to_f64) else { return Says::NoneOffered };
        let goes = self.consignment(buys, &p, self.lies(look, buys));
        if goes > 0.0 && p.top > 0.0 {
            // What `send_on` cuts a load by. It is that which keeps the gap open where what is left of the load is less than
            // would close the gap in a week: a house may well mean to send more than anybody there would buy.
            let as_good_as_all = goes.min(b.taken) * look.given(&AS_GOOD_AS_ALL);
            let coin = self.desks[f].open().map_or(0.0, |(purse, _)| look.books.can_pay(purse).to_f64());
            // What the first has no room for the others may take.
            let room: f64 = common.ways(look, b.from, b.to, b.good, b.there).filter(|w| w.waits <= look.given(&CLEARS_DAYS) && w.pounds - way.pounds < p.top).map(|w| w.room).sum();
            return if room < as_good_as_all { Says::FewCarts } else if coin < way.pounds * as_good_as_all { Says::NoCoin } else { Says::Sends };
        }
        if p.top <= costs { return Says::WontLast; }
        if !here.offered.is_some() { return Says::NoneOffered; }
        let coin = self.spare(look, f).to_f64() * look.given(&ONE_DAY);
        if coin < 0.25 * p.lacks.min(p.lot.max(1e-9)) * costs && !self.trust.a_month.is_some() { return Says::NoCoin; }
        if look.day - s.stirred <= 21 { Says::Sends } else { Says::Outbid }
    }
}

impl Trade {
    /// Why a good costs what it does in each town that sells it: what it costs in the town from which it
    /// could be had for least, and what stands between. For the page of the good.
    pub(crate) fn why_dear(&self, look: &Look, good: GoodId) -> Vec<(TownId, Said)> {
        let usual = Habit::draw(look.givens, look.chance, look.given(&cost::WAITING), 0.0);
        let common = &self.common;
        // By what it went for over the last month, which is what stands on the page of each town: by the last market alone a town was named as cheaper whose own page said that it was dearer.
        let shown = |t: TownId| line(look, t, look.facts.ware(Ware::Good(good))).went_for().map(Price::to_f64);
        let mut out = Vec::new();
        for (to, _) in look.board.towns_alive().filter(|(t, _)| line(look, *t, look.facts.ware(Ware::Good(good))).going.is_some()) {
            let from = neighbours(common, look, to).into_iter().filter_map(|from| between_at(look, common, &usual, good, [from, to], [shown(from)?, shown(to)?])).filter(|b| !matches!(b.kind, Kind::NotHere | Kind::NotThere));
            // Of the towns that have it for less the one from which bringing it leaves most, or takes least. Only where there is none it is as cheap as anywhere.
            let less = |b: &Between| b.here < b.there;
            let Some(mut b) = from.max_by(|a, b| less(a).cmp(&less(b)).then(a.left.total_cmp(&b.left)).then(b.from.cmp(&a.from))) else {
                out.push((to, Said::new("merchant.why.nobody_else")));
                continue;
            };
            if !less(&b) {
                out.push((to, Said::new("merchant.why.cheapest").with(Arg::Town(b.from))));
                continue;
            }
            b.says = self.houses.iter().filter(|h| h.gone.is_none()).filter_map(|h| h.says(look, common, &b)).collect();
            out.push((to, self.what_keeps(look, &b)));
        }
        out
    }

    fn what_keeps(&self, look: &Look, b: &Between) -> Said {
        let costs = |key: &'static str| Said::new(key).with(Arg::Town(b.from)).with(Arg::Price(Price::from_f64(b.here)));
        let km = Arg::Number(b.km, Unit::Kilometres);
        let margin = look.given(&market::MARGIN);
        if b.left <= margin * b.there {
            // The way takes all of it, and what of the way takes most?
            let [freight, toll, spoils, ..] = b.way;
            let whole: f64 = b.way.iter().sum();
            let straight = look.board.towns.get(b.from).zip(look.board.towns.get(b.to)).map_or(b.km, |(a, b)| a.middle.far(b.middle) / 1000.0);
            let leg = self.common.goes(look, b.from, b.to, b.good);
            let by_sea = leg.is_some_and(|l| l.on.iter().any(|on| look.facts.way_kinds[on.0].medium == facts::Medium::Sea));
            let dear = if look.facts.goods[b.good].travels == facts::Travels::OnFoot { 1.0 } else { self.asked_over(b) };
            let most = look.given(&MOST_OF_THE_WAY);
            return if spoils > most * whole {
                costs("merchant.why.spoils").with(km)
            } else if toll > most * whole {
                costs("merchant.why.toll").with(km)
            } else if freight > most * whole && dear > 1.5 {
                costs("merchant.why.carts").with(km).with(Arg::Number(dear, Unit::Ratio))
            } else if freight > most * whole && by_sea {
                costs("merchant.why.sea").with(km)
            } else if freight > most * whole && b.km > look.given(&GOES_ROUND) * straight {
                costs("merchant.why.round").with(km).with(Arg::Number(straight, Unit::Kilometres))
            } else {
                costs("merchant.why.way").with(km)
            };
        }
        // Something would be left over. Whoever is nearest to doing it speaks for all.
        let says = |of: &[Says]| b.says.iter().any(|s| of.contains(&s.2));
        let a_month = Arg::Amount(b.good, Amount::from_f64(b.says.iter().map(|s| s.3).sum::<f64>() * rate::WEEKS_IN_MONTH));
        if says(&[Says::Sends, Says::Grows, Says::OthersAtIt]) {
            // What really came in the last month, from anywhere. What all of them mean to sell there is a good deal more: some have not the coin for it.
            let came: ByMonth<Amount> = look.board.flows.iter().filter(|f| f.good == b.good && f.to == b.to).map(|f| f.a_month).sum();
            costs("merchant.why.sends").with(Arg::Amount(b.good, came.0))
        } else if says(&[Says::ShelfFull]) {
            costs("merchant.why.asks").with(a_month)
        } else if says(&[Says::WaitsForCarter, Says::FewCarts]) {
            costs("merchant.why.waits")
        } else if says(&[Says::NoneOffered, Says::Outbid]) {
            costs("merchant.why.none_there")
        } else if says(&[Says::Begins, Says::Busy, Says::NoDesk]) {
            costs("merchant.why.begins")
        } else if says(&[Says::NoCoin]) {
            costs("merchant.why.no_coin")
        } else if says(&[Says::MayNot]) {
            costs("merchant.why.may_not")
        } else if says(&[Says::TooLittle, Says::WontLast, Says::NoPrice]) {
            costs("merchant.why.not_worth")
        } else {
            costs("merchant.why.nobody_deals")
        }
    }

    /// How many times their cost the carriers ask who would take it.
    fn asked_over(&self, b: &Between) -> f64 {
        let of = |town: TownId| self.common.hauler(town).and_then(|h| self.carriers.get(h.at as usize)).and_then(|c| {
            let leg = self.common.leg(b.from, b.to, false)?;
            leg.on.iter().max_by(|x, y| x.1.total_cmp(&y.1)).and_then(|on| c.work.get(on.0.index())).map(|w| w.dear as f64)
        });
        [of(b.from), of(b.to)].into_iter().flatten().fold(f64::INFINITY, f64::min).clamp(1.0, 1e6)
    }
}
