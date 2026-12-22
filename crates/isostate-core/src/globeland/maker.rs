//! The key of what makes a planet (docs/RELEASING.md, "The carried planet"):
//! a hash of the code a kept planet's file comes from, taken when the game is
//! built, so that a kept planet is read for as long as that code stands and
//! made again as soon as it changes, and never because the game's version was
//! raised.
//!
//! A kept planet's file (`planet.rs`, `cache_path`) holds the region of a
//! planet laid flat, made from the planet's number and its settings by:
//!
//! - the globe crate, every file of it (`crates/isostate-globe/src`, and its
//!   `Cargo.toml`, which says which crates it uses) but what only shows the
//!   wear to a screen (`WATCHING`);
//! - the core's `globeland/planet.rs`, which calls the globe crate, lays the
//!   region flat, draws the small map and writes the file, and calls nothing
//!   else of the core's (the test `tests/planet_key.rs` holds it to that);
//! - of matter's crate, only what `planet.rs` takes from it to lay the
//!   region's deposits (`crust::region`, goods.md, piece 4): the crust's
//!   module and the deposit types it reads, and their two tables (`MATTER`).
//!   The rest of matter (its goods, its compile) makes nothing of a planet,
//!   and hashing it would make every planet again at each change of a recipe;
//! - the crates the globe crate uses that make numbers (the pure-Rust `libm`,
//!   `rand`, `rand_pcg` and what they use), by their versions and checksums
//!   in `Cargo.lock`; the three that make none are left out and say why
//!   (`NOT_IN_THE_KEY`);
//! - the compiler, by its version (`rustc -V`), since its standard library's
//!   sorts and conversions are part of the planet too.
//!
//! The source is read as code: line endings made one (Windows' checkout has
//! two characters where Linux's has one), comments taken out and every run of
//! spaces and line breaks made one space, so that a comment or a line broken
//! differently keeps every planet's name, and the same commit gives the same
//! key on every system. What is in a string is kept as it is.
//!
//! This file is the core's build script's too (`build.rs` reads it as a
//! module of its own), so it uses nothing but the standard library.

use std::path::Path;

/// The globe crate, from the workspace's root.
pub const GLOBE: &str = "crates/isostate-globe";
/// The core's file of the planet's making, from the workspace's root.
pub const PLANET_RS: &str = "crates/isostate-core/src/globeland/planet.rs";
/// What `planet.rs` takes of matter's crate, which a kept region's deposits
/// come from (`isostate_matter::crust::region`): the crust's module, the
/// deposit types it reads, and the tables both build in (`include_str!`).
/// The test `tests/planet_key.rs` holds planet.rs to reaching nothing of
/// matter's but its crust (whose region reads only the deposit types).
pub const MATTER: [&str; 4] = [
    "crates/isostate-matter/src/crust.rs",
    "crates/isostate-matter/src/deposits.rs",
    "crates/isostate-matter/data/crust.toml",
    "crates/isostate-matter/data/deposits.toml",
];

/// The crates the globe crate uses that cannot change a number of a planet,
/// and why: left out of the key, with all they use, so that a new version of
/// one does not make every planet again. Any other crate the globe crate
/// comes to use is in the key by itself.
pub const NOT_IN_THE_KEY: [(&str, &str); 3] = [
    ("rayon", "runs loops on many threads, and every parallel loop of the globe works out each cell's answer on its own and sums in one order, so the planet is the same on any number of threads"),
    ("serde", "names the settings' fields when they are written out, which is in the key as the settings' own text"),
    ("getrandom", "the system's randomness, which a planet never asks for: every random number of a planet comes from a generator seeded by its number"),
];

/// The globe crate's file that only shows a planet's wear to whoever watches
/// it (`isostate_globe::wear::shown`), and the lines of the crate that call
/// it, each as it stands but for its indent. Left out of the key because they
/// read the land as it is worn and write none of it, so that a change of what
/// is shown need not make every planet again: `step` is handed the land by
/// shared references and gives nothing back. Held by the test
/// `a_wear_watched_is_the_same_and_is_seen_after_every_step` (the globe's
/// `tests/watched.rs`): two planets, each watched at every step of its wear,
/// come out in everything they hold as they do unwatched. Any other line, and
/// one of these changed by a character, is in the key.
///
/// The last of the lines is where the plates' making listens to its hold after
/// a picture of it (`isostate_globe::wear::shown::Hold`): it may stand still
/// there, or end with no planet made, and is given nothing of the planet's.
pub const WATCHING: (&str, [&str; 4]) = (
    "crates/isostate-globe/src/wear/shown.rs",
    [
        "pub mod shown;",
        "let mut to_film: Vec<u32> = Vec::new();",
        "shown::step(p, &cur, &rr, &mut to_film, (li + 1, plan.len()), (si + 1, sched.len()), glacial);",
        "crate::wear::shown::stand();",
    ],
);

