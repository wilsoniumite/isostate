//! Who owns, who owes, and what does waiting earn? The year's making as wages, rent and
//! return; purses by way of living; what each bank holds, lends and asks; the largest firms
//! and those that failed.

use super::goods::{head, spare};
use super::timeline::{Wanted, graph};
use super::{Ctx, cards, people};
use crate::act::Act;
use crate::figures;
use crate::held::{self, Rank};
use crate::inks;
use crate::naming::{LIVINGS, lives_on, snake};
use crate::parts::*;
use base::*;
use board::{Thing, What};
use record::At;
use ui::{El, Table, TableRow, TextLook};

/// From this part of all the coin on the page says that much of it lies still. Up to a sixth are the weeks' wages that every house has in hand. A word for the reader, and nothing goes by it.
const STUCK: f64 = 0.2;

/// The purses, and what lies in them.
pub(crate) struct Sums {
    /// Coin in the purses of people, firms, banks, councils and the state.
    pub purses: Vec<(String, f64)>,
    /// What of that has not gone out for a year, but for families and banks, the most first; and all the coin there is.
    pub still: Vec<(String, f64)>,
    pub all: f64,
    pub lent: f64,
    pub saved: f64,
}

/// What coin was paid for, by the name of its reason: "wages", "public_pay". A purchase says
/// what was bought as well, and that is left off.
pub(crate) fn why(reason: &impl std::fmt::Debug) -> String { snake(&format!("{reason:?}")) }

fn work_out(c: &Ctx) -> Sums {
    let b = c.board();
    let mut purses: Vec<(String, f64)> = LIVINGS.iter().map(|l| (lives_on(*l).to_string(), b.groups.rows().iter().filter(|g| g.gone.is_none() && g.lives_on == *l).map(|g| g.coin.to_f64()).sum())).collect();
    // In whose hands all the rest is, and what of it nobody has touched for a year.
    let others = || board::Whose::ALL.into_iter().filter(|w| !matches!(w, board::Whose::Families | board::Whose::Banks));
    purses.extend(others().map(|w| (format!("measure.coin_{}", w.name()), b.lies[w].coin.to_f64())));
    purses.push(("money.banks".to_string(), b.banks.rows().iter().filter(|x| x.gone.is_none()).map(|x| x.till.to_f64()).sum()));
    let mut still: Vec<(String, f64)> = others().map(|w| (format!("measure.coin_{}", w.name()), b.lies[w].still.to_f64())).filter(|s| s.1 >= 1.0).collect();
    still.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    let banks = || b.banks.rows().iter().filter(|x| x.gone.is_none());
    Sums { purses, still, all: b.lies.all(), lent: banks().map(|x| x.lent.to_f64()).sum(), saved: banks().map(|x| x.owes_savers.to_f64()).sum() }
}

pub(crate) fn page(c: &Ctx) -> El<Act> {
    let tab = c.st.put("money.tab");
    let tabs = [("", "money.tab.income"), ("banks", "money.tab.banks"), ("firms", "money.tab.firms"), ("works", "money.tab.works"), ("failed", "money.tab.failed")];
    let content = match tab {
        "banks" => banks(c),
        "firms" => firms(c),
        "works" => super::works_list::page(c),
        "failed" => scroll("money.failed", failed(c)),
        _ => scroll("money.income", income(c)),
    };
    column(8.0, vec![
        row(8.0, vec![fill(heading(c.w("page.money"))), tipped(c.w("figures"), Act::Show(crate::act::Side::Figures), tip("figures"))]),
        choices("money.tabs", tabs.iter().map(|t| (c.w(t.1), Act::Put("money.tab".to_string(), t.0.to_string()), t.0 == tab)).collect()),
        fill(content),
    ])
}

