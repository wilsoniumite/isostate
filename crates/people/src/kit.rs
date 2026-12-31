//! What follows from the facts alone, worked out once: which goods a home has a use for,
//! what has to be there before a good is any use, how soon each want is met, and which
//! recipes a kitchen table is enough for. Nothing in here is remembered; it is made again
//! whenever a game is opened.

use crate::given::*;
use base::*;
use board::LivesOn;
use facts::{Catalogue, RoomKind, Task, Travels, Ware};

/// Levels of school. What a child of six needs a widow can teach in her kitchen; at twelve it takes
/// somebody who went on himself; and at the last they go away from home.
pub(crate) const LEVELS: usize = 3;
pub(crate) const FIRST: usize = 0;
pub(crate) const HIGH_SCHOOL: usize = 1;
pub(crate) const STUDY: usize = 2;

/// A place in a list that is not there.
pub(crate) const NONE: u16 = u16::MAX;

#[derive(Debug)]
pub(crate) struct Kit {
    /// By [`WantId`].
    pub wants: Vec<WantKit>,
    /// Every good a home has a use for, in the order of their ids. The place in this list
    /// is what the rest of this part calls a good by.
    pub goods: Vec<HomeGood>,
    /// From a [`GoodId`] to its place in `goods`, or [`NONE`].
    at: Vec<u16>,
    /// What must be in the home first: a stove, a wire. Groups keep the share of their
    /// homes that have each.
    pub gates: Vec<Gate>,
    /// Goods that are used up by things the home owns: hay by a horse, current by a lamp.
    pub slots: Vec<u16>,
    pub trades: Vec<TradeKit>,
    /// By [`GoodId`]: does it come off fields or beasts?
    pub grown: Vec<bool>,
    /// Food off the land that has to be eaten within days, by place in `goods`.
    pub milk: Vec<usize>,
    /// Recipes that need no plant, no lode and no engine; and those that need a lode, for which
    /// one goes where the villages dig (`board::CommonLine`).
    pub crafts: Vec<RecipeId>,
    pub digs: Vec<RecipeId>,
    /// What is made at home of food that would spoil, so that it keeps, and what it is made of ([`crate::putting_by`]).
    pub puts_by: Vec<(RecipeId, GoodId)>,
    /// By [`GoodId`]: is it made so? Whoever has more of it than he eats sells it as he sells his corn.
    pub put_up: Vec<bool>,
    /// The most of a want that what comes for nothing takes the place of ([`AT_MOST_FREE`]).
    pub most_free: f64,
    pub food: Option<usize>,
    pub table: Option<usize>,
    pub warmth: Option<usize>,
    pub room: Option<usize>,
    pub care: Option<usize>,
    pub pleasure: Option<usize>,
    pub home_things: Option<usize>,
    /// The want for getting about, and kilometres in an hour on one's own feet.
    pub about: Option<usize>,
    /// Whatever somebody owns to ride in, and whether beasts draw it. A beast by itself is none.
    pub vehicles: Vec<(GoodId, bool)>,
    pub walks: f64,
    /// What each level of school is sold as, by place in `goods`: the first letters, the high
    /// school, the university.
    pub schools: [Option<u16>; LEVELS],
    /// Places in `goods` of everything that heals: hours of whoever does, and cures.
    pub heals: Vec<u16>,
    /// Whatever brings word of others, and how many hours of it one measure gives, of what lasts in a year.
    pub tells: Vec<(u16, f64)>,
    /// The trades for which one goes to a university, and the ways of making that ask for each.
    pub learned: Vec<(TradeId, Vec<RecipeId>)>,
    /// Whoever is hired to carry and dig: the work anybody can do.
    pub common: Option<TradeId>,
    /// Work on the land.
    pub field: Option<TradeId>,
    /// The ideas by which somebody knows how a family is planned.
    pub plans: Vec<IdeaId>,
    /// Whoever is hired to be there: servants in a house. What they do is this good, so many
    /// measures an hour.
    pub serves: Option<TradeId>,
    pub service: Option<u16>,
    pub service_an_hour: f64,
    /// Rooms in the streets of a town, and those in the lanes of its villages.
    pub rooms: WareId,
    pub lanes: WareId,
}

