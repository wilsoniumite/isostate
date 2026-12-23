//! Recipes by property (design page 6, level two). Something is asked for by what it has
//! to do; every material that does it is found here, with how much of it that takes.
//!
//! **Names that each `Does` reads from `size`,** for whoever writes `facts/ask/*.toml`.
//! Those before the bar are the agreed ones; those after it may be left out.
//!
//! | `does` | `size` | What amount 1 is |
//! |---|---|---|
//! | `wall` | `load_t_m` tonnes on each metre of its length, `high_m`, `warmth` \| `held_m` between the floors that hold it upright | one square metre |
//! | `beam` | `span_m`, `load_t_m` tonnes on each metre \| `high_m` it is lifted | one beam |
//! | `arch` | `span_m`, `load_t_m`, `wide_m` from face to face \| `high_m` | one arch, without piers |
//! | `pier` | `high_m`, `load_t` on its top | one pier |
//! | `roof` | `span_m`, `load_kg_m2` of covering, snow and people \| `high_m` | one square metre of floor covered, the frame alone |
//! | `vessel` | `holds_m3`, `high_m` \| `bar`, `celsius`, `acid` = 1, `dug` = 1 for a basin in the ground | room for one cubic metre in a vessel of that size |
//! | `boiler` | `across_m`, `long_m`, `bar` over the air outside, `celsius` | one boiler with its flues |
//! | `wire` | `amps`, `long_m`, `loss` as a share of `volts` \| `volts`, 230 unless said | one wire of that length, one way |
//! | `rope` | `pull_t` lifted, `long_m` hanging \| `still` = 1 for one that never runs | one rope |
//! | `shaft` | `kw`, `turns` a minute \| `long_m`, 2 unless said | one shaft |
//! | `spring` | `joules` stored | one spring |
//! | `cutting_edge` | `hardness` in Mohs of what is cut, `celsius` at the edge | one edge, ground until it is gone |
//! | `lining` | `celsius`, `m2` | `m2` square metres |
//! | `insulation` | `m2`, `watts_m2_degree` let through \| `celsius` | `m2` square metres |
//! | `magnet` | `joules` of field in the gap \| `celsius` | one magnet |
//! | `window` | `m2` \| `high_m`, `pane_m` | `m2` square metres of pane, without frame |
//!
//! `warmth` is how well a wall keeps heat in: square metres and degrees for each watt. A
//! brick's length (22 cm) of brickwork has 0.47, a metre of rubble 0.7, a wall of 2020
//! about 5. Nought asks for none. `m2` is best left at 1 and the area written as the
//! number of times the thing is asked for.
//!
//! `knows` in an ask goes by the key of a material, or of the good it is bought as, or
//! "any" for ideas that every way of it needs. `never` names materials that will not do.
//!
//! **How the sums are done.** The strengths in the facts have an engineer's margin off
//! already, so no other is taken here. Everything that has weight carries itself as well
//! as its load, and that gives the asymptotes: a pier crushes its own foot at strength
//! over weight (72 metres for brick in lime, 210 for dressed stone, 430 for concrete,
//! 2,200 for steel, each twice that at half the gravity), a rope lifts nothing past a
//! certain depth, a beam sags under itself. The wind follows the weight of the air and
//! takes no notice of gravity. Formulas are those of Rankine, *A Manual of Civil
//! Engineering* (1862), and Timoshenko, *Strength of Materials*, unless another name
//! stands beside them.

mod holds;
mod pulls;
mod stands;

use crate::inner::{Choice, Grown};
use base::maths::pow;
use facts::{Does, Here, raw};
use std::collections::BTreeMap;

/// Metres a second squared.
const EARTH_G: f64 = 9.81;
/// Pascals of a strong gale, 36 metres a second, at ten metres over open ground in Earth's
/// air: half of density times speed squared.
const GALE: f64 = 794.0;
/// The still air that clings to both faces of a wall, square metres and degrees a watt.
const SKINS: f64 = 0.17;
/// A twentieth goes in offcuts, breakages and what is left in the mixing trough.
const OFFCUTS: f64 = 1.05;
/// Metres from the heap in the yard to where the piece is worked.
const ACROSS_YARD: f64 = 40.0;

