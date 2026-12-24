//! Farm buildings that make something by themselves: landings for boats, greenhouses, fish
//! ponds, ice houses. Any recipe whose plant is of the kind `farm` belongs here and is run
//! by the farms of a town. One more of them is one more entry in the facts.
//!
//! A landing fishes the waters near its town. Whoever leaves a fish in the sea leaves it
//! for the next boat, so boats go out as long as a day's catch pays for the day, and no
//! further thought is given to next year. That is why a sea can be emptied.

use crate::gather::wanted_a_day;
use crate::given::*;
use crate::lay::*;
use crate::plot::*;
use crate::prices;
use crate::town::*;
use crate::week::{Rows, held};
use base::*;
use board::{Call, Look, Plan, ProjectState, ProjectWhat, Tray};
use books::{BookAct, Why};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Yard {
    /// A place in `Lay::yards`.
    pub kind: u16,
    /// How large its plant is, and how much more is being built.
    pub size: f32,
    pub rising: f32,
    /// Runs a day that are planned this week.
    pub runs: f32,
    /// What a run takes here: goods, and hours of each trade.
    pub takes: Vec<(GoodId, f32)>,
    pub hours: Vec<(TradeId, f32)>,
    /// Pounds that a run costs and brings this week, and runs a day that are wanted: why it goes or
    /// does not.
    #[serde(skip)]
    pub why: Vec<(&'static str, f32)>,
}

/// A day's runs. What is missing from the barn makes the run smaller; the books see to it.
pub fn run(lay: &Lay, town: TownId, tf: &TownFarm, store: StoreId, out: &mut Tray) {
    for y in tf.yards.iter().filter(|y| y.runs > 0.0) {
        let kind = &lay.yards[y.kind as usize];
        let runs = y.runs * at_hand(tf, y);
        if runs <= 0.0 { continue; }
        let whole = |n: f32| Amount::from_f64((n * runs) as f64);
        let takes = y.takes.iter().map(|(g, n)| (*g, whole(*n))).filter(|t| t.1.is_some()).collect();
        let gives = kind.gives.iter().map(|(k, n)| (lay.goods[*k as usize], whole(*n))).filter(|t| t.1.is_some()).collect();
        out.book(Party::Farms(town), TAG_DAILY, BookAct::Run { store, takes, gives, why: Why::Made });
    }
}

/// Share of a yard's runs for which there are hands. Farm hands do what a farm hand can,
/// when nothing more pressing waits; other trades are hired for it.
pub fn at_hand(tf: &TownFarm, y: &Yard) -> f32 {
    let mut least = 1.0f32;
    for (trade, _) in &y.hours {
        let wants: f32 = tf.yards.iter().flat_map(|y| y.hours.iter().map(move |h| (h, y.runs))).filter(|(h, _)| h.0 == *trade).map(|(h, runs)| h.1 * runs).sum();
        let held = tf.hire.iter().find(|h| h.trade == *trade).map_or(0.0, |h| h.held) * WORKING;
        least = least.min((held / wants.max(1e-6)).min(1.0));
    }
    least
}

/// A plant of this kind has been finished.
pub fn stands(lay: &Lay, tf: &mut TownFarm, build: BuildId, size: f32, recipes: &[RecipeId]) {
    let kind = lay.yards.iter().position(|y| y.build == build && recipes.first().is_none_or(|r| *r == y.recipe));
    let Some(kind) = kind else { return };
    let y = place(tf, kind as u16);
    y.size += size;
    y.rising = 0.0;
}

fn place(tf: &mut TownFarm, kind: u16) -> &mut Yard {
    let at = match tf.yards.iter().position(|y| y.kind == kind) {
        Some(at) => at,
        None => {
            tf.yards.push(Yard { kind, ..Yard::default() });
            tf.yards.len() - 1
        }
    };
    &mut tf.yards[at]
}

/// The waters a boat from this town reaches in a day: tract, and share of its fish in the
/// water beside as many as it could hold.
fn waters(look: &Look, rows: &Rows, town: TownId, list: &[u32]) -> Vec<(u32, f32)> {
    let mut out: Vec<(u32, f32)> = list.iter().filter(|i| rows.lay.place[**i as usize].fish > 0.0).map(|i| (*i, 0.0)).collect();
    if let Some(at) = look.board.towns.get(town).map(|t| t.middle) {
        let far = look.given(&BOATS_KM) * 1000.0;
        // Water belongs to no town, so it is found from its middle.
        out.extend(rows.lay.waters.iter().filter(|i| rows.lay.place[**i as usize].at.far(at) < far).map(|i| (*i, 0.0)));
    }
    out.sort_unstable_by_key(|w| w.0);
    out.dedup_by_key(|w| w.0);
    for w in &mut out { w.1 = rows.lives[w.0 as usize].fish / rows.lay.place[w.0 as usize].fish.max(1e-6); }
    out
}

/// The week's plan for each yard: how many runs, what they take and whom they need; and
/// once a month whether a larger one, or a new one, would pay.
///
/// What a run leaves over is shared among all it buys, by their weight in the bill. A yard
/// that offered the whole of it to its hands and again for its salt would pay it twice.
#[allow(clippy::too_many_arguments)]
pub fn plan(look: &Look, rows: &Rows, town: TownId, tf: &mut TownFarm, list: &[u32], monthly: bool, out: &mut Tray, changes: &mut Vec<Change>) {
    let lay = rows.lay;
    let mut asked: Vec<(TradeId, f32, f32)> = Vec::new();
    let patience = prices::patience(look, tf.key);
    let frost = list.first().is_some_and(|i| lay.warmth[*i as usize][look.day.month().0 as usize] < -1.0);
    for (kind, yard) in lay.yards.iter().enumerate() {
        let has = tf.yards.iter().position(|y| y.kind == kind as u16);
        // Those that stand are seen to every week. A new one is thought of once a year or so.
        let thinks = monthly && look.chance.who(tf.key).on(look.day).why("a yard").nth(kind as i64).happens(1.0 / 13.0);
        if has.is_none() && !thinks { continue; }
        let recipe = &look.facts.recipes[yard.recipe];
        let build = &look.facts.builds[yard.build];
        let ready = !recipe.forbidden && prices::knows(look, town, &recipe.knows) && prices::knows(look, town, &build.knows);
        if !ready { continue; }

        // The waters, and how thin the fish are in them. A day's work catches as much less.
        let sea = if yard.lends == Lends::Fish { waters(look, rows, town, list) } else { Vec::new() };
        let full: f64 = sea.iter().map(|w| lay.place[w.0 as usize].fish as f64).sum();
        let there: f64 = sea.iter().map(|w| rows.lives[w.0 as usize].fish as f64).sum();
        let harder = if yard.lends == Lends::Fish {
            if there <= 1.0 { continue; }
            // The hours in the facts are for a water fished down to about half.
            (0.5 * full / there).max(0.5)
        } else {
            1.0
        };

        let main = yard.gives[0];
        let good = lay.goods[main.0 as usize];
        let size = has.map_or(0.0, |n| tf.yards[n].size) as f64;
        let ask = |only_run: bool, size: f64| cost::RunAsk {
            recipe: yard.recipe,
            town,
            runs_a_year: size * recipe.runs_a_year,
            size,
            skill: None, but: &[],
            patience,
            river_kw: 0.0,
            ground: None,
            only_run,
        };
        let brings: f64 = yard.gives.iter().map(|(k, n)| tf.price(*k) * *n as f64).sum();
        let wants = wanted_a_day(look, town, tf, good) / main.1.max(1e-6) as f64;

        if let Some(n) = has.filter(|n| tf.yards[*n].size > 0.0) {
            let cost = cost::run(look, &ask(true, size));
            // How many times its price each thing in the bill is worth to it.
            let mut offers = 1.0;
            let y = &mut tf.yards[n];
            y.runs = 0.0;
            let season = yard.lends != Lends::Frost || frost;
            if let Some(c) = cost.filter(|_| season) {
                // `beside` is already off the whole; it is counted in what the run brings.
                let whole = (c.whole + c.beside) * harder;
                y.why = vec![("costs", whole as f32), ("brings", brings as f32), ("wanted", wants as f32), ("harder", harder as f32)];
                if whole < brings {
                    let most = size * recipe.runs_a_year / if yard.lends == Lends::Frost { 60.0 } else { 300.0 };
                    let mut runs = most.min(wants);
                    if yard.lends == Lends::Fish { runs = limit::hold("fields: fish taken in a day", runs, 0.0, there * 0.02 / main.1.max(1e-6) as f64); }
                    y.runs = runs as f32;
                    y.takes = c.takes.iter().map(|(g, a)| (*g, *a as f32)).collect();
                    y.hours = c.hands.iter().map(|(t, h)| (*t, (h * harder) as f32)).collect();
                    let hours: f64 = c.hands.iter().map(|h| h.1).sum();
                    offers = brings / whole.max(1e-9);
                    let pays = (c.parts.wages as f64 / hours.max(1e-6) * offers) as f32;
                    for (t, h) in &y.hours {
                        match asked.iter_mut().find(|a| a.0 == *t) {
                            Some(a) => (a.1, a.2) = (a.1 + h * y.runs, a.2.max(pays)),
                            None => asked.push((*t, h * y.runs, pays)),
                        }
                    }
                }
            }
            if yard.lends == Lends::Fish && tf.yards[n].runs > 0.0 {
                let share = at_hand(tf, &tf.yards[n]);
                let catch = (tf.yards[n].runs * share * main.1 * 7.0) as f64;
                for (tract, _) in &sea {
                    let part = rows.lives[*tract as usize].fish as f64 / there;
                    changes.push(Change::Fish { tract: *tract, tonnes: (catch * part) as f32 });
                }
            }
            for (g, n) in tf.yards[n].takes.clone() {
                let price = cost::to_have(look, town, g).unwrap_or(0.0);
                let amount = n * tf.yards.iter().find(|y| y.kind == kind as u16).map_or(0.0, |y| y.runs) * 30.0;
                // What the farms grow themselves is in the barn already.
                if amount > 0.0 && price > 0.0 && lay.good(g).is_none() { tf.wants.push(Want { good: g, amount, worth: (price * offers) as f32, day: 0 }); }
            }
        }

        if !thinks { continue; }
        grow_one(look, town, tf, kind as u16, yard, recipe.runs_a_year, wants * harder.min(1.0), brings, harder, &ask, patience, out);
    }

    // Trades of the yards that farm hands are not.
    tf.hire.retain(|h| Some(h.trade) == lay.ids.farmhand || asked.iter().any(|a| a.0 == h.trade));
    for (trade, hours, pays) in asked {
        if Some(trade) == lay.ids.farmhand { continue; }
        let hours = hours / WORKING;
        let steps = market::steps(Price::from_f64(pays as f64), Amount::from_f64(hours as f64), look.given(&PUTS_OFF)).map(|(price, amount)| (price.to_f64() as f32, amount.to_f64() as f32));
        let mine = Hire { trade, held: held(look, town, trade, look.day), steps, steady: hours * 0.5 };
        match tf.hire.iter_mut().find(|h| h.trade == trade) {
            Some(h) => *h = mine,
            None => tf.hire.push(mine),
        }
    }
}

/// Would one more yard of this kind pay, with its building, for what is wanted in vain?
#[allow(clippy::too_many_arguments)]
fn grow_one(look: &Look, town: TownId, tf: &mut TownFarm, kind: u16, yard: &YardLay, runs_a_year: f64, wants: f64, brings: f64, harder: f64, ask: &dyn Fn(bool, f64) -> cost::RunAsk<'static>, patience: f64, out: &mut Tray) {
    let build = &look.facts.builds[yard.build];
    let y = place(tf, kind);
    let (size, rising) = (y.size as f64, y.rising as f64);
    // What is on the board already counts, whoever asked for it.
    let on_board = look.board.projects_alive().any(|(_, p)| {
        p.town == town
            && p.for_whom == Party::Farms(town)
            && matches!(p.state, ProjectState::Waiting | ProjectState::Rising | ProjectState::Stopped)
            && matches!(&p.what, ProjectWhat::Plant { build, .. } if *build == yard.build)
    });
    if rising > 0.0 || on_board { return; }
    let lacks = wants * 365.0 / runs_a_year.max(1e-6) - size;
    let new = lacks.min(build.sizes[1]);
    if new < build.sizes[0].max(0.02) || new < size * 0.15 { return; }
    let Some(c) = cost::run(look, &ask(false, new)) else { return };
    let whole = (c.whole + c.beside) * harder;
    if brings <= whole { return; }
    let Some(bill) = cost::build(look, town, yard.build, new) else { return };
    let Some(run) = cost::run(look, &ask(true, new)) else { return };
    let a_year = (brings - (run.whole + run.beside) * harder) * new * runs_a_year;
    let hope = cost::Hope { a_year, grows: 0.0, years: 20.0, wait: bill.months / 12.0, scrap: 0.0, patience };
    if hope.worth() <= bill.coin { return; }
    let Some(purse) = tf.purse else { return };
    let own = (look.books.coin(purse).to_f64() * 0.1).min(bill.coin);
    place(tf, kind).rising = new as f32;
    out.call(Call::Build(Box::new(Plan {
        for_whom: Party::Farms(town),
        purse,
        town,
        what: ProjectWhat::Plant { build: yard.build, size: new as f32, recipes: vec![yard.recipe], lode: None, deep_m: 0.0, onto: None },
        plot: None,
        cost: Coin::from_f64(bill.coin),
        a_year: Coin::from_f64(a_year),
        own: Coin::from_f64(own),
        why: Said::new("fields.builds.yard").with(Arg::Build(yard.build)).with(Arg::Town(town)),
    })));
}
