//! Who hears whom, how much and how late (design page 22).
//!
//! Nobody in the region knows everything. People know what goes on in their own town, and hear of the
//! others from somebody: a carter, a cousin, a letter, a paper, a wire. `knowing` reckons once a month for
//! each town, and for each way of living in it, from whom it hears; this is the page it writes that on.
//! Whatever is told from town to town goes by it, and nobody keeps a rule of his own.
//!
//! **How to ask.** There are two answers for each pair, how much and how late.
//!
//! * For something that happened on a day (a find, a works begun, a town gone hungry) ask whether they
//!   have heard of it: [`Board::has_heard`].
//! * For a price ask the line as it was when the news left: [`Board::ware_heard`].
//! * For any other figure that somebody keeps by town, or by town and way of living, ask how old the news
//!   is ([`Board::heard_until`]) and look up what the figure was on that day; whoever has it has to
//!   keep it for so long ([`Stood`]).
//! * For a mood, or anything else of which people have a mean of what they hear, ask [`Board::on_the_mean`]: it
//!   goes through everybody they hear, their own town and their own kind most, and weighs what each of them
//!   says. It is a mean and not a sum, so what goes from town to town gets fainter by itself.
//!
//! * For what somebody expects of a thing that he has not lived through himself, how often bread is short or how much of a pound is
//!   lost on a loan, ask [`Board::first_short`] and [`Board::first_lost`]. They answer with what those have been through whom he
//!   hears ([`Telling`]), weighed against what the old people say; his own life he weighs beside that himself.
//! * For how far the sums of founders come out, ask [`Board::hopes`].
//!
//! **Nobody forgets what he has heard.** When a way is cut or the ice comes news takes longer from that day, or does not come
//! at all, and what was heard before stays known: it only grows older ([`HearLine::knew`]).
//!
//! **Attention is one whole.** The shares of all whom somebody hears, his own town among them, come to 1. Who hears
//! more from afar hears less from next door.

use crate::pages::{Board, LIVINGS, LivesOn, WareLine};
use crate::today::Today;
use base::*;
use judging::{Heard, Lacks, Lived, Of, On, Risked, Short, Told};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// How news comes from a town.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum By {
    /// People who go to and fro.
    #[default]
    Road,
    /// Carters and merchants, with the goods.
    Trade,
    /// Those who came from there to stay.
    Movers,
    /// Something that somebody bought and that was carried there: a letter, a newspaper.
    Told(GoodId),
    /// The same by a wire or through the air.
    Wire(GoodId),
    /// Nobody brings it all the way: it is told on from town to town.
    Passed,
}

/// A town of which another hears.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Ear {
    pub town: TownId,
    /// What brings most of the talk of it; and what brings the first news to those who trade.
    pub by: By,
    pub first: By,
    /// How much talk of it there is among all who live here together. One is as much as there is of a market town of
    /// ten thousand next door by the road alone, twice.
    pub talk: f32,
    /// By way of living: of all that somebody hears, the share that comes from there; and how many days old
    /// it is when it comes, by whichever way it comes first.
    pub share: [f32; LIVINGS.len()],
    pub days: [f32; LIVINGS.len()],
}

/// Of whom a town hears.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct HearLine {
    /// When it was reckoned. None: it is a new town, and nobody has yet.
    pub day: Option<Day>,
    /// Those it hears most of, the most first. The rest it hears of through the ones between.
    pub from: Vec<Ear>,
    /// The day on which the first news came in by a wire, from somebody one knows.
    pub wired: Option<Day>,
    /// How many times as fast word gets about here, from one to another, as in the country of 1750.
    pub word: f32,
    /// By town, those that are no more among them, and by way of living: the day up to which things there were known here when
    /// this was reckoned. News may take longer now than it did, but nobody forgets.
    pub knew: Vec<[Day; LIVINGS.len()]>,
}

/// Nothing has ever been heard from there.
pub const NEVER: Day = Day(i32::MIN);

