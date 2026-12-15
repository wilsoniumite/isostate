//! Farm size and machines that come whole (docs/designs/matter-farm-size.md): the history run with `p.era.farms`
//! off and on, the other switches as `--set` gives them, side by side.
//!
//!   cargo run --profile work -p isostate-matter --example farms -- [--land FILE] [--set p.era.*] [--out DIR]
//!
//! It prints the run's checks for each (atoms on the menu built, books in every decade, NaN prices, unmet goods,
//! rounds by decade), then by decade from 1850 to 1950: the field's work by maker, MJ a head (draught in every use
//! by its maker, steam's tillage at ploughing's draught a hectare, the tractor's own engine in the field) and the
//! horse's share of it; tilled hectares by maker; each class's factor and costs a hectare at 1860, 1880 and 1900;
//! matter's working horses a head beside the counts of Great Britain and of England and Wales; steam's share of
//! tilled hectares beside the sets history counts; hire's share of steam's hectares; and Olmstead and Rhode's
//! lines with the tractor's decade. Every ruler is a ruler, never a target. With --out DIR it writes farms.csv and
//! three pictures: field-work.png, tilled-1880.png and horses.png.

use std::path::PathBuf;
use std::time::Instant;

use isostate_matter::draught;
use isostate_matter::farms::{self, Maker};
use isostate_matter::history::{self, Opts, Solve};
use isostate_matter::picture::{palette, Image};
use isostate_matter::principles::Settings;
use isostate_matter::sites_land::Land;
use isostate_matter::worlds::{self, Setup};

const FROM: i32 = 1850;
const TO: i32 = 1950;

/// One decade's field, MJ a head unless said.
#[derive(Clone, Debug, Default)]
struct Field {
    year: i32,
    man: f64,
    horse: f64,
    traction: f64,
    steam_tillage: f64,
    tractor: f64,
    /// tilled hectares a year by class and maker
    tilled: Vec<[f64; 3]>,
    /// the prices of draught and steam aboard, and the farmland's rent, hours
    p_draught: f64,
    p_steam: f64,
    rent: f64,
    /// each class's tillage price (the good's), hours a hectare
    p_tillage: Vec<f64>,
}

impl Field {
    fn all(&self) -> f64 {
        self.man + self.horse + self.traction + self.steam_tillage + self.tractor
    }
    fn horse_share(&self) -> f64 {
        self.horse / self.all().max(1e-300)
    }
    fn by(&self, mk: Maker) -> f64 {
        self.tilled.iter().map(|v| v[mk as usize]).sum()
    }
}

struct Run {
    name: String,
    e: Setup,
    solves: Vec<Solve>,
    fields: Vec<Field>,
    secs: f64,
}

fn field(e: &Setup, s: &Solve) -> Field {
    let m = &e.m;
    let n = history::people(s.year);
    let g = e.d.world.g;
    let mut f = Field { year: s.year, ..Field::default() };
    let ic = m.good("prod:work:ic");
    for (r, row) in m.rows.iter().enumerate() {
        if s.x[r] <= 0.0 {
            continue;
        }
        if m.goods[row.main].name == "draught" {
            let q = s.x[r] * row.out_of(row.main) / n;
            if row.name == draught::HORSE_DRAUGHT.0 {
                f.horse += q;
            } else if row.name == draught::MAN_DRAUGHT.0 {
                f.man += q;
            } else {
                f.traction += q;
            }
        }
        if row.class == "crop" {
            if let Some(ic) = ic {
                f.tractor += row.in_of(ic) * s.x[r] / n;
            }
        }
    }
    f.steam_tillage = farms::steam_tillage_mj(m, &s.x, g) / n;
    f.tilled = farms::tilled_by(m, &s.x);
    f.p_draught = m.good("draught").map(|i| s.p.p[i]).unwrap_or(f64::NAN);
    f.p_steam = m.good("steam_aboard").map(|i| s.p.p[i]).unwrap_or(f64::NAN);
    f.rent = m.site_index.get("farmland").map(|&i| s.rent[i]).unwrap_or(0.0);
    f.p_tillage = farms::table().class.iter().map(|c| m.good(&farms::good_key(c)).map(|i| s.p.p[i]).unwrap_or(f64::NAN)).collect();
    f
}

