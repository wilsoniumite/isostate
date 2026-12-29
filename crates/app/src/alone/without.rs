//! Rules switched off, and whether anybody missed them.
//!
//! A guess that was put in stays in: each has a reason, and nobody asks afterwards what it holds up. So this takes some of the given numbers to nought
//! together, lives the same countries with and without them, and holds the two against each other by the goals of a first century. What nobody misses can go.
//! What is missed is cut in half and tried again, until it is known which number it was.
//!
//! It lives nothing itself: it calls this same program once for each country (`iso-run run`), several side by side, with one thread each, and keeps
//! their sheets. So it can be broken off and goes on where it was, and the lives as the game is serve for every bundle.

use super::Command;
use super::args::Args;
use super::planet::save;
use super::setup::givens;
use crate::pace::now;
use base::*;
use game::vitals::{LIST, Of};
use std::collections::VecDeque;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command as Program;
use std::sync::Mutex;

pub(crate) const WITHOUT: Command = Command {
    name: "without",
    short: "switches some given numbers off, lives the same countries with and without them, and says whether anybody missed them",
    help: "
iso-run without: takes a bundle of given numbers to nought, lives two planets with two lucks each beside the same as
the game is, and prints what differs by the goals of a first century, with a word on whether it is more than luck. A
bundle that hurts is cut in half, and each half is tried again, until it is known which number is missed.

  iso-run without KNACKS,TRIES_FIRST=1,PUSHED_ON,BARNS_LOW,BEASTS_DROWN,SILT_KG,HOPEFUL --years 10 --out D:/night
  iso-run without --guesses trade:: --by 12 --years 10 --out D:/night

  KEY,KEY=VALUE,..  the numbers, by their whole key or its last part. Without a value it is nought. Look first at what
                    the rule does with it: where something is multiplied, off is 1. With TRIES_FIRST at nought, for one,
                    no works with many machines ever takes to a new one, and that is another rule and not none
  --guesses KEY     every number that was chosen by hand and whose key begins so, all at nought. Leave those of people
                    alone: a country starved without them
  --by N            begins with bundles of so many (default: all in one)
  --years N         so many years from 1750 (default 10)
  --planets N,N     (default 5,7)    --lucks N,N   (default 1,2)    --cut WIDE_KM,TALL_KM (default 120,160)
  --at-once N       so many countries side by side, one thread each (default 4)
  --no-halves       does not cut what hurts
  --list            says only which bundles it would begin with
  --out FOLDER      where the lives are kept (default: saves/trials/without). What lies there already is not lived again, so
                    the same with more lucks costs only those. The lives of another program are not taken
  --program FILE    another iso-run that lives them (default: this one)
  --shelf FOLDER    where planets are kept (default: beside the lives)

How long it takes: with ten others at work on the computer one thread lived ten years of planet 7 in 10 to 13 minutes and of
planet 5 in 18 to 21; twenty years in 22 to 28 and in 47 to 63. So a bundle of ten years, four lives side by side, is ready
in some 20 minutes and one of twenty in an hour. The four as the game is come once on top, and each half costs as much as
the whole. Of --cut 60,80 twenty years took 14 to 23 minutes.

`More than luck` is what comes by chance in one of twenty figures; `hurts` asks for one of a hundred, and for two in a
hundred of the figure at the least. The column `seen from` says from how much on a difference would have been called more
than luck: what is less than that may be there and nobody has seen it. Four pairs of lives say only what is plain. Before
a rule goes, ask again with --lucks 1,2,3,4.
",
    run,
};

#[derive(Clone, Copy, PartialEq)]
enum Fold { Last, Mean, Sum }
use Fold::{Last, Mean, Sum};

/// How the years of each figure become one, and which way is good; nought where neither is. `tools/goals.py` has the same for the scripts.
const FIGURES: [(&str, Fold, i32); 27] = [
    ("field_land", Last, 1), ("wild_land", Last, -1),
    ("ideas_anywhere", Last, 1), ("ideas_used", Last, 1), ("ideas_do", Last, 1), ("power_water", Last, 1), ("power_wind", Last, 1), ("power_steam", Last, 1), ("power_engine", Last, 1), ("power_wire", Last, 1),
    ("works_run", Last, 1), ("works_count", Last, 0), ("works_hands", Last, 1), ("in_use", Mean, 1), ("investment", Mean, 1), ("investment_share", Mean, 1),
    ("off_the_land", Last, -1), ("land_hours_share", Last, -1), ("each_feeds", Last, 1), ("in_towns", Last, 1),
    ("all_people", Last, 0), ("hungry", Mean, -1), ("deaths", Sum, -1), ("price_level", Last, 0), ("dearest", Last, -1), ("coin_lies", Last, -1), ("thread_seconds", Mean, 0),
];

