//! What a line would be worth to those who live along it, beside what it takes in.
//!
//! Most turnpikes of America never paid their owners, and that was soon known. Farmers, merchants and
//! landowners along the road bought the shares all the same. Where it is cheaper to cart, the corn
//! fetches more at the gate and the field is worth more, and a merchant earns more on a load until
//! others carry as cheaply. That is what is added up here, for everybody who holds ground in a town and
//! for its merchants. Which part of it is whose they know themselves.
//!
//! It is each one's own sum and not everybody's. Where corn becomes dearer at one end it becomes
//! cheaper at the other, so the farmers there have nothing to gain and put in nothing.

use crate::given::MERCHANTS_KEEP;
use base::*;
use board::{Gains, Look};
use books::{Leased, Terms};
use facts::Ware;
use land::Use;
use serde::{Deserialize, Serialize};

/// Pounds a year.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Along { pub land: ByYear<f64>, pub trade: ByYear<f64> }

/// Everything that comes off fields and beasts.
fn grown(look: &Look) -> Vec<GoodId> {
    let mut all: Vec<GoodId> = look.facts.crops.iter().flat_map(|(_, c)| &c.gives).map(|g| g.0).collect();
    for (_, h) in look.facts.herds.iter() {
        all.push(h.good);
        all.extend(h.gives.iter().chain(&h.killed).map(|g| g.0));
    }
    all.sort_unstable();
    all.dedup();
    all
}

/// What a line between two towns would bring those who hold the ground of one of them, and its
/// merchants. `gains` says what a tonne would cost less to go there.
pub fn along(look: &Look, gains: &Gains, town: TownId) -> Along {
    let [a, b] = gains.towns;
    if gains.tonne <= 0.0 || a == b || (town != a && town != b) { return Along::default(); }
    let other = if town == a { b } else { a };
    let wares = &look.board.wares;
    if town.index() >= wares.rows() || other.index() >= wares.rows() { return Along::default(); }
    let paid = |good: GoodId| {
        let ware = look.facts.ware(Ware::Good(good));
        let of = |t: TownId| { let l = &wares[(t, ware)]; l.going.or(l.slow).or(l.price).map(Price::to_f64) };
        of(town).zip(of(other))
    };
    // Tonnes that went between them in the last year, by good, and from which of the two: what it is dearer in is where it goes. One month taken twelve times is no year: by a
    // month of droves the farmers of a town would have put six thousand pounds a year into a canal.
    let both = [town.min(other), town.max(other)];
    let from = look.board.goes_between.partition_point(|g| g.towns < both);
    let goes: Vec<(GoodId, bool, ByYear<f64>)> = look.board.goes_between[from..]
        .iter()
        .take_while(|g| g.towns == both)
        .map(|g| (g.good, paid(g.good).is_none_or(|(low, high)| low <= high), g.tonnes.at_least_none().to_f64()))
        .collect();
    let does = |good: GoodId| goes.binary_search_by_key(&good, |g| g.0).ok().map(|at| goes[at]).filter(|g| g.2.is_some());
    let mut land = ByYear::NONE;
    for g in grown(look) {
        let each = look.facts.goods[g].weight_t;
        if each <= 0.0 { continue; }
        let ware = look.facts.ware(Ware::Good(g));
        let (here, there) = (&wares[(town, ware)], &wares[(other, ware)]);
        let Some((low, high)) = paid(g) else { continue };
        let gap = (high - low) / each;
        // The price moves on the smaller market by most of what is saved, and hardly on the larger.
        let (own, theirs) = (here.use_usual.to_f64(), there.use_usual.to_f64());
        if !(own + theirs).is_some() { continue; }
        let share = theirs / (own + theirs);
        let pays = (gains.was - gains.tonne).max(0.0);
        let went = does(g);
        let dearer = if let Some((_, out, _)) = went {
            if out { gains.tonne } else { -gains.tonne }
        } else if gap.abs() > pays {
            // Nothing goes yet, and would.
            (gap.abs() - pays).min(gains.tonne) * gap.signum()
        } else {
            0.0
        };
        // What is sold here in a year: in twelve usual months, and what is sent there.
        let sold = (own * each).a_year() + went.filter(|w| w.1).map_or(ByYear::NONE, |w| w.2);
        land += dearer * share * sold;
    }
    let all: ByYear<f64> = goes.iter().map(|g| g.2).sum();
    // Half of a load is the merchant's at one end, and half is the other's.
    Along { land: land.at_least_none(), trade: all * gains.tonne * look.given(&MERCHANTS_KEEP) / 2.0 }
}

