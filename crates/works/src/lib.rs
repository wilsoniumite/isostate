//! Works, shops, mines and the firms that own them (design page 10).
//!
//! Knows: each works, its plant by parts and years, its recipes, stocks, order book and
//! its own way of reckoning; each firm and its owners.
//! Does not know: where its buyers live, or how a road is built.
//! Decides: how much to make and what to ask (often); what to found, where and how large,
//! to grow, renew, take on or drop a step, close (about once a year, each on a day of its
//! own, so that about one in 365 does so on any day).
//! Offers: goods. Wants: goods, hours, ground, loans.
//! Writes: `works`, `firms`, and its share of `uses` and `would_have`.
//!
//! # How it is divided
//!
//! * `memory`: what is remembered of a works and a firm.
//! * `sums`: what a run costs and brings, asked of `cost`. `demand`: who would buy, and what
//!   a price will be once everything that is rising stands. `prospect`: the founder's sum.
//! * `week`: what to make. `market_day`: selling, buying, hiring. `mend`: wear and scrap.
//!   `machine`: what takes work from hands. `taking`: when a works comes to a new way, and who in
//!   a town goes by what. `road`: from the gate to the town and back.
//!   `water`: mills that share a river.
//!   `trust`: goods let go and had before they are paid for.
//!   `month`: wages, debts, what goes up to the owners. `year`: the large decisions.
//!   `masters`: small shops, and those whose own they are. `premises`: the rooms that these hire.
//! * `doors`: how a works stands, and everything that can happen to it, one door for each: nobody else sets it.
//! * `found`: who looks about, and what they see. `begin`: from the sum to the builders.
//!   `ending`: closing, failing, changing hands. `refit`: old walls put to another use. `mine`: ore. `commons`: where villages dig.
//!   `firm`: owners and shares.
//!   `folly`: what others owe to somebody who was wrong. `ventures`: for whoever wants to know how it goes.
//! * `hear`: answers and calls. `open`: the first day, and `roofs`: which steps stand together
//!   on it, and `dug_of_old`: the ore that was gone by then. `page`, `card`, `edit`: for others.
//!
//! # What could make this part swing or seize up, and what prevents it
//!
//! * **A crowd of founders for one shortage.** Everybody counts what is already rising, and
//!   what the works there are able to make for as long as the price pays them a run
//!   (`demand`).
//! * **A trade held up by the dead.** A works that gets no yarn, or has no coin for its hands,
//!   is nobody's rival, whatever its size. After half a year without a sale it reckons with
//!   nothing, goes cold, and is offered to whoever has the coin (`sums`, `week`).
//! * **Works that multiply while people starve.** What a founder reckons with is what is
//!   bought, not how many people there are; a plant has a least size; and an old plant with
//!   its walls paid for undersells a new one until its runs no longer pay.
//! * **A wave of orders.** The usual week counts and not the last one, stocks are mended over
//!   more weeks than they last, and small things are bought seldom (`week`, `market_day`).
//! * **One gain bid twice.** What a run leaves over is shared among all that goes into it, so
//!   two short inputs are not both bought too dear (`market_day`).
//! * **A loom that waits for eleven kilograms of glue.** What will not last until the next market and is not to be had at
//!   home is sent for to the next town (`market_day::sends`), for as much as a run bears.
//! * **A chain that waits for its first link.** Whoever asks in vain is seen on the board;
//!   what nobody sells a founder makes too, down to the ore (`prospect::steps_beside`), and of what is sold he thinks of making the one or
//!   two things that cost him most (`prospect::otherwise`); some are wrong and begin with what ought not to pay; and
//!   every maker keeps a little in the window, or it would never hear of a buyer.
//! * **Everybody changing over at once.** That a town knows a thing makes nobody use it. Each works
//!   comes to it in a year of its own, by its gain and by what it sees at its neighbours'
//!   (`taking`); and since those who come first are few, they say how many would have a machine,
//!   or nobody would ever begin to make it (`demand`).
//! * **All closing in one bad year.** A plant goes cold only after many poor weeks, small ones
//!   give up a part at a time, and a cold one is lit again before a new one pays.

mod agree;
mod begin;
mod came;
mod card;
mod commons;
mod demand;
mod doors;
mod dug_of_old;
mod edit;
mod ending;
mod firm;
mod folly;
mod found;
mod rooms;
mod given;
mod hear;
mod long_gone;
mod machine;
mod market_day;
mod masters;
mod memory;
mod mend;
mod mine;
mod month;
mod names;
mod open;
mod overview;
mod page;
mod premises;
mod prospect;
mod refit;
mod road;
mod roofs;
mod stores;
mod study;
mod sums;
mod taking;
mod trust;
pub mod unmade;
mod ventures;
mod water;
mod week;
mod year;

pub use agree::Apart;
pub use given::GIVENS;
/// A founder's judgement, for whoever lives a country of his own with it (`iso-run together`).
pub use {demand::{Buyers, Outlet}, found::joins, given::{FIRST_STOCK, HORIZON, OTHERS_BEND, PROMISED, SEES_FAR, USE}};
pub use open::{Usual, among_the_houses, of_an_age};
pub use came::Promised;
pub use dug_of_old::{Bonanza, dug_of_old};
pub use memory::{Daring, Origin, Working};
pub use ventures::Venture;
pub use water::{Valley, valleys};

