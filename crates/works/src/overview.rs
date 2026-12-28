//! What everybody asks who looks about on a day: founders, masters who decide for a year, and whoever thinks of a pit of his own.
//!
//! Some fifty of them weigh a dozen goods in several towns each, and none of them does anything before all have looked. So what they all ask is worked out once,
//! before the first of them looks, and thrown away after the last: from then on works begin and end. Everybody who comes at another hour, such as the page that
//! says why nobody makes a thing, asks the works and the ground themselves and hears the same.
//!
//! * **Who makes a good in a town** or will once his plant stands. One works in fifty does.
//! * **In which beds there is still something,** by good. Four beds in five are heaps of rubbish that somebody has long gone through.
//! * **Which ore he has heard of who lives among these towns.** Whoever thinks of iron asks it once for each thing that a furnace needs, and so does his neighbour.
//!
//! What stays from day to day is on which piece of ground an outcrop lies ([`Outcrops`]): a piece is only ever cut into smaller ones, so whoever knows where a
//! spot lay looks among the pieces of that.

use crate::Works;
use crate::mine;
use base::*;
use board::{LivesOn, Look};
use rayon::prelude::*;
use std::collections::BTreeMap;
use std::sync::{Arc, OnceLock, PoisonError, RwLock};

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

/// A bed that still holds something, in the order of their numbers.
#[derive(Debug)]
struct Bed { id: BedId, middle: Spot, was: Option<Outcrop>, now: OnceLock<Outcrop> }

/// Where one would dig in a bed who comes from the nearest of the towns that he knows, and on which pieces of ground those spots lie.
#[derive(Clone, Copy, Debug)]
struct Outcrop { from: TownId, spots: [Option<(Spot, Option<TractId>)>; 2] }

/// The outcrops that were asked for on the days before, in the order of the beds.
#[derive(Clone, Debug, Default)]
pub(crate) struct Outcrops(Vec<(BedId, Outcrop)>);

fn holds_something(lode: &land::Lode) -> bool { lode.left.iter().any(|a| a.to_f64() > 1.0) }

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
        let live: Vec<(GoodId, BedId, Spot)> = look.land.beds.rows().par_iter().enumerate().with_min_len(4096).filter(|(_, l)| holds_something(l)).map(|(n, l)| (look.facts.ores[l.bed.ore].good, BedId::new(n), l.edge.middle())).collect();
        let mut beds: Vec<Vec<Bed>> = (0..look.facts.goods.len()).map(|_| Vec::new()).collect();
        let mut known = known.0.into_iter().peekable();
        for (good, id, middle) in live {
            while known.next_if(|k| k.0 < id).is_some() {}
            beds[good.index()].push(Bed { id, middle, was: known.next_if(|k| k.0 == id).map(|k| k.1), now: OnceLock::new() });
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
        let mut all: Vec<(BedId, Outcrop)> = self.beds.into_iter().flatten().filter_map(|b| Some((b.id, b.now.into_inner().or(b.was)?))).collect();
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

/// Lodes of which somebody in the first of these towns has heard, that still hold ore, and whose ore would be
/// brought to one of them. Of each the spot nearest to the town; and where that lies deep, the
/// nearest one at which the bed comes to the surface as well, if there is any.
pub fn lodes_of(all: &Works, look: &Look, good: GoodId, towns: &[TownId]) -> Arc<Vec<Dig>> {
    if let Some(o) = &all.overview { return o.lodes(look, good, towns); }
    let beds = look.land.beds.iter().filter(|(_, l)| look.facts.ores[l.bed.ore].good == good && holds_something(l)).map(|(id, l)| (id, l.edge.middle(), None));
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
        let kept_from = kept.map(|b| b.now.get_or_init(|| Outcrop::of(look, id, middle, from, b.was)));
        let new;
        let outcrop = match kept_from.filter(|o| o.from == from) { Some(o) => o, None => { new = Outcrop::of(look, id, middle, from, None); &new } };
        for (at, tract) in outcrop.spots.iter().flatten() {
            let market = tract.and_then(|t| look.board.tracts.get(t)).and_then(|t| t.market).unwrap_or(from);
            if towns.contains(&market) { out.push((id, market, *at)); }
        }
    }
    out
}

impl Outcrop {
    fn of(look: &Look, bed: BedId, middle: Spot, from: TownId, was: Option<Outcrop>) -> Outcrop {
        let old = |at: Spot| was.iter().flat_map(|w| w.spots).flatten().find(|s| s.0 == at).and_then(|s| s.1);
        let on = |at: Spot| old(at).map_or_else(|| look.land.tract_at(at), |t| Some(look.land.tract_within(t, at)));
        Outcrop { from, spots: mine::spots_from(look, bed, middle, look.board.towns[from].middle).map(|at| at.map(|at| (at, on(at)))) }
    }
}
