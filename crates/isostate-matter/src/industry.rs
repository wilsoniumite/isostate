//! The chemical industry's reactions, named but not written: each is a list of
//! species in and out, balanced from their formulas by the crate, its heat from
//! the table of standard values, its labour from its operations. Coke ovens and
//! the oil refinery split a fuel by its atoms. Phosphate rock is attacked with
//! acid.

use crate::capability::Req;
use crate::menu::Form;
use crate::rules::{Builder, F};
use crate::thermo::{Sp, K0};

/// (class, name, inputs, outputs, temperature C, keys, operations, electrolysis: electrons per
/// mole of the first output and the cell's volts, extra work MJ a kg of first output)
/// A species is a compound's name, "el:X" for an element, "air" for oxygen from the air, "water";
/// an output beginning "~" goes to waste.
type Named = (&'static str, &'static str, &'static [&'static str], &'static [&'static str], f64, &'static [&'static str], f64, Option<(f64, f64)>, f64);

pub const NAMED: &[Named] = &[
    ("sulfuric acid", "burn sulfur", &["el:S", "air"], &["SO2"], 300.0, &[], 1.0, None, 0.0),
    ("sulfuric acid", "the lead chamber", &["SO2", "air", "water"], &["H2SO4"], 100.0, &["acids"], 4.0, None, 0.0),
    ("sulfuric acid", "the contact process", &["SO2", "air", "water"], &["H2SO4"], 450.0, &["contact_acid"], 1.0, None, 0.0),
    ("sulfuric acid", "the Claus process", &["H2S", "air"], &["el:S", "~H2O"], 300.0, &["acids"], 1.0, None, 0.0),
    ("soda", "salt cake (Leblanc, first step)", &["NaCl", "H2SO4"], &["Na2SO4", "HCl"], 500.0, &["alkali"], 3.0, None, 0.0),
    ("soda", "black ash (Leblanc, second step)", &["Na2SO4", "CaCO3", "el:C"], &["Na2CO3", "CaS", "~CO2"], 1000.0, &["alkali"], 4.0, None, 0.0),
    ("soda", "the Solvay process", &["NaCl", "CaCO3"], &["Na2CO3", "CaCl2"], 100.0, &["solvay"], 4.0, None, 0.0),
    ("chlor-alkali", "electrolyse brine", &["NaCl", "water"], &["NaOH", "el:Cl", "el:H"], 80.0, &["electricity"], 4.0, Some((1.0, 3.5)), 0.0),
    ("soda", "causticise soda with lime", &["Na2CO3", "Ca(OH)2"], &["NaOH", "CaCO3"], 80.0, &[], 2.0, None, 0.0),
    ("soda", "slake lime", &["CaO", "water"], &["Ca(OH)2"], 25.0, &[], 0.5, None, 0.0),
    ("chlor-alkali", "the Deacon process", &["HCl", "air"], &["el:Cl", "~H2O"], 450.0, &["acids"], 3.0, None, 0.0),
    ("chlor-alkali", "chlorine from pyrolusite", &["MnO2", "HCl"], &["MnCl2", "el:Cl", "~H2O"], 80.0, &["acids"], 3.0, None, 0.0),
    ("ammonia", "the Haber-Bosch process", &["el:N", "el:H"], &["NH3"], 450.0, &["haber"], 6.0, None, 2.0),
    ("ammonia", "the Ostwald process", &["NH3", "air"], &["HNO3", "~H2O"], 900.0, &["contact_acid"], 3.0, None, 0.0),
    ("ammonia", "nitric acid from saltpetre", &["NaNO3", "H2SO4"], &["HNO3", "Na2SO4"], 150.0, &["acids"], 3.0, None, 0.0),
    ("hydrogen", "water gas", &["el:C", "water"], &["CO", "el:H"], 1000.0, &["coking"], 2.0, None, 0.0),
    ("hydrogen", "reform methane with steam", &["CH4", "water"], &["~CO2", "el:H"], 850.0, &["haber"], 2.0, None, 0.0),
    ("hydrogen", "electrolyse water", &["water"], &["el:H", "el:O"], 80.0, &["electricity"], 3.0, Some((2.0, 2.0)), 0.0),
    ("halogens", "hydrogen fluoride from fluorspar", &["CaF2", "H2SO4"], &["HF", "CaSO4"], 200.0, &["acids"], 3.0, None, 0.0),
    ("halogens", "fluorine by electrolysis", &["HF"], &["el:F", "el:H"], 100.0, &["electricity"], 8.0, Some((2.0, 8.0)), 0.0),
    ("halogens", "hydrogen chloride from salt", &["NaCl", "H2SO4"], &["HCl", "Na2SO4"], 500.0, &["acids"], 3.0, None, 0.0),
    ("halogens", "bromine from bromide with chlorine", &["el:Cl", "NaBr"], &["el:Br", "NaCl"], 80.0, &["acids"], 3.0, None, 0.0),
    ("halogens", "iodine from iodide with chlorine", &["el:Cl", "NaI"], &["el:I", "NaCl"], 80.0, &["acids"], 3.0, None, 0.0),
    ("halogens", "iodine from lautarite", &["Ca(IO3)2", "SO2", "water"], &["el:I", "CaSO4", "H2SO4"], 50.0, &["acids"], 3.0, None, 0.0),
    ("cyanide", "sodium cyanide (the Castner process)", &["el:Na", "el:C", "NH3"], &["NaCN", "el:H"], 700.0, &["cyanide"], 4.0, None, 0.0),
    ("halogens", "cryolite", &["HF", "Al(OH)3", "NaOH"], &["Na3AlF6", "~H2O"], 80.0, &["acids"], 3.0, None, 0.0),
    ("salts", "lithium carbonate from lithium chloride", &["LiCl", "Na2CO3"], &["Li2CO3", "NaCl"], 90.0, &["alkali"], 3.0, None, 0.0),
    ("salts", "lithium carbonate from lithium sulfate", &["Li2SO4", "Na2CO3"], &["Li2CO3", "Na2SO4"], 90.0, &["alkali"], 3.0, None, 0.0),
    ("salts", "magnesia from bitterns with lime", &["MgCl2", "Ca(OH)2"], &["Mg(OH)2", "CaCl2"], 25.0, &[], 2.0, None, 0.0),
    ("salts", "boric acid from borax", &["Na2B4O7", "H2SO4", "water"], &["H3BO3", "Na2SO4"], 90.0, &["acids"], 3.0, None, 0.0),
    ("salts", "boric oxide from boric acid", &["H3BO3"], &["B2O3", "~H2O"], 300.0, &[], 1.0, None, 0.0),
    ("salts", "black ash from barite", &["BaSO4", "el:C"], &["BaS", "~CO"], 1000.0, &[], 3.0, None, 0.0),
    ("salts", "witherite from black ash", &["BaS", "Na2CO3"], &["BaCO3", "Na2S"], 90.0, &["alkali"], 2.0, None, 0.0),
    ("salts", "strontium carbonate from celestine", &["SrSO4", "Na2CO3"], &["SrCO3", "Na2SO4"], 90.0, &["alkali"], 2.0, None, 0.0),
    ("salts", "uranium dioxide from yellowcake", &["U3O8", "el:H"], &["UO2", "~H2O"], 700.0, &["hydrogen_reduction"], 3.0, None, 0.0),
    ("salts", "uranium tetrafluoride", &["UO2", "HF"], &["UF4", "~H2O"], 500.0, &["acids"], 3.0, None, 0.0),
    ("salts", "acetylene from calcium carbide", &["CaC2", "water"], &["C2H2", "Ca(OH)2"], 25.0, &[], 1.0, None, 0.0),
    ("salts", "magnesium chloride from magnesia", &["MgO", "HCl"], &["MgCl2", "~H2O"], 300.0, &["acids"], 2.0, None, 0.0),
    ("salts", "lithium chloride from lithium carbonate", &["Li2CO3", "HCl"], &["LiCl", "~H2O", "~CO2"], 90.0, &["acids"], 2.0, None, 0.0),
    ("salts", "silicon tetrachloride", &["SiO2", "el:C", "el:Cl"], &["SiCl4", "~CO"], 1100.0, &["chlorination"], 4.0, None, 0.0),
];

