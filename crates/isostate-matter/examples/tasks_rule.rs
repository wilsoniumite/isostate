//! The first share of each of the game's uses of machines, worked with matter's copy of the tasks
//! rule (src/tasks_rule.rs) at the prices and wage each use was sized at, with the return r at the
//! core's hurdle, 0.12, and at 0.06; at a scale of one (as each was sized, before the game's refit)
//! and at the scale the game's file now gives it; beside the first share and the unit's cost its
//! comment states. A picture of the shares goes to --out.
//!
//! The machines' plant, run, minders, life and scale are read from the game's data/tasks.toml at run
//! time. The prices and wage each was sized at are copied below from its comment in that file, with
//! the line they stand on: they are the game's own run figures (island 7's means in the year sized),
//! not a source of history. The tractor and the cutter state no prices, and none are made up for them.
//!
//! cargo run --profile work -p isostate-matter --example tasks_rule -- [--out DIR]

use std::collections::BTreeMap;

use isostate_matter::picture::{palette, Image};
use isostate_matter::tasks_rule::{self, qeff, share, unit_cost, CLASSES};

/// What a use's comment in data/tasks.toml says it was sized at: the year, the line of the game's file
/// the prices stand on, the wage a month and the prices, the unit's cost over the wage and the first
/// share the comment states.
struct Sizing {
    name: &'static str,
    year: &'static str,
    line: u32,
    wage: f64,
    prices: &'static [(&'static str, f64)],
    cost: f64,
    share: f64,
}

/// The game's run figures, copied from each use's comment (the line given); None where the comment
/// states none.
const SIZINGS: [Option<Sizing>; 13] = [
    Some(Sizing { name: "hoist", year: "1900", line: 203, wage: 8.18, prices: &[("machinery", 4.40), ("coal", 0.494)], cost: 1.04, share: 0.20 }),
    Some(Sizing { name: "electric_drive", year: "1894", line: 245, wage: 8.41, prices: &[("machinery", 3.25), ("electricals", 30.1), ("electricity", 2.59)], cost: 1.04, share: 0.20 }),
    None, // the tractor: "PROVISIONAL: sized below from a first run" (line 296), with nothing below
    None, // the cutter: the same (line 318)
    Some(Sizing { name: "combine", year: "1940", line: 347, wage: 10.55, prices: &[("machinery", 2.77), ("steel", 2.53), ("oil", 6.42)], cost: 0.25, share: 0.20 }),
    Some(Sizing { name: "office_machines", year: "1901", line: 385, wage: 8.82, prices: &[("electricals", 12.30)], cost: 0.45, share: 0.10 }),
    Some(Sizing { name: "office_computing", year: "1960", line: 434, wage: 16.69, prices: &[("electricals", 10.74), ("electricity", 4.86)], cost: 0.135, share: 0.25 }),
    Some(Sizing { name: "models", year: "2022", line: 488, wage: 44.49, prices: &[("electricity", 8.562), ("electricals", 26.58)], cost: 0.020, share: 0.20 }),
    Some(Sizing { name: "moving_line", year: "1915", line: 548, wage: 10.39, prices: &[("machinery", 3.011), ("electricals", 10.09), ("electricity", 3.421)], cost: 0.25, share: 0.20 }),
    Some(Sizing { name: "automatic_machine", year: "1958", line: 581, wage: 21.87, prices: &[("machinery", 3.861), ("electricals", 10.87), ("electricity", 7.038)], cost: 0.063, share: 0.40 }),
    Some(Sizing { name: "robot", year: "1982", line: 614, wage: 41.19, prices: &[("machinery", 5.835), ("electricals", 19.27), ("electricity", 14.19)], cost: 0.0224, share: 0.55 }),
    Some(Sizing { name: "lights_out_line", year: "2033", line: 650, wage: 182.8, prices: &[("machinery", 23.15), ("electricals", 77.26), ("electricity", 46.54)], cost: 0.00174, share: 0.92 }),
    // the lorry's oil is "about 5" in its comment
    Some(Sizing { name: "lorry", year: "c.1925", line: 696, wage: 10.5, prices: &[("machinery", 3.0), ("steel", 2.4), ("oil", 5.0)], cost: 1.04, share: 0.20 }),
];

