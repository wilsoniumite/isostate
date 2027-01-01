//! What is made, and out of what? The ranking of goods, which does here what the
//! production page does in Factorio, and the families they can be opened by.
//!
//! With a town chosen the ranking is that town's. Amounts are those of the last twelve months: corn is reaped in one
//! of them and eaten in all, and by the month every harvest good would be short for eleven months and drown the
//! graph in the twelfth.

use super::editing::{change, result};
use super::timeline::{Wanted, graph_times};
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
use views::Count;
use ui::{El, Head, Table, TableRow, TextLook};

/// The board counts by the month.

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
    /// All that was wanted: what was used, and what was asked for and not to be had.
    pub demand: f64,
    pub unmet: f64,
    /// What one usually costs, in the pounds of the first year. Goods are ranked by this and never by the price of the
    /// day, so that one that has gone mad does not stand above all others.
    pub usual: f64,
    /// By that, pounds a year of what is made; and tonnes a year of it.
    pub value: f64,
    pub weight: f64,
    pub grown: Option<f64>,
    /// How far it has strayed from its own trend: the change of the last year, less a tenth
    /// of the change of ten.
    pub strayed: Option<f64>,
}

/// What the rows can be sorted by, by the number of the column. The heads of the table name the first few.
const BY: [&str; 8] = ["goods.by.name", "term.supply", "term.demand", "term.balance", "term.price", "goods.by.weight", "goods.by.growth", "goods.by.strayed"];
/// Supply less demand. Whoever clicks its head looks for what is lacking.
pub(crate) const BALANCE: usize = 3;

/// What supply, demand and balance are counted in, on this page and in its graph.
const COUNTS: [(Count, &str, &str); 3] = [(Count::Usual, "", "count.amount"), (Count::Tonnes, "tonnes", "count.tonnes"), (Count::Pounds, "pounds", "count.pounds")];
pub(crate) fn counted(c: &Ctx) -> Count { COUNTS.iter().find(|x| x.1 == c.st.put("goods.count")).map_or(Count::Usual, |x| x.0) }

/// The three buttons for it. Chosen here it holds on the card of every good, and the other way round.
pub(crate) fn count_by(c: &Ctx) -> Vec<(String, Act, bool)> {
    COUNTS.iter().map(|(n, key, w)| (c.w(w), Act::Put("goods.count".to_string(), key.to_string()), counted(c) == *n)).collect()
}
/// In what an amount is written then, where `own` is the measure of the good itself. [`GoodRow::each`] says how many of that one measure is.
pub(crate) fn unit_of(count: Count, own: Unit) -> Unit { match count { Count::Usual => own.written().1, Count::Tonnes => Unit::Tonnes, Count::Pounds => Unit::Pounds } }

impl GoodRow {
    /// Supply less demand. The record is right to a thousandth part, so what two of its figures differ by less is nothing: silver that was all used stood there with a balance of a few grams.
    pub(crate) fn over(&self) -> f64 {
        const RIGHT_TO: f64 = 0.001;
        let over = self.made - self.demand;
        if over.abs() < RIGHT_TO * self.made.max(self.demand) { 0.0 } else { over }
    }
    /// By what an amount of it is to be multiplied: tonnes in one, or the pounds that one costs today. Nothing where it has neither: a kilowatt hour weighs nothing.
    pub(crate) fn each(&self, c: &Ctx, count: Count) -> Option<f64> {
        match count {
            Count::Usual => Some(c.written(self.good)),
            Count::Tonnes => Some(c.facts().goods[self.good].weight_t).filter(|t| *t > 0.0),
            Count::Pounds => self.price,
        }
    }
    /// The same for ranking it among the others. Amounts of unlike things cannot be held against one another, so there it is what one usually costs.
    fn ranks(&self, c: &Ctx, count: Count) -> f64 { if count == Count::Usual { self.usual } else { self.each(c, count).unwrap_or(f64::NAN) } }
}

