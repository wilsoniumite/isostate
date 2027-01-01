//! Digging. A recipe written by hand tells how an ore of ordinary richness is won from
//! one usual depth. The ground is not so kind: the same ore lies in one place at the
//! surface and in another under six hundred metres of rock, and a tonne of clean ore is
//! two tonnes of rock here and two hundred there. So each way of digging is written out
//! for several depths and several degrees of richness, and whoever owns a lode takes the
//! one that suits it (`facts::load::suits`).
//!
//! What grows with depth: the lift, the water to be pumped, the props that hold the roof,
//! the shaft itself, the time a cage is under way, and in an open pit the rock that lies
//! on top. What grows as the ore gets leaner: everything that is done to a tonne of rock. A bed
//! thinner than the man who digs it counts as so much leaner ([`facts::load::broken`]).
//!
//! Where nobody has written a way, one is worked out here from hardness and weight, so
//! that whatever lies in the ground can be begun with bare hands.
//!
//! **What a written recipe means.** It says itself for what depth and richness it was
//! reckoned (`dug`), and its plant how it gets at the ore and how deep it goes (`mine`).
//! Where neither says it, it is the ordinary richness of the commonest way the ore is
//! formed, and the depth that such a mine usually has.
//!
//! **Who digs by hand.** What a family wins at the outcrop with its own hands, hired hands
//! win there too, in a row of small pits. So every way that is done at home is written out
//! twice: as it is, for homes, and once more in the build of a mine that is hands and little
//! else (`mine.hand_hours` in the facts), for whoever hires. In such a row somebody turns a
//! windlass, and so it follows a seam some way down: a narrow shaft, widened at its foot as
//! far as the roof will hold, and then the next one beside it. That is a bell pit.
//!
//! **Powder.** Rock was broken long before there was any, with fire, water and wedges. So a
//! way that wears powder is open without it too, in more hours the harder the rock is.

use super::draft::{HAND, NATURE};
use crate::makeup::{is_old, is_whole};
use base::{Mark, maths};
use facts::load::{Lies, TIMBER, broken, main_product};
use facts::{BuildKind, Here, Origin, Travels, Worked, raw};
use std::collections::{BTreeMap, BTreeSet};

base::givens! { pub(crate) GIVENS:
    /// Water that comes in for each tonne of rock that is broken in the bed. What lies on top of an open pit is not counted.
    WATER = 4.0, "tonnes a tonne", Unchecked, "British collieries of about 1900 raised from two to eight tonnes of water for one of coal, from memory";
    /// What a pump and its rods make of the power put in.
    PUMP = 0.6, "share", Unchecked, "from memory";
    /// Metres of rock on top that double the timber a tonne asks for.
    ROOF = 300.0, "metres", Chosen, "deep pits set closer props; how much closer is a guess";
    /// Hours to sink a shaft by one more metre: eight cubic metres of rock broken and
    /// lifted, and the lining set.
    SINK = 130.0, "hours a metre", Unchecked, "worked out from rocks.toml: 8 cubic metres at about 9 hours, half as much again for lining and water";
    /// Hours of hands to bore a well by one more metre, with a chisel on a spring pole.
    BORE_BY_POLE = 309.0, "hours a metre", ReadBefore, "the Ruffner well of 1808: 17.7 m through rock in 547 days, one man, ten hours (Petroleum History Institute, Cable-tool drilling). The first of its kind, and surely slow";
    /// The same with a rig and an engine, once somebody has thought of deep boring. The power
    /// comes on top.
    BORE_BY_RIG = 2.87, "hours a metre", ReadBefore, "Pennsylvania in 1880: two hands day and night, 16.7 m a day (Peckham, Report on Petroleum, Tenth Census of the United States, vol. 10, 1884, pp. 143-144)";
    /// Years over which a shaft or a well gives, and pays for its own depth.
    GIVES = 25.0, "years", Chosen, "that of an ordinary pit";
    /// Hours to sink one more metre of a bell pit, a hole as wide as a man with a basket.
    BELL_SINK = 4.5, "hours a metre", WorkedOut, "1.2 square metres at the 3.7 hours a cubic metre that HEW and HARDER give for shale";
    /// Square metres of a seam that one of them wins before the roof comes down, and the
    /// highest that anybody hollows it out.
    BELL_FLOOR = 30.0, "square metres", Unchecked, "from memory: bells of five to seven metres across are found under old coalfields";
    BELL_HIGH = 2.5, "metres", Chosen, "as high as a man reaches with a pick";
    /// Metres of shaft at which winding takes twice as long as filling and emptying.
    WIND = 800.0, "metres", Chosen, "a minute and a half at the ends, and ten metres a second between";
    /// Metres of road for each metre that a pit gets deeper.
    RAMP = 10.0, "metres a metre", Unchecked, "a loaded cart climbs 1 in 10 for a short way";
    /// Hours to break and lift a cubic metre of rock so soft that a nail marks nothing.
    HEW = 1.5, "hours a cubic metre", WorkedOut, "a line through facts/nature/rocks.toml: clay about 2, limestone about 4, granite 9";
    /// How much longer for each step of hardness.
    HARDER = 0.3, "a step on the scale of Mohs", WorkedOut, "the same line";
    /// With no iron tools and no powder everything takes so many times as long.
    BARE = 2.5, "times", Chosen, "bone, wood and fire against steel and powder";
    /// How much longer rock as hard as quartz takes with iron tools and no powder. What a pick
    /// goes into takes no longer at all.
    BY_WEDGE = 3.0, "times", Chosen, "a guess, as for a cutting in cost: Hannibal and the Romans did it";
    /// Share of the ore that the washing floor saves.
    SAVED = 0.9, "share", Unchecked, "from memory, for ores that are not very lean";
    /// Power to break a tonne of rock small enough to wash the ore out of it.
    CRUSH = 3.0, "kilowatt hours a tonne", Unchecked, "Bond's rule, for a millimetre or two, from memory";
    /// Hours to wash the ore out of a tonne of broken rock, and the water that takes.
    WASH = 0.4, "hours a tonne", Unchecked, "from memory, with troughs and running water";
    WASH_WATER = 2.0, "tonnes a tonne", Unchecked, "from memory";
    /// Hours of minding for each tonne of rock that comes out: props, signals, sorting.
    /// Twice that below ground, where hewing takes longer too.
    MIND = 0.4, "hours a tonne", Unchecked, "between the quarries and the shafts of facts/goods/stone.toml";
    CRAMPED = 1.3, "times", Chosen, "a man on his knees against one who stands";
    /// Used up for a tonne of hard rock: powder and props. What the picks and drills lose goes by the hours of those who hold them.
    POWDER = 0.0002, "tonnes a tonne", Unchecked, "150 to 300 grams, as in facts/goods/stone.toml";
    PROPS = 0.012, "cubic metres a tonne", Unchecked, "as in facts/goods/metal.toml";
    /// Rock that a mine of size 1 brings up in a year.
    A_YEAR = 15_000.0, "tonnes", Unchecked, "two shafts, as in facts/goods/metal.toml";
    /// How hot a fire wins a metal out of slag and ash.
    SMELTED_AT = 1000.0, "degrees", Unchecked, "charcoal in a small shaft; lead comes sooner, tin and copper about there. From memory";
    /// Two richnesses nearer than this are dug by one recipe.
    ALIKE = 2.5, "times", Chosen, "keeps an ore to two or three recipes for each depth";
}

