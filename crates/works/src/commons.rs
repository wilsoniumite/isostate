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
use board::{Call, CommonLine, Done, Look, Tray};
use land::{GroundAct, GroundDone, Refused, SiteUse, Use};
use rayon::prelude::*;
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
    /// Tonnes that had come out of it at each of the last quarterly looks, a year of them and the oldest first, since they last began to dig there.
    pub looks: Vec<f64>,
}

impl Common {
    /// Its yard is no more. Where nobody digs any longer that is because the hole was filled, with rubbish or by whoever levelled the ground to build on it, and a full hole wants no other fence. What was dug there is gone all the same. Where they
    /// still dig the hole is as large as it was.
    fn has_no_fence(&mut self) {
        self.site = None;
        if self.left { (self.lode.hole_m3, self.lode.tip_m3) = (0.0, 0.0); }
    }
    /// A quarter has gone by in which they dug here.
    fn looked_at(&mut self) {
        if self.looks.len() > 4 { self.looks.remove(0); }
        self.looks.push(self.lode.dug_t);
    }
    /// Tonnes that came out of it in the last year. None before they have dug there for one.
    fn a_year(&self) -> Option<f64> { (self.looks.len() > 4).then(|| self.looks[4] - self.looks[0]) }
    fn is_left(&mut self) {
        self.left = true;
        self.looks.clear();
    }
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

/// Hours for a tonne of it by the hands of a family, with what stands in its shed. None where that will not do.
fn by_hand(look: &Look, lode: &Working) -> Option<f64> {
    let ore = look.land.beds[lode.bed].bed.ore;
    let good = look.facts.ores[ore].good;
    let ways = look.facts.find.made_by[good].iter().map(|r| &look.facts.recipes[*r]).filter(|r| r.at_home && !r.forbidden && r.digs == Some(ore) && lode.is_won_by(r, look));
    ways.map(|r| r.hours.iter().map(|h| h.hours).sum::<f64>() / (r.makes[0].1 * mine::tonnes(look, good)).max(1e-12)).min_by(f64::total_cmp)
}

/// What an hour of digging costs in a town.
fn an_hour(look: &Look, town: TownId) -> f64 { look.facts.trades.iter().find(|(_, t)| t.usual_for.contains(&facts::Task::Hauling)).map_or(0.0, |t| cost::wage(look, town, t.0)) }

/// Spots at which a bed might come to the surface: just inside its corners, and its middle.
pub fn spots(look: &Look, bed: BedId) -> Vec<Spot> {
    let Some(lode) = look.land.beds.get(bed) else { return Vec::new() };
    let middle = lode.edge.middle();
    // One walks round a heap, and it is the same from every side.
    if lode.heap.is_some() { return vec![middle]; }
    let inside = lode.edge.0.iter().flat_map(|c| [c.toward(middle, 0.1), c.toward(middle, 0.4)]);
    // Nobody digs on the bed of a river or a lake.
    inside.chain([middle]).filter(|s| lode.edge.holds(*s) && look.land.wet(*s).is_none_or(|w| w == land::Wet::Dry)).collect()
}

/// Whose what is dug there is: whoever owns the heap, or holds the ground over the bed.
fn whose(look: &Look, bed: BedId, at: Spot) -> Party { look.last_of(look.land.beds.get(bed).and_then(|l| look.land.heaps.get(l.heap?)).map_or_else(|| owner(look, at), |h| h.owner)) }

/// Whoever holds most of the ground at a spot, and is paid for what is dug from under it. That is no works: it holds its yard and no land, and a pit owes nothing to itself or to the next one. Where the land is nobody's nobody is paid.
pub fn owner(look: &Look, at: Spot) -> Party {
    let Some(tract) = look.land.tract_at(at).and_then(|t| look.land.tracts.get(t)) else { return Party::Nobody };
    tract.held.iter().filter(|h| !matches!(h.holder, Party::Nobody | Party::Works(_))).max_by_key(|h| (h.m2, std::cmp::Reverse(h.holder))).map_or(Party::Nobody, |h| h.holder)
}

/// Pounds a year for a square metre at a spot: what the town asks in its middle, less and less towards its edge, and beyond that what its edge costs.
fn rent_at(look: &Look, town: TownId, at: Spot) -> f64 {
    let Some(t) = look.board.towns.get(town) else { return 0.0 };
    let [middle, edge] = t.ground.map(|p| p.to_f64().0.max(1.0e-9));
    let far = t.middle.far(at) / maths::sqrt(t.built_m2.max(1) as f64 / maths::PI);
    if middle <= edge { edge } else { middle * maths::pow(edge / middle, far.min(1.0)) }
}

/// Pounds that a tonne costs in ground where one begins to dig: a hole takes the more of it the shallower it is, and nobody can build there afterwards.
fn ground_for_a_tonne(look: &Look, town: TownId, at: Spot, lode: &Working) -> f64 {
    let solid = look.facts.ores[look.land.beds[lode.bed].bed.ore].density.max(1.0);
    let m2 = 3.0 / (lode.depth_m as f64).max(look.given(&LEAST_DEEP)) / solid;
    m2 * rent_at(look, town, at) / look.given(&cost::WAITING).max(0.01)
}

/// Which of the pits are whose, by their places in the list. A town has some eighty that it digs in and thousands that it has left, and asks for its own only.
struct Pits(Vec<Vec<usize>>);

impl Pits {
    fn of(all: &[Common], towns: usize) -> Pits {
        let mut by_town = vec![Vec::new(); towns];
        for (n, c) in all.iter().enumerate() { if let Some(list) = by_town.get_mut(c.town.index()) { list.push(n); } }
        Pits(by_town)
    }
}

impl Works {
    /// The best place for a good in the country of a town: by what the cart costs, by the hours for a tonne
    /// and by how far down it has got, among all outcrops that a spade is enough for. `market_of` says
    /// where a spot sells.
    pub(crate) fn best_common(look: &Look, dug: &Workings, good: GoodId, town: TownId, beds: &[(BedId, Vec<Spot>)], cart: &(dyn Fn(Spot) -> Option<f64> + Sync)) -> Option<Common> {
        Works::best_and_its_sum(look, dug, good, town, beds, cart).map(|b| b.1)
    }

