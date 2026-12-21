//! Laws by voice beside a run (docs/rules/voice.md):
//!
//! ```text
//! cargo run -p isostate-core --profile work --example voice_years -- SEED TO [vote=N] [start=half]
//! ```
//!
//! plays planet SEED from the start asked for (half settled unless said) to
//! the year TO with the laws coming by voice and every law left to Automatic
//! (`vote=N` holds the vote at 0 the owners to 3 everybody), and writes each
//! step the voice made as it is made, a line every ten years of where the
//! laws stand, and at the end the years of the firsts beside England's.
#![allow(non_snake_case)]

use isostate_core::params::Rules;
use isostate_core::sim;
use isostate_core::voice::{self, WEIGHED};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let seed: u64 = args.first().and_then(|s| s.parse().ok()).unwrap_or(7);
    let to: i64 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(1950);
    let opt = |k: &str| args.iter().find_map(|a| a.strip_prefix(&format!("{k}=")).map(str::to_string));
    let start = opt("start").unwrap_or_else(|| "half".to_string());
    let mut P = isostate_core::report::params(seed, &start, Some(to)).expect("params");
    P.state.voice = 1.0;
    if let Some(v) = opt("vote") {
        P.state.vote = v.parse().expect("vote=N");
    }
    let mut s = sim::try_start(&P, Rules::Game.content()).expect("a game");
    let mut said = 0;
    let mut stopped = None;
    while s.year <= s.end_year {
        let mut err = None;
        for month in 0..12 {
            if let Err(e) = sim::run_month(&mut s, month) {
                err = Some(format!("{}: {e}", s.year));
                break;
            }
        }
        if let Some(e) = err {
            stopped = Some(e);
            break;
        }
        sim::end_year(&mut s);
        let year = s.year - 1;
        let st = &s.st;
        for a in &st.voice.acts[said..] {
            println!(
                "{} {} {} -> {}  support {:+.4}  voices {:.2}/{:.2}  shares w {:+.4} o {:+.4}  costs {:.4}/{:.4}",
                a.year,
                a.law,
                voice::word(&a.law, a.from),
                voice::word(&a.law, a.to),
                a.support,
                a.voices[0],
                a.voices[1],
                a.shares[0],
                a.shares[1],
                a.costs[0],
                a.costs[1]
            );
        }
        said = st.voice.acts.len();
        if year % 10 == 0 {
            let py = st.purse.years.last();
            let ay = st.ages.years.last();
            let answers: Vec<String> = WEIGHED.iter().map(|n| format!("{}={}", n.trim_start_matches("state."), voice::answer(st, n))).collect();
            println!(
                "  {year}: people {:.0}, vote {}, {}; rent {:.3e} coverage {:.3} rate on pay {:.3} on rent {:.3}; dearth_k {:.2}; held {:?} vote {} costs {:.4}/{:.4}",
                ay.map_or(f64::NAN, |a| a.people),
                voice::vote(st, &s.params),
                answers.join(" "),
                py.map_or(f64::NAN, |y| y.rent),
                py.map_or(f64::NAN, |y| y.coverage),
                st.purse.rate,
                st.purse.rent_rate,
                ay.map_or(f64::NAN, |a| a.dearth_k),
                st.voice.held,
                st.voice.vote_held,
                st.voice.costs[0],
                st.voice.costs[1]
            );
        }
    }
    if let Some(e) = &stopped {
        println!("stopped: {e}");
    }
    let acts = &s.st.voice.acts;
    let first = |law: &str, pred: &dyn Fn(f64) -> bool| acts.iter().find(|a| a.law == law && pred(a.to)).map_or("—".to_string(), |a| format!("{}", a.year + 1));
    let widen: Vec<String> = acts.iter().filter(|a| a.law == "state.vote").map(|a| format!("{} {}", a.year + 1, voice::word("state.vote", a.to))).collect();
    println!("planet {seed} to {}: vote widened {}", s.year - 1, if widen.is_empty() { "never".to_string() } else { widen.join(", ") });
    println!(
        "firsts: school {} (England 1870), pension {} (1908), relief {} (the poor law, long before), rent dividend {}, tax on rent {}, university places {}",
        first("state.school_years", &|x| x > 0.0),
        first("state.pension_share", &|x| x > 0.0),
        first("state.relief", &|x| x > 0.0),
        first("rent_by_head", &|x| x > 0.0),
        first("state.tax", &|x| x > 0.0),
        first("state.university_share", &|x| x > 0.0)
    );
    for e in s.events.iter().filter(|e| e.title.contains("by vote") || e.title.starts_with("The vote widened")).take(6) {
        println!("news {:.0}: {} — {}", e.year, e.title, e.text);
    }
}
