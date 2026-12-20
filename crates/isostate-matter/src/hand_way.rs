//! The hand's way (docs/designs/supply.md, piece 2, "Made at home"): which of matter's rows a person can work with
//! hand tools and a hearth, and what each good costs made that way.
//!
//! A row is a hand's way when it needs nothing a household lacks:
//!
//! - **No engine and no current.** It needs no engine (`Req.engine`), and takes or gives no electricity.
//! - **A hearth's heat.** It works at no more than the hearth's heat (`hearth_c`), and the heat it takes is made by
//!   a row that is itself a hand's way: fuel burnt with a natural draught or blown by a bellows.
//! - **The hearth's crafts.** Every key it needs is one of the crafts of a hearth or a home (`keys`): the bellows,
//!   refining by fire, the cupel, mercury, and the home's own hearths; and, since 20 December 2026, the ideas of
//!   five things of wood and iron a carpenter or a smith built by hand (the hand press, the slide rule, the seed
//!   drill, the stage coach and the spinning jenny). A key that stands for a machine (the mule, the power loom,
//!   the converter) or for a works' process (coking, the acids, the alkali, the manufactory's division of a
//!   trade) is none of them.
//! - **No shaft and no well.** It is worked at the surface or dug open, never sunk or drilled.
//! - **Work by hand.** The work a mill, a wheel or a horse did is done by a person, at matter's own row for a
//!   person's work (`work_row`): the only row that makes work which is a hand's way. A wheel, a windmill, a horse
//!   and an engine are plant, and no hand's way.
//!
//! The mark is matter's alone, and reads nothing of the game. A hand's way has no plant bill and no least size: its
//! plant is the hands' tools. So the cost recursion over hand's ways (`prices`) charges no plant (`menu`, every row's
//! plant charge at nought), and the export writes the tools beside each good's way (`export::hand_ways`).

use serde::Deserialize;

use crate::capability::{Dug, Req};
use crate::menu::{Kind, Menu, Row};

/// What a household has to work with (`data/choices.toml`, `[hand]`), each with its reason there.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rule {
    /// the hottest a hearth works at, C
    pub hearth_c: f64,
    /// the keys of matter's know-how that are the crafts of a hearth or a home
    pub keys: Vec<String>,
    /// matter's row for the work of a person
    pub work_row: String,
}

/// Whether `req` asks only for what a hearth gives: its heat, its crafts, the surface or an open dig, no engine.
pub fn req_by_hand(rule: &Rule, req: &Req) -> bool {
    req.engine == 0.0 && req.t_c <= rule.hearth_c + 1e-9 && req.keys.iter().all(|k| rule.keys.iter().any(|h| h == k)) && matches!(req.dug, Dug::Surface | Dug::Pit)
}

/// Every row of `m` marked: a hand's way or not (see the module's head). Refused where the rule's work row is not
/// in the menu, or is no hand's way itself.
pub fn marks(m: &Menu, rule: &Rule) -> Result<Vec<bool>, String> {
    let man = m.rows.iter().position(|r| r.name == rule.work_row).ok_or_else(|| format!("data/choices.toml: [hand] work_row: no row {:?} in matter", rule.work_row))?;
    let current = |g: usize| matches!(m.goods[g].kind, Kind::Electricity);
    let work = |g: usize| matches!(m.goods[g].kind, Kind::Work);
    let marks: Vec<bool> = m.rows.iter().enumerate().map(|(r, row)| {
        if !req_by_hand(rule, &row.req) || row.ins.iter().chain(&row.outs).any(|&(g, _)| current(g)) {
            return false;
        }
        // work is made by hand only by a person: a wheel, a windmill, a horse or an engine is plant
        r == man || !row.outs.iter().any(|&(g, _)| work(g))
    }).collect();
    if !marks[man] {
        return Err(format!("data/choices.toml: [hand] work_row {:?} needs more than a hearth gives", rule.work_row));
    }
    Ok(marks)
}

/// The menu a hand's way is priced on: `m` with every row's plant charge at nought, since a hand's way holds no
/// plant but its tools.
pub fn menu(m: &Menu) -> Menu {
    let mut h = m.clone();
    for r in &mut h.rows {
        r.plant = 0.0;
    }
    h
}

/// What each good costs in hours, and its cheapest way, where every good of matter is made by a hand's way
/// (`marks`) the year's know-how allows (`allowed`), on the hand's menu (`menu`), at matter's rents, or is bought at
/// the price `bought` gives it (hours a unit; none bought where it is empty). Bought, a good costs what matter's
/// cheapest way of the year makes it for: the world's goods are bought, and a hand's way makes the rest. With
/// nothing bought it is the cost of each good made wholly by hand from what the ground gives. A way that buys stands
/// beyond the menu's rows: an index past them in `best` is a purchase.
pub fn prices(hand_menu: &Menu, marks: &[bool], allowed: &[bool], rents: &[f64], bought: &[(usize, f64)]) -> crate::solve::Prices {
    let mut both: Vec<bool> = marks.iter().zip(allowed).map(|(a, b)| *a && *b).collect();
    if bought.is_empty() {
        return crate::solve::recursion(hand_menu, &both, crate::solve::Joint::Whole, rents, 50_000);
    }
    let mut m = hand_menu.clone();
    for &(g, hours) in bought {
        m.rows.push(Row { class: "bought", name: format!("bought: {}", m.goods[g].name), ins: Vec::new(), outs: vec![(g, 1.0)], waste: Vec::new(), labour: hours, plant: 0.0,
            sites: Vec::new(), req: Req::default(), main: g });
        both.push(true);
    }
    crate::solve::recursion(&m, &both, crate::solve::Joint::Whole, rents, 50_000)
}

/// The cheapest hand's way of good `g` at prices `p` (`prices`): of the rows that are hand's ways the year allows and
/// give more of `g` than they take, the one whose cost a unit of `g` is least, with that cost; its other outputs
/// carry none of it. None where no such row has a price. A row of no hours whose every input is a good the world
/// buys (`bought`) is passed over (20 December 2026): it names one bought good as another (linen as cloth) and
/// makes nothing by hand. Until then such a row never won; once spinning was mended a load of the game's cloth
/// came out cheapest as linen bought and called cloth, at no hours.
pub fn best_row(m: &Menu, marks: &[bool], allowed: &[bool], p: &[f64], rents: &[f64], bought: &[bool], g: usize) -> Option<(usize, f64)> {
    let mut best: Option<(usize, f64)> = None;
    for (r, row) in m.rows.iter().enumerate() {
        let q = row.out_of(g) - row.in_of(g);
        let naming = row.labour <= 0.0 && row.ins.iter().all(|&(i, _)| i == g || bought.get(i).copied().unwrap_or(false));
        if !marks[r] || !allowed[r] || q <= 0.0 || naming {
            continue;
        }
        let mut c = row.labour;
        let mut priced = true;
        for &(i, a) in &row.ins {
            if i != g {
                priced &= p[i].is_finite();
                c += a * p[i];
            }
        }
        for &(s, a) in &row.sites {
            c += a * rents.get(s).copied().unwrap_or(0.0);
        }
        let c = c / q;
        if priced && c.is_finite() && best.is_none_or(|(_, b)| c < b) {
            best = Some((r, c));
        }
    }
    best
}
