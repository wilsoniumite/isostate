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
use crate::tools::OTHER;
use crate::town::*;
use crate::week::{Rows, held};
use base::*;
use board::{Call, Look, Plan, ProjectState, ProjectWhat, Tray};
use books::{BookAct, Why};
use judging::Ahead;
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
    /// What nets and boats have worn beyond what could be made good.
    pub owed: Vec<(GoodId, f32)>,
    /// Pounds that a run costs and brings this week, and runs a day that are wanted: why it goes or
    /// does not.
    #[serde(skip)]
    pub why: Vec<(&'static str, f32)>,
}

/// A day's runs. What a run cannot go without makes it smaller, and the books see to it. Nets, ropes and
/// boats only wear: one goes out with the old ones, and what they have lost by it is made good as soon as
/// there are new ones. After half a year of that they hold only half as well.
pub fn run(look: &Look, lay: &Lay, town: TownId, tf: &mut TownFarm, store: StoreId, out: &mut Tray) {
    for i in 0..tf.yards.len() {
        let kind = &lay.yards[tf.yards[i].kind as usize];
        let runs = tf.yards[i].runs.max(0.0) * at_hand(look, lay, tf, &tf.yards[i]) * tf.yards[i].blunt(look);
        if runs <= 0.0 { continue; }
        let y = &mut tf.yards[i];
        let whole = |n: f32| Amount::from_f64((n * runs) as f64);
        let mut takes: Vec<(GoodId, Amount)> = Vec::with_capacity(y.takes.len());
        for (g, n) in &y.takes {
            if cost::needed(look.facts, kind.recipe, *g) { takes.push((*g, whole(*n))); continue; }
            // A program that writes the bills: as much of it as there is, and the farmer writes the rest himself.
            if cost::helps(look.facts, kind.recipe, *g) { takes.push((*g, whole(*n).min(look.books.has(store, *g)))); continue; }
            let k = y.owed.iter().position(|o| o.0 == *g).unwrap_or_else(|| { y.owed.push((*g, 0.0)); y.owed.len() - 1 });
            let all = (*n * runs + y.owed[k].1) as f64;
            let now = all.min(look.books.has(store, *g).to_f64()).max(0.0);
            y.owed[k].1 = (all - now) as f32;
            takes.push((*g, Amount::from_f64(now)));
        }
        takes.retain(|t| t.1.is_some());
        let gives = kind.gives.iter().map(|(k, n)| (lay.goods[*k as usize], whole(*n))).filter(|t| t.1.is_some()).collect();
        out.book(Party::Farms(town), TAG_DAILY, BookAct::Run { store, takes, gives, why: Why::Made, rest: books::Rest::Usual });
    }
}

impl Yard {
    /// How well it goes with worn gear.
    fn blunt(&self, look: &Look) -> f32 {
        let late = |(g, owed): &(GoodId, f32)| {
            let a_week = self.takes.iter().find(|t| t.0 == *g).map_or(0.0, |t| t.1 * self.runs * 7.0);
            a_week > 0.0 && *owed > a_week * look.given(&cost::PUT_OFF) as f32
        };
        self.owed.iter().filter(|o| late(o)).map(|o| cost::blunt(look, o.0) as f32).fold(1.0, f32::min)
    }
}

/// Hours a day that the yards of a town want of one trade this week.
pub fn wants(tf: &TownFarm, trade: TradeId) -> f32 { tf.yards.iter().flat_map(|y| y.hours.iter().map(move |h| (h, y.runs))).filter(|(h, _)| h.0 == trade).map(|(h, runs)| h.1 * runs).sum() }

/// Of so many hands of a trade that the farms hold, those who are left for the fields: whoever was hired for the ice is at the ice.
pub fn leaves(tf: &TownFarm, trade: TradeId, held: f32) -> f32 { (held - wants(tf, trade) / WORKING).max(0.0) }

/// Share of a yard's runs for which there are hands. Farm hands do what a farm hand can,
/// when nothing more pressing waits: it stands among the work of the day that is nobody's own. Other trades are hired for it.
pub fn at_hand(look: &Look, lay: &Lay, tf: &TownFarm, y: &Yard) -> f32 {
    let help = look.given(&cost::WRONG_HAND) as f32;
    // Whoever does most of the work does what the others would have done as well, though he takes longer for it: a skipper writes
    // up the catch himself. Not one boat went out where a fleet found nobody to keep its books.
    let Some(main) = y.hours.iter().max_by(|a, b| a.1.total_cmp(&b.1)) else { return 1.0 };
    let (mut there, mut instead) = (1.0f32, 0.0f32);
    for (trade, hours) in &y.hours {
        let held = || tf.hire.iter().find(|h| h.trade == *trade).map_or(0.0, |h| h.held) * WORKING;
        let share = if Some(*trade) == lay.ids.farmhand { tf.got[OTHER] } else { (held() / wants(tf, *trade).max(1e-6)).min(1.0) };
        if *trade == main.0 { there = share; } else { instead += hours * (1.0 - share) / help; }
    }
    there * main.1 / (main.1 + instead).max(1e-9)
}

