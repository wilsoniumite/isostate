//! Who would have paid and who would have got, had another answer been in force last year
//! (design page 12, "Who pays and who gets").
//!
//! It is a small view on purpose, and the same that the groups themselves would take: last
//! year's people and last year's pay, with one law changed and nobody doing anything about
//! it. What one pays another gets, so the sums over all people come to nought, but for laws
//! that change how much is worked.
//!
//! Each sum is held against how things are where the law says nothing of the kind: a pension against none, a
//! fence against open grass. Beside what each way of living pays or gets stands how much changes hands in all
//! ([`Sum::moves`]), for some of it passes between two who live alike: a wife's wage from her husband's
//! purse into her own is a great deal of coin and makes no way of living richer.
//!
//! The taxes are held against those of last year: the government is paid for in any case, and without any tax there would be none. As long as each of these answers was charged with all that is
//! raised, everybody lost by every one of them, by "no tax" and by the one in force as well. And what becomes of the money that is left over is held against taxes so low that none is.
//!
//! Only who has a voice has no sum: it decides who decides, and moves no coin by itself.

use crate::{State, given::*, laws::InForce, services::KINDS, sums, sums::Kind};
use base::*;
use board::{LivesOn, Look};
use books::Terms;
use facts::{Medium, Task};

/// Each law once a month, on a day of its own: all its answers.
pub(crate) fn today(s: &mut State, look: &Look) {
    if s.sums.heads() <= 0.0 { return; }
    for (id, law) in look.facts.laws.iter() {
        if !look.turn(law.key, sums::MONTH, "who would gain") { continue; }
        let known = Seen::of(s, look);
        let sums: Vec<Sum> = (0..law.answers.len()).map(|a| reckon(s, look, &known, id, a)).collect();
        s.book.lines[id].would = sums.iter().map(|x| x.a_head).collect();
        s.book.lines[id].moves = sums.iter().map(|x| x.moves as f32).collect();
    }
}

/// What one answer comes to: pounds a head by way of living, and all that would have changed hands.
#[derive(Clone, Copy, Debug, Default)]
struct Sum { a_head: [f32; KINDS], moves: f64 }

/// What is known of the last year beside the count of everybody's means.
struct Seen {
    /// By whom what firms earn or lose is felt, who buys, who pays the rates of the towns, and for what rooms are let: pounds,
    /// by way of living.
    owns: [f64; KINDS],
    buys: [f64; KINDS],
    rates: [f64; KINDS],
    rents: [f64; KINDS],
    /// Wages, by whoever earns them, and of those the wages of women.
    wages: [f64; KINDS],
    hers: [f64; KINDS],
    /// What women would have had beyond that at a man's pay for the same work.
    held_back: [f64; KINDS],
    /// What closed trades are paid beyond what the learning is worth.
    closed: [f64; KINDS],
}