impl HearLine {
    fn knew(&self, there: TownId, lives: LivesOn) -> Option<Day> { self.knew.get(there.index()).map(|k| k[lives as usize]).filter(|d| *d != NEVER) }
    pub fn ear(&self, there: TownId) -> Option<&Ear> { self.from.iter().find(|e| e.town == there) }
    /// Of all that somebody of this living hears, the share that comes from his own town.
    pub fn at_home(&self, lives: LivesOn) -> f64 { 1.0 - self.from.iter().map(|e| e.share[lives as usize] as f64).sum::<f64>() }
}

/// What a town's market said of a ware on a day, as it is told elsewhere.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Quote {
    price: f32,
    going: f32,
    told: f32,
    slow: f32,
    long: f32,
    next: f32,
    turned_away: f32,
    short_at: f32,
    sold: f32,
    short: f32,
    unmet: f32,
    offered: f32,
    went: f32,
    used: f32,
    /// What merchants carried off or would have: whoever hears of a want from afar has to know that it is somebody else who means to bring it on.
    carried: f32,
    to_carry: f32,
    to_keep: f32,
    /// What went to those who use it themselves, what it is worth to them and what it can bring there at the most.
    to_use: f32,
    worth: f32,
    fetches: f32,
    raw: bool,
}

impl Quote {
    fn of(l: &WareLine) -> Quote {
        let p = |p: Option<Price>| p.map_or(0.0, |p| p.to_f64() as f32);
        let a = |a: ByMonth<Amount>| a.0.to_f64() as f32;
        Quote {
            price: p(l.price),
            going: p(l.going),
            told: p(l.told),
            slow: p(l.slow),
            long: p(l.long),
            next: p(l.next),
            turned_away: p(l.turned_away),
            short_at: p(l.short_at),
            sold: a(l.sold),
            short: a(l.short),
            unmet: a(l.unmet),
            offered: a(l.offered),
            went: a(l.went),
            used: a(l.used),
            carried: a(l.carried),
            to_carry: a(l.to_carry),
            to_keep: a(l.to_keep),
            to_use: a(l.to_use),
            worth: p(l.worth),
            fetches: p(l.fetches),
            raw: l.raw,
        }
    }
    fn is_empty(&self) -> bool { *self == Quote { raw: self.raw, ..Quote::default() } }
    /// The line as they have it: what nobody tells of (what lies in the stores, last year's price) is not there.
    fn line(&self, day: Day) -> WareLine {
        let p = |x: f32| (x > 0.0).then(|| Price::from_f64(x as f64));
        let a = |x: f32| ByMonth::of(x).kept();
        WareLine {
            price: p(self.price),
            going: p(self.going),
            told: p(self.told),
            slow: p(self.slow),
            long: p(self.long),
            next: p(self.next),
            turned_away: p(self.turned_away),
            short_at: p(self.short_at),
            sold: a(self.sold),
            short: a(self.short),
            unmet: a(self.unmet),
            offered: a(self.offered),
            went: a(self.went),
            used: a(self.used),
            carried: a(self.carried),
            to_carry: a(self.to_carry),
            to_keep: a(self.to_keep),
            to_use: a(self.to_use),
            worth: p(self.worth),
            fetches: p(self.fetches),
            raw: self.raw,
            met: day,
            ..WareLine::default()
        }
    }
}

/// Everything that met its buyers in one town on one day.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Sheet { pub day: Day, pub wares: Vec<(WareId, Quote)> }

/// A figure as it stood on some days, the newest last: for whoever is told of it later.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Stood<T>(Vec<(Day, Arc<T>)>);

impl<T> Default for Stood<T> { fn default() -> Self { Stood(Vec::new()) } }

impl<T> Stood<T> {
    pub fn write(&mut self, day: Day, now: T) { self.0.push((day, Arc::new(now))); }
    /// Forgets what is older than anybody can still be told of, but for the last that stood before that.
    pub fn forget_before(&mut self, day: Day) {
        let old = self.0.partition_point(|x| x.0 <= day);
        if old > 1 { self.0.drain(..old - 1); }
    }
    /// How it stood on a day. What stood on the first day of the game had stood so for long before it
    /// (`began`). None: it was not there yet.
    pub fn on(&self, day: Day, began: Day) -> Option<&T> {
        match self.0.partition_point(|x| x.0 <= day) {
            0 => self.0.first().filter(|x| x.0 <= began).map(|x| &*x.1),
            n => Some(&*self.0[n - 1].1),
        }
    }
    pub fn is_empty(&self) -> bool { self.0.is_empty() }
}

