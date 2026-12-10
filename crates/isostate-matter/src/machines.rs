//! Machines and works: furnaces and their linings, drawing dies and wire, cables
//! and power lines, vessels, boilers and pipes, tools and edges, engines and
//! motors, water wheels and windmills, light, and explosives.

use crate::capability::Req;
use crate::energy::{self, BANDS};
use crate::materials::{Mat, MatSpec, RouteSpec};
use crate::principles::{build_hours, key, Ctx};

fn req(keys: &[&str]) -> Req {
    Req { t_c: 0.0, keys: keys.iter().map(|k| key(k)).collect(), engine: 0.0 }
}

/// The furnace good for a process at a temperature: one tonne of charge treated at that band, its
/// lining worn (None at or below 1000 C, where a clamp or a kiln of common brick will do).
pub fn furnace_good(c: &mut Ctx, t_c: f64) -> Option<usize> {
    let band = energy::band_for(t_c)?;
    if band <= 1000 {
        return None;
    }
    c.b.m.good(&format!("prod:furnace:{band}"))
}

/// The kilograms of lining a tonne of charge wears (stated: steelworks wore 5 to 20 kg of refractory a
/// tonne of steel through the twentieth century).
pub const LINING_KG_T: f64 = 10.0;

/// Furnace linings, the recursion of heat: a furnace at a band is lined with a refractory that stands
/// it; each refractory is fired in a furnace of its own firing band, lined in turn. Ordinary kilns
/// (to 1000 C) need no lining good, so the ladder has a foot: brick fires in a clamp, firestone is
/// quarried, fireclay brick fires at 1200 C in firestone, silica and magnesite at 1450 and 1600 in
/// fireclay, alumina at 1750 in magnesite. Carbon stands 2800 C but burns in air: it lines only the
/// arc (with electricity).
pub fn write_furnaces(c: &mut Ctx) {
    for &band in BANDS.iter().filter(|&&b| b > 1000) {
        let prod = c.product("furnace", format!("furnace:{band}"), format!("a furnace's lining at {band} C, a tonne of charge"), vec![("band_c", band as f64)]);
        let refr: Vec<usize> = (0..c.p.mats.len()).filter(|&i| c.p.mats[i].family == "refractory").collect();
        for mi in refr {
            let m = c.p.mats[mi].clone();
            if m.t_max + 1e-9 < band as f64 || (m.key == "carbon_block" && band < 1800) {
                continue;
            }
            let keys: &[&str] = if m.key == "carbon_block" { &["electricity"] } else { &[] };
            let (l, p) = build_hours(&m, LINING_KG_T);
            let mut r = req(keys);
            r.t_c = band as f64;
            c.row("furnace", prod, vec![(m.good, LINING_KG_T)], 0.0, (l, p), vec![], r, Some(mi), None, format!("lined with {}", m.name));
        }
    }
}

/// The hardness classes of what is drawn or cut: (name, the hardest in the class, MPa).
pub const HARD_CLASSES: [(&str, f64); 3] = [("soft", 1000.0), ("medium", 2500.0), ("hard", 4000.0)];

pub fn hard_class(hv: f64) -> Option<usize> {
    HARD_CLASSES.iter().position(|c| hv <= c.1)
}

/// Dies for drawing wire, one good for each class of hardness: a die must be at least twice as hard as
/// the hardest wire of its class, and wears in proportion to the square of the ratio (stated: 2 kg of
/// die a tonne of wire where the die is just twice as hard).
pub fn write_dies(c: &mut Ctx) {
    for (ci, (cname, hv)) in HARD_CLASSES.iter().enumerate() {
        let prod = c.product("die", format!("die:{cname}"), format!("drawing dies for {cname} wire, a tonne drawn"), vec![("class", ci as f64)]);
        for mi in 0..c.p.mats.len() {
            let m = c.p.mats[mi].clone();
            if m.family != "metal" || m.hv < 2.0 * hv {
                continue;
            }
            let wear = 2.0 * (2.0 * hv / m.hv).powi(2);
            let (l, p) = build_hours(&m, wear);
            c.row("die", prod, vec![(m.good, wear)], 0.0, (l + 0.5, p), vec![], Req::default(), Some(mi), None, format!("dies of {}", m.name));
        }
    }
}

