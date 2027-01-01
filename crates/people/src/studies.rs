//! Going away to study (design pages 9 and 13).
//!
//! A learned trade asks for some years at a university (`study_years` in
//! `facts/people/trades.toml`). A university stands in one town and draws young people from all of
//! them. Whoever goes lives there: they rent rooms, eat, and pay for their place, on what comes
//! from home and what the law adds to it. After their years they are engineers, doctors, chemists,
//! and take a place where one pays, which is often the town where they studied and seldom the one
//! they came from.
//!
//! **Where there is no university within their means** the same is learnt beside somebody who does
//! it, as surgeons and millwrights were, only where there is such work, and it takes twice as long
//! ([`crate::learning`]). So no land is without a doctor for want of a university; it has fewer of
//! them, and they come late.
//!
//! Students are a group of people like any other ([`LivesOn::Study`]), one for each ten years of
//! birth in a town, whatever they study. Who of them came from which family, for what and since
//! when is kept beside it ([`Study`]), because it is the family that pays, week by week. What the law
//! promises on top comes by the month, and seldom all of it: while it has not come the family sends that
//! too. If the family falls into want, or he himself has too little to eat there, he comes home without his trade.
//!
//! **Where there are fewer places than students, whoever came first has one.** If a few teachers
//! were shared out among everybody, all of them would learn a little and nobody would ever finish.
//! So the others wait, and while anybody waits nobody else sets out for that town. The council sees
//! in the market how many asked in vain, and looks for more teachers. Somebody who has had
//! none for a year goes home.

use crate::given::*;
use crate::group::{Cell, Group, Kind, MEN, WAGES, WOMEN, decade};
use crate::kit::{Kit, STUDY};
use crate::passing::{Pass, PassWhy};
use crate::town::{Ctx, Face};
use crate::{People, TAG_KIN};
use base::*;
use board::{Happening, LivesOn, Look, Thing, Tray, What};
use books::{BookAct, Why};
use serde::{Deserialize, Serialize};

/// A town where one can study, and what that costs somebody from elsewhere.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct University {
    pub town: TownId,
    /// Pounds for a place for a year, and for living there.
    pub fees: f64,
    pub living: f64,
    /// The part of the living that the law pays.
    pub grant: f64,
    /// How many there have no place yet.
    pub waiting: f64,
}

/// Some of one family who study one thing.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Study {
    pub home: GroupId,
    pub from: TownId,
    /// The group in which they live while they study.
    pub group: GroupId,
    pub at: TownId,
    pub trade: TradeId,
    pub born: i16,
    pub n: [u32; 2],
    /// Years at school before, years to study, and how many of them are behind them.
    pub school: f32,
    pub needs: f32,
    pub had: f32,
    pub since: Day,
    /// Which part of them had a place last week.
    pub place: f32,
    /// Years since they had one.
    pub waited: f32,
    /// Pounds a year that their family sends for each.
    pub each: f32,
}

impl Study {
    fn heads(&self) -> u32 { self.n[0] + self.n[1] }
}

/// Somebody who leaves home to study. Carried out when all towns have finished their day.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Going {
    pub home: GroupId,
    pub from: TownId,
    pub to: University,
    pub trade: TradeId,
    pub born: i16,
    pub n: [u32; 2],
    pub school: f32,
    pub childhood: f32,
    pub needs: f32,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Studies {
    pub universities: Vec<University>,
    pub under_way: Vec<Study>,
    /// By trade: how many study it, and of all people how many live in the region.
    pub learners: Vec<f64>,
    pub people: f64,
    /// Since when a country that has just been laid out waits for those who have long been at its universities ([`People::students_of_old`]).
    pub waits: Option<Day>,
}

/// For whoever looks before anybody could go anywhere.
pub(crate) static NOWHERE: Studies = Studies { universities: Vec::new(), under_way: Vec::new(), learners: Vec::new(), people: 0.0, waits: None };

