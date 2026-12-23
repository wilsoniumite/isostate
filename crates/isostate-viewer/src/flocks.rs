//! A game's sheep and cattle (Lexi, 23 December 2026: "Start sheep and cattle"; "Stock on the
//! grass" of docs/designs/assets-1.0.md). They graze the year's pasture on a planet's land, as its
//! towns' goods say: the wool a town made in the year took so many sheep, its milk and its meat so
//! many cattle, each its keep of grass, and what is left of the grass it grew was mown for hay
//! (`Kept`, by matter's own cards). A field is the sheep's, the cattle's or hay by the grass each of
//! the three takes of its town's, so a town that turns from wool to milk is seen to, and a hay
//! field stands empty.
//!
//! Each flock has a round of ground to itself, its fold (`Folds`): in one field, clear of its
//! hedges, the roads, the farmsteads, the works' yards and the rivers, and of any wood or heath that
//! runs into it (`Country::room`). It never leaves it, walking about in it as the wild animals do on
//! theirs (showcase/roam.rs), out of the trees (`Thicket`). It keeps to the same field from year to
//! year for as long as that is pasture.
//!
//! By their place's year (conditions.rs): where it has a winter the sheep stand out in it in their
//! long fleeces, without the lambs of the summer, and the cattle are in their byres; anywhere else
//! both are out the year round.

use std::collections::HashMap;

use bevy::math::Vec2;
use isostate_gen::fauna::Form;
use isostate_gen::hash2;

use crate::replay::Replay;
use crate::showcase::roam::{Seen, Shown, STEPS};
use crate::showcase::what::{capital, Words};
use crate::showcase::wilds::{Beast, Thicket, FARMED};
use crate::world::{self, Ground, YearLand};
use crate::{fields, wildlife};

/// What a sheep gives of wool in a year, and the grass it and a cow eat in one, kilograms; and the
/// grass a kilogram of milk takes, and one of meat: matter's cards "keep sheep (a sheep a year)" and
/// "keep a dairy cow (a year)" (crates/isostate-matter/src/living.rs), the cow's grass shared among
/// what she gives as the game's milk and meat take it (data/matter/content.toml).
const WOOL: f32 = 3.0;
const SHEEP_EATS: f32 = 550.0;
const COW_EATS: f32 = 3500.0;
const MILK_TAKES: f32 = 0.98;
const MEAT_TAKES: f32 = 6.5625;

/// What a unit of a good of weight 1 weighs, kilograms (data/content.toml: grain's `unit_t`).
const UNIT_KG: f32 = 18.1;

/// The spots a flock may stand on are this far apart, in cells: about as many animals to the
/// square of pasture as the wild ones are to the square of wild land (wildlife.rs).
const SPOT: f32 = 0.7;

/// The least room a flock takes and the most it uses, from the middle of its fold, in cells.
const ROOM: [f32; 2] = [0.05, 0.17];

/// How far from a hedge a fold keeps, from a road, and from a farmstead's middle, in cells.
const HEDGE: f32 = 0.022;
const ROAD: f32 = 0.035;
pub const FARMSTEAD: f32 = 0.085;

/// The numbers the flocks' spots are put by.
const SEED: i32 = 1753;

/// What the grass a town's land grew in a year fed, kilograms: its sheep, its cattle, and what was
/// mown for hay.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Kept {
    pub sheep: f32,
    pub cattle: f32,
    pub hay: f32,
}

impl Kept {
    /// By a year's wool, milk and meat and the grass of its meadows, kilograms.
    pub fn by(wool: f32, milk: f32, meat: f32, grass: f32) -> Kept {
        let cattle = MILK_TAKES * milk + MEAT_TAKES * meat;
        Kept { sheep: wool / WOOL * SHEEP_EATS, cattle, hay: (grass - cattle).max(0.0) }
    }

    /// Town `t`'s in year `k`, if the run kept what its towns made.
    pub fn of(r: &Replay, k: usize, t: usize) -> Option<Kept> {
        let made = |name: &str| -> Option<f32> {
            let g = r.header.goods.iter().position(|g| g.name == name)?;
            Some(r.holds.made(k, t, g, r.header.goods.len())? * r.header.goods[g].weight.unwrap_or(1.0) * UNIT_KG)
        };
        Some(Kept::by(made("wool")?, made("milk").unwrap_or(0.0), made("meat").unwrap_or(0.0), made("grass").unwrap_or(0.0)))
    }