use base::keep::Unreadable;
use base::*;
use begin::Founding;
use board::{Call, Card, Done, EditWhat, Halt, Look, Opening, Part, ProjectState, ProjectWhat, Thing, Tray};
use memory::{Firm, Workplace};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};

/// What the plan of a first day (`first_day`) asks of works, since it has no rules of its own: how they reckon, where ore is found and how deep an
/// old pit is, what water turns, and how far a new way has got among those who could go it.
pub mod plan {
    pub use crate::given::{FIRST_BUDGET, FIRST_FULL, HARDLY, SHARPLY, WINDS};
    pub use crate::memory::{of, put, quick};
    pub use crate::mine::{Workings, after_years, tonnes};
    pub use crate::open::{Outcrop, ore_in_reach};
    pub use crate::prospect::ore_near;
    pub use crate::sums::{fires, good_line, known, plant_of};
    pub use crate::taking::{gone_over, ideas_of};
    pub use crate::water::{Fall, fall_for, is_dam};
}

/// What an answer is an answer to: a kind, and which line, mending or plan is meant.
pub(crate) mod tag {
    pub const RUN: u32 = 1;
    pub const RIPE: u32 = 2;
    pub const DIG: u32 = 3;
    pub const MEND: u32 = 4;
    pub const DRAW: u32 = 5;
    pub const OPEN: u32 = 6;
    pub const FIT: u32 = 7;
    pub const GROUND: u32 = 8;
    /// The pits of a village, which nobody owns.
    pub const COMMON: u32 = 9;
    /// The largest number that can stand beside a kind.
    pub const MOST: u32 = (1 << 24) - 1;
    pub fn of(kind: u32, n: usize) -> u32 { (kind << 24) | (n as u32 & MOST) }
    pub fn split(tag: u32) -> (u32, usize) { (tag >> 24, (tag & MOST) as usize) }
}

/// How many works are looked after by one thread at a time.
const BATCH: usize = 256;

/// A plant that somebody builds who is no works of ours: what it will make, as much of its size as will come in a
/// year, and the day on which it was begun, for elsewhere they hear of it later.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub(crate) struct Rising { pub town: TownId, pub recipe: RecipeId, pub size: f64, pub since: Day }

/// All that this part remembers. Its insides are its own.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Works {
    pub(crate) works: Table<WorksId, Workplace>,
    pub(crate) firms: Table<FirmId, Firm>,
    /// Plans between the sum and the builders.
    pub(crate) begun: Vec<Founding>,
    /// A country has just been laid out, and nobody is named yet whose the small shops are ([`masters`]).
    pub(crate) laid_out: bool,
    /// Goods that some works has made before.
    pub(crate) made: Table<GoodId, bool>,
    /// Works that are no more, and the day their last things are passed on.
    pub(crate) leaving: Vec<WorksId>,
    /// Who had flats begun in walls that somebody else had bought on the same day, until his builders are called off.
    pub(crate) too_late: Vec<Party>,
    /// Whoever took a firm over from owners who failed, until the shares are written.
    pub(crate) owned_by: Vec<(FirmId, Party)>,
    /// Firms that failed and look for whoever would go on with them.
    pub(crate) adrift: Vec<ending::Adrift>,
    /// How far the list of projects has been read, plants on it that are not ours and still
    /// rising, and the same by town and recipe.
    pub(crate) read_to: u32,
    pub(crate) others_open: Vec<ProjectId>,
    pub(crate) others_rising: Vec<Rising>,
    /// Pits where the villages of a town dig for themselves.
    pub(crate) commons: Vec<commons::Common>,
    /// Streams of the villages of each town that has small mills. Looked for once a week.
    pub(crate) streams: std::collections::BTreeMap<TownId, Vec<ReachId>>,
    /// Who goes by what in each town, looked at once a month, and the day of that.
    pub(crate) uses: Table<TownId, (Day, Vec<board::UseLine>)>,
    /// What works ended of, by year, the small ones and the others: how many works, and how many shops in them.
    pub(crate) ends: std::collections::BTreeMap<(i32, bool, Word), [u32; 2]>,
    /// Works by town, and what was ever dug where. Made again whenever everybody acts, and the second also for whoever puts up a mine by hand before that.
    #[serde(skip)]
    pub(crate) by_town: Vec<Vec<WorksId>>,
    #[serde(skip)]
    pub(crate) dug: mine::Workings,
    /// What all ask who look about today, while they do; and what of it is as true tomorrow.
    #[serde(skip)]
    pub(crate) overview: Option<std::sync::Arc<overview::Overview>>,
    #[serde(skip)]
    pub(crate) outcrops: overview::Outcrops,
    /// Plants that were pulled down today, by their places in the list this morning, until the evening ([`Works::stands_now`]).
    #[serde(skip)]
    pub(crate) pulled_down: Vec<(WorksId, usize)>,
    /// Stretches of river with a mill on them, and how much of their power is taken.
    #[serde(skip)]
    pub(crate) mills: Vec<(ReachId, board::MillLine)>,
}

/// Could a works ever do this, if everything in it were known and to be had? For whoever counts
/// by whom each way of making can be run (`iso-run matter --who`). It is the rule that founders
/// go by, and not a second one beside it.
pub fn could_run(facts: &facts::Catalogue, recipe: RecipeId) -> bool { sums::plant_in(facts, recipe).is_some() }

impl Works {
    /// As it stands when the old country is laid out. Purses, stores and sites are asked
    /// for on the tray like everything else.
    pub fn open(look: &Look, opening: &Opening, tray: &mut Tray) -> Self { open::open(look, opening, tray) }