pub(crate) fn grow(facts: &raw::File, here: &Here) -> Grown {
    let place = Place { g: EARTH_G * here.gravity, air: here.air };
    let goods: BTreeMap<&str, &raw::Good> = facts.good.iter().map(|g| (g.key.as_str(), g)).collect();
    let mut grown = Grown::default();
    for ask in &facts.ask {
        let mut choices: Vec<Choice> = Vec::new();
        for material in facts.material.iter().filter(|m| !ask.never.contains(&m.key) && !ask.never.contains(&m.good)) {
            let stuff = Stuff::from(material);
            if !fits(ask.does, &stuff, &Size(&ask.size)) {
                continue;
            }
            if let Some(need) = needed(ask.does, &stuff, &Size(&ask.size), &place) {
                choices.push(choice(ask, material, &need, &goods));
            }
        }
        // The least work first, so that whoever has to be content with a few of them, or
        // reads the list, meets the likely ones at its head.
        choices.sort_by(|a, b| all_hours(&a.hours).total_cmp(&all_hours(&b.hours)).then_with(|| a.material.cmp(&b.material)));
        grown.choices.insert(ask.key.clone(), choices);
    }
    grown
}

/// Every material that is of the right kind, the one with the least work first, and at the
/// end those of which no amount would do.
pub(crate) fn trial(all: &facts::Catalogue, what: &crate::Trial) -> Vec<crate::TrialAnswer> {
    let place = Place { g: EARTH_G * if all.gravity > 0.0 { all.gravity } else { 1.0 }, air: all.air };
    let size = Size(&what.size);
    let mut answers: Vec<crate::TrialAnswer> = Vec::new();
    for (id, material) in all.materials.iter() {
        let stuff = Stuff::from(material);
        if !fits(what.does, &stuff, &size) {
            continue;
        }
        let need = needed(what.does, &stuff, &size, &place);
        answers.push(crate::TrialAnswer {
            material: id,
            tonnes: need.as_ref().map(|n| n.tonnes),
            thick_m: need.as_ref().map_or(0.0, |n| n.thick_m),
            hours: need.map_or(0.0, |n| n.tonnes * n.shaping * material.work_hours[0]),
        });
    }
    answers.sort_by(|a, b| {
        a.tonnes.is_none().cmp(&b.tonnes.is_none()).then(a.hours.total_cmp(&b.hours)).then(a.material.cmp(&b.material))
    });
    answers
}

/// Where a thing is built, as far as the sums care.
struct Place {
    /// Metres a second squared.
    g: f64,
    /// Weight of the air beside Earth's.
    air: f64,
}

impl Place {
    /// Pascals of wind on something so high. The wind freshens with the seventh root of
    /// the height, and its push goes by the square of its speed.
    fn wind(&self, high_m: f64) -> f64 {
        GALE * self.air * pow((high_m / 10.0).max(0.25), 2.0 / 7.0)
    }
}

/// A metal that nobody trusts above this warmth, in degrees, flows at that of the air.
const FLOWS_BELOW_C: f64 = 120.0;

/// The named numbers of an ask.
struct Size<'a>(&'a BTreeMap<String, f64>);

impl Size<'_> {
    fn get(&self, name: &str, usual: f64) -> f64 {
        self.0.get(name).copied().unwrap_or(usual)
    }
}

/// What came out: tonnes of finished work, and how much more work than usual a tonne of
/// it is in this shape.
struct Need {
    tonnes: f64,
    shaping: f64,
    /// Metres it is lifted on the way to its place.
    up_m: f64,
    /// How thick it is where it is thickest, in metres, for a wall or a plate. Nought for
    /// whatever has no one thickness.
    thick_m: f64,
}

/// A material as the sums read it: kilograms, metres, pascals. The same from the files and
/// from the catalogue.
struct Stuff<'a> {
    density: f64,
    crush: f64,
    pull: f64,
    bend: f64,
    stiff: f64,
    hard: f64,
    conducts: f64,
    heat: f64,
    /// Joules a cubic metre that it holds as a magnet.
    magnet: f64,
    serves_to: f64,
    can: &'a [String],
}

