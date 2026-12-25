//! The ways of a country of a later year, laid on the evening before its first day.
//!
//! `building` says which line would have paid in which year, and `trade` how one travels on what
//! lies there by then (`Building::lay_since`, `Trade::look_at_ways`). Here the two are asked in turn, for
//! as long as there is more to lay, and what they want is carried out and heard as on any evening, only
//! that no day passes. What was laid gets the year in which it was.

use crate::World;
use crate::parts::take_calls;
use base::*;
use board::{Done, Happening, Opening, Tray};
use building::{Pair, Since};
use facts::Travels;
use land::SiteUse;
use ways::{WayAct, WayDone};

/// So many rounds, and then what is not laid yet never was: a guard, and a long way off.
const ROUNDS: usize = 900;

impl World {
    /// The roads between the towns of an old country, and the lanes to its villages. They lie there before its
    /// first morning, since carts have worn them for centuries, and what they cost has long been paid. So
    /// nobody has to hear of them: whoever opens the board tomorrow finds them on the map.
    pub(crate) fn lay_ways_of_old(&mut self) {
        let _step = watch!("laying out/roads and lanes of old");
        let long_ago = Day::of(calendar::FIRST_YEAR, Month(0), 1) - 1;
        let mut old = building::OldWays::default();
        while !old.is_over() {
            for way in self.parts.building.next_of_old(&look!(self), &mut old) {
                let node = |tie: building::Tie, ways: &mut ways::Ways| match tie {
                    building::Tie::Node(n) => Some(n),
                    building::Tie::Spot(at) => match ways.act(WayAct::Node { at, what: ways::NodeWhat::Junction }, long_ago) { Ok(WayDone::Node(n)) => Some(n), _ => None },
                };
                let [Some(a), Some(b)] = way.ends.map(|tie| node(tie, &mut self.ways)) else { continue };
                let _ = self.ways.act(WayAct::Open { plan: Box::new(way.plan), ends: [a, b], owner: Party::Nobody, lanes: 1 }, long_ago);
            }
        }
    }

    pub(crate) fn lay_ways_since(&mut self, opening: &Opening) { self.lay_since(opening, self.years_of_traffic(opening)); }

    /// The quays that the harbours of an old country have on its first day.
    pub(crate) fn lay_quays_of_old(&mut self, opening: &Opening) { self.lay_since(opening, self.years_of_traffic(opening).quays_alone()); }

    fn lay_since(&mut self, opening: &Opening, mut since: Since) {
        let _all = watch!("ways laid since");
        let mut news = std::mem::take(&mut self.before);
        // What was looked at last: the year, and what lay there.
        let mut seen = None;
        let mut looked_at = 0;
        for _ in 0..ROUNDS {
            // Where a road runs between houses a motor goes no faster than a cart.
            for id in (looked_at..self.ways.links.len()).map(LinkId::new) {
                let parts = building::among_houses(&look!(self), &self.ways.links[id]);
                if !parts.is_empty() { let _ = self.ways.act(ways::WayAct::Among { link: id, parts }, self.day); }
            }
            looked_at = self.ways.links.len();
            // The houses go up tomorrow, when it can be seen whose they are. Whoever looks for a place for a
            // station goes by how far the town reached in his year.
            for (t, line) in opening.towns.iter().zip(self.board.towns.rows_mut()) {
                let reach = t.reach_m * maths::sqrt(since.scale().clamp(0.02, 1.0));
                line.built_m2 = line.built_m2.max((maths::PI * reach * reach) as i64);
            }
            let mut trays = std::mem::take(&mut self.carried);
            let new = trays.len();
            trays.extend([Tray::new(), Tray::new()]);
            // Whoever thinks of a line reckons with what lies there by then and with what goes on it in his
            // year. So before each choice the carriers have a look, and the board is written.
            let now = (since.year, self.lies_there());
            let looks = seen != Some(now) && !self.parts.building.is_laying();
            let all = self.known_by(since.year, looks);
            let more = {
                let look = look!(self);
                if looks {
                    let _step = watch!("ways laid since/the carriers look");
                    self.parts.trade.look_at_ways(&look, &mut trays[new]);
                }
                let _step = watch!("ways laid since/lines thought of");
                looks || self.parts.building.lay_since(&look, &mut since, &mut trays[new + 1])
            };
            self.board.known = all;
            if looks { seen = Some(now); }
            self.quiet_evening(trays, since.year, &mut news);
            if !more { break; }
            // What goes there now goes by what lies there now.
            let passes = self.parts.trade.usual_passing(&look!(self), &opening.year, since.scale());
            for (_, l) in self.ways.links.iter_mut() { l.carries([0.0; 2], [0.0; 2]); }
            for (id, tonnes, people) in passes { if let Some(l) = self.ways.links.get_mut(id) { l.carries(tonnes, people); } }
        }
        let mut trays = std::mem::take(&mut self.carried);
        trays.push(Tray::new());
        let last = trays.len() - 1;
        self.parts.building.settle_since(&look!(self), &since, &opening.towns, &mut trays[last]);
        self.quiet_evening(trays, since.year, &mut news);
        self.before = news;
        self.overgrown();
    }