/// Deeper than anything lies. A shaft or well has no last depth, only a dearer one.
const BOTTOMLESS: f64 = 99_999.0;

/// The ways to get at ore. For each there are the stretches of depth it is written out
/// for: from, to, and the depth reckoned with where no recipe was written for one within.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Way {
    /// By a family, with what stands in the shed.
    Gathered,
    /// The same by hired hands, in a row of small pits; and deeper down in bell pits.
    Row,
    Open,
    Shaft,
    Well,
}

impl Way {
    fn depths(self) -> &'static [(f64, f64, f64)] {
        match self {
            Way::Gathered => &[(0.0, 10.0, 5.0)],
            Way::Row => &[(0.0, 10.0, 5.0), (10.0, 30.0, 18.0)],
            Way::Open => &[(0.0, 30.0, 15.0), (30.0, 100.0, 60.0), (100.0, 500.0, 220.0)],
            Way::Shaft => &[(0.0, 150.0, 100.0), (150.0, 400.0, 250.0), (400.0, 1000.0, 650.0), (1000.0, BOTTOMLESS, 1800.0)],
            Way::Well => &[(0.0, 200.0, 100.0), (200.0, 900.0, 500.0), (900.0, 2500.0, 1600.0), (2500.0, BOTTOMLESS, 4000.0)],
        }
    }
    /// The depth that a recipe means where neither it nor its plant says any.
    fn usual_m(self) -> f64 {
        match self {
            Way::Gathered | Way::Row => 5.0,
            Way::Open => 15.0,
            Way::Shaft => 100.0,
            Way::Well => 300.0,
        }
    }
}

/// For what a recipe was reckoned: which way, how deep, how rich, and how the ore was formed. Of tin there is as much in
/// gravel as in granite, and what was written for the one goes neither by the hardness nor by the thickness of the other.
#[derive(Clone, Copy)]
struct Meant<'a> {
    way: Way,
    deep_m: f64,
    grade: f64,
    /// The commonest of the ways of being formed that the recipe serves: gravel that a river or the sea has washed together, or all others.
    formed: &'a raw::Formed,
    /// Whether it asks for the idea of boring deep. Then there is a rig, or else a spring pole.
    rig: bool,
}

impl Meant<'_> {
    /// Metres of bed, all its layers together, in the middle between thin and thick.
    fn thick_m(&self) -> f64 { maths::sqrt(self.formed.thick_m[0].max(0.1) * self.formed.thick_m[1].max(0.1)) }
}

