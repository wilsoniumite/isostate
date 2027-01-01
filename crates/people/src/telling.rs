//! What everybody can see of the people: the board's pages, the cards, and what does not
//! add up.

use crate::People;
use crate::given::*;
use crate::group::{Group, RELIEF, RENTS, SALES, SHARES, WAGES};
use crate::kit::{FIRST, Kit};
use crate::learning::pay_gap;
use crate::purse::{LaidOut, last_and_next, lays_out, mouths};
use crate::town::{Ages, Ctx, Town, step_of};
use base::*;
use board::{Block, Card, Fact, GroupLine, GroupNow, Happening, HoldLine, LivesOn, LivingLine, Look, Night, PeoplePages, Thing, TradeDone, Value, What};
use rayon::prelude::*;

impl People {
    /// Its pages of the board. `holdings` are those of last night, for `fields` writes after it.
    pub fn post<'p>(&'p self, night: &Night, mine: &mut PeoplePages<'p>, holdings: &[HoldLine]) {
        mine.trust.extend(self.towns.iter().flat_map(|t| &t.groups).filter(|g| g.holds.trust.a_month.is_some()).map(|g| (g.id, g.holds.trust)));
        let enough: Vec<f64> = night.facts.wants.rows().iter().map(|w| w.enough.max(1e-9)).collect();
        // A line that nobody has written yet has no name on it.
        let blank = GroupLine { key: Key::default(), town: TownId(0), lives_on: LivesOn::Land, trade: None, born: 0, gone: None, heir: None, temper: Default::default(), inside: 0.0, now: Life::default() };
        mine.groups.grow_to(self.places.len(), blank);
        // A group's line changes on the days it sat down over its affairs, and when somebody
        // joined it: a few thousand of thirty on any day.
        let seen = &*mine.groups;
        let serves = self.kit.as_ref().and_then(|k| k.serves);
        let fills = cost::eaten_at_home(night.facts);
        let fills = &fills;
        let lines: Vec<(GroupId, GroupLine)> = self
            .towns
            .par_iter()
            .flat_map_iter(|t| {
                let (enough, part) = (&enough, t.times.part);
                t.groups.iter().filter(move |g| g.days.touched == night.day || seen[g.id].key != g.key).map(move |g| (g.id, line(night, g, t.times.rest, enough, part, serves, fills)))
            })
            .collect();
        for (id, line) in lines {
            mine.groups[id] = line;
        }
        for &(id, day) in &self.gone {
            let l = &mut mine.groups[id];
            l.gone = Some(day);
            // The dead have their heirs, and those have theirs: whoever comes after the heir is for the heir's line to say.
            l.heir = self.places[id].into;
            let l = &mut *l.now;
            (l.women, l.men, l.children, l.ages, l.at_work, l.looking) = (0, 0, 0, [0; 20], 0, 0);
            (l.coin, l.rooms, l.hungry_months, l.income, l.stakes, l.partners, l.lays_by, l.one_home, l.to_spare) = (Coin::NONE, 0.0, 0.0, [ByYear::NONE; 5], 0.0, 0.0, ByYear::NONE, 0.0, [0.0; 2]);
            (l.farm_rooms, l.own_rooms, l.roofless, l.roofless_since) = (0.0, 0.0, 0, None);
        }
        if night.day.of_year() == 0 {
            // Where fields are still written on somebody who is gone they are ploughed by his hours, until they have passed to others.
            let has_fields = |id: GroupId| holdings.binary_search_by_key(&id, |h| h.group).is_ok();
            for (_, l) in mine.groups.iter_mut().filter(|(id, l)| l.gone.is_some_and(|d| board::is_long_gone(d, night.day)) && !has_fields(*id)) { l.now.end(); }
        }

        *mine.dearer = self.dearer.a_year as f32;
        *mine.home = self.ordinary.home();
        mine.living.grow_to(self.towns.len(), LivingLine::default());
        mine.wishes.grow_to(self.towns.len(), Vec::new());
        for t in self.towns.iter().filter(|t| t.touched == night.day) {
            mine.living[t.id] = board::LivingLine { real_wage: self.first.beside(t.line.real_wage), ..t.line.clone() };
            mine.wishes[t.id].clone_from(&t.wishes);
            if t.uses.0 == night.day { mine.uses.push((t.id, &t.uses.1)); }
        }
    }
}

fn line(night: &Night, g: &Group, rest: f64, enough: &[f64], part: cost::Part, serves: Option<TradeId>, fills: &[f64]) -> GroupLine {
    let (women, men, children) = (g.women(), g.men(), g.children());
    let heads = (women + men + children).max(1) as f32;
    let able = g.sums.able.own + g.sums.able.other;
    // Hours at one's own bench and on one's own ground are work too.
    let idle = g.idle() as f32;
    let hands = g.sums.able.hands.min(heads);
    let looking = if able > 0.0 { (hands * idle / able).round() as u32 } else { 0 };
    let coin = g.purse.map_or(Coin::NONE, |p| night.books.coin(p));
    let puts_in = crate::stakes::at_most(night.givens, night.day, g, part);
    let mut ages = [0; 20];
    for c in &g.grown { ages[step_of(night.day, c.born)] += c.n.iter().sum::<u32>(); }
    GroupLine {
        key: g.key,
        town: g.kind.town,
        lives_on: g.kind.lives,
        trade: g.kind.trade,
        born: g.kind.born,
        gone: None,
        heir: None,
        temper: g.temper,
        inside: g.means.inside,
        now: Life::new(GroupNow {
            women,
            men,
            children,
            ages,
            at_work: (hands.round() as u32).saturating_sub(looking),
            looking,
            school_years: g.means.school,
            skill: g.means.skill,
            rooms: g.sums.rooms,
            farm_rooms: g.sums.roofs.farm[0],
            own_rooms: g.sums.roofs.rooms(),
            hearths: g.hearths() as f32 * (1.0 - g.sums.roofs.serves),
            roofless: (g.sums.roofs.out.round() as u32).min(women + men + children),
            roofless_since: g.sums.roofs.since,
            serves: crate::servants::sleeps_there(night.books, serves, g) as f32,
            works_at: g.means.near,
            income: g.sums.income.map(|x| ByYear::of(x / heads)),
            coin: coin + g.holds.saved,
            met: g.sums.wants.iter().zip(enough).map(|(w, e)| if w.heads > 0.0 { (w.had as f64 / (w.heads as f64 * e)) as f32 } else { 0.0 }).collect(),
            hungry_months: g.means.hungry_months,
            at_bench: g.store.filter(|_| !g.sums.benches.is_empty()).map_or(0.0, |s| {
                let worked = g.worked();
                night.books.store(s).goods.iter().filter(|x| fills[x.0.index()] > 0.0).map(|(good, n)| g.benched_of(&worked, *good, n.to_f64()) * fills[good.index()]).sum::<f64>() as f32
            }),
            own_hours: g.on_ground().iter().sum::<f64>() as f32,
            spare_hours: idle,
            hour: g.sums.own.hour,
            rest: crate::working::rest(rest, g) as f32,
            to_spare: crate::stakes::spares(night.givens, g),
            stakes: puts_in.coin as f32,
            partners: puts_in.homes as f32,
            lays_by: if g.kind.lives == LivesOn::Study { ByYear::NONE } else { ByYear::of(g.sums.lays_by) },
            one_home: crate::stakes::one_home(night.givens, g) as f32,
            single: ((women + men) as f32 - 2.0 * g.wed() as f32).max(0.0) / (women + men).max(1) as f32,
            loses: judging::ON.map(|on| g.fears(night.givens, night.day, on) as f32),
        }),
    }
}

