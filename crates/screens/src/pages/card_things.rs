//! The cards of whoever acts without standing on the map, and of whatever is known: a firm,
//! a bank, a group of people, a trade, a want, a kind of way, a plant, an animal.

use super::pictured;
use super::cards::{from_its_part, head, story, thing_link};
use super::timeline::{Wanted, graph};
use super::Ctx;
use crate::act::Act;
use crate::figures;
use crate::inks;
use crate::naming::{lives_on, party, thing_of_party};
use crate::parts::*;
use base::*;
use board::{Thing, WorksState};
use record::At;
use ui::{El, GraphLine, TextLook};

pub(crate) fn card(c: &Ctx, t: Thing) -> El<Act> {
    let mut out = Vec::new();
    match t {
        Thing::Firm(id) => firm(c, id, &mut out),
        Thing::Bank(id) => bank(c, id, &mut out),
        Thing::Group(id) => group(c, id, &mut out),
        Thing::Trade(id) => trade(c, id, &mut out),
        Thing::Want(id) => want(c, id, &mut out),
        Thing::WayKind(id) => way_kind(c, id, &mut out),
        Thing::Plant(id) => plant(c, id, &mut out),
        Thing::Animal(id) => animal(c, id, &mut out),
        _ => out.push(head(c, t, Vec::new())),
    }
    out.push(from_its_part(c, t));
    if matches!(t, Thing::Trade(_) | Thing::WayKind(_)) { out.push(story(c, t, 8)); }
    column(8.0, out)
}

