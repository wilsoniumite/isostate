//! The gauge of elegance: the switches and the numbers chosen by hand in the
//! core, counted from its source at any commit.
//!
//! ```text
//! isostate-core elegance [--at REV] [--against REV] [--items FILE] [--page FILE] [--root DIR]
//! ```
//!
//! Every step toward a stable core is to lower the gauge, and a piece that
//! raises it says why (docs/BACKLOG.md, "The order of work toward a stable
//! core"). The gauge is three counts, added:
//!
//! - **switches**: the true-or-false settings, every `bool` field reached from
//!   `Params` through the structs of settings its fields name;
//! - **numbers in settings**: every number reached the same way (a field of
//!   `f64`, of an integer, an `Option` of one, an array `[f64; N]` as N
//!   numbers, a `Vec` of numbers as one);
//! - **named numbers in the rules' code**: every `const` or `static` of a
//!   number in a rule module of `crates/isostate-core/src`, as many as its
//!   value has numbers (`[0.65, 0.47, 0.26]` is three).
//!
//! It reads the source as text and builds nothing, so the same tool counts
//! today's code and the code of any commit (`--at REV` reads the commit through
//! `git show`; without it, the files on disk). It never runs the island, and a
//! count is the same however often it is made: every list is sorted.
//!
//! What it leaves out, each by a rule and not by a list of names, save the
//! two short lists of modules below ([`READERS`] and [`PLUMBING`]):
//!
//! - code under `#[cfg(test)]` or `#[test]`;
//! - the command line's tools: a module with a command of its own
//!   (`fn main_with_args`), `main.rs`, `cli.rs` and `lib.rs`; the modules
//!   of [`READERS`], which read a finished run and write nothing into one; and
//!   those of [`PLUMBING`], whose numbers are arithmetic's. A rule was sought
//!   first: by reach from `sim.rs` every module reaches every other (the run
//!   reaches the record, the record the sweep), and some rules' modules
//!   (`landform`, `tree`, `transport`) never take the state to change it;
//! - a constant used only where a finished run is read: in a function that
//!   takes a `RunResult` (the years a rule's facts are reported at), or in a
//!   tool;
//! - a constant that is not a number (words, rules' names, lists of kinds);
//!   in a table of words and numbers only the numbers count;
//! - a code, a size, an index or a step: a constant whose type holds `u8`
//!   (the state keeps its kinds as bytes), `usize` or `isize`;
//! - a pattern of bits, written in hex or binary;
//! - a constant computed from another, or a sentinel: a value that names
//!   anything (`i32::MAX`, `BRANCH_GAP * 2.0`, `(1 << KIND_SHIFT) - 1`);
//! - a tolerance of the arithmetic: one number written with an exponent and
//!   smaller than a thousandth (`1e-11`);
//! - a unit or a scale: a whole number of 100 or more whose name ends in a
//!   unit (`_M`, `_M2`, `_S`, or is `METRES`), or a power of two of 256 or more;
//! - the default of a setting: a constant used nowhere but in the impl of a
//!   struct of settings or in `params.rs`, which is counted once, as the
//!   setting.
//!
//! What it cannot see is said on its page (docs/core.md, "The gauge of
//! elegance"): above all, whether a number was chosen by hand, read from a
//! source or fitted, and the numbers written inline in code or kept in the
//! content's data files, which it measures for information and does not count.
//!
//! Beside the gauge, and not in it, two counters are watched, each by a plain
//! rule (since 10 December 2026; docs/core.md, "Two counters"): **rules gated on
//! a year** (a setting or named constant called `from`, `*_from`, `FROM` or
//! `*_FROM` that holds a whole number, and a year from 1500 to 2200 written
//! beside a comparison), and **places naming a good** (a string whose text is
//! the name of one of `data/content.toml`'s goods). They read the same code the
//! gauge reads, and the steps that read the world from its content should make
//! both fall.
//!
//! `--items FILE` writes every item counted, and every item left out with the
//! rule that left it, one to a line with where it stands. `--against REV`
//! counts a second commit and sets the two side by side, item by item.
//! `--page FILE` writes the counts and the difference into the page's section
//! between [`BEGIN`] and [`END`], adding the section at the page's foot if it
//! has none; `ablate --page` keeps the section when it writes the page anew.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;

pub const USAGE: &str = "usage: isostate-core elegance [--at REV] [--against REV] [--items FILE] [--page FILE] [--root DIR]";

/// The core's source, from the repository's root.
pub const SRC: &str = "crates/isostate-core/src";

/// The content's data files, from the repository's root.
pub const DATA: &str = "data";

/// Modules that read a finished run and write nothing into one: the facts a
/// sweep reduces a run to, the standing check, the rulebook's walk, the
/// inspector, the record the viewer draws, the saved game, the viewer's live
/// feed, the panels' timelines of ideas, and the player's edits by hand. Their
/// numbers are the reading's and the player's, not the island's rules. The
/// one list kept by hand: no rule found tells them apart (notes in docs/core.md).
pub const READERS: [&str; 11] = ["facts", "standing", "rulebook", "inspect", "record", "save", "live", "atlas_ideas", "island_ideas", "names", "edits"];

/// Modules of plumbing, whose numbers are arithmetic's and not the island's:
/// the threads' heaps, the random streams, the matrices, the image filters and
/// the helpers that format numbers. Kept by hand with [`READERS`].
pub const PLUMBING: [&str; 5] = ["heaps", "rng", "mat", "ndimage", "util"];

/// The line that begins the page's section.
pub const BEGIN: &str = "<!-- the gauge of elegance: written by `isostate-core elegance --page`, kept by `ablate --page` -->";

/// The line that ends it.
pub const END: &str = "<!-- the end of the gauge of elegance -->";

// ---------------------------------------------------------------- the source

/// The files the gauge reads: the core's source and the content's data, each
/// with its path from the repository's root.
pub struct Tree {
    pub files: Vec<(String, String)>,
}

impl Tree {
    /// The files on disk under `root`: `src` (every `.rs`, at any depth) and
    /// `data` (every `.toml` in it).
    pub fn from_dir(root: &Path, src: &str, data: &str) -> Result<Tree, String> {
        let mut files = Vec::new();
        let mut stack = vec![PathBuf::from(src)];
        while let Some(rel) = stack.pop() {
            let dir = root.join(&rel);
            let entries = std::fs::read_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
            for e in entries {
                let e = e.map_err(|e| format!("{}: {e}", dir.display()))?;
                let name = e.file_name().to_string_lossy().to_string();
                let r = rel.join(&name);
                if e.path().is_dir() {
                    stack.push(r);
                } else if name.ends_with(".rs") {
                    let text = std::fs::read_to_string(e.path()).map_err(|e2| format!("{}: {e2}", e.path().display()))?;
                    files.push((slashed(&r), text));
                }
            }
        }
        if let Ok(entries) = std::fs::read_dir(root.join(data)) {
            for e in entries.flatten() {
                let name = e.file_name().to_string_lossy().to_string();
                if name.ends_with(".toml") && e.path().is_file() {
                    let text = std::fs::read_to_string(e.path()).map_err(|e2| format!("{}: {e2}", e.path().display()))?;
                    files.push((format!("{data}/{name}"), text));
                }
            }
        }
        files.sort();
        Ok(Tree { files })
    }

    /// The same files as they stand at the commit `rev` of the repository at `root`.
    pub fn from_git(root: &Path, rev: &str) -> Result<Tree, String> {
        let list = git(root, &["ls-tree", "-r", "--name-only", rev, "--", SRC, DATA])?;
        let mut files = Vec::new();
        for path in list.lines() {
            let wanted = (path.starts_with(SRC) && path.ends_with(".rs")) || (path.starts_with(&format!("{DATA}/")) && path.ends_with(".toml") && !path[DATA.len() + 1..].contains('/'));
            if wanted {
                files.push((path.to_string(), git(root, &["show", &format!("{rev}:{path}")])?));
            }
        }
        if !files.iter().any(|(p, _)| p.ends_with(".rs")) {
            return Err(format!("no source under {SRC} at {rev}"));
        }
        files.sort();
        Ok(Tree { files })
    }
}

fn slashed(p: &Path) -> String {
    p.components().map(|c| c.as_os_str().to_string_lossy().to_string()).collect::<Vec<_>>().join("/")
}

fn git(root: &Path, args: &[&str]) -> Result<String, String> {
    let out = Command::new("git").arg("-C").arg(root).args(args).output().map_err(|e| format!("git {}: {e}", args.join(" ")))?;
    if !out.status.success() {
        return Err(format!("git {}: {}", args.join(" "), String::from_utf8_lossy(&out.stderr).trim()));
    }
    Ok(String::from_utf8_lossy(&out.stdout).to_string())
}

// ---------------------------------------------------------------- reading Rust

#[derive(Clone, Debug, PartialEq)]
enum Tok {
    Ident(String),
    Num(String),
    Punct(char),
    /// A string, with its text as written between its quotes (a character's is empty).
    Str(String),
    Life,
}

#[derive(Clone, Debug)]
struct T {
    tok: Tok,
    line: usize,
}