    /// Those that make a good in a town or are about to, and at an hour at which nobody looks about simply all that stand there: whoever asks looks at what each makes.
    pub(crate) fn makers_in(&self, town: TownId, good: GoodId) -> &[WorksId] { self.overview.as_ref().map_or_else(|| self.works_in(town), |o| o.makers(town, good)) }
    pub(crate) fn works_in(&self, town: TownId) -> &[WorksId] { self.by_town.get(town.index()).map_or(&[], |v| v.as_slice()) }

    /// What would pay in a town if it were made in earnest and does not at the prices of today, those with most coin in them first, in plain
    /// lines: for `iso-run ventures --gaps`.
    pub fn gaps(&self, look: &Look, town: TownId) -> Vec<String> {
        let name = |g: GoodId| look.facts.goods[g].name.as_str();
        let mut all = found::gaps(look, town);
        all.sort_by(|a, b| ((b.price - b.earnest) * b.month).total_cmp(&((a.price - a.earnest) * a.month)).then(a.makes.cmp(&b.makes)));
        all.iter().map(|g| format!("{:<22} fetches {:>9.3}, costs {:>9.3} today and {:>9.3} in earnest, {:>9.1} a month; wants {} ({:.2} of it, at {:.3} and {:.3} in earnest), {}", name(g.makes), g.price, g.today, g.earnest, g.month, name(g.wants), g.each, cost::to_have(look, town, g.wants).unwrap_or(f64::NAN), look.board.costs[(town, g.wants)].earnest.map_or(f64::NAN, Price::to_f64), look.facts.recipes[g.recipe].name)).collect()
    }

    /// What somebody in a town would come to who thought of being the first to make a good there, in
    /// plain lines: for `iso-run run --first`.
    pub fn first(&self, look: &Look, town: TownId, good: GoodId) -> Vec<String> {
        let name = |g: GoodId| look.facts.goods[g].name.as_str();
        let mut out = Vec::new();
        let all = found::first(self, look, town, good);
        if all.is_empty() {
            // Nobody would have it as things are. What it would cost is worth knowing all the same.
            for recipe in &look.facts.find.made_by[good] {
                let r = &look.facts.recipes[*recipe];
                let Some(build) = sums::plant_for(look, town, *recipe).filter(|_| r.digs.is_none() && r.main() == good) else { continue };
                let each = sums::run_of(look, town, *recipe, 1.0, r.runs_a_year, None, None, look.given(&given::WAITING), 0.0, false).map(|x| x.each);
                let say = each.map_or_else(|| found::lacks(look, town, *recipe, build), |x| format!("would cost {x:.4}, and nobody would give anything for it"));
                out.push(format!("{:<34} {say}", r.name));
            }
        }
        for t in all {
            let b = &t.buyers;
            let sake = b.for_the_sake.map_or(String::new(), |(g, homes)| format!(", for the sake of {} in {homes:.0} homes", name(g)));
            let with = b.with.map_or(String::new(), |(g, n)| format!(", with {n:.3} of {} made along", name(g)));
            let least = t.each.iter().flatten().fold(f64::INFINITY, |a, x| a.min(*x));
            let build = look.facts.recipes[t.recipe].plant;
            let plan = t.plan.map_or_else(|why| match build { Some(b) if why == prospect::Not::Lacks => found::lacks(look, town, t.recipe, b), _ => format!("{why:?}") }, |p| {
                let steps: Vec<String> = p.before.iter().map(|s| format!("{} of size {:.3}{}", look.facts.builds[s.build].name, s.size, if s.town == town { String::new() } else { format!(" for {} in {}", name(s.good), look.board.towns[s.town].name) })).collect();
                format!("PAYS: {} of size {:.3}, {:.1} a year at {:.3} for {:.3}, bill {:.0}, back {:.3}, after {:.0} months, {:.0} hands{}", look.facts.builds[p.build].name, p.size, p.makes, p.price_left, p.each, p.outlay(), p.back, p.months, p.hands, if steps.is_empty() { String::new() } else { format!(", and {}", steps.join(", ")) })
            });
            let dear = found::dearest(look, town, t.recipe);
            out.push(format!("{:<34} costs {:.4} small, {:.4} ordinary, of that {dear}; at most {:.4}, {:.2} a month at the least cost{sake}{with}. {plan}", look.facts.recipes[t.recipe].name, t.each[0].unwrap_or(f64::NAN), t.each[1].unwrap_or(f64::NAN), b.best(), b.room(least)));
        }
        out
    }