pub(crate) fn fact(c: &Ctx, word: &'static str, n: f64, unit: Unit) -> El<Act> { pair(term(c.w(word), TextLook::Body, tip(word)), El::Text { text: c.num(n, unit), look: TextLook::Number }) }

/// What the works of a firm earned in the last year, as the line over the years adds it up (`Record::firm_earned`). Not [`board::FirmNow::earned`]: that is the coin they sent up to it, looked at once a
/// quarter, and it leaves out what they keep.
pub(crate) fn profit(c: &Ctx, f: &board::FirmNow) -> f64 { f.works.iter().filter_map(|w| c.board().works.get(*w)).filter(|w| w.state != WorksState::Gone).map(|w| w.earns.to_f64().0).sum() }

fn firm(c: &Ctx, id: FirmId, out: &mut Vec<El<Act>>) {
    let b = c.board();
    let Some(f) = b.firms.get(id) else { return };
    out.push(head(c, Thing::Firm(id), vec![thing_link(c, Thing::Town(f.home)), small(c.say(&Said::new("town.since").with(Arg::Year(f.founded.year()))))]));
    if let Some(d) = f.gone { out.push(El::Text { text: c.say(&Said::new("firm.gone").with(Arg::Year(d.year()))), look: TextLook::Bad }); }
    // Of one that has been gone for years nobody knows any more what it had.
    if f.now.is_over() { return; }
    fn one(c: &Ctx, word: &'static str, n: impl Counted + Copy, of: Unit) -> El<Act> {
        tile(c.w(word), c.st.words.short(n, of), if n.counted(of).0 < 0.0 { TextLook::Bad } else { TextLook::Heading }, tip(word).number(n, of))
    }
    out.push(row(6.0, vec![
        super::editing::result("change.result.works", one(c, "term.earns", profit(c, f), Unit::Pounds)),
        one(c, "firm.worth", f.worth.to_f64(), Unit::Pounds),
        super::editing::change(c, Thing::Firm(id), "coin", None, one(c, "firm.coin", f.coin.to_f64(), Unit::Pounds)),
        one(c, "firm.owes", f.owes.to_f64(), Unit::Pounds),
    ]));
    // Its profits over time.
    if !f.works.is_empty() {
        // One line for the firm, and each large works faint behind it.
        let from = c.run.span.zip(c.record.last()).map(|(y, to)| to - y * calendar::DAYS_IN_YEAR);
        let points = c.record.firm_earned(id, f, from);
        let mut g = graph(c, Vec::new(), c.run.span, false);
        g.from_nought = false;
        g.unit = Some(Unit::PoundsAYear);
        g.lines.push(GraphLine { name: c.w("term.earns"), points, colour: inks::navy(), dashed: false, faint: false, wide: 2.0 });
        out.push(term(c.w("firm.earned"), TextLook::Body, tip("firm.earned").number(profit(c, f), Unit::Pounds)));
        out.push(El::Graph { graph: g, high: 96.0, pick: Some(|d| Act::ChooseDay(Some(d))) });
    }
    let whole: f64 = f.owners.iter().map(|o| f64::from(o.1)).sum();
    if whole > 0.0 {
        out.push(term(c.w("firm.owners"), TextLook::Heading, tip("firm.owners")));
        out.push(striped(f.owners.iter().take(6).map(|(p, n)| pair(thing_of_party(*p).map_or_else(|| small(c.say(&party(*p))), |t| thing_link(c, t)), small(c.num(f64::from(*n) / whole, Unit::Share)))).collect()));
    }
    let building: Vec<El<Act>> = b
        .projects
        .iter()
        .filter(|(_, p)| p.for_whom == Party::Firm(id) || matches!(p.for_whom, Party::Works(w) if f.works.contains(&w)))
        .filter(|(_, p)| !matches!(p.state, board::ProjectState::Finished | board::ProjectState::GivenUp))
        .map(|(p, line)| row(8.0, vec![fill(thing_link(c, Thing::Project(p))), wide(80.0, gauge(f64::from(line.share_done), inks::orange(), 7.0))]))
        .collect();
    if !building.is_empty() { out.push(term(c.w("firm.building"), TextLook::Heading, tip("firm.building"))); out.push(column(2.0, building)); }
    let running = f.works.iter().filter(|w| b.works.get(**w).is_some_and(|w| w.state != WorksState::Gone)).count();
    out.push(small(c.say(&Said::new("firm.works").with(Arg::Number(running as f64, Unit::Count)))));
}

fn bank(c: &Ctx, id: BankId, out: &mut Vec<El<Act>>) {
    let Some(b) = c.board().banks.get(id) else { return };
    out.push(head(c, Thing::Bank(id), vec![thing_link(c, Thing::Town(b.town))]));
    if b.door == board::Door::Notary && b.gone.is_none() {
        // He has no till and no savers. What he does his own part says.
        out.push(El::Text { text: c.w("bank.attorney"), look: TextLook::Body });
        return;
    }
    if b.door == board::Door::Shut && b.gone.is_none() { out.push(El::Text { text: c.w("bank.shut"), look: TextLook::Bad }); }
    if b.stopped && b.door == board::Door::Open { out.push(El::Text { text: c.w("bank.stopped"), look: TextLook::Bad }); }
    if let Some(d) = b.gone { out.push(El::Text { text: c.say(&Said::new("bank.gone").with(Arg::Year(d.year()))), look: TextLook::Bad }); }
    let shut = b.door == board::Door::Shut;
    let coin = |word: &'static str, n: f64, about: ui::Tip| tile(c.w(word), c.st.words.short(n, Unit::Pounds), TextLook::Heading, about.number(n, Unit::Pounds));
    let mut tiles = vec![
        coin("bank.lent", b.lent.to_f64(), tip("bank.lent").figure(c.figure(figures::LENT, At::Bank(id)))),
        coin("bank.savers", b.owes_savers.to_f64(), tip("bank.savers").figure(c.figure(figures::DEPOSITS, At::Bank(id)))),
        super::editing::change(c, Thing::Bank(id), "coin", None, coin("bank.till", b.till.to_f64(), tip("bank.till"))),
    ];
    // Once it is shut it pays no interest any more, and turns away everybody.
    if !shut { tiles.push(tile(c.w("bank.pays"), c.num(f64::from(b.pays), Unit::ShareAYear), TextLook::Heading, tip("bank.pays").figure(c.figure(figures::SAVINGS_RATE, At::Bank(id))))); }
    out.push(row(6.0, tiles));
    if shut { return; }
    out.push(fact(c, "bank.notes", b.notes.to_f64(), Unit::Pounds));
    if let Some((who, rate)) = &b.refused {
        out.push(pair(term(c.w("bank.refused"), TextLook::Body, tip("bank.refused").part("bank.refused.back", f64::from(*rate), Unit::ShareAYear)), thing_of_party(*who).map_or_else(|| small(c.say(&party(*who))), |t| thing_link(c, t))));
    }
}

fn group(c: &Ctx, id: GroupId, out: &mut Vec<El<Act>>) {
    let b = c.board();
    let Some(g) = b.groups.get(id) else { return };
    out.push(head(c, Thing::Group(id), vec![thing_link(c, Thing::Town(g.town)), g.trade.map_or(El::Nothing, |t| thing_link(c, Thing::Trade(t)))]));
    if let Some(d) = g.gone {
        out.push(small(c.say(&Said::new("group.gone").with(Arg::Year(d.year())))));
        // Who took its people in, as far as they are still there.
        if let Party::Group(h) = b.last_of(Party::Group(id), &|_| true) && h != id { out.push(pair(term(c.w("group.heir"), TextLook::Body, tip("group.heir")), thing_link(c, Thing::Group(h)))); }
    }
    if g.now.is_over() { return; }
    let heads = f64::from(g.women + g.men + g.children);
    if g.hungry_months > 0.5 { out.push(alert(c.say(&Said::new("group.hungry").with(Arg::Number(f64::from(g.hungry_months), Unit::Count))), tip("term.hungry"))); }
    let one = |word: &'static str, n: String, about: ui::Tip| tile(c.w(word), n, TextLook::Heading, about);
    let short = |n: f64, of: Unit| c.st.words.short(n, of);
    let income: ByYear<f32> = g.income.iter().copied().sum();
    out.push(row(6.0, vec![
        one("term.people", short(heads, Unit::Count), tip("term.people").part("group.women", f64::from(g.women), Unit::Count).part("group.men", f64::from(g.men), Unit::Count).part("group.children", f64::from(g.children), Unit::Count)),
        super::editing::result("change.result.town", one("term.income", c.st.words.short(income, Unit::Pounds), tip("term.income").figure(c.figure(figures::INCOME, At::Group(id))))),
        super::editing::change(c, Thing::Group(id), "coin", None, one("group.coin", short(g.coin.to_f64(), Unit::Pounds), tip("group.coin").number(g.coin.to_f64(), Unit::Pounds))),
        one("group.at_work", short(f64::from(g.at_work), Unit::Count), tip("group.at_work").part("group.at_work", f64::from(g.at_work), Unit::Count).part("group.looking", f64::from(g.looking), Unit::Count)),
    ]));
    out.push(striped(vec![
        pair(term(c.w("group.lives_on"), TextLook::Body, tip(lives_on(g.lives_on))), small(c.w(lives_on(g.lives_on)))),
        fact(c, "group.rooms", if heads > 0.0 { f64::from(g.rooms) / heads } else { 0.0 }, Unit::Ratio),
        fact(c, "group.school", f64::from(g.school_years), Unit::Years),
    ]));
    if let Some(t) = g.trade {
        out.push(term(c.say(&Said::new("group.trade").with(Arg::Trade(t)).with(Arg::Town(g.town))), TextLook::Heading, tip("trade.workers")));
        out.extend(of_the_trade(c, t, Some(g.town)));
    }
    // What their whole town turned to when something grew dear; who of it turned first nobody has written down.
    let town = gave_up(c, g.town, None);
    if !town.is_empty() { out.push(fold(&format!("gave_up {}", g.town.0), faint(c.say(&Said::new("gave_up.town").with(Arg::Town(g.town)))), false, column(3.0, town))); }
    // How well each want is met, enough being a full bar.
    out.push(term(c.w("group.wants"), TextLook::Heading, tip("group.wants")));
    out.extend(c.facts().wants.iter().filter_map(|(w, want)| {
        let met = f64::from(*g.met.get(w.index())?);
        let look = if met < 0.5 { TextLook::Bad } else { TextLook::Small };
        Some(row(8.0, vec![
            wide(130.0, pictured::filled(c, Thing::Want(w), 17.0, El::Term { text: c.thing(Thing::Want(w)), look, tip: tip(format!("want.{}", want.name)).figure(c.figure(&["want_met"], At::GroupWant(id, w))), act: Some(Act::Choose(Thing::Want(w))) })),
            fill(gauge(met, if met < 0.5 { inks::falls() } else { inks::part(2) }, 8.0)),
            wide(54.0, small(c.num(met, Unit::Share))),
        ]))
    }));
}

/// How many live by a trade, year by year, in a town or in the whole region, also where nobody is
/// hired for it: those who work for themselves are counted as well.
fn of_the_trade(c: &Ctx, id: TradeId, town: Option<TownId>) -> Vec<El<Act>> {
    let ware = c.facts().find.trade_ware[id];
    let at = town.map_or(At::Ware(ware), |t| At::TownWare(t, ware));
    let Some(figure) = c.figure(&["workers"], at) else { return Vec::new() };
    let line = c.line(figure);
    let known: Vec<(Day, f64)> = line.iter().filter_map(|p| Some((p.0, f64::from(p.1?)))).filter(|p| p.0 <= c.day() || c.earlier().is_none()).collect();
    let now = c.value(figure).unwrap_or(0.0);
    let mut out = Vec::new();
    if now <= 0.0 && known.iter().all(|p| p.1 <= 0.0) { return vec![small(c.w("trade.nobody"))]; }
    out.push(pair(term(c.w("trade.workers"), TextLook::Body, tip("trade.workers").figure(Some(figure))), row(8.0, vec![El::Text { text: c.num(now, Unit::Count), look: TextLook::Number }, super::timeline::since(c, Some(now), c.ago(Some(figure), 10))])));
    // Its best year, if that is over: then the trade has a story. Of whole years, so that what was the best stays so.
    let years = c.yearly(figure);
    let best = years.iter().filter(|y| y.0 < c.day().year()).filter_map(|y| Some((y.0, f64::from(y.1?)))).max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0)));
    if let Some((year, most)) = best.filter(|m| m.1 > now * 1.25 && m.1 >= 5.0) {
        let day = Day::of(year + 1, Month(0), 1) - 1;
        out.push(pair(small(c.w("trade.most")), row(6.0, vec![small(c.num(most.round(), Unit::Count)), El::Link { text: year.to_string(), kind: ui::LinkKind::Term, act: Act::ChooseDay(Some(day)), tip: Some(tip("card.to_year")) }])));
    }
    if known.len() > 1 {
        out.push(El::Graph { graph: graph(c, vec![Wanted { name: c.w("trade.workers"), figure, ink: inks::part(2), behind: false }], c.run.span, false), high: 84.0, pick: Some(|d| Act::ChooseDay(Some(d))) });
    }
    out
}

