//! Laws by voice (docs/rules/voice.md; docs/designs/politics.md, pieces 5 and
//! 6, a first cut). With `state.voice` at 1, every law left to Automatic is
//! weighed each year as the year closes, instead of being met by the book of
//! acts:
//!
//! - **The weighing.** For each answer one step from the one in force, last
//!   year's books read as if it had been in force (`laws::sheet_for`, piece 2's
//!   sheet). Its support is the sum over the groups of voice × people × the
//!   share of the group's income it would have given (above nothing) or cost
//!   (below). A step whose support holds above nothing for `SPAN` years running
//!   is made, and takes force on 1 January.
//! - **The vote** (`state.vote`), left to Automatic: those with a voice widen
//!   it one step when what the voiceless cost them last year (the hands who
//!   sailed or died of a dearth, each a hand's share of the owners' income
//!   lost) was more than the first step the wider vote would carry would have
//!   cost them, and that held for `SPAN` years running.
//!
//! It reads last year's books and sets laws as the year closes; it stays out
//! of the month. The rent's part, which the month reads from the parameters
//! (`Params::rent_part`), is mirrored into `Params::rent_voice` by `mirror`.
//! With `state.voice` at 0 every hook returns at once: the game is the book's
//! to the byte.

use serde::Serialize;

use crate::laws::{self, Sheet, Who};
use crate::params::Params;
use crate::rulebook::FIGURES;
use crate::state::State;

/// The laws the voice weighs, in the order `VoiceState::answers` keeps them.
pub const WEIGHED: [&str; 7] = ["rent_by_head", "state.school_years", "state.pension_age", "state.pension_share", "state.university_share", "state.tax", "state.relief"];

/// Years a step's support must hold above nothing before it is made: the
/// mean of three of Britain's spans from first bill to act, rounded (the
/// first reform, March 1831 to June 1832; ten hours, Ashley's amendment of
/// 1844 to the act of 1847; the pension, the bills from 1900 to the act of
/// 1908: 1, 3 and 8 years). Wikipedia's pages on the three acts.
pub const SPAN: u32 = 4;

/// The voice of the towns' workers under the town householders: the share of
/// grown men in England and Wales with a vote after the act of 1867, two in
/// seven (one million of seven before it, doubled). Wikipedia, "Reform Act 1867".
pub const TOWN_HOUSEHOLDERS: f64 = 2.0 / 7.0;
/// The workers' voice under every householder: two grown men in three in
/// England and Wales after the act of 1884. Wikipedia, "Representation of the
/// People Act 1884".
pub const HOUSEHOLDERS: f64 = 2.0 / 3.0;

/// The vote's answers, as `state.vote` sets them.
pub const EVERYBODY: f64 = 3.0;

/// What the voice keeps between years (`st.voice`). Empty while laws come by the book.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VoiceState {
    /// the voice has weighed a year: its answers are the laws it holds
    pub begun: bool,
    /// each weighed law's answer by voice, in `WEIGHED`'s order
    pub answers: Vec<f64>,
    /// the years each law's step down and step up has held its support above nothing
    pub held: Vec<[u32; 2]>,
    /// the vote by voice (0 the owners to 3 everybody), and the years a widening has held
    pub vote: f64,
    pub vote_held: u32,
    /// the people gone abroad as the last year closed (`State::pp_emigrants`)
    pub gone_last: f64,
    /// the vote's weighing last year, each over the owners' income: what the
    /// voiceless cost those with a voice, and what the first step a wider vote
    /// would carry would have cost them
    pub costs: [f64; 2],
    /// every step the voice has made
    pub acts: Vec<VoiceAct>,
}

/// One step the voice made.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct VoiceAct {
    /// the year it was carried; it takes force on 1 January after
    pub year: i64,
    /// the law's name (`state.vote` for a widening)
    pub law: String,
    pub from: f64,
    pub to: f64,
    /// its support as it was made, and each group's voice and the share of its
    /// income the step would have moved (workers, owners)
    pub support: f64,
    pub voices: [f64; 2],
    pub shares: [f64; 2],
    /// for a widening: what the voiceless cost those with a voice last year, and
    /// what the first step the wider vote would carry would have cost them, each
    /// over the owners' income
    pub costs: [f64; 2],
}

/// Whether laws come by voice.
pub fn on(P: &Params) -> bool {
    P.state.enabled && P.state.voice >= 1.0
}

