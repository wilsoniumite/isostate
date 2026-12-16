//! A hard laundry bar sold by its wet weight. Only a caller asking for this
//! comparison extends the compiler's menu. Sources and plant in data/soap.toml.

use crate::capability::Req;
use crate::compile::Matter;
use crate::menu::{Good, Kind, Row};
use crate::principles::Product;
use crate::tasks::{CLASSES, RowSplit};
use crate::{formula, history, kinds, plant_bills};
use std::sync::OnceLock;

pub const GOOD: &str = "prod:hard_soap";
pub const ROW: &str = "boil tallow with causticised soda and cut into bars";

/// One extra good and one method. The method is unknown at the hand
/// step, so it leaves every existing price, choice and task split alone.
/// Add it before forming a map, catalogue or cache of later prices.
pub fn add(mx: &mut Matter) -> Result<(), String> {
    if mx.good(GOOD).is_some() || mx.row(ROW).is_some() {
        return Err("hard soap is already in this menu".into());
    }
    let req = Req::new(100.0, &["alkali"]);
    if history::capability(1750, &mx.e.top).allows(&req) {
        return Err("hard soap would require repricing the opening menu".into());
    }
    let get = |key| mx.good(key).ok_or_else(|| format!("hard soap needs {key}"));
    let water = get("water")?;
    let tallow = get("nat:tallow")?;
    let soda = get("cp:Carbonate:Na")?;
    let lime = get("mat:slaked_lime")?;
    let heat = get("heat:200")?;
    let el = &mx.e.d.el;
    let mol = |f| formula::parse(f, el);
    let scaled = |atoms: &[f64], q| atoms.iter().map(|x| x * q).collect::<Vec<_>>();

    // Simmons and Appleton pp. 6, 54–56. The midpoint is fatty acid
    // equivalent. Each mole of tallow gives three of sodium stearate
    // and one of glycerol. Count the rest of the bar as retained water.
    let moles = 0.625 / el.mass_kg(&mol("C18H36O2")?);
    let mut atoms = scaled(&mol("C18H35NaO2")?, moles);
    let retained = 1.0 - el.mass_kg(&atoms);
    let water_atoms = &mx.m().goods[water].atoms;
    for (a, w) in atoms.iter_mut().zip(water_atoms) {
        *a += retained * w;
    }
    let fat = moles / 3.0 * el.mass_kg(&mol("C57H110O6")?);
    let caustic = moles * el.mass_kg(&mol("NaOH")?);

    // Take the existing causticising operation once, inside the works.
    // The trade map groups NaOH and Na2CO3, so buying the intermediate
    // under that name would skip the conversion. The binder sold by the
    // lime kiln has the same composition as the purified hydroxide here.
    let i = mx.row("causticise soda with lime").ok_or("no causticising row")?;
    let lye = &mx.m().rows[i];
    let scale = caustic / lye.out_of(get("cp:Hydroxide:Na")?);
    let chalk = get("cp:Carbonate:Ca")?;
    let precipitate = scaled(&mx.m().goods[chalk].atoms, scale * lye.out_of(chalk));

    // Gathmann pp. 251–52, 26 lb lye to 25 lb tallow. Estimate one
    // heating of its water and fat to the boil at 4.18 and 2 kJ/kg/K.
    // The alkali step already heats the solids. Ignore heat of reaction,
    // evaporative and standing losses. No net salt or rosin in this proxy.
    let drawn = fat * 26.0 / 25.0 - caustic;
    let warming = (drawn * 0.00418 + fat * 0.002) * (100.0 - mx.e.d.world.ambient_c).max(0.0);
    let ins = vec![
        (tallow, fat),
        (soda, scale * lye.in_of(soda)),
        (lime, scale * lye.in_of(get("cp:Hydroxide:Ca")?)),
        (water, drawn),
        (heat, warming + scale * lye.in_of(heat)),
    ];
    let waste = vec![
        ("glycerol in spent lye".into(), scaled(&mol("C3H8O3")?, moles / 3.0)),
        ("water in spent lye".into(), scaled(water_atoms, drawn - retained)),
        ("precipitated calcium carbonate".into(), precipitate),
    ];

    // US Bureau of Labor, unit 588, hand work. The charge includes
    // cutting but no pressing. Allocate its hours by the chemical
    // works' fallback shares, keeping the lye operation's own split.
    let direct = (288.0 + 144.0) / (25_000.0 * 0.45359237);
    let kind = kinds::by_name("heavy chemicals").ok_or("no heavy chemicals kind")?;
    let shares = &kinds::all()[kind].fallback;
    let labour = direct + lye.labour * scale;
    let good = Good { name: "hard laundry soap".into(), kind: Kind::Mix(vec![]), atoms };
    let g = mx.hm.goods.len();
    let row = Row {
        class: "chemistry", name: ROW.into(), main: g, ins, outs: vec![(g, 1.0)], waste, labour,
        // The capital goods come from the bill below.
        plant: 0.0, sites: vec![], req,
    };

    let r = mx.hm.rows.len();
    for menu in [&mut mx.e.m, &mut mx.hm] {
        assert_eq!(menu.add_good(GOOD.into(), good.clone()), (g, true));
        assert_eq!(menu.add_row(row.clone()), Some(r));
    }
    let pr = &mut mx.e.pr;
    pr.product_index.insert(GOOD.into(), pr.products.len());
    pr.products.push(Product { key: GOOD.into(), good: g, template: "chemistry", params: vec![] });
    static BILLS: OnceLock<plant_bills::File> = OnceLock::new();
    pr.extra_bills.push(BILLS.get_or_init(|| plant_bills::parse(include_str!("../data/soap.toml"))));

    // Menu::add_row scales all amounts to one activity, including hours.
    let q = mx.hm.rows[r].out_of(g);
    let distribute = |lye_hours: [f64; 5]| std::array::from_fn(|k| {
        let share = shares.get(CLASSES[k]).copied().unwrap_or_default();
        q * (share * direct + scale * lye_hours[k])
    });
    let old = mx.split[i];
    mx.split.push(RowSplit {
        kind: Some(kind), split: distribute(old.split), est: distribute(old.est), no_price: old.no_price,
    });
    mx.allowed_1750.push(false);
    mx.p.p.push(f64::INFINITY);
    mx.p.best.push(None);
    Ok(())
}
