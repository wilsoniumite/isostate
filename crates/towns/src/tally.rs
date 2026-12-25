//! How the markets of a region lie, in a few numbers: for whoever tries the game without a
//! picture, and wants to know whether the sum brings out towns as far apart as they were.

use crate::Towns;
use crate::given::*;
use crate::ground;
use crate::today::Today;
use base::*;
use board::{Look, Market};

pub struct Tally {
    pub towns: Vec<TownTally>,
    /// Hours of common work for a tonne and a kilometre on a worn track, by the slow mean that
    /// markets are founded on, and what carters ask today. None before there are carters.
    pub cart_hours: Option<(f64, f64)>,
    /// Villages in which a market would have paid by the sum when they last asked themselves, which may be a
    /// year ago; those of them in which it would today; of these, where nobody lives there or near by, where too
    /// few live who do not farm, and where nobody has the coin for a hall; and villages in which one is being got ready.
    pub wanted: [u32; 6],
    /// The first of those: name, how far it is to a market, people, of them those who do not farm, within reach of its door.
    pub villages: Vec<(String, f64, u32, f64, [f64; 2], usize)>,
}

pub struct TownTally {
    pub id: TownId,
    pub name: String,
    pub what: Market,
    pub founded: Day,
    /// In its own streets, and in its villages.
    pub people: u32,
    pub country: u32,
    pub villages: u32,
    pub km2: f64,
    /// Rooms in its own streets.
    pub rooms: f64,
    /// Kilometres to market for somebody in one of its villages: as the crow flies with the
    /// bends of a road put in, and along the ways that are there, for as many as are known.
    pub way_km: f64,
    pub road_km: Option<f64>,
    /// Hands of a full market here, by the goods that are known; hands who could keep one; and merchants
    /// with a store here.
    pub full_hands: f64,
    pub keepers: f64,
    pub dealers: usize,
    /// What it saves and what it costs to keep, in millions of hours a year.
    pub saves: Option<f64>,
    pub keep: Option<f64>,
    /// How far it is to a better market, if one is within reach, and since when it has asked
    /// itself whether it should end.
    pub better_km: Option<f64>,
    pub poor_since: Option<Day>,
}

impl Towns {
    /// Every market that stands, the largest first.
    pub fn tally(&self, look: &Look) -> Tally {
        let today = Today::of(self, look);
        let winds = look.given(&WINDS);
        let mut towns: Vec<TownTally> = Vec::new();
        let cart_hours = ground::carried_today(look).map(|now| (ground::carting(self, look).cart_km, now.km));
        for (id, t) in self.towns.iter().filter(|(_, t)| t.stands()) {
            let (mut villages, mut heads, mut way, mut known, mut road) = (0u32, 0.0f64, 0.0f64, 0.0f64, 0.0f64);
            for v in self.villages_of(id) {
                let v = &self.villages[v];
                let n = v.everybody() as f64;
                villages += 1;
                heads += n;
                way += n * v.at.far(t.at) / 1000.0 * winds;
                let km = ground::reach(look, v.tract).and_then(|r| [(r.near, r.km), (r.next, r.next_km)].into_iter().find(|x| x.0.is_some_and(|x| x.0 == id)).map(|x| x.1 as f64));
                if let Some(km) = km { known += n; road += n * km; }
            }
            let worth = self.worth_its_keep(look, &today, id);
            let rooms = t.streets.iter().filter_map(|s| self.streets.get(*s)?.as_ref()).filter(|a| a.village.is_none()).map(|a| a.rooms as f64).sum();
            towns.push(TownTally {
                id,
                name: t.name.clone(), what: t.what, founded: t.founded, people: t.own(), country: t.country, villages, km2: t.area_m2 as f64 / 1.0e6, rooms,
                way_km: if heads > 0.0 { way / heads } else { 0.0 },
                road_km: (known > 0.0).then(|| road / known),
                full_hands: ground::full_hands(look, id),
                keepers: self.keepers(look, &today, id, t.what),
                dealers: Towns::dealers(look, id),
                saves: worth.map(|w| w.saves / 1.0e6),
                keep: worth.map(|w| w.keep(t.what) / 1.0e6),
                better_km: worth.and_then(|w| w.better_km),
                poor_since: t.poor_since,
            });
        }
        towns.sort_by(|a, b| b.people.cmp(&a.people).then(a.name.cmp(&b.name)));
        let mut wanted = [0; 6];
        let mut villages = Vec::new();
        for (id, v) in self.villages.iter().filter(|(_, v)| v.stands()) {
            if v.ready.is_some() { wanted[5] += 1; }
            if v.saves <= 0.0 || v.saves < v.keep { continue; }
            wanted[0] += 1;
            let door = look.given(&AT_THE_DOOR_KM) * 1000.0;
            let near = |k: usize| today.live.iter().filter(|(t, _)| look.land.tracts[*t].middle.far(v.at) < door).map(|(_, l)| l[k] as f64).sum::<f64>();
            let d = ground::draws(self, look, &today, v.tract);
            let all: f64 = d.comes.iter().filter_map(|t| today.live.get(*t)).map(|l| (l[0] + l[1]) as f64).sum();
            villages.push((v.name.clone(), d.next_km, v.people, all, [near(0), near(1)], v.streets.len()));
            if v.ready.is_some() || !crate::villages::reckon(self, look, &today, id).is_some_and(|r| r.pays()) { continue; }
            wanted[1] += 1;
            if crate::villages::weigh(self, look, &today, id).is_none() { wanted[2] += 1; } else if self.hands_for(look, &today, v.tract, &d.comes) < look.given(&FIRST_HANDS) { wanted[3] += 1; } else if !self.has_founder(look, &today, id) { wanted[4] += 1; }
        }
        villages.sort_by(|a: &(String, f64, u32, f64, [f64; 2], usize), b| b.3.total_cmp(&a.3).then(a.0.cmp(&b.0)));
        Tally { towns, cart_hours, wanted, villages }
    }
}
