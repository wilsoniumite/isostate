//! The government's own purse: how high the taxes are, what is borrowed when they come too
//! late, what is cut when they cannot be enough, its house and its clerks, and the mint.
//!
//! Every quarter, on a day drawn for it, it holds what the laws promise against what the
//! taxes are laid on, and moves the four rates in step half of the way to where they would
//! be enough. Half, because the figures are of last year. That is all that steers it, so a
//! new pension is felt by whoever pays within a year and not in a week.

use crate::{
    State,
    chores::{self, Reach},
    build,
    given::*,
    hall::{self, Raises},
    laws::InForce,
    roads::Mending,
    services,
    slips::{Asked, NO_ANSWER},
    sums::{self, MONTH, QUARTER},
};
use base::*;
use board::{Happening, Look, Thing, Tray, What};
use books::{BookAct, Pledge, Terms, Why};
use facts::{LoanKind, Task, Ware};
use land::GroundAct;
use market::Bid;

pub(crate) fn today(s: &mut State, look: &Look, tray: &mut Tray, force: &InForce) {
    s.hall.fade();
    let me = look.chance.who(s.hall.key);
    if s.hall.town.is_none_or(|t| look.board.towns.get(t).is_none_or(|l| l.gone.is_some())) { take_seat(s, look, tray); }
    if look.day.is_turn_of(me, MONTH, "looks whether it can stand") {
        let would = s.book.if_somebody_governed(look.facts);
        stand(s, look, tray, &would);
    }
    if look.day.is_turn_of(me, MONTH, "is trusted to judge") {
        // Trust in a court comes and goes more slowly than its judges, and goes too where there is
        // no government left to pay them.
        let sits = if s.stands { chores::met(look, &s.hall, "court", force, &reach(s, look, force)) } else { 0.0 };
        s.court += (sits - s.court) * (MONTH as f64 / (look.given(&COURT_YEARS).max(0.1) * rate::YEAR)).min(1.0);
    }
    s.would_take.clear();
    if !s.stands { return; }
    s.would_take = would_take(s, look, force);
    s.hall.ask_for_purse(look, tray);
    if look.day.is_turn_of(me, QUARTER, "sets the taxes") { set_taxes(s, look, tray, force); }
    let sent = if look.day.is_turn_of(me, MONTH, "lends to towns") { lend(s, look, tray) } else { 0.0 };
    if look.day.is_turn_of(me, MONTH, "sees to its house") { keep_house(s, look, tray, force); }
    if look.day.is_turn_of(me, calendar::DAYS_IN_YEAR, "thinks of building") {
        if let Some(t) = s.hall.town { s.hall.places.iter_mut().for_each(|p| build::look_after(p, look, t)); }
        let reach = reach(s, look, force);
        build::think(&mut s.hall, look, force, &reach);
    }
    s.hall.to_market(look, tray, &s.sums);
    s.hall.work(look, tray, &[]);
    // Nobody lends on taxes that no law lays.
    if by_law(force).is_none() { borrow(s, look, tray, force); }
    mint(s, look, tray, sent);
}

/// The largest town, if it has none or its own is gone. Papers and coin go along.
fn take_seat(s: &mut State, look: &Look, tray: &mut Tray) {
    let Some((t, _)) = look.board.towns_alive().max_by(|a, b| a.1.people.cmp(&b.1.people).then(b.0.cmp(&a.0))) else { return };
    let had = s.hall.town.replace(t);
    // Whom it had hired stays behind. Its old houses are nobody's concern any more.
    s.hall.posts.all_go(|act| tray.book(Party::State, NO_ANSWER, act));
    s.hall.hands.clear();
    s.hall.goods.clear();
    if s.hall.purse.is_some() { tray.book(Party::State, NO_ANSWER, BookAct::Rehome { owner: Party::State, home: t }); }
    if had.is_some() {
        tray.tell(Happening {
            day: look.day,
            what: What::LawChanged,
            of: vec![Thing::Town(t)],
            at: look.board.towns.get(t).map(|l| l.middle),
            said: Said::new("state.seat.moves").with(Arg::Town(t)),
            because: Some(Said::new("state.because.seat_gone")),
            weight: 2.0,
        });
    }
}