fn species(b: &mut Builder, s: &str) -> Option<(Sp, usize, f64)> {
    let d = b.d;
    if let Some(sym) = s.strip_prefix("el:") {
        let e = d.el.idx(sym);
        let g = b.element(e);
        return Some((Sp::E(e), g, d.el.list[e].mass / 1000.0));
    }
    if s == "air" {
        let o = d.el.idx("O");
        let g = b.air();
        return Some((Sp::E(o), g, 0.0));
    }
    if s == "water" {
        let g = b.water();
        let ci = d.cp.idx("H2O(l)");
        return Some((Sp::C(ci), g, 0.018015));
    }
    let ci = *d.cp.by_name.get(s)?;
    let g = b.compound(s);
    Some((Sp::C(ci), g, d.cp.list[ci].molar_kg))
}

pub fn named_rows(b: &mut Builder) {
    let d = b.d;
    for &(class, name, ins, outs, t_c, keys, ops, cell, work_mj) in NAMED {
        let mut sp_in = Vec::new();
        let mut sp_out = Vec::new();
        let mut ok = true;
        for s in ins {
            match species(b, s) {
                Some(x) => sp_in.push((x, *s)),
                None => ok = false,
            }
        }
        for s in outs {
            let waste = s.starts_with('~');
            let n = s.trim_start_matches('~');
            let x = if waste {
                d.cp.by_name.get(n).map(|&ci| (Sp::C(ci), usize::MAX, d.cp.list[ci].molar_kg))
            } else {
                species(b, n)
            };
            match x {
                Some(x) => sp_out.push((x, waste)),
                None => ok = false,
            }
        }
        if !ok || b.only.is_some() && !sp_out.iter().any(|((_, g, _), w)| !*w && b.in_scope(*g)) {
            continue;
        }
        let ins_sp: Vec<Sp> = sp_in.iter().map(|x| x.0 .0).collect();
        let outs_sp: Vec<Sp> = sp_out.iter().map(|x| x.0 .0).collect();
        let Ok(rx) = b.th.balance(&ins_sp, &outs_sp, ins_sp.len()) else {
            panic!("the named reaction '{name}' does not balance");
        };
        let mut gin = Vec::new();
        let o_air = b.air_o();
        for (k, ((_, g, kg), s)) in sp_in.iter().enumerate() {
            let n = -rx[k].1;
            if *s == "air" {
                gin.push((*g, n / o_air));
            } else {
                gin.push((*g, n * kg));
            }
        }
        let mut gout = Vec::new();
        for (k, ((_, g, kg), waste)) in sp_out.iter().enumerate() {
            if !*waste {
                gout.push((*g, rx[ins_sp.len() + k].1 * kg));
            }
        }
        let first_kg = gout[0].1;
        let mass_in: f64 = gin.iter().map(|x| x.1).sum();
        if let Some((n_e, v)) = cell {
            let elec = b.elec();
            let n_first = rx[ins_sp.len()].1;
            gin.push((elec, n_first * n_e * F * v / 0.9 / 1e6));
        }
        if work_mj > 0.0 {
            let w = b.work();
            gin.push((w, work_mj * first_kg));
        }
        let dh = b.th.dh(&rx, t_c + K0) / 1000.0;
        let mj = if cell.is_some() { 0.0 } else { b.charge_heat(mass_in, t_c, dh) };
        let Some(req) = b.with_heat(&mut gin, t_c, mj, keys) else { continue };
        let (l, p) = Builder::hours(ops, mass_in);
        b.row_rest_to_waste(class, name.to_string(), gin, gout, "by-products thrown away", l, p, vec![], req);
    }
}