/// The globe's file `f` without the lines that only show it (`WATCHING`).
fn without_watching(f: &str, text: String) -> String {
    if !f.starts_with(GLOBE) {
        return text;
    }
    text.lines().filter(|l| !WATCHING.1.contains(&l.trim())).collect::<Vec<_>>().join("\n")
}

/// What the key was taken from.
#[derive(Clone, Debug, PartialEq)]
pub struct Maker {
    /// The key, as 16 hexadecimal digits.
    pub key: String,
    /// The files hashed, from the workspace's root, with `/` between folders.
    pub files: Vec<String>,
    /// The crates hashed: name, version and checksum, from `Cargo.lock`.
    pub crates: Vec<String>,
    /// The compiler, as `rustc -V` says.
    pub rustc: String,
}

pub const FNV0: u64 = 0xcbf2_9ce4_8422_2325;

pub fn fnv(bytes: &[u8], mut h: u64) -> u64 {
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x100_0000_01b3);
    }
    h
}

/// The key of the code in the workspace at `root`, compiled by `rustc` (the
/// first line of `rustc -V`).
pub fn maker(root: &Path, rustc: &str) -> Result<Maker, String> {
    let files = files(root)?;
    let lock = std::fs::read_to_string(root.join("Cargo.lock")).map_err(|e| format!("Cargo.lock: {e}"))?;
    let crates = locked(&lock)?;
    let mut h = fnv(b"isostate planet maker 1\n", FNV0);
    for f in &files {
        let text = std::fs::read(root.join(f)).map_err(|e| format!("{f}: {e}"))?;
        let text = String::from_utf8(text).map_err(|e| format!("{f}: {e}"))?;
        h = fnv(f.as_bytes(), h);
        h = fnv(b"\0", h);
        h = fnv(code(&without_watching(f, text)).as_bytes(), h);
        h = fnv(b"\0", h);
    }
    for c in &crates {
        h = fnv(c.as_bytes(), h);
        h = fnv(b"\n", h);
    }
    let rustc = rustc.trim().to_string();
    h = fnv(rustc.as_bytes(), h);
    Ok(Maker { key: format!("{h:016x}"), files, crates, rustc })
}

/// The files hashed, sorted: the globe crate's `Cargo.toml` and every file
/// under its `src`, whatever its kind, but the one that only shows the wear
/// (`WATCHING`), the core's `planet.rs` and what it takes of matter's (`MATTER`).
pub fn files(root: &Path) -> Result<Vec<String>, String> {
    let mut out = vec![format!("{GLOBE}/Cargo.toml"), PLANET_RS.to_string()];
    out.extend(MATTER.iter().map(|f| f.to_string()));
    let mut dirs = vec![format!("{GLOBE}/src")];
    while let Some(d) = dirs.pop() {
        let list = std::fs::read_dir(root.join(&d)).map_err(|e| format!("{d}: {e}"))?;
        for e in list {
            let e = e.map_err(|e| format!("{d}: {e}"))?;
            let name = e.file_name().into_string().map_err(|n| format!("{d}: a file's name is not text: {n:?}"))?;
            let rel = format!("{d}/{name}");
            if e.file_type().map_err(|e| format!("{rel}: {e}"))?.is_dir() {
                dirs.push(rel);
            } else if rel != WATCHING.0 {
                out.push(rel);
            }
        }
    }
    for f in &out {
        if !root.join(f).is_file() {
            return Err(format!("{f} is not there"));
        }
    }
    out.sort();
    Ok(out)
}

/// One `[[package]]` of `Cargo.lock`: name, version, source, checksum and
/// what it uses (each "name" or "name version").
#[derive(Clone, Debug, Default)]
struct Package {
    name: String,
    version: String,
    source: String,
    checksum: String,
    uses: Vec<String>,
}

fn packages(lock: &str) -> Vec<Package> {
    let mut out: Vec<Package> = Vec::new();
    let mut in_uses = false;
    for line in lock.lines() {
        let line = line.trim();
        if line == "[[package]]" {
            out.push(Package::default());
            in_uses = false;
            continue;
        }
        let Some(p) = out.last_mut() else { continue };
        let quoted = |s: &str| s.trim().trim_end_matches(',').trim().trim_matches('"').to_string();
        if in_uses {
            if line.starts_with(']') {
                in_uses = false;
            } else if !line.is_empty() {
                p.uses.push(quoted(line));
            }
        } else if let Some((k, v)) = line.split_once(" = ") {
            match k {
                "name" => p.name = quoted(v),
                "version" => p.version = quoted(v),
                "source" => p.source = quoted(v),
                "checksum" => p.checksum = quoted(v),
                "dependencies" => {
                    let v = v.trim();
                    if v.starts_with('[') && v.ends_with(']') {
                        p.uses.extend(v[1..v.len() - 1].split(',').map(quoted).filter(|s| !s.is_empty()));
                    } else {
                        in_uses = true;
                    }
                }
                _ => {}
            }
        }
    }
    out
}

