//! Templates of things that stand: members (columns, piers, ties, cables, beams,
//! arches), structures built of them (bridges, viaducts, towers, buildings), the
//! earthworks and waterworks ways are made of (embankments, cuttings, tunnels,
//! locks), and the card that prices a way's physical quantities from them.
//!
//! Every quantity is a formula of a material's properties and the world's
//! constants (gravity, the air's density), so that at Earth's constants it is
//! Earth's number, and every member that carries its own weight takes a share of
//! its own product: the solver finds the walls.
//!
//! Stated choices (round numbers, each with its reason):
//! - A metal column or arch is a box or tube, its second moment of area ten times
//!   a solid square's of the same area; masonry, concrete and timber are solid.
//! - Beams: a rolled or plate I of depth L/20 or L/12 carries A = 2.5 M / (sigma d)
//!   and has I = A d^2 / 5; a truss of depth L/8 or L/5 carries A = 3.45 M /
//!   (sigma d), I = A d^2 / 3.45; a solid timber or concrete beam A = 6 M /
//!   (sigma d), I = A d^2 / 12. Every beam is held to a deflection of span/360
//!   under its load, and a tenth more material for stiffeners and bracing.
//!   Cracked reinforced concrete is half as stiff as its modulus.
//! - A suspension cable sags a tenth of its span; its towers stand a tenth of the
//!   span above the deck and 30 m above the water; its anchorages hold the cable's
//!   pull by friction on rock (a coefficient of 0.6), so their mass is the pull over
//!   0.6 g: gravity cancels.
//! - Masonry and concrete arches stand on timber centring, 2 kg of softwood for each
//!   metre of span, each metre of the arch, each tonne a metre carried, used three
//!   times.

use std::f64::consts::PI;

use crate::capability::Req;
use crate::principles::{build_hours, key, Ctx};

/// Heights of columns and piers, m (1,204 is the tallest viaduct the game's railway drew).
pub const H_GRID: [f64; 20] = [3.0, 5.0, 10.0, 20.0, 30.0, 50.0, 70.0, 100.0, 150.0, 200.0, 300.0, 500.0, 700.0, 1000.0, 1204.0, 1500.0, 2000.0, 3000.0, 5000.0, 10000.0];
pub const L_TIE: [f64; 8] = [10.0, 30.0, 100.0, 300.0, 1000.0, 3000.0, 10000.0, 30000.0];
pub const L_CABLE: [f64; 9] = [30.0, 100.0, 300.0, 1000.0, 1280.0, 2000.0, 3000.0, 5000.0, 10000.0];
pub const L_BEAM: [f64; 13] = [5.0, 6.0, 10.0, 20.0, 30.0, 50.0, 100.0, 200.0, 300.0, 500.0, 1000.0, 1280.0, 2000.0];
pub const R_BEAM: [f64; 4] = [20.0, 12.0, 8.0, 5.0];
pub const L_ARCH: [f64; 12] = [6.0, 10.0, 20.0, 30.0, 50.0, 100.0, 200.0, 300.0, 500.0, 1000.0, 1280.0, 2000.0];
pub const F_ARCH: [f64; 3] = [0.5, 0.25, 0.125];
pub const BRIDGE_SPANS: [f64; 8] = [30.0, 100.0, 300.0, 1000.0, 1280.0, 2000.0, 3000.0, 5000.0];
pub const BRIDGE_KINDS: [&str; 4] = ["beam", "arch", "truss", "suspension"];
pub const STOREYS_MAX: usize = 150;
pub const TOWER_H: [f64; 7] = [10.0, 30.0, 100.0, 300.0, 1000.0, 3000.0, 10000.0];
pub const EARTH_H: [f64; 10] = [1.0, 2.0, 5.0, 10.0, 20.0, 30.0, 50.0, 100.0, 200.0, 500.0];
pub const LOCK_LIFT: [f64; 6] = [2.0, 4.0, 8.0, 15.0, 30.0, 60.0];

fn req(keys: &[&str]) -> Req {
    Req { t_c: 0.0, keys: keys.iter().map(|k| key(k)).collect(), engine: 0.0, ..Req::default() }
}

fn fmt(x: f64) -> String {
    if x == x.round() { format!("{x:.0}") } else { format!("{x}") }
}

/// A timber member's splices (`Mat::splice_shares`, data/timber.toml): the mass of a member `h` m tall over
/// its unspliced timber (the scarfs' overlap and the iron), the timber's share of that mass, and the splices'
/// iron: its material and its share of the mass. (1, 1, None) for a member with no splice.
fn spliced(c: &Ctx, m: &crate::materials::Mat, h: f64) -> (f64, f64, Option<(crate::materials::Mat, f64)>) {
    let (extra, iron_m3) = m.splice_shares(h);
    if extra <= 0.0 {
        return (1.0, 1.0, None);
    }
    let iron = c.p.mat(&crate::materials::timber().splice.iron).cloned();
    let iron_kg = iron.as_ref().map(|i| iron_m3 * i.rho).unwrap_or(0.0);
    let k = 1.0 + extra + iron_kg;
    (k, (1.0 + extra) / k, iron.map(|i| (i, iron_kg / k)))
}

/// The design strength in tension, Pa, of the iron that strengthens timber's splices (0 if the world has none).
fn splice_iron_st(c: &Ctx) -> f64 {
    c.p.mat(&crate::materials::timber().splice.iron).map(|i| i.st()).unwrap_or(0.0)
}

/// A timber row's inputs and hours for `kg` of member (timber and splices' iron): the timber renewed as
/// `Mat::renewals` says, the iron kept up for the century as every other material is.
fn with_splices(m: &crate::materials::Mat, kg: f64, share: f64, iron: &Option<(crate::materials::Mat, f64)>) -> (Vec<(usize, f64)>, (f64, f64)) {
    let wood = kg * share * m.renewals();
    let mut ins = vec![(m.good, wood)];
    let mut hrs = build_hours(m, wood);
    if let Some((i, s)) = iron {
        ins.push((i.good, kg * s));
        let ih = build_hours(i, kg * s);
        hrs = (hrs.0 + ih.0, hrs.1 + ih.1);
    }
    (ins, hrs)
}

/// The materials a member of a kind may be made of.
fn members(c: &Ctx, need: fn(&crate::materials::Mat) -> bool) -> Vec<usize> {
    (0..c.p.mats.len()).filter(|&i| {
        let m = &c.p.mats[i];
        m.is_structural() && need(m)
    }).collect()
}

fn compressive(m: &crate::materials::Mat) -> bool {
    m.sc() > 0.0 && !m.key.starts_with("wire_") && (m.family != "metal" || m.tens >= 100.0)
}
fn tensile(m: &crate::materials::Mat) -> bool {
    m.st() > 0.0 && (m.family != "metal" || m.tens >= 100.0)
}
fn bending(m: &crate::materials::Mat) -> bool {
    m.sb() > 0.0 && !m.key.starts_with("wire_") && (m.family != "metal" || m.tens >= 100.0)
}

pub fn write(c: &mut Ctx) {
    write_columns(c);
    write_ties_and_cables(c);
    write_beams(c);
    write_arches(c);
    write_bridges(c);
    write_viaducts(c);
    write_towers(c);
    write_buildings(c);
    write_explosives(c);
    write_earthworks(c);
    write_locks(c);
}

// ------------------------------------------------------------------------------------------ members

