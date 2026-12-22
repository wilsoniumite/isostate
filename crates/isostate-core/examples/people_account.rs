//! The people's account: who was born, who died and of what, who left, and
//! what set the births (docs/rules/births.md, "The fall after 2000"). It opens
//! saved games and changes none.
//!
//!     people_account decades SAVE [--from YEAR] [--every N]   the region's account, from the years the save keeps
//!     people_account stand SAVE [SAVE ...]                    what sets births on the day of each save
//!     people_account living SAVE [--from YEAR] [--every N]    what the living that births and schooling read is made of
//!     people_account towns SAVE [--from YEAR] [--to YEAR]     every town between two years
//!     people_account forward SAVE LATER                       the ages taken on with other births: what each term took
//!
//! Births are taken apart as `ages/births.rs` makes them: `rest`, the children
//! a woman of her schooling would have living as she grew up; `kids`, what she
//! has at this year's living; and `hold`, what would replace a people at the
//! town's own deaths (`births::r0` at the year's hazards). All are means over
//! the women of 15 to 44.
#![allow(non_snake_case)]

use isostate_core::accounts::{GOODS_FIELDS, KG, KT, TOWN_FIELDS};
use isostate_core::ages::{self, births, GROUPS};
use isostate_core::content::Content;
use isostate_core::params::Params;
use isostate_core::save::{self, Game};
use isostate_core::state::State;
use isostate_core::state_file::Packed;
use isostate_core::wants;

fn open(path: &str) -> Game {
    let (_, g, _): (_, Game, Packed) = save::open_file(std::path::Path::new(path)).unwrap_or_else(|e| panic!("{path}: {e}"));
    g
}

const MOTHERS: usize = 30;

/// Sums over the women of 15 to 44; each is divided by `women` to be read.
#[derive(Clone, Default)]
struct Mothers {
    women: f64,
    kids: f64,
    rest: f64,
    hold: f64,
    low: f64,
    k: f64,
    school: f64,
    y: f64,
    raised: f64,
}

impl Mothers {
    fn join(&mut self, o: &Mothers) {
        self.women += o.women;
        self.kids += o.kids;
        self.rest += o.rest;
        self.hold += o.hold;
        self.low += o.low;
        self.k += o.k;
        self.school += o.school;
        self.y += o.y;
        self.raised += o.raised;
    }

    fn mean(&self, v: f64) -> f64 {
        v / self.women.max(1e-300)
    }
}

/// Town `t`'s mothers at `y` baskets a head, by the rule of `ages::year`.
fn mothers(st: &State, C: &Content, P: &Params, t: usize, y: f64) -> Mothers {
    let mut m = Mothers::default();
    let Some(rows) = st.ages.cohorts(t) else { return m };
    let h = ages::town_hazards(st, C, P, t, y);
    let still = P.people.y_still;
    let r0 = births::r0(&ages::hazards(&P.ages, still, still, 0.0, ages::NOTHING));
    let lifted = if P.frontier.enabled { st.frontier.lifted.get(t).copied().unwrap_or(0.0) } else { 0.0 };
    let f = births::Fertility { r0, low: births::low(&h, &ages::rich_hazards(C, P)), y, lift: 1.0 + P.frontier.births * lifted };
    let hold = births::r0(&h);
    for (_, _, n, c) in rows.each().filter(|r| births::MOTHERS.contains(&r.0)) {
        let w = 0.5 * n;
        let raised = if c.raised > 0.0 { c.raised } else { y };
        let kids = f.children(c);
        let rest = f.children(ages::Carried { school: c.school, raised: y });
        m.women += w;
        m.kids += w * kids;
        m.rest += w * rest;
        m.hold += w * hold;
        m.low += w * f.low;
        m.k += w * births::ramp(c.school);
        m.school += w * c.school;
        m.y += w * y;
        m.raised += w * raised;
    }
    m
}

