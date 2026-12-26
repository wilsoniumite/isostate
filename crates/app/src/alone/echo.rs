//! Which goods go round among merchants: how much of each they had from one another, at what price, beside what those bought who use it, year by year;
//! and the alarm of `iso-run check`.
//!
//! In a country of December 2026 rye went from four pounds a tonne to eight hundred within half a year. Every buyer was a merchant who carried it to
//! the next town, where every buyer was a merchant again, and hardly anybody ate any. No page and no check had said a word of it.

use super::Command;
use super::figures::short;
use super::names::written;
use super::run::{begin, why_stopped};
use super::setup::{Setup, setup_help};
use base::*;
use facts::{Catalogue, Ware};
use std::collections::BTreeMap;
use world::echo::{Bought, DEALERS};
use world::{World, echo, unmet};

pub(crate) const ECHO: Command = Command {
    name: "echo",
    short: "which goods go round among merchants, and what those pay and use who buy them for themselves",
    help: concat!(
        "
iso-run echo: lives a region and adds up for each good who bought it. At the end of every year it prints the goods of which merchants had
most from one another beside what was used: measures, pounds for one, and how many times over.

  iso-run echo --quick --number 7 --cut 120,160 --before 0 --to 1752

  --to YEAR           lives until the end of the year before it (default 1752)
  --top N             so many goods (default 10)
  --good LIST         every month and town: who bought these goods, and what each paid
",
        setup_help!()
    ),
    run,
};

/// So many times over is many.
const MANY: f64 = 5.0;
/// Pounds in a year: what some twenty families live on.
const LIVING: f64 = 500.0;

/// One good in a year, all towns together.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Round {
    pub good: GoodId,
    /// Measures that people used, bought or their own; what those bought who use it, and pounds for one.
    pub used: f64,
    pub bought: f64,
    pub pays: f64,
    /// What merchants bought, of whomever, and pounds for one; and what of it they had from other merchants.
    pub dealers: f64,
    pub gives: f64,
    pub passed: f64,
}

impl Round {
    /// How many times over merchants bought from one another what was used of it, and how many times what users paid they gave for it.
    pub fn times(&self) -> [f64; 2] { [self.passed / self.used.max(self.bought).max(1e-9), if self.pays > 0.0 { self.gives / self.pays } else { f64::INFINITY }] }
    /// Has it gone round for a year at many times what its users pay, or in many times the amount they use? A few pounds' worth is nobody's living and no alarm.
    pub fn is_echo(&self) -> bool {
        let [much, dear] = self.times();
        self.idle() > LIVING && self.passed > 0.0 && (much > MANY || (dear > MANY && self.dealers > self.used.max(self.bought)))
    }
    pub fn told(&self, facts: &Catalogue) -> String {
        let [much, dear] = self.times();
        format!("{}: merchants had {} of one another at {} pounds, {much:.1} times the {} that were used, and gave {dear:.1} times what its users paid; {:.0} pounds of it for nobody", facts.goods[self.good].name, short(some(self.passed)), short(some(self.gives)), short(some(self.used.max(self.bought))), self.idle())
    }
    /// Pounds that went round for nobody: what merchants gave one another beyond what those would have paid for as much as they use, and what they gave
    /// everybody else beyond what users pay.
    pub fn idle(&self) -> f64 {
        let least = self.pays.min(self.gives);
        (self.passed * self.gives - self.passed.min(self.used.max(self.bought)) * least).max(0.0) + (self.dealers - self.passed).max(0.0) * (self.gives - least)
    }
}

/// What was heard since the beginning of the year.
#[derive(Default)]
pub(crate) struct Year { by: BTreeMap<GoodId, Bought>, used: BTreeMap<GoodId, f64> }

impl Year {
    /// On the last evening of a month: gives back what was heard in it, town by town.
    pub fn month(&mut self, world: &World, facts: &Catalogue) -> BTreeMap<(GoodId, TownId), Bought> {
        let month = echo::sums();
        for ((good, _), b) in &month { self.by.entry(*good).or_default().add(b); }
        let board = world.board();
        for (town, _) in board.towns_alive().filter(|t| t.0.index() < board.wares.rows()) {
            for good in facts.goods.ids() { *self.used.entry(good).or_default() += board.wares[(town, facts.ware(Ware::Good(good)))].used.to_f64(); }
        }
        month
    }
    /// Every good of which merchants had some from one another, the one with most pounds that went round for nobody first.
    pub fn rounds(&self) -> Vec<Round> {
        let each = |[much, pounds]: [f64; 2]| if much > 0.0 { pounds / much } else { 0.0 };
        let mut all: Vec<Round> = self.by.iter().filter(|(_, b)| b.passed[0] > 0.0).map(|(good, b)| {
            let to_use = b.to_use();
            Round { good: *good, used: self.used.get(good).copied().unwrap_or(0.0), bought: to_use[0], pays: each(to_use), dealers: b.by[DEALERS][0], gives: each(b.by[DEALERS]), passed: b.passed[0] }
        }).collect();
        all.sort_by(|a, b| b.idle().total_cmp(&a.idle()).then(a.good.cmp(&b.good)));
        all
    }
}

