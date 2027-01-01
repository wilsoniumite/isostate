//! A yearly look at every way that lies there: what it takes to keep, whether its toll
//! could bring more, whether a better surface, another track or a bridge would pay, and
//! whether it is still worth having at all.

use crate::company::{Leg, Venture};
use crate::menders::{Asked, Minded};
use crate::project::{Reckons, tag};
use crate::traffic::{self, Case, Goes, Loads};
use crate::{Building, SELF, begin, bill, given, prices, promote, roads, stretch};
use base::*;
use board::{Happening, Look, Plan, ProjectWhat, Thing, Tray, What};
use facts::{Medium, WayKind};
use land::{Clears, GroundAct, GroundWork, SiteUse, Use};
use serde::{Deserialize, Serialize};
use ways::{LinePlan, Link, NodeWhat, Piece, PieceWhat, WayAct};

/// How the owner of a toll feels their way: a little up, and on in the same direction for
/// as long as it brings more.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Tolling {
    pub brought: f32,
    pub down: bool,
    pub lean: u8,
    /// The day on which he last asked another toll because nobody came. It takes a season until everybody
    /// has heard of it.
    pub asked: Option<Day>,
}

/// Days after which it can be seen whether another toll brings anybody.
const HEARD_OF: i32 = 91;
/// Tonnes or travellers a day at which a line is one that somebody goes on.
const COMES: f32 = 1.0;
/// A line that ends so near to the gate of a works leads into its yard.
pub(crate) const AT_THE_GATE_M: f64 = 60.0;

/// Pounds a year of tolls and fares, by what passed in the last year.
pub fn income(look: &Look, link: LinkId) -> f64 {
    let Some(l) = look.ways.links.get(link).filter(|l| l.closed.is_none()) else { return 0.0 };
    let km = l.length_m / 1000.0 * rate::YEAR;
    let [tonnes, people] = l.a_day();
    (tonnes * l.toll[0].to_f64() + people * l.toll[1].to_f64()) * km
}

/// Who answers for the roads of a town and its country: its council, else its farmers.
pub fn parish(look: &Look, town: TownId) -> Option<(Party, PurseId)> {
    let council = look.board.councils.get(town).is_some_and(|c| c.stands).then_some(Party::Council(town));
    council.into_iter().chain([Party::Farms(town)]).find_map(|p| Some((p, prices::purse_of(look.books, p, town)?)))
}

/// The market that a spot belongs to, else the nearest town.
pub fn town_near(look: &Look, at: Spot) -> Option<TownId> {
    let sells = look.land.tract_at(at).and_then(|t| look.board.tracts.get(t)).and_then(|t| t.market).filter(|t| prices::stands(look, *t));
    sells.or_else(|| look.board.nearest_town(at, |_| true))
}

/// Whoever could pay for a common road here, in the order in which they are asked: the
/// county where the law makes roads its business, then the parish.
fn payers(look: &Look, town: TownId) -> Vec<(Party, PurseId)> {
    let county = (roads::law(look, town) == 2).then(|| prices::purse_of(look.books, Party::State, town)).flatten().map(|p| (Party::State, p));
    county.into_iter().chain(parish(look, town)).collect()
}

/// Of the coin in their purse, how much they put into one road, and the least part of its
/// cost that this has to be. What is still wanting is lent on taxes, and farmers have none.
fn puts(look: &Look, who: Party) -> (f64, f64) {
    let part = if who == Party::State { &given::COUNTY_PUTS } else { &given::PARISH_PUTS };
    (look.given(part), if matches!(who, Party::Farms(_)) { 1.0 } else { look.given(&given::PUBLIC_LEAST).max(0.01) })
}

/// The dearest common road that anybody here could pay for. Looked up before a line is
/// walked, because walking costs a summer and a look into the purse nothing.
pub fn dearest_road(look: &Look, town: TownId) -> f64 {
    payers(look, town).into_iter().map(|(who, purse)| { let (part, least) = puts(look, who); prices::may_spend(look, who, purse).to_f64() * part / least }).fold(0.0, f64::max)
}

/// The outlines that a way holds its ground with. A road that has been cut in two where a
/// gate joined it keeps the outlines it had under its old number, so each is told by the
/// line it lies on.
pub fn ground_of(look: &Look, id: LinkId) -> Vec<SiteId> {
    let Some(l) = look.ways.links.get(id) else { return Vec::new() };
    let lies_on = |s: &SiteId| {
        let s = &look.land.sites[*s];
        let SiteUse::Way(of) = s.what else { return false };
        if s.holder != l.owner { return false; }
        let (middle, around) = (s.edge.middle(), s.edge.bounds());
        let off = |line: &Line| line.nearest(middle).map_or(f64::INFINITY, |n| n.2);
        // The middle of a bent strip lies a little beside it.
        let on = |line: &Line| off(line) < 10.0 + around.lo.far(around.hi) / 3.0;
        // On the bed of a way that is closed another may have been laid since. That one keeps its ground when somebody comes by for the old one's.
        let has = |o: &Link| off(&o.line) <= off(&l.line) || l.closed.is_some() && o.closed.is_none() && on(&o.line);
        on(&l.line) && (of == id || !look.ways.links.get(of).is_some_and(has))
    };
    look.land.sites_in(&l.line.bounds(), look.day).into_iter().filter(lies_on).collect()
}

/// A way gets another owner, and its ground with it.
pub fn hand_link(look: &Look, tray: &mut Tray, who: Party, link: LinkId, to: Party) {
    tray.way(who, tag::OTHER, WayAct::Hand { link, to });
    for site in ground_of(look, link) { tray.ground(who, tag::OTHER, GroundAct::Hand { site, to }); }
}

/// What somebody asks on whose line nobody goes: what the sum says would bring most, if that is less than he
/// asks now. Else the sum is wrong, or it is somebody from further off for whom the line is only a part of
/// his way; then he asks half, and sees.
fn asks_less(best: f64, now: Price) -> Price { if best > 0.0 && best < now.to_f64() { Price::from_f64(best) } else { now.times(0.5) } }

/// The toll that such an answer comes to: what was asked before where there is none.
pub fn best_toll(asks: [Option<Price>; 2], l: &Link) -> [Price; 2] { [0, 1].map(|i| asks[i].unwrap_or(l.toll[i])) }

/// All pieces of the line that a link is a part of: on both sides as far as the next station, basin or town,
/// or to where another line of the same owner branches off. In the order in which one goes along it.
pub fn line_of(look: &Look, id: LinkId) -> Vec<LinkId> {
    let ways = look.ways;
    let medium = |l: &Link| look.facts.way_kinds.get(l.kind).map(|k| k.medium);
    let Some(first) = ways.links.get(id) else { return Vec::new() };
    let mut out = vec![id];
    for end in [1, 0] {
        let mut at = first.ends[end];
        loop {
            let node = &ways.nodes[at];
            if matches!(node.what, NodeWhat::Town(_) | NodeWhat::Station(_) | NodeWhat::Quay(_)) { break; }
            let mut on = node.links.iter().filter(|l| !out.contains(l)).filter(|l| { let l = &ways.links[**l]; l.closed.is_none() && l.owner == first.owner && medium(l) == medium(first) });
            let (Some(next), None) = (on.next().copied(), on.next()) else { break };
            if end == 1 { out.push(next); } else { out.insert(0, next); }
            let l = &ways.links[next];
            at = if l.ends[0] == at { l.ends[1] } else { l.ends[0] };
        }
    }
    out
}

