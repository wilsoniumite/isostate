//! Carriage: rails and track, road surfaces, a canal's cut, and the carrying of a
//! tonne a kilometre by rail, road, sea and air, from what each carriage weighs,
//! what rolls or floats or flies it, and gravity.
//!
//! What moves with gravity and what does not (docs/designs/matter-principles.md at v0.6.0):
//! the work of rolling a tonne (rolling resistance x m g) and of lifting it (m g h)
//! go as g; a ship's resistance at the speed its length allows (a Froude number of
//! 0.3, v = 0.3 sqrt(g L)) goes as g too; a wing must lift m g with half rho_air v^2,
//! so flight's power goes as g^1.5 / sqrt(rho_air), and its structure as sqrt(g).

use crate::capability::Req;
use crate::principles::{build_hours, key, Ctx};

fn req(keys: &[&str]) -> Req {
    Req { t_c: 0.0, keys: keys.iter().map(|k| key(k)).collect(), engine: 0.0, ..Req::default() }
}

pub const AXLES: [f64; 4] = [2.0, 10.0, 18.0, 25.0];

/// Rolling resistance of a wheel on a rail of a material: wood 0.01, iron 0.004, steel and harder 0.002.
pub fn rail_crr(m: &crate::materials::Mat) -> f64 {
    match m.family.as_str() {
        "wood" => 0.01,
        _ if m.hv < 1500.0 => 0.004,
        _ => 0.002,
    }
}

pub fn write(c: &mut Ctx) {
    write_track(c);
    write_roads(c);
    write_rail_carriage(c);
    write_ships(c);
    write_aircraft(c);
}

/// Track for axles of A tonnes, a metre carrying a million tonnes. The rail spans between sleepers 0.75
/// m apart under a wheel's load (half the axle's, half again for the blow of a wheel): M = W s / 4, and
/// its section modulus is 0.56 A^1.5 for a rail's shape (a flat-bottomed rail of 60 kg a metre: 7,670
/// mm2, 377 cm3), 0.2 A^1.5 for a squared timber. A rail lasts 30 (hardness / 1,000 MPa)^2 (10 / A)
/// million tonnes, a tenth of that if it is brittle and a fiftieth if it is timber; track is renewed when
/// its rails wear or at thirty years of a million tonnes a year, whichever is sooner. Sleepers of oak
/// (93 kg a metre, 15 years), concrete (370 kg, 50 years) or steel (60 kg, 40 years); ballast 1.5 t of
/// broken stone a metre for each 30 million tonnes; 2 hours a metre to lay and half an hour a million
/// tonnes to keep.
pub fn write_track(c: &mut Ctx) {
    let g = c.g();
    let rails: Vec<usize> = (0..c.p.mats.len()).filter(|&i| {
        let m = &c.p.mats[i];
        (m.family == "metal" && m.tens >= 100.0 && !m.key.starts_with("wire_") && !matches!(m.key.as_str(), "carbide" | "tool_steel" | "hss")) || m.key == "hardwood"
    }).collect();
    let ballast = c.good("crushed:limestone");
    let sleepers: Vec<(usize, f64, f64)> = [("hardwood", 93.0, 15.0), ("reinforced_concrete", 370.0, 50.0), ("steel_025", 60.0, 40.0)].iter()
        .filter_map(|&(k, kg, yrs)| c.p.mat_index.get(k).map(|&i| (i, kg, yrs))).collect();
    for &a in AXLES.iter() {
        let prod = c.product("track", format!("track:{}", a as i64), format!("a metre of track for {a} t axles carrying a million tonnes"), vec![("axle_t", a)]);
        for &ri in &rails {
            let m = c.p.mats[ri].clone();
            let w = a / 2.0 * 1000.0 * g * 1.5;
            let mo = w * 0.75 / 4.0;
            let z = mo / m.sb();
            let shape = if m.family == "wood" { 0.2 } else { 0.56 };
            let area = (z / shape).powf(2.0 / 3.0);
            let rail_kg = 2.0 * area * m.rho;
            let brittle = m.tens < 0.5 * m.comp;
            let life = 30.0 * (m.hv / 1000.0).powi(2) * (10.0 / a) * if m.family == "wood" { 0.02 } else if brittle { 0.1 } else { 1.0 };
            let per_mgt = (1.0 / life).max(1.0 / 30.0);
            for &(si, skg, syrs) in &sleepers {
                let sm = c.p.mats[si].clone();
                let mut ins = vec![(m.good, rail_kg * per_mgt), (sm.good, skg / syrs)];
                if let Some(b) = ballast {
                    ins.push((b, 1500.0 / 30.0));
                }
                let (l, p) = build_hours(&m, rail_kg * per_mgt);
                c.row("track", prod, ins, 0.0, (l + 2.0 / 30.0 + 0.5, p), vec![], Req::default(), Some(ri), None,
                    format!("{} rails of {:.0} kg a metre on {} sleepers", m.name, rail_kg / 2.0, sm.name));
            }
        }
    }
}

