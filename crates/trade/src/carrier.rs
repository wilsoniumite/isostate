//! The carriers of a town: its carters, bargemen, train crews and lorry drivers, counted
//! together as small shops are.
//!
//! Merchants hand them loads and pay the freight before the cart leaves. Out of that they
//! pay tolls, hire hands, and buy feed, fuel and vehicles, all in their own town's markets
//! like everybody else. What is used up is taken out of their yard week by week, so no
//! tonne goes anywhere without oats eaten or coal burnt for it.
//!
//! Loads that come faster than hands and horses can take them wait. That is seen at once by
//! whoever sends: the load takes longer and costs more, so fewer are sent, while the
//! carriers hire more. The two pull against each other and meet.

use crate::common::{Common, alive, heads, line, price_of, wage};
use crate::drives::{Aside, Driver};
use crate::fares::{first_rounds, Fare, Kilometre, NO_WAY, NOBODY, Sees, driven, fares, in_yard, kilometre, loader, seen_from, worn_road};
use crate::given::*;
use crate::house::{Event, Out, RUN, SEATS};
use crate::legs::{Homeward, Inn, Leg, PLACES, person_toll, places, rides};
use crate::manger::Manger;
use crate::purses::{Partners, pay_owners, seek_owners};
use base::*;
use board::{Look, Opening, Takes, Tray};
use cost::roll::{Goes, Roll};
use books::{BookAct, Why};
use facts::{Carrier as Kind, Medium, Travels, Ware};
use judging::{Ahead, Lies};
use market::{Ask, Bid, Habit};
use serde::{Deserialize, Serialize};
use ways::WayAct;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct Carrier {
    pub id: MerchantId,
    pub key: Key,
    pub town: TownId,
    pub habit: Habit,
    pub since: Day,
    pub gone: Option<Day>,
    pub purse: Option<PurseId>,
    pub store: Option<StoreId>,
    pub first_coin: Coin,
    /// Whose money set it up, until that has come.
    pub from: Option<MerchantId>,
    /// By kind of way.
    pub fares: Vec<Fare>,
    /// Whose vehicles stand in the yard, for loads and for people, the one that is cheapest to run first; and what stood there when that was reckoned.
    pub ranks: Vec<[Vec<u8>; 2]>,
    pub stood: Vec<GoodId>,
    pub repriced: bool,
    /// Done in a day, gliding over a month; taken on today; and since the last week's end. The people of the week are kilometres of seats that stood
    /// ready on the last market day, and its `sound` says which part of the coaches, trains and cars for them stands in the yard.
    pub work: Vec<Work>,
    pub today: Vec<Work>,
    pub week: Vec<Work>,
    /// Hours a day behind cattle, gliding, and today's.
    pub walks: [f32; 2],
    /// Between here and each town to which its carts go: what they took out and what they brought home.
    pub homes: Vec<Home>,
    pub jobs: Roll,
    /// Hours of work that wait, and how many days that is.
    pub waits_h: f32,
    pub wait_days: f32,
    /// How often there was no coin for hands and horses, and weeks of what they cost that stay in the purse since
    /// ([`crate::stores`]).
    pub broke: judging::Short,
    pub purse_weeks: f32,
    /// Of the hours that wait, those behind cattle that walk; and how many days a drove waits for a drover.
    pub drove_h: f32,
    pub drove_days: f32,
    /// How much of its last weeks' work had feed, fuel and vehicles enough: on each kind of way,
    /// and on all of them together by the hours that go into each.
    pub fed_on: Vec<f32>,
    pub fed: f32,
    /// Sails, ropes and tyres that ought to have been renewed: goods, and how much of each. And how well it goes on
    /// each kind of way with what is worn: 1 for half a year, and then less.
    pub owed: Vec<(GoodId, f32)>,
    pub worn_on: Vec<f32>,
    /// Owed to the owners of ways.
    pub tolls: Vec<(LinkId, f32)>,
    /// And to the carriers of other towns for what went with their trains and boats.
    pub owes: Vec<(TownId, f32)>,
    /// The round through the villages: pounds for a tonne, days that something waits before it is
    /// taken along, and tonnes a day, gliding over a month, and today's. It goes by cart, and no
    /// missing boat holds it up.
    pub round: f32,
    pub round_waits: f32,
    pub rounds: [f32; 2],
    /// Passenger-kilometres sold in a week, gliding, and since the last market.
    pub journeys: f32,
    pub sold: f32,
    /// Kilometres in an hour that somebody comes who buys a seat here, waiting counted.
    pub pace: f32,
    pub reckons: u8,
    /// Pounds in its purse beyond what the yard needs, by its last week.
    pub spare: f32,
    /// Until when it waits for partners, if it has asked for some.
    pub asked: Option<Day>,
    /// Tonnes and kilometres a year that it has always carried, to other towns and out to the
    /// villages: a carrier of the old country has a yard full of horses and carts for them. Until
    /// that yard is there.
    pub always: [f64; 2],
}

/// On one kind of way.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct Work {
    /// Tonne-kilometres, climbing put in as length.
    pub km: f32,
    /// Tonnes put on or taken off.
    pub loads: f32,
    /// Kilometres of people carried.
    pub people: f32,
    /// Kilometres of people of other towns that go with its trains and coaches ([`Aside`]).
    pub others: f32,
    /// Hands' hours of loads that wait to go there, and days until one handed in today leaves.
    pub waits_h: f32,
    pub wait_days: f32,
    /// Which part of the horses and vehicles for it stands in the yard. Nought: not one of the
    /// vehicles.
    pub sound: f32,
    /// Hands' hours a day of such loads for which it has vehicles and beasts, if they all went there or on the other ways on which the same
    /// carts go. Nought where it has none, and neighbours have none to lend either.
    pub could_h: f32,
    /// And hours of loads for which there is coal or oil in the yard, where it takes some.
    pub fuel_h: f32,
    /// How many times its cost he asks there, at least once. More loads than carts, and those go to whom it is worth most.
    pub dear: f32,
    /// The same hours by the place that was paid for on the cart ([`PLACES`]), what is handed in for each in a day, gliding over a month, and today's.
    pub queue: [f32; PLACES],
    pub comes: [f32; PLACES],
    pub new: [f32; PLACES],
    /// What he tells whoever comes to him today: how long his load would wait at each place, and hands' hours of loads that he would
    /// still promise to take within [`CLEARS_DAYS`].
    pub inn: Inn,
    /// Tonne-kilometres a day, gliding, that would have gone there and went by a dearer way or stayed at home because no train, boat or lorry had room; and today's.
    pub lost: f32,
    pub new_lost: f32,
    /// Of what went there in the last week, that for which nothing stood in the yard. By cart a neighbour's does it; where no neighbour has one to lend it is nought.
    pub bare: f32,
    /// Kilometres of people a day that its trains and coaches could do beside those of its own town.
    pub idle: f32,
    /// Tonne-kilometres and kilometres of people a day for which it keeps vehicles. Boats that lie in the
    /// ice are kept for the spring, though nothing is carried in them.
    pub yard: [f32; 2],
}

/// Carts that go to one town and come home again.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct Home {
    pub town: u32,
    /// Tonnes a day, gliding over a month, taken there and brought home beside the half load that everybody reckons with; and today's.
    pub out: f32,
    pub back: f32,
    pub today: [f32; 2],
    /// Tonnes that are promised for the way home and wait for a cart to go that way.
    pub booked: f32,
    /// What part of the fare for the way he asks of them.
    pub part: f32,
}

/// What a carrier has to have for the work it does.
#[derive(Clone, Debug, Default)]
struct Needs {
    /// Working hours a day of each trade.
    hours: Vec<(TradeId, f64)>,
    /// Used up in a day, and standing in the yard.
    goods: Vec<(GoodId, f64, f64)>,
}

/// Hours a day for which a yard has carts on its first day, before anybody has looked it over: more than it ever has hands for.
const ALL_THERE_IS: f32 = 1.0e9;
/// A hair more than anything he bids himself, so that he never buys his own horse.
const MORE_THAN_BID: f64 = 1.001;
/// What is carried fades by a part a day and never comes to nothing by itself. Under a metre or a kilogram a day nobody goes there any more. In a country of 1917 a railway on
/// which nobody drove had 4e-43 kilometres left; weighed by those the mean of all fares came to one pound for a kilometre, a hundred times what a horse asks, and nobody ever laid
/// another. And the barges of a dead canal lay in the yard for ever, and what a horse would have saved on it was what he gave for horses.
const NOTHING: f32 = 1.0e-3;
/// Pounds at which a price is tried to see how much of it there is in a kilometre: more than any butcher gives.
const FAR_UP: f64 = 1000.0;

impl Carrier {
    pub fn new(look: &Look, id: MerchantId, key: Key, town: TownId, habit: Habit) -> Carrier {
        let kinds = look.facts.way_kinds.len();
        Carrier {
            id,
            key,
            town,
            habit,
            since: look.day,
            gone: None,
            purse: None,
            store: None,
            first_coin: Coin::NONE,
            from: None,
            fares: Vec::new(),
            ranks: Vec::new(),
            stood: Vec::new(),
            repriced: false,
            work: vec![Work { sound: 1.0, dear: 1.0, could_h: ALL_THERE_IS, fuel_h: ALL_THERE_IS, ..Work::default() }; kinds],
            today: vec![Work::default(); kinds],
            week: vec![Work::default(); kinds],
            walks: [0.0; 2],
            homes: Vec::new(),
            jobs: Roll::default(),
            waits_h: 0.0,
            wait_days: 0.0,
            broke: Default::default(),
            purse_weeks: 1.0,
            drove_h: 0.0,
            drove_days: 0.0,
            fed_on: vec![1.0; kinds],
            fed: 1.0,
            owed: Vec::new(),
            worn_on: vec![1.0; kinds],
            tolls: Vec::new(),
            owes: Vec::new(),
            round: 0.0,
            round_waits: 0.0,
            rounds: [0.0; 2],
            journeys: 0.0,
            pace: 0.0,
            sold: 0.0,
            reckons: (key.0 % 7) as u8,
            spare: 0.0,
            asked: None,
            always: [0.0; 2],
        }
    }
    pub fn party(&self) -> Party { Party::Merchant(self.id) }
    /// What it asks beside its cost while loads are waiting.
    pub fn rush(&self, look: &Look) -> f64 { look.given(&RUSH) * self.wait_days as f64 / 7.0 }

    /// Hours of work that its hands can do in a day, if so large a part of them has a cart and
    /// a horse to do it with.
    fn able(&self, look: &Look, fed: f64) -> f64 {
        ((self.jobs.hours() * fed + look.given(&FAMILY_HOURS)) * look.given(&UNDER_WAY)).max(1.0)
    }

    /// Loads handed over today, to be taken `out` from here to the other town or to be fetched from there. `turned` where the way was reckoned in the other
    /// direction. `home` is one for a cart that comes back half empty
    /// anyhow: beside the lifting it takes only what a laden cart takes more than an empty one, and it leaves with the next.
    ///
    /// Gives back what of it goes with the trains or boats of another town ([`crate::drives`]): they have their part of the freight for it.
    #[allow(clippy::too_many_arguments)]
    pub fn take_on(&mut self, look: &Look, common: &Common, (leg, turned): (&Leg, bool), out: bool, there: TownId, good: GoodId, tonnes: f64, place: u8, home: bool) -> Vec<Aside> {
        let g = &look.facts.goods[good];
        if g.travels == Travels::OnFoot {
            let beasts = tonnes / g.weight_t.max(1e-6);
            let hours = beasts * leg.km as f64 / look.given(&DROVE_KM_HOUR) / look.given(&DROVE);
            self.walks[1] += hours as f32;
            self.drove_h += hours as f32;
            return Vec::new();
        }
        let (on, all_hours) = if turned { (&leg.home.on, leg.home.hours) } else { (&leg.on, leg.hours) };
        let more = if home { look.given(&LADEN) } else { 1.0 };
        let drives = common.drives.get(self.town);
        let of = |kind: WayKindId| drives.and_then(|d| d.get(kind.index()));
        // The hours of the whole way fall on its kinds of way by what a tonne costs there.
        let part = |on: &(WayKindId, f32, f32), more: f64| of(on.0).map(|d| &d.fare).or(self.fares.get(on.0.index())).map_or(0.0, |f| more * on.1 as f64 * f.hours_km as f64 + on.2 as f64 * f.hours_load as f64);
        let parts: Vec<f64> = on.iter().map(|on| part(on, more)).collect();
        let whole = on.iter().map(|on| part(on, 1.0)).sum::<f64>();
        let place = if home { PLACES - 1 } else { (place as usize).min(PLACES - 1) };
        let (mut asides, mut owes) = (Vec::new(), Vec::new());
        // A load that goes home with a cart pays less for it.
        let pays = if home { self.homes.iter().find(|h| h.town == there.0).map_or(1.0, |h| h.part as f64) } else { places(look)[place] };
        for ((kind, km, loads), part) in on.iter().zip(parts) {
            let hours = tonnes * all_hours as f64 * if whole > 0.0 { part / whole } else { 1.0 / on.len() as f64 };
            let (km, loads) = (tonnes * *km as f64 * more, tonnes * *loads as f64);
            // With its own as long as there is room, and then with the next yard that has some.
            let other = |d: &Driver| d.loads.filter(|by| *by != self.town).or(d.then.filter(|_| !self.has_room_for(kind.index(), hours)));
            if let Some((by, fare)) = of(*kind).and_then(|d| Some((other(d)?, d.fare))) {
                asides.push(Aside { by, kind: *kind, km, loads, hours, place: place as u8, people: false });
                owes.push((by, ((km / more * fare.rate.tonne_km + loads * fare.rate.tonne_load) * pays) as f32));
                continue;
            }
            if let (Some(w), Some(t)) = (self.work.get_mut(kind.index()), self.today.get_mut(kind.index())) {
                w.hand_in(place, hours as f32);
                t.km += km as f32;
                t.loads += loads as f32;
            }
        }
        self.owes.extend(owes);
        let at = self.homes.iter().position(|h| h.town == there.0).unwrap_or_else(|| { self.homes.push(Home { town: there.0, part: 1.0, ..Home::default() }); self.homes.len() - 1 });
        let h = &mut self.homes[at];
        if home {
            h.today[1] += tonnes as f32;
            h.booked += tonnes as f32;
        } else if out {
            h.today[0] += tonnes as f32;
        }
        asides
    }

