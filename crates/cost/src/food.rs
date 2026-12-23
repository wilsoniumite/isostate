//! What goods come to on somebody's table. No cost of anything, but asked by everybody who
//! reckons in food before anything has a price: how many a piece of land feeds (`towns`), and
//! how much of it has to be ploughed for them (`fields`).

use base::*;
use facts::Catalogue;

/// Million kilocalories that one measure of each good comes to on somebody's table.
pub fn food_in(all: &Catalogue) -> Vec<f64> {
    let mut food = vec![0.0f64; all.goods.len()];
    let Some(want) = all.want("food") else { return food };
    for (id, g) in all.goods.iter() {
        food[id.index()] = g.serves.iter().filter(|s| s.0 == want).map(|s| s.1).sum();
    }
    // Wheat feeds nobody before it is flour. Whatever a recipe takes most of is worth the
    // food that comes out, less what else went in.
    for _ in 0..3 {
        for (_, r) in all.recipes.iter() {
            if r.forbidden || !r.knows.is_empty() || r.takes.is_empty() { continue; }
            let out: f64 = r.makes.iter().map(|m| food[m.0.index()] * m.1).sum();
            if out <= 0.0 { continue; }
            let weight = |t: &(GoodId, f64)| all.goods[t.0].weight_t * t.1;
            let whole: f64 = r.takes.iter().map(weight).sum();
            let Some(main) = r.takes.iter().max_by(|a, b| weight(a).total_cmp(&weight(b)).then(b.0.cmp(&a.0))) else { continue };
            if main.1 <= 0.0 || weight(main) * 2.0 < whole { continue; }
            let beside: f64 = r.takes.iter().filter(|t| t.0 != main.0).map(|t| food[t.0.index()] * t.1).sum();
            let worth = (out - beside) / main.1;
            let f = &mut food[main.0.index()];
            if worth > *f { *f = worth; }
        }
    }
    food
}
