//! A planet without an economy: made, looked at, and photographed.

use super::Command;
use super::args::Args;
use super::names::Plain;
use super::setup::{self, setup_help, shelf, work_out};
use crate::carried;
use base::*;
use draw::{Frame, Painter, Quality, Sheet, Shown};
use facts::Catalogue;
use planet::{Climate, LatLon, Planet, Region, Water};
use scene::ball::{BallEye, BallLayer};
use std::path::Path;
use std::sync::Arc;
use ui::Words;

pub(crate) const MAKE: Command = Command {
    name: "planet",
    short: "makes a planet and keeps it",
    help: concat!(
        "
iso-run planet: makes a planet, keeps it on the shelf, and says how long each part of the
making took.

  iso-run planet --number 7 --set land=0.5
",
        setup_help!()
    ),
    run: |args| {
        let words = carried::words("en")?;
        let facts = work_out(args)?.catalogue;
        let shelf = shelf(args)?;
        let planet = setup::planet(args, &shelf, &facts, &words)?;
        args.numbers("region")?;
        setup::leaves_the_beginning(args)?;
        args.done()?;
        about(&planet, &facts, &words);
        Ok(())
    },
};

pub(crate) const LOOK: Command = Command {
    name: "look",
    short: "says what a planet, a place or a region is like, and takes its picture",
    help: concat!(
        "
iso-run look: what a planet is like: its land, its ages, its ores, and the region it offers.

  iso-run look --number 7 --picture globe.png --layer climate
  iso-run look --number 7 --at 48.5,-3

  --at LAT,LON         what one place is like, with the rock below it
  --picture FILE       a picture of the globe, with the region drawn on it
  --bare               without the region, and near enough to fill the picture
  --layer NAME         ground (the default), height, climate, rock, plates, ice, swamps,
                       crust, rivers, or an ore by its name
  --flat               as a flat map
  --age N              as it was at the end of an age
  --size WIDE,HIGH     of the picture (default 1280,800)
  --counts             counts its rock by kind, soft rock and every ore within reach, its
                       heights, level ground and steep, with the Earth beside it
  --settings           lists every setting of a planet with its ends
",
        setup_help!()
    ),
    run: look,
};

pub(crate) const READY: Command = Command {
    name: "ready",
    short: "makes the planets that come with the game, for a packed copy",
    help: "
iso-run ready: makes the planets that come with the game and puts them into a folder `planets`,
where a packed copy of the game finds them beside itself. Each takes a minute or two. One that is
there already is left as it is.

  iso-run ready --to \"target/packed/Isolated State\"

  --to FOLDER          the folder with the program in it
  --only NAME          only the one of this name, such as Averil
",
    run: |args| {
        let words = carried::words("en")?;
        let facts = work_out(args)?.catalogue;
        let to = args.text("to")?.ok_or("--to FOLDER: where shall they go?")?;
        let only = args.text("only")?;
        args.done()?;
        let shelf = game::Shelf { folder: to.into() };
        let there = shelf.planets();
        for (key, settings) in screens::ready_planets() {
            let name = words.get(&key).to_string();
            if only.as_ref().is_some_and(|o| !o.eq_ignore_ascii_case(&name)) || there.iter().any(|p| p.name == name && p.seed == settings.seed) { continue; }
            eprintln!("{name}");
            let mut planet = planet::make(&settings, &matter::Here::default(), &facts, &super::names::Telling::new(Plain { words: &words, facts: &facts, board: None }));
            planet.name = name;
            let path = shelf.keep_planet(&planet).map_err(|e| e.to_string())?;
            println!("{}", path.display());
        }
        Ok(())
    },
};