/// The want for news and company, and how many hours of it are one unit (`facts/people/wants.toml`).
const NEWS: &str = "news_company";
const HOURS_IN_NEWS: f64 = 100.0;

#[derive(Debug)]
pub(crate) struct WantKit {
    pub order: u32,
    pub least: f64,
    pub enough: f64,
    /// How much more is enough for whoever does the heaviest work.
    pub by_work: f64,
    pub by_cold: f64,
    pub young: f64,
    pub old: f64,
    pub swaps: f64,
    /// Hours a year that a grown person gives to it, if it is a want for hours; nought if not.
    pub hours: f64,
    /// The logarithm of `enough / weight`: what turns a price and the worth of a coin into
    /// a place on the curve.
    pub scale: f64,
    /// What a unit more is worth to somebody who has only the least.
    pub at_least: f64,
    pub sates: f64,
    curve: Vec<f32>,
    /// Places in [`Kit::goods`] of whatever serves it, also if bought for another want.
    pub goods: Vec<u16>,
    /// Those among them that need something else first.
    pub gated: Vec<u16>,
}

const LOW: f64 = -12.0;
const HIGH: f64 = 24.0;
const STEPS_IN_ONE: f64 = 8.0;

impl WantKit {
    /// Which share of `enough` is wanted, where `z` is the logarithm of (worth of a coin x
    /// price of a unit x enough / weight). This is the formula at the head of `wants.toml`
    /// solved for what one has: `(1 + e^z) ^ (-1 / sates)`. It is asked a hundred thousand
    /// times a day, so it is read from a table.
    pub fn share(&self, z: f64) -> f64 {
        if z <= LOW {
            return 1.0;
        }
        if z >= HIGH {
            return maths::exp(-z / self.sates);
        }
        let at = (z - LOW) * STEPS_IN_ONE;
        let i = at as usize;
        let (a, b) = (self.curve[i] as f64, self.curve[i + 1] as f64);
        a + (b - a) * (at - i as f64)
    }
}

#[derive(Debug)]
pub(crate) struct HomeGood {
    pub good: GoodId,
    pub ware: WareId,
    /// The wants it serves, and how many units one measure gives of each; for what lasts, in
    /// a year.
    pub serves: Vec<(usize, f64)>,
    /// Which of them it is bought for until prices show better ([`crate::shelf::Offer::main`]).
    pub first: u8,
    /// It is food, whatever it is bought for, and is used up.
    pub eaten: bool,
    /// It is that one for good (`bought_for` in the facts).
    pub always: bool,
    /// The most of a want that can come of it, as a share.
    pub at_most: f64,
    /// Of what is only spread, fried or stirred in: its kind, and the most of all that somebody eats that can come of that kind.
    pub stirred: Option<(u8, f64)>,
    pub lasts: f64,
    /// Spoils within days, so it is eaten or enjoyed when it is bought.
    pub fresh: bool,
    pub spoils: f64,
    /// Used up in a year by one measure of it, by place in [`Kit::slots`].
    pub uses: Vec<(u16, f64)>,
    /// Its own place in [`Kit::slots`], if something uses it up.
    pub slot: Option<u16>,
    /// Wanted for the sake of something that a home has, or of a child, and of nothing else: what a horse
    /// eats, and lessons.
    pub needed: bool,
    /// Places in [`Kit::gates`] that have to be open.
    pub gates: Vec<u16>,
    /// Gives hours of housework back: a machine that runs on something, a service, a pipe.
    pub spares: bool,
    pub burns: bool,
    pub novelty: bool,
    /// The idea without which there would be no such thing ([`crate::taking::new_by`]).
    pub new: Option<IdeaId>,
    pub phase: u32,
    /// For a cure: how much of it is of any use, and who has to give it. It serves no want on the
    /// shelf ([`crate::cures`]).
    pub cure: Option<CureKit>,
    /// Hours of a nurse that one measure of what heals counts for, and its place in [`Kit::heals`].
    pub heals_by: f64,
    pub heal: Option<u16>,
    /// Tonnes of one measure on a cart. Nought for what walks, or comes by wire or pipe.
    pub tonnes: f64,
    /// Of what is eaten, the least that one home takes away with it, in measures: one whole, or a pound of what is weighed. Nought for all else.
    pub piece: f64,
    /// Hours of hands at home before a measure of it can be eaten: corn that has to be ground.
    pub by_hand: f64,
    /// It grows on the land.
    pub grown: bool,
    /// Kilograms of one measure that go up in smoke, and into somebody's lungs.
    pub smoked: f64,
    /// Of what carries people: kilometres in an hour. Nought for a seat, which goes as fast as whoever
    /// sells it (`seat`), and for all that carries nobody.
    pub kmh: f64,
    pub seat: bool,
}

