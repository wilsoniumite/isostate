//! What came of it: runs that were done or fell short, sales, hands hired, plants
//! finished, and what others called.

use crate::Works;
use crate::begin::weight;
use crate::given::*;
use crate::market_day;
use crate::memory::*;
// Also a line on the ground, in `base`. Here it is a plant.
use crate::memory::Line;
use crate::{machine, mend, mine, road, tag, week};
use base::*;
use board::{Call, Done, Happening, Look, ProjectWhat, Thing, Tray, What, WorksState};
use books::{BookAct, BookDone, Terms, Why};
use facts::Ware;
use land::GroundDone;
use rayon::prelude::*;

pub fn hear(all: &mut Works, look: &Look, done: &Done, tray: &mut Tray) {
    base::timed!("hear/works/answers", answers(all, look, done, tray));
    base::timed!("hear/works/trades", trades(all, look, done, tray));
    errands(all, done);
    base::timed!("hear/works/paid", paid(all, look, done, tray));
    base::timed!("hear/works/received", received(all, look, done, tray));
    base::timed!("hear/works/markets", markets(all, look));
    // Many tracts change their market on one day, and few of them have a works on them.
    if done.calls.iter().any(|c| matches!(c, Call::District { .. })) {
        // Those that lie in the pieces of ground out of which these tracts were ever cut, by the boxes round them. On which tract is only asked of these.
        let whole = |tract: TractId| std::iter::successors(look.land.tracts.get(tract), |t| look.land.tracts.get(t.from?)).last().map(|t| t.edge.bounds());
        let near: Vec<geo::Bounds> = done.calls.iter().filter_map(|c| if let Call::District { tract, .. } = c { whole(*tract) } else { None }).collect();
        let may_lie = |w: &Workplace| w.site.is_some() && !w.is_gone() && near.iter().any(|b| b.holds(w.at));
        let mut on: Vec<(TractId, WorksId)> = all.works.rows().par_iter().enumerate().filter(|(_, w)| may_lie(w)).filter_map(|(n, w)| Some((look.land.tract_at(w.at)?, WorksId::new(n)))).collect();
        on.sort_unstable();
        for call in &done.calls {
            let Call::District { tract, to, .. } = call else { continue };
            let from = on.partition_point(|o| o.0 < *tract);
            for (_, id) in on[from..].iter().take_while(|o| o.0 == *tract) { all.district(*id, *to, look, tray); }
        }
    }
    base::timed!("hear/works/dug by hand", all.dug_by_hand(look, done));
    base::timed!("hear/works/calls", for call in &done.calls { heard(all, look, call, tray); });
    // On the evenings on which an old country is laid out nobody has acted yet.
    if all.laid_out && look.board.groups.rows().iter().any(|g| g.gone.is_none()) && all.firms.rows().iter().all(|f| f.purse.is_some()) {
        all.laid_out = false;
        all.first_masters(look, tray);
    }
    all.works.rows_mut().par_iter_mut().enumerate().filter(|(_, w)| w.small && w.touched == look.day).for_each(|(n, w)| w.told_own = crate::masters::line(WorksId(n as u32), w, look));
}

// ---------------------------------------------------------------- answers

