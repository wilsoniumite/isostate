//! Everything that a group of households remembers, sorted by what becomes of it when the group is cut in two, when two become one, and
//! when one begins.
//!
//! | | Cut in two | Two become one | One begins with people of another |
//! |---|---|---|---|
//! | [`Sums`]: what all of them have, use and do together | each side has its part by heads | added up | as large a part as they were of the other |
//! | [`Means`]: what is true of one of them, taken all in all | both go on with the same | blended by heads, and what couples think by wives | the same |
//! | [`Habits`]: what they go by | both go on with the same | whoever comes falls in with those who are there | the same |
//! | [`Holds`]: what stands in the books in their name | goes whole, with the promise, within days; until then the hours that are promised are parted | one list | those hours, and else nothing yet |
//! | [`Days`]: when they last did something | both go on with the same | of those who are there | they begin today |
//! | [`Coming`]: what is on its way to a group without a purse | stays | | nothing |
//!
//! Beside these stands in [`crate::group::Group`] itself what tells one group from another, its people, and what they have lived through, which
//! has a rule of its own ([`judging::Lived`]).

use crate::group::{Able, Held, Slot, WantNow, Week};
use crate::kit::{Kit, LEVELS};
use crate::making::Bench;
use crate::own::Own;
use crate::placed::{AtBank, Placed, PutIn};
use base::*;
use cost::roll::Roll;
use serde::{Deserialize, Serialize};

/// What all of a group have, use and do together: rooms, bread for a week, pounds a year. With twice the people it is twice as much.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct Sums {
    pub wants: Vec<WantNow>,
    pub slots: Vec<Slot>,
    pub able: Able,
    /// What it does on ground of its own, and has from there.
    pub own: Own,
    /// Houses of its own among its rooms, and those of its people who have no roof ([`crate::roofs`]).
    pub roofs: crate::roofs::Roofs,
    pub benches: Vec<Bench>,
    /// All rooms it lives in, and those of them that it will still have in a month.
    pub rooms: f32,
    pub lasting: f32,
    /// Of the lasting ones those that it rents, in the streets of the town and in the lanes of its villages.
    pub leased: [f32; 2],
    /// Grown people it takes to eat as much as it does.
    pub mouths: f32,
    /// Hours of housework a day that things and services give back.
    pub spared: f32,
    /// Units of help in the house bought on the spot since the last week was added up.
    pub helped: f32,
    /// Measures of everything that heals bought or given since the last week was added up, by place in `Kit::heals`.
    pub heals: Vec<f32>,
    /// Kilograms of tobacco smoked since its people were last counted.
    pub smokes: f32,
    /// By level of school: months of it to be bought in a year, and those bought since its people were last counted.
    pub school_need: [f32; LEVELS],
    pub school_had: [f32; LEVELS],
    /// Of students: months at a university that are paid for and not yet shared out among them
    /// ([`crate::studies`]).
    pub places: f32,

    /// Coin at hand and with a bank, less what belongs to the benches, as of the last look.
    pub last_coin: Coin,
    pub week: Week,
    /// Pounds a year for the whole group, slowly, by where they came from.
    pub income: [f32; 5],
    pub rent: f32,
    /// Pounds a year that go without anything bought: taxes, help for kin.
    pub taken: f32,
    /// Tonnes that the carrier brought out to its people in the villages or took to town for
    /// them, and has not been paid for yet.
    pub carried_t: f32,
    /// Pounds a year that it pays him, slowly.
    pub freight: f32,
    /// Pounds a year that it means to spend, as it last reckoned.
    pub spends: f32,
    /// And that it means to lay by.
    pub lays_by: f32,
    /// Pounds that it would have in the drawer ([`crate::stores`]).
    pub drawer: f32,
}