/// Measures a year for each person of which anybody has a use, hours of whoever gives it a year
/// for each, and years for which it holds.
#[derive(Clone, Copy, Debug)]
pub(crate) struct CureKit { pub a_head: f64, pub by: Option<f64>, pub keeps: f64 }

/// What one measure of a good weighs for whoever has to fetch it from town.
pub(crate) fn on_a_cart(g: &facts::Good) -> f64 {
    match g.travels {
        facts::Travels::OnFoot | facts::Travels::Never | facts::Travels::Wire | facts::Travels::Pipe | facts::Travels::Signal => 0.0,
        _ => g.weight_t.max(0.0),
    }
}

/// Does it come to a home only by something that lies in the street?
fn by_a_net(g: &facts::Good) -> bool { g.laid_as.is_some() || matches!(g.travels, Travels::Pipe | Travels::Wire) }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Gate {
    /// The home owns one of these.
    Own(u16),
    /// The home is joined to the pipe or wire that brings this.
    Joined(u16),
}

#[derive(Debug)]
pub(crate) struct TradeKit {
    pub ware: WareId,
    pub lives: LivesOn,
    pub school: f64,
    pub work: f64,
    /// Of the years at school, those at a university.
    pub study: f64,
    pub strength: f64,
    /// Killed at it in a year, as a share. None: as many as in most work.
    pub killed: Option<f64>,
    pub at_home: bool,
    /// Learnt in weeks, by anybody.
    pub quick: bool,
}