    /// How many head of a kind.
    pub fn head(&self, form: Form) -> f32 {
        if form == Form::Cattle { self.cattle / COW_EATS } else { self.sheep / SHEEP_EATS }
    }

    /// Whose a field is, by its own number from nought to 1: the cattle's, the sheep's, or neither's.
    pub fn field(&self, number: f32) -> Option<Form> {
        let at = number * (self.sheep + self.cattle + self.hay);
        if at < self.cattle {
            Some(Form::Cattle)
        } else {
            (at < self.cattle + self.sheep).then_some(Form::Sheep)
        }
    }
}

/// What the card says of one of them (what_here.rs): its name; a young one, and what it is doing;
/// and how many of its kind the market town it is by keeps in year `k`.
pub fn words(r: &Replay, k: usize, seen: &Seen) -> Words {
    let b = &seen.b;
    let doing = if young(b) { format!("{}, {}", if b.form == Form::Cattle { "Calf" } else { "Lamb" }, seen.now.word()) } else { capital(seen.now.word()) };
    let cell = (b.at.y as usize).min(r.h - 1) * r.w + (b.at.x as usize).min(r.w - 1);
    let town = crate::overlay::market(r, k.min(r.ny - 1), cell);
    let kept = town.and_then(|t| Some(format!("{} market: {} {}", r.header.towns[t].name, crate::ui::thousands(two_figures(Kept::of(r, k.min(r.ny - 1), t)?.head(b.form))), b.form.name())));
    Words { name: capital(b.form.name()), about: [doing].into_iter().chain(kept).collect::<Vec<_>>().join("\n") }
}

/// A number to its first two figures: a count worked out from what its animals gave.
fn two_figures(v: f32) -> f32 {
    let by = 10f32.powf((v.max(1.0).log10().floor() - 1.0).max(0.0));
    (v / by).round() * by
}

/// Whether it is a lamb or a calf.
fn young(b: &Beast) -> bool {
    b.size < isostate_gen::fauna::YOUNG
}

/// The least and the most of a kind in a flock or a herd, its share of young in summer, and their
/// least size.
fn flock_of(form: Form) -> ([u32; 2], f32, f32) {
    if form == Form::Cattle { ([2, 6], 0.2, 0.55) } else { ([4, 11], 0.3, 0.55) }
}

/// The rounds of ground the flocks keep to (`Country::room`), each its middle and how far it
/// reaches, by the cells they touch.
#[derive(Clone, Debug, Default)]
pub struct Folds(HashMap<(i32, i32), Vec<(Vec2, f32)>>);

impl Folds {
    pub fn add(&mut self, mid: Vec2, room: f32) {
        let (lo, hi) = ((mid - room).floor().as_ivec2(), (mid + room).floor().as_ivec2());
        for j in lo.y..=hi.y {
            for i in lo.x..=hi.x {
                self.0.entry((i, j)).or_default().push((mid, room));
            }
        }
    }

    /// Whether a spot is in one of them.
    pub fn covers(&self, p: Vec2) -> bool {
        let c = p.floor().as_ivec2();
        self.0.get(&(c.x, c.y)).is_some_and(|v| v.iter().any(|&(mid, room)| mid.distance_squared(p) <= room * room))
    }
}

/// A year's flocks and herds, in sets by when they are out, and the folds they keep to.
#[derive(Default)]
pub struct Flocks {
    pub sets: Vec<(Shown, Vec<Beast>)>,
    pub folds: Folds,
}

