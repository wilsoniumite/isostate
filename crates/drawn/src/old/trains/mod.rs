//! Trains: the engines from the 1830s to the 2040s and the wagons they draw,
//! each vehicle a thing of its own that the viewer stands on the track by its
//! two pivots (its `stock.rs`), so that a train bends as the line does.
//!
//! What the simulation knows of a railway is where its lines run, when each
//! opened, and what goes over them: the weight over every link and the goods
//! each town sold each other, with the way they went (docs/rules/railways.md,
//! traffic.md). So a train's wagons can be true: `make_up` puts one together
//! from the goods and their weights, `Cargo::of` says which wagon a good of the
//! content wants. It does not know what draws a train: no line is steam, diesel
//! or electric, none has a wire. `Engine` therefore names its traction outright
//! and the year it was built, and who chooses waits for the simulation to learn
//! it. It knows no passengers either, and there are no coaches here.
//!
//! A vehicle points along its site's +x, its middle at the origin, the top of
//! the rail at the origin's height, in the measures the viewer's stock has
//! (`body`). An engine's smoke goes to the smoke buffer, trailing back over its train.

pub mod carriage;
pub(crate) mod engines;
pub(crate) mod rig;
pub(crate) mod wagons;

use crate::old::hash::Seed;
use crate::old::kit::Detail;
use crate::old::mesh::MeshBuf;
use crate::old::palette::Palette;
use crate::old::site::Site;

pub use rig::SCALE;

/// The room between two vehicles, coupling to coupling, in cells (the viewer's `stock::GAP`).
pub const GAP: f32 = 0.0035 * SCALE;

/// What drives an engine. (Not known to the simulation yet: it is told, not guessed.)
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Traction {
    Steam,
    Diesel,
    /// from a wire over the line
    Electric,
    /// from a battery it carries
    Battery,
}

impl Traction {
    pub const ALL: [Traction; 4] = [Traction::Steam, Traction::Diesel, Traction::Electric, Traction::Battery];

    pub fn label(self) -> &'static str {
        match self {
            Traction::Steam => "steam",
            Traction::Diesel => "diesel",
            Traction::Electric => "electric",
            Traction::Battery => "battery",
        }
    }
}

/// An engine: what drives it, and the year it was built, which settles its pattern.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Engine {
    pub traction: Traction,
    pub built: i32,
}

/// The patterns engines were built to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Pattern {
    /// steam, to 1849: a tall chimney, a small boiler, an open footplate
    Early,
    /// steam, 1850 to 1904: the American type the game has always drawn
    American,
    /// steam, from 1905: a long fat boiler, a short chimney, a wide cab
    Great,
    /// to 1989: a long box with a round nose
    Diesel,
    /// to 1989: a box alike at both ends, with its arms
    Electric,
    ModernDiesel,
    ModernElectric,
    /// no cab, no wire, its battery in blocks on its back
    Battery,
}

impl Pattern {
    pub const ALL: [Pattern; 8] = [Pattern::Early, Pattern::American, Pattern::Great, Pattern::Diesel, Pattern::Electric, Pattern::ModernDiesel, Pattern::ModernElectric, Pattern::Battery];

    pub fn label(self) -> &'static str {
        match self {
            Pattern::Early => "early steam",
            Pattern::American => "American type",
            Pattern::Great => "great steam",
            Pattern::Diesel => "diesel",
            Pattern::Electric => "electric",
            Pattern::ModernDiesel => "modern diesel",
            Pattern::ModernElectric => "modern electric",
            Pattern::Battery => "battery",
        }
    }

    /// An engine of this pattern in the middle of its years: what the sheets show.
    pub fn specimen(self) -> Engine {
        let (traction, built) = match self {
            Pattern::Early => (Traction::Steam, 1835),
            Pattern::American => (Traction::Steam, 1868),
            Pattern::Great => (Traction::Steam, 1935),
            Pattern::Diesel => (Traction::Diesel, 1955),
            Pattern::Electric => (Traction::Electric, 1965),
            Pattern::ModernDiesel => (Traction::Diesel, 2010),
            Pattern::ModernElectric => (Traction::Electric, 2010),
            Pattern::Battery => (Traction::Battery, 2042),
        };
        Engine { traction, built }
    }
}