/// The tokens of a file of Rust, with their lines, and its doc comments (`///`)
/// by line. Comments and the insides of strings are dropped.
fn lex(text: &str) -> (Vec<T>, BTreeMap<usize, String>) {
    let c: Vec<char> = text.chars().collect();
    let n = c.len();
    let at = |k: usize| if k < n { c[k] } else { '\0' };
    let mut i = 0;
    let mut line = 1;
    let mut out = Vec::new();
    let mut docs = BTreeMap::new();
    while i < n {
        let ch = c[i];
        if ch == '\n' {
            line += 1;
            i += 1;
            continue;
        }
        if ch.is_whitespace() {
            i += 1;
            continue;
        }
        if ch == '/' && at(i + 1) == '/' {
            let s = i;
            while i < n && c[i] != '\n' {
                i += 1;
            }
            let body: String = c[s..i].iter().collect();
            if body.starts_with("///") && !body.starts_with("////") {
                docs.insert(line, body[3..].trim().replace('\t', " "));
            }
            continue;
        }
        if ch == '/' && at(i + 1) == '*' {
            let mut depth = 0;
            while i < n {
                if c[i] == '/' && at(i + 1) == '*' {
                    depth += 1;
                    i += 2;
                } else if c[i] == '*' && at(i + 1) == '/' {
                    depth -= 1;
                    i += 2;
                    if depth == 0 {
                        break;
                    }
                } else {
                    if c[i] == '\n' {
                        line += 1;
                    }
                    i += 1;
                }
            }
            continue;
        }
        // raw strings: r"..", r#".."#, br".."
        if ch == 'r' || (ch == 'b' && at(i + 1) == 'r') {
            let mut j = if ch == 'b' { i + 2 } else { i + 1 };
            let mut hashes = 0;
            while at(j) == '#' {
                hashes += 1;
                j += 1;
            }
            if at(j) == '"' {
                let l0 = line;
                j += 1;
                let s0 = j;
                let mut s1 = n;
                loop {
                    if j >= n {
                        break;
                    }
                    if c[j] == '\n' {
                        line += 1;
                    }
                    if c[j] == '"' && (1..=hashes).all(|h| at(j + h) == '#') {
                        s1 = j;
                        j += 1 + hashes;
                        break;
                    }
                    j += 1;
                }
                out.push(T { tok: Tok::Str(c[s0..s1.min(n)].iter().collect()), line: l0 });
                i = j;
                continue;
            }
        }
        if ch == '"' || (ch == 'b' && at(i + 1) == '"') {
            let l0 = line;
            i += if ch == 'b' { 2 } else { 1 };
            let s0 = i;
            while i < n && c[i] != '"' {
                if c[i] == '\\' {
                    i += 1;
                }
                if i < n && c[i] == '\n' {
                    line += 1;
                }
                i += 1;
            }
            let text: String = c[s0.min(n)..i.min(n)].iter().collect();
            i += 1;
            out.push(T { tok: Tok::Str(text), line: l0 });
            continue;
        }
        if ch == '\'' || (ch == 'b' && at(i + 1) == '\'') {
            let q = if ch == 'b' { i + 1 } else { i };
            if at(q + 1) == '\\' {
                let mut j = q + 2;
                while j < n && c[j] != '\'' {
                    j += 1;
                }
                out.push(T { tok: Tok::Str(String::new()), line });
                i = j + 1;
                continue;
            }
            if at(q + 2) == '\'' {
                out.push(T { tok: Tok::Str(String::new()), line });
                i = q + 3;
                continue;
            }
            // a lifetime
            let mut j = q + 1;
            while j < n && (c[j].is_alphanumeric() || c[j] == '_') {
                j += 1;
            }
            out.push(T { tok: Tok::Life, line });
            i = j;
            continue;
        }
        if ch.is_ascii_digit() {
            let s = i;
            if ch == '0' && matches!(at(i + 1), 'x' | 'o' | 'b') {
                i += 2;
                while i < n && (c[i].is_ascii_alphanumeric() || c[i] == '_') {
                    i += 1;
                }
            } else {
                while i < n && (c[i].is_ascii_digit() || c[i] == '_') {
                    i += 1;
                }
                if at(i) == '.' && at(i + 1).is_ascii_digit() {
                    i += 1;
                    while i < n && (c[i].is_ascii_digit() || c[i] == '_') {
                        i += 1;
                    }
                } else if at(i) == '.' && at(i + 1) != '.' && !(at(i + 1).is_alphabetic() || at(i + 1) == '_') {
                    i += 1;
                }
                if matches!(at(i), 'e' | 'E') && (at(i + 1).is_ascii_digit() || (matches!(at(i + 1), '+' | '-') && at(i + 2).is_ascii_digit())) {
                    i += 2;
                    while i < n && (c[i].is_ascii_digit() || c[i] == '_') {
                        i += 1;
                    }
                }
                while i < n && (c[i].is_ascii_alphanumeric() || c[i] == '_') {
                    i += 1;
                }
            }
            out.push(T { tok: Tok::Num(c[s..i].iter().collect()), line });
            continue;
        }
        if ch.is_alphabetic() || ch == '_' {
            let s = i;
            while i < n && (c[i].is_alphanumeric() || c[i] == '_') {
                i += 1;
            }
            out.push(T { tok: Tok::Ident(c[s..i].iter().collect()), line });
            continue;
        }
        out.push(T { tok: Tok::Punct(ch), line });
        i += 1;
    }
    (out, docs)
}

fn is_p(t: &T, ch: char) -> bool {
    t.tok == Tok::Punct(ch)
}

fn is_id(t: &T, s: &str) -> bool {
    matches!(&t.tok, Tok::Ident(x) if x == s)
}

fn ident(t: &T) -> Option<&str> {
    match &t.tok {
        Tok::Ident(x) => Some(x),
        _ => None,
    }
}

/// The index of the bracket that closes the one at `k` (`(`, `[` or `{`), or the last token.
fn closing(ts: &[T], k: usize) -> usize {
    let mut depth = 0i32;
    for (j, t) in ts.iter().enumerate().skip(k) {
        match t.tok {
            Tok::Punct('(') | Tok::Punct('[') | Tok::Punct('{') => depth += 1,
            Tok::Punct(')') | Tok::Punct(']') | Tok::Punct('}') => {
                depth -= 1;
                if depth == 0 {
                    return j;
                }
            }
            _ => {}
        }
    }
    ts.len().saturating_sub(1)
}

/// The tokens with every item under `#[cfg(test)]` or `#[test]` taken out; a
/// file that says `#![cfg(test)]` is all test.
fn without_tests(ts: Vec<T>) -> Vec<T> {
    let mut out = Vec::with_capacity(ts.len());
    let mut k = 0;
    while k < ts.len() {
        if is_p(&ts[k], '#') && k + 1 < ts.len() {
            let inner = is_p(&ts[k + 1], '!');
            let open = if inner { k + 2 } else { k + 1 };
            if open < ts.len() && is_p(&ts[open], '[') {
                let close = closing(&ts, open);
                let body = &ts[open + 1..close];
                let test = (body.len() == 1 && is_id(&body[0], "test"))
                    || (body.len() == 4 && is_id(&body[0], "cfg") && is_p(&body[1], '(') && is_id(&body[2], "test") && is_p(&body[3], ')'));
                if test && inner {
                    return Vec::new();
                }
                if test {
                    // the item that follows: to its first `;` or its body's closing brace
                    let mut j = close + 1;
                    while j < ts.len() {
                        if is_p(&ts[j], '#') && j + 1 < ts.len() && is_p(&ts[j + 1], '[') {
                            j = closing(&ts, j + 1) + 1;
                            continue;
                        }
                        if is_p(&ts[j], ';') {
                            break;
                        }
                        if is_p(&ts[j], '{') {
                            j = closing(&ts, j);
                            break;
                        }
                        if is_p(&ts[j], '(') || is_p(&ts[j], '[') {
                            j = closing(&ts, j);
                        }
                        j += 1;
                    }
                    k = j + 1;
                    continue;
                }
            }
        }
        out.push(ts[k].clone());
        k += 1;
    }
    out
}

const NUMERIC: [&str; 14] = ["f64", "f32", "i8", "i16", "i32", "i64", "i128", "isize", "u8", "u16", "u32", "u64", "u128", "usize"];

fn numeric(s: &str) -> bool {
    NUMERIC.contains(&s)
}

/// The type's tokens as written, with spaces only after `;` and `,`.
fn type_text(ts: &[T]) -> String {
    let mut s = String::new();
    for t in ts {
        match &t.tok {
            Tok::Ident(x) | Tok::Num(x) => {
                if s.ends_with(|c: char| c.is_alphanumeric() || c == '_') {
                    s.push(' ');
                }
                s.push_str(x);
            }
            Tok::Punct(c) => {
                s.push(*c);
                if *c == ';' || *c == ',' {
                    s.push(' ');
                }
            }
            Tok::Str(_) => s.push_str("\"..\""),
            Tok::Life => s.push_str("'_"),
        }
    }
    s
}

/// The value of a Rust number as written (`4.0e6`, `10_000`, `0.3f32`), if it is one.
fn parse_number(s: &str) -> Option<f64> {
    let s = s.replace('_', "");
    if let Some(h) = s.strip_prefix("0x") {
        return i64::from_str_radix(h, 16).ok().map(|v| v as f64);
    }
    let mut s = s.as_str();
    for suffix in ["f64", "f32", "usize", "isize", "u128", "i128", "u64", "i64", "u32", "i32", "u16", "i16", "u8", "i8"] {
        if let Some(t) = s.strip_suffix(suffix) {
            s = t;
            break;
        }
    }
    s.parse::<f64>().ok()
}