/// A coke oven: a coking coal's oxygen leaves as water, its nitrogen and sulfur as gas; a twentieth
/// of its carbon as tar and a tenth as methane, as far as its hydrogen goes; the hydrogen left over
/// as hydrogen; the rest of the carbon is coke (stated round shares of a by-product oven's yield).
/// The oil refinery: a crude's carbon split among petrol (a quarter), kerosene (an eighth), diesel
/// (a quarter) and fuel oil, as far as its hydrogen goes; what lacks hydrogen is petroleum coke.
pub fn fuel_split_rows(b: &mut Builder) {
    let d = b.d;
    let (c, h, o, n, s) = (d.el.idx("C"), d.el.idx("H"), d.el.idx("O"), d.el.idx("N"), d.el.idx("S"));
    for (mineral, class, keys, t_c, ops, shares) in [
        ("bituminous coal (dry and ash-free)", "coke", &["coking"][..], 1000.0, 2.0, &[("C30H62", 0.05), ("CH4", 0.10)][..]),
        ("crude oil", "refinery", &["refinery"][..], 400.0, 2.0, &[("C8H18", 0.25), ("C12H26", 0.125), ("C16H34", 0.25), ("C30H62", 0.30), ("C3H8", 0.02)][..]),
        ("kerogen", "refinery", &["refinery"][..], 500.0, 4.0, &[("C30H62", 0.3)][..]),
    ] {
        let mi = d.mins.idx(mineral);
        let g = b.mineral(mi);
        if !b.in_scope(g) {
            continue;
        }
        let a: Vec<f64> = b.m.goods[g].atoms.clone();
        let mut h_left = a[h] - 2.0 * a[o] - 2.0 * a[s];
        let mut c_left = a[c];
        let mut outs = Vec::new();
        for &(name, share) in shares {
            let ci = d.cp.idx(name);
            let cc = &d.cp.list[ci];
            let mut mol = a[c] * share / cc.atoms[c];
            mol = mol.min(h_left / cc.atoms[h]).max(0.0);
            if mol <= 0.0 {
                continue;
            }
            h_left -= mol * cc.atoms[h];
            c_left -= mol * cc.atoms[c];
            let og = b.compound(name);
            outs.push((og, mol * cc.molar_kg));
        }
        let _ = n;
        if c_left > 0.0 {
            let cg = b.element(c);
            outs.insert(0, (cg, c_left * 0.012011));
        }
        if h_left > 0.0 {
            let hg = b.element(h);
            outs.push((hg, h_left * 0.001008));
        }
        let mut ins = vec![(g, 1.0)];
        let mj = b.charge_heat(1.0, t_c, 0.5);
        let Some(req) = b.with_heat(&mut ins, t_c, mj, keys) else { continue };
        let (l, p) = Builder::hours(ops, 1.0);
        let verb = if class == "coke" { "coke" } else { "refine" };
        b.row_rest_to_waste(class, format!("{verb} {mineral}"), ins, outs, "water, ammonia and sulfur gases", l, p, vec![], req);
    }
}