/// One way of digging one ore at one depth and richness.
pub(crate) struct Digging {
    pub recipe: raw::Recipe,
    pub level: usize,
    pub ore: String,
    pub lies: Lies,
    /// Tonnes of barren rock for one run.
    pub spoil_t: f64,
    /// Hours of hands that a place of size 1 has in a year, where that is what says how much
    /// comes out of it.
    pub hand_hours: Option<f64>,
}

/// The idea without which nobody bores far.
const DEEP: &str = "deep_boring";
/// What breaks rock.
const BREAKS: &str = "explosives";
/// Mohs: a pick goes into what is softer than the one. Quartz is the other.
const PICKED: f64 = 2.5;
const QUARTZ: f64 = 6.5;

/// How many times as long hewing takes in rock so hard where there is no powder.
fn by_wedge(hard: f64) -> f64 {
    1.0 + (BY_WEDGE.value - 1.0) * maths::ease(PICKED, QUARTZ, hard)
}

/// Says of every written way of digging that wears powder how it is done without, unless
/// it says so itself.
pub(crate) fn without_powder(file: &mut raw::File) {
    let mut hard: BTreeMap<&str, f64> = BTreeMap::new();
    for ore in file.ore.iter().filter(|o| in_ground(o)) {
        // Sand and gravel are never blasted: whoever wrote of powder had the ore in mind that lies in rock.
        let this = rock_of(ore, commonest_of(ore, |f| !is_loose(f)).unwrap_or_else(|| commonest(ore)));
        // Where two ores are sold as one good, the harder one: nobody is promised too much.
        hard.entry(ore.good.as_str()).and_modify(|h| *h = h.max(this)).or_insert(this);
    }
    for recipe in &mut file.recipe {
        if !recipe.wears.contains_key(BREAKS) || recipe.instead.contains_key(BREAKS) {
            continue;
        }
        let Some(hard) = main_product(&recipe.key, &recipe.makes).and_then(|good| hard.get(good)).copied() else { continue };
        let longer = recipe.hours.hauling * (by_wedge(hard) - 1.0);
        let hours = raw::Work { hauling: longer, ..Default::default() };
        recipe.instead.insert(BREAKS.to_string(), raw::Instead { hours, ..Default::default() });
    }
}

/// The way of being formed that most of an ore owes itself to.
fn commonest(ore: &raw::Ore) -> &raw::Formed {
    commonest_of(ore, |_| true).expect("an ore that never says how it came to lie there is set aside")
}

/// The same among some of them.
fn commonest_of(ore: &raw::Ore, like: impl Fn(&raw::Formed) -> bool) -> Option<&raw::Formed> {
    ore.formed.iter().filter(|f| like(f)).reduce(|best, f| if f.share > best.share { f } else { best })
}

/// Sand, gravel, soil: it is shovelled, and its hardness is that of the grains.
fn is_loose(formed: &raw::Formed) -> bool {
    formed.origin.is_loose() && formed.origin != Origin::LeftByPeople
}

/// Mohs of what has to be broken to get at an ore. A lean one is a little of it in much of
/// something else, and that is mostly quartz.
fn rock_of(ore: &raw::Ore, formed: &raw::Formed) -> f64 {
    if formed.origin == Origin::LeftByPeople {
        ore.hardness
    } else if is_loose(formed) {
        1.0
    } else if formed.grade[1] < 0.3 {
        QUARTZ
    } else {
        ore.hardness
    }
}

/// All digging recipes, and the keys of those from the files that they stand for.
pub(crate) fn spread(file: &raw::File, here: &Here) -> (Vec<Digging>, BTreeSet<String>) {
    let mut all = Vec::new();
    let mut stood_for = BTreeSet::new();
    let mut sellers: BTreeMap<&str, usize> = BTreeMap::new();
    // What lies in heaps goes by its own name, and an ore of the ground keeps the one it had.
    for ore in file.ore.iter().filter(|o| !is_old(o)) {
        *sellers.entry(ore.good.as_str()).or_default() += 1;
    }
    for ore in file.ore.iter().filter(|o| in_ground(o)) {
        let Some(good) = file.good.iter().find(|g| g.key == ore.good) else { continue };
        let ground = Ground::of(ore, good, here);
        // Whatever takes nothing and gives what an ore gives, was dug.
        let written: Vec<&raw::Recipe> = file
            .recipe
            .iter()
            // Nobody drives a gallery into a rubbish tip because somebody wrote how it is done in a hill.
            .filter(|r| !is_old(ore) && r.takes.values().all(|n| *n <= 0.0) && main_product(&r.key, &r.makes) == Some(ore.good.as_str()))
            .collect();
        let nobody_wrote = written.is_empty();
        // Two ores may be sold as one good. Then the name has to say which is meant.
        let which = if is_old(ore) || sellers.get(ore.good.as_str()).is_some_and(|n| *n > 1) { format!("+{}", ore.key) } else { String::new() };
        for recipe in written {
            let meant = ground.meant(recipe, file);
            stood_for.insert(recipe.key.clone());
            ground.write_out(recipe, meant, HAND, &which, &mut all, None);
            ground.by_hired_hands(recipe, meant, HAND, &which, file, &mut all);
        }
        for way in ground.tried().into_iter().filter(|_| nobody_wrote) {
            let meant = Meant { way, deep_m: way.usual_m(), grade: ground.commonest.grade[1], formed: ground.commonest, rig: true };
            for recipe in ground.unwritten(way, file) {
                ground.write_out(&recipe, meant, NATURE, &which, &mut all, None);
                ground.by_hired_hands(&recipe, meant, NATURE, &which, file, &mut all);
            }
        }
    }
    (all, stood_for)
}

