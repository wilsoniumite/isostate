//! The card of a good. It begins with who makes it, where it goes and what it costs; then
//! its price taken apart, the ways of making it that are known here and what it would cost
//! by each, and what it is made from and goes into, one step at a time.

use super::timeline::{Wanted, graph, since};
use super::{Ctx, cards, pictured, tips};
use crate::act::Act;
use crate::figures;
use crate::inks;
use crate::parts::*;
use crate::tool;
use base::*;
use board::{Block, Thing};
use facts::{BuildKind, Catalogue};
use std::collections::{BTreeMap, BTreeSet};
use ui::{El, LinkKind, TextLook};
use views::Fold;

/// So many times what users pay is worth a line.
const DEARER: f64 = 1.25;
/// What merchants say of the price in each town.
const WHY_DEAR: &str = "merchant.why_dear";

/// Who makes a good, who takes it, and by which ways, in the region or one town.
pub(crate) struct OfGood {
    /// By the year. What is made goes by the last month, as the works do that are held against it. What grows, and what is used, goes by the
    /// last twelve: a harvest is reaped in one of them.
    pub made: f64,
    pub used: f64,
    pub makers: Vec<(TownId, f64)>,
    pub works: Vec<(WorksId, f64)>,
    pub takers: Vec<(TownId, f64)>,
    /// Goods it goes into, with how much of it each takes, and what is left for people and
    /// builders.
    pub into: Vec<(GoodId, f64)>,
    /// How much works make by which way, and how much families make for themselves or to sell.
    pub ways: Vec<(RecipeId, f64)>,
    pub at_home: f64,
}

pub(crate) fn of(c: &Ctx, good: GoodId, town: Option<TownId>) -> std::sync::Arc<OfGood> {
    let key = u64::from(good.0) << 32 | town.map_or(0, |t| u64::from(t.0) + 1);
    c.run.worked.good.get(c.number, key, || work_out(c, good, town))
}

fn work_out(c: &Ctx, good: GoodId, town: Option<TownId>) -> OfGood {
    let (b, f) = (c.board(), c.facts());
    let ware = f.find.good_ware[good];
    // Over the last twelve months, as in the list of goods: a harvest is reaped in one of them.
    let (made_in, wanted_in, unmet_in) = (super::goods::by_town(c, figures::MADE, ware), super::goods::by_town(c, figures::DEMAND, ware), super::goods::by_town(c, &["unmet"], ware));
    let (mut makers, mut takers) = (Vec::new(), Vec::new());
    let (mut made, mut used) = (0.0, 0.0);
    let grows = views::graphs::grown(f).contains(&good);
    for (t, _) in b.towns_alive() {
        let of = |list: &BTreeMap<TownId, f64>| list.get(&t).copied().unwrap_or(0.0);
        let (m, u) = (of(&made_in), of(&wanted_in) - of(&unmet_in));
        if m > 0.0 { makers.push((t, m)); }
        if u > 0.0 { takers.push((t, u)); }
        if town.is_none_or(|x| x == t) {
            used += u;
            if grows { made += m; } else if t.index() < b.wares.rows() { made += b.wares[(t, ware)].made.a_year().0; }
        }
    }
    let most = |list: &mut Vec<(TownId, f64)>| list.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    most(&mut makers);
    most(&mut takers);
    let mut works = Vec::new();
    let mut into: BTreeMap<GoodId, f64> = BTreeMap::new();
    let mut ways: BTreeMap<RecipeId, f64> = BTreeMap::new();
    for (id, w) in b.works.iter().filter(|(_, w)| town.is_none_or(|t| w.town == t)) {
        let mut here = 0.0;
        for o in &w.makes {
            let Some(r) = f.recipes.get(o.recipe) else { continue };
            let runs = o.a_month.a_year().0 / r.makes[0].1.max(1e-9);
            // Also where it only comes along beside something else.
            if let Some((_, n)) = r.makes.iter().find(|x| x.0 == good) { here += runs * n; *ways.entry(o.recipe).or_default() += runs * n; }
            if let Some((_, n)) = r.takes.iter().find(|x| x.0 == good) { *into.entry(r.main()).or_default() += runs * n; }
        }
        if here > 0.0 { works.push((id, here)); }
    }
    works.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    let mut into: Vec<(GoodId, f64)> = into.into_iter().collect();
    into.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    let mut ways: Vec<(RecipeId, f64)> = ways.into_iter().collect();
    ways.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    // What works do not make is made at benches and hearths, if nobody else can have made it: no field or beast, no yard of a farm and no school or
    // hospital of a council. Nor is it made when it is only picked up where something has worn out.
    let others = |r: RecipeId| f.recipes[r].plant.is_some_and(|p| matches!(f.builds[p].kind, BuildKind::Farm | BuildKind::Public));
    let known = || f.find.made_by.get(good).into_iter().flatten().copied().filter(|r| is_known(c, *r));
    let by_families = f.goods[good].left_of.is_none() && !grows && known().any(|r| f.recipes[r].at_home) && !known().any(others);
    let at_home = if by_families { (made - ways.iter().map(|w| w.1).sum::<f64>()).max(0.0) } else { 0.0 };
    OfGood { made, used, makers, works, takers, into, ways, at_home }
}