/// A law's answers, the book's left out, in order.
pub fn steps(name: &str) -> Vec<f64> {
    FIGURES.iter().find(|f| f.0 == name).map_or(Vec::new(), |f| f.1.iter().map(|o| o.1).filter(|&v| v >= 0.0).collect())
}

/// A law's answer as the chip sets it (below nothing, Automatic).
pub fn chip(P: &Params, name: &str) -> f64 {
    let sp = &P.state;
    match name {
        "rent_by_head" => P.rent_by_head,
        "state.school_years" => sp.school_years,
        "state.pension_age" => sp.pension_age,
        "state.pension_share" => sp.pension_share,
        "state.university_share" => sp.university_share,
        "state.tax" => sp.tax,
        "state.relief" => sp.relief,
        "state.vote" => sp.vote,
        _ => 0.0,
    }
}

/// What a law starts at by voice: nothing, and the pension's age at 70.
fn start(name: &str) -> f64 {
    if name == "state.pension_age" { crate::purse::book::PENSION_FIRST.0 } else { 0.0 }
}

/// The voice's answer to a weighed law.
pub fn answer(st: &State, name: &str) -> f64 {
    match WEIGHED.iter().position(|n| *n == name) {
        Some(i) if st.voice.begun => st.voice.answers.get(i).copied().unwrap_or(start(name)),
        _ => start(name),
    }
}

/// The vote in force: the chip's, or the voice's.
pub fn vote(st: &State, P: &Params) -> f64 {
    if P.state.vote >= 0.0 { P.state.vote } else { st.voice.vote }
}

/// The workers' share in the towns, for the town householders.
fn urban(st: &State) -> f64 {
    let (mut pop, mut urban) = (0.0, 0.0);
    for t in 0..st.T_max.min(st.pop.len()).min(st.urban_pop.len()) {
        if st.town_active[t] {
            pop += st.pop[t];
            urban += st.urban_pop[t];
        }
    }
    if pop > 0.0 { (urban / pop).clamp(0.0, 1.0) } else { 0.0 }
}

/// Each group's voice under a vote, nothing to one: workers, owners.
pub fn voices(vote: f64, urban: f64) -> [f64; 2] {
    if vote >= EVERYBODY {
        [1.0, 1.0]
    } else if vote >= 2.0 {
        [HOUSEHOLDERS, 1.0]
    } else if vote >= 1.0 {
        [TOWN_HOUSEHOLDERS * urban, 1.0]
    } else {
        [0.0, 1.0]
    }
}

/// The voices in force now.
pub fn voices_now(st: &State, P: &Params) -> [f64; 2] {
    voices(vote(st, P), urban(st))
}

/// A sheet's support under these voices: over the groups, voice × people ×
/// the share of the group's income the answer would have moved.
pub fn support(s: &Sheet, voices: [f64; 2]) -> f64 {
    let w = voices[0] * s.people[0] * s.share(Who::Workers);
    let o = voices[1] * s.people[1] * s.share(Who::Owners);
    w + o
}

/// What a sheet would have cost those with these voices, in money: each
/// group's loss weighed by its voice (nothing where the groups would gain).
fn cost(s: &Sheet, voices: [f64; 2]) -> f64 {
    (-(voices[0] * s.net(Who::Workers) + voices[1] * s.net(Who::Owners))).max(0.0)
}

/// The answer in `list` nearest `x`.
fn nearest(list: &[f64], x: f64) -> usize {
    let mut k = 0;
    for (i, v) in list.iter().enumerate() {
        if (v - x).abs() < (list[k] - x).abs() {
            k = i;
        }
    }
    k
}

/// An answer as a word: its chip's.
pub fn word(name: &str, v: f64) -> String {
    FIGURES.iter().find(|f| f.0 == name).and_then(|f| f.1.iter().find(|o| o.1 == v)).map_or_else(|| format!("{v}"), |o| o.0.to_string())
}

/// The voice begun from the laws in force: as a game begins, nothing; in a
/// game switched to it, the book's laws as they stand.
fn begin(st: &mut State, P: &Params) {
    let p = &st.purse;
    let now = |name: &str| -> f64 {
        let x = match name {
            "rent_by_head" => P.rent_part(),
            "state.school_years" => p.school_law,
            "state.pension_age" if p.pension_age > 0.0 => p.pension_age,
            "state.pension_age" => start(name),
            "state.pension_share" => p.pension_share,
            "state.university_share" => p.uni.share,
            "state.tax" => p.tax,
            _ => p.relief,
        };
        let list = steps(name);
        list[nearest(&list, x)]
    };
    let answers: Vec<f64> = WEIGHED.iter().map(|n| now(n)).collect();
    let v = &mut st.voice;
    v.answers = answers;
    v.held = vec![[0, 0]; WEIGHED.len()];
    v.vote = 0.0;
    v.vote_held = 0;
    v.gone_last = st.pp_emigrants;
    v.begun = true;
}

