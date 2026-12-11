//! Matter's kinds of process (docs/designs/matter-era.md): every row of the three stages by its kind, the
//! share of rows and of the history run's hours that are `schedule` and `keyed`, and a picture.
//!
//! cargo run --profile work -p isostate-matter --example kinds -- [--out DIR] [--no-run]
//!
//! The region is the generic endowment (Earth, 40,000 km2), every era switch off: the hours are today's.
//! --no-run leaves out the history run (31 decades) and its hours.

use std::path::PathBuf;

use isostate_matter::history::{self, Opts};
use isostate_matter::kinds::{self, Flag};
use isostate_matter::picture::Image;
use isostate_matter::worlds;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let get = |k: &str| args.iter().position(|a| a == k).and_then(|i| args.get(i + 1)).cloned();
    let out = PathBuf::from(get("--out").unwrap_or_else(|| std::env::temp_dir().join("matter-kinds").to_string_lossy().into_owned()));
    std::fs::create_dir_all(&out).ok();
    let e = worlds::setup(&worlds::load(&worlds::dir().join("others").join("earth.toml")), None);
    let ks = kinds::all();
    let of = kinds::of_menu(&e.m, &e.d, &e.pr);
    let none = of.iter().filter(|k| k.is_none()).count();
    let mut rows = vec![0usize; ks.len()];
    for k in of.iter().flatten() {
        rows[*k] += 1;
    }
    let n = e.m.rows.len();
    let sched_rows: usize = (0..ks.len()).filter(|&i| ks[i].flag == Flag::Schedule).map(|i| rows[i]).sum();
    println!("the menu of the three stages (the generic endowment): {n} rows, {} kinds, {none} rows without exactly one kind", ks.len());
    println!("rows schedule {sched_rows} ({:.1} per cent), keyed {} ({:.1} per cent)", 100.0 * sched_rows as f64 / n as f64, n - sched_rows,
        100.0 * (n - sched_rows) as f64 / n as f64);
    // the history run's hours (labour and plant, every switch off) by kind at two decades
    let years = [1750, 1900];
    let mut hours = vec![vec![0.0f64; ks.len()]; years.len()];
    if !args.iter().any(|a| a == "--no-run") {
        let solves = history::run(&e.m, &e.top, &Opts::default());
        for (j, &y) in years.iter().enumerate() {
            let s = solves.iter().find(|s| s.year == y).unwrap();
            for (r, row) in e.m.rows.iter().enumerate() {
                if s.x[r] > 0.0 {
                    if let Some(k) = of[r] {
                        hours[j][k] += s.x[r] * row.hours();
                    }
                }
            }
        }
        for (j, &y) in years.iter().enumerate() {
            let all: f64 = hours[j].iter().sum();
            let sch: f64 = (0..ks.len()).filter(|&i| ks[i].flag == Flag::Schedule).map(|i| hours[j][i]).sum();
            println!("the history run's hours at {y} (labour and plant, every switch off): {:.4e} h a year; schedule {:.1} per cent, keyed {:.1} per cent", all,
                100.0 * sch / all, 100.0 * (all - sch) / all);
        }
    }
    println!("\n{:34} {:8} {:>6} {:>8} {:>8}  neighbour", "kind", "flag", "rows", "h% 1750", "h% 1900");
    let tot: Vec<f64> = hours.iter().map(|h| h.iter().sum::<f64>().max(1e-300)).collect();
    for (i, k) in ks.iter().enumerate() {
        let f = if k.flag == Flag::Schedule { "schedule" } else { "keyed" };
        println!("{:34} {:8} {:>6} {:>8.2} {:>8.2}  {}", k.name, f, rows[i], 100.0 * hours[0][i] / tot[0], 100.0 * hours[1][i] / tot[1], k.neighbour);
    }
    // the picture: a line a kind, its rows on a log scale and its share of the run's hours at 1750 and 1900
    let (sch_c, key_c) = ([60u8, 110, 170], [215u8, 120, 40]);
    let line = 17i64;
    let (top, left) = (78i64, 270i64);
    let h = (top + line * ks.len() as i64 + 40) as usize;
    let w = 1100usize;
    let mut img = Image::new(w, h, [255, 255, 255]);
    img.text(10, 10, "Matter's rows by kind of process, and each kind's share of the history run's hours", 2, [0, 0, 0]);
    img.text(10, 34, &format!("the generic endowment, every era switch off. {n} rows in {} kinds. Blue: schedule (machines take its hours by the tasks rule). Orange: keyed", ks.len()), 1,
        [90, 90, 90]);
    let (rw, x_h0, hw) = (430i64, left + 450, 150i64);
    img.text(left as usize, 56, "rows (log scale, 1 to 10,000)", 1, [0, 0, 0]);
    img.text(x_h0 as usize, 56, "hours 1750 (0 to 40 per cent)", 1, [0, 0, 0]);
    img.text((x_h0 + hw + 30) as usize, 56, "hours 1900", 1, [0, 0, 0]);
    for d in 0..=4 {
        let x = left + (d as f64 / 4.0 * rw as f64) as i64;
        img.line(x, top - 4, x, top + line * ks.len() as i64, [225, 225, 225]);
    }
    for (i, k) in ks.iter().enumerate() {
        let y = top + line * i as i64;
        let c = if k.flag == Flag::Schedule { sch_c } else { key_c };
        img.text(10, y as usize + 3, &k.name, 1, [0, 0, 0]);
        let lw = if rows[i] > 0 { ((rows[i] as f64).log10() / 4.0 * rw as f64).max(2.0) as i64 } else { 0 };
        img.rect(left, y + 2, left + lw, y + line - 3, c);
        img.text((left + lw + 4) as usize, y as usize + 3, &rows[i].to_string(), 1, [80, 80, 80]);
        for j in 0..years.len() {
            let x0 = x_h0 + j as i64 * (hw + 30);
            let share = hours[j][i] / tot[j];
            let bw = (share / 0.4 * hw as f64).min(hw as f64) as i64;
            img.line(x0, y + line / 2, x0 + hw, y + line / 2, [235, 235, 235]);
            if bw > 0 {
                img.rect(x0, y + 3, x0 + bw, y + line - 4, c);
            }
            if share >= 0.0005 {
                img.text((x0 + bw + 3) as usize, y as usize + 3, &format!("{:.1}", 100.0 * share), 1, [80, 80, 80]);
            }
        }
    }
    let path = out.join("matter-kinds.png");
    img.save(&path).expect("the picture");
    println!("\npicture: {}", path.display());
}