    /// Takes a part of the way for the carriers of another town, who pay at the end of the week.
    pub fn take_aside(&mut self, a: &Aside) {
        let k = a.kind.index();
        if a.people { self.today[k].others += a.km as f32; return; }
        self.work[k].hand_in(a.place as usize, a.hours as f32);
        self.today[k].km += a.km as f32;
        self.today[k].loads += a.loads as f32;
    }

    /// Tonne-kilometres of loads that would have gone by rail or by water, if he had a train or a boat for them.
    pub fn misses(&mut self, kind: WayKindId, km: f64) { self.work[kind.index()].new_lost += km as f32; }

    /// Once a day: how many of its carts come home with room on them. And once a week what is asked for that: less from week to
    /// week while they come home half empty, down to what a load costs the horse, and more again when they are full.
    fn go_home(&mut self, look: &Look, weekly: bool) {
        let (half, least, step) = (look.given(&GOES_HOME_EMPTY), look.given(&LADEN), 1.0 + self.habit.step.max(0.0));
        for h in &mut self.homes {
            let [out, back] = std::mem::take(&mut h.today);
            h.out += (out - h.out) / rate::MONTH as f32;
            h.back += (back - h.back) / rate::MONTH as f32;
            let room = h.out as f64 * half;
            h.booked = (h.booked as f64 - room).max(0.0) as f32;
            if weekly {
                // More promised than goes within a week: full. Else by the room that is left.
                let full = if h.booked as f64 > 7.0 * room { 1.0 } else if room > 0.0 { (2.0 * h.back as f64 / room - 1.0).clamp(-1.0, 1.0) } else { 1.0 };
                h.part = (h.part as f64 * maths::pow(step, full)).clamp(least, 1.0) as f32;
            }
        }
        self.homes.retain(|h| h.out > 1e-4 || h.back > 1e-4 || h.booked > 1e-4);
    }

    /// The same for the board of the inn in the other towns.
    pub fn homeward(&self, look: &Look) -> Vec<Homeward> {
        let (half, clears) = (look.given(&GOES_HOME_EMPTY), look.given(&CLEARS_DAYS));
        self.homes.iter().filter(|h| h.out > 1e-3).map(|h| {
            let room = h.out as f64 * half;
            Homeward { from: h.town, part: h.part, room_t: (room * clears - h.booked as f64).max(0.0) as f32, wait_days: (h.booked as f64 / room) as f32 }
        }).collect()
    }

    /// The track that carts have worn, and what it costs this carrier to go there.
    fn track(&self, look: &Look) -> Option<(usize, Fare)> {
        let k = worn_road(look, &self.fares)?;
        Some((k, self.fares[k]))
    }

    /// What a tonne costs between the town and its villages, over the mean of the way. Asked
    /// anew each day: while loads wait it is dearer, up to a week of them. Beyond that whoever
    /// has a cart goes himself, and his own time costs him about as much. So what merchants give
    /// in a hurry is not asked of villagers.
    fn round_costs(&self, look: &Look) -> f64 {
        let Some((k, f)) = self.track(look) else { return 0.0 };
        let km = look.board.towns.get(self.town).map_or(0.0, |t| t.way_km as f64);
        let own = f.rate.tonne_km / (self.work[k].dear as f64).max(1.0);
        (own * km + 2.0 * f.rate.tonne_load) * (1.0 + look.given(&RUSH) * (self.round_waits as f64 / 7.0).min(1.0))
    }

    /// Villagers have paid for what was brought out to them and taken to town. What they paid
    /// says how much it was. It is work like any other, and hands and horses are hired for it.
    pub fn went_round(&mut self, look: &Look, coin: Coin) {
        let each = look.board.carters.get(self.town).map_or(0.0, |c| c.tonne as f64);
        let (Some((kind, f)), true) = (self.track(look), each > 0.0) else { return };
        let tonnes = coin.to_f64() / each;
        let km = tonnes * look.board.towns.get(self.town).map_or(0.0, |t| t.way_km as f64);
        self.today[kind].km += km as f32;
        self.today[kind].loads += (2.0 * tonnes) as f32;
        self.work[kind].hand_in(0, (km * f.hours_km as f64 + 2.0 * tonnes * f.hours_load as f64) as f32);
        self.rounds[1] += tonnes as f32;
    }

    pub fn day(&mut self, look: &Look, common: &Common, out: &mut Out) {
        self.rounds = [self.rounds[0] + (self.rounds[1] - self.rounds[0]) / rate::MONTH as f32, 0.0];
        // What waited is a day's work less, and yesterday's loads go into the month's mean. The
        // hands go to every way by what waits there, and do as much on each as it has feed for; and no more
        // gets away than the carts and boats can take that stand in the yard. Where half the boats are missing
        // half of a usual day's work gets away by water, and the carts go on as they did.
        //
        // Droves go first, for beasts that wait eat all the same: they need nobody's cart, only hands, and
        // get up to so many of them while carts are waiting too.
        let hands = self.able(look, 1.0);
        let carts = self.work.iter().map(|w| w.waits_h as f64).sum::<f64>();
        let walks = (self.drove_h as f64).min(if carts > 0.0 { look.given(&DROVERS) * hands } else { hands });
        self.drove_days = if self.drove_h > 0.0 { (self.drove_h as f64 / walks.max(1e-9) - 1.0).max(0.0) as f32 } else { 0.0 };
        self.drove_h = (self.drove_h as f64 - walks).max(0.0) as f32;
        let rest = 1.0 - walks / hands;
        let whole = carts;
        let able: Vec<f64> = self.fed_on.iter().map(|fed| self.able(look, *fed as f64) * rest).collect();
        // What was taken on since the yard was looked over is to be burnt for as well.
        let fuel: Vec<f64> = self.work.iter().zip(&self.today).zip(&self.fares).map(|((w, t), f)| w.fuel_h as f64 - t.km as f64 * hours_of_km(look, f)).chain(std::iter::repeat(f64::INFINITY)).take(self.work.len()).collect();
        let clears = look.given(&CLEARS_DAYS);
        // Whoever has paid for a better place goes first, today and on every day until the others are gone. So a load at the end of the line waits
        // for all that stand before it, and for those that will still come and go past it. Hours that wait at each place or before it, on all ways.
        let before: [f64; PLACES] = std::array::from_fn(|n| self.work.iter().map(|w| w.queue[n..].iter().map(|q| *q as f64).sum::<f64>()).sum());
        let passes: [f64; PLACES] = std::array::from_fn(|n| self.work.iter().map(|w| w.comes[n + 1..].iter().map(|c| *c as f64).sum::<f64>()).sum());
        // The same carts go on the path as on the road, wherever loads wait. When each way had only as much of them as it had been used of late, the
        // last sacks for a path that nobody had taken for some months waited for millions of days beside a yard full of carts, and because they did
        // nobody ever sent anything there again.
        let same = self.same_carts(look);
        let on_them = |k: usize, of: &dyn Fn(&Work) -> f64| self.work.iter().zip(&same).filter(|(_, s)| **s == same[k]).map(|(w, _)| of(w)).sum::<f64>();
        let sum = |q: &[f32]| q.iter().map(|q| *q as f64).sum::<f64>();
        let line: Vec<[(f64, f64); PLACES]> = (0..self.work.len()).map(|k| std::array::from_fn(|n| (on_them(k, &|w| sum(&w.queue[n..])), on_them(k, &|w| sum(&w.comes[n + 1..]))))).collect();
        for (((w, able), line), fuel) in self.work.iter_mut().zip(able).zip(line).zip(fuel) {
            for (c, new) in w.comes.iter_mut().zip(std::mem::take(&mut w.new)) { *c += (new - *c) / rate::MONTH as f32; }
            let could = w.could_h as f64;
            // Hands go where the loads are. So he can promise what all of them do in those days less all that waits, and
            // no more than the boats or carts for this way take less what waits for them; and as much where hardly
            // anything waits as where nothing does. By the few hands that a last sack on the quay
            // has today a port would never again take a load for its ships. And no more than there is coal for: a family pulls a cart itself when the oats are gone, and no train.
            for (n, (here, ahead)) in line.into_iter().enumerate() {
                let left = |does: f64, passes: f64| (does - passes).max(0.05 * does);
                w.inn.room_h[n] = (able * clears - before[n]).min(could * clears - here).min(fuel).max(0.0) as f32;
                w.inn.wait_days[n] = if here > 0.0 { ((before[n] / left(able, passes[n])).max(here / left(could, ahead)) - 1.0).clamp(0.0, rate::YEAR) as f32 } else { 0.0 };
            }
            w.inn.few = (could * clears - line[0].0).min(fuel) < able * clears - before[0];
            if w.waits_h <= 0.0 {
                w.wait_days = 0.0;
                continue;
            }
            let days = (whole / able).max(line[0].0 / could);
            let mut goes = w.waits_h as f64 * (1.0 / days.max(1e-9)).min(1.0);
            // Nobody is taken on who would wait longer than [`CLEARS_DAYS`], and on the day that he was promised his load is there ([`crate::sending`]). So by then it has left the inn as well, also from the last place, whoever has
            // come past it since. When the cheapest places were only served after all others they never were: in the largest town of a country of 1836 three hundred thousand hours of loads stood in the book that had long been
            // delivered. For their sake nobody was taken on at the two lowest fares for years, merchants heard of a wait of two hundred and sixty days and sent no corn, and the fare by sea rose week after week to twelve thousand times its cost.
            for q in &mut w.queue {
                let due = *q as f64 / clears.max(1.0);
                *q = (*q as f64 - due) as f32;
                goes -= due;
            }
            goes = goes.max(0.0);
            // The rest of the day's work, from the best place down.
            for q in w.queue.iter_mut().rev() {
                let now = goes.min(*q as f64);
                *q = (*q as f64 - now) as f32;
                goes -= now;
            }
            w.waits_h = w.queue.iter().sum();
            // With nothing to go with it waits until it is given away to somebody else.
            w.wait_days = if w.waits_h > 0.0 { (days - 1.0).clamp(0.0, rate::YEAR) as f32 } else { 0.0 };
        }
        self.waits_h = (self.work.iter().map(|w| w.waits_h as f64).sum::<f64>() + self.drove_h as f64) as f32;
        self.wait_days = (self.waits_h as f64 / self.able(look, self.fed as f64)) as f32;
        for k in 0..self.work.len() {
            let t = std::mem::take(&mut self.today[k]);
            let (w, week) = (&mut self.work[k], &mut self.week[k]);
            for (mean, new) in [(&mut w.km, t.km), (&mut w.loads, t.loads), (&mut w.people, t.people), (&mut w.others, t.others)] {
                *mean += (new - *mean) / rate::MONTH as f32;
                if new <= 0.0 && *mean < NOTHING { *mean = 0.0; }
            }
            week.km += t.km;
            week.others += t.others;
            w.lost += (std::mem::take(&mut w.new_lost) - w.lost) / rate::MONTH as f32;
            if w.lost < NOTHING { w.lost = 0.0; }
            // Where ice has shut a part of its ways, only the rest says how much is carried now.
            let open = 1.0 - common.rests.get(self.town).and_then(|r| r.get(k)).copied().unwrap_or(0.0);
            for (yard, now) in w.yard.iter_mut().zip([w.km, w.people]) { *yard = if open >= 1.0 { now } else { (*yard + (now - *yard) / rate::MONTH as f32 * open).max(now) }; }
        }
        self.walks[0] += (self.walks[1] - self.walks[0]) / rate::MONTH as f32;
        self.walks[1] = 0.0;

        self.go_home(look, look.day.of_week() as u8 == self.reckons);

        // On the first day of all the towns are not on the board yet.
        let here = alive(look, self.town);
        // The first engine in the yard changes what he asks on the morning after it came, and so does the loss of the last.
        let stands = self.store.map_or(Vec::new(), |s| common.manger.vehicles().iter().copied().filter(|v| look.books.has(s, *v).is_some()).collect::<Vec<_>>());
        let others = stands != self.stood;
        self.stood = stands;
        self.repriced = here && (self.fares.is_empty() || others || look.turn(self.key, look.given(&FARES_DAYS) as i32, "fares"));
        if self.repriced {
            self.reckon_fares(look, common);
        } else if here && look.day.of_week() as u8 == self.reckons {
            // Between two reckonings he goes on asking the same, unless what he has to pay himself has moved
            // too far: oats in a dear spring, or hands at harvest.
            // And while more is brought to him than his carts can take he asks more from week to week, until those
            // stay at home whom it would hardly pay; and less again when they stand idle.
            // One answer for all roads and one for all waters, for it is the same horses that are lacking: with a price for
            // each, loads would go over to the path on the backs of five horses because there is no second for the cart.
            let medium = |k: usize| look.facts.way_kinds.rows()[k].medium;
            let waits: Vec<f64> = (0..self.work.len()).map(|k| self.work.iter().enumerate().filter(|(o, w)| medium(*o) == medium(k) && w.km > 0.5).map(|(_, w)| w.wait_days as f64).fold(0.0, f64::max)).collect();
            // Where nobody brings anything any more it is not the price that would help.
            let comes: Vec<bool> = (0..self.work.len()).map(|k| self.week.iter().zip(&self.work).enumerate().filter(|(o, _)| medium(*o) == medium(k)).map(|(_, (new, w))| new.km as f64 - 0.5 * 7.0 * w.km as f64).sum::<f64>() > 0.0).collect();
            // And never more than men with a handcart would ask, who are to be had everywhere: beyond that nobody waits for his horses.
            let by_hand = self.by_hand(look, common);
            for (((w, days), comes), most) in self.work.iter_mut().zip(waits).zip(comes).zip(by_hand) {
                let weeks = if comes { days / 7.0 } else { 0.0 };
                w.dear = (w.dear as f64 * maths::pow(1.0 + self.habit.step.max(0.0), (weeks - 1.0).min(1.0))).min(most).max(1.0) as f32;
            }
            let (now, _) = self.fares_now(look, common);
            let used = self.work.iter().map(|w| w.km > 0.0 || w.people > 0.0);
            let far = |a: f64, b: f64| (a - b).abs() > self.habit.holds * b;
            self.repriced = now.iter().zip(&self.fares).zip(used).any(|((n, o), used)| used && (far(n.rate.tonne_km, o.rate.tonne_km) || far(n.rate.tonne_load, o.rate.tonne_load) || far(n.seat_km as f64, o.seat_km as f64)));
            if self.repriced { self.fares = now; }
        }
        self.round_waits = self.track(look).map_or(0.0, |(k, _)| self.work[k].wait_days);
        self.round = self.round_costs(look) as f32;
        let Some((purse, store)) = self.purse.zip(self.store).filter(|_| here) else { return };
        if self.always != [0.0; 2] { self.first_yard(look, common, store, out); }
        let fleet = self.fleet(look, common);
        let needs = self.needs(look, common, &fleet);
        // What a yard is given on its first day is there tomorrow.
        if look.day > self.since { self.look_over(look, common, &fleet); }
        self.hire(look, common, &needs, purse, store, out);
        self.buy(look, common, &needs, purse, store, out);
        self.coaches(look, common, &fleet, purse, store, out);
        self.trams(look, common, &fleet, purse, store, out);
        if look.day.of_week() as u8 == self.reckons {
            self.reckon(look, common, &fleet, &needs, purse, store, out);
        }
    }