impl Seen {
    fn of(s: &State, look: &Look) -> Seen {
        let kinds = &s.sums.kinds;
        let shares: f64 = kinds.iter().map(|k| k.shares).sum();
        let mut out = Seen {
            // Before anybody was paid a share, those who live on what they own.
            owns: kinds.each_ref().map(|k| if shares > 0.0 { k.shares } else { k.rents }),
            buys: kinds.each_ref().map(|k| k.bought),
            rates: [0.0; KINDS],
            rents: [0.0; KINDS],
            wages: kinds.each_ref().map(|k| k.wages),
            hers: [0.0; KINDS],
            held_back: [0.0; KINDS],
            closed: [0.0; KINDS],
        };
        let hauls = crate::services::usual(look.facts, Task::Hauling);
        let least = look.facts.trades.rows().iter().map(|t| t.school_years + t.work_years).fold(f64::INFINITY, f64::min);
        for (_, g) in look.board.groups_alive().filter(|(_, g)| g.gone.is_none()) {
            let k = g.lives_on as usize;
            out.rents[k] += sums::worth_of(sums::rooms_at(g), sums::rents(look, g.town));
            let wages = g.income[0].at_least_none().to_f64().0 * sums::heads(g);
            if let Some(l) = look.board.living.get(g.town) {
                let hers = wages * l.hers.clamp(0.0, 1.0) as f64;
                out.hers[k] += hers;
                if l.her_pay > 0.0 { out.held_back[k] += hers * (1.0 / l.her_pay as f64 - 1.0).max(0.0); }
            }
            // Trades that take years beside a master let in whom their members choose.
            let Some(t) = g.trade.and_then(|t| Some((t, look.facts.trades.get(t)?))).filter(|t| closed(t.1)) else { continue };
            let Some(common) = hauls.map(|h| cost::wage(look, g.town, h)) else { continue };
            let fair = common * maths::pow(1.0 + look.given(&cost::LEARNING), t.1.school_years + t.1.work_years - least);
            let paid = cost::wage(look, g.town, t.0);
            if paid > fair { out.closed[k] += (wages + g.income[1].at_least_none().to_f64().0 * sums::heads(g)) * (1.0 - fair / paid); }
        }
        // The farms and the works pay rates as well as the homes do.
        let farms: f64 = s.sums.farms.rows().iter().sum();
        let works: f64 = s.works_ground.rows().iter().sum();
        let owned: f64 = out.owns.iter().sum::<f64>().max(1e-9);
        let holds: f64 = look.board.holdings.iter().map(|h| h.ha.max(0.0) as f64).sum();
        let all: f64 = s.sums.hectares.rows().iter().sum::<f64>().max(1e-9);
        let own = (holds / all).min(1.0);
        for k in 0..KINDS { out.rates[k] = out.rents[k] + (farms * (1.0 - own) + works) * out.owns[k] / owned; }
        out.rates[LivesOn::Land as usize] += farms * own;
        out
    }
}

/// Is this a trade that its members can keep to themselves? What is learnt at home or in weeks is not (`people`, learning.rs).
fn closed(t: &facts::Trade) -> bool { t.work_years >= 2.0 && !t.at_home }

/// Shares of one list, for whoever pays or gets by it.
fn parts(by: &[f64; KINDS]) -> [f64; KINDS] {
    let all: f64 = by.iter().map(|x| x.max(0.0)).sum();
    if all > 0.0 { by.map(|x| x.max(0.0) / all) } else { [0.0; KINDS] }
}

/// So many pounds from those to these, each by his part. Returns what changed hands.
fn pass(pays: &mut [f64; KINDS], much: f64, from: &[f64; KINDS], to: &[f64; KINDS]) -> f64 {
    let (from, to) = (parts(from), parts(to));
    if much <= 0.0 || from == [0.0; KINDS] || to == [0.0; KINDS] { return 0.0; }
    for k in 0..KINDS { pays[k] += much * (to[k] - from[k]); }
    much
}

/// Which part of public money each kind of living pays, under these taxes.
fn bears(s: &State, force: &InForce) -> [f64; KINDS] {
    let laid = sums::laid(&s.sums, force, &s.wide);
    // What firms pay is taken from those who own them: whoever was paid a share last year, and
    // before anybody was, those who live on what they own.
    let shares: f64 = s.sums.kinds.iter().map(|k| k.shares).sum();
    let owns = |k: &Kind| if shares > 0.0 { k.shares } else { k.rents };
    let owned: f64 = s.sums.kinds.iter().map(owns).sum::<f64>().max(1e-9);
    let all: f64 = laid.iter().map(|l| l.base * l.rate).sum();
    if all <= 0.0 { return [0.0; KINDS]; }
    s.sums.kinds.each_ref().map(|k| {
        let rent = k.rents * s.wide.ground * (1.0 - force.rent_to_all.clamp(0.0, 1.0));
        (k.taxed_wages * force.tax_pay + rent * force.tax_rent + k.bought * force.tax_sales + laid[3].base * force.tax_works * owns(k) / owned) / all
    })
}

/// What the taxes come to under these laws: what is left when everything is paid, which part of them each kind of living bears, and pounds a year that they and what is handed out of them leave to each.
struct Raised { over: f64, taxed: [f64; KINDS], leaves: [f64; KINDS] }