/// Salt from the sea is made on the shore and wants nothing under it.
fn in_ground(ore: &raw::Ore) -> bool {
    ore.formed.iter().any(|f| f.origin != Origin::SeaWater)
}

/// Gravel and sand with something heavy in it: it is washed out, never mined.
fn washed(formed: &raw::Formed) -> bool {
    matches!(formed.origin, Origin::RiverGravel | Origin::Beach)
}

struct Ground<'a> {
    ore: &'a raw::Ore,
    /// Oil, gas, brine: it comes up by itself or is pumped.
    flows: bool,
    /// Sand, gravel, soil: it is shovelled, and its hardness is that of the grains.
    loose: bool,
    /// Where it begins and ends, over all the ways it is formed.
    top_m: f64,
    deepest_m: f64,
    commonest: &'a raw::Formed,
    /// How many times as common as on Earth is what it is wanted for.
    common: f64,
    /// Beside Earth's: water weighs by it, and grains sink by it in the wash.
    gravity: f64,
}

impl<'a> Ground<'a> {
    fn of(ore: &'a raw::Ore, good: &raw::Good, here: &Here) -> Ground<'a> {
        let commonest = commonest(ore);
        Ground {
            ore,
            flows: matches!(good.travels, Travels::Tank | Travels::Pipe) && ore.hardness <= 0.0,
            loose: is_loose(commonest),
            top_m: ore.formed.iter().map(|f| f.depth_m[0]).fold(f64::INFINITY, f64::min),
            deepest_m: ore.formed.iter().map(|f| f.depth_m[1]).fold(0.0, f64::max),
            commonest,
            common: here.common.get(&ore.wanted_for).copied().unwrap_or(1.0).max(0.0),
            gravity: here.gravity.max(0.01),
        }
    }

    fn meant(&self, recipe: &raw::Recipe, file: &raw::File) -> Meant<'a> {
        let climbs = recipe.moves.iter().map(|m| m.up_m).fold(0.0, f64::max);
        let plant = recipe.plant.as_ref().and_then(|key| file.build.iter().find(|b| b.key == *key));
        let mine = plant.and_then(|b| b.mine);
        let way = match (&recipe.plant, mine.map(|m| m.worked)) {
            (None, _) => Way::Gathered,
            (Some(_), Some(Worked::Shaft)) => Way::Shaft,
            (Some(_), Some(Worked::Bore)) => Way::Well,
            (Some(_), Some(Worked::FromAbove)) => Way::Open,
            // Its plant is no mine, and does not say how it gets at the ore.
            (Some(_), None) if climbs >= 0.5 * Way::Shaft.usual_m() => Way::Shaft,
            (Some(_), None) if self.flows && climbs <= 0.0 => Way::Well,
            (Some(_), None) => Way::Open,
        };
        let said = |metres: f64| Some(metres).filter(|m| *m > 0.0);
        let deep_m = recipe.dug.and_then(|d| said(d.deep_m)).or_else(|| mine.and_then(|m| said(m.deep_m))).unwrap_or(match way {
            // A pit is at least as deep as the road that climbs out of it.
            Way::Open => way.usual_m().max(climbs),
            Way::Gathered | Way::Row | Way::Shaft | Way::Well => way.usual_m(),
        });
        // Which way of being formed is meant: the one with a grade nearest to that said.
        let far = |f: &raw::Formed, grade: f64| {
            f.grade.iter().map(|g| maths::ln(g / grade).abs()).fold(f64::INFINITY, f64::min)
        };
        let said = recipe.dug.map(|d| d.grade).filter(|g| *g > 0.0 && *g <= 1.0);
        let nearest = said.and_then(|grade| {
            let near = self.ore.formed.iter().min_by(|a, b| far(a, grade).total_cmp(&far(b, grade)))?;
            // A number that fits no grade of this ore was the number of something else.
            (far(near, grade) <= maths::ln(ALIKE.value)).then_some((near, grade))
        });
        let (formed, grade) = nearest.unwrap_or((self.commonest, self.commonest.grade[1]));
        let rig = recipe.knows.iter().chain(plant.into_iter().flat_map(|b| &b.knows)).any(|idea| idea == DEEP);
        let formed = commonest_of(self.ore, |f| washed(f) == washed(formed)).unwrap_or(formed);
        Meant { way, deep_m, grade, formed, rig }
    }