/// Columns and piers: a column of height H, a tonne carried. Prismatic, it must carry itself: its area is
/// P g / sigma (sigma the member's design strength, buckling's ceiling included: see
/// `Mat::sc_member`), so its material a tonne carried is 1000 rho g H / sigma kg, and it takes a = rho g H
/// / sigma of its own product: the wall is the height at which a column's own weight crushes its foot. A
/// pier tapered to carry everywhere just what is above it (constant stress) weighs a tonne x (exp(rho g H
/// / sigma) - 1): no wall, only an exponential. Timber is renewed as `Mat::renewals` says.
pub fn write_columns(c: &mut Ctx) {
    let g = c.g();
    let mats = members(c, compressive);
    for &hgt in H_GRID.iter() {
        let prod = c.product("column", format!("column:{}", fmt(hgt)), format!("a column {} m tall, a tonne carried", fmt(hgt)), vec![("height_m", hgt)]);
        let tap = c.product("pier", format!("pier:{}", fmt(hgt)), format!("a tapered pier {} m tall, a tonne carried", fmt(hgt)), vec![("height_m", hgt)]);
        for &mi in &mats {
            let m = c.p.mats[mi].clone();
            if m.stick().is_some() {
                // timber taller than one stick is spliced: the scarfs and their iron weigh and carry nothing, so
                // the member's mass a tonne carried, and its self-input, grow by k; in compression a splice
                // passes the load by bearing, so no wall comes from it here (docs/designs/matter-card.md)
                let (k, share, iron) = spliced(c, &m, hgt);
                let a = m.rho * g * hgt / m.sc_member() * k;
                let (ins, hrs) = with_splices(&m, 1000.0 * a, share, &iron);
                c.row("column", prod, ins, a, hrs, vec![], Req::default(), Some(mi), None, format!("{} column", m.name));
                let mt = 1000.0 * (a.exp() - 1.0);
                if mt.is_finite() && mt * m.renewals() < 1e12 {
                    let (ins, hrs) = with_splices(&m, mt, share, &iron);
                    c.row("pier", tap, ins, 0.0, hrs, vec![], Req::default(), Some(mi), None, format!("{} tapered pier", m.name));
                }
                continue;
            }
            let a = m.rho * g * hgt / m.sc_member();
            let m0 = 1000.0 * a * m.renewals();
            c.row("column", prod, vec![(m.good, m0)], a, build_hours(&m, m0), vec![], Req::default(), Some(mi), None, format!("{} column", m.name));
            let mt = 1000.0 * (a.exp() - 1.0) * m.renewals();
            if mt.is_finite() && mt < 1e12 {
                c.row("pier", tap, vec![(m.good, mt)], 0.0, build_hours(&m, mt), vec![], Req::default(), Some(mi), None, format!("{} tapered pier", m.name));
            }
        }
    }
}

/// Ties and cables. A vertical tie L long holding a tonne at its foot: a = rho g L / sigma (the
/// breaking length's wall); tapered, a tonne x (exp(a) - 1). A suspension cable of span L sagging L/10
/// carrying a tonne a metre: its greatest pull is 1.35 w g L (the parabola's), its mass a metre
/// 1.026 rho A, and a = that mass over a tonne.
pub fn write_ties_and_cables(c: &mut Ctx) {
    let g = c.g();
    let mats: Vec<usize> = (0..c.p.mats.len()).filter(|&i| {
        let m = &c.p.mats[i];
        matches!(m.family.as_str(), "metal" | "wood" | "fibre" | "plastic") && tensile(m) && m.key != "cast_iron"
    }).collect();
    for &l in L_TIE.iter() {
        let prod = c.product("tie", format!("tie:{}", fmt(l)), format!("a tie {} m long holding a tonne", fmt(l)), vec![("length_m", l)]);
        let tap = c.product("tie", format!("tie_tapered:{}", fmt(l)), format!("a tapered tie {} m long holding a tonne", fmt(l)), vec![("length_m", l)]);
        for &mi in &mats {
            let m = c.p.mats[mi].clone();
            let a = m.rho * g * l / m.st();
            let m0 = 1000.0 * a;
            c.row("tie", prod, vec![(m.good, m0)], a, build_hours(&m, m0), vec![], Req::default(), Some(mi), None, format!("{} tie", m.name));
            let mt = 1000.0 * (a.exp() - 1.0);
            c.row("tie", tap, vec![(m.good, mt)], 0.0, build_hours(&m, mt), vec![], Req::default(), Some(mi), None, format!("{} tapered tie", m.name));
        }
    }
    for &l in L_CABLE.iter() {
        let prod = c.product("cable", format!("cable:{}", fmt(l)), format!("a suspension cable of span {} m, a metre carrying a tonne a metre", fmt(l)), vec![("span_m", l)]);
        for &mi in &mats {
            let m = c.p.mats[mi].clone();
            let t = 1.35 * 1000.0 * g * l;
            let kg = 1.026 * m.rho * t / m.st();
            c.row("cable", prod, vec![(m.good, kg)], kg / 1000.0, build_hours(&m, kg), vec![], Req::default(), Some(mi), None, format!("{} cable", m.name));
        }
    }
}

/// Beams of span L and depth L/r, a metre carrying a tonne a metre (see the module's head for sections).
pub fn write_beams(c: &mut Ctx) {
    let g = c.g();
    let mats = members(c, bending);
    for &l in L_BEAM.iter() {
        for &r in R_BEAM.iter() {
            let prod = c.product("beam", format!("beam:{}:{}", fmt(l), fmt(r)), format!("a beam of span {} m and depth 1/{}, a metre carrying a tonne a metre", fmt(l), fmt(r)),
                vec![("span_m", l), ("ratio", r)]);
            for &mi in &mats {
                let m = c.p.mats[mi].clone();
                let truss = r <= 8.0;
                let (ks, ci) = match (m.family.as_str(), truss) {
                    ("metal", false) => (2.5, 5.0),
                    ("metal", true) => (3.45, 3.45),
                    ("wood", false) => (6.0, 12.0),
                    ("wood", true) => (3.45 * 1.3, 3.45),
                    (_, false) => (6.0, 12.0),
                    (_, true) => continue,
                };
                let e = if m.family == "concrete" { 0.5 * m.e() } else { m.e() };
                let mo = 1000.0 * g * l * l / 8.0;
                let d = l / r;
                let a_s = ks * mo / (m.sb() * d);
                let i_req = 5.0 * 360.0 * 1000.0 * g * l.powi(3) / (384.0 * e);
                let a_st = ci * i_req / (d * d);
                let kg = 1.1 * m.rho * a_s.max(a_st) * m.renewals();
                c.row("beam", prod, vec![(m.good, kg)], kg / 1000.0, build_hours(&m, kg), vec![], Req::default(), Some(mi), None,
                    format!("{} {}", m.name, if truss { "truss" } else { "girder" }));
            }
        }
    }
}

/// Arches of span L and rise f = beta L, a metre carrying a tonne a metre: the thrust at the springing
/// N = w g L^2 / (8 f) x sqrt(1 + (4 f / L)^2), the ring A = N / sigma (the member's design strength,
/// buckling's ceiling included), its length the arc's (pi/2 L for a half-circle, 1.16 and 1.04 L for
/// the flatter), and the centring.
pub fn write_arches(c: &mut Ctx) {
    let g = c.g();
    let mats = members(c, compressive);
    let centring = c.p.mat("softwood").map(|m| m.good);
    for &l in L_ARCH.iter() {
        for &beta in F_ARCH.iter() {
            let prod = c.product("arch", format!("arch:{}:{}", fmt(l), beta), format!("an arch of span {} m rising {} of it, a metre carrying a tonne a metre", fmt(l), beta),
                vec![("span_m", l), ("rise", beta)]);
            let arc = match beta {
                b if b >= 0.5 => PI / 2.0,
                b if b >= 0.25 => 1.16,
                _ => 1.04,
            };
            for &mi in &mats {
                let m = c.p.mats[mi].clone();
                let f = beta * l;
                let n = 1000.0 * g * l * l / (8.0 * f) * (1.0 + (4.0 * f / l).powi(2)).sqrt();
                let kg = m.rho * n / m.sc_member() * arc * m.renewals();
                let mut ins = vec![(m.good, kg)];
                if matches!(m.family.as_str(), "masonry" | "concrete") {
                    if let Some(w) = centring {
                        ins.push((w, 2.0 * l / 3.0));
                    }
                }
                c.row("arch", prod, ins, kg / 1000.0, build_hours(&m, kg), vec![], Req::default(), Some(mi), None, format!("{} arch", m.name));
            }
        }
    }
}

/// The nearest grid value at or above x (the last if none).
pub fn at_or_above(grid: &[f64], x: f64) -> f64 {
    grid.iter().copied().find(|&v| v >= x - 1e-9).unwrap_or(*grid.last().unwrap())
}

// ------------------------------------------------------------------------------------------ structures

