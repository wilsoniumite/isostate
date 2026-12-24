//! What a plant is made of, one building or vessel for each step of its work, in the order
//! in which the goods go through it (design pages 16 and 17, "Works").
//!
//! A new kind of works is one more line here, put together from parts that are there. A
//! plant that has no line gets its steps from its recipes: something that burns gets a
//! furnace and a chimney, something wet gets tanks, and all get a roof.

use base::*;
use facts::{Build, Catalogue, Travels};
use kit::PlantWhat::{self, *};

/// How much of a step a plant of a size has.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Much {
    /// This share of the plant's floor.
    Floor(f64),
    /// One for so much of its size, so wide and so deep.
    Each { size: f64, wide: f64, deep: f64 },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Step {
    pub what: PlantWhat,
    pub much: Much,
    /// Metres of life, to the eaves of a building and to the top of a vessel.
    pub tall: f64,
    /// Has a fire in it, whose smoke goes up its own chimney or the works'.
    pub burns: bool,
}

const fn floor(what: PlantWhat, share: f64, tall: f64) -> Step { Step { what, much: Much::Floor(share), tall, burns: false } }
const fn each(what: PlantWhat, size: f64, wide: f64, deep: f64, tall: f64) -> Step { Step { what, much: Much::Each { size, wide, deep }, tall, burns: false } }
impl Step { const fn hot(mut self) -> Step { self.burns = true; self } }

/// A size that no plant reaches: whatever a plant has only one of.
const ONE: f64 = 1.0e9;
const fn one(what: PlantWhat, wide: f64, deep: f64, tall: f64) -> Step { each(what, ONE, wide, deep, tall) }

/// A chimney by its age: brick, then steel or concrete.
fn stack(year: i32, tall: f64) -> Step { let tall = if year < 1800 { tall * 0.6 } else { tall }; one(Chimney, 3.0, 3.0, tall).hot() }

/// A place to work in, as each age builds it.
fn shop(year: i32, share: f64, hands_on_floors: bool) -> Step {
    match year {
        ..1790 => floor(Workshop, share, 4.5),
        1790..1915 => if hands_on_floors { floor(Mill, share, 15.0) } else { floor(SawRoof, share, 5.0) },
        1915..1962 => floor(PaleFactory, share, if hands_on_floors { 12.6 } else { 8.4 }),
        _ => floor(Shed, share, 8.0),
    }
}
fn store(year: i32, share: f64) -> Step { if year < 1920 { floor(Mill, share, 10.0) } else { floor(Shed, share, 8.0) } }
fn hall(year: i32, share: f64, tall: f64) -> Step { floor(Hall, share, if year < 1850 { tall * 0.6 } else { tall }) }