/// What one hears from a town of a thing running short.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tale {
    pub town: TownId,
    /// Of all that he hears, how much comes from there.
    pub share: f64,
    /// The mean for one of them: years for which they had an eye on it, weeks for which it was short, and weeks and beginning of the worst
    /// of it.
    pub years: f64,
    pub weeks: f64,
    pub worst: f64,
    pub since: Day,
}

impl Tale {
    /// Weeks in a year for which it was short, over all the years that they tell of. `weeks` is the sum of those years, and grows with them.
    pub fn a_year(&self) -> f64 { if self.years > 0.0 { self.weeks / self.years } else { 0.0 } }
}

/// What the people of a town tell of what they have been through ([`judging::Told`]), once a week.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Telling {
    /// By way of living, a mean for one of them: what ran short at home, and what they lost of what they had out. What banks,
    /// firms and whoever sells on trust have lost those tell who live on business.
    pub lives: [Told; LIVINGS.len()],
    /// All of them in one voice, each as many as they are.
    pub all: Told,
    /// What the town's market lacked, good by good, and how often a works here had no coin. Everybody in trade tells it to
    /// everybody who asks.
    pub trade: Told,
}

/// What people have heard in a town, of their own and of the others, by the same two.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct HasHeard {
    pub lives: [Heard; LIVINGS.len()],
    pub trade: Heard,
    /// By how much more than the plain sums of its founder a works brings, whatever it makes, as a part of its price, in the eyes of whoever lives here on
    /// business and has none of his own.
    pub hope: f32,
}

/// Who tells others what he has been through. Everybody does. The others are for a history to be laid beside that one, and
/// nobody sets them in a game: people hear only their own town, or nobody, or everything but what came of works.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Talk { #[default] ToAll, AtHome, ToNobody, NotOfWorks }

/// The page itself.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Hearing {
    /// The first evening of the game. What stood then everybody has heard of long ago.
    pub began: Option<Day>,
    /// By `knowing`, each town on a day of its own every month.
    pub towns: Table<TownId, HearLine>,
    /// Of what somebody hears, the part that comes from those who live as he does, however few they are.
    pub own_kind: f32,
    /// What each market said on each of the last days, the newest last, for as long as somebody somewhere may
    /// still be told of it. By the world.
    pub sheets: Table<TownId, Vec<Arc<Sheet>>>,
    /// What the people of each town tell, as it stood on each of the last weeks, and what has been heard there. By `knowing`, each
    /// town on a day of its own every week.
    pub told: Table<TownId, Stood<Telling>>,
    pub heard: Table<TownId, HasHeard>,
    pub talk: Talk,
}

impl Hearing {
    /// While the first day is still being laid out nothing is news.
    pub fn began(&self) -> Day { self.began.unwrap_or(Day(i32::MAX)) }

    /// The oldest news that still comes to anybody, in days. Whoever asks while no board is being written asks [`Board::oldest_news`].
    pub fn oldest(&self) -> f64 { self.towns.rows().iter().flat_map(|l| &l.from).flat_map(|e| e.days).filter(|d| d.is_finite()).fold(0.0f32, f32::max) as f64 }