    /// A path along a dead line stays for as long as somebody goes there. The weather has had years to
    /// close the others.
    fn overgrown(&mut self) {
        let first = Day::of(calendar::FIRST_YEAR, Month(0), 1);
        let gone = |l: &ways::Link| {
            let Some(k) = self.facts.way_kinds.get(l.kind).filter(|k| k.worn) else { return false };
            let [tonnes, people] = l.a_day();
            l.closed.is_none() && l.opened >= first && self.day.years_since(l.opened) > k.fades_years / 2.0 && tonnes + people * 0.1 < 0.05
        };
        let all: Vec<LinkId> = self.ways.links.iter().filter(|(_, l)| gone(l)).map(|l| l.0).collect();
        for link in all { let _ = self.ways.act(ways::WayAct::Close { link }, self.day); }
    }

    /// Something that is another when a way was laid, bettered or closed.
    fn lies_there(&self) -> [usize; 4] {
        let links = &self.ways.links;
        [links.len(), links.iter().filter(|(_, l)| l.closed.is_some()).count(), links.iter().map(|(_, l)| l.was.len()).sum(), links.iter().map(|(_, l)| (l.toll[0].0 as usize).wrapping_add((l.toll[1].0 as usize).wrapping_mul(7))).fold(0, usize::wrapping_add)]
    }

    /// Leaves on the board only what each town had heard of by the end of a year, and gives back the whole:
    /// whoever thought of a railway in 1840 did not reckon with lorries.
    ///
    /// When the carriers look, what goes on a way is older than that. A line is laid as soon as somebody knows
    /// how, and has its engines with it. But between the first motor and the day on which one goes on every
    /// road lies half a lifetime, and for so long the trains are full.
    fn known_by(&mut self, year: i32, carriers: bool) -> Cross<TownId, IdeaId, board::Known> {
        let all = self.board.known.clone();
        let next = Day::of(year + 1, Month(0), 1);
        let everywhere = Day::of(year + 1 - self.givens.get(&knowing::GOES_EVERYWHERE).round() as i32, Month(0), 1);
        let mut late = vec![false; self.facts.ideas.len()];
        if carriers {
            let kinds = self.facts.way_kinds.rows();
            for i in kinds.iter().flat_map(|k| &k.carriers).flat_map(|c| &c.knows) { late[i.index()] = true; }
            for i in kinds.iter().flat_map(|k| &k.knows) { late[i.index()] = false; }
        }
        for t in (0..all.rows()).map(TownId::new) {
            for (k, late) in self.board.known.row_mut(t).iter_mut().zip(&late) { if k.since >= if *late { everywhere } else { next } { *k = board::Known::default(); } }
        }
        all
    }

