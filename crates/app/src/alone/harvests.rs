//! Years of harvests over a region in which nobody lives: how far they swing, how alike two districts
//! are, how often one is short; and what dung does to a field in thirty years. Beside each figure
//! stands what real harvests did, from `comparison/reading/weather.md` and `herds.md`. It is a check
//! of the rule and not of how people fare.

use super::Command;
use super::args::Args;
use super::setup::{Setup, setup_help};
use base::*;
use facts::Strays;
use land::Land;
use world::almanac::{Almanac, almanac, dunged};

pub(crate) const HARVESTS: Command = Command {
    name: "harvests",
    short: "years of weather and of harvests over a region, without living them",
    help: concat!(
        "
iso-run harvests: works out what the weather makes of the crops of a region, year by year, beside
the mean of all years, which is 1. Nobody lives there, so it is done in a second.

  iso-run harvests --number 7 --quick
  iso-run harvests --number 7 --quick --years 60 --out harvests.csv
  iso-run harvests --number 7 --quick --years 3000 --short
  iso-run harvests --dung

  --years N           so many of them, from 1750 (default 60)
  --crops LIST        by the names of `facts/living/crops.toml` (default wheat,oats,meadow_hay)
  --short             the figures below the sheet, and not every year
  --out FILE          writes the sheet, for spreadsheets
  --dung              instead: a field of barley that is dunged for twenty years and then no
                      more, beside one that is dunged every year, as at Rothamsted
",
        setup_help!()
    ),
    run,
};

fn run(args: &mut Args) -> Result<(), String> {
    let years: i32 = args.number("years", 60)?;
    let names = args.text("crops")?.unwrap_or_else(|| "wheat,oats,meadow_hay".to_string());
    let (short, out, dung) = (args.flag("short"), args.text("out")?, args.flag("dung"));
    if dung {
        // A field in England lies on no planet.
        let (facts, given) = (super::setup::work_out(args)?.catalogue, super::setup::givens(args)?);
        args.done()?;
        return hoosfield(&facts, &given);
    }
    let setup = Setup::from(args)?;
    args.done()?;
    let facts = &*setup.facts;
    let find = |name: &str| facts.crops.iter().find(|(_, c)| c.name == name).map(|(id, _)| id).ok_or(format!("no crop is called \"{name}\""));
    let crops: Vec<(String, CropId)> = names.split(',').map(|n| Ok((n.trim().to_string(), find(n.trim())?))).collect::<Result<_, String>>()?;
    let from = calendar::FIRST_YEAR;
    let (land, book) = almanac(&setup.planet, &setup.region, facts, &setup.givens, setup.beginning.seed, [from, from + years - 1]);

    let sheets: Vec<Sheet> = crops.iter().map(|(name, id)| Sheet::of(&land, &book, name, *id, from, years)).collect();
    let seen: Vec<&Sheet> = sheets.iter().filter(|s| !s.whole.is_empty()).collect();
    for s in sheets.iter().filter(|s| s.whole.is_empty()) { println!("{} does not grow here", s.name); }
    let Some(first) = seen.first() else { return Ok(()) };
    // The two districts with most of the first crop, of those that bear all of them: neighbours or not,
    // as it comes.
    let bears_all = |d: usize| seen.iter().all(|s| s.districts.iter().any(|x| x.0 == d));
    let two: Vec<usize> = first.districts.iter().map(|d| d.0).filter(|d| bears_all(*d)).take(2).collect();
    let head: Vec<String> = seen.iter().flat_map(|s| std::iter::once(s.name.clone()).chain(two.iter().map(move |d| format!("{} in {d}", s.name)))).collect();
    if let Some(file) = out {
        let mut text = format!("year,{}\n", head.join(","));
        for y in 0..years as usize {
            let row: Vec<String> = seen.iter().flat_map(|s| std::iter::once(s.whole[y]).chain(two.iter().map(|d| s.in_district(*d, y)))).map(|x| format!("{x:.4}")).collect();
            text.push_str(&format!("{},{}\n", from + y as i32, row.join(",")));
        }
        std::fs::write(&file, text).map_err(|e| format!("{file}: {e}"))?;
    }
    if !short {
        println!("Harvests beside the mean of all years: the whole region, and its two districts with most {} ({}).", first.name, two.iter().map(|d| { let (x, y) = book.districts()[*d].km(); format!("{d} at {x:.0},{y:.0} km") }).collect::<Vec<_>>().join("; "));
        println!("{:<6}{}  what did most harm", "year", head.iter().map(|h| format!("{h:>18}")).collect::<String>());
        for y in 0..years as usize {
            let row: String = seen.iter().flat_map(|s| std::iter::once(s.whole[y]).chain(two.iter().map(|d| s.in_district(*d, y)))).map(|x| format!("{x:>18.2}")).collect();
            let why: Vec<String> = seen.iter().filter(|s| s.whole[y] < 0.93).map(|s| format!("{} {}", s.name, s.why[y])).collect();
            println!("{:<6}{row}  {}", from + y as i32, why.join(", "));
        }
        println!();
    }
    for s in &seen { s.tell(); }
    println!("\nTwo crops in one year, over the region (Germany 1878 to 1898: rye and wheat 0.79, rye and potatoes 0.52, wheat and potatoes 0.28):");
    for (n, a) in seen.iter().enumerate() {
        for b in &seen[n + 1..] {
            let mix: Vec<f64> = a.whole.iter().zip(&b.whole).map(|(x, y)| 0.5 * (x + y)).collect();
            println!("  {} and {}: {:.2}; half of each swings by {:.3}, {} alone by {:.3}", a.name, b.name, alike(&a.whole, &b.whole), swing(&mix), a.name, swing(&a.whole));
        }
    }
    months(&land, &book, years);
    Ok(())
}

