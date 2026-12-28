//! Goes over many planets for a region that holds two lands with a wide sea between them, so that one of
//! them can be an old country and the other empty (`--old`). What it finds is said in the words that `run` takes.

use super::Command;
use super::args::Args;
use super::planet::climate;
use super::setup::{self, setup_help, shelf, work_out};
use crate::pace::now;
use base::*;
use facts::Catalogue;
use planet::{Settings, Shore, Shores, ShoresAsk};

pub(crate) const SHORES: Command = Command {
    name: "shores",
    short: "looks for regions with two lands and a wide sea between them",
    help: concat!(
        "
iso-run shores: goes over many planets, and many rectangles on each, and lists those with exactly two
large lands in them, each with at least 35 in 100 of the ground, a wide sea between them wherever
one measures, and next to no islands. Best are those where both have farmland under a sky for grain,
and one of them has coal, iron, limestone and salt as well. That one is named first: it is meant to be the old country.

  iso-run shores --quick --numbers 1,40
  iso-run shores --quick --numbers 1,40 --set land=0.3 --set plates=12 --land 8000,16000

  --numbers FROM,TO   the planets, by their numbers (default 1,24)
  --land LEAST,MOST   square kilometres of both lands together (default 9000,20000). A year of
                      England's land in 1750 had 44 people to each
  --apart KM          the least sea between them (default 60)
  --most N            how many are listed (default 12)
  --count N           for so many of the best the land is cut, and counted how many people each shore
                      could feed as the calendar begins (default 6). Their planets are kept on the shelf
  --keep              keeps every planet that is gone over, some 30 megabytes each if it is a coarse one, so that
                      the next search takes a second for each and not ten

Of what follows only --facts, --shelf, --quick and --set are of use here.
",
        setup_help!()
    ),
    run,
};

/// Kinds of ground an industry asks for, each by every ore that would do, and how much it matters beside the others.
const GROUNDS: [(&str, &[&str], f64); 5] = [
    ("coal", &["black_coal", "coking_coal"], 3.0),
    ("iron", &["hematite", "magnetite", "siderite", "limonite"], 3.0),
    ("limestone", &["limestone"], 1.0),
    ("salt", &["rock_salt"], 1.0),
    ("fireclay", &["fireclay"], 0.5),
];
const GRAIN: [&str; 4] = ["wheat", "barley", "rye", "oats"];

struct Place { settings: Settings, shores: Shores }

fn run(args: &mut Args) -> Result<(), String> {
    let facts = work_out(args)?.catalogue;
    let shelf = shelf(args)?;
    let numbers = args.numbers("numbers")?.unwrap_or(vec![1.0, 24.0]);
    let [first, last] = numbers[..] else { return Err("--numbers wants FROM,TO".to_string()) };
    let land = args.numbers("land")?.unwrap_or(vec![9_000.0, 20_000.0]);
    let [least, most_land] = land[..] else { return Err("--land wants LEAST,MOST in square kilometres".to_string()) };
    let apart_km = args.number("apart", 60.0)?;
    let most = args.number("most", 12usize)?;
    let count = args.number("count", 6usize)?;
    let keep = args.flag("keep");
    let settings = setup::settings(args)?;
    args.done()?;

    let ore = |names: &[&str]| -> Vec<OreId> { names.iter().filter_map(|n| facts.find.ore.get(*n).copied()).collect() };
    let ask = ShoresAsk {
        land_km2: [least, most_land],
        apart_km,
        grain: facts.crops.iter().filter(|(_, c)| GRAIN.contains(&c.name.as_str())).map(|c| c.0).collect(),
        grounds: GROUNDS.iter().map(|(_, names, worth)| (ore(names), *worth)).collect(),
        most: 3,
    };
    let begun = now();
    let mut all: Vec<Place> = Vec::new();
    for seed in first as u64..=last as u64 {
        let settings = Settings { seed, ..settings.clone() };
        let at = now();
        let planet = match setup::on_the_shelf(&settings, &shelf)? { Some(p) => p, None => planet::make(&settings, &matter::Here::default(), &facts, &planet::Alone) };
        let planet = if keep { setup::kept(planet, &shelf)? } else { planet };
        let made = at.elapsed().as_secs_f64();
        let found = planet.shores(&facts, &ask);
        let best = found.first().map_or("nothing".to_string(), |s| format!("{} places, the best worth {:.2}", found.len(), s.worth));
        eprintln!("planet {seed}: {best} ({made:.1} s to make, {:.1} s to look through)", at.elapsed().as_secs_f64() - made);
        all.extend(found.into_iter().map(|shores| Place { settings: settings.clone(), shores }));
    }
    all.sort_by(|a, b| b.shores.worth.total_cmp(&a.shores.worth).then(a.settings.seed.cmp(&b.settings.seed)));
    all.truncate(most);
    println!("{} places, after {:.0} s. The land meant to be old is named first.", all.len(), begun.elapsed().as_secs_f64());
    for (n, p) in all.iter().enumerate() {
        println!("\n{}. worth {:.2}: two lands {:.0} km apart where they come nearest; {:.0} km² of islands beside them", n + 1, p.shores.worth, p.shores.apart_km, p.shores.others_km2);
        println!("   {}", line(p));
        let feeds = if n < count { Some(feeds(p, &shelf, &facts)?) } else { None };
        for (i, shore) in p.shores.lands.iter().enumerate() { tell(shore, ["old", "empty"][i], feeds.map(|f| f[i]), &facts); }
    }
    Ok(())
}

