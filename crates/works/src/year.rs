//! The large decisions. Once a year, each on a day of its own, a works looks at itself:
//! mend what is worn, or let it go; stand cold, or light the fire again; grow; change to a
//! better way with a new plant; make for itself what it has been buying, or buy what it
//! has been making; close, and ask something for the walls.
//!
//! What the player has closed stays closed: such a works decides nothing any more
//! (TREATIES.md, 43).
//!
//! A mine whose ore has gone deeper than its plant can follow asks first what it would take to
//! go after it. If that does not pay it closes with the ore still in it. It is not cleared away
//! like another ruin: its hole and its name stay, and every year somebody asks again.
//!
//! All of them go through the founder's sum, so a works that grows counts the same rivals
//! as a stranger who comes to town. An old plant is not thrown out because a better one is
//! known. It is replaced when a run in it costs more than everything does in the new one,
//! and until then the two stand side by side.

use crate::Works;
use crate::begin::{Means, weight};
use crate::demand::*;
use crate::found::{joins, town_puts_in};
use crate::given::*;
use crate::memory::*;
// Also a line on the ground, in `base`. Here it is a plant.
use crate::memory::Line;
use crate::overview::lodes_of;
use crate::prospect::*;
use crate::sums::*;
use crate::water::river;
use crate::taking::Took;
use crate::{machine, mend, mine, taking, week};
use base::*;
use board::{Call, Happening, Look, Thing, Tray, What, WorksState};

/// What a works has decided about itself.
pub enum Step {
    Mend,
    /// How far it is now with everything new that it could go by.
    Takes(Vec<Took>, Vec<(GoodId, f64, f64)>),
    /// Whom it keeps from now on to study its own work.
    Studies(Option<(TradeId, f64)>),
    Cold { line: usize, why: Said },
    Light { line: usize },
    /// Pulled down for what is in it.
    Scrap { line: usize },
    /// Of many small ones, this share gives up.
    Fewer { line: usize, share: f64, why: Word },
    /// More plant, or a better one in place of an old one; on its own ground, or `apart`,
    /// as a second works of the same firm.
    Build { prospect: Box<Prospect>, change: bool, apart: bool },
    /// Wants to, and saves for it.
    Save { coin: f64 },
    Close { why: Said },
    AskLess { coin: Coin },
    Fold,
}

