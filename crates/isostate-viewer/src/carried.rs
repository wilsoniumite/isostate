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

use std::path::{Path, PathBuf};

use isostate_core::globeland::{self, GlobeParams};

/// The planets a release carries, each as the land comes with no knob turned:
/// planet 7, which a game is on when nobody says (`--seed`) and which the
/// start page offers first. Each adds 9.6 MB to the folder and about a minute
/// to the making of a version.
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

/// Make each of a release's planets into `dir`, and print its file's name on
/// a line of its own: what `tools/release.py` packs. A planet whose file is
/// there already and reads whole is left. Nothing is read from the planets
/// kept beside the saved games, which an older build of the same version may
/// have made by another rule.
pub fn carry(dir: &Path) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let land = GlobeParams::game();
    for seed in PLANETS {
        let name = globeland::cache_path(seed, &land)?.file_name().map(|n| n.to_os_string()).ok_or("a planet's file has no name")?;
        let path = dir.join(&name);
        // (the planet's views beside it, for the start page's map of the whole planet: since 0.3.1)
        let views = path.with_extension("views");
        let there = std::fs::read(&path).ok().is_some_and(|b| globeland::from_bytes(&b).is_some()) && std::fs::read(&views).ok().is_some_and(|b| globeland::views_from_bytes(&b).is_some());
        if there {
            eprintln!("planet {seed} is kept already");
        } else {
            eprintln!("making planet {seed}: about a minute on a fast desktop");
            let t = std::time::Instant::now();
            for (file, bytes) in globeland::make_carried(seed, &land)? {
                std::fs::write(dir.join(&file), &bytes).map_err(|e| format!("{}: {e}", dir.join(&file).display()))?;
            }
            eprintln!("planet {seed} made in {:.0} s: {:.1} MB", t.elapsed().as_secs_f64(), std::fs::metadata(&path).map_or(0, |m| m.len()) as f64 / 1e6);
        }
        println!("{}", name.to_string_lossy());
        println!("{}", views.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default());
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