    /// The yard of a carrier in an old country: vehicles, horses and some weeks of feed for what it
    /// has always carried. One part went to the towns round about, much to a large one and little to
    /// a distant one, by the roads and the rivers that lead there. The other is the round through the
    /// villages. Nobody could buy so many in one week, and without a cart nothing moves.
    fn first_yard(&mut self, look: &Look, common: &Common, store: StoreId, out: &mut Out) {
        // Not before the ways out of the town have been looked for. There may be none.
        if look.board.routes.get(self.town).is_none_or(|r| r.loads.is_empty()) { return; }
        let [between, round] = std::mem::take(&mut self.always).map(|km| km / rate::YEAR);
        let legs: Vec<(&Leg, f64)> = common.legs.get(self.town).into_iter().flatten().filter(|l| !l.pipe && l.km > 0.0).map(|l| (l, heads(look, TownId(l.to)) / (l.tonne as f64).max(1e-6))).collect();
        let whole: f64 = legs.iter().map(|(l, pull)| pull * l.km as f64).sum();
        for (leg, pull) in legs.into_iter().filter(|_| whole > 0.0) {
            let tonnes = between * pull / whole;
            for (kind, km, loads) in &leg.on {
                if let Some(w) = self.work.get_mut(kind.index()) {
                    w.km += (tonnes * *km as f64) as f32;
                    w.loads += (tonnes * *loads as f64) as f32;
                }
            }
        }
        if let Some((k, _)) = self.track(look) {
            let way = look.board.towns.get(self.town).map_or(0.0, |t| t.way_km as f64);
            self.work[k].km += round as f32;
            self.work[k].loads += (2.0 * round / if way > 0.0 { way } else { look.given(&HAUL_KM) }) as f32;
        }
        let weeks = look.given(&FEED_WEEKS);
        // What people of the time buy when they buy one: nobody has anything in the yard yet by which to choose.
        let of_old = Fleet { on: self.fares.iter().map(|f| f.buys.map(|at| if at == NOBODY { Vec::new() } else { vec![(at, 1.0)] })).collect(), takes: Vec::new() };
        // Whoever keeps an engine or a ship keeps a whole one, if it stands idle for most of the week, and lends it out. A country that had as many hundredths of one as its usual loads take
        // had no boat for the first load more than usual, and nobody builds a hundredth of a ship.
        let lent = |g: GoodId| look.facts.way_kinds.rows().iter().flat_map(|k| &k.carriers).any(|c| c.vehicle == Some(g) && cost::lent(look, c));
        let whole = |g: GoodId, n: f64| if common.manger.vehicles().contains(&g) && n > 0.0 && !lent(g) { n.ceil() } else { n };
        let gives: Vec<(GoodId, Amount)> = self.needs(look, common, &of_old).goods.iter().map(|(good, a_day, stands)| (*good, Amount::from_f64(whole(*good, a_day * 7.0 * weeks + stands)))).filter(|g| g.1.is_some()).collect();
        if !gives.is_empty() { out.tray.book(self.party(), 0, BookAct::Run { store, takes: Vec::new(), gives, why: Why::ByHand, rest: books::Rest::Usual }); }
    }

    pub(crate) fn reckon_fares(&mut self, look: &Look, common: &Common) { (self.fares, self.ranks) = self.fares_now(look, common); }
    fn fares_now(&self, look: &Look, common: &Common) -> (Vec<Fare>, Vec<[Vec<u8>; 2]>) {
        let store = self.store;
        let has = |g: GoodId| store.is_some_and(|s| look.books.has(s, g).is_some());
        let (mut fares, ranks) = seen_from(look, common, self.town, self.habit.patience.max(0.0), &has, &self.drawn(look, common), |sees| {
            let ranks = look.facts.way_kinds.iter().map(|(id, kind)| [false, true].map(|people| in_yard(sees, id.index(), kind, people))).collect();
            (fares(sees, look.facts), ranks)
        });
        for (f, w) in fares.iter_mut().zip(&self.work).filter(|(f, _)| f.rate.tonne_km < NO_WAY) {
            f.rate.tonne_km *= (w.dear as f64).max(1.0);
            f.rate.tonne_m_up *= (w.dear as f64).max(1.0);
        }
        (fares, ranks)
    }

    /// On each kind of way, how many times as much as it costs him a tonne would cost whoever has neither cart nor beast: on his back, or on two wheels where there is a road. No end
    /// to it on the water.
    fn by_hand(&self, look: &Look, common: &Common) -> Vec<f64> {
        let kinds = look.facts.way_kinds.rows();
        seen_from(look, common, self.town, self.habit.patience.max(0.0), &|_| false, &self.drawn(look, common), |sees| {
            let bare = |c: &Kind| c.vehicle.is_none() && c.carries_t > 0.0 && c.burns.is_empty() && c.knows.iter().all(|i| (sees.knows)(*i));
            let hands = |k: usize| kinds[k].carriers.iter().filter(|c| bare(c)).map(|c| kilometre(sees, c).whole() / c.carries_t).fold(f64::INFINITY, f64::min);
            (0..kinds.len()).map(|k| {
                if kinds[k].medium != Medium::Road { return f64::INFINITY; }
                let Some(c) = self.sends(look, k, false).filter(|c| c.carries_t > 0.0) else { return f64::INFINITY };
                let place = self.fares.get(k).map_or(0, |f| f.rate.carrier as usize);
                hands(k) / (driven(sees, k, place, c).whole() / c.carries_t).max(1e-12)
            }).collect()
        })
    }

