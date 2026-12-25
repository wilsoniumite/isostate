//! What people tell of what they have been through, and what whoever hears it reckons with.
//!
//! What one hears is no memory, and is written into none. It takes the place of the first belief. Everybody used to
//! begin with the same few figures, what the attorneys and the old people say: that on a hundred pounds eight shillings are
//! lost in a year, that there is a hunger every six years. Now those who are heard weigh beside that as
//! one's own life does, by the same sum, each year of theirs as far as one hears them:
//!
//! ```text
//! first belief = (what the old people say x its weight + what those have been through whom he hears) / (its weight + their years)
//! he expects   = (first belief x its weight + what he has been through) / (its weight + his years)
//! ```
//!
//! So whoever is young, or begins something, goes by what is said around him, and whoever has seen much goes by
//! that. Not one new figure had to be guessed for it.
//!
//! **Told is what was lived through, and not what is feared.** The other way was tried on paper and in towns in a row
//! (`comparison/toys/fear-told.py`). When people tell what they expect, with what they were told in it, every word
//! comes back to them after some weeks and is counted again: a valley where all is well for a year fears next to
//! nothing any more, and after one bad week a new town reckons with seven times as many hungers as the old people do. What was believed at
//! first, which holds a judgement steady, is talked away. It takes a further figure to stop that, and this takes
//! none. A fright then goes to those who hear the ones who lived through it, and no further.
//!
//! **Nobody has to be told what he was there for himself.** At home most of the talk is of weeks that he has lived through too, at the same
//! market. Counted again as news they would weigh twice, and a few calm years would talk every fear away. So of what is
//! told in his own town the years count that he has not seen himself. Of those that he has seen one thing is news: that it went
//! otherwise for others. Whoever has a full larder and lives among people who starve is frightened a little by them, and the
//! less the more he has seen himself. ("If maybe your stores are fine, but if your sort of neighbor has this kind of fear, then you
//! might absorb a bit of that", Stella, 24 December 2026.) And of what was lost at home only what others lost counts, for
//! nobody frightens himself twice.

use crate::{HEARD_FOR, Lacks, Lived, ON, Of, On, Outcome, REMEMBERS, Risked, Short, expects_to_lose, hope};
use base::*;
use serde::{Deserialize, Serialize};

/// What people who live in one way in one town have been through, a mean for one of them. Of what they ran short of it is what
/// each has had an eye on, by heads. Of what they lost it is so much for every pound that all of them own, whether they
/// had any out in that way or not. Whoever never lent has nothing to say about it, and nobody makes up for him: one who lent among a hundred
/// is heard for a hundredth part of the time. (Until 25 December 2026 only those counted who had lent, and one lender's loss was told as if all had lost.)
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Told {
    lost: [Risked; ON.len()],
    /// Pounds that those own of whom that is the mean.
    had: [f64; ON.len()],
    /// What came of what they began, by the kind of thing, for every pound that those own who could have begun something.
    came: Vec<(Key, Outcome)>,
    began: f64,
    short: Vec<(Of, Short)>,
}

/// Adds up what each of them has been through.
#[derive(Clone, Debug, Default)]
pub struct Tells { told: Told, heads: Vec<f64> }

impl Tells {
    /// Those who have added it up already, and others who live as they do beside them.
    pub fn beside(told: &Told, heads: f64) -> Tells {
        let mut lost = told.lost;
        for (l, had) in lost.iter_mut().zip(told.had) { *l = l.part(had); }
        let came = told.came.iter().map(|(k, o)| (*k, o.part(told.began))).collect();
        Tells { heads: vec![heads; told.short.len()], told: Told { lost, had: told.had, came, began: told.began, short: told.short.clone() } }
    }

    /// One of them, or so many who have been through it together, and all that they owned before they lost any of it.
    pub fn adds(&mut self, givens: &Givens, day: Day, who: &Lived, heads: f64, had: f64) {
        for on in ON { self.risked(givens, day, on, who.risked(on), had); }
        for (of, short) in who.shorts() { self.short(*of, short, heads); }
    }