/// The words after `iso-run run` that begin a game there.
fn line(p: &Place) -> String {
    let (s, m) = (&p.settings, p.shores.region.middle);
    let mut text = format!("--number {}", s.seed);
    for k in planet::knobs() {
        let value = (k.get)(s);
        if value == k.usual { continue; }
        if k.name == "spacing_km" && value == setup::COARSE_KM { text.push_str(" --quick"); } else { text.push_str(&format!(" --set {}={value}", k.name)); }
    }
    let old = p.shores.lands[0].at;
    format!("{text} --region {:.2},{:.2},{:.0},{:.0} --old {:.2},{:.2}", m.lat, m.lon, p.shores.wide_km, p.shores.tall_km, old.lat, old.lon)
}

/// How many people each of the lands feeds with what is known as the calendar begins, by the sum of the first day.
fn feeds(p: &Place, shelf: &game::Shelf, facts: &Catalogue) -> Result<[f64; 2], String> {
    let planet = match setup::on_the_shelf(&p.settings, shelf)? { Some(there) => there, None => setup::keep_it(planet::make(&p.settings, &matter::Here::default(), facts, &planet::Alone), shelf)? };
    let region = &p.shores.region;
    let land = land::Land::cut(&planet, region, facts);
    let of = |s: &Shore| region.to_spot(s.at.way(), planet.settings.radius_km).map_or(0.0, |at| world::almanac::feeds(&land, facts, at));
    Ok([of(&p.shores.lands[0]), of(&p.shores.lands[1])])
}

fn tell(s: &Shore, name: &str, feeds: Option<f64>, facts: &Catalogue) {
    let feeds = feeds.map_or(String::new(), |f| format!("; feeds {:.0},000 people, {:.0} to the km²", f / 1000.0, f / s.km2));
    println!("   {name:<6} {:.0} km² at {:.2},{:.2}, as good as {:.0} km² of the best grain land{feeds}", s.km2, s.at.lat, s.at.lon, s.farm_km2);
    println!("          sky: {}", s.climates.iter().take(4).map(|(c, x)| format!("{} {:.0}%", climate(*c), x * 100.0)).collect::<Vec<_>>().join(", "));
    let one = |(ore, share, tonnes): &(OreId, f64, f64)| format!("{} ({:.0}% of the land, {:.0} Mt)", facts.ores[*ore].name, share * 100.0, tonnes / 1.0e6);
    let of = |i: usize| s.ores.iter().filter(|o| GROUNDS[i].1.contains(&facts.ores[o.0].name.as_str())).map(one).collect::<Vec<_>>();
    for (i, g) in GROUNDS.iter().enumerate() {
        let list = of(i);
        println!("          {:<9} {}", g.0, if list.is_empty() { "none".to_string() } else { list.join(", ") });
    }
    let rest: Vec<String> = s.ores.iter().filter(|o| facts.ores[o.0].key_ground && !GROUNDS.iter().any(|g| g.1.contains(&facts.ores[o.0].name.as_str()))).map(one).collect();
    if !rest.is_empty() { println!("          beside    {}", rest.join(", ")); }
}
