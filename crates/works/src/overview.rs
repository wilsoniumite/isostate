//! What everybody asks who looks about on a day: founders, masters who decide for a year, and whoever thinks of a pit of his own.
//!
//! Some fifty of them weigh a dozen goods in several towns each, and none of them does anything before all have looked. So what they all ask is worked out once,
//! before the first of them looks, and thrown away after the last: from then on works begin and end. Everybody who comes at another hour, such as the page that
//! says why nobody makes a thing, asks the works and the ground themselves and hears the same.
//!
//! * **Who makes a good in a town** or will once his plant stands. One works in fifty does.
//! * **In which beds there is still enough for a works,** by good. Nine beds in ten are heaps with a few barrows of rubble in each.
//! * **Which ore he has heard of who lives among these towns.** Whoever thinks of iron asks it once for each thing that a furnace needs, and so does his neighbour.
//!
//! What stays from day to day is where one would dig in a bed who comes from this town or that, and on which piece of ground that lies ([`Outcrops`]): an outline that is
//! the same has the same corner nearest to a town, and a piece of ground is only ever cut into smaller ones, so whoever knows where a spot lay looks among the pieces
//! of that. How deep the ore lies there is asked every day afresh, because people move earth.

use crate::Works;
use crate::given::HORIZON;
use crate::mine;
use crate::sums::plant_of;
use base::*;
use board::{LivesOn, Look};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, PoisonError, RwLock};

/// A bed of ore, the town in which that ore would sell, and the spot at which one would dig.
pub type Dig = (BedId, TownId, Spot);
type Asked = (GoodId, Vec<TownId>);

#[derive(Debug, Default)]
pub(crate) struct Overview {
    /// Town and good, sorted, and beside each the works that makes it there.
    makes: Vec<(TownId, GoodId)>,
    makers: Vec<WorksId>,
    /// By good.
    beds: Vec<Vec<Bed>>,
    said: RwLock<BTreeMap<Asked, Arc<Vec<Dig>>>>,
}

/// A bed that still holds enough, in the order of their numbers; and where in it one digs who comes from the towns that were asked for.
#[derive(Debug)]
struct Bed { id: BedId, middle: Spot, outline: Key, from: Mutex<Vec<Outcrop>> }

/// Where one would dig in a bed who comes from the nearest of the towns that he knows, and on which pieces of ground that lies: the spot nearest to the town, and
/// where that lies deep the nearest at which the bed comes to the surface. As it was on some day.
#[derive(Clone, Copy, Debug)]
struct Outcrop { from: TownId, town: Spot, day: Day, at: Ground, top: Option<Ground> }
type Ground = (Spot, Option<TractId>);

/// The outcrops that were asked for on the days before, in the order of the beds, each with the outline that the bed had.
#[derive(Clone, Debug, Default)]
pub(crate) struct Outcrops(Vec<(BedId, Key, Vec<Outcrop>)>);

fn left(lode: &land::Lode) -> f64 { lode.left.iter().map(|a| a.to_f64()).sum() }

/// Tonnes that have to lie in a place before anybody thinks of a works there: what keeps one of the usual size busy for as long as founders reckon ahead ([`HORIZON`]). In 1836 a country had 380 beds of gravel with sixty million tonnes in each, and
/// beside them twelve thousand heaps where a house had stood, half of them of less than two tonnes. Whoever thought of a pit went to see a few of all these and found nothing but heaps; and where one was large
/// enough to pay he had dug it away in a year or two: of the works on heaps in a country of 1885 more than half stood empty on what they had used up. Heaps are for those who go through them by hand
/// ([`crate::commons`]), and for a works only where a mine or a town has left a hill.
fn enough_of(look: &Look, good: GoodId) -> f64 {
    let year = |r: &RecipeId| {
        let (b, r) = (&look.facts.builds[plant_of(look, *r)?], &look.facts.recipes[*r]);
        r.digs?;
        Some(1.0f64.clamp(b.sizes[0], b.sizes[1].max(b.sizes[0])) * r.runs_a_year * r.makes.iter().find(|m| m.0 == good)?.1 * mine::tonnes(look, good))
    };
    look.facts.find.made_by[good].iter().filter_map(year).min_by(f64::total_cmp).map_or(0.0, |t| t * look.given(&HORIZON)).max(1.0)
}

impl Overview {
    pub fn of(all: &Works, look: &Look, known: Outcrops) -> Overview {
        let mut of_works: Vec<(TownId, GoodId, WorksId)> = Vec::new();
        for (t, list) in all.by_town.iter().enumerate() {
            for (id, w) in list.iter().map(|id| (*id, &all.works[*id])) {
                let recipes = w.lines.iter().map(|l| l.recipe).chain(w.coming.iter().map(|c| c.recipe));
                of_works.extend(recipes.flat_map(|r| &look.facts.recipes[r].makes).map(|(good, _)| (TownId::new(t), *good, id)));
            }
        }
        of_works.sort_unstable();
        of_works.dedup();
        let mut beds: Vec<Vec<Bed>> = (0..look.facts.goods.len()).map(|_| Vec::new()).collect();
        let mut known = known.0.into_iter().peekable();
        let enough: Vec<f64> = look.facts.ores.iter().map(|(_, o)| enough_of(look, o.good)).collect();
        for (id, middle, lode) in look.board.beds_left(look.land).iter().map(|l| (l.bed, l.middle, &look.land.beds[l.bed])).filter(|l| left(l.2) > enough[l.2.bed.ore.index()]) {
            let (good, outline) = (look.facts.ores[lode.bed.ore].good, outline(&lode.edge));
            while known.next_if(|k| k.0 < id).is_some() {}
            let from = known.next_if(|k| k.0 == id).filter(|k| k.1 == outline).map_or(Vec::new(), |k| k.2);
            beds[good.index()].push(Bed { id, middle, outline, from: Mutex::new(from) });
        }
        Overview { makes: of_works.iter().map(|m| (m.0, m.1)).collect(), makers: of_works.iter().map(|m| m.2).collect(), beds, said: RwLock::default() }
    }