    /// Ways that somebody would try here if nobody had written any.
    fn tried(&self) -> Vec<Way> {
        if self.flows {
            return vec![Way::Well];
        }
        let mut ways = Vec::new();
        if self.top_m < 10.0 {
            ways.push(Way::Gathered);
        }
        // A house is taken down by hand, and what is sorted out of a tip by the thimble too.
        if self.top_m < 30.0 && !is_whole(self.ore) {
            ways.push(Way::Open);
        }
        // Nobody drives a gallery through sand.
        if !self.loose && self.deepest_m > 30.0 {
            ways.push(Way::Shaft);
        }
        ways
    }

    /// What homes dig, dug in a row of small pits by whoever hires hands.
    fn by_hired_hands(&self, recipe: &raw::Recipe, meant: Meant<'a>, level: usize, which: &str, file: &raw::File, all: &mut Vec<Digging>) {
        if meant.way != Way::Gathered || !recipe.at_home { return; }
        let Some((build, hours)) = file.build.iter().filter_map(|b| Some((b, b.mine?.hand_hours))).find(|x| x.1 > 0.0) else { return };
        let mut row = recipe.clone();
        row.key.push_str(&format!("+{}", build.key));
        row.at_home = false;
        row.plant = Some(build.key.clone());
        // How often in a year is reckoned when all its hours are known.
        self.write_out(&row, Meant { way: Way::Row, ..meant }, level, which, all, Some(hours));
    }

    fn write_out(&self, recipe: &raw::Recipe, meant: Meant<'a>, level: usize, which: &str, all: &mut Vec<Digging>, hand_hours: Option<f64>) {
        let way = meant.way;
        let mut depths: Vec<(f64, f64, f64)> =
            way.depths().iter().copied().filter(|(from, to, _)| *from < self.deepest_m && *to > self.top_m).collect();
        // Sand has no roof that would stand over a bell.
        if way == Way::Row && is_loose(meant.formed) { depths.truncate(1); }
        if depths.is_empty() {
            depths.extend(way.depths().first());
        }
        // A player may lay ore where the planet never would. Then the nearest recipe serves.
        if let Some(first) = depths.first_mut() {
            first.0 = 0.0;
        }
        if let (Way::Shaft | Way::Well, Some(last)) = (way, depths.last_mut()) {
            last.1 = BOTTOMLESS;
        }
        // What was written for gravel says nothing of a vein, nor the other way about.
        let formed = self.ore.formed.iter().filter(|f| washed(f) == washed(meant.formed));
        // And where it is thinner than whoever digs it, leaner rock has to be broken than the ore lies in.
        let mut grades: Vec<f64> = formed.flat_map(|f| f.grade.into_iter().flat_map(|g| [g, broken(g, f.thick_m[0], f.origin)])).filter(|g| *g > 0.0).collect();
        // Where an element is common its ores are richer, and so are there ways to dig those.
        // How much richer is for `planet` to say, which shares the wealth out over more beds,
        // richer and thicker ones; at the most it all goes into richness. Ten times as much
        // copper makes the leanest ore ten times as rich, and the richest by as much as there is
        // room for.
        if self.common != 1.0 && self.common > 0.0 {
            let richer: Vec<f64> = grades.iter().map(|g| g * self.common / (1.0 + g * (self.common - 1.0))).collect();
            grades.extend(richer);
        }
        grades.sort_by(f64::total_cmp);
        let classes = classes(&grades, meant.grade);
        for (from_m, to_m, at_m) in depths {
            // Where the recipe was written for a depth within this stretch, it stands.
            let at_m = if (from_m..to_m).contains(&meant.deep_m) { meant.deep_m } else { at_m };
            for (from_grade, to_grade, grade) in &classes {
                let mut one = self.at(recipe, meant, at_m, *grade);
                let lies = Lies { from_m, to_m, from_grade: *from_grade, to_grade: *to_grade, loose: washed(meant.formed) };
                one.key = format!("{}{which}{}", recipe.key, lies.written());
                let buried = if way == Way::Open { at_m / meant.thick_m() } else { 0.0 };
                // From a well comes what was wanted, and the rock stays below.
                let spoil_t = if self.flows || way == Way::Well { 0.0 } else { (1.0 + buried) / grade - 1.0 };
                all.push(Digging { recipe: one, level, ore: self.ore.key.clone(), lies, spoil_t: spoil_t.max(0.0), hand_hours });
            }
        }
    }