/// Somebody has made and sold a thing that nobody here sold before.
pub(crate) fn first_of_its_kind(look: &Look, town: TownId, group: GroupId, good: GoodId, t: &TradeDone) -> Happening {
    let each = Price::from_f64(t.coin.to_f64() / t.amount.to_f64().max(1e-9));
    Happening {
        day: look.day,
        what: What::GoodFirst,
        of: vec![Thing::Good(good), Thing::Town(town), Thing::Group(group)],
        at: look.board.towns.get(town).map(|l| l.middle),
        said: Said::new("people.first_made").with(Arg::Good(good)).with(Arg::Town(town)),
        because: Some(Said::new("people.first_made.by_hand").with(Arg::Price(each))),
        weight: 0.2,
    }
}

/// Hungry people come from other towns on foot.
pub(crate) fn on_the_road(ctx: &Ctx, town: TownId, came: f64) -> Happening {
    Happening {
        day: ctx.day,
        what: What::OnTheRoad,
        of: vec![Thing::Town(town)],
        at: ctx.look.board.towns.get(town).map(|l| l.middle),
        said: Said::new("people.on_the_road").with(Arg::Town(town)).with(Arg::Number(came.round(), Unit::Count)),
        because: Some(Said::new("people.on_the_road.because")),
        weight: (came / 100.0) as f32,
    }
}

pub(crate) fn by_hand(look: &Look, town: TownId, people: i32) -> Happening {
    let key = if people > 0 { "people.by_hand.came" } else { "people.by_hand.left" };
    Happening {
        day: look.day,
        what: What::ByHand,
        of: vec![Thing::Town(town)],
        at: look.board.towns.get(town).map(|l| l.middle),
        said: Said::new(key).with(Arg::Number(people.unsigned_abs() as f64, Unit::Count)).with(Arg::Town(town)),
        because: None,
        weight: 0.5,
    }
}

// ---------------------------------------------------------------- cards

fn number(term: &'static str, value: impl Counted, of: Unit) -> Block {
    Block::Fact(Fact { term: Word::new(term), value: Value::number(value, of), parts: Vec::new(), measure: None })
}

pub(crate) fn card(me: &People, look: &Look, kit: &Kit, thing: Thing) -> Option<Card> {
    let ages = Ages::new(look.givens);
    let ctx = Ctx::new(*look, kit, &me.faces, &me.free.found, &ages).with(&me.studies);
    let blocks = match thing {
        Thing::Group(id) => group_card(me, &ctx, me.group(me.now(id))?),
        Thing::Trade(id) => trade_card(me, &ctx, id),
        Thing::Town(id) => town_card(me, &ctx, id)?,
        Thing::Want(id) => want_card(me, &ctx, id),
        _ => return None,
    };
    Some(Card { of: thing, blocks })
}