    /// Writes down what was asked and paid today, for whoever is told of it later.
    pub fn note(&mut self, day: Day, wares: &Cross<TownId, WareId, WareLine>) {
        let began = *self.began.get_or_insert(day);
        let had = self.sheets.len();
        self.sheets.grow_to(wares.rows(), Vec::new());
        // One more week, since each ware meets on one day of it.
        let until = day - (self.oldest().ceil() as i32 + 8);
        for t in (0..wares.rows()).map(TownId::new) {
            let here = &mut self.sheets[t];
            // The first day has several evenings.
            if day == began { here.clear(); }
            // A town that is new says all at once what it goes by.
            let new = day == began || t.index() >= had;
            let met = wares.row(t).iter().enumerate().filter(|(_, l)| l.met == day || new);
            let wares: Vec<(WareId, Quote)> = met.map(|(w, l)| (WareId::new(w), Quote::of(l))).filter(|q| !q.1.is_empty()).collect();
            if !wares.is_empty() || new { here.push(Arc::new(Sheet { day, wares })); }
            // The first of all stays until everything on it is too old: it holds every ware.
            let old = here.partition_point(|s| s.day < until);
            if old > 0 { here.drain(..old); }
        }
    }

    /// What was said of a ware in a town at its last market up to a day. `meets` is the day of the week on which it is held.
    /// Where it was not there then it is not sold any more.
    fn quote(&self, town: TownId, ware: WareId, until: Day, meets: Option<u8>) -> WareLine {
        let Some(sheets) = self.sheets.get(town).filter(|s| !s.is_empty()) else { return WareLine::default() };
        let find = |s: &Sheet| s.wares.binary_search_by_key(&ware, |w| w.0).ok().map(|n| s.wares[n].1.line(s.day));
        // The first sheet of an old town has everything on it, and stands for the years before.
        let old = |day: Day| (day <= self.began() && sheets[0].day <= self.began()).then(|| find(&sheets[0])).flatten().unwrap_or_default();
        if let Some(meets) = meets {
            let day = until - (until.of_week() - meets as i32).rem_euclid(7);
            if day <= self.began() { return old(day); }
            return sheets.binary_search_by_key(&day, |s| s.day).ok().and_then(|n| find(&sheets[n])).unwrap_or_default();
        }
        // Nobody has written down the weekday: one day after another, back through the week.
        let to = sheets.partition_point(|s| s.day <= until);
        if to == 0 { return old(until); }
        sheets[..to].iter().rev().take_while(|s| until - s.day < 7 || s.day <= self.began()).find_map(|s| find(s)).unwrap_or_default()
    }
}

/// What it takes to answer how late news comes: for whoever asks it while the board is being written. Everybody else asks the board.
#[derive(Clone, Copy)]
pub struct Hears<'a> {
    /// The night, and how many towns there are.
    pub day: Day,
    pub towns: usize,
    pub hearing: &'a Hearing,
    pub today: &'a Today,
}

impl Hears<'_> {
    /// The last day of which somebody of this living knows here how things stood there. Of his own town he
    /// knows last night. None where nobody has ever heard of it.
    pub fn heard_until(&self, here: TownId, lives: LivesOn, there: TownId) -> Option<Day> {
        let comes = self.news_takes(here, lives, there).map(|days| self.day - days.round() as i32);
        // None is less than any day.
        comes.max(self.hearing.towns.get(here).and_then(|l| l.knew(there, lives)))
    }
    /// The same of a town from which no letters may come: then people hear with the carts that go by way of others, `days` after it was so.
    pub fn told_until(&self, here: TownId, lives: LivesOn, there: TownId, days: f64) -> Day { self.heard_until(here, lives, there).unwrap_or_else(|| self.day - days.max(0.0).ceil() as i32) }
    /// A ware as it stood in a town at its last market up to a day.
    pub fn ware_as_of(&self, there: TownId, ware: WareId, until: Day) -> WareLine {
        let meets = self.today.weekdays.get(there.index()).and_then(|t| t.get(ware.index())).copied();
        self.hearing.quote(there, ware, until, meets)
    }
}

impl Board {
    pub fn hears(&self) -> Hears<'_> { Hears { day: self.day, towns: self.towns.len(), hearing: &self.hearing, today: &self.today } }

    /// The last day of which somebody of this living knows here how things stood there ([`Hears::heard_until`]).
    pub fn heard_until(&self, here: TownId, lives: LivesOn, there: TownId) -> Option<Day> { self.hears().heard_until(here, lives, there) }

