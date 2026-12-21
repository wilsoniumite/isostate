//! The planets a release carries (docs/RELEASING.md). A planet takes about a
//! minute to make, so the game a player starts first would wait that long
//! before its land could be drawn. A marked version therefore carries the
//! planet of the first game ready made, and the planets the start page offers
//! ready made (`READY`), in a folder `planets` beside the program (inside the
//! app on a Mac), and the game reads them from there when the folder of
//! planets beside the saved games does not hold them.
//!
//! A carried planet is found by its file's name, which is made from the
//! format, a key of the code that makes planets (taken at build time,
//! `globeland::maker`), the planet's number and every setting
//! (`globeland::cache_path`): one made by other code has another name, is
//! not found, and the planet is made as ever. The name says nothing
//! of the machine, and the file is numbers written the same way everywhere,
//! so a planet made on one system is read on another.
//!
//! Beside each region a release carries the planet's globe, what the
//! planet's own view draws (`isostate_planet::globe`), under the name the
//! view gives it (the planet's, then the key of the view's code), so that the
//! first visit to the globe opens it at once and does not make the planet: a
//! minute on a fast desktop, four on a busy one.

use std::path::{Path, PathBuf};

use isostate_core::globeland::{self, GlobeParams};
use isostate_core::island::Island;

/// The planet a game is on when nobody says (`--seed`), and which the start
/// page has before a planet is chosen on it: carried as the land comes, with
/// no knob turned.
pub const FIRST: u64 = 7;

/// A planet the start page offers ready made, in a row of its own (Lexi, 16
/// December 2026: "Sounds like we should have a few defaults with some
/// labels"), and a release carries, so that a game on it begins at once: its
/// number, the globe's knobs it is made with in the words of the island's
/// settings (`Island::parse`, "" for none), its name on the page, what its
/// tooltip says (docs/designs/words.md: three sentences at most), and what it
/// was chosen for (`Trait`), which `--carry-planets` measures again each time
/// it makes the planets.
pub struct Ready {
    pub seed: u64,
    pub knobs: &'static str,
    pub name: &'static str,
    pub says: &'static str,
    pub chosen_for: Trait,
}

/// What a ready planet was chosen for. The row is one plain planet to start
/// on and a few that show off the land the globe can make (Lexi, 16 December
/// 2026: "the general philosophy of having a 'default' and a few showing off
/// some neat geography"). Each was the planet of the first 48 that has the
/// most of its trait and still plays well to 2050, and is named for it, so a
/// change to how planets are made can take the trait away and leave the name:
/// "either test the worlds each time there's a sizeable update or simply be
/// ready to ditch the titles of them when that happens". `--carry-planets`
/// measures each again (`Measures`) and says whether it still has its trait,
/// and so does the test `the_ready_planets_are_still_what_they_are_named_for`
/// (ignored, as it makes the planets: run it with `--ignored` when the maker's
/// key moves). The bounds are set below the chosen planet's own measure and
/// above what all but a few of the 48 reach, so a planet that loses its trait
/// is told, and a small change is not.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Trait {
    /// near the middle of the 48 in everything: some land of each kind and no
    /// kind the most of it by far, a little mountain, coal and iron enough
    Average,
    /// a fifth of its land or more mountains, the highest over 4,000 m (on
    /// the region of 21 December 2026, two of the 48 have it, 22 in a hundred
    /// each, and the next 14)
    Mountains,
    /// some 400 km² of lakes or more (four of the 48 have it on the region of
    /// 21 December 2026, and the next 163)
    Lakes,
    /// a river of 140 m³/s or more coming in across its frontier (one of the
    /// 48 has it on the region of 21 December 2026, 190 m³/s, and the next
    /// brings 125)
    River,
    /// three landmasses or more of 100 km² or more, the largest three
    /// quarters of the land at most: an island across a strait. It was the
    /// archipelago (four or more, none over four fifths) until 21 December
    /// 2026, when the region was twice the area, and no region of the 48 at
    /// its own place was one, nor any place of half land searched on planets
    /// 3 and 39, nor on planet 3 made with the islands and hotspots turned up
    /// (`islands_search`): a region half land holds one landmass with most of
    /// it. Of the 48 at their own places, 27 are one landmass of that size, 17
    /// two, and four three, of which only planet 39's largest is under three
    /// quarters of the land (70 in a hundred; the next 82)
    Strait,
}