/// What is true of one of them, taken all in all: how well he lives, how much of his trade he has. With twice the people it is the same.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Means {
    /// How much of the trade its people have, 0 to 1, and which share of the women and of
    /// the men have learnt it at all.
    pub skill: f32,
    pub learnt: [f32; 2],
    pub school: f32,
    /// How well it lives, and how well its people lived as children: what each of them really
    /// buys, in bare livings of the first year, by prices linked from year to year
    /// ([`crate::living`]).
    pub life: f32,
    pub childhood: f32,
    /// How well it has lived over the last years. A year worse than that puts children off.
    pub usual: f32,
    /// Food eaten beside the least a body can live on, over some weeks. 1 is the least.
    pub body: f32,
    pub hungry_months: f32,
    /// What each of them has had of everything that heals, by place in `Kit::heals`: measures a year, slowly.
    pub healed: Vec<f32>,
    /// What each grown person smoked in a year, some years ago and a generation ago: kilograms.
    pub smoked: [f32; 2],
    /// The frost that they have slept out since the dead were last counted: a rate of dying in a year
    /// ([`crate::roofs::freezes`]) times the part of a year for which it held.
    pub froze: f32,
    /// The part of it that came from the country or over the sea and has not met what goes about in
    /// a town.
    pub fresh: f32,
    /// The part of its people who sleep in the streets of the town.
    pub inside: f32,
    /// The part of its people whose work is in the town, and the part whose work is out there ([`crate::near`]).
    pub near: [f32; 2],
    /// Children that each couple would have had by now and has not, for want of food or in a bad
    /// year. They come when it is over.
    pub put_off: f32,
    /// The part of its couples that has as many children as it wants and no more.
    pub plans: f32,
    /// Children a couple here would like to see grow up, and what each of them costs beside what a
    /// couple has. Thought over once a year.
    pub wish: f32,
    pub child_costs: f32,
    /// The share of its grown people who died since things were last handed down.
    pub died: f32,
}

/// What they go by: what they think a coin worth, how long they send a child to school, what they look for when they have no work.
/// It is thought over anew now and then, and until then whoever founds a group goes on as he did, and whoever comes to one does as they do there.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct Habits {
    /// The logarithm of what a coin more is worth to it (units of worth a pound).
    pub ln_worth: f64,
    pub poor: bool,
    /// What a pound more would save it in a year, beside what it asks for waiting, if it has not enough for all that
    /// it would keep ([`crate::stores`]).
    pub tight: f32,
    /// The age to which it means to keep its children at school, and by level of school the share of what it needs that was had lately.
    pub school_to: f32,
    pub school_got: [f32; LEVELS],
    /// Share of its homes in which each gate is open, by place in `Kit::gates`.
    pub gates: Vec<f32>,
    /// The trade it takes up when its own has no place, and for whoever has none.
    pub other: Option<TradeId>,
    /// And the one that its women take up: not always the same, for a wheel asks for no strength and
    /// nobody keeps them from it.
    pub hers: Option<TradeId>,
    /// What an hour of rest is worth to it beside what it is to whoever is at work all the year, 0 to 1.
    pub rests: f32,
    /// Pounds that an hour at the bench has brought lately.
    pub bench_hour: f32,
    /// Weeks that hands have been looking for work.
    pub idle_weeks: f32,
    /// The part of its homes from which somebody goes to another town for what is bought seldom.
    pub goes: f32,
    /// The town to which some of them mean to go for work ([`crate::season`]).
    pub away: Option<crate::season::Away>,
    /// Its childhood is known. The first people of a region are given theirs when they have
    /// lived for a year and it can be told how they really live.
    pub grew: bool,
}

