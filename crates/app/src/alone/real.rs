//! Some real things, and what they come to by the game's own sums (design page 6: "Some thirty
//! real things serve as a check"). Nothing here is read by a game.
//!
//! Each is worked out by the very formulas and recipes that a region is built with, from the
//! size, the load and the stuff of the real thing, and set beside what that took. The sums
//! have to give roughly that: within three times. What lies further off is a fault to be
//! looked for in the formula, and never one to be hidden by a number chosen to fit.
//!
//! The pages of 23 December 2026 were read through a tool that answers questions about a page.

use base::*;
use facts::{Build, Catalogue, Does};
use matter::{Terms, Trial, TrialAnswer};

/// One of them. `real` and `source` are what was looked up.
struct Thing {
    what: &'static str,
    unit: &'static str,
    ours: Option<f64>,
    real: f64,
    mark: Mark,
    source: &'static str,
    how: String,
}

/// Where the earlier version had a figure from.
const LIST: &str = "the earlier version's list of thirty, which names no source";

/// Further off than this many times is a miss.
const ROUGHLY: f64 = 3.0;

pub(crate) fn print(facts: &Catalogue, terms: Terms) {
    let bench = Bench { facts, terms, costs: [1750, 1800, 1900, 1992].map(|y| (y, matter::costs_in_hours(facts, &known_by(facts, y), &terms))).to_vec() };
    println!("Real things beside what they come to here. A miss is off by more than {ROUGHLY} times.\n");
    println!("     {:<62} {:>10} {:>10} {:>6}", "", "here", "really", "times");
    let things = things(&bench);
    let mut misses = 0;
    for t in &things {
        let times = t.ours.map(|o| o / t.real);
        let good = times.is_some_and(|t| t.is_finite() && t < ROUGHLY && t > 1.0 / ROUGHLY);
        misses += usize::from(!good);
        println!("{} {:<62} {:>10} {:>10} {:>6}", if good { "    " } else { "MISS" }, format!("{}, {}", t.what, t.unit), t.ours.map_or("none".to_string(), figure), figure(t.real), times.map_or("·".to_string(), |t| format!("{t:.2}")));
        println!("       here: {}", t.how);
        println!("       really: {} ({})", t.source, sure(t.mark));
    }
    println!("\n{} of {} within {ROUGHLY} times.", things.len() - misses, things.len());
    sold_for(&bench);
    hours_of_goods(&bench);
}

fn known_by(facts: &Catalogue, year: i32) -> impl Fn(IdeaId) -> bool + '_ { move |i| facts.ideas.get(i).is_some_and(|i| i.year <= year) }

fn sure(mark: Mark) -> &'static str {
    match mark {
        Mark::Read => "read",
        Mark::ReadBefore => "read for the earlier version",
        Mark::WorkedOut => "worked out",
        Mark::Unchecked => "from memory",
        Mark::Chosen => "a guess",
    }
}

fn figure(n: f64) -> String {
    match n.abs() {
        x if x >= 100_000.0 => format!("{:.0} k", n / 1000.0),
        x if x >= 100.0 => format!("{n:.0}"),
        x if x >= 1.0 => format!("{n:.2}"),
        x if x >= 0.01 => format!("{n:.3}"),
        _ => format!("{n:.6}"),
    }
}

struct Bench<'a> {
    facts: &'a Catalogue,
    terms: Terms,
    costs: Vec<(i32, Table<GoodId, Option<f64>>)>,
}

