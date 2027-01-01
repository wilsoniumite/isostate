//! One of everything, for the sheet on which each piece is judged beside a house. A new
//! kind of piece belongs in here as well, or nobody will ever look at it.

use crate::*;
use base::key_of;

fn piece(what: PieceWhat, turn: u8) -> Piece { Piece { what, turn } }

/// The house every other thing is held against.
pub(crate) fn measure() -> Piece { house(Style::Terrace, 186, 2, Ink::RedBrick, Ink::Slate, State::InUse) }

fn house(style: Style, decade: u8, storeys: u8, wall: Ink, roof: Ink, state: State) -> Piece {
    piece(PieceWhat::House(House { style, decade, wide: 0, deep: 0, storeys, wall, roof, joined: [false; 2], shop: false, state }), 2)
}

pub(crate) fn every() -> Vec<(&'static str, Vec<Piece>)> {
    vec![
        ("houses", houses()),
        ("works", plants()),
        ("mines", mines()),
        ("public", publics()),
        ("farms", farms()),
        ("fields", fields()),
        ("trees", trees()),
        ("animals", animals()),
        ("vehicles", vehicles()),
        ("ways", ways()),
        ("people", people()),
        ("sites", sites()),
    ]
}

fn houses() -> Vec<Piece> {
    let rows: [(Style, u8, u8, Ink, Ink); 29] = [
        (Style::Cabin, 175, 1, Ink::Timber, Ink::DarkTimber),
        (Style::Sod, 176, 1, Ink::Mud, Ink::Grass),
        (Style::Cottage, 176, 1, Ink::Limewash, Ink::Thatch),
        (Style::Farmhouse, 178, 2, Ink::GreyStone, Ink::Slate),
        (Style::TimberFrame, 175, 2, Ink::Plaster, Ink::RedTile),
        (Style::PlainFront, 179, 3, Ink::YellowBrick, Ink::Slate),
        (Style::WeaverCottage, 180, 2, Ink::GreyStone, Ink::Slate),
        (Style::Terrace, 186, 2, Ink::RedBrick, Ink::Slate),
        (Style::BayTerrace, 189, 2, Ink::RedBrick, Ink::Slate),
        (Style::Villa, 187, 2, Ink::PaleStone, Ink::Slate),
        (Style::CourtBlock, 189, 5, Ink::Plaster, Ink::RedTile),
        (Style::OverShops, 188, 3, Ink::RedBrick, Ink::Slate),
        (Style::Pair, 193, 2, Ink::RedBrick, Ink::RedTile),
        (Style::Detached, 196, 2, Ink::YellowBrick, Ink::RedTile),
        (Style::Estate, 195, 3, Ink::RedBrick, Ink::RedTile),
        (Style::Bungalow, 195, 1, Ink::Plaster, Ink::RedTile),
        (Style::LowFlats, 196, 3, Ink::YellowBrick, Ink::Tar),
        (Style::Slab, 196, 10, Ink::Concrete, Ink::Tar),
        (Style::Tower, 197, 16, Ink::Concrete, Ink::Tar),
        (Style::BalconyFlats, 201, 5, Ink::Limewash, Ink::Tar),
        (Style::SteppedFlats, 203, 6, Ink::Limewash, Ink::Tar),
        (Style::MillFlats, 185, 5, Ink::RedBrick, Ink::Slate),
        (Style::FrontedTerrace, 182, 3, Ink::YellowBrick, Ink::Slate),
        (Style::BackToBacks, 184, 2, Ink::RedBrick, Ink::Slate),
        (Style::Tenement, 188, 4, Ink::GreyStone, Ink::Slate),
        (Style::SteepNorth, 180, 2, Ink::DarkTimber, Ink::Slate),
        (Style::WhiteLowTile, 180, 1, Ink::Limewash, Ink::RedTile),
        (Style::CourtFlatRoof, 180, 1, Ink::Plaster, Ink::Mud),
        (Style::RaisedDeepEaves, 185, 1, Ink::Timber, Ink::Thatch),
    ];
    let mut all: Vec<Piece> = rows.into_iter().map(|(style, decade, storeys, wall, roof)| house(style, decade, storeys, wall, roof, State::InUse)).collect();
    // The same in other ages, other stuffs and other hands.
    let later: [(Style, u8, u8, Ink, Ink, u8); 26] = [
        (Style::Cottage, 175, 1, Ink::Limewash, Ink::Thatch, 0), (Style::Cottage, 175, 2, Ink::DarkTimber, Ink::RedTile, 3), (Style::Cottage, 180, 2, Ink::GreyStone, Ink::Slate, 5),
        (Style::Cottage, 185, 2, Ink::RedBrick, Ink::Slate, 1), (Style::Cottage, 179, 1, Ink::Plaster, Ink::RedTile, 4), (Style::Farmhouse, 176, 1, Ink::Limewash, Ink::Thatch, 1),
        (Style::TimberFrame, 175, 3, Ink::DarkTimber, Ink::RedTile, 4), (Style::PlainFront, 178, 3, Ink::Limewash, Ink::RedTile, 6), (Style::PlainFront, 182, 4, Ink::RedBrick, Ink::Slate, 1),
        (Style::Terrace, 184, 3, Ink::YellowBrick, Ink::Slate, 3), (Style::Terrace, 183, 2, Ink::GreyStone, Ink::Slate, 6), (Style::Terrace, 196, 3, Ink::RedBrick, Ink::RedTile, 4),
        (Style::Terrace, 200, 3, Ink::YellowBrick, Ink::Slate, 5), (Style::Villa, 184, 2, Ink::Limewash, Ink::Slate, 1), (Style::Villa, 188, 2, Ink::RedBrick, Ink::RedTile, 4),
        (Style::Pair, 195, 2, Ink::RedBrick, Ink::Slate, 1), (Style::Pair, 198, 2, Ink::YellowBrick, Ink::RedTile, 5), (Style::Detached, 193, 2, Ink::Limewash, Ink::RedTile, 3),
        (Style::Detached, 199, 2, Ink::RedBrick, Ink::RedTile, 6), (Style::Bungalow, 192, 1, Ink::Limewash, Ink::RedTile, 1), (Style::Bungalow, 194, 1, Ink::Limewash, Ink::Tin, 6),
        (Style::Estate, 193, 2, Ink::Limewash, Ink::RedTile, 2), (Style::OverShops, 192, 5, Ink::Plaster, Ink::RedTile, 2), (Style::OverShops, 200, 6, Ink::Limewash, Ink::Tar, 3),
        (Style::Tower, 200, 20, Ink::Plaster, Ink::Tar, 4), (Style::CourtBlock, 200, 6, Ink::Limewash, Ink::Tar, 1),
    ];
    for (style, decade, storeys, wall, roof, turn) in later { all.push(Piece { turn, ..house(style, decade, storeys, wall, roof, State::InUse) }); }
    // One house through its decline, and one with a shop below.
    for state in [State::Empty, State::Broken, State::Roofless] {
        all.push(house(Style::Terrace, 186, 2, Ink::RedBrick, Ink::Slate, state));
    }
    all.push(piece(
        PieceWhat::House(House { style: Style::OverShops, decade: 189, wide: 0, deep: 0, storeys: 3, wall: Ink::RedBrick, roof: Ink::Slate, joined: [true; 2], shop: true, state: State::InUse }),
        5,
    ));
    all
}

