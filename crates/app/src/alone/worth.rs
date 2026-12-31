//! What a head has and makes in goods, and not in pounds of the day: a region taken apart every few years, all of it at
//! the prices of the first day. A country whose coin doubles is no richer for it, and one whose prices halve no poorer.
//!
//! What somebody makes is what he gives less what he takes, both at the first prices: the baker makes bread out of flour and
//! has not grown the corn. So the parts add up to the whole, and yarn is not counted three times over.

use super::Command;
use super::edits::Edits;
use super::names::written;
use super::run::{begin, why_stopped};
use super::setup::{Setup, setup_help};
use super::unmade::first_prices;
use base::*;
use board::WorksState;
use facts::{Catalogue, Ware};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use world::World;

pub(crate) const WORTH: Command = Command {
    name: "worth",
    short: "what a head has and makes, in goods at the first day's prices: by goods, by place, by hours and by way of making",
    help: concat!(
        "
iso-run worth: lives a region and takes it apart every few years, at the prices of the first day: what homes
use and what is made, a head and year, by large groups of goods; who makes it, what he gives less what he takes;
hours of a head and where they go; what an hour makes there; by which way each thing is made; what things and hands
cost beside the first day; coin and notes a head; works that stand and what they could do; and the land.

  iso-run worth --quick --number 5 --cut 120,160 --before 0 --to 1800 --out goods-5.txt
  iso-run worth ... --keep-at 1760,1775,1790 --keep kept/five     puts the world away at the beginning of each
  iso-run worth ... --take-up kept/five-1775.world --to 1785      goes on from there, with the first prices of then

  --to YEAR           lives until the end of the year before it (default 1760)
  --every N           a column for every so many years, the mean of them (default 5; the first year has its own)
  --out FILE          the table is written there after each column, and is not only printed at the end; and
                      beside it FILE.vitals.csv, a line of counts for each year (`run --out` says what that is)
  --sheet FILE        everything that was added up, year by year, for a sheet: each good with what each gave and took of it, its
                      price, each way of making, each trade, hours; of each thing made at home the hours that were meant
                      for it, that were worked, and that were not since they pay less than rest, since nobody buys and for
                      want of stuff, and who worked them: people of villages and farms, and people who live by the land; and as `land`
                      what the farms say of an hour and a hectare: hours asked, done by teams, given by hands and left undone by job and by
                      month, hectares sown and tonnes cut, soil, what a yield is made of, who goes by which idea (`python
                      tools/hectare.py` lays it out)
  --goods N           at each column: the N goods of which homes use most, each by itself (default 40)
  --ways N            at each column: the N things of which most is made, and which share by which way (default 40)
  --works N           at each column: the N trades with most works: how many, what they could do, wish and do (default 40)
  --now               lives nothing, and says of the evening as it stands where the hours are: ages, the year of work by
                      custom, and of each way of living what its people could do and what they do with it
  --days N            with --now: lives so many days before it looks
  --show LIST         every month: how it stands with these goods in the market of every town
  --keep-at LIST      puts the world away on the evening before the first day of these years
  --keep NAME         under this name, with the year behind it
  --edits FILE        changes made on the way; `iso-run edits --help` says how they look
",
        setup_help!()
    ),
    run,
};

/// Who makes or uses something.
const HOMES: usize = 0;
const BENCHES: usize = 1;
const FAMILIES: usize = 2;
const FARMS: usize = 3;
const WORKS: usize = 4;
const BUILDERS: usize = 5;
const CARTS: usize = 6;
const OTHERS: usize = 7;
const MANY: usize = 8;

fn place(who: &str, why: &str) -> usize {
    match who {
        "people" if why.starts_with("made") => BENCHES,
        "people" if why.starts_with("grown") || why.starts_with("dug") => FAMILIES,
        "people" => HOMES,
        "farms" => FARMS,
        "works" | "firms" => WORKS,
        "projects" => BUILDERS,
        "merchants" => CARTS,
        _ => OTHERS,
    }
}

/// What has been added up since the last column.
#[derive(Default)]
struct Sums {
    days: f64,
    months: f64,
    heads: f64,
    /// By good: given and taken by each.
    gave: Vec<[f64; MANY]>,
    took: Vec<[f64; MANY]>,
    spoiled: Vec<f64>,
    /// Every pair of who and why, in pounds.
    raw: BTreeMap<(String, String), [f64; 2]>,
    /// Hours a year, by where they go.
    hours: BTreeMap<&'static str, f64>,
    /// Of an evening: hearths, and hours a day that the houses take; and, each times the heads whom it holds for, how well houses are kept,
    /// the year of work by custom, how ready the unmarried are, children to a woman and years that a newborn would live.
    home: BTreeMap<&'static str, f64>,
    /// By way of making: runs a year at benches and in works, and hours of them.
    ways: BTreeMap<(RecipeId, bool), [f64; 2]>,
    /// By what is made at a bench at home, hours a year: meant for it; worked; not worked since rest is worth more, since no more of it is sold, and for want
    /// of stuff; and of those worked, the hours of people who sleep in villages and on farms, and those of people who live by the land.
    seats: BTreeMap<GoodId, [f64; 7]>,
    /// Of works by what they make: how many stand, runs that they could do, wish and do in a year in pounds, hours hired, and
    /// how many are held up by what.
    works: BTreeMap<GoodId, Trade>,
    wages: [f64; 2],
    /// By good: pounds paid and measures sold, of all markets, and the sum and number of prices where none was sold.
    paid: Vec<[f64; 4]>,
}



#[derive(Default, Clone)]
struct Trade { shops: f64, could: f64, wishes: f64, does: f64, hired: f64, needed: f64, idle: f64, stuff: f64, coin: f64, hands: f64, poor: f64, buyers: f64, towns: f64, cold: f64 }

impl Trade {
    fn all(&self) -> [f64; 14] { [self.shops, self.could, self.wishes, self.does, self.hired, self.needed, self.idle, self.stuff, self.coin, self.hands, self.poor, self.buyers, self.towns, self.cold] }
    fn all_mut(&mut self) -> [&mut f64; 14] { [&mut self.shops, &mut self.could, &mut self.wishes, &mut self.does, &mut self.hired, &mut self.needed, &mut self.idle, &mut self.stuff, &mut self.coin, &mut self.hands, &mut self.poor, &mut self.buyers, &mut self.towns, &mut self.cold] }
}


impl Sums {
    fn new(facts: &Catalogue) -> Sums { Sums { gave: vec![[0.0; MANY]; facts.goods.len()], took: vec![[0.0; MANY]; facts.goods.len()], spoiled: vec![0.0; facts.goods.len()], paid: vec![[0.0; 4]; facts.goods.len()], ..Sums::default() } }

