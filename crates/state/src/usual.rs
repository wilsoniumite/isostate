//! Who is paid by all in a usual year of the old country: for the plan of its first day
//! ([`board::TownYear`]). The same numbers by which the halls later write their lists.

use crate::given::*;
use crate::services::{self, SERVICES, Size};
use base::*;
use board::{Look, Market, Opening, Sold, Start, Takes};
use facts::{Grows, Task};

/// What the mint gives for a measure of silver, today and always and to anybody ([`board::Board::mints`]).
pub fn mints(givens: &Givens, facts: &facts::Catalogue) -> Option<(GoodId, Price)> { facts.good(crate::services::SILVER).map(|g| (g, crate::treasury::mint_pays(givens, facts, g))) }

/// Hours a year of clerks, watchmen, clergy, professors and whoever minds a hall, in each town; and what is sold there for those of them that serve a want.
pub fn usual(look: &Look, opening: &Opening) -> (Vec<Takes>, Vec<Vec<Sold>>) {
    let all = look.facts;
    let year = cost::usual_day(look.givens, look.board) * cost::WORK_DAYS;
    let seat = crate::seat_of(opening);
    let schools = crate::old_universities(look, opening);
    let whole: f64 = opening.towns.iter().map(|t| (t.people + t.country_people) as f64).sum();
    opening
        .towns
        .iter()
        .enumerate()
        .map(|(n, first)| {
            let mut out = Takes::default();
            let mut goods: Vec<(GoodId, ByYear<f64>)> = Vec::new();
            let mut sold: Vec<Sold> = Vec::new();
            let mut put = |trade: Option<TradeId>, hours: f64| {
                let Some(trade) = trade.filter(|_| hours > 0.0) else { return };
                match out.hours.iter_mut().find(|h| h.0 == trade) {
                    Some(h) => h.1 += ByYear::of(hours),
                    None => out.hours.push((trade, ByYear::of(hours))),
                }
            };
            if opening.beginning.start == Start::NewLand || first.what != Market::Town { return (out, sold); }
            let people = first.people as f64;
            put(services::usual(all, Task::Clerking), look.given(&CLERKS) * people / 1000.0 * year);
            put(services::usual(all, Task::BeingThere), look.given(&CONSTABLES) * people / 1000.0 * year);
            let house = |build: BuildId, size: f64, put: &mut dyn FnMut(Option<TradeId>, f64)| {
                let b = &all.builds[build];
                for h in &b.crew { put(Some(h.trade), h.hours * Grows::Skin.at(size)); }
                if let Some((trade, each)) = SERVICES.iter().find(|s| all.build(s.build) == Some(build)).and_then(|s| s.staff) { put(all.trade(trade), look.given(each) * b.rooms.max(1.0) * size); }
            };
            for k in first.kept.iter().filter(|k| services::Service::of_build(all, k.what).is_some()) {
                let b = &all.builds[k.what];
                house(k.what, (k.edge.area_m2() / (b.floor_m2 + b.yard_m2).max(1.0)).clamp(b.sizes[0], b.sizes[1].max(b.sizes[0])), &mut put);
            }
            // What is done in those of a later year: lessons, water, a doctor's rounds. Whoever minds them is counted with their yards above.
            for p in first.public.iter().filter(|p| services::Service::of_build(all, p.what).is_some()) {
                let Some((id, run)) = crate::chores::way_known(look, TownId::new(n), p.what).and_then(|r| Some((r, crate::chores::one_run(look, TownId::new(n), r)?))) else { continue };
                let runs = all.recipes[id].runs_a_year * p.size * look.given(&USUALLY_FULL);
                for (t, h) in &run.hands { put(Some(*t), h * runs); }
                for (g, a) in &run.takes { goods.push((*g, ByYear::of(a * runs))); }
                let (good, makes) = all.recipes[id].makes[0];
                if crate::chores::is_sold(all, good) { sold.push(Sold { good, much: ByYear::of(makes * runs), each: run.each }); }
            }
            let of_size = |key: &str, rooms: f64, put: &mut dyn FnMut(Option<TradeId>, f64)| {
                let Some(build) = SERVICES.iter().find(|s| s.key == key).and_then(|s| all.build(s.build)) else { return };
                let b = &all.builds[build];
                house(build, (rooms / b.rooms.max(1.0)).clamp(b.sizes[0], b.sizes[1].max(b.sizes[0])), put);
            };
            if schools.contains(&n) && !opening.beginning.is_later() { of_size("university", look.given(&UNIVERSITY_FOR) / 1000.0, &mut put); }
            if seat == Some(n) {
                // The court, and the clerks who write down the taxes.
                if let Some(Size::Heads(seats)) = SERVICES.iter().find(|s| s.key == "court").map(|s| s.size) { of_size("court", look.given(seats) * whole / 1000.0, &mut put); }
                let dues = crate::chores::dues(look, whole, &crate::laws::Book::open(look).in_force(all));
                put(services::usual(all, Task::Clerking), dues * look.given(&HOURS_A_DUE));
            }
            out.goods.extend(goods);
            (out, sold)
        })
        .unzip()
}