/// Roads, a metre carrying a million tonnes: earth (rutted, 5 hours a metre to mend), broken stone
/// (macadam: 1.5 t a metre for each 3 million tonnes), setts of stone (dressed stone 1.5 t a metre, 20
/// million tonnes), tar or bitumen on stone (60 kg and a tonne of stone, 10 million tonnes), concrete
/// (4 t, 50 million). The canal's cut: 30 m3 of earth a metre and 3 t of clay puddled into its bed.
pub fn write_roads(c: &mut Ctx) {
    let earth = c.need("prod:earth_moved");
    let stone = c.good("crushed:limestone");
    let ashlar = c.p.mat("ashlar").map(|m| m.good);
    let tar = c.good("cpd:C30H62");
    let concrete = c.p.mat("concrete").map(|m| m.good);
    let clay = c.good("ore:fireclay and kaolin");
    for (k, crr) in ROADS {
        let prod = c.product("road", format!("road:{k}"), format!("a metre of {k} road carrying a million tonnes"), vec![("crr", crr)]);
        let (ins, hrs, keys): (Vec<(Option<usize>, f64)>, f64, Vec<&str>) = match k {
            "earth" => (vec![(Some(earth), 0.5)], 5.0, vec![]),
            "macadam" => (vec![(stone, 500.0), (Some(earth), 1.0 / 3.0)], 0.5, vec!["macadam"]),
            "setts" => (vec![(ashlar, 1500.0 / 20.0), (Some(earth), 0.05)], 0.5, vec![]),
            "tarmac" => (vec![(tar, 6.0), (stone, 100.0)], 0.2, vec!["tarmac"]),
            _ => (vec![(concrete, 4000.0 / 50.0)], 0.1, vec![]),
        };
        if ins.iter().any(|x| x.0.is_none()) {
            continue;
        }
        let ins: Vec<(usize, f64)> = ins.into_iter().map(|x| (x.0.unwrap(), x.1)).collect();
        c.row("road", prod, ins, 0.0, (hrs, 0.2 * hrs), vec![], req(&keys), None, None, format!("{k} road"));
    }
    let cut = c.product("canal", "canal_cut".into(), "a metre of canal cut and puddled".into(), vec![]);
    if let Some(cl) = clay {
        c.row("canal", cut, vec![(earth, 30.0), (cl, 3000.0)], 0.0, (3.0, 1.0), vec![], Req::default(), None, Some(earth), "dug and puddled with clay".into());
    }
}

/// Road surfaces and their rolling resistance.
pub const ROADS: [(&str, f64); 5] = [("earth", 0.1), ("macadam", 0.03), ("setts", 0.02), ("tarmac", 0.015), ("concrete", 0.012)];