    /// How works stand today and what ended them until now, in plain lines: for `iso-run run --works`. Those are idle that did
    /// less than a tenth of what they could.
    /// What has gone into vats, pits and kilns and is not ready yet, by the good.
    pub fn in_hand(&self) -> Vec<(GoodId, f64)> {
        self.works.rows().iter().flat_map(|w| &w.lines).flat_map(|l| {
            let runs: f64 = l.ripening.iter().map(|r| r.1).sum();
            l.sum.takes.iter().map(move |(g, a)| (*g, a * runs))
        }).filter(|x| x.1 > 0.0).collect()
    }
    /// What all works that stand are built of, with the machines in them.
    pub fn stands(&self, look: &Look) -> Vec<(GoodId, f64)> {
        self.works.rows().iter().filter(|w| !w.is_gone()).flat_map(|w| w.lines.iter().flat_map(|l| mend::all_of(look, w.town, l, w.mind.patience))).collect()
    }
    pub fn how_they_stand(&self, look: &Look) -> Vec<String> {
        let mut out = Vec::new();
        for small in [true, false] {
            let there: Vec<&Workplace> = self.works.rows().iter().filter(|w| w.small == small && w.stands() && !w.is_cold() && w.lines.iter().any(|l| l.count > 0)).collect();
            let idle: Vec<&&Workplace> = there.iter().filter(|w| w.busy(look.facts) < 0.1).collect();
            let of = |f: &dyn Fn(&Workplace) -> bool| idle.iter().filter(|w| f(w)).count();
            let no_goods = |w: &Workplace| w.lines.iter().any(|l| l.is_lit() && l.fed < 0.1);
            let no_coin = |w: &Workplace| w.free(look) < w.keeps() * 0.25;
            let no_pay = |w: &Workplace| w.lines.iter().filter(|l| l.is_lit()).all(|l| l.poor > 8);
            let no_buyers = |w: &Workplace| w.lines.iter().filter(|l| l.is_lit()).all(|l| l.wished < 0.1 * l.most(look.facts));
            out.push(format!(
                "{}: {} works with {} shops at work, {} of them idle; of those {} without goods to work up, {} with less than a quarter of their coin ({} with neither), {} that a run has not paid, {} that hardly want to make any",
                if small { "Small" } else { "With ground of their own" }, there.len(), there.iter().map(|w| w.lines.iter().filter(|l| l.is_lit()).map(|l| l.count).sum::<u32>()).sum::<u32>(),
                idle.len(), of(&no_goods), of(&no_coin), of(&|w| no_goods(w) && no_coin(w)), of(&no_pay), of(&no_buyers)
            ));
            let sum = |f: &dyn Fn(&Workplace) -> f64| there.iter().map(|w| f(w)).sum::<f64>();
            out.push(format!(
                "   they have {:.0} in coin and {:.0} in stock, owe {:.0} for goods and are owed {:.0}, borrowed {:.0}; sold for {:.0} in the last year",
                sum(&|w| w.free(look)), sum(&|w| w.tab.stock), sum(&|w| w.tab.owes), sum(&|w| w.tab.owed), sum(&|w| w.loans.iter().map(|d| market_day::owed(look, *d)).sum()), sum(&|w| w.accounts.year.sales)
            ));
            if small { out.extend(masters::how_they_live(&there, look)); }
            let mut lack: Vec<(usize, &str)> = Vec::new();
            for g in idle.iter().filter_map(|w| w.lacks) {
                let name = look.facts.goods[g].name.as_str();
                match lack.iter_mut().find(|l| l.1 == name) { Some(l) => l.0 += 1, None => lack.push((1, name)) }
            }
            lack.sort_by(|a, b| b.cmp(a));
            for w in &idle {
                let l = w.lines.iter().filter(|l| l.is_lit()).max_by(|a, b| a.paid.total_cmp(&b.paid));
                let Some(l) = l else { continue };
                let good = l.main(look.facts);
                let line = &look.board.wares[(w.town, look.facts.find.good_ware[good])];
                let s = w.shelf(good).map(|s| &w.shelves[s]);
                let p = |x: Option<Price>| x.map_or(0.0, Price::to_f64);
                let lies = w.store.map_or(0.0, |st| look.books.has(st, good).to_f64());
                out.push(format!(
                    "   {:<18} {:>2} x{:<3} wishes {:.3} of {:.3}, fed {:.2} able {:.2} poor {:>2}; brings {:.3} of {:.3}, coin {:.1} of {:.1}, bound {:.1}; price {:.4} seen {:.4} his {:.4} each {:.4} full {:.4}; town sells {:.3} and lacks {:.3}, his flow {:.3}, has {:.3}, lacks {}; a month {:.2} worth {:.1} lets {:.1}",
                    look.facts.goods[good].name, w.town.0, l.count, l.wished, l.most(look.facts), l.fed, l.able, l.poor, sums::brings_now(l, w, look), l.sum.gross, w.free(look), w.keeps(), w.tab.bound(),
                    p(line.price), p(line.seen().slow), s.map_or(0.0, |s| s.tag.to_f64()), l.sum.each, l.sum.full, line.sold.to_f64(), line.lacking().to_f64(), s.map_or(0.0, |s| s.flow), lies,
                    w.lacks.map_or("-", |g| look.facts.goods[g].name.as_str()), w.tab.line.a_month.to_f64(), w.tab.line.worth.to_f64(), w.tab.line.lets.to_f64()
                ));
            }
            if !lack.is_empty() { out.push(format!("   the idle lack: {}", lack.iter().take(14).map(|(n, g)| format!("{g} {n}")).collect::<Vec<_>>().join(", "))); }
        }
        let mut year = None;
        for ((y, small, why), [works, shops]) in &self.ends {
            if year != Some(*y) { out.push(format!("Ended in {y}")); }
            year = Some(*y);
            out.push(format!("   {:<34} {:<6} {works:>4} works, {shops:>5} shops", why.0, if *small { "small" } else { "large" }));
        }
        out
    }

    fn sort_by_town(&mut self, towns: usize) {
        for list in &mut self.by_town { list.clear(); }
        let most = self.works.rows().iter().map(|w| w.town.index() + 1).max().unwrap_or(0).max(towns);
        if self.by_town.len() < most { self.by_town.resize(most, Vec::new()); }
        for (id, w) in self.works.iter() {
            if !w.is_gone() { self.by_town[w.town.index()].push(id); }
        }
    }