fn plants() -> Vec<Piece> {
    use PlantWhat::*;
    let rows: [(PlantWhat, u8, Ink); 58] = [
        (Workshop, 178, Ink::RedBrick), (Mill, 183, Ink::RedBrick), (SawRoof, 187, Ink::RedBrick), (Hall, 188, Ink::RedBrick), (PaleFactory, 193, Ink::Limewash),
        (Shed, 200, Ink::Tin), (CleanHall, 201, Ink::Limewash), (Office, 192, Ink::YellowBrick), (Gatehouse, 188, Ink::RedBrick), (BoilerHouse, 186, Ink::RedBrick),
        (EngineHouse, 183, Ink::RedBrick), (WaterWheel, 178, Ink::Timber), (Windmill, 178, Ink::GreyStone), (Furnace, 176, Ink::GreyStone), (BlastFurnace, 190, Ink::GreyStone),
        (BottleKiln, 182, Ink::RedBrick), (RoundKiln, 185, Ink::RedBrick), (LongKiln, 192, Ink::Steel), (CokeOvens, 189, Ink::DarkBrick), (Converter, 187, Ink::Iron),
        (ArcFurnace, 195, Ink::Iron), (Chimney, 186, Ink::RedBrick), (Flare, 196, Ink::Steel), (Tank, 192, Ink::Tin), (Gasholder, 187, Ink::Iron),
        (WaterTower, 188, Ink::Iron), (Stacks, 188, Ink::Timber), (Stacks, 188, Ink::Iron), (Silo, 197, Ink::Concrete), (Column, 196, Ink::Steel), (Vat, 183, Ink::Timber), (CoolingTower, 196, Ink::Concrete), (Pond, 190, Ink::Mud),
        (Conveyor, 192, Ink::Iron), (PipeBridge, 194, Ink::Iron), (YardCrane, 188, Ink::Iron), (Gantry, 195, Ink::Iron), (Transformers, 193, Ink::Steel),
        (Wall, 185, Ink::RedBrick), (Gate, 185, Ink::RedBrick), (Slipway, 188, Ink::Iron), (Turbine, 201, Ink::Limewash), (PanelRow, 202, Ink::Panel),
        (Reactor, 197, Ink::Concrete), (Glasshouse, 193, Ink::Glass), (Boxes, 198, Ink::Paint1),
        (Watermill, 178, Ink::GreyStone), (Windmill, 182, Ink::Limewash), (Gasholder, 184, Ink::Iron), (Gasholder, 193, Ink::Iron), (Stacks, 188, Ink::RedBrick), (Stacks, 188, Ink::DarkTimber), (Stacks, 188, Ink::Limewash), (Stacks, 188, Ink::Paint1), (Stacks, 188, Ink::Paint2), (Vat, 193, Ink::Steel), (Pond, 180, Ink::GreyStone), (Slipway, 180, Ink::Timber),
    ];
    let part = |(what, decade, wall): (PlantWhat, u8, Ink), state| piece(PieceWhat::Plant(PlantPart { what, decade, wide: 0, deep: 0, tall: 0, wall, state }), 1);
    let mut all: Vec<Piece> = rows.into_iter().map(|row| part(row, State::InUse)).collect();
    all.push(part((Dam, 193, Ink::Concrete), State::InUse));
    all.push(part((Chimney, 197, Ink::Concrete), State::InUse));
    // Offices grow with their years, so each stands here as large as its time would build it.
    all.extend([(186, 160, 110, 100, Ink::PaleStone), (191, 260, 180, 240, Ink::RedBrick), (193, 280, 220, 480, Ink::PaleStone), (197, 320, 180, 400, Ink::Glass), (201, 280, 260, 720, Ink::Glass)].map(|(decade, wide, deep, tall, wall)| piece(PieceWhat::Plant(PlantPart { what: Office, decade, wide, deep, tall, wall, state: State::InUse }), 2)));
    for state in [State::Cold, State::Broken, State::Roofless] {
        all.push(part((Mill, 183, Ink::RedBrick), state));
    }
    all.push(piece(PieceWhat::Plant(PlantPart { what: Vat, decade: 192, wide: 90, deep: 90, tall: 14, wall: Ink::Concrete, state: State::InUse }), 1));
    all
}

