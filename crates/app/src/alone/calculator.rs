//! Everything that can be made and out of what, written for a page on which somebody follows a good down to the
//! ground (`tools/calculator`). The page reckons amounts; what is cheapest in which year is worked out here.

use super::json;
use super::matter::{known_by, terms};
use super::planet::save;
use base::*;
use facts::{Catalogue, Measure};
use matter::{Bill, LaidOpen, Step};
use serde::Serialize;
use std::collections::BTreeMap;
use std::path::Path;
use ui::Words;

const FROM: i32 = calendar::FIRST_YEAR;
const TO: i32 = 2040;
const EVERY: usize = 5;
/// Dots on each side of a small picture, and how many stand in a row.
const DOTS: usize = 72;
const ACROSS: usize = 26;

/// The same thing in one year after another: from which of the years, and then for each.
type InYears<T> = (usize, Vec<Option<T>>);
type Of = Vec<(u32, f64)>;

#[derive(Serialize)]
struct Page {
    version: &'static str,
    years: Vec<i32>,
    year_hours: f64,
    goods: Vec<GoodLine>,
    trades: Vec<Named>,
    ideas: Vec<IdeaLine>,
    materials: Vec<String>,
    sources: Vec<String>,
    steps: Vec<StepLine>,
    builds: Vec<BuildLine>,
    turners: Vec<Vec<TurnerLine>>,
    fodder: Of,
    icons: Icons,
}
/// The pictures stand in this order: goods, builds, trades.
#[derive(Serialize)]
struct Icons { dots: usize, across: usize }
#[derive(Serialize)]
struct Named { key: String, name: String }
#[derive(Serialize)]
struct IdeaLine { name: String, year: i32 }
#[derive(Serialize)]
struct GoodLine { key: String, name: String, tip: String, family: String, unit: &'static str, tonnes: f64, mj: f64, mark: Mark, wikipedia: Option<String>, old: bool, hours: InYears<f64> }
#[derive(Serialize)]
struct StepLine {
    key: String,
    name: String,
    gives: Of,
    takes: Of,
    wears: Of,
    hours: Of,
    heat_mj: f64,
    heat_c: f64,
    fuels: Vec<u32>,
    power: f64,
    electric: f64,
    fodder: f64,
    plant: Option<(u32, f64)>,
    hectares: f64,
    rough: bool,
    water_m3: f64,
    waste_t: f64,
    digs: bool,
    lies: Option<[f64; 4]>,
    ideas: Vec<u32>,
    mark: Option<Mark>,
    source: Option<u32>,
    /// Hours of common work in one of its main good.
    whole: InYears<f64>,
    /// Where it gives several goods, what part of the cost each bears.
    shares: Option<InYears<Vec<f64>>>,
}
#[derive(Serialize)]
struct BuildLine {
    key: String,
    name: String,
    kind: String,
    hours: Of,
    crew: Of,
    hectares: f64,
    months: f64,
    sizes: [f64; 2],
    ideas: Vec<u32>,
    mark: Mark,
    parts: Vec<PartLine>,
    year: InYears<f64>,
}
#[derive(Serialize)]
struct PartLine { name: String, ways: BTreeMap<usize, WayLine>, chosen: InYears<usize> }
#[derive(Serialize)]
struct WayLine { material: Option<u32>, goods: Of, hours: Of, power: f64, years: f64 }
#[derive(Serialize)]
struct TurnerLine { good: Option<u32>, wears: f64, eats: Of, heat_mj: f64, fuels: Vec<u32>, minding: f64, whole: f64 }

/// Each of a list on one of four threads, and the answers in the order of the list.
fn side_by_side<A: Sync, B: Send>(all: &[A], each: impl Fn(&A) -> B + Sync) -> Vec<B> {
    let each = &each;
    std::thread::scope(|s| {
        let parts: Vec<_> = all.chunks(all.len().div_ceil(4).max(1)).map(|part| s.spawn(move || part.iter().map(each).collect::<Vec<B>>())).collect();
        parts.into_iter().flat_map(|p| p.join().expect("a thread that wrote for the calculator stopped")).collect()
    })
}

/// Five figures are more than any of the facts has.
fn short(x: f64) -> f64 { format!("{x:.4e}").parse().unwrap_or(x) }
fn rough(x: f64) -> f64 { format!("{x:.2e}").parse().unwrap_or(x) }
fn of<I: Id>(list: &[(I, f64)]) -> Of { list.iter().map(|(i, n)| (i.index() as u32, short(*n))).collect() }
fn only<I: Id>(list: &[(I, f64)]) -> Vec<u32> { list.iter().map(|(i, _)| i.index() as u32).collect() }

fn in_years<T>(many: usize, each: impl Fn(usize) -> Option<T>) -> InYears<T> {
    let first = (0..many).find(|y| each(*y).is_some()).unwrap_or(many);
    (first, (first..many).map(each).collect())
}

fn unit(measure: Measure) -> &'static str {
    match measure {
        Measure::Tonne => "t",
        Measure::Piece => "",
        Measure::CubicMetre => "m³",
        Measure::Mwh => "MWh",
        Measure::Hour => "h",
        Measure::Journey => "journeys",
        Measure::Month => "months",
        Measure::TonneKm => "t km",
        Measure::Night => "nights",
    }
}

