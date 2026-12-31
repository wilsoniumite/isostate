//! A group: the households of one town that live in the same way and were born at about
//! the same time, with one purse between them. People are counted inside it by sex and by
//! the year they were born in, so nobody has to be made a year older on any day.

use crate::kit::Kit;
use crate::memory::{Coming, Days, Habits, Holds, Means, Sums};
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

/// When some people were born on the mean. None where there is nobody.
pub(crate) fn mean_birth<'a>(of: impl Iterator<Item = &'a Cell>) -> Option<f64> {
    let (all, born) = of.fold((0.0, 0.0), |(all, born), c| { let n = (c.n[WOMEN] + c.n[MEN]) as f64; (all + n, born + n * (c.born as f64 + 0.5)) });
    (all > 0.0).then(|| born / all)
}

/// The ten years by which these people are called: those in which they were born on the mean.
pub(crate) fn called(of: &[Cell]) -> Option<i16> { mean_birth(of.iter()).map(|b| decade(b as i16)) }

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
    /// What it really had, a slow mean over some weeks. Warmth beside what the season asks for, so that all year round it stands beside `plan`.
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

impl WantNow {
    /// So large a part of its people is left, or goes. Of one unit it stays true what it was: what is closed to them, what it costs them, and how they
    /// reckon to run short of it.
    pub fn keeps_part(&mut self, by: f32) {
        let WantNow { heads, plan, base, least, had, fresh, coin, aside, free, miss: _, miss_least: _, dear: _, hard: _, hurt: _, lacks: _ } = self;
        for x in [heads, plan, base, least, had, fresh, coin, aside, free] { *x *= by; }
    }
    /// Others want it with them from now on. What one unit is to all of them together is asked in their next week.
    pub fn joins(&mut self, theirs: &WantNow) {
        let WantNow { heads, plan, base, least, had, fresh, coin, aside, free, miss: _, miss_least: _, dear: _, hard: _, hurt: _, lacks: _ } = self;
        let t = theirs;
        for (x, y) in [(heads, t.heads), (plan, t.plan), (base, t.base), (least, t.least), (had, t.had), (fresh, t.fresh), (coin, t.coin), (aside, t.aside), (free, t.free)] { *x += y; }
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

impl Slot {
    pub fn keeps_part(&mut self, by: f32) {
        let Slot { need, got, fed: _, bears: _ } = self;
        (*need, *got) = (*need * by, *got * by);
    }
    pub fn joins(&mut self, theirs: &Slot) {
        let Slot { need, got, fed: _, bears: _ } = self;
        (*need, *got) = (*need + theirs.need, *got + theirs.got);
    }
}

/// Hours that it has hired out under one promise. Whom it has hired itself stands on a roll ([`cost::roll::Roll`]).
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
    pub fn joins(&mut self, theirs: &Week) {
        let Week { came, stuff, rent, gave } = self;
        for (mine, theirs) in came.iter_mut().zip(theirs.came) { *mine += theirs; }
        for (x, y) in [(stuff, theirs.stuff), (rent, theirs.rent), (gave, theirs.gave)] { *x += y; }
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

impl Able {
    /// Of one house and one hour it stays true what it was: how well it is kept, and which part of them is the women's.
    pub fn keeps_part(&mut self, by: f32) {
        let Able { own, other, kitchen, house, hands, kept: _, hers: _, her_part: _, her_part_own: _ } = self;
        for x in [own, other, kitchen, house, hands] { *x *= by; }
    }
    pub fn joins(&mut self, theirs: &Able) {
        let Able { own, other, kitchen, house, hands, kept: _, hers: _, her_part: _, her_part_own: _ } = self;
        for (x, y) in [(own, theirs.own), (other, theirs.other), (kitchen, theirs.kitchen), (house, theirs.house), (hands, theirs.hands)] { *x += y; }
    }
}

/// The households themselves. Everything they remember is sorted by what becomes of it when they are cut in two, become one with others, or
/// begin anew ([`crate::memory`]). Whoever adds something puts it where it belongs, and has said by that what becomes of it.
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

    pub grown: Vec<Cell>,
    pub kids: Vec<Kid>,
    /// How many children have left home so far, by the work they took up; None for those who live on
    /// something else. Only for its card: it is what became of them.
    pub sent: Vec<(Option<TradeId>, u32)>,
    /// People came or went, so its hours and wants have to be counted again.
    pub recount: bool,

    pub purse: Option<PurseId>,
    pub store: Option<StoreId>,

    pub sums: Sums,
    pub means: Means,
    pub habits: Habits,
    pub holds: Holds,
    pub days: Days,
    pub coming: Coming,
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
            grown: Vec::new(),
            kids: Vec::new(),
            sent: Vec::new(),
            recount: true,
            purse: None,
            store: None,
            sums: Sums::new(kit),
            means: Means::new(kit),
            habits: Habits::new(kit),
            holds: Holds::default(),
            days: Days::new(since),
            coming: Coming::default(),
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
        (self.sums.rooms as f64 / (self.hearths() * usual_rooms).max(1e-6)).max(1.0)
    }
    /// Everything that came in, pounds a year.
    pub fn yearly(&self) -> f64 {
        self.sums.income.iter().map(|x| *x as f64).sum()
    }
    /// What is left of it to live on.
    pub fn net(&self) -> f64 {
        (self.yearly() - self.sums.taken as f64).max(0.0)
    }
    /// What it has without working: rents, shares, a pension.
    pub fn unearned(&self) -> f64 {
        (self.sums.income[RENTS] + self.sums.income[SHARES] + self.sums.income[RELIEF]) as f64
    }
    /// Hours a week that went into its benches lately.
    pub fn at_benches(&self) -> f64 { self.sums.benches.iter().map(|b| b.hours).sum() }
    /// How much of a good in the store belongs to the benches and not to the kitchen.
    pub fn benched(&self, good: GoodId, there: f64) -> f64 { self.sums.benches.iter().filter(|b| b.goods.has(good)).map(|b| b.holds(good, there)).sum::<f64>().min(there) }
    /// The same for whoever goes through a whole larder, and has asked once which goods any bench has to do with ([`Group::worked`]).
    pub fn benched_of(&self, worked: &Worked, good: GoodId, there: f64) -> f64 { if worked.has(good) { self.benched(good, there) } else { 0.0 } }
    /// Which goods its benches make or work up.
    pub fn worked(&self) -> Worked { self.sums.benches.iter().fold(Worked::NONE, |all, b| all.or(&b.goods)) }
    /// Those with which more than one of its benches has to do: all stuff that two of them take is among them.
    pub fn shared(&self) -> Worked {
        let (mut once, mut twice) = (Worked::NONE, Worked::NONE);
        for b in &self.sums.benches { (once, twice) = (once.or(&b.goods), twice.or(&once.and(&b.goods))); }
        twice
    }
    /// Hours a day under promises, in its own trade and in others.
    pub fn at_work(&self) -> [f32; 2] {
        let mut sums = [0.0; 2];
        for j in &self.holds.jobs {
            sums[(Some(j.trade) != self.kind.trade) as usize] += j.hours;
        }
        sums
    }
    /// Hours of a working day that it works in all, for hire, at its benches, in its shops and on its own ground; and those of them that go to the land, its own or that
    /// of the farms that hire it.
    pub fn works(&self, books: &books::Books) -> [f64; 2] {
        let own: f64 = self.on_ground().iter().sum();
        let farms: f64 = self.holds.jobs.iter().filter(|j| matches!(books.deal(j.deal).from, Party::Farms(_))).map(|j| j.hours as f64).sum();
        let hired: f64 = self.at_work().iter().chain(&self.in_shops()).map(|h| *h as f64).sum();
        [own + hired + self.at_benches() / books::WORKING_DAYS as f64, own + farms]
    }
    /// Hours a day still to be hired out, in its own trade and in others, when those in its own shops are given.
    pub fn free(&self) -> [f32; 2] {
        let ([own, other], shop) = (self.at_work(), self.in_shops());
        let (own, other) = (own + shop[0], other + shop[1]);
        // Whoever took other work than they were taught cannot do both.
        let over = (other - self.sums.able.other).max(0.0);
        [(self.sums.able.own - own - over).max(0.0), (self.sums.able.other - other).max(0.0)]
    }
    /// Of the hours still to be hired out in work that anybody can do, those that the women have for the
    /// trade they take up. The rest are the men's and the children's.
    pub fn free_hers(&self) -> f32 {
        let free = self.free()[1];
        if self.habits.hers.is_none() || self.habits.hers == self.habits.other { return free * self.sums.able.her_part; }
        let taken: f32 = self.holds.jobs.iter().filter(|j| Some(j.trade) == self.habits.hers && Some(j.trade) != self.kind.trade).map(|j| j.hours).sum();
        (self.sums.able.other * self.sums.able.her_part - taken).clamp(0.0, free)
    }
    /// Units of food a year that it has less than keeps its people alive, once they feel it.
    pub fn starves_for(&self, kit: &Kit) -> f64 {
        kit.food.filter(|_| self.means.body < 1.0).map_or(0.0, |f| (self.sums.wants[f].least - self.sums.wants[f].had).max(0.0) as f64)
    }
    /// How much better its people live than they did as children. 1 is as well.
    pub fn better(&self) -> f64 {
        (self.means.life as f64 / (self.means.childhood as f64).max(0.1)).max(0.05)
    }
    /// Which share of its homes can use a good that needs these gates open.
    pub fn open_for(&self, gates: &[u16]) -> f64 {
        gates.iter().fold(1.0, |open, g| f64::min(open, self.habits.gates[*g as usize] as f64))
    }
    /// The mean age of its grown people. By its name alone, as long as it has none.
    pub fn mean_age(&self, now: f64) -> f64 { now - mean_birth(self.grown.iter()).unwrap_or(self.kind.born as f64 + BORN_WITHIN as f64 / 2.0) }
    /// The part of its grown people who were born in these years or later.
    pub fn born_from(&self, year: i16) -> f64 {
        let n = |c: &Cell| (c.n[WOMEN] + c.n[MEN]) as f64;
        self.grown.iter().filter(|c| c.born >= year).map(n).sum::<f64>() / self.grown.iter().map(n).sum::<f64>().max(1.0)
    }
    /// The ten years by which it ought to be called.
    pub fn should_be_called(&self) -> i16 { called(&self.grown).unwrap_or(self.kind.born) }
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
    /// with them their children: of each year of birth as large a part as of those who could have them. In a small trade old and young have one purse,
    /// and whoever goes to rest at seventy takes nobody's infants along.
    pub fn take(&mut self, now: f64, share: impl Fn(f64) -> f64, with_kids: bool, luck: Chance) -> (Vec<Cell>, Vec<Kid>) {
        self.recount = true;
        let of_each = |cells: &[Cell]| -> Vec<(i16, u32)> { cells.iter().map(|c| (c.born, c.n[WOMEN] + c.n[MEN])).collect() };
        let before = of_each(&self.grown);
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
            let gone = of_each(&cells);
            let all = |of: &[(i16, u32)]| of.iter().map(|x| x.1 as f64).sum::<f64>();
            let parents = |of: &[(i16, u32)], kid: i16| of.iter().filter(|x| PARENTS.contains(&(kid - x.0))).map(|x| x.1 as f64).sum::<f64>();
            for (i, k) in self.kids.iter_mut().enumerate() {
                // A child whose parents are both gone goes with anybody.
                let theirs = parents(&before, k.born);
                let part = if theirs > 0.0 { parents(&gone, k.born) / theirs } else { all(&gone) / all(&before) };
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

/// How old somebody is in the years in which his children are born.
const PARENTS: std::ops::Range<i16> = 15..50;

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
        maths::ease(1.0, 6.0, self.means.life as f64)
    }
}