/// What `Trait` reads of a planet's land, as the game has it (`globeland::build`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Measures {
    /// the land's share of the map, per cent
    pub land: f64,
    /// the land's share in each of Köppen's groups (tropical, dry, temperate,
    /// cold, polar), per cent
    pub groups: [f64; 5],
    /// the land's share under mountains, per cent
    pub mountains: f64,
    /// the highest ground, m
    pub highest: f64,
    /// the lakes, together and the largest, km²
    pub lakes: f64,
    pub largest_lake: f64,
    /// the most water a river brings in across the frontier, m³/s
    pub river: f64,
    /// the cells with coal and with iron ore laid under them (`World::ores`)
    pub coal: usize,
    pub ore: usize,
    /// the landmasses of 25 cells (100 km²) or more, and the largest's share
    /// of the land, per cent
    pub masses: usize,
    pub largest_mass: f64,
}

impl Measures {
    /// The measures of a ready planet's land: `area` the planet's, made as
    /// `knobs` lay the globe on the game's rules (`land_of`).
    pub fn of(seed: u64, knobs: &str, area: &globeland::Area) -> Result<Measures, String> {
        let mut p = isostate_core::params::Rules::Game.params();
        Island::parse(knobs)?.set(&mut p)?;
        let w = globeland::build(area, seed, p.W, p.H, p.n_towns, &p.land);
        let n = w.land.len();
        let land: Vec<usize> = (0..n).filter(|&c| w.land[c]).collect();
        let pct = |k: usize| 100.0 * k as f64 / land.len().max(1) as f64;
        let mut groups = [0usize; 5];
        for &c in &land {
            groups[match area.months.koppen_name(c).chars().next() {
                Some('A') => 0,
                Some('B') => 1,
                Some('C') => 2,
                Some('D') => 3,
                _ => 4,
            }] += 1;
        }
        let tilt = p.land.globe.settings().map_or(globeland::EARTH_TILT_DEG, |s| s.climate.tilt_deg);
        let mended = globeland::Mended::of(area, tilt);
        // the landmasses, the land's cells joined side by side
        let (wide, mut seen, mut masses) = (w.W, vec![false; n], Vec::new());
        for s in 0..n {
            if !w.land[s] || seen[s] {
                continue;
            }
            let (mut stack, mut k) = (vec![s], 0usize);
            seen[s] = true;
            while let Some(c) = stack.pop() {
                k += 1;
                let (x, y) = (c % wide, c / wide);
                for (ok, d) in [(x > 0, c.wrapping_sub(1)), (x + 1 < wide, c + 1), (y > 0, c.wrapping_sub(wide)), (c + wide < n, c + wide)] {
                    if ok && w.land[d] && !seen[d] {
                        seen[d] = true;
                        stack.push(d);
                    }
                }
            }
            masses.push(k);
        }
        // the cells with any of a ground of matter's crust laid under them (`World::ores`)
        let cells_of = |ground: &str| w.ores.iter().find(|o| o.ground == ground).map_or(0, |o| o.field.iter().filter(|&&v| v > 0.0).count());
        Ok(Measures {
            land: 100.0 * land.len() as f64 / n.max(1) as f64,
            groups: groups.map(pct),
            mountains: pct(land.iter().filter(|&&c| w.terrain[c] == isostate_core::world::MOUNTAINS).count()),
            highest: area.ground_m.iter().copied().fold(f32::MIN, f32::max) as f64,
            lakes: mended.lakes.iter().map(|l| l.area_km2).sum(),
            largest_lake: mended.lakes.iter().map(|l| l.area_km2).fold(0.0, f64::max),
            river: area.inflow.iter().map(|i| i.1).fold(0.0f32, f32::max) as f64,
            coal: cells_of("coal"),
            ore: cells_of("iron"),
            masses: masses.iter().filter(|&&k| k >= 25).count(),
            largest_mass: pct(masses.iter().copied().max().unwrap_or(0)),
        })
    }
}

