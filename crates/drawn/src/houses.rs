//! Houses. They are the measure for everything else ("OK, I love the houses", design page 16),
//! so what was drawn before stands here as it was, and is only told three things it used to
//! choose for itself: how wide it is, what it is built of, and who stands beside it.
//!
//! **An old house keeps its shape.** It was drawn shallower than a true one, and that is much of
//! why a row reads as roofs. Where the piece gives more depth than that, the house stands at the
//! front of its ground, and what is left behind it is yard.

use crate::old::forms::{blocks, detached, flats, mill, semis, towers};
use crate::old::houses::{Cottage, Era, Farmhouse, Terrace, Townhouse, Villa, cottage, farmhouse, terrace, townhouse, villa};
use crate::old::housing::{self, Housing, Kind};
use crate::old::kit::Detail as Level;
use crate::old::scale::{BAY, STOREY};
use crate::old::{Model, Seed, Site};
use crate::stuff::{Dress, dress};
use crate::taken::{METRE, Taking, marks, units};
use glam::Vec3;
use kit::{Detail, House, Ink, Kit, Mesh, Piece, PieceWhat, Plain, State, Style};

pub(crate) fn level(detail: Detail) -> Level {
    match detail { Detail::Near => Level::Near, Detail::Usual => Level::Play, Detail::Far => Level::Far }
}

/// What a house is drawn from, once its ground is known.
pub(crate) struct Asked<'a> {
    pub(crate) house: &'a House,
    /// How wide it is and how much ground it has from front to back, in the old measure.
    pub(crate) w: f32,
    pub(crate) d: f32,
    pub(crate) storeys: u8,
    pub(crate) year: i32,
    pub(crate) seed: Seed,
    pub(crate) turn: u8,
    pub(crate) level: Level,
    pub(crate) dress: Dress,
}

/// A house as it was drawn, and where the front of its walls is in the old measure.
pub(crate) struct Built { model: Model, front: f32, scale: f32, mirrored: bool, court: bool }

impl Built {
    pub(crate) fn new(model: Model, front: f32) -> Built { Built { model, front, scale: 1.0, mirrored: false, court: false } }
}

pub(crate) fn site() -> Site<'static> { Site::level(Vec3::ZERO, 0.0) }

pub(crate) fn make(h: &House, turn: u8, detail: Detail) -> Option<Mesh> {
    let plain = Plain.stands_on(&Piece { what: PieceWhat::House(h.clone()), turn });
    let (wide, deep) = (plain[0], plain[1]);
    if h.state == State::Roofless { let storeys = if h.storeys == 0 { usual_storeys(h.style) } else { h.storeys }; return crate::rest::shell(wide, deep.min(wide.max(7.0)), 2.8 * f32::from(storeys) + 0.6, h.wall, true, turn, detail); }
    // Built together, and so of one stuff: a row is known by its year and its measure.
    let row = u32::from(h.decade) * 7 + u32::from(h.storeys) * 3 + u32::from(h.wide / 8);
    let year = i32::from(h.decade) * 10 + i32::from(turn);
    let framed = h.style == Style::TimberFrame;
    let alike = matches!(h.style, Style::Terrace | Style::BayTerrace | Style::WeaverCottage | Style::Estate) && (h.joined[0] || h.joined[1]);
    let storeys = if h.storeys == 0 { usual_storeys(h.style) } else { h.storeys };
    let asked = Asked {
        house: h,
        w: units(wide),
        d: units(deep),
        storeys,
        year,
        seed: Seed::of(11 + u32::from(turn) * 5),
        turn,
        level: level(detail),
        dress: dress(h.wall, h.roof, year, framed, u32::from(turn), row, alike),
    };
    let mut built = draw(&asked)?;
    // What was drawn with a least size of its own is made smaller where there is less ground, or it
    // would stand in the house next door.
    if let Some((lo, hi)) = built.model.solid.bounds() {
        let (reach, room) = (hi.x.max(-lo.x) * 2.0 * built.scale, asked.w + units(4.0));
        if reach > room { built.scale *= room / reach; }
    }
    let mut taking = Taking { mirrored: built.mirrored, ..Taking::front().scaled(built.scale) };
    // Its front stands where the piece's front is.
    taking.shift[2] = units(deep) * 0.5 / built.scale - built.front;
    let half = wide * 0.5;
    if h.joined[0] { taking.within[0] = -half; }
    if h.joined[1] { taking.within[1] = half; }
    let mut out = Mesh::default();
    let boards = [0.23, 0.16, 0.10, 1.0];
    let dark = [0.012, 0.011, 0.012, 0.0];
    let tint = |c: [f32; 4]| match h.state {
        State::Empty if c[3] == marks::GLASS => boards,
        State::Broken if c[3] == marks::GLASS => dark,
        // What nobody looks after greys.
        State::Empty | State::Broken => { let g = (c[0] * 0.3 + c[1] * 0.55 + c[2] * 0.15) * 0.92; [c[0] * 0.72 + g * 0.28, c[1] * 0.72 + g * 0.28, c[2] * 0.72 + g * 0.28, c[3]] }
        _ => c,
    };
    if built.court { taking.add(&built.model.flat, &mut out, tint, |_| true); }
    taking.add(&built.model.solid, &mut out, tint, |_| true);
    if built.court {
        // The trees of a court stand inside its walls, and are part of the house.
        taking.add(&built.model.green.evergreen, &mut out, tint, |_| true);
        taking.add(&built.model.green.leaves, &mut out, |c| [c[0], c[1], c[2], marks::LEAF], |_| true);
    }
    if out.corners.is_empty() { return None; }
    Some(out)
}

