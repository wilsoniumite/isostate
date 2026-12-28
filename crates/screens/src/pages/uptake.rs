//! Who knows an idea, and who goes by it: two curves, and often a generation between them.
//!
//! Below the curves stands who uses it today by size, and what keeps the rest. For most things that
//! is no lack of sense: it would not pay them, or what they have is still good.

use super::Ctx;
use super::timeline::graph;
use crate::act::Act;
use crate::figures::{self, Points};
use crate::inks;
use crate::parts::*;
use base::*;
use board::{SIZES, Thing, UseLine, Users, WhyNot};
use record::At;
use ui::{El, GraphLine, TextLook};

const KINDS: [&str; 4] = ["uptake.works", "uptake.farms", "uptake.homes", "uptake.all"];
const BY_HANDS: [&str; SIZES] = ["uptake.small_works", "uptake.middling_works", "uptake.large_works"];
const BY_HA: [&str; SIZES] = ["uptake.small_farms", "uptake.middling_farms", "uptake.large_farms"];
const WHY: [&str; 6] = ["uptake.not.thought", "uptake.not.dear", "uptake.not.unskilled", "uptake.not.old", "uptake.not.waits", "uptake.not.law"];

pub(crate) fn blocks(c: &Ctx, id: IdeaId) -> Vec<El<Act>> {
    let b = c.board();
    // Of the town that is chosen, or else of all of them.
    let towns: Vec<TownId> = match c.town() { Some(t) => vec![t], None => b.towns_alive().map(|t| t.0).collect() };
    let mut out = vec![term(c.w("uptake"), TextLook::Heading, tip("uptake"))];
    if let Some(curves) = curves(c, id) { out.push(curves); }

    let mut not = [0.0f64; WhyNot::EACH.len()];
    let mut any = false;
    // Who has the machines that came with an engine and drives them by the wind uses the machines, and no engine.
    let engines = board::Engines::of(b, c.facts());
    let mut without = false;
    for (who, word) in Users::EACH.into_iter().zip(KINDS) {
        let mut all = UseLine::new(id, who);
        for (t, l) in towns.iter().flat_map(|t| b.uses_of(*t, id).iter().map(move |l| (*t, l))).filter(|l| l.1.who == who) {
            let runs = engines.runs(t, id);
            without |= !runs && l.does() > 0.5;
            for s in 0..SIZES {
                all.could[s] += l.could[s];
                all.many[s] += l.many[s];
                if runs { (all.does[s], all.takers[s]) = (all.does[s] + l.does[s], all.takers[s] + l.takers[s]); }
            }
            for (a, b) in not.iter_mut().zip(l.not) { *a += f64::from(b); }
        }
        if all.could() <= 0.0 { continue; }
        any = true;
        let names = match who { Users::Works => Some(BY_HANDS), Users::Farms => Some(BY_HA), Users::Homes | Users::All => None };
        let Some(names) = names else {
            out.push(line(c, word, all.does() / all.could(), all.could(), None));
            continue;
        };
        // The large first: they mostly have it first.
        for s in (0..SIZES).rev().filter(|s| all.could[*s] > 0.0) {
            let many = (f64::from(all.takers[s]), f64::from(all.many[s]));
            out.push(line(c, names[s], f64::from(all.does[s] / all.could[s]), f64::from(all.could[s]), Some(many)));
        }
    }
    if !any { out.push(small(c.w("uptake.nobody"))); }
    if without { out.push(small(c.w("uptake.no_engine"))); }

    let left: f64 = not.iter().sum();
    if left > 0.5 {
        out.push(term(c.w("uptake.not"), TextLook::Heading, tip("uptake.not")));
        let mut why: Vec<(f64, usize)> = not.iter().enumerate().filter(|n| *n.1 > left * 0.005).map(|(n, x)| (*x, n)).collect();
        why.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
        out.push(bar(why.iter().map(|(x, n)| (*x, inks::part(*n), Some(tip(WHY[*n]).number(x / left, Unit::Share)))).collect(), 10.0));
        for (x, n) in why {
            let name = row(6.0, vec![wide(10.0, El::Bar { parts: vec![(1.0, inks::part(n), None)], high: 10.0 }), term(c.w(WHY[n]), TextLook::Small, tip(WHY[n]))]);
            out.push(pair(name, small(c.num(x / left, Unit::Share))));
        }
    }
    if c.town().is_none() && any { out.push(by_town(c, id, &towns)); }
    out
}