    /// Adds a year to the years before it.
    fn add(&mut self, o: &Sums) {
        (self.days, self.months, self.heads) = (self.days + o.days, self.months + o.months, self.heads + o.heads);
        for (a, b) in self.gave.iter_mut().zip(&o.gave).chain(self.took.iter_mut().zip(&o.took)) { for (a, b) in a.iter_mut().zip(b) { *a += b; } }
        for (a, b) in self.spoiled.iter_mut().zip(&o.spoiled) { *a += b; }
        for (a, b) in self.paid.iter_mut().zip(&o.paid) { for (a, b) in a.iter_mut().zip(b) { *a += b; } }
        for (k, b) in &o.raw { let a = self.raw.entry(k.clone()).or_default(); (a[0], a[1]) = (a[0] + b[0], a[1] + b[1]); }
        for (k, b) in &o.hours { *self.hours.entry(k).or_default() += b; }
        for (k, b) in &o.home { *self.home.entry(k).or_default() += b; }
        for (k, b) in &o.ways { let a = self.ways.entry(*k).or_default(); (a[0], a[1]) = (a[0] + b[0], a[1] + b[1]); }
        for (k, b) in &o.seats { let a = self.seats.entry(*k).or_default(); for (a, b) in a.iter_mut().zip(b) { *a += b; } }
        for (k, b) in &o.works { let a = self.works.entry(*k).or_default(); for (a, b) in a.all_mut().into_iter().zip(b.all()) { *a += b; } }
        self.wages = [self.wages[0] + o.wages[0], self.wages[1] + o.wages[1]];
    }

    /// What a measure of each good went for in the mean of these markets.
    fn price(&self, g: usize, first: &[f64]) -> f64 { let p = self.paid[g]; if p[1] > 0.0 { p[0] / p[1] } else if p[3] > 0.0 { p[2] / p[3] } else { first[g] } }

    /// One year for a sheet.
    fn sheet(&self, year: i32, facts: &Catalogue, first: &[f64]) -> String {
        let mut out = String::new();
        let heads = self.heads / self.days.max(1.0);
        out += &format!("{year}\tfigure\theads\t{heads}\n{year}\tfigure\twage\t{:e}\n", self.wages[0] / self.wages[1].max(1.0));
        for (g, good) in facts.goods.iter() {
            let g = g.index();
            if self.gave[g].iter().chain(&self.took[g]).all(|x| *x == 0.0) { continue; }
            out += &format!("{year}\tgood\t{}\t{}\t{:e}\t{:e}\t{:e}\t{:e}\t{}\t{}\n", good.name, good.family, first[g], self.price(g, first), self.paid[g][1], self.spoiled[g],
                self.gave[g].map(|x| format!("{x:e}")).join("\t"), self.took[g].map(|x| format!("{x:e}")).join("\t"));
        }
        let m = self.months.max(1.0);
        for (k, h) in &self.hours { out += &format!("{year}\thours\t{k}\t{:e}\n", h / m); }
        for (k, h) in &self.home { out += &format!("{year}\thome\t{k}\t{:e}\n", h / m); }
        for ((r, home), x) in &self.ways { let r = &facts.recipes[*r]; out += &format!("{year}\tway\t{}\t{}\t{}\t{:e}\t{:e}\n", facts.goods[r.main()].name, r.name, if *home { "bench" } else { "works" }, x[0] / m, x[1] / m); }
        for (g, x) in &self.seats { out += &format!("{year}\tbench\t{}\t{}\n", facts.goods[*g].name, x.map(|x| format!("{:e}", x / m)).join("\t")); }
        for (g, t) in &self.works { out += &format!("{year}\ttrade\t{}\t{}\n", facts.goods[*g].name, t.all().map(|x| format!("{:e}", x / m)).join("\t")); }
        out
    }

    fn day(&mut self, world: &World) {
        self.days += 1.0;
        self.heads += world.board().towns_alive().map(|t| f64::from(t.1.everybody())).sum::<f64>();
    }

    fn goods(&mut self, world: &mut World, first: &[f64]) {
        for ((who, why, good), n) in world.sums() {
            let (g, why) = (good.index(), why.to_lowercase());
            let raw = self.raw.entry((who.to_string(), why.clone())).or_default();
            raw[usize::from(n < 0.0)] += n.abs() * first[g];
            if why == "spoiled" { self.spoiled[g] -= n; continue; }
            let at = place(who, &why);
            if n > 0.0 { self.gave[g][at] += n } else { self.took[g][at] -= n }
        }
    }

    /// Once a month: where the hours go on such a day.
    fn month(&mut self, world: &World, first: &[f64]) {
        let (board, facts) = (world.board(), world.facts());
        self.months += 1.0;
        for (town, _) in board.towns_alive().filter(|t| t.0.index() < board.wares.rows()) {
            for g in facts.goods.ids() {
                let l = &board.wares[(town, facts.ware(Ware::Good(g)))];
                let Some(p) = l.going.or(l.slow) else { continue };
                let row = &mut self.paid[g.index()];
                for (a, b) in row.iter_mut().zip([p.to_f64() * l.sold.to_f64().0, l.sold.to_f64().0, p.to_f64(), 1.0]) { *a += b; }
            }
        }
        let days = books::WORKING_DAYS as f64 * rate::WEEKS_IN_YEAR;
        let mut put = |what: &'static str, n: f64| *self.hours.entry(what).or_default() += n * days;
        for (id, _) in board.groups.iter().filter(|(_, g)| g.gone.is_none()) {
            let has: BTreeMap<String, f64> = world.thinks(Party::Group(id)).into_iter().collect();
            let of = |name: &str| has.get(name).copied().unwrap_or(0.0);
            let (bench, ground) = (of("bench.hours") / books::WORKING_DAYS as f64, of("own.hours"));
            put("own ground", ground);
            put("benches", bench);
            put("left over", (of("free.own") + of("free.other") + of("kitchen") - ground - bench).max(0.0));
        }
        for (k, x) in at_home(world) { *self.home.entry(k).or_default() += x; }
        for (_, d) in world.books().deals().filter(|(_, d)| d.ended.is_none()) {
            let books::Terms::Job { hours_a_day, wage, .. } = d.terms else { continue };
            let h = hours_a_day.to_f64();
            put(match d.from {
                Party::Farms(_) => "farms",
                Party::Works(_) | Party::Firm(_) => "works",
                Party::Project(_) => "builders",
                Party::Merchant(_) => "carts",
                Party::Group(_) => "servants",
                _ => "others",
            }, h);
            self.wages = [self.wages[0] + h * wage.to_f64(), self.wages[1] + h];
        }
        for s in super::benches::seats(world) {
            if let Some(g) = s.makes {
                let far = board.groups.get(s.group).map_or(0.0, |g| 1.0 - g.inside as f64);
                let land = f64::from(u8::from(s.lives == board::LivesOn::Land));
                let row = self.seats.entry(g).or_default();
                for (a, b) in row.iter_mut().zip([s.meant, s.worked, s.rests, s.buyers, s.stuff, s.worked * far, s.worked * land]) { *a += b * rate::WEEKS_IN_YEAR; }
            }
            let Some(r) = s.recipe else { continue };
            let hours: f64 = facts.recipes[r].hours.iter().map(|h| h.hours).sum();
            let row = self.ways.entry((r, true)).or_default();
            (row[0], row[1]) = (row[0] + s.worked * rate::WEEKS_IN_YEAR / hours.max(1e-9), row[1] + s.worked * rate::WEEKS_IN_YEAR);
        }
        let mut towns: BTreeMap<GoodId, Vec<TownId>> = BTreeMap::new();
        for p in world.plants() {
            let row = self.ways.entry((p.recipe, false)).or_default();
            (row[0], row[1]) = (row[0] + p.runs[2] * rate::WEEKS_IN_YEAR, row[1] + p.hours[2] * rate::WEEKS_IN_YEAR);
            let a_run: f64 = facts.recipes[p.recipe].makes.iter().map(|m| m.1 * first[m.0.index()]).sum();
            let t = self.works.entry(p.good).or_default();
            let shops = p.count as f64;
            if p.cold { t.cold += shops; continue; }
            towns.entry(p.good).or_default().push(p.town);
            t.shops += shops;
            (t.could, t.wishes, t.does) = (t.could + p.runs[0] * rate::WEEKS_IN_YEAR * a_run, t.wishes + p.runs[1].min(p.runs[0]) * rate::WEEKS_IN_YEAR * a_run, t.does + p.runs[2].min(p.runs[0]) * rate::WEEKS_IN_YEAR * a_run);
            (t.hired, t.needed) = (t.hired + p.hired * days, t.needed + p.hours[2] * rate::WEEKS_IN_YEAR);
            if p.runs[2] < 0.25 * p.runs[0] {
                t.idle += shops;
                // The first of these that holds.
                let why = if p.runs[1] < 0.25 * p.runs[0] { if p.poor { &mut t.poor } else { &mut t.buyers } }
                    else if p.lacks.is_some() && !p.no_coin { &mut t.stuff }
                    else if p.no_coin { &mut t.coin }
                    else { &mut t.hands };
                *why += shops;
            }
        }
        for (g, mut list) in towns { list.sort_unstable(); list.dedup(); self.works.entry(g).or_default().towns += list.len() as f64; }
    }
}