/// From what the people of a town live: whose hours go where, and which part of all that comes in
/// is wages, their own ground, a bench, or rents and shares.
fn town_card(me: &People, ctx: &Ctx, id: TownId) -> Option<Vec<Block>> {
    let town = me.towns.get(id.index()).filter(|t| !t.gone && !t.groups.is_empty())?;
    let day = town.times.day_hours.max(1.0);
    let (mut hired, mut ground, mut bench, mut idle, mut shop) = (0.0, 0.0, 0.0, 0.0, 0.0);
    let (mut wages, mut fields, mut made, mut rents, mut shops) = (0.0, 0.0, 0.0, 0.0, 0.0);
    for g in &town.groups {
        let [own, other] = g.at_work();
        hired += (own + other) as f64;
        ground += g.on_ground().iter().sum::<f64>();
        bench += g.at_benches() / books::WORKING_DAYS as f64;
        idle += g.idle();
        shop += g.in_shops().iter().sum::<f32>() as f64;
        // What their ground has brought stands among what they sold.
        let brings = ctx.look.board.holds(g.id).map_or(0.0, |h| h.brings.to_f64().0).min(g.sums.income[SALES] as f64);
        wages += g.sums.income[WAGES] as f64;
        fields += brings;
        // So does what masters take home.
        let shop = g.from_shops().min(g.sums.income[SALES] as f64 - brings);
        shops += shop;
        made += g.sums.income[SALES] as f64 - brings - shop;
        rents += (g.sums.income[RENTS] + g.sums.income[SHARES]) as f64;
    }
    let shares = |parts: &[(&'static str, f64)]| parts.iter().copied().filter(|p| p.1 > 0.0).map(|(w, n)| (Said::new(w), n)).collect::<Vec<_>>();
    let mut blocks = vec![
        Block::Heading(Word::new("people.card.live_from")),
        Block::Shares { term: Word::new("people.card.hours_go"), parts: shares(&[("people.from.hire", hired / day), ("people.from.shop", shop / day), ("people.from.ground", ground / day), ("people.from.bench", bench / day), ("people.from.none", idle / day)]) },
        Block::Shares { term: Word::new("people.card.comes_in"), parts: shares(&[("people.from.hire", wages), ("people.from.shop", shops), ("people.from.ground", fields), ("people.from.bench", made), ("people.from.rents", rents)]) },
    ];
    let year = cost::year(&ctx.look, id);
    blocks.push(Block::Heading(Word::new("people.card.year")));
    blocks.push(number("people.card.worked_day", year.hours as f64, Unit::Hours));
    blocks.push(Block::Fact(Fact { term: Word::new("people.card.year_hours"), value: Value::Number(year.all().0, Unit::Hours), parts: Vec::new(), measure: Some(Word::new("work_hours")) }));
    let sundays = rate::YEAR - cost::WORK_DAYS;
    let days = [("people.year.worked", year.days()), ("people.year.sundays", sundays), ("people.year.church", year.church as f64), ("people.year.mondays", year.mondays as f64), ("people.year.saturdays", year.saturdays as f64), ("people.year.holidays", year.holidays as f64)];
    blocks.push(Block::Shares { term: Word::new("people.card.days"), parts: days.into_iter().filter(|p| p.1 >= 0.5).map(|(w, n)| (Said::new(w).with(Arg::Number(n.round(), Unit::Count)), n)).collect() });
    blocks.extend(getting_about(town));
    blocks.extend(school(ctx, town));
    blocks.extend(homes(ctx, town));
    blocks.extend(deaths(town));
    blocks.extend(comings(town));
    blocks.extend(alive(ctx, town, id));
    Some(blocks)
}

/// Who can read here, and of the children of an age for the first school how many learn, how, and what
/// keeps the others from it.
fn school(ctx: &Ctx, town: &Town) -> Vec<Block> {
    let (from, high) = (ctx.given(&SCHOOL_FROM), ctx.given(&HIGH_FROM));
    let price = town.shelf.school(ctx.kit, FIRST);
    let [mut free, mut bought, mut vain, mut dear, mut no_use] = [0.0f64; 5];
    // Of those who would send theirs and get no lessons, the part that has asked at what a lesson costs here. Who goes hungry, or has only the
    // bread of the next weeks in his purse, does not ask, and it is not for want of a dame that his children stay
    // at home.
    let line = ctx.kit.schools[FIRST].map(|h| &ctx.look.board.wares[(town.id, ctx.kit.goods[h as usize].ware)]);
    let (sold, lacking) = line.map_or((ByMonth::NONE, ByMonth::NONE), |l| (l.sold.to_f64(), l.users_lack().to_f64()));
    let should = ByYear::of(town.groups.iter().map(|g| g.sums.school_need[FIRST] as f64).sum::<f64>()).a_month();
    let asks = if should > sold { (lacking / (should - sold)).min(1.0) } else { 1.0 };
    for g in &town.groups {
        let small = |k: &&crate::group::Kid| (from..high).contains(&ctx.age(k.born));
        let all: f64 = g.kids.iter().filter(small).map(|k| (k.n[0] + k.n[1]) as f64).sum();
        // What the lessons of all of them would cost, against what these families could spare.
        let pays = price.is_some_and(|p| crate::learning::can_spare(ctx, g) >= all * p * ctx.given(&SCHOOL_MONTHS));
        for k in g.kids.iter().filter(small) {
            let (age, n) = (ctx.age(k.born), (k.n[0] + k.n[1]) as f64);
            let place = crate::learning::paid(town, age);
            free += n * place;
            let rest = n * (1.0 - place);
            if crate::learning::at_school(ctx, town, g, k) {
                let got = g.habits.school_got[FIRST] as f64;
                bought += rest * got;
                vain += rest * (1.0 - got) * asks;
                dear += rest * (1.0 - got) * (1.0 - asks);
            } else if pays {
                no_use += rest;
            } else {
                dear += rest;
            }
        }
    }
    let mut blocks = vec![
        Block::Heading(Word::new("people.card.school")),
        Block::Fact(Fact { term: Word::new("people.card.reads"), value: Value::Number(town.line.schooled as f64, Unit::Share), parts: Vec::new(), measure: Some(Word::new("schooled")) }),
    ];
    let of = [("people.school.free", free), ("people.school.bought", bought), ("people.school.vain", vain), ("people.school.dear", dear), ("people.school.no_use", no_use)];
    let parts: Vec<(Said, f64)> = of.into_iter().filter(|p| p.1 >= 0.5).map(|(w, n)| (Said::new(w), n)).collect();
    if !parts.is_empty() { blocks.push(Block::Shares { term: Word::new("people.card.children_learn"), parts }); }
    if let Some(p) = price { blocks.push(number(if town.shelf.price(ctx.kit.schools[FIRST].map_or(0, |h| h as usize)).is_some() { "people.card.lesson" } else { "people.card.lesson_would" }, p, Unit::PoundsEach)); }
    blocks
}

/// The hours in which its people are on the way to somewhere, and how far these lead.
fn getting_about(town: &Town) -> Vec<Block> {
    let a = &town.line.about;
    if a.kmh <= 0.0 { return Vec::new(); }
    let to = ["people.about.work", "people.about.market", "people.about.school", "people.about.kin"];
    vec![
        Block::Heading(Word::new("people.card.about")),
        number("people.card.about_km", a.km.to_f64().0, Unit::Kilometres),
        number("people.card.about_pace", a.kmh as f64, Unit::Kilometres),
        number("people.card.about_rides", a.rides as f64, Unit::Share),
        Block::Shares { term: Word::new("people.card.about_hours"), parts: to.into_iter().zip(a.goes).filter(|p| p.1 > 0.0).map(|(w, n)| (Said::new(w), n as f64)).collect() },
    ]
}

/// What a group earns, eats, owns and lacks, and what it is thinking of.
fn group_card(me: &People, ctx: &Ctx, g: &Group) -> Vec<Block> {
    let kit = ctx.kit;
    let town = &me.towns[g.kind.town.index()];
    let heads = g.heads().max(1) as f64;
    let mut blocks = vec![Block::Heading(Word::new("people.card.living"))];

    let from: Vec<(Word, f64)> = [(WAGES, "people.income.wages"), (SALES, "people.income.sales"), (RENTS, "people.income.rents"), (SHARES, "people.income.shares"), (RELIEF, "people.income.relief")]
        .into_iter()
        .filter(|(n, _)| g.sums.income[*n] > 0.0)
        .map(|(n, key)| (Word::new(key), g.sums.income[n] as f64 / heads))
        .chain((g.sums.taken > 0.0).then(|| (Word::new("people.income.taken"), -(g.sums.taken as f64) / heads)))
        .collect();
    blocks.push(Block::Fact(Fact { term: Word::new("people.card.income"), value: Value::Number(g.net() / heads, Unit::PoundsAYear), parts: from, measure: Some(Word::new("income")) }));
    blocks.push(number("people.card.life", g.means.life as f64, Unit::Ratio));
    blocks.push(number("people.card.childhood", g.means.childhood as f64, Unit::Ratio));

    // Where the purse goes, want by want.
    let spent = lays_out(ctx, town, g, g.sums.spends as f64).wants;
    let mut spent: Vec<(Said, f64)> = spent.into_iter().enumerate().filter(|s| s.1 > 0.0).map(|(w, coin)| (Said::new("people.want").with(Arg::Want(WantId::new(w))), coin)).collect();
    spent.sort_by(|a, b| b.1.total_cmp(&a.1));
    blocks.push(Block::Shares { term: Word::new("people.card.purse"), parts: spent });

    if g.sums.spends > 0.0 {
        for (term, out) in ["people.card.last_shilling", "people.card.next_shilling"].into_iter().zip(last_and_next(ctx, town, g, g.sums.spends as f64)) {
            let parts = in_goods(ctx, town, &out);
            if !parts.is_empty() { blocks.push(Block::Shares { term: Word::new(term), parts }); }
        }
    }

    if let Some(food) = kit.food {
        blocks.push(number("people.card.food", g.means.body as f64, Unit::Ratio));
        let fit = crate::using::fit(ctx, g);
        if fit < 0.995 { blocks.push(number("people.card.fit", fit, Unit::Share)); }
        if g.means.body < 1.0 {
            let lacks = kit.wants[food].least * mouths(g) * (1.0 - g.means.body as f64);
            blocks.push(number("people.card.lacks", lacks / heads, Unit::PerHead));
        }
    }

    if let Some(h) = ctx.look.board.holds(g.id).filter(|h| h.ha > 0.01 || h.beasts > 0.0) {
        let homes = g.hearths().max(1.0);
        blocks.push(Block::Heading(Word::new("people.card.ground")));
        blocks.push(Block::Fact(Fact {
            term: Word::new("people.card.holds"),
            value: Value::Number(h.ha as f64 / homes, Unit::Hectares),
            parts: vec![(Word::new("people.ground.own"), h.owned as f64 / homes), (Word::new("people.ground.let"), (h.ha - h.owned).max(0.0) as f64 / homes)],
            measure: None,
        }));
        blocks.push(number("people.card.ground_worth", h.worth as f64 / homes, Unit::Pounds));
        blocks.push(number("people.card.ground_brings", h.brings.to_f64() / heads, Unit::Pounds));
        blocks.push(number("people.card.ground_feeds", g.sums.own.food as f64, Unit::Share));
        blocks.push(number("people.card.ground_kept", h.care as f64, Unit::Share));
    }

    blocks.extend(crate::stores::card(ctx, town, g));
    blocks.extend(crate::placed::card(ctx, g));

    if g.wed() > 0 {
        let women = g.women().max(1) as f64;
        blocks.push(Block::Heading(Word::new("people.card.homes")));
        blocks.push(Block::Fact(Fact {
            term: Word::new("people.card.couples"),
            value: Value::Number(g.wed() as f64 / women, Unit::Share),
            parts: if g.widows() > 0 { vec![(Word::new("people.card.widows"), g.widows() as f64 / women)] } else { Vec::new() },
            measure: None,
        }));
        // Only as long as many of them are still to marry.
        if g.mean_age(ctx.now) < 40.0 { blocks.push(number("people.card.ready", crate::couples::means(ctx, town, g), Unit::Ratio)); }
        blocks.push(number("people.card.wish", g.means.wish as f64, Unit::Ratio));
        blocks.push(number("people.card.child_costs", g.means.child_costs as f64, Unit::Share));
        if g.means.plans > 0.005 { blocks.push(number("people.card.plans", g.means.plans as f64, Unit::Share)); }
    }

    blocks.push(Block::Heading(Word::new("people.card.work")));
    let days = |hours: f32| hours as f64 / town.times.day_hours.max(1.0);
    let (all, away) = (g.at_work(), crate::season::at_work_away(ctx, g));
    let here = |n: usize| (all[n] - away[n] as f32).max(0.0);
    let bench = g.at_benches() as f32 / books::WORKING_DAYS as f32;
    blocks.push(Block::Shares {
        term: Word::new("people.card.hours"),
        parts: vec![
            (Said::new("people.hours.shop"), days(g.in_shops().iter().sum())),
            (Said::new("people.hours.trade"), days(here(0))),
            (Said::new("people.hours.other"), days(here(1))),
            (Said::new("people.hours.away"), days(away.iter().sum::<f64>() as f32)),
            (Said::new("people.hours.bench"), days(bench)),
            (Said::new("people.hours.ground"), days(g.on_ground().iter().sum::<f64>() as f32)),
            (Said::new("people.hours.house"), days(g.sums.able.house)),
            (Said::new("people.hours.idle"), days(g.idle() as f32)),
        ],
    });
    blocks.extend(crate::shop::card(ctx, g));
    // What most of them make first.
    let mut benches: Vec<&crate::making::Bench> = g.sums.benches.iter().filter(|b| b.hours > 0.0 || b.seats > 0.0).collect();
    benches.sort_by(|a, b| b.hours.total_cmp(&a.hours));
    for (b, first) in benches.into_iter().filter_map(|b| Some((b, b.steps.first()?))) {
        blocks.push(Block::Fact(Fact {
            term: Word::new("people.card.bench"),
            value: Value::Said(made(b, first.gives[0].0)),
            parts: vec![(Word::new("people.bench.an_hour"), b.an_hour())],
            measure: None,
        }));
    }
    if let Some(t) = g.kind.trade {
        let [strength, places, open] = pay_gap(ctx, town, t);
        blocks.push(Block::Fact(Fact {
            term: Word::new("people.card.her_pay"),
            value: Value::Number(strength * places * open, Unit::Ratio),
            parts: vec![(Word::new("people.her_pay.strength"), strength), (Word::new("people.her_pay.places"), places), (Word::new("people.her_pay.closed"), open)],
            measure: None,
        }));
    }
    // What they turn to where their own trade has no place, or who have none.
    let turns_to = |t: TradeId| Value::Said(Said::new("people.trade_is").with(Arg::Trade(t)));
    if let Some(t) = g.habits.other.filter(|t| g.sums.able.other > 0.0 && Some(*t) != g.kind.trade) { blocks.push(Block::Fact(Fact { term: Word::new("people.card.falls_back"), value: turns_to(t), parts: Vec::new(), measure: None })); }
    if let Some(t) = g.habits.hers.filter(|t| g.sums.able.her_part > 0.0 && Some(*t) != g.habits.other) { blocks.push(Block::Fact(Fact { term: Word::new("people.card.hers_falls_back"), value: turns_to(t), parts: Vec::new(), measure: None })); }
    blocks.push(number("people.card.kept", g.sums.able.kept as f64, Unit::Share));
    blocks.push(number("people.card.rest", crate::working::rest(town.times.rest, g), Unit::Pounds));
    if town.land.place > 0.0 {
        blocks.push(number("people.card.own_land", town.land.hour * town.land.place, Unit::Pounds));
    }

    // What became of those who have grown up and gone.
    if !g.sent.is_empty() {
        let mut sent = g.sent.clone();
        sent.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        let parts = sent.iter().map(|(t, n)| (t.map_or_else(|| Said::new("people.sent.else"), |t| Said::new("people.trade_is").with(Arg::Trade(t))), *n as f64)).collect();
        blocks.push(Block::Shares { term: Word::new("people.card.sent"), parts });
    }

    // What the children are learning.
    let mut learning: Vec<(Said, f64)> = Vec::new();
    for k in &g.kids {
        let said = match k.trade {
            Some(t) => Said::new("people.learns").with(Arg::Trade(t)),
            None if crate::learning::at_school(ctx, town, g, k) => Said::new("people.at_school"),
            None => continue,
        };
        let n = (k.n[0] + k.n[1]) as f64;
        match learning.iter_mut().find(|l| l.0 == said) {
            Some(l) => l.1 += n,
            None => learning.push((said, n)),
        }
    }
    if !learning.is_empty() {
        learning.sort_by(|a, b| b.1.total_cmp(&a.1));
        blocks.push(Block::Shares { term: Word::new("people.card.children"), parts: learning });
    }
    blocks.push(number("people.card.school_to", g.habits.school_to as f64, Unit::Years));
    roofs(ctx, g, &mut blocks);

    let mut kin: Vec<(TownId, f64)> = town.kin.clone();
    kin.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    kin.truncate(4);
    if !kin.is_empty() {
        blocks.push(Block::Links {
            term: Word::new("people.card.kin"),
            to: kin.into_iter().map(|(t, n)| (Thing::Town(t), Some(Said::new("people.kin.many").with(Arg::Number(n, Unit::Count))))).collect(),
        });
    }
    blocks.extend(cost::card_on_trust(&ctx.look, g.party()));
    blocks.push(Block::Story);
    blocks
}

/// Whose roof is over them: rooms of their own on the farm and in the street, those they rent, whoever has to
/// lodge or has nothing, and the house that they are putting up.
fn roofs(ctx: &Ctx, g: &Group, blocks: &mut Vec<Block>) {
    let r = &g.sums.roofs;
    blocks.push(Block::Heading(Word::new("people.card.roofs")));
    let parts: Vec<(&str, f64)> = [("people.card.rooms.farm", r.farm[0]), ("people.card.rooms.street", r.street[0]), ("people.card.rooms.rented", (g.sums.rooms - r.rooms()).max(0.0))].into_iter().map(|p| (p.0, p.1.round() as f64)).filter(|p| p.1 >= 1.0).collect();
    blocks.push(number("people.card.rooms", g.sums.rooms.round() as f64, Unit::Count));
    if !parts.is_empty() { blocks.push(Block::Shares { term: Word::new("people.card.rooms.whose"), parts: parts.into_iter().map(|p| (Said::new(p.0), p.1)).collect() }); }
    if r.lodged >= 1.0 { blocks.push(number("people.card.lodged", r.lodged.round() as f64, Unit::Count)); }
    if let Some(since) = r.since { blocks.push(Block::Fact(Fact { term: Word::new("people.card.roofless"), value: Value::Said(Said::new("people.card.roofless.since").with(Arg::Number(r.out.round() as f64, Unit::Count)).with(Arg::Day(since))), parts: Vec::new(), measure: None })); }
    if let Some(build) = r.builds {
        let hours = ctx.look.board.cabins.get(g.kind.town).and_then(|c| c.iter().find(|c| c.build == build)).map_or(0.0, |c| c.hours);
        blocks.push(Block::Fact(Fact { term: Word::new("people.card.builds"), value: Value::Said(Said::new("people.card.builds.what").with(Arg::Build(build)).with(Arg::Number((r.raises - r.mends).max(0.0).round() as f64, Unit::Count)).with(Arg::Number(hours.round() as f64, Unit::Count))), parts: Vec::new(), measure: None }));
    }
}

/// Coin laid out for each want, by the goods that it goes for: the most of them by name, and the rest
/// in one.
fn in_goods(ctx: &Ctx, town: &Town, out: &LaidOut) -> Vec<(Said, f64)> {
    const NAMED: usize = 8;
    let mut parts: Vec<(Said, f64)> = Vec::new();
    for (w, pounds) in out.wants.iter().enumerate().filter(|x| *x.1 > 0.0) {
        if Some(w) == ctx.kit.room {
            parts.push((Said::new("people.want").with(Arg::Want(WantId::new(w))), *pounds));
            continue;
        }
        for (h, part) in town.shelf.goes_on(ctx, w) {
            let said = Said::new("people.good").with(Arg::Good(ctx.kit.goods[h].good));
            match parts.iter_mut().find(|p| p.0 == said) { Some(p) => p.1 += pounds * part, None => parts.push((said, pounds * part)) }
        }
    }
    if out.put_by > 0.0 { parts.push((Said::new("people.put_by"), out.put_by)); }
    parts.sort_by(|a, b| b.1.total_cmp(&a.1));
    let all: f64 = parts.iter().map(|p| p.1).sum();
    if all <= 0.0 { return Vec::new(); }
    let rest: f64 = parts.iter().skip(NAMED).map(|p| p.1).sum();
    parts.truncate(NAMED);
    if rest > 0.0 { parts.push((Said::new("people.else"), rest)); }
    parts
}

/// Who lives with whom, how many children they have, and why not more or fewer than people had when a
/// home was set up in the ordinary run of things.
fn homes(ctx: &Ctx, town: &Town) -> Vec<Block> {
    let h = &town.line.homes;
    if h.wed <= 0.0 { return Vec::new(); }
    let share = |term: &'static str, n: f32| number(term, n as f64, Unit::Share);
    let mut blocks = vec![Block::Heading(Word::new("people.card.homes")), share("people.card.wed", h.wed)];
    if town.line.in_a_year[8].is_some() { blocks.push(number("people.card.wed_at", h.wed_at as f64, Unit::Years)); }
    blocks.push(Block::Fact(Fact { term: Word::new("people.card.why_wed"), value: Value::Said(why_wed(h)), parts: Vec::new(), measure: None }));
    if h.widows > 0.005 { blocks.push(share("people.card.widows", h.widows)); }
    blocks.push(Block::Fact(Fact { term: Word::new("people.card.born"), value: Value::Number(h.born as f64, Unit::Ratio), parts: vec![(Word::new("people.card.wish"), h.wish as f64)], measure: Some(Word::new("born_to")) }));
    blocks.push(Block::Fact(Fact { term: Word::new("people.card.why_born"), value: Value::Said(why_born(ctx, h, town.times.planned)), parts: Vec::new(), measure: None }));
    blocks.push(share("people.card.child_costs", h.child_costs));
    if h.plans > 0.005 { blocks.push(share("people.card.plans", h.plans)); }
    blocks
}

/// Why people marry sooner or later than they used to.
fn why_wed(h: &board::HomesLine) -> Said {
    let r = h.ready as f64;
    let key = if r < 0.5 { "people.wed.cannot" } else if r < 0.85 { "people.wed.waits" } else if r < 1.25 { "people.wed.ordinary" } else { "people.wed.easily" };
    Said::new(key).with(Arg::Number(h.wed_at as f64, Unit::Years))
}

/// What of all that moves births has moved them most here, beside a country in which people marry as
/// they did about 1700 and children come as they come.
fn why_born(ctx: &Ctx, h: &board::HomesLine, known: bool) -> Said {
    let usual = ctx.ages.lived[20..45].iter().map(|l| l[0]).sum::<f64>() / 25.0;
    // Each as the part of the births it takes away or adds.
    let put_off = h.put_off as f64;
    let marries = 1.0 - (h.wed as f64 / usual).clamp(0.0, 2.0);
    // What the couples who plan do without, of the children that would come and live.
    let comes: f64 = ctx.ages.natural[25..].iter().sum::<f64>() * ctx.given(&LIVED_BEFORE);
    let plans = h.plans as f64 * (1.0 - h.wish as f64 / comes).max(0.0);
    let causes = [(put_off, "people.born.hungry"), (-put_off, "people.born.come_back"), (marries, "people.born.few_wed"), (-marries, "people.born.many_wed"), (plans, "people.born.plan")];
    match causes.into_iter().max_by(|a, b| a.0.total_cmp(&b.0)) {
        Some((much, key)) if much > 0.07 => Said::new(key).with(Arg::Number(much, Unit::Share)),
        _ => Said::new(if known { "people.born.as_they_come_known" } else { "people.born.as_they_come" }),
    }
}

/// What people die of here, by cause, and how many of a thousand a year.
fn deaths(town: &Town) -> Vec<Block> {
    let l = &town.line;
    let (all, people) = (l.dead_of.iter().map(|n| n.to_f64().0).sum::<f64>(), l.ages.iter().flatten().map(|n| *n as f64).sum::<f64>());
    if all < 1.0 || people <= 0.0 { return Vec::new(); }
    let mut of: Vec<(Said, f64)> = board::DIES_OF.iter().zip(l.dead_of).filter(|(_, n)| n.is_some()).map(|(d, n)| (Said::new(Word::from(format!("dies_of.{d}"))), n.to_f64().0)).collect();
    of.sort_by(|a, b| b.1.total_cmp(&a.1));
    let mut blocks = vec![
        Block::Heading(Word::new("people.card.deaths")),
        Block::Fact(Fact { term: Word::new("people.card.died"), value: Value::Number(all / people, Unit::ShareAYear), parts: Vec::new(), measure: Some(Word::new("deaths")) }),
        Block::Shares { term: Word::new("people.card.dies_of"), parts: of },
    ];
    let [born, died] = l.in_streets.map(|n| n.to_f64().0);
    if born + died >= 1.0 { blocks.push(Block::Fact(Fact { term: Word::new("people.card.streets"), value: Value::Said(Said::new("people.card.streets.of").with(Arg::Number(born.round(), Unit::Count)).with(Arg::Number(died.round(), Unit::Count))), parts: Vec::new(), measure: None })); }
    if town.smoke > 50.0 { blocks.push(number("people.card.smoke", town.smoke, Unit::Tonnes)); }
    blocks
}

/// Who came in the last year, from where and why, and who went.
fn comings(town: &Town) -> Vec<Block> {
    let [_, _, came, left, landed, sailed, back, by_road, _] = town.line.in_a_year.map(|n| n.0);
    if came + left + landed < 1.0 { return Vec::new(); }
    let some = |parts: Vec<(&'static str, f32)>| parts.into_iter().filter(|p| p.1 >= 0.5).map(|(w, n)| (Said::new(w), n as f64)).collect::<Vec<_>>();
    let mut blocks = vec![Block::Heading(Word::new("people.card.comings"))];
    // Those who came home by ship are among those who landed.
    let kin_back = back.min(came);
    let came_parts = some(vec![("people.came.better", (came - kin_back - by_road).max(0.0)), ("people.came.back", back), ("people.came.by_road", by_road), ("people.came.settlers", (landed - (back - kin_back)).max(0.0))]);
    if !came_parts.is_empty() {
        blocks.push(number("people.card.came", (came + landed).round() as f64, Unit::Count));
        blocks.push(Block::Shares { term: Word::new("people.card.came_why"), parts: came_parts });
    }
    let left_parts = some(vec![("people.left.towns", (left - sailed).max(0.0)), ("people.left.by_ship", sailed)]);
    if !left_parts.is_empty() {
        blocks.push(number("people.card.left", left.round() as f64, Unit::Count));
        blocks.push(Block::Shares { term: Word::new("people.card.left_where"), parts: left_parts });
    }
    if town.line.homes.away >= 1.0 { blocks.push(number("people.card.away_for_work", town.line.homes.away as f64, Unit::Count)); }
    let mut from: Vec<(TownId, f64)> = town.roots.clone();
    from.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    from.truncate(4);
    if !from.is_empty() {
        blocks.push(Block::Links { term: Word::new("people.card.roots"), to: from.into_iter().map(|(t, n)| (Thing::Town(t), Some(Said::new("people.kin.many").with(Arg::Number(n, Unit::Count))))).collect() });
    }
    blocks
}

/// What keeps the people of a town alive, what goes about there, and who studies.
fn alive(ctx: &Ctx, town: &crate::town::Town, id: TownId) -> Vec<Block> {
    let mut blocks = vec![Block::Heading(Word::new("people.card.alive"))];
    let share = |term: &'static str, value: f64| number(term, value, Unit::Share);
    if town.water > 0.0 { blocks.push(share("people.card.water", town.water)); }
    if town.drains > 0.0 { blocks.push(share("people.card.drains", town.drains)); }
    for (s, f) in ctx.look.facts.sicknesses.iter().zip(&town.fevers).filter(|(_, f)| f.now > 0.0) {
        blocks.push(Block::Fact(Fact {
            term: Word::new("people.card.goes_about"),
            value: Value::Said(Said::new("people.sickness.now").with(Arg::Phrase(crate::sickness::word(s)))),
            parts: vec![(Word::new("people.card.bad"), f.now), (Word::new("people.card.safe"), 1.0 - (1.0 - f.immune) * (1.0 - f.held))],
            measure: None,
        }));
    }
    let studies: Vec<(Said, f64)> = ctx.studies.under_way.iter().filter(|s| s.at == id).fold(Vec::new(), |mut all: Vec<(TradeId, f64)>, s| {
        let n = (s.n[0] + s.n[1]) as f64;
        match all.iter_mut().find(|a| a.0 == s.trade) { Some(a) => a.1 += n, None => all.push((s.trade, n)) }
        all
    }).into_iter().map(|(t, n)| (Said::new("people.learns").with(Arg::Trade(t)), n)).collect();
    if !studies.is_empty() { blocks.push(Block::Shares { term: Word::new("people.card.students"), parts: studies }); }
    let [_, away] = crate::studies::counted(ctx, id);
    if away > 0 { blocks.push(number("people.card.away", away as f64, Unit::Count)); }
    // How many have had each thing that heals. These are no parts of one whole: somebody may have had
    // all of them, or none.
    let had = crate::cures::reach_in(ctx, &town.groups);
    let heals = ctx.kit.heals.iter().zip(&had).filter(|(_, r)| **r > 0.005).map(|(h, r)| {
        let name = &ctx.look.facts.goods[ctx.kit.goods[*h as usize].good].name;
        Block::Fact(Fact { term: Word::from(format!("good.{name}")), value: Value::Number(*r, Unit::Share), parts: Vec::new(), measure: None })
    });
    let heals: Vec<Block> = heals.collect();
    if blocks.len() == 1 { blocks.clear(); }
    if !heals.is_empty() {
        blocks.push(Block::Heading(Word::new("people.card.heals")));
        blocks.extend(heals);
    }
    blocks
}

/// A trade in the region: who has it, who learns it, and where it pays.
fn trade_card(me: &People, ctx: &Ctx, id: TradeId) -> Vec<Block> {
    let t = ctx.kit.trade(id);
    let alive = || me.towns.iter().filter(|t| !t.gone && !t.groups.is_empty());
    let sum = |f: &dyn Fn(&Town) -> f64| alive().map(f).sum::<f64>();
    let day = cost::usual_day(ctx.look.givens, ctx.look.board);
    let hands = sum(&|t| t.trades[id.index()].hands / t.times.day_hours.max(1.0));
    let learners = sum(&|t| t.trades[id.index()].learners / t.times.day_hours.max(1.0));
    let places = sum(&|t| (t.trades[id.index()].jobs + t.trades[id.index()].short) / t.times.day_hours.max(1.0));
    let mut blocks = vec![
        Block::Fact(Fact {
            term: Word::new("people.trade.years"),
            value: Value::Number(t.school + t.work, Unit::Years),
            parts: vec![(Word::new("people.trade.school"), t.school), (Word::new("people.trade.beside"), t.work)],
            measure: None,
        }),
        number("people.trade.hands", hands, Unit::Count),
        number("people.trade.learners", learners, Unit::Count),
        number("people.trade.places", places, Unit::Count),
        number("people.trade.woman", crate::hours::by_strength(ctx, t.strength), Unit::Ratio),
        number("people.trade.day", day, Unit::Hours),
    ];
    let mut best: Vec<(TownId, f64)> = alive().filter(|t| t.trades[id.index()].seen).map(|t| (t.id, t.trades[id.index()].hour)).collect();
    best.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    best.truncate(5);
    if !best.is_empty() {
        blocks.push(Block::Links {
            term: Word::new("people.trade.pays_best"),
            to: best.into_iter().map(|(t, p)| (Thing::Town(t), Some(Said::new("people.trade.an_hour").with(Arg::Number(p, Unit::PoundsAnHour))))).collect(),
        });
    }
    blocks
}

/// A want in the region: how well it is met by those who live in each way, and what serves
/// it most.
fn want_card(me: &People, ctx: &Ctx, id: WantId) -> Vec<Block> {
    let w = id.index();
    let Some(want) = ctx.kit.wants.get(w) else { return Vec::new() };
    let mut kinds = [(0.0f64, 0.0f64); board::LIVINGS.len()];
    let mut served = vec![0.0f64; want.goods.len()];
    let mut short = 0.0;
    for t in me.towns.iter().filter(|t| !t.gone) {
        let mut units = 0.0;
        for g in &t.groups {
            let k = &mut kinds[g.kind.lives as usize];
            k.0 += g.sums.wants[w].had as f64;
            k.1 += g.sums.wants[w].heads as f64;
            units += g.sums.wants[w].had as f64;
            if want.least > 0.0 && (g.sums.wants[w].had as f64) < want.least * g.sums.wants[w].heads as f64 * 0.98 {
                short += g.heads() as f64;
            }
        }
        for (n, &h) in want.goods.iter().enumerate() {
            let o = &t.shelf.offers.get(h as usize).copied().unwrap_or_default();
            let all = t.shelf.aisles.get(w).map_or(0.0, |a| a.units);
            if o.sure > 0.0 && all > 0.0 && t.shelf.main(ctx.kit, h as usize).is_some_and(|m| m.0 == w) {
                served[n] += units * o.asked * o.sure / all;
            }
        }
    }
    let names = ["people.lives.land", "people.lives.shopwork", "people.lives.office", "people.lives.business", "people.lives.property", "people.lives.savings", "people.lives.study"];
    let met = kinds.iter().zip(names).filter(|(k, _)| k.1 > 0.0).map(|(k, name)| (Said::new(name), k.0 / k.1 / want.enough)).collect();
    let mut goods: Vec<(Said, f64)> = want.goods.iter().zip(served).filter(|(_, n)| *n > 0.0).map(|(h, n)| (Said::new("people.good").with(Arg::Good(ctx.kit.goods[*h as usize].good)), n)).collect();
    goods.sort_by(|a, b| b.1.total_cmp(&a.1));
    vec![
        Block::Bars { term: Word::new("people.want.met"), parts: met },
        Block::Shares { term: Word::new("people.want.served"), parts: goods },
        number("people.want.short", short, Unit::Count),
    ]
}

// ---------------------------------------------------------------- what they have in mind

/// The figures behind what a group does, for `iso-run follow`.
pub(crate) fn thinks(me: &People, look: &Look, who: Party) -> Vec<(String, f64)> {
    let Party::Group(id) = who else { return Vec::new() };
    let Some(g) = me.group(me.now(id)) else { return Vec::new() };
    let town = &me.towns[g.kind.town.index()];
    let [own, other] = g.at_work();
    let free = g.free();
    let (kit, ages) = (me.kit.clone().unwrap_or_else(|| std::sync::Arc::new(Kit::new(look.facts, look.givens))), Ages::new(look.givens));
    let ctx = Ctx::new(*look, &kit, &me.faces, &me.free.found, &ages);
    let work = crate::hours::housework(&ctx, town, g);
    let mut out: Vec<(String, f64)> = vec![
        ("mouths".into(), g.sums.mouths as f64),
        ("ln_worth".into(), g.habits.ln_worth),
        ("poor".into(), g.habits.poor as u8 as f64),
        ("body".into(), g.means.body as f64),
        ("life".into(), g.means.life as f64),
        ("childhood".into(), g.means.childhood as f64),
        ("income".into(), g.net()),
        ("rent".into(), g.sums.rent as f64),
        ("rooms".into(), g.sums.rooms as f64),
        ("hours.own".into(), own as f64),
        ("hours.other".into(), other as f64),
        ("free.own".into(), free[0] as f64),
        ("free.other".into(), free[1] as f64),
        ("kitchen".into(), g.sums.able.kitchen as f64),
        ("able.own".into(), g.sums.able.own as f64),
        ("able.other".into(), g.sums.able.other as f64),
        ("able.house".into(), g.sums.able.house as f64),
        ("able.hands".into(), g.sums.able.hands as f64),
        ("idle_weeks".into(), g.habits.idle_weeks as f64),
        ("own.hours".into(), g.on_ground().iter().sum::<f64>()),
        ("own.idle".into(), g.idle()),
        ("own.food".into(), g.sums.own.food as f64),
        ("own.over".into(), g.sums.own.over as f64),
        ("own.misses".into(), g.sums.own.misses as f64),
        ("own.hour".into(), g.sums.own.hour as f64),
        ("own.ha".into(), look.board.holds(g.id).map_or(0.0, |h| h.ha as f64)),
        ("own.owned".into(), look.board.holds(g.id).map_or(0.0, |h| h.owned as f64)),
        ("own.beasts".into(), look.board.holds(g.id).map_or(0.0, |h| h.beasts as f64)),
        ("own.care".into(), look.board.holds(g.id).map_or(0.0, |h| h.care as f64)),
        ("own.brings".into(), look.board.holds(g.id).map_or(0.0, |h| h.brings.to_f64().0)),
        ("own.asks".into(), look.board.holds(g.id).map_or(0.0, |h| h.asks() as f64)),
        ("own.due".into(), look.board.holds(g.id).map_or(0.0, |h| h.due as f64)),
        ("patience".into(), g.temper.patience()),
        ("bold".into(), g.temper.bold),
        ("hopes".into(), g.temper.hopes),
        ("out".into(), g.holds.placed.iter().map(|p| p.coin.to_f64()).sum()),
        ("out.shares".into(), g.holds.placed.iter().filter(|p| p.on == judging::On::Share).map(|p| p.coin.to_f64()).sum()),
        ("lost.shares".into(), g.lived.lost(look.givens, look.day, judging::On::Share)),
        ("fears.safe".into(), g.fears(look.givens, look.day, judging::On::Safe)),
        ("fears.venture".into(), g.fears(look.givens, look.day, judging::On::Venture)),
        ("fears.share".into(), g.fears(look.givens, look.day, judging::On::Share)),
        ("rest".into(), crate::working::rest(town.times.rest, g)),
        ("rests".into(), g.habits.rests as f64),
        ("shop.masters".into(), g.masters()),
        ("shop.hours".into(), g.in_shops().iter().sum::<f32>() as f64),
        ("bench.hours".into(), g.at_benches()),
        ("bench.an_hour".into(), g.habits.bench_hour as f64),
        ("bench.spare".into(), crate::making::spare_hours(g)),
        ("bare".into(), town.shelf.bare * mouths(g)),
        ("wed".into(), g.wed() as f64 / (g.women() as f64).max(1.0)),
        ("widows".into(), g.widows() as f64 / (g.women() as f64).max(1.0)),
        ("lives_on".into(), town.living.cost().unwrap_or(0.0)),
        ("ready".into(), crate::couples::means(&ctx, town, g)),
        ("ready.home".into(), crate::couples::why_ready(&ctx, town, g)[0]),
        ("ready.hope".into(), crate::couples::why_ready(&ctx, town, g)[1]),
        ("ready.land".into(), crate::couples::why_ready(&ctx, town, g)[2]),
        ("hearths".into(), g.hearths()),
        ("house.house".into(), work.house),
        ("house.old".into(), work.old),
        ("house.small".into(), work.small),
        ("house.kept".into(), work.kept),
        ("house.at_work".into(), crate::hours::where_there_is_work(&ctx, town, g)),
        ("would_work".into(), if g.habits.poor || g.means.body < 1.0 { 0.0 } else { crate::hours::would_work(&ctx, town, g).unwrap_or(0.0) }),
        ("wish".into(), g.means.wish as f64),
        ("child_costs".into(), g.means.child_costs as f64),
        ("plans".into(), g.means.plans as f64),
        ("put_off".into(), g.means.put_off as f64),
        ("usual".into(), g.means.usual as f64),
        ("fresh".into(), g.means.fresh as f64),
        ("smoked".into(), g.means.smoked[1] as f64),
        ("school_to".into(), g.habits.school_to as f64),
        ("hour".into(), g.kind.trade.or(g.habits.other).map_or(0.0, |t| town.trades[t.index()].hour)),
    ];
    for k in &g.kids { out.push((format!("born.{}", k.born), (k.n[0] + k.n[1]) as f64)); }
    // Million kilocalories a year: the least that keeps them, and what they mean to eat.
    if let Some(food) = look.facts.want("food") {
        out.push(("food.least".into(), look.facts.wants[food].least * mouths(g)));
        out.push(("food.plan".into(), g.sums.wants[food.index()].plan as f64));
        out.push(("food.had".into(), g.sums.wants[food.index()].had as f64));
    }
    // The hours of a week that go to the bench or could, by what it makes, and those that stand idle for want of
    // stuff or of buyers.
    for (b, first) in g.sums.benches.iter().filter_map(|b| Some((b, b.steps.first()?.gives[0].0))) {
        let name = |g: GoodId| &look.facts.goods[g].name;
        out.push((format!("bench.seats.{}", name(first)), b.seats));
        out.push((format!("bench.at.{}", name(first)), b.hours));
        if let Some(l) = b.lacks { out.push((format!("bench.lacks.{}.{}", name(first), name(l)), b.held_up as f64)); }
    }
    // Its own shops, by what they make: families who have one, hours a day, pounds a week that they have brought, and what the same hours would have brought elsewhere.
    for (s, w) in g.holds.shops.iter().filter_map(|s| Some((s, look.board.works.get(s.works)?))) {
        let name = w.makes.first().map_or("nothing", |m| look.facts.goods[look.facts.recipes[m.recipe].main()].name.as_str());
        for (what, x) in [("masters", s.masters), ("hours", s.hours), ("knows", s.knows), ("brings", s.brings), ("instead", s.instead)] { out.push((format!("shop.{name}.{what}"), x as f64)); }
    }
    // What it makes to sell: how much lies there, how much goes in a week, what it asks and what it costs it.
    for o in g.sums.benches.iter().flat_map(|b| &b.outs) {
        let name = &look.facts.goods[o.good].name;
        for (what, x) in [("stock", o.stock.to_f64()), ("pace", o.pace), ("ask", o.ask.to_f64()), ("floor", o.floor)] { out.push((format!("bench.{name}.{what}"), x)); }
    }
    for (t, trade) in look.facts.trades.iter() {
        let learns: u32 = g.kids.iter().filter(|k| k.trade == Some(t)).map(|k| k.n[0] + k.n[1]).sum();
        if learns > 0 { out.push((format!("learns.{}", trade.name), learns as f64)); }
    }
    let kept: f32 = g.holds.servants.iter().filter(|s| look.facts.trades[s.trade].study_years > 0.0).map(|s| s.hours as f32).sum();
    if kept > 0.0 { out.push(("keeps.scholars".into(), kept as f64)); }
    for (level, name) in ["first", "high", "study"].iter().enumerate() {
        out.push((format!("school.{name}.asks"), g.sums.school_need[level] as f64));
        out.push((format!("school.{name}.gets"), g.habits.school_got[level] as f64));
        if g.sums.school_need[level] > 0.0 && level != crate::kit::STUDY {
            let kit = me.kit.clone().unwrap_or_else(|| std::sync::Arc::new(Kit::new(look.facts, look.givens)));
            let ages = Ages::new(look.givens);
            let ctx = Ctx::new(*look, &kit, &me.faces, &me.free.found, &ages);
            out.push((format!("school.{name}.gives"), crate::learning::would_give(&ctx, g, level)));
            // What lies in the purse for things that can wait.
            out.push((format!("school.{name}.coin"), g.purse.map_or(0.0, |p| look.books.can_pay(p).to_f64()) - crate::buying::keeps_back(&ctx, town, g)));
        }
    }
    {
        let (kit, ages) = (me.kit.clone().unwrap_or_else(|| std::sync::Arc::new(Kit::new(look.facts, look.givens))), Ages::new(look.givens));
        out.extend(crate::stores::thinks(&Ctx::new(*look, &kit, &me.faces, &me.free.found, &ages), town, g));
    }
    for b in g.sums.benches.iter().filter(|b| !b.steps.is_empty()) { out.push((format!("makes.{}", look.facts.goods[b.steps[0].gives[0].0].name), b.hours)); }
    for (w, now) in g.sums.wants.iter().enumerate() {
        let name = &look.facts.wants[WantId::new(w)].name;
        out.push((format!("plan.{name}"), now.plan as f64));
        out.push((format!("had.{name}"), now.had as f64));
        out.push((format!("heads.{name}"), now.heads as f64));
        out.push((format!("costs.{name}"), town.shelf.aisles.get(w).map_or(0.0, |a| a.more)));
        // Pounds a year for the least of it, as this group can use what is on sale.
        let least = town.shelf.aisles.get(w).map_or(0.0, |a| look.facts.wants[WantId::new(w)].least * now.heads as f64 * a.least * now.dear.max(1.0) as f64);
        if least > 0.0 { out.push((format!("least.{name}"), least)); }
    }
    out
}

// ---------------------------------------------------------------- checks

/// Everybody is in one place, and only once.
pub(crate) fn check(me: &People, look: &Look) -> Vec<String> {
    let mut faults = Vec::new();
    let year = crate::town::year_of(look.day) as i16 + 1;
    let mut found = 0;
    for (n, t) in me.towns.iter().enumerate() {
        if t.id.index() != n {
            faults.push(format!("people: town {n} calls itself {}", t.id.0));
        }
        if t.gone && !t.groups.is_empty() {
            faults.push(format!("people: {} groups in town {n}, which is gone", t.groups.len()));
        }
        for pair in t.groups.windows(2) {
            if pair[0].id >= pair[1].id {
                faults.push(format!("people: groups {} and {} of town {n} are out of order", pair[0].id.0, pair[1].id.0));
            }
        }
        for g in &t.groups {
            found += 1;
            match me.places.get(g.id) {
                Some(p) if p.town == t.id && p.into.is_none() => {}
                _ => faults.push(format!("people: group {} lives in town {n} and is noted elsewhere", g.id.0)),
            }
            if g.kind.town != t.id {
                faults.push(format!("people: group {} thinks it lives in town {}", g.id.0, g.kind.town.0));
            }
            if g.grown.iter().any(|c| c.born > year) || g.kids.iter().any(|k| k.born > year) {
                faults.push(format!("people: somebody in group {} is not born yet", g.id.0));
            }
            if let Some(c) = g.grown.iter().find(|c| c.wed + c.widows > c.n[crate::group::WOMEN]) {
                faults.push(format!("people: group {} has {} women born in {}, and {} wives and {} widows among them", g.id.0, c.n[crate::group::WOMEN], c.born, c.wed, c.widows));
            }
            if [g.means.usual, g.means.put_off, g.means.plans, g.means.wish, g.means.child_costs, g.means.fresh, g.means.smoked[0], g.means.smoked[1]].iter().any(|x| !x.is_finite()) {
                faults.push(format!("people: what group {} thinks of its family came to nothing that is a number", g.id.0));
            }
            if !g.habits.ln_worth.is_finite() || g.sums.income.iter().any(|x| !x.is_finite()) || g.sums.wants.iter().any(|w| !w.plan.is_finite() || !w.had.is_finite()) {
                faults.push(format!("people: a sum of group {} came to nothing that is a number", g.id.0));
            }
            if let Some(p) = g.purse
                && look.books.purse(p).owner != g.party()
            {
                faults.push(format!("people: group {} pays from a purse of somebody else", g.id.0));
            }
        }
    }
    let noted = me.places.iter().filter(|(_, p)| p.into.is_none()).count();
    if noted != found {
        faults.push(format!("people: {noted} groups are noted and {found} live somewhere"));
    }
    faults
}

/// What is made at a bench, for a card; and where next to nothing is done at it, why it stands idle.
fn made(b: &crate::making::Bench, good: GoodId) -> Said {
    // A tenth of the hours of those who sit there is a crumb and no work.
    let idle = b.hours < 0.1 * b.seats && b.means < 0.5 * b.seats;
    match (idle, b.lacks) {
        (true, Some(lacks)) => Said::new("people.bench.waits").with(Arg::Good(good)).with(Arg::Good(lacks)),
        (true, None) => Said::new("people.bench.unsold").with(Arg::Good(good)),
        _ if b.steps.len() == 1 => Said::new("people.bench.one").with(Arg::Good(good)),
        _ => Said::new("people.bench.makes").with(Arg::Good(good)).with(Arg::Number(b.steps.len() as f64, Unit::Count)),
    }
}
