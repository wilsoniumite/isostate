//! How much coin there is, where it lies and how often it goes round, beside what a head really has: year by
//! year. What is made and used is counted at the prices of the first day, so that it says nothing of money, and
//! everything that is written in coin (debts, dues, prices, wages) stands beside it in pounds of the day.

use super::Command;
use super::edits::Edits;
use super::names::written;
use super::run::{begin, why_stopped};
use super::setup::{Setup, setup_help};
use super::worth::{prices_of, put_away};
use base::*;
use board::{Edit, EditWhat, ProjectState, WorksState};
use facts::{Catalogue, Ware};
use std::collections::BTreeMap;
use std::fmt::Write;
use std::path::PathBuf;
use world::World;
use world::books::{Terms, Why};

pub(crate) const COIN: Command = Command {
    name: "coin",
    short: "coin and notes, where they lie and how they go round, prices, wages and debts, beside what a head really makes and uses",
    help: concat!(
        "
iso-run coin: lives a region and prints for every year, a head and at the first day's prices, what was made (less
what was used up in making it) and what homes used, by kinds of goods; the hours that a head works and where; coin,
silver that was struck, notes, goods on trust and loans; what went from purse to purse; prices and wages beside
those of the first day; whose the coin is, and what lies still; and what is owed, in pounds of the day. While it lives it says
of each year which five goods stood dearest beside what they cost to make, what a horse, an ox, hay and a cart went for, what a tonne to the next
town cost, and how many works ran with how many hands. At the end
what was sold by the handful at prices that ran off, leases, loans and jobs by when they were agreed, the dearest
leases of fields, what each town's farms reckon with, and the menders' yards.

  iso-run coin --quick --number 7 --cut 120,160 --before 0 --to 1800 --out D:/x/seven
  iso-run coin --quick --number 7 --cut 120,160 --take-up D:/x/seven/1775.world --to 1785 --luck 2 --out D:/x/seven-b

  --to YEAR           lives until the end of the year before it (default 1760)
  --out FOLDER        writes years.csv, goods.csv (every good in every year: made, sold, for how much, used at home), ways.csv (who made
                      and used it how), paid.csv (who paid whom for what), works.csv (hands and works by what they make), ended.csv
                      (what works and firms opened and ended, by the reason that was told) and vitals.csv (`run --out` says what that is) there, and with --keep-at the country itself
  --keep-at Y,Y       puts the whole country away as it stands when these years begin, for --take-up
  --state-at Y,Y      lays the state out as tables when these years begin, as `iso-run opened --state` does: state-YEAR/, with what every council and
                      the government have, wish for and lay by
  --a-head X          a trial, and no rule of the game: whenever there are fewer pounds of coin a head than this, as much is
                      made out of nothing as is lacking, once a month. 0: as many as on the first evening lived here
  --at-once N         with --a-head: what is lacking on the first day comes in so many months (default 1)
  --times X           a trial too: on the first day every purse has X times what lies in it (0.5: half of it is gone)
  --list FILE:YEAR    says of each year what the goods sold in YEAR would cost now, all of them together, beside what they cost then: one list of goods
                      for the whole life. FILE is the goods.csv of an earlier life
  --hold X            with --list, a trial and no rule: once a week every purse has so many times what lies in it as brings that list to X times what
                      it cost, and what is lacking to it is made out of nothing
  --every-year X      a trial as well: every purse has X in 100 a year more, little by little every week
  --into WHOSE        with --a-head: purses (each by what lies in it, the default), heads (every family alike), state (its chest)
  --edits FILE        changes made on the way; `iso-run edits --help` says how they look
",
        setup_help!()
    ),
    run,
};

/// Of whom a purse is, for where coin lies.
const WHOSE: [&str; 12] = ["farmhands and farmers", "crafts and offices", "business", "property", "savings", "farm chests", "works and firms", "merchants", "banks", "what is being built", "menders' yards", "councils, state"];
fn whose(world: &World, menders: &[PurseId], purse: PurseId, who: Party) -> usize {
    match who {
        // A yard is entered in the books like something that is being built, and never is finished.
        Party::Project(_) if menders.contains(&purse) => 10,
        Party::Project(_) => 9,
        Party::Bank(_) => 8,
        Party::Group(g) => match world.board().groups.get(g).map(|g| g.lives_on) {
            Some(board::LivesOn::Land) => 0,
            Some(board::LivesOn::Shopwork | board::LivesOn::Office) => 1,
            Some(board::LivesOn::Business) => 2,
            Some(board::LivesOn::Property) => 3,
            _ => 4,
        },
        Party::Farms(_) => 5,
        Party::Works(_) | Party::Firm(_) => 6,
        Party::Merchant(_) => 7,
        _ => 11,
    }
}

/// Everything of one year, by name, in the order in which it is printed.
#[derive(Default)]
struct Sheet { names: Vec<String>, rows: Vec<(Day, Vec<f64>)> }

impl Sheet {
    fn put(&mut self, row: &mut Vec<f64>, name: &str, x: f64) {
        if self.names.len() == row.len() { self.names.push(name.to_string()); }
        row.push(x);
    }
    fn write(&self) -> String {
        let mut text = format!("year,{}\n", self.names.iter().map(|n| n.replace(',', ";")).collect::<Vec<_>>().join(","));
        for (day, row) in &self.rows { let _ = writeln!(text, "{},{}", day.year(), row.iter().map(|x| format!("{x:.6}")).collect::<Vec<_>>().join(",")); }
        text
    }
    fn print(&self) {
        // Years across, one line for each thing: there are more things than years.
        println!("\n{:<34}{}", "", self.rows.iter().map(|r| format!("{:>9}", r.0.year())).collect::<String>());
        for (n, name) in self.names.iter().enumerate() {
            println!("{name:<34}{}", self.rows.iter().map(|r| { let x = r.1.get(n).copied().unwrap_or(0.0); let a = x.abs(); if a >= 1000.0 { format!("{x:>9.0}") } else if a >= 10.0 { format!("{x:>9.1}") } else if a >= 0.1 || a == 0.0 { format!("{x:>9.3}") } else { format!("{x:>9.5}") } }).collect::<String>());
        }
    }
}