/// The table: a line for each thing that is told, and a column for each stretch of years.
#[derive(Default)]
struct Columns { heads: Vec<String>, names: Vec<String>, rows: BTreeMap<String, Vec<f64>> }

impl Columns {
    fn put(&mut self, name: String, x: f64) {
        let columns = self.heads.len();
        if !self.rows.contains_key(&name) { self.names.push(name.clone()); }
        let row = self.rows.entry(name).or_default();
        row.resize(columns, f64::NAN);
        row[columns - 1] = x;
    }
    fn text(&self) -> String {
        let mut out = format!("{:<58}", "");
        for h in &self.heads { out += &format!("{h:>11}"); }
        out.push('\n');
        // The lines of a chapter stand together, though some of them turned up later than others.
        let chapter = |n: &String| n.split(':').next().unwrap_or("").to_string();
        let mut chapters: Vec<String> = Vec::new();
        for n in &self.names { let c = chapter(n); if !chapters.contains(&c) { chapters.push(c); } }
        for c in &chapters {
            out.push('\n');
            for n in self.names.iter().filter(|n| chapter(n) == *c) {
                out += &format!("{n:<58}");
                for k in 0..self.heads.len() {
                    let x = self.rows[n].get(k).copied().unwrap_or(f64::NAN);
                    out += &if x.is_nan() { format!("{:>11}", "-") } else if x.abs() >= 1000.0 { format!("{x:>11.0}") } else if x.abs() >= 10.0 { format!("{x:>11.1}") } else { format!("{x:>11.4}") };
                }
                out.push('\n');
            }
        }
        out
    }
}

struct Most { goods: usize, ways: usize, works: usize }

