//! Where the villages of a town dig for themselves (design page 14: diggings, small pits and
//! heaps where a vein comes to the surface).
//!
//! A family that wants clay for a wall, stone for a byre or coal for the hearth goes to the
//! pit that everybody goes to. It founds nothing and hires nobody, so it is no works; but the
//! hole is there all the same, it gets larger and deeper, and whoever digs a mine beside it
//! finds that much less ore. So the pits are kept here, beside the mines.
//!
//! For each good that hands can dig, a town has one such place: the outcrop from which it is
//! cheapest to bring to market, as long as it can be got at with a spade. When that is dug too
//! deep they begin at another spot of the same outcrop, or at another bed. Who digs there, and
//! how much, each family decides for itself (`people`), and says so (`Call::Dug`).

use crate::Works;
use crate::given::*;
use crate::memory::Working;
use crate::mine::{self, Workings};
use crate::tag;
use base::*;
use board::{CommonLine, Look, Tray};
use facts::load::suits;
use land::{GroundAct, GroundDone, Refused, SiteUse};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Common {
    pub town: TownId,
    pub good: GoodId,
    pub bed: BedId,
    pub at: Spot,
    pub lode: Working,
    /// Pounds to bring a tonne to the market.
    pub cart: f64,
    pub owner: Party,
    pub site: Option<SiteId>,
    /// The villages have moved on to another place. The hole stays.
    pub left: bool,
}

impl Common {
    pub fn line(&self) -> Option<CommonLine> {
        (!self.left).then_some(CommonLine {
            town: self.town,
            bed: self.bed,
            at: self.at,
            class: self.lode.class,
            depth_m: self.lode.depth_m,
            grade: self.lode.grade,
            cart: self.cart as f32,
            owner: self.owner,
            site: self.site,
            hole_m3: self.lode.hole_m3 as f32,
            tip_m3: self.lode.tip_m3 as f32,
        })
    }
}

/// Could a family win this with what stands in its shed?
fn by_hand(look: &Look, lode: &Working) -> bool {
    let ore = look.land.beds[lode.bed].bed.ore;
    let good = look.facts.ores[ore].good;
    look.facts.find.made_by[good].iter().map(|r| &look.facts.recipes[*r]).any(|r| r.at_home && !r.forbidden && r.digs == Some(ore) && suits(r, lode.depth_m as f64, lode.grade as f64))
}

/// Spots at which a bed might come to the surface: just inside its corners, and its middle.
pub fn spots(look: &Look, bed: BedId) -> Vec<Spot> {
    let Some(lode) = look.land.beds.get(bed) else { return Vec::new() };
    let middle = lode.edge.middle();
    let inside = lode.edge.0.iter().flat_map(|c| [c.toward(middle, 0.1), c.toward(middle, 0.4)]);
    inside.chain([middle]).filter(|s| lode.edge.holds(*s)).collect()
}

/// Whoever holds most of the ground at a spot, and is paid for what is dug from under it.
pub fn owner(look: &Look, at: Spot) -> Party {
    let Some(tract) = look.land.tract_at(at).and_then(|t| look.land.tracts.get(t)) else { return Party::Nobody };
    tract.held.iter().filter(|h| h.holder != Party::Nobody).max_by_key(|h| (h.m2, std::cmp::Reverse(h.holder))).map_or(Party::Nobody, |h| h.holder)
}

impl Works {
    /// The best place for a good in the country of a town: by what the cart costs and by how
    /// far down it has got, among all outcrops that a spade is enough for. `market_of` says
    /// where a spot sells.
    pub(crate) fn best_common(look: &Look, dug: &Workings, good: GoodId, town: TownId, beds: &[(BedId, Vec<Spot>)], cart: &dyn Fn(Spot) -> Option<f64>) -> Option<Common> {
        let one = beds
            .iter()
            .filter(|(bed, _)| look.facts.ores[look.land.beds[*bed].bed.ore].good == good)
            .flat_map(|(bed, spots)| spots.iter().map(move |s| (*bed, *s)))
            .filter_map(|(bed, at)| {
                let cart = cart(at)?;
                let lode = mine::next_ore(look, bed, at, dug.near(look, bed, at)).filter(|l| by_hand(look, l))?;
                Some((cart, bed, at, Working { open: true, ..lode }))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0).then(a.2.cmp(&b.2)))?;
        let (cart, bed, at, lode) = one;
        Some(Common { town, good, bed, at, lode, cart, owner: owner(look, at), site: None, left: false })
    }