/// All ways of an owner that lie open, by their numbers.
pub(crate) fn pieces_of(look: &Look, owner: Party) -> Vec<LinkId> { look.ways.links.iter().filter(|(_, l)| l.closed.is_none() && l.owner == owner).map(|l| l.0).collect() }

/// Is a way the business of whoever owns it? He lives by its toll, or sends his own loads over it, and whether it is bettered he says himself ([`Building::better_it`]).
pub fn is_private(owner: Party) -> bool { matches!(owner, Party::Project(_) | Party::Firm(_) | Party::Works(_)) }

/// Would such a kind take the place of a link that is its owner's own business? Then nobody else lays it there.
pub fn is_its_owners_to_better(look: &Look, id: LinkId, kind: WayKindId) -> bool {
    let betters = |old: WayKindId| look.facts.way_kinds.get(kind).is_some_and(|k| k.betters.contains(&old));
    look.ways.links.get(id).is_some_and(|l| l.closed.is_none() && is_private(l.owner) && betters(l.kind))
}

/// Those whose lesser ways a line would take the place of. Only such an owner can lay it: whoever else opened it would have taken the bed of a line from him without a word.
pub fn whose_bed(look: &Look, line: &LinePlan) -> Vec<Party> {
    let mut all: Vec<Party> = line.on.iter().filter(|id| is_its_owners_to_better(look, **id, line.kind)).map(|id| look.ways.links[*id].owner).collect();
    all.sort_unstable();
    all.dedup();
    all
}

/// Pounds a year that these ways of his leave him now from those who are counted for the new line, so many tonnes and travellers a year (`goes`), which he has no more when they pay the
/// new toll. Whoever goes there only a part of the way goes on the new one as he went on the old (`ways`, `open`), and what he pays is neither won nor lost by it.
pub fn leaves_now(look: &Look, town: TownId, line: &LinePlan, goes: [f64; 2]) -> f64 {
    let one = |id: &LinkId| {
        let (l, kept) = (&look.ways.links[*id], keeps_a_year(look, town, look.facts.way_kinds.get(look.ways.links[*id].kind)?));
        let pays: f64 = (0..2).map(|i| (l.a_day()[i] * rate::YEAR).min(goes[i]) * l.toll[i].to_f64()).sum();
        Some(pays * l.length_m / 1000.0 - kept * l.length_m * l.lanes.max(1) as f64)
    };
    line.on.iter().filter(|id| is_its_owners_to_better(look, **id, line.kind)).filter_map(one).sum()
}

/// What a metre of a kind takes in a year to keep, whatever it lies on, in pounds.
fn keeps_a_year(look: &Look, town: TownId, k: &WayKind) -> f64 { k.metre.iter().filter_map(|(b, n)| bill::wear(look, town, *b, 1.0, true, look.given(&cost::WAITING)).map(|w| price_of(look, town, &w) * n)).sum() }

fn case_of(look: &Look, town: TownId, l: &Link, now: [f64; 2]) -> Case {
    let [tonnes, people] = l.a_day().map(|x| x * rate::YEAR);
    Case { tonnes, people, worth_t: now[0] * 4.0, now, hours: 0.0, hour: roads::travellers_hour(look, town) }
}

/// What would be done to a way where it lies. `gains` is what it brings its owner in a year beyond what he has of it now, after the upkeep that comes on top: as
/// much more as he can ask for it, or where nobody asks a toll what everybody saves. `toll` is all that he asks then.
pub(crate) struct Better { pub to: WayKindId, pub lanes: u8, pub cost: f64, pub saves: f64, pub gains: f64, pub toll: [Price; 2], pub net: f64 }

impl Building {
    pub(crate) fn mind_links(&mut self, look: &Look, tray: &mut Tray) {
        for i in prices::visited(look, "a look at a way", look.ways.links.len()) { self.mind_link(look, tray, LinkId::new(i)); }
    }

    fn mind_link(&mut self, look: &Look, tray: &mut Tray, id: LinkId) {
        let l = &look.ways.links[id];
        if l.closed.is_some() {
            // Frost and weeds have closed it since: nobody is told, so its ground is given
            // back when somebody comes by.
            for site in ground_of(look, id) { tray.ground(SELF, tag::OTHER, GroundAct::Leave { site, to: (Use::Idle, l.owner) }); }
            return;
        }
        let Some(kind) = look.facts.way_kinds.get(l.kind) else { return };
        // Rivers, lakes, the sea and the sky keep themselves.
        if matches!(kind.medium, Medium::River | Medium::Sea | Medium::Air) { return; }
        // Houses have been put up beside it since, or have fallen.
        let among = crate::roads::among_houses(look, l);
        if among != l.among { tray.way(SELF, tag::OTHER, WayAct::Among { link: id, parts: among }); }
        let Some(middle) = l.line.at(l.length_m / 2.0).map(|a| a.0) else { return };
        let Some(town) = town_near(look, middle) else { return };

        if l.owner != Party::Nobody { self.enter_piece(look, id); }
        let costs = if l.owner == Party::Nobody { 0.0 } else { self.keep_up_link(look, tray, town, id, l, kind) };
        let public = matches!(l.owner, Party::Nobody | Party::Council(_) | Party::State | Party::Farms(_));
        if !public && self.judge_tolls(look, tray, town, id, l, costs) { return; }
        if self.is_under_work(look, id) { return; }
        if !self.bridge_it(look, tray, town, id, l, kind) { self.better_it(look, tray, town, id, l, kind); }
    }

    /// Is somebody at work on this link already? One that a gate has cut off a road under work
    /// has a name that no plan can know, and lies on the same line.
    fn is_under_work(&self, look: &Look, id: LinkId) -> bool {
        let on = |line: &LinePlan| line.on.contains(&id) || stretch::is_under(look, line, id);
        self.live.iter().any(|p| p.instead_of == Some(id) || matches!(&p.plan.what, ProjectWhat::Way { line, .. } if on(line)))
            || self.companies.iter().any(|c| c.next.as_ref().is_some_and(|l| l.instead_of == Some(id) || on(&l.line)))
    }

    /// Pays the menders for a year's wear, and says what that is in pounds.
    fn keep_up_link(&mut self, look: &Look, tray: &mut Tray, town: TownId, id: LinkId, l: &Link, kind: &WayKind) -> f64 {
        let all = self.wear_of_link(look, town, l, kind);
        let costs = price_of(look, town, &all);
        self.costs_a_year.insert(id, costs as f32);
        let years = { let b = self.behind.entry(Minded::Link(id)).or_insert(0.0); *b += 1.0; *b };
        let at = self.menders_of(look, town, tray);
        self.menders[at].offer(look, tray, Asked { owner: l.owner, what: Minded::Link(id), needs: &all, times: years as f64, years, sounder: (1.0 - l.sound).max(0.0), rows: Vec::new(), all: true });
        costs
    }

