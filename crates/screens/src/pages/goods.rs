//! What is made, and out of what? The ranking of goods, which does here what the
//! production page does in Factorio, and the families they can be opened by.
//!
//! With a town chosen the ranking is that town's. Amounts are by the year, as everywhere.

use super::timeline::{Wanted, change, graph};
use super::{Ctx, pictured, tips};
use crate::act::{Act, Side};
use crate::figures;
use crate::held::{self, Rank};
use crate::inks;
use crate::parts::*;
use base::*;
use board::Thing;
use record::{At, Figure};
use std::collections::BTreeMap;
use ui::{El, Head, Table, TableRow, TextLook};

/// The board counts by the month.
pub(crate) const MONTHS: f64 = 12.0;

/// A good in the region or in one town, as the last month left it.
#[derive(Clone, Debug)]
pub(crate) struct GoodRow {
    pub good: GoodId,
    pub made: f64,
    pub used: f64,
    /// Used up again within the walls where it was made, such as coke in an ironworks.
    pub inside: f64,
    pub price: Option<f64>,
    pub was: Option<f64>,
    /// Pounds a year, and tonnes a year, of what is made.
    pub value: f64,
    pub weight: f64,
    /// Share of what people wanted and could not get.
    pub want: f64,
    pub grown: Option<f64>,
    /// How far it has strayed from its own trend: the change of the last year, less a tenth
    /// of the change of ten.
    pub strayed: Option<f64>,
}

/// What the rows can be sorted by. The heads of the table name the first few.
const BY: [(&str, &str); 6] = [
    ("goods.by.name", "goods.good"),
    ("goods.by.value", "goods.made_used"),
    ("goods.by.weight", ""),
    ("goods.by.growth", ""),
    ("goods.by.want", "goods.want"),
    ("goods.by.strayed", ""),
];

/// One measure of every good so many years ago, read from a single page of the record.
fn everywhere(c: &Ctx, names: &[&str], town: Option<TownId>, years: i32) -> BTreeMap<WareId, f64> {
    let day = c.day() - years * calendar::DAYS_IN_YEAR;
    if c.record.first().is_none_or(|f| f > day) { return BTreeMap::new(); }
    let Some(measure) = names.iter().find_map(|n| record::MeasureId::of(n)) else { return BTreeMap::new() };
    let of = town.map_or(At::Region, At::Town);
    let ware = |at: At| match at { At::Ware(w) | At::TownWare(_, w) => Some(w), _ => None };
    c.record.everywhere(measure, of, day).into_iter().filter_map(|(at, v)| Some((ware(at)?, f64::from(v)))).collect()
}

pub(crate) fn rows(c: &Ctx, town: Option<TownId>) -> std::sync::Arc<Vec<GoodRow>> {
    let of = town.map_or(0, |t| u64::from(t.0) + 1);
    c.run.worked.goods.get(c.number, of, || work_out(c, town))
}

