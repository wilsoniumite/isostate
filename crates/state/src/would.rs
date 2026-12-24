//! Who would have paid and who would have got, had another answer been in force last year
//! (design page 12, "Who pays and who gets").
//!
//! It is a small view on purpose, and the same that the groups themselves would take: last
//! year's people and last year's pay, with one law changed and nobody doing anything about
//! it. What one pays another gets, so the sums over all people come to nought, but for laws
//! that change how much is worked.
//!
//! A law through which no coin passes (who may learn a trade, whether an old house may be
//! pulled down) shows noughts. It changes much, and nobody could have said how much.

use crate::{State, given::*, laws::InForce, services::KINDS, sums, sums::Kind};
use base::*;
use board::{LivesOn, Look};

/// Each law once a month, on a day of its own: all its answers.
pub(crate) fn today(s: &mut State, look: &Look) {
    if s.sums.heads() <= 0.0 { return; }
    for (id, law) in look.facts.laws.iter() {
        if !look.turn(law.key, sums::MONTH, "who would gain") { continue; }
        let would: Vec<[f32; KINDS]> = (0..law.answers.len()).map(|a| reckon(s, look, id, a)).collect();
        s.book.lines[id].would = would;
    }
}

/// Which part of public money each kind of living pays, under these taxes.
fn bears(s: &State, force: &InForce) -> [f64; KINDS] {
    let laid = sums::laid(&s.sums, force, &s.wide);
    // What firms pay is taken from those who own them: whoever was paid a share last year, and
    // before anybody was, those who live on what they own.
    let shares: f64 = s.sums.kinds.iter().map(|k| k.shares).sum();
    let owns = |k: &Kind| if shares > 0.0 { k.shares } else { k.rents };
    let owned: f64 = s.sums.kinds.iter().map(owns).sum::<f64>().max(1e-9);
    let all: f64 = laid.iter().map(|l| l.0 * l.1).sum();
    if all <= 0.0 { return [0.0; KINDS]; }
    s.sums.kinds.each_ref().map(|k| {
        let rent = k.rents * s.wide.ground * (1.0 - force.rent_to_all.clamp(0.0, 1.0));
        (k.taxed_wages * force.tax_pay + rent * force.tax_rent + k.bought * force.tax_sales + laid[3].0 * force.tax_works * owns(k) / owned) / all
    })
}

fn reckon(s: &State, look: &Look, law: LawId, answer: usize) -> [f32; KINDS] {
    let then = s.book.if_were(look.facts, Some((law, answer)));
    // What this question is about: whatever any of its answers sets.
    let about = |what: &str| look.facts.laws[law].answers.iter().flat_map(|a| &a.effects).any(|e| e.what == what);
    let bears = bears(s, &then);
    let mut pays = [0.0f64; KINDS];
    // Someone gets it, and everybody bears it as the taxes of the day fall.
    let mut give = |gets: [f64; KINDS]| {
        let sum: f64 = gets.iter().sum();
        for i in 0..KINDS { pays[i] += gets[i] - sum * bears[i]; }
    };
    let kinds = &s.sums.kinds;
    if about("law.pension") && then.pension_age > 0.0 {
        give(kinds.each_ref().map(|k| k.older(then.pension_age) * then.pension * s.wide.labourer));
    }
    if about("law.care_paid") { give(kinds.each_ref().map(|k| k.care * then.care_paid.clamp(0.0, 1.0))); }
    if about("law.relief") {
        give(kinds.each_ref().map(|k| match then.relief_to {
            // Made up not to the whole of a bare living, but to a share of it.
            1 => (k.short - k.hungry * (1.0 - then.relief) * s.wide.bare).max(0.0),
            2 => k.hungry * then.relief * s.wide.bare * look.given(&ENTERS),
            3 => k.heads * then.relief * s.wide.bare,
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
    }
    if about("law.tax.sales") {
        // The same money, raised in this way.
        let need = crate::treasury::needs(s, look, &then);
        for i in 0..KINDS { pays[i] -= need * bears[i]; }
    }
    if about("law.day_hours") || about("law.free_days") {
        // Last year's pay was for the year of the law in force. Each answer is held against a
        // year without any law, at what an hour of that pay comes to.
        let custom = custom(look);
        let hours = |f: &InForce| cost::under_law(custom, f.day_hours, Some(f.free_days)).all();
        let paid_for = hours(&s.book.in_force(look.facts)).max(1e-9);
        let lost = (custom.all() - hours(&then)) / paid_for;
        for i in 0..KINDS { pays[i] -= kinds[i].wages * lost; }
    }
    if about("law.work_from_age") {
        // Children younger than about seven earn nothing anywhere.
        const EARN_FROM: f64 = 7.0;
        let years = (then.work_from.min(15.0) - EARN_FROM).max(0.0);
        for i in [LivesOn::Land as usize, LivesOn::Shopwork as usize] {
            pays[i] -= kinds[i].children * years / 15.0 * look.given(&CHILD_EARNS) * s.wide.labourer;
        }
    }
    std::array::from_fn(|i| if kinds[i].heads > 0.0 { (pays[i] / kinds[i].heads) as f32 } else { 0.0 })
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