    /// Pounds that a way takes in a year to keep, by today's prices. None where it is none that is kept.
    pub(crate) fn costs_of_link(&mut self, look: &Look, id: LinkId) -> Option<f64> {
        let l = look.ways.links.get(id)?;
        let kind = look.facts.way_kinds.get(l.kind)?;
        let town = town_near(look, l.line.at(l.length_m / 2.0)?.0)?;
        let all = self.wear_of_link(look, town, l, kind);
        Some(price_of(look, town, &all))
    }

    /// What a year of frost and wheels takes of it.
    fn wear_of_link(&mut self, look: &Look, town: TownId, l: &Link, kind: &WayKind) -> bill::Stage {
        let mut all = bill::Stage::default();
        let mut parts: Vec<(BuildId, f64)> = kind.metre.iter().map(|(b, n)| (*b, n * l.length_m * l.lanes.max(1) as f64)).collect();
        for p in &l.pieces {
            let metres = (p.to_m - p.from_m) as f64;
            // A rope wears by its length, like the bill by which it was laid.
            if let Some((b, one)) = bill::carried_by(kind, p) { parts.push((b, if p.what == PieceWhat::Rope { cost::slopes(look, b, metres) } else if one { 1.0 } else { metres })); }
        }
        for (b, n) in parts {
            let Some(one) = self.wear_of_one(look, town, b, true, Party::Nobody) else { continue };
            one.goods.iter().for_each(|(g, a)| bill::put(&mut all.goods, *g, a * n));
            one.hours.iter().for_each(|(t, h)| bill::put(&mut all.hours, *t, h * n));
        }
        all
    }

    /// Whoever joins a line cuts it in two there, and the second half has a number of its own that nobody has written down. It leads between the same
    /// two towns as what it was cut off from, and the same builders laid it.
    pub(crate) fn enter_piece(&mut self, look: &Look, id: LinkId) {
        if self.of_link.contains_key(&id) { return; }
        let Some(whole) = look.ways.cut_from(id) else { return };
        // And that may have been cut off another before.
        self.enter_piece(look, whole);
        if let Some(project) = self.of_link.get(&whole).copied() { self.of_link.insert(id, project); }
        if let Some(towns) = self.link_towns.get(&whole).copied() { self.link_towns.insert(id, towns); }
    }

    /// Moves the toll of a line a step, and counts the years in which it did not pay for the upkeep.
    /// True when the line was closed or passed on.
    ///
    /// A line is one thing, however many gates and crossings have cut it into links: it is looked at on
    /// the day of its first piece, by what all of them bring and take, and is given up as a whole.
    fn judge_tolls(&mut self, look: &Look, tray: &mut Tray, town: TownId, id: LinkId, l: &Link, costs: f64) -> bool {
        let line = line_of(look, id);
        if line.iter().min() != Some(&id) { return false; }
        for x in &line { self.enter_piece(look, *x); }
        let asks: Vec<(LinkId, [Option<Price>; 2])> = line.iter().map(|x| (*x, self.asks_anew(look, town, *x, &look.ways.links[*x]))).collect();
        // A line has to be known before it can be judged.
        if look.day.years_since(l.opened) < look.given(&given::KNOWN_AFTER) {
            for (x, asks) in asks { let l = &look.ways.links[x]; self.set_toll(tray, x, l, best_toll(asks, l)); }
            return false;
        }
        let brings: f64 = line.iter().map(|l| income(look, *l)).sum();
        let costs: f64 = line.iter().map(|x| self.costs_a_year.get(x).map_or(costs * look.ways.links[*x].length_m / l.length_m.max(1.0), |c| *c as f64)).sum();
        let t = self.tolling.entry(id).or_default();
        let step = look.given(&given::TOLL_STEP);
        if brings < t.brought as f64 * 0.99 { t.down = !t.down; }
        t.brought = brings as f32;
        let mut times = if t.down { 1.0 - step } else { 1.0 + step };
        // By law no more than it costs to keep, and a return on what was laid out.
        if prices::setting(look, town, "law.rival", 0.0) >= 1.0 && brings > 0.0 && let Some(laid) = self.laid_out_on(look, l.owner, &line) {
            times = times.min((costs + laid * look.given(&cost::WAITING)) / brings);
        }
        for (x, asks) in asks { let l = &look.ways.links[x]; self.set_toll(tray, x, l, [0, 1].map(|i| asks[i].unwrap_or(l.toll[i].times(times)))); }
        let t = self.tolling.entry(id).or_default();
        t.lean = if brings < costs { t.lean.saturating_add(1) } else { 0 };
        if (t.lean as f64) < look.given(&given::LEAN_YEARS) { return false; }

        // It does not even pay for its own repair. If everybody together gains more by it
        // than that, the county may keep it on; otherwise it closes.
        let cart = roads::cart_kind(look).and_then(|k| roads::rate(look, town, k));
        let own = roads::rate(look, town, l.kind);
        let saves = match (cart, own) {
            (Some(c), Some(o)) => {
                let hour = roads::travellers_hour(look, town);
                let of_one = |l: &Link| {
                    let km = l.length_m / 1000.0;
                    let (road, here) = (roads::over(&c, km, l.climb_m[0] as f64, hour), roads::over(&o, km, l.climb_m[0] as f64, hour));
                    let case = case_of(look, town, l, road);
                    case.tonnes * finite(road[0] - here[0]) + case.people * finite(road[1] - here[1])
                };
                line.iter().map(|x| of_one(&look.ways.links[*x])).sum()
            }
            _ => 0.0,
        };
        let state = prices::purse_of(look.books, Party::State, town).map_or(0.0, |p| prices::may_spend(look, Party::State, p).to_f64());
        if saves > costs && state > costs * look.given(&given::COUNTY_SURE) && roads::law(look, town) == 2 {
            for x in line {
                self.forget_link(x);
                hand_link(look, tray, SELF, x, Party::State);
                tray.way(SELF, tag::OTHER, WayAct::Toll { link: x, toll: [Price(0); 2] });
            }
            return true;
        }
        self.close_line(look, tray, &line, Said::new("building.closed.no_traffic").with(Arg::Coin(Coin::from_f64(brings))).with(Arg::Coin(Coin::from_f64(costs))), true);
        true
    }

    /// Pounds that a company has laid out on one of its lines, first track and second: of all that it has laid out the part that this line is of all its ways, by their length.
    fn laid_out_on(&self, look: &Look, owner: Party, line: &[LinkId]) -> Option<f64> {
        let c = self.companies.iter().find(|c| c.party() == owner)?;
        let long = |of: &[LinkId]| of.iter().map(|x| look.ways.links[*x].length_m).sum::<f64>();
        Some(c.laid_out * long(line) / long(&pieces_of(look, owner)).max(1.0))
    }