    /// Which of the facts' carriers it sends on a kind of way, for loads or for people.
    fn sends<'a>(&self, look: &Look<'a>, kind: usize, people: bool) -> Option<&'a Kind> {
        let fare = self.fares.get(kind)?;
        let at = if people { fare.rider } else { fare.rate.carrier };
        let facts: &'a facts::Catalogue = look.facts;
        if at == NOBODY { None } else { facts.way_kinds.rows().get(kind)?.carriers.get(at as usize) }
    }

    /// Tonne-kilometres on a kind of way for which there is coal or oil in the yard, beside those that were taken on since it was last burnt: it is taken out of the yard once a week. Each of
    /// those who go there has his own, and none does more than his part of `most`. That is all there is for a horse, which eats one thing or another, and for what comes by wire.
    fn has_fuel_for(&self, look: &Look, goes: &[(&Kind, f64)], kind: usize, most: f64) -> f64 {
        let Some(store) = self.store else { return 0.0 };
        let lies = |c: &Kind| c.burns.iter().filter(|b| look.facts.goods[b.0].burns.is_some() && keeps(look, b.0)).map(|(g, n)| look.books.has(store, *g).to_f64() / n.max(1e-12) * c.carries_t).fold(f64::INFINITY, f64::min);
        goes.iter().map(|(c, part)| (lies(c) - part * self.week[kind].km as f64).min(part * most).max(0.0)).sum()
    }

    /// Which part of the work each kind of beast does that stands in the yard.
    pub fn drawn(&self, look: &Look, common: &Common) -> Vec<f64> { self.store.map_or(Vec::new(), |s| common.manger.drawn(|g| look.books.has(s, g).to_f64())) }

    /// One of the facts' carriers with the beasts that stand in the yard before it, each team with its part of the way: horses alone where there
    /// are none yet.
    fn teams_of<'a>(&self, look: &Look<'a>, common: &'a Common, kind: usize, at: u8) -> Vec<(&'a Kind, f64)> {
        let facts: &'a facts::Catalogue = look.facts;
        let Some(c) = facts.way_kinds.rows().get(kind).and_then(|k| k.carriers.get(at as usize)) else { return Vec::new() };
        let drawn = self.drawn(look, common);
        let teams = common.manger.teams(kind, at as usize);
        // Oxen draw no coach.
        let work: f64 = teams.iter().zip(&drawn).map(|t| t.1).sum();
        if work <= 0.0 { return vec![(c, 1.0)]; }
        teams.iter().zip(drawn).filter(|t| t.1 > 0.0).map(|(t, part)| (t, part / work)).collect()
    }

    /// Tonne-kilometres, or kilometres of people, a day for which he would keep a yard on one kind of way. As long as he can ask more for a load than a way costs him
    /// that is for more than last month's loads: for those that would come if he asked no more than that. Whoever did not would
    /// see somebody else buy a horse.
    fn yard_km(&self, look: &Look, kind: usize, people: bool) -> f64 {
        let w = &self.work[kind];
        if people { w.yard[1].max(w.people) as f64 } else { w.yard[0].max(w.km) as f64 * maths::pow((w.dear as f64).max(1.0), look.given(&BEND)) }
    }

    /// What goes on each kind of way, for loads and for people: whose vehicles of those that stand in the yard, and which part of the work there each of them can
    /// do with the beasts that there are. What is cheapest to run goes first, and the cart takes what there is no lorry for yet. Every way has as large a part of them
    /// as it has of the work.
    fn fleet(&self, look: &Look, common: &Common) -> Fleet {
        let mut out = Fleet { on: vec![Default::default(); self.work.len()], takes: Vec::new() };
        let Some(store) = self.store else { return out };
        let horse = common.manger.beasts.first().map(|b| b.good);
        for (k, of) in self.ranks.iter().enumerate() {
            for (u, at) in [0, 1].into_iter().flat_map(|u| of[u].iter().map(move |at| (u, *at))) {
                let km = self.yard_km(look, k, u == 1);
                // For whoever rides it is the coaches that count. Horses come after them.
                let drawn = if u == 1 { self.work[k].people as f64 * self.week[k].sound as f64 } else { km };
                let takes = self.takes(look, common, k, at, u == 1).into_iter().map(|(g, n)| (g, n * if Some(g) == horse { drawn } else { km })).collect();
                out.takes.push(Team { kind: k, people: u == 1, at, part: 0.0, takes });
            }
        }
        let mut wanted: Vec<(GoodId, f64)> = Vec::new();
        for (good, n) in out.takes.iter().flat_map(|a| &a.takes) { match wanted.iter_mut().find(|w| w.0 == *good) { Some(w) => w.1 += n, None => wanted.push((*good, *n)) } }
        for t in &mut out.takes {
            let on = &mut out.on[t.kind][t.people as usize];
            let left = 1.0 - on.iter().map(|p| p.1).sum::<f64>();
            let enough = |good: GoodId| {
                let (has, wants) = (stands(look, common, store, good), wanted.iter().find(|w| w.0 == good).map_or(0.0, |w| w.1));
                if has <= 0.0 { 0.0 } else if wants > 0.0 { has / wants } else { f64::INFINITY }
            };
            t.part = t.takes.iter().filter(|g| !t.people || Some(g.0) != horse).map(|g| enough(g.0)).fold(left, f64::min);
            if t.part > 0.0 { on.push((t.at, t.part)); }
        }
        out
    }

    /// Vehicles and beasts, in the work of a horse, that it takes for one tonne-kilometre a day, or for one kilometre of one traveller.
    fn takes(&self, look: &Look, common: &Common, kind: usize, at: u8, people: bool) -> Vec<(GoodId, f64)> {
        let mut out: Vec<(GoodId, f64)> = Vec::new();
        for (c, part) in self.teams_of(look, common, kind, at) {
            let of = part / if people { c.seats } else { c.carries_t }.max(1e-6);
            for (g, n) in beasts_of(look, &common.manger, c).chain(c.vehicle.map(|v| (v, 1.0 / a_day_km(look, c)))) {
                match out.iter_mut().find(|o| o.0 == g) { Some(o) => o.1 += n * of, None => out.push((g, n * of)) }
            }
        }
        out
    }

    /// Tonne-kilometres a day, or kilometres of people, that it could do on a kind of way, and on all others on which the same carts go, with what stands in the yard and has no work elsewhere.
    fn could_km(&self, look: &Look, common: &Common, fleet: &Fleet, same: &[usize], kind: usize, people: bool) -> f64 {
        let Some(store) = self.store else { return 0.0 };
        let elsewhere = |good: GoodId| -> f64 { fleet.takes.iter().filter(|t| t.people != people || same[t.kind] != same[kind]).map(|t| t.part * t.takes.iter().filter(|g| g.0 == good).map(|g| g.1).sum::<f64>()).sum() };
        // And never less than what it has of them for the work that is there: a way with little work loses nothing to coaches that want more horses than there are.
        let has_work: f64 = (0..same.len()).filter(|k| same[*k] == same[kind]).map(|k| self.yard_km(look, k, people) * fleet.on[k][people as usize].iter().map(|p| p.1).sum::<f64>().min(1.0)).sum();
        let idle: f64 = self.ranks[kind][people as usize].iter().map(|at| self.takes(look, common, kind, *at, people).into_iter().map(|(g, n)| (stands(look, common, store, g) - elsewhere(g)).max(0.0) / n.max(1e-12)).fold(f64::INFINITY, f64::min)).filter(|km| km.is_finite()).sum();
        idle.max(has_work)
    }

    /// Who goes on a kind of way today, each with its part of what goes there.
    fn goes<'a>(&self, look: &Look<'a>, common: &'a Common, fleet: &Fleet, kind: usize, people: bool) -> Vec<(&'a Kind, f64)> {
        let of = &fleet.on[kind][people as usize];
        let all: f64 = of.iter().map(|p| p.1).sum();
        if all <= 0.0 {
            // On somebody's back, or with what a neighbour has lent.
            let at = self.fares.get(kind).filter(|f| f.stands[people as usize]).map_or(NOBODY, |f| if people { f.rider } else { f.rate.carrier });
            return if at == NOBODY { Vec::new() } else { self.teams_of(look, common, kind, at) };
        }
        of.iter().flat_map(|(at, part)| self.teams_of(look, common, kind, *at).into_iter().map(move |(c, of_it)| (c, of_it * part / all))).collect()
    }

    /// What the yard ought to have on a kind of way: teams, and for which part of the work each. What is there stays as long as it is sound, and what is missing is bought new.
    /// Where a new kind costs less with its price than what is there without, all of it is.
    fn ought<'a>(&self, look: &Look<'a>, common: &'a Common, fleet: &Fleet, kind: usize, people: bool) -> Vec<(&'a Kind, f64, bool)> {
        let Some(f) = self.fares.get(kind) else { return Vec::new() };
        let of = &fleet.on[kind][people as usize];
        let buys = f.buys[people as usize];
        let vehicle = |at: u8| look.facts.way_kinds.rows()[kind].carriers.get(at as usize).and_then(|c| c.vehicle);
        let there: f64 = of.iter().map(|p| p.1).sum();
        // Nobody has to buy a pair of feet, and he who goes with a neighbour's cart wants one of his own.
        let on_foot = of.is_empty() && f.stands[people as usize] && !people && vehicle(f.rate.carrier).is_none();
        let new = if on_foot { f.rate.carrier } else { buys };
        let rather = Some(f.rather[people as usize]).filter(|at| *at != NOBODY);
        let mut out: Vec<(&'a Kind, f64, bool)> = Vec::new();
        let mut want = |at: u8, part: f64, again: bool| if at != NOBODY && part > 0.0 { out.extend(self.teams_of(look, common, kind, at).into_iter().map(|(c, of_it)| (c, of_it * part, again))); };
        for (at, part) in of { want(*at, *part, rather.is_none() && vehicle(*at) == vehicle(new)); }
        match rather {
            Some(better) => {
                want(better, 1.0 - of.iter().filter(|p| vehicle(p.0) == vehicle(better)).map(|p| p.1).sum::<f64>(), true);
                // Until somebody makes those he does not go without.
                if vehicle(better) != vehicle(new) { want(new, 1.0 - there, true); }
            }
            None => want(new, 1.0 - there, true),
        }
        out
    }

    fn needs(&self, look: &Look, common: &Common, fleet: &Fleet) -> Needs {
        let mut n = Needs::default();
        let hand = loader(look, common);
        for (k, w) in self.work.iter().enumerate() {
            // Hands without a cart would only stand beside those who have one.
            let sound = if w.sound > 0.0 { w.sound as f64 } else { 1.0 };
            let grows = maths::pow((w.dear as f64).max(1.0), look.given(&BEND));
            // He lays in feed for the loads that wait at the inn as well. By what went last month alone a yard whose hay had run out once needed less of it
            // from week to week, with three thousand pounds in the purse and the barns next door full, until its horses did nothing at all for half a year.
            // (To keep carts and hands for them too was tried on 25 December 2026: the roads carried an eighth less.)
            let waits = self.fares.get(k).filter(|f| f.hours_km > 0.0).map_or(0.0, |f| w.waits_h as f64 / f.hours_km as f64 / look.given(&CLEARS_DAYS));
            if w.km > 0.0 || w.yard[0] > 0.0 || waits > 0.0 || w.lost > 0.0 {
                let goes = self.goes(look, common, fleet, k, false);
                for (c, part) in &goes {
                    let of = |km: f64| part * km / c.carries_t.max(1e-6);
                    n.runs(look, &common.manger, c, of(w.km as f64 + waits + w.lost as f64), of(w.km as f64 * grows) * sound);
                }
                // Beasts and vehicles stand there for more than goes today, and for what went by others because he has none.
                for (c, part, again) in self.ought(look, common, fleet, k, false) {
                    let of = |km: f64| part * km / c.carries_t.max(1e-6);
                    n.stands(look, &common.manger, c, of(w.km as f64 * grows + w.lost as f64), of(self.yard_km(look, k, false) + w.lost as f64), again.then(|| of(w.km as f64 + waits)));
                }
                if let Some(t) = hand.filter(|_| !goes.is_empty()) {
                    n.hours_of(t, w.loads as f64 * self.fares[k].hours_load as f64 * sound * grows);
                }
            }
            if w.people > 0.0 || w.yard[1] > 0.0 || w.others > 0.0 {
                // Nobody rides without a coach, so before there is one he keeps neither men, horses nor oats for it, however many would like to go. Whoever comes from another
                // town for an empty seat wants a driver and coal as well.
                let km = w.people as f64 * self.week[k].sound as f64 + w.others as f64;
                for (c, part) in self.goes(look, common, fleet, k, true) {
                    let goes = part * km / c.seats.max(1e-6);
                    n.runs(look, &common.manger, c, goes, goes);
                }
                for (c, part, again) in self.ought(look, common, fleet, k, true) {
                    let of = |km: f64| part * km / c.seats.max(1e-6);
                    n.stands(look, &common.manger, c, of(km), of(self.yard_km(look, k, true)), again.then(|| of(km)));
                }
            }
        }
        if let Some(t) = hand.filter(|_| self.walks[0] > 0.0) {
            n.hours_of(t, self.walks[0] as f64);
        }
        // Steers in the yard that learn to go under the yoke: they eat, and somebody goes with them.
        for (b, steer, counts) in common.manger.broken(look, self.town) {
            let learn = self.store.map_or(0.0, |s| look.books.has(s, steer).to_f64()) / counts;
            if learn <= 0.0 { continue; }
            if let Some((hay, each)) = common.manger.hay() { n.good(hay, learn * b.eats * each, 0.0); }
            if let Some(t) = hand { n.hours_of(t, learn * look.given(&YOKE_HOURS) / look.given(&YOKE_DAYS)); }
        }
        n
    }

    /// The hands of the carriers of an old country, on the evening on which it is laid out: for what the
    /// plan of the year has them carry, less what the family does itself.
    pub fn keeps(&self, look: &Look, opening: &Opening, carts: &Takes<f64>, tray: &mut Tray) {
        let Some(purse) = self.purse else { return };
        let km = opening.year.get(self.town.index()).map_or(0.0, |y| y.hauls.0) + opening.towns.get(self.town.index()).map_or(0.0, |t| first_rounds(look, t.country_people as f64));
        let whole = carts.hours.iter().map(|h| h.1 * km / cost::WORK_DAYS).sum::<f64>();
        let hired = (1.0 - look.given(&FAMILY_HOURS) / whole.max(1e-9)).max(0.0);
        for (trade, each) in &carts.hours { cost::hiring::as_ever(look, tray, (self.party(), purse, self.town), *trade, each * km / cost::WORK_DAYS * hired, look.given(&JOB_DAYS)); }
    }

    /// Hands, each trade on its own market day. The family does the first hours itself.
    fn hire(&mut self, look: &Look, common: &Common, needs: &Needs, purse: PurseId, store: StoreId, out: &mut Out) {
        let whole: f64 = needs.hours.iter().map(|h| h.1).sum();
        if whole <= 0.0 && self.jobs.is_empty() {
            return;
        }
        let under_way = look.given(&UNDER_WAY);
        // More than the month's mean while loads are waiting for hands. Where they wait for a
        // cart, more hands would only stand beside it.
        let for_hands = self.work.iter().filter(|w| w.sound <= 0.0 || w.sound as f64 >= look.given(&AS_GOOD_AS_ALL)).map(|w| w.waits_h as f64).sum::<f64>() + self.drove_h as f64;
        let catch = 1.0 + for_hands / self.able(look, 1.0) / look.given(&CLEARS_DAYS);
        let family = look.given(&FAMILY_HOURS) * under_way;
        let hired = (1.0 - family / (whole * catch).max(1e-9)).max(0.0);
        let mut trades: Vec<TradeId> = needs.hours.iter().map(|h| h.0).chain(self.jobs.iter().map(|j| j.trade)).collect();
        trades.sort();
        trades.dedup();
        for trade in trades {
            let ware = look.facts.ware(Ware::Hours(trade));
            if !look.meets(self.town, ware) {
                continue;
            }
            let wants = needs.hours.iter().filter(|h| h.0 == trade).map(|h| h.1).sum::<f64>() * catch * hired / under_way;
            let has = self.jobs.hours_after(trade, look.day + 7);
            if wants > has * 1.05 + 0.5 {
                let short = 1.0 - has / wants;
                // Freight has gone up by as much, so that is what an hour brings more.
                let worth = wage(look, common, self.town, Some(trade)) * (1.0 + self.rush(look) + look.given(&SHORT_OF_HANDS) * short);
                let lacks = cost::hiring::Lacks { trade, hours: wants - has, worth };
                let (worth, _) = cost::hiring::names(look, self.town, &lacks, cost::hiring::Names::List);
                let steps = market::steps(Price::from_f64(worth), Amount::from_f64(wants - has), look.given(&PUTS_OFF));
                // The price is for an hour each working day; the purse has to last some weeks of it.
                let days = books::WORKING_DAYS as f64 * self.purse_weeks as f64;
                let spend = look.books.can_pay(purse).share(1.0 / days.max(1.0));
                // Each promise runs for a time of its own, or every carter of the region would
                // be out of work in the same week.
                let long = look.given(&JOB_DAYS) * look.luck(self.key, "hired for").nth(trade.0 as i64).between(0.7, 1.3);
                out.tray.bid(self.town, ware, Bid { who: self.party(), purse, store: Some(store), steps, spend, days: long as i32, pledge: None });
            } else if has > wants * look.given(&LAYS_OFF) + 1.0 {
                let me = self.party();
                self.jobs.fewer(trade, has - wants * 1.1, Goes::Whole { beside: 0.0 }, |_| false, |act| out.tray.book(me, 0, act));
                self.jobs.retain(|p| p.stays(look.day));
            }
        }
    }

    /// Feed, fuel and vehicles; and what nothing needs any more is offered.
    fn buy(&self, look: &Look, common: &Common, needs: &Needs, purse: PurseId, store: StoreId, out: &mut Out) {
        let weeks = look.given(&FEED_WEEKS);
        let lies = |g: GoodId| look.books.has(store, g).to_f64();
        let at_the_stall = |g: GoodId| line(look, self.town, look.facts.ware(Ware::Good(g)));
        for (needed, a_day, stands) in &needs.goods {
            if *stands > 0.0 {
                self.fill_yard(look, common, (*needed, *a_day, *stands), purse, store, out);
                continue;
            }
            // What does as well, counted in measures of what the facts name: barley when the oats are gone.
            let instead = common.manger.instead(*needed);
            // Its price, or what somebody asks for it, or where nobody sells it what it used to
            // cost, or what it costs to make or to send for. Not what was offered last week in
            // vain: that is mostly their own offer, and whoever took that for the price would
            // double it every market day.
            let usual = |g: GoodId| {
                let l = at_the_stall(g);
                let quoted = l.price.or(l.next);
                quoted.or(l.slow.filter(|_| g == *needed)).map(Price::to_f64).or_else(|| if g == *needed { cost::to_have(look, self.town, g) } else { None })
            };
            // One of them today, the cheapest of those that meet.
            let meets = instead.iter().filter(|f| look.meets(self.town, look.facts.ware(Ware::Good(f.0))));
            let Some((good, times, usual_each)) = meets.filter_map(|(g, times)| Some((*g, *times, usual(*g)? * times))).min_by(|a, b| a.2.total_cmp(&b.2).then(a.0.cmp(&b.0))) else { continue };
            let has: f64 = common.manger.lies(*needed, lies);
            // Nobody can lay in current.
            let weeks = if keeps(look, good) { weeks } else { 1.0 };
            let owed = self.owed.iter().find(|o| o.0 == *needed).map_or(0.0, |o| o.1 as f64);
            let target = a_day * 7.0 * weeks + owed;
            let lacks = target - has;
            if lacks <= 0.0 {
                continue;
            }
            // An empty manger is worth more than a half full one. But nothing is worth more than
            // it saves: at some price another carrier does the same without it, a pack horse
            // without the cart and a man without the horse. Without that end a price at which
            // nobody sells would be bid up from week to week, by nobody but the bidders. Nor more than what the other
            // things would come to that do as well, if so much of them is left over at the market as he lacks. A little straw that somebody had cheap last week
            // fills no manger: he would give no more for hay than for that, and his horses starved beside ten thousand tonnes of it.
            let others = instead.iter().filter(|f| f.0 != good).filter_map(|(g, times)| {
                let l = at_the_stall(*g);
                let left = (l.offered - l.sold).a_week();
                l.next.filter(|_| left.0 >= lacks * times).map(|p| p.to_f64() * times)
            }).fold(f64::INFINITY, f64::min);
            let most = self.saves(look, common, *needed).min(others);
            let worth = (usual_each * (1.0 + look.given(&EMPTY_MANGER) * (lacks / target).clamp(0.0, 1.0))).min(most);
            if worth <= 0.0 {
                continue;
            }
            let steps = market::steps(Price::from_f64(worth / times), Amount::from_f64(lacks * times), look.given(&PUTS_OFF)).map(|(price, much)| (price.min(Price::from_f64(most / times)), much));
            out.tray.bid(self.town, look.facts.ware(Ware::Good(good)), Bid { who: self.party(), purse, store: Some(store), steps, spend: look.books.can_pay(purse).share(look.given(&ONE_DAY)), days: 0, pledge: None });
        }
        // Whoever has to look at every penny does not keep horses for a trade that he had last year.
        let short = look.books.can_pay(purse).to_f64() < self.lays_out(look, common, needs) * self.purse_weeks as f64;
        for (good, amount) in &look.books.store(store).goods {
            if Some(*good) == common.journeys || !amount.is_some() || common.manger.broken(look, self.town).any(|b| b.1 == *good) { continue; }
            // Of what he has work for he lets go only what is over, feed never.
            let need = needs.goods.iter().find_map(|g| Some((g, common.manger.instead(g.0).into_iter().find(|f| f.0 == *good)?.1)));
            let over = match need {
                None => *amount,
                Some((n, _)) if n.2 <= 0.0 => continue,
                Some((n, times)) => {
                    let (stands, has) = (n.2 + n.1 * 7.0, common.manger.lies(n.0, lies));
                    // A cart eats nothing, and is wanted again in spring.
                    if !short || has <= stands * look.given(&LAYS_OFF) || look.facts.goods[*good].travels != Travels::OnFoot { Amount::NONE } else { Amount::from_f64((has - stands) * times).min(*amount) }
                }
            };
            let ware = look.facts.ware(Ware::Good(*good));
            if !look.meets(self.town, ware) { continue; }
            // What he has work for goes out of the yard as well, for more than it saves him there: whoever is offered ten times as much for his horse as the
            // porters cost him who would do its work sells it, and closes, or hires porters. He gives no more himself for another ([`Carrier::fill_yard`]).
            // But not while he looks for more himself, or he would sell to himself: by the price of the half boat that he had, a town in which its bargeman offered ten
            // times what a boat costs heard that one was to be had, and none was built there for years.
            let works = *amount - over;
            if let Some((_, times)) = need.filter(|(n, _)| works.is_some() && common.manger.lies(n.0, lies) >= n.2 + n.1 * 7.0) {
                let saves = self.saves(look, common, *good);
                // As many as he could have others for go for what makes up for those.
                let (as_good, many) = self.as_good_as_others(look, common, *good);
                let first = Amount::from_f64((many * times).min(works.to_f64())).min(works);
                for (much, pounds) in [(first, as_good.min(saves)), (works - first, saves)] {
                    let least = Price::from_f64(pounds * MORE_THAN_BID);
                    if much.is_some() && least.0 > 0 { out.tray.ask(self.town, ware, Ask { who: self.party(), purse, store: Some(store), amount: much, least, each: None, what: None }); }
                }
            }
            if !over.is_some() { continue; }
            let l = line(look, self.town, ware);
            let Some(ahead) = Ahead::of(&self.habit, &l.seen(), None) else { continue };
            // He has no work for these, so the last of them goes when as many have worn out with all others. Those that they have in their yards are for sale to nobody, though
            // each names a price for his own.
            let goes = l.used.max(l.use_usual).a_week();
            let lies = Lies { weeks: if goes.is_some() { over.to_f64() / goes.0 } else { f64::INFINITY }, grows: 1.0, ..Lies::default() };
            let waits = self.habit.patience.max(0.0) + self.eats(look, common, *good, rate::YEAR) / ahead.usual.max(1e-9);
            let least = Price::from_f64(cost::if_kept(look, self.town, *good, ahead, waits, lies)).max(Price(1));
            out.tray.ask(self.town, ware, Ask { who: self.party(), purse, store: Some(store), amount: over, least, each: None, what: None });
        }
    }

    /// Carts and beasts, of which he lacks some. He tells the wheelwright of all that he lacks and not of what he would like this week, for whoever
    /// thinks of making carts goes by that.
    ///
    /// What one is worth to him he knows from his own books. While freight stands at what the way costs it is worth what it costs to make. When freight stands at three times
    /// that, every cart that he has earns him two thirds of what it brings in, and so would one more until there are enough of them again, which takes a season or two
    /// (`DEAR_LASTS`). The first he gets is worth more to him than the last, and none more than it saves over its life ([`Carrier::saves`]). He goes by
    /// what one costs to make or has cost for years, and never by what the last one went for, or his own bids would drive him.
    fn fill_yard(&self, look: &Look, common: &Common, (needed, a_day, stands): (GoodId, f64, f64), purse: PurseId, store: StoreId, out: &mut Out) {
        let has = common.manger.lies(needed, |g| look.books.has(store, g).to_f64());
        let should = stands + a_day * 7.0;
        // Those that are learning already are lacking no more.
        let learn = |(b, steer, counts): (&cost::Puller, GoodId, f64)| look.books.has(store, steer).to_f64() / counts * b.does();
        let lacks = should - has - if common.manger.is_beast(needed) { common.manger.broken(look, self.town).map(learn).sum() } else { 0.0 };
        if lacks <= 0.0 { return; }
        // Pounds that each of those in the yard earns until then beyond what the way costs.
        let uses = |k: usize| self.fares.get(k).is_some_and(|f| [f.rate.carrier, f.buys[0], f.rather[0]].iter().filter_map(|at| look.facts.way_kinds.rows()[k].carriers.get(*at as usize)).any(|c| c.vehicle == Some(needed) || c.burns.iter().any(|b| b.0 == needed)));
        let over: f64 = self.work.iter().zip(&self.fares).enumerate().filter(|(k, _)| uses(*k)).map(|(_, (w, f))| w.km as f64 * f.rate.tonne_km * (1.0 - 1.0 / (w.dear as f64).max(1.0))).sum();
        let earns = over / has.max(1.0) * look.given(&DEAR_LASTS);
        for (good, times) in common.manger.instead(needed) {
            let ware = look.facts.ware(Ware::Good(good));
            if !look.meets(self.town, ware) { continue; }
            let l = line(look, self.town, ware);
            // For camels he asks where there are camels, and for oxen where there are steers: somebody has to hear that they are wanted before he puts
            // one under the yoke.
            let there = |g: GoodId| { let l = line(look, self.town, look.facts.ware(Ware::Good(g))); l.stored.is_some() || l.offered.is_some() };
            if good != needed && !there(good) && !common.manger.beast(good).and_then(|b| b.from).is_some_and(there) { continue; }
            let made = (self.town.index() < look.board.costs.rows()).then(|| look.board.costs[(self.town, good)].cost).flatten();
            // What one costs to make, or has cost here for years if that is more; but no more than he would lay out to have one sent.
            let to_have = cost::to_have(look, self.town, good);
            let for_years = l.slow.map(Price::to_f64).map(|s| to_have.map_or(s, |h| h.min(s)));
            let Some(costs) = made.map(Price::to_f64).into_iter().chain(for_years).reduce(f64::max).or(to_have).filter(|p| *p > 0.0) else { continue };
            // Where others would do he gives no more for it than makes up for what those cost, but for as many of them as he cannot get.
            let (most, (as_good, many)) = (self.saves(look, common, good), self.as_good_as_others(look, common, good));
            if most <= 0.0 { continue; }
            let worth = |part: f64| (costs + earns / times * part).min(if lacks * (1.25 - part) > lacks - many { most.min(as_good.max(0.0)) } else { most });
            let quarter = Amount::from_f64(lacks * times / 4.0);
            let steps = [1.0, 0.75, 0.5, 0.25].map(|part| (Price::from_f64(worth(part)), quarter));
            out.tray.bid(self.town, ware, Bid { who: self.party(), purse, store: Some(store), steps, spend: look.books.can_pay(purse).share(look.given(&ONE_DAY)), days: 0, pledge: None });
        }
        self.buys_steers(look, common, lacks, needed, earns, purse, store, out);
    }

    /// Pounds for the hay that a beast eats in so many days in which it does no work. Nought for a cart.
    fn eats(&self, look: &Look, common: &Common, good: GoodId, days: f64) -> f64 {
        let (Some(b), Some((hay, each))) = (common.manger.beast(good), common.manger.hay()) else { return 0.0 };
        common.manger.costs(hay, |g| price_of(look, self.town, g)).unwrap_or(0.0) * each * b.eats * days
    }

    /// Where an ox costs more than a steer and a winter's work he breaks some in himself, as the farms do (`fields::breed::yokes`). For a steer he gives what an
    /// ox is worth to him less that work, its hay and the wait. Of one steer comes one ox, however well it is bred and for however many of 1750 it is sold.
    #[allow(clippy::too_many_arguments)]
    fn buys_steers(&self, look: &Look, common: &Common, lacks: f64, needed: GoodId, earns: f64, purse: PurseId, store: StoreId, out: &mut Out) {
        if !common.manger.is_beast(needed) { return; }
        for (b, steer, counts) in common.manger.broken(look, self.town) {
            let ware = look.facts.ware(Ware::Good(steer));
            if !look.meets(self.town, ware) { continue; }
            let l = line(look, self.town, ware);
            let Some(costs) = l.slow.or(l.price).or(l.next).map(Price::to_f64).filter(|p| *p > 0.0) else { continue };
            let days = look.given(&YOKE_DAYS);
            let work = self.eats(look, common, b.good, days) + look.given(&YOKE_HOURS) * wage(look, common, self.town, common.labourer);
            let (as_good, many) = self.as_good_as_others(look, common, b.good);
            let ox = self.saves(look, common, b.good).min(if many >= lacks { as_good } else { f64::INFINITY });
            let most = ox * maths::exp(-self.habit.patience.max(0.0) * days / rate::YEAR) - work;
            if most <= 0.0 { continue; }
            let quarter = Amount::from_f64(lacks / b.does().max(1e-6) * counts / 4.0);
            let steps = [1.0, 0.75, 0.5, 0.25].map(|part| (Price::from_f64((costs + earns * b.does() * part / counts).min(most / counts)), quarter));
            out.tray.bid(self.town, ware, Bid { who: self.party(), purse, store: Some(store), steps, spend: look.books.can_pay(purse).share(look.given(&ONE_DAY)), days: 0, pledge: None });
        }
    }

    /// Pounds for one beast at which a kilometre with such a team costs him as much as with the cheapest of the other beasts that are to be had, and for how many
    /// horses' work there are of those: what was left over at the last market and what comes to it in a quarter of a year. A yoke of oxen that costs next to nothing still costs the hours of the man who
    /// walks beside it. No end to it for a cart.
    ///
    /// He weighs them on the way where most of his loads go behind beasts. By the way where most of them go at all a horse was worth nothing to him in a port, where that is the
    /// sea, and in every town with a railway, and as many others as he liked would have done as well: he bid nothing for beasts, and those for his roads died out.
    fn as_good_as_others(&self, look: &Look, common: &Common, good: GoodId) -> (f64, f64) {
        const NONE: (f64, f64) = (f64::INFINITY, 0.0);
        let Some(own) = common.manger.beasts.iter().position(|b| b.good == good) else { return NONE };
        let teams = |k: usize| common.manger.teams(k, self.fares.get(k).map_or(0, |f| f.rate.carrier) as usize);
        let most = self.work.iter().enumerate().filter(|(k, w)| w.km > 0.0 && !teams(*k).is_empty()).max_by(|a, b| a.1.km.total_cmp(&b.1.km).then(b.0.cmp(&a.0)));
        let Some((k, _)) = most else { return NONE };
        let teams = teams(k);
        if own >= teams.len() { return (0.0, f64::INFINITY); }
        let for_sale = |b: &cost::Puller| cost::for_sale(look, self.town, b.good, 3.0, f64::INFINITY, 0.0)[0] * b.does();
        seen_from(look, common, self.town, self.habit.patience.max(0.0), &|_| false, &[], |sees| {
            let others = teams.iter().zip(&common.manger.beasts).enumerate().filter(|(n, _)| *n != own).map(|(_, (t, b))| (kilometre(sees, t), for_sale(b)));
            let Some((other, many)) = others.filter(|x| x.0.sure && x.1 > 0.0).map(|(k, many)| (k.whole(), many)).min_by(|a, b| a.0.total_cmp(&b.0)) else { return NONE };
            let at = |pounds: f64| kilometre(&Sees { price: &|g| if g == good { Some(pounds) } else { (sees.price)(g) }, ..*sees }, &teams[own]).whole();
            let each = (at(FAR_UP * 2.0) - at(FAR_UP)) / FAR_UP;
            if each > 0.0 { ((other - (at(FAR_UP) - each * FAR_UP)) / each, many) } else { NONE }
        })
    }

    /// Pounds that it lays out in a week for hands and feed.
    fn lays_out(&self, look: &Look, common: &Common, needs: &Needs) -> f64 {
        let wages: f64 = self.jobs.iter().map(|j| books::WORKING_DAYS as f64 * j.hours * wage(look, common, self.town, Some(j.trade))).sum();
        wages + needs.goods.iter().map(|(good, a_day, _)| common.manger.cheapest(*good, |g| price_of(look, self.town, g)).unwrap_or(0.0) * a_day * 7.0).sum::<f64>()
    }

    /// Pounds for a measure of something at which whoever carries loads here would be as well
    /// off without it, on the way where it saves most; and no more than what he is paid for the way leaves
    /// for it when the hands and the cart are paid. If oats are dearer than that he asks more for the way first
    /// ([`Carrier::day`]), and carries less, before he gives so much for them.
    fn saves(&self, look: &Look, common: &Common, good: GoodId) -> f64 {
        let has = |_: GoodId| false;
        let stands = |g: GoodId| self.store.is_some_and(|s| look.books.has(s, g).is_some());
        let own = common.manger.beasts.iter().position(|b| b.good == good);
        let drawn = self.drawn(look, common);
        seen_from(look, common, self.town, self.habit.patience.max(0.0), &has, &drawn, |sees| {
            let mut most: f64 = 0.0;
            // Loads and people each by themselves. As long as only the loads were asked wherever both go, a coach was worth nothing on a road with carts on it, and no carrier ever had one.
            let goes = self.work.iter().enumerate().flat_map(|(k, w)| [(k, true, w.km + w.lost), (k, false, w.people)]).filter(|g| g.2 > 0.0);
            for (k, loads, _) in goes {
                let Some(f) = self.fares.get(k) else { continue };
                // What he goes with today, or what he would buy next.
                let place = [if loads { f.rate.carrier } else { f.rider }, f.buys[!loads as usize], f.rather[!loads as usize]].into_iter().filter(|at| *at != NOBODY).find(|at| {
                    let c = &look.facts.way_kinds.rows()[k].carriers[*at as usize];
                    c.vehicle == Some(good) || c.burns.iter().any(|b| common.manger.instead(b.0).iter().any(|i| i.0 == good))
                });
                let Some(place) = place.map(usize::from) else { continue };
                let c = &look.facts.way_kinds.rows()[k].carriers[place];
                // A pack horse draws nothing: it is what the load goes with, like a cart.
                let own = own.filter(|_| c.vehicle != Some(good));
                if own.is_some_and(|own| own >= common.manger.teams(k, place).len()) { continue; }
                let each = |c: &Kind| if loads { c.carries_t } else { c.seats }.max(1e-6);
                let haul = |c: &Kind| if loads { 2.0 * c.load_hours_t * sees.hour / sees.haul_km } else { sees.time / c.km_an_hour.max(0.01) };
                // An engine that stands in the yard is paid for, as when he chooses what to go with ([`fares`]): another has to be cheaper than running it.
                let paid_for = |c: &Kind, k: &Kilometre| if loads && c.vehicle.is_some_and(|v| v != good && stands(v)) { (k.vehicle + k.waiting) / each(c) } else { 0.0 };
                // What a kilometre costs with it at two prices says how much of it there is in one. Both lie high, for below what the
                // butcher gives a beast costs nothing.
                let at = |pounds: f64| {
                    let price = |g: GoodId| if g == good { Some(pounds) } else { (sees.price)(g) };
                    let sees = Sees { price: &price, ..*sees };
                    // A beast is weighed before a cart of its own, and all else with those that stand there.
                    match own { Some(own) => kilometre(&sees, &common.manger.teams(k, place)[own]), None => driven(&sees, k, place, c) }
                };
                let whole = |k: &Kilometre| k.whole() / each(c);
                // What he would have had for himself goes first. And whoever asks what oats are worth has the horse already: it stands in the yard and is no
                // cheaper hungry. As long as its price was in this sum nobody fed a horse once horses were dear.
                let feeds = own.is_none() && c.vehicle != Some(good);
                let bare = |k: &Kilometre| (k.whole() - k.keeps - if feeds { k.beast[0] + k.beast[1] } else { 0.0 }) / each(c);
                let (one, two) = (at(FAR_UP), at(FAR_UP * 2.0));
                let in_it = |of: &dyn Fn(&Kilometre) -> f64| { let a_pound = (of(&two) - of(&one)) / FAR_UP; (of(&one) - a_pound * FAR_UP, a_pound) };
                let ((free, pound), (bare_free, bare_pound)) = (in_it(&whole), in_it(&bare));
                let paid = if loads { f.rate.tonne_km } else { f.seat_km as f64 } * (1.0 + self.rush(look));
                let bears = (paid - bare_free) / bare_pound.max(1e-12);
                let takes = |o: &Kind| o.vehicle == Some(good) || o.burns.iter().any(|(g, _)| *g == good || (own.is_some() && common.manger.is_beast(*g)));
                let without = |(_, _, o): &(usize, usize, &Kind)| {
                    // Whoever walks pays no fare.
                    let carries = if loads { o.carries_t } else if o.vehicle.is_some() { o.seats } else { 0.0 };
                    carries > 0.0 && !takes(o) && o.knows.iter().all(|i| (sees.knows)(*i)) && (sees.may)(&o.spares)
                };
                let kinds = look.facts.way_kinds.rows();
                // Whoever walks a path with a load on his back can walk a road with it.
                // And along the bank of a river or a canal as well.
                let dry = !matches!(kinds[k].medium, Medium::Sea | Medium::Air);
                let of = |n: usize| kinds[n].carriers.iter().enumerate().map(move |(at, o)| (n, at, o));
                let feet = (0..kinds.len()).filter(|n| dry && kinds[*n].medium == Medium::Road).flat_map(of).filter(|o| o.2.vehicle.is_none());
                // Only what he could really go with instead. What has no price here is guessed at next to nothing: a goods train that burns diesel oil, when
                // nobody had ever sold any, made coal worth nothing to a railway of 1900. So none bought coal, and all of them stood still in the third month.
                let other = of(k).chain(feet).filter(without).filter_map(|(n, at, o)| Some(driven(sees, n, at, o)).filter(|k| k.sure).map(|k| k.whole() / each(o) - paid_for(o, &k) + haul(o))).fold(f64::INFINITY, f64::min);
                let free = free - paid_for(c, &one);
                // Where nothing else goes at all, there is no saying what it is worth.
                if pound > 0.0 { most = most.max(((other - free - haul(c)) / pound).min(bears)); }
            }
            // Still a number that can be written on a bid.
            most.min(1.0e6)
        })
    }

    /// Coaches, trains and buses for whoever wants to travel. The seats are made ready on the
    /// morning of the market day and gone by night, sold or not. Whoever buys one goes to the towns
    /// that people here go to, by whatever leads there: a part of the way by coach, and the rest by
    /// rail where there are rails. So a seat costs what all of that costs for a kilometre.
    fn coaches(&mut self, look: &Look, common: &Common, fleet: &Fleet, purse: PurseId, store: StoreId, out: &mut Out) {
        let Some(good) = common.journeys else { return };
        let ware = look.facts.ware(Ware::Good(good));
        if !look.meets(self.town, ware) {
            return;
        }
        let Some(ride) = rides(look, common, self.town, &common.fares_of(self.town)) else {
            self.pace = 0.0;
            return;
        };
        // From door to door: whoever is put down at the coaching inn has waited for the coach.
        self.pace = ride.kmh as f32;
        let l = line(look, self.town, ware);
        if self.journeys <= 0.0 {
            self.journeys = (heads(look, self.town) * look.given(&FIRST_JOURNEYS)) as f32;
        } else {
            // Only by the seats that were there can he see how many would have gone. Where all of them are taken, or there was no coach yet, or nothing to feed its horses, he
            // hears of those who went home without, and goes by them. As long as he took that for a week in which nobody wanted to ride, he wished for a fifth less of the
            // first coach or bus every week that he waited for it, and in the end he ordered none.
            let ready = self.week.iter_mut().map(|w| std::mem::take(&mut w.people)).sum::<f32>() / look.given(&SPARE_SEATS) as f32;
            let all_gone = self.sold >= 0.95 * ready;
            let seen = self.sold + if all_gone { l.unmet.a_week().0 as f32 } else { 0.0 };
            self.journeys += (seen - self.journeys) * look.given(&FOLLOWS) as f32;
        }
        self.sold = 0.0;
        if self.journeys <= 0.0 {
            return;
        }
        let km = self.journeys as f64 * look.given(&SPARE_SEATS);
        // He wants coaches for all of them, but there are seats only in those that stand in the yard. As long as he needed no more than what a week wears out, a splinter of
        // one coach made all the seats of a town.
        // For the rest there may be seats in the trains of another town, as many in a week as stand empty there.
        let lent = |k: usize, part: f64| -> Option<(TownId, f64)> {
            let d = common.drives.get(self.town)?.get(k)?;
            let lacks = 1.0 - self.week[k].sound as f64;
            d.people.filter(|by| *by != self.town && lacks > 0.0).map(|by| (by, lacks.min(7.0 * d.seats_km as f64 / (km * part).max(1e-9))))
        };
        let theirs: Vec<Option<(TownId, f64)>> = ride.on.iter().map(|(k, part)| lent(*k, *part)).collect();
        let there = ride.on.iter().zip(&theirs).map(|((k, _), t)| self.week[*k].sound as f64 + t.map_or(0.0, |t| t.1)).fold(1.0, f64::min);
        let mut takes: Vec<(GoodId, Amount)> = Vec::new();
        for ((k, part), theirs) in ride.on.iter().zip(&theirs) {
            let own = self.week[*k].sound as f64;
            let all = own + theirs.map_or(0.0, |t| t.1);
            if let Some((by, lends)) = theirs {
                let goes = km * part * there * lends / all.max(1e-9);
                let fare = common.drives[self.town][*k].fare;
                self.owes.push((*by, (goes * fare.seat_km as f64) as f32));
                out.events.push(Event::Aside(Aside { by: *by, kind: WayKindId::new(*k), km: goes, loads: 0.0, hours: 0.0, place: 0, people: true }));
            }
            if self.sends(look, *k, true).is_none() { continue; }
            self.today[*k].people += (km * part * (1.0 - theirs.map_or(0.0, |t| t.1))) as f32;
            self.week[*k].people += (km * there * part) as f32;
            for (c, of_it) in self.goes(look, common, fleet, *k, true) {
                let drives = of_it * km * there * part * own / all.max(1e-9) / c.seats.max(1e-6);
                for (g, n) in used_up(look, common, store, c, drives, &mut self.owed) { add(&mut takes, g, n); }
            }
        }
        takes.retain(|t| t.1.is_some());
        let seats = Amount::from_f64(km * there);
        if !seats.is_some() { return; }
        let mut gives = vec![(good, seats)];
        gives.extend(from_the_butcher(common, &takes));
        out.tray.book(self.party(), SEATS, BookAct::Run { store, takes, gives, why: Why::Made, rest: books::Rest::Usual });
        // Whoever rides pays the tolls of the ways he is likely to take, as a load does.
        let least = Price::from_f64(ride.pays + person_toll(look, common, self.town));
        out.tray.ask(self.town, ware, Ask { who: self.party(), purse, store: Some(store), amount: seats, least, each: None, what: None });
    }

    /// The trams and buses that run along the streets of the town. Who would ride is counted by `building`
    /// (`Board::trams`), and the riders pay by the week what a kilometre in a car costs. The crews are
    /// hired and the cars bought with everything else that this yard needs.
    fn trams(&mut self, look: &Look, common: &Common, fleet: &Fleet, purse: PurseId, store: StoreId, out: &mut Out) {
        for t in look.board.trams.iter().chain(&look.board.buses).filter(|t| t.town == self.town && t.km.is_some()) {
            let Some(l) = look.ways.links.get(t.link).filter(|l| l.closed.is_none()) else { continue };
            let k = l.kind.index();
            if self.sends(look, k, true).is_none() { continue; }
            self.today[k].people += t.km.0;
            // By that he knows what cars he lacks. Only those that stand in the yard are driven, and where there is none nobody rides, and nobody pays.
            let km = t.km.to_f64().0 * self.week[k].sound as f64;
            if km <= 0.0 { continue; }
            let mut takes = Vec::new();
            for (c, part) in self.goes(look, common, fleet, k, true) {
                for (g, n) in used_up(look, common, store, c, part * km / c.seats.max(1e-6), &mut self.owed) { add(&mut takes, g, n); }
            }
            let gives = from_the_butcher(common, &takes);
            if !takes.is_empty() { out.tray.book(self.party(), 0, BookAct::Run { store, takes, gives, why: Why::UsedUp, rest: books::Rest::Usual }); }
            // Each street pays on a weekday of its own.
            if (t.link.0 % 7) as i32 == look.day.of_week() { self.take_fares(look, t.link, l, 7.0 * km, purse, out); }
        }
    }

    /// A week of rides along one street: they pass over it, and everybody who lives in the town pays the carriers for the seats, and whoever has the rails, or a gate on the road, his toll.
    fn take_fares(&self, look: &Look, link: LinkId, l: &ways::Link, km: f64, purse: PurseId, out: &mut Out) {
        // As many over the whole length as make up all the kilometres that were ridden.
        let through = km * 1000.0 / l.length_m.max(1.0);
        for forth in [true, false] { out.tray.way(Party::Nobody, 0, WayAct::Pass { link, forth, tonnes: 0.0, people: (through / 2.0) as f32, near: true }); }
        let gate = look.books.purse_at(l.owner, self.town).or_else(|| look.books.purses_of(l.owner).first().copied()).filter(|_| l.owner != Party::Nobody);
        let due = [(gate, km * l.toll[1].to_f64()), (Some(purse), km * self.fares[l.kind.index()].seat_km as f64)];
        // Whoever lives out in the villages walks into town and not through it.
        let heads = |g: &board::GroupLine| (g.women + g.men + g.children) as f64 * g.inside as f64;
        let all: f64 = look.board.groups_in(self.town).map(|(_, g)| heads(g)).sum::<f64>().max(1.0);
        for (id, g) in look.board.groups_in(self.town) {
            let who = Party::Group(id);
            let Some(from) = look.books.purse_at(who, self.town) else { continue };
            for (to, pounds) in due.iter().filter_map(|(to, pounds)| Some(((*to)?, *pounds))) {
                let most = Coin::from_f64(pounds * heads(g) / all);
                if most.is_some() { out.tray.book(who, 0, BookAct::Pay { from, to, most, why: Why::Toll }); }
            }
        }
    }

    /// Once a week: what the week's work used up, tolls, and what is left over.
    fn reckon(&mut self, look: &Look, common: &Common, fleet: &Fleet, needs: &Needs, purse: PurseId, store: StoreId, out: &mut Out) {
        let me = self.party();
        // An old sail still draws, for some months. After that it holds half as well (`fields/yards.rs`). What is owed is owed by the whole yard, so it is held against what all its
        // ways wear out in a week, coaches and trams with them: by the use of one way alone the path on which a horse goes once a month was half a year behind after one.
        let late = |owed: &[(GoodId, f32)], g: GoodId| {
            let a_week = needs.goods.iter().find(|n| n.0 == g).map_or(0.0, |n| n.1 * 7.0);
            a_week > 0.0 && owed.iter().any(|o| o.0 == g && o.1 as f64 > a_week * look.given(&cost::PUT_OFF))
        };
        // Each kind of way by itself: for want of a sail no cart stands still.
        for k in 0..self.week.len() {
            let km = std::mem::take(&mut self.week[k].km);
            self.work[k].bare = 0.0;
            if km <= 0.0 { continue; }
            let teams = self.goes(look, common, fleet, k, false);
            // That went with what a neighbour has lent, who feeds his own horse, and nothing was lacking here. Whoever had lost his last horse in a hungry winter went on at its
            // pace, and one who never had a horse did not.
            if teams.is_empty() || self.work[k].sound <= 0.0 {
                if !cost::by_anybody(look, self.town, WayKindId::new(k)) { self.work[k].bare = km; }
                self.worn_on[k] = 1.0;
                self.ran(k, 1.0);
                continue;
            }
            let mut takes = Vec::new();
            for (t, part) in &teams {
                for (g, n) in used_up(look, common, store, t, part * km as f64 / t.carries_t.max(1e-6), &mut self.owed) { add(&mut takes, g, n); }
            }
            let gives = from_the_butcher(common, &takes);
            self.worn_on[k] = teams.iter().flat_map(|t| &t.0.burns).filter(|b| late(&self.owed, b.0)).map(|b| cost::blunt(look, b.0) as f32).fold(1.0, f32::min);
            // Men with handcarts take nothing out of the yard, so the books have nothing to answer: all that they did this week had what it takes. While only
            // an answer moved that figure, they went on at the pace of the horses that had starved before them.
            if takes.is_empty() { self.ran(k, 1.0); } else { out.tray.book(me, RUN + k as u32, BookAct::Run { store, takes, gives, why: Why::UsedUp, rest: books::Rest::Usual }); }
        }

        // And what its trains did for the people of other towns, who have paid their own carriers.
        for k in 0..self.week.len() {
            let km = std::mem::take(&mut self.week[k].others) as f64;
            if km <= 0.0 { continue; }
            let mut takes = Vec::new();
            for (t, part) in self.goes(look, common, fleet, k, true) {
                for (g, n) in used_up(look, common, store, t, part * km / t.seats.max(1e-6), &mut self.owed) { add(&mut takes, g, n); }
            }
            let gives = from_the_butcher(common, &takes);
            if !takes.is_empty() { out.tray.book(me, 0, BookAct::Run { store, takes, gives, why: Why::UsedUp, rest: books::Rest::Usual }); }
        }

        // Some of the steers have learnt to go under the yoke this week. Without hay they learn nothing.
        for (b, steer, counts) in common.manger.broken(look, self.town) {
            let learn = look.books.has(store, steer).to_f64() / counts;
            let done = learn * 7.0 / look.given(&YOKE_DAYS);
            if !Amount::from_f64(done).is_some() { continue; }
            let mut takes = common.manger.hay().map_or(Vec::new(), |(hay, each)| common.manger.takes(hay, learn * b.eats * each * 7.0, |g| look.books.has(store, g).to_f64()));
            takes.retain(|t| t.1.is_some());
            takes.push((steer, Amount::from_f64(done * counts)));
            out.tray.book(me, 0, BookAct::Run { store, takes, gives: vec![(b.good, Amount::from_f64(done))], why: Why::Made, rest: books::Rest::Usual });
        }

        let mut tolls = std::mem::take(&mut self.tolls);
        tolls.sort_by_key(|t| t.0);
        let mut at = 0;
        while at < tolls.len() {
            let link = tolls[at].0;
            let mut due = 0.0;
            while at < tolls.len() && tolls[at].0 == link {
                due += tolls[at].1 as f64;
                at += 1;
            }
            let Some(owner) = look.ways.links.get(link).map(|l| l.owner).filter(|o| *o != Party::Nobody) else { continue };
            if let (Some(to), most) = (look.books.purses_of(owner).first(), Coin::from_f64(due)) {
                if most.is_some() {
                    out.tray.book(me, 0, BookAct::Pay { from: purse, to: *to, most, why: Why::Toll });
                }
            }
        }

        let mut owes = std::mem::take(&mut self.owes);
        owes.sort_by_key(|o| o.0);
        for of_one in owes.chunk_by(|a, b| a.0 == b.0) {
            let most = Coin::from_f64(of_one.iter().map(|o| o.1 as f64).sum());
            if let (Some(to), true) = (common.hauler(of_one[0].0), most.is_some()) { out.tray.book(me, 0, BookAct::Pay { from: purse, to: to.purse, most, why: Why::Freight }); }
        }

        self.jobs.as_agreed(look.books, me, look.day);

        // What it lays out in a week, and the vehicles it still wants, stay in the purse. For beasts as much as the cheapest of them that would do: whoever lacks
        // ten horses at three hundred pounds buys oxen for sixty. Not for those that nobody will sell him in the next months: one yard sat on four hundred thousand pounds for horses
        // that nobody bred, year after year. When there are some he has what a yard keeps, his partners and the bank.
        let a_week = self.lays_out(look, common, needs);
        let on_sale = |g: GoodId| price_of(look, self.town, g).filter(|_| cost::is_to_be_had(look, self.town, g));
        let lacking: f64 = needs.goods.iter().map(|(good, _, stands)| {
            let missing = stands - common.manger.lies(*good, |g| look.books.has(store, g).to_f64());
            if missing <= 0.0 { return 0.0; }
            // And for no more of them than come to this market in a quarter of a year.
            let comes = 3.0 * common.manger.lies(*good, |g| line(look, self.town, look.facts.ware(Ware::Good(g))).sold.to_f64().0);
            common.manger.cheapest(*good, on_sale).unwrap_or(0.0) * missing.min(comes)
        }).sum();
        // Without coin the hands go and the horses starve, and all that they would have earned is gone.
        let wages: f64 = self.jobs.iter().map(|j| books::WORKING_DAYS as f64 * j.hours * wage(look, common, self.town, Some(j.trade))).sum();
        crate::stores::paid_for(look, &mut self.broke, look.books.can_pay(purse).to_f64(), a_week);
        self.purse_weeks = crate::stores::coin(look, self.town, &self.broke, self.habit.patience, wages / a_week.max(1e-9) + look.given(&KEEPS)) as f32;
        let keeps = a_week * self.purse_weeks as f64 + lacking;
        self.spare = (look.books.can_pay(purse).to_f64() - keeps).max(0.0) as f32;
        if look.turn_among(self.key, 7, 4, "shares") {
            let over = (look.books.can_pay(purse).to_f64() - keeps - self.first_coin.to_f64() * look.given(&OWN_PART)) * look.given(&PAYS_OUT);
            if over > 0.0 {
                pay_owners(look, me, purse, Coin::from_f64(over), &mut out.tray);
            }
        }
        // What the freight has in it for whoever owns the carts, beside the waiting.
        let gains = a_week * rate::WEEKS_IN_YEAR * look.given(&KEEPS);
        let asks = Partners { me, key: self.key, town: self.town, purse, since: self.since, wants: keeps, gains };
        seek_owners(look, common, &asks, &mut self.asked, out);
    }

    /// How many of the seats meant for today had all they take.
    pub fn seated(&mut self, share: f64) { for w in &mut self.week { w.people *= share as f32; } }

    /// How much of last week's work on one kind of way had all it takes.
    pub fn ran(&mut self, kind: usize, share: f64) {
        let share = share.clamp(0.0, 1.0) * self.worn_on.get(kind).copied().unwrap_or(1.0) as f64;
        let Some(on) = self.fed_on.get_mut(kind) else { return };
        *on += ((share - *on as f64) * 0.3) as f32;
        let hours = |k: usize| self.fares.get(k).map_or(0.0, |f| self.work[k].km as f64 * f.hours_km as f64 + self.work[k].loads as f64 * f.hours_load as f64);
        let (all, done) = (0..self.work.len()).fold((0.0, 0.0), |s, k| (s.0 + hours(k), s.1 + hours(k) * self.fed_on[k] as f64));
        self.fed = if all > 0.0 { (done / all) as f32 } else { 1.0 };
    }

    /// For each kind of way the first on which the same vehicles go: the cart that comes home by the road takes the path tomorrow.
    fn same_carts(&self, look: &Look) -> Vec<usize> {
        let of: Vec<Option<GoodId>> = (0..self.work.len()).map(|k| self.sends(look, k, false).and_then(|c| c.vehicle)).collect();
        (0..of.len()).map(|k| of[k].and_then(|v| of.iter().position(|o| *o == Some(v))).unwrap_or(k)).collect()
    }

    /// Looks over the yard: which part of the horses and vehicles for each way stands there.
    fn look_over(&mut self, look: &Look, common: &Common, fleet: &Fleet) {
        let same = self.same_carts(look);
        // What the family itself can drive goes on any day, with a neighbour's cart if need be. But no neighbour has an engine to lend, and where there is none nothing goes
        // ([`cost::lent`]).
        let family = look.given(&FAMILY_HOURS) * look.given(&UNDER_WAY);
        for k in 0..self.work.len() {
            let there = |u: usize| fleet.on[k][u].iter().map(|p| p.1).sum::<f64>().min(1.0);
            let fare = self.fares.get(k).copied().unwrap_or_default();
            let sends = self.sends(look, k, false);
            let (vehicle, borrows) = (sends.and_then(|c| c.vehicle), sends.is_some_and(|c| cost::lent(look, c)));
            self.work[k].sound = if vehicle.is_none() && fare.stands[0] { 1.0 } else { there(0) as f32 };
            self.work[k].could_h = if vehicle.is_none() && fare.stands[0] { ALL_THERE_IS } else {
                (self.could_km(look, common, fleet, &same, k, false) * hours_of_km(look, &fare)).max(if borrows { family } else { 0.0 }).min(ALL_THERE_IS as f64) as f32
            };
            self.work[k].fuel_h = if cost::by_anybody(look, self.town, WayKindId::new(k)) { ALL_THERE_IS } else {
                let hours = hours_of_km(look, &fare).max(1e-12);
                (self.has_fuel_for(look, &self.goes(look, common, fleet, k, false), k, self.work[k].could_h as f64 * look.given(&CLEARS_DAYS) / hours) * hours).min(ALL_THERE_IS as f64) as f32
            };
            self.week[k].sound = there(1) as f32;
            self.week[k].idle = (self.could_km(look, common, fleet, &same, k, true) - self.yard_km(look, k, true)).clamp(0.0, ALL_THERE_IS as f64) as f32;
        }
    }

    /// What is scarcest in the yard for one kind of way.
    pub fn lacks(&self, look: &Look, common: &Common, kind: usize) -> Option<GoodId> {
        let (store, fleet) = (self.store?, self.fleet(look, common));
        let (needs, ought) = (self.needs(look, common, &fleet), self.ought(look, common, &fleet, kind, false));
        let part = |g: GoodId| needs.goods.iter().find(|n| n.0 == g && n.2 > 0.0).map(|n| stands(look, common, store, g) / n.2);
        ought.iter().flat_map(|(c, ..)| c.vehicle.into_iter().chain(c.burns.iter().map(|b| b.0))).filter_map(|g| Some((g, part(g)?))).filter(|g| g.1 < 1.0).min_by(|a, b| a.1.total_cmp(&b.1)).map(|g| g.0)
    }

    /// Hours of hands a day that it has, and that its work wants.
    pub fn hands(&self, look: &Look, common: &Common) -> (f64, f64) {
        let wants: f64 = self.needs(look, common, &self.fleet(look, common)).hours.iter().map(|h| h.1).sum::<f64>() / look.given(&UNDER_WAY);
        (self.jobs.hours(), wants)
    }

    /// Has it a purse and a yard to work with?
    pub fn stands(&self) -> bool { self.gone.is_none() && self.purse.is_some() && self.store.is_some() }
}

