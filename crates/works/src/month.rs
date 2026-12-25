//! Once a month, each on a day of its own, a works sits down with its books: what a run
//! costs at today's prices, who still works here and for what wage, what is owed for the
//! ground, what it can hand up to its owners.

use crate::Works;
use crate::given::*;
use crate::market_day::{owed, unpaid};
use crate::memory::*;
use crate::sums::*;
use crate::{machine, mend, mine, road, tag, week};
use base::*;
use board::{Happening, Look, SentBy, Thing, Tray, What, WorksState};
use books::{BookAct, Terms, Why};
use facts::{Medium, Travels};

/// Everything a works can see to by itself.
pub fn look_again(id: WorksId, w: &mut Workplace, dug: &mine::Workings, look: &Look, tray: &mut Tray) {
    let who = Party::Works(id);
    w.touched = look.day;
    crate::came::month(w, look);
    w.accounts.turn();
    let (Some(purse), Some(store)) = (w.purse, w.store) else { return };
    // A lender who took everything has the purse and the shelves now. The place opens
    // again with its own.
    let ours = |owner: Party, closed: bool| owner == who && !closed;
    if !ours(look.books.purse(purse).owner, look.books.purse(purse).closed) || !ours(look.books.store(store).owner, look.books.store(store).closed) {
        w.purse = None;
        w.store = None;
        w.jobs.clear();
        w.loans.clear();
        w.pledged = Coin::NONE;
        tray.book(who, tag::of(tag::OPEN, 0), BookAct::Open { owner: who, town: w.town });
        return;
    }
    if w.site.is_some_and(|s| look.land.sites.get(s).is_none_or(|x| x.gone.is_some())) {
        // Somebody bought the ground from under it, or the law did.
        w.site = None;
        w.lines.clear();
        w.mends.clear();
        w.lode = None;
        w.for_sale = None;
        w.change(WorksState::Cold, look.day);
    }
    talk_over_wages(id, w, look, tray);
    crate::rooms::asks(id, w, look, tray);
    w.loans = look.books.owes(who).into_iter().filter(|d| matches!(look.books.deal(*d).terms, Terms::Loan { .. })).collect();

    if w.lode.is_some() { mine::follow(w, dug, look); }
    road::see_to(w, look);
    w.road.hire = road::hire(&w.road, w.town, look);
    mend::sell_worn(id, w, look, tray);
    for n in 0..w.lines.len() {
        if let Some((sum, fuel)) = reckon(&w.lines[n], w, look) {
            w.lines[n].sum = sum;
            w.lines[n].fuel = fuel;
        }
        feed_it_with(w, n, look);
    }
    if w.is_cold() && w.stands() && !w.jobs.is_empty() { crate::market_day::let_all_go(id, w, tray); }
    week::other_days(w, look);
    landlord(id, w, purse, look, tray);
    w.held_to = held_to(w, look);
    w.sent = sent_by(w, look);
    let busy = w.busy(look.facts);
    match w.state {
        WorksState::Running if busy < look.given(&SLACK) && look.day - w.since > 180 => {
            w.change(WorksState::Slack, look.day);
            if !w.small {
                tray.tell(Happening {
                    day: look.day,
                    what: What::WorksSlack,
                    of: vec![Thing::Works(id), Thing::Town(w.town)],
                    at: Some(w.at),
                    said: Said::new("works.slack").with(Arg::Works(id)).with(Arg::Number(busy, Unit::Share)),
                    because: match w.lines.iter().find(|l| l.cold.is_none() && !may_run(look, w.town, l.recipe)) {
                        Some(l) => Some(Said::new("works.why.barred").with(Arg::Good(l.main(look.facts)))),
                        None => w.lacks.map(|g| Said::new("works.why.lacks").with(Arg::Good(g))),
                    },
                    weight: 0.5,
                });
            }
        }
        WorksState::Slack if busy > look.given(&SLACK) * 1.4 => w.change(WorksState::Running, look.day),
        _ => {}
    }
    // Where nothing is being built nothing is spoken for.
    if w.coming.is_empty() && w.later.is_empty() { w.pledged = Coin::NONE; }
}