/// Looks at one works. Changes nothing: what was decided is carried out afterwards.
pub fn look(all: &Works, look: &Look, id: WorksId) -> Vec<Step> {
    let w = &all.works[id];
    let facts = look.facts;
    let mut steps = Vec::new();
    // Whoever began it asks once a year whether anybody still builds. If not his coin goes home, whatever it was that came between.
    if w.state == WorksState::Rising && !all.still_comes(id, look) { return vec![Step::Fold]; }
    // Where the ground was bought from under a house of flats there is no house any more.
    if w.homes && w.site.is_none() { return vec![Step::Fold]; }
    if !w.stands() || w.homes { return steps; }
    if w.lines.is_empty() {
        if w.coming.is_empty() { steps.push(Step::Fold); }
        return steps;
    }
    let stood = look.day.years_since(w.since);
    let ore_left = w.lode.is_some() && !mine::is_spent(w, &all.dug, look);
    if w.state == WorksState::Derelict && stood > look.given(&CLEARED_YEARS) && !(ore_left && !w.small) { return vec![Step::Fold]; }
    // A mill may wait for better times, and somebody else may want its walls. Round a pit that has brought up all there is nobody has anything to wait for: it stood empty for thirty years, and half of all
    // works on the heaps of an old country were such ruins.
    if w.lode.is_some() && !ore_left && matches!(w.state, WorksState::Cold | WorksState::Derelict) { return vec![Step::Fold]; }
    if w.shut {
        // It only grows old.
        steps.push(Step::AskLess { coin: Coin::NONE });
        return steps;
    }
    steps.push(Step::Mend);
    let (took, would_have) = taking::think(all, look, id);
    steps.push(Step::Takes(took, would_have));
    steps.push(Step::Studies(crate::study::keeps(w, look)));

    // Plant by plant: does a run pay, and has it long enough?
    let light = look.given(&LIGHT_AGAIN);
    // Whatever was asked for today is answered tonight by the place of a plant in the list, so none is taken out of it today: the engine for the third of them would have been set up in the fourth, or nowhere. A plant that has stood cold
    // for years stands for another.
    let may_go = !w.lines.iter().any(|l| l.asked > 0.0 || l.fitting.is_some());
    let mut warm = 0;
    for (n, l) in w.lines.iter().enumerate() {
        let brings = brings(l, w, look);
        let gross = l.sum.gross.max(1e-9);
        match l.cold {
            // Whether a shop is worth going on with, and who has it when its master is dead, is a matter for his family (`people/shop.rs`). Here
            // it is only seen that a kiln has fallen in.
            // Some make a thing for a few weeks after a harvest and rest for the others. Whoever has made nothing in all of a year and a harvest more goes on by habit alone.
            // And nobody keeps a plant that hardly turns and costs him more in a year than it brings, once he has given it time.
            None if !w.has_masters() && (l.still as f64 >= look.given(&STANDS_STILL) || l.runs < l.most(facts) * look.given(&HARDLY_TURNS) && w.accounts.earns() < 0.0 && w.had_its_time(look)) => {
                let why = match w.lacks { Some(g) => Said::new("works.closed.lacks").with(Arg::Good(l.main(facts))).with(Arg::Good(g)), None => Said::new("works.closed.no_buyers").with(Arg::Good(l.main(facts))) };
                steps.push(Step::Cold { line: n, why });
            }
            None if w.has_masters() => {
                if l.fit() <= 0.05 && !w.mends.iter().any(|m| m.line == n) && worth_mending(w, n, look).is_none() {
                    steps.push(Step::Cold { line: n, why: Said::new("works.closed.worn_out") });
                } else {
                    warm += 1;
                }
            }
            None => {
                if w.small && l.count > 1 {
                    let idle = 1.0 - l.runs / l.most(facts).max(1e-9);
                    if brings < gross && l.poor as f64 >= look.given(&POOR_WEEKS) * 0.5 {
                        steps.push(Step::Fewer { line: n, share: 0.5, why: no_pay(w, l, look).word });
                    } else if idle > look.given(&IDLE_MANY) && w.accounts.earns() < w.standing() * w.mind.patience * 0.5 {
                        // Too many for the custom there is: a part of what is too much
                        // gives up each year, and the rest live.
                        // If they had what they work up, it is custom that is lacking.
                        let why = if l.able < look.given(&LIT_WITH) { no_pay(w, l, look).word } else { Word::new("works.closed.too_many") };
                        steps.push(Step::Fewer { line: n, share: (idle - look.given(&IDLE_FEW)).max(0.0) * look.given(&IDLE_GO), why });
                    }
                    // And in good years and bad somebody dies without an heir, or takes a place in a counting
                    // house. His shop is empty, and whoever sees that may open one.
                    steps.push(Step::Fewer { line: n, share: look.given(&GIVES_UP), why: Word::new("works.closed.no_heir") });
                    warm += 1;
                } else if w.small && look.luck(w.key, "the last one gives up").nth(n as i64).happens(look.given(&GIVES_UP)) {
                    steps.push(Step::Fewer { line: n, share: 1.0, why: Word::new("works.closed.no_heir") });
                } else if !w.small && n == 0 && look.luck(w.key, "nobody goes on with it").happens(look.given(&GIVES_UP_LARGE)) {
                    steps.push(Step::Close { why: Said::new("works.closed.no_heir") });
                    return steps;
                } else if l.fit() <= 0.05 && !w.mends.iter().any(|m| m.line == n) && worth_mending(w, n, look).is_none() {
                    steps.push(Step::Cold { line: n, why: Said::new("works.closed.worn_out") });
                } else if l.poor as f64 >= look.given(&POOR_WEEKS) {
                    steps.push(Step::Cold { line: n, why: no_pay(w, l, look) });
                } else if l.main(facts) != w.good && bought_cheaper(w, l, look) {
                    // A step it does for itself, and could buy for less than a run costs.
                    steps.push(Step::Cold { line: n, why: Said::new("works.closed.bought_cheaper").with(Arg::Good(l.main(facts))) });
                } else {
                    warm += 1;
                }
            }
            Some(since) => {
                let years = look.day.years_since(since);
                // A plant that cannot get at the ore any more is not lit for that.
                if facts.recipes[l.recipe].digs.is_some() && !(ore_left && w.lode.is_some_and(|x| facts::load::suits(&facts.recipes[l.recipe], x.depth_m as f64, x.grade as f64) && x.depth_m as f64 <= cost::winds_to(look, w.town, l.build))) {
                    if may_go && years > look.given(&RUIN_YEARS) && (w.lines.len() > 1 || w.small) { steps.push(Step::Scrap { line: n }); }
                    continue;
                }
                // And only by whoever can pay for the first week.
                let coin = w.spare(look) + all.firms[w.firm].free(look);
                let begins = coin > look.given(&FIRST_SALES) * l.most(facts) * gross;
                if brings > gross * light && begins && (l.fit() > look.given(&LIT_WITH) || worth_mending(w, n, look).is_some()) && !for_nobody(w, l, look, all, id) {
                    steps.push(Step::Light { line: n });
                    warm += 1;
                } else if may_go && years > look.given(if w.small { &SMALL_CLEARED } else { &RUIN_YEARS }) && (w.lines.len() > 1 || w.small) {
                    steps.push(Step::Scrap { line: n });
                }
            }
        }
    }
    // The new shaft is being sunk. Until it is there the old one waits.
    if warm == 0 && w.lode.is_some() && !may_plan(all, w, id) { return steps; }
    if warm == 0 {
        // A mine asks first what it would take to get at the ore that is left.
        if ore_left
            && may_plan(all, w, id)
            && let Some(step) = go_after_it(all, look, id)
        {
            steps.push(step);
            return steps;
        }
        if w.state != WorksState::Cold && w.state != WorksState::Derelict {
            let of_the_ore = || {
                let word = if w.lode.is_some() && !ore_left { "works.closed.spent" } else if mine::too_deep(w, &all.dug, look) { "works.closed.too_deep" } else { return None };
                Some(Said::new(word).with(Arg::Good(w.good)).with(Arg::Number(w.lode.map_or(0.0, |l| l.depth_m as f64), Unit::Metres)))
            };
            let why = of_the_ore().or_else(|| steps.iter().rev().find_map(|s| if let Step::Cold { why, .. } = s { Some(why.clone()) } else { None }));
            steps.push(Step::Close { why: why.unwrap_or_else(|| Said::new("works.closed.no_pay").with(Arg::Good(w.good))) });
        } else {
            // Nobody asks the full price again because the roof has fallen in meanwhile.
            let empty = if w.state == WorksState::Derelict { look.given(&RUIN_YEARS) + stood } else { stood };
            let asked = w.standing() * maths::pow(look.given(&ASKED_FALLS), empty);
            if !w.small && asked <= broken_up(w, look) { return vec![Step::Fold]; }
            steps.push(Step::AskLess { coin: Coin::from_f64(asked) });
        }
        return steps;
    }
    // Ground that is worth more to others than the works on it earns: it goes, as a works
    // in the middle of a growing town does.
    if let Some(why) = ground_too_dear(w, look, id) {
        steps.push(Step::Close { why });
        return steps;
    }
    if may_plan(all, w, id)
        && let Some(step) = plans(all, look, id)
    {
        steps.push(step);
    }
    steps
}

/// Pounds that a works which stands empty would bring in pieces: what of its machines still runs, sold in a hurry, and the ground, where it lies so near to a town that others want it. As long as somebody might give more for
/// the whole it is for sale; after that it is broken up. So a dead mill in a town soon makes room for the next, and one far out in the country stands until its walls fall. Before this rule each stood for thirty years, and more than a
/// third of all works of an old country were such.
fn broken_up(w: &Workplace, look: &Look) -> f64 {
    let goes_for = |good: GoodId| { let l = good_line(look, w.town, good); l.price.or(l.slow).map_or(0.0, Price::to_f64) };
    let machines: f64 = w.lines.iter().flat_map(|l| &l.machines).map(|m| (m.count - m.worn).max(0.0) * goes_for(m.good)).sum();
    let town = &look.board.towns[w.town];
    let wanted = town.middle.far(w.at) <= crate::prospect::hands_come_from(look, w.town);
    let m2 = w.site.filter(|_| wanted).and_then(|s| look.land.sites.get(s)).map_or(0.0, |s| s.edge.area_m2());
    machines * look.given(&judging::IN_A_HURRY) + m2 * town.ground[1].to_f64() / w.mind.patience.max(0.01)
}

