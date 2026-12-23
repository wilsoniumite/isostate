use crate::old::colour::{pick, shade};
use crate::old::hash::Seed;
use crate::old::houses::cottage::back_door;
use crate::old::kit::{Detail, End, Era, Kit, Open, Opening, Range, RoofSpec, Side, Wall, FOOT};
use crate::old::houses::roof::Roof;
use crate::old::houses::{door, door_at, hearth_smoke, timber_frame, timber_hint, window, window_at, Fabric, Street, BACK_ROOM};
use crate::old::mesh::MeshBuf;
use crate::old::palette::Palette;
use crate::old::kit::STOREY;
use crate::old::site::Site;

/// A house in a continuous frontage.
#[derive(Clone, Copy, Debug)]
pub struct Townhouse {
    pub plot_width: f32,
    pub plot_depth: f32,
    /// two to four
    pub storeys: u8,
    /// what its plot's house was roofed with, and how weathered that is now
    /// (a townhouse is a rebuilding, so it is never thatched)
    pub roof: Roof,
    /// when it was built, in the steps its style takes
    pub era: Era,
    /// it stands in the hills: stone
    pub upland: bool,
    /// its ground floor is a shop
    pub shop: bool,
    /// a house stands against it on its left (as seen from the street) and on its right
    pub neighbours: (bool, bool),
    /// the family its street's walls and tiles run in (a townhouse stands
    /// hard on its street, whatever the street's building line)
    pub street: Street,
    /// it was given a new front in this age. Where that is a later age
    /// than its own, the front is the later age's (brick or stucco, sashes,
    /// a parapet with a coping) and the old house shows behind it: its
    /// sides, its back and its roof. None for a house as it was built
    pub fronted: Option<Era>,
    /// how much of it to draw
    pub detail: Detail,
    pub seed: Seed,
}

impl Townhouse {
    /// A townhouse of the middle years in the lowland, no shop, no neighbours, told nothing of its street, drawn in full.
    pub fn new(plot_width: f32, plot_depth: f32, storeys: u8, roof: Roof, seed: Seed) -> Townhouse {
        Townhouse { plot_width, plot_depth, storeys, roof, era: Era::Georgian, upland: false, shop: false, neighbours: (false, false), street: Street::ALONE, fronted: None, detail: Detail::Near, seed }
    }
}

/// In a street of a family a townhouse on a plot narrower than this has two
/// bays: the narrow fronts of a town's back lanes, where the towns lay
/// plots of 0.046. On a wider plot, and for a house told nothing of its
/// street, two bays or three is the house's own choice.
pub const NARROW_FRONT: f32 = 0.047;

/// A townhouse has two storeys, and a third once its ground is dense enough.
pub fn storeys(density: f32, seed: Seed) -> u8 {
    2 + (density >= 0.62 + 0.35 * seed.u) as u8
}

/// How the roof of a townhouse is shaped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Form {
    /// the ridge along the street, the eaves over the front
    Eaves,
    /// the gable to the street, as the oldest houses stand
    FrontGable,
    /// the front wall carried up to hide a low roof
    Parapet,
    /// two ridges over a deep house, a valley between
    Double,
    /// a later front with its parapet, and the old house's roof behind it
    Fronted,
}

