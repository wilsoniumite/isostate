//! A planet counted, with the Earth beside it: `iso-run look --counts`.
//!
//! The Earth's figures are for looking at. A planet is not made to meet them: where the two
//! are far apart, somebody asks what the Earth does that the making leaves out.

use facts::Catalogue;
use planet::{Counted, Planet};

/// What lies open, by how it came about. Hartmann and Moosdorf's map of the world's rocks
/// (2012) has 64 parts in 100 laid down (a third of that lime, a third of it still loose),
/// 13 baked, 7 risen molten, 6 lava, and 10 under water and ice. Counted without those ten.
const EARTH_OPEN: [(&str, f64); 6] = [("granite and gneiss", 15.0), ("baked", 7.0), ("lava", 7.0), ("lime", 14.0), ("mud, sand, salt", 34.0), ("loose", 23.0)];
/// Page 3 of the design, for coal the old coalfields.
const EARTH_COAL: f64 = 4.0;
/// `comparison/planet.md`: the Earth without its ice sheets.
const EARTH_UNDER_200: f64 = 30.0;
const EARTH_MIDDLE_M: f64 = 376.0;
const EARTH_OVER_2000: f64 = 5.9;
/// Messager and others 2016, without the ice sheets' ground.
const EARTH_LAKES: f64 = 2.0;

pub(crate) fn print(planet: &Planet, facts: &Catalogue) {
    let c = planet.count(facts);
    let of = |x: f64| x * 100.0;
    println!("\nCounted: {:.0} square kilometres of land, parts in a hundred of it", c.land_km2);
    println!("  {:<22} {:>7} {:>12} {:>7}", "rock", "open", "under loose", "Earth");
    for (i, (name, earth)) in EARTH_OPEN.iter().enumerate() { println!("  {name:<22} {:>7.1} {:>12.1} {earth:>7.0}", of(c.open[i]), of(c.solid[i])); }
    let laid = |x: &[f64; 6]| of(x[3] + x[4] + x[5]);
    println!("  {:<22} {:>7.1} {:>12.1} {:>7.0}", "laid down, all", laid(&c.open), laid(&c.solid), 71.0);
    println!("  each: {}", c.rocks.iter().map(|(r, x)| format!("{} {:.1}", facts.rocks[*r].name, of(*x))).collect::<Vec<_>>().join(", "));
    println!("  soft rock is {:.0} m thick in the mean, {:.0} m in the middle (the Earth's lands: about 1,800 in the mean)", c.soft_m, c.soft_middle_m);
    println!("  limestone, chalk or marble within 30 m {:.1}, 100 m {:.1}, 500 m {:.1}", of(c.lime[0]), of(c.lime[1]), of(c.lime[2]));
    ground(&c);
    ores(&c, facts);
    ages(&c);
}

fn ground(c: &Counted) {
    println!("\n  ground                    here   Earth");
    println!("  under 200 m            {:>7.1} {EARTH_UNDER_200:>7.0}", c.under[1] * 100.0);
    println!("  over 2,000 m           {:>7.1} {EARTH_OVER_2000:>7.1}", (1.0 - c.under[4]) * 100.0);
    println!("  middle height, m       {:>7.0} {EARTH_MIDDLE_M:>7.0}", c.middle_m);
    println!("  highest, m             {:>7.0}", c.highest_m);
    println!("  level (under 1 in 100) {:>7.1}", c.level * 100.0);
    println!("  steep (over 1 in 10)   {:>7.1}", c.steep * 100.0);
    println!("  high and level         {:>7.1}           over 300 m, leaning less than 1 in 50", c.high_plain * 100.0);
    println!("  lakes                  {:>7.1} {EARTH_LAKES:>7.1}", c.lakes * 100.0);
    println!("  canyons, km            {:>7.0}           rivers with level ground 200 m above them", c.canyon_km);
    for (at, km, deep) in &c.canyons { println!("    {km:.0} km round {:.2},{:.2}, {deep:.0} m deep", at.lat, at.lon); }
    println!("  largest river, m³ a s  {:>7.0}", c.largest_river);
    println!("  under 100, 200, 500, 1,000, 2,000, 3,000 m: {}", c.under.iter().map(|u| format!("{:.0}", u * 100.0)).collect::<Vec<_>>().join(", "));
}

fn ores(c: &Counted, facts: &Catalogue) {
    println!("\n  within reach of a pit   beds  of the land   hoped for");
    let coals = ["black_coal", "coking_coal", "brown_coal", "anthracite"];
    let mut coal = 0.0;
    for (ore, beds, share) in &c.ores {
        let o = &facts.ores[*ore];
        let hoped: f64 = o.formed.iter().map(|f| f.share).sum();
        if coals.iter().any(|k| facts.find.ore.get(*k) == Some(ore)) { coal += share; }
        println!("  {:<20} {beds:>7} {:>13.2} {:>11.2}{}", o.name, share * 100.0, hoped * 100.0, if *beds == 0 { "   none" } else { "" });
    }
    println!("  coal of all kinds, one over the other counted twice: {:.2}, page 3 says {EARTH_COAL:.0}", coal * 100.0);
}

fn ages(c: &Counted) {
    println!("\n  what each age did to the ground that is land today");
    println!("  age   shallow sea   swamp  desert  range or fire   rock taken off, m   lime, mud and sand left, m");
    for (i, a) in c.ages.iter().enumerate() {
        println!("  {i:>3} {:>13.1} {:>7.1} {:>7.1} {:>14.1} {:>19.0} {:>12.0} {:>13.0}", a.sea * 100.0, a.swamp * 100.0, a.desert * 100.0, a.range * 100.0, a.cut_m, a.lime_left_m, a.mud_left_m);
    }
}
