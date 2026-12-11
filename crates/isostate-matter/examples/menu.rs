//! The menu both ways: its size, its rows by class, the elements it frees, the
//! atoms' books, and the time and memory each way takes.
//!
//! cargo run --profile work -p isostate-matter --example menu -- [--set name=value ...] [--world FILE]
//!   [--rows CLASS] (list every row of a class) [--good NAME] (list the rows that make a good)

use isostate_matter::{generate, Capability, Data, World};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (world, rest) = World::from_args(&args);
    let t = std::time::Instant::now();
    let d = Data::load(world);
    println!("world: {}", d.world.describe());
    println!("tables read in {:.3} s: {} elements, {} compounds, {} minerals, {} deposit types, {} ores", t.elapsed().as_secs_f64(), d.el.n(), d.cp.list.len(), d.mins.list.len(), d.deposits.len(), d.ores.len());
    let (m, s) = generate::bottom_up(&d);
    println!("bottom-up: {} goods, {} rows, {} passes, {:.3} s, about {:.1} MB", s.goods, s.rows, s.passes, s.secs, s.bytes as f64 / 1e6);
    let mut worst = 0.0f64;
    let mut worst_row = 0;
    for (i, r) in m.rows.iter().enumerate() {
        let im = m.imbalance(r, d.el.n());
        let x = im.iter().fold(0.0f64, |a, b| a.max(b.abs()));
        if x > worst {
            worst = x;
            worst_row = i;
        }
    }
    println!("atoms: the largest imbalance of any row is {:.2e} mol (row {}: {})", worst, worst_row, m.rows.get(worst_row).map(|r| r.name.as_str()).unwrap_or(""));
    println!("rows by class:");
    for (c, n) in m.by_class() {
        println!("  {c:<16} {n}");
    }
    let all = Capability::all();
    let allowed = m.allowed(&all);
    let made: std::collections::BTreeSet<usize> = m.rows.iter().enumerate().filter(|(i, _)| allowed[*i]).flat_map(|(_, r)| r.outs.iter().map(|o| o.0)).collect();
    let mut freed: Vec<&str> = m.elements().iter().filter(|(_, g)| made.contains(g)).map(|(e, _)| d.el.list[*e].sym.as_str()).collect();
    freed.sort_by_key(|s| d.el.idx(s));
    println!("elements a row makes as pure substances: {}: {}", freed.len(), freed.join(" "));
    let wanted: Vec<usize> = freed.iter().map(|s| d.el.idx(s)).collect();
    let (mt, st) = generate::top_down(&d, &wanted);
    println!("top-down, every freed element wanted: {} goods, {} rows, {} passes, {:.3} s, about {:.1} MB", st.goods, st.rows, st.passes, st.secs, st.bytes as f64 / 1e6);
    for sym in ["Cu", "Fe", "Al", "Au", "Nd"] {
        let (mt, st) = generate::top_down(&d, &[d.el.idx(sym)]);
        println!("top-down, {sym} alone: {} goods, {} rows, {} passes, {:.3} s, about {:.1} MB", st.goods, st.rows, st.passes, st.secs, st.bytes as f64 / 1e6);
        let _ = mt;
    }
    let _ = mt;
    let mut i = 0;
    while i < rest.len() {
        if rest[i] == "--rows" && i + 1 < rest.len() {
            for r in m.rows.iter().filter(|r| r.class == rest[i + 1]) {
                print_row(&m, r);
            }
            i += 2;
        } else if rest[i] == "--good" && i + 1 < rest.len() {
            let gi = m.goods.iter().position(|g| g.name == rest[i + 1]);
            if let Some(g) = gi {
                for r in m.rows.iter().filter(|r| r.outs.iter().any(|o| o.0 == g)) {
                    print_row(&m, r);
                }
            } else {
                println!("no good named {}", rest[i + 1]);
            }
            i += 2;
        } else {
            i += 1;
        }
    }
}

fn print_row(m: &isostate_matter::Menu, r: &isostate_matter::Row) {
    let f = |l: &[(usize, f64)]| l.iter().map(|&(g, q)| format!("{:.4e} {}", q, m.goods[g].name)).collect::<Vec<_>>().join(" + ");
    println!("[{}] {} | {} -> {} | {:.3e} h | T {:.0} C {:?}", r.class, r.name, f(&r.ins), f(&r.outs), r.hours(), r.req.t_c, r.req.keys);
}
