//! The households of an old country before anybody has moved in: how many hours people who
//! live in one way or another have in a year, and what they buy with so many pounds. For the
//! plan of the first day ([`board::TownYear`]). Both are asked of the very rules by which the
//! groups live later, so what was planned for them is what they will do.

use crate::given::*;
use crate::group::{Cell, Group, Kid, Kind, MEN, WOMEN};
use crate::kit::{Gate, Kit};
use crate::learning::knows;
use crate::opening;
use crate::purse::{Seeks, heads, last_and_next, lays_out, mouths, plan, put_by, set_worth, units};
use crate::shelf::{Shares, Shelf, Wanes, cube, keeps, most_of, wanes};
use crate::town::{Ages, Ctx, Town, year_of};
use crate::working::hands;
use base::*;
use board::{Basket, HandHours, Households, LivesOn, Look, Opening, Start, YearOfWork};

/// So often a planned household looks at which stoves and wires it has, and so often each time at its whole bill.
const STOVES: usize = 3;
const BILLS: usize = 8;

/// People in the middling crowd that is asked instead of a town's own.
const CROWD: i64 = 20_000;

/// One want of a household, and what it could buy for it here: what stays the same however often it writes its bill, as long as its stoves and wires do ([`Folk::bought`]).
struct Stall<'a> {
    /// Each good with how strongly it pulls over the year, and how many units one of it gives.
    goods: Vec<(usize, f64, f64)>,
    pulls: Vec<(usize, f64)>,
    /// Month by month, since in spring there is nobody who still has apples: other things have to do for that then, and of what is kept so much more is laid in as goes bad.
    year: Vec<Option<&'a Wanes>>,
    /// The most that can come of each. What is spread on bread (`stirred`) goes by all that they eat, and that is another number each time.
    mosts: Vec<f64>,
    stirred: bool,
    /// By month: how what is bought as one likes it is parted, and how the least; and whether that has been asked at these `mosts`.
    shares: [Vec<Shares>; 2],
    asked: [bool; 2],
}

impl<'a> Stall<'a> {
    fn of(kit: &Kit, shelf: &Shelf, wanes: &'a [Option<Wanes>], w: usize, g: &Group) -> Stall<'a> {
        let one = |h: &u16| {
            let h = *h as usize;
            shelf.price(h)?;
            let (m, gives) = shelf.main(kit, h)?;
            let pull = shelf.offers[h].pull * g.open_for(&kit.goods[h].gates);
            (m == w && pull > 0.0 && gives > 0.0).then_some((h, pull, gives))
        };
        let goods: Vec<(usize, f64, f64)> = kit.wants[w].goods.iter().filter_map(one).collect();
        let year: Vec<Option<&Wanes>> = goods.iter().map(|p| wanes.get(p.0)?.as_ref()).collect();
        let at_harvest: Vec<f64> = goods.iter().zip(&year).map(|(p, y)| p.1 / y.map_or(1.0, |y| y.year)).collect();
        let months = if year.iter().any(Option::is_some) { 12 } else { 1 };
        let pulls = |m: usize| (0..goods.len()).map(|n| at_harvest[n] * year[n].map_or(1.0, |y| y.pulls[m])).collect::<Vec<f64>>();
        let shares = [(0..months).map(|m| Shares::of(pulls(m))).collect(), (0..months).map(|m| Shares::of(pulls(m).into_iter().map(cube).collect())).collect()];
        Stall { pulls: goods.iter().map(|p| (p.0, p.1)).collect(), mosts: Vec::new(), stirred: goods.iter().any(|p| kit.goods[p.0].stirred.is_some()), shares, asked: [false; 2], goods, year }
    }

    /// How much of each they buy who want so much more than the least, and so much at the least (`wants`), in measures of the good; `eats` as in [`most_of`].
    fn buys(&mut self, kit: &Kit, w: usize, wants: [f64; 2], to_buy: f64, eats: f64, much: &mut Vec<f64>) {
        if self.stirred || self.mosts.len() != self.goods.len() {
            let mosts = most_of(kit, w, &self.pulls, eats);
            if mosts != self.mosts { (self.mosts, self.asked) = (mosts, [false; 2]); }
        }
        // Nobody has to know how he would share out nothing.
        for ((shares, asked), wanted) in self.shares.iter_mut().zip(&mut self.asked).zip(wants) {
            if wanted > 0.0 && !std::mem::replace(asked, true) { shares.iter_mut().for_each(|s| s.share(&self.mosts)); }
        }
        let months = self.shares[0].len();
        let part = |form: usize, m: usize, n: usize| if wants[form] > 0.0 { self.shares[form][m].parts()[n] } else { 0.0 };
        much.clear();
        much.extend(self.goods.iter().zip(&self.year).enumerate().map(|(n, ((_, _, gives), year))| {
            (0..months).fold(0.0, |all, m| all + (wants[0] * part(0, m, n) + wants[1] * part(1, m, n)) * to_buy / gives * year.map_or(1.0, |y| y.takes[m]) / months as f64)
        }));
    }
}

/// The wants of a household by their place, with the stoves and wires that it has.
#[derive(Default)]
struct Stalls<'a> { gates: Vec<f32>, wants: Vec<Option<Stall<'a>>> }