/// Bridges of a span and a kind, a metre of bridge carrying the settings' deck load (12.5 t a metre).
pub fn write_bridges(c: &mut Ctx) {
    let w = c.s().deck_t_m;
    // anchorages: a tonne of pull held by friction on rock, of any heavy material
    let anchor = c.product("anchorage", "anchorage".into(), "an anchorage holding a tonne of pull".into(), vec![]);
    let heavy: Vec<usize> = (0..c.p.mats.len()).filter(|&i| matches!(c.p.mats[i].family.as_str(), "masonry" | "concrete")).collect();
    for mi in heavy {
        let m = c.p.mats[mi].clone();
        let kg = 1000.0 / 0.6;
        c.row("anchorage", anchor, vec![(m.good, kg)], 0.0, build_hours(&m, kg), vec![], Req::default(), Some(mi), None, format!("{} anchorage", m.name));
    }
    for &s in BRIDGE_SPANS.iter() {
        for kind in BRIDGE_KINDS {
            let prod = c.product("bridge", format!("bridge:{}:{kind}", fmt(s)), format!("a metre of {kind} bridge of span {} m", fmt(s)), vec![("span_m", s)]);
            match kind {
                "beam" | "truss" => {
                    let rs: &[f64] = if kind == "beam" { &[20.0, 12.0] } else { &[8.0, 5.0] };
                    for &r in rs {
                        if at_or_above(&L_BEAM, s) < s { continue }
                        let Some(b) = c.good(&format!("prod:beam:{}:{}", fmt(at_or_above(&L_BEAM, s)), fmt(r))) else { continue };
                        c.row("bridge", prod, vec![(b, w)], 0.0, (2.0, 1.0), vec![], Req::default(), None, Some(b), format!("{kind} of depth 1/{}", fmt(r)));
                    }
                }
                "arch" => {
                    let deck = c.need("prod:beam:10:12");
                    for &beta in F_ARCH.iter() {
                        if at_or_above(&L_ARCH, s) < s { continue }
                        let Some(a) = c.good(&format!("prod:arch:{}:{beta}", fmt(at_or_above(&L_ARCH, s)))) else { continue };
                        c.row("bridge", prod, vec![(a, w), (deck, w)], 0.0, (2.0, 1.0), vec![], Req::default(), None, Some(a), format!("arch rising {beta}"));
                    }
                }
                _ => {
                    let Some(cab) = c.good(&format!("prod:cable:{}", fmt(at_or_above(&L_CABLE, s)))) else { continue };
                    let th = at_or_above(&H_GRID, 0.1 * s + 30.0);
                    let tower = c.need(&format!("prod:column:{}", fmt(th)));
                    let deck = c.need("prod:beam:20:12");
                    c.row("bridge", prod, vec![(cab, w), (tower, w), (anchor, 2.5 * w), (deck, w)], 0.0, (3.0, 1.5), vec![], Req::default(), None, Some(cab),
                        "suspension, sag 1/10".into());
                }
            }
        }
    }
}

/// Viaducts: a metre of line on piers H m tall, the deck spanning s = 20 m between them on arches or
/// girders, or 200 m on trusses. A pier must carry its load and stand in the wind; whichever asks more
/// material decides:
/// - its load: tapered to carry only what is above it, w (exp(rho g H / sigma) - 1) a metre (the column
///   template's exponential; the prismatic column and its wall are the column template's);
/// - standing: a solid pier (masonry, concrete) battered as the old engineers built them, 6 m wide at
///   the deck and 1 in 8 each side, and 2 m plus a twentieth of its height thick along the line; a
///   lattice of metal or timber with its legs spread a sixth of its height, holding the wind's moment
///   on the deck and a train (7 m deep) and on the lattice (a quarter solid), its bracing half as much
///   again.
/// The viaduct's material is its piers'. Timber is renewed as `Mat::renewals` says.
pub fn write_viaducts(c: &mut Ctx) {
    let w = c.s().deck_t_m;
    let g = c.g();
    let q = 0.5 * c.d().world.air_density * c.s().design_wind_m_s.powi(2) * 1.3;
    let mats = members(c, compressive);
    for &hgt in H_GRID.iter().filter(|&&h| h >= 10.0) {
        let prod = c.product("viaduct", format!("viaduct:{}", fmt(hgt)), format!("a metre of viaduct {} m tall", fmt(hgt)), vec![("height_m", hgt)]);
        for (deck, span) in [("prod:arch:20:0.5", 20.0), ("prod:beam:20:12", 20.0), ("prod:beam:200:8", 200.0)] {
            let d = c.need(deck);
            for &mi in &mats {
                let m = c.p.mats[mi].clone();
                if m.stick().is_some() {
                    // timber: past one stick the windward leg's pull passes through a splice, and the viaduct
                    // stands only while the splice holds (timber's wall: docs/designs/matter-card.md). A row past
                    // the wall is not written.
                    if !m.leg_stands(hgt, lattice_pull(q, w, g, span, hgt), splice_iron_st(c)) {
                        continue;
                    }
                    let spread = hgt / 6.0;
                    let moment = q * 7.0 * span * hgt + q * 0.25 * spread * hgt * hgt / 2.0;
                    let (k, share, iron) = spliced(c, &m, hgt);
                    let a = m.rho * g * hgt / m.sc_member() * k;
                    let load_kg = 1000.0 * w * (a.exp() - 1.0);
                    let leg = moment / spread / m.st().min(m.sc_member()).max(1.0);
                    let stand_kg = 1.5 * 2.0 * m.rho * leg * hgt / span * k;
                    let kg = load_kg + stand_kg;
                    if !kg.is_finite() || kg * m.renewals() > 1e12 {
                        continue;
                    }
                    let (mut ins, (l, pl)) = with_splices(&m, kg, share, &iron);
                    ins.insert(0, (d, w));
                    c.row("viaduct", prod, ins, 0.0, (l + 1.0, pl + 0.5), vec![], Req::default(), Some(mi), None, format!("{deck} on {} piers", m.name));
                    continue;
                }
                let a = m.rho * g * hgt / m.sc_member();
                let load_kg = 1000.0 * w * (a.exp() - 1.0);
                let solid = matches!(m.family.as_str(), "masonry" | "concrete");
                let stand_kg = if solid {
                    m.rho * hgt * (6.0 + hgt / 8.0) * (2.0 + hgt / 20.0) / span
                } else {
                    let spread = hgt / 6.0;
                    let moment = q * 7.0 * span * hgt + q * 0.25 * spread * hgt * hgt / 2.0;
                    let leg = moment / spread / m.st().min(m.sc_member()).max(1.0);
                    1.5 * 2.0 * m.rho * leg * hgt / span
                };
                let kg = if solid { load_kg.max(stand_kg) } else { load_kg + stand_kg } * m.renewals();
                if !kg.is_finite() || kg > 1e12 {
                    continue;
                }
                let (l, pl) = build_hours(&m, kg);
                c.row("viaduct", prod, vec![(d, w), (m.good, kg)], 0.0, (l + 1.0, pl + 0.5), vec![], Req::default(), Some(mi), None,
                    format!("{deck} on {} piers", m.name));
            }
        }
    }
}

/// The pull, N, on the windward leg of a viaduct's lattice `hgt` m tall whose deck spans `span` m: the wind's
/// moment (dynamic pressure `q`, Pa) on the deck and a train 7 m deep and on the lattice a quarter solid, over
/// the legs' spread of a sixth of the height, less half the deck's load of `w` t a metre over the span, which
/// holds the leg down (so the pull falls as gravity `g` grows).
pub fn lattice_pull(q: f64, w: f64, g: f64, span: f64, hgt: f64) -> f64 {
    let spread = hgt / 6.0;
    let moment = q * 7.0 * span * hgt + q * 0.25 * spread * hgt * hgt / 2.0;
    moment / spread - 0.5 * 1000.0 * w * span * g
}

/// The tallest a timber viaduct's lattice stands on a deck spanning `span` m before its splices fail, m: the
/// height at which `lattice_pull` reaches what a splice of the largest stick holds (`Mat::splice_holds`);
/// infinite for a material that is not timber.
pub fn timber_wall(m: &crate::materials::Mat, q: f64, w: f64, g: f64, span: f64, iron_st: f64) -> f64 {
    let Some(s) = m.stick() else { return f64::INFINITY };
    let holds = m.splice_holds(iron_st);
    let (mut lo, mut hi) = (s.length_m, 1e6);
    if lattice_pull(q, w, g, span, lo) > holds {
        return lo;
    }
    for _ in 0..200 {
        let mid = 0.5 * (lo + hi);
        if lattice_pull(q, w, g, span, mid) > holds { hi = mid } else { lo = mid }
    }
    lo
}

