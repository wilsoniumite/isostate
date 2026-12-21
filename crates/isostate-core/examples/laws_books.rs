//! Each law's every answer against the books of the year after (docs/rules/laws.md,
//! "Who pays and who gets"): the Laws tab's sheet, read from the books of year Y,
//! beside what the purse did in year Y+1 with that answer in force, against the
//! same year with nothing changed.
//!
//! The game is opened from a save and played on to December of Y. There it is
//! copied: the copy left alone plays December and the year after, and the laws'
//! sheets are read from it at the turn; each answer's copy is given the answer in
//! December, so that a law of the state's takes force on 1 January of Y+1, and
//! plays the same months. The rows: the sheet's flow and the books' difference,
//! for what the programme pays out (teachers, pensions, the university, relief, the
//! rent by head), the rate on pay and the rate on rent.
//!
//!     cargo run -p isostate-core --profile work --example laws_books -- SAVE YEAR
//!     cargo run -p isostate-core --profile work --example laws_books -- --new SEED ISLAND YEAR
//!
//! (`--new 4 density=9.08 1850`: the half start on planet 4, the thin old country,
//! as the viewer's `--new --seed 4 --island density=9.08` begins it.)
#![allow(non_snake_case)]
use isostate_core::edits::Edit;
use isostate_core::laws::{self, Who};
use isostate_core::save::{self, Game, Order};

/// The year's flows the sheets speak of, from the purse and the books of a closed year.
#[derive(Clone, Copy, Debug, Default)]
struct Flows {
    paid_out: f64,
    pay: f64,
    rent: f64,
}

fn flows(g: &Game, name: &str) -> Flows {
    let st = &g.sim.st;
    let y = st.purse.years.last().expect("a closed year");
    let paid_out = match name {
        "rent_by_head" => {
            let iy = isostate_core::accounts::island_year(st).expect("books");
            (iy.rent_farm + iy.rent_pits + iy.rent_sites + iy.rent_town) * g.sim.params.rent_part()
        }
        "state.school_years" => y.schools,
        "state.pension_age" | "state.pension_share" => y.pensions,
        "state.university_share" => y.university,
        "state.relief" => y.relief,
        _ => 0.0,
    };
    Flows { paid_out, pay: y.tax, rent: y.rent_tax }
}

/// The sheet's same three: what goes out to the workers by the programme, and what
/// the treasury takes on pay and on rent.
fn sheet_flows(s: &laws::Sheet) -> Flows {
    let sum = |f: &dyn Fn(&laws::Line) -> bool| s.lines.iter().filter(|l| f(l)).map(|l| l.total).sum::<f64>();
    Flows {
        paid_out: sum(&|l| l.who == Who::Workers && ["Teachers' pay", "Pensions", "University", "Poor relief", "Rent dividend"].contains(&l.what)),
        pay: sum(&|l| l.who == Who::Treasury && l.what == "Rate on pay"),
        // the poor rate is raised on rent but not by the treasury: it is the relief itself
        rent: sum(&|l| l.who == Who::Treasury && l.what == "Rate on rent"),
    }
}

fn money(x: f64) -> String {
    let a = x.abs();
    let s = if a >= 1e6 { format!("{:.2}m", a / 1e6) } else if a >= 1e3 { format!("{:.1}k", a / 1e3) } else { format!("{a:.0}") };
    if x < -0.5 { format!("−{s}") } else { s }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (mut g, year) = if args[0] == "--new" {
        let rules = isostate_core::params::Rules::Game;
        let island = isostate_core::island::Island::parse(&args[2]).expect("the island's settings");
        let year: i64 = args[3].parse().expect("a year");
        // (a game is sized to its last year: two past the year read)
        let to = save::content_last_year(rules).max(year + 2);
        let g = Game::begin_with(rules, args[1].parse().expect("a seed"), 0, to, isostate_core::landfall::STARTS[0], save::Switches::default(), &island).expect("a game");
        (g, year)
    } else {
        let (_, g, _) = save::open_file(std::path::Path::new(&args[0])).expect("the save");
        (g, args[1].parse::<i64>().expect("a year"))
    };
    g.turn();
    // on to December of `year`
    while !(g.sim.year == year && g.month == 11) {
        assert!(g.sim.year <= year, "the save is past {year}");
        g.month().unwrap();
        g.turn();
    }
    let dec = g.clone();
    let mut base = dec.clone();
    base.month().unwrap();
    base.turn();
    let ls = laws::laws(&base.sim, &base.orders);
    base.year().unwrap();
    println!("| law | answer | year read | sheet: paid out | books: paid out | sheet: rate on pay | books: rate on pay | sheet: rate on rent | books: rate on rent | sheet: workers net, owners net | moves |");
    println!("|---|---|---|---|---|---|---|---|---|---|---|");
    for law in &ls {
        if law.name == "state.vote" {
            continue;
        }
        let b0 = flows(&base, &law.name);
        for (v, sheet) in &law.answers {
            let Some(s) = sheet else { continue };
            let mut f = dec.clone();
            if let Err(e) = f.give(Order::ByHand { edit: Edit::Rule { name: law.name.clone(), value: serde_json::json!(v) } }) {
                println!("| {} | {v} | refused: {e} |", law.name);
                continue;
            }
            f.month().unwrap();
            f.turn();
            f.year().unwrap();
            let b1 = flows(&f, &law.name);
            let sf = sheet_flows(s);
            println!(
                "| {} | {v} | {} | {} | {} | {} | {} | {} | {} | {}, {} | {} |",
                law.name,
                s.year,
                money(sf.paid_out),
                money(b1.paid_out - b0.paid_out),
                money(sf.pay),
                money(b1.pay - b0.pay),
                money(sf.rent),
                money(b1.rent - b0.rent),
                money(s.net(Who::Workers)),
                money(s.net(Who::Owners)),
                money(s.moved()),
            );
        }
    }
    println!("(books: year {} with the answer in force against it left alone; the sheets read {}'s books)", year + 1, year);
}
