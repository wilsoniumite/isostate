//! The box of parts everything seen is put together from (design pages 16 and 17).
//!
//! Knows: shapes, a small set of inks, and one scale of detail measured by a house.
//! Does not know: the economy, places, or the graphics card.
//! Promises: the same [`Piece`] is the same mesh, always.
//!
//! The list of pieces is here, and [`Kit`], which whoever draws them implements. The drawn assets
//! of the earlier version are in the crate `drawn`. [`Plain`] puts up bare blocks of the right
//! size and ink, and stands in for whatever nobody has drawn yet.
//!
//! **Who says what colour a thing is.** Whoever puts a thing down says it by an [`Ink`]: red
//! brick, slate. Whoever draws it gives each corner a [`Dye`]: that same ink, or a colour of its
//! own, darker under the eaves and at the foot of a wall, and one word for how it [`Behaves`].

mod blocks;
mod every;
mod farm;
mod house;
mod living;
mod mine;
mod plant;
mod public;
mod site;
mod vehicle;
mod vessel;
mod way;

use base::*;
use facts::PlantShape;
use serde::{Deserialize, Serialize};

/// Flat faces in plain colours. Metres; y is up; the piece stands on nought, its front to -z.
///
/// `points`, `faces` and `dyes` go together, one entry of each for every point: where it
/// is, which way the flat face it belongs to looks, and in what colour. Three `corners`
/// make a triangle, and turn left as one looks at it from outside.
///
/// Whatever has a length lies along x: hedges, walls, bridges, quays, conveyors, terraces.
/// Whatever goes looks to -z, as fronts do.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mesh {
    pub points: Vec<[f32; 3]>,
    pub faces: Vec<[f32; 3]>,
    pub dyes: Vec<Dye>,
    pub corners: Vec<u32>,
    /// Of a plant that wears all its year at once ([`TreeState::Year`]), an entry for every point: when that is there.
    /// [`ALWAYS`]; a number below [`IN_LEAF`] for a leaf or a petal, of which those with the lowest come first and go last;
    /// [`IN_LEAF`] for what stands as long as most of its kind have leaves, and [`OUT_OF_LEAF`] for what stands in its place
    /// when they have none. Empty for everything else.
    pub numbers: Vec<u8>,
    /// How many of its `corners` are blossom, which come first, and how many after them are the plant in leaf. The rest is
    /// the same plant bare. Nought and nought for everything else.
    pub stretches: [u32; 2],
}

/// Entries of [`Mesh::numbers`].
pub const ALWAYS: u8 = 255;
pub const IN_LEAF: u8 = 254;
pub const OUT_OF_LEAF: u8 = 253;

/// What one corner of a face is coloured with. Between the corners of a face one colour runs
/// over into the next, which is how a wall gets darker toward its foot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dye {
    /// One of the small set, by name.
    Ink(Ink),
    /// A colour of its own as it is written on a page (sRGB: red, green, blue), with the shade it
    /// stands in already in it.
    Own([u8; 3], Behaves),
}
impl Default for Dye { fn default() -> Dye { Dye::Ink(Ink::default()) } }

/// How a surface answers to light, to snow and to the time of year.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum Behaves {
    /// Dull, and snow lies on it where it faces the sky.
    #[default] Plain,
    /// Its green goes with the year, and bleaches in a drought.
    Leaf,
    /// Shows the sky by day, and at night the lamp behind it.
    Glass,
    Metal,
    /// A fire or a lamp: shines by itself.
    Glowing,
    /// No snow stays on it: a coat, a wheel, the mouth of a flue, a road that is driven on.
    Bare,
    /// Standing water, which is ice when the land is white.
    Freezes,
    /// Green all year, and snow stays on it where any other slope as steep would shed it.
    Needles,
    /// A leaf that falls, and toward which colour it turns before that.
    TurnsAmber, TurnsRusset, TurnsYellow, TurnsRed,
    Petal,
}