/// What stands in the books in their name, as it was at the last look, once a week: promises and coin that is out. A promise belongs to one of
/// them and goes with him whole.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Holds {
    pub jobs: Vec<Held>,
    /// Hours of places that have gone with some of them, or have come with others, and which the books do not say yet ([`Parted`]).
    pub parted: Vec<Parted>,
    /// Whoever is in its own service, and lives in its house ([`crate::servants`]).
    pub servants: Roll,
    pub leases: Vec<DealId>,
    /// Streets in which it lets rooms to others.
    pub lets: Vec<StreetId>,
    /// Small shops of their own in the town ([`crate::shop`]).
    pub shops: Vec<crate::shop::Shop>,
    /// Has shares, ground or houses that bring something in.
    pub owns: bool,
    /// Coin that is out with others, and coin that was put into something since the last look ([`crate::placed`]).
    pub placed: Vec<Placed>,
    pub put_in: Vec<PutIn>,
    /// What lies with banks for them, and what banks owe it in all.
    pub at_bank: Vec<AtBank>,
    pub savings: Vec<DealId>,
    pub saved: Coin,
    /// Pounds of interest a year on what others owe it: stock of the state, above all.
    pub lends: f32,
    /// What others owe it in all, if they pay.
    pub lent: Coin,
    /// How the benches stand with those who sell it stuff, and how much coin is due to them within the month.
    pub trust: board::TrustLine,
    pub bound: f32,
    /// Coin in the purse that belongs to the benches and not to the family ([`crate::making::turns_over`]).
    pub turns: f32,
}

/// So many hours of a place at work belong to a group that has come along with its land, and stand in the books in the name of those who stayed until both have a purse where
/// they are now (`fields::places`, [`crate::along::follow_their_work`]). Whoever read the books in between counted the hours of both as his, and gave up places because he had too
/// many; and those who had come stood in the market with hours that were promised already.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub(crate) struct Parted {
    /// The place as it stood in the books when they parted. As soon as it stands there in another way the books are right again.
    pub place: Held,
    pub key: Key,
    pub whole: Amount,
    /// Below nought for those who stayed.
    pub hours: f32,
    pub since: Day,
}

impl Parted {
    /// Do the books still say it as it was?
    fn waits(&self, books: &books::Books, today: Day) -> bool {
        today - self.since < 14 && books.get_deal(self.place.deal).is_some_and(|d| d.key == self.key && d.ended.is_none() && matches!(d.terms, books::Terms::Job { hours_a_day, .. } if hours_a_day == self.whole))
    }
}

/// When they last did something that is done now and then.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub(crate) struct Days {
    pub since: Day,
    pub counted: Day,
    pub reckoned: Day,
    pub looked_round: Day,
    pub thought: Day,
    /// The last day on which its line on the board changed.
    pub touched: Day,
}

/// What is on its way to a group that has only just begun.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Coming {
    /// Coin and goods it is to be given when its purse opens. Only on the first day.
    pub first: Option<Coin>,
    pub fed_first: bool,
    /// What stands in its house on the first day, and lies beside its bench.
    pub given: Vec<(GoodId, Amount)>,
    /// The day on which its first coin arrives. It does not reckon before that.
    pub coin_comes: Option<Day>,
    /// The day on which the things come over of those who have come along with their land ([`crate::along`]). Until then nobody sits down over his week.
    pub unpacks: Option<Day>,
    /// Its week fell on such a day, and is still to be held.
    pub late: bool,
}

impl Sums {
    pub fn new(kit: &Kit) -> Sums {
        Sums {
            wants: vec![WantNow::default(); kit.wants.len()],
            slots: vec![Slot::default(); kit.slots.len()],
            able: Able::default(),
            own: Own::default(),
            roofs: Default::default(),
            benches: Vec::new(),
            rooms: 0.0,
            lasting: 0.0,
            leased: [0.0; 2],
            mouths: 0.0,
            spared: 0.0,
            helped: 0.0,
            heals: vec![0.0; kit.heals.len()],
            smokes: 0.0,
            school_need: [0.0; LEVELS],
            school_had: [0.0; LEVELS],
            places: 0.0,
            last_coin: Coin::NONE,
            week: Week::default(),
            income: [0.0; 5],
            rent: 0.0,
            taken: 0.0,
            carried_t: 0.0,
            freight: 0.0,
            spends: 0.0,
            lays_by: 0.0,
            drawer: 0.0,
        }
    }