impl Studies {
    /// Where one can study today, and for how much. A university is known by the places it offers.
    pub fn look_about(&mut self, look: &Look, kit: &Kit, faces: &[Face]) {
        self.universities.clear();
        let grant = granted(look);
        if let Some(h) = kit.schools[STUDY] {
            let ware = kit.goods[h as usize].ware;
            for (n, f) in faces.iter().enumerate().filter(|(n, f)| f.alive && f.bare > 0.0 && *n < look.board.wares.rows()) {
                let line = &look.board.wares[(TownId::new(n), ware)];
                let Some(p) = line.price.or(line.next).filter(|p| p.0 > 0) else { continue };
                let living = cost::student_lives(look, ByYear::of(f.bare), ByYear::of(f.room)).0;
                self.universities.push(University { town: TownId::new(n), fees: p.to_f64() * look.given(&SCHOOL_MONTHS), living, grant, waiting: 0.0 });
            }
        }
        self.people = faces.iter().filter(|f| f.alive).map(|f| f.people).sum();
        self.learners = vec![0.0; kit.trades.len()];
        for s in &self.under_way {
            self.learners[s.trade.index()] += s.heads() as f64;
            if let Some(u) = self.universities.iter_mut().find(|u| u.town == s.at) { u.waiting += s.heads() as f64 * (1.0 - s.place as f64); }
        }
    }
}

/// The part of a student's living that the law pays.
fn granted(look: &Look) -> f64 { look.board.effects.to(None, "law.university_paid", None).unwrap_or(0.0).clamp(0.0, 1.0) }

/// Months of study that a group of students would buy in a year.
pub(crate) fn months_wanted(look: &Look, g: &Group) -> f64 { g.grown_ups() as f64 * look.given(&SCHOOL_MONTHS) }

/// The best university for somebody of this town, and what a year there costs the family: the
/// place, a living, and two journeys. None where none can be reached, or where others wait for a
/// place already.
pub(crate) fn nearest(ctx: &Ctx, from: TownId) -> Option<(University, f64)> {
    let routes = ctx.look.board.routes.get(from);
    let journey = |to: TownId| if to == from { Some(0.0) } else { routes?.people.get(to)?.as_ref().map(|r| r.tonne) };
    let all = ctx.studies.universities.iter().filter(|u| u.waiting < 1.0).filter_map(|u| Some((*u, u.fees + u.living * (1.0 - u.grant) + 2.0 * journey(u.town)?)));
    all.min_by(|a, b| a.1.total_cmp(&b.1).then(a.0.town.cmp(&b.0.town)))
}

impl People {
    /// Those who were at a university already when the country was laid out: of each family's half-grown children so many as would have gone
    /// in the years that such a study takes, by the choice that every child has on leaving school, and with so many of those years behind
    /// them. In the first week nobody has looked yet what a place costs in the next town, so they go when that is known. Without them no
    /// doctor or engineer finished for four years, and as many as ever stopped working.
    pub(crate) fn students_of_old(&mut self, look: &Look, kit: &Kit, tray: &mut Tray) {
        const A_WEEK: i32 = 8;
        if self.studies.waits.is_none_or(|d| look.day - d < A_WEEK) { return; }
        self.studies.waits = None;
        // Where no university offers a place by then there was none to be at. As long as they went on waiting for one, the first that was founded
        // anywhere, on whatever day, had pupils who had studied at it for years.
        if self.studies.universities.is_empty() { return; }
        let mut all: Vec<(Going, f32)> = Vec::new();
        {
            let ages = crate::town::Ages::new(look.givens);
            let ctx = Ctx::new(*look, kit, &self.faces, &self.free.found, &ages).with(&self.studies).with_old(&self.stood);
            for n in 0..self.towns.len() {
                let mut groups = std::mem::take(&mut self.towns[n].groups);
                for g in groups.iter_mut().filter(|g| g.kind.lives != LivesOn::Study) { crate::learning::gone_by_now(&ctx, &self.towns[n], g, &mut all); }
                self.towns[n].groups = groups;
            }
        }
        for (g, had) in all {
            let before = self.studies.under_way.len();
            self.go_to_study(look, kit, g, tray);
            for s in &mut self.studies.under_way[before..] { s.had = had; }
        }
    }