/// Carrying a tonne a kilometre by rail and by road. Work: rolling resistance x g x the tonne and the
/// vehicle's tare (0.6 of the load by rail, 1.0 by cart, 0.5 by lorry), at the efficiency of what pulls
/// (a horse's draught or an engine's steam aboard, draught.rs; here a further 0.8 for the drive). Labour: a
/// carter and a horse draw a tonne on earth at 4 km/h, two on a made road; a wagonway's horse four
/// tonnes at 3; a train's crew of three, 300 t at 30 km/h with steam, two and 1,000 t at 60 with diesel
/// or electric traction; a lorry's driver, 10 t at 40 km/h. Wagons and carts last thirty years of 50,000
/// km (a cart ten of 5,000). Track and road worn: a thousandth of a metre-million-tonnes a tonne-km.
pub fn write_rail_carriage(c: &mut Ctx) {
    let g = c.g();
    // what pulls moves with the load: horses' draught (a man's, a horse's or a traction engine's) and the
    // locomotive's steam aboard, never power at a shaft (draught.rs)
    let (draught, aboard) = (c.need("draught"), c.need("steam_aboard"));
    let rail = c.product("carriage", "carriage:rail".into(), "a tonne carried a kilometre by rail".into(), vec![]);
    let road = c.product("carriage", "carriage:road".into(), "a tonne carried a kilometre by road".into(), vec![]);
    let wagons: Vec<usize> = ["hardwood", "wrought_iron", "steel_025", "duralumin"].iter().filter_map(|k| c.p.mat_index.get(*k).copied()).collect();
    let work_ic = c.need("prod:work:ic");
    let work_motor = c.need("prod:work:motor");
    // the journey back (p.era.back, data/carting.toml): empty km run for each loaded one; nought when off
    let (k_rail, k_road) = (crate::carting::back_k(c, "rail"), crate::carting::back_k(c, "road"));
    for &a in AXLES.iter() {
        let track = c.need(&format!("prod:track:{}", a as i64));
        // traction: (name, h a tkm, work good, keys, axle loads it fits)
        let tr: Vec<(&str, f64, usize, Vec<&str>)> = if a <= 2.0 {
            vec![("horses on a wagonway", 1.0 / (4.0 * 3.0), draught, vec![])]
        } else {
            vec![("steam", 3.0 / (300.0 * 30.0), aboard, vec!["steam_engine", "high_pressure"]), ("diesel", 2.0 / (1000.0 * 60.0), work_ic, vec!["diesel"]),
                ("electric", 2.0 / (1000.0 * 60.0), work_motor, vec!["electricity"])]
        };
        for (tname, hrs, wg, keys) in tr {
            for &wi in &wagons {
                let wm = c.p.mats[wi].clone();
                if a > 2.0 && wm.family == "wood" && a > 10.0 {
                    continue;
                }
                let tare = 0.6;
                let wagon_kg = tare * 1000.0 / (30.0 * 50_000.0);
                // the rail's own resistance is the track's: the cheapest track row decides it, so a stated 0.003
                // here (iron and steel, curves and grades)
                let mj = 0.003 * g * 1000.0 * 1000.0 * (1.0 + tare) / 0.8 / 1e6;
                let (way, kg, mj, hrs) = back(k_rail, tare, wagon_kg, mj, hrs);
                c.row("carriage", rail, vec![(track, way), (wm.good, kg), (wg, mj)], 0.0, (hrs, 0.3 * hrs), vec![], req(&keys), Some(wi), Some(track),
                    format!("{tname}, {a} t axles, wagons of {}", wm.name));
            }
        }
    }
    for (k, crr) in ROADS {
        let Some(surface) = c.good(&format!("prod:road:{k}")) else { continue };
        let vehicles: Vec<(&str, f64, f64, usize, Vec<&str>, f64)> = vec![
            ("a horse and cart", if k == "earth" { 0.25 } else { 0.125 }, 1.0, draught, vec![], 10.0 * 5000.0),
            ("a lorry", 1.0 / (10.0 * 40.0), 0.5, work_ic, vec!["ic_engine"], 10.0 * 50_000.0),
        ];
        for (vname, hrs, tare, wg, keys, life_km) in vehicles {
            for &wi in &wagons {
                let wm = c.p.mats[wi].clone();
                if vname == "a lorry" && wm.family == "wood" {
                    continue;
                }
                let kg = tare * 1000.0 / life_km;
                let mj = crr * g * 1000.0 * 1000.0 * (1.0 + tare) / 0.8 / 1e6;
                let (way, kg, mj, hrs) = back(k_road, tare, kg, mj, hrs);
                c.row("carriage", road, vec![(surface, way), (wm.good, kg), (wg, mj)], 0.0, (hrs, 0.2 * hrs), vec![], req(&keys), Some(wi), Some(surface),
                    format!("{vname} on {k}, of {}", wm.name));
            }
        }
    }
}

