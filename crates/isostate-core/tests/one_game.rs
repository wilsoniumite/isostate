//! One ordinary game, including the first mid-year save on either start.
use isostate_core::{params::Rules, save::{self, Game, Save, Switches}};

#[test]
fn both_starts_use_the_same_world_and_replay_next_month() -> Result<(), String> {
    for landfall in [false, true] {
        let mut game = Game::begin(Rules::Game, 7, 6, 123, 1900, landfall, Switches::default())?;
        let p = &game.sim.params;
        let c = &game.sim.content;
        assert_eq!((c.G, c.M), (300, 322));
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
        assert_eq!(craft.len(), 264);
        let mut scheduled = 0;
        for (m, name) in craft {
            let shares = c.tasks.method[m];
            if shares.iter().sum::<f64>() > 0.0 {
                assert!((shares.iter().sum::<f64>() - 1.0).abs() < 1e-9, "{name}");
                scheduled += 1;
            } else {
                assert!(matches!(name.as_str(),
                    "craft_1662" | "craft_1663" | "craft_1664" | "craft_1691" | "craft_1702"
                    | "craft_1708" | "craft_1709" | "craft_1711" | "craft_1712" | "craft_1713"
                    | "craft_1714" | "craft_1715" | "craft_2395" | "craft_2437" | "craft_2438"
                    | "craft_2439" | "craft_2458" | "craft_1969" | "craft_2515"
                ), "missing tasks for {name}");
            }
        }
        assert_eq!(scheduled, 245);
        // The last unrecorded December and the first January must agree on
        // what was put away. Account for meals, better preparation and spoilage.
        let mut last = game.sim.st.engel.meals.month.closing;
        assert!(last > 0.);
        for _ in 0..14 {
            game.month()?;
            let st = &game.sim.st;
            let n = st.f_alive.len();
            assert!(n > st.F_count);
            assert_eq!(st.f_owner.len(), n);
            assert_eq!(st.f_paid.len(), n);
            assert_eq!(st.works_lease.len(), n);
            assert_eq!(st.bm.f_month.len(), n);
            assert_eq!(st.bm.f_held.len(), n);
            let m = &game.sim.st.engel.meals.month;
            assert!((m.opening - last).abs() < 1e-8);
            let used = m.eaten.iter().sum::<f64>() + m.prepared + m.lost + m.closing;
            assert!((m.opening + m.delivered - used).abs() < 1e-9 * used.max(1.));
            last = m.closing;
        }
        let written = game.save(124);
        assert_eq!(written.format, 8);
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
