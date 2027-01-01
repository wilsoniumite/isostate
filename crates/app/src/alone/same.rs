//! Does the same game give the same history? Two copies of one region are lived side by side
//! and laid upon each other at every nightfall. Where they part, it is said on which day,
//! which part of the world it was and which of its figures.

use super::Command;
use super::args::Args;
use super::edits::Edits;
use super::names::written;
use super::run::begin;
use super::setup::{Setup, setup_help};
use board::{Edit, EditWhat};
use world::{Apart, Hands, World};

pub(crate) const SAME: Command = Command {
    name: "same",
    short: "lives a region twice at once and says where the two first differ",
    help: concat!(
        "
iso-run same: begins a region, lives two copies of it, and compares them every evening. They
have to agree to the last number. Where they do not, it says the day, the part and the figure.

  iso-run same --quick --number 7 --before 0
  iso-run same --quick --number 7 --before 0 --how threads --days 200

  --how WHAT          what is done to the second copy:
                        loaded    it is put away and taken up again (the default)
                        threads   it is lived on eight threads and the first on one, from
                                  the cutting of the land on
                        twice     nothing: both are begun by themselves
                        coin      one coin is moved in it on the eleventh day. They have to
                                  part that evening: it shows that the comparing sees anything
  --days N            days to live (default 100)
  --every N           loaded: put away and taken up again every so many days (default 1, which
                      finds the very day on which something was not kept)
  --threads A,B       for --how threads (default 1,8)
  --go-on             goes on after the first difference, with a new copy of the first
  --tell N            places told for each part (default 6)
  --edits FILE        changes made on the way, to both
",
        setup_help!()
    ),
    run,
};

/// Days before the coin is moved. On the very first morning nobody has a coin yet.
const COIN_AFTER: i32 = 10;

#[derive(Clone, Copy, PartialEq)]
enum How { Loaded, Threads, Twice, Coin }

fn run(args: &mut Args) -> Result<(), String> {
    let how = match args.text("how")?.as_deref() {
        None | Some("loaded") => How::Loaded,
        Some("threads") => How::Threads,
        Some("twice") => How::Twice,
        Some("coin") => How::Coin,
        Some(other) => return Err(format!("--how {other}: there is loaded, threads, twice and coin")),
    };
    let days: i32 = args.number("days", 100)?;
    let every: i32 = args.number("every", 1)?.max(1);
    let tell: usize = args.number("tell", 6)?;
    let go_on = args.flag("go-on");
    let threads = args.numbers("threads")?.unwrap_or(vec![1.0, 8.0]);
    let [one, other] = threads[..] else { return Err("--threads wants A,B".to_string()) };
    let setup = Setup::from(args)?;
    let edits = Edits::from(args)?;
    args.done()?;

    let hands = (how == How::Threads).then(|| [Hands::new(one as usize), Hands::new(other as usize)]);
    let on = |n: usize, work: &mut (dyn FnMut() -> Result<(), String> + Send)| match &hands {
        Some(hands) => hands[n].work(work),
        None => work(),
    };
    let (mut a, mut b) = (None, None);
    on(0, &mut || { a = Some(begin(&setup)?); Ok(()) })?;
    if how != How::Loaded { on(1, &mut || { b = Some(begin(&setup)?); Ok(()) })?; }
    let mut a = a.ok_or("no region was begun")?;
    let mut b = match b {
        Some(b) => b,
        None => again(&a)?,
    };
    if a.ground().keep() != b.ground().keep() { return Err("the land was not cut alike".to_string()); }
    let mut parted = i32::from(told(&a, &b, tell));
    if parted > 0 && !go_on { return Err("they differ before the first day".to_string()); }

    for n in 0..days {
        if how == How::Loaded && n % every == 0 || parted > 0 && go_on { b = again(&a)?; }
        let day = a.today() + 1;
        let today = edits.on(day, &a);
        let mut other = today.clone();
        if how == How::Coin && n == COIN_AFTER { other.push(Edit { day, what: EditWhat::OneCoin { luck: 1 }, off: false }); }
        on(0, &mut || a.day(&today).map(|_| ()).map_err(|why| format!("the first stopped: {why:?}")))?;
        on(1, &mut || b.day(&other).map(|_| ()).map_err(|why| format!("the second stopped: {why:?}")))?;
        if told(&a, &b, tell) {
            parted += 1;
            if !go_on { return Err(format!("They part on {}, day {} of those lived here.", written(a.today()), n + 1)); }
        }
    }
    if parted > 0 { return Err(format!("They differed on {parted} evenings out of {days}.")); }
    println!("{days} days, until {}: the two are the same to the last number ({:016x}).", written(a.today()), a.fingerprint());
    Ok(())
}

/// Put away and taken up again.
fn again(world: &World) -> Result<World, String> { World::fetch_year(&world.ground(), &world.keep_year()).map_err(|e| e.to_string()) }

/// Says where two worlds differ, if they do.
fn told(a: &World, b: &World, tell: usize) -> bool {
    if a.keep_year() == b.keep_year() { return false; }
    let apart = a.differs(b, tell);
    println!("{}: {} parts differ", written(a.today()), apart.len());
    for line in lines(&apart) { println!("  {line}"); }
    true
}

/// For two worlds that are not the same.
pub(crate) fn lines(apart: &[Apart]) -> Vec<String> {
    let mut out = Vec::new();
    if apart.is_empty() { out.push("none of what `World::differs` looks at: something is kept that is missing in its list (world/differ.rs)".to_string()); }
    for part in apart {
        out.push(format!("{}: {} figures", part.part, part.leaves));
        out.extend(part.first.iter().map(|d| format!("    {d}")));
    }
    out
}
