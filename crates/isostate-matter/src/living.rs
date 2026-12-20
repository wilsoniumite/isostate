//! What grows: timber, fibres, crops with their nitrogen, phosphorus and
//! potassium, animals and what they give, and the templates of food and cloth.
//!
//! The land carries its own fertility. A hectare of farmland for a year is a good
//! (`nat:land`) made by a row of nature on the farmland site, holding the
//! nutrients a soil gives unaided in a year (stated: 30 kg of nitrogen, 6 of
//! phosphorus and 30 of potassium, a temperate soil's mineralisation and
//! weathering). A crop's row takes a hectare and whatever more nitrogen,
//! phosphorus and potassium its yield needs, from clover, manure, nitrate,
//! saltpetre, ammonia, rock phosphate, superphosphate, potash or wood ash; its
//! carbon from the air's carbon dioxide, its hydrogen from water. So every crop
//! row conserves atoms, and yield per hectare is chosen against the price of land
//! and of each nutrient (Liebig's minimum, written as rows).
//!
//! Numbers a tonne of crop takes from the soil (whole plant, the grain's or
//! fibre's share and the straw's, the agronomy handbooks' round values): wheat 25
//! kg N, 4.5 P, 20 K; hay 15, 3, 18; flax 60, 10, 60 a tonne of fibre; hemp the
//! same; cotton lint 100, 20, 60. Yields above 3.5 t of wheat a hectare need
//! short-strawed wheat (tall wheat falls over under heavy nitrogen).

use crate::capability::Req;
use crate::materials::supply;
use crate::menu::{Good, Kind};
use crate::principles::{key, Ctx};

pub const SOIL_N: f64 = 30.0;
pub const SOIL_P: f64 = 6.0;
pub const SOIL_K: f64 = 30.0;

/// A grown good with atoms, from formulas and mass fractions.
pub fn nat(c: &mut Ctx, k: &str, name: &str, comp: &[(&str, f64)]) -> usize {
    let el = &c.d().el;
    let mut atoms = vec![0.0; el.n()];
    for (f, w) in comp {
        let a = crate::formula::parse(f, el).unwrap_or_else(|e| panic!("{e}"));
        let mk = crate::formula::molar_kg(&a, el);
        for (x, y) in atoms.iter_mut().zip(&a) {
            *x += w / mk * y;
        }
    }
    c.b.m.add_good(format!("nat:{k}"), Good { name: name.into(), kind: Kind::Mix(vec![]), atoms }).0
}

fn req(keys: &[&str]) -> Req {
    Req { t_c: 0.0, keys: keys.iter().map(|k| key(k)).collect(), engine: 0.0, ..Req::default() }
}

/// Hours a tonne of wheat takes beyond the field's own work (the plough, the sowing,
/// the sickle): the work of the farm's year that grows with the crop rather than the acre, threshing and
/// dressing by flail, carting the sheaves and the grain, carting and spreading the dung, the hedges and the
/// ditches, the horses' keep and the market. Without it a hand in 1750 grew a tonne in 176 hours, enough to feed
/// ten people where England fed four or five (docs/designs/goods.md, piece 4).
///
/// Sized on G. Clark, Econ 110A, chapter 12 (UC Davis, 2001), p. 3: "in 1850 each male agricultural worker produced
/// the equivalent of 250 bushels of wheat per year", and for most tasks the labour followed total output rather than
/// the acreage. At 300 days of 10 hours (the same chapter, p. 1) and 27.2 kg a bushel that is 441 hours a tonne
/// of wheat-equivalent, all of a farm's work. The field's work here (120 hours a hectare and 30 a tonne at 1.5 t)
/// and the horses' draught folded in come to 176 hours a tonne at the compile, of the row's units of 0.974 kg; 245
/// more a tonne of them made 1850's 441 a tonne of grain (8.01 hours a unit of 18.1 kg). Read as the
/// cereal's own hours, it takes the farm's average over all it grows (its cattle and sheep among them) as the
/// cereal's: an estimate. The pasture's and the herd's rows count their own hours as well, so the cattle's share
/// of it is counted twice (a want: the share is not known here).
///
/// The row is 1750's, so its hours are 1750's (19 December 2026). Output a day of farm work, 1850 against 1750:
/// 1.81 against 1.50 (R. C. Allen, "English and Welsh agriculture, 1300-1850: output, inputs, and income", working
/// paper, Nuffield College, January 2005, Table 15, "output/day"; read). So a tonne took 1.81 / 1.50 = 1.21 times
/// 1850's hours: 9.66 hours a unit, and 330 here makes 9.68. The sources read disagree on the size of the rise:
/// Clark's own series gives 1.10 (G. Clark, "The agricultural revolution and the industrial revolution: England,
/// 1500-1912", working paper, UC Davis, June 2002, Table 5, real output a male farm worker 88.5 in 1750-9 and 97.2
/// in 1850-9; read), Allen's output a farm family 1.25 (Table 15; read), and Apostolides, Broadberry, Campbell,
/// Overton and van Leeuwen (2008) about 1.65 (0.37 and 0.63 per cent a year a worker, 1750-99 and 1800-49, as
/// Wikipedia's "British Agricultural Revolution" quotes them; not opened). Allen 1994's "almost three times" from
/// 1700 (as Crafts and Harley 2002 quote it) is his earlier estimate, which his 2005 tables replace. Allen's
/// output a day is taken because matter counts hours, and it lies between the others (a choice: RULES.md). What
/// raised it to 1850 is the game's to make: improved husbandry and farm machinery as they are found and taken up
/// (`econ::sector_tfp`, `machines.rs`). The sickle's row carries it whole; a method with machines carries it in the same proportion as its
/// own hours a tonne stand to the sickle's (`year_h_t`), since the thresher does the flail's work and the
/// tractor the cart's.
pub const WHEAT_YEAR_H_T: f64 = 330.0;

