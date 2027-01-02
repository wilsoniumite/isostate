//! What a field looks like on a day: ploughed, sown, green, ripe, stubble (design page 17, "A field
//! through the year").
//!
//! The farms say every night which of their crops is being sown, stands or is being brought in, and
//! how far they are with it ([`board::AfieldLine`]). They do not say on which field. So the fields of
//! a tract lie in an order drawn once for good. The crops take them in that order one after the other,
//! moved on by some every year, and the work goes from one field to the next and over each of them
//! from side to side. Where the hands of a tract are enough for several teams it goes on in several
//! fields at once.
//!
//! The crops move on when most of the ground is bare, and what is planned for next year counts when it is
//! sown, so next to nothing changes under standing corn.

use crate::{GroundInk, When};
use base::*;
use board::{AfieldLine, Growth, Standing, Stubble};
use facts::{Catalogue, Crop, FieldWork};
use land::{Tract, Use};
use record::Sight;

/// The kind of ground a crop stands on, as the farms have it.
pub(crate) fn stands_on(all: &Catalogue, c: &Crop) -> Use {
    let wood = c.gives.first().and_then(|g| all.goods.get(g.0)).is_some_and(|g| g.family == "wood");
    if wood {
        Use::Planted
    } else if c.hours.iter().all(|(w, _)| *w == FieldWork::Hay) {
        Use::Meadow
    } else if c.waits_years > 0.0 {
        Use::Orchard
    } else {
        Use::Plough
    }
}

/// Is this the other half of the world, where August is winter?
pub(crate) fn is_south(t: &Tract) -> bool {
    let warmest = (0..12).max_by(|a, b| t.warmth_c[*a].total_cmp(&t.warmth_c[*b])).unwrap_or(6);
    !(3..=9).contains(&warmest)
}

/// Does the board tell of the day that is to be drawn? Not where the season is held still, and not
/// where somebody looks at an earlier day: then it is the board of the kept year after it
/// (`game::past`), and in July it would say how much snow lay in the next January.
pub(crate) fn is_today(sight: &Sight, when: When) -> bool {
    let off = (sight.day.of_year() as f32 / DAYS as f32 - when.season).abs();
    !when.held && off.min(1.0 - off) < 0.04 && (sight.board.day.0 - sight.day.0).abs() < 12
}

/// A field on a day: what it is covered with, and how high that stands, in metres as in life.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Field { pub ink: GroundInk, pub high: f32 }

impl Field {
    fn flat(ink: GroundInk) -> Field { Field { ink, high: 0.0 } }
}

/// How the crops of page 17 are told apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Looks { Corn, Tall, Roots, Flax, Clover, Paddy, Cotton }

fn looks(c: &Crop) -> Looks {
    match c.name.as_str() {
        "maize" | "millet" | "hemp" | "sugar_cane" | "sunflowers" => Looks::Tall,
        "flax" => Looks::Flax,
        "rice" => Looks::Paddy,
        "cotton" => Looks::Cotton,
        "clover" => Looks::Clover,
        // What is dug or cut green never turns yellow.
        _ if c.yields_t_ha >= 6.0 => Looks::Roots,
        _ => Looks::Corn,
    }
}

const DAYS: i32 = calendar::DAYS_IN_YEAR;
/// Days before its own day on which the ground for a crop is opened, days that takes, and days it takes
/// to bring one in: as the farms have it, for a season that is held still.
const OPENS: i32 = 27;
const SOWN_IN: i32 = 33;
const REAPED_IN: i32 = 18;
/// Hectares of one crop that one gang works at a time, and the most gangs that are drawn on a tract.
const A_GANG_HA: f64 = 14.0;
const GANGS: usize = 4;
/// Behind the plough so much of the field lies fresh before it is sown.
const FRESH: f64 = 0.24;

fn after(from: i32, to: i32) -> i32 { (to - from).rem_euclid(DAYS) }

/// The fields of one kind of a tract, by their place in its order (in 65535ths of the ground of that
/// kind) and how much of it each is.
pub(crate) type Order = Vec<(u16, f32)>;

/// One field: whose it is, which gang goes over it, and what part of that gang's round over the crop it
/// takes, from where to where.
#[derive(Clone, Copy, Debug)]
struct Turn { place: u16, gang: usize, from: f64, to: f64 }