/// Which good a town uses less of since it grew dear, and what it has in its place: for one want, or
/// for all of them the few that tell most.
fn gave_up(c: &Ctx, town: TownId, only: Option<WantId>) -> Vec<El<Act>> {
    let all = c.run.worked.gave_up.get(c.number, u64::from(town.0), || {
        let so_far = c.so_far();
        let mut all: Vec<record::GaveUp> = c.facts().wants.ids().filter_map(|w| so_far.gave_up(c.sight, town, w)).collect();
        // The largest first, by what was spent on what was given up.
        all.sort_by(|a, b| ((b.used[0] - b.used[1]) * b.price[0]).total_cmp(&((a.used[0] - a.used[1]) * a.price[0])));
        all
    });
    let list: Vec<&record::GaveUp> = all.iter().filter(|g| only.is_none_or(|w| w == g.want)).take(if only.is_some() { 1 } else { 3 }).collect();
    if list.is_empty() { return Vec::new(); }
    let mut out = vec![spoken(c.say(&Said::new("gave_up").with(Arg::Town(town))), TextLook::Heading, tip("gave_up"))];
    for g in list {
        let amount = |good: GoodId, n: f32| Arg::Amount(good, Amount::from_f64(f64::from(n)));
        out.push(pair(thing_link(c, Thing::Good(g.less)), small(c.say(&Said::new("gave_up.less").with(amount(g.less, g.used[0])).with(amount(g.less, g.used[1]))))));
        out.push(faint(c.say(&Said::new("gave_up.dear").with(Arg::Number(f64::from(g.price[1] / g.price[0]), Unit::Ratio)).with(Arg::Day(g.since)))));
        match g.more {
            Some((good, used)) => out.push(pair(row(6.0, vec![small(c.w("gave_up.for")), thing_link(c, Thing::Good(good))]), small(c.say(&Said::new("gave_up.less").with(amount(good, used[0])).with(amount(good, used[1])))))),
            None => out.push(small(c.w("gave_up.nothing"))),
        }
    }
    out
}