/// Whose the fields and the grass of a town are, without the common: of families what is their own, of landlords what they let to the great farm, and of those who own that farm by
/// parts what is left. What a family only rents is its landlord's or the farm's. Looked up once for whoever goes through all groups.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Ground {
    town: Option<TownId>,
    /// Hectares, and those among them that are no family's own.
    all: f64,
    others: f64,
    /// Which part of the latter each landlord and each partner of the farm has.
    parts: Vec<(Party, f64)>,
}

impl Ground {
    pub fn of(look: &Look, town: TownId) -> Ground {
        let is_field = |u: &Use| matches!(u, Use::Plough | Use::Meadow | Use::Pasture | Use::Orchard);
        let fields: i64 = look.board.tracts_in(town).filter_map(|(id, _)| look.land.tracts.get(id)).flat_map(|t| &t.held).filter(|h| is_field(&h.what)).map(|h| h.m2).sum();
        let of_families: f64 = look.board.holdings.iter().filter(|h| h.town == town).map(|h| h.owned as f64).sum();
        let farm = Party::Farms(town);
        let lets = |id: DealId| { let d = look.books.deal(id); if let Terms::Lease { what: Leased::Farm { m2, .. }, .. } = d.terms { Some((d.to, m2 as f64 / 10_000.0)) } else { None } };
        let mut parts: Vec<(Party, f64)> = look.books.owes(farm).into_iter().filter_map(lets).collect();
        let is_let: f64 = parts.iter().map(|p| p.1).sum();
        // Leases are measured once a year, and may be a little ahead of the fields.
        let others = (fields as f64 / 10_000.0 - of_families).max(is_let);
        let owners = look.books.owners(farm);
        let sum: f64 = owners.iter().map(|o| o.3 as f64).sum();
        parts.extend(owners.iter().map(|o| (o.1, (others - is_let) * o.3 as f64 / sum.max(1.0))));
        for p in &mut parts { p.1 /= others.max(1e-9); }
        parts.sort_by_key(|p| p.0);
        Ground { town: Some(town), all: others + of_families, others, parts }
    }

    /// Which part of all of it is one group's, 0 to 1.
    pub fn part(&self, look: &Look, group: GroupId) -> f64 {
        if self.all <= 0.0 { return 0.0; }
        let own = look.board.holds(group).filter(|h| Some(h.town) == self.town).map_or(0.0, |h| h.owned as f64);
        let who = Party::Group(group);
        let from = self.parts.partition_point(|p| p.0 < who);
        let share: f64 = self.parts[from..].iter().take_while(|p| p.0 == who).map(|p| p.1).sum();
        ((own + self.others * share) / self.all).clamp(0.0, 1.0)
    }
}

/// The most that somebody puts into a venture for whose sake he gains so much a year beside his share:
/// so much that both together are what he asks for waiting. What it earns by itself he gets as
/// anybody does.
pub fn would_put_in(a_year: ByYear<f64>, earns: f64, asks: f64) -> f64 {
    if !a_year.is_some() { return 0.0; }
    // A share that brings nothing is lost by and by, and not in one year.
    a_year.0 / (asks - earns.max(0.0)).max(asks * 0.05)
}