// ---------------------------------------------------------------- what a file holds

#[derive(Clone, Debug)]
struct Const {
    name: String,
    module: String,
    file: String,
    line: usize,
    /// The impl, then the fn, it stands in, if any.
    within: Vec<String>,
    ty: Vec<T>,
    value: Vec<T>,
    doc: String,
}

#[derive(Clone, Debug)]
struct Field {
    name: String,
    ty: Vec<T>,
    line: usize,
    skip: bool,
    doc: String,
}

#[derive(Clone, Debug)]
struct Struct {
    name: String,
    module: String,
    file: String,
    fields: Vec<Field>,
}

/// One use of a name: the file, the module and the impl it stands in.
#[derive(Clone, Debug)]
struct Use {
    module: String,
    imp: Option<String>,
    /// In a function that reads a finished run (it takes a `RunResult`).
    reading: bool,
}

#[derive(Default)]
struct Read {
    consts: Vec<Const>,
    structs: Vec<Struct>,
    enums: BTreeSet<String>,
    uses: HashMap<String, Vec<Use>>,
    /// The numbers written inline in code, outside constants: value, module, impl.
    inline: Vec<(String, String, Option<String>)>,
    /// Years a comparison is made with ([`year_compared`]), outside a reading
    /// of a finished run: the year, its module, and where it stands.
    years: Vec<(String, String, String)>,
    /// Every string in code, constants' values too, outside a reading of a
    /// finished run: its text, its module, and where it stands.
    strings: Vec<(String, String, String)>,
    tools: BTreeSet<String>,
}

/// The earliest and the latest year of the calendar the counters read as a year.
const YEARS: (i64, i64) = (1500, 2200);

/// Whether the number at `k` is a year of the calendar compared with: a whole
/// number from 1500 to 2200, with `<`, `>`, `<=`, `>=`, `==` or `!=` just
/// before or just after it (`year >= 1901`, `1900 < y`).
fn year_compared(ts: &[T], k: usize) -> bool {
    let Tok::Num(x) = &ts[k].tok else { return false };
    if !x.chars().all(|c| c.is_ascii_digit() || c == '_') || !x.replace('_', "").parse::<i64>().is_ok_and(|y| (YEARS.0..=YEARS.1).contains(&y)) {
        return false;
    }
    let p = |j: usize, ch: char| ts.get(j).is_some_and(|t| is_p(t, ch));
    // before: `<` or `>` (not `->` or `=>`), or `=` after `<`, `>`, `=` or `!`
    let before = k >= 1
        && (((p(k - 1, '<') || p(k - 1, '>')) && !(k >= 2 && (p(k - 2, '-') || p(k - 2, '='))))
            || (p(k - 1, '=') && k >= 2 && (p(k - 2, '<') || p(k - 2, '>') || p(k - 2, '=') || p(k - 2, '!'))));
    // after: `<` or `>`, or `==` or `!=`
    let after = p(k + 1, '<') || p(k + 1, '>') || ((p(k + 1, '=') || p(k + 1, '!')) && p(k + 2, '='));
    before || after
}

/// A file's module path: `crates/isostate-core/src/ages/births.rs` is `ages::births`.
fn module_of(path: &str) -> String {
    let rel = path.strip_prefix("src/").or_else(|| path.rsplit_once("/src/").map(|(_, r)| r)).unwrap_or(path);
    let rel = rel.strip_suffix(".rs").unwrap_or(rel);
    let rel = rel.strip_suffix("/mod").unwrap_or(rel);
    rel.replace('/', "::")
}

/// The doc comment just above `line`, its lines joined.
fn doc_above(docs: &BTreeMap<usize, String>, line: usize) -> String {
    let mut lines = Vec::new();
    let mut l = line;
    while l > 1 {
        l -= 1;
        match docs.get(&l) {
            Some(d) => lines.push(d.clone()),
            None => break,
        }
    }
    lines.reverse();
    lines.join(" ").trim().to_string()
}

/// The first line of the item: back over `pub`, `pub(crate)` and attributes.
fn item_start(ts: &[T], mut k: usize) -> usize {
    loop {
        if k >= 1 && is_id(&ts[k - 1], "pub") {
            k -= 1;
        } else if k >= 4 && is_p(&ts[k - 1], ')') && is_id(&ts[k - 4], "pub") {
            k -= 4;
        } else if k >= 2 && is_p(&ts[k - 1], ']') {
            // back to the attribute's `#`
            let mut depth = 0i32;
            let mut j = k - 1;
            loop {
                if is_p(&ts[j], ']') {
                    depth += 1;
                } else if is_p(&ts[j], '[') {
                    depth -= 1;
                    if depth == 0 {
                        break;
                    }
                }
                if j == 0 {
                    return k;
                }
                j -= 1;
            }
            if j >= 1 && is_p(&ts[j - 1], '#') {
                k = j - 1;
            } else {
                return k;
            }
        } else {
            return k;
        }
    }
}