/// One crop as it stands on the day that is drawn.
#[derive(Clone, Debug)]
struct Now { of: Standing, looks: Looks, hay: bool, round: Round }

/// The fields of a crop shared out among its gangs. If it was sown on a part of them only, each gang has
/// come that far on its round.
#[derive(Clone, Debug)]
struct Round { own: Vec<Turn>, gangs: usize }

/// What is found on one field.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Here {
    /// Which crop of the tract, by its place in [`AfieldLine::crops`].
    pub crop: usize,
    pub growth: Growth,
    /// How far the work has gone over this field: from 0 to 1 while a gang is on it, below nought
    /// before, above one after. One more is as long as this field took.
    pub gone: f64,
    /// Days that one such round over the field takes.
    pub days: f64,
    /// So far across it something stands or stood, once it is sown.
    pub sown: f64,
    /// Which of the gangs at work on this crop has the field, and how many gangs there are.
    pub gang: usize,
    pub gangs: usize,
}

/// The fields of a tract on a day.
pub(crate) struct Year<'a> {
    pub line: &'a AfieldLine,
    day: i32,
    /// The farmer's year began on this day, and by so much the crops have moved on since the first
    /// one, this year and last.
    began: i32,
    crops: Vec<Option<Now>>,
    /// Which fields each part of the ploughland has this year, and of each of them the crop that is
    /// meant for it and the one that was brought in from it since the year turned, by their places in
    /// `crops` and `left`. And which fields those had that were brought in before.
    now: Parts,
    has: Vec<(Option<usize>, Option<usize>)>,
    last: Parts,
    left: Vec<Left>,
    /// The part of the ploughland that is sown.
    sown: f64,
    /// A field that is only now being cleared: nothing stands on it yet.
    raw: Option<u16>,
}

/// What stood somewhere before, on what part of the ground meant for it, and the day of the year from
/// which on it was brought in.
#[derive(Clone, Debug)]
struct Left { looks: Looks, reap: i32, stood: f64, round: Round }

/// Which part of the farm's land each field belongs to, by the place of the field. In the order of the
/// places.
struct Parts(Vec<(u16, Option<usize>)>);

impl Parts {
    /// Hands the fields out. Each part begins a quarter of the way further on than the one before it,
    /// and takes one field after the other until it has enough. So one that is given up, or gets
    /// larger, does not push the others along, unless it is larger than a quarter.
    fn out(order: &Order, moved: f64, wants: &[(u8, f64)]) -> Parts {
        let mut list: Vec<(f64, u16, f64, Option<usize>)> = order.iter().map(|(place, wide)| ((*place as f64 / 65535.0 + moved).rem_euclid(1.0), *place, *wide as f64, None)).collect();
        list.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (n, (part, share)) in wants.iter().enumerate() {
            let first = list.partition_point(|l| l.0 < *part as f64 * 0.25);
            let (mut need, many) = (*share, list.len());
            let mut has = false;
            for k in 0..many {
                let l = &mut list[(first + k) % many];
                if l.3.is_some() { continue; }
                // The last one is taken if that comes nearer to the truth than leaving it.
                if need < l.2 * 0.5 && (has || need < l.2 * 0.08) { break; }
                l.3 = Some(n);
                has = true;
                need -= l.2;
                if need <= 0.0 { break; }
            }
        }
        let mut out: Vec<(u16, Option<usize>)> = list.into_iter().map(|l| (l.1, l.3)).collect();
        out.sort_unstable();
        Parts(out)
    }
    /// Whose the field is in which this place lies.
    fn at(&self, place: u16) -> Option<usize> {
        let k = self.0.partition_point(|p| p.0 < place);
        let near = [k.checked_sub(1), Some(k)].into_iter().flatten().filter_map(|k| self.0.get(k)).min_by_key(|p| p.0.abs_diff(place))?;
        near.1
    }
}