/// What is added up over a year.
#[derive(Default)]
struct Year {
    /// By good: sold in measures and for how much, silver and all.
    sold: Vec<[f64; 2]>,
    /// Pounds that went from purse to purse, by reason, and those for goods.
    paid: BTreeMap<String, f64>,
    months: f64,
    people: f64,
    coin: f64,
    hours: BTreeMap<&'static str, f64>,
    /// Wages times hours, and hours, of all who are hired.
    wages: [f64; 2],
    /// The same by trade.
    trades: Vec<[f64; 2]>,
    silver: [f64; 5],
    given: f64,
    lost: f64,
    begun: [f64; 3],
    /// Pounds from whom to whom and for what.
    by_whom: BTreeMap<(String, String, String), f64>,
    /// By what they make, small shops and large works apart: how many stand and run, hands, hours of the masters themselves, and what they make in a month.
    works_of: BTreeMap<(String, &'static str), [f64; 5]>,
    /// What was told of works and firms, by the good and the reason: how often, and how large it was.
    ended: BTreeMap<(String, String, String), [f64; 2]>,
}

impl Year {
    fn tells(&mut self, world: &World, facts: &Catalogue, h: &board::Happening) {
        use board::What::*;
        if !matches!(h.what, WorksOpened | WorksGrew | WorksChanged | WorksSlack | WorksClosed | WorksSold | WorksReopened | FirmFounded | FirmFailed | BankFailed | BankShort | ProjectStopped | MineSunk | MineSpent) { return; }
        let works = h.of.iter().find_map(|t| if let board::Thing::Works(w) = t { world.board().works.get(*w) } else { None });
        let good = works.and_then(|w| w.makes.first()).and_then(|o| facts.recipes.get(o.recipe)).and_then(|r| r.makes.first()).map(|m| facts.goods[m.0].name.clone())
            .or_else(|| h.said.args.iter().chain(h.because.iter().flat_map(|b| &b.args)).find_map(|a| if let Arg::Good(g) = a { Some(facts.goods[*g].name.clone()) } else { None })).unwrap_or_default();
        let why = h.because.as_ref().map_or_else(|| format!("({})", h.said.word.0), |b| b.word.0.to_string());
        let row = self.ended.entry((format!("{:?}", h.what), good, why)).or_default();
        (row[0], row[1]) = (row[0] + 1.0, row[1] + h.weight as f64);
    }
}

/// One list of goods for a whole life: what was sold of each in a year, and what it cost.
struct List(Vec<[f64; 2]>);

impl List {
    fn read(what: &str, facts: &Catalogue) -> Result<List, String> {
        let (file, year) = what.rsplit_once(':').ok_or("--list takes FILE:YEAR")?;
        let text = std::fs::read_to_string(file).map_err(|e| format!("{file}: {e}"))?;
        let mut out = vec![[0.0; 2]; facts.goods.len()];
        for l in text.lines().skip(1) {
            let c: Vec<&str> = l.split(',').collect();
            if c.len() < 8 || c[0] != year || c[1] == "silver" || c[1] == "gold" { continue; }
            let (Some(good), Ok(sold), Ok(paid)) = (facts.good(c[1]), c[5].parse::<f64>(), c[6].parse::<f64>()) else { continue };
            if sold > 0.0 && paid > 0.0 { out[good.index()] = [sold, paid / sold]; }
        }
        if out.iter().all(|x| x[0] == 0.0) { return Err(format!("{file} has nothing of {year}")); }
        Ok(List(out))
    }
    /// What it costs in the market of these weeks, beside then. What nobody sells just now is left out on both sides.
    fn now(&self, world: &World, facts: &Catalogue) -> f64 {
        let board = world.board();
        let (mut then, mut now) = (0.0, 0.0);
        for (g, [many, each]) in self.0.iter().enumerate().filter(|x| x.1[0] > 0.0) {
            let (mut sold, mut paid) = (0.0, 0.0);
            for (town, _) in board.towns_alive().filter(|t| t.0.index() < board.wares.rows()) {
                let l = &board.wares[(town, facts.ware(Ware::Good(GoodId::new(g))))];
                if let Some(p) = l.going { sold += l.sold.to_f64().0; paid += l.sold.to_f64().0 * p.to_f64(); }
            }
            if sold > 0.0 { then += many * each; now += many * paid / sold; }
        }
        if then > 0.0 { now / then } else { 1.0 }
    }
}

/// Whoever holds prices by coin: he sees how far they are off, and remembers how much it has taken so far.
struct Holds { of: f64, sum: f64, weeks: f64 }

impl Holds {
    /// Half a year for what is lacking today, and two years for what has been lacking all along: prices follow coin by some months.
    fn week(&mut self, aim: f64, is: f64) -> f64 {
        let off = maths::ln(aim / is.max(1e-9)) / 26.0;
        self.of += off / 100.0;
        maths::exp(off + self.of)
    }
}

fn month(world: &World, facts: &Catalogue, y: &mut Year) {
    let (board, books) = (world.board(), world.books());
    y.sold.resize(facts.goods.len(), [0.0; 2]);
    y.trades.resize(facts.trades.len(), [0.0; 2]);
    y.months += 1.0;
    for (town, _) in board.towns_alive().filter(|t| t.0.index() < board.wares.rows()) {
        for good in facts.goods.ids() {
            let l = &board.wares[(town, facts.ware(Ware::Good(good)))];
            let sold = l.sold.to_f64().0;
            y.sold[good.index()][0] += sold;
            y.sold[good.index()][1] += sold * l.going.or(l.price).or(l.slow).map_or(0.0, Price::to_f64);
        }
    }
    for p in &board.paid {
        let why = match p.why { Why::Bought(w) => match facts.wares[w] { Ware::Good(_) => "goods".to_string(), other => format!("{other:?}").chars().take_while(|c| c.is_alphabetic()).collect::<String>().to_lowercase() }, other => format!("{other:?}").to_lowercase() };
        let who = |w: board::Who| format!("{w:?}").to_lowercase().replace(['(', ')'], " ").trim().to_string();
        *y.by_whom.entry((who(p.from), who(p.to), why.clone())).or_default() += p.coin.to_f64().0;
        *y.paid.entry(why).or_default() += p.coin.to_f64().0;
    }
    for (_, w) in board.works.iter().filter(|(_, w)| !matches!(w.state, WorksState::Gone | WorksState::Rising) && w.how_many > 0) {
        let good = w.makes.first().and_then(|o| facts.recipes.get(o.recipe)).and_then(|r| r.makes.first()).map_or("", |m| facts.goods[m.0].name.as_str());
        let how = if w.own.shops > 0.0 || w.own.sits > 0.0 { "shop" } else { "works" };
        let row = y.works_of.entry((good.to_string(), how)).or_default();
        for (sum, x) in row.iter_mut().zip([w.how_many as f64, if w.state == WorksState::Running { w.how_many as f64 } else { 0.0 }, w.hands as f64, w.own.sits as f64, w.makes.iter().map(|o| o.a_month.0 as f64).sum()]) { *sum += x; }
    }
    let mut people = 0.0;
    for (_, g) in board.groups_alive() {
        people += (g.women + g.men + g.children) as f64;
        *y.hours.entry("own ground").or_default() += g.own_hours as f64;
        *y.hours.entry("nothing to do").or_default() += g.spare_hours as f64;
    }
    y.people += people;
    y.coin += books.purses().map(|(_, p)| p.coin.to_f64()).sum::<f64>();
    for (id, d) in books.deals().filter(|(_, d)| d.ended.is_none()) {
        let Terms::Job { trade, hours_a_day, wage } = d.terms else { continue };
        let h = hours_a_day.to_f64();
        let w = h * (wage.to_f64() + board.in_corn(id) + board.at_table(id).0);
        for s in [&mut y.wages, &mut y.trades[trade.index()]] { s[0] += w; s[1] += h; }
        *y.hours.entry(match d.from { Party::Farms(_) => "hired on farms", Party::Works(_) | Party::Firm(_) => "hired in works", Party::Project(_) => "hired in building", Party::Council(_) | Party::State => "hired by councils, state", _ => "hired by others" }).or_default() += h;
    }
    for s in super::benches::seats(world) { *y.hours.entry("at benches").or_default() += s.worked / world::books::WORKING_DAYS as f64; }
    if let (Some((silver, _)), Some(seat)) = (board.treasury.mint, board.treasury.seat) {
        let l = &board.wares[(seat, facts.ware(Ware::Good(silver)))];
        let all: f64 = board.towns_alive().filter(|t| t.0.index() < board.wares.rows()).map(|t| board.wares[(t.0, facts.ware(Ware::Good(silver)))].stored.to_f64()).sum();
        for (sum, x) in y.silver.iter_mut().zip([l.sold.to_f64().0, l.offered.to_f64().0, l.lacking().to_f64().0, all, board.costs[(seat, silver)].cost.map_or(0.0, Price::to_f64)]) { *sum += x; }
    }
}

fn run(args: &mut super::args::Args) -> Result<(), String> {
    let setup = Setup::from(args)?;
    let to: i32 = args.number("to", 1760)?;
    let out = args.text("out")?.map(PathBuf::from);
    let state_at: Vec<i32> = args.numbers("state-at")?.unwrap_or_default().into_iter().map(|y| y as i32).collect();
    let keep_at: Vec<i32> = args.numbers("keep-at")?.unwrap_or_default().into_iter().map(|y| y as i32).collect();
    let a_head: Option<f64> = args.text("a-head")?.map(|t| t.parse().map_err(|_| format!("--a-head takes pounds, and not {t}"))).transpose()?;
    let at_once: f64 = args.number("at-once", 1.0)?;
    let times: f64 = args.number("times", 1.0)?;
    let into = args.text("into")?.unwrap_or_else(|| "purses".to_string());
    if !["purses", "heads", "state"].contains(&into.as_str()) { return Err(format!("--into {into}: there is purses, heads and state")); }
    let list = args.text("list")?;
    let hold: Option<f64> = args.text("hold")?.map(|t| t.parse().map_err(|_| format!("--hold takes a number, and not {t}"))).transpose()?;
    let every_year: f64 = args.number("every-year", 0.0)?;
    let edits = Edits::from(args)?;
    args.done()?;
    let mut world = begin(&setup)?;
    let facts = setup.facts.clone();
    let list = list.map(|l| List::read(&l, &facts)).transpose()?;
    if hold.is_some() && list.is_none() { return Err("--hold wants a --list".to_string()); }
    let mut holds = Holds { of: 0.0, sum: 0.0, weeks: 0.0 };
    let (mut made_how, mut payments, mut trades_of, mut ended) = (String::from("year,who,why,good,many,pounds_at_first\n"), String::from("year,from,to,why,pounds\n"), String::from("year,good,how,works,running,hands,own_hours,made_a_month\n"), String::from("year,what,good,because,told,weight\n"));
    let first = prices_of(&world, &setup)?;
    if let Some(out) = &out { std::fs::create_dir_all(out).map_err(|e| e.to_string())?; }
    super::streams::begin(&mut world);
    // Whoever digs it is paid in new coin, and nobody wears or eats it.
    let silver = world.board().treasury.mint.map(|m| m.0).or(facts.good("silver"));
    let families: Vec<String> = { let mut f: Vec<String> = facts.goods.iter().map(|(_, g)| g.family.clone()).collect(); f.sort(); f.dedup(); f };
    let family: Vec<usize> = facts.goods.iter().map(|(_, g)| families.iter().position(|f| *f == g.family).unwrap_or(0)).collect();
    let served: Vec<bool> = facts.goods.iter().map(|(_, g)| g.spoils_a_day > 0.5).collect();
    let (mut sheet, mut by_good) = (Sheet::default(), String::from("year,good,family,made,used_making,sold,pounds,at_home\n"));
    let heads = |w: &World| w.board().groups_alive().map(|(_, g)| (g.women + g.men + g.children) as f64).sum::<f64>();
    let coins = |w: &World| w.books().purses().map(|(_, p)| p.coin.to_f64()).sum::<f64>();
    let mut y = Year::default();
    let mut wants = a_head.filter(|x| *x > 0.0);
    let mut lacked_first: Option<f64> = None;
    let mut added = world.books().tally().coin_added.to_f64();
    let last = Day::of(to, Month(0), 1);
    let mut by_the_handful: Vec<String> = Vec::new();
    let mut alarm = super::dear::Alarm::default();
    let begun = crate::pace::now();
    let mut begins = true;
    let mut counts = super::counted::Counts::begin(&world, out.as_ref().map(|o| o.join(game::vitals::FILE)));
    while world.today() + 1 < last {
        let day = world.today() + 1;
        let mut due = edits.on(day, &world);
        if times != 1.0 && begins {
            let mut has: BTreeMap<Party, f64> = BTreeMap::new();
            // Of a purse only metal can be made more or less: a note is somebody's promise.
            for (id, p) in world.books().purses() { *has.entry(p.owner).or_default() += world.books().metal(id).to_f64() * (times - 1.0); }
            due.extend(has.into_iter().filter(|x| x.1.abs() >= 0.0001).map(|(to, x)| Edit { day, what: EditWhat::GiveCoin { to, coin: Coin::from_f64(x) }, off: false }));
        }
        begins = false;
        if a_head.is_some() && day.date().day == 1 {
            let (people, coin) = (heads(&world), coins(&world));
            let aim = *wants.get_or_insert(coin / people.max(1.0));
            let lacks = (aim * people - coin).max(0.0);
            // A gap that is there from the first day is filled little by little; what is lacking since people became more, at once.
            let gap = lacked_first.get_or_insert(lacks);
            let lets = lacks - *gap * (1.0 - 1.0 / at_once.max(1.0)).max(0.0);
            *gap = (*gap - *gap / at_once.max(1.0)).max(0.0);
            if lets > 1.0 { y.given += lets; due.extend(given(&world, &into, lets).into_iter().map(|what| Edit { day, what, off: false })); }
        }
        if day.0.rem_euclid(7) == 0 {
            let is = list.as_ref().map(|l| l.now(&world, &facts));
            if let Some(is) = is { holds.sum += is; holds.weeks += 1.0; }
            let mut times = maths::exp(maths::ln(1.0 + every_year / 100.0) * 7.0 / 365.25);
            if let (Some(aim), Some(is)) = (hold, is) { times *= holds.week(aim, is); }
            if times != 1.0 { y.given += world.every_purse(times).to_f64(); }
        }
        let done = world.day(&due).map_err(|why| why_stopped(&why, &setup, world.board()))?;
        y.lost += world.let_go().iter().map(|l| l.1.to_f64()).sum::<f64>();
        for h in &done.happenings {
            match h.what { board::What::FirmFounded => y.begun[0] += 1.0, board::What::WorksOpened => y.begun[1] += 1.0, board::What::FirmFailed => y.begun[2] += 1.0, _ => {} }
        }
        for h in &done.happenings { y.tells(&world, &facts, h); }
        if done.month_end { month(&world, &facts, &mut y); alarm.month(&world, &facts, &first); }
        counts.evening(&world, done.happenings);
        if !day.is_year_end() { continue; }

        // ---- the year is over
        let y = std::mem::take(&mut y);
        let (people, months) = (y.people / y.months.max(1.0), y.months.max(1.0));
        let goods = facts.goods.len();
        // By good: made, used up in making, used at home.
        let mut sums = vec![[0.0f64; 3]; goods];
        let mut value: BTreeMap<&'static str, f64> = BTreeMap::new();
        let (mut built, mut spoiled, mut struck) = (0.0, 0.0, 0.0);
        for ((who, why, good), n) in world.sums() {
            let g = good.index();
            if n != 0.0 { let _ = writeln!(made_how, "{},{who},{why},{},{n:.6},{:.4}", day.year(), facts.goods[good].name.replace(',', ";"), n * first[g]); }
            if Some(good) == silver && why == "usedup" && who == "state" { continue; }
            let worth = n * first[g];
            let home = who == "people" && !why.starts_with("made");
            if Some(good) == silver { struck += if n > 0.0 { n } else { 0.0 }; }
            if why == "spoiled" { spoiled -= worth; continue; }
            if n > 0.0 {
                sums[g][0] += n;
                if served[g] { sums[g][2] += n; }
                if Some(good) != silver { *value.entry(sector(who, &why)).or_default() += worth; }
            } else if home { sums[g][2] -= n; }
            else if why == "built" || who == "projects" { built -= worth; sums[g][1] -= n; }
            else { sums[g][1] -= n; *value.entry(sector(who, &why)).or_default() += worth; }
        }
        for ((from, to, why), c) in &y.by_whom { let _ = writeln!(payments, "{},{from},{to},{why},{c:.2}", day.year()); }
        for ((good, how), v) in &y.works_of { let m = y.months.max(1.0); let _ = writeln!(trades_of, "{},{good},{how},{:.3},{:.3},{:.3},{:.3},{:.6}", day.year(), v[0] / m, v[1] / m, v[2] / m, v[3] / m, v[4] / m); }
        for ((what, good, why), v) in &y.ended { let _ = writeln!(ended, "{},{what},{good},{why},{},{:.3}", day.year(), v[0], v[1]); }
        for (g, good) in facts.goods.iter() {
            let i = g.index();
            if sums[i] != [0.0; 3] || y.sold[i][0] > 0.0 { let _ = writeln!(by_good, "{},{},{},{:.6},{:.6},{:.6},{:.4},{:.6}", day.year(), good.name, good.family, sums[i][0], sums[i][1], y.sold[i][0], y.sold[i][1], sums[i][2]); }
        }
        let mut row = Vec::new();
        let (board, books) = (world.board(), world.books());
        let mut put = |name: &str, x: f64| sheet.put(&mut row, name, x);
        put("people", people);
        let all: f64 = value.values().sum();
        put("made a head", all / people);
        for s in ["land", "pits", "benches", "works", "others"] { put(&format!("  by {s}"), value.get(s).copied().unwrap_or(0.0) / people); }
        let mut home = vec![0.0; families.len()];
        for i in 0..goods { home[family[i]] += sums[i][2] * first[i]; }
        put("homes used a head", home.iter().sum::<f64>() / people);
        for (n, f) in families.iter().enumerate() { if ["food", "cloth", "wood", "fuel", "house", "service", "message", "metal"].contains(&f.as_str()) { put(&format!("  {f}"), home[n] / people); } }
        put("went into building a head", built / people);
        put("spoiled a head", spoiled / people);
        let hours: f64 = y.hours.iter().filter(|h| *h.0 != "nothing to do").map(|h| h.1).sum::<f64>() / months;
        put("hours a day and head", hours / people);
        for h in ["own ground", "at benches", "hired on farms", "hired in works", "hired in building", "hired by councils, state", "hired by others", "nothing to do"] { put(&format!("  {h}"), y.hours.get(h).copied().unwrap_or(0.0) / months / people); }
        put("made in 1000 hours", 1000.0 * all / (hours * 313.0).max(1.0));
        // ---- coin
        let coin = y.coin / months;
        put("coin and notes", coin);
        put("coin a head", coin / people);
        let now_added = books.tally().coin_added.to_f64();
        put("coin added in the year", now_added - added);
        put("  of it out of nothing", y.given);
        added = now_added;
        put("notes out", board.banks.iter().filter(|(_, b)| b.gone.is_none()).map(|(_, b)| b.notes.to_f64()).sum());
        put("savers' coin in banks", board.banks.iter().filter(|(_, b)| b.gone.is_none()).map(|(_, b)| b.owes_savers.to_f64()).sum());
        for (n, name) in ["silver (or gold) sold at the seat, t a month", "  offered there", "  asked in vain there", "  lies in all stores, t", "  costs there, pounds a t"].iter().enumerate() { put(name, y.silver[n] / months); }
        put("  made anywhere, t in the year", struck);
        let real: f64 = ["goods", "hours", "wages", "rent", "ground", "room", "tax", "relief", "pension", "publicpay", "freight", "toll", "share", "ontrust", "interest"].iter().filter_map(|w| y.paid.get(*w)).sum();
        put("paid in the year for goods, work, rent", real);
        put("  times all coin", real / coin.max(1.0));
        for w in ["goods", "ontrust", "wages", "rent", "tax", "share", "interest", "lent", "repaid", "saved", "founded"] { put(&format!("  {w}"), y.paid.get(w).copied().unwrap_or(0.0)); }
        // What is sold by the handful at a hundred times and more of what it cost at first: a price that says nothing of a cartload.
        let mut ran_off: Vec<(f64, usize)> = (0..goods).filter(|i| first[*i] > 0.0 && y.sold[*i][1] > 100.0 * first[*i] * y.sold[*i][0]).map(|i| (y.sold[i][1], i)).collect();
        ran_off.sort_by(|a, b| b.0.total_cmp(&a.0));
        let for_goods: f64 = y.sold.iter().map(|s| s[1]).sum();
        put("for goods at 100 times the first price, %", 100.0 * ran_off.iter().map(|r| r.0).sum::<f64>() / for_goods.max(1e-9));
        if !ran_off.is_empty() { by_the_handful.push(format!("  {}  {}", day.year(), ran_off.iter().take(4).map(|(paid, i)| format!("{}: {:.3} for {paid:.0} pounds, {:.0} times", facts.goods[GoodId::new(*i)].name, y.sold[*i][0], paid / y.sold[*i][0].max(1e-12) / first[*i])).collect::<Vec<_>>().join("; "))); }
        // ---- prices beside the first day's, each kind by what of it was sold in this year
        let index = |pick: &dyn Fn(usize) -> bool| { let (a, b) = (0..goods).filter(|i| pick(*i) && first[*i] > 0.0 && Some(GoodId::new(*i)) != silver).fold((0.0, 0.0), |s, i| (s.0 + y.sold[i][1], s.1 + y.sold[i][0] * first[i])); a / b.max(1e-9) };
        put("prices of what was sold", index(&|_| true));
        if list.is_some() { put("prices by the one list", holds.sum / f64::max(holds.weeks, 1.0)); }
        (holds.sum, holds.weeks) = (0.0, 0.0);
        for (n, f) in families.iter().enumerate() { if ["food", "cloth", "wood", "fuel", "house", "service", "stone", "metal"].contains(&f.as_str()) { put(&format!("  {f} price"), index(&|i| family[i] == n)); } }
        put("wage, pounds in 1000 hours", 1000.0 * y.wages[0] / y.wages[1].max(1e-9));
        for t in ["farmhand", "labourer", "mason", "weaver", "teacher"] { if let Some((id, _)) = facts.trades.iter().find(|(_, x)| x.name == t) { let s = y.trades[id.index()]; put(&format!("  {t}"), 1000.0 * s[0] / s[1].max(1e-9)); } }
        put("dearer a year, as reckoned, in 100", 100.0 * board.dearer as f64);
        // ---- whose the coin is
        let mut lies = [0.0; WHOSE.len()];
        let yards = world.yards_wait();
        let menders: Vec<PurseId> = yards.iter().filter_map(|y| y.1).collect();
        for (id, p) in books.purses() { lies[whose(&world, &menders, id, p.owner)] += p.coin.to_f64(); }
        for (n, name) in WHOSE.iter().enumerate() { put(&format!("coin of {name}"), lies[n]); }
        // What of it nobody has touched for a year, and what lies at banks beside it, by the count that the page of money shows.
        for w in board::Whose::ALL { put(&format!("not gone out for a year: {}", w.name()), board.lies[w].still.to_f64()); }
        put("  that lies stuck, % of all coin", 100.0 * board.lies.stuck() / board.lies.all().max(1e-9));
        for w in board::Whose::ALL { if !matches!(w, board::Whose::Banks | board::Whose::Nobody) { put(&format!("at a bank: {}", w.name()), board.lies[w].at_bank.to_f64()); } }
        put("menders: stuff still to buy for orders", yards.iter().map(|y| y.2).sum());
        put("  paid to them in a year", yards.iter().map(|y| y.3).sum());
        let (mut stakes, mut bare, mut over) = (0.0, 0.0, 0.0);
        for (_, g) in board.groups_alive() {
            let n = (g.women + g.men + g.children) as f64;
            let earns = g.income.iter().map(|x| x.at_least_none().to_f64().0).sum::<f64>() * n;
            stakes += g.stakes as f64;
            if g.coin.to_f64() < earns / 12.0 { bare += n; }
            over += (g.coin.to_f64() - earns / 2.0).max(0.0);
        }
        put("families with less than a month's income, %", 100.0 * bare / heads(&world).max(1.0));
        put("families' coin beyond half a year's income", over);
        put("  that they would put into something", stakes);
        // ---- what is owed
        let (mut owed, mut rate, mut left, mut due_a_year, mut trust, mut late, mut leases, mut dues) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
        let mut old = 0.0;
        // Pounds a year, rooms or sites or hectares, and pounds behind.
        let mut by = [[0.0f64; 3]; 3];
        for (_, d) in books.deals().filter(|(_, d)| d.ended.is_none()) {
            match &d.terms {
                Terms::Loan { owed: o, rate: r, .. } => {
                    let o = o.to_f64();
                    (owed, rate) = (owed + o, rate + o * r.to_f64());
                    left += o * d.until.map_or(0.0, |u| u.years_since(day).max(0.0));
                    if day.years_since(d.since) > 5.0 { old += o; }
                    due_a_year += d.a_year().0;
                }
                Terms::Trust { owed, .. } => { trust += owed.to_f64(); if d.until.is_some_and(|u| u < day) { late += owed.to_f64(); } }
                Terms::Lease { what, .. } => {
                    leases += d.a_year().0;
                    let (n, many) = match what { world::books::Leased::Rooms { rooms, .. } => (0, *rooms as f64), world::books::Leased::Site(_) => (1, 1.0), world::books::Leased::Farm { m2, .. } => (2, *m2 as f64 / 1e4) };
                    (by[n][0], by[n][1], by[n][2]) = (by[n][0] + d.a_year().0, by[n][1] + many, by[n][2] + d.behind.to_f64());
                }
                Terms::Dues { .. } => dues += d.a_year().0,
                _ => {}
            }
        }
        put("owed on loans", owed);
        put("  rate in 100", 100.0 * rate / owed.max(1e-9));
        put("  years to run", left / owed.max(1e-9));
        put("  older than five years", old);
        put("  to be paid in a year", due_a_year);
        put("given up for lost in the year", y.lost);
        put("owed for goods on trust", trust);
        put("  past its day", late);
        put("leases agreed, a year", leases);
        for (name, b) in ["rooms let", "sites let", "hectares let"].iter().zip(by) {
            put(&format!("  {name}"), b[1]);
            put(&format!("  {name}: pounds a year each"), b[0] / b[1].max(1e-9));
            put(&format!("  {name}: pounds behind"), b[2]);
        }
        put("dues agreed, a year", dues);
        // ---- works and plans
        let (mut stand, mut run_) = (0.0, 0.0);
        for (_, w) in board.works.iter() {
            if !matches!(w.state, WorksState::Rising | WorksState::Derelict | WorksState::Gone | WorksState::Homes) { stand += w.how_many.max(1) as f64; }
            if w.state == WorksState::Running { run_ += w.how_many.max(1) as f64; }
        }
        for (n, name) in ["firms founded in the year", "works opened", "firms failed"].iter().enumerate() { put(name, y.begun[n]); }
        put("works that stand", stand);
        put("  that run", run_);
        let (mut rising, mut stopped, mut bills) = (0.0, 0.0, 0.0);
        for (_, p) in board.projects_alive() { bills += p.bill.to_f64(); match p.state { ProjectState::Rising => rising += 1.0, ProjectState::Stopped => stopped += 1.0, _ => {} } }
        put("plans that rise", rising);
        put("  that stand still", stopped);
        put("  bills of all", bills);
        put("chest of the state", board.treasury.coin.to_f64());
        let living = board.living.iter().map(|(t, l)| (board.towns.get(t).map_or(0.0, |t| t.everybody() as f64), l.real_wage as f64, l.lives_to as f64, l.hungry as f64)).fold((0.0, 0.0, 0.0, 0.0), |s, l| (s.0 + l.0, s.1 + l.0 * l.1, s.2 + l.0 * l.2, s.3 + l.3));
        let homes = board.groups_alive().fold((0.0, 0.0), |s, (_, g)| (s.0 + g.rooms as f64, s.1 + g.roofless as f64));
        put("rooms a head", homes.0 / heads(&world).max(1.0));
        put("without a roof", homes.1);
        // Houses in streets and lanes, and how far gone they are for want of mending: 1000 is a roof that has come down.
        let houses = world.land().streets.iter().filter(|(_, s)| s.gone.is_none()).flat_map(|(_, s)| &s.houses).fold((0.0, 0.0), |s, h| (s.0 + h.count as f64, s.1 + h.count as f64 * h.worn[0] as f64));
        put("houses in streets and lanes", houses.0);
        put("  how far gone, of 1000", houses.1 / f64::max(houses.0, 1.0));
        // Those that somebody has to mend: no river and no path.
        let ways = world.ways().links.iter().filter(|(_, l)| l.closed.is_none() && l.water.is_none() && l.owner != Party::Nobody).fold((0.0, 0.0), |s, (_, l)| (s.0 + l.length_m as f64, s.1 + l.length_m as f64 * l.sound as f64));
        put("roads and other ways, km", ways.0 / 1000.0);
        put("  how sound, of 1000", 1000.0 * ways.1 / f64::max(ways.0, 1.0));
        put("real wage", living.1 / f64::max(living.0, 1.0));
        put("lives to", living.2 / f64::max(living.0, 1.0));
        put("hungry", living.3);
        eprintln!("{} {:.0} s: {:.0} people, a head makes {:.3} and uses {:.3}; {:.0} pounds of coin, prices {:.3}", written(day), begun.elapsed().as_secs_f64(), people, all / people, home.iter().sum::<f64>() / people, coin, index(&|_| true));
        eprintln!("{}", super::dear::line(&world, &facts, &first));
        sheet.rows.push((day, row));
        if let Some(out) = &out {
            std::fs::write(out.join("years.csv"), sheet.write()).and_then(|_| std::fs::write(out.join("goods.csv"), &by_good)).and_then(|_| std::fs::write(out.join("ways.csv"), &made_how)).and_then(|_| std::fs::write(out.join("paid.csv"), &payments)).and_then(|_| std::fs::write(out.join("works.csv"), &trades_of)).and_then(|_| std::fs::write(out.join("ended.csv"), &ended)).map_err(|e| e.to_string())?;
            if state_at.contains(&(day.year() + 1)) { super::opened::state(&world, &out.join(format!("state-{}", day.year() + 1)))?; }
            if keep_at.contains(&(day.year() + 1)) { put_away(&world, &first, &out.join(format!("{}.world", day.year() + 1)))?; }
        }
    }
    sheet.print();
    counts.end();
    let mad = alarm.since(&world, &facts, 12);
    println!("\nStood in a town for a year and longer at more than {:.0} times its cost, with hardly any of it sold: {}", super::dear::MAD, if mad.is_empty() { "nothing".to_string() } else { mad.join("; ") });
    if !by_the_handful.is_empty() { println!("\nWhat was sold at a hundred times the first day's price and more: measures in the year, and for how much\n{}", by_the_handful.join("\n")); }
    let mut let_: BTreeMap<(&str, i32), [f64; 4]> = BTreeMap::new();
    let today = world.today();
    for (_, d) in world.books().deals().filter(|(_, d)| d.ended.is_none()) {
        let (what, many) = match &d.terms {
            Terms::Lease { what: world::books::Leased::Rooms { rooms, .. }, .. } => ("rooms", *rooms as f64),
            Terms::Lease { what: world::books::Leased::Site(_), .. } => ("sites", 1.0),
            Terms::Lease { what: world::books::Leased::Farm { m2, .. }, .. } => ("hectares", *m2 as f64 / 1e4),
            Terms::Loan { owed, .. } => ("loans, pounds", owed.to_f64()),
            Terms::Job { hours_a_day, .. } => ("hours a day", hours_a_day.to_f64()),
            _ => continue,
        };
        let row = let_.entry((what, d.since.year() / 5 * 5)).or_default();
        for (sum, x) in row.iter_mut().zip([many, d.a_year().0, d.behind.to_f64(), many * d.until.map_or(0.0, |u| u.years_since(today))]) { *sum += x; }
    }
    println!("\nWhat is let, lent and hired, by the five years in which it was agreed: how much, pounds a year for one, pounds behind, years to run");
    for ((what, since), r) in &let_ { println!("  {what:<16}{since:>6}{:>12.0}{:>10.4}{:>10.0}{:>8.1}", r[0], r[1] / r[0].max(1e-9), r[2], r[3] / r[0].max(1e-9)); }
    let mut dear: Vec<(f64, f64, f64, TownId, TractId, Party, Day, i32)> = world.books().deals().filter(|(_, d)| d.ended.is_none()).filter_map(|(_, d)| match (&d.terms, d.from) {
        (Terms::Lease { what: world::books::Leased::Farm { tract, m2 }, .. }, Party::Farms(town)) => Some((d.a_year().0 / (*m2 as f64 / 1e4).max(1e-9), *m2 as f64 / 1e4, d.behind.to_f64(), town, *tract, d.to, d.since, d.missed as i32)),
        _ => None,
    }).collect();
    dear.sort_by(|a, b| (b.0 * b.1).total_cmp(&(a.0 * a.1)));
    println!("\nThe dearest leases of fields: pounds a year and hectare, hectares, pounds behind, town, tract, whose, since, times missed; and what that town reckons a hectare of it to be worth, crops, harvest, soil");
    for r in dear.iter().take(24) {
        let t = world.board().tracts.get(r.4);
        println!("  {:>12.4}{:>10.1}{:>12.0}  {:<16}{:>6} {:<18}{}  {:>4}   {:?}", r.0, r.1, r.2, world.board().towns.get(r.3).map_or("", |t| t.name.as_str()), r.4.0, format!("{:?}", r.5), written(r.6), r.7, t.map(|t| (t.rent, t.rent_parts, t.own, t.field_ha, t.harvest, t.hands)));
    }
    let mut town: BTreeMap<TownId, [f64; 4]> = BTreeMap::new();
    for r in &dear { let x = town.entry(r.3).or_default(); for (s, y) in x.iter_mut().zip([r.1, r.0 * r.1, r.2, 1.0]) { *s += y; } }
    for (t, l) in world.board().towns_alive() {
        let thinks: BTreeMap<String, f64> = world.thinks(Party::Farms(t)).into_iter().collect();
        println!("  farms of {:<16}{}", l.name, ["rent", "left_a_year", "land_rent", "land_years", "farmed_ha", "outlay", "wage", "lacks_beasts", "backlog"].iter().map(|n| format!(" {n} {:.4}", thinks.get(*n).copied().unwrap_or(f64::NAN))).collect::<String>());
    }
    println!("By town: hectares let, pounds a year for one, pounds behind, leases, coin of the farms, hectares farmed, and how many times those are let");
    for (t, x) in town {
        // More than once: the same field is let twice, or one that has gone to another market is still paid for.
        let farmed = world.thinks(Party::Farms(t)).into_iter().find(|n| n.0 == "farmed_ha").map_or(0.0, |n| n.1);
        println!("  {:<18}{:>10.0}{:>12.4}{:>12.0}{:>8.0}{:>10.0}{:>10.0}{:>7.2}", world.board().towns.get(t).map_or("", |t| t.name.as_str()), x[0], x[1] / x[0].max(1e-9), x[2], x[3], world.books().purses_of(Party::Farms(t)).iter().map(|p| world.books().coin(*p).to_f64()).sum::<f64>(), farmed, x[0] / farmed.max(1e-9));
    }
    let mut stands: BTreeMap<String, [f64; 3]> = BTreeMap::new();
    for (_, p) in world.books().purses() {
        let how = match p.owner {
            Party::Works(w) => world.board().works.get(w).map_or("works that are no more".to_string(), |w| format!("works, {}", format!("{:?}", w.state).to_lowercase())),
            Party::Firm(f) => world.board().firms.get(f).map_or("firms that are no more".to_string(), |f| if f.gone.is_some() { "firms that are gone".to_string() } else if f.works.is_empty() { "firms without a works".to_string() } else { "firms with works".to_string() }),
            Party::Merchant(_) => "merchants".to_string(),
            _ => continue,
        };
        let row = stands.entry(how).or_default();
        let x = p.coin.to_f64();
        for (sum, x) in row.iter_mut().zip([1.0, x, if x >= 100.0 { x } else { 0.0 }]) { *sum += x; }
    }
    println!("\nCoin of those in trade, by how they stand: purses, pounds in them, and in those that hold a hundred and more");
    for (how, r) in &stands { println!("  {how:<28}{:>8.0}{:>10.0}{:>10.0}", r[0], r[1], r[2]); }
    let lies = &world.board().lies;
    println!("\nWhose all the coin is, by the count of the last week: pounds, in 100 of all, in how many purses, what of it has not gone out for a year, and what they have at banks beside it");
    for w in board::Whose::ALL {
        let l = lies[w];
        println!("  {:<62}{:>10.0}{:>6.1}{:>8}{:>10.0}{:>10.0}{}", in_words(w), l.coin.to_f64(), 100.0 * l.coin.to_f64() / lies.all().max(1e-9), l.purses, l.still.to_f64(), l.at_bank.to_f64(), if w.may_lie() { "   (may lie there)" } else { "" });
    }
    println!("  stuck: {:.0} pounds, {:.1} in 100 of all coin", lies.stuck(), 100.0 * lies.stuck() / lies.all().max(1e-9));
    let mut fullest: Vec<(f64, f64, PurseId, Party, TownId)> = world.books().purses().filter(|(_, p)| !p.closed && !world::purses::whose(world.board(), p.owner).may_lie()).map(|(id, p)| (world.books().lay_still(id, world::books::A_YEAR).to_f64(), p.coin.to_f64(), id, p.owner, p.home)).filter(|x| x.0 >= 1.0).collect();
    fullest.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.2.cmp(&b.2)));
    println!("The purses in which most lies still: pounds that have not gone out for a year, pounds in all, whose, where, and what he reckons with");
    for (still, coin, _, who, town) in fullest.iter().take(16) {
        let thinks: String = world.thinks(*who).iter().filter(|t| t.1 != 0.0).take(40).map(|(n, x)| if x.abs() < 10.0 { format!(" {n} {x:.3}") } else { format!(" {n} {x:.0}") }).collect();
        println!("  {still:>9.0}{coin:>10.0}  {:<20} {:<16}{}", format!("{who:?}"), world.board().towns.get(*town).map_or("", |t| t.name.as_str()), thinks);
    }
    println!("\nThe banks that are open, with what they reckon with: a loan has to bring at least so much (at_least) to be better than none, and nobody lets it ask more than the law");
    for (id, b) in world.board().banks.iter().filter(|(_, b)| b.serves()) {
        println!("  {:<18}{}", world.board().towns.get(b.town).map_or("", |t| t.name.as_str()), world.thinks(Party::Bank(id)).iter().map(|(n, x)| if x.abs() < 10.0 { format!(" {n} {x:.4}") } else { format!(" {n} {x:.0}") }).collect::<String>());
        for kind in Ware::LOANS {
            let w = &world.board().wares[(b.town, facts.ware(Ware::Loan(kind)))];
            println!("     {:<15}in a month lent {:.0}, offered {:.0}, asked for in vain at that rate {:.0} and at the old one {:.0}; at {:.4}", format!("{kind:?}").to_lowercase(), w.sold.to_f64(), w.offered.to_f64(), w.unmet.to_f64(), w.short.to_f64(), w.going.or(w.slow).map_or(f64::NAN, Price::to_f64));
        }
    }
    println!("\nThe menders' yards: pounds in the purse, for stuff still to be bought for what they were paid for, paid to them in a year, and what they wait for most; and of all that wanted mending in that year, in 100, what was done, and what was not for want of goods, of hands and of coin");
    for ((town, purse, needs, a_year, waits), (_, [done, goods, hands, coin])) in world.yards_wait().into_iter().zip(world.yards_done()) {
        println!("  {:<18}{:>10.0}{:>10.0}{:>10.0}  {:<20}{:>5.0}{:>5.0}{:>5.0}{:>5.0}", world.board().towns.get(town).map_or("", |t| t.name.as_str()), purse.map_or(0.0, |p| world.books().coin(p).to_f64()), needs, a_year, waits.map_or("", |g| facts.goods[g].name.as_str()), 100.0 * done, 100.0 * goods, 100.0 * hands, 100.0 * coin);
    }
    Ok(())
}

