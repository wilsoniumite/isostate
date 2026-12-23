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

use crate::common::{Common, WEEKS_IN_YEAR, alive, heads, line, price_of, wage};
use crate::fares::{Fare, NOBODY, fares, loader, seen_from};
use crate::given::*;
use crate::house::{Out, RUN};
use crate::legs::{Leg, person_toll};
use crate::purses::{Partners, pay_owners, seek_owners};
use base::*;
use board::Look;
use books::{BookAct, Why};
use facts::{Carrier as Kind, Travels, Ware};
use market::{Ask, Bid, Habit};
use serde::{Deserialize, Serialize};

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
    /// The carriers of the old country begin with the yard that so many tonne-kilometres a day
    /// had filled in the years before. Nought once it stands.
    pub first_km: f32,
    /// Whose money set it up, until that has come.
    pub from: Option<MerchantId>,
    /// By kind of way.
    pub fares: Vec<Fare>,
    pub repriced: bool,
    /// Done in a day, gliding over a month; taken on today; and since the last week's end.
    pub work: Vec<Work>,
    pub today: Vec<Work>,
    pub week: Vec<Work>,
    /// Hours a day behind cattle, gliding, and today's.
    pub walks: [f32; 2],
    pub jobs: Vec<Job>,
    /// Hours of work that wait, and how many days that is.
    pub waits_h: f32,
    pub wait_days: f32,
    /// How much of its last weeks' work had feed, fuel and vehicles enough: on each kind of way,
    /// and on all of them together by the hours that go into each.
    pub fed_on: Vec<f32>,
    pub fed: f32,
    /// Owed to the owners of ways.
    pub tolls: Vec<(LinkId, f32)>,
    /// The round through the villages: pounds for a tonne, and tonnes a day, gliding over a
    /// month, and today's.
    pub round: f32,
    pub rounds: [f32; 2],
    /// Passenger-kilometres sold in a week, gliding, and since the last market.
    pub journeys: f32,
    pub sold: f32,
    pub reckons: u8,
    /// Until when it waits for partners, if it has asked for some.
    pub asked: Option<Day>,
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
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub(crate) struct Job {
    pub deal: DealId,
    pub trade: TradeId,
    /// Hours a day.
    pub hours: f32,
    pub until: Day,
}