/// What a crop does on a day of a usual year.
fn usually(s: &Standing, day: i32, yearly: bool) -> Standing {
    let (sow, reap) = (s.sow as i32, s.reap as i32);
    let since_reap = after(reap, day);
    let long = match after(sow, reap) { 0 => DAYS, n => n };
    let (growth, done, season) = if since_reap < REAPED_IN {
        (Growth::Ripe, since_reap as f32 / REAPED_IN as f32, 1.0)
    } else if !yearly {
        (Growth::Growing, 1.0, since_reap as f32 / DAYS as f32)
    } else if after(sow - OPENS, day) < SOWN_IN {
        (Growth::Sowing, after(sow - OPENS, day) as f32 / SOWN_IN as f32, 0.02)
    } else if after(sow, day) < long {
        (Growth::Growing, 1.0, after(sow, day) as f32 / long as f32)
    } else {
        (Growth::Bare, 0.0, 0.0)
    };
    Standing { growth, done, season, work: [None; 2], ..*s }
}

/// For some weeks after the last of it was brought in one still sees where the work went last.
fn lately(s: Standing, stood: f32, day: i32) -> Standing {
    let since = after(s.reap as i32, day);
    let over = matches!(s.growth, Growth::Bare | Growth::Growing) && (s.growth == Growth::Bare || s.season < 0.2) && since < REAPED_IN * 2;
    if over { Standing { growth: Growth::Ripe, done: (since as f32 / REAPED_IN as f32).max(1.0), stands: stood, ..s } } else { s }
}

