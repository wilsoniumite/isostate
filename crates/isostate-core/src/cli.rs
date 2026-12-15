//! Command line: run a scenario and save it.
//!
//! ```text
//! isostate-core run --seed 7 --regime landlords --out runs/landlords [--end-year 1800] [--lite]
//! ```
//!
//! writes run.bin, series_monthly.csv, events.json and params.json; the viewer
//! plays run.bin back (`cargo run -p isostate-viewer -- runs/landlords/run.bin`).
//!
//! A run is played under the game's rules (`params::default_params`), the
//! only rules since 3 December 2026; `--rules game` is still taken and changes
//! nothing.
//!
//! `--edits FILE` plays the run with a list of edits by hand, each carried out
//! before its month (`edits::run_with`; docs/designs/sandbox.md, section 6.3),
//! and writes the list beside the run as `edits.json`.
//!
//! `isostate-core sweep` runs many seeds against many settings and tabulates
//! their stylised facts; see `sweep.rs`. `isostate-core scorecard DIR` reads a
//! sweep against the aims the documents state; see `scorecard.rs`.

use std::io::Write;
use std::path::{Path, PathBuf};

use crate::content::{Content, load_content};
use crate::params::{Params, RentRegime, Rules};
use crate::record::{self, clean, ensure_ascii};
use crate::sim::{RunResult, run_with};
use crate::util::fmt_g6;

pub fn label_for(regime: RentRegime) -> &'static str {
    match regime {
        RentRegime::Landlords => "Landlords keep the rent",
        RentRegime::Commons => "Rent paid out as a dividend",
    }
}

/// JSON with one-space indentation and ASCII escapes, like `json.dumps(_clean(x), indent=1)`.
pub fn python_json_pretty(v: &serde_json::Value) -> String {
    let mut v = v.clone();
    clean(&mut v);
    let mut buf = Vec::new();
    let fmt = serde_json::ser::PrettyFormatter::with_indent(b" ");
    let mut ser = serde_json::Serializer::with_formatter(&mut buf, fmt);
    serde::Serialize::serialize(&v, &mut ser).expect("json");
    ensure_ascii(&String::from_utf8(buf).expect("utf8"))
}

/// The monthly series with CRLF line ends and numbers as `%.6g` writes them.
pub fn series_csv(result: &RunResult) -> String {
    let s = &result.state.series;
    let y0 = result.content.start_year;
    let mut out = String::new();
    out.push_str("year,month");
    for n in &s.names {
        out.push(',');
        out.push_str(n);
    }
    out.push_str("\r\n");
    let n = s.data.first().map_or(0, |d| d.len());
    for t in 0..n {
        out.push_str(&format!("{},{}", y0 + (t / 12) as i64, t % 12 + 1));
        for d in &s.data {
            out.push(',');
            out.push_str(&fmt_g6(d[t]));
        }
        out.push_str("\r\n");
    }
    out
}

/// The news as `events.json` holds it.
pub fn events_json(result: &RunResult) -> String {
    python_json_pretty(&serde_json::to_value(&result.events).unwrap())
}

/// Write run.bin, series_monthly.csv, events.json and params.json for one finished run.
pub fn save_run(result: &RunResult, out: &Path, lite: bool) -> std::io::Result<()> {
    std::fs::create_dir_all(out)?;
    let P = &result.params;
    let blob = record::pack(&result.state, &result.content, P, &result.events, &result.rec, label_for(P.rent_regime), lite);
    std::fs::write(out.join("run.bin"), blob)?;
    std::fs::write(out.join("series_monthly.csv"), series_csv(result))?;
    std::fs::write(out.join("events.json"), events_json(result))?;
    std::fs::write(out.join("params.json"), python_json_pretty(&serde_json::to_value(P).unwrap()))?;
    Ok(())
}

pub fn run_scenario(P: &Params, content: Content, out: &Path, progress: bool, lite: bool) -> Result<RunResult, String> {
    let result = run_with(P, content, progress, true)?;
    save_run(&result, out, lite).map_err(|e| format!("{}: {e}", out.display()))?;
    Ok(result)
}