/// Does some town know all that a way of making takes?
fn is_known(c: &Ctx, r: RecipeId) -> bool { c.facts().recipes[r].knows.iter().all(|i| c.board().towns_alive().any(|(t, _)| c.board().knows(t, *i))) }

/// Is one made of the other, by any way there is? Then a step from one to the other goes on
/// with a chain.
pub(crate) fn joined(all: &Catalogue, a: GoodId, b: GoodId) -> bool {
    let takes = |made: GoodId, taken: GoodId| all.find.made_by.get(made).is_some_and(|l| l.iter().any(|r| all.recipes[*r].takes.iter().any(|x| x.0 == taken)));
    takes(a, b) || takes(b, a)
}

pub(crate) fn card(c: &Ctx, good: GoodId) -> El<Act> {
    let f = c.facts();
    let Some(g) = f.goods.get(good) else { return El::Nothing };
    let town = c.town();
    let o = of(c, good, town);
    let name = c.thing(Thing::Good(good));
    let starred = c.st.kept.stars.contains(&g.name);
    let mut out = vec![
        row(8.0, vec![
            pictured::of(c, Thing::Good(good)).map_or(El::Nothing, |icon| pictured::plain(icon, 44.0)),
            fill(El::Term { text: name, look: TextLook::Title, tip: tips::good(c, good), act: None }),
            mark(c.icon(if starred { "star" } else { "star.off" }), 16.0, Act::Star(good), tip("goods.star")),
            mark(c.icon("pin"), 16.0, Act::Pin(Thing::Good(good)), tip("graph.pin")),
        ]),
        row(6.0, vec![
            small(c.names.key("family", &g.family)),
            faint(town.map_or_else(|| c.w("good.in_region"), |t| c.say(&Said::new("good.in_town").with(Arg::Town(t))))),
        ]),
    ];
    if let Some(chain) = chain(c) { out.push(chain); }

    // What weighs nothing keeps its own measure.
    let count = match super::goods::counted(c) { views::Count::Tonnes if g.weight_t <= 0.0 => views::Count::Usual, n => n };
    // The three questions, each with its map.
    // The same four numbers as in the list of goods, in the same order.
    let rows = super::goods::rows(c, town);
    if let Some(r) = rows.iter().find(|r| r.good == good) {
        let super::goods::Answers { supply, demand, balance, price, look } = super::goods::told(c, r, town);
        let (much, words) = (c.unit_of(figures::MADE, good), &c.st.words);
        let set = |el: El<Act>| match town { Some(t) => super::editing::change(c, Thing::Town(t), "goods", Some(crate::act::Pick::Good(good)), el), None => super::editing::result("change.result.region", el) };
        let (unit, each) = (super::goods::unit_of(count, much), r.each(c, count));
        let shown = |n: f64| each.map_or_else(|| "–".to_string(), |e| words.short(n * e, unit));
        out.push(row(6.0, vec![
            set(tile(c.w("term.supply"), shown(r.made), TextLook::Heading, supply)),
            set(tile(c.w("term.demand"), shown(r.demand), TextLook::Heading, demand)),
            tile(c.w("term.balance"), each.map_or_else(|| "–".to_string(), |e| words.short_change((r.made - r.demand) * e, unit)), if look == TextLook::Faint { TextLook::Heading } else { look }, balance),
            tile(c.w("term.price"), r.price.map_or_else(|| "–".to_string(), |p| words.short(p, c.unit_of(figures::PRICE, good))), TextLook::Heading, price),
        ]));
        // A price that is shown is one at which somebody can buy today.
        if r.price.is_none() { out.push(term(c.w("good.nobody_sells"), TextLook::Faint, tip("good.nobody_sells"))); }
        // Where the last price is well above what its users have paid, merchants are buying it to sell it again, or it has just grown scarce.
        let users = town.filter(|t| t.index() < c.board().wares.rows()).and_then(|t| c.board().wares[(t, f.find.good_ware[good])].use_paid).map(Price::to_f64);
        if let (Some(price), Some(users)) = (r.price, users) && f64::from(price) > DEARER * users {
            out.push(pair(term(c.w("measure.use_price"), TextLook::Body, tip("measure.use_price").figure(c.good_figure(&["use_price"], good, town))), El::Text { text: words.short(users, c.unit_of(figures::PRICE, good)), look: TextLook::Number }));
        }
    }
    if g.spoils_a_day > 0.0 {
        let days = 0.5f64.ln() / (1.0 - g.spoils_a_day.min(0.999_999)).ln();
        out.push(pair(term(c.w("good.keeps"), TextLook::Body, tip("good.keeps")), El::Text { text: c.num(days, Unit::Days), look: TextLook::Number }));
    }
    // Why it is no cheaper here. What the other towns say of it stands further down.
    let mut said = c.run.player.card(Thing::Good(good)).map(|card| (*card).clone());
    if let (Some(t), Some(card)) = (town, &mut said) {
        for b in &mut card.blocks {
            let Block::Links { term: w, to } = b else { continue };
            if &*w.0 != WHY_DEAR { continue; }
            if let Some(why) = to.iter().find(|x| x.0 == Thing::Town(t)).and_then(|x| x.1.clone()) { out.push(small(c.say(&why))); }
            to.retain(|x| x.0 != Thing::Town(t));
        }
    }
    // Matter stays: some of it was a ruin, a rag or an old kettle.
    let m = &c.board().matter;
    if let Some(old) = m.old.get(good.index()).filter(|x| **x >= 0.001) {
        let (year, ever) = m.won.get(good.index()).copied().unwrap_or_default();
        let about = tip("world.old_share").part("world.won_back", year, Unit::OfGood).part("world.won_ever", f64::from(ever), Unit::OfGood);
        out.push(pair(term(c.w("world.old_share"), TextLook::Body, about), El::Text { text: c.num(f64::from(*old), Unit::Share), look: TextLook::Number }));
    }
    let list: Vec<views::ViewId> = (0..views::views().len()).map(|n| views::ViewId(n as u16)).filter(|v| v.view().fold == Fold::Good).take(3).collect();
    out.push(row(5.0, list.into_iter().map(|v| {
        let on = c.run.views.iter().position(|x| x.view == v && x.ware == Some(f.find.good_ware[good]));
        let mut chosen = c.run.plain(v);
        chosen.ware = Some(f.find.good_ware[good]);
        pictured(c.icon("map"), c.w(&v.view().name().0), on.is_some(), on.map_or(Act::View(chosen), Act::Unview), Some(tip(v.view().name()).says(Said::new(v.view().question()))))
    }).collect()));
    let flows = c.st.put("good.graph") == "flows";
    let kinds = [("", "term.price"), ("flows", "good.graph.flows")];
    let mut heads = vec![choices("good.graph", kinds.iter().map(|(k, w)| (c.w(w), Act::Put("good.graph".to_string(), k.to_string()), (*k == "flows") == flows)).collect()), spring()];
    if flows { heads.extend([term(c.w("goods.count"), TextLook::Faint, tip("goods.count")), hanging("goods.count", super::goods::count_by(c))]); }
    out.push(row(6.0, heads));
    if flows {
        // In pounds it is what each month's supply fetched and what each month's use cost, and not today's price for all of them.
        let (made, used): (&[&str], &[&str]) = if count == views::Count::Pounds { (&["made_value"], &["used_value"]) } else { (figures::MADE, figures::DEMAND) };
        let lines = [("term.supply", made, inks::navy()), (if count == views::Count::Pounds { "term.used" } else { "term.demand" }, used, inks::orange())];
        let wanted: Vec<Wanted> = lines.into_iter().filter_map(|(w, m, ink)| Some(Wanted { name: c.w(w), figure: c.good_figure(m, good, town)?, ink, behind: false })).collect();
        let times = if count == views::Count::Tonnes { g.weight_t as f32 } else { 1.0 };
        let mut lines = super::timeline::graph_times(c, wanted, c.run.span, c.run.by_ratio, &|_| times);
        for l in &mut lines.lines { l.points = views::figures::over_a_year(&l.points, 1); }
        lines.unit = Some(match count { views::Count::Usual => c.unit_of(figures::MADE, good), views::Count::Tonnes => Unit::TonnesAYear, views::Count::Pounds => Unit::PoundsAYear });
        out.push(El::Graph { graph: lines, high: 110.0, pick: Some(|d| Act::ChooseDay(Some(d))) });
    } else if let Some(figure) = c.good_figure(figures::PRICE, good, town) {
        let mut wanted = vec![Wanted { name: c.w("term.price"), figure, ink: inks::navy(), behind: false }];
        if town.is_some() && let Some(r) = c.good_figure(figures::PRICE, good, None) { wanted.push(Wanted { name: c.w("name.region"), figure: r, ink: inks::grey(), behind: true }); }
        out.push(El::Graph { graph: graph(c, wanted, c.run.span, c.run.by_ratio), high: 110.0, pick: Some(|d| Act::ChooseDay(Some(d))) });
    }

    out.push(who_makes(c, good, &o));
    out.push(taken_apart(c, good, town, &o));
    out.push(recipes(c, good, town, &o));
    out.push(steps(c, good, &o));
    if let Some(card) = said { out.push(cards::blocks(c, &card)); }
    out.push(cards::story(c, Thing::Good(good), 8));
    column(8.0, out)
}