    /// Has somebody of this living heard here of what happened there on that day? What is older than the game
    /// everybody has.
    pub fn has_heard(&self, here: TownId, lives: LivesOn, there: TownId, on: Day) -> bool { on <= self.hearing.began() || on <= self.knows_until(here, lives, there) }

    /// The day up to which he has heard of whatever happened there, for whoever asks it of a hundred things.
    pub fn knows_until(&self, here: TownId, lives: LivesOn, there: TownId) -> Day {
        let began = self.hearing.began();
        self.heard_until(here, lives, there).map_or(began, |d| d.max(began))
    }

    /// A ware in another town as somebody of this living has heard of it here: the last market of which news has
    /// come. In his own town he sees the board itself.
    pub fn ware_heard(&self, here: TownId, lives: LivesOn, there: TownId, ware: WareId) -> WareLine {
        if here == there {
            return if here.index() < self.wares.rows() && ware.index() < self.wares.columns() { self.wares[(here, ware)] } else { WareLine::default() };
        }
        self.heard_until(here, lives, there).map_or(WareLine::default(), |day| self.hears().ware_as_of(there, ware, day))
    }

    /// Is a bed of ore known to somebody of this living here? The rush begins next door.
    pub fn has_heard_of_bed(&self, here: TownId, lives: LivesOn, bed: BedId) -> bool {
        let Some(l) = self.lodes.get(bed) else { return false };
        l.found.is_some_and(|on| l.by.is_none_or(|by| self.has_heard(here, lives, by, on)))
    }

    /// The mean of some figure among everybody whom somebody of this living hears, as he hears it: his own town
    /// among them, and his own kind more than others. `says` is asked for a town, a way of living and the last
    /// day of which news has come from there, and answers with the figure as it stood then; None where there is
    /// none, and the others count for more. It is a mean, so nothing grows by being passed on.
    pub fn on_the_mean(&self, here: TownId, lives: LivesOn, says: impl Fn(TownId, LivesOn, Day) -> Option<f64>) -> Option<f64> {
        let line = self.hearing.towns.get(here)?;
        let (mut sum, mut all) = (0.0, 0.0);
        let mut hear = |town: TownId, share: f64, day: Day| {
            for (n, of_them) in self.kinds_heard(town, lives).into_iter().enumerate() {
                if of_them <= 0.0 { continue; }
                if let Some(x) = says(town, LIVINGS[n], day) {
                    sum += share * of_them * x;
                    all += share * of_them;
                }
            }
        };
        hear(here, line.at_home(lives), self.day);
        for e in &line.from {
            if !e.days[lives as usize].is_finite() { continue; }
            if let Some(until) = self.heard_until(here, lives, e.town) { hear(e.town, e.share[lives as usize] as f64, until); }
        }
        (all > 0.0).then(|| sum / all)
    }

    /// What those have been through whom people here hear, each as it was when the news left. As far as somebody is heard his years
    /// count. Where somebody has nothing to say of a thing nobody else counts for more for that: a word of a crash two towns
    /// off is no louder because nobody here has ever lent a pound.
    pub fn hears_today(&self, givens: &Givens, here: TownId) -> HasHeard {
        let mut out = HasHeard::default();
        let Some(line) = self.hearing.towns.get(here).filter(|_| self.hearing.talk != Talk::ToNobody) else { return out };
        let began = self.hearing.began();
        let mut of_town = |town: TownId, lives: LivesOn, share: f64, until: Day| {
            let Some(told) = self.hearing.told.get(town).and_then(|t| t.on(until, began)) else { return };
            let home = town == here;
            // As in `kinds_heard`: so much from his own kind, and the rest from everybody.
            let (own, heads) = self.own_kind(town, lives);
            let (heard, kin) = (&mut out.lives[lives as usize], &told.lives[lives as usize]);
            heard.hears(givens, self.day, &told.all, share * (1.0 - own), home);
            heard.hears(givens, self.day, kin, share * own, home);
            if home { heard.is_one_of(kin, share * (own + (1.0 - own) * heads)); }
            if lives == LivesOn::Business { out.trade.hears_short(told.trade.shorts(), share, home); }
        };
        for lives in LIVINGS {
            of_town(here, lives, line.at_home(lives), self.day);
            if self.hearing.talk == Talk::AtHome { continue; }
            for e in &line.from {
                if let Some(until) = self.heard_until(here, lives, e.town) { of_town(e.town, lives, e.share[lives as usize] as f64, until); }
            }
        }
        if self.hearing.talk == Talk::NotOfWorks { out.lives.iter_mut().for_each(Heard::forgets_works); }
        out.hope = out.lives[LivesOn::Business as usize].hopes(givens, self.day, Key::default(), &Lived::default(), 0.0) as f32;
        out
    }

