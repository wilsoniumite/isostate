//! What else in the record had changed when a line turned.
//!
//! Each question below compares the years before a turn with the years after it: what the
//! town sold, to whom, what carriage cost, whether its buyers began to make their own. An
//! answer counts only if it is large and pushes the same way as the turn did. The strongest
//! few are told, in the words of what changed and never as a proof. If none is strong
//! enough the list is empty, and the story says that it does not know.

use crate::turns::{Bend, Step};
use crate::{ALL, At, Figure, MeasureId, Page, Record, Sight, ask};
use base::*;
use board::{Happening, Thing, What};
use facts::Ware;
use std::collections::BTreeMap;

/// Years looked at on either side of a turn, and how many pages of them are read.
const YEARS: i32 = 8;
const PAGES: usize = 4;
/// As many reasons as a reader keeps in mind.
const TOLD: usize = 4;
/// How strong a change has to be to be told, 1 being as large as the thing itself.
const STRONG: f32 = 0.12;

/// The years, or the months, before and after a turn.
struct Span<'a> { r: &'a Record, before: Vec<&'a Page>, after: Vec<&'a Page>, day: Day, year: i32, up: bool, by: Step }

impl<'a> Span<'a> {
    fn of(r: &'a Record, b: &Bend) -> Span<'a> {
        // The first years of a game are read by their months.
        let list = if b.by == Step::Year { &r.years } else { &r.months };
        let pick = |from: Day, to: Day| {
            let all: Vec<&Page> = list.iter().filter(|p| (from..=to).contains(&p.day)).collect();
            let step = all.len().div_ceil(PAGES).max(1);
            all.into_iter().step_by(step).collect::<Vec<&Page>>()
        };
        // Never beyond the turns on either side: what happened there belongs to them.
        let far = YEARS * b.by.days();
        let before = pick(b.since.max(b.day - far), b.day - 1);
        let mut after = pick(b.day + 1, b.until.min(b.day + far));
        if after.is_empty() { after.extend(r.months.last()); }
        Span { r, before, after, day: b.day, year: b.day.year(), up: b.up, by: b.by }
    }
    fn mean(&self, pages: &[&Page], f: Figure) -> Option<f32> {
        let known: Vec<f32> = pages.iter().map(|p| ask::on_page(self.r, f, p)).filter(|v| !v.is_nan()).collect();
        (!known.is_empty()).then(|| known.iter().sum::<f32>() / known.len() as f32)
    }
    /// A figure before and after.
    fn pair(&self, key: &str, at: At) -> Option<(f32, f32)> {
        let f = Figure::of(key, at)?;
        self.mean(&self.before, f).zip(self.mean(&self.after, f))
    }
    /// A measure everywhere, before and after: the mean of the pages, with nought where a
    /// page has nothing.
    fn everywhere(&self, key: &str, of: At, counts: impl Fn(&At) -> bool) -> BTreeMap<At, (f32, f32)> {
        let mut out: BTreeMap<At, (f32, f32)> = BTreeMap::new();
        let Some(id) = MeasureId::of(key) else { return out };
        for (after, pages) in [(false, &self.before), (true, &self.after)] {
            let share = 1.0 / pages.len().max(1) as f32;
            for page in pages {
                for (at, v) in ask::every(self.r, page, id, of).into_iter().filter(|f| counts(&f.0)) {
                    let to = out.entry(at).or_default();
                    if after { to.1 += v * share } else { to.0 += v * share }
                }
            }
        }
        out
    }
    /// Happenings about a thing round the turn. What caused it may have come some years
    /// before.
    fn told(&self, thing: Thing, kinds: &[What]) -> Vec<&'a Happening> {
        let (from, to) = match self.by {
            Step::Year => (Day::of(self.year - 5, Month(0), 1), Day::of(self.year + 2, Month(11), 31)),
            Step::Month => (self.day - calendar::DAYS_IN_YEAR, self.day + calendar::DAYS_IN_YEAR / 4),
        };
        self.r.told.about(thing).into_iter().filter(|h| kinds.contains(&h.what) && (from..=to).contains(&h.day)).collect()
    }
    /// How much larger or smaller by ratio, above nought where it pushes the way the line
    /// went. `good` says whether more of it is better.
    fn push(&self, (before, after): (f32, f32), good: bool) -> f32 {
        if before <= 0.0 || after <= 0.0 { return 0.0; }
        let by = maths::ln((after / before) as f64) as f32;
        if self.up == good { by } else { -by }
    }
}