fn mines() -> Vec<Piece> {
    let mut all: Vec<MinePart> = vec![MinePart::HorseGin, MinePart::EngineHouse, MinePart::Headframe { steel: false, tall: 0 }, MinePart::Headframe { steel: true, tall: 0 }];
    all.extend([MinePart::WindingTower, MinePart::Washery, MinePart::Adit, MinePart::Derrick { decade: 180 }, MinePart::Derrick { decade: 187 }, MinePart::Derrick { decade: 192 }, MinePart::NoddingPump, MinePart::Wellhead { decade: 194 }, MinePart::Wellhead { decade: 201 }, MinePart::Dredge, MinePart::WashHouse, MinePart::Sluice, MinePart::SaltPans]);
    all.extend([false, true].map(|green| MinePart::Tip { wide: 0, tall: 0, green }));
    all.extend([185, 190, 196, 203].map(|decade| MinePart::Digger { decade }));
    all.into_iter().map(|part| piece(PieceWhat::Mine(part), 2)).collect()
}

fn publics() -> Vec<Piece> {
    let mut all = vec![Public::Cross, Public::MarketHall, Public::Church { wide: 70, spire: false }, Public::Church { wide: 110, spire: true }];
    all.extend([(0, 178), (0, 186), (1, 188), (2, 189), (1, 193), (1, 196), (2, 201)].map(|(size, decade)| Public::School { size, decade }));
    all.extend([181, 190, 197, 201].map(|decade| Public::University { decade }));
    all.extend([(0, 179), (1, 184), (2, 188), (0, 193), (1, 194), (1, 197), (2, 198), (0, 201), (1, 202)].map(|(size, decade)| Public::TownHall { size, decade }));
    all.extend([185, 197].map(|decade| Public::Court { decade }));
    all.extend([190, 196, 201].map(|decade| Public::Library { decade }));
    all.extend([(1, 178), (0, 186), (1, 188), (2, 190), (1, 194), (1, 197), (2, 198), (1, 201)].map(|(size, decade)| Public::Hospital { size, decade }));
    all.extend([194, 201].map(|decade| Public::CareHome { decade }));
    all.push(Public::Workhouse);
    all.push(Public::Bank);
    all.extend([187, 191, 194, 197, 201].map(|decade| Public::DepartmentStore { decade }));
    all.extend([Public::ShoppingCentre, Public::CarPark, Public::Bandstand, Public::Grave, Public::Fountain, Public::Goal { net: false }, Public::Goal { net: true }, Public::Pavilion]);
    all.into_iter().map(|p| piece(PieceWhat::Public(p), 1)).collect()
}