/// The year's work a tonne of wheat by a method that takes `h_t` hours a tonne in the field, where the plough
/// and sickle take `sickle_h_t`: WHEAT_YEAR_H_T in the same proportion. The work that follows the crop
/// (threshing, carting, dressing) is the work the reaper and thresher and then the tractor and combine took
/// over, so a farm of 2000 at 8 t a hectare carries 65 hours a hectare of it, not 1850's 1,960.
pub fn year_h_t(h_t: f64, sickle_h_t: f64) -> f64 {
    WHEAT_YEAR_H_T * h_t / sickle_h_t
}

fn h(l: f64) -> (f64, f64) {
    (l, 0.2 * l)
}

/// Hours a hectare dug by spade, for the fibre crops' row by spade and sickle (20 December 2026): "with which
/// implement ten or twelve men could only cover 2/3 acre a day" (R. Jirlow and I. Whitaker, "The plough in
/// Scotland", Scottish Studies 1 (1957), pp. 71-72, after Macdonald's survey of the Hebrides, 1811, p. 151;
/// read 20 December 2026), the ordinary spade beside the cas-chrom, with which "twelve labourers could dig an
/// acre a day". Ten to twelve men to two thirds of an acre is 15 to 18 days an acre: 16.5 days of ten hours (the
/// hand file's day) over 0.4047 ha. Beside it: in Kerry "ten men dig an acre a day, that has been stirred
/// before" (Young's Tour in Ireland, 1780, as the same page gives it), and "an expert workman will dig from 8 to
/// 15 rods ... in a day" (J. Weathers, Commercial Gardening, vol. 1, "Digging", read 20 December 2026), 10.7 to
/// 20 days an acre.
pub const SPADE_H_HA: f64 = 16.5 * 10.0 / 0.404686;

/// The share of a farm's work that pushes against weight (a plough's friction and the soil it lifts),
/// the rest cutting the soil (stated: half and half at Earth's gravity).
fn draft(c: &Ctx) -> f64 {
    0.5 + 0.5 * c.g() / 9.81
}

