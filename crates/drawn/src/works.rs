//! What stands in the yard of a works: one building or vessel for each piece, since the scene sets
//! a works out step by step along the way its goods take.
//!
//! The earlier version drew whole works, seven ages of them. Here are their buildings, each as
//! wide, as deep and as tall as it is told, in the look of the year it was built: stone under
//! stone slates, then brick floors, teeth of glass, pale concrete, coloured sheets, the great box
//! with its docks. A larger one has more bays and never larger windows.

use crate::houses::level;
use crate::old::colour::{lerp, shade};
use crate::old::forms::{blocks, offices, towers};
use crate::old::scale::{BAY, STOREY};
use crate::old::works::ages::{daylight_roof, portal_roof, strips};
use crate::old::works::diggers::{self, Rig};
use crate::old::works::furnaces;
use crate::old::works::kit::{Ctx, Face, Fill, LIFT};
use crate::old::works::{State as Doing, Works};
use crate::old::{Model, Palette, Rgba, Seed, Site};
use crate::stuff::{dress, palette};
use crate::taken::{Taking, units};
use glam::{Quat, Vec3};
use kit::{Detail, Ink, Kit, Mesh, Piece, PieceWhat, Plain, PlantPart, PlantWhat, State};

const FACES: [Face; 4] = [Face::Front, Face::EndA, Face::Back, Face::EndB];

/// One part of a works about to be built: its measure in the old map's, its year, its colours.
struct Part<'p> {
    p: &'p PlantPart,
    w: f32,
    d: f32,
    h: f32,
    year: i32,
    seed: Seed,
    turn: u8,
    detail: Detail,
    pal: Palette,
    wall: Rgba,
    /// What a works of the later years is painted in, so that from far off one is told from the next.
    hue: Rgba,
}

pub(crate) fn make(p: &PlantPart, turn: u8, detail: Detail) -> Option<Mesh> {
    let piece = Piece { what: PieceWhat::Plant(p.clone()), turn };
    let [wide, deep] = Plain.stands_on(&piece);
    let tall = if p.tall > 0 { f32::from(p.tall) / 10.0 } else { usual_height(p.what) };
    let cold = |c: Rgba| match p.state {
        // Colour goes out of what stands cold: from afar that is all there is to see of it.
        State::Cold | State::Empty => { let g = (c[0] * 0.3 + c[1] * 0.55 + c[2] * 0.15) * 0.85; [c[0] * 0.5 + g * 0.5, c[1] * 0.5 + g * 0.5, c[2] * 0.5 + g * 0.5, c[3]] }
        _ => c,
    };
    if p.state == State::Roofless && is_building(p.what) { return crate::rest::shell(wide, deep, tall, p.wall, false, turn, detail); }
    // A reactor or a clean hall, with all that stands about it, is never smaller than this. Asked
    // for on less ground, all of it is.
    let less = if matches!(p.what, PlantWhat::Reactor | PlantWhat::CleanHall) { (wide.min(deep) / 20.0).min(1.0) } else { 1.0 };
    if let Some(h) = crate::heavy::make(p, [wide / less, deep / less, tall / less], turn, detail) {
        let mut out = Mesh::default();
        Taking::front().scaled(less).add(&h.b, &mut out, cold, |_| true);
        return if out.corners.is_empty() { None } else { Some(out) };
    }
    let year = i32::from(p.decade) * 10 + i32::from(turn);
    let told = dress(p.wall, Ink::Slate, year, false, u32::from(turn), u32::from(p.decade), true);
    let mut pal = told.palette;
    let base = palette();
    // The yard of a works is ground, but what it is roofed and railed with is its own.
    pal.ground = base.ground.clone();
    let sheets = [*base.modern.panels[0], *base.modern.panels[1], *base.modern.panels[2], shade(*base.modern.cladding_blue, 0.6), shade(*base.modern.cladding_green, 0.7)];
    let hue = match p.wall {
        Ink::Paint1 => sheets[1],
        Ink::Paint2 => sheets[0],
        Ink::Paint3 => sheets[2],
        Ink::Tin => sheets[3 + usize::from(turn % 2)],
        _ => sheets[usize::from(turn) % 5],
    };
    let wall = match p.wall {
        Ink::GreyStone | Ink::PaleStone => pal.stone.upland_farm[0],
        Ink::Limewash => base.walls.limewash,
        Ink::DarkTimber => base.timber.barn_tarred,
        Ink::Timber => base.timber.boards,
        Ink::Concrete => base.modern.concrete,
        Ink::Iron | Ink::Steel => base.iron.plate,
        _ => pal.brick.red,
    };
    if year < 1790 && !matches!(p.wall, Ink::DarkTimber | Ink::Timber) { pal.stone.works = wall; }
    let part = Part { p, w: units(wide), d: units(deep), h: units(tall), year, seed: Seed::of(31 + u32::from(turn) * 7), turn, detail, wall: *wall, pal, hue };
    let (model, fit) = part.build()?;
    let mut taking = Taking::front();
    if let Fit::Into = fit {
        // What was drawn at one size is fitted to the size it is told, up as well as across.
        let (lo, hi) = model.solid.bounds()?;
        let across = (wide / (hi.x - lo.x)).min(deep / (hi.z - lo.z));
        taking.scale = [across, tall / hi.y];
        taking.shift = [-(lo.x + hi.x) * 0.5, 0.0, -(lo.z + hi.z) * 0.5];
    }
    let mut out = Mesh::default();
    taking.add(&model.solid, &mut out, cold, |_| true);
    if out.corners.is_empty() { None } else { Some(out) }
}

/// Is a thing as large as it was told, or has it to be made so afterwards?
enum Fit { Told, Into }

fn is_building(what: PlantWhat) -> bool {
    use PlantWhat::*;
    matches!(what, Workshop | Mill | SawRoof | Hall | PaleFactory | Shed | CleanHall | Office | Gatehouse | BoilerHouse | EngineHouse | Watermill)
}