/// One plan at a time.
fn may_plan(all: &Works, w: &Workplace, id: WorksId) -> bool { w.coming.is_empty() && w.later.is_empty() && !all.begun.iter().any(|b| b.works == id) }

/// Why a plant's runs have not paid: its goods go for less than before, or what goes into
/// them has got dearer. Said by whichever weighs more.
fn no_pay(w: &Workplace, l: &Line, look: &Look) -> Said {
    let good = l.main(look.facts);
    let line = good_line(look, w.town, good);
    // What kept it from making anything comes before what it might have fetched: something that he has looked for at one market
    // after another, and of which there is none in the house.
    let none = |good: GoodId| w.store.is_none_or(|store| !look.books.has(store, good).is_some());
    let sought = l.sum.takes.iter().filter(|(g, _)| needed(look, l.recipe, *g) && none(*g)).filter_map(|(g, _)| w.shelf(*g).map(|s| (w.shelves[s].vain, *g))).max();
    if let Some((vain, input)) = sought
        && vain as f64 >= look.given(&POOR_WEEKS) * 0.5
    {
        return Said::new("works.closed.lacks").with(Arg::Good(good)).with(Arg::Good(input));
    }
    // Whoever means to make nothing, because nobody would have it, has no use for coin either.
    if l.able < look.given(&LIT_WITH) && l.wished > look.given(&SPARE) * 0.5 * l.most(look.facts) {
        if let Some(input) = w.lacks { return Said::new("works.closed.lacks").with(Arg::Good(good)).with(Arg::Good(input)); }
        if w.free(look) < l.sum.gross * l.most(look.facts) { return Said::new("works.closed.no_coin").with(Arg::Good(good)); }
    }
    if line.price.is_none() || line.sold.is_none() || is_unsold(l, w, look) { return Said::new("works.closed.no_buyers").with(Arg::Good(good)); }
    let price = line.price.map_or(0.0, Price::to_f64);
    if line.year_ago.is_some_and(|p| p.to_f64() > price * 1.1) {
        return Said::new("works.closed.price_fell").with(Arg::Good(good)).with(Arg::Price(Price::from_f64(price)));
    }
    let dearest = l.sum.takes.iter().filter_map(|(g, a)| w.shelf(*g).map(|s| (a * w.shelves[s].usual, *g))).max_by(|a, b| a.0.total_cmp(&b.0));
    match dearest {
        Some((cost, input)) if cost > l.sum.wages => Said::new("works.closed.input_dear").with(Arg::Good(good)).with(Arg::Good(input)),
        _ if l.sum.wages > 0.4 * l.sum.gross => Said::new("works.closed.wages").with(Arg::Good(good)),
        _ => Said::new("works.closed.no_pay").with(Arg::Good(good)),
    }
}

/// Could a step done under this roof be bought for less than a run of it costs?
fn bought_cheaper(w: &Workplace, l: &Line, look: &Look) -> bool {
    let line = good_line(look, w.town, l.main(look.facts));
    let sells = w.shelf(l.main(look.facts)).is_some_and(|s| w.shelves[s].flow > w.shelves[s].need);
    !sells && line.offered.is_some() && line.price.is_some_and(|p| p.to_f64() < l.sum.each * look.given(&CHEAPER_BOUGHT))
}

/// A cold plant is not lit where the running ones have the market filled already.
pub(crate) fn for_nobody(w: &Workplace, l: &Line, look: &Look, all: &Works, id: WorksId) -> bool {
    let good = l.main(look.facts);
    let towns = reach(look, w.town);
    let buyers = buyers(all, look, &w.mind, &towns, good, Some(id));
    let own: f64 = w.lines.iter().filter(|x| x.cold.is_none() && x.main(look.facts) == good).map(|x| x.most(look.facts) * x.out(look.facts)).sum::<f64>() * WEEKS_IN_MONTH;
    let least = l.most(look.facts) * l.out(look.facts) * WEEKS_IN_MONTH * 0.3;
    buyers.room(l.sum.each * look.given(&LIGHT_AGAIN)) < own + least
}

/// The ground under a works is let for a term of years, at what it has become worth when
/// the term is up (`towns` sees to that). A works that would live but for its rent goes, and
/// that is how works leave the middle of a town that has grown round them.
fn ground_too_dear(w: &Workplace, look: &Look, id: WorksId) -> Option<Said> {
    let site = w.site?;
    let rent: f64 = look
        .books
        .owes(Party::Works(id))
        .into_iter()
        .filter_map(|d| match look.books.deal(d).terms {
            books::Terms::Lease { what: books::Leased::Site(s), a_month } if s == site => Some(a_month.to_f64() * 12.0),
            _ => None,
        })
        .sum();
    let earns = w.accounts.earns();
    (rent > 0.0 && earns < 0.0 && earns + rent > 0.0 && w.had_its_time(look)).then(|| Said::new("works.closed.ground").with(Arg::Town(w.town)))
}

// ---------------------------------------------------------------- plans