/// Reasons with their strength, the strongest first once they are told.
#[derive(Default)]
struct Reasons(Vec<(f32, Said)>);

impl Reasons {
    fn add(&mut self, strength: f32, said: Said) { if strength >= STRONG { self.0.push((strength, said)); } }
    fn told(mut self) -> Vec<Said> {
        self.0.sort_by(|a, b| b.0.total_cmp(&a.0));
        self.0.truncate(TOLD);
        self.0.into_iter().map(|r| r.1).collect()
    }
}

fn number(v: f32, unit: Unit) -> Arg { Arg::Number(v as f64, unit) }
fn price(v: f32) -> Arg { Arg::Price(Price::from_f64(v as f64)) }
fn amount(good: GoodId, v: f32) -> Arg { Arg::Amount(good, Amount::from_f64(v as f64)) }

// ---------------------------------------------------------------- a town

pub(crate) fn town(r: &Record, s: &Sight, t: TownId, bend: &Bend) -> Vec<Said> {
    let span = Span::of(r, bend);
    if span.before.is_empty() || span.after.is_empty() { return Vec::new(); }
    let mut out = Reasons::default();
    let at = At::Town(t);

    trade(&span, s, t, &mut out);

    if let Some((a, b)) = span.pair("carriage", at) {
        // Cheap carriage takes a town's goods further. It also brings in other towns' goods,
        // but that is told by the buyers who turn away.
        let word = if b < a { "story.why.carriage_cheaper" } else { "story.why.carriage_dearer" };
        out.add(span.push((a, b), false), Said::new(word).with(number(a, Unit::PoundsATonneKm)).with(number(b, Unit::PoundsATonneKm)));
    }
    let ways: &[What] = if span.up { &[What::WayOpened, What::WayBettered] } else { &[What::WayClosed] };
    if let Some(h) = largest(span.told(Thing::Town(t), ways)) {
        if let Some(kind) = h.said.args.iter().find(|a| matches!(a, Arg::WayKind(_))) {
            let word = if span.up { "story.why.way_opened" } else { "story.why.way_closed" };
            out.add(0.35 + 0.1 * h.weight.min(4.0), Said::new(word).with(kind.clone()).with(Arg::Year(h.day.year())));
        }
    }

    // Works and pits, beside how many people the town has.
    let people = span.pair("all_people", at).map_or(1.0, |p| p.0.max(p.1)).max(1.0);
    let works: &[What] = if span.up { &[What::WorksOpened, What::MineSunk, What::WorksGrew] } else { &[What::WorksClosed, What::MineSpent, What::FirmFailed] };
    // Of what failed only works say how many hands they had: a bank tells of its debtors by the coin.
    let of_works = |h: &&Happening| h.what != What::FirmFailed || h.said.word.0.starts_with("works.");
    if let Some(h) = largest(span.told(Thing::Town(t), works).into_iter().filter(of_works).collect()) {
        // `works` tells the size as the root of its hands in twenties. Each feeds a family.
        let feeds = h.weight * h.weight * 20.0 * 3.0;
        out.add((feeds / people * 3.0).min(0.9), h.said.clone());
    }
    if !span.up {
        for what in [What::Hunger, What::Sickness] {
            let Some(h) = largest(span.told(Thing::Town(t), &[what])) else { continue };
            out.add((h.weight * 500.0 / people).min(0.9), Said::new("story.why.told_then").with(Arg::Year(h.day.year())).with(Arg::Phrase(Word::new(if what == What::Hunger { "story.word.hunger" } else { "story.word.fever" }))));
        }
    }

    if let Some((a, b)) = span.pair("market_area", at) {
        let word = if b > a { "story.why.land_won" } else { "story.why.land_lost" };
        out.add(span.push((a, b), true), Said::new(word).with(number(a, Unit::SquareKm)).with(number(b, Unit::SquareKm)));
    }
    if let (Some(here), Some(all)) = (span.pair("real_wage", at), span.pair("real_wage", At::Region)) {
        if all.0 > 0.0 && all.1 > 0.0 {
            let beside = (here.0 / all.0, here.1 / all.1);
            let word = if beside.1 > beside.0 { "story.why.wage_better" } else { "story.why.wage_worse" };
            out.add(span.push(beside, true) * 0.8, Said::new(word).with(number(beside.0, Unit::Share)).with(number(beside.1, Unit::Share)));
        }
    }
    moves(&span, t, people, &mut out);
    out.told()
}