/// Wire as materials of its own: every ductile metal drawn cold through a die. Drawing raises its
/// strength (stated: by 1.3 + 2 x its carbon in per cent for steel, which is drawn after patenting,
/// and by 1.6 for the rest); the work is the flow stress times the log of a tenfold reduction in area,
/// at half efficiency; three unit operations a tonne.
pub fn write_wire_materials(c: &mut Ctx) {
    let n = c.p.mats.len();
    let work = c.need("work");
    for mi in 0..n {
        let m = c.p.mats[mi].clone();
        if m.family != "metal" || m.tens < 20.0 || m.key.starts_with("wire_") || m.key == "cast_iron" || m.key == "carbide" || m.key == "tool_steel" || m.key == "hss" {
            continue;
        }
        let carbon = if m.key.starts_with("steel_") { m.key[6..].parse::<f64>().unwrap_or(0.0) / 100.0 } else { 0.0 };
        let gain = if m.key.starts_with("steel_") { 1.3 + 2.0 * carbon } else { 1.6 };
        let Some(class) = hard_class(m.hv) else { continue };
        let mut spec = MatSpec { key: format!("wire_{}", m.key), name: format!("{} wire", m.name), family: "metal".into(), ..Default::default() };
        spec.made = "code".into();
        spec.comp = vec![];
        let atoms = c.b.m.goods[m.good].atoms.clone();
        let (g, _) = c.b.m.add_good(format!("mat:{}", spec.key), crate::menu::Good { name: spec.name.clone(), kind: crate::menu::Kind::Mix(vec![]), atoms });
        let wm = Mat { key: spec.key.clone(), name: spec.name.clone(), good: g, tens: m.tens * gain, bend: m.bend * gain, hv: m.hv * 1.3, work: m.work, pure: None,
            keys: m.keys.clone(), spec, ..m.clone() };
        let wi = c.p.mats.len();
        c.p.mat_index.insert(wm.key.clone(), wi);
        c.p.mat_of_good.insert(g, wi);
        c.p.mats.push(wm);
        let die = c.need(&format!("prod:die:{}", HARD_CLASSES[class].0));
        let flow_mj = m.tens * gain * 1e6 * 10f64.ln() / m.rho / 0.5 / 1e6;
        let (l, p) = crate::rules::Builder::hours(3.0, 1.0);
        let keys: &[&str] = if m.key == "tungsten" { &["tungsten_filament"] } else { &[] };
        c.make("material", format!("draw {} into wire", m.name), vec![(m.good, 1.03), (die, 0.001), (work, flow_mj)], vec![(g, 1.0)], (l, p), vec![], req(keys), Some(wi));
    }
}

pub fn write_early(c: &mut Ctx) {
    write_furnaces(c);
    write_blast_furnace(c);
}

/// The heights a blast furnace is written at, m.
pub const BF_HEIGHTS: [f64; 10] = [6.0, 9.0, 12.0, 15.0, 20.0, 25.0, 30.0, 40.0, 50.0, 70.0];

