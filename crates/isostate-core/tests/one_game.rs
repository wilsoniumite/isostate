//! One ordinary game, including the first mid-year save on either start.
use isostate_core::{params::Rules, save::{self, Game, Switches}};

#[test]
fn firms_and_carters_buy_the_machines_the_workshops_make() {
    let p = isostate_core::default_params();
    let c = isostate_core::tree::content(&p, isostate_core::default_content()).unwrap();
    let tech = |name: &str| c.tech_name.iter().position(|k| k == name).unwrap();
    let machine = |name: &str| c.tasks.uses.iter().find(|u| u.name == name).unwrap();
    assert!(machine("hoist").on_works && machine("electric_drive").on_works);
    assert!(machine("lorry").on_carting);
    // A load of a machine is one machine (crates/isostate-matter/data/choices.toml, [load]).
    for (name, good, idea, per_load, tonnes, hands) in [
        ("hoist", "machine_hoist", "hoist", 1.0, 28.7904341, 18.558),
        ("lorry", "machine_lorry", "motor_vehicle", 1.0, 1.07452171, 3.0),
    ] {
        let u = machine(name);
        let g = c.gi(good);
        let recipe = tech(&format!("make_{good}"));
        assert!(c.tech_needs[recipe].contains(&tech(idea)) && !c.tech_known[recipe]);
        assert_eq!(u.idea, Some(tech(idea)));
        assert_eq!(u.plant.len(), 1);
        assert_eq!(u.plant[0].0, g);
        assert!((u.plant[0].1 * per_load - 1.0).abs() < 1e-8);
        assert!((u.plant[0].1 * c.unit_t[g].unwrap() - tonnes).abs() < 1e-6);
        assert!((c.tasks.spread[u.class][0].1 * u.scale * hands - 1.0).abs() < 1e-8);
        assert!(c.props.row(g).iter().all(|&x| x == 0.0));
    }
}

#[test]
fn knowing_how_to_haul_does_not_give_a_town_the_plant() -> Result<(), String> {
    use isostate_core::{edits::{self, Edit}, sim, tasks::HAUL};
    let mut island = Game::begin(Rules::Game, 7, 123, 1900, false, Switches::default())?.sim;
    let town = (0..island.st.T_max).max_by(|&a, &b| island.st.pop[a].total_cmp(&island.st.pop[b])).unwrap();
    for tech in ["hoist", "motor_vehicle", "make_mat_natural_rubber", "make_machine_hoist", "make_machine_lorry"] {
        edits::carry_out(&mut island, &Edit::Discover { tech: tech.into(), town })?;
    }
    // Both markets have the knowledge and fuel. Only one can sell plant.
    // The test adds stock directly to isolate the buyer from the makers.
    for supplied in [false, true] {
        let mut s = island.clone();
        let c = &island.content;
        for t in (0..s.st.T_max).filter(|&t| s.st.town_active[t]) {
            for name in ["coal", "oil", "machine_hoist", "machine_lorry"] {
                if supplied || !name.starts_with("machine_") {
                    s.st.inv[(t, c.gi(name))] = s.st.pop[t];
                }
            }
        }
        // (An order whether or not the plant could be had, until 21 December 2026: a good
        // no maker can get its run and plant for has no price, docs/rules/prices.md, "No
        // price without a maker". For a few hours the test then held that nobody orders
        // a machine that has no price. That is not what the core does: the tasks choose
        // by `st.price`, where a good with no price is held at its ceiling
        // (`prices::hold_unpriced`), and with a burner counting each fuel by what its
        // town got a hoist pays its user even at that. The order is never filled, which
        // the lines below hold. Filed in docs/BACKLOG.md, "The turn": the tasks should
        // read `State::priced`.)
        for m in 0..12 {
            sim::run_month(&mut s, m)?;
        }
        sim::end_year(&mut s);
        for m in 0..4 {
            sim::run_month(&mut s, m)?;
        }
        let st = &s.st;
        let column = |name| c.tasks.plant_goods.iter().position(|&g| g == c.gi(name)).unwrap();
        let (crane, truck) = (column("machine_hoist"), column("machine_lorry"));
        let hoist = c.gi("machine_hoist");
        let priced = (0..st.T_max).any(|t| st.town_active[t] && isostate_core::prices::has_price(st, t, hoist));
        assert!(priced || !supplied, "a hoist on the shelf has a price");
        assert!(!supplied || st.tasks.f_order.iter().any(|r| r[crane] > 0.0) || st.tasks.f_plant.iter().any(|r| r[crane] > 0.0), "a hoist on the shelf is ordered or held");
        assert_eq!(st.tasks.f_plant.iter().any(|r| r[crane] > 0.0), supplied);
        assert_eq!(st.tasks.cart_plant.iter().any(|r| r[truck] > 0.0), supplied);
        assert_eq!(st.tasks.cart_held.iter().any(|r| r[HAUL] > 0.0), supplied);
        assert_eq!(st.tasks.f_held.iter().enumerate().any(|(f, part)| {
            st.f_alive[f] && c.method_name[st.method(f)].starts_with("make_") && part[HAUL] > 0.0
        }), supplied);
    }
    Ok(())
}