    /// The same, with pounds for a tonne from there.
    fn best_and_its_sum(look: &Look, dug: &Workings, good: GoodId, town: TownId, beds: &[(BedId, Vec<Spot>)], cart: &(dyn Fn(Spot) -> Option<f64> + Sync)) -> Option<(f64, Common)> {
        let an_hour = an_hour(look, town);
        let of_it: Vec<(BedId, Spot)> = beds.iter().filter(|(bed, _)| look.facts.ores[look.land.beds[*bed].bed.ore].good == good).flat_map(|(bed, spots)| spots.iter().map(move |s| (*bed, *s))).collect();
        // Thousands of outcrops and heaps, once a month for each town: on that day all others waited for this one search.
        let each: Vec<_> = of_it
            .into_par_iter()
            .with_min_len(8)
            .filter_map(|(bed, at)| {
                let cart = cart(at)?;
                let lode = mine::next_ore(look, bed, at, dug.near(look, bed, at))?;
                // A bed in the hills and a heap behind the town are held against each other by one sum: the cart, the hours, and the ground that the hole takes. Nobody loses any by carting off a heap.
                let dig = by_hand(look, &lode)? * an_hour;
                let ground = if look.land.beds[bed].heap.is_some() { 0.0 } else { ground_for_a_tonne(look, town, at, &lode) };
                Some((cart + dig + ground, cart, bed, at, Working { open: true, ..lode }))
            })
            .collect();
        let one = each
            .into_iter()
            .min_by(|a, b| a.0.total_cmp(&b.0).then(a.3.cmp(&b.3)))?;
        let (sum, cart, bed, at, lode) = one;
        Some((sum, Common { town, good, bed, at, lode, cart, owner: whose(look, bed, at), site: None, left: false, looks: Vec::new() }))
    }

    /// Would the villages do better to leave a pit of theirs to those who want to build, and dig at the best other place? What its whole yard would bring in rent is shared among the tonnes that come out of it in a year.
    fn ground_is_too_dear(look: &Look, c: &Common, cart: &dyn Fn(Spot) -> Option<f64>, best: impl Fn() -> Option<(f64, Common)>) -> bool {
        let Some(yard) = c.site.and_then(|s| look.land.sites.get(s)).filter(|s| s.gone.is_none()) else { return false };
        // Of this year, and not of all those since the hole was begun: most of it was dug before there was a fence, or before the first day.
        let Some(a_year) = c.a_year() else { return false };
        let ground = yard.edge.area_m2() * rent_at(look, c.town, c.at) / a_year.max(1.0);
        let Some(rest) = cart(c.at).zip(by_hand(look, &c.lode)).map(|(cart, hours)| cart + hours * an_hour(look, c.town)) else { return false };
        if ground < (ground + rest) * look.given(&GROUND_TELLS) { return false; }
        best().is_some_and(|(sum, b)| (b.bed, b.at) != (c.bed, c.at) && sum < ground + rest)
    }

