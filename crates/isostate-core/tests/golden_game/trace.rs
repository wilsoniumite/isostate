//! A test-only history. The runs never wait for each other at a checkpoint.
//! Keep short fingerprints of selected fields and the actual generators, so
//! a change of state and a later change of draws can be dated separately.

use isostate_core::{Params, default_content, rng::Rngs, sim};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Mode {
    Off,
    Concurrent,
    Serial,
}

impl Mode {
    pub(super) fn read() -> Self {
        match std::env::var("ISOSTATE_GOLDEN_TRACE").as_deref() {
            Err(std::env::VarError::NotPresent) | Ok("" | "0") => Self::Off,
            Ok("1") => Self::Concurrent,
            Ok("serial") => Self::Serial,
            _ => panic!("ISOSTATE_GOLDEN_TRACE takes 0, 1 or serial"),
        }
    }

    pub(super) fn history(self) -> Option<History> {
        (self != Self::Off).then(History::default)
    }
}

#[derive(Default)]
pub(super) struct History(Vec<Point>);

struct Point {
    when: String,
    fields: Vec<(&'static str, u64)>,
    rngs: Rngs,
}

fn fingerprint(words: impl Iterator<Item = u64>) -> u64 {
    words.fold(0xcbf2_9ce4_8422_2325, |h, w| (h.rotate_left(17) ^ w).wrapping_mul(0x0000_0100_0000_01b3))
}

fn bits(xs: &[f64]) -> u64 {
    fingerprint(xs.iter().map(|x| x.to_bits()))
}

impl History {
    /// Follow run_with and run_year, pausing between the steps. December's
    /// market and the year's close are different points in the same year.
    pub(super) fn run(&mut self, params: &Params) -> sim::RunResult {
        let mut game = sim::start(params, default_content());
        self.note(&game, format!("{} opening", game.year));
        while game.year <= game.end_year {
            let year = game.year;
            for month in 0..12 {
                sim::run_month(&mut game, month).expect("money is conserved");
                self.note(&game, format!("{year}-{:02}", month + 1));
            }
            sim::end_year(&mut game);
            self.note(&game, format!("{year} close"));
        }
        sim::finish(game)
    }

    fn note(&mut self, game: &sim::Sim, when: String) {
        let st = &game.st;
        let n = st.F_count;
        // Leave out future slots, wall time and the chronicle's marks. A
        // history to 1900 has a different length and ranks its last news
        // differently. Include the current raw series row even on that run.
        let fields = vec![
            ("pop", bits(&st.pop)),
            ("wage", bits(&st.wage)),
            ("price", bits(&st.price.data)),
            ("inv", bits(&st.inv.data)),
            ("fill", bits(&st.fill.data)),
            ("hh_cash", bits(&st.hh_cash)),
            ("merch_cash", bits(&st.merch_cash)),
            ("family cash", fingerprint(st.families.iter().map(|f| f.cash.to_bits()))),
            ("F_count", n as u64),
            ("f_alive", fingerprint(st.f_alive[..n].iter().map(|&x| x as u64))),
            ("f_method", fingerprint(st.f_method[..n].iter().map(|&x| x as u64))),
            ("f_cell", fingerprint(st.f_cell[..n].iter().map(|&x| x as u64))),
            ("f_K", bits(&st.f_K[..n])),
            ("f_cash", bits(&st.f_cash[..n])),
            ("f_prod", bits(&st.f_prod[..n])),
            ("method_A", bits(&st.method_A)),
            ("know", bits(&st.know.data)),
            ("harvest_town", bits(&st.harvest_town)),
            ("monthly readings", if game.t == 0 { 0 } else { fingerprint(st.series.data.iter().map(|v| v[game.t - 1].to_bits())) }),
        ];
        self.0.push(Point { when, fields, rngs: game.rngs.clone() });
    }

    /// Compare only the shared span. The number of points is checked in
    /// report so a missing month at the end cannot look like agreement.
    fn difference(&self, other: &Self) -> Option<String> {
        let mut state = None;
        let mut draws = None;
        for (a, b) in self.0.iter().zip(&other.0) {
            assert_eq!(a.when, b.when, "misaligned trace dates");
            if state.is_none() && a.fields != b.fields {
                let names: Vec<_> = a.fields.iter().zip(&b.fields).filter_map(|(x, y)| (x != y).then_some(x.0)).collect();
                state = Some(format!("{} ({})", a.when, names.join(", ")));
            }
            if draws.is_none() && a.rngs != b.rngs {
                let (x, y) = (&a.rngs, &b.rngs);
                let changed = [
                    ("world", x.world != y.world),
                    ("names", x.names != y.names),
                    ("firms", x.firms != y.firms),
                    ("tech", x.tech != y.tech),
                    ("people", x.people != y.people),
                    ("rail", x.rail != y.rail),
                    ("misc", x.misc != y.misc),
                    ("harvest", x.harvest != y.harvest),
                ];
                let names: Vec<_> = changed.iter().filter_map(|&(name, different)| different.then_some(name)).collect();
                draws = Some(format!("{} ({})", a.when, names.join(", ")));
            }
            if state.is_some() && draws.is_some() {
                break;
            }
        }
        if state.is_none() && draws.is_none() {
            return None;
        }
        Some(format!("First state difference {}. First RNG difference {}.", state.as_deref().unwrap_or("none"), draws.as_deref().unwrap_or("none")))
    }
}

/// Report all three pairs even when the ordinary hash check will fail.
pub(super) fn report(start: &str, mode: Mode, short: &History, one: &History, two: &History) -> bool {
    let count = |year: i64| 1 + (year - 1750 + 1) as usize * 13;
    assert_eq!(short.0.len(), count(super::TURN));
    assert_eq!(one.0.len(), count(super::END));
    assert_eq!(two.0.len(), count(super::END));
    let mut different = false;
    for (pair, a, b) in [("1900 vs 2050 first", short, one), ("1900 vs 2050 second", short, two), ("2050 first vs second", one, two)] {
        let result = a.difference(b);
        different |= result.is_some();
        eprintln!("Golden trace {start} {mode:?} {pair} ({} checkpoints). {}", a.0.len(), result.as_deref().unwrap_or("Tracked fields and RNG streams agree."));
    }
    different
}

#[test]
fn the_trace_separates_december_from_the_close_and_stops_at_the_shorter_run() {
    let point = |when: &str| Point { when: when.to_owned(), fields: vec![("wage", 1)], rngs: isostate_core::rng::make_rngs(7) };
    let short = History(vec![point("1900-12"), point("1900 close")]);
    let mut long = History(vec![point("1900-12"), point("1900 close"), point("1901-01")]);
    long.0[2].fields[0].1 = 2;
    assert_eq!(short.difference(&long), None);
    isostate_core::rng::random(&mut long.0[1].rngs.harvest);
    let diff = short.difference(&long).unwrap();
    assert!(diff.contains("1900 close (harvest)") && !diff.contains("wage"));
    long.0[0].fields[0].1 = 2;
    let diff = short.difference(&long).unwrap();
    assert!(diff.contains("1900-12 (wage)") && diff.contains("1900 close (harvest)"));
}
