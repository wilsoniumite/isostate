//! Rivers that rise (design page 4: "Some years bring more water than the banks hold").
//!
//! Every day the rain and the melting snow of each tract run into the stream it drains to and
//! from there down to the sea. A river carries what the planet worked out for a usual year; how much
//! more or less it carries today follows from what has run off the land above it these last days,
//! beside what usually does. A brook answers in a day or two, a great river in a week or more, so a
//! cloudburst fills a brook and only a wet month over the whole country fills a river.
//!
//! **What makes a flood.** A month's rain does not fall evenly: one week in some years brings five
//! times its share. Snow keeps a winter's water and lets it go in a few warm weeks. And a wood holds
//! back what a ploughed field lets run, so a country that has felled its woods has higher floods.
//!
//! **What it does here.** Water over the banks lies on the low ground along the river: the more of a
//! tract the flatter it is. What was growing there drowns, a few beasts with it, and the mud it leaves
//! feeds the next crop. Houses, bridges and yards are for `building` and `towns`, who read the height
//! of it on the board ([`board::FloodLine`]).
//!
//! **Walls** (`Board::walls`, by `building`) keep it out up to their height. What a wall keeps out goes
//! down the river, so it stands higher past the next town.
//!
//! Nothing here is drawn from a generator: whoever asks for the rain of a week gets the same again.

use crate::account::Way;
use crate::given::*;
use crate::lay::{Lay, Place};
use crate::plot::*;
use crate::sky;
use crate::Fields;
use crate::town::TAG_FLOOD;
use base::*;
use board::{FloodLine, Look, Tray};
use books::{BookAct, Why};
use rayon::prelude::*;
use std::collections::VecDeque;

/// How the country drains, worked out from the land and never kept.
#[derive(Clone, Debug, Default)]
pub struct Drains {
    /// The stretch of river that each tract drains to.
    of: Vec<u32>,
    /// All stretches, each before the one it runs into.
    order: Vec<u32>,
    /// Square kilometres that drain into a stretch, its own and all above.
    km2: Vec<f32>,
    /// What runs off them in a usual year, in mm a day over a square metre.
    usual: Vec<f64>,
    /// What each stretch carries in each month of a usual year beside its mean, by the rules of this
    /// page: what [`Fields::runs`] would be if every month were the usual one.
    course: Vec<[f32; 12]>,
}

/// What runs off a hectare of open ground in a day, in mm: of the rain and of the snow that melts.
struct RunsOff { runs: f64, cool: f64, dried: f32, melts: f32, snow_mm: f32, melt_runs: f32 }

impl RunsOff {
    fn of(look: &Look) -> RunsOff {
        RunsOff { runs: look.given(&RUNS_OFF), cool: look.given(&COOL_RUNS), dried: look.given(&SUMMER_DRIES) as f32, melts: look.given(&SNOW_MELTS) as f32, snow_mm: look.given(&SNOW_MM) as f32, melt_runs: look.given(&MELT_RUNS) as f32 }
    }
    /// What freezes stays where it fell. In summer most of it goes back into the sky.
    fn rain(&self, mm: f32, c: f32) -> f64 {
        if c < 0.0 { return 0.0; }
        let dries = 1.0 - self.dried * ((c - 5.0) / 20.0).clamp(0.0, 1.0);
        mm as f64 * self.runs * dries as f64 * self.cool
    }
    /// Of a cover of snow, what goes in so many days so warm, and the water of it.
    fn melts(&self, snow: f32, c: f32, days: f32) -> f32 { snow.min(c.max(0.0) * self.melts * days) }
    fn melt(&self, melts: f32) -> f32 { melts * self.snow_mm * self.melt_runs }
}

impl Drains {
    pub fn is_of(&self, tracts: usize) -> bool { self.of.len() == tracts }

