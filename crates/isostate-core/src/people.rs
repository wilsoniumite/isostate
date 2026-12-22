//! Population: the year's births, deaths and settlers (`peopling`, `ages`),
//! the famine's news, and migration toward better wages.

use isostate_globe::m;
use crate::content::Content;
use crate::mat::Mat;
use crate::params::Params;
use crate::state::{Event, State};
use crate::util::{argmin, fmt_pct, pairwise_sum};

/// The famine line: a town that got under this share of the food it needs in a
/// month went hungry that month (`growth`, the news, settlers and the preview).
pub const FAMINE_LINE: f64 = 0.82;

pub fn growth(st: &mut State, C: &Content, P: &Params, year: i64, events: &mut Vec<Event>) -> Vec<f64> {
    let T = st.T_max;
    let act = st.town_active.clone();
    let y: Vec<f64> = st.y_acc.iter().map(|&v| v / 12.0).collect();
    st.y_ratio = (0..T).map(|t| if act[t] { y[t] } else { 0.0 }).collect();
    let famine: Vec<bool> = (0..T).map(|t| act[t] && st.food_min_acc[t] < FAMINE_LINE).collect();
    // people (docs/rules/people.md): the rows make the year's births and deaths, and
    // this sends those a dearth drives abroad and brings the settlers
    let g = crate::peopling::growth(st, P, &y, year, events);
    let hit: Vec<usize> = (0..T).filter(|&t| famine[t] && st.town_founded[t] < year - 2).collect();
    if hit.len() >= 3 {
        let mins: Vec<f64> = hit.iter().map(|&t| st.food_min_acc[t]).collect();
        let worst = hit[argmin(&mins)];
        let mut ev = Event::new(
            year as f64 + 0.6,
            "famine",
            0.7,
            format!("Hunger in {} towns", hit.len()),
            format!(
                "Bread runs short across the country. In {}, the worst hit, households get {} of the food they need at the worst point of the year.",
                st.town_name[worst],
                fmt_pct(st.food_min_acc[worst], 0)
            ),
        );
        ev.town = Some(worst);
        ev.cell = Some(st.town_node[worst]);
        events.push(ev);
    } else {
        for &i in &hit {
            let mut ev = Event::new(
                year as f64 + 0.6,
                "famine",
                0.5,
                format!("Hunger in {}", st.town_name[i]),
                format!(
                    "Bread runs short in {}: households get {} of the food they need at the worst point of the year.",
                    st.town_name[i],
                    fmt_pct(st.food_min_acc[i], 0)
                ),
            );
            ev.town = Some(i);
            ev.cell = Some(st.town_node[i]);
            events.push(ev);
        }
    }
    // chronicle: the year's hunger says how short the food ran, before the measure is cleared
    crate::chronicle::famine_provenance(st, P, year, events);
    // ages (docs/rules/people.md): the year's flows run on the rows, and the people are written from them
    crate::ages::year(st, C, P, &y, year);
    st.y_acc.iter_mut().for_each(|v| *v = 0.0);
    st.food_min_acc.iter_mut().for_each(|v| *v = 9.0);
    st.engel.meals.new_year();
    g
}

/// How long before a hunger item's year its hands are set against: fifty years, or the books'
/// first year where the game is younger. Picked by hand, as long as the Chronicle's half-centuries.
pub const FAMINE_BEFORE: i64 = 50;

/// The year's hunger says where the region's hands were that year against fifty years before
/// (21 December 2026: "Bread runs short across the country" was the whole reason given, in a
/// region whose real wage read 22.9 times 1750's). Read from the year's books once they close
/// (`accounts::hands_split`): the shares at work on the land, in the works and carting. The item
/// names no cause: a lorry branch that took carting off the roads starved its towns all the same
/// (the manager's note of 21 December 2026), so it says what the books show and no more.
pub fn famine_hands(st: &State, year: i64, events: &mut [Event]) {
    if !events.iter().any(|e| e.kind == "famine" && e.year.floor() as i64 == year) {
        return;
    }
    let Some(now) = crate::accounts::hands_split(st, year) else { return };
    let then_year = (year - FAMINE_BEFORE).max(st.acct.start_year);
    if then_year >= year {
        return;
    }
    let Some(then) = crate::accounts::hands_split(st, then_year) else { return };
    let line = format!(
        " Of the region's hands {} work the land, {} the works and {} the carts, against {}, {} and {} in {then_year}.",
        fmt_pct(now[0], 0),
        fmt_pct(now[1], 0),
        fmt_pct(now[2], 0),
        fmt_pct(then[0], 0),
        fmt_pct(then[1], 0),
        fmt_pct(then[2], 0)
    );
    for e in events.iter_mut().filter(|e| e.kind == "famine" && e.year.floor() as i64 == year) {
        e.text.push_str(&line);
    }
}

pub fn migration(st: &mut State, _C: &Content, P: &Params, year: i64) {
    let act: Vec<usize> = (0..st.T_max).filter(|&t| st.town_active[t]).collect();
    // city (docs/rules/ground.md): after 1900 people follow jobs, the wage and the works' new hands
    let pull = crate::city::pull(st, P, year, &act);
    let n = act.len();
    if n < 2 {
        return;
    }
    let y: Vec<f64> = match pull {
        Some(p) => p,
        None => act.iter().map(|&t| st.y_ratio[t].max(1e-3)).collect(),
    };
    let mut wgt = Mat::zeros(n, n);
    for i in 0..n {
        for j in 0..n {
            if i == j {
                continue;
            }
            let gain = (y[j] / y[i] - 1.0).max(0.0);
            let c = st.town_cost[(act[i], act[j])];
            wgt[(i, j)] = gain * if c.is_finite() { m::exp(-c / P.migration_dist) } else { 0.0 };
        }
    }
    let tot: Vec<f64> = (0..n).map(|i| pairwise_sum(wgt.row(i))).collect();
    let movers: Vec<f64> = (0..n).map(|i| P.migration_rate * st.pop[act[i]] * tot[i].min(1.0)).collect();
    #[cfg(feature = "caps-count")]
    for i in 0..n {
        crate::caps!(MovesOut, act[i], st.pop[act[i]], tot[i], tot[i].min(1.0));
    }
    let mut flow = Mat::zeros(n, n);
    for i in 0..n {
        for j in 0..n {
            let share = if tot[i] > 0.0 { wgt[(i, j)] / tot[i].max(1e-12) } else { 0.0 };
            flow[(i, j)] = movers[i] * share;
        }
    }
    // people (docs/rules/people.md): a town takes in only as many as it can house
    crate::peopling::limit_arrivals(st, P, &act, &mut flow);
    // ages (docs/rules/people.md): migrants carry their ages and schooling
    crate::ages::migrate(st, P, &act, &flow);
    let cash_pc: Vec<f64> = act.iter().map(|&t| st.hh_cash[t].max(0.0) / st.pop[t].max(1.0)).collect();
    // the money in runs down the columns one by one; the money out is pairwise
    let mut money_in = vec![0.0; n];
    for i in 0..n {
        for j in 0..n {
            money_in[j] += flow[(i, j)] * cash_pc[i];
        }
    }
    for (k, &t) in act.iter().enumerate() {
        let money_out = crate::util::pairwise_sum_by(n, |j| flow[(k, j)] * cash_pc[k]);
        st.hh_cash[t] += money_in[k] - money_out;
    }
    // the migrants moved on the rows; the people written from them
    crate::ages::write_pop(st, P);
    st.migration_flow = flow;
}