    /// How often a thing runs short, for how long and at what price, as somebody here believes it who has seen of it only what stands
    /// in `own`. `who` is how he lives, for whatever is short at home; None for a works, a merchant or a farm, and for any stuff that is worked
    /// up. `say` is what the old people say. His own life is not in the answer: that he weighs beside it ([`judging::Short::expects`]).
    pub fn first_short(&self, givens: &Givens, here: TownId, who: Option<LivesOn>, of: Of, say: &Lacks, own: Option<&Short>) -> Lacks {
        let Some(heard) = self.hearing.heard.get(here) else { return *say };
        match who { Some(lives) => &heard.lives[lives as usize], None => &heard.trade }.short(givens, of, say, own)
    }

    /// The same if nobody had told him of any town but his own: what is over that he has from elsewhere.
    pub fn first_short_at_home(&self, givens: &Givens, here: TownId, lives: LivesOn, of: Of, say: &Lacks, own: Option<&Short>) -> Lacks {
        self.hearing.heard.get(here).map_or(*say, |heard| heard.lives[lives as usize].short_at_home(givens, of, say, own))
    }

    /// The same with his own life in it, for a works, a merchant or a farm: how often they reckon to run short of some stuff, or of coin.
    pub fn reckons_in_trade(&self, givens: &Givens, here: TownId, of: Of, own: &Short) -> Lacks {
        let any = Lacks::of_anything(givens);
        // What is to be had for coin is not dearer because there is none in the purse.
        let say = if of == Of::Coin { Lacks { dear: 1.0, ..any } } else { any };
        own.expects(givens, &self.first_short(givens, here, None, of, &say, Some(own)))
    }

    /// Of a pound that is out for a year in this way, what somebody of this living believes here to be lost, before he has lost any himself;
    /// `mine` is what he has been through, so that nobody frightens himself twice.
    pub fn first_lost(&self, givens: &Givens, here: TownId, lives: LivesOn, on: On, say: f64, mine: Risked) -> f64 {
        self.hearing.heard.get(here).map_or(say, |h| h.lives[lives as usize].lost(givens, self.day, on, say, mine))
    }

    /// By how much more than the plain sums say a thing of this kind will bring, as a part of its price, or by how much less, as somebody of this
    /// living believes it here: by what came of the works of others, and by what he has seen of his own (`mine`), who owns so much (`had`).
    pub fn hopes(&self, givens: &Givens, here: TownId, lives: LivesOn, kind: Key, mine: &Lived, had: f64) -> f64 {
        let nothing = Heard::default();
        self.hearing.heard.get(here).map_or(&nothing, |h| &h.lives[lives as usize]).hopes(givens, self.day, kind, mine, had)
    }