fn farms() -> Vec<Piece> {
    [
        FarmPart::Barn { decade: 178, wide: 0 }, FarmPart::Barn { decade: 194, wide: 0 }, FarmPart::Rick, FarmPart::DutchBarn, FarmPart::Silo { decade: 194 }, FarmPart::Silo { decade: 199 }, FarmPart::Byre { decade: 180 }, FarmPart::Granary, FarmPart::SlurryStore, FarmPart::Mast, FarmPart::SteelShed { wide: 0 },
        FarmPart::Parlour, FarmPart::Corral, FarmPart::GrainStore, FarmPart::Woodpile, FarmPart::Privy,
        FarmPart::Garage { decade: 192 }, FarmPart::Garage { decade: 196 }, FarmPart::Garage { decade: 201 }, FarmPart::PlotShed,
    ]
    .into_iter()
    .map(|p| piece(PieceWhat::Farm(p), 1))
    .collect()
}

fn fields() -> Vec<Piece> {
    [
        FieldPart::Hedge, FieldPart::StoneWall, FieldPart::Rails, FieldPart::Wire, FieldPart::Gate, FieldPart::Stook, FieldPart::HayCock, FieldPart::Bale,
        FieldPart::Row { ink: Ink::Grain, tall: 9 }, FieldPart::Beans,
    ]
    .into_iter()
    .map(|p| piece(PieceWhat::Field(p), 1))
    .collect()
}

fn trees() -> Vec<Piece> {
    use PlantShape::*;
    let tree = |shape, hard, state, turn| piece(PieceWhat::Tree { key: base::Key(0), shape, tall: 0, hard, state }, turn);
    let mut all: Vec<Piece> = [Conifer, Broadleaf, Palm, Umbrella, Shrub, Grass, Reed, Cactus, Fern, Flower, Heath, Mangrove].into_iter().map(|shape| tree(shape, false, TreeState::Leaf, 1)).collect();
    for state in [TreeState::Autumn, TreeState::Bare, TreeState::InFlower, TreeState::Young, TreeState::Stump, TreeState::Stack] {
        all.push(tree(Broadleaf, true, state, 0));
    }
    all.extend((0..4).map(|turn| tree(Broadleaf, true, TreeState::Leaf, turn * 2)));
    all
}

fn animals() -> Vec<Piece> {
    let one = |name: &str, state| piece(PieceWhat::Animal { key: key_of(name), male: false, state }, 0);
    let mut all: Vec<Piece> = [
        "dairy_cows", "oxen", "horses", "sheep", "goats", "pigs", "hens", "camels", "reindeer", "water_buffalo", "bees", "red_deer", "roe_deer", "wild_boar", "wolf",
        "brown_bear", "fox", "hare", "beaver", "bison", "dromedary", "elephant", "giraffe", "zebra", "lion", "ostrich", "crocodile", "tiger", "red_kangaroo", "crane", "gull", "seal",
    ]
    .into_iter()
    .map(|name| one(name, AnimalState::Standing))
    .collect();
    for state in [AnimalState::Grazing, AnimalState::Walking, AnimalState::WithYoung, AnimalState::WinterCoat] {
        all.push(one("red_deer", state));
    }
    all
}