impl<'a> Year<'a> {
    /// `order` gives the fields under the plough and those that are mown, where they are drawn one by
    /// one.
    pub fn of(sight: &'a Sight, tract: TractId, when: When, order: Option<&[Order; 2]>) -> Option<Year<'a>> {
        let all = &*sight.facts;
        let line = sight.board.afield.get(tract)?;
        let t = sight.land.tracts.get(tract)?;
        let today = is_today(sight, when);
        let day = if today { sight.day.of_year() } else { (when.season * DAYS as f32) as i32 };
        let of = |s: &Standing| all.crops.get(s.crop).map(|c| stands_on(all, c));
        let ploughed: Vec<&Standing> = line.crops.iter().filter(|s| of(s) == Some(Use::Plough)).collect();
        // The year of the farm turns when least is standing, just before the first ground is opened.
        let stands = |s: &Standing, day: i32| after(s.sow as i32 - OPENS, day) < after(s.sow as i32 - OPENS, s.reap as i32 + REAPED_IN);
        let began = ploughed
            .iter()
            .map(|s| (s.sow as i32 - OPENS).rem_euclid(DAYS))
            .map(|b| (ploughed.iter().filter(|s| stands(s, b - 1)).map(|s| (s.ha * 10.0) as i64).sum::<i64>(), after(240, b), b))
            .min()
            .map_or(288, |b| b.2);
        let year = when.day.year() + (day >= began) as i32;
        let moved = [year, year - 1].map(|y| (y as f64 * 0.381_966).rem_euclid(1.0));
        let sown: f64 = ploughed.iter().map(|s| s.ha as f64).sum();
        let tilled = (t.m2_of(Use::Plough) as f64 / 10_000.0).max(0.01);
        // From far off no field is drawn by itself, and a tract is as good as forty of them.
        let made_up: Order = if order.is_none() { (0..40u32).map(|k| (((k * 65535 + 32767) / 40) as u16, 1.0 / 40.0)).collect() } else { Vec::new() };
        let fields = order.map_or(&made_up, |o| &o[0]);
        // By what is handed out and not by all that is planned: a crop that has yet to be sown takes nothing
        // from those that stand.
        let share = |list: Vec<(u8, f32)>| -> Vec<(u8, f64)> {
            let there = list.iter().map(|l| l.1 as f64).sum::<f64>().max(tilled);
            list.into_iter().map(|(part, ha)| (part, ha as f64 / there)).collect()
        };
        // In a season that is held still every crop was there last year as well.
        let stood = |s: &Standing| line.left.iter().find(|l| (l.part, l.crop) == (s.part, s.crop)).map(|l| l.stood);
        let known: Vec<Stubble> = if today { line.left.clone() } else { ploughed.iter().map(|s| Stubble { crop: s.crop, part: s.part, ha: s.ha, stood: stood(s).unwrap_or(1.0), reap: s.reap }).collect() };
        let last = Parts::out(fields, moved[1], &share(known.iter().map(|l| (l.part, l.ha)).collect()));
        let ploughs = |s: &Standing| of(s) == Some(Use::Plough);
        let (mut has, mut wants) = (Vec::new(), Vec::new());
        for part in 0..4u8 {
            let crop = line.crops.iter().position(|s| s.part == part && ploughs(s));
            let stubble = known.iter().position(|l| l.part == part && after(began, l.reap as i32) <= after(began, day));
            // Until the year turns the stubble keeps its fields, whatever is meant to come there next.
            let ha = match (crop.map(|c| &line.crops[c]), stubble) {
                (Some(s), Some(l)) if s.growth == Growth::Bare => known[l].ha,
                (Some(s), _) => s.ha,
                (None, Some(l)) => known[l].ha,
                (None, None) => continue,
            };
            has.push((crop, stubble));
            wants.push((part, ha));
        }
        let now = Parts::out(fields, moved[0], &share(wants));
        // The fields that a part has, one after the other as they are worked.
        let round = |parts: &Parts, nth: Option<usize>, part: u8, moved: f64, ha: f32| {
            let mut own: Vec<(u16, f64)> = fields.iter().filter(|f| nth.is_some() && parts.at(f.0) == nth).map(|f| (f.0, f.1 as f64)).collect();
            let begins = part as f64 * 0.25;
            own.sort_by_key(|f| (((f.0 as f64 / 65535.0 + moved - begins).rem_euclid(1.0) * 1.0e6) as i64, f.0));
            Round::of(own, ha)
        };
        let left = known
            .iter()
            .enumerate()
            .map(|(k, l)| {
                let round = match has.iter().position(|h: &(Option<usize>, Option<usize>)| h.1 == Some(k)) { Some(nth) => round(&now, Some(nth), l.part, moved[0], l.ha), None => round(&last, Some(k), l.part, moved[1], l.ha) };
                Left { looks: all.crops.get(l.crop).map_or(Looks::Corn, looks), reap: l.reap as i32, stood: l.stood as f64, round }
            })
            .collect();

        let crops = line
            .crops
            .iter()
            .enumerate()
            .map(|(i, s)| {
                let on = of(s)?;
                let c = all.crops.get(s.crop)?;
                let hay = match on { Use::Plough => false, Use::Meadow => true, _ => return None };
                // What is only meant for next spring has not been brought in this autumn.
                let was = if hay { Some(s.stands) } else { stood(s) };
                let state = match (today, was) {
                    (true, Some(part)) => lately(*s, part, day),
                    (true, None) => *s,
                    (false, _) => Standing { stands: match s.growth { Growth::Growing | Growth::Ripe => s.stands, _ => was.unwrap_or(1.0) }, ..usually(s, day, !hay) },
                };
                let round = if hay { Round::of(order.map_or_else(Vec::new, |o| o[1].iter().map(|f| (f.0, f.1 as f64)).collect()), s.ha) } else { round(&now, has.iter().position(|h| h.0 == Some(i)), s.part, moved[0], s.ha) };
                Some(Now { of: state, looks: looks(c), hay, round })
            })
            .collect();
        Some(Year { line, day, began, crops, now, has, last, left, sown: (sown / tilled).min(1.0), raw: None })
    }

    /// Tells which field was won last. While its trees are being burnt it bears nothing.
    pub fn won(self, place: Option<u16>) -> Year<'a> { Year { raw: place.filter(|_| self.line.cleared.0 >= super::work::CLEARS_HA), ..self } }

    /// One of the crops of its line as it stands on the day that is drawn.
    pub fn state(&self, crop: usize) -> Option<&Standing> { self.crops.get(crop)?.as_ref().map(|c| &c.of) }

    /// Where the work stands on a field under the plough.
    pub fn plough(&self, place: u16) -> Option<Here> {
        if self.raw == Some(place) { return None; }
        let i = self.has[self.now.at(place)?].0?;
        self.crops[i].as_ref().map(|c| c.here(i, place))
    }
    /// The same of a meadow.
    pub fn meadow(&self, place: u16) -> Option<Here> {
        self.crops.iter().enumerate().find_map(|(i, c)| c.as_ref().filter(|c| c.hay).map(|c| c.here(i, place)))
    }

    /// What it looks like so far across it (0 to 1, the way the work goes).
    pub fn ploughland(&self, place: u16, within: f64) -> Field {
        let at = place as f64 / 65535.0;
        if self.raw == Some(place) { return Field::flat(GroundInk::Fallow); }
        let Some((here, c)) = self.plough(place).and_then(|h| Some((h, self.crops[h.crop].as_ref()?))) else {
            // It rests this year. What nobody means to sow at all has grass on it before long.
            let kept = (at * 13.7).rem_euclid(1.0) * (1.0 - self.sown);
            let was = self.before(place, within);
            return if kept > self.sown * 0.6 && was.ink == GroundInk::Fallow { Field::flat(GroundInk::Meadow) } else { was };
        };
        // Neighbours are never quite on the same day.
        let own = ((at * 7.31).rem_euclid(1.0) as f32 - 0.5) * 0.05;
        match here.growth {
            Growth::Sowing if within > here.gone => self.before(place, within),
            // Nobody came round to sowing here.
            Growth::Growing | Growth::Ripe if within > here.sown => self.before(place, within),
            Growth::Sowing if within > here.gone - FRESH => Field::flat(GroundInk::Furrow),
            Growth::Sowing => Field::flat(GroundInk::Sown),
            Growth::Growing => c.grown((c.of.season + own * (1.0 - c.of.season)).clamp(0.0, 1.0)),
            Growth::Ripe if within > here.gone => c.grown(1.0),
            Growth::Ripe => cut(c.looks),
            Growth::Bare => self.before(place, within),
        }
    }

    /// Ground as the last crop has left it: one of this year, on the fields it has had since the year
    /// turned, or one of last year, on those it had then.
    fn before(&self, place: u16, within: f64) -> Field {
        let this_year = self.now.at(place).and_then(|n| self.has[n].1).and_then(|l| self.left.get(l));
        let before = || self.last.at(place).and_then(|k| self.left.get(k)).filter(|l| after(self.began, l.reap) > after(self.began, self.day));
        match this_year.or_else(before).filter(|l| within <= l.round.reaches(place, l.stood)) {
            // Weeds come, and the sheep go over it: here sooner and there later.
            Some(l) if after(l.reap, self.day) < 60 + ((place as f64 / 65535.0 * 23.7).rem_euclid(1.0) * 50.0) as i32 => cut(l.looks),
            _ => Field::flat(GroundInk::Fallow),
        }
    }

    /// A meadow: grass, then hay grass with its flowers, then rows of hay, and pale for some weeks.
    pub fn grass(&self, place: u16, within: f64) -> Field {
        let Some(here) = self.meadow(place) else { return Field::flat(GroundInk::Meadow) };
        let Some(c) = &self.crops[here.crop] else { return Field::flat(GroundInk::Meadow) };
        let until = after(self.day, c.of.reap as i32);
        let tall = Field { ink: GroundInk::HayGrass, high: 0.55 };
        if here.growth == Growth::Ripe {
            let days = (here.gone - within) * here.days;
            return if days < 0.0 { tall } else { Field::flat(if days < 4.0 { GroundInk::Swath } else { GroundInk::Mown }) };
        }
        let since = after(c.of.reap as i32, self.day);
        if since < 34 { return Field::flat(GroundInk::Mown); }
        if until < 45 { return Field { high: 0.55 * maths::ease(45.0, 12.0, until as f64) as f32, ..tall }; }
        Field::flat(GroundInk::Meadow)
    }
}

impl Round {
    /// Shares out fields, which come in the order in which they are worked, among as many gangs as so many
    /// hectares keep busy. Each gang goes over its own one after the other, and each is as long at it as
    /// the crop is in the field.
    fn of(own: Vec<(u16, f64)>, ha: f32) -> Round {
        let gangs = ((ha as f64 / A_GANG_HA).round() as usize).clamp(1, GANGS).min(own.len().max(1));
        let whole: f64 = own.iter().map(|o| o.1).sum::<f64>().max(1.0e-9);
        let mut lists: Vec<Vec<(u16, f64)>> = vec![Vec::new(); gangs];
        let mut gone = 0.0;
        for (n, (place, wide)) in own.iter().enumerate() {
            // Every gang has a field to begin with.
            let gang = (((gone + wide / 2.0) / whole * gangs as f64) as usize).min(gangs - 1).min(n).max((n + gangs).saturating_sub(own.len()));
            lists[gang].push((*place, *wide));
            gone += wide;
        }
        let own = lists
            .into_iter()
            .enumerate()
            .flat_map(|(gang, list)| {
                let whole: f64 = list.iter().map(|l| l.1).sum::<f64>().max(1.0e-9);
                let mut gone = 0.0;
                list.into_iter()
                    .map(|(place, wide)| {
                        let from = gone / whole;
                        gone += wide;
                        Turn { place, gang, from, to: gone / whole }
                    })
                    .collect::<Vec<_>>()
            })
            .collect();
        Round { own, gangs }
    }

