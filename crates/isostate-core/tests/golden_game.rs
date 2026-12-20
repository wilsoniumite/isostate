//! The game's checksum: planet 7 under the game's rules (`default_params()`
//! and `default_content()`, the 300 goods), from 1750 to
//! the end of `END`, from each of two starts: the game's own, half settled
//! (the whole island settled until 20 December 2026), in `golden_game.txt`,
//! landfall's in `golden_landfall.txt`. The two starts
//! are two tests of one program, each with its own file.
//!
//! **What these hashes are for.** They say whether two machines play the same
//! game, and nothing more: the Mac and Linux workflow runs this test against
//! the hashes taken on Windows. They are not a gate on the game moving. Every
//! change to the game's rules moves them, and that is expected: take them
//! again on the merged tree with one command,
//!
//! ```text
//! ISOSTATE_GOLDEN_WRITE="what moved them and why" cargo test -p isostate-core --test golden_game -- --nocapture
//! ```
//!
//! which writes the four hashes of each start that moved into its file with
//! the reason as its one `# Taken:` line (git keeps the earlier ones), prints
//! which moved, and passes; a start whose four did not move keeps its file as
//! it was. One start alone: add `landfall` after `--test golden_game` for
//! landfall's, or `--exact seed_7_under_the_games_rules_is_unchanged` after
//! the `--` for the settled island's. `ISOSTATE_GOLDEN_PRINT=1` checks nothing
//! and stops with the four lines.
//!
//! It hashes four things apart, so that a failure says which moved: the
//! **economy** (`series_monthly.csv` as `isostate-core run` writes it, less
//! the books' own columns), the **books** (the books' own series, `acct_`,
//! with the year and month), the **news** (`events.json`) and **run.bin** (the
//! record the viewer draws, with the date it was written blanked). The hash is
//! 64-bit FNV-1a.
//!
//! One thing is a fault whatever the hashes say, and is checked before them:
//! the run is played twice side by side, and the two must agree. If they do
//! not, the run reads a clock, a thread, an environment variable or the order
//! of a hash map.
//!
//! (Until 17 December 2026 this ran each start three times, once to 1900 and
//! twice to 2050, at about an hour of processor time on the 300 goods; it
//! also held that the run to 2050 passed through the run to 1900. It now
//! plays to `END` so that the checksum is cheap enough to run on three
//! platforms.)
//!
//! `ISOSTATE_GOLDEN_DUMP=some/dir` writes `game6/` and `landfall6/` (the
//! first run's `series_monthly.csv`, `events.json` and `run.bin`) for a diff.
//! `ISOSTATE_GOLDEN_TRACE=1` compares selected state and every random stream
//! after each month and each year's close over the two runs;
//! `ISOSTATE_GOLDEN_TRACE=serial` plays them one after the other.

#[path = "golden_game/trace.rs"]
mod trace;

use isostate_core::cli::{events_json, label_for, python_json_pretty, series_csv};
use isostate_core::observer::Series;
use isostate_core::record;
use isostate_core::sim::{self, RunResult};
use isostate_core::{accounts, default_content, default_params, landfall};

/// A heap for each thread: the two runs go side by side (`heaps.rs`).
#[global_allocator]
static HEAPS: isostate_core::heaps::ThreadHeaps = isostate_core::heaps::ThreadHeaps;

/// One of the two starts, with its file of hashes, read at build time.
struct Start {
    /// The start's word, as `--start` takes it (`landfall::set_start`).
    word: &'static str,
    /// The file the hashes are kept in, beside this test.
    file: &'static str,
    stored: &'static str,
    /// The run, in words, for the messages.
    what: &'static str,
    /// The folder of `ISOSTATE_GOLDEN_DUMP` the first run is written to.
    dump: &'static str,
}

const SETTLED: Start = Start {
    // the game's start, half settled since 20 December 2026 (the whole island settled before)
    word: "half",
    file: "golden_game.txt",
    stored: include_str!("golden_game.txt"),
    what: "planet 7 half settled under default_params()",
    dump: "game6",
};

const LANDFALL: Start = Start {
    word: "landfall",
    file: "golden_landfall.txt",
    stored: include_str!("golden_landfall.txt"),
    what: "planet 7 at landfall under default_params()",
    dump: "landfall6",
};

/// The last year played.
const END: i64 = 1775;

/// The era the file names, as it names it.
const ERA: &str = "1750-1775";

/// What is hashed, in the order the file lists it.
const NAMES: [&str; 4] = ["economy", "books", "news", "run.bin"];