fn raised(s: &State, look: &Look, force: &InForce, by_head: &[f64; KINDS]) -> Raised {
    let need = crate::treasury::needs(s, look, force);
    // Where everybody gets what is left the taxes stand as the law has them, and whatever is promised to somebody comes off what goes out by head.
    let over = if force.left_over > 0 { (sums::laid(&s.sums, force, &s.wide).iter().map(|l| l.brings(look, 1.0)).sum::<f64>() - need).max(0.0) } else { 0.0 };
    // Of debts no more is paid than there are. Those who are paid have as much less out on loan, so nobody gains by it.
    let over = if force.left_over == 2 { over.min(crate::treasury::owes(s, look)) } else { over };
    let taxed = bears(s, force);
    // Where its woods bring more than it lays out nobody is asked for a tax ([`sums::level`]), and nobody gains by one.
    let (handed_out, all) = (if force.left_over == 1 { over } else { 0.0 }, (need + over).max(0.0));
    Raised { over, taxed, leaves: std::array::from_fn(|i| handed_out * by_head[i] - all * taxed[i]) }
}

fn reckon(s: &State, look: &Look, seen: &Seen, law: LawId, answer: usize) -> Sum {
    let then = s.book.if_were(look.facts, Some((law, answer)));
    // What this question is about: whatever any of its answers sets.
    let about = |what: &str| look.facts.laws[law].answers.iter().flat_map(|a| &a.effects).any(|e| e.what == what);
    let sets = |what: &str| look.facts.laws[law].answers.get(answer).and_then(|a| a.effects.iter().filter(|e| e.what == what).filter_map(|e| e.to).next_back()).unwrap_or(0.0);
    let by_head: [f64; KINDS] = parts(&s.sums.kinds.each_ref().map(|k| k.heads));
    let Raised { over, taxed, leaves } = raised(s, look, &then, &by_head);
    let bears = if over > 0.0 && then.left_over == 1 { by_head } else { taxed };
    let kept: Vec<&str> = look.facts.laws[law].answers.get(answer).map_or(Vec::new(), |a| a.effects.iter().filter(|e| e.what == "law.kept_work" && e.to == Some(1.0)).filter_map(|e| e.of.as_deref()).collect());
    let (mut pays, mut moves) = between(s, look, seen, &about, &sets, &kept, &bears);
    // Someone gets it, and everybody bears it as the taxes of the day fall.
    let mut give = |gets: [f64; KINDS]| {
        let sum: f64 = gets.iter().sum();
        for i in 0..KINDS { pays[i] += gets[i] - sum * bears[i]; }
        moves += sum;
    };
    let kinds = &s.sums.kinds;
    if about("law.pension") && then.pension_age > 0.0 {
        give(kinds.each_ref().map(|k| k.older(then.pension_age) * then.pension * s.wide.labourer));
    }
    if about("law.care_paid") { give(kinds.each_ref().map(|k| k.care * then.care_paid.clamp(0.0, 1.0))); }
    if about("law.relief") {
        give(std::array::from_fn(|n| match then.relief_to {
            // As the overseers found them, week by week ([`crate::relief`]).
            1 => s.lacked.all[n],
            2 => s.lacked.in_house[n],
            3 => kinds[n].heads * then.relief * s.wide.bare,
            _ => 0.0,
        }));
    }
    if about("law.school_paid") || about("law.university_paid") {
        // What it cost last year for each child who had a place, for as many as this
        // answer sends to school. Children get it where they live.
        let children: f64 = kinds.iter().map(|k| k.children).sum::<f64>().max(1.0);
        let school = if about("law.school_paid") {
            let years = (then.school_to - look.given(&SCHOOL_FROM)).max(0.0);
            // Children are counted to about fifteen.
            children * (years / 15.0).min(1.0) * then.school_paid * school_year(s, look)
        } else {
            0.0
        };
        give(kinds.each_ref().map(|k| school * k.children / children));
        if about("law.university_paid") {
            let students: f64 = s.students.rows().iter().sum();
            let cost = students * then.university_paid * look.given(&TEACHING_A_STUDENT) * teacher(s, look);
            // Those who are learned already, and those who own, send most of theirs.
            let sends = |k: usize| if k == LivesOn::Office as usize || k == LivesOn::Property as usize { kinds[k].children } else { 0.0 };
            let all: f64 = (0..KINDS).map(sends).sum::<f64>().max(1.0);
            give(std::array::from_fn(|k| cost * sends(k) / all));
        }
    }
    if about("law.rent_to_all") {
        let share = then.rent_to_all.clamp(0.0, 1.0) * s.wide.ground;
        let all: f64 = kinds.iter().map(|k| k.rents).sum::<f64>() * share;
        let heads = s.sums.heads();
        for i in 0..KINDS { pays[i] += all * kinds[i].heads / heads - kinds[i].rents * share; }
        moves += all;
    }
    let is_tax = look.facts.laws[law].answers.iter().flat_map(|a| &a.effects).any(|e| e.what.starts_with("law.tax."));
    if is_tax || about("law.left_over") {
        // The same money raised in this way, and what is left of it, beside how it was raised last year; or beside as little as can be raised, where the law asks what becomes of the rest.
        let mut was = s.book.in_force(look.facts);
        if !is_tax { was.left_over = 0; }
        let was = raised(s, look, &was, &by_head).leaves;
        let differs: [f64; KINDS] = std::array::from_fn(|i| leaves[i] - was[i]);
        for i in 0..KINDS { pays[i] += differs[i]; }
        // What one pays less another pays more, or, where debts are paid with it, nobody.
        let [more, less] = [1.0, -1.0].map(|side| differs.iter().map(|x| (x * side).max(0.0)).sum::<f64>());
        moves += if is_tax { more.max(less) } else { over };
    }
    if about("law.day_hours") || about("law.free_days") {
        // Last year's pay was for the year of the law in force. Each answer is held against a
        // year in which this law says nothing, and the other one what it says, at what an hour of that pay comes to.
        let custom = custom(look);
        let hours = |day: Option<f64>, free: f64| cost::under_law(custom, day, Some(free)).all();
        let now = s.book.in_force(look.facts);
        let without = if about("law.day_hours") { hours(None, then.free_days) } else { hours(then.day_hours, 0.0) };
        let lost = (without - hours(then.day_hours, then.free_days)) / hours(now.day_hours, now.free_days).max(ByYear::of(1e-9));
        for i in 0..KINDS {
            pays[i] -= kinds[i].wages * lost;
            moves += kinds[i].wages * lost.abs();
        }
    }
    if about("law.work_from_age") {
        // Children younger than about seven earn nothing anywhere.
        const EARN_FROM: f64 = 7.0;
        let years = (then.work_from.min(15.0) - EARN_FROM).max(0.0);
        for i in [LivesOn::Land as usize, LivesOn::Shopwork as usize] {
            let lost = kinds[i].children * years / 15.0 * look.given(&CHILD_EARNS) * s.wide.labourer;
            pays[i] -= lost;
            moves += lost;
        }
    }
    Sum { a_head: std::array::from_fn(|i| if kinds[i].heads > 0.0 { (pays[i] / kinds[i].heads) as f32 } else { 0.0 }), moves }
}

