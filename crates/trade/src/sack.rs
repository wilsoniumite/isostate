//! The one question a merchant has for each sack: sell it here now, keep it, or send it
//! elsewhere? (design page 10). Whatever is worth most is what the merchant asks.
//!
//! What keeps this from herding and from swinging:
//!
//! * **A price answers the stock that is there.** Each week a merchant thinks afresh what a
//!   sack is worth, from prices everybody can see, and then looks at how many weeks the
//!   stock will last, what is on the road counted in. Nobody goes on raising an ask because
//!   it was raised last week.
//! * **What is asked here and what is sent here go by two thoughts.** An ask leans on what
//!   people are used to pay, and so does not run after itself. A sack that will be sold here in
//!   some weeks is worth what the last market paid, and the more what people are used to the
//!   longer it has to lie. So a dear town draws carts as soon as the gap pays for the way.
//! * **Each orders for their own customers.** An order fills a shelf up to so many weeks of
//!   what this house sells, less what it has and what is coming. A hundred houses that see
//!   one gap together send what is missing, because each one's share of the customers is
//!   a share of the gap.
//! * **Caution costs little.** A merchant takes buyers to be stiffer than they are and so
//!   sends too little at first. The next cart goes in a week.
//! * **Nobody waits for the others.** How much is on its way to a town each knows as far as the news of it has come to him ([`crate::looking`]). So
//!   where a gap opens more is sent than would close it, and whoever comes last sells at a loss.
//! * **Every consignment has a cost of its own,** so a shelf that sells little is filled
//!   seldom and by the cartload.

use crate::common::{Common, WEEKS_IN_MONTH, WEEKS_IN_YEAR, goes_for, letter_weeks, letters_until, line, price_of, wage};
use crate::given::*;
use crate::house::{House, Out};
use crate::mouths::as_far_as_used;
use crate::seasons::lasting;
use base::*;
use board::Look;
use facts::Ware;
use judging::{Ahead, Costs, Lies};
use market::{Ask, Bid, Habit};

/// Somewhere that would take more of a good.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Pull {
    pub desk: u8,
    /// What a sack here is worth because it could be sold there: the price there, less the
    /// merchant's own, less the way.
    pub top: f64,
    /// How much is missing there.
    pub lacks: f64,
    /// How much is fetched there at one time.
    pub lot: f64,
    /// What a measure fetches there, by the last letter.
    pub worth: f64,
}

/// Something a desk would buy today, before anybody has looked into the purse.
pub(crate) struct Wish {
    pub desk: u8,
    pub ware: WareId,
    pub steps: [(Price, Amount); 4],
    /// Pounds, if all of it could be had.
    pub coin: f64,
    /// Pounds for as much of it as comes to this market in a usual week. A purse is filled for
    /// that. A house that would like a thousand camels where none are for sale needs no coin
    /// for them, and would only keep it from the desk where corn lies cheap.
    pub finds: f64,
    /// Pounds gained for each pound laid out.
    pub gain: f64,
}

/// The part of its worth that a sack loses in a week on a shelf: by waiting, by spoiling,
/// to whoever lets the room, and to thieves.
pub(crate) fn keeping(look: &Look, common: &Common, habit: &Habit, town: TownId, good: GoodId, worth: f64) -> f64 {
    let g = &look.facts.goods[good];
    let room = common.shop_room.map_or(0.0, |w| line(look, town, w).price.map_or(0.0, Price::to_f64) / WEEKS_IN_MONTH * g.under_a_roof_m3() / look.given(&ROOM_M3));
    habit.patience.max(0.0) / WEEKS_IN_YEAR + 7.0 * g.spoils_a_day + room / worth.max(1e-9) + crate::thieves::take(look, town) / WEEKS_IN_YEAR
}

/// Pounds for selling one measure over a counter.
pub(crate) fn counter(look: &Look, common: &Common, town: TownId, good: GoodId) -> f64 {
    let hours = common.counter_h[good] as f64;
    if hours <= 0.0 {
        return 0.0;
    }
    let hour = common.services[0].and_then(|s| price_of(look, town, s)).unwrap_or_else(|| wage(look, common, town, common.labourer));
    hours * hour
}