fn run(args: &mut super::args::Args) -> Result<(), String> {
    let setup = Setup::from(args)?;
    let to: i32 = args.number("to", 1752)?;
    let top: usize = args.number("top", 10)?;
    let goods: Vec<GoodId> = args.text("good")?.map_or(Ok(Vec::new()), |t| {
        t.split(',').map(|n| match setup.facts.wares[super::names::ware(&setup.facts, n.trim())?] { Ware::Good(g) => Ok(g), _ => Err(format!("{n} is no good that is carried")) }).collect::<Result<_, String>>()
    })?;
    args.done()?;
    echo::listen();
    let mut world = begin(&setup)?;
    echo::sums();
    let facts = setup.facts.clone();
    let last = Day::of(to, Month(0), 1);
    let mut year = Year::default();
    while world.today() + 1 < last {
        let done = world.day(&[]).map_err(|why| why_stopped(&why, &setup, world.board()))?;
        if !done.month_end { continue; }
        let today = world.today();
        let month = year.month(&world, &facts);
        for good in &goods { of_the_month(&world, &facts, *good, &month); }
        if today.is_year_end() {
            println!("\n{}: what went from merchant to merchant, beside what was used", written(today));
            table(&year.rounds(), &facts, top);
            year = Year::default();
        }
    }
    Ok(())
}

fn table(all: &[Round], facts: &Catalogue, top: usize) {
    println!("  {:<24}{:>10}{:>10}{:>9}{:>11}{:>9}{:>11}{:>8}{:>8}{:>10}", "good", "used", "bought", "at", "by dealers", "at", "of dealers", "times", "dearer", "idle");
    for r in all.iter().take(top) {
        let [much, dear] = r.times();
        println!("  {:<24}{:>10}{:>10}{:>9}{:>11}{:>9}{:>11}{:>8.2}{:>8.2}{:>10.0}", facts.goods[r.good].name, short(some(r.used)), short(some(r.bought)), short(some(r.pays)), short(some(r.dealers)), short(some(r.gives)), short(some(r.passed)), much, dear, r.idle());
    }
    let sum = |f: &dyn Fn(&Round) -> f64| all.iter().map(f).sum::<f64>();
    println!("  all goods: dealers gave {:.0} pounds, {:.0} of it to one another, {:.0} for nobody; those who use it gave {:.0}", sum(&|r| r.dealers * r.gives), sum(&|r| r.passed * r.gives), sum(&|r| r.idle()), sum(&|r| r.bought * r.pays));
}

fn of_the_month(world: &World, facts: &Catalogue, good: GoodId, month: &BTreeMap<(GoodId, TownId), Bought>) {
    let board = world.board();
    let price = |p: Option<Price>| p.map_or("-".into(), |p| short(some(p.to_f64())));
    for (town, t) in board.towns_alive().filter(|t| t.0.index() < board.wares.rows()) {
        let l = &board.wares[(town, facts.ware(Ware::Good(good)))];
        let b = month.get(&(good, town)).copied().unwrap_or_default();
        let who: Vec<String> = unmet::KINDS.iter().zip(b.by).filter(|x| x.1[0] > 0.0).map(|(k, x)| format!("{k} {} at {}", short(some(x[0])), short(some(x[1] / x[0])))).collect();
        let sown = if b.sown[0] > 0.0 { format!(", to sow {} at {}", short(some(b.sown[0])), short(some(b.sown[1] / b.sown[0]))) } else { String::new() };
        println!("{}  {:<12} {:<14} price {:>8} users paid {:>8} offer {:>8} worth {:>8} fetches {:>8} | used {:>7} lies {:>7} | {}{}{sown}", written(world.today()), facts.goods[good].name, t.name, price(l.price), price(l.use_paid), price(l.use_offer), price(l.worth), price(l.fetches), short(some(l.used.to_f64())), short(some(l.stored.to_f64())), who.join(", "),
            if b.passed[0] > 0.0 { format!(" (of dealers {})", short(some(b.passed[0]))) } else { String::new() });
    }
}

fn some(x: f64) -> Option<f32> { Some(x as f32) }