fn column(table: &mut Columns, s: &Sums, world: &World, first: &[f64], most: &Most) {
    let (board, facts) = (world.board(), world.facts());
    let years = s.days / rate::YEAR;
    let heads = s.heads / s.days.max(1.0);
    // Pounds a head and year.
    let a_head = |x: f64| x / years / heads;
    let served = |g: usize| facts.goods[GoodId::new(g)].spoils_a_day > 0.5;
    let silver = |g: usize| facts.goods[GoodId::new(g)].name == "silver" || facts.goods[GoodId::new(g)].name == "gold";
    let goods = 0..facts.goods.len();

    let (mut hands, mut grown, mut idle) = (0.0, 0.0, 0.0);
    for (_, g) in board.groups.iter().filter(|(_, g)| g.gone.is_none()) { (hands, grown, idle) = (hands + (g.at_work + g.looking) as f64, grown + (g.women + g.men) as f64, idle + g.looking as f64); }
    let people: f64 = board.towns_alive().map(|t| f64::from(t.1.everybody())).sum();
    table.put("country: people".into(), people);
    table.put("country: grown, a head".into(), grown / people);
    table.put("country: hands, a head".into(), hands / people);
    table.put("country: without work, of hands".into(), idle / hands.max(1.0));

    let rooms: f64 = board.groups.iter().filter(|(_, g)| g.gone.is_none()).map(|(_, g)| g.rooms as f64).sum();
    table.put("country: rooms, a head".into(), rooms / people);
    let schooled: f64 = board.groups.iter().filter(|(_, g)| g.gone.is_none()).map(|(_, g)| g.school_years as f64 * (g.women + g.men) as f64).sum();
    table.put("country: years at school, a grown head".into(), schooled / grown.max(1.0));
    let lives = |f: &dyn Fn(&board::LivingLine) -> f64| board.towns_alive().filter_map(|(t, line)| board.living.get(t).map(|l| f(l) * f64::from(line.everybody()))).sum::<f64>() / people;
    table.put("country: lives to, today".into(), lives(&|l| l.lives_to as f64));
    table.put("country: real wage, today".into(), lives(&|l| l.real_wage as f64));

    // What homes use. An hour of a nurse is gone when it is made, and whoever paid for it had it.
    let used: Vec<f64> = goods.clone().map(|g| if served(g) { s.gave[g].iter().sum::<f64>() } else { s.took[g][HOMES] }).collect();
    let mut kinds: BTreeMap<String, f64> = BTreeMap::new();
    for g in goods.clone() { *kinds.entry(facts.goods[GoodId::new(g)].family.clone()).or_default() += used[g] * first[g]; }
    table.put("homes use: all, pounds a head at first prices".into(), a_head(kinds.values().sum()));
    for (k, x) in &kinds { if *x > 0.0 { table.put(format!("homes use: {k}"), a_head(*x)); } }

    // What each gives less what he takes.
    let net = |who: usize| goods.clone().filter(|g| !silver(*g)).map(|g| (s.gave[g][who] - s.took[g][who]) * first[g]).sum::<f64>();
    let land = net(FAMILIES) + net(FARMS);
    let parts = [("land", land), ("benches", net(BENCHES)), ("works", net(WORKS)), ("others", net(OTHERS) + net(CARTS))];
    table.put("made: all, given less taken, no silver".into(), a_head(parts.iter().map(|p| p.1).sum()));
    for (k, x) in parts { table.put(format!("made: {k}"), a_head(x)); }
    let kcal = world.eaten_at_home();
    let eaten: f64 = goods.clone().map(|g| s.took[g][HOMES] * kcal[g]).sum();
    table.put("homes use: food, thousand kilocalories a head and day".into(), 1e3 * a_head(eaten) / rate::YEAR);
    let mint: f64 = goods.clone().filter(|g| silver(*g)).map(|g| (0..MANY).map(|w| s.gave[g][w]).sum::<f64>() * first[g]).sum();
    table.put("made: silver and gold beside it".into(), a_head(mint));
    table.put("made: taken by builders".into(), a_head(-net(BUILDERS)));
    table.put("made: spoiled".into(), a_head(goods.clone().map(|g| s.spoiled[g] * first[g]).sum()));
    let mut lost: Vec<(f64, usize)> = goods.clone().map(|g| (s.spoiled[g] * first[g], g)).filter(|l| !served(l.1)).collect();
    lost.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    for (x, g) in lost.iter().take(12) { table.put(format!("spoils: {}", facts.goods[GoodId::new(*g)].name), a_head(*x)); }
    for (k, x) in s.raw.iter() { table.put(format!("entries: {} {}, given less taken", k.0, k.1), a_head(x[0] - x[1])); }

    // By kind of good: what is given in all, and by whom.
    let mut kinds: BTreeMap<String, [f64; 4]> = BTreeMap::new();
    for g in goods.clone().filter(|g| !silver(*g)) {
        let row = kinds.entry(facts.goods[GoodId::new(g)].family.clone()).or_default();
        for (n, who) in [(0, vec![FAMILIES, FARMS]), (1, vec![BENCHES]), (2, vec![WORKS]), (3, vec![HOMES, BUILDERS, CARTS, OTHERS])] { for w in who { row[n] += s.gave[g][w] * first[g]; } }
    }
    for (k, x) in &kinds {
        if a_head(x.iter().sum()) < 0.002 { continue; }
        table.put(format!("given of {k}: all"), a_head(x.iter().sum()));
        for (n, w) in ["the land", "benches", "works", "others"].iter().enumerate() { if a_head(x[n]) > 0.002 { table.put(format!("given of {k}: by {w}"), a_head(x[n])); } }
    }

    // Hours.
    let hours = |what: &str| s.hours.get(what).copied().unwrap_or(0.0) / s.months.max(1.0);
    for k in ["own ground", "farms", "benches", "works", "builders", "carts", "servants", "others", "left over"] { table.put(format!("hours a head: {k}"), hours(k) / heads); }
    let all: f64 = s.hours.iter().filter(|h| *h.0 != "left over").map(|h| h.1).sum::<f64>() / s.months.max(1.0);
    table.put("hours a head: all that are worked".into(), all / heads);
    let home = |what: &str| s.home.get(what).copied().unwrap_or(0.0) / s.months.max(1.0);
    table.put("hours a head: housework, with children and the old".into(), (home("house") + home("small") + home("old")) * rate::YEAR / heads);
    table.put("house: hours a day for a hearth, beside children and the old".into(), home("house") / home("hearths").max(1e-9));
    table.put("house: heads round a hearth".into(), heads / home("hearths").max(1e-9));
    for (name, k) in [("house: how well kept, 1 being as well as can be", "kept"), ("people: hours of the year of work by custom", "year"), ("people: how ready to marry", "ready"), ("people: children to a woman", "born"), ("people: years a newborn would live", "lives")] { table.put(name.into(), home(k) / heads); }
    let an_hour = |x: f64, h: f64| if h > 0.0 { 1e3 * x / years / h } else { f64::NAN };
    table.put("a thousand hours make: land".into(), an_hour(land, hours("own ground") + hours("farms")));
    table.put("a thousand hours make: benches".into(), an_hour(net(BENCHES), hours("benches")));
    table.put("a thousand hours make: works".into(), an_hour(net(WORKS), hours("works")));
    table.put("a thousand hours make: all but builders, carts, servants".into(), an_hour(land + net(BENCHES) + net(WORKS), hours("own ground") + hours("farms") + hours("benches") + hours("works")));

    // Prices: what homes use, at the prices of these years beside those of the first day.
    let now = |g: usize| s.price(g, first);
    let index = |family: Option<&str>| {
        let (mut a, mut b) = (0.0, 0.0);
        for g in goods.clone().filter(|g| used[*g] > 0.0 && first[*g] > 0.0 && family.is_none_or(|f| facts.goods[GoodId::new(*g)].family == f)) { (a, b) = (a + used[g] * now(g), b + used[g] * first[g]); }
        a / b.max(1e-12)
    };
    table.put("prices: what homes use, the first day being 1".into(), index(None));
    for f in ["food", "cloth", "fuel", "house", "metal", "service"] { table.put(format!("prices: {f}"), index(Some(f))); }
    table.put("prices: a thousand hours for hire, pounds".into(), 1e3 * s.wages[0] / s.wages[1].max(1.0));
    table.put("coin: pounds a head, metal".into(), world.books().purses().map(|(_, p)| p.metal().to_f64()).sum::<f64>() / people);
    table.put("coin: pounds a head, notes".into(), world.books().all_paper().to_f64() / people);
    let mut whose: BTreeMap<String, f64> = BTreeMap::new();
    for (_, p) in world.books().purses() { *whose.entry(format!("{:?}", p.owner).split('(').next().unwrap_or("").to_lowercase()).or_default() += p.coin.to_f64(); }
    for (k, x) in whose { if x > 0.0 { table.put(format!("coin: of all, with {k}"), x / people); } }

    // The land.
    let mut uses: BTreeMap<String, f64> = BTreeMap::new();
    let (mut herds, mut reaped): (f64, f64) = (0.0, 0.0);
    for (id, t) in board.tracts.iter().filter(|t| t.1.market.is_some()) {
        for h in world.land().tracts.get(id).into_iter().flat_map(|t| &t.held) { *uses.entry(format!("{:?}", h.what).to_lowercase()).or_default() += h.m2 as f64 / 1e4; }
        for (h, n) in &t.herds { let k = &facts.herds[*h]; herds += *n as f64 * k.eats_t * k.grass * k.mouths(k.reared, 0.5); }
        reaped += t.crops.iter().map(|c| c.1 as f64).sum::<f64>();
    }
    for (k, x) in &uses { if *x > 0.0 { table.put(format!("land: hectares a head, {k}"), x / people); } }
    table.put("land: hectares a head, under crops".into(), reaped / people);
    table.put("land: tonnes of grass a head that beasts want".into(), herds / people);

    // Works.
    let (mut stand, mut run) = (0.0, 0.0);
    for (_, w) in board.works.iter() {
        if !matches!(w.state, WorksState::Rising | WorksState::Derelict | WorksState::Gone | WorksState::Homes) { stand += w.how_many.max(1) as f64; }
        if matches!(w.state, WorksState::Running | WorksState::Slack) { run += w.how_many.max(1) as f64; }
    }
    table.put("works: stand".into(), stand);
    table.put("works: run".into(), run);
    let m = s.months.max(1.0);
    let sum = |f: &dyn Fn(&Trade) -> f64| s.works.values().map(f).sum::<f64>() / m;
    table.put("works: shops not cold".into(), sum(&|t| t.shops));
    table.put("works: of them do less than a quarter".into(), sum(&|t| t.idle));
    for (k, f) in [("since they see no buyers", (|t| t.buyers) as fn(&Trade) -> f64), ("since a run does not pay", |t| t.poor), ("for want of stuff", |t| t.stuff), ("for want of coin", |t| t.coin), ("for want of hands", |t| t.hands)] { table.put(format!("works: idle {k}"), sum(&f)); }
    table.put("works: could give, pounds a head".into(), sum(&|t| t.could) / heads);
    table.put("works: wish to give".into(), sum(&|t| t.wishes) / heads);
    table.put("works: give".into(), sum(&|t| t.does) / heads);
    table.put("works: hours hired, a head".into(), sum(&|t| t.hired) / heads);
    table.put("works: hours that the runs take, a head".into(), sum(&|t| t.needed) / heads);

    // Goods by themselves.
    let mut rows: Vec<(f64, usize)> = goods.clone().map(|g| (used[g] * first[g], g)).collect();
    rows.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    for (x, g) in rows.iter().take(most.goods).filter(|r| r.0 > 0.0) { table.put(format!("used at home: {}", facts.goods[GoodId::new(*g)].name), a_head(*x)); }
    for (_, g) in rows.iter().take(most.goods).filter(|r| r.0 > 0.0) { table.put(format!("price of: {}", facts.goods[GoodId::new(*g)].name), now(*g) / first[*g].max(1e-12)); }

    // Ways of making. What benches and works gave is known; which way they went about it is seen once a month.
    let mut told: BTreeMap<(GoodId, bool), f64> = BTreeMap::new();
    for ((r, home), x) in &s.ways { let r = &facts.recipes[*r]; *told.entry((r.main(), *home)).or_default() += x[0] * r.makes[0].1; }
    let mut list: Vec<(f64, usize)> = goods.clone().map(|g| ((s.gave[g][BENCHES] + s.gave[g][WORKS]) * first[g], g)).filter(|l| l.0 > 0.0).collect();
    list.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    for (whole, g) in list.into_iter().take(most.ways) {
        let (good, mut hours) = (GoodId::new(g), 0.0);
        for ((r, home), x) in s.ways.iter().filter(|w| facts.recipes[w.0.0].main() == good) {
            let r = &facts.recipes[*r];
            hours += x[1];
            let of = x[0] * r.makes[0].1 / told[&(good, *home)].max(1e-12);
            let share = of * s.gave[g][if *home { BENCHES } else { WORKS }] * first[g] / whole;
            if share > 0.005 { table.put(format!("ways: {}, {} {}", facts.goods[good].name, if *home { "bench" } else { "works" }, r.name), share); }
        }
        table.put(format!("ways: {}, hours for a pound of it", facts.goods[good].name), hours / m / (whole / years));
        table.put(format!("ways: {}, pounds a head", facts.goods[good].name), a_head(whole));
    }

    // What is given of each thing, in pounds, and hours that benches spend on it.
    let mut rows: Vec<(f64, usize)> = goods.clone().map(|g| (s.gave[g].iter().sum::<f64>() * first[g], g)).collect();
    rows.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    for (x, g) in rows.iter().take(most.goods).filter(|r| r.0 > 0.0) { table.put(format!("given in all: {}", facts.goods[GoodId::new(*g)].name), a_head(*x)); }
    let mut sits: BTreeMap<GoodId, f64> = BTreeMap::new();
    for ((r, _), x) in s.ways.iter().filter(|w| w.0.1) { *sits.entry(facts.recipes[*r].main()).or_default() += x[1]; }
    let mut sits: Vec<(GoodId, f64)> = sits.into_iter().collect();
    sits.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    for (g, h) in sits.iter().take(most.goods / 2) { table.put(format!("bench hours a head: {}", facts.goods[*g].name), h / m / heads); }

    // Works by trade.
    let mut list: Vec<(&GoodId, &Trade)> = s.works.iter().collect();
    list.sort_by(|a, b| b.1.could.total_cmp(&a.1.could).then(a.0.cmp(b.0)));
    for (g, t) in list.into_iter().take(most.works) {
        let name = &facts.goods[*g].name;
        table.put(format!("trade: {name}, shops"), t.shops / m);
        table.put(format!("trade: {name}, cold"), t.cold / m);
        table.put(format!("trade: {name}, towns"), t.towns / m);
        table.put(format!("trade: {name}, could give, pounds a head"), t.could / m / heads);
        table.put(format!("trade: {name}, wishes, of that"), t.wishes / t.could.max(1e-12));
        table.put(format!("trade: {name}, does, of that"), t.does / t.could.max(1e-12));
        table.put(format!("trade: {name}, all that is given of it, of what it could"), s.gave[g.index()].iter().sum::<f64>() * first[g.index()] / years / (t.could / m).max(1e-12));
    }
}