/// A townhouse: the full width of its plot, hard on the street, two to four
/// storeys, its own colour and roof, so a high street reads as a row of
/// separate houses. The oldest are timber-framed and jettied, many with
/// their gables to the street; those of the eighteenth century have sashes
/// in two or three bays, a hood or a fanlight over the door, and some a
/// parapet; the tallest may have two roofs side by side. Its stacks stand on
/// the party walls. Half have a wing behind, and every one a walled yard.
/// Where the town is busy its ground floor is a shop.
///
/// From far off it is its walls and its roof. At the distance the game is
/// played from it has its openings, its stacks, its dormers and its wing.
/// Close to, the windows sit in the wall, the shop has its board and
/// perhaps an awning, and the yard has its wall and its privy.
pub fn townhouse(solid: &mut MeshBuf, smoke: &mut MeshBuf, site: &Site, t: &Townhouse, pal: &Palette) {
    let Seed { u, v } = t.seed;
    let r = |n: i32| t.seed.pick(n);
    let mut k = Kit::new(solid, site, pal, t.detail, 0.0);
    let (pw, pd) = (t.plot_width, t.plot_depth);
    let (w, d) = (pw * 0.99, pd * (0.74 + 0.1 * u));
    let (hw, zf) = (w * 0.5, pd * 0.5 - 0.001);
    let zb = zf - d;
    let n = t.storeys.clamp(2, 4) as usize;
    let h = STOREY * n as f32;
    let fabric = Fabric::of(pal, t.era, t.upland, 0.25, 0.6, t.seed, &t.street);
    let wall = fabric.wall;
    // a later front: of brick more often than not, or else of stucco, which is never the old wall's wash
    let later = t.fronted.filter(|e| *e > t.era);
    let face = match later {
        Some(e) => {
            let f = Fabric::of(pal, e, t.upland, 0.45, 0.75, t.seed, &t.street);
            if (f.brick || t.upland) && f.wall.col != wall.col {
                f.wall
            } else {
                Wall { col: if wall.col == *pal.walls.cream { *pal.walls.limewash } else { *pal.walls.cream }, plinth: Some(*pal.stone.sill), ..wall }
            }
        }
        None => wall,
    };
    let colour = t.roof.rebuilt().colour_in(pal, t.seed, &t.street);
    let lie = t.roof.rebuilt().cover.lie();
    let body = Range::rect(-hw, hw, zb, zf);
    let y0 = -k.drop(&body);
    let form = if later.is_some() {
        Form::Fronted
    } else if t.era == Era::Old && r(3) < 0.55 {
        Form::FrontGable
    } else if t.era >= Era::Georgian && r(4) < if n >= 3 { 0.55 } else { 0.18 } {
        Form::Parapet
    } else if n >= 3 && r(5) < 0.4 {
        Form::Double
    } else {
        Form::Eaves
    };
    let jetty = fabric.timber && later.is_none() && !k.far();
    const JETTY: f32 = 0.0026;

    // the wing behind, a storey lower, on one side
    let wing = r(12) < 0.55 && !k.far();
    let (wing_w, wing_d, wing_left) = (w * 0.46, 0.012, r(13) < 0.5);
    let (wx0, wx1) = if wing_left { (-hw, -hw + wing_w) } else { (hw - wing_w, hw) };
    let behind_wing = |x: f32| wing && x > wx0 && x < wx1;

    // openings by rule: two or three bays, a window in each on every floor, the door in an end bay
    // (in a street of a family the plot's width has its say: the narrow plots of the back
    // lanes take two bays)
    let told = t.street.family.is_some();
    let bays = if told && pw < NARROW_FRONT { 2 } else if r(8) < 0.55 { 3 } else { 2 };
    let door_bay = if r(9) < 0.5 { 0 } else { bays - 1 };
    let glazing = window(t.era);
    // the front's windows and its door are the later age's where it has a later front
    let (front_era, front_glazing) = (later.unwrap_or(t.era), later.map_or(glazing, window));
    let ww = if bays == 3 { 0.0056 } else { 0.0066 };
    let mut front = Vec::new();
    let mut back = Vec::new();
    if !k.far() {
        if t.shop {
            let paints = [*pal.walls.shop_front, pick(&pal.roofs.awnings, r(10)), pick(&pal.walls.door_paints, r(10))];
            let paint = paints[(r(20) * 3.0) as usize % 3];
            let awning = (r(11) < 0.4).then(|| pick(&pal.roofs.awnings, r(21)));
            front.push(Opening { u: w * 0.5, y: FOOT, w: w * 0.8, h: 0.0136, kind: Open::Shop { paint, awning } });
        }
        for b in 0..bays {
            let at = w * (b as f32 + 0.5) / bays as f32;
            if !t.shop {
                if b == door_bay {
                    front.push(door_at(at, door(pal, front_era, t.seed)));
                } else {
                    front.push(window_at(at, 0, 0.0082, ww, if front_era == Era::Old { 0.0074 } else { 0.0092 }, front_glazing));
                }
            }
            let x = hw - at;
            for s in 1..n {
                // the first floor is the tallest, the top one the lowest, as the eighteenth century had it
                let tall = |era: Era| if era == Era::Old { 0.0074 } else if s == n - 1 && n >= 3 { 0.0078 } else { 0.0098 };
                front.push(window_at(at, s, 0.0068, ww, tall(front_era), front_glazing));
                if !(behind_wing(x) && s < n - 1) {
                    back.push(window_at(at, s, 0.0068, ww, tall(t.era).min(0.0086), glazing));
                }
            }
            if !behind_wing(x) {
                if b == door_bay {
                    back.push(door_at(at, back_door(pal)));
                } else {
                    back.push(window_at(at, 0, 0.0085, ww, 0.0082, glazing));
                }
            }
        }
    }
    let sides = (Side::PLAIN, Side::PLAIN);
    if jetty {
        let ground = Range::rect(-hw, hw, zb, zf - JETTY);
        let (lower, upper): (Vec<Opening>, Vec<Opening>) = front.iter().partition(|o| o.y < STOREY);
        k.walls(&ground, y0, STOREY, &wall, [Side::with(&lower), sides.0, Side::NONE, sides.1], true, false);
        k.walls(&body, STOREY, h, &wall, [Side::with(&upper), sides.0, Side::NONE, sides.1], false, true);
        k.walls(&body, y0, h, &wall, [Side::NONE, Side::NONE, Side::with(&back), Side::NONE], true, true);
        if k.near() {
            k.strip(&body, 0, 0.0, w, STOREY - 0.0014, STOREY + 0.0008, 0.0008, *pal.timber.house_frame);
        }
    } else if later.is_some() {
        // the later front before the old house
        k.walls(&body, y0, h, &face, [Side::with(&front), Side::NONE, Side::NONE, Side::NONE], true, false);
        k.walls(&body, y0, h, &wall, [Side::NONE, sides.0, Side::with(&back), sides.1], true, true);
    } else {
        k.walls(&body, y0, h, &wall, [Side::with(&front), sides.0, Side::with(&back), sides.1], true, form != Form::Parapet);
    }
    if fabric.timber {
        let posts: Vec<f32> = (1..bays).map(|b| w * b as f32 / bays as f32).collect();
        if jetty {
            timber_frame(&mut k, &Range::rect(-hw, hw, zb, zf - JETTY), 0, FOOT, STOREY - 0.0014, &posts);
        }
        if later.is_none() {
            timber_frame(&mut k, &body, 0, STOREY + 0.0008, h, &posts);
            if told {
                // from the play distance, a hint of it on the front
                timber_hint(&mut k, &body, 0, FOOT, h, &posts);
            }
        }
        timber_frame(&mut k, &body, 2, FOOT, h, &posts);
    }

    // the roof, and where a stack stands on a party wall
    let verge = |near: bool| if near { 0.0008 } else { lie.verge };
    let (vr, vl) = (verge(t.neighbours.1), verge(t.neighbours.0));
    let zm = (zf + zb) * 0.5;
    let (stack_z, stack_from, stack_top);
    match form {
        Form::FrontGable => {
            // the ridge from back to front: a gable to the street
            let rise = w * 0.4;
            let rg = Range { cx: 0.0, cz: zm, len: d, dep: w, turn: 3 };
            k.roof(&rg, &RoofSpec { h, rise, eaves: 0.0008, verge: 0.0026, ends: [End::Gable, End::Gable], col: colour, gable: wall.col, thick: lie.thick });
            if !k.far() {
                // a window to the garret
                let g = *pal.glass.window;
                if k.near() {
                    k.strip(&body, 0, hw - 0.0036, hw + 0.0036, h + rise * 0.14, h + rise * 0.14 + 0.0078, 0.0006, wall.frame);
                }
                k.strip(&body, 0, hw - 0.003, hw + 0.003, h + rise * 0.14 + 0.0006, h + rise * 0.14 + 0.0072, 0.0012, g);
                if fabric.timber {
                    let oak = *pal.timber.house_frame;
                    if k.near() {
                        k.strip(&body, 0, 0.0012, w - 0.0012, h - 0.0008, h + 0.0008, 0.0007, oak);
                    }
                }
            }
            (stack_z, stack_from, stack_top) = (zm, h - 0.002, h + rise * 0.55 + 0.007);
        }
        Form::Parapet => {
            // the front wall goes on up, with a coping, and the roof is low behind it
            let (thick, up) = (0.0018, 0.0046);
            if !k.far() {
                k.boxy(-hw, hw, zf - thick, zf, h, h + up, wall.col, Some(wall.sill));
                if k.near() {
                    k.strip(&body, 0, 0.0, w, h - 0.0012, h, 0.0007, wall.sill);
                }
            }
            let rg = Range::rect(-hw, hw, zb, zf - thick);
            let rise = rg.dep * 0.34;
            k.roof(&rg, &RoofSpec { h, rise, eaves: 0.0012, verge: vr.min(vl), ends: [End::Gable, End::Gable], col: colour, gable: wall.col, thick: lie.thick });
            (stack_z, stack_from, stack_top) = (rg.cz, h + rise * 0.5, h + rise + 0.007);
        }
        Form::Fronted => {
            // the later front goes on up past the eaves, with a coping, and the old
            // house's roof stands behind it at the pitch it always had
            let (thick, up) = (0.0018, 0.0046);
            if !k.far() {
                k.boxy(-hw, hw, zf - thick, zf, h, h + up, face.col, Some(face.sill));
                if k.near() {
                    k.strip(&body, 0, 0.0, w, h - 0.0012, h, 0.0007, face.sill);
                }
            }
            let rg = Range::rect(-hw, hw, zb, zf - thick);
            let rise = rg.dep * (0.42 + 0.16 * u);
            k.roof(&rg, &RoofSpec { h, rise, eaves: 0.0012, verge: vr.min(vl), ends: [End::Gable, End::Gable], col: colour, gable: wall.col, thick: lie.thick });
            (stack_z, stack_from, stack_top) = (rg.cz, h + rise * 0.55, h + rise + 0.006);
        }
        Form::Double => {
            let rise = d * 0.5 * 0.56;
            for rg in [Range::rect(-hw, hw, zm, zf), Range::rect(-hw, hw, zb, zm)] {
                k.roof(&rg, &RoofSpec { h, rise, eaves: lie.eaves * 0.8, verge: vr.min(vl), ends: [End::Gable, End::Gable], col: colour, gable: wall.col, thick: lie.thick });
            }
            (stack_z, stack_from, stack_top) = (zm, h, h + rise + 0.006);
        }
        Form::Eaves => {
            let rise = d * (0.42 + 0.16 * u);
            // an end with no house against it may be hipped
            let end = |near: bool, pickn: i32| if !near && t.era >= Era::Georgian && r(pickn) < 0.4 { End::Hip } else { End::Gable };
            let ends = [end(t.neighbours.1, 6), end(t.neighbours.0, 22)];
            let spec = RoofSpec { h, rise, eaves: lie.eaves, verge: vr.min(vl), ends, col: colour, gable: wall.col, thick: lie.thick };
            k.roof(&body, &spec);
            if r(7) < 0.3 && n <= 3 {
                // rooms in the roof
                for b in 0..bays {
                    if bays == 3 && b == 1 {
                        continue;
                    }
                    k.dormer(&body, &spec, -hw + w * (b as f32 + 0.5) / bays as f32, 0.0062, 1.0, 0.2, &wall);
                }
            } else if t.era == Era::Late && r(7) < 0.55 {
                k.gablet(&body, &spec, -hw + w * (door_bay as f32 + 0.5) / bays as f32, w / bays as f32 * 0.9, 1.0, &wall, true);
            }
            let hip = ends[0] == End::Hip;
            (stack_z, stack_from, stack_top) = (zm, h + rise * if hip { 0.2 } else { 0.55 }, h + rise + 0.006);
        }
    }

    if wing {
        let rg = Range::rect(wx0, wx1, zb - wing_d, zb);
        let wn = (n - 1).max(1);
        let wh = STOREY * wn as f32;
        // the side that looks into the yard runs into the angle of the house
        let (right, left) = if wing_left { (Side::PLAIN.dark(true, false), Side::PLAIN) } else { (Side::PLAIN, Side::PLAIN.dark(false, true)) };
        let mut ops = vec![door_at(wing_w * 0.3, back_door(pal))];
        for s in 0..wn {
            ops.push(window_at(wing_w * 0.68, s, 0.0082, 0.005, 0.008, glazing));
        }
        k.walls(&rg, -k.drop(&rg), wh, &wall, [Side::NONE, right, Side::with(&ops), left], true, true);
        let roof = Range::rect_across(wx0, wx1, zb - wing_d, zb);
        k.roof(&roof, &RoofSpec { h: wh, rise: wing_w * 0.5 * 0.62, eaves: 0.0018, verge: 0.0016, ends: [End::Gable, End::Party], col: colour, gable: wall.col, thick: lie.thick });
    }

    if !k.far() {
        // stacks on the party walls: on the right, and on the wider houses on the left too
        let (sw, sd) = (0.0056, 0.0068);
        let pots = 2 + (r(14) > 0.5) as usize;
        let top = k.stack(hw - 0.0042, stack_z, sw, sd, stack_from, stack_top, fabric.stack, pots);
        if bays == 3 && r(15) < 0.6 {
            k.stack(-hw + 0.0042, stack_z + (r(23) - 0.5) * 0.004, sw, sd, stack_from, stack_top, fabric.stack, 2);
        }
        if r(16) < 0.16 {
            hearth_smoke(smoke, top, t.seed, pal);
        }
        if t.street.told.is_some() {
            return;
        }
        // the yard behind: flagged, walled at the back and down the left, a privy in a corner
        let rear = -pd * 0.5 - BACK_ROOM + 0.001;
        k.patch(-hw, hw, rear, zb, 0.0034, *pal.ground.back_yard);
        if k.near() {
            k.low_wall((-hw + 0.0008, rear), (hw, rear), 0.006, 0.0014, fabric.yard_wall);
            k.low_wall((-hw + 0.0008, rear), (-hw + 0.0008, zb - if wing && wing_left { wing_d } else { 0.0 }), 0.006, 0.0014, fabric.yard_wall);
            let (px0, px1, fall) = if wing_left { (hw - 0.0068, hw - 0.0012, -1.0) } else { (-hw + 0.002, -hw + 0.0076, 1.0) };
            k.shed(px0, px1, rear + 0.001, rear + 0.0068, 0.008, fall, shade(fabric.yard_wall, 1.08), colour, true);
            if !behind_wing(px0) && v < 0.5 {
                k.butt(if wing_left { hw - 0.003 } else { -hw + 0.003 }, zb - 0.0024);
            }
        }
    }
}