/// The region's account by stretches of `every` years, from `AgesYear`: births
/// and deaths a thousand are of the mean of the year's people before and after.
/// The region's people at a year's start are the last year's end; those who
/// took ship are what is left over (no settlers come at the half start).
fn decades(g: &Game, from: i64, every: i64) {
    let st = &g.sim.st;
    let ys = &st.ages.years;
    println!("| years | people at the start | births | deaths | of them a dearth's | left or came (the rest) | people at the end | children a woman | living over upbringing | life at birth | school | under 15 | over 64 | school the treasury reaches |");
    println!("|{}", "---|".repeat(14));
    let mut k = ys.iter().position(|y| y.year == from).expect("the year in the save");
    while k + (every as usize) <= ys.len() {
        let block = &ys[k..k + every as usize];
        let start = ys[k - 1].people;
        let (mut p, mut b, mut d, mut f) = (start, 0.0, 0.0, 0.0);
        for y in block {
            let mid = 0.5 * (p + y.people) / 1000.0;
            b += y.births_k * mid;
            d += y.deaths_k * mid;
            f += y.dearth_k * mid;
            p = y.people;
        }
        let mean = |v: &dyn Fn(&ages::AgesYear) -> f64| block.iter().map(v).sum::<f64>() / block.len() as f64;
        let up = mean(&|y| st.series.get("births_y_raised")[((y.year - g.sim.content.start_year) * 12) as usize]);
        let law = mean(&|y| st.purse.years.iter().find(|q| q.year == y.year).map_or(0.0, |q| q.school_level));
        let l = &block[block.len() - 1];
        println!(
            "| {} to {} | {:.0} | {:.0} | {:.0} | {:.0} | {:.0} | {:.0} | {:.2} | {:.3} | {:.1} | {:.1} | {:.3} | {:.3} | {:.1} |",
            block[0].year, l.year, start, b, d, f, l.people - start - b + d, l.people, mean(&|y| y.children), up, mean(&|y| y.life), mean(&|y| y.school), l.under15, l.over64, law
        );
        k += every as usize;
    }
}

/// What sets births on the day of a save: its rows at the last year's living.
fn stand(g: &Game, path: &str) {
    let (st, C, P) = (&g.sim.st, &g.sim.content, &g.sim.params);
    let mut m = Mothers::default();
    let (mut bar, mut people) = (0.0, 0.0);
    for t in (0..st.T_max).filter(|&t| st.town_active[t] && st.pop[t] > 0.0) {
        m.join(&mothers(st, C, P, t, st.y_ratio[t]));
        bar += st.pop[t] * births::school_line(st.ages.ybar[t]);
        people += st.pop[t];
    }
    let name = std::path::Path::new(path).file_name().map_or(String::new(), |n| n.to_string_lossy().into_owned());
    println!(
        "{name}: women {:.0} of {people:.0}; school {:.2}, k {:.3}; living {:.2}, raised at {:.2}; children: at rest {:.3}, now {:.3}, to hold {:.3}, the schooled way's {:.3}; families would buy {:.2} years, the treasury {:.2}, the university {:.2}",
        m.women, m.mean(m.school), m.mean(m.k), m.mean(m.y), m.mean(m.raised), m.mean(m.rest), m.mean(m.kids), m.mean(m.hold), m.mean(m.low), bar / people,
        isostate_core::purse::cohort_years(st), isostate_core::university::cohort_years(st, P)
    );
}

/// A column of the books by its name.
fn col(fields: &[&str], name: &str) -> usize {
    fields.iter().position(|f| *f == name).unwrap_or_else(|| panic!("the books keep no {name}"))
}