    /// What is told here of a thing running short to somebody of this living: by each town of which he hears, his own first, and as it was
    /// when the news left. `who` as in [`Board::first_short`].
    pub fn tales(&self, here: TownId, who: Option<LivesOn>, of: Of) -> Vec<Tale> {
        let Some(line) = self.hearing.towns.get(here).filter(|_| self.hearing.talk != Talk::ToNobody) else { return Vec::new() };
        let (lives, began) = (who.unwrap_or(LivesOn::Business), self.hearing.began());
        let far = line.from.iter().filter(|_| self.hearing.talk != Talk::AtHome).filter_map(|e| Some((e.town, e.share[lives as usize] as f64, self.heard_until(here, lives, e.town)?)));
        let tale = |(town, share, until): (TownId, f64, Day)| {
            let told = self.hearing.told.get(town)?.on(until, began)?;
            let kinds = self.kinds_heard(town, lives);
            let all: Vec<(f64, &Short)> = match who {
                Some(_) => LIVINGS.iter().filter_map(|l| Some((kinds[*l as usize], told.lives[*l as usize].short_of(of)?))).filter(|t| t.0 > 0.0).collect(),
                None => told.trade.short_of(of).map(|s| (1.0, s)).into_iter().collect(),
            };
            let of_all = |f: &dyn Fn(&Short) -> f64| all.iter().map(|(part, s)| part * f(s)).sum::<f64>();
            let worst = all.iter().max_by(|a, b| (a.0 * a.1.worst()).total_cmp(&(b.0 * b.1.worst())))?.1;
            Some(Tale { town, share, years: of_all(&|s| s.seen()[0]), weeks: of_all(&|s| s.seen()[2]), worst: worst.worst(), since: worst.began()? })
        };
        std::iter::once((here, line.at_home(lives), self.day)).chain(far).filter_map(tale).collect()
    }

    /// Whose tale makes somebody fear most for a thing, his own town among them: where, and since when it was short there for longest. Of those who
    /// have had it worse than the old people say, and speak of a month without at the least. None where nobody does.
    pub fn whose_fear(&self, here: TownId, who: Option<LivesOn>, of: Of, say: &Lacks) -> Option<(TownId, Day)> {
        let more = |t: &Tale| t.share * (t.weeks - t.years * say.a_year());
        self.tales(here, who, of).into_iter().filter(|t| more(t) > 0.0 && t.worst >= 4.0).max_by(|a, b| more(a).total_cmp(&more(b)).then(b.town.cmp(&a.town))).map(|t| (t.town, t.since))
    }

    /// Of what somebody hears from the people of a town, the part that comes from each way of living there: so much
    /// from his own kind ([`Hearing::own_kind`]) and the rest from everybody, as many as they are.
    pub fn kinds_heard(&self, town: TownId, lives: LivesOn) -> [f64; LIVINGS.len()] {
        let heads = self.living.get(town).map_or([0.0; LIVINGS.len()], |l| l.lives.map(f64::from));
        let all: f64 = heads.iter().sum();
        if all <= 0.0 { return [0.0; LIVINGS.len()]; }
        let own = if heads[lives as usize] > 0.0 { self.hearing.own_kind as f64 } else { 0.0 };
        std::array::from_fn(|n| (1.0 - own) * heads[n] / all + if n == lives as usize { own } else { 0.0 })
    }

    /// Of what somebody hears from a town, the part that he has from his own kind alone, and how many of its people they are.
    fn own_kind(&self, town: TownId, lives: LivesOn) -> (f64, f64) {
        let Some(l) = self.living.get(town) else { return (0.0, 0.0) };
        let (all, his) = (l.lives.iter().map(|n| *n as f64).sum::<f64>(), l.lives[lives as usize] as f64);
        if all > 0.0 && his > 0.0 { (self.hearing.own_kind as f64, his / all) } else { (0.0, 0.0) }
    }

    /// Of all that the people of a town hear, all of them together, the share that comes from other towns.
    pub fn hears_of_others(&self, town: TownId) -> f64 {
        let (Some(line), Some(living)) = (self.hearing.towns.get(town), self.living.get(town)) else { return 0.0 };
        let (all, far) = LIVINGS.iter().fold((0.0, 0.0), |(all, far), l| {
            let n = living.lives[*l as usize] as f64;
            (all + n, far + n * (1.0 - line.at_home(*l)))
        });
        if all > 0.0 { far / all } else { 0.0 }
    }

    /// How many times as fast word gets about in a town as in the country of 1750.
    pub fn word(&self, town: Option<TownId>) -> f64 { town.and_then(|t| self.hearing.towns.get(t)).map_or(1.0, |l| l.word as f64).max(1.0) }
}
