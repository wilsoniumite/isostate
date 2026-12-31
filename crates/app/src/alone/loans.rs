//! What a loan costs, month by month and town by town, beside what was lost on such loans and what was
//! begun: does interest fall in calm years and rise after a crash (design pages 11 and 23)?

use super::Command;
use super::args::Args;
use super::run::{begin, why_stopped};
use super::setup::{Setup, setup_help};
use base::*;
use board::{ProjectState, ProjectWhat, What, Who, WorksState};
use facts::LoanKind;
use std::collections::BTreeMap;
use std::fmt::Write;
use world::World;
use world::books::{Deal, Terms, Why};

pub(crate) const LOANS: Command = Command {
    name: "loans",
    short: "what loans cost and what was lost on them, month by month, and what was founded",
    help: concat!(
        "
iso-run loans: lives some years and writes a sheet with a row for each town and month, and one for
the whole region (its town is called \"all\"): what is owed on loans to banks and to neighbours, what
was newly lent and at what rate, and what was given up for lost, each for safe loans and for ventures;
and beside it the coin that people put into works, banks and lines, how many works opened and closed,
the bills of all plants that were begun, how much banks lend on a thing beside the usual, and what families reckon to lose of a pound in a year, the mean by
the coin they have. For a graph of interest beside losses.

  iso-run loans --number 7 --quick --cut 120,160 --years 10 --luck 2 --out loans_2.csv

  --years N           lives so many (default 10)
  --families N        at the end: the families with most coin out with others, how patient and how bold
                      they are, and what they have learnt to fear; and all families together
  --out FILE          the sheet (default: printed)
",
        setup_help!()
    ),
    run,
};

/// Safe loans first, ventures second; and of each what banks lent, and what neighbours did.
type ByLender = [[f64; 2]; 2];

/// What happened in one town in one month.
#[derive(Clone, Default)]
struct Sums {
    owed: ByLender,
    /// Newly lent, and that times its rate.
    new: ByLender,
    rated: ByLender,
    lost: ByLender,
    opened: u32,
    closed: u32,
    failed: u32,
    begun: u32,
    bills: f64,
}

impl Sums {
    fn add(&mut self, o: &Sums) {
        for k in 0..2 { for l in 0..2 {
            self.owed[k][l] += o.owed[k][l];
            self.new[k][l] += o.new[k][l];
            self.rated[k][l] += o.rated[k][l];
            self.lost[k][l] += o.lost[k][l];
        } }
        self.opened += o.opened;
        self.closed += o.closed;
        self.failed += o.failed;
        self.begun += o.begun;
        self.bills += o.bills;
    }
}

/// Of a loan: where the lender is at home, its kind, who lent it, what is owed, and its rate.
fn loan(world: &World, d: &Deal) -> Option<(TownId, usize, usize, f64, f64)> {
    let Terms::Loan { kind, owed, rate, .. } = d.terms else { return None };
    let kind = if kind == LoanKind::Safe { 0 } else { 1 };
    let town = world.books().get_purse(d.to_purse)?.home;
    Some((town, kind, if matches!(d.to, Party::Bank(_)) { 0 } else { 1 }, owed.to_f64(), rate.to_f64()))
}

/// Loans that stood when it was last looked: whose place in the books is given to another tells by its key.
type Stood = BTreeMap<DealId, Key>;

fn run(args: &mut Args) -> Result<(), String> {
    let setup = Setup::from(args)?;
    let years: i32 = args.number("years", 10)?;
    let out = args.text("out")?;
    let many: usize = args.number("families", 0)?;
    args.done()?;
    let mut world = begin(&setup)?;
    world.listen(Some(world::Ear::default()));

    let mut sheet = String::from("year,month,town,people");
    for kind in ["safe", "venture"] {
        for by in ["bank", "people"] { for what in ["owed", "new", "rate", "lost"] { let _ = write!(sheet, ",{kind}_{by}_{what}"); } }
        let _ = write!(sheet, ",{kind}_asked,{kind}_lends");
    }
    sheet.push_str(",opened,closed,failed,begun,bills,staked,own_building,given_back,dividends,called,hands,fears_safe,fears_venture,fears_share\n");

    let mut stood = Stood::new();
    let mut works: Vec<(WorksState, u32)> = Vec::new();
    let mut plans = world.board().projects.len();
    let mut failed: Vec<TownId> = Vec::new();
    let mut lost: BTreeMap<TownId, ByLender> = BTreeMap::new();
    let last = world.today() + years * calendar::DAYS_IN_YEAR;
    while world.today() < last {
        let paper = world.day(&[]).map_err(|why| why_stopped(&why, &setup, world.board()))?;
        for h in paper.happenings.iter().filter(|h| h.what == What::FirmFailed) {
            if let Some(board::Thing::Town(t)) = h.of.iter().find(|t| matches!(t, board::Thing::Town(_))) { failed.push(*t); }
        }
        // Given up for lost while the borrower goes on.
        for (id, coin) in world.let_go() {
            let Some((town, kind, by, ..)) = world.books().get_deal(id).and_then(|d| loan(&world, d)) else { continue };
            lost.entry(town).or_default()[kind][by] += coin.to_f64();
        }
        // And what was still owed when it ended.
        let day = world.today();
        if day.0 % 7 != 0 && !paper.month_end { continue; }
        for (id, key) in &stood {
            let Some(d) = world.books().get_deal(*id).filter(|d| d.key == *key && d.ended.is_some()) else { continue };
            if let Some((town, kind, by, owed, _)) = loan(&world, d) { lost.entry(town).or_default()[kind][by] += owed; }
        }
        stood = world.books().deals().filter(|(_, d)| matches!(d.terms, Terms::Loan { .. })).map(|(id, d)| (id, d.key)).collect();
        if !paper.month_end { continue; }

        let board = world.board();
        let mut rows: Vec<Sums> = vec![Sums::default(); board.towns.len()];
        let first = day - (day.date().day as i32 - 1);
        for (_, d) in world.books().deals() {
            let Some((town, kind, by, owed, rate)) = loan(&world, d) else { continue };
            let row = &mut rows[town.index()];
            row.owed[kind][by] += owed;
            if d.since >= first && let Terms::Loan { lent, .. } = d.terms {
                row.new[kind][by] += lent.to_f64();
                row.rated[kind][by] += lent.to_f64() * rate;
            }
        }
        for (town, sums) in std::mem::take(&mut lost) { rows[town.index()].lost = sums; }
        for town in failed.drain(..) { rows[town.index()].failed += 1; }
        for (id, w) in board.works.iter() {
            let was = works.get(id.index()).copied().unwrap_or((WorksState::Rising, 0));
            let at_work = |s: WorksState| matches!(s, WorksState::Running | WorksState::Slack);
            let (before, now) = (if at_work(was.0) { was.1 } else { 0 }, if at_work(w.state) { w.how_many } else { 0 });
            let row = &mut rows[w.town.index()];
            if !works.is_empty() || now < before { row.opened += now.saturating_sub(before); }
            row.closed += before.saturating_sub(now);
        }
        works = board.works.rows().iter().map(|w| (w.state, w.how_many)).collect();
        for p in board.projects.rows().iter().skip(plans).filter(|p| matches!(p.what, ProjectWhat::Plant { .. }) && p.state != ProjectState::GivenUp) {
            let row = &mut rows[p.town.index()];
            row.begun += 1;
            row.bills += p.bill.to_f64();
        }
        plans = board.projects.len();

        let mut all = Sums::default();
        for row in &rows { all.add(row); }
        let paid = |who: &dyn Fn(&board::PaidLine) -> bool| board.paid.iter().filter(|p| who(p)).map(|p| p.coin.to_f64().0).sum::<f64>();
        // A line begins as a project, and so does a house that a family builds for itself: the two cannot be told apart here.
        let into = |w: Who| matches!(w, Who::Works | Who::Banks | Who::Merchants);
        let whole = [
            paid(&|p| p.why == Why::Founded && matches!(p.from, Who::People(_)) && into(p.to)),
            paid(&|p| p.why == Why::Founded && matches!(p.from, Who::People(_)) && p.to == Who::Projects),
            paid(&|p| matches!(p.why, Why::Founded | Why::WoundUp) && matches!(p.to, Who::People(_)) && into(p.from)),
            paid(&|p| p.why == Why::Share && matches!(p.to, Who::People(_))),
            paid(&|p| p.why == Why::Called && matches!(p.from, Who::People(_))),
        ];
        let asked = |town: Option<TownId>, kind: usize| {
            let rates: Vec<f64> = board.banks.iter().filter(|(_, b)| b.serves() && town.is_none_or(|t| b.town == t)).map(|(_, b)| b.asks[kind] as f64).filter(|r| *r > 0.0).collect();
            if rates.is_empty() { String::new() } else { format!("{:.4}", rates.iter().sum::<f64>() / rates.len() as f64) }
        };
        // How much of a thing a bank lends on beside the usual, where the lawful rate does not pay for the risk.
        let lends = |town: Option<TownId>, kind: usize| {
            let parts: Vec<f64> = board.banks.iter().filter(|(_, b)| b.serves() && town.is_none_or(|t| b.town == t)).map(|(_, b)| b.lends[kind] as f64).collect();
            if parts.is_empty() { String::new() } else { format!("{:.3}", parts.iter().sum::<f64>() / parts.len() as f64) }
        };
        let hands = |town: Option<TownId>| board.works.rows().iter().filter(|w| town.is_none_or(|t| w.town == t)).map(|w| w.hands as f64).sum::<f64>();
        // What families reckon to lose, those with much coin before the others.
        let feared = |town: Option<TownId>| {
            let mut sums = [0.0; 4];
            for (_, g) in board.groups_alive().filter(|(_, g)| g.gone.is_none() && town.is_none_or(|t| g.town == t)) {
                let coin = g.coin.to_f64();
                sums[3] += coin;
                for (sum, l) in sums.iter_mut().zip(g.loses) { *sum += coin * l as f64; }
            }
            [0, 1, 2].map(|n| sums[n] / sums[3].max(1e-9))
        };
        let people = |town: TownId| board.towns[town].everybody() as f64;
        let mut line = |name: &str, heads: f64, m: &Sums, town: Option<TownId>| {
            let date = day.date();
            let _ = write!(sheet, "{},{},{name},{heads:.0}", date.year, date.month.0 + 1);
            for k in 0..2 {
                for l in 0..2 {
                    let rate = if m.new[k][l] > 0.0 { format!("{:.4}", m.rated[k][l] / m.new[k][l]) } else { String::new() };
                    let _ = write!(sheet, ",{:.0},{:.0},{rate},{:.1}", m.owed[k][l], m.new[k][l], m.lost[k][l]);
                }
                let _ = write!(sheet, ",{},{}", asked(town, k), lends(town, k));
            }
            let _ = write!(sheet, ",{},{},{},{},{:.0}", m.opened, m.closed, m.failed, m.begun, m.bills);
            if town.is_none() { for coin in whole { let _ = write!(sheet, ",{coin:.0}"); } } else { sheet.push_str(",,,,,"); }
            let _ = write!(sheet, ",{:.0}", hands(town));
            for fears in feared(town) { let _ = write!(sheet, ",{fears:.5}"); }
            sheet.push('\n');
        };
        for (t, l) in board.towns_alive() { line(&l.name, people(t), &rows[t.index()], Some(t)); }
        line("all", board.towns_alive().map(|(t, _)| people(t)).sum(), &all, None);
        if day.is_year_end() {
            let rate = |k: usize| all.owed[k][0] + all.owed[k][1];
            eprintln!("  {}: {:.0} owed on safe loans, {:.0} on ventures; {:.0} people", day.year(), rate(0), rate(1), board.towns_alive().map(|(t, _)| people(t)).sum::<f64>());
        }
    }
    if many > 0 { families(&world, many); }
    match out {
        Some(file) => std::fs::write(&file, sheet).map_err(|e| format!("{file}: {e}")),
        None => { print!("{sheet}"); Ok(()) }
    }
}

/// What families carry: a temper, coin that is out with others, and what they have lost of it.
fn families(world: &World, many: usize) {
    const WORDS: [&str; 9] = ["patience", "bold", "out", "fears.safe", "fears.venture", "fears.share", "income", "out.shares", "lost.shares"];
    let board = world.board();
    let mut rows: Vec<(GroupId, f64, [f64; WORDS.len()])> = board
        .groups_alive()
        .filter(|(_, g)| g.gone.is_none())
        .map(|(id, g)| {
            let thinks = world.thinks(Party::Group(id));
            (id, g.coin.to_f64(), WORDS.map(|w| thinks.iter().find(|t| t.0 == w).map_or(0.0, |t| t.1)))
        })
        .collect();
    rows.sort_by(|a, b| b.2[2].total_cmp(&a.2[2]).then(a.0.cmp(&b.0)));
    println!("\n{:>7}  {:<14}{:<10}{:>8}{:>10}{:>10}{:>10}{:>10}{:>9}{:>6}{:>9}{:>9}{:>9}", "number", "town", "live on", "people", "coin", "out", "shares", "lost", "patience", "bold", "safe", "venture", "share");
    for (id, coin, w) in rows.iter().take(many) {
        let g = &board.groups[*id];
        println!("{:>7}  {:<14}{:<10}{:>8}{coin:>10.0}{:>10.0}{:>10.0}{:>10.0}{:>9.1}{:>6.2}{:>9.2}{:>9.2}{:>9.2}", id.0, board.towns[g.town].name, format!("{:?}", g.lives_on), g.women + g.men + g.children, w[2], w[7], w[8], 100.0 * w[0], w[1], 100.0 * w[3], 100.0 * w[4], 100.0 * w[5]);
    }
    let all = |of: &dyn Fn(&(GroupId, f64, [f64; WORDS.len()])) -> f64| rows.iter().map(of).sum::<f64>();
    println!("all {} families of a kind: {:.0} pounds of coin, {:.0} out with others, {:.0} of that in shares; {:.0} lost by shares and still remembered", rows.len(), all(&|r| r.1), all(&|r| r.2[2]), all(&|r| r.2[7]), all(&|r| r.2[8]));
}