/// What the town sold and to whom, and what its buyers did instead.
fn trade(span: &Span, s: &Sight, t: TownId, out: &mut Reasons) {
    let went = span.everywhere("went", At::Town(t), |_| true);
    let prices = span.everywhere("price", At::Town(t), |_| true);
    let sign = if span.up { 1.0 } else { -1.0 };
    let mut all = (0.0f32, 0.0f32);
    let mut most: Option<(f32, WareId, GoodId, (f32, f32))> = None;
    for (at, sent) in &went {
        let At::TownWare(_, ware) = *at else { continue };
        let Some(Ware::Good(good)) = s.facts.wares.get(ware) else { continue };
        // At one price before and after, or a good that got dear would look like more of it.
        let p = prices.get(at).map_or(0.0, |p| if p.0 > 0.0 && p.1 > 0.0 { (p.0 + p.1) / 2.0 } else { p.0.max(p.1) });
        all = (all.0 + sent.0 * p, all.1 + sent.1 * p);
        let by = (sent.1 - sent.0) * p * sign;
        if by > 0.0 && most.is_none_or(|m| by > m.0) { most = Some((by, ware, *good, *sent)); }
    }
    let Some((by, ware, good, sent)) = most else { return };
    let strength = by / all.0.max(all.1).max(1e-6);
    if strength < STRONG { return; }
    let word = match (span.up, sent.0 > 0.02 * sent.1, sent.1 > 0.02 * sent.0) {
        (true, false, _) => "story.why.begins_to_sell",
        (true, true, _) => "story.why.sells_more",
        (false, _, false) => "story.why.sells_no_more",
        (false, _, true) => "story.why.sells_less",
    };
    // The trade of a place comes first in its story if it moved at all (Stella's own story
    // of Garing, 6 Dec 2026, is about nothing else).
    out.add(strength + 0.5, Said::new(word).with(Arg::Good(good)).with(amount(good, sent.0)).with(amount(good, sent.1)));

    // Its buyers.
    let flows = span.everywhere("sent", At::Ware(ware), |_| true);
    let changed = flows
        .iter()
        .filter_map(|(at, v)| match at {
            At::Between(from, to, _) if *from == t => Some((*to, *v, (v.1 - v.0) * sign)),
            _ => None,
        })
        .filter(|b| b.2 > 0.0)
        .max_by(|a, b| a.2.total_cmp(&b.2));
    let Some((buyer, bought, by)) = changed else { return };
    let share = by / (sent.1 - sent.0).abs().max(1e-6);
    if share < 0.15 { return; }
    let strength = strength * share.min(1.0) + 0.45;
    let name = |word: &'static str| Said::new(word).with(Arg::Town(buyer)).with(Arg::Good(good));
    if span.up {
        out.add(strength, name("story.why.buyer_more").with(amount(good, bought.0)).with(amount(good, bought.1)));
        return;
    }
    // Do they grow their own now?
    let theirs = At::TownWare(buyer, ware);
    if let Some((a, b)) = span.pair("made", theirs).filter(|m| m.1 - m.0 >= 0.4 * by) {
        let half = (a + b) / 2.0;
        let since = Figure::of("made", theirs)
            .and_then(|f| ask::yearly(span.r, f).into_iter().find(|y| y.0 >= span.year - YEARS && y.1.is_some_and(|v| v >= half)))
            .map_or(span.year, |y| y.0);
        out.add(strength, name("story.why.buyer_makes_own").with(amount(good, a)).with(amount(good, b)).with(Arg::Year(since)));
        return;
    }
    // Or buy from somebody else?
    let other = flows
        .iter()
        .filter_map(|(at, v)| match at {
            At::Between(from, to, _) if *to == buyer && *from != t => Some((*from, v.1 - v.0)),
            _ => None,
        })
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .filter(|o| o.1 >= 0.4 * by);
    match other {
        Some((other, _)) => out.add(strength, name("story.why.buyer_turns").with(Arg::Town(other))),
        None => out.add(strength, name("story.why.buyer_less").with(amount(good, bought.0)).with(amount(good, bought.1))),
    }
}