    /// The recipe as it would be at another depth and in richer or leaner rock.
    fn at(&self, written: &raw::Recipe, meant: Meant, at_m: f64, grade: f64) -> raw::Recipe {
        let Meant { way, deep_m: from_m, .. } = meant;
        let deeper = at_m / from_m;
        // Rock to be broken for a tonne of ore, beside what the recipe reckoned with.
        let leaner = meant.grade / grade;
        let thick_m = meant.thick_m();
        let rock = match way {
            Way::Open => leaner * (1.0 + at_m / thick_m) / (1.0 + from_m / thick_m),
            _ => leaner,
        };
        let mut r = written.clone();
        r.hours.hauling *= rock;
        r.hours.tending *= leaner;
        for m in &mut r.moves {
            m.tonnes *= rock;
            match way {
                Way::Open => {
                    m.along_m += (at_m - from_m).max(0.0) * RAMP.value;
                    m.up_m *= deeper;
                }
                Way::Row => m.up_m += (at_m - from_m).max(0.0),
                // Only the lift up the shaft grows, and not every step on the bank.
                Way::Shaft if m.up_m >= 0.5 * from_m => m.up_m *= deeper,
                _ => {}
            }
        }
        r.water_m3 *= leaner;
        for (key, amount) in &mut r.wears {
            *amount *= match way {
                Way::Shaft if key == TIMBER => leaner * (1.0 + at_m / ROOF.value) / (1.0 + from_m / ROOF.value),
                // Its pipe and its rods are as long as the well is deep.
                Way::Well => leaner * deeper,
                _ => rock,
            };
        }
        // Water comes in with every tonne of the rock that the ore lies in, and of lean ore there are many to a tonne of what is wanted.
        let water = |deep_m: f64| pumped(deep_m) / grade;
        // The files were written for Earth. There the pumping of a pit is part of its power, and
        // of a well it is all of it.
        r.power_kwh = match way {
            Way::Gathered | Way::Row => r.power_kwh * leaner,
            Way::Open | Way::Shaft => (r.power_kwh * leaner + (water(at_m) * self.gravity - water(from_m))).max(0.0),
            Way::Well => r.power_kwh * leaner * deeper * self.gravity,
        };
        r.pumps_kwh = match way {
            Way::Gathered | Way::Row => 0.0,
            Way::Open | Way::Shaft => (water(at_m) * self.gravity).min(r.power_kwh),
            Way::Well => r.power_kwh,
        };
        if way == Way::Row && at_m > from_m {
            let bell_t = BELL_FLOOR.value * thick_m.min(BELL_HIGH.value) * self.ore.density.max(0.5) * grade;
            r.hours.hauling += BELL_SINK.value * at_m / bell_t;
        }
        if r.runs_a_year > 0.0 {
            r.runs_a_year /= rock;
            let further = (at_m - from_m).max(0.0);
            let a_metre = match way {
                Way::Shaft => SINK.value,
                Way::Well if meant.rig => BORE_BY_RIG.value,
                Way::Well => BORE_BY_POLE.value,
                _ => 0.0,
            };
            r.hours.hauling += further * a_metre / (r.runs_a_year * GIVES.value);
            if way == Way::Shaft {
                r.runs_a_year /= 1.0 + further / WIND.value;
            }
        }
        r
    }