    /// Goes over the places of one town: what has been dug too deep is left, and what is
    /// lacking is looked for.
    fn places_of(&mut self, town: TownId, pits: &mut Pits, beds: &[(BedId, Vec<Spot>)], only_heaps: bool, look: &Look) {
        let dug = std::mem::take(&mut self.dug);
        let cart = |at: Spot| {
            let tract = look.land.tract_at(at)?;
            (look.board.tracts.get(tract)?.market? == town).then(|| mine::cart(look, at, town))
        };
        // What can be had near by, and what is dug today: where the last heap of a thing is picked clean there is none left to look at, and the place has to be left all the same. As long as only the first were gone over the
        // village went on digging there, and when the number of the heap was given to another it dug in that one, wherever it lay.
        let digs = pits.0[town.index()].iter().map(|n| &self.commons[*n]).filter(|c| !c.left).map(|c| c.good);
        let mut goods: Vec<GoodId> = beds.iter().map(|b| look.facts.ores[look.land.beds[b.0].bed.ore].good).chain(digs).collect();
        goods.sort_unstable();
        goods.dedup();
        // A bed lasts for lifetimes and a heap for some weeks: a town has a place for each, and is not without clay for a quarter because
        // somebody had found two barrows of it in the rubbish.
        let old = |bed: BedId| look.land.beds[bed].heap.is_some();
        let (heaps, natural): (Vec<_>, Vec<_>) = beds.iter().cloned().partition(|b| old(b.0));
        for (good, in_heaps) in goods.into_iter().flat_map(|g| [(g, false), (g, true)]) {
            if only_heaps && !in_heaps { continue; }
            let beds = if in_heaps { &heaps } else { &natural };
            let find = |all: &[Common], pits: &Pits, is_it: &dyn Fn(&Common) -> bool| pits.0[town.index()].iter().copied().find(|n| is_it(&all[*n]));
            let now = find(&self.commons, pits, &|c| c.good == good && !c.left && old(c.bed) == in_heaps);
            if let Some(n) = now {
                if !in_heaps { self.commons[n].looked_at(); }
                // A town grows round its pits, and one day the ground under one is worth more than what comes out of it.
                let moves = Works::ground_is_too_dear(look, &self.commons[n], &cart, || Works::best_and_its_sum(look, &dug, good, town, beds, &cart));
                let c = &mut self.commons[n];
                let next = mine::next_ore(look, c.bed, c.at, dug.near(look, c.bed, c.at)).filter(|l| by_hand(look, l).is_some());
                if let Some(next) = next.filter(|_| !moves && cart(c.at).is_some()) {
                    c.lode = Working { dug_t: c.lode.dug_t, hole_m3: c.lode.hole_m3, tip_m3: c.lode.tip_m3, open: true, ..next };
                    c.cart = cart(c.at).unwrap_or(c.cart);
                    c.owner = whose(look, c.bed, c.at);
                    continue;
                }
                c.is_left();
            }
            if let Some(new) = Works::best_common(look, &dug, good, town, beds, &cart) {
                // They come back to a hole they had left, if that is where the ore is.
                match find(&self.commons, pits, &|c| c.bed == new.bed && c.at == new.at) {
                    Some(n) => {
                        let c = &mut self.commons[n];
                        c.left = false;
                        (c.cart, c.owner) = (new.cart, new.owner);
                        c.lode = Working { dug_t: c.lode.dug_t, hole_m3: c.lode.hole_m3, tip_m3: c.lode.tip_m3, ..new.lode };
                    }
                    None => {
                        pits.0[town.index()].push(self.commons.len());
                        self.commons.push(new);
                    }
                }
            }
        }
        // Where nobody ever dug there is nothing to remember, and a heap that people have gone through leaves no hole. Of 76,000 places in a country of 1836 people dug in a thousand, and 31,000 were at heaps.
        let idle = |c: &Common| c.left && (c.lode.dug_t <= 0.0 || old(c.bed));
        if pits.0[town.index()].iter().any(|n| idle(&self.commons[*n])) {
            self.commons.retain(|c| !idle(c));
            *pits = Pits::of(&self.commons, pits.0.len());
        }
        self.dug = dug;
    }

