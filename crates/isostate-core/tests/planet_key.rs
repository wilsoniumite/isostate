//! A kept planet is named by the code that makes it (`globeland::maker`,
//! docs/RELEASING.md "The carried planet"): its file's name carries a key of
//! the globe crate, the core's `globeland/planet.rs`, the crates the globe
//! uses and the compiler, taken when the game is built, and not the game's
//! version. The failure that matters is a change that alters planets and not
//! the hashed files: a stale planet would then be read with no word said.
//! These tests hold the hashed set closed:
//!
//! - the key the build took is the key of the code as it stands;
//! - the hashed files are every file of the globe crate's `src` and
//!   `planet.rs`, and every module the globe crate declares is among them;
//! - `planet.rs` reaches nothing of the core but `GlobeParams`'s `settings`
//!   (in the key) and `at` (in the name): no `crate::` path, no other
//!   `super::` name, no other crate than the globe and the standard library
//!   (and serde_json, which writes the key's text), no macro of the core's,
//!   and no method defined outside it on its own types or on `GlobeParams`
//!   but those two;
//! - neither the globe crate nor `planet.rs` reads a file or a variable of
//!   the environment that the key does not hold;
//! - every crate the globe uses is hashed, or named as making no number;
//! - a change of one character of code moves the key, and a comment, a line
//!   broken otherwise, Windows' line endings or the game's version do not.
//!
//! None of these plays a game, so no rule's switch is set.

use std::path::{Path, PathBuf};