/// The way that was come: from nails to wire to steel to iron ore.
fn chain(c: &Ctx) -> Option<El<Act>> {
    let chain = &c.run.chain;
    if chain.len() < 2 { return None; }
    let steps = chain.iter().enumerate().map(|(n, g)| {
        let text = c.thing(Thing::Good(*g));
        let el = if n + 1 == chain.len() { small(text.clone()) } else { El::Link { text: format!("{text} ›"), kind: LinkKind::Term, act: Act::ChooseGood(*g), tip: Some(tips::good(c, *g)) } };
        (text, el)
    });
    Some(column(2.0, vec![term(c.w("good.chain"), TextLook::Faint, tip("good.chain")), flowing(4.0, 58, steps.collect())]))
}

fn shares(c: &Ctx, good: GoodId, list: &[(TownId, f64)], whole: f64) -> Vec<El<Act>> {
    let mut out: Vec<El<Act>> = list.iter().take(5).map(|(t, n)| pair(super::maps::place_link(c, Thing::Town(*t)), row(6.0, vec![faint(c.names.amount(good, *n)), small(c.num(n / whole.max(1e-9), Unit::Share))]))).collect();
    if list.len() > 5 { out.push(faint(c.say(&Said::new("and_more").with(Arg::Number((list.len() - 5) as f64, Unit::Count))))); }
    out
}