/// New land begins without a government. One comes when the taxes of the law and what it has without them would keep a chamber of clerks,
/// when enough people at its seat can write to fill it, and when the councils of the towns have put together
/// what its clerks are paid until the first taxes are in. It goes when both would not keep half
/// of the chamber, or when nobody has sat there for a year.
fn stand(s: &mut State, look: &Look, tray: &mut Tray, force: &InForce) {
    let Some(town) = s.hall.town else { return };
    let Some(clerk) = hall::a_year_of(look, town, Task::Clerking) else { return };
    let least = clerk * look.given(&LEAST_CLERKS);
    // Before the first round of counting is over nobody can say.
    if s.sums.heads() <= 0.0 { return; }
    // Its woods keep its clerks as well as a tax does. While nobody governed, and by a law that taxes nothing nobody ever would, their rent lay in its chest for good.
    let could = s.hall.brings_itself(look.books) + sums::most(look, &sums::laid(&s.sums, force, &s.wide)) * if s.stands { s.hall.comes_in() } else { 1.0 };
    let stands = if s.book.forced {
        s.empty = None;
        true
    } else if s.stands {
        let empty = s.clerks_there() < A_FEW;
        s.empty = if empty { s.empty.or(Some(look.day)) } else { None };
        // Whoever takes in nothing lives on what lies in his chest, as long as it pays his house for another month.
        let lives_on = s.hall.at_hand(look) > (s.hall.need / 12.0).max(least / 12.0);
        (could > least / 2.0 || lives_on) && s.empty.is_none_or(|d| look.day.years_since(d) < 1.0)
    } else {
        could > least && called_for(s, look, tray, town)
    };
    if stands == s.stands { return; }
    s.stands = stands;
    s.empty = None;
    if !stands {
        s.hall.posts.all_go(|act| tray.book(Party::State, NO_ANSWER, act));
        s.hall.chores.clear();
        (s.level, s.hall.back) = (0.0, 0.0);
    }
    tray.tell(Happening {
        day: look.day,
        what: What::LawChanged,
        of: std::iter::once(Thing::Town(town)).chain(if stands { Vec::new() } else { laws_behind(look, force) }).collect(),
        at: look.board.towns.get(town).map(|l| l.middle),
        said: Said::new(if stands { "state.begins" } else { "state.ends" }).with(Arg::Town(town)),
        because: Some(Said::new(if stands { "state.because.can_pay" } else { by_law(force).unwrap_or(if could > least / 2.0 { "state.because.no_clerks" } else { "state.because.cannot_pay" }) })),
        weight: 3.0,
    });
}

/// What the laws themselves have to do with it that nothing comes in: they tax nothing, or they give away all of what they tax. A government fell in 1918 of two laws, one of 1881 and one of that August, and nobody said by which.
fn by_law(force: &InForce) -> Option<&'static str> {
    let others = force.tax_pay + force.tax_sales + force.tax_works;
    if others + force.tax_rent <= 0.0 { return Some("state.because.nothing_taxed"); }
    (others <= 0.0 && force.rent_to_all >= 1.0).then_some("state.because.given_away")
}

/// The laws to look at then: those that say what is taxed, and what becomes of it. None where they are not to blame.
fn laws_behind(look: &Look, force: &InForce) -> Vec<Thing> {
    if by_law(force).is_none() { return Vec::new(); }
    let says = |l: &facts::Law| l.answers.iter().flat_map(|a| &a.effects).any(|e| e.what.starts_with("law.tax.") || e.what == "law.rent_to_all" && force.rent_to_all > 0.0);
    look.facts.laws.iter().filter(|(_, l)| says(l)).map(|(id, _)| Thing::Law(id)).collect()
}

/// So small a part of the clerks that a government needs is none of them.
const A_FEW: f64 = 0.1;