impl Work {
    /// So many hands' hours of loads more, for this place on the cart.
    fn hand_in(&mut self, place: usize, hours: f32) {
        self.waits_h += hours;
        self.inn.room_h[0] -= hours;
        self.queue[place] += hours;
        self.new[place] += hours;
    }
    pub fn forget(&mut self) { (self.waits_h, self.queue) = (0.0, Default::default()); }
}

impl Needs {
    /// Feed and fuel for so many kilometres of a vehicle in a day, and hands for so many.
    fn runs(&mut self, look: &Look, manger: &Manger, c: &Kind, km: f64, goes: f64) {
        for (trade, n) in &c.crew { self.hours_of(*trade, goes * n / c.km_an_hour.max(0.01)); }
        // Oats are used up. A horse stands in the yard and grows old there.
        for (good, n) in c.burns.iter().filter(|b| cost::works_years(look, b.0).is_none() && !manger.is_beast(b.0)) { self.good(*good, km * n, 0.0); }
    }
    /// The beasts that are good for so many, and the vehicles for so many; and how many kilometres wear them out, where he would buy the same again.
    fn stands(&mut self, look: &Look, manger: &Manger, c: &Kind, goes: f64, yard: f64, wears: Option<f64>) {
        let km = wears.unwrap_or(0.0);
        for (good, each) in beasts_of(look, manger, c) { self.good(good, 0.0, goes * each); }
        // Beasts are counted in the days' work of a horse, whichever they are.
        for (good, n) in c.burns.iter().filter(|b| cost::works_years(look, b.0).is_some()) {
            match (manger.beast(*good), manger.beasts.first()) { (Some(b), Some(horse)) => self.good(horse.good, km * n * b.does(), 0.0), _ => self.good(*good, km * n, 0.0) }
        }
        if let Some(v) = c.vehicle { self.good(v, km / c.life_km.max(1.0), yard / a_day_km(look, c)); }
    }
    fn hours_of(&mut self, trade: TradeId, hours: f64) {
        match self.hours.iter_mut().find(|h| h.0 == trade) {
            Some(h) => h.1 += hours,
            None => self.hours.push((trade, hours)),
        }
    }
    fn good(&mut self, good: GoodId, a_day: f64, stands: f64) {
        match self.goods.iter_mut().find(|g| g.0 == good) {
            Some(g) => {
                g.1 += a_day;
                g.2 += stands;
            }
            None => self.goods.push((good, a_day, stands)),
        }
    }
}

