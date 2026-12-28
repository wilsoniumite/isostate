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
pub(crate) static WORLDS: &[World] = &[
    World {
        name: "two_shores",
        what: "an old country, full, and 142 kilometres over the sea an empty land that would feed four fifths as many. Both have coal, iron, limestone and fireclay, as much as the planet's past left there",
        words: "--number 27 --quick --region 43.08,156.19,396,108 --old 45.80,174.16",
    },
    World {
        name: "two_shores_far",
        what: "the same to the last tree, but the open sea is forty times as wide: about the Atlantic, in days as well as in pounds",
        words: "--number 27 --quick --region 43.08,156.19,396,108 --old 45.80,174.16 --given OPEN_SEA=40",
    },
    World {
        name: "old_shore_alone",
        what: "the same once more, and nobody ever gets across. Its first day is that of the other two to the last penny, so what comes otherwise later comes of the empty land",
        words: "--number 27 --quick --region 43.08,156.19,396,108 --old 45.80,174.16 --given OPEN_SEA=10000",
    },
    World {
        name: "old_land",
        what: "the old shore without the sea and what lies beyond it: a full country with coal. Quicker than old_shore_alone, and with a first day of its own",
        words: "--number 27 --quick --region 43.26,172.28,97,92 --start settled",
    },
    World {
        name: "old_land_no_coal",
        what: "the same land with no coal under it",
        words: "--number 27 --quick --set coal=0 --region 43.26,172.28,97,92 --start settled",
    },
    World {
        name: "old_land_half",
        what: "the same land with coal, half of it empty",
        words: "--number 27 --quick --region 43.26,172.28,97,92 --start half",
    },
    World {
        name: "new_land",
        what: "the empty shore alone, where some thousands have just landed, and more may come by sea",
        words: "--number 27 --quick --region 38.36,122.92,80,89 --start new --settlers",
    },
    World {
        name: "cool_country",
        what: "poor soil under a cool sky, half of it empty",
        words: "--number 5 --quick --region 48,-20,120,160 --start half",
    },
];

pub(crate) const LIST: Command = Command {
    name: "worlds",
    short: "lists the worlds that --world knows, and the words each stands for",
    help: "
iso-run worlds: lists the worlds on which things are tried again and again. `--world NAME` on the line of
any other command stands for the words printed here. What is said beside it on the line goes
before; settings of the planet and given numbers come on top of those of the world.

  iso-run run --world two_shores --to 1760
  iso-run run --world two_shores --luck 2 --given OPEN_SEA=5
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