/// Towers H m tall carrying 10 t at the top and the wind: tapered against their own weight, and legs
/// spread a sixth of the height resisting the wind's moment on a lattice of solidity a quarter (or a
/// solid shaft a tenth as wide as it is tall, for masonry and concrete, whose weight holds it down).
pub fn write_towers(c: &mut Ctx) {
    let g = c.g();
    let q = 0.5 * c.d().world.air_density * c.s().design_wind_m_s.powi(2) * 1.3;
    let mats = members(c, compressive);
    for &hgt in TOWER_H.iter() {
        let prod = c.product("tower", format!("tower:{}", fmt(hgt)), format!("a tower {} m tall carrying 10 t", fmt(hgt)), vec![("height_m", hgt)]);
        for &mi in &mats {
            let m = c.p.mats[mi].clone();
            if m.stick().is_some() {
                // timber, as the viaduct's lattice: the windward leg's pull, less half the 10 t it carries, must
                // pass its splices (docs/designs/matter-card.md); a row past the wall is not written
                let area = 0.25 * (hgt / 6.0) / 2.0 * hgt;
                let force = q * area * hgt / 3.0 / (hgt / 6.0);
                if !m.leg_stands(hgt, force - 0.5 * 10_000.0 * g, splice_iron_st(c)) {
                    continue;
                }
                let (k, share, iron) = spliced(c, &m, hgt);
                let ac = m.rho * g * hgt / m.sc_member() * k;
                let self_kg = 10_000.0 * (ac.exp() - 1.0);
                let wind_kg = 3.0 * force / m.st().min(m.sc()) * hgt * 0.5 * m.rho * 1.5 * k;
                // the tower's timber is not renewed, as it was not before its splices
                let kg = self_kg + wind_kg;
                let mut ins = vec![(m.good, kg * share)];
                let mut hrs = build_hours(&m, kg * share);
                if let Some((i, s)) = &iron {
                    ins.push((i.good, kg * s));
                    let ih = build_hours(i, kg * s);
                    hrs = (hrs.0 + ih.0, hrs.1 + ih.1);
                }
                c.row("tower", prod, ins, 0.0, hrs, vec![], Req::default(), Some(mi), None, format!("{} tower", m.name));
                continue;
            }
            let ac = m.rho * g * hgt / m.sc_member();
            let self_kg = 10_000.0 * (ac.exp() - 1.0);
            let solid = matches!(m.family.as_str(), "masonry" | "concrete") && m.st() <= 0.0 || m.family == "masonry";
            let (area, lever) = if solid { (0.1 * hgt * hgt / 2.0, 0.1 * hgt / 2.0) } else { (0.25 * (hgt / 6.0) / 2.0 * hgt, hgt / 6.0) };
            let moment = q * area * hgt / 3.0;
            let force = moment / lever;
            let sigma = if solid { m.sc().min(m.rho * g * hgt / 3.0) } else { m.st().min(m.sc()) };
            let wind_kg = 3.0 * force / sigma * hgt * 0.5 * m.rho * 1.5;
            let kg = self_kg + wind_kg;
            c.row("tower", prod, vec![(m.good, kg)], 0.0, build_hours(&m, kg), vec![], Req::default(), Some(mi), None, format!("{} tower", m.name));
        }
    }
}

/// Buildings: a square metre of floor in a building of n storeys, 30 m square, on town land.
///
/// - Floors span 6 m on girders, trusses or flat arches, carrying 0.45 t a square metre (the live load
///   and finishes).
/// - The vertical structure carries a square metre of floor's 0.45 t (finishes and the floor's own weight, stated)
///   and its live load (the settings' 3 kPa, a mass of 0.31 t) down half the height on average, h (n + 1) / 2; its
///   material a tonne carried is the column's, rho g H / sigma (sigma with buckling's ceiling); and it carries itself, a
///   self-input of that share: the wall is where a building's columns crush under it.
/// - Wind: the moment q B H^2 / 2 on a face B wide is held by columns at its edges B apart, the
///   material spread over the floor area (q from the air's density and the design wind).
/// - Its people climb: one to 20 m2, four trips up a day for its sixty years, from the ground to the
///   average floor. By stairs at 0.2 m/s (a climber's 150 W or so, so slower as g grows), or, from three
///   storeys and once lifts are known, by lift: half a minute's wait and 2 m/s, 2 kg of steel a square
///   metre for each ten storeys and the work of lifting them at 30 per cent. Time on the stairs or in the
///   lift is counted at a third of an hour's work (time not at work is valued below it).
/// - Its land: a footprint of 1.5 / n square metres of town land a square metre of floor.
/// - Its envelope: 4 h / B square metres of wall a square metre of floor, and the roof's 1/n.
pub fn write_buildings(c: &mut Ctx) {
    let g = c.g();
    let s = c.s().clone();
    let town = c.b.m.add_site("town land", None, "m2");
    let floor = c.product("building", "floor".into(), "a square metre of floor spanning 6 m".into(), vec![]);
    for k in ["prod:beam:6:20", "prod:beam:6:12", "prod:beam:6:8", "prod:arch:6:0.125"] {
        let Some(b) = c.good(k) else { continue };
        c.row("building", floor, vec![(b, 0.45)], 0.0, (0.5, 0.2), vec![], Req::default(), None, Some(b), format!("floor on {k}"));
    }
    let env = c.product("building", "envelope".into(), "a square metre of outer wall".into(), vec![]);
    for (mk, t, extra) in [("brickwork_lime", 0.35, None), ("brickwork_cement", 0.23, None), ("ashlar", 0.5, None), ("softwood", 0.03, None), ("hardwood", 0.04, None),
        ("concrete", 0.2, None), ("reinforced_concrete", 0.15, None), ("glass", 0.012, Some(("steel_025", 8.0))), ("glass", 0.012, Some(("duralumin", 3.0)))] {
        let Some(mi) = c.p.mat_index.get(mk).copied() else { continue };
        let m = c.p.mats[mi].clone();
        let kg = m.rho * t;
        // Buy finished window glass. Fitting the panes in the frame still takes building work.
        let facing = if mk == "glass" { c.need("prod:sheet_glass") } else { m.good };
        let mut ins = vec![(facing, kg)];
        let mut hrs = build_hours(&m, kg);
        if let Some((fk, fkg)) = extra {
            let Some(f) = c.p.mat(fk).cloned() else { continue };
            ins.push((f.good, fkg));
            let fh = build_hours(&f, fkg);
            hrs = (hrs.0 + fh.0, hrs.1 + fh.1);
        }
        c.row("building", env, ins, 0.0, hrs, vec![], Req::default(), Some(mi), None, format!("{} wall", m.name));
    }
    let work = c.need("work");
    let lift_steel = c.p.mat("steel_025").map(|m| m.good);
    let q = 0.5 * c.d().world.air_density * s.design_wind_m_s.powi(2) * 1.3;
    let bw = 30.0;
    let mats = members(c, compressive);
    for n in 1..=STOREYS_MAX {
        let nf = n as f64;
        let prod = c.product("building", format!("building:{n}"), format!("a square metre of floor in a building of {n} storeys"), vec![("storeys", nf)]);
        let hbar = s.storey_m * (nf + 1.0) / 2.0;
        let height = s.storey_m * nf;
        // the climb from the ground to the average floor, and the trips up over the building's sixty years: a
        // person to 20 m2, four a day
        let hclimb = s.storey_m * (nf - 1.0) / 2.0;
        let trips = 0.05 * 4.0 * 365.0 * 60.0;
        for &mi in &mats {
            let m = c.p.mats[mi].clone();
            let sig = m.sc_member();
            let m_c = 1000.0 * m.rho * g * hbar / sig;
            let vert_kg = m_c * (0.45 + s.floor_live_kpa / 9.81);
            let moment = q * bw * height * height / 2.0;
            let wind_kg = 2.0 * (moment / bw) / sig * height * m.rho / (nf * bw * bw);
            let hrs = build_hours(&m, vert_kg + wind_kg);
            let base = vec![(floor, 1.0), (m.good, vert_kg + wind_kg), (env, 4.0 * s.storey_m / bw + 1.0 / nf)];
            // the stairs: every climb's time, at a third of an hour's work
            let climb = trips * hclimb / (0.2 * 9.81 / g) / 3600.0 / 3.0;
            c.row("building", prod, base.clone(), m_c / 1000.0, (hrs.0 + 2.0 + climb, hrs.1 + 1.0), vec![(town, 1.5 / nf)], Req::default(), Some(mi), None,
                format!("{n} storeys on {}, stairs", m.name));
            if n >= 3 {
                let mut ins = base;
                if let Some(st) = lift_steel {
                    ins.push((st, 2.0 * nf / 10.0));
                }
                ins.push((work, trips * 80.0 * g * hclimb / 0.3 / 1e6));
                let ride = trips * (30.0 + hclimb / 2.0) / 3600.0 / 3.0;
                c.row("building", prod, ins, m_c / 1000.0, (hrs.0 + 2.0 + ride, hrs.1 + 1.0), vec![(town, 1.5 / nf)], req(&["elevator"]), Some(mi), None,
                    format!("{n} storeys on {}, lifts", m.name));
            }
        }
    }
    // warmth: a square metre of a dwelling kept at 18 C through a winter of 3,000 degree-days, its heat
    // lost through its walls and roof (1.0 m2 of envelope a m2 of floor in a two-storey house), against
    // insulation laid in the walls (amortised over fifty years) and the fire's efficiency
    let warm = c.product("warmth", "warmth".into(), "a square metre of dwelling kept warm through a winter".into(), vec![]);
    let h200 = c.b.heat(200);
    let insul: Vec<(&str, f64)> = vec![("none", 0.0), ("wool", 0.05), ("wool", 0.1), ("glass_wool", 0.05), ("glass_wool", 0.1), ("glass_wool", 0.2), ("softwood", 0.05)];
    for (wall, tw, kw) in [("brickwork_lime", 0.35, 0.7), ("softwood", 0.03, 0.12)] {
        let Some(wm) = c.p.mat(wall).map(|m| m.good) else { continue };
        for &(ik, ti) in &insul {
            let (ig, ki, irho) = if ik == "none" { (None, 1.0, 0.0) } else {
                let Some(m) = c.p.mat(ik) else { continue };
                // laid as a mat, a tenth as dense as the solid
                (Some(m.good), if ik == "softwood" { 0.08 } else { 0.04 }, m.rho * if ik == "glass_wool" { 1.0 } else { 0.1 })
            };
            let u = 1.0 / (0.17 + tw / kw + ti / ki);
            let mj = u * 1.0 * 3000.0 * 86400.0 / 1e6;
            for (fire, eff, fkeys) in [("an open fire", 0.2, vec![]), ("a stove", 0.6, vec![]), ("central heating", 0.8, vec!["electricity"])] {
                let mut ins = vec![(h200, mj / eff), (wm, 0.0)];
                if let Some(ig) = ig {
                    ins.push((ig, ti * irho / 50.0));
                }
                if fire == "a stove" {
                    if let Some(ci) = c.p.mat("cast_iron").map(|m| m.good) {
                        ins.push((ci, 0.2));
                    }
                }
                c.row("warmth", warm, ins, 0.0, (0.2, 0.05), vec![], req(&fkeys), c.p.mat_index.get(if ik == "none" { wall } else { ik }).copied(), None,
                    format!("{wall} wall, {ti} m of {ik}, {fire}"));
            }
        }
    }
}

