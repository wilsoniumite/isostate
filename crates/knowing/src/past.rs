//! What came to be known in the years before a game that opens later than the calendar begins.
//!
//! Nobody has lived those years, and there is no list of who knew what in 1900. So they are gone
//! through one after another by the rule of `coming`: an idea waits for its year, for those it
//! builds on and for goods that can be had, and then it is luck, as much of it as people and study
//! make. A country without tin has nothing that needs tin, and whoever stands at the end of a long
//! chain is later than the first country was. Then each town hears of it by the rule of `spread`.
//!
//! What a year of the game would have told has to be assumed here, and all of it stands in this one
//! place: how many people studied, how much of a town's trade was with other towns, how fast one
//! travelled, that what is known is used and learnt by it, and how often somebody bored. How far a
//! known thing is really taken up follows from how long a town has known it, by the one rule for that
//! (`cost::had_for`, `cost::share_after`).

use crate::{Knowing, given::*, skill};
use base::*;
use board::{Look, Opening, Past};
use facts::Catalogue;
use facts::load::suits;
use land::Land;

/// The years as they are gone through, for the country as one place.
pub struct Years<'a> {
    facts: &'a Catalogue,
    givens: &'a Givens,
    luck: Chance,
    /// Ores that a shovel or a shaft gets at somewhere here, with how deep they lie and how rich.
    ores: Vec<Vec<(f64, f64)>>,
    /// By good: could anybody here have it by now?
    had: Vec<bool>,
    ideas: Table<IdeaId, Option<i32>>,
}