/// Is there more than the hope of taxes for a government? The councils of the towns want one, for its judges and
/// its roads, and pay for its beginning out of what lies in their chests beyond what they need themselves. True on
/// the day on which enough of it is together and there is who could write.
fn called_for(s: &mut State, look: &Look, tray: &mut Tray, seat: TownId) -> bool {
    let Some(asks) = crate::order::founds(look, seat) else { return false };
    if asks.writers < look.given(&LEAST_CLERKS) || !s.councils.rows().iter().any(|c| c.stands) { return false; }
    s.hall.ask_for_purse(look, tray);
    let Some(chest) = s.hall.purse else { return false };
    let lacks = asks.chest - look.books.can_pay(chest).to_f64();
    if lacks <= 0.0 { return true; }
    let spares: Vec<(TownId, PurseId, f64)> = s
        .councils
        .iter()
        .filter(|(_, c)| c.stands)
        .filter_map(|(t, c)| Some((t, c.hall.purse?, (c.hall.at_hand(look) - c.hall.need / 12.0 * look.given(&IN_HAND)).max(0.0))))
        .collect();
    let all: f64 = spares.iter().map(|x| x.2).sum();
    // Each by what it can spare, and nobody all of that at once.
    for (t, from, spare) in spares { tray.book(Party::Council(t), NO_ANSWER, BookAct::Pay { from, to: chest, most: Coin::from_f64((spare * (lacks / all.max(1e-9)).min(1.0)).min(spare / 2.0)), why: Why::PublicPay }); }
    false
}

/// Pounds a year for which it buys silver.
fn for_silver(s: &State, look: &Look) -> f64 { look.facts.good(services::SILVER).map_or(0.0, |g| s.hall.spent.of(Why::Bought(look.facts.find.good_ware[g]))) }

/// Pounds that go out in a year, but for silver, which comes back as coin, for what it only takes to the bank, lends or moves from one purse of its own to another, and for what
/// it gives back because it has too much. What it gave back once went for an outlay, and it kept four months of that in hand.
fn goes_out(s: &State, look: &Look) -> f64 {
    let no_outlay: f64 = [Why::Saved, Why::Lent, Why::Moved, Why::Dividend].iter().map(|w| s.hall.spent.of(*w)).sum();
    (s.hall.spent.sum() - for_silver(s, look) - no_outlay).max(0.0)
}

/// Pounds a year that it lays out: what the laws promise, what it owes the towns for
/// what the law asks of them, its own house, and its debts.
fn lays_out(s: &State, look: &Look, force: &InForce) -> f64 {
    let p = sums::promised(look, &s.sums, force, &s.wide);
    let grants = grants(s, look);
    let house = s.hall.need + s.hall.mending(look) + build::saving(&s.hall, look);
    p.pensions + p.relief + p.care + p.grants + grants + house + s.hall.debts(look.books)
}

/// What of that it has to find in taxes: its woods, its firms and what it has at the bank bring in the rest. Below nothing where they bring more.
pub(crate) fn needs(s: &State, look: &Look, force: &InForce) -> f64 { lays_out(s, look, force) - s.hall.brings_itself(look.books) }

/// All that it has to raise in a year. The chest is filled up, or run down, within about a year, and what the towns still wait for is paid.
fn raises(s: &State, look: &Look, force: &InForce) -> Raises {
    let lays_out = lays_out(s, look, force);
    let unpaid: f64 = s.councils.rows().iter().map(|c| c.unpaid).sum();
    Raises::new(look, &s.hall, lays_out, lays_out, chest(s, look) - unpaid)
}

/// What the towns are paid in a year for what the law asks of them. What a school that is going up still wants is found once, and
/// stands for a hundred years: so the chest pays it, or lenders do, and the taxes no more than what that comes to by the year.
/// Taken in one year it would move them up and down with every school that is begun.
fn grants(s: &State, look: &Look) -> f64 { s.councils.rows().iter().filter(|c| c.stands).map(|c| c.grant - c.once + build::by_the_year(look, c.once)).sum() }

/// The government of an old country on the evening on which it is laid out: its taxes are as high as they
/// have to be, its clerks and judges are at their desks, and in its chest lies coin for the months that it
/// keeps in hand, for pensions and relief as well as for its own house.
pub(crate) fn as_ever(s: &mut State, look: &Look, tray: &mut Tray, force: &InForce) {
    if !s.stands { return; }
    s.hall.forget_ruins(look);
    let reach = reach(s, look, force);
    let could = sums::most(look, &sums::laid(&s.sums, force, &s.wide));
    chores::plan(&mut s.hall, look, force, &reach, &Mending::default(), could);
    let has = s.hall.as_ever(look, tray);
    let laid = sums::laid(&s.sums, force, &s.wide);
    let needs = needs(s, look, force);
    s.level = aims_at(look, force, &laid, needs, owes(s, look));
    s.able = if needs > 0.0 { (could / needs).min(1.0) } else { 1.0 };
    s.hall.took.add(Why::Tax, needs.min(could));
    s.hall.asks = needs.min(could);
    let more = Coin::from_f64(needs.min(could) / 12.0 * look.given(&IN_HAND) - has);
    if let (Some(purse), true) = (s.hall.purse, more.is_some()) { tray.book(Party::State, crate::slips::NO_ANSWER, BookAct::Coin { purse, coin: more }); }
}