    /// Goes over the places of one town: what has been dug too deep is left, and what is
    /// lacking is looked for.
    fn places_of(&mut self, town: TownId, beds: &[(BedId, Vec<Spot>)], look: &Look) {
        let dug = std::mem::take(&mut self.dug);
        let cart = |at: Spot| {
            let tract = look.land.tract_at(at)?;
            (look.board.tracts.get(tract)?.market? == town).then(|| mine::cart(look, at, town))
        };
        let mut goods: Vec<GoodId> = beds.iter().map(|b| look.facts.ores[look.land.beds[b.0].bed.ore].good).collect();
        goods.sort_unstable();
        goods.dedup();
        for good in goods {
            let now = self.commons.iter().position(|c| c.town == town && c.good == good && !c.left);
            if let Some(n) = now {
                let c = &mut self.commons[n];
                let next = mine::next_ore(look, c.bed, c.at, dug.near(look, c.bed, c.at)).filter(|l| by_hand(look, l));
                if let Some(next) = next.filter(|_| cart(c.at).is_some()) {
                    c.lode = Working { dug_t: c.lode.dug_t, hole_m3: c.lode.hole_m3, tip_m3: c.lode.tip_m3, open: true, ..next };
                    c.cart = cart(c.at).unwrap_or(c.cart);
                    c.owner = owner(look, c.at);
                    continue;
                }
                c.left = true;
            }
            if let Some(new) = Works::best_common(look, &dug, good, town, beds, &cart) {
                // They come back to a hole they had left, if that is where the ore is.
                match self.commons.iter_mut().find(|c| c.town == town && c.bed == new.bed && c.at == new.at) {
                    Some(c) => {
                        c.left = false;
                        c.lode = Working { dug_t: c.lode.dug_t, hole_m3: c.lode.hole_m3, tip_m3: c.lode.tip_m3, ..new.lode };
                    }
                    None => self.commons.push(new),
                }
            }
        }
        // Where nobody ever dug there is nothing to remember.
        self.commons.retain(|c| !c.left || c.lode.dug_t > 0.0);
        self.dug = dug;
    }

    /// Four times a year each town, on a day of its own, sees where its people dig; and once a
    /// year a hole that has become large is fenced, or its fence moved.
    pub(crate) fn fence_commons(&mut self, look: &Look, tray: &mut Tray) {
        let due: Vec<TownId> = look.board.towns_alive().filter(|(_, t)| look.turn(t.key, 91, "where the villages dig")).map(|t| t.0).collect();
        for town in due {
            let beds = found_beds(look, town);
            self.places_of(town, &beds, look);
        }
        for (n, c) in self.commons.iter().enumerate() {
            let key = look.land.beds[c.bed].bed.key.and(c.at.x as i64 as u64).and(c.at.y as i64 as u64);
            if c.lode.hole_m3 < look.given(&FENCED_FROM) || !look.turn(key, 365, "a fence round the pits") { continue; }
            let wants = mine::takes_m2(&c.lode, look);
            let who = (Party::Nobody, tag::of(tag::COMMON, n));
            match c.site.and_then(|s| Some((s, look.land.sites.get(s).filter(|x| x.gone.is_none())?))) {
                Some((site, s)) => {
                    let has = s.edge.area_m2().max(1.0);
                    if wants > has * 1.1 { tray.ground(who.0, who.1, GroundAct::Grow { site, edge: mine::swollen(&s.edge, maths::sqrt((wants / has).min(1.5))) }); }
                }
                None => {
                    let wide = maths::sqrt(wants / maths::PI);
                    // Seven corners, one a little farther out than the next: nobody dug it round.
                    let luck = look.chance.who(key).why("the edge of the pits");
                    let edge = Ring((0..7).map(|k| c.at.step(maths::TAU * k as f64 / 7.0, wide * luck.nth(k).between(0.85, 1.25))).collect());
                    let level_m = look.land.height(c.at);
                    tray.ground(who.0, who.1, GroundAct::Take { holder: c.owner, what: SiteUse::Pit, gate: edge.0[0], edge, level_m, town: Some(c.town) });
                }
            }
        }
    }

    /// The ground book has answered about the fence of a pit.
    pub(crate) fn fenced(&mut self, n: usize, what: &Result<GroundDone, Refused>) {
        if let (Some(c), Ok(GroundDone::Site(site))) = (self.commons.get_mut(n), what) { c.site = Some(*site); }
    }

    /// A family has dug there today.
    pub(crate) fn dug_by_hand(&mut self, town: TownId, bed: BedId, tonnes: f64, barren_t: f64, look: &Look) {
        let Some(c) = self.commons.iter_mut().find(|c| c.town == town && c.bed == bed && !c.left) else { return };
        mine::brought_up(&mut c.lode, tonnes, barren_t, look);
    }
}

/// Every bed near a town that somebody has found and that still holds something, with the spots
/// at which it might be got at.
fn found_beds(look: &Look, town: TownId) -> Vec<(BedId, Vec<Spot>)> {
    let Some(here) = look.board.towns.get(town) else { return Vec::new() };
    // As if its land were round, and twice as wide: nothing beyond that sells here.
    let far_m = 2.0 * maths::sqrt(here.area_km2.max(1.0) as f64 / maths::PI) * 1000.0;
    let known = |id: BedId| look.board.has_heard_of_bed(town, board::LivesOn::Land, id);
    let near = |l: &land::Lode| {
        let middle = l.edge.middle();
        let round = l.edge.0.iter().map(|c| c.far(middle)).fold(0.0, f64::max);
        middle.far(here.middle) - round <= far_m
    };
    look.land.beds.iter().filter(|(id, l)| known(*id) && l.bed.shows && l.left.iter().any(|a| a.to_f64() > 1.0) && near(l)).map(|(id, _)| (id, spots(look, id))).collect()
}