impl Engine {
    pub fn pattern(self) -> Pattern {
        match self.traction {
            Traction::Steam if self.built < 1850 => Pattern::Early,
            Traction::Steam if self.built < 1905 => Pattern::American,
            Traction::Steam => Pattern::Great,
            Traction::Diesel if self.built < 1990 => Pattern::Diesel,
            Traction::Diesel => Pattern::ModernDiesel,
            Traction::Electric if self.built < 1990 => Pattern::Electric,
            Traction::Electric => Pattern::ModernElectric,
            Traction::Battery => Pattern::Battery,
        }
    }

    /// A steam engine draws its coal and water behind it.
    pub fn has_tender(self) -> bool {
        self.traction == Traction::Steam
    }
}

/// What a wagon carries, as its look can say it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Cargo {
    /// coal, coke and charcoal
    Coal,
    /// ore and what is ground from it
    Ore,
    Stone,
    /// clay and bricks
    Clay,
    Timber,
    Grain,
    /// oil, and what is refined and distilled
    Liquid,
    /// anything that wants a roof or a box: cloth, tools, food, machines
    Goods,
}

impl Cargo {
    pub const ALL: [Cargo; 8] = [Cargo::Coal, Cargo::Ore, Cargo::Stone, Cargo::Clay, Cargo::Timber, Cargo::Grain, Cargo::Liquid, Cargo::Goods];

    pub fn label(self) -> &'static str {
        match self {
            Cargo::Coal => "coal",
            Cargo::Ore => "ore",
            Cargo::Stone => "stone",
            Cargo::Clay => "clay",
            Cargo::Timber => "timber",
            Cargo::Grain => "grain",
            Cargo::Liquid => "oil",
            Cargo::Goods => "goods",
        }
    }

    /// What a good of the content is to a wagon, by the good's name there
    /// (`data/matter/content.toml`). A good no line here knows goes in a van.
    pub fn of(good: &str) -> Cargo {
        match good {
            "coal" | "coke" | "charcoal" | "el_c" => Cargo::Coal,
            "stone" | "lime" | "crushed_limestone" | "crushed_limestone_ore_typical" | "mat_ashlar" | "ore_gypsum_bed_ore_lean" => Cargo::Stone,
            "clay" | "bricks" | "firebrick" => Cargo::Clay,
            "timber" | "lumber" => Cargo::Timber,
            "grain" => Cargo::Grain,
            "oil" | "min_crude_oil" | "ore_oil_field_ore_rich_60_m" | "cpd_c12h26" | "cpd_h2so4" | "cpd_hcl" | "ore_lithium_brine_ore_rich_50_m" => Cargo::Liquid,
            "iron_ore" => Cargo::Ore,
            g if g.starts_with("ore_") || g.starts_with("crushed_") || g.starts_with("min_") => Cargo::Ore,
            _ => Cargo::Goods,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WagonKind {
    /// an open box, its load heaped over it
    Open,
    /// emptied through its floor
    Hopper,
    Van,
    Tank,
    /// a flat with stakes
    Timber,
    /// a flat with containers
    Boxes,
    /// the guard's, at the tail
    Brake,
}

impl WagonKind {
    pub const ALL: [WagonKind; 7] = [WagonKind::Open, WagonKind::Hopper, WagonKind::Van, WagonKind::Tank, WagonKind::Timber, WagonKind::Boxes, WagonKind::Brake];

    pub fn label(self) -> &'static str {
        match self {
            WagonKind::Open => "open wagon",
            WagonKind::Hopper => "hopper",
            WagonKind::Van => "van",
            WagonKind::Tank => "tank wagon",
            WagonKind::Timber => "timber flat",
            WagonKind::Boxes => "container flat",
            WagonKind::Brake => "brake van",
        }
    }
}

/// How a wagon is made, by when it was.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Make {
    /// to 1904: short, of boards, on four wheels
    Timber,
    /// to 1964: longer, of steel, on four wheels
    Steel,
    /// after: long, on bogies
    Late,
}

