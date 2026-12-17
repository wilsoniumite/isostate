//! Measure monthly sales per resident for a compiled Matter world before its warm-up.
//!
//! cargo run --profile work -p isostate-core --example opening_sales -- \
//!     --world DIR --out opening.toml --csv observations.csv
//!
//! Run from the repository root. Read just the three sibling TOML inputs from --world.
//! Never load the world's old opening stocks or a game in progress. One observation
//! is one gate area on one start. The csv includes supply checks for the replay.
//! Run with cargo test -p isostate-core --example opening_sales for the probe's tests.
//! Append --warmup FILE.csv to play the pooled estimate through the warm-up.
//! This diagnostic never supplies a number to the measurement.

// Use the compiler's exact definition of a matching world without building
// the whole compiler into the game or its diagnostics.
#[path = "../../isostate-matter/src/compile/fingerprint.rs"]
mod fingerprint;
#[path = "opening_sales/warmup.rs"]
mod warmup;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;
use std::path::Path;
use isostate_core::{Content, Params, State, ages, content, default_content, default_params, econ, globeland, init_state, island, landfall, mat::Mat, tasks, tree};

struct World {
    overlay: String,
    tasks: String,
    params: String,
}

impl World {
    fn read(path: &Path) -> Result<Self, String> {
        let read = |key| {
            let file = path.join(key);
            std::fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))
        };
        Ok(Self { overlay: read("content.toml")?, tasks: read("tasks.toml")?, params: read("params.toml")? })
    }

    fn fingerprint(&self) -> Result<String, String> {
        fingerprint::fingerprint(content::DEFAULT_CONTENT_TOML, tasks::TASKS_TOML, &self.overlay, &self.tasks, &self.params)
    }

    fn prepare(&self, start: &str, stocks: &BTreeMap<String, f64>) -> Result<(Params, Content), String> {
        // Use the sweep's order. Ignore paths printed for the installed world, since
        // this may be a provisional compile in a different directory.
        let mut rules = default_params();
        landfall::set_start(&mut rules, start)?;
        let mut p = rules.with_toml_overrides(&self.params)?;
        if p.start.landfall != rules.start.landfall || !p.land.enabled || !p.land.globe.enabled
            || !p.tree.file.is_empty() || p.tree.world.is_empty() || p.tasks.file.is_empty()
        {
            return Err("expected Matter parameters for the gate with tree.world and tasks.file".into());
        }
        p.n_families = 6;
        p.tree.world.clear();
        p.tasks.file.clear();
        p.check()?;

        // A missing stock0 would inherit the game's. Explicitly override every one
        // inside this provisional overlay, regardless of what either file says.
        let mut overlay: toml::Table = toml::from_str(&self.overlay).map_err(|e| format!("world content: {e}"))?;
        let goods = overlay.get_mut("meta").and_then(|v| v.get_mut("goods")).and_then(|v| v.as_array_mut())
            .ok_or("world content: missing meta.goods")?;
        let mut names = BTreeSet::new();
        for g in goods {
            let item = g.as_table_mut().ok_or("expected a good in meta.goods")?;
            let name = item.get("name").and_then(|v| v.as_str()).ok_or("expected a name in meta.goods")?;
            if !names.insert(name.to_owned()) {
                return Err(format!("world repeats the good {name}"));
            }
            let stock = if stocks.is_empty() { 0.0 } else { *stocks.get(name).ok_or_else(|| format!("no trial stock for {name}"))? };
            item.insert("stock0".into(), toml::Value::Float(stock));
        }
        let text = toml::to_string(&overlay).map_err(|e| e.to_string())?;
        let mut c = tree::lay_all(&default_content(), content::DEFAULT_CONTENT_TOML, p.tree.stage,
            (ages::played(&p), p.tree.causes, p.tasks.rungs), &p.tree.leave_out, Some(&text))?;
        c.tasks = tasks::table_from(&c, &self.tasks)?;
        let c = tree::files(&p, c)?;
        if names.len() != c.G || c.good_name.iter().enumerate().any(|(g, name)| {
            !names.contains(name) || c.stock0[g] != Some(stocks.get(name).copied().unwrap_or(0.0))
        }) {
            return Err("the world must lay one opening card for every good".into());
        }
        Ok((p, c))
    }
}

