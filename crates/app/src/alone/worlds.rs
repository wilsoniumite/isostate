//! The worlds on which things are tried again and again (ROADMAP.md, "Which worlds we try things on"),
//! by name: `--world NAME` stands for the words that make it, on the line of any command. Whoever says
//! something else on the line beside it gets that.

use super::Command;
use super::args::Args;
use planet::{LatLon, Planet, Settings};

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

/// The middles of the ground that `--cut` leaves of the coarse planets 1 to 12, north and east in degrees. These they
/// offered until 28 December 2026. What is tried again and again, and held against hundreds of printouts, stays where it
/// is however much the offer learns: `--number 5 --quick --cut 120,160` is the same country to the last bit in every program.
const TRIED: [[f64; 2]; 12] = [
    [36.82868571206887, 62.915058289401756],
    [-31.490105878030644, -37.3458094457623],
    [-35.887163612959654, -10.812815289007437],
    [-27.365175544602536, 153.24032746641294],
    [28.376111137549724, 51.27728812261011],
    [-34.425978108211694, 69.5575696716269],
    [-30.596537186373993, -9.73156208026775],
    [-28.158138900253256, 104.74239783194734],
    [-35.130325555353586, -144.24982253690993],
    [31.865175059769342, -174.1324081057013],
    [20.100050719879327, 94.14602299664413],
    [27.316318797555034, -60.6468848707966],
];

/// Where the trials of a planet stand, if it is one of those and every setting as usual.
pub(crate) fn middle_of_trials(planet: &Planet) -> Option<LatLon> {
    let s = &planet.settings;
    let [lat, lon] = *TRIED.get((s.seed as usize).checked_sub(1)?)?;
    (*s == Settings { seed: s.seed, spacing_km: super::setup::COARSE_KM, ..Settings::default() }).then_some(LatLon { lat, lon })
}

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
