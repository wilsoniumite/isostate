//! One ordinary game, including the first mid-year save on either start.
use isostate_core::{params::Rules, save::{self, Game, Save, Switches}};

#[test]
fn firms_and_carters_buy_the_machines_the_workshops_make() {
    let p = isostate_core::default_params();
    let c = isostate_core::tree::content(&p, isostate_core::default_content()).unwrap();
    let tech = |name: &str| c.tech_name.iter().position(|k| k == name).unwrap();
    let machine = |name: &str| c.tasks.uses.iter().find(|u| u.name == name).unwrap();
    assert!(machine("hoist").on_works && machine("electric_drive").on_works);
    assert!(machine("lorry").on_carting);
    for (name, id, idea, per_load, tonnes, hands) in [
        ("hoist", "2410", "hoist", 0.0111786, 29.3, 18.558),
        ("lorry", "2417", "motor_vehicle", 0.420158, 1.1, 3.0),
    ] {
        let u = machine(name);
        let g = c.gi(&format!("m{id}"));
        let recipe = tech(&format!("craft_{id}"));
        assert!(c.tech_needs[recipe].contains(&tech(idea)) && !c.tech_known[recipe]);
        assert_eq!(u.idea, Some(tech(idea)));
        assert_eq!(u.plant.len(), 1);
        assert_eq!(u.plant[0].0, g);
        assert!((u.plant[0].1 * per_load - 1.0).abs() < 1e-8);
        assert!((u.plant[0].1 * c.unit_t[g].unwrap() - tonnes).abs() < 1e-8);
        assert!((c.tasks.spread[u.class][0].1 * u.scale * hands - 1.0).abs() < 1e-8);
        assert!(c.props.row(g).iter().all(|&x| x == 0.0));
    }
}

#[test]
fn knowing_how_to_haul_does_not_give_a_town_the_plant() -> Result<(), String> {
    use isostate_core::{edits::{self, Edit}, sim, tasks::HAUL};
    let mut island = Game::begin(Rules::Game, 7, 6, 123, 1900, false, Switches::default())?.sim;
    let town = (0..island.st.T_max).max_by(|&a, &b| island.st.pop[a].total_cmp(&island.st.pop[b])).unwrap();
    for tech in ["hoist", "motor_vehicle", "craft_2410", "craft_2417"] {
        edits::carry_out(&mut island, &Edit::Discover { tech: tech.into(), town })?;
    }
    // Both markets have the knowledge and fuel. Only one can sell plant.
    // The test adds stock directly to isolate the buyer from the makers.
    for supplied in [false, true] {
        let mut s = island.clone();
        let c = &island.content;
        for t in (0..s.st.T_max).filter(|&t| s.st.town_active[t]) {
            for name in ["coal", "oil", "m2410", "m2417"] {
                if supplied || !name.starts_with('m') {
                    s.st.inv[(t, c.gi(name))] = s.st.pop[t];
                }
            }
        }
        for m in 0..12 {
            sim::run_month(&mut s, m)?;
        }
        sim::end_year(&mut s);
        for m in 0..4 {
            sim::run_month(&mut s, m)?;
        }
        let st = &s.st;
        let column = |name| c.tasks.plant_goods.iter().position(|&g| g == c.gi(name)).unwrap();
        let (crane, truck) = (column("m2410"), column("m2417"));
        assert!(st.tasks.f_order.iter().any(|r| r[crane] > 0.0));
        assert_eq!(st.tasks.f_plant.iter().any(|r| r[crane] > 0.0), supplied);
        assert_eq!(st.tasks.cart_plant.iter().any(|r| r[truck] > 0.0), supplied);
        assert_eq!(st.tasks.cart_held.iter().any(|r| r[HAUL] > 0.0), supplied);
        assert_eq!(st.tasks.f_held.iter().enumerate().any(|(f, part)| {
            st.f_alive[f] && c.method_name[st.f_method[f]].starts_with("craft_") && part[HAUL] > 0.0
        }), supplied);
    }
    Ok(())
}