fn set_taxes(s: &mut State, look: &Look, tray: &mut Tray, force: &InForce) {
    // Before the first round of counting is over there is nothing to go by.
    if s.sums.heads() <= 0.0 { return; }
    let raises = raises(s, look, force);
    let needs = raises.lays_out - raises.itself;
    // What does not come in is not counted on.
    let laid = sums::laid(&s.sums, force, &s.wide).map(|l| l.comes(s.hall.comes_in()));
    let chest = raises.fills;
    let wants = hall::bearable(look, &s.hall, &sums::laid(&s.sums, force, &s.wide), aims_at(look, force, &laid, raises.all(), owes(s, look)));
    s.level += (wants - s.level) * look.given(&MOVES);
    // What lies there beyond all that a year asks of it goes back to everybody. The coin that towns would borrow for their water and their schools waits for them, and so
    // does as much as the mint lays out for silver in a month. Whoever is let take nothing by the law lives on what lies there, unless its woods
    // bring all that it lays out.
    if by_law(force).is_none() || needs <= 0.0 {
        let waits = s.to_lend + for_silver(s, look) / 12.0;
        s.hall.gives_back(look, &raises, waits, look.given(&MOVES));
    } else {
        s.hall.back = 0.0;
    }
    s.told.gives_back(look, tray, None, s.hall.back, raises.lays_out);
    let p = sums::promised(look, &s.sums, force, &s.wide);
    let grants = grants(s, look);
    let brings: f64 = laid.iter().map(|l| l.brings(look, s.level)).sum();
    let parts = [p.pensions, p.relief, p.care, p.grants + grants, s.hall.need, s.hall.mending(look), s.hall.debts(look.books), chest, brings * (1.0 / s.hall.comes_in() - 1.0)];
    // What is taken of a pound, all four together, and not the level: that goes down when a law writes larger numbers, and nobody pays less for it.
    let taken = brings / laid.iter().map(|l| l.base).sum::<f64>().max(1e-9);
    // That nothing is taxed is no news of a lower tax: whoever set the law knows it, and what comes of it is told when it comes ([`by_law`]).
    if by_law(force).is_none() { s.told.moved(look, tray, None, taken, brings, parts); }
    // What cannot be had at any height is not paid out: everybody it was promised to gets
    // the same share of it.
    let could = sums::most(look, &laid);
    s.able = if needs > 0.0 { (could / needs).min(1.0) } else { 1.0 };
}

/// How high the four taxes should stand to find so much in a year. Where everybody gets what is left they are never lower than the law has them. Where debts are paid with it they go as high as that, or only as far as rids it of
/// all it owes within a year: at the full rates a country of 1752 with debts of three thousand pounds took in a hundred and fifty thousand and sat on them. Else they are as low as they can be.
fn aims_at(look: &Look, force: &InForce, laid: &[sums::Laid], need: f64, owes: f64) -> f64 {
    let needed = sums::level(look, laid, need);
    match force.left_over {
        1 => needed.max(1.0),
        2 if owes >= 1.0 => sums::level(look, laid, need + owes).min(1.0).max(needed),
        _ => needed,
    }
}

/// How high the four taxes would stand under other numbers of the law: as far on their way to where they should be as they are today.
fn level_under(s: &State, look: &Look, today: &InForce) -> impl Fn(&InForce) -> f64 {
    let (part, need) = (s.hall.comes_in(), raises(s, look, today).all());
    let owes = owes(s, look);
    let laid = move |force: &InForce| sums::laid(&s.sums, force, &s.wide).map(|l| l.comes(part));
    // When nothing is to be raised any more the taxes of today are on their way down and still bring something: other numbers are held against that.
    let brings: f64 = laid(today).iter().map(|l| l.brings(look, s.level)).sum();
    let need = if brings > 0.0 && aims_at(look, today, &laid(today), need, owes) <= 0.0 { brings } else { need };
    let aims = move |force: &InForce| aims_at(look, force, &laid(force), need, owes);
    let on_its_way = match aims(today) { aim if aim > 0.0 && s.level > 0.0 => s.level / aim, _ => 1.0 };
    move |force| aims(force) * on_its_way
}