/// What the living that births and schooling read is made of, every `every`
/// years: the bare living's cost, of which food and clothing are nearly all,
/// at the cheapest good's price; and the people of towns where that cheapest
/// food is one that nobody there made, sold or bought that year.
fn living(g: &Game, from: i64, every: i64) {
    let (st, C, P, R) = (&g.sim.st, &g.sim.content, &g.sim.params, &g.sim.rec);
    let needs = wants::needs(C, P);
    let good = |n: &str| col(&GOODS_FIELDS, n);
    let of_town = |n: &str| col(&TOWN_FIELDS, n);
    println!("| year | the living read | of it in towns whose cheapest food is not to be had: share of people, living | living elsewhere | a month's bare living | food | clothing | wage | households' income a head | house rent a head | hands for hire a head | land's hands, of all | grain made a land's hand | grain made a head |");
    println!("|{}", "---|".repeat(14));
    let first = (from - st.acct.start_year).max(0) as usize;
    for k in (first..st.acct.hist.n).step_by(every as usize) {
        let year = st.acct.start_year + k as i64;
        let r = st.acct.year(k).expect("the year's books");
        let ry = (year - C.start_year) as usize;
        let (mut n, mut y, mut ghosts, mut ghosts_y) = (0.0, 0.0, 0.0, 0.0);
        let (mut bare, mut food, mut cloth) = (0.0, 0.0, 0.0);
        let (mut wage, mut hands, mut pay, mut rent, mut land, mut grain) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
        let g_grain = C.good_index["grain"];
        for t in (0..R.T).filter(|&t| R.town_active[ry * R.T + t] != 0 && R.town_pop[ry * R.T + t] > 0.0) {
            let pop = R.town_pop[ry * R.T + t] as f64;
            let at = |g: usize, f: usize| r.goods[(t * C.G + g) * KG + f] as f64;
            let own = |f: &str| r.towns[t * KT + of_town(f)] as f64;
            let price: Vec<f64> = (0..C.G).map(|g| Some(at(g, good("price"))).filter(|&p| p > 0.0).unwrap_or(f64::INFINITY)).collect();
            let shop = wants::Shop::at(&price, &C.servers, &needs);
            let cost = |s: usize| if shop.least[s].is_finite() { C.subsistence[s] * shop.least[s] } else { 0.0 };
            let ty = R.town_y[ry * R.T + t] as f64;
            n += pop;
            y += pop * ty;
            bare += pop * (0..C.S).map(cost).sum::<f64>();
            food += pop * cost(0);
            cloth += pop * cost(3);
            let c = shop.cheap[0].0;
            // a load for every hundred people is as good as none
            if c < C.G && at(c, good("made")) + at(c, good("received")) + at(c, good("households")) < 0.01 * pop {
                ghosts += pop;
                ghosts_y += pop * ty;
            }
            wage += own("wage") * own("supply");
            hands += own("supply");
            land += own("hands_land");
            pay += ["pay_works", "pay_land", "pay_projects", "pay_hand", "cart_works", "cart_land", "cart_trade", "div_works", "fund", "issue"].iter().map(|f| own(f)).sum::<f64>() / 12.0;
            rent += own("rent_town") / 12.0;
            grain += at(g_grain, good("made"));
        }
        println!(
            "| {year} | {:.1} | {:.2}, {:.1} | {:.1} | {:.3} | {:.3} | {:.3} | {:.2} | {:.2} | {:.2} | {:.3} | {:.2} | {:.1} | {:.2} |",
            y / n, ghosts / n, if ghosts > 0.0 { ghosts_y / ghosts } else { 0.0 }, (y - ghosts_y) / (n - ghosts).max(1.0), bare / n, food / n, cloth / n, wage / hands, pay / n, rent / n, hands / n, land / hands, grain / land, grain / n
        );
    }
}

/// Each town between two years of a save's record, the largest first: its
/// people, the births the record keeps, and the rest (its deaths, less those
/// who moved in over those who moved out; the save keeps neither by town).
fn towns(g: &Game, from: i64, to: i64) {
    let (st, C, R) = (&g.sim.st, &g.sim.content, &g.sim.rec);
    let at = |v: &[f32], y: i64, t: usize| v[(y - C.start_year) as usize * R.T + t] as f64;
    let mut ts: Vec<usize> = (0..R.T).filter(|&t| at(&R.town_pop, from, t) + at(&R.town_pop, to, t) > 0.0).collect();
    ts.sort_by(|&a, &b| at(&R.town_pop, from, b).total_cmp(&at(&R.town_pop, from, a)));
    println!("| town | {from} | {to} | change | births | births a year a thousand | deaths less incomers | living {from}, {to} |\n|{}", "---|".repeat(8));
    let line = |name: &str, ts: &[usize]| {
        let sum = |v: &[f32], y: i64| ts.iter().map(|&t| at(v, y, t).max(0.0)).sum::<f64>();
        let (a, b) = (sum(&R.town_pop, from), sum(&R.town_pop, to));
        let born: f64 = (from + 1..=to).map(|y| sum(&R.town_births, y)).sum();
        let lived: f64 = (from + 1..=to).map(|y| sum(&R.town_pop, y)).sum();
        let y = |yr: i64| ts.iter().map(|&t| at(&R.town_pop, yr, t) * at(&R.town_y, yr, t).max(0.0)).sum::<f64>() / sum(&R.town_pop, yr).max(1.0);
        println!("| {name} | {a:.0} | {b:.0} | {:+.0}% | {born:.0} | {:.1} | {:.0} | {:.0}, {:.0} |", 100.0 * (b / a.max(1.0) - 1.0), 1000.0 * born / lived.max(1.0), a + born - b, y(from), y(to));
    };
    for &t in ts.iter().take(12) {
        line(&st.town_name[t], &[t]);
    }
    for (name, r) in [("the first 5", 0..5), ("6 to 15", 5..15), ("16 to 30", 15..30), ("the rest", 30..ts.len())] {
        line(name, &ts[r.start.min(ts.len())..r.end.min(ts.len())]);
    }
    let grew = ts.iter().filter(|&&t| at(&R.town_pop, to, t) > at(&R.town_pop, from, t)).count();
    println!("{grew} of {} towns grew", ts.len());
}