/// The journey back on a row of land carriage (p.era.back): `k` empty km for each loaded one, each run at the
/// tare alone. The crew's and the plant's hours and the wagon's wear by distance come again in full; the work
/// of rolling comes again for the tare only, the load's share of it (1 / (1 + tare)) staying behind; the way
/// is worn again at the tare's weight, since a rail and a road wear by the gross tonnes that pass (a decision,
/// stated on the page). Loading is not here: these rows are travel alone, and a mass's handling at each end
/// is matter-haul's. With k nought every number is as it was. Returns the way's wear, the wagon's kg, the work
/// and the hours, a tonne-km.
pub fn back(k: f64, tare: f64, wagon_kg: f64, mj: f64, hrs: f64) -> (f64, f64, f64, f64) {
    (1e-3 * (1.0 + k * tare), wagon_kg * (1.0 + k), mj * (1.0 + k * tare / (1.0 + tare)), hrs * (1.0 + k))
}

pub const SHIP_L: [f64; 6] = [20.0, 40.0, 80.0, 150.0, 300.0, 600.0];

/// Ships of length L (beam L/7, draught L/18, block 0.65: a displacement of 5.29 L^3 kg). The hull is
/// a girder against the waves: a moment of displacement x g x L / 30 on a section of depth L/12 needs
/// A = 3 M / (sigma D) of hull, its mass 1.6 rho A L for frames and bulkheads, and at least a skin over
/// 3.2 L B of 0.08 m of plank or concrete or 8 mm of plate. The hull and the machinery (sail and rigging
/// 0.05 of the displacement, steam engines and bunkers 0.15, diesels 0.06) are a self-input of
/// displacement: a ship whose hull outweighs what it floats is impossible, and the solver says so.
/// Speed: a Froude number of 0.3, v = 0.3 sqrt(g L), under steam or diesel; a sailing ship makes 3 m/s
/// at most. Resistance half rho_w v^2 over 2.6 L B wetted, a coefficient of 0.004, a propeller of 0.6.
/// Crew 4 + 0.02 x displacement^(2/3) (tonnes), twice that under sail; a hull lasts 25 years at sea
/// half its days.
pub fn write_ships(c: &mut Ctx) {
    let g = c.g();
    let hulls: Vec<usize> = ["softwood", "hardwood", "wrought_iron", "steel_025", "duralumin", "reinforced_concrete", "stainless", "titanium_alloy", "mithril"].iter()
        .filter_map(|k| c.p.mat_index.get(*k).copied()).collect();
    let sea = c.product("carriage", "carriage:sea".into(), "a tonne carried a kilometre by sea".into(), vec![]);
    let canvas = c.need("prod:canvas");
    let spar = c.p.mat("softwood").map(|m| m.good);
    let steel = c.p.mat("steel_025").map(|m| m.good);
    // a ship carries its engine: steam raised aboard, never power at a shaft on the shore (draught.rs)
    let aboard = c.need("steam_aboard");
    let work_ic = c.need("prod:work:ic");
    // the journey back in ballast (p.era.back): the crew's hours and the hull's wear again for each empty km,
    // and the ballast's share of the fuel (data/carting.toml); nought when off
    let k_sea = crate::carting::back_k(c, "sea");
    let ballast = crate::carting::table().ballast.fuel_share;
    for &l in SHIP_L.iter() {
        let disp = 5.29 * l.powi(3);
        let b = l / 7.0;
        for (prop, mach, keys) in [("sail", 0.05, vec![]), ("steam", 0.15, vec!["steam_engine", "high_pressure"]), ("diesel", 0.06, vec!["diesel"])] {
            let cap = c.product("ship", format!("ship:{}:{prop}", l as i64), format!("a tonne of cargo room in a ship of {} m under {prop}", l as i64), vec![("length_m", l)]);
            for &hi in &hulls {
                let m = c.p.mats[hi].clone();
                let mo = disp * g * l / 30.0;
                let a_g = 3.0 * mo / (m.sb() * l / 12.0);
                let skin = if matches!(m.family.as_str(), "wood" | "concrete") { 0.08 } else { 0.008 };
                let hull = (1.6 * m.rho * a_g * l).max(3.2 * l * b * skin * m.rho);
                let a = hull / disp + mach;
                let mut ins = vec![(m.good, 1000.0 * hull / disp)];
                match prop {
                    "sail" => {
                        if let Some(s) = spar {
                            ins.push((s, 1000.0 * mach * 0.7));
                        }
                        ins.push((canvas, 1000.0 * mach * 0.3 / 0.5));
                    }
                    _ => {
                        if let Some(s) = steel {
                            ins.push((s, 1000.0 * mach * 0.6));
                        }
                    }
                }
                let (lh, ph) = build_hours(&m, 1000.0 * hull / disp);
                c.row("ship", cap, ins, a, (lh, ph), vec![], req(&keys), Some(hi), None, format!("{} hull, {} m, {prop}", m.name, l as i64));
            }
            let v = if prop == "sail" { (0.3 * (g * l).sqrt()).min(3.0) } else { 0.3 * (g * l).sqrt() };
            let res = 0.5 * 1025.0 * v * v * 2.6 * l * b * 0.004;
            let payload_t = disp / 1000.0 * 0.6;
            let mj_tkm = res * 1000.0 / payload_t / 0.6 / 1e6;
            let life_tkm = v * 3.6 * 4000.0 * 25.0 * 0.5;
            let crew = (4.0 + 0.02 * (disp / 1000.0).powf(2.0 / 3.0)) * if prop == "sail" { 2.0 } else { 1.0 };
            let hrs = crew / (payload_t * v * 3.6);
            let hrs = hrs * (1.0 + k_sea);
            let mj_tkm = mj_tkm * (1.0 + k_sea * ballast);
            let mut ins = vec![(cap, (1.0 + k_sea) / life_tkm)];
            match prop {
                "steam" => ins.push((aboard, mj_tkm)),
                "diesel" => ins.push((work_ic, mj_tkm)),
                _ => {}
            }
            c.row("carriage", sea, ins, 0.0, (hrs, 0.3 * hrs), vec![], req(&keys), None, Some(cap), format!("{} m ship under {prop}", l as i64));
        }
    }
}

