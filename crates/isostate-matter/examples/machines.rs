//! The machines that take tasks, and machinery as a template (docs/designs/matter-machines.md).
//!
//! cargo run --profile work -p isostate-matter --example machines -- [--dump] [--out DIR]
//!
//! Without --dump it prints, on Earth's menu (the generic endowment), with that year's prices from the history
//! run (history::run, each decade's rents settled; a year found between decades solved on its own):
//!   - each machine's monthly cost in hours, (r + 1/life)/12 x plant + run + minders x 208, at its year found,
//!     1950 and 2000, at r = 0.06 and 0.12: the plant its product's price, the run its energy goods at that
//!     year's prices, 208 hours a month;
//!   - beside it, the cost as a share of a worker-month, for one machine and for one unit of the copied rule
//!     (a machine is hands x lo units, lo the class's lower knot), and the game's own sizing of the use, read
//!     from the root's data/tasks.toml at run time: its plant, run, minders and life, and the share of a
//!     month's wage its comment states, with the line it comes from;
//!   - each machinery kind's price a kilogram at the six steps, beside core_bridge's stand-in (cast iron
//!     shaped before 1850, steel of 0.25 per cent carbon after, at the metal's build hours);
//!   - the share of each machine's price that rests on estimates;
//!   - and draws each machine's monthly cost against the year (two pictures at each rate) into --out.
//!
//! --dump prints every good's price by key on Earth's menu, as `f64::to_bits`, at the six steps
//! (principles::steps), one line a good and step, sorted: two dumps compared line by line show
//! whether any price moved by so much as a bit.

use std::path::PathBuf;

use isostate_matter::history;
use isostate_matter::machines::{self, TaskMachine, MACHINERY_KINDS};
use isostate_matter::menu::Menu;
use isostate_matter::principles::{self, Principles, Settings};
use isostate_matter::worlds;

/// matter's month (haul.rs's HOURS_A_MONTH)
const HOURS: f64 = isostate_matter::haul::HOURS_A_MONTH;
/// the rates: the core's rail hurdle, and its hurdle
const RATES: [f64; 2] = [0.06, 0.12];

fn earth() -> worlds::Setup {
    worlds::setup(&worlds::load(&worlds::dir().join("others").join("earth.toml")), None)
}

fn dump() {
    let e = earth();
    let s = Settings::default();
    let mut keys: Vec<(&String, &usize)> = e.m.index.iter().collect();
    keys.sort();
    for cap in principles::steps() {
        let p = principles::prices(&e.m, &s, &cap);
        for &(k, &g) in &keys {
            println!("{}\t{}\t{:016x}", cap.name, k, p.p[g].to_bits());
        }
    }
}

/// The class's lower knot of the copied rule: what a hand is worth, in units, at the class's easiest task.
fn lo(class: &str) -> f64 {
    match class {
        "haul" => 0.3,
        "tend" | "clerk" => 1.0,
        "judge" => 10.0,
        _ => f64::NAN,
    }
}

/// A machine's monthly cost in hours at prices `p`: (plant, run, minders, total) at rate r.
fn monthly(m: &Menu, mc: &TaskMachine, p: &[f64], r: f64) -> (f64, f64, f64, f64) {
    let price = |k: &str| m.good(k).map(|g| p[g]).unwrap_or(f64::INFINITY);
    let plant = if mc.rented { 0.0 } else { (r + 1.0 / mc.life) / 12.0 * price(&mc.product()) };
    let run: f64 = 0.0 + mc.run.iter().map(|(k, q)| q * price(k)).sum::<f64>();
    let mind = mc.minders * HOURS;
    (plant, run, mind, plant + run + mind)
}

/// The game's sizing of a use from the root's data/tasks.toml: (plant, run, minders, life, the share of a month's
/// wage a unit costs when found as its comment states it, and the comment's line with its number).
struct Core {
    plant: String,
    run: String,
    minders: f64,
    life: f64,
    share: Option<f64>,
    line: String,
}