/// One measure of every good so many years ago, read from a single page of the record.
fn everywhere(c: &Ctx, names: &[&str], town: Option<TownId>, years: i32) -> BTreeMap<WareId, f64> {
    let day = c.day() - years * calendar::DAYS_IN_YEAR;
    if c.record.first().is_none_or(|f| f > day) { return BTreeMap::new(); }
    on_day(c, names, town, day)
}
fn on_day(c: &Ctx, names: &[&str], town: Option<TownId>, day: Day) -> BTreeMap<WareId, f64> {
    let Some(measure) = names.iter().find_map(|n| record::MeasureId::of(n)) else { return BTreeMap::new() };
    let of = town.map_or(At::Region, At::Town);
    let ware = |at: At| match at { At::Ware(w) | At::TownWare(_, w) => Some(w), _ => None };
    c.record.everywhere(measure, of, day).into_iter().filter_map(|(at, v)| Some((ware(at)?, f64::from(v)))).collect()
}

/// The mean of the last twelve months that were over so many years ago, by the year. Of the first year, that of the months there are.
fn of_a_year(c: &Ctx, names: &[&str], town: Option<TownId>, years: i32) -> BTreeMap<WareId, f64> { over_months(c, years, |day| on_day(c, names, town, day)) }

/// The same of one good, in every town.
pub(crate) fn by_town(c: &Ctx, names: &[&str], ware: WareId) -> BTreeMap<TownId, f64> {
    let Some(measure) = names.iter().find_map(|n| record::MeasureId::of(n)) else { return BTreeMap::new() };
    over_months(c, 0, |day| c.record.everywhere(measure, At::Ware(ware), day).into_iter().filter_map(|(at, v)| if let At::TownWare(t, _) = at { Some((t, f64::from(v))) } else { None }).collect())
}

/// What a measure of the works has been for each of them, in the mean of the last twelve months.
pub(crate) fn by_works(c: &Ctx, name: &str) -> BTreeMap<WorksId, f64> {
    let Some(measure) = record::MeasureId::of(name) else { return BTreeMap::new() };
    over_months(c, 0, |day| c.record.everywhere(measure, At::Region, day).into_iter().filter_map(|(at, v)| if let At::Works(w) = at { Some((w, f64::from(v))) } else { None }).collect())
}

fn over_months<K: Ord + Copy>(c: &Ctx, years: i32, of: impl Fn(Day) -> BTreeMap<K, f64>) -> BTreeMap<K, f64> {
    let Some(first) = c.record.first() else { return BTreeMap::new() };
    let last = c.day().date();
    // The middle of a month, from which a twelfth of a year always leads into the month before.
    let last = Day::of(last.year - years, last.month, 15);
    let mut all: BTreeMap<K, f64> = BTreeMap::new();
    let mut months = 0;
    // The month at hand counts when it is over. In its first week it would stand for a whole one, and the harvest of that month a year ago
    // would be gone. Only where there is no month before it, it has to do.
    let at_hand = c.record.told_on(c.day()).is_some_and(|d| !d.is_month_end() || d.month_count() < c.day().month_count());
    let from = i32::from(at_hand && first.month_count() < c.day().month_count());
    for n in from..from + 12 {
        let day = last - n * calendar::DAYS_IN_YEAR / 12;
        if day.month_count() < first.month_count() { break; }
        months += 1;
        for (k, v) in of(day) { *all.entry(k).or_default() += v; }
    }
    for v in all.values_mut() { *v /= f64::from(months.max(1)); }
    all
}

pub(crate) fn rows(c: &Ctx, town: Option<TownId>) -> std::sync::Arc<Vec<GoodRow>> {
    let of = town.map_or(0, |t| u64::from(t.0) + 1);
    c.run.worked.goods.get(c.number, of, || work_out(c, town))
}