#[test]
fn both_starts_use_the_same_world_and_replay_next_month() -> Result<(), String> {
    for landfall in [false, true] {
        let mut game = Game::begin(Rules::Game, 7, 6, 123, 1900, landfall, Switches::default())?;
        let p = &game.sim.params;
        let c = &game.sim.content;
        assert_eq!((c.G, c.M), (300, 321));
        let hay = c.gi("m1691");
        let meadow = c.sector_name.iter().position(|s| s == "meadow").unwrap();
        assert!(c.grazed(meadow) && !c.sector_digs[meadow]);
        assert_eq!(c.sector_good[meadow], hay);
        assert!(!c.method_name.iter().any(|n| n == "craft_1691"));
        // The staple is the flour milled from 18.1 kg of grain.
        for (food, energy) in [("m1698", 18.1 * 2.5), ("m1699", 18.1 * 0.65), ("m1705", 48.)] {
            assert!((c.props[(c.gi(food), 0)] * 18.1 * 2.72 - energy).abs() < 1e-6);
        }
        assert!(p.tree.causes && p.tasks.rungs && p.tasks.whole && p.hands.feasible_bids);
        assert!(p.agents.trade && p.agents.works && p.engel.preview_meals && p.market_news.enabled);
        assert!(p.ports.enabled && p.firms.by_month);
        assert!(p.prices.spoils_unkept && p.mines.glut);
        assert!(p.mines.royalty_activity && p.machines.donor_stock);
        assert!(p.commons.carry_debt && p.fuel.ration && !p.fuel.fallback);
        let loss = isostate_core::tree::month_loss(c, p);
        assert_eq!(loss[c.gi("services")], 1.);
        assert!(loss[c.gi("grain")] < 1.);
        assert!(!p.abroad.ideas && !game.begun.experimental);
        assert_eq!(p.immigration.enabled, landfall);
        // The six foundry goods also join the groups added by Matter.
        let members: Vec<_> = c.goods_groups.iter().flat_map(|g| &g.members).collect();
        for name in c.good_index.keys() {
            assert_eq!(members.iter().filter(|&&key| key == name).count(), 1, "{name}");
        }
        // The schedule applies only to hours that Matter leaves to be
        // divided. Keyed recipes already account for their machines.
        let craft: Vec<_> = c.method_name.iter().enumerate().filter(|(_, n)| n.starts_with("craft_")).collect();
        assert_eq!(craft.len(), 263);
        let mut scheduled = 0;
        for (m, name) in craft {
            let shares = c.tasks.method[m];
            if shares.iter().sum::<f64>() > 0.0 {
                assert!((shares.iter().sum::<f64>() - 1.0).abs() < 1e-9, "{name}");
                scheduled += 1;
            } else {
                assert!(matches!(name.as_str(),
                    "craft_1662" | "craft_1663" | "craft_1664" | "craft_1702"
                    | "craft_1708" | "craft_1709" | "craft_1711" | "craft_1712" | "craft_1713"
                    | "craft_1714" | "craft_1715" | "craft_2395" | "craft_2437" | "craft_2438"
                    | "craft_2439" | "craft_2458" | "craft_1969" | "craft_2515"
                ), "missing tasks for {name}");
            }
        }
        assert_eq!(scheduled, 245);
        // The last unrecorded December and the first January must agree on
        // what was put away. Every food is eaten, lost or kept.
        // Even a very rich landlord cannot eat or brew an unlimited
        // quantity. The family's purchases pass through this budget too.
        let grain = c.gi("grain");
        let beer = c.gi("beer");
        let grain_limit = c.ends[0] / c.props[(grain, 0)] + 1.;
        assert!(grain_limit.is_finite());
        let n_goods = c.G;
        let mut mouths = vec![0.; game.sim.st.T_max];
        let mut last = game.sim.st.engel.meals.month.closing;
        assert!(last > 0.);
        for month in 0..14 {
            if month < 12 {
                for (n, &pop) in mouths.iter_mut().zip(&game.sim.st.pop) {
                    *n += pop * game.sim.params.lord_share;
                }
            }
            game.month()?;
            let st = &game.sim.st;
            if month < 2 {
                use isostate_core::inspect::{self, Thing};
                let t = st.town_active.iter().position(|&a| a).unwrap();
                let told = inspect::tell(&game.sim, Thing::Town(t))?;
                let rows = &told.groups.iter().find(|g| g.name == "Money and prices").unwrap().rows;
                let no_news = month == 0 || landfall;
                assert_eq!(rows.iter().any(|(k, v)| k == "grain prices by post" && v == "none received"), no_news);
                assert_eq!(rows.iter().any(|(k, _)| k == "lowest before freight"), !no_news);
            }
            let n = st.f_alive.len();
            assert!(n > st.F_count);
            assert_eq!(st.f_owner.len(), n);
            assert_eq!(st.f_paid.len(), n);
            assert_eq!(st.works_lease.len(), n);
            assert_eq!(st.bm.f_month.len(), n);
            assert_eq!(st.bm.f_held.len(), n);
            let m = &game.sim.st.engel.meals.month;
            assert!((m.opening - last).abs() < 1e-8);
            let used = m.eaten.iter().sum::<f64>() + m.lost + m.closing;
            assert_eq!(m.hungry, m.short.iter().map(|r| r.people).sum::<f64>());
            for r in &m.short {
                assert!(r.eaten < 0.82 && r.delivered <= r.ordered + 1e-10);
                assert!(r.eaten <= r.opening + r.delivered + 1e-10);
            }
            for i in 0..5 {
                assert!(m.meat[i] + m.milk[i] <= m.eaten[i] + 1e-8);
            }
            assert!((m.opening + m.delivered - used).abs() < 1e-9 * used.max(1.));
            last = m.closing;
        }
        // The two groups of buyers have different food mixes. Each column
        // of the annual needs table must reconcile to its own receipts.
        let books = &game.sim.st.acct;
        let year = &books.years[0];
        let rec = books.year(0).expect("first year's accounts");
        let fields = isostate_core::accounts::GOODS_FIELDS;
        for (t, people) in mouths.into_iter().enumerate() {
            let bought = |g: usize| {
                let at = (t * n_goods + g) * fields.len();
                let paid = |name| rec.goods[at + fields.iter().position(|&s| s == name).unwrap()] as f64;
                paid("landlords") + paid("families")
            };
            let used = bought(grain) + bought(beer);
            assert!(bought(beer) <= people * 1.000001 + 1e-6);
            assert!(used <= grain_limit * people * 1.000001 + 1e-6, "town {t}: {used} grain and beer for {people} person months");
        }
        for (i, paid) in [year.spend_households, year.spend_landlords + year.spend_families].into_iter().enumerate() {
            let needs = rec.needs.chunks_exact(2).map(|row| row[i] as f64).sum::<f64>();
            assert!((needs - paid).abs() <= 1e-5 * paid.abs() + 1e-3, "column {i} needs {needs}, paid {paid}");
        }
        let written = game.save(124);
        assert_eq!(written.format, save::FORMAT);
        let mut earlier = written.clone();
        earlier.format = 6;
        assert!(earlier.params().is_err() && save::load(&earlier, |_| {}).is_err());
        let saved = Save::from_text(&written.to_text())?;
        let mut resumed = save::load(&saved, |_| {})?;
        assert!(!resumed.drifted && resumed.refused.is_empty());
        game.month()?;
        resumed.game.month()?;
        assert_eq!(game.save(125).to_text(), resumed.game.save(125).to_text());
    }
    Ok(())
}
