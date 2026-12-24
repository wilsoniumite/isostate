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
//! The crops move on when most of the ground is bare, so nothing changes under standing corn.

use crate::{GroundInk, When};
use base::*;
use board::{AfieldLine, Growth, Standing};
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

/// Is the season to be drawn the one of the day itself, and not one held still?
pub(crate) fn is_today(sight: &Sight, when: When) -> bool {
    let off = (sight.day.of_year() as f32 / DAYS as f32 - when.season).abs();
    off.min(1.0 - off) < 0.04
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

/// One field: whose it is, and what part of a gang's round over its crop it takes, from where to where.
#[derive(Clone, Copy, Debug)]
struct Turn { place: u16, from: f64, to: f64 }

/// One crop as it stands on the day that is drawn.
#[derive(Clone, Debug)]
struct Now { of: Standing, looks: Looks, hay: bool, own: Vec<Turn>, gangs: usize, from: f64, wide: f64 }

/// What is found on one field.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Here {
    /// Which crop of the tract, by its place in [`AfieldLine::crops`].
    pub crop: usize,
    pub growth: Growth,
    /// How far the work has gone over this field: from 0 to 1 while a gang is on it, below nought
    /// before, above one after. One more is as long as this field took.
    pub gone: f64,
    /// Days that one such round over the field takes, and gangs at work on this crop.
    pub days: f64,
    pub gangs: usize,
}

