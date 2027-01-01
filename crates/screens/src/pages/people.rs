//! How do people live? The groups with their number, work, wage and what it buys; the ages;
//! who marries when, what people die of, who came and who went; how well each want is met; and the machine that is nearest to taking over some of the
//! work.

use super::goods::{head, spare};
use super::timeline::{Wanted, graph};
use super::{Ctx, cards, pictured};
use crate::act::Act;
use crate::figures;
use crate::held::{self, Rank};
use crate::inks;
use crate::naming::{LIVINGS, lives_on};
use crate::parts::*;
use crate::tool;
use base::*;
use board::{LivesOn, Thing};
use facts::Task;
use record::At;
use std::collections::BTreeMap;
use std::sync::Arc;
use ui::{El, Table, TableRow, TextLook};

/// People who live in one way and know one trade, in the region or a town.
pub(crate) struct Kind {
    pub lives: LivesOn,
    pub trade: Option<TradeId>,
    pub heads: f64,
    pub at_work: f64,
    pub looking: f64,
    /// Pounds a year for each head, and pounds in the purse for each.
    pub income: f64,
    pub coin: f64,
    pub school: f64,
    /// Groups of this kind, the largest first.
    pub groups: Vec<(GroupId, f64)>,
}

/// Where people have their living from, each with the figure of the record that tells it for a head. The rent of the ground that a law shares out is none
/// of what is given to the poor: it goes to everybody alike.
pub(crate) const SOURCES: [(&str, &str); 6] = [
    ("people.income.wages", "income_wages"), ("people.income.sales", "income_business"), ("people.income.rents", "income_rent"), ("people.income.shares", "income_shares"),
    ("people.income.relief", "income_relief"), ("people.income.dividend", "income_dividend"),
];

pub(crate) struct Folk {
    pub kinds: Vec<Kind>,
    /// By age, in steps of five years: women and men.
    pub ages: Vec<[f64; 2]>,
    /// How well each want is met for each way of living, weighed by heads.
    pub met: Vec<[f64; board::LIVINGS.len()]>,
    pub heads: f64,
    /// Pounds a year of the whole, by where they come from ([`SOURCES`]).
    pub from: [f64; SOURCES.len()],
}

pub(crate) fn folk(c: &Ctx) -> Arc<Folk> {
    let town = c.town();
    c.run.worked.people.get(c.number, town.map_or(0, |t| u64::from(t.0) + 1), || work_out(c, town))
}

fn work_out(c: &Ctx, town: Option<TownId>) -> Folk {
    let b = c.board();
    let wants = c.facts().wants.len();
    let mut kinds: BTreeMap<(LivesOn, Option<TradeId>), Kind> = BTreeMap::new();
    let mut met = vec![[0.0f64; board::LIVINGS.len()]; wants];
    let mut lives = [0.0f64; board::LIVINGS.len()];
    let mut from = [0.0f64; SOURCES.len()];
    for (id, g) in b.groups.iter().filter(|(_, g)| g.gone.is_none() && town.is_none_or(|t| g.town == t)) {
        let heads = f64::from(g.women + g.men + g.children);
        if heads <= 0.0 { continue; }
        let k = kinds.entry((g.lives_on, g.trade)).or_insert_with(|| Kind { lives: g.lives_on, trade: g.trade, heads: 0.0, at_work: 0.0, looking: 0.0, income: 0.0, coin: 0.0, school: 0.0, groups: Vec::new() });
        k.heads += heads;
        k.at_work += f64::from(g.at_work);
        k.looking += f64::from(g.looking);
        k.income += f64::from(g.income.iter().map(|x| x.0).sum::<f32>()) * heads;
        k.coin += g.coin.to_f64();
        k.school += f64::from(g.school_years) * heads;
        k.groups.push((id, heads));
        for (n, x) in from.iter_mut().zip(g.income) { *n += x.to_f64().0 * heads; }
        let l = g.lives_on as usize;
        lives[l] += heads;
        for (m, w) in met.iter_mut().zip(&g.met) { m[l] += f64::from(*w).min(1.5) * heads; }
    }
    // The board has it in one sum with what the poor are given.
    let shared = c.ago(c.figure(&["income_dividend"], At::Region), 0).unwrap_or(0.0) * lives.iter().sum::<f64>();
    let (relief, dividend) = (from[4], shared.min(from[4]).max(0.0));
    (from[4], from[5]) = (relief - dividend, dividend);
    for m in &mut met { for (l, n) in m.iter_mut().enumerate() { if lives[l] > 0.0 { *n /= lives[l]; } } }
    let mut kinds: Vec<Kind> = kinds.into_values().collect();
    for k in &mut kinds {
        k.income /= k.heads;
        k.coin /= k.heads;
        k.school /= k.heads;
        k.groups.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    }
    let mut ages = vec![[0.0f64; 2]; 20];
    for (_, l) in b.living.iter().filter(|(t, _)| town.is_none_or(|x| x == *t)) {
        for (a, n) in ages.iter_mut().zip(&l.ages) { a[0] += f64::from(n[0]); a[1] += f64::from(n[1]); }
    }
    Folk { kinds, ages, met, heads: lives.iter().sum(), from }
}

