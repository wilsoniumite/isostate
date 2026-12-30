//! Which works are the great ones, and by what? By what they earn and keep of it, by the tonnes that go in and out at their
//! gates, by the ground they stand on, and by how much of all that is made of a good comes from them.

use super::Ctx;
use super::goods::{MONTHS, head, spare};
use crate::act::Act;
use crate::held::{self, Rank};
use crate::parts::*;
use base::*;
use board::{Thing, WorksState};
use facts::raw::Travels;
use std::collections::BTreeMap;
use ui::{El, Table, TableRow, TextLook};

/// A works that stands by itself, and what it is measured by. The small ones that are counted together are left out: they are no works that one could go and look at.
pub(crate) struct WorksRow {
    id: WorksId,
    key: Key,
    town: TownId,
    /// What brings in most of its coin.
    main: Option<GoodId>,
    earns: f64,
    /// Pounds that what it made in the last year fetched in its town, and what it earned as a part of that.
    makes: f64,
    margin: f64,
    /// Tonnes a year in at the gate, burnt for heat among them, and out of it.
    comes: f64,
    burns: f64,
    goes: f64,
    ha: f64,
    /// Of which good it makes the largest part of all that is made in the region, and what part. Only of goods that matter ([`MATTERS`]).
    first_in: Option<(GoodId, f64)>,
}

/// A good matters to a country if so much of the worth of all that is made there is of it. In a country of 1920 with a million people, the sixty works with the largest part in any good were nearly all alone in
/// some small trade, film or pewter or vacuum cleaners, and the great lorry works stood far below them.
const MATTERS: f64 = 0.001;
/// The smallest hundreds say nothing and cost time.
const SHOWN: usize = 300;

/// Is it brought on wheels, on a back or in a boat? What comes by pipe or wire never sees the gate.
fn hauled(c: &Ctx, good: GoodId) -> f64 {
    let g = &c.facts().goods[good];
    if matches!(g.travels, Travels::Pipe | Travels::Wire | Travels::Signal) { 0.0 } else { g.weight_t }
}

/// What a good went for in a town, and else what it usually costs there.
fn price(c: &Ctx, town: TownId, good: GoodId) -> Option<f64> {
    let b = c.board();
    let ware = *c.facts().find.good_ware.get(good)?;
    if town.index() >= b.wares.rows() { return None; }
    let l = &b.wares[(town, ware)];
    l.went_for().or(l.slow).map(|p| p.to_f64())
}

/// The fuel that gives heat cheapest in a town, of those that a way of making can burn, and how much of it so much heat takes.
fn fired(c: &Ctx, town: TownId, r: &facts::Recipe, mj: f64) -> Option<(GoodId, f64)> {
    let f = c.facts();
    let hot = |g: GoodId| f.goods[g].burns.filter(|x| x.mj > 0.0 && (!r.fuels.is_empty() || x.reaches_c >= r.heat_c));
    let all: Vec<GoodId> = if r.fuels.is_empty() { f.goods.ids().collect() } else { r.fuels.clone() };
    let best = all.into_iter().filter_map(|g| Some((price(c, town, g)? / hot(g)?.mj, g))).min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)))?.1;
    Some((best, mj / hot(best)?.mj))
}

pub(crate) fn work_out(c: &Ctx) -> Vec<WorksRow> {
    let (b, f) = (c.board(), c.facts());
    let goods = super::goods::rows(c, None);
    let fetched = |r: &super::goods::GoodRow| r.made * r.price.unwrap_or(0.0);
    let matters = goods.iter().map(fetched).sum::<f64>() * MATTERS;
    let made: BTreeMap<GoodId, f64> = goods.iter().filter(|r| r.made > 0.0 && fetched(r) >= matters).map(|r| (r.good, r.made)).collect();
    // What it has made in the last year, at the prices of each month: that is what its profit of that year came out of.
    let of_year = super::goods::by_works(c, "works_makes");
    b.works
        .iter()
        .filter(|(_, w)| w.how_many <= 1 && matches!(w.state, WorksState::Running | WorksState::Slack | WorksState::Cold))
        .map(|(id, w)| {
            let (mut gives, mut takes): (BTreeMap<GoodId, f64>, BTreeMap<GoodId, f64>) = Default::default();
            let mut burns = 0.0;
            for o in &w.makes {
                let Some(r) = f.recipes.get(o.recipe).filter(|r| !r.makes.is_empty()) else { continue };
                let runs = f64::from(o.a_month) * MONTHS / r.makes[0].1.max(1e-9);
                for (g, n) in &r.makes { *gives.entry(*g).or_default() += runs * n; }
                for (g, n) in &r.takes { *takes.entry(*g).or_default() += runs * n; }
                if r.heat_mj > 0.0 && let Some((g, n)) = fired(c, w.town, r, runs * r.heat_mj) {
                    burns += n * hauled(c, g);
                    *takes.entry(g).or_default() += n;
                }
            }
            // What it makes for its own next step goes from one hall to the other, and not through the gate.
            let within = |g: &GoodId| gives.get(g).copied().unwrap_or(0.0).min(takes.get(g).copied().unwrap_or(0.0));
            let through = |list: &BTreeMap<GoodId, f64>| list.iter().map(|(g, n)| (n - within(g)) * hauled(c, *g)).sum::<f64>();
            let fetches = |g: GoodId, n: f64| price(c, w.town, g).map_or(0.0, |p| p * n);
            let sold: Vec<(GoodId, f64, f64)> = gives.iter().map(|(g, n)| (*g, n - within(g), fetches(*g, n - within(g)))).collect();
            // The record counts each step under one roof, and here only what leaves it is meant.
            let all = gives.iter().map(|(g, n)| fetches(*g, *n)).sum::<f64>();
            let leaves = if all > 0.0 { sold.iter().map(|s| s.2).sum::<f64>() / all } else { 1.0 };
            let makes = of_year.get(&id).copied().unwrap_or(0.0) * leaves;
            let earns = f64::from(w.earns);
            // One that has not run for a year yet has earned for a few months only.
            let year = c.day() - w.since >= calendar::DAYS_IN_YEAR;
            // What is made fades and never comes to nothing, and one that sells off what it made long ago keeps more than it makes: neither has a margin.
            let sells = makes >= 1.0 && earns <= makes;
            WorksRow {
                id,
                key: w.key,
                town: w.town,
                main: sold.iter().max_by(|a, b| a.2.total_cmp(&b.2).then(b.0.cmp(&a.0))).map(|s| s.0),
                earns,
                makes,
                margin: if year && sells { earns / makes } else { f64::NAN },
                comes: through(&takes),
                burns,
                goes: through(&gives),
                ha: w.site.and_then(|s| c.sight.land.sites.get(s)).map_or(0.0, |s| s.edge.area_m2() / 10_000.0),
                first_in: gives.iter().filter_map(|(g, n)| Some((*g, n / made.get(g)?.max(*n)))).max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0))),
            }
        })
        .collect()
}