    /// So large a part of its people goes along with the land they live on ([`crate::along`]). Gives what they take with them, and leaves the rest.
    pub fn parts(&mut self, share: f64) -> Sums {
        let mut goes = self.clone();
        goes.keeps_part(share);
        self.keeps_part(1.0 - share);
        for b in &mut goes.benches { b.leaves_what_is_begun(); }
        // The purse and what lies at the bank: whoever pays more than he has in it draws the rest.
        goes.last_coin = self.last_coin.at_least_none().share(share);
        self.last_coin -= goes.last_coin;
        // Of what they have out in rents, shares and loans as large a part goes along ([`crate::along::owned`]), so the rents and dividends of the year do too. When only what is
        // earned went, whoever lived from property in a new town took himself for a beggar and sent his servants away within the week.
        goes.income = self.income.map(|x| x * share.clamp(0.0, 1.0) as f32);
        for (x, y) in self.income.iter_mut().zip(goes.income) { *x -= y; }
        (goes.rent, goes.taken) = (self.rent * share as f32, self.taken * share as f32);
        (self.rent, self.taken) = (self.rent - goes.rent, self.taken - goes.taken);
        // What it earned since the last week was added up was paid to those who stay, and so is the carrier paid by them. Nobody goes along who studies.
        (goes.week, goes.carried_t, goes.places) = (Week::default(), 0.0, 0.0);
        goes
    }

    /// So large a part of everything that goes by the head. The coin does not, and has a rule of its own ([`Sums::parts`]).
    fn keeps_part(&mut self, share: f64) {
        let by = share.clamp(0.0, 1.0) as f32;
        let Sums {
            wants, slots, able, own, roofs, benches, rooms, lasting, leased, mouths, spared, helped, heals, smokes, school_need, school_had, freight, spends, lays_by, drawer,
            last_coin: _, week: _, income: _, rent: _, taken: _, carried_t: _, places: _,
        } = self;
        for x in wants { x.keeps_part(by); }
        for x in slots { x.keeps_part(by); }
        able.keeps_part(by);
        own.keeps_part(by);
        roofs.keeps_part(by);
        for x in benches { x.keeps_part(share); }
        for x in [rooms, lasting, mouths, spared, helped, smokes, freight, spends, lays_by, drawer] { *x *= by; }
        for x in leased.iter_mut().chain(school_need).chain(school_had).chain(heals) { *x *= by; }
    }

    /// Two are one from now on, and all that they have, use and do is one heap.
    pub fn joins(&mut self, theirs: Sums) {
        let Sums {
            wants, slots, able, own, roofs, benches, rooms, lasting, leased, mouths, spared, helped, heals, smokes, school_need, school_had, freight, spends, lays_by, drawer,
            last_coin, week, income, rent, taken, carried_t, places,
        } = self;
        let t = theirs;
        for (x, y) in wants.iter_mut().zip(&t.wants) { x.joins(y); }
        for (x, y) in slots.iter_mut().zip(&t.slots) { x.joins(y); }
        able.joins(&t.able);
        own.joins(&t.own);
        roofs.joins(&t.roofs);
        benches.extend(t.benches);
        for (x, y) in [
            (rooms, t.rooms), (lasting, t.lasting), (mouths, t.mouths), (spared, t.spared), (helped, t.helped), (smokes, t.smokes), (freight, t.freight), (spends, t.spends), (lays_by, t.lays_by), (drawer, t.drawer),
            (rent, t.rent), (taken, t.taken), (carried_t, t.carried_t), (places, t.places),
        ] { *x += y; }
        for (x, y) in leased.iter_mut().zip(t.leased).chain(school_need.iter_mut().zip(t.school_need)).chain(school_had.iter_mut().zip(t.school_had)).chain(income.iter_mut().zip(t.income)) { *x += y; }
        if heals.len() < t.heals.len() { heals.resize(t.heals.len(), 0.0); }
        for (x, y) in heals.iter_mut().zip(&t.heals) { *x += y; }
        *last_coin += t.last_coin;
        week.joins(&t.week);
    }

