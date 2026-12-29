//! A whole way, and the prices by which a line for one is looked for.
//!
//! The finder tries many thousands of spots, so everything it asks for is worked out once
//! for the town that builds, and each tract, street and site it comes to once.

use crate::Bill;
use crate::bill::{Ladder, bill, months};
use crate::given::{BRIDGE_M, DEEP_BY_WIDTH, HILLS_RISE, LOCK_M, PIER_WET_HOURS, PLOT_DEEP, ROOM, ROPE_M, SHAFT_DEEP, SHAFT_TAKES, SHAFTS_M, WAITING};
use crate::ground::{clearing, dig_m3, field, fill_m3, houses, ready, site};
use crate::page::{self, Page};
use crate::sum::{NEVER, Size};
use crate::town::{Town, with};
use base::geo::Bounds;
use base::*;
use board::Look;
use land::{SiteUse, Use};
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;
use std::sync::Arc;
use ways::{LinePlan, LinePrices, PieceWhat};

/// May somebody be made to sell here to whoever lays a line? By a court, or by an act that was made for the one line.
pub fn may_force(look: &Look, town: TownId) -> bool { ["law.force_sale", "law.force_sale_line"].iter().any(|law| look.board.effects.to(Some(town), law, None).is_some_and(|x| x >= 1.0)) }

/// Earth, metres, bridges, tunnels, land. For one track or lane. Many put their coin together
/// for a line, so it is built of what is cheapest to own at the usual patience; the finder
/// looks for it at the same prices.
pub(crate) fn way(town: &Town, plan: &LinePlan) -> Option<Bill> {
    let kind = town.facts().way_kinds.get(plan.kind)?;
    if !town.knows(&kind.knows) {
        return None;
    }
    let mut all = ready(town, &plan.work);
    let mut longest = 0.0f64;
    for (build, n) in &kind.metre {
        all.add(&bill(town, *build, n * plan.length_m, 1.0, &town.waiting)?);
    }
    for piece in &plan.pieces {
        let metres = (piece.to_m - piece.from_m).max(1.0) as f64;
        let high = piece.high_m.max(0.0) as f64;
        let over = |build: Option<BuildId>| Ladder::of(town, build?).bill(high, metres, town);
        let one = match piece.what {
            PieceWhat::Bridge if piece.by.or(kind.bridge).is_some() => {
                let by = piece.by.or_else(|| spans(town, kind, metres, high)).or(kind.bridge)?;
                let mut one = over(Some(by))?;
                let wet = piers_in_water(town, by, metres, high);
                one.coin += wet;
                if let Some(labourer) = town.facts().trade("labourer") { let hour = town.wage(labourer); if hour > 0.0 { one.hours.push((labourer, wet / hour)); } }
                one
            }
            PieceWhat::Level | PieceWhat::Cutting | PieceWhat::Bank | PieceWhat::Ford | PieceWhat::OpenSea => continue,
            PieceWhat::Bridge | PieceWhat::Viaduct => over(kind.viaduct.or(kind.bridge))?,
            PieceWhat::Tunnel => {
                let dug = Dug::of(&town.look, metres, high);
                let mut one = Ladder::of(town, kind.tunnel?).bill(high, metres + dug.shafts, town)?;
                one.months = dug.months(&town.look, kind.tunnel?, &one, metres + dug.shafts);
                one
            }
            PieceWhat::Lock => bill(town, kind.lock?, locks(&town.look, kind.lock?, high), 1.0, &town.waiting)?,
            PieceWhat::Ferry => bill(town, kind.ferry?, ways::Ways::ferries(metres), 1.0, &town.waiting)?,
            PieceWhat::Rope => bill(town, kind.rope?, slopes(&town.look, kind.rope?, metres), 1.0, &town.waiting)?,
        };
        longest = longest.max(one.months);
        all.add(&one);
    }

    // Gangs stand all along the line and work at the same time. What takes longest by
    // itself, a tunnel or a great bridge, may take longer than all of them.
    let hours: f64 = all.hours.iter().map(|h| h.1).sum();
    all.months = months(town, hours, plan.length_m / town.look.given(&ROOM).max(1.0)).max(longest);

    // Whether everybody there will sell is asked by whoever means to buy (`clearing_for`). Here it
    // is only what they would get, if need be by a court.
    let land = clearing(town, &plan.work, Party::Nobody, may_force(&town.look, town.id)).or_else(|| clearing(town, &plan.work, Party::Nobody, true)).unwrap_or(0.0);
    all.coin += land;
    all.parts.ground += land as f32;
    Some(all)
}

