//! A works must leave a fuel it cannot buy out of the mix it burns.

use isostate_core::ledger::{Buyer, Trade};
use isostate_core::*;

#[test]
fn rationing_is_optional_and_round_trips() {
    let p = default_params();
    assert!(!p.fuel.ration);
    let json = serde_json::to_value(&p).unwrap();
    assert!(json.get("fuel").is_none());
    let enabled = p.with_toml_overrides("[fuel]\nration = true").unwrap();
    assert!(enabled.fuel.ration);
    assert_eq!(Params::from_json_str(&serde_json::to_string(&enabled).unwrap()).unwrap(), enabled);
    assert!(p.with_toml_overrides("[fuel]\nrations = true").is_err());
}

#[test]
fn a_short_fuel_stays_within_the_works_allocation() {
    // Two copies of the same town, the same desired production and the same
    // day at market. With coal gone, only the other fuels can give heat.
    let mut p = default_params();
    p.n_families = 6;
    let mut sim = sim::start(&p, default_content());
    let c = &sim.content;
    let coal = c.good_name.iter().position(|g| g == "coal").unwrap();
    for t in 0..sim.st.T_max {
        sim.st.inv[(t, coal)] = 0.0;
        // A mixed fire regardless of this particular island's opening prices.
        for &g in &c.fuel_goods {
            sim.st.price[(t, g)] = c.heat[g];
        }
    }
    let mut old = sim.st.clone();
    let before = econ::month_ledger(&mut old, c, &p);
    p.fuel.ration = true;
    let after = econ::month_ledger(&mut sim.st, c, &p);
    let line = (Buyer::Works, Trade::Day);
    let (a, b) = (before.line(line).unwrap(), after.line(line).unwrap());
    assert_eq!(a.ask.data, b.ask.data);
    assert_eq!(before.fill.data, after.fill.data);
    let mut shifted = 0.0;
    for row in 0..b.town.len() {
        let t = b.town[row];
        let mut heat_before = 0.0;
        let mut heat_after = 0.0;
        for &g in &c.fuel_goods {
            let got = b.got[(row, g)];
            let allocated = b.ask[(row, g)] * after.fill[(t, g)];
            assert!(got <= allocated * (1.0 + 1e-10) + 1e-12, "{row}, {g}: {got} against {allocated}");
            // Any fuel also used as material is unchanged in the two runs.
            heat_before += a.got[(row, g)] * c.heat[g];
            heat_after += got * c.heat[g];
        }
        assert!((heat_after - heat_before).abs() <= 1e-10 * heat_before.max(1.0));
        shifted += a.got[(row, coal)] - b.got[(row, coal)];
    }
    assert!(shifted > 1e-6, "no works would have burnt coal");
    for t in 0..sim.st.T_max {
        assert!(after.sold[(t, coal)] <= 1e-10);
    }
}