impl<'a> Years<'a> {
    /// As the calendar begins: what was old by then is known, and whatever can be made with it is
    /// there.
    pub fn begin(facts: &'a Catalogue, givens: &'a Givens, land: &Land, chance: Chance) -> Years<'a> {
        let mut ores: Vec<Vec<(f64, f64)>> = vec![Vec::new(); facts.ores.len()];
        for (_, lode) in land.beds.iter() {
            let b = &lode.bed;
            let grade = (0..3).find(|c| b.tonnes[*c] > 1.0 && b.grade[*c] > 0.0).map_or(0.0, |c| b.grade[c] as f64);
            if grade > 0.0 { ores[b.ore.index()].push((if b.shows { 0.0 } else { b.top_m.max(0.0) as f64 }, grade)); }
        }
        let ideas = Table::from_vec(facts.ideas.rows().iter().map(|i| (i.year <= calendar::FIRST_YEAR).then_some(i.year)).collect());
        let mut years = Years { facts, givens, luck: chance.why("what came to be known"), ores, had: vec![false; facts.goods.len()], ideas };
        years.look_what_can_be_had(calendar::FIRST_YEAR);
        years
    }

    /// One year more, in a country of so many people.
    pub fn year(&mut self, year: i32, people: f64) {
        let facts = self.facts;
        let mut new = Vec::new();
        for (id, idea) in facts.ideas.iter() {
            if self.ideas[id].is_some() || crate::coming::comes_in(self.givens, idea.year).is_none_or(|y| year < y) { continue; }
            if !idea.after.iter().all(|a| self.knew(*a, year - 1)) { continue; }
            // A list that is empty asks for goods that this world has not written down.
            if !idea.in_use.iter().all(|l| l.is_empty() || l.iter().any(|g| self.had[g.index()])) { continue; }
            let often = self.how_often(year, people, &idea.branch);
            if self.luck.who(idea.key).nth(year as i64).happens(1.0 - maths::exp(-often)) { new.push(id); }
        }
        if new.is_empty() { return; }
        for id in new { self.ideas[id] = Some(year); }
        self.look_what_can_be_had(year);
    }

    pub fn knew(&self, idea: IdeaId, year: i32) -> bool { self.ideas[idea].is_some_and(|y| y <= year) }
    pub fn ideas(&self) -> &Table<IdeaId, Option<i32>> { &self.ideas }
    /// Can it be had here by now, if anybody pays for it?
    pub fn had(&self, good: GoodId) -> bool { self.had[good.index()] }

    /// By how much all that is known in a year changes something, as well as people can do it by then
    /// ([`board::Effects::times`]).
    pub fn times(&self, year: i32, what: &str, of: Option<&str>) -> f64 {
        self.facts
            .ideas
            .iter()
            .filter_map(|(id, idea)| Some((idea, self.ideas[id].filter(|y| *y <= year)?)))
            .flat_map(|(idea, came)| idea.effects.iter().map(move |e| (e, idea.year, came)))
            .filter(|(e, ..)| e.what == what && (e.of.is_none() || e.of.as_deref() == of))
            .filter_map(|(e, old, came)| Some(1.0 + (e.times? - 1.0) * able(self.givens, old, came, year)))
            .product()
    }

    /// The same of what heals only those who have had something of it (a cure, an hour of a doctor), as
    /// far as people came to it in those years: not at all while nobody here could have any.
    pub fn healed(&self, year: i32, what: &str) -> f64 {
        let reaches = self.givens.get(&HEALS_SO_MANY);
        self.facts
            .ideas
            .iter()
            .filter_map(|(id, idea)| Some((idea, self.ideas[id].filter(|y| *y <= year)?)))
            .flat_map(|(idea, came)| idea.effects.iter().map(move |e| (e, idea.year, came)))
            .filter(|(e, ..)| e.what == what && e.of.as_deref().and_then(|g| self.facts.good(g)).is_some_and(|g| self.had(g)))
            .filter_map(|(e, old, came)| Some(1.0 + (e.times? - 1.0) * able(self.givens, old, came, year) * reaches))
            .product()
    }

    /// How often in this year an idea comes for which nothing is missing (`coming::how_often`).
    fn how_often(&self, year: i32, people: f64, branch: &str) -> f64 {
        let g = self.givens;
        let study = studied(g, year);
        g.get(&COMES) * maths::sqrt(people / g.get(&TINKERERS).max(1.0)) * maths::sqrt(1.0 + study / g.get(&STUDY_DOUBLES).max(1e-9) * 3.0) * self.times(year, "idea.pace", Some(branch))
    }

    /// Goes from the ground up, over and over, until nothing new can be made.
    fn look_what_can_be_had(&mut self, year: i32) {
        let facts = self.facts;
        let knows = |list: &[IdeaId]| list.iter().all(|i| self.ideas[*i].is_some_and(|y| y <= year));
        let mut had = std::mem::take(&mut self.had);
        for (_, c) in facts.crops.iter().filter(|(_, c)| knows(&c.knows)) { for g in &c.gives { had[g.0.index()] = true; } }
        for (_, h) in facts.herds.iter().filter(|(_, h)| knows(&h.knows)) {
            had[h.good.index()] = true;
            for g in h.gives.iter().chain(&h.killed) { had[g.0.index()] = true; }
        }
        // What grows in the woods and is only felled.
        for key in ["timber", "firewood", "bark"] { if let Some(g) = facts.good(key) { had[g.index()] = true; } }
        let deep = self.bored_to(year);
        let current = facts.good("electricity");
        let recipes: Vec<&facts::Recipe> = facts
            .recipes
            .rows()
            .iter()
            .filter(|r| !r.forbidden && !r.makes.is_empty() && knows(&r.knows) && r.plant.is_none_or(|b| knows(&facts.builds[b].knows)))
            .filter(|r| r.digs.is_none_or(|ore| self.ores[ore.index()].iter().any(|(d, grade)| *d <= deep && suits(r, *d, *grade))))
            .collect();
        loop {
            let mut more = false;
            for r in &recipes {
                if r.makes.iter().all(|m| had[m.0.index()]) { continue; }
                let there = r.takes.iter().chain(&r.wears).all(|t| had[t.0.index()]) && (r.heat_mj <= 0.0 || r.fuels.is_empty() || r.fuels.iter().any(|f| had[f.index()])) && (r.electric_kwh <= 0.0 || current.is_none_or(|g| had[g.index()]));
                if !there { continue; }
                for m in &r.makes { more |= !std::mem::replace(&mut had[m.0.index()], true); }
            }
            if !more { break; }
        }
        self.had = had;
    }

    /// How deep a borer of the year goes (`below::first_day` has what shows).
    fn bored_to(&self, year: i32) -> f64 { self.set(year, "find.depth_m").unwrap_or(self.givens.get(&HAND_BORER_M)) }

    /// What the ideas of a year set something to ([`board::Effects::to`]).
    pub fn set(&self, year: i32, what: &str) -> Option<f64> {
        let set = |(id, idea): (IdeaId, &facts::Idea)| self.ideas[id].filter(|y| *y <= year).and_then(|_| idea.effects.iter().filter(|e| e.what == what).filter_map(|e| e.to).next_back());
        self.facts.ideas.iter().filter_map(set).next_back()
    }

    /// Beds that nobody could see and that somebody bored into in these years, and when: those that
    /// the borers of the time reach, and the sooner the better the signs could be read.
    pub fn bored(&self, land: &Land, until: i32) -> Vec<(BedId, i32)> {
        let a_year = self.givens.get(&BORED_A_YEAR);
        let mut out = Vec::new();
        let hidden: Vec<BedId> = land.beds.iter().filter(|(_, l)| !l.bed.shows && !l.edge.0.is_empty()).map(|b| b.0).collect();
        for year in calendar::FIRST_YEAR + 1..=until {
            let deep = self.bored_to(year);
            let telling = 1.0 - 1.0 / self.times(year, "find.chance", None).max(1.0);
            let likely = 1.0 - maths::exp(-a_year * telling);
            for id in &hidden {
                let bed = &land.beds[*id].bed;
                if bed.top_m as f64 > deep || out.iter().any(|b: &(BedId, i32)| b.0 == *id) { continue; }
                if self.luck.who(bed.key).why("somebody bored").nth(year as i64).happens(likely) { out.push((*id, year)); }
            }
        }
        out.sort_unstable();
        out
    }
}