    fn turn(&self, place: u16) -> Turn {
        // A strip that is not sown with the rest of its field is worked when the field is in which its
        // place lies. So is ground that is seen from too far off to have fields.
        let turn = self.own.iter().min_by_key(|t| t.place.abs_diff(place)).copied().unwrap_or(Turn { place, gang: 0, from: 0.0, to: 1.0 });
        if turn.place == place { turn } else { let at = (turn.from + turn.to) / 2.0; Turn { from: at, to: at + 0.02, ..turn } }
    }

    /// How far across a field it goes, if all gangs have come so far on their rounds: nought or less where
    /// it has not come to it, and one or more where it is past it.
    fn reaches(&self, place: u16, round: f64) -> f64 { let t = self.turn(place); (round - t.from) / (t.to - t.from).max(1.0e-6) }
}

impl Now {
    fn here(&self, crop: usize, place: u16) -> Here {
        let turn = self.round.turn(place);
        let wide = (turn.to - turn.from).max(1.0e-6);
        let (done, stands) = (self.of.done as f64, self.of.stands as f64);
        // Only what stands is brought in, and in as many days as if it were all.
        let (come, days, sown) = match self.of.growth {
            Growth::Sowing => (done, SOWN_IN as f64 * wide, 1.0),
            Growth::Ripe => (done * stands, REAPED_IN as f64 * wide / stands.max(0.01), stands),
            Growth::Growing | Growth::Bare => (done, REAPED_IN as f64 * wide, stands),
        };
        Here { crop, growth: self.of.growth, gone: (come - turn.from) / wide, days, sown: ((sown - turn.from) / wide).clamp(0.0, 1.0), gang: turn.gang, gangs: self.round.gangs }
    }

