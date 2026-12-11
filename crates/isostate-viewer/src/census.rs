//! The census of what games build: which kinds of building the game's scenery builds at least once
//! in a game to 2050, over five games (Lexi, 4 December 2026: "Run the simulation to 2050 five
//! times and mark the buildings (on the test island) that never show up once, maybe by making
//! their bubble red?").
//!
//! `--census DIR` plays each of `SEEDS` (or the island `--seed` names) from 1750 to its last year
//! under the game's rules with six families, every decision left to its default, and builds every
//! year's scenery as the game does when that year is on the clock, everything at the play level
//! (`year::build_scenery`, `Lod::all`), and the fences round each family's land, with the
//! generators noting each building they make (`isostate_gen::tally`). Each game is written to `DIR/island-SEED.txt`: each kind, how many were
//! built over the years and the year it was first built. Then `DIR/census.txt` is written from
//! every game in DIR: each kind the showcase shows (the kinds its cells note as they are built,
//! `sheets::Cell::kinds`) and each kind a game built, with the number of games it was built in.
//!
//! The showcase reads its copy of that file (`assets/census.txt`, built into the game) and paints
//! red the bubble of each thing at the fair that shows a kind no game built (`never`).
//!
//! A kind is the name the generators' registry gives it ("works: rolling mill"), and that name with
//! each of the few things that change its look most ("works: rolling mill, great", "cottage, three
//! storeys", "church, a big town's"): what each generator notes is at its head.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use isostate_gen::houses::Detail;

use crate::look::Look;
use crate::{live, network, scatter, world, year};

/// The islands of the census: the standard one and four more.
pub const SEEDS: [u64; 5] = [7, 11, 23, 39, 101];

/// The families of each game, as a new game has them.
const FAMILIES: usize = 6;

/// One game: island `seed` played to its last year, every year's scenery built with the
/// generators' notes counted; each kind with how many were built and the year it was first.
pub fn one_game(seed: u64) -> Result<BTreeMap<String, (u64, i32)>, String> {
    let lk = Look::standard();
    let mut held: Option<(world::Ground, scatter::Slots, Vec<(f32, f32)>)> = None;
    let mut lines = crate::fences::Lines::default();
    let mut before = (0, 0);
    let mut kinds: BTreeMap<String, (u64, i32)> = BTreeMap::new();
    let started = std::time::Instant::now();
    live::play_through(seed, FAMILIES, |r| {
        // the year just played, which is the one on the clock as the game builds it
        let k = r.filled.saturating_sub(1);
        let y = r.y0 + k as i32;
        let fresh = held.is_none();
        let (g, slots, cen) = held.get_or_insert_with(|| {
            let g = world::build_ground(r);
            let slots = scatter::make_slots(r, &g);
            (g, slots, network::centres(r))
        });
        // the works founded this year given their ground, and those grown out of theirs given
        // more, as a game does when a year comes in (`game::take_year`): without it no works
        // founded after the first year would stand
        if !fresh {
            crate::game::lay_new_firms(r, g, slots, before);
        }
        before = crate::game::firms_before(r);
        isostate_gen::tally::start_counting();
        let built = year::build_scenery(year::MESHES, r, g, slots, cen, k, &lk, scatter::Lod::all(Detail::Play), false);
        drop(built);
        // and the fences round each family's land, which the game draws over the year's scenery
        // with the families' marks (`game::build_marks`)
        crate::fences::family_fences(&mut crate::meshkit::Builder::default(), r, g, k, &lk, &mut lines, &|_| [1.0; 4]);
        for (kind, n) in isostate_gen::tally::stop_counting() {
            kinds.entry(kind).or_insert((0, y)).0 += n;
        }
        if y % 25 == 0 {
            eprintln!("census: island {seed}, {y}: {} kinds built so far, {:.0} s", kinds.len(), started.elapsed().as_secs_f32());
        }
    })?;
    Ok(kinds)
}

/// The kinds the showcase shows: those its cells note as they are built, from far off as the fair
/// is laid out (a generator notes the same whatever the level it draws at).
pub fn shown_kinds(lk: &Look) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for (source, _) in crate::showcase::fair::sources(&lk.palette) {
        for row in source.cells(&lk.palette, Detail::Far) {
            for cell in row {
                out.extend(cell.kinds);
            }
        }
    }
    out
}

/// `--census DIR`: the games asked for, each into its own file, and then the census of every
/// game in DIR.
pub fn run(dir: &Path, seeds: &[u64]) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("cannot make {}: {e}", dir.display()))?;
    for &seed in seeds {
        let kinds = one_game(seed)?;
        let path = dir.join(format!("island-{seed}.txt"));
        let mut text = format!("# island {seed}, {FAMILIES} families, to its last year: each kind of building, how many were built over its years, and the year it was first built\n");
        for (kind, (n, first)) in &kinds {
            text.push_str(&format!("{n}\t{first}\t{kind}\n"));
        }
        std::fs::write(&path, text).map_err(|e| format!("cannot write {}: {e}", path.display()))?;
        println!("census: island {seed}: {} kinds, written to {}", kinds.len(), path.display());
    }
    let (games, text) = sum(dir, &shown_kinds(&Look::standard()))?;
    let path = dir.join("census.txt");
    std::fs::write(&path, &text).map_err(|e| format!("cannot write {}: {e}", path.display()))?;
    let never = text.lines().filter(|l| l.starts_with("0\t")).count();
    println!("census: {games} games, {never} kinds the showcase shows were never built; written to {} (copy it to crates/isostate-viewer/assets/census.txt for the showcase)", path.display());
    Ok(())
}

