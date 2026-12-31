//! Once a month, each on a day of its own, a works sits down with its books: what a run
//! costs at today's prices, who still works here and for what wage, what is owed for the
//! ground, what it can hand up to its owners.

use crate::Works;
use crate::given::*;
use crate::market_day::unpaid;
use crate::memory::*;
use crate::sums::*;
use crate::{machine, masters, mend, mine, road, tag, week};
use base::*;
use board::{Happening, Look, SentBy, Thing, Tray, What, WorksState};
use books::{BookAct, Terms, Why};
use facts::{Medium, Recipe, Travels};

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
        // Somebody bought the ground from under it, or the law did. What a mine has dug there is gone all the same ([`mine::Workings`]).
        w.site = None;
        w.lines.clear();
        w.mends.clear();
        w.for_sale = None;
        w.change(WorksState::Cold, look.day);
    }
    talk_over_wages(id, w, look, tray);
    masters::who_lives_in(id, w, look, tray);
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
    // In games of 0.18.23 to 0.18.34 a works that was lit again could go on being called cold and stand for sale.
    if said_cold_and_lit(w) { (w.state, w.since, w.for_sale) = (WorksState::Running, look.day, None); }
    match w.state {
        // Flats of before December 2026 passed for works that have nothing to do.
        WorksState::Running | WorksState::Slack if w.homes => (w.state, w.touched) = (WorksState::Homes, look.day),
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
                        None => w.lacks.map(|g| Said::new("works.why.lacks").with(Arg::Good(g))).or_else(|| crate::card::holds_back(w, look)),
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

/// Is there a fire in it, though its card says that there is none?
pub(crate) fn said_cold_and_lit(w: &Workplace) -> bool { matches!(w.state, WorksState::Cold | WorksState::Derelict) && !w.homes && w.lines.iter().any(|l| l.cold.is_none() && l.count > 0) }

/// Are two ways of making those of one plant, so that whoever has it can go from either to the other as it stands? `outfit` says which of them does its work with things that are bought for it ([`machine::kept`]).
///
/// Fed with something else that asks for no knowledge it was not built with it does more or less by what that is like: rye is ground a little faster than wheat, and scrap melts faster than ore. And with the coach or the lorry a post does as much as those do.
/// But a way that gets more out of a plant by anything else is that of a newer one, though the facts call both by one name: self-acting mules in the hall of the old ones, oxygen in the converter. That is built when the old one is due (`year`, `taking`). As long
/// as nobody asked, an old furnace made fifteen times as much from one month to the next, with a tenth of its hands and without a mason.
///
/// Nor does the newer plant turn into the old one. When only the way up was barred, a brewery with steel tanks that had no soap for some weeks went back to the cellar, made a quarter of its beer from then on, and could never come back: in the first year of a small country of 1990
/// thirty-seven works went such a way.
fn one_plant(now: &Recipe, then: &Recipe, outfit: [bool; 2]) -> bool {
    let a_year = |r: &Recipe| r.runs_a_year * r.makes[0].1;
    if a_year(now) == a_year(then) { return true; }
    let (less, more, bought) = if a_year(now) < a_year(then) { (now, then, outfit[1]) } else { (then, now, outfit[0]) };
    let has = |r: &Recipe, good: GoodId| r.takes.iter().any(|t| t.0 == good);
    let other_stuff = || more.takes.iter().any(|t| !has(less, t.0)) || less.takes.iter().any(|t| !has(more, t.0));
    bought || asks_nothing_new(less, more) && other_stuff()
}

/// Is all that one has to know for a way of making known to whoever goes by another?
fn asks_nothing_new(now: &Recipe, then: &Recipe) -> bool { then.knows.iter().all(|i| now.knows.contains(i)) }

/// What the same plant makes the same thing of most cheaply. The way of making is kept for life,
/// but a miller grinds what is brought to him: his stones ask not whether it is wheat or rye.
fn feed_it_with(w: &mut Workplace, n: usize, look: &Look) {
    let facts = look.facts;
    let line = &w.lines[n];
    let now = &facts.recipes[line.recipe];
    if line.cold.is_some() || now.digs.is_some() || now.takes.is_empty() { return; }
    // Of a row of small shops one plant stands in the books for all. It goes over to something new when most of them would, and not when the first does.
    let would = |r: &Recipe| { let part = w.takes_to(look, &r.knows); if w.small { part >= 0.5 } else { part > 0.0 } };
    let outfit = |id: RecipeId| machine::kept(look, id).next().is_some();
    let mut best: Option<(f64, RecipeId, RunSum, Option<GoodId>)> = None;
    for id in &facts.find.made_by[now.main()] {
        let r = &facts.recipes[*id];
        let same = *id != line.recipe && in_one_plant(r, now) && r.digs.is_none() && !r.forbidden && one_plant(now, r, [outfit(line.recipe), outfit(*id)]);
        if !same || !known(look, w.town, &r.knows) || !asks_nothing_new(now, r) && !would(r) { continue; }
        let mut other = line.clone();
        other.recipe = *id;
        let Some((sum, fuel)) = reckon(&other, w, look) else { continue };
        other.sum = sum;
        // Nobody gives up the coach for a lorry that nobody sells, and what the lorry costs has to come back.
        let Some(outfit) = machine::still_to_buy(look, w.town, line, &other.sum.helps) else { continue };
        let each = other.sum.each + outfit * w.mind.patience / (other.full(facts) * other.out(facts) * look.given(&USE)).max(1e-9);
        if best.as_ref().is_none_or(|b| each < b.0) { best = Some((each, *id, other.sum, fuel)); }
    }
    let Some((each, id, sum, fuel)) = best else { return };
    // Not for a farthing: what lies in the bins has to be ground first.
    if each >= line.sum.each * look.given(&CHEAPER_BOUGHT) { return; }
    let line = &mut w.lines[n];
    (line.recipe, line.sum, line.fuel) = (id, sum, fuel);
}

/// In one of so many months wages are talked over.
const TALKS: i32 = 3;

/// Who has left, and what everybody is paid. Once a quarter wages are talked over: they go
/// part of the way to what hands come for in the place now, up or down, as for whoever is hired anew
/// ([`cost::hiring::comes_for`]), and whoever is wanted is asked to stay another year.
fn talk_over_wages(id: WorksId, w: &mut Workplace, look: &Look, tray: &mut Tray) {
    still_here(id, w, look);
    if !look.turn_among(w.key, 30, TALKS, "wages") { return; }
    let who = Party::Works(id);
    let follows = look.given(&WAGE_FOLLOWS);
    let year = look.given(&HIRED_FOR) as i32;
    for job in w.jobs.iter_mut() {
        let comes_for = cost::hiring::comes_for(look, w.town, job.trade);
        let until = look.books.deal(job.deal).until;
        // The first talk of one quarter and the last of the next lie half a year apart, and whoever is not asked before his year is up is gone.
        let ends_soon = until.is_some_and(|u| u - look.day < 2 * TALKS * 30);
        let wage = if (comes_for - job.wage).abs() > look.given(&WAGE_TALKED_OF) * job.wage { job.wage + (comes_for - job.wage) * follows } else { job.wage };
        if !ends_soon && wage == job.wage { continue; }
        job.wage = wage;
        tray.book(who, 0, BookAct::Alter { deal: job.deal, terms: job.terms(), until: Some(look.day + year) });
    }
}

/// Strikes out whoever has left.
pub fn still_here(id: WorksId, w: &mut Workplace, look: &Look) {
    w.jobs.still_here(look.books, Party::Works(id), |_| true);
    week::count(w, look);
}

/// Whoever holds the ground above a mine has a share of what it sells, as long as there is a pit.
fn landlord(id: WorksId, w: &mut Workplace, purse: PurseId, look: &Look, tray: &mut Tray) {
    let Some(bed) = w.lode.as_ref().and_then(|l| look.land.beds.get(l.bed)).filter(|_| w.accounts.year.sales > 0.0 && !w.lines.is_empty()) else { return };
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
        // What a shop with masters in it leaves over goes home with them every week, and they bring what it lacks.
        if w.has_masters() && !w.is_cold() { return; }
        let free = w.free(look);
        let keeps = w.keeps();
        let first = unpaid(look, who);
        let over = masters::over(id, w, look);
        let has = (look.books.can_pay(up) - firm.pledged).to_f64().max(0.0);
        let cold = w.is_cold();
        if over > keeps * look.given(&OVER_FROM) + 1.0 {
            let rest = over - masters::pays_lenders(id, w, over, look, tray);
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
            // Less than this part of what it should keep is not worth the walk. As long as that was a pound, whatever the works, a shop that lays out sixteen pounds a week when it is busy and one when it stands still was left without a penny by a
            // firm that had eight lying there: of 169 larger works that could have run at a profit in 1839 and had no coin to begin with, 94 had such a firm.
            const WORTH_THE_WALK: f64 = 0.05;
            let lacks = (keeps * look.given(&HELPED_TO) - free + w.tab.bound()).min(has * look.given(&HELPS_WITH));
            if lacks > keeps * WORTH_THE_WALK {
                tray.book(Party::Firm(w.firm), 0, BookAct::Pay { from: up, to: purse, most: Coin::from_f64(lacks), why: Why::Moved });
                firm.quarter -= lacks;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WHEAT: GoodId = GoodId(1);
    const RYE: GoodId = GoodId(2);
    const COTTON: GoodId = GoodId(3);
    const MULE: IdeaId = IdeaId(1);
    const STEEL: IdeaId = IdeaId(2);

    /// So many runs a year of a plant that takes one thing and asks for these ideas.
    fn way(takes: GoodId, runs_a_year: f64, knows: &[IdeaId]) -> Recipe {
        Recipe {
            key: Key(0),
            name: String::new(),
            makes: vec![(GoodId(0), 1.0)],
            waste_t: 0.0,
            takes: vec![(takes, 1.2)],
            hours: Vec::new(),
            heat_mj: 0.0,
            heat_c: 0.0,
            fuels: Vec::new(),
            power_kwh: 0.0,
            pumps_kwh: 0.0,
            electric_kwh: 0.0,
            plant: Some(BuildId(0)),
            runs_a_year,
            campaign_months: 0.0,
            wears: Vec::new(),
            water_m3: 0.0,
            days: 0.0,
            knows: knows.to_vec(),
            at_home: false,
            joins: false,
            sky: None,
            spares: Vec::new(),
            tells: None,
            digs: None,
            lies: None,
            mark: Default::default(),
            told: 0,
            forbidden: false,
        }
    }

    /// A windmill grinds rye as it stands, a little faster than wheat. A hall of mules does not become one of self-acting mules, which make half as much again, by anybody's knowing of them; nor does a kiln
    /// do three times as much with the same limestone. But a post that buys lorries goes as far as they do. And whoever goes over can come back.
    #[test]
    fn another_stuff_is_no_other_plant() {
        let both = |a: &Recipe, b: &Recipe, outfit: bool| { assert_eq!(one_plant(a, b, [false, outfit]), one_plant(b, a, [outfit, false])); one_plant(a, b, [false, outfit]) };
        assert!(both(&way(WHEAT, 420.0, &[]), &way(RYE, 440.0, &[]), false));
        assert!(!both(&way(COTTON, 130.0, &[MULE]), &way(COTTON, 190.0, &[MULE, STEEL]), false));
        assert!(!both(&way(WHEAT, 130.0, &[MULE]), &way(RYE, 190.0, &[MULE, STEEL]), false));
        assert!(!both(&way(COTTON, 1000.0, &[]), &way(COTTON, 3000.0, &[]), false));
        assert!(both(&way(COTTON, 130.0, &[MULE]), &way(COTTON, 130.0, &[STEEL]), false));
        assert!(both(&way(WHEAT, 100.0, &[]), &way(RYE, 300.0, &[STEEL]), true));
    }
}