impl Trait {
    /// Whether a planet's measures still have the trait, and what they are, in a line.
    pub fn holds(self, m: &Measures) -> (bool, String) {
        match self {
            Trait::Average => {
                let most = m.groups.iter().copied().fold(0.0, f64::max);
                (
                    (45.0..=80.0).contains(&m.land) && most <= 65.0 && m.mountains <= 15.0 && m.coal >= 60 && m.ore >= 100,
                    format!("land {:.0}% of the map, its largest climate {most:.0}% of it, mountains {:.0}%, coal on {} cells and ore on {}", m.land, m.mountains, m.coal, m.ore),
                )
            }
            Trait::Mountains => (m.mountains >= 20.0 && m.highest >= 4000.0, format!("mountains {:.0}% of the land, the highest {:.0} m", m.mountains, m.highest)),
            Trait::Lakes => (m.lakes >= 400.0, format!("lakes of {:.0} km², the largest {:.0} km²", m.lakes, m.largest_lake)),
            Trait::River => (m.river >= 140.0, format!("the greatest river coming in brings {:.0} m³/s", m.river)),
            Trait::Strait => (m.masses >= 3 && m.largest_mass <= 75.0, format!("{} landmasses of 100 km² or more, the largest {:.0}% of the land", m.masses, m.largest_mass)),
        }
    }
}

/// The ready planets, chosen again on 21 December 2026 from the first 48 on
/// the region of that day (336 by 240 km), each at its own place, by the
/// survey `examples/planet_survey.rs` (the checks below read as `Measures`
/// does, and what its ground can make, `can_make::region`); the region had
/// doubled since they were first chosen on 16 December, and three of the five
/// had lost what they were named for. Planet 30 is the average world still
/// (land 61 in a hundred of the map, no climate over two fifths of it,
/// mountains under 4 in a hundred, coal on 960 cells and ore on 246). Planet
/// 1 has the most mountain of the 48 (22 in a hundred of its land, with
/// planet 2 the only other over a fifth) and the highest peak, 5,024 m. Planet
/// 34 keeps the lake: one of 573 km², 589 in all (planets 1, 7 and 9 pass too;
/// planet 9's is an inland sea of 7,330 km² in a region three quarters land).
/// Planet 38 brings the greatest river of the 48 across its frontier, 190
/// m³/s, where the next brings 125. No region is an archipelago now
/// (`Trait::Strait` says why), so the fifth is planet 39 and named for what
/// it is: a mainland and an island across a strait, with an islet, 70 in a
/// hundred of the land on the mainland.
pub const READY: [Ready; 5] = [
    Ready { seed: 30, knobs: "", name: "Average world", says: "A plain planet to begin on, with some land of each kind and none the most by far. Two fifths dry steppe and scrub, a third savanna and forest, and a little mountain.", chosen_for: Trait::Average },
    Ready { seed: 1, knobs: "", name: "Mountainous", says: "The most mountain of the first 48 planets, a fifth of its land, with peaks over 5,000 m and polar ground on the heights. Some 1,000 km² of lakes lie among them.", chosen_for: Trait::Mountains },
    Ready { seed: 34, knobs: "", name: "Lake", says: "Half land, most of it dry steppe and scrub, with one great lake of near 600 km².", chosen_for: Trait::Lakes },
    Ready { seed: 38, knobs: "", name: "River", says: "The greatest river of the first 48 planets, 190 m³/s, comes in across its frontier. Tropical forest and dry scrub, and coal under more of the ground than on most.", chosen_for: Trait::River },
    Ready { seed: 39, knobs: "", name: "Strait", says: "A mainland and a great island across a narrow strait, with an islet off it. Hills and rivers on both shores, and almost no coal.", chosen_for: Trait::Strait },
];

/// Every planet a release carries, with its knobs: the first game's, then the
/// ready ones. Each adds its region (about 20 MB since the region is twice the
/// area, 20 December 2026) and its globe (12.5 MB, already deflated) to the
/// folder (a region put by hand on a planet carried already would share its
/// globe), and a minute or two to the making of a version.
pub fn planets() -> Vec<(u64, &'static str)> {
    std::iter::once((FIRST, "")).chain(READY.iter().map(|r| (r.seed, r.knobs))).collect()
}