    pub fn find(look: &Look, lay: &Lay, runs: f64) -> Drains {
        let land = look.land;
        let (n, many) = (lay.place.len(), land.reaches.len());
        let mut of = vec![u32::MAX; n];
        let mut next: VecDeque<usize> = VecDeque::new();
        for (id, t) in land.in_use().filter(|(id, _)| id.index() < n) {
            if let Some(r) = t.river { of[id.index()] = r.0; next.push_back(id.index()); }
        }
        // What lies by no river drains over its neighbours to the nearest that does.
        while let Some(i) = next.pop_front() {
            for b in &land.tracts[TractId(i as u32)].beside {
                let k = b.tract.index();
                if k < n && of[k] == u32::MAX && !lay.place[k].water { of[k] = of[i]; next.push_back(k); }
            }
        }
        // A stretch comes when all that run into it have come.
        let mut waits = vec![0u32; many];
        for (_, r) in land.reaches.iter() { if let Some(d) = r.down { waits[d.index()] += 1; } }
        let mut order: Vec<u32> = (0..many as u32).filter(|r| waits[*r as usize] == 0).collect();
        let mut at = 0;
        while at < order.len() {
            if let Some(d) = land.reaches[ReachId(order[at])].down {
                waits[d.index()] -= 1;
                if waits[d.index()] == 0 { order.push(d.0); }
            }
            at += 1;
        }
        let (mut km2, mut usual, mut course) = (vec![0.0f32; many], vec![0.0f64; many], vec![[0.0f64; 12]; many]);
        let off = RunsOff::of(look);
        for (id, t) in land.in_use().filter(|(id, _)| id.index() < n && of[id.index()] != u32::MAX) {
            let r = of[id.index()] as usize;
            km2[r] += (t.area_m2 as f64 / 1e6) as f32;
            usual[r] += t.area_m2 as f64 * lay.place[id.index()].rain_year as f64 / rate::YEAR * runs;
            // Month by month, with the snow of a winter before.
            let mut snow = 0.0f32;
            for m in 0..24 {
                let (c, mm) = (lay.warmth[id.index()][m % 12], lay.rain[id.index()][m % 12]);
                const DAYS: f32 = rate::MONTH as f32;
                let gone = off.melts(snow, c, DAYS);
                snow = if c < 0.0 { (snow + mm / off.snow_mm).min(1.0) } else { snow - gone };
                if m >= 12 { course[r][m - 12] += t.area_m2 as f64 * (off.rain(mm, c) + off.melt(gone) as f64) / DAYS as f64; }
            }
        }
        for r in &order {
            if let Some(d) = land.reaches[ReachId(*r)].down {
                km2[d.index()] += km2[*r as usize];
                usual[d.index()] += usual[*r as usize];
                for m in 0..12 { course[d.index()][m] += course[*r as usize][m]; }
            }
        }
        let ground = look.given(&FROM_THE_GROUND);
        let course = (0..many).map(|i| course[i].map(|w| carries(ground, from_here(&land.reaches[ReachId(i as u32)], usual[i]), w, usual[i]) as f32)).collect();
        Drains { of, order, km2, usual, course }
    }

    /// Cubic metres a second in a stretch today, if it `runs` so. The planet has worked out what each
    /// month brings in a usual year. This one is as much higher or lower as its rain and its thaw are
    /// beside what they usually are at this time of the year.
    pub fn flow(&self, r: &land::Reach, reach: usize, runs: f32, today: &sky::Today) -> f64 {
        let usually = self.course.get(reach).map_or(1.0, |c| today.of_month(c)).max(0.05);
        let beside = if r.tidal { 1.0 } else { (runs / usually).min(20.0) as f64 };
        today.of_month(&r.flow) as f64 * beside
    }
}

/// Of what a stretch carries, the part that fell on this region. What comes from beyond it comes as in a
/// usual year: nobody here knows its sky.
fn from_here(r: &land::Reach, usual: f64) -> f64 {
    let mean = r.flow.iter().map(|f| *f as f64).sum::<f64>() / 12.0;
    (usual / 1000.0 / 86_400.0 / mean.max(1e-6)).min(1.0)
}

/// What a stretch carries beside the mean of a usual year when so much runs off the land above it.
fn carries(ground: f64, from_here: f64, water: f64, usual: f64) -> f64 {
    if usual <= 0.0 { return 1.0; }
    ground + (1.0 - ground) * (from_here * water / usual + 1.0 - from_here)
}

/// How much of a month's rain falls in this week over each district, beside an even share. The
/// mean of all weeks is 1.
fn storms(look: &Look, districts: usize) -> Vec<f32> {
    let spread = look.given(&STORMS);
    let week = look.day.0.div_euclid(7) as i64;
    let sky = look.chance.why("sky").why("storm");
    (0..districts).map(|d| maths::exp(spread * sky.who(key_of("district").and(d as u64)).nth(week).bell() - spread * spread / 2.0) as f32).collect()
}

/// Of a tract that lies by the river, the part that is under water when it stands so high over
/// the bank. Low ground is flat ground: the water goes as far as the land takes to rise by as much.
fn under(p: &Place, area_ha: f32, rise_m: f32) -> f32 {
    if rise_m <= 0.0 { return 0.0; }
    // By the river a tract is flatter than over the whole of it, the wetter it is the more.
    let slope = (p.slope * (1.0 - 0.8 * p.wet)).max(0.002);
    let wide = (area_ha.max(0.1) * 10_000.0).sqrt();
    (rise_m / slope / wide).min(1.0)
}

