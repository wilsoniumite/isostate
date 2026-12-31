//! What is left of a thing when it is worn out (design page 6, "Scrap": an old boiler is iron
//! and an old wire is copper).
//!
//! The facts say of scrap iron what stuffs it is the scrap of, and how much of them somebody
//! picks up. How much of them is in a plough or a ship is followed back through its recipes, so
//! nobody has to write it down for each thing, and a new machine leaves scrap without a word.

use base::*;
use facts::Catalogue;

/// Steps back from a thing to the stuff in it. The longest chain, from a steelworks to a car,
/// has fewer.
const STEPS: usize = 10;

pub(crate) fn work_out(all: &Catalogue, known: &dyn Fn(IdeaId) -> bool) -> Table<GoodId, Vec<(GoodId, f64)>> {
    let mut leaves: Table<GoodId, Vec<(GoodId, f64)>> = Table::filled(all.goods.len(), Vec::new());
    let made = crate::makeup::as_known(all, known);
    for (scrap, g) in all.goods.iter() {
        let Some((stuffs, saved)) = &g.left_of else { continue };
        if g.weight_t <= 0.0 { continue; }
        // Old metal and broken glass are as much as is in the thing by its make-up, by which it is weighed as well. Rags are of several
        // stuffs that no scale tells apart, and are followed by themselves.
        let mut of: Vec<(StuffId, f64)> = made.of[scrap].iter().copied().filter(|x| made.all[x.0].kind == facts::stuffs::StuffKind::Solid).collect();
        of.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        let within = if let Some(((main, _), others)) = of.split_first() {
            // It is the scrap of the one stuff that it is nearly all of, and of what was melted into that: the tin of a bell comes back as
            // old copper, and the tin on a sheet of iron does not. How much goes with it say the goods of which this is the scrap.
            let has = |good: GoodId, s: StuffId| made.of[good].iter().find(|x| x.0 == s).map_or(0.0, |x| x.1);
            let goes_with: Vec<(StuffId, f64)> = others.iter().map(|(s, _)| (*s, stuffs.iter().filter(|g| has(**g, *main) > 0.0).map(|g| has(*g, *s) / has(*g, *main)).fold(0.0, f64::max))).collect();
            let tonnes = |good: GoodId| {
                let m = has(good, *main);
                m + goes_with.iter().map(|(s, most)| has(good, *s).min(most * m)).sum::<f64>()
            };
            Table::from_vec(all.goods.ids().map(tonnes).collect())
        } else {
            tonnes_in(all, scrap, stuffs, known)
        };
        for (good, tonnes) in within.iter() {
            // Too little to stoop for.
            if good == scrap || *tonnes <= all.goods[good].weight_t * 1.0e-3 { continue; }
            leaves[good].push((scrap, tonnes * saved / g.weight_t));
        }
    }
    leaves
}

/// Tonnes of some stuffs in one measure of every good: the mean over the ways in which it is
/// made by now, less what each of them cuts off and sells.
fn tonnes_in(all: &Catalogue, scrap: GoodId, stuffs: &[GoodId], known: &dyn Fn(IdeaId) -> bool) -> Table<GoodId, f64> {
    let knows = |ideas: &[IdeaId]| ideas.iter().all(|i| known(*i));
    let open: Vec<bool> = all.recipes.rows().iter().map(|r| r.digs.is_none() && !r.forbidden && knows(&r.knows) && r.plant.is_none_or(|b| knows(&all.builds[b].knows))).collect();
    let weight = |g: GoodId| all.goods[g].weight_t;
    let mut within: Table<GoodId, f64> = Table::filled(all.goods.len(), 0.0);
    for s in stuffs { within[*s] = weight(*s); }
    for _ in 0..STEPS {
        let mut next = within.clone();
        for good in all.goods.ids() {
            if stuffs.contains(&good) || good == scrap { continue; }
            let (mut sum, mut ways) = (0.0, 0.0);
            for r in all.find.made_by[good].iter().filter(|r| open[r.index()]).map(|r| &all.recipes[*r]).filter(|r| r.main() == good) {
                let goes_in: f64 = r.takes.iter().map(|(g, a)| a * within[*g]).sum();
                let cut_off: f64 = r.makes.iter().filter(|m| m.0 == scrap).map(|m| m.1 * weight(scrap)).sum();
                let made: f64 = r.makes.iter().filter(|m| m.0 != scrap).map(|m| m.1 * weight(m.0)).sum();
                // Each thing from one run has its part by weight.
                if made > 0.0 { sum += (goes_in - cut_off).max(0.0) * weight(good) / made; }
                ways += 1.0;
            }
            if ways > 0.0 { next[good] = (sum / ways).min(weight(good)); }
        }
        within = next;
    }
    within
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A sheet of iron with tin on it leaves old iron and no old copper, and bronze leaves its tin with its copper.
    #[test]
    fn tin_leaves_no_copper() {
        let physics = crate::earth().unwrap_or_else(|t| panic!("{} troubles in the facts", t.len()));
        let all = crate::work_out(&physics, &crate::Here::default()).unwrap_or_else(|t| panic!("{} troubles", t.len())).catalogue;
        let leaves = work_out(&all, &|i| all.ideas[i].year <= 1750);
        let id = |name: &str| all.good(name).unwrap_or_else(|| panic!("no {name}"));
        let of = |good: &str, scrap: &str| leaves[id(good)].iter().filter(|x| x.0 == id(scrap)).map(|x| x.1).sum::<f64>();
        assert_eq!([of("sheet_tinplate", "scrap_copper"), of("tin", "scrap_copper")], [0.0; 2]);
        assert!(of("sheet_tinplate", "scrap_iron") > 0.5);
        assert!(of("bronze", "scrap_copper") > 0.75);
    }
}