    /// What somebody had out in one way and lost of it, who writes that down elsewhere. If he never had any his voice counts all the same.
    pub fn risked(&mut self, givens: &Givens, day: Day, on: On, what: Risked, had: f64) {
        if had <= 0.0 { return; }
        let n = on as usize;
        self.told.lost[n] = self.told.lost[n].and(&what.on(day, givens.get(&REMEMBERS)), givens.get(&REMEMBERS));
        self.told.had[n] += had;
    }

    /// What came of the things that a house of business began, if it ever began any, and what it is worth.
    pub fn began(&mut self, givens: &Givens, came: &[(Key, Outcome)], had: f64) {
        if had <= 0.0 { return; }
        for (kind, what) in came { hope::adds(&mut self.told.came, givens, *kind, what); }
        self.told.began += had;
    }

    pub fn short(&mut self, of: Of, short: &Short, heads: f64) {
        if heads <= 0.0 { return; }
        let list = &mut self.told.short;
        let n = match list.binary_search_by_key(&of, |s| s.0) { Ok(n) => n, Err(n) => { list.insert(n, (of, Short::default())); self.heads.insert(n, 0.0); n } };
        self.heads[n] += heads;
        list[n].1.hears(short, heads / self.heads[n]);
    }

    /// What came of what they began, added up and not yet told.
    pub fn sums(self) -> Vec<(Key, Outcome)> { self.told.came }

    pub fn told(mut self) -> Told {
        for (l, had) in self.told.lost.iter_mut().zip(self.told.had) { if had > 0.0 { *l = l.part(1.0 / had); } }
        if self.told.began > 0.0 { let each = 1.0 / self.told.began; self.told.came.iter_mut().for_each(|c| c.1 = c.1.part(each)); }
        self.told
    }
}

impl Told {
    /// What a town says in one voice: each of its people as many as they are (`parts`, together 1). Who has nothing to say of a thing says
    /// nothing, and nobody makes up for it.
    pub fn in_one(givens: &Givens, day: Day, all: &[Told], parts: &[f64]) -> Told {
        let mut heard = Heard::default();
        for (told, part) in all.iter().zip(parts) { heard.hears(givens, day, told, *part, false); }
        Told { had: heard.lost.map(|l| if l.is_none() { 0.0 } else { 1.0 }), lost: heard.lost, began: if heard.came.is_empty() { 0.0 } else { 1.0 }, came: heard.came, short: heard.far.into_iter().map(|(of, _, s)| (of, s)).collect() }
    }

    pub fn short_of(&self, of: Of) -> Option<&Short> { self.short.binary_search_by_key(&of, |s| s.0).ok().map(|n| &self.short[n].1) }
    pub fn shorts(&self) -> &[(Of, Short)] { &self.short }
}

/// What somebody has heard: of his own town, and of all others together. Each word weighs as far as he hears those who say it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Heard {
    /// Of all that he hears, how much was about this, and what they said, each year of theirs only so far as he hears them.
    home: Vec<(Of, f64, Short)>,
    far: Vec<(Of, f64, Short)>,
    lost: [Risked; ON.len()],
    came: Vec<(Key, Outcome)>,
    /// Of a pound that he himself had out, the part that comes back to him in `lost`, told by his own town; and of one in things that he began.
    own: [f64; ON.len()],
    own_came: f64,
}

impl Heard {
    /// He hears so much of those people. `at_home`: they live in his town.
    pub fn hears(&mut self, givens: &Givens, day: Day, told: &Told, share: f64, at_home: bool) {
        if share <= 0.0 { return; }
        for on in ON {
            let n = on as usize;
            if told.had[n] <= 0.0 { continue; }
            self.lost[n] = self.lost[n].and(&told.lost[n].on(day, givens.get(&REMEMBERS)).part(share), givens.get(&REMEMBERS));
        }
        for (kind, what) in &told.came { hope::adds(&mut self.came, givens, *kind, &what.on(day, givens.get(&REMEMBERS)).part(share)); }
        self.hears_short(&told.short, share, at_home);
    }

    /// He is one of these himself, of whom he hears so much in all: what he has lost is in what they say.
    pub fn is_one_of(&mut self, told: &Told, share: f64) {
        for (own, had) in self.own.iter_mut().zip(told.had) { if had > 0.0 { *own += share / had; } }
        if told.began > 0.0 { self.own_came += share / told.began; }
    }