fn usual_storeys(style: Style) -> u8 {
    match style {
        Style::Cabin | Style::Sod | Style::Cottage | Style::Bungalow | Style::WhiteLowTile | Style::CourtFlatRoof | Style::RaisedDeepEaves => 1,
        Style::PlainFront | Style::OverShops | Style::Estate | Style::LowFlats | Style::FrontedTerrace => 3,
        Style::Tenement => 4,
        Style::CourtBlock | Style::BalconyFlats | Style::MillFlats => 5,
        Style::SteppedFlats => 6,
        Style::Slab => 10,
        Style::Tower => 16,
        _ => 2,
    }
}

fn draw(a: &Asked) -> Option<Built> {
    match a.house.style {
        Style::Cabin | Style::Sod | Style::Cottage => Some(a.cottage()),
        Style::Farmhouse => Some(a.farmhouse()),
        Style::TimberFrame | Style::PlainFront => Some(a.townhouse(a.house.shop)),
        Style::OverShops if a.year < 1895 && a.storeys <= 4 => Some(a.townhouse(true)),
        Style::OverShops => Some(a.block(false)),
        Style::WeaverCottage => Some(a.weavers()),
        Style::Terrace if a.year >= 1995 => Some(a.housing(Kind::GableRow)),
        Style::Terrace if a.year >= 1960 => Some(a.housing(Kind::GarageRow)),
        Style::Terrace | Style::BayTerrace => Some(a.terrace()),
        Style::Villa => Some(a.villa()),
        Style::CourtBlock => Some(a.block(true)),
        Style::Pair => Some(a.pair()),
        Style::Detached => Some(a.detached()),
        Style::Bungalow if a.year < 1944 => Some(a.housing(Kind::VerandaBungalow)),
        Style::Bungalow if a.year < 1957 && a.turn % 3 == 0 => Some(a.housing(Kind::PanelBungalow)),
        Style::Bungalow => Some(a.detached()),
        // A whole row of cottages was drawn in one. One house of a row is a house of a terrace.
        Style::Estate if a.year < 1945 && a.w >= units(16.5) => Some(a.housing(Kind::CottageRow)),
        Style::Estate => Some(a.terrace()),
        Style::LowFlats if a.year >= 1966 || (a.year >= 1953 && a.turn % 2 == 0) => Some(a.housing(Kind::DeckFlats)),
        Style::LowFlats => Some(a.low_flats()),
        Style::Slab => Some(a.slab()),
        Style::Tower => Some(a.tower()),
        Style::BalconyFlats => Some(a.housing(Kind::BalconyFlats)),
        Style::SteppedFlats => Some(a.housing(Kind::SteppedFlats)),
        Style::MillFlats => Some(a.mill()),
        Style::FrontedTerrace => Some(a.housing(Kind::FrontedTerrace)),
        Style::BackToBacks => Some(a.housing(Kind::Court)),
        Style::Tenement => Some(a.housing(Kind::Tenement)),
        Style::SteepNorth => Some(a.steep_north()),
        Style::WhiteLowTile => Some(a.white_low_tile()),
        Style::CourtFlatRoof => Some(a.court_flat_roof()),
        Style::RaisedDeepEaves => Some(a.raised_deep_eaves()),
    }
}