/// The best thing to build next, if anything pays: more of the same, the same in a better
/// way, or a step before or after.
fn plans(all: &Works, look: &Look, id: WorksId) -> Option<Step> {
    let w = &all.works[id];
    let facts = look.facts;
    // What a small shop leaves over lies at home with its masters, and whichever of them has most by him thinks of another bench.
    let home = w.richest(look).map_or(0.0, |r| r.1);
    let own = all.firms[w.firm].free(look) + (w.spare(look) - w.holds(look)).max(0.0) + home;
    let luck = look.luck(w.key, "a plan for the works");
    // What it could raise with others beside it, reckoned by what it has: whoever has
    // nothing left over is trusted by nobody.
    let eye = Eye { all, look, mind: all.wary(w, look), coin: if home > 0.0 { own } else { own * 2.0 }, asks: None, luck, but: Some(id), unheard: taking::does_without(look, w), hoped: hoped(all, look, &all.firms[w.firm].temper, all.firms[w.firm].home, board::LivesOn::Business, Some(w.firm)), itself: 0, far: false, alone: w.has_masters() };
    let mut place = Place::town(look, w.town)?;
    place.at = w.at;
    if w.site.is_some() {
        // Whoever stands by the hills has the hills' river and pays for the road to town.
        place.cart = w.road.tonne;
        place.river_kw = river(look, w.at, look.given(&LEAT)).map_or(0.0, |r| r.1 as f64);
    }
    if let Some((_, kw)) = w.river { place.river_kw = kw as f64; }
    let lines: Vec<&Line> = w.lines.iter().filter(|l| l.cold.is_none()).collect();
    let mut found: Vec<(Prospect, bool)> = Vec::new();

    let mine_now = w.lode;
    let could: f64 = lines.iter().filter(|l| l.main(facts) == w.good).map(|l| l.most(facts) * l.out(facts)).sum::<f64>() * WEEKS_IN_YEAR;
    let makes: f64 = w.makes_a_week(w.good, facts) * WEEKS_IN_YEAR;
    let mut ways = taking::ways_here(look, w);
    // Only what it has taken to, and what it stands in already.
    ways.retain(|(r, b)| w.takes_to(look, &taking::ideas_of(look, *r, Some(*b))) > 0.0 || w.lines.iter().any(|l| l.recipe == *r));
    if mine_now.is_some() { place.lode = mine_now; }

    // More of it. Only a works that is busy thinks of it; the sum then counts its own
    // plants as rivals like anybody's.
    if could > 0.0 && makes > look.given(&BUSY) * could {
        let buyers = buyers(all, look, &w.mind, &place.towns, w.good, None).hoped(eye.hopes(w.good));
        for (recipe, build) in some_ways(look, &luck, &ways, w) {
            if let Some(p) = weigh(&eye, &place, &buyers, recipe, build) { found.push((p, false)); }
        }
    }
    // A better way: the whole cost of a measure there against a run in the plant it has.
    // What is saved on what it makes now has to pay for the new one.
    if let Some(old) = lines.iter().filter(|l| l.main(facts) == w.good).max_by(|a, b| a.sum.each.total_cmp(&b.sum.each)) {
        // Of small ones that are counted together some have gone over to a new way and some
        // have not: it is built for those who mean to and have not got it yet.
        let by = |recipe: RecipeId| w.lines.iter().filter(|l| l.recipe == recipe).map(|l| l.most(facts) * l.out(facts)).sum::<f64>() * WEEKS_IN_YEAR;
        let meant = |recipe: RecipeId, build: BuildId| w.takes_to(look, &taking::ideas_of(look, recipe, Some(build)));
        let have = |recipe: RecipeId, build: BuildId| if w.small { by(recipe) >= meant(recipe, build) * could * 0.9 } else { by(recipe) > 0.0 };
        let month = old.runs * old.out(facts) * WEEKS_IN_MONTH;
        if month > 0.0 {
            // To its owner a measure is worth what it costs now.
            let price = old.sum.each.min(expects(look, &w.mind, w.town, w.good, None).unwrap_or(old.sum.each));
            for (recipe, build) in some_ways(look, &luck.nth(2), &ways, w) {
                if have(recipe, build) || recipe == old.recipe { continue; }
                let part = if w.small { (meant(recipe, build) - by(recipe) / could.max(1e-9)).clamp(0.0, 1.0) } else { 1.0 };
                let saves = new_buyers(look, w.town, price, month * part / look.given(&USE));
                if let Some(p) = weigh(&eye, &place, &saves, recipe, build) { found.push((p, true)); }
            }
        }
    }
    // In a trade that is not its own its owner knows what any founder does.
    let other_trade: Vec<IdeaId> = taking::not_thought_of(look, w.town, look.chance.who(w.key)).into_iter().filter(|i| !w.took.iter().any(|t| t.idea == *i && t.share > 0.0)).collect();
    // Make or buy: the step before, for what weighs most in its bill.
    if let Some((good, need, usual)) = heaviest_input(w, &luck, look) {
        let saves = new_buyers(look, w.town, usual, need * WEEKS_IN_MONTH / look.given(&USE));
        let inside = Place { lode: None, ..place.clone() };
        let mut ways: Vec<(RecipeId, BuildId)> = facts.find.made_by[good].iter().filter(|r| facts.recipes[**r].joins && facts.recipes[**r].digs.is_none() && facts.recipes[**r].main() == good).filter_map(|r| plant_for(look, w.town, *r).map(|b| (*r, b))).collect();
        taking::in_mind(look, w.town, &mut ways, &other_trade);
        for (r, build) in ways.into_iter().take(4) {
            if let Some(p) = weigh(&eye, &inside, &saves, r, build) { found.push((p, false)); }
        }
        found.extend(pit_of_its_own(&eye, &place, good, need * WEEKS_IN_MONTH, usual).map(|p| (p, false)));
    }
    // The step after: whoever makes yarn looks at what cloth fetches.
    if let Some(p) = step_after(&eye, &place, w, &luck, &other_trade) { found.push((p, false)); }

    found.sort_by(|a, b| b.0.worth.total_cmp(&a.0.worth).then(a.0.recipe.cmp(&b.0.recipe)));
    let (p, change) = found.into_iter().next()?;
    if p.own(look) > own * 1.3 { return Some(Step::Save { coin: p.own(look) }); }
    on_its_ground(&eye, w, p, change)
}

/// What it buys much of may lie in the ground near by, dear because so little of it is dug. Then its owner thinks of a pit, as a founder
/// does who has not begun yet (`prospect::otherwise`): so large as the works needs it, and paid by what it lays out for the stuff today.
fn pit_of_its_own(eye: &Eye, place: &Place, good: GoodId, month: f64, usual: f64) -> Option<Prospect> {
    let look = eye.look;
    // One that the firm has already, or is having dug, was made as large as it needs. Whether to dig more there, or to go on where it
    // stands cold, is for that pit to think about.
    let firm = eye.all.works[eye.but?].firm;
    if eye.all.firms[firm].works.iter().map(|o| &eye.all.works[*o]).any(|o| o.good == good && o.state != WorksState::Gone && !mine::is_spent(o, &eye.all.dug, look)) { return None; }
    let earnest = (place.town.index() < look.board.costs.rows()).then(|| look.board.costs[(place.town, good)].earnest).flatten()?.to_f64();
    if earnest >= usual * look.given(&CHEAPER_BOUGHT) || !look.facts.find.made_by[good].iter().any(|r| look.facts.recipes[*r].digs.is_some()) { return None; }
    let mut lodes: Vec<(f64, BedId, TownId, Spot)> = lodes_of(eye.all, look, good, &place.towns).iter().filter_map(|(bed, town, at)| Some((if *town == place.town { 0.0 } else { cost::carriage(look, *town, place.town, good)? }, *bed, *town, *at))).collect();
    lodes.sort_by(|a, b| a.0.total_cmp(&b.0));
    let over = |(way, bed, town, at): (f64, BedId, TownId, Spot)| {
        let there = Place::over(eye.all, look, town, bed, at)?;
        let saves = new_buyers(look, town, usual - way, month / look.given(&USE));
        mine::ways_to_dig(look, town, there.lode.as_ref()?).into_iter().filter_map(|(recipe, build)| weigh(eye, &there, &saves, recipe, build)).max_by(|a, b| a.worth.total_cmp(&b.worth).then(b.recipe.cmp(&a.recipe)))
    };
    lodes.into_iter().filter(|l| l.0 < usual).take(look.given(&PLACES_SEEN) as usize).filter_map(over).max_by(|a, b| a.worth.total_cmp(&b.worth).then(b.recipe.cmp(&a.recipe)))
}