pub fn write(c: &mut Ctx) {
    let farm = c.b.m.add_site("farmland", None, "ha a year");
    let forest = c.b.m.add_site("forest", None, "ha a year");
    let whales = c.b.m.add_site("whales", Some(5.0e7), "kg of oil a year");
    // the fish of the sea's shallows, the lakes and the rivers, caught from boats off a shore or a bank
    let fishing = c.b.m.add_site("fishing grounds", None, "kg of fish a year");
    let water = c.need("water");
    let work = c.need("work");
    // the air's carbon dioxide, for plants only (the chemistry's rows never see it)
    let co2 = nat(c, "co2", "carbon dioxide of the air", &[("CO2", 1.0)]);
    c.nature("free", "draw carbon dioxide from the air".into(), vec![(co2, 1.0)], (0.0, 0.0), vec![], Req::default());
    // nutrients, a kilogram of the element in a form plants take
    let n = nat(c, "N", "nitrogen for plants", &[("N", 1.0)]);
    let p = nat(c, "P", "phosphorus for plants", &[("P", 1.0)]);
    let k = nat(c, "K", "potassium for plants", &[("K", 1.0)]);
    // a hectare-year of farmland with its own fertility
    let land = nat(c, "land", "a hectare of farmland for a year", &[("N", SOIL_N / 1000.0), ("P", SOIL_P / 1000.0), ("K", SOIL_K / 1000.0)]);
    {
        // the atoms of the land good are per "kilogram" of it: one unit is a hectare, so its atoms are its
        // nutrients in moles (SOIL_N kg of N, and so on)
        let el = &c.d().el;
        let mut a = vec![0.0; el.n()];
        a[el.idx("N")] = SOIL_N * 1000.0 / el.get("N").mass;
        a[el.idx("P")] = SOIL_P * 1000.0 / el.get("P").mass;
        a[el.idx("K")] = SOIL_K * 1000.0 / el.get("K").mass;
        c.b.m.goods[land].atoms = a;
    }
    c.nature("farm", "a hectare of farmland, a year".into(), vec![(land, 1.0)], (0.0, 0.0), vec![(farm, 1.0)], Req::default());
    // nitrogen: clover in the rotation (80 kg a hectare-year, from the air), nitrate, saltpetre, ammonia
    c.nature("farm", "clover in the rotation fixes nitrogen".into(), vec![(n, 80.0)], h(15.0), vec![(farm, 1.0)], req(&["rotation"]));
    let el = &c.d().el;
    let (en, ep, ek) = (el.idx("N"), el.idx("P"), el.idx("K"));
    // ammonium nitrate from ammonia and nitric acid, one to one (the acid for its oxygen, the ammonia for
    // the hydrogen left)
    if let (Some(an), Some(nh3), Some(acid)) = (c.good("cpd:NH4NO3"), c.good("cpd:NH3"), c.good("cpd:HNO3")) {
        let want = c.b.m.goods[an].atoms.clone();
        let (eo, eh) = (c.d().el.idx("O"), c.d().el.idx("H"));
        if let Ok(ins) = supply(c, &want, &[(acid, eo), (nh3, eh)]) {
            c.make("chemistry", "neutralise nitric acid with ammonia".into(), ins, vec![(an, 1.0)], h(0.002), vec![], Req::default(), None);
        }
    }
    for (src, name, keys) in [("cpd:NaNO3", "Chile nitrate spread", vec![]), ("cpd:NH3", "ammonia injected", vec!["haber"]), ("cpd:NH4NO3", "ammonium nitrate spread", vec!["haber"])] {
        if let Some(g) = c.good(src) {
            let want: Vec<f64> = c.b.m.goods[n].atoms.clone();
            if let Ok(ins) = supply(c, &want, &[(g, en)]) {
                c.make("fertiliser", name.into(), ins, vec![(n, 1.0)], h(0.002), vec![], req(&keys), None);
            }
        }
    }
    // a nitre bed: dung, earth, lime and ash heaped and watered for two years, then leached and boiled
    // with potash (the saltpetre works of Europe and India before Chile's deposits): stated, 500 kg of
    // saltpetre a hectare-year of beds and 300 hours
    if let Some(g) = c.good("min:niter") {
        c.nature("farm", "a nitre bed leached and boiled".into(), vec![(g, 500.0)], h(300.0), vec![(farm, 1.0)], Req::default());
    }
    if let Some(g) = c.good("min:niter") {
        let a = c.b.m.goods[g].atoms.clone();
        let el = &c.d().el;
        let (kn, kk) = (a[en] * el.get("N").mass / 1000.0, a[ek] * el.get("K").mass / 1000.0);
        c.make("fertiliser", "saltpetre spread".into(), vec![(g, 1.0)], vec![(n, kn), (k, kk)], h(0.002), vec![], Req::default(), None);
    }
    // phosphorus: ground rock (a third of its phosphorus taken up), superphosphate (nine tenths)
    if let Some(rock) = c.good("min:francolite") {
        let per = c.b.m.goods[rock].atoms[ep] * c.d().el.get("P").mass / 1000.0;
        c.make("fertiliser", "ground phosphate rock".into(), vec![(rock, 1.0 / (per * 0.33))], vec![(p, 1.0)], h(0.005), vec![], Req::default(), None);
        if let Some(acid) = c.good("cpd:H2SO4") {
            let r = 1.0 / (per * 0.9);
            c.make("fertiliser", "superphosphate".into(), vec![(rock, r), (acid, 0.6 * r)], vec![(p, 1.0)], h(0.01), vec![], req(&["superphosphate"]), None);
        }
    }
    // potassium: potash salts, and potash from wood ash
    for src in ["cpd:KCl", "cpd:K2CO3"] {
        if let Some(g) = c.good(src) {
            let want = c.b.m.goods[k].atoms.clone();
            if let Ok(ins) = supply(c, &want, &[(g, ek)]) {
                c.make("fertiliser", format!("{} spread", c.b.m.goods[g].name), ins, vec![(k, 1.0)], h(0.002), vec![], Req::default(), None);
            }
        }
    }
    let k2co3 = c.need("cpd:K2CO3");
    // wood ash leached for potash: 5 kg a hectare of forest a year, two hours a kilogram (stated)
    c.nature("forest", "burn wood and leach its ash for potash".into(), vec![(k2co3, 1.0)], h(2.0), vec![(forest, 0.2)], Req::default());

    // ---- crops
    let grain = nat(c, "grain", "grain (wheat)", &[("C6H10O5", 0.83), ("C5H9NO2", 0.13), ("K2O", 0.006), ("P2O5", 0.008)]);
    let grass = nat(c, "grass", "hay and grass (dry)", &[("C6H10O5", 0.85), ("C5H9NO2", 0.12), ("K2O", 0.015), ("P2O5", 0.005)]);
    // the field's work moves: the plough and the reaper are drawn (draught, from a man, a horse or a traction
    // engine), the tractor carries its own engine (prod:work:ic): draught.rs
    let (draught, _, work_ic) = crate::draught::write(c);
    // the spade and sickle: the plough's row with its draught dug by hand (SPADE_H_HA), the field's other work
    // (sowing, reaping, the ploughman's hours, which matter does not part from the rest) as the plough's; written
    // for the fibre crops only (20 December 2026), so that a hand can grow them, as matter's wheat is read
    // operation by operation elsewhere (crops.rs) and the spade is none of its operations
    let methods: [(&str, f64, f64, f64, usize, Vec<&str>); 4] = [
        ("plough and sickle", 120.0, 30.0, 300.0, draught, vec![]),
        ("reaper and thresher", 50.0, 6.0, 400.0, draught, vec!["reaper"]),
        ("tractor and combine", 10.0, 1.0, 800.0, work_ic, vec!["tractor"]),
        ("spade and sickle", 120.0 + SPADE_H_HA, 30.0, 0.0, draught, vec![]),
    ];
    let fibre = |c: &Ctx, s: &str| c.p.mat(s).map(|m| m.good);
    let mut crops: Vec<(&str, usize, Vec<f64>, (f64, f64, f64), f64, f64)> = vec![
        // (name, good, yields t/ha, (N, P, K) a tonne, seed t/ha of itself, extra labour h/t)
        ("wheat", grain, vec![0.75, 1.0, 1.5, 2.0, 2.5, 3.0, 3.5, 4.0, 5.0, 6.0, 8.0], (25.0, 4.5, 20.0), 0.12, 0.0),
        ("hay", grass, vec![1.0, 2.0, 3.0, 5.0, 8.0, 12.0], (15.0, 3.0, 18.0), 0.0, 0.0),
    ];
    for (s, ys, npk, lab) in [("flax", vec![0.3, 0.6, 1.0], (60.0, 10.0, 60.0), 400.0), ("hemp", vec![0.5, 1.0, 1.5], (60.0, 10.0, 60.0), 250.0),
        ("cotton", vec![0.2, 0.5, 1.0], (100.0, 20.0, 60.0), 600.0)] {
        if let Some(g) = fibre(c, s) {
            crops.push((s, g, ys, npk, 0.0, lab));
        }
    }
    let df = draft(c);
    for (name, good, yields, (nn, pp, kk), seed, extra) in crops {
        let atoms_kg = c.b.m.goods[good].atoms.clone();
        for &y in &yields {
            let tall_limit = name == "wheat" && y > 3.5;
            // the old landraces lodge and the old farmer knew no nutrients: above 1.5 t a hectare wants the
            // science of plant nutrition (stated as the superphosphate key, 1850), above 3.5 the short-strawed wheats
            let old_limit = name == "wheat" && y > 1.5;
            for (mname, h_ha, h_t, w_ha, mover, mkeys) in &methods {
                if *w_ha <= 0.0 && (name == "wheat" || name == "hay") {
                    continue;
                }
                let mut keys: Vec<&str> = mkeys.clone();
                if old_limit {
                    keys.push("superphosphate");
                }
                if tall_limit {
                    keys.push("dwarf_wheat");
                }
                let kg = y * 1000.0;
                let fn_ = (y * nn - SOIL_N).max(0.0);
                let fp = (y * pp - SOIL_P).max(0.0);
                let fk = (y * kk - SOIL_K).max(0.0);
                let mut ins = vec![(land, 1.0), (n, fn_), (p, fp), (k, fk)];
                if seed > 0.0 {
                    ins.push((good, seed * 1000.0));
                }
                // what the soil and the fertiliser bring; carbon from the air and hydrogen from water for the rest
                let mut want: Vec<f64> = atoms_kg.iter().map(|a| a * kg).collect();
                for &(g, q) in &ins {
                    for (x, a) in want.iter_mut().zip(&c.b.m.goods[g].atoms) {
                        *x -= q * a;
                    }
                }
                let el = &c.d().el;
                let (ec, eh) = (el.idx("C"), el.idx("H"));
                let want2: Vec<f64> = want.iter().map(|x| x.max(0.0)).collect();
                let extra_in = match supply(c, &want2, &[(co2, ec), (water, eh)]) {
                    Ok(v) => v,
                    Err(e) => {
                        c.p.failed.push(format!("crop {name}: {e}"));
                        continue;
                    }
                };
                ins.extend(extra_in);
                if *w_ha > 0.0 {
                    ins.push((*mover, w_ha * df));
                }
                // the year's other work on the farm, beyond the field's, which machines cut as they cut the
                // field's own: see WHEAT_YEAR_H_T
                let year = if name == "wheat" { year_h_t(*h_t, methods[0].2) } else { 0.0 };
                let lab = h_ha + (h_t + extra + year) * y;
                c.make("crop", format!("{name} at {y} t a hectare by {mname}"), ins, vec![(good, kg)], h(lab), vec![], req(&keys), None);
            }
        }
    }
    // tree crops and wild gatherings: latex from a plantation, gutta-percha from wild trees, timber
    if let Some(g) = fibre(c, "latex") {
        c.nature("farm", "tap a rubber plantation".into(), vec![(g, 500.0)], h(200.0), vec![(farm, 1.0)], Req::default());
    }
    if let Some(g) = fibre(c, "gutta_percha") {
        c.nature("farm", "gather gutta-percha from wild trees".into(), vec![(g, 50.0)], h(50.0), vec![(forest, 1.0)], req(&["gutta_percha"]));
    }
    for (s, m3_ha, rho) in [("softwood", 8.0, 450.0), ("hardwood", 4.0, 700.0)] {
        if let Some(g) = fibre(c, s) {
            // felled, then sawn: by hand in a saw pit (20 hours a cubic metre) or in a mill (3 hours and 100 MJ)
            // (the 100 MJ is the saw's, which stands, so power at a shaft; the felling is in the hours: draught.rs)
            c.nature("forest", format!("grow, fell and pit-saw {s}"), vec![(g, rho)], h(20.0 + 4.0), vec![(forest, 1.0 / m3_ha)], Req::default());
            c.nature_with("forest", format!("grow, fell and mill-saw {s}"), vec![(work, 100.0)], vec![(g, rho)], h(3.0 + 4.0), vec![(forest, 1.0 / m3_ha)], req(&["steam_engine"]));
        }
    }
    // fish, caught by lines and nets from boats within a day's row or sail of the shore: fresh and whole,
    // three quarters water, a fifth protein and a little fat (the round values of white and oily fish
    // together, stated), 0.2 hours a kilogram landed: a Dutch herring buss of 18 to 30 men was reckoned
    // at a hundred lasts of herring, a last about 1,000 kg, for a summer of three voyages over four months
    // (Tobias Gentleman, 1614, as Wikipedia's "Herring buss" gives it, read 18 December 2026), so 24 men
    // for 4 months of 208 hours land 100 t, 0.2 hours a kilogram. What the water holds bounds the catch,
    // in the game's land (fish.rs in the core), not here
    let fish = nat(c, "fish", "fish (fresh, whole)", &[("H2O", 0.76), ("C5H9NO2", 0.19), ("C57H110O6", 0.05)]);
    c.nature("farm", "catch fish from boats off a shore or a bank".into(), vec![(fish, 1.0)], h(0.2), vec![(fishing, 1.0)], Req::default());
    // whale oil, beeswax and ice, gathered
    let oil = nat(c, "whale_oil", "whale oil", &[("C57H110O6", 1.0)]);
    c.nature("farm", "hunt whales for their oil".into(), vec![(oil, 1.0)], h(1.5), vec![(whales, 1.0)], Req::default());
    let wax = nat(c, "beeswax", "beeswax", &[("C46H92O2", 1.0)]);
    c.nature("farm", "keep bees for their wax".into(), vec![(wax, 1.0)], h(3.0), vec![(farm, 1.0 / 5.0)], Req::default());
    let ice = nat(c, "ice", "ice cut from ponds in winter", &[("H2O", 1.0)]);
    c.nature("farm", "cut and store ice".into(), vec![(ice, 1.0)], h(0.01), vec![(farm, 1.0 / 100_000.0)], Req::default());

    // ---- animals: each eats hay and drinks, and gives several things at once (joint products)
    let meat = nat(c, "meat", "meat", &[("C5H9NO2", 0.25), ("C16H32O2", 0.20), ("H2O", 0.55)]);
    let milk = nat(c, "milk", "milk", &[("H2O", 0.87), ("C12H22O11", 0.05), ("C16H32O2", 0.045), ("C5H9NO2", 0.035)]);
    let tallow = nat(c, "tallow", "tallow", &[("C57H110O6", 1.0)]);
    let hide = nat(c, "hide", "a raw hide", &[("C5H9NO2", 0.35), ("H2O", 0.65)]);
    // Each animal is written twice. Once whole, as it is: one row, several products at once (the
    // programme prices that properly). And once split by a stated rule, each product carrying a share
    // of the animal's feed and care in proportion to its value in the markets of 1750 to 1900 (sheep:
    // wool a quarter, meat a half, tallow and hide a tenth each; a cow: milk 0.7, meat 0.15, tallow and
    // hide 0.05 each; the manure carries none, being worth little and holding more nitrogen than any
    // share of the feed could give it). The recursion's whole-cost pricing would
    // otherwise charge a whole sheep to three kilograms of wool (docs/designs/matter.md: joint
    // products are the core's open decision); the split rows are that decision taken one way.
    let mut animals: Vec<(&str, Vec<(usize, f64)>, Vec<(usize, f64, f64)>, f64)> = Vec::new();
    if let Some(wool) = fibre(c, "wool") {
        animals.push(("sheep (a sheep a year)", vec![(grass, 550.0), (water, 1500.0)],
            vec![(wool, 3.0, 0.25), (meat, 15.0, 0.5), (tallow, 5.0, 0.1), (hide, 3.0, 0.1), (n, 4.0, 0.0), (p, 0.7, 0.0), (k, 6.0, 0.0)], 6.0));
    }
    animals.push(("a dairy cow (a year)", vec![(grass, 3500.0), (water, 15000.0)],
        vec![(milk, 2500.0, 0.7), (meat, 80.0, 0.15), (tallow, 25.0, 0.05), (hide, 25.0, 0.05), (n, 30.0, 0.0), (p, 6.0, 0.0), (k, 35.0, 0.0)], 60.0));
    for (name, ins, outs, lab) in animals {
        let whole: Vec<(usize, f64)> = outs.iter().map(|o| (o.0, o.1)).collect();
        c.make("animal", format!("keep {name}"), ins.clone(), whole, h(lab), vec![], Req::default(), None);
        for &(g, q, share) in outs.iter().filter(|o| o.2 > 0.0) {
            let part: Vec<(usize, f64)> = ins.iter().map(|x| (x.0, x.1 * share)).collect();
            c.make("animal, split", format!("keep {name}: its {}", c.b.m.goods[g].name), part, vec![(g, q)], h(lab * share), vec![], Req::default(), None);
        }
    }
    if let Some(silk) = fibre(c, "silk") {
        c.make("animal", "rear silkworms on mulberry leaves".into(), vec![(grass, 300.0), (water, 100.0)], vec![(silk, 1.0)], h(60.0), vec![], Req::default(), None);
    }
    // leather: hides tanned with oak bark (months in the pits) or chromium salts
    let bark = nat(c, "bark", "oak bark", &[("C6H10O5", 1.0)]);
    c.nature("forest", "strip oak bark".into(), vec![(bark, 1.0)], h(0.05), vec![(forest, 1.0 / 1000.0)], Req::default());
    if let Some(leather) = fibre(c, "leather") {
        let want = c.b.m.goods[leather].atoms.clone();
        let el = &c.d().el;
        let en = el.idx("N");
        if let Ok(mut ins) = supply(c, &want, &[(hide, en)]) {
            let mut ins2 = ins.clone();
            ins.push((bark, 1.0));
            c.make("material", "tan hides with bark".into(), ins, vec![(leather, 1.0)], h(3.0), vec![], Req::default(), c.p.mat_index.get("leather").copied());
            if let (Some(cr), Some(acid)) = (c.good("cpd:Cr2O3"), c.good("cpd:H2SO4")) {
                ins2.push((cr, 0.03));
                ins2.push((acid, 0.05));
                c.make("material", "tan hides with chromium salts".into(), ins2, vec![(leather, 1.0)], h(0.5), vec![], req(&["chrome_tanning"]), c.p.mat_index.get("leather").copied());
            }
        }
    }
    // paper: from linen and cotton rags, or from wood pulp
    if let Some(paper) = fibre(c, "paper") {
        let pi = c.p.mat_index.get("paper").copied();
        let want = c.b.m.goods[paper].atoms.clone();
        let ec = c.d().el.idx("C");
        // Estimate the whole mill's worker-hours per kg at the vat. J. P. Shaw (1980), on the
        // 1790s at Saltoun, gives eight workers for one vat. Allow a twelve-hour day as in the
        // French mills described by Rosenband. VanHoose (2023) works out 111.1 lb a vat-day from
        // Spicer's estimate for Britain in 1804. This assumes a busy vat, as the core handles idle
        // capacity separately. The three observations come from different mills.
        // https://era.ed.ac.uk/server/api/core/bitstreams/e8f9cf26-0f4c-4eca-b349-76ef667b532b/content#page=80
        // https://www.cambridge.org/core/journals/continuity-and-change/article/industriousness-and-its-discontents-wages-workloads-and-the-mechanisation-of-papermaking-17501820/11F76A7BA85B44C5A97DDEC863E35A5A
        // https://libraetd.lib.virginia.edu/downloads/ns0647295?filename=VanHoose_Michael_2023_Dissertation.pdf#page=116
        let vat = 8.0 * 12.0 / (111.1 * 0.45359237);
        // US Census of Manufactures 1909, Paper and Wood Pulp, pp. 749, 752, 758. Estimate hours
        // for making pulp AND paper from a year's average wage earners, the most common working
        // week and all paper output in short tons. This includes other grades and pulp sold on
        // its own. Machinery in the first wood-pulp mills was probably slower.
        // https://www2.census.gov/library/publications/decennial/1910/volume-10/volume-10-p6.pdf#page=73
        let machine = 75_978.0 * 60.0 * 52.0 / (4_216_708.0 * 2000.0 * 0.45359237);
        for (src, name, lab, heat, keys) in [
            ("cotton", "from rags", vat, 2.0, vec![]),
            ("flax", "from linen rags", vat, 2.0, vec![]),
            ("softwood", "from wood pulp", machine, 10.0, vec!["wood_pulp"]),
        ] {
            let Some(g) = fibre(c, src) else { continue };
            if let Ok(mut ins) = supply(c, &want, &[(g, ec), (water, c.d().el.idx("H"))]) {
                let hb = c.b.heat(200);
                ins.push((hb, heat));
                c.make("material", format!("paper {name}"), ins, vec![(paper, 1.0)], h(lab), vec![], req(&keys), pi);
            }
        }
    }
    write_food(c, grain, meat, milk, ice);
    write_cloth(c);
}