pub struct Folk {
    kit: Kit,
    ages: Ages,
    /// How many there are of each age, and the part of each town's people who live in its streets.
    by_age: Vec<f64>,
    in_streets: Vec<f64>,
    /// Years at school of everybody grown, whatever they live by.
    schooled: f64,
    towns: Vec<Town>,
    /// By town and good of a home: how what was reaped wanes until the next harvest.
    wanes: Vec<Vec<Option<Wanes>>>,
    /// Nobody has lived there before, and everybody has brought food for the first winter.
    new_land: bool,
}

/// Pounds that a room lets for on the first day: what the plan has put on the board for a later year, where it was asked what a
/// house costs there (`towns::rooms_bring`), or else as many hours of common work as a room of 1750.
pub(crate) fn first_rent(ctx: &Ctx, town: TownId) -> ByMonth<f64> {
    let line = ctx.look.board.wares.cells().get(town.index() * ctx.look.board.wares.columns() + ctx.kit.rooms.index());
    line.and_then(|l| l.price).map_or_else(|| ByYear::of(ctx.given(&FIRST_ROOM_HOURS) * ctx.given(&cost::given::FIRST_WAGE)).a_month(), |p| ByMonth::of(p.to_f64()))
}

impl Folk {
    pub fn of(look: &Look, opening: &Opening) -> Folk {
        let kit = Kit::new(look.facts, look.givens);
        let ages = Ages::new(look.givens);
        let (towns, wanes) = {
            let ctx = Ctx::new(*look, &kit, &[], &[], &ages);
            opening
                .towns
                .iter()
                .enumerate()
                .map(|(n, first)| {
                    let id = TownId::new(n);
                    let warmth = look.land.tract_at(first.at).and_then(|t| look.land.tracts.get(t)).map_or([10.0; 12], |t| t.warmth_c);
                    let mut town = Town::plain(&ctx, id, key_of(&first.name), warmth);
                    let keeps = keeps(&ctx, &warmth);
                    town.shelf.at_first(&ctx, id, &warmth, first_rent(&ctx, id), &keeps);
                    // How closely they live, by the plots along its streets.
                    let built = first.streets.iter().map(|s| s.line.length_m() * 2.0 * s.deep_m as f64).sum::<f64>();
                    town.crowd = if built > 0.0 { first.people as f64 / (built / 1e6) } else { 0.0 };
                    let wanes = wanes(&kit, &town.shelf, &keeps);
                    (town, wanes)
                })
                .unzip()
        };
        let in_streets = opening.towns.iter().map(|t| t.people as f64 / ((t.people + t.country_people) as f64).max(1.0)).collect();
        Folk { wanes, kit, ages, by_age: opening::ages(look, opening), in_streets, schooled: opening.past.schooled, towns, new_land: opening.beginning.start == Start::NewLand }
    }

