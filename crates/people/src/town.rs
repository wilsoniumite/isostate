//! The people of one town: their groups, what they all can see, and the order in which a
//! day goes by for them. Towns do not touch one another here, so all of them can live
//! through a day at the same time; whoever leaves one for another is put on a list
//! ([`Out`]) and arrives when all have finished.

use crate::frontier::Free;
use crate::given::*;
use crate::group::{Group, MEN, WOMEN};
use crate::kit::Kit;
use crate::living::Living;
use crate::lying::Lying;
use crate::making::{Craft, Dig, HandWay, Untried};
use crate::passing::Pass;
use crate::shelf::Shelf;
use crate::stakes::Asker;
use crate::sickness::Fever;
use crate::studies::{self, Going, Studies};
use crate::{about, buying, couples, cures, dying, lends, life, making, own, purse, rooms, season, sickness, stakes, using, working};
use base::*;
use board::{LivesOn, LivingLine, Look, Stood, Tray, WishLine, YearOfWork};
use serde::{Deserialize, Serialize};

/// Everything a group may look at on a day.
pub(crate) struct Ctx<'a> {
    pub look: Look<'a>,
    pub kit: &'a Kit,
    /// Every town as it looks today to those who live there.
    pub faces: &'a [Face],
    /// And as it looked in the last weeks, for whoever hears of it later ([`Ctx::heard`]).
    pub old: &'a [Stood<Face>],
    /// Free ground, by the town its crops would sell in.
    pub free: &'a [Free],
    pub ages: &'a Ages,
    pub day: Day,
    /// The year, with the days behind the point.
    pub now: f64,
    /// The month whose middle is past, and how far it is to the middle of the next.
    pub month: (usize, f64),
    /// Where one can study, and who does.
    pub studies: &'a Studies,
}