    fn set_toll(&self, tray: &mut Tray, link: LinkId, l: &Link, toll: [Price; 2]) {
        if toll != l.toll { tray.way(SELF, tag::OTHER, WayAct::Toll { link, toll }); }
    }

    /// What the owner of a line between two towns would better ask of loads and of travellers. An
    /// owner whose tolls bring something feels his way (None). But if everybody goes by another way,
    /// he can see what that costs them, and asks so much that they gain by coming back; and if
    /// they come although nobody thought they would, he begins to ask something. If hardly anybody goes
    /// from the one town to the other by any way, though his would be the best, it is he who is too dear for
    /// what waits there: goods that are cheap in the one and dear in the other, but not by so much. He counted
    /// them when he drew his line, and asks what brings most from them.
    pub(crate) fn asks_anew(&self, look: &Look, town: TownId, id: LinkId, l: &Link) -> [Option<Price>; 2] {
        let none = [None, None];
        let Some([a, b]) = self.link_towns.get(&id).copied() else { return none };
        if a == b { return self.asks_a_works(look, town, id, l); }
        let (Some(k), Some(rate), Some(case)) = (look.facts.way_kinds.get(l.kind), roads::rate(look, town, l.kind), traffic::case(look, &self.traffic, a, b)) else { return none };
        // What goes by wire or pipe is on no cart's way from town to town, and what a cart costs is
        // nothing to it. It comes as long as something passes, and what it would pay is the gap
        // between the prices in the two towns.
        let by_line = matches!(k.medium, Medium::Pipe | Medium::Wire);
        let (case, loads) = self.loads(look, k.medium, a, b, case);
        // All pieces of the line, wherever others have joined it.
        let all: Vec<&Link> = self.link_towns.iter().filter(|(x, t)| **t == [a, b] && self.of_link.get(x) == self.of_link.get(&id)).filter_map(|(x, _)| look.ways.links.get(*x)).filter(|l| l.closed.is_none()).collect();
        let km = all.iter().map(|l| l.length_m).sum::<f64>() / 1000.0;
        if km <= 0.0 { return none; }
        let climb = all.iter().map(|l| (l.climb_m[0] + l.climb_m[1]) as f64 / 2.0).sum::<f64>();
        // The rest of the journey may go over the rails of others.
        let stops = [a, b].map(|t| self.stops_in(t, k.medium).min_by(|x, y| x.spot.far(l.line.0[0]).total_cmp(&y.spot.far(l.line.0[0]))).map(|s| s.spot));
        let (rest, tolls) = match (stops, by_line) {
            ([Some(x), Some(y)], false) => { let end = |t: Spot| all.iter().flat_map(|l| [l.line.0.first(), l.line.0.last()]).flatten().copied().min_by(|p, q| p.far(t).total_cmp(&q.far(t))).unwrap_or(t); promote::rest_from([end(x), end(y)], look, k, [x, y]) }
            _ => (0.0, [0.0; 2]),
        };
        let mut own = traffic::with_ends(look, town, &rate, k.medium, km + rest, climb, case.hour, [Some(1.0); 2]);
        let (among_km, held) = (all.iter().map(|l| l.among_km()).sum::<f64>(), rate.among(case.hour));
        for i in 0..2 { own.pays[i] += tolls[i] + held[i] * among_km; }
        // Whoever would go by it has to have heard of it.
        let new = look.day - l.opened < HEARD_OF;
        let comes = |r: Option<&Option<ways::Route>>| new && r.and_then(Option::as_ref).is_some_and(|r| r.links.iter().any(|(x, _)| self.link_towns.get(x) == Some(&[a, b]) && self.of_link.get(x) == self.of_link.get(&id)));
        let routes = look.board.routes.get(a);
        // Those from further off count as well, for whom it is only a part of the way.
        let passes = [l.tonnes[0] + l.tonnes[1], l.people[0] + l.people[1]].map(|n| n > COMES);
        let come = if by_line { [l.tonnes[0] + l.tonnes[1] > 0.0, true] } else { [passes[0] || comes(routes.and_then(|r| r.loads.get(b))), passes[1] || comes(routes.and_then(|r| r.people.get(b)))] };
        let best = traffic::takings(look, &case, own, km, &loads).toll;
        [0, 1].map(|i| {
            if !come[i] {
                Some(asks_less(best[i], l.toll[i]))
            } else if l.toll[i].0 == 0 && own.pays[i].is_finite() {
                // A tenth of what the journey costs him, to begin with.
                Some(Price::from_f64(own.pays[i] / km * 0.1))
            } else {
                None
            }
        })
    }

    /// The same for a branch into the yard of a works: what the works pays for a tonne by the way that its
    /// carts take now, and what it would pay by the branch.
    fn asks_a_works(&self, look: &Look, town: TownId, id: LinkId, l: &Link) -> [Option<Price>; 2] {
        let none = [None, None];
        let (Some(k), Some(rate)) = (look.facts.way_kinds.get(l.kind), roads::rate(look, town, l.kind)) else { return none };
        let line = line_of(look, id);
        let ends: Vec<Spot> = line.iter().filter_map(|x| look.ways.links.get(*x)).flat_map(|l| [l.line.0.first(), l.line.0.last()]).flatten().copied().collect();
        let gate = |w: &board::WorksLine| w.site.and_then(|s| look.land.sites.get(s)).filter(|s| s.gone.is_none()).map(|s| s.gate);
        let served = look.board.works.iter().filter_map(|(_, w)| { let g = gate(w)?; ends.iter().any(|e| e.far(g) < AT_THE_GATE_M).then_some((w, g)) }).filter_map(|(w, g)| Some((promote::by_the_gate(look, w)?, w, g))).max_by(|a, b| a.0[0].total_cmp(&b.0[0]));
        let Some(([tonnes, coin], w, gate)) = served else { return none };
        let Some(middle) = look.board.towns.get(w.town).map(|t| t.middle) else { return none };
        let Some(route) = look.ways.route(look.land, gate, middle, &look.board.rates, facts::Travels::Loose, look.facts) else { return none };
        // It comes, or somebody else does, and its owner feels his way.
        let comes = l.tonnes[0] + l.tonnes[1] > COMES || route.links.iter().any(|(x, _)| line.contains(x));
        if comes { return if l.toll[0].0 == 0 { [Some(Price::from_f64(rate.tonne_km * 0.5)), None] } else { none }; }
        let km = line.iter().filter_map(|x| look.ways.links.get(*x)).map(|l| l.length_m).sum::<f64>() / 1000.0;
        let climb = line.iter().filter_map(|x| look.ways.links.get(*x)).map(|l| (l.climb_m[0] + l.climb_m[1]) as f64 / 2.0).sum::<f64>();
        let stop = self.stops_in(w.town, k.medium).map(|s| s.spot).min_by(|x, y| x.far(gate).total_cmp(&y.far(gate)));
        let (rest, tolls) = match stop {
            Some(s) => { let end = ends.iter().copied().min_by(|p, q| p.far(s).total_cmp(&q.far(s))).unwrap_or(s); promote::rest_from([gate, end], look, k, [gate, s]) }
            None => (0.0, [0.0; 2]),
        };
        // At the station it is put on a cart, and goes on as whatever comes from there does.
        let from_there = stop.and_then(|s| look.ways.route(look.land, s, middle, &look.board.rates, facts::Travels::Loose, look.facts)).map_or(0.0, |r| r.tonne);
        let mut own = traffic::with_ends(look, town, &rate, k.medium, km + rest, climb, 0.0, [None; 2]);
        own.pays[0] += tolls[0] + from_there;
        let case = Case { tonnes, people: 0.0, worth_t: coin / tonnes, now: [route.tonne, 0.0], hours: 0.0, hour: 0.0 };
        let best = traffic::takings(look, &case, own, km.max(0.001), &Loads::only(look, &case)).toll[0];
        [Some(asks_less(best, l.toll[0])), None]
    }