fn work_out(c: &Ctx, town: Option<TownId>) -> Vec<GoodRow> {
    let (b, f) = (c.board(), c.facts());
    let towns: Vec<TownId> = match town { Some(t) => vec![t], None => b.towns_alive().map(|t| t.0).collect() };
    let inside = inside_walls(c, town);
    let price_10 = everywhere(c, figures::PRICE, town, 10);
    let [made, used, demand, unmet] = [figures::MADE, figures::USED, figures::DEMAND, &["unmet"]].map(|m| of_a_year(c, m, town, 0));
    let (made_1, made_10) = (of_a_year(c, figures::MADE, town, 1), of_a_year(c, figures::MADE, town, 10));
    let steady = steady(c);
    let level = c.record.level_on(c.day());
    let mut out = Vec::new();
    for (good, g) in f.goods.iter() {
        let Some(ware) = f.find.good_ware.get(good).copied() else { continue };
        let (mut sold, mut coin) = (0.0, 0.0);
        let mut quoted = Vec::new();
        for t in &towns {
            if t.index() >= b.wares.rows() { continue; }
            let w = &b.wares[(*t, ware)];
            // What is on sale and has not been sold yet has a price as well: the lowest asked.
            if let Some(p) = w.went_for().or(w.next) {
                let n = w.sold.to_f64().0;
                sold += n;
                coin += p.to_f64() * n;
                quoted.push(p.to_f64());
            }
        }
        // The mean of what was paid; where nothing changed hands, of what is asked.
        let price = if sold > 0.0 { Some(coin / sold) } else if quoted.is_empty() { None } else { Some(quoted.iter().sum::<f64>() / quoted.len() as f64) };
        let was = price_10.get(&ware).copied();
        let of = |list: &BTreeMap<WareId, f64>| list.get(&ware).copied().unwrap_or(0.0);
        let (made, used, demand) = (of(&made), of(&used), of(&demand));
        // What nobody has ever made or sold here is no row. What was once made stays one.
        if made <= 0.0 && used <= 0.0 && price.is_none() && was.is_none() && !made_10.contains_key(&ware) && !once(c, good, town) { continue; }
        let grown = made_10.get(&ware).filter(|w| **w > 0.0).map(|w| made / w - 1.0);
        // One that has only just been thought of has no usual price yet.
        let usual = steady.get(&ware).copied().or(price.map(|p| p / level)).unwrap_or(0.0);
        let last = made_1.get(&ware).filter(|w| **w > 0.0).map(|w| made / w - 1.0);
        out.push(GoodRow {
            good,
            made,
            used,
            inside: inside.get(&good).copied().unwrap_or_default().a_year().0.min(made),
            price,
            was,
            demand,
            unmet: of(&unmet),
            usual,
            value: made * usual,
            weight: made * g.weight_t,
            grown,
            strayed: last.zip(grown).map(|(l, g)| l - g / 10.0),
        });
    }
    out
}

/// What each good usually costs. Asked for once a year, and each month of the first three, so that no rank moves for it
/// in between. On an earlier day it is the same as today.
pub(crate) fn steady(c: &Ctx) -> std::sync::Arc<BTreeMap<WareId, f64>> {
    let (first, last) = (c.record.first().unwrap_or(c.day()), c.record.last().unwrap_or(c.day()));
    let young = last - first < 3 * calendar::DAYS_IN_YEAR;
    let when = if young { last.month_count() as u64 + 1_000_000 } else { last.year() as u64 };
    c.run.worked.steady.get(when, c.run.read.as_ref().map_or(0, |r| u64::from(r.history.0)), || c.record.steady_prices())
}

/// Was it ever made here? The record tells the first of each good.
fn once(c: &Ctx, good: GoodId, town: Option<TownId>) -> bool {
    town.is_none() && c.run.great.iter().any(|i| i.what == board::What::GoodFirst && i.to == Some(Thing::Good(good)))
}