/// Which of the bridges that serve a kind of way is built over so many metres of water: the one that costs
/// least with its piers in the river. Over a brook that is what every carpenter or mason builds. The wider
/// and deeper the water, the more each pier takes, and beams that reach further save some of them.
pub fn bridge_for(look: &Look, town: TownId, kind: &facts::WayKind, metres: f64, high_m: f64) -> Option<BuildId> { with(look, town, |t| spans(t, kind, metres, high_m)) }

fn spans(town: &Town, kind: &facts::WayKind, metres: f64, high_m: f64) -> Option<BuildId> {
    let all = &town.facts().builds;
    kind.bridge
        .into_iter()
        .chain(kind.wider.iter().copied())
        // Nobody sets up a rolling mill's girders over a ditch.
        .filter(|b| town.knows(&all[*b].knows) && (Some(*b) == kind.bridge || metres >= all[*b].sizes[0]))
        .filter_map(|b| {
            let bill = Ladder::of(town, b).bill(high_m, metres, town)?;
            Some((bill.coin + piers_in_water(town, b, metres, high_m), b))
        })
        .filter(|b| b.0.is_finite())
        .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)))
        .map(|b| b.1)
}

/// Metres of water under a bridge so long and so high over the bed. A river is as deep as rivers of its width
/// are. In a lake or a sea the bed lies as deep as it lies, and the bridge has to come up from there.
fn deep_under(look: &Look, metres: f64, high_m: f64) -> f64 {
    let river = look.given(&DEEP_BY_WIDTH) * maths::pow(metres.max(1.0), 0.8);
    river.min(high_m.max(1.0)).max(high_m - look.given(&BRIDGE_M))
}

/// The same for all the piers of a bridge.
fn piers_in_water(town: &Town, bridge: BuildId, metres: f64, high_m: f64) -> f64 {
    let span = town.facts().builds[bridge].span_m;
    if span > 0.0 { (metres / span - 1.0).max(0.0) * pier_in_water(town, bridge, deep_under(&town.look, metres, high_m)) } else { 0.0 }
}

/// Pounds for what a pier of a bridge takes because it stands in water: a dam of clay and piles round it, and
/// pumps by day and night while its foot is laid.
fn pier_in_water(town: &Town, bridge: BuildId, deep: f64) -> f64 {
    if town.facts().builds[bridge].span_m <= 0.0 { return 0.0; }
    town.look.given(&PIER_WET_HOURS) * deep * deep * town.facts().trade("labourer").map_or(0.0, |t| town.wage(t))
}

/// How a tunnel is dug: from its two mouths, and from the foot of every shaft both ways, all of
/// them at once. So it takes as long as the longest stretch between two shafts, however long it
/// is; and under a mountain, where nobody can sink one, that stretch is most of it.
#[derive(Clone, Copy, Debug)]
struct Dug {
    /// Metres of the longest stretch that is dug from its two ends alone.
    longest: f64,
    /// All shafts together, as metres of tunnel.
    shafts: f64,
}

impl Dug {
    /// So many metres under a hill that is so high above it in the middle and rises evenly to
    /// there from both sides.
    fn of(look: &Look, metres: f64, deep: f64) -> Dug {
        let (apart, deepest) = (look.given(&SHAFTS_M).max(1.0), look.given(&SHAFT_DEEP));
        let too_deep = if deep > deepest { metres * (1.0 - deepest / deep) } else { 0.0 };
        let with_shafts = metres - too_deep;
        let many = (with_shafts / apart - 1.0).max(0.0);
        Dug { longest: too_deep.max(metres.min(apart)), shafts: many * deep.min(deepest) / 2.0 * look.given(&SHAFT_TAKES) }
    }

