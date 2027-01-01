//! With what the farms of a town do each kind of work, and what they go to the fair for. That is one sum.
//!
//! A farmer who has to plough looks into his yard and round the fair. What stands in the yard is paid for: it works on for what it eats, for
//! what its plough wears and for whoever walks with it. A beast at the fair costs its price besides, and the waiting for that. So all ways to do the work stand in a
//! line, by what a hand's hour of it costs ([`line_up`]): the cheapest does as much as it can, the next takes what that has left, and what
//! nothing does for less than hands do, hands do. It is the line in which `cost` puts hands and machines, with what is
//! really there and can really be had. A yard with too few horses and none for sale so ploughs with these and with the oxen that are for sale.
//!
//! What he sends for stands in that line, and what he gives for it is read off the same one: he takes a few of the beasts out of it and sees what
//! their work costs by those behind them ([`instead`]). All that would take their place costs more than what he has bought, or it would have been bought first. So a beast that he means to have
//! is always worth its price to him. One of his own he sells for as much as he would give for another like it, as long as there are others for sale, and else for what that work would cost him without it
//! ([`Team::parts_at`]).
//!
//! There were two sums once. One chose the team, over the part of the work that it could do and without the waiting. The other said what a beast was worth, beside
//! the cheapest other team over all of the work, though that might be one that nobody had for sale. So for years the farms of a town meant to plough with oxen, dug nearly all of
//! it by hand for want of two thousand of them, and never sent for one, at three pounds: buffaloes would have been as good, and there were none. A sum by the spade alone is no better. By that
//! a horse is worth two hundred pounds wherever an hour costs a penny, though a yoke of oxen for ten does the same field. The spade counts here for as much of
//! the work as nobody has a beast for, and for no more.
//!
//! **How many can be had** is counted ([`cost::for_sale`]): what stood unsold at the last market and what is sold in the half year until he ploughs again. That somebody once named a price is no beast. And
//! where steers are parted with he can break them in himself ([`crate::breed`]), for the price of a steer and a winter's work.

use crate::breed;
use crate::given::*;
use crate::lay::Lay;
use crate::plot::NONE;
use crate::tools::*;
use crate::town::TownFarm;
use base::*;
use board::Look;

/// The beasts of one kind before the ploughs, drills and carts of a town's farms, as they reckoned this week.
#[derive(Clone, Copy, Debug)]
pub struct Team {
    pub good: GoodId,
    /// How many of those that they have are at work, and how many more they would buy.
    pub works: f32,
    pub lacks: f32,
    /// Are there more for sale than they send for, as many as they could buy in a week?
    pub others: bool,
    /// Pounds that one costs, and at the most one is worth to them of those that work and of those that they lack: what its work would cost without it.
    pub costs: f32,
    pub worth: f32,
    pub lacks_worth: f32,
}

impl Team {
    /// Pounds that they give for one that they lack, if it saves them so much.
    pub fn gives(&self, worth: f32) -> f32 { (self.costs * DEARLY).min(worth) }
    /// Pounds for which they part with one that works. A farm whose yard is full asks no more for it than one that lacks some and bids for them: both can buy another.
    pub fn parts_at(&self) -> f32 { if self.others { self.gives(self.worth) } else { self.worth } }
}

/// The beasts of one kind that there are for this week's sum. Each job takes its own out of them, for a beast that ploughs all day sows no corn.
struct Yard {
    good: GoodId,
    /// How many stand there with nothing to do yet, how many can still be had until they are wanted, and how many merchants could bring from another town.
    left: f64,
    comes: f64,
    afar: f64,
    costs: Option<f64>,
}

/// A team's beasts: which, how large a part of one an hour takes, and for how many years one works.
#[derive(Clone, Copy)]
struct Beast {
    good: GoodId,
    each: f64,
    years: f64,
}

/// One way to do a kind of work: a team or a machine.
struct Way<'a> {
    at: u16,
    h: &'a HelperLay,
    does: f64,
    beast: Option<Beast>,
    /// Pounds for a hand's hour of the work by what stands in the yards, and by beasts that are bought for it.
    costs: [f64; 2],
    /// The part of what it can do at all for which there is everything that it takes, and the part for which there would be if they bought all that they
    /// can.
    there: f64,
    reach: f64,
    /// The same if merchants brought what lies unsold elsewhere: so far somebody would hear it if they asked for more. And if there were beasts without end.
    heard: f64,
    can: f64,
    /// Of `costs`, what is the machine's own: its wear and the waiting for its price.
    own: f64,
}

