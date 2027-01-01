//! Which laws hold, and who pays? Each law as a question with its answers, since when and
//! what brought it; who would gain and who would lose by every answer, reckoned for last
//! year; taxes in and spending out.

use super::money::why;
use super::timeline::{Wanted, graph};
use super::{Ctx, cards, pictured};
use crate::act::Act;
use crate::figures;
use crate::inks;
use crate::naming::{LIVINGS, lives_on};
use crate::parts::*;
use base::*;
use board::{EditWhat, LawLine, Thing, What};
use record::At;
use ui::{El, TextLook};

/// How many people live in each way.
fn heads(c: &Ctx) -> [f64; LIVINGS.len()] {
    let mut out = [0.0; LIVINGS.len()];
    for g in c.board().groups.rows().iter().filter(|g| g.gone.is_none()) { out[g.lives_on as usize] += f64::from(g.women + g.men + g.children); }
    out
}

/// The shares of all people who would have gained, and lost, by an answer last year. A penny
/// moves nobody.
fn sides(would: &[ByYear<f32>; LIVINGS.len()], heads: &[f64; LIVINGS.len()]) -> [f64; 2] {
    const A_PENNY: f32 = 1.0 / 240.0;
    let all: f64 = heads.iter().sum::<f64>().max(1.0);
    let sum = |sign: f32| would.iter().zip(heads).filter(|(w, _)| w.0 * sign > A_PENNY).map(|(_, h)| h).sum::<f64>() / all;
    [sum(1.0), sum(-1.0)]
}

pub(crate) fn page(c: &Ctx) -> El<Act> {
    let tab = c.st.put("government.tab");
    let tabs = [("", "government.tab.laws"), ("coin", "government.tab.coin"), ("towns", "government.tab.towns")];
    let content = match tab {
        "coin" => coin(c),
        "towns" => councils(c),
        _ => laws(c),
    };
    let t = &c.board().treasury;
    let seat = match t.seat {
        Some(s) => row(6.0, vec![term(c.w("government.seat"), TextLook::Small, tip("government.seat")), cards::thing_link(c, Thing::Town(s))]),
        None => small(c.w("government.none")),
    };
    column(8.0, vec![
        row(8.0, vec![fill(heading(c.w("page.government"))), seat]),
        choices("government.tabs", tabs.iter().map(|t| (c.w(t.1), Act::Put("government.tab".to_string(), t.0.to_string()), t.0 == tab)).collect()),
        fill(scroll("government", content)),
    ])
}

// ---------------------------------------------------------------- laws

fn answer_word(c: &Ctx, law: LawId, answer: usize) -> Word {
    let l = &c.facts().laws[law];
    Word::from(l.answers.get(answer).map_or_else(|| "name.unknown".to_string(), |a| format!("law.{}.{}", l.name, a.name)))
}

/// Among how many people a law is kept, if that is not everybody.
fn upheld(c: &Ctx, line: &board::LawLine) -> Option<El<Act>> {
    let word = || if line.kept > 0.005 { c.say(&Said::new("law.kept").with(Arg::Number(f64::from(line.kept), Unit::Share))) } else { c.w("law.nobody") };
    (line.kept < 0.995).then(|| spoken(word(), TextLook::Bad, tip("law.kept")))
}

/// What a law is about: what comes in, what goes out, or what people may do.
#[derive(Clone, Copy, PartialEq)]
enum About { MoneyIn, MoneyOut, Rules }

fn about(l: &facts::Law) -> About {
    const TAX: &str = "law.tax.";
    const PAID: [&str; 9] = ["law.left_over", "law.rent_to_all", "law.relief.to", "law.relief", "law.pension", "law.care_paid", "law.school_paid", "law.university_paid", "law.roads"];
    let sets = |is: &dyn Fn(&str) -> bool| l.answers.iter().flat_map(|a| &a.effects).any(|e| is(&e.what));
    if sets(&|w| w.starts_with(TAX)) { About::MoneyIn } else if sets(&|w| PAID.contains(&w)) { About::MoneyOut } else { About::Rules }
}