impl<'a> From<&'a raw::Material> for Stuff<'a> {
    fn from(m: &'a raw::Material) -> Self {
        Stuff {
            density: m.density,
            crush: m.crush * 1e6,
            pull: m.pull * 1e6,
            bend: m.bend * 1e6,
            stiff: m.stiff * 1e9,
            hard: m.hard,
            conducts: m.conducts,
            heat: m.heat,
            magnet: m.magnet_kj_m3 * 1000.0,
            serves_to: m.serves_to_c,
            can: &m.can,
        }
    }
}

impl<'a> From<&'a facts::Material> for Stuff<'a> {
    fn from(m: &'a facts::Material) -> Self {
        Stuff {
            density: m.density,
            crush: m.crush * 1e6,
            pull: m.pull * 1e6,
            bend: m.bend * 1e6,
            stiff: m.stiff * 1e9,
            hard: m.hard,
            conducts: m.conducts,
            heat: m.heat,
            magnet: m.magnet_kj_m3 * 1000.0,
            serves_to: m.serves_to_c,
            can: &m.can,
        }
    }
}

impl Stuff<'_> {
    /// Can any of these be done with it?
    fn can(&self, words: &[&str]) -> bool {
        self.can.iter().any(|c| words.contains(&c.as_str()))
    }

    /// Does it still do at this heat what the facts say of it?
    fn serves_at(&self, celsius: f64) -> bool {
        celsius <= self.serves_to
    }

    /// Bears being bent. Masonry does not: it opens at the joints and stands by weight.
    fn pulls(&self) -> bool {
        self.bend >= 3.0e6
    }

    /// Wood: strong along the grain, weak across it, and at every joint.
    fn has_grain(&self) -> bool {
        self.density < 1000.0 && self.can(&["sawn"])
    }

    /// The height at which a straight pier of it, loaded with nothing, crushes its own foot.
    fn crushes_itself_at(&self, place: &Place) -> f64 {
        self.crush / (self.density * place.g)
    }

    /// Pascals it bears as a pillar so long, whose stuff lies so far from its middle.
    fn before_it_bows(&self, long: f64, reach: f64) -> f64 {
        stands::bowed(self.crush, self.stiff, long, reach)
    }

    /// The least thickness in metres that can be made, carried and joined without coming
    /// to grief. Strength alone would have bridges of foil. `span` is that of the piece it
    /// is part of, since a long thing is knocked about more; nought for sheet and walling.
    /// These follow from how a stuff is worked: chosen after what is usual in each craft.
    fn thinnest(&self, span: f64) -> Option<f64> {
        let least = if self.can(&["rolled"]) {
            // Sheet iron from one millimetre, bridge plate of eight.
            (span / 1500.0).clamp(0.001, 0.008)
        } else if self.can(&["cast"]) {
            // Iron does not run into a thinner mould than that.
            (span / 800.0).clamp(0.006, 0.02)
        } else if self.can(&["forged", "sintered"]) {
            0.004
        } else if self.can(&["clear"]) {
            // Glass, and paper soaked in oil.
            if self.hard >= 3.0 { 0.002 } else { 0.0002 }
        } else if self.can(&["sawn"]) {
            // An inch board; a slab of sawn stone.
            if self.density < 1000.0 { 0.025 } else { 0.05 }
        } else if self.can(&["split"]) {
            0.008
        } else if self.can(&["poured"]) {
            0.1
        } else if self.can(&["laid"]) {
            if self.stiff <= 0.02e9 || self.density < 300.0 {
                // Straw, felt, foam: a thumb's breadth.
                0.02
            } else if self.bend >= 0.4e6 && self.density < 2000.0 {
                // Comes in sheets, tiles or whole logs that hold together by themselves.
                if self.bend >= 4.0e6 { 0.1 } else { 0.012 }
            } else {
                // Half a brick. What is weaker or rougher needs more to hold together.
                0.11 * base::maths::sqrt((1.27e6 / self.crush.max(1.0e5)).max(1.0))
            }
        } else if self.can(&["drawn", "twisted", "sewn"]) {
            0.0005
        } else if self.can(&["holds_water", "holds_acid"]) {
            // Fired ware, or a moulded skin of plastic.
            if self.stiff >= 40.0e9 { 0.012 } else { 0.002 }
        } else {
            return None;
        };
        Some(least)
    }

    /// The deepest single piece there is of it: a tree, a block from the quarry, a bar
    /// from the hammer. What is poured is as large as its mould.
    fn largest_piece(&self) -> f64 {
        if self.can(&["poured"]) {
            f64::INFINITY
        } else if self.density < 1000.0 {
            0.45
        } else if self.can(&["sawn", "split"]) && self.bend < 20.0e6 {
            1.0
        } else {
            0.3
        }
    }
}