fn vehicles() -> Vec<Piece> {
    use VehicleWhat::*;
    [
        (PackHorse, 175, Load::Sacks), (Cart, 178, Load::Stone), (Wagon, 180, Load::Barrels), (Coach, 182, Load::Empty), (Bicycle, 189, Load::Empty), (Car, 191, Load::Empty),
        (Car, 197, Load::Empty), (Car, 203, Load::Empty), (Bus, 192, Load::Empty), (Bus, 198, Load::Empty), (Lorry, 191, Load::Crates), (Lorry, 195, Load::Timber),
        (Lorry, 200, Load::Containers), (Lorry, 204, Load::Sacks), (Tram, 187, Load::Empty), (Tram, 191, Load::Empty), (Tram, 201, Load::Empty), (Engine, 183, Load::Empty),
        (Engine, 188, Load::Empty), (Engine, 193, Load::Empty), (Engine, 197, Load::Empty), (Engine, 203, Load::Empty), (Truck, 185, Load::Coal), (Truck, 188, Load::Ore),
        (Truck, 190, Load::Animals), (Truck, 192, Load::Timber), (Truck, 196, Load::Liquid), (Truck, 199, Load::Containers), (Carriage, 185, Load::Empty), (Carriage, 199, Load::Empty),
        (Rowboat, 176, Load::Empty), (Barge, 182, Load::Coal), (Barge, 198, Load::Ore), (Smack, 180, Load::Empty), (Sailer, 180, Load::Empty), (Steamer, 188, Load::Timber),
        (MotorShip, 195, Load::Crates), (MotorShip, 197, Load::Liquid), (ContainerShip, 199, Load::Containers), (Ferry, 198, Load::Cars), (Plough, 178, Load::Empty), (Reaper, 187, Load::Empty),
        (OxPlough, 176, Load::Empty), (Drill, 184, Load::Empty), (HarvestWagon, 178, Load::Sacks), (HarvestWagon, 178, Load::Empty), (Thresher, 186, Load::Empty), (Sprayer, 197, Load::Empty),
        (Tractor, 192, Load::Empty), (Tractor, 197, Load::Empty), (Tractor, 204, Load::Empty), (Combine, 197, Load::Empty), (Combine, 204, Load::Empty),
        (Aeroplane, 192, Load::Empty), (Aeroplane, 194, Load::Empty), (Aeroplane, 200, Load::Empty), (Car, 193, Load::Empty), (Lorry, 193, Load::Coal), (Lorry, 198, Load::Liquid),
        (SteamEngine, 183, Load::Empty), (SteamEngine, 188, Load::Empty), (SteamEngine, 193, Load::Empty), (DieselEngine, 196, Load::Empty), (DieselEngine, 200, Load::Empty),
        (ElectricEngine, 196, Load::Empty), (ElectricEngine, 201, Load::Empty), (BatteryEngine, 204, Load::Empty), (BrakeVan, 188, Load::Empty), (Truck, 198, Load::Coal), (Truck, 198, Load::Crates),
        (Truck, 188, Load::Crates), (Truck, 188, Load::Timber), (Truck, 194, Load::Empty), (Carriage, 200, Load::Empty), (PitEngine, 190, Load::Empty), (PitTub, 190, Load::Ore), (Hauler, 197, Load::Ore),
        (Hauler, 204, Load::Empty), (PortableEngine, 188, Load::Empty), (Tram, 185, Load::Empty), (Cab, 188, Load::Empty), (Van, 191, Load::Crates), (Van, 196, Load::Crates), (Van, 200, Load::Crates),
        (NarrowBoat, 182, Load::Coal), (NarrowBoat, 188, Load::Crates), (NarrowBoat, 199, Load::Empty), (Barge, 180, Load::Sacks), (Barge, 193, Load::Coal), (Barge, 200, Load::Containers), (Trawler, 189, Load::Empty), (Trawler, 198, Load::Empty),
        (Tug, 190, Load::Empty), (Tug, 199, Load::Empty), (Tanker, 193, Load::Liquid), (Tanker, 200, Load::Liquid), (Steamer, 185, Load::Crates), (Sailer, 186, Load::Empty), (ContainerShip, 204, Load::Containers), (MotorShip, 193, Load::Timber), (MotorShip, 198, Load::Containers), (Ferry, 188, Load::Empty), (Ferry, 194, Load::Cars), (Bus, 194, Load::Empty), (Bus, 204, Load::Empty), (Tram, 195, Load::Empty), (Aeroplane, 204, Load::Empty),
    ]
    .into_iter()
    .map(|(what, decade, load)| piece(PieceWhat::Vehicle(Vehicle { what, decade, load }), 1))
    .collect()
}