fn laws(c: &Ctx) -> El<Act> {
    let heads = heads(c);
    let mut out = vec![balance(c), forced(c)];
    for (group, word) in [(About::MoneyIn, "laws.money_in"), (About::MoneyOut, "laws.money_out"), (About::Rules, "laws.rules")] {
        out.push(term(c.w(word), TextLook::Heading, tip(word)));
        out.extend(c.facts().laws.iter().filter(|(_, l)| about(l) == group).map(|(id, l)| if group != About::Rules { by_buttons(c, id, l, &heads) } else { question(c, id, l, &heads) }));
    }
    column(6.0, out)
}

/// What the government takes in and pays out in a year, and what is left of it.
fn balance(c: &Ctx) -> El<Act> {
    let t = &c.board().treasury;
    if t.seat.is_none() { return El::Nothing; }
    let [took, spent] = [&t.took, &t.spent].map(|list| record::earned_and_moved(t, c.facts(), list)[0].iter().map(|x| x.1.to_f64()).sum::<ByMonth<f64>>());
    // What is given to everybody is what was over, and never empties the chest.
    let given = t.spent.iter().filter(|x| why(&x.0) == "dividend").map(|x| x.1.to_f64()).sum::<ByMonth<f64>>();
    let one = |word: &'static str, much: ByMonth<f64>, look: TextLook| column(0.0, vec![term(c.w(word), TextLook::Faint, tip(word)), El::Text { text: c.num(much, Unit::Pounds), look }]);
    let left = took - spent;
    let sums = row(8.0, vec![fill(one("government.took", took, TextLook::Body)), fill(one("government.spent", spent, TextLook::Body)), fill(one("laws.left", left, if left < ByMonth::NONE { TextLook::Bad } else { TextLook::Good }))]);
    // These are the figures of a year. That from today on nothing will come in they say only when it is too late.
    let laid: f64 = ["law.tax.pay", "law.tax.rent", "law.tax.sales", "law.tax.works"].iter().filter_map(|w| c.board().effects.to(None, w, None)).sum();
    if laid <= 0.0 { return column(3.0, vec![sums, spoken(c.say(&Said::new("laws.nothing_taxed").with(Arg::Coin(t.coin))), TextLook::Bad, tip("laws.nothing_taxed"))]); }
    // Whoever spends more than he takes in is told how long that can go on.
    const FAR_OFF: f64 = 3.0;
    let runs_down = spent - given - took;
    let lasts = t.coin.to_f64() / runs_down.a_year().0.max(1e-9);
    if runs_down <= ByMonth::NONE || lasts > FAR_OFF { return sums; }
    column(3.0, vec![sums, spoken(c.say(&Said::new("laws.lasts").with(Arg::Number((lasts * 12.0).round(), Unit::Count))), TextLook::Bad, tip("laws.lasts"))])
}