fn core_uses() -> Vec<(String, Core)> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/tasks.toml");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let v: toml::Value = toml::from_str(&text).expect("tasks.toml");
    let lines: Vec<&str> = text.lines().collect();
    // the comment block just above each [[use]], in the file's order
    let mut blocks: Vec<Vec<(usize, &str)>> = Vec::new();
    for (i, l) in lines.iter().enumerate() {
        if l.trim() == "[[use]]" {
            let mut j = i;
            let mut b = Vec::new();
            while j > 0 && lines[j - 1].starts_with('#') {
                j -= 1;
                b.push((j + 1, lines[j]));
            }
            b.reverse();
            blocks.push(b);
        }
    }
    let table = |t: &toml::Value| -> String {
        t.as_table().map(|t| t.iter().map(|(k, v)| format!("{k} {}", v.as_float().or(v.as_integer().map(|i| i as f64)).unwrap_or(f64::NAN))).collect::<Vec<_>>().join(", "))
            .unwrap_or_default()
    };
    let uses = v["use"].as_array().expect("[[use]]");
    uses.iter().zip(blocks).map(|(u, b)| {
        let num = |k: &str| u.get(k).and_then(|x| x.as_float().or(x.as_integer().map(|i| i as f64))).unwrap_or(f64::NAN);
        let mut share = None;
        let mut line = "none stated".to_string();
        for (n, l) in &b {
            if let Some(i) = l.find("unit costs ") {
                let rest = &l[i + 11..];
                let w: String = rest.chars().take_while(|c| c.is_ascii_digit() || *c == '.').collect();
                share = w.parse::<f64>().ok().or(if rest.starts_with("a quarter") { Some(0.25) } else { None });
                line = format!(":{n} \"{}\"", l.trim_start_matches('#').trim());
                break;
            }
        }
        (u["name"].as_str().unwrap().to_string(), Core { plant: table(&u["plant"]), run: table(&u["run"]), minders: num("minders"), life: num("life"), share, line })
    }).collect()
}