    /// In the order of their numbers.
    pub fn makers(&self, town: TownId, good: GoodId) -> &[WorksId] {
        let from = self.makes.partition_point(|m| *m < (town, good));
        &self.makers[from..from + self.makes[from..].partition_point(|m| *m == (town, good))]
    }

    /// What is worth knowing tomorrow.
    pub fn outcrops(self) -> Outcrops {
        let mut all: Vec<(BedId, Key, Vec<Outcrop>)> = self.beds.into_iter().flatten().map(|b| (b.id, b.outline, b.from.into_inner().unwrap_or_default())).filter(|b| !b.2.is_empty()).collect();
        all.sort_unstable_by_key(|o| o.0);
        Outcrops(all)
    }

    fn lodes(&self, look: &Look, good: GoodId, towns: &[TownId]) -> Arc<Vec<Dig>> {
        let asked = (good, towns.to_vec());
        if let Some(said) = self.said.read().unwrap_or_else(PoisonError::into_inner).get(&asked) { return Arc::clone(said); }
        let beds = self.beds.get(good.index()).into_iter().flatten().map(|b| (b.id, b.middle, Some(b)));
        let found = Arc::new(digs(look, beds, towns));
        self.said.write().unwrap_or_else(PoisonError::into_inner).insert(asked, Arc::clone(&found));
        found
    }
}

/// Lodes of which somebody in the first of these towns has heard, that still hold ore enough for a works, and whose ore would be
/// brought to one of them. Of each the spot nearest to the town; and where that lies deep, the
/// nearest one at which the bed comes to the surface as well, if there is any.
pub fn lodes_of(all: &Works, look: &Look, good: GoodId, towns: &[TownId]) -> Arc<Vec<Dig>> {
    if let Some(o) = &all.overview { return o.lodes(look, good, towns); }
    let enough = enough_of(look, good);
    let beds = look.land.beds.iter().filter(|(_, l)| look.facts.ores[l.bed.ore].good == good && left(l) > enough).map(|(id, l)| (id, l.edge.middle(), None));
    Arc::new(digs(look, beds, towns))
}

fn digs<'b>(look: &Look, beds: impl Iterator<Item = (BedId, Spot, Option<&'b Bed>)>, towns: &[TownId]) -> Vec<Dig> {
    let Some(here) = towns.first() else { return Vec::new() };
    let there: Vec<(TownId, Spot)> = towns.iter().map(|t| (*t, &look.board.towns[*t])).filter(|t| t.1.gone.is_none()).map(|(id, t)| (id, t.middle)).collect();
    let mut out = Vec::new();
    for (id, middle, kept) in beds {
        if !look.board.has_heard_of_bed(*here, LivesOn::Business, id) { continue; }
        // A large bed runs under several towns; each digs where it is nearest.
        let Some(from) = there.iter().min_by(|a, b| a.1.far(middle).total_cmp(&b.1.far(middle)).then(a.0.cmp(&b.0))).map(|t| t.0) else { continue };
        let outcrop = kept.map_or_else(|| Outcrop::of(look, id, middle, from, None), |b| b.dug_from(look, from));
        for (at, tract) in std::iter::once(outcrop.at).chain(outcrop.top) {
            let market = tract.and_then(|t| look.board.tracts.get(t)).and_then(|t| t.market).unwrap_or(from);
            if towns.contains(&market) { out.push((id, market, at)); }
        }
    }
    out
}

/// Two outlines that have the same of these are the same.
fn outline(edge: &Ring) -> Key { edge.0.iter().fold(Key::default(), |k, s| k.and((s.x as u32 as u64) << 32 | s.y as u32 as u64)) }

impl Bed {
    fn dug_from(&self, look: &Look, from: TownId) -> Outcrop {
        let find = |all: &[Outcrop]| all.iter().position(|o| o.from == from);
        let was = { let all = self.from.lock().unwrap_or_else(PoisonError::into_inner); find(&all).map(|n| all[n]) };
        if let Some(o) = was.filter(|o| o.day == look.day) { return o; }
        let new = Outcrop::of(look, self.id, self.middle, from, was);
        let mut all = self.from.lock().unwrap_or_else(PoisonError::into_inner);
        match find(&all) { Some(n) => all[n] = new, None => all.push(new) }
        new
    }
}

impl Outcrop {
    /// `was` is the same as it was on another day, when the bed had this outline already.
    fn of(look: &Look, bed: BedId, middle: Spot, from: TownId, was: Option<Outcrop>) -> Outcrop {
        let old = |at: Spot| was.iter().flat_map(|w| std::iter::once(w.at).chain(w.top)).find(|s| s.0 == at).and_then(|s| s.1);
        let on = |at: Spot| (at, old(at).map_or_else(|| look.land.tract_at(at), |t| Some(look.land.tract_within(t, at))));
        let town = look.board.towns[from].middle;
        let at = was.filter(|w| w.town == town).map_or_else(|| mine::nearest_spot(look, bed, middle, town), |w| w.at.0);
        Outcrop { from, town, day: look.day, at: on(at), top: mine::at_the_top(look, bed, town, at).map(on) }
    }
}