/// The crates of `Cargo.lock` the globe crate uses, and all they use, less
/// those `NOT_IN_THE_KEY` and all only they use: each as "name version
/// checksum", sorted. Each must come from a registry with a checksum: a crate
/// of the workspace's own among them would be code the key does not read.
pub fn locked(lock: &str) -> Result<Vec<String>, String> {
    let all = packages(lock);
    let find = |dep: &str| -> Result<&Package, String> {
        let mut words = dep.split_whitespace();
        let name = words.next().unwrap_or("");
        let version = words.next();
        let found: Vec<&Package> = all.iter().filter(|p| p.name == name && version.is_none_or(|v| p.version == v)).collect();
        match found.as_slice() {
            [one] => Ok(*one),
            _ => Err(format!("Cargo.lock: {} packages answer to {dep:?}", found.len())),
        }
    };
    let globe = find("isostate-globe")?;
    let mut todo: Vec<&Package> = Vec::new();
    for d in &globe.uses {
        todo.push(find(d)?);
    }
    let mut seen: Vec<String> = Vec::new();
    let mut out = Vec::new();
    while let Some(p) = todo.pop() {
        if NOT_IN_THE_KEY.iter().any(|(n, _)| *n == p.name) {
            continue;
        }
        let line = format!("{} {} {}", p.name, p.version, p.checksum);
        if seen.contains(&line) {
            continue;
        }
        if p.source.is_empty() || p.checksum.is_empty() {
            return Err(format!("the globe crate uses {} {}, which is not a crate from a registry with a checksum: its code is not in the planet's key (globeland/maker.rs)", p.name, p.version));
        }
        seen.push(line.clone());
        out.push(line);
        for d in &p.uses {
            todo.push(find(d)?);
        }
    }
    out.sort();
    Ok(out)
}

/// Rust source as the key reads it: line endings made one, comments out, and
/// every run of spaces and line breaks one space; strings, characters and
/// everything else kept as they are.
pub fn code(text: &str) -> String {
    let c: Vec<char> = text.replace("\r\n", "\n").chars().collect();
    let mut out = String::with_capacity(c.len());
    let ident = |ch: char| ch.is_alphanumeric() || ch == '_';
    let space = |out: &mut String| {
        if !out.is_empty() && !out.ends_with(' ') {
            out.push(' ');
        }
    };
    let mut i = 0;
    while i < c.len() {
        let ch = c[i];
        let next = c.get(i + 1).copied();
        if ch == '/' && next == Some('/') {
            while i < c.len() && c[i] != '\n' {
                i += 1;
            }
            space(&mut out);
        } else if ch == '/' && next == Some('*') {
            // block comments nest in Rust
            let mut depth = 0;
            while i < c.len() {
                if c[i] == '/' && c.get(i + 1) == Some(&'*') {
                    depth += 1;
                    i += 2;
                } else if c[i] == '*' && c.get(i + 1) == Some(&'/') {
                    depth -= 1;
                    i += 2;
                    if depth == 0 {
                        break;
                    }
                } else {
                    i += 1;
                }
            }
            space(&mut out);
        } else if ch.is_whitespace() {
            while i < c.len() && c[i].is_whitespace() {
                i += 1;
            }
            space(&mut out);
        } else if ident(ch) {
            let start = i;
            while i < c.len() && ident(c[i]) {
                i += 1;
            }
            let word: String = c[start..i].iter().collect();
            out.push_str(&word);
            // a raw string: r"..", r#".."#, br"..", cr".."
            if matches!(word.as_str(), "r" | "br" | "cr") {
                let mut j = i;
                while j < c.len() && c[j] == '#' {
                    j += 1;
                }
                if c.get(j) == Some(&'"') {
                    let hashes = j - i;
                    let mut k = j + 1;
                    loop {
                        if k >= c.len() {
                            break;
                        }
                        if c[k] == '"' && (0..hashes).all(|h| c.get(k + 1 + h) == Some(&'#')) {
                            k += 1 + hashes;
                            break;
                        }
                        k += 1;
                    }
                    out.extend(&c[i..k.min(c.len())]);
                    i = k.min(c.len());
                }
            }
        } else if ch == '"' {
            let start = i;
            i += 1;
            while i < c.len() && c[i] != '"' {
                i += if c[i] == '\\' { 2 } else { 1 };
            }
            i = (i + 1).min(c.len());
            out.extend(&c[start..i]);
        } else if ch == '\'' {
            // a character ('a', '\n', '\u{e9}') or a lifetime or label ('a, 'outer)
            let start = i;
            if next == Some('\\') {
                // the quote, the backslash and the character it escapes, then on to the closing quote
                i += 3;
                while i < c.len() && c[i] != '\'' {
                    i += 1;
                }
                i = (i + 1).min(c.len());
            } else if c.get(i + 2) == Some(&'\'') {
                i += 3;
            } else {
                i += 1;
            }
            out.extend(&c[start..i]);
        } else {
            out.push(ch);
            i += 1;
        }
    }
    out.trim_end().to_string()
}