/// What goes with the vehicles of a yard.
struct Fleet {
    /// On each kind of way, for loads and for people: whose vehicles go there, by their place in the facts, and for which part of the work there are enough of them.
    on: Vec<[Vec<(u8, f64)>; 2]>,
    takes: Vec<Team>,
}
/// What all the work on one kind of way would take, if it went with one kind of vehicle: that and the beasts before it, and for which part of it they go there.
struct Team { kind: usize, people: bool, at: u8, part: f64, takes: Vec<(GoodId, f64)> }

/// So many of a good stand in a yard: beasts in the work of a horse, whichever they are.
fn stands(look: &Look, common: &Common, store: StoreId, good: GoodId) -> f64 { common.manger.lies(good, |g| look.books.has(store, g).to_f64()) }

/// The beasts that a team needs for a kilometre a day, in the work of a horse: they stand in the yard and grow old there.
fn beasts_of<'a>(look: &'a Look, manger: &'a Manger, c: &'a Kind) -> impl Iterator<Item = (GoodId, f64)> + 'a {
    c.burns.iter().filter_map(move |(good, n)| {
        let years = cost::works_years(look, *good)?;
        Some(match (manger.beast(*good), manger.beasts.first()) { (Some(b), Some(horse)) => (horse.good, n * rate::YEAR * years * b.does()), _ => (*good, n * rate::YEAR * years) })
    })
}