    /// Carries out what is on the trays, lets everybody hear of it and writes the board, without a day
    /// going by. What was laid is dated.
    fn quiet_evening(&mut self, mut trays: Vec<Tray>, year: i32, news: &mut Vec<Happening>) {
        let _step = watch!("ways laid since/carried out and heard");
        let links = self.ways.links.len();
        let sites = self.land.sites.len();
        let was: Vec<usize> = self.ways.links.iter().map(|(_, l)| l.was.len()).collect();
        let stood: Vec<bool> = self.ways.links.iter().map(|(_, l)| l.closed.is_none()).collect();
        let mut tomorrow = Vec::new();
        take_calls(&mut trays, &mut tomorrow);
        let day = Day::of(year, Month(0), 1) + Chance::new(self.seed).why("the day on which a way was opened").nth(links as i64).below(calendar::DAYS_IN_YEAR as u64) as i32;
        let day = day.min(self.day);
        let told = |t: &mut Tray, news: &mut Vec<Happening>| news.extend(std::mem::take(&mut t.tells).into_iter().map(|h| Happening { day: h.day.min(day), ..h }));
        trays.iter_mut().for_each(|t| told(t, news));
        let mut done = Done { calls: std::mem::take(&mut self.calls), ..Done::default() };
        self.carry_out(&mut trays, &mut done);
        let closes = self.ways.links.iter().enumerate().any(|(n, (_, l))| l.closed == Some(self.day) && l.became.is_none() && stood.get(n).is_some_and(|s| *s));
        for (n, (_, l)) in self.ways.links.iter_mut().enumerate() {
            let worn = self.facts.way_kinds.get(l.kind).is_some_and(|k| k.worn);
            // Carts have worn the roads of old, and feet the path along a line that was given up.
            let of_old = worn && !closes;
            if n >= links && l.opened == self.day { l.opened = if of_old { Day::of(calendar::FIRST_YEAR, Month(0), 1) - 1 } else { day }; }
            // One that was cut in two and closed on the same evening as well.
            if l.closed == Some(self.day) && stood.get(n).is_none_or(|s| *s) { l.closed = Some(day); }
            if l.was.len() > was.get(n).copied().unwrap_or(0) && let Some(last) = l.was.last_mut() && last.0 == self.day { last.0 = day; }
        }
        for (_, s) in self.land.sites.iter_mut().skip(sites) { if s.since == self.day && matches!(s.what, SiteUse::Station | SiteUse::Harbour | SiteUse::Reservoir | SiteUse::Way(_)) { s.since = day; } }
        let mut out: Vec<Tray> = (0..crate::parts::MANY).map(|_| Tray::new()).collect();
        self.parts.hear(&look!(self), &done, &mut out);
        take_calls(&mut out, &mut tomorrow);
        out.iter_mut().for_each(|t| told(t, news));
        self.bench.received.clear();
        self.calls = tomorrow;
        self.carried = out;
        self.post_quietly();
    }

    /// What goes between the towns by the plan of the first day, and how much of it there was in each year
    /// before.
    fn years_of_traffic(&self, opening: &Opening) -> Since {
        let mut pairs: std::collections::BTreeMap<(TownId, TownId), [f64; 4]> = Default::default();
        for (t, year) in opening.year.iter().enumerate() {
            let to = TownId::new(t);
            for (good, from, much) in &year.comes {
                let g = &self.facts.goods[*good];
                let (tonnes, coin) = (much * g.weight_t, much * self.board.wares[(to, self.facts.find.good_ware[*good])].price.map_or(0.0, Price::to_f64));
                let row = pairs.entry((to.min(*from), to.max(*from))).or_default();
                (row[0], row[1]) = (row[0] + tonnes, row[1] + coin);
                if matches!(g.travels, Travels::Pipe | Travels::Tank) { (row[2], row[3]) = (row[2] + tonnes, row[3] + coin); }
            }
        }
        let list = |n: usize| pairs.iter().filter(|(_, x)| x[n] > 0.0).map(|((a, b), x)| Pair { a: *a, b: *b, tonnes: x[n] as f32, coin: x[n + 1] as f32 }).collect();
        let last = opening.past.people.last().copied().unwrap_or(1.0).max(1.0);
        // Trade grew by the root and a half of the people: twice as many send nearly three times as much.
        let scale = opening.past.people.iter().map(|p| maths::pow((p / last).min(1.0), 1.5)).collect();
        let until = opening.beginning.as_of();
        let roads = (calendar::FIRST_YEAR..=until).map(|y| state::set_by(&self.facts, &self.givens, "law.roads", y).unwrap_or(0.0) as u8).collect();
        Since::new(opening.past.ideas.clone(), scale, roads, list(0), list(2), until)
    }
}