fn usual_height(what: PlantWhat) -> f32 {
    match what {
        PlantWhat::Windmill => 13.0,
        PlantWhat::Watermill => 8.4,
        PlantWhat::Gasholder => 20.0,
        PlantWhat::Reactor => 48.0,
        PlantWhat::Turbine => 90.0,
        PlantWhat::Dam => 30.0,
        PlantWhat::Glasshouse => 2.5,
        PlantWhat::Boxes => 7.8,
        PlantWhat::Slipway => 10.0,
        PlantWhat::ArcFurnace => 8.0,
        PlantWhat::Pond => 0.5,
        PlantWhat::Gantry => 12.0,
        PlantWhat::Workshop => 4.0,
        PlantWhat::Mill => 16.0,
        PlantWhat::SawRoof => 5.0,
        PlantWhat::Hall | PlantWhat::CleanHall => 12.0,
        PlantWhat::PaleFactory => 13.0,
        PlantWhat::Shed => 8.0,
        PlantWhat::Office => 10.0,
        PlantWhat::Gatehouse => 3.0,
        PlantWhat::BoilerHouse => 7.0,
        PlantWhat::EngineHouse => 9.0,
        PlantWhat::WaterWheel => 6.0,
        PlantWhat::Furnace => 7.0,
        PlantWhat::BlastFurnace => 30.0,
        PlantWhat::BottleKiln => 17.0,
        PlantWhat::RoundKiln => 5.0,
        PlantWhat::CokeOvens => 5.0,
        PlantWhat::LongKiln => 8.0,
        PlantWhat::Converter | PlantWhat::Tank => 9.0,
        PlantWhat::Chimney => 35.0,
        PlantWhat::Flare => 30.0,
        PlantWhat::Silo => 18.0,
        PlantWhat::Column => 32.0,
        PlantWhat::Vat => 3.0,
        PlantWhat::CoolingTower => 70.0,
        PlantWhat::Conveyor | PlantWhat::YardCrane => 10.0,
        PlantWhat::PipeBridge => 6.0,
        PlantWhat::Transformers => 5.0,
        PlantWhat::Wall => 2.4,
        PlantWhat::Gate => 3.0,
        PlantWhat::PanelRow => 2.2,
        PlantWhat::WaterTower => 22.0,
        PlantWhat::Stacks => 1.6,
    }
}