/// What an hour of a trade is paid: in a town, or as the mean over the region.
fn wage(c: &Ctx, trade: TradeId) -> Option<f64> {
    match c.town() {
        Some(t) => tool::hour(c.sight, t, trade),
        None => c.ago(c.figure(figures::PRICE, At::Ware(c.facts().find.trade_ware[trade])), 0),
    }
}

/// An hour of the plainest work there is for hire, by which others are measured.
fn plain_wage(c: &Ctx) -> Option<f64> { c.facts().trades.ids().filter(|t| c.facts().trades[*t].school_years <= 0.0).filter_map(|t| wage(c, t)).min_by(f64::total_cmp) }

pub(crate) fn page(c: &Ctx) -> El<Act> {
    let f = folk(c);
    let tab = c.st.put("people.tab");
    let tabs = [("", "people.tab.groups"), ("wants", "people.tab.wants"), ("lives", "people.tab.lives"), ("ages", "people.tab.ages"), ("machines", "people.tab.machines")];
    let head_text = match c.town() { Some(t) => c.say(&Said::new("folk.of_town").with(Arg::Town(t))), None => c.w("folk.of_region") };
    let content = match tab {
        "wants" => scroll("people.wants", wants(c, &f)),
        "lives" => scroll("people.lives", lives(c)),
        "ages" => scroll("people.ages", ages(c, &f)),
        "machines" => scroll("people.machines", machines(c)),
        _ => groups(c, &f),
    };
    column(8.0, vec![
        row(8.0, vec![fill(heading(head_text)), body(c.num(f.heads, Unit::Count))]),
        choices("people.tabs", tabs.iter().map(|t| (c.w(t.1), Act::Put("people.tab".to_string(), t.0.to_string()), t.0 == tab)).collect()),
        fill(content),
    ])
}

// ---------------------------------------------------------------- groups

/// The name of a way of living with a picture before it.
fn same_wide(icon: ui::Icon) -> impl FnOnce(El<Act>) -> El<Act> { move |name| row(5.0, vec![pictured::plain(icon, 19.0), fill(name)]) }

fn kind_name(c: &Ctx, k: &Kind) -> String { k.trade.map_or_else(|| c.w(lives_on(k.lives)), |t| c.thing(Thing::Trade(t))) }