/// A law that moves money, with its answers as buttons. For one of the four taxes these are its part in the mix.
fn by_buttons(c: &Ctx, id: LawId, l: &facts::Law, heads: &[f64; LIVINGS.len()]) -> El<Act> {
    let line = c.board().laws.get(id).cloned().unwrap_or_default();
    let now = line.answer as usize;
    let mut order: Vec<usize> = (0..l.answers.len()).collect();
    let part = |n: usize| l.answers.get(n).and_then(|a| a.effects.first()?.to).unwrap_or(0.0);
    let is_mix = about(l) == About::MoneyIn && l.answers.iter().all(|a| a.effects.len() == 1);
    // From the least to the most, whichever of them history began with.
    if is_mix { order.sort_by(|a, b| part(*a).total_cmp(&part(*b))); }
    const A_THOUSANDTH: f64 = 0.001;
    let name = format!("law {}", l.name);
    // Each button says what it would come to: a tax what it would take of a pound, all others what would change hands in a year, if that is not the same for all.
    let moves = |n: usize| line.moves.get(n).copied().unwrap_or_default();
    let differ = (0..l.answers.len()).any(|n| (moves(n) - moves(0)).0.abs() >= 1.0);
    let comes_to = |n: usize| if is_mix {
        c.board().effects.to(None, &board::would_take(&l.name, &l.answers[n].name), None).filter(|x| *x > 0.0).map(|x| if x < A_THOUSANDTH { c.w("laws.under") } else { c.num(x, Unit::Share) })
    } else {
        Some(moves(n)).filter(|x| differ && x.0 >= 1.0).map(|x| c.num(x, Unit::Pounds))
    };
    let label = |n: usize| { let word = c.w(&answer_word(c, id, n).0); comes_to(n).map_or(word.clone(), |x| format!("{word} · {x}")) };
    column(3.0, vec![
        row(8.0, vec![
            pictured::of(c, Thing::Law(id)).map_or(El::Nothing, |icon| pictured::plain(icon, 20.0)),
            fill(term(c.w(&format!("law.{}", l.name)), TextLook::Body, tip(format!("law.{}", l.name)).web(&l.wikipedia))),
            upheld(c, &line).unwrap_or(El::Nothing),
            wanted(c, id, &line, heads),
        ]),
        choices(&format!("{name} answers"), order.into_iter().map(|n| (label(n), Act::Edit(EditWhat::Law { law: id, answer: n as u8 }), n == now)).collect()),
        fold(&name, faint(c.w("laws.who_gains")), false, answers(c, id, &line, heads)),
    ])
}

/// The answer that most would gain by, if it is not the one in force.
fn wanted(c: &Ctx, id: LawId, line: &LawLine, heads: &[f64; LIVINGS.len()]) -> El<Act> {
    let best = line.would.iter().enumerate().filter(|(n, _)| *n != line.answer as usize).map(|(n, w)| (sides(w, heads), n)).max_by(|a, b| (a.0[0] - a.0[1]).total_cmp(&(b.0[0] - b.0[1])));
    best.filter(|b| b.0[0] > b.0[1]).map_or(El::Nothing, |(s, n)| term(c.say(&Said::new("law.wanted").with(Arg::Number(s[0], Unit::Share))), TextLook::Faint, tip("law.wanted").title(Arg::Phrase(answer_word(c, id, n))).number(s[0], Unit::Share)))
}

fn question(c: &Ctx, id: LawId, l: &facts::Law, heads: &[f64; LIVINGS.len()]) -> El<Act> {
    let line = c.board().laws.get(id).cloned().unwrap_or_default();
    let now = answer_word(c, id, line.answer as usize);
    let head = column(1.0, vec![
        row(8.0, vec![
            pictured::of(c, Thing::Law(id)).map_or(El::Nothing, |icon| pictured::plain(icon, 20.0)),
            fill(term(c.w(&format!("law.{}", l.name)), TextLook::Body, tip(format!("law.{}", l.name)).web(&l.wikipedia))),
            faint(if line.since > Day::FIRST { line.since.year().to_string() } else { String::new() }),
        ]),
        row(8.0, vec![
            El::Text { text: c.w(&now.0), look: if line.kept > 0.005 { TextLook::Good } else { TextLook::Faint } },
            upheld(c, &line).unwrap_or(El::Nothing),
            spring(),
            wanted(c, id, &line, heads),
        ]),
    ]);
    fold(&format!("law {}", l.name), head, false, answers(c, id, &line, heads))
}

/// Whether laws go as far as somebody upholds them, or hold in any case.
fn forced(c: &Ctx) -> El<Act> {
    const KEY: &str = "state::given::LAWS_FORCED";
    let on = super::rules::given(c, KEY).is_some_and(|x| x > 0.5);
    let set = |value: f64| Act::Edit(EditWhat::Given { key: KEY.to_string(), value });
    row(8.0, vec![
        term(c.w("law.forced"), TextLook::Small, tip("law.forced")),
        spring(),
        choices("law.forced", vec![(c.w("law.forced.no"), set(0.0), !on), (c.w("law.forced.yes"), set(1.0), on)]),
    ])
}

