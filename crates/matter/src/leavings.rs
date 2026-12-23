//! What is left of a thing when it is worn out (design page 6, "Scrap": an old boiler is iron
//! and an old wire is copper).
//!
//! The facts say of scrap iron what stuffs it is the scrap of, and how much of them somebody
//! picks up. How much of them is in a plough or a ship is followed back through its recipes, so
//! nobody has to write it down for each thing, and a new machine leaves scrap without a word.

use base::*;
use facts::{Catalogue, raw};

/// Steps back from a thing to the stuff in it. The longest chain, from a steelworks to a car,
/// has fewer.
const STEPS: usize = 10;

pub(crate) fn work_out(file: &raw::File, all: &mut Catalogue) {
    let kinds: Vec<(GoodId, Vec<GoodId>, f64)> = file
        .good
        .iter()
        .filter_map(|g| {
            let left = g.left_of.as_ref()?;
            // Whatever names a stuff that nobody has written goes without that stuff.
            Some((all.good(&g.key)?, left.of.iter().filter_map(|k| all.good(k)).collect(), left.saved.clamp(0.0, 1.0)))
        })
        .collect();
    for (scrap, stuffs, saved) in &kinds {
        let within = tonnes_in(all, *scrap, stuffs);
        let one = all.goods[*scrap].weight_t;
        if one <= 0.0 { continue; }
        for (good, tonnes) in within.iter() {
            // Too little to stoop for.
            if good == *scrap || *tonnes <= all.goods[good].weight_t * 1.0e-3 { continue; }
            all.goods[good].leaves.push((*scrap, tonnes * saved / one));
        }
    }
}

/// Tonnes of some stuffs in one measure of every good: the mean over the ways in which it is
/// made, less what each of them cuts off and sells.
fn tonnes_in(all: &Catalogue, scrap: GoodId, stuffs: &[GoodId]) -> Table<GoodId, f64> {
    let weight = |g: GoodId| all.goods[g].weight_t;
    let mut within: Table<GoodId, f64> = Table::filled(all.goods.len(), 0.0);
    for s in stuffs { within[*s] = weight(*s); }
    for _ in 0..STEPS {
        let mut next = within.clone();
        for good in all.goods.ids() {
            if stuffs.contains(&good) || good == scrap { continue; }
            let (mut sum, mut ways) = (0.0, 0.0);
            for r in all.find.made_by[good].iter().map(|r| &all.recipes[*r]).filter(|r| r.main() == good && r.digs.is_none()) {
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
