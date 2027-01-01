//! A works' week: what to make, from orders and stocks and the price against the cost of a
//! run; and then what the hands that are there and the scarcest input allow.
//!
//! What keeps this from swinging: a maker takes the usual week for its measure and not the
//! last one, mends a gap in stock over more weeks than the stock lasts, and changes a plan
//! by degrees. So a good month sends no wave of orders up the chain.

use crate::given::*;
use crate::memory::*;
use crate::sums::*;
use crate::{machine, tag};
use base::*;
use board::{Happening, Look, Thing, Tray, What};
use books::{BookAct, Why};
use land::GroundAct;

/// Goes over what the works makes, needs and lacks, after its plants or its sums changed.
/// What it remembers of each good and each trade stays.
pub fn set_out(w: &mut Workplace, look: &Look) {
    let facts = look.facts;
    let mut goods: Vec<GoodId> = Vec::new();
    let mut trades: Vec<TradeId> = Vec::new();
    for l in &w.lines {
        goods.extend(facts.recipes[l.recipe].makes.iter().map(|m| m.0));
        if l.is_lit() {
            goods.extend(l.sum.takes.iter().map(|t| t.0));
            goods.extend(l.sum.helps.iter().map(|h| h.good));
            trades.extend(l.sum.hands.iter().map(|h| h.0));
        }
    }
    for m in &w.mends {
        goods.extend(m.goods.iter().map(|g| g.0));
        trades.extend(m.hours.iter().map(|h| h.0));
    }
    trades.extend(w.jobs.iter().map(|j| j.trade));
    trades.extend(w.studies.map(|s| s.0));
    // Whatever still lies in the store is sold from it.
    if let Some(store) = w.store { goods.extend(look.books.store(store).goods.iter().map(|g| g.0)); }
    goods.sort_unstable();
    goods.dedup();
    trades.sort_unstable();
    trades.dedup();

    let mut before = std::mem::take(&mut w.shelves);
    w.shelves = goods
        .into_iter()
        .map(|good| match before.iter().position(|s| s.good == good) {
            Some(n) => before.swap_remove(n),
            None => {
                let ware = facts.find.good_ware[good];
                Shelf {
                    good,
                    ware,
                    weekday: weekday(look, w.town, ware),
                    made: false,
                    ask: Price(0),
                    tag: Price(0),
                    cost: 0.0,
                    flow: 0.0,
                    need: 0.0,
                    offered: 0.0,
                    sold: 0.0,
                    last: look.day,
                    drawn: 0.0,
                    drawing: 0.0,
                    owed: 0.0,
                    usual: 0.0,
                    bidding: false,
                    vain: 0,
                    short: Default::default(),
                    hurt: 1.0,
                }
            }
        })
        .collect();
    for s in &mut w.shelves {
        let makes = w.lines.iter().any(|l| facts.recipes[l.recipe].makes.iter().any(|m| m.0 == s.good));
        // What is bought teaches him by each purchase what it usually costs ([`crate::hear`]). What he has only ever made himself costs what it costs here now, or it would keep the price of the year in which the works was founded.
        let own = s.made && s.need <= w.lines.iter().map(|l| l.runs * of(&facts.recipes[l.recipe].makes, s.good)).sum::<f64>();
        if s.usual <= 0.0 || own { s.usual = cost::to_have(look, w.town, s.good).unwrap_or(s.usual); }
        // Whoever only begins to make something has not waited for buyers yet.
        if makes && !s.made { s.last = look.day; }
        s.made = makes;
    }
    let mut before = std::mem::take(&mut w.posts);
    w.posts = trades
        .into_iter()
        .map(|trade| match before.iter().position(|p| p.trade == trade) {
            Some(n) => before.swap_remove(n),
            None => {
                let ware = facts.find.trade_ware[trade];
                Post { trade, ware, weekday: weekday(look, w.town, ware), want: 0.0, have: 0.0, own: 0.0, boys: 0.0, usual: 0.0, over: 0, bidding: false, vain: 0 }
            }
        })
        .collect();
    for p in &mut w.posts { p.usual = cost::wage(look, w.town, p.trade); }
    for n in 0..w.lines.len() {
        let main = w.lines[n].main(facts);
        if let Some(s) = w.shelf(main) { w.lines[n].day = w.shelves[s].weekday; }
    }
    count(w, look);
    crate::stores::reckon(w, look);
}