fn groups(c: &Ctx, f: &Folk) -> El<Act> {
    let table = id("people");
    let by = c.st.sorts.get(&table).copied().unwrap_or((1, true));
    let town = c.town();
    let real = town.and_then(|t| c.board().living.get(t)).map(|l| f64::from(l.real_wage)).or_else(|| c.ago(c.figure(figures::REAL_WAGE, At::Region), 0));
    let plain = plain_wage(c);
    // What its wage buys, beside a labourer of the first years at 1.
    let buys = |k: &Kind| Some(wage(c, k.trade?)? / plain? * real?);
    let mut names: Vec<(String, usize)> = f.kinds.iter().enumerate().map(|(n, k)| (kind_name(c, k), n)).collect();
    names.sort();
    let mut place = vec![0.0; f.kinds.len()];
    for (n, (_, k)) in names.iter().enumerate() { place[*k] = n as f64; }
    let ranked = f
        .kinds
        .iter()
        .enumerate()
        .map(|(n, k)| {
            let key = Key(k.lives as u64).and(k.trade.map_or(0, |t| u64::from(t.0) + 1));
            let v = match by.0 {
                0 => place[n],
                2 => k.trade.and_then(|t| wage(c, t)).unwrap_or(f64::NAN),
                3 => buys(k).unwrap_or(f64::NAN),
                4 => k.income,
                5 => if k.at_work + k.looking > 0.0 { k.looking / (k.at_work + k.looking) } else { f64::NAN },
                _ => k.heads,
            };
            Rank { key, by: v, row: (key, k) }
        })
        .collect();
    let of = town.map_or(0, |t| u64::from(t.0) + 1);
    let rows = c.st.orders.arrange(table, of, by, ranked);
    let heads = vec![
        head(c, "folk.who", 142.0, false, Some(Act::Sort(table, 0))),
        head(c, "term.people", 50.0, true, Some(Act::Sort(table, 1))),
        head(c, "term.wage", 42.0, true, Some(Act::Sort(table, 2))),
        spare(head(c, "folk.buys", 62.0, true, Some(Act::Sort(table, 3))), 4),
        spare(head(c, "folk.income", 54.0, true, Some(Act::Sort(table, 4))), 2),
        spare(head(c, "folk.idle", 54.0, true, Some(Act::Sort(table, 5))), 1),
    ];
    let dash = || "–".to_string();
    // A trade is followed by people who live in one way, nearly always. Only where it is not so
    // does the way have to stand beside it.
    let twice = |t: Option<TradeId>| t.is_some() && f.kinds.iter().filter(|k| k.trade == t).count() > 1;
    let rows = rows
        .into_iter()
        .map(|((key, k), moved)| {
            let idle = if k.at_work + k.looking > 0.0 { k.looking / (k.at_work + k.looking) } else { 0.0 };
            let act = k.groups.first().map(|g| Act::Choose(Thing::Group(g.0)));
            let word = lives_on(k.lives);
            let about = match k.trade { Some(t) => tip(format!("trade.{}", c.facts().trades[t].name)), None => tip(word) };
            TableRow {
                key,
                cells: vec![
                    k.trade.map_or_else(|| same_wide(c.icon(lives_on(k.lives))), |t| same_wide(c.icon(&format!("trade.{}", c.facts().trades[t].name))))(El::Term {
                        text: if twice(k.trade) { format!("{} · {}", kind_name(c, k), c.w(&format!("{word}.short"))) } else { kind_name(c, k) },
                        look: TextLook::Body,
                        tip: about.part("group.school", k.school, Unit::Years).part("group.coin", k.coin, Unit::Pounds).see(word),
                        act: k.trade.map(|t| Act::Choose(Thing::Trade(t))),
                    }),
                    body(c.st.words.short(k.heads, Unit::Count)),
                    small(k.trade.and_then(|t| wage(c, t)).map_or_else(dash, |w| c.st.words.short(w, Unit::PoundsAnHour))),
                    small(buys(k).map_or_else(dash, |b| c.num(b, Unit::Ratio))),
                    small(c.st.words.short(k.income, Unit::Pounds)),
                    if idle > 0.0 { El::Text { text: c.num(idle, Unit::Share), look: if idle > 0.1 { TextLook::Bad } else { TextLook::Small } } } else { faint("") },
                ],
                act,
                grey: false,
                moved,
                chosen: matches!(c.run.choice.place, Some(Thing::Group(g)) if k.groups.iter().any(|x| x.0 == g)),
            }
        })
        .collect();
    let above = vec![
        on_the_land(c),
        term(c.w("folk.from"), TextLook::Faint, tip("folk.from")),
        bar(f.from.iter().enumerate().map(|(i, n)| (*n, inks::part(i), Some(tip(SOURCES[i].0).number(*n, Unit::PoundsAYear)))).collect(), 10.0),
    ];
    super::over_a_list(c, "people.groups", above, El::Table(Table { id: held::name(table, of, by), heads, rows, row_high: 25.0 }))
}

/// How many are out of the fields: by what people are called, and by what they do all day, which is not the same.
fn on_the_land(c: &Ctx) -> El<Act> {
    let at = c.town().map_or(At::Region, At::Town);
    let mut out: Vec<El<Act>> = [("measure.land_people_share", "land_people_share", Unit::Share), ("measure.land_hours_share", "land_hours_share", Unit::Share), ("measure.feeds", "feeds", Unit::Ratio)]
        .into_iter()
        .filter_map(|(word, key, unit)| Some(pair(term(c.w(word), TextLook::Body, tip(word)), El::Text { text: c.num(c.ago(c.figure(&[key], at), 0)?, unit), look: TextLook::Number })))
        .collect();
    if out.is_empty() { return El::Nothing; }
    out.push(small(c.w("folk.land_counts")));
    column(2.0, out)
}