fn who_makes(c: &Ctx, good: GoodId, o: &OfGood) -> El<Act> {
    let mut out = vec![El::Rule];
    let all: f64 = o.makers.iter().map(|m| m.1).sum();
    out.push(term(c.w("good.makers"), TextLook::Heading, tip("good.makers")));
    if o.makers.is_empty() {
        // Why not: nobody knows how, or an ore is missing, or nobody would buy it.
        out.push(small(c.w("good.nobody_makes")));
        let knows = c.facts().find.made_by.get(good).is_some_and(|l| l.iter().any(|r| is_known(c, *r)));
        if !knows { out.push(faint(c.w("good.nobody_knows"))); }
    }
    out.push(column(2.0, shares(c, good, &o.makers, all)));
    if !o.works.is_empty() {
        let rows = o.works.iter().take(6).map(|(w, n)| pair(super::maps::place_link(c, Thing::Works(*w)), small(c.names.amount(good, *n))));
        out.push(fold("good.works", small(c.say(&Said::new("good.works").with(Arg::Number(o.works.len() as f64, Unit::Count)))), false, column(2.0, rows.collect())));
    }
    out.push(term(c.w("good.goes_to"), TextLook::Heading, tip("good.goes_to")));
    // The board counts coin by who paid whom, and what for.
    let bought = ["bought_by_people", "bought_by_works", "bought_by_builders", "bought_by_merchants", "bought_by_public"];
    let parts: Vec<(&str, f64)> = bought.iter().filter_map(|k| Some((*k, c.ago(c.good_figure(&[*k], good, None), 0)?))).filter(|p| p.1 > 0.0).collect();
    if !parts.is_empty() {
        out.push(bar(parts.iter().enumerate().map(|(i, p)| (p.1, inks::part(i), Some(tip(format!("measure.{}", p.0)).number(p.1, Unit::PoundsAYear)))).collect(), 10.0));
        out.push(flowing(8.0, 52, parts.iter().map(|p| {
            let text = c.say(&Said::new("good.bought").with(Arg::Phrase(Word::from(format!("good.{}", p.0)))).with(Arg::Number(p.1, Unit::PoundsAYear)));
            (text.clone(), small(text))
        }).collect()));
    }
    let used: f64 = o.takers.iter().map(|m| m.1).sum();
    out.push(column(2.0, shares(c, good, &o.takers, used)));
    column(4.0, out)
}