/// Parts of a whole, each with its ink, its name and its number.
fn legend(c: &Ctx, parts: &[(String, f64)], unit: Unit) -> Vec<El<Act>> {
    let whole: f64 = parts.iter().map(|p| p.1.max(0.0)).sum();
    parts
        .iter()
        .enumerate()
        .map(|(i, (word, n))| {
            pair(
                row(6.0, vec![wide(10.0, El::Bar { parts: vec![(1.0, inks::part(i), None)], high: 10.0 }), term(c.w(word), TextLook::Body, tip(word.clone()).number(*n, unit))]),
                row(0.0, vec![small(c.num(*n, unit)), right(46.0, faint(c.num(n / whole.max(1e-9), Unit::Share)))]),
            )
        })
        .collect()
}
fn whole_bar(parts: &[(String, f64)], unit: Unit) -> El<Act> { bar(parts.iter().enumerate().map(|(i, p)| (p.1, inks::part(i), Some(tip(p.0.clone()).number(p.1, unit)))).collect(), 12.0) }

fn income(c: &Ctx) -> El<Act> {
    let s = c.run.worked.money.get(c.number, 0, || work_out(c));
    let folk = people::folk(c);
    // Each has its ink from the list, so that the chart below has the same.
    let made: Vec<(String, f64)> = people::SOURCES.iter().zip(folk.from).map(|(w, n)| (w.0.to_string(), n)).filter(|p| p.1 > 0.0 || p.0 != "people.income.dividend").collect();
    let town = c.town();
    let mut out = vec![term(match town { Some(t) => c.say(&Said::new("money.of_town").with(Arg::Town(t))), None => c.w("money.made") }, TextLook::Heading, tip("money.made")), whole_bar(&made, Unit::PoundsAYear)];
    out.extend(legend(c, &made, Unit::PoundsAYear));
    // How the shares have moved, laid on one another.
    let at = town.map_or(At::Region, At::Town);
    let mut g = graph(c, Vec::new(), c.run.span, false);
    for (i, (word, k)) in people::SOURCES.iter().enumerate() {
        let Some(f) = c.figure(&[*k], at) else { continue };
        // Where no law ever shared the rent out there is nothing to show of it.
        if *k == "income_dividend" && c.line(f).iter().all(|p| p.1.is_none_or(|v| v <= 0.0)) { continue; }
        g.lines.push(ui::GraphLine { name: c.w(word), points: (*c.drawn(f, c.run.span)).clone(), colour: inks::part(i), dashed: false, faint: false, wide: 1.0 });
    }
    if !g.lines.is_empty() {
        g.stacked = true;
        g.unit = Some(Unit::Share);
        out.push(El::Graph { graph: g, high: 110.0, pick: Some(|d| Act::ChooseDay(Some(d))) });
    }
    if town.is_none() {
        let purses: Vec<(String, f64)> = s.purses.iter().filter(|p| p.1 >= 1.0).cloned().collect();
        out.push(El::Rule);
        out.push(term(c.w("money.purses"), TextLook::Heading, tip("money.purses")));
        out.push(whole_bar(&purses, Unit::Pounds));
        out.extend(legend(c, &purses, Unit::Pounds));
        // What of it lies still, by whose it is. In a sound country it is little.
        let stuck: f64 = s.still.iter().map(|p| p.1).sum();
        out.push(El::Rule);
        out.push(term(c.w("money.still"), TextLook::Heading, tip("money.still").number(stuck, Unit::Pounds)));
        out.push(small(c.say(&Said::new(if stuck > STUCK * s.all { "money.still.much" } else { "money.still.little" }).with(Arg::Number(stuck / s.all.max(1.0), Unit::Share)))));
        out.extend(s.still.iter().map(|(word, n)| {
            let key = word.replacen("coin_", "still_", 1);
            pair(term(c.w(word), TextLook::Body, tip(key).number(*n, Unit::Pounds)), row(0.0, vec![small(c.num(*n, Unit::Pounds)), right(46.0, faint(c.num(n / s.all.max(1e-9), Unit::Share)))]))
        }));
        out.push(El::Rule);
        out.push(pair(term(c.w("bank.lent"), TextLook::Body, tip("bank.lent").figure(c.figure(figures::LENT, At::Region))), body(c.num(s.lent, Unit::Pounds))));
        out.push(pair(term(c.w("bank.savers"), TextLook::Body, tip("bank.savers").figure(c.figure(figures::DEPOSITS, At::Region))), body(c.num(s.saved, Unit::Pounds))));
        out.push(pair(term(c.w("measure.dearer"), TextLook::Body, tip("measure.dearer").figure(c.figure(&["dearer"], At::Region))), body(c.num(f64::from(c.board().dearer), Unit::ShareAYear))));
    }
    column(4.0, out)
}

