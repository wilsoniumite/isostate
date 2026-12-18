use super::*;
use crate::{
    default_content, default_params,
    landcells::Landform,
    prospect::Deposits,
    save::{self, Game, Save},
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
    for (k, top) in [151., 150., 3., 100.].into_iter().enumerate() {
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
    exchange(&mut local);
    let alone = local.market_news.as_ref().unwrap();
    assert_eq!(alone.surveys.tested, vec![true, false, false, false]);
    assert!(!alone.proved(0, 0));
    assert_eq!(alone.surveys.local[0][1], Sample { tests: 1, hits: 0 });
    exchange(&mut st);
    let informed = st.market_news.as_ref().unwrap();
    assert_eq!(informed.surveys.tested, vec![false, true, false, false]);
    assert!(informed.proved(0, 1));
    assert_eq!(informed.surveys.local[0][2], Sample { tests: 1, hits: 1 });
}

#[test]
fn ground_laid_by_hand_is_public_without_a_survey() {
    use crate::edits::{Edit, Ground};

    let mut game = Game::new(7, 6, 0);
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
        assert!(!news.surveys.tested[cell]);
        assert_eq!(news.surveys.local, before);
    }

    let loaded = save::load(&game.save(0), |_| {}).unwrap();
    assert!(!loaded.drifted && loaded.refused.is_empty());
    assert_eq!(loaded.game.sim.st.market_news, game.sim.st.market_news);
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
    exchange(&mut st);
    assert!(st.market_news.is_none());
}

#[test]
fn saved_opening_rule_survives_replay_and_a_second_save() {
    let mut game = Game::new(7, 6, 0);
    for _ in 0..14 {
        game.month().unwrap();
    }
    let file = game.save(0);
    assert_eq!(file.format, crate::save::FORMAT);
    assert!(file.rules.market_news);
    let read = Save::from_text(&file.to_text()).unwrap();
    let mut again = save::load(&read, |_| {}).unwrap();
    assert!(!again.drifted);
    assert_eq!(game.sim.st.market_news, again.game.sim.st.market_news);
    game.month().unwrap();
    again.game.month().unwrap();
    assert_eq!(save::check(&game.sim), save::check(&again.game.sim));

    let mut old = serde_json::to_value(&file).unwrap();
    old["rules"].as_object_mut().unwrap().remove("market_news");
    let why = Save::from_text(&old.to_string()).unwrap_err();
    assert!(why.contains("rules.market_news"));
    for layout in [6, 7] {
        old["format"] = layout.into();
        old["rules"]["market_news"] = (layout == 7).into();
        let previous = Save::from_text(&old.to_string()).unwrap();
        // layout 6 is 0.6.0's; layout 7 and on, before this one, a development build's
        let (said, word) = if layout < 7 { (save::EARLIER_WORLD, "0.6.0") } else { (save::EARLIER_BUILD, "development build") };
        assert_eq!(previous.refused(), Some(said));
        assert!(previous.params().unwrap_err().contains(word));
        let err = save::load(&previous, |_| panic!("earlier game was played")).unwrap_err();
        assert!(err.contains(word));
        assert!(save::load_on_test_land(&previous, |_| {}).is_err());
    }
    let next = again.game.save(0);
    assert_eq!(next.format, file.format);
    assert!(!save::load(&next, |_| {}).unwrap().drifted);
}