/// A number to four significant figures.
fn sig(x: f64) -> String {
    let d = (3 - x.abs().log10().floor() as i32).max(0) as usize;
    format!("{x:.d$}")
}

fn num(v: &toml::Value) -> f64 {
    v.as_float().or_else(|| v.as_integer().map(|i| i as f64)).unwrap_or_else(|| panic!("{v:?} is not a number"))
}

/// A use's first share, worked out: (cost over the wage, share) at rate r and scale `scale`.
struct Row {
    name: String,
    class: usize,
    year: String,
    sized: Option<(f64, f64)>,
    scale: f64,
    // [r = 0.12, r = 0.06] x [scale 1, the file's scale]: (cost over wage, share)
    at: [[(f64, f64); 2]; 2],
}

const RATES: [f64; 2] = [0.12, 0.06];

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let out = args.iter().position(|a| a == "--out").map(|i| args[i + 1].clone())
        .unwrap_or_else(|| std::env::temp_dir().join("isostate-matter-tasks-rule").to_string_lossy().into_owned());
    std::fs::create_dir_all(&out).unwrap();
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("data").join("tasks.toml");
    let game: toml::Table = toml::from_str(&std::fs::read_to_string(&path).expect("the game's data/tasks.toml")).unwrap();
    let rule = tasks_rule::rule();
    let mut rows: Vec<Row> = Vec::new();
    for (i, gu) in game["use"].as_array().unwrap().iter().enumerate() {
        let name = gu["name"].as_str().unwrap();
        let u = rule.find(name).unwrap_or_else(|| panic!("{name} is not in the copy"));
        let sz = SIZINGS[i].as_ref();
        if let Some(s) = sz {
            assert_eq!(s.name, name, "the sizing table is in the file's order");
        }
        let (minders, life, scale) = (num(&gu["minders"]), num(&gu["life"]), num(&gu["scale"]));
        let mut at = [[(f64::NAN, f64::NAN); 2]; 2];
        if let Some(s) = sz {
            let prices: BTreeMap<&str, f64> = s.prices.iter().copied().collect();
            let value = |t: &toml::Value| -> f64 { t.as_table().unwrap().iter().map(|(g, v)| num(v) * prices[g.as_str()]).sum() };
            let (plant, run) = (value(&gu["plant"]), value(&gu["run"]));
            for (ri, &r) in RATES.iter().enumerate() {
                for (si, &sc) in [1.0, scale].iter().enumerate() {
                    let c = unit_cost(r, life, plant, run, minders, s.wage, qeff(1.0, 1.0, sc));
                    at[ri][si] = (c / s.wage, share(&rule, u, s.wage, c));
                }
            }
        }
        rows.push(Row {
            name: name.to_string(),
            class: rule.uses[u].class,
            year: sz.map_or("-".into(), |s| s.year.to_string()),
            sized: sz.map(|s| (s.cost, s.share)),
            scale,
            at,
        });
    }

    println!("The game's uses of machines, first shares by matter's copy of the tasks rule");
    println!("(prices and wage as each use's comment in data/tasks.toml states them; quality and dial 1)");
    println!();
    println!("{:<18} {:<6} {:>6} {:>8} {:>8} | {:>8} {:>8} {:>7} | {:>5} {:>7} {:>7} | {:>7} {:>7}", "use", "class", "sized", "line", "c/w said", "c/w .12", "c/w .06", "share", "scale", "1: .12", "1: .06", "f: .12", "f: .06");
    for (i, r) in rows.iter().enumerate() {
        match r.sized {
            None => println!("{:<18} {:<6} {:>6} {:>8} no sizing prices stated (\"PROVISIONAL: sized below from a first run\"); scale {:.2}", r.name, CLASSES[r.class], r.year, format!(":{}", [296, 318][i - 2]), r.scale),
            Some((c, s)) => println!(
                "{:<18} {:<6} {:>6} {:>8} {:>8} | {:>8} {:>8} {:>7.2} | {:>5.2} {:>7.3} {:>7.3} | {:>7.3} {:>7.3}",
                r.name, CLASSES[r.class], r.year, format!(":{}", SIZINGS[i].as_ref().unwrap().line), c, sig(r.at[0][0].0), sig(r.at[1][0].0), s, r.scale, r.at[0][0].1, r.at[1][0].1, r.at[0][1].1, r.at[1][1].1
            ),
        }
    }
    println!();
    println!("c/w said: the unit's cost over the wage the comment states; c/w .12 and .06: worked at r = 0.12 and 0.06, scale 1");
    println!("share: the first share the comment states; 1: at scale 1 (as sized); f: at the file's scale; .12 and .06: r");

    let file = std::path::Path::new(&out).join("tasks-rule-first-shares.png");
    picture(&rows).save(&file).unwrap();
    println!();
    println!("picture: {}", file.display());
}

