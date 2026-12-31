//! The years between the first of the calendar and a later one in which a game opens.
//!
//! Nobody lives them. They are gone through one after another for the country as a whole, by the
//! rates of the game itself: ideas come as they do in `knowing`, medicine takes its part of the
//! deaths and parents get used to it as in `people`, and what the land feeds follows from what
//! farmers know (`towns`, `fields`). A country grows for as long as more are born than die and there is
//! food for them; where the old land is full its people go on to the new. What comes of it is a guess
//! at how a country of such a year stands, and the page on which a game is begun says so. The honest
//! history is the one that is lived.

use base::*;
use board::{Opening, Past, Start};
use facts::Catalogue;
use knowing::Years;
use land::Land;
use towns::Harvest;

/// People in the country from which settlers come who land somewhere in a later year. They bring what
/// is known there, and it is a great one.
const HOME: f64 = 10_000_000.0;

/// What farmers know in a year, and how much more a hectare gives them for it.
fn harvest(facts: &Catalogue, givens: &Givens, years: &Years, fed_since: Option<i32>, year: i32) -> Harvest {
    // Once there is something to spread it is spread on more fields every year, and in the end each
    // has all the food it can use.
    let spread = fed_since.map_or(0.0, |since| 1.0 - maths::exp(-(year - since).max(0) as f64 / givens.get(&crate::given::SPREADS)));
    let fed = 1.0 + (givens.get(&fields::FED) * givens.get(&crate::given::FED_REALLY) - 1.0).max(0.0) * spread;
    let crop = |(_, c): (CropId, &facts::Crop)| c.knows.iter().all(|i| years.knew(*i, year)).then(|| years.times(year, "crop.yield", Some(&c.name)) * fed);
    Harvest { crops: Table::from_vec(facts.crops.iter().map(crop).collect()), rests: years.times(year, "soil.rest", None), gives: years.times(year, "herd.gives", None) }
}

/// The people of a country, how many and how old, if life there is so dangerous: as its marriages and deaths leave them, and what every
/// year since the first of the calendar has changed about both.
pub(crate) struct Peopled { full: f64, first: f64, years: Vec<Gone> }

/// One of those years: what it changed, and how many people the land could have fed.
struct Gone { times: people::Times, fed: f64 }

impl Peopled {
    /// `danger` is how much likelier than in the best conditions of 1750 the small, the grown and the old die on the first
    /// day, medicine and all. Tells also how many there were in every year, since whoever says how old they are says how many.
    ///
    /// Where the first day lies years after the calendar began its dangers are known, and those of the years between are looked for. Of what medicine and
    /// ideas could have taken away by then a part has reached the people of this country ([`Reached`]), and in every year before no
    /// larger a part of what there was. The danger of 1990 divided by what medicine leaves was once laid to all the years before: then a grown man of 1840 died
    /// nearly three times as often as one of 1750, 56 of 100 children outlived childhood in 1870 where 72 had, nobody saw a reason to plan a family, and a
    /// woman of 1990 had 3.7 children.
    pub fn with(&self, givens: &Givens, danger: [f64; 3]) -> (people::Cohorts, Vec<f64>) {
        let Some(last) = self.years.last() else { return (people::Cohorts::begin(givens, danger, self.full), vec![self.first]) };
        let reached: [Reached; 3] = std::array::from_fn(|k| Reached::of(danger[k], last.times.hard[k], last.times.deaths[k]));
        let mut all = people::Cohorts::begin(givens, people::USUAL, self.full);
        let each = self.first / all.heads();
        let mut people = vec![self.first];
        for (n, Gone { times: t, fed }) in self.years.iter().enumerate() {
            let by_now = (n + 1) as f64 / self.years.len() as f64;
            let hard = std::array::from_fn(|k| reached[k].danger(t.hard[k], t.deaths[k], by_now) / t.deaths[k].max(1e-6));
            all.year(&people::Times { hard, full: how_full(all.heads() * each, *fed, self.full), ..*t });
            people.push(all.heads() * each);
        }
        (all, people)
    }
}

/// How the dangers of the first day of a later start came about.
struct Reached {
    /// Of what medicine and ideas could take away, the part that has come to the people of this country.
    part: f64,
    /// And how much harder life is there on the first day than that explains. It has become so little by little.
    harder: f64,
}

impl Reached {
    /// From what is so on the first day: the danger itself, how hard a usual life is by then, and what medicine and ideas could leave of the danger.
    fn of(danger: f64, hard: f64, leaves: f64) -> Reached {
        let part = if leaves < 1.0 { ((1.0 - danger / hard.max(1e-6)) / (1.0 - leaves)).clamp(0.0, 1.0) } else { 0.0 };
        Reached { part, harder: danger / (hard * (1.0 - part * (1.0 - leaves))).max(1e-6) }
    }
    /// The danger in a year before, when such a part of all the years has gone by.
    fn danger(&self, hard: f64, leaves: f64, by_now: f64) -> f64 { hard * maths::lerp(1.0, self.harder, by_now) * (1.0 - self.part * (1.0 - leaves)) }
}

/// Of those who could be fed, the part that is there; `full` says how near to that the country is as the calendar begins.
fn how_full(people: f64, fed: f64, full: f64) -> f64 { people / (fed * full).max(1.0) }

