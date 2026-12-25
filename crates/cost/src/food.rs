//! What goods come to on somebody's table. No cost of anything, but asked by everybody who
//! reckons in food before anything has a price: how many a piece of land feeds (`towns`), and
//! how much of it has to be ploughed for them (`fields`).
//!
//! There are two figures, and each has its own question. What a kitchen makes of a sack with its fire and its quern
//! ([`eaten_at_home`]) is what a family can live on: it sows that for its bread, takes it for a wage, and
//! counts it in its larder. What comes on a table at last ([`food_in`]) counts mills, presses and sugar houses as
//! well: it is what a whole country eats of its harvest. Oil seed was once sown as bread by the
//! second, and families starved beside the heap.

use base::*;
use facts::Catalogue;

/// Million kilocalories that one measure of each good comes to on somebody's table, whoever has to mill or press
/// it first.
pub fn food_in(all: &Catalogue) -> Vec<f64> {
    let mut food = as_it_is(all);
    if all.want("food").is_none() { return food; }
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

/// Million kilocalories that one measure of each good comes to in a kitchen: what is eaten as it is, and
/// corn that a family grinds itself.
pub fn eaten_at_home(all: &Catalogue) -> Vec<f64> {
    let mut food = as_it_is(all);
    for (g, by) in ground_at_home(all).into_iter().enumerate().filter_map(|(g, by)| Some((g, by?.0))) {
        let r = &all.recipes[by];
        food[g] = food[r.makes[0].0.index()] * r.makes[0].1 / r.takes[0].1;
    }
    food
}

/// The same of what a family can live from. Fat and sweet things are fried in and stirred in, and nobody dines on them: rape and
/// sunflowers are no bread, though a wedge press stands in many a barn.
pub fn fills_at_home(all: &Catalogue) -> Vec<f64> {
    let mut food = as_it_is(all);
    for (g, good) in all.goods.iter() { if good.stirred_in.is_some() { food[g.index()] = 0.0; } }
    for (g, by) in ground_at_home(all).into_iter().enumerate().filter_map(|(g, by)| Some((g, by?.0))) {
        let r = &all.recipes[by];
        food[g] = food[r.makes[0].0.index()] * r.makes[0].1 / r.takes[0].1;
    }
    food
}

/// Corn off a field that nobody can eat before it is ground, and that a family can grind with a quern and an
/// evening: by which recipe, and in how many hours a measure of it. It is seldom worth them while a mill grinds
/// near by, and it is all there is when none does.
pub fn ground_at_home(all: &Catalogue) -> Vec<Option<(RecipeId, f64)>> {
    let mut by: Vec<Option<(RecipeId, f64)>> = vec![None; all.goods.len()];
    let Some(food) = all.want("food") else { return by };
    let mut off_a_field = vec![false; all.goods.len()];
    // A goat is no corn: whoever kills it has hides and tallow of it too, and is a butcher.
    for g in all.crops.iter().flat_map(|(_, c)| &c.gives) { off_a_field[g.0.index()] = true; }
    let work = |r: &facts::Recipe| r.hours.iter().map(|h| h.hours).sum::<f64>();
    for (id, r) in all.recipes.iter() {
        let hands = r.at_home && r.plant.is_none() && r.power_kwh <= 0.0 && r.electric_kwh <= 0.0 && r.heat_mj <= 0.0 && r.digs.is_none();
        if !hands || r.forbidden || !r.knows.is_empty() || r.takes.len() != 1 || r.makes.is_empty() || work(r) <= 0.0 { continue; }
        let ((from, takes), (to, gives)) = (r.takes[0], r.makes[0]);
        let made = &all.goods[to];
        if !off_a_field[from.index()] || !all.goods[from].serves.is_empty() || takes <= 0.0 || gives <= 0.0 { continue; }
        if made.lasts_years > 0.0 || !made.serves.iter().any(|s| s.0 == food) { continue; }
        let hours = work(r) / takes;
        if by[from.index()].is_none_or(|b| hours < b.1) { by[from.index()] = Some((id, hours)); }
    }
    by
}

fn as_it_is(all: &Catalogue) -> Vec<f64> {
    let want = all.want("food");
    // The sum of nothing is a nought with a sign in front of it.
    all.goods.rows().iter().map(|g| g.serves.iter().filter(|s| Some(s.0) == want).fold(0.0, |sum, s| sum + s.1)).collect()
}