impl Bench<'_> {
    /// So many tonnes of one stuff do this.
    fn of(&self, does: Does, stuff: &str, size: &[(&str, f64)]) -> Option<TrialAnswer> {
        let size = size.iter().map(|(name, n)| (name.to_string(), *n)).collect();
        matter::trial(self.facts, &Trial { does, size }).into_iter().find(|a| self.facts.materials[a.material].name == stuff)
    }
    fn tonnes(&self, does: Does, stuff: &str, size: &[(&str, f64)]) -> Option<f64> { self.of(does, stuff, size)?.tonnes }
    fn thick_mm(&self, does: Does, stuff: &str, size: &[(&str, f64)]) -> Option<f64> {
        self.of(does, stuff, size).filter(|a| a.tonnes.is_some()).map(|a| a.thick_m * 1000.0)
    }
    /// Kilograms in a cubic metre of a stuff.
    fn density(&self, stuff: &str) -> Option<f64> { self.facts.materials.rows().iter().find(|m| m.name == stuff).map(|m| m.density) }

    /// The way of making whose name begins so.
    fn recipe(&self, name: &str) -> Option<RecipeId> { self.facts.recipes.iter().find(|(_, r)| r.name.starts_with(name)).map(|(id, _)| id) }
    /// How much of a good goes into one of what a recipe is for.
    fn takes(&self, recipe: RecipeId, goods: &[&str]) -> f64 {
        let r = &self.facts.recipes[recipe];
        r.takes.iter().filter(|(g, _)| goods.contains(&self.facts.goods[*g].name.as_str())).map(|(_, n)| n).sum::<f64>() / r.makes[0].1
    }
    /// The cheapest known way to a good by a year, among those that take one of these, and an ore.
    fn cheapest(&self, good: &str, year: i32, with: &[&str]) -> Option<RecipeId> {
        let good = self.facts.good(good)?;
        let ways = matter::ways_in_hours(self.facts, &known_by(self.facts, year), &self.terms);
        let makes = self.facts.find.made_by[good].iter().copied().filter(|r| self.facts.recipes[*r].main() == good && self.takes(*r, with) > 0.0);
        let makes = makes.filter(|r| self.facts.recipes[*r].takes.iter().any(|(g, _)| self.facts.goods[*g].family == "ore"));
        makes.filter_map(|r| Some((ways[r]?, r))).min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, r)| r)
    }
    fn cost(&self, year: i32, good: GoodId) -> Option<f64> { self.costs.iter().find(|c| c.0 == year)?.1[good] }

    /// Hours in a thousand lumen hours, by the cheapest lamp or candle of a year.
    fn light(&self, year: i32) -> Option<f64> {
        let want = self.facts.want("light")?;
        let one = |id: &GoodId| {
            let g = &self.facts.goods[*id];
            let gives = g.serves.iter().find(|s| s.0 == want)?.1;
            let itself = self.cost(year, *id)? / if g.lasts_years > 0.0 { g.lasts_years } else { 1.0 };
            let uses: Option<f64> = g.uses.iter().map(|(u, n)| Some(self.cost(year, *u)? * n)).sum();
            Some((itself + uses?) / gives)
        };
        self.facts.find.serves[want].iter().filter_map(one).min_by(f64::total_cmp)
    }

    fn build(&self, name: &str) -> Option<(BuildId, &Build)> { let id = self.facts.build(name)?; Some((id, &self.facts.builds[id])) }
    /// Hours of common work in one of a build, everything in it, as in a year, of brick in lime
    /// where that will do.
    fn raised(&self, year: i32, name: &str) -> Option<matter::Raised> {
        let id = self.build(name)?.0;
        let brick = self.facts.materials.iter().find(|(_, m)| m.name == "brick_lime").map(|(id, _)| id);
        matter::builds_in_hours(self.facts, &known_by(self.facts, year), &self.terms, &[id], brick).pop()?
    }
    /// What its parts are made of, and how much each has of the hours.
    fn made_of(&self, what: &matter::Raised) -> String {
        let one = |(name, material, hours): &(String, Option<MaterialId>, f64)| format!("{name}{} {}", material.map_or(String::new(), |m| format!(" of {}", self.facts.materials[m].name)), figure(*hours));
        format!("{}; putting it up {}", what.parts.iter().map(one).collect::<Vec<_>>().join(", "), figure(what.work))
    }
    fn given(&self, key: &str) -> f64 { world::all_givens().iter().find(|g| g.key == key).map_or(0.0, |g| g.value) }
}

