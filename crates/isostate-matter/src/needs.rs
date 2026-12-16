//! Needs to final demand: the game's needs (data/content.toml: food, warmth,
//! shelter, clothing, implements, table, wares; warmth is shown in the game as
//! fuel and light) as a basket a head a year by era, each met through templates.
//!
//! The basket is a stated stand-in, not history: round numbers of the right size
//! for a British head near each date (food in megacalories, a dwelling's floor
//! growing from 8 to 40 m2 a head, light from ten thousand lumen-hours a year to
//! forty million, carriage in tonne-kilometres by road, rail, sea and air). Stage 3
//! writes demand properly; what matters here is that each need reaches down
//! through templates to hours, so that a world's constants move its hours.

use crate::capability::Req;
use crate::menu::Menu;
use crate::principles::{build_hours, Ctx};
use crate::templates::STOREYS_MAX;

pub const NEEDS: [&str; 9] = ["food", "warmth", "light", "shelter", "clothing", "implements", "table", "wares", "carriage"];
pub const ERAS: [&str; 6] = ["1750", "1800", "1850", "1900", "1950", "2000"];

/// The basket of an era: (need, product key, quantity a head a year).
pub fn basket(era: &str) -> Vec<(&'static str, &'static str, f64)> {
    let i = ERAS.iter().position(|e| *e == era).unwrap_or(5);
    let pick = |v: [f64; 6]| v[i];
    let floor = pick([8.0, 9.0, 10.0, 12.0, 20.0, 40.0]);
    vec![
        ("food", "prod:food:cereal", pick([700.0, 700.0, 680.0, 650.0, 600.0, 550.0])),
        ("food", "prod:food:animal", pick([150.0, 150.0, 170.0, 250.0, 350.0, 450.0])),
        ("food", "prod:food:kept", pick([30.0, 30.0, 40.0, 60.0, 100.0, 150.0])),
        ("warmth", "prod:warmth", floor),
        ("light", "prod:light", pick([10.0, 15.0, 50.0, 300.0, 5000.0, 40000.0])),
        ("shelter", "prod:shelter", floor),
        ("clothing", "prod:clothing", 0.5),
        ("clothing", "prod:cloth", pick([3.0, 4.0, 8.0, 15.0, 25.0, 30.0])),
        ("implements", "prod:implement", pick([1.0, 1.0, 1.5, 2.0, 3.0, 5.0])),
        ("table", "prod:tableware", pick([1.0, 1.0, 1.5, 2.0, 3.0, 4.0])),
        ("wares", "prod:wares", pick([1.0, 2.0, 4.0, 10.0, 30.0, 60.0])),
        ("carriage", "prod:carriage:road", pick([50.0, 80.0, 150.0, 300.0, 1500.0, 3000.0])),
        ("carriage", "prod:carriage:rail", pick([0.0, 0.0, 300.0, 1500.0, 2000.0, 1500.0])),
        ("carriage", "prod:carriage:sea", pick([100.0, 150.0, 500.0, 2000.0, 4000.0, 8000.0])),
        ("carriage", "prod:carriage:air", pick([0.0, 0.0, 0.0, 0.0, 1.0, 30.0])),
    ]
}