fn read_file(path: &str, text: &str, r: &mut Read) {
    let module = module_of(path);
    let (ts, docs) = lex(text);
    let ts = without_tests(ts);
    let top = module.split("::").next().unwrap_or("");
    if module == "main" || module == "cli" || module == "lib" || READERS.contains(&top) || PLUMBING.contains(&top) {
        r.tools.insert(module.clone());
    }
    for w in ts.windows(2) {
        if is_id(&w[0], "fn") && is_id(&w[1], "main_with_args") {
            r.tools.insert(module.clone());
        }
    }
    // scopes: what each open brace is, and the header waiting for its brace
    enum Scope {
        Impl(String),
        /// A function, and whether it reads a finished run.
        Fn(String, bool),
        Mod(String),
        Other,
    }
    let mut stack: Vec<Scope> = Vec::new();
    let mut pending: Option<Scope> = None;
    let mut k = 0;
    while k < ts.len() {
        let t = &ts[k];
        let imp = || {
            stack.iter().rev().find_map(|s| match s {
                Scope::Impl(n) => Some(n.clone()),
                _ => None,
            })
        };
        let reading = || stack.iter().any(|s| matches!(s, Scope::Fn(_, true)));
        match &t.tok {
            Tok::Punct('{') => {
                stack.push(pending.take().unwrap_or(Scope::Other));
                k += 1;
                continue;
            }
            Tok::Punct('}') => {
                stack.pop();
                k += 1;
                continue;
            }
            Tok::Punct(';') => {
                pending = None;
                k += 1;
                continue;
            }
            Tok::Ident(x) if x == "impl" && !(k >= 1 && (is_p(&ts[k - 1], '(') || is_p(&ts[k - 1], ',') || is_p(&ts[k - 1], '>') || is_p(&ts[k - 1], ':') || is_p(&ts[k - 1], '&') || is_id(&ts[k - 1], "dyn") || is_p(&ts[k - 1], '='))) => {
                // impl<..> [Trait for] Type [where ..] {
                let mut j = k + 1;
                let mut angle = 0i32;
                let mut name = String::new();
                while j < ts.len() && !(angle == 0 && (is_p(&ts[j], '{') || is_p(&ts[j], ';'))) {
                    match &ts[j].tok {
                        Tok::Punct('<') => angle += 1,
                        Tok::Punct('>') => angle -= 1,
                        Tok::Ident(w) if angle == 0 && w == "for" => name.clear(),
                        Tok::Ident(w) if angle == 0 && w == "where" => break,
                        Tok::Ident(w) if angle == 0 => name = w.clone(),
                        _ => {}
                    }
                    j += 1;
                }
                pending = Some(Scope::Impl(name));
                k += 1;
                continue;
            }
            Tok::Ident(x) if x == "fn" => {
                if let Some(n) = ts.get(k + 1).and_then(ident) {
                    // its signature, to its body or its `;`
                    let mut j = k + 2;
                    let mut reads = false;
                    while j < ts.len() && !is_p(&ts[j], '{') && !is_p(&ts[j], ';') {
                        reads |= is_id(&ts[j], "RunResult");
                        j += 1;
                    }
                    pending = Some(Scope::Fn(n.to_string(), reads));
                }
                k += 1;
                continue;
            }
            Tok::Ident(x) if x == "enum" => {
                if let Some(n) = ts.get(k + 1).and_then(ident) {
                    r.enums.insert(n.to_string());
                }
                pending = Some(Scope::Other);
                k += 1;
                continue;
            }
            Tok::Ident(x) if x == "mod" => {
                if let Some(n) = ts.get(k + 1).and_then(ident) {
                    pending = Some(Scope::Mod(n.to_string()));
                }
                k += 1;
                continue;
            }
            Tok::Ident(x) if x == "struct" => {
                let Some(name) = ts.get(k + 1).and_then(ident).map(str::to_string) else {
                    k += 1;
                    continue;
                };
                let mut j = k + 2;
                let mut angle = 0i32;
                while j < ts.len() && !(angle == 0 && (is_p(&ts[j], '{') || is_p(&ts[j], ';') || is_p(&ts[j], '('))) {
                    if is_p(&ts[j], '<') {
                        angle += 1;
                    } else if is_p(&ts[j], '>') {
                        angle -= 1;
                    }
                    j += 1;
                }
                if j < ts.len() && is_p(&ts[j], '{') {
                    let end = closing(&ts, j);
                    let fields = read_fields(&ts[j + 1..end], &docs);
                    r.structs.push(Struct { name, module: module.clone(), file: path.to_string(), fields });
                    k = end + 1;
                } else if j < ts.len() && is_p(&ts[j], '(') {
                    k = closing(&ts, j) + 1;
                } else {
                    k = j;
                }
                continue;
            }
            Tok::Ident(x)
                if (x == "const" || x == "static")
                    && !(k >= 1 && (is_p(&ts[k - 1], '*') || is_p(&ts[k - 1], '<') || is_p(&ts[k - 1], ',') || is_p(&ts[k - 1], '&')))
                    && ts.get(k + 1).and_then(ident).is_some_and(|n| n != "fn" && n != "unsafe" && n != "_") =>
            {
                let mut j = k + 1;
                if is_id(&ts[j], "mut") {
                    j += 1;
                }
                let name = ident(&ts[j]).unwrap_or("").to_string();
                if j + 1 < ts.len() && is_p(&ts[j + 1], ':') {
                    // the type, to `=` outside brackets
                    let ty0 = j + 2;
                    let mut e = ty0;
                    let mut depth = 0i32;
                    while e < ts.len() && !(depth == 0 && (is_p(&ts[e], '=') || is_p(&ts[e], ';'))) {
                        match ts[e].tok {
                            Tok::Punct('<') | Tok::Punct('(') | Tok::Punct('[') => depth += 1,
                            Tok::Punct('>') | Tok::Punct(')') | Tok::Punct(']') => depth -= 1,
                            _ => {}
                        }
                        e += 1;
                    }
                    let ty = ts[ty0..e.min(ts.len())].to_vec();
                    let mut v = e + 1;
                    let v0 = v;
                    let mut depth = 0i32;
                    while v < ts.len() && !(depth == 0 && is_p(&ts[v], ';')) {
                        match ts[v].tok {
                            Tok::Punct('(') | Tok::Punct('[') | Tok::Punct('{') => depth += 1,
                            Tok::Punct(')') | Tok::Punct(']') | Tok::Punct('}') => depth -= 1,
                            _ => {}
                        }
                        v += 1;
                    }
                    let value = if e < ts.len() && is_p(&ts[e], '=') { ts[v0.min(ts.len())..v.min(ts.len())].to_vec() } else { Vec::new() };
                    // the counters read a constant's value as they read code
                    if !reading() && e < ts.len() && is_p(&ts[e], '=') {
                        for j in v0.min(ts.len())..v.min(ts.len()) {
                            match &ts[j].tok {
                                Tok::Str(x) => r.strings.push((x.clone(), module.clone(), format!("{path}:{}", ts[j].line))),
                                Tok::Num(x) if year_compared(&ts, j) => r.years.push((x.clone(), module.clone(), format!("{path}:{}", ts[j].line))),
                                _ => {}
                            }
                        }
                    }
                    for u in &value {
                        if let Tok::Ident(w) = &u.tok {
                            r.uses.entry(w.clone()).or_default().push(Use { module: module.clone(), imp: imp(), reading: reading() });
                        }
                    }
                    let within = stack
                        .iter()
                        .filter_map(|s| match s {
                            Scope::Impl(n) | Scope::Fn(n, _) | Scope::Mod(n) => Some(n.clone()),
                            Scope::Other => None,
                        })
                        .collect();
                    let doc = doc_above(&docs, ts[item_start(&ts, k)].line);
                    r.consts.push(Const { name, module: module.clone(), file: path.to_string(), line: t.line, within, ty, value, doc });
                    k = v + 1;
                    continue;
                }
                k += 1;
                continue;
            }
            Tok::Ident(x) => {
                r.uses.entry(x.clone()).or_default().push(Use { module: module.clone(), imp: imp(), reading: reading() });
            }
            Tok::Num(x) => {
                if !reading() {
                    r.inline.push((x.clone(), module.clone(), imp()));
                    if year_compared(&ts, k) {
                        r.years.push((x.clone(), module.clone(), format!("{path}:{}", t.line)));
                    }
                }
            }
            Tok::Str(x) => {
                if !reading() {
                    r.strings.push((x.clone(), module.clone(), format!("{path}:{}", t.line)));
                }
            }
            _ => {}
        }
        // attributes carry no numbers of the rules: step over them whole
        if is_p(t, '#') && k + 1 < ts.len() && (is_p(&ts[k + 1], '[') || (is_p(&ts[k + 1], '!') && k + 2 < ts.len() && is_p(&ts[k + 2], '['))) {
            let open = if is_p(&ts[k + 1], '[') { k + 1 } else { k + 2 };
            k = closing(&ts, open) + 1;
            continue;
        }
        k += 1;
    }
}

/// The named fields of a struct's body.
fn read_fields(ts: &[T], docs: &BTreeMap<usize, String>) -> Vec<Field> {
    let mut fields = Vec::new();
    let mut k = 0;
    let mut skip = false;
    let mut first: Option<usize> = None;
    while k < ts.len() {
        if is_p(&ts[k], '#') && k + 1 < ts.len() && is_p(&ts[k + 1], '[') {
            let close = closing(ts, k + 1);
            let body = &ts[k + 2..close];
            if body.first().is_some_and(|t| is_id(t, "serde")) && body.iter().any(|t| is_id(t, "skip")) {
                skip = true;
            }
            first.get_or_insert(ts[k].line);
            k = close + 1;
            continue;
        }
        if is_id(&ts[k], "pub") {
            first.get_or_insert(ts[k].line);
            k += 1;
            if k < ts.len() && is_p(&ts[k], '(') {
                k = closing(ts, k) + 1;
            }
            continue;
        }
        if let Some(name) = ident(&ts[k]) {
            if k + 1 < ts.len() && is_p(&ts[k + 1], ':') {
                let line = ts[k].line;
                let mut e = k + 2;
                let mut depth = 0i32;
                while e < ts.len() && !(depth == 0 && is_p(&ts[e], ',')) {
                    match ts[e].tok {
                        Tok::Punct('<') | Tok::Punct('(') | Tok::Punct('[') => depth += 1,
                        Tok::Punct('>') | Tok::Punct(')') | Tok::Punct(']') => depth -= 1,
                        _ => {}
                    }
                    e += 1;
                }
                let doc = doc_above(docs, first.unwrap_or(line));
                fields.push(Field { name: name.to_string(), ty: ts[k + 2..e].to_vec(), line, skip, doc });
                skip = false;
                first = None;
                k = e + 1;
                continue;
            }
        }
        k += 1;
    }
    fields
}

// ---------------------------------------------------------------- the count

/// What an item is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    /// A true-or-false setting.
    Switch,
    /// A number in the settings.
    Setting,
    /// A named number in the rules' code.
    Constant,
    /// A choice among kinds in the settings (an enum): listed, not counted.
    Choice,
    /// Left out, with the rule that left it.
    Left,
}

impl Kind {
    pub fn as_str(self) -> &'static str {
        match self {
            Kind::Switch => "switch",
            Kind::Setting => "setting",
            Kind::Constant => "constant",
            Kind::Choice => "choice",
            Kind::Left => "left",
        }
    }
}

/// One thing counted, or left out.
#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub kind: Kind,
    /// Its name: a setting's dotted path (`canals.cost`), a constant's module and name (`courses::WATER`).
    pub key: String,
    /// How many numbers it is in the gauge (0 for an item not counted).
    pub count: usize,
    /// Where it stands: its file from the repository's root, and its line.
    pub at: String,
    /// Its type (a setting) or its value as written (a constant).
    pub value: String,
    /// Why it is left out, or a word on how it is counted.
    pub note: String,
    /// Its doc comment, if it has one.
    pub doc: String,
}

/// A count of the source.
#[derive(Clone, Debug, Default)]
pub struct Gauge {
    pub items: Vec<Item>,
    /// The numbers written inline in the rules' code, outside constants and
    /// settings, other than 0, 1, 2, 0.5, 12 and 100: measured, not counted.
    pub inline: usize,
    /// The numbers in the content's data files (`data/*.toml`, the words left out): measured, not counted.
    pub data: usize,
    /// Rules gated on a year of the calendar ([`count`] says the rule): watched, not counted.
    pub year_gates: Vec<Place>,
    /// Places in the rules' code that name one of the content's goods: watched, not counted.
    pub goods_named: Vec<Place>,
    /// The content's goods, by name (`data/content.toml`'s `goods`).
    pub goods: Vec<String>,
}

/// One place a counter watches: what stands there, and where.
#[derive(Clone, Debug, PartialEq)]
pub struct Place {
    pub what: String,
    /// Its file from the repository's root, and its line.
    pub at: String,
}

impl Gauge {
    /// The goods the rules' code names, each once.
    pub fn goods_in_code(&self) -> BTreeSet<&str> {
        self.goods_named.iter().map(|p| p.what.split('"').nth(1).unwrap_or("")).collect()
    }
}

/// The goods' names in a file in the form of `data/content.toml`: each line
/// of its `goods` that begins `{ name = "`.
fn goods_of(text: &str) -> Vec<String> {
    text.lines()
        .filter_map(|l| {
            let t = l.trim_start().strip_prefix('{')?.trim_start().strip_prefix("name")?.trim_start().strip_prefix('=')?.trim_start().strip_prefix('"')?;
            t.split('"').next().map(str::to_string)
        })
        .collect()
}