fn trade(c: &Ctx, id: TradeId, out: &mut Vec<El<Act>>) {
    let f = c.facts();
    let Some(t) = f.trades.get(id) else { return };
    out.push(head(c, Thing::Trade(id), Vec::new()));
    let ware = f.find.trade_ware[id];
    let at = c.town().map_or(At::Ware(ware), |t| At::TownWare(t, ware));
    let hour = match c.town() {
        Some(x) => crate::tool::hour(c.sight, x, id),
        None => c.ago(c.figure(figures::PRICE, at), 0),
    };
    if let Some(h) = hour { out.push(pair(term(c.w("term.wage"), TextLook::Body, tip("term.wage").figure(c.figure(figures::PRICE, at))), El::Text { text: c.num(h, Unit::PoundsAnHour), look: TextLook::Number })); }
    // Where nobody was ever hired for it there is no line of its wage.
    if let Some(figure) = c.figure(figures::PRICE, at).filter(|f| c.line(*f).iter().any(|p| p.1.is_some())) { out.push(El::Graph { graph: graph(c, vec![Wanted { name: c.w("term.wage"), figure, ink: inks::navy(), behind: false }], c.run.span, c.run.by_ratio), high: 90.0, pick: Some(|d| Act::ChooseDay(Some(d))) }); }
    out.extend(of_the_trade(c, id, c.town()));
    let does: Vec<String> = t.does.iter().filter(|d| d.1 > 0.3).map(|d| c.w(super::people::task_word(d.0))).collect();
    if !does.is_empty() { out.push(pair(term(c.w("trade.does"), TextLook::Small, tip("trade.does")), small(does.join(" · ")))); }
    // The machine that is nearest to taking this work over.
    if let Some(m) = super::people::nearest_machine(c, c.town(), Some(id)) { out.push(super::people::machine_line(c, &m)); }
}

