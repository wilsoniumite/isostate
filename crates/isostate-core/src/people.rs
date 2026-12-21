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

/// The towns the year's hunger is told of (`growth`): standing more than two
/// years, and under the famine line in their worst month. Read before the year's
/// end clears the month's measure, for `famine_carting` after the books close.
pub fn hungry_towns(st: &State, year: i64) -> Vec<usize> {
    (0..st.T_max).filter(|&t| st.town_active[t] && st.food_min_acc[t] < FAMINE_LINE && st.town_founded[t] < year - 2).collect()
}

/// The year's hunger says what carting took of what the hungry towns bought
/// (21 December 2026: "Bread runs short across the country" was the whole
/// reason given, in a region whose real wage read 22.9 times 1750's). Read from
/// the year's books once they close, by the reading a town's card gives in its
/// row "came in" (`accounts::carted_in`): the carting paid on what came in from
/// other towns against its worth where it left, for the hungry towns and for
/// the towns that ate their fill. Where carting added more for the hungry, the
/// item says so; where it added no more, the item says that, so that it never
/// lays the hunger on carting where carting is not what differs.
pub fn famine_carting(st: &State, year: i64, hungry: &[usize], events: &mut [Event]) {
    let Some(came) = crate::accounts::carted_in(st, year) else { return };
    let share = |towns: &mut dyn Iterator<Item = usize>| {
        let (worth, cart) = towns.fold((0.0, 0.0), |(w, c), t| (w + came.get(t).map_or(0.0, |x| x.0), c + came.get(t).map_or(0.0, |x| x.1)));
        (worth > 0.0).then(|| cart / worth)
    };
    let fed = share(&mut (0..st.T_max).filter(|&t| st.town_active[t] && !hungry.contains(&t)));
    for e in events.iter_mut().filter(|e| e.kind == "famine" && e.year.floor() as i64 == year) {
        let Some(t) = e.town else { continue };
        // the item of three or more towns tells of them all; one of a single town, of it
        let (who, of): (String, Vec<usize>) = if hungry.len() >= 3 { ("the hungry towns".to_string(), hungry.to_vec()) } else { (st.town_name[t].clone(), vec![t]) };
        let (Some(here), Some(there)) = (share(&mut of.iter().copied()), fed) else { continue };
        let line = if here > there {
            format!(" Carting added {} to the cost of what {who} bought from other towns, against {} in the towns that ate their fill.", fmt_pct(here, 0), fmt_pct(there, 0))
        } else {
            format!(" Carting added {} to the cost of what {who} bought from other towns, no more than in the towns that ate their fill ({}).", fmt_pct(here, 0), fmt_pct(there, 0))
        };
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