/// A law has given the four taxes other numbers (`was` and `now`: the laws before and after it). They say how the burden is shared and not how heavy it is, so the
/// level goes to where as much comes in as the day before. It once stayed where it was until the next reviews, and from one morning in 1965 on, when the number for pay
/// went from 0.04 to 0.15, nearly four times as much was taken of every pay.
pub(crate) fn shared_anew(s: &mut State, look: &Look, was: &InForce, now: &InForce) {
    let now = InForce { tax_pay: now.tax_pay, tax_rent: now.tax_rent, tax_sales: now.tax_sales, tax_works: now.tax_works, ..*was };
    if now == *was || !s.stands || s.sums.heads() <= 0.0 { return; }
    let level = level_under(s, look, was)(&now);
    s.level = level;
}

/// What it still owes on all its loans.
pub(crate) fn owes(s: &State, look: &Look) -> f64 { s.hall.owes(look.books) }

/// What each of the four taxes would take of a pound under each of its answers. If one is laid heavier the other three become lighter, and so does the one itself where it stood alone: that no button says by its name.
fn would_take(s: &State, look: &Look, force: &InForce) -> Vec<(String, f64)> {
    let level = level_under(s, look, force);
    let mut out = Vec::new();
    for (id, law) in look.facts.laws.iter() {
        if !law.answers.iter().all(|a| a.effects.len() == 1 && a.effects[0].what.starts_with("law.tax.")) { continue; }
        for (n, a) in law.answers.iter().enumerate() {
            let rate = a.effects[0].to.unwrap_or(0.0);
            out.push((board::would_take(&law.name, &a.name), (rate * level(&s.book.if_were(look.facts, Some((id, n))))).min(1.0)));
        }
    }
    out
}

/// Of each pound that comes in, the part that goes to everybody by head: what is left when its clerks and judges, its debts and all that the laws promise are paid
/// and there is something in the chest. In a year in which less comes in or more is promised it is that much smaller, before anything else is.
pub(crate) fn for_everybody(s: &State, look: &Look, force: &InForce) -> f64 {
    if force.left_over != 1 || !s.stands || s.sums.heads() <= 0.0 { return 0.0; }
    let brings: f64 = sums::laid(&s.sums, force, &s.wide).iter().map(|l| l.comes(s.hall.comes_in()).brings(look, s.level)).sum();
    if brings > 0.0 { (1.0 - raises(s, look, force).all() / brings).clamp(0.0, 1.0) } else { 0.0 }
}

fn reach(s: &State, look: &Look, force: &InForce) -> Reach {
    Reach {
        people: s.sums.heads(),
        income: s.sums.towns.rows().iter().map(|t| t.income).sum(),
        dues: chores::dues(look, s.sums.heads(), force),
        ..Reach::default()
    }
}

fn keep_house(s: &mut State, look: &Look, tray: &mut Tray, force: &InForce) {
    takes_over(s, tray);
    s.hall.forget_ruins(look);
    s.hall.forget_lost(look);
    let reach = reach(s, look, force);
    // Its own house comes out of the same taxes as everything else, and first: without
    // clerks nothing comes in at all.
    let could = sums::most(look, &sums::laid(&s.sums, force, &s.wide)).max(s.hall.at_hand(look));
    chores::plan(&mut s.hall, look, force, &reach, &Mending::default(), could);
    build::start(&mut s.hall, look, tray, force, &reach, 0.0);
    // What it holds ready for the towns is not for its own clerks, and neither is what belongs to everybody and has not been handed out yet.
    s.hall.laid_by = look.board.towns_alive().filter_map(|(t, _)| s.councils.get(t)).map(|c| c.claim).sum::<f64>() + s.pot.to_f64();

    let short = s.able < 0.98;
    if short != s.short {
        s.short = short;
        if short { tell_short(look, tray, None, 0, by_law(force).map(|why| (why, laws_behind(look, force)))); }
    }
}