/// Where a plan of a works is to stand.
fn on_its_ground(eye: &Eye, w: &Workplace, mut p: Prospect, change: bool) -> Option<Step> {
    let look = eye.look;
    // A pit lies where the ore is, and is a works by itself.
    if p.lode.is_some_and(|l| w.lode.is_none_or(|own| own.bed != l.bed)) {
        let near = p.at;
        return stake(eye, &mut p, near, None).then(|| Step::Build { prospect: Box::new(p), change: false, apart: true });
    }
    // Beside its own walls if there is room, and else on a plot of its own.
    let mut apart = false;
    if !w.small {
        if !w.site.is_some_and(|site| wider(look, &mut p, site)) {
            apart = true;
            if !stake(eye, &mut p, w.at, None) { return None; }
        }
    } else if p.hands >= look.given(&SEEN_FROM) {
        // In a trade of many small ones, a plan for a large plant is a works of its own.
        apart = true;
        let near = p.at;
        if !stake(eye, &mut p, near, None) { return None; }
    } else if let Some(site) = w.site {
        // A few pits more, beside those that are there.
        let _ = wider(look, &mut p, site);
    }
    Some(Step::Build { prospect: Box::new(p), change, apart })
}

/// A mine that stands still with ore in it: by which way, if by any, would that ore pay today?
/// A shaft where the pits have got too deep, a pump that somebody has thought of since, or the
/// old way again at a better price. Whoever has coin in the town is asked for it, as for a new
/// mine.
fn go_after_it(all: &Works, look: &Look, id: WorksId) -> Option<Step> {
    let w = &all.works[id];
    let lode = w.lode?;
    let firm = &all.firms[w.firm];
    let (theirs, asks) = town_puts_in(look, firm.home);
    let coin = firm.free(look) + (w.spare(look) - w.holds(look)).max(0.0) + theirs;
    let eye = Eye { all, look, mind: all.wary(w, look), coin, asks: Some(asks), luck: look.luck(w.key, "how to get at it"), but: Some(id), unheard: taking::does_without(look, w), hoped: hoped(all, look, &firm.temper, firm.home, board::LivesOn::Business, Some(w.firm)), itself: 0, far: false, alone: false };
    let mut place = Place::town(look, w.town)?;
    place.at = w.at;
    place.cart = if w.road.on.is_some() { w.road.tonne } else { mine::cart(look, w.at, w.town) };
    place.lode = Some(lode);
    let buyers = buyers(all, look, &w.mind, &place.towns, w.good, Some(id)).hoped(eye.hopes(w.good));
    let best = mine::ways_to_dig(look, w.town, &lode)
        .into_iter()
        .filter_map(|(recipe, build)| weigh(&eye, &place, &buyers, recipe, build))
        .max_by(|a, b| a.worth.total_cmp(&b.worth).then(b.recipe.cmp(&a.recipe)))?;
    on_its_ground(&eye, w, best, true)
}

/// A few of the ways it might take: the one everybody talks of, its own, and one more.
fn some_ways(look: &Look, luck: &Chance, ways: &[(RecipeId, BuildId)], w: &Workplace) -> Vec<(RecipeId, BuildId)> {
    let mut ways = ways.to_vec();
    let talked_of = (w.town.index() < look.board.costs.rows()).then(|| look.board.costs[(w.town, w.good)].recipe).flatten();
    luck.why("which way").shuffle(&mut ways, |x| look.facts.recipes[x.0].key);
    ways.sort_by_key(|x| if Some(x.0) == talked_of { 0 } else if w.lines.iter().any(|l| l.recipe == x.0) { 1 } else { 2 });
    ways.truncate(look.given(&WAYS_SEEN) as usize);
    ways
}

/// Something it buys much of: the good, measures a week, and what one costs it.
fn heaviest_input(w: &Workplace, luck: &Chance, look: &Look) -> Option<(GoodId, f64, f64)> {
    let bought: Vec<&Shelf> = w.shelves.iter().filter(|s| !s.made && s.need > 0.0 && s.usual > 0.0 && !fleeting(&look.facts.goods[s.good])).collect();
    let weights: Vec<f64> = bought.iter().map(|s| s.need * s.usual).collect();
    let k = luck.why("make or buy").pick(&weights)?;
    Some((bought[k].good, bought[k].need, bought[k].usual))
}

/// Something that is made of what it makes, on the same ground.
fn step_after(eye: &Eye, place: &Place, w: &Workplace, luck: &Chance, unheard: &[IdeaId]) -> Option<Prospect> {
    let look = eye.look;
    let users: Vec<RecipeId> = look.facts.find.used_by[w.good].iter().copied().filter(|r| look.facts.recipes[*r].joins && look.facts.recipes[*r].digs.is_none()).collect();
    if users.is_empty() { return None; }
    let recipe = users[luck.why("the step after").below(users.len() as u64) as usize];
    let build = plant_for(look, w.town, recipe)?;
    let mut way = vec![(recipe, build)];
    taking::in_mind(look, w.town, &mut way, unheard);
    if way.is_empty() { return None; }
    let good = look.facts.recipes[recipe].main();
    if w.lines.iter().any(|l| l.main(look.facts) == good) { return None; }
    let buyers = buyers(eye.all, look, &w.mind, &place.towns, good, None).hoped(eye.hopes(good));
    let inside = Place { lode: None, ..place.clone() };
    weigh(eye, &inside, &buyers, recipe, build)
}

// ---------------------------------------------------------------- worn parts