impl Flocks {
    /// How many there are of each, the sheep's winter flocks the same sheep again, and where a few
    /// of them stand, for a picture's `look:` (for `ISOSTATE_TIMING`).
    pub fn said(&self) -> String {
        let n = |form: Form, winter: bool| self.sets.iter().flat_map(|(_, b)| b).filter(|b| b.form == form && b.winter == winter).count();
        let at = |form: Form| {
            let firsts: Vec<&Beast> = self.sets.iter().flat_map(|(_, b)| b).filter(|b| b.form == form && !b.winter && b.leader.is_none()).collect();
            firsts.iter().step_by((firsts.len() / 8).max(1)).map(|b| format!("{:.2},{:.2}", b.at.x, b.at.y)).collect::<Vec<_>>().join(" ")
        };
        let [sheep, cattle] = [Form::Sheep, Form::Cattle].map(|form| (n(form, false), at(form)));
        format!("{} sheep, as at {}, {} in their winter fleeces, and {} cattle, as at {}, on the pastures", sheep.0, sheep.1, n(Form::Sheep, true), cattle.0, cattle.1)
    }
}

/// A year's country as its flocks find it.
pub struct Country<'a> {
    pub r: &'a Replay,
    pub g: &'a Ground,
    pub k: usize,
    pub land: &'a YearLand,
    /// where the trees and the farmsteads stand
    pub thicket: &'a Thicket,
    /// how far a spot is from the nearest road drawn, if one is within a reach
    pub road: &'a (dyn Fn(Vec2, f32) -> Option<f32> + Sync),
    /// whether a spot is off the works' yards, the churchyards, the railway and the canals, with a
    /// few steps to spare
    pub open: &'a (dyn Fn(Vec2) -> bool + Sync),
}

impl Country<'_> {
    fn pasture(&self, p: Vec2) -> bool {
        self.land.at(world::place_at(self.g, p.x, p.y)).0 == world::PASTURE
    }

    /// The round of ground a flock has about a spot: moved off the hedge nearest it until its field
    /// has room, and as wide as its field, the roads and the water leave it, all of it pasture. None
    /// where there is not room for one, nor in a marsh.
    fn room(&self, at: Vec2) -> Option<(Vec2, f32)> {
        let (bl, pc, _) = fields::parcel(at);
        let parcel = self.g.land.index(bl.i, bl.j, pc.id);
        // (open range has no hedges: `YearLand::range`)
        let (mid, mut room) = if self.land.range.get(parcel).is_some_and(|&x| x) {
            (at, ROOM[1])
        } else {
            let field = |p: Vec2| {
                let (bl, pc, _) = fields::parcel(p);
                fields::field(&bl, pc, self.land.depth[self.g.land.index(bl.i, bl.j, pc.id)] as u32)
            };
            let (mut mid, mut f) = (at, field(at));
            let key = fields::field_key(&f);
            for _ in 0..5 {
                let short = ROOM[1] + HEDGE - f.edge;
                if short <= 0.0 {
                    break;
                }
                let to = mid - f.toward * short.min(0.08);
                let there = field(to);
                if fields::field_key(&there) != key || there.edge <= f.edge {
                    break;
                }
                (mid, f) = (to, there);
            }
            (mid, (f.edge - HEDGE).min(ROOM[1]))
        };
        if let Some(d) = (self.road)(mid, room + ROAD) {
            room = room.min(d - ROAD);
        }
        room = room.min(world::water_dist(self.g, mid.x, mid.y) - wildlife::RIVER);
        // looked at at its middle and at eight ways out of it, half way and at its edge
        let good = |p: Vec2| self.pasture(p) && (self.open)(p);
        let whole = |room: f32| (0..16).all(|a| good(mid + room * [0.5, 1.0][a % 2] * Vec2::from_angle((a / 2) as f32 * std::f32::consts::FRAC_PI_4)));
        while room >= ROOM[0] && !whole(room) {
            room *= 0.75;
        }
        (room >= ROOM[0] && good(mid) && world::marsh_at(self.g, mid.x, mid.y) <= 0.0).then_some((mid, room))
    }
}

/// A flock's or a herd's place: its number, its fold, and whose it is.
struct Fold {
    id: i32,
    mid: Vec2,
    room: f32,
    form: Form,
}

