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
use facts::Ware;

/// Pounds a year.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Along { pub land: f64, pub trade: f64 }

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
    // Tonnes a year that go between them now, each way.
    let goes = |good: Option<GoodId>, from: TownId, to: TownId| -> f64 {
        let these = look.board.flows.iter().filter(|f| f.from == from && f.to == to && good.is_none_or(|g| f.good == g));
        these.map(|f| f.a_month.to_f64() * look.facts.goods[f.good].weight_t.max(0.0) * 12.0).sum()
    };
    let mut land = 0.0;
    for g in grown(look) {
        let each = look.facts.goods[g].weight_t;
        if each <= 0.0 { continue; }
        let ware = look.facts.ware(Ware::Good(g));
        let (here, there) = (&wares[(town, ware)], &wares[(other, ware)]);
        let (Some(low), Some(high)) = (here.slow.or(here.price), there.slow.or(there.price)) else { continue };
        let gap = (high.to_f64() - low.to_f64()) / each;
        // The price moves on the smaller market by most of what is saved, and hardly on the larger.
        let (own, theirs) = (here.used.to_f64(), there.used.to_f64());
        if own + theirs <= 0.0 { continue; }
        let share = theirs / (own + theirs);
        let pays = (gains.was - gains.tonne).max(0.0);
        let dearer = if goes(Some(g), town, other) > 0.0 {
            gains.tonne
        } else if goes(Some(g), other, town) > 0.0 {
            -gains.tonne
        } else if gap.abs() > pays {
            // Nothing goes yet, and would.
            (gap.abs() - pays).min(gains.tonne) * gap.signum()
        } else {
            0.0
        };
        land += dearer * share * here.sold.to_f64() * each * 12.0;
    }
    let all = goes(None, town, other) + goes(None, other, town);
    // Half of a load is the merchant's at one end, and half is the other's.
    Along { land: land.max(0.0), trade: all * gains.tonne * look.given(&MERCHANTS_KEEP) / 2.0 }
}

/// The most that somebody puts into a venture for whose sake he gains so much a year beside his share:
/// so much that both together are what he asks for waiting. What it earns by itself he gets as
/// anybody does.
pub fn would_put_in(a_year: f64, earns: f64, asks: f64) -> f64 {
    if a_year <= 0.0 { return 0.0; }
    // A share that brings nothing is lost by and by, and not in one year.
    a_year / (asks - earns.max(0.0)).max(asks * 0.05)
}