/// The houses that are the government's and stand with a council, for they were there before it was: the court of a new land. They are its own from now on, with the judges to pay.
pub(crate) fn takes_over(s: &mut State, tray: &mut Tray) {
    if s.hall.purse.is_none() { return; }
    for c in s.councils.rows_mut() {
        for p in c.hall.places.extract_if(.., |p| services::SERVICES[p.service as usize].whose == services::Whose::Seat) {
            tray.ground(c.hall.who, NO_ANSWER, GroundAct::Hand { site: p.site, to: Party::State });
            s.hall.places.push(p);
        }
    }
}

/// Once a month it looks at what the towns wish for that keeps their people from falling ill or teaches their children: water,
/// drains, schools. A town would save for years, or find no lender who waits thirty of them for his coin. The government
/// waits as long, and is lent to by people who would not lend to a town: so it lends what lies idle in its chest, and what it
/// can borrow for them it passes on at what it pays itself. The town pays it back out of its rate like any debt.
/// Returns what it has sent out today.
fn lend(s: &mut State, look: &Look, tray: &mut Tray) -> f64 {
    s.to_lend = 0.0;
    let Some(chest) = s.hall.purse else { return 0.0 };
    let idle = (s.hall.at_hand(look) - goes_out(s, look) / 12.0 * (look.given(&IN_HAND) + 1.0)).max(0.0) + s.for_towns;
    // Never more than lies there this morning: what was held for towns may be silver at the mint today, and a town would owe for coin
    // that never came.
    let mut idle = idle.min(s.hall.coin(look));
    let had = idle;
    let days = (look.given(&PAYS_BACK) * rate::YEAR) as i32;
    // What it pays itself on what it owes, or what a public body asks for waiting.
    let pays = s.hall.loans(look.books).into_iter().filter_map(|d| match look.books.deal(d).terms { Terms::Loan { rate, .. } => Some(rate.to_f64()), _ => None }).fold(cost::in_coin(look, look.given(&cost::PUBLIC_WAITS)), f64::max);
    // And no more than the law lets anybody take, whatever its own old loans cost it.
    let pays = cost::interest_most(look).map_or(pays, |most| pays.min(most));
    let mut order: Vec<TownId> = look.board.towns_alive().map(|t| t.0).collect();
    order.sort_by_key(|t| (look.chance.who(look.board.towns[*t].key).why("whose papers are read first").nth(look.day.0 as i64).draw(), *t));
    // Is there somebody for whom coin lies ready, and who has it on another day?
    let mut waits = false;
    for t in order {
        let Some(c) = s.councils.get_mut(t).filter(|c| c.stands) else { continue };
        let (Some(theirs), Some(wish)) = (c.hall.purse, c.hall.wish.as_ref()) else { continue };
        let Some(service) = build::service_of(wish) else { continue };
        // What the law orders it pays for whole anyway.
        if wish.paid > 0.0 || !services::SERVICES[service].is_for_health_or_school() { continue; }
        // From the hall it has what is laid by for it. The rest is a loan, if the town can bear it beside all else.
        let lacks = wish.cost - c.hall.laid_by;
        let could = sums::most(look, &[sums::Laid::new(c.base, 1.0)]);
        let free = could - (c.hall.need - c.hall.of_law) - c.hall.mending(look) - c.hall.debts(look.books);
        if lacks < cost::least_deed(look) || build::by_the_year(look, lacks) > free / 2.0 { continue; }
        // All of it or nothing: half a loan builds no waterworks.
        if lacks > idle { s.to_lend += lacks; continue; }
        // A council that meets today does so over the books of this morning. It would not find the coin there, forget what it was for, and be
        // lent as much again: so it has it next month.
        if crate::council::meets(look, look.board.towns[t].key) { waits = true; continue; }
        idle -= lacks;
        let coin = Coin::from_f64(lacks);
        tray.book(Party::State, NO_ANSWER, BookAct::Pay { from: chest, to: theirs, most: coin, why: Why::Lent });
        let terms = Terms::Loan { kind: LoanKind::Safe, lent: coin, owed: coin, rate: Price::from_f64(pays), days, against: Pledge::Taxes };
        let key = look.board.towns[t].key.and(look.day.0 as u64);
        tray.book(Party::Council(t), NO_ANSWER, BookAct::Agree(books::Deal { key, from: Party::Council(t), from_purse: theirs, to: Party::State, to_purse: chest, terms, since: look.day, until: Some(look.day + days), every: MONTH, behind: Coin::NONE, missed: 0, ended: None }));
        c.hall.laid_by += lacks;
        let years = lacks / build::saving(&c.hall, look).max(1e-9);
        crate::told::lent(look, tray, t, coin, service, years);
    }
    // What was borrowed for them goes first. If nobody wants it any more it is the chest's, which pays its lenders back when it is full.
    let left = if s.to_lend > 0.0 || waits { (s.for_towns - (had - idle)).max(0.0) } else { 0.0 };
    s.hall.held = (s.hall.held - (s.for_towns - left)).max(0.0);
    s.for_towns = left;
    s.to_lend = (s.to_lend - left).max(0.0);
    had - idle
}