    /// Reads what the builders have posted since yesterday: which project is whose, whose
    /// ground is staked, and what others are building that will sell in the same markets.
    fn read_projects(&mut self, look: &Look, tray: &mut Tray) {
        let lines = &look.board.projects;
        for n in self.read_to as usize..lines.len() {
            let id = ProjectId(n as u32);
            let line = &lines[id];
            if let ProjectWhat::Homes { build, .. } = &line.what
                && look.facts.builds[*build].within
                && let Some(at) = self.too_late.iter().position(|by| *by == line.for_whom)
            {
                self.too_late.remove(at);
                tray.call(Call::Halt { project: id, how: Halt::GiveUp, why: Said::new("works.why.walls_are_sold") });
            }
            let ProjectWhat::Plant { recipes, .. } = &line.what else { continue };
            match line.for_whom {
                Party::Works(w) if self.works.get(w).is_some() => {
                    let w = &mut self.works[w];
                    if let Some(c) = w.coming.iter_mut().find(|c| c.project.is_none() && recipes.contains(&c.recipe)) {
                        c.project = Some(id);
                    } else if w.is_shut() || w.is_gone() {
                        // It was closed while the plan was on its way to the builders.
                        let why = if w.is_shut() { "works.closed.by_hand" } else { "works.why.gone" };
                        tray.call(Call::Halt { project: id, how: Halt::GiveUp, why: Said::new(why) });
                    }
                }
                _ => self.others_open.push(id),
            }
        }
        self.read_to = lines.len() as u32;
        // Whoever has no builders by now never called any.
        self.too_late.clear();
        let rising = |id: &ProjectId| matches!(lines[*id].state, ProjectState::Waiting | ProjectState::Rising);
        self.others_open.retain(rising);
        self.others_rising.clear();
        for id in &self.others_open {
            if let ProjectWhat::Plant { size, recipes, .. } = &lines[*id].what {
                let comes = *size as f64 * demand::within_a_year(look, *id);
                for r in recipes { self.others_rising.push(Rising { town: lines[*id].town, recipe: *r, size: comes, since: lines[*id].since }); }
            }
        }
        // Steps that wait for the ground they will share.
        let waiting: Vec<WorksId> = self.works.iter().filter(|(_, w)| !w.later.is_empty()).map(|(id, _)| id).collect();
        for id in waiting {
            let w = &mut self.works[id];
            if w.site.is_none() && let Some(site) = w.coming.iter().filter_map(|c| c.project).filter_map(|p| lines.get(p)).find_map(|l| l.site) { (w.site, w.touched) = (Some(site), look.day); }
            self.begin_later(id, look, tray);
        }
    }

    /// Is anything of what is coming to a works still on its way: a list that lies open for it, builders who have been called, or some who have only just been thought of?
    pub(crate) fn still_comes(&self, id: WorksId, look: &Look) -> bool {
        /// Days in which whoever was called for has staked out the ground, or never will.
        const CALLED: i32 = 60;
        let w = &self.works[id];
        let goes_on = |p: ProjectId| look.board.projects.get(p).is_none_or(|l| !l.is_over());
        !w.later.is_empty() || self.begun.iter().any(|b| b.works == id) || w.coming.iter().any(|c| c.project.map_or(look.day - c.since < CALLED, goes_on))
    }

