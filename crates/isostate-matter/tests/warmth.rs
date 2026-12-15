//! Warmth (docs/designs/matter-warmth.md), asleep behind `p.era.warmth`. Off is main: nothing of warmth.rs is written,
//! the menu's counts are main's, and the old warmth rows, "cut wood" and the cooking row keep main's inputs and hours
//! (pinned from main's build). On, with warmth alone and with warmth and the route's other switches (the seven and farms): the new rows keep
//! their atoms, the books balance at a step, the prices are the same to the bit on one thread and on four, and every
//! hearth row is named by warmth.rs's list. And every number of data/warmth.toml has its source, or an estimate's reason
//! and range; every hearth's year is its key's. Each test plays with the switches named in it and every other off.

use isostate_matter::capability::KEYS;
use isostate_matter::lp::Status;
use isostate_matter::principles::{self, Settings};
use isostate_matter::{history, inventions, solve, warmth, Data, Menu};

const OTHERS: [&str; 7] = ["tasks", "plant", "carting", "back", "reach", "drilling", "farms"];

fn settings(switches: &[&str]) -> Settings {
    let mut s = Settings::default();
    for k in switches {
        s.set(&format!("era.{k}"), 1.0).unwrap();
    }
    s
}

/// A checksum of the rows of a class (or a named row): their count, inputs, outputs and hours.
fn sum_of(m: &Menu, pick: impl Fn(&isostate_matter::menu::Row) -> bool) -> (usize, f64, f64) {
    let rows: Vec<_> = m.rows.iter().filter(|r| pick(r)).collect();
    let q: f64 = rows.iter().map(|r| r.ins.iter().map(|i| i.1 * (1.0 + i.0 as f64 * 1e-6)).sum::<f64>() + r.sites.iter().map(|s| s.1).sum::<f64>()).sum();
    let h: f64 = rows.iter().map(|r| r.labour + r.plant).sum();
    (rows.len(), q, h)
}

#[test]
fn off_is_main() {
    let d = Data::earth();
    let (m, _, _) = inventions::build(&d, &Settings::default());
    for k in ["prod:warmth:room", "prod:warmth:pot"] {
        assert!(m.good(k).is_none(), "{k} is written with the switch off");
    }
    assert!(!m.rows.iter().any(|r| r.class == "hearth"), "a hearth row with the switch off");
    // main's menu on Earth: the menu without warmth (see the pins below)
    assert_eq!((m.goods.len(), m.rows.len()), (MAIN_GOODS, MAIN_ROWS), "the menu's counts");
    let close = |a: f64, b: f64| (a - b).abs() <= 1e-9 * a.abs().max(b.abs()).max(1.0);
    let (n, q, h) = sum_of(&m, |r| r.class == "warmth");
    assert!(n == MAIN_WARMTH.0 && close(q, MAIN_WARMTH.1) && close(h, MAIN_WARMTH.2), "warmth rows: {n} {q:.12e} {h:.12e}");
    let (n, q, h) = sum_of(&m, |r| r.class == "forest" && r.name == "cut wood");
    assert!(n == 1 && close(q, MAIN_CUT.0) && close(h, MAIN_CUT.1), "cut wood: {q:.12e} {h:.12e}");
    let (n, q, h) = sum_of(&m, |r| r.class == "food");
    assert!(n == MAIN_FOOD.0 && close(q, MAIN_FOOD.1) && close(h, MAIN_FOOD.2), "food rows: {n} {q:.12e} {h:.12e}");
}

// pinned from main's build at bf57736c, by the same sums on main's own source (`off_is_main` prints what it finds);
// pinned again at the batch that landed warmth with matter's deposits, from night/g-matter-deposits-b's own build at
// 9c0fbee9 (the tree without warmth): its coals, iron ores and 1993 types add 16 goods and 6 rows, and the sums move
// only because they weight each input by its good's index, which the added goods shift; then from main at e007a20f
// (the pit's machines, 2 goods and 2 rows more) with the deposits merged and warmth left out: the sums held
const MAIN_GOODS: usize = 2616;
const MAIN_ROWS: usize = 22468;
const MAIN_WARMTH: (usize, f64, f64) = (42, 19538.974568460926, 10.5);
const MAIN_CUT: (f64, f64) = (0.0002, 0.009);
const MAIN_FOOD: (usize, f64, f64) = (7, 7.590511073223528, 0.09525882352941177);