impl<'a> Ctx<'a> {
    pub fn new(look: Look<'a>, kit: &'a Kit, faces: &'a [Face], free: &'a [Free], ages: &'a Ages) -> Ctx<'a> {
        let (month, through) = (look.day.month().0 as usize, look.day.through_month());
        Ctx {
            look,
            kit,
            faces,
            old: &[],
            free,
            ages,
            day: look.day,
            now: year_of(look.day),
            month: if through >= 0.5 { (month, through - 0.5) } else { ((month + 11) % 12, through + 0.5) },
            studies: &studies::NOWHERE,
        }
    }
    pub fn with(self, studies: &'a Studies) -> Ctx<'a> { Ctx { studies, ..self } }
    pub fn with_old(self, old: &'a [Stood<Face>]) -> Ctx<'a> { Ctx { old, ..self } }
    /// A town as somebody of this living has heard of it here: as it was when the news left. None where he has not
    /// heard of it, or it is no more.
    pub fn heard(&self, here: TownId, lives: LivesOn, there: TownId) -> Option<&'a Face> {
        let now = self.faces.get(there.index()).filter(|f| f.alive)?;
        if here == there { return Some(now); }
        let board = self.look.board;
        self.old.get(there.index())?.on(board.heard_until(here, lives, there)?, board.hearing.began()).filter(|f| f.alive)
    }
    pub fn given(&self, given: &Given) -> f64 {
        self.look.given(given)
    }
    /// What something is worth to people here that was read of others, by what an hour's pay was worth to them: rest, and a
    /// clean house. Here an hour buys more or less than there, and so everything that is held against it goes by the country's own
    /// measure ([`board::Measure::hour`]).
    pub fn taste(&self, given: &Given) -> f64 { self.look.given(given) * self.look.board.measure.hour }
    pub fn luck(&self, who: Key, why: &str) -> Chance {
        self.look.luck(who, why)
    }
    pub fn age(&self, born: i16) -> f64 {
        (self.now - born as f64 - 0.5).max(0.0)
    }
    /// Has somebody's turn come for what each does about once in `every` days? Asked once
    /// a week, when a group sits down over its own affairs. The day is drawn afresh each
    /// time, and nobody waits more than twice as long.
    pub fn due(&self, who: Key, last: Day, every: f64, why: &str) -> bool {
        let since = (self.day - last) as f64;
        since >= 2.0 * every || self.luck(who, why).happens(7.0 / every.max(7.0))
    }
}

pub(crate) fn year_of(day: Day) -> f64 {
    calendar::FIRST_YEAR as f64 + day.0 as f64 / rate::YEAR
}

/// In which of the twenty steps of five years somebody stands on the board ([`LivingLine::ages`]).
pub(crate) fn step_of(day: Day, born: i16) -> usize { (((year_of(day) - born as f64 - 0.5).max(0.0) / 5.0) as usize).min(19) }

/// What goes by age alone, for each year of age. Made each morning from the givens.
pub(crate) struct Ages {
    /// Likelihood of dying in a year: of being young, of being alive, of being old.
    pub young: Vec<f64>,
    pub grown: f64,
    pub old: Vec<f64>,
    /// How the children of a woman's life are spread over her years. Adds up to 1.
    pub bears: Vec<f64>,
    /// Children a year of a woman who lives with a man and does nothing against it.
    pub natural: Vec<f64>,
    /// Likelihood of marrying in a year in the ordinary run of things: of those who never did, and
    /// of widows.
    pub weds: Vec<f64>,
    pub weds_again: Vec<f64>,
    /// Of the women of an age, how many have a man and how many have outlived theirs, where people have
    /// always married so.
    pub lived: Vec<[f64; 2]>,
    /// The share of a full day's work somebody can do that is all strength, and one that asks for none.
    pub strong: Vec<f64>,
    pub handy: Vec<f64>,
    /// How much sooner hunger kills at an age than at twenty-five.
    pub weak: Vec<f64>,
}

const OLDEST: usize = 110;

impl Ages {
    pub fn new(givens: &Givens) -> Ages {
        let g = |x: &Given| givens.get(x);
        let each = |f: &dyn Fn(f64) -> f64| (0..=OLDEST).map(|a| f(a as f64 + 0.5)).collect::<Vec<f64>>();
        let mut bears = each(&|a| maths::ease(14.0, 27.0, a) * (1.0 - maths::ease(31.0, 48.0, a)));
        let all: f64 = bears.iter().sum();
        bears.iter_mut().for_each(|b| *b /= all);
        // Most of all from twenty to thirty, two thirds of that at thirty-seven.
        let mut natural = each(&|a| maths::ease(13.0, 18.0, a) * (1.0 - maths::ease(30.0, 49.0, a)));
        let all: f64 = natural[20..45].iter().sum();
        natural.iter_mut().for_each(|b| *b *= g(&BORN_IN_MARRIAGE) / all);
        let weds = each(&|a| g(&WEDS) * maths::ease(14.0, 26.0, a) * (1.0 - 0.95 * maths::ease(24.0, 45.0, a)));
        let weds_again = each(&|a| g(&WEDS_AGAIN) * maths::ease(16.0, 20.0, a) * (1.0 - maths::ease(30.0, 60.0, a)));
        let grown = g(&GROWN_DIE);
        let old = each(&|a| g(&OLD_DIE) * maths::exp(g(&OLD_GROWS) * (a - 60.0)));
        // Husbands are some two years older than their wives, and die of what people of 1750 die of.
        let mut lived = Vec::with_capacity(OLDEST + 1);
        let (mut wed, mut widows) = (0.0, 0.0);
        for a in 0..=OLDEST {
            let dies = 1.2 * (grown + old[(a + 2).min(OLDEST)]);
            let (first, again, alone) = ((1.0 - wed - widows) * weds[a], widows * weds_again[a], wed * (dies / (1.0 + dies)));
            (wed, widows) = (wed + first + again - alone, widows + alone - again);
            lived.push([wed, widows]);
        }
        Ages {
            young: each(&|a| g(&YOUNG_DIE) * maths::exp(-a / g(&YOUNG_FADES))),
            grown,
            old,
            bears,
            natural,
            weds,
            weds_again,
            lived,
            strong: each(&crate::hours::strong),
            handy: each(&crate::hours::handy),
            // Of those who died beyond the usual in a hungry year: the small and the old.
            weak: each(&|a| if a < 22.0 { maths::lerp(g(&WEAK), 1.0, a / 22.0) } else { maths::exp(g(&WEAK_GROWS) * (a - 25.0).max(0.0)) }),
        }
    }
    pub fn at(list: &[f64], age: f64) -> f64 {
        list[(age.max(0.0) as usize).min(OLDEST)]
    }
}

/// What ideas and laws change here, looked up once a week.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub(crate) struct Times {
    pub young: f64,
    pub grown: f64,
    pub old: f64,
    pub crowding: f64,
    /// How much of the good that clean water does comes of what runs from the taps here.
    pub water_clean: f64,
    pub births: f64,
    /// Of mothers in childbed, beside 1750.
    pub childbed: f64,
    /// Which part of the deaths a nurse and a doctor at hand prevent, by what they know.
    pub care_saves: f64,
    /// How deep people draw the smoke of tobacco: a pipe beside a cigarette.
    pub inhaled: f64,
    /// What it costs a home to have a part in a firm, beside the coin.
    pub part: cost::Part,
    /// Somebody here knows how a family is planned.
    pub planned: bool,
    pub house: f64,
    /// Hours for hire on each of the six working days of a week, by custom and by law. The
    /// books pay by them, so days on which nobody works are counted in.
    pub day_hours: f64,
    /// What an hour more of rest is worth to somebody who works such a year.
    pub rest: f64,
    pub work_from: f64,
    pub school_to: f64,
    pub trade_open: bool,
    /// Unions of workers: 0 forbidden, 1 allowed, 2 only members are hired.
    pub union: f64,
    pub own_purse: bool,
    /// A woman has a man's pay for a man's work, by law.
    pub equal_pay: bool,
    pub pension_age: Option<f64>,
}

impl Times {
    fn read(ctx: &Ctx, town: TownId) -> Times {
        let e = &ctx.look.board.effects;
        let times = |what: &str| e.times(Some(town), what, None);
        let law = |what: &str| e.to(Some(town), what, None);
        Times {
            young: times("deaths.young"),
            grown: times("deaths.grown"),
            old: times("deaths.old"),
            crowding: times("deaths.crowding"),
            water_clean: law("water.clean").unwrap_or(ctx.given(&UNFILTERED)),
            births: times("births"),
            childbed: times("deaths.childbed"),
            care_saves: law("care.saves").unwrap_or(ctx.given(&CARE_SAVES)).clamp(0.0, 1.0),
            inhaled: law("smoke.inhaled").unwrap_or(ctx.given(&PIPES_INHALED)),
            part: cost::Part::of(&ctx.look, town),
            planned: ctx.kit.plans.iter().any(|i| town.index() < ctx.look.board.known.rows() && ctx.look.board.knows(town, *i)),
            house: times("home.hours"),
            day_hours: cost::day_hours(&ctx.look, town),
            rest: crate::hours::rest_worth(ctx, cost::year_hours(&ctx.look, town).0),
            work_from: law("law.work_from_age").unwrap_or(0.0),
            school_to: law("law.school_to_age").unwrap_or(0.0),
            trade_open: law("law.trade_open").unwrap_or(0.0) > 0.5,
            union: law("law.union").unwrap_or(0.0),
            own_purse: law("law.wife_purse").unwrap_or(0.0) > 0.5,
            equal_pay: law("law.women_pay").unwrap_or(0.0) > 0.5,
            pension_age: law("law.pension_age").filter(|a| *a > 0.0 && law("law.pension").unwrap_or(0.0) > 0.0),
        }
    }
}

/// One kind of work in one town, as whoever thinks of learning it sees it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct TradeNow {
    /// Pounds for an hour of somebody who knows it. Where nobody was ever hired for it, what
    /// the learning ought to bring.
    pub hour: f64,
    pub seen: bool,
    /// Hours a day in it that somebody has hired.
    pub hired: f64,
    /// Hours a day at work, at benches, in shops and on ground of one's own too; lacking, of all who know it, and of those who learn it.
    pub jobs: f64,
    pub short: f64,
    pub hands: f64,
    pub learners: f64,
    /// What the pay is likely to be worth once those now learning it are ready: under 1
    /// where there are more of them than places, over 1 where the old leave gaps.
    pub place: f64,
    /// How quickly it is learnt, by what is known about teaching it.
    pub speed: f64,
    /// Pounds for an hour of it at one's own bench.
    pub bench: f64,
    /// Pounds a year for a woman and for a man who know it, chance of a place counted.
    pub pay: [f64; 2],
}