/// How it stands in the homes on an evening ([`Sums::home`]).
fn at_home(world: &World) -> BTreeMap<&'static str, f64> {
    let board = world.board();
    let mut out: BTreeMap<&'static str, f64> = BTreeMap::new();
    let mut put = |what: &'static str, n: f64| *out.entry(what).or_default() += n;
    for (id, g) in board.groups.iter().filter(|(_, g)| g.gone.is_none()) {
        let has: BTreeMap<String, f64> = world.thinks(Party::Group(id)).into_iter().collect();
        let of = |name: &str| has.get(name).copied().unwrap_or(0.0);
        for (what, name) in [("hearths", "hearths"), ("house", "house.house"), ("old", "house.old"), ("small", "house.small")] { put(what, of(name)); }
        put("rooms", of("rooms"));
        for (what, name) in [("ready.home", "ready.home"), ("ready.hope", "ready.hope"), ("ready.land", "ready.land"), ("lives_well", "life")] { put(what, of(name) * (g.women + g.men + g.children) as f64); }
        put("kept", of("house.kept") * (g.women + g.men + g.children) as f64);
    }
    for (t, line) in board.towns_alive() {
        let Some(l) = board.living.get(t) else { continue };
        for (what, x) in [("year", l.year.all().0), ("ready", l.homes.ready as f64), ("born", l.homes.born as f64), ("lives", l.lives_to as f64)] { put(what, x * f64::from(line.everybody())); }
    }
    out
}