/// What is due in one plant, if it still earns what new parts cost: which parts, how much
/// of each, their bills, and how many times the cost it would bear.
fn worth_mending(w: &Workplace, n: usize, look: &Look) -> Option<(Vec<(usize, f64, mend::PartBill)>, f64)> {
    let l = &w.lines[n];
    let mut due: Vec<(usize, f64, mend::PartBill)> = Vec::new();
    for part in 0..l.worn.len() {
        if w.mends.iter().any(|m| m.line == n && m.part == part) { continue; }
        let share = mend::due(l, part, w.small);
        if share <= 0.0 || l.hired > 0.99 && look.facts.builds[l.build].parts.get(part).is_some_and(|p| p.shell) { continue; }
        // A part that nobody here can make any more: the plant runs on it to the end.
        if let Some(bill) = mend::bill_of(look, w.town, l, part, share, w.mind.patience) { due.push((part, share, bill)); }
    }
    if due.is_empty() { return None; }
    // Without the part the plant stands still. So all it earns above its runs is what the
    // part is worth, for as long as the shortest of them lasts.
    let could = l.full(look.facts);
    // One that is worn out does nothing now, and that is no measure of what it would do.
    let pace = if l.cold.is_some() || l.fit() < look.given(&LIT_WITH) { could * 0.6 } else { l.runs.max(l.wished * 0.5) * WEEKS_IN_YEAR };
    let a_year = (brings(l, w, look) - l.sum.gross) * pace;
    let years = due.iter().map(|a| a.2.years * a.1).fold(f64::INFINITY, f64::min).min(look.given(&HORIZON));
    let worth = a_year * maths::annuity(w.mind.patience.max(0.01), years.max(1.0));
    let cost: f64 = due.iter().map(|a| a.2.coin).sum();
    (worth > cost).then(|| (due, if cost > 0.0 { worth / cost } else { 1.0 }))
}

/// Puts every part that is due on the list of the running plants, where it is worth it.
pub fn mend_what_is_due(w: &mut Workplace, look: &Look) {
    for l in w.lines.iter_mut().filter(|l| l.hired > 0.99) {
        // Whoever lets the rooms keeps the rain out.
        for (worn, _) in l.worn.iter_mut().zip(&look.facts.builds[l.build].parts).filter(|(_, p)| p.shell) { *worn = worn.min(0.5); }
    }
    for n in 0..w.lines.len() {
        if w.lines[n].cold.is_some() { continue; }
        let Some((due, bears)) = worth_mending(w, n, look) else { continue };
        for (part, share, bill) in due {
            let at = bill.goods.iter().filter_map(|(g, _)| Some((*g, cost::to_have(look, w.town, *g)?))).collect();
            w.mends.push(Mend { line: n, part, share, goods: bill.goods, hours: bill.hours, done: 0.0, bears, at, years: bill.years, since: look.day });
        }
    }
}

/// The fire is lit in a plant that stood cold, and it begins like a new one.
pub fn warm(w: &mut Workplace, n: usize, look: &Look) {
    let l = &mut w.lines[n];
    l.cold = None;
    l.clear_head();
    l.wished = look.given(&FIRST_SALES) * l.most(look.facts);
    let main = l.main(look.facts);
    if let Some(s) = w.shelf(main) { w.shelves[s].last = look.day; }
}

impl Works {
    /// Does what a works decided on its day.
    pub(crate) fn carry_out(&mut self, id: WorksId, steps: Vec<Step>, look: &Look, tray: &mut Tray) {
        let mut gone: Vec<usize> = Vec::new();
        for step in steps {
            match step {
                Step::Mend => {
                    let w = &mut self.works[id];
                    machine::clear_out(w);
                    mend_what_is_due(w, look);
                    mine::wider(id, w, look, tray);
                }
                Step::Takes(took, would_have) => (self.works[id].took, self.works[id].would_have) = (took, would_have),
                Step::Studies(who) => {
                    let w = &mut self.works[id];
                    let other = who.map(|s| s.0) != w.studies.map(|s| s.0);
                    w.studies = who;
                    if other { week::set_out(w, look) } else { week::count(w, look) }
                }
                Step::Cold { line, .. } => {
                    let w = &mut self.works[id];
                    let l = &mut w.lines[line];
                    l.cold = Some(look.day);
                    l.runs = 0.0;
                    l.wished = 0.0;
                    w.mends.retain(|m| m.line != line);
                }
                Step::Light { line } => self.light(id, line, look, tray),
                Step::Scrap { line } => gone.push(line),
                Step::Fewer { line, share, why } => {
                    let had = self.works[id].lines[line].count;
                    let empty = self.fewer(id, line, share, look, tray);
                    let shops = had - self.works[id].lines[line].count;
                    let last = empty && self.works[id].lines.iter().all(|l| l.count == 0 || l.cold.is_some());
                    if shops > 0 { self.ended(look.day, true, why, u32::from(last), shops); }
                    if empty { gone.push(line); }
                }
                Step::Build { prospect, change, apart } => self.build_on(id, *prospect, change, apart, look, tray),
                Step::Save { coin } => {
                    let firm = self.works[id].firm;
                    self.firms[firm].saving = self.firms[firm].saving.max(coin);
                }
                Step::Close { why } => self.close(id, why, look, tray),
                Step::AskLess { coin } => self.ask_less(id, coin, look, tray),
                Step::Fold => self.fold(id, None, look, tray),
            }
        }
        // From the last to the first, so that the places of the others stay right.
        gone.sort_unstable();
        for line in gone.into_iter().rev() {
            self.scrap(id, line, look, tray);
            self.pulled_down.push((id, line));
        }
        let w = &mut self.works[id];
        if w.stands() && !w.lines.is_empty() { week::set_out(w, look); }
        w.touched = look.day;
    }

    /// Runs and machines are asked for in the morning by the place of their plant in the list, and answered in the evening. Where that plant stands by then, if an older one was pulled down in between: an engine that
    /// came for the second plant on such a day was gone, and the plant waited for it for good. None if it is gone itself.
    pub(crate) fn stands_now(&self, id: WorksId, line: usize) -> Option<usize> {
        let mut before = 0;
        for (_, gone) in self.pulled_down.iter().filter(|p| p.0 == id) {
            if *gone == line { return None; }
            before += usize::from(*gone < line);
        }
        Some(line - before)
    }