/// The globe's settings a new game on planet `seed`'s land is made with, the
/// island's settings `knobs` laid on the game's rules as the game lays them
/// (`Island::set`), so that the carried planet has the name the game looks for.
pub fn land_of(knobs: &str) -> Result<GlobeParams, String> {
    let mut p = isostate_core::params::Rules::Game.params();
    Island::parse(knobs)?.set(&mut p)?;
    Ok(p.land.globe)
}

/// Where a release's planets are, if this program has any beside it: the
/// folder `planets` beside the program, or in a Mac's app
/// `Contents/Resources/planets` (an app keeps its program in Contents/MacOS
/// and what it reads in Contents/Resources, as backlog_seen.rs says of docs).
pub fn folder() -> Option<PathBuf> {
    let beside = std::env::current_exe().ok()?.parent()?.to_path_buf();
    folder_from(&beside)
}

fn folder_from(beside: &Path) -> Option<PathBuf> {
    let resources = Some(beside).filter(|d| d.ends_with("Contents/MacOS")).and_then(Path::parent).map(|c| c.join("Resources"));
    [resources, Some(beside.to_path_buf())].into_iter().flatten().map(|d| d.join("planets")).find(|d| d.is_dir())
}

/// The folder `--carry-planets DIR` names, if the command line asks for it.
pub fn asked(argv: &[String]) -> Result<Option<PathBuf>, String> {
    let Some(i) = argv.iter().position(|a| a == "--carry-planets") else { return Ok(None) };
    match argv.get(i + 1).filter(|d| !d.starts_with("--") && !d.trim().is_empty()) {
        Some(dir) => Ok(Some(PathBuf::from(dir))),
        None => Err("--carry-planets needs the folder to keep the planets in after it".into()),
    }
}

/// Make each of a release's planets into `dir`, and print the names of its
/// two files, its region and its globe, each on a line of its own: what
/// `tools/release.py` packs. A planet whose two files are there already and
/// read whole is left. Nothing is read from the planets kept beside the saved
/// games, which an older build of the same version may have made by another
/// rule. The planet is made once for both (`isostate_planet::make_carried`),
/// its region where its knobs put it. The planet's views, which the start
/// page's map was drawn from until 20 December 2026, are no longer carried:
/// the globe draws the planet now. A planet's file in `dir` that is none of
/// these (made by other code, or of a planet no longer carried) is removed once
/// they are made (`clear_others`), so that a folder kept from build to build,
/// as the one beside Lexi's program is (Lexi, 16 December 2026: "Yeah, have
/// [Local Claude] make them each time"; CONTRIBUTING.md), holds this
/// program's planets and no more.
pub fn carry(dir: &Path) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    // (two regions of one planet share its globe: each file is named once)
    let mut named = std::collections::BTreeSet::new();
    for (seed, knobs) in planets() {
        let land = land_of(knobs)?;
        let file = globeland::cache_path(seed, &land)?.file_name().map(|n| n.to_os_string()).ok_or("a planet's file has no name")?;
        let path = dir.join(&file);
        // (its globe under the planet's own name, which a region put by hand shares)
        let globe = isostate_planet::globe::path(dir, &globeland::planet_name(seed, &land)?);
        let name = |p: &Path| p.file_name().map(|n| n.to_string_lossy().into_owned()).ok_or("a planet's file has no name");
        let there = std::fs::read(&path).ok().is_some_and(|b| globeland::from_bytes(&b).is_some()) && std::fs::read(&globe).ok().is_some_and(|b| isostate_planet::globe::from_bytes(&b).is_some());
        if there {
            eprintln!("planet {seed} is kept already");
        } else {
            eprintln!("making planet {seed}: about a minute on a fast desktop");
            let t = std::time::Instant::now();
            let (region, g) = isostate_planet::make_carried(seed, &land)?;
            std::fs::write(&path, &region).map_err(|e| format!("{}: {e}", path.display()))?;
            std::fs::write(&globe, isostate_planet::globe::to_bytes(&g)).map_err(|e| format!("{}: {e}", globe.display()))?;
            let mb = |p: &Path| std::fs::metadata(p).map_or(0, |m| m.len()) as f64 / 1e6;
            eprintln!("planet {seed} made in {:.0} s: its region {:.1} MB, its globe {:.1} MB", t.elapsed().as_secs_f64(), mb(&path), mb(&globe));
        }
        // a ready planet measured again: whether it still has what it is named for (`Trait`)
        if let Some(r) = READY.iter().find(|r| (r.seed, r.knobs) == (seed, knobs)) {
            let area = std::fs::read(&path).ok().and_then(|b| globeland::from_bytes(&b)).ok_or_else(|| format!("planet {seed} cannot be read back from {}", path.display()))?;
            let (holds, line) = r.chosen_for.holds(&Measures::of(seed, knobs, &area)?);
            eprintln!("planet {seed}, {}: {line}: {}", r.name, if holds { "still so" } else { "NO LONGER SO: choose another planet for it, or drop its name (carried.rs READY)" });
        }
        for file in [name(&path)?, name(&globe)?] {
            if named.insert(file.clone()) {
                println!("{file}");
            }
        }
    }
    let gone = clear_others(dir, &named);
    if gone > 0 {
        eprintln!("{gone} planet files of other code or of planets no longer carried removed");
    }
    Ok(())
}