fn run(name: &str, s: &Settings, land: Option<&Land>) -> Run {
    let t = Instant::now();
    let e = worlds::setup_with(&worlds::load(&worlds::dir().join("others").join("earth.toml")), land, s);
    let opts = Opts { era: s.era.clone(), ..Opts::default() };
    let solves = history::run_with(&e.m, &e.top, &e.d, &e.pr, &opts);
    let fields = solves.iter().map(|v| field(&e, v)).collect();
    let secs = t.elapsed().as_secs_f64();
    eprintln!("  {name}: {secs:.1} s");
    Run { name: name.into(), e, solves, fields, secs }
}

fn fmt(x: f64) -> String {
    if !x.is_finite() {
        return "-".into();
    }
    let a = x.abs();
    if a == 0.0 {
        "0".into()
    } else if a >= 1e5 || a < 1e-3 {
        format!("{x:.2e}")
    } else if a >= 100.0 {
        format!("{x:.0}")
    } else if a >= 1.0 {
        format!("{x:.2}")
    } else {
        format!("{x:.3}")
    }
}

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let take = |args: &mut Vec<String>, k: &str| -> Option<String> {
        let i = args.iter().position(|a| a == k)?;
        let v = args.get(i + 1).cloned();
        args.drain(i..(i + 2).min(args.len()));
        v
    };
    let land: Option<Land> = take(&mut args, "--land").map(|f| Land::from_bytes(&std::fs::read(&f).unwrap_or_else(|e| panic!("{f}: {e}"))).expect("not a land"));
    let out = take(&mut args, "--out").map(PathBuf::from);
    let (_, base, _) = Settings::from_args(&args);
    let region = match &land {
        Some(l) => format!("played area of seed {}", l.seed),
        None => "the generic endowment (40,000 km2)".to_string(),
    };
    let mut off = base.clone();
    off.set("era.farms", 0.0).unwrap();
    let mut on = base.clone();
    on.set("era.farms", 1.0).unwrap();
    let e = &on.era;
    let others: Vec<&str> = [("hand", e.hand), ("tasks", e.tasks), ("plant", e.plant), ("carting", e.carting), ("back", e.back), ("reach", e.reach), ("drilling", e.drilling),
        ("tending", e.tending)].iter().filter(|x| x.1).map(|x| x.0).collect();
    println!("farm size and machines that come whole: p.era.farms off and on; region {region}");
    println!("the other switches on: {}; r {}\n", if others.is_empty() { "none".to_string() } else { others.join(", ") }, e.r);
    let runs = [run("farms off", &off, land.as_ref()), run("farms on", &on, land.as_ref())];

    // ------------------------------------------------------------------ the checks
    println!("== the checks, every decade 1750 to 2050");
    for r in &runs {
        let atoms = history::atoms(&r.e.m, r.e.d.el.n());
        let books = r.solves.iter().fold(0.0f64, |a, v| a.max(v.books.0).max(v.books.1));
        let short = r.solves.iter().fold(0.0f64, |a, v| a.max(v.short));
        let nan: usize = r.solves.iter().map(|v| v.p.p.iter().filter(|x| x.is_nan()).count()).sum();
        let unmet: usize = r.solves.iter().map(|v| v.unmet.len()).sum();
        println!("  {:<10} atoms {:.1e} mol (the menu built); books {:.1e}; balance short {:.1e}; NaN prices {}; unmet goods {}; {:.1} s; menu {} goods, {} rows",
            r.name, atoms, books, short, nan, unmet, r.secs, r.e.m.goods.len(), r.e.m.rows.len());
        println!("  {:<10} rounds by decade: {}", "", r.solves.iter().map(|v| v.rounds.to_string()).collect::<Vec<_>>().join(" "));
        // a decade at the cap, with the site furthest past or nearest its capacity and the balance's shortfall
        let capped: Vec<String> = r.solves.iter().filter(|v| v.rounds >= Opts::default().max_rounds).map(|v| {
            let site = v.caps.iter().enumerate().filter_map(|(i, c)| c.filter(|c| *c > 0.0).map(|c| (i, v.used[i] / c)))
                .max_by(|a, b| a.1.partial_cmp(&b.1).unwrap()).map(|(i, u)| format!("{} at {:.3} of its capacity", r.e.m.sites[i].name, u)).unwrap_or("-".into());
            format!("{} ({site}; short {})", v.year, fmt(v.short))
        }).collect();
        if !capped.is_empty() {
            println!("  {:<10} at the cap of {} rounds: {}", "", Opts::default().max_rounds, capped.join(" "));
        }
    }

    // ------------------------------------------------------------------ the field's work
    let t = farms::table();
    let g = runs[1].e.d.world.g;
    println!("\n== the field's work by maker, MJ a head (draught in every use by its maker; steam's tillage at ploughing's {:.1} MJ a hectare; the tractor's own engine in the field), and the horse's share of it",
        farms::plough_mj_ha() * farms::draft(g));
    println!(" year | off: man  horse  traction  tractor  horse share | on: man  horse  steam tillage  traction  tractor  horse share");
    for (a, b) in runs[0].fields.iter().zip(&runs[1].fields).filter(|x| x.0.year >= FROM && x.0.year <= TO) {
        println!(" {} | {:>8} {:>6} {:>9} {:>8} {:>12} | {:>7} {:>6} {:>14} {:>9} {:>8} {:>12}", a.year, fmt(a.man), fmt(a.horse), fmt(a.traction), fmt(a.tractor), fmt(a.horse_share()),
            fmt(b.man), fmt(b.horse), fmt(b.steam_tillage), fmt(b.traction), fmt(b.tractor), fmt(b.horse_share()));
    }

    // ------------------------------------------------------------------ tilled hectares
    println!("\n== tilled hectares a year by maker (farms on), and steam's share of them; hire's share of steam's");
    println!(" year |  horse  own set  hire | steam share | hire of steam");
    for f in runs[1].fields.iter().filter(|x| x.year >= FROM && x.year <= TO) {
        let (h, o, c) = (f.by(Maker::Horse), f.by(Maker::Own), f.by(Maker::Hire));
        println!(" {} | {:>7} {:>8} {:>6} | {:>11} | {:>13}", f.year, fmt(h), fmt(o), fmt(c), fmt((o + c) / (h + o + c).max(1e-300)), fmt(c / (o + c).max(1e-300)));
    }

    // ------------------------------------------------------------------ each class
    let (set_h, set_mj, ha_year, value_h, life, _) = farms::set();
    println!("\n== each class: its mean holding, tilled hectares a year, the own set's factor, and the cost of a hectare tilled at the decade's prices, hours");
    println!("   the set: {:.3} h a hectare ploughed, {:.1} MJ of steam aboard an hour, {:.1} ha a working year, value {:.0} h over {} years; tilled share of a holding {:.4}",
        set_h, set_mj, ha_year, value_h, life, farms::tilled_share());
    println!("   the horse's tillage: {:.2} MJ of draught a hectare (ploughing {:.2}), beside the crop row's 300 x draft = {:.1}: {}", farms::horse_ha().0 * farms::draft(g),
        farms::plough_mj_ha() * farms::draft(g), 300.0 * farms::draft(g), if farms::horse_ha().0 > 300.0 { "LARGER" } else { "smaller" });
    let shares = farms::shares();
    for (ci, c) in t.class.iter().enumerate() {
        println!("   {:<22} share {:.4}  mean {:>6.1} acres  tilled {:>6.2} ha a year  factor {:>6.2}  a hire visit {:.2} ha", c.name, shares[ci], c.acres / c.farms, farms::tilled_ha(c),
            farms::factor(c), farms::ha_a_visit(c));
    }
    for y in [1860, 1880, 1900] {
        let Some(f) = runs[1].fields.iter().find(|f| f.year == y) else { continue };
        let plant = on.era.plant;
        println!("  {y}: draught {} h a MJ, steam aboard {} h a MJ, farmland rent {} h a ha", fmt(f.p_draught), fmt(f.p_steam), fmt(f.rent));
        println!("   {:<22} {:>8} {:>8} {:>8} {:>8} | {:>10} | {:>8} | tilled: horse  own  hire", "class", "horse", "own set", "hire", "price", "horse, work", "factor");
        for (ci, c) in t.class.iter().enumerate() {
            let cost = |mk| farms::way(c, mk, on.era.r, plant).cost(farms::draft(g), f.p_draught, f.p_steam);
            let v = f.tilled[ci];
            println!("   {:<22} {:>8} {:>8} {:>8} {:>8} | {:>10} | {:>8} | {} {} {}", c.name, fmt(cost(Maker::Horse)), fmt(cost(Maker::Own)), fmt(cost(Maker::Hire)), fmt(f.p_tillage[ci]),
                fmt(farms::horse_working_cost(g, f.rent)), fmt(farms::factor(c)), fmt(v[0]), fmt(v[1]), fmt(v[2]));
        }
    }
    println!("   (costs: each way's labour, plant and goods at the decade's prices of draught and steam aboard; the horse's own land is in draught's price. 'horse, work': the horse's tillage with its draught at feed and care only, the standing keep of a team kept for the harvest left out: arithmetic, not a row)");

    // ------------------------------------------------------------------ horses a head
    let hy = farms::horse_year_mj();
    println!("\n== matter's working horses a head (the horse's draught over a working horse's year, {hy:.0} MJ), beside history's counts a head (rulers, never targets)");
    for r in &t.horses {
        println!("   {} ({}): {}", r.name, r.source, r.says);
    }
    println!(" year | matter off  on | {}", t.horses.iter().map(|r| format!("{} a head", r.region)).collect::<Vec<_>>().join(" | "));
    for (a, b) in runs[0].fields.iter().zip(&runs[1].fields).filter(|x| x.0.year >= 1850 && x.0.year <= 1940) {
        let rulers: Vec<String> = t.horses.iter().map(|r| match (farms::point_at(&r.points, a.year), farms::people_at(&r.region, a.year)) {
            (Some((py, h)), Some(p)) => format!("{py} {:.4}", h / p),
            _ => "-".into(),
        }).collect();
        println!(" {} | {:>9.4} {:>7.4} | {}", a.year, a.horse / hy, b.horse / hy, rulers.join(" | "));
    }
    println!("   the nearer ruler is England and Wales's horses used for agriculture: it counts the horses at farm work, where Great Britain's count adds mares kept for breeding and unbroken horses, which give no draught");

    // ------------------------------------------------------------------ steam's share of tilled hectares
    println!("\n== steam's share of tilled hectares beside the sets history counts (a ruler resting on a rate: each set at the set's {ha_year:.1} ha a year, Van Alen's acre an hour, which matter's set shares; over Great Britain's tilled land, {:.0} ha, the returns of 1900)", farms::gb_tilled_ha());
    for st in &t.sets {
        let ruler = st.sets * ha_year / farms::gb_tilled_ha();
        let m: Vec<String> = [1910, 1920, 1940].iter().filter_map(|&y| runs[1].fields.iter().find(|f| f.year == y)).map(|f| {
            let (h, o, c) = (f.by(Maker::Horse), f.by(Maker::Own), f.by(Maker::Hire));
            format!("{} {}", f.year, fmt((o + c) / (h + o + c).max(1e-300)))
        }).collect();
        println!("   {} ({}, {}): {} sets, a share {:.4}{}; matter {}", st.name, st.source, st.year, st.sets, ruler, if st.region == "ew" { " (England and Wales's sets over Great Britain's land: a low bound)" } else { "" }, m.join(", "));
    }
    for r in &t.ruler {
        let f = runs[1].fields.iter().find(|f| f.year == 1900).unwrap();
        let (o, c) = (f.by(Maker::Own), f.by(Maker::Hire));
        println!("   {} ({}): {}; matter 1900: hire {} of steam's hectares", r.name, r.source, r.says, fmt(c / (o + c).max(1e-300)));
    }
    println!("   a check on the set's year, never used: Snowball's set at Acklington ploughed or dug 562.8 acres in its first year (and cultivated, harrowed and rolled more), against matter's set's {:.0} acres of ploughing; his pair burnt {} t of coal a day, against matter's set's steam aboard of {:.0} MJ a day",
        ha_year / farms::ACRE_HA, t.steam.coal_t_a_day, set_mj * draught::table().traction.hours_a_day);

    // ------------------------------------------------------------------ the tractor
    println!("\n== the tractor and the horse (Olmstead and Rhode, rulers)");
    for r in &draught::table().ruler {
        println!("   {} ({}): {}", r.name, r.source, r.says);
    }
    for r in &runs {
        let over = r.fields.iter().find(|f| f.tractor > f.horse && f.tractor > 0.0).map(|f| f.year.to_string()).unwrap_or("never".into());
        println!("   {}: the first decade the tractor's own work in the field exceeds the horse's draught: {over}", r.name);
    }

    if let Some(dir) = out {
        std::fs::create_dir_all(&dir).ok();
        let mut csv = String::from("run,year,man,horse,traction,steam_tillage,tractor,horse_share,tilled_horse,tilled_own,tilled_hire,horses_a_head\n");
        for r in &runs {
            for f in &r.fields {
                csv += &format!("{},{},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.3},{:.3},{:.3},{:.6}\n", r.name, f.year, f.man, f.horse, f.traction, f.steam_tillage, f.tractor, f.horse_share(),
                    f.by(Maker::Horse), f.by(Maker::Own), f.by(Maker::Hire), f.horse / hy);
            }
        }
        std::fs::write(dir.join("farms.csv"), csv).ok();
        field_picture(&dir.join("field-work.png"), &runs, &region);
        tilled_picture(&dir.join("tilled-1880.png"), &runs[1], &region);
        horses_picture(&dir.join("horses.png"), &runs, &region);
        println!("\nwrote farms.csv, field-work.png, tilled-1880.png and horses.png in {}", dir.display());
    }
}