impl Part<'_> {
    fn doing(&self) -> Doing {
        match self.p.state { State::InUse => Doing::Working, State::Cold | State::Empty => Doing::Idle, State::Broken | State::Roofless => Doing::Derelict }
    }

    /// Builds with the parts of the old works on the ground this one has.
    fn with(&self, draw: impl FnOnce(&mut Ctx)) -> Model {
        let mut m = Model::default();
        let site = Site::level(Vec3::ZERO, 0.0);
        let w = Works { size: 1.0, founded: self.year, state: self.doing(), water: false, rail: false, detail: level(self.detail), seed: self.seed };
        let mut c = Ctx::part(&mut m.solid, &mut m.smoke, &mut m.flat, &site, &w, &self.pal, self.w * 0.5, self.d * 0.5, 0.0);
        draw(&mut c);
        c.finish();
        m
    }
    /// With a frame of its own, as the machines of a pit are built.
    fn rigged(&self, scale: f32, draw: impl FnOnce(&mut Rig)) -> Model {
        let mut m = Model::default();
        draw(&mut Rig::new(&mut m.solid, Vec3::ZERO, Quat::IDENTITY, scale, level(self.detail)));
        m
    }

    fn storeys(&self) -> usize { ((self.h / STOREY).round() as usize).max(1) }

    fn build(&self) -> Option<(Model, Fit)> {
        use PlantWhat::*;
        let told = |m| Some((m, Fit::Told));
        let into = |m| Some((m, Fit::Into));
        match self.p.what {
            Workshop => told(self.workshop()),
            Mill => told(if self.year >= 1925 { self.pale() } else { self.mill() }),
            SawRoof => told(self.teeth()),
            Hall => told(if self.year >= 1950 { self.sheeted(false) } else { self.hall() }),
            PaleFactory => told(self.pale()),
            Shed => told(match self.year { ..1900 => self.on_posts(), 1900..1950 => self.boarded(), 1950..1985 => self.sheeted(true), _ => self.great_box() }),
            CleanHall => told(self.clean()),
            Office => Some(self.office()),
            Gatehouse => told(self.lodge()),
            BoilerHouse => told(self.boilers()),
            EngineHouse => told(self.engine_house()),
            WaterWheel => told(self.with(|c| c.wheel(0.0, 0.0, (self.d * 0.5).min(self.h * 0.55), self.w * 0.8, true, *self.pal.timber.waterwheel))).filter(|_| self.detail != Detail::Far),
            Furnace => told(self.furnace()),
            BlastFurnace => told(self.blast_furnace()),
            BottleKiln => into(self.with(|c| { c.bottle_kiln(0.0, 0.0, self.w * 0.43, self.p.state != State::Broken, self.kiln_brick()); })),
            RoundKiln if self.p.wall == Ink::Mud => into(self.clamp()),
            RoundKiln => into(self.rigged(1.0, |r| { diggers::kiln(r, &self.pal); })),
            LongKiln if self.d >= units(7.5) => told(self.brick_kiln()),
            CokeOvens => into(self.with(|c| { c.g = self.d / 0.018; furnaces::coke_ovens(c, -self.w * 0.5, self.w, 0.0); })),
            Converter => into(self.converter()),
            Chimney => told(self.chimney()),
            Tank => told(self.with(|c| { c.tank(0.0, 0.0, self.w.min(self.d) * 0.49, self.h * 0.92, self.iron()); })),
            Vat if self.year >= 1900 => told(self.with(|c| { c.tank(0.0, 0.0, self.w.min(self.d) * 0.49, self.h * 0.9, self.iron()); })),
            Silo => told(self.with(|c| c.silo(0.0, 0.0, self.w.min(self.d) * 0.49, self.h * 0.9, *if self.year < 1950 { self.pal.modern.concrete } else { self.pal.modern.cladding_white }))),
            Column => told(self.with(|c| { c.column(0.0, 0.0, self.w.min(self.d) * 0.36, self.h * 0.97, lerp(*self.pal.iron.plate, *self.pal.modern.cladding_white, 0.55)); })),
            CoolingTower if self.h < units(16.0) => told(self.cooler()),
            CoolingTower => told(self.with(|c| { c.cooling_tower(0.0, 0.0, self.w.min(self.d) * 0.5, self.h, *self.pal.modern.concrete); })),
            Conveyor => told(self.conveyor()),
            PipeBridge if self.detail != Detail::Far => told(self.with(|c| c.pipe_rack((-self.w * 0.5, 0.0), (self.w * 0.5, 0.0), self.h * 0.9, 4))),
            YardCrane => into(self.rigged(1.0, |r| diggers::derrick(r, self.year >= 1870, self.turn % 2 == 0, *self.pal.timber.planks, &self.pal))),
            Transformers => told(self.transformers()),
            Wall => told(self.with(|c| c.wall_run((-self.w * 0.5, 0.0), (self.w * 0.5, 0.0), self.h, self.d.max(0.0016), if self.year >= 1925 { *self.pal.modern.mullion } else { c.yard_wall() }, self.year < 1925))),
            Gate => told(self.with(|c| { let side = self.d.max(0.004); for x in [-1.0f32, 1.0] { c.pier(x * (self.w * 0.5 - side * 0.5), 0.0, side, self.h, if self.year >= 1925 { *self.pal.modern.concrete } else { c.yard_wall() }); } })),
            PanelRow => into(self.rigged(1.0, |r| diggers::solar(r, ((self.w / 0.0165).round() as usize).max(1), &self.pal))),
            WaterTower => told(self.with(|c| { let r = self.w.min(self.d) * 0.48; c.water_tower(0.0, 0.0, self.h - r * 2.1, r); })),
            // Barrels in rows, or whatever is stacked square, of the stuff the scene says.
            Stacks if self.turn % 3 == 1 => told(self.with(|c| c.drums(0.0, 0.0, self.w, self.d, self.goods()))),
            Stacks => told(self.with(|c| c.stacks(0.0, 0.0, self.w, self.d, ((self.w / 0.014).round() as usize).max(1), ((self.d / 0.014).round() as usize).max(1), self.h, self.goods()))),
            _ => None,
        }
    }

    fn goods(&self) -> Rgba {
        let p = palette();
        match self.p.wall { Ink::Timber | Ink::DarkTimber => *p.timber.planks, Ink::Iron | Ink::Steel => *p.iron.plate, Ink::RedBrick => *p.brick.red, Ink::Limewash | Ink::Plaster => *p.goods.cloth, _ => self.wall }
    }

    fn iron(&self) -> Rgba { if self.year < 1940 { *self.pal.iron.plate } else { shade(*self.pal.modern.shed_roof, 1.02) } }
    fn kiln_brick(&self) -> Rgba { if matches!(self.p.wall, Ink::GreyStone | Ink::PaleStone) { self.wall } else { shade(*palette().brick.red, 0.96) } }
    fn slate(&self, c: &Ctx) -> Rgba { c.tone(if self.year < 1790 { *palette().roofs.stone_slate } else { *palette().slate.works }) }

    // ------------------------------------------------------------ before the steel frame

    /// A range of one floor or two, with a wide door and a window to each bay. The oldest is of
    /// stone under stone slates with a steep roof.
    fn workshop(&self) -> Model {
        self.with(|c| {
            let n = self.storeys().min(3);
            let h = c.storeys(n);
            let boards = matches!(self.p.wall, Ink::DarkTimber | Ink::Timber);
            let s = c.shed_pitched(0.0, 0.0, self.w, self.d, h, if self.year < 1790 { 0.44 } else { 0.34 }, false, c.tone(self.wall), self.slate(c));
            if boards { c.fill(&s, Fill::Posts); } else { c.windows(&s, 0, n, true); }
            let u = -self.w * 0.5 + self.w * [0.5, 0.3, 0.68, 0.22][usize::from(self.turn) % 4];
            c.doors(&s, Face::Front, u - 0.0062, u + 0.0062, 0.0, 0.0145, self.year < 1870, *self.pal.timber.door);
            if n > 1 { c.hoist(&s, Face::Front, self.w * if u < 0.0 { 0.3 } else { -0.3 }, 1); }
            if self.w > 0.12 { c.roof_lights(&s, ((self.w / 0.03) as usize).max(1)); }
        })
    }

    /// A brick block of floors, one window over the next, with its hoist and, where it is long
    /// enough to need one, a stair in a tower of its own at one end.
    fn mill(&self) -> Model {
        self.with(|c| {
            let n = self.storeys().max(2);
            let h = c.storeys(n);
            let (wall, roof) = (c.tone(self.wall), self.slate(c));
            let stair = self.w > 0.11 && self.d > 0.05;
            let side = (self.d * 0.42).clamp(0.022, 0.034);
            let out = if stair { side * 0.3 } else { 0.0 };
            let dep = self.d - out;
            let z = -out * 0.5;
            let b = c.shed_pitched(0.0, z, self.w, dep, h, if dep > 0.09 { 0.24 } else { 0.32 }, false, wall, roof);
            c.windows(&b, 0, n, true);
            let left = self.turn % 2 == 0;
            let end = self.w * 0.5;
            if stair {
                let x = if left { -end + side * 0.5 + 0.004 } else { end - side * 0.5 - 0.004 };
                let t = c.tower(x, self.d * 0.5 - side * 0.5, side, h + 1.25 * STOREY, wall, roof);
                c.windows(&t, 0, n + 1, false);
            }
            let u = if left { end - 0.013 } else { -end + 0.013 };
            c.hoist(&b, Face::Front, u, 1);
            let v = if stair { 0.0 } else { -u };
            c.doors(&b, Face::Front, v - 0.0068, v + 0.0068, 0.0, 0.0155, self.year < 1870, *self.pal.timber.door);
        })
    }

    /// One floor under north lights, with its offices in brick and stone along the front of the
    /// later ones, a taller middle with the way in.
    fn teeth(&self) -> Model {
        self.with(|c| {
            let (wall, roof) = (c.tone(self.wall), self.slate(c));
            let stone = c.tone(*self.pal.modern.portland);
            let office = if self.year >= 1880 && self.d > 0.09 && self.w > 0.09 { 0.019 } else { 0.0 };
            let dep = self.d - office;
            let h = self.h.max(STOREY);
            let teeth = ((self.w / 0.023).round() as usize).max(2);
            let s = c.sawtooth(0.0, -office * 0.5, self.w, dep, h, teeth, false, wall, roof);
            if office == 0.0 {
                let u = self.w * [0.0, 0.28, -0.3, 0.1][usize::from(self.turn) % 4];
                c.doors(&s, Face::Front, u - 0.0068, u + 0.0068, 0.0, 0.0145, false, *self.pal.timber.door);
                return;
            }
            c.doors(&s, Face::EndB, -0.0068, 0.0068, 0.0, 0.0145, false, *self.pal.timber.door);
            let n = if self.w > 0.3 { 3 } else { 2 };
            let long = (self.w * 0.72).min(0.26);
            let z = self.d * 0.5 - office * 0.5;
            let x = if self.turn % 2 == 0 { -self.w * 0.5 + long * 0.5 } else { self.w * 0.5 - long * 0.5 };
            let felt = c.tone(*self.pal.modern.felt);
            let o = c.flat_block(x, z, long, office, c.storeys(n), wall, felt, stone);
            c.fill(&o, Fill::Windows);
            let mid = (long * 0.24).clamp(0.02, 0.034);
            let m = c.flat_block(x, z + 0.0015, mid, office + 0.003, c.storeys(n) + 0.008, wall, felt, stone);
            c.fill(&m, Fill::Windows);
            c.doors(&m, Face::Front, -0.0058, 0.0058, 0.0, 0.0145, true, *self.pal.timber.door);
            for (s, w) in [(&o, long), (&m, mid)] {
                for k in 1..=n {
                    let y = c.storeys(k) - 0.0016;
                    c.panel(s, Face::Front, -w * 0.5, w * 0.5, y, y + 0.0014, 0.0005, stone);
                }
            }
        })
    }

    /// One tall room with arched lights from near the floor to the eaves and a vent along the
    /// ridge for the heat of what is done in it.
    fn hall(&self) -> Model {
        self.with(|c| {
            let s = c.shed_pitched(0.0, 0.0, self.w, self.d, self.h, if self.d > 0.12 { 0.26 } else { 0.34 }, false, c.tone(self.wall), self.slate(c));
            let bays = ((self.w / (1.55 * BAY)).floor() as usize).max(2);
            let gate = usize::from(self.turn) % bays;
            let top = self.h - 0.006;
            for face in [Face::Front, Face::Back] {
                for k in 0..bays {
                    let u = -self.w * 0.5 + self.w * (k as f32 + 0.5) / bays as f32;
                    if face == Face::Front && k == gate { continue; }
                    c.light(&s, face, u - 0.0036, u + 0.0036, 0.0088, top, true);
                }
            }
            let u = -self.w * 0.5 + self.w * (gate as f32 + 0.5) / bays as f32;
            c.doors(&s, Face::Front, u - 0.0078, u + 0.0078, 0.0, (self.h * 0.6).clamp(0.015, 0.032), true, *self.pal.timber.door);
            for face in [Face::EndA, Face::EndB] {
                let n = ((self.d / (2.0 * BAY)).floor() as usize).max(1);
                for k in 0..n {
                    let u = -self.d * 0.5 + self.d * (k as f32 + 0.5) / n as f32;
                    c.light(&s, face, u - 0.0036, u + 0.0036, 0.0088, top, true);
                }
            }
            c.ridge_vent(&s, 0.72, self.year >= 1860 && self.turn % 2 == 0);
        })
    }

    /// A roof on posts.
    fn on_posts(&self) -> Model {
        self.with(|c| {
            // One roof is as deep as its beams are long: what is deeper has several, side by side.
            let spans = ((self.d / 0.085).ceil() as usize).max(1);
            let dep = self.d / spans as f32;
            for i in 0..spans {
                let z = -self.d * 0.5 + dep * (i as f32 + 0.5);
                c.open_shed(0.0, z, self.w - 0.002, dep, self.h.max(STOREY), false, c.tone(*self.pal.timber.headframe), if self.year < 1840 { c.tone(*palette().roofs.barn) } else { self.slate(c) });
            }
        })
    }

    /// Between the posts and the sheets: tarred boards on a frame, lit from the roof.
    fn boarded(&self) -> Model {
        self.with(|c| {
            let spans = ((self.d / 0.13).ceil() as usize).max(1);
            let dep = self.d / spans as f32;
            let wall = c.tone(if matches!(self.p.wall, Ink::RedBrick | Ink::YellowBrick | Ink::DarkBrick) { self.wall } else { *palette().timber.barn_tarred });
            for i in 0..spans {
                let z = -self.d * 0.5 + dep * (i as f32 + 0.5);
                let s = c.shed_pitched(0.0, z, self.w, dep, self.h, 0.24, false, wall, self.slate(c));
                if wall == c.tone(*palette().timber.barn_tarred) { c.fill(&s, Fill::Posts); }
                c.roof_lights(&s, ((self.w / 0.034).round() as usize).max(1));
                if i + 1 == spans {
                    for k in 0..((self.w / 0.12) as usize).max(1) {
                        let u = -self.w * 0.5 + 0.02 + 0.12 * k as f32;
                        c.doors(&s, Face::Front, u - 0.0068, u + 0.0068, 0.0, 0.0165, false, *self.pal.timber.door);
                    }
                }
            }
        })
    }

    // ------------------------------------------------------------ and after

    /// The daylight factory: floors of glass between slim pale piers under a flat roof, and a stair
    /// in a tower in the works' own colour. On one floor it is lit from monitors along the roof.
    fn pale(&self) -> Model {
        self.with(|c| {
            let pale = c.tone(if matches!(self.p.wall, Ink::RedBrick | Ink::YellowBrick | Ink::DarkBrick) { *self.pal.brick.pale } else { *self.pal.modern.portland });
            let glass = *self.pal.modern.curtain_glass;
            let hue = c.tone(self.hue);
            let felt = daylight_roof(hue, &self.pal);
            let wall = if c.far() { lerp(pale, glass, 0.5) } else { pale };
            let n = self.storeys();
            let tower = self.w > 0.1 && self.d > 0.04 && n > 1;
            let side = 0.0165f32.min(self.w * 0.2);
            let (len, x) = if tower { (self.w - side + 0.001, (side - 0.001) * 0.5 * if self.turn % 2 == 0 { 1.0 } else { -1.0 }) } else { (self.w, 0.0) };
            let tall = n <= 1 || self.h > 7.5 * STOREY;
            let s = c.flat_block(x, 0.0, len, self.d, self.h, wall, felt, pale);
            for f in FACES {
                let l = if matches!(f, Face::Front | Face::Back) { len } else { self.d };
                if tall {
                    // One room as high as the building: its lights go up in strips.
                    c.glaze(&s, f, -l * 0.5 + 0.003, l * 0.5 - 0.003, 0.0095, self.h - 0.006, 0.006, glass);
                } else {
                    for k in 0..n { c.glaze(&s, f, -l * 0.5 + 0.002, l * 0.5 - 0.002, k as f32 * STOREY + 0.0058, (k + 1) as f32 * STOREY - 0.0028, 0.0026, glass); }
                }
            }
            let u = len * 0.5 - 0.012;
            c.panel(&s, Face::Front, u - 0.0066, u + 0.0066, 0.0, 0.0165, 0.0014, shade(hue, 0.8));
            if n <= 1 { c.monitors(&s, pale); } else { c.roof_plant(&s, 3, 0); }
            if tower {
                let tx = (self.w * 0.5 - side * 0.5) * if self.turn % 2 == 0 { -1.0 } else { 1.0 };
                let dep = 0.022f32.min(self.d);
                let th = self.h + 0.016;
                let t = c.flat_block(tx, self.d * 0.5 - dep * 0.5, side, dep, th, hue, hue, pale);
                c.glaze(&t, Face::Front, -0.0042, 0.0042, 0.018, th - 0.004, 0.0004, glass);
                c.panel(&t, Face::Front, -0.0038, 0.0038, 0.0, 0.0145, 0.0011, c.tone(*self.pal.modern.mullion));
            }
        })
    }

    /// Wide spans on steel frames, sheeted in colour over a low brick wall and lit from the roof.
    fn sheeted(&self, docks: bool) -> Model {
        self.with(|c| {
            let clad = c.tone(self.hue);
            let (dado, roof) = (c.tone(*palette().brick.pale), portal_roof(clad, &self.pal));
            let (spans, wide) = c.spread(self.w, 0.075, 0.0, 12);
            for i in 0..spans {
                let x = -self.w * 0.5 + self.w * (i as f32 + 0.5) / spans as f32;
                let s = c.shed_pitched(x, 0.0, self.d, self.w / spans as f32, self.h, 0.13, true, clad, roof);
                c.fill(&s, Fill::Nothing);
                let mut faces = vec![Face::EndA, Face::EndB];
                if i == 0 { faces.push(Face::Back); }
                if i + 1 == spans { faces.push(Face::Front); }
                for f in faces {
                    let l = if matches!(f, Face::Front | Face::Back) { self.d } else { self.w / spans as f32 };
                    c.sheeting(&s, f, 0.0085, self.h, clad);
                    c.panel(&s, f, -l * 0.5, l * 0.5, 0.0, 0.0085, 0.0009, dado);
                }
                c.roof_lights(&s, ((self.d / if c.near() { 0.032 } else { 0.045 }).round() as usize).max(1));
                if docks { c.docks(&s, Face::EndB, -wide * 0.46, wide * 0.46, 2, clad, false); }
                else if i % 2 == 0 { c.panel(&s, Face::EndB, -0.011, 0.011, 0.0, (self.h * 0.55).min(0.04), 0.0012, shade(clad, 0.72)); }
            }
        })
    }

    /// One great box under a wide pale roof, docks down its front and a corner of glass where the
    /// offices are. From 2030 one end of it is a blind tower of racks.
    fn great_box(&self) -> Model {
        self.with(|c| {
            let (white, roof) = (c.tone(*self.pal.modern.cladding_white), c.tone(*self.pal.modern.shed_roof));
            let racks = self.year >= 2030 && self.w > 0.2;
            let hue = c.tone(self.hue);
            let (wall, band) = if racks { (white, hue) } else { (hue, white) };
            let mut x0 = -self.w * 0.5;
            if racks {
                let w = (self.w * 0.3).clamp(0.024, 0.12);
                let tall = self.h * 1.9;
                let s = c.flat_block(x0 + w * 0.5, 0.0, w, self.d, tall, white, roof, hue);
                for f in FACES {
                    let l = if matches!(f, Face::Front | Face::Back) { w } else { self.d };
                    c.sheeting(&s, f, 0.0, tall, white);
                    for k in 0..3 { c.panel(&s, f, -l * 0.5, l * 0.5, tall * k as f32 * 0.2, tall * (k as f32 + 1.0) * 0.2, 0.0011, lerp(band, white, 0.06 + 0.26 * k as f32)); }
                }
                x0 += w - 0.001;
            }
            let len = self.w * 0.5 - x0;
            let x = x0 + len * 0.5;
            let s = c.flat_block(x, 0.0, len, self.d, self.h, wall, roof, hue);
            for f in FACES {
                let l = if matches!(f, Face::Front | Face::Back) { len } else { self.d };
                c.sheeting(&s, f, 0.0, self.h - 0.008, wall);
                c.panel(&s, f, -l * 0.5, l * 0.5, self.h - 0.0085, self.h - 0.001, 0.0011, band);
            }
            c.roof_strips(&s);
            c.roof_plant(&s, 5, strips(&s));
            let office = if len > 0.1 { (len * 0.24).clamp(0.02, 0.06) } else { 0.0 };
            if office > 0.0 {
                let glass = *if racks { self.pal.modern.green_glass } else { self.pal.modern.tower_glass };
                let od = 0.013;
                let o = c.flat_block(x + len * 0.5 - office * 0.5 + 0.002, self.d * 0.5 + od * 0.5 - 0.006, office, od, self.h + 0.004, if c.far() { glass } else { white }, roof, white);
                for f in [Face::Front, Face::EndA, Face::EndB] {
                    let l = if f == Face::Front { office } else { od };
                    for k in 0..self.storeys().min(4) { let y = k as f32 * STOREY; c.glaze(&o, f, -l * 0.5 + 0.0008, l * 0.5 - 0.0008, y + 0.0016, y + STOREY - 0.0014, 0.0007, glass); }
                }
                c.ledge(&o, Face::Front, -0.008, 0.008, 0.0162, 0.018, 0.007, hue);
            }
            c.docks(&s, Face::Front, -len * 0.5 + 0.004, len * 0.5 - office - 0.006, 14, hue, false);
        })
    }

    /// Where dust is kept out: white, almost without windows, and more plant on the roof than people below it.
    fn clean(&self) -> Model {
        self.with(|c| {
            let (white, roof) = (c.tone(*self.pal.modern.cladding_white), c.tone(shade(*self.pal.modern.shed_roof, 1.04)));
            let hue = c.tone(self.hue);
            let s = c.flat_block(0.0, 0.0, self.w, self.d, self.h, white, roof, white);
            for f in FACES {
                let l = if matches!(f, Face::Front | Face::Back) { self.w } else { self.d };
                c.sheeting(&s, f, 0.0, self.h, white);
                c.panel(&s, f, -l * 0.5, l * 0.5, self.h * 0.62, self.h * 0.7, 0.0011, hue);
            }
            c.glaze(&s, Face::Front, -self.w * 0.5 + 0.004, -self.w * 0.5 + (self.w * 0.3).clamp(0.03, 0.09), 0.0016, (2.0 * STOREY).min(self.h * 0.6), 0.0008, *self.pal.modern.tower_glass);
            c.roof_plant(&s, 12, 0);
            c.docks(&s, Face::Back, -self.w * 0.3, self.w * 0.3, 3, hue, false);
        })
    }

    fn office(&self) -> (Model, Fit) {
        let n = self.storeys();
        let tower = |storeys: usize| towers::Tower { w: self.w + 2.0 * towers::MARGIN, d: self.d + 2.0 * towers::MARGIN, storeys: storeys as u8, built: self.year, detail: level(self.detail), seed: self.seed };
        let site = Site::level(Vec3::ZERO, 0.0);
        let mut m = Model::default();
        match self.year {
            ..1900 => {}
            1900..1925 if n >= 5 => { towers::office_block(&mut m, &site, &tower(n.min(12)), &self.pal); return (m, Fit::Told); }
            1925..1955 if n >= 9 => { towers::stepped(&mut m, &site, &tower(n.min(32)), &self.pal); return (m, Fit::Told); }
            1955..1990 if n >= 6 => { offices::office(&mut m.solid, &site, &offices::Office { storeys: (n - 2) as u8, detail: level(self.detail), seed: self.seed }, &self.pal); return (m, Fit::Into); }
            1990.. if n >= 12 => { offices::tower(&mut m.solid, &mut m.green, &site, &offices::Tower { storeys: n as u8, built: self.year, detail: level(self.detail), seed: self.seed }, &self.pal); return (m, Fit::Into); }
            1990.. if n >= 5 => { blocks::tower(&mut m.solid, &mut m.green, &site, &blocks::Tower { width: self.w, depth: self.d, storeys: (n - 2) as u8, age: blocks::Age::Renewal, detail: level(self.detail), seed: self.seed }, &self.pal); return (m, Fit::Told); }
            _ => {}
        }
        // A few floors of clerks: brick with courses of stone, and later bands of glass.
        let m = self.with(|c| {
            let n = n.clamp(1, 6);
            let (stone, felt) = (c.tone(*self.pal.modern.portland), c.tone(*self.pal.modern.felt));
            let h = c.storeys(n);
            if self.year < 1930 {
                let wall = c.tone(self.wall);
                let s = c.flat_block(0.0, -0.0008, self.w, self.d - 0.0016, h, wall, if self.year < 1880 { self.slate(c) } else { felt }, stone);
                c.fill(&s, Fill::Windows);
                let mid = (self.w * 0.22).clamp(0.017, 0.034);
                let t = c.flat_block(0.0, 0.0, mid, self.d, h + 0.007, wall, felt, stone);
                c.fill(&t, Fill::Windows);
                c.doors(&t, Face::Front, -0.0058, 0.0058, 0.0, 0.0145, true, *self.pal.timber.door);
                for (s, w) in [(&s, self.w), (&t, mid)] { for k in 1..=n { let y = c.storeys(k) - 0.0016; c.panel(s, Face::Front, -w * 0.5, w * 0.5, y, y + 0.0014, 0.0005, stone); } }
            } else {
                let glass = *if self.year < 1985 { self.pal.modern.curtain_glass } else { self.pal.modern.tower_glass };
                let s = c.flat_block(0.0, 0.0, self.w, self.d, h, if c.far() { lerp(stone, glass, 0.5) } else { c.tone(*self.pal.modern.spandrel) }, felt, c.tone(*self.pal.modern.concrete));
                c.ribbons(&s, n, c.tone(self.hue), glass);
            }
        });
        (m, Fit::Told)
    }

    fn lodge(&self) -> Model {
        self.with(|c| {
            let wall = c.tone(match self.year { ..1925 => self.wall, 1925..1950 => *self.pal.modern.portland, 1950..1985 => *palette().brick.pale, _ => *self.pal.modern.cladding_white });
            if self.year < 1880 {
                let s = c.shed_pitched(0.0, 0.0, self.w, self.d, STOREY, 0.5, false, wall, self.slate(c));
                c.door(&s, Face::Front, -self.w * 0.22);
                c.light(&s, Face::Front, self.w * 0.08, self.w * 0.3, 0.0082, 0.0162, false);
                let (x, z) = s.local(self.w * 0.32, 0.0);
                c.stack(x, z, STOREY + s.rise + 0.006, 0.0056, c.tone(*self.pal.brick.chimney), 0.0);
                return;
            }
            let trim = c.tone(if self.year < 1950 { *self.pal.modern.portland } else { *self.pal.modern.cladding_white });
            let s = c.flat_block(0.0, -0.002, self.w, self.d - 0.004, 0.86 * STOREY, wall, c.tone(*self.pal.modern.felt), trim);
            let l = self.w;
            c.glaze(&s, Face::Front, -l * 0.5 + 0.0105, l * 0.5 - 0.002, 0.0062, 0.0135, 0.0014, *self.pal.glass.window);
            c.panel(&s, Face::Front, -l * 0.5 + 0.002, -l * 0.5 + 0.0085, 0.0, 0.0135, 0.0009, c.tone(*self.pal.modern.mullion));
            c.ledge(&s, Face::Front, -l * 0.5, l * 0.5, 0.0148, 0.0164, 0.005, trim);
        })
    }

    /// Its end to the yard, with the fires seen through the doors.
    fn boilers(&self) -> Model {
        self.with(|c| {
            if self.year >= 1950 {
                let clad = c.tone(*self.pal.modern.cladding_white);
                let s = c.flat_block(0.0, 0.0, self.w, self.d, self.h, clad, c.tone(*self.pal.modern.shed_roof), clad);
                for f in FACES { c.sheeting(&s, f, 0.0026, self.h, clad); }
                return;
            }
            let s = c.shed_pitched(0.0, 0.0, self.w, self.d, self.h, 0.32, false, c.tone(if self.year < 1925 { self.wall } else { *palette().brick.pale }), self.slate(c));
            let n = ((self.w / 0.024).floor() as usize).max(1);
            for i in 0..n {
                let u = -self.w * 0.5 + self.w * (i as f32 + 0.5) / n as f32;
                if self.p.state == State::InUse { c.glow(&s, Face::Front, u - 0.0045, u + 0.0045, 0.0, 0.011, true); } else { c.mouth(&s, Face::Front, u - 0.0045, u + 0.0045, 0.0, 0.011, true); }
            }
            c.ridge_vent(&s, 0.5, false);
        })
    }

    /// One tall room for the engine, lit by tall arched windows for whoever oils it.
    fn engine_house(&self) -> Model {
        self.with(|c| {
            let wall = c.tone(if self.year < 1925 { self.wall } else { *palette().brick.pale });
            let s = c.shed_pitched(0.0, 0.0, self.w, self.d, self.h, 0.42, false, wall, self.slate(c));
            let n = ((self.w / 0.018).floor() as usize).max(2);
            let door = usize::from(self.turn) % n;
            for face in [Face::Front, Face::Back] {
                for i in 0..n {
                    let u = -self.w * 0.5 + self.w * (i as f32 + 0.5) / n as f32;
                    if face == Face::Front && i == door { c.doors(&s, face, u - 0.0042, u + 0.0042, 0.0, 0.0145, true, *self.pal.timber.door); } else { c.light(&s, face, u - 0.0036, u + 0.0036, 0.011, self.h - 0.006, true); }
                }
            }
            for face in [Face::EndA, Face::EndB] { c.light(&s, face, -0.0036, 0.0036, 0.011, self.h - 0.004, true); }
        })
    }

    // ------------------------------------------------------------ fire

    fn furnace(&self) -> Model {
        let late = self.year >= 1925;
        self.with(|c| {
            if late {
                // A box of steel with its burners below and two flues over it.
                let plate = c.tone(lerp(*self.pal.iron.plate, *self.pal.modern.cladding_white, 0.35));
                let s = c.flat_block(0.0, 0.0, self.w, self.d, self.h * 0.62, plate, shade(plate, 0.8), plate);
                for f in FACES { c.sheeting(&s, f, 0.0, self.h * 0.62, plate); }
                for x in [-0.25f32, 0.25] { c.flue(x * self.w, 0.0, self.h, 0.0036, 0.003, shade(plate, 0.9), *self.pal.smoke.soot, 0.0); }
                c.panel(&s, Face::Front, -self.w * 0.3, self.w * 0.3, 0.003, 0.0085, 0.0012, if self.p.state == State::InUse { shade(*self.pal.iron.glow, 1.3) } else { *self.pal.smoke.soot });
                return;
            }
            let foot = self.w.min(self.d);
            if self.year >= 1870 && self.h > foot * 1.3 {
                // A cupola of iron plate.
                c.furnace_shell(0.0, 0.0, foot * 0.42, self.h, c.tone(*self.pal.iron.plate));
                return;
            }
            let stone = c.tone(if self.year < 1840 { self.wall } else { self.kiln_brick() });
            let head = foot * if self.h > foot * 1.2 { 0.66 } else { 0.8 };
            c.furnace_stack(0.0, 0.0, foot, head, self.h * 0.94, stone);
            // The fire is seen in the arch at its front.
            let p = c.at(0.0, foot * 0.5 + 0.0012);
            let fire = if self.p.state == State::InUse { shade(*self.pal.iron.glow, 1.5) } else { *self.pal.smoke.soot };
            let (w, h) = (foot * 0.17, (foot * 0.3).min(self.h * 0.28));
            c.solid.quad_toward([p + Vec3::X * -w, p + Vec3::X * w, p + Vec3::new(w * 0.7, h, -h * 0.05), p + Vec3::new(-w * 0.7, h, -h * 0.05)], [fire; 4], Vec3::Z);
        })
    }

    /// The furnace in its iron shell with its gallery, the lift that feeds it, and the stoves that
    /// heat its blast beside it.
    fn blast_furnace(&self) -> Model {
        self.with(|c| {
            let r = (self.w * 0.24).min(self.d * 0.4);
            let x = -self.w * 0.5 + r * 1.35;
            let plate = c.tone(*self.pal.iron.plate);
            let h = self.h * 0.9;
            c.furnace_shell(x, 0.0, r, h, plate);
            c.charging_gallery(x, 0.0, r * 1.15, h - 0.004);
            c.flue(x, 0.0, self.h, r * 0.34, r * 0.3, shade(plate, 0.9), *self.pal.smoke.soot, 0.0);
            c.lift(x, -self.d * 0.5 + r * 0.45, r * 0.7, h);
            let stoves = if self.w > 0.09 { 3 } else { 2 };
            let sr = (self.d / (2.3 * stoves as f32)).min(self.w * 0.14);
            for i in 0..stoves {
                let z = -self.d * 0.5 + self.d * (i as f32 + 0.5) / stoves as f32;
                let sx = self.w * 0.5 - sr;
                c.flue(sx, z, self.h * 0.7, sr, sr, shade(plate, 1.15), shade(plate, 0.85), 0.0);
                c.hoops(sx, z, self.h * 0.7, sr, sr, &[0.3, 0.6, 0.86], shade(plate, 0.8));
            }
            // The pipe that brings the hot wind.
            let y = Vec3::Y * self.h * 0.2;
            c.solid.beam(c.site.at(self.w * 0.5 - sr, 0.0) + y, c.site.at(x, 0.0) + y, 0.0044, shade(plate, 1.1));
        })
    }

    /// Turf over smouldering cordwood.
    fn clamp(&self) -> Model {
        self.with(|c| {
            let r = 0.02;
            let p = c.at(0.0, 0.0);
            let g = &self.pal.ground;
            if self.p.state != State::InUse && self.turn % 2 == 0 {
                c.solid.frustum_turned(p, r * 0.9, r * 0.25, r * 0.9, 7, 0.3, 0.0, *self.pal.timber.logs, Some(*self.pal.timber.planks));
                return;
            }
            c.solid.frustum_turned(p, r, r * 0.66, r * 0.7, 9, 0.0, 0.0, *g.charcoal_clamp, None);
            c.solid.frustum_turned(p + Vec3::Y * r * 0.7, r * 0.66, 0.0, r * 0.36, 9, 0.0, 0.0, *g.charcoal_clamp_top, None);
        })
    }

    /// A long bank of chambers that are fired one after the other, under a roof on posts.
    fn brick_kiln(&self) -> Model {
        self.with(|c| {
            let brick = c.tone(self.kiln_brick());
            let s = c.bank(0.0, 0.0, self.w, self.d, self.h * 0.5, false, brick, shade(brick, 0.85));
            let n = ((self.w / 0.03).floor() as usize).max(2);
            for i in 0..n {
                let u = -self.w * 0.5 + self.w * (i as f32 + 0.5) / n as f32;
                // One chamber burns, the next ones are being emptied or filled.
                if self.p.state == State::InUse && i % 5 == usize::from(self.turn) % 5 { c.glow(&s, Face::Front, u - 0.0055, u + 0.0055, 0.0, self.h * 0.36, true); } else { c.mouth(&s, Face::Front, u - 0.0055, u + 0.0055, 0.0, self.h * 0.36, true); }
                c.mouth(&s, Face::Back, u - 0.0055, u + 0.0055, 0.0, self.h * 0.36, true);
            }
            c.open_shed(0.0, 0.0, self.w - 0.006, self.d - 0.004, self.h * 0.8, false, c.tone(*self.pal.timber.headframe), c.tone(*palette().roofs.drying_shed));
        })
    }

    /// The vessel in its trunnions under the hood that takes its flame.
    fn converter(&self) -> Model {
        self.with(|c| {
            let (r, h) = (0.0165, 0.06);
            let plate = c.tone(*self.pal.iron.converter);
            let girder = c.tone(*self.pal.iron.steelwork);
            for x in [-1.0f32, 1.0] { let p = c.at(x * r * 1.35, 0.0); c.solid.block(p, 0.006, 0.02, h * 0.42, 0.0, girder, Some(shade(girder, 1.1)), 0.0); }
            let p = c.at(0.0, 0.0) + Vec3::Y * h * 0.14;
            c.solid.frustum_turned(p, r * 0.55, r, h * 0.12, 9, 0.0, 0.0, plate, None);
            c.solid.frustum_turned(p + Vec3::Y * h * 0.12, r, r, h * 0.28, 9, 0.0, 0.0, plate, None);
            c.solid.frustum_turned(p + Vec3::Y * h * 0.4, r, r * 0.45, h * 0.16, 9, 0.0, 0.0, shade(plate, 1.1), Some(c.throat()));
            c.solid.beam(c.site.at(-r * 1.4, 0.0) + Vec3::Y * h * 0.4, c.site.at(r * 1.4, 0.0) + Vec3::Y * h * 0.4, 0.005, shade(girder, 0.8));
            // the hood, hung over it from a frame at the back
            let q = c.at(0.0, 0.0) + Vec3::Y * h * 0.82;
            c.solid.frustum_turned(q, r * 1.2, r * 0.5, h * 0.18, 8, 0.0, 0.0, shade(plate, 0.85), Some(*self.pal.smoke.soot));
            for x in [-1.0f32, 1.0] { c.solid.beam(c.site.at(x * r * 1.2, -r * 1.2), c.site.at(x * r * 0.9, -r * 0.6) + Vec3::Y * h * 0.86, 0.0034, girder); }
        })
    }

    fn chimney(&self) -> Model {
        self.with(|c| {
            let half = self.w.min(self.d) * 0.5;
            if self.year >= 1930 || self.p.wall == Ink::Concrete {
                let col = c.tone(*self.pal.modern.concrete);
                c.flue(0.0, 0.0, self.h, half * 0.86, half * 0.6, col, *self.pal.smoke.soot, 0.0);
                if self.h > units(60.0) {
                    // The rings that a pilot has to see.
                    for t in [0.7, 0.84, 0.965] { let r = half * (0.86 - 0.26 * t) + 0.0004; c.solid.frustum_turned(c.site.at(0.0, 0.0) + Vec3::Y * self.h * t, r, r - half * 0.012, self.h * 0.035, 8, 0.0, 0.0, c.tone(*palette().walls.lighthouse_red), None); }
                }
            } else if self.w > self.d * 1.35 {
                // The flues of a row of melting holes in one broad slab.
                let brick = c.tone(*self.pal.brick.chimney);
                let s = c.shed_pitched(0.0, 0.0, 0.001, 0.001, 0.001, 0.0, false, brick, brick);
                c.fill(&s, Fill::Nothing);
                c.slab_stack(&s, 0.0, 0.0, self.w * 0.96, self.d * 0.9, self.h, brick, 0.0);
            } else if self.h < units(13.0) {
                c.stack(0.0, 0.0, self.h, half * 1.7, c.tone(if self.year < 1790 { self.wall } else { *self.pal.brick.chimney }), 0.0);
            } else {
                c.chimney(0.0, 0.0, self.h, half / 1.26, 0.0);
            }
        })
    }

    // ------------------------------------------------------------ what goes about

    /// A box with fans, for heat that is not worth a tower.
    fn cooler(&self) -> Model {
        self.with(|c| {
            let pale = c.tone(*self.pal.modern.cladding_white);
            let s = c.flat_block(0.0, 0.0, self.w, self.d, self.h * 0.82, pale, shade(pale, 0.8), pale);
            for f in FACES { let l = if matches!(f, Face::Front | Face::Back) { self.w } else { self.d }; for k in 0..4 { let y = 0.003 + k as f32 * self.h * 0.09; c.panel(&s, f, -l * 0.5 + 0.002, l * 0.5 - 0.002, y, y + self.h * 0.05, 0.0009, *self.pal.modern.mullion); } }
            let n = ((self.w / self.d).round() as usize).max(1);
            for i in 0..n { let p = c.at(-self.w * 0.5 + self.w * (i as f32 + 0.5) / n as f32, 0.0) + Vec3::Y * self.h * 0.82; c.solid.frustum_turned(p, self.d * 0.36, self.d * 0.32, self.h * 0.18, if c.far() { 6 } else { 10 }, 0.0, 0.0, shade(pale, 0.92), Some(*self.pal.modern.mullion)); }
        })
    }

    /// From the ground at one end up to where it empties itself at the other.
    fn conveyor(&self) -> Model {
        let mut m = Model::default();
        let (a, b) = (Vec3::new(-self.w * 0.5, 0.004, 0.0), Vec3::new(self.w * 0.5, self.h * 0.9, 0.0));
        let covered = self.year >= 1935;
        diggers::conveyor(&mut m.solid, a, b, covered, (self.d / 0.0112).clamp(0.6, 1.8), level(self.detail), &|_| 0.0, &self.pal);
        m
    }

    fn transformers(&self) -> Model {
        self.with(|c| {
            let plate = c.tone(shade(*self.pal.iron.plate, 1.4));
            let (cols, rows) = (((self.w / 0.017).floor() as usize).max(1), ((self.d / 0.024).floor() as usize).max(1));
            let up = Vec3::Y * (LIFT * 0.3);
            for j in 0..rows {
                for i in 0..cols {
                    let (x, z) = (-self.w * 0.5 + self.w * (i as f32 + 0.5) / cols as f32, -self.d * 0.5 + self.d * (j as f32 + 0.5) / rows as f32);
                    let p = c.at(x, z) + up;
                    let h = self.h * 0.5;
                    c.solid.block(p, 0.0092, 0.0072, h, 0.0, plate, Some(shade(plate, 1.12)), LIFT);
                    if c.far() { continue; }
                    // the fins that cool it, and the three posts of white china its wires come in at
                    for s in [-1.0f32, 1.0] { c.solid.block(p + Vec3::new(s * 0.0056, 0.0, 0.0), 0.0016, 0.006, h * 0.8, 0.0, shade(plate, 0.84), Some(plate), LIFT); }
                    for dx in [-0.003, 0.0, 0.003] {
                        let foot = p + Vec3::new(dx, h, 0.0);
                        c.solid.beam(foot, foot + Vec3::Y * self.h * 0.26, if c.near() { 0.0009 } else { 0.0014 }, *self.pal.modern.cladding_white);
                    }
                }
            }
            if !c.far() && cols > 1 {
                // the frame the wires hang from
                let iron = c.tone(*self.pal.iron.steelwork);
                let (l, r) = (c.site.at(-self.w * 0.5, 0.0), c.site.at(self.w * 0.5, 0.0));
                let t = if c.near() { 0.0012 } else { 0.0018 };
                for p in [l, r] { c.solid.beam(p, p + Vec3::Y * self.h, t, iron); }
                c.solid.beam(l + Vec3::Y * self.h, r + Vec3::Y * self.h, t, iron);
            }
        })
    }
}