impl Make {
    pub const ALL: [Make; 3] = [Make::Timber, Make::Steel, Make::Late];

    pub fn of(built: i32) -> Make {
        match built {
            ..=1904 => Make::Timber,
            1905..=1964 => Make::Steel,
            _ => Make::Late,
        }
    }
}

/// The last year a goods train had a brake van: after it the brakes of the whole train were the driver's.
pub const LAST_BRAKE_VAN: i32 = 1984;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Wagon {
    pub kind: WagonKind,
    pub built: i32,
    /// what it is built and painted for (a brake van: nothing)
    pub cargo: Option<Cargo>,
    /// whether its load is in it, or it goes back for more
    pub full: bool,
}

impl Wagon {
    /// The wagon a load goes in, in a year. `boxed`: goods go by container
    /// there (both its towns hold the rung `container` of the lorry's ladder,
    /// `data/matter/tasks.toml`; the record's `use_rungs`).
    pub fn for_load(load: Cargo, year: i32, boxed: bool) -> Wagon {
        let late = Make::of(year) == Make::Late;
        let kind = match load {
            Cargo::Coal | Cargo::Ore | Cargo::Stone if late => WagonKind::Hopper,
            Cargo::Grain if late => WagonKind::Hopper,
            Cargo::Coal | Cargo::Ore | Cargo::Stone | Cargo::Clay => WagonKind::Open,
            Cargo::Timber => WagonKind::Timber,
            // (oil went in barrels, in vans, until the first tank wagons of 1865)
            Cargo::Liquid if year >= 1865 => WagonKind::Tank,
            Cargo::Goods if boxed => WagonKind::Boxes,
            Cargo::Grain | Cargo::Liquid | Cargo::Goods => WagonKind::Van,
        };
        Wagon { kind, built: year, cargo: Some(load), full: true }
    }

    /// What is in it now.
    pub fn load(self) -> Option<Cargo> {
        self.cargo.filter(|_| self.full)
    }

    /// The same wagon going back with nothing in it.
    pub fn empty(self) -> Wagon {
        Wagon { full: false, ..self }
    }
}

/// The wagons of a goods train: `most` of them shared out among its loads by
/// their weights, a load's wagons together and the heaviest load first, and in
/// the years that had one a brake van behind them (over and above `most`).
/// What is too light for a wagon of its own is left out; the heaviest never is.
pub fn make_up(loads: &[(Cargo, f32)], year: i32, boxed: bool, most: usize) -> Vec<Wagon> {
    // (what looks alike rides together)
    let mut by: Vec<(Cargo, f32)> = Vec::new();
    for &(c, w) in loads.iter().filter(|l| l.1 > 0.0) {
        match by.iter_mut().find(|b| b.0 == c) {
            Some(b) => b.1 += w,
            None => by.push((c, w)),
        }
    }
    by.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    // each wagon goes to the load that is furthest short of its share, by Sainte-Lague's
    // divisors (1, 3, 5 ...), which favour neither the heavy loads nor the light
    let mut n = vec![0usize; by.len()];
    if !by.is_empty() {
        for _ in 0..most {
            let mut best = 0;
            for i in 1..by.len() {
                if by[i].1 / (2 * n[i] + 1) as f32 > by[best].1 / (2 * n[best] + 1) as f32 {
                    best = i;
                }
            }
            n[best] += 1;
        }
    }
    let mut out: Vec<Wagon> = by.iter().zip(&n).flat_map(|(&(c, _), &n)| std::iter::repeat_n(Wagon::for_load(c, year, boxed), n)).collect();
    if !out.is_empty() && year <= LAST_BRAKE_VAN {
        out.push(Wagon { kind: WagonKind::Brake, built: year, cargo: None, full: false });
    }
    out
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum What {
    Engine(Engine),
    /// the tender of a steam engine
    Tender(Engine),
    Wagon(Wagon),
}

/// One vehicle of a train.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vehicle {
    pub what: What,
    /// the line's own numbers: its company's colours, the same on all its engines
    pub line: Seed,
    /// the vehicle's own: a van's paint, how its logs lie
    pub seed: Seed,
    pub detail: Detail,
}