/// One crop: the region year by year, and each district that bears it.
struct Sheet {
    name: String,
    whole: Vec<f64>,
    why: Vec<&'static str>,
    /// District, hectares, and its years; those with most ground first.
    districts: Vec<(usize, f64, Vec<f64>)>,
}

impl Sheet {
    fn of(land: &Land, book: &Almanac, name: &str, crop: CropId, from: i32, years: i32) -> Sheet {
        // On ground that bears at least a third of what the best does, by its area.
        let ground: Vec<(TractId, f64)> = land.tracts.iter().filter(|(_, t)| t.into.is_empty() && !t.is_water()).filter(|(id, _)| book.suits(*id, crop) > 0.33).map(|(id, t)| (id, t.area_m2 as f64 / 1.0e4)).collect();
        let mut sheet = Sheet { name: name.to_string(), whole: Vec::new(), why: Vec::new(), districts: Vec::new() };
        if ground.is_empty() { return sheet; }
        let all: f64 = ground.iter().map(|g| g.1).sum();
        let mut hectares = vec![0.0f64; book.districts().len()];
        for (id, ha) in &ground { hectares[book.district(*id)] += ha; }
        let rows: Vec<(f64, Vec<f64>, &'static str)> = (from..from + years)
            .map(|year| {
                let (mut sum, mut by) = (0.0, vec![0.0f64; hectares.len()]);
                let mut whys = [0.0f64; 5];
                for (id, ha) in &ground {
                    let h = book.bears(*id, crop, year);
                    sum += h.bears * ha;
                    by[book.district(*id)] += h.bears * ha;
                    whys[match h.worst { Some(Strays::Dry) => 0, Some(Strays::Wet) => 1, Some(Strays::Cold) => 2, Some(Strays::Warm) => 3, None => 4 }] += ha;
                }
                let most = (0..5).max_by(|a, b| whys[*a].total_cmp(&whys[*b]).then(b.cmp(a))).unwrap_or(4);
                (sum / all, by.iter().zip(&hectares).map(|(x, ha)| x / ha.max(1e-9)).collect(), ["dry", "wet", "cold", "hot", "luck"][most])
            })
            .collect();
        sheet.whole = rows.iter().map(|r| r.0).collect();
        sheet.why = rows.iter().map(|r| r.2).collect();
        // A corner of a district is no district.
        sheet.districts = (0..hectares.len()).filter(|d| hectares[*d] > 0.02 * all).map(|d| (d, hectares[d], rows.iter().map(|r| r.1[d]).collect())).collect();
        sheet.districts.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        sheet
    }
    fn in_district(&self, d: usize, year: usize) -> f64 { self.districts.iter().find(|x| x.0 == d).map_or(f64::NAN, |x| x.2[year]) }

    fn tell(&self) {
        let n = self.districts.len();
        let mut pairs = Vec::new();
        for (k, a) in self.districts.iter().enumerate() { for b in &self.districts[k + 1..] { pairs.push(alike(&a.2, &b.2)); } }
        let mean_of = |list: &[f64]| list.iter().sum::<f64>() / list.len().max(1) as f64;
        let one: Vec<f64> = self.districts.iter().map(|d| swing(&d.2)).collect();
        let part = |list: &[f64], is: &dyn Fn(f64) -> bool| 100.0 * list.iter().filter(|x| is(**x)).count() as f64 / list.len().max(1) as f64;
        let each = |is: &dyn Fn(f64) -> bool| mean_of(&self.districts.iter().map(|d| part(&d.2, is)).collect::<Vec<_>>());
        let next = alike(&self.whole[..self.whole.len() - 1], &self.whole[1..]);
        println!("{}: {} years, {n} districts", self.name, self.whole.len());
        println!("  mean of the region {:.3}", mean_of(&self.whole));
        println!("  swing of one district {:.3} (in Saxony wheat 0.16 without the seed, about 0.14 with it), of the region {:.3} (wheat in France 0.14)", mean_of(&one), swing(&self.whole));
        if !pairs.is_empty() { println!("  any two districts are alike by {:.2} (Saxony about 0.5)", mean_of(&pairs)); }
        println!("  in 100 years          a tenth short  18 short  a quarter short  12 over  a quarter over");
        for (who, of) in [("one district", &each as &dyn Fn(&dyn Fn(f64) -> bool) -> f64), ("the region", &|is: &dyn Fn(f64) -> bool| part(&self.whole, is))] {
            println!("    {who:<18}{:>14.0}{:>10.0}{:>17.1}{:>9.0}{:>16.1}", of(&|x| x < 0.9), of(&|x| x < 0.82), of(&|x| x < 0.75), of(&|x| x > 1.12), of(&|x| x > 1.25));
        }
        println!("    France 1815-1914                      9                       17");
        println!("  worst {:.2}, best {:.2}; one year and the next {next:.2} (Europe about 0)", self.whole.iter().copied().fold(f64::INFINITY, f64::min), self.whole.iter().copied().fold(0.0, f64::max));
    }
}

/// How far a list strays from its mean, as a share of it.
fn swing(list: &[f64]) -> f64 {
    let mean = list.iter().sum::<f64>() / list.len().max(1) as f64;
    maths::sqrt(list.iter().map(|x| (x - mean) * (x - mean)).sum::<f64>() / list.len().max(1) as f64) / mean.max(1e-9)
}

/// How alike two lists go, -1 to 1.
fn alike(a: &[f64], b: &[f64]) -> f64 {
    let n = a.len().min(b.len()).max(1) as f64;
    let (ma, mb) = (a.iter().sum::<f64>() / n, b.iter().sum::<f64>() / n);
    let (mut ab, mut aa, mut bb) = (0.0, 0.0, 0.0);
    for (x, y) in a.iter().zip(b) { (ab, aa, bb) = (ab + (x - ma) * (y - mb), aa + (x - ma) * (x - ma), bb + (y - mb) * (y - mb)); }
    ab / maths::sqrt(aa * bb).max(1e-12)
}

/// The rain and the warmth behind them, by the month.
fn months(land: &Land, book: &Almanac, years: i32) {
    let some: Vec<TractId> = land.tracts.iter().filter(|(_, t)| t.into.is_empty() && !t.is_water()).map(|(id, _)| id).step_by(7).collect();
    let all = years as i64 * 12;
    let by_month: Vec<(f64, f64)> = (0..all).map(|m| {
        let (r, w) = some.iter().map(|t| book.month(*t, m)).fold((0.0, 0.0), |s, x| (s.0 + x.0, s.1 + x.1));
        (r / some.len().max(1) as f64, w / some.len().max(1) as f64)
    }).collect();
    let rain: Vec<f64> = by_month.iter().map(|m| m.0).collect();
    let stretch = |from: usize, long: usize| -> Vec<f64> { (1..years as usize).map(|y| rain[y * 12 + from - 12..][..long].iter().sum::<f64>() / long as f64).collect() };
    let warm = |months: [usize; 3]| maths::sqrt((0..years as usize).flat_map(|y| months.map(|m| by_month[y * 12 + m].1)).map(|x| x * x).sum::<f64>() / (years as f64 * 3.0));
    // South of the equator the seasons are turned round.
    let mean = |m: usize| some.iter().map(|t| land.tracts[*t].warmth_c[m] as f64).sum::<f64>();
    let south = mean(0) > mean(6);
    let (summer, winter) = if south { ([0, 1, 11], [5, 6, 7]) } else { ([5, 6, 7], [0, 1, 11]) };
    let ten: Vec<f64> = (1..years as usize).map(|y| by_month[y * 12 - if south { 9 } else { 3 }..][..10].iter().map(|m| m.1).sum::<f64>() / 10.0).collect();
    println!("\nThe sky over the region (England and Wales 1766 to 1850, central England 1750 to 1850):");
    println!("  a month's rain strays by {:.2} of the usual (0.38 to 0.52), October to July by {:.2} (0.13), March to July by {:.2} (0.21); a month and the next go together at {:.2} (0.0)", swing(&rain), swing(&stretch(9, 10)), swing(&stretch(14, 5)), alike(&rain[..rain.len() - 1], &rain[1..]));
    println!("  a month's warmth strays by {:.2} degrees in a month of summer (1.0 to 1.3) and {:.2} in one of winter (1.5 to 2.0), the ten months before the harvest is in together by {:.2} (0.68)", warm(summer), warm(winter), maths::sqrt(ten.iter().map(|x| x * x).sum::<f64>() / ten.len().max(1) as f64));
}

/// Barley at Rothamsted: one plot dunged every year since 1852, one from 1852 to 1871 and never again,
/// one never.
fn hoosfield(facts: &facts::Catalogue, given: &Givens) -> Result<(), String> {
    let barley = facts.crops.iter().find(|(_, c)| c.name == "barley").map(|(id, _)| id).ok_or("there is no barley")?;
    const DUNG_T_HA: f64 = 35.0;
    let (years, after) = (20usize, 30usize);
    let always = dunged(facts, given, barley, DUNG_T_HA, years + after, 0);
    let once = dunged(facts, given, barley, DUNG_T_HA, years, after);
    let never = always[0];
    println!("Barley, 35 t of dung a hectare every year, or for twenty years and then no more; tonnes a hectare.");
    println!("Never dunged: {never:.2} (Rothamsted 1.1 in 2008-15). Dunged for 50 years: {:.2}, for ten: {:.2}, so much more after 50 years: {:.0} in 100.", always[years + after], always[10], 100.0 * (always[years + after] / always[10] - 1.0));
    println!("\n{:<34}{:>14}{:>14}", "years after the last dung", "here, in 100", "Rothamsted");
    // Hall 1905, table XXXII: year by year from 1872 to 1876, then by fives.
    let read: [(usize, usize, f64); 10] = [(1, 1, 94.0), (2, 2, 79.0), (3, 3, 71.0), (4, 4, 68.0), (5, 5, 65.0), (6, 10, 54.0), (11, 15, 53.0), (16, 20, 50.0), (21, 25, 48.0), (26, 30, 42.0)];
    for (a, b, there) in read {
        let of = |list: &[f64]| (a..=b).map(|y| list[years + y]).sum::<f64>() / (b - a + 1) as f64;
        println!("{:<34}{:>14.0}{there:>14.0}", if a == b { format!("{a}") } else { format!("{a} to {b}") }, 100.0 * of(&once) / of(&always));
    }
    println!("{:<34}{:>14.0}{:>14}", "never dunged, beside it", 100.0 * never / always[years + 15], "21 to 26");
    Ok(())
}