/// Every answer: who is for it and who against, and what it would have cost or given each
/// way of living last year, a head.
fn answers(c: &Ctx, id: LawId, line: &LawLine, heads: &[f64; LIVINGS.len()]) -> El<Act> {
    let l = &c.facts().laws[id];
    let mut out = Vec::new();
    let most = line.would.iter().flatten().map(|x| x.0.abs()).fold(1e-6, f32::max);
    for (n, a) in l.answers.iter().enumerate() {
        let on = n == line.answer as usize;
        let word = answer_word(c, id, n);
        let mut about = tip(word.clone());
        if let Some(y) = a.year { about = about.part("law.year", f64::from(y), Unit::Year); }
        let mut kids = vec![row(8.0, vec![
            fill(term(c.w(&word.0), if on { TextLook::Good } else { TextLook::Body }, about)),
            if on { small(c.w(if line.by_hand { "law.by_hand" } else { "law.in_force" })) } else { tipped(c.w("law.set"), Act::Edit(EditWhat::Law { law: id, answer: n as u8 }), tip("law.set")) },
        ])];
        if let Some(w) = line.would.get(n).filter(|w| w.iter().any(|x| x.0.abs() > 0.004)) {
            let [gain, lose] = sides(w, heads);
            // Who gains from the left, who loses from the right, and in between those to
            // whom it is the same.
            kids.push(El::Bar { parts: vec![(gain as f32, inks::rises(), Some(tip("law.gain").number(gain, Unit::Share))), ((1.0 - gain - lose).max(0.0) as f32, inks::pale(), Some(tip("law.same"))), (lose as f32, inks::falls(), Some(tip("law.lose").number(lose, Unit::Share)))], high: 9.0 });
            if let Some(m) = line.moves.get(n).map(|m| m.to_f64().0).filter(|m| *m >= 1.0) { kids.push(faint(c.say(&Said::new("law.moves").with(Arg::Coin(Coin::from_f64(m)))))); }
            for (l, x) in LIVINGS.iter().zip(w.map(|x| x.0)) {
                let look = if x.abs() < 0.004 { TextLook::Faint } else if x > 0.0 { TextLook::Good } else { TextLook::Bad };
                let half = |s: f32| El::Bar { parts: if s >= 0.0 { vec![(0.5, inks::NONE, None), (s * 0.5, inks::rises(), None), (0.5 - s * 0.5, inks::NONE, None)] } else { vec![(0.5 + s * 0.5, inks::NONE, None), (-s * 0.5, inks::falls(), None), (0.5, inks::NONE, None)] }, high: 6.0 };
                kids.push(row(8.0, vec![
                    wide(130.0, term(c.w(lives_on(*l)), TextLook::Small, tip(lives_on(*l)))),
                    fill(half((x / most).clamp(-1.0, 1.0))),
                    wide(84.0, row(0.0, vec![spring(), El::Text { text: c.st.words.change(f64::from(x), Unit::Pounds), look }])),
                ]));
            }
        } else if let Some(m) = line.moves.get(n).map(|m| m.to_f64().0).filter(|m| *m >= 1.0) {
            kids.push(spoken(c.say(&Said::new("law.within").with(Arg::Coin(Coin::from_f64(m)))), TextLook::Faint, tip("law.within")));
        } else if !on {
            kids.push(faint(c.w("law.no_sum")));
        }
        out.push(column(3.0, kids));
    }
    // A law goes as far as somebody is paid to uphold it.
    if let Some(el) = upheld(c, line) {
        out.push(el);
        if !line.loose.is_empty() && line.kept > 0.005 {
            out.push(faint(c.w("law.loose")));
            out.extend(line.loose.iter().filter(|t| c.board().towns.get(**t).is_some_and(|t| t.gone.is_none())).take(12).map(|t| cards::thing_link(c, Thing::Town(*t))));
        }
    }
    // What brought it, as the news told it.
    let so_far = c.so_far();
    let brought: Vec<&board::Happening> = so_far.about(Thing::Law(id)).into_iter().filter(|h| h.what == What::LawChanged).rev().take(4).collect();
    if !brought.is_empty() {
        out.push(faint(c.w("law.how")));
        for h in brought {
            let why = h.because.as_ref().map_or_else(String::new, |b| format!(" · {}", c.say(b)));
            out.push(row(8.0, vec![El::Link { text: h.day.year().to_string(), kind: ui::LinkKind::Term, act: Act::ChooseDay(Some(h.day)), tip: Some(tip("card.to_year")) }, fill(small(format!("{}{why}", c.say(&h.said))))]));
        }
    }
    column(10.0, out)
}

