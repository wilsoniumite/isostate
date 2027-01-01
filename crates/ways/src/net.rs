//! Nodes and links: putting them in, finding them by place, cutting them in two. Every
//! change of the net goes through here, so that whatever is worked out from it is put
//! right or thrown away at the same time.

use crate::boxes::Boxes;
use crate::given::*;
use crate::ice::Still;
use crate::kept::in_cm;
use crate::{Link, Node, NodeWhat, Piece, PieceWhat, SHUT, Water, Ways};
use base::*;
use facts::Medium;
use std::sync::{Arc, OnceLock};

/// Where nodes and links lie. Gone ones too: the past is asked about as well.
#[derive(Clone, Debug)]
pub(crate) struct Near {
    pub nodes: Boxes<NodeId>,
    pub links: Boxes<LinkId>,
    /// For each node the nearest of the spots strewn over open ground, and metres to it.
    pub home: Vec<Option<(u32, f32)>>,
}

/// The course of a way: its spots, the height at each, and what carries it.
#[derive(Clone, Debug, Default)]
pub(crate) struct Strip {
    pub line: Vec<Spot>,
    pub level: Vec<f32>,
    pub pieces: Vec<Piece>,
}

impl Strip {
    /// Metres from the beginning to each spot.
    pub fn alongs(&self) -> Vec<f64> { alongs(&self.line) }
    pub fn long(&self) -> f64 { self.line.windows(2).map(|w| w[0].far(w[1])).sum() }

    /// The spot so far along, and the height there.
    pub fn at(&self, along: &[f64], metres: f64) -> (Spot, f32) {
        let n = self.line.len();
        if n == 0 { return (Spot::default(), 0.0); }
        let k = along.partition_point(|a| *a <= metres).clamp(1, n.max(2) - 1);
        if n == 1 { return (self.line[0], self.level[0]); }
        let step = along[k] - along[k - 1];
        let t = if step > 0.0 { ((metres - along[k - 1]) / step).clamp(0.0, 1.0) } else { 0.0 };
        (self.line[k - 1].toward(self.line[k], t), in_cm(maths::lerp(self.level[k - 1] as f64, self.level[k] as f64, t)))
    }

    /// What lies between two places along it.
    pub fn part(&self, from: f64, to: f64) -> Strip { self.part_of(&self.alongs(), from, to) }

    /// The same for whoever cuts it into many and has its [`Strip::alongs`] at hand.
    pub fn part_of(&self, along: &[f64], from: f64, to: f64) -> Strip {
        const NIL: f64 = 0.02;
        let mut out = Strip::default();
        let mut put = |(s, z): (Spot, f32)| {
            if out.line.last() != Some(&s) {
                out.line.push(s);
                out.level.push(z);
            }
        };
        put(self.at(along, from));
        for i in along.partition_point(|a| *a <= from + NIL)..along.partition_point(|a| *a < to - NIL) { put((self.line[i], self.level[i])); }
        put(self.at(along, to));
        for p in &self.pieces {
            let (a, b) = ((p.from_m as f64).max(from), (p.to_m as f64).min(to));
            if b - a > 0.5 { out.pieces.push(Piece { from_m: (a - from) as f32, to_m: (b - from) as f32, ..*p }); }
        }
        out
    }

    /// Puts a piece over whatever carried it there.
    pub fn lay_over(&mut self, new: Piece) {
        let mut out = Vec::with_capacity(self.pieces.len() + 2);
        for p in &self.pieces {
            if p.from_m < new.from_m { out.push(Piece { to_m: p.to_m.min(new.from_m), ..*p }); }
            if p.to_m > new.to_m { out.push(Piece { from_m: p.from_m.max(new.to_m), ..*p }); }
        }
        out.push(new);
        out.sort_by(|a, b| a.from_m.total_cmp(&b.from_m));
        self.pieces = out;
    }

    /// The same way seen from its other end.
    pub fn turned(mut self) -> Strip {
        let long = self.long() as f32;
        self.line.reverse();
        self.level.reverse();
        self.pieces.reverse();
        for p in &mut self.pieces { (p.from_m, p.to_m) = ((long - p.to_m).max(0.0), long - p.from_m); }
        self
    }

