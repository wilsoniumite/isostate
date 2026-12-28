//! A group: the households of one town that live in the same way and were born at about
//! the same time, with one purse between them. People are counted inside it by sex and by
//! the year they were born in, so nobody has to be made a year older on any day.

use crate::cures::Healed;
use crate::kit::{Kit, LEVELS};
use crate::making::Bench;
use crate::own::Own;
use crate::placed::{AtBank, Placed, PutIn};
use base::*;
use board::{BORN_WITHIN, LivesOn};
use judging::{Lived, Temper};
use serde::{Deserialize, Serialize};

pub(crate) const WOMEN: usize = 0;
pub(crate) const MEN: usize = 1;

/// What tells one group from another. No town has two of one kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub(crate) struct Kind {
    pub town: TownId,
    pub lives: LivesOn,
    pub trade: Option<TradeId>,
    /// The first of the ten years in which its people were born.
    pub born: i16,
}

impl Kind {
    /// A name for good for a group of this kind that begins on a day. Not made with its id:
    /// ids are given out over the whole region, so one group more in one town would change the
    /// luck of all that come after it everywhere.
    pub fn key(&self, town: Key, trade: Option<Key>, day: Day) -> Key {
        town.and(self.lives as u64).and(trade.map_or(0, |t| t.0)).and(self.born as u64).and(day.0 as i64 as u64)
    }
}

/// The first of those years that a group is born within ([`BORN_WITHIN`]) into which a year of birth falls.
pub(crate) fn decade(year: i16) -> i16 {
    year.div_euclid(BORN_WITHIN) * BORN_WITHIN
}

/// Grown people born in one year: women, men. Of the women, how many live with a man, and how many
/// have outlived theirs and are alone. The rest never had one. Whether a couple has been to church
/// is not asked: what counts is that two live on two people's work and have children.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct Cell {
    pub born: i16,
    pub n: [u32; 2],
    pub wed: u32,
    pub widows: u32,
}

impl Cell {
    /// So many of its women go, or die: as large a part of the wives and of the widows among them.
    /// Says how many of each.
    pub fn less_women(&mut self, gone: u32, luck: Chance) -> [u32; 2] {
        let all = self.n[WOMEN].max(1);
        let gone = gone.min(self.n[WOMEN]);
        let of = |n: u32, luck: Chance| whole(gone as f64 * n as f64 / all as f64, luck).min(n).min(gone);
        let wed = of(self.wed, luck.why("whose wives")).max(gone.saturating_sub(self.n[WOMEN] - self.wed));
        let widows = of(self.widows, luck.why("which widows")).min(gone - wed).max((gone - wed).saturating_sub(self.n[WOMEN] - self.wed - self.widows));
        self.n[WOMEN] -= gone;
        self.wed -= wed;
        self.widows -= widows;
        [wed, widows]
    }
}

/// Children born in one year who still live with their parents, and what they have learnt.
/// Those of one year who take up different trades stand in several lines.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct Kid {
    pub born: i16,
    pub n: [u32; 2],
    /// Years of school behind them.
    pub school: f32,
    pub trade: Option<TradeId>,
    /// Years beside somebody who knows the trade.
    pub learnt: f32,
}

/// One want of a whole group. Units are those of `wants.toml`, by the year.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct WantNow {
    /// How many grown people would want as much, with the cold of the place counted.
    pub heads: f32,
    pub plan: f32,
    /// As much of that as is the least of it, and is bought in its cheapest form.
    pub base: f32,
    /// The least of it for all of them, whether they can pay for it or not.
    pub least: f32,
    /// What it really had, a slow mean over some weeks.
    pub had: f32,
    /// Units that were bought and enjoyed on the spot since the last week was added up.
    pub fresh: f32,
    /// The share of what the town offers for it that this group cannot use yet, for want of
    /// a stove or a wire: among all sources, and among the cheapest.
    pub miss: f32,
    pub miss_least: f32,
    /// How many times dearer a unit is from the sources that are open to it than from all of
    /// them. 1 where none is closed.
    pub dear: f32,
    /// Pounds a year set aside for it by a group that cannot buy the least of everything.
    pub coin: f32,
    /// How much more than for others is enough for them: heavy work makes hungry.
    pub hard: f32,
    /// Units of it that come along with what is bought for other wants: what bacon fills.
    pub aside: f32,
    /// Units that come for nothing: a walk in the park, a hot dinner out of what is in the house.
    pub free: f32,
    /// What a week's use of it is worth in the middle of a shortage, beside what it usually costs ([`crate::stores`]).
    pub hurt: f32,
    /// How often it reckons to run short of it, for how long and at what price, as of its last week: asked at every stall.
    pub lacks: Option<[f32; 3]>,
}