// ---------------------------------------------------------------- wants

/// Each want against each way of living: how full the bar is says how well it is met.
fn wants(c: &Ctx, f: &Folk) -> El<Act> {
    const NAME: f32 = 104.0;
    let short = |l: LivesOn| c.w(&format!("{}.short", lives_on(l)));
    // Where there is no room for all, the ways by which most people live.
    let many = |l: LivesOn| f.kinds.iter().filter(|k| k.lives == l).map(|k| k.heads).sum::<f64>();
    let (so_many, cell) = super::columns_beside(c, NAME, &LIVINGS.map(short));
    let mut ways = LIVINGS.to_vec();
    ways.sort_by(|a, b| many(*b).total_cmp(&many(*a)));
    let ways = &ways[..so_many.min(ways.len())];
    let mut heads = vec![wide(NAME, El::Nothing)];
    heads.extend(LIVINGS.iter().filter(|l| ways.contains(l)).map(|l| wide(cell, term(short(*l), TextLook::Faint, tip(lives_on(*l))))));
    let mut out = vec![term(c.w("folk.wants"), TextLook::Heading, tip("folk.wants")), row(4.0, heads)];
    for (w, want) in c.facts().wants.iter() {
        let met = f.met.get(w.index()).copied().unwrap_or_default();
        let name = El::Term { text: c.thing(Thing::Want(w)), look: TextLook::Body, tip: tip(format!("want.{}", want.name)), act: Some(Act::Choose(Thing::Want(w))) };
        let mut kids = vec![wide(NAME, pictured::filled(c, Thing::Want(w), 19.0, name))];
        // Nothing stands under a way of living that nobody here has, and less than one in a
        // hundred is as good as nothing.
        kids.extend(met.iter().zip(LIVINGS).filter(|(_, l)| ways.contains(l)).map(|(m, l)| {
            if !f.kinds.iter().any(|k| k.lives == l) { return wide(cell, El::Nothing); }
            let said = if *m < 0.005 { "0%".to_string() } else { c.num((m * 100.0).round() / 100.0, Unit::Share) };
            wide(cell, column(0.0, vec![gauge(*m, if *m < 0.5 { inks::falls() } else { inks::part(2) }, 7.0), faint(said)]))
        }));
        out.push(row(4.0, kids));
    }
    if let Some(figure) = c.figure(figures::HUNGRY, c.town().map_or(At::Region, At::Town)) {
        out.push(term(c.w("term.hungry"), TextLook::Heading, tip("term.hungry")));
        out.push(El::Graph { graph: graph(c, vec![Wanted { name: c.w("term.hungry"), figure, ink: inks::falls(), behind: false }], c.run.span, false), high: 90.0, pick: Some(|d| Act::ChooseDay(Some(d))) });
    }
    column(5.0, out)
}

// ---------------------------------------------------------------- lives

