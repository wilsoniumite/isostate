use super::*;
use crate::{
    default_content, default_params,
    landcells::Landform,
    prospect::Deposits,
    save::{self, Game},
    world::World,
};

fn pair() -> State {
    let mut st = State {
        T_max: 2,
        town_active: vec![true; 2],
        town_cost: Mat::zeros(2, 2),
        price: Mat::zeros(2, 1),
        know: Mat::zeros(2, 1),
        ..State::default()
    };
    start(&mut st, &default_content());
    st
}

#[test]
fn one_inbox_and_no_foreknowledge() {
    let mut st = pair();
    let mut news = st.market_news.take().unwrap();
    news.surveys.local = vec![Log::default(); 2];
    news.surveys.local[1][2] = Sample { tests: 2, hits: 1 };
    st.price[(1, 0)] = 7.;
    st.know[(1, 0)] = 0.5;
    news.deliver(&st);
    assert_eq!(news.quote(0, 1, 0), None);
    assert_eq!(news.skill(0, 1, 0), 0.);
    assert_eq!(news.evidence(0)[2], Sample::default());
    st.price[(1, 0)] = 9.;
    st.know[(1, 0)] = 0.75;
    news.surveys.local[1][2].tests += 1;
    news.deliver(&st);
    assert_eq!(news.quote(0, 1, 0), Some(7.));
    assert_eq!(news.skill(0, 1, 0), 0.5 / 12.);
    assert_eq!(news.evidence(0)[2], Sample { tests: 2, hits: 1 });
    for _ in 0..22 {
        news.deliver(&st);
    }
    assert_eq!(news.skill(0, 1, 0), 0.75);
    assert_eq!(news.evidence(0)[2], Sample { tests: 3, hits: 1 });
    news.deliver(&st);
    assert_eq!(news.skill(0, 1, 0), 0.75 / 12.);
}

#[test]
fn a_new_or_reopened_route_waits_for_its_first_delivery() {
    let mut st = pair();
    let mut news = st.market_news.take().unwrap();
    st.town_active[1] = false;
    news.deliver(&st);
    st.town_active[1] = true;
    news.deliver(&st);
    assert_eq!(news.quote(0, 1, 0), None);
    news.deliver(&st);
    assert_eq!(news.quote(0, 1, 0), Some(0.));
    st.town_cost[(0, 1)] = f64::INFINITY;
    news.deliver(&st);
    assert_eq!(news.quote(0, 1, 0), None);
    assert_eq!(news.quote(1, 0, 0), Some(0.));
    st.town_cost[(0, 1)] = 0.;
    news.deliver(&st);
    assert_eq!(news.quote(0, 1, 0), None);
    news.deliver(&st);
    assert_eq!(news.quote(0, 1, 0), Some(0.));
}

#[test]
fn survey_choices_see_reports_but_only_the_probe_sees_the_seam() {
    let c = default_content();
    let coal = c.sector_field.iter().position(|f| f == "coal").unwrap();
    let mut st = pair();
    let mut ds = Deposits::none(1, 4, 1);
    for (k, top) in [184., 183., 3., 100.].into_iter().enumerate() {
        ds.kind_mut("coal").set(k, 1., top, if k == 2 { 1. } else { 0. });
    }
    st.N = 4;
    st.world = World {
        W: 4,
        H: 1,
        land: vec![true; 4],
        ores: vec![crate::world::OreField { ground: "coal".into(), field: vec![1.; 4] }],
        landform: Some(Box::new(Landform {
            rock: vec![1, 2, 1, 2],
            height: vec![1.; 4],
            lake_id: vec![0; 4],
            deposits: ds,
            ..Landform::default()
        })),
        ..World::default()
    };
    st.mine_sectors = vec![coal];
    st.mine_head = vec![-1, -1, -1, 3];
    st.mine_opened = vec![0, 0, 0, 1748];
    st.mine_promise = Mat::filled(1, 4, 4.);
    st.catch = vec![0; 4];
    st.dcatch = vec![0., 1., 0., 0.];
    st.urban = vec![false; 4];
    start(&mut st, &c);
    assert_eq!(st.mine_promise.data, vec![0., 0., 0., 4.]);
    let news = st.market_news.as_mut().unwrap();
    assert!(news.proved(0, 2) && news.proved(0, 3) && news.proved(1, 0));
    assert!(!news.proved(0, 0) && !news.proved(0, 1));
    news.surveys.local[1][2] = Sample { tests: 5, hits: 5 };
    news.deliver(&State {
        town_active: vec![true; 2],
        town_cost: Mat::zeros(2, 2),
        ..State::default()
    });
    let mut local = st.clone();
    local.town_cost[(0, 1)] = f64::INFINITY;
    let p = MarketNewsParams::game();
    exchange(&mut local, &c, &p);
    let alone = local.market_news.as_ref().unwrap();
    assert_eq!(alone.surveys.tested, vec![183., 0., 0., 0.]);
    assert!(!alone.proved(0, 0));
    assert_eq!(alone.surveys.local[0][1], Sample { tests: 1, hits: 0 });
    exchange(&mut st, &c, &p);
    let informed = st.market_news.as_ref().unwrap();
    assert_eq!(informed.surveys.tested, vec![0., 183., 0., 0.]);
    assert!(informed.proved(0, 1));
    assert_eq!(informed.surveys.local[0][2], Sample { tests: 1, hits: 1 });
}

