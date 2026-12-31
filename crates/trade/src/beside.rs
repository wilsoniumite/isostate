//! What stands beside a thing on the stalls for the same want, and how much more of it is bought when it grows cheaper.
//!
//! If all bread is a tenth cheaper people eat hardly more of it. If maize alone is, they leave the wheat and the millet and
//! bake maize: by how much stands with each want in the facts (`swaps`), and everybody behind a counter has seen it. So a merchant who
//! can land one kind of corn below what all kinds cost in a town does not ask how much more maize the eaters of maize would have. He looks at the
//! whole stall, and at what else is on its way there to stand on it.

use crate::common::{Common, line};
use crate::given::BEND;
use base::*;
use board::Look;
use facts::Ware;

/// By good: the want for which it is bought beside others, how much of that one measure gives, and how readily people change. And by want,
/// who stands there side by side.
#[derive(Clone, Debug, Default)]
pub(crate) struct Beside { of: Table<GoodId, Option<(WantId, f32, f32)>>, all: Table<WantId, Vec<GoodId>> }

impl Beside {
    pub fn is_ready(&self) -> bool { !self.of.is_empty() }

    pub fn new(look: &Look) -> Beside {
        let all = look.facts;
        let (food, ground) = (all.want("food"), cost::eaten_at_home(all));
        let mut b = Beside { of: Table::filled(all.goods.len(), None), all: Table::filled(all.wants.len(), Vec::new()) };
        for (id, g) in all.goods.iter() {
            // What it counts for most, beside all that is enough of that want; and corn that a family grinds is bread.
            let counts = |w: WantId, much: f64| much * all.wants[w].weight / all.wants[w].enough.max(1e-9);
            let first = g.bought_for.and_then(|w| g.serves.iter().find(|s| s.0 == w)).or_else(|| g.serves.iter().filter(|s| s.1 > 0.0).max_by(|x, y| counts(x.0, x.1).total_cmp(&counts(y.0, y.1)).then(y.0.cmp(&x.0)))).copied();
            // Of what lasts one buys another when it is worn out, and nobody throws a coat away because hats are cheap.
            let Some((want, much)) = first.or_else(|| food.map(|f| (f, ground[id.index()])).filter(|x| x.1 > 0.0)).filter(|_| g.lasts_years <= 0.0) else { continue };
            b.of[id] = Some((want, much as f32, all.wants[want].swaps.max(0.0) as f32));
            b.all[want].push(id);
        }
        b
    }

    /// What each town used in the last month of everything that is bought for a want, in its own units.
    pub fn used(&self, look: &Look, towns: usize) -> Cross<TownId, WantId, f32> {
        let mut out = Cross::new(towns, self.all.len());
        for (town, _) in look.board.towns_alive().filter(|t| t.0.index() < towns) {
            for (want, goods) in self.all.iter() {
                out[(town, want)] = goods.iter().map(|g| { let l = line(look, town, look.facts.ware(Ware::Good(*g))); l.used.max(l.sold - l.carried).to_f64().at_least_none().0 * self.of[*g].map_or(0.0, |x| x.1 as f64) }).sum::<f64>() as f32;
            }
        }
        out
    }

    /// The others that stand beside it, and how many measures of it one of each is as good as.
    pub fn others(&self, good: GoodId) -> impl Iterator<Item = (GoodId, f64)> + '_ {
        let own = self.of.get(good).copied().flatten();
        own.into_iter().flat_map(move |(want, much, _)| self.all[want].iter().filter(move |g| **g != good).filter_map(move |g| Some((*g, self.of[*g]?.1 as f64 / much.max(1e-9) as f64))))
    }
}

impl Common {
    /// How much more of a good is bought in a town for each part by which it grows cheaper there. People leave the others for it, the more of
    /// them the less of the want it serves by now; and all together that serves the want grows cheaper by no more than this one weighs in it, and a
    /// little more of that is bought ([`BEND`]). `uses` is what goes of it.
    pub fn bends(&self, look: &Look, town: TownId, good: GoodId, uses: ByMonth<f64>) -> f64 {
        let bend = look.given(&BEND);
        let Some((want, much, swaps)) = self.beside.of.get(good).copied().flatten() else { return bend };
        let all = if town.index() < self.used.rows() { self.used[(town, want)] as f64 } else { 0.0 };
        if all <= 0.0 { return bend; }
        maths::lerp(swaps as f64, bend, (uses.0 * much as f64 / all).clamp(0.0, 1.0))
    }
}