/// Of the figures that are held together, so much may look like more than luck by chance.
const BY_CHANCE: f64 = 0.05;
/// From how many times its own uncertainty a mean difference is more than luck, and from how many it hurts, by the pairs of lives there are: one in twenty and one in a hundred
/// by Student's table. More than nine pairs are taken for nine.
const MORE_THAN_LUCK: [f64; 10] = [f64::INFINITY, f64::INFINITY, 12.7, 4.30, 3.18, 2.78, 2.57, 2.45, 2.36, 2.31];
const HURTS: [f64; 10] = [f64::INFINITY, f64::INFINITY, 63.7, 9.92, 5.84, 4.60, 4.03, 3.71, 3.50, 3.36];
/// No rule is kept for the sake of less.
const WORTH_A_RULE: f64 = 0.02;

type Bundle = Vec<(String, f64)>;

/// What is lived, and where it lies.
struct Trial { program: PathBuf, shelf: PathBuf, out: PathBuf, years: i32, planets: Vec<u64>, lucks: Vec<u64>, cut: String, at_once: usize }

/// The years of one life by the names of their columns.
struct Life { heads: Vec<String>, rows: Vec<Vec<Option<f64>>> }

fn run(args: &mut Args) -> Result<(), String> {
    let mut bundle: Bundle = Vec::new();
    for word in args.next().iter().flat_map(|t| t.split(',')) {
        let (key, value) = word.split_once('=').unwrap_or((word, "0"));
        // By the same function that every other command reads them with.
        let mut one = Args::new(vec!["--given".into(), format!("{key}={value}")]);
        bundle.extend(givens(&mut one)?.changed().map(|(k, v)| (k.to_string(), v)));
    }
    if let Some(of) = args.text("guesses")? {
        let guesses = world::all_givens().into_iter().filter(|g| g.key.starts_with(&of) && g.mark == Mark::Chosen && g.value != 0.0);
        bundle.extend(guesses.map(|g| (g.key.to_string(), 0.0)));
    }
    if bundle.is_empty() { return Err("which numbers? `iso-run without --help` says how they are written".to_string()); }
    let whole = |args: &mut Args, name: &str, usual: &str| -> Result<Vec<u64>, String> { args.text(name)?.unwrap_or(usual.to_string()).split(',').map(|n| n.trim().parse().map_err(|e| format!("--{name} {n}: {e}"))).collect() };
    let (years, by) = (args.number("years", 10)?.max(1), args.number("by", usize::MAX)?.max(1));
    let (planets, lucks) = (whole(args, "planets", "5,7")?, whole(args, "lucks", "1,2")?);
    let out = PathBuf::from(args.text("out")?.unwrap_or("saves/trials/without".to_string()));
    let program = args.text("program")?.map_or_else(std::env::current_exe, |p| Ok(PathBuf::from(p))).map_err(|e| e.to_string())?;
    let shelf = args.text("shelf")?.map_or_else(|| out.join("shelf"), PathBuf::from);
    let trial = Trial { program, shelf, years, planets, lucks, cut: args.text("cut")?.unwrap_or("120,160".to_string()), at_once: args.number("at-once", 4)?.max(1), out };
    let (halves, list) = (!args.flag("no-halves"), args.flag("list"));
    args.done()?;
    if list {
        for (n, b) in bundle.chunks(by.min(bundle.len())).enumerate() { println!("{:>3}  {}", n + 1, named(b)); }
        return Ok(());
    }
    trial.is_ours()?;

    let begun = now();
    trial.planets_there()?;
    let mut open: VecDeque<Bundle> = bundle.chunks(by.min(bundle.len())).map(<[_]>::to_vec).collect();
    let (mut goes, mut missed, mut together): (Bundle, Bundle, Vec<Bundle>) = Default::default();
    while let Some(these) = open.pop_front() {
        let at = now();
        let lived = trial.live(&[Vec::new(), these.clone()])?;
        let hurts = trial.held_together(&these)?;
        if lived > 0 { println!("{lived} lives in {:.0} minutes", at.elapsed().as_secs_f64() / 60.0); }
        if hurts.is_empty() { goes.extend(these); continue; }
        if these.len() == 1 { missed.extend(these); continue; }
        together.push(these.clone());
        if !halves { continue; }
        let (a, b) = these.split_at(these.len() / 2);
        println!("It is cut in half: {}; and {}", named(a), named(b));
        // One after the other in what is told, and side by side in what is lived.
        let (at, lived) = (now(), trial.live(&[a.to_vec(), b.to_vec()])?);
        println!("{lived} lives in {:.0} minutes", at.elapsed().as_secs_f64() / 60.0);
        open.push_front(b.to_vec());
        open.push_front(a.to_vec());
    }
    println!("\nAll of it took {:.0} minutes", begun.elapsed().as_secs_f64() / 60.0);
    if !goes.is_empty() { println!("Nobody missed, in {years} years: {}", named(&goes)); }
    if !missed.is_empty() { println!("Missed by itself: {}", named(&missed)); }
    for b in together.iter().filter(|b| b.iter().all(|k| !missed.contains(k))) { println!("{}: {}", if halves { "Missed only all together, or by luck" } else { "Missed, and not cut" }, named(b)); }
    Ok(())
}