fn banks(c: &Ctx) -> El<Act> {
    let table = id("banks");
    let by = c.st.sorts.get(&table).copied().unwrap_or((1, true));
    let b = c.board();
    let ranked = b
        .banks
        .iter()
        // Every town has an attorney. The list is of those who take savings, and those who still owe them.
        .filter(|(_, x)| x.gone.is_none() && x.door != board::Door::Notary)
        .map(|(id, x)| {
            let v = match by.0 {
                0 => f64::from(x.town.0),
                2 => x.owes_savers.to_f64(),
                3 => f64::from(x.pays),
                4 => f64::from(x.asks[0]),
                5 => f64::from(x.asks[1]),
                _ => x.lent.to_f64(),
            };
            Rank { key: x.key, by: v, row: (id, x) }
        })
        .collect();
    let rows = c.st.orders.arrange(table, 0, by, ranked);
    if rows.is_empty() { return small(c.w("money.no_banks")); }
    let heads = vec![
        head(c, "kind.bank", 106.0, false, Some(Act::Sort(table, 0))),
        head(c, "bank.lent", 72.0, true, Some(Act::Sort(table, 1))),
        spare(head(c, "bank.savers", 72.0, true, Some(Act::Sort(table, 2))), 2),
        spare(head(c, "bank.pays", 54.0, true, Some(Act::Sort(table, 3))), 1),
        head(c, "bank.asks", 46.0, true, Some(Act::Sort(table, 4))),
        spare(head(c, "bank.asks_venture", 54.0, true, Some(Act::Sort(table, 5))), 3),
    ];
    // Nought: it pays nothing, or lends to nobody.
    let share = |n: f32| if n > 0.0 { small(c.st.words.short(f64::from(n), Unit::Share)) } else { faint("–".to_string()) };
    let rows = rows
        .into_iter()
        .map(|((id, x), moved)| TableRow {
            key: x.key,
            cells: vec![
                El::Text { text: c.thing(Thing::Town(x.town)), look: if x.serves() { TextLook::Body } else { TextLook::Bad } },
                body(c.st.words.short(x.lent.to_f64(), Unit::Pounds)),
                small(c.st.words.short(x.owes_savers.to_f64(), Unit::Pounds)),
                share(x.pays),
                share(x.asks[0]),
                share(x.asks[1]),
            ],
            act: Some(Act::Choose(Thing::Bank(id))),
            grey: !x.serves(),
            moved,
            chosen: c.run.choice.place == Some(Thing::Bank(id)),
        })
        .collect();
    let mut out = Vec::new();
    // How much of what people pay with is paper.
    let notes: Coin = b.banks.rows().iter().filter(|x| x.gone.is_none()).map(|x| x.notes).sum();
    out.push(super::card_things::fact(c, "money.notes", notes.to_f64(), Unit::Pounds));
    // What waiting earns, over the years: to savers, and from those who borrow.
    let mut lines = Vec::new();
    for (i, (k, w)) in [("savings_rate", "bank.pays"), ("loan_rate", "bank.asks"), ("venture_rate", "bank.asks_venture")].iter().enumerate() {
        if let Some(figure) = c.figure(&[*k], At::Region) { lines.push(Wanted { name: c.w(w), figure, ink: inks::part(i), behind: false }); }
    }
    if !lines.is_empty() { out.push(El::Graph { graph: graph(c, lines, c.run.span, false), high: 110.0, pick: Some(|d| Act::ChooseDay(Some(d))) }); }
    // A bank that lends no more leaves the mean and does not move it, so beside the rates stands how many still ask one, and how much is lent.
    let at = |key: &str| c.figure(&[key], At::Region);
    let now = |key: &str| c.ago(at(key), 0).unwrap_or(0.0);
    let open = now("banks_open");
    for (key, many) in [("banks_lend", now("banks_lend")), ("banks_venture", now("banks_venture"))] {
        let said = if many > 0.0 { Said::new("money.so_many_of").with(Arg::Number(many, Unit::Count)).with(Arg::Number(open, Unit::Count)) } else { Said::new("money.nobody_lends") };
        out.push(pair(term(c.w(&format!("measure.{key}")), TextLook::Body, tip(format!("measure.{key}")).figure(at(key))), El::Text { text: c.say(&said), look: if many > 0.0 { TextLook::Number } else { TextLook::Bad } }));
    }
    let shut = now("savings_shut");
    if shut >= 1.0 { out.push(pair(term(c.w("measure.savings_shut"), TextLook::Body, tip("measure.savings_shut").figure(at("savings_shut"))), El::Text { text: c.num(shut, Unit::Pounds), look: TextLook::Bad })); }
    out.push(pair(term(c.w("measure.lent_anew"), TextLook::Body, tip("measure.lent_anew").figure(at("lent_anew"))), El::Text { text: c.num(now("lent_anew"), Unit::PoundsAYear), look: TextLook::Number }));
    super::over_a_list(c, "money.banks", out, El::Table(Table { id: held::name(table, 0, by), heads, rows, row_high: 24.0 }))
}