/// The laws that order nothing of the treasury and say what people may do to one another. `sets` is what the answer
/// asked about sets, and `bears` who pays the taxes under it.
fn between(s: &State, look: &Look, seen: &Seen, about: &dyn Fn(&str) -> bool, sets: &dyn Fn(&str) -> f64, kept: &[&str], bears: &[f64; KINDS]) -> ([f64; KINDS], f64) {
    let mut pays = [0.0f64; KINDS];
    let mut moves = 0.0;
    let one = |k: LivesOn| { let mut out = [0.0; KINDS]; out[k as usize] = 1.0; out };
    if about("law.common") && sets("law.common") < 0.5 {
        // The grass that everybody's cow stood on brings its owner a rent. Whoever had the right to graze there is given
        // a part of the ground, and the rest is the lord's.
        let mut graze = [0.0; KINDS];
        for h in &look.board.holdings { if let Some(g) = look.board.groups.get(h.group) { graze[g.lives_on as usize] += h.beasts.max(0.0) as f64 * look.board.towns.get(h.town).map_or(0.0, |t| t.country as f64); } }
        moves += pass(&mut pays, s.sums.commons * a_hectare_lets_for(look) * sets("law.common_to_lords"), &graze, &one(LivesOn::Property));
    }
    if about("law.roads") {
        let mends: f64 = s.councils.rows().iter().filter(|c| c.stands).flat_map(|c| &c.hall.chores).filter(|c| c.what == crate::hall::Doing::Roads).map(|c| c.cost).sum();
        let tolls = tolls(look);
        match sets("law.roads") as u8 {
            // The gates that stand take their toll of all that goes by, and it is in the price of everything.
            1 => moves += mends_of(&mut pays, mends, &seen.rates) + pass(&mut pays, tolls, &seen.buys, &seen.owns),
            2 => moves += mends_of(&mut pays, mends, bears),
            _ => moves += mends_of(&mut pays, mends, &seen.rates),
        }
    }
    if about("law.force_sale") {
        // What was paid for houses in the way last year, or would have been. A court gives what the thing is worth and
        // a little on top; an owner who may say no asks for more, or does not sell.
        let (adds, holds) = (look.given(&cost::given::COURT_ADDS), look.given(&cost::given::WANTS_MORE));
        let paid: f64 = s.passed.cleared.iter().sum();
        let worth = paid / (1.0 + if s.book.in_force(look.facts).force_sale { adds } else { holds });
        let part = if sets("law.force_sale") >= 1.0 { adds } else { holds };
        moves += pass(&mut pays, worth * part, &seen.buys, &s.passed.cleared);
    }
    if about("law.old_buildings") && sets("law.old_buildings") >= 1.0 {
        // What the ground is worth to whoever would build there: its owner goes without, and whoever lives there now stays.
        moves += pass(&mut pays, old_houses(look, sets("law.old_buildings")), &one(LivesOn::Property), &seen.rents);
    }
    if about("law.union") && sets("law.union") >= 1.0 {
        // Members hold out for a tenth more, or twice that where nobody else is hired. Their masters pay it.
        moves += pass(&mut pays, seen.wages.iter().sum::<f64>() * look.given(&UNION_ADDS) * sets("law.union"), &seen.owns, &seen.wages);
    }
    if about("law.trade_open") && sets("law.trade_open") < 0.5 {
        // Whoever buys of a closed trade pays for the door.
        moves += pass(&mut pays, seen.closed.iter().sum(), &seen.buys, &seen.closed);
    }
    // From his purse into hers, in the same house.
    if about("law.wife_purse") && sets("law.wife_purse") > 0.5 { moves += seen.hers.iter().sum::<f64>(); }
    if about("law.women_pay") && sets("law.women_pay") > 0.5 {
        moves += pass(&mut pays, seen.held_back.iter().sum(), &seen.owns, &seen.held_back);
    }
    if !kept.is_empty() {
        let Taken { gets, less, costs, misses } = taken(look, kept);
        let (gets_all, less_all): (f64, f64) = (gets.iter().sum(), less.iter().sum());
        // The hands who would do it again get their wage, those who mind the machines lose theirs, and whoever buys the
        // thing pays the difference and no longer pays for the machine. What he goes without is lost to him as well.
        for k in 0..KINDS { pays[k] += gets[k] - less[k]; }
        let buys = parts(&seen.buys);
        for k in 0..KINDS { pays[k] -= (gets_all - less_all - costs + misses) * buys[k]; }
        let owns = parts(&seen.owns);
        for k in 0..KINDS { pays[k] -= costs * owns[k]; }
        moves += gets_all + misses;
    }
    if about("law.interest_most") && sets("law.interest_most") > 0.0 {
        let (much, from, to) = above(look, seen, sets("law.interest_most"));
        moves += pass(&mut pays, much, &from, &to);
    }
    if about("law.home_down") && sets("law.home_down") < 1.0 {
        // The state stands behind what is lent on the houses in which people live themselves: what goes wrong with it is lost to
        // everybody who pays taxes, and no more to whoever lent.
        let (much, to) = on_homes(look, seen);
        moves += pass(&mut pays, much * look.given(&cost::given::LOSES_SAFE), bears, &to);
    }
    if about("law.owners_owe") {
        // What owners were called on for, or would have been where the law lets them go.
        let (called, lost): (f64, f64) = (s.passed.called.iter().sum(), s.passed.lost.iter().sum());
        let to = if called > 0.0 { &s.passed.called_to } else { &s.passed.lost };
        let part = match sets("law.owners_owe") as u8 { 0 => 1.0, 1 => 0.5, _ => 0.0 };
        moves += pass(&mut pays, called.max(lost) * part, if called > 0.0 { &s.passed.called } else { &seen.owns }, to);
    }
    if about("law.rival") && sets("law.rival") >= 1.0 {
        // What a firm without a rival earned beyond a fair return on what it is worth.
        let firms = || look.board.firms.rows().iter().filter(|f| f.gone.is_none() && crate::firms::alone(look, f));
        let more: f64 = firms().map(|f| (f.earned.to_f64().0 - f.worth.to_f64() * look.given(&cost::WAITING)).max(0.0)).sum();
        // Where its price is set those who buy have it. Where the state buys the firm it saves everybody taxes.
        moves += pass(&mut pays, more, &seen.owns, if sets("law.rival") >= 2.0 { bears } else { &seen.buys });
    }
    (pays, moves)
}