fn work_out(c: &Ctx, town: Option<TownId>) -> Vec<GoodRow> {
    let (b, f) = (c.board(), c.facts());
    let towns: Vec<TownId> = match town { Some(t) => vec![t], None => b.towns_alive().map(|t| t.0).collect() };
    let inside = inside_walls(c, town);
    let (price_10, made_10) = (everywhere(c, figures::PRICE, town, 10), everywhere(c, figures::MADE, town, 10));
    let made_1 = everywhere(c, figures::MADE, town, 1);
    let mut out = Vec::new();
    for (good, g) in f.goods.iter() {
        let Some(ware) = f.find.good_ware.get(good).copied() else { continue };
        let (mut made, mut used, mut sold, mut coin, mut short) = (0.0, 0.0, 0.0, 0.0, 0.0);
        let mut quoted = Vec::new();
        for t in &towns {
            if t.index() >= b.wares.rows() { continue; }
            let w = &b.wares[(*t, ware)];
            made += w.made.to_f64();
            used += w.used.to_f64();
            short += w.lacking_here().to_f64();
            // What is on sale and has not been sold yet has a price as well: the lowest asked.
            if let Some(p) = w.price.or(w.next) {
                let n = w.sold.to_f64();
                sold += n;
                coin += p.to_f64() * n;
                quoted.push(p.to_f64());
            }
        }
        // The mean of what was paid; where nothing changed hands, of what is asked.
        let price = if sold > 0.0 { Some(coin / sold) } else if quoted.is_empty() { None } else { Some(quoted.iter().sum::<f64>() / quoted.len() as f64) };
        let was = price_10.get(&ware).copied();
        // What nobody has ever made or sold here is no row. What was once made stays one.
        if made <= 0.0 && used <= 0.0 && price.is_none() && was.is_none() && !made_10.contains_key(&ware) && !once(c, good, town) { continue; }
        let made = made * MONTHS;
        let grown = made_10.get(&ware).filter(|w| **w > 0.0).map(|w| made / w - 1.0);
        let last = made_1.get(&ware).filter(|w| **w > 0.0).map(|w| made / w - 1.0);
        out.push(GoodRow {
            good,
            made,
            used: used * MONTHS,
            inside: inside.get(&good).copied().unwrap_or(0.0) * MONTHS,
            price,
            was,
            value: made * price.unwrap_or(0.0),
            weight: made * g.weight_t,
            want: if short + sold > 0.0 { short / (short + sold) } else { 0.0 },
            grown,
            strayed: last.zip(grown).map(|(l, g)| l - g / 10.0),
        });
    }
    out
}

/// Was it ever made here? The record tells the first of each good.
fn once(c: &Ctx, good: GoodId, town: Option<TownId>) -> bool {
    town.is_none() && c.run.great.iter().any(|i| i.what == board::What::GoodFirst && i.to == Some(Thing::Good(good)))
}

/// A works with two ways of making under one roof feeds one with the other.
fn inside_walls(c: &Ctx, town: Option<TownId>) -> BTreeMap<GoodId, f64> {
    let f = c.facts();
    let mut out: BTreeMap<GoodId, f64> = BTreeMap::new();
    for w in c.board().works.rows().iter().filter(|w| w.makes.len() > 1 && town.is_none_or(|t| w.town == t)) {
        let mut made: BTreeMap<GoodId, f64> = BTreeMap::new();
        for o in &w.makes { if let Some(r) = f.recipes.get(o.recipe) { *made.entry(r.main()).or_default() += f64::from(o.a_month); } }
        for o in &w.makes {
            let Some(r) = f.recipes.get(o.recipe) else { continue };
            let runs = f64::from(o.a_month) / r.makes[0].1.max(1e-9);
            for (g, n) in &r.takes {
                if let Some(m) = made.get_mut(g) {
                    let eaten = (runs * n).min(*m);
                    *m -= eaten;
                    *out.entry(*g).or_default() += eaten;
                }
            }
        }
    }
    out
}

// ---------------------------------------------------------------- the page