/// Each need's full-chain hours a head a year at solved prices; infinite if some part cannot be had.
pub fn hours(m: &Menu, p: &[f64], era: &str) -> Vec<(&'static str, f64)> {
    let mut out: Vec<(&'static str, f64)> = NEEDS.iter().map(|n| (*n, 0.0)).collect();
    for (need, k, q) in basket(era) {
        if q <= 0.0 {
            continue;
        }
        let v = m.good(k).map(|g| p[g]).unwrap_or(f64::INFINITY) * q;
        if let Some(x) = out.iter_mut().find(|x| x.0 == need) {
            x.1 += v;
        }
    }
    out
}

/// A kilogram for sale. The material row already pays for the basic body or melt, its kiln
/// and its heat. The work here can take place before or between firings. None of the
/// estimates below changes the composition or price of a tile, an insulator or a lamp.
pub fn write_ware(c: &mut Ctx) {
    // Staffordshire, Dingler 22 (1826) pp. 45-51, https://dingler.bbaw.de/articles/ar022009.html
    // Both fired_clay and porcelain spend about 0.0054 h/kg on their industrial body and
    // kiln with the hand pass on (compile --rows). Deduct that work from the shop totals.
    // It only covers a fraction of the work of preparing paste and handling delicate ware.
    let basic_body = 0.0054;
    // Count 16 forming and helping, two preparing paste and five on the two firings.
    // Exclude the six decorators and carter. Assume six 12-hour days on the week's 4.5 long
    // tons of mixed clay. Estimate wet-to-finished mass from the modern undecorated ware line
    // (1,709 kg shaped per 1,000 kg sold, or 1,316 kg dry). Includes rejects.
    // EC, Ceramic Manufacturing Industry (2007), fig. 3.7, p.126
    // https://bureau-industrial-transformation.jrc.ec.europa.eu/sites/default/files/2019-11/cer_bref_0807.pdf#page=154
    let cream = 23.0 * 6.0 * 12.0 * 1.709 / (4.5 * 1016.0) - basic_body;
    // Strezewski, Harmonist Redware Kiln Site (2013), pp.153-154, table 6.1
    // https://www.academia.edu/4223135/_An_Exceedingly_Industrious_Race_of_People_Investigations_at_the_Harmonist_Redware_Kiln_Site_Posey_County_Indiana
    // Oldham at Rising Sun in 1820, two people on 22 tons of clay a year. Assume short tons,
    // 3,000 hours each, clay midway between dry and wet, both people on plain ware.
    // The mix includes heavy jars and pans. The time of other family members is unknown.
    let country = 2.0 * 3000.0 * (1.316 + 1.709) / 2.0 / (22.0 * 907.185) - basic_body;
    // Leonhardt, KAHLA 150 Jahre Porzellan pp.21-22, 1851, 1852, 1854 and 1855.
    // https://alt.kahlaporzellan.com/fileadmin/website/media/download/KAHLA_150_Jahre_Porzellan_Geschichte.pdf#page=22
    // 123 factory worker-years and 89-94 home worker-years for 220-230 tonnes. Assume half
    // time at home and 3,200 hours in Germany in 1850 (IGZA Datenhandbuch, fig.110 p.164).
    // https://igza.org/wp-content/uploads/2024/05/MM_IGZA_Bd-7-Datenhandbuch-2023.pdf#page=164
    // Tirschenreuth in 1839 had ten turners, five on body and kiln and about five others.
    // Estimate that two of those five packed goods or cut wood outside the production crew.
    // https://www.verein-porzellan-tir.de/historie.php
    let china = (123.0 + 0.5 * 91.5) * 3200.0 / 225_000.0 * 18.0 / 20.0 - basic_body;
    // Gerber et al., Court, Pâturage de l'Envers II (2012), pp.233-239. A reconstruction
    // of the forest glasshouse of 1699-1714. Take 1.5 hands at each of ten openings, twelve
    // hours as at La Planchotte, and 135 kg finished daily (120-150). Mixed ware and panes.
    // Offcuts can go back into the pot. Do not buy their weight in new material again.
    // https://www.academia.edu/36090927/Court_P%C3%A2turage_de_lEnvers_Volume_2
    let forest = 15.0 * 12.0 / 135.0;
    // US BLS Bulletin 441 (1927), pp.159-164. Hand-blown and flattened single-strength sheet,
    // saleable 50 sq ft boxes per worker-hour. The tank changes the melt, not the blower.
    // https://fraser.stlouisfed.org/files/docs/publications/bls/bls_0441_1927.pdf#page=163
    // US Tariff Commission p.24, 58.64 lb a box.
    // https://www.finance.senate.gov/wp-content/uploads/media/doc/71PrtGlass.pdf#page=28
    let sheet = 1.0 / (0.709 * 58.64 * 0.45359237);
    // BLS 441, table E p.136, blowing and finishing punch tumblers, 1925. The 9-10 ounces
    // are capacity. Estimate the mass from a modern 280 ml hand-blown soda glass, 180 g.
    // https://fraser.stlouisfed.org/files/docs/publications/bls/bls_0441_1927.pdf#page=140
    // https://item.rakuten.co.jp/kubagasaya/churaumitaru/
    let tumbler = 4.7 * 737.13 / (88_998.0 * 0.180);
    for (key, material, hours, label) in [
        ("earthenware", "fired_clay", country, "turn country earthenware"),
        ("creamware", "fired_clay", cream, "form creamware and fire the glaze"),
        ("china", "porcelain", china, "form porcelain tableware"),
        ("forest_glass", "glass_potash", forest, "blow mixed forest glass"),
        ("tumblers", "glass", tumbler, "blow and finish drinking glasses"),
        ("sheet_glass", "glass", sheet, "blow and flatten window cylinders"),
    ] {
        let Some(&mi) = c.p.mat_index.get(material) else { continue };
        let m = &c.p.mats[mi];
        let mut ins = vec![(m.good, 1.0)];
        let (_, plant) = build_hours(m, 1.0); // keep the previous allowance for small tools
        let mut req = Req::default();
        if key == "creamware" {
            // Separate biscuit and glaze ovens in Dingler. Estimate the second firing as
            // another firing of the same mass at the heat of fired_clay in materials.toml.
            let firing = &m.spec.route[0];
            req.t_c = firing.t_c;
            ins.push((c.b.heat(crate::energy::band_for(req.t_c).unwrap()), firing.heat_mj));
            if let Some(f) = crate::machines::furnace_good(c, req.t_c) {
                ins.push((f, 0.001)); // a kilogram of biscuit wears one thousandth of a tonne's lining
            }
        }
        let prod = c.product("forming", key.into(), format!("a kilogram of {}", key.replace('_', " ")), vec![]);
        c.row("forming", prod, ins, 0.0, (hours, plant), vec![], req, Some(mi), None, label.into());
    }
}

pub fn write(c: &mut Ctx) {
    // shelter: a square metre of dwelling for a year, a sixtieth of a built square metre in a building of
    // any height (the solver chooses the storeys against the town's rent)
    let shelter = c.product("needs", "shelter".into(), "a square metre of dwelling for a year".into(), vec![]);
    for n in 1..=STOREYS_MAX {
        let Some(b) = c.good(&format!("prod:building:{n}")) else { continue };
        c.row("needs", shelter, vec![(b, 1.0 / 60.0)], 0.0, (0.05, 0.0), vec![], Req::default(), None, Some(b), format!("{n} storeys"));
    }
    // a household's table for a year (a kilogram's worth of plates, cups and spoons), and a kilogram of wares
    // (pots, pans, pails) for a year. Buy the finished goods over their lives. Only the
    // materials without a forming row still take the old allowance for shaping here.
    let table = c.product("needs", "tableware".into(), "a year of a table's ware".into(), vec![]);
    let wares = c.product("needs", "wares".into(), "a year of a kilogram of household wares".into(), vec![]);
    for (use_in, k, life) in [(table, "earthenware", 1.0), (table, "creamware", 1.0), (table, "china", 3.0),
        (table, "forest_glass", 1.0), (table, "tumblers", 1.5), (wares, "earthenware", 2.0)] {
        let Some(g) = c.good(&format!("prod:{k}")) else { continue };
        let usage = if use_in == table { "at table" } else { "in the kitchen" };
        c.row("needs", use_in, vec![(g, 1.0 / life)], 0.0, (0.0, 0.0), vec![], Req::default(), None, Some(g), format!("{} {usage}", k.replace('_', " ")));
    }
    for (k, life) in [("pewter", 15.0), ("stainless", 25.0), ("polyethylene", 3.0)] {
        let Some(mi) = c.p.mat_index.get(k).copied() else { continue };
        let m = c.p.mats[mi].clone();
        let (l, p) = build_hours(&m, 1.0 / life);
        c.row("needs", table, vec![(m.good, 1.0 / life)], 0.0, (l * 5.0, p), vec![], Req::default(), Some(mi), None, format!("{} ware", m.name));
    }
    let tin = c.good("el:Sn");
    for (k, life) in [("cast_iron", 20.0), ("wrought_iron", 15.0), ("copper", 30.0), ("brass", 30.0), ("steel_010", 5.0), ("aluminium", 20.0), ("stainless", 40.0),
        ("polyethylene", 5.0)] {
        let Some(mi) = c.p.mat_index.get(k).copied() else { continue };
        let m = c.p.mats[mi].clone();
        let mut ins = vec![(m.good, 1.0 / life)];
        let mut name = format!("{} ware", m.name);
        if k == "steel_010" {
            // tinplate: mild steel sheet with a coat of tin, a hundredth of its weight
            if let Some(t) = tin {
                ins.push((t, 0.01 / life));
            }
            name = "tinplate ware".into();
        }
        let (l, p) = build_hours(&m, 1.0 / life);
        c.row("needs", wares, ins, 0.0, (l * 3.0, p), vec![], Req::default(), Some(mi), None, name);
    }
}
