//! Machines and works: furnaces and their linings, drawing dies and wire, cables
//! and power lines, vessels, boilers and pipes, tools and edges, engines and
//! motors, water wheels and windmills, light, and explosives.

use std::f64::consts::PI;

use crate::capability::Req;
use crate::energy::{self, BANDS};
use crate::materials::{Mat, MatSpec, RouteSpec};
use crate::principles::{build_hours, key, Ctx};

fn req(keys: &[&str]) -> Req {
    Req { t_c: 0.0, keys: keys.iter().map(|k| key(k)).collect(), engine: 0.0, ..Req::default() }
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
        // carbon beyond what the clamp keeps, goes up in smoke; the colliers' hours as stage 1's charcoal
        // (rules::CHARCOAL_H_KG_WOOD, from Devereaux 2020 after Sim and Ridge)
        let mut ins = ins;
        ins[0].1 = 4.0;
        let (_, p) = crate::rules::Builder::hours(16.0, 4.0);
        c.make("fuel", "burn wood to lump charcoal".into(), ins, vec![(charcoal, 1.0)], (4.0 * crate::rules::CHARCOAL_H_KG_WOOD, p), vec![], Req::new(400.0, &[]), None);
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

/// The machines' templates, after the structures (a power line stands on poles; an engine needs a boiler).
pub fn write(c: &mut Ctx) {
    let _ = RouteSpec::default();
    write_lines(c);
    write_vessels(c);
    write_tools(c);
    write_pins(c);
    write_engines(c);
    write_water_and_wind(c);
    write_light(c);
    write_machinery(c);
    write_task_machines(c);
}

/// Configurations of a line: (key, megawatts, kilovolts, km, how laid).
pub const LINES: [(&str, f64, f64, f64, &str); 6] = [
    ("house", 0.003, 0.23, 0.02, "indoor"),
    ("town", 1.0, 10.0, 2.0, "buried"),
    ("county", 10.0, 33.0, 20.0, "overhead"),
    ("grid", 100.0, 132.0, 100.0, "overhead"),
    ("trunk", 1000.0, 400.0, 300.0, "overhead"),
    ("submarine", 1.0, 10.0, 50.0, "submarine"),
];

/// Wire and power lines: a current I = P / (sqrt 3 V) over a length L within a loss of 5 per cent, so a
/// conductor's area is P rho L / (0.05 V^2), or more where its current would heat it: 3 A/mm2 for copper,
/// in proportion to sqrt(copper's resistivity / its own) (2 A/mm2 buried, 1.5 indoors). Three
/// conductors. Overhead: poles every 60 m (timber, 300 kg) below 100 kV, lattice towers every 300 m above
/// (5 t of steel and half the conductors' weight in a span), and a string of insulator discs for each 15 kV
/// a phase, 5 kg each; a span hangs only if the wire holds its own sag (rho g s / (8 x 0.03) within its
/// design strength). Buried, indoor and under the sea: an insulating wall twice the voltage over the
/// insulation's strength (20 kV/mm), at least 1 mm; buried and submarine cables a sheath of lead 2 mm
/// thick, or of polyethylene once it is known; an insulation must stand 70 C (50 C under the sea, cooled).
pub fn write_lines(c: &mut Ctx) {
    let g = c.g();
    let conductors: Vec<usize> = (0..c.p.mats.len()).filter(|&i| c.p.mats[i].key.starts_with("wire_") && c.p.mats[i].resist < 1e-6 && c.p.mats[i].corrosion >= 0.35).collect();
    let insulators: Vec<usize> = (0..c.p.mats.len()).filter(|&i| {
        let m = &c.p.mats[i];
        m.insulates() && matches!(m.family.as_str(), "rubber" | "plastic" | "paper" | "fibre") && m.key != "latex"
    }).collect();
    let discs: Vec<usize> = ["porcelain", "glass", "glass_potash"].iter().filter_map(|k| c.p.mat_index.get(*k).copied()).collect();
    let pole = c.p.mat("softwood").map(|m| m.good);
    let tower = c.p.mat("steel_025").map(|m| m.good);
    let lead = c.p.mat("lead").map(|m| m.good);
    let pe = c.p.mat("polyethylene").map(|m| m.good);
    let rcu = 1.68e-8;
    for (lk, mw, kv, km, laid) in LINES {
        let prod = c.product("line", format!("line:{lk}"), format!("a km of {lk} line, {mw} MW at {kv} kV over {km} km"), vec![("mw", mw), ("kv", kv), ("km", km)]);
        let i_amp = mw * 1e6 / (3f64.sqrt() * kv * 1e3);
        for &ci in &conductors {
            let cm = c.p.mats[ci].clone();
            let a_loss = mw * 1e6 * cm.resist * km * 1000.0 / (0.05 * (kv * 1e3).powi(2));
            let j = match laid { "overhead" => 3.0, "buried" | "submarine" => 2.0, _ => 1.5 } * (rcu / cm.resist).sqrt() * 1e6;
            let area = a_loss.max(i_amp / j);
            let cond_kg = 3.0 * area * 1000.0 * cm.rho;
            let (l0, p0) = build_hours(&cm, cond_kg);
            if laid == "overhead" {
                let span = if kv < 100.0 { 60.0 } else { 300.0 };
                if cm.rho * g * span / (8.0 * 0.03) > cm.st() {
                    continue;
                }
                let poles = 1000.0 / span;
                let n_disc = (kv / 15.0).ceil();
                for &di in &discs {
                    let dm = c.p.mats[di].clone();
                    let mut ins = vec![(cm.good, cond_kg), (dm.good, poles * 3.0 * n_disc * 5.0)];
                    if kv < 100.0 {
                        if let Some(pg) = pole {
                            ins.push((pg, poles * 300.0));
                        }
                    } else if let Some(tg) = tower {
                        ins.push((tg, poles * (5000.0 + 0.5 * cond_kg / poles)));
                    }
                    c.row("line", prod, ins, 0.0, (l0 + poles * 5.0, p0), vec![], Req::default(), Some(ci), None,
                        format!("{} on {} insulators", cm.name, dm.name));
                }
            } else {
                let tmin = if laid == "submarine" { 50.0 } else { 70.0 };
                for &ii in &insulators {
                    let im = c.p.mats[ii].clone();
                    if im.t_max < tmin {
                        continue;
                    }
                    let t = (2.0 * kv / 20.0).max(1.0) / 1000.0;
                    let d = (4.0 * area / PI).sqrt();
                    let ins_kg = 3.0 * PI * (d + t) * t * 1000.0 * im.rho;
                    let mut ins = vec![(cm.good, cond_kg), (im.good, ins_kg)];
                    let mut keys: Vec<&str> = vec![];
                    if laid != "indoor" {
                        let sd = d * 3.0 + 6.0 * t;
                        if let Some(pg) = pe.filter(|_| im.key == "polyethylene") {
                            ins.push((pg, PI * sd * 0.003 * 1000.0 * 950.0));
                            keys.push("polyethylene");
                        } else if let Some(lg) = lead {
                            ins.push((lg, PI * sd * 0.002 * 1000.0 * 11340.0));
                        }
                    }
                    let (l1, p1) = build_hours(&im, ins_kg);
                    c.row("line", prod, ins, 0.0, (l0 + l1 + 20.0, p0 + p1), vec![], req(&keys), Some(ci), None, format!("{} in {}", cm.name, im.name));
                }
            }
        }
    }
}

/// Saturated steam's temperature at a pressure (MPa), C, from the steam tables; above the critical
/// point, the superheat of a supercritical boiler.
pub fn steam_c(p_mpa: f64) -> f64 {
    let t: [(f64, f64); 7] = [(0.1, 100.0), (0.15, 111.0), (0.3, 134.0), (1.0, 180.0), (2.0, 212.0), (10.0, 311.0), (25.0, 540.0)];
    for w in t.windows(2) {
        if p_mpa <= w[1].0 {
            let f = (p_mpa - w[0].0) / (w[1].0 - w[0].0);
            return w[0].1 + f.max(0.0) * (w[1].1 - w[0].1);
        }
    }
    540.0
}

pub const BOILER_P: [f64; 7] = [0.1, 0.15, 0.3, 1.0, 2.0, 10.0, 25.0];

/// Vessels, boilers and pipes: a wall pressure x diameter / (2 x strength), the strength the design
/// strength over a further 1.6 (the boiler codes' factor of 4.5 on tensile strength) and what is left of
/// it at the steam's temperature, a riveted seam holding 0.7 of the plate (1.0 once welded). A boiler a MW
/// of steam: 10 m2 of shell 1.5 m across and 30 m2 of tubes 50 mm across (at least 3 mm thick). A water
/// main 0.3 m across at a head of 60 m plus a surge of 100 m (rho c dv: a metre a second stopped), with 3
/// mm more for rust where a metal rusts. A chemical works' vessel at 20 MPa and 500 C, 1 m across.
pub fn write_vessels(c: &mut Ctx) {
    let g = c.g();
    let metals: Vec<usize> = (0..c.p.mats.len()).filter(|&i| {
        let m = &c.p.mats[i];
        m.family == "metal" && m.tens >= 100.0 && !m.key.starts_with("wire_") && !matches!(m.key.as_str(), "carbide" | "tool_steel" | "hss")
    }).collect();
    for &p in BOILER_P.iter() {
        let tc = steam_c(p);
        let prod = c.product("boiler", format!("boiler:{p}"), format!("a boiler at {p} MPa ({tc:.0} C), a MW of steam"), vec![("mpa", p), ("steam_c", tc)]);
        for &mi in &metals {
            let m = c.p.mats[mi].clone();
            let s = m.st() / 1.6 * m.at_temp(tc);
            if s <= 0.0 {
                continue;
            }
            for (seam, eff, keys) in [("riveted", 0.7, vec![]), ("welded", 1.0, vec!["welding"])] {
                let ts = p * 1e6 * 1.5 / (2.0 * s * eff);
                let tt = (p * 1e6 * 0.05 / (2.0 * s)).max(0.003);
                let kg = m.rho * (10.0 * ts + 30.0 * tt);
                c.row("boiler", prod, vec![(m.good, kg)], 0.0, build_hours(&m, kg), vec![], req(&keys), Some(mi), None, format!("{} boiler, {seam}", m.name));
            }
        }
    }
    let main = c.product("pipe", "pipe:water_main".into(), "a metre of water main 0.3 m across at a head of 60 m".into(), vec![]);
    let pipes: Vec<usize> = (0..c.p.mats.len()).filter(|&i| {
        let m = &c.p.mats[i];
        (m.family == "metal" && m.tens >= 5.0 && !m.key.starts_with("wire_") && !matches!(m.key.as_str(), "carbide" | "tool_steel" | "hss"))
            || matches!(m.key.as_str(), "hardwood" | "reinforced_concrete" | "pvc" | "polyethylene")
    }).collect();
    let pr = 1000.0 * g * (60.0 + 100.0);
    for &mi in &pipes {
        let m = c.p.mats[mi].clone();
        let s = m.st();
        if s <= 0.0 {
            continue;
        }
        let rust = if m.family == "metal" && m.corrosion < 0.5 { 0.003 } else { 0.0 };
        let t = pr * 0.3 / (2.0 * s) + rust;
        let t = if m.key == "hardwood" { t.max(0.08) } else { t };
        let kg = PI * (0.3 + t) * t * m.rho;
        c.row("pipe", main, vec![(m.good, kg)], 0.0, build_hours(&m, kg), vec![], Req::default(), Some(mi), None, format!("{} main", m.name));
    }
    let vessel = c.product("vessel", "vessel:20mpa".into(), "a metre of pressure vessel 1 m across at 20 MPa and 500 C".into(), vec![]);
    for &mi in &metals {
        let m = c.p.mats[mi].clone();
        let s = m.st() / 1.6 * m.at_temp(500.0);
        if s <= 0.0 {
            continue;
        }
        let t = 20e6 * 1.0 / (2.0 * s);
        let kg = PI * (1.0 + t) * t * m.rho;
        c.row("vessel", vessel, vec![(m.good, kg)], 0.0, build_hours(&m, kg), vec![], Req::default(), Some(mi), None, format!("{} vessel", m.name));
    }
}

/// Pins, a kilogram, from brass wire (20 December 2026; docs/designs/supply.md's ruler of a lone hand against a
/// small works). Adam Smith, The Wealth of Nations (1776), book I, chapter 1, read 20 December 2026 at the
/// Library of Economics and Liberty: a workman "not educated to this business" "could scarce, perhaps, with his
/// utmost industry, make one pin in a day, and certainly could not make twenty"; in "a small manufactory of this
/// kind where ten men only were employed" they "could, when they exerted themselves, make among them about
/// twelve pounds of pins in a day", and "there are in a pound upwards of four thousand pins of a middling size".
/// At the hand file's day of ten hours (Rankine 1858): one hand at twenty pins a day, the most Smith allows him,
/// 4,409 hours a kilogram, a hand's way; ten men's hundred hours for twelve pounds, 18.4 hours a kilogram, which
/// needs the manufactory's division of the trade into "about eighteen distinct operations" (`manufactory`), no
/// craft of a hearth. Smith's ten men drew their own wire; here the wire is bought, its drawing a row of its own
/// (0.1 hours a kilogram), so the works' hours count it twice. The pins' whitening with tin is left out: Smith
/// names it and gives no amount. English pins were of brass (from memory). No good of the game's is a pin.
pub fn write_pins(c: &mut Ctx) {
    let Some(wire) = c.p.mat("wire_brass").map(|m| m.good) else { return };
    let pin = c.product("pin", "pin".into(), "pins, a kg".into(), vec![]);
    let lb = crate::draught::LB_KG;
    let lone = 10.0 / (20.0 / 4000.0 * lb);
    let ten = 10.0 * 10.0 / (12.0 * lb);
    c.row("pin", pin, vec![(wire, 1.0)], 0.0, (lone, 0.0), vec![], Req::default(), None, None, "pins made by one hand".into());
    // the works' plant estimated at a fifth of its hours, as the living rows' (living.rs, `h`): Smith says the ten
    // were "indifferently accommodated with the necessary machinery" and gives no bill
    c.row("pin", pin, vec![(wire, 1.0)], 0.0, (ten, 0.2 * ten), vec![], req(&["manufactory"]), None, None, "pins made in a small manufactory".into());
}

/// Tools and edges: an edge must be harder than what it cuts.
/// - An axe's or a saw's edge, a year of cutting wood (oak: 450 MPa): an edge at least one and a half
///   times as hard, worn at 2 kg x (450 / its hardness)^2 a year, forged at the axe's hours.
/// - Machining, a kilogram cut from a metal of a class of hardness: a tool at least two and a half times as
///   hard as the class's hardest; it cuts faster the hotter it keeps its edge (in proportion to its highest
///   service temperature over 200 C: carbon tool steel one, high-speed steel three, carbide four and a
///   half), an hour a kilogram at that pace for a medium metal, half for soft, twice for hard; it wears
///   0.002 kg x (the class's hardness / its own)^2 a kilogram cut.
/// - An implement for a year (a spade, a scythe, a plough's share): 3 kg of it, lasting 3 x sqrt(hardness /
///   1,500 MPa) years, half that if it is brittle (pulls at less than half what it crushes at).
///   The smith and the powered shop take the separate hours of the mattock survey in machines.toml.
pub fn write_tools(c: &mut Ctx) {
    let tools = machines_file().tools;
    let work = c.need("work");
    let edge = c.product("tool", "edge:wood".into(), "an edge cutting wood for a year".into(), vec![]);
    let implement = c.product("tool", "implement".into(), "an implement for a year".into(), vec![]);
    for mi in 0..c.p.mats.len() {
        let m = c.p.mats[mi].clone();
        if m.key.starts_with("wire_") {
            continue;
        }
        if m.family == "metal" && m.hv >= 1.5 * 450.0 && m.tens >= 20.0 {
            let wear = 2.0 * (450.0 / m.hv).powi(2);
            let h = tools.edge_h_per_kg * wear;
            c.row("tool", edge, vec![(m.good, wear)], 0.0, (h, 0.5 * h), vec![], Req::default(), Some(mi), None, format!("{} edge", m.name));
        }
        if (m.family == "metal" && m.tens >= 20.0) || m.key == "hardwood" {
            let brittle = m.tens < 0.5 * m.comp;
            let life = 3.0 * (m.hv / 1500.0).sqrt() * if brittle { 0.5 } else { 1.0 };
            let kg = 3.0 / life;
            // The iron mattock tells us nothing about carving wood. Keep the old allowance there.
            let hours = if m.family == "metal" {
                let h = tools.hand_h_per_kg * kg;
                (h, 0.5 * h)
            } else {
                let (l, p) = build_hours(&m, kg);
                (l * 4.0, p)
            };
            c.row("tool", implement, vec![(m.good, kg)], 0.0, hours, vec![], Req::default(), Some(mi), None, format!("{} implement", m.name));
            if m.key == "steel_045" {
                // The factory's medium-carbon stock, with the same wear. Estimate the hammer's work
                // as in wire drawing: one unit of strain at the metal's strength (MPa = MJ/m³),
                // half the drive's work reaching the stock. The survey measured time, not energy.
                let mj = kg * m.tens / m.rho / 0.5;
                let h = tools.powered_h_per_kg * kg;
                let hammer = Req { engine: 0.08, ..req(&["steam_engine", "high_pressure"]) }; // compound engine (energy::ENGINES)
                c.row("tool", implement, vec![(m.good, kg), (work, mj)], 0.0, (h, 0.5 * h), vec![], hammer,
                    Some(mi), None, format!("{} implement by power hammer", m.name));
            }
        }
    }
    for (ci, (cname, chv)) in HARD_CLASSES.iter().enumerate() {
        let prod = c.product("tool", format!("machining:{cname}"), format!("a kilogram cut from a {cname} metal"), vec![("class", ci as f64)]);
        let pace = [0.5, 1.0, 2.0][ci];
        for mi in 0..c.p.mats.len() {
            let m = c.p.mats[mi].clone();
            if m.family != "metal" || m.hv < 2.5 * chv || m.key.starts_with("wire_") {
                continue;
            }
            let speed = ((m.t_max - 20.0) / 180.0).max(0.2);
            let wear = 0.002 * (chv / m.hv).powi(2);
            c.row("tool", prod, vec![(m.good, wear)], 0.0, (pace / speed, 0.5 * pace / speed), vec![], Req::default(), Some(mi), None, format!("cut with {}", m.name));
        }
    }
}

/// Engines (each its own good, a MJ of work, beside stage 1's capital-free work): steam engines by
/// pressure, taking a boiler (a MW of steam per MW of steam raised, for 25 years of 4,000 hours) and a
/// body (kg a kW for 25 years), heat at a band 100 C above the steam, their efficiency a share of the
/// Carnot limit between the steam and 40 C; internal combustion engines on refined fuel; dynamos and
/// motors of wire, iron, a magnet and an insulation.
pub fn write_engines(c: &mut Ctx) {
    let work_steam = c.product("engine", "work:steam".into(), "a MJ of work from a stationary steam engine".into(), vec![]);
    let life_mj_kw = 25.0 * 4000.0 * 3.6;
    // (name, pressure, share of Carnot, body kg a kW, hours a MJ, keys)
    let types: [(&str, f64, f64, f64, f64, &[&str]); 6] = [
        ("atmospheric (Newcomen)", 0.1, 0.06, 3000.0, 0.1, &["steam_engine"]),
        ("separate condenser (Watt)", 0.15, 0.17, 1500.0, 0.04, &["watt"]),
        ("high pressure", 1.0, 0.3, 300.0, 0.01, &["high_pressure"]),
        ("compound", 2.0, 0.45, 150.0, 0.004, &["compound"]),
        ("turbine", 10.0, 0.55, 10.0, 2e-4, &["turbine"]),
        ("supercritical turbine", 25.0, 0.65, 8.0, 1.5e-4, &["supercritical"]),
    ];
    let bodies: Vec<usize> = ["cast_iron", "wrought_iron", "steel_025", "stainless"].iter().filter_map(|k| c.p.mat_index.get(*k).copied()).collect();
    for (name, p, share, body, hrs, keys) in types {
        let tc = steam_c(p) + if p >= 10.0 { 190.0 } else { 0.0 };
        let carnot = 1.0 - 313.15 / (tc + 273.15);
        let eta = carnot * share;
        let band = energy::band_for(tc + 100.0).unwrap_or(800);
        let heat = c.b.heat(band);
        let boiler = c.need(&format!("prod:boiler:{p}"));
        for &bi in &bodies {
            let bm = c.p.mats[bi].clone();
            if bm.at_temp(tc) <= 0.0 {
                continue;
            }
            let body_kg = body / life_mj_kw / eta;
            let boil = 1.0 / eta / 3.6e8;
            c.row("engine", work_steam, vec![(heat, 1.0 / eta), (boiler, boil), (bm.good, body_kg)], 0.0, (hrs, hrs), vec![], req(keys), Some(bi), Some(boiler),
                format!("{name} engine of {} at {:.0} per cent", bm.name, eta * 100.0));
        }
    }
    let work_ic = c.product("engine", "work:ic".into(), "a MJ of work from an internal combustion engine".into(), vec![]);
    for (name, fuel, eta, kg_kw, life_h, keys) in [("petrol", "cpd:C8H18", 0.25, 4.0, 3000.0, vec!["ic_engine"]), ("diesel", "cpd:C16H34", 0.38, 8.0, 10000.0, vec!["diesel"])] {
        let Some(f) = c.good(fuel) else { continue };
        for bk in ["cast_iron", "steel_025", "duralumin"] {
            let Some(bi) = c.p.mat_index.get(bk).copied() else { continue };
            let bm = c.p.mats[bi].clone();
            let kg = kg_kw * if bk == "duralumin" { 0.5 } else { 1.0 } / (life_h * 3.6);
            c.row("engine", work_ic, vec![(f, 1.0 / eta / 44.0), (bm.good, kg)], 0.0, (0.002, 0.002), vec![], req(&keys), Some(bi), None, format!("{name} engine of {}", bm.name));
        }
    }
    // light engines for carriage: a kW of engine, its mass a kW stated by kind (carriage.rs reads it)
    for (k, kg_kw, keys) in LIGHT_ENGINES {
        let prod = c.product("engine", format!("light_engine:{k}"), format!("a kW of light {k} engine"), vec![("kg_kw", kg_kw)]);
        for bk in ["cast_iron", "steel_025", "duralumin", "stainless", "titanium_alloy", "mithril"] {
            let Some(bi) = c.p.mat_index.get(bk).copied() else { continue };
            let bm = c.p.mats[bi].clone();
            if k == "jet" && bm.t_max < 600.0 {
                continue;
            }
            let (l, p) = build_hours(&bm, kg_kw);
            c.row("engine", prod, vec![(bm.good, kg_kw)], 0.0, (l * 3.0, p), vec![], req(keys), Some(bi), None, format!("{k} engine of {}", bm.name));
        }
    }
    // dynamos and motors: a kW of machine weighs 1 / (0.05 (B / 1 T) sqrt((T - 40) / 50)) kg, B the field
    // (1.2 T with an iron electromagnet, which takes 3 per cent of the power to excite; a permanent magnet's
    // remanence sqrt(4 mu0 BHmax)), T the insulation's highest temperature; 30 per cent of it wire, 50
    // per cent iron, 10 per cent magnet (or iron), 5 insulation, 5 a cast-iron frame
    let dynamo = c.product("engine", "electricity:dynamo".into(), "a MJ of electricity from a dynamo".into(), vec![]);
    let motor = c.product("engine", "work:motor".into(), "a MJ of work from an electric motor".into(), vec![]);
    let work = c.need("work");
    let elec = c.need("electricity");
    let wires: Vec<usize> = ["wire_copper", "wire_aluminium", "wire_iron"].iter().filter_map(|k| c.p.mat_index.get(*k).copied()).collect();
    let mut fields: Vec<(Option<usize>, f64, f64)> = vec![(None, 1.2, 0.03)];
    for k in ["steel_magnet", "alnico", "ferrite_magnet", "ndfeb"] {
        if let Some(mi) = c.p.mat_index.get(k).copied() {
            let b = (4.0 * 4.0e-7 * PI * c.p.mats[mi].bh * 1000.0).sqrt();
            fields.push((Some(mi), b, 0.0));
        }
    }
    let insul: Vec<usize> = ["cotton", "silk", "paper", "natural_rubber", "pvc", "nylon", "glass_wool"].iter().filter_map(|k| c.p.mat_index.get(*k).copied()).collect();
    let iron = c.p.mat("wrought_iron").map(|m| m.good);
    let frame = c.p.mat("cast_iron").map(|m| m.good);
    for &wi in &wires {
        for &(fm, b, excite) in &fields {
            for &ii in &insul {
                let im = c.p.mats[ii].clone();
                if im.t_max <= 60.0 {
                    continue;
                }
                let kw_kg = 0.05 * b * ((im.t_max - 40.0) / 50.0).sqrt();
                let kg_kw = 1.0 / kw_kg;
                let per_mj = kg_kw / (20.0 * 4000.0 * 3.6);
                let wm = c.p.mats[wi].clone();
                let loss = 0.04 * (wm.resist / 1.68e-8).sqrt() + excite;
                let eta = (0.98 - loss).max(0.5);
                let mut ins = vec![(wm.good, 0.3 * per_mj), (im.good, 0.05 * per_mj)];
                if let Some(ig) = iron {
                    ins.push((ig, if fm.is_some() { 0.5 } else { 0.6 } * per_mj));
                }
                if let Some(fg) = frame {
                    ins.push((fg, 0.05 * per_mj));
                }
                let mut keys = vec!["electricity"];
                if let Some(mi) = fm {
                    ins.push((c.p.mats[mi].good, 0.1 * per_mj));
                    keys.clear();
                    keys.push("electricity");
                }
                let label = format!("{} wound in {}, field of {}", wm.name, im.name, fm.map(|m| c.p.mats[m].name.clone()).unwrap_or("an electromagnet".into()));
                let mut di = ins.clone();
                di.push((work, 1.0 / eta));
                c.row("engine", dynamo, di, 0.0, (1e-4, 1e-4), vec![], req(&keys), Some(fm.unwrap_or(wi)), None, format!("dynamo of {label}"));
                let mut mo = ins;
                mo.push((elec, 1.0 / eta));
                c.row("engine", motor, mo, 0.0, (1e-4, 1e-4), vec![], req(&keys), Some(fm.unwrap_or(wi)), None, format!("motor of {label}"));
            }
        }
    }
}

/// Light engines for carriage: (kind, kg a kW, keys).
pub const LIGHT_ENGINES: [(&str, f64, &[&str]); 3] = [("steam", 8.0, &["steam_engine", "high_pressure"]), ("petrol", 1.2, &["ic_engine"]), ("jet", 0.2, &["jet"])];

/// Water wheels and turbines at a head H, wind mills and turbines: a MJ of work. Falling water gives
/// rho g H a cubic metre; for a power the flow is P / (rho g H eta), and the machine's size goes with the
/// flow: a wheel 20 t for each m3/s, a turbine 2 t, so its mass a kW is in proportion to 1 / (g H). The
/// wind gives half rho_air v^3 a square metre swept, so a mill's sails for a kW are in proportion to 1 /
/// rho_air: a mill's frame 30 kg of timber and 1 m2 of canvas for each 2 m2 swept, a turbine 15 kg of
/// steel. Machines last 30 years of 4,000 hours.
pub fn write_water_and_wind(c: &mut Ctx) {
    let g = c.g();
    let d = c.d();
    let hydro = c.b.m.add_site("falling water", None, "t m a year");
    let wind = c.b.m.add_site("wind", None, "m2 swept a year");
    let life_mj_kw = 30.0 * 4000.0 * 3.6;
    let canvas = c.need("prod:canvas");
    for &head in [2.0, 10.0, 50.0, 300.0].iter() {
        let prod = c.product("water", format!("work:water:{}", fmt(head)), format!("a MJ of work from water falling {} m", fmt(head)), vec![("head_m", head)]);
        for (kind, eta, t_per_m3s, mats, keys) in [("wheel", 0.6, 20_000.0, vec!["softwood", "hardwood", "cast_iron", "wrought_iron"], vec![]),
            ("turbine", 0.9, 2_000.0, vec!["cast_iron", "steel_025", "stainless"], vec!["turbine"])] {
            if kind == "wheel" && head > 15.0 {
                continue;
            }
            let kg_kw = t_per_m3s / (1000.0 * g * head * eta);
            for mk in mats {
                let Some(mi) = c.p.mat_index.get(mk).copied() else { continue };
                let m = c.p.mats[mi].clone();
                let kg = kg_kw / life_mj_kw;
                c.row("water", prod, vec![(m.good, kg)], 0.0, (5e-4, 1e-3), vec![(hydro, 1.0 / (energy::hydro_mj_per_unit(d) * eta))], req(&keys), Some(mi), None,
                    format!("{kind} of {}", m.name));
            }
        }
    }
    let prod = c.product("wind", "work:wind".into(), "a MJ of work from the wind".into(), vec![]);
    let pa = energy::wind_mj_per_m2_year(d);
    for (kind, cp, mats, keys) in [("windmill", 0.3, vec![("softwood", 30.0)], vec![]), ("wind turbine", 0.45, vec![("steel_025", 15.0), ("duralumin", 8.0)], vec!["electricity"])] {
        let m2_per_mj = 1.0 / (pa * cp);
        for (mk, kg_m2) in mats {
            let Some(mi) = c.p.mat_index.get(mk).copied() else { continue };
            let m = c.p.mats[mi].clone();
            let mut ins = vec![(m.good, kg_m2 * m2_per_mj / 30.0)];
            if kind == "windmill" {
                ins.push((canvas, 0.5 * m2_per_mj / 10.0));
            }
            c.row("wind", prod, ins, 0.0, (5e-4, 1e-3), vec![(wind, m2_per_mj)], req(&keys), Some(mi), None, format!("{kind} of {}", m.name));
        }
    }
}

fn fmt(x: f64) -> String {
    if x == x.round() { format!("{x:.0}") } else { format!("{x}") }
}

/// Light: a thousand lumen-hours. Each way of making light has its efficacy (lumens a watt, of heat for a
/// flame, of electricity for a lamp: tallow candle 0.1, wax 0.13, whale oil in a wick lamp 0.1 and in an
/// Argand lamp 0.25, paraffin 0.3, a gas flame 0.2 and a mantle 1.5, a carbon filament 2.5, tungsten 12,
/// a fluorescent tube 60, an LED 100), so a thousand lumen-hours burn 3.6 / efficacy MJ of fuel or
/// electricity; a lamp, bulb or tube is spread over its life.
pub fn write_light(c: &mut Ctx) {
    let prod = c.product("light", "light".into(), "light, a thousand lumen-hours".into(), vec![]);
    let mj = |eff: f64| 3.6 / eff;
    let mut flames: Vec<(&str, &str, f64, f64, Vec<&str>, Vec<(&str, f64)>)> = vec![
        ("tallow candle", "nat:tallow", 38.0, 0.1, vec![], vec![("mat:cotton", 0.01)]),
        ("beeswax candle", "nat:beeswax", 39.0, 0.13, vec![], vec![("mat:cotton", 0.01)]),
        ("paraffin wax candle", "cpd:C30H62", 43.0, 0.13, vec!["refinery"], vec![("mat:cotton", 0.01)]),
        ("whale oil lamp", "nat:whale_oil", 39.0, 0.1, vec![], vec![("mat:brass", 0.0005)]),
        ("whale oil in an Argand lamp", "nat:whale_oil", 39.0, 0.25, vec!["argand"], vec![("mat:brass", 0.001), ("mat:glass_potash", 0.001)]),
        ("paraffin lamp", "cpd:C12H26", 43.0, 0.3, vec!["refinery"], vec![("mat:brass", 0.001), ("mat:glass", 0.001)]),
        ("gas flame", "cpd:CH4", 50.0, 0.2, vec!["gas_light"], vec![("mat:wrought_iron", 0.002)]),
        ("gas mantle", "cpd:CH4", 50.0, 1.5, vec!["gas_light", "gas_mantle"], vec![("mat:wrought_iron", 0.002), ("cpd:ThO2", 0.00005)]),
    ];
    for (name, fuel, lhv, eff, keys, extra) in flames.drain(..) {
        let Some(f) = c.good(fuel) else { continue };
        let mut ins = vec![(f, mj(eff) / lhv)];
        for (k, q) in extra {
            if let Some(g) = c.good(k) {
                ins.push((g, q));
            }
        }
        c.row("light", prod, ins, 0.0, (0.002, 0.0), vec![], req(&keys), c.p.mat_of_good.get(&f).copied(), None, name.into());
    }
    let elec = c.need("electricity");
    // (name, efficacy, bulb's life in hours, lumens a bulb, the bulb's parts in kg, keys)
    let lamps: Vec<(&str, f64, f64, f64, Vec<(&str, f64)>, Vec<&str>)> = vec![
        ("carbon filament", 2.5, 1000.0, 50.0, vec![("mat:glass", 0.03), ("el:C", 0.0002), ("mat:brass", 0.005)], vec!["carbon_filament", "electricity"]),
        ("tungsten filament", 12.0, 1000.0, 800.0, vec![("mat:glass", 0.03), ("mat:wire_tungsten", 0.00002), ("mat:brass", 0.005)], vec!["tungsten_filament", "electricity"]),
        ("fluorescent tube", 60.0, 10000.0, 2500.0, vec![("mat:glass", 0.25), ("el:Hg", 0.00001), ("cpd:Y2O3", 0.002), ("mat:aluminium", 0.02)], vec!["fluorescent", "electricity"]),
        ("light-emitting diode", 100.0, 25000.0, 800.0, vec![("el:Ga", 0.000001), ("cpd:Al2O3", 0.00001), ("mat:silicon_electronic", 0.00002), ("mat:aluminium", 0.02),
            ("mat:wire_copper", 0.002)], vec!["led", "electricity"]),
    ];
    for (name, eff, life, lumens, parts, keys) in lamps {
        let bulbs = 1000.0 / (lumens * life);
        let mut ins = vec![(elec, mj(eff))];
        for (k, q) in parts {
            if let Some(g) = c.good(k) {
                ins.push((g, q * bulbs));
            }
        }
        c.row("light", prod, ins, 0.0, (0.5 * bulbs, 0.5 * bulbs), vec![], req(&keys), None, None, name.into());
    }
}

pub fn write_wire(c: &mut Ctx) {
    write_dies(c);
    write_wire_materials(c);
}

// ---------------------------------------------------------------------------------------------------------
// Machinery as a template, and the machines that take tasks (data/machines.toml, docs/designs/matter-machines.md).
// Both are written last of this module's templates and make only new products, which no row before them
// takes, so no price written before them moves.

/// The kinds of machinery, `prod:machinery:<kind>`, as first written and kept: later pieces add kinds and never
/// rename one. `general` stands for the game's machinery good.
pub const MACHINERY_KINDS: [&str; 5] = ["mill_gearing", "textile_frame", "machine_tool", "winding_set", "general"];

#[derive(Clone, Debug, serde::Deserialize)]
pub struct Metal {
    /// kilograms of metal taken for a kilogram of good casting or forging
    pub metal: f64,
    /// worker-hours for shaping a kilogram of the finished part
    pub hours_per_kg: f64,
}

#[derive(Clone, Debug, serde::Deserialize)]
pub struct Tools {
    pub hand_h_per_kg: f64,
    pub powered_h_per_kg: f64,
    pub edge_h_per_kg: f64,
}

/// A kind of machinery: a kilogram of it, by its parts (data/machines.toml's head says what each is).
#[derive(Clone, Debug, serde::Deserialize)]
pub struct MachineryKind {
    pub key: String,
    pub name: String,
    pub cast: f64,
    pub forged: f64,
    pub chips: f64,
    pub bearings: f64,
    pub belts: f64,
    pub fit_h: f64,
    pub timber: f64,
    #[serde(default)]
    pub src: Vec<String>,
    #[serde(default)]
    pub est: String,
}

/// A part matter does not write by this stage, written as its nearest materials and hours.
#[derive(Clone, Debug, serde::Deserialize)]
pub struct Part {
    pub key: String,
    /// the invention that would stand for it once the compile orders the layers
    pub invention: String,
    pub bill: Vec<(String, f64)>,
    pub hours: f64,
    pub reason: String,
}

/// A machine that takes tasks: one built and erected, `prod:machine:<key>`, and what the tasks rule needs of it.
#[derive(Clone, Debug, serde::Deserialize)]
pub struct TaskMachine {
    pub key: String,
    /// the game's use it stands for (data/tasks.toml's name); a machine before 1901 names the nearest use
    #[serde(rename = "use")]
    pub use_: String,
    pub name: String,
    /// haul, tend, clerk, judge or presence
    pub class: String,
    /// where it works, in data/tasks.toml's words
    pub on: Vec<String>,
    /// the year history shows it at work
    pub found: i32,
    /// what one did when found, as its source says
    pub did: String,
    /// the hands of its class one machine did the work of when found, before its own minders
    pub hands: f64,
    pub life: f64,
    pub kw: f64,
    /// energy goods a month, MJ (or, rented, its own product a month)
    pub run: Vec<(String, f64)>,
    /// worker-months a month
    pub minders: f64,
    /// priced for the table only: matter already writes this work as keyed rows
    pub keyed: bool,
    /// no plant: its product is a month of the thing, rented
    #[serde(default)]
    pub rented: bool,
    /// the source gives the whole machine's mass
    #[serde(default)]
    pub mass_sourced: bool,
    pub bill: Vec<(String, f64)>,
    pub erect_h: f64,
    #[serde(default)]
    pub keys: Vec<String>,
    #[serde(default)]
    pub src: Vec<String>,
    #[serde(default)]
    pub est: String,
}

impl TaskMachine {
    /// Its product's key.
    pub fn product(&self) -> String {
        format!("prod:machine:{}", self.key)
    }
}

/// The crate's file of machinery and machines.
#[derive(Clone, Debug, serde::Deserialize)]
pub struct MachinesFile {
    pub tools: Tools,
    pub casting: Metal,
    pub forging: Metal,
    pub kind: Vec<MachineryKind>,
    #[serde(default)]
    pub part: Vec<Part>,
    pub machine: Vec<TaskMachine>,
}

/// data/machines.toml, read.
pub fn machines_file() -> MachinesFile {
    toml::from_str(include_str!("../data/machines.toml")).expect("machines.toml")
}

/// The table of machines that take tasks, for matter-labour: each with its use, class, places, year found,
/// what it did, life, run, minders and bill (its price is `prod:machine:<key>`'s at a year's prices).
pub fn table() -> Vec<TaskMachine> {
    machines_file().machine
}

/// A material by key, or None (a world without it).
fn mat_of(c: &Ctx, key: &str) -> Option<crate::materials::Mat> {
    c.p.mat(key).cloned()
}

/// Machinery as a template: `prod:machinery:<kind>`, a kilogram of finished machinery, from castings (cast iron
/// with its loss, the cupola's iron already in mat:cast_iron, moulded at the foundry's hours),
/// forgings (wrought iron or steel of 0.25 per cent carbon, with their loss, smithed at the forge's hours),
/// the kilograms machined away (prod:machining:* by the hardness of what is cut), bearings of bronze or brass,
/// belts of leather, a timber frame where the kind may have one, and the hours of fitting and erecting. No
/// engine: an engine's body is in matter's work rows. Each kind's rows: iron or timber frame, wrought or steel
/// forgings, bronze or brass bearings; the timber frame is a row the capability allows from 1750, never a date.
pub fn write_machinery(c: &mut Ctx) {
    let f = machines_file();
    let (Some(ci), Some(lea), Some(wood)) = (mat_of(c, "cast_iron"), mat_of(c, "leather"), mat_of(c, "hardwood")) else { return };
    let forges: Vec<crate::materials::Mat> = ["wrought_iron", "steel_025"].iter().filter_map(|k| mat_of(c, k)).collect();
    let bears: Vec<crate::materials::Mat> = ["bronze", "brass"].iter().filter_map(|k| mat_of(c, k)).collect();
    // a frame of equal stiffness at the same depth weighs in proportion to density over Young's modulus
    let wood_per_cast = (wood.rho / wood.young) / (ci.rho / ci.young);
    for k in &f.kind {
        let prod = c.product("machinery", format!("machinery:{}", k.key), format!("a kilogram of {}", k.name),
            vec![("cast", k.cast), ("forged", k.forged), ("chips", k.chips)]);
        let frames: Vec<f64> = if k.timber > 0.0 { vec![0.0, k.timber] } else { vec![0.0] };
        for &tim in &frames {
            let cast_kg = k.cast * (1.0 - tim);
            let wood_kg = k.cast * tim * wood_per_cast;
            for fm in &forges {
                for bm in &bears {
                    let metal = cast_kg + k.forged;
                    let chips_cast = if metal > 0.0 { k.chips * cast_kg / metal } else { 0.0 };
                    let chips_forged = k.chips - chips_cast;
                    let cut_cast = c.need(&format!("prod:machining:{}", HARD_CLASSES[hard_class(ci.hv).unwrap_or(2)].0));
                    let cut_forged = c.need(&format!("prod:machining:{}", HARD_CLASSES[hard_class(fm.hv).unwrap_or(2)].0));
                    let mut ins = vec![(ci.good, cast_kg * f.casting.metal), (fm.good, k.forged * f.forging.metal), (bm.good, k.bearings), (lea.good, k.belts),
                        (wood.good, wood_kg)];
                    if cut_cast == cut_forged {
                        ins.push((cut_cast, k.chips));
                    } else {
                        ins.push((cut_cast, chips_cast));
                        ins.push((cut_forged, chips_forged));
                    }
                    // Charge only for good parts. The extra metal lost to scale and scrap is in the inputs.
                    let shaping = cast_kg * f.casting.hours_per_kg + k.forged * f.forging.hours_per_kg;
                    let h = shaping + build_hours(&wood, wood_kg).0 + k.fit_h;
                    let hours = (h, 0.5 * h);
                    let frame = if tim > 0.0 { "timber frame" } else { "iron frame" };
                    let fi = c.p.mat_index.get(&fm.key).copied();
                    c.row("machinery", prod, ins, 0.0, hours, vec![], Req::default(), fi, None,
                        format!("{}: {frame}, forgings of {}, bearings of {}", k.key, fm.name, bm.name));
                }
            }
        }
    }
}

/// A bill's goods and the hours of shaping them: mat:KEY (kilograms, with the metal's build hours),
/// prod:KEY and energy goods as they are, motor:INSULATION (kW of electric motor by write_engines' rule),
/// part:KEY (units of a part, as its materials and the part's own hours). None if the world lacks a good it
/// names. It reads the menu and this stage's books only, so that an example can take a bill apart the same way.
pub fn bill_goods(pr: &crate::principles::Principles, menu: &crate::menu::Menu, parts: &[Part], bill: &[(String, f64)]) -> Option<(Vec<(usize, f64)>, (f64, f64))> {
    let mut ins: Vec<(usize, f64)> = Vec::new();
    let mut h = (0.0, 0.0);
    let add = |ins: &mut Vec<(usize, f64)>, g: usize, q: f64| {
        if let Some(x) = ins.iter_mut().find(|x| x.0 == g) {
            x.1 += q;
        } else {
            ins.push((g, q));
        }
    };
    for (k, q) in bill {
        if let Some(mk) = k.strip_prefix("mat:") {
            let m = pr.mat(mk)?;
            let (l, p) = build_hours(m, *q);
            h.0 += l;
            h.1 += p;
            add(&mut ins, m.good, *q);
        } else if let Some(ik) = k.strip_prefix("motor:") {
            // write_engines' motor: a field of 1.2 T from an electromagnet, kg a kW 1 / (0.05 B sqrt((T - 40) / 50))
            let im = pr.mat(ik)?;
            let kg = q / (0.05 * 1.2 * ((im.t_max - 40.0) / 50.0).sqrt());
            for (mk, share) in [("wire_copper", 0.30), ("wrought_iron", 0.60), (ik, 0.05), ("cast_iron", 0.05)] {
                let m = pr.mat(mk)?;
                let (l, p) = build_hours(m, kg * share);
                h.0 += l;
                h.1 += p;
                add(&mut ins, m.good, kg * share);
            }
        } else if let Some(pk) = k.strip_prefix("part:") {
            let part = parts.iter().find(|p| p.key == pk).unwrap_or_else(|| panic!("no part {pk}"));
            let (pi, _) = bill_goods(pr, menu, parts, &part.bill)?;
            for (g, x) in pi {
                add(&mut ins, g, x * q);
            }
            h.0 += part.hours * q;
            h.1 += 0.5 * part.hours * q;
        } else {
            let g = menu.good(k)?;
            add(&mut ins, g, *q);
        }
    }
    Some((ins, h))
}

/// The machines that take tasks: `prod:machine:<key>`, one machine built and erected (a rented one: a month of
/// it), for every use of the game's data/tasks.toml and the machines history gives before 1901, each a bill of
/// this stage's goods, its shaping hours and its erecting. A machine that runs on work carries no engine; one
/// that runs on electricity carries its motors. Nothing reads these rows yet (matter-labour applies the table).
pub fn write_task_machines(c: &mut Ctx) {
    let f = machines_file();
    for m in &f.machine {
        let prod = c.product("machine", format!("machine:{}", m.key), m.name.clone(), vec![("found", m.found as f64), ("kw", m.kw), ("hands", m.hands)]);
        let Some((ins, h)) = bill_goods(&c.p, &c.b.m, &f.part, &m.bill) else {
            c.p.failed.push(format!("machine {}: its bill names a good this world lacks", m.key));
            continue;
        };
        let keys: Vec<&str> = m.keys.iter().map(|k| key(k)).collect();
        c.row("machine", prod, ins, 0.0, (h.0 + m.erect_h, h.1 + 0.5 * m.erect_h), vec![], req(&keys), None, None, m.name.clone());
    }
}