/// The first shares, two panels (as sized, at scale 1; and at the file's scale), a bar for each rate
/// and a tick at the share the comment states.
fn picture(rows: &[Row]) -> Image {
    let (w, top, row_h, left, pw, gap) = (1440usize, 110i64, 46i64, 230i64, 540i64, 90i64);
    let h = (top + row_h * rows.len() as i64 + 70) as usize;
    let mut im = Image::new(w, h, [255, 255, 255]);
    let ink = [30, 30, 30];
    let grey = [215, 215, 215];
    let (c12, c06) = (palette(0), palette(4));
    im.text(20, 16, "MATTER'S COPY OF THE GAME'S TASKS RULE: EACH USE'S FIRST SHARE OF ITS CLASS", 3, ink);
    im.rect(20, 52, 44, 64, c12);
    im.text(52, 52, "R = 0.12 (THE CORE'S HURDLE)", 2, ink);
    im.rect(330, 52, 354, 64, c06);
    im.text(362, 52, "R = 0.06", 2, ink);
    im.rect(520, 50, 523, 66, ink);
    im.text(532, 52, "THE SHARE ITS COMMENT STATES", 2, ink);
    im.text(820, 52, "AT THE PRICES AND WAGE EACH WAS SIZED AT", 2, ink);
    let x0s = [left, left + pw + gap];
    let titles = ["AS SIZED: SCALE 1", "AT THE FILE'S SCALE"];
    let bottom = top + row_h * rows.len() as i64;
    for (p, &x0) in x0s.iter().enumerate() {
        im.text(x0 as usize, (top - 26) as usize, titles[p], 2, ink);
        for i in 0..=5 {
            let x = x0 + pw * i / 5;
            im.line(x, top - 4, x, bottom, grey);
            let s = format!("{:.1}", i as f64 / 5.0);
            im.text((x - 12) as usize, (bottom + 8) as usize, &s, 2, ink);
        }
        im.text((x0 + pw / 2 - 120) as usize, (bottom + 34) as usize, "SHARE OF THE CLASS", 2, ink);
    }
    for (i, r) in rows.iter().enumerate() {
        let y = top + row_h * i as i64;
        im.text(20, (y + 10) as usize, &r.name.replace('_', " "), 2, ink);
        im.text(20, (y + 26) as usize, &format!("{} {}", CLASSES[r.class], r.year), 2, [120, 120, 120]);
        if r.sized.is_none() {
            for &x0 in &x0s {
                im.text((x0 + 8) as usize, (y + 18) as usize, "NO SIZING PRICES STATED", 2, [150, 150, 150]);
            }
            continue;
        }
        for (p, &x0) in x0s.iter().enumerate() {
            let (_, said) = r.sized.unwrap();
            let xs = x0 + (pw as f64 * said).round() as i64;
            for (ri, col) in [c12, c06].into_iter().enumerate() {
                let s = r.at[ri][p].1;
                let yb = y + 6 + 16 * ri as i64;
                let x1 = x0 + (pw as f64 * s).round() as i64;
                im.rect(x0, yb, x1.max(x0 + 1), yb + 13, col);
                // the number clear of the bar and of the tick
                let xt = if (x1 - xs).abs() < 6 || x1 < xs { x1.max(xs + 2) } else { x1 };
                im.text((xt + 5) as usize, (yb + 2) as usize, &format!("{s:.3}"), 2, ink);
            }
            im.rect(xs - 1, y + 2, xs + 2, y + 41, ink);
        }
    }
    im
}