impl Way<'_> {
    fn share(&self) -> f64 { self.h.share as f64 }
    fn drawn_by(&self, good: GoodId) -> bool { self.beast.is_some_and(|b| b.good == good) }
}

/// How the work is done: of all of it, the part of each way by what stands in the yards, by what is bought, and by what they ask for beyond all that can be had; and
/// pounds for a hand's hour of it.
struct Line {
    parts: Vec<[f64; 3]>,
    whole: f64,
}

impl Line {
    fn part(&self, n: usize) -> f64 { self.parts[n].iter().sum() }
    fn pounds(&self, ways: &[Way], n: usize) -> f64 {
        // What nobody can buy costs without end, and nought times that is no number.
        self.parts[n].iter().zip([0, 1, 1]).filter(|p| *p.0 > 0.0).map(|(part, new)| part * ways[n].costs[new]).sum()
    }
    /// The way that does most.
    fn first(&self) -> Option<usize> { (0..self.parts.len()).filter(|n| self.part(*n) > 0.0).max_by(|a, b| self.part(*a).total_cmp(&self.part(*b)).then(b.cmp(a))) }
}

/// Puts the ways in a line by what an hour's worth of the work costs, and lets each do what it can of what those before it have left. They have taken the easiest
/// of it. No way does more than `most` says. What is left over then one of them may be asked to do, up to so much of all the work.
fn line_up(ways: &[Way], wage: f64, most: &dyn Fn(usize) -> f64, asked: Option<(usize, f64)>) -> Line {
    let mut order: Vec<(f64, usize, usize)> = (0..ways.len()).flat_map(|n| [0, 1].map(|new| (ways[n].costs[new], new, n))).filter(|o| o.0 < wage).collect();
    order.sort_by(|a, b| a.0.total_cmp(&b.0).then((a.1, a.2).cmp(&(b.1, b.2))));
    if let Some((n, _)) = asked { order.push((ways[n].costs[1], 2, n)); }
    let mut line = Line { parts: vec![[0.0; 3]; ways.len()], whole: 0.0 };
    let mut done = 0.0;
    for (costs, new, n) in order {
        let w = &ways[n];
        let can = match new { 0 => w.there * w.share(), 1 => (w.reach - w.there).max(0.0) * w.share(), _ => asked.map_or(0.0, |a| a.1) };
        let part = can.min(w.share() - done).min(most(n).min(w.can * w.share()) - line.part(n)).max(0.0);
        line.parts[n][new] = part;
        line.whole += part * costs;
        done += part;
    }
    line.whole += (1.0 - done) * wage;
    line
}

/// The line of whoever does the work today and buys for it: and what is left when he has bought all that there is he asks for all the same, or nobody would hear that more are
/// wanted, of the kind by which he would save most with as many as there are.
fn with_all_he_asks(ways: &[Way], wage: f64) -> Line {
    let line = line_up(ways, wage, &|_| f64::INFINITY, None);
    let saves = |w: &Way| w.heard * (wage - w.costs[1]);
    let done: f64 = (0..ways.len()).map(|n| line.part(n)).sum();
    // No more than there are ploughs and fuel for, those among them that it has work for already.
    let rest = |n: usize| (ways[n].can * ways[n].share() - line.part(n)).min(ways[n].share() - done);
    let asked = (0..ways.len()).filter(|n| ways[*n].heard > 0.0 && ways[*n].costs[1] < wage && rest(*n) > 1e-6).max_by(|a, b| saves(&ways[*a]).total_cmp(&saves(&ways[*b])).then(b.cmp(a))).map(|n| (n, rest(n)));
    if asked.is_some() { line_up(ways, wage, &|_| f64::INFINITY, asked) } else { line }
}

/// Part of its beasts or machines that a farm parts with, or sends for, in one week: what one more or less of them is worth is asked of so many.
const A_FEW: f64 = TEAMS_A_WEEK as f64;