/// One step weighed this year.
struct Step {
    law: usize,
    dir: usize,
    to: f64,
    support: f64,
    shares: [f64; 2],
}

/// The year's weighing (`purse::close_year`, once the year is put away and
/// before the laws are read): every law left to Automatic, and the vote.
/// News of what is carried goes to `news`, told in January.
pub fn weigh(st: &mut State, P: &Params, year: i64, news: &mut Vec<(f64, String, String)>) {
    if !on(P) {
        return;
    }
    if !st.voice.begun {
        begin(st, P);
    }
    // a law a chip holds: its support starts again, and the voice holds the answer in
    // force, so that a law given back to Automatic goes on from where it stands and
    // not from the voice's answer of before the chip (the-voice's doubt, mended in laws-truth)
    let v = &mut st.voice;
    for (i, held) in v.held.iter_mut().enumerate() {
        let c = chip(P, WEIGHED[i]);
        if c >= 0.0 {
            *held = [0, 0];
            let list = steps(WEIGHED[i]);
            if !list.is_empty() {
                v.answers[i] = list[nearest(&list, c)];
            }
        }
    }
    let Some(b) = laws::Books::read(st, P) else {
        st.voice.gone_last = st.pp_emigrants;
        return;
    };
    let urban = urban(st);
    let vote_now = vote(st, P);
    let vs = voices(vote_now, urban);
    let wide = (vote_now < EVERYBODY).then(|| voices(vote_now + 1.0, urban));
    // each step's support, read before anything is moved
    let mut weighed: Vec<(usize, usize, f64, f64, [f64; 2])> = Vec::new();
    // the first step the wider vote would carry: its support under it, and its cost to those with a voice now
    let mut first: Option<(f64, f64)> = None;
    for (i, name) in WEIGHED.iter().enumerate() {
        if chip(P, name) >= 0.0 {
            continue;
        }
        let list = steps(name);
        let k = nearest(&list, st.voice.answers[i]);
        for dir in 0..2 {
            let j = if dir == 0 { k.checked_sub(1) } else { (k + 1 < list.len()).then_some(k + 1) };
            let Some(j) = j else { continue };
            let s = laws::sheet_for(&b, st, P, year, name, list[j]);
            let sup = support(&s, vs);
            if let Some(w) = wide {
                let sw = support(&s, w);
                if sw > 0.0 && sup <= 0.0 && first.is_none_or(|f| sw > f.0) {
                    first = Some((sw, cost(&s, vs)));
                }
            }
            weighed.push((i, dir, list[j], sup, [s.share(Who::Workers), s.share(Who::Owners)]));
        }
    }
    // the years each has held, and the steps made
    let v = &mut st.voice;
    let mut made: Vec<Step> = Vec::new();
    for &(i, dir, to, sup, shares) in &weighed {
        let h = &mut v.held[i][dir];
        *h = if sup > 0.0 { *h + 1 } else { 0 };
        if *h >= SPAN {
            match made.iter_mut().find(|m| m.law == i) {
                Some(m) if m.support >= sup => {}
                Some(m) => *m = Step { law: i, dir, to, support: sup, shares },
                None => made.push(Step { law: i, dir, to, support: sup, shares }),
            }
        }
    }
    let mut first_school = false;
    for m in &made {
        let name = WEIGHED[m.law];
        let from = v.answers[m.law];
        v.answers[m.law] = m.to;
        v.held[m.law] = [0, 0];
        if name == "state.school_years" && from <= 0.0 && m.to > 0.0 {
            first_school = true;
        }
        v.acts.push(VoiceAct { year, law: name.to_string(), from, to: m.to, support: m.support, voices: vs, shares: m.shares, costs: [0.0; 2] });
        news.push((0.75, title(name, m.to, m.dir == 1), carried(vote_now, vs, m.shares)));
    }
    // the vote, left to Automatic: widened when holding the voiceless down cost more than giving way
    if P.state.vote < 0.0 && vote_now < EVERYBODY {
        let sailed = (st.pp_emigrants - st.voice.gone_last).max(0.0);
        let starved = st.ages.years.last().filter(|a| a.year == year).map_or(0.0, |a| a.dearth_k * a.people / 1000.0);
        let gone = sailed + starved;
        // a hand gone takes a hand's share of the owners' rent and profit with it
        let per_hand = if b.people[0] > 0.0 { b.income[1] / b.people[0] } else { 0.0 };
        let held_down = gone * per_hand;
        let give_way = first.map_or(0.0, |f| f.1);
        let v = &mut st.voice;
        v.vote_held = if held_down > give_way { v.vote_held + 1 } else { 0 };
        let over = |x: f64| if b.income[1] > 0.0 { x / b.income[1] } else { 0.0 };
        let costs = [over(held_down), over(give_way)];
        v.costs = costs;
        if v.vote_held >= SPAN {
            let to = vote_now + 1.0;
            v.acts.push(VoiceAct { year, law: "state.vote".into(), from: vote_now, to, support: held_down - give_way, voices: vs, shares: [0.0; 2], costs });
            v.vote = to;
            v.vote_held = 0;
            news.push((0.8, format!("The vote widened: {}", word("state.vote", to).to_lowercase()), widened(gone, costs)));
        }
    }
    st.voice.gone_last = st.pp_emigrants;
    if first_school {
        // the first schools by voice, as the book's would be: the university is founded after it
        st.purse.acts.push(crate::purse::Act { year, what: "schools".into(), at: answer(st, "state.school_years"), share: 0.0 });
    }
}