use isostate_core::globeland::{self, maker};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read(rel: &str) -> String {
    std::fs::read_to_string(root().join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

/// `planet.rs` as code (comments out), up to its tests, which make no planet.
fn planet_code() -> String {
    let text = read(maker::PLANET_RS);
    let before_tests = text.split("#[cfg(test)]").next().unwrap();
    maker::code(before_tests)
}

fn is_ident(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// The words of `code` that begin a path (`word::`, not itself after `::`).
fn path_roots(code: &str) -> Vec<String> {
    let c: Vec<char> = code.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i + 1 < c.len() {
        if c[i] == ':' && c[i + 1] == ':' {
            let mut s = i;
            while s > 0 && is_ident(c[s - 1]) {
                s -= 1;
            }
            let before = c[..s].iter().rev().find(|ch| !ch.is_whitespace()).copied();
            // (not the middle of a path, nor a method's turbofish, `.collect::<`)
            if s < i && before != Some(':') && before != Some('.') {
                out.push(c[s..i].iter().collect());
            }
            i += 2;
        } else {
            i += 1;
        }
    }
    out.sort();
    out.dedup();
    out
}

/// The macros `code` calls (`word!(`, `word![`, `word!{`).
fn macros(code: &str) -> Vec<String> {
    let c: Vec<char> = code.chars().collect();
    let mut out = Vec::new();
    for i in 1..c.len() {
        if c[i] == '!' && is_ident(c[i - 1]) && matches!(c.get(i + 1), Some('(') | Some('[') | Some('{')) {
            let mut s = i;
            while s > 0 && is_ident(c[s - 1]) {
                s -= 1;
            }
            out.push(c[s..i].iter().collect());
        }
    }
    out.sort();
    out.dedup();
    out
}

/// The names of the public types `code` defines (`pub struct`, `enum`,
/// `type`, `union`): a private one cannot be named, nor so given methods,
/// outside its file.
fn types_defined(code: &str) -> Vec<String> {
    let words: Vec<&str> = code.split(|ch: char| !is_ident(ch)).filter(|w| !w.is_empty()).collect();
    words.windows(3).filter(|w| w[0] == "pub" && matches!(w[1], "struct" | "enum" | "type" | "union")).map(|w| w[2].to_string()).collect()
}

/// Every `impl` block of `code` whose type is one of `types`: the type and
/// the names of the functions in it.
fn impls_of(code: &str, types: &[String]) -> Vec<(String, Vec<String>)> {
    let mut out = Vec::new();
    let b = code.as_bytes();
    let mut at = 0;
    while let Some(k) = code[at..].find("impl") {
        let start = at + k;
        at = start + 4;
        let word_alone = (start == 0 || !is_ident(code[..start].chars().next_back().unwrap())) && code[start + 4..].chars().next().is_some_and(|ch| ch == ' ' || ch == '<');
        if !word_alone {
            continue;
        }
        let Some(open) = code[start..].find('{').map(|o| start + o) else { break };
        let head = &code[start + 4..open];
        if head.contains(';') {
            continue;
        }
        // the type is the last word of the head after `for`, or the head's first type
        let ty_part = head.rsplit_once(" for ").map_or(head, |(_, t)| t);
        let ty_part = ty_part.trim_start();
        let ty_part = if ty_part.starts_with('<') { ty_part.split_once('>').map_or("", |(_, t)| t) } else { ty_part };
        let ty: String = ty_part.trim().split(|ch: char| !is_ident(ch) && ch != ':').next().unwrap_or("").rsplit("::").next().unwrap_or("").to_string();
        // the block, braces matched
        let mut depth = 0;
        let mut end = open;
        for (j, &ch) in b.iter().enumerate().skip(open) {
            match ch {
                b'{' => depth += 1,
                b'}' => {
                    depth -= 1;
                    if depth == 0 {
                        end = j;
                        break;
                    }
                }
                _ => {}
            }
        }
        if types.contains(&ty) {
            let body = &code[open..=end];
            let words: Vec<&str> = body.split(|ch: char| !is_ident(ch)).filter(|w| !w.is_empty()).collect();
            let fns = words.windows(2).filter(|w| w[0] == "fn").map(|w| w[1].to_string()).collect();
            out.push((ty, fns));
        }
    }
    out
}

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            rust_files(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

/// The key the build took is the key of the sources as they are now: the
/// build script read what the tests read, and cargo ran it again after the
/// last change.
#[test]
fn the_build_took_the_key_of_the_code_as_it_stands() {
    let m = maker::maker(&root(), env!("ISOSTATE_PLANET_RUSTC")).unwrap();
    assert_eq!(m.key, globeland::MAKER, "the key the build took is not the key of the files as they stand: {m:?}");
    assert_eq!(m.key.len(), 16);
    assert!(m.rustc.starts_with("rustc "), "{}", m.rustc);
    eprintln!("maker {} from {} files, {:?}, {}", m.key, m.files.len(), m.crates, m.rustc);
}

/// The hashed files are the globe crate's `Cargo.toml`, every file under its
/// `src`, and `planet.rs`; every module the globe's `lib.rs` declares is a
/// file among them, and no module of the globe is taken from elsewhere.
#[test]
fn the_hashed_files_are_the_whole_globe_and_planet_rs() {
    let files = maker::files(&root()).unwrap();
    assert!(files.contains(&format!("{}/Cargo.toml", maker::GLOBE)));
    assert!(files.contains(&maker::PLANET_RS.to_string()));
    let mut all = Vec::new();
    rust_files(&root().join(maker::GLOBE).join("src"), &mut all);
    assert!(all.len() >= 10, "the globe crate has {} files", all.len());
    for p in &all {
        let rel = p.strip_prefix(root()).unwrap().to_string_lossy().replace('\\', "/");
        let rel = rel.trim_start_matches("./").to_string();
        if rel.ends_with(maker::WATCHING.0) {
            continue;
        }
        assert!(files.iter().any(|f| rel.ends_with(f.as_str()) || f.ends_with(rel.as_str())), "{rel} is code of the globe and is not hashed");
    }
    let lib = maker::code(&read(&format!("{}/src/lib.rs", maker::GLOBE)));
    let mut modules = 0;
    for (i, _) in lib.match_indices("mod ") {
        if lib[..i].chars().next_back().is_some_and(is_ident) {
            continue;
        }
        let name: String = lib[i + 4..].chars().take_while(|&ch| is_ident(ch)).collect();
        if lib[i + 4 + name.len()..].starts_with(';') {
            let f = format!("{}/src/{name}.rs", maker::GLOBE);
            assert!(files.contains(&f), "the globe's module {name} is not the hashed {f}");
            modules += 1;
        }
    }
    assert!(modules >= 10, "{modules} modules found in the globe's lib.rs");
    // a module of the globe that lies in a file of its own choosing would be code unhashed
    for p in &all {
        let text = maker::code(&std::fs::read_to_string(p).unwrap());
        assert!(!text.contains("#[path"), "{} takes a module from a path of its own", p.display());
    }
}

/// What only shows the wear is out of the key, and nothing else is: each of
/// its lines stands in the wear as `maker::WATCHING` has it (the last, where
/// the plates' making listens to its hold, where their pictures are shown),
/// one changed or put elsewhere moves the key, and its file is handed the land
/// to read alone, and to the hold nothing.
#[test]
fn what_only_shows_the_wear_is_read_only_and_out_of_the_key() {
    let (file, lines) = maker::WATCHING;
    let wear = read(&format!("{}/src/wear.rs", maker::GLOBE));
    let progress = read(&format!("{}/src/progress.rs", maker::GLOBE));
    for l in lines {
        let there = if l == "crate::wear::shown::stand();" { &progress } else { &wear };
        assert!(there.lines().any(|x| x.trim() == l), "{l:?} is let off the key and is not in the wear, nor where the plates are shown");
    }
    assert!(!maker::files(&root()).unwrap().iter().any(|f| f == file));
    let shown = maker::code(&read(file));
    let head = "pub(super) fn step(p: &Planet, lv: &Level, r: &Routing, to_film: &mut Vec<u32>, grid: (usize, usize), step: (usize, usize), ice_age: bool) {";
    assert!(shown.contains(head), "{file}: `step` takes other than the land to read, or gives something back");
    assert_eq!(shown.matches("pub(super)").count(), 1, "{file} gives the wear more than `step`");
    assert_eq!(shown.matches("&mut ").count(), 1, "{file} writes something other than its own map");
    assert!(!shown.contains("unsafe"));
    assert!(shown.contains("pub(crate) fn stand() {") && shown.matches("pub(crate)").count() == 1, "{file}: `stand` is given something, or gives something back");
    assert_eq!(maker::code(&progress).matches("shown::").count(), 1, "the plates' pictures use what shows the wear for more than to stand still");
    // the wear uses nothing else of it, and its own map nowhere else
    let code = maker::code(&wear);
    assert_eq!((code.matches("shown::").count(), code.matches("to_film").count()), (2, 3), "the wear uses what shows it in more than the lines let off");
}

/// `planet.rs` reaches nothing of the core outside itself but `GlobeParams`,
/// through `settings` (whose answer is written into the key) and `at` (which
/// is in the file's name).
#[test]
fn planet_rs_reaches_nothing_of_the_core_unhashed() {
    let code = planet_code();
    assert!(!code.contains("crate::"), "planet.rs names something of the core by crate::, which the planet's key does not read");
    let supers: Vec<String> = code.match_indices("super::").map(|(i, _)| code[i + 7..].chars().take_while(|&ch| is_ident(ch) || ch == '*' || ch == '{').collect()).collect();
    assert_eq!(supers, vec!["GlobeParams".to_string()], "planet.rs takes something of globeland.rs other than GlobeParams");
    let primitives = ["u8", "u16", "u32", "u64", "u128", "usize", "i8", "i16", "i32", "i64", "i128", "isize", "f32", "f64", "bool", "char", "str"];
    // (matter's crust, and nothing else of matter's: its files are in the key, `maker::MATTER`)
    for (i, _) in code.match_indices("isostate_matter::") {
        assert!(code[i..].starts_with("isostate_matter::crust::"), "planet.rs reaches {} of matter's, which the planet's key does not read", &code[i..(i + 40).min(code.len())]);
    }
    let allowed_roots = ["std", "isostate_globe", "isostate_matter", "serde_json", "flat", "m", "super"].iter().chain(primitives.iter()).copied().collect::<Vec<&str>>();
    for r in path_roots(&code) {
        let lower = r.chars().next().is_some_and(|ch| ch.is_lowercase());
        assert!(!lower || allowed_roots.contains(&r.as_str()), "planet.rs reaches {r}::, which is neither the globe crate nor the standard library");
    }
    let allowed_macros = ["assert", "assert_eq", "assert_ne", "debug_assert", "debug_assert_eq", "env", "eprintln", "format", "matches", "panic", "println", "unreachable", "vec", "write", "writeln"];
    for mac in macros(&code) {
        assert!(allowed_macros.contains(&mac.as_str()), "planet.rs calls the macro {mac}!, which may be the core's or read a file");
    }
    // env! only for the maker's key: not the game's version, nor anything else of the build
    let envs: Vec<&str> = code.match_indices("env!(").map(|(i, _)| &code[i..(i + 29).min(code.len())]).collect();
    assert_eq!(envs, vec!["env!(\"ISOSTATE_PLANET_MAKER\")"], "planet.rs reads something of the build other than the maker's key");
    assert!(!code.contains("CARGO_PKG_VERSION"));
    // no file is read but kept planets and views (`read`, `views_from_bytes`), by `std::fs::read`
    assert!(!code.contains("read_to_string") && !code.contains("File::open"), "planet.rs reads a file other than a kept planet");
}

/// No method that is defined outside `planet.rs`, on its own types or on
/// `GlobeParams`, is called from it but `GlobeParams`'s `settings` and `at`.
/// (Methods are found without being named in a `use`, so a method on `Area`
/// written in another file of the core would be code the key does not read.)
#[test]
fn no_method_of_the_core_outside_planet_rs_is_called_from_it() {
    let code = planet_code();
    let mut types = types_defined(&code);
    types.push("GlobeParams".to_string());
    let mut files = Vec::new();
    rust_files(&root().join("crates/isostate-core/src"), &mut files);
    let mut outside: Vec<(String, String, String)> = Vec::new();
    for f in &files {
        if f.ends_with("planet.rs") && f.parent().is_some_and(|d| d.ends_with("globeland")) {
            continue;
        }
        let text = maker::code(&std::fs::read_to_string(f).unwrap());
        for (ty, fns) in impls_of(&text, &types) {
            for name in fns {
                outside.push((f.file_name().unwrap().to_string_lossy().into_owned(), ty.clone(), name));
            }
        }
    }
    // what is known to be there, so that a new one is looked at
    assert!(outside.iter().any(|(_, t, n)| t == "GlobeParams" && n == "settings"), "{outside:?}");
    assert!(outside.iter().any(|(_, t, n)| t == "Months" && n == "coldest_c"), "{outside:?}");
    for (file, ty, name) in &outside {
        if ty == "GlobeParams" && (name == "settings" || name == "at") {
            continue;
        }
        assert!(!code.contains(&format!(".{name}(")) && !code.contains(&format!("::{name}(")), "planet.rs calls {ty}::{name}, which is written in {file} and is not in the planet's key");
    }
}

/// The globe crate takes nothing in that the key does not hold: no file read
/// into its code, no variable of the environment, no file read when a planet
/// is made (it writes pictures, and reads none).
#[test]
fn the_globe_reads_nothing_the_key_does_not_hold() {
    let mut all = Vec::new();
    rust_files(&root().join(maker::GLOBE).join("src"), &mut all);
    for p in &all {
        let code = maker::code(&std::fs::read_to_string(p).unwrap());
        for bad in ["include!(", "include_str!(", "include_bytes!(", "env!(", "option_env!(", "env::var", "fs::read", "File::open", "read_dir"] {
            assert!(!code.contains(bad), "{} has {bad}: an input to the planet that its key does not hold", p.display());
        }
    }
}

/// Every crate the globe uses is in the key, with what it uses, or is named
/// as making no number of a planet; the globe's own `Cargo.toml` gives no
/// version of its own (it is the workspace's, which a release raises).
#[test]
fn every_crate_the_globe_uses_is_hashed_or_said_to_make_no_number() {
    let lock = read("Cargo.lock");
    let crates = maker::locked(&lock).unwrap();
    let names: Vec<&str> = crates.iter().map(|c| c.split_whitespace().next().unwrap()).collect();
    for n in ["libm", "rand", "rand_core", "rand_pcg"] {
        assert!(names.contains(&n), "{n} is not in the planet's key: {crates:?}");
    }
    for c in &crates {
        assert_eq!(c.split_whitespace().count(), 3, "{c}: a crate without a checksum");
    }
    // the globe's own dependencies, as its Cargo.toml names them
    let toml = read(&format!("{}/Cargo.toml", maker::GLOBE));
    let deps = toml.split("[dependencies]").nth(1).unwrap().split("\n[").next().unwrap();
    let declared: Vec<String> = deps.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')).filter_map(|l| l.split(|ch: char| ch == '=' || ch.is_whitespace()).next()).map(|n| n.replace('-', "_")).collect();
    assert!(declared.len() >= 4, "{declared:?}");
    for d in &declared {
        let hashed = names.iter().any(|n| n.replace('-', "_") == *d);
        let exempt = maker::NOT_IN_THE_KEY.iter().any(|(n, _)| n.replace('-', "_") == *d);
        assert!(hashed || exempt, "the globe uses {d}, which is neither in the planet's key nor said to make no number");
    }
    // each crate let off is one the globe's crates do use, so that the list says nothing stale
    for (n, why) in maker::NOT_IN_THE_KEY {
        assert!(lock.contains(&format!("name = \"{n}\"")), "{n} ({why}) is not in Cargo.lock");
    }
    assert!(!toml.lines().any(|l| l.trim_start().starts_with("version =") || l.trim_start().starts_with("version=")), "the globe's Cargo.toml has a version of its own, which a release would raise and the key would read");
}

/// Rust as the key reads it: comments and the spacing between words do not
/// count, line endings are one, and strings, characters and every other
/// character of code count.
#[test]
fn the_key_reads_code_and_not_comments() {
    let a = "fn f(x: f64) -> f64 {\n    // a comment\n    x * 2.0 /* and another /* nested */ */ + 1.0\n}\n";
    let b = "/// a doc comment\nfn f(x: f64) -> f64 { x * 2.0 + 1.0 }";
    assert_eq!(maker::code(a), maker::code(b));
    assert_eq!(maker::code(a), maker::code(&a.replace('\n', "\r\n")));
    assert_ne!(maker::code(a), maker::code(&a.replace("2.0", "2.5")));
    assert_ne!(maker::code("let ab = 1;"), maker::code("let a b = 1;"));
    // what is in a string, a raw string or a character is code, slashes and all
    for (one, two) in [
        ("let s = \"a // b\"; x", "let s = \"a // c\"; x"),
        ("let s = \"a\\\" // b\"; x", "let s = \"a\\\" // c\"; x"),
        ("let s = r#\"a \" // b\"#; x", "let s = r#\"a \" // c\"#; x"),
        ("let s = br\"a // b\"; x", "let s = br\"a // c\"; x"),
        ("let q = '\"'; let y = 1; // \"", "let q = '\"'; let y = 2; // \""),
        ("let q = '\\''; let y = 1;", "let q = '\\''; let y = 2;"),
        ("fn f<'a>(x: &'a str) -> u8 { b'/' } // 1", "fn f<'a>(x: &'a str) -> u8 { b'*' } // 1"),
        ("let s = \"two  spaces\";", "let s = \"two spaces\";"),
    ] {
        assert_ne!(maker::code(one), maker::code(two), "{one:?} and {two:?} read as the same code");
    }
    assert_eq!(maker::code("let q = '\"'; // a \" quote\nlet y = 1;"), "let q = '\"'; let y = 1;");
    assert_eq!(maker::code("'outer: loop { break 'outer; } // done"), "'outer: loop { break 'outer; }");
}

/// The key moves with one character of the code that makes a planet, and
/// not with a comment, Windows' line endings or the game's version: the
/// hashed files are copied into a folder of their own and changed there.
#[test]
fn one_character_of_code_moves_the_key_and_a_version_does_not() {
    let rustc = env!("ISOSTATE_PLANET_RUSTC");
    let dir = std::env::temp_dir().join(format!("isostate-planet-key-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let files = maker::files(&root()).unwrap();
    for f in files.iter().map(String::as_str).chain(["Cargo.lock", "Cargo.toml"]) {
        let to = dir.join(f);
        std::fs::create_dir_all(to.parent().unwrap()).unwrap();
        std::fs::copy(root().join(f), &to).unwrap();
    }
    let key = |d: &Path| maker::maker(d, rustc).unwrap().key;
    let k0 = key(&dir);
    assert_eq!(k0, globeland::MAKER, "the copy is not the code as built");
    let edit = |rel: &str, f: &dyn Fn(&str) -> String| {
        let p = dir.join(rel);
        let t = std::fs::read_to_string(&p).unwrap();
        std::fs::write(&p, f(&t)).unwrap();
        t
    };
    let lib = format!("{}/src/lib.rs", maker::GLOBE);
    // the game's version raised: the workspace's Cargo.toml, which the key does not read
    let was = edit("Cargo.toml", &|t| t.replacen("version = \"", "version = \"9", 1));
    assert_ne!(was, std::fs::read_to_string(dir.join("Cargo.toml")).unwrap(), "the workspace's version was not found to raise");
    assert_eq!(key(&dir), k0, "raising the game's version moved the planet's key");
    // a comment added, and every line ending made Windows' (or Linux's, whichever it was not)
    edit(&lib, &|t| format!("// a comment of no consequence\n{t}"));
    edit(&maker::PLANET_RS.to_string(), &|t| if t.contains("\r\n") { t.replace("\r\n", "\n") } else { t.replace('\n', "\r\n") });
    assert_eq!(key(&dir), k0, "a comment or the line endings moved the planet's key");
    // one character of code
    let was = edit(&lib, &|t| t.replacen("pub mod area;", "pub   mod\n        area;", 1));
    assert_eq!(key(&dir), k0, "a line broken otherwise moved the key");
    std::fs::write(dir.join(&lib), &was).unwrap();
    edit(maker::PLANET_RS, &|t| t.replacen("MAP_W: usize = 240", "MAP_W: usize = 241", 1));
    assert_ne!(key(&dir), k0, "a change of one character in planet.rs left the key as it was");
    // and a new version of a crate that makes numbers
    std::fs::copy(root().join(maker::PLANET_RS), dir.join(maker::PLANET_RS)).unwrap();
    assert_eq!(key(&dir), k0);
    edit("Cargo.lock", &|t| t.replacen("name = \"libm\"\nversion = \"", "name = \"libm\"\nversion = \"9", 1).replacen("name = \"libm\"\r\nversion = \"", "name = \"libm\"\r\nversion = \"9", 1));
    assert_ne!(key(&dir), k0, "a new version of libm left the key as it was");
    // and another compiler
    std::fs::copy(root().join("Cargo.lock"), dir.join("Cargo.lock")).unwrap();
    assert_eq!(key(&dir), k0);
    assert_ne!(maker::maker(&dir, "rustc 1.0.0 (a 2015-05-15)").unwrap().key, k0);
    let _ = std::fs::remove_dir_all(&dir);
}