pub(super) fn of(all: &Catalogue, build: &Build, recipes: &[RecipeId], year: i32) -> Vec<Step> {
    let y = year;
    let late = y >= 1950;
    match build.name.as_str() {
        // Cloth
        "spinning_mill_water" => vec![floor(Mill, 1.0, 14.0)],
        "spinning_mill_steam" => vec![if y < 1960 { floor(Mill, 0.92, if y < 1850 { 16.5 } else { 20.0 }) } else { floor(Shed, 0.92, 8.0) }, floor(BoilerHouse, 0.08, 7.0), stack(y, 42.0)],
        "weaving_shed" => vec![if y < 1960 { floor(SawRoof, 0.92, 5.0) } else { floor(Shed, 0.92, 8.0) }, floor(BoilerHouse, 0.08, 6.0), stack(y, 34.0)],
        "gin_house" => vec![floor(Workshop, 1.0, 8.0)],
        "dye_house" => vec![floor(Workshop, 0.55, 5.0), each(Vat, 0.25, 3.0, 3.0, 2.2), each(Pond, 1.0, 14.0, 8.0, 0.5), stack(y, 22.0)],
        "tannery" => vec![each(Vat, 0.2, 2.6, 2.6, 1.0), floor(Workshop, 0.6, 5.0), floor(Mill, 0.4, 9.0)],
        "clothing_factory" | "shoe_factory" => vec![shop(y, 1.0, true)],
        "rope_walk" => vec![floor(Shed, 1.0, 3.5)],
        "fibre_works" => vec![each(Tank, 0.4, 10.0, 10.0, 9.0), each(Column, 0.5, 3.4, 3.4, 26.0), floor(PaleFactory, 0.35, 25.0), floor(Shed, 0.65, 9.0)],
        // Food
        // One house to each wheel, and the wheel at its side.
        "watermill" => vec![each(Watermill, 1.0, 13.0, 9.0, 8.4)],
        "windmill_mill" => vec![each(Windmill, 1.0, 7.0, 7.0, 13.0)],
        "roller_mill" => vec![each(Silo, 0.35, 5.0, 5.0, 24.0), floor(Mill, 0.7, 23.0), store(y, 0.3)],
        "bakery" => vec![floor(Workshop, 1.0, 4.5), stack(y, 11.0)],
        "bread_factory" => vec![each(Silo, 0.25, 4.0, 4.0, 14.0), shop(y, 1.0, false), stack(y, 18.0)],
        "brewery" => vec![floor(Mill, 0.45, 12.0), one(RoundKiln, 6.0, 6.0, 11.0).hot(), each(Vat, 0.5, 4.0, 4.0, 4.0), hall(y, 0.35, 11.0), if late { each(Tank, 1.5, 4.0, 4.0, 14.0) } else { floor(Workshop, 0.2, 5.0) }, stack(y, 26.0)],
        "slaughterhouse" => vec![floor(Workshop, 0.35, 4.5), hall(y, 0.4, 7.0), store(y, 0.25)],
        "dairy" => vec![each(Tank, 0.6, 3.4, 3.4, 8.0), shop(y, 1.0, false), stack(y, 16.0)],
        "cannery" | "freezing_works" => vec![shop(y, 0.6, false), store(y, 0.4), floor(BoilerHouse, 0.06, 6.0), stack(y, 22.0)],
        "salt_house" => vec![each(SawRoof, 1.0, 18.0, 9.0, 4.0).hot(), stack(y, 18.0)],
        "sugar_house" => vec![each(Vat, 0.4, 4.0, 4.0, 3.5), hall(y, 0.6, 13.0), if y > 1900 { each(Silo, 4.0, 14.0, 14.0, 26.0) } else { floor(Workshop, 0.4, 5.0) }, stack(y, 28.0)],
        "oil_mill" => vec![floor(Mill, 1.0, 9.0), each(Tank, 1.0, 5.0, 5.0, 6.0)],
        // Fuel and power
        "charcoal_clamp" => vec![each(RoundKiln, 0.25, 6.0, 6.0, 4.0).hot()],
        "coke_ovens" => vec![one(Conveyor, 22.0, 2.5, 10.0), each(CokeOvens, 1.5, 36.0, 9.0, if y < 1900 { 4.5 } else { 9.0 }).hot(), one(Tank, 8.0, 8.0, 7.0), stack(y, 40.0)],
        "gasworks" => vec![hall(y, 0.8, 10.0), each(Column, 3.0, 2.0, 2.0, 9.0), floor(Workshop, 0.2, 5.0), each(Gasholder, 3.0, 20.0, 20.0, 14.0), stack(y, 30.0)],
        "oil_still" => vec![each(Vat, 0.33, 5.0, 5.0, 5.0).hot(), each(Tank, 0.5, 8.0, 8.0, 7.0), stack(y, 20.0)],
        "refinery" => vec![each(Tank, 0.12, 22.0, 22.0, 12.0), each(Column, 0.2, 4.0, 4.0, 38.0), each(Furnace, 0.5, 8.0, 7.0, 12.0).hot(), one(PipeBridge, 30.0, 2.5, 6.0), each(Tank, 0.2, 14.0, 14.0, 10.0), one(CoolingTower, 24.0, 24.0, 30.0), one(Flare, 2.0, 2.0, 46.0).hot()],
        "generator_house" => vec![floor(EngineHouse, 1.0, 7.0), stack(y, 16.0)],
        "heat_house" => vec![floor(BoilerHouse, 1.0, 9.0), one(Tank, 9.0, 9.0, 11.0), one(PipeBridge, 14.0, 2.5, 5.0), stack(y, 34.0)],
        "coal_power_station" => {
            let mut all = vec![one(Conveyor, 34.0, 2.6, 22.0), floor(PaleFactory, 0.5, if late { 42.0 } else { 26.0 }), hall(y, 0.5, 18.0)];
            // The river cools what is small; what is large needs towers.
            if y >= 1935 { all.push(each(CoolingTower, 25.0, 36.0, 36.0, 62.0)); }
            all.extend([one(Transformers, 14.0, 8.0, 6.0), each(Chimney, 40.0, 6.0, 6.0, if late { 110.0 } else { 58.0 }).hot()]);
            all
        }
        "gas_power_station" => vec![one(Tank, 10.0, 10.0, 9.0), hall(y, 1.0, 20.0), each(Chimney, 2.0, 5.0, 5.0, 48.0).hot(), one(Transformers, 14.0, 8.0, 6.0)],
        "nuclear_station" => vec![each(Reactor, 1.0, 34.0, 34.0, 46.0), hall(y, 0.6, 26.0), each(CoolingTower, 1.0, 48.0, 48.0, 90.0), floor(CleanHall, 0.2, 9.0), one(Transformers, 22.0, 10.0, 7.0)],
        "wind_farm" => vec![each(Turbine, 0.3, 4.0, 4.0, if y < 2005 { 65.0 } else { 100.0 }), one(Transformers, 8.0, 5.0, 4.0)],
        // Ten megawatts are 25,000 panels, which lie over a good third of their eleven hectares.
        "solar_field" => vec![each(PanelRow, 0.005, 24.0, 3.0, 2.2), one(Transformers, 8.0, 5.0, 4.0)],
        "dam_power" => vec![hall(y, 1.0, 12.0), one(Transformers, 10.0, 6.0, 5.0)],
        "electrolyser" => vec![one(Transformers, 14.0, 8.0, 6.0), floor(Shed, 1.0, 8.0), each(Tank, 2.0, 4.0, 4.0, 14.0)],
        "uranium_works" => vec![floor(CleanHall, 1.0, 12.0), each(Tank, 4.0, 8.0, 8.0, 9.0)],
        // Metal
        "bloomery" => vec![floor(Workshop, 0.7, 5.0), one(Furnace, 3.0, 3.0, 4.0).hot()],
        "charcoal_furnace" => vec![floor(Shed, 0.4, 5.0), each(Furnace, 1.0, 7.0, 7.0, 8.5).hot(), floor(Workshop, 0.5, 5.0)],
        "coke_furnace" => vec![floor(EngineHouse, 0.15, 10.0), each(Furnace, 1.0, 8.0, 8.0, 13.0).hot(), hall(y, 0.6, 8.0), stack(y, 24.0)],
        "hot_blast_furnace" => vec![one(Conveyor, 26.0, 2.6, 16.0), each(BlastFurnace, 4.0, if late { 18.0 } else { 13.0 }, 13.0, if late { 40.0 } else { 26.0 }).hot(), each(Column, 1.5, 5.0, 5.0, 22.0), hall(y, 0.7, 13.0), one(EngineHouse, 12.0, 9.0, 11.0), stack(y, 40.0)],
        "forge" => vec![floor(Workshop, 1.0, 5.5), each(Furnace, 0.5, 3.0, 3.0, 4.0).hot()],
        "puddling_furnace" => vec![each(Furnace, 2.0, 4.0, 3.0, 5.0).hot(), hall(y, 1.0, 9.0), each(Chimney, 6.0, 2.4, 2.4, 18.0).hot()],
        "crucible_steelworks" => vec![floor(Workshop, 0.8, 5.5), each(Chimney, 0.5, 3.0, 2.0, 13.0).hot(), floor(Workshop, 0.2, 5.0)],
        "converter_mill" => vec![each(Converter, 0.5, 7.0, 7.0, 11.0).hot(), hall(y, 0.4, 20.0), hall(y, 0.6, 13.0), one(EngineHouse, 13.0, 9.0, 12.0), each(Chimney, 3.0, 4.0, 4.0, 42.0).hot()],
        "open_hearth" => vec![hall(y, 1.0, 18.0), each(Chimney, 1.0, 3.4, 3.4, 40.0).hot(), each(Vat, 1.0, 5.0, 5.0, 6.0)],
        "arc_steelworks" => vec![one(Transformers, 14.0, 8.0, 6.0), each(ArcFurnace, 2.0, 10.0, 10.0, 9.0).hot(), hall(y, 1.0, 20.0), one(Chimney, 4.0, 4.0, 40.0)],
        "hydrogen_steelworks" => vec![each(Tank, 0.3, 14.0, 14.0, 14.0), each(BlastFurnace, 1.0, 14.0, 13.0, 60.0), one(Transformers, 20.0, 10.0, 7.0), each(ArcFurnace, 0.5, 10.0, 10.0, 9.0), hall(y, 1.0, 22.0)],
        "rolling_mill" => vec![each(Furnace, 2.0, 7.0, 5.0, 6.0).hot(), hall(y, 0.8, 13.0), store(y, 0.2), stack(y, 34.0)],
        "foundry" => vec![each(Furnace, 2.0, 3.4, 3.4, 9.0).hot(), hall(y, 0.8, 10.0), floor(Workshop, 0.2, 5.0)],
        "copper_smelter" | "lead_smelter" | "tin_smelter" => vec![each(Furnace, 0.5, 6.0, 4.0, 5.0).hot(), hall(y, 0.8, 9.0), one(PipeBridge, 26.0, 2.5, 3.0), stack(y, 50.0)],
        "zinc_retorts" => vec![hall(y, 0.6, 9.0), each(LongKiln, 1.5, 22.0, 5.0, 6.0).hot(), each(Chimney, 2.0, 3.0, 3.0, 30.0).hot()],
        "aluminium_works" => vec![each(Silo, 0.6, 7.0, 7.0, 18.0), each(LongKiln, 2.0, 40.0, 5.0, 7.0).hot(), one(Transformers, 26.0, 10.0, 7.0), floor(Shed, 0.4, 12.0), floor(Shed, 0.4, 12.0), hall(y, 0.2, 11.0), stack(y, 36.0)],
        "carbon_works" => vec![each(LongKiln, 1.0, 34.0, 9.0, 5.0).hot(), hall(y, 0.6, 10.0), floor(Shed, 0.4, 7.0), one(Tank, 6.0, 6.0, 6.0), stack(y, 36.0)],
        "refinery_electric" => vec![one(Transformers, 14.0, 8.0, 6.0), hall(y, 1.0, 11.0), each(Vat, 1.0, 5.0, 5.0, 4.0)],
        "wire_works" | "tube_works" => vec![each(Furnace, 2.0, 5.0, 4.0, 5.0).hot(), hall(y, 0.75, 9.0), store(y, 0.25), stack(y, 22.0)],
        "magnet_works" | "rare_metal_works" => vec![each(Vat, 0.8, 4.0, 4.0, 4.0), shop(y, 1.0, false), each(Tank, 1.5, 6.0, 6.0, 8.0)],
        "silicon_works" => vec![one(Transformers, 14.0, 8.0, 6.0), each(ArcFurnace, 2.0, 9.0, 9.0, 9.0), each(Column, 0.7, 3.0, 3.0, 28.0), floor(CleanHall, 1.0, 12.0)],
        // Stone, clay, glass
        "lime_kiln" => vec![each(RoundKiln, 1.0, 6.0, 6.0, 9.0).hot(), one(Shed, 10.0, 7.0, 4.0)],
        "brickworks" => vec![one(Pond, 16.0, 10.0, 0.5), floor(Shed, 0.6, 3.5), if y < 1860 { each(RoundKiln, 0.8, 7.0, 7.0, 5.0).hot() } else { each(LongKiln, 4.0, 48.0, 9.0, 6.0).hot() }, stack(y, 38.0)],
        "pottery_kiln" => vec![floor(Workshop, 0.6, 6.5), each(BottleKiln, 1.0, 8.0, 8.0, 17.0).hot(), floor(Workshop, 0.4, 6.0)],
        "glass_cone" => vec![floor(Workshop, 0.4, 5.0), each(BottleKiln, 1.0, 15.0, 15.0, 25.0).hot(), floor(Workshop, 0.3, 5.0)],
        "sheet_glass_works" => vec![each(Silo, 2.0, 5.0, 5.0, 16.0), hall(y, 0.5, 14.0), floor(Shed, 0.5, 9.0), stack(y, 48.0)],
        "cement_works" => vec![floor(Shed, 0.4, 10.0), each(LongKiln, 1.0, 56.0, 5.0, 8.0).hot(), hall(y, 0.6, 12.0), each(Silo, 0.4, 9.0, 9.0, 28.0), stack(y, 55.0)],
        "cement_kilns" => vec![one(Pond, 18.0, 9.0, 0.5), each(BottleKiln, 0.25, 8.0, 8.0, 19.0).hot(), floor(Workshop, 0.6, 7.0), floor(Workshop, 0.4, 5.0)],
        "concrete_yard" => vec![each(Silo, 0.7, 4.0, 4.0, 14.0), one(Conveyor, 16.0, 2.4, 8.0), floor(Shed, 1.0, 8.0), one(Gantry, 24.0, 8.0, 10.0)],
        "plaster_works" => vec![each(Silo, 1.0, 5.0, 5.0, 14.0), each(Vat, 1.0, 4.0, 4.0, 5.0).hot(), shop(y, 1.0, false), stack(y, 18.0)],
        // Wood and paper
        "saw_pit" => vec![floor(Shed, 1.0, 3.5)],
        "sawmill" => vec![floor(Shed, 0.7, 6.0), floor(Shed, 0.3, 5.0)],
        "joinery" => vec![shop(y, 1.0, false)],
        "paper_mill" => vec![floor(Mill, 1.0, 10.0)],
        "paper_works" => vec![each(Vat, 0.6, 5.0, 5.0, 5.0), if late { floor(Shed, 0.8, 14.0) } else { hall(y, 0.8, 10.0) }, store(y, 0.2), each(Pond, 3.0, 22.0, 12.0, 0.5), stack(y, 34.0)],
        "pulp_mill" => vec![one(Conveyor, 26.0, 2.6, 14.0), each(Column, 0.8, 5.0, 5.0, 24.0).hot(), hall(y, 1.0, 13.0), each(Pond, 1.0, 26.0, 14.0, 0.5), stack(y, 44.0)],
        "printing_works" => vec![floor(Workshop, 1.0, 9.0)],
        "press_hall" => vec![shop(y, 1.0, true)],
        // Machines
        "smithy" => vec![floor(Workshop, 1.0, 4.5), stack(y, 9.0)],
        "millwright_shop" | "workshop" | "clock_shop" | "wagon_works" => vec![if y < 1915 { floor(Workshop, 1.0, 6.0) } else { shop(y, 1.0, false) }],
        "engine_works" => vec![each(Furnace, 2.0, 3.4, 3.4, 9.0).hot(), hall(y, 0.4, 13.0), shop(y, 0.6, false), stack(y, 26.0)],
        "machine_shop" | "electrical_works" | "instrument_works" => vec![shop(y, 1.0, build.name == "instrument_works")],
        "car_factory" => vec![hall(y, 0.2, 13.0), shop(y, 0.5, false), shop(y, 0.3, false), each(Chimney, 1.0, 3.0, 3.0, 30.0)],
        "shipyard" => vec![each(Slipway, 0.4, if y < 1870 { 10.0 } else { 18.0 }, if y < 1870 { 34.0 } else { 64.0 }, if y < 1870 { 7.0 } else { 12.0 }), if y > 1890 { one(Gantry, 34.0, 10.0, 24.0) } else { one(YardCrane, 6.0, 6.0, 12.0) }, hall(y, 0.7, 13.0), floor(Workshop, 0.3, 6.0)],
        "aircraft_works" => vec![floor(Shed, 0.7, 18.0), shop(y, 0.3, false)],
        "appliance_works" => vec![shop(y, 1.0, false), stack(y, 20.0)],
        "robot_factory" => vec![floor(Shed, 0.8, 9.0), floor(CleanHall, 0.2, 9.0)],
        "electronics_hall" => vec![if y < 1970 { floor(PaleFactory, 1.0, 8.4) } else { floor(CleanHall, 1.0, 10.0) }],
        "chip_plant" => vec![each(Tank, 1.0, 5.0, 5.0, 12.0), floor(CleanHall, 0.85, 20.0), floor(CleanHall, 0.15, 11.0), each(CoolingTower, 1.0, 12.0, 12.0, 10.0), one(Transformers, 14.0, 8.0, 6.0)],
        "data_hall" => vec![floor(CleanHall, 1.0, 11.0), each(CoolingTower, 4.0, 9.0, 9.0, 7.0), one(Transformers, 14.0, 8.0, 6.0)],
        // Chemicals
        "soap_works" => vec![each(Vat, 0.4, 4.0, 4.0, 4.0).hot(), floor(Workshop, 1.0, 6.0), stack(y, 22.0)],
        "alkali_works" => vec![each(Furnace, 0.6, 7.0, 4.0, 5.0).hot(), hall(y, 0.6, 9.0), each(Column, 0.8, 4.0, 4.0, 22.0), each(Vat, 0.6, 5.0, 5.0, 4.0), floor(Shed, 0.4, 6.0), stack(y, 68.0)],
        "acid_works" => vec![each(Furnace, 1.0, 5.0, 4.0, 5.0).hot(), hall(y, 1.0, 12.0), each(Column, 1.0, 4.0, 4.0, 16.0), each(Tank, 1.0, 7.0, 7.0, 6.0), stack(y, 40.0)],
        "nitrogen_works" => vec![hall(y, 0.5, 14.0), each(Column, 0.6, 4.0, 4.0, 36.0), each(Furnace, 2.0, 7.0, 6.0, 12.0).hot(), each(Tank, 1.0, 14.0, 14.0, 12.0), one(PipeBridge, 28.0, 2.5, 6.0), each(CoolingTower, 3.0, 20.0, 20.0, 22.0), floor(Shed, 0.5, 11.0), stack(y, 45.0)],
        "rubber_works" => vec![shop(y, 1.0, false), floor(BoilerHouse, 0.06, 7.0), stack(y, 30.0)],
        "plastics_works" => vec![each(Column, 0.7, 4.0, 4.0, 28.0), each(Tank, 0.7, 9.0, 9.0, 10.0), floor(Shed, 1.0, 9.0), each(Silo, 0.4, 4.0, 4.0, 15.0), one(Flare, 2.0, 2.0, 34.0)],
        "dye_works" => vec![each(Vat, 0.4, 4.0, 4.0, 5.0), shop(y, 1.0, false), each(Tank, 1.0, 7.0, 7.0, 7.0), stack(y, 34.0)],
        "drug_works" => vec![each(Tank, 1.0, 4.0, 4.0, 11.0), if late { floor(CleanHall, 1.0, 10.0) } else { shop(y, 1.0, true) }],
        "explosives_works" => vec![each(Workshop, 0.3, 7.0, 5.0, 3.0), each(Tank, 1.0, 6.0, 6.0, 6.0)],
        // Water, for a town and from it
        "water_works" => vec![floor(EngineHouse, 0.6, 8.0), each(Pond, 0.35, 16.0, 9.0, 0.5), floor(Workshop, 0.4, 4.5), if y < 1880 { stack(y, 24.0) } else { one(WaterTower, 9.0, 9.0, 26.0) }],
        "sewage_works" => vec![floor(Workshop, 1.0, 4.5), each(Vat, 0.2, 9.0, 9.0, 1.4), each(Pond, 0.5, 20.0, 9.0, 0.5)],
        // Stores and offices
        "warehouse" => vec![store(y, 1.0)],
        "store_shed" => vec![floor(Shed, 1.0, 5.0)],
        "office_house" | "bank_house" | "exchange" | "studio" => vec![floor(Office, 1.0, 9.6)],
        // Its height is that of its ground: the taller the dearer.
        "office_block" => vec![floor(Office, 1.0, (build.storeys[0].max(5) as f64 * 3.3) * if y < 1950 { 1.3 } else { 2.4 })],
        "inn" | "theatre" => vec![floor(Workshop, 1.0, 8.0)],
        "shop" => vec![if y < 1930 { floor(PaleFactory, 1.0, 16.8) } else { floor(Shed, 1.0, 8.0) }],
        _ => guessed(all, build, recipes, year),
    }
}