    /// A town is no more. Its villages go to market in the next one and dig on where they dug, but for what is dug there already: that hole is left, and so is every one where nobody comes after.
    pub(crate) fn pits_go_to(&mut self, town: TownId, into: Option<TownId>, look: &Look) {
        let kind = |c: &Common| (c.good, look.land.beds[c.bed].heap.is_some());
        let has: Vec<(GoodId, bool)> = self.commons.iter().filter(|c| Some(c.town) == into && !c.left).map(kind).collect();
        for c in self.commons.iter_mut().filter(|c| c.town == town) {
            if into.is_none() || has.contains(&kind(c)) { c.is_left(); }
            if let Some(to) = into { (c.town, c.cart) = (to, mine::cart(look, c.at, to)); }
        }
    }

    /// Four times a year each town, on a day of its own, sees where its people dig; and once a
    /// year a hole that has become large is fenced, or its fence moved.
    pub(crate) fn fence_commons(&mut self, look: &Look, tray: &mut Tray) {
        // Where they dig is looked at anew once a quarter, and meanwhile whoever has the ground may have moved in with others, finished what he built there or sold it: he is paid for what
        // is dug, and a purse that is closed takes nothing. Of a place that they have left nobody has anything.
        if look.day.of_week() == 4 {
            for c in &mut self.commons {
                if c.left { c.owner = Party::Nobody; }
                if look.board.gone_since(c.owner).is_some() { c.owner = look.who_now(c.owner).unwrap_or_else(|| whose(look, c.bed, c.at)); }
                if c.site.is_some_and(|s| look.gone_since(Name::Site(s)).is_some()) { c.has_no_fence(); }
            }
        }
        let due = |every: i32, why: &str| -> Vec<TownId> { look.board.towns_alive().filter(|(_, t)| look.turn(t.key, every, why)).map(|t| t.0).collect() };
        // What lies in heaps is weighed once a month, and is sooner gone than a bed.
        let (all, only_heaps) = (due(91, "where the villages dig"), due(30, "what lies in the heaps"));
        if !(all.is_empty() && only_heaps.is_empty()) {
            let mut pits = Pits::of(&self.commons, look.board.towns.len());
            for town in all { self.places_of(town, &mut pits, &found_beds(look, town, false), false, look); }
            for town in only_heaps { self.places_of(town, &mut pits, &found_beds(look, town, true), true, look); }
        }
        let fenced_from = look.given(&FENCED_FROM);
        for (n, c) in self.commons.iter().enumerate() {
            // Hardly a hole is so large, and nobody fences a heap.
            if c.lode.hole_m3 < fenced_from || look.land.beds[c.bed].heap.is_some() { continue; }
            let key = look.land.beds[c.bed].bed.key.and(c.at.x as i64 as u64).and(c.at.y as i64 as u64);
            if !look.turn(key, 365, "a fence round the pits") { continue; }
            let wants = mine::takes_m2(&c.lode, look);
            let who = (Party::Nobody, tag::of(tag::COMMON, n));
            if c.left && c.site.is_some() {
                // The villages dig elsewhere. Some year the hole is full of rubbish, and whoever wants to build may build there. The ground is his who holds the yard by then: whoever was paid when they left may have been gone for years.
                let filled = look.chance.who(key).why("the hole is filled").nth(i64::from(look.day.year())).unit() < 1.0 / look.given(&FILLED_YEARS).max(1.0);
                let yard = c.site.and_then(|site| Some((site, look.land.sites.get(site).filter(|s| filled && s.gone.is_none())?)));
                if let Some((site, s)) = yard { tray.ground(who.0, who.1, GroundAct::Leave { site, to: (Use::Idle, s.holder) }); }
                continue;
            }
            match c.site.and_then(|s| Some((s, look.land.sites.get(s).filter(|x| x.gone.is_none())?))) {
                Some((site, s)) => {
                    let has = s.edge.area_m2().max(1.0);
                    if wants > has * 1.1 && let Some(edge) = look.land.widened(&s.edge, wants.min(has * 1.5)) { tray.ground(who.0, who.1, GroundAct::Grow { site, edge }); }
                }
                None => {
                    let wide = maths::sqrt(wants / maths::PI);
                    // Seven corners, one a little farther out than the next: nobody dug it round.
                    let luck = look.chance.who(key).why("the edge of the pits");
                    let edge = Ring((0..7).map(|k| c.at.step(maths::TAU * k as f64 / 7.0, wide * luck.nth(k).between(0.85, 1.25))).collect());
                    let Some(edge) = look.land.up_to_the_water(c.at, &edge) else { continue };
                    let level_m = look.land.height(c.at);
                    // The ground stays with whoever has it, also round an old hole from which nobody is paid for anything any more.
                    tray.ground(who.0, who.1, GroundAct::Take { holder: whose(look, c.bed, c.at), what: SiteUse::Pit, gate: edge.0[0], edge, level_m, town: Some(c.town) });
                }
            }
        }
    }