/// Aircraft: for each tonne of payload a mass m, of which a share s is structure, e engine and f fuel
/// for 1,000 km, so m = 1 / (1 - s - e - f - 0.05): a self-input, and a wall where the shares reach
/// one. Structure: s = 0.3 sqrt(((rho / sigma) of the material / duralumin's) x g / 9.81). Wing
/// loading 400 Pa for timber and fabric, 2,000 for metal (6,000 for a jet), C_L 0.5: v = sqrt(2 W/S /
/// (rho_air C_L)), the jet's at a quarter of the surface air. Engine: e = g v k / ((L/D) eta_p), k the
/// engine's kg a kW (steam 8, petrol 1.2, jet 0.2), L/D 8 for a biplane, 15 for a metal monoplane, 17
/// for a jet, eta_p 0.8 (a jet's 0.6). Fuel: f = 1 - exp(-R g / (eta (L/D) 43 MJ/kg)), eta 0.08 steam,
/// 0.25 petrol, 0.3 jet. A ten-tonne payload, two crew, 3,000 hours a year for 20 years at 0.6 full.
pub fn write_aircraft(c: &mut Ctx) {
    let g = c.g();
    let rho_air = c.d().world.air_density;
    let air = c.product("carriage", "carriage:air".into(), "a tonne carried a kilometre by air".into(), vec![]);
    let fuel = c.good("cpd:C12H26");
    let dur = c.p.mat("duralumin").map(|m| m.rho / m.tens).unwrap_or(2780.0 / 345.0);
    let frames: Vec<usize> = ["softwood", "hardwood", "duralumin", "steel_025", "titanium_alloy", "mithril"].iter().filter_map(|k| c.p.mat_index.get(*k).copied()).collect();
    let linen = c.need("prod:cloth");
    for (ek, kg_kw, eng_keys) in crate::machines::LIGHT_ENGINES {
        let eng = c.need(&format!("prod:light_engine:{ek}"));
        for &fi in &frames {
            let m = c.p.mats[fi].clone();
            let wood = m.family == "wood";
            if wood && ek == "jet" {
                continue;
            }
            let ws = if wood { 400.0 } else if ek == "jet" { 6000.0 } else { 2000.0 };
            let rho_c = if ek == "jet" { rho_air / 4.0 } else { rho_air };
            let v = (2.0 * ws / (rho_c * 0.5)).sqrt();
            let ld = if wood { 8.0 } else if ek == "jet" { 17.0 } else { 15.0 };
            let etap = if ek == "jet" { 0.6 } else { 0.8 };
            let eta = match ek { "steam" => 0.08, "petrol" => 0.25, _ => 0.3 };
            let s = 0.3 * ((m.rho / m.tens) / dur * g / 9.81).sqrt();
            let e = g * v * kg_kw / 1000.0 / (ld * etap);
            let f = 1.0 - (-1e6 * g / (eta * ld * 43e6)).exp();
            let a = s + e + f + 0.05;
            let cap = c.product("aircraft", format!("aircraft:{ek}:{}", m.key), format!("a tonne of payload in a {ek} aeroplane of {}", m.name), vec![("v_m_s", v)]);
            let mut ins = vec![(m.good, 1000.0 * s), (eng, 1000.0 * e / kg_kw)];
            if wood {
                ins.push((linen, 1000.0 * s * 0.3 / 0.2));
            }
            let mut keys: Vec<&str> = eng_keys.to_vec();
            keys.push("aircraft");
            let (lh, ph) = build_hours(&m, 1000.0 * s);
            c.row("aircraft", cap, ins, a, (lh * 3.0, ph), vec![], req(&keys), Some(fi), None, format!("{ek} aeroplane of {}", m.name));
            let Some(fu) = fuel else { continue };
            let life_tkm = v * 3.6 * 3000.0 * 20.0 * 0.6;
            let mj = 1000.0 * g * 1000.0 / ld / eta / 1e6 / (1.0 - a).max(1e-3);
            // the journey back: no source gives an aeroplane's empty running (data/carting.toml), so none is added
            let hrs = 2.0 / (10.0 * v * 3.6);
            c.row("carriage", air, vec![(cap, 1.0 / life_tkm), (fu, mj / 43.0)], 0.0, (hrs, hrs), vec![], req(&keys), None, Some(cap), format!("{ek} aeroplane of {}", m.name));
        }
    }
}