    /// The same for the towns that stand today, by the prices on the board, for whoever asks how a purse
    /// is laid out ([`Folk::purse`]).
    pub fn today(look: &Look) -> Folk {
        let kit = Kit::new(look.facts, look.givens);
        let ages = Ages::new(look.givens);
        let towns: Vec<Town> = {
            let ctx = Ctx::new(*look, &kit, &[], &[], &ages);
            let first = ByYear::of(ctx.given(&FIRST_ROOM_HOURS) * ctx.given(&cost::given::FIRST_WAGE)).a_month();
            look.board.towns.ids().map(|id| {
                let mut town = Town::new(&ctx, id);
                let warmth = town.warmth;
                let rent = look.board.rent(look.facts, id, crate::near::asked).unwrap_or(first);
                town.shelf.at_first(&ctx, id, &warmth, rent, &[]);
                town
            }).collect()
        };
        let by_age = crate::Cohorts::begin(look.givens, crate::cohorts::USUAL, 1.0).ages();
        Folk { wanes: vec![Vec::new(); towns.len()], kit, ages, by_age, in_streets: vec![0.0; towns.len()], schooled: 0.0, towns, new_land: false }
    }

    /// How people who live so lay out a purse of so many pounds a head: by want, what a unit costs, how
    /// many units they have, pounds a head that go on what is bought for it, and of a tenth more in the
    /// purse the part that would go there. And what an hour's pay is worth beside an hour of rest.
    pub fn purse(&self, look: &Look, town: TownId, lives: LivesOn, trade: Option<TradeId>, pounds: f64) -> (Vec<[f64; 4]>, f64) {
        let ctx = Ctx::new(*look, &self.kit, &[], &[], &self.ages);
        let town = &self.towns[town.index()];
        let mut g = self.crowd(&ctx, town, lives, trade, 0.0);
        let n = g.heads().max(1) as f64;
        g.sums.income[crate::group::SALES] = (pounds * n) as f32;
        let now = lays_out(&ctx, town, &g, pounds * n);
        let [_, next] = last_and_next(&ctx, town, &g, pounds * n);
        let more: f64 = next.wants.iter().sum::<f64>() + next.put_by;
        set_worth(&ctx, town, &mut g, pounds * n);
        let hour = maths::exp(g.habits.ln_worth) * crate::working::common_hour(&ctx, town) / ctx.taste(&REST);
        let rows = (0..now.wants.len()).map(|w| [town.shelf.aisles[w].more, g.sums.wants[w].plan as f64 / n, now.wants[w] / n, next.wants[w] / more.max(1e-12)]).collect();
        (rows, hour)
    }

    /// What an hour of somebody does by his age ([`crate::hours::an_hour_at`]), and what a home takes
    /// ([`crate::hours::a_home`]).
    pub fn an_hour_at(&self, look: &Look, age: f64, strength: f64) -> [f64; 2] { crate::hours::an_hour_at(&Ctx::new(*look, &self.kit, &[], &[], &self.ages), age, strength) }
    pub fn through_the_years(&self, look: &Look, pay: &[(f64, f64)], agree_from: f64, tell: &[f64]) -> Vec<board::YearOfWork> { crate::hours::through_the_years(&Ctx::new(*look, &self.kit, &[], &[], &self.ages), pay, agree_from, tell) }
    pub fn a_home(&self, look: &Look, hour: f64, spared: f64) -> [f64; 2] { crate::hours::a_home(&Ctx::new(*look, &self.kit, &[], &[], &self.ages), hour, spared) }