/// A town tests as deep as the deepest way of boring it knows, and tests a
/// square again once it can bore deeper than it did (docs/rules/market-news.md).
#[test]
fn a_town_bores_as_deep_as_the_deepest_way_it_knows_and_tests_again() {
    let c = default_content();
    let coal = c.sector_field.iter().position(|f| f == "coal").unwrap();
    // a way of boring named for an idea the content has, and one it lacks
    let rail = c.tech_name.iter().position(|n| n == "railway").unwrap();
    let mut p = MarketNewsParams::game();
    p.bores = [("railway".to_string(), 548.), ("no such idea".to_string(), 9000.)].into_iter().collect();
    let mut st = pair();
    st.know = Mat::zeros(2, c.NT);
    let mut ds = Deposits::none(1, 1, 1);
    ds.kind_mut("coal").set(0, 1., 400., 0.);
    st.N = 1;
    st.world = World {
        W: 1,
        H: 1,
        land: vec![true],
        ores: vec![crate::world::OreField { ground: "coal".into(), field: vec![1.] }],
        landform: Some(Box::new(Landform { rock: vec![1], height: vec![1.], lake_id: vec![0], deposits: ds, ..Landform::default() })),
        ..World::default()
    };
    st.mine_sectors = vec![coal];
    st.mine_head = vec![-1];
    st.mine_opened = vec![0];
    st.mine_promise = Mat::filled(1, 1, 0.);
    st.catch = vec![0];
    st.dcatch = vec![0.];
    st.urban = vec![false];
    start(&mut st, &c);
    assert_eq!(p.reach(&st, &c), vec![183., 183.]);
    exchange(&mut st, &c, &p);
    let news = st.market_news.as_ref().unwrap();
    assert_eq!(news.surveys.tested, vec![183.]);
    assert!(!news.proved(0, 0));
    // the rods' town cannot test it again
    exchange(&mut st, &c, &p);
    assert_eq!(st.market_news.as_ref().unwrap().surveys.local[0][1].tests, 1);
    // a crumb of the idea is not knowing it; past `inspect::KNOWS` the town bores to 548 m
    st.know[(0, rail)] = crate::inspect::KNOWS;
    assert_eq!(p.reach(&st, &c), vec![183., 183.]);
    st.know[(0, rail)] = 0.25;
    assert_eq!(p.reach(&st, &c), vec![548., 183.]);
    exchange(&mut st, &c, &p);
    let news = st.market_news.as_ref().unwrap();
    assert_eq!(news.surveys.tested, vec![548.]);
    assert!(news.proved(0, 0));
}

#[test]
fn ground_laid_by_hand_is_public_without_a_survey() {
    use crate::edits::{Edit, Ground};

    let mut game = Game::new(7, 0);
    let st = &game.sim.st;
    let news = st.market_news.as_ref().unwrap();
    let row = |ground: &str| {
        news.surveys.minerals.iter().find(|m| m.ground == ground).unwrap().sector_row
    };
    let (coal, ore) = (row("coal"), row("iron"));
    let ds = &st.world.landform.as_ref().unwrap().deposits;
    let cell = (0..st.N).find(|&c| {
        st.world.land[c] && !st.urban[c] && st.catch[c] >= 0
            && !news.proved(coal, c) && !news.proved(ore, c)
            && ds.nodes(c, st.world.W).all(|k| ds.kinds.iter().all(|d| !d.holds(k)))
    }).unwrap();
    let before = news.surveys.local.clone();
    for kind in [Ground::Coal, Ground::IronOre] {
        let edit = Edit::Ground { kind, lay: true, size: 0, squares: vec![cell] };
        game.give(save::Order::ByHand { edit }).unwrap();
        let s = &game.sim.st;
        let news = s.market_news.as_ref().unwrap();
        assert!(news.proved(coal, cell));
        assert_eq!(news.proved(ore, cell), kind == Ground::IronOre);
        assert_eq!(news.surveys.tested[cell], 0.);
        assert_eq!(news.surveys.local, before);
    }

    // the same orders given again on the same land: the same news
    let mut again = Game::new(7, 0);
    for given in &game.orders {
        again.give(given.order.clone()).unwrap();
    }
    assert_eq!(again.orders, game.orders);
    assert_eq!(again.sim.st.market_news, game.sim.st.market_news);
}

#[test]
fn off_is_absent_and_round_trips() {
    let p = default_params();
    let off = p
        .with_toml_overrides("[market_news]\nenabled=false")
        .unwrap();
    assert!(!off.market_news.enabled);
    assert!(
        !serde_json::to_string(&off)
            .unwrap()
            .contains("\"market_news\"")
    );
    let mut st = State::default();
    exchange(&mut st, &default_content(), &off.market_news);
    assert!(st.market_news.is_none());
}

/// `game` saved in a file of its own and opened again (`save::write_file`,
/// `save::open_file`).
fn opened(game: &Game, name: &str) -> Game {
    let dir = std::env::temp_dir().join(format!("isostate-market-news-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("game.isosave");
    save::write_file(&path, game, name, false, None, 0, &Default::default()).unwrap();
    let (head, again, _) = save::open_file(&path).unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!((head.year, head.month), (game.last_year(), game.month));
    again
}

#[test]
fn saved_opening_rule_survives_a_save_and_a_second_save() {
    let mut game = Game::new(7, 0);
    for _ in 0..14 {
        game.month().unwrap();
    }
    assert!(game.sim.params.market_news.enabled);
    let mut again = opened(&game, "first");
    assert!(again.sim.params.market_news.enabled);
    assert_eq!(game.sim.st.market_news, again.sim.st.market_news);
    game.month().unwrap();
    again.month().unwrap();
    assert_eq!(save::check(&game.sim), save::check(&again.sim));
    assert_eq!(game.sim.st.market_news, again.sim.st.market_news);

    let next = opened(&again, "second");
    assert_eq!(next.sim.st.market_news, again.sim.st.market_news);
    assert_eq!(save::check(&next.sim), save::check(&game.sim));
}