/// Who marries when, how many children they have, what people die of, and who came and went in
/// the last year: of a town, or of all of them together.
fn lives(c: &Ctx) -> El<Act> {
    let town = c.town();
    let (mut people, mut turns, mut dead) = (0.0f64, [0.0f64; board::TURNS], [0.0f64; board::DIES_OF.len()]);
    // Share with a man, widows, age, children to a woman, wish, cost of a child, plans.
    let mut homes = [0.0f64; 7];
    for (_, l) in c.board().living.iter().filter(|(t, _)| town.is_none_or(|x| x == *t)) {
        let n: f64 = l.ages.iter().flatten().map(|n| f64::from(*n)).sum();
        people += n;
        for (all, x) in turns.iter_mut().zip(l.in_a_year) { *all += x.to_f64().0; }
        for (all, x) in dead.iter_mut().zip(l.dead_of) { *all += x.to_f64().0; }
        let h = l.homes;
        for (all, x) in homes.iter_mut().zip([h.wed, h.widows, h.wed_at, h.born, h.wish, h.child_costs, h.plans]) { *all += f64::from(x) * n; }
    }
    if people <= 0.0 { return column(5.0, vec![faint(c.w("folk.nobody"))]); }
    for x in &mut homes { *x /= people; }
    let [wed, widows, wed_at, born, wish, costs, plans] = homes;
    let [births, deaths, came, left, landed, sailed, back, by_road, _] = turns;
    let thousand = |n: f64| c.num(n / people, Unit::ShareAYear);
    let fact = |word: &'static str, value: String| pair(term(c.w(word), TextLook::Body, tip(word)), El::Text { text: value, look: TextLook::Number });
    let mut out = vec![
        term(c.w("people.card.homes"), TextLook::Heading, tip("people.card.why_wed")),
        fact("people.card.wed", c.num(wed, Unit::Share)),
        fact("people.card.wed_at", c.num(wed_at, Unit::Years)),
    ];
    if widows > 0.005 { out.push(fact("people.card.widows", c.num(widows, Unit::Share))); }
    out.push(fact("people.card.born", c.num(born, Unit::Ratio)));
    out.push(fact("people.card.wish", c.num(wish, Unit::Ratio)));
    out.push(fact("people.card.child_costs", c.num(costs, Unit::Share)));
    out.push(fact("people.card.plans", c.num(plans, Unit::Share)));
    out.push(fact("measure.births", thousand(births)));

    out.push(term(c.w("people.card.deaths"), TextLook::Heading, tip("people.card.dies_of")));
    out.push(fact("people.card.died", thousand(deaths)));
    let all: f64 = dead.iter().sum::<f64>().max(1e-9);
    let mut of: Vec<(&str, f64)> = board::DIES_OF.iter().copied().zip(dead).filter(|d| d.1 / all >= 0.001).collect();
    of.sort_by(|a, b| b.1.total_cmp(&a.1));
    let most = of.first().map_or(1.0, |d| d.1).max(1e-9);
    for (cause, n) in of {
        let key = format!("dies_of.{cause}");
        out.push(row(6.0, vec![
            wide(150.0, term(c.w(&key), TextLook::Body, tip(key).number(n, Unit::Count))),
            fill(gauge(n / most, inks::falls(), 8.0)),
            wide(44.0, small(c.num(n / all, Unit::Share))),
        ]));
    }

    out.push(term(c.w("people.card.comings"), TextLook::Heading, tip("people.card.came")));
    let kin_back = back.min(came);
    let rows = [
        ("people.came.better", came - kin_back - by_road, true), ("people.came.back", back, true), ("people.came.by_road", by_road, true),
        ("people.came.settlers", landed - (back - kin_back), true), ("people.left.towns", left - sailed, false), ("people.left.by_ship", sailed, false),
    ];
    let most = rows.iter().map(|r| r.1).fold(1.0, f64::max);
    for (word, n, came) in rows.into_iter().filter(|r| r.1 >= 0.5) {
        out.push(row(6.0, vec![wide(150.0, body(c.w(word))), fill(gauge(n / most, if came { inks::part(2) } else { inks::part(0) }, 8.0)), wide(44.0, small(c.st.words.short(n.round(), Unit::Count)))]));
    }

    let at = town.map_or(At::Region, At::Town);
    if let (Some(b), Some(d)) = (c.figure(figures::BIRTHS, at), c.figure(figures::DEATHS, at)) {
        out.push(term(c.w("people.lives.graph"), TextLook::Heading, tip("measure.births")));
        let lines = vec![Wanted { name: c.w("measure.births"), figure: b, ink: inks::part(2), behind: false }, Wanted { name: c.w("measure.deaths"), figure: d, ink: inks::falls(), behind: false }];
        out.push(El::Graph { graph: graph(c, lines, c.run.span, false), high: 96.0, pick: Some(|d| Act::ChooseDay(Some(d))) });
    }
    for (word, names) in [("measure.born_to", figures::BORN_TO), ("measure.wed_at", figures::WED_AT)] {
        if let Some(figure) = c.figure(names, at) {
            out.push(term(c.w(word), TextLook::Heading, tip(word)));
            out.push(El::Graph { graph: graph(c, vec![Wanted { name: c.w(word), figure, ink: inks::navy(), behind: false }], c.run.span, false), high: 84.0, pick: Some(|d| Act::ChooseDay(Some(d))) });
        }
    }
    column(3.0, out)
}

// ---------------------------------------------------------------- ages