    /// At one place in a tunnel: the nearest shaft is as far off as the hill needs to come down
    /// to where one can be sunk.
    fn under(look: &Look, deep: f64) -> Dug {
        let (apart, deepest) = (look.given(&SHAFTS_M).max(1.0), look.given(&SHAFT_DEEP));
        let far = 2.0 * (deep - deepest).max(0.0) / look.given(&HILLS_RISE).max(0.01);
        let shafts = if deep > deepest { 0.0 } else { deep / apart * look.given(&SHAFT_TAKES) };
        Dug { longest: apart + far, shafts }
    }

    /// The entry of a tunnel says how long a metre takes where one gang digs. Machines that take
    /// some of its hours take as much of its time.
    fn months(&self, look: &Look, tunnel: BuildId, bill: &Bill, metres: f64) -> f64 {
        let Some(b) = look.facts.builds.get(tunnel) else { return bill.months };
        let hands: f64 = bill.hours.iter().map(|h| h.1).sum();
        let by_hand = b.hours.iter().map(|h| h.hours).sum::<f64>() * metres;
        // Without powder there are more of them, and with drills and engines fewer.
        let slower = if by_hand > 0.0 { hands / by_hand } else { 1.0 };
        b.months * self.longest / 2.0 * slower
    }
}

/// How many times as much something comes to if it lies idle while it is dug, laid out evenly
/// over so many months by somebody who asks so much a year for waiting.
fn waited(rate: f64, months: f64) -> f64 {
    let x = maths::ln(1.0 + rate.max(0.0)) * months.max(0.0) / 12.0;
    if x < 1.0e-6 { 1.0 } else { ((maths::exp(x.min(60.0)) - 1.0) / x).max(1.0) }
}

/// How large a lock, or a flight of them, raises a boat so far. The least that is built
/// anywhere raises it a little.
fn locks(look: &Look, lock: BuildId, high: f64) -> f64 {
    let one = look.facts.builds.get(lock).map(|b| b.high_m).filter(|m| *m > 0.0).unwrap_or(look.given(&LOCK_M));
    (high / one.max(0.1)).max(0.4)
}

/// How large an incline with a rope is that is so many metres long.
pub fn slopes(look: &Look, rope: BuildId, metres: f64) -> f64 {
    let least = look.facts.builds.get(rope).map_or(0.0, |b| b.sizes[0]);
    (metres / look.given(&ROPE_M)).max(least)
}

/// Lengths for which the price of one is worked out. Between them it is read off a straight line.
const ROPES_M: [f64; 5] = [100.0, 300.0, 600.0, 1000.0, 2000.0];

// ---------------------------------------------------------------- prices for the finder

/// Prices for the line finder, as somebody in this town sees them. What cannot be had here
/// costs without end (`f64::INFINITY`): no line goes that way.
///
/// A crossing is priced by the metre, but for two things that are counted by the one: a
/// lock, which is asked for by the metres it raises, and a ferry with its two landings. A slope with a rope
/// is asked for by its length, and told as a whole.
pub struct Prices<'a> {
    pub look: Look<'a>,
    pub town: TownId,
    dig: Vec<f64>,
    fill: f64,
    metre: Vec<f64>,
    over: BTreeMap<BuildId, Over>,
    page: Rc<Arc<Page>>,
    forced: bool,
    fields: RefCell<BTreeMap<TractId, Option<f64>>>,
    streets: RefCell<BTreeMap<StreetId, Option<f64>>>,
    sites: RefCell<BTreeMap<SiteId, Option<f64>>>,
}