    /// Its toll was reckoned when the line was planned, and by the time it opens carting may cost half as
    /// much or twice. Whoever has a line on which nobody goes sees that from his window, and does not
    /// wait for the end of the year: he asks what people would pay today. Where they come he leaves it
    /// to his yearly look.
    pub(crate) fn look_who_comes(&mut self, look: &Look, tray: &mut Tray, i: usize) {
        for id in &self.companies[i].links {
            let Some(l) = look.ways.links.get(*id).filter(|l| l.closed.is_none()) else { continue };
            let Some(town) = l.line.at(l.length_m / 2.0).and_then(|m| town_near(look, m.0)) else { continue };
            let toll = best_toll(self.asks_anew(look, town, *id, l), l);
            let t = self.tolling.entry(*id).or_default();
            if toll == l.toll || t.asked.is_some_and(|d| look.day - d < HEARD_OF) { continue; }
            t.asked = Some(look.day);
            tray.way(SELF, tag::OTHER, WayAct::Toll { link: *id, toll });
        }
    }

    /// Takes a link up: the net first, then its ground, which stays with whoever held it.
    /// False when it is not there any more.
    pub(crate) fn close_link(&mut self, look: &Look, tray: &mut Tray, id: LinkId, why: Said) -> bool { self.close_line(look, tray, &[id], why, false) }

    /// The same for all pieces of a line. One that is only `left` keeps its bed, for whoever goes there on
    /// foot.
    pub(crate) fn close_line(&mut self, look: &Look, tray: &mut Tray, line: &[LinkId], why: Said, left: bool) -> bool {
        let line: Vec<LinkId> = line.iter().copied().filter(|l| look.ways.links.get(*l).is_some_and(|l| l.closed.is_none())).collect();
        // The longest of its pieces speaks for all.
        let Some((id, l)) = line.iter().map(|id| (*id, &look.ways.links[*id])).max_by(|a, b| a.1.length_m.total_cmp(&b.1.length_m).then(b.0.cmp(&a.0))) else { return false };
        for x in &line {
            tray.way(SELF, tag::OTHER, if left { WayAct::Leave { link: *x } } else { WayAct::Close { link: *x } });
            for site in ground_of(look, *x) { tray.ground(SELF, tag::OTHER, GroundAct::Leave { site, to: (Use::Idle, l.owner) }); }
            self.forget_link(*x);
        }
        let length_m: f64 = line.iter().map(|x| look.ways.links[*x].length_m).sum();
        let mut of = vec![Thing::Link(id), Thing::WayKind(l.kind)];
        if let Some(t) = line.iter().find_map(|x| self.link_towns.get(x)) { of.extend(t.map(Thing::Town)); }
        tray.tell(Happening {
            day: look.day,
            what: What::WayClosed,
            of,
            at: l.line.at(l.length_m / 2.0).map(|a| a.0),
            said: Said::new("building.told.closed").with(Arg::WayKind(l.kind)).with(Arg::Number(length_m / 1000.0, Unit::Kilometres)),
            because: Some(why),
            weight: (length_m / 10_000.0) as f32,
        });
        true
    }

    pub(crate) fn forget_link(&mut self, id: LinkId) {
        self.tolling.remove(&id);
        self.behind.remove(&Minded::Link(id));
        self.costs_a_year.remove(&id);
        for c in &mut self.companies { c.links.retain(|l| *l != id); }
    }

    /// Where a ford or a ferry holds everybody up, a bridge from bank to bank. The rest of
    /// the road stays as it is.
    fn bridge_it(&mut self, look: &Look, tray: &mut Tray, town: TownId, id: LinkId, l: &Link, kind: &WayKind) -> bool {
        // From dry ground to dry ground, with both its sides, and as far up each bank as its foot takes, or to where the road forks on the bank before that. Where it joins
        // another in the water there is no bank to build it from, and the next ford on it is looked at.
        let is_dry = |m: f64, sides: &[f64]| l.line.at(m).is_some_and(|(s, along)| sides.iter().all(|k| look.land.wet(s.step(along + maths::PI / 2.0, k * kind.wide_m)) == Some(land::Wet::Dry)));
        let bank = |from: f64, out: f64| {
            let end = if out < 0.0 { 0.0 } else { l.length_m };
            let dry = (0..).map(|k| from + out * k as f64).take_while(|m| (end - m) * out >= 0.0).find(|m| is_dry(*m, &[-0.5, 0.0, 0.5]));
            dry.map(|m| (m + out * look.given(&ways::ABUT_M)).clamp(0.0, l.length_m)).or_else(|| is_dry(end, &[0.0]).then_some(end))
        };
        let mut wets = l.pieces.iter().filter(|p| matches!(p.what, PieceWhat::Ford | PieceWhat::Ferry));
        let Some((wet, from, to)) = wets.find_map(|p| Some((p, bank(p.from_m as f64, -1.0)?, bank(p.to_m as f64, 1.0)?))) else { return false };
        let Some(rate) = roads::rate(look, town, l.kind) else { return false };
        // Waiting for the boat, or taking the shoes off; and a load is handed over.
        let hour = roads::travellers_hour(look, town);
        let case = case_of(look, town, l, [0.0; 2]);
        let saves = case.tonnes * rate.tonne_load * look.given(&given::FERRY_LOAD) + case.people * hour * look.given(&given::FERRY_WAIT);
        let years = maths::annuity(self.patience_of(look, town, l), look.given(&given::RECKONS));
        let (Some((a, _)), Some((b, _))) = (l.line.at(from), l.line.at(to)) else { return false };
        // A track may have wound through the water.
        let long = a.far(b);
        let Some(build) = cost::bridge_for(look, town, kind, long, wet.high_m.max(3.0) as f64) else { return false };
        let least = look.facts.builds.get(build).map_or(0.0, |b| b.sizes[0]);
        let metres = long.max(least);
        if long < 5.0 { return false; }
        // Straight from the one to the other. The ford serves until it is open.
        let course = Line(vec![a, b]);
        // Where somebody takes a toll he pays by what he can ask on his bridge beside it, and not by what is left to those who go over it.
        let asks = is_private(l.owner).then(|| asks_on_a_bridge(look, l, &rate, &case, wet.what, course.length_m()));
        let worth = match asks {
            Some((tolls, _)) => tolls - bill::wear(look, town, build, metres, true, look.given(&cost::WAITING)).map_or(0.0, |w| price_of(look, town, &w)),
            None => saves,
        };
        if worth * years < cost::build(look, town, build, metres).map_or(f64::INFINITY, |b| b.coin) { return false; }
        let (up, down) = (look.land.height(a), look.land.height(b));
        // Whose fields its two ends take. The road it leaves is no hindrance to it.
        let mut clears = look.land.clears(&course.strip(kind.wide_m));
        clears.retain(|c| !matches!(c, Clears::Site(s) if matches!(look.land.sites[*s].what, SiteUse::Way(_))));
        let line = LinePlan {
            kind: l.kind,
            level_m: vec![up, down],
            pieces: vec![Piece { what: PieceWhat::Bridge, from_m: 0.0, to_m: metres as f32, high_m: wet.high_m.max(3.0), material: None, by: (Some(build) != kind.bridge).then_some(build) }],
            length_m: course.length_m(),
            line: course,
            climb_m: [(down - up).max(0.0), (up - down).max(0.0)],
            work: GroundWork { clears, ..GroundWork::default() },
            on: Vec::new(),
            in_place: false,
            via: Vec::new(),
            guess: 0.0,
        };
        let why = Said::new("building.line.bridge").with(Arg::WayKind(l.kind)).with(Arg::Number(case.people / rate::YEAR, Unit::Count)).with(Arg::Number(case.tonnes, Unit::Tonnes));
        match asks {
            Some((_, toll)) => self.pay_as_owner(look, tray, town, line, l.lanes, [a, b], worth, Some(id), l.owner, toll, why),
            None => self.pay_for_road(look, tray, town, line, l.lanes, [a, b], saves, Some(id), why),
        }
    }