    /// They pack, and are there tomorrow.
    pub(crate) fn go_to_study(&mut self, look: &Look, kit: &Kit, g: Going, tray: &mut Tray) {
        let Some(home) = self.group(g.home) else { return };
        let n = (g.n[0] + g.n[1]) as f64;
        let each = g.to.fees + g.to.living * (1.0 - g.to.grant);
        // A quarter of a year goes in the trunk, also of what the law will pay: it pays by the month, and late. When only the family's own part went
        // along, ninety thousand students of 1990 came to their towns with not a pound for bread, and ate nothing until the state knew of them.
        let coin = Coin::from_f64((g.to.fees + g.to.living) * n / 4.0).min(home.sums.last_coin.at_least_none());
        let to = Kind { town: g.to.town, lives: LivesOn::Study, trade: None, born: decade(g.born) };
        let mut p = Pass::from(home, to, PassWhy::Studies);
        (p.grown, p.skill, p.learnt, p.school, p.childhood, p.coin) = (vec![Cell { born: g.born, n: g.n, ..Cell::default() }], 0.0, [0.0; 2], g.school, g.childhood, coin);
        // What his people send and what the law pays is what he lives on, and he reckons with both. With his people's part alone, which is nothing where the law
        // pays for everything, he took himself for a beggar and hardly bought bread for the coin that he had.
        p.income[crate::group::RELIEF] = ((g.to.fees + g.to.living) * n) as f32;
        if let Some(home) = self.group_mut(g.home) { home.sums.last_coin -= coin; }
        self.pass(look, kit, p, tray);
        let Some(house) = self.towns[to.town.index()].groups.iter_mut().find(|x| x.kind == to) else { return };
        house.sums.school_need[STUDY] = months_wanted(look, house) as f32;
        let group = house.id;
        self.studies.under_way.push(Study {
            home: g.home,
            from: g.from,
            group,
            at: to.town,
            trade: g.trade,
            born: g.born,
            n: g.n,
            school: g.school,
            needs: g.needs,
            had: 0.0,
            since: look.day,
            place: 0.0,
            waited: 0.0,
            each: each as f32,
        });
    }