    pub(crate) fn light(&mut self, id: WorksId, line: usize, look: &Look, tray: &mut Tray) {
        let w = &mut self.works[id];
        warm(w, line, look);
        let was = w.state;
        if matches!(was, WorksState::Cold | WorksState::Derelict) {
            w.change(WorksState::Running, look.day);
            w.for_sale = None;
            let good = w.good;
            let l = &w.lines[line];
            let price = Price::from_f64(brings(l, w, look) / l.out(look.facts));
            let each = Price::from_f64(l.sum.each);
            if !w.small {
                tray.tell(Happening {
                    day: look.day,
                    what: What::WorksReopened,
                    of: vec![Thing::Works(id), Thing::Firm(w.firm), Thing::Town(w.town), Thing::Good(good)],
                    at: Some(w.at),
                    said: Said::new("works.reopened").with(Arg::Works(id)).with(Arg::Town(w.town)),
                    because: Some(Said::new("works.why.pays_again").with(Arg::Good(good)).with(Arg::Price(price)).with(Arg::Price(each))),
                    weight: 1.0,
                });
            }
        }
        mend_what_is_due(w, look);
        // A cold plant wants nothing and nobody. Without this a works that a new coin had lit had no shelf for its stuff and no post for its hands until it next sat down with its books, and what it does not know that it lacks holds up no run: it made its cloth out of nothing for some weeks.
        week::set_out(w, look);
    }

    /// Some of the small ones shut their doors, and what stood in them is sold for scrap.
    /// Tells whether that was the last of them.
    fn fewer(&mut self, id: WorksId, line: usize, share: f64, look: &Look, tray: &mut Tray) -> bool {
        let w = &self.works[id];
        // Whole shops close, never a quarter of one. Where a quarter would, one in four
        // years sees one go.
        let some = w.lines[line].count as f64 * share.clamp(0.0, 1.0);
        let odd = look.luck(w.key, "one more gives up").happens(some - some.floor());
        self.fewer_of(id, line, some.floor() as u32 + u32::from(odd), look, tray)
    }

    /// So many shops of a row whose masters nobody comes after, those first of a kind of which a run pays worst.
    pub(crate) fn fewer_by(&mut self, id: WorksId, shops: u32, why: &Word, look: &Look, tray: &mut Tray) {
        let w = &self.works[id];
        let mut order: Vec<usize> = (0..w.lines.len()).filter(|n| w.lines[*n].cold.is_none() && w.lines[*n].count > 0).collect();
        order.sort_by(|a, b| w.lines[*b].poor.cmp(&w.lines[*a].poor).then(a.cmp(b)));
        let (mut left, mut gone) = (shops, Vec::new());
        for line in order {
            let many = left.min(self.works[id].lines[line].count);
            if many == 0 { break; }
            left -= many;
            if self.fewer_of(id, line, many, look, tray) { gone.push(line); }
        }
        let last = self.works[id].lines.iter().all(|l| l.count == 0 || l.cold.is_some());
        if left < shops { self.ended(look.day, true, why.clone(), u32::from(last), shops - left); }
        gone.sort_unstable();
        for line in gone.into_iter().rev() { self.scrap(id, line, look, tray); }
        let w = &mut self.works[id];
        if w.stands() && !w.lines.is_empty() { week::set_out(w, look); }
        // The last shutters are closed. What still lies there goes to whoever was the master.
        if last && self.works[id].coming.is_empty() && !self.begun.iter().any(|b| b.works == id) { self.fold(id, None, look, tray); }
    }

    /// Shops that somebody means to open beside others of their kind, for the same count.
    pub(crate) fn begun_beside(&mut self, day: Day, shops: u32) { self.ended(day, true, Word::new("works.joined"), 0, shops); }
    /// Shops that were handed to somebody else, for whoever counts what becomes of them.
    pub(crate) fn handed_on(&mut self, day: Day, shops: u32) { self.ended(day, true, Word::new("works.handed_on"), 0, shops); }

    fn fewer_of(&mut self, id: WorksId, line: usize, many: u32, look: &Look, tray: &mut Tray) -> bool {
        let w = &mut self.works[id];
        let l = &mut w.lines[line];
        let many = many.min(l.count) as f64;
        if many < 1.0 { return false; }
        let part = many / l.count as f64;
        // Those who had hired theirs are no likelier to go than those who own them.
        crate::premises::wants_less(w, line, part);
        let l = &mut w.lines[line];
        let mut old = Line { size: l.size * part, count: many as u32, ..l.clone() };
        for (theirs, ours) in old.machines.iter_mut().zip(&mut l.machines) {
            theirs.count *= part;
            ours.count -= theirs.count;
            ours.worn *= 1.0 - part;
        }
        l.size -= old.size;
        l.count -= many as u32;
        l.wished = l.wished.min(l.most(look.facts));
        l.runs = l.runs.min(l.most(look.facts));
        l.paid *= 1.0 - part;
        // The worst went. What is left is a little newer than the mean.
        for worn in &mut l.worn { *worn *= 1.0 - 0.3 * part as f32; }
        let empty = l.count == 0;
        let goods = mend::all_of(look, w.town, &old, w.mind.patience);
        mend::sell_old(id, w, &goods, look, tray);
        empty
    }

    /// Pulls a plant down.
    fn scrap(&mut self, id: WorksId, line: usize, look: &Look, tray: &mut Tray) {
        let w = &mut self.works[id];
        if line >= w.lines.len() { return; }
        crate::premises::wants_less(w, line, 1.0);
        let l = w.lines.remove(line);
        if l.count > 0 {
            let goods = mend::all_of(look, w.town, &l, w.mind.patience);
            mend::sell_old(id, w, &goods, look, tray);
        }
        w.mends.retain(|m| m.line != line);
        for m in &mut w.mends {
            if m.line > line { m.line -= 1; }
        }
        // Where the last shop of a row has shut on a day on which something was set up beside it, that comes to the wrong place. But nobody waits for it for ever.
        for l in &mut w.lines[line..] { l.fitting = None; }
    }