    /// A better surface where the road lies, or another track beside the one that is full: for
    /// all of it, from one town or fork to the next.
    #[allow(clippy::too_many_arguments)]
    fn better_it(&mut self, look: &Look, tray: &mut Tray, town: TownId, id: LinkId, l: &Link, kind: &WayKind) {
        let chain = stretch::along(look, id);
        let Some(best) = self.best_better(look, town, &chain, l) else { return };
        let Some(mut line) = stretch::in_place(look, &chain, best.to) else { return };
        line.guess = best.cost;
        // The next link of the same road has its look on another day.
        if chain.iter().any(|(l, _)| self.is_under_work(look, *l)) { return; }
        let (Some(a), Some(b)) = (line.line.0.first(), line.line.0.last()) else { return };
        let ends = [*a, *b];
        let word = if best.to == l.kind { "building.line.wider" } else { "building.line.better" };
        let why = Said::new(word).with(Arg::WayKind(best.to)).with(Arg::Coin(Coin::from_f64(best.saves)));
        let towns = self.link_towns.get(&id).copied().unwrap_or([town, town]);
        let reckons = Reckons { grows: 0.0, patience: look.given(&cost::WAITING), beside: 0.0, uses: [0.0; 2] };
        let worth = |a_year: f64| cost::Hope { a_year: ByYear::of(a_year), grows: 0.0, years: look.given(&given::RECKONS), wait: 1.0, scrap: 0.0, patience: reckons.patience }.worth();
        if kind.medium != Medium::Road || is_private(l.owner) {
            // Its own owner's business, and its own tolls'.
            let (gains, toll) = (best.gains, best.toll);
            if self.pay_as_owner(look, tray, town, line.clone(), best.lanes, ends, gains, None, l.owner, toll, why.clone()) { return; }
            // What it takes in goes to its owners every quarter, so it seldom has the coin for a
            // second track by itself. Then it asks for it, as it did for the first.
            let Party::Project(company) = l.owner else { return };
            if gains <= 0.0 || !self.companies.iter().any(|c| c.id == company) { return; }
            let Some((cost, _, weeks)) = whole_cost(look, town, &line, best.lanes, ends).filter(|c| worth(gains) > c.0) else { return };
            let leg = Leg { towns, ends, line, lanes: best.lanes, also: Vec::new(), cost, first: cost, engines: Vec::new(), upkeep: 0.0, weeks, a_year: gains, toll, instead_of: None, reckons, gains: None };
            self.undertake(look, Venture { home: town, medium: kind.medium, leg, later: Vec::new(), why, by: Some(company) }, tray);
            return;
        }
        // Where the parish cannot, a company may lay the whole road for a toll. It is founded for a
        // road from town to town or to a pit, and never for one stretch of it (`promote`).
        self.pay_for_road(look, tray, town, line, best.lanes, ends, best.saves, None, why);
    }

    /// What whoever would pay for work on a link asks for waiting.
    fn patience_of(&self, look: &Look, town: TownId, l: &Link) -> f64 {
        let who = match l.owner {
            Party::Nobody | Party::Farms(_) => payers(look, town).first().map_or(l.owner, |p| p.0),
            other => other,
        };
        cost::patience_of(look, who)
    }