/// How high a river stands over its banks, and how high it would without the walls above.
fn over_the_bank(look: &Look, r: &land::Reach, beside_usual: f64) -> f64 {
    let mean = r.flow.iter().map(|f| *f as f64).sum::<f64>() / 12.0;
    let high = r.flow.iter().copied().fold(0.0f32, f32::max) as f64;
    if mean <= 0.0 || high <= 0.0 { return 0.0; }
    let full = mean * beside_usual / (high * look.given(&BANKS_HOLD));
    if full <= 1.0 { return 0.0; }
    // Manning's rule for the depth; and over the bank it spreads.
    r.deep_m as f64 * (maths::pow(full, 0.6) - 1.0) * look.given(&SPREADS)
}

/// A day on the rivers: what ran off, how high they stand, and what that did to the fields.
pub fn day(f: &mut Fields, look: &Look, tray: &mut Tray) {
    let sky = sky::Today::of(look.day);
    let runs = look.given(&RUNS_OFF);
    if !f.lay.drains.is_of(f.lay.place.len()) { f.lay.drains = Drains::find(look, &f.lay, runs); }
    let many = look.land.reaches.len();
    f.runs.resize(many, 1.0);
    let storms = storms(look, f.lay.skies.len());
    let (holds, ground, runs_off) = (look.given(&WOOD_HOLDS) as f32, look.given(&FROM_THE_GROUND), RunsOff::of(look));

    // What runs off each tract today, in square metres times mm.
    let lay = &f.lay;
    let (farms, grounds, lives) = (&f.farms, &f.ground, &f.lives);
    let off: Vec<f64> = (0..lay.place.len())
        .into_par_iter()
        .with_min_len(1024)
        .map(|i| {
            let p = &lay.place[i];
            if farms[i].gone || lay.drains.of[i] == u32::MAX { return 0.0; }
            let (falls, warm) = sky.over(&lay.sky, p);
            let c = sky.of_month(&lay.warmth[i]) + warm;
            let storm = storms[p.under[0] as usize] * (1.0 - p.mix) + storms[p.under[1] as usize] * p.mix;
            let mm = sky.of_month(&lay.rain[i]) * falls * storm / rate::MONTH as f32;
            if c < 0.0 { return 0.0; }
            let woods = if farms[i].area_ha > 0.0 { (grounds[i][WOOD] + grounds[i][PLANTED]) / farms[i].area_ha } else { 0.0 };
            let rain = runs_off.rain(mm, c) * (1.0 - holds * woods.min(1.0)) as f64;
            let melt = runs_off.melt(runs_off.melts(lives[i].snow, c, 1.0));
            (rain + melt as f64) * farms[i].area_ha as f64 * 10_000.0
        })
        .collect();
    let mut water = vec![0.0f64; many];
    for (i, m) in off.iter().enumerate() { if *m > 0.0 { water[lay.drains.of[i] as usize] += m; } }
    for r in &lay.drains.order { if let Some(d) = look.land.reaches[ReachId(*r)].down { water[d.index()] += water[*r as usize]; } }

    // Walls push what they keep out down the river.
    let mut walled = vec![0.0f32; many];
    let mut keeps_out = vec![0.0f32; many];
    for w in look.board.walls.iter().filter(|w| w.town.is_none() && w.reach.index() < many) { keeps_out[w.reach.index()] = keeps_out[w.reach.index()].max(w.high_m); }
    if !look.board.walls.is_empty() {
        // Of its two banks, the part that is walled: a town's wall shuts off a few hundred metres.
        let mut part = vec![0.0f32; many];
        for w in look.board.walls.iter().filter(|w| w.reach.index() < many) { part[w.reach.index()] += w.metres / (look.land.reaches[w.reach].line.length_m().max(1.0) as f32 * 2.0); }
        let left = look.given(&PUSHED_LEFT) as f32;
        for r in &lay.drains.order {
            let i = *r as usize;
            let Some(d) = look.land.reaches[ReachId(*r)].down else { continue };
            walled[d.index()] = walled[d.index()].max(part[i].min(1.0).max(walled[i] * left));
        }
    }

    let mut rise = vec![0.0f32; many];
    for i in 0..many {
        // Tides and salt water rise by themselves; a stream that nothing drains to stays as it is.
        let usual = lay.drains.usual[i];
        let r = &look.land.reaches[ReachId(i as u32)];
        if usual <= 0.0 || r.tidal { continue; }
        let now = carries(ground, from_here(r, usual), water[i], usual);
        let days = 1.0 + maths::sqrt(lay.drains.km2[i] as f64) / look.given(&RISES_KM);
        f.runs[i] += ((now - f.runs[i] as f64) / days.max(1.0)) as f32;
        rise[i] = (over_the_bank(look, r, f.runs[i] as f64) * (1.0 + look.given(&PUSHED_ON) * walled[i] as f64)) as f32;
    }
    f.note_floods(look, &rise, &keeps_out);
    f.drown_fields(look, tray);
}