impl Kit {
    pub fn new(all: &Catalogue, givens: &Givens) -> Kit {
        let mut wants: Vec<WantKit> = all
            .wants
            .rows()
            .iter()
            .map(|w| {
                let sates = w.sates.max(0.05);
                let points = ((HIGH - LOW) * STEPS_IN_ONE) as usize;
                let curve = (0..=points + 1)
                    .map(|i| maths::pow(1.0 + maths::exp(LOW + i as f64 / STEPS_IN_ONE), -1.0 / sates) as f32)
                    .collect();
                let enough = w.enough.max(1e-9);
                let least = w.least.min(enough);
                // Somebody without a least still values the first hundredth of enough.
                let had = (least / enough).max(0.01);
                WantKit {
                    order: w.order,
                    least,
                    enough,
                    by_work: w.by_work,
                    by_cold: w.by_cold,
                    young: w.young,
                    old: w.old,
                    swaps: w.swaps.max(0.2),
                    hours: w.hours,
                    scale: maths::ln(enough / w.weight.max(1e-9)),
                    at_least: w.weight / enough * (maths::pow(had, -sates) - 1.0).max(1e-9),
                    sates,
                    curve,
                    goods: Vec::new(),
                    gated: Vec::new(),
                }
            })
            .collect();

        // Whatever serves a want, whatever such a thing uses up or needs first, and schooling.
        let schools = ["schooling", "high_schooling", "study"].map(|name| all.good(name));
        let home_things = all.want("home_things");
        let care = all.want("care");
        let mut wanted = vec![false; all.goods.len()];
        // Corn that has to be ground is food too, to whoever has a quern and the hours for it. It
        // is seldom worth them while a mill grinds near by, and it is all there is when none does.
        // Without this a village would starve beside a barn full of rye.
        let ground: Vec<Option<(Vec<(usize, f64)>, f64)>> = cost::ground_at_home(all).into_iter().map(|by| by.map(|(r, hours)| {
            let ((_, takes), (to, gives)) = (all.recipes[r].takes[0], all.recipes[r].makes[0]);
            (all.goods[to].serves.iter().map(|&(w, n)| (w.index(), n * gives / takes)).collect(), hours)
        })).collect();
        let mut grown = vec![false; all.goods.len()];
        for (g, _) in all.crops.iter().flat_map(|(_, c)| &c.gives).chain(all.herds.iter().flat_map(|(_, h)| h.gives.iter().chain(&h.killed))) { grown[g.index()] = true; }
        for (_, h) in all.herds.iter() { grown[h.good.index()] = true; }
        // And what families bring out of the woods.
        for g in [facts::load::TIMBER, "firewood", "bark"].iter().filter_map(|name| all.good(name)) { grown[g.index()] = true; }
        for (id, g) in all.goods.iter() {
            if g.serves.is_empty() && !schools.contains(&Some(id)) && ground[id.index()].is_none() {
                continue;
            }
            wanted[id.index()] = true;
            for (used, _) in &g.uses {
                wanted[used.index()] = true;
            }
            for need in &g.needs_at_home {
                wanted[need.index()] = true;
            }
        }
        let mut at = vec![NONE; all.goods.len()];
        let mut goods: Vec<HomeGood> = Vec::new();
        let mut heals: Vec<u16> = Vec::new();
        let keeps_from = 1.0 - maths::exp(maths::ln(0.5) / givens.get(&FRESH_DAYS).max(0.1));
        for (id, g) in all.goods.iter().filter(|(id, _)| wanted[id.index()]) {
            at[id.index()] = goods.len() as u16;
            let (mut serves, by_hand) = match &ground[id.index()] {
                Some((serves, hours)) => (serves.clone(), *hours),
                None => (g.serves.iter().filter(|(_, n)| *n > 0.0).map(|&(w, n)| (w.index(), n)).collect(), 0.0),
            };
            // What carries somebody no faster than his feet serves nobody. Of the rest counts by how much
            // further he comes.
            let about = g.serves.iter().any(|(w, _)| all.wants[*w].hours > 0.0);
            if about && g.km_an_hour > 0.0 {
                let further = (1.0 - givens.get(&cost::WALKS_KMH) / g.km_an_hour).max(0.0);
                for s in &mut serves { if all.wants[WantId::new(s.0)].hours > 0.0 { s.1 *= further; } }
                serves.retain(|s| s.1 > 0.0);
            }
            let heals_by = g.serves.iter().find(|s| Some(s.0) == care).map_or(0.0, |s| s.1);
            if g.cure.is_some() { serves.clear(); }
            let heal = (heals_by > 0.0).then_some(heals.len() as u16);
            if heal.is_some() { heals.push(goods.len() as u16); }
            // Which of several wants it is bought for shows in what each costs in a town. A
            // first guess: where one measure counts for most beside all that is enough.
            let counts = |&(w, much): &(usize, f64)| much * all.wants[WantId::new(w)].weight / all.wants[WantId::new(w)].enough.max(1e-9);
            let mut first = 0;
            for n in 1..serves.len() {
                if counts(&serves[n]) > counts(&serves[first]) {
                    first = n;
                }
            }
            // Corn that a family grinds at home is eaten like any other. A loaf from the baker gives hours back as well.
            let eaten = by_hand > 0.0 || g.serves.iter().any(|s| Some(s.0) == all.want("food"));
            let always = g.bought_for.and_then(|w| serves.iter().position(|s| s.0 == w.index()));
            if let Some(n) = always { first = n; }
            let runs = !g.uses.is_empty() || eaten || matches!(g.travels, Travels::Never | Travels::Pipe);
            let home = g.serves.iter().any(|s| Some(s.0) == home_things);
            let piece = match g.measure {
                // For a coat one saves for months, for a dish nobody does.
                _ if !eaten || g.lasts_years > 0.0 || g.weight_t <= 0.0 => 0.0,
                facts::Measure::Piece => 1.0,
                _ => serves.iter().filter(|s| s.1 > 0.0).map(|s| wants[s.0].enough * rate::WEEK_IN_YEARS / s.1).fold(givens.get(&LEAST_WEIGHED_T) / g.weight_t, f64::min),
            };
            goods.push(HomeGood {
                good: id,
                ware: all.ware(Ware::Good(id)),
                serves,
                first: first as u8,
                eaten: eaten && g.lasts_years <= 0.0,
                always: always.is_some(),
                at_most: g.at_most,
                stirred: g.stirred_in,
                lasts: g.lasts_years,
                fresh: g.lasts_years <= 0.0 && g.spoils_a_day > keeps_from,
                spoils: g.spoils_a_day,
                uses: Vec::new(),
                slot: None,
                needed: schools.contains(&Some(id)),
                gates: Vec::new(),
                spares: home && runs,
                burns: g.burns.is_some(),
                novelty: g.novelty,
                new: crate::taking::new_by(all, id),
                phase: (g.key.0 >> 17) as u32,
                cure: g.cure.map(|c| CureKit { a_head: c.a_head, by: c.by.map(|b| b.1), keeps: c.keeps_years.max(0.02) }),
                heals_by,
                heal,
                tonnes: on_a_cart(g),
                piece,
                by_hand,
                grown: grown[id.index()],
                smoked: if g.smoked { g.weight_t * 1000.0 } else { 0.0 },
                kmh: if about { g.km_an_hour } else { 0.0 },
                seat: about && g.km_an_hour <= 0.0,
            });
        }

        // Who uses up what, and what opens the way to what.
        let mut slots: Vec<u16> = Vec::new();
        let mut gates: Vec<Gate> = Vec::new();
        for h in 0..goods.len() {
            let g = &all.goods[goods[h].good];
            let mut opened_by: Vec<Gate> = Vec::new();
            for need in &g.needs_at_home {
                opened_by.push(Gate::Own(at[need.index()]));
            }
            if by_a_net(g) {
                opened_by.push(Gate::Joined(h as u16));
            }
            let mut uses = Vec::new();
            for &(used, much) in &g.uses {
                let u = at[used.index()];
                let slot = match slots.iter().position(|&s| s == u) {
                    Some(s) => s,
                    None => {
                        slots.push(u);
                        slots.len() - 1
                    }
                };
                uses.push((slot as u16, much));
                if by_a_net(&all.goods[used]) {
                    opened_by.push(Gate::Joined(u));
                }
            }
            goods[h].uses = uses;
            for gate in opened_by {
                let n = match gates.iter().position(|&g| g == gate) {
                    Some(n) => n,
                    None => {
                        gates.push(gate);
                        gates.len() - 1
                    }
                } as u16;
                if !goods[h].gates.contains(&n) {
                    goods[h].gates.push(n);
                }
            }
        }
        for (n, &h) in slots.iter().enumerate() {
            goods[h as usize].slot = Some(n as u16);
            goods[h as usize].needed = true;
        }
        for (h, g) in goods.iter().enumerate() {
            for &(w, _) in &g.serves {
                wants[w].goods.push(h as u16);
                if !g.gates.is_empty() {
                    wants[w].gated.push(h as u16);
                }
            }
        }

        let field = all.trade("farmhand");
        let common = all.trades.iter().find(|(_, t)| t.usual_for.contains(&Task::Hauling)).map(|(id, _)| id);
        let trades = all
            .trades
            .iter()
            .map(|(id, t)| TradeKit {
                ware: all.ware(Ware::Hours(id)),
                lives: if Some(id) == field {
                    LivesOn::Land
                } else if t.school_years >= givens.get(&OFFICE_SCHOOL) {
                    LivesOn::Office
                } else {
                    LivesOn::Shopwork
                },
                school: t.school_years,
                work: t.work_years,
                study: t.study_years,
                strength: t.strength,
                killed: t.killed.map(|n| n / 1000.0),
                at_home: t.at_home,
                quick: t.school_years <= 0.0 && t.work_years <= givens.get(&QUICK_YEARS),
            })
            .collect();
        let serves = all.trades.iter().find(|(_, t)| t.usual_for.contains(&Task::BeingThere)).map(|(id, _)| id);
        // What a servant does with nothing but her hands and what stands in the house, and gives most
        // of what a home wants done.
        let done = |r: &facts::Recipe| -> Option<(u16, f64)> {
            let (good, n) = *r.makes.first()?;
            let things = all.want("home_things")?;
            (by_hand(r) && r.digs.is_none() && r.takes.is_empty() && serves.is_some() && r.hours.iter().all(|h| Some(h.trade) == serves) && all.goods[good].serves.first().is_some_and(|s| s.0 == things) && at[good.index()] != NONE)
                .then(|| (at[good.index()], n / r.hours.iter().map(|h| h.hours).sum::<f64>()))
        };
        let service = all.recipes.iter().filter_map(|(_, r)| done(r)).max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0)));
        let crafts = all.recipes.iter().filter(|(_, r)| by_hand(r) && r.digs.is_none()).map(|(id, _)| id).collect::<Vec<_>>();
        let puts_by = crate::putting_by::ways(all, givens, &crafts, &grown);
        let digs = all.recipes.iter().filter(|(_, r)| by_hand(r) && r.digs.is_some()).map(|(id, _)| id).collect();
        let want = |name: &str| all.want(name).map(|w| w.index());
        let eaten = |k: &HomeGood| k.serves.iter().any(|s| Some(s.0) == want("food"));
        let milk = goods.iter().enumerate().filter(|(_, k)| k.fresh && k.grown && eaten(k)).map(|(h, _)| h).collect();
        let tells = goods.iter().enumerate().filter(|(_, k)| all.goods[k.good].tells.is_some()).filter_map(|(h, k)| k.serves.iter().find(|s| Some(s.0) == want(NEWS)).map(|s| (h as u16, s.1 * HOURS_IN_NEWS))).collect();
        Kit {
            tells,
            most_free: givens.get(&AT_MOST_FREE),
            milk,
            food: want("food"),
            table: want("table"),
            warmth: want("warmth"),
            room: want("room"),
            care: want("care"),
            pleasure: want("pleasure"),
            home_things: want("home_things"),
            about: all.wants.iter().find(|(_, w)| w.hours > 0.0).map(|(w, _)| w.index()),
            // One that uses nothing is a bicycle.
            vehicles: all.goods.iter().filter(|(_, g)| g.family == "vehicle" && !g.serves.is_empty() && !g.uses.is_empty() && g.lasts_years > 0.0).map(|(id, g)| (id, g.uses.iter().any(|u| all.herds.iter().any(|(_, h)| h.good == u.0)))).collect(),
            walks: givens.get(&cost::WALKS_KMH),
            schools: schools.map(|s| s.map(|g| at[g.index()])),
            heals,
            wants,
            goods,
            at,
            gates,
            slots,
            trades,
            put_up: puts_by.iter().fold(vec![false; all.goods.len()], |mut is, (r, _)| { is[all.recipes[*r].main().index()] = true; is }),
            puts_by,
            grown,
            crafts,
            digs,
            learned: all.trades.iter().filter(|(_, t)| t.study_years > 0.0).map(|(t, _)| (t, all.recipes.iter().filter(|(_, r)| r.hours.iter().any(|h| h.trade == t)).map(|(id, _)| id).collect())).collect(),
            common,
            field,
            plans: all.ideas.iter().filter(|(_, i)| i.effects.iter().any(|e| e.what == cost::PLANNED)).map(|(id, _)| id).collect(),
            serves,
            service: service.map(|s| s.0),
            service_an_hour: service.map_or(0.0, |s| s.1),
            rooms: all.ware(Ware::Room(RoomKind::Home)),
            lanes: all.ware(Ware::Room(RoomKind::Lane)),
        }
    }

    /// Which level of school a good is, if it is one.
    pub fn level(&self, h: usize) -> Option<usize> { self.schools.iter().position(|s| *s == Some(h as u16)) }
    pub fn place(&self, good: GoodId) -> Option<usize> {
        match self.at.get(good.index()) {
            Some(&h) if h != NONE => Some(h as usize),
            _ => None,
        }
    }
    pub fn trade(&self, trade: TradeId) -> &TradeKit {
        &self.trades[trade.index()]
    }
    /// How much of what these people do all day is strength, 0 to 1. Whoever has no trade and no field
    /// sits, or goes about the house.
    pub fn strength_of(&self, lives: LivesOn, trade: Option<TradeId>) -> f64 {
        let trade = trade.or(if lives == LivesOn::Land { self.field } else { None });
        trade.map_or(0.0, |t| self.trade(t).strength)
    }
    /// What somebody of this trade lives on.
    pub fn lives(&self, trade: Option<TradeId>) -> LivesOn {
        trade.map_or(LivesOn::Savings, |t| self.trade(t).lives)
    }
}