fn on(switches: &[&str]) {
    let mut sw = vec!["warmth"];
    sw.extend_from_slice(switches);
    let s = settings(&sw);
    let d = Data::earth();
    let (m, _, top) = inventions::build(&d, &s);
    let at = format!("{sw:?} on");
    let room = m.good("prod:warmth:room").unwrap_or_else(|| panic!("{at}: no room heat"));
    let h200 = m.good("heat:200").unwrap();
    // every hearth row is named by warmth.rs's list; every warmth row takes the room's heat, none heat at 200 C
    let mut hearths = 0;
    for r in &m.rows {
        if r.class == "hearth" {
            hearths += 1;
            assert!(warmth::source(&r.name).is_some(), "{at}: hearth row '{}' is on no list", r.name);
            assert!(history::burner(&m, m.rows.iter().position(|x| std::ptr::eq(x, r)).unwrap(), "").is_some() || warmth::source(&r.name) == Some("electricity"),
                "{at}: '{}' is not counted as burnt", r.name);
            let x = m.imbalance(r, d.el.n()).iter().fold(0.0f64, |a, b| a.max(b.abs()));
            assert!(x <= 1e-9, "{at}: '{}' loses or makes {x:e} mol of some element", r.name);
        }
        if r.class == "warmth" {
            assert!(r.in_of(h200) == 0.0 && r.in_of(room) > 0.0, "{at}: warmth row '{}'", r.name);
        }
    }
    assert!(hearths >= 20, "{at}: {hearths} hearth rows");
    // atoms on every row not of nature
    for r in &m.rows {
        if m.from_nature(r) {
            continue;
        }
        let x = m.imbalance(r, d.el.n()).iter().fold(0.0f64, |a, b| a.max(b.abs()));
        assert!(x <= 1e-9, "{at}: '{}' loses or makes {x:e} mol", r.name);
    }
    // warmth has a price at every step, and the books balance at 1800's know-how with a square metre kept warm wanted
    for y in [1750, 1800, 1850, 1900, 1950, 2000] {
        let p = principles::prices(&m, &s, &history::capability(y, &top));
        let g = m.good("prod:warmth").unwrap();
        assert!(p.p[g].is_finite() && p.p[g] > 0.0, "{at}: warmth has no price in {y}");
    }
    let allowed = m.allowed(&history::capability(1800, &top));
    let mut demand = vec![0.0; m.goods.len()];
    demand[m.good("prod:warmth").unwrap()] = 1.0;
    let (sol, rows) = solve::activity(&m, &allowed, &demand, true);
    assert_eq!(sol.status, Status::Optimal, "{at}");
    let (pmax, active) = solve::books(&m, &allowed, &sol.prices, &sol.rents, &sol.x, &rows);
    assert!(pmax < 1e-9 && active < 1e-9, "{at}: books {pmax:e} {active:e}");
    // the same to the bit on one thread and on four
    let run = |threads: usize| {
        rayon::ThreadPoolBuilder::new().num_threads(threads).build().unwrap().install(|| {
            let (m, _, top) = inventions::build(&d, &s);
            let p = principles::prices(&m, &s, &history::capability(1850, &top));
            p.p.iter().map(|x| x.to_bits()).collect::<Vec<u64>>()
        })
    };
    assert_eq!(run(1), run(4), "{at}: not bit-identical");
}

#[test]
fn warmth_alone() {
    on(&[]);
}

#[test]
fn warmth_and_the_others() {
    on(&OTHERS);
}

/// Every number in data/warmth.toml has its source (a [[source]] of the file) and the place read, or is estimated with
/// its reason; every range holds its run value; every hearth's year is its key's in capability::KEYS.
#[test]
fn the_data_is_sourced_and_the_keys_agree() {
    let t = warmth::table();
    let ids: Vec<&str> = t.source.iter().map(|s| s.id.as_str()).collect();
    for n in t.n.iter().chain(&t.central) {
        let what = format!("{} {}", n.key, n.year);
        if n.estimated() {
            assert!(n.why.as_deref().is_some_and(|w| !w.is_empty()), "{what}: an estimate with no reason");
            assert!(n.least.is_some(), "{what}: an estimate with no end that burns least");
        } else {
            assert!(n.source.as_deref().is_some_and(|s| ids.contains(&s)) && n.at.is_some(), "{what}: neither read nor estimated");
        }
        assert!(n.low <= n.run && n.run <= n.high, "{what}: the run value outside its range");
    }
    for h in &t.hearth {
        assert!(h.why.is_some() && h.status.as_deref() == Some("estimated"), "{}: its material is not marked", h.name);
        assert!(h.kg[0] <= h.kg[2] && h.kg[2] <= h.kg[1] && h.life[0] <= h.life[2] && h.life[2] <= h.life[1], "{}: a range", h.name);
        if h.key.is_empty() {
            continue;
        }
        assert!(h.source.as_deref().is_some_and(|s| ids.contains(&s)) && h.at.is_some(), "{}: its year has no source", h.name);
        let k = KEYS.iter().find(|k| k.0 == h.key).unwrap_or_else(|| panic!("no key {}", h.key));
        assert_eq!(k.2, h.year, "{}", h.key);
    }
    for w in &t.winter {
        assert!(ids.contains(&w.source.as_str()), "winter {}", w.year);
    }
    // no number is read from a ruler's own source (any source data/rulers.toml names)
    for s in &isostate_matter::rulers::table().source {
        assert!(!ids.contains(&s.id.as_str()), "data/warmth.toml cites {}, a ruler's source", s.id);
    }
}