    /// A way that nobody wrote, at the usual depth and in ordinary rock. In hard rock that is
    /// two ways, with powder and without.
    fn unwritten(&self, way: Way, file: &raw::File) -> Vec<raw::Recipe> {
        let ore = self.ore;
        let known = |key: &str| file.good.iter().any(|g| g.key == key);
        let ordinary = self.commonest.grade[1];
        let lean = ordinary < 0.6 && !self.flows && !is_whole(ore);
        let rock = if lean { 1.0 / (ordinary * SAVED.value) } else { 1.0 / ordinary };
        let hard = rock_of(ore, self.commonest);
        let density = if ordinary < 0.3 { 2.7 } else { ore.density.max(0.5) };
        let hew = rock * HEW.value * maths::exp(HARDER.value * hard) / density;
        let shift = |along_m: f64, up_m: f64| vec![raw::Shift { tonnes: rock, along_m, up_m }];
        let plant = |names: &[&str]| -> Option<String> {
            let named = names.iter().find(|n| file.build.iter().any(|b| b.key == **n)).map(|n| n.to_string());
            named.or_else(|| file.build.iter().find(|b| b.kind == BuildKind::Mine).map(|b| b.key.clone()))
        };
        let own = if ore.key == ore.good { String::new() } else { format!("{}_", ore.key) };
        let mut r = raw::Recipe {
            makes: raw::Bill::from([(ore.good.clone(), 1.0)]),
            craft: file.trade.iter().any(|t| t.key == "miner").then(|| "miner".to_string()),
            mark: Mark::Chosen,
            source: "nobody wrote this way down: worked out from hardness, weight and richness".to_string(),
            ..Default::default()
        };
        if is_old(ore) {
            // By the tonne, however small the thing is; and nobody looks for what nobody here has ever heard of making.
            if let Some(g) = file.good.iter().find(|g| g.key == ore.good) { r.makes.insert(ore.good.clone(), 1000.0 / g.weight_kg.max(1e-9)); }
            let year = |r: &&raw::Recipe| r.knows.iter().map(|k| file.idea.iter().find(|i| i.key == *k).map_or(i32::MAX, |i| i.year)).max().unwrap_or(i32::MIN);
            let made = file.recipe.iter().filter(|r| r.takes.values().any(|n| *n > 0.0) && main_product(&r.key, &r.makes) == Some(ore.good.as_str()));
            r.knows = made.min_by_key(year).map_or(Vec::new(), |r| r.knows.clone());
        }
        // Sorted and heated once more: what a fire does to it costs what it burns.
        if ore.smelts_mj > 0.0 {
            r.heat_mj = ore.smelts_mj;
            r.heat_c = SMELTED_AT.value;
        }
        let mut wears = |key: &str, amount: f64| {
            if known(key) {
                r.wears.insert(key.to_string(), amount);
            }
        };
        if way == Way::Shaft {
            wears(TIMBER, PROPS.value * rock);
        }
        // Where things weigh less the heavy grains take longer to part from the light.
        let washing = if lean { WASH.value * rock / maths::sqrt(self.gravity) } else { 0.0 };
        if lean && way != Way::Gathered {
            r.power_kwh = if self.loose { 0.0 } else { CRUSH.value * rock };
            r.water_m3 = WASH_WATER.value * rock;
        }
        let named = |name: &str| format!("{}.{own}{name}", ore.good);
        match way {
            Way::Gathered | Way::Row => {
                r.key = named("gathered");
                r.hours = raw::Work { hauling: hew * BARE.value, tending: washing * BARE.value, ..Default::default() };
                r.moves = shift(60.0, 3.0);
                r.at_home = true;
            }
            Way::Open => {
                r.key = named("open");
                r.hours = raw::Work { hauling: hew, tending: MIND.value * rock + washing, ..Default::default() };
                r.moves = shift(100.0, 0.5 * way.usual_m());
                r.plant = plant(&["quarry", "open_pit"]);
            }
            Way::Shaft => {
                r.key = named("shaft");
                let tending = 2.0 * MIND.value * rock + washing;
                r.hours = raw::Work { hauling: CRAMPED.value * hew, tending, ..Default::default() };
                r.moves = shift(60.0, way.usual_m());
                r.power_kwh += pumped(way.usual_m()) * rock;
                r.plant = plant(&["shaft_mine"]);
            }
            Way::Well => {
                r.key = named("well");
                r.hours = raw::Work { tending: MIND.value * rock.min(10.0), ..Default::default() };
                r.power_kwh = pumped(way.usual_m());
                r.plant = plant(&["oil_well", "brine_well"]);
                // Nobody bores three hundred metres before somebody has thought of how.
                r.knows = file.idea.iter().filter(|i| i.key == DEEP).map(|i| i.key.clone()).collect();
            }
        }
        // From a well comes the ore alone, and the rock stays below.
        r.runs_a_year = A_YEAR.value / if way == Way::Well { 1.0 } else { rock };
        if r.plant.is_none() {
            r.runs_a_year = 0.0;
        }
        let blasted = (way == Way::Open || way == Way::Shaft) && hard > PICKED;
        if !blasted {
            return vec![r];
        }
        let mut wedged = r.clone();
        wedged.key.push_str(&format!("+without_{BREAKS}"));
        wedged.hours.hauling *= by_wedge(hard);
        if !known(BREAKS) {
            return vec![wedged];
        }
        r.wears.insert(BREAKS.to_string(), POWDER.value * rock);
        vec![r, wedged]
    }
}

/// Kilowatt hours to lift the water that comes in with a tonne of rock, on Earth.
fn pumped(deep_m: f64) -> f64 {
    WATER.value * deep_m * 9.81 / 3600.0 / PUMP.value
}

/// Parts the richnesses of an ore into a few classes that follow on one another, from, to
/// and reckoned with. The class with the richness in it that a recipe was written for is
/// reckoned with exactly that. Beyond the leanest and the richest there is a little room,
/// and then nobody has a recipe: one for good ore must not pass for one for poor.
fn classes(sorted: &[f64], written: f64) -> Vec<(f64, f64, f64)> {
    let mut groups: Vec<Vec<f64>> = Vec::new();
    for grade in sorted {
        match groups.last_mut() {
            Some(group) if *grade <= group[0] * ALIKE.value => group.push(*grade),
            _ => groups.push(vec![*grade]),
        }
    }
    let room = maths::sqrt(ALIKE.value);
    let mut classes = Vec::with_capacity(groups.len());
    let mut from = tidy(groups.first().map_or(written, |g| g[0]) / room);
    for (n, group) in groups.iter().enumerate() {
        let (least, most) = (group[0], group[group.len() - 1]);
        let to = match groups.get(n + 1) {
            Some(next) => tidy(maths::sqrt(most * next[0])),
            None => tidy(most * room).min(1.0),
        };
        let usual = if (least..=most).contains(&written) { written } else { maths::sqrt(least * most) };
        classes.push((from, to, usual));
        from = to;
    }
    if classes.is_empty() {
        classes.push((from, tidy(written * room).min(1.0), written));
    }
    classes
}