/// When a works has come under another town its markets fall on other days.
pub fn other_days(w: &mut Workplace, look: &Look) {
    for s in &mut w.shelves { s.weekday = weekday(look, w.town, s.ware); }
    for p in &mut w.posts { p.weekday = weekday(look, w.town, p.ware); }
    set_out(w, look);
}

/// Adds up what the plants would use in a week, and the hours a day there is work for.
///
/// Goods are wanted for the whole plan, so that everybody can see what is lacking. Hands are
/// wanted for as much of it as the goods have allowed of late, and never for nothing: whoever
/// has no yarn sends most of his weavers home before the purse is empty, and keeps a few who
/// know the looms.
pub fn count(w: &mut Workplace, look: &Look) {
    let mending = look.given(&MEND_WEEKS);
    let few = look.given(&SPARE);
    for s in &mut w.shelves { s.need = 0.0; }
    for p in &mut w.posts {
        p.want = 0.0;
        p.have = 0.0;
    }
    for n in 0..w.lines.len() {
        if !w.lines[n].is_lit() { continue; }
        for t in 0..w.lines[n].sum.takes.len() {
            let (good, amount) = w.lines[n].sum.takes[t];
            if let Some(s) = w.shelf(good) { w.shelves[s].need += amount * w.lines[n].wished; }
        }
        for h in 0..w.lines[n].sum.hands.len() {
            let (trade, hours) = w.lines[n].sum.hands[h];
            if let Some(p) = w.post(trade) { w.posts[p].want += hours * w.lines[n].wished * w.lines[n].fed.max(few) / DAYS; }
        }
    }
    for m in 0..w.mends.len() {
        for h in 0..w.mends[m].hours.len() {
            let (trade, hours) = w.mends[m].hours[h];
            if let Some(p) = w.post(trade) { w.posts[p].want += hours * (1.0 - w.mends[m].done).max(0.0) / mending / DAYS; }
        }
    }
    // Where nothing is made there is nothing to study.
    if let Some((trade, hours)) = w.studies.filter(|_| w.lines.iter().any(|l| l.is_lit() && l.makes(look.facts) > 0.0))
        && let Some(p) = w.post(trade)
    {
        w.posts[p].want += hours;
    }
    for j in 0..w.jobs.len() {
        if let Some(p) = w.post(w.jobs[j].trade) { w.posts[p].have += w.jobs[j].hours; }
    }
    crate::masters::spread(w);
}

/// Measures of a line's main product that its owner would like to have made this week.
fn wanted(w: &Workplace, s: usize, days: f64, look: &Look) -> f64 {
    let shelf = &w.shelves[s];
    let spare = look.given(&SPARE);
    let makers = || w.lines.iter().filter(move |l| l.is_lit() && l.main(look.facts) == shelf.good);
    // A little is always put in the window: whoever shows nothing never hears that
    // somebody would have bought it.
    let window = spare * makers().map(|l| l.most(look.facts) * l.out(look.facts)).sum::<f64>();
    let use_ = (shelf.flow + shelf.need).max(window);
    if fleeting(&look.facts.goods[shelf.good]) { return use_ * (1.0 + spare); }
    let lies = w.store.map_or(0.0, |store| look.books.has(store, shelf.good).to_f64());
    let ripens: f64 = makers().map(|l| l.ripening.iter().map(|r| r.1).sum::<f64>() * l.out(look.facts)).sum();
    // What takes months to ripen has to be begun months ahead.
    let should = use_ * (w.cover_of(shelf.good, look) + days / 7.0) + w.mending_of(shelf.good);
    (use_ + (should - lies - ripens) / look.given(&CATCH_UP)).max(0.0)
}

/// How much of a week's plan the hands can do. Whoever is there lends a hand where one is
/// missing, though the wrong hand does less.
fn staffed(w: &Workplace, needs: &[f64], help: f64) -> f64 {
    let enough = |share: f64| {
        let (mut short, mut spare) = (0.0, 0.0);
        for (post, need) in w.posts.iter().zip(needs) {
            let left = post.have * DAYS - need * share;
            if left < 0.0 { short -= left } else { spare += left }
        }
        short <= spare * help + 1e-9
    };
    if enough(1.0) { return 1.0; }
    let (mut lo, mut hi) = (0.0, 1.0);
    for _ in 0..12 {
        let mid = (lo + hi) / 2.0;
        if enough(mid) { lo = mid } else { hi = mid }
    }
    lo
}