/// Two steps with one such name are the same in two years.
fn key(all: &Catalogue, s: &Step) -> String {
    match s.recipe {
        Some(r) => all.recipes[r].name.clone(),
        None => format!("{}.{}", all.goods[s.gives[0].0].name, s.called),
    }
}

pub(crate) fn write(all: &Catalogue, words: &Words, folder: &Path) -> Result<(), String> {
    let years: Vec<i32> = (FROM..=TO).step_by(EVERY).collect();
    let terms = terms();
    let laid: Vec<LaidOpen> = side_by_side(&years, |y| matter::laid_open(all, &known_by(all, *y), &terms));
    let name = |what: Arg| screens::called(words, all, &what);
    let known_since = |ids: Vec<IdeaId>| {
        let mut ids: Vec<IdeaId> = ids;
        ids.sort_unstable_by_key(|i| (all.ideas[*i].year, *i));
        ids.dedup();
        ids.into_iter().map(|i| i.index() as u32).collect::<Vec<_>>()
    };

    let mut found: BTreeMap<String, Vec<Option<&Step>>> = BTreeMap::new();
    for (n, l) in laid.iter().enumerate() {
        for s in &l.steps { found.entry(key(all, s)).or_insert_with(|| vec![None; years.len()])[n] = Some(s); }
    }
    let steps: Vec<StepLine> = found
        .iter()
        .map(|(key, each)| {
            let s = each.iter().rev().flatten().next().expect("a step is found in some year");
            let r = s.recipe.map(|r| &all.recipes[r]);
            StepLine {
                key: key.clone(),
                name: s.recipe.map_or_else(String::new, |r| name(Arg::Recipe(r))),
                gives: of(&s.gives),
                takes: of(&s.takes),
                wears: of(&s.wears),
                hours: of(&s.hours),
                heat_mj: short(s.heat_mj),
                heat_c: r.map_or(0.0, |r| r.heat_c),
                fuels: only(&s.fuels),
                power: short(s.power_kwh),
                electric: short(s.electric_kwh),
                fodder: short(s.fodder_t),
                plant: s.plant.map(|(b, n)| (b.index() as u32, short(n))),
                hectares: short(s.hectares),
                rough: s.rough,
                water_m3: r.map_or(0.0, |r| short(r.water_m3)),
                waste_t: r.map_or(0.0, |r| short(r.waste_t)),
                digs: r.is_some_and(|r| r.digs.is_some()),
                lies: r.and_then(|r| r.lies).map(|l| [l.from_m, l.to_m, l.from_grade, l.to_grade]),
                ideas: known_since(r.map_or(Vec::new(), |r| r.knows.iter().chain(r.plant.iter().flat_map(|b| &all.builds[*b].knows)).copied().collect())),
                mark: r.map(|r| r.mark),
                source: r.map(|r| r.told),
                whole: in_years(years.len(), |y| each[y].and_then(|s| s.whole).map(short)),
                shares: (s.gives.len() > 1).then(|| in_years(years.len(), |y| each[y].filter(|s| s.whole.is_some()).map(|s| s.shares.iter().map(|x| rough(*x)).collect()))),
            }
        })
        .collect();

    let bill = |id: BuildId, y: usize| -> Option<&Bill> { laid[y].builds.iter().find(|b| b.0 == id).map(|b| &b.1) };
    let builds: Vec<BuildLine> = all
        .builds
        .iter()
        .map(|(id, b)| {
            let last = (0..years.len()).rev().find_map(|y| bill(id, y));
            let part = |n: usize, p: &facts::BuildPart| {
                let mut ways = BTreeMap::new();
                for w in (0..years.len()).filter_map(|y| Some(&bill(id, y)?.parts[n])) {
                    ways.entry(w.way).or_insert_with(|| WayLine { material: w.material.map(|m| m.index() as u32), goods: of(&w.goods), hours: of(&w.hours), power: short(w.power_kwh), years: short(w.years) });
                }
                PartLine { name: p.name.clone(), ways, chosen: in_years(years.len(), |y| Some(bill(id, y)?.parts[n].way)) }
            };
            BuildLine {
                key: b.name.clone(),
                name: name(Arg::Build(id)),
                kind: format!("{:?}", b.kind).to_lowercase(),
                hours: last.map_or(Vec::new(), |l| of(&l.hours)),
                crew: last.map_or(Vec::new(), |l| of(&l.crew)),
                hectares: last.map_or(0.0, |l| short(l.hectares)),
                months: b.months,
                sizes: b.sizes,
                ideas: known_since(b.knows.clone()),
                mark: b.mark,
                parts: b.parts.iter().enumerate().map(|(n, p)| part(n, p)).collect(),
                year: in_years(years.len(), |y| bill(id, y)?.year.map(short)),
            }
        })
        .collect();

    let turners = laid
        .iter()
        .map(|l| {
            let mut can: Vec<TurnerLine> = l
                .turners
                .iter()
                .filter_map(|t| Some(TurnerLine { good: t.good.map(|g| g.index() as u32), wears: short(t.wears), eats: of(&t.eats), heat_mj: short(t.heat_mj), fuels: only(&t.fuels), minding: short(t.minding), whole: short(t.whole?) }))
                .collect();
            can.sort_by(|a, b| a.whole.total_cmp(&b.whole));
            can
        })
        .collect();

    let goods = all
        .goods
        .iter()
        .map(|(id, g)| {
            let tip = format!("tip.good.{}", g.name);
            GoodLine {
                key: g.name.clone(),
                name: name(Arg::Good(id)),
                tip: if words.has(&tip) { words.get(&tip).to_string() } else { String::new() },
                family: g.family.clone(),
                unit: unit(g.measure),
                tonnes: g.weight_t,
                mj: g.burns.map_or(0.0, |b| b.mj),
                mark: g.mark,
                wikipedia: g.wikipedia.clone(),
                old: g.left_of.is_some(),
                hours: in_years(years.len(), |y| laid[y].goods[id.index()].map(short)),
            }
        })
        .collect();

    let page = Page {
        version: env!("CARGO_PKG_VERSION"),
        year_hours: terms.year_hours,
        goods,
        trades: all.trades.iter().map(|(id, t)| Named { key: t.name.clone(), name: name(Arg::Trade(id)) }).collect(),
        ideas: all.ideas.iter().map(|(id, i)| IdeaLine { name: name(Arg::Idea(id)), year: i.year }).collect(),
        materials: all.materials.ids().map(|id| words.get(&format!("material.{}", all.materials[id].name)).to_string()).collect(),
        sources: all.told.iter().map(|t| t.source.clone()).collect(),
        fodder: laid.last().map_or(Vec::new(), |l| of(&l.fodder)),
        steps,
        builds,
        turners,
        icons: Icons { dots: DOTS, across: ACROSS },
        years,
    };
    let bad = |e: json::Bad| e.to_string();
    json::file(&folder.join("matter.json"), &page).map_err(bad)?;

    let keys = all.goods.rows().iter().map(|g| format!("good.{}", g.name)).chain(all.builds.rows().iter().map(|b| format!("build.{}", b.name))).chain(all.trades.rows().iter().map(|t| format!("trade.{}", t.name)));
    let keys: Vec<String> = keys.collect();
    let small: Vec<Vec<u8>> = side_by_side(&keys, |k| drawn::pictures::find(k).map_or_else(Vec::new, |n| drawn::pictures::paint(n, DOTS as u32)));
    let (wide, high) = (ACROSS * DOTS, keys.len().div_ceil(ACROSS) * DOTS);
    let mut sheet = vec![0u8; wide * high * 4];
    for (n, dots) in small.iter().enumerate() {
        let (x, y) = (n % ACROSS * DOTS, n / ACROSS * DOTS);
        for (row, line) in dots.chunks(DOTS * 4).enumerate() {
            let at = ((y + row) * wide + x) * 4;
            sheet[at..at + line.len()].copy_from_slice(line);
        }
    }
    save(&folder.join("icons.rgba"), &sheet)?;
    println!("{} goods, {} steps, {} builds in {} years, and {} pictures on a sheet of {wide} by {high}", page.goods.len(), page.steps.len(), page.builds.len(), page.years.len(), keys.len());
    Ok(())
}
