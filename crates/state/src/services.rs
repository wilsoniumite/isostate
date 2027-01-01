//! What a town and a government keep for everybody, in one list. Public buildings, and the
//! few trades and goods that only they ask for, are named here and nowhere else.
//!
//! One more kind of public building is one more line: what is built, how much of it a
//! thousand people use, and what they would give for it. How many hands it takes and what
//! it uses up follows from its entry in the facts, and from the recipes whose plant it is.

use crate::{chores::Reach, given::*, laws::InForce};
use base::*;
use board::{Look, Stands};
use facts::{Catalogue, Task};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Whose { Town, Seat }

/// How much of it is wanted.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Size {
    /// So many rooms (beds, seats, stalls) for a thousand of those the hall plans for, or so
    /// much of size 1 where a build has no rooms.
    Heads(&'static Given),
    /// So much of size 1 for a kilometre of streets.
    Streets(&'static Given),
    /// Places for so large a part of the cars that people of the town own, a hundred to size 1.
    Cars(&'static Given),
    /// A desk for each clerk in service.
    Clerks,
    /// By law: a desk for each child under [`HIGH_FROM`] and for each from there on, and a bed for
    /// each pauper.
    Pupils,
    Older,
    Paupers,
    /// A place for each student, who pays for what the law leaves him to pay.
    Students,
}

pub(crate) struct Service {
    /// Its words stand under `state.service.`.
    pub key: &'static str,
    pub build: &'static str,
    /// Pipes along the streets that it needs beside the works.
    pub net: Option<&'static str>,
    pub whose: Whose,
    pub size: Size,
    pub worth: Option<&'static Given>,
    /// Keeps people from falling ill, so it is worth more once they know that.
    pub healthy: bool,
    /// Whoever serves there beside the crew of the house, where no recipe says it: a trade,
    /// and hours a year for each room.
    pub staff: Option<(&'static str, &'static Given)>,
    /// What it buys beside, for each hour of those: a good, and how much of it.
    pub buys: Option<(&'static str, &'static Given)>,
    /// Where a town puts it that has room to choose.
    pub stands: Stands,
}

const fn plain(key: &'static str, build: &'static str, size: Size, worth: &'static Given) -> Service {
    Service { key, build, net: None, whose: Whose::Town, size, worth: Some(worth), healthy: false, staff: None, buys: None, stands: Stands::Middle }
}

const fn at(stands: Stands, s: Service) -> Service { Service { stands, ..s } }

pub(crate) static SERVICES: [Service; 16] = [
    // What the law asks for comes first. Where the law asks for nothing, nothing is wanted.
    Service { key: "school", build: "school", net: None, whose: Whose::Town, size: Size::Pupils, worth: None, healthy: false, staff: None, buys: None, stands: Stands::Quarter },
    Service { key: "high_school", build: "high_school", net: None, whose: Whose::Town, size: Size::Older, worth: None, healthy: false, staff: None, buys: None, stands: Stands::Quarter },
    Service { key: "workhouse", build: "workhouse", net: None, whose: Whose::Town, size: Size::Paupers, worth: None, healthy: false, staff: None, buys: None, stands: Stands::Edge },
    Service {
        key: "university",
        build: "university",
        net: None,
        whose: Whose::Town,
        size: Size::Students,
        worth: Some(&WORTH_STUDY),
        healthy: false,
        staff: None,
        buys: None,
        stands: Stands::Edge,
    },
    Service { key: "water", build: "water_works", net: Some("water_main_metre"), healthy: true, stands: Stands::Water, ..plain("", "", Size::Heads(&WATER_SIZE), &WORTH_WATER) },
    Service { key: "drains", build: "sewage_works", net: Some("sewer_metre"), healthy: true, stands: Stands::Water, ..plain("", "", Size::Heads(&DRAINS_SIZE), &WORTH_DRAINS) },
    at(Stands::Edge, plain("hospital", "hospital", Size::Heads(&BEDS), &WORTH_BEDS)),
    at(Stands::Quarter, plain("care_home", "care_home", Size::Heads(&CARE_BEDS), &WORTH_CARE)),
    plain("market", "market_hall", Size::Heads(&STALLS), &WORTH_MARKET),
    plain("lamps", "lamp_posts", Size::Streets(&LAMPS_KM), &WORTH_LAMPS),
    plain(HALL, "town_hall", Size::Clerks, &WORTH_HALL),
    // The parson has been to school longer than anybody else in the place, and mostly teaches there too.
    Service { staff: Some((TEACHER, &PARSON_A_SEAT)), ..plain("church", "church", Size::Heads(&SEATS_IN_CHURCH), &WORTH_CHURCH) },
    at(Stands::Edge, plain("park", "park", Size::Heads(&PARK_HA), &WORTH_PARK)),
    plain("library", "library", Size::Heads(&READERS), &WORTH_LIBRARY),
    // What a place to stand is worth goes by the cars and not by what everybody lives on ([`Service::is_worth`]).
    Service { key: "parking", build: "car_park", net: None, whose: Whose::Town, size: Size::Cars(&STAND_IN_TOWN), worth: Some(&WORTH_PARKING), healthy: false, staff: None, buys: None, stands: Stands::Middle },
    Service {
        key: "court",
        build: "court",
        net: None,
        whose: Whose::Seat,
        size: Size::Heads(&SEATS_IN_COURT),
        worth: Some(&WORTH_COURT),
        healthy: false,
        staff: Some(("manager", &JUDGING_A_SEAT)),
        buys: Some((crate::deeds::LAW, &COUNSEL)),
        stands: Stands::Middle,
    },
];

/// What stood in every old town on the first day, and what beside it at the seat. The larger ones have a house for their council as well (`State::open`).
pub(crate) const OF_OLD: [&str; 2] = ["church", "market"];
pub(crate) const OF_OLD_AT_SEAT: [&str; 2] = ["court", HALL];
/// The house in which clerks have their desks.
pub(crate) const HALL: &str = "hall";

/// Who teaches, where no recipe says it.
pub(crate) const TEACHER: &str = "teacher";
/// The want for a room is met by a lease and not by a good.
pub(crate) const ROOM: &str = "room";
/// What a street lamp gives, whatever burns in it.
pub(crate) const LIGHT: &str = "light";
pub(crate) const CARE: &str = "care";
/// What the menders sell (`building`).
pub(crate) const REPAIR: &str = "repair";
/// What coin is made of (design page 11).
pub(crate) const SILVER: &str = "silver";

impl Service {
    /// Pounds a year that all of it would be worth to those a hall serves, before they know what it does
    /// for their health.
    pub fn is_worth(&self, look: &Look, town: TownId, reach: &Reach) -> f64 {
        let Some(worth) = self.worth else { return 0.0 };
        match self.size {
            Size::Cars(_) => look.given(worth) * reach.cars * usual(look.facts, Task::Hauling).map_or(0.0, |t| cost::wage(look, town, t)),
            _ => look.given(worth) * reach.income,
        }
    }
    /// The law that asks for it, where one does.
    pub fn law(&self) -> &'static str {
        match self.size {
            Size::Pupils | Size::Older => "law.school_paid",
            Size::Students => "law.university_paid",
            Size::Paupers => "law.relief.to",
            _ => "",
        }
    }
    /// Water, drains and schools: what the government lends to a town for.
    pub fn is_for_health_or_school(&self) -> bool { self.healthy || matches!(self.size, Size::Pupils | Size::Older | Size::Students) }
    pub fn find(key: &str) -> Option<usize> { SERVICES.iter().position(|s| s.key == key) }
    pub fn of_build(all: &Catalogue, build: BuildId) -> Option<usize> {
        let name = &all.builds.get(build)?.name;
        SERVICES.iter().position(|s| s.build == name)
    }
    /// What share of it the law of the day has everybody pay for. Desks are only counted for
    /// the children whose place is paid by all, so those are paid for whole.
    pub fn paid(&self, force: &InForce) -> f64 {
        let yes = match self.size {
            Size::Pupils | Size::Older => return if force.school_paid > 0.0 && force.school_to > 0.0 { 1.0 } else { 0.0 },
            Size::Students => return force.university_paid.clamp(0.0, 1.0),
            Size::Paupers => force.relief_to == 2,
            _ => false,
        };
        if yes { 1.0 } else { 0.0 }
    }
}

/// The trade that does a task where nobody says who.
pub(crate) fn usual(all: &Catalogue, task: Task) -> Option<TradeId> {
    all.trades.iter().find(|(_, t)| t.usual_for.contains(&task)).map(|(id, _)| id)
}

/// Kinds of living, in the order of `LivesOn`.
pub(crate) const KINDS: usize = board::LIVINGS.len();
