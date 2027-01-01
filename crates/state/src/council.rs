//! The council of a town (design page 12, "Towns").
//!
//! It stands where a town can pay for one. Once a month, on a day drawn for it, it meets:
//! it writes down what there is to do, asks the government for what the law has everybody
//! pay, and sets the rate at what the rest costs. Once a year it thinks of building.

use crate::{
    State, build,
    chores::{self, Reach},
    given::*,
    hall::{self, Hall},
    laws::InForce,
    roads, services,
    sums::{self, MONTH, There},
};
use base::*;
use board::{CouncilLine, Look, Tray};
use books::Why;
use facts::Task;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Council {
    pub hall: Hall,
    pub stands: bool,
    /// Since when the town cannot pay for one any more, if it had one. What is in its chest then goes to the government.
    pub ended: Option<Day>,
    /// The rate, as a share of what the rooms, farms and works of the town are worth in rent.
    pub rate: f64,
    /// What that is laid on, in pounds a year.
    pub base: f64,
    /// Pounds a year that the government owes it for what the law asks of it.
    pub grant: f64,
    /// Pounds of that which are owed once and not every year: what is wanting for a house of the law that is going up.
    pub once: f64,
    /// Pounds of it that fell due when there was too little in the chest of the government. They are owed until they are paid: the
    /// teachers have taught, and a town that never sees that coin has no teachers next year.
    pub unpaid: f64,
    /// Pounds that the government has laid by for the house of the law that this town wishes for next. They
    /// lie in its chest and not here, where a road would be mended with them.
    pub claim: f64,
    /// Metres of street and the cars of its people, measured once a year.
    pub streets_m: f64,
    pub cars: f64,
    /// Which roads are mended this month, and by how much.
    pub roads: Vec<(LinkId, f64)>,
    pub lamp: Option<GoodId>,
    pub shown: Shown,
    /// Whether it was short of money when it last met, so that it is told once.
    pub short: bool,
    pub told: crate::told::Told,
    /// How far people count on its clerks and constables, and which laws nobody upholds here.
    pub order: crate::order::Order,
}

/// How well the town is served, 1 being all it needs.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Shown {
    pub water: f32,
    pub drains: f32,
    pub schools: f32,
    pub beds: f32,
    pub poor_beds: f32,
    pub parks_m2: i64,
    pub watch: f32,
    pub lit: f32,
    pub market: f32,
    pub church: f32,
    pub park: f32,
    pub library: f32,
    pub worth: f32,
}

impl Council {
    pub fn new(look: &Look, t: TownId) -> Council {
        // Before the town is on the board it goes by its number.
        let key = look.board.towns.get(t).map_or_else(|| key_of("council").and(t.0 as u64), |l| l.key.and(12));
        Council { hall: Hall::new(Party::Council(t), key, t), ..Council::default() }
    }

    pub fn line(&self, givens: &Givens) -> CouncilLine {
        CouncilLine {
            stands: self.stands,
            // Filled in by whoever has the books at hand, and the poor by those who went round (`relief`).
            coin: Coin::NONE,
            rate: self.rate as f32,
            gives_back: ByYear::of(Coin::from_f64(self.hall.back)),
            brings: if self.stands { ByYear::of(sums::comes_in(givens, self.rate) * self.base).kept() } else { ByYear::NONE },
            poor: board::PoorLine::default(),
            water: self.shown.water,
            drains: self.shown.drains,
            lamps: self.lamp,
            schools: self.shown.schools,
            beds: self.shown.beds,
            parks_m2: self.shown.parks_m2,
            watch: self.shown.watch,
            lit: self.shown.lit,
            market: self.shown.market,
            church: self.shown.church,
            park: self.shown.park,
            library: self.shown.library,
            worth: self.shown.worth,
            order: self.order.watch as f32,
            public: self.hall.places.iter().map(|p| (p.build, p.site, p.built)).collect(),
        }
    }
}

/// Pounds a year of rent of the farmland of a town that no family works for itself: the great farm pays the rates on it, and
/// each family on what it holds.
pub(crate) fn great_farm(s: &State, look: &Look, t: TownId) -> f64 {
    let held: f64 = look.board.holdings.iter().filter(|h| h.town == t).map(|h| h.ha.max(0.0) as f64).sum();
    s.sums.farms.get(t).copied().unwrap_or(0.0) * (1.0 - held / s.sums.hectares.get(t).copied().unwrap_or(0.0).max(1e-9)).clamp(0.0, 1.0)
}