fn things(b: &Bench) -> Vec<Thing> {
    let facts = b.facts;
    // The cable of a hanging bridge pulls hardest at the towers: weight a metre, times span over
    // eight times the sag, and a little for the slope there. Its own weight works along the same
    // line, so it is a rope as long as that hanging straight down. It is 1.03 times the span long.
    let (span, sag) = (1280.0, 143.0);
    let hangs = span * span / (8.0 * sag) * maths::sqrt(1.0 + maths::pow(4.0 * sag / span, 2.0));
    let cables = b.tonnes(Does::Rope, "steel_rope", &[("pull_t", 29.0 * hangs), ("long_m", hangs), ("still", 1.0)]).map(|t| t / hangs * 1.03);

    let wall = |storeys: f64| b.thick_mm(Does::Wall, "brick_lime", &[("load_t_m", 4.5 * storeys), ("high_m", 3.5 * storeys), ("held_m", 3.5)]).map(|t| t / 1000.0);
    let plate = |stuff, across, long, bar| b.thick_mm(Does::Boiler, stuff, &[("across_m", across), ("long_m", long), ("bar", bar)]);

    // A tall frame: bays of six metres. Three floor beams and a girder to each, and one pillar a
    // storey, which on the middle floor carries half of all floors. Floors of 0.75 t a square metre.
    let bay = 36.0;
    let frame = |storeys: f64, stuff: &str| {
        let beam = b.tonnes(Does::Beam, stuff, &[("span_m", 6.0), ("load_t_m", 1.5)])?;
        let girder = b.tonnes(Does::Beam, stuff, &[("span_m", 6.0), ("load_t_m", 4.5)])?;
        let pillar = b.tonnes(Does::Pier, stuff, &[("high_m", 3.7), ("load_t", 0.75 * bay * storeys / 2.0)])?;
        Some((3.0 * beam + girder + pillar) / bay)
    };
    let concrete = || {
        let (_, block) = b.build("tower_block")?;
        let floors: f64 = block.parts.iter().find(|p| p.name == "floors")?.ways.first()?.goods.iter().map(|(g, n)| facts.goods[*g].weight_t * n).sum();
        let beam = b.tonnes(Does::Beam, "reinforced_concrete", &[("span_m", 8.0), ("load_t_m", 4.0)])?;
        let pillar = b.tonnes(Does::Pier, "reinforced_concrete", &[("high_m", 4.0), ("load_t", 300.0)])?;
        // The entry has 290 pillars and 300 beams to twenty floors of so many square metres.
        Some((floors + 300.0 * beam + 290.0 * pillar) / 2.4 / (block.floor_m2 * 20.0))
    };
    // A wheel between two sleepers bends the rail as an even load of twice its weight would. It
    // runs, so it knocks: half as much again.
    let rail = |stuff: &str, axle: f64| {
        let apart = 0.75;
        b.tonnes(Does::Beam, stuff, &[("span_m", apart), ("load_t_m", 2.0 * 1.5 * axle / 2.0 / apart)]).map(|t| t / apart * 1000.0)
    };
    let rope = || {
        // What a rope of 24 millimetres may lift, seven times over: that is when it breaks.
        let across: f64 = 0.024;
        let section = maths::PI / 4.0 * across * across;
        let one = b.tonnes(Does::Rope, "hemp_rope", &[("pull_t", 1.0), ("long_m", 1.0)])? * 1000.0 / b.density("hemp_rope")?;
        Some(section / one * 9.81 * 7.0)
    };
    let copper = b.tonnes(Does::Wire, "copper_wire", &[("amps", 13.0), ("long_m", 25.0), ("volts", 230.0), ("loss", 0.02)]).map(|t| 3.0 * t / 25.0 * 1000.0);
    let line = b.tonnes(Does::Wire, "aluminium_steel_core", &[("amps", 1443.0), ("long_m", 1000.0), ("volts", 230_940.0), ("loss", 0.00025)]).map(|t| 3.0 * t);
    let fuel = |year| Some(b.takes(b.cheapest("cast_iron", year, &["charcoal", "coke"])?, &["charcoal", "coke"]));
    let of_heat = |name: &str| { let r = &facts.recipes[b.recipe(name)?]; Some(3600.0 * r.makes[0].1 / r.heat_mj) };
    let weight = |good: &str| facts.good(good).map(|g| facts.goods[g].weight_t);
    let engines = || {
        let r = &facts.recipes[b.recipe("airliner.riveted")?];
        let engine = facts.good("petrol_engine")?;
        Some(r.takes.iter().find(|t| t.0 == engine)?.1 * facts.goods[engine].weight_t)
    };
    let wheat = |year: i32| {
        let crop = facts.crops.rows().iter().find(|c| c.name == "wheat")?;
        if year <= calendar::FIRST_YEAR { return Some(crop.yields_t_ha); }
        let known = facts.ideas.rows().iter().filter(|i| i.year <= year).flat_map(|i| &i.effects);
        let ideas: f64 = known.filter(|e| e.what == "crop.yield" && e.of.as_deref().is_none_or(|of| of == "wheat")).filter_map(|e| e.times).product();
        Some(crop.yields_t_ha * b.given("fields::given::FED") * ideas)
    };
    // Cubic metres of brickwork in a metre of viaduct: a pier and an arch every so often.
    let viaduct = |high: f64, every: f64| {
        let pier = b.tonnes(Does::Pier, "brick_lime", &[("high_m", high), ("load_t", 60.0 * every)])?;
        let arch = b.tonnes(Does::Arch, "brick_lime", &[("span_m", every), ("load_t_m", 10.0), ("wide_m", 8.0)])?;
        Some((pier + arch) * 1000.0 / b.density("brick_lime")? / every)
    };
    let tallest = || (1..=100).map(|n| n as f64 * 5.0).take_while(|high| b.tonnes(Does::Pier, "hewn_timber", &[("high_m", *high), ("load_t", 300.0)]).is_some()).last();

    use Mark::{Read, ReadBefore, Unchecked};
    
    let t = |what, unit, ours, real, mark, source, how: &str| Thing { what, unit, ours, real, mark, source, how: how.to_string() };
    vec![
        t("The Golden Gate's two cables", "tonnes a metre of span", cables, 8.3, Read, "27,572 wires of 0.192 inches in each (goldengate.org, design and construction statistics, 23 December 2026), 1.03 m of cable to a metre of span", "a rope that hangs still; deck and traffic 29 t a metre, sag 143 m, both from memory"),
        t("The Eiffel tower's iron", "tonnes", b.tonnes(Does::Pier, "wrought_iron", &[("high_m", 300.0), ("load_t", 1000.0)]), 7300.0, Read, "Wikipedia, Eiffel Tower, 23 December 2026", "a pier of wrought iron 300 m high with 1,000 t on it for its platforms"),
        t("Foot of a brick wall of five storeys", "metres", wall(5.0), 0.56, Unchecked, "two and a half bricks, by London's building acts", "brick in lime, floors of 4.5 t on each metre of wall every 3.5 m"),
        t("Foot of the Monadnock's wall, sixteen storeys", "metres", wall(16.0), 1.83, Read, "Wikipedia, Monadnock Building, 23 December 2026: six feet, and eighteen inches at the top", "the same wall, sixteen storeys of it"),
        t("Plate of a locomotive's boiler, 1.2 m across, 8.3 bar", "mm", plate("wrought_iron", 1.2, 3.5, 8.3), 12.7, Unchecked, LIST, "wrought iron, riveted"),
        t("Plate of a Lancashire boiler, 2.1 m across, 10 bar", "mm", plate("mild_steel", 2.1, 8.5, 10.0), 20.0, Unchecked, LIST, "mild steel, riveted"),
        t("Wall of a cast-iron water main 300 mm across", "mm", plate("cast_iron", 0.3, 3.6, 15.7), 13.0, Unchecked, LIST, "60 m of head and 100 of surge"),
        t("Steel in the Empire State Building", "tonnes a m2 of floor", frame(102.0, "steel_sections"), 0.203, Read, "57,480 short tons (the American Institute of Steel Construction, as a search of 23 December 2026 quotes it) for 257,211 m2 (Wikipedia, the same day)", "bays of 6 m: three beams, a girder and the pillar of the middle floor"),
        t("Concrete in a tall frame", "m3 a m2 of floor", concrete(), 0.35, Unchecked, "0.3 to 0.4 by handbooks", "the tower block of facts/builds/homes.toml: floors, beams and pillars"),
        t("A rail of 1830", "kg a metre", rail("wrought_iron", 4.5), 17.4, Read, "35 lb a yard, Liverpool and Manchester (Wikipedia, Rail profile, 23 December 2026)", "a beam from sleeper to sleeper under an axle of 4.5 t"),
        t("A rail of 1900", "kg a metre", rail("mild_steel", 18.0), 45.0, Unchecked, LIST, "the same under 18 t"),
        t("A rail of today", "kg a metre", rail("strong_steel", 25.0), 60.0, Read, "Wikipedia, Rail profile, 23 December 2026", "the same under 25 t"),
        t("Breaking load of a hemp rope of 24 mm", "kN", rope(), 45.0, Unchecked, LIST, "seven times what it may lift"),
        t("Copper in a house's wires", "kg a metre", copper, 0.06, Unchecked, "two wires of 2.5 mm2 and one to earth", "three wires for 13 amperes, a fiftieth lost in 25 m"),
        t("Wire of a line of 400 kV for 1,000 MW", "tonnes a km", line, 19.5, Unchecked, "four conductors a phase of 1.62 kg a metre", "three wires, as much lost in a kilometre as on the line of facts/ask/parts.toml"),
        t("Tallest tower of timber under a railway", "metres", tallest(), 73.0, ReadBefore, "Portage viaduct, 1852, as tall as the iron one that took its place (Wikipedia, Portage Viaduct)", "four legs of hewn timber with 300 t on top, spliced from trunks"),
        t("Masonry of the Ouse Valley viaduct, 29 m", "m3 a metre", viaduct(29.3, 9.0), 47.0, ReadBefore, "Wikipedia, Ouse Valley Viaduct", "piers and arches of brick in lime, 9 m apart"),
        t("Masonry of the viaduct at Chaumont, 52 m", "m3 a metre", viaduct(52.0, 10.0), 100.0, ReadBefore, "Wikipedia, Viaduc de Chaumont", "the same, 10 m apart"),
        t("Masonry of the Goltzsch viaduct, 78 m", "m3 a metre", viaduct(78.0, 14.0), 236.0, Read, "135,676 m3 on 574 m (Wikipedia, Göltzsch Viaduct, 23 December 2026)", "the same, 14 m apart"),
        t("Fuel for a tonne of iron, 1750", "tonnes", fuel(1750), 2.5, Unchecked, "charcoal 1.8, the first coke 3 to 4", "charcoal or coke in the cheapest furnace known"),
        t("Fuel for a tonne of iron, 1900", "tonnes", fuel(1900), 1.0, Unchecked, LIST, "the same"),
        t("Limestone in a tonne of Portland cement", "tonnes", b.recipe("cement.rotary").map(|r| b.takes(r, &["limestone"])), 1.55, Unchecked, LIST, "the kiln that turns"),
        t("Current for a tonne of aluminium", "MWh", b.recipe("aluminium.electric_large").map(|r| facts.recipes[r].electric_kwh / facts.recipes[r].makes[0].1 / 1000.0), 15.0, Unchecked, "14 to 16 in the smelters of 2000", "the large bath"),
        t("Heat that a Watt engine turned to work", "share", facts.good("steam_engine").and_then(|g| facts.goods[g].turns.as_ref()).map(|t| t.uses), 0.025, Unchecked, LIST, "the engine of machine.toml, which has to do from Watt to about 1850"),
        t("Heat that a compound engine turned to current, 1900", "share", of_heat("electricity.steam_engine"), 0.12, Unchecked, LIST, "engine and dynamo together"),
        t("Tallow for a thousand lumen hours", "kg", facts.good("candles").and_then(|g| facts.goods[g].serves.iter().find(|s| Some(s.0) == facts.want("light"))).map(|s| 1000.0 / s.1), 0.6, Unchecked, "a candle of 13 lumens burns 8 g an hour", "candles of fuel.toml"),
        t("Hull of an oak ship beside ship and cargo", "share", weight("sailing_ship").map(|w| w / (w + 300.0)), 0.35, Unchecked, LIST, "the collier brig of vehicle.toml with its 300 t"),
        t("Hull of a steel ship beside ship and cargo", "share", weight("steamship").map(|w| w / (w + 2000.0)), 0.2, Unchecked, LIST, "the steamship of vehicle.toml with its 2,000 t"),
        t("An airliner of 1936, empty", "tonnes", weight("airliner"), 7.65, Read, "the Douglas DC-3 (Wikipedia, 23 December 2026)", "the airliner of vehicle.toml"),
        t("Its engines", "tonnes", engines(), 1.13, Unchecked, "two radial engines of 567 kg", "petrol engines, which are counted by their weight: one of these gives ten times the power of the same weight in a lorry"),
        t("Wheat from a hectare, 1750", "tonnes", wheat(1750), 1.4, ReadBefore, "20.8 bushels an acre in 1768 to 1771 (G. Clark 2002, table 9); 1.28 t in 1700 (R. C. Allen 2005, table 5)", "crops.toml"),
        t("Wheat from a hectare, 2000", "tonnes", wheat(2000), 8.0, Unchecked, LIST, "the same ground with all the food it can use, and what breeding had done"),
    ]
}