impl Asked<'_> {
    pub(crate) fn joined(&self) -> bool { self.house.joined[0] || self.house.joined[1] }
    /// Who stands close on its left and its right as one looks at it. The kit's x runs the other way.
    fn neighbours(&self) -> (bool, bool) { (self.house.joined[1], self.house.joined[0]) }
    pub(crate) fn r(&self, n: i32) -> f32 { self.seed.pick(n) }
    /// How deep a house is that is so wide: what the old one was, but never more than its ground.
    pub(crate) fn depth(&self, times: f32, least: f32) -> f32 { (self.w * times).max(units(least)).min(self.d) }
    fn era(&self) -> Era {
        // Thatch hangs too low for the hood that a later door has.
        if self.house.roof == Ink::Thatch && self.year < 1800 { return Era::Old; }
        // What stood on the first day was not all built by one generation.
        if self.year < 1760 && self.turn % 3 == 0 { Era::Old } else { Era::of(self.year) }
    }

    /// The rule by which the old generator made a house a little narrower than its plot is turned
    /// round: the plot is what gives this house.
    fn cottage(&self) -> Built {
        let style = self.house.style;
        let hut = matches!(style, Style::Cabin | Style::Sod);
        let pw = self.w / 0.87;
        let d = self.depth(0.78, 3.0);
        let pd = d / (0.74 + 0.12 * self.seed.u);
        let c = Cottage {
            era: if hut { Era::Old } else { self.era() },
            upland: self.dress.upland,
            neighbours: self.neighbours(),
            // A hut is as simple as it can be, and has no manners of its street.
            street: if hut { crate::old::houses::Street { family: None, ..self.dress.street } } else { self.dress.street },
            detail: self.level,
            ..Cottage::new(pw, pd, self.storeys.clamp(1, 3), self.dress.roof, self.seed)
        };
        let mut m = Model::default();
        cottage(&mut m.solid, &mut m.smoke, &mut m.green, &site(), &c, &self.dress.palette);
        Built::new(m, pd * 0.5 - 0.0035)
    }

    fn farmhouse(&self) -> Built {
        let f = Farmhouse { storeys: self.storeys.clamp(1, 2), upland: self.dress.upland, thatch: self.house.roof == Ink::Thatch, wing: self.turn % 2 == 0, detail: self.level, seed: self.seed };
        let mut m = Model::default();
        farmhouse(&mut m.solid, &mut m.smoke, &site(), &f, &self.dress.palette);
        let front = crate::old::houses::FARMHOUSE.1 * 0.5 + if f.wing { 0.011 } else { 0.0046 };
        Built { scale: self.stretch(crate::old::houses::FARMHOUSE.0), ..Built::new(m, front) }
    }

    /// What was drawn at one size only grows a little toward the ground it is given, so far that a
    /// door still looks like the door next to it.
    fn stretch(&self, drawn: f32) -> f32 { (self.w / drawn).clamp(0.8, 1.18) }

    fn townhouse(&self, shop: bool) -> Built {
        let pw = self.w / 0.99;
        let d = self.depth(0.6, 3.6);
        let pd = d / (0.74 + 0.1 * self.seed.u);
        let t = Townhouse {
            era: if self.house.style == Style::TimberFrame { Era::Old } else { self.era().max(Era::Georgian) },
            upland: self.dress.upland,
            shop,
            neighbours: self.neighbours(),
            street: self.dress.street,
            detail: self.level,
            ..Townhouse::new(pw, pd, self.storeys.clamp(2, 4), self.dress.roof, self.seed)
        };
        let mut m = Model::default();
        townhouse(&mut m.solid, &mut m.smoke, &site(), &t, &self.dress.palette);
        Built::new(m, pd * 0.5 - 0.001)
    }

    /// The loom stood on the top floor behind one long window under the eaves. It came with the
    /// works, whose weavers lived so.
    fn weavers(&self) -> Built {
        use crate::old::works::kit::Ctx;
        use crate::old::works::{State as Doing, Works, trades};
        let p = &self.dress.palette;
        let wall = match self.house.wall {
            Ink::GreyStone | Ink::PaleStone => p.stone.upland_farm[0],
            Ink::RedBrick | Ink::YellowBrick | Ink::DarkBrick => p.brick.red,
            _ => p.walls.limewash,
        };
        let roof = match self.house.roof { Ink::RedTile => p.roofs.tile_red, _ if self.year < 1800 => p.roofs.stone_slate, _ => p.slate.works };
        let d = self.depth(0.95, 5.0);
        let mut m = Model::default();
        let here = site();
        let w = Works { size: 1.0, founded: self.year, state: Doing::Working, water: false, rail: false, detail: self.level, seed: self.seed };
        let mut c = Ctx::part(&mut m.solid, &mut m.smoke, &mut m.flat, &here, &w, p, self.w * 0.5, d * 0.5, 0.0);
        trades::cottages(&mut c, 0.0, 0.0, 1, self.w, d, usize::from(self.storeys.clamp(2, 3)), false, false, *wall, *roof);
        c.finish();
        Built::new(m, d * 0.5)
    }

    /// One house of a row, or a stretch of the row where the piece is long. Its neighbours were
    /// built with it, so its colours are the row's and only its doors are its own.
    fn terrace(&self) -> Built {
        let houses = (self.w * METRE / 6.2).round().max(1.0) as usize;
        let d = self.depth(if houses > 1 { 0.6 / houses as f32 } else { 0.6 }, 3.3);
        let depth = d / 0.68;
        let late = self.house.style == Style::BayTerrace;
        let t = Terrace {
            era: if late { Era::Late } else if self.year < 1800 { Era::Georgian } else { Era::Brick },
            upland: self.dress.upland,
            street: self.dress.street,
            detail: self.level,
            ..Terrace::new(houses, self.w, depth, self.storeys.clamp(2, 4), self.dress.roof, self.seed)
        };
        let mut m = Model::default();
        terrace(&mut m.solid, &mut m.smoke, &site(), &t, &self.dress.palette);
        // The doors of neighbours stand in pairs.
        let mirrored = self.joined() && self.turn % 2 == 1;
        if self.joined() {
            // Each wall two houses share has one stack and not two: the right-hand house has it.
            let h = STOREY * f32::from(self.storeys.clamp(2, 4));
            let low = h + d * self.dress.roof.rebuilt().cover.lie().rise * 0.5 - 1.0e-4;
            let side = if mirrored { 1.0 } else { -1.0 };
            // All of it: its shaft reaches in so far from the wall, and its head a little further.
            let edge = self.w * 0.5 - 0.0089;
            drop_where(&mut m.solid, |p| p.iter().all(|v| v[1] >= low && v[0] * side > edge));
        }
        Built { mirrored, ..Built::new(m, depth * 0.5 - 0.002) }
    }

    fn villa(&self) -> Built {
        // It has three bays however wide it is, so it is no wider than three bays want.
        let w = self.w.min(units(8.6));
        let pw = w / 0.86;
        let pd = self.depth(0.72, 4.5).min(units(6.2)) / 0.68;
        let v = Villa { era: self.era().max(Era::Brick), upland: self.dress.upland, street: self.dress.street, detail: self.level, ..Villa::new(pw, pd, self.dress.roof, self.seed) };
        let mut m = Model::default();
        villa(&mut m.solid, &mut m.smoke, &mut m.green, &site(), &v, &self.dress.palette);
        Built { scale: self.stretch(w), ..Built::new(m, pd * 0.5 - 0.0052) }
    }

    /// Flats over shops in one deep range, or a whole block round its court.
    fn block(&self, court: bool) -> Built {
        let deep = if court { self.d } else { self.d.min(blocks::RANGE_DEPTH) };
        let b = blocks::Block {
            shops: [self.house.shop || !court, false, false, false],
            neighbours: self.neighbours(),
            detail: self.level,
            ..blocks::Block::new(self.w, deep, self.storeys.clamp(3, 9), blocks::Age::of(self.year.max(1895)), self.seed)
        };
        let mut m = Model::default();
        blocks::block(&mut m.solid, &mut m.flat, &mut m.green, &site(), &b, &self.dress.palette);
        Built { court, ..Built::new(m, deep * 0.5) }
    }

    fn pair(&self) -> Built {
        let s = semis::Semis { built: self.year.max(1919), garage: self.year >= 1958 && self.r(77) < 0.5, detail: self.level, seed: self.seed };
        let mut m = Model::default();
        semis::semis(&mut m.solid, &mut m.green, &site(), &s, &self.dress.palette);
        Built { scale: self.stretch(0.071), ..Built::new(m, 0.013 + 0.0042) }
    }

    fn detached(&self) -> Built {
        let bungalow = self.house.style == Style::Bungalow;
        let built = if bungalow { self.year.clamp(1946, 1975) } else if self.year < 1961 { self.year.clamp(1919, 1945) } else { self.year.max(1976) };
        let (pw, pd) = detached::SUBURB_PLOT;
        // The drive beside the house is ground, and the garage on it is not.
        let taken = if bungalow { pw - 0.007 } else { pw - 0.008 };
        let t = detached::Detached { plot_w: pw, plot_d: pd, built, cars: 0, detail: self.level, seed: self.seed };
        let mut m = Model::default();
        detached::detached(&mut m, &site(), &t, &self.dress.palette);
        Built { scale: self.stretch(taken), ..Built::new(m, pd * 0.5 - 0.016) }
    }

    fn low_flats(&self) -> Built {
        let f = flats::LowFlats { bays: ((self.w / (BAY * 1.04)).round() as usize).max(4), storeys: self.storeys.clamp(2, 5), detail: self.level, seed: self.seed };
        let mut m = Model::default();
        flats::low_flats(&mut m.solid, &site(), &f, &self.dress.palette);
        Built::new(m, flats::LOW_FLATS_DEPTH * 0.5)
    }

    fn slab(&self) -> Built {
        let b = flats::Slab { bays: ((self.w / BAY).round() as usize).max(8), storeys: self.storeys.clamp(5, 16), detail: self.level, seed: self.seed };
        let mut m = Model::default();
        flats::slab(&mut m.solid, &site(), &b, &self.dress.palette);
        Built::new(m, flats::SLAB_DEPTH * 0.5)
    }

    fn tower(&self) -> Built {
        let mut m = Model::default();
        let storeys = self.storeys.clamp(8, 40);
        if self.year < 1986 {
            flats::point_block(&mut m.solid, &site(), &flats::PointBlock { storeys, detail: self.level, seed: self.seed }, &self.dress.palette);
            return Built { scale: self.stretch(flats::POINT_SIDE), ..Built::new(m, self.w * 0.5 / self.stretch(flats::POINT_SIDE)) };
        }
        let side = self.w.min(self.d);
        let t = towers::Tower { w: side + 2.0 * (towers::MARGIN + 0.004), d: side + 2.0 * (towers::MARGIN + 0.006), storeys, built: self.year, detail: self.level, seed: self.seed };
        towers::flats(&mut m, &site(), &t, &self.dress.palette);
        Built::new(m, side * 0.5)
    }

    fn mill(&self) -> Built {
        let f = mill::MillFlats { bays: ((self.w / (BAY * 1.1)).round() as usize).max(6), storeys: self.storeys.clamp(3, 6), turned: Some(1995), closed: false, detail: self.level, seed: self.seed };
        let mut m = Model::default();
        mill::mill_flats(&mut m.solid, &mut m.flat, &mut m.green, &site(), &f, &self.dress.palette);
        Built::new(m, mill::MILL_DEPTH * 0.5)
    }

    /// The kinds that stand between the others. Each keeps the depth it was drawn with.
    fn housing(&self, kind: Kind) -> Built {
        let line = housing::line(kind);
        // How far the front of its walls is from the edge of the plot it is drawn on, how much of
        // the plot's width it leaves at both sides together, and how narrow it may be.
        let (from_edge, sides, least) = match kind {
            Kind::CottageRow => (0.0165, 0.012, 0.13),
            Kind::VerandaBungalow => (0.0097, 0.014, 0.05),
            Kind::PanelBungalow => (0.0095, 0.01, 0.04),
            Kind::DeckFlats => (0.0023, 0.002, 0.1),
            Kind::GarageRow => (0.0095, 0.0016, 0.0245),
            Kind::GableRow => (0.0052, 0.0016, 0.0245),
            Kind::BalconyFlats => (0.0062 - 0.004, 0.003, 0.06),
            Kind::SteppedFlats => (0.001, 0.003, 0.06),
            Kind::FrontedTerrace => (0.0011, 0.002, 0.14),
            Kind::Court => (0.001, 0.0016, 0.069),
            Kind::Tenement => (0.0, 0.001, 0.05),
        };
        let wide = (self.w + sides).max(least);
        let h = Housing {
            ground: (wide, line.ground.1),
            storeys: self.storeys.clamp(line.storeys.0, line.storeys.1),
            shops: self.house.shop,
            upland: self.dress.upland,
            panels: self.year >= 2010,
            roof: self.dress.roof,
            street: self.dress.street,
            detail: self.level,
            ..Housing::new(kind, self.storeys, self.year.clamp(line.years.0, line.years.1), self.seed)
        };
        let mut m = Model::default();
        housing::housing(&mut m, &site(), &h, &self.dress.palette);
        Built { mirrored: self.joined() && self.turn % 2 == 1, ..Built::new(m, line.ground.1 * 0.5 - from_edge) }
    }
}