/// The last part of a key is enough for whoever knows them.
fn named(bundle: &[(String, f64)]) -> String {
    bundle.iter().map(|(k, v)| { let k = k.rsplit("::").next().unwrap_or(k); if *v == 0.0 { k.to_string() } else { format!("{k}={v}") } }).collect::<Vec<_>>().join(", ")
}

impl Trial {
    fn folder(&self, bundle: &Bundle) -> PathBuf {
        if bundle.is_empty() { return self.out.join("as-it-is"); }
        let text: String = bundle.iter().map(|(k, v)| format!("{k}={v} ")).collect();
        let first = bundle[0].0.rsplit("::").next().unwrap_or("").to_lowercase();
        self.out.join(if bundle.len() == 1 { format!("{first}-{:08x}", keep::fingerprint(text.as_bytes()) as u32) } else { format!("{first}-and-{}-{:08x}", bundle.len() - 1, keep::fingerprint(text.as_bytes()) as u32) })
    }
    fn sheet(&self, bundle: &Bundle, planet: u64, luck: u64) -> PathBuf { self.folder(bundle).join(format!("{planet}-{luck}.csv")) }

    /// Lives of another program say nothing of this one.
    fn is_ours(&self) -> Result<(), String> {
        let bytes = fs::read(&self.program).map_err(|e| format!("{}: {e}", self.program.display()))?;
        let (file, text) = (self.out.join("program.txt"), format!("{:016x} cut {}\n", keep::fingerprint(&bytes), self.cut));
        match fs::read_to_string(&file) {
            Ok(there) if there != text => Err(format!("in {} lie the lives of another program, or of another cut: say another --out, or take them away", self.out.display())),
            Ok(_) => Ok(()),
            Err(_) => save(&file, text.as_bytes()),
        }
    }

    fn of_planet(&self, planet: u64) -> Vec<String> { ["--quick", "--number", &planet.to_string(), "--shelf", &self.shelf.to_string_lossy()].map(str::to_string).to_vec() }

    /// Made before several ask for one at once.
    fn planets_there(&self) -> Result<(), String> {
        for p in &self.planets {
            let made = Program::new(&self.program).arg("look").args(self.of_planet(*p)).output().map_err(|e| format!("{}: {e}", self.program.display()))?;
            if !made.status.success() { return Err(format!("planet {p} could not be made: {}", String::from_utf8_lossy(&made.stderr))); }
        }
        Ok(())
    }

    /// Lives what is not lived yet, some of them side by side. How many those were.
    fn live(&self, bundles: &[Bundle]) -> Result<usize, String> {
        let mut jobs: VecDeque<(Bundle, u64, u64)> = VecDeque::new();
        for p in &self.planets { for l in &self.lucks { for b in bundles {
            // One that stopped too early is known, and stops again.
            if Life::read(&self.sheet(b, *p, *l)).rows.len() < self.years as usize && !self.stopped(b, *p, *l) { jobs.push_back((b.clone(), *p, *l)); }
        } } }
        let many = jobs.len();
        let (jobs, fault) = (Mutex::new(jobs), Mutex::new(None));
        std::thread::scope(|s| {
            for _ in 0..self.at_once.min(many) {
                s.spawn(|| loop {
                    let Some((bundle, planet, luck)) = jobs.lock().unwrap().pop_front() else { return };
                    if let Err(why) = self.one(&bundle, planet, luck) { *fault.lock().unwrap() = Some(why); return; }
                });
            }
        });
        fault.into_inner().unwrap().map_or(Ok(many), Err)
    }