    /// Everything in it that can be counted, under its name: for whoever holds two groups against the one that they were.
    pub fn counts(&self) -> Vec<(&'static str, f64)> {
        let Sums {
            wants, slots, able, own, roofs, benches, rooms, lasting, leased, mouths, spared, helped, heals, smokes, school_need, school_had, freight, spends, lays_by, drawer,
            last_coin, week, income, rent, taken, carried_t, places,
        } = self;
        let all = |of: &[f32]| of.iter().map(|x| *x as f64).sum::<f64>();
        let want = |of: fn(&WantNow) -> f32| wants.iter().map(|w| of(w) as f64).sum::<f64>();
        let bench: [f64; 18] = benches.iter().fold([0.0; 18], |s, b| { let b = b.counts_up(); std::array::from_fn(|n| s[n] + b[n]) });
        let mut out = vec![
            ("wants: heads", want(|w| w.heads)), ("wants: plan", want(|w| w.plan)), ("wants: base", want(|w| w.base)), ("wants: least", want(|w| w.least)), ("wants: had", want(|w| w.had)),
            ("wants: fresh", want(|w| w.fresh)), ("wants: coin", want(|w| w.coin)), ("wants: aside", want(|w| w.aside)), ("wants: free", want(|w| w.free)),
            ("slots", slots.iter().map(|s| (s.need + s.got) as f64).sum()),
            ("hours", all(&[able.own, able.other, able.kitchen, able.house])), ("hands", able.hands as f64),
            ("hours on their own ground", own.work.iter().map(|w| w.1 as f64).sum()), ("corn to spare", all(&[own.over, own.beyond])),
            ("own houses", all(&roofs.farm) + all(&roofs.street)), ("the house they raise", all(&[roofs.wants, roofs.raises, roofs.put_in, roofs.mends, roofs.of_masons])),
            ("without a room", all(&[roofs.lodged, roofs.out])), ("paid off on houses", roofs.pays_off as f64),
            ("rooms", *rooms as f64), ("rooms that last", *lasting as f64), ("rooms rented", all(leased)), ("mouths", *mouths as f64), ("hours spared", *spared as f64), ("help bought", *helped as f64),
            ("what heals", all(heals)), ("tobacco", *smokes as f64), ("school needed", all(school_need)), ("school had", all(school_had)), ("months at a university", *places as f64),
            ("paid to the carrier", *freight as f64), ("tonnes carried", *carried_t as f64), ("means to spend", *spends as f64), ("means to lay by", *lays_by as f64), ("drawer", *drawer as f64),
            ("coin", last_coin.to_f64()), ("the week's coin", (week.came.iter().copied().sum::<Coin>() + week.stuff + week.rent + week.gave).to_f64()), ("income", all(income)), ("rent", *rent as f64), ("taken", *taken as f64),
        ];
        const BENCH: [&str; 18] = ["bench: seats", "bench: hours", "bench: the week", "wished hours", "meant hours", "means", "hopes", "first lot", "brought", "sat", "worked", "stuff used", "takings", "finished goods", "held ready", "sold", "pace", "lies for work"];
        out.extend(BENCH.into_iter().zip(bench));
        out
    }

    /// So large a part of what it is used to live on goes with those who leave, of these kinds
    /// of income. They go on reckoning with it until they have seen what they get where they
    /// are now.
    pub fn part_income(&mut self, of: &[usize], share: f64) -> [f32; 5] {
        let mut out = [0.0; 5];
        for &kind in of {
            out[kind] = self.income[kind] * share.clamp(0.0, 1.0) as f32;
            self.income[kind] -= out[kind];
        }
        out
    }
}