/// The share of a machine's price, at prices `p`, that rests on estimates: its stand-in parts, its erecting hours,
/// and, where the source does not give the whole machine's mass, all of its materials and machinery too. Also the
/// parts' share alone.
fn estimated(pr: &Principles, m: &Menu, parts: &[machines::Part], mc: &TaskMachine, p: &[f64]) -> (f64, f64) {
    let total = m.good(&mc.product()).map(|g| p[g]).unwrap_or(f64::NAN);
    let cost = |bill: &[(String, f64)]| -> f64 {
        let Some((ins, h)) = machines::bill_goods(pr, m, parts, bill) else { return f64::NAN };
        ins.iter().map(|(g, q)| q * p[*g]).sum::<f64>() + h.0 + h.1
    };
    let part_cost: f64 = mc.bill.iter().filter(|(k, _)| k.starts_with("part:")).map(|e| cost(std::slice::from_ref(e))).sum();
    let erect = 1.5 * mc.erect_h;
    let est = if mc.mass_sourced || mc.rented { part_cost + erect } else { total };
    (est / total, part_cost / total)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--dump") {
        dump();
        return;
    }
    let get = |k: &str| args.iter().position(|a| a == k).and_then(|i| args.get(i + 1)).cloned();
    let out = PathBuf::from(get("--out").unwrap_or_else(|| std::env::temp_dir().join("matter-machines").to_string_lossy().into_owned()));
    std::fs::create_dir_all(&out).ok();
    let e = earth();
    let s = Settings::default();
    let f = machines::machines_file();
    let table = f.machine.clone();
    let years = history::decades();
    let t0 = std::time::Instant::now();
    // that year's prices: the history run's, decade by decade, rents settled by tatonnement
    let run = history::run(&e.m, &e.top, &history::Opts::default());
    let prices: Vec<Vec<f64>> = run.iter().map(|v| v.p.p.clone()).collect();
    println!("Earth's menu, the generic endowment: {} goods, {} rows; the history run's prices, {} decades in {:.1} s",
        e.m.goods.len(), e.m.rows.len(), years.len(), t0.elapsed().as_secs_f64());
    // a year found that is not a decade is solved on its own, from the decade before's rents
    let at = |y: i32| -> Vec<f64> {
        if let Some(i) = years.iter().position(|&x| x == y) {
            return prices[i].clone();
        }
        let i = years.iter().rposition(|&x| x < y).unwrap_or(0);
        let o = history::Opts { start_rent: Some(run[i].rent.clone()), ..history::Opts::default() };
        history::solve_year(&e.m, &e.top, y, &o).p.p
    };
    // energy a MJ, hours, beside the recursion's at zero rents (principles::prices)
    println!("\n## Energy a MJ, hours: the history run's prices (rents settled) and the recursion at the settings' rents\n");
    println!("| year | electricity | work:steam | work:ic | work | electricity, zero rents |");
    println!("|---|---|---|---|---|---|");
    for (i, &y) in years.iter().enumerate().filter(|&(_, &y)| y % 50 == 0) {
        let pz = principles::prices(&e.m, &s, &history::capability(y, &e.top)).p;
        let g = |k: &str| e.m.good(k).unwrap();
        println!("| {y} | {:.3e} | {:.3e} | {:.3e} | {:.3e} | {:.3e} |", prices[i][g("electricity")], prices[i][g("prod:work:steam")], prices[i][g("prod:work:ic")],
            prices[i][g("work")], pz[g("electricity")]);
    }
    let core = core_uses();
    let found: Vec<Vec<f64>> = table.iter().map(|mc| at(mc.found)).collect();

    // ---- each machine's monthly cost
    for &r in &RATES {
        println!("\n## Each machine's monthly cost in hours at r = {r}: (r + 1/life)/12 x plant + run + minders x 208\n");
        println!("| machine | use | found | plant, h | cost at found (plant + run + minders) | 1950 | 2000 | per machine, of a worker-month, at found | units a machine | per unit, at found |");
        println!("|---|---|---|---|---|---|---|---|---|---|");
        for (mi, mc) in table.iter().enumerate() {
            let pf = &found[mi];
            let plant = e.m.good(&mc.product()).map(|g| pf[g]).unwrap_or(f64::NAN);
            let (a, b, c, tot) = monthly(&e.m, mc, pf, r);
            let later = |y: i32| -> String {
                if y < mc.found { return "-".into(); }
                let i = years.iter().position(|&x| x == y).unwrap();
                format!("{:.1}", monthly(&e.m, mc, &prices[i], r).3)
            };
            let units = mc.hands * lo(&mc.class);
            println!("| {} | {} | {} | {} | {:.1} ({:.1} + {:.1} + {:.1}) | {} | {} | {:.3} | {:.3} | {:.5} |", mc.key, mc.use_, mc.found,
                if mc.rented { "rented".to_string() } else { format!("{plant:.0}") }, tot, a, b, c, later(1950), later(2000), tot / HOURS, units, tot / units / HOURS);
        }
    }

    // ---- beside the game's sizing
    println!("\n## Beside the game's sizing of each use (data/tasks.toml, read at run time)\n");
    println!("| use | matter's machine | per unit, of a worker-month, r = 0.12, at found | the game's stated share | the line | the game's plant | run | minders | life |");
    println!("|---|---|---|---|---|---|---|---|---|");
    for (name, c) in &core {
        let Some(mi) = table.iter().position(|m| &m.key == name) else { continue };
        let mc = &table[mi];
        let tot = monthly(&e.m, mc, &found[mi], 0.12).3;
        let unit = tot / (mc.hands * lo(&mc.class)) / HOURS;
        println!("| {name} | {} | {:.5} | {} | {} | {} | {} | {} | {} |", mc.name, unit, c.share.map(|x| format!("{x}")).unwrap_or("-".into()), c.line, c.plant, c.run,
            c.minders, c.life);
    }

    // ---- machinery a kilogram
    println!("\n## Each kind of machinery, hours a kilogram, at the six steps, beside core_bridge's stand-in\n");
    let steps = principles::steps();
    let sp: Vec<Vec<f64>> = steps.iter().map(|c| principles::prices(&e.m, &s, c).p).collect();
    print!("| kind |");
    for c in &steps {
        print!(" {} |", c.name);
    }
    println!();
    println!("|---|{}", "---|".repeat(steps.len()));
    for k in MACHINERY_KINDS {
        let g = e.m.good(&format!("prod:machinery:{k}")).unwrap();
        print!("| {k} |");
        for p in &sp {
            print!(" {:.3} |", p[g]);
        }
        println!();
    }
    print!("| core_bridge's shaped metal |");
    for (c, p) in steps.iter().zip(&sp) {
        let year: i64 = c.name.parse().unwrap_or(2000);
        let mk = if year < 1850 { "cast_iron" } else { "steel_025" };
        let mi = e.pr.mat_index[mk];
        let (l, pl) = principles::build_hours(&e.pr.mats[mi], 1.0);
        print!(" {:.3} |", p[e.pr.mats[mi].good] + l + pl);
    }
    println!();

    // ---- what each bill is, and the share on estimates
    println!("\n## Each machine's bill and the share of its price at found resting on estimates\n");
    println!("| machine | bill | kg | price at found, h | on estimates | of which stand-in parts |");
    println!("|---|---|---|---|---|---|");
    for (mi, mc) in table.iter().enumerate() {
        let pf = &found[mi];
        let price = e.m.good(&mc.product()).map(|g| pf[g]).unwrap_or(f64::NAN);
        let (ins, _) = machines::bill_goods(&e.pr, &e.m, &f.part, &mc.bill).unwrap_or_default();
        let kg: f64 = ins.iter().filter(|(g, _)| e.pr.mat_of_good.contains_key(g) || e.m.goods[*g].name.starts_with("a kilogram of")).map(|x| x.1).sum();
        let bill: Vec<String> = mc.bill.iter().map(|(k, q)| format!("{k} {q}")).collect();
        let (est, parts) = estimated(&e.pr, &e.m, &f.part, mc, pf);
        println!("| {} | {} | {:.0} | {:.1} | {:.0}% | {:.0}% |", mc.key, bill.join(", "), kg, price, est.abs() * 100.0, parts.abs() * 100.0);
    }

    // ---- pictures: monthly cost against the year, from the year found
    for &r in &RATES {
        for (file, title, pick) in [("haul", "machines that haul", true), ("others", "machines that tend, clerk and judge", false)] {
            let series: Vec<(String, Vec<(f64, f64)>)> = table.iter().enumerate().filter(|(_, m)| (m.class == "haul") == pick).map(|(mi, mc)| {
                let mut pts = vec![(mc.found as f64, monthly(&e.m, mc, &found[mi], r).3)];
                pts.extend(years.iter().enumerate().filter(|&(_, &y)| y > mc.found).map(|(i, &y)| (y as f64, monthly(&e.m, mc, &prices[i], r).3)));
                (format!("{} ({})", mc.key, mc.found), pts)
            }).collect();
            let path = out.join(format!("machines-{file}-r{:02}.png", (r * 100.0).round() as i64));
            history::lines(&path, &format!("Each machine's monthly cost in hours, {title}, r = {r}"), "year (each decade from the machine's year found)", "hours a month (log)",
                &series, false, true, "plant (r + 1/life)/12 at its price, its run at the year's prices, minders at 208 h; Earth's menu, the history run's prices");
            println!("wrote {}", path.display());
        }
    }
}