    /// Standing, from sown to ripe.
    fn grown(&self, season: f32) -> Field {
        let g = season as f64;
        let up = |from: f64, to: f64| maths::ease(from, to, g);
        // What is sown in autumn stands low until the spring.
        let winters = after(self.of.sow as i32, self.of.reap as i32) > 230;
        let (blades, tall) = if winters { (0.10, [0.52, 0.80]) } else { (0.13, [0.22, 0.68]) };
        let (ink, high) = match self.looks {
            _ if g < blades => (GroundInk::Sown, 0.0),
            Looks::Corn | Looks::Tall => {
                let most = if self.looks == Looks::Corn { 1.15 } else { 2.1 };
                let ink = match g {
                    g if g < tall[0] => GroundInk::Blades,
                    g if g < 0.83 => GroundInk::Green,
                    g if g < 0.92 => GroundInk::Turning,
                    _ => GroundInk::Ripe,
                };
                (ink, 0.1 + (most - 0.1) * up(tall[0] - 0.08, tall[1]))
            }
            Looks::Flax => (if (0.56..0.70).contains(&g) { GroundInk::Bloom } else if g < 0.88 { GroundInk::Green } else { GroundInk::Turning }, 0.8 * up(0.15, 0.6)),
            Looks::Roots => (GroundInk::Roots, 0.45 * up(0.15, 0.6)),
            Looks::Clover => (GroundInk::Clover, 0.4 * up(0.1, 0.6)),
            Looks::Paddy => (if g < 0.45 { GroundInk::Paddy } else if g < 0.85 { GroundInk::Green } else { GroundInk::Ripe }, 0.9 * up(0.2, 0.7)),
            Looks::Cotton => (if g < 0.8 { GroundInk::Roots } else { GroundInk::Cotton }, 1.0 * up(0.15, 0.6)),
        };
        // In steps, so that a field is not made anew for a hand's breadth.
        Field { ink, high: ((high * 6.0).round() / 6.0) as f32 }
    }
}

/// Where a crop has just been brought in: stubble, or the ground out of which roots were lifted.
fn cut(l: Looks) -> Field { Field::flat(match l { Looks::Roots => GroundInk::Ploughed, Looks::Clover => GroundInk::Mown, _ => GroundInk::Stubble }) }