    /// The ground book has answered about the fence of a pit.
    pub(crate) fn fenced(&mut self, n: usize, what: &Result<GroundDone, Refused>) {
        if let (Some(c), Ok(GroundDone::Site(site))) = (self.commons.get_mut(n), what) { c.site = Some(*site); }
    }

    /// Where families have dug today, each with its own hands.
    pub(crate) fn dug_by_hand(&mut self, look: &Look, done: &Done) {
        let mut digs = done.calls.iter().filter_map(|c| if let Call::Dug { town, bed, tonnes, barren_t } = c { Some(((*town, *bed), *tonnes, *barren_t)) } else { None }).peekable();
        if digs.peek().is_none() { return; }
        let mut open: Vec<((TownId, BedId), usize)> = self.commons.iter().enumerate().filter(|(_, c)| !c.left).map(|(n, c)| ((c.town, c.bed), n)).collect();
        open.sort_unstable();
        for (pit, tonnes, barren_t) in digs {
            let Some((_, n)) = open.get(open.partition_point(|o| o.0 < pit)).filter(|o| o.0 == pit) else { continue };
            mine::brought_up(&mut self.commons[*n].lode, tonnes, barren_t, look);
        }
    }
}

/// Every bed near a town that shows and still holds something, and of which somebody there has heard, with the spots at which it might be got at.
fn found_beds(look: &Look, town: TownId, only_heaps: bool) -> Vec<(BedId, Vec<Spot>)> {
    let Some(here) = look.board.towns.get(town) else { return Vec::new() };
    // As if its land were round, and twice as wide: nothing beyond that sells here.
    let far_m = 2.0 * maths::sqrt(here.area_km2.max(1.0) as f64 / maths::PI) * 1000.0;
    let has = |id: BedId| { let l = &look.land.beds[id]; l.bed.shows && (!only_heaps || l.heap.is_some()) && l.left.iter().any(|a| a.to_f64() > if l.heap.is_some() { 0.0 } else { 1.0 }) };
    let near = |l: &&board::BedLeft| l.off_m(here.middle) <= far_m && has(l.bed) && look.board.has_heard_of_bed(town, board::LivesOn::Land, l.bed);
    look.board.beds_left(look.land).iter().filter(near).map(|l| (l.bed, spots(look, l.bed))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pit(left: bool) -> Common {
        let lode = Working { bed: BedId(0), class: 0, grade: 1.0, depth_m: 4.0, dug_t: 5000.0, hole_m3: 2000.0, tip_m3: 300.0, open: true };
        Common { town: TownId(0), good: GoodId(0), bed: BedId(0), at: Spot { x: 0, y: 0 }, lode, cart: 0.0, owner: Party::Nobody, site: Some(SiteId(0)), left, looks: Vec::new() }
    }

    /// A pit that nobody digs in has no hole to be fenced again once its yard is gone, and its ore is gone for good. One that is dug in keeps its hole.
    #[test]
    fn a_hole_that_was_filled_stays_filled() {
        let (mut left, mut used) = (pit(true), pit(false));
        left.has_no_fence();
        used.has_no_fence();
        assert_eq!((left.site, left.lode.hole_m3, left.lode.dug_t), (None, 0.0, 5000.0));
        assert_eq!((used.site, used.lode.hole_m3), (None, 2000.0));
    }

    /// What was dug before they came is no part of what comes out of it in a year.
    #[test]
    fn a_year_of_digging_is_one_year() {
        let mut c = pit(false);
        for quarter in 0..7 {
            assert_eq!(c.a_year(), (quarter > 4).then_some(200.0));
            c.looked_at();
            c.lode.dug_t += 50.0;
        }
        c.is_left();
        assert_eq!(c.a_year(), None);
    }
}