/// Whether a setting or a named constant is the year a rule begins: its own
/// name is `from`, or ends in `_from` (`FROM`, `_FROM` for a constant), and it
/// holds a whole number (a setting's type is an integer, or an `Option` of
/// one; a constant's value is a year from 1500 to 2200).
fn begins_in_a_year(i: &Item) -> bool {
    let own = i.key.rsplit(['.', ':']).next().unwrap_or("");
    let named = own == "from" || own.ends_with("_from") || own == "FROM" || own.ends_with("_FROM");
    named
        && match i.kind {
            Kind::Setting => ["i64", "i32", "i16", "u32", "u16"].iter().any(|t| i.value.trim_start_matches("Option<").trim_end_matches('>') == *t),
            Kind::Constant => i.value.replace('_', "").parse::<i64>().is_ok_and(|y| (YEARS.0..=YEARS.1).contains(&y)),
            _ => false,
        }
}

impl Gauge {
    pub fn switches(&self) -> usize {
        self.sum(Kind::Switch)
    }
    pub fn settings(&self) -> usize {
        self.sum(Kind::Setting)
    }
    pub fn constants(&self) -> usize {
        self.sum(Kind::Constant)
    }
    /// The gauge: switches, numbers in settings and named numbers, added.
    pub fn total(&self) -> usize {
        self.switches() + self.settings() + self.constants()
    }
    fn sum(&self, k: Kind) -> usize {
        self.items.iter().filter(|i| i.kind == k).map(|i| i.count).sum()
    }
    /// The items the gauge counts, by name.
    pub fn counted(&self) -> BTreeMap<&str, &Item> {
        self.items.iter().filter(|i| matches!(i.kind, Kind::Switch | Kind::Setting | Kind::Constant)).map(|i| (i.key.as_str(), i)).collect()
    }
}

/// How many numbers a constant's value holds: an array or a tuple is the sum
/// of its elements, `[x; N]` is x, anything else is one if it has a number.
fn leaves(v: &[T]) -> usize {
    let v = if v.first().is_some_and(|t| is_p(t, '&')) { &v[1..] } else { v };
    if v.is_empty() {
        return 0;
    }
    let wrapped = (is_p(&v[0], '[') || is_p(&v[0], '(')) && closing(v, 0) == v.len() - 1;
    if wrapped {
        let inner = &v[1..v.len() - 1];
        let mut parts: Vec<&[T]> = Vec::new();
        let mut depth = 0i32;
        let mut s = 0;
        let mut repeat = false;
        for (j, t) in inner.iter().enumerate() {
            match t.tok {
                Tok::Punct('(') | Tok::Punct('[') | Tok::Punct('{') => depth += 1,
                Tok::Punct(')') | Tok::Punct(']') | Tok::Punct('}') => depth -= 1,
                Tok::Punct(',') if depth == 0 => {
                    parts.push(&inner[s..j]);
                    s = j + 1;
                }
                Tok::Punct(';') if depth == 0 && is_p(&v[0], '[') => {
                    repeat = true;
                    parts.push(&inner[s..j]);
                    s = inner.len();
                    break;
                }
                _ => {}
            }
        }
        if s < inner.len() {
            parts.push(&inner[s..]);
        }
        if repeat || parts.len() > 1 || is_p(&v[0], '[') {
            return parts.iter().map(|p| leaves(p)).sum();
        }
        return leaves(inner);
    }
    // a struct written out, `Setting { name: "..", default: 1000.0, .. }`: its fields
    if v.len() >= 3 && ident(&v[0]).is_some() && is_p(&v[1], '{') && closing(v, 1) == v.len() - 1 {
        let inner = &v[2..v.len() - 1];
        let mut sum = 0;
        let mut depth = 0i32;
        let mut s = 0;
        for j in 0..=inner.len() {
            let end = j == inner.len();
            if !end {
                match inner[j].tok {
                    Tok::Punct('(') | Tok::Punct('[') | Tok::Punct('{') => depth += 1,
                    Tok::Punct(')') | Tok::Punct(']') | Tok::Punct('}') => depth -= 1,
                    _ => {}
                }
            }
            if end || (depth == 0 && is_p(&inner[j], ',')) {
                let part = &inner[s..j];
                let part = if part.len() >= 2 && ident(&part[0]).is_some() && is_p(&part[1], ':') && !part.get(2).is_some_and(|t| is_p(t, ':')) { &part[2..] } else { part };
                sum += leaves(part);
                s = j + 1;
            }
        }
        return sum;
    }
    // one number, or a sum of numbers; one that names anything is computed from it
    usize::from(v.iter().any(|t| matches!(t.tok, Tok::Num(_))) && names_in(v).is_none())
}

/// The first name a value calls on, other than a cast's type: a value that
/// names anything is computed from it.
fn names_in(v: &[T]) -> Option<String> {
    let mut k = 0;
    while k < v.len() {
        if is_id(&v[k], "as") {
            k += 2;
            continue;
        }
        if let Some(w) = ident(&v[k]) {
            return Some(w.to_string());
        }
        k += 1;
    }
    None
}

fn tokens_text(v: &[T]) -> String {
    let s = type_text(v);
    if s.chars().count() > 120 { format!("{}...", s.chars().take(117).collect::<String>()) } else { s }
}

/// The names in a type, less those in an array's length (`[f64; GROUPS]` is `f64`).
fn type_names(ty: &[T]) -> Vec<&str> {
    let mut out = Vec::new();
    let mut length: Vec<bool> = Vec::new();
    for t in ty {
        match &t.tok {
            Tok::Punct('[') => length.push(false),
            Tok::Punct(']') => {
                length.pop();
            }
            Tok::Punct(';') => {
                if let Some(l) = length.last_mut() {
                    *l = true;
                }
            }
            Tok::Ident(w) if !length.iter().any(|l| *l) => out.push(w.as_str()),
            _ => {}
        }
    }
    out
}

/// Why a constant is left out, or None if it is counted.
fn left_out(c: &Const, tools: &BTreeSet<String>, settings_types: &BTreeSet<String>, uses: &HashMap<String, Vec<Use>>) -> Option<String> {
    if tools.contains(&c.module) {
        return Some("a tool's or a reader's".to_string());
    }
    let ty_ids = type_names(&c.ty);
    let has_number = c.value.iter().any(|t| matches!(t.tok, Tok::Num(_)));
    if ty_ids.iter().any(|w| matches!(*w, "u8" | "usize" | "isize")) {
        return Some("a code, a size, an index or a step".to_string());
    }
    if !has_number {
        return Some(if ty_ids.iter().any(|w| numeric(w)) { "computed, a sentinel, or empty" } else { "not a number" }.to_string());
    }
    if c.value.iter().any(|t| matches!(&t.tok, Tok::Num(x) if x.starts_with("0x") || x.starts_with("0b"))) {
        return Some("a pattern of bits".to_string());
    }
    if leaves(&c.value) == 0 {
        return Some(format!("computed from {}", names_in(&c.value).unwrap_or_default()));
    }
    let nums: Vec<&str> = c.value.iter().filter_map(|t| if let Tok::Num(x) = &t.tok { Some(x.as_str()) } else { None }).collect();
    let signs_only = c.value.iter().all(|t| matches!(t.tok, Tok::Num(_)) || is_p(t, '-'));
    if nums.len() == 1 && signs_only {
        let x = parse_number(nums[0]).unwrap_or(f64::NAN).abs();
        let exp = nums[0].contains(['e', 'E']) && !nums[0].starts_with("0x");
        if exp && x < 1e-3 {
            return Some("a tolerance of the arithmetic".to_string());
        }
        let unit = c.name.ends_with("_M") || c.name.ends_with("_M2") || c.name.ends_with("_S") || c.name == "METRES";
        let power_of_two = x >= 256.0 && x.fract() == 0.0 && (x as u64).is_power_of_two();
        if (unit && x >= 100.0 && x.fract() == 0.0) || power_of_two {
            return Some("a unit or a scale".to_string());
        }
    }
    // the default of a setting: used, and used nowhere but in a settings struct's impl or in params.rs
    let used: Vec<&Use> = uses.get(&c.name).map(|v| v.iter().collect()).unwrap_or_default();
    if !used.is_empty() && used.iter().all(|u| u.reading || tools.contains(&u.module)) {
        return Some("a reading's: used only where a finished run is read".to_string());
    }
    if !used.is_empty() && used.iter().all(|u| u.module == "params" || u.imp.as_ref().is_some_and(|i| settings_types.contains(i))) {
        return Some("the default of a setting, counted as the setting".to_string());
    }
    None
}