/// A works with two ways of making under one roof feeds one with the other.
fn inside_walls(c: &Ctx, town: Option<TownId>) -> BTreeMap<GoodId, ByMonth<f64>> {
    let f = c.facts();
    let mut out: BTreeMap<GoodId, ByMonth<f64>> = BTreeMap::new();
    for w in c.board().works.rows().iter().filter(|w| w.makes.len() > 1 && town.is_none_or(|t| w.town == t)) {
        let mut made: BTreeMap<GoodId, ByMonth<f64>> = BTreeMap::new();
        for o in &w.makes { if let Some(r) = f.recipes.get(o.recipe) { *made.entry(r.main()).or_default() += o.a_month.to_f64(); } }
        for o in &w.makes {
            let Some(r) = f.recipes.get(o.recipe) else { continue };
            let runs = o.a_month.to_f64() / r.makes[0].1.max(1e-9);
            for (g, n) in &r.takes {
                if let Some(m) = made.get_mut(g) {
                    let eaten = (runs * *n).min(*m);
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
    let sorts = BY.iter().enumerate().map(|(n, b)| (c.w(b), Act::Sort(table, n), by.0 == n)).collect();
    let families = std::iter::once(String::new())
        .chain(families(c))
        .map(|f| (if f.is_empty() { c.w("family.all") } else { c.names.key("family", &f) }, Act::Put("goods.family".to_string(), f.clone()), family == f))
        .collect();
    // The list is what the page is for. Where there is little height, as under large letters or
    // over an open graph, the lines above it go first.
    column(8.0, vec![
        row(8.0, vec![fill(heading(head)), tipped(c.w("matter.page"), Act::Show(Side::Matter(None)), tip("matter.page")), tipped(c.w("making"), Act::Show(Side::Making(town)), tip("making"))]),
        if c.st.is_low(c.run.graph_out) { El::Nothing } else { largest(c, &rows, town) },
        // Both hang in lists: side by side they would take the room of six rows.
        row(6.0, {
            // Large letters leave room for the lists alone. In a narrow panel each name stands over its list.
            let narrow = c.st.panel_inside(c.run.graph_out) < 480.0;
            let named = |word: &'static str, list: El<Act>| {
                if c.st.settings.text > 1.3 { return list; }
                let name = term(c.w(word), TextLook::Faint, tip(word));
                if narrow { column(0.0, vec![name, list]) } else { row(6.0, vec![name, list]) }
            };
            vec![named("goods.family", hanging("goods.families", families)), spring(), named("goods.count", hanging("goods.count", count_by(c))), spring(), named("goods.sort", hanging("goods.sort", sorts))]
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
    let count = counted(c);
    let much = |r: &GoodRow| Some(r.made * r.ranks(c, count)).filter(|n| n.is_finite()).unwrap_or(0.0);
    top.sort_by(|a, b| much(b).total_cmp(&much(a)).then(a.good.cmp(&b.good)));
    top.truncate(5);
    let own = inks::apart(&top.iter().map(|r| c.facts().goods[r.good].key).collect::<Vec<_>>());
    let wanted: Vec<Wanted> = top
        .iter()
        .zip(own)
        .filter_map(|(r, ink)| {
            let figure: Figure = c.good_figure(if count == Count::Pounds { &["made_value"] } else { figures::MADE }, r.good, town)?;
            Some(Wanted { name: c.thing(Thing::Good(r.good)), figure, ink, behind: false })
        })
        .collect();
    if wanted.is_empty() { return El::Nothing; }
    // How much is made of each, by what one usually costs: a line rises when more is made, and not when a price goes mad. In pounds it is what each month's making fetched, and then it does both.
    let usual: BTreeMap<Figure, f32> = wanted.iter().zip(&top).map(|(w, r)| (w.figure, if count == Count::Pounds { 1.0 } else { r.ranks(c, count) as f32 })).collect();
    let mut lines = graph_times(c, wanted, c.run.span, c.run.by_ratio, &|f| usual.get(&f).copied().unwrap_or(1.0));
    // In the first year of a country of the months there are.
    for l in &mut lines.lines { l.points = views::figures::over_a_year(&l.points, 1); }
    lines.unit = Some(if count == Count::Tonnes { Unit::TonnesAYear } else { Unit::PoundsAYear });
    let spans = [(Some(10), "span.10"), (Some(50), "span.50"), (None, "span.all")];
    column(2.0, vec![
        row(6.0, vec![fill(term(c.w("goods.largest"), TextLook::Faint, tip(match count { Count::Usual => "goods.largest", Count::Tonnes => "goods.largest.tonnes", Count::Pounds => "goods.largest.pounds" }))), choices("goods.span", spans.iter().map(|s| (c.w(s.1), Act::Span(s.0), c.run.span == s.0)).collect())]),
        El::Graph { graph: lines, high: 120.0, pick: Some(|d| Act::ChooseDay(Some(d))) },
    ])
}

/// What the four numbers of a good answer when the pointer rests on them, and whether it is short. Each tooltip is headed by the number it hangs on: the last point of its
/// line is a single month, and of a harvest or a dearth that said the contrary.
pub(crate) struct Answers { pub supply: ui::Tip, pub demand: ui::Tip, pub balance: ui::Tip, pub price: ui::Tip, pub look: TextLook }
pub(crate) fn told(c: &Ctx, r: &GoodRow, town: Option<TownId>) -> Answers {
    let (much, each) = (c.unit_of(figures::MADE, r.good), c.unit_of(figures::PRICE, r.good));
    let about = |word: &'static str| tip(word).title(Arg::Good(r.good));
    let supply = about("term.supply").number(r.made, much).figure(c.good_figure(figures::MADE, r.good, town)).part("goods.sold_on", r.made - r.inside, much).part("goods.inside", r.inside, much);
    let supply = supply.says(Said::new("goods.worth_usually").with(Arg::Number(r.value, Unit::PoundsAYear)));
    let demand = about("term.demand").number(r.demand, much).figure(c.good_figure(figures::DEMAND, r.good, town)).part("term.used", r.demand - r.unmet, much).part("goods.unmet", r.unmet, much);
    let over = r.over();
    let balance = about("term.balance").number(over, much).figure(c.good_figure(figures::BALANCE, r.good, town)).part("term.supply", r.made, much).part("term.demand", -r.demand, much).part("term.balance", over, much);
    // A trifle beside all that is used is no news.
    let look = if over.abs() < 0.05 * r.demand.max(r.made) { TextLook::Faint } else if over < 0.0 { TextLook::Bad } else { TextLook::Good };
    let mut price = about("term.price").figure(c.good_figure(figures::PRICE, r.good, town));
    if let Some(p) = r.price { price = price.number(p, each); }
    if let Some(w) = r.was && let Some(p) = r.price { price = price.says(Said::new("goods.ten_years_ago").with(Arg::Number(w, each)).with(Arg::Number(p / w - 1.0, Unit::Share))); }
    Answers { supply, demand, balance, price, look }
}

fn list(c: &Ctx, rows: Vec<&GoodRow>, town: Option<TownId>, table: u64, by: (usize, bool), family: &str) -> El<Act> {
    let f = c.facts();
    let count = counted(c);
    let starred = |g: GoodId| c.st.kept.stars.contains(&f.goods[g].name);
    // Names have to be sorted as they are read, and a row is sorted by a number.
    let mut names: Vec<(String, GoodId)> = rows.iter().map(|r| (c.thing(Thing::Good(r.good)), r.good)).collect();
    names.sort();
    let place: BTreeMap<GoodId, f64> = names.iter().enumerate().map(|(n, x)| (x.1, n as f64)).collect();
    let ranked: Vec<Rank<&GoodRow>> = rows
        .into_iter()
        .map(|r| {
            let n = match by.0 {
                0 => place[&r.good],
                2 => r.demand * r.ranks(c, count),
                BALANCE => r.over() * r.ranks(c, count),
                4 => r.price.unwrap_or(f64::NAN),
                5 => r.weight,
                6 => r.grown.unwrap_or(f64::NAN),
                7 => r.strayed.map_or(f64::NAN, f64::abs),
                _ => r.made * r.ranks(c, count),
            };
            // A star keeps a good at the top, whichever way the table is turned.
            let n = if starred(r.good) { if by.1 { 1.0e18 } else { -1.0e18 } } else { n };
            Rank { key: f.goods[r.good].key, by: n, row: r }
        })
        .collect();
    let of = key_of(family).and(town.map_or(0, |t| u64::from(t.0) + 1)).and(c.st.kept.stars.len() as u64).and(count as u64).0;
    let rows = c.st.orders.arrange(table, of, by, ranked);
    let heads = vec![
        spare(head(c, "", 20.0, false, None), 5),
        spare(head(c, "", 30.0, false, None), 4),
        head(c, "goods.good", 112.0, false, Some(Act::Sort(table, 0))),
        head(c, "term.supply", 70.0, true, Some(Act::Sort(table, 1))),
        head(c, "term.demand", 52.0, true, Some(Act::Sort(table, 2))),
        head(c, "term.balance", 56.0, true, Some(Act::Sort(table, BALANCE))),
        spare(head(c, "term.price", 84.0, true, Some(Act::Sort(table, 4))), 3),
    ];
    // In a market goods are given or taken where their number stands. Of the whole region nothing can be set there.
    let set = |g: GoodId, el: El<Act>| match town { Some(t) => change(c, Thing::Town(t), "goods", Some(crate::act::Pick::Good(g)), el), None => result("change.result.region", el) };
    let rows = rows
        .into_iter()
        .map(|(r, moved)| {
            let g = &f.goods[r.good];
            let gone = r.made <= 0.0;
            let (much, each) = (c.unit_of(figures::MADE, r.good), c.unit_of(figures::PRICE, r.good));
            // The unit stands once in a row, with the supply.
            let unit = unit_of(count, much);
            let times = r.each(c, count);
            let shown = |n: f64, unit: Unit| times.map_or_else(|| "–".to_string(), |t| c.st.words.short(n * t, unit));
            let Answers { supply, demand, balance, price, look } = told(c, r, town);
            TableRow {
                key: g.key,
                cells: vec![
                    El::Icon { icon: c.icon(if starred(r.good) { "star" } else { "star.off" }), size: 14.0, tip: Some(tip("goods.star")), act: Some(Act::Star(r.good)) },
                    pictured::filled(c, Thing::Good(r.good), 24.0, El::Nothing),
                    El::Term { text: c.thing(Thing::Good(r.good)), look: if gone { TextLook::Faint } else { TextLook::Body }, tip: tips::good(c, r.good), act: None },
                    set(r.good, term(if gone { "–".to_string() } else { shown(r.made, unit) }, TextLook::Number, supply)),
                    set(r.good, term(shown(r.demand, Unit::OfGood), TextLook::Number, demand)),
                    term(times.map_or_else(|| "–".to_string(), |t| c.st.words.short_change(r.over() * t, Unit::OfGood)), look, balance),
                    term(r.price.map_or_else(|| "–".to_string(), |p| c.st.words.short(p, each)), TextLook::Number, price),
                ],
                act: Some(Act::ChooseGood(r.good)),
                grey: gone,
                moved,
                chosen: c.run.choice.good == Some(r.good),
            }
        })
        .collect();
    El::Table(Table { id: held::name(table, of, by), heads, rows, row_high: 28.0 })
}

pub(crate) fn head(c: &Ctx, word: &'static str, wide: f32, right: bool, sort: Option<Act>) -> Head<Act> {
    Head { text: c.w(word), wide, right, sort, tip: (!word.is_empty()).then(|| tip(word)), spare: 0 }
}
/// The same for a column that may go where large letters leave no room, the highest first.
pub(crate) fn spare(h: Head<Act>, spare: u8) -> Head<Act> { Head { spare, ..h } }
