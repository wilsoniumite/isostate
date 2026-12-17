//! The first content after 1900 (docs/rules/tree.md, "After 1900:
//! electricity"): electricity and electrical goods, their two works, and a good
//! that does not keep. Stage 6 of the game's overlay; at stage 1 the island is
//! the island as it was.
#![allow(non_snake_case)]

use isostate_core::content::method_index;
use isostate_core::families::Group;
use isostate_core::content::DEFAULT_CONTENT_TOML;
use isostate_core::tree;
use isostate_core::test_params;

#[test]
fn the_overlay_at_stage_six_parses_and_every_name_resolves() {
    assert_eq!(tree::GAME_STAGE, 6);
    assert_eq!(test_params().tree.stage, 6);
    let one = tree::game_content_at(1);
    let six = tree::game_content_at(6);
    // five goods (electricity, electrical goods, oil, fertiliser and care: docs/rules/care.md), one
    // need (care's, laid by a change of stage 6 to the needs' lists), seven
    // methods (the offices and the steel-frame builders among them: docs/rules/tree.md, "Offices and
    // steel frames"; and the hospitals and homes of care) and two
    // inventions (breeding: docs/rules/tree.md, "Oil, nitrogen and the land"; managed woodland:
    // docs/rules/woods.md), the four ideas the machines that tend wait on (docs/rules/tending.md)
    // and the motor vehicle, which the lorry waits on (docs/rules/lorry.md), nothing else; the
    // tree's stages 2 to 5 have no entries
    assert_eq!((six.G, six.S, six.NS, six.M), (one.G + 5, one.S + 1, one.NS, one.M + 7));
    assert_eq!(six.tech_name.len() - six.M, one.tech_name.len() - one.M + 7);
    for k in 2..=5 {
        assert_eq!(format!("{:?}", tree::game_content_at(k).good_name), format!("{:?}", one.good_name), "stage {k}");
        assert_eq!(tree::game_content_at(k).M, one.M, "stage {k}");
    }
    // stage 1's goods and methods keep their numbers
    assert_eq!(six.good_name[..one.G], one.good_name[..]);
    assert_eq!(six.method_name[..one.M], one.method_name[..]);
    assert_eq!(six.tech_name[six.M..six.M + one.tech_name.len() - one.M], one.tech_name[one.M..]);
    for name in ["electricity", "electricals", "coal_power_station", "electrical_works"] {
        assert!(!one.good_index.contains_key(name) && !one.method_name.iter().any(|n| n == name), "{name} is not there at stage 1");
    }
    let (e, x) = (six.gi("electricity"), six.gi("electricals"));
    // electricity: not carried, does not keep, opens dear, warms and lights and is a works' fuel
    assert!(!six.traded[e] && six.traded[x]);
    assert_eq!((six.stock_months[e], six.stock_months[x]), (Some(0.0), None));
    assert!(!tree::keeps(&six, e) && tree::keeps(&six, x) && (0..one.G).all(|g| tree::keeps(&six, g)));
    assert!(six.opens_dear[e] && six.opens_dear[x] && (0..one.G).all(|g| !six.opens_dear[g]));
    assert_eq!((six.base_price[e], six.weight[e], six.base_price[x], six.weight[x]), (1.2, 20.0, 7.0, 0.5));
    let need = |n: &str| six.service_name.iter().position(|s| s == n).unwrap();
    assert_eq!((six.props[(e, need("warmth"))], six.props[(x, need("wares"))]), (11.0, 5.0));
    assert_eq!(six.heat[e], 5.0);
    assert!(six.fuel_goods.contains(&e) && !one.fuel_goods.iter().any(|&g| one.good_name[g] == "electricity"));
    // the two works: what they make, whose trade they are, their classes of task and their names
    let (st, ew) = (method_index(&six, "coal_power_station"), method_index(&six, "electrical_works"));
    assert_eq!((six.method_out[st], six.method_out[ew]), (e, x));
    assert_eq!(six.m_in[(st, six.gi("coal"))], 1.1);
    assert_eq!((six.m_heat[st], six.m_labor[st]), (0.0, 0.1));
    assert!(six.m_in[(ew, six.gi("steel"))] == 0.25 && six.m_in[(ew, six.gi("chemicals"))] == 0.1 && six.m_in[(ew, six.gi("glass"))] == 0.05);
    assert_eq!(Group::of_method(&six, st), Some(Group::CoalMining));
    assert_eq!(Group::of_method(&six, ew), Some(Group::Engineering));
    assert_eq!(six.tasks.method[st], [0.30, 0.50, 0.05, 0.15, 0.0]);
    assert_eq!(six.tasks.method[ew], [0.15, 0.55, 0.05, 0.25, 0.0]);
    for m in [st, ew] {
        let name = &six.method_name[m];
        assert!(!six.tech_known[m] && six.tech_target[m] > 1880, "{name}");
        assert!(isostate_core::names::firm_patterns(name).len() > 1, "{name} has names of its own");
        assert!(six.tech_headline[m].contains("{town}") && !six.tech_story[m].is_empty(), "{name}");
        // plant of kind M, at base prices: three tenths building work, a tenth steel, six tenths machinery
        let worth = |g: &str| six.m_cap[(m, six.gi(g))] * six.base_price[six.gi(g)];
        let all: f64 = (0..six.G).map(|g| six.m_cap[(m, g)] * six.base_price[g]).sum();
        for (g, share) in [("building", 0.3), ("steel", 0.1), ("machinery", 0.6)] {
            assert!((worth(g) / all - share).abs() < 0.01, "{name}: {g} is {} of its plant", worth(g) / all);
        }
        // the station's plant is five years of its output, the works' 1.2
        let years = all / (12.0 * six.base_price[six.method_out[m]]);
        assert!((years - if m == st { 5.0 } else { 1.2 }).abs() < 0.02, "{name}: {years} years");
        // found on what the island has made
        let on: Vec<&str> = (0..six.G).filter(|&g| six.tech_disc[(m, g)] > 0.0).map(|g| six.good_name[g].as_str()).collect();
        assert_eq!(on, if m == st { vec!["coal", "electricals"] } else { vec!["steel", "machinery"] }, "{name}");
    }
    // the works' heat is shared out over its fuels with electricity among them
    let groups = tree::share_groups(&six);
    assert!(groups.iter().any(|(n, k, m)| n == "heat" && k == "heat" && m.iter().any(|x| x == "electricity")));
    let groups = tree::share_groups(&one);
    assert!(groups.iter().any(|(n, k, m)| n == "heat" && k == "heat" && m.len() == 3));
    // laid again it is the same content
    let mut a = six.clone();
    let mut b = tree::lay(&six, DEFAULT_CONTENT_TOML, 6).unwrap();
    a.good_index.clear();
    b.good_index.clear();
    assert_eq!(format!("{a:?}"), format!("{b:?}"));
}