/// A share in whole hundredths: nobody wants to read that one hand in 4,400 has it.
fn whole(c: &Ctx, share: f64) -> String { c.num((share * 100.0).round() / 100.0, Unit::Share) }

/// A name, a bar as long as the share that goes by it, and the share.
fn line(c: &Ctx, word: &'static str, share: f64, hands: f64, many: Option<(f64, f64)>) -> El<Act> {
    let mut about = tip(word).number(share, Unit::Share).part("uptake.hands", hands, Unit::Count);
    if let Some((takers, all)) = many { about = about.part("uptake.takers", takers, Unit::Count).part("uptake.of", all, Unit::Count); }
    row(8.0, vec![wide(150.0, term(c.w(word), TextLook::Small, about)), fill(gauge(share, inks::part(3), 9.0)), right(44.0, El::Text { text: whole(c, share), look: TextLook::Number })])
}

/// Two lines over time: of all towns those that know it, and of all the work that it could change the
/// part that is done by it. What lies between them is the second wait.
fn curves(c: &Ctx, id: IdeaId) -> Option<El<Act>> {
    let at = At::Idea(id);
    let towns = c.board().towns_alive().count().max(1) as f32;
    let know: Points = c.drawn(c.figure(figures::TOWNS_THAT_KNOW, at)?, None).iter().map(|(d, n)| (*d, n.map(|n| (n / towns).min(1.0)))).collect();
    let (could, does) = (c.drawn(c.figure(figures::IDEA_COULD, at)?, None), c.drawn(c.figure(figures::IDEA_DOES, at)?, None));
    let mut uses: Points = Vec::with_capacity(does.len());
    let mut k = 0;
    for ((day, does), (_, could)) in does.iter().zip(could.iter()) {
        while k + 1 < know.len() && know[k + 1].0 <= *day { k += 1; }
        // Where nobody knows it nobody does it, so that the two lines are parts of one whole.
        let of_all = know.get(k).filter(|p| p.0 <= *day).and_then(|p| p.1).unwrap_or(0.0);
        uses.push((*day, does.zip(*could).filter(|x| x.1 > 0.0).map(|(d, c)| (d / c).min(1.0) * of_all)));
    }
    if know.iter().filter(|p| p.1.is_some()).count() < 2 { return None; }
    let mut g = graph(c, Vec::new(), c.run.span, false);
    g.unit = Some(Unit::Share);
    g.lines.push(GraphLine { name: c.w("uptake.know"), points: know, colour: inks::navy(), dashed: false, faint: false, wide: 2.0 });
    g.lines.push(GraphLine { name: c.w("uptake.use"), points: uses, colour: inks::rises(), dashed: false, faint: false, wide: 2.4 });
    Some(El::Graph { graph: g, high: 110.0, pick: Some(|d| Act::ChooseDay(Some(d))) })
}

/// Town by town: since when it is known, and how far it has got about.
fn by_town(c: &Ctx, id: IdeaId, towns: &[TownId]) -> El<Act> {
    let b = c.board();
    let engines = board::Engines::of(b, c.facts());
    let mut all: Vec<(TownId, Option<i32>, f64)> = towns
        .iter()
        .filter(|t| t.index() < b.known.rows())
        .map(|t| {
            let k = &b.known[(*t, id)];
            (*t, (k.skill > 0.0).then(|| k.since.year()), b.used(&engines, *t, id).unwrap_or(0.0))
        })
        .collect();
    all.sort_by(|a, b| b.2.total_cmp(&a.2).then(a.1.unwrap_or(i32::MAX).cmp(&b.1.unwrap_or(i32::MAX))).then(a.0.cmp(&b.0)));
    let rows = all.iter().take(20).map(|(t, since, share)| {
        let name = wide(150.0, super::cards::thing_link(c, Thing::Town(*t)));
        match since {
            Some(year) => row(8.0, vec![name, fill(gauge(*share, inks::part(3), 7.0)), right(44.0, small(whole(c, *share))), right(70.0, faint(c.say(&Said::new("uptake.since").with(Arg::Year(*year)))))]),
            None => row(8.0, vec![name, spring(), faint(c.w("uptake.unknown"))]),
        }
    });
    fold(&format!("uptake {}", id.0), term(c.w("uptake.by_town"), TextLook::Heading, tip("uptake.by_town")), true, column(3.0, rows.collect()))
}