    /// A crowd of people of all ages who live in one way, with their children.
    fn crowd(&self, ctx: &Ctx, town: &Town, lives: LivesOn, trade: Option<TradeId>, school: f64) -> Group {
        let kind = Kind { town: town.id, lives, trade, born: 0 };
        let mut g = Group::new(GroupId(0), kind, key_of("the usual household"), ctx.look.chance, ctx.day, ctx.look.givens, &self.kit);
        let this_year = year_of(ctx.day).floor() as i16;
        // Those who have stopped working are old and have nobody at home, and among the others they are missing. Who lives on what he owns has none to stop.
        let rests = |age: usize| crate::learning::rests_by(ctx, town, age as f64 + 0.5);
        let there = |age: usize| match lives { LivesOn::Savings => rests(age), LivesOn::Property | LivesOn::Business => 1.0, _ => 1.0 - rests(age) };
        let by_age: Vec<f64> = self.by_age.iter().enumerate().map(|(age, n)| n * there(age)).collect();
        for (age, n) in share_out(CROWD, &by_age).into_iter().enumerate() {
            let born = this_year - 1 - age as i16;
            let stay = (n as f64 * (1.0 - maths::ease(14.0, 27.0, age as f64))).round() as i64;
            if stay > 0 {
                let trade = if age as f64 >= ctx.given(&TAKES_UP_AT) { trade.or(self.kit.common) } else { None };
                let learnt = trade.map_or(0.0, |t| self.kit.trade(t).work.min((age as f64 + 1.0 - ctx.given(&TAKES_UP_AT)).max(0.0)));
                g.kids.push(Kid { born, n: [(stay / 2) as u32, (stay - stay / 2) as u32], school: 0.0, trade, learnt: learnt as f32 });
            }
            let mut n2 = [0u32; 2];
            (n2[WOMEN], n2[MEN]) = (((n - stay) / 2) as u32, ((n - stay) - (n - stay) / 2) as u32);
            g.grown.push(Cell { born, n: n2, ..Cell::default() });
        }
        g.tidy();
        crate::couples::as_ever(ctx, &mut g, |age| maths::ease(14.0, 27.0, age));
        g.means.school = school as f32;
        g.habits.school_to = (ctx.given(&SCHOOL_FROM) + school * ctx.given(&AS_PARENTS)) as f32;
        g.means.learnt = knows(ctx, town, trade);
        g.means.skill = FIRST_SKILL;
        hands(ctx, town, &mut g);
        heads(ctx, town, &mut g);
        g
    }