    fn one(&self, bundle: &Bundle, planet: u64, luck: u64) -> Result<(), String> {
        let sheet = self.sheet(bundle, planet, luck);
        let fault = |e: std::io::Error| format!("{}: {e}", sheet.display());
        fs::create_dir_all(self.folder(bundle)).map_err(fault)?;
        fs::write(self.folder(bundle).join("numbers.txt"), bundle.iter().map(|(k, v)| format!("{k}={v}\n")).collect::<String>()).map_err(fault)?;
        // Without a marker it was broken off, and with one it was lived for so many years, or stopped before them.
        let done = sheet.with_extension("done");
        if done.exists() { fs::remove_file(&done).map_err(fault)?; }
        let printed = fs::File::create(sheet.with_extension("txt")).map_err(fault)?;
        let mut run = Program::new(&self.program);
        run.arg("run").args(self.of_planet(planet)).args(["--cut", &self.cut, "--before", "0", "--luck", &luck.to_string(), "--to", &(calendar::FIRST_YEAR + self.years).to_string(), "--out", &sheet.to_string_lossy()]);
        for (k, v) in bundle { run.args(["--given", &format!("{k}={v}")]); }
        run.env("RAYON_NUM_THREADS", "1").stdout(printed.try_clone().map_err(fault)?).stderr(printed);
        run.status().map_err(|e| format!("{}: {e}", self.program.display()))?;
        fs::write(done, format!("{}\n", self.years)).map_err(fault)
    }

    /// Did it come to a stop before its last year?
    fn stopped(&self, bundle: &Bundle, planet: u64, luck: u64) -> bool {
        let sheet = self.sheet(bundle, planet, luck);
        let asked = fs::read_to_string(sheet.with_extension("done")).ok().and_then(|t| t.trim().parse::<usize>().ok());
        asked.is_some_and(|years| Life::read(&sheet).rows.len() < years)
    }

    /// Prints a bundle beside the same countries as they are. What is worse by more than luck and by enough to keep a rule for.
    fn held_together(&self, bundle: &Bundle) -> Result<Vec<String>, String> {
        let plain = Bundle::new();
        let mut pairs: Vec<(String, Life, Life)> = Vec::new();
        let (mut hurts, mut gains): (Vec<String>, Vec<String>) = Default::default();
        println!("\nWithout {}", named(bundle));
        for p in &self.planets { for l in &self.lucks {
            let [a, b] = [&plain, bundle].map(|b| Life::read(&self.sheet(b, *p, *l)));
            if a.rows.len() < self.years as usize { return Err(format!("planet {p} with luck {l} stopped as it is after {} years: {}", a.rows.len(), last_words(&self.sheet(&plain, *p, *l)))); }
            if b.rows.len() < self.years as usize { hurts.push(format!("planet {p} with luck {l} stopped after {} years: {}", b.rows.len(), last_words(&self.sheet(bundle, *p, *l)))); continue; }
            pairs.push((format!("{p}:{l}"), a, b));
        } }
        // A rule by which nothing ever went leaves the same history behind, to the last figure.
        let idle: Vec<&str> = pairs.iter().filter(|(_, a, b)| a.is_like(b, self.years)).map(|p| p.0.as_str()).collect();
        if !idle.is_empty() { println!("  The very same history in {} of {} lives ({}): nothing went by them there", idle.len(), pairs.len(), idle.join(", ")); }
        println!("  {:<20}{:>12}{:>12}{:>9}{:>7}{:>11}  {}", format!("years: {}", self.years), "as it is", "without", "in 100", "t", "seen from", pairs.iter().map(|p| format!("{:>7}", p.0)).collect::<String>());
        let (mut of, mut told, mut more, mut blind) = (None, 0, 0, Vec::new());
        for (key, fold, good) in FIGURES {
            let v = LIST.iter().find(|v| v.key == key).ok_or(format!("no such figure is counted any more: {key}"))?;
            let both: Vec<[f64; 2]> = pairs.iter().filter_map(|(_, a, b)| Some([a.figure(key, fold, self.years)?, b.figure(key, fold, self.years)?])).collect();
            if both.len() < pairs.len() || both.iter().all(|x| x[0] == 0.0 && x[1] == 0.0) { continue; }
            if of != Some(v.of) { println!("{}", match v.of { Of::Land => "LAND TAKEN IN", Of::NewWays => "NEW WAYS IN USE", Of::Works => "WORKS", Of::OutOfTheFields => "OUT OF THE FIELDS", Of::Guard => "GUARDS", Of::Health => "THE PROGRAM" }); of = Some(v.of); }
            // Each pair by its own size: planets are not equally large. Beside the mean of both, so that something can come of nothing.
            let apart: Vec<f64> = both.iter().map(|[a, b]| if a == b { 0.0 } else { 2.0 * (b - a) / (a.abs() + b.abs()) }).collect();
            let n = apart.len();
            let mean = apart.iter().sum::<f64>() / n as f64;
            let spread = (apart.iter().map(|d| (d - mean) * (d - mean)).sum::<f64>() / (n.max(2) - 1) as f64).sqrt();
            let unsure = (spread / (n as f64).sqrt()).max(1e-12);
            let t = if mean == 0.0 { 0.0 } else { mean / unsure };
            let is_more = t.abs() >= MORE_THAN_LUCK[n.min(9)];
            // The seconds are those of a computer on which others are at work.
            if v.of != Of::Health { (told, more) = (told + 1, more + usize::from(is_more)); }
            if good != 0 { blind.push(MORE_THAN_LUCK[n.min(9)] * unsure); }
            let worse = mean * f64::from(good) < 0.0;
            let bad = worse && t.abs() >= HURTS[n.min(9)] && mean.abs() >= WORTH_A_RULE;
            if bad { hurts.push(format!("{key} {} in 100", more_or_less(mean))); }
            if is_more && good != 0 && !worse && mean.abs() >= WORTH_A_RULE { gains.push(format!("{key} {} in 100", more_or_less(mean))); }
            let word = if bad { "  HURTS" } else if !is_more { "" } else if good == 0 { "  more than luck" } else if worse { "  more than luck, worse" } else { "  more than luck, better" };
            let of_all = |i: usize| both.iter().map(|x| x[i]).sum::<f64>() / n as f64;
            println!("  {key:<20}{:>12}{:>12}{:>9}{t:>+7.1}{:>11}  {}{word}", written(of_all(0)), written(of_all(1)), more_or_less(mean), more_or_less(MORE_THAN_LUCK[n.min(9)] * unsure), apart.iter().map(|d| format!("{:>7}", more_or_less(*d))).collect::<String>());
        }
        println!("{more} of {told} figures differ by more than luck; {:.1} would by chance alone", told as f64 * BY_CHANCE);
        blind.sort_by(f64::total_cmp);
        let unseen = blind.get(blind.len() / 2).map_or(String::new(), |x| format!(", but in half of the figures less than {:.0} in 100 would not have been seen", 100.0 * x));
        println!("{}", if hurts.is_empty() { format!("Nobody misses it{unseen}") } else { format!("It hurts: {}", hurts.join("; ")) });
        if !gains.is_empty() { println!("Better without: {}", gains.join("; ")); }
        Ok(hurts)
    }
}