/// Pounds a year that landlords are paid for a hectare of the farmland that is let. Not what a farm might bear by its harvest: that is many
/// times as much where most of it is eaten by those who grow it, and no landlord has ever seen it.
fn a_hectare_lets_for(look: &Look) -> f64 {
    let (mut rent, mut ha) = (0.0, 0.0);
    for (_, d) in look.books.deals() {
        if let Terms::Lease { what: books::Leased::Farm { m2, .. }, a_month } = &d.terms { (rent, ha) = (rent + a_month.a_year().0, ha + *m2 as f64 / 10_000.0); }
    }
    if ha > 0.0 { rent / ha } else { 0.0 }
}

/// The same roads mended by the same men, and paid for in this way.
fn mends_of(pays: &mut [f64; KINDS], much: f64, by: &[f64; KINDS]) -> f64 {
    let by = parts(by);
    for k in 0..KINDS { pays[k] -= much * by[k]; }
    much
}

/// Pounds a year that are taken at the gates of roads that belong to somebody.
fn tolls(look: &Look) -> f64 {
    let ours = |l: &ways::Link| l.closed.is_none() && !matches!(l.owner, Party::Nobody | Party::State | Party::Council(_)) && look.facts.way_kinds[l.kind].medium == Medium::Road;
    look.ways
        .links
        .iter()
        .filter(|(_, l)| ours(l))
        .map(|(_, l)| {
            let [tonnes, people] = l.a_day();
            (tonnes * l.toll[0].to_f64() + people * l.toll[1].to_f64()) * l.length_m / 1000.0 * rate::YEAR
        })
        .sum()
}

