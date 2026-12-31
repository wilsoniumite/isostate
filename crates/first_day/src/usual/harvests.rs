//! What is reaped in one month and used all year: how much of it goes bad before somebody comes to it.

use base::*;
use board::{Look, Opening};
use works::plan::known;

/// What is reaped once a year and goes bad, and what of it is lost by whoever works it up in a campaign of some months
/// (`campaign_months` of a recipe).
///
/// A sugar house has beets from October on, and by January half of them are rotten. The plan had them as fresh in the last week as
/// in the first. How large the plant is does not hang on this: what it does in a year stands in the facts, campaign and all.
#[derive(Clone, Debug)]
pub struct Harvests {
    /// By good: how much is left of what was reaped, month by month, the best month first. None for what comes off no field.
    left: Vec<Option<[f64; 12]>>,
    /// By good: how many measures have to be reaped for one that a mill or a brewery works up all year round out of the barns. What does not
    /// keep for a year is used as long as it lasts, and then something else. What goes bad in the lofts of the homes they have laid in
    /// already (`people/usual.rs`, `bought`).
    pub(super) for_one: Vec<f64>,
}

impl Harvests {
    pub(super) fn of(look: &Look, opening: &Opening) -> Harvests {
        let facts = look.facts;
        let warmth = opening.towns.first().and_then(|t| look.land.tract_at(t.at)).and_then(|t| look.land.tracts.get(t)).map_or([10.0; 12], |t| t.warmth_c);
        let (cold, warm) = (warmth.iter().copied().fold(f32::MAX, f32::min) as f64, warmth.iter().copied().fold(f32::MIN, f32::max) as f64);
        let grows = |c: &facts::Crop| {
            let ([a, b], [x, y]) = (c.limits.coldest_month_c, c.limits.warmest_month_c);
            (a..=b).contains(&cold) && (x..=y).contains(&warm)
        };
        let left = |g: GoodId| {
            let of_it: Vec<&facts::Crop> = facts.crops.rows().iter().filter(|c| c.gives.first().is_some_and(|x| x.0 == g) && known(look, TownId(0), &c.knows)).collect();
            // By what grows round the first town, or where nothing of it does there, elsewhere in the country.
            let near = of_it.iter().any(|c| grows(c));
            let reaped: Vec<i32> = of_it.iter().filter(|c| !near || grows(c)).map(|c| c.reaped.0 as i32).collect();
            if reaped.is_empty() { return None; }
            let stays = (1.0 - facts.goods[g].spoils_a_day).max(1e-3);
            let mut left: [f64; 12] = std::array::from_fn(|m| maths::pow(stays, reaped.iter().map(|r| (m as i32 + 1 - r).rem_euclid(12)).min().unwrap_or(0) as f64 * rate::MONTH));
            left.sort_by(|a, b| b.total_cmp(a));
            Some(left)
        };
        let mut all = Harvests { left: facts.goods.ids().map(left).collect(), for_one: Vec::new() };
        let lasts = |g: GoodId| { let a_day = facts.goods[g].spoils_a_day; if a_day > 0.0 { (maths::ln(2.0) / a_day / rate::MONTH).clamp(1.0, 12.0) } else { 0.0 } };
        all.for_one = facts.goods.ids().map(|g| all.laid_in(g, lasts(g))).collect();
        all
    }

    /// How many measures of a good are laid in for each that is worked up in a campaign of so many months. One for whoever has none.
    pub(super) fn laid_in(&self, good: GoodId, months: f64) -> f64 {
        let n = months.round().clamp(0.0, 12.0) as usize;
        if n == 0 { return 1.0; }
        self.left[good.index()].map_or(1.0, |left| n as f64 / left[..n].iter().sum::<f64>().max(1e-9))
    }

    /// Writes it into the facts by which the first prices are found.
    pub fn write_into(&self, facts: &mut facts::Catalogue) {
        for r in facts.recipes.rows_mut() { for t in &mut r.takes { t.1 *= self.laid_in(t.0, r.campaign_months); } }
    }
}