/// Whether the turn came by moving or by births and deaths. That is how and not why, so it
/// stands last.
fn moves(span: &Span, t: TownId, people: f32, out: &mut Reasons) {
    let at = At::Town(t);
    let sum = |keys: [(&str, f32); 3]| {
        keys.into_iter().try_fold((0.0, 0.0), |sum, (key, sign)| {
            let (a, b) = if key.is_empty() { (0.0, 0.0) } else { span.pair(key, at)? };
            Some((sum.0 + a * sign, sum.1 + b * sign))
        })
    };
    let (Some(moved), Some(born)) = (sum([("arrivals", 1.0), ("settlers", 1.0), ("departures", -1.0)]), sum([("births", 1.0), ("deaths", -1.0), ("", 0.0)])) else { return };
    let sign = if span.up { 1.0 } else { -1.0 };
    let (by_moving, by_birth) = ((moved.1 - moved.0) * sign, (born.1 - born.0) * sign);
    // Fewer than one in two hundred a year is not what turned it.
    if by_moving < people * 0.005 || by_moving < by_birth { return; }
    let both = |word: &'static str| Said::new(word).with(number(moved.0.abs(), Unit::Count)).with(number(moved.1.abs(), Unit::Count));
    // A town that falls more slowly than before still loses people, and one that grows more slowly still gains them.
    let said = if span.up {
        both(if moved.0 >= 0.0 { "story.why.people_came" } else if moved.1 > 0.0 { "story.why.people_turned" } else { "story.why.fewer_left" })
    } else {
        let to = span
            .everywhere("moved", At::Town(t), |at| matches!(at, At::Between(from, _, ALL) if *from == t))
            .into_iter()
            .max_by(|a, b| a.1.1.total_cmp(&b.1.1));
        match to {
            Some((At::Between(_, to, _), n)) if n.1 >= 1.0 => Said::new("story.why.people_left_for").with(Arg::Town(to)).with(number(n.1, Unit::Count)),
            _ if moved.1 >= 0.0 => both("story.why.fewer_came"),
            _ => Said::new("story.why.people_left").with(number(-moved.1, Unit::Count)),
        }
    };
    out.add(STRONG, said);
}

fn largest(told: Vec<&Happening>) -> Option<&Happening> { told.into_iter().max_by(|a, b| a.weight.total_cmp(&b.weight).then(b.day.cmp(&a.day))) }

// ---------------------------------------------------------------- a good

pub(crate) fn good(r: &Record, s: &Sight, good: GoodId, bend: &Bend) -> Vec<Said> {
    let span = Span::of(r, bend);
    if span.before.is_empty() || span.after.is_empty() { return Vec::new(); }
    let mut out = Reasons::default();
    let ware = s.facts.find.good_ware[good];
    let at = At::Ware(ware);
    if let Some((a, b)) = span.pair("price", at) {
        // More was made and it cost less: it had become easier to make. More was made though
        // it cost more: more people wanted it. Both are told; the reader sees which it was.
        let by = if a > 0.0 && b > 0.0 { maths::ln((b / a) as f64).abs() as f32 } else { 0.0 };
        let word = if b < a { "story.why.good_cheaper" } else { "story.why.good_dearer" };
        out.add(by, Said::new(word).with(Arg::Good(good)).with(price(a)).with(price(b)));
        let part = crate::marks::PARTS.iter().filter_map(|key| span.pair(key, at).map(|p| (*key, p))).max_by(|x, y| (x.1.1 - x.1.0).abs().total_cmp(&(y.1.1 - y.1.0).abs()));
        if let Some((key, (from, to))) = part {
            let share = (to - from) / (b - a);
            if share > 0.3 { out.add(by * share.min(1.0), Said::new(Word::from(format!("record.why.{key}"))).with(Arg::Good(good)).with(price(from)).with(price(to))); }
        }
    }
    // A way of making it that nobody here had before.
    let opens = |idea: IdeaId| {
        s.facts.ideas.get(idea).is_some_and(|i| i.opens_recipes.iter().any(|x| s.facts.recipes.get(*x).is_some_and(|x| x.makes.first().is_some_and(|m| m.0 == good))))
    };
    let idea = s
        .facts
        .ideas
        .ids()
        .filter(|i| opens(*i))
        .flat_map(|i| r.told.about(Thing::Idea(i)).into_iter().filter(|h| h.what == What::IdeaFirst).map(move |h| (h.day.year(), i)))
        // It takes some years until a new way is in many works.
        .filter(|(y, _)| (span.year - 20..=span.year + 1).contains(y))
        .max();
    if let Some((year, idea)) = idea.filter(|_| span.up) { out.add(0.6, Said::new("story.why.idea").with(Arg::Idea(idea)).with(Arg::Year(year))); }
    // Who bought more of it, or less.
    let buyers = [
        ("bought_by_people", "story.why.bought_by_people"),
        ("bought_by_works", "story.why.bought_by_works"),
        ("bought_by_builders", "story.why.bought_by_builders"),
        ("bought_by_public", "story.why.bought_by_public"),
    ];
    let pairs: Vec<(&str, (f32, f32))> = buyers.iter().filter_map(|(key, word)| span.pair(key, at).map(|p| (*word, p))).collect();
    let all: f32 = pairs.iter().map(|p| p.1.0.max(p.1.1)).sum::<f32>().max(1e-6);
    let sign = if span.up { 1.0 } else { -1.0 };
    if let Some((word, (a, b))) = pairs.into_iter().max_by(|x, y| ((x.1.1 - x.1.0) * sign).total_cmp(&((y.1.1 - y.1.0) * sign))) {
        out.add((b - a) * sign / all, Said::new(Word::from(word.to_string())).with(Arg::Good(good)).with(number(a, Unit::PoundsAYear)).with(number(b, Unit::PoundsAYear)));
    }
    // Did another town become the largest maker?
    let made = span.everywhere("made", at, |_| true);
    let first = |of: fn(&(f32, f32)) -> f32| made.iter().filter(|m| of(m.1) > 0.0).max_by(|a, b| of(a.1).total_cmp(&of(b.1))).map(|m| *m.0);
    if let (Some(At::TownWare(was, _)), Some(At::TownWare(is, _))) = (first(|m| m.0), first(|m| m.1)) {
        if was != is { out.add(0.2, Said::new("story.why.maker_moves").with(Arg::Town(was)).with(Arg::Town(is))); }
    }
    out.told()
}