// ---------------------------------------------------------------- what things sold for

/// Prices of the time, turned into hours of common work by what a labourer was paid for one.
///
/// A price holds more than hours: rent, taxes, the master's return, the road to the market. So
/// these come out dearer than the hours, all of them, and how much dearer is told by the middle
/// of the list. What stands far from that middle is what has to be looked at.
fn sold_for(b: &Bench) {
    use Mark::{ReadBefore, Unchecked};
    // Pence for an hour: 12.89 a day of ten hours in 1750, 57.18 of nine and a third in 1900.
    let wage = 1.289;
    let good = |what, name: &str, pounds: f64, mark, source| {
        let ours = b.facts.good(name).and_then(|g| b.cost(1750, g)).map(|h| h / b.facts.good(name).map_or(1.0, |g| b.facts.goods[g].weight_t));
        Thing { what, unit: "hours a tonne", ours, real: pounds * 240.0 / wage, mark, source, how: format!("{name}, {} pounds a tonne", figure(pounds)) }
    };
    // What somebody has turned into hours of common work already, a tonne of it.
    let hours = |what, name: &str, year, real, source| {
        let ours = b.facts.good(name).and_then(|g| b.cost(year, g));
        Thing { what, unit: "hours a tonne", ours, real, mark: ReadBefore, source, how: format!("{name} as made in {year}") }
    };
    let built = |what, unit, year, name, real, source| {
        let ours = b.raised(year, name);
        Thing { what, unit, ours: ours.as_ref().map(|o| o.hours), real, mark: ReadBefore, source, how: ours.map_or(String::new(), |o| b.made_of(&o)) }
    };
    let t = |what, unit, ours, real, mark, source, how: &str| Thing { what, unit, ours, real, mark, source, how: how.to_string() };
    let corn = "G. Clark 2004, England 1750 to 1769";
    let list = vec![
        good("Wheat, 1750", "wheat", 8.2, ReadBefore, corn),
        good("Barley, 1750", "barley", 5.4, ReadBefore, corn),
        good("Oats, 1750", "oats", 4.9, ReadBefore, corn),
        good("Rye, 1750", "rye", 6.0, ReadBefore, corn),
        good("Coal at the pit, 1750", "black_coal", 0.128, ReadBefore, "2.6 shillings a ton (G. Clark and D. Jacks 2006, table 1)"),
        hours("Bricks at the kiln, 1778", "bricks", 1800, 28.0, "13 shillings a thousand at Stroud (comparison/reading/ways.md); the weight of a brick is assumed"),
        hours("Steel rails at the works, 1902", "steel_rails", 1900, 230.0, "5.44 pounds a ton in the north of England (Hansard 1903, in comparison/reading/ways.md)"),
        good("Bar iron, 1750", "wrought_iron", 17.0, Unchecked, "about 17 pounds a ton"),
        good("Meat, 1750", "meat", 33.0, Unchecked, "some threepence halfpenny a pound"),
        t("A thousand lumen hours in 1800", "hours of work", b.light(1800), 5.4, Unchecked, "W. Nordhaus 1996", "the cheapest candle or lamp, with what it burns"),
        t("A thousand lumen hours in 1992", "hours of work", b.light(1992), 0.00012, Unchecked, "W. Nordhaus 1996, for a compact tube", "the same, with current as it leaves the power station"),
        built("A tunnel for two tracks", "hours of common work a metre", 1850, "tunnel_metre", 4600.0, "the middle of six tunnels of 1835 to 1875, from 1,740 to 8,250 (Simms 1844; A. L. Bowley 1900; Wikipedia), money turned into hours at 1.65 pounds a month of 220"),
        built("A viaduct 40 m high for two tracks", "hours of common work a metre", 1850, "viaduct_40_metre", 9200.0, "a line through what seven viaducts cost, as with the tunnels"),
        built("A canal lock", "hours of common work", 1800, "lock", 127_000.0, "950 pounds each on the Grantham Canal, 1793 to 1797, at 1.65 a month of 220 hours (Beadle; Wikipedia)"),
        built("A tunnel for a canal", "hours of common work a metre", 1800, "canal_tunnel_metre", 2900.0, "2,400 to 3,500: Standedge, 1794 to 1811, and Harecastle, 1827 (comparison/reading/ways.md)"),
        built("A tramway, one track", "hours of common work a metre", 1900, "tram_metre", 130.0, "the way without wires, cars and sheds, 1908 (comparison/reading/ways.md)"),
    ];
    let mut times: Vec<f64> = list.iter().filter_map(|t| Some(t.ours? / t.real)).collect();
    times.sort_by(f64::total_cmp);
    let middle = times.get(times.len() / 2).copied().unwrap_or(1.0);
    println!("\nWhat things sold for, in hours of common work at a labourer's wage. A price holds rent, taxes, the");
    println!("master's return and the road as well, so hours are fewer. In the middle of this list they are {middle:.2} of");
    println!("the price; a star stands at what is off from that middle by more than {ROUGHLY} times.\n");
    for t in &list {
        let times = t.ours.map(|o| o / t.real);
        let near = times.is_some_and(|x| x / middle < ROUGHLY && middle / x < ROUGHLY);
        println!("{} {:<62} {:>10} {:>10} {:>6}", if near { "    " } else { "  * " }, format!("{}, {}", t.what, t.unit), t.ours.map_or("none".to_string(), figure), figure(t.real), times.map_or("·".to_string(), |t| format!("{t:.3}")));
        println!("       here: {}", t.how);
        println!("       really: {} ({})", t.source, sure(t.mark));
    }
}