/// Pounds for a hand's hour of the work that some of the ways do, if a few of their beasts or machines were not there: by those that come behind them in the line. None where they do nothing.
fn instead(ways: &[Way], wage: f64, line: &Line, theirs: &dyn Fn(&Way) -> bool) -> Option<f64> {
    let mine = |l: &Line| (0..ways.len()).filter(|n| theirs(&ways[*n])).map(|n| (l.part(n), l.pounds(ways, n))).fold((0.0, 0.0), |a, b| (a.0 + b.0, a.1 + b.1));
    // Nobody has more of what is asked for beyond all that there is, whoever else is missing.
    let asked = (0..ways.len()).find(|n| line.parts[*n][2] > 0.0).map(|n| (n, line.parts[n][2]));
    let fewer = |n: usize| if theirs(&ways[n]) { line.part(n) * (1.0 - A_FEW) } else { f64::INFINITY };
    let less = line_up(ways, wage, &fewer, asked);
    let (was, now) = (mine(line), mine(&less));
    let gone = was.0 - now.0;
    (gone > 1e-9).then(|| ((less.whole - now.1) - (line.whole - was.1)) / gone)
}

/// Pounds for one more machine that does a kind of work for so many hours in a year: what it saves in all the years until it is worn out.
fn machine_worth(w: &Way, line: &Line, ways: &[Way], n: usize, wage: f64, season: f64, patience: f64) -> f64 {
    let Some(other) = instead(ways, wage, line, &|o| o.h.good == w.h.good) else { return 0.0 };
    let bare = line.pounds(ways, n) / line.part(n).max(1e-9) - w.own;
    let years = (w.h.life as f64 / season).max(0.5);
    ((other - bare) * w.does).max(0.0) * season * maths::annuity(patience, years)
}

/// Pounds for one beast of a team at which the work costs as much by it as by what would do it instead: he pays today, and has it bit by bit.
fn beast_worth(w: &Way, b: Beast, other: f64, patience: f64) -> f64 { ((other - w.costs[0]) * w.does / b.each.max(1e-9) * maths::annuity(patience, b.years) / b.years).max(0.0) }

/// What the farms of a town go by when they ask how to do a job.
struct Asks<'a> {
    look: &'a Look<'a>,
    lay: &'a Lay,
    town: TownId,
    wage: f64,
    patience: f64,
    /// The same for the price of beasts.
    beasts_wait: f64,
    turns: Option<(GoodId, f32, f32)>,
    fleet: &'a [f32],
}

impl<'a> Asks<'a> {
    /// All that is known, used here and allowed. `beasts` says how large a part of those that it takes is there, could be had and could be brought from afar, and what one costs; `can` how much of its part of
    /// the work a way could do with the machines and the fuel that are there or to be had.
    fn ways(&self, job: usize, uses: &dyn Fn(IdeaId) -> bool, beasts: &dyn Fn(Beast, f64) -> ([f64; 3], Option<f64>), can: &dyn Fn(&HelperLay, f64) -> f64) -> Vec<Way<'a>> {
        let (look, lay, town) = (self.look, self.lay, self.town);
        let season = season_hours(look, job);
        let mut out = Vec::new();
        for k in &lay.tools_for[job] {
            let h = &lay.helpers[*k as usize];
            let facts = &look.facts.helpers[h.helper];
            if !crate::prices::knows(look, town, &facts.knows) || !cost::newest(look.facts, &facts.knows).is_none_or(uses) { continue; }
            // A law may keep the work for people.
            if lay.ids.farmhand.is_some_and(|t| cost::kept(look, town, t, facts.task)) { continue; }
            let Some(price) = cost::to_have(look, town, facts.good).filter(|p| p.is_finite()) else { continue };
            let does = does_here(look, town, h);
            let Some(run) = an_hour(look, lay, town, h, self.wage, price, self.turns) else { continue };
            // Part of the waiting is spared where the machine stands in the yard already.
            let there = self.fleet.get(h.good as usize).copied().unwrap_or(0.0);
            let waiting = price * self.patience / season * if there > 0.5 { 0.5 } else { 1.0 };
            let runs = (run + waiting) / does;
            let can = can(h, does).clamp(0.0, 1.0);
            let beast = beast_of(look, h);
            let (parts, buys) = match beast {
                Some(b) => {
                    let (parts, costs) = beasts(b, h.share as f64 / does * b.each * b.years);
                    let buys = costs.map_or(f64::INFINITY, |p| runs + a_beast(b, p, self.beasts_wait) / does);
                    (if buys.is_finite() { parts } else { [parts[0]; 3] }, buys)
                }
                None => ([1.0; 3], f64::INFINITY),
            };
            let [there, reach, heard] = parts.map(|part| part.min(can));
            out.push(Way { at: *k, h, does, beast, costs: [runs, buys], there, reach, heard, can, own: (waiting + price / h.life as f64) / does });
        }
        out
    }

    /// The tool that this comes to, for whoever needs one name for it: that which does most of the work.
    fn tool(&self, job: usize, ways: &[Way], line: &Line) -> Tool {
        let Some(n) = line.first() else { return Tool { cost: 0.0, ..Tool::default() } };
        let w = &ways[n];
        Tool { helper: w.at, does: w.does as f32, cost: (line.pounds(ways, n) / line.part(n)) as f32, worth: machine_worth(w, line, ways, n, self.wage, season_hours(self.look, job), self.patience) as f32 }
    }
}