/// Who is young, and who is old? Women to the left and men to the right.
fn ages(c: &Ctx, f: &Folk) -> El<Act> {
    let most = f.ages.iter().flatten().copied().fold(1.0, f64::max);
    let mut out = vec![row(8.0, vec![wide(40.0, El::Nothing), fill(row(0.0, vec![spring(), small(c.w("group.women"))])), fill(small(c.w("group.men")))])];
    for (n, [women, men]) in f.ages.iter().enumerate().rev() {
        let from = n * 5;
        let about = tip("folk.age").part("group.women", *women, Unit::Count).part("group.men", *men, Unit::Count);
        out.push(row(6.0, vec![wide(40.0, term(format!("{from}–{}", from + 4), TextLook::Faint, about)), fill(back(*women / most, inks::part(4))), fill(gauge(*men / most, inks::part(0), 9.0))]));
    }
    let at = c.town().map_or(At::Region, At::Town);
    for (word, names) in [("term.lives_to", figures::LIVES_TO), ("term.schooled", figures::SCHOOLED)] {
        if let Some(figure) = c.figure(names, at) {
            out.push(term(c.w(word), TextLook::Heading, tip(word)));
            out.push(El::Graph { graph: graph(c, vec![Wanted { name: c.w(word), figure, ink: inks::navy(), behind: false }], c.run.span, false), high: 84.0, pick: Some(|d| Act::ChooseDay(Some(d))) });
        }
    }
    column(2.0, out)
}

/// A bar that grows to the left.
fn back(share: f64, ink: inks::Ink) -> El<Act> {
    let s = share.clamp(0.0, 1.0) as f32;
    El::Bar { parts: vec![(1.0 - s, inks::pale(), None), (s, ink, None)], high: 9.0 }
}

// ---------------------------------------------------------------- machines

pub(crate) fn task_word(t: Task) -> &'static str {
    match t {
        Task::Hauling => "task.hauling",
        Task::Tending => "task.tending",
        Task::Clerking => "task.clerking",
        Task::Judging => "task.judging",
        Task::BeingThere => "task.being_there",
    }
}

/// A machine beside the hands it could stand in for.
pub(crate) struct Machine {
    pub helper: usize,
    pub trade: TradeId,
    /// Pounds for what an hour of hands does.
    pub costs: f64,
    pub wage: f64,
    pub known: bool,
    /// Of what it can do in an hour, the part that people here get out of it so far.
    pub does: f64,
}

/// The machine that is nearest to taking over some of a trade's work: the one whose hour
/// costs least beside the wage. "For any piece of work there is a machine that could do it,
/// at some cost, and the wage cannot stay above that" (design page 2). Reckoned from the
/// prices on the board: the machine worn over its life, its upkeep, fuel, power and minding. One that people here
/// know how to use goes before any that nobody does.
pub(crate) fn nearest_machine(c: &Ctx, town: Option<TownId>, trade: Option<TradeId>) -> Option<Machine> {
    let town = town.or_else(|| c.board().towns_alive().max_by_key(|(_, t)| t.people).map(|t| t.0))?;
    machines_for(c, town, trade).into_iter().min_by(|a, b| b.known.cmp(&a.known).then((a.costs / a.wage).total_cmp(&(b.costs / b.wage))))
}

/// For each trade the cheapest that people know, and the cheapest that nobody here knows yet.
fn machines_for(c: &Ctx, town: TownId, only: Option<TradeId>) -> Vec<Machine> {
    let f = c.facts();
    let mut best: BTreeMap<(TradeId, bool), Machine> = BTreeMap::new();
    let kwh = tool::power(c.sight, town, &tool::IN_A_WORKS);
    let novice = super::rules::given(c, "cost::given::NOVICE").unwrap_or(1.0).max(1.0);
    for (n, h) in f.helpers.iter().enumerate() {
        let Some(at_best) = machine_hour(c, town, h, kwh) else { continue };
        let used_to_it = practice(c, town, h, novice);
        // Where nobody knows it yet, it is shown as it would be once it is learnt.
        let (known, does) = (used_to_it.is_some(), used_to_it.unwrap_or(1.0));
        let costs = at_best / does;
        for (t, trade) in f.trades.iter().filter(|(t, _)| only.is_none_or(|o| o == *t)) {
            let named = h.trades.contains(&t);
            let any = h.trades.is_empty() && h.recipes.is_empty() && trade.usual_for.contains(&h.task);
            // What the law keeps for people no machine is near to taking.
            if (!named && !any) || c.board().effects.keeps(town, &trade.name, Some(h.task)) { continue; }
            let Some(wage) = tool::hour(c.sight, town, t) else { continue };
            let better = best.get(&(t, known)).is_none_or(|b| costs / wage < b.costs / b.wage);
            if better { best.insert((t, known), Machine { helper: n, trade: t, costs, wage, known, does }); }
        }
    }
    best.into_values().collect()
}