/// A round step for an axis: 1, 2 or 5 times a power of ten, at least the value.
fn nice(v: f64) -> f64 {
    if v <= 0.0 {
        return 1.0;
    }
    let p = 10f64.powf(v.log10().floor());
    for k in [1.0, 2.0, 5.0, 10.0] {
        if k * p >= v {
            return k * p;
        }
    }
    10.0 * p
}

/// The field's work by maker, 1750 to 2050, farms off and on: two stacked areas on one scale.
fn field_picture(path: &std::path::Path, runs: &[Run], region: &str) {
    let (w, h) = (1400usize, 660usize);
    let mut img = Image::new(w, h, [255, 255, 255]);
    img.text(10, 10, &format!("The field's work by maker, MJ a head a year, {region}"), 2, [0, 0, 0]);
    img.text(10, 34, "Draught by its maker in every use; steam's tillage at ploughing's draught a hectare; the tractor's own engine in the field.", 1, [90, 90, 90]);
    let series: Vec<(&str, fn(&Field) -> f64)> = vec![("a man", |f| f.man), ("a horse", |f| f.horse), ("a traction engine (any use)", |f| f.traction),
        ("a steam set's tillage", |f| f.steam_tillage), ("the tractor's own engine", |f| f.tractor)];
    let top = runs.iter().flat_map(|r| r.fields.iter()).map(|f| f.all()).fold(0.0f64, f64::max);
    let step = nice(top / 5.0);
    let ymax = (step * 5.0).max(1.0);
    let (t, pw, ph) = (80i64, 560i64, 480i64);
    for (pi, r) in runs.iter().enumerate() {
        let x0 = 70 + pi as i64 * (pw + 110);
        img.text(x0 as usize, (t - 20) as usize, &format!("p.era.{}", r.name), 2, [0, 0, 0]);
        let colw = pw as f64 / r.fields.len() as f64;
        for (j, f) in r.fields.iter().enumerate() {
            let mut acc = 0.0;
            let a = x0 + (j as f64 * colw) as i64 + 1;
            let b = x0 + ((j + 1) as f64 * colw) as i64 - 1;
            for (si, s) in series.iter().enumerate() {
                let q = s.1(f).max(0.0);
                if q <= 0.0 {
                    continue;
                }
                let y1 = t + ph - (acc / ymax * ph as f64) as i64;
                let y0 = t + ph - ((acc + q) / ymax * ph as f64) as i64;
                img.rect(a, y0, b, y1, palette(si));
                acc += q;
            }
            if f.year % 50 == 0 {
                img.text(a as usize, (t + ph + 8) as usize, &f.year.to_string(), 1, [0, 0, 0]);
            }
        }
        img.frame(x0, t, x0 + pw, t + ph, [0, 0, 0]);
        for k in 0..=5 {
            let yy = t + ph - (k as f64 / 5.0 * ph as f64) as i64;
            img.line(x0 - 5, yy, x0, yy, [0, 0, 0]);
            img.text((x0 - 50).max(0) as usize, (yy - 4) as usize, &format!("{:.0}", ymax * k as f64 / 5.0), 1, [0, 0, 0]);
        }
        for (si, s) in series.iter().enumerate() {
            let ly = t + 8 + 18 * si as i64;
            img.rect(x0 + 10, ly, x0 + 28, ly + 10, palette(si));
            img.text((x0 + 34) as usize, (ly + 1) as usize, s.0, 1, [0, 0, 0]);
        }
    }
    img.text(70, (t + ph + 28) as usize, "MJ a head a year; each column a decade, 1750 to 2050", 1, [90, 90, 90]);
    img.save(path).ok();
}