impl Means {
    pub fn new(kit: &Kit) -> Means {
        Means {
            skill: 1.0,
            learnt: [1.0; 2],
            school: 0.0,
            life: 1.5,
            childhood: 1.5,
            usual: 1.5,
            body: 1.4,
            hungry_months: 0.0,
            healed: vec![0.0; kit.heals.len()],
            smoked: [0.0; 2],
            froze: 0.0,
            fresh: 0.0,
            inside: 0.0,
            near: [0.0; 2],
            put_off: 0.0,
            plans: 0.0,
            wish: 0.0,
            child_costs: 0.0,
            died: 0.0,
        }
    }

    /// Others live with them from now on, so many of all heads, and so many of all women who live with a man. They eat from one table, and so they are hungry
    /// together or not at all: where all of them have eaten `enough`, taken together, the hunger that some of them brought is over.
    pub fn joins(&mut self, theirs: &Means, by_heads: f32, by_wives: f32, enough: f32) {
        let Means { skill, learnt, school, life, childhood, usual, body, hungry_months, healed, smoked, froze, fresh, inside, near, put_off, plans, wish, child_costs, died } = self;
        let t = theirs;
        for (x, y) in [
            (skill, t.skill), (school, t.school), (life, t.life), (childhood, t.childhood), (usual, t.usual), (body, t.body), (hungry_months, t.hungry_months), (froze, t.froze), (fresh, t.fresh),
            (inside, t.inside), (died, t.died),
        ] { blend(x, y, by_heads); }
        // Whoever has not thought yet of how many children he would like has nothing to say to it.
        if t.wish > 0.0 {
            let part = if *wish > 0.0 { by_heads } else { 1.0 };
            for (x, y) in [(wish, t.wish), (child_costs, t.child_costs)] { blend(x, y, part); }
        }
        for (x, y) in learnt.iter_mut().zip(t.learnt).chain(smoked.iter_mut().zip(t.smoked)).chain(near.iter_mut().zip(t.near)) { blend(x, y, by_heads); }
        for (x, y) in [(put_off, t.put_off), (plans, t.plans)] { blend(x, y, by_wives); }
        if *body >= enough { *hungry_months = 0.0; }
        if healed.len() < t.healed.len() { healed.resize(t.healed.len(), 0.0); }
        for (n, x) in healed.iter_mut().enumerate() { blend(x, t.healed.get(n).copied().unwrap_or(0.0), by_heads); }
    }
}

/// Mixes what newcomers bring into a mean, by how many they are.
fn blend(mean: &mut f32, new: f32, part: f32) { *mean += (new - *mean) * part; }

impl Habits {
    pub fn new(kit: &Kit) -> Habits {
        Habits {
            ln_worth: 0.0,
            poor: false,
            tight: 0.0,
            school_to: 0.0,
            school_got: [0.0; LEVELS],
            gates: vec![0.0; kit.gates.len()],
            other: kit.common,
            hers: None,
            rests: 0.5,
            bench_hour: 0.0,
            idle_weeks: 0.0,
            goes: 0.0,
            away: None,
            grew: true,
        }
    }

    /// Somebody leaves the house he lived in, for another town or another trade, and is the first there of his kind. He goes by what he went by.
    /// But how much work there is, what an hour at a bench brings and where one goes to market from there he does not know yet, nor whether he is
    /// poor.
    pub fn begins_as(&mut self, theirs: Habits) {
        let Habits { ln_worth, tight, school_to, school_got, gates, other, hers, grew, poor: _, rests: _, bench_hour: _, idle_weeks: _, goes: _, away: _ } = theirs;
        (self.ln_worth, self.tight, self.school_to, self.school_got) = (ln_worth, tight, school_to, school_got);
        (self.gates, self.other, self.hers, self.grew) = (gates, other, hers, grew);
    }
}