impl Fields {
    /// Which rivers are out today: new ones, higher ones, and those that have gone back.
    fn note_floods(&mut self, look: &Look, rise: &[f32], keeps_out: &[f32]) {
        let least = look.given(&FLOOD_FROM) as f32;
        // Everybody has had a week to see what it did.
        self.floods.retain(|l| l.over.is_none_or(|d| look.day - d < 7));
        for l in self.floods.iter_mut().filter(|l| l.over.is_none()) {
            let now = rise.get(l.reach.index()).copied().unwrap_or(0.0);
            l.rise_m = now;
            l.fresh_m = (now - l.peak_m).max(0.0);
            l.peak_m = l.peak_m.max(now);
            let held = std::mem::replace(&mut l.held, l.peak_m <= keeps_out.get(l.reach.index()).copied().unwrap_or(0.0));
            // Behind a wall that has held so far everything was dry this morning, down to the lowest field.
            if held && !l.held { l.fresh_m = l.peak_m; }
            if now < least * 0.5 { l.over = Some(look.day); }
        }
        for (i, now) in rise.iter().enumerate().filter(|(_, m)| **m >= least) {
            let reach = ReachId(i as u32);
            if self.floods.iter().any(|l| l.reach == reach && l.over.is_none()) { continue; }
            self.floods.push(FloodLine { reach, began: look.day, over: None, rise_m: *now, peak_m: *now, fresh_m: *now, held: *now <= keeps_out[i], ha: 0.0, lost: 0.0 });
        }
        self.floods.sort_by_key(|l| (l.reach, l.began));
    }

    /// Water that stands higher than yesterday has reached new ground.
    fn drown_fields(&mut self, look: &Look, tray: &mut Tray) {
        let mut wets: Vec<(u32, f32, f32)> = self.floods.iter().filter(|l| l.over.is_none() && l.fresh_m > 0.0 && !l.held).map(|l| (l.reach.0, l.peak_m - l.fresh_m, l.peak_m)).collect();
        if wets.is_empty() { return; }
        wets.sort_by_key(|w| w.0);
        let (drowns, beasts, silt) = (look.given(&DROWNS) as f32, look.given(&BEASTS_DROWN) as f32, look.given(&SILT_KG) as f32);
        let mut lost = vec![(0.0f64, 0.0f64); wets.len()];
        // By town: ploughland under water, for what lies in the barns there.
        let mut barns = vec![0.0f64; self.towns.len()];
        for i in 0..self.farms.len() {
            let Some(r) = self.lay.place[i].river else { continue };
            let Ok(n) = wets.binary_search_by_key(&r.0, |w| w.0) else { continue };
            if self.farms[i].gone || self.lay.place[i].water { continue; }
            let (_, was, now) = wets[n];
            let (p, area) = (&self.lay.place[i], self.farms[i].area_ha);
            let (was, now) = (under(p, area, was), under(p, area, now));
            let new = ((now - was) / (1.0 - was).max(0.01)).clamp(0.0, 1.0);
            if new <= 0.0 { continue; }
            let bare: f32 = self.slots[i].iter_mut().filter(|s| !s.is_free()).map(|s| drowned(s, new * drowns)).sum();
            for h in &mut self.lives[i].herds { h.heads *= 1.0 - new * beasts; }
            // Mud, as on the Nile: some of what was washed off the hills above.
            for food in &mut self.soils[i].food { *food += silt * new; }
            lost[n].0 += (new * area) as f64;
            lost[n].1 += (bare * self.farms[i].parts[0].max(self.farms[i].rent).max(0.0)) as f64;
            if let Some(b) = barns.get_mut(self.town_of[i] as usize) { *b += (new * (self.ground[i][PLOUGH] + self.ground[i][MEADOW])) as f64; }
        }
        for (w, (ha, pounds)) in wets.iter().zip(&lost) {
            if let Some(l) = self.floods.iter_mut().find(|l| l.reach.0 == w.0 && l.over.is_none()) { l.ha += *ha as f32; l.lost += *pounds as f32; }
        }
        self.wet_barns(look, &barns, tray);
    }