/// Borrows when the chest runs low, against the taxes, and for what towns would have of it; pays back when it is full. The
/// lenders decide whether they trust it.
fn borrow(s: &mut State, look: &Look, tray: &mut Tray, force: &InForce) {
    let (Some(town), Some(purse)) = (s.hall.town, s.hall.purse) else { return };
    let month = goes_out(s, look) / 12.0;
    // What is held for the schools of the law is not there to pay lenders with.
    let coin = chest(s, look);
    let hand = look.given(&IN_HAND);
    // Where the law has debts paid first, the wishes of the towns wait for it.
    let for_towns = if force.left_over == 2 { 0.0 } else { s.to_lend };
    if coin > month * (hand + 2.0) && for_towns <= 0.0 {
        // One loan at a time, the oldest first, and not every day.
        if !look.day.is_turn_of(look.chance.who(s.hall.key), MONTH, "pays back") { return; }
        s.hall.pays_back(look, tray, (coin - month * (hand + 1.0)).min(s.hall.at_hand(look) - month));
        return;
    }
    let ware = look.facts.ware(Ware::Loan(LoanKind::Safe));
    if month <= 0.0 || !look.meets(town, ware) { return; }
    // What brings the chest back to where it should be, and what towns ask for that is not there. It takes less when it is dear.
    let lacks = if coin > month { 0.0 } else { month * hand - coin } + for_towns;
    // For less than that nobody writes a deed.
    if lacks < cost::least_deed(look) { return; }
    tray.bid(town, ware, Bid {
        who: Party::State,
        purse,
        store: None,
        steps: market::steps(Price::from_f64(cost::in_coin(look, look.given(&cost::PUBLIC_WAITS))), Amount::from_f64(lacks), 1.0),
        spend: Coin::from_f64(lacks),
        days: (look.given(&PAYS_BACK) * rate::YEAR) as i32,
        pledge: Some(Pledge::Taxes),
    });
}

/// The mint buys silver at its seat at a price that never changes, because a pound is so
/// many grams of it. Everybody knows that price ([`board::Board::mints`]), so nobody sells there for less. So coin grows as long as digging silver costs less than a pound a
/// pound, and stops by itself when it costs more. `sent` has left the chest for the towns today.
fn mint(s: &mut State, look: &Look, tray: &mut Tray, sent: f64) {
    let (Some(town), Some(purse), Some(store)) = (s.hall.town, s.hall.purse, s.hall.store) else { return };
    let Some(silver) = look.facts.good(services::SILVER) else { return };
    // What was bought yesterday is struck today, and comes out as coin tomorrow.
    let lies = look.books.has(store, silver);
    if lies.is_some() {
        let tag = s.slips.write(look.day, Asked::Silver(lies));
        tray.book(Party::State, tag, BookAct::Run { store, takes: vec![(silver, lies)], gives: Vec::new(), why: Why::UsedUp, rest: books::Rest::Coined });
    }
    let ware = look.facts.find.good_ware[silver];
    for (who, to, much) in std::mem::take(&mut s.owes_for_silver) {
        let his = Some(to).filter(|p| look.books.get_purse(*p).is_some_and(|p| p.owner == who && !p.closed)).or_else(|| look.books.purses_of(who).first().copied());
        if let Some(to) = his { pay_for_silver(s, look, tray, [purse, to], much, ware); }
    }
    if !look.meets(town, ware) { return; }
    let pays = mint_pays(look.givens, look.facts, silver);
    // It pays out of the chest and has it back in two days, so it can buy with all of it
    // but what the wages of the week need.
    let spend = Coin::from_f64(s.hall.coin(look) - sent - goes_out(s, look) / rate::WEEKS_IN_YEAR).at_least_none();
    if spend.is_none() || pays.0 <= 0 { return; }
    let much = pays.buys(spend);
    let none = (Price(0), Amount::NONE);
    tray.bid(town, ware, Bid { who: Party::State, purse, store: Some(store), steps: [(pays, much), none, none, none], spend, days: 0, pledge: None });
}