impl House {
    /// Where else a good lying at this shelf's desk could go. A house deals between its home
    /// and each of its other desks: from home to all of them, from each of them home.
    pub fn pulls(&self, at: usize, look: &Look, common: &Common) -> Vec<Pull> {
        let here = &self.shelves[at];
        let from = self.desks[here.desk as usize].town;
        let mut pulls = Vec::new();
        for i in self.of(here.good) {
            let s = &self.shelves[i];
            // Only one of the two may be away from home.
            if i == at || (here.desk != 0 && s.desk != 0) {
                continue;
            }
            let desk = &self.desks[s.desk as usize];
            if desk.store.is_none() || common.is_forbidden(desk.town, s.good) {
                continue;
            }
            let Some(p) = self.pull(i, from, look, common) else { continue };
            if p.top > 0.0 && p.lacks > 0.5 * p.lot { pulls.push(p); }
        }
        pulls.sort_by(|a, b| b.top.total_cmp(&a.top).then(a.desk.cmp(&b.desk)));
        pulls
    }

    /// What a sack in another town is worth because this shelf could sell it, and how much is missing here: by the last
    /// letter that has come from there, and what has been sent since it was written. If the price has fallen meanwhile,
    /// the cart comes to a market that no longer wants it.
    pub fn pull(&self, i: usize, from: TownId, look: &Look, common: &Common) -> Option<Pull> {
        let shelf = &self.shelves[i];
        let town = self.desks[shelf.desk as usize].town;
        let s = shelf.as_told(look.day, letters_until(look, town, from));
        if s.want <= 0.0 || s.worth <= 0.0 { return None; }
        let good = shelf.good;
        let way = common.way(look, from, town, good, s.worth as f64)?;
        let worth = s.worth as f64;
        let keeps = keeping(look, common, &self.habit, town, good, worth);
        // It is sold, on average, when half the shelf has gone. What is laid in for the winter lies
        // longer, and is dearer by as much when it is sold: whoever has to bring it then pays more.
        let usual = (s.want - s.laid - s.season).max(0.0) as f64;
        let weeks = way.weeks + 0.5 * usual / (s.sells as f64).max(usual / WEEKS_IN_YEAR).max(1.0e-9);
        let top = worth / (1.0 + self.habit.margin.max(0.0)) / (1.0 + keeps * weeks) - way.pounds - counter(look, common, town, good);
        // What is to last there from one harvest to the next is bought there or not at all: when it runs out it can still be sent. Two desks that both
        // meant to be the barn sent one another three hundred tonnes of maize to and fro every other week, as now the one and now the other price was better.
        let lacks = (s.want - s.season) as f64 + (shelf.asked - s.asked).max(0.0) - s.has as f64 - (shelf.sent - s.sent).max(0.0);
        Some(Pull { desk: shelf.desk, top, lacks, lot: s.lot as f64, worth })
    }