    fn buys(&self, look: &Look, town: TownId, lives: LivesOn, trade: Option<TradeId>, school: f64, pounds: f64) -> Basket {
        let ctx = Ctx::new(*look, &self.kit, &[], &[], &self.ages);
        let town = &self.towns[town.index()];
        let (kit, shelf) = (&self.kit, &town.shelf);
        let mut g = self.crowd(&ctx, town, lives, trade, school);
        let n = g.heads().max(1) as f64;
        let income = pounds.max(0.0) * n;
        // Whoever owns has it without working, and what he need not put by for his old age he spends.
        g.sums.income[if trade.is_none() && matches!(lives, LivesOn::Property | LivesOn::Business) { crate::group::RENTS } else { crate::group::SALES }] = income as f32;
        // Those who are of an age to learn, for as long as their parents did: the small ones with a dame, and
        // a surgeon's son of thirteen with a tutor.
        let high = ctx.given(&HIGH_FROM);
        let pupils = |from: f64, to: f64| g.kids.iter().filter(|k| (from..to).contains(&ctx.age(k.born))).map(|k| (k.n[0] + k.n[1]) as f64).sum::<f64>();
        let levels = [(crate::kit::FIRST, pupils(ctx.given(&SCHOOL_FROM), high.min(g.habits.school_to as f64))), (crate::kit::HIGH_SCHOOL, pupils(high, g.habits.school_to as f64))];
        let lessons: Vec<(usize, f64)> = levels.into_iter().filter_map(|(level, n)| Some((kit.schools[level]? as usize, n * ctx.given(&SCHOOL_MONTHS)))).filter(|s| s.1 > 0.0 && shelf.price(s.0).is_some()).collect();
        let fees: f64 = lessons.iter().map(|&(h, months)| months * shelf.price(h).unwrap_or(0.0)).sum();

        let mut out = Basket::default();
        let mut spend = income;
        let homes = g.hearths().max(1e-6);
        // How well they live, in bare livings: whether a wire is led into their house goes by that.
        g.means.life = (income / (mouths(&g) * town.bare_goods(&ctx)).max(1e-9)).min(1000.0) as f32;
        // Of its rooms it rents those that are not its own.
        let rents = 1.0 - cost::owns_first(look, town.id, lives, trade.is_none());
        // Everything is found together, the rooms and the bread: the one worth of a coin at which all of it comes
        // to what they have. The bill of the whole basket is held against the purse, with the rent in it and
        // with things that last at what they wear in a year, and a coin is worth so much more or less by what is
        // over or lacking. A stove opens the way to other fuels, so the bill is written some times anew.
        let mut stalls = Stalls::default();
        for _ in 0..STOVES {
            for (at, gate) in kit.gates.iter().enumerate() {
                let Gate::Own(h) = gate else { continue };
                let have = out.stands.iter().find(|s| s.0 == kit.goods[*h as usize].good).map_or(0.0, |s| s.1);
                g.habits.gates[at] = (have * n / homes).min(1.0) as f32;
            }
            set_worth(&ctx, town, &mut g, (spend - fees).max(0.0));
            join(&ctx, town.id, &mut g);
            // Whoever has all that he would sooner have now than later puts the rest by, as in any other week. Made to
            // spend it, the rich of 1990 wished for a nurse and a tutor each and the country was laid out for that.
            let later = put_by(&ctx, town, &g);
            let mut seeks = Seeks::default();
            for _ in 0..BILLS {
                out = self.bought(town, &g, n, rents, ctx.given(&cost::WAITING), &mut stalls);
                if !self.new_land {
                    let again = opening::goes_bad(look, kit, town.id, &out.uses);
                    for (good, much) in again {
                        out.costs += much * kit.place(good).and_then(|h| shelf.price(h)).unwrap_or(0.0);
                        if let Some(u) = out.uses.iter_mut().find(|u| u.0 == good) { u.1 += much; }
                    }
                }
                out.uses.extend(lessons.iter().map(|&(h, months)| (kit.goods[h].good, ByYear::of(months / n))));
                out.costs += ByYear::of(fees / n);
                g.sums.rent = (out.rent.0 * n) as f32;
                g.sums.rooms = (out.rooms * n) as f32;
                let over = out.costs.0 * n / income.max(1e-9);
                if !out.costs.is_some() || income <= 0.0 || (over - 1.0).abs() < 0.002 { break; }
                if g.habits.poor {
                    // Whoever has not enough for the least of everything pays for his room and has so much less for
                    // the rest.
                    spend *= (1.0 / over).clamp(0.5, 2.0);
                    set_worth(&ctx, town, &mut g, (spend - fees).max(0.0));
                } else {
                    let worth = seeks.next(g.habits.ln_worth, maths::ln(over)).max(later);
                    if worth == g.habits.ln_worth { break; }
                    g.habits.ln_worth = worth;
                    plan(&ctx, town, &mut g, worth);
                }
            }
            heads(&ctx, town, &mut g);
        }
        out.dangers = self.dangers(&ctx, town, &mut g);
        out.worth = maths::exp(g.habits.ln_worth);
        out.rest = town.times.rest / out.worth;
        out.joined = kit.gates.iter().enumerate().filter_map(|(n, gate)| if let Gate::Joined(h) = gate { Some((kit.goods[*h as usize].good, g.habits.gates[n] as f64)) } else { None }).filter(|j| j.1 > 0.0).collect();
        out
    }