/// The rent's part by voice, into the parameters the month reads
/// (`Params::rent_part`), as the year closes (`sim::end_year`, after the purse).
pub fn mirror(st: &State, P: &mut Params) {
    let x = if on(P) && P.rent_by_head < 0.0 { answer(st, "rent_by_head") } else { 0.0 };
    if P.rent_voice != x {
        P.rent_voice = x;
    }
}

/// A carried step's headline: the law and its new answer.
fn title(name: &str, to: f64, up: bool) -> String {
    let label = crate::rulebook::label(name);
    let w = word(name, to);
    if up { format!("{label}: {w}, carried by vote") } else { format!("{label}: {w}, cut back by vote") }
}

fn pct(x: f64) -> String {
    let p = 100.0 * x.abs();
    if p < 9.95 { format!("{p:.1}%") } else { format!("{p:.0}%") }
}

/// Who carried a step, against whom, and what last year's books said each would
/// gain or lose.
fn carried(vote: f64, vs: [f64; 2], shares: [f64; 2]) -> String {
    let workers = if vote >= 1.0 && vote < 2.0 { "the town workers" } else { "the workers" };
    let names = [workers, "the owners"];
    let side = |sign: f64| -> Vec<&str> { (0..2).filter(|&k| vs[k] > 0.0 && shares[k] * sign > 0.0).map(|k| names[k]).collect() };
    let (pro, con) = (side(1.0), side(-1.0));
    let mut out = String::new();
    let cap = |s: &str| {
        let mut c = s.chars();
        c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str())
    };
    match (pro.first(), con.first()) {
        (Some(p), Some(c)) => out.push_str(&format!("{} outvoted {c}, after {SPAN} years of a majority.", cap(p))),
        (Some(p), None) => out.push_str(&format!("{} carried it unopposed, after {SPAN} years of a majority.", cap(p))),
        _ => out.push_str(&format!("Carried after {SPAN} years of a majority.")),
    }
    let say = |k: usize, who: &str| -> String {
        let x = shares[k];
        if x > 0.0 { format!("{who} gain {} of their income", pct(x)) } else if x < 0.0 { format!("{who} lose {}", pct(x)) } else { format!("{who} neither gain nor lose") }
    };
    out.push_str(&format!(" On last year's books {} and {}.", say(0, "workers"), say(1, "owners")));
    out
}

/// Why the vote was widened, in two sentences.
fn widened(gone: f64, costs: [f64; 2]) -> String {
    format!(
        "{:.0} workers sailed or starved last year, costing the owners {} of their income. The first law a wider vote would carry costs them {}.",
        gone,
        pct(costs[0]),
        pct(costs[1])
    )
}