/// Materials, fuel, wages, ground, wear, waiting, carriage, and how much each has moved.
fn taken_apart(c: &Ctx, good: GoodId, town: Option<TownId>, o: &OfGood) -> El<Act> {
    let b = c.board();
    // In a town its own cost; for the region that of the town that makes most.
    let Some(at) = town.or_else(|| o.makers.first().map(|m| m.0)).filter(|t| t.index() < b.costs.rows()) else { return El::Nothing };
    // With whatever comes along beside it bearing its part. How somebody reckons who means to make it stands on the cards of works.
    let line = &b.costs[(at, good)].shown;
    let Some(cost) = line.cost.map(Price::to_f64) else { return El::Nothing };
    let p = &line.parts;
    let parts = [("goods", p.goods), ("fuel", p.fuel), ("wages", p.wages), ("ground", p.ground), ("wear", p.wear), ("waiting", p.waiting), ("carriage", p.carriage)];
    let mut out = vec![
        El::Rule,
        pair(term(c.w("good.cost"), TextLook::Heading, tip("good.cost").figure(c.good_figure(figures::COST, good, Some(at)))), row(6.0, vec![faint(c.thing(Thing::Town(at))), El::Text { text: c.num(cost, c.unit_of(figures::PRICE, good)), look: TextLook::Number }])),
        bar(parts.iter().enumerate().map(|(i, x)| (f64::from(x.1), inks::part(i), Some(tip(format!("cost.{}", x.0)).number(f64::from(x.1), Unit::PoundsEach)))).collect(), 12.0),
    ];
    for (i, (key, n)) in parts.iter().enumerate().filter(|x| x.1.1 > 0.0) {
        let measure = format!("cost_{key}");
        let was = c.ago(c.good_figure(&[measure.as_str()], good, None), 10);
        let now = c.ago(c.good_figure(&[measure.as_str()], good, None), 0);
        let label = row(6.0, vec![wide(10.0, El::Bar { parts: vec![(1.0, inks::part(i), None)], high: 10.0 }), term(c.w(&format!("cost.{key}")), TextLook::Small, tip(format!("cost.{key}")).figure(c.good_figure(&[measure.as_str()], good, None)))]);
        out.push(pair(label, row(8.0, vec![small(c.num(f64::from(*n), Unit::PoundsEach)), since(c, now, was)])));
    }
    // What is left between the price and the cost is the owners'.
    if let Some(price) = b.went_for(at, c.facts().find.good_ware[good]).map(Price::to_f64) {
        out.push(pair(term(c.w("good.over"), TextLook::Small, tip("good.over")), El::Text { text: c.st.words.change(price - cost, Unit::PoundsEach), look: if price >= cost { TextLook::Good } else { TextLook::Bad } }));
    }
    if line.hours > 0.0 { out.push(pair(term(c.w("good.hours"), TextLook::Small, tip("good.hours")), small(c.num(f64::from(line.hours), Unit::HoursOfWork)))); }
    column(3.0, out)
}

/// The ways of making it that somebody here knows, and what one takes by each at the prices
/// of this town: goods, fuel, power and wages, without the plant.
fn recipes(c: &Ctx, good: GoodId, town: Option<TownId>, o: &OfGood) -> El<Act> {
    let (b, f) = (c.board(), c.facts());
    let Some(at) = town.or_else(|| o.makers.first().map(|m| m.0)).or_else(|| b.towns_alive().next().map(|t| t.0)) else { return El::Nothing };
    let all = f.find.made_by.get(good).cloned().unwrap_or_default();
    let whole = o.ways.iter().map(|w| w.1).sum::<f64>().max(o.made);
    let kwh = tool::power(c.sight, at, &tool::IN_A_WORKS);
    let mut sorted: Vec<(RecipeId, Option<f64>, f64)> = all.iter().copied().filter(|r| is_known(c, *r)).map(|r| (r, run_cost(c, at, r, kwh), o.ways.iter().find(|w| w.0 == r).map_or(0.0, |w| w.1 / whole.max(1e-9)))).collect();
    sorted.sort_by(|a, b| b.2.total_cmp(&a.2).then_with(|| a.1.unwrap_or(f64::INFINITY).total_cmp(&b.1.unwrap_or(f64::INFINITY))).then(a.0.cmp(&b.0)));
    // One way of digging is written out for many depths, and one of making for each metal that would do
    // and for each thing that it can do without. The one most used stands for all, or the cheapest. What is done at home and what is done so in a shop stand apart.
    let way = |r: RecipeId| (facts::load::plain_name(&f.recipes[r].name), f.recipes[r].name.contains("+hired_hands"));
    let mut at_row: BTreeMap<(&str, bool), usize> = BTreeMap::new();
    let mut rows: Vec<(RecipeId, Option<f64>, f64, BTreeSet<&str>)> = Vec::new();
    for one in sorted {
        let kind = facts::load::way_name(&f.recipes[one.0].name);
        let n = *at_row.entry(way(one.0)).or_insert(rows.len());
        if n < rows.len() { rows[n].2 += one.2; rows[n].3.insert(kind); } else { rows.push((one.0, one.1, one.2, BTreeSet::from([kind]))); }
    }
    let unknown = all.iter().map(|r| way(*r)).collect::<BTreeSet<(&str, bool)>>().len() - rows.len();
    let mut out = vec![El::Rule, term(c.w("good.recipes"), TextLook::Heading, tip("good.recipes"))];
    if o.at_home > 0.01 * whole { out.push(pair(term(c.w("good.recipes.at_home"), TextLook::Body, tip("good.recipes.at_home")), small(c.num(o.at_home / whole, Unit::Share)))); }
    for (r, cost, share, kinds) in rows.iter().take(8) {
        let recipe = &f.recipes[*r];
        let look = if recipe.forbidden { TextLook::Bad } else { TextLook::Body };
        let mut about = tip("kind.recipe").title(Arg::Recipe(*r));
        for (g, n) in recipe.takes.iter().take(6) { about = about.part(format!("good.{}", f.goods[*g].name), n / recipe.makes[0].1, Unit::OfGood); }
        out.push(pair(
            El::Term { text: c.thing(Thing::Recipe(*r)), look, tip: about, act: Some(Act::Choose(Thing::Recipe(*r))) },
            row(8.0, vec![if *share > 0.0 { small(c.num(*share, Unit::Share)) } else { El::Nothing }, cost.map_or_else(|| faint("–"), |x| El::Text { text: c.num(x, Unit::PoundsEach), look: TextLook::Number })]),
        ));
        // Where its numbers come from, and in how many kinds it can be done.
        let mut under = vec![wide(8.0, El::Nothing), from_where(c, recipe.mark, recipe.told)];
        if kinds.len() > 1 { under.push(term(c.say(&Said::new("good.recipes.kinds").with(Arg::Number(kinds.len() as f64, Unit::Count))), TextLook::Faint, tip("good.recipes.kinds"))); }
        out.push(row(10.0, under));
    }
    if rows.len() > 8 { out.push(faint(c.say(&Said::new("and_more").with(Arg::Number((rows.len() - 8) as f64, Unit::Count))))); }
    if unknown > 0 { out.push(faint(c.say(&Said::new("good.recipes.unknown").with(Arg::Number(unknown as f64, Unit::Count))))); }
    column(3.0, out)
}