/// The place of a grate in the list of what is being mended: it is none of the parts that the facts write down for a plant.
const GRATE_PART: usize = usize::MAX;

/// A plant burns what its grate was built for. When there has been none of that for some weeks, and another fuel is to be had here with
/// which a run would pay, its own hands build it another grate. Whoever had once chosen a fuel was bound to it for life before: a
/// baker with cold ovens and coal at his door, in a country that had run out of the gas he was built for.
fn another_fire(id: WorksId, w: &mut Workplace, n: usize, look: &Look, tray: &mut Tray) {
    let line = &w.lines[n];
    let Some(was) = line.fuel.filter(|_| w.store.is_some()) else { return };
    // Not while the last one is still being built: its hands had half their work or less for want of the old fuel, and nobody has had the time to fetch any of the
    // new. A bath house of 1950 laid seven grates in four months, one in a week, and had not once been to market for what they burned.
    if w.mends.iter().any(|m| m.line == n && m.part == GRATE_PART) { return; }
    let Some(k) = w.shelf(was) else { return };
    let vain = w.shelves[k].vain;
    let there = w.at_hand(k, look);
    // None of it for some weeks, or so little that the works has done half of its work or less.
    let starved = vain as f64 >= look.given(&GRATE_WEEKS) || line.fed < 0.5;
    if !starved || there >= of(&line.sum.takes, was) * line.wished * 0.5 { return; }
    let mut other = line.clone();
    other.fuel = None;
    let Some((sum, Some(fuel))) = reckon(&other, w, look) else { return };
    if fuel == was || brings_now(line, w, look) < sum.gross * (1.0 - look.given(&EITHER_WAY)) { return; }
    // The bars, the doors and the flue, in hours of whoever works there most.
    let Some(trade) = sum.hands.iter().max_by(|a, b| a.1.total_cmp(&b.1)).map(|h| h.0) else { return };
    let hours = line.paid * look.given(&GRATE) / cost::wage(look, w.town, trade).max(1e-9);
    w.mends.push(Mend { line: n, part: GRATE_PART, share: 0.0, goods: Vec::new(), hours: vec![(trade, hours)], done: 0.0, bears: 1.0, at: Vec::new(), years: 0.0, since: look.day });
    let line = &mut w.lines[n];
    (line.sum, line.fuel) = (sum, Some(fuel));
    if !w.small {
        tray.tell(Happening {
            day: look.day,
            what: What::WorksChanged,
            of: vec![Thing::Works(id), Thing::Town(w.town), Thing::Good(fuel)],
            at: Some(w.at),
            said: Said::new("works.another_fire").with(Arg::Works(id)).with(Arg::Good(fuel)),
            because: Some(Said::new("works.why.no_fuel").with(Arg::Good(was)).with(Arg::Number(vain as f64, Unit::Weeks))),
            weight: 0.5,
        });
    }
    set_out(w, look);
}