/// What the same plant makes the same thing of most cheaply. The way of making is kept for life,
/// but a miller grinds what is brought to him: his stones ask not whether it is wheat or rye.
/// Recipes that name one plant and one product and ask for the same hands are one way written
/// out for several stuffs, as with mines for several depths.
fn feed_it_with(w: &mut Workplace, n: usize, look: &Look) {
    let facts = look.facts;
    let line = &w.lines[n];
    let now = &facts.recipes[line.recipe];
    if line.cold.is_some() || now.digs.is_some() || now.takes.is_empty() { return; }
    let craft = |r: &facts::Recipe| r.hours.iter().map(|h| h.trade).collect::<Vec<_>>();
    let mut best: Option<(f64, RecipeId, RunSum, Option<GoodId>)> = None;
    for id in &facts.find.made_by[now.main()] {
        let r = &facts.recipes[*id];
        let same = *id != line.recipe && r.plant == Some(line.build) && r.digs.is_none() && !r.forbidden && r.fuels == now.fuels && craft(r) == craft(now);
        if !same || !known(look, w.town, &r.knows) || w.takes_to(look, &r.knows) <= 0.0 { continue; }
        let mut other = line.clone();
        other.recipe = *id;
        let Some((sum, fuel)) = reckon(&other, w, look) else { continue };
        other.sum = sum;
        // Nobody gives up the coach for a lorry that nobody sells, and what the lorry costs has to come back.
        let Some(outfit) = machine::still_to_buy(look, w.town, &other) else { continue };
        let each = other.sum.each + outfit * w.mind.patience / (other.full(facts) * other.out(facts) * look.given(&USE)).max(1e-9);
        if best.as_ref().is_none_or(|b| each < b.0) { best = Some((each, *id, other.sum, fuel)); }
    }
    let Some((each, id, sum, fuel)) = best else { return };
    // Not for a farthing: what lies in the bins has to be ground first.
    if each >= line.sum.each * look.given(&CHEAPER_BOUGHT) { return; }
    let line = &mut w.lines[n];
    (line.recipe, line.sum, line.fuel) = (id, sum, fuel);
}

/// Who has left, and what everybody is paid. Once a quarter wages are talked over: they go
/// part of the way to what the place pays now, up or down, and whoever is wanted is asked
/// to stay another year.
fn talk_over_wages(id: WorksId, w: &mut Workplace, look: &Look, tray: &mut Tray) {
    still_here(id, w, look);
    if !look.turn(w.key, 91, "wages") { return; }
    let who = Party::Works(id);
    let follows = look.given(&WAGE_FOLLOWS);
    let year = look.given(&HIRED_FOR) as i32;
    for job in &mut w.jobs {
        let line = ware_line(look.board, w.town, look.facts.find.trade_ware[job.trade]);
        let Some(price) = line.price.map(Price::to_f64) else { continue };
        let until = look.books.deal(job.deal).until;
        let ends_soon = until.is_some_and(|u| u - look.day < 120);
        let wage = if (price - job.wage).abs() > look.given(&WAGE_TALKED_OF) * job.wage { job.wage + (price - job.wage) * follows } else { job.wage };
        if !ends_soon && wage == job.wage { continue; }
        job.wage = wage;
        let terms = Terms::Job { trade: job.trade, hours_a_day: Amount::from_f64(job.hours), wage: Price::from_f64(wage) };
        tray.book(who, 0, BookAct::Alter { deal: job.deal, terms, until: Some(look.day + year) });
    }
}