/// How sure the numbers of an entry are, and on pointing at it what whoever wrote them says of them.
fn from_where(c: &Ctx, mark: Mark, told: u32) -> El<Act> {
    let word = super::rules::mark_word(mark);
    let mut about = tip(word);
    if let Some(t) = c.facts().told.get(told as usize) {
        if let Some(text) = says_more(c, word, &t.source) { about = about.says(Said::new("recipe.source").with(Arg::Name(text))); }
        for (field, mark) in &t.surer { about = about.says(surer(c, field, *mark)); }
    }
    term(c.w(word), TextLook::Faint, about)
}

/// The note of whoever wrote an entry, as a sentence begins. None where it says no more than the mark
/// does.
fn says_more(c: &Ctx, mark: &str, source: &str) -> Option<String> {
    let text = source.trim().trim_end_matches('.');
    let mut letters = text.chars();
    let first = letters.next()?;
    let same = text.to_lowercase() == c.w(mark).to_lowercase();
    (!same).then(|| first.to_uppercase().chain(letters).collect())
}

/// "Hours: read for the earlier version". A field may name one line of a list: "takes.charcoal".
fn surer(c: &Ctx, field: &str, mark: Mark) -> Said {
    let (list, one) = field.split_once('.').unwrap_or((field, ""));
    let what = c.facts().good(one).map_or_else(|| Arg::Phrase(Word::from(format!("recipe.field.{list}"))), Arg::Good);
    Said::new("recipe.surer").with(what).with(Arg::Phrase(Word::new(super::rules::mark_word(mark))))
}

/// The same written out, for the card of a way of making: of the way itself, and of its plant.
fn numbers(c: &Ctx, r: &facts::Recipe) -> El<Act> {
    let f = c.facts();
    let mut rows = vec![term(c.w("recipe.numbers"), TextLook::Faint, tip("recipe.numbers"))];
    let plant = r.plant.map(|p| (&f.builds[p], f.builds[p].mark, f.builds[p].told));
    let of = std::iter::once((None, r.mark, r.told)).chain(plant.map(|(b, mark, told)| (Some(b), mark, told)));
    for (build, mark, told) in of {
        if let Some(b) = build { rows.push(faint(c.say(&Said::new("recipe.numbers.plant").with(Arg::Name(c.names.key("build", &b.name)))))); }
        let word = super::rules::mark_word(mark);
        rows.push(term(c.w(word), TextLook::Small, tip(word)));
        let Some(t) = f.told.get(told as usize) else { continue };
        if let Some(text) = says_more(c, word, &t.source) { rows.push(faint(format!("{text}."))); }
        rows.extend(t.surer.iter().map(|(field, mark)| small(c.say(&surer(c, field, *mark)))));
    }
    column(2.0, rows)
}

