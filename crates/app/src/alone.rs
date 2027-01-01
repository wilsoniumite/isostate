//! The game without a person (design page 21, "How it will be worked on"): start with given
//! settings, play to a given year, open a given view, take its picture, print its numbers,
//! and stop. And each part tried by itself.
//!
//! One command is one file here and one line in [`COMMANDS`]. What a command asks for on
//! its line stands in its own help, beside the code that reads it.

mod a_town;
mod args;
mod benches;
mod beside;
mod chains;
mod coin;
mod compare;
mod counted;
mod counts;
mod dead;
mod dear;
mod dearth;
mod earlier;
mod echo;
mod edits;
mod fears;
mod figures;
mod follow;
mod food;
mod founding;
mod gaps;
mod roofs;
mod housing;
mod in_vain;
mod json;
mod opened;
mod harvests;
mod hears;
mod lands;
mod landscapes;
mod ledger;
mod loans;
mod made_up;
mod made_ways;
mod market;
mod matter;
mod mine;
mod months;
mod morning;
mod purse;
pub(crate) mod names;
mod never;
mod planet;
mod real;
mod rows;
mod run;
mod same;
mod schooling;
mod upheld;
mod setup;
mod shops;
mod sheets;
mod shores;
mod showroom;
mod small;
pub mod smoke;
mod sounds;
mod stands;
mod stopwatch;
mod stores;
mod streams;
mod stuck;
mod lines;
mod lives;
mod livings;
mod hungry;
mod in_town;
mod taking;
mod towns;
mod unmade;
mod together;
mod ventures;
mod view;
mod walk;
mod wanted;
mod water;
mod wheels;
mod who;
mod without;
mod worlds;
mod worth;

use args::Args;
use std::process::ExitCode;

pub(crate) struct Command {
    pub name: &'static str,
    /// One line in the list of commands.
    pub short: &'static str,
    pub help: &'static str,
    pub run: fn(&mut Args) -> Result<(), String>,
}

static COMMANDS: &[Command] = &[
    planet::MAKE,
    planet::LOOK,
    shores::SHORES,
    lands::LANDS,
    worlds::LIST,
    planet::READY,
    run::RUN,
    rows::ROWS,
    dead::DEAD,
    stands::STANDS,
    run::CHECK,
    morning::MORNING,
    purse::PURSE,
    follow::FOLLOW,
    food::FOOD,
    founding::FOUNDING,
    gaps::GAPS,
    dearth::DEARTH,
    months::MONTHS,
    shops::SHOPS,
    chains::CHAINS,
    roofs::ROOFS,
    housing::HOUSING,
    harvests::HARVESTS,
    hears::HEARS,
    same::SAME,
    towns::TOWNS,
    in_town::STREETS,
    wanted::WANTED,
    echo::ECHO,
    stuck::STUCK,
    unmade::UNMADE,
    never::NEVER,
    without::WITHOUT,
    worth::WORTH,
    lives::LIVES,
    livings::LIVINGS,
    hungry::HUNGRY,
    schooling::SCHOOLING,
    upheld::UPHELD,
    loans::LOANS,
    coin::COIN,
    stores::STORES,
    fears::FEARS,
    ventures::VENTURES,
    together::TOGETHER,
    mine::MINE,
    water::WATER,
    wheels::WHEELS,
    compare::COMPARE,
    view::VIEW,
    figures::FIGURES,
    opened::OPENED,
    edits::EDITS,
    market::MARKET,
    taking::TAKING,
    landscapes::LINES,
    made_ways::WAYS,
    matter::MATTER,
    showroom::SHOWROOM,
    sounds::SOUNDS,
];

pub fn main(words: Vec<String>) -> ExitCode {
    let mut args = Args::new(words);
    let Some(name) = args.next().filter(|n| n != "help") else {
        // `help run` is as good as `run --help`.
        match args.next().and_then(|n| find(&n)) {
            Some(command) => println!("{}", command.help.trim()),
            None => println!("{}", overview()),
        }
        return ExitCode::SUCCESS;
    };
    let Some(command) = find(&name) else {
        eprintln!("There is no command \"{name}\".\n\n{}", overview());
        return ExitCode::FAILURE;
    };
    if args.flag("help") {
        println!("{}", command.help.trim());
        return ExitCode::SUCCESS;
    }
    match worlds::put_in(&mut args).and_then(|()| (command.run)(&mut args)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("{why}");
            ExitCode::FAILURE
        }
    }
}

fn find(name: &str) -> Option<&'static Command> { COMMANDS.iter().find(|c| c.name == name) }

fn overview() -> String {
    let mut text = String::from("iso-run: Isolated State without a person.\n\n  iso-run COMMAND --help   says what a command takes\n\n");
    for c in COMMANDS { text.push_str(&format!("  {:<10} {}\n", c.name, c.short)); }
    text
}
