//! The pit's machines and the ladders read (docs/designs/pit-machines.md at v0.6.0; `p.era.rungs`): with rungs off
//! the tasks pass is main's (the pit's two machines are never offered and every other machine's quality is
//! its use's `pace` and `cap`); on, every use's quality is its ladder, whole from each rung's year, and never
//! falls with the year; the year's menu keeps its atoms and its books at the steps; and its prices are the
//! same to the bit at one thread and at four. Every test plays with the switches it names and every other off.

use isostate_matter::era::{self, Before, Carry, EraCtx, EraSettings};
use isostate_matter::principles::{self, Settings};
use isostate_matter::tasks_rule::{self, ladder_quality};
use isostate_matter::{history, labour, machines, worlds};

const PIT: [&str; 2] = ["pit_haulage", "pit_minding"];

fn settings(rungs: bool) -> Settings {
    let mut s = Settings::default();
    s.set("era.tasks", 1.0).unwrap();
    if rungs {
        s.set("era.rungs", 1.0).unwrap();
    }
    s
}

fn earth_with(s: &Settings) -> worlds::Setup {
    worlds::setup_with(&worlds::load(&worlds::dir().join("others").join("earth.toml")), None, s)
}

#[test]
fn rungs_turns_tasks_and_hand_on_and_is_off_by_default() {
    let d = EraSettings::default();
    assert!(!d.rungs);
    let mut s = EraSettings::default();
    s.set("rungs", 1.0).unwrap();
    assert!(s.rungs && s.tasks && s.hand);
}

/// Off, the pit's machines are never offered, and every machine offered has its use's `pace` and `cap`
/// quality; on, the pit's machines are offered once found and priced, and every quality is the ladder's.
#[test]
fn off_the_pit_s_machines_are_not_offered_and_pace_and_cap_are_read() {
    let rule = tasks_rule::rule();
    let table = machines::table();
    for rungs in [false, true] {
        let s = settings(rungs);
        let e = earth_with(&s);
        for name in ["1950", "2000"] {
            let cap = principles::step(name);
            let before = Before::at_step(&e.m, &e.pr, &cap);
            let carry = Carry::default();
            let year: i32 = name.parse().unwrap();
            let cx = EraCtx { year, at_step: true, cap: &cap, d: &e.d, pr: &e.pr, s: &e.pr.settings.era, before: &before, carry: &carry };
            let offers = labour::offers(&cx, &e.m);
            for (i, o) in offers.iter().enumerate() {
                let m = &table[i];
                let pit = PIT.contains(&m.use_.as_str());
                if !rungs && pit {
                    assert!(o.is_none(), "{name}: {} offered with rungs off", m.key);
                }
                let Some(o) = o else { continue };
                let us = &rule.uses[o.use_];
                let want = if rungs { ladder_quality(&us.rungs, year) } else { tasks_rule::quality(us.pace.unwrap(), us.cap.unwrap(), (year - m.found).max(0) as f64) };
                assert_eq!(o.quality.to_bits(), want.to_bits(), "{name}: {} (rungs {rungs})", m.key);
            }
            if rungs && name == "2000" {
                for key in PIT {
                    let i = table.iter().position(|m| m.key == key).unwrap();
                    assert!(offers[i].is_some(), "{key} is not offered in 2000 with rungs on");
                }
            }
        }
    }
}

/// On, no use's quality ever falls with the year, and every use reaches its ladder's last ceiling by 2050.
#[test]
fn on_no_use_s_quality_falls_with_the_year() {
    let rule = tasks_rule::rule();
    for (u, us) in rule.uses.iter().enumerate() {
        assert!(!us.rungs.is_empty(), "{} has no ladder", us.name);
        let mut last = 0.0;
        for y in 1700..=2060 {
            let q = labour::quality(&rule, u, 1700, y, true);
            assert!(q >= last && q >= 1.0, "{} falls in {y}: {q} after {last}", us.name);
            last = q;
        }
        assert_eq!(last, us.rungs.last().unwrap().ceiling, "{}", us.name);
    }
}

/// With tasks and rungs on, the year's menu at the 1950 and 2000 steps keeps its atoms to 1e-9 mol and its
/// books to 1e-9.
#[test]
fn with_rungs_on_a_step_keeps_its_atoms_and_its_books() {
    let s = settings(true);
    let e = earth_with(&s);
    let n_el = e.d.el.n();
    for name in ["1950", "2000"] {
        let cap = era::step_capability(principles::step(name), &s.era);
        let at = era::step_prices(&e.m, &e.d, &e.pr, &cap);
        let ym = &*at.menu;
        assert_eq!(ym.rows.len(), e.m.rows.len(), "{name}: the year's menu added rows");
        let mut worst = (0.0f64, String::new());
        for r in &ym.rows {
            let x = ym.imbalance(r, n_el).iter().fold(0.0f64, |a, b| a.max(b.abs()));
            if x > worst.0 {
                worst = (x, r.name.clone());
            }
        }
        assert!(worst.0 <= 1e-9, "{name}: row '{}' is out by {:e} mol", worst.1, worst.0);
        let allowed = ym.allowed(&cap);
        let rents = principles::rents(ym, &e.pr.settings);
        let (under, gap) = history::books_recursion(ym, &allowed, &at.p, &rents);
        assert!(under < 1e-9 && gap < 1e-9, "{name}: books {under:e} {gap:e}");
        assert!(at.p.p.iter().all(|x| !x.is_nan()), "{name}: a NaN price");
    }
}

#[test]
fn with_rungs_on_a_step_s_prices_are_bit_identical_at_any_thread_count() {
    let run = |threads: usize| {
        let pool = rayon::ThreadPoolBuilder::new().num_threads(threads).build().unwrap();
        pool.install(|| {
            let s = settings(true);
            let e = earth_with(&s);
            let cap = era::step_capability(principles::step("2000"), &s.era);
            let at = era::step_prices(&e.m, &e.d, &e.pr, &cap);
            let mut f: Vec<u64> = at.p.p.iter().map(|x| x.to_bits()).collect();
            for r in &at.menu.rows {
                f.push(r.labour.to_bits());
                f.push(r.plant.to_bits());
            }
            f.push(at.rounds as u64);
            f
        })
    };
    let a = run(1);
    assert!(a == run(4), "the 2000 step's prices with rungs on differ at four threads");
}