/// What each name means, for the messages.
const MEANING: [&str; 4] = ["the economy's monthly series", "the books' own series (acct_)", "the news", "the run file the viewer draws (run.bin)"];

type Hashes = [u64; 4];

fn fnv1a(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

/// The four hashes as the start's file holds them, each line an era, a name
/// and a hash.
fn stored(start: &Start) -> Hashes {
    let file = start.file;
    let mut got = [None; 4];
    for (n, line) in start.stored.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut words = line.split_whitespace();
        let (Some(era), Some(name), Some(hex), None) = (words.next(), words.next(), words.next(), words.next()) else {
            panic!("{file}, line {}: expected an era, a name and a hash, found {line:?}", n + 1);
        };
        if era != ERA {
            panic!("{file}, line {}: the era is {era:?}, and this test plays {ERA}: take the hashes again (see the top of tests/golden_game.rs)", n + 1);
        }
        let Some(k) = NAMES.iter().position(|&x| x == name) else {
            panic!("{file}, line {}: {name:?} is not one of {NAMES:?}", n + 1);
        };
        let Some(value) = hex.strip_prefix("0x").and_then(|h| u64::from_str_radix(h, 16).ok()) else {
            panic!("{file}, line {}: {hex:?} is not a hash written 0x and sixteen hex digits", n + 1);
        };
        assert!(got[k].is_none(), "{file}, line {}: {name} is given twice", n + 1);
        got[k] = Some(value);
    }
    std::array::from_fn(|k| got[k].unwrap_or_else(|| panic!("{file} has no line for {ERA} {}", NAMES[k])))
}

/// Split `series_monthly.csv` into the economy's columns and the books', each
/// with the year and the month and in the file's own order and spelling.
fn split_series(csv: &str) -> (String, String) {
    let mut rows = csv.split_terminator("\r\n");
    let header: Vec<&str> = rows.next().expect("the series have a header").split(',').collect();
    let books: Vec<bool> = header.iter().enumerate().map(|(k, name)| k >= 2 && accounts::own_series(name)).collect();
    let (mut economy, mut acct) = (String::new(), String::new());
    for row in std::iter::once(header.join(",")).chain(rows.map(str::to_string)) {
        let cells: Vec<&str> = row.split(',').collect();
        assert_eq!(cells.len(), header.len(), "every row of the series has a cell for every column");
        let (mut e, mut b) = (Vec::new(), Vec::new());
        for (k, cell) in cells.iter().enumerate() {
            if k < 2 {
                e.push(*cell);
                b.push(*cell);
            } else if books[k] {
                b.push(*cell);
            } else {
                e.push(*cell);
            }
        }
        economy.push_str(&e.join(","));
        economy.push_str("\r\n");
        acct.push_str(&b.join(","));
        acct.push_str("\r\n");
    }
    (economy, acct)
}

/// `run.bin` as `isostate-core run` writes it, with its date set to `0000-00-00`.
fn run_bin(r: &RunResult) -> Vec<u8> {
    let mut blob = record::pack(&r.state, &r.content, &r.params, &r.events, &r.rec, label_for(r.params.rent_regime), false);
    let hlen = u32::from_le_bytes([blob[0], blob[1], blob[2], blob[3]]) as usize;
    let key = b"\"generated\":\"";
    let at = blob[4..4 + hlen].windows(key.len()).position(|w| w == key).expect("run.bin's header gives the date it was written")
        + 4
        + key.len();
    let date = &mut blob[at..at + 10];
    assert!(
        date.iter().enumerate().all(|(k, &c)| if k == 4 || k == 7 { c == b'-' } else { c.is_ascii_digit() }),
        "run.bin's date is written YYYY-MM-DD"
    );
    date.copy_from_slice(b"0000-00-00");
    blob
}

/// One run of the start to `END`, hashed, with its monthly series.
#[allow(non_snake_case)]
fn played(start: &Start, dump_to: Option<&std::path::Path>, history: &mut Option<trace::History>) -> (Hashes, Series) {
    let mut P = default_params();
    landfall::set_start(&mut P, start.word).expect("the start is one of the two");
    P.seed = 7;
    P.end_year = Some(END);
    let r = match history {
        Some(h) => h.run(&P),
        None => sim::run_with(&P, default_content(), false, true).expect("money is conserved"),
    };
    let csv = series_csv(&r);
    let news = python_json_pretty(&serde_json::to_value(&r.events).expect("the news serialise"));
    let bin = run_bin(&r);
    if let Some(dir) = dump_to {
        std::fs::create_dir_all(dir).expect("the dump directory can be made");
        std::fs::write(dir.join("series_monthly.csv"), &csv).expect("series written");
        std::fs::write(dir.join("events.json"), events_json(&r)).expect("events written");
        std::fs::write(dir.join("run.bin"), &bin).expect("run.bin written");
    }
    let (economy, books) = split_series(&csv);
    ([fnv1a(economy.as_bytes()), fnv1a(books.as_bytes()), fnv1a(news.as_bytes()), fnv1a(&bin)], r.state.series)
}

