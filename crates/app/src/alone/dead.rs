//! Whose names stand in whose lists though they are no more: a family that has moved in with another and is still waited for, a market that has ended, a road that was cut.
//!
//! Nobody sees such a name until something is sent to it. So each part gives out all the names it keeps, list by list, and says of which lists the dead belong there: a
//! chronicle, or what somebody still owes.

use super::Command;
use super::args::Args;
use super::names::written;
use super::run::{begin, why_stopped};
use super::setup::{Setup, setup_help};
use world::World;

pub(crate) const DEAD: Command = Command {
    name: "dead",
    short: "who and what is no more and still stands in the lists of the parts",
    help: concat!(
        "
iso-run dead: begins a region or takes up a world, lives for some days, and prints for each list of each part how many of the
names in it are of families, firms, towns, ways, sites and pieces of land that have been gone for longer than a month.
Those in the row of somebody who is no more himself are counted by themselves: that is history.

  iso-run dead --quick --number 7 --cut 120,160 --days 2000
  iso-run dead --game FOLDER --take-up FILE

  --days N            lives so many days first (default 0)
  --for N             gone for longer than so many days (default 31)
  --all               also the lists in which nobody is gone, and those in which the dead may stand
",
        setup_help!()
    ),
    run,
};

fn run(args: &mut Args) -> Result<(), String> {
    let setup = Setup::from(args)?;
    let (days, longer, all): (i32, i32, bool) = (args.number("days", 0)?, args.number("for", 31)?, args.flag("all"));
    args.done()?;
    let mut world = begin(&setup)?;
    for _ in 0..days { world.day(&[]).map_err(|why| why_stopped(&why, &setup, world.board()))?; }
    print(&world, longer, all);
    Ok(())
}

pub(crate) fn print(world: &World, longer_than: i32, all: bool) {
    println!("\nNames of those who have been gone for more than {longer_than} days on {}, by list", written(world.today()));
    println!("  {:<10}{:>9}{:>9}{:>9}  {:<60}", "", "names", "history", "gone", "list");
    for l in world.named(longer_than) {
        if !all && (l.gone == 0 || l.why.is_some()) { continue; }
        let first = l.first.map_or(String::new(), |(row, name, since)| format!("   {name:?} since {}, at {row}", written(since)));
        println!("  {:<10}{:>9}{:>9}{:>9}  {:<60}{first}{}", l.part, l.names, l.among_the_gone, l.gone, l.list, l.why.map_or(String::new(), |w| format!("   MAY: {w}")));
    }
    let minds = world.of_two_minds();
    println!("  {} are no more of whom a part says that another goes on than the board does", minds.len());
    for (part, name, own, board) in minds.iter().take(20) { println!("    {part}: {name:?} is {own:?}, and by the board {board:?}"); }
}