    /// What people risk who have lived for years as they mean to ([`dying::dangers`]). Who works in the fields lives on them, and of the others as many
    /// in the town as make up its people.
    fn dangers(&self, ctx: &Ctx, town: &Town, g: &mut Group) -> [f64; 3] {
        for w in &mut g.sums.wants { w.had = w.plan; }
        if let Some(food) = self.kit.food { g.means.body = (g.sums.wants[food].plan as f64 / (self.kit.wants[food].least * mouths(g)).max(1e-9)) as f32; }
        g.means.inside = if g.kind.lives == LivesOn::Land { 0.0 } else { self.in_streets[town.id.index()] as f32 };
        crate::dying::dangers(ctx, town, g).times()
    }

    /// What a group with this worth of a coin takes home in a year, for each of `n` heads. It pays for the part
    /// `rents` of its rooms.
    fn bought<'a>(&'a self, town: &Town, g: &Group, n: f64, rents: f64, waits: f64, stalls: &mut Stalls<'a>) -> Basket {
        let (kit, shelf) = (&self.kit, &town.shelf);
        if stalls.gates != g.habits.gates || stalls.wants.is_empty() { *stalls = Stalls { gates: g.habits.gates.clone(), wants: kit.wants.iter().map(|_| None).collect() }; }
        let mut out = Basket::default();
        let mut run = vec![0.0f64; kit.slots.len()];
        let mut put = |h: usize, much: f64, run: &mut Vec<f64>| {
            let k = &kit.goods[h];
            let price = shelf.price(h).unwrap_or(0.0);
            let used = if k.lasts > 0.0 { much / k.lasts } else { much };
            if k.lasts > 0.0 { out.stands.push((k.good, much / n)); }
            out.uses.push((k.good, ByYear::of(used / n)));
            out.costs += ByYear::of(used * price / n);
            for &(slot, each) in &k.uses { run[slot as usize] += much * each; }
        };
        let mut rooms = 0.0;
        let mut much = Vec::new();
        for (w, want) in kit.wants.iter().enumerate() {
            let (a, now) = (&shelf.aisles[w], &g.sums.wants[w]);
            if !a.open() { continue; }
            let (least, more) = units(want, now, g.habits.ln_worth, g.habits.poor && Some(w) != kit.room, shelf.needs(kit, w, a.least), a.least, a.ln_more);
            if Some(w) == kit.room {
                rooms = least + more;
                continue;
            }
            let to_buy = now.to_buy(kit);
            if (least + more) * to_buy <= 0.0 { continue; }
            // What is spread on bread goes by all that they eat.
            let eats = kit.food.map_or(0.0, |f| g.sums.wants[f].plan as f64) / ((least + more) * to_buy).max(1e-9);
            let stall = stalls.wants[w].get_or_insert_with(|| Stall::of(kit, shelf, &self.wanes[town.id.index()], w, g));
            stall.buys(kit, w, [more, least], to_buy, eats, &mut much);
            for ((h, ..), much) in stall.goods.iter().zip(&much) { if *much > 0.0 { put(*h, *much, &mut run); } }
        }
        // Vaccines and medicines, as far as anybody needs them and they are worth their price here. They stand on no shelf for a want, and as
        // long as the plan had none of them nobody made any on the first day of 1950, and nobody had ever had one.
        for &h in kit.heals.iter().filter(|h| kit.goods[**h as usize].cure.is_some()) {
            let Some(price) = shelf.price(h as usize).filter(|p| *p > 0.0) else { continue };
            let much = crate::cures::in_a_year(waits, kit, g, h as usize, price);
            if much > 0.0 { put(h as usize, much, &mut run); }
        }
        for (slot, much) in run.into_iter().enumerate().filter(|r| r.1 > 0.0) {
            let h = kit.slots[slot] as usize;
            out.uses.push((kit.goods[h].good, ByYear::of(much / n)));
            out.costs += ByYear::of(much * shelf.price(h).unwrap_or(0.0) / n);
        }
        out.rooms = rooms / n;
        out.rent = (out.rooms * shelf.rent).a_year() * rents;
        out.costs += out.rent;
        out
    }
}