/// A plant of this kind has been finished.
pub fn stands(lay: &Lay, tf: &mut TownFarm, build: BuildId, size: f32, recipes: &[RecipeId]) {
    let kind = lay.yards.iter().position(|y| y.build == build && recipes.first().is_none_or(|r| *r == y.recipe));
    let Some(kind) = kind else { return };
    let y = place(tf, kind as u16);
    y.size += size;
    y.rising = 0.0;
}

/// The landings and ponds of a town that is no more belong to those farms from tomorrow to which all goes that it leaves. What is still being built stands on the board in their town
/// ([`grow_one`]) and is theirs when it is finished; if it was given up instead, nobody waits for it.
pub fn joins(tf: &mut TownFarm, theirs: Vec<Yard>) {
    for Yard { kind, size, rising: _, takes, hours, owed, runs: _, why: _ } in theirs {
        let y = place(tf, kind);
        y.size += size;
        if y.takes.is_empty() { (y.takes, y.hours) = (takes, hours); }
        for (g, n) in owed { match y.owed.iter_mut().find(|o| o.0 == g) { Some(o) => o.1 += n, None => y.owed.push((g, n)) } }
    }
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
            has: &[],
            lacks: &[],
        };
        let brings: f64 = yard.gives.iter().map(|(k, n)| tf.price(*k) * *n as f64).sum();
        let wants = wanted_a_day(look, town, tf, good, tf.price(main.0)).0 / main.1.max(1e-6) as f64;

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
                // One boat takes twice what the next one does. On a poor week the best still go out, and on a
                // good one the worst stay in.
                let pays = goes_out(brings / whole.max(1e-9), look.given(&YARDS_DIFFER));
                if pays > 0.05 {
                    let most = size * recipe.runs_a_year / if yard.lends == Lends::Frost { 60.0 } else { 300.0 };
                    let mut runs = most.min(wants) * pays;
                    if yard.lends == Lends::Fish { runs = limit::hold("fields: fish taken in a day", runs, 0.0, there * 0.02 / main.1.max(1e-6) as f64); }
                    y.runs = runs as f32;
                    y.takes = c.takes.iter().map(|(g, a)| (*g, *a as f32)).collect();
                    y.hours = c.hands.iter().map(|(t, h)| (*t, (h * harder) as f32)).collect();
                    offers = (brings / whole.max(1e-9)).max(1.0);
                    // Whom it would cost more than those who fish need for the same work is left to them. A fleet that wanted one
                    // overseer to six hundred hands, and shared what the catch left over by each one's wage, bid seven pounds for
                    // an hour of him in January, had put up the wage by that and bid forty-eight in February.
                    let main = y.hours.iter().max_by(|a, b| a.1.total_cmp(&b.1)).map_or(f64::INFINITY, |h| cost::wage(look, town, h.0));
                    let most = main / look.given(&cost::WRONG_HAND).max(0.05);
                    for (t, h) in &y.hours {
                        // Each trade by its own wage. With one wage for all, whoever keeps the accounts of
                        // twenty boats was offered a deckhand's, never came, and not one boat went out.
                        let pays = (cost::wage(look, town, *t).min(most) * offers) as f32;
                        match asked.iter_mut().find(|a| a.0 == *t) {
                            Some(a) => (a.1, a.2) = (a.1 + h * y.runs, a.2.max(pays)),
                            None => asked.push((*t, h * y.runs, pays)),
                        }
                    }
                }
            }
            if yard.lends == Lends::Fish && tf.yards[n].runs > 0.0 {
                let share = at_hand(look, lay, tf, &tf.yards[n]);
                let catch = (tf.yards[n].runs * share * main.1 * 7.0) as f64;
                for (tract, _) in &sea {
                    let part = rows.lives[*tract as usize].fish as f64 / there;
                    changes.push(Change::Fish { tract: *tract, tonnes: (catch * part) as f32 });
                }
            }
            for (g, n) in tf.yards[n].takes.clone() {
                let price = cost::to_have(look, town, g).unwrap_or(0.0);
                let y = tf.yards.iter().find(|y| y.kind == kind as u16);
                let amount = n * y.map_or(0.0, |y| y.runs) * rate::MONTH as f32 + y.and_then(|y| y.owed.iter().find(|o| o.0 == g)).map_or(0.0, |o| o.1);
                // What the farms grow themselves is in the barn already.
                if amount > 0.0 && price > 0.0 && lay.good(g).is_none() { tf.wants.push(Want { good: g, amount, worth: (price * offers) as f32, day: 0, sows: false }); }
            }
        }

        if !thinks { continue; }
        grow_one(look, lay, town, tf, kind as u16, harder, &ask, patience, out);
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