/// Food: a megacalorie (1000 kcal) of cereal food (milled and baked), of meat and milk, and of food kept
/// through a winter (salted, canned, iced or chilled).
fn write_food(c: &mut Ctx, grain: usize, meat: usize, milk: usize, ice: usize) {
    let work = c.need("work");
    let h200 = c.b.heat(200);
    let cereal = c.product("food", "food:cereal".into(), "food from cereal, a Mcal".into(), vec![]);
    // 3.4 Mcal a kilogram of wheat, four fifths of it flour; milling 0.15 MJ of work a kilogram, baking 1 MJ a kg of bread
    c.row("food", cereal, vec![(grain, 1.0 / 3.4 / 0.8), (work, 0.15 / 3.4 / 0.8), (h200, 0.4)], 0.0, h(0.03), vec![], Req::default(), None, None, "mill and bake".into());
    let animal = c.product("food", "food:animal".into(), "food from meat and milk, a Mcal".into(), vec![]);
    c.row("food", animal, vec![(meat, 1.0 / 2.5), (h200, 0.5)], 0.0, h(0.02), vec![], Req::default(), None, None, "butcher and cook".into());
    c.row("food", animal, vec![(milk, 1.0 / 0.65)], 0.0, h(0.01), vec![], Req::default(), None, None, "milk, churned and pressed".into());
    let kept = c.product("food", "food:kept".into(), "food from meat kept through a winter, a Mcal".into(), vec![]);
    let salt = c.need("cpd:NaCl");
    c.row("food", kept, vec![(meat, 0.4), (salt, 0.12)], 0.0, h(0.01), vec![], Req::default(), None, None, "salted".into());
    let tin = c.need("el:Sn");
    if let Some(steel) = c.p.mat("steel_010").map(|m| m.good) {
        c.row("food", kept, vec![(meat, 0.4), (steel, 0.04), (tin, 0.0008), (h200, 0.5)], 0.0, h(0.005), vec![], req(&["canning"]), None, None, "canned in tinplate".into());
    }
    c.row("food", kept, vec![(meat, 0.4), (ice, 3.0)], 0.0, h(0.02), vec![], Req::default(), None, None, "kept on ice".into());
    let elec = c.need("electricity");
    c.row("food", kept, vec![(meat, 0.4), (elec, 2.0)], 0.0, h(0.002), vec![], req(&["refrigeration", "electricity"]), None, None, "chilled by machine".into());
}

