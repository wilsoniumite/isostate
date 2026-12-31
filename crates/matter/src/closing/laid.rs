//! The book laid open: the same steps, plants and wheels from which costs are reckoned, for whoever
//! wants to follow a good down to the ground and see all of it at once. Nothing is reckoned here that
//! `closing` does not reckon, and no rule of the game reads it.

use super::*;
use serde::Serialize;

#[derive(Clone, Debug, Default, Serialize)]
pub struct LaidOpen {
    pub steps: Vec<Step>,
    pub turners: Vec<Turner>,
    /// How each build that is known is put up. One that lacks a part is left out.
    pub builds: Vec<(BuildId, Bill)>,
    /// Hours of common work in one of each good.
    pub goods: Vec<Option<f64>>,
    /// What serves as dry fodder, with how many of its measures make a tonne.
    pub fodder: Vec<(GoodId, f64)>,
}

/// A run of a recipe, a hectare under a crop, a beast for a year.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Step {
    pub recipe: Option<RecipeId>,
    /// The crop or the herd, where it is no recipe.
    pub called: String,
    /// What it is done for first.
    pub gives: Vec<(GoodId, f64)>,
    /// What part of the cost each of these bears.
    pub shares: Vec<f64>,
    pub takes: Vec<(GoodId, f64)>,
    pub wears: Vec<(GoodId, f64)>,
    /// Hours of hands. What machines would take off them is not taken off.
    pub hours: Vec<(TradeId, f64)>,
    pub heat_mj: f64,
    /// Fuels that serve, with the megajoules in one measure.
    pub fuels: Vec<(GoodId, f64)>,
    pub power_kwh: f64,
    pub electric_kwh: f64,
    pub fodder_t: f64,
    /// Where it is done, and what share of a year of one of size 1 it takes.
    pub plant: Option<(BuildId, f64)>,
    pub hectares: f64,
    /// Pasture and wood, not ploughland.
    pub rough: bool,
    /// Hours of common work in one of its main good, with everything that goes into it. None if something cannot be had.
    pub whole: Option<f64>,
}

/// What turns a wheel, by the kilowatt hour that it gives.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Turner {
    /// None for bare hands.
    pub good: Option<GoodId>,
    pub wears: f64,
    pub eats: Vec<(GoodId, f64)>,
    pub heat_mj: f64,
    pub fuels: Vec<(GoodId, f64)>,
    pub minding: f64,
    pub whole: Option<f64>,
}

/// A build of size 1.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Bill {
    pub parts: Vec<BillPart>,
    pub hours: Vec<(TradeId, f64)>,
    /// Hours a year of those who mind it.
    pub crew: Vec<(TradeId, f64)>,
    pub hectares: f64,
    /// Hours of common work that a year of it costs its owner.
    pub year: Option<f64>,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct BillPart {
    pub name: String,
    /// The way that is cheapest to own, by its place among all the ways of this part.
    pub way: usize,
    pub material: Option<MaterialId>,
    pub goods: Vec<(GoodId, f64)>,
    pub hours: Vec<(TradeId, f64)>,
    pub power_kwh: f64,
    pub years: f64,
}

fn finite(x: f64) -> Option<f64> { Some(x).filter(|x| x.is_finite()) }

pub(crate) fn open(all: &Catalogue, known: &dyn Fn(IdeaId) -> bool, terms: &Terms) -> LaidOpen {
    let knows = |ideas: &[IdeaId]| ideas.iter().all(|i| known(*i));
    let builds: Vec<BuildId> = all.builds.iter().filter(|(_, b)| knows(&b.knows)).map(|(id, _)| id).collect();
    let page = Page::open(all, known, terms, &[], &builds);
    let (book, state) = settled(&page, terms.hectare_hours);

    // One line for each trade, whatever tasks its hours were for.
    let hands = |work: &[Work]| {
        let mut of: BTreeMap<TradeId, f64> = BTreeMap::new();
        for w in work { *of.entry(page.trades[w.kind]).or_default() += w.hours; }
        of.into_iter().collect::<Vec<_>>()
    };
    let steps = page
        .runs
        .iter()
        .map(|run| Step {
            recipe: run.recipe,
            called: run.called.clone(),
            gives: run.gives.clone(),
            shares: book.shares[run.first..run.first + run.gives.len()].to_vec(),
            takes: run.takes[..run.goes_in].to_vec(),
            wears: run.takes[run.goes_in..].to_vec(),
            hours: hands(&run.work),
            heat_mj: run.heat_mj,
            fuels: run.fuels.clone(),
            power_kwh: run.power_kwh,
            electric_kwh: run.electric_kwh,
            fodder_t: run.fodder_t,
            plant: run.plant,
            hectares: run.ground.0,
            rough: run.ground.1,
            whole: finite(state.of_run(run) * book.shares[run.first] / run.gives[0].1),
        })
        .collect();

    let turners = page
        .movers
        .iter()
        .map(|m| {
            // What is worn is so many pieces, and not what waiting for the price of one adds.
            let wears = m.good.and_then(|(g, _)| all.goods[g].turns.as_ref()).map_or(0.0, |t| (1.0 + t.upkeep_share) / (t.life_hours * t.kw));
            let burnt = if m.burns_mj > 0.0 { m.burns_mj * heat(&m.fuels, &state.cost) } else { 0.0 };
            let itself = m.good.map_or(0.0, |(g, wear)| state.cost[g] * wear);
            Turner {
                good: m.good.map(|g| g.0),
                wears,
                eats: m.eats.iter().map(|(g, n)| (*g, n / m.kw)).collect(),
                heat_mj: m.burns_mj / m.kw,
                fuels: m.fuels.clone(),
                minding: m.minding / m.kw,
                whole: finite((itself + burnt + sum(&m.eats, &state.cost) + m.minding) / m.kw),
            }
        })
        .collect();

    let builds = builds
        .into_iter()
        .filter_map(|id| {
            let r = &page.raised.iter().find(|r| r.0 == id)?.1;
            let b = &all.builds[id];
            let parts = b.parts.iter().zip(&r.parts).map(|(part, ways)| {
                // `ways` are only those that are known, and the place is wanted among all.
                let places = part.ways.iter().enumerate().filter(|(_, w)| knows(&w.knows)).map(|(n, _)| n);
                let (_, way, w) = ways.iter().zip(places).map(|(w, n)| (state.of_way(w), n, w)).filter(|w| w.0.is_finite()).min_by(|a, b| a.0.total_cmp(&b.0))?;
                Some(BillPart { name: part.name.clone(), way, material: w.material, goods: w.goods.clone(), hours: hands(&w.work), power_kwh: w.power_kwh, years: part.ways[way].years })
            });
            let parts = parts.collect::<Option<Vec<_>>>()?;
            Some((id, Bill { parts, hours: hands(&r.work), crew: hands(&r.crew), hectares: r.hectares, year: finite(state.year[id]) }))
        })
        .collect();

    LaidOpen { steps, turners, builds, goods: state.cost.rows().iter().map(|c| finite(*c)).collect(), fodder: page.fodder.clone() }
}