/// A plant nobody has written a line for.
fn guessed(all: &Catalogue, build: &Build, recipes: &[RecipeId], year: i32) -> Vec<Step> {
    let known = |r: &&RecipeId| all.recipes.get(**r).is_some();
    let of = |f: &dyn Fn(&facts::Recipe) -> bool| recipes.iter().filter(known).any(|r| f(&all.recipes[*r]));
    let mut out = Vec::new();
    let wet = |g: &GoodId| all.goods.get(*g).is_some_and(|g| matches!(g.travels, Travels::Tank | Travels::Pipe));
    if of(&|r| r.takes.iter().any(|t| wet(&t.0))) { out.push(each(Tank, 1.0, 8.0, 8.0, 8.0)); }
    let hot = of(&|r| r.heat_mj > 0.0 && r.heat_c > 700.0);
    let warm = of(&|r| r.heat_mj > 0.0);
    if hot { out.push(each(Furnace, 1.0, 6.0, 5.0, 6.0).hot()); }
    out.push(if hot { hall(year, 1.0, 11.0) } else { shop(year, 1.0, build.storeys[1] > 2) });
    if of(&|r| r.electric_kwh > 0.0) { out.push(one(Transformers, 12.0, 7.0, 5.0)); }
    if of(&|r| r.makes.first().is_some_and(|m| wet(&m.0))) { out.push(each(Tank, 1.0, 8.0, 8.0, 8.0)); }
    if warm { out.push(stack(year, 28.0)); }
    out
}