/// Takes the triangles away that all lie where somebody says.
pub(crate) fn drop_where(b: &mut crate::old::MeshBuf, gone: impl Fn(&[[f32; 3]; 3]) -> bool) {
    let mut left = Vec::with_capacity(b.idx.len());
    for t in b.idx.chunks_exact(3) {
        if !gone(&[b.pos[t[0] as usize], b.pos[t[1] as usize], b.pos[t[2] as usize]]) { left.extend_from_slice(t); }
    }
    b.idx = left;
}

#[cfg(test)]
mod tests {
    use crate::Drawn;
    use kit::{Detail, House, Ink, Kit, Piece, PieceWhat, State, Style};

    /// The neighbour has the stack on the wall they share, all of it: once its head was left hanging over the roof.
    #[test]
    fn a_shared_stack_goes_whole() {
        for (style, storeys, turn) in [(Style::Terrace, 2, 0), (Style::Terrace, 3, 1), (Style::BayTerrace, 2, 0)] {
            let what = PieceWhat::House(House { style, decade: 185, wide: 60, deep: 70, storeys, wall: Ink::RedBrick, roof: Ink::Slate, joined: [true; 2], shop: false, state: State::InUse });
            let mesh = Drawn.make(&Piece { what, turn }, Detail::Near);
            let top = mesh.corners.iter().map(|c| mesh.points[*c as usize][1]).fold(0.0, f32::max);
            // The pots stand on the head, and the head a little over the ridge.
            let high: Vec<f32> = mesh.corners.iter().map(|c| mesh.points[*c as usize]).filter(|p| p[1] > top - 0.6).map(|p| p[0]).collect();
            assert!(!high.is_empty() && (high.iter().all(|x| *x > 0.0) || high.iter().all(|x| *x < 0.0)), "{style:?} of {storeys} storeys");
        }
    }
}