/// Tilled hectares by class and maker in 1880 (farms on): a stacked bar for each class.
fn tilled_picture(path: &std::path::Path, r: &Run, region: &str) {
    let (w, h) = (1100usize, 600usize);
    let mut img = Image::new(w, h, [255, 255, 255]);
    let Some(f) = r.fields.iter().find(|f| f.year == 1880) else { return };
    img.text(10, 10, &format!("Tilled hectares a year by size of holding and maker, 1880, p.era.farms on, {region}"), 2, [0, 0, 0]);
    img.text(10, 34, "Each bar a class of holding (the census of 1851); its hectares tilled by horses, by its own steam set, by a contractor's set. Above each bar: the own set's factor.", 1, [90, 90, 90]);
    let t = farms::table();
    let top = f.tilled.iter().map(|v| v.iter().sum::<f64>()).fold(0.0f64, f64::max);
    let ymax = nice(top / 5.0) * 5.0;
    let (x0, y0, pw, ph) = (90i64, 80i64, 960i64, 420i64);
    let bw = pw / t.class.len() as i64;
    for (ci, c) in t.class.iter().enumerate() {
        let a = x0 + ci as i64 * bw + 20;
        let b = a + bw - 40;
        let mut acc = 0.0;
        for mk in Maker::ALL {
            let q = f.tilled[ci][mk as usize];
            if q > 0.0 {
                let y1 = y0 + ph - (acc / ymax * ph as f64) as i64;
                let ya = y0 + ph - ((acc + q) / ymax * ph as f64) as i64;
                img.rect(a, ya, b, y1, palette(mk as usize));
                acc += q;
            }
        }
        let yt = y0 + ph - (acc / ymax * ph as f64) as i64 - 14;
        img.text(a as usize, yt.max(y0) as usize, &format!("factor {:.1}", farms::factor(c)), 1, [0, 0, 0]);
        img.text(a as usize, (y0 + ph + 8) as usize, &c.name, 1, [0, 0, 0]);
    }
    img.frame(x0, y0, x0 + pw, y0 + ph, [0, 0, 0]);
    for k in 0..=5 {
        let yy = y0 + ph - (k as f64 / 5.0 * ph as f64) as i64;
        img.line(x0 - 5, yy, x0, yy, [0, 0, 0]);
        img.text(10, (yy - 4) as usize, &fmt(ymax * k as f64 / 5.0), 1, [0, 0, 0]);
    }
    for mk in Maker::ALL {
        let ly = y0 + 8 + 18 * mk as i64;
        img.rect(x0 + pw - 260, ly, x0 + pw - 242, ly + 10, palette(mk as usize));
        img.text((x0 + pw - 236) as usize, (ly + 1) as usize, mk.word(), 1, [0, 0, 0]);
    }
    img.text(x0 as usize, (y0 + ph + 30) as usize, "hectares tilled a year", 1, [90, 90, 90]);
    img.save(path).ok();
}