    /// Once a year whoever has a plant rising reads the plan again: is what is still to be
    /// paid worth paying, now that others have built? If not the work stops, and it goes on
    /// when it is again.
    fn read_again(&mut self, look: &Look, tray: &mut Tray) {
        let mut said: Vec<(WorksId, usize, bool)> = Vec::new();
        for (id, w) in self.works.iter() {
            if w.coming.is_empty() || !look.turn(w.key, 365, "reads the plan again") { continue; }
            // What it makes for itself, under this roof or in a pit that was begun with it, stands and falls with the rest: such a
            // step is not read by itself, and what it gives costs what it takes to make it and not what others ask.
            let ways = || w.coming.iter().map(|c| c.recipe).chain(w.lines.iter().map(|l| l.recipe)).chain(w.later.iter().map(|l| l.step.recipe));
            let pits = |g: GoodId| self.firms[w.firm].works.iter().any(|o| *o != id && self.works[*o].good == g && self.works[*o].founded == w.founded);
            let its_own = |g: GoodId| ways().any(|r| look.facts.recipes[r].main() == g) || pits(g);
            let takes = |r: RecipeId, g: GoodId| { let r = &look.facts.recipes[r]; r.main() != g && (r.takes.iter().any(|t| t.0 == g) || r.fuels.contains(&g)) };
            let goes_into = |g: GoodId| ways().any(|r| takes(r, g));
            // And so is a pit that was begun for the furnace of the same day.
            let dug_for = w.lode.is_some() && self.firms[w.firm].works.iter().filter(|o| **o != id).map(|o| &self.works[*o]).any(|o| o.founded == w.founded && o.stands_or_rises() && o.coming.iter().map(|c| c.recipe).chain(o.lines.iter().map(|l| l.recipe)).any(|r| takes(r, w.good)));
            if dug_for { continue; }
            for (n, c) in w.coming.iter().enumerate() {
                let Some(project) = c.project else { continue };
                let Some(line) = look.board.projects.get(project) else { continue };
                let stands = line.state == ProjectState::Stopped && c.halted;
                // Or it stands still because there is no coin to go on with, and nobody has come with any.
                if line.state == ProjectState::Stopped && !c.halted && look.day.years_since(c.since) > look.given(&given::HALF_BUILT) {
                    tray.call(Call::Halt { project, how: Halt::GiveUp, why: Said::new("works.closed.no_coin") });
                    continue;
                }
                if !(stands || line.state == ProjectState::Rising) || look.day - c.since < 180 { continue; }
                let r = &look.facts.recipes[c.recipe];
                if r.main() != w.good && goes_into(r.main()) { continue; }
                let kw = w.river.map_or(0.0, |x| x.1 as f64);
                let a_year = r.runs_a_year * c.size * look.given(&given::USE);
                let Some(run) = sums::run_of(look, w.town, c.recipe, c.size, a_year, None, None, w.mind.patience, kw, true) else { continue };
                let towns = demand::reach(look, w.town);
                let buyers = demand::buyers(self, look, &w.mind, &towns, r.main(), None);
                // Its own plant is counted among those that rise, so the price is the one
                // that will be left with it. One that stands still is counted by nobody, and
                // has to be added.
                // Whoever began it because he hopes more of such things than others goes on hoping.
                let f = &self.firms[w.firm];
                let hopes = self.hopes_of(look, &f.temper, f.home, board::LivesOn::Business, Some(w.firm), key_of(&look.facts.goods[r.main()].family));
                let price = buyers.left(if stands { ByYear::of(a_year * r.makes[0].1).a_month() } else { ByMonth::NONE }) * hopes;
                // What has stood half built for years, and is still not worth going on with, is given up: the stones are sold, and what coin is left goes home.
                let mut gives_up = || if stands && look.day.years_since(c.since) > look.given(&given::HALF_BUILT) {
                    let why = Said::new("works.why.no_longer_pays").with(Arg::Good(r.main())).with(Arg::Price(Price::from_f64(price))).with(Arg::Price(Price::from_f64(run.each)));
                    tray.call(Call::Halt { project, how: Halt::GiveUp, why });
                };
                if price <= 0.0 { gives_up(); continue; }
                let cart = w.road.tonne * sums::load_by_town(look, w.town, w.at, &r.makes, &run.takes) / r.makes[0].1;
                // And whoever counts on others to dig counts on them until it stands.
                let counts_on = w.origin.is_some_and(|o| o.daring.counts_on.is_some_and(|g| run.takes.iter().any(|t| t.0 == g)));
                let saves = |(g, much): &(GoodId, f64)| Some((cost::to_have(look, w.town, *g)? - look.board.costs[(w.town, *g)].earnest?.to_f64()).max(0.0) * much);
                let cheaper: f64 = run.takes.iter().filter(|t| counts_on || its_own(t.0)).filter_map(saves).sum::<f64>() / r.makes[0].1;
                let earns = (price * sums::keeps_of_a_pound(look, w.lode.as_ref(), w.at) - run.each + cheaper - cart) * a_year * r.makes[0].1;
                let still = line.bill.to_f64() * (1.0 - line.share_done as f64).max(0.0);
                let worth = earns * maths::annuity(w.mind.patience.max(0.01), look.given(&given::HORIZON));
                let (word, how) = if worth < still && !stands {
                    ("works.why.no_longer_pays", Halt::Stop)
                } else if worth > still * 1.1 && stands {
                    ("works.why.go_on", Halt::GoOn)
                } else {
                    gives_up();
                    continue;
                };
                let why = Said::new(word).with(Arg::Good(r.main())).with(Arg::Price(Price::from_f64(price))).with(Arg::Price(Price::from_f64(run.each)));
                tray.call(Call::Halt { project, how, why });
                said.push((id, n, how == Halt::Stop));
            }
        }
        for (id, n, halted) in said { self.works[id].coming[n].halted = halted; }
    }