/// Pounds struck from one measure of silver.
fn coin_in(look: &Look, silver: GoodId) -> f64 { look.given(&MINT_PRICE) * look.facts.goods[silver].weight_t }

/// What of that whoever brings it is paid.
pub(crate) fn mint_pays(givens: &Givens, all: &facts::Catalogue, silver: GoodId) -> Price {
    Price::from_f64(givens.get(&MINT_PRICE) * all.goods[silver].weight_t * (1.0 - givens.get(&MINT_KEEPS)))
}

/// The mint weighs the silver and pays the same for it to everybody, whatever he asked at his stall: what its price is above that
/// comes on top the same evening. Else whoever knows least of prices would make the government rich, and the coin that was
/// struck of his silver would lie in its chest and never come to anybody.
pub(crate) fn pays_in_full(s: &mut State, look: &Look, tray: &mut Tray, t: &board::TradeDone) {
    let (Some(chest), Ware::Good(silver)) = (s.hall.purse, look.facts.wares[t.ware]) else { return };
    let lacks = mint_pays(look.givens, look.facts, silver).of(t.amount) - t.coin;
    let Some(to) = look.books.purse_at(t.seller, t.town).filter(|_| lacks.is_some()) else { return };
    pay_for_silver(s, look, tray, [chest, to], lacks, t.ware);
}

fn pay_for_silver(s: &mut State, look: &Look, tray: &mut Tray, [from, to]: [PurseId; 2], much: Coin, silver: WareId) {
    let tag = s.slips.write(look.day, Asked::ForSilver(to, much));
    tray.book(Party::State, tag, BookAct::Pay { from, to, most: much, why: Why::Bought(silver) });
}

/// What the government has for the needs of the day, with the silver that it bought and will have back as coin the day after
/// tomorrow. Else its chest is empty on one day and full on the next, and with it go the taxes.
fn chest(s: &State, look: &Look) -> f64 {
    let lies = s.hall.store.zip(look.facts.good(services::SILVER)).map_or(0.0, |(store, silver)| look.books.has(store, silver).to_f64() * coin_in(look, silver));
    let owes: f64 = s.owes_for_silver.iter().map(|o| o.2.to_f64()).sum();
    (s.hall.at_hand(look) + s.at_mint + lies - owes).max(0.0)
}

/// The silver is melted: now there is that much more coin in the region.
pub(crate) fn struck(s: &mut State, look: &Look, tray: &mut Tray, silver: Amount, share: f64) {
    let (Some(purse), Some(good)) = (s.hall.purse, look.facts.good(services::SILVER)) else { return };
    let coin = Coin::from_f64(coin_in(look, good) * silver.to_f64() * share);
    if coin.is_some() { tray.book(Party::State, NO_ANSWER, BookAct::Coin { purse, coin }); }
    s.at_mint += coin.to_f64();
}

/// Told once when the money ends, and not again until it has been enough in between.
pub(crate) fn tell_short(look: &Look, tray: &mut Tray, town: Option<TownId>, cut: u16, by: Option<(&'static str, Vec<Thing>)>) {
    let (why, laws) = by.unwrap_or(("state.because.no_rate_enough", Vec::new()));
    let mut said = Said::new(if town.is_some() { "state.short.town" } else { "state.short" });
    if let Some(t) = town { said = said.with(Arg::Town(t)).with(Arg::Number(cut as f64, Unit::Count)); }
    tray.tell(Happening {
        day: look.day,
        what: What::TreasuryShort,
        of: std::iter::once(town.map_or(Thing::Region, Thing::Town)).chain(laws).collect(),
        at: town.and_then(|t| look.board.towns.get(t)).map(|l| l.middle),
        said,
        because: Some(Said::new(why)),
        weight: if town.is_some() { 0.6 } else { 2.0 },
    });
}