fn want(c: &Ctx, id: WantId, out: &mut Vec<El<Act>>) {
    out.push(head(c, Thing::Want(id), Vec::new()));
    if let Some(t) = c.town() { out.extend(gave_up(c, t, Some(id))); }
    // Everything that serves it, made here or not: what is dear is left for what is cheap.
    let unit = c.facts().wants.get(id).map(|w| format!("want.{}.one", w.name)).unwrap_or_default();
    let mut goods: Vec<(GoodId, Option<f64>)> = c.facts().find.serves.get(id).into_iter().flatten().map(|g| {
        let gives = c.facts().goods[*g].serves.iter().find(|s| s.0 == id).map_or(0.0, |s| s.1);
        let price = c.ago(c.good_figure(figures::PRICE, *g, c.town()), 0).filter(|_| gives > 0.0);
        (*g, price.map(|p| p / gives))
    }).collect();
    goods.sort_by(|a, b| a.1.unwrap_or(f64::INFINITY).total_cmp(&b.1.unwrap_or(f64::INFINITY)).then(a.0.cmp(&b.0)));
    out.push(term(c.w("want.goods"), TextLook::Heading, tip("want.goods")));
    if c.st.words.has(&unit) { out.push(faint(c.say(&Said::new("want.for_one").with(Arg::Phrase(Word::from(unit)))))); }
    out.extend(goods.into_iter().take(14).map(|(g, p)| pair(thing_link(c, Thing::Good(g)), p.map_or_else(|| faint(c.w("good.nobody_sells")), |p| small(c.num(p, Unit::PoundsEach))))));
}

fn way_kind(c: &Ctx, id: WayKindId, out: &mut Vec<El<Act>>) {
    out.push(head(c, Thing::WayKind(id), Vec::new()));
    let ways = &c.sight.ways;
    // The first may have become something better since, or be gone.
    let first = ways.links.rows().iter().flat_map(|l| l.kinds()).filter(|k| k.1 == id && k.0 <= c.day()).map(|k| k.0).min();
    let (mut km, mut tonne_km) = (0.0, 0.0);
    for l in ways.links.rows().iter().filter(|l| l.kind == id && l.closed.is_none()) {
        km += l.length_m / 1000.0;
        tonne_km += f64::from(l.tonnes[0] + l.tonnes[1]) * f64::from(calendar::DAYS_IN_YEAR) * l.length_m / 1000.0;
    }
    out.push(fact(c, "way.length", km, Unit::Kilometres));
    out.push(pair(term(c.w("way.work"), TextLook::Body, tip("way.work")), small(c.say(&Said::new("amount.tonne_km").with(Arg::Number(tonne_km, Unit::OfGood))))));
    if let Some(d) = first.filter(|_| km > 0.0) { out.push(pair(small(c.w("way.first")), small(d.year().to_string()))); }
    if let Some(v) = views::find("traffic") {
        let chosen = views::Chosen { way_kind: Some(id), ..c.run.plain(v) };
        out.push(row(0.0, vec![pictured(c.icon("map"), c.w("tip.on_the_map"), false, Act::View(chosen), None)]));
    }
}

fn plant(c: &Ctx, id: PlantId, out: &mut Vec<El<Act>>) {
    let Some(p) = c.facts().plants.get(id) else { return };
    let key = format!("tip.plant.{}", p.name);
    out.push(head(c, Thing::Plant(id), Vec::new()));
    if c.st.words.has(&key) { out.push(body(c.w(&key))); }
}

fn animal(c: &Ctx, id: AnimalId, out: &mut Vec<El<Act>>) {
    let Some(a) = c.facts().animals.get(id) else { return };
    let key = format!("tip.animal.{}", a.name);
    out.push(head(c, Thing::Animal(id), Vec::new()));
    if c.st.words.has(&key) { out.push(body(c.w(&key))); }
    out.push(fact(c, "animal.weight", a.weight_kg / 1000.0, Unit::Tonnes));
}