fn look(args: &mut Args) -> Result<(), String> {
    let words = carried::words("en")?;
    if args.flag("settings") {
        args.done()?;
        for k in planet::knobs() {
            println!("{:<18} {:>8} to {:<8} usually {:<8} {}", k.name, k.lo, k.hi, k.usual, words.get(&format!("planet.knob.{}", k.name)));
        }
        return Ok(());
    }
    let facts = work_out(args)?.catalogue;
    let shelf = shelf(args)?;
    let planet = setup::planet(args, &shelf, &facts, &words)?;
    let region = setup::region(args, &planet, &facts)?;
    let at = args.numbers("at")?;
    let picture = args.text("picture")?;
    let layer = layer(&args.text("layer")?.unwrap_or("ground".to_string()), &facts)?;
    let flat = args.flag("flat");
    let bare = args.flag("bare");
    let counts = args.flag("counts");
    let age = args.text("age")?.map(|a| a.parse::<usize>().map_err(|e| format!("--age {a}: {e}"))).transpose()?;
    let size = args.numbers("size")?.unwrap_or(vec![1280.0, 800.0]);
    setup::leaves_the_beginning(args)?;
    args.done()?;
    if age.is_some_and(|a| a >= planet.ages.len()) { return Err(format!("this planet has {} ages, counted from 0", planet.ages.len())); }

    match at.as_deref() {
        None => {
            about(&planet, &facts, &words);
            offer(&planet, &region, &facts, &words);
            years_there(&planet, &region, &facts, &shelf);
        }
        Some([lat, lon]) => place(&planet, LatLon { lat: *lat, lon: *lon }, &facts),
        Some(_) => return Err("--at wants LAT,LON".to_string()),
    }
    if counts { super::counts::print(&planet, &facts); }
    let Some(file) = picture else { return Ok(()) };
    let [wide, high] = size[..] else { return Err("--size wants WIDE,HIGH".to_string()) };
    let middle = at.as_deref().map_or(region.middle, |a| LatLon { lat: a[0], lon: a[1] });
    let ball = Arc::new(scene::ball::ball(&planet, age, layer, if bare { 4.0 } else { 1.0 }, flat, 6.0, if bare { None } else { Some(&region) }));
    let eye = BallEye { at: middle, far_km: planet.settings.radius_km * if flat { 6.0 } else if bare { 2.35 } else { 2.6 }, flat, month: 6.0 };
    let mut painter = Painter::without_window(fine()).map_err(|e| e.0)?;
    let png = painter.picture(&Frame { what: Shown::Planet { ball: &ball, eye, next: None }, seconds: 0.0, air: 0.0, sheet: &Sheet { scale: 1.0, ..Default::default() } }, wide as u32, high as u32);
    save(Path::new(&file), &png)
}

/// Nobody waits for a picture taken by command, so it may cost what it likes.
pub(crate) fn fine() -> Quality { Quality { shadows: 4096, smooth_edges: 4, at_most: None, narrow_focus: false, grass_and_people: true } }

pub(crate) fn save(file: &Path, bytes: &[u8]) -> Result<(), String> {
    if let Some(folder) = file.parent().filter(|f| !f.as_os_str().is_empty()) { std::fs::create_dir_all(folder).map_err(|e| format!("{}: {e}", folder.display()))?; }
    std::fs::write(file, bytes).map_err(|e| format!("{}: {e}", file.display()))?;
    eprintln!("written: {}", file.display());
    Ok(())
}

fn layer(name: &str, facts: &Catalogue) -> Result<BallLayer, String> {
    Ok(match name {
        "ground" => BallLayer::Ground,
        "height" => BallLayer::Height,
        "climate" => BallLayer::Climate,
        "rock" => BallLayer::Rock,
        "plates" => BallLayer::Plates,
        "ice" => BallLayer::Ice,
        "swamps" => BallLayer::Swamps,
        "crust" => BallLayer::CrustAge,
        "rivers" => BallLayer::Rivers,
        ore => BallLayer::Ore(*facts.find.ore.get(ore).ok_or_else(|| super::names::unknown("layer or ore", ore, facts.find.ore.keys().cloned()))?),
    })
}

fn about(planet: &Planet, facts: &Catalogue, words: &Words) {
    let s = &planet.settings;
    println!("{}, number {}, {:.0} km from the middle to the surface", planet.name, s.seed, s.radius_km);
    let area: f64 = planet.net.area_km2.iter().map(|a| f64::from(*a)).sum();
    let share = |is: &dyn Fn(usize) -> bool| (0..planet.net.len()).filter(|p| is(*p)).map(|p| f64::from(planet.net.area_km2[p])).sum::<f64>() / area.max(1.0);
    println!("  {:.0} square kilometres in {} points", area, planet.net.len());
    println!("  sea {:.0}%, ice {:.0}%, lakes {}", share(&|p| planet.skin.water[p] == Water::Sea) * 100.0, share(&|p| planet.skin.water[p] == Water::Ice) * 100.0, planet.lakes.len());
    let highest = planet.skin.height.iter().copied().fold(f32::MIN, f32::max);
    let largest = planet.skin.flow.iter().copied().fold(0.0, f32::max);
    println!("  highest {highest:.0} m, largest river {largest:.0} cubic metres a second");

    let names = Plain { words, facts, board: None };
    println!("\nIts ages");
    for (i, age) in planet.ages.iter().enumerate() {
        let said: Vec<String> = age.said.iter().map(|s| names.say(s)).collect();
        println!("  {i:>2}  {:>6.0} million years ago  {}", age.million_years_ago, said.join(". "));
    }

    println!("\nWhat lies in the ground: beds, and millions of tonnes of clean ore");
    let mut beds: Vec<(usize, f64)> = vec![(0, 0.0); facts.ores.len()];
    for (_, bed) in planet.beds.iter() {
        if let Some(b) = beds.get_mut(bed.ore.0 as usize) {
            b.0 += 1;
            b.1 += bed.tonnes.iter().sum::<f64>() / 1.0e6;
        }
    }
    for (id, ore) in facts.ores.iter().filter(|(_, o)| !o.is_old()) {
        let (many, mt) = beds[id.0 as usize];
        println!("  {:<18} {many:>5}  {mt:>12.1}{}", ore.name, if many == 0 { "   none" } else { "" });
    }
}

