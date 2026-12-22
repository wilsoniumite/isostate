//! The stopwatch as `iso-run run --stopwatch` prints it: for each year every step of a day,
//! the costliest first, each part of a step under it. The steps themselves are named where
//! they are taken, with `base::watch!`.

use crate::memory;
use crate::pace::now;
use base::watch::{self, Clock, Taken};
use std::collections::BTreeMap;
use std::sync::OnceLock;
use std::time::Instant;

/// Parts of a step that took less than this share of the year are left out.
const LEAST: f64 = 0.002;

/// Billionths of a second since it was first asked.
fn nanos() -> u64 {
    static SINCE: OnceLock<Instant> = OnceLock::new();
    let since = *SINCE.get_or_init(now);
    now().duration_since(since).as_nanos() as u64
}

pub(crate) fn start() { watch::start(Clock { now: nanos, asked: memory::asked }); }

#[derive(Clone, Copy, Default)]
struct Sum { nanos: u64, times: u64, asked: u64 }

/// Everything measured in a run.
#[derive(Default)]
pub(crate) struct Sheet { all: BTreeMap<&'static str, Sum>, years: u64 }

impl Sheet {
    /// Takes down a year, and prints it if it is wanted.
    pub fn year(&mut self, year: i32, print: bool) {
        let taken = watch::take();
        for t in &taken {
            let s = self.all.entry(t.name).or_default();
            s.nanos += t.nanos;
            s.times += t.times;
            s.asked += t.asked;
        }
        self.years += 1;
        if print { println!("{}", table(&format!("{year}"), &taken, 1)); }
    }

    /// The mean of all years, when there were several.
    pub fn end(&self) {
        if self.years > 1 {
            let all: Vec<Taken> = self.all.iter().map(|(name, s)| Taken { name, nanos: s.nanos, times: s.times, asked: s.asked }).collect();
            println!("{}", table(&format!("the mean of {} years", self.years), &all, self.years));
        }
        if let Some((now, most)) = memory::held() {
            println!("memory: {:.0} MB now, {:.0} MB at the most", now as f64 / 1e6, most as f64 / 1e6);
        }
    }
}

fn table(what: &str, taken: &[Taken], years: u64) -> String {
    let whole: u64 = taken.iter().filter(|t| !t.name.contains('/')).map(|t| t.nanos).sum();
    let mut out = format!("\n  {what}\n  {:>9} {:>6} {:>11} {:>10} {:>12}  step\n", "seconds", "share", "times", "each, us", "asked memory");
    under(None, 0, taken, whole.max(1) as f64, years.max(1) as f64, &mut out);
    out
}

/// The parts of one step, and below each its own.
fn under(of: Option<&str>, deep: usize, all: &[Taken], whole: f64, years: f64, out: &mut String) {
    let mut here: Vec<&Taken> = all
        .iter()
        .filter(|t| match of {
            None => !t.name.contains('/'),
            Some(of) => t.name.strip_prefix(of).and_then(|n| n.strip_prefix('/')).is_some_and(|n| !n.contains('/')),
        })
        .collect();
    here.sort_by_key(|t| (std::cmp::Reverse(t.nanos), t.name));
    for t in here {
        if deep > 0 && (t.nanos as f64) < whole * LEAST { continue; }
        out.push_str(&format!(
            "  {:>9.3} {:>5.1}% {:>11} {:>10.1} {:>12}  {}{}\n",
            t.nanos as f64 / 1e9 / years,
            100.0 * t.nanos as f64 / whole,
            (t.times as f64 / years).round(),
            t.nanos as f64 / 1e3 / t.times.max(1) as f64,
            (t.asked as f64 / years).round(),
            "  ".repeat(deep),
            t.name.rsplit('/').next().unwrap_or(t.name),
        ));
        under(Some(t.name), deep + 1, all, whole, years, out);
    }
}