// ---------------------------------------------------------------- the region

pub(crate) fn region(r: &Record, bend: &Bend) -> Vec<Said> {
    let span = Span::of(r, bend);
    if span.before.is_empty() || span.after.is_empty() { return Vec::new(); }
    let mut out = Reasons::default();
    let at = At::Region;
    let people = span.pair("all_people", at).filter(|p| p.0 > 0.0 && p.1 > 0.0);
    if let Some(people) = people {
        // By the year and head. A change of one in a hundred a year doubles a people in
        // seventy years, so it counts for much.
        let sign = if span.up { 1.0 } else { -1.0 };
        for (key, word, good) in [("births", "story.why.births", 1.0), ("deaths", "story.why.deaths", -1.0), ("settlers", "story.why.settlers", 1.0)] {
            let Some((a, b)) = span.pair(key, at) else { continue };
            let (a, b) = (a / people.0, b / people.1);
            out.add((b - a) * good * sign * 60.0, Said::new(word).with(number(a, Unit::ShareAYear)).with(number(b, Unit::ShareAYear)));
        }
        // What births and deaths came of: who died of want and of fevers, and who had a home and children
        // in it, whether they planned them or not.
        for (key, word) in [("died_hungry", "story.why.died_hungry"), ("died_of_fever", "story.why.died_of_fever")] {
            let Some((a, b)) = span.pair(key, at) else { continue };
            let (a, b) = (a / people.0, b / people.1);
            out.add((a - b) * sign * 60.0, Said::new(word).with(number(a, Unit::ShareAYear)).with(number(b, Unit::ShareAYear)));
        }
        for (key, word, more) in [("couples", "story.why.couples", 1.0), ("families_planned", "story.why.planned", -1.0)] {
            let Some((a, b)) = span.pair(key, at) else { continue };
            out.add((b - a) * more * sign * 2.0, Said::new(word).with(number(a, Unit::Share)).with(number(b, Unit::Share)));
        }
        if let Some((a, b)) = span.pair("hungry", at) {
            let (a, b) = (a / people.0, b / people.1);
            out.add((a - b) * sign * 5.0, Said::new("story.why.hungry").with(number(a, Unit::Share)).with(number(b, Unit::Share)));
        }
    }
    for (key, word, unit) in [("real_wage", "story.why.region_wage", Unit::Ratio), ("harvest", "story.why.harvests", Unit::Share), ("lives_to", "story.why.lives_to", Unit::Years)] {
        if let Some((a, b)) = span.pair(key, at) { out.add(span.push((a, b), true), Said::new(word).with(number(a, unit)).with(number(b, unit))); }
    }
    out.told()
}