/// The first month in which two series differ, before rounding.
fn first_difference(a: &Series, b: &Series) -> Option<String> {
    if a.names != b.names || a.data.len() != b.data.len() {
        return Some("Different monthly columns.".to_owned());
    }
    let mut first = None;
    for (i, (xs, ys)) in a.data.iter().zip(&b.data).enumerate() {
        if xs.len() != ys.len() {
            return Some(format!("Different numbers of months for {} ({} and {}).", a.names[i], xs.len(), ys.len()));
        }
        let before = first.map_or(xs.len(), |(t, _)| t);
        if let Some(t) = xs.iter().zip(ys).take(before).position(|(x, y)| x.to_bits() != y.to_bits()) {
            first = Some((t, i));
        }
    }
    first.map(|(t, i)| {
        let (x, y) = (a.data[i][t], b.data[i][t]);
        format!(
            "First different monthly reading in {}-{:02}, {}. First {x:?} ({:#018x}), second {y:?} ({:#018x}).",
            1750 + t / 12, 1 + t % 12, a.names[i], x.to_bits(), y.to_bits()
        )
    })
}

#[test]
fn the_first_month_can_differ_before_the_printed_figures_do() {
    let a = Series { names: vec!["people".into(), "wage".into()], data: vec![vec![42.0; 14], vec![1.0; 14]], ..Series::default() };
    let mut b = a.clone();
    assert_eq!(first_difference(&a, &b), None);
    b.data[0][13] = 41.0;
    b.data[1][12] = 1.0 + f64::EPSILON;
    let diff = first_difference(&a, &b).unwrap();
    assert!(diff.contains("1751-01, wage") && diff.contains("0x3ff0000000000001"), "{diff}");
    b.data[0][12] = 40.0;
    assert!(first_difference(&a, &b).unwrap().contains("1751-01, people"));
    b.data[0].pop();
    assert!(first_difference(&a, &b).unwrap().contains("numbers of months"));
}

/// Which of the four differ, in words.
fn which(a: &Hashes, b: &Hashes) -> String {
    let moved: Vec<&str> = (0..4).filter(|&k| a[k] != b[k]).map(|k| MEANING[k]).collect();
    match moved.len() {
        0 => "nothing".to_string(),
        1 => moved[0].to_string(),
        n => format!("{} and {}", moved[..n - 1].join(", "), moved[n - 1]),
    }
}

/// The four lines of the start's file for these hashes.
fn lines(h: &Hashes) -> String {
    (0..4).map(|k| format!("{ERA} {:<8} 0x{:016x}\n", NAMES[k], h[k])).collect()
}

/// Words wrapped to lines of at most `width` characters.
fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        if !line.is_empty() && line.len() + 1 + word.len() > width {
            out.push(std::mem::take(&mut line));
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(word);
    }
    if !line.is_empty() {
        out.push(line);
    }
    out
}

/// The start's file written again with these hashes: every comment above the
/// hashes kept as it is, up to the first `# Taken:` line, then `why` as the one
/// `# Taken:` line, and the hashes below it, in the file's own line ends.
fn write_file(start: &Start, h: &Hashes, why: &str) {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests").join(start.file);
    let old = std::fs::read_to_string(&path).expect("the file of hashes can be read");
    let nl = if old.contains("\r\n") { "\r\n" } else { "\n" };
    let mut text = String::new();
    for line in old.lines() {
        let t = line.trim();
        if (!t.is_empty() && !t.starts_with('#')) || t.starts_with("# Taken:") {
            break;
        }
        text.push_str(line);
        text.push_str(nl);
    }
    for line in wrap(&format!("Taken: {why}"), 76) {
        text.push_str("# ");
        text.push_str(&line);
        text.push_str(nl);
    }
    for line in lines(h).lines() {
        text.push_str(line);
        text.push_str(nl);
    }
    std::fs::write(&path, text).expect("the file of hashes can be written");
}