impl WantNow {
    /// Of what comes for nothing, as much as takes the place of something bought. People want a
    /// change: whoever goes to church still goes to the fair, and buys half of what he would have.
    pub fn instead(&self, kit: &Kit, plan: f64) -> f64 { (self.free as f64).min(plan * kit.most_free) }
    /// The logarithm of how many times dearer a unit is to them than to a home that has everything. Nought where nothing is closed to them.
    pub fn ln_dear(&self) -> f64 { if self.miss > 0.0 { maths::ln((self.dear as f64).max(1e-6)) } else { 0.0 } }
    /// The share of the plan that has to be bought for the want itself. Whoever cannot pay for the least
    /// plans for less than he needs, and what comes along goes to the rest of that first: a sip of
    /// milk is no reason to leave the bread.
    pub fn to_buy(&self, kit: &Kit) -> f64 {
        let plan = self.plan.max(self.least) as f64;
        if plan > 0.0 { ((plan - self.aside as f64 - self.instead(kit, plan)) / plan).clamp(0.0, 1.0) } else { 1.0 }
    }
}

impl Default for WantNow {
    fn default() -> WantNow {
        WantNow { heads: 0.0, plan: 0.0, base: 0.0, least: 0.0, had: 0.0, fresh: 0.0, miss: 0.0, miss_least: 0.0, dear: 1.0, coin: 0.0, hard: 1.0, aside: 0.0, free: 0.0, hurt: 1.0, lacks: None }
    }
}

/// Something that things in the home use up.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct Slot {
    /// Measures a year that would keep everything running.
    pub need: f32,
    /// The share of that which was had lately, 0 to 1.
    pub fed: f32,
    /// Bought and used on the spot since the last week was added up.
    pub got: f32,
    /// Pounds that a measure of it is worth for what the things that run on it give. Without end
    /// where nothing shows what that is.
    pub bears: f32,
}

/// Hours hired out under one promise.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Held {
    pub deal: DealId,
    pub trade: TradeId,
    /// Hours a day, every working day.
    pub hours: f32,
    pub wage: f32,
}

/// Coin that came in and went out since the last week was added up, as far as it is income
/// or a loss of it. What was left to them, lent, put by or put into a mill is neither, and
/// what was bought shows in what they have.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct Week {
    /// By where it came from, in the order of the board's `income`.
    pub came: [Coin; 5],
    /// What was paid for stuff that is worked up at their benches. It comes off what the finished things have
    /// brought: whoever strains oil for lamps takes ten pounds for it and has one.
    pub stuff: Coin,
    pub rent: Coin,
    /// Taxes, and help for kin.
    pub gave: Coin,
}

impl Week {
    pub fn add(&mut self, other: &Week) {
        for (mine, theirs) in self.came.iter_mut().zip(other.came) {
            *mine += theirs;
        }
        self.stuff += other.stuff;
        self.rent += other.rent;
        self.gave += other.gave;
    }
}

pub(crate) const WAGES: usize = 0;
pub(crate) const SALES: usize = 1;
pub(crate) const RENTS: usize = 2;
pub(crate) const SHARES: usize = 3;
pub(crate) const RELIEF: usize = 4;