    /// Brings the last spot, or the first, to where a node stands.
    pub fn reach(&mut self, node: Spot, first: bool) {
        let at = if first { self.line.first() } else { self.line.last() };
        let Some(at) = at.copied() else { return };
        if at == node { return; }
        let far = at.far(node);
        let high = if first { self.level[0] } else { self.level[self.level.len() - 1] };
        if far <= 2.0 && self.line.len() > 2 {
            let i = if first { 0 } else { self.line.len() - 1 };
            let had = self.long();
            self.line[i] = node;
            // What carries it is as much longer or shorter as the way is now.
            let more = (self.long() - had) as f32;
            if first {
                for p in &mut self.pieces { (p.from_m, p.to_m) = ((p.from_m + more).max(0.0), (p.to_m + more).max(0.0)); }
                if let Some(p) = self.pieces.first_mut() { p.from_m = 0.0; }
            } else if let Some(p) = self.pieces.last_mut() {
                p.to_m = (p.to_m + more).max(p.from_m);
            }
        } else if first {
            self.line.insert(0, node);
            self.level.insert(0, high);
            for p in &mut self.pieces {
                p.from_m += far as f32;
                p.to_m += far as f32;
            }
            // What was the beginning reaches back to the node.
            if let Some(p) = self.pieces.first_mut() { p.from_m = 0.0; }
        } else {
            self.line.push(node);
            self.level.push(high);
            if let Some(p) = self.pieces.last_mut() { p.to_m += far as f32; }
        }
    }

    /// Metres climbed from the first spot to the last, and coming back.
    pub fn climbs(&self) -> [f64; 2] {
        let (mut up, mut down) = (0.0, 0.0);
        for w in self.level.windows(2) {
            let rise = w[1] as f64 - w[0] as f64;
            if rise > 0.0 { up += rise } else { down -= rise }
        }
        [up, down]
    }

    pub fn highest(&self) -> Option<(Spot, f64)> {
        let k = (0..self.level.len()).max_by(|a, b| self.level[*a].total_cmp(&self.level[*b]).then(b.cmp(a)))?;
        Some((self.line[k], self.level[k] as f64))
    }
}

pub(crate) fn alongs(line: &[Spot]) -> Vec<f64> {
    let mut sum = 0.0;
    let mut out = Vec::with_capacity(line.len());
    for (i, s) in line.iter().enumerate() {
        if i > 0 { sum += line[i - 1].far(*s); }
        out.push(sum);
    }
    out
}

/// Shares out the climbs of a whole among its parts, each by the climbs of its own.
pub(crate) fn share_climb(whole: [f32; 2], parts: &[&Strip]) -> Vec<[f32; 2]> {
    let own: Vec<[f64; 2]> = parts.iter().map(|p| p.climbs()).collect();
    let long: Vec<f64> = parts.iter().map(|p| p.long()).collect();
    let (all, all_long) = ([own.iter().map(|o| o[0]).sum::<f64>(), own.iter().map(|o| o[1]).sum::<f64>()], long.iter().sum::<f64>());
    // On a canal every lock is passed both ways and both numbers are one; there the two
    // sums are taken together.
    let both = whole[0] == whole[1] && whole[0] > 0.0 && (all[0] + all[1] - whole[0] as f64).abs() < 0.05 * whole[0] as f64 + 0.5;
    own.iter()
        .zip(&long)
        .map(|(o, l)| {
            let share = |d: usize| {
                let (part, sum) = if both { (o[0] + o[1], all[0] + all[1]) } else { (o[d], all[d]) };
                let share = if sum > 0.0 { part / sum } else if all_long > 0.0 { l / all_long } else { 0.0 };
                (whole[d] as f64 * share) as f32
            };
            [share(0), share(1)]
        })
        .collect()
}