// ------------------------------------------------------------------------------------------ earthworks

/// Soil: a stiff clay with cohesion 25 kPa and friction 25 degrees, 1,900 kg/m3, held to a factor of
/// safety of 1.5. The steepest slope it stands at a height h: Culmann's wedge, H_c = 4 c sin(beta)
/// cos(phi) / (rho g (1 - cos(beta - phi))), the steepest beta with H_c >= 1.5 h. Its weight rho g falls
/// with gravity, so in a lighter world a clay stands steeper and higher.
pub const SOIL_C: f64 = 25_000.0;
pub const SOIL_PHI_DEG: f64 = 25.0;
pub const SOIL_RHO: f64 = 1900.0;
pub const ROCK_RHO: f64 = 2600.0;

pub fn slope_angle(h: f64, g: f64) -> f64 {
    let phi = SOIL_PHI_DEG.to_radians();
    let hc = |b: f64| 4.0 * SOIL_C * b.sin() * phi.cos() / (SOIL_RHO * g * (1.0 - (b - phi).cos()));
    let need = 1.5 * h;
    if hc(PI / 2.0) >= need {
        return PI / 2.0;
    }
    let (mut lo, mut hi) = (phi + 1e-6, PI / 2.0);
    for _ in 0..60 {
        let mid = 0.5 * (lo + hi);
        if hc(mid) >= need { lo = mid } else { hi = mid }
    }
    lo
}

/// The cross-section of a bank or a cutting h deep under a formation 10 m wide, m2.
pub fn bank_area(h: f64, beta: f64) -> f64 {
    10.0 * h + h * h / beta.tan()
}

/// Explosives (each a good with atoms, made from its ingredients) and the blasting of a cubic metre of
/// hard rock: drilled by hand or by a rock drill whose bits wear in proportion to the square of the
/// rock's hardness over theirs (granite's quartz: 10,800 MPa), charged and mucked out.
pub fn write_explosives(c: &mut Ctx) {
    let mut ex: Vec<(usize, f64, &str)> = Vec::new();
    let el = &c.d().el;
    let (ek, en, ec, es, esi, eh) = (el.idx("K"), el.idx("N"), el.idx("C"), el.idx("S"), el.idx("Si"), el.idx("H"));
    let powder = crate::living::nat(c, "black_powder", "black powder", &[("KNO3", 0.75), ("C", 0.15), ("S", 0.10)]);
    if let (Some(niter), Some(carbon), Some(sulfur)) = (c.good("min:niter"), c.good("el:C"), c.good("el:S")) {
        let want = c.b.m.goods[powder].atoms.clone();
        if let Ok(ins) = crate::materials::supply(c, &want, &[(niter, ek), (carbon, ec), (sulfur, es)]) {
            c.make("explosive", "mix black powder".into(), ins, vec![(powder, 1.0)], crate::rules::Builder::hours(10.0, 1.0), vec![], Req::default(), None);
            ex.push((powder, 0.8, "black powder"));
        }
    }
    let dyn_ = crate::living::nat(c, "dynamite", "dynamite", &[("C3H5N3O9", 0.75), ("SiO2", 0.25)]);
    if let (Some(acid), Some(fat), Some(sand)) = (c.good("cpd:HNO3"), c.good("nat:tallow"), c.good("min:quartz")) {
        let want = c.b.m.goods[dyn_].atoms.clone();
        if let Ok(ins) = crate::materials::supply(c, &want, &[(acid, en), (fat, ec), (sand, esi), (acid, eh)]) {
            c.make("explosive", "nitrate glycerine and soak it into earth".into(), ins, vec![(dyn_, 1.0)], crate::rules::Builder::hours(20.0, 1.0), vec![], req(&["dynamite"]), None);
            ex.push((dyn_, 0.4, "dynamite"));
        }
    }
    let anfo = crate::living::nat(c, "anfo", "ammonium nitrate and fuel oil", &[("NH4NO3", 0.94), ("C16H34", 0.06)]);
    if let (Some(an), Some(oil)) = (c.good("cpd:NH4NO3"), c.good("cpd:C16H34")) {
        let want = c.b.m.goods[anfo].atoms.clone();
        if let Ok(ins) = crate::materials::supply(c, &want, &[(an, en), (oil, ec)]) {
            c.make("explosive", "mix ammonium nitrate with fuel oil".into(), ins, vec![(anfo, 1.0)], crate::rules::Builder::hours(1.0, 1.0), vec![], req(&["anfo"]), None);
            ex.push((anfo, 0.6, "ANFO"));
        }
    }
    // drill bits: kg worn a cubic metre of granite
    let bits = c.product("tool", "drill_bits".into(), "drill bits worn in a cubic metre of hard rock".into(), vec![]);
    for mi in 0..c.p.mats.len() {
        let m = c.p.mats[mi].clone();
        if m.family != "metal" || m.hv < 0.2 * 10_800.0 || m.key.starts_with("wire_") || m.tens < 100.0 {
            continue;
        }
        let wear = 0.05 * (10_800.0 / m.hv).powi(2);
        c.row("tool", bits, vec![(m.good, wear)], 0.0, (2.0 * wear, 0.5 * wear), vec![], Req::default(), Some(mi), None, format!("bits of {}", m.name));
    }
    let blast = c.product("earthworks", "rock_blasted".into(), "a cubic metre of hard rock drilled, blasted and mucked out".into(), vec![]);
    let work = c.need("work");
    // before any explosive (and wherever there is no sulfur for one): fire-setting, the rock heated with a
    // tonne of wood's fire and quenched, then broken with picks and wedges; stated at 15 hours and 10 GJ
    // of fire a cubic metre (the old mines' rates were of this size)
    let fire = c.b.heat(400);
    c.row("earthworks", blast, vec![(fire, 10_000.0), (bits, 0.5)], 0.0, (15.0, 1.0), vec![], Req::default(), None, Some(bits), "fire-setting, picks and wedges".into());
    for &(e, kg, ename) in &ex {
        for (drill, h, wmj, dk) in [("hand drilling", 3.0 + 1.5, 0.0, vec![]), ("rock drills", 0.5 + 0.3, 20.0, vec!["rock_drill"])] {
            c.row("earthworks", blast, vec![(e, kg), (bits, 1.0), (work, wmj)], 0.0, (h, 0.3 * h), vec![], req(&dk), None, Some(bits), format!("{ename}, {drill}"));
        }
    }
}

