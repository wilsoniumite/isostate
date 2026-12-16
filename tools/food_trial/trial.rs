//! A standalone market. Build with rustc --edition=2024 -O trial.rs.
mod choice;
mod market;
#[cfg(test)]
mod tests;

use choice::*;
use market::*;
use std::io::{BufWriter, Write};

fn mean(x: &[f64]) -> f64 {
    x.iter().sum::<f64>() / x.len() as f64
}

fn variety(x: &[f64; 4]) -> f64 {
    let square = x.iter().map(|q| q * q).sum::<f64>();
    if square == 0. {
        0.
    } else {
        x.iter().sum::<f64>().powi(2) / square
    }
}

fn counter(out: &mut impl Write, slices: usize, reset: bool) {
    writeln!(
        out,
        "rule,prior_group,income,food_share,rations,variety,grain,potato,meat,dairy,beer,pantry,other"
    )
    .unwrap();
    for memory in [false, true] {
        for (h, prior) in INCOMES.into_iter().enumerate() {
            let mut home = Household::default();
            let last = if reset { 60 } else { 59 };
            for month in 0..=last {
                let cash = if reset && month == last {
                    home.pantry = 0.;
                    INCOMES[2]
                } else {
                    prior
                };
                let b = Choice {
                    home,
                    price: QUOTES,
                    cash,
                    storage: true,
                    memory,
                    menu: None,
                    slices,
                }
                .choose(UNLIMITED);
                home.pantry = b.store * (1. - DECAY[0]);
                home.remember(&b);
                if month == last {
                    let food = bill(&b.buy[..4], &QUOTES) / cash;
                    writeln!(out,"{},{},{cash},{food:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10}",
                        if memory {"Memory"} else {"Flexible"},h+1,b.eat.iter().sum::<f64>(),variety(&b.eat),
                        b.eat[0],b.eat[1],b.eat[2],b.eat[3],b.buy[4],home.pantry,b.other).unwrap();
                }
            }
        }
    }
}

fn record(out: &mut impl Write, run: &Run, scenario: Shock, t: usize, m: &Month) {
    let place = run.place;
    let rations = m.basket.map(|b| b.eat.iter().sum::<f64>());
    let eat: [f64; 4] = std::array::from_fn(|g| mean(&m.basket.map(|b| b.eat[g])));
    let hunger = mean(&rations.map(|q| if q < 0.82 - 1e-10 { 1. } else { 0. }));
    let short = mean(&rations.map(|q| (1. - q).max(0.)));
    let supply = m.opening[..4].iter().sum::<f64>();
    let rich = m.basket[4];
    let shelf_loss = m.spoiled[..4].iter().sum::<f64>();
    let food = mean(&m.basket.map(|b| bill(&b.buy[..4], &m.price)));
    let town = mean(&rations);
    // Mean of the individual food shares, giving each group equal weight.
    let share = m
        .basket
        .iter()
        .zip(m.budget)
        .map(|(b, cash)| bill(&b.buy[..4], &m.price) / cash)
        .sum::<f64>()
        / 5.;
    let figures = [
        mean(&m.budget),
        food,
        share,
        mean(&m.basket.map(|b| b.other)),
        town,
        short,
        hunger,
        if supply >= 1. { hunger } else { 0. },
        supply,
        mean(&m.home_stock),
        mean(&m.home_loss),
        shelf_loss,
        m.spoiled[4],
        mean(&m.basket.map(|b| variety(&b.eat))),
        eat[0],
        eat[1],
        eat[2],
        eat[3],
        mean(&m.basket.map(|b| b.buy[4])),
        m.input[0],
        m.input[1],
        m.orders[0],
        m.orders[1],
        m.supply[0],
        m.supply[1],
        m.asked[0],
        m.inventory[0],
        m.price[0],
        m.price[1],
        m.price[2],
        m.price[3],
        m.price[4],
        rations[0],
        rations[1],
        rations[2],
        rations[3],
        rations[4],
        m.home_stock[0],
        m.home_stock[4],
        rich.eat[2],
        m.stock_error,
        m.cash_error,
        m.start_stock,
        m.inventory[..4].iter().sum::<f64>() + mean(&m.home_stock),
        m.meat_from_feed,
        m.supply[2] + m.supply[3],
    ];
    write!(
        out,
        "{},{},{},{},{:?},{:?},{}",
        place.id,
        place.crops,
        place.speed,
        place.weather,
        run.rule,
        scenario,
        t as i32 - WARM as i32 + 1
    )
    .unwrap();
    for value in figures {
        assert!(value.is_finite());
        write!(out, ",{value:.12}").unwrap();
    }
    writeln!(out).unwrap();
}

pub fn simulate(out: &mut impl Write, run: &Run) {
    let mut start = State::start();
    let warm: Vec<_> = (0..WARM)
        .map(|t| run.month(&mut start, t, Shock::Normal, None, None))
        .collect();
    let fixed_menu = (run.rule == Rule::FixedMenu).then(|| menu(&warm[WARM - 12..]));
    let mut orders = [[0.; 2]; MONTHS];
    for scenario in SHOCKS {
        let mut s = start;
        for i in 0..MONTHS {
            let shock = if i < 12 { scenario } else { Shock::Normal };
            let replay = scenario != Shock::Normal;
            let m = run.month(
                &mut s,
                WARM + i,
                shock,
                fixed_menu,
                replay.then_some(orders[i]),
            );
            if scenario == Shock::Normal {
                orders[i] = m.orders;
            }
            record(out, run, scenario, WARM + i, &m);
        }
    }
}

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let slices: usize = args.first().map_or(50, |v| v.parse().unwrap());
    assert!((10..=500).contains(&slices));
    let mut out = BufWriter::new(std::io::stdout().lock());
    if let Some(mode) = args.get(1) {
        assert!(mode == "counter" || mode == "history");
        return counter(&mut out, slices, mode == "history");
    }
    writeln!(out,"place,crops,speed,weather,rule,scenario,month,income,food_cost,food_share,other,rations,shortfall,hunger,amid_plenty,available,pantry,home_loss,shop_loss,beer_loss,variety,grain,potato,meat,dairy,beer,feed,brew,feed_order,brew_order,grain_in,potato_in,grain_asked,grain_left,grain_price,potato_price,meat_price,dairy_price,beer_price,q1,q2,q3,q4,q5,pantry1,pantry5,meat5,stock_error,cash_error,start_stock,end_stock,meat_from_feed,pasture").unwrap();
    for place in places() {
        for rule in RULES {
            simulate(
                &mut out,
                &Run {
                    place,
                    rule,
                    slices,
                },
            );
        }
    }
}