/// A year's flocks and herds, set down on its pastures: a spot's field by its own number the
/// sheep's, the cattle's or hay, as its town's goods share its grass (`Kept::field`), so that the
/// same fields have them from year to year but for the few that change over.
pub fn set_down(c: &Country) -> Flocks {
    use rayon::prelude::*;
    let r = c.r;
    let kept: Vec<Option<Kept>> = (0..r.n_towns).map(|t| Kept::of(r, c.k, t)).collect();
    let (nx, nz) = ((r.w as f32 / SPOT) as i32, (r.h as f32 / SPOT) as i32);
    let fold = |i: i32, j: i32| {
        let id = j * nx + i;
        let coin = |q: i32| hash2(id, q, SEED);
        let at = Vec2::new((i as f32 + 0.5 + 0.8 * (coin(1) - 0.5)) * SPOT, (j as f32 + 0.5 + 0.8 * (coin(2) - 0.5)) * SPOT);
        if !c.pasture(at) {
            return None;
        }
        let cell = (at.y as usize).min(r.h - 1) * r.w + (at.x as usize).min(r.w - 1);
        let form = (*kept.get(crate::overlay::market(r, c.k, cell)?)?)?.field(coin(3))?;
        let (mid, room) = c.room(at)?;
        Some(Fold { id, mid, room, form })
    };
    let folds: Vec<Fold> = (0..nz).into_par_iter().flat_map_iter(|j| (0..nx).filter_map(move |i| fold(i, j))).collect();
    // each place's winter, for those that have one
    let winters: Vec<Option<u128>> = c.g.conditions.places.iter().map(|p| p.has_winter().then(|| wildlife::steps_bits(&p.lean_steps(STEPS)))).collect();
    let mut out = Flocks::default();
    for f in &folds {
        put(&mut out, c, f, &winters);
    }
    out
}

/// One flock or herd put in its fold, in the sets it is out in by its place's winter.
fn put(out: &mut Flocks, c: &Country, f: &Fold, winters: &[Option<u128>]) {
    let coin = |q: i32| hash2(f.id, q, SEED + 1);
    let Some(place) = c.g.conditions.ragged_place_at(f.mid.x, f.mid.y, (coin(1), coin(2))) else { return };
    let first = flock(f, place, c.thicket);
    if first.is_empty() {
        return;
    }
    out.folds.add(f.mid, f.room);
    let mut add = |shown: Shown, beasts: Vec<Beast>| {
        let set = match out.sets.iter().position(|(s, _)| *s == shown) {
            Some(s) => s,
            None => {
                out.sets.push((shown, Vec::new()));
                out.sets.len() - 1
            }
        };
        let set = &mut out.sets[set].1;
        let base = set.len();
        set.extend(beasts.into_iter().map(|b| Beast { leader: b.leader.map(|l| l + base), ..b }));
    };
    match winters[place] {
        Some(bits) => {
            if f.form == Form::Sheep {
                add(Shown::Steps(bits), first.iter().filter(|b| !young(b)).map(|b| Beast { winter: true, ..*b }).collect());
            }
            add(Shown::Steps(!bits), first);
        }
        None => add(Shown::Always, first),
    }
}

