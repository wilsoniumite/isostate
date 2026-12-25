//! Which towns rise, and which fall? All of them with their people, what a wage buys, their
//! growth and their main trade. A click chooses one, and the mark beside it goes there.

use super::goods::{head, spare};
use super::timeline::change;
use super::{Ctx, pictured, tips};
use crate::act::{Act, Side};
use crate::figures;
use crate::held::{self, Rank};
use crate::parts::*;
use base::*;
use board::Thing;
use record::{At, Sight};
use std::collections::BTreeMap;
use ui::{El, Table, TableRow, TextLook};

pub(crate) struct TownRow {
    pub town: TownId,
    pub people: f64,
    pub real_wage: f64,
    pub was: Option<f64>,
    pub trade: Option<GoodId>,
}

/// What a town is known for: of all that is made there, the thing of which it makes most beyond what a town of its size would, if
/// it went about as the whole region does. By pounds alone it was clothes nearly everywhere: in winter more hours go into them than into
/// anything else, and in every town, for its own people. What falls off beside something else, like dung, is nobody's trade, and what cannot be
/// carried away, like a shave, makes no town known.
pub(crate) fn main_trade(s: &Sight, town: TownId) -> Option<GoodId> {
    let b = &s.board;
    if town.index() >= b.wares.rows() { return None; }
    let find = &s.facts.find;
    let value = |t: TownId, w: WareId| {
        let l = &b.wares[(t, w)];
        l.made.to_f64() * l.going.or(l.price).map_or(0.0, |p| p.to_f64())
    };
    let goods: Vec<(GoodId, WareId)> = find.good_ware.iter().map(|(g, w)| (g, *w)).filter(|(g, _)| s.facts.goods[*g].weight_t > 0.0 && find.made_by[*g].iter().any(|r| s.facts.recipes[*r].main() == *g)).collect();
    let here: Vec<f64> = goods.iter().map(|(_, w)| value(town, *w)).collect();
    let everywhere: Vec<f64> = goods.iter().map(|(_, w)| b.towns_alive().map(|(t, _)| value(t, *w)).sum()).collect();
    let part = here.iter().sum::<f64>() / everywhere.iter().sum::<f64>().max(1e-9);
    // Where there is one town alone it is what that makes most of.
    let alone = b.towns_alive().count() < 2;
    let beyond = |n: usize| if alone { here[n] } else { here[n] - everywhere[n] * part };
    (0..goods.len()).filter(|n| here[*n] > 0.0 && beyond(*n) > 0.0).max_by(|x, y| beyond(*x).total_cmp(&beyond(*y)).then(goods[*y].0.cmp(&goods[*x].0))).map(|n| goods[n].0)
}

fn rows(c: &Ctx) -> std::sync::Arc<Vec<TownRow>> {
    c.run.worked.towns.get(c.number, 0, || {
        let b = c.board();
        // One page of ten years ago holds all of them.
        let then = c.day() - 10 * calendar::DAYS_IN_YEAR;
        let was: BTreeMap<TownId, f64> = record::MeasureId::of("people")
            .filter(|_| c.record.first().is_some_and(|f| f <= then))
            .map(|m| c.record.everywhere(m, At::Region, then).into_iter().filter_map(|(at, v)| if let At::Town(t) = at { Some((t, f64::from(v))) } else { None }).collect())
            .unwrap_or_default();
        // A post is a market and no town: the map shows it, and it is not ranked with them.
        b.towns_alive()
            .filter(|(_, t)| t.is_town())
            .map(|(id, t)| TownRow {
                town: id,
                people: f64::from(t.people),
                real_wage: b.living.get(id).map_or(0.0, |l| f64::from(l.real_wage)),
                was: was.get(&id).copied(),
                trade: main_trade(c.sight, id),
            })
            .collect()
    })
}