fn firms(c: &Ctx) -> El<Act> {
    let table = id("firms");
    let by = c.st.sorts.get(&table).copied().unwrap_or((1, true));
    let town = c.town();
    let ranked: Vec<Rank<_>> = c
        .board()
        .firms
        .iter()
        .filter(|(_, f)| f.gone.is_none() && town.is_none_or(|t| f.home == t))
        .map(|(id, f)| {
            let v = match by.0 {
                0 => f64::from(f.founded.0),
                2 => super::card_things::profit(c, f),
                3 => f.owes.to_f64(),
                4 => f.works.len() as f64,
                _ => f.worth.to_f64(),
            };
            Rank { key: f.key, by: v, row: (id, f) }
        })
        .collect();
    let of = town.map_or(0, |t| u64::from(t.0) + 1);
    let mut rows = c.st.orders.arrange(table, of, by, ranked);
    // The smallest thousands say nothing and cost time.
    rows.truncate(300);
    let heads = vec![
        head(c, "kind.firm", 148.0, false, Some(Act::Sort(table, 0))),
        head(c, "firm.worth", 72.0, true, Some(Act::Sort(table, 1))),
        head(c, "term.earns", 72.0, true, Some(Act::Sort(table, 2))),
        spare(head(c, "firm.owes", 64.0, true, Some(Act::Sort(table, 3))), 2),
        spare(head(c, "firm.so_many", 46.0, true, Some(Act::Sort(table, 4))), 1),
    ];
    let short = |x: Coin| c.st.words.short(x.to_f64(), Unit::Pounds);
    let rows = rows
        .into_iter()
        .map(|((id, f), moved)| TableRow {
            key: f.key,
            cells: vec![
                // With a town chosen all of them are at home there.
                if town.is_some() { body(c.thing(Thing::Firm(id))) } else { column(0.0, vec![body(c.thing(Thing::Firm(id))), faint(c.thing(Thing::Town(f.home)))]) },
                body(short(f.worth)),
                { let earns = super::card_things::profit(c, f); El::Text { text: c.st.words.short(earns, Unit::Pounds), look: if earns >= 0.0 { TextLook::Small } else { TextLook::Bad } } },
                small(short(f.owes)),
                small(f.works.len().to_string()),
            ],
            act: Some(Act::Choose(Thing::Firm(id))),
            grey: false,
            moved,
            chosen: c.run.side == Some(crate::act::Side::Thing(Thing::Firm(id))),
        })
        .collect();
    El::Table(Table { id: held::name(table, of, by), heads, rows, row_high: if town.is_some() { 25.0 } else { 37.0 } })
}