/// The animals of a flock about its fold, the first of them grown and the rest keeping with it,
/// each clear of the trees and of the others.
fn flock(f: &Fold, place: usize, thicket: &Thicket) -> Vec<Beast> {
    let coin = |q: i32| hash2(f.id, q, SEED + 2);
    let form = f.form;
    let ([lo, hi], lambs, least) = flock_of(form);
    let length = form.length();
    // as many as stand about it with a length or so between them
    let holds = (f.room * f.room * std::f32::consts::PI / (2.6 * length * length)) as u32;
    let hi = hi.min(holds.max(lo));
    let n = lo + (coin(1) * (hi - lo + 1) as f32) as u32;
    let heading = coin(2) * std::f32::consts::TAU;
    // close together, however large its field
    let about = (1.4 * length * (n as f32).sqrt()).min(f.room - 0.3 * length);
    // a flock is of one breed, but for the odd one: its coat by its own number (fauna.rs)
    let breed = coin(3);
    let mut out: Vec<Beast> = Vec::new();
    for m in 0..n as i32 {
        let c = |q: i32| coin(100 + 40 * m + q);
        let grown = out.is_empty() || c(1) >= lambs;
        let size = if grown { 0.92 + 0.16 * c(2) } else { least + 0.12 * c(2) };
        let spot = (0..10).map(|t| f.mid + about * c(10 + 2 * t).sqrt() * Vec2::from_angle(c(11 + 2 * t) * std::f32::consts::TAU));
        let round = 0.35 * length * size;
        let Some(at) = spot.into_iter().find(|&p| thicket.clear(p, round) && out.iter().all(|b| b.at.distance(p) > 0.85 * length)) else { continue };
        let leader = (!out.is_empty()).then_some(0);
        let tint = if form == Form::Cattle || c(3) < 0.12 { c(4) } else { breed };
        out.push(Beast {
            kind: FARMED,
            place,
            form,
            at,
            heading: heading + (c(5) - 0.5) * 1.6,
            size,
            male: false,
            winter: false,
            tint: tint.min(0.999),
            grazing: c(6) < 0.6,
            leader,
            offset: out.first().map_or(Vec2::ZERO, |l| at - l.at),
            perched: None,
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::conditions::Field;
    use crate::living::Catalogue;

    /// The made-up island (world.rs), all of its east half pasture, the north of it the High
    /// Coast's and the south the Serengeti's, about one market town that made so much wool and milk
    /// in the year, and grew so much grass on its meadows (tonnes), and made no meat.
    fn island(made: [f32; 3]) -> (Replay, Ground, YearLand) {
        let mut r = crate::world::tests::island();
        for c in 0..r.n {
            if r.mix_a[c] == world::PASTURE {
                (r.mix_b[c], r.mix_s[c]) = (world::PASTURE, 255);
            }
        }
        let node = 5 * r.w + 5;
        r.header.towns = vec![serde_json::from_value(serde_json::json!({"name": "Ashby", "node": node, "founded": 1700})).unwrap()];
        r.header.goods = ["wool", "milk", "grass", "meat"].map(|n| serde_json::from_value(serde_json::json!({"name": n, "label": n, "weight": 1.0})).unwrap()).to_vec();
        r.n_towns = 1;
        r.catch = r.terrain.iter().map(|&t| (t > 0) as _).collect();
        r.holds.made = [made[0], made[1], made[2], 0.0].map(|t| t * 1000.0 / UNIT_KG).to_vec();
        r.holds.made_towns = 1;
        let mut g = world::build_ground(&r);
        let mut field = Field::new(r.w, r.h);
        for z in 0..r.h {
            for x in 0..r.w {
                field.lay(x, z, Catalogue::standard().place(if z < 6 { "Örnsköldsvik" } else { "Serengeti" }).unwrap(), 1.0);
            }
        }
        g.conditions = field;
        let land = world::year_land(&r, &g, 0);
        (r, g, land)
    }

    /// As much grass to its sheep as to its cattle, and none mown.
    const HALF: [f32; 3] = [3.0, 550.0 / 0.98, 0.0];

    /// Its flocks, with a line of trees across its pastures and a road down them.
    fn flocks(made: [f32; 3]) -> (Ground, YearLand, Thicket, Flocks) {
        let (r, g, land) = island(made);
        let mut thicket = Thicket::over(Vec2::ZERO, Vec2::new(r.w as f32, r.h as f32));
        for i in 0..60 {
            thicket.add(Vec2::new(7.0 + 0.1 * i as f32, 4.3), 0.03);
        }
        let road = |p: Vec2, reach: f32| Some((p.x - 9.5).abs()).filter(|&d| d < reach);
        let f = set_down(&Country { r: &r, g: &g, k: 0, land: &land, thicket: &thicket, road: &road, open: &|p| p.y < 9.5 });
        (g, land, thicket, f)
    }

    fn count(f: &Flocks, form: Form, winter: bool) -> usize {
        f.sets.iter().flat_map(|(_, b)| b).filter(|b| b.form == form && b.winter == winter).count()
    }

    /// Every sheep and every cow stands on pasture in a fold, clear of the trees, the road and the
    /// ground kept from it, and its whole fold within one field, so that none walks through a hedge.
    #[test]
    fn a_flock_keeps_to_one_field_of_pasture() {
        let (g, land, thicket, f) = flocks(HALF);
        assert!(count(&f, Form::Sheep, false) > 10 && count(&f, Form::Cattle, false) > 3, "{}", f.said());
        for b in f.sets.iter().flat_map(|(_, b)| b) {
            assert_eq!(land.at(world::place_at(&g, b.at.x, b.at.y)).0, world::PASTURE, "{} at {}", b.form.name(), b.at);
            assert!(f.folds.covers(b.at) && thicket.clear(b.at, 0.3 * b.form.length() * b.size) && (b.at.x - 9.5).abs() >= ROAD && b.at.y < 9.5, "{} at {}", b.form.name(), b.at);
        }
        for &(mid, room) in f.folds.0.values().flatten() {
            let key = |p: Vec2| {
                let (bl, pc, _) = fields::parcel(p);
                let i = g.land.index(bl.i, bl.j, pc.id);
                (!land.range[i]).then(|| fields::field_key(&fields::field(&bl, pc, land.depth[i] as u32)))
            };
            let own = key(mid);
            assert!(own.is_none() || (0..24).all(|a| key(mid + room * Vec2::from_angle(a as f32 * std::f32::consts::TAU / 24.0)) == own), "a fold {room} round at {mid}");
        }
    }

    /// The sheep follow the wool the town made and the cattle its milk and meat, each as the grass
    /// it takes; what is mown stands empty, and so do the pastures of a town that makes neither.
    #[test]
    fn a_town_s_pastures_hold_the_animals_its_goods_took() {
        // a sheep a year, and a cow's milk, meat, tallow and hide (the last two a seventh of her)
        assert_eq!(Kept::by(300.0, 0.0, 0.0, 0.0).head(Form::Sheep), 100.0);
        assert!((0.8..1.0).contains(&Kept::by(0.0, 2500.0, 80.0, 0.0).head(Form::Cattle)));
        assert_eq!(Kept::by(0.0, 100.0, 0.0, 398.0).hay, 300.0);
        let share = |k: Kept, form: Option<Form>| (0..1000).filter(|&i| k.field((i as f32 + 0.5) / 1000.0) == form).count();
        let k = Kept { sheep: 6.0, cattle: 3.0, hay: 1.0 };
        assert_eq!([Some(Form::Sheep), Some(Form::Cattle), None].map(|f| share(k, f)), [600, 300, 100]);
        assert!(flocks([0.0; 3]).3.sets.is_empty() && flocks([0.0, 0.0, 9.0]).3.sets.is_empty());
        let of = |made: [f32; 3]| {
            let f = flocks(made).3;
            [Form::Sheep, Form::Cattle].map(|form| count(&f, form, false))
        };
        let (wool, milk, hay) = (of([1.0, 0.0, 0.0]), of([0.0, 1.0, 0.0]), of([1.0, 0.0, 500.0]));
        assert!(wool[0] > 0 && wool[1] == 0 && milk[0] == 0 && milk[1] > 0, "{wool:?} {milk:?}");
        assert!(hay[0] < wool[0], "{hay:?} {wool:?}");
    }

    /// Where there is a winter the sheep are out in it in their fleeces, without lambs, and the
    /// cattle are not; where there is none, both are out the year round.
    #[test]
    fn the_cattle_are_in_for_the_winter() {
        let (g, _, _, f) = flocks(HALF);
        let mut seen = [0; 3];
        for (shown, set) in &f.sets {
            for b in set {
                let p = &g.conditions.places[b.place];
                match shown {
                    Shown::Always => {
                        assert!(!p.has_winter() && !b.winter);
                        seen[0] += 1;
                    }
                    Shown::Steps(bits) if b.winter => {
                        assert!(*bits == wildlife::steps_bits(&p.lean_steps(STEPS)) && b.form == Form::Sheep && b.size > 0.9);
                        seen[1] += 1;
                    }
                    Shown::Steps(bits) => {
                        assert!(*bits == !wildlife::steps_bits(&p.lean_steps(STEPS)));
                        seen[2] += 1;
                    }
                    _ => panic!("{shown:?}"),
                }
            }
        }
        assert!(seen.iter().all(|&n| n > 0), "{seen:?}");
    }

    #[test]
    fn a_count_is_said_to_two_figures() {
        assert_eq!([4.0, 37.0, 1249.0, 12_551.0].map(two_figures), [4.0, 37.0, 1200.0, 13_000.0]);
    }
}