pub(crate) fn page(c: &Ctx) -> El<Act> {
    let table = id("towns");
    let by = c.st.sorts.get(&table).copied().unwrap_or((1, true));
    let rows = rows(c);
    let mut names: Vec<(String, TownId)> = rows.iter().map(|r| (c.thing(Thing::Town(r.town)), r.town)).collect();
    names.sort();
    let place: BTreeMap<TownId, f64> = names.iter().enumerate().map(|(n, x)| (x.1, n as f64)).collect();
    let trades: BTreeMap<GoodId, f64> = {
        let mut all: Vec<(String, GoodId)> = rows.iter().filter_map(|r| r.trade).map(|g| (c.thing(Thing::Good(g)), g)).collect();
        all.sort();
        all.dedup();
        all.into_iter().enumerate().map(|(n, x)| (x.1, n as f64)).collect()
    };
    let ranked = rows
        .iter()
        .map(|r| {
            let n = match by.0 {
                0 => place[&r.town],
                2 => r.real_wage,
                3 => r.was.filter(|w| *w > 0.0).map_or(f64::NAN, |w| r.people / w),
                4 => r.trade.map_or(f64::NAN, |g| trades[&g]),
                _ => r.people,
            };
            Rank { key: c.board().towns[r.town].key, by: n, row: r }
        })
        .collect();
    let held = c.st.orders.arrange(table, 0, by, ranked);
    let heads = vec![
        head(c, "kind.town", 96.0, false, Some(Act::Sort(table, 0))),
        head(c, "term.people", 54.0, true, Some(Act::Sort(table, 1))),
        head(c, "term.real_wage", 62.0, true, Some(Act::Sort(table, 2))),
        spare(head(c, "goods.ten_years", 54.0, true, Some(Act::Sort(table, 3))), 4),
        spare(head(c, "town.trade", 114.0, false, Some(Act::Sort(table, 4))), 2),
        spare(head(c, "", 22.0, false, None), 1),
    ];
    let list = held
        .into_iter()
        .map(|(r, moved)| {
            let t = Thing::Town(r.town);
            TableRow {
                key: c.board().towns[r.town].key,
                cells: vec![
                    El::Term { text: c.thing(t), look: TextLook::Body, tip: tips::town(c, r.town), act: None },
                    term(c.num(r.people, Unit::Count), TextLook::Number, tip("term.people").title(Arg::Town(r.town)).figure(c.figure(figures::PEOPLE, At::Town(r.town)))),
                    term(c.num(r.real_wage, Unit::Ratio), TextLook::Small, tip("term.real_wage").title(Arg::Town(r.town)).figure(c.figure(figures::REAL_WAGE, At::Town(r.town)))),
                    change(c, Some(r.people), r.was),
                    r.trade.map_or(El::Nothing, |g| pictured::filled(c, Thing::Good(g), 17.0, El::Term { text: c.thing(Thing::Good(g)), look: TextLook::Small, tip: tips::good(c, g), act: Some(Act::ChooseGood(g)) })),
                    mark(c.icon("goto"), 14.0, Act::GoTo(t), tip("card.go")),
                ],
                act: Some(Act::Choose(t)),
                grey: false,
                moved,
                chosen: c.run.choice.place == Some(t),
            }
        })
        .collect();
    let b = c.board();
    let people: f64 = rows.iter().map(|r| r.people).sum();
    let country: f64 = b.groups.rows().iter().filter(|g| g.gone.is_none()).map(|g| f64::from(g.women + g.men + g.children)).sum();
    // One that is yet to come has gone on the day it begins, as an earlier day is told.
    let gone = b.towns.rows().iter().filter(|t| t.gone.is_some_and(|g| g > t.founded)).count();
    column(8.0, vec![
        row(8.0, vec![fill(heading(c.w("page.towns"))), tipped(c.w("chronicle"), Act::Show(Side::Chronicle), tip("chronicle"))]),
        row(12.0, vec![
            small(c.say(&Said::new("all_towns.so_many").with(Arg::Number(rows.len() as f64, Unit::Count)))),
            term(c.say(&Said::new("all_towns.in_towns").with(Arg::Number(people / country.max(people).max(1.0), Unit::Share))), TextLook::Small, tip("all_towns.in_towns").part("term.people", country, Unit::Count)),
            if gone > 0 { small(c.say(&Said::new("all_towns.gone").with(Arg::Number(gone as f64, Unit::Count)))) } else { El::Nothing },
        ]),
        moved(c),
        fill(El::Table(Table { id: held::name(table, 0, by), heads, rows: list, row_high: 24.0 })),
        // The country has a name as well.
        super::editing::tools(c, Thing::Region),
    ])
}

/// How many came, left, were born and died in the last year.
fn moved(c: &Ctx) -> El<Act> {
    let mut n = [0.0f64; board::TURNS];
    for l in c.board().living.rows() {
        for (n, v) in n.iter_mut().zip(l.in_a_year) { *n += f64::from(v); }
    }
    let one = |word: &'static str, v: f64| term(format!("{} {}", c.w(word), c.st.words.short(v, Unit::Count)), TextLook::Small, tip(word));
    let mut kids = vec![one("all_towns.born", n[0]), one("all_towns.died", n[1]), one("all_towns.moved", n[2])];
    if n[4] > 0.5 { kids.push(one("all_towns.from_sea", n[4])); }
    if n[5] > 0.5 { kids.push(one("all_towns.to_sea", n[5])); }
    if n[6] > 0.5 { kids.push(one("all_towns.back", n[6])); }
    if n[7] > 0.5 { kids.push(one("all_towns.by_road", n[7])); }
    row(12.0, kids)
}