/// Earth moved: a cubic metre dug, carried 500 m and placed. By hand (an hour a cubic metre, barrows
/// and carts at a rolling resistance of a tenth), by steam shovel and temporary rails (0.15 h, 2 MJ,
/// a hundredth), by excavator and lorry (0.03 h, 1.5 MJ, three hundredths). The carrying is work against
/// rolling resistance, so it is in proportion to g.
pub fn write_earthworks(c: &mut Ctx) {
    let g = c.g();
    let work = c.need("work");
    let earth = c.product("earthworks", "earth_moved".into(), "a cubic metre of earth dug, carried 500 m and placed".into(), vec![]);
    // the carrying moves, and so does the machine that digs: barrows and carts take draught, the shovel and its
    // temporary rails steam aboard, the excavator and the lorry their own engines (draught.rs)
    let (draught, aboard, ic) = (c.need("draught"), c.need("steam_aboard"), c.need("prod:work:ic"));
    for (how, hrs, mj, crr, mover, keys) in [("by hand", 1.0, 0.0, 0.1, draught, vec![]), ("by steam shovel", 0.15, 2.0, 0.01, aboard, vec!["steam_shovel"]),
        ("by excavator and lorry", 0.03, 1.5, 0.03, ic, vec!["ic_engine", "tractor"])] {
        let carry = crr * g * SOIL_RHO * 500.0 / 0.3 / 1e6;
        c.row("earthworks", earth, vec![(mover, mj + carry)], 0.0, (hrs, 0.3 * hrs), vec![], req(&keys), None, None, format!("earth moved {how}"));
    }
    let blast = c.need("prod:rock_blasted");
    for &h in EARTH_H.iter() {
        let beta = slope_angle(h, g);
        let soil_v = bank_area(h, beta);
        // the lift onto a bank or out of a cutting stays power at a shaft: barrows drawn up the runs by a horse gin
        // or a fixed engine's rope, and the row does not know which earth-mover brought them
        let lift = SOIL_RHO * g * h / 2.0 / 0.3 / 1e6;
        let bank = c.product("embankment", format!("embankment:{}", fmt(h)), format!("a metre of embankment {} m high", fmt(h)), vec![("height_m", h), ("slope_deg", beta.to_degrees())]);
        c.row("embankment", bank, vec![(earth, soil_v), (work, soil_v * lift)], 0.0, (0.0, 0.0), vec![], Req::default(), None, Some(earth),
            format!("slopes at {:.0} degrees", beta.to_degrees()));
        let cut = c.product("cutting", format!("cutting:{}:soil", fmt(h)), format!("a metre of cutting {} m deep in clay", fmt(h)), vec![("depth_m", h)]);
        c.row("cutting", cut, vec![(earth, soil_v), (work, soil_v * lift)], 0.0, (0.0, 0.0), vec![], Req::default(), None, Some(earth), "cut in clay".into());
        let rcut = c.product("cutting", format!("cutting:{}:rock", fmt(h)), format!("a metre of cutting {} m deep in hard rock", fmt(h)), vec![("depth_m", h)]);
        let rv = bank_area(h, 80f64.to_radians());
        let rlift = ROCK_RHO * g * h / 2.0 / 0.3 / 1e6;
        c.row("cutting", rcut, vec![(blast, rv), (work, rv * rlift)], 0.0, (0.0, 0.0), vec![], Req::default(), None, Some(blast), "cut in rock".into());
    }
    write_tunnels(c, earth, blast);
}

pub const TUNNEL_LEN_KM: [f64; 3] = [1.0, 5.0, 20.0];

/// The spoil hauled `lead_m` along a heading of `bore` m2 on rails, MJ a metre of tunnel: work against a
/// rolling resistance of a hundredth, at a third of the mover's work reaching the rail (in proportion to g).
pub fn haul_mj(g: f64, rho: f64, lead_m: f64, bore: f64) -> f64 {
    0.01 * g * rho * lead_m / 0.3 / 1e6 * bore
}
pub const TUNNEL_BORE: [f64; 2] = [30.0, 60.0];

/// Tunnels by rock (clay, sandstone, granite), bore (30 m2 for a single track, 60 for a double) and
/// length: the bore dug (clay by hand or shield, at three times open ground's hours) or blasted; lined
/// half a metre thick in clay and sandstone; the spoil hoisted up shafts every kilometre from 200 m below
/// the ridge (rho g 200 m a cubic metre, so in proportion to g) and hauled along the heading; air blown
/// in at 2 MJ a cubic metre for each kilometre from a shaft or portal (a stated round number). A
/// tunnelling machine bores hard rock at half an hour and 30 MJ a cubic metre.
///
/// The spoil's haul along the heading moves, so it takes the mover of its way (data/cover.toml, [[haul]],
/// each with its source): cars pushed by men or drawn by horses take draught where the bore is dug by hand,
/// in a shield or blasted; behind a tunnelling machine a conveyor carries it, a belt whose motor stands, so
/// power at a shaft. The hoisting up the shafts and the air blown in stand, and keep `work`.
fn write_tunnels(c: &mut Ctx, earth: usize, blast: usize) {
    let g = c.g();
    let work = c.need("work");
    let mover = |c: &mut Ctx, how: &str| c.need(crate::cover::mover(how));
    let lining: Vec<usize> = ["brickwork_lime", "brickwork_cement", "concrete", "reinforced_concrete", "ashlar"].iter().filter_map(|k| c.p.mat_index.get(*k).copied()).collect();
    for rock in ["clay", "sandstone", "granite"] {
        for &bore in TUNNEL_BORE.iter() {
            for &len in TUNNEL_LEN_KM.iter() {
                let prod = c.product("tunnel", format!("tunnel:{rock}:{}:{}", fmt(bore), fmt(len)), format!("a metre of tunnel {} m2 in {rock}, {} km long", fmt(bore), fmt(len)),
                    vec![("bore_m2", bore), ("length_km", len)]);
                let rho = if rock == "clay" { SOIL_RHO } else { ROCK_RHO };
                let shafts = 4.0 * (len.min(5.0) / 5.0);
                let hoist = rho * g * 200.0 / 0.3 / 1e6 * bore;
                let haul = haul_mj(g, rho, 500.0, bore);
                let air = 2.0 * bore * (len / 2.0).min(5.0);
                let perim = 2.0 * (PI * bore).sqrt();
                let ways: Vec<(&str, Vec<(usize, f64)>, f64, Vec<&str>)> = match rock {
                    "clay" => vec![("dug by hand", vec![(earth, bore * 3.0)], 2.0 * bore, vec![]), ("dug in a shield", vec![(earth, bore * 1.5)], 0.6 * bore, vec!["tunnel_shield"])],
                    "sandstone" => vec![("blasted", vec![(blast, bore * 0.6)], 0.5 * bore, vec![]), ("bored by machine", vec![(work, 20.0 * bore)], 0.3 * bore, vec!["tbm"])],
                    _ => vec![("blasted", vec![(blast, bore)], 0.5 * bore, vec![]), ("bored by machine", vec![(work, 30.0 * bore)], 0.5 * bore, vec!["tbm"])],
                };
                for (how, ins0, hrs, keys) in ways {
                    let carts = mover(c, how);
                    let lined: Vec<Option<usize>> = if rock == "granite" { vec![None] } else { lining.iter().map(|&x| Some(x)).collect() };
                    for lm in lined {
                        let mut ins = ins0.clone();
                        if carts == work {
                            ins.push((work, hoist + haul + air));
                        } else {
                            ins.push((work, hoist + air));
                            ins.push((carts, haul));
                        }
                        if shafts > 0.0 {
                            ins.push((earth, shafts * 20.0 * 200.0 / 1000.0));
                        }
                        let mut h2 = (hrs, 0.5 * hrs);
                        if let Some(mi) = lm {
                            let m = c.p.mats[mi].clone();
                            let kg = perim * 0.5 * m.rho;
                            ins.push((m.good, kg));
                            let bh = build_hours(&m, kg);
                            h2 = (h2.0 + bh.0, h2.1 + bh.1);
                        }
                        c.row("tunnel", prod, ins, 0.0, h2, vec![], req(&keys), lm, None, format!("{how}{}", lm.map(|m| format!(", lined with {}", c.p.mats[m].name)).unwrap_or_default()));
                    }
                }
            }
        }
    }
    write_tunnels_by_cover(c, earth, blast, &lining);
}