fn gate_area(p: &Params, seed: u64, words: &str) -> Result<Params, String> {
    let mut area = p.clone();
    area.seed = seed;
    if !words.is_empty() {
        island::Island::parse(words)?.set(&mut area)?;
    }
    area.check()?;
    Ok(area)
}

fn available(c: &Content, g: usize) -> bool {
    // At opening there is no stock of a future good, even if the price
    // elicits an order. This excludes town gas as well as goods that open dear.
    c.good_begun(g, c.start_year, &[]) && ((0..c.NS).any(|s| c.sector_makes(s, g))
        || (0..c.M).any(|m| c.tech_known[m] && c.method_makes(m, g)))
}

#[derive(Default)]
struct Observation {
    pilot: f64,
    asked: f64,
    sold: f64,
    retries: usize,
    restocks: usize,
}

// A change in the initial outflow can put a mine to work on landfall and
// create another order. Allow four more trials, then refuse a censored quote.
const MAX_RETRIES: usize = 4;

fn reserve(st: &mut State, c: &Content, months: &[f64], asked: &Mat, pass: usize, restocks: &mut [usize]) -> Result<bool, String> {
    let mut changed = false;
    for (g, &target) in months.iter().enumerate() {
        if target == 0.0 || !available(c, g) {
            continue;
        }
        for t in 0..st.T_max {
            let order = asked[(t, g)];
            if !order.is_finite() || order < 0.0 {
                return Err(format!("{} in town {t}: invalid order", c.good_name[g]));
            }
            if pass > 0 {
                // econ::month_ledger fills orders <= 1e-12 in full.
                if order <= st.inv[(t, g)].max(1e-12) {
                    continue;
                }
                if pass > MAX_RETRIES {
                    return Err(format!("{} in town {t}: {order} ordered against {} after {MAX_RETRIES} retries", c.good_name[g], st.inv[(t, g)]));
                }
                restocks[g] += 1;
            }
            let flow = order.max(st.outflow[(t, g)]);
            st.outflow[(t, g)] = flow;
            st.inv[(t, g)] = target * flow;
            changed = true;
        }
    }
    Ok(changed)
}

fn observe(p: &Params, c: &Content, months: &[f64]) -> Result<Vec<Observation>, String> {
    let (mut opening, _) = init_state(p, c);
    let residents = opening.pop.iter().sum::<f64>();
    if !residents.is_finite() || residents <= 0.0 {
        return Err("no opening population".into());
    }
    // With empty shelves, sales would be censored at zero. Read *orders* before
    // rationing in a disposable month and rewind to exactly the same prices,
    // incomes, land and works. Equip each market for those orders before measuring
    // sales. No carry-over of wages, prices or output from the first pass.
    let pilot = econ::month_ledger(&mut opening.clone(), c, p).asked;
    let mut restocks = vec![0; c.G];
    reserve(&mut opening, c, months, &pilot, 0, &mut restocks)?;
    // All towns open at the same prices. There is no profitable shipment.
    // The ledger records sales net of what a works short of another input declined.
    let mut retries = 0;
    let replay = loop {
        let ledger = econ::month_ledger(&mut opening.clone(), c, p);
        if !reserve(&mut opening, c, months, &ledger.asked, retries + 1, &mut restocks)? {
            break ledger;
        }
        retries += 1;
    };
    let mut result = Vec::new();
    for (g, &target) in months.iter().enumerate() {
        let mut obs = Observation { retries, restocks: restocks[g], ..Observation::default() };
        for t in 0..opening.T_max {
            let (order, ask, sold) = (pilot[(t, g)], replay.asked[(t, g)], replay.sold[(t, g)]);
            if [order, ask, sold].iter().any(|v| !v.is_finite() || *v < 0.0) {
                return Err(format!("{} in town {t}: invalid order or sale", c.good_name[g]));
            }
            obs.pilot += order;
            obs.asked += ask;
            obs.sold += sold;
        }
        obs.pilot /= residents;
        obs.asked /= residents;
        // The core fills a request <= 1e-12 even on an empty shelf. Do not
        // turn that numerical tolerance into opening stock of a future good.
        obs.sold = if target > 0.0 && available(c, g) { obs.sold / residents } else { 0.0 };
        result.push(obs);
    }
    Ok(result)
}