/// The settings reached from `Params`, field by field.
fn walk_settings(structs: &[Struct], enums: &BTreeSet<String>, s: &Struct, prefix: &str, depth: usize, out: &mut Vec<Item>, types: &mut BTreeSet<String>) {
    types.insert(s.name.clone());
    for f in &s.fields {
        let key = if prefix.is_empty() { f.name.clone() } else { format!("{prefix}.{}", f.name) };
        let at = format!("{}:{}", s.file, f.line);
        let ty = type_text(&f.ty);
        let ids: Vec<&str> = f.ty.iter().filter_map(ident).collect();
        let item = |kind: Kind, count: usize, note: &str| Item { kind, key: key.clone(), count, at: at.clone(), value: ty.clone(), note: note.to_string(), doc: f.doc.clone() };
        if f.skip {
            out.push(item(Kind::Left, 0, "not read or written (serde skip)"));
            continue;
        }
        let first = ids.first().copied().unwrap_or("");
        if ids == ["bool"] || ids == ["Option", "bool"] {
            out.push(item(Kind::Switch, 1, ""));
        } else if (f.ty.len() == 1 && numeric(first)) || (ids.len() == 2 && first == "Option" && numeric(ids[1])) {
            out.push(item(Kind::Setting, 1, ""));
        } else if f.ty.first().is_some_and(|t| is_p(t, '[')) && ids.len() == 1 && numeric(first) {
            let n = f.ty.iter().find_map(|t| if let Tok::Num(x) = &t.tok { parse_number(x) } else { None });
            match n {
                Some(n) => out.push(item(Kind::Setting, n as usize, "an array: one number each")),
                None => out.push(item(Kind::Setting, 1, "an array of a length not written: counted as one")),
            }
        } else if ids.len() == 2 && first == "Vec" && numeric(ids[1]) {
            out.push(item(Kind::Setting, 1, "a list: counted as one"));
        } else if ids == ["String"] || ids == ["str"] {
            out.push(item(Kind::Left, 0, "words"));
        } else {
            // a struct of settings, or a choice: the type's last name outside angle brackets
            let mut angle = 0i32;
            let mut path: Vec<&str> = Vec::new();
            for t in &f.ty {
                match &t.tok {
                    Tok::Punct('<') => angle += 1,
                    Tok::Punct('>') => angle -= 1,
                    Tok::Ident(w) if angle == 0 => path.push(w),
                    _ => {}
                }
            }
            let name = path.last().copied().unwrap_or("");
            let hint = if path.len() >= 2 { Some(path[path.len() - 2]) } else { None };
            let found = structs
                .iter()
                .filter(|x| x.name == name)
                .max_by_key(|x| (hint.is_some_and(|h| x.module == h || x.module.ends_with(&format!("::{h}"))), x.module == s.module, std::cmp::Reverse(x.module.clone())));
            if let (Some(sub), true) = (found, depth < 8) {
                walk_settings(structs, enums, sub, &key, depth + 1, out, types);
            } else if enums.contains(name) {
                out.push(item(Kind::Choice, 0, "a choice among kinds: listed, not counted"));
            } else {
                out.push(item(Kind::Left, 0, "a type the gauge does not know"));
            }
        }
    }
}

/// Count the numbers in a TOML file, its comments and words left out.
fn toml_numbers(text: &str) -> usize {
    let mut n = 0;
    for line in text.lines() {
        // the line without its comment and its strings
        let mut s = String::new();
        let mut quote: Option<char> = None;
        for ch in line.chars() {
            match quote {
                Some(q) => {
                    if ch == q {
                        quote = None;
                    }
                }
                None => {
                    if ch == '#' {
                        break;
                    }
                    if ch == '"' || ch == '\'' {
                        quote = Some(ch);
                        s.push(' ');
                    } else {
                        s.push(ch);
                    }
                }
            }
        }
        // only what stands after `=` or inside brackets is a value; a key is a name
        let values = match s.split_once('=') {
            Some((_, v)) => v.to_string(),
            None if s.trim_start().starts_with('[') => String::new(),
            None => s,
        };
        let (ts, _) = lex(&values);
        n += ts.iter().filter(|t| matches!(t.tok, Tok::Num(_))).count();
    }
    n
}

/// The gauge of a tree of source.
pub fn count(tree: &Tree) -> Gauge {
    let mut r = Read::default();
    let mut data = 0;
    for (path, text) in &tree.files {
        if path.ends_with(".rs") {
            read_file(path, text, &mut r);
        } else if path.ends_with(".toml") && !path.ends_with("/words.toml") {
            data += toml_numbers(text);
        }
    }
    let mut items = Vec::new();
    let mut types = BTreeSet::new();
    if let Some(p) = r.structs.iter().find(|s| s.name == "Params" && s.module == "params").or_else(|| r.structs.iter().find(|s| s.name == "Params")) {
        walk_settings(&r.structs, &r.enums, p, "", 0, &mut items, &mut types);
    }
    let mut keys: BTreeMap<String, usize> = BTreeMap::new();
    for c in &r.consts {
        let mut key = c.module.clone();
        for w in &c.within {
            key.push_str("::");
            key.push_str(w);
        }
        key.push_str("::");
        key.push_str(&c.name);
        let seen = keys.entry(key.clone()).or_insert(0);
        *seen += 1;
        if *seen > 1 {
            key = format!("{key}#{seen}");
        }
        let at = format!("{}:{}", c.file, c.line);
        let value = tokens_text(&c.value);
        match left_out(c, &r.tools, &types, &r.uses) {
            Some(why) => items.push(Item { kind: Kind::Left, key, count: 0, at, value, note: why, doc: c.doc.clone() }),
            None => {
                let n = leaves(&c.value);
                let note = if n > 1 { format!("{n} numbers") } else { String::new() };
                items.push(Item { kind: Kind::Constant, key, count: n, at, value, note, doc: c.doc.clone() });
            }
        }
    }
    let trivial = [0.0, 1.0, 2.0, 0.5, 12.0, 100.0];
    let inline = r
        .inline
        .iter()
        .filter(|(_, m, imp)| !r.tools.contains(m) && m != "params" && !imp.as_ref().is_some_and(|i| types.contains(i)))
        .filter(|(x, _, _)| parse_number(x).is_some_and(|v| !trivial.contains(&v)))
        .count();
    items.sort_by(|a, b| (a.kind, &a.key).cmp(&(b.kind, &b.key)));
    // the two counters, watched and not counted (docs/core.md, "Two counters"): the rules'
    // code only, as the gauge reads it (no tests, tools, readers or plumbing, and no
    // function that reads a finished run)
    let rules = |m: &String| !r.tools.contains(m);
    let mut year_gates: Vec<Place> =
        items.iter().filter(|i| begins_in_a_year(i)).map(|i| Place { what: i.key.clone(), at: i.at.clone() }).collect();
    year_gates.extend(r.years.iter().filter(|(_, m, _)| rules(m)).map(|(y, m, at)| Place { what: format!("{m}: {y}"), at: at.clone() }));
    let goods: Vec<String> =
        tree.files.iter().filter(|(p, _)| p.ends_with("/content.toml") || p == "content.toml").flat_map(|(_, t)| goods_of(t)).collect::<BTreeSet<_>>().into_iter().collect();
    let goods_named: Vec<Place> = r
        .strings
        .iter()
        .filter(|(s, m, _)| rules(m) && goods.contains(s))
        .map(|(s, m, at)| Place { what: format!("\"{s}\" ({m})"), at: at.clone() })
        .collect();
    let by_place = |a: &Place, b: &Place| (&a.at, &a.what).cmp(&(&b.at, &b.what));
    year_gates.sort_by(by_place);
    let mut goods_named = goods_named;
    goods_named.sort_by(by_place);
    Gauge { items, inline, data, year_gates, goods_named, goods }
}

// ---------------------------------------------------------------- writing it

fn one_line(s: &str, most: usize) -> String {
    let s = s.replace(['\t', '\n'], " ");
    // the first sentence, or the first `most` characters
    let first = match s.find(". ") {
        Some(k) => s[..=k].to_string(),
        None => s.clone(),
    };
    if first.chars().count() > most { format!("{}...", first.chars().take(most - 3).collect::<String>()) } else { first }
}

/// The items file: every item, counted or left out, one to a line.
pub fn items_text(g: &Gauge, label: &str) -> String {
    let mut s = String::new();
    let _ = writeln!(s, "# The gauge of elegance at {label}, counted by `isostate-core elegance` (crates/isostate-core/src/elegance.rs).");
    let _ = writeln!(
        s,
        "# {} switches, {} numbers in settings, {} named numbers in the rules' code: the gauge is {}.",
        g.switches(),
        g.settings(),
        g.constants(),
        g.total()
    );
    let _ = writeln!(s, "# Measured and not counted: {} numbers written inline in the rules' code, {} numbers in the content's data files.", g.inline, g.data);
    let _ = writeln!(
        s,
        "# Watched and not counted (docs/core.md, \"Two counters\"): {} rules gated on a year, {} places in the rules' code naming {} of the content's {} goods; each is listed at the foot, as `year` and `good`.",
        g.year_gates.len(),
        g.goods_named.len(),
        g.goods_in_code().len(),
        g.goods.len()
    );
    let _ = writeln!(s, "# One item to a line, by tabs: kind, name, numbers in the gauge, where it stands, its type or value, a note, the first sentence of its doc comment.");
    let _ = writeln!(s, "# kind\tname\tcount\twhere\tvalue\tnote\tdoc");
    for i in &g.items {
        let _ = writeln!(s, "{}\t{}\t{}\t{}\t{}\t{}\t{}", i.kind.as_str(), i.key, i.count, i.at, i.value, i.note, one_line(&i.doc, 140));
    }
    for (kind, places) in [("year", &g.year_gates), ("good", &g.goods_named)] {
        for p in places {
            let _ = writeln!(s, "{kind}\t{}\t0\t{}\t\twatched, not counted\t", p.what, p.at);
        }
    }
    s
}