/// The fields of a tract on a day.
pub(crate) struct Year<'a> {
    pub line: &'a AfieldLine,
    day: i32,
    /// The farmer's year began on this day, and by so much the crops have moved on since the first
    /// one, this year and last.
    began: i32,
    moved: [f64; 2],
    crops: Vec<Option<Now>>,
    /// Where the last crop of the plough ends, as a share of the ploughland.
    upto: f64,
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
fn lately(s: Standing, day: i32) -> Standing {
    let since = after(s.reap as i32, day);
    let over = matches!(s.growth, Growth::Bare | Growth::Growing) && (s.growth == Growth::Bare || s.season < 0.2) && since < REAPED_IN * 2;
    if over { Standing { growth: Growth::Ripe, done: (since as f32 / REAPED_IN as f32).max(1.0), ..s } } else { s }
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
        let there = (t.m2_of(Use::Plough) as f64 / 10_000.0).max(sown).max(0.01);
        let mut upto = 0.0;
        let crops = line
            .crops
            .iter()
            .map(|s| {
                let on = of(s)?;
                let c = all.crops.get(s.crop)?;
                let kind = match on { Use::Plough => 0, Use::Meadow => 1, _ => return None };
                let state = if today { lately(*s, day) } else { usually(s, day, kind == 0) };
                let (from, wide) = if kind == 0 { (upto, s.ha as f64 / there) } else { (0.0, 1.0) };
                if kind == 0 { upto += wide; }
                let gangs = ((s.ha as f64 / A_GANG_HA).round() as usize).clamp(1, GANGS);
                let mut now = Now { of: state, looks: looks(c), hay: kind == 1, own: Vec::new(), gangs, from, wide };
                if let Some(order) = order {
                    let shift = if kind == 0 { moved[0] } else { 0.0 };
                    now.shares(&order[kind], shift);
                }
                Some(now)
            })
            .collect();
        Some(Year { line, day, began, moved, crops, upto })
    }

    /// The crop that stands on a place of the ploughland, this year (0) or last (1), and how far
    /// through its ground the place lies.
    fn crop_at(&self, place: f64, last: usize) -> Option<(usize, f64)> {
        let on = (place + self.moved[last]).rem_euclid(1.0);
        self.crops.iter().enumerate().filter_map(|(i, c)| c.as_ref().filter(|c| !c.hay).map(|c| (i, c))).find_map(|(i, c)| (on >= c.from && on < c.from + c.wide).then(|| (i, (on - c.from) / c.wide.max(1.0e-9))))
    }

    /// One of the crops of its line as it stands on the day that is drawn.
    pub fn state(&self, crop: usize) -> Option<&Standing> { self.crops.get(crop)?.as_ref().map(|c| &c.of) }

    /// Where the work stands on a field under the plough.
    pub fn plough(&self, place: u16) -> Option<Here> {
        let (i, q) = self.crop_at(place as f64 / 65535.0, 0)?;
        self.crops[i].as_ref().map(|c| c.here(i, place, q))
    }
    /// The same of a meadow.
    pub fn meadow(&self, place: u16) -> Option<Here> {
        self.crops.iter().enumerate().find_map(|(i, c)| c.as_ref().filter(|c| c.hay).map(|c| c.here(i, place, place as f64 / 65535.0)))
    }

    /// What it looks like so far across it (0 to 1, the way the work goes).
    pub fn ploughland(&self, place: u16, within: f64) -> Field {
        let at = place as f64 / 65535.0;
        let Some(here) = self.plough(place) else {
            // It rests this year. What nobody means to sow at all has grass on it before long.
            let on = (at + self.moved[0]).rem_euclid(1.0);
            return if on > self.upto * 1.5 { Field::flat(GroundInk::Meadow) } else { self.left(at) };
        };
        let Some(c) = &self.crops[here.crop] else { return self.left(at) };
        // Neighbours are never quite on the same day.
        let own = ((at * 7.31).rem_euclid(1.0) as f32 - 0.5) * 0.05;
        match here.growth {
            Growth::Sowing if within > here.gone => self.left(at),
            Growth::Sowing if within > here.gone - FRESH => Field::flat(GroundInk::Furrow),
            Growth::Sowing => Field::flat(GroundInk::Sown),
            Growth::Growing => c.grown((c.of.season + own * (1.0 - c.of.season)).clamp(0.0, 1.0)),
            Growth::Ripe if within > here.gone => c.grown(1.0),
            Growth::Ripe => c.cut(),
            Growth::Bare => {
                let since = |day: i32| after(self.began, day);
                if since(self.day) >= since(c.of.reap as i32) { c.bare(after(c.of.reap as i32, self.day)) } else { self.left(at) }
            }
        }
    }

    /// Ground as last year's crop has left it.
    fn left(&self, at: f64) -> Field {
        match self.crop_at(at, 1).and_then(|(i, _)| self.crops[i].as_ref()) {
            Some(c) => c.bare(after(c.of.reap as i32, self.day)),
            None => Field::flat(GroundInk::Fallow),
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

impl Now {
    /// Shares out its fields among its gangs. Each gang goes over its own one after the other, and
    /// each is as long at it as the crop is in the field.
    fn shares(&mut self, order: &Order, moved: f64) {
        let mut own: Vec<(f64, u16, f64)> = order
            .iter()
            .filter_map(|(place, wide)| {
                let q = ((*place as f64 / 65535.0 + moved).rem_euclid(1.0) - self.from) / self.wide.max(1.0e-9);
                (0.0..1.0).contains(&q).then_some((q, *place, *wide as f64))
            })
            .collect();
        own.sort_by(|a, b| a.0.total_cmp(&b.0));
        self.gangs = self.gangs.min(own.len().max(1));
        let whole: f64 = own.iter().map(|o| o.2).sum::<f64>().max(1.0e-9);
        let mut lists: Vec<Vec<(u16, f64)>> = vec![Vec::new(); self.gangs];
        let mut gone = 0.0;
        for (n, (_, place, wide)) in own.iter().enumerate() {
            // Every gang has a field to begin with.
            let gang = (((gone + wide / 2.0) / whole * self.gangs as f64) as usize).min(self.gangs - 1).min(n).max((n + self.gangs).saturating_sub(own.len()));
            lists[gang].push((*place, *wide));
            gone += wide;
        }
        self.own = lists
            .into_iter()
            .flat_map(|list| {
                let whole: f64 = list.iter().map(|l| l.1).sum::<f64>().max(1.0e-9);
                let mut gone = 0.0;
                list.into_iter()
                    .map(|(place, wide)| {
                        let from = gone / whole;
                        gone += wide;
                        Turn { place, from, to: gone / whole }
                    })
                    .collect::<Vec<_>>()
            })
            .collect();
    }

    /// `q` is how far through the ground of the crop the place lies: for a strip that is not sown with
    /// the rest of its field, and for ground that is seen from too far off to have fields.
    fn here(&self, crop: usize, place: u16, q: f64) -> Here {
        let turn = self.own.iter().find(|t| t.place == place).copied().unwrap_or_else(|| {
            let at = (q * self.gangs as f64).fract();
            Turn { place, from: at, to: at + 0.02 }
        });
        let wide = (turn.to - turn.from).max(1.0e-6);
        let days = match self.of.growth { Growth::Sowing => SOWN_IN, _ => REAPED_IN } as f64 * wide;
        Here { crop, growth: self.of.growth, gone: (self.of.done as f64 - turn.from) / wide, days, gangs: self.gangs }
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

    /// Where it has just been brought in: stubble, or the ground out of which roots were lifted.
    fn cut(&self) -> Field { Field::flat(match self.looks { Looks::Roots => GroundInk::Ploughed, Looks::Clover => GroundInk::Mown, _ => GroundInk::Stubble }) }
    /// And so many days later: weeds come, and the sheep go over it.
    fn bare(&self, since: i32) -> Field { if since < 80 { self.cut() } else { Field::flat(GroundInk::Fallow) } }
}
