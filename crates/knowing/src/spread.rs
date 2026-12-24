//! How an idea gets from town to town: with goods, with people who settle, and along the
//! road. Each town listens on a day of its own every month.
//!
//! It does not travel blind. Whoever sells engines, and whoever goes out to copy them, goes first
//! where they would bring most (`gain`); and nobody tells a town of what would not pay there.
//!
//! No rule here knows of mountains. A range makes the road between two towns longer in
//! hours, fewer people and goods pass, and so an idea waits there for years.

use crate::{Knowing, given::*, seen::ROUND, skill, skill::Heard};
use base::*;
use board::{Look, Tray};

/// What a town hears from another in a year, by how it comes.
#[derive(Clone, Copy, Debug)]
struct Talk { from: TownId, trade: f64, movers: f64, road: f64 }

impl Talk {
    fn all(&self) -> f64 { self.trade + self.movers + self.road }
    fn mostly(&self) -> &'static str {
        if self.trade >= self.movers && self.trade >= self.road {
            "knowing.because.trade"
        } else if self.movers >= self.road {
            "knowing.because.movers"
        } else {
            "knowing.because.road"
        }
    }
}

/// So many of the towns one hears most from are listened to. The rest would add a few in
/// a hundred, and they are heard through the ones between.
const LISTENS_TO: usize = 24;

pub(crate) fn today(k: &mut Knowing, look: &Look, tray: &mut Tray, towns: &[TownId]) {
    if towns.is_empty() { return; }
    let trade = trade_with(look, towns);
    for (n, &t) in towns.iter().enumerate() {
        if t.index() >= k.known.rows() { continue; }
        let talks = talks(k, look, t, &trade[n]);
        // Whoever came is part of the town after a year.
        let stay = 1.0 - ROUND as f32 / calendar::DAYS_IN_YEAR as f32;
        if let Some(came) = k.came.get_mut(t) {
            came.iter_mut().for_each(|c| c.1 *= stay);
            came.retain(|c| c.1 >= 0.5);
        }
        if !talks.is_empty() { listen(k, look, tray, t, &talks); }
    }
}

/// Pounds' worth of goods a month between each of these towns and every other, both ways:
/// whoever sells in a strange town looks about there too.
fn trade_with(look: &Look, towns: &[TownId]) -> Vec<Vec<f64>> {
    let all = look.board.towns.len();
    let mut slot = vec![usize::MAX; all];
    for (n, t) in towns.iter().enumerate() {
        if let Some(s) = slot.get_mut(t.index()) { *s = n; }
    }
    let mut out = vec![vec![0.0; all]; towns.len()];
    for f in &look.board.flows {
        let (a, b) = (f.from.index(), f.to.index());
        if a >= all || b >= all || a == b { continue; }
        if slot[b] != usize::MAX { out[slot[b]][a] += f.coin.to_f64(); }
        if slot[a] != usize::MAX { out[slot[a]][b] += f.coin.to_f64(); }
    }
    out
}

fn talks(k: &Knowing, look: &Look, t: TownId, trade: &[f64]) -> Vec<Talk> {
    // Whoever settles brings what he can do, to the town or to a farm that sells there.
    let people = look.board.towns[t].everybody().max(1) as f64;
    // Everything it sells and everything it buys from elsewhere.
    let turnover = (k.seen.turnover(t) + trade.iter().sum::<f64>()).max(1e-9);
    let routes = look.board.routes.get(t);
    let mut out: Vec<Talk> = Vec::new();
    for (s, line) in look.board.towns_alive() {
        if s == t || s.index() >= k.known.rows() { continue; }
        let came = k.came.get(t).and_then(|c| c.iter().find(|c| c.0 == s)).map_or(0.0, |c| c.1 as f64);
        let hours = routes.and_then(|r| r.people.get(s)).and_then(|r| r.as_ref()).map(|r| r.hours as f64);
        // Larger towns are visited more, though not in step with their size.
        let road = hours.map_or(0.0, |h| {
            maths::sqrt(line.people as f64 / 10_000.0) * maths::exp(-h / look.given(&VISIT_HOURS).max(1e-6))
        });
        let talk = Talk {
            from: s,
            trade: look.given(&TALK_TRADE) * trade.get(s.index()).copied().unwrap_or(0.0) / turnover,
            movers: look.given(&TALK_MOVERS) * came / people,
            road: look.given(&TALK_ROAD) * road,
        };
        if talk.all() > 1e-4 { out.push(talk); }
    }
    out.sort_by(|a, b| b.all().total_cmp(&a.all()).then(a.from.cmp(&b.from)));
    out.truncate(LISTENS_TO);
    out
}

fn listen(k: &mut Knowing, look: &Look, tray: &mut Tray, t: TownId, talks: &[Talk]) {
    let key = look.board.towns[t].key;
    let mut crafts = skill::crafts(k, look, t);
    let read = look.board.living.get(t).map_or(0.0, |l| l.schooled as f64).clamp(0.0, 1.0);
    let ready = maths::lerp(look.given(&UNSCHOOLED), 1.0, read);
    let luck = look.luck(key, "hears of an idea");
    // What helps ideas about is asked once for each branch.
    let mut quicker: Vec<(&str, f64)> = Vec::new();
    for (id, idea) in look.facts.ideas.iter() {
        if k.skill(t, id) > 0.0 || k.ideas[id].towns == 0 || k.ideas[id].held { continue; }
        let heard: Vec<f64> = talks.iter().map(|s| s.all() * k.skill(s.from, id) as f64).collect();
        let sum: f64 = heard.iter().sum();
        if sum <= 0.0 { continue; }
        let asked = quicker.iter().find(|q| q.0 == idea.branch).map(|q| q.1);
        let spread = match asked {
            Some(q) => q,
            None => {
                let q = look.board.effects.times(Some(t), "idea.spread", Some(&idea.branch));
                quicker.push((&idea.branch, q));
                q
            }
        };
        let alike = 1.0 + look.given(&ALIKE) * crafts[idea.craft as usize] as f64;
        let unheard = idea.after.iter().filter(|a| k.skill(t, **a) <= 0.0).count();
        let draws = cost::draws(look.givens, k.known[(t, id)].pays.map(f64::from));
        if draws <= 0.0 { continue; }
        let a_year = look.given(&PASSES) * draws * sum * ready * alike * spread * maths::pow(look.given(&UNFOUNDED), unheard as f64);
        let likely = 1.0 - maths::exp(-a_year * ROUND as f64 / calendar::DAYS_IN_YEAR as f64);
        let luck = luck.who(idea.key);
        if !luck.happens(likely) { continue; }
        let Some(source) = luck.nth(1).pick(&heard).map(|i| talks[i]) else { continue };
        let because = Some(Said::new(source.mostly()).with(Arg::Town(source.from)).with(Arg::Town(t)));
        skill::learn(k, look, tray, t, id, Heard { from: Some(source.from), because, by_hand: false });
        let of_craft = &mut crafts[idea.craft as usize];
        *of_craft = of_craft.max(k.skill(t, id));
    }
}