/// Two figures that count, so that names stay short.
fn tidy(x: f64) -> f64 {
    let places = (1.0 - maths::log10(x).floor()).clamp(0.0, 12.0) as usize;
    format!("{x:.places$}").parse().unwrap_or(x)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A mine is pumped for all the rock that it breaks, and in lean ore that is much for a tonne of what is wanted.
    #[test]
    fn lean_ore_brings_its_water() {
        let file = crate::earth().unwrap_or_else(|t| panic!("{} troubles in the facts", t.len())).facts;
        let mut lean = 0;
        for ore in file.ore.iter().filter(|o| in_ground(o) && !is_old(o)) {
            let Some(good) = file.good.iter().find(|g| g.key == ore.good) else { continue };
            let ground = Ground::of(ore, good, &Here::default());
            for r in file.recipe.iter().filter(|r| r.takes.values().all(|n| *n <= 0.0) && main_product(&r.key, &r.makes) == Some(ore.good.as_str())) {
                let meant = ground.meant(r, &file);
                if meant.way != Way::Shaft { continue; }
                let [here, below] = [meant.deep_m, 650.0].map(|deep_m| ground.at(r, meant, deep_m, meant.grade));
                assert_eq!(here.power_kwh, r.power_kwh, "{} is not what was written", r.key);
                let more = (pumped(650.0) - pumped(meant.deep_m)) / meant.grade;
                assert!((below.power_kwh - here.power_kwh - more).abs() < 1e-6 * below.power_kwh, "{} takes {} more", r.key, below.power_kwh - here.power_kwh);
                assert!(below.pumps_kwh >= more && below.pumps_kwh <= below.power_kwh);
                lean += usize::from(meant.grade < 0.05);
            }
        }
        assert!(lean > 0);
    }

    /// Tin and gold lie in gravel and in granite. Whoever breaks the granite with wedges takes as much longer as the granite is hard, however much of it there is in the gravel.
    #[test]
    fn a_lode_is_not_broken_like_gravel() {
        let mut file = crate::earth().unwrap_or_else(|t| panic!("{} troubles in the facts", t.len())).facts;
        without_powder(&mut file);
        for name in ["cassiterite.shaft", "native_gold.shaft", "chalcopyrite.shaft"] {
            let r = file.recipe.iter().find(|r| r.key == name).unwrap_or_else(|| panic!("{name} is not in the facts"));
            assert!((r.instead[BREAKS].hours.hauling / r.hours.hauling - (BY_WEDGE.value - 1.0)).abs() < 1e-9, "{name}");
        }
    }

    /// The leanest vein has no more gold in it than the best gravel. A sluice wins that out of gravel alone, and a shaft does it in rock.
    #[test]
    fn a_sluice_wins_nothing_out_of_a_vein() {
        let file = crate::earth().unwrap_or_else(|t| panic!("{} troubles in the facts", t.len())).facts;
        let (all, _) = spread(&file, &Here::default());
        let wins = |name: &str, origin: Origin| all.iter().any(|d| d.recipe.key.starts_with(name) && d.lies.holds(origin, 20.0, 2.5e-6));
        assert_eq!(["native_gold.sluiced", "native_gold.shaft"].map(|n| wins(n, Origin::Vein)), [false, true]);
        assert!(wins("native_gold.sluiced", Origin::RiverGravel));
    }

    /// Whatever the planet lays into the ground somebody can win in some way, however it was formed and however rich it is. What is written for gravel and what is written for rock say nothing of each other, and for tungsten ore there was only the one.
    #[test]
    fn every_bed_can_be_dug() {
        let file = crate::earth().unwrap_or_else(|t| panic!("{} troubles in the facts", t.len())).facts;
        let (all, _) = spread(&file, &Here::default());
        let mut nobody: Vec<String> = Vec::new();
        for ore in file.ore.iter().filter(|o| in_ground(o)) {
            for (f, grade) in ore.formed.iter().filter(|f| f.origin != Origin::SeaWater).flat_map(|f| f.grade.iter().map(move |g| (f, *g))) {
                let [from_m, to_m] = f.depth_m;
                let wins = |d: &Digging| d.ore == ore.key && [0.0, 0.25, 0.5, 0.75, 1.0].iter().any(|part| d.lies.holds(f.origin, maths::lerp(from_m, to_m, *part), grade));
                if !all.iter().any(wins) { nobody.push(format!("{} of {:?} at {grade}", ore.key, f.origin)); }
            }
        }
        assert!(nobody.is_empty(), "nobody can win {}", nobody.join("; "));
    }
}
