//! Does all agree that is written down of each works: how it stands, its plants, its firm's books, the ground and the board?

use super::Command;
use super::args::Args;
use super::names::written;
use super::run::{begin, why_stopped};
use super::setup::{Setup, setup_help};
use base::*;
use board::{Edit, EditWhat, Thing, WorksState};
use std::collections::{BTreeMap, BTreeSet};
use world::World;

pub(crate) const STANDS: Command = Command {
    name: "stands",
    short: "whether how each works stands goes with its plants, its firm, the ground and the board",
    help: concat!(
        "
iso-run stands: begins a region or takes up a world, lives for some days, and prints what is written down of a works and does
not go with something else that is: one that is cold and at work, one that stands otherwise on the board, a loss that its
firm has forgotten. It has to come out nought.

  iso-run stands --quick --number 7 --cut 120,160 --days 2000
  iso-run stands --game FOLDER --take-up FILE

  --days N            lives so many days first (default 0), and asks every evening
  --by-hand           closes some works by the player's hand each month, and opens each again half a year later
  --each              prints every one on the last evening, and not only the first of each kind
",
        setup_help!()
    ),
    run,
};

/// What does not agree, by kind: on how many evenings for how many works, and the first of them.
#[derive(Default)]
pub(crate) struct Seen { evenings: usize, works: BTreeSet<WorksId>, longest: BTreeMap<WorksId, usize>, first: String }

/// Asks a country this evening.
pub(crate) fn asks(world: &World, seen: &mut BTreeMap<&'static str, Seen>) {
    for a in world.works_apart() {
        let s = seen.entry(a.what).or_default();
        if s.evenings == 0 { s.first = format!("works {} on {}: {}", a.works.0, written(world.today()), a.more); }
        s.evenings += 1;
        s.works.insert(a.works);
        *s.longest.entry(a.works).or_default() += 1;
    }
}

/// What was seen, two lines for each kind.
pub(crate) fn told(seen: &BTreeMap<&'static str, Seen>) -> Vec<String> {
    seen.iter().map(|(what, s)| format!("{:>9}{:>8}{:>9}  {what}\n{:28}{}", s.evenings, s.works.len(), s.longest.values().max().unwrap_or(&0), "", s.first)).collect()
}

/// So many works are closed by the player's hand each month.
const CLOSES: usize = 4;
/// Months after which they are opened again.
const OPENS_AFTER: usize = 6;

/// Closes some works that stand, whatever they do, and opens those that were closed half a year ago.
pub(crate) fn by_hand(world: &World, closed: &mut Vec<Vec<WorksId>>) -> Vec<Edit> {
    let (day, board) = (world.today() + 1, world.board());
    let mut out = Vec::new();
    if closed.len() >= OPENS_AFTER {
        for id in closed[closed.len() - OPENS_AFTER].iter() {
            let w = &board.works[*id];
            let at = match w.site { Some(s) => world.land().sites.get(s).map(|s| s.edge.middle()), None => board.towns.get(w.town).map(|t| t.middle) };
            let recipe = w.makes.first().map(|m| m.recipe);
            if let (Some(at), Some(recipe), true) = (at, recipe, w.state != WorksState::Gone) { out.push(EditWhat::FoundWorks { at, recipe, size: 1.0 }); }
        }
    }
    let stand: Vec<WorksId> = board.works.iter().filter(|(_, w)| !matches!(w.state, WorksState::Gone | WorksState::Homes)).map(|(id, _)| id).collect();
    // Some that are empty already among them, since those are closed otherwise.
    let empty: Vec<WorksId> = stand.iter().copied().filter(|id| matches!(board.works[*id].state, WorksState::Cold | WorksState::Derelict)).collect();
    let mut these: Vec<WorksId> = Vec::new();
    for k in 0..CLOSES {
        let from = if k == 0 && !empty.is_empty() { &empty } else { &stand };
        if !from.is_empty() { these.push(from[(day.0 as usize * 31 + k * 7919) % from.len()]); }
    }
    these.sort_unstable();
    these.dedup();
    out.extend(these.iter().map(|w| EditWhat::Close { thing: Thing::Works(*w) }));
    closed.push(these);
    out.into_iter().map(|what| Edit { day, what, off: false }).collect()
}

fn run(args: &mut Args) -> Result<(), String> {
    let setup = Setup::from(args)?;
    let (days, each, hand): (i32, bool, bool) = (args.number("days", 0)?, args.flag("each"), args.flag("by-hand"));
    args.done()?;
    let mut world = begin(&setup)?;
    // The check at the end of the month asks the same and would stop there. Here it is counted.
    world.goes_on();
    let (mut seen, mut closed) = (BTreeMap::new(), Vec::new());
    asks(&world, &mut seen);
    for day in 0..days {
        let edits = if hand && day % 30 == 10 { by_hand(&world, &mut closed) } else { Vec::new() };
        world.day(&edits).map_err(|why| why_stopped(&why, &setup, world.board()))?;
        asks(&world, &mut seen);
    }
    let states = world.board().works.rows().iter().fold(BTreeMap::<String, usize>::new(), |mut n, w| { *n.entry(format!("{:?}", w.state)).or_default() += 1; n });
    println!("\nWorks on {}: {}", written(world.today()), states.iter().map(|(s, n)| format!("{n} {s}")).collect::<Vec<_>>().join(", "));
    if seen.is_empty() { println!("All agrees, on every one of {} evenings.", days + 1); } else { println!("{:>9}{:>8}{:>9}  what does not go together, and the first of it", "evenings", "works", "longest"); }
    for line in told(&seen) { println!("{line}"); }
    if each { for a in world.works_apart() { println!("works {:>6}  {}: {}", a.works.0, a.what, a.more); } }
    Ok(())
}