/// The census of every game in `dir`: each kind shown or built, with the number of games it was
/// built in and the first year any of them built it.
fn sum(dir: &Path, shown: &BTreeSet<String>) -> Result<(usize, String), String> {
    let mut islands = Vec::new();
    let mut games: BTreeMap<String, (usize, i32)> = shown.iter().map(|k| (k.clone(), (0, i32::MAX))).collect();
    let mut files: Vec<_> = std::fs::read_dir(dir).map_err(|e| format!("cannot read {}: {e}", dir.display()))?.filter_map(|e| e.ok()).map(|e| e.path()).collect();
    files.sort();
    for path in files {
        let Some(seed) = path.file_name().and_then(|n| n.to_str()).and_then(|n| n.strip_prefix("island-")).and_then(|n| n.strip_suffix(".txt")) else { continue };
        islands.push(seed.to_string());
        let text = std::fs::read_to_string(&path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
        for line in text.lines().filter(|l| !l.starts_with('#')) {
            let mut parts = line.splitn(3, '\t');
            let (Some(_), Some(first), Some(kind)) = (parts.next(), parts.next(), parts.next()) else { continue };
            let e = games.entry(kind.to_string()).or_insert((0, i32::MAX));
            e.0 += 1;
            e.1 = e.1.min(first.parse().unwrap_or(i32::MAX));
        }
    }
    let mut text = format!(
        "# The census of what games build (`isostate-viewer --census DIR`, census.rs): {} games, islands {}, each with {FAMILIES} families from 1750 to 2050, every decision left to its default, the scenery of every year built at the play level.\n\
         # Each line: in how many of the games the kind was built at least once, the first year any of them built it, and the kind. The showcase paints red each thing that shows a kind built in none.\n",
        islands.len(),
        islands.join(", ")
    );
    for (kind, (n, first)) in &games {
        let first = if *first == i32::MAX { "-".to_string() } else { first.to_string() };
        text.push_str(&format!("{n}\t{first}\t{kind}\n"));
    }
    Ok((islands.len(), text))
}

/// The census the game is built with (`assets/census.txt`).
pub fn standard() -> &'static Census {
    static CENSUS: std::sync::LazyLock<Census> = std::sync::LazyLock::new(|| Census::read(include_str!("../assets/census.txt")));
    &CENSUS
}

/// What the showcase's card says of a thing that shows kinds no game built.
pub fn never_said(never: &[&str]) -> String {
    format!("Never built in the {} games of the census, to 2050: {}.", standard().games, never.join("; "))
}

/// The start of the kinds the works generator notes (`isostate_gen::works::works`): a game no
/// longer draws with it, since its works were laid out on their plots by the site planner
/// (`works::site::site`, whose kinds start `PLOT`), unless ISOSTATE_WORKS=old.
const RETIRED: &str = "works: ";
const PLOT: &str = "works on its plot: ";

/// Whether a kind is drawn by a generator the game no longer draws with: no game builds it, as
/// the generator is not asked, though a game may build the same works its own way (Lexi, 5
/// December 2026, note 121: "Figure out why essentially none of the works actually show up in
/// the actual simulation").
pub fn retired(kind: &str) -> bool {
    kind.starts_with(RETIRED)
}

/// What the showcase's card says of a thing drawn by a generator the game no longer draws with:
/// that, and how many games built the same works as the game draws it, on its plot.
pub fn retired_said(kinds: &[&str]) -> String {
    let c = standard();
    let mut said = "The game no longer draws works this way: since the site planner came it lays each works out on its plot (the blocks of Works on their plots), and this drawing is kept to set beside it (ISOSTATE_WORKS=old draws a game's works with it).".to_string();
    let mut built: Vec<String> = Vec::new();
    for k in kinds {
        let Some((plot, n)) = c.on_its_plot(k) else { continue };
        let what = plot.strip_prefix(PLOT).unwrap_or(&plot).to_string();
        let line = match n {
            0 => format!("{what} in none"),
            n if n == c.games => format!("{what} in all {n}"),
            n => format!("{what} in {n}"),
        };
        if !built.contains(&line) {
            built.push(line);
        }
    }
    if !built.is_empty() {
        said.push_str(&format!(" On its plot, as the game draws it, the census's {} games built: {}.", c.games, built.join("; ")));
    }
    said
}

/// A census: each kind and the number of games it was built in.
pub struct Census {
    pub games: usize,
    built_in: BTreeMap<String, usize>,
}