/// Is a material of the kind that can be asked at all? How much of it is another question.
fn fits(does: Does, stuff: &Stuff, size: &Size) -> bool {
    // Lead and tin are so near their melting on a summer's day that they flow, slowly, under any
    // load that lies on them for years: the lead on old roofs has crept down to the gutter. They
    // cover and line, and carry nothing.
    let carries = matches!(does, Does::Wall | Does::Beam | Does::Roof | Does::Arch | Does::Pier);
    if carries && stuff.can(&["cast"]) && stuff.serves_to < FLOWS_BELOW_C { return false; }
    match does {
        Does::Wall => stuff.crush > 0.0 && stuff.can(&["laid", "sawn", "poured", "rolled", "split"]),
        // A course of bricks is no beam. A log, a slab or a casting is. Sheet is one only if
        // it can be riveted or welded up into something deeper.
        Does::Beam | Does::Roof => {
            stuff.can(&["sawn", "split", "poured", "cast", "forged", "riveted", "welded"])
                || (stuff.can(&["laid"]) && stuff.pulls() && !stuff.can(&["rolled"]))
        }
        Does::Arch | Does::Pier => {
            stuff.crush > 0.0
                && (stuff.can(&["sawn", "poured", "cast", "forged", "riveted", "welded"])
                    || (stuff.can(&["laid"]) && !stuff.can(&["rolled"])))
        }
        Does::Vessel => {
            if size.get("acid", 0.0) > 0.0 { stuff.can(&["holds_acid"]) } else { stuff.can(&["holds_water"]) }
        }
        Does::Boiler => stuff.can(&["riveted", "welded", "forged", "cast"]) && stuff.pulls(),
        Does::Wire => stuff.can(&["drawn"]) && stuff.conducts > 0.0,
        Does::Rope => stuff.can(&["twisted"]) && stuff.pull > 0.0,
        Does::Shaft => stuff.can(&["forged", "cast", "sawn"]) && stuff.pulls(),
        Does::Spring => stuff.can(&["springs"]) && stuff.pull > 0.0,
        Does::CuttingEdge => stuff.can(&["edge"]),
        Does::Lining => stuff.can(&["lines"]),
        Does::Insulation => stuff.can(&["laid", "sewn"]) && stuff.heat > 0.0,
        Does::Magnet => stuff.can(&["magnet"]),
        Does::Window => stuff.can(&["clear"]) && stuff.bend > 0.0,
    }
}

/// How much of it does what is asked. None when no amount would.
fn needed(does: Does, stuff: &Stuff, size: &Size, place: &Place) -> Option<Need> {
    let need = match does {
        Does::Wall => stands::wall(stuff, size, place),
        Does::Beam => stands::beam(stuff, size, place),
        Does::Arch => stands::arch(stuff, size, place),
        Does::Pier => stands::pier(stuff, size, place),
        Does::Roof => stands::roof(stuff, size, place),
        Does::Window => stands::window(stuff, size, place),
        Does::Vessel => holds::vessel(stuff, size, place),
        Does::Boiler => holds::boiler(stuff, size, place),
        Does::Lining => holds::lining(stuff, size, place),
        Does::Insulation => holds::insulation(stuff, size, place),
        Does::Wire => pulls::wire(stuff, size, place),
        Does::Rope => pulls::rope(stuff, size, place),
        Does::Shaft => pulls::shaft(stuff, size, place),
        Does::Spring => pulls::spring(stuff, size, place),
        Does::CuttingEdge => pulls::cutting_edge(stuff, size, place),
        Does::Magnet => pulls::magnet(stuff, size, place),
    }?;
    (need.tonnes.is_finite() && need.tonnes > 0.0).then_some(need)
}