/// Pipes and wires lead into a group's homes as they would after the years in which the thing could be
/// had here: into those of the better off first (`using::open_gates`). As the calendar begins nothing
/// comes through any.
fn join(ctx: &Ctx, town: TownId, g: &mut Group) {
    if year_of(ctx.day) < calendar::FIRST_YEAR as f64 { return; }
    let look = &ctx.look;
    for (n, gate) in ctx.kit.gates.iter().enumerate() {
        let Gate::Joined(h) = gate else { continue };
        let good = ctx.kit.goods[*h as usize].good;
        let known = |r: &RecipeId| look.facts.recipes[*r].knows.iter().map(|i| look.board.known[(town, *i)]).try_fold(Day(i32::MIN / 2), |since, k| (k.skill > 0.0).then_some(since.max(k.since)));
        let since = if look.board.wares[(town, look.facts.find.good_ware[good])].price.is_none() { None } else { look.facts.find.made_by[good].iter().filter(|r| !look.facts.recipes[**r].forbidden).filter_map(known).min() };
        g.habits.gates[n] = since.map_or(0.0, |since| g.wealthy() * (1.0 - maths::exp(-(ctx.day.years_since(since).max(0.0)) / ctx.given(&JOINS_YEARS)))) as f32;
    }
}

impl Households for Folk {
    fn hours(&self, look: &Look, town: TownId, lives: LivesOn, trade: Option<TradeId>, school: f64) -> HandHours {
        let ctx = Ctx::new(*look, &self.kit, &[], &[], &self.ages);
        let g = self.crowd(&ctx, &self.towns[town.index()], lives, trade, school);
        let each = cost::WORK_DAYS / g.heads().max(1) as f64;
        HandHours { own: g.sums.able.own as f64 * each, other: g.sums.able.other as f64 * each, kitchen: g.sums.able.kitchen as f64 * each, house: g.sums.able.house as f64 * each }
    }
    fn offers(&self, look: &Look, hours: HandHours, pays: [f64; 3], rest: f64) -> HandHours {
        // As busy as rest lets them be, and no more: the less of it is left the more an hour of it is worth
        // ([`crate::hours::rest`]). The best paid hours first.
        let all = hours.own + hours.other + hours.kitchen;
        let busy = |pays: f64| if rest > 0.0 { maths::pow((pays / rest).max(0.0), 1.0 / look.given(&REST_BENDS)).min(1.0) * all } else { all };
        let own = hours.own.min(busy(pays[0]));
        let other = hours.other.min((busy(pays[1]) - own).max(0.0));
        let kitchen = hours.kitchen.min((busy(pays[2]) - own - other).max(0.0));
        HandHours { own, other, kitchen, house: hours.house }
    }
    fn year_by_now(&self, look: &Look, town: TownId, hands: &[(f64, f64, f64)]) -> YearOfWork {
        let ctx = Ctx::new(*look, &self.kit, &[], &[], &self.ages);
        let town = &self.towns[town.index()];
        let (sum, all) = hands.iter().fold((0.0, 0.0), |s, (n, hour, rest)| (s.0 + n * crate::hours::would_like(&ctx, town, *hour, *rest), s.1 + n));
        if all > 0.0 { crate::hours::by_then(&ctx, town, sum / all) } else { cost::usual_year(look.givens) }
    }
    fn basket(&self, look: &Look, town: TownId, lives: LivesOn, trade: Option<TradeId>, school: f64, pounds: f64) -> Basket { self.buys(look, town, lives, trade, school, pounds) }
    fn farmers(&self, look: &Look) -> f64 {
        // Whoever has come to new land has come for a farm. Nobody there has had time to be anybody's hand.
        if self.new_land { 1.0 } else { look.given(&FIRST_FARMERS) }
    }
    fn lives(&self, trade: TradeId) -> (LivesOn, f64) {
        let t = self.kit.trade(trade);
        // Farm people could spell out a page; whoever learnt a trade in a town mostly read and wrote.
        (t.lives, f64::max(if Some(trade) == self.kit.field { 0.8 } else { f64::max(t.school, 1.0) }, self.schooled))
    }
    fn servants(&self, look: &Look, town: TownId, lives: LivesOn, pounds: f64, rooms: f64) -> Option<(TradeId, f64)> {
        let trade = self.kit.serves?;
        if !matches!(lives, LivesOn::Property | LivesOn::Business) { return Some((trade, 0.0)); }
        // A house keeps them, for all who live in it.
        let ctx = Ctx::new(*look, &self.kit, &[], &[], &self.ages);
        let g = self.crowd(&ctx, &self.towns[town.index()], lives, None, 0.0);
        let each = g.heads() as f64 / g.hearths().max(1e-6);
        Some((trade, crate::servants::kept(look, town, trade, lives, pounds * each, rooms * each) / each * cost::WORK_DAYS))
    }
    fn quick(&self, trade: TradeId) -> bool { self.kit.trade(trade).quick }
    fn slowness(&self, trade: TradeId) -> Option<f64> {
        let t = self.kit.trade(trade);
        (t.quick || t.at_home).then(|| 1.0 + t.work * 0.5)
    }
    fn by_one(&self, hours: &[(TradeId, f64)]) -> Vec<(TradeId, f64)> {
        let Some(main) = hours.iter().max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0))).map(|h| h.0) else { return Vec::new() };
        let slow = |k: TradeId| if k == main { 1.0 } else { self.slowness(k).unwrap_or(1.0 + self.kit.trade(k).work) };
        vec![(main, hours.iter().map(|(k, h)| h * slow(*k)).sum())]
    }
    fn at_a_bench(&self, recipe: RecipeId) -> bool { self.kit.crafts.binary_search(&recipe).is_ok() }
    fn larder(&self, look: &Look, town: TownId) -> Vec<(GoodId, f64)> {
        if !self.new_land { return Vec::new(); }
        // A head eats somewhat less than a grown one: there are many children.
        const EATS: f64 = 0.8;
        opening::larder(look, &self.kit, &self.towns[town.index()].warmth, EATS, 1.0 + 0.5 * look.given(&LARDERS_DIFFER)).into_iter().map(|(g, n)| (g, n.to_f64())).collect()
    }
    fn laid_in(&self, look: &Look, town: TownId, uses: &[(GoodId, ByYear<f64>)]) -> Vec<(GoodId, [f64; 2])> { opening::laid_in(look, &self.kit, town, uses, self.new_land) }
    fn home_hour(&self, look: &Look) -> f64 { look.given(&HOME_HOUR) }
    fn at_rest(&self, look: &Look, town: TownId) -> [f64; 2] {
        let ctx = Ctx::new(*look, &self.kit, &[], &[], &self.ages);
        let town = &self.towns[town.index()];
        let all: f64 = self.by_age.iter().sum::<f64>().max(1e-9);
        let (mut rest, mut pensioned) = (0.0, 0.0);
        for (age, n) in self.by_age.iter().enumerate() {
            let part = n * crate::learning::rests_by(&ctx, town, age as f64 + 0.5);
            rest += part;
            if town.times.pension_age.is_some_and(|p| age as f64 >= p) { pensioned += part; }
        }
        if rest <= 0.0 { return [0.0; 2]; }
        // A pension is so large a part of what a labourer has; and nobody lets his mother have less than a plain living.
        let pension = look.board.effects.to(None, "law.pension", None).unwrap_or(0.0) * self.kit.common.map_or(0.0, |t| cost::wage(look, town.id, t)) * cost::year_hours(look, town.id).0;
        [rest / all, (pension * pensioned / rest).max(town.plain_living())]
    }
    fn owners(&self, look: &Look, country: f64) -> [f64; 2] {
        // Landlords everywhere, masters where there is a town to sell in. Where everybody can have ground for nothing nobody lives from
        // letting it.
        let landlords = look.given(&FIRST_OWNERS);
        [if self.new_land { 0.0 } else { landlords }, landlords * (0.2 + 0.4 * (1.0 - country))]
    }
}