/// Strikes out whoever has left. A place in the books is given to somebody else after a
/// while, so each is asked whose it is.
pub fn still_here(id: WorksId, w: &mut Workplace, look: &Look) {
    let who = Party::Works(id);
    w.jobs.retain_mut(|j| {
        let deal = look.books.deal(j.deal);
        if deal.ended.is_some() || deal.from != who { return false; }
        match deal.terms {
            // A job that is over can still stand there for wages that were never paid.
            Terms::Job { hours_a_day, .. } if !hours_a_day.is_some() => false,
            Terms::Job { trade, hours_a_day, wage } => {
                j.trade = trade;
                j.hours = hours_a_day.to_f64();
                j.wage = wage.to_f64();
                true
            }
            _ => false,
        }
    });
    week::count(w, look);
}

/// Whoever holds the ground above a mine has a share of what it sells.
fn landlord(id: WorksId, w: &mut Workplace, purse: PurseId, look: &Look, tray: &mut Tray) {
    let Some(bed) = w.lode.as_ref().and_then(|l| look.land.beds.get(l.bed)).filter(|_| w.accounts.year.sales > 0.0) else { return };
    let who = Party::Works(id);
    let share = w.accounts.year.sales / 12.0 * cost::royalty(look, bed.bed.ore);
    let Some(tract) = look.land.tract_at(w.at).and_then(|t| look.land.tracts.get(t)) else { return };
    let Some(holder) = tract.held.iter().filter(|h| h.holder != Party::Nobody && h.holder != who).max_by_key(|h| (h.m2, std::cmp::Reverse(h.holder))).map(|h| h.holder) else { return };
    let Some(to) = look.books.purse_at(holder, w.town).or_else(|| look.books.purses_of(holder).first().copied()) else { return };
    tray.book(who, 0, BookAct::Pay { from: purse, to, most: Coin::from_f64(share), why: Why::Rent });
    w.accounts.month.dues += share;
}

/// Where the law minds whoever sells alone, the most that such a one may ask: what it costs
/// with a fair return. Where the law sets the price, that holds for all of them. Where it has
/// the state buy them (2), it holds for those that the state has a share in by now, since
/// they were bought so that nobody has to pay more.
fn held_to(w: &Workplace, look: &Look) -> Option<Price> {
    let law = look.board.effects.to(Some(w.town), "law.rival", None).unwrap_or(0.0);
    if w.small || law < 1.0 { return None; }
    if law >= 2.0 && !look.books.owners(Party::Firm(w.firm)).iter().any(|o| o.1 == Party::State) { return None; }
    let line = good_line(look, w.town, w.good);
    let ours = w.makes_a_week(w.good, look.facts) * WEEKS_IN_MONTH;
    let alone = ours > look.given(&ALONE) * line.sold.to_f64().max(1e-9);
    let full = w.lines.iter().filter(|l| l.cold.is_none() && l.main(look.facts) == w.good).map(|l| l.sum.full).fold(0.0, f64::max);
    (alone && full > 0.0).then(|| Price::from_f64(full))
}

/// How its goods leave, for whoever draws the yard.
fn sent_by(w: &Workplace, look: &Look) -> SentBy {
    let good = &look.facts.goods[w.good];
    if matches!(good.travels, Travels::Pipe | Travels::Wire | Travels::Signal) { return SentBy::Pipe; }
    let near = look.ways.nearest(w.at);
    let town = look.board.towns.get(w.town).map(|t| t.node);
    let rail = near.into_iter().chain(town).filter_map(|n| look.ways.nodes.get(n)).filter(|n| n.at.far(w.at) < 1500.0).flat_map(|n| n.links.iter()).any(|l| {
        look.ways.links.get(*l).is_some_and(|l| l.closed.is_none() && look.facts.way_kinds[l.kind].medium == Medium::Rail)
    });
    if rail { return SentBy::Rail; }
    if look.land.boats_within(w.at, 300.0).is_some_and(|b| b.1 < 300.0) { return SentBy::Boat; }
    let lorry = look.board.rates.by_kind.iter().any(|(kind, rate)| {
        let k = &look.facts.way_kinds[kind];
        // Hay would burn too, and a horse is no lorry for it. Nor is one that nobody has heard of.
        k.medium == Medium::Road && k.carriers.get(rate.carrier as usize).is_some_and(|c| rate.tonne_km > 0.0 && known(look, w.town, &c.knows) && known(look, w.town, &k.knows) && c.burns.iter().any(|b| look.facts.goods[b.0].family == "fuel"))
    });
    if lorry { SentBy::Lorry } else { SentBy::Cart }
}