/// Whose a purse is, for somebody who has never seen the code.
pub(crate) fn in_words(w: board::Whose) -> &'static str {
    use board::Whose::*;
    match w {
        Families => "families, in a drawer at home",
        Shops => "small shops, whose masters work in them",
        Works => "works with hired hands, and the firms that own them",
        Merchants => "merchants and carriers",
        Farms => "the great farms of each town",
        Banks => "banks, in the till",
        Sites => "building sites: houses, works and ways that are not finished",
        Menders => "masons and carpenters who mend roofs, halls and bridges",
        Lines => "companies that own railways, canals and turnpikes",
        Councils => "councils of the towns",
        State => "the government",
        Nobody => "nobody: families that died out, houses that were wound up",
    }
}

/// By whom, and off what: the ground, a pit, a bench at home, a works.
fn sector(who: &str, why: &str) -> &'static str {
    match (who, why) {
        (_, "dug") => "pits",
        (_, "grown") | ("farms", _) => "land",
        ("people", _) => "benches",
        ("works" | "firms", _) => "works",
        _ => "others",
    }
}

/// Coin out of nothing, for a trial.
fn given(world: &World, into: &str, lacks: f64) -> Vec<EditWhat> {
    match into {
        "state" => vec![EditWhat::GiveCoin { to: Party::State, coin: Coin::from_f64(lacks) }],
        "heads" => {
            let towns: Vec<(TownId, f64)> = world.board().towns_alive().map(|(t, l)| (t, l.everybody() as f64)).collect();
            let all: f64 = towns.iter().map(|t| t.1).sum();
            towns.into_iter().map(|(town, n)| EditWhat::GiveTown { town, coin: Coin::from_f64(lacks * n / all.max(1.0)) }).collect()
        }
        _ => {
            let mut has: BTreeMap<Party, f64> = BTreeMap::new();
            for (_, p) in world.books().purses() { *has.entry(p.owner).or_default() += p.coin.to_f64(); }
            let all: f64 = has.values().sum();
            has.into_iter().map(|(to, x)| (to, lacks * x / all.max(1e-9))).filter(|x| x.1 >= 0.0001).map(|(to, x)| EditWhat::GiveCoin { to, coin: Coin::from_f64(x) }).collect()
        }
    }
}