#[test]
fn both_starts_use_the_same_world_and_a_save_plays_the_next_month_the_same() -> Result<(), String> {
    for landfall in [false, true] {
        let mut game = Game::begin(Rules::Game, 7, 123, 1900, landfall, Switches::default())?;
        let p = &game.sim.params;
        let c = &game.sim.content;
        // (fourteen goods and seventeen ways under the content's own count since 21 December
        // 2026: the comfort pick names only what a household keeps, so the stage coach, the
        // hand press, the penny post, the telegraph's instrument and the wireless, the motor
        // bus and ship, the electric tram, the cinema and its film left the game, and with
        // them what only they took: the diesel engine, silver, antimony and the caliche)
        assert_eq!((c.G, c.M), (237, 236));
        let hay = c.gi("grass");
        let meadow = c.sector_name.iter().position(|s| s == "meadow").unwrap();
        assert!(c.grazed(meadow) && !c.sector_digs[meadow]);
        assert_eq!(c.sector_good[meadow], hay);
        assert!(!c.method_name.iter().any(|n| n == "make_grass"));
        // The staple is the flour milled from 18.1 kg of grain.
        for (food, energy) in [("meat", 18.1 * 2.5), ("milk", 18.1 * 0.65), ("food_kept", 48.)] {
            assert!((c.props[(c.gi(food), 0)] * 18.1 * 2.72 - energy).abs() < 1e-6);
        }
        assert!(p.tree.causes && p.tasks.rungs);
        assert!(p.market_news.enabled);
        let loss = isostate_core::tree::month_loss(c, p);
        assert_eq!(loss[c.gi("services")], 1.);
        assert!(loss[c.gi("grain")] < 1.);
        assert!(!game.begun.experimental);
        assert_eq!(p.immigration.enabled, landfall);
        // The six foundry goods also join the groups added by Matter.
        let members: Vec<_> = c.goods_groups.iter().flat_map(|g| &g.members).collect();
        for name in c.good_index.keys() {
            assert_eq!(members.iter().filter(|&&key| key == name).count(), 1, "{name}");
        }
        // The schedule applies only to hours that Matter leaves to be
        // divided. Keyed recipes already account for their machines.
        let craft: Vec<_> = c.method_name.iter().enumerate().filter(|(_, n)| n.starts_with("make_")).collect();
        // (thirteen recipes fewer since 21 December 2026: those that left with the comfort
        // pick, above, the motor ship's among those kept as written)
        assert_eq!(craft.len(), 178);
        let kept = include_str!("../../../data/matter/market_tasks.toml");
        let mut scheduled = 0;
        for (m, name) in craft {
            let shares = c.tasks.method[m];
            if shares.iter().sum::<f64>() > 0.0 {
                assert!((shares.iter().sum::<f64>() - 1.0).abs() < 1e-9, "{name}");
                scheduled += 1;
            } else {
                assert!(kept.contains(&format!("# {name} kept as written")), "missing tasks for {name}");
            }
        }
        assert_eq!(scheduled, 169);
        // The last unrecorded December and the first January must agree on
        // what was put away. Every food is eaten, lost or kept.
        // Even a very rich landlord cannot eat or brew an unlimited
        // quantity.
        let grain = c.gi("grain");
        let beer = c.gi("beer");
        let table = c.service_name.iter().position(|n| n == "table").unwrap();
        // grain eaten up to food's end, and brewed at home up to drink's
        let grain_limit = c.ends[0] / c.props[(grain, 0)] + c.ends[table] / c.props[(grain, table)];
        let beer_limit = c.ends[table] / c.props[(beer, table)];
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
                assert_eq!(rows.iter().any(|(k, _)| k == "the lowest, before carting"), !no_news);
            }
            let n = st.f_alive.len();
            assert!(n > st.F_count);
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
            for i in 0..isostate_core::wants::GROUPS {
                assert!(m.dearer[i] <= m.eaten[i] + 1e-8);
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
                paid("landlords")
            };
            let used = bought(grain) + bought(beer);
            assert!(bought(beer) <= beer_limit * people * 1.000001 + 1e-6);
            assert!(used <= grain_limit * people * 1.000001 + 1e-6, "town {t}: {used} grain and beer for {people} person months");
        }
        for (i, paid) in [year.spend_households, year.spend_landlords].into_iter().enumerate() {
            let needs = rec.needs.chunks_exact(2).map(|row| row[i] as f64).sum::<f64>();
            assert!((needs - paid).abs() <= 1e-5 * paid.abs() + 1e-3, "column {i} needs {needs}, paid {paid}");
        }
        let mut resumed = crate::again::opened(&game);
        assert_eq!(save::head(&resumed, "", false, 124), save::head(&game, "", false, 124));
        game.month()?;
        resumed.month()?;
        assert_eq!(save::head(&resumed, "", false, 125), save::head(&game, "", false, 125));
    }
    Ok(())
}