impl Link {
    /// Kilometres of it that run between houses.
    pub fn among_km(&self) -> f64 { self.among.iter().map(|p| (p[1] - p[0]) as f64).sum::<f64>() / 1000.0 }
    /// Metres of it that seem longer to whoever goes along than they are on the map, and how much longer.
    fn wider(&self) -> impl Iterator<Item = (f64, f64, f64)> + '_ { self.pieces.iter().filter(|p| p.what == PieceWhat::OpenSea).map(|p| (p.from_m as f64, p.to_m as f64, p.high_m as f64 - 1.0)) }
    /// Metres for whoever goes along it: those on the map, and more where the open sea was made wider ([`Ways::widen_sea`]).
    /// Whoever pays, sails or waits asks for this, and whoever draws it or looks for a spot on it for `length_m`.
    pub fn to_go_m(&self) -> f64 { self.wider().fold(self.length_m, |m, (from, to, more)| m + (to - from) * more) }
    /// Of all that it takes to go along it, the part between two places on it, in metres of the map.
    pub(crate) fn part_to_go(&self, a: f64, b: f64) -> f64 {
        let (lo, hi) = (a.min(b), a.max(b));
        self.wider().fold((a - b).abs(), |m, (from, to, more)| m + (to.min(hi) - from.max(lo)).max(0.0) * more) / self.to_go_m().max(1.0)
    }
    pub(crate) fn strip(&self) -> Strip {
        Strip { line: self.line.0.clone(), level: self.level_m.clone(), pieces: self.pieces.clone() }
    }
    pub(crate) fn lay(&mut self, s: Strip, climb: [f32; 2]) {
        self.length_m = s.long();
        self.line = Line(s.line);
        self.level_m = s.level.iter().map(|z| in_cm(*z as f64)).collect();
        self.pieces = s.pieces;
        self.climb_m = climb;
    }
    pub(crate) fn other_end(&self, node: NodeId) -> NodeId { if self.ends[0] == node { self.ends[1] } else { self.ends[0] } }
    /// Which part of its full loads a boat carries on it in a usual year.
    pub(crate) fn boats_a_year(&self) -> f64 {
        self.boats.iter().map(|b| *b as f64).sum::<f64>() / (12.0 * 255.0)
    }
    /// The same on the days on which there is no ice.
    fn boats_when_open(&self) -> f64 { self.water.map_or(1.0, |w| (self.boats_a_year() / w.open_a_year().max(0.01)).min(1.0)) }
    /// Tells it what water it is.
    pub(crate) fn lies_on(&mut self, water: Water) {
        for m in 0..12 { self.boats[m] = (water.open[m] as f64 * water.loads[m] as f64 / 255.0).round() as u8; }
        self.water = Some(water);
    }
    /// Can one count on it in every month of a usual year?
    pub(crate) fn goes_always(&self) -> bool { self.boats.iter().all(|b| *b as f64 >= ALWAYS_LOADS.value * 255.0) }
}

impl Ways {
    pub(crate) fn near(&self) -> &Near {
        self.near.get_or_init(|| {
            let mut near = Near { nodes: Boxes::new(2000.0), links: Boxes::new(2000.0), home: Vec::with_capacity(self.nodes.len()) };
            for (id, n) in self.nodes.iter() {
                near.nodes.put(n.at, id);
                near.home.push(self.home_of(n.at));
            }
            for (id, l) in self.links.iter() { near.links.put_line(&l.line.0, id); }
            Arc::new(near)
        })
    }

    fn home_of(&self, at: Spot) -> Option<(u32, f32)> { self.ground.spot_near(at).map(|(s, along)| (s, along as f32)) }

    fn put_near(&mut self, put: impl FnOnce(&mut Near)) {
        if let Some(near) = self.near.get_mut() { put(Arc::make_mut(near)); }
    }

    /// Whatever was worked out from how the links join has to be worked out again.
    pub(crate) fn joined_anew(&mut self) { self.pack = OnceLock::new(); }

    pub(crate) fn add_node(&mut self, at: Spot, what: NodeWhat, day: Day) -> NodeId {
        // Known by its place and its day, so that the same junction made in two histories is
        // the same, whatever else was built before it.
        let key = key_of("node").and(at.x as i64 as u64).and(at.y as i64 as u64).and(day.0 as i64 as u64);
        let id = self.nodes.add(Node { key, at, what, since: day, gone: None, links: Vec::new() });
        let home = self.home_of(at);
        self.put_near(|near| {
            near.nodes.put(at, id);
            near.home.push(home);
        });
        id
    }

    /// Joins a link to its two nodes.
    pub(crate) fn add_link(&mut self, link: Link) -> LinkId {
        let id = self.links.next_id();
        for e in link.ends { self.nodes[e].links.push(id); }
        self.put_near(|near| near.links.put_line(&link.line.0, id));
        self.links.add(link);
        let feels = self.feels(&self.links[id]);
        (self.links[id].felt, self.links[id].now) = (feels[0], feels[1]);
        self.joined_anew();
        id
    }