    /// From which other desk of this house a good comes here cheapest: that town, and what a measure costs
    /// then, the way counted in.
    fn comes_from(&self, at: usize, look: &Look, common: &Common) -> Option<(TownId, f64)> {
        let here = &self.shelves[at];
        let to = self.desks[here.desk as usize].town;
        self.of(here.good)
            .filter(|i| {
                let s = &self.shelves[*i];
                *i != at && s.buys && s.worth > 0.0 && (here.desk == 0 || s.desk == 0)
            })
            .filter_map(|i| {
                let s = &self.shelves[i];
                let from = self.desks[s.desk as usize].town;
                Some((from, s.worth as f64 + common.way(look, from, to, s.good, here.worth as f64)?.pounds))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)))
    }

    /// Weeks' use of a good that ought to be laid in here today, because the way from there is dear or shut
    /// in some months of a usual year; and if it is so today, the weeks for which that will last.
    fn winter(look: &Look, common: &Common, [from, to]: [TownId; 2], good: GoodId, worth: f64, keeps: f64) -> Option<(f64, f64)> {
        let leg = common.goes(look, from, to, good)?;
        let pays = common.pays_t[good];
        let (by_month, today) = (leg.by_month.as_ref()?.map(|m| m * pays), leg.tonne as f64 * pays as f64);
        Some((cost::lays_in(look, &by_month, today, worth, keeps), cost::holds_until(look.day, &by_month, today)))
    }

    /// Market day for one good at one desk. Thinks again about what it is worth and how much
    /// there should be, offers what there is, and says what it would buy.
    pub fn market_day(&mut self, at: usize, look: &Look, common: &Common, out: &mut Out) -> Option<Wish> {
        let mut s = self.shelves[at];
        let desk = &self.desks[s.desk as usize];
        let (purse, store) = desk.open()?;
        let town = desk.town;
        if common.is_forbidden(town, s.good) {
            return None;
        }
        let ware = look.facts.ware(Ware::Good(s.good));
        let line = line(look, town, ware);
        let margin = self.habit.margin.max(0.0);
        let have = self.lies(look, at);

        // Where nobody else sells it and nobody wants it at this price, it was bought too dear. And so it was if
        // it goes so slowly that it will lie there for half a year yet, while others sell for less: what it cost
        // is spent, and he takes a little off that in his own mind every week.
        let dead = have > s.sold as f64 / 7.0 * look.given(&GIVES_UP_DAYS) && line.price.is_none_or(|p| p.to_f64() < s.paid as f64);
        if have > 0.0 && dead && (s.sold <= 0.0 || line.price.is_some()) {
            s.paid *= (1.0 - self.habit.step.clamp(0.0, 1.0)) as f32;
        }
        // What this house sells here in a week. An empty shelf does not say how much would
        // have been sold, so then its share of those who went without is added.
        if s.sells > 0.0 || s.sold > 0.0 {
            // And whoever sold all that he put out has not seen that he would sell no more, though it was little
            // because the rest is on the road still. Else a shelf that has just been begun would be given up
            // before the first cart has come.
            let ran_out = have <= 0.1 * s.sold as f64 || (have <= 0.0 && s.sold <= 0.0) || (s.put > 0.0 && s.sold as f64 >= look.given(&AS_GOOD_AS_ALL) * s.put as f64);
            let custom = (s.sold - s.passed).max(0.0) as f64;
            let seen = if ran_out {
                let others = common.crowd(town, s.good).shelves.max(1) as f64;
                // They come again every week, and are the same who came last week. Whoever added them each time to what he
                // believes already would after half a year of an empty shelf mean to sell a thousand times what the town uses.
                let asks = if s.tag.0 > 0 { s.tag.to_f64() } else { s.worth as f64 };
                (custom + common.wanted(&line, asks)[1] / WEEKS_IN_MONTH / others).max(s.sells as f64 * if s.sold > 0.0 { custom / s.sold as f64 } else { 1.0 })
            } else {
                custom
            };
            s.sells += ((seen - s.sells as f64) * look.given(&FOLLOWS)) as f32;
            (s.sold, s.passed) = (0.0, 0.0);
        }

        crate::stores::lived(look, &mut s, &line);
        self.shelves[at] = s;
        self.hears(at, look, common);
        s.sells = self.shelves[at].sells;

        // What he adds to what it cost him, and that is more where he is the only one who has it.
        let sold = line.sold.to_f64() / WEEKS_IN_MONTH;
        let margin = margin * market::adds_alone(look.givens, if sold > 0.0 { (s.sells as f64 / sold).min(1.0) } else { 1.0 });
        // What a sack should fetch here.
        // What it cost him: the sack, the hour at the counter, and what he adds for the risk.
        let paid = (s.paid > 0.0).then(|| Price::from_f64(s.paid as f64 * (1.0 + margin) + counter(look, common, town, s.good)));
        let seen = line.seen();
        let thinks = self.habit.expects(&seen, paid).map(Price::to_f64);
        let worth = match (line.price, line.turned_away) {
            // Nobody sold it here, and somebody would have given so much for it.
            (None, Some(_)) => goes_for(look, town, s.good, &line),
            (Some(price), _) => thinks.or(Some(price.to_f64())),
            // Or it is new here, and somebody asks so much for the first of it.
            (None, None) => thinks.or(line.next.map(Price::to_f64)),
        }
        // And whatever the last one gave for it, he asks who will use it.
        .map(|w| as_far_as_used(&line, w))
        .filter(|w| *w > 0.0)?;

        // How many weeks the shelf should last.
        let keeps = keeping(look, common, &self.habit, town, s.good, worth);
        let hour = wage(look, common, town, common.labourer);
        let a_week = s.sells as f64 * worth;
        // Fetching often costs a waybill each time, and seldom costs waiting: the two are
        // even at this many weeks (Harris 1913).
        let lot = if a_week > 0.0 { maths::sqrt(2.0 * look.given(&LOT_HOURS) * hour / (a_week * keeps.max(1e-6))) } else { 0.0 };
        let safety = self.safe_on(look, common, town, &s, &line);
        // What lies here has to last until more is here: until they have read there that it runs low, and until the cart
        // has come. A wire takes the first away.
        let comes = self.comes_from(at, look, common);
        let writes = comes.map_or(0.0, |c| letter_weeks(look, town, c.0));
        let every_day = writes + s.lead as f64 + 1.0 + safety;
        let shelf_weeks = lasting(look, every_day + lot, keeps);
        // And where it is bought from those who make it, how long it is until more is made. A
        // town that is served from another keeps no corn for the spring: that lies where it was
        // reaped, and comes when it is sent for.
        let refilled = comes.is_some_and(|c| c.1 < line.price.map_or(worth, Price::to_f64));
        // The way may be shut for a part of the year. Then as much is laid in as it pays to have lying,
        // and what lies here when it is shut has to last until it opens.
        let winter = comes.filter(|_| s.sells > 0.0).and_then(|c| House::winter(look, common, [c.0, town], s.good, worth, keeps));
        let (lays, holds) = winter.unwrap_or_default();
        s.comes = winter.and(comes).map(|c| c.0);
        let made = if s.buys && !refilled { common.seasons.ahead(s.good) } else { 0.0 };
        let ahead = made.max(lays).max(holds);
        let season_weeks = lasting(look, made, keeps);
        let winter_weeks = (lasting(look, lays, keeps) - season_weeks).max(0.0);
        // What is sent for now is sold in a few weeks at about today's price. Only what has to
        // lie until a harvest is worth what people are used to. A crumb that somebody rich took at a mad price says next to nothing of what a
        // herd of horses would bring (`WareLine::told`).
        let by_season = ahead / (ahead + every_day);
        let soon = line.told.or(line.price).map_or(worth, |p| maths::lerp(as_far_as_used(&line, p.to_f64()), worth, by_season));
        s.worth = soon as f32;
        // A good that fetches more than it costs to bring is brought in larger amounts, until
        // it does not. Everybody who sells it here does the same, each to their own part.
        let costs = s.paid as f64 * (1.0 + margin) + counter(look, common, town, s.good);
        let more = if s.paid > 0.0 && s.sells > 0.0 { maths::pow(soon / costs, look.given(&BEND)) } else { 1.0 };
        let goes_on: f64 = if s.buys && s.desk == 0 { self.of(s.good).filter(|i| *i != at).map(|i| self.shelves[i].sells as f64).sum() } else { 0.0 };
        s.laid = (s.sells as f64 * winter_weeks) as f32;
        s.season = ((s.sells as f64 + goes_on) * season_weeks * more) as f32;
        s.want = (s.sells as f64 * shelf_weeks * more) as f32 + s.season + s.laid;
        s.lot = (s.sells as f64 * lot) as f32;
        s.writes(look.day, have + s.road);
        self.shelves[at] = s;

        let pulls = self.pulls(at, look, common);

        // The ask. A sack is worth here what it will fetch when its turn comes; elsewhere,
        // what it fetches there less the way. It goes for no less than the better of the two.
        let coming = have + s.road;
        let flows = (s.sells as f64 + if ahead > 0.0 { goes_on } else { 0.0 }).max(coming / (2.0 * WEEKS_IN_YEAR));
        let own_weeks = if flows > 0.0 { coming / flows } else { 0.0 };
        let elsewhere = pulls.first().map_or(0.0, |p| p.top);
        // What is stored from harvest to harvest is sold bit by bit through the year. So it fetches what he expects of the
        // middle of that time and not today's price: more than today in a cheap autumn, and less in a dear one.
        let years = Ahead { now: worth, usual: Ahead::of(&self.habit, &seen, paid).map_or(worth, |a| a.usual) };
        let fetches = maths::lerp(worth, years.in_years(look.givens, 0.5 * ahead / WEEKS_IN_YEAR), by_season);
        let floor = (fetches / (1.0 + keeps * own_weeks)).max(elsewhere);
        // For what comes once a year it is the whole town's stock that counts, whoever has it:
        // all of it has to last until the same harvest.
        let use_a_week = line.used.to_f64().max(line.sold.to_f64()) / WEEKS_IN_MONTH;
        let town_weeks = if use_a_week > 0.0 { line.stored.to_f64() / use_a_week } else { own_weeks };
        let in_stock = own_weeks * (1.0 - by_season) + town_weeks * by_season;
        let wanted = (shelf_weeks + (season_weeks + winter_weeks).max(lasting(look, holds, keeps))).max(1.0 / 7.0);
        // What is made he sells at the price on his door, all of it, and changes that only when it is
        // some way off. A sack of corn has the price of the day.
        let raw = look.facts.find.raw[s.good];
        let ask = if raw {
            // What comes off the land lies in the farmers' barns as well as in his, and goes for no less than it is worth to keep it
            // ([`Ahead::to_keep`]). With more of it in the town than can go before the next harvest that is less by as much longer as the
            // last sack has to wait; what another town gives still holds. In a usual year nobody keeps corn over for long, and after a cheap
            // one he does: that is what a corn factor lives by.
            let lies = look.board.off_land(town, s.good).map_or(Lies { weeks: in_stock, until: wanted, every: 0.0, grows: 1.0, lacks: 0.0 }, |x| Lies { weeks: x.weeks as f64, until: x.until as f64, every: x.every as f64, grows: x.grows as f64, lacks: x.lacks as f64 });
            let waits = self.habit.patience.max(0.0);
            let kept = years.to_keep(look.givens, Costs { waits, wastes: (keeps * WEEKS_IN_YEAR - waits).max(0.0) }, lies);
            let floor = if by_season > 0.0 || in_stock > wanted { kept.max(elsewhere) } else { floor };
            self.habit.of_the_day(Price::from_f64(worth.max(elsewhere)), Price::from_f64(floor), in_stock, wanted)
        } else {
            self.habit.next_ask(Price::from_f64(worth.max(elsewhere)), Price::from_f64(floor), in_stock, wanted)
        };
        // With more lying there than he sells in the time he reckoned with, he thinks of what it cost him and asks less, as a workshop does with a full
        // shelf (`works::market_day::after`). Without this a house that is alone goes by its own price of last week for ever: a hundred cattle stood for a year at
        // twice what they had cost, in a town that bought twenty a week. What has to last until a harvest is no such heap.
        let ask = if let Some(fair) = paid.map(Price::to_f64).filter(|fair| *fair > 0.0 && ask.to_f64() > *fair && have > 0.0) {
            let has = have / (s.sells as f64).max(have / WEEKS_IN_YEAR);
            let over = ((has - every_day) / (has + every_day)).max(0.0) * (1.0 - by_season);
            ask.times(maths::pow(fair / ask.to_f64(), self.habit.made.cost.clamp(0.0, 1.0) * over)).max(Price::from_f64(elsewhere))
        } else { ask };
        self.shelves[at].put = have as f32;
        let tag = if raw { ask } else { self.habit.tag(s.tag, ask, Price::from_f64((s.paid as f64).min(floor)).max(Price(1))) };
        let tag = tag.max(look.board.mints(town, s.good).unwrap_or(Price(0)));
        self.shelves[at].tag = tag;
        if have > 0.0 && tag.0 > 0 && !raw {
            out.tray.ask(town, ware, Ask { who: self.party(), purse, store: Some(store), amount: Amount::from_f64(have), least: tag, each: None, what: None });
        }
        if have > 0.0 && ask.0 > 0 && raw {
            // Stock that has to last until a harvest is stretched to it; a shelf that is filled
            // every few weeks may run low.
            let lasts = maths::lerp(own_weeks.min(wanted), wanted, by_season).max(1.0);
            let all = Amount::from_f64(have);
            // So much should go this week at that price; and as much again of what is kept back,
            // for somebody who gives more.
            // It is what lies here and what is on its way together that lasts so long. Whoever spread what lies here alone over those weeks put out half
            // of what he meant to sell, in the very towns that live by carts, and asked the more for the rest.
            let whole = coming.max(have);
            let first = market::pace(Amount::from_f64(whole), 7.0 * lasts, 7.0).min(all);
            self.shelves[at].put = first.to_f64() as f32;
            let second = (all - first).min(first);
            let dearer = ask.times(1.0 + margin + self.habit.step.max(0.0));
            // The rest is there as well. Whoever takes it takes it from the weeks to come, and
            // it is as much dearer as those will be with so much less.
            let third = all - first - second;
            let missing = 1.0 - (0.5 * third.to_f64() / whole).min(1.0);
            let dearest = ask.times(maths::pow((1.0 - missing).max(1e-3), -1.0 / look.given(&BEND).max(0.05))).max(dearer);
            for (amount, least) in [(first, ask), (second, dearer), (third, dearest)] {
                if amount.is_some() {
                    out.tray.ask(town, ware, Ask { who: self.party(), purse, store: Some(store), amount, least, each: None, what: None });
                }
            }
        }

        if !s.buys {
            return None;
        }
        // What it would buy: for this shelf, and for those that are filled from here.
        let mut lists = pulls;
        let lacks = s.want as f64 - coming;
        if lacks > 0.5 * s.lot as f64 && lacks > 0.0 {
            let top = fetches / (1.0 + margin) / (1.0 + keeps * 0.5 * wanted) - counter(look, common, town, s.good);
            if top > 0.0 {
                lists.push(Pull { desk: s.desk, top, lacks, lot: s.lot as f64, worth: fetches });
            }
        } else {
            // There is some to spare already, and it goes first.
            let mut spare = -lacks;
            for p in &mut lists {
                let from_here = spare.clamp(0.0, p.lacks);
                p.lacks -= from_here;
                spare -= from_here;
            }
        }
        // Never dearer than what it sells for itself on the same day.
        let below = if have > 0.0 { tag.to_f64() * 0.98 } else { f64::INFINITY };
        let market = line.price.map(Price::to_f64);
        // While he is pressed for coin he leaves alone what would bring him little on it.
        let pinch = 1.0 + self.pinch.max(0.0) as f64;
        lists.retain_mut(|p| {
            p.top = p.top.min(below);
            if market.is_some_and(|m| p.top < m * pinch) && pinch > 1.01 { return false; }
            // A bid far under the price only takes up the list.
            p.lacks > 0.0 && market.is_none_or(|m| p.top > 0.6 * m)
        });
        lists.sort_by(|a, b| b.top.total_cmp(&a.top).then(a.desk.cmp(&b.desk)));
        let steps = steps(&lists, look.given(&BEND))?;
        let first = lists.first()?;
        let at_price = |p: f64| market.map_or(p, |m| m.min(p));
        let coin = lists.iter().map(|p| p.lacks * at_price(p.top)).sum::<f64>();
        let gain = first.top / at_price(first.top).max(1e-9) - 1.0;
        // What nobody will sell him for what he offers takes no coin either.
        let finds = if market.is_none_or(|m| first.top >= m) { coin.min(line.offered.to_f64() / WEEKS_IN_MONTH * at_price(first.top)) } else { 0.0 };
        Some(Wish { desk: s.desk, ware, steps, coin, finds, gain })
    }

    /// Lays out the coin at each desk among the day's wishes, the most gainful first. Not all
    /// of it: tomorrow other goods meet.
    pub fn spend(&mut self, mut wishes: Vec<Wish>, look: &Look, out: &mut Out) {
        wishes.sort_by(|a, b| a.desk.cmp(&b.desk).then(b.gain.total_cmp(&a.gain)).then(a.ware.cmp(&b.ware)));
        let mut left: Option<(u8, Coin)> = None;
        for w in wishes {
            let spare = self.spare(look, w.desk as usize);
            let desk = &mut self.desks[w.desk as usize];
            let Some((purse, store)) = desk.open() else { continue };
            desk.meant += w.finds as f32;
            let coin = match left {
                Some((d, coin)) if d == w.desk => coin,
                _ => spare.share(look.given(&ONE_DAY)),
            };
            // A little over, since the price may have gone up since last week.
            let most = Coin::from_f64(w.coin * (1.0 + self.habit.margin.max(0.0))).min(coin);
            left = Some((w.desk, coin - most.min(Coin::from_f64(w.finds))));
            // And beyond that on trust, as far as whoever sells it lets him.
            let trusted = self.trust.a_month.is_some();
            // He pays today where his purse is as full as he likes it, and keeps what is in it where it is not.
            let full = spare.to_f64() > self.desks[w.desk as usize].outlay as f64 * self.purse_weeks as f64;
            let how = if !trusted { market::NO_TRUST } else if full { market::COIN_FIRST } else { market::TRUST_FIRST };
            if most.is_some() || trusted {
                let town = self.desks[w.desk as usize].town;
                if let Ware::Good(good) = look.facts.wares[w.ware] {
                    // As far as the coin goes, and at what it cost last week: that is how the board counts what was lacking.
                    let l = line(look, town, w.ware);
                    let at = l.price.or(l.going).or(l.slow).unwrap_or(w.steps[0].0);
                    let would: f64 = w.steps.iter().filter(|s| s.0 >= at).map(|s| s.1.to_f64()).sum();
                    let much = if trusted { would } else { would.min(most.to_f64() / at.to_f64().max(1e-9)) };
                    out.events.push(crate::house::Event::Bids { town, good, much });
                }
                out.tray.bid(town, w.ware, Bid { who: self.party(), purse, store: Some(store), steps: w.steps, spend: most, days: how | market::TO_KEEP | market::TO_SELL, pledge: None });
            }
        }
    }
}

/// A list of four steps, the keenest first: three places that want it, all others with the
/// third, and a last step for a bargain.
fn steps(lists: &[Pull], bend: f64) -> Option<[(Price, Amount); 4]> {
    let last = lists.last()?;
    let mut steps = [(Price(0), Amount::NONE); 4];
    for (i, p) in lists.iter().enumerate() {
        let at = i.min(2);
        steps[at].0 = Price::from_f64(p.top);
        steps[at].1 += Amount::from_f64(p.lacks);
    }
    // A fifth cheaper, and by so much more could be sold on.
    let total: f64 = lists.iter().map(|p| p.lacks).sum();
    steps[3] = (Price::from_f64(last.top * 0.8), Amount::from_f64(total * bend * 0.2));
    // Unused steps stand last and are nought.
    let used = lists.len().min(3);
    if used < 3 {
        steps[used] = steps[3];
        steps[3] = (Price(0), Amount::NONE);
    }
    steps.iter().any(|s| s.1.is_some()).then_some(steps)
}