/// How many people of a thousand studied in a year.
fn studied(g: &Givens, year: i32) -> f64 { g.get(&STUDIED_1800) * maths::exp((year - 1800) as f64 * g.get(&STUDIED_GROWS)) }

/// How well something is done in a year that came to be known in another: what was old when the
/// calendar began by its age, and the rest learnt with the years, since what is known is used.
pub(crate) fn able(g: &Givens, old: i32, came: i32, year: i32) -> f64 {
    let (begun, since) = if old <= calendar::FIRST_YEAR { (skill::of_old(g, (calendar::FIRST_YEAR - old) as f64), calendar::FIRST_YEAR) } else { (g.get(&BEGINS) + g.get(&FROM_CRAFT) * 0.5, came) };
    1.0 - (1.0 - begun) * maths::exp(-(year - since).max(0) as f64 / g.get(&LEARNT_BY_YEARS).max(1e-6))
}

/// Kilometres in an hour that somebody makes who goes from town to town in a year: on foot, until a
/// carrier with seats has been about for long enough to go everywhere.
fn pace(facts: &Catalogue, g: &Givens, past: &Past, year: i32) -> f64 {
    let since = year - g.get(&GOES_EVERYWHERE).round() as i32;
    let knew = |list: &[IdeaId]| list.iter().all(|i| past.knew(*i, since));
    let rides = facts.way_kinds.rows().iter().filter(|k| matches!(k.medium, facts::Medium::Road | facts::Medium::Rail) && knew(&k.knows)).flat_map(|k| &k.carriers).filter(|c| c.seats > 0.0 && knew(&c.knows)).map(|c| c.km_an_hour);
    rides.fold(g.get(&ON_FOOT), f64::max)
}

/// Hours a year in which somebody heard others by letters, papers and sets.
const NEWS_THEN: [(i32, f64); 6] = [(1750, 10.0), (1850, 80.0), (1900, 400.0), (1950, 750.0), (2000, 1200.0), (2020, 2200.0)];

/// From memory of Britain, turned into hours as the facts have them (three for a letter, thirty for a kilogram of paper to read):
/// a letter a head or less in 1750, thirteen in 1850 and sixty in 1900; a pound or two of newspapers in 1850 and seven
/// kilograms in 1900; then wireless, television and the net. Between those years by ratio.
fn news_then(year: i32) -> f64 {
    let n = NEWS_THEN.iter().rposition(|x| x.0 <= year).unwrap_or(0);
    let Some(next) = NEWS_THEN.get(n + 1) else { return NEWS_THEN[n].1 };
    let (from, much) = NEWS_THEN[n];
    much * maths::pow(next.1 / much, (year - from).max(0) as f64 / (next.0 - from) as f64)
}