    /// A day in the life of one works. Tells whether it sits down with its books today, and
    /// whether it makes its large decisions.
    fn pass(id: WorksId, w: &mut Workplace, dug: &mine::Workings, look: &Look, tray: &mut Tray) -> (bool, bool) {
        if w.is_gone() { return (false, false); }
        // Whoever has bought the ground from under it does not wait for its day with the books ([`Works::loses_ground`]).
        if month::ground_is_gone(w, look) { return (true, false); }
        // Old walls in which people live are nobody's day's work.
        if w.has_homes() && !look.turn(w.key, 30, "sits down with the books") { return (false, false); }
        let today = look.day.of_week() as u8;
        if w.purse.is_some() && w.store.is_some() {
            if look.day == w.founded + 1 {
                // On the day the old country was laid out there was no board yet that said on
                // which weekday what is sold, or what a carter asks. Today there is.
                road::see_to(w, look);
                week::other_days(w, look);
            }
            if (w.key.0 % 7) as u8 == today || w.tab.line.days == 0 { base::timed!("act/works/each by itself/trust", trust::week(id, w, look, tray)); }
            if w.lines.iter().any(|l| l.day == today) { base::timed!("act/works/each by itself/still here", month::still_here(id, w, look)); }
            let mut fresh: Vec<(GoodId, f64)> = Vec::new();
            for n in 0..w.lines.len() {
                if w.lines[n].day == today { base::timed!("act/works/each by itself/runs a line", fresh.extend(week::run_line(id, w, n, look, tray))); }
            }
            for s in 0..w.shelves.len() {
                if w.shelves[s].weekday != today { continue; }
                let _step = base::watch!("act/works/each by itself/goods to market");
                let new = memory::of(&fresh, w.shelves[s].good);
                market_day::goods(id, w, s, new, look, tray);
            }
            for p in 0..w.posts.len() {
                if w.posts[p].weekday == today { base::timed!("act/works/each by itself/hands", market_day::hands(id, w, p, look, tray)); }
            }
            if w.small { premises::rents(id, w, look, tray); }
            // Loans are asked for on the day they are lent, mending is looked at once a week.
            base::timed!("act/works/each by itself/coin", market_day::coin(id, w, look, tray));
            if (w.key.0 % 7) as u8 == today {
                let _step = base::watch!("act/works/each by itself/mending and roads");
                mend::week(id, w, look, tray);
                machine::put_up(id, w, look, tray);
                market_day::sends(id, w, look, tray);
                road::tell(id, w, look, tray);
                for act in w.purse.into_iter().flat_map(|p| cost::wants_coin(look, w.key, p)) { tray.book(Party::Works(id), 0, act); }
            }
        }
        // A plant whose run has never been reckoned, as on the first day, does it at once.
        let new = look.day - w.founded < 60 && w.lines.iter().any(|l| l.sum.gross <= 0.0);
        let month = new || look.turn(w.key, 30, "sits down with the books");
        if month { base::timed!("act/works/each by itself/the month", month::look_again(id, w, dug, look, tray)); }
        (month, look.turn(w.key, 365, "large decisions"))
    }
}