fn offer(planet: &Planet, region: &Region, facts: &Catalogue, words: &Words) {
    let card = planet.card(region, facts);
    let names = Plain { words, facts, board: None };
    println!("\nThe region round {:.2}, {:.2}", region.middle.lat, region.middle.lon);
    println!("  {:.0} square kilometres, {:.0}% of them land; mean {:.0} m, highest {:.0} m", card.area_km2, card.land_share * 100.0, card.mean_m, card.highest_m);
    let climates: Vec<String> = card.climates.iter().map(|(c, share)| format!("{} {:.0}%", climate(*c), share * 100.0)).collect();
    println!("  climates: {}", climates.join(", "));
    let here: Vec<OreId> = card.ores.iter().filter(|o| o.1 > 0.0).map(|o| o.0).collect();
    println!("  ores in reach: {}", list(card.ores.iter().filter(|o| o.1 > 0.0).map(|(o, share)| format!("{} {:.0}%", facts.ores[*o].name, share * 100.0))));
    println!("  crops: {}", list(card.crops.iter().map(|c| facts.crops[*c].name.clone())));
    let never = matter::never_made(facts, &here, &card.crops);
    println!("  goods that can never be made here: {}", never.len());
    for (good, why) in &never { println!("    {:<24} {}", facts.goods[*good].name, names.say(why)); }
    for warning in card.warnings.iter().chain(&card.refused) { println!("  ! {}", names.say(warning)); }
}

/// What the page of beginnings says of a half settled region of 1750, by the games on this shelf.
fn years_there(planet: &Planet, region: &Region, facts: &Catalogue, shelf: &game::Shelf) {
    let card = planet.card(region, facts);
    let country = game::pace::Country::begins(card.area_km2 * card.land_share, &board::Beginning::default());
    let pace = game::Pace::of(&shelf.games());
    println!("  about {:.0} thousand people in 1750; a year takes {:.0} s then and {:.0} s in 1850 on this computer, the first hundred years {:.1} h", country.people / 1000.0, pace.after(&country, 0), pace.after(&country, 100), pace.years(&country, 100) / 3600.0);
    println!("  reckoned from {}", match pace.lived() { 0 => "how quick this computer is at the moment".to_string(), n => format!("{n} years of the games on this shelf") });
}

fn place(planet: &Planet, at: LatLon, facts: &Catalogue) {
    let p = planet.place(at);
    println!("At {:.2}, {:.2}: {:.0} m, {}, {:?}", at.lat, at.lon, p.height_m, climate(p.climate), p.water);
    let row = |v: &[f32; 12]| v.iter().map(|x| format!("{x:>5.0}")).collect::<String>();
    println!("  warmth, °C {}", row(&p.warmth));
    println!("  rain, mm   {}", row(&p.rain_mm));
    if p.flow > 0.0 { println!("  water passing: {:.1} cubic metres a second", p.flow); }
    println!("  rock from the surface down");
    for l in &p.layers { println!("    {:>6.0} to {:>6.0} m  {:<14} laid down in age {}", l.from_m, l.to_m, facts.rocks[l.rock].name, l.age); }
    for bed in &p.beds {
        let b = &planet.beds[*bed];
        println!("  ore: {} at {:.0} m, {:.1} m thick, {:.0}% clean", facts.ores[b.ore].name, b.top_m, b.thick_m, b.grade[1] * 100.0);
    }
}

fn list(all: impl Iterator<Item = String>) -> String {
    let all: Vec<String> = all.collect();
    if all.is_empty() { "none".to_string() } else { all.join(", ") }
}

pub(crate) fn climate(c: Climate) -> &'static str {
    match c {
        Climate::Ice => "ice",
        Climate::Tundra => "tundra",
        Climate::NorthernForest => "northern forest",
        Climate::Temperate => "temperate",
        Climate::DrySummer => "dry summers",
        Climate::Steppe => "steppe",
        Climate::ColdDesert => "cold desert",
        Climate::HotDesert => "hot desert",
        Climate::Savanna => "savanna",
        Climate::Monsoon => "monsoon",
        Climate::Rainforest => "rainforest",
    }
}