/// A week's making of one plant, on the market day of what it makes. Tells how many
/// measures of its main product will be on the shelf this evening.
pub fn run_line(id: WorksId, w: &mut Workplace, n: usize, look: &Look, tray: &mut Tray) -> Option<(GoodId, f64)> {
    let facts = look.facts;
    let store = w.store?;
    let who = Party::Works(id);
    let recipe = &facts.recipes[w.lines[n].recipe];
    let (main, out) = recipe.makes[0];
    let mut fresh = 0.0;
    w.touched = look.day;

    // What has ripened comes out, whether or not anything new is begun.
    let ripe: f64 = w.lines[n].ripening.iter().filter(|r| r.0 <= look.day).map(|r| r.1).sum();
    if ripe > 0.0 {
        w.lines[n].ripening.retain(|r| r.0 > look.day);
        let of = times(&w.lines[n].sum.takes, ripe);
        // Peat that was cut in May has dried by July: it was dug, and only what was used up in digging it had been in hand.
        let why = if recipe.digs.is_some() { Why::Dug } else { Why::Made };
        tray.book(who, tag::of(tag::RIPE, n), BookAct::Run { store, takes: Vec::new(), gives: times(&recipe.makes, ripe), why, rest: books::Rest::OutOf(of) });
        fresh += ripe * out;
    }
    let could = w.lines[n].full(look.facts) / rate::WEEKS_IN_YEAR;
    if w.lines[n].is_lit() { another_fire(id, w, n, look, tray); }
    if !w.lines[n].is_lit() || could <= 0.0 {
        w.lines[n].asked = 0.0;
        w.lines[n].wear(0.0, look.given(&IDLE_WEAR));
        return (fresh > 0.0).then_some((main, fresh));
    }

    // What is wanted, less what a cheaper plant under this roof will make of it.
    let s = w.shelf(main)?;
    let roofed = crate::premises::roofed(id, w, look);
    let line = &w.lines[n];
    let cheaper: f64 = w
        .lines
        .iter()
        .enumerate()
        .filter(|(k, l)| *k != n && l.is_lit() && l.main(facts) == main && (l.sum.each, *k) < (line.sum.each, n))
        .map(|(_, l)| l.wished * l.out(facts))
        .sum();
    // Benches for which no room has been found yet are of no use to anybody.
    let mut most = line.most(facts) * roofed;
    // Behind a dam no more is made than the river gives, day and night.
    if crate::water::is_dam(look, line.recipe, line.build) { most = most.min(w.river.map_or(0.0, |r| r.1 as f64) * 24.0 * 7.0 / facts.recipes[line.recipe].power_kwh.max(1.0)); }
    let desired = ((wanted(w, s, recipe.days, look) - cheaper) / out).max(0.0);
    // What a run costs when it makes as much as it would sell. By what it costs at the pace of these weeks a power station that had once gone short of
    // coal never came back: at a quarter of its pace a kilowatt hour bore four times the crew, so it did not pay to make any more, while the town
    // around it asked in vain for forty times what it made.
    let would = (desired.min(most).max(line.wished).max(line.runs) * rate::WEEKS_IN_YEAR).clamp(line.full(facts) * 0.25, line.full(facts).max(1e-6));
    let gross = line.sum.gross + line.sum.at_pace(would);
    let brings = brings_now(line, w, look);
    let either = look.given(&EITHER_WAY);
    let pays = if gross > 0.0 { maths::ease(1.0 - either, 1.0 + either, brings / gross) } else { 1.0 };
    // Where nobody sold any at the last market, what was offered there says little: the crowd that
    // will not pay the cost hides the few who would. So a little is made and shown at what it
    // costs, or the few would never meet it.
    let shown = if good_line(look, w.town, main).price.is_none() { desired.min(most * look.given(&SPARE)) } else { 0.0 };
    let wish = if may_run(look, w.town, line.recipe) { (desired.min(most) * pays).max(shown) } else { 0.0 };
    let line = &mut w.lines[n];
    line.wished += (wish - line.wished) * look.given(&TURN);
    count(w, look);

    // What the hands can do. The hours are shared among the plants by what each wishes.
    let line = &w.lines[n];
    let counted = line.wished * line.fed.max(look.given(&SPARE));
    let needs: Vec<f64> = w
        .posts
        .iter()
        .map(|p| p.want * DAYS + of(&line.sum.hands, p.trade) * (wish - counted).max(0.0))
        .collect();
    let mut runs = wish * staffed(w, &needs, look.given(&WRONG_HAND));

    // What the scarcest input allows. Worn tools hold back nothing until they have been put
    // off for too long.
    w.lacks = None;
    let mut fed = 1.0f64;
    let line = &w.lines[n];
    for (good, amount) in &line.sum.takes {
        // Less than the smallest unit is as good as nothing.
        if *amount <= 0.0 || amount * wish * (ONE as f64) < 1.0 { continue; }
        let Some(k) = w.shelf(*good) else { continue };
        let shelf = &w.shelves[k];
        if only_drives(look, line.recipe, *good) {
            // Further down, when it is known for how much there is everything else.
        } else if needed(look, line.recipe, *good) {
            let at_hand = w.at_hand(k, look);
            fed = fed.min((at_hand / (amount * wish)).max(0.0));
            if at_hand < amount * runs {
                runs = (at_hand / amount).max(0.0);
                w.lacks = Some(*good);
            }
        } else if shelf.owed > shelf.need * look.given(&PUT_OFF) {
            runs *= cost::blunt(look, *good);
            w.lacks = Some(*good);
        }
    }

    // And what the things allow that the work is done with. A new hall waits for its first servers.
    if let Some((most, good)) = machine::allows(line, w.town, look, wish) {
        fed = fed.min(most / wish);
        if most < runs { (runs, w.lacks) = (most, Some(good)); }
    }
    let line = &w.lines[n];

    // What stands still for want of current or hay is done by hands, and takes longer. As much as there is
    // current for is done with it all the same: a mill that gets three quarters of its current grinds
    // three quarters of its corn, and only the last quarter is turned by hand.
    let (mut by_hands, mut still, mut cranks, mut lacks) = (0.0f64, 0.0f64, 0.0f64, None);
    for (good, amount) in &line.sum.takes {
        if *amount <= 0.0 || amount * runs * (ONE as f64) < 1.0 || !only_drives(look, line.recipe, *good) { continue; }
        let Some(k) = w.shelf(*good) else { continue };
        let there = w.at_hand(k, look);
        let short = 1.0 - there / (amount * runs);
        if short <= 0.0 { continue; }
        by_hands += by_hand(look, w.town, line, *good, short);
        if short > still { (still, lacks) = (short, Some(*good)); }
        if !cost::helps(facts, line.recipe, *good) { cranks = cranks.max(short); }
    }
    if still > 0.0 {
        let slow = slower(line, by_hands / still);
        runs *= 1.0 - still + still * slow;
        // Nobody is kept at the crank whose wage is more than what he turns out is worth. But nobody goes home because the
        // master writes his letters himself.
        if (brings - (gross - line.sum.wages)) * slow < line.sum.wages { fed = fed.min(1.0 - cranks); }
        w.lacks = w.lacks.or(lacks);
    }

    // How it has gone of late, for its own plans and for whoever counts it as a rival. A week
    // in which it could not have paid for what it wished to do is a poor one too, however
    // well a run would pay: a works without coin comes to an end, and somebody who has some
    // takes it up.
    let dry = wish > 0.0 && runs * out * (ONE as f64) < 1.0 && w.free(look) < wish * (gross - line.sum.own);
    let notice = look.given(&NOTICE);
    let (waits, small) = (w.is_half_done(), w.small);
    let line = &mut w.lines[n];
    if wish > 1e-9 {
        // In a small shop everybody sees on the same morning that there is no leather (`market_day::hands`).
        line.fed += (fed - line.fed) * if small && fed < line.fed { 1.0 } else { notice };
        line.able += ((runs / wish).min(1.0) - line.able) * notice;
    }
    // And a price that would pay is no use to a plant that never runs: for want of stuff, or because nobody comes for what lies on its shelf.
    let hardly = runs < line.most(facts) * look.given(&NO_RUN);
    line.still = if hardly && !waits { line.still.saturating_add(1) } else { 0 };
    line.poor = if (brings < gross || dry) && !waits { line.poor.saturating_add(1) } else { line.poor.saturating_sub(4) };

    if recipe.digs.is_some() {
        // First the ground, then the cart: what is sold tomorrow is what was found today.
        w.lines[n].asked = runs;
        if let Some(lode) = w.lode {
            let tonnes = runs * out * crate::mine::tonnes(look, main);
            let mut from = [Amount::NONE; 3];
            from[lode.class.min(2) as usize] = Amount::from_f64(tonnes);
            if tonnes > 0.0 { tray.ground(who, tag::of(tag::DIG, n), GroundAct::Dig { bed: lode.bed, tonnes: from }); }
        }
        if runs <= 0.0 { done(w, n, 0.0, look); }
        return (fresh > 0.0).then_some((main, fresh));
    }
    if runs * out * (ONE as f64) < 1.0 {
        w.lines[n].asked = 0.0;
        done(w, n, 0.0, look);
        return (fresh > 0.0).then_some((main, fresh));
    }
    let slow = recipe.days >= 7.0;
    start(id, w, n, runs, Why::Made, look, tray);
    if !slow { fresh += runs * out; }
    (fresh > 0.0).then_some((main, fresh))
}