/// Of those who fish or keep a pond, the part for whom it pays when it brings so many times what it costs the
/// middling one.
fn goes_out(times: f64, differ: f64) -> f64 {
    let x = maths::pow(times.max(0.0), 1.0 / differ.max(0.02));
    if x.is_finite() { x / (1.0 + x) } else { 1.0 }
}

/// Would one more yard of this kind pay, with its building, for what would be bought beyond what his yards can make?
///
/// It stands for longer than a good stays dear, so he goes by what its fish or ice will fetch from then on, as whoever plants an orchard does ([`judging::Ahead`]). How much would be
/// bought for years he sees as a founder does ([`cost::more`]): half way down from there to what it costs him. And he asks for no more of it than he can pay for, with what a
/// lender gives for his part; next year he may add to it. In a country of 70,000 people with a quarter of a million pounds a pond of a hundred hectares was asked
/// for once, for many times the fish that anybody had ever bought, and for three years all that the farms had to spare lay in its purse.
#[allow(clippy::too_many_arguments)]
fn grow_one(look: &Look, lay: &Lay, town: TownId, tf: &mut TownFarm, kind: u16, harder: f64, ask: &dyn Fn(bool, f64) -> cost::RunAsk<'static>, patience: f64, out: &mut Tray) {
    let yard = &lay.yards[kind as usize];
    let runs_a_year = look.facts.recipes[yard.recipe].runs_a_year;
    let build = &look.facts.builds[yard.build];
    let y = place(tf, kind);
    let (size, rising) = (y.size as f64, y.rising as f64);
    // What is on the board already counts, whoever asked for it.
    let on_board = look.board.projects_alive().any(|(_, p)| {
        p.town == town
            && matches!(p.for_whom, Party::Farms(_))
            && matches!(p.state, ProjectState::Waiting | ProjectState::Rising | ProjectState::Stopped)
            && matches!(&p.what, ProjectWhat::Plant { build, .. } if *build == yard.build)
    });
    if rising > 0.0 || on_board { return; }
    let Some(purse) = tf.purse else { return };
    let habit = prices::habit(look, tf.key, patience);
    let fetches = |k: u16| {
        let (now, seen) = (tf.price(k), prices::seen(look, town, look.facts.ware(facts::Ware::Good(lay.goods[k as usize]))));
        Ahead { now, usual: Ahead::of(&habit, &seen, None).map_or(now, |a| a.usual) }.from_then_on(look.givens, 0.0, patience)
    };
    let (main, each) = (yard.gives[0].0, yard.gives[0].1.max(1e-6) as f64);
    let beside: f64 = yard.gives[1..].iter().map(|(k, n)| fetches(*k) * *n as f64).sum();
    let Some(c) = cost::run(look, &ask(false, 1.0f64.clamp(build.sizes[0], build.sizes[1]))) else { return };
    let (costs, now) = (((c.whole + c.beside) * harder - beside) / each, fetches(main));
    if now <= costs { return; }
    let at = (costs + now) / 2.0;
    let Some(market) = cost::more::Market::at(look, town, lay.goods[main as usize]) else { return };
    // What his yards make is sold, as far as so much is bought.
    let one = each * runs_a_year.max(1e-6);
    let his = market.used.min(ByYear::of(size * one).a_month());
    let lacks = market.room_of(his, at).a_year().0 / one * harder.min(1.0) - size;
    let new = lacks.min(build.sizes[1]);
    if new < build.sizes[0].max(0.02) || new < size * 0.15 { return; }
    let Some(bill) = cost::build(look, town, yard.build, new) else { return };
    let own = look.books.can_pay(purse).to_f64() * 0.1;
    let could = own / (1.0 - look.given(&cost::given::LENT)).max(1e-3);
    let new = new * (could / bill.coin.max(1e-9)).min(1.0);
    if new < build.sizes[0].max(0.02) { return; }
    let Some(bill) = cost::build(look, town, yard.build, new) else { return };
    let Some(run) = cost::run(look, &ask(true, new)) else { return };
    let a_year = ByYear::of((at * each + beside - (run.whole + run.beside) * harder) * new * runs_a_year);
    let hope = cost::Hope { a_year, grows: 0.0, years: 20.0, wait: bill.months / 12.0, scrap: 0.0, patience };
    if hope.worth() <= bill.coin { return; }
    place(tf, kind).rising = new as f32;
    out.call(Call::Build(Box::new(Plan {
        for_whom: Party::Farms(town),
        purse,
        town,
        what: ProjectWhat::Plant { build: yard.build, size: new as f32, recipes: vec![yard.recipe], lode: None, deep_m: 0.0, onto: None, rooms: false },
        plot: None,
        cost: Coin::from_f64(bill.coin),
        a_year: a_year.kept(),
        own: Coin::from_f64(own.min(bill.coin)),
        why: Said::new("fields.builds.yard").with(Arg::Build(yard.build)).with(Arg::Town(town)),
    })));
}