impl Holds {
    /// So large a part of its people goes along with the land they live on, and as many of the hours that are promised. Their places at work follow them in
    /// the books within days (`fields::places`, [`crate::along::follow_their_work`]). Until each reads there what is his, these hours are nobody's to offer again.
    pub fn parts(&mut self, share: f64, books: &books::Books, today: Day) -> Vec<Parted> {
        let by = share.clamp(0.0, 1.0) as f32;
        let mut goes = Vec::with_capacity(self.jobs.len());
        for j in &mut self.jobs {
            let hours = j.hours * by;
            j.hours -= hours;
            let Some(d) = books.get_deal(j.deal) else { continue };
            let whole = if let books::Terms::Job { hours_a_day, .. } = d.terms { hours_a_day } else { Amount::NONE };
            let gone = Parted { place: *j, key: d.key, whole, hours, since: today };
            goes.push(gone);
            self.parted.push(Parted { hours: -hours, ..gone });
        }
        goes
    }
    /// They have come, with so many hours that are promised.
    pub fn takes_places(&mut self, theirs: Vec<Parted>) {
        for t in &theirs { self.has_more(t.place, t.hours); }
        self.parted.extend(theirs);
    }
    /// Of a place of which some hours are here already so many more, or fewer.
    fn has_more(&mut self, place: Held, hours: f32) {
        match self.jobs.iter_mut().find(|j| j.deal == place.deal) { Some(j) => j.hours = (j.hours + hours).max(0.0), None => if hours > 0.0 { self.jobs.push(Held { hours, ..place }) } }
    }
    /// What the books do not say yet of those who have gone or come these last days, when the places have been read there anew.
    pub fn puts_right(&mut self, books: &books::Books, today: Day) {
        self.parted.retain(|p| p.waits(books, today));
        for p in self.parted.clone() { self.has_more(p.place, p.hours); }
        self.jobs.retain(|j| j.hours > 0.0);
    }

    /// Two are one from now on, and so is what was promised to them. (The promises themselves pass in the books on the same day.)
    pub fn joins(&mut self, theirs: Holds, day: Day) {
        let Holds {
            jobs, parted, servants, leases, lets, shops, owns, placed, put_in, at_bank, savings, saved, lends, lent, bound, turns,
            // How long they have been in trade, and whether they are good for what they owe, is said of those who are there, and in their next week of both.
            trust: _,
        } = theirs;
        self.jobs.extend(jobs);
        self.parted.extend(parted);
        self.servants.joins(&servants);
        self.leases.extend(leases);
        for street in lets { if !self.lets.contains(&street) { self.lets.push(street); } }
        crate::shop::joins(&mut self.shops, &shops);
        self.owns |= owns;
        // A share stands in the books in another name from tomorrow. So that they still know what they gave for it, it counts as newly put in.
        self.put_in.extend(placed.iter().filter(|p| p.on == judging::On::Share).map(|p| PutIn { with: p.with, coin: p.coin, day }));
        self.put_in.extend(put_in);
        self.at_bank.extend(at_bank);
        self.savings.extend(savings);
        (self.saved, self.lent, self.lends) = (self.saved + saved, self.lent + lent, self.lends + lends);
        (self.bound, self.turns) = (self.bound + bound, self.turns + turns);
    }
}

impl Coming {
    /// Is this the day on which a group sits down over its week? On its own weekday (`own_day`), if everything is there; and if not, on the first day after. Whoever begins
    /// waits until he has unpacked. Whoever was there before the others came waits for a day and no longer: where many
    /// fields change their market, one today and another tomorrow, somebody comes nearly every evening. Of all weeks of the households of the cool country 12 to 19 in 100 fell
    /// out so in 1752 and 1753, and in a week that falls out nobody eats what lies in his larder.
    pub fn holds_week(&mut self, day: Day, own_day: bool) -> bool {
        if !own_day && !self.late { return false; }
        let waits = self.unpacks.is_some_and(|d| day <= d && (d == crate::along::SOME_DAY || !self.late));
        self.late = waits;
        !waits
    }
}

impl Days {
    pub fn new(since: Day) -> Days { Days { since, counted: since, reckoned: since, looked_round: since, thought: since, touched: since } }
}