    /// What would be the best thing to do to a road where it lies, if anything pays: a better
    /// kind, or another lane of the same. All of it is reckoned by what a load and a traveller
    /// pay for going along it, and a full road is dearer to go on by as much as the ways say.
    pub(crate) fn best_better(&self, look: &Look, town: TownId, chain: &[(LinkId, bool)], l: &Link) -> Option<Better> {
        let links: Vec<(LinkId, &Link)> = chain.iter().map(|(id, _)| (*id, &look.ways.links[*id])).collect();
        let metres: f64 = links.iter().map(|(_, l)| l.length_m).sum();
        let (km, climb) = (metres / 1000.0, links.iter().map(|(_, l)| (l.climb_m[0] + l.climb_m[1]) as f64 / 2.0).sum::<f64>());
        let mean = |of: &dyn Fn(LinkId, &Link) -> f64| links.iter().map(|(id, l)| of(*id, l) * l.length_m).sum::<f64>() / metres.max(1.0);
        let hour = roads::travellers_hour(look, town);
        let rate = roads::rate(look, town, l.kind)?;
        // Between the houses nobody gets on any faster for a better surface.
        let among_km = links.iter().map(|(_, l)| l.among_km()).sum::<f64>();
        let street = |r: &ways::Rate| (r.among(hour).map(|x| x * among_km), r.hours_among * among_km);
        let (held, held_hours) = street(&rate);
        let now = roads::over(&rate, km, climb, hour);
        // Where no goods go at all yet (a path), they go on somebody's back. And nobody pays more on
        // a road that is choked than it takes to go beside it, over open ground.
        let open = &look.board.rates.open;
        let beside = [open.tonne_km * km + open.tonne_m_up * climb, open.person(hour) * km];
        let now = [0, 1].map(|i| now[i].min(beside[i]));
        let full = mean(&|id, _| look.ways.full_as(id, l.kind, l.lanes, rate.carrier));
        let slow = ways::Ways::slowed(full);
        let case = Case {
            tonnes: mean(&|_, l| l.a_day()[0]) * rate::YEAR,
            people: mean(&|_, l| l.a_day()[1]) * rate::YEAR,
            worth_t: now[0] * 4.0,
            now: [0, 1].map(|i| (now[i] * slow + held[i]).min(beside[i].max(now[i] + held[i]))),
            hours: rate.hours_km * km * slow + held_hours,
            hour,
        };
        let patience = self.patience_of(look, town, l);
        let is_owners = is_private(l.owner);
        let hope = |a_year: f64| cost::Hope { a_year: ByYear::of(a_year), grows: 0.0, years: look.given(&given::RECKONS), wait: 0.5, scrap: 0.0, patience }.worth();
        let keeps = |k: &WayKind| keeps_a_year(look, town, k) * metres;
        let old = look.facts.way_kinds.get(l.kind)?;
        let mut best: Option<Better> = None;
        // What a load pays now and would pay then is told without the toll. So all that the best toll says is what can be asked on top of the one that is asked already: until 1 January 2027
        // that stood for all of it where a better kind was thought of, and no owner of a railway ever found that wires over it would pay.
        let mut weigh = |to: WayKindId, lanes: u8, cost: f64, t: traffic::Takings, more: f64| {
            let saves = t.saves - more;
            let gains = if is_owners { t.tolls - more } else { saves };
            let toll = [0, 1].map(|i| Price::from_f64(mean(&|_, l| l.toll[i].to_f64()) + if is_owners { t.toll[i] } else { 0.0 }));
            let net = hope(gains) - cost;
            if net > 0.0 && best.as_ref().is_none_or(|x| net > x.net) { best = Some(Better { to, lanes, cost, saves, gains, toll, net }) }
        };

        for (to, k) in roads::known_kinds(look, town) {
            if !k.betters.contains(&l.kind) || stretch::steepest(look, chain) > k.steepest * 1.5 { continue; }
            let Some(rate) = roads::rate(look, town, to) else { continue };
            let then = ways::Ways::slowed(mean(&|id, _| look.ways.full_as(id, to, l.lanes, rate.carrier)));
            let new = roads::over(&rate, km, climb, hour);
            let (held, held_hours) = street(&rate);
            let goes = Goes { pays: [0, 1].map(|i| (new[i] * then + held[i]).min(beside[i].max(new[i] + held[i]))), hours: rate.hours_km * km * then + held_hours };
            let t = traffic::takings(look, &case, goes, km, &Loads::only(look, &case));
            if t.saves <= 0.0 { continue; }
            let Some(cost) = surface(look, town, k, Some(old), metres, l.lanes) else { continue };
            let lanes = l.lanes.max(1) as f64;
            // A track that only wheels keep costs nobody anything.
            let keeps_old = if old.worn { 0.0 } else { keeps(old) * lanes };
            weigh(to, l.lanes, cost, t, (keeps(k) * lanes - keeps_old).max(0.0));
        }
        if full > look.given(&given::FULL) && l.lanes < u8::MAX {
            if let Some(cost) = surface(look, town, old, None, metres, 1) {
                // With another lane beside it nobody waits so long for the one in front.
                let then = ways::Ways::slowed(mean(&|id, _| look.ways.full_as(id, l.kind, l.lanes + 1, rate.carrier)));
                let goes = Goes { pays: [0, 1].map(|i| (now[i] * then + held[i]).min(beside[i].max(now[i] + held[i]))), hours: rate.hours_km * km * then + held_hours };
                let t = traffic::takings(look, &case, goes, km, &Loads::only(look, &case));
                weigh(l.kind, l.lanes + 1, cost, t, if old.worn { 0.0 } else { keeps(old) });
            }
        }
        best
    }

    /// A public road is paid for by whoever the law says: the parish out of its own purse,
    /// or the county. False when nobody has the coin.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn pay_for_road(&mut self, look: &Look, tray: &mut Tray, town: TownId, line: LinePlan, lanes: u8, ends: [Spot; 2], saves: f64, instead_of: Option<LinkId>, why: Said) -> bool {
        for (who, purse) in payers(look, town) {
            // One after another. A council that puts a part into each of ten roads and waits for ten
            // lenders has ten plans and no road.
            if self.live.iter().any(|p| p.plan.for_whom == who && p.wants_coin()) { continue; }
            let what = ProjectWhat::Way { line: Box::new(line.clone()), lanes, ends };
            let mut plan = Plan { for_whom: who, purse, town, what, plot: None, cost: Coin::NONE, a_year: ByYear::NONE, own: Coin::NONE, why: why.clone() };
            // Whose fields it takes is found by walking all of it. What the work alone comes to is known
            // at once, and mostly that is more than there is.
            let (part, least) = puts(look, who);
            let has = prices::may_spend(look, who, purse).share(part);
            let Some(bare) = begin::draw(look, town, &plan, &[]) else { return false };
            if has.to_f64() < bare.coin * least { continue; }
            let Some((cost, _, _)) = begin::whole_cost(look, &plan, &[]) else { return false };
            let own = Coin::from_f64(cost).min(has);
            if own.to_f64() < cost * least { continue; }
            plan.cost = Coin::from_f64(cost);
            plan.own = own;
            // Nobody takes it in, but everybody saves it, and the payer speaks for all.
            plan.a_year = ByYear::of(saves).kept();
            self.begin(look, plan, begin::Extra { instead_of, ..begin::Extra::default() }, tray);
            return true;
        }
        false
    }

    /// Whoever takes the tolls pays, if it is worth it to them.
    #[allow(clippy::too_many_arguments)]
    fn pay_as_owner(&mut self, look: &Look, tray: &mut Tray, town: TownId, line: LinePlan, lanes: u8, ends: [Spot; 2], gains: f64, instead_of: Option<LinkId>, owner: Party, toll: [Price; 2], why: Said) -> bool {
        if gains <= 0.0 { return false; }
        let Some(purse) = prices::purse_of(look.books, owner, town) else { return false };
        let what = ProjectWhat::Way { line: Box::new(line), lanes, ends };
        let mut plan = Plan { for_whom: owner, purse, town, what, plot: None, cost: Coin::NONE, a_year: ByYear::of(gains).kept(), own: Coin::NONE, why };
        let Some((cost, _, _)) = begin::whole_cost(look, &plan, &[]) else { return false };
        let own = Coin::from_f64(cost).min(prices::may_spend(look, owner, purse).share(look.given(&given::LINE_PUTS)));
        if own.to_f64() < cost * look.given(&given::OWNERS_PUT) { return false; }
        plan.cost = Coin::from_f64(cost);
        plan.own = own;
        self.begin(look, plan, begin::Extra { toll, instead_of, ..begin::Extra::default() }, tray).is_some()
    }
}