impl Knowing {
    /// Which town knows what, and how well: each idea begins in one of them, and the others hear of it
    /// from those that know it.
    pub(crate) fn as_it_spread(&mut self, look: &Look, opening: &Opening) {
        let (facts, g) = (look.facts, look.givens);
        let now = opening.beginning.as_of();
        let towns = opening.towns.len();
        if towns == 0 { return; }
        let luck = look.chance.why("how ideas went about");
        // Those who live in a town and round it, as a share of what they came to in the end.
        let heads: Vec<f64> = opening.towns.iter().map(|t| (t.people + t.country_people) as f64).collect();
        let everybody: f64 = heads.iter().sum();
        let last = opening.past.people.last().copied().unwrap_or(1.0).max(1.0);
        let grown = |year: i32| opening.past.people.get((year - calendar::FIRST_YEAR).max(0) as usize).map_or(1.0, |p| p / last);
        let mut came: Vec<Vec<Option<(i32, Option<usize>)>>> = vec![vec![None; facts.ideas.len()]; towns];
        for year in calendar::FIRST_YEAR + 1..=now {
            // What one town hears from another in this year (`spread::talks`).
            let km_h = pace(facts, g, &opening.past, year);
            let near = |a: usize, b: usize| maths::sqrt(heads[b] * grown(year) / 10_000.0) * maths::exp(-opening.towns[a].at.far(opening.towns[b].at) / 1000.0 * g.get(&WINDING) / km_h / g.get(&VISIT_HOURS));
            let talk: Vec<Vec<f64>> = (0..towns)
                .map(|a| {
                    let road: Vec<f64> = (0..towns).map(|b| if a == b { 0.0 } else { near(a, b) }).collect();
                    let all: f64 = road.iter().sum::<f64>().max(1e-9);
                    // What was read and heard told of each by as many as lived there. And who hears more from afar
                    // hears less from next door (`hearing::whom`).
                    let told = g.get(&NEWS_AFAR) * news_then(year) / g.get(&TALK_HOURS).max(1e-6);
                    let talk: Vec<f64> = road.iter().enumerate().map(|(b, r)| g.get(&TALK_ROAD) * r + g.get(&TALK_TRADE) * g.get(&TRADE_BEYOND) * r / all + if a == b { 0.0 } else { told * heads[b] / (everybody - heads[a]).max(1e-9) }).collect();
                    let whole = 1.0 + talk.iter().sum::<f64>() / g.get(&TALK_HOME).max(1e-6);
                    talk.iter().map(|t| t / whole).collect()
                })
                .collect();
            let read = maths::lerp(g.get(&READ_AT_FIRST), 1.0, ((year - calendar::FIRST_YEAR) as f64 / g.get(&READ_BY_ALL).max(1.0)).min(1.0));
            let ready = maths::lerp(g.get(&UNSCHOOLED), 1.0, read);
            for (id, idea) in facts.ideas.iter() {
                let Some(first) = opening.past.ideas[id].filter(|y| *y <= year && idea.year > calendar::FIRST_YEAR) else { continue };
                if first == year || came.iter().all(|t| t[id.index()].is_none()) {
                    // It is had where most people are, or somewhere else.
                    if let Some(t) = luck.who(idea.key).why("where").pick(&heads.iter().map(|h| h * h).collect::<Vec<_>>()) { came[t][id.index()] = Some((year, None)); }
                    continue;
                }
                let know: Vec<Option<i32>> = came.iter().map(|t| t[id.index()].map(|c| c.0)).collect();
                if know.iter().all(Option::is_some) { continue; }
                let spreads: f64 = opening.past.ideas.iter().filter(|(_, y)| y.is_some_and(|y| y < year)).flat_map(|(i, _)| &facts.ideas[i].effects).filter(|e| e.what == "idea.spread" && (e.of.is_none() || e.of.as_deref() == Some(&idea.branch))).filter_map(|e| e.times).product();
                for t in 0..towns {
                    if know[t].is_some() { continue; }
                    let heard: Vec<f64> = (0..towns).map(|s| know[s].map_or(0.0, |y| talk[t][s] * able(g, idea.year, y, year))).collect();
                    let sum: f64 = heard.iter().sum();
                    let a_year = g.get(&PASSES) * sum * ready * (1.0 + 0.5 * g.get(&ALIKE)) * spreads;
                    let luck = luck.who(idea.key).nth(year as i64).nth(t as i64);
                    if !luck.happens(1.0 - maths::exp(-a_year)) { continue; }
                    came[t][id.index()] = Some((year, luck.nth(1).pick(&heard)));
                }
            }
        }
        for (id, idea) in facts.ideas.iter() {
            if idea.year <= calendar::FIRST_YEAR || opening.past.ideas[id].is_none() { continue; }
            for t in 0..towns {
                let Some((year, from)) = came[t][id.index()] else { continue };
                let since = Day::of(year, Month(0), 1) + luck.who(idea.key).why("the day").nth(t as i64).below(calendar::DAYS_IN_YEAR as u64) as i32;
                let since = since.min(look.day);
                self.set(look.day, TownId::new(t), id, board::Known { skill: able(g, idea.year, year, now) as f32, since, from: from.map(TownId::new), ..board::Known::default() });
                self.used[(TownId::new(t), id)] = cost::share_after(g, cost::first_pace(look, idea), look.day.years_since(since)) as f32;
                self.done[(TownId::new(t), id)] = look.day;
                let first = &mut self.ideas[id].first;
                if first.is_none_or(|f| since < f.0) { *first = Some((since, TownId::new(t))); }
            }
        }
    }
}