#[test]
fn seed_7_under_the_games_rules_is_unchanged() {
    check(&SETTLED);
}

#[test]
fn landfall_seed_7_under_the_games_rules_is_unchanged() {
    check(&LANDFALL);
}

/// The two runs of a start, checked against each other and then against the
/// start's file (or written to it).
fn check(start: &Start) {
    let (file, what) = (start.file, start.what);
    let dump_to = std::env::var("ISOSTATE_GOLDEN_DUMP").ok().map(std::path::PathBuf::from);
    let mode = trace::Mode::read();
    let (mut one, mut two) = (mode.history(), mode.history());
    // the harness may run the two starts together; serial excludes the other start as well
    static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let serial = mode == trace::Mode::Serial;
    let turn = serial.then(|| SERIAL.lock().unwrap_or_else(|e| e.into_inner()));
    let ((first, first_series), (again, again_series)) = std::thread::scope(|s| {
        let a = || played(start, dump_to.as_ref().map(|d| d.join(start.dump)).as_deref(), &mut one);
        let b = || played(start, None, &mut two);
        let (a, b) = if serial {
            (s.spawn(a).join(), s.spawn(b).join())
        } else {
            let (a, b) = (s.spawn(a), s.spawn(b));
            (a.join(), b.join())
        };
        (a.expect("the first run finished"), b.expect("the second run finished"))
    });
    drop(turn);
    let traced_difference = match (one, two) {
        (Some(one), Some(two)) => trace::report(start.word, mode, &one, &two),
        _ => false,
    };
    let difference = first_difference(&first_series, &again_series);
    if first != again || difference.is_some() {
        panic!(
            "\n\nThe game's run is not repeatable: two runs of {what} to {END}, {} in one process, disagree. {}\n\
             Differences in the stored series and records: {}.\nfirst\n{}second\n{}\n\
             This is a fault whatever the stored hashes say. Something in the run reads what is not the rules and \
             the land: a clock, a thread, an environment variable, a global, or the order of a hash map that is \
             walked. Find it before taking any hash.\n",
            if serial { "one after the other" } else { "side by side" },
            difference.as_deref().unwrap_or("All unrounded monthly readings agree."),
            which(&first, &again),
            lines(&first),
            lines(&again)
        );
    }
    assert!(!traced_difference, "The state or random streams diverged for {what}. See the first differences in the trace.");
    if let Ok(why) = std::env::var("ISOSTATE_GOLDEN_WRITE") {
        assert!(!why.trim().is_empty(), "ISOSTATE_GOLDEN_WRITE must say what moved the hashes and why");
        // a file whose era is not this test's is written whatever its hashes
        let want = std::panic::catch_unwind(|| stored(start)).ok();
        if want != Some(first) {
            write_file(start, &first, why.trim());
        }
        eprintln!(
            "\nISOSTATE_GOLDEN_WRITE is set, so nothing was checked against the file: the runs of {what} are \
             repeatable, and {}.\nmoved: {}",
            if want == Some(first) { format!("nothing moved, so crates/isostate-core/tests/{file} was left as it was") } else { format!("the four hashes were written to crates/isostate-core/tests/{file}") },
            want.map_or("everything (the file held another era)".to_string(), |w| which(&first, &w))
        );
        return;
    }
    if std::env::var("ISOSTATE_GOLDEN_PRINT").is_ok() {
        panic!("\n\nISOSTATE_GOLDEN_PRINT is set, so nothing was checked. The runs of {what} agree, and give\n\n{}", lines(&first));
    }
    let want = stored(start);
    if first != want {
        panic!(
            "\n\nThe golden hashes of {what} no longer match crates/isostate-core/tests/{file}. What moved: {}.\n\
             got\n{}expected\n{}\n\
             These hashes are a checksum that says whether two machines play the same game; they move with every \
             change to the game's rules, and that alone is no fault. The runs agree with each other, so the run is \
             repeatable.\n\
             If you changed the game, take the hashes again on the merged tree with\n\n    \
             ISOSTATE_GOLDEN_WRITE=\"what moved them and why\" cargo test -p isostate-core --test golden_game -- --nocapture\n\n\
             and commit the files. If nothing in the game changed and this fails on another machine, that machine \
             plays another game: look for maths of the system's own (docs/rules/README.md, \"The same game \
             everywhere\"). ISOSTATE_GOLDEN_DUMP=DIR writes the first run's files for a diff.\n",
            which(&first, &want),
            lines(&first),
            lines(&want)
        );
    }
}