/// Goods, the cheapest fuel that serves, wages, and power where a kilowatt hour costs so much,
/// for one measure. None if something it takes cannot be had in the town.
fn run_cost(c: &Ctx, town: TownId, recipe: RecipeId, kwh: f64) -> Option<f64> {
    let f = c.facts();
    let r = f.recipes.get(recipe)?;
    let each = r.makes.first()?.1.max(1e-9);
    let mut sum = 0.0;
    for (g, n) in &r.takes { sum += n * tool::price(c.sight, town, *g)?; }
    if r.heat_mj > 0.0 {
        let cheapest = r.fuels.iter().filter_map(|g| Some(tool::price(c.sight, town, *g)? / f.goods[*g].burns?.mj.max(1e-9))).min_by(f64::total_cmp)?;
        sum += r.heat_mj * cheapest;
    }
    for h in &r.hours { sum += h.hours * tool::hour(c.sight, town, h.trade)?; }
    sum += r.power_kwh.max(0.0) * kwh;
    if r.electric_kwh > 0.0 { sum += r.electric_kwh / 1000.0 * f.good("electricity").and_then(|g| tool::price(c.sight, town, g))?; }
    Some(sum / each)
}

/// What it is made from and what it goes into, each with its share. A click is a step.
fn steps(c: &Ctx, good: GoodId, o: &OfGood) -> El<Act> {
    let f = c.facts();
    // By the way that makes most of it, or else the first there is.
    let way = o.ways.first().map(|w| w.0).or_else(|| f.find.made_by.get(good).and_then(|l| l.first().copied()));
    let at = c.town().or_else(|| o.makers.first().map(|m| m.0));
    let from: Vec<(GoodId, f64, Option<f64>)> = way.map_or(Vec::new(), |r| {
        let r = &f.recipes[r];
        r.takes.iter().map(|(g, n)| (*g, n / r.makes[0].1.max(1e-9), at.and_then(|t| tool::price(c.sight, t, *g)))).collect()
    });
    let worth: f64 = from.iter().map(|x| x.1 * x.2.unwrap_or(0.0)).sum();
    let step = |g: GoodId, share: Option<f64>| {
        pair(pictured::good(c, g), share.map_or(El::Nothing, |s| small(c.num(s, Unit::Share))))
    };
    let mut left = vec![term(c.w("good.from"), TextLook::Heading, tip("good.from"))];
    left.extend(from.iter().map(|(g, n, p)| step(*g, p.map(|p| if worth > 0.0 { n * p / worth } else { 0.0 }))));
    if let Some(r) = way.map(|r| &f.recipes[r]) {
        // A fuel is burnt and not in it, so it stands by itself.
        if r.heat_mj > 0.0 && let Some(t) = at {
            let fuel = r.fuels.iter().filter_map(|g| Some((tool::price(c.sight, t, *g)? / f.goods[*g].burns?.mj.max(1e-9), *g))).min_by(|a, b| a.0.total_cmp(&b.0));
            if let Some((_, g)) = fuel { left.push(faint(c.w("good.burns"))); left.push(step(g, None)); }
        }
        if let Some(ore) = r.digs { left.push(faint(c.arg(Arg::Ore(ore)))); }
    }
    if left.len() == 1 { left.push(small(c.w("good.from_ground"))); }

    let mut right = vec![term(c.w("good.into"), TextLook::Heading, tip("good.into"))];
    let whole = o.used.max(o.into.iter().map(|x| x.1).sum());
    right.extend(o.into.iter().take(8).map(|(g, n)| step(*g, Some(n / whole.max(1e-9)))));
    // Where nothing is made of it now, what could be.
    if o.into.is_empty() {
        let mut could: Vec<GoodId> = f.find.used_by.get(good).into_iter().flatten().map(|r| f.recipes[*r].main()).filter(|g| *g != good).collect();
        could.sort_unstable();
        could.dedup();
        right.extend(could.into_iter().take(8).map(|g| step(g, None)));
    }
    for (w, _) in f.goods[good].serves.iter().take(3) {
        right.push(pictured::before(c, Thing::Want(*w), 17.0, El::Term { text: c.thing(Thing::Want(*w)), look: TextLook::Small, tip: tip(format!("want.{}", f.wants[*w].name)), act: Some(Act::Choose(Thing::Want(*w))) }));
    }
    column(4.0, vec![El::Rule, row(14.0, vec![fill(column(3.0, left)), fill(column(3.0, right))])])
}