    /// A link as it is when it opens.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn new_link(&self, kind: WayKindId, ends: [NodeId; 2], strip: Strip, climb: [f32; 2], owner: Party, lanes: u8, day: Day) -> Link {
        let first = strip.line.first().copied().unwrap_or_default();
        let last = strip.line.last().copied().unwrap_or_default();
        let mut key = key_of("link").and(kind.0 as u64).and(day.0 as i64 as u64);
        for s in [first, last] { key = key.and(s.x as i64 as u64).and(s.y as i64 as u64); }
        let medium = self.kinds.get(kind).map(|k| k.medium);
        let middle = strip.line.get(strip.line.len() / 2).copied().unwrap_or_default();
        // Rivers, lakes and lanes at sea are told of their own water by whoever finds them (`water.rs`).
        let water = (medium == Some(Medium::Canal)).then(|| {
            let open = self.ground.open_at(middle);
            Water { reach: None, salt: false, deep_m: Still::Canal.deep_m() as f32, open, loads: [255; 12], today: 255, shut: None }
        });
        let locks = strip.pieces.iter().any(|p| p.what == crate::PieceWhat::Lock);
        let top_water = strip.highest().filter(|_| locks && medium == Some(Medium::Canal)).map(|(at, high)| self.ground.water_for(at, high) as f32);
        let mut link = Link {
            key,
            kind,
            ends,
            line: Line::default(),
            level_m: Vec::new(),
            pieces: Vec::new(),
            length_m: 0.0,
            climb_m: climb,
            owner,
            toll: [Price::default(); 2],
            opened: day,
            closed: None,
            lanes: lanes.max(1),
            sound: 1.0,
            tonnes: [0.0; 2],
            people: [0.0; 2],
            near: [0.0; 2],
            year: [0.0; 4],
            counted: 0,
            boats: water.map_or([255; 12], |w| w.open),
            water,
            top_water,
            felt: 1.0,
            now: 1.0,
            among: Vec::new(),
            became: None,
            was: Vec::new(),
            passed: [0.0; 4],
            passed_near: [0.0; 2],
        };
        link.lay(strip, climb);
        link
    }

    pub(crate) fn stands(&self, link: LinkId) -> bool { self.links.get(link).is_some_and(|l| l.closed.is_none()) }

    /// Puts a node into the middle of a link. The link keeps its name and is the first part
    /// from now on, so whoever lent on it or minds it still finds it; the second is new.
    /// It opened when the first did, so the past still shows the whole.
    pub(crate) fn cut(&mut self, id: LinkId, along: f64, node: Option<NodeId>, day: Day) -> (LinkId, NodeId) {
        let strip = self.links[id].strip();
        let long = strip.long();
        let along = along.clamp(0.0, long);
        let (spot, _) = strip.at(&strip.alongs(), along);
        let node = node.unwrap_or_else(|| self.add_node(spot, NodeWhat::Junction, day));
        let at = self.nodes[node].at;
        let (mut first, mut second) = (strip.part(0.0, along), strip.part(along, long));
        first.reach(at, false);
        second.reach(at, true);
        let climb = share_climb(self.links[id].climb_m, &[&first, &second]);
        let mut new = self.links[id].clone();
        let far_end = new.ends[1];
        new.key = key_of_second(new.key, at);
        new.ends = [node, far_end];
        let part = |from: f64, to: f64| -> Vec<[f32; 2]> {
            let cut = |p: &[f32; 2]| [(p[0] as f64).max(from) - from, (p[1] as f64).min(to) - from];
            self.links[id].among.iter().map(cut).filter(|p| p[1] - p[0] > 1.0).map(|p| [p[0] as f32, p[1] as f32]).collect()
        };
        let among = [part(0.0, along), part(along, long)];
        let [first_among, second_among] = among;
        new.among = second_among;
        new.lay(second, climb[1]);
        self.nodes[far_end].links.retain(|l| *l != id);
        let old = &mut self.links[id];
        old.ends[1] = node;
        old.among = first_among;
        old.lay(first, climb[0]);
        self.nodes[node].links.push(id);
        let new = self.add_link(new);
        self.note_feeling(id);
        (new, node)
    }

    /// The link that this one was cut off from ([`Ways::cut`]), which may be closed by now. None for one that was laid as it is.
    pub fn cut_from(&self, id: LinkId) -> Option<LinkId> {
        let l = self.links.get(id)?;
        let at = self.nodes[l.ends[0]].at;
        self.links.iter().take(id.index()).find(|(_, o)| key_of_second(o.key, at) == l.key).map(|o| o.0)
    }

    /// Closes a link. A junction at which nothing is left is one no longer.
    pub(crate) fn shut(&mut self, id: LinkId, became: Option<LinkId>, day: Day) {
        let l = &mut self.links[id];
        l.closed = Some(day);
        l.became = became;
        (l.passed, l.passed_near) = ([0.0; 4], [0.0; 2]);
        let ends = l.ends;
        for e in ends {
            let alone = !self.nodes[e].links.iter().any(|l| self.links[*l].closed.is_none());
            let n = &mut self.nodes[e];
            if alone && !matches!(n.what, NodeWhat::Town(_)) && n.gone.is_none() { n.gone = Some(day); }
        }
        self.joined_anew();
    }

    // ------------------------------------------------------------ how full, how rough

    /// Tonnes a day that a link passes, with a traveller counted for his share of a tonne.
    pub(crate) fn passes(&self, l: &Link, carrier: Option<u8>) -> f64 { self.passes_as(l, l.kind, l.lanes, carrier) }

    /// The same if it were of some kind and had so many lanes.
    fn passes_as(&self, l: &Link, kind: WayKindId, lanes: u8, carrier: Option<u8>) -> f64 {
        let Some(k) = self.kinds.get(kind) else { return f64::INFINITY };
        let c = carrier.or_else(|| self.carriers.get(kind).copied()).unwrap_or(k.first) as usize;
        let one = |list: &[f32]| list.get(c).or(list.get(k.first as usize)).copied().unwrap_or(0.0) as f64;
        // What passes is counted by the day, so it is the days without ice that count.
        let lanes = one(&k.fills) * lanes as f64 * l.boats_when_open();
        // Every boat that goes over the top takes a lock of water down on either side.
        let water = l.top_water.map_or(f64::INFINITY, |m3| m3 as f64 * 86_400.0 / (2.0 * LOCK_M3.value) * one(&k.carries));
        lanes.min(water)
    }

    pub(crate) fn fullness(&self, l: &Link, carrier: Option<u8>) -> f64 { Self::share_of(l, self.passes(l, carrier)) }
    /// How full it would be with what passes on it now, if it were of some kind and had so many
    /// lanes, with the best of the carriers that go on such a way.
    pub(crate) fn fullness_as(&self, l: &Link, kind: WayKindId, lanes: u8, carrier: Option<u8>) -> f64 { Self::share_of(l, self.passes_as(l, kind, lanes, carrier)) }

    fn share_of(l: &Link, most: f64) -> f64 {
        let load = (l.tonnes[0] + l.tonnes[1]) as f64 + PERSON_T.value * (l.people[0] + l.people[1]) as f64;
        if load <= 0.0 { 0.0 } else if most > 0.0 { load / most } else { f64::INFINITY }
    }

    /// How much farther a kilometre of a link is to a carrier than one of a new, empty way
    /// on which boats go all year: in the mean of a year, and today.
    ///
    /// A boat that lies in the ice for three months has to earn its year in nine, and one that floats
    /// half a load has twice the way for each tonne. Taken over the months, each by what goes in it,
    /// the second of these figures comes to the first.
    pub(crate) fn feels(&self, l: &Link) -> [f32; 2] {
        let rough = 1.0 + ROUGH.value * (1.0 - l.sound as f64).clamp(0.0, 1.0);
        let slow = slowed(self.fullness(l, None)) * rough;
        let usual = (slow / l.boats_a_year().max(0.01)).min(1.0e9) as f32;
        let now = l.water.map_or(usual, |w| {
            if w.today == 0 { return SHUT; }
            let lies = 1.0 / w.open_a_year().max(0.05);
            (slow * lies * 255.0 / w.today as f64).min(1.0e9) as f32
        });
        [usual, now]
    }

    /// Notes how a link feels now, if that has changed enough for anybody to tell. Routes
    /// go by what is noted, so a game read back finds the routes it would have found.
    pub(crate) fn note_feeling(&mut self, id: LinkId) {
        let l = &self.links[id];
        if l.closed.is_some() { return; }
        let feels = self.feels(l);
        let same = |new: f32, old: f32| (new - old).abs() <= NOTICED.value as f32 * old;
        if same(feels[0], l.felt) && same(feels[1], l.now) { return; }
        (self.links[id].felt, self.links[id].now) = (feels[0], feels[1]);
        self.weigh_anew(id);
    }

    /// Puts right what one link weighs in the packed net, if that is there.
    pub(crate) fn weigh_anew(&mut self, id: LinkId) {
        if let Some(mut pack) = self.pack.take() {
            Arc::make_mut(&mut pack).weigh(&self.links, id);
            let _ = self.pack.set(pack);
        }
    }
}