/// Puts so many runs on the tray: everything out of the store that keeps, and what comes
/// of it unless it has to ripen.
pub fn start(id: WorksId, w: &mut Workplace, n: usize, runs: f64, why: Why, look: &Look, tray: &mut Tray) {
    let Some(store) = w.store else { return };
    let facts = look.facts;
    let recipe = &facts.recipes[w.lines[n].recipe];
    w.lines[n].using.clear();
    let mut takes: Vec<(GoodId, Amount)> = Vec::with_capacity(w.lines[n].sum.takes.len());
    let mut vat: Vec<(GoodId, Amount)> = Vec::new();
    for t in 0..w.lines[n].sum.takes.len() {
        let (good, amount) = w.lines[n].sum.takes[t];
        let Some(k) = w.shelf(good) else { continue };
        let wants = amount * runs;
        let has = w.lies(k, look);
        let hard = needed(look, w.lines[n].recipe, good);
        let drives = only_drives(look, w.lines[n].recipe, good);
        let shelf = &mut w.shelves[k];
        // What was drawn on the day it was bought has left the store already. The rest of it is there for the next plant, current as well as milk.
        let from_vat = wants.min(shelf.in_vat());
        shelf.drawn -= from_vat;
        let rest = wants - from_vat;
        if from_vat > 0.0 { vat.push((good, Amount::from_f64(from_vat))); }
        let take = if drives {
            // What the horse has not had today it does not want tomorrow as well.
            rest.min(has)
        } else if hard {
            rest
        } else {
            // Wear that was put off is made good as soon as the new tools are there.
            let all = rest + shelf.owed;
            let now = all.min(has);
            shelf.owed = all - now;
            w.lines[n].using.push((good, now));
            now
        };
        let take = Amount::from_f64(take);
        if take.is_some() {
            shelf.asks_for(take.to_f64());
            takes.push((good, take));
        }
    }
    let rest = if recipe.days >= 7.0 { books::Rest::InHand } else if vat.is_empty() { books::Rest::Usual } else { books::Rest::OutOf(vat) };
    let gives = if recipe.days >= 7.0 { Vec::new() } else { times(&recipe.makes, runs) };
    w.lines[n].asked = runs;
    tray.book(Party::Works(id), tag::of(tag::RUN, n), BookAct::Run { store, takes, gives, why, rest });
}