/// What a town adds to what a group pays and gets.
pub(crate) fn there(s: &State, look: &Look, t: TownId) -> There {
    let c = s.councils.get(t).filter(|c| c.stands);
    There {
        bare: s.bare.get(t).copied().filter(|b| *b > 0.0).unwrap_or(s.wide.bare),
        room: sums::room(look, t).unwrap_or(0.0),
        rents: sums::rents(look, t),
        hectare: s.sums.farms.get(t).copied().unwrap_or(0.0) / s.sums.hectares.get(t).copied().unwrap_or(0.0).max(1e-9),
        rate: c.map_or(0.0, |c| c.rate),
    }
}

/// What the rate is laid on in a town: its rooms, its farmland and the ground of its works.
fn base_of(s: &State, look: &Look, t: TownId) -> f64 {
    let rooms = sums::worth_of(s.sums.town(t).rooms, sums::rents(look, t));
    rooms + s.sums.farms.get(t).copied().unwrap_or(0.0) + s.works_ground.get(t).copied().unwrap_or(0.0)
}

/// A council plans for those who live in the town itself. Whoever lives on its land sells
/// here and sends his children to its school, and digs a well of his own.
fn reach(s: &State, look: &Look, t: TownId, c: &Council, force: &InForce) -> Reach {
    let line = &look.board.towns[t];
    let sum = s.sums.town(t);
    let people = line.people as f64;
    // Everybody was counted together, so the town has its part of what they live on by heads.
    let of_town = people / (line.everybody() as f64).max(1.0);
    let learnt = look.board.effects.times(Some(t), "deaths.crowding", None).clamp(0.0, 1.0);
    // The law says when school ends.
    let high = look.given(&HIGH_FROM);
    let pupils = chores::children(look, t, look.given(&SCHOOL_FROM), force.school_to.min(high));
    let older = chores::children(look, t, high, force.school_to);
    Reach {
        people,
        income: sum.income * of_town,
        pupils,
        older,
        students: s.students.get(t).copied().unwrap_or(0.0),
        paupers: sum.hungry,
        cars: c.cars,
        streets_m: c.streets_m,
        dues: 0.0,
        seats: if force.school_paid > 0.0 { build::seats_in_villages(look, t, &s.parish) } else { 0.0 },
        know_why: 1.0 - learnt,
    }
}

/// The cars of a town, without those of its country: whatever carries somebody faster than a horse, belongs to him and
/// stands in the street when he has got there. Counted when the council thinks of building.
fn cars(look: &Look, t: TownId) -> f64 {
    let stands: Vec<GoodId> = look.facts.goods.iter().filter(|(_, g)| g.km_an_hour > 20.0 && g.bulk_m3 > 3.0 && !g.serves.is_empty()).map(|g| g.0).collect();
    let known = |g: &GoodId| crate::ware(look, t, look.facts.find.good_ware[*g]).is_some_and(|w| w.price.is_some() || w.slow.is_some());
    if !stands.iter().any(known) { return 0.0; }
    look.board.groups_in(t).flat_map(|(id, _)| look.books.stores_of(Party::Group(id)).to_vec()).map(|store| stands.iter().map(|g| look.books.has(store, *g).to_f64()).sum::<f64>()).sum::<f64>() * look.board.towns[t].people as f64 / (look.board.towns[t].everybody() as f64).max(1.0)
}

/// Every town on the board has a council in the books, standing or not.
pub(crate) fn keep_up(s: &mut State, look: &Look) {
    for t in (s.councils.len()..look.board.towns.len()).map(TownId::new) {
        let order = crate::order::begins(s, look, t);
        s.councils.add(Council { order, ..Council::new(look, t) });
    }
}

/// Does the council of a town with this key meet today?
pub(crate) fn meets(look: &Look, town: Key) -> bool { look.turn(town, MONTH, "the council meets") }

/// The councils whose days it is.
pub(crate) fn today(s: &mut State, look: &Look, tray: &mut Tray, force: &InForce) {
    for (t, line) in look.board.towns_alive() {
        let meets = meets(look, line.key);
        let thinks = look.turn(line.key, calendar::DAYS_IN_YEAR, "the council thinks of building");
        // Taken out while it is at work, so that it can look at everything else.
        let mut c = std::mem::take(&mut s.councils[t]);
        c.hall.fade();
        if meets { meet(s, &mut c, look, tray, force, t, look.given(&MOVES)); }
        if c.stands {
            if thinks { year(s, &mut c, look, force, t); }
            c.hall.to_market(look, tray, &s.sums);
            crate::deeds::week(&c.hall, look, tray);
            let mut roads = std::mem::take(&mut c.roads);
            roads.retain(|(l, _)| look.gone_since(Name::Link(*l)).is_none());
            c.hall.work(look, tray, &roads);
            c.roads = roads;
        }
        s.councils[t] = c;
    }
}

