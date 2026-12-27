//! The worlds on which things are tried again and again (ROADMAP.md, "Which worlds we try things on"),
//! by name: `--world NAME` stands for the words that make it, on the line of any command. Whoever says
//! something else on the line beside it gets that.

use super::Command;
use super::args::Args;

pub(crate) struct World {
    pub name: &'static str,
    /// What it is for.
    pub what: &'static str,
    /// The words it stands for.
    pub words: &'static str,
}

/// They come in families: the same land with one thing changed, so that what differs between two of them has one cause.
pub(crate) static WORLDS: &[World] = &[];

pub(crate) const LIST: Command = Command {
    name: "worlds",
    short: "lists the worlds that --world knows, and the words each stands for",
    help: "
iso-run worlds: lists the worlds on which things are tried again and again. `--world NAME` on the line of
any other command stands for the words printed here. What is said beside it on the line goes
before; settings of the planet and given numbers come on top of those of the world.

  iso-run run --world two_shores --to 1760
  iso-run run --world two_shores --luck 2 --given open_sea=5
",
    run: |args| {
        args.done()?;
        for w in WORLDS { println!("{}\n  {}\n  {}\n", w.name, w.what, w.words); }
        Ok(())
    },
};

/// Puts the words of a world in the place of its name.
pub(crate) fn put_in(args: &mut Args) -> Result<(), String> {
    let Some(name) = args.text("world")? else { return Ok(()) };
    let world = WORLDS.iter().find(|w| w.name == name).ok_or_else(|| super::names::unknown("world", &name, WORLDS.iter().map(|w| w.name.to_string())))?;
    args.stands_for(world.words);
    Ok(())
}
