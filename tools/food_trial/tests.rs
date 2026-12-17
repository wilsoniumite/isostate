use super::*;

fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-8, "{a} versus {b}");
}
fn buyer(cash: f64) -> Choice {
    Choice {
        home: Household::default(),
        cash,
        price: QUOTES,
        memory: false,
        storage: true,
        menu: None,
        slices: 100,
    }
}
fn market(rule: Rule) -> Run {
    Run {
        place: places()[0],
        rule,
        slices: 50,
    }
}

#[test]
fn willingness_falls_and_eventually_stops() {
    let want = Want::new(4., 2.);
    close(want.at(0.), 2.);
    close(want.at(1.), 1.5);
    close(want.at(5.), 0.);
}

#[test]
fn a_rich_buyer_cannot_eat_forever() {
    let b = buyer(10_000.).choose(UNLIMITED);
    close(b.eat.iter().sum(), CAP);
    assert!(b.other > 9990.);
    assert!(b.store <= 0.65);
}

#[test]
fn a_cupboard_is_real_food_and_cannot_be_sold() {
    let mut c = buyer(1.);
    c.home.pantry = 0.4;
    let b = c.choose([0.; 5]);
    close(b.eat[0], 0.4);
    close(b.store, 0.);
    close(b.other, c.cash);
    close(buyer(10.).choose([0.; 5]).eat.iter().sum(), 0.);
}

#[test]
fn rationed_potatoes_send_a_shopper_back_for_grain() {
    let c = buyer(1.5);
    let b = c.choose(UNLIMITED);
    let mut cap = UNLIMITED;
    cap[1] = 0.;
    let c2 = c.choose(cap);
    assert!(b.eat[1] > 0. && c2.eat[0] > b.eat[0]);
    close(c2.eat[1], 0.);
    close(bill(&c2.buy, &c.price) + c2.other, c.cash);
}

#[test]
fn taking_a_loss_and_buying_a_gain_can_differ() {
    let mut a = buyer(2.1);
    a.home.accustomed[4] = 0.1;
    let b = a.choose(UNLIMITED);
    a.memory = true;
    let learned = a.choose(UNLIMITED);
    assert!(learned.buy[4] > b.buy[4]);
    let mut h = a.home;
    for _ in 0..6 {
        h.remember(&Basket::default());
    }
    close(h.accustomed[4], 0.05);
}

#[test]
fn redistribution_preserves_every_pooled_budget() {
    let normal = incomes(Shock::Normal, true);
    let transfer = incomes(Shock::Transfer, true);
    assert_eq!(normal, transfer);
    close(incomes(Shock::Transfer, false).iter().sum(), 20.);
    assert!(incomes(Shock::Pay, true)[0] < normal[0]);
}

#[test]
fn shocks_do_not_change_the_weather_or_the_import_share() {
    let place = places()[3];
    let regular = place.deliveries(40, Shock::Normal);
    let half = place.deliveries(40, Shock::Harvest50);
    let domestic = place.deliveries(40, Shock::Blockade);
    close(regular[0] - domestic[0], 0.19);
    close(half[0], 0.19 + domestic[0] / 2.);
    close(regular[1], 2. * half[1]);
    close(regular[2], half[2]);
    close(regular[3], half[3]);
}

#[test]
fn last_months_grain_becomes_this_months_meat_and_beer() {
    let mut s = State::start();
    let r = market(Rule::Flexible);
    let a = r.month(&mut s, 0, Shock::Normal, None, None);
    let b = r.month(&mut s, 1, Shock::Normal, None, None);
    for (i, g) in [MEAT, BEER].into_iter().enumerate() {
        assert!(a.input[i] > 0.);
        close(
            b.opening[g] - a.inventory[g] - b.supply[g],
            a.input[i] / INPUT[i],
        );
    }
    assert!(a.stock_error < 1e-8 && b.stock_error < 1e-8);
}

#[test]
fn exhausted_shops_and_poor_households_cannot_overdraw() {
    let r = market(Rule::Flexible);
    let mut s = State::start();
    s.stock = [0.; N];
    s.pipeline = [0.; 2];
    let m = r.month(&mut s, 0, Shock::Harvest50, None, None);
    assert!(m.asked[0] > m.opening[0]);
    for (i, b) in m.basket.iter().enumerate() {
        assert!(b.other >= 0. && b.store >= 0.);
        close(m.budget[i], bill(&b.buy, &m.price) + b.other);
    }
    for g in 0..N {
        let input = if g == GRAIN { m.input.iter().sum() } else { 0. };
        let bought = mean(&m.basket.map(|b| b.buy[g]));
        close(m.opening[g], bought + input + m.inventory[g] + m.spoiled[g]);
    }
}

#[test]
fn no_storage_means_no_private_spoilage() {
    let r = market(Rule::NoPantry);
    let m = r.month(&mut State::start(), 0, Shock::Normal, None, None);
    close(mean(&m.home_stock), 0.);
    close(mean(&m.home_loss), 0.);
}

#[test]
fn replay_includes_recovery_and_resets_the_fork() {
    let mut one = Vec::new();
    let mut two = Vec::new();
    simulate(&mut one, &market(Rule::Memory));
    simulate(&mut two, &market(Rule::Memory));
    assert_eq!(one, two);
    assert_eq!(
        one.iter().filter(|&&b| b == b'\n').count(),
        MONTHS * SHOCKS.len()
    );
}