pub(crate) fn page(c: &Ctx) -> El<Act> {
    let town = c.town();
    let rows = rows(c, town);
    let table = id("goods");
    let by = c.st.sorts.get(&table).copied().unwrap_or((1, true));
    let family = c.st.put("goods.family");
    let shown: Vec<&GoodRow> = rows.iter().filter(|r| family.is_empty() || c.facts().goods[r.good].family == family).collect();

    let head = match town { Some(t) => c.say(&Said::new("goods.of_town").with(Arg::Town(t))), None => c.w("goods.of_region") };
    let sorts = BY.iter().enumerate().map(|(n, b)| (c.w(b.0), Act::Sort(table, n), by.0 == n)).collect();
    let families = std::iter::once(String::new())
        .chain(families(c))
        .map(|f| (if f.is_empty() { c.w("family.all") } else { c.names.key("family", &f) }, Act::Put("goods.family".to_string(), f.clone()), family == f))
        .collect();
    // The list is what the page is for. Where there is little height, as under large letters or
    // over an open graph, the lines above it go first.
    let high = c.st.room(c.run.graph_out).panel.h / c.st.settings.text.max(1.0);
    column(8.0, vec![
        row(8.0, vec![fill(heading(head)), tipped(c.w("matter.page"), Act::Show(Side::Matter(None)), tip("matter.page")), tipped(c.w("making"), Act::Show(Side::Making(town)), tip("making"))]),
        if high > 440.0 { largest(c, &rows, town) } else { El::Nothing },
        // Both hang in lists: side by side they would take the room of six rows.
        row(6.0, {
            // Large letters leave room for the lists alone.
            let named = |word: &'static str| if c.st.settings.text > 1.3 { El::Nothing } else { term(c.w(word), TextLook::Faint, tip(word)) };
            vec![named("goods.family"), hanging("goods.families", families), spring(), named("goods.sort"), hanging("goods.sort", sorts)]
        }),
        fill(list(c, shown, town, table, by, family)),
    ])
}

fn families(c: &Ctx) -> Vec<String> {
    let mut all: Vec<String> = c.facts().goods.rows().iter().map(|g| g.family.clone()).collect();
    all.sort();
    all.dedup();
    all
}

/// The largest goods as lines over ten years, fifty, or all.
fn largest(c: &Ctx, rows: &[GoodRow], town: Option<TownId>) -> El<Act> {
    let mut top: Vec<&GoodRow> = rows.iter().collect();
    top.sort_by(|a, b| b.value.total_cmp(&a.value).then(a.good.cmp(&b.good)));
    top.truncate(5);
    let own = inks::apart(&top.iter().map(|r| c.facts().goods[r.good].key).collect::<Vec<_>>());
    let wanted: Vec<Wanted> = top
        .iter()
        .zip(own)
        .filter_map(|(r, ink)| {
            let figure: Figure = figures::figure(&["made_value"], c.good_at(r.good, town))?;
            Some(Wanted { name: c.thing(Thing::Good(r.good)), figure, ink, behind: false })
        })
        .collect();
    if wanted.is_empty() { return El::Nothing; }
    let spans = [(Some(10), "span.10"), (Some(50), "span.50"), (None, "span.all")];
    column(2.0, vec![
        row(6.0, vec![fill(term(c.w("goods.largest"), TextLook::Faint, tip("goods.largest"))), choices("goods.span", spans.iter().map(|s| (c.w(s.1), Act::Span(s.0), c.run.span == s.0)).collect())]),
        El::Graph { graph: graph(c, wanted, c.run.span, c.run.by_ratio), high: 120.0, pick: Some(|d| Act::ChooseDay(Some(d))) },
    ])
}