pub(crate) fn page(c: &Ctx) -> El<Act> {
    let table = id("great_works");
    let by = c.st.sorts.get(&table).copied().unwrap_or((1, true));
    let town = c.town();
    let all = c.run.worked.works.get(c.number, 0, || work_out(c));
    let ranked: Vec<Rank<_>> = all
        .iter()
        .filter(|w| town.is_none_or(|t| w.town == t))
        .map(|w| {
            let v = match by.0 {
                0 => f64::from(c.board().works[w.id].since.0),
                2 => w.margin,
                3 => w.comes + w.goes,
                4 => w.ha,
                5 => w.first_in.map_or(0.0, |s| s.1),
                _ => w.earns,
            };
            Rank { key: w.key, by: v, row: w }
        })
        .collect();
    let of = town.map_or(0, |t| u64::from(t.0) + 1);
    let mut rows = c.st.orders.arrange(table, of, by, ranked);
    rows.truncate(SHOWN);
    let heads = vec![
        head(c, "kind.works", 148.0, false, Some(Act::Sort(table, 0))),
        head(c, "term.earns", 62.0, true, Some(Act::Sort(table, 1))),
        head(c, "term.margin", 54.0, true, Some(Act::Sort(table, 2))),
        spare(head(c, "great.hauled", 60.0, true, Some(Act::Sort(table, 3))), 1),
        spare(head(c, "great.ground", 54.0, true, Some(Act::Sort(table, 4))), 2),
        head(c, "great.share", 54.0, true, Some(Act::Sort(table, 5))),
    ];
    let rows = rows
        .into_iter()
        .map(|(w, moved)| {
            let thing = Thing::Works(w.id);
            let good = |g: GoodId| c.thing(Thing::Good(g));
            // By its share it is told of the good that it is first in, and else of what brings in its coin.
            let told = if by.0 == 5 { w.first_in.map(|s| s.0) } else { None }.or(w.main);
            let under = told.map(good).into_iter().chain(town.is_none().then(|| c.thing(Thing::Town(w.town)))).collect::<Vec<_>>().join(", ");
            let tonnes = tip("great.hauled").part("great.comes", w.comes - w.burns, Unit::TonnesAYear).part("great.burns", w.burns, Unit::TonnesAYear).part("great.goes", w.goes, Unit::TonnesAYear);
            let share = w.first_in.map_or_else(|| tip("great.share"), |(g, _)| tip("great.share").title(Arg::Good(g)));
            let look = |n: f64| if n < 0.0 { TextLook::Bad } else { TextLook::Small };
            TableRow {
                key: w.key,
                cells: vec![
                    column(0.0, vec![body(c.thing(thing)), faint(under)]),
                    El::Text { text: c.st.words.short(w.earns, Unit::Pounds), look: look(w.earns) },
                    term(if w.margin.is_finite() { c.num(w.margin, Unit::Share) } else { "–".to_string() }, look(w.margin), tip("great.margin").part("term.earns", w.earns, Unit::PoundsAYear).part("great.makes", w.makes, Unit::PoundsAYear)),
                    term(c.st.words.short(w.comes + w.goes, Unit::Tonnes), TextLook::Small, tonnes),
                    small(if w.ha > 0.0 { c.num((w.ha.max(0.01) * 100.0).round() / 100.0, Unit::Hectares) } else { "–".to_string() }),
                    term(w.first_in.map_or_else(|| "–".to_string(), |s| c.num(s.1, Unit::Share)), TextLook::Small, share),
                ],
                act: Some(Act::Choose(thing)),
                grey: false,
                moved,
                chosen: c.run.side == Some(crate::act::Side::Thing(thing)),
            }
        })
        .collect();
    El::Table(Table { id: held::name(table, of, by), heads, rows, row_high: 37.0 })
}