/// The card of a law: its question, its answers with their sides, and what the state says.
pub(crate) fn law(c: &Ctx, id: LawId) -> El<Act> {
    let Some(l) = c.facts().laws.get(id) else { return El::Nothing };
    let line = c.board().laws.get(id).cloned().unwrap_or_default();
    let key = format!("tip.law.{}", l.name);
    let mut out = vec![cards::head(c, Thing::Law(id), Vec::new())];
    if c.st.words.has(&key) { out.push(body(c.w(&key))); }
    if l.answers.iter().any(|a| a.effects.iter().any(|e| e.what == "law.relief.to")) { out.push(the_poor(c)); }
    out.push(answers(c, id, &line, &heads(c)));
    out.push(cards::story(c, Thing::Law(id), 8));
    column(8.0, out)
}

/// Who lacks bread in all towns this week, how many of them are fed, and what that costs a head.
fn the_poor(c: &Ctx) -> El<Act> {
    let b = c.board();
    let people: f64 = b.towns_alive().map(|(_, t)| t.everybody() as f64).sum();
    let sum = b.councils.rows().iter().fold([0.0f64; 2], |s, x| [s[0] + f64::from(x.poor.lacks), s[1] + f64::from(x.poor.fed)]);
    let gives = b.councils.rows().iter().map(|x| x.poor.gives.to_f64()).sum::<ByWeek<f64>>();
    let line = |word: &'static str, much: String| pair(term(c.w(word), TextLook::Body, tip(word)), El::Text { text: much, look: TextLook::Number });
    column(3.0, vec![
        line("state.law.poor.lacks", c.num(sum[0], Unit::Count)),
        line("state.law.poor.fed", c.num(sum[1], Unit::Count)),
        line("state.law.poor.gives", c.num(gives / people.max(1.0), Unit::Pounds)),
    ])
}

// ---------------------------------------------------------------- taxes in, spending out