/// Of what a machine can do in an hour, the part that people of a town get out of it. Where an
/// idea of it is young it does less for the same coal, minder and wear. `cost` reckons so for
/// everybody who weighs buying one, and a page that did not would show machines that pay and
/// that nobody buys. None where nobody there knows how.
fn practice(c: &Ctx, town: TownId, h: &facts::Helper, novice: f64) -> Option<f64> {
    let known = &c.board().known;
    let skill = |i: &IdeaId| if town.index() < known.rows() { f64::from(known[(town, *i)].skill) } else { 0.0 };
    let least = h.knows.iter().map(skill).fold(1.0, f64::min);
    (least > 0.0).then(|| maths::pow(novice, least - 1.0))
}

/// Pounds for what one hour of hands would do, where a kilowatt hour costs so much, with
/// people who know the machine as well as anybody can. None where it is not to be had.
fn machine_hour(c: &Ctx, town: TownId, h: &facts::Helper, kwh: f64) -> Option<f64> {
    let price = tool::price(c.sight, town, h.good)?;
    let mut hour = price / h.life_hours.max(1.0) * (1.0 + h.upkeep_share);
    for (g, n) in &h.burns { hour += n * tool::price(c.sight, town, *g).or(c.facts().is_kit(*g).then_some(0.0))?; }
    hour += h.power_kwh.max(0.0) * kwh;
    for m in &h.minding { hour += m.hours * tool::hour(c.sight, town, m.trade)?; }
    Some(hour / h.does_hours.max(1e-6))
}

pub(crate) fn machine_line(c: &Ctx, m: &Machine) -> El<Act> {
    let h = &c.facts().helpers[m.helper];
    let near = m.costs / m.wage;
    let known = match m.known {
        false => Said::new("machine.unknown"),
        true if m.does < 0.995 => Said::new("machine.young").with(Arg::Number(m.does, Unit::Share)),
        true => Said::new("machine.known"),
    };
    let about = tip("machine.nearest")
        .part("machine.hour", m.costs, Unit::PoundsAnHour)
        .part("machine.wage", m.wage, Unit::PoundsAnHour)
        .says(known);
    column(1.0, vec![
        row(6.0, vec![
            fill(term(c.names.key("helper", &h.name), TextLook::Body, about)),
            cards::thing_link(c, Thing::Good(h.good)),
            wide(44.0, El::Text { text: c.num(near, Unit::Ratio), look: if near < 1.0 && m.known { TextLook::Bad } else { TextLook::Number } }),
        ]),
        // Red is for what owners will buy, and nobody buys what no one here can work.
        if m.known { gauge(1.0 / near.max(1.0), if near < 1.0 { inks::falls() } else { inks::navy() }, 5.0) } else { faint(c.w("machine.unknown")) },
    ])
}

fn machines(c: &Ctx) -> El<Act> {
    let Some(town) = c.town().or_else(|| c.board().towns_alive().max_by_key(|(_, t)| t.people).map(|t| t.0)) else { return El::Nothing };
    let mut list = machines_for(c, town, None);
    list.sort_by(|a, b| (a.costs / a.wage).total_cmp(&(b.costs / b.wage)).then(a.trade.cmp(&b.trade)));
    let (known, unknown): (Vec<Machine>, Vec<Machine>) = list.into_iter().partition(|m| m.known);
    let one = |m: &Machine| column(1.0, vec![cards::thing_link(c, Thing::Trade(m.trade)), machine_line(c, m)]);
    let mut out = vec![term(c.w("machine.nearest"), TextLook::Heading, tip("machine.nearest")), faint(c.say(&Said::new("machine.at_prices").with(Arg::Town(town))))];
    if known.is_empty() { out.push(small(c.w("machine.none"))); }
    out.extend(known.iter().take(20).map(one));
    if !unknown.is_empty() { out.push(fold("machines.unknown", term(c.w("machine.not_yet"), TextLook::Body, tip("machine.not_yet")), false, column(7.0, unknown.iter().take(20).map(one).collect()))); }
    column(7.0, out)
}
