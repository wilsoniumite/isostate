//! The planets a release carries (docs/RELEASING.md). A planet takes about a
//! minute to make, so the game a player starts first would wait that long
//! before its land could be drawn. A marked version therefore carries the
//! planet of the first game ready made, in a folder `planets` beside the
//! program (inside the app on a Mac), and the game reads it from there when
//! the folder of planets beside the saved games does not hold it.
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

/// The planets a release carries, each as the land comes with no knob turned:
/// planet 7, which a game is on when nobody says (`--seed`) and which the
/// start page offers first. Each adds its region (about 20 MB since the region
/// is twice the area, 20 December 2026; 10.3 MB before) and its globe
/// (12.5 MB, already deflated) to the folder, and about a minute to the making
/// of a version.
pub const PLANETS: [u64; 1] = [7];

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
/// rule. The planet is made once for both (`isostate_planet::make_carried`).
/// The planet's views, which the start page's map was drawn from until 20
/// December 2026, are no longer carried: the globe draws the planet now.
pub fn carry(dir: &Path) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let land = GlobeParams::game();
    for seed in PLANETS {
        let file = globeland::cache_path(seed, &land)?.file_name().map(|n| n.to_os_string()).ok_or("a planet's file has no name")?;
        let path = dir.join(&file);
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
        println!("{}", name(&path)?);
        println!("{}", name(&globe)?);
    }
    Ok(())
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
        let dir = std::env::temp_dir().join(format!("isostate-carried-folder-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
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

    /// The first game's planet is carried: the planet a game is on when
    /// nobody says, which is the one the start page offers first.
    #[test]
    fn the_first_games_planet_is_carried() {
        let first = crate::parse(&[]).unwrap().seed;
        assert!(PLANETS.contains(&first), "planet {first} is the first game's, and no release carries it");
        assert!(PLANETS.contains(&crate::start_page::Choices::default().seed));
    }
}