/// A colour by name. What it looks like depends on the season, snow and light, and is
/// decided when it is drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum Ink {
    #[default] Plaster, Limewash, RedBrick, YellowBrick, DarkBrick, GreyStone, PaleStone, Timber, DarkTimber, Thatch, RedTile, Slate,
    Tin, Rust, Iron, Steel, Glass, LitGlass, Concrete, Tar, Paint1, Paint2, Paint3, Leaf, DarkLeaf, PaleLeaf, Needle, Blossom, Bark,
    Straw, Grain, Grass, DryGrass, Mud, Sand, Gravel, Coal, Ore, Snow, Water, Smoke, Steam, Hide, WhiteHide, DarkHide, Cloth1, Cloth2, Cloth3, Glow, Panel,
    /// Leaves in autumn. New inks go at the end.
    Russet, Amber,
    /// What wheels and spades raise from dry ground. As smoke it stays low and trails behind.
    Dust,
}

/// How close one is looking.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Detail { Near, Usual, Far }

/// Something to be put together. Whatever differs in the mesh is in here, and nothing
/// that does not, because equal pieces are made once and drawn many times.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Piece {
    pub what: PieceWhat,
    /// Small differences between one and the next: 0 to 7. For people an odd one is a woman. For
    /// what sails (`Sailer`, `Smack`, `Barge`) one from 4 up lies at anchor with her sails furled.
    pub turn: u8,
}