/// What working one's own new ground offers beside a wage.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct OwnLand {
    /// Pounds for an hour of it, and the likelihood that somebody who wants such ground still
    /// finds some.
    pub hour: f64,
    pub place: f64,
}

/// A town as people elsewhere hear of it.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Face {
    pub alive: bool,
    pub harbour: bool,
    pub people: f64,
    /// By trade, women and men: pounds a year.
    pub pay: Vec<[f64; 2]>,
    /// By trade: pounds an hour, and hours a day that nobody is found for.
    pub hour: Vec<f64>,
    pub short: Vec<f64>,
    /// Pounds a year for a man who works his own new ground.
    pub land: f64,
    /// Pounds a year for a bare living without its room, and for a room.
    pub bare: f64,
    pub room: f64,
    /// Pounds for a unit of each want, as people here buy it. Nought where it cannot be had.
    pub more: Vec<f64>,
    /// Rooms standing empty, beside all there are; and whether whoever comes for ground could put up a house
    /// before the frost.
    pub empty: f64,
    /// The same of its streets and of the lanes of its villages, and what a room costs in each.
    pub empties: [f64; 2],
    pub rooms: [f64; 2],
    pub builds: bool,
    pub hungry: f64,
    pub life: f64,
    pub fever: f64,
    pub fevers: Vec<Fever>,
    /// What the council keeps for everybody, as a share of a living.
    pub kept: f64,
}

/// How somebody came to be here, or is here no more, and what else happens once in a life. `ToSea`
/// are those of `Left` who took ship because there was nothing to live on, `ByRoad` those of `Came`
/// who came hungry and on foot, `Back` those of `Came` and of `FromSea` who came home again. `Wed`
/// are couples.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Turn { Born, Died, Came, Left, FromSea, ToSea, Back, ByRoad, Wed }
const TURNS: usize = board::TURNS;

/// What somebody died of, in the order of [`board::DIES_OF`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Cause { Small, Sickness, Age, Thin, Hunger, Cold, Crowd, Water, Smoke, Fever, Childbed, Work, Tobacco, NoRoof }

impl Cause {
    pub const ALL: usize = board::DIES_OF.len();
    pub const EACH: [Cause; Cause::ALL] = [
        Cause::Small, Cause::Sickness, Cause::Age, Cause::Thin, Cause::Hunger, Cause::Cold, Cause::Crowd, Cause::Water, Cause::Smoke, Cause::Fever, Cause::Childbed, Cause::Work, Cause::Tobacco, Cause::NoRoof,
    ];
}

/// Turns, behind them causes of death, and at the end those who were born and who died in the streets of the town itself.
const STREETS: usize = TURNS + Cause::ALL;
const COUNTS: usize = STREETS + 2;

/// People who came and went, in the order of [`Turn`], and what they died of.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct Counted {
    /// Over the last month, gliding.
    month: [f64; COUNTS],
    /// All there ever were, and what that came to on one day of each week of the last year.
    all: [f64; COUNTS],
    marks: std::collections::VecDeque<(Day, [f64; COUNTS])>,
}