/// So many runs of a plant were really done this week.
pub fn done(w: &mut Workplace, n: usize, runs: f64, look: &Look) {
    let facts = look.facts;
    let study = crate::study::does(w, look);
    let Some(line) = w.lines.get_mut(n) else { return };
    let recipe = &facts.recipes[line.recipe];
    let could = (line.full(facts) / rate::WEEKS_IN_YEAR).max(1e-9);
    let busy = (runs / could).min(1.0);
    line.asked = 0.0;
    // What was begun in the morning is still made though its fire was put out at noon. It makes nothing of late all the same: a plant that went cold on the day of its week's making was said to make something for as long as it stood there.
    if line.is_lit() { line.runs += (runs - line.runs) * look.given(&NOTICE); }
    line.wear(busy, look.given(&IDLE_WEAR));
    machine::wear(line, runs);
    // Learning by doing: what is still to be learnt shrinks with every week at work. But one works
    // does not learn a new trade to its end alone: it gets a little ahead of the others in its
    // town, and goes on when they have come after (`knowing::skill`). Whom it keeps to study its work
    // take it further, and sooner.
    let ahead = town_skill(look, w.town, line.recipe) + look.given(&AHEAD) * (1.0 + study);
    line.skill += (ahead.min(1.0) as f32 - line.skill).max(0.0) * ((1.0 + study) * busy / rate::WEEKS_IN_YEAR / look.given(&LEARN_YEARS)) as f32;
    if recipe.days >= 7.0 && runs > 0.0 {
        line.ripening.push((look.day + recipe.days as i32, runs));
    }
}

/// So many times a list of goods, in whole amounts.
pub fn times(list: &[(GoodId, f64)], n: f64) -> Vec<(GoodId, Amount)> {
    list.iter().map(|(g, a)| (*g, Amount::from_f64(a * n))).filter(|x| x.1.is_some()).collect()
}