/// One change between two counts.
#[derive(Clone, Debug, PartialEq)]
pub struct Change {
    pub key: String,
    pub before: Option<Item>,
    pub after: Option<Item>,
}

impl Change {
    /// What it does to the gauge.
    pub fn delta(&self) -> i64 {
        self.after.as_ref().map_or(0, |i| i.count as i64) - self.before.as_ref().map_or(0, |i| i.count as i64)
    }
}

/// The items that differ from `base` to `now`: gone, new, counted otherwise, or
/// the same item with another value (`gauge` unchanged).
pub fn diff(base: &Gauge, now: &Gauge) -> Vec<Change> {
    let a = base.counted();
    let b = now.counted();
    let keys: BTreeSet<&str> = a.keys().chain(b.keys()).copied().collect();
    let mut out = Vec::new();
    for k in keys {
        let (x, y) = (a.get(k), b.get(k));
        let same = match (x, y) {
            (Some(x), Some(y)) => x.kind == y.kind && x.count == y.count && x.value == y.value,
            _ => false,
        };
        if !same {
            out.push(Change { key: k.to_string(), before: x.map(|i| (*i).clone()), after: y.map(|i| (*i).clone()) });
        }
    }
    out
}

fn md_item(i: &Item) -> String {
    let file = i.at.rsplit_once(':').map(|(f, _)| f).unwrap_or(&i.at);
    let file = file.rsplit('/').next().unwrap_or(file);
    match i.kind {
        Kind::Constant => format!("`{}` {} ({file})", i.key, i.value),
        _ => format!("`{}` ({}, {file})", i.key, i.value),
    }
}

fn signed(d: i64) -> String {
    if d > 0 { format!("+{d}") } else { format!("{d}") }
}

/// The page's section: the counts at `now` and at `base`, and what differs.
pub fn section(now: &Gauge, now_label: &str, base: Option<(&Gauge, &str)>, command: &str) -> String {
    let mut p = String::new();
    let _ = writeln!(p, "{BEGIN}");
    let _ = writeln!(p, "## The gauge of elegance\n");
    let against = base.map(|(_, l)| format!(", set against the code at `{l}`")).unwrap_or_default();
    let _ = writeln!(
        p,
        "Counted by `isostate-core elegance` from the code at `{now_label}`{against}. Nothing in this section is written by hand: to count it again, run\n\n```text\n{command}\n```\n"
    );
    let _ = writeln!(
        p,
        "The gauge is the switches and the numbers chosen by hand in the core, added. Every step toward a stable core should lower it, and a piece that raises it says why (docs/BACKLOG.md, \"The order of work toward a stable core\"). It reads the source as text and builds nothing, so it counts any commit by the same rule.\n"
    );
    let _ = writeln!(p, "| the code at | switches | numbers in settings | named numbers in the rules' code | the gauge |");
    let _ = writeln!(p, "|---|---:|---:|---:|---:|");
    if let Some((b, l)) = base {
        let _ = writeln!(p, "| `{l}` | {} | {} | {} | {} |", b.switches(), b.settings(), b.constants(), b.total());
    }
    let _ = writeln!(p, "| `{now_label}` | {} | {} | {} | {} |", now.switches(), now.settings(), now.constants(), now.total());
    if let Some((b, _)) = base {
        let d = |x: usize, y: usize| signed(y as i64 - x as i64);
        let _ = writeln!(
            p,
            "| the difference | {} | {} | {} | **{}** |",
            d(b.switches(), now.switches()),
            d(b.settings(), now.settings()),
            d(b.constants(), now.constants()),
            d(b.total(), now.total())
        );
    }
    let _ = writeln!(
        p,
        "\nEvery item counted, and every item a rule left out with that rule, is listed with where it stands in [gauge.txt](gauge.txt), written by the same command (`--items`).\n"
    );
    let _ = writeln!(p, "### Two counters, watched and not counted\n");
    let _ = writeln!(
        p,
        "Two things tie the core to our own history and goods, and the steps toward reading the world from its content (docs/worlds/inventory.md) should make both fall. They are not part of the gauge; each is counted by a plain rule, written in elegance.rs, and every place each counts is listed in gauge.txt (`year` and `good`).\n"
    );
    let _ = writeln!(p, "| the code at | rules gated on a year | places naming a good | goods named |");
    let _ = writeln!(p, "|---|---:|---:|---:|");
    let row = |g: &Gauge, l: &str| format!("| `{l}` | {} | {} | {} of {} |", g.year_gates.len(), g.goods_named.len(), g.goods_in_code().len(), g.goods.len());
    if let Some((b, l)) = base {
        let _ = writeln!(p, "{}", row(b, l));
    }
    let _ = writeln!(p, "{}\n", row(now, now_label));
    let _ = writeln!(
        p,
        "- **A rule gated on a year** is a setting or a named constant whose own name is `from` or ends in `_from` (`FROM`, `_FROM`) and that holds a whole number (a setting of an integer type, a constant whose value is a year from {} to {}), or a year from {} to {} written in the rules' code beside a comparison (`<`, `>`, `<=`, `>=`, `==`, `!=`), as in `year >= 1901`. A table of years (`university::book::SHARE`), a year reckoned from (`(year - 1900) as f64 / 70.0`) and the years in the content's data are not seen.",
        YEARS.0, YEARS.1, YEARS.0, YEARS.1
    );
    let _ = writeln!(
        p,
        "- **A place naming a good** is a string in the rules' code, a constant's value too, whose text is the name of one of the goods of `data/content.toml` (each line of its `goods` that begins `{{ name = \"`). A name that is also another thing's (`\"iron\"` the news's group, `\"care\"` the rule) is counted all the same."
    );
    let _ = writeln!(p, "- Both read the rules' code as the gauge reads it: no tests, tools, readers or plumbing, and no function that reads a finished run.\n");
    let _ = writeln!(p, "### What is counted\n");
    let _ = writeln!(p, "- **A switch** is a true-or-false setting: a `bool` field of `Params`, or of a struct of settings one of its fields names, and so on down.");
    let _ = writeln!(
        p,
        "- **A number in settings** is a field of a number reached the same way: an `f64` or an integer, or an `Option` of one, is one; an array `[f64; 3]` is three; a `Vec` of numbers is one, since its length is not in its type. A choice among kinds (an enum such as `rent_regime`) is listed and not counted."
    );
    let _ = writeln!(
        p,
        "- **A named number in the rules' code** is a `const` or `static` in a module of `crates/isostate-core/src`, counted as many times as its value has numbers (`[0.65, 0.47, 0.26]` is three, `0.015 / 4.49` is one, `(\"hay\", 0.5)` is one: words are not numbers)."
    );
    let _ = writeln!(
        p,
        "- **Left out, each by a rule:** test code; the command line's tools (a module with a command of its own, `main.rs`, `cli.rs`, `lib.rs`); the modules that read a finished run and write nothing into one ({}) and those of plumbing ({}), the two lists kept by hand, since no rule found tells them apart (every module reaches every other, and some rules' modules never take the state to change it); a constant used only where a finished run is read (in a function that takes a `RunResult`, as the years a rule's facts are reported at); a constant that is not a number; a code, a size, an index or a step (its type holds `u8`, `usize` or `isize`); a pattern of bits (written in hex); a value computed from another name, or a sentinel (`i32::MAX`); a tolerance (one number written with an exponent, under a thousandth); a unit or a scale (a whole number of 100 or more whose name ends in `_M`, `_M2` or `_S` or is `METRES`, or a power of two of 256 or more); and the default of a setting, used nowhere but in a struct of settings' impl or in `params.rs`, which is counted once, as the setting.",
        READERS.iter().map(|r| format!("`{r}`")).collect::<Vec<_>>().join(", "),
        PLUMBING.iter().map(|r| format!("`{r}`")).collect::<Vec<_>>().join(", ")
    );
    if let Some((b, l)) = base {
        let changes = diff(b, now);
        let _ = writeln!(p, "\n### Item by item, from `{l}` to `{now_label}`\n");
        let gone: Vec<&Change> = changes.iter().filter(|c| c.after.is_none()).collect();
        let new: Vec<&Change> = changes.iter().filter(|c| c.before.is_none()).collect();
        let recounted: Vec<&Change> = changes.iter().filter(|c| c.before.is_some() && c.after.is_some() && c.delta() != 0).collect();
        let again: Vec<&Change> = changes.iter().filter(|c| c.before.is_some() && c.after.is_some() && c.delta() == 0).collect();
        let sum = |v: &[&Change]| v.iter().map(|c| c.delta()).sum::<i64>();
        let kinds = |v: &[&Change], side: bool| {
            let mut m: BTreeMap<&'static str, i64> = BTreeMap::new();
            for c in v {
                let i = if side { c.after.as_ref() } else { c.before.as_ref() };
                if let Some(i) = i {
                    *m.entry(match i.kind {
                        Kind::Switch => "switches",
                        Kind::Setting => "numbers in settings",
                        _ => "named numbers",
                    })
                    .or_default() += i.count as i64;
                }
            }
            m.iter().map(|(k, v)| format!("{v} {k}")).collect::<Vec<_>>().join(", ")
        };
        let head = |word: &str, v: &[&Change], side: bool| if v.is_empty() { format!("**{word}:** none.") } else { format!("**{word} ({}: {}):**", signed(sum(v)), kinds(v, side)) };
        let list = |v: &[&Change], side: bool| v.iter().map(|c| md_item(if side { c.after.as_ref().unwrap() } else { c.before.as_ref().unwrap() })).collect::<Vec<_>>().join("; ");
        let _ = writeln!(p, "{}{}\n", head("Gone", &gone, false), if gone.is_empty() { String::new() } else { format!(" {}.", list(&gone, false)) });
        let _ = writeln!(p, "{}{}\n", head("New", &new, true), if new.is_empty() { String::new() } else { format!(" {}.", list(&new, true)) });
        let _ = writeln!(
            p,
            "**Counted otherwise{}:** {}.\n",
            if recounted.is_empty() { String::new() } else { format!(" ({})", signed(sum(&recounted))) },
            if recounted.is_empty() {
                "none".to_string()
            } else {
                recounted.iter().map(|c| format!("`{}` {} to {}", c.key, c.before.as_ref().unwrap().count, c.after.as_ref().unwrap().count)).collect::<Vec<_>>().join("; ")
            }
        );
        let _ = writeln!(
            p,
            "**Chosen again** (the same item with another value, which moves no count): {}.",
            if again.is_empty() {
                "none".to_string()
            } else {
                again.iter().map(|c| format!("`{}` {} to {}", c.key, c.before.as_ref().unwrap().value, c.after.as_ref().unwrap().value)).collect::<Vec<_>>().join("; ")
            }
        );
    }
    let _ = writeln!(p, "\n### What the gauge cannot see\n");
    let _ = writeln!(
        p,
        "- **Whether a number was chosen by hand.** A number read from a source (a survey, a census, a life table), one fitted to the island's facts and one chosen by hand are counted alike; so is a number another number fixes. The doc comment beside each item in gauge.txt often says which, in words the gauge does not read."
    );
    let _ = writeln!(
        p,
        "- **Numbers written inline in code**, as `if year >= 1901` or a `0.083` in the middle of a sum: {} at `{now_label}`, not counting 0, 1, 2, 0.5, 12 and 100, nor the tools' and readers' code. A rough figure, measured and not counted: a number named is a number the gauge can follow, and naming one raises the gauge by one.",
        now.inline
    );
    let _ = writeln!(
        p,
        "- **Numbers in the content's data** (`data/*.toml`, the words left out): {} at `{now_label}`, the goods, the methods, the tasks and the trade abroad. A rule that moves a number from code into content lowers the gauge and adds to this.",
        now.data
    );
    let _ = writeln!(
        p,
        "- **A year for reading that is not read in a reading.** A year that gates a rule (`FROM: 1901`) is counted, and the years a rule's facts are reported at are not, but only where they are used in a function that reads a finished run; the news's thresholds and a sentinel written as a plain number (`-9999`) are counted as rules' numbers."
    );
    let _ = writeln!(
        p,
        "- **Named numbers that are not the rules'** and that no rule above tells apart are counted all the same: the noise's table of gradients in `landform`, the least and most of the island page's sliders beside their defaults (`island::SETTINGS`), the versions of a written format and the scale of a byte (`squares::LOG_READS`, `traffic::BYTE_HI`), the thresholds of the news. They move seldom, so the difference between two commits is truer than either count."
    );
    let _ = writeln!(p, "- **The viewer, the generators and the globe**, whose numbers are outside the core; and a rule's code itself, which the ablation table above weighs and the gauge does not.");
    let n_items = now.counted().len();
    let _ = writeln!(p, "\n### A tag that would tell a number chosen by hand, proposed and not built\n");
    let _ = writeln!(
        p,
        "The doc comment of each item would begin with its kind when it is not chosen by hand: `[source: ...]` for a number read from a source, named (the far cost's 0.127 from the National Travel Survey for England, 2015); `[fitted: ...]` for one raised or lowered until facts held, with the facts; `[derived]` for one another number fixes. An item with no tag is chosen by hand. The gauge would read the tag (it reads the doc comments already) and print the numbers by kind, the gauge itself being those chosen by hand and those fitted, since a fitted number is free until the fit is done again; a test would ask every new item for its tag. The cost is one reading of each of the {n_items} items counted at `{now_label}`, most of which stay untagged, at a minute or two each: two to four hours, once, and a line of doc comment for every number added after."
    );
    let _ = writeln!(p, "{END}");
    p
}