/// Pounds a year of rent that the owners of very old houses in the middle of the towns would have more if they could put
/// up new ones there: the ground they stand on, at the price of the middle, less what it is let for with
/// them. The towns have the sight of them.
fn old_houses(look: &Look, from: f64) -> f64 {
    let year = look.day.year();
    let old = |h: &land::Houses| (year - h.built) as f64 >= from;
    let mut sum = 0.0;
    for (_, s) in look.land.streets.iter().filter(|(_, s)| s.gone.is_none()) {
        let Some(t) = look.board.towns.get(s.town).filter(|t| t.gone.is_none()) else { continue };
        let room = sums::room(look, s.town).unwrap_or(0.0);
        for h in s.houses.iter().filter(|h| old(h)) {
            let Some(b) = look.facts.builds.get(h.build) else { continue };
            let new = (b.floor_m2 + b.yard_m2) * t.ground[0].to_f64().0;
            // What such a house is let for, less what keeping it up takes: about the half.
            let brings = cost::rooms_in(look.facts, h.build, h.storeys) * room * 0.5;
            sum += (new - brings).max(0.0) * h.count.saturating_sub(h.empty) as f64;
        }
    }
    sum
}

/// Interest beyond a rate, on all that is lent in the region: how much a year, who pays it and who has it.
fn above(look: &Look, seen: &Seen, most: f64) -> (f64, [f64; KINDS], [f64; KINDS]) {
    let owns = parts(&seen.owns);
    let (mut all, mut from, mut to) = (0.0, [0.0; KINDS], [0.0; KINDS]);
    let put = |list: &mut [f64; KINDS], who: Party, much: f64| match who {
        Party::Group(g) => if let Some(g) = look.board.groups.get(g) { list[g.lives_on as usize] += much; },
        // Whatever else borrows or lends belongs to somebody.
        _ => for k in 0..KINDS { list[k] += much * owns[k]; },
    };
    for (_, d) in look.books.deals() {
        let Terms::Loan { rate, owed, .. } = &d.terms else { continue };
        let much = (rate.to_f64() - most).max(0.0) * owed.to_f64();
        if much <= 0.0 { continue; }
        all += much;
        put(&mut from, d.from, much);
        put(&mut to, d.to, much);
    }
    (all, from, to)
}