// ---------------------------------------------------------------- hours of thirty goods

/// Hours of all hands at the thing itself: those of the recipe, the carrying in the yard with
/// them, and the crew that minds the plant. What went into its stuff is not in it.
fn hands(facts: &Catalogue, recipe: RecipeId) -> f64 {
    let r = &facts.recipes[recipe];
    let plant = r.plant.map(|p| facts.builds[p].crew.iter().map(|h| h.hours).sum::<f64>() / r.runs_a_year.max(1e-9));
    (r.hours.iter().map(|h| h.hours).sum::<f64>() + plant.unwrap_or(0.0)) / r.makes[0].1
}

fn hours_of_goods(b: &Bench) {
    // The figures of comparison/numbers-goods.md, table "Thirty goods", with their year and
    // whether somebody read them. Two names where there are two figures.
    let list: [(&str, &str, [f64; 2], &str); 31] = [
        ("Coal, dug near the surface", "black_coal.outcrop+diggings@0", [6.0, 6.0], "partly guessed"),
        ("Coal, shaft of 100 m", "black_coal.shaft@0", [4.2, 7.75], "read: G. Clark and D. Jacks 2006, for 1745; Hansard 1933, for 1914"),
        ("Charcoal, clamp", "charcoal.clamp", [77.0, 77.0], "read: B. Devereaux 2020, after D. Sim and I. Ridge 2002"),
        ("Coke, brick oven", "coke.beehive", [25.0, 25.0], "a guess"),
        ("Iron ore, near the surface", "hematite.outcrop+diggings@0", [4.0, 4.0], "partly guessed"),
        ("Pig iron, charcoal", "cast_iron.charcoal_hematite", [69.0, 69.0], "a guess, by a formula"),
        ("Pig iron, coke, cold blast", "cast_iron.coke_hematite", [66.0, 66.0], "a guess, by a formula"),
        ("Pig iron, hot blast, 1850", "cast_iron.hot_blast_hematite", [64.0, 64.0], "a guess, by a formula"),
        ("Bar iron, small home furnace", "wrought_iron.pit_bloomery", [4000.0, 15200.0], "worked out; read in part: H. Cleere's smelt of 1969"),
        ("Bar iron, forge", "wrought_iron.finery", [72.0, 72.0], "a guess"),
        ("Bar iron, puddled", "wrought_iron.puddled", [61.0, 61.0], "a guess"),
        ("Steel, Bessemer, 1875", "steel.converter_acid", [2.0, 2.0], "a guess"),
        ("Tools, smith", "tools.smith", [1516.0, 4042.0], "read: US Commissioner of Labor 1898, axes and mattocks"),
        ("Tools, power hammer", "tools.forged", [219.0, 219.0], "read: US Commissioner of Labor 1898, mattocks"),
        ("Machinery", "machinery.shop", [306.0, 306.0], "partly guessed"),
        ("Limestone, quarried", "limestone.quarry@0", [1.4, 1.4], "read, boring and filling alone: W. J. M. Rankine 1862"),
        ("Bricks", "bricks.clamp", [9.3, 9.3], "partly guessed"),
        ("Lime", "lime.draw_kiln", [40.0, 40.0], "a guess"),
        ("Window glass, blown", "glass.cylinder", [53.0, 53.0], "read, for 1925"),
        ("Forest glass", "glass.forest", [1333.0, 1333.0], "read: Gerber and others 2012"),
        ("Plain pottery", "pottery.home", [455.0, 455.0], "read: Oldham at Rising Sun, 1820, in Strezewski 2013"),
        ("Staffordshire ware", "pottery.bottle_oven", [619.0, 619.0], "read: Dingler's Polytechnisches Journal 22, 1826"),
        ("Porcelain", "porcelain.hard", [2160.0, 2160.0], "read: KAHLA, 150 Jahre Porzellan"),
        ("Paper, by hand", "paper.vat", [1900.0, 1900.0], "read"),
        ("Wool yarn, wheel", "wool_yarn.wheel", [38600.0, 38600.0], "read: J. Humphries and B. Schneider 2020"),
        ("Cotton yarn, wheel", "cotton_yarn.wheel", [114_600.0, 114_600.0], "read: the same, and R. Guest 1823"),
        ("Cotton cloth, hand loom", "cotton_cloth.hand", [16700.0, 16700.0], "read, as a check"),
        ("Crude oil, 1880", "crude_oil.well", [6.12, 6.12], "read: S. F. Peckham 1884"),
        ("Firewood, cut and split", "firewood.split", [5.5, 5.5], "read, felling with it: B. Devereaux 2020"),
        ("Wheat, all work on the field by team", "a tonne", [535.0, 535.0], "read, the work of the whole farm in it: G. Clark 2001, ch. 12; R. C. Allen 2005, table 15"),
        ("The same, by the hectare of arable", "a hectare", [331.0, 331.0], "read: R. C. Allen 2005, table 4, all farm work in 1750"),
    ];
    println!("\nHours of all hands for a tonne, and for wheat also for a hectare, beside what the earlier version\nfound. Two figures where there are two.\n");
    println!("     {:<38} {:>10} {:>10} {:>10} {:>6}", "", "here", "found", "to", "times");
    let mut apart = 0;
    for (what, name, [low, high], source) in list {
        let ours = match name {
            "a tonne" => wheat_by_team(b).map(|w| w.0),
            "a hectare" => wheat_by_team(b).map(|w| w.1),
            _ => b.recipe(name).map(|r| hands(b.facts, r)),
        };
        let times = ours.map(|o| if o < low { o / low } else if o > high { o / high } else { 1.0 });
        let read = source.starts_with("read");
        let good = times.is_some_and(|t| t < ROUGHLY && t > 1.0 / ROUGHLY);
        apart += usize::from(!good && read);
        println!("{} {what:<38} {:>10} {:>10} {:>10} {:>6}   {source}", if good { "    " } else if read { "MISS" } else { "  ? " }, ours.map_or("none".to_string(), figure), figure(low), if high > low { figure(high) } else { String::new() }, times.map_or("·".to_string(), |t| format!("{t:.2}")));
    }
    println!("\n{apart} of those that somebody read are off by more than {ROUGHLY} times. A question mark stands beside a guess of the earlier version, which proves nothing.");
}

/// Hours of hands for a tonne of wheat with a pair of horses at the plough, and for a hectare of
/// arable: the crop by hand, but for what the team takes over, and a third of the land lying
/// fallow at the hours for that.
fn wheat_by_team(b: &Bench) -> Option<(f64, f64)> {
    use facts::{FarmWork, FieldWork};
    let crop = b.facts.crops.rows().iter().find(|c| c.name == "wheat")?;
    let team = b.facts.helpers.iter().find(|h| b.facts.goods[h.good].name == "plough" && h.does.contains(&FarmWork::Plough) && h.burns.iter().any(|(g, _)| b.facts.goods[*g].name == "horses"))?;
    let minds: f64 = team.minding.iter().map(|m| m.hours).sum();
    let left = 1.0 - team.share + team.share / team.does_hours * minds;
    let hand: f64 = crop.hours.iter().map(|(work, hours)| if *work == FieldWork::Plough { hours * left } else { *hours }).sum();
    let fallow = b.given("fields::given::FALLOW_HOURS") * left * 0.5;
    // To each hectare of corn belongs half a one of fallow.
    Some(((hand + fallow) / crop.leaves(crop.yields_t_ha)[0].1, (hand + fallow) / 1.5))
}