impl Part for Works {
    fn name(&self) -> &'static str { "works" }
    fn givens(&self) -> &'static [&'static Given] { GIVENS }

    fn engage(&mut self, look: &Look, _opening: &board::Opening, tray: &mut Tray) {
        for (id, w) in self.works.iter() { market_day::keeps(id, w, look, tray); }
        for (id, w) in self.works.iter() { market_day::trades(id, w, look, tray); }
        // In an old country nobody remembers when most shops began.
        for w in self.works.rows_mut() { w.tab.line.since = cost::stood_since(look, w.key); }
    }

    fn act(&mut self, look: &Look, tray: &mut Tray) {
        // From the first morning on nobody is given a shop for nothing.
        self.laid_out = false;
        self.forget_the_long_gone(look);
        base::timed!("act/works/sorted by town", self.sort_by_town(look.board.towns.len()));
        base::timed!("act/works/projects read", self.read_projects(look, tray));
        {
            let _step = base::watch!("act/works/rivers");
            self.share_rivers(look);
        }
        base::timed!("act/works/workings", self.dug = mine::Workings::of(self, look.land));
        let dug = std::mem::take(&mut self.dug);

        // Every works by itself: all at once, since none looks at another.
        let stage = base::watch!("act/works/1 all by themselves");
        let batches: Vec<(Tray, Vec<WorksId>, Vec<WorksId>)> = self
            .works
            .rows_mut()
            .par_chunks_mut(BATCH)
            .enumerate()
            .map(|(k, batch)| {
                let _step = base::watch!("act/works/each by itself");
                let (mut tray, mut months, mut years) = (Tray::new(), Vec::new(), Vec::new());
                for (n, w) in batch.iter_mut().enumerate() {
                    let id = WorksId((k * BATCH + n) as u32);
                    let (month, year) = Works::pass(id, w, &dug, look, &mut tray);
                    if month { months.push(id); }
                    if year { years.push(id); }
                }
                (tray, months, years)
            })
            .collect();
        drop(stage);
        let (mut months, mut years) = (Vec::new(), Vec::new());
        for (t, m, y) in batches {
            tray.join(t);
            months.extend(m);
            years.extend(y);
        }
        self.dug = dug;
        base::timed!("act/works/handed up", for id in months {
            if month::ground_is_gone(&self.works[id], look) { self.loses_ground(id, look, tray); }
            self.closes_with_its_last_fire(id, None, look, tray);
            self.hand_up(id, look, tray);
        });
        let today = look.day.of_week() as u64;
        let shops: Vec<WorksId> = self.works.iter().filter(|(_, w)| w.has_masters() && w.key.0 % 7 == today).map(|(id, _)| id).collect();
        base::timed!("act/works/masters take home", for id in shops { self.takes_home(id, look, tray); });

        // The few whose day it is look at everybody else, and only then does any of them do
        // anything.
        let known = std::mem::take(&mut self.outcrops);
        self.overview = Some(base::timed!("act/works/overview", std::sync::Arc::new(overview::Overview::of(self, look, known))));
        let all: &Works = self;
        let stage = base::watch!("act/works/2 decisions and founders");
        let steps: Vec<(WorksId, Vec<year::Step>)> = years.par_iter().map(|id| { let _step = base::watch!("act/works/large decisions"); (*id, year::look(all, look, *id)) }).collect();
        let founders = { let _step = base::watch!("act/works/who looks about"); found::who_looks(all, look) };
        let found: Vec<found::Found> = founders.par_iter().map(|f| { let _step = base::watch!("act/works/a founder looks about"); found::look_about(all, look, *f) }).collect::<Vec<_>>().into_iter().flatten().collect();
        drop(stage);
        self.outcrops = self.overview.take().and_then(std::sync::Arc::into_inner).map(overview::Overview::outcrops).unwrap_or_default();
        base::timed!("act/works/plans read again", self.read_again(look, tray));
        for (id, steps) in steps {
            let _step = base::watch!("act/works/large decisions carried out");
            self.carry_out(id, steps, look, tray);
            self.lives_on_a_folly(id, look, tray);
        }
        for f in found { base::timed!("act/works/begun", self.begin(f, look, tray)); }

        let due: Vec<TownId> = look.board.towns_alive().filter(|(_, t)| look.turn(t.key, 30, "who goes by what")).map(|(id, _)| id).collect();
        let lines: Vec<(TownId, Vec<board::UseLine>)> = due.par_iter().map(|t| { let _step = base::watch!("act/works/who uses what"); (*t, self.who_uses(look, *t)) }).collect();
        for (town, lines) in lines {
            self.uses.grow_to(town.index() + 1, (look.day, Vec::new()));
            self.uses[town] = (look.day, lines);
        }

        // Before any list closes: what is put by for a plan is not the owners' on the day on which it is paid out or goes back.
        let due: Vec<FirmId> = self.firms.rows().par_iter().enumerate().filter(|(_, f)| f.gone.is_none() && look.turn(f.key, 91, "shares out")).map(|(n, _)| FirmId(n as u32)).collect();
        base::timed!("act/works/shares out", for id in due { self.share_out(id, look, tray); });
        base::timed!("act/works/go on", self.go_on(look, tray));
        base::timed!("act/works/adrift", self.settle_adrift(look, tray));
        base::timed!("act/works/asks for more", self.ask_for_more(look, tray));
        base::timed!("act/works/owners", self.settle_owners(look, tray));
        base::timed!("act/works/papers", self.have_papers_written(look, tray));
        self.owners_follow(look);
        base::timed!("act/works/commons", self.fence_commons(look, tray));
        base::timed!("act/works/seen off", self.see_off(look, tray));
        base::timed!("act/works/handed on", self.hand_on(look, tray));
        base::timed!("act/works/sold out of it", self.sold_out_of_it(look, tray));
    }

    fn hear(&mut self, look: &Look, done: &Done, tray: &mut Tray) { hear::hear(self, look, done, tray) }

    fn edit(&mut self, look: &Look, edit: &EditWhat, tray: &mut Tray) -> bool { edit::edit(self, look, edit, tray) }
    fn card(&self, look: &Look, thing: Thing) -> Option<Card> { card::card(self, look, thing) }
    fn thinks(&self, look: &Look, who: Party) -> Vec<(String, f64)> { card::thinks(self, look, who) }

    fn check(&self, look: &Look) -> Vec<String> {
        let mut wrong = doors::refused();
        wrong.extend(self.apart(look).into_iter().map(|a| format!("works {}: {}: {}", a.works.0, a.what, a.more)));
        for (id, w) in self.works.iter() {
            if w.is_gone() { continue; }
            for l in &w.lines {
                let sound = [l.size, l.wished, l.runs, l.able, l.fed].iter().all(|x| x.is_finite() && *x >= 0.0);
                if !sound { wrong.push(format!("works {} has a plant of size {} that wants {} runs a week and does {}, able to {:e} and fed for {:e} of them", id.0, l.size, l.wished, l.runs, l.able, l.fed)); }
                if look.facts.recipes.get(l.recipe).is_none_or(|r| r.plant != Some(l.build)) { wrong.push(format!("works {} has a plant that was not built for what it does", id.0)); }
            }
            if w.shelves.iter().any(|s| !s.flow.is_finite() || !s.drawn.is_finite()) { wrong.push(format!("works {} has lost count of its sales", id.0)); }
            if w.pledged.0 < 0 { wrong.push(format!("works {} has promised less than nothing", id.0)); }
        }
        for (reach, m) in &self.mills {
            if m.taken_kw > m.kw * 1.001 + 0.01 { wrong.push(format!("mills on reach {} turn with {} kW of {}", reach.0, m.taken_kw, m.kw)); }
        }
        for c in &self.commons {
            if !c.lode.hole_m3.is_finite() || c.lode.hole_m3 < 0.0 { wrong.push(format!("a pit of town {} has a hole of {} cubic metres", c.town.0, c.lode.hole_m3)); }
        }
        for (id, f) in self.firms.iter() {
            if f.pledged.0 < 0 { wrong.push(format!("firm {} has promised less than nothing", id.0)); }
        }
        wrong
    }
    fn names(&self, each: &mut dyn FnMut(&base::leaves::Place, Name)) { base::leaves::names(self, each) }
    fn remembers(&self) -> &'static [(&'static str, &'static str)] {
        &[
            ("works.rows.origin", "who founded it"),
            ("works.rows.told", "the sum of its founder, as he reckoned it"),
            ("begun.prospect.plot", "the plot as it was walked over: whose it is now is asked when it is paid for"),
            ("begun.next.plot", "the same"),
            ("works.rows.joined", "who opened the last shops of the row"),
            ("works.rows.road.links", "the way that its carts went last: it is looked up again before one goes out"),
            ("works.rows.promised.with", "the furnace for which a pit was sunk: without it the pit goes on by itself"),
        ]
    }
    fn keep(&self) -> Vec<u8> { base::keep::to_bytes(self) }
    fn fetch(&mut self, bytes: &[u8]) -> Result<(), Unreadable> {
        *self = base::keep::from_bytes(bytes)?;
        self.sort_by_town(0);
        Ok(())
    }
}