/// The region's people taken on by their ages from one save to the year of a
/// later one, at the first one's hazards and the later one's dearths, with the
/// children a woman the history had, and with others: which part of the change
/// is which. It is arithmetic on the ages, not a history: the living, the
/// school and the deaths do not answer.
fn forward(a: &Game, b: &Game) {
    let (st, C, P) = (&a.sim.st, &a.sim.content, &a.sim.params);
    let mut all = ages::Cohorts::empty(1);
    let (mut dead, mut n, mut m) = ([0.0; GROUPS], [0.0; GROUPS], Mothers::default());
    for t in (0..st.T_max).filter(|&t| st.town_active[t] && st.pop[t] > 0.0) {
        let c = st.ages.cohorts(t).expect("the town's ages");
        let (d, r) = (c.in_fifths(&c.deaths(&ages::town_hazards(st, C, P, t, st.y_ratio[t]))), c.row());
        for g in 0..GROUPS {
            dead[g] += d[g];
            n[g] += r[g];
        }
        m.join(&mothers(st, C, P, t, st.y_ratio[t]));
        all.put(c);
    }
    let h: [f64; GROUPS] = std::array::from_fn(|g| dead[g] / n[g].max(1e-300));
    let years: Vec<&ages::AgesYear> = b.sim.st.ages.years.iter().filter(|y| y.year > a.last_year()).collect();
    let run = |kids: &dyn Fn(&ages::AgesYear) -> f64| -> f64 {
        let mut c = all.clone();
        for y in &years {
            let women: f64 = c.each().filter(|r| births::MOTHERS.contains(&r.0)).map(|r| 0.5 * r.2).sum();
            let born = women * kids(y) / MOTHERS as f64;
            // a dearth kills, and sends two away for every three it kills (`people.dearth`, `emigration`)
            let hungry = y.dearth_k / 1000.0 * (1.0 + P.people.emigration / P.people.dearth);
            let mut next = c.aged(&c.deaths(&h), ages::Carried::default());
            next.born(born);
            c = next.times(1.0 - hungry);
        }
        c.people()
    };
    let hold = births::r0(&h);
    println!("from {:.0} in {}; the game has {:.0} in {}", all.people(), a.last_year(), years.last().expect("years").people, years.last().expect("years").year);
    println!("  the children a woman the history had:        {:.0}", run(&|y| y.children));
    println!("  every woman living as she grew up ({:.2}):    {:.0}", m.mean(m.rest), run(&|_| m.mean(m.rest)));
    println!("  what holds a people at these deaths ({hold:.2}):  {:.0}", run(&|_| hold));
    for school in [6.5, 7.3] {
        let kids = (1.0 - births::ramp(school)) * births::r0(&ages::hazards(&P.ages, P.people.y_still, P.people.y_still, 0.0, ages::NOTHING)) + births::ramp(school) * m.mean(m.low);
        println!("  women of {school} years of school ({kids:.2}):        {:.0}", run(&|_| kids));
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let arg = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
    let year = |name: &str, or: i64| arg(name).map_or(or, |s| s.parse().expect("a whole number"));
    let saves: Vec<&String> = args.iter().skip(1).take_while(|a| !a.starts_with("--")).collect();
    match args.first().map(String::as_str) {
        Some("decades") => decades(&open(saves[0]), year("--from", 1951), year("--every", 10)),
        Some("stand") => saves.iter().for_each(|p| stand(&open(p), p)),
        Some("living") => living(&open(saves[0]), year("--from", 1900), year("--every", 10)),
        Some("towns") => towns(&open(saves[0]), year("--from", 2000), year("--to", 2050)),
        Some("forward") => forward(&open(saves[0]), &open(saves[1])),
        _ => eprintln!("people_account decades SAVE [--from YEAR] [--every N] | stand SAVE [SAVE ...] | living SAVE [--from YEAR] [--every N] | towns SAVE [--from YEAR] [--to YEAR] | forward SAVE LATER"),
    }
}