/// Goes through the years and writes down what came of them. Tells what the farmers know in the last
/// one, and how its people came to be as old as they are.
pub(crate) fn lived(land: &Land, facts: &Catalogue, givens: &Givens, opening: &mut Opening, chance: Chance) -> (Harvest, Peopled) {
    let mut years = Years::begin(facts, givens, land, chance);
    let first: f64 = opening.towns.iter().map(|t| (t.people + t.country_people) as f64).sum();
    let until = opening.beginning.as_of();
    let full = opening.beginning.full.max(0.05);
    let mut past = Past { people: vec![first], fed: vec![first / full], ..Past::default() };
    if !opening.beginning.is_later() {
        past.ideas = years.ideas().clone();
        opening.past = past;
        return (Harvest::of_old(facts), Peopled { full, first, years: Vec::new() });
    }
    let new_land = opening.beginning.start == Start::NewLand;
    // The empty land beyond is taken up a few kilometres further every year.
    let beyond = towns::beyond(land, opening);
    let settled = |year: i32| -> Vec<TractId> {
        let far = (year - calendar::FIRST_YEAR) as f64 * givens.get(&towns::FRONTIER_KM);
        opening.old_country.iter().copied().chain(beyond.iter().take_while(|b| b.1 as f64 <= far).map(|b| b.0)).collect()
    };
    let mut cohorts = people::Cohorts::begin(givens, people::USUAL, full);
    let mut gone = Vec::new();
    let each = first / cohorts.heads();
    // Fertiliser enough for a whole country: made in works, and not of what is only left of its beasts or of its gas, of which
    // there is no more than there are beasts and lamps. Bones broken with a sledge feed a garden, and all the ammonia of the gasworks
    // a parish. A crop bears by what it lacks most, so a country has enough from the year on in which each of the three plant foods
    // can be had in sacks: one that has phosphate and no nitrogen is hardly better fed than before.
    let in_works: Vec<([f64; 3], &facts::Recipe)> = facts
        .goods
        .iter()
        .filter_map(|(g, good)| good.plant_food.map(|f| (g, [f.nitrogen, f.phosphorus, f.potassium])))
        .flat_map(|(g, holds)| facts.find.made_by[g].iter().map(move |r| (g, holds, &facts.recipes[*r])))
        .filter(|(g, _, r)| r.main() == *g && !r.at_home && !r.knows.is_empty())
        .map(|(_, holds, r)| (holds, r))
        .collect();
    let mut fed_since = None;
    let mut last = Harvest::of_old(facts);
    let mut fed = towns::fed(land, facts, &last, &opening.old_country);
    for year in calendar::FIRST_YEAR + 1..=until {
        let now = cohorts.heads() * each;
        years.year(year, if new_land { HOME } else { now });
        if fed_since.is_none() {
            let known = |r: &facts::Recipe| r.knows.iter().all(|i| years.knew(*i, year));
            let left_over = |g: GoodId| {
                let mut ways = facts.find.made_by[g].iter().map(|r| &facts.recipes[*r]).filter(|r| known(r)).peekable();
                ways.peek().is_some() && ways.all(|r| r.main() != g)
            };
            let enough = |r: &facts::Recipe| known(r) && r.takes.iter().all(|t| years.had(t.0) && !left_over(t.0));
            if (0..3).all(|j| in_works.iter().any(|(holds, r)| holds[j] > 0.0 && enough(r))) { fed_since = Some(year); }
        }
        let next = harvest(facts, givens, &years, fed_since, year);
        // Asked anew every few years, and in the last.
        if year % 5 == 0 || year == until {
            fed = towns::fed(land, facts, &next, &settled(year));
            last = next;
        }
        let law = |what: &str| state::set_by(facts, givens, what, year).unwrap_or(0.0);
        let deaths = ["deaths.young", "deaths.grown", "deaths.old", "deaths.crowding"].map(|what| years.times(year, what, None) * years.healed(year, what));
        let times = people::Times {
            deaths,
            hard: people::USUAL.map(|usual| 1.0 + (usual - 1.0) * deaths[3]),
            births: [years.times(year, "births", None), years.healed(year, "births")],
            planned: years.set(year, cost::PLANNED).is_some(),
            work_from: law("law.work_from_age"),
            school_to: law("law.school_to_age"),
            full: how_full(now, fed, full),
        };
        cohorts.year(&times);
        gone.push(Gone { times, fed });
        // Whoever landed in this year has just landed.
        past.people.push(if new_land { first } else { cohorts.heads() * each });
        past.fed.push(fed);
    }
    past.ideas = years.ideas().clone();
    past.ages = cohorts.ages();
    past.lives = cohorts.expect();
    past.plans = cohorts.plans();
    past.found = years.bored(land, until);
    past.schooled = schooled(facts, givens, &past.ages, until);
    opening.past = past;
    (last, Peopled { full, first, years: gone })
}

/// Years at school of the grown people of a year, by the laws under which each of them was a child.
fn schooled(facts: &Catalogue, givens: &Givens, ages: &[f64], year: i32) -> f64 {
    const FROM: f64 = 5.0;
    let grown = || ages.iter().enumerate().skip(20).take(50);
    let went = |age: usize| (state::set_by(facts, givens, "law.school_to_age", year - age as i32 + 10).unwrap_or(0.0) - FROM).max(0.0);
    grown().map(|(age, n)| n * went(age)).sum::<f64>() / grown().map(|a| a.1).sum::<f64>().max(1e-9)
}