fn answers(all: &mut Works, look: &Look, done: &Done, tray: &mut Tray) {
    for (who, asked, what) in &done.book {
        let (kind, n) = tag::split(*asked);
        // What is gone has its place behind the last, where nothing is found.
        let n = match (*who, kind) {
            (Party::Works(id), tag::RUN | tag::FIT) => all.stands_now(id, n).unwrap_or(usize::MAX),
            (Party::Works(id), tag::MEND) => all.works.get(id).and_then(|w| mend::done_now(w, n)).unwrap_or(usize::MAX),
            _ => n,
        };
        match (*who, what) {
            (Party::Works(id), BookDone::Opened(purse, store)) if kind == tag::OPEN => opened(all, id, *purse, *store, look, tray),
            (Party::Firm(id), BookDone::Opened(purse, _)) if kind == tag::OPEN => {
                if let Some(f) = all.firms.get_mut(id) { f.purse = Some(*purse); }
            }
            (Party::Works(id), BookDone::Ran(_) | BookDone::Refused) => {
                let Some(w) = all.works.get_mut(id) else { continue };
                // Of what the books refuse nothing was done.
                let share = &if let BookDone::Ran(share) = what { *share } else { 0.0 };
                match kind {
                    tag::RUN => {
                        // All that was asked for today is out of the store.
                        for s in &mut w.shelves { s.is_out(1.0); }
                        let Some(line) = w.lines.get(n) else { continue };
                        let runs = line.asked * share;
                        let good = line.main(look.facts);
                        for (tool, much) in std::mem::take(&mut w.lines[n].using) {
                            if much <= 0.0 { continue; }
                            put(&mut w.old, tool, much * share);
                            // Wear that was to be made good and was not is still to come.
                            if let Some(s) = w.shelf(tool) { w.shelves[s].owed += much * (1.0 - share); }
                        }
                        week::done(w, n, runs, look);
                        if runs > 0.0 { first_time(all, id, good, look, tray); }
                    }
                    tag::MEND if *share > 0.98 => mend::finished(id, w, n, look, tray),
                    // Something was not there after all. It is bought again.
                    tag::MEND => {
                        if let Some(m) = w.mends.get_mut(n) { m.done = 0.9; }
                    }
                    tag::FIT => machine::stands(id, w, n, *share, look, tray),
                    tag::DRAW => {
                        if let Some(s) = w.shelves.get_mut(n) { s.is_out(*share); }
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }
    for (who, asked, what) in &done.ground {
        let (kind, n) = tag::split(*asked);
        if *who == Party::Nobody && kind == tag::COMMON { all.fenced(n, what); }
        let Party::Works(id) = *who else { continue };
        let n = all.stands_now(id, n).unwrap_or(usize::MAX);
        let Some(w) = all.works.get_mut(id) else { continue };
        if let (tag::GROUND, Ok(GroundDone::Site(site))) = (kind, what) {
            w.site = Some(*site);
            w.touched = look.day;
            if let Some((edge, level_m)) = w.fills.take() { tray.ground(*who, tag::of(tag::GROUND, 1), land::GroundAct::Flood { dam: *site, edge, level_m }); }
        }
        if kind != tag::DIG { continue; }
        let Some(line) = w.lines.get(n) else { continue };
        let found: f64 = match what {
            Ok(GroundDone::Tonnes(t)) => t.iter().map(|a| a.to_f64()).sum(),
            _ => 0.0,
        };
        let good = line.main(look.facts);
        let runs = found / (line.out(look.facts) * mine::tonnes(look, good)).max(1e-12);
        if runs > 0.0 {
            let barren = runs * look.facts.recipes[line.recipe].waste_t;
            if let Some(lode) = &mut w.lode { mine::brought_up(lode, found, barren, look); }
            // It is brought to the surface tomorrow, with what that takes.
            week::start(id, w, n, runs, Why::Dug, look, tray);
        } else {
            week::done(w, n, 0.0, look);
        }
    }
    all.pulled_down.clear();
}

fn opened(all: &mut Works, id: WorksId, purse: PurseId, store: StoreId, look: &Look, tray: &mut Tray) {
    let Some(w) = all.works.get_mut(id) else { return };
    w.purse = Some(purse);
    w.store = Some(store);
    w.touched = look.day;
    if let Some(gift) = w.gift.take() {
        let who = Party::Works(id);
        if gift.coin > 0.0 { tray.book(who, 0, BookAct::Coin { purse, coin: Coin::from_f64(gift.coin) }); }
        let gives: Vec<(GoodId, Amount)> = gift.goods.iter().map(|(g, a)| (*g, Amount::from_f64(*a))).filter(|g| g.1.is_some()).collect();
        if !gives.is_empty() { tray.book(who, 0, BookAct::Run { store, takes: Vec::new(), gives, why: Why::ByHand, rest: books::Rest::Usual }); }
    }
}

/// The first time a works anywhere makes something is worth telling.
fn first_time(all: &mut Works, id: WorksId, good: GoodId, look: &Look, tray: &mut Tray) {
    all.made.grow_to(look.facts.goods.len(), false);
    if all.made[good] { return; }
    all.made[good] = true;
    // On the day the old country was laid out nothing was new.
    if look.day.0 < 0 { return; }
    let w = &all.works[id];
    tray.tell(Happening {
        day: look.day,
        what: What::GoodFirst,
        of: vec![Thing::Good(good), Thing::Works(id), Thing::Town(w.town)],
        at: Some(w.at),
        said: Said::new("works.good_first").with(Arg::Good(good)).with(Arg::Town(w.town)),
        because: None,
        weight: 1.5,
    });
}

// ---------------------------------------------------------------- the markets

fn trades(all: &mut Works, look: &Look, done: &Done, tray: &mut Tray) {
    for t in &done.trades {
        if let Party::Works(id) = t.seller
            && let Some(w) = all.works.get_mut(id)
            && let Ware::Good(good) = look.facts.wares[t.ware]
        {
            let amount = t.amount.to_f64();
            w.accounts.month.sales += t.coin.to_f64();
            // What was let go on trust stands out now, until the master looks into his book again.
            w.tab.owed += t.later.to_f64();
            w.tab.line.lets = (w.tab.line.lets - t.later).at_least_none();
            road::passes(w, good, amount, true, t.buyer, look);
            if let Some(s) = w.shelf(good)
                && amount > 0.0
            {
                w.shelves[s].sold += amount;
                w.shelves[s].last = look.day;
            }
        }
        let Party::Works(id) = t.buyer else { continue };
        let Some(w) = all.works.get_mut(id) else { continue };
        match look.facts.wares[t.ware] {
            Ware::Good(good) => {
                let amount = t.amount.to_f64();
                w.accounts.month.goods += t.coin.to_f64();
                w.tab.owes += t.later.to_f64();
                // The looms that its founder had counted among the outlay.
                if w.promised.is_some() && w.lines.iter().any(|l| l.sum.helps.iter().any(|h| h.good == good)) && let Some(p) = &mut w.promised { p.buys_machines(t.coin.to_f64()); }
                road::passes(w, good, amount, false, t.seller, look);
                let Some(s) = w.shelf(good) else { continue };
                // Whoever waits for an engine and gets a hundredth of one waits as he did.
                let crumb = look.facts.goods[good].turns.is_some() && amount < 0.5 * crate::machine::lacking(w, good, look);
                let shelf = &mut w.shelves[s];
                shelf.bidding = crumb;
                if !crumb { shelf.vain = 0; }
                if amount > 0.0 {
                    shelf.usual += (t.coin.to_f64() / amount - shelf.usual) * amount / (amount + shelf.known_by(amount));
                }
                let g = &look.facts.goods[good];
                if fleeting(g) {
                    // Current and hours of service lie in no store. His plants use them as they run, and what none of them used he does not buy again, as by a meter.
                    shelf.drawn += amount;
                } else if quick(g) && shelf.need > 0.0
                    && let Some(store) = w.store
                {
                    // Milk goes into the vat the next morning, whatever day the cheese is made.
                    shelf.drawing += amount;
                    let takes = vec![(good, Amount::from_f64(shelf.drawing))];
                    tray.book(Party::Works(id), tag::of(tag::DRAW, s), BookAct::Run { store, takes, gives: Vec::new(), why: Why::UsedUp, rest: books::Rest::InHand });
                }
            }
            Ware::Hours(trade) => {
                let hours = t.amount.to_f64();
                let Some(new) = w.jobs.took_on(look, t) else { continue };
                // By what a day of it comes to, which is rounded up to a millionth of a pound, until he reads the wage itself in the books (`month::still_here`).
                new.wage = if t.coin.is_some() { t.coin.to_f64() / hours } else { cost::wage(look, w.town, trade) };
                if let Some(p) = w.post(trade) {
                    w.posts[p].have += hours;
                    w.posts[p].bidding = false;
                    w.posts[p].vain = 0;
                }
                // The gate was shut on the morning of the day on which they were hired. They stood in its pay until it next sat down with its books, for up to 38 days.
                if w.is_cold() { market_day::let_all_go(id, w, tray); }
            }
            // For a promise of others that he passed on he owes nothing.
            Ware::Loan(_) => w.loans.extend(t.deal.filter(|d| matches!(look.books.deal(*d).terms, Terms::Loan { .. }))),
            // Of rooms that a row hired on the day on which it ended the books see to what was agreed (`world::over`).
            Ware::Room(_) => if !w.is_gone() { w.leases.extend(t.deal) },
            Ware::Ground(_) => {}
        }
    }
}

/// What the way cost of all that was fetched for it from other towns. That belongs to what the stuff costs, as much as what the seller had for it ([`trades`]).
fn errands(all: &mut Works, done: &Done) {
    for e in &done.errands {
        let Party::Works(id) = e.who else { continue };
        let Some(w) = all.works.get_mut(id) else { continue };
        w.accounts.month.goods += e.freight.to_f64();
        if let Some(s) = w.shelf(e.good) { let (shelf, much) = (&mut w.shelves[s], e.much.to_f64()); shelf.usual += e.freight.to_f64() / (much + shelf.known_by(much)); }
    }
}

/// Wages, interest and repayments that fell due this morning, and the last wages and rents of what has ended today.
fn paid(all: &mut Works, look: &Look, done: &Done, tray: &mut Tray) {
    let mut short: Vec<WorksId> = Vec::new();
    for (k, last) in done.kept.iter().map(|k| (k, false)).chain(done.ended.iter().map(|k| (k, true))) {
        let deal = look.books.deal(k.deal);
        let Party::Works(id) = deal.from else { continue };
        let Some(w) = all.works.get_mut(id) else { continue };
        match deal.terms {
            Terms::Job { .. } => {
                w.accounts.month.wages += k.paid.to_f64();
                if !last && k.paid < k.due && short.last() != Some(&id) { short.push(id); }
            }
            Terms::Loan { .. } => w.accounts.month.lenders += k.paid.to_f64(),
            Terms::Lease { .. } | Terms::Dues { .. } => w.accounts.month.dues += k.paid.to_f64(),
            _ => {}
        }
    }
    short.sort_unstable();
    short.dedup();
    for id in short {
        // Whoever cannot pay his hands has too many. A quarter of them go today, and the
        // plan shrinks with them; it grows again when there is coin.
        let w = &mut all.works[id];
        w.short = w.short.saturating_add(1);
        for l in &mut w.lines { l.wished *= 0.75; }
        for p in 0..w.posts.len() {
            let (trade, many) = (w.posts[p].trade, w.posts[p].have * 0.25);
            if many > 0.0 { market_day::let_go(id, w, trade, many, tray, look); }
        }
    }
}

/// Coin that came in for a plan, coin that builders have drawn for one, what a firm was
/// paid on its shares in others, and tolls that works have paid: for their carts, and for the wire and the pipe through which they sell.
fn received(all: &mut Works, look: &Look, done: &Done, tray: &mut Tray) {
    for r in &done.received {
        match (r.to, r.why) {
            (Party::Firm(id), Why::Founded) if all.firms.get(id).is_some() => if !all.bought_in(id, r.coin, tray) { all.paid_in(id, r.from, r.coin, look, tray) },
            (Party::Firm(id), Why::Share | Why::WoundUp) => {
                if let Some(f) = all.firms.get_mut(id) { f.quarter += r.coin.to_f64(); }
            }
            // House and shop have one purse. What a family has put in for hides is no living that it had from the shop.
            (Party::Works(id), Why::Moved) if matches!(r.from, Party::Group(_)) => {
                if let Some(w) = all.works.get_mut(id) { w.accounts.month.home -= r.coin.to_f64(); }
            }
            (_, Why::Toll) => {
                if let Party::Works(id) = r.from
                    && let Some(w) = all.works.get_mut(id)
                {
                    w.accounts.month.dues += r.coin.to_f64();
                }
            }
            (Party::Project(_), Why::Founded) => {
                if let Party::Works(id) = r.from
                    && let Some(w) = all.works.get_mut(id)
                {
                    w.pledged = (w.pledged - r.coin).at_least_none();
                }
            }
            _ => {}
        }
    }
}

/// After today's markets: what the sales say, and who came home with nothing.
fn markets(all: &mut Works, look: &Look) {
    let today = look.day.of_week() as u8;
    // Each for itself.
    all.works.rows_mut().par_iter_mut().filter(|w| !w.is_gone()).for_each(|w| {
        for s in 0..w.shelves.len() {
            if w.shelves[s].weekday != today { continue; }
            crate::stores::lived(w, s, look);
            if w.shelves[s].bidding {
                w.shelves[s].bidding = false;
                w.shelves[s].vain = w.shelves[s].vain.saturating_add(1);
            }
            market_day::after(w, s, look);
        }
        if w.stands() && w.key.0 % 7 == today as u64 { crate::stores::paid_for(w, look); }
        for p in &mut w.posts {
            if p.weekday == today && p.bidding {
                p.bidding = false;
                p.vain = p.vain.saturating_add(1);
            }
        }
    });
}

// ---------------------------------------------------------------- calls

fn heard(all: &mut Works, look: &Look, call: &Call, tray: &mut Tray) {
    match call {
        Call::Built { project, for_whom: Party::Works(id), what: ProjectWhat::Plant { build, size, recipes, lode, rooms, .. }, site, cost, .. } => {
            built(all, *id, *project, *build, *size as f64, recipes, *lode, *site, *rooms, *cost, look, tray);
        }
        Call::GivenUp { project, for_whom: Party::Works(id), what, why, .. } => {
            let recipe = if let ProjectWhat::Plant { recipes, .. } = what { recipes.first().copied() } else { None };
            given_up(all, *id, *project, recipe, why, look, tray);
        }
        Call::Learnt { town, idea, .. } => all.first_hears(look, *town, *idea),
        // A new way may lead past somebody's gate.
        Call::Built { what: ProjectWhat::Way { .. }, town, .. } => {
            for w in all.works.rows_mut().iter_mut().filter(|w| w.has_ground() && w.town == *town) { w.road.on = None; }
        }
        Call::Sits { by, works, hours, worth } => {
            if let Some(w) = all.works.get_mut(*works) { crate::masters::sits(w, *by, *hours as f64, *worth as f64, look); }
        }
        Call::ShopsPass { from, to, works, shops, why } => all.shops_pass(*works, *from, *to, *shops, why, look, tray),
        Call::Opened { owner: Party::Works(id), purse, store } => {
            // Heard already on the evening it was opened, unless somebody else asked for it.
            if all.works.get(*id).is_some_and(|w| w.purse.is_none() && !w.is_gone()) { opened(all, *id, *purse, *store, look, tray); }
        }
        Call::Opened { owner: Party::Firm(id), purse, .. } => {
            if let Some(f) = all.firms.get_mut(*id) { f.purse = f.purse.or(Some(*purse)); }
        }
        Call::TakeWalls { works, by, from, to, coin } => all.walls_taken(*works, *by, (*from, *to, *coin), look, tray),
        Call::Failed { who, to, .. } => all.failed(*who, *to, look, tray),
        // What was entered as sold brought nothing after all.
        Call::NotPaid { to: Party::Works(id), lost, lent: None, .. } => {
            if let Some(w) = all.works.get_mut(*id) { w.accounts.month.dues += lost.to_f64(); }
        }
        Call::TownGone { town, into } => all.town_gone(*town, *into, look, tray),
        _ => {}
    }
}

/// The builders are done. The plant is taken over, and from now on it makes something.
#[allow(clippy::too_many_arguments)]
fn built(all: &mut Works, id: WorksId, project: ProjectId, build: BuildId, size: f64, recipes: &[RecipeId], lode: Option<BedId>, site: Option<SiteId>, rooms: bool, cost: Coin, look: &Look, tray: &mut Tray) {
    let gone = &all.dug;
    let Some(w) = all.works.get_mut(id) else { return };
    let Some(recipe) = recipes.first().copied() else { return };
    let facts = look.facts;
    let at = w.coming.iter().position(|c| c.project == Some(project)).or_else(|| w.coming.iter().position(|c| c.recipe == recipe));
    let change = at.is_some_and(|n| w.coming.remove(n).change);
    if w.is_gone() || w.has_homes() { return; }
    w.nothing_more_comes(look.day);
    if let Some(site) = site {
        if !w.has_ground() {
            // Small ones are houses among houses: their ground is the town's kind of ground.
            tray.ground(Party::Works(id), 0, land::GroundAct::Leave { site, to: (land::Use::Town, Party::Works(id)) });
        } else if w.site.is_none_or(|s| s == site || look.land.sites.get(s).is_none_or(|s| s.gone.is_some())) {
            // A second yard, elsewhere, is held beside the first and given back with it ([`Works::fold`]).
            let first = w.site.replace(site).is_none();
            if let Some(s) = look.land.sites.get(site) { w.at = s.gate; }
            // It was planned for the spot that was thought of. The builders may have had to go a little further, and the ore is
            // as deep as it is there. So it is for one that lost its old ground while they were at work.
            if first && let Some(l) = w.lode.filter(|l| l.dug_t <= 0.0 || w.lines.is_empty()) { w.lode = mine::next_ore(look, l.bed, w.at, gone.near(look, l.bed, w.at)).map(|now| Working { open: l.open, ..now }).or(w.lode); }
        }
    }
    if let Some(bed) = lode
        && w.lode.is_none_or(|l| l.bed != bed)
    {
        w.lode = mine::next_ore(look, bed, w.at, gone.near(look, bed, w.at));
    }
    if let Some(l) = &mut w.lode { l.open = l.open || mine::from_above(look, build); }

    // A new way starts part of the way to being good at it, and the hands who worked the
    // old one bring some of what they know.
    let of_town = crate::sums::town_skill(look, w.town, recipe) * look.given(&NEW_HANDS);
    let knows = w.lines.iter().filter(|l| l.recipe == recipe).map(|l| l.skill as f64).fold(0.0, f64::max);
    let skill = of_town.max(knows);
    // Of one kind and small, they are counted together; the mean of old and new is their
    // wear.
    let way = facts::load::way_name(&facts.recipes[recipe].name);
    // For small pits it is one way of digging, however deep they have got.
    let same = w.lines.iter().position(|l| w.small && l.build == build && l.is_lit() && (l.recipe == recipe || w.lode.is_some() && facts::load::way_name(&facts.recipes[l.recipe].name) == way));
    let line = match same {
        Some(n) => {
            let l = &mut w.lines[n];
            let share = size / (l.size + size).max(1e-9);
            let one = l.size / l.count.max(1) as f64;
            for worn in &mut l.worn { *worn *= 1.0 - share as f32; }
            let new = mend::lasts_of(look, w.town, build, w.mind.patience);
            for (lasts, new) in l.lasts.iter_mut().zip(new) { *lasts += (new - *lasts) * share as f32; }
            l.hired = (l.hired as f64 * (1.0 - share) + if rooms { share } else { 0.0 }) as f32;
            l.size += size;
            // As many more as there are of the usual size.
            l.count += how_many(size, one);
            l.paid += cost.to_f64();
            n
        }
        None => {
            let mut l = Line::new(recipe, build, size, 1, look.day.year(), cost.to_f64(), skill, mend::lasts_of(look, w.town, build, w.mind.patience));
            l.sky = cost::by_sky(look, w.at, recipe);
            l.hired = if rooms { 1.0 } else { 0.0 };
            l.wished = look.given(&FIRST_SALES) * l.most(facts);
            w.lines.push(l);
            w.lines.len() - 1
        }
    };
    // Where the player has closed the place it stands cold with the rest.
    let Some(was) = all.opens(id, line, look) else { return };
    let w = &mut all.works[id];
    if w.road.on.is_none() { road::see_to(w, look); }
    if let Some((sum, fuel)) = crate::sums::reckon(&w.lines[line], w, look) {
        w.lines[line].sum = sum;
        w.lines[line].fuel = fuel;
    }
    let first = matches!(was, WorksState::Rising);
    week::set_out(w, look);
    // The founder sold some of it before the roof was on: so much is asked for in the
    // first weeks, until the shop hears for itself.
    let l = &w.lines[line];
    let start = look.given(&FIRST_SALES) * l.most(facts) * l.out(facts);
    let main = l.main(facts);
    if let Some(s) = w.shelf(main) {
        w.shelves[s].flow = w.shelves[s].flow.max(start);
        w.shelves[s].last = look.day;
    }
    w.touched = look.day;

    let hands = w.lines[line].sum.hands.iter().map(|h| h.1).sum::<f64>() * w.lines[line].most(facts) / DAYS / crate::sums::day_hours(look, w.town);
    if w.small { return; }
    let digs = facts.recipes[recipe].digs.is_some();
    let (what, said) = match (first, change) {
        _ if matches!(was, WorksState::Cold | WorksState::Derelict) => (What::WorksReopened, "works.reopened"),
        (true, _) if digs => (What::MineSunk, "works.mine_sunk"),
        (true, _) => (What::WorksOpened, "works.opened"),
        (false, true) => (What::WorksChanged, "works.changed"),
        (false, false) => (What::WorksGrew, "works.grew"),
    };
    // What only its founder hoped for is not told as if it were so.
    let daring = w.origin.filter(|_| first).map(|o| o.daring).unwrap_or_default();
    let because = w.told.as_ref().map(|t| {
        let why = if daring.counts_on.is_some() { "works.why.far" } else if daring.against_the_sums() { "works.why.against" } else { "works.why.founded" };
        let said = Said::new(why).with(Arg::Good(t.good)).with(Arg::Town(w.town)).with(Arg::Price(Price::from_f64(t.price_left))).with(Arg::Price(Price::from_f64(t.price_left - t.lines.last().copied().unwrap_or(0.0))));
        if let Some(good) = daring.counts_on { said.with(Arg::Good(good)) } else { said }
    });
    let mut of = vec![Thing::Works(id), Thing::Firm(w.firm), Thing::Town(w.town), Thing::Good(main), Thing::Project(project)];
    of.extend(lode.map(Thing::Bed));
    let said = if what == What::WorksReopened { Said::new(said).with(Arg::Works(id)).with(Arg::Town(w.town)) } else { Said::new(said).with(Arg::Works(id)).with(Arg::Good(main)).with(Arg::Town(w.town)).with(Arg::Recipe(recipe)) };
    tray.tell(Happening {
        day: look.day,
        what,
        of,
        at: Some(w.at),
        said,
        because,
        weight: weight(hands),
    });
}

/// How many small ones so much plant is, when one of them is so large.
fn how_many(size: f64, one: f64) -> u32 { ((size / one.max(1e-9) + 0.5).floor() as u32).max(1) }

/// The builders have stopped for good. A works that never opened is folded up, and its
/// backers have back what was not spent.
fn given_up(all: &mut Works, id: WorksId, project: ProjectId, recipe: Option<RecipeId>, why: &Said, look: &Look, tray: &mut Tray) {
    let Some(w) = all.works.get_mut(id) else { return };
    let at = w.coming.iter().position(|c| c.project == Some(project)).or_else(|| w.coming.iter().position(|c| c.project.is_none() && recipe.is_none_or(|r| c.recipe == r)));
    // Called off here before it was given up there: nobody has to be told of it again.
    let Some(at) = at else { return };
    let gone = w.coming.remove(at);
    w.rents = (w.rents - gone.rooms).max(0.0);
    // The ground that the builders had staked for it was never its own, and goes back with them.
    if w.site.is_some_and(|s| look.board.projects.get(project).is_some_and(|p| p.site == Some(s)) && look.land.sites.get(s).is_none_or(|x| x.holder != Party::Works(id))) { w.site = None; }
    // Steps that were to share its ground will never have any, and no builder has been called for them: charcoal for a furnace that nobody puts up. Each stands on the list
    // of what is coming as well, and a works that waited for one of them was never folded up.
    if w.site.is_none() && w.has_ground() {
        w.later.clear();
        w.coming.retain(|c| c.project.is_some() || all.begun.iter().any(|b| b.works == id && b.since == c.since));
    }
    w.nothing_more_comes(look.day);
    w.touched = look.day;
    let (town, spot, small, firm) = (w.town, w.at, w.small, w.firm);
    all.comes_to_nothing(id, gone.since, gone.recipe, look);
    if !small {
        tray.tell(Happening {
            day: look.day,
            what: What::ProjectStopped,
            of: vec![Thing::Works(id), Thing::Project(project), Thing::Town(town), Thing::Firm(firm)],
            at: Some(spot),
            said: Said::new("works.given_up").with(Arg::Works(id)),
            because: Some(why.clone()),
            weight: 0.7,
        });
    }
    if all.works[id].lines.is_empty() { all.ends_with_its_last(id, look, tray); }
}