/// An ounce avoirdupois, kg.
const OZ_KG: f64 = 0.028349523125;

/// Hours a hand spun a kilogram of yarn, by fibre (20 December 2026). Jefferson set experienced spinners to
/// each fibre to learn what may be spun daily: "For linen the average output was 19 oz per day, for short
/// staple wool 15 oz but for cotton 8 oz (and this is assuming the women spun all daylight hours, so 12-14 hours
/// from spring to early autumn)", the linen "spun from hemp fibre" (J. Humphries and B. Schneider, "Losing the
/// thread: a response to Robert Allen", Economic History Review 73 (2020), p. 10 of the accepted version, LSE
/// Research Online; read 20 December 2026). Taken at 13 hours a day. They are a maximum, closely watched, "hard
/// to maintain over several days or weeks" (the same page); "most" spinners' own records show "less than half"
/// of the pound a day commentators claimed (Humphries and Schneider, "Spinning the industrial revolution",
/// Economic History Review 72 (2019), as the Economic History Society's summary of 29 May 2019 gives it): over
/// 44 hours a kilogram at ten hours a day. Until this date the rows spun wool and flax at 8, cotton at 10 and
/// hemp at 6, with no source.
pub const SPIN_WOOL_H_KG: f64 = 13.0 / (15.0 * OZ_KG);
/// Linen, spun from hemp in Jefferson's trial: flax and hemp alike.
pub const SPIN_LINEN_H_KG: f64 = 13.0 / (19.0 * OZ_KG);
/// Cotton: Jefferson's 8 ounces, and as many hours again for its picking, carding and roving: "spinning costs 9d
/// per lb and the preparatory processes of picking, carding, and roving 9d per lb" (R. Guest, A Compendious
/// History of the Cotton-Manufacture, 1823, pp. 10-11, as Humphries and Schneider 2020, p. 8, give it), at a
/// like day's wage. Wool "was usually already combed when provided to spinners" (the same paper, note 27, after
/// Styles), and flax came hackled by a trade of its own (from memory); no source opened gives the hours of either,
/// and they are left out.
pub const SPIN_COTTON_H_KG: f64 = 2.0 * 13.0 / (8.0 * OZ_KG);
/// Silk is reeled from the cocoon, not spun: "the labour requirement was 1.33 man days per kg of raw silk"
/// (Chandra Reddy 1993, as D. Elumalai and others give it, "Evaluation of charka and cottage reeling units in
/// traditional silk producing district of Tamil Nadu", International Journal of Current Microbiology and Applied
/// Sciences 9 (2020), p. 499; read 20 December 2026), at ten hours a day. A modern figure for India's hand
/// reeling; no older one was opened. The throwing that twists it into thread is left out. Until this date the
/// row reeled silk at 2 hours a kilogram, with no source, and once wool was mended a winter's clothing of silk
/// came out cheaper by hand than one of wool.
pub const SPIN_SILK_H_KG: f64 = 1.33 * 10.0;