/// The blast furnace, where gravity meets fuel. Its burden (ore, flux and fuel, 1,800 kg/m3) presses on
/// the fuel at its foot with 0.4 of its weight (the blast's pressure carries the rest); a fuel crushed
/// to fines chokes the furnace, so the share of fuel lost to fines is that pressure over the fuel's
/// working strength (a tenth of its crushing strength: charcoal crushes at about 1.5 MPa, coke at about
/// 12), a self-use of fuel written in closed form, F / (1 - a), and a furnace past a = 1 cannot work.
/// A taller shaft meets the gas with more burden, so its fuel a tonne of iron falls as F0 (1 + 10 m / H)
/// (F0: 0.8 t of carbon cold blast, 0.5 hot); blowing through it takes 10 kPa a metre of burden on 3,500
/// m3 of air a tonne of carbon, at half efficiency. Stated round numbers, from the ironmasters'
/// handbooks' ranges (charcoal furnaces of 1750: 8 to 10 m and a tonne and a half of charcoal a tonne;
/// coke furnaces of 1900: 25 to 30 m and a tonne of coke).
pub fn write_blast_furnace(c: &mut Ctx) {
    let Some(ci) = c.p.mat_index.get("cast_iron").copied() else { return };
    let cast = c.p.mats[ci].good;
    let el = &c.d().el;
    let ec = el.idx("C");
    let fe = el.idx("Fe");
    let charcoal = crate::living::nat(c, "charcoal", "charcoal, in lumps", &[("C", 1.0)]);
    let coke = crate::living::nat(c, "coke", "coke, in lumps", &[("C", 1.0)]);
    let wood = c.need("min:wood (air-dry)");
    let coal = c.need("min:bituminous coal (dry and ash-free)");
    let want = c.b.m.goods[charcoal].atoms.clone();
    if let Ok(ins) = crate::materials::supply(c, &want, &[(wood, ec)]) {
        // a quarter of the wood's weight comes out as charcoal in a collier's clamp: the rest, and the
        // carbon beyond what the clamp keeps, goes up in smoke
        let mut ins = ins;
        ins[0].1 = 4.0;
        c.make("fuel", "burn wood to lump charcoal".into(), ins, vec![(charcoal, 1.0)], crate::rules::Builder::hours(16.0, 4.0), vec![], Req::new(400.0, &[]), None);
    }
    if let Ok(mut ins) = crate::materials::supply(c, &want, &[(coal, ec)]) {
        ins[0].1 *= 1.3;
        let h = c.b.heat(1000);
        ins.push((h, 2.0));
        c.make("fuel", "bake coal to lump coke".into(), ins, vec![(coke, 1.0)], crate::rules::Builder::hours(2.0, 1.3), vec![], Req::new(1000.0, &[key("coking")]), None);
    }
    let ore = c.need("min:hematite");
    let flux = c.need("min:calcite");
    let quartz = c.need("min:quartz");
    let esi = c.d().el.idx("Si");
    let air = c.need("air");
    let work = c.need("work");
    let lining = furnace_good(c, 1500.0);
    let g = c.g();
    let want = c.b.m.goods[cast].atoms.clone();
    for (fname, fuel, crush_mpa) in [("charcoal", charcoal, 1.5), ("coke", coke, 12.0)] {
        for (bname, f0, keys) in [("cold blast", 0.8, vec!["bellows"]), ("hot blast", 0.5, vec!["hot_blast"])] {
            for &hgt in BF_HEIGHTS.iter() {
                let a = 0.4 * 1800.0 * g * hgt / (0.1 * crush_mpa * 1e6);
                if a >= 1.0 {
                    continue;
                }
                let carbon_t = f0 * (1.0 + 10.0 / hgt) / (1.0 - a);
                let Ok(mut ins) = crate::materials::supply(c, &want, &[(ore, fe), (fuel, ec), (quartz, esi)]) else { continue };
                // the fuel beyond the iron's own carbon is burnt
                for x in ins.iter_mut() {
                    if x.0 == fuel {
                        x.1 = x.1.max(carbon_t);
                    }
                }
                ins.push((flux, 0.3));
                ins.push((air, carbon_t * 4.5));
                let blow_mj = carbon_t * 3500.0 * 10_000.0 * hgt / 0.5 / 1e6 / 1000.0;
                ins.push((work, blow_mj));
                if let Some(l) = lining {
                    ins.push((l, 1.0 / 1000.0 * 2.0));
                }
                let mut r = Req::new(1500.0, &[]);
                r.keys = keys.iter().map(|k| key(k)).collect();
                if fname == "coke" {
                    r.keys.push(key("coking"));
                }
                let row = c.make("material", format!("blast furnace {hgt} m, {fname}, {bname}"), ins, vec![(cast, 1.0)], crate::rules::Builder::hours(4.0, 1.0), vec![], r, Some(ci));
                if let Some(ri) = row {
                    if let Some(info) = c.p.info.get_mut(&ri) {
                        info.template = "blast furnace";
                    }
                }
            }
        }
    }
}

/// After the materials' own rows: dies, then wire (wire needs dies; dies need tool steel's rows to be priced,
/// not to exist).
pub fn write(c: &mut Ctx) {
    let _ = RouteSpec::default();
    let _ = &c;
}

pub fn write_wire(c: &mut Ctx) {
    write_dies(c);
    write_wire_materials(c);
}