/// `moves` says how far the rate goes at once to where it is wanted.
#[allow(clippy::too_many_arguments)]
fn meet(s: &mut State, c: &mut Council, look: &Look, tray: &mut Tray, force: &InForce, t: TownId, moves: f64) {
    if let Some(bare) = sums::bare_living(look, t) {
        s.bare.grow_to(look.board.towns.len(), 0.0);
        s.bare[t] = bare;
    }
    // Before the first round of counting is over nobody knows what the town could pay.
    if s.sums.heads() <= 0.0 { return; }
    // A rate is laid on what everybody has, and counted on by what of it comes in.
    c.base = base_of(s, look, t) * c.hall.comes_in();
    // The rate is laid on one thing at one height, and everything else follows from that.
    let could = sums::most(look, &[sums::Laid::new(c.base, 1.0)]);
    // A council that could not even pay its clerk is none. One that stands is given up only
    // when it can pay but half of him.
    let Some(clerk) = hall::a_year_of(look, t, Task::Clerking) else { return };
    // A post is too small a place to have one at all.
    // What rooms let for is said in the last round of the first evening, after this has been asked. Until it is known nobody gives up a council for
    // want of a rate on them: where the fields paid no rent either, a whole country began without one.
    let rents_known = sums::rents(look, t).iter().any(|r| *r > 0.0);
    let stands = look.board.towns[t].is_town() && (c.stands && !rents_known || could > if c.stands { clerk / 2.0 } else { clerk * 2.0 });
    if stands != c.stands {
        change(c, look, tray, t, stands);
        s.roads.look_again();
    }
    if !c.stands { return; }
    c.hall.ask_for_purse(look, tray);
    c.hall.forget_ruins(look);
    build::finds(&mut c.hall, look, &s.parish);
    c.hall.forget_lost(look);

    let reach = reach(s, look, t, c, force);
    let roads = roads::mending(&s.roads, look, t);
    // Roofs come before anything that is done under them. What the law asks for is paid by all and does not have to be found here, and
    // what is taken over the counter is off the cost of each chore already.
    let of_law = c.hall.mending_of_law(look, force);
    let mending = c.hall.mending(look) - of_law;
    let means = could - mending;
    chores::plan(&mut c.hall, look, force, &reach, &roads, means);
    c.roads = roads.links;
    c.lamp = c.hall.places.iter().find(|p| services::SERVICES[p.service as usize].key == "lamps").and_then(|p| chores::lamp_light(look, t, p.size)).map(|l| l.0);

    // What the government owes it: the chores the law asks for and the roofs over them, what it still pays on houses
    // built for them, and what it saves for the next.
    build::as_the_law_stands(&mut c.hall, force);
    let saving = build::saving(&c.hall, look);
    let of_wish = c.hall.wish.as_ref().map_or(0.0, |w| w.paid);
    let law_loans = law_loans(c, look, force);
    // And what is wanting for one that is going up. The law does not ask what it is worth, so it is not
    // left standing half done when nails are dear: within a year the rest is found.
    let wanting = build::wanting(&c.hall, look);
    if let Some((project, _)) = wanting { tray.call(board::Call::Halt { project, how: board::Halt::Must, why: Said::new("state.why.must") }); }
    let rest = wanting.map_or(0.0, |w| w.1);
    let kept = saving * of_wish;
    c.grant = c.hall.done_for_law(look) + of_law + law_loans + kept + rest;
    c.once = rest;
    // What it must find itself in a year: its other chores, the menders, what it pays on other
    // loans, a chest for some months, and what it saves for. The poor have a rate of their own, by the week
    // ([`crate::relief`]).
    let loans = (c.hall.debts(look.books) - law_loans).max(0.0);
    let own = build::saving_for_itself(&c.hall, look);
    let lays_out = c.hall.need - c.hall.of_law + mending + loans + saving * (1.0 - of_wish) + own;
    let raises = hall::Raises::new(look, &c.hall, lays_out, c.hall.need, c.hall.at_hand(look));
    let (need, chest) = (raises.all(), raises.fills);
    // What is there beyond all that pays its debts first, and what is still over goes to everybody.
    c.hall.pays_back(look, tray, (-need).min(c.hall.at_hand(look)));
    c.hall.gives_back(look, &raises, 0.0, moves);
    c.told.gives_back(look, tray, Some(t), c.hall.back, lays_out);
    let wants = hall::bearable(look, &c.hall, &[sums::Laid::new(base_of(s, look, t), 1.0)], sums::level(look, &[sums::Laid::new(c.base, 1.0)], need));
    c.rate += (wants - c.rate) * moves;
    // The poor have a rate of their own, and pensions, the sick and the schools are the government's.
    let parts = [0.0, 0.0, 0.0, 0.0, c.hall.need - c.hall.of_law, mending, loans + saving * (1.0 - of_wish) + own, chest, base_of(s, look, t) * c.rate * (1.0 - c.hall.comes_in())];
    c.told.moved(look, tray, Some(t), c.rate, sums::brings(look, c.rate) * c.base, parts);

    let month = MONTH as f64 / rate::YEAR;
    let had = c.claim;
    c.claim = if of_wish > 0.0 {
        // Out of the taxes, some of it each month; and what lies idle in the chest of the government goes to
        // what the law has ordered before it goes to anything else. Each town has its turn on a day of its
        // own, so they do not all begin in one spring.
        let puts_up = c.hall.wish.as_ref().map_or(0.0, |w| w.cost) * look.given(&PUT_UP);
        let idle = (s.hall.at_hand(look) - s.hall.need / 12.0 * look.given(&IN_HAND)).max(0.0);
        let lacks = (puts_up - c.claim).max(0.0);
        c.claim + (kept * month * s.able).max(lacks.min(idle * look.given(&FINDS_THE_REST)))
    } else {
        0.0
    };
    // The next town that meets this month finds so much less lying idle.
    s.hall.laid_by = (s.hall.laid_by + c.claim - had).max(0.0);
    build::asks_for_less(&mut c.hall, look, c.claim);
    let begins = build::start(&mut c.hall, look, tray, force, &reach, c.claim);
    let me = Party::Council(t);
    if let Some(purse) = c.hall.purse {
        // The great farm of the town pays in one sum, from one purse, for the ground that families do not work for
        // themselves: they pay for theirs with the rate on their houses.
        let farms = great_farm(s, look, t) * sums::brings(look, c.rate) * month;
        c.hall.asks += farms;
        if let Some(theirs) = look.books.purses_of(Party::Farms(t)).first() {
            s.slips.pay(tray, look.day, me, [*theirs, purse], farms, Why::Tax, 0.0);
        }
        if let Some(theirs) = s.hall.purse {
            // What is kept for the next house comes in one sum on the day it is begun, and what one that is
            // going up still wants goes to the builders themselves, a part of it each month.
            let held = if begins { std::mem::take(&mut c.claim) } else { 0.0 };
            s.hall.laid_by = (s.hall.laid_by - held).max(0.0);
            let due = (c.grant - kept - rest) * month * s.able + c.unpaid;
            let pays = s.can_pay(due);
            c.unpaid = due - pays;
            s.slips.pay(tray, look.day, Party::State, [theirs, purse], pays + held, Why::PublicPay, 0.0);
            if let Some((project, _)) = wanting.filter(|_| rest > 0.0)
                && let Some(builders) = look.books.purses_of(Party::Project(project)).first()
            {
                let pays = s.can_pay(rest * look.given(&FINDS_THE_REST) * s.able);
                s.slips.pay(tray, look.day, Party::State, [theirs, *builders], pays, Why::PublicPay, 0.0);
            }
        }
    }
    // Laid by out of this month's rate, for as long as there is something to lay it by for.
    c.hall.laid_by = if c.hall.wish.is_none() { 0.0 } else { (c.hall.laid_by + saving * (1.0 - of_wish) * month).min(c.hall.coin(look)) };
    c.hall.own_laid = if c.hall.own.is_none() { 0.0 } else { (c.hall.own_laid + own * month).min((c.hall.coin(look) - c.hall.laid_by).max(0.0)) };
    build::start_its_own(&mut c.hall, look, tray);
    show(c, look, t, force, &reach);
    let short = c.hall.cut > 0;
    if short && !c.short { crate::treasury::tell_short(look, tray, Some(t), c.hall.cut, None); }
    c.short = short;
}