/// Cloth: each fibre spun and woven by hand, on the mule, by power or by electric frames, dyed with madder
/// or aniline; cloth of a fibre serves as cloth of any; warm clothing takes more cloth of a fibre that
/// holds less heat.
///
/// Weaving by hand stays at 2.5 hours a square metre, unread until 19 December 2026: "a very good hand weaver"
/// wove two pieces of 9/8 shirting a week, "each 24 yards long" (E. Baines, History of the Cotton Manufacture,
/// 1835, p. 240), 1.3 to 1.9 hours a square metre at 60 to 84 hours a week with the fly shuttle, which "roughly
/// doubled weaving productivity" and spread across England's weaving districts by the 1750s (Wikipedia, "Flying
/// shuttle", read 20 December 2026). The row is an ordinary weaver's of 1750, slower than Baines's best.
fn write_cloth(c: &mut Ctx) {
    let work = c.need("work");
    let dye = c.product("cloth", "dye".into(), "dye, a kg".into(), vec![]);
    let farm = c.b.m.add_site("farmland", None, "ha a year");
    c.nature("farm", "grow madder and woad for dye".into(), vec![(dye, 300.0)], h(3000.0), vec![(farm, 1.0)], Req::default());
    if let (Some(tar), Some(acid)) = (c.good("cpd:C8H18"), c.good("cpd:HNO3")) {
        c.row("cloth", dye, vec![(tar, 1.5), (acid, 0.5)], 0.0, h(0.5), vec![], req(&["aniline"]), None, None, "aniline dye from tar".into());
    }
    let cloth = c.product("cloth", "cloth".into(), "cloth, a m2".into(), vec![]);
    let warm = c.product("cloth", "clothing".into(), "warm clothing for a winter (a head)".into(), vec![]);
    let canvas = c.product("cloth", "canvas".into(), "canvas, a m2".into(), vec![]);
    // (fibre, kg a m2, warmth a m2 against wool's, spinning hours a kg by hand, the machines' base)
    // The machines spin at a tenth, a twenty-fifth and a two-hundred-and-fiftieth of the machines' base, which is
    // the hand's figure as it stood until 20 December 2026: the hand's was mended from sources and theirs were
    // not read, so they stand as they were. Beside them: a 1790s mule spun 100 lb of cotton in 300 hours and the
    // self-acting mule in 135, where a hand wheel took "more than 50,000" (Griffin, A Short History of the
    // British Industrial Revolution, 2010, p. 91, as Wikipedia's "Textile manufacture during the British
    // Industrial Revolution" gives it, read 20 December 2026), all of a fine yarn: 6.6 and 3.0 hours a kilogram.
    // Nylon is no hand's fibre: its hand's figure is not read.
    for (f, kg_m2, warmth, spin_hand, spin_base) in [("wool", 0.30, 1.0, SPIN_WOOL_H_KG, 8.0), ("flax", 0.18, 0.4, SPIN_LINEN_H_KG, 8.0),
        ("cotton", 0.15, 0.5, SPIN_COTTON_H_KG, 10.0), ("silk", 0.07, 0.7, SPIN_SILK_H_KG, 2.0), ("hemp", 0.30, 0.4, SPIN_LINEN_H_KG, 6.0), ("nylon", 0.10, 0.6, 1.0, 1.0)] {
        let Some(mi) = c.p.mat_index.get(f).copied() else { continue };
        let fg = c.p.mats[mi].good;
        let fc = c.product("cloth", format!("cloth:{f}"), format!("cloth of {f}, a m2"), vec![]);
        for (mname, spin, weave, wmj_kg, wmj_m2, keys) in [("hand", spin_hand, 2.5, 0.0, 0.0, vec![]), ("mule and hand loom", spin_base * 0.1, 2.5, 1.0, 0.0, vec!["mule"]),
            ("mule and power loom", spin_base * 0.04, 0.25, 3.0, 1.0, vec!["mule", "power_loom"]), ("electric frames", spin_base * 0.004, 0.03, 8.0, 2.0, vec!["mule", "power_loom", "electricity"])] {
            let mut keys = keys;
            if f == "nylon" {
                keys.push("nylon");
            }
            let lab = spin * kg_m2 * 1.05 + weave;
            c.row("cloth", fc, vec![(fg, kg_m2 * 1.05), (dye, 0.03 * kg_m2), (work, wmj_kg * kg_m2 + wmj_m2)], 0.0, h(lab), vec![], req(&keys), Some(mi), None,
                format!("{f} spun and woven by {mname}"));
        }
        c.row("cloth", cloth, vec![(fc, 1.0)], 0.0, (0.0, 0.0), vec![], Req::default(), None, Some(fc), format!("cloth of {f}"));
        // a winter's warm clothing: three square metres of wool, more of a cooler cloth; worn two winters
        c.row("cloth", warm, vec![(fc, 1.5 / warmth)], 0.0, h(0.5), vec![], Req::default(), None, Some(fc), format!("clothing of {f}"));
        if kg_m2 >= 0.15 && f != "silk" {
            c.row("cloth", canvas, vec![(fc, 1.6)], 0.0, h(0.1), vec![], Req::default(), None, Some(fc), format!("canvas of {f}"));
        }
    }
}