fn list(c: &Ctx, rows: Vec<&GoodRow>, town: Option<TownId>, table: u64, by: (usize, bool), family: &str) -> El<Act> {
    let f = c.facts();
    let starred = |g: GoodId| c.st.kept.stars.contains(&f.goods[g].name);
    // Names have to be sorted as they are read, and a row is sorted by a number.
    let mut names: Vec<(String, GoodId)> = rows.iter().map(|r| (c.thing(Thing::Good(r.good)), r.good)).collect();
    names.sort();
    let place: BTreeMap<GoodId, f64> = names.iter().enumerate().map(|(n, x)| (x.1, n as f64)).collect();
    let largest = rows.iter().map(|r| r.made.max(r.used) * r.price.unwrap_or(0.0)).fold(1.0, f64::max);
    let ranked: Vec<Rank<&GoodRow>> = rows
        .into_iter()
        .map(|r| {
            let n = match by.0 {
                0 => place[&r.good],
                2 => r.weight,
                3 => r.grown.unwrap_or(f64::NAN),
                4 => r.want,
                5 => r.strayed.map_or(f64::NAN, f64::abs),
                _ => r.value,
            };
            // A star keeps a good at the top, whichever way the table is turned.
            let n = if starred(r.good) { if by.1 { 1.0e18 } else { -1.0e18 } } else { n };
            Rank { key: f.goods[r.good].key, by: n, row: r }
        })
        .collect();
    let of = key_of(family).and(town.map_or(0, |t| u64::from(t.0) + 1)).and(c.st.kept.stars.len() as u64).0;
    let rows = c.st.orders.arrange(table, of, by, ranked);
    let heads = vec![
        spare(head(c, "", 22.0, false, None), 4),
        head(c, "goods.good", 126.0, false, Some(Act::Sort(table, 0))),
        spare(head(c, "goods.made_used", 76.0, false, Some(Act::Sort(table, 1))), 2),
        head(c, "term.price", 78.0, true, None),
        spare(head(c, "goods.ten_years", 53.0, true, None), 3),
        head(c, "term.want", 48.0, true, Some(Act::Sort(table, 4))),
    ];
    let rows = rows
        .into_iter()
        .map(|(r, moved)| {
            let g = &f.goods[r.good];
            let gone = r.made <= 0.0;
            let price = r.price.unwrap_or(0.0);
            let (much, each) = (c.unit_of(figures::MADE, r.good), c.unit_of(figures::PRICE, r.good));
            let bars = tip("goods.made_used")
                .title(Arg::Good(r.good))
                .figure(c.good_figure(figures::MADE, r.good, town))
                .part("term.made", r.made, much)
                .part("term.used", r.used, much)
                .part("goods.inside", r.inside, much)
                .part("term.value", r.value, Unit::PoundsAYear)
                .part("term.weight", r.weight, Unit::TonnesAYear);
            TableRow {
                key: g.key,
                cells: vec![
                    El::Icon { icon: c.icon(if starred(r.good) { "star" } else { "star.off" }), size: 14.0, tip: Some(tip("goods.star")), act: Some(Act::Star(r.good)) },
                    pictured::filled(c, Thing::Good(r.good), 24.0, El::Term { text: c.thing(Thing::Good(r.good)), look: if gone { TextLook::Faint } else { TextLook::Body }, tip: tips::good(c, r.good), act: None }),
                    column(0.0, vec![
                        El::Pair { a: (r.made * price / largest).powf(0.4) as f32, b: (r.used * price / largest).powf(0.4) as f32, hatched: if r.made > 0.0 { (r.inside / r.made) as f32 } else { 0.0 } },
                        term(if gone { c.w("goods.not_made") } else { c.names.amount(r.good, r.made) }, TextLook::Faint, bars),
                    ]),
                    term(r.price.map_or_else(|| "–".to_string(), |p| c.st.words.short(p, each)), TextLook::Number, tip("term.price").title(Arg::Good(r.good)).figure(c.good_figure(figures::PRICE, r.good, town))),
                    change(c, r.price, r.was),
                    if r.want > 0.005 { term(c.num(r.want, Unit::Share), if r.want > 0.1 { TextLook::Bad } else { TextLook::Small }, tip("term.want").title(Arg::Good(r.good)).figure(c.good_figure(figures::WANT, r.good, town))) } else { faint("") },
                ],
                act: Some(Act::ChooseGood(r.good)),
                grey: gone,
                moved,
                chosen: c.run.choice.good == Some(r.good),
            }
        })
        .collect();
    El::Table(Table { id: held::name(table, of, by), heads, rows, row_high: 34.0 })
}

pub(crate) fn head(c: &Ctx, word: &'static str, wide: f32, right: bool, sort: Option<Act>) -> Head<Act> {
    Head { text: c.w(word), wide, right, sort, tip: (!word.is_empty()).then(|| tip(word)), spare: 0 }
}
/// The same for a column that may go where large letters leave no room, the highest first.
pub(crate) fn spare(h: Head<Act>, spare: u8) -> Head<Act> { Head { spare, ..h } }