enum Over {
    Metre(Ladder),
    /// The bridges that serve, and pounds for a metre of each with its piers in a metre of water.
    Bridge(Vec<(Ladder, f64)>),
    /// Pounds for a metre, and months that one gang takes for it.
    Tunnel(f64, f64),
    /// Pounds for a lock of size 1.
    Lock(f64),
    One(f64),
    /// Pounds for a slope with a rope, at each of [`ROPES_M`].
    Rope([f64; 5]),
}

impl<'a> Prices<'a> {
    pub fn new(look: Look<'a>, town: TownId) -> Self {
        let facts = look.facts;
        let (dig, fill, metre, over) = with(&look, town, |t| {
            let one = Size::new(1.0);
            let each = |build: BuildId| {
                let known = t.packed.builds.get(build.index()).is_some_and(|b| t.knows(b.knows.of(&t.packed.ideas)));
                t.raised(build).filter(|_| known).map_or(NEVER, |r| r.coin(&one))
            };
            let dig: Vec<f64> = facts.rocks.ids().map(|r| dig_m3(t, r)).collect();
            let metre: Vec<f64> = facts
                .way_kinds
                .rows()
                .iter()
                .map(|k| if t.knows(&k.knows) { k.metre.iter().map(|(b, n)| each(*b) * n).sum::<f64>() } else { NEVER })
                .collect();
            let mut over = BTreeMap::new();
            for kind in facts.way_kinds.rows() {
                if let Some(v) = kind.viaduct { over.entry(v).or_insert_with(|| Over::Metre(Ladder::of(t, v))); }
                // How wide the water is nobody knows before the line is found, but how deep it is under it. Over
                // a deep bay the great bridges are the cheapest, and it is mostly cheaper still to go round.
                if let Some(usual) = kind.bridge {
                    let serve = [usual].into_iter().chain(kind.wider.iter().copied()).filter(|b| t.knows(&facts.builds[*b].knows));
                    let all = serve.map(|b| (Ladder::of(t, b), pier_in_water(t, b, 1.0) / facts.builds[b].span_m.max(1.0)));
                    match over.entry(usual).or_insert_with(|| Over::Bridge(Vec::new())) { Over::Bridge(list) => list.extend(all), other => *other = Over::Bridge(all.collect()) }
                }
                if let Some(tunnel) = kind.tunnel {
                    over.entry(tunnel).or_insert_with(|| {
                        let metre = Ladder::of(t, tunnel).at(0.0);
                        let one = if metre.is_finite() { bill(t, tunnel, 1.0, 1.0, &t.waiting) } else { None };
                        let months = one.map_or(0.0, |one| Dug { longest: 2.0, shafts: 0.0 }.months(&look, tunnel, &one, 1.0));
                        Over::Tunnel(metre, months)
                    });
                }
                if let Some(lock) = kind.lock {
                    over.insert(lock, Over::Lock(each(lock)));
                }
                if let Some(rope) = kind.rope {
                    over.entry(rope).or_insert_with(|| {
                        let known = facts.builds.get(rope).is_some_and(|b| t.knows(&b.knows));
                        let raised = t.raised(rope).filter(|_| known);
                        Over::Rope(ROPES_M.map(|m| raised.map_or(NEVER, |r| r.coin(&Size::new(slopes(&look, rope, m))))))
                    });
                }
                if let Some(ferry) = kind.ferry {
                    over.insert(ferry, Over::One(each(ferry)));
                }
            }
            (dig, fill_m3(t), metre, over)
        });
        Prices {
            look,
            town,
            dig,
            fill,
            metre,
            over,
            page: page::of(&look),
            forced: may_force(&look, town),
            fields: RefCell::default(),
            streets: RefCell::default(),
            sites: RefCell::default(),
        }
    }

    /// The same for a hand that need not ask: whoever stands there gets what a court would give
    /// him, whatever he says.
    pub fn unasked(self) -> Self { Prices { forced: true, ..self } }