/// The councils of an old country on the evening on which it is laid out: each has met often enough to
/// know what there is to do and what it costs, has its rate, its people, and coin for some months.
pub(crate) fn as_ever(s: &mut State, look: &Look, tray: &mut Tray, force: &InForce) {
    for (t, _) in look.board.towns_alive() {
        let mut c = std::mem::take(&mut s.councils[t]);
        if c.stands {
            (c.streets_m, c.cars) = (streets(look, t), cars(look, t));
            // Once to see what there is to do, and again with the chest that belongs to it.
            meet(s, &mut c, look, &mut Tray::new(), force, t, 1.0);
            if c.stands {
                c.hall.as_ever(look, tray);
                let need = c.hall.need - c.hall.of_law + c.hall.mending(look) - c.hall.mending_of_law(look, force);
                c.rate = sums::level(look, &[sums::Laid::new(c.base, 1.0)], need);
                // Its teachers have taught for years, and the taxes of the first day are as high as that costs. They were set by a
                // tenth of it, as if every school had opened yesterday.
                c.grant = c.hall.of_law + c.hall.mending_of_law(look, force) + law_loans(&c, look, force);
                let brings = sums::brings(look, c.rate) * c.base;
                c.hall.took.add(Why::Tax, brings);
                c.hall.asks = brings;
            }
        }
        s.councils[t] = c;
    }
}