impl Counted {
    fn put(&mut self, at: usize, n: f64) {
        self.month[at] += n;
        self.all[at] += n;
    }
    pub fn add(&mut self, what: Turn, n: f64) { self.put(what as usize, n) }
    /// Once a week.
    fn mark(&mut self, day: Day) {
        while self.marks.len() > 1 && day - self.marks[1].0 >= calendar::DAYS_IN_YEAR { self.marks.pop_front(); }
        self.marks.push_back((day, self.all));
    }
    /// So large a part of another town's people belong to this one from tonight, and bring what happened to
    /// them within the year: their births, their dead, and where they came from. Without that the
    /// old town would have a year of 50,000 people for the 20,000 it is left with.
    pub fn take_from(&mut self, other: &mut Counted, part: f64) {
        let part = part.clamp(0.0, 1.0);
        let add = |all: &mut [f64; COUNTS], more: &[f64; COUNTS]| for (a, m) in all.iter_mut().zip(more) { *a += m * part; };
        // A town that is younger than what they bring knows from now on of the time before it as well.
        let (first, before) = self.marks.front().map_or((None, self.all), |m| (Some(m.0), m.1));
        for (day, _) in other.marks.iter().rev().filter(|m| first.is_none_or(|f| m.0 < f)) { self.marks.push_front((*day, before)); }
        for (day, n) in &mut self.marks {
            if let Some(then) = other.marks.iter().rev().find(|m| m.0 <= *day).or(other.marks.front()) { add(n, &then.1); }
        }
        add(&mut self.month, &other.month);
        add(&mut self.all, &other.all);
        for n in [&mut other.month, &mut other.all].into_iter().chain(other.marks.iter_mut().map(|m| &mut m.1)) {
            for x in n { *x *= 1.0 - part; }
        }
    }
    /// How many in the last year. Of a town that is younger, what it would come to in a year at
    /// the pace of its first months.
    fn in_a_year(&self, day: Day) -> [f32; COUNTS] {
        let Some((since, then)) = self.marks.front() else { return [0.0; COUNTS] };
        let part = rate::YEAR / (day - *since).max(7) as f64;
        std::array::from_fn(|n| ((self.all[n] - then[n]) * part) as f32)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct Town {
    pub id: TownId,
    pub key: Key,
    pub gone: bool,
    pub groups: Vec<Group>,
    pub shelf: Shelf,
    /// For each want: the part of what homes needed that the market gave this week to whoever had his usual coin for it, and
    /// how many times the usual that cost ([`crate::stores::market`]). None for what is not sold or does not keep.
    pub gave: Vec<Option<[f32; 2]>>,
    /// Houses on its farms, and who has none ([`crate::roofs`]).
    pub farms: crate::roofs::Farms,
    pub warmth: [f32; 12],
    pub times: Times,
    /// The year of work as people here keep it, before the law.
    pub custom: YearOfWork,
    /// How far women have the places and the pay that men have for the same work, 0 to 1. It follows the law on
    /// that over a generation.
    pub open: f32,
    pub trades: Vec<TradeNow>,
    /// By trade: which part of the children who learn it away from home lives with a master ([`crate::shop::bound`]).
    pub bound: Vec<f32>,
    /// The learned trade in which a rich house here would keep somebody ([`crate::patrons`]).
    pub scholar: Option<TradeId>,
    /// Who is asked this week to grow into a trade that nobody left here has learnt.
    pub called: Vec<working::Called>,
    /// By [`GoodId`]: what a thing costs that is made by hand from the ground up.
    pub hand: Vec<HandWay>,
    /// By [`GoodId`] and by what an hour of his is worth to whoever needs it at his bench ([`crate::making::RUNGS`]): the way in which he makes it himself. None: he buys it.
    pub own: Vec<[Option<RecipeId>; crate::making::RUNGS]>,
    pub crafts: Vec<Craft>,
    /// Where the people of this town dig, and by which way.
    pub digs: Vec<Dig>,
    /// What hands could make here and nobody sells, and how likely it is to be thought of.
    pub untried: Vec<Untried>,
    pub land: OwnLand,
    /// Those who ask for coin to begin something with.
    pub askers: Vec<Asker>,
    /// Who holds the fields, as it was when somebody last asked for coin for a line that they would gain by.
    pub ground: cost::Ground,
    /// People to a square kilometre of built ground, and how much of it has a main and a drain.
    pub crowd: f64,
    pub water: f64,
    pub drains: f64,
    /// What everything that heals leaves of deaths and births here where it is had, by place in
    /// `Kit::heals`.
    pub cures: Vec<cures::Leaves>,
    /// Evenings a year that the town gives each of its people for nothing, in its park, its church
    /// and its library; whether there are books enough; and what all of it is worth, as a share
    /// of a living.
    pub treats: f64,
    /// Of those who live in its villages, the share whose village has no well.
    pub no_well: f64,
    pub library: f64,
    pub kept: f64,
    pub schools: f64,
    pub bank: Option<(BankId, PurseId)>,
    /// By their place in the facts.
    pub fevers: Vec<Fever>,
    pub counted: Counted,
    pub went_to: Vec<(TownId, f64)>,
    /// Everybody who left for another town within a generation: where kin live. And those who live
    /// here and came from there: they have kin at home, and some of them go back.
    pub kin: Vec<(TownId, f64)>,
    pub roots: Vec<(TownId, f64)>,
    /// Towns that people here have heard of.
    pub heard: Vec<crate::moving::Heard>,
    /// Letters and papers that were bought here ([`crate::news`]).
    pub told: crate::news::Told,
    /// How likely a woman and a man find a match here ([`couples::matches`]).
    pub matches: [f64; 2],
    /// Couples married within a year or so, their wives' years added up, and the mean age that
    /// comes to.
    pub weddings: [f64; 2],
    pub wed_at: f64,
    /// Tonnes that whoever lives and works in the town itself has burnt since the last week was
    /// added up, as raw coal; and tonnes a year of it over each square kilometre of built ground.
    pub burnt: f64,
    pub smoke: f64,
    /// By trade: how likely somebody is killed at it here, beside the time from which the figures are.
    pub safe: Vec<f64>,
    /// Hours a day that each home gives to somebody old who cannot do without it: his children, as a rule. Less where
    /// others are paid for that, at his bed or in a care home.
    pub tends: f64,
    /// How many children of a hundred live to grow up, as parents here have come to expect.
    pub expected_to_live: f64,
    /// The usual dangers here, for the length of a life: young, grown, old, and any age.
    pub risk: [f64; 4],
    pub living: Living,
    pub hungry_since: Option<Day>,
    /// When it was last told that people come here on foot for bread.
    pub road_told: Option<Day>,
    pub line: LivingLine,
    /// What its homes would give for what they cannot have yet.
    pub wishes: Vec<WishLine>,
    /// The town to which people here go for what is bought once a year or once in a life.
    pub fair: Option<crate::journeys::Fair>,
    /// How that looks today to all who go, thing by thing.
    #[serde(skip)]
    pub stalls: Vec<crate::journeys::Stall>,
    /// Who has what is new, once a month, and the day of that.
    pub uses: (Day, Vec<board::UseLine>),
    pub face: Face,
    pub touched: Day,
}

/// What a town's day leaves to be done when all towns have finished theirs.
#[derive(Default)]
pub(crate) struct Out {
    pub tray: Tray,
    pub passes: Vec<Pass>,
    /// Those who leave to study.
    pub going: Vec<Going>,
    /// Groups grown so small that they move in with the next.
    pub folds: Vec<GroupId>,
    /// Those of one trade who are too few for a purse for each generation; and those whose people are of other years by now than their name says.
    pub near: Vec<GroupId>,
    /// Which sickness has come to which town, and how bad.
    pub fevers: Vec<(TownId, usize, f64)>,
    /// Shops whose masters leave them.
    pub shops: Vec<crate::shop::Handed>,
    /// People who took ship.
    pub sailed: u32,
}

impl Town {
    pub fn new(ctx: &Ctx, id: TownId) -> Town {
        let line = &ctx.look.board.towns[id];
        let land = ctx.look.land;
        let warmth = land.tract_at(line.middle).and_then(|t| land.tracts.get(t)).map_or([10.0; 12], |t| t.warmth_c);
        Town::plain(ctx, id, line.key, warmth)
    }

    /// A town before anybody has moved in.
    pub fn plain(ctx: &Ctx, id: TownId, key: Key, warmth: [f32; 12]) -> Town {
        Town {
            farms: Default::default(),
            id,
            key,
            gone: false,
            groups: Vec::new(),
            shelf: Shelf::default(),
            gave: Vec::new(),
            warmth,
            times: Times::read(ctx, id),
            custom: cost::usual_year(ctx.look.givens),
            open: 0.0,
            trades: vec![TradeNow::default(); ctx.kit.trades.len()],
            bound: Vec::new(),
            called: Vec::new(),
            scholar: None,
            hand: Vec::new(),
            own: Vec::new(),
            crafts: Vec::new(),
            digs: Vec::new(),
            untried: Vec::new(),
            land: OwnLand::default(),
            askers: Vec::new(),
            ground: cost::Ground::default(),
            crowd: 0.0,
            water: 0.0,
            drains: 0.0,
            cures: Vec::new(),
            treats: 0.0,
            no_well: 0.0,
            library: 0.0,
            kept: 0.0,
            schools: 0.0,
            bank: None,
            fevers: Vec::new(),
            counted: Counted::default(),
            went_to: Vec::new(),
            kin: Vec::new(),
            roots: Vec::new(),
            heard: Vec::new(),
            told: crate::news::Told::default(),
            matches: [1.0; 2],
            weddings: [0.0; 2],
            wed_at: ctx.given(&WED_AT),
            burnt: 0.0,
            smoke: 0.0,
            safe: vec![1.0; ctx.kit.trades.len()],
            tends: 0.0,
            expected_to_live: ctx.given(&LIVED_BEFORE),
            risk: [1.0, 1.0, 1.0, 0.0],
            living: Living::default(),
            hungry_since: None,
            road_told: None,
            line: LivingLine::default(),
            wishes: Vec::new(),
            fair: None,
            stalls: Vec::new(),
            uses: (Day::default(), Vec::new()),
            face: Face::default(),
            touched: ctx.day,
        }
    }

    /// A new town goes on from the one its people come from: what living costs is told in the
    /// same measure, and parents expect of their children's lives what they have seen there.
    pub fn follow(&mut self, old: &Town) {
        self.living = old.living.clone();
        (self.custom, self.open) = (old.custom, old.open);
        (self.expected_to_live, self.risk, self.wed_at) = (old.expected_to_live, old.risk, old.wed_at);
        self.fevers = old.fevers.iter().map(|f| crate::sickness::Fever { now: 0.0, told: false, news: None, ..*f }).collect();
    }

    /// So many were born to a group of which that part lives in the streets.
    pub fn bears(&mut self, n: f64, inside: f64) {
        self.counted.add(Turn::Born, n);
        self.counted.put(STREETS, n * inside);
    }

    /// So many have died of something, of a group of which that part lives in the streets. `country` is how much those outside meet of what
    /// the streets do to people.
    pub fn dies(&mut self, of: Cause, n: f64, inside: f64, country: f64) {
        if n > 0.0 {
            let there = if matches!(of, Cause::Crowd | Cause::Water | Cause::Smoke) { inside / (inside + (1.0 - inside) * country).max(1e-9) } else { inside };
            self.counted.put(STREETS + 1, n * there);
            self.counted.put(TURNS + of as usize, n);
            self.counted.put(Turn::Died as usize, n);
        }
    }

    /// So many couples have married, and so many years of life their wives have together.
    pub fn married(&mut self, couples: f64, years: f64) { self.weddings = [self.weddings[0] + couples, self.weddings[1] + years]; }

    /// A day in this town.
    pub fn day(&mut self, ctx: &Ctx) -> Out {
        let mut out = Out::default();
        let board = ctx.look.board;
        if self.gone || self.id.index() >= board.towns.len() || self.id.index() >= board.wares.rows() {
            return out;
        }
        // Each step has its name on the stopwatch (`iso-run run --stopwatch`): nearly a quarter of a year goes by in here.
        let step = watch!("act/people/the shelf");
        self.shelf.refresh(ctx, self.id, &self.warmth);
        drop(step);
        self.fade(ctx);
        self.askers_leave(&ctx.look);
        // The groups are taken out for the day, so that each can be changed while the rest
        // of the town is looked at.
        let mut groups = std::mem::take(&mut self.groups);
        let step = watch!("act/people/roofs and ground");
        crate::roofs::day(ctx, self, &mut groups, &mut out);
        if !board.floods.is_empty() { using::wet_larders(ctx, self.id, &groups, &mut out.tray); }
        if self.hand.is_empty() || ctx.day.0.rem_euclid(7) == (self.id.0 % 7) as i32 {
            self.own_day(ctx, &groups, &mut out);
        }
        self.stalls = crate::journeys::stalls(ctx, self);
        drop(step);
        let step = watch!("act/people/what lies in the houses");
        let mut lying = Lying::of(ctx, self, &groups);
        drop(step);
        for (n, g) in groups.iter_mut().enumerate() {
            own::fresh(ctx, &lying, n, g, &mut out.tray);
            if g.coming.holds_week(ctx.day, (ctx.day.0 + (g.phase % 7) as i32).rem_euclid(7) == 0) {
                let _step = watch!("act/people/a week of a household");
                self.week_of(ctx, g, &mut out);
            }
        }
        let step = watch!("act/people/what they buy");
        lying.looks_at_benches(&groups);
        buying::goods(ctx, self, &groups, &lying, &mut out.tray);
        drop(step);
        let step = watch!("act/people/journeys and rooms");
        crate::journeys::buy(ctx, self, &groups, &mut out.tray);
        crate::roofs::into_their_own(ctx, self.id, &mut groups, &mut out.tray);
        rooms::look_for(ctx, self, &groups, &mut out.tray);
        crate::roofs::buys_for_it(ctx, self, &groups, &mut out.tray);
        drop(step);
        let step = watch!("act/people/work they offer");
        working::offer(ctx, self, &groups, &mut out.tray);
        crate::servants::hire(ctx, self, &mut groups, &mut out.tray);
        crate::patrons::hire(ctx, self, &mut groups, &mut out.tray);
        season::offer(ctx, &groups, &mut out.tray);
        drop(step);
        let step = watch!("act/people/what they sell");
        making::sell(ctx, self, &mut groups, &lying, &mut out.tray);
        own::sell(ctx, self, &groups, &lying, &mut out.tray);
        drop(step);
        let step = watch!("act/people/coin they lend");
        lends::offer(ctx, self, &groups, &mut out.tray);
        crate::roofs::borrow_on_them(ctx, self, &groups, &mut out.tray);
        crate::mortgages::on_a_field(ctx, self, &groups, &mut out.tray);
        drop(step);
        self.groups = groups;
        out
    }

    /// On the evening on which an old country is laid out: what everybody in the town has long known of its
    /// shops, its trades and its crafts. What they would do about it they do on their own days.
    pub fn as_ever(&mut self, ctx: &Ctx) {
        self.shelf.refresh(ctx, self.id, &self.warmth);
        let groups = std::mem::take(&mut self.groups);
        self.own_day(ctx, &groups, &mut Out::default());
        self.groups = groups;
    }

    /// A group sits down over its own affairs, once a week.
    fn week_of(&mut self, ctx: &Ctx, g: &mut Group, out: &mut Out) {
        // Out in the fields the days are longer or shorter with every month.
        let month = g.kind.lives == board::LivesOn::Land && ctx.day.date().day <= 7;
        if month { working::hands(ctx, self, g); }
        if g.recount {
            g.recount = false;
            working::hands(ctx, self, g);
        }
        // How much they want hangs on what is to be had here too, and that changes by the week.
        let step = watch!("act/people/a week of a household/heads, promises and accounts");
        purse::heads(ctx, self, g);
        purse::promises(ctx, g, &mut out.tray);
        crate::placed::week(ctx, g);
        crate::servants::week(ctx, g);
        purse::accounts(ctx, g);
        drop(step);
        // Whose roof is over whom comes before everything that is done in a week: who has none builds.
        let step = watch!("act/people/a week of a household/the roof");
        rooms::week(ctx, self, g, &mut out.tray);
        crate::roofs::week(ctx, self, g, &mut out.tray);
        drop(step);
        let step = watch!("act/people/a week of a household/what they use up");
        using::week(ctx, self, g, &mut out.tray);
        drop(step);
        let step = watch!("act/people/a week of a household/what they ran short of");
        crate::stores::lived(ctx, self, g);
        drop(step);
        let step = watch!("act/people/a week of a household/their own ground");
        own::week(ctx, self, g, &mut out.tray);
        drop(step);
        let step = watch!("act/people/a week of a household/work and journeys");
        working::week(ctx, self, g, &mut out.tray);
        crate::journeys::week(ctx, self, g, &mut out.tray);
        season::week(ctx, self, g, &mut out.tray);
        drop(step);
        let step = watch!("act/people/a week of a household/a shop of their own");
        crate::shop::week(ctx, self, g, &mut out.tray);
        crate::shop::whether_to_go_on(ctx, g, out);
        drop(step);
        let step = watch!("act/people/a week of a household/the bench");
        making::week(ctx, self, g, &mut out.tray);
        drop(step);
        let step = watch!("act/people/a week of a household/what is put by");
        crate::putting_by::week(ctx, self, g, &mut out.tray);
        drop(step);
        // Not before its first coin is there: it would take itself for poor.
        let there = g.coming.coin_comes.is_none_or(|day| ctx.day > day);
        if there && ctx.due(g.key, g.days.reckoned, ctx.given(&RECKONS_DAYS), "reckon") {
            let _step = watch!("act/people/a week of a household/the purse laid out anew");
            purse::reckon(ctx, self, g, &mut out.tray);
        }
        let step = watch!("act/people/a week of a household/shares, births and what is ahead");
        crate::learning::called(ctx, self, g, out);
        stakes::week(ctx, self, g, &mut out.tray);
        if ctx.due(g.key, g.days.counted, ctx.given(&COUNTS_DAYS), "count") {
            life::count(ctx, self, g, out);
        }
        // Whoever goes hungry does not wait half a year to look for bread, nor a year to think of
        // something else.
        let soon = if g.means.hungry_months > 0.5 || g.roofed() < 0.7 { 0.2 } else { 1.0 };
        if ctx.due(g.key, g.days.looked_round, ctx.given(&LOOKS_ROUND_DAYS) * soon, "look round") {
            crate::moving::look_round(ctx, self, g, out);
        }
        if ctx.due(g.key, g.days.thought, ctx.given(&THINKS_DAYS) * soon, "think ahead") {
            crate::learning::think_ahead(ctx, self, g, out);
        }
        drop(step);
        g.days.touched = ctx.day;
    }

    /// The counts of a month run out evenly, a day of it each day.
    fn fade(&mut self, ctx: &Ctx) {
        let keep = 1.0 - 1.0 / rate::MONTH;
        let kin = 1.0 - 1.0 / (rate::YEAR * ctx.given(&KIN_YEARS));
        for x in &mut self.counted.month {
            *x *= keep;
        }
        for (_, n) in &mut self.went_to {
            *n *= keep;
        }
        for (_, n) in self.kin.iter_mut().chain(&mut self.roots) {
            *n *= kin;
        }
        for n in &mut self.weddings { *n *= 1.0 - 1.0 / rate::YEAR; }
    }

    /// What everybody in the town knows is added up once a week.
    fn own_day(&mut self, ctx: &Ctx, groups: &[Group], out: &mut Out) {
        self.times = Times::read(ctx, self.id);
        self.custom = crate::hours::custom(ctx, self, groups);
        Group::glide(&mut self.open, if self.times.equal_pay { 1.0 } else { 0.0 }, ctx.given(&GENERATION) * rate::WEEKS_IN_YEAR);
        let board = ctx.look.board;
        let line = &board.towns[self.id];
        self.crowd = if line.built_m2 > 0 { line.people as f64 / (line.built_m2 as f64 / 1e6) } else { 0.0 };
        let of = |x: f32| (x as f64).clamp(0.0, 1.0);
        (self.water, self.drains, self.schools) = board.councils.get(self.id).map_or((0.0, 0.0, 0.0), |c| (of(c.water), of(c.drains), of(c.schools)));
        self.cures = cures::known(ctx, self.id);
        self.bound = crate::shop::bound(ctx, self.id);
        self.matches = couples::matches(ctx, groups);
        self.tends = crate::hours::tends(ctx, self.id, groups);
        self.heard = crate::moving::hears_of(ctx, self.id);
        self.shelf.liked = ctx.kit.goods.iter().map(|k| board.effects.times(Some(self.id), cost::LIKED, Some(&ctx.look.facts.goods[k.good].name)) as f32).collect();
        if self.weddings[0] >= 1.0 { self.wed_at = (self.weddings[1] / self.weddings[0]).clamp(15.0, 45.0); }
        let over = line.built_m2 as f64 / 1e6;
        let a_year = std::mem::take(&mut self.burnt) * rate::WEEKS_IN_YEAR;
        // What a winter burns has blown away by the next; a sick lung has not.
        if over > 0.0 { self.smoke += (a_year / over - self.smoke) / rate::WEEKS_IN_YEAR; }
        for (t, safe) in self.safe.iter_mut().enumerate() { *safe = board.effects.times(Some(self.id), "deaths.work", Some(&ctx.look.facts.trades[TradeId::new(t)].name)); }
        (self.treats, self.library, self.kept) = match board.councils.get(self.id) {
            Some(c) => {
                let evenings = [(&PARK_EVENINGS, c.park), (&CHURCH_EVENINGS, c.church), (&LIBRARY_EVENINGS, c.library)];
                (evenings.iter().map(|(g, share)| ctx.given(g) * *share as f64).sum(), c.library as f64, c.worth as f64)
            }
            None => (0.0, 0.0, 0.0),
        };
        let (all, without) = board.villages_alive().filter(|(_, v)| v.town == Some(self.id)).fold((0.0, 0.0), |s, (id, v)| (s.0 + v.people as f64, s.1 + if board.wells.as_ref().is_none_or(|w| w.binary_search(&id).is_ok()) { 0.0 } else { v.people as f64 }));
        self.no_well = if all > 0.0 { without / all } else { 0.0 };
        self.bank = cost::saving::bank_of(&ctx.look, self.id);
        self.parts_of_the_purse(ctx, groups);
        self.gave = (0..ctx.kit.wants.len()).map(|w| crate::stores::market(ctx, self, w)).collect();
        self.shelf.hour = working::common_hour(ctx, self) * ctx.given(&HOME_HOUR);
        let homes: f64 = groups.iter().map(|g| g.hearths()).sum::<f64>().max(1.0);
        let each_home: Vec<f64> = (0..ctx.kit.wants.len()).map(|w| groups.iter().map(|g| g.sums.wants[w].plan as f64).sum::<f64>() / homes).collect();
        self.shelf.weekly(ctx, &each_home);
        self.wishes = self.wish_for(ctx, groups);
        self.fair = crate::journeys::plan(ctx, self, groups);
        if ctx.day - self.uses.0 >= 28 || self.uses.1.is_empty() { self.uses = (ctx.day, crate::taking::lines(ctx, self, groups)); }
        making::reckon(ctx, self, groups);
        working::town_trades(ctx, self, groups);
        self.called = working::calls(ctx, self, groups);
        self.scholar = crate::patrons::scholar(ctx, self);
        sickness::week(ctx, self, groups, out);
        purse::kin_help(ctx, self, groups, &mut out.tray);
        purse::bread_for_kin(ctx, groups, &mut out.tray);
        self.add_up(ctx, groups, out);
        self.touched = ctx.day;
    }

    /// What the homes here would give for everything that somebody could make, or bring, and that
    /// they cannot have or cannot use (`Shelf::wish`). Nobody dreams of what nobody knows how to
    /// make: that has no cost here.
    fn wish_for(&self, ctx: &Ctx, groups: &[Group]) -> Vec<WishLine> {
        let goods = 0..ctx.kit.goods.len();
        let mut out: Vec<WishLine> = goods
            .filter(|h| self.shelf.offers[*h].sure <= 0.0 && (ctx.kit.goods[*h].cure.is_some() || !ctx.kit.goods[*h].serves.is_empty()))
            .filter(|h| cost::to_have(&ctx.look, self.id, ctx.kit.goods[*h].good).is_some())
            .filter_map(|h| if ctx.kit.goods[h].cure.is_some() { cures::wish(ctx, groups, h) } else { self.shelf.wish(ctx, groups, h) })
            .collect();
        out.sort_by_key(|w| w.good);
        out
    }

    /// Which share of what is spent here goes to which want, and what a living costs by it. What people
    /// would buy and cannot have is not spent.
    fn parts_of_the_purse(&mut self, ctx: &Ctx, groups: &[Group]) {
        let spent: Vec<f64> = self
            .shelf
            .aisles
            .iter()
            .enumerate()
            .map(|(w, a)| groups.iter().map(|g| g.sums.wants[w].plan as f64).sum::<f64>() * a.more * if Some(w) == ctx.kit.room { 1.0 } else { a.units.min(1.0) })
            .collect();
        let all: f64 = spent.iter().sum();
        if all > 0.0 {
            for (a, s) in self.shelf.aisles.iter_mut().zip(&spent) {
                a.part += (s / all - a.part) / 4.0;
            }
        }
        let now: Vec<(f64, f64)> = self.shelf.aisles.iter().map(|a| (a.more, a.part)).collect();
        self.living.week(ctx.day, self.shelf.bare, &now);
    }

    /// The town's own lines: for the board, and for people elsewhere.
    fn add_up(&mut self, ctx: &Ctx, groups: &[Group], out: &mut Out) {
        let mut ages = [[0u32; 2]; 20];
        let mut lives = [0.0f32; board::LIVINGS.len()];
        let (mut heads, mut hungry, mut grown, mut schooled, mut life) = (0.0, 0u32, 0.0, 0.0, 0.0);
        let (mut wages, mut hers) = (0.0, 0.0);
        let (mut coin, mut asks) = (0.0, 0.0);
        let mut worked = [0.0f64; 2];
        for g in groups.iter() {
            let mut add = |born: i16, n: [u32; 2]| {
                let step = step_of(ctx.day, born);
                ages[step][WOMEN] += n[WOMEN];
                ages[step][MEN] += n[MEN];
            };
            g.grown.iter().for_each(|c| add(c.born, c.n));
            g.kids.iter().for_each(|k| add(k.born, k.n));
            let (n, ups) = (g.heads(), g.grown_ups() as f64);
            heads += n as f64;
            for (all, one) in worked.iter_mut().zip(g.works(ctx.look.books)) { *all += one; }
            lives[g.kind.lives as usize] += n as f32;
            life += g.means.life as f64 * n as f64;
            grown += ups;
            let (paid, a) = (g.sums.income[0].max(0.0) as f64, &g.sums.able);
            wages += paid;
            if a.own + a.other > 0.0 { hers += paid * ((a.own * a.her_part_own + a.other * a.her_part) / (a.own + a.other)) as f64; }
            // Four years at school make somebody who reads; most of it is learnt in two.
            schooled += maths::ease(0.0, 4.0, g.means.school as f64) * ups;
            if g.means.hungry_months > 0.0 {
                hungry += n;
            }
            // The bold put in more than others who have as much.
            let theirs = g.sums.last_coin.to_f64().max(0.0) * g.temper.bold;
            coin += theirs;
            asks += theirs * judging::asks(g.temper.patience(), g.fears(ctx.look.givens, ctx.day, judging::On::Share));
        }
        let board = ctx.look.board;
        let town = &board.towns[self.id];
        let life = if heads > 0.0 { life / heads } else { 0.0 };
        let [students, away] = studies::counted(ctx, self.id);
        let mean = {
            let (sum, n) = ctx.faces.iter().filter(|f| f.alive).fold((0.0, 0.0), |(s, n), f| (s + f.life * f.people, n + f.people));
            if n > 0.0 && sum > 0.0 { sum / n } else { life }
        };
        let common = ctx.kit.common.map_or(0.0, |t| self.trades[t.index()].hour);
        self.counted.mark(ctx.day);
        let month = self.counted.month.map(|n| n as f32);
        let [born, died, came, left, from_sea, to_sea] = std::array::from_fn(|n| ByMonth::of(month[n]));
        let year = self.counted.in_a_year(ctx.day);
        let homes = couples::told(ctx, self, groups);
        // Of those who have rooms, the part of them that is of one kind, by heads.
        let beside = |of: fn(&Group) -> f32| {
            let all: f32 = groups.iter().map(|g| g.heads() as f32 - g.sums.roofs.out).sum();
            groups.iter().filter(|g| g.sums.rooms > 0.0).map(|g| (g.heads() as f32 - g.sums.roofs.out) * (of(g) / g.sums.rooms).min(1.0)).sum::<f32>() / all.max(1.0)
        };
        self.line = LivingLine {
            bound: crate::shop::who_is_bound(ctx, self, groups),
            keep: ByYear::of(crate::shop::keep(ctx, self, groups)).kept(),
            year: self.custom,
            works: cost::year(&ctx.look, self.id),
            born,
            died,
            came,
            left,
            from_sea,
            in_a_year: std::array::from_fn(|n| ByYear::of(year[n])),
            dead_of: std::array::from_fn(|n| ByYear::of(year[TURNS + n])),
            in_streets: [year[STREETS], year[STREETS + 1]].map(ByYear::of),
            homes,
            to_sea,
            ages,
            lives_to: dying::lives_to(ctx, self.risk) as f32,
            real_wage: self.living.buys(common * self.times.day_hours * cost::WORK_DAYS, 1.0).unwrap_or(0.0) as f32,
            hers: if wages > 0.0 { (hers / wages) as f32 } else { 0.0 },
            her_pay: crate::hours::let_do(ctx, self, 30.0) as f32,
            good_life: if mean > 0.0 { (life / mean) as f32 } else { 1.0 },
            hungry,
            roofless: groups.iter().map(|g| g.sums.roofs.out).sum::<f32>().round() as u32,
            own_roof: beside(|g| g.sums.roofs.rooms()),
            on_farms: beside(|g| g.sums.roofs.farm[0]),
            partners_ask: if coin > 0.0 { (asks / coin) as f32 } else { 0.0 },
            schooled: if grown > 0.0 { (schooled / grown) as f32 } else { 0.0 },
            students,
            away,
            moved_to: {
                self.went_to.retain(|(_, n)| *n >= 0.5);
                self.went_to.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
                self.went_to.iter().map(|&(t, n)| (t, ByMonth::of(n).kept())).collect()
            },
            kin: crate::news::kin(self),
            lives,
            on_the_land: if worked[0] > 0.0 { (worked[1] / worked[0]) as f32 } else { 0.0 },
            news: self.told.week(ctx, groups, &lives),
            goes_to: crate::journeys::told(self, groups),
            about: about::of(ctx, self, groups, &ages),
            joined: joined(ctx, groups),
            lived: crate::stores::tell(ctx, groups),
            larder: crate::stores::larder(ctx, self, groups),
        };
        self.kin.retain(|(_, n)| *n >= 1.0);
        self.roots.retain(|(_, n)| *n >= 1.0);
        let room = self.shelf.rent.a_year().0;
        let least_room: f64 = ctx.kit.room.map_or(0.0, |r| self.shelf.least_costs(ctx.kit, r));
        self.face = Face {
            alive: town.gone.is_none(),
            harbour: town.harbour,
            people: heads,
            pay: self.trades.iter().map(|t| t.pay).collect(),
            hour: self.trades.iter().map(|t| if t.seen { t.hour } else { 0.0 }).collect(),
            short: self.trades.iter().map(|t| t.short).collect(),
            land: self.land.hour * self.land.place * working::year(self),
            bare: (self.shelf.bare - least_room).max(0.0),
            room,
            more: self.shelf.aisles.iter().map(|a| a.more).collect(),
            builds: crate::roofs::by_hand(ctx, self),
            empty: if town.rooms > 0 { town.rooms_empty as f64 / town.rooms as f64 } else { 0.0 },
            empties: {
                let of = |all: u32, empty: u32| if all > 0 { empty as f64 / all as f64 } else { 0.0 };
                [of(town.rooms.saturating_sub(town.lane_rooms), town.rooms_empty.saturating_sub(town.lane_rooms_empty)), of(town.lane_rooms, town.lane_rooms_empty)]
            },
            rooms: self.shelf.rents.map(|r| r.a_year().0),
            hungry: if heads > 0.0 { hungry as f64 / heads } else { 0.0 },
            life,
            fever: self.fevers.iter().map(|f| f.now).fold(0.0, f64::max),
            fevers: self.fevers.clone(),
            kept: self.kept,
        };
        sickness::hunger_news(ctx, self, groups, out);
        let came = month[Turn::ByRoad as usize] as f64;
        if came > 20.0_f64.max(ctx.given(&ROAD_TOLD) * heads) && self.road_told.is_none_or(|d| ctx.day - d > calendar::DAYS_IN_YEAR) {
            self.road_told = Some(ctx.day);
            out.tray.tell(crate::telling::on_the_road(ctx, self.id, came));
        }
    }

    /// Pounds a year for what the barest living bought when this was first reckoned, whatever
    /// the cheapest loaf costs this week.
    pub fn plain_living(&self) -> f64 {
        self.living.cost().unwrap_or(self.shelf.bare)
    }

    /// Pounds a year for the least of everything but a room, for so many grown people.
    pub fn bare_goods(&self, ctx: &Ctx) -> f64 {
        let room = ctx.kit.room.map_or(0.0, |r| self.shelf.least_costs(ctx.kit, r));
        (self.shelf.bare - room).max(0.0)
    }
}

/// The share of all homes that are joined to the pipe or the wire of each good that needs one.
fn joined(ctx: &Ctx, groups: &[Group]) -> Vec<(GoodId, f32)> {
    let homes: f64 = groups.iter().map(|g| g.hearths()).sum::<f64>().max(1.0);
    let of = |(n, gate): (usize, &crate::kit::Gate)| match gate {
        crate::kit::Gate::Joined(h) => {
            let there = groups.iter().map(|g| g.hearths() * g.habits.gates[n] as f64).sum::<f64>() / homes;
            (there > 0.0).then_some((ctx.kit.goods[*h as usize].good, there as f32))
        }
        crate::kit::Gate::Own(_) => None,
    };
    ctx.kit.gates.iter().enumerate().filter_map(of).collect()
}