const USAGE: &str = "usage: isostate-core run --out DIR [--seed N] [--rules game] [--regime landlords|commons] [--end-year Y]
                         [--start settled|landfall] [--island NAME=VALUE[,NAME=VALUE...]] [--lite] [--families N]
                         [--params FILE.toml|FILE.json] [--content content.toml] [--experimental] [--quiet]
                         (the island's settings: the globe's knobs, radius, land, rain, wander, coal and the rest,
                         and ore, stone, clay, woods, people, towns; lat and lon, degrees, put the region's middle
                         on the planet; docs/rules/land.md, \"The island's settings\")
                         [--edits FILE.json]   (a list of edits by hand, [{\"before\": [1800, 1], \"edit\": {\"what\": \"rule\", ...}}])";

const PLANET_KEY_USAGE: &str = "usage: isostate-core planet-key [--seed N] [--island NAME=VALUE[,NAME=VALUE...]]
                         (the key of the code that makes a planet, what it is taken from, and the name of the
                         file planet N, 7 if not said, is kept under with the game's land; makes nothing)";

/// `planet-key`: the key of the code that makes a planet, and the file a
/// planet is kept under (globeland/maker.rs, docs/RELEASING.md "The carried
/// planet"), so that two builds can be held side by side without making one.
fn planet_key(args: &[String]) -> Result<(), String> {
    let mut seed = 7u64;
    let mut island = crate::island::Island::default();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut value = |name: &str| it.next().cloned().ok_or_else(|| format!("{name} needs a value"));
        match a.as_str() {
            "--seed" => seed = value("--seed")?.parse().map_err(|e| format!("--seed: {e}"))?,
            "--island" => island = island.and(&crate::island::Island::parse(&value("--island")?)?),
            "-h" | "--help" => {
                println!("{PLANET_KEY_USAGE}");
                return Ok(());
            }
            other => return Err(format!("unknown option {other:?}\n{PLANET_KEY_USAGE}")),
        }
    }
    let mut P = Rules::Game.params();
    island.set(&mut P)?;
    let path = crate::globeland::cache_path(seed, &P.land.globe)?;
    println!("maker {}", crate::globeland::MAKER);
    println!("rustc {}", env!("ISOSTATE_PLANET_RUSTC").trim_start_matches("rustc "));
    println!("format {}", crate::globeland::FORMAT);
    println!("hashed {} files and the crates {}", env!("ISOSTATE_PLANET_FILES"), env!("ISOSTATE_PLANET_CRATES"));
    println!("file {}", path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default());
    Ok(())
}

/// A run with a list of edits by hand (`edits::run_with`), written as any run
/// is, with the list beside it as `edits.json`.
pub fn run_edited(P: &Params, content: Content, edits: &[crate::edits::Dated], out: &Path, lite: bool) -> Result<RunResult, String> {
    let result = crate::edits::run_with(P, content, edits)?;
    save_run(&result, out, lite).map_err(|e| format!("{}: {e}", out.display()))?;
    let list = serde_json::to_string_pretty(edits).map_err(|e| e.to_string())?;
    std::fs::write(out.join("edits.json"), list + "\n").map_err(|e| format!("{}: {e}", out.display()))?;
    Ok(result)
}

/// The list of edits in a file given to `--edits`.
pub fn read_edits(path: &Path) -> Result<Vec<crate::edits::Dated>, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("--edits {}: {e}", path.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("--edits {}: not a list of edits: {e}", path.display()))
}

/// `--rules game`: the only rules, so the option changes nothing. The port's
/// rules, the Python model's that the game was laid over, went on 3 December
/// 2026, and asking for them is refused in a sentence that says so.
pub fn parse_rules(v: &str) -> Result<Rules, String> {
    match v {
        "port" => Err("--rules: the port's rules are gone since 3 December 2026; the game's are the only rules, and a rule is turned off with --set".to_string()),
        _ => Rules::parse(v).ok_or_else(|| format!("--rules: {v:?} is not game, the only rules")),
    }
}

/// A run that ends before it starts has no years in it: `sim::start` would ask
/// for series of a negative length. Refused here, in words.
pub fn check_end_year(P: &Params, content: &Content) -> Result<(), String> {
    let end = P.end_year.unwrap_or(content.end_year);
    if end < content.start_year {
        return Err(format!("the end year, {end}, is before the start year, {}", content.start_year));
    }
    Ok(())
}

pub fn main_with_args(args: &[String]) -> Result<(), String> {
    let mut it = args.iter();
    match it.next().map(String::as_str) {
        Some("run") => {}
        Some("sweep") => return crate::sweep::main_with_args(&args[1..]),
        Some("scorecard") => return crate::scorecard::main_with_args(&args[1..]),
        Some("lab") => return crate::lab::main_with_args(&args[1..]),
        Some("ablate") => return crate::ablate::main_with_args(&args[1..]),
        Some("atlas") => return crate::atlas::main_with_args(&args[1..]),
        Some("elegance") => return crate::elegance::main_with_args(&args[1..]),
        Some("planet-key") => return planet_key(&args[1..]),
        Some("-h") | Some("--help") | None => {
            println!("{USAGE}\n{PLANET_KEY_USAGE}\n{}\n{}\n{}\n{}\n{}\n{}", crate::sweep::USAGE, crate::scorecard::USAGE, crate::lab::USAGE, crate::ablate::USAGE, crate::atlas::USAGE, crate::elegance::USAGE);
            return Ok(());
        }
        Some(other) => {
            let all = [PLANET_KEY_USAGE, crate::sweep::USAGE, crate::scorecard::USAGE, crate::lab::USAGE, crate::ablate::USAGE, crate::atlas::USAGE, crate::elegance::USAGE].join("\n");
            return Err(format!("unknown command {other:?}\n{USAGE}\n{all}"));
        }
    }
    let mut seed: Option<u64> = None;
    let mut rules = Rules::Game;
    let mut regime: Option<RentRegime> = None;
    let mut out: Option<PathBuf> = None;
    let mut end_year: Option<i64> = None;
    let mut n_families: Option<usize> = None;
    let mut lite = false;
    let mut experimental = false;
    let mut quiet = false;
    let mut params_file: Option<PathBuf> = None;
    let mut content_file: Option<PathBuf> = None;
    let mut edits_file: Option<PathBuf> = None;
    let mut start: Option<String> = None;
    let mut island = crate::island::Island::default();
    while let Some(a) = it.next() {
        let mut value = |name: &str| it.next().cloned().ok_or_else(|| format!("{name} needs a value"));
        match a.as_str() {
            "--seed" => seed = Some(value("--seed")?.parse().map_err(|e| format!("--seed: {e}"))?),
            "--rules" => rules = parse_rules(&value("--rules")?)?,
            "--regime" => {
                let v = value("--regime")?;
                regime = Some(RentRegime::parse(&v).ok_or_else(|| format!("--regime: {v:?} is not landlords or commons"))?);
            }
            "--out" => out = Some(PathBuf::from(value("--out")?)),
            "--end-year" => end_year = Some(value("--end-year")?.parse().map_err(|e| format!("--end-year: {e}"))?),
            "--families" => n_families = Some(value("--families")?.parse().map_err(|e| format!("--families: {e}"))?),
            "--lite" => lite = true,
            "--experimental" => experimental = true,
            "--quiet" => quiet = true,
            "--params" => params_file = Some(PathBuf::from(value("--params")?)),
            "--content" => content_file = Some(PathBuf::from(value("--content")?)),
            "--edits" => edits_file = Some(PathBuf::from(value("--edits")?)),
            "--start" => start = Some(value("--start")?),
            "--island" => island = island.and(&crate::island::Island::parse(&value("--island")?)?),
            "-h" | "--help" => {
                println!("{USAGE}");
                return Ok(());
            }
            other => return Err(format!("unknown option {other:?}\n{USAGE}")),
        }
    }
    let out = out.ok_or_else(|| format!("--out is required\n{USAGE}"))?;
    // the start (docs/rules/landfall.md) is laid over the rules, and a params
    // file overrides both, field by field
    let mut base = rules.params();
    if let Some(w) = &start {
        crate::landfall::set_start(&mut base, w)?;
    }
    // the experimental rules (docs/designs/experimental.md), laid on the start as a new game lays them
    if experimental {
        crate::experimental::lay(&mut base)?;
    }
    let mut P = match &params_file {
        Some(p) => base.load_over(p)?,
        None => base,
    };
    // the island's settings (island.rs), laid over the rules, the start and the file
    island.set(&mut P)?;
    // one land: a parameters file cannot lay another under the run by a field's name
    crate::island::one_land(&P).map_err(|e| format!("--params: {e}"))?;
    P.seed = seed.unwrap_or(if params_file.is_some() { P.seed } else { 7 });
    if let Some(r) = regime {
        P.rent_regime = r;
    }
    if end_year.is_some() {
        P.end_year = end_year;
    }
    if let Some(n) = n_families {
        P.n_families = n;
    }
    let content = match &content_file {
        Some(p) => load_content(p)?,
        None => rules.content(),
    };
    check_end_year(&P, &content)?;
    // read before the run, so that a wrong file is refused at once
    let edits = edits_file.as_deref().map(read_edits).transpose()?;
    // a piece of a globe whose planet is not kept yet is a minute's wait, said
    if !quiet && let Some(line) = crate::globeland::wait_line(&[(P.seed, &P)]) {
        eprintln!("{line}");
    }
    let t0 = std::time::Instant::now();
    let result = match &edits {
        Some(list) => run_edited(&P, content, list, &out, lite)?,
        None => run_scenario(&P, content, &out, !quiet, lite)?,
    };
    if let Some(y) = crate::firms::table_full(&result.state) {
        eprintln!("{}", crate::firms::table_full_message(y, result.state.f_alive.len()));
    }
    if !quiet {
        eprintln!("ran in {:.2} s", t0.elapsed().as_secs_f64());
    }
    let _ = std::io::stdout().write_all(b"done\n");
    Ok(())
}

pub fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Err(e) = main_with_args(&args) {
        eprintln!("{e}");
        std::process::exit(2);
    }
}