/// The voice's last step on a law, as the Laws tab tells it: the year it took
/// force and a sentence.
pub fn last_act(st: &State, name: &str) -> Option<(i64, String)> {
    let a = st.voice.acts.iter().rev().find(|a| a.law == name)?;
    let why = if name == "state.vote" {
        format!("Holding the voiceless down cost the owners {} of their income in {}, more than giving way.", pct(a.costs[0]), a.year)
    } else {
        format!("Its support held above nothing for {SPAN} years, to {}. Workers stood to move {} of their income, owners {}.", a.year, signed(a.shares[0]), signed(a.shares[1]))
    };
    Some((a.year + 1, why))
}

fn signed(x: f64) -> String {
    if x > 0.0 {
        format!("+{}", pct(x))
    } else if x < 0.0 {
        format!("−{}", pct(x))
    } else {
        "0%".to_string()
    }
}

// kept in a saved game (state_file.rs)
crate::state_file::keep!(VoiceState { begun, answers, held, vote, vote_held, gone_last, costs, acts });
crate::state_file::keep!(VoiceAct { year, law, from, to, support, voices, shares, costs });

#[cfg(test)]
mod tests {
    use super::*;

    fn sheet(net: [f64; 2]) -> Sheet {
        Sheet {
            year: 1900,
            lines: vec![
                laws::Line { who: Who::Workers, what: "Rent dividend", total: net[0] },
                laws::Line { who: Who::Owners, what: "Land rent", total: net[1] },
            ],
            given_up: 0.0,
            given_up_what: "",
            people: [990.0, 10.0],
            income: [9900.0, 5000.0],
            idle: None,
            reach: None,
        }
    }

    #[test]
    fn support_is_voice_times_people_times_the_share_of_income() {
        // workers gain 990 (a tenth of their income), owners lose 990 (about a fifth of theirs)
        let s = sheet([990.0, -990.0]);
        assert_eq!(support(&s, [0.0, 1.0]), 10.0 * -990.0 / 5000.0);
        let all = support(&s, [1.0, 1.0]);
        assert!((all - (990.0 * 0.1 - 10.0 * 0.198)).abs() < 1e-12, "{all}");
        let town = support(&s, voices(1.0, 0.5));
        assert!((town - (TOWN_HOUSEHOLDERS * 0.5 * 990.0 * 0.1 - 1.98)).abs() < 1e-12, "{town}");
    }

    #[test]
    fn a_group_left_neither_for_nor_against_weighs_nothing() {
        let s = sheet([0.0001, 0.0]);
        assert_eq!(support(&s, [1.0, 1.0]), 0.0);
    }

    /// A law a chip holds is held by the voice at the chip's answer, so that given
    /// back to Automatic it goes on from where it stands (the-voice's doubt).
    #[test]
    fn a_law_given_back_to_automatic_goes_on_from_the_answer_in_force() {
        let mut P = crate::params::default_params();
        P.state.enabled = true;
        P.state.voice = 1.0;
        let mut st = State::default();
        let mut news = Vec::new();
        weigh(&mut st, &P, 1900, &mut news);
        let i = WEIGHED.iter().position(|n| *n == "state.pension_share").unwrap();
        assert_eq!(st.voice.answers[i], 0.0);
        P.state.pension_share = 0.4;
        weigh(&mut st, &P, 1901, &mut news);
        P.state.pension_share = -1.0;
        assert_eq!(answer(&st, "state.pension_share"), 0.4);
    }

    #[test]
    fn the_steps_leave_out_the_book() {
        assert_eq!(steps("state.tax"), vec![0.0, 1.0]);
        assert_eq!(steps("state.pension_age"), vec![60.0, 65.0, 70.0]);
        assert_eq!(steps("rent_by_head"), vec![0.0, 0.25, 0.5, 1.0]);
        assert_eq!(nearest(&steps("state.university_share"), 0.012), 0);
        assert_eq!(nearest(&steps("state.university_share"), 0.14), 2);
    }

    #[test]
    fn the_news_says_who_carried_it_and_against_whom() {
        let said = carried(3.0, [1.0, 1.0], [0.04, -0.2]);
        assert!(said.starts_with("The workers outvoted the owners"), "{said}");
        assert!(said.contains("workers gain 4.0% of their income and owners lose 20%"), "{said}");
        let alone = carried(0.0, [0.0, 1.0], [-0.01, 0.02]);
        assert!(alone.starts_with("The owners carried it unopposed"), "{alone}");
        assert!(title("state.school_years", 6.0, true).split_whitespace().count() <= 8);
    }
}