impl Works {
    /// What a works has beyond some weeks of its needs pays off its debts and then goes up
    /// to its firm; and a firm helps a works of its own through a bad month, and pays the
    /// wages still owed and the lenders of one that stands cold.
    pub(crate) fn hand_up(&mut self, id: WorksId, look: &Look, tray: &mut Tray) {
        let w = &mut self.works[id];
        let Some(purse) = w.purse else { return };
        let Some(firm) = self.firms.get_mut(w.firm) else { return };
        let Some(up) = firm.purse else { return };
        let who = Party::Works(id);
        if !w.stands() { return; }
        let free = w.free(look);
        let keeps = w.keeps(look);
        let mending: f64 = w.mends.iter().flat_map(|m| m.goods.iter()).map(|(g, a)| a * w.shelf(*g).map_or(0.0, |s| w.shelves[s].usual)).sum();
        // Wages that were never paid come before lenders and owners, also those of hands who
        // have been sent home since.
        let first = unpaid(look, who);
        // Nor is it the owners' as long as somebody waits for the price of what was worked up.
        let over = free - keeps - first - mending - machine::to_pay(w, look) - w.tab.net();
        let has = (look.books.coin(up) - firm.pledged).to_f64().max(0.0);
        let cold = w.is_cold();
        if over > keeps * look.given(&OVER_FROM) + 1.0 {
            let mut loans: Vec<(Price, DealId)> = w.loans.iter().filter_map(|d| match look.books.deal(*d).terms { Terms::Loan { rate, .. } => Some((rate, *d)), _ => None }).collect();
            loans.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
            let owes: f64 = loans.iter().map(|l| owed(look, l.1)).sum();
            // Half goes to the lenders, the dearest first, while there are any. Where no fire
            // burns nothing more will come in, and lenders come before owners.
            let paid = if cold { over.min(owes) } else { (over * look.given(&TO_LENDERS)).min(owes) };
            let mut back = paid;
            for (_, deal) in loans {
                if back < 1.0 { break; }
                let part = back.min(owed(look, deal));
                tray.book(who, 0, BookAct::Settle { deal, coin: Coin::from_f64(part) });
                w.accounts.month.lenders += part;
                back -= part;
            }
            let rest = over - paid;
            tray.book(who, 0, BookAct::Pay { from: purse, to: up, most: Coin::from_f64(rest), why: Why::Moved });
            firm.quarter += rest;
        } else if cold {
            // The walls stand there and earn nothing, and what is owed on them falls due all
            // the same. With too little for both the wages would take what was meant for the
            // lenders, so it is sent for both.
            let loans: f64 = w.loans.iter().map(|d| look.books.deal(*d)).filter(|d| d.ended.is_none()).map(|d| d.behind.to_f64() + d.a_year() / 12.0).sum::<f64>() + w.tab.soon;
            let lacks = (first + loans - free).min(has);
            if lacks > 0.0 {
                tray.book(Party::Firm(w.firm), 0, BookAct::Pay { from: up, to: purse, most: Coin::from_f64(lacks), why: Why::Moved });
                firm.quarter -= lacks;
            }
        } else if free - w.tab.bound() < keeps * look.given(&HELPED_FROM) && w.accounts.earns() > -w.standing() * w.mind.patience {
            let lacks = (keeps * look.given(&HELPED_TO) - free + w.tab.bound()).min(has * look.given(&HELPS_WITH));
            if lacks > 1.0 {
                tray.book(Party::Firm(w.firm), 0, BookAct::Pay { from: up, to: purse, most: Coin::from_f64(lacks), why: Why::Moved });
                firm.quarter -= lacks;
            }
        }
    }
}