/// What families owe on the houses that they live in, and by way of living who has lent it.
fn on_homes(look: &Look, seen: &Seen) -> (f64, [f64; KINDS]) {
    let owns = parts(&seen.owns);
    let (mut all, mut to) = (0.0, [0.0; KINDS]);
    for (_, d) in look.books.deals() {
        let (Terms::Loan { owed, against: books::Pledge::Houses(_), .. }, Party::Group(_)) = (&d.terms, d.from) else { continue };
        let much = owed.to_f64();
        all += much;
        match d.to {
            Party::Group(g) => if let Some(g) = look.board.groups.get(g) { to[g.lives_on as usize] += much; },
            _ => for k in 0..KINDS { to[k] += much * owns[k]; },
        }
    }
    (all, to)
}

/// What machines did last year of the trades and tasks that a law would keep for people.
struct Taken {
    /// What hands would have been paid for it, and what those who mind the machines were paid, by way of living.
    gets: [f64; KINDS],
    less: [f64; KINDS],
    /// What the machines themselves cost, and what those had of it who own them.
    costs: f64,
    /// What people would go without, at the prices of today. Nobody buys as much cloth at fifty times the hours: he spends
    /// what he spent and has the fiftieth part of it.
    misses: f64,
}

/// So much is paid for a thing today, and so much it would cost by hand: what hands would have of it, and what of the thing its buyers
/// would go without.
fn done_by_hand(paid: f64, costs: f64) -> (f64, f64) { if costs > paid { (paid, paid * (1.0 - paid / costs)) } else { (costs, 0.0) } }

fn taken(look: &Look, kept: &[&str]) -> Taken {
    let (mut gets, mut less, mut costs, mut misses) = ([0.0; KINDS], [0.0; KINDS], 0.0, 0.0);
    let keeps = |t: TradeId, task: Option<Task>| kept.iter().any(|k| *k == look.facts.trades[t].name || task.is_some_and(|x| x.name() == *k));
    // Mills that do without the trade altogether.
    for (_, w) in look.board.works.iter().filter(|(_, w)| w.makes.iter().any(|m| m.a_month.is_some())) {
        for m in w.makes.iter().filter(|m| m.a_month.is_some()) {
            let Some(r) = look.facts.recipes.get(m.recipe).filter(|r| r.spares.iter().any(|t| keeps(*t, None))) else { continue };
            // By hand it takes as long as the quickest way that has such a trade in it.
            let by_hand = look.facts.recipes.rows().iter().filter(|h| !h.makes.is_empty() && h.main() == r.main() && !h.forbidden).filter_map(|h| {
                let hours: f64 = h.hours.iter().filter(|x| r.spares.contains(&x.trade)).map(|x| x.hours).sum();
                let trade = h.hours.iter().find(|x| r.spares.contains(&x.trade))?.trade;
                (hours > 0.0).then_some((hours / h.makes[0].1, trade))
            });
            let Some((hours, trade)) = by_hand.min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1))) else { continue };
            let made = m.a_month.a_year().0;
            let who = lives_by(look, trade);
            let minds: f64 = r.hours.iter().map(|h| made / r.makes[0].1 * h.hours * cost::wage(look, w.town, h.trade)).sum();
            // What is paid for the work of it: the price without the wool.
            let price = |g: GoodId| crate::hall::price(look, w.town, g).unwrap_or(0.0);
            let sold = (made * price(r.main()) - r.takes.iter().map(|(g, n)| made / r.makes[0].1 * n * price(*g)).sum::<f64>()).max(minds);
            let (pays, without) = done_by_hand(sold, made * hours * cost::wage(look, w.town, trade));
            misses += without;
            // Of what is paid today those who own the mills have the rest.
            costs += sold - minds;
            for k in 0..KINDS { gets[k] += pays * who[k]; }
            less[LivesOn::Shopwork as usize] += minds;
        }
    }
    // And helpers that take a part of an hour of it, wherever somebody is hired for it.
    for (t, trade) in look.facts.trades.iter() {
        for (task, does) in &trade.does {
            if *does < 1.0 || !keeps(t, Some(*task)) { continue; }
            for (town, line) in look.board.towns_alive() {
                if line.people == 0 { continue; }
                let hour = cost::hour(look, town, t, *task, look.given(&cost::WAITING));
                if hour.helper.is_none() || hour.hands >= 1.0 || hour.hands <= 0.0 { continue; }
                let at_work: f64 = look.board.groups_in(town).filter(|(_, g)| g.trade == Some(t)).map(|(_, g)| g.at_work as f64).sum();
                let wage = cost::wage(look, town, t);
                // So much work is done, in hours of bare hands.
                let work = at_work * cost::year_hours(look, town).0 / hour.hands;
                let helper = (hour.cost - hour.hands * wage).max(0.0);
                let (pays, without) = done_by_hand(work * (hour.hands * wage + helper), work * wage);
                let who = lives_by(look, t);
                for k in 0..KINDS { gets[k] += (pays - work * hour.hands * wage).max(0.0) * who[k]; }
                misses += without;
                costs += work * helper;
            }
        }
    }
    Taken { gets, less, costs, misses }
}