/// A vehicle's length about its middle and where it stands on the track, in
/// cells along its own +x: its ends, both counted outward, and its front and
/// rear pivots (the axle or the bogie each end rests on). The viewer's `stock::Body`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Body {
    pub front: f32,
    pub back: f32,
    pub pivots: (f32, f32),
}

impl What {
    pub fn body(self) -> Body {
        let b = |front: f32, back: f32, a: f32, c: f32| Body { front: front * SCALE, back: back * SCALE, pivots: (a * SCALE, c * SCALE) };
        match self {
            What::Engine(e) => match e.pattern() {
                Pattern::Early => b(0.0242, 0.0228, 0.0145, -0.0175),
                Pattern::American => b(0.044, 0.0325, 0.0215, -0.019),
                Pattern::Great => b(0.0438, 0.0352, 0.0238, -0.0135),
                Pattern::Diesel => b(0.0366, 0.0374, 0.0212, -0.0212),
                Pattern::Electric => b(0.0379, 0.0379, 0.0212, -0.0212),
                Pattern::ModernDiesel | Pattern::ModernElectric => b(0.0392, 0.0392, 0.0215, -0.0215),
                Pattern::Battery => b(0.0369, 0.0369, 0.0195, -0.0195),
            },
            What::Tender(e) => match e.pattern() {
                Pattern::Early => b(0.0112, 0.0126, 0.0062, -0.0062),
                Pattern::Great => b(0.0195, 0.0209, 0.0115, -0.0115),
                _ => b(0.018, 0.018, 0.011, -0.011),
            },
            What::Wagon(w) => {
                let (half, pivot) = wagons::size(w.kind, Make::of(w.built));
                b(half + 0.0014, half + 0.0014, pivot, -pivot)
            }
        }
    }
}

/// A train's vehicles from its engine back: the engine, its tender if it has one, its wagons.
pub fn train(engine: Engine, wagons: &[Wagon], line: Seed, detail: Detail) -> Vec<Vehicle> {
    let head = std::iter::once(What::Engine(engine)).chain(engine.has_tender().then_some(What::Tender(engine)));
    head.chain(wagons.iter().map(|&w| What::Wagon(w)))
        .enumerate()
        .map(|(i, what)| Vehicle { what, line, seed: Seed::new(line.pick(50 + i as i32), line.pick(90 + i as i32)), detail })
        .collect()
}

/// A vehicle on level track: an engine, a tender or a wagon. `smoke` takes what
/// a steam engine breathes out.
///
/// From far off, its box, its boiler and its chimney on a dark strip. At the
/// distance the game is played from, its wheels or bogies, its windows as one
/// pane, its load, its bands of paint, an electric's arm. Close to, the rods,
/// lamps, buffers, hoops and grilles.
pub fn vehicle(solid: &mut MeshBuf, smoke: &mut MeshBuf, site: &Site, v: &Vehicle, pal: &Palette) {
    let mut r = rig::Rig::new(solid, smoke, site, v.detail, pal);
    match v.what {
        What::Engine(e) => {
            engines::engine(&mut r, v, e.pattern());
        }
        What::Tender(e) => {
            engines::tender(&mut r, v, e.pattern());
        }
        What::Wagon(w) => {
            wagons::wagon(&mut r, v, w);
        }
    }
}