/// Phosphate rock (an apatite, mineral or rich ore) attacked with sulfuric acid: phosphoric acid,
/// gypsum thrown away; the uranium it carries kept where solvent extraction is known.
pub fn phosphate_rows(b: &mut Builder, g: usize) {
    let d = b.d;
    let atoms = b.m.goods[g].atoms.clone();
    let (p, ca, u) = (d.el.idx("P"), d.el.idx("Ca"), d.el.idx("U"));
    let ok = match &b.m.goods[g].kind {
        crate::menu::Kind::Mineral(mi) => d.mins.list[*mi].class == "phosphate" && atoms[ca] > 0.0,
        _ => false,
    };
    if !ok || atoms[p] <= 0.0 {
        return;
    }
    let h3po4 = b.compound("H3PO4");
    let acid = b.compound("H2SO4");
    for keep_u in [false, true] {
        if keep_u && atoms[u] <= 0.0 {
            continue;
        }
        let mut outs = vec![(h3po4, atoms[p] * 0.95 * d.cp.get("H3PO4").molar_kg)];
        let mut keys = vec!["acids"];
        if keep_u {
            if let Some(ug) = b.canon(u, Form::Oxide) {
                outs.push((ug, atoms[u] * 0.8 * b.unit_kg(u, Form::Oxide).unwrap()));
                keys.push("solvent_extraction");
            }
        }
        let water = b.water();
        let ins = vec![(g, 1.0), (acid, atoms[ca] * 0.098079), (water, 1.0)];
        let (l, pl) = Builder::hours(if keep_u { 6.0 } else { 4.0 }, 1.0);
        b.row_rest_to_waste("leach", format!("phosphoric acid from {}", b.m.goods[g].name), ins, outs, "gypsum and fluorine", l, pl, vec![], Req::new(80.0, &keys));
    }
}

/// Air liquefied and distilled (from 1895): oxygen, nitrogen and argon at nine tenths, neon,
/// krypton and xenon at half (they take more columns), the rest back to the sky; 1.5 MJ of work a
/// kilogram of air (about ten times the least work of separating it: stated).
pub fn air_rows(b: &mut Builder) {
    let d = b.d;
    let air = b.air();
    let work = b.work();
    let mut outs = Vec::new();
    for (sym, rec) in [("N", 0.9), ("O", 0.9), ("Ar", 0.9), ("Ne", 0.5), ("Kr", 0.5), ("Xe", 0.5)] {
        let e = d.el.idx(sym);
        let n = b.m.goods[air].atoms[e];
        if n <= 0.0 {
            continue;
        }
        let g = b.element(e);
        outs.push((g, n * rec * d.el.list[e].mass / 1000.0));
    }
    let ins = vec![(air, 1.0), (work, 1.5)];
    let (l, p) = Builder::hours(4.0, 1.0);
    b.row_rest_to_waste("air separation", "liquefy and distil air".into(), ins, outs, "air back to the sky", l, p, vec![], Req::new(0.0, &["cryogenics"]));
}