/// Sizes are in decimetres, so that pieces can be compared.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum PieceWhat {
    House(House),
    /// A building or a vessel of a works, one step of what it does.
    Plant(PlantPart),
    Mine(MinePart),
    Public(Public),
    Farm(FarmPart),
    /// `key` says which plant of the facts it is; nought for one that nobody has named.
    Tree { key: Key, shape: PlantShape, tall: u16, hard: bool, state: TreeState },
    Animal { key: Key, male: bool, state: AnimalState },
    Vehicle(Vehicle),
    Way(WayPart),
    Person { dress: u8, state: PersonState },
    /// A heap of something, so wide.
    Heap { ink: Ink, wide: u16 },
    Scaffold { wide: u16, deep: u16, tall: u16, steel: bool },
    Crane { tall: u16, kind: u8 },
    Ruin { wide: u16, deep: u16, tall: u16 },
    Field(FieldPart),
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct House {
    pub style: Style,
    /// The decade it was built, 175 to 205.
    pub decade: u8,
    pub wide: u16,
    pub deep: u16,
    pub storeys: u8,
    pub wall: Ink,
    pub roof: Ink,
    /// Joined on the left, on the right.
    pub joined: [bool; 2],
    pub shop: bool,
    pub state: State,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Style {
    Cabin, Sod, Cottage, Farmhouse, TimberFrame, PlainFront, WeaverCottage, Terrace, BayTerrace, Villa, CourtBlock, OverShops,
    Pair, Detached, Estate, Bungalow, LowFlats, Slab, Tower, BalconyFlats, SteppedFlats, MillFlats, SteepNorth, WhiteLowTile, CourtFlatRoof, RaisedDeepEaves,
    /// Rows of a crowded town: behind one front as if they were a palace, back to back round a court
    /// with one pump, and flats on a common stair. The facts have no builds for them yet.
    FrontedTerrace, BackToBacks, Tenement,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum State { #[default] InUse, Empty, Cold, Broken, Roofless }

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct PlantPart {
    pub what: PlantWhat,
    pub decade: u8,
    pub wide: u16, pub deep: u16, pub tall: u16,
    pub wall: Ink,
    pub state: State,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum PlantWhat {
    Workshop, Mill, SawRoof, Hall, PaleFactory, Shed, CleanHall, Office, Gatehouse, BoilerHouse, EngineHouse, WaterWheel, Windmill,
    Furnace, BlastFurnace, BottleKiln, RoundKiln, LongKiln, CokeOvens, Converter, ArcFurnace, Chimney, Flare,
    Tank, Gasholder, Silo, Column, Vat, CoolingTower, Pond, Conveyor, PipeBridge, YardCrane, Gantry, Transformers, Wall, Gate, Slipway, Turbine, PanelRow, Reactor, Dam,
    /// A house of glass for what wants a warmer sky, and a stack of the steel boxes that ships carry.
    Glasshouse, Boxes,
    /// Water held up high for a town or a works, and goods stacked in the open. `wall` says what is
    /// stacked: trunks for `DarkTimber`, boards for `Timber`, metal for `Iron` and its like, bricks and
    /// blocks by their own ink, bales and sacks for `Limewash`, crates for `Paint2`, else barrels.
    WaterTower, Stacks,
    /// A mill with the wheel at its own side: where nothing else is driven by the water.
    Watermill,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum MinePart { HorseGin, EngineHouse, Headframe { steel: bool, tall: u16 }, WindingTower, Washery, Adit, Derrick { decade: u8 }, NoddingPump, Wellhead { decade: u8 }, Sluice, SaltPans, Tip { wide: u16, tall: u16, green: bool }, Digger { decade: u8 },
    /// Afloat on the pond it digs before it and fills behind it, and the tall timber house where
    /// gravel is washed on its way down.
    Dredge, WashHouse }

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Public {
    Cross, MarketHall, Church { wide: u16, spire: bool },
    /// `size` is 0 for one of a village or a quarter, 1 for the usual one, 2 for the largest of a city.
    School { size: u8, decade: u8 }, University { decade: u8 }, TownHall { size: u8, decade: u8 }, Court { decade: u8 }, Library { decade: u8 }, Hospital { size: u8, decade: u8 },
    CareHome { decade: u8 }, Workhouse, Bank, DepartmentStore { decade: u8 }, ShoppingCentre, CarPark, Bandstand, Grave, Fountain,
    /// What stands on a playing field: two posts and a bar, in later years with a net behind them, and
    /// the house in which one changes and looks on.
    Goal { net: bool }, Pavilion,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum FarmPart { Barn { decade: u8, wide: u16 }, Rick, DutchBarn, Silo { decade: u8 }, SteelShed { wide: u16 }, Parlour, Corral, GrainStore, Woodpile, Privy,
    /// A low range for cattle or carts, a store of corn on stones that rats cannot climb, a wide open
    /// tank, and the mast that steers a tractor with nobody on it.
    Byre { decade: u8 }, Granary, SlurryStore, Mast,
    /// Round a house as well: a room for its motor car, and the shed on a bed that somebody rents.
    Garage { decade: u8 }, PlotShed }

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum FieldPart { Hedge, StoneWall, Rails, Wire, Gate, Stook, HayCock, Bale, Row { ink: Ink, tall: u8 },
    /// Beans up their poles, on a bed.
    Beans }

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum TreeState {
    Leaf, Autumn, Bare, Young, Stump, Stack, InFlower,
    /// All that it is in a year, in one mesh ([`Mesh::numbers`]): the drawing looks up what the weather has made of it where
    /// it stands, and no patch of land is made anew because leaves fall. Does it shed them, and in which month does it
    /// flower, 0 for January, if it is seen to?
    Year { sheds: bool, blooms: Option<u8> },
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum AnimalState { Standing, Grazing, Walking, WithYoung, WinterCoat, Flying }
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum PersonState {
    Walking, Carrying, Working,
    /// With a spade, with a barrow before them, with a scythe or a rake, behind a table with something
    /// to sell, a child at play, somebody who waits with a bag, and somebody who sits on the ground beside
    /// all that they own.
    Digging, Barrow, Reaping, Selling, Playing, Waiting, Sitting,
    /// With a basket among the stalls or along a street, by day, and on his way home across the empty place by night ([`Piece::hours`]).
    Buying, Passing, Late,
    /// With a basket of seed at the hip, a hoe, a flail, a crook and an axe.
    Sowing, Hoeing, Flailing, Herding, Felling,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Vehicle { pub what: VehicleWhat, pub decade: u8, pub load: Load }
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum VehicleWhat { PackHorse, Cart, Wagon, Coach, Bicycle, Car, Bus, Lorry, Tram, Engine, Truck, Carriage, Rowboat, Barge, Smack, Sailer, Steamer, MotorShip, ContainerShip, Ferry, Plough, Reaper, Tractor, Combine, Aeroplane,
    /// An engine by what drives it, where that is known; `Engine` is whatever its years had. A steam
    /// engine has its tender behind it.
    SteamEngine, DieselEngine, ElectricEngine, BatteryEngine, BrakeVan,
    /// On the narrow track of a pit or a works, and the great truck that does without one.
    PitEngine, PitTub, Hauler,
    /// The engine that is drawn from farm to farm to drive a threshing machine.
    PortableEngine,
    /// A closed car for loads, and a carriage for one or two with one horse.
    Van, Cab,
    /// As wide as a lock of the old canals, a boat that fishes under steam or a motor, one that pulls
    /// others, and one that is a row of tanks.
    NarrowBoat, Trawler, Tug, Tanker,
    /// A plough behind two pairs of oxen; a box that sows in rows; a wagon with ladders for sheaves and
    /// hay; the machine that threshes; and a tractor with long arms that sprays.
    OxPlough, Drill, HarvestWagon, Thresher, Sprayer }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Load { #[default] Empty, Coal, Ore, Stone, Timber, Sacks, Barrels, Animals, Liquid, Crates, Cars, Containers }

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum WayPart {
    /// So long a piece, so high, of an ink.
    StoneArch { long: u16, high: u16, ink: Ink }, TimberBridge { long: u16, high: u16 }, IronBridge { long: u16, high: u16 }, Truss { long: u16, high: u16 }, ConcreteBridge { long: u16, high: u16 },
    /// Hung on cables: from one tower to the next in a bow, or `stayed` by straight ones.
    Cable { long: u16, high: u16, stayed: bool },
    /// The pier of a bridge that has no deck yet.
    Pier { high: u16, ink: Ink }, TunnelMouth { rail: bool, decade: u8, ink: Ink }, Lock { high: u16 }, LockCottage,
    /// From a halt, 0, by way of a village, a town and a city to a terminus of many tracks, 4.
    Station { size: u8, decade: u8 }, SignalBox, Signal { decade: u8 }, BufferStop, Crossing { decade: u8 },
    /// A landing stage of stone. The scene lays the long quays of a harbour as ground.
    Quay { long: u16 }, Lighthouse, HarbourCrane { decade: u8 }, Pylon { decade: u8 }, Substation, Lamp { kind: u8 }, TollHouse, PetrolStation { decade: u8 }, MarketStall,
    /// The same when the market is over: its poles and boards on the ground, and the cloth rolled up on them.
    StallPacked,
    /// The engine that winds wagons up a slope, and the shed of the one that pushes from behind.
    WindingHouse, EngineShed,
    /// Rails on piers, so many bays of them, from which wagons let their coal fall into the bays below; one
    /// comes up by a slope at the end of -x. The bays are open to the front.
    CoalDrops { bays: u8, ink: Ink },
    /// The wires over an electric line from one mast to the next, [`OVERHEAD_M`] of them, and the masts at the
    /// end one comes from. It runs toward -z, since it leans up a slope as a train does. `half` is half of
    /// the bed as the tracks are laid on it, and `reach` how far from the middle a mast stands.
    Overhead { half: u16, reach: u16, tracks: u8, decade: u8 },
    /// A board that says where the roads go, so wide, and one on a beam over a road so wide.
    RoadSign { wide: u16 }, SignGantry { wide: u16 },
    /// White water behind a ship so long and so wide, out to so far on either side of her, from her stern
    /// as the middle; she goes toward -z.
    Wake { long: u16, wide: u16, out: u16 },
}

/// Metres of line that one piece of [`WayPart::Overhead`] hangs over.
pub const OVERHEAD_M: f32 = 50.0;

/// When a thing is there to be seen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hours { Always, Day, Night }

impl Piece {
    /// A market is over in the evening, and children are at home. The drawing shows such a piece by how dark it is and not by the day of the patch, so that nothing is laid anew at
    /// dusk; and not all at one moment, but by how each is turned.
    pub fn hours(&self) -> Hours {
        match &self.what {
            PieceWhat::Way(WayPart::MarketStall) | PieceWhat::Person { state: PersonState::Selling | PersonState::Buying | PersonState::Passing | PersonState::Playing, .. } => Hours::Day,
            PieceWhat::Way(WayPart::StallPacked) | PieceWhat::Person { state: PersonState::Late, .. } => Hours::Night,
            _ => Hours::Always,
        }
    }
    /// Is it there when it is so dark, from 0 by day to 1 at night?
    pub fn is_there(&self, dark: f32) -> bool {
        let goes = 0.35 + 0.04 * f32::from(self.turn % 8);
        match self.hours() { Hours::Always => true, Hours::Day => dark < goes, Hours::Night => dark >= goes }
    }
}

pub trait Kit: Send + Sync {
    fn make(&self, piece: &Piece, detail: Detail) -> Mesh;
    /// Metres it stands on, for whoever has to put things beside each other.
    fn stands_on(&self, piece: &Piece) -> [f32; 2];
}

/// Bare blocks of the right size, for whatever nobody has drawn.
///
/// A size of nought in a piece means the usual one for its kind.
pub struct Plain;

impl Kit for Plain {
    fn make(&self, piece: &Piece, detail: Detail) -> Mesh {
        let mut b = blocks::Blocks::new(detail);
        let turn = piece.turn % 8;
        match &piece.what {
            PieceWhat::House(h) => house::make(&mut b, h, turn),
            PieceWhat::Plant(p) => plant::make(&mut b, p, turn),
            PieceWhat::Mine(m) => mine::make(&mut b, m, turn),
            PieceWhat::Public(p) => public::make(&mut b, p, turn),
            PieceWhat::Farm(f) => farm::make(&mut b, f, turn),
            PieceWhat::Tree { shape, tall, hard, state, .. } => living::tree(&mut b, *shape, *tall, *hard, *state, turn),
            PieceWhat::Animal { key, state, .. } => living::animal(&mut b, *key, *state, turn),
            PieceWhat::Vehicle(v) => vehicle::make(&mut b, v, turn),
            PieceWhat::Way(w) => way::make(&mut b, w, turn),
            PieceWhat::Person { dress, state } => living::person(&mut b, *dress, *state, turn),
            PieceWhat::Heap { ink, wide } => site::heap(&mut b, *ink, blocks::dm(*wide, 6.0), turn),
            PieceWhat::Scaffold { wide, deep, tall, steel } => site::scaffold(&mut b, blocks::dm(*wide, 8.0), blocks::dm(*deep, 8.0), blocks::dm(*tall, 7.0), *steel),
            PieceWhat::Crane { tall, kind } => site::crane(&mut b, blocks::dm(*tall, 14.0), *kind, turn),
            PieceWhat::Ruin { wide, deep, tall } => house::shell(&mut b, blocks::dm(*wide, 9.0), blocks::dm(*deep, 7.0), blocks::dm(*tall, 4.0), Ink::GreyStone, turn),
            PieceWhat::Field(f) => farm::field(&mut b, f, turn),
        }
        b.mesh
    }

    fn stands_on(&self, piece: &Piece) -> [f32; 2] {
        // The makers ask the same tables, so a piece never stands on other ground than this.
        let first = |s: [f32; 3]| [s[0], s[1]];
        match &piece.what {
            PieceWhat::House(h) => house::size(h),
            PieceWhat::Plant(p) => first(plant::size(p)),
            PieceWhat::Mine(m) => first(mine::size(m)),
            PieceWhat::Public(p) => first(public::size(p)),
            PieceWhat::Farm(f) => first(farm::size(f)),
            PieceWhat::Tree { shape, tall, state, .. } => first(living::tree_size(*shape, *tall, *state)),
            PieceWhat::Animal { key, .. } => first(living::animal_size(*key)),
            PieceWhat::Vehicle(v) => first(vehicle::size(v)),
            PieceWhat::Way(w) => first(way::size(w)),
            PieceWhat::Person { .. } => first(living::PERSON),
            PieceWhat::Heap { wide, .. } => site::heap_size(blocks::dm(*wide, 6.0)),
            PieceWhat::Scaffold { wide, deep, .. } => [blocks::dm(*wide, 8.0), blocks::dm(*deep, 8.0)],
            PieceWhat::Crane { tall, kind } => site::crane_size(blocks::dm(*tall, 14.0), *kind),
            PieceWhat::Ruin { wide, deep, .. } => [blocks::dm(*wide, 9.0), blocks::dm(*deep, 7.0)],
            PieceWhat::Field(f) => first(farm::field_size(f)),
        }
    }
}

/// One of everything there is to draw, in groups, for the sheet on which each is judged
/// beside a house (design page 17: "Every asset can be seen beside a house on one sheet").
pub fn showroom() -> Vec<(&'static str, Vec<Piece>)> { every::every() }

/// The house that stands beside it.
pub fn measure() -> Piece { every::measure() }