/// Is this something that a family can do with its hands and what stands in every house?
pub(crate) fn by_hand(r: &facts::Recipe) -> bool {
    r.at_home && r.plant.is_none() && r.power_kwh <= 0.0 && r.electric_kwh <= 0.0
        && !r.makes.is_empty() && r.makes[0].1 > 0.0 && r.hours.iter().map(|h| h.hours).sum::<f64>() > 0.0
}

/// How far up or down a group moves its whole stair of prices on one day, as a ratio: at
/// random by half a rung either way. If all had their steps at the same prices, a town
/// that lacked one sack would see the price jump a whole rung. So the steps of many buyers
/// lie side by side and make a slope.
pub(crate) fn haggles(group: u32, good: u32, day: Day) -> f64 {
    let mut x = group.rotate_left(7) ^ good ^ (day.0 as u32).wrapping_mul(0x9E37_79B9);
    x = (x ^ (x >> 16)).wrapping_mul(0x85EB_CA6B);
    x = (x ^ (x >> 13)).wrapping_mul(0xC2B2_AE35);
    let u = (x >> 8) as f64 / (1u32 << 24) as f64;
    // From 1 / 1.19 to 1.19.
    0.84 + 0.35 * u
}

/// Does this group come for this good this week, if it comes once in `every` weeks?
///
/// This is asked for every group and every good that meets, so it is a few turns of a
/// whole number and not a [`Chance`]. Both phases were drawn by name, one from the game's
/// chance and one from the good's key, and the week is drawn afresh in every round.
pub(crate) fn comes(group: u32, good: u32, week: i32, every: u8) -> bool {
    if every <= 1 {
        return true;
    }
    let every = every as i32;
    let (round, within) = (week.div_euclid(every) as u32, week.rem_euclid(every) as u32);
    let mut x = group ^ good.rotate_left(13) ^ round.wrapping_mul(0x9E37_79B9);
    x = (x ^ (x >> 16)).wrapping_mul(0x85EB_CA6B);
    x = (x ^ (x >> 13)).wrapping_mul(0xC2B2_AE35);
    (x >> 8) % every as u32 == within
}