/// Which beasts go before it, if any do.
fn beast_of(look: &Look, h: &HelperLay) -> Option<Beast> { h.burns.iter().find_map(|(good, each)| cost::works_years(look, *good).map(|years| Beast { good: *good, each: *each as f64, years: years.max(0.1) })) }

/// Pounds for the beasts of a team in one of its hours, if they are bought for so much: he pays for them today, and has it back bit by bit.
fn a_beast(b: Beast, price: f64, patience: f64) -> f64 { price * b.each * b.years / maths::annuity(patience, b.years).max(1e-6) }

/// What wears out of the beasts of a team in one of its hours, at today's prices. None where nobody can say what one costs.
pub fn wears_out(look: &Look, town: TownId, h: &HelperLay) -> Option<f64> { beast_of(look, h).map_or(Some(0.0), |b| Some(a_beast(b, cost::to_have(look, town, b.good)?, 0.0))) }

/// With what a job is done where nobody has anything yet and all that is known can be had: for the plan of a country. The one way does it by which all of the work comes cheapest, and
/// hands what that leaves. Of its beasts there counts what wears out, and no waiting for their price: they have stood in the yards for as long as anybody remembers, and nobody has to
/// lay it out.
#[allow(clippy::too_many_arguments)]
pub fn with_all_to_buy(look: &Look, lay: &Lay, town: TownId, job: usize, wage: f64, patience: f64, turns: Option<(GoodId, f32, f32)>, fleet: &[f32], uses: &dyn Fn(IdeaId) -> bool) -> Tool {
    let asks = Asks { look, lay, town, wage, patience, beasts_wait: 0.0, turns, fleet };
    let ways = asks.ways(job, uses, &|b, _| ([0.0, 1.0, 1.0], cost::to_have(look, town, b.good)), &|_, _| 1.0);
    let whole = |n: usize| { let w = &ways[n]; wage * (1.0 - w.share()) + w.costs[usize::from(w.beast.is_some())] * w.share() };
    let best = (0..ways.len()).filter(|n| whole(*n) < wage).min_by(|a, b| whole(*a).total_cmp(&whole(*b)).then(a.cmp(b)));
    asks.tool(job, &ways, &line_up(&ways, wage, &|n| if Some(n) == best { f64::INFINITY } else { 0.0 }, None))
}

