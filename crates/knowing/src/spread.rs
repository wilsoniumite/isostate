//! How an idea gets from town to town: it is heard of from those of whom one hears (`hearing`). Each
//! town listens on a day of its own every month.
//!
//! It does not travel blind. Whoever sells engines, and whoever goes out to copy them, goes first
//! where they would bring most (`gain`); and nobody tells a town of what would not pay there.
//!
//! From whom a town hears is no business of this page: see `hearing`.

use crate::{Knowing, given::*, seen::ROUND, skill, skill::Heard};
use base::*;
use board::{By, Ear, Look, Tray};

/// The towns whose turn it is listen to those of whom they hear.
pub(crate) fn today(k: &mut Knowing, look: &Look, tray: &mut Tray, towns: &[TownId]) {
    let lines = std::mem::take(&mut k.hears);
    for (t, line) in lines.iter().filter(|l| towns.contains(&l.0) && !l.1.from.is_empty()) { listen(k, look, tray, *t, &line.from); }
    k.hears = lines;
}

/// How a town has it from another.
pub(crate) fn heard_by(ear: &Ear, here: TownId) -> Said {
    let said = |word: &'static str| Said::new(word).with(Arg::Town(ear.town)).with(Arg::Town(here));
    match ear.by {
        By::Trade => said("knowing.because.trade"),
        By::Movers => said("knowing.because.movers"),
        By::Road | By::Passed => said("knowing.because.road"),
        By::Told(good) => said("knowing.because.told").with(Arg::Good(good)),
        By::Wire(good) => said("knowing.because.wire").with(Arg::Good(good)),
    }
}

fn listen(k: &mut Knowing, look: &Look, tray: &mut Tray, t: TownId, talks: &[Ear]) {
    let key = look.board.towns[t].key;
    let mut crafts = skill::crafts(k, look, t);
    let read = look.board.living.get(t).map_or(0.0, |l| l.schooled as f64).clamp(0.0, 1.0);
    let ready = maths::lerp(look.given(&UNSCHOOLED), 1.0, read);
    let luck = look.luck(key, "hears of an idea");
    // What helps ideas about is asked once for each branch.
    let mut quicker: Vec<(&str, f64)> = Vec::new();
    for (id, idea) in look.facts.ideas.iter() {
        if k.skill(t, id) > 0.0 || k.ideas[id].towns == 0 || k.ideas[id].held { continue; }
        let heard: Vec<f64> = talks.iter().map(|s| s.talk as f64 * k.skill(s.town, id) as f64).collect();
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
        let because = Some(heard_by(&source, t));
        skill::learn(k, look, tray, t, id, Heard { from: Some(source.town), because, by_hand: false });
        let of_craft = &mut crafts[idea.craft as usize];
        *of_craft = of_craft.max(k.skill(t, id));
    }
}