/// What a carrier has to have for the work it does.
#[derive(Clone, Debug, Default)]
struct Needs {
    /// Working hours a day of each trade.
    hours: Vec<(TradeId, f64)>,
    /// Used up in a day, and standing in the yard.
    goods: Vec<(GoodId, f64, f64)>,
}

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
            first_km: 0.0,
            from: None,
            fares: Vec::new(),
            repriced: false,
            work: vec![Work::default(); kinds],
            today: vec![Work::default(); kinds],
            week: vec![Work::default(); kinds],
            walks: [0.0; 2],
            jobs: Vec::new(),
            waits_h: 0.0,
            wait_days: 0.0,
            fed_on: vec![1.0; kinds],
            fed: 1.0,
            tolls: Vec::new(),
            round: 0.0,
            rounds: [0.0; 2],
            journeys: 0.0,
            sold: 0.0,
            reckons: (key.0 % 7) as u8,
            asked: None,
        }
    }
    pub fn party(&self) -> Party { Party::Merchant(self.id) }
    /// What it asks beside its cost while loads are waiting.
    pub fn rush(&self, look: &Look) -> f64 { look.given(&RUSH) * self.wait_days as f64 / 7.0 }

    /// Hours of work that its hands can do in a day, if so large a part of them has a cart and
    /// a horse to do it with.
    fn able(&self, look: &Look, fed: f64) -> f64 {
        let hired: f64 = self.jobs.iter().map(|j| j.hours as f64).sum();
        ((hired * fed + look.given(&FAMILY_HOURS)) * look.given(&UNDER_WAY)).max(1.0)
    }

    /// Carts, horses and some weeks of feed, as they stand in any carter's yard in an old
    /// country. Nobody could buy so many in one week, and without a cart nothing moves.
    fn first_yard(&mut self, look: &Look, common: &Common, store: StoreId, out: &mut Out) {
        let Some((k, _)) = self.track(look) else { return };
        self.work[k].km = std::mem::take(&mut self.first_km);
        self.work[k].loads = (self.work[k].km as f64 / look.given(&HAUL_KM) * 2.0) as f32;
        let needs = self.needs(look, common);
        let weeks = look.given(&FEED_WEEKS);
        let gives: Vec<(GoodId, Amount)> = needs.goods.iter().map(|(g, a_day, stands)| (*g, Amount::from_f64(stands + a_day * 7.0 * weeks))).filter(|g| g.1.is_some()).collect();
        if !gives.is_empty() { out.tray.book(self.party(), 0, BookAct::Run { store, takes: Vec::new(), gives, why: Why::ByHand }); }
    }

    /// Loads handed over in the town today.
    pub fn take_on(&mut self, look: &Look, leg: &Leg, good: GoodId, tonnes: f64) {
        let g = &look.facts.goods[good];
        if g.travels == Travels::OnFoot {
            let beasts = tonnes / g.weight_t.max(1e-6);
            let hours = beasts * leg.km as f64 / look.given(&DROVE_KM_HOUR) / look.given(&DROVE);
            self.walks[1] += hours as f32;
            self.waits_h += hours as f32;
            return;
        }
        for (kind, km, loads) in &leg.on {
            if let Some(w) = self.today.get_mut(kind.index()) {
                w.km += (tonnes * *km as f64) as f32;
                w.loads += (tonnes * *loads as f64) as f32;
            }
        }
        self.waits_h += (tonnes * leg.hours as f64) as f32;
    }

    /// The track that carts have worn, and what it costs this carrier to go there.
    fn track(&self, look: &Look) -> Option<(usize, Fare)> {
        look.facts
            .way_kinds
            .iter()
            .filter(|(_, k)| k.worn && k.medium == facts::Medium::Road)
            .filter_map(|(k, _)| Some((k.index(), *self.fares.get(k.index())?)))
            .filter(|(_, f)| f.rate.tonne_km < crate::fares::NO_WAY)
            .min_by(|a, b| a.1.rate.tonne_km.total_cmp(&b.1.rate.tonne_km).then(a.0.cmp(&b.0)))
    }

    /// What a tonne costs between the town and its villages, over the mean of the way. Asked
    /// anew each day: while loads wait it is dearer, up to a week of them. Beyond that whoever
    /// has a cart goes himself, and his own time costs him about as much.
    fn round_costs(&self, look: &Look) -> f64 {
        let Some((_, f)) = self.track(look) else { return 0.0 };
        let km = look.board.towns.get(self.town).map_or(0.0, |t| t.way_km as f64);
        (f.rate.tonne_km * km + 2.0 * f.rate.tonne_load) * (1.0 + self.rush(look).min(look.given(&RUSH)))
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
        self.waits_h += (km * f.hours_km as f64 + 2.0 * tonnes * f.hours_load as f64) as f32;
        self.rounds[1] += tonnes as f32;
    }

    pub fn day(&mut self, look: &Look, common: &Common, out: &mut Out) {
        self.rounds = [self.rounds[0] + (self.rounds[1] - self.rounds[0]) / 30.0, 0.0];
        // What waited is a day's work less, and yesterday's loads go into the month's mean.
        let able = self.able(look, self.fed as f64);
        self.waits_h = (self.waits_h as f64 - able).max(0.0) as f32;
        self.wait_days = (self.waits_h as f64 / able) as f32;
        for k in 0..self.work.len() {
            let t = std::mem::take(&mut self.today[k]);
            let (w, week) = (&mut self.work[k], &mut self.week[k]);
            w.km += (t.km - w.km) / 30.0;
            w.loads += (t.loads - w.loads) / 30.0;
            w.people += (t.people - w.people) / 30.0;
            week.km += t.km;
            week.loads += t.loads;
        }
        self.walks[0] += (self.walks[1] - self.walks[0]) / 30.0;
        self.walks[1] = 0.0;

        // On the first day of all the towns are not on the board yet.
        let here = alive(look, self.town);
        self.repriced = here && (self.fares.is_empty() || look.turn(self.key, look.given(&FARES_DAYS) as i32, "fares"));
        if self.repriced {
            self.reckon_fares(look, common);
        }
        self.round = self.round_costs(look) as f32;
        let Some((purse, store)) = self.purse.zip(self.store).filter(|_| here) else { return };
        if self.first_km > 0.0 { self.first_yard(look, common, store, out); }
        let needs = self.needs(look, common);
        self.hire(look, common, &needs, purse, store, out);
        self.buy(look, common, &needs, purse, store, out);
        self.coaches(look, common, purse, store, out);
        if look.day.of_week() as u8 == self.reckons {
            self.reckon(look, common, &needs, purse, store, out);
        }
    }

    fn reckon_fares(&mut self, look: &Look, common: &Common) {
        let store = self.store;
        let has = |g: GoodId| store.is_some_and(|s| look.books.has(s, g).is_some());
        self.fares = seen_from(look, common, self.town, self.habit.patience.max(0.0), &has, |sees| fares(sees, look.facts));
    }

    /// Which of the facts' carriers it sends on a kind of way, for loads or for people.
    fn sends<'a>(&self, look: &Look<'a>, kind: usize, people: bool) -> Option<&'a Kind> {
        let fare = self.fares.get(kind)?;
        let at = if people { fare.rider } else { fare.rate.carrier };
        let facts: &'a facts::Catalogue = look.facts;
        if at == NOBODY { None } else { facts.way_kinds.rows().get(kind)?.carriers.get(at as usize) }
    }

    fn needs(&self, look: &Look, common: &Common) -> Needs {
        let mut n = Needs::default();
        let under_way = look.given(&UNDER_WAY);
        let hand = loader(look, common);
        for (k, w) in self.work.iter().enumerate() {
            if w.km > 0.0 {
                if let Some(c) = self.sends(look, k, false) {
                    n.vehicles(c, w.km as f64 / c.carries_t.max(1e-6), under_way);
                }
                if let Some(t) = hand {
                    n.hours_of(t, w.loads as f64 * self.fares[k].hours_load as f64);
                }
            }
            if w.people > 0.0 {
                if let Some(c) = self.sends(look, k, true) {
                    n.vehicles(c, w.people as f64 / c.seats.max(1e-6), under_way);
                }
            }
        }
        if let Some(t) = hand.filter(|_| self.walks[0] > 0.0) {
            n.hours_of(t, self.walks[0] as f64);
        }
        n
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
        let catch = 1.0 + self.waits_h as f64 / self.able(look, 1.0) / look.given(&CLEARS_DAYS);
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
            let has: f64 = self.jobs.iter().filter(|j| j.trade == trade && j.until > look.day + 7).map(|j| j.hours as f64).sum();
            if wants > has * 1.05 + 0.5 {
                let short = 1.0 - has / wants;
                // Freight has gone up by as much, so that is what an hour brings more.
                let worth = wage(look, common, self.town, Some(trade)) * (1.0 + self.rush(look) + look.given(&SHORT_OF_HANDS) * short);
                let steps = market::steps(Price::from_f64(worth), Amount::from_f64(wants - has), look.given(&PUTS_OFF));
                // The price is for an hour each working day; the purse has to last some weeks of it.
                let days = books::WORKING_DAYS as f64 * look.given(&PURSE_WEEKS);
                let spend = look.books.coin(purse).share(1.0 / days.max(1.0));
                // Each promise runs for a time of its own, or every carter of the region would
                // be out of work in the same week.
                let long = look.given(&JOB_DAYS) * look.luck(self.key, "hired for").nth(trade.0 as i64).between(0.7, 1.3);
                out.tray.bid(self.town, ware, Bid { who: self.party(), purse, store: Some(store), steps, spend, days: long as i32, pledge: None });
            } else if has > wants * look.given(&LAYS_OFF) + 1.0 {
                // Whoever came last goes first.
                let mut over = has - wants * 1.1;
                let me = self.party();
                for j in self.jobs.iter_mut().rev().filter(|j| j.trade == trade) {
                    if j.hours as f64 > over {
                        continue;
                    }
                    over -= j.hours as f64;
                    j.until = look.day;
                    out.tray.book(me, 0, BookAct::End { deal: j.deal });
                }
                self.jobs.retain(|j| j.until > look.day);
            }
        }
    }

    /// Feed, fuel and vehicles; and old vehicles that nothing needs any more are offered.
    fn buy(&self, look: &Look, common: &Common, needs: &Needs, purse: PurseId, store: StoreId, out: &mut Out) {
        let weeks = look.given(&FEED_WEEKS);
        for (good, a_day, stands) in &needs.goods {
            let ware = look.facts.ware(Ware::Good(*good));
            if !look.meets(self.town, ware) {
                continue;
            }
            // A yard grows by a part of what it lacks each week, so a month's rise in traffic
            // does not empty the wheelwright's shop in one day.
            let has = look.books.has(store, *good).to_f64();
            let used = a_day * 7.0;
            let target = if *stands > 0.0 { has.min(*stands) + (stands - has).max(0.0) * look.given(&YARD_GROWS) + used } else { used * weeks };
            let lacks = target - has;
            if lacks <= 0.0 {
                continue;
            }
            let l = line(look, self.town, ware);
            let Some(usual) = l.price.or(l.turned_away).map(Price::to_f64).or_else(|| cost::to_have(look, self.town, *good)) else { continue };
            // An empty manger is worth more than a half full one.
            let worth = usual * (1.0 + look.given(&EMPTY_MANGER) * (lacks / target).clamp(0.0, 1.0));
            let steps = market::steps(Price::from_f64(worth), Amount::from_f64(lacks), look.given(&PUTS_OFF));
            out.tray.bid(self.town, ware, Bid { who: self.party(), purse, store: Some(store), steps, spend: look.books.coin(purse).share(look.given(&ONE_DAY)), days: 0, pledge: None });
        }
        for (good, amount) in &look.books.store(store).goods {
            if needs.goods.iter().any(|g| g.0 == *good) || Some(*good) == common.journeys || !amount.is_some() {
                continue;
            }
            let ware = look.facts.ware(Ware::Good(*good));
            if !look.meets(self.town, ware) {
                continue;
            }
            if let Some(p) = line(look, self.town, ware).price {
                // Half worn, at half the price.
                out.tray.ask(self.town, ware, Ask { who: self.party(), purse, store: Some(store), amount: *amount, least: p.times(0.5), what: None });
            }
        }
    }

    /// Coaches, trains and buses for whoever wants to travel. The seats are made ready on the
    /// morning of the market day and gone by night, sold or not.
    fn coaches(&mut self, look: &Look, common: &Common, purse: PurseId, store: StoreId, out: &mut Out) {
        let Some(good) = common.journeys else { return };
        let ware = look.facts.ware(Ware::Good(good));
        if !look.meets(self.town, ware) {
            return;
        }
        let Some(town) = look.board.towns.get(self.town) else { return };
        let Some(node) = look.ways.nodes.get(town.node) else { return };
        // The best of the ways that leave the town.
        let hour = wage(look, common, self.town, common.labourer) * look.given(&TIME);
        let mut best: Option<(f64, usize)> = None;
        for id in &node.links {
            let Some(link) = look.ways.links.get(*id).filter(|l| l.closed.is_none()) else { continue };
            let k = link.kind.index();
            let Some(f) = self.fares.get(k).filter(|f| f.rider != NOBODY) else { continue };
            let costs = f.rate.person_km + f.rate.hours_km * hour;
            if best.is_none_or(|b| costs < b.0) {
                best = Some((costs, k));
            }
        }
        let Some((_, k)) = best else { return };
        let Some(c) = self.sends(look, k, true) else { return };

        let l = line(look, self.town, ware);
        if self.journeys <= 0.0 {
            self.journeys = (heads(look, self.town) * look.given(&FIRST_JOURNEYS)) as f32;
        } else {
            let all_gone = self.sold >= 0.95 * self.journeys;
            let seen = if all_gone { self.sold.max(self.journeys) + l.lacking().to_f64() as f32 * 7.0 / 30.0 } else { self.sold };
            self.journeys += (seen - self.journeys) * look.given(&FOLLOWS) as f32;
        }
        self.sold = 0.0;
        if self.journeys <= 0.0 {
            return;
        }
        let km = self.journeys as f64 * look.given(&SPARE_SEATS);
        let drives = km / c.seats.max(1e-6);
        self.today[k].people += km as f32;
        let mut takes: Vec<(GoodId, Amount)> = c.burns.iter().map(|(g, n)| (*g, Amount::from_f64(n * drives))).collect();
        if let Some(v) = c.vehicle {
            add(&mut takes, v, Amount::from_f64(drives / c.life_km.max(1.0)));
        }
        takes.retain(|t| t.1.is_some());
        let seats = Amount::from_f64(km);
        out.tray.book(self.party(), 0, BookAct::Run { store, takes, gives: vec![(good, seats)], why: Why::Made });
        // Whoever rides pays the tolls of the ways he is likely to take, as a load does.
        let least = Price::from_f64(self.fares[k].rate.person_km + person_toll(look, common, self.town));
        out.tray.ask(self.town, ware, Ask { who: self.party(), purse, store: Some(store), amount: seats, least, what: None });
    }

    /// Once a week: what the week's work used up, tolls, and what is left over.
    fn reckon(&mut self, look: &Look, common: &Common, needs: &Needs, purse: PurseId, store: StoreId, out: &mut Out) {
        let me = self.party();
        // Each kind of way by itself: for want of a sail no cart stands still.
        for k in 0..self.week.len() {
            let w = std::mem::take(&mut self.week[k]);
            let Some(c) = self.sends(look, k, false).filter(|_| w.km > 0.0) else { continue };
            let mut takes: Vec<(GoodId, Amount)> = Vec::new();
            let drives = w.km as f64 / c.carries_t.max(1e-6);
            for (g, n) in &c.burns {
                add(&mut takes, *g, Amount::from_f64(n * drives));
            }
            if let Some(v) = c.vehicle {
                add(&mut takes, v, Amount::from_f64(drives / c.life_km.max(1.0)));
            }
            takes.retain(|t| t.1.is_some());
            if !takes.is_empty() {
                out.tray.book(me, RUN + k as u32, BookAct::Run { store, takes, gives: Vec::new(), why: Why::UsedUp });
            }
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

        self.jobs.retain(|j| {
            let deal = look.books.deal(j.deal);
            j.until > look.day && deal.ended.is_none() && deal.from == me
        });

        // What it lays out in a week, and the vehicles it still wants, stay in the purse.
        let wages: f64 = self.jobs.iter().map(|j| books::WORKING_DAYS as f64 * j.hours as f64 * wage(look, common, self.town, Some(j.trade))).sum();
        let (mut a_week, mut lacking) = (wages, 0.0);
        for (good, a_day, stands) in &needs.goods {
            let each = price_of(look, self.town, *good).unwrap_or(0.0);
            a_week += each * a_day * 7.0;
            lacking += each * (stands - look.books.has(store, *good).to_f64()).max(0.0);
        }
        let keeps = a_week * look.given(&PURSE_WEEKS) + lacking;
        if look.turn(self.key, 30, "shares") {
            let over = (look.books.coin(purse).to_f64() - keeps - self.first_coin.to_f64() * look.given(&OWN_PART)) * look.given(&PAYS_OUT);
            if over > 0.0 {
                pay_owners(look, me, purse, Coin::from_f64(over), &mut out.tray);
            }
        }
        // What the freight has in it for whoever owns the carts, beside the waiting.
        let gains = a_week * WEEKS_IN_YEAR * look.given(&KEEPS);
        let asks = Partners { me, key: self.key, town: self.town, purse, since: self.since, wants: keeps, gains };
        seek_owners(look, common, &asks, &mut self.asked, out);
    }

    /// How much of last week's work on one kind of way had all it takes.
    pub fn ran(&mut self, kind: usize, share: f64) {
        let Some(on) = self.fed_on.get_mut(kind) else { return };
        *on += ((share.clamp(0.0, 1.0) - *on as f64) * 0.3) as f32;
        let hours = |k: usize| self.work[k].km as f64 * self.fares.get(k).map_or(0.0, |f| f.hours_km as f64);
        let (all, done) = (0..self.work.len()).fold((0.0, 0.0), |s, k| (s.0 + hours(k), s.1 + hours(k) * self.fed_on[k] as f64));
        self.fed = if all > 0.0 { (done / all) as f32 } else { 1.0 };
    }

    /// Has it a purse and a yard to work with?
    pub fn stands(&self) -> bool { self.gone.is_none() && self.purse.is_some() && self.store.is_some() }
}

impl Needs {
    fn vehicles(&mut self, c: &Kind, km: f64, under_way: f64) {
        let speed = c.km_an_hour.max(0.01);
        for (trade, n) in &c.crew {
            self.hours_of(*trade, km * n / speed);
        }
        for (good, n) in &c.burns {
            self.good(*good, km * n, 0.0);
        }
        if let Some(v) = c.vehicle {
            self.good(v, km / c.life_km.max(1.0), km / (speed * c.hours_a_day.max(0.1) * under_way));
        }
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

fn add(list: &mut Vec<(GoodId, Amount)>, good: GoodId, amount: Amount) {
    match list.iter_mut().find(|l| l.0 == good) {
        Some(l) => l.1 += amount,
        None => list.push((good, amount)),
    }
}