/// Where the hours are on an evening.
fn hours_now(world: &World) {
    let board = world.board();
    let people: f64 = board.towns_alive().map(|t| f64::from(t.1.everybody())).sum();
    let days = books::WORKING_DAYS as f64 * rate::WEEKS_IN_YEAR;
    println!("{}: {people:.0} people", written(world.today()));
    let of = |f: &dyn Fn(&board::LivingLine) -> f64| board.towns_alive().filter_map(|(t, line)| board.living.get(t).map(|l| f(l) * f64::from(line.everybody()))).sum::<f64>() / people;
    println!("  the year of work by custom, hours {:.0}: {:.2} a day on {:.0} days, off for the church {:.1}, on Mondays {:.1}, Saturdays {:.1}, holidays {:.1}; as it is {:.0} hours", of(&|l| l.year.all().0), of(&|l| l.year.hours as f64), of(&|l| l.year.days()),
        of(&|l| l.year.church as f64), of(&|l| l.year.mondays as f64), of(&|l| l.year.saturdays as f64), of(&|l| l.year.holidays as f64), of(&|l| l.works.all().0));
    let ages: Vec<f64> = (0..20).map(|k| board.towns_alive().filter_map(|(t, _)| board.living.get(t)).map(|l| (l.ages[k][0] + l.ages[k][1]) as f64).sum::<f64>()).collect();
    println!("  by age, in 100: {}", ages.iter().enumerate().take(17).map(|(k, n)| format!("{} {:.1}", k * 5, 100.0 * n / people)).collect::<Vec<_>>().join(", "));
    const WHAT: [&str; 14] = ["able.hands", "able.own", "able.other", "kitchen", "able.house", "hours.own", "hours.other", "own.hours", "bench.hours", "own.idle", "rests", "rest", "own.hour", "bench.an_hour"];
    println!("  {:<10}{:>8}{:>8}{:>8}{:>8} | hours a head and year:{}", "lives by", "people", "grown", "hands", "looking", WHAT.iter().map(|w| format!("{w:>14}")).collect::<String>());
    let mut rows: BTreeMap<usize, ([f64; 4], [f64; 14])> = BTreeMap::new();
    for (id, g) in board.groups.iter().filter(|(_, g)| g.gone.is_none()) {
        let has: BTreeMap<String, f64> = world.thinks(Party::Group(id)).into_iter().collect();
        let heads = (g.women + g.men + g.children) as f64;
        for k in [g.lives_on as usize, 99] {
            let row = rows.entry(k).or_default();
            for (a, b) in row.0.iter_mut().zip([heads, (g.women + g.men) as f64, (g.at_work + g.looking) as f64, g.looking as f64]) { *a += b; }
            for (n, (a, w)) in row.1.iter_mut().zip(WHAT).enumerate() {
                let x = has.get(w).copied().unwrap_or(0.0);
                *a += if n == 0 { x } else if n >= 10 { x * heads } else if n == 8 { x / books::WORKING_DAYS as f64 * days } else { x * days };
            }
        }
    }
    for (k, (a, b)) in rows {
        let name = board::LIVINGS.get(k).map_or("all".to_string(), |l| format!("{l:?}").to_lowercase());
        println!("  {name:<10}{:>8.0}{:>8.0}{:>8.0}{:>8.0} |                       {}", a[0], a[1], a[2], a[3], b.iter().enumerate().map(|(n, x)| { let x = x / a[0].max(1.0); if n >= 11 { format!("{:>14.3}", 1e3 * x) } else if n == 0 || n == 10 { format!("{x:>14.3}") } else { format!("{x:>14.1}") } }).collect::<String>());
    }
}

/// What the houses take on an evening, and how ready people are to set up one.
fn homes_now(world: &World) {
    let people: f64 = world.board().towns_alive().map(|t| f64::from(t.1.everybody())).sum();
    let home = at_home(world);
    let of = |k: &str| home.get(k).copied().unwrap_or(0.0);
    let hearths = of("hearths").max(1e-9);
    println!("  housework, hours a day for a hearth of {:.2} heads and {:.2} rooms: {:.2} for the house, {:.2} for small children, {:.2} for the old; {:.0} hours a head and year in all; houses are kept {:.2} as well as can be",
        people / hearths, of("rooms") / hearths, of("house") / hearths, of("small") / hearths, of("old") / hearths, (of("house") + of("small") + of("old")) * rate::YEAR / people, of("kept") / people);
    println!("  ready to marry {:.2} (on the mean of all: {:.2} by what a home has, {:.2} by hope, {:.2} by free land), {:.2} children to a woman, a newborn would live {:.1} years; an ordinary home has {:.2} bare livings here, and people live on {:.2}",
        of("ready") / people, of("ready.home") / people, of("ready.hope") / people, of("ready.land") / people, of("born") / people, of("lives") / people, world.board().measure.home, of("lives_well") / people);
}

/// How the farms of all towns get their work done on an evening, and what stands in whose yards for it.
fn farms_now(world: &World) {
    let (board, facts) = (world.board(), world.facts());
    let people: f64 = board.towns_alive().map(|t| f64::from(t.1.everybody())).sum();
    // By job: hours asked of the great farm and of families, done of them, and as parts: done by teams of what is meant for
    // them, the part that is meant for them.
    let mut jobs: BTreeMap<&str, [f64; 6]> = BTreeMap::new();
    let mut rest: BTreeMap<String, f64> = BTreeMap::new();
    let mut tools: BTreeMap<String, f64> = BTreeMap::new();
    for (t, _) in board.towns_alive() {
        let has: BTreeMap<String, f64> = world.thinks(Party::Farms(t)).into_iter().collect();
        let of = |name: String| has.get(&name).copied().unwrap_or(0.0);
        for job in board::LAND_JOBS {
            let (a, b) = (of(format!("need.{job}")), of(format!("small.need.{job}")));
            let row = jobs.entry(job).or_default();
            for (x, y) in row.iter_mut().zip([a, b, a * of(format!("got.{job}")), b * of(format!("small.got.{job}")), of(format!("drawn.{job}")) * (a + b), of(format!("meant.{job}")) * (a + b)]) { *x += y; }
            for (k, x) in has.iter().filter(|k| k.0.starts_with(&format!("tool.{job}."))) { *tools.entry(k[5..].to_string()).or_default() += x * (a + b); }
        }
        for (k, x) in has.iter().filter(|k| k.0.starts_with("fields.") && k.0.matches('.').count() == 1 || k.0.starts_with("ground.ploughed") || k.0.starts_with("grass.") || k.0.starts_with("heads.") && k.0.matches('.').count() == 1 || ["small.ha", "small.common", "small.hands"].contains(&k.0.as_str())) { *rest.entry(k.clone()).or_default() += x; }
    }
    println!("  on the land, hours a head and year at the pace of today: asked by the great farms and by families, and got; of all that is asked: meant for teams, and done by teams of what is meant");
    for (job, r) in jobs { let all = (r[0] + r[1]).max(1e-9); println!("    {job:<10}{:>9.1}{:>9.1} |{:>9.1}{:>9.1} |{:>7.2}{:>7.2}   {}", r[0] * rate::YEAR / people, r[1] * rate::YEAR / people, r[2] * rate::YEAR / people, r[3] * rate::YEAR / people, r[5] / all, r[4] / all,
        tools.iter().filter(|t| t.0.starts_with(&format!("{job}."))).map(|(k, x)| format!("{} {:.2}", k.split('.').nth(1).unwrap_or(""), x / all)).collect::<Vec<_>>().join(", ")); }
    println!("    {}", rest.iter().map(|(k, x)| format!("{k} {x:.0}")).collect::<Vec<_>>().join(", "));
    for name in ["horses", "oxen", "plough", "cart", "seed_drill", "tools"] {
        let Some(g) = facts.good(name) else { continue };
        let mut whose: BTreeMap<String, f64> = BTreeMap::new();
        for (_, s) in world.books().stores() { for (_, n) in s.goods.iter().filter(|x| x.0 == g) { *whose.entry(format!("{:?}", s.owner).split('(').next().unwrap_or("").to_lowercase()).or_default() += n.to_f64(); } }
        println!("    {name}: {}", whose.iter().map(|(k, n)| format!("{k} {n:.1}")).collect::<Vec<_>>().join(", "));
    }
}