    /// Ricks and barns on the low ground lose the bottom of what lies in them, and so do the bins of the families' beasts. Their seed lies under the roof.
    fn wet_barns(&mut self, look: &Look, wet: &[f64], tray: &mut Tray) {
        let mut all = vec![0.0f64; self.towns.len()];
        for i in 0..self.farms.len() { if let Some(a) = all.get_mut(self.town_of[i] as usize) { *a += (self.ground[i][PLOUGH] + self.ground[i][MEADOW]) as f64; } }
        for (t, ha) in wet.iter().enumerate().filter(|(_, ha)| **ha > 0.0) {
            // Few build a barn where the water comes every other year.
            let share = (ha / all[t].max(1.0)).min(1.0) * look.given(&BARNS_LOW);
            let spoils = |g: GoodId| matches!(look.facts.goods[g].family.as_str(), "food");
            let (tf, lay) = (&mut self.towns[t], &self.lay);
            for b in &mut tf.small.bin { b[0] *= 1.0 - share as f32; }
            for (c, crop) in lay.crops.iter().enumerate().filter(|(_, crop)| spoils(lay.goods[crop.gives[0].0 as usize])) {
                for ricks in [&mut tf.ricks, &mut tf.small.ricks] {
                    let gone = ricks[c] * share as f32;
                    ricks[c] -= gone;
                    for (k, n) in &crop.gives { tf.account.add(Way::Drowned, *k as usize, gone * n); }
                }
            }
            let Some(store) = tf.store else { continue };
            let takes: Vec<(GoodId, Amount)> = look.books.store(store).goods.iter().filter(|(g, _)| spoils(*g)).map(|(g, a)| (*g, a.share(share))).filter(|x| x.1.is_some()).collect();
            if takes.is_empty() { continue; }
            tray.book(Party::Farms(TownId(t as u32)), TAG_FLOOD, BookAct::Run { store, takes, gives: Vec::new(), why: Why::Spoiled, rest: books::Rest::Usual });
        }
    }
}

/// So large a part of what stands on a field drowns. Tells how many hectares that is: of a ripe one what is reaped already lies in the rick, and of the rest so much less will be.
fn drowned(s: &mut Slot, part: f32) -> f32 {
    let ripe = s.stage == Stage::Ripe;
    let stood = if ripe { s.todo } else { s.stands };
    s.stands *= 1.0 - part;
    if ripe { s.todo *= 1.0 - part; }
    stood * part
}

/// What the lakes above let down to each stretch in summer, as it stands on the board.
pub fn let_down(f: &mut Fields, look: &Look) {
    f.lay.kept_m3_s.clear();
    if look.board.dams.is_empty() { return; }
    f.lay.kept_m3_s.resize(look.land.reaches.len(), 0.0);
    for d in &look.board.dams {
        let a_second = d.m3 / (look.given(&cost::given::DRY_DAYS) as f32 * 86_400.0);
        let mut at = Some(d.reach);
        for _ in 0..look.land.reaches.len() {
            let Some(r) = at.and_then(|r| look.land.reaches.get(r).map(|x| (r, x))) else { break };
            f.lay.kept_m3_s[r.0.index()] += a_second;
            at = r.1.down;
        }
    }
}

/// What farmers would lead to their fields, river by river.
pub fn thirst(f: &Fields, givens: &Givens) -> Vec<board::ThirstLine> {
    let mut by: std::collections::BTreeMap<ReachId, (f32, ByYear<f32>)> = Default::default();
    for (i, (ha, a_year)) in &f.thirst {
        let Some(r) = f.lay.place.get(*i as usize).and_then(|p| p.river).filter(|_| f.farms.get(*i as usize).is_some_and(|x| !x.gone)) else { continue };
        let t = by.entry(r).or_default();
        (t.0, t.1) = (t.0 + ha, t.1 + *a_year);
    }
    let litres = givens.get(&WATER_L_S_HA) as f32 / 1000.0;
    by.into_iter().map(|(reach, (ha, a_year))| board::ThirstLine { reach, ha, a_year, m3_s: ha * litres }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A flood over a field that is being reaped takes of what still stands there, and leaves what is to be sown elsewhere alone.
    #[test]
    fn ripe_corn_drowns() {
        let mut ripe = Slot { stage: Stage::Ripe, ha: 10.0, stands: 10.0, todo: 4.0, ..Slot::default() };
        assert_eq!((drowned(&mut ripe, 0.5), ripe.todo), (2.0, 2.0));
        let mut sown = Slot { stage: Stage::Sowing, ha: 10.0, stands: 6.0, todo: 4.0, ..Slot::default() };
        assert_eq!((drowned(&mut sown, 0.5), sown.stands, sown.todo), (3.0, 3.0, 4.0));
    }
}
