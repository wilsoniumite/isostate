//! The rest of the chemistry's rules: refining a metal from its bullion
//! (fire refining, electrolytic refining, cupellation, the Parkes process,
//! parting, fractional distillation), leaching and its separations, the alkali
//! routes (the Bayer process, soda roasting), chlorination, salts from brines and
//! evaporites, metals from pure salts (reduction by hydrogen and by another metal,
//! electrolysis of molten salts and of solutions, cementation), matte smelting
//! and converting, amalgamation and cyanidation, and the purification of a mineral
//! into the compound or element it already is.

use crate::capability::Req;
use crate::menu::{Form, Kind};
use crate::rules::{Builder, F};
use crate::thermo::{Sp, K0};

fn single(b: &Builder, g: usize) -> Option<(usize, Form)> {
    match &b.m.goods[g].kind {
        Kind::Mix(c) if c.len() == 1 => Some((c[0].0, c[0].1)),
        _ => None,
    }
}

/// The variants of separating a set of elements: (extra keys, extra operations, groups that leave
/// together). Elements of one family (rare earths, zirconium and hafnium, niobium and tantalum,
/// cobalt and nickel, the platinum metals) leave together unless a way of parting them is known:
/// fractional crystallisation (40 operations for each member beyond the first: the hundreds of
/// recrystallisations of the nineteenth century) or solvent extraction (3 each). Elements of no
/// family leave one by one, at one operation each beyond the first (a precipitation, a cementation).
pub fn separations(b: &Builder, elems: &[usize]) -> Vec<(Vec<&'static str>, f64, Vec<Vec<usize>>)> {
    let mut fam: Vec<(&'static str, Vec<usize>)> = Vec::new();
    let mut lone = Vec::new();
    for &e in elems {
        match b.family(e) {
            Some(f) => match fam.iter_mut().find(|x| x.0 == f) {
                Some(x) => x.1.push(e),
                None => fam.push((f, vec![e])),
            },
            None => lone.push(e),
        }
    }
    let base = (elems.len().max(1) - 1) as f64;
    let multi: Vec<&(&str, Vec<usize>)> = fam.iter().filter(|x| x.1.len() > 1).collect();
    let all_single: Vec<Vec<usize>> = elems.iter().map(|&e| vec![e]).collect();
    if multi.is_empty() {
        return vec![(vec![], base, all_single)];
    }
    let mut out = Vec::new();
    let mut grouped: Vec<Vec<usize>> = lone.iter().map(|&e| vec![e]).collect();
    for (_, m) in &fam {
        grouped.push(m.clone());
    }
    out.push((vec![], (grouped.len().max(1) - 1) as f64, grouped));
    let extra: f64 = multi.iter().map(|x| (x.1.len() - 1) as f64).sum();
    let pgm = multi.iter().any(|x| x.0 == "platinum metals");
    if pgm && multi.len() == 1 {
        out.push((vec!["pgm_refining"], base + 20.0 * extra, all_single.clone()));
    } else {
        out.push((vec!["fractional_crystallisation"], base + 40.0 * extra, all_single.clone()));
        out.push((vec!["solvent_extraction"], base + 3.0 * extra, all_single));
    }
    out
}

/// Write the groups as goods in a form, each element's moles scaled by `rec`: (good, kg) each.
fn group_outs(b: &mut Builder, groups: &[Vec<usize>], comps: &[(usize, Form, f64)], form: impl Fn(usize) -> Form, rec: f64, label: &str) -> Vec<(usize, f64)> {
    let mut outs = Vec::new();
    for gr in groups {
        let mut cs = Vec::new();
        for &e in gr {
            let n: f64 = comps.iter().filter(|c| c.0 == e).map(|c| c.2).sum();
            cs.push((e, form(e), n * rec));
        }
        let name = if gr.len() > 1 {
            let fam = b.family(gr[0]).unwrap_or("metals");
            format!("mixed {fam} from {label}")
        } else {
            String::new()
        };
        if let Some(g) = b.mix(&cs, &name) {
            let kg: f64 = cs.iter().map(|&(e, f, n)| n * b.unit_kg(e, f).unwrap()).sum();
            outs.push((g, kg));
        }
    }
    outs
}

fn comps_kg(b: &Builder, c: &[(usize, Form, f64)]) -> f64 {
    c.iter().map(|&(e, f, n)| n * b.unit_kg(e, f).unwrap_or(0.0)).sum()
}

// ---------------------------------------------------------------- refining a bullion

pub fn refine_rows(b: &mut Builder, g: usize) {
    let d = b.d;
    let Kind::Mix(c) = b.m.goods[g].kind.clone() else { return };
    if c.len() < 2 || !c.iter().all(|x| matches!(x.1, Form::Metal | Form::Carbide)) {
        return;
    }
    let label = b.m.goods[g].name.clone();
    let metals: Vec<(usize, f64)> = c.iter().filter(|x| x.1 == Form::Metal).map(|x| (x.0, x.2)).collect();
    if metals.is_empty() {
        return;
    }
    let mass = |e: usize, n: f64| n * d.el.list[e].mass / 1000.0;
    let main = metals.iter().max_by(|a, b2| mass(a.0, a.1).partial_cmp(&mass(b2.0, b2.1)).unwrap()).unwrap().0;
    let main_n = metals.iter().find(|x| x.0 == main).unwrap().1;
    let total_kg: f64 = 1.0;
    let e0m = b.e0(main).unwrap_or(-1.0);
    let e0s = &d.e0;
    let noble = |e: usize| e0s.get(&e).is_some_and(|v| *v >= 0.7);
    let air = b.air();
    let air_o = b.air_o();
    let main_g = b.element(main);
    let minors: Vec<(usize, f64)> = metals.iter().filter(|x| x.0 != main).copied().collect();
    let minor_o2 = minors.iter().map(|x| x.1).sum::<f64>();

    // fire refining: oxidise what is less noble out; what is nobler stays, so it is allowed only when
    // the nobler part is under one per cent of the metal
    let nobler_kg: f64 = minors.iter().filter(|x| e0s.get(&x.0).is_some_and(|v| *v > e0m + 0.05)).map(|x| mass(x.0, x.1)).sum();
    if nobler_kg < 0.01 && !noble(main) {
        let pure_mp = d.el.list[main].melt_c.unwrap_or(1500.0);
        let iron_group = crate::rules::CARBON_EUTECTIC.iter().any(|x| x.0 == b.sym(main));
        let mut variants: Vec<(f64, f64, bool, Vec<&'static str>, &str)> = vec![(pure_mp + 100.0, 2.0, true, vec!["fire_refining"], "fire-refine")];
        if iron_group {
            variants.push((b.melt_c(main) + 250.0, 8.0, true, vec!["fire_refining"], "puddle"));
            variants.push((pure_mp + 100.0, 1.0, false, vec!["converter"], "blow in a converter"));
        }
        for (t_c, ops, heated, keys, verb) in variants {
            let mut ins = vec![(g, total_kg), (air, minor_o2 / air_o * 2.0)];
            let mj = if heated { b.charge_heat(1.0, t_c, 0.3) } else { 0.0 };
            let Some(req) = b.with_heat(&mut ins, t_c, mj, &keys) else { continue };
            let (l, p) = Builder::hours(ops, 1.0);
            b.row_rest_to_waste("fire refine", format!("{verb} {label}"), ins, vec![(main_g, mass(main, main_n) * 0.98)], "slag of the base metals", l, p, vec![], req);
        }
    }

    // electrolytic refining: the nobler metals fall as slime and are recovered one by one; the less
    // noble stay in the electrolyte, recovered as sulfates at half their amount where they have one
    if e0m >= -0.5 && !noble(main) {
        let slime: Vec<usize> = minors.iter().filter(|x| e0s.get(&x.0).is_some_and(|v| *v > e0m)).map(|x| x.0).collect();
        let bleed: Vec<usize> = minors.iter().filter(|x| !slime.contains(&x.0) && d.cp.canonical(x.0, "sulfate").is_some()).map(|x| x.0).collect();
        let elec = b.elec();
        let n_e = d.el.list[main].ox.first().copied().unwrap_or(2).max(1) as f64;
        let mj = main_n * n_e * F * 0.3 / 0.95 / 1e6;
        for (keys, extra, groups) in separations(b, &slime) {
            let mut outs = vec![(main_g, mass(main, main_n) * 0.995)];
            let cs: Vec<(usize, Form, f64)> = minors.iter().map(|x| (x.0, Form::Metal, x.1)).collect();
            outs.extend(group_outs(b, &groups, &cs, |_| Form::Metal, 0.9, &label));
            let bl: Vec<(usize, Form, f64)> = bleed.iter().map(|&e| (e, Form::Sulfate, minors.iter().find(|x| x.0 == e).unwrap().1 * 0.5)).collect();
            let mut ins = vec![(g, 1.0), (elec, mj)];
            if !bl.is_empty() {
                // the sulfate's sulfur and oxygen come from the acid electrolyte
                let acid = b.compound("H2SO4");
                let s_mol: f64 = bl.iter().map(|&(e, _, n)| n * b.unit_atoms(e, Form::Sulfate).unwrap()[d.el.idx("S")]).sum();
                ins.push((acid, s_mol * 0.098079));
                for &(e, f, n) in &bl {
                    if let Some(sg) = b.canon(e, f) {
                        outs.push((sg, n * b.unit_kg(e, f).unwrap()));
                    }
                }
            }
            let mut k = vec!["electricity"];
            k.extend(keys);
            let (l, p) = Builder::hours(4.0 + extra, 1.0);
            b.row_rest_to_waste("electrorefine", format!("refine {label} in a cell"), ins, outs, "spent electrolyte and slime", l, p, vec![], Req::new(60.0, &k));
        }
    }

    // cupellation: gold and silver taken out of lead (or out of copper by adding lead first, three
    // times its weight: liquation); the lead leaves as litharge
    let nobles: Vec<(usize, f64)> = minors.iter().filter(|x| noble(x.0)).copied().collect();
    if !nobles.is_empty() && !noble(main) {
        let pb = d.el.idx("Pb");
        let lead_in = if main == pb { 0.0 } else { 3.0 };
        let pb_total = if main == pb { main_n } else { lead_in / (d.el.list[pb].mass / 1000.0) };
        let mut ins = vec![(g, 1.0)];
        if lead_in > 0.0 {
            let lead = b.element(pb);
            ins.push((lead, lead_in));
        }
        let base_mol: f64 = metals.iter().filter(|x| !noble(x.0)).map(|x| x.1).sum::<f64>() + if main == pb { 0.0 } else { pb_total };
        ins.push((air, base_mol / air_o * 1.5));
        let dore: Vec<(usize, Form, f64)> = nobles.iter().map(|x| (x.0, Form::Metal, x.1 * 0.97)).collect();
        let mut outs = Vec::new();
        if let Some(dg) = b.mix(&dore, &format!("dore from {label}")) {
            outs.push((dg, comps_kg(b, &dore)));
        }
        if let Some(pbo) = b.canon(pb, Form::Oxide) {
            outs.push((pbo, pb_total * 0.95 * b.unit_kg(pb, Form::Oxide).unwrap()));
        }
        let mj = b.charge_heat(1.0 + lead_in, 1000.0, 0.0);
        if let Some(req) = b.with_heat(&mut ins, 1000.0, mj, &["cupellation"]) {
            let (l, p) = Builder::hours(10.0, 1.0 + lead_in);
            b.row_rest_to_waste("cupel", format!("cupel {label}"), ins, outs, "litharge and the base metals' oxides", l, p, vec![], req);
        }
    }

    // the Parkes process: zinc stirred into molten lead takes the silver and gold; the zinc is
    // distilled off the crust and nine tenths of it used again
    if main == d.el.idx("Pb") && !nobles.is_empty() {
        let zn = b.el_sym("Zn");
        let pbg = main_g;
        let dore: Vec<(usize, Form, f64)> = nobles.iter().map(|x| (x.0, Form::Metal, x.1 * 0.95)).collect();
        let mut outs = vec![(pbg, mass(main, main_n) * 0.99)];
        if let Some(dg) = b.mix(&dore, &format!("dore from {label}")) {
            outs.push((dg, comps_kg(b, &dore)));
        }
        outs.push((zn, 0.0135));
        let mut ins = vec![(g, 1.0), (zn, 0.015)];
        let mj = b.charge_heat(1.0, 500.0, 0.0);
        if let Some(req) = b.with_heat(&mut ins, 500.0, mj, &["parkes"]) {
            let (l, p) = Builder::hours(4.0, 1.0);
            b.row_rest_to_waste("parkes", format!("desilver {label} with zinc"), ins, outs, "dross", l, p, vec![], req);
        }
    }

    // parting: a bullion of noble metals into each (nitric acid takes the silver; the platinum
    // metals stay together unless they can be parted; base metals beside them are dissolved away)
    if noble(main) || metals.iter().all(|x| noble(x.0)) {
        let es: Vec<usize> = metals.iter().filter(|x| noble(x.0)).map(|x| x.0).collect();
        let cs: Vec<(usize, Form, f64)> = metals.iter().filter(|x| noble(x.0)).map(|x| (x.0, Form::Metal, x.1)).collect();
        for (keys, extra, groups) in separations(b, &es) {
            let outs = group_outs(b, &groups, &cs, |_| Form::Metal, 0.99, &label);
            if outs.is_empty() || (outs.len() < 2 && es.len() == metals.len()) {
                continue;
            }
            let acid = b.compound("HNO3");
            let mut ins = vec![(g, 1.0), (acid, 1.2)];
            let mut k = vec!["acids"];
            k.extend(keys);
            let mj = b.charge_heat(1.0, 100.0, 0.0);
            let Some(req) = b.with_heat(&mut ins, 100.0, mj, &k) else { continue };
            let (l, p) = Builder::hours(10.0 + extra, 1.0);
            b.row_rest_to_waste("parting", format!("part {label}"), ins, outs, "spent acid", l, p, vec![], req);
        }
    }

    // fractional distillation of a condensate of metals that boil
    if metals.iter().all(|x| d.el.list[x.0].boil_c.is_some_and(|t| t < 2000.0)) {
        let top = metals.iter().map(|x| d.el.list[x.0].boil_c.unwrap()).fold(0.0, f64::max);
        let cs: Vec<(usize, Form, f64)> = metals.iter().map(|x| (x.0, Form::Metal, x.1)).collect();
        let groups: Vec<Vec<usize>> = metals.iter().map(|x| vec![x.0]).collect();
        let outs = group_outs(b, &groups, &cs, |_| Form::Metal, 0.95, &label);
        let mut ins = vec![(g, 1.0)];
        let mj = b.charge_heat(1.0, top + 50.0, metals.iter().map(|x| x.1 * d.el.list[x.0].h_vap / 1000.0).sum());
        if let Some(req) = b.with_heat(&mut ins, top + 50.0, mj, &["condenser"]) {
            let (l, p) = Builder::hours(4.0, 1.0);
            b.row_rest_to_waste("distil", format!("distil {label} into its metals"), ins, outs, "residue", l, p, vec![], req);
        }
    }
}

// ---------------------------------------------------------------- leaching

/// Oxides acid does not take, or whose sulfate does not dissolve, or that are thrown away from the
/// liquor (iron, precipitated as goethite; the noble metals): stated.
const ACID_INSOLUBLE: [&str; 21] = ["Si", "Ti", "Zr", "Hf", "Nb", "Ta", "Sn", "Cr", "Al", "W", "Mo", "Fe", "Ca", "Ba", "Sr", "Pb", "Ag", "Au", "Pt", "Sb", "P"];

pub fn leach_rows(b: &mut Builder, g: usize) {
    let d = b.d;
    let Some(comps) = crate::rules::oxide_comps(b, g) else { return };
    let label = b.m.goods[g].name.clone();
    let soluble: Vec<usize> = comps.iter().filter(|x| {
        let s = b.sym(x.0);
        !ACID_INSOLUBLE.contains(&s) && !b.is_anion(x.0) && b.e0(x.0).is_none_or(|v| v < 0.7) && x.1 == Form::Oxide
    }).map(|x| x.0).collect();
    if soluble.is_empty() {
        return;
    }
    if comps.len() == 1 && d.cp.canonical(soluble[0], "sulfate").is_none() {
        return; // a pure oxide leached only to become its sulfate
    }
    // acid: half the oxidation state in moles of H2SO4 for each mole of metal that dissolves (the
    // gangue's lime and half its iron take theirs too)
    let mut acid_mol = 0.0;
    for &(e, f, n) in &comps {
        if f != Form::Oxide {
            continue;
        }
        let ox = d.el.list[e].ox.first().copied().unwrap_or(2).max(1) as f64;
        let s = b.sym(e);
        let k = if soluble.contains(&e) || ["Ca", "Ba", "Sr", "Mg"].contains(&s) { 1.0 } else if s == "Fe" { 0.5 } else { 0.0 };
        acid_mol += k * n * ox / 2.0;
    }
    let form_of = |e: usize| if matches!(b.sym(e), "Cu" | "Zn" | "Ni" | "Co" | "Mn" | "Cd" | "In" | "Li" | "Mg") && d.cp.canonical(e, "sulfate").is_some() { Form::Sulfate } else { Form::Oxide };
    let forms: Vec<(usize, Form)> = soluble.iter().map(|&e| (e, form_of(e))).collect();
    for (keys, extra, groups) in separations(b, &soluble) {
        let outs = group_outs(b, &groups, &comps, |e| forms.iter().find(|x| x.0 == e).unwrap().1, 0.9, &label);
        if outs.is_empty() || (comps.len() == 1 && outs[0].0 == g) {
            continue;
        }
        let acid = b.compound("H2SO4");
        let water = b.water();
        let mut ins = vec![(g, 1.0), (acid, acid_mol * 0.098079), (water, 2.0)];
        let mut k = vec!["acids"];
        k.extend(keys);
        let mj = b.charge_heat(1.0, 80.0, 0.0);
        let Some(req) = b.with_heat(&mut ins, 80.0, mj, &k) else { continue };
        let (l, p) = Builder::hours(4.0 + extra, 1.0);
        b.row_rest_to_waste("leach", format!("leach {label} with sulfuric acid"), ins, outs, "residue, gypsum and spent liquor", l, p, vec![], req);
    }
}

// ---------------------------------------------------------------- the alkali routes

pub fn alkali_rows(b: &mut Builder, g: usize) {
    let d = b.d;
    let Some(comps) = crate::rules::oxide_comps(b, g) else { return };
    let label = b.m.goods[g].name.clone();
    let idx = |s: &str| d.el.idx(s);
    let n_of = |e: usize| comps.iter().filter(|x| x.0 == e && x.1 == Form::Oxide).map(|x| x.2).sum::<f64>();
    let al = idx("Al");
    let si_kg = n_of(idx("Si")) * 0.06008;
    let al_n = n_of(al);
    // the Bayer process: alumina dissolved in hot caustic soda and crystallised back pure; silica
    // takes its weight of soda into the red mud with it
    if al_n > 0.0 && comps.len() > 1 {
        for with_ga in [false, true] {
            let ga = idx("Ga");
            if with_ga && n_of(ga) == 0.0 {
                continue;
            }
            let mut outs = Vec::new();
            if let Some(a) = b.canon(al, Form::Oxide) {
                outs.push((a, al_n * 0.92 * b.unit_kg(al, Form::Oxide).unwrap()));
            }
            let mut keys = vec!["bayer"];
            if with_ga {
                if let Some(x) = b.canon(ga, Form::Oxide) {
                    outs.push((x, n_of(ga) * 0.7 * b.unit_kg(ga, Form::Oxide).unwrap()));
                }
                keys.push("electricity");
            }
            let soda = b.canon(idx("Na"), Form::Hydroxide).unwrap();
            let water = b.water();
            let mut ins = vec![(g, 1.0), (soda, 0.1 * outs[0].1 + si_kg), (water, 3.0)];
            // digestion at 250 C and calcining the hydrate at 1100 C
            let mj = b.charge_heat(1.0, 250.0, 0.0) + outs[0].1 * 2.0;
            let Some(req) = b.with_heat(&mut ins, 1100.0, mj, &keys) else { continue };
            let (l, p) = Builder::hours(6.0 + if with_ga { 2.0 } else { 0.0 }, 1.0);
            b.row_rest_to_waste("bayer", format!("the Bayer process on {label}{}", if with_ga { ", keeping the gallium" } else { "" }), ins, outs, "red mud and spent liquor", l, p, vec![], req);
        }
    }
    // soda roasting: tungsten, molybdenum, vanadium, chromium and aluminium taken into soda at
    // 1000 C, leached with water and precipitated each as its oxide
    let amph: Vec<usize> = ["W", "Mo", "V", "Cr", "Al"].iter().map(|s| idx(s)).filter(|&e| n_of(e) > 0.0).collect();
    if !amph.is_empty() && !(amph.len() == 1 && comps.len() == 1) {
        let na2co3 = b.canon(idx("Na"), Form::Carbonate).unwrap();
        let soda_mol: f64 = amph.iter().map(|&e| n_of(e) * if b.sym(e) == "V" { 0.5 } else { 1.0 }).sum::<f64>() * 1.5;
        let groups: Vec<Vec<usize>> = amph.iter().map(|&e| vec![e]).collect();
        let outs = group_outs(b, &groups, &comps, |_| Form::Oxide, 0.85, &label);
        let air = b.air();
        let air_o = b.air_o();
        let mut ins = vec![(g, 1.0), (na2co3, soda_mol * 0.10599), (air, 0.5 / air_o)];
        let mj = b.charge_heat(1.0 + soda_mol * 0.106, 1000.0, 0.0);
        if let Some(req) = b.with_heat(&mut ins, 1000.0, mj, &["alkali"]) {
            let (l, p) = Builder::hours(8.0 + amph.len() as f64, 1.0);
            b.row_rest_to_waste("alkali", format!("roast {label} with soda and leach"), ins, outs, "residue and spent liquor", l, p, vec![], req);
        }
    }
}

// ---------------------------------------------------------------- chlorination

pub fn chlorinate_rows(b: &mut Builder, g: usize) {
    let d = b.d;
    let Some(comps) = crate::rules::oxide_comps(b, g) else { return };
    let label = b.m.goods[g].name.clone();
    let t = 1000.0 + K0;
    let c_el = d.el.idx("C");
    let cl = d.el.idx("Cl");
    let co = Sp::C(d.cp.idx("CO"));
    let thrown = ["Fe", "Ca", "Na", "K"];
    let mut keep = Vec::new();
    let mut o_mol = 0.0;
    let mut cl_mol = 0.0;
    for &(e, f, n) in &comps {
        if f != Form::Oxide || thrown.contains(&b.sym(e)) {
            continue;
        }
        let (Some(ox), Some(ch)) = (d.cp.canonical(e, "oxide"), d.cp.canonical(e, "chloride")) else { continue };
        let Ok(r) = b.th.balance(&[Sp::C(ox), Sp::E(c_el), Sp::E(cl)], &[Sp::C(ch), co], 0) else { continue };
        if b.th.dg(&r, t) >= 0.0 {
            continue;
        }
        keep.push(e);
        o_mol += n * b.unit_atoms(e, Form::Oxide).unwrap()[d.el.idx("O")];
        cl_mol += n * b.unit_atoms(e, Form::Chloride).unwrap()[cl];
    }
    if keep.is_empty() || (comps.len() == 1 && false) {
        return;
    }
    for (keys, extra, groups) in separations(b, &keep) {
        let outs = group_outs(b, &groups, &comps, |_| Form::Chloride, 0.92, &label);
        if outs.is_empty() {
            continue;
        }
        let carbon = b.element(c_el);
        let chlorine = b.element(cl);
        let mut ins = vec![(g, 1.0), (carbon, o_mol * 0.012011), (chlorine, cl_mol * 0.03545)];
        let mut k = vec!["chlorination"];
        k.extend(keys);
        let mj = b.charge_heat(1.0, 1000.0, 0.0);
        let Some(req) = b.with_heat(&mut ins, 1000.0, mj, &k) else { continue };
        let (l, p) = Builder::hours(6.0 + extra, 1.0);
        b.row_rest_to_waste("chlorinate", format!("chlorinate {label}"), ins, outs, "residue and furnace gas", l, p, vec![], req);
    }
}

/// A pure oxide into its fluoride with hydrogen fluoride, or into its chloride with hydrogen
/// chloride, where the free energy says it goes at 300 C.
pub fn halide_rows(b: &mut Builder, g: usize) {
    let d = b.d;
    let Some((e, Form::Oxide)) = single(b, g) else { return };
    let ox = d.cp.canonical(e, "oxide").unwrap();
    for (role, form, acid, gas) in [("fluoride", Form::Fluoride, "HF", "HF"), ("chloride", Form::Chloride, "HCl", "HCl")] {
        let Some(x) = d.cp.canonical(e, role) else { continue };
        let h2o = Sp::C(d.cp.idx("H2O"));
        let o2 = Sp::E(d.el.idx("O"));
        let hx = Sp::C(d.cp.idx(gas));
        // MxOy + HX -> MXz + H2O (+ O2 if the oxide is higher than the halide)
        let r = b.th.balance(&[Sp::C(ox), hx], &[Sp::C(x), h2o], 0).or_else(|_| b.th.balance(&[Sp::C(ox), hx], &[Sp::C(x), h2o, o2], 0));
        let Ok(r) = r else { continue };
        if b.th.dg(&r, 300.0 + K0) >= 0.0 {
            continue;
        }
        let per = -r[0].1; // moles of oxide (1)
        let _ = per;
        let n_hx = -r.iter().find(|y| y.0 == hx).unwrap().1;
        let n_x = r.iter().find(|y| y.0 == Sp::C(x)).unwrap().1;
        let oxk = d.cp.list[ox].molar_kg;
        let hxg = b.compound(acid);
        let xg = b.canon(e, form).unwrap();
        let mut ins = vec![(g, oxk), (hxg, n_hx * d.cp.get(gas).molar_kg)];
        let outs = vec![(xg, n_x * d.cp.list[x].molar_kg)];
        let mj = b.charge_heat(oxk, 300.0, 0.0);
        let Some(req) = b.with_heat(&mut ins, 300.0, mj, &["acids"]) else { continue };
        let (l, p) = Builder::hours(3.0, oxk);
        b.row_rest_to_waste("halide", format!("{} to {} with {acid}", d.cp.list[ox].name, d.cp.list[x].name), ins, outs, "steam", l, p, vec![], req);
    }
}

// ---------------------------------------------------------------- metals from pure salts

/// Hydrogen takes the oxygen from a pure oxide where the free energy says it goes, at 400 to
/// 1200 C, leaving a powder of the metal.
pub fn hydrogen_rows(b: &mut Builder, g: usize) {
    let d = b.d;
    let Some((e, Form::Oxide)) = single(b, g) else { return };
    let Some(on) = b.redox[e].h2_onset else { return };
    let t_c = (on - K0).max(400.0);
    if t_c > 1200.0 || b.boils_below(e, t_c) {
        return;
    }
    let o = d.el.idx("O");
    let ua = b.unit_atoms(e, Form::Oxide).unwrap();
    let ukg = b.unit_kg(e, Form::Oxide).unwrap();
    let h = b.el_sym("H");
    let mg = b.element(e);
    let mut ins = vec![(g, ukg), (h, ua[o] * 2.0 * 0.001008)];
    let mj = b.charge_heat(ukg, t_c, 0.0);
    let Some(req) = b.with_heat(&mut ins, t_c, mj, &["hydrogen_reduction"]) else { return };
    let (l, p) = Builder::hours(4.0, ukg);
    b.row_rest_to_waste("hydrogen", format!("reduce {} with hydrogen at {t_c:.0} C", b.m.goods[g].name), ins, vec![(mg, d.el.list[e].mass / 1000.0 * 0.98)], "steam", l, p, vec![], req);
}

/// One metal freed from its pure oxide, chloride or fluoride by a more reactive one (aluminium,
/// magnesium, calcium, sodium, silicon), at the lowest band where the free energy says it goes;
/// the reactive metals (whose oxide lies below -650 kJ a mole of O2 at 1000 C) only under argon (the
/// Kroll process's craft), with 0.02 kg of argon a kg of metal.
pub fn metallothermic_rows(b: &mut Builder, g: usize) {
    let d = b.d;
    let Some((e, form)) = single(b, g) else { return };
    if !matches!(form, Form::Oxide | Form::Chloride | Form::Fluoride) {
        return;
    }
    let comp = d.cp.canonical(e, form.role()).unwrap();
    let reactive = b.th.ellingham(e, 1273.15).is_some_and(|x| x < -650.0);
    for rs in ["Al", "Mg", "Ca", "Na", "Si"] {
        let r = d.el.idx(rs);
        if r == e {
            continue;
        }
        let Some(rc) = d.cp.canonical(r, form.role()) else { continue };
        let Ok(rx) = b.th.balance(&[Sp::C(comp), Sp::E(r)], &[Sp::E(e), Sp::C(rc)], 0) else { continue };
        let mut found = None;
        for &bd in crate::energy::BANDS.iter().skip(2) {
            let t_c = bd as f64;
            if b.th.dg(&rx, t_c + K0) < 0.0 {
                found = Some(t_c);
                break;
            }
        }
        let Some(t_c) = found else { continue };
        let gas = b.boils_below(e, t_c);
        let mut keys = vec!["metallothermy"];
        if gas {
            keys.push("condenser");
        }
        if reactive {
            keys.push("kroll");
        }
        let n_r = -rx.iter().find(|y| y.0 == Sp::E(r)).unwrap().1;
        let n_e = rx.iter().find(|y| y.0 == Sp::E(e)).unwrap().1;
        let n_rc = rx.iter().find(|y| y.0 == Sp::C(rc)).unwrap().1;
        let ck = d.cp.list[comp].molar_kg;
        let rg = b.element(r);
        let mg = b.element(e);
        let Some(rcg) = b.canon(r, form) else { continue };
        let metal_kg = n_e * d.el.list[e].mass / 1000.0;
        let mut ins = vec![(g, ck), (rg, n_r * d.el.list[r].mass / 1000.0)];
        if reactive {
            let ar = b.el_sym("Ar");
            ins.push((ar, 0.02 * metal_kg));
        }
        let outs = vec![(mg, metal_kg * 0.95), (rcg, n_rc * d.cp.list[rc].molar_kg)];
        let dh = b.th.dh(&rx, t_c + K0) / 1000.0;
        let mj = b.charge_heat(ck, t_c, dh);
        let Some(req) = b.with_heat(&mut ins, t_c, mj, &keys) else { continue };
        let (l, p) = Builder::hours(if reactive { 12.0 } else { 8.0 }, ck);
        b.row_rest_to_waste("metallothermic", format!("reduce {} with {} at {t_c:.0} C", b.m.goods[g].name, d.el.list[r].name), ins, outs, "argon and losses", l, p, vec![], req);
    }
}

/// Electrolysis: a pure molten chloride or fluoride into its metal and halogen; alumina (or a rare
/// earth's oxide) in a bath of its fluoride with a carbon anode (the Hall-Heroult cell); a pure
/// sulfate in water into its metal and sulfuric acid. The cell's voltage: the reaction's free
/// energy over nF, plus 1.0 V of over-voltage and resistance (2.5 V in a molten oxide cell: an
/// aluminium cell's 4 to 4.5 V against its 1.2 V of free energy), at 85 or 90 per cent of the current.
pub fn electro_rows(b: &mut Builder, g: usize) {
    let d = b.d;
    let Some((e, form)) = single(b, g) else { return };
    let elec = b.elec();
    let mg = b.element(e);
    let m_kg = d.el.list[e].mass / 1000.0;
    match form {
        Form::Chloride | Form::Fluoride => {
            let comp = d.cp.canonical(e, form.role()).unwrap();
            let x = d.el.idx(if form == Form::Chloride { "Cl" } else { "F" });
            let Ok(rx) = b.th.balance(&[Sp::C(comp)], &[Sp::E(e), Sp::E(x)], 0) else { return };
            let t_c = b.melt_c(e).max(700.0) + 50.0;
            if b.boils_below(e, t_c) && b.d.el.list[e].phase != 'g' && false {
                return;
            }
            let n_m = rx.iter().find(|y| y.0 == Sp::E(e)).unwrap().1;
            let n_x = rx.iter().find(|y| y.0 == Sp::E(x)).unwrap().1;
            let n_el = n_x; // one electron for each halogen atom
            let dg = b.th.dg(&rx, t_c + K0);
            let v = dg * 1000.0 / (n_el * F) + 1.0;
            let mj = n_el * F * v / 0.85 / 1e6;
            let xg = b.element(x);
            let ck = d.cp.list[comp].molar_kg;
            let mut keys = vec!["electricity"];
            if b.boils_below(e, t_c) {
                keys.push("condenser");
            }
            let ins = vec![(g, ck), (elec, mj)];
            let outs = vec![(mg, n_m * m_kg * 0.97), (xg, n_x * d.el.list[x].mass / 1000.0 * 0.95)];
            let (l, p) = Builder::hours(8.0, ck);
            b.row_rest_to_waste("electrolysis", format!("electrolyse molten {}", d.cp.list[comp].name), ins, outs, "losses", l, p, vec![], Req::new(t_c, &keys));
        }
        Form::Oxide => {
            // in a bath of fluoride, with a carbon anode burning to CO2
            let ox = d.cp.canonical(e, "oxide").unwrap();
            let bath = if b.sym(e) == "Al" { Some(b.compound("Na3AlF6")) } else if b.d.el.list[e].rare_earth() { b.canon(e, Form::Fluoride) } else { None };
            let Some(bath) = bath else { return };
            let c_el = d.el.idx("C");
            let co2 = Sp::C(d.cp.idx("CO2"));
            let Ok(rx) = b.th.balance(&[Sp::C(ox), Sp::E(c_el)], &[Sp::E(e), co2], 0) else { return };
            let t_c = b.melt_c(e).max(960.0) + 20.0;
            let n_m = rx.iter().find(|y| y.0 == Sp::E(e)).unwrap().1;
            let n_c = -rx.iter().find(|y| y.0 == Sp::E(c_el)).unwrap().1;
            let n_el = 4.0 * n_c;
            let v = b.th.dg(&rx, t_c + K0) * 1000.0 / (n_el * F) + 2.5;
            let mj = n_el * F * v / 0.9 / 1e6;
            let carbon = b.element(c_el);
            let ok = d.cp.list[ox].molar_kg;
            let metal = n_m * m_kg;
            let ins = vec![(g, ok), (carbon, n_c * 0.012011 * 1.2), (bath, 0.02 * metal), (elec, mj)];
            let (l, p) = Builder::hours(10.0, ok);
            b.row_rest_to_waste("electrolysis", format!("electrolyse {} in molten fluoride", d.cp.list[ox].name), ins, vec![(mg, metal * 0.95)], "anode gas and spent bath", l, p, vec![], Req::new(t_c, &["electricity"]));
        }
        Form::Sulfate => {
            let Some(e0) = b.e0(e) else { return };
            if e0 < -1.2 {
                return;
            }
            let su = d.cp.canonical(e, "sulfate").unwrap();
            let h2o = Sp::C(d.cp.idx("H2O(l)"));
            let acid = Sp::C(d.cp.idx("H2SO4"));
            let o2 = Sp::E(d.el.idx("O"));
            let Ok(rx) = b.th.balance(&[Sp::C(su), h2o], &[Sp::E(e), acid, o2], 0) else { return };
            let n_m = rx.iter().find(|y| y.0 == Sp::E(e)).unwrap().1;
            let n_o = rx.iter().find(|y| y.0 == o2).unwrap().1;
            let n_el = 2.0 * n_o;
            let v = 1.23 - e0 + 1.0;
            let mj = n_el * F * v / 0.9 / 1e6;
            let sk = d.cp.list[su].molar_kg;
            let n_w = -rx.iter().find(|y| y.0 == h2o).unwrap().1;
            let n_a = rx.iter().find(|y| y.0 == acid).unwrap().1;
            let water = b.water();
            let ag = b.compound("H2SO4");
            let ins = vec![(g, sk), (water, n_w * 0.018015), (elec, mj)];
            let outs = vec![(mg, n_m * m_kg * 0.98), (ag, n_a * 0.098079 * 0.98)];
            let (l, p) = Builder::hours(4.0, sk);
            b.row_rest_to_waste("electrowin", format!("electrowin {} from {}", d.el.list[e].name, d.cp.list[su].name), ins, outs, "oxygen", l, p, vec![], Req::new(60.0, &["electricity"]));
        }
        _ => {}
    }
}

/// Cementation: a metal thrown down from its sulfate's solution by a less noble one (scrap iron
/// or zinc dust), where their potentials differ by 0.3 V or more.
pub fn cement_rows(b: &mut Builder, g: usize) {
    let d = b.d;
    let Some((e, Form::Sulfate)) = single(b, g) else { return };
    let Some(e0) = b.e0(e) else { return };
    let su = d.cp.canonical(e, "sulfate").unwrap();
    for rs in ["Fe", "Zn"] {
        let r = d.el.idx(rs);
        if r == e || b.e0(r).is_none_or(|v| v + 0.3 > e0) {
            continue;
        }
        let Some(rsu) = d.cp.canonical(r, "sulfate") else { continue };
        let Ok(rx) = b.th.balance(&[Sp::C(su), Sp::E(r)], &[Sp::E(e), Sp::C(rsu)], 0) else { continue };
        let n_r = -rx.iter().find(|y| y.0 == Sp::E(r)).unwrap().1;
        let n_m = rx.iter().find(|y| y.0 == Sp::E(e)).unwrap().1;
        let n_rs = rx.iter().find(|y| y.0 == Sp::C(rsu)).unwrap().1;
        let rg = b.element(r);
        let mg = b.element(e);
        let rsg = b.canon(r, Form::Sulfate).unwrap();
        let sk = d.cp.list[su].molar_kg;
        let ins = vec![(g, sk), (rg, n_r * d.el.list[r].mass / 1000.0 * 1.2)];
        let outs = vec![(mg, n_m * d.el.list[e].mass / 1000.0 * 0.97), (rsg, n_rs * d.cp.list[rsu].molar_kg)];
        let (l, p) = Builder::hours(2.0, sk);
        b.row_rest_to_waste("cement", format!("throw down {} from {} with {}", d.el.list[e].name, d.cp.list[su].name, d.el.list[r].name), ins, outs, "spent liquor", l, p, vec![], Req::new(25.0, &[]));
    }
}

// ---------------------------------------------------------------- matte smelting and converting

/// A copper or nickel sulfide smelted with silica to a matte, and the matte blown with air: the
/// iron goes to a slag, the sulfur to SO2, and what is nobler than iron (cobalt, nickel, copper,
/// silver, gold, the platinum metals, selenium, tellurium, bismuth) gathers in a bullion; zinc,
/// lead, antimony, arsenic and mercury leave in the fume. Without the converter the matte is
/// roasted and smelted over and again (the Welsh process, five times the operations); with acids
/// known the SO2 is kept for sulfuric acid.
pub fn matte_rows(b: &mut Builder, g: usize) {
    let d = b.d;
    let Kind::Mineral(mi) = b.m.goods[g].kind else { return };
    let mm = &d.mins.list[mi];
    if !mm.sulfidic() {
        return;
    }
    let atoms = b.m.goods[g].atoms.clone();
    let cu = d.el.idx("Cu");
    let ni = d.el.idx("Ni");
    let kg = |e: usize| atoms[e] * d.el.list[e].mass / 1000.0;
    if kg(cu) + kg(ni) < 0.05 {
        return;
    }
    let fume = ["Zn", "Pb", "Sb", "As", "Hg", "Sn", "Mo", "Tl", "Cd", "In", "Ge", "Ga", "W"];
    let mut bullion = Vec::new();
    for (e, &n) in atoms.iter().enumerate() {
        if n <= 0.0 || (b.is_anion(e) && !matches!(b.sym(e), "Se" | "Te")) {
            continue;
        }
        if fume.contains(&b.sym(e)) {
            continue;
        }
        if matches!(b.sym(e), "Se" | "Te") || b.e0(e).is_some_and(|v| v > -0.3) {
            bullion.push((e, Form::Metal, n * 0.97));
        }
    }
    let fe = d.el.idx("Fe");
    let s = atoms[d.el.idx("S")];
    let o = d.el.idx("O");
    let air = b.air();
    let air_o = b.air_o();
    let o_need = 2.0 * s + atoms[fe] - atoms[o];
    let silica = b.canon(d.el.idx("Si"), Form::Oxide).unwrap();
    let Some(bg) = b.mix(&bullion, &format!("blister from {}", mm.name)) else { return };
    let bkg = comps_kg(b, &bullion);
    for (keys, ops, keep_so2) in [(vec![], 30.0, false), (vec!["converter"], 6.0, false), (vec!["converter", "acids"], 7.0, true)] {
        let mut ins = vec![(g, 1.0), (silica, kg(fe) * 0.55), (air, o_need.max(0.0) / air_o)];
        let mut outs = vec![(bg, bkg)];
        if keep_so2 {
            let so2 = b.compound("SO2");
            outs.push((so2, s * 0.9 * 0.064066));
        }
        let mj = b.charge_heat(1.0, 1250.0, -10.0 * s * 0.03206);
        let Some(req) = b.with_heat(&mut ins, 1250.0, mj, &keys) else { continue };
        let (l, p) = Builder::hours(ops, 1.0);
        let how = if keys.is_empty() { "roast and smelt over and again" } else { "smelt to matte and convert" };
        b.row_rest_to_waste("matte", format!("{how}: {}", mm.name), ins, outs, "slag, SO2 and fume", l, p, vec![], req);
    }
}

// ---------------------------------------------------------------- gold and silver: mercury and cyanide

pub fn precious_rows(b: &mut Builder, g: usize) {
    let d = b.d;
    let (au, ag) = (d.el.idx("Au"), d.el.idx("Ag"));
    // (moles of Au and Ag per kg, by how they are held: free metal, silver sulfide, telluride, locked)
    let mut held: Vec<(usize, f64, &str)> = Vec::new();
    let add_mineral = |mi: usize, frac: f64, held: &mut Vec<(usize, f64, &str)>| {
        let mm = &d.mins.list[mi];
        let how = if mm.class == "native" { "free" } else if mm.name == "acanthite" { "sulfide" } else if mm.class == "telluride" { "telluride" } else if mm.name.contains("auriferous") { "locked" } else { return };
        for e in [au, ag] {
            if mm.atoms[e] > 0.0 {
                held.push((e, frac * mm.atoms[e] / mm.molar_kg, how));
            }
        }
    };
    let label = b.m.goods[g].name.clone();
    match b.m.goods[g].kind.clone() {
        Kind::Mineral(mi) => add_mineral(mi, 1.0, &mut held),
        Kind::Crushed(oi) => {
            for &(mi, f) in &d.ores[oi].minerals[..d.ores[oi].n_valuable] {
                add_mineral(mi, f, &mut held);
            }
        }
        Kind::Mix(c) => {
            if c.len() > 1 {
                for &(e, f, n) in &c {
                    if (e == au || e == ag) && f == Form::Metal {
                        held.push((e, n, "free"));
                    }
                }
            }
        }
        _ => {}
    }
    if held.is_empty() {
        return;
    }
    let other_kg: f64 = 1.0;
    for (how, key, rec) in [
        ("amalgamate", "amalgamation", [("free", 0.6), ("sulfide", 0.4), ("telluride", 0.0), ("locked", 0.0)]),
        ("cyanide", "cyanide", [("free", 0.93), ("sulfide", 0.85), ("telluride", 0.5), ("locked", 0.2)]),
    ] {
        let mut dore = Vec::new();
        for &(e, n, h) in &held {
            let r = rec.iter().find(|x| x.0 == h).unwrap().1;
            if r > 0.0 {
                dore.push((e, Form::Metal, n * r));
            }
        }
        let Some(dg) = b.mix(&dore, &format!("dore from {label}")) else { continue };
        let dkg = comps_kg(b, &dore);
        let mut ins = vec![(g, other_kg)];
        if how == "amalgamate" {
            let hg = b.el_sym("Hg");
            ins.push((hg, dkg * 1.0 + 0.0001));
        } else {
            let nacn = b.compound("NaCN");
            let zn = b.el_sym("Zn");
            let lime = b.canon(d.el.idx("Ca"), Form::Oxide).unwrap();
            ins.push((nacn, 0.0005));
            ins.push((zn, 0.00003));
            ins.push((lime, 0.001));
        }
        let (l, p) = Builder::hours(if how == "amalgamate" { 3.0 } else { 2.0 }, 1.0);
        b.row_rest_to_waste(if how == "amalgamate" { "amalgamate" } else { "cyanide" }, format!("{how} {label}"), ins, vec![(dg, dkg)], "tailings", l, p, vec![], Req::new(25.0, &[key]));
    }
}

// ---------------------------------------------------------------- salts and purification

/// A mineral that already is a listed compound or one element (or is one with water of hydration,
/// or with traces under two per cent of its atoms) as that compound or element.
pub fn purify_rows(b: &mut Builder, g: usize) {
    let d = b.d;
    let Kind::Mineral(mi) = b.m.goods[g].kind else { return };
    let mm = &d.mins.list[mi];
    let (h, o) = (d.el.idx("H"), d.el.idx("O"));
    let n_el = mm.atoms.iter().filter(|a| **a > 0.0).count();
    // a native alloy (gold with silver, platinum with its group): melted into a bullion
    if mm.class == "native" && n_el > 1 {
        let comps: Vec<(usize, Form, f64)> = mm.atoms.iter().enumerate().filter(|(_, a)| **a > 0.0).map(|(e, a)| (e, Form::Metal, a / mm.molar_kg)).collect();
        let Some(bg) = b.mix(&comps, &format!("bullion of {}", mm.name)) else { return };
        let top = comps.iter().map(|c| d.el.list[c.0].melt_c.unwrap_or(1000.0)).fold(0.0, f64::max).min(1800.0);
        let mut ins = vec![(g, 1.0)];
        let mj = b.charge_heat(1.0, top + 50.0, 0.1);
        let Some(req) = b.with_heat(&mut ins, top + 50.0, mj, &[]) else { return };
        let (l, p) = Builder::hours(1.0, 1.0);
        b.row_rest_to_waste("purify", format!("melt {}", mm.name), ins, vec![(bg, 0.99)], "losses", l, p, vec![], req);
        return;
    }
    // one element
    if n_el == 1 {
        let e = mm.atoms.iter().position(|a| *a > 0.0).unwrap();
        let eg = b.element(e);
        let (l, p) = Builder::hours(0.5, 1.0);
        b.row_rest_to_waste("purify", format!("purify {}", mm.name), vec![(g, 1.0)], vec![(eg, 0.99)], "losses", l, p, vec![], Req::default());
        return;
    }
    // a listed compound, less up to ten waters, or with small traces
    for k in 0..=20 {
        let w = k as f64 * 0.5;
        if mm.atoms[h] < 2.0 * w - 1e-9 || mm.atoms[o] < w - 1e-9 {
            break;
        }
        let mut a = mm.atoms.clone();
        a[h] -= 2.0 * w;
        a[o] -= w;
        let total: f64 = a.iter().sum();
        let hit = d.cp.list.iter().position(|c| {
            let off: f64 = c.atoms.iter().zip(&a).map(|(x, y)| (x - y).abs()).sum();
            off <= 0.02 * total
        });
        if let Some(ci) = hit {
            let cg = b.compound(&d.cp.list[ci].name.clone());
            let ratio = d.cp.list[ci].molar_kg / mm.molar_kg;
            let mut ins = vec![(g, 1.0)];
            let t = if k > 0 { 200.0 } else { 25.0 };
            let mj = if k > 0 { w * 0.018015 / mm.molar_kg * 2.6 } else { 0.0 };
            let Some(req) = b.with_heat(&mut ins, t, mj, &[]) else { return };
            let (l, p) = Builder::hours(0.5, 1.0);
            b.row_rest_to_waste("purify", format!("purify {} to {}", mm.name, d.cp.list[ci].name), ins, vec![(cg, ratio * 0.98)], "water and traces", l, p, vec![], req);
            return;
        }
    }
}

/// Salts: a brine or sea water evaporated in pans by the sun (on land: a metre of water a year) or
/// over a fire, its dissolved salts crystallised each apart; and an evaporite's double salts
/// (carnallite, polyhalite, glauberite) dissolved and crystallised into their simple salts.
pub fn salts_rows(b: &mut Builder, g: usize) {
    let d = b.d;
    match b.m.goods[g].kind.clone() {
        Kind::Ore(oi) => {
            let o = &d.ores[oi];
            let dt = &d.deposits[o.deposit];
            if !matches!(dt.method.as_str(), "brine" | "sea") {
                return;
            }
            let water_frac: f64 = o.minerals.iter().filter(|x| d.mins.list[x.0].name == "water").map(|x| x.1).sum();
            let mut outs = Vec::new();
            for &(mi, f) in &o.minerals {
                let mm = &d.mins.list[mi];
                if mm.class != "dissolved" || mm.name == "water" {
                    continue;
                }
                let Some(ci) = d.cp.by_atoms(&mm.atoms) else { continue };
                let rec = match mm.name.as_str() {
                    "dissolved sodium chloride" => 0.9,
                    "dissolved potassium chloride" => 0.8,
                    "dissolved magnesium chloride" | "dissolved magnesium sulfate" => 0.7,
                    "dissolved calcium sulfate" => 0.9,
                    _ => 0.5,
                };
                let cg = b.compound(&d.cp.list[ci].name.clone());
                outs.push((cg, f * rec));
            }
            if outs.is_empty() {
                return;
            }
            let pans = b.m.add_site("salt pans", Some(d.world.land_km2 * 100.0 * 1e-4), "ha a year");
            let (l, p) = (0.01 * water_frac / 1000.0, 0.005 * water_frac / 1000.0);
            b.row_rest_to_waste("evaporate", format!("evaporate {} in pans in the sun", o.name), vec![(g, 1.0)], outs.clone(), "water to the sky and the bitterns", l, p,
                vec![(pans, water_frac / 1e7)], Req::default());
            let mut ins = vec![(g, 1.0)];
            if let Some(req) = b.with_heat(&mut ins, 110.0, water_frac * 2.6, &[]) {
                let (l2, p2) = Builder::hours(1.0, 1.0);
                b.row_rest_to_waste("evaporate", format!("boil {} over a fire", o.name), ins, outs, "steam and the bitterns", l2, p2, vec![], req);
            }
        }
        Kind::Mineral(mi) => {
            let mm = &d.mins.list[mi];
            if !mm.soluble() || mm.class == "dissolved" {
                return;
            }
            let atoms = &mm.atoms;
            let has = |s: &str| atoms[d.el.idx(s)] > 0.0;
            let form = if has("Cl") { Form::Chloride } else if has("F") { Form::Fluoride } else if has("S") { Form::Sulfate } else if has("C") { Form::Carbonate } else { return };
            let mut comps = Vec::new();
            for (e, &n) in atoms.iter().enumerate() {
                if n > 0.0 && !b.is_anion(e) && b.sym(e) != "B" {
                    comps.push((e, form, n / mm.molar_kg * 0.95));
                }
            }
            if comps.len() < 2 {
                return;
            }
            let groups: Vec<Vec<usize>> = comps.iter().map(|c| vec![c.0]).collect();
            let outs = group_outs(b, &groups, &comps, |_| form, 1.0, &mm.name);
            let (l, p) = Builder::hours(2.0, 1.0);
            let mut ins = vec![(g, 1.0)];
            let Some(req) = b.with_heat(&mut ins, 100.0, 0.5, &[]) else { return };
            b.row_rest_to_waste("salts", format!("dissolve and crystallise {}", mm.name), ins, outs, "water and mother liquor", l, p, vec![], req);
        }
        _ => {}
    }
}