/// What the owner of a road can ask for a bridge of so many metres in the place of a ford or a ferry: pounds a year on top of what the road brings him, and the toll on the bridge with
/// that of the road in it. It is less than what the water costs those who go there as they choose their way (`PieceWhat::waits_km`), or they would go round.
fn asks_on_a_bridge(look: &Look, l: &Link, rate: &ways::Rate, case: &Case, wet: PieceWhat, metres: f64) -> (f64, [Price; 2]) {
    let goes = |km: f64| Goes { pays: roads::over(rate, km, (l.climb_m[0] + l.climb_m[1]) as f64 / 2.0, case.hour), hours: rate.hours_km * km };
    let km = l.length_m / 1000.0;
    let now = goes(km + wet.waits_km());
    let case = Case { now: now.pays, worth_t: now.pays[0] * 4.0, hours: now.hours, ..*case };
    let t = traffic::takings(look, &case, goes(km), metres / 1000.0, &Loads::only(look, &case));
    (t.tolls, [0, 1].map(|i| Price::from_f64(l.toll[i].to_f64() + t.toll[i])))
}

/// Pounds for a line without stations, with the ground it still needs, pounds a year to keep it, and weeks
/// to lay it.
pub fn whole_cost(look: &Look, town: TownId, line: &LinePlan, lanes: u8, ends: [Spot; 2]) -> Option<(f64, f64, f64)> {
    let what = ProjectWhat::Way { line: Box::new(line.clone()), lanes, ends };
    let plan = Plan { for_whom: Party::Nobody, purse: PurseId(0), town, what, plot: None, cost: Coin::NONE, a_year: ByYear::NONE, own: Coin::NONE, why: Said::new("building.line.better") };
    begin::whole_cost(look, &plan, &[])
}

/// Does a new line lie where a link lay that the player has closed?
fn runs_over(look: &Look, plan: &LinePlan, id: LinkId) -> bool {
    const BESIDE_M: f64 = 60.0;
    let medium = |k: WayKindId| look.facts.way_kinds.get(k).map(|k| k.medium);
    let beside = |s: Spot| plan.line.nearest(s).is_some_and(|n| n.2 < BESIDE_M);
    look.ways.links.get(id).is_some_and(|l| medium(l.kind) == medium(plan.kind) && [0.25, 0.5, 0.75].iter().all(|t| l.line.at(l.length_m * t).is_some_and(|s| beside(s.0))))
}

impl Building {
    /// What the player has closed stays closed until the player opens it (treaty 43).
    pub(crate) fn is_shut(&self, look: &Look, plan: &LinePlan) -> bool { self.shut.iter().any(|id| runs_over(look, plan, *id)) }
    /// The player lays a way there again.
    pub(crate) fn open_again(&mut self, look: &Look, plan: &LinePlan) { self.shut.retain(|id| !runs_over(look, plan, *id)); }
}

/// Pounds to lay a surface of a kind on so much of a line that is there, less what lies there
/// of an old one that serves the new as well.
pub fn surface(look: &Look, town: TownId, kind: &WayKind, old: Option<&WayKind>, metres: f64, lanes: u8) -> Option<f64> {
    let mut all = 0.0;
    for (b, n) in &kind.metre {
        let lies = old.and_then(|o| o.metre.iter().find(|m| m.0 == *b)).map_or(0.0, |m| m.1);
        if *n > lies { all += cost::build(look, town, *b, (n - lies) * metres * lanes.max(1) as f64)?.coin; }
    }
    Some(all)
}

pub fn price_of(look: &Look, town: TownId, s: &bill::Stage) -> f64 {
    let goods: f64 = s.goods.iter().map(|(g, n)| prices::good(look, town, *g).unwrap_or(0.0) * n).sum();
    goods + s.hours.iter().map(|(t, h)| prices::hour(look, town, *t) * h).sum::<f64>()
}

fn finite(x: f64) -> f64 { if x.is_finite() { x.max(0.0) } else { 0.0 } }

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::Small;

    /// Ten tonnes a day go all the way, and ninety more go only as far as the old line leads. These go on by the new one.
    #[test]
    fn whoever_goes_only_a_part_of_the_way_is_not_lost_to_the_new_line() {
        let mut small = Small::default();
        let kind = |name: &str, betters: Vec<WayKindId>| WayKind { key: key_of(name), name: name.to_string(), medium: Medium::Rail, wide_m: 10.0, steepest: 0.03, tightest_m: 300.0, metre: Vec::new(), bridge: None, wider: Vec::new(), viaduct: None, tunnel: None, lock: None, ferry: None, rope: None, deepest_cut_m: 0.0, carriers: Vec::new(), worn: false, fades_years: 0.0, betters, knows: Vec::new() };
        let old = small.facts.way_kinds.add(kind("old", Vec::new()));
        let new = small.facts.way_kinds.add(kind("new", vec![old]));
        let spots = [Spot::new(0, 0), Spot::new(1_000_000, 0)];
        let plan = |kind: WayKindId, on: Vec<LinkId>| LinePlan { kind, line: Line(spots.to_vec()), level_m: vec![0.0; 2], pieces: Vec::new(), length_m: spots[0].far(spots[1]), climb_m: [0.0; 2], work: GroundWork::default(), on, in_place: false, via: Vec::new(), guess: 0.0 };
        let ends = spots.map(|at| match small.ways.act(WayAct::Node { at, what: NodeWhat::Landing }, Day(0)) { Ok(ways::WayDone::Node(n)) => n, x => panic!("{x:?}") });
        let id = match small.ways.act(WayAct::Open { plan: Box::new(plan(old, Vec::new())), ends, owner: Party::Project(ProjectId(1)), lanes: 1 }, Day(0)) { Ok(ways::WayDone::Link(l)) => l, x => panic!("{x:?}") };
        small.ways.links[id].carries([100.0, 0.0], [0.0; 2]);
        small.ways.links[id].toll = [Price::from_f64(0.01), Price::default()];
        let whole = income(&small.look(0), id);
        let leaves = |tonnes: f64, of: WayKindId| leaves_now(&small.look(0), TownId(0), &plan(of, vec![id]), [tonnes * rate::YEAR, 0.0]);
        assert!(whole > 0.0 && (leaves(10.0, new) - whole / 10.0).abs() < 1e-6 * whole);
        assert!((leaves(500.0, new) - whole).abs() < 1e-6 * whole, "and nobody loses more than all of it");
        assert_eq!(leaves(10.0, old), 0.0, "a line of the same kind goes over it and takes nobody's place");

        // Were it a road with a ferry, its company would ask for a bridge less than the boat costs those who go there, and not have all that they save.
        let (look, l) = (small.look(0), &small.ways.links[id]);
        let rate = ways::Rate { tonne_km: 0.05, hours_km: 0.2, ..ways::Rate::default() };
        let case = Case { tonnes: 3650.0, people: 36_500.0, hour: 0.01, ..Case::default() };
        let (tolls, toll) = asks_on_a_bridge(&look, l, &rate, &case, PieceWhat::Ferry, 50.0);
        let waits = [rate.tonne_km, rate.person(case.hour)].map(|x| x * PieceWhat::Ferry.waits_km());
        let on_top = [0, 1].map(|i| (toll[i].to_f64() - l.toll[i].to_f64()) * 0.05);
        assert!((0..2).all(|i| on_top[i] > 0.0 && on_top[i] < waits[i]), "{on_top:?} of {waits:?}");
        assert!(tolls > 0.0 && tolls < case.tonnes * waits[0] + case.people * waits[1]);
    }
}