fn coin(c: &Ctx) -> El<Act> {
    let t = &c.board().treasury;
    // Of what was bought and sold the reader wants to know what it was: silver for the mint, or slates for a roof.
    let name = |why: &(String, Option<WareId>)| why.1.map_or_else(|| c.w(&format!("why.{}", why.0)), |w| c.arg(Arg::Ware(w)));
    let side = |word: &'static str, [list, moved]: [Vec<((String, Option<WareId>), ByMonth<f64>)>; 2]| -> El<Act> {
        // Coin of one kind may stand there more than once.
        let whole: ByMonth<f64> = list.iter().map(|x| x.1).sum();
        let mut out = vec![pair(term(c.w(word), TextLook::Heading, tip(word)), body(c.num(whole, Unit::Pounds)))];
        if whole.is_some() { out.push(bar(list.iter().enumerate().map(|(i, x)| (x.1.0, inks::part(i), Some(tip(format!("why.{}", x.0.0)).number(x.1, Unit::Pounds)))).collect(), 11.0)); }
        out.extend(list.iter().enumerate().map(|(i, x)| pair(row(6.0, vec![wide(10.0, El::Bar { parts: vec![(1.0, inks::part(i), None)], high: 10.0 }), small(name(&x.0))]), small(c.num(x.1, Unit::Pounds)))));
        if !moved.is_empty() { out.push(term(c.w("government.moved"), TextLook::Faint, tip("government.moved"))); }
        out.extend(moved.iter().map(|x| pair(faint(name(&x.0)), faint(c.num(x.1, Unit::Pounds)))));
        column(3.0, out)
    };
    let [took, spent] = [&t.took, &t.spent].map(|list| record::earned_and_moved(t, c.facts(), list).map(|part| {
        let mut part: Vec<_> = part.into_iter().map(|(w, n)| ((why(w), board::bought(w)), n.to_f64())).collect();
        part.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        part
    }));
    let mut out = vec![
        pair(term(c.w("government.coin"), TextLook::Body, tip("government.coin").figure(c.figure(figures::TREASURY, At::Region))), El::Text { text: c.num(t.coin.to_f64(), Unit::Pounds), look: TextLook::Number }),
        pair(term(c.w("government.owes"), TextLook::Body, tip("government.owes")), body(c.num(t.owes.to_f64(), Unit::Pounds))),
        pair(term(c.w("government.hands"), TextLook::Body, tip("government.hands")), body(c.num(f64::from(t.hands), Unit::Count))),
        pair(term(c.w("government.clerks"), TextLook::Body, tip("government.clerks").figure(c.figure(&["state_clerks"], At::Region))), body(c.num(f64::from(t.clerks), Unit::Share))),
        pair(term(c.w("government.court"), TextLook::Body, tip("government.court").figure(c.figure(&["court"], At::Region))), body(c.num(f64::from(t.court), Unit::Share))),
        side("government.took", took),
        side("government.spent", spent),
    ];
    let lines: Vec<Wanted> = [("why.tax", figures::TAXES, inks::rises()), ("government.spent", figures::STATE_SPENDS, inks::falls())]
        .into_iter()
        .filter_map(|(w, names, ink)| Some(Wanted { name: c.w(w), figure: c.figure(names, At::Region)?, ink, behind: false }))
        .collect();
    if !lines.is_empty() { out.push(El::Graph { graph: graph(c, lines, c.run.span, c.run.by_ratio), high: 120.0, pick: Some(|d| Act::ChooseDay(Some(d))) }); }
    column(8.0, out)
}

// ---------------------------------------------------------------- towns with a council

fn councils(c: &Ctx) -> El<Act> {
    let b = c.board();
    let mut list: Vec<(TownId, &board::CouncilLine)> = b.councils.iter().filter(|(t, x)| x.stands && b.towns.get(*t).is_some_and(|t| t.gone.is_none())).collect();
    list.sort_by_key(|(t, _)| std::cmp::Reverse(b.towns[*t].people));
    if list.is_empty() { return small(c.w("government.no_councils")); }
    let words = ["council.order", "council.water", "council.drains", "council.schools", "council.beds"];
    const NAME: f32 = 100.0;
    const RATE: f32 = 36.0;
    let short = words.map(|w| c.w(&format!("{w}.short")));
    let (many, cell) = super::columns_beside(c, NAME + RATE + 8.0, &short);
    let mut heads = vec![wide(NAME, El::Nothing), wide(RATE, term(c.w("council.rate"), TextLook::Faint, tip("council.rate")))];
    heads.extend(words.iter().zip(short).take(many).map(|(w, short)| wide(cell, term(short, TextLook::Faint, tip(*w)))));
    let mut out = vec![row(4.0, heads)];
    for (t, x) in list.into_iter().take(80) {
        let mut kids = vec![wide(NAME, cards::thing_link(c, Thing::Town(t))), wide(RATE, small(c.st.words.short(f64::from(x.rate), Unit::Share)))];
        kids.extend([x.order, x.water, x.drains, x.schools, x.beds].iter().zip(words).take(many).map(|(n, w)| wide(cell, El::Bar { parts: vec![(n.clamp(0.0, 1.0), inks::part(2), Some(tip(w).number(f64::from(*n), Unit::Share))), ((1.0 - n).clamp(0.0, 1.0), inks::pale(), None)], high: 8.0 })));
        out.push(row(4.0, kids));
    }
    column(4.0, out)
}