/// Who could not pay in the last twelve months: those that are news by themselves, the largest first, and all the others together.
pub(crate) struct Failed {
    large: Vec<board::Happening>,
    /// Debtors whose lenders lost a little, and pounds of it; and dealers who gave up.
    small: (f64, f64),
    dealers: f64,
}

impl Failed {
    fn of(record: &record::Record, to: Day) -> Failed {
        const KEPT: usize = 60;
        let mut out = Failed { large: Vec::new(), small: (0.0, 0.0), dealers: 0.0 };
        let count = |h: &board::Happening| h.said.args.iter().find_map(|a| if let Arg::Number(n, Unit::Count) = a { Some(*n) } else { None }).unwrap_or(1.0);
        let coin = |h: &board::Happening| h.said.args.iter().rev().find_map(|a| if let Arg::Coin(c) = a { Some(c.to_f64()) } else { None }).unwrap_or(0.0);
        let mut large: Vec<(f32, &board::Happening)> = Vec::new();
        for h in record.between(to - calendar::DAYS_IN_YEAR, to).iter().filter(|h| matches!(h.what, What::FirmFailed | What::BankFailed | What::BankShort | What::BankLost)) {
            let word = &*h.said.word.0;
            // What a bank tells after its doors were shut has the same kind. That it opens them again is no failure.
            if h.what == What::BankFailed && !matches!(word, "banks.shut" | "banks.wound_up") { continue; }
            // Nor is it one when a house that was closed is wound up and has paid everybody.
            if word == "banks.wound_up" && coin(h) <= 0.0 { continue; }
            let many = word.starts_with(record::MANY);
            let size = record.how_large(h);
            // A month's small ones stand together, however much they come to. A firm has a name and a card, and is told by itself.
            if !many && (size >= 1.0 || h.what == What::BankFailed || word.starts_with("works.")) { large.push((size, h)); continue; }
            if word.contains("merchant") { out.dealers += if many { count(h) } else { 1.0 }; }
            else if word.starts_with("banks.failed") || many { out.small = (out.small.0 + if many { count(h) } else { 1.0 }, out.small.1 + coin(h)); }
        }
        large.sort_by(|a, b| b.0.total_cmp(&a.0).then(b.1.day.cmp(&a.1.day)));
        out.large = large.into_iter().take(KEPT).map(|h| h.1.clone()).collect();
        out
    }
}

fn failed(c: &Ctx) -> El<Act> {
    let all = c.run.worked.failed.get(c.number, 0, || Failed::of(&c.so_far(), c.day()));
    if all.large.is_empty() && all.small.0 + all.dealers <= 0.0 { return small(c.w("money.none_failed")); }
    let mut out = Vec::new();
    if all.small.0 > 0.0 { out.push(pair(term(c.w("money.failed.small"), TextLook::Body, tip("money.failed.small").number(all.small.0, Unit::Count)), body(c.say(&Said::new("money.failed.small.many").with(Arg::Number(all.small.0, Unit::Count)).with(Arg::Coin(Coin::from_f64(all.small.1))))))); }
    if all.dealers > 0.0 { out.push(pair(term(c.w("money.failed.dealers"), TextLook::Body, tip("money.failed.dealers")), body(c.num(all.dealers, Unit::Count)))); }
    if !all.large.is_empty() { out.push(term(c.w("money.failed.large"), TextLook::Heading, tip("money.failed.large"))); }
    out.extend(all.large.iter().map(|h| {
        let mut kids = vec![row(8.0, vec![wide(112.0, El::Link { text: c.month(h.day), kind: ui::LinkKind::Term, act: Act::ChooseDay(Some(h.day)), tip: Some(tip("card.to_year")) }), fill(small(c.say(&h.said)))])];
        if let Some(t) = h.of.first() { kids.push(row(8.0, vec![wide(34.0, El::Nothing), cards::thing_link(c, *t)])); }
        if let Some(why) = &h.because { kids.push(row(8.0, vec![wide(34.0, El::Nothing), fill(faint(c.say(why)))])); }
        column(1.0, kids)
    }));
    column(6.0, out)
}
