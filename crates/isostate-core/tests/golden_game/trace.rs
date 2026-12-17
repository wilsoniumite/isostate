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
    #[cfg(feature = "wage-trace")]
    market: Vec<isostate_core::econ::WageTrace>,
}

/// The first different market may precede the first difference in a
/// recorded price. Keep the candidate wage apart from a shortage ruling.
#[cfg(feature = "wage-trace")]
fn market_difference(a: &Point, b: &Point) -> Option<String> {
    use isostate_core::econ::WageTrace;
    for (x, y) in a.market.iter().zip(&b.market) {
        if x.town != y.town {
            return Some(format!("{} active towns differ, {} vs {}", a.when, x.town, y.town));
        }
        if x.fields != y.fields || x.land != y.land {
            let mut rows = Vec::new();
            for (i, name) in WageTrace::NAMES.iter().enumerate() {
                let (p, q) = (x.fields[i], y.fields[i]);
                if p != q {
                    rows.push(if matches!(*name, "land coefficients" | "works") {
                        format!("{name} fingerprints {p:#018x} vs {q:#018x}")
                    } else {
                        format!("{name} {:?} vs {:?}", f64::from_bits(p), f64::from_bits(q))
                    });
                }
            }
            for ((name, p), q) in WageTrace::LAND.iter().zip(x.land).zip(y.land) {
                if p != q {
                    rows.push(format!("{name} fingerprints {p:#018x} vs {q:#018x}"));
                }
            }
            return Some(format!("{} town {} ({})", a.when, x.town, rows.join(", ")));
        }
    }
    (a.market.len() != b.market.len()).then(|| format!("{} number of active towns", a.when))
}

fn fingerprint(words: impl Iterator<Item = u64>) -> u64 {
    words.fold(0xcbf2_9ce4_8422_2325, |h, w| (h.rotate_left(17) ^ w).wrapping_mul(0x0000_0100_0000_01b3))
}

fn bits(xs: &[f64]) -> u64 {
    fingerprint(xs.iter().map(|x| x.to_bits()))
}

/// On the months where earlier comparisons parted, settle the
/// labour market again from the same opening state. Evaluate all forty
/// midpoints on this copy, even when Newton's shortcut would skip them.
#[cfg(feature = "wage-trace")]
fn check_plain(game: &sim::Sim, mut before: isostate_core::State, month: usize) {
    before.plain_bisection = true;
    isostate_core::econ::step_month(&mut before, &game.content, &game.params);
    let observed = &game.st.wage_trace;
    assert!(!observed.is_empty());
    assert_eq!(observed.len(), before.wage_trace.len());
    for (x, y) in observed.iter().zip(&before.wage_trace) {
        assert_eq!(x.town, y.town);
        assert_eq!(x.land, y.land, "{}-{month:02} town {}, land hires", game.year, x.town);
        // The estimate of the root itself is absent on the plain path.
        for (i, label) in isostate_core::econ::WageTrace::NAMES.iter().enumerate() {
            if *label != "root" {
                assert_eq!(x.fields[i], y.fields[i], "{}-{month:02} town {} {label}, shortcut vs plain: {x:?} vs {y:?}", game.year, x.town);
            }
        }
    }
    eprintln!("Golden wages {}-{month:02}: shortcut and plain agree in {} active towns.", game.year, observed.len());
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
                #[cfg(feature = "wage-trace")]
                let before = matches!((year, month), (1751 | 1921, 7) | (1932, 4)).then(|| game.st.clone());
                sim::run_month(&mut game, month).expect("money is conserved");
                #[cfg(feature = "wage-trace")]
                if let Some(state) = before {
                    check_plain(&game, state, month + 1);
                }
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
            ("expected prices", bits(&st.pexp.data)),
            ("outflow", bits(&st.outflow.data)),
            ("previous land labour", bits(&st.ex_Lprev)),
            ("cart bill", bits(&st.cart_bill)),
            ("carters", bits(&st.carters)),
            ("implements", bits(&st.imp_pc)),
            ("tools multiplier", bits(&st.tools_mult)),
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
            ("f_fill", bits(&st.f_fill[..n])),
            ("f_labor", bits(&st.f_labor[..n])),
            ("method_A", bits(&st.method_A)),
            ("know", bits(&st.know.data)),
            ("harvest_town", bits(&st.harvest_town)),
            ("monthly readings", if game.t == 0 { 0 } else { fingerprint(st.series.data.iter().map(|v| v[game.t - 1].to_bits())) }),
        ];
        self.0.push(Point {
            when, fields, rngs: game.rngs.clone(),
            #[cfg(feature = "wage-trace")]
            market: st.wage_trace.clone(),
        });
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
        #[cfg(feature = "wage-trace")]
        let market = self.0.iter().zip(&other.0).find_map(|(a, b)| market_difference(a, b));
        #[cfg(not(feature = "wage-trace"))]
        let market: Option<String> = None;
        if state.is_none() && draws.is_none() && market.is_none() {
            return None;
        }
        let extra = market.map_or_else(String::new, |v| format!(" First labour market difference {v}."));
        Some(format!("First state difference {}. First RNG difference {}.{extra}", state.as_deref().unwrap_or("none"), draws.as_deref().unwrap_or("none")))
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
    let point = |when: &str| Point {
        when: when.to_owned(), fields: vec![("wage", 1)], rngs: isostate_core::rng::make_rngs(7),
        #[cfg(feature = "wage-trace")]
        market: Vec::new(),
    };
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

#[cfg(feature = "wage-trace")]
#[test]
fn trace_finds_the_market_even_when_the_shortage_rule_hides_the_wage() {
    let history = || History(vec![Point {
        when: "1834-08".into(), fields: Vec::new(), rngs: isostate_core::rng::make_rngs(7),
        market: vec![isostate_core::econ::WageTrace { town: 3, fields: [0; 12], land: [0; 7] }],
    }]);
    let first = history();
    let mut second = history();
    assert!(first.difference(&second).is_none());
    second.0[0].market[0].fields[10] = 4.0_f64.to_bits();
    let diff = first.difference(&second).unwrap();
    assert!(diff.contains("1834-08 town 3 (before shortage 0.0 vs 4.0)") && !diff.contains("after shortage"));
    let mut later = history();
    later.0[0].market[0].land[5] = 9;
    let diff = first.difference(&later).unwrap();
    assert!(diff.contains("1834-08 town 3 (task hires fingerprints") && !diff.contains("base hires"));
}