    /// Once a week for each family with somebody away: what it sends, what was learnt, and who has
    /// finished or comes home without.
    pub(crate) fn study(&mut self, look: &Look, kit: &Kit, tray: &mut Tray) {
        let mut all = std::mem::take(&mut self.studies.under_way);
        let mut done = Vec::new();
        // Months that each group has paid for, and what is left of them once those who came before
        // have had theirs.
        let mut paid_for: Vec<(GroupId, f64)> = Vec::new();
        let grant = granted(look);
        let ages = crate::town::Ages::new(look.givens);
        let ctx = Ctx::new(*look, kit, &self.faces, &self.free.found, &ages);
        for (i, s) in all.iter_mut().enumerate() {
            (s.home, s.group) = (self.now(s.home), self.now(s.group));
            // Of those who live together some may have died, and nobody noted whose they were.
            let Some(there) = self.group(s.group).filter(|g| g.kind.lives == LivesOn::Study) else {
                s.n = [0; 2];
                continue;
            };
            s.at = there.kind.town;
            if (s.at.index() as i32 + look.day.0).rem_euclid(7) != 0 { continue; }
            let n = paid_for.iter().position(|p| p.0 == s.group).unwrap_or(paid_for.len());
            if n == paid_for.len() { paid_for.push((s.group, there.sums.places as f64)); }
            let left = &mut paid_for[n].1;
            let wants = s.heads() as f64 * look.given(&SCHOOL_MONTHS) * rate::WEEK_IN_YEARS;
            let has = left.min(wants);
            *left -= has;
            s.place = (has / wants) as f32;
            s.had += (rate::WEEK_IN_YEARS * has / wants) as f32;
            s.waited = if s.place > 0.5 { 0.0 } else { s.waited + rate::WEEK_IN_YEARS as f32 };
            let years = look.day.years_since(s.since);
            let home = self.group(s.home);
            let want = home.is_none_or(|h| h.habits.poor || h.means.body < 1.0);
            // And whoever has too little to eat there goes home to eat.
            let starves = there.means.body < 1.0 && there.means.hungry_months > 0.0;
            let luck = look.luck(home.map_or(there.key, |h| h.key), "called home").nth(i as i64);
            if s.had >= s.needs {
                done.push((*s, true));
                s.n = [0; 2];
            } else if years > 2.0 * s.needs as f64 + 1.0 || s.waited > 1.0 || (want && luck.happens(1.0 / 26.0)) || (starves && luck.happens(look.given(&HOME_TO_EAT))) {
                done.push((*s, false));
                s.n = [0; 2];
            } else if let (Some(from), Some(to)) = (home.and_then(|h| h.purse), there.purse) {
                // What a year costs there by now, and not what it cost when he went. And what the law has promised and has not paid: he writes home when
                // he has less than a month to live on.
                if let Some(f) = self.faces.get(s.at.index()).filter(|f| f.bare > 0.0) {
                    let living = cost::student_lives(look, ByYear::of(f.bare), ByYear::of(f.room)).0;
                    // Nobody pays for a place where none is to be had, and nobody more than his family can spare.
                    let spares = home.map_or(0.0, |h| crate::learning::can_spare(&ctx, h) / s.heads() as f64);
                    let fees = self.studies.universities.iter().find(|u| u.town == s.at).map_or(0.0, |u| u.fees.min(spares));
                    let short = there.sums.last_coin.to_f64() < living * there.grown_ups() as f64 / 12.0;
                    s.each = (fees + living * if short { 1.0 } else { 1.0 - grant }) as f32;
                }
                let most = Coin::from_f64(s.each as f64 * s.heads() as f64 * rate::WEEK_IN_YEARS);
                if from != to && most.is_some() { tray.book(Party::Group(s.home), TAG_KIN, BookAct::Pay { from, to, most, why: Why::Relief }); }
            }
        }
        all.retain(|s| s.n != [0; 2]);
        self.studies.under_way = all;
        for (id, left) in paid_for {
            // A place that nobody comes for is over. What they paid for a day or two early is not.
            let Some(g) = self.group_mut(id) else { continue };
            g.sums.places = left.min(months_wanted(look, g) * rate::WEEK_IN_YEARS) as f32;
        }
        for (s, learnt) in done { self.leaves_university(look, kit, s, learnt, tray); }
    }

    fn leaves_university(&mut self, look: &Look, kit: &Kit, s: Study, learnt: bool, tray: &mut Tray) {
        let ages = crate::town::Ages::new(look.givens);
        let to = if learnt {
            let ctx = Ctx::new(*look, kit, &self.faces, &self.free.found, &ages).with(&self.studies).with_old(&self.stood);
            settles(&ctx, &s)
        } else {
            s.from
        };
        let to = if self.towns.get(to.index()).is_none_or(|t| t.gone) { s.at } else { to };
        // Without his trade he does what anybody can.
        let trade = if learnt { Some(s.trade) } else { kit.common };
        let pay = trade.and_then(|t| self.towns[to.index()].trades.get(t.index())).map_or([0.0; 2], |t| t.pay);
        let Some(g) = self.group_mut(s.group) else { return };
        let before = g.heads().max(1);
        let mut n = [0u32; 2];
        if let Some(c) = g.grown.iter_mut().find(|c| c.born == s.born) {
            // Nobody marries before he has finished.
            for sex in [WOMEN, MEN] {
                n[sex] = s.n[sex].min(c.n[sex]);
                c.n[sex] -= n[sex];
            }
        }
        if n == [0, 0] { return; }
        let share = (n[0] + n[1]) as f64 / before as f64;
        let coin = g.sums.last_coin.at_least_none().share(share);
        g.sums.last_coin -= coin;
        g.sums.part_income(&[crate::group::RELIEF], share);
        let mut p = Pass::from(g, Kind { town: to, lives: kit.lives(trade), trade, born: decade(s.born) }, if to == s.from && to != s.at { PassWhy::WentHome } else { PassWhy::Graduates });
        g.recount = true;
        g.tidy();
        p.grown = vec![Cell { born: s.born, n, ..Cell::default() }];
        (p.skill, p.learnt, p.school, p.coin) = (0.0, if learnt { [1.0; 2] } else { [0.0; 2] }, s.school + s.had.min(s.needs), coin);
        // They reckon with what their work is said to pay beginners.
        p.income[WAGES] = ((n[WOMEN] as f64 * pay[WOMEN] + n[MEN] as f64 * pay[MEN]) * look.given(&LEARNER)) as f32;
        let (many, why) = ((n[0] + n[1]) as f64, p.why);
        self.pass(look, kit, p, tray);
        // His people have him in another town from now on.
        if why == PassWhy::Graduates && to != s.at {
            self.lives_away(s.from, s.at, -many);
            self.lives_away(s.from, to, many);
        }
        // What has become of him stands on the card of his family like that of its other children.
        if let Some(home) = self.group_mut(s.home) { home.sent_out(trade, n[0] + n[1]); }
        if learnt {
            let because = if to == s.at { "people.graduate.stays" } else if to == s.from { "people.graduate.home" } else { "people.graduate.elsewhere" };
            tray.tell(Happening {
                day: look.day,
                what: What::Graduates,
                of: vec![Thing::Town(s.at), Thing::Town(to), Thing::Trade(s.trade)],
                at: look.board.towns.get(s.at).map(|l| l.middle),
                said: Said::new("people.graduate").with(Arg::Number(many, Unit::Count)).with(Arg::Trade(s.trade)).with(Arg::Town(s.at)),
                because: Some(Said::new(because).with(Arg::Town(to))),
                weight: (many / 20.0) as f32,
            });
        }
    }
}