/// Hours of hands for a tonne-kilometre, those of putting it on and taking it off among them.
fn hours_of_km(look: &Look, fare: &Fare) -> f64 { fare.hours_km as f64 + 2.0 * fare.hours_load as f64 / look.given(&HAUL_KM) }

/// Kilometres that one vehicle goes in a usual day, those on which it waits for a load counted.
fn a_day_km(look: &Look, c: &Kind) -> f64 { c.km_an_hour.max(0.01) * c.hours_a_day.max(0.1) * look.given(&UNDER_WAY) }

/// Does it lie in a yard longer than a night?
fn keeps(look: &Look, good: GoodId) -> bool { look.facts.goods[good].spoils_a_day <= 0.5 }

/// What so many kilometres of a vehicle take out of the yard. Current is not in it: it was bought for
/// the week and has gone through the wire by the next morning, so nothing waits for it here. What only wears is made good
/// when there is some (`owed`), and no boat stays in port for want of a new sail.
fn used_up(look: &Look, common: &Common, store: StoreId, c: &Kind, drives: f64, owed: &mut Vec<(GoodId, f32)>) -> Vec<(GoodId, Amount)> {
    let mut takes: Vec<(GoodId, Amount)> = Vec::new();
    for (g, n) in c.burns.iter().filter(|b| keeps(look, b.0)) {
        if look.facts.goods[*g].burns.is_none() && !common.manger.is_beast(*g) && common.manger.instead(*g).len() == 1 {
            let at = owed.iter().position(|o| o.0 == *g).unwrap_or_else(|| { owed.push((*g, 0.0)); owed.len() - 1 });
            let all = n * drives + owed[at].1 as f64;
            let now = all.min(look.books.has(store, *g).to_f64()).max(0.0);
            owed[at].1 = (all - now) as f32;
            add(&mut takes, *g, Amount::from_f64(now));
            continue;
        }
        // Each team is written out with its own beast.
        if common.manger.is_beast(*g) { add(&mut takes, *g, Amount::from_f64(n * drives)); continue; }
        // Hay that does for oats is not there for the hay a second time.
        let has = |g: GoodId| (look.books.has(store, g) - takes.iter().find(|t| t.0 == g).map_or(Amount::NONE, |t| t.1)).at_least_none().to_f64();
        for (g, n) in common.manger.takes(*g, n * drives, has) { add(&mut takes, g, n); }
    }
    // Under a pack go whatever beasts stand in the yard, as they are counted when it is looked over, and each grows old by its part. While only a horse
    // was taken for it, a yard of oxen had none to take: not a sack left by the path, and nobody saw that anything was lacking.
    if let Some(v) = c.vehicle { for (g, n) in common.manger.takes(v, drives / c.life_km.max(1.0), |g| look.books.has(store, g).to_f64()) { add(&mut takes, g, n); } }
    takes.retain(|t| t.1.is_some());
    takes
}

/// What is left of beasts that are past work: a team grows old by so small a part each week. For an ox it is a good deal of beef.
fn from_the_butcher(common: &Common, takes: &[(GoodId, Amount)]) -> Vec<(GoodId, Amount)> {
    let mut out = Vec::new();
    for (g, n) in takes {
        for (k, each) in common.manger.beast(*g).into_iter().flat_map(|b| &b.killed) { add(&mut out, *k, Amount::from_f64(n.to_f64() * each)); }
    }
    out.retain(|t| t.1.is_some());
    out
}

fn add(list: &mut Vec<(GoodId, Amount)>, good: GoodId, amount: Amount) {
    match list.iter_mut().find(|l| l.0 == good) {
        Some(l) => l.1 += amount,
        None => list.push((good, amount)),
    }
}