/// The way of making a thing: what one run takes, who does the hours, where it is known and
/// used, and what can be changed about it.
pub(crate) fn recipe(c: &Ctx, id: RecipeId) -> El<Act> {
    let f = c.facts();
    let Some(r) = f.recipes.get(id) else { return El::Nothing };
    let main = r.main();
    let mut out = vec![
        title(c.thing(Thing::Recipe(id))),
        row(6.0, vec![small(c.w("recipe.makes")), pictured::good(c, main)]),
    ];
    if r.forbidden { out.push(El::Text { text: c.w("recipe.forbidden"), look: TextLook::Bad }); }
    let each = r.makes[0].1.max(1e-9);
    let goods = |word: &'static str, list: &[(GoodId, f64)]| -> El<Act> {
        if list.is_empty() { return El::Nothing; }
        let mut rows = vec![term(c.w(word), TextLook::Faint, tip(word))];
        rows.extend(list.iter().map(|(g, n)| pair(pictured::good(c, *g), small(c.names.amount(*g, n / each)))));
        column(2.0, rows)
    };
    let by_piece = matches!(f.goods[main].measure, facts::Measure::Piece);
    let one = if by_piece { Said::new("recipe.for_one").with(Arg::Good(main)) } else { Said::new("recipe.for_so_much").with(Arg::Name(c.names.amount(main, 1.0))).with(Arg::Good(main)) };
    out.push(faint(c.say(&one)));
    out.push(goods("recipe.takes", &r.takes));
    out.push(goods("recipe.beside", &r.makes[1..]));
    out.push(goods("recipe.wears", &r.wears));
    if !r.hours.is_empty() {
        let mut rows = vec![term(c.w("recipe.hours"), TextLook::Faint, tip("recipe.hours"))];
        rows.extend(r.hours.iter().map(|h| pair(pictured::before(c, Thing::Trade(h.trade), 17.0, El::Term { text: c.thing(Thing::Trade(h.trade)), look: TextLook::Body, tip: tip(format!("trade.{}", f.trades[h.trade].name)), act: Some(Act::Choose(Thing::Trade(h.trade))) }), small(c.num(h.hours / each, Unit::Hours)))));
        out.push(column(2.0, rows));
    }
    let mut facts = Vec::new();
    if r.heat_mj > 0.0 { facts.push(pair(term(c.w("recipe.heat"), TextLook::Small, tip("recipe.heat")), small(c.num(r.heat_c, Unit::Degrees)))); }
    if r.power_kwh + r.electric_kwh > 0.0 { facts.push(pair(term(c.w("recipe.power"), TextLook::Small, tip("recipe.power")), small(c.say(&Said::new("recipe.kwh").with(Arg::Number((r.power_kwh + r.electric_kwh) / each, Unit::OfGood)))))); }
    if r.water_m3 > 0.0 { facts.push(pair(term(c.w("recipe.water"), TextLook::Small, tip("recipe.water")), small(c.num(r.water_m3 / each, Unit::CubicMetres)))); }
    if let Some(p) = r.plant { facts.push(pair(term(c.w("recipe.plant"), TextLook::Small, tip("recipe.plant")), pictured::build(c, f, p, 17.0, term(c.arg(Arg::Build(p)), TextLook::Small, tip(format!("build.{}", f.builds[p].name)))))); }
    if let Some(o) = r.digs { facts.push(pair(small(c.w("recipe.digs")), term(c.arg(Arg::Ore(o)), TextLook::Small, tip(format!("ore.{}", f.ores[o].name))))); }
    out.push(column(3.0, facts));
    if !r.knows.is_empty() {
        out.push(term(c.w("recipe.knows"), TextLook::Faint, tip("recipe.knows")));
        out.push(column(2.0, r.knows.iter().map(|i| pair(pictured::before(c, Thing::Idea(*i), 17.0, El::Term { text: c.thing(Thing::Idea(*i)), look: TextLook::Body, tip: tips::idea(c, *i), act: Some(Act::ChooseIdea(*i)) }), faint(known_in(c, *i)))).collect()));
    }
    out.push(numbers(c, r));
    let users: Vec<El<Act>> = c.board().works.iter().filter(|(_, w)| w.site.is_some() && w.makes.iter().any(|m| m.recipe == id)).take(8).map(|(w, _)| super::maps::place_link(c, Thing::Works(w))).collect();
    if !users.is_empty() { out.push(faint(c.w("recipe.used_by"))); out.push(column(2.0, users)); }
    if let Some(card) = c.run.player.card(Thing::Recipe(id)) { out.push(cards::blocks(c, &card)); }
    column(8.0, out)
}

/// "in 12 of 40 towns".
pub(crate) fn known_in(c: &Ctx, idea: IdeaId) -> String {
    let b = c.board();
    let (mut n, mut all) = (0, 0);
    for (t, _) in b.towns_alive() { all += 1; if t.index() < b.known.rows() && b.knows(t, idea) { n += 1; } }
    c.say(&Said::new("known_in").with(Arg::Number(f64::from(n), Unit::Count)).with(Arg::Number(f64::from(all), Unit::Count)))
}