    /// As if nobody had said what came of anything that somebody began: for a history to be laid beside another.
    pub fn forgets_works(&mut self) { (self.came, self.own_came) = (Vec::new(), 0.0); }

    pub fn hears_short(&mut self, told: &[(Of, Short)], share: f64, at_home: bool) {
        let list = if at_home { &mut self.home } else { &mut self.far };
        // Both stand in the same order.
        let mut n = 0;
        for (of, theirs) in told {
            while n < list.len() && list[n].0 < *of { n += 1; }
            if n == list.len() || list[n].0 != *of { list.insert(n, (*of, 0.0, Short::default())); }
            list[n].1 += share;
            list[n].2.and(theirs, share);
        }
    }

    /// What he reckons with before he has seen anything of it himself, or beside the little that he has seen (`own`). `say` is what the
    /// old people say.
    pub fn short(&self, givens: &Givens, of: Of, say: &Lacks, own: Option<&Short>) -> Lacks { say.beside(givens, self.said(givens, of, own, true)) }
    /// The same if nobody had told him of any town but his own.
    pub fn short_at_home(&self, givens: &Givens, of: Of, say: &Lacks, own: Option<&Short>) -> Lacks { say.beside(givens, self.said(givens, of, own, false)) }

    /// Years, times, weeks, and what those cost, of all that is news to him.
    fn said(&self, givens: &Givens, of: Of, own: Option<&Short>, far: bool) -> [f64; 4] {
        let find = |list: &[(Of, f64, Short)]| list.binary_search_by_key(&of, |s| s.0).ok().map(|n| (list[n].1, list[n].2.all()));
        let mut all = if far { find(&self.far) } else { None }.unwrap_or_default().1;
        let Some((share, home)) = find(&self.home).filter(|h| h.1[0] > 0.0) else { return all };
        let own = own.map_or([0.0; 4], Short::all);
        // The part of their years that he has seen too, and as many of his own, as far as he hears those people.
        let theirs = (own[0] * share / home[0]).min(1.0);
        let his = if own[0] > 0.0 { share.min(home[0] / own[0]) } else { 0.0 };
        // How far he still goes by others: whoever has seen as much as the old people talk of goes by them half as much.
        let weight = givens.get(&HEARD_FOR);
        let listens = weight / (weight + own[0]).max(1e-9);
        for n in 0..4 {
            all[n] += home[n] * (1.0 - theirs);
            // The weeks themselves he has counted already.
            if n > 0 { all[n] += (home[n] * theirs - own[n] * his) * listens; }
        }
        all
    }

    /// Of a pound that is out for a year, what he reckons to lose before he has lost any himself. `mine` is what he has been through:
    /// nobody frightens himself twice.
    pub fn lost(&self, givens: &Givens, day: Day, on: On, say: f64, mine: Risked) -> f64 {
        let (n, years) = (on as usize, givens.get(&REMEMBERS));
        let (all, mine) = (self.lost[n].on(day, years), mine.on(day, years).part(self.own[n]));
        let others = all.but(&mine);
        expects_to_lose(say, years, others.out(), others.gone())
    }

    /// By how much more than its founder's sums say a thing of this kind will bring, as a part of its price, or by how much less: what came of
    /// such things among those whom he hears, and of whatever else was begun. `mine` is what he began himself, and `had` all he owns,
    /// for somebody who has begun something; the same life is not counted twice.
    pub fn hopes(&self, givens: &Givens, day: Day, kind: Key, mine: &Lived, had: f64) -> f64 {
        let (years, weight) = (givens.get(&REMEMBERS), had.max(1.0) * givens.get(&REMEMBERS));
        let own = hope::of_all(mine.came(), givens, day, kind);
        let others = hope::but(hope::of_all(&self.came, givens, day, kind), own.map(|o| o.part(self.own_came)));
        // That sums are right is what everybody believes at first. What came of anything weighs beside that, and what came of this kind beside both.
        (0..2).fold(0.0, |believed, n| hope::weighs(hope::weighs(believed, years, &others[n]), weight, &own[n]))
    }
    pub fn came(&self) -> &[(Key, Outcome)] { &self.came }
}