impl Census {
    pub fn read(text: &str) -> Census {
        let games = text
            .lines()
            .find_map(|l| l.strip_prefix("# The census of what games build").and_then(|r| r.split(": ").nth(1)).and_then(|r| r.split_whitespace().next()).and_then(|n| n.parse().ok()))
            .unwrap_or(0);
        let built_in = text
            .lines()
            .filter(|l| !l.starts_with('#'))
            .filter_map(|l| {
                let mut parts = l.splitn(3, '\t');
                let n = parts.next()?.parse().ok()?;
                let _first = parts.next()?;
                Some((parts.next()?.to_string(), n))
            })
            .collect();
        Census { games, built_in }
    }

    /// Of these kinds, those no game of the census built. A kind the census does not list (a
    /// generator newer than it, or one it does not look for) is not among them, nor one drawn by
    /// a generator the game no longer draws with (`retired`).
    pub fn never<'a>(&self, kinds: &'a [String]) -> Vec<&'a str> {
        kinds.iter().filter(|k| !retired(k) && self.built_in.get(k.as_str()) == Some(&0)).map(String::as_str).collect()
    }

    /// The same works as the game draws it, on its plot, and the number of games it was built
    /// in: the kind with the same qualifiers ("works: rolling mill, great" is "works on its plot:
    /// rolling mill, great"), or the bare kind where the plots do not have the qualifier
    /// ("being enlarged").
    pub fn on_its_plot(&self, kind: &str) -> Option<(String, usize)> {
        let rest = kind.strip_prefix(RETIRED)?;
        let bare = rest.split(", ").next().unwrap_or(rest);
        [format!("{PLOT}{rest}"), format!("{PLOT}{bare}")].into_iter().find_map(|k| self.built_in.get(&k).map(|&n| (k, n)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_kind_is_never_built_only_where_the_census_says_so() {
        let census = Census::read(
            "# The census of what games build (`isostate-viewer --census DIR`, census.rs): 5 games, islands 7, 11, 23, 39, 101, each ...\n# Each line: ...\n5\t1750\tcottage\n0\t-\tworks: converter\n2\t1880\tworks: converter, great\n0\t-\tworks: converter, derelict\n",
        );
        assert_eq!(census.games, 5);
        let kinds = ["cottage", "works: converter", "works: converter, derelict", "works: converter, great", "a generator newer than the census"].map(String::from);
        assert_eq!(census.never(&kinds), Vec::<&str>::new(), "the works generator's kinds are not never built but no longer drawn");
        let kinds = ["cottage", "a cottage of a kind no game built", "works: converter"].map(String::from);
        let census = Census::read("# The census of what games build (`isostate-viewer --census DIR`, census.rs): 5 games\n5\t1750\tcottage\n0\t-\ta cottage of a kind no game built\n0\t-\tworks: converter\n");
        assert_eq!(census.never(&kinds), ["a cottage of a kind no game built"]);
    }

    /// Lexi, 5 December 2026 (note 121): "Figure out why essentially none of the works actually
    /// show up in the actual simulation". The blocks she saw red are drawn by the works generator
    /// the game no longer draws with; every kind of works is built, on its plot, in every game.
    #[test]
    fn the_works_generator_is_retired_and_every_kind_of_works_is_built_on_its_plot() {
        let c = standard();
        assert!(retired("works: rolling mill, great") && !retired("works on its plot: rolling mill") && !retired("cottage"));
        // each kind the old generator draws, the games built on its plot, in all five games
        let old: Vec<&String> = c.built_in.keys().filter(|k| retired(k) && !k.contains(", ")).collect();
        assert!(old.len() >= 20, "{old:?}");
        for k in old {
            let (plot, n) = c.on_its_plot(k).unwrap_or_else(|| panic!("{k} has no works on its plot in the census"));
            assert_eq!(n, c.games, "{plot} was built in {n} games");
        }
        // a qualifier the plots do not have reads as the kind
        assert_eq!(c.on_its_plot("works: rolling mill, being enlarged").map(|p| p.0), Some("works on its plot: rolling mill".to_string()));
        assert_eq!(c.on_its_plot("cottage"), None);
        let said = retired_said(&["works: rolling mill, great", "works: rolling mill, by water"]);
        assert!(said.contains("no longer draws works this way") && said.contains("rolling mill, great in 4") && said.contains("rolling mill, by water in none"), "{said}");
    }

    /// The census the game is built with reads, and knows each of the kinds the showcase shows.
    #[test]
    fn the_census_built_in_knows_what_the_showcase_shows() {
        let census = standard();
        assert_eq!(census.games, SEEDS.len());
        let shown = shown_kinds(&Look::standard());
        assert!(shown.len() > 50, "{} kinds", shown.len());
        let missing: Vec<_> = shown.iter().filter(|k| !census.built_in.contains_key(k.as_str())).collect();
        assert!(missing.is_empty(), "kinds the showcase shows that the census does not list (take the census again): {missing:?}");
    }
}