/// The least size between two bounds at which everything asked holds. None when it holds
/// nowhere: the thing has outgrown its material. Steps up by tenths and then closes in, so
/// it also finds the first of several.
fn least(from: f64, to: f64, holds: impl Fn(f64) -> bool) -> Option<f64> {
    if holds(from) {
        return Some(from);
    }
    let mut no = from;
    let mut yes = from;
    while !holds(yes) {
        if yes >= to {
            return None;
        }
        no = yes;
        yes = (yes * 1.1).min(to);
    }
    for _ in 0..30 {
        let middle = 0.5 * (no + yes);
        if holds(middle) { yes = middle } else { no = middle }
    }
    Some(yes)
}

/// The answer written as `spine` takes it: goods, hours, what is carried, what is known.
fn choice(ask: &raw::PropertyRecipe, material: &raw::Material, need: &Need, goods: &BTreeMap<&str, &raw::Good>) -> Choice {
    let mut hours = ask.hours;
    // Hours by hand. Machines take their share of them as helpers, at a cost of their own,
    // so the hours by machine that the facts also hold are left to the reader.
    hours.tending += material.work_hours[0] * need.tonnes * need.shaping;
    let mut knows: Vec<String> = material.knows.clone();
    for by in ["any", material.good.as_str(), material.key.as_str()] {
        for idea in ask.knows.get(by).into_iter().flatten() {
            if !knows.contains(idea) {
                knows.push(idea.clone());
            }
        }
    }
    // Rain and rot end a wall, an arch or a tank, and a beam or a post where nothing covers it.
    // A boiler burns out, a rope frays, a pane is broken: how long that takes hangs on the use,
    // and whoever asks says it.
    let (lasts, lasts_bare) = match ask.does {
        Does::Wall | Does::Arch | Does::Vessel => (material.lasts, 0.0),
        Does::Beam | Does::Pier | Does::Roof => (0.0, material.lasts),
        Does::Boiler
        | Does::Wire
        | Does::Rope
        | Does::Shaft
        | Does::Spring
        | Does::CuttingEdge
        | Does::Lining
        | Does::Insulation
        | Does::Magnet
        | Does::Window => (0.0, 0.0),
    };
    Choice {
        material: material.key.clone(),
        goods: bought(material, need.tonnes * OFFCUTS, goods),
        hours,
        moves: vec![raw::Shift { tonnes: need.tonnes * OFFCUTS, along_m: ACROSS_YARD, up_m: need.up_m }],
        knows,
        lasts,
        lasts_bare,
    }
}

/// What has to be bought for so many tonnes of finished work. Brickwork is bricks, and
/// lime and sand by the weight of the bricks; so the bricks are only their share of it.
/// Fuel that goes with a stuff is burnt in making it ready and leaves no weight, and neither
/// does more of the stuff itself: that is what burns off a stone.
fn bought(material: &raw::Material, tonnes: f64, goods: &BTreeMap<&str, &raw::Good>) -> raw::Bill {
    let weighs = |key: &str| goods.get(key).map_or(1.0, |g| if g.weight_kg > 0.0 { g.weight_kg / 1000.0 } else { 1.0 });
    let stays: f64 = material
        .with
        .iter()
        .filter(|(key, _)| **key != material.good && goods.get(key.as_str()).is_some_and(|g| g.family != "fuel"))
        .map(|(key, each)| each * weighs(key))
        .sum();
    let own = tonnes / (1.0 + stays);
    let mut bill = raw::Bill::new();
    bill.insert(material.good.clone(), own / weighs(&material.good));
    for (key, each) in &material.with {
        *bill.entry(key.clone()).or_default() += each * own;
    }
    bill
}

fn all_hours(work: &raw::Work) -> f64 {
    work.hauling + work.tending + work.clerking + work.judging + work.being_there
}