/// The page with its section of the gauge put in place of the old one, or added at its foot.
pub fn with_section(page: &str, section: &str) -> String {
    match (page.find(BEGIN), page.find(END)) {
        (Some(a), Some(b)) if b > a => {
            let tail = &page[b + END.len()..];
            let tail = tail.strip_prefix('\n').unwrap_or(tail);
            format!("{}{}{}", &page[..a], section, tail)
        }
        _ => {
            let mut s = page.trim_end().to_string();
            s.push_str("\n\n");
            s.push_str(section);
            s
        }
    }
}

/// The page `ablate` is about to write, with the gauge's section carried over
/// from the page at `path` if it has one.
pub fn kept(path: &Path, page: &str) -> String {
    let old = std::fs::read_to_string(path).unwrap_or_default();
    match (old.find(BEGIN), old.find(END)) {
        (Some(a), Some(b)) if b > a => with_section(page, &old[a..b + END.len() + usize::from(old[b + END.len()..].starts_with('\n'))]),
        _ => page.to_string(),
    }
}

// ---------------------------------------------------------------- the command

pub fn main_with_args(args: &[String]) -> Result<(), String> {
    let mut at: Option<String> = None;
    let mut against: Option<String> = None;
    let mut items: Option<PathBuf> = None;
    let mut page: Option<PathBuf> = None;
    let mut root: Option<PathBuf> = None;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut value = |name: &str| it.next().cloned().ok_or_else(|| format!("{name} needs a value\n{USAGE}"));
        match a.as_str() {
            "--at" => at = Some(value("--at")?),
            "--against" => against = Some(value("--against")?),
            "--items" => items = Some(PathBuf::from(value("--items")?)),
            "--page" => page = Some(PathBuf::from(value("--page")?)),
            "--root" => root = Some(PathBuf::from(value("--root")?)),
            "-h" | "--help" => {
                println!("{USAGE}");
                return Ok(());
            }
            other => return Err(format!("unknown option {other:?}\n{USAGE}")),
        }
    }
    let root = match root {
        Some(r) => r,
        None => PathBuf::from(git(Path::new("."), &["rev-parse", "--show-toplevel"])?.trim()),
    };
    let short = |rev: &str| git(&root, &["rev-parse", "--short", rev]).map(|s| s.trim().to_string());
    let (now, now_label) = match &at {
        Some(rev) => (Tree::from_git(&root, rev)?, short(rev)?),
        None => {
            let head = short("HEAD")?;
            let dirty = !git(&root, &["status", "--porcelain", "--", SRC, DATA])?.trim().is_empty();
            (Tree::from_dir(&root, SRC, DATA)?, if dirty { format!("{head} and changes not committed") } else { head })
        }
    };
    let now = count(&now);
    let base = match &against {
        Some(rev) => Some((count(&Tree::from_git(&root, rev)?), short(rev)?)),
        None => None,
    };
    let line = |g: &Gauge, l: &str| {
        format!("the gauge at {l}: {} switches, {} numbers in settings, {} named numbers in the rules' code: {} ({} inline and {} in data, not counted)", g.switches(), g.settings(), g.constants(), g.total(), g.inline, g.data)
    };
    if let Some((b, l)) = &base {
        println!("{}", line(b, l));
    }
    println!("{}", line(&now, &now_label));
    let watched = |g: &Gauge, l: &str| {
        format!("watched at {l}: {} rules gated on a year, {} places naming {} of the content's {} goods", g.year_gates.len(), g.goods_named.len(), g.goods_in_code().len(), g.goods.len())
    };
    if let Some((b, l)) = &base {
        println!("{}", watched(b, l));
    }
    println!("{}", watched(&now, &now_label));
    if let Some((b, l)) = &base {
        let changes = diff(b, &now);
        println!("from {l} to {now_label}: {} ({} items differ)", signed(now.total() as i64 - b.total() as i64), changes.len());
        for c in &changes {
            let show = |i: &Option<Item>| i.as_ref().map(|i| format!("{} {} {}", i.kind.as_str(), i.count, i.value)).unwrap_or_else(|| "-".to_string());
            println!("  {:>+3}  {}  {}  ->  {}", c.delta(), c.key, show(&c.before), show(&c.after));
        }
    }
    if let Some(path) = &items {
        std::fs::write(path, items_text(&now, &now_label)).map_err(|e| format!("--items {}: {e}", path.display()))?;
    }
    if let Some(path) = &page {
        let mut command = String::from("isostate-core elegance");
        if let Some(rev) = &at {
            command.push_str(&format!(" --at {}", short(rev)?));
        }
        if let Some((_, l)) = &base {
            command.push_str(&format!(" --against {l}"));
        }
        command.push_str(" --items docs/gauge.txt --page docs/core.md");
        let old = std::fs::read_to_string(path).unwrap_or_default();
        let s = section(&now, &now_label, base.as_ref().map(|(g, l)| (g, l.as_str())), &command);
        std::fs::write(path, with_section(&old, &s)).map_err(|e| format!("--page {}: {e}", path.display()))?;
    }
    Ok(())
}