/// Covers of rock over a tunnel, m: from a hill to the deepest of the game's railway (5,408 m before its bank);
/// 700 m is where Earth's rock is warmer than a man can work in at full pace and cooler than the wall.
pub const TUNNEL_COVER: [f64; 8] = [50.0, 200.0, 500.0, 700.0, 1000.0, 2000.0, 3000.0, 5000.0];

/// Tunnels by their cover (docs/designs/matter-cover.md at v0.6.0), `tunnel:<rock>:<bore>:<len>:<cover>`, beside the
/// tunnels above, which stand for shafts from 200 m and are kept as written. Each way of digging is written two
/// ways: by shafts, one at each kilometre, sunk to the cover (the row needs a shaft that deep: `Req.depth_m`,
/// `Dug::Shaft`, which the era's reach decides under `p.era.reach`), the heading's spoil hoisted from the cover
/// and its air blown down the shafts; and from the portals, no shafts, the spoil hauled and the air blown the
/// whole way. Where the rock (cover.rs: the world's surface and its geothermal gradient) is warmer than a man can
/// work in, each is written three ways more: cooled by air and water (the air warmed on its way down a shaft
/// cannot cool below some depth), cooled by refrigerating plant (from the key `refrigeration`), or uncooled with
/// its face's hours risen (below the wall of 35 C). Where the rock's weight is more than it can carry, a ring
/// carries the rest (a product of its own, `tunnel_lining:<rock>:<bore>:<cover>`, by each lining that can); in
/// clay and sandstone the ring is never thinner than the tunnels' half metre above.
fn write_tunnels_by_cover(c: &mut Ctx, earth: usize, blast: usize, lining: &[usize]) {
    use crate::capability::Dug;
    use crate::cover;
    let g = c.g();
    let w = c.d().world.clone();
    let work = c.need("work");
    let t_work = cover::workable_c();
    for rock in ["clay", "sandstone", "granite"] {
        let rk = cover::rock(rock);
        // the share of a cubic metre of bore that is broken as rock blasted (sandstone breaks easier), as above
        let k = if rock == "granite" { 1.0 } else { 0.6 };
        let t_min = if rock == "granite" { 0.0 } else { cover::fig("lining_min_m") };
        for &bore in TUNNEL_BORE.iter() {
            let a = (bore / PI).sqrt();
            for &depth in TUNNEL_COVER.iter() {
                // the ring: none, one by each lining that can carry it, or none can (no row)
                let p = cover::support_pa(&rk, g, depth);
                let ring: Option<Option<usize>> = if p <= 0.0 && t_min <= 0.0 {
                    None
                } else {
                    let lp = c.product("tunnel", format!("tunnel_lining:{rock}:{}:{}", fmt(bore), fmt(depth)),
                        format!("a metre of ring lining a tunnel {} m2 in {rock} under {} m of cover", fmt(bore), fmt(depth)), vec![("bore_m2", bore), ("cover_m", depth)]);
                    let mut any = false;
                    for &mi in lining {
                        let m = c.p.mats[mi].clone();
                        let Some(t) = cover::ring_m(a, p, m.sc(), t_min) else { continue };
                        let kg = PI * ((a + t).powi(2) - a * a) * m.rho;
                        any |= c.row("tunnel", lp, vec![(m.good, kg)], 0.0, build_hours(&m, kg), vec![], Req::default(), Some(mi), None,
                            format!("a ring {t:.2} m thick of {}", m.name)).is_some();
                    }
                    Some(if any { Some(lp) } else { None })
                };
                let t_rock = cover::rock_c(&w, depth);
                for &len in TUNNEL_LEN_KM.iter() {
                    let prod = c.product("tunnel", format!("tunnel:{rock}:{}:{}:{}", fmt(bore), fmt(len), fmt(depth)),
                        format!("a metre of tunnel {} m2 in {rock}, {} km long, under {} m of cover", fmt(bore), fmt(len), fmt(depth)),
                        vec![("bore_m2", bore), ("length_km", len), ("cover_m", depth)]);
                    if ring == Some(None) {
                        continue;
                    }
                    // (way, what breaks the bore, its hours, its keys, the face's hours a cubic metre of bore that a hot
                    // heading slows: the earth's by hand, the drilling's of rock blasted)
                    let ways: Vec<(&str, Vec<(usize, f64)>, f64, Vec<&str>, f64)> = match rock {
                        "clay" => vec![("dug by hand", vec![(earth, bore * 3.0)], 2.0 * bore, vec![], 3.0),
                            ("dug in a shield", vec![(earth, bore * 1.5)], 0.6 * bore, vec!["tunnel_shield"], 1.5)],
                        _ => vec![("blasted, drilled by hand", vec![(blast, bore * k)], 0.5 * bore, vec![], 4.5 * k),
                            ("blasted, drilled by machine", vec![(blast, bore * k)], 0.5 * bore, vec!["rock_drill"], 0.8 * k),
                            ("bored by machine", vec![(work, if rock == "granite" { 30.0 } else { 20.0 } * bore)], if rock == "granite" { 0.5 } else { 0.3 } * bore, vec!["tbm"], 0.0)],
                    };
                    for (how, ins0, hrs, keys, face_h) in ways {
                        let carts = c.need(cover::mover(how));
                        for shafts in [true, false] {
                            let n = len - 1.0;
                            if shafts && n < 1.0 {
                                continue;
                            }
                            let (_, drive) = cover::years(how, len, depth, shafts);
                            let mut ins = ins0.clone();
                            let mut wk = 0.0;
                            let (lead_m, vent_km) = if shafts { (500.0, 0.5 + depth / 1000.0) } else { (len * 1000.0 / 4.0, len / 2.0) };
                            if carts == work {
                                wk += haul_mj(g, rk.rho, lead_m, bore);
                            } else {
                                ins.push((carts, haul_mj(g, rk.rho, lead_m, bore)));
                            }
                            wk += 2.0 * bore * vent_km;
                            if shafts {
                                // the heading's spoil hoisted from the cover; the shafts (20 m2 each) broken as the
                                // bore is and their spoil hoisted from half their depth
                                wk += rk.rho * g * depth / 0.3 / 1e6 * bore;
                                let v = n * 20.0 * depth / (len * 1000.0);
                                let br = if rock == "clay" { (earth, 3.0 * v) } else { (blast, k * v) };
                                ins.push(br);
                                wk += v * rk.rho * g * depth / 2.0 / 0.3 / 1e6;
                            }
                            if let Some(Some(lp)) = ring {
                                ins.push((lp, 1.0));
                            }
                            let mut rq = req(&keys);
                            if shafts {
                                rq.depth_m = depth;
                                rq.dug = Dug::Shaft;
                            }
                            let access = if shafts { cover::BY_SHAFTS } else { cover::FROM_PORTALS };
                            // the cooling: (words, work, hours added, key)
                            let mut cools: Vec<(&str, f64, f64, Option<&str>)> = Vec::new();
                            let dt = t_rock - t_work;
                            if dt <= 0.0 {
                                cools.push(("", 0.0, 0.0, None));
                            } else {
                                let heat = cover::heat_mj(&rk, bore, dt, drive * cover::YEAR_S / 2.0);
                                let (t_in, d_km) = if shafts { (cover::shaft_air_c(&w, depth), depth / 1000.0 + 0.25) } else { (w.ambient_c, len / 4.0) };
                                if let Some(aw) = cover::air_work_mj(&w, heat, t_in, d_km) {
                                    cools.push(("cooled by air and water", aw, 0.0, None));
                                }
                                cools.push(("cooled by refrigerating plant", heat / cover::cop(&w), 0.0, Some("refrigeration")));
                                let f = cover::share_worked(t_rock);
                                if f > 0.0 {
                                    cools.push(("its hours risen in the heat", 0.0, (1.0 / f - 1.0) * (hrs + bore * face_h), None));
                                }
                            }
                            for (words, cw, extra_h, key) in cools {
                                let mut ins = ins.clone();
                                ins.push((work, wk + cw));
                                let mut rq = rq.clone();
                                if let Some(kk) = key {
                                    rq.keys.push(crate::principles::key(kk));
                                }
                                let label = if words.is_empty() { format!("{how}, {access}") } else { format!("{how}, {access}, {words}") };
                                c.row("tunnel", prod, ins, 0.0, (hrs + extra_h, 0.5 * hrs), vec![], rq, None, None, label);
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Canal locks by lift: a chamber 60 m by 10 m whose walls (the lift and 2 m more) hold back water as
/// gravity walls, thick enough not to overturn, t = 1.3 h sqrt(rho_w / (3 rho_m)) (water's moment
/// against the wall's: gravity cancels), and gates at each end, beams spanning 10 m against water's
/// pressure rho_w g z (gravity stays). A passage spends the chamber's area times the lift of summit water,
/// from a reservoir (rain on land: 3,000 m3 a hectare a year) or pumped back up (rho g lift, in proportion
/// to g).
pub fn write_locks(c: &mut Ctx) {
    let g = c.g();
    let work = c.need("work");
    let farm = c.b.m.add_site("farmland", None, "ha a year");
    let water = c.product("lock", "summit_water".into(), "a cubic metre of water at a canal's summit".into(), vec![]);
    c.nature("farm", "a reservoir fed by rain".into(), vec![(water, 3000.0)], (1.0, 0.5), vec![(farm, 1.0)], Req::default());
    let gate = c.need("prod:beam:10:8");
    let walls: Vec<usize> = ["brickwork_lime", "brickwork_cement", "ashlar", "concrete", "lime_concrete"].iter().filter_map(|k| c.p.mat_index.get(*k).copied()).collect();
    for &lift in LOCK_LIFT.iter() {
        let pump = c.product("lock", format!("lock_pumped:{}", fmt(lift)), format!("a cubic metre of water pumped up {} m", fmt(lift)), vec![]);
        c.row("lock", pump, vec![(work, 1000.0 * g * lift / 0.6 / 1e6)], 0.0, (0.001, 0.001), vec![], req(&["steam_engine"]), None, None, "pumped back".into());
        let lock = c.product("lock", format!("lock:{}", fmt(lift)), format!("a lock of {} m lift", fmt(lift)), vec![("lift_m", lift)]);
        let hw = lift + 2.0;
        for &mi in &walls {
            let m = c.p.mats[mi].clone();
            let t = 1.3 * hw * (1000.0 / (3.0 * m.rho)).sqrt();
            let kg = 2.0 * 60.0 * hw * t * m.rho + 60.0 * 10.0 * 1.0 * m.rho;
            // gates: beams 10 m wide against the water, a tonne a metre for each tonne of water's thrust
            let gates = 2.0 * 1000.0 * hw * hw / 2.0 / 1000.0;
            let bh = build_hours(&m, kg);
            c.row("lock", lock, vec![(m.good, kg), (gate, gates)], 0.0, bh, vec![], Req::default(), Some(mi), None, format!("{} walls", m.name));
        }
        let passage = c.product("lock", format!("passage:{}", fmt(lift)), format!("a passage through a lock of {} m lift", fmt(lift)), vec![("lift_m", lift)]);
        let v = 600.0 * lift;
        c.row("lock", passage, vec![(water, v)], 0.0, (0.5, 0.0), vec![], Req::default(), None, Some(water), "summit water".into());
        c.row("lock", passage, vec![(pump, v)], 0.0, (0.5, 0.0), vec![], Req::default(), None, Some(pump), "water pumped back".into());
    }
}

// ------------------------------------------------------------------------------------------ the card

/// A structure on a way, as the way-finder hands it over.
#[derive(Clone, Debug)]
pub struct Structure {
    /// "viaduct", "bridge", "tunnel", "embankment", "cutting", "lock"
    pub kind: String,
    pub span_m: f64,
    pub height_m: f64,
    pub length_m: f64,
}

/// A way's physical quantities: what the seam between the way-finder and a card carries.
#[derive(Clone, Debug, Default)]
pub struct Way {
    /// "railway", "canal" or "road"
    pub mode: String,
    pub length_m: f64,
    pub climb_m: f64,
    pub fall_m: f64,
    pub earth_m3: f64,
    pub structures: Vec<Structure>,
}

/// What a card says of a way: its building, its upkeep left out, and the work of carrying a tonne over it
/// (both in hours), with a line for each part.
#[derive(Clone, Debug, Default)]
pub struct Priced {
    pub build_h: f64,
    pub per_tonne_h: f64,
    pub parts: Vec<(String, f64)>,
}

/// A good's price on a grid of one parameter, interpolated in the logarithm between grid points; infinite
/// beyond the last finite point (past the wall) and taken flat below the first.
pub fn on_grid(c: &dyn Fn(f64) -> f64, grid: &[f64], x: f64) -> f64 {
    if x <= grid[0] {
        return c(grid[0]);
    }
    for w in grid.windows(2) {
        if x <= w[1] {
            let (a, b) = (c(w[0]), c(w[1]));
            if !a.is_finite() || !b.is_finite() {
                return f64::INFINITY;
            }
            let t = (x.ln() - w[0].ln()) / (w[1].ln() - w[0].ln());
            return (a.ln() + t * (b.ln() - a.ln())).exp();
        }
    }
    f64::INFINITY
}

/// The card: prices a way from the menu's solved prices. `price(key)` reads a product's price.
pub fn card(m: &crate::menu::Menu, p: &[f64], world_g: f64, way: &Way, traffic_mt_total: f64) -> Priced {
    let price = |k: &str| m.good(k).map(|g| p[g]).unwrap_or(f64::INFINITY);
    let mut out = Priced::default();
    let line = match way.mode.as_str() {
        "railway" => price("prod:track:18"),
        "road" => price("prod:road:macadam"),
        _ => price("prod:canal_cut"),
    };
    // the line is worn by the traffic it carries (track and road are priced a metre a million tonnes)
    let lp = line * way.length_m * if way.mode == "canal" { 1.0 } else { traffic_mt_total };
    out.parts.push(("line".into(), lp));
    let ep = price("prod:earth_moved") * way.earth_m3;
    out.parts.push(("earth".into(), ep));
    for s in &way.structures {
        let v = match s.kind.as_str() {
            "viaduct" => on_grid(&|h| price(&format!("prod:viaduct:{}", fmt(h))), &H_GRID[2..], s.height_m) * s.length_m,
            "embankment" => on_grid(&|h| price(&format!("prod:embankment:{}", fmt(h))), &EARTH_H, s.height_m) * s.length_m,
            "cutting" => on_grid(&|h| price(&format!("prod:cutting:{}:soil", fmt(h))), &EARTH_H, s.height_m) * s.length_m,
            "tunnel" => price(&format!("prod:tunnel:sandstone:60:{}", fmt(at_or_above(&TUNNEL_LEN_KM, s.length_m / 1000.0)))) * s.length_m,
            "lock" => on_grid(&|h| price(&format!("prod:lock:{}", fmt(h))), &LOCK_LIFT, s.height_m),
            _ => {
                let span = at_or_above(&BRIDGE_SPANS, s.span_m);
                BRIDGE_KINDS.iter().map(|k| price(&format!("prod:bridge:{}:{k}", fmt(span)))).fold(f64::INFINITY, f64::min) * s.length_m
            }
        };
        out.parts.push((format!("{} {:.0} m", s.kind, s.height_m.max(s.span_m)), v));
    }
    out.build_h = out.parts.iter().map(|x| x.1).sum();
    // carrying a tonne: lifting it the climb (m g h) and rolling it the length, as work at the menu's price
    let crr = match way.mode.as_str() {
        "railway" => 0.002,
        "road" => 0.03,
        _ => 0.001,
    };
    let mj = (1000.0 * world_g * way.climb_m + crr * 1000.0 * world_g * way.length_m) / 0.3 / 1e6;
    out.per_tonne_h = mj * price("work");
    out
}