impl Life {
    /// The counts lie beside the sheet. None where nobody has lived it.
    fn read(sheet: &Path) -> Life {
        let text = fs::read_to_string(sheet.with_extension("vitals.csv")).unwrap_or_default();
        let mut lines = text.lines();
        let heads = lines.next().unwrap_or_default().split(',').map(str::to_string).collect();
        Life { heads, rows: lines.map(|l| l.split(',').map(|c| c.parse().ok()).collect()).collect() }
    }
    /// Every figure of every year the same, but for what the computer needed.
    fn is_like(&self, other: &Life, years: i32) -> bool {
        let of = |l: &Life| -> Vec<Vec<Option<f64>>> { l.rows.iter().take(years as usize).map(|r| l.heads.iter().zip(r).filter(|h| !["thread_seconds", "year_mb"].contains(&h.0.as_str())).map(|x| *x.1).collect()).collect() };
        self.heads == other.heads && of(self) == of(other)
    }
    fn figure(&self, key: &str, fold: Fold, years: i32) -> Option<f64> {
        let at = self.heads.iter().position(|h| h == key)?;
        let all: Vec<f64> = self.rows.iter().take(years as usize).filter_map(|r| *r.get(at)?).collect();
        match fold { Last => all.last().copied(), Mean => (!all.is_empty()).then(|| all.iter().sum::<f64>() / all.len() as f64), Sum => Some(all.iter().sum()) }
    }
}

/// A difference beside the mean of both, said as what the second has more or less than the first, in a hundred.
fn more_or_less(apart: f64) -> String { if apart < 2.0 { format!("{:+.1}", 100.0 * ((2.0 + apart) / (2.0 - apart) - 1.0)) } else { "any".to_string() } }

fn last_words(sheet: &Path) -> String { fs::read_to_string(sheet.with_extension("txt")).unwrap_or_default().lines().rev().filter(|l| !l.trim().is_empty()).take(2).collect::<Vec<_>>().join(" / ") }

fn written(x: f64) -> String { if x.abs() >= 1000.0 { format!("{x:.0}") } else if x.abs() >= 1.0 { format!("{x:.2}") } else { format!("{x:.4}") } }