/// By town: with what the farms plough, how much of it is done so, and of every team that they know what it costs and whether anybody would buy a beast for it.
fn teams_now(world: &World) {
    println!("  how the farms of each town plough: pounds for what a hand does in an hour, as things stand and if all beasts had to be bought; the part of its beasts that is there; what a beast costs, and what one saves");
    for (t, line) in world.board().towns_alive() {
        let has: BTreeMap<String, f64> = world.thinks(Party::Farms(t)).into_iter().collect();
        let of = |name: &str| has.get(name).copied().unwrap_or(0.0);
        let mean: Vec<String> = has.iter().filter(|k| k.0.starts_with("tool.plough.")).map(|(k, x)| format!("{} {x:.2}", &k[12..])).collect();
        // What they mean to plough with is told only while there is something to plough.
        let mean = if mean.is_empty() { "nothing is ploughed these days".to_string() } else { format!("they mean to use {}, for {:.2} of it, and {:.2} of that is done", mean.join(", "), of("meant.plough"), of("drawn.plough")) };
        println!("    {:<16} by hand {:.5}; {mean}; {:.0} beasts lacking", line.name, of("wage"), of("lacks_beasts"));
        let mut names: Vec<&str> = has.keys().filter_map(|k| k.strip_prefix("teams.plough.")?.strip_suffix(".does")).collect();
        names.sort_unstable();
        for n in names {
            let x = |w: &str| of(&format!("teams.plough.{n}.{w}"));
            let word = if x("beast_costs").is_nan() { "goes without beasts" } else if x("beast_costs").is_infinite() { "nobody sells one" } else if x("beast_saves") < x("beast_costs") { "nobody sends for one" } else { "" };
            println!("        {n:<28}{:>10.5}{:>10.5}{:>8.2}{:>10.2}{:>10.2}   {word}", x("an_hour"), x("an_hour_all_bought"), x("there"), x("beast_costs"), x("beast_saves"));
        }
    }
}

/// How well each want is met, and what an hour's pay is worth to people by that: what they would work for it. In the units of
/// the head of `facts/people/wants.toml`, where an hour's pay of a labourer of 1750 is worth 0.036.
fn wants_now(world: &World) {
    let (board, facts) = (world.board(), world.facts());
    let mut met = vec![[0.0f64; 2]; facts.wants.len()];
    let mut by: BTreeMap<usize, [f64; 6]> = BTreeMap::new();
    let bends = world.givens().get(all_given("people::given::REST_BENDS"));
    let one = world.givens().get(all_given("people::given::REST")) * world.givens().get(all_given("people::given::TOIL")) * board.measure.hour;
    println!("  the country's own measure: an hour's pay was worth {:.3} times what it was to those of whom rest and housework were read", board.measure.hour);
    for (id, g) in board.groups.iter().filter(|(_, g)| g.gone.is_none()) {
        let heads = (g.women + g.men + g.children) as f64;
        for (m, x) in met.iter_mut().zip(&g.met) { (m[0], m[1]) = (m[0] + f64::from(*x) * heads, m[1] + heads); }
        let has: BTreeMap<String, f64> = world.thinks(Party::Group(id)).into_iter().collect();
        let of = |name: &str| has.get(name).copied().unwrap_or(0.0);
        let poor = of("poor") > 0.0 || of("body") < 1.0;
        let pay = if of("ln_worth") == 0.0 { 0.0 } else { base::maths::exp(of("ln_worth")) * of("hour") };
        let hands = of("able.hands");
        let wish = world.givens().get(all_given("facts::given::YEAR_HOURS")) * base::maths::pow((pay / one).max(1e-6), 1.0 / bends);
        for k in [g.lives_on as usize, 99] {
            let row = by.entry(k).or_default();
            for (a, b) in row.iter_mut().zip([hands, if poor { hands } else { 0.0 }, if poor { 0.0 } else { pay * hands }, if poor { 0.0 } else { wish.min(3755.0) * hands }, of("ln_worth") * hands, of("hour") * hands]) { *a += b; }
        }
    }
    println!("  how well each want is met, 1 being enough: {}", facts.wants.iter().map(|(w, x)| format!("{} {:.2}", x.name, met[w.index()][0] / met[w.index()][1].max(1.0))).collect::<Vec<_>>().join(", "));
    for (k, r) in by {
        let name = board::LIVINGS.get(k).map_or("all".to_string(), |l| format!("{l:?}").to_lowercase());
        let well = (r[0] - r[1]).max(1e-9);
        println!("    {name:<10} hands {:>8.0}, of them too poor to choose {:.2}; an hour's pay is worth {:.4} to the others, and they would work {:.0} hours a year; pay {:.2} pounds in 1000 hours", r[0], r[1] / r[0].max(1e-9), r[2] / well, r[3] / well, 1e3 * r[5] / r[0].max(1e-9));
    }
}

fn all_given(key: &str) -> &'static Given { world::all_givens().into_iter().find(|g| g.key == key).unwrap_or_else(|| panic!("no given {key}")) }

/// Coin that lies with whoever builds, by what is built and how it stands.
fn sites_now(world: &World) {
    let board = world.board();
    let mut rows: BTreeMap<String, [f64; 4]> = BTreeMap::new();
    for (_, p) in world.books().purses() {
        let Party::Project(id) = p.owner else { continue };
        let line = board.projects.get(id);
        let name = line.map_or("menders' yards".to_string(), |l| format!("{} for {}, {:?}", format!("{:?}", l.what).split([' ', '{']).next().unwrap_or("").to_lowercase(), format!("{:?}", l.for_whom).split('(').next().unwrap_or("").to_lowercase(), l.state).to_lowercase());
        let row = rows.entry(name).or_default();
        let still = line.map_or(0.0, |l| l.bill.to_f64() * (1.0 - l.share_done as f64).max(0.0));
        for (a, b) in row.iter_mut().zip([1.0, p.coin.to_f64(), still, line.map_or(0.0, |l| f64::from(world.today().0 - l.since.0) * p.coin.to_f64())]) { *a += b; }
    }
    let mut rows: Vec<_> = rows.into_iter().collect();
    rows.sort_by(|a, b| b.1[1].total_cmp(&a.1[1]));
    println!("  coin with whoever builds: what, how many purses, pounds in them, pounds of work still to be done, years since it began, weighed by the coin");
    for (k, r) in rows.iter().take(16) { println!("    {k:<48}{:>8.0}{:>12.0}{:>12.0}{:>8.1}", r[0], r[1], r[2], r[3] / r[1].max(1e-9) / rate::YEAR); }
}

/// How it stands with some goods in every town that has a market for them.
fn stalls(world: &World, goods: &[GoodId]) {
    let (board, facts) = (world.board(), world.facts());
    let p = |x: Option<Price>| x.map_or("-".to_string(), |p| format!("{:.3}", p.to_f64()));
    println!("{}: last price, going, of three years, turned away at; a month: offered, sold, unmet, short, given, used, came, went; in all stores; costs", written(world.today()));
    for g in goods {
        for (town, line) in board.towns_alive().filter(|t| t.0.index() < board.wares.rows()) {
            let l = &board.wares[(town, facts.ware(Ware::Good(*g)))];
            println!("  {:<18}{:<14}{:>10}{:>10}{:>10}{:>10} |{} |{:>12.2}{:>10}", facts.goods[*g].name, line.name, p(l.price), p(l.going), p(l.slow), p(l.turned_away),
                [l.offered, l.sold, l.unmet, l.short, l.made, l.used, l.came, l.went].map(|x| format!("{:>10.2}", x.to_f64())).concat(), l.stored.to_f64(), p(board.costs[(town, *g)].cost));
        }
    }
}