/// Hours a day that a group has, counted when its people are.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct Able {
    /// In its own trade, as hours of somebody who knows it well.
    pub own: f32,
    /// In work that anybody can do.
    pub other: f32,
    /// Kept for work at home beside the house itself: hours between children and meals.
    pub kitchen: f32,
    /// What the house takes.
    pub house: f32,
    /// Grown people and working children, as whole days.
    pub hands: f32,
    /// How clean and well cooked for the house is, 0 to 1; and the part of a year that a woman has for
    /// hire beside a man's ([`crate::hours`]).
    pub kept: f32,
    pub hers: f32,
    /// Of the hours in work that anybody can do (`other`), the part that is women's.
    pub her_part: f32,
    /// The same of those in the trade of the household.
    pub her_part_own: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct Group {
    pub id: GroupId,
    pub key: Key,
    pub kind: Kind,
    /// Drawn once: which day of the week is theirs, and in which weeks they shop.
    pub phase: u32,
    /// What its people are like, drawn once.
    pub temper: Temper,
    /// What they have lost of coin that was out with others, and what is out now ([`crate::placed`]).
    pub lived: Lived,
    /// Of a pound that is out for a year, what it believes to be lost before it has lost any itself, by [`judging::On`]; None until it
    /// first asks ([`crate::placed`]).
    pub believes: Option<[f32; judging::ON.len()]>,
    pub placed: Vec<Placed>,
    /// What lies with banks for them, as it was at the last look.
    pub at_bank: Vec<AtBank>,
    pub put_in: Vec<PutIn>,
    /// What a pound more would save it in a year, beside what it asks for waiting, if it has not enough for all that
    /// it would keep; and pounds that it would have in the drawer ([`crate::stores`]).
    pub tight: f32,
    pub drawer: f32,

    pub grown: Vec<Cell>,
    pub kids: Vec<Kid>,
    /// How many children have left home so far, by the work they took up; None for those who live on
    /// something else. Only for its card: it is what became of them.
    pub sent: Vec<(Option<TradeId>, u32)>,

    /// How much of the trade its people have, 0 to 1, and which share of the women and of
    /// the men have learnt it at all.
    pub skill: f32,
    pub learnt: [f32; 2],
    pub school: f32,
    /// The age to which it means to keep its children at school.
    pub school_to: f32,
    /// By level of school: months of it to be bought in a year, and the share that was had lately.
    pub school_need: [f32; LEVELS],
    pub school_got: [f32; LEVELS],
    /// Months bought since its people were last counted.
    pub school_had: [f32; LEVELS],
    /// Of students: months at a university that are paid for and not yet shared out among them
    /// ([`crate::studies`]).
    pub places: f32,

    pub purse: Option<PurseId>,
    pub store: Option<StoreId>,
    /// What banks owe it.
    pub savings: Vec<DealId>,
    pub saved: Coin,
    /// Pounds of interest a year on what others owe it: stock of the state, above all.
    pub lends: f32,
    /// What others owe it in all, if they pay.
    pub lent: Coin,
    /// Coin and goods it is to be given when its purse opens. Only on the first day.
    pub first: Option<Coin>,
    pub fed_first: bool,
    /// What stands in its house on the first day, and lies beside its bench.
    pub given: Vec<(GoodId, Amount)>,
    /// The day on which its first coin arrives. It does not reckon before that.
    pub coin_comes: Option<Day>,
    /// The day on which its things come over from the group that its people were part of, when their
    /// land has gone to another market ([`crate::along`]). Until then it goes on as before.
    pub unpacks: Option<Day>,
    pub last_coin: Coin,
    /// Tonnes that the carrier brought out to its people in the villages or took to town for
    /// them, and has not been paid for yet.
    pub carried_t: f32,
    /// Pounds a year that it pays him, slowly.
    pub freight: f32,
    pub week: Week,
    /// Pounds a year for the whole group, slowly, by where they came from.
    pub income: [f32; 5],
    pub rent: f32,
    /// Pounds a year that go without anything bought: taxes, help for kin.
    pub taken: f32,

    /// The logarithm of what a coin more is worth to it (units of worth a pound).
    pub ln_worth: f64,
    pub poor: bool,
    /// What an hour of rest is worth to it beside what it is to whoever is at work all the year, 0 to 1.
    pub rests: f32,
    /// Pounds a year that it means to spend, as it last reckoned.
    pub spends: f32,
    /// Grown people it takes to eat as much as it does.
    pub mouths: f32,
    pub wants: Vec<WantNow>,
    pub slots: Vec<Slot>,
    /// What it has had of everything that heals, by place in `Kit::heals`.
    pub healed: Vec<Healed>,
    /// And of everything that is used up, year by year. Only for its card.
    pub table: crate::table::Table,
    /// Share of its homes in which each gate is open, by place in `Kit::gates`.
    pub gates: Vec<f32>,

    pub able: Able,
    pub jobs: Vec<Held>,
    /// Whoever is in its own service, and lives in its house ([`crate::servants`]).
    pub servants: Vec<Held>,
    pub leases: Vec<DealId>,
    /// The part of its homes from which somebody goes to another town for what is bought seldom.
    pub goes: f32,
    /// All rooms it lives in, and those of them that it will still have in a month.
    pub rooms: f32,
    pub lasting: f32,
    /// Of the lasting ones those that it rents, in the streets of the town and in the lanes of its villages; and the part of its people whose work is
    /// in the town, and the part whose work is out there ([`crate::near`]).
    pub leased: [f32; 2],
    pub near: [f32; 2],
    /// The part of its people who sleep in the streets of the town.
    pub inside: f32,
    /// Houses of its own among them, and those of its people who have no roof ([`crate::roofs`]).
    pub roofs: crate::roofs::Roofs,
    /// Streets in which it lets rooms to others.
    pub lets: Vec<StreetId>,
    /// The trade it takes up when its own has no place, and for whoever has none.
    pub other: Option<TradeId>,
    /// And the one that its women take up: not always the same, for a wheel asks for no strength and
    /// nobody keeps them from it.
    pub hers: Option<TradeId>,
    /// Weeks that hands have been looking for work.
    pub idle_weeks: f32,
    /// The town to which some of them mean to go for work ([`crate::season`]).
    pub away: Option<crate::season::Away>,
    pub benches: Vec<Bench>,
    /// Small shops of their own in the town ([`crate::shop`]).
    pub shops: Vec<crate::shop::Shop>,
    /// How the benches stand with those who sell it stuff, and how much coin is due to them within the month.
    pub trust: board::TrustLine,
    pub bound: f32,
    /// Coin in the purse that belongs to the benches and not to the family ([`crate::making::turns_over`]).
    pub turns: f32,
    /// Pounds that an hour at the bench has brought lately.
    pub bench_hour: f32,
    /// What it does on ground of its own, and has from there.
    pub own: Own,
    /// Hours of housework a day that things and services give back.
    pub spared: f32,

    /// Food eaten beside the least a body can live on, over some weeks. 1 is the least.
    pub body: f32,
    pub hungry_months: f32,
    /// Units of help in the house bought on the spot since the last week was added up.
    pub helped: f32,
    /// How well it lives, and how well its people lived as children: what each of them really
    /// buys, in bare livings of the first year, by prices linked from year to year
    /// ([`crate::living`]).
    pub life: f32,
    pub childhood: f32,
    /// Its childhood is known. The first people of a region are given theirs when they have
    /// lived for a year and it can be told how they really live.
    pub grew: bool,
    pub since: Day,

    /// Has shares, ground or houses that bring something in.
    pub owns: bool,
    /// The share of its grown people who died since things were last handed down.
    pub died: f32,
    /// How well it has lived over the last years. A year worse than that puts children off.
    pub usual: f32,
    /// Children that each couple would have had by now and has not, for want of food or in a bad
    /// year. They come when it is over.
    pub put_off: f32,
    /// The part of its couples that has as many children as it wants and no more.
    pub plans: f32,
    /// Children a couple here would like to see grow up, and what each of them costs beside what a
    /// couple has. Thought over once a year.
    pub wish: f32,
    pub child_costs: f32,
    /// The part of it that came from the country or over the sea and has not met what goes about in
    /// a town.
    pub fresh: f32,
    /// Kilograms of tobacco smoked since its people were last counted; and what each grown person
    /// smoked in a year, some years ago and a generation ago.
    pub smokes: f32,
    pub smoked: [f32; 2],
    /// People came or went, so its hours and wants have to be counted again.
    pub recount: bool,
    pub counted: Day,
    pub reckoned: Day,
    pub looked_round: Day,
    pub thought: Day,
    /// The last day on which its line on the board changed.
    pub touched: Day,
}