/// Matter's working horses a head, farms off and on, against the counts a head (rulers): lines by decade.
fn horses_picture(path: &std::path::Path, runs: &[Run], region: &str) {
    let (w, h) = (1100usize, 600usize);
    let mut img = Image::new(w, h, [255, 255, 255]);
    img.text(10, 10, &format!("Working horses a head, 1800 to 1960: matter ({region}) against history's counts"), 2, [0, 0, 0]);
    img.text(10, 34, "Matter: the horse's draught over a working horse's year. Rulers: Great Britain's horses for agriculture (Hansard 1924), England and Wales's at farm work (Vision of Britain).", 1, [90, 90, 90]);
    let hy = farms::horse_year_mj();
    let t = farms::table();
    let mut lines: Vec<(String, Vec<(i32, f64)>)> = runs.iter().map(|r| (format!("matter, {}", r.name), r.fields.iter().filter(|f| f.year >= 1800 && f.year <= 1960).map(|f| (f.year, f.horse / hy)).collect())).collect();
    for r in &t.horses {
        let pts: Vec<(i32, f64)> = r.points.iter().filter_map(|&(y, n)| farms::people_at(&r.region, y).map(|p| (y, n / p))).collect();
        lines.push((format!("{} a head", r.name), pts));
    }
    let top = lines.iter().flat_map(|l| l.1.iter().map(|p| p.1)).fold(0.0f64, f64::max);
    let ymax = nice(top / 5.0) * 5.0;
    let (x0, y0, pw, ph) = (90i64, 80i64, 960i64, 420i64);
    let xp = |y: i32| x0 + ((y - 1800) as f64 / 160.0 * pw as f64) as i64;
    let yp = |v: f64| y0 + ph - (v / ymax * ph as f64) as i64;
    for (li, (name, pts)) in lines.iter().enumerate() {
        let c = palette(li);
        for wnd in pts.windows(2) {
            img.thick(xp(wnd[0].0), yp(wnd[0].1), xp(wnd[1].0), yp(wnd[1].1), 2, c);
        }
        for p in pts {
            img.rect(xp(p.0) - 3, yp(p.1) - 3, xp(p.0) + 3, yp(p.1) + 3, c);
        }
        let ly = y0 + 8 + 18 * li as i64;
        img.rect(x0 + 10, ly, x0 + 28, ly + 10, c);
        img.text((x0 + 34) as usize, (ly + 1) as usize, name, 1, [0, 0, 0]);
    }
    img.frame(x0, y0, x0 + pw, y0 + ph, [0, 0, 0]);
    for k in 0..=5 {
        let yy = y0 + ph - (k as f64 / 5.0 * ph as f64) as i64;
        img.line(x0 - 5, yy, x0, yy, [0, 0, 0]);
        img.text(10, (yy - 4) as usize, &format!("{:.3}", ymax * k as f64 / 5.0), 1, [0, 0, 0]);
    }
    for y in (1800..=1960).step_by(20) {
        img.text(xp(y) as usize, (y0 + ph + 8) as usize, &y.to_string(), 1, [0, 0, 0]);
    }
    img.text(x0 as usize, (y0 + ph + 30) as usize, "working horses a head", 1, [90, 90, 90]);
    img.save(path).ok();
}