/// What the farms say of an hour and of a hectare (`fields::show::hectare`), added up over the towns, for a sheet. What is counted from day to day goes on from
/// the evening on which the world was begun or fetched, so that a year is the difference of two.
fn on_the_land(world: &World, year: i32) -> String {
    let mut sum: BTreeMap<String, f64> = BTreeMap::new();
    for (t, _) in world.board().towns_alive() {
        for (k, x) in world.thinks(Party::Farms(t)) {
            let keep = k.starts_with("hectare.") || k.starts_with("account.") || k.starts_with("turned.") || k.starts_with("heads.") || k.starts_with("grass.");
            if keep { *sum.entry(k).or_default() += x; }
        }
    }
    let mut lives: BTreeMap<String, f64> = BTreeMap::new();
    for (_, g) in world.board().groups.iter().filter(|(_, g)| g.gone.is_none()) {
        let on = format!("{:?}", g.lives_on).to_lowercase();
        *lives.entry(format!("lives.{on}.heads")).or_default() += (g.women + g.men + g.children) as f64;
        *lives.entry(format!("lives.{on}.grown")).or_default() += (g.women + g.men) as f64;
    }
    // Whatever draws, and what it is put to on a farm.
    let teams: Vec<GoodId> = cost::pullers(world.facts()).into_iter().map(|b| b.good).chain(["plough", "seed_drill"].into_iter().filter_map(|name| world.facts().good(name))).collect();
    for (_, s) in world.books().stores() {
        for (g, n) in s.goods.iter().filter(|x| teams.contains(&x.0)) { *lives.entry(format!("stores.{}", world.facts().goods[*g].name)).or_default() += n.to_f64(); }
    }
    sum.iter().chain(&lives).map(|(k, x)| format!("{year}\tland\t{k}\t{x:e}\n")).collect()
}

/// The first prices lie beside a world that was put away.
fn beside(file: &Path) -> PathBuf { file.with_extension("first") }

pub(crate) fn put_away(world: &World, first: &[f64], file: &Path) -> Result<(), String> {
    let fault = |e: std::io::Error| format!("{}: {e}", file.display());
    if let Some(folder) = file.parent() { std::fs::create_dir_all(folder).map_err(fault)?; }
    std::fs::write(file, world.keep()).map_err(fault)?;
    let text: String = world.facts().goods.iter().map(|(g, good)| format!("{} {:e}\n", good.name, first[g.index()])).collect();
    std::fs::write(beside(file), text).map_err(fault)
}

/// The prices of the first day, also of a world that was put away long after it.
pub(crate) fn prices_of(world: &World, setup: &Setup) -> Result<Vec<f64>, String> {
    let Some(file) = &setup.take_up else { return Ok(first_prices(world, &setup.facts)) };
    let text = std::fs::read_to_string(beside(file)).map_err(|e| format!("{}: {e}", beside(file).display()))?;
    let mut first = vec![0.0; setup.facts.goods.len()];
    for (name, price) in text.lines().filter_map(|l| l.split_once(' ')) {
        if let (Some(g), Ok(p)) = (setup.facts.good(name), price.trim().parse::<f64>()) { first[g.index()] = p; }
    }
    Ok(first)
}

fn run(args: &mut super::args::Args) -> Result<(), String> {
    let setup = Setup::from(args)?;
    let to: i32 = args.number("to", 1760)?;
    let every: i32 = args.number("every", 5)?.max(1);
    let out = args.text("out")?.map(PathBuf::from);
    let most = Most { goods: args.number("goods", 40)?, ways: args.number("ways", 40)?, works: args.number("works", 40)? };
    let keep_at: Vec<i32> = args.numbers("keep-at")?.unwrap_or_default().into_iter().map(|y| y as i32).collect();
    let keep = args.text("keep")?;
    if !keep_at.is_empty() && keep.is_none() { return Err("--keep-at wants --keep NAME".to_string()); }
    let sheet = args.text("sheet")?.map(PathBuf::from);
    let show: Vec<GoodId> = args.text("show")?.map_or(Ok(Vec::new()), |t| t.split(',').map(|n| setup.facts.good(n.trim()).ok_or_else(|| format!("there is no good {n}"))).collect::<Result<_, _>>())?;
    let edits = Edits::from(args)?;
    let now = args.flag("now");
    let days: i32 = args.number("days", 0)?;
    args.done()?;
    let mut world = begin(&setup)?;
    if now {
        for _ in 0..days { world.day(&[]).map_err(|why| why_stopped(&why, &setup, world.board()))?; }
        hours_now(&world);
        homes_now(&world);
        wants_now(&world);
        farms_now(&world);
        teams_now(&world);
        sites_now(&world);
        return Ok(());
    }
    let first = prices_of(&world, &setup)?;
    super::streams::begin(&mut world);
    let mut table = Columns::default();
    let (mut sums, mut this, mut begun) = (Sums::new(&setup.facts), Sums::new(&setup.facts), true);
    let mut from = (world.today() + 1).year();
    let last = Day::of(to, Month(0), 1);
    let mut n = 0;
    let mut stopped = None;
    let mut counts = super::counted::Counts::begin(&world, out.as_ref().map(|o| o.with_extension("vitals.csv")));
    while world.today() + 1 < last {
        let due = edits.on(world.today() + 1, &world);
        match world.day(&due) {
            Ok(done) => counts.evening(&world, done.happenings),
            Err(why) => { stopped = Some(why); break; }
        }
        n += 1;
        this.day(&world);
        if n % 30 == 15 { this.month(&world, &first); }
        if n % 30 == 15 && !show.is_empty() { stalls(&world, &show); }
        if !world.today().is_year_end() { continue; }
        let year = world.today().year();
        this.goods(&mut world, &first);
        if let Some(file) = &sheet {
            use std::io::Write;
            let fault = |e: std::io::Error| format!("{}: {e}", file.display());
            std::fs::OpenOptions::new().create(true).append(!begun).truncate(begun).write(true).open(file).map_err(fault)?.write_all((this.sheet(year, &setup.facts, &first) + &on_the_land(&world, year)).as_bytes()).map_err(fault)?;
            begun = false;
        }
        sums.add(&this);
        this = Sums::new(&setup.facts);
        if year == calendar::FIRST_YEAR || (year + 1) % every == 0 || world.today() + 1 >= last {
            table.heads.push(if from == year { year.to_string() } else { format!("{from}-{:02}", year % 100) });
            column(&mut table, &sums, &world, &first, &most);
            (sums, from) = (Sums::new(&setup.facts), year + 1);
            if let Some(out) = &out { std::fs::write(out, table.text()).map_err(|e| format!("{}: {e}", out.display()))?; }
            eprintln!("{}: {:.0} people", written(world.today()), table.rows["country: people"].last().copied().unwrap_or(0.0));
        }
        if keep_at.contains(&(year + 1)) && let Some(name) = &keep { put_away(&world, &first, Path::new(&format!("{name}-{}.world", year + 1)))?; }
    }
    println!("{}", table.text());
    counts.end();
    stopped.map_or(Ok(()), |why| Err(why_stopped(&why, &setup, world.board())))
}