    /// Looks a price up, or works it out the first time.
    fn once<I: Id>(&self, list: &RefCell<BTreeMap<I, Option<f64>>>, id: I, work_out: impl FnOnce(&Town) -> Option<f64>) -> Option<f64> {
        if let Some(known) = list.borrow().get(&id) {
            return *known;
        }
        let found = work_out(&Town::new(&self.look, self.town, &self.page));
        list.borrow_mut().insert(id, found);
        found
    }
}

impl LinePrices for Prices<'_> {
    fn dig(&self, rock: RockId) -> f64 {
        self.dig.get(rock.index()).copied().unwrap_or(self.fill)
    }

    fn fill(&self) -> f64 {
        self.fill
    }

    fn metre(&self, kind: WayKindId) -> f64 {
        self.metre.get(kind.index()).copied().unwrap_or(NEVER)
    }

    fn crossing(&self, build: BuildId, high_m: f64) -> f64 {
        match self.over.get(&build) {
            None => NEVER,
            Some(Over::Metre(ladder)) => ladder.at(if high_m > 0.0 { high_m } else { self.look.given(&BRIDGE_M) }),
            Some(Over::Bridge(list)) => {
                let usual = self.look.given(&BRIDGE_M);
                let high = if high_m > 0.0 { high_m } else { usual };
                let deep = (high - usual).max(0.0);
                list.iter().map(|(ladder, wet)| ladder.at(high) + wet * deep * deep).fold(NEVER, f64::min)
            }
            // Whoever is still digging under the mountain waits for the whole line, so a long
            // stretch without a shaft is dear by its time and not by its hours.
            Some(Over::Tunnel(metre, months)) => {
                let dug = Dug::under(&self.look, high_m.max(0.0));
                metre * (1.0 + dug.shafts) * waited(self.look.given(&WAITING), months * dug.longest / 2.0)
            }
            Some(Over::Lock(each)) => each * locks(&self.look, build, high_m),
            Some(Over::One(each)) => *each,
            Some(Over::Rope(at)) => {
                let k = ROPES_M.partition_point(|m| *m <= high_m).clamp(1, ROPES_M.len() - 1);
                maths::lerp(at[k - 1], at[k], (high_m - ROPES_M[k - 1]) / (ROPES_M[k] - ROPES_M[k - 1]))
            }
        }
    }

    fn ground(&self, at: Spot) -> Option<f64> {
        let land = self.look.land;
        let tract = land.tract_at(at)?;
        // Walls first: whatever has an outline stands where it stands.
        let here = Bounds { lo: at, hi: at };
        for id in land.sites_in(&here, self.look.day) {
            let s = &land.sites[id];
            // Two ways may cross.
            if matches!(s.what, SiteUse::Way(_)) || !s.edge.holds(at) {
                continue;
            }
            return self.once(&self.sites, id, |t| Some(site(t, id, self.forced)? / s.edge.area_m2().max(1.0)));
        }
        let deep = self.look.given(&PLOT_DEEP);
        let near = here.grown(deep);
        for id in land.streets_in(&near, self.look.day) {
            let s = &land.streets[id];
            let houses_there: u32 = s.houses.iter().map(|h| h.count).sum();
            if houses_there == 0 || s.line.nearest(at).is_none_or(|n| n.2 > deep) {
                continue;
            }
            // Houses stand on both sides and are not everywhere, so a line that comes
            // through pays for as many as stand on so much ground in the mean.
            let plots_m2 = (s.front_m as f64 * deep).max(1.0);
            return self.once(&self.streets, id, |t| Some(houses(t, id, houses_there as f64, self.forced)? / plots_m2));
        }
        self.once(&self.fields, tract, |t| {
            let tract_ = &land.tracts[tract];
            let mut all = 0.0;
            for held in tract_.held.iter().filter(|h| h.holder != Party::Nobody) {
                if matches!(held.what, Use::Site | Use::Way | Use::Water | Use::Town) {
                    continue;
                }
                all += field(t, tract, held.what, self.forced)? * held.m2 as f64;
            }
            Some(all / tract_.area_m2.max(1) as f64)
        })
    }
}