/// What the second half of a link is known by for good that was cut at this spot.
fn key_of_second(first: Key, at: Spot) -> Key { first.and(at.x as i64 as u64).and(at.y as i64 as u64) }

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{WayAct, WayDone};

    /// Whoever cuts a line, and cuts it again on either side of that, leaves pieces that all lead back to the first.
    #[test]
    fn a_piece_knows_what_it_was_cut_from() {
        let mut w = Ways::new();
        let spots = [0, 100_000, 200_000, 300_000].map(|x| Spot { x, y: 0 });
        let ends = [spots[0], spots[3]].map(|s| w.add_node(s, NodeWhat::Junction, Day(0)));
        let strip = Strip { line: spots.to_vec(), level: vec![0.0; 4], pieces: Vec::new() };
        let link = w.new_link(WayKindId(0), ends, strip, [0.0; 2], Party::State, 1, Day(0));
        let first = w.add_link(link);
        let (second, _) = w.cut(first, 1500.0, None, Day(1));
        let (between, _) = w.cut(first, 700.0, None, Day(2));
        let (last, _) = w.cut(second, 700.0, None, Day(3));
        assert_eq!([first, second, between, last].map(|l| w.cut_from(l)), [None, Some(first), Some(first), Some(second)]);
    }

    /// Who plans a road where one as good lies already lays nothing there, in however short pieces that lies.
    #[test]
    fn nothing_is_laid_on_a_road_in_short_pieces() {
        let mut w = Ways::new();
        let spots = [0, 2_100, 5_900, 9_900, 17_800, 30_000].map(|x| Spot { x, y: 0 });
        let nodes = spots.map(|s| w.add_node(s, NodeWhat::Junction, Day(0)));
        let on: Vec<LinkId> = (1..spots.len())
            .map(|i| {
                let strip = Strip { line: vec![spots[i - 1], spots[i]], level: vec![0.0; 2], pieces: Vec::new() };
                let link = w.new_link(WayKindId(0), [nodes[i - 1], nodes[i]], strip, [0.0; 2], Party::State, 1, Day(0));
                w.add_link(link)
            })
            .collect();
        let plan = crate::LinePlan { kind: WayKindId(0), line: Line(vec![spots[0], spots[5]]), level_m: vec![0.0; 2], pieces: Vec::new(), length_m: 300.0, climb_m: [0.0; 2], work: Default::default(), on, in_place: false, via: Vec::new(), guess: 0.0 };
        let laid = w.act(WayAct::Open { plan: Box::new(plan), ends: [nodes[0], nodes[5]], owner: Party::State, lanes: 1 }, Day(1));
        assert_eq!((laid, w.links.len()), (Err(crate::WayRefused::Same), spots.len() - 1));
    }

    /// A lane that goes by another for its last steps into a village is that one from there on.
    #[test]
    fn two_lanes_come_into_a_village_as_one() {
        let mut w = Ways::new();
        let spot = |(x, y): (i32, i32)| Spot { x: x * 100, y: y * 100 };
        let [west, south, village] = [(-2000, 900), (-1500, -1400), (0, 0)].map(|s| w.add_node(spot(s), NodeWhat::Junction, Day(0)));
        let lay = |w: &mut Ways, line: &[(i32, i32)], ends: [NodeId; 2]| {
            let line: Vec<Spot> = line.iter().map(|s| spot(*s)).collect();
            let plan = crate::LinePlan { kind: WayKindId(0), level_m: vec![0.0; line.len()], length_m: Line(line.clone()).length_m(), line: Line(line), pieces: Vec::new(), climb_m: [0.0; 2], work: Default::default(), on: Vec::new(), in_place: false, via: Vec::new(), guess: 0.0 };
            w.act(WayAct::Open { plan: Box::new(plan), ends, owner: Party::Nobody, lanes: 1 }, Day(1))
        };
        let last = [(-75, 0), (-46, 0), (0, 0)];
        lay(&mut w, &[&[(-2000, 900)][..], &last].concat(), [west, village]).unwrap();
        lay(&mut w, &[&[(-1500, -1400)][..], &last].concat(), [south, village]).unwrap();
        // To where they meet from either side, and from there on together.
        assert_eq!(w.links.len(), 3);
        let one = w.links[LinkId(1)].length_m;
        assert!((40.0..=80.0).contains(&one), "{one}");
    }

    /// A short cut from one leg of a hairpin to the other is not the road that goes round by it.
    #[test]
    fn a_hairpin_is_laid_past_a_short_cut() {
        let mut w = Ways::new();
        let lay = |w: &mut Ways, line: &[(i32, i32)], on: Vec<LinkId>| {
            let line: Vec<Spot> = line.iter().map(|(x, y)| Spot { x: x * 100, y: y * 100 }).collect();
            let ends = [line[0], line[line.len() - 1]].map(|s| w.add_node(s, NodeWhat::Junction, Day(0)));
            let plan = crate::LinePlan { kind: WayKindId(0), level_m: vec![0.0; line.len()], length_m: Line(line.clone()).length_m(), line: Line(line), pieces: Vec::new(), climb_m: [0.0; 2], work: Default::default(), on, in_place: false, via: Vec::new(), guess: 0.0 };
            w.act(WayAct::Open { plan: Box::new(plan), ends, owner: Party::Nobody, lanes: 1 }, Day(1)).unwrap();
        };
        lay(&mut w, &[(200, 0), (200, 20)], Vec::new());
        lay(&mut w, &[(0, 0), (400, 0), (400, 20), (0, 20)], vec![LinkId(0)]);
        let long: f64 = w.links.rows().iter().filter(|l| l.closed.is_none()).map(|l| l.length_m).sum();
        assert!(long > 820.0, "{long}");
    }

    /// A market that opens where one has ended stands at the end of the same road.
    #[test]
    fn a_second_market_has_the_roads_of_the_first() {
        let mut w = Ways::new();
        let spots = [0, 300_000].map(|x| Spot { x, y: 0 });
        let ask = |w: &mut Ways, town: u32, day: i32| match w.act(WayAct::Node { at: spots[0], what: NodeWhat::Town(TownId(town)) }, Day(day)) { Ok(WayDone::Node(n)) => n, other => panic!("{other:?}") };
        let first = ask(&mut w, 0, 0);
        let far = w.add_node(spots[1], NodeWhat::Junction, Day(0));
        let strip = Strip { line: spots.to_vec(), level: vec![0.0; 2], pieces: Vec::new() };
        let link = w.new_link(WayKindId(0), [first, far], strip, [0.0; 2], Party::State, 1, Day(0));
        let road = w.add_link(link);
        let again = ask(&mut w, 1, 5000);
        assert_eq!((again, w.nodes[again].what, &w.nodes[again].links[..]), (first, NodeWhat::Town(TownId(1)), &[road][..]));
    }

    /// Where a quay has gone there is a bare bank, and the next one that is built there stands at the same place.
    #[test]
    fn a_bank_without_its_quay_is_bare() {
        let mut w = Ways::new();
        let (old, new) = (NodeWhat::Quay(SiteId(1)), NodeWhat::Quay(SiteId(2)));
        let node = w.add_node(Spot::default(), old, Day(0));
        assert_eq!(w.act(WayAct::LoseQuay { site: SiteId(1) }, Day(1)), Ok(WayDone::Done));
        assert_eq!(w.nodes[node].what, NodeWhat::Landing);
        assert_eq!(w.act(WayAct::Node { at: Spot::default(), what: new }, Day(2)), Ok(WayDone::Node(node)));
        assert_eq!(w.nodes[node].what, new);
    }
}