impl Group {
    /// Nobody in it yet. `since` is the day it is made on. What it is like is drawn round what is given in
    /// this game.
    pub fn new(id: GroupId, kind: Kind, key: Key, chance: Chance, since: Day, givens: &Givens, kit: &Kit) -> Group {
        let who = chance.who(key);
        Group {
            id,
            key,
            kind,
            phase: who.why("days of its own").draw() as u32,
            temper: Temper::draw(givens, who, givens.get(&cost::WAITING)),
            lived: Lived::default(),
            believes: None,
            placed: Vec::new(),
            at_bank: Vec::new(),
            put_in: Vec::new(),
            tight: 0.0,
            drawer: 0.0,
            grown: Vec::new(),
            kids: Vec::new(),
            sent: Vec::new(),
            skill: 1.0,
            learnt: [1.0; 2],
            school: 0.0,
            school_to: 0.0,
            school_need: [0.0; LEVELS],
            school_got: [0.0; LEVELS],
            school_had: [0.0; LEVELS],
            places: 0.0,
            purse: None,
            store: None,
            savings: Vec::new(),
            saved: Coin::NONE,
            lends: 0.0,
            lent: Coin::NONE,
            first: None,
            fed_first: false,
            given: Vec::new(),
            coin_comes: None,
            unpacks: None,
            last_coin: Coin::NONE,
            carried_t: 0.0,
            freight: 0.0,
            week: Week::default(),
            income: [0.0; 5],
            rent: 0.0,
            taken: 0.0,
            ln_worth: 0.0,
            poor: false,
            spends: 0.0,
            rests: 0.5,
            mouths: 0.0,
            wants: vec![WantNow::default(); kit.wants.len()],
            slots: vec![Slot::default(); kit.slots.len()],
            healed: vec![Healed::default(); kit.heals.len()],
            table: crate::table::Table::new(since),
            gates: vec![0.0; kit.gates.len()],
            able: Able::default(),
            jobs: Vec::new(),
            servants: Vec::new(),
            leases: Vec::new(),
            goes: 0.0,
            rooms: 0.0,
            lasting: 0.0,
            leased: [0.0; 2],
            near: [0.0; 2],
            inside: 0.0,
            roofs: Default::default(),
            lets: Vec::new(),
            other: kit.common,
            hers: None,
            idle_weeks: 0.0,
            away: None,
            benches: Vec::new(),
            shops: Vec::new(),
            trust: Default::default(),
            bound: 0.0,
            turns: 0.0,
            bench_hour: 0.0,
            own: Own::default(),
            spared: 0.0,
            body: 1.4,
            hungry_months: 0.0,
            helped: 0.0,
            life: 1.5,
            childhood: 1.5,
            grew: true,
            since,
            owns: false,
            died: 0.0,
            usual: 1.5,
            put_off: 0.0,
            plans: 0.0,
            wish: 0.0,
            child_costs: 0.0,
            fresh: 0.0,
            smokes: 0.0,
            smoked: [0.0; 2],
            recount: true,
            counted: since,
            reckoned: since,
            looked_round: since,
            thought: since,
            touched: since,
        }
    }