/// Of one way to do a job, for whoever wants to see how the farms choose.
pub struct Told {
    pub at: u16,
    pub drawn_by: Option<GoodId>,
    pub figures: [(&'static str, f64); 8],
}

/// With what a job is done on which part of the land: the newest that some have taken to, and what the rest go on with.
type Chosen = (Tool, Tool, f32);

impl TownFarm {
    /// Once a week: what they do each kind of work with, and which beasts they have before it and lack.
    pub fn chooses(&mut self, look: &Look, lay: &Lay, town: TownId, patience: f64) {
        let (chosen, teams, _) = self.reckons(look, lay, town, patience, JOBS);
        for (job, c) in chosen.into_iter().enumerate() { (self.tools[job], self.olds[job], self.parts[job]) = c; }
        self.beasts = teams;
    }

    /// Every way to do a job that is known in a town and what they think of it.
    pub fn ways(&self, look: &Look, lay: &Lay, town: TownId, job: usize) -> Vec<Told> { self.reckons(look, lay, town, crate::prices::patience(look, self.key), job).2 }

    /// How many beasts of each kind they lack for all their work.
    pub fn lacks_beasts(&self, look: &Look, lay: &Lay, town: TownId) -> f64 { self.reckons(look, lay, town, crate::prices::patience(look, self.key), JOBS).1.iter().map(|t| t.lacks as f64).sum() }

    fn reckons(&self, look: &Look, lay: &Lay, town: TownId, patience: f64, told: usize) -> (Vec<Chosen>, Vec<Team>, Vec<Told>) {
        let wage = self.wage as f64;
        let asks = Asks { look, lay, town, wage, patience, beasts_wait: patience, turns: self.turns, fleet: &self.fleet };
        let mut yards = self.yards_of(look, lay, town);
        let mut teams: Vec<Team> = yards.iter().map(|y| Team { good: y.good, works: 0.0, lacks: 0.0, others: false, costs: y.costs.unwrap_or(0.0) as f32, worth: 0.0, lacks_worth: 0.0 }).collect();
        let (mut chosen, mut said) = (Vec::with_capacity(JOBS), Vec::new());
        for job in 0..JOBS {
            let yearly = self.yearly[job] as f64;
            let can = |h: &HelperLay, does: f64| self.can(look, lay, town, job, h, does);
            // `stands` are the beasts for all that a way can do of a hand's hour each year.
            let beasts = |b: Beast, stands: f64| {
                let Some(y) = yards.iter().find(|y| y.good == b.good) else { return ([0.0; 3], None) };
                let all = stands * yearly;
                // Nobody has counted a year's work yet.
                if all <= 0.0 { return ([if y.left > 0.0 { 1.0 } else { 0.0 }, 1.0, 1.0], y.costs); }
                ([y.left / all, (y.left + y.comes) / all, (y.left + y.comes + y.afar) / all], y.costs)
            };
            let best = |uses: &dyn Fn(IdeaId) -> bool| {
                let ways = asks.ways(job, uses, &beasts, &can);
                let line = with_all_he_asks(&ways, wage);
                let tool = asks.tool(job, &ways, &line);
                (tool, ways, line)
            };
            let new = best(&|i| self.part_with(look, i) > 0.0);
            let old = best(&|i| self.part_with(look, i) >= ALL_OF_THEM);
            let part = self.part_of_land(look, lay, &new.0, &old.0);
            chosen.push((new.0, old.0, part));
            if job == told { said = self.tells(&new.1, &new.2, wage, patience); }
            for (of_land, (_, ways, line)) in [(part as f64, &new), (1.0 - part as f64, &old)] {
                if of_land <= 0.0 { continue; }
                // What works today, before anything is bought.
                let now: Vec<f64> = ways.iter().map(|w| w.there * w.share()).collect();
                let today = line_up(ways, wage, &|n| now[n], None);
                for (n, w) in ways.iter().enumerate() {
                    let Some(b) = w.beast else { continue };
                    let (Some(y), Some(team)) = (yards.iter_mut().find(|y| y.good == b.good), teams.iter_mut().find(|t| t.good == b.good)) else { continue };
                    let each = yearly * of_land / w.does * b.each * b.years;
                    let ([has, buys, asks], works) = (line.parts[n].map(|part| part * each), today.parts[n][0] * each);
                    team.works += works as f32;
                    team.lacks += (buys + asks) as f32;
                    y.left = (y.left - has.max(works)).max(0.0);
                    y.comes = (y.comes - buys).max(0.0);
                    let worth = instead(ways, wage, line, &|o| o.drawn_by(b.good)).map_or(0.0, |other| beast_worth(w, b, other, patience) as f32);
                    team.worth = team.worth.max(worth);
                    if buys + asks > 0.0 { team.lacks_worth = team.lacks_worth.max(worth); }
                }
            }
        }
        for (t, y) in teams.iter_mut().zip(&yards) { t.others = y.comes > 0.0 && y.comes >= t.works as f64 * A_FEW; }
        (chosen, teams, said)
    }

    fn tells(&self, ways: &[Way], line: &Line, wage: f64, patience: f64) -> Vec<Told> {
        ways.iter().enumerate().map(|(n, w)| {
            let price = w.beast.map_or(f64::NAN, |b| (w.costs[1] - w.costs[0]) * w.does / a_beast(b, 1.0, patience));
            let saves = w.beast.and_then(|b| Some(beast_worth(w, b, instead(ways, wage, line, &|o| o.drawn_by(b.good))?, patience))).unwrap_or(0.0);
            let figures = [("does", w.does), ("an_hour", w.costs[0]), ("an_hour_all_bought", w.costs[1]), ("there", w.there), ("reach", w.reach), ("part", line.part(n)), ("beast_costs", price), ("beast_saves", saves)];
            Told { at: w.at, drawn_by: w.beast.map(|b| b.good), figures }
        }).collect()
    }

    /// The beasts that go before a team, each with how many they have and could have until they plough again, and what one costs: what one goes for, or where that is less a steer
    /// and the work of breaking him in.
    fn yards_of(&self, look: &Look, lay: &Lay, town: TownId) -> Vec<Yard> {
        let mut out: Vec<Yard> = Vec::new();
        for b in lay.helpers.iter().filter_map(|h| beast_of(look, h)) {
            if out.iter().any(|y| y.good == b.good) { continue; }
            let has = self.store.map_or(0.0, |s| look.books.has(s, b.good).to_f64());
            let bought = cost::to_have(look, town, b.good).filter(|p| p.is_finite());
            let months = look.given(&UNTIL_HE_PLOUGHS);
            let broken = lay.herds.iter().find(|h| h.broken != NONE && lay.goods[h.good as usize] == b.good);
            let steers = broken.map_or(0.0, |h| breed::steers(look, lay, self, h.broken) * months / 12.0 + self.yokes.iter().filter(|y| y.into == h.good).map(|y| y.learns as f64).sum::<f64>());
            let broken = broken.filter(|_| steers > 0.0).map(|h| breed::breaking(look, lay, town, self, h));
            let costs = bought.into_iter().chain(broken).reduce(f64::min);
            let [here, afar] = costs.map_or([0.0; 2], |p| cost::for_sale(look, town, b.good, months, p * DEARLY as f64, has));
            out.push(Yard { good: b.good, left: has, comes: here + steers, afar, costs });
        }
        out
    }

    /// How much of its part of a job a team or a machine could do in the season to come, from nought to one, its beasts left out: with the machines and the
    /// fuel that lie there, and all of it where what lacks is to be had. By the scarcest of them.
    ///
    /// A tractor once cost what it would cost if somebody made one. So farms that could buy neither tractors nor petrol went on meaning to plough with
    /// them, a fifth of it was done, and no ox was sent for.
    fn can(&self, look: &Look, lay: &Lay, town: TownId, job: usize, h: &HelperLay, does: f64) -> f64 {
        let (hours, Some(store)) = (self.yearly[job] as f64 * h.share as f64 / does.max(1e-6), self.store) else { return 1.0 };
        // Nobody has counted a year's work yet.
        if hours <= 0.0 { return 1.0; }
        let has = |g: GoodId| look.books.has(store, g).to_f64();
        let mut part = 1.0f64;
        let machines = self.fleet.get(h.good as usize).copied().unwrap_or(0.0) as f64;
        let wants = hours / season_hours(look, job);
        if machines < wants && !cost::is_to_be_had(look, town, look.facts.helpers[h.helper].good) { part = machines / wants; }
        for (g, n) in h.burns.iter().filter(|b| cost::works_years(look, b.0).is_none()) {
            if part <= 0.0 { break; }
            if look.facts.is_kit(*g) { continue; }
            // Oats, or whatever does in their place; and petrol.
            let feeds = feed(lay, *g);
            if feeds.iter().any(|f| cost::is_to_be_had(look, town, f.0)) { continue; }
            let there: f64 = feeds.iter().map(|(g, times)| has(*g) / *times as f64).sum();
            part = part.min(there / (hours * *n as f64).max(1e-9));
        }
        part
    }
}

/// From here on nobody asks any more how it was done before.
pub(crate) const ALL_OF_THEM: f32 = 0.98;

/// The part of the beasts still missing that is sent for each week.
pub(crate) const TEAMS_A_WEEK: f32 = 0.1;

/// So many times what a farmer expects to pay he gives for feed when beasts stand hungry, and for a team that he lacks.
pub(crate) const DEARLY: f32 = 1.6;