fn measure(world: &World) -> Result<(String, String), String> {
    let mut toml = format!("# Opening sales per resident for one month. Eight gate areas on each start, six families.\n\
        # Equal weight per area and start. Each good's comment gives the two means and the range.\n\
        fingerprint = {:?}\n", world.fingerprint()?);
    let mut csv = String::from("start,seed,good,available,target_months,pilot_orders_per_head,replay_orders_per_head,sales_per_head,area_retries,good_restocks\n");
    let mut goods = Vec::new();
    let mut months = Vec::new();
    let mut samples = Vec::new();
    for start in landfall::STARTS {
        let (p, c) = world.prepare(start, &BTreeMap::new())?;
        let targets: Vec<_> = (0..c.G).map(|g| tree::stock_target(&c, &p, g, 1.0).unwrap_or(0.0)).collect();
        if targets.iter().any(|m| !m.is_finite() || *m < 0.0) {
            return Err("invalid stock target".into());
        }
        if goods.is_empty() {
            goods = c.good_name.clone();
            months = targets;
        } else if goods != c.good_name || months != targets {
            return Err("one opening table needs the same goods and targets for both starts".into());
        }
        for (seed, words, _) in globeland::GATE_AREAS {
            let area = gate_area(&p, seed, words)?;
            let observed = observe(&area, &c, &months).map_err(|e| format!("{start}, area {seed}: {e}"))?;
            for (g, o) in observed.iter().enumerate() {
                let name = &goods[g];
                writeln!(csv, "{start},{seed},{name},{},{},{},{},{},{},{}", available(&c, g), months[g], o.pilot, o.asked, o.sold, o.retries, o.restocks).unwrap();
                if o.restocks > 0 {
                    eprintln!("{start}, area {seed}: {name} restocked {} times over {} retries", o.restocks, o.retries);
                }
            }
            samples.push(observed);
        }
    }

    // One static overlay serves both starts. Average per-head quantities before
    // pooling, so a settled island of 135,000 does not outweigh a colony of 5,000.
    let n = globeland::GATE_AREAS.len();
    for (g, good) in goods.iter().enumerate() {
        let sales: Vec<_> = samples.iter().map(|row| row[g].sold).collect();
        let settled = sales[..n].iter().sum::<f64>() / n as f64;
        let landfall = sales[n..].iter().sum::<f64>() / n as f64;
        let rate = (settled + landfall) / 2.0;
        let low = sales.iter().copied().fold(f64::INFINITY, f64::min);
        let high = sales.iter().copied().fold(0.0, f64::max);
        writeln!(toml, "\n# Settled {settled:.6e}, landfall {landfall:.6e}, range {low:.6e} to {high:.6e}").unwrap();
        writeln!(toml, "[[sale]]\ngood = {good:?}\nper_head = {rate:.12e}\ntarget_months = {:?}", months[g]).unwrap();
    }
    Ok((toml, csv))
}