    pub fn party(&self) -> Party {
        Party::Group(self.id)
    }
    pub fn women(&self) -> u32 {
        self.grown.iter().map(|c| c.n[WOMEN]).sum()
    }
    pub fn men(&self) -> u32 {
        self.grown.iter().map(|c| c.n[MEN]).sum()
    }
    /// So many children of its homes have taken up a trade and gone.
    pub fn sent_out(&mut self, trade: Option<TradeId>, n: u32) {
        match self.sent.iter_mut().find(|s| s.0 == trade) { Some(s) => s.1 += n, None => self.sent.push((trade, n)) }
    }

    pub fn grown_ups(&self) -> u32 {
        self.grown.iter().map(|c| c.n[0] + c.n[1]).sum()
    }
    pub fn children(&self) -> u32 {
        self.kids.iter().map(|c| c.n[0] + c.n[1]).sum()
    }
    pub fn heads(&self) -> u32 {
        self.grown_ups() + self.children()
    }
    /// Women who live with a man.
    pub fn wed(&self) -> u32 {
        self.grown.iter().map(|c| c.wed).sum()
    }
    /// Women who have outlived their man and live without another.
    pub fn widows(&self) -> u32 {
        self.grown.iter().map(|c| c.widows).sum()
    }
    /// Couples and those who live by themselves, whose purses are their own: one home for each couple, and fewer for
    /// those who live alone, of whom many lodge with somebody or serve in a house. It is asked for whatever two people
    /// have, spend, save or send a child away with. What a house has once, a fire, a stove, a pipe, a floor to
    /// sweep, somebody who goes to market, goes by [`Group::hearths`].
    pub fn homes(&self) -> f64 {
        let (grown, wed) = (self.grown_ups() as f64, self.wed() as f64);
        wed.min(grown) + (grown - 2.0 * wed).max(0.0) / ALONE_TO_A_HOME
    }
    /// Households that live and eat under one roof: a couple with its children, its old and whoever has not
    /// married yet. Those who are all unmarried share a house by the six.
    pub fn hearths(&self) -> f64 { (self.wed() as f64).max(self.heads() as f64 / ROUND_ONE_HEARTH) }
    /// How much more there is to clean, heat and carry in its houses than in a usual one.
    pub fn large_house(&self, usual_rooms: f64) -> f64 {
        (self.rooms as f64 / (self.hearths() * usual_rooms).max(1e-6)).max(1.0)
    }
    /// Everything that came in, pounds a year.
    pub fn yearly(&self) -> f64 {
        self.income.iter().map(|x| *x as f64).sum()
    }
    /// What is left of it to live on.
    pub fn net(&self) -> f64 {
        (self.yearly() - self.taken as f64).max(0.0)
    }
    /// What it has without working: rents, shares, a pension.
    pub fn unearned(&self) -> f64 {
        (self.income[RENTS] + self.income[SHARES] + self.income[RELIEF]) as f64
    }
    /// Hours a week that went into its benches lately.
    pub fn at_benches(&self) -> f64 { self.benches.iter().map(|b| b.hours).sum() }
    /// How much of a good in the store belongs to the benches and not to the kitchen.
    pub fn benched(&self, good: GoodId, there: f64) -> f64 { self.benches.iter().filter(|b| b.goods.has(good)).map(|b| b.holds(good, there)).sum::<f64>().min(there) }
    /// The same for whoever goes through a whole larder, and has asked once which goods any bench has to do with ([`Group::worked`]).
    pub fn benched_of(&self, worked: &Worked, good: GoodId, there: f64) -> f64 { if worked.has(good) { self.benched(good, there) } else { 0.0 } }
    /// Which goods its benches make or work up.
    pub fn worked(&self) -> Worked { self.benches.iter().fold(Worked::NONE, |all, b| all.or(&b.goods)) }
    /// Those with which more than one of its benches has to do: all stuff that two of them take is among them.
    pub fn shared(&self) -> Worked {
        let (mut once, mut twice) = (Worked::NONE, Worked::NONE);
        for b in &self.benches { (once, twice) = (once.or(&b.goods), twice.or(&once.and(&b.goods))); }
        twice
    }
    /// Hours a day under promises, in its own trade and in others.
    pub fn at_work(&self) -> [f32; 2] {
        let mut sums = [0.0; 2];
        for j in &self.jobs {
            sums[(Some(j.trade) != self.kind.trade) as usize] += j.hours;
        }
        sums
    }
    /// Hours a day still to be hired out, in its own trade and in others, when those in its own shops are given.
    pub fn free(&self) -> [f32; 2] {
        let ([own, other], shop) = (self.at_work(), self.in_shops());
        let (own, other) = (own + shop[0], other + shop[1]);
        // Whoever took other work than they were taught cannot do both.
        let over = (other - self.able.other).max(0.0);
        [(self.able.own - own - over).max(0.0), (self.able.other - other).max(0.0)]
    }
    /// Of the hours still to be hired out in work that anybody can do, those that the women have for the
    /// trade they take up. The rest are the men's and the children's.
    pub fn free_hers(&self) -> f32 {
        let free = self.free()[1];
        if self.hers.is_none() || self.hers == self.other { return free * self.able.her_part; }
        let taken: f32 = self.jobs.iter().filter(|j| Some(j.trade) == self.hers && Some(j.trade) != self.kind.trade).map(|j| j.hours).sum();
        (self.able.other * self.able.her_part - taken).clamp(0.0, free)
    }
    /// Units of food a year that it has less than keeps its people alive, once they feel it.
    pub fn starves_for(&self, kit: &Kit) -> f64 {
        kit.food.filter(|_| self.body < 1.0).map_or(0.0, |f| (self.wants[f].least - self.wants[f].had).max(0.0) as f64)
    }
    /// How much better its people live than they did as children. 1 is as well.
    pub fn better(&self) -> f64 {
        (self.life as f64 / (self.childhood as f64).max(0.1)).max(0.05)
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
    /// Which share of its homes can use a good that needs these gates open.
    pub fn open_for(&self, gates: &[u16]) -> f64 {
        gates.iter().fold(1.0, |open, g| f64::min(open, self.gates[*g as usize] as f64))
    }
    /// The mean age of its grown people.
    pub fn mean_age(&self, now: f64) -> f64 {
        now - (self.kind.born as f64 + BORN_WITHIN as f64 / 2.0)
    }
    /// Drops lines with nobody in them and joins children who are alike.
    pub fn tidy(&mut self) {
        self.grown.retain(|c| c.n != [0, 0]);
        self.kids.retain(|c| c.n != [0, 0]);
        self.grown.sort_by_key(|c| c.born);
        self.kids.sort_by_key(|k| (k.born, k.trade));
        let mut joined: Vec<Kid> = Vec::with_capacity(self.kids.len());
        for k in self.kids.drain(..) {
            if let Some(j) = joined.last_mut()
                && j.born == k.born
                && j.trade == k.trade
            {
                let (a, b) = ((j.n[0] + j.n[1]) as f32, (k.n[0] + k.n[1]) as f32);
                j.school = (j.school * a + k.school * b) / (a + b);
                j.learnt = (j.learnt * a + k.learnt * b) / (a + b);
                j.n[0] += k.n[0];
                j.n[1] += k.n[1];
            } else {
                joined.push(k);
            }
        }
        self.kids = joined;
    }
    pub fn add_grown(&mut self, more: &Cell) {
        match self.grown.iter_mut().find(|c| c.born == more.born) {
            Some(c) => {
                c.n[0] += more.n[0];
                c.n[1] += more.n[1];
                (c.wed, c.widows) = (c.wed + more.wed, c.widows + more.widows);
            }
            None => self.grown.push(*more),
        }
    }
    /// Takes some of its grown people out, `share` saying which part of each age goes, and
    /// with them as large a part of the children.
    pub fn take(&mut self, now: f64, share: impl Fn(f64) -> f64, with_kids: bool, luck: Chance) -> (Vec<Cell>, Vec<Kid>) {
        self.recount = true;
        let before = self.grown_ups();
        let (mut cells, mut kids, mut went) = (Vec::new(), Vec::new(), 0);
        for (i, c) in self.grown.iter_mut().enumerate() {
            let part = share(now - c.born as f64 - 0.5).clamp(0.0, 1.0);
            let n = [WOMEN, MEN].map(|sex| whole(c.n[sex] as f64 * part, luck.nth(2 * i as i64 + sex as i64)).min(c.n[sex]));
            if n != [0, 0] {
                went += n[0] + n[1];
                // Couples go together, as far as as many men go as women.
                let [wed, widows] = c.less_women(n[WOMEN], luck.nth(i as i64));
                c.n[MEN] -= n[MEN];
                cells.push(Cell { born: c.born, n, wed, widows });
            }
        }
        if with_kids && went > 0 {
            let part = went as f64 / before.max(1) as f64;
            for (i, k) in self.kids.iter_mut().enumerate() {
                let mut n = [0u32; 2];
                for sex in [WOMEN, MEN] {
                    n[sex] = whole(k.n[sex] as f64 * part, luck.nth(1000 + 2 * i as i64 + sex as i64)).min(k.n[sex]);
                    k.n[sex] -= n[sex];
                }
                if n != [0, 0] {
                    kids.push(Kid { n, ..*k });
                }
            }
        }
        (cells, kids)
    }
    /// Adds a new sum for a week to a slow mean, `weeks` being how long it remembers.
    pub fn glide(mean: &mut f32, now: f64, weeks: f64) {
        *mean += ((now - *mean as f64) / weeks.max(1.0)) as f32;
    }
}

const GOODS_64: usize = 8;
/// Goods that a bench has to do with, a bit for each: of all that lies in a house they are few, and to ask eight benches of each of the others
/// was an eighth of all that people took. With more goods than bits two share one, and are asked for in vain now and then.
///
/// A bench keeps its own ([`Bench::counts`]). Whoever asks it only spares himself a look: a good that is not there has nothing to do with the bench, and
/// one that is there may have been given up since. So a bench of which nobody knows yet, in a game that was read back, has all.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Worked([u64; GOODS_64]);
impl Default for Worked { fn default() -> Worked { Worked([u64::MAX; GOODS_64]) } }
impl Worked {
    pub const NONE: Worked = Worked([0; GOODS_64]);
    pub fn or(&self, other: &Worked) -> Worked { Worked(std::array::from_fn(|n| self.0[n] | other.0[n])) }
    pub fn and(&self, other: &Worked) -> Worked { Worked(std::array::from_fn(|n| self.0[n] & other.0[n])) }
    /// Is any of the one among the other?
    pub fn meets(&self, other: &Worked) -> bool { self.0.iter().zip(&other.0).any(|(a, b)| a & b != 0) }
    pub fn puts(&mut self, good: GoodId) { self.0[good.index() / 64 % GOODS_64] |= 1 << (good.index() % 64); }
    pub fn has(&self, good: GoodId) -> bool { self.0[good.index() / 64 % GOODS_64] >> (good.index() % 64) & 1 == 1 }
}

/// Those who live alone, to a home. Of women over eighteen some six in ten have a man; with this
/// there are then 1.8 grown people to a home, as there were before couples were counted.
const ALONE_TO_A_HOME: f64 = 1.6;

/// Seldom do more live round one hearth: 4.75 was the mean of England from 1574 to 1821 (P. Laslett 1972, from
/// memory), servants and lodgers counted in.
const ROUND_ONE_HEARTH: f64 = 6.0;

/// A whole number of people from a fraction, the odd one by luck, so that small groups are
/// treated on the whole like large ones.
pub(crate) fn whole(x: f64, luck: Chance) -> u32 {
    let down = x.max(0.0).floor();
    down as u32 + luck.happens(x.max(0.0) - down) as u32
}

impl Group {
    /// The share of its homes that can afford to have pipes and wires led in: most of those who
    /// live well above a bare living, and few of those who barely live.
    pub fn wealthy(&self) -> f64 {
        maths::ease(1.0, 6.0, self.life as f64)
    }
}