/// How those live who have learnt a trade, by their heads.
fn lives_by(look: &Look, trade: TradeId) -> [f64; KINDS] {
    let mut out = [0.0; KINDS];
    for (_, g) in look.board.groups_alive().filter(|(_, g)| g.trade == Some(trade)) { out[g.lives_on as usize] += sums::heads(g); }
    let out = parts(&out);
    // A trade that has died out would come back to the workshops.
    if out == [0.0; KINDS] { let mut out = out; out[LivesOn::Shopwork as usize] = 1.0; out } else { out }
}

/// The year of work as the people of the region have it by custom, on the mean of them.
fn custom(look: &Look) -> board::YearOfWork {
    let (mut sum, mut people) = ([0.0f64; 5], 0.0);
    for (id, t) in look.board.towns_alive() {
        let Some(y) = look.board.living.get(id).map(|l| l.year).filter(|y| y.hours > 0.0) else { continue };
        let n = t.everybody() as f64;
        for (s, x) in sum.iter_mut().zip([y.hours, y.church, y.mondays, y.saturdays, y.holidays]) { *s += x as f64 * n; }
        people += n;
    }
    if people <= 0.0 { return cost::usual_year(look.givens); }
    let [hours, church, mondays, saturdays, holidays] = sum.map(|s| (s / people) as f32);
    board::YearOfWork { hours, church, mondays, saturdays, holidays }
}

/// Pounds for one child's year at school: what the towns spend on it, or what a teacher to
/// forty would cost where no town has a school yet.
fn school_year(s: &State, look: &Look) -> f64 {
    let (mut cost, mut desks) = (0.0, 0.0);
    for c in s.councils.rows().iter().filter(|c| c.stands) {
        for p in c.hall.places.iter().filter(|p| crate::services::SERVICES[p.service as usize].key.ends_with("school")) {
            let chore = c.hall.chores.iter().find(|x| x.what == crate::hall::Doing::Place(p.site));
            cost += chore.map_or(0.0, |x| x.cost);
            desks += p.size * look.facts.builds[p.build].rooms;
        }
    }
    if desks > 0.0 { cost / desks } else { cost::usual_day(look.givens, look.board) * cost::WORK_DAYS / 40.0 * teacher(s, look) }
}

/// An hour of a teacher at the seat.
fn teacher(s: &State, look: &Look) -> f64 {
    let at = s.hall.town.or_else(|| look.board.towns_alive().next().map(|t| t.0));
    at.zip(look.facts.trade(crate::services::TEACHER)).map_or(0.0, |(town, who)| cost::wage(look, town, who))
}
