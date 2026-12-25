//! What a town of a later year keeps for everybody on the day the game opens.
//!
//! Its council has thought of building once a year for as long as anybody knew how. So it has whatever
//! the law asks for, and beside that whatever its people would give more for, year by year, than it
//! costs them: the sum of `build::think`, done once for every service at the prices of the plan.
//! Church, market hall and town hall stand from of old and are not counted here.

use crate::chores::{self, Reach};
use crate::given::*;
use crate::hall::Hall;
use crate::laws::{Book, set_since};
use crate::services::{self, SERVICES, Size, Whose};
use base::*;
use board::{Look, Market, Opening, PublicHouse, Start};

/// Houses that stand in each town, and the pipes under its streets in metres.
pub fn keeps(look: &Look, opening: &Opening) -> Vec<(Vec<PublicHouse>, Vec<(BuildId, f64)>)> {
    let none = || vec![(Vec::new(), Vec::new()); opening.towns.len()];
    if !opening.beginning.is_later() || opening.beginning.start == Start::NewLand { return none(); }
    let all = look.facts;
    let force = Book::open(look).in_force(all);
    let ages: f64 = opening.past.ages.iter().sum::<f64>().max(1e-9);
    let of_age = |from: f64, to: f64| opening.past.ages.iter().enumerate().filter(|(a, _)| (*a as f64) >= from && (*a as f64) < to).map(|a| a.1).sum::<f64>() / ages;
    let students = crate::old_universities(look, opening);
    // What a head lives on, before anybody has been paid: common work, and a part more for what others
    // own.
    let a_head = look.given(&cost::FIRST_WAGE) * look.given(&cost::YEAR_HOURS) / look.given(&HOUSEHOLD) * 2.0;
    let known = |t: TownId, build: BuildId| all.builds[build].knows.iter().all(|i| look.board.knows(t, *i));
    let since = |build: BuildId| all.builds[build].knows.iter().filter_map(|i| opening.past.ideas.get(*i).copied().flatten()).max().unwrap_or(calendar::FIRST_YEAR);
    opening
        .towns
        .iter()
        .enumerate()
        .map(|(n, town)| {
            let t = TownId::new(n);
            let mut out = (Vec::new(), Vec::new());
            if town.what != Market::Town { return out; }
            let hall = Hall::new(Party::Council(t), key_of(&town.name), t);
            let people = town.people as f64;
            let round = people + town.country_people as f64;
            let high = look.given(&HIGH_FROM);
            let reach = Reach {
                people,
                income: people * a_head,
                pupils: round * of_age(look.given(&SCHOOL_FROM), force.school_to.min(high)),
                older: round * of_age(high, force.school_to),
                students: if students.contains(&n) { look.given(&UNIVERSITY_FOR) / 1000.0 } else { 0.0 },
                // In a usual year one in fifty has nothing.
                paupers: people * look.given(&POOR_SHARE),
                // Nobody has bought anything yet.
                cars: 0.0,
                streets_m: people * look.given(&STREET_A_HEAD),
                dues: 0.0,
                seats: 0.0,
                know_why: 1.0 - look.board.effects.times(Some(t), "deaths.crowding", None).clamp(0.0, 1.0),
            };
            for s in SERVICES.iter().filter(|s| s.whose == Whose::Town && !matches!(s.size, Size::Clerks) && !services::OF_OLD.contains(&s.key)) {
                let Some(build) = all.build(s.build).filter(|b| known(t, *b)) else { continue };
                let pipes = match s.net { None => None, Some(p) => match all.build(p).filter(|p| known(t, *p)) { Some(p) => Some(p), None => continue } };
                let b = &all.builds[build];
                let enough = chores::enough(look, &hall, s, &force, &reach);
                let paid = s.paid(&force);
                if enough < b.sizes[0] || paid <= 0.0 && s.worth.is_none() { continue; }
                let most = b.sizes[1].max(b.sizes[0]);
                let many = (enough / most).ceil().max(if s.stands == board::Stands::Quarter { (enough / QUARTERS).round() } else { 1.0 }).max(1.0);
                let size = (enough / many).max(b.sizes[0]);
                if paid <= 0.0 {
                    let Some(bill) = crate::build::bill(look, t, build, size) else { continue };
                    let net = pipes.and_then(|p| crate::build::bill(look, t, p, reach.streets_m)).map_or(0.0, |b| crate::build::by_the_year(look, b.coin) + b.upkeep);
                    let a_year = many * (crate::build::by_the_year(look, bill.coin) + bill.upkeep + crate::build::crew_cost(look, t, build, size)) + net;
                    let why = if s.healthy { 1.0 + look.given(&KNOWS_WHY) * reach.know_why } else { 1.0 };
                    let worth = s.worth.map_or(0.0, |w| look.given(w)) * reach.income * why;
                    if worth <= a_year { continue; }
                }
                let from = since(build).max(if paid > 0.0 { set_since(all, s.law()) } else { calendar::FIRST_YEAR });
                for _ in 0..many as usize { out.0.push(PublicHouse { what: build, size, since: from, stands: s.stands }); }
                if let Some(p) = pipes { out.1.push((p, reach.streets_m)); }
            }
            out
        })
        .collect()
}

/// Of a service that every quarter has for itself, so many sizes of its build stand in one place.
const QUARTERS: f64 = 1.5;