/// Remove each planet's file in `dir` (`planet-*.bin`, `planet-*.globe` and the
/// `planet-*.views` carried before) whose name is not in `keep`, and nothing
/// else; how many went.
fn clear_others(dir: &Path, keep: &std::collections::BTreeSet<String>) -> usize {
    let Ok(list) = std::fs::read_dir(dir) else { return 0 };
    list.filter_map(|e| e.ok())
        .filter(|e| e.file_name().to_str().is_some_and(|f| f.starts_with("planet-") && (f.ends_with(".bin") || f.ends_with(".globe") || f.ends_with(".views")) && !keep.contains(f)))
        .filter(|e| std::fs::remove_file(e.path()).is_ok())
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(s: &str) -> Vec<String> {
        s.split_whitespace().map(String::from).collect()
    }

    #[test]
    fn the_command_line_names_the_folder() {
        assert_eq!(asked(&line("--sandbox --new")), Ok(None));
        assert_eq!(asked(&line("--carry-planets dist/planets")), Ok(Some(PathBuf::from("dist/planets"))));
        assert!(asked(&line("--carry-planets")).is_err());
        assert!(asked(&line("--carry-planets --sandbox")).is_err());
    }

    /// The carried planets are looked for beside the program, and inside a
    /// Mac's app in its Resources; a program with no such folder has none.
    #[test]
    fn the_carried_planets_are_beside_the_program() {
        let dir = crate::saves::test_dir("carried-folder");
        let game = dir.join("isolated-state-0.3.0");
        std::fs::create_dir_all(&game).unwrap();
        assert_eq!(folder_from(&game), None);
        std::fs::create_dir_all(game.join("planets")).unwrap();
        assert_eq!(folder_from(&game), Some(game.join("planets")));
        let contents = dir.join("Isolated State.app").join("Contents");
        std::fs::create_dir_all(contents.join("MacOS")).unwrap();
        std::fs::create_dir_all(contents.join("Resources").join("planets")).unwrap();
        assert_eq!(folder_from(&contents.join("MacOS")), Some(contents.join("Resources").join("planets")));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A folder of carried planets kept from build to build loses the planets
    /// of other code and of planets no longer carried, and nothing else.
    #[test]
    fn a_kept_folder_holds_this_programs_planets_alone() {
        let dir = crate::saves::test_dir("carried-clear");
        std::fs::create_dir_all(&dir).unwrap();
        let files = ["planet-7-aaaa.bin", "planet-7-aaaa.views", "planet-7-bbbb.bin", "planet-7-bbbb.views", "planet-7-bbbb-eeee.globe", "planet-3-cccc-dddd.bin", "notes.txt", "planet-7-aaaa.making"];
        for f in files {
            std::fs::write(dir.join(f), b"x").unwrap();
        }
        let keep: std::collections::BTreeSet<String> = ["planet-7-aaaa.bin", "planet-7-aaaa.views"].map(String::from).into();
        assert_eq!(clear_others(&dir, &keep), 4);
        let mut left: Vec<String> = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
        left.sort();
        assert_eq!(left, ["notes.txt", "planet-7-aaaa.bin", "planet-7-aaaa.making", "planet-7-aaaa.views"]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The first game's planet is carried: the planet a game is on when
    /// nobody says, which is the one the start page has before one is chosen.
    #[test]
    fn the_first_games_planet_is_carried() {
        let first = crate::parse(&[]).unwrap().seed;
        let carried: Vec<u64> = planets().iter().filter(|(_, k)| k.is_empty()).map(|&(s, _)| s).collect();
        assert!(carried.contains(&first), "planet {first} is the first game's, and no release carries it");
        assert!(carried.contains(&crate::start_page::Choices::default().seed));
    }

    /// Each ready planet still has what it was chosen for (`Trait`), made or
    /// read as a game on it would be: ignored, as a planet not kept takes a
    /// minute or more to make. Run it when the maker's key moves (a change to
    /// how planets are made):
    /// `cargo test -p isostate-viewer --profile work --bin isostate-viewer -- --ignored still_what`.
    #[test]
    #[ignore]
    fn the_ready_planets_are_still_what_they_are_named_for() {
        let mut lost = Vec::new();
        for r in &READY {
            let area = globeland::area(r.seed, &land_of(r.knobs).unwrap()).unwrap();
            let (holds, line) = r.chosen_for.holds(&Measures::of(r.seed, r.knobs, &area).unwrap());
            eprintln!("planet {}, {}: {line}", r.seed, r.name);
            if !holds {
                lost.push(format!("planet {} is no longer {}: {line}", r.seed, r.name));
            }
        }
        assert!(lost.is_empty(), "{}", lost.join("\n"));
    }

    /// The traits' bounds: a planet with what the chosen one has holds, one
    /// like the most of the 48 does not.
    #[test]
    fn a_trait_holds_where_the_planet_has_it() {
        let plain = Measures { land: 58.0, groups: [22.0, 51.0, 22.0, 5.0, 0.0], mountains: 5.0, highest: 1332.0, lakes: 28.0, largest_lake: 14.0, river: 13.0, coal: 254, ore: 169, masses: 2, largest_mass: 90.0 };
        assert!(Trait::Average.holds(&plain).0);
        for t in [Trait::Mountains, Trait::Lakes, Trait::River, Trait::Strait] {
            assert!(!t.holds(&plain).0, "{t:?}");
        }
        assert!(Trait::Mountains.holds(&Measures { mountains: 22.2, highest: 5024.0, ..plain.clone() }).0);
        assert!(Trait::Lakes.holds(&Measures { lakes: 589.0, ..plain.clone() }).0);
        assert!(Trait::River.holds(&Measures { river: 190.0, ..plain.clone() }).0);
        assert!(Trait::Strait.holds(&Measures { masses: 3, largest_mass: 70.0, ..plain.clone() }).0);
        // (planet 46's own region: three landmasses, but most of the land on one)
        assert!(!Trait::Strait.holds(&Measures { masses: 3, largest_mass: 82.0, ..plain.clone() }).0);
        assert!(!Trait::Average.holds(&Measures { mountains: 35.0, ..plain.clone() }).0);
        assert!(Trait::River.holds(&plain).1.contains("13 m³/s"));
    }

    /// Each ready planet is carried, with its knobs read as the game reads
    /// them: the first game's land is the game's as it comes, a planet with no
    /// knob is the same land, and a region put by hand (none is now) would be
    /// its land and so its file's name. No two are the same region, and each
    /// names itself and says what it is.
    #[test]
    fn the_ready_planets_are_carried_with_their_knobs() {
        assert_eq!(land_of("").unwrap(), GlobeParams::game());
        assert_eq!(planets().len(), 1 + READY.len());
        let mut names = std::collections::HashSet::new();
        for (seed, knobs) in planets() {
            let land = land_of(knobs).unwrap();
            assert_eq!(land == GlobeParams::game(), knobs.is_empty(), "planet {seed}: {knobs:?}");
            assert!(names.insert(globeland::cache_path(seed, &land).unwrap()), "planet {seed} {knobs:?} is carried twice");
        }
        for r in &READY {
            assert!(!r.name.is_empty() && r.name.len() <= 14, "{}", r.name);
            assert!(r.says.split(". ").count() <= 3 && r.says.ends_with('.'), "{}", r.says);
        }
    }
}