fn ways() -> Vec<Piece> {
    let (long, high) = (400, 80);
    let mut all = vec![
        WayPart::StoneArch { long, high, ink: Ink::GreyStone }, WayPart::StoneArch { long, high: 180, ink: Ink::RedBrick }, WayPart::TimberBridge { long: 200, high: 30 }, WayPart::IronBridge { long: 300, high }, WayPart::Truss { long: 600, high }, WayPart::ConcreteBridge { long, high }, WayPart::Cable { long: 2400, high: 160, stayed: false }, WayPart::Cable { long: 2600, high: 160, stayed: true },
        WayPart::Pier { high: 200, ink: Ink::GreyStone }, WayPart::TunnelMouth { rail: true, decade: 185, ink: Ink::RedBrick }, WayPart::TunnelMouth { rail: true, decade: 186, ink: Ink::GreyStone }, WayPart::TunnelMouth { rail: true, decade: 195, ink: Ink::Concrete }, WayPart::TunnelMouth { rail: true, decade: 200, ink: Ink::Concrete }, WayPart::TunnelMouth { rail: false, decade: 180, ink: Ink::GreyStone }, WayPart::Lock { high: 40 }, WayPart::LockCottage,
    ];
    all.extend([(0, 185), (1, 186), (2, 188), (3, 189), (4, 190), (0, 198), (1, 196), (2, 197), (3, 201), (4, 202)].map(|(size, decade)| WayPart::Station { size, decade }));
    all.extend([WayPart::SignalBox, WayPart::Signal { decade: 188 }, WayPart::Signal { decade: 198 }, WayPart::BufferStop, WayPart::Crossing { decade: 188 }, WayPart::Crossing { decade: 198 }, WayPart::Quay { long: 300 }, WayPart::Lighthouse]);
    all.extend([180, 190, 200].map(|decade| WayPart::HarbourCrane { decade }));
    all.extend([190, 193, 198].map(|decade| WayPart::Pylon { decade }));
    all.push(WayPart::Substation);
    all.extend([0, 1, 2].map(|kind| WayPart::Lamp { kind }));
    all.extend([WayPart::WindingHouse, WayPart::EngineShed, WayPart::TollHouse, WayPart::MarketStall, WayPart::StallPacked]);
    all.extend([192, 195, 199, 204].map(|decade| WayPart::PetrolStation { decade }));
    all.extend([WayPart::CoalDrops { bays: 5, ink: Ink::GreyStone }, WayPart::CoalDrops { bays: 3, ink: Ink::RedBrick }]);
    all.extend([(26, 30, 1, 191), (48, 52, 2, 191), (48, 52, 2, 199), (72, 76, 4, 196), (13, 24, 1, 190)].map(|(half, reach, tracks, decade)| WayPart::Overhead { half, reach, tracks, decade }));
    all.extend([WayPart::RoadSign { wide: 30 }, WayPart::SignGantry { wide: 140 }, WayPart::Wake { long: 300, wide: 70, out: 200 }]);
    all.into_iter().map(|part| piece(PieceWhat::Way(part), 1)).collect()
}

fn people() -> Vec<Piece> {
    let mut all = Vec::new();
    use PersonState::*;
    for dress in 0..4 {
        for (n, state) in [Walking, Walking, Carrying, Carrying, Carrying, Carrying, Working, Digging, Barrow, Reaping, Reaping, Selling, Playing, Playing, Waiting, Waiting, Sowing, Hoeing, Flailing, Herding, Felling, Sitting, Sitting, Buying, Passing, Late].into_iter().enumerate() {
            all.push(piece(PieceWhat::Person { dress, state }, ((n * 3 + usize::from(dress)) % 8) as u8));
        }
    }
    all
}

fn sites() -> Vec<Piece> {
    let mut all: Vec<PieceWhat> = [Ink::Coal, Ink::Ore, Ink::GreyStone, Ink::Sand].into_iter().map(|ink| PieceWhat::Heap { ink, wide: 80 }).collect();
    all.extend([false, true].map(|steel| PieceWhat::Scaffold { wide: 80, deep: 80, tall: 80, steel }));
    all.extend([(100, 0), (140, 1), (450, 2)].map(|(tall, kind)| PieceWhat::Crane { tall, kind }));
    all.push(PieceWhat::Scaffold { wide: 160, deep: 90, tall: 120, steel: true });
    all.push(PieceWhat::Ruin { wide: 100, deep: 80, tall: 50 });
    all.into_iter().map(|what| piece(what, 3)).collect()
}