    /// A works that stands builds on: with what its firm has kept, and if that is not enough
    /// with whoever in the town would come in on it.
    fn build_on(&mut self, id: WorksId, p: Prospect, change: bool, apart: bool, look: &Look, tray: &mut Tray) {
        let w = &self.works[id];
        let firm = w.firm;
        let needs = p.own(look);
        let own = needs.min(self.firms[firm].free(look));
        let asks = needs - own;
        if asks > 0.0 {
            // Nobody lays out a list where he sees nobody who could sign it. It is laid out
            // where the firm is at home. A master asks nobody but himself.
            let whose = w.richest(look).filter(|r| r.1 >= asks * look.given(&PROMISED));
            if w.has_masters() && !apart {
                let Some((by, _)) = whose else {
                    self.firms[firm].saving = self.firms[firm].saving.max(needs);
                    return;
                };
                let means = Means { own: Coin::from_f64(own), partner: None, asks: Coin::from_f64(asks), whose: Some(by) };
                return self.start(id, firm, p, None, means, false, change, look, tray);
            }
            let (theirs, want) = town_puts_in(look, self.firms[firm].home);
            if theirs * joins(want, p.back) < asks {
                self.firms[firm].saving = self.firms[firm].saving.max(needs);
                return;
            }
        }
        self.firms[firm].saving = 0.0;
        let means = Means { own: Coin::from_f64(own), partner: None, asks: Coin::from_f64(asks), whose: None };
        if apart {
            let (key, mind) = (self.works[id].key.and(look.day.0 as i64 as u64), self.works[id].mind);
            let small = p.lode.is_some() && p.hands < look.given(&SEEN_FROM);
            let new = self.new_works(firm, p.town, p.good, p.at, small, key, mind, look, tray);
            return self.start(new, firm, p, None, means, true, false, look, tray);
        }
        self.start(id, firm, p, None, means, false, change, look, tray);
    }

    /// Writes down what works end of.
    fn ended(&mut self, day: Day, small: bool, why: Word, works: u32, shops: u32) {
        let n = self.ends.entry((day.year(), small, why)).or_default();
        n[0] += works;
        n[1] += shops;
    }

    /// The fires go out. Everybody goes home, what is on the shelves is sold off, and the
    /// walls stand there for whoever wants them.
    pub(crate) fn close(&mut self, id: WorksId, why: Said, look: &Look, tray: &mut Tray) {
        let shops = if self.works[id].small { self.works[id].lines.iter().filter(|l| l.count > 0).map(|l| l.count).sum() } else { 1 };
        if shops > 0 { self.ended(look.day, self.works[id].small, why.word.clone(), 1, shops); }
        let w = &mut self.works[id];
        let hands = w.hours() / day_hours(look, w.town);
        for l in &mut w.lines {
            if l.cold.is_none() { l.cold = Some(look.day); }
            l.wished = 0.0;
            l.runs = 0.0;
        }
        w.mends.clear();
        // Its first coin was there to begin with. Now it is for its lenders and its owners, and whoever lights it again brings his own.
        w.lean = None;
        crate::market_day::let_all_go(id, w, tray);
        w.change(WorksState::Cold, look.day);
        let shut = w.shut;
        let asked = Coin::from_f64(w.standing());
        let firm = w.firm;
        let spent = why.word == Word::new("works.closed.spent");
        if !w.small {
            // A worked-out hole is of no use to anybody, and what the player has closed is
            // not for sale.
            w.for_sale = (!spent && !shut).then_some(asked);
            tray.tell(Happening {
                day: look.day,
                what: if spent { What::MineSpent } else { What::WorksClosed },
                of: vec![Thing::Works(id), Thing::Firm(firm), Thing::Town(w.town), Thing::Good(w.good)],
                at: Some(w.at),
                said: Said::new("works.closed").with(Arg::Works(id)).with(Arg::Town(w.town)).with(Arg::Number(hands, Unit::Count)),
                because: Some(why.clone()),
                weight: weight(hands),
            });
        }
        tray.call(Call::WorksClosed { works: id, firm, town: w.town, hands: hands as f32, why });
        if !w.small && !spent && !shut { tray.call(Call::ForSale { works: id, least: asked }); }
    }

    /// Closed by the player's hand. It stays closed, so nothing more is built for it and
    /// nobody may buy it. False where there is nothing to close: also in a mill in which people live, for no fire burns there.
    pub(crate) fn shut(&mut self, id: WorksId, look: &Look, tray: &mut Tray) -> bool {
        let Some(w) = self.works.get_mut(id).filter(|w| w.state != WorksState::Gone && !w.shut && !w.homes) else { return false };
        w.shut = true;
        w.for_sale = None;
        w.touched = look.day;
        let why = Said::new("works.closed.by_hand");
        self.call_off(id, &why, look, tray);
        self.close(id, why, look, tray);
        true
    }

    /// Opened again by the player's hand: all its plants are lit, and from tomorrow on it lives
    /// by the same rules as the others.
    pub(crate) fn unshut(&mut self, id: WorksId, look: &Look, tray: &mut Tray) {
        let w = &mut self.works[id];
        w.shut = false;
        for n in 0..w.lines.len() { warm(w, n, look); }
        w.change(WorksState::Running, look.day);
        mend_what_is_due(w, look);
        week::set_out(w, look);
        tray.tell(Happening {
            day: look.day,
            what: What::WorksReopened,
            of: vec![Thing::Works(id), Thing::Firm(w.firm), Thing::Town(w.town), Thing::Good(w.good)],
            at: Some(w.at),
            said: Said::new("works.reopened").with(Arg::Works(id)).with(Arg::Town(w.town)),
            because: Some(Said::new("works.why.by_hand_again")),
            weight: 1.0,
        });
    }

    fn ask_less(&mut self, id: WorksId, coin: Coin, look: &Look, tray: &mut Tray) {
        let w = &mut self.works[id];
        if w.state == WorksState::Cold && look.day.years_since(w.since) > look.given(&RUIN_YEARS) {
            w.change(WorksState::Derelict, look.day);
        }
        if w.small || w.for_sale.is_none() { return; }
        w.for_sale = Some(coin.max(Coin(ONE)));
        tray.call(Call::ForSale { works: id, least: coin });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The second and the fourth of five plants are pulled down between the morning and the evening of a day.
    #[test]
    fn an_answer_finds_its_plant() {
        let (id, other) = (WorksId(3), WorksId(4));
        let all = Works { pulled_down: vec![(id, 3), (id, 1)], ..Works::default() };
        let now: Vec<Option<usize>> = (0..5).map(|n| all.stands_now(id, n)).collect();
        assert_eq!(now, [Some(0), None, Some(1), None, Some(2)]);
        assert_eq!(all.stands_now(other, 3), Some(3));
    }
}