fn main() -> Result<(), String> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if !matches!(args.len(), 6 | 8) || args[0] != "--world" || args[2] != "--out" || args[4] != "--csv" || args[3] == args[5]
        || (args.len() == 8 && (args[6] != "--warmup" || args[7] == args[3] || args[7] == args[5])) {
        return Err("usage: opening_sales --world DIR --out FILE.toml --csv FILE.csv [--warmup FILE.csv]".into());
    }
    let world = World::read(Path::new(&args[1]))?;
    let (text, csv) = measure(&world)?;
    std::fs::write(&args[5], csv).map_err(|e| format!("observations: {e}"))?;
    std::fs::write(&args[3], &text).map_err(|e| format!("sales: {e}"))?;
    if args.len() == 8 {
        let result = warmup::run(&world, &text)?;
        std::fs::write(&args[7], result).map_err(|e| format!("warm-up: {e}"))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The game's own Matter content (data/matter) as a world folder would give it.
    fn example() -> World {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/matter");
        let read = |key| std::fs::read_to_string(dir.join(key)).unwrap();
        let params = "F_max = 500000\n[tree]\nworld = \"data/matter/content.toml\"\n[tasks]\nfile = \"data/matter/tasks.toml\"\n";
        World { overlay: read("content.toml"), tasks: read("tasks.toml"), params: params.into() }
    }

    #[test]
    fn check_the_cards_but_ignore_formatting_paths_and_the_stock_being_measured() {
        let content = "[meta]\ngoods = [{name='wool',price=1.5}]";
        let changed = "[meta]\ngoods=[{price=1.5, stock0=0.08, name='wool'}] # trial";
        let params = "forest_capacity=230.0\ntree.world='a'\ntasks.file='b'";
        let hash = |base: &str, overlay: &str, tasks: &str, p: &str| fingerprint::fingerprint(base, "", overlay, tasks, p).unwrap();
        let original = hash(content, content, "", params);
        assert_eq!(original, hash(changed, changed, "", "forest_capacity=230.0\ntree.world='c'\ntasks.file='d'"));
        let repriced = content.replace("1.5", "1.6");
        assert_ne!(original, hash(content, &repriced, "", params));
        assert_ne!(original, hash(&repriced, content, "", params));
        assert_ne!(original, hash(content, content, "", &params.replace("230", "220")));
        assert_ne!(original, hash(content, content, "stage=1", params));
    }

    #[test]
    fn the_probe_has_every_good_but_no_inherited_shelves() {
        let mut world = example();
        let empty = BTreeMap::new();
        for start in landfall::STARTS {
            let (p, c) = world.prepare(start, &empty).unwrap();
            assert_eq!(p.start.landfall, start == "landfall");
            assert!(c.stock0.iter().all(|v| *v == Some(0.0)));
            assert!(available(&c, c.gi("lumber")));
            assert!(!available(&c, c.gi("gas")));
            assert_eq!(tree::stock_target(&c, &p, c.gi("electricity"), 1.0), None);
        }
        let mut t = toml::from_str::<toml::Table>(&world.overlay).unwrap();
        let goods = t["meta"]["goods"].as_array_mut().unwrap();
        goods.push(goods[0].clone());
        world.overlay = toml::to_string(&t).unwrap();
        assert!(world.prepare("settled", &empty).err().unwrap().contains("repeats"));
    }

    #[test]
    fn a_new_order_for_rails_rewinds_only_the_short_market() {
        let (p, c) = example().prepare("landfall", &BTreeMap::new()).unwrap();
        let months: Vec<_> = (0..c.G).map(|g| tree::stock_target(&c, &p, g, 1.0).unwrap_or(0.0)).collect();
        let rails = c.gi("rails");
        let gas = c.gi("gas");
        let mut st = State { T_max: 2, inv: Mat::zeros(2, c.G), outflow: Mat::zeros(2, c.G), ..State::default() };
        let mut restocks = vec![0; c.G];
        let mut orders = Mat::zeros(2, c.G);
        orders[(1, rails)] = 10.0;
        reserve(&mut st, &c, &months, &orders, 0, &mut restocks).unwrap();
        // The extra rail order on the established-works prices, area 11, landfall.
        let extra = 2.144429938549626e-6 * 5000.0;
        orders[(0, rails)] = extra;
        orders[(1, rails)] = 11.0;
        orders[(0, gas)] = 100.0;
        assert!(reserve(&mut st, &c, &months, &orders, 1, &mut restocks).unwrap());
        assert_eq!(st.outflow[(0, rails)], extra);
        assert_eq!(st.inv[(0, rails)], 2.0 * extra);
        assert_eq!(st.inv[(1, rails)], 20.0);
        assert_eq!(st.inv[(0, gas)], 0.0);
        assert_eq!(restocks.iter().sum::<usize>(), 1);
        assert!(!reserve(&mut st, &c, &months, &orders, 2, &mut restocks).unwrap());
        orders[(0, rails)] = 3.0 * extra;
        let err = reserve(&mut st, &c, &months, &orders, MAX_RETRIES + 1, &mut restocks).unwrap_err();
        assert!(err.contains("rails in town 0"));
    }

    /// Two full passes on the gate, so run explicitly using an existing planet cache.
    #[test]
    #[ignore = "uses the eight gate planets, twice on each start"]
    fn same_bytes_after_replacing_every_stock() {
        let mut world = example();
        let a = measure(&world).unwrap();
        let mut t = toml::from_str::<toml::Table>(&world.overlay).unwrap();
        for g in t["meta"]["goods"].as_array_mut().unwrap() {
            g.as_table_mut().unwrap().insert("stock0".into(), toml::Value::Float(1e6));
        }
        world.overlay = toml::to_string(&t).unwrap();
        assert_eq!(a, measure(&world).unwrap());
    }
}