fn change(c: &mut Council, look: &Look, tray: &mut Tray, t: TownId, stands: bool) {
    c.stands = stands;
    c.ended = (!stands).then_some(look.day);
    if stands {
        (c.streets_m, c.cars) = (streets(look, t), cars(look, t));
        // Its chest is a new one. What others had paid for deeds went with the old one.
        c.hall.held = 0.0;
    } else {
        // Whoever worked for it is let go. Its houses stay where they are, and nobody minds
        // them.
        c.hall.posts.all_go(|act| tray.book(c.hall.who, crate::slips::NO_ANSWER, act));
        c.hall.chores.clear();
        (c.hall.purse, c.hall.store, c.hall.asked) = (None, None, None);
        (c.rate, c.hall.back) = (0.0, 0.0);
        (c.grant, c.once, c.unpaid) = (0.0, 0.0, 0.0);
        c.claim = 0.0;
        c.shown = Shown::default();
    }
    tray.tell(board::Happening {
        day: look.day,
        what: board::What::LawChanged,
        of: vec![board::Thing::Town(t)],
        at: look.board.towns.get(t).map(|l| l.middle),
        said: Said::new(if stands { "state.council.begins" } else { "state.council.ends" }).with(Arg::Town(t)),
        because: Some(Said::new(if stands { "state.because.can_pay" } else { "state.because.cannot_pay" })),
        weight: 0.5,
    });
}

fn year(s: &State, c: &mut Council, look: &Look, force: &InForce, t: TownId) {
    (c.streets_m, c.cars) = (streets(look, t), cars(look, t));
    for p in &mut c.hall.places { build::look_after(p, look, t); }
    let reach = reach(s, look, t, c, force);
    build::think(&mut c.hall, look, force, &reach);
}

/// Pounds a year still paid back on houses that the law asked for, as far as it owes anything.
fn law_loans(c: &Council, look: &Look, force: &InForce) -> f64 {
    let lent = 1.0 - look.given(&PUT_UP);
    let owing = |p: &&hall::Place| ((look.day.year() - p.built as i32) as f64) < look.given(&PAYS_BACK);
    c.hall.places.iter().filter(owing).map(|p| build::by_the_year(look, p.cost * lent) * services::SERVICES[p.service as usize].paid(force)).sum::<f64>().min(c.hall.debts(look.books))
}

/// The town's own. The lanes of its villages are their own business.
fn streets(look: &Look, t: TownId) -> f64 { look.board.towns.get(t).map_or(0.0, |l| l.streets_m as f64) }

fn show(c: &mut Council, look: &Look, t: TownId, force: &InForce, reach: &Reach) {
    let met = |service: &str| chores::met(look, &c.hall, service, force, reach) as f32;
    let parks: f64 = c.hall.places.iter().filter(|p| services::SERVICES[p.service as usize].key == "park").map(|p| look.facts.builds[p.build].yard_m2 * p.size).sum();
    c.shown = Shown {
        water: met("water"),
        drains: met("drains"),
        // Of all children the law sends to school, those with a desk and a teacher that
        // everybody pays for.
        schools: {
            let (young, older) = (reach.pupils as f32, reach.older as f32);
            (met("school") * young + met("high_school") * older) / (young + older).max(1.0) * force.school_paid.clamp(0.0, 1.0) as f32
        },
        beds: met("hospital"),
        poor_beds: met("workhouse"),
        parks_m2: parks as i64,
        watch: c.hall.share_of(hall::Doing::Watch) as f32,
        lit: met("lamps"),
        market: met("market"),
        church: met("church"),
        park: met("park"),
        library: met("library"),
        // By the same figures by which the hall chose what to build.
        worth: services::SERVICES.iter().filter(|s| s.whose == services::Whose::Town).filter(|s| s.worth.is_some()).map(|s| (s.is_worth(look, t, reach) / reach.income.max(1.0)) as f32 * met(s.key)).sum(),
    };
}