/// Where somebody who has finished takes a place: where one pays best for what living costs there.
/// The town where he studied has friends, teachers and first customers for him, and his own has
/// his people.
fn settles(ctx: &Ctx, s: &Study) -> TownId {
    let routes = ctx.look.board.routes.get(s.at);
    // He knows the other towns as they were when the news left.
    let worth = |t: TownId| {
        let reached = t == s.at || routes.is_some_and(|r| matches!(r.people.get(t), Some(Some(_))));
        let Some(f) = ctx.heard(s.at, LivesOn::Study, t).filter(|f| f.bare > 0.0 && reached) else { return 0.0 };
        let pay = f.pay.get(s.trade.index()).map_or(0.0, |p| p[MEN]);
        let lives = pay / cost::student_lives(&ctx.look, ByYear::of(f.bare), ByYear::of(f.room)).0.max(1e-9);
        lives * if t == s.at || t == s.from { 1.0 + ctx.given(&KNOWS_PEOPLE) } else { 1.0 }
    };
    let worths: Vec<f64> = (0..ctx.faces.len()).map(TownId::new).map(worth).collect();
    let best = worths.iter().copied().fold(0.0, f64::max);
    if best <= 0.0 { return s.at; }
    let draws: Vec<f64> = worths.iter().map(|w| if *w > 0.0 { maths::exp(ctx.given(&CHOOSES) * (w / best - 1.0)) } else { 0.0 }).collect();
    let luck = ctx.luck(ctx.look.board.towns[s.at].key, "where he settles").nth(s.home.0 as i64 * 64 + s.trade.0 as i64);
    luck.pick(&draws).map_or(s.at, TownId::new)
}

/// Students of a town and children of a town who study elsewhere, for the board.
pub(crate) fn counted(ctx: &Ctx, town: TownId) -> [u32; 2] {
    let of = |f: &dyn Fn(&Study) -> bool| ctx.studies.under_way.iter().filter(|s| f(s)).map(|s| s.heads()).sum();
    [of(&|s| s.at == town), of(&|s| s.from == town && s.at != town)]
}

/// How many who will know a trade one day live or come to a town of so many people, beside those
/// who learn it there: its part of all who study it.
pub(crate) fn will_come(ctx: &Ctx, trade: usize, people: f64) -> f64 {
    let all = ctx.studies.learners.get(trade).copied().unwrap_or(0.0);
    if ctx.studies.people > 0.0 { all * people / ctx.studies.people } else { 0.0 }
}

