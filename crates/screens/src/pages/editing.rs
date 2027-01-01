//! What can be changed about a thing stands on its card. There is no bar of tools, "because
//! there's just too much to edit, and I don't want that to be the method that people edit"
//! (Stella, 17 Dec 2026).
//!
//! An amount is picked from a short list or typed. Whatever has to stand somewhere is put on
//! the map with a click. A brush serves only for what is spread over ground.

use super::{Ctx, find};
use crate::act::{Act, Pick};
use crate::parts::*;
use crate::tool::{Amounted, SHORT_LIST, Tool, buildable, public_builds, tradable};
use base::*;
use board::{EditWhat, Thing, WorksState};
use land::Use;
use std::collections::{BTreeMap, BTreeSet};
use ui::{El, TextLook};

/// Which edits stand on the card of a thing. The words are under `tool.`.
fn tools_of(c: &Ctx, t: Thing) -> Vec<&'static str> {
    let b = c.board();
    match t {
        Thing::Town(id) if b.towns.get(id).is_some_and(|t| t.gone.is_none()) => vec!["rename", "coin", "goods", "people", "harvest", "teach", "unteach", "trade", "public", "way", "close"],
        Thing::Village(id) if b.villages.get(id).is_some_and(|v| v.stands()) => vec!["market", "rename"],
        Thing::Tract(_) => vec!["rename", "town", "works", "mine", "public", "raise", "lower", "level", "smooth", "ore", "take_ore", "cover", "soil"],
        Thing::Works(id) if b.works.get(id).is_some_and(|w| w.state != WorksState::Gone) => match b.works[id].state {
            // An old mill with flats in it: nothing is made there that could be closed.
            WorksState::Homes => vec!["rename"],
            _ if is_shut(c, t) => vec!["rename", "open"],
            _ => vec!["rename", "close"],
        },
        Thing::Firm(id) if b.firms.get(id).is_some_and(|f| f.gone.is_none()) => vec!["rename", "coin", "close"],
        Thing::Link(_) if is_shut(c, t) => vec!["open"],
        Thing::Link(id) if !c.sight.ways.is_natural(id) && c.sight.ways.links.get(id).is_some_and(|l| l.closed.is_none()) => vec!["rename", "close"],
        Thing::Site(id) if c.sight.land.sites.get(id).is_some_and(|s| s.gone.is_none()) => vec!["rename", "close"],
        Thing::Reach(_) | Thing::Lake(_) | Thing::Region => vec!["rename"],
        Thing::Street(id) if c.sight.land.streets.get(id).is_some_and(|s| s.gone.is_none()) => vec!["rename", "close"],
        Thing::Bank(id) if b.banks.get(id).is_some_and(|x| x.gone.is_none()) => vec!["rename", "coin", "close"],
        Thing::Project(id) if b.projects.get(id).is_some_and(|p| matches!(p.state, board::ProjectState::Waiting | board::ProjectState::Rising | board::ProjectState::Stopped)) => vec!["close"],
        Thing::Group(id) if b.groups.get(id).is_some_and(|g| g.gone.is_none()) => vec!["rename", "coin"],
        Thing::Bed(id) if c.sight.land.beds.get(id).is_some_and(|b| b.heap.is_none()) => vec!["rename", "take_bed"],
        Thing::Bed(_) => vec!["rename"],
        Thing::Good(_) => vec!["forbid"],
        Thing::Recipe(_) => vec!["forbid", "needs"],
        Thing::Idea(_) => vec!["teach_here", "hold", "year"],
        _ => Vec::new(),
    }
}

/// Something that can be changed where it stands, with the key for that held and a click. `what` is the edit, and without one all
/// there are.
pub(crate) fn change(c: &Ctx, t: Thing, what: &'static str, pick: Option<Pick>, el: El<Act>) -> El<Act> {
    let all = tools_of(c, t);
    if all.is_empty() || (!what.is_empty() && !all.contains(&what)) { return el; }
    let word = if what.is_empty() { "tools".to_string() } else { format!("tool.{what}") };
    changing(Some(Act::ChangeHere(t, what, pick)), tip(word).title(Arg::Name(c.w("change.here"))), el)
}
/// Something that comes about by itself. With the key held it says what would move it.
pub(crate) fn result(says: &'static str, el: El<Act>) -> El<Act> { changing(None, tip("change.result").says(Said::new(says)), el) }

/// What fills its row goes on filling it.
fn changing(act: Option<Act>, tip: ui::Tip, el: El<Act>) -> El<Act> {
    match el { El::Fill(kid) => El::Fill(Box::new(El::Change { act, tip, kid })), el => El::Change { act, tip, kid: Box::new(el) } }
}

/// The form beside the pointer, or the list of all that can be changed about the thing.
pub(crate) fn here(c: &Ctx) -> Option<([f32; 2], El<Act>)> {
    let t = c.run.tool.as_ref()?;
    let at = t.at?;
    let name = if t.what.is_empty() { c.w("tools") } else { c.w(&format!("tool.{}", t.what)) };
    let head = row(8.0, vec![fill(heading(format!("{name}: {}", c.thing(t.thing)))), mark(c.icon("close"), 14.0, Act::CloseTool, tip("close"))]);
    let inside = if t.what.is_empty() {
        let one = |w: &'static str| { let word = format!("tool.{w}"); let text = c.w(&word); (text.clone(), tipped(text, Act::ChangeHere(t.thing, w, None), tip(word))) };
        flowing(5.0, 44, tools_of(c, t.thing).into_iter().map(one).collect())
    } else {
        column(6.0, vec![form(c, t), when(c)])
    };
    Some((at, column(6.0, vec![head, inside])))
}

/// The edits at the foot of a card, folded away, and the one that is open.
pub(crate) fn tools(c: &Ctx, t: Thing) -> El<Act> {
    let all = tools_of(c, t);
    if all.is_empty() { return El::Nothing; }
    let open = c.run.tool.as_ref().filter(|x| x.thing == t && x.at.is_none());
    let buttons = all
        .iter()
        .map(|w| {
            let word = format!("tool.{w}");
            let text = c.w(&word);
            (text.clone(), toggle(text, open.is_some_and(|o| o.what == *w), Act::EditWith(t, w.to_string()), Some(tip(word))))
        })
        .collect();
    let mut out = vec![flowing(5.0, 56, buttons)];
    if let Some(o) = open {
        out.push(form(c, o));
        out.push(when(c));
    }
    let head = row(6.0, vec![El::Icon { icon: c.icon("edit"), size: 14.0, tip: None, act: None }, term(c.w("tools"), TextLook::Body, tip("tools"))]);
    let inside = fold("card.change", head, false, column(6.0, out));
    column(4.0, vec![El::Rule, if open.is_some() { fill(scroll("card.tools", inside)) } else { inside }])
}

/// Now, or on a later day, with a stake on the ground until then. Now is the day on show: an
/// edit in an earlier year begins another history there.
fn when(c: &Ctx) -> El<Act> {
    let today = c.day();
    let year = calendar::DAYS_IN_YEAR;
    let set = c.run.edit_day.filter(|d| *d > today);
    let mut days = vec![(None, c.w("tool.now"))];
    for n in [1, 10, 50] { days.push((Some(today + n * year), c.say(&Said::new("tool.in_years").with(Arg::Number(f64::from(n), Unit::Years))))); }
    let same = |d: Option<Day>| match (d, set) { (None, None) => true, (Some(a), Some(b)) => (a - b).abs() < year / 2, _ => false };
    // Years have passed since it was picked, and it still stands.
    if let Some(d) = set && !days.iter().any(|x| same(x.0)) { days.push((set, d.year().to_string())); }
    row(6.0, vec![term(c.w("tool.when"), TextLook::Faint, tip("tool.when")), fill(choices("tool.when", days.into_iter().map(|(d, w)| (w, Act::EditDay(d), same(d))).collect()))])
}

fn do_it(c: &Ctx, ready: bool) -> El<Act> {
    let el = if ready { button(c.w("tool.do"), Act::DoTool) } else { off(c.w("tool.do"), tip("tool.do")) };
    row(6.0, vec![spring(), button(c.w("tool.leave"), Act::CloseTool), el])
}

/// The box in which an amount is typed, beside the short list.
fn typed_amount(t: &Tool, hint: String) -> El<Act> {
    wide(110.0, El::Input { id: id("tool.amount"), text: t.text.clone(), hint, act: Act::Amount })
}
/// Amounts that mean something here, each with its own word.
fn meant(c: &Ctx, t: &Tool, list: Vec<(&'static str, f64)>, hint: String) -> El<Act> {
    let picked = if let Amounted::Just(n) = t.amount { Some(n) } else { None };
    let mut kids: Vec<El<Act>> = list.into_iter().map(|(w, n)| toggle(c.w(w), picked.is_some_and(|p| (p - n).abs() < 1e-6 * n.abs().max(1.0)), Act::Amount(format!("{}", (n * 1000.0).round() / 1000.0)), None)).collect();
    kids.push(typed_amount(t, hint));
    lines_of(5.0, 3, kids)
}
/// A tenth more, double, half, none, or typed.
fn short_list(c: &Ctx, t: &Tool, now: String) -> El<Act> {
    let mut kids: Vec<El<Act>> = SHORT_LIST.iter().map(|(w, x)| toggle(c.w(w), t.amount == Amounted::Times(*x), Act::Amount(format!("x{x}")), None)).collect();
    kids.push(typed_amount(t, now));
    lines_of(5.0, 3, kids)
}

/// A box to find one of many, and the first that fit.
fn picker(c: &Ctx, t: &Tool, hint: &'static str, list: Vec<(String, Pick, bool)>) -> El<Act> {
    let sought = t.find.trim().to_lowercase();
    let mut shown: Vec<(String, Pick, bool)> = list.into_iter().filter(|x| x.2 || sought.is_empty() || x.0.to_lowercase().contains(&sought)).collect();
    // The picked one first, so that it is seen while another is sought.
    shown.sort_by_key(|x| !x.2);
    let more = shown.len().saturating_sub(6);
    let buttons = shown.into_iter().take(6).map(|(text, pick, on)| (text.clone(), toggle(text, on, Act::Tool(pick), None))).collect();
    column(4.0, vec![
        El::Input { id: id("tool.find"), text: t.find.clone(), hint: c.w(hint), act: |x| Act::Typed("tool.find".to_string(), x) },
        flowing(5.0, 54, buttons),
        if more > 0 { faint(c.say(&Said::new("and_more").with(Arg::Number(more as f64, Unit::Count)))) } else { El::Nothing },
    ])
}

fn goods_list(c: &Ctx, t: &Tool) -> Vec<(String, Pick, bool)> {
    let all: Vec<GoodId> = if t.find.trim().is_empty() {
        // What was chosen before stands first.
        let mut all: Vec<GoodId> = c.run.choice.good.into_iter().collect();
        // Then what the town uses, or would use if it could, for most coin.
        let worth = |g: GoodId| -> f64 {
            let (Thing::Town(at), b) = (t.thing, c.board()) else { return 0.0 };
            if at.index() >= b.wares.rows() { return 0.0; }
            let w = &b.wares[(at, c.facts().find.good_ware[g])];
            (w.used.to_f64() + w.users_lack().to_f64()).0 * w.went_for().or(w.next).map_or(0.0, Price::to_f64)
        };
        let mut rest: Vec<(f64, GoodId)> = tradable(c.facts()).filter(|g| Some(*g) != c.run.choice.good).map(|g| (worth(g), g)).collect();
        rest.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
        all.extend(rest.into_iter().map(|x| x.1));
        all
    } else {
        find::goods(c, &t.find.trim().to_lowercase())
    };
    all.into_iter().map(|g| (c.thing(Thing::Good(g)), Pick::Good(g), t.good == Some(g))).collect()
}

fn size_of(c: &Ctx, t: &Tool) -> El<Act> {
    let sizes = [(0.5, "size.small"), (1.0, "size.usual"), (3.0, "size.large"), (10.0, "size.huge")];
    row(6.0, vec![term(c.w("tool.size"), TextLook::Faint, tip("tool.size")), fill(choices("tool.size", sizes.iter().map(|(s, w)| (c.w(w), Act::Tool(Pick::Size(*s)), (t.size - s).abs() < 0.01)).collect()))])
}

/// Hands the thing to the pointer: the next click on the map puts it down.
fn on_the_map(c: &Ctx, what: &str, ready: bool) -> El<Act> {
    if !ready { return off(c.w("tool.to_map"), tip("tool.to_map")); }
    tipped(c.w("tool.to_map"), Act::Brush(Some(what.to_string())), tip("tool.to_map"))
}

fn form(c: &Ctx, t: &Tool) -> El<Act> {
    let (b, f) = (c.board(), c.facts());
    let town = if let Thing::Town(id) = t.thing { Some(id) } else { None };
    let body_of = |kids: Vec<El<Act>>| El::Panel { pad: 8.0, kid: Box::new(column(7.0, kids)) };
    match t.what.as_str() {
        // The name that would go: on a field that of the hill or the wood, and not "near Blackford".
        "rename" => body_of(vec![
            El::Input { id: id("tool.text"), text: t.text.clone(), hint: t.thing.name_in(&c.sight.land).map_or_else(|| c.thing(t.thing), |old| c.names.lie(old)), act: |x| Act::Typed("tool.text".to_string(), x) },
            do_it(c, !t.text.trim().is_empty()),
        ]),
        "coin" => {
            let now: f64 = purse_of(c, t.thing, t.whom);
            let mut kids = Vec::new();
            if town.is_some() {
                let stands = town.and_then(|t| b.councils.get(t)).is_some_and(|x| x.stands);
                let mut whom = vec![(c.w("whom.everybody"), Act::Tool(Pick::Whom(2)), t.whom == 2), (c.w("whom.farms"), Act::Tool(Pick::Whom(1)), t.whom == 1)];
                if stands { whom.push((c.w("whom.council"), Act::Tool(Pick::Whom(0)), t.whom == 0)); }
                kids.push(choices("tool.whom", whom));
            }
            kids.push(faint(c.say(&Said::new("tool.coin.now").with(Arg::Number(now, Unit::Pounds)))));
            kids.push(meant(c, t, vec![("amount.tenth_more", now * 0.1), ("amount.as_much", now), ("amount.take_half", -now * 0.5)], c.w("tool.pounds")));
            kids.push(do_it(c, matches!(t.amount, Amounted::Just(n) if n != 0.0)));
            body_of(kids)
        }
        "goods" => {
            let mut kids = vec![picker(c, t, "tool.good", goods_list(c, t))];
            if let (Some(g), Some(at)) = (t.good, town.filter(|x| x.index() < b.wares.rows())) {
                let w = &b.wares[(at, f.find.good_ware[g])];
                let month = w.used.to_f64().max(w.sold.to_f64()).0;
                let month = if month > 0.0 { month } else { f64::from(b.towns[at].people) * 0.01 };
                kids.push(faint(c.say(&Said::new("tool.goods.now").with(Arg::Amount(g, w.stored)).with(Arg::Amount(g, Amount::from_f64(month))))));
                let each = c.written(g);
                kids.push(meant(c, t, vec![("amount.month", month * each), ("amount.year", month * 12.0 * each), ("amount.take_stores", -w.stored.to_f64() * each)], c.names.amount(g, month)));
            }
            kids.push(do_it(c, t.good.is_some() && matches!(t.amount, Amounted::Just(n) if n != 0.0)));
            body_of(kids)
        }
        "people" => {
            let now = town.and_then(|t| b.towns.get(t)).map_or(0.0, |t| f64::from(t.people));
            body_of(vec![
                meant(c, t, vec![("amount.tenth_more", (now * 0.1).round()), ("amount.as_many", now), ("amount.take_tenth", -(now * 0.1).round()), ("amount.take_half", -(now * 0.5).round())], c.w("tool.people.hint")),
                do_it(c, matches!(t.amount, Amounted::Just(n) if n != 0.0)),
            ])
        }
        "harvest" => body_of(vec![short_list(c, t, c.num(1.0, Unit::Ratio)), do_it(c, t.amount != Amounted::Nothing)]),
        "teach" | "unteach" => {
            let at = town.unwrap_or(TownId(0));
            let knows = |i: IdeaId| at.index() < b.known.rows() && b.knows(at, i);
            let teach = t.what == "teach";
            let mut all: Vec<IdeaId> = f.ideas.ids().filter(|i| knows(*i) != teach).collect();
            // The next to come stands first; of what is known, the latest.
            all.sort_by_key(|i| if teach { f.ideas[*i].year } else { -f.ideas[*i].year });
            let list = all.into_iter().map(|i| (c.thing(Thing::Idea(i)), Pick::Idea(i), t.idea == Some(i))).collect();
            body_of(vec![picker(c, t, "tool.idea", list), do_it(c, t.idea.is_some())])
        }
        "trade" => {
            let mut kids = vec![picker(c, t, "tool.good", goods_list(c, t))];
            if let (Some(g), Some(at)) = (t.good, town) {
                let now = forbidden_trade(c, at, g);
                kids.push(small(c.say(&Said::new(if now { "tool.trade.forbidden" } else { "tool.trade.free" }).with(Arg::Good(g)).with(Arg::Town(at)))));
            }
            kids.push(do_it(c, t.good.is_some()));
            body_of(kids)
        }
        "public" => {
            let list = public_builds(f).filter(|b| f.builds[*b].knows.iter().all(|i| knows_anywhere(c, *i))).map(|x| (c.arg(Arg::Build(x)), Pick::Build(x), t.build == Some(x))).collect();
            let mut last = vec![spring(), on_the_map(c, "public", t.build.is_some())];
            if town.is_some() { last.push(if t.build.is_some() { button(c.w("tool.anywhere"), Act::DoTool) } else { off(c.w("tool.anywhere"), tip("tool.anywhere")) }); }
            body_of(vec![picker(c, t, "tool.build", list), size_of(c, t), row(6.0, last)])
        }
        "way" => {
            let list = buildable(f).map(|k| (c.thing(Thing::WayKind(k)), Pick::Kind(k), t.kind == Some(k))).collect();
            body_of(vec![picker(c, t, "tool.kind", list), small(c.w(if t.town.is_some() { "tool.way.looking" } else { "tool.way.other" })), row(6.0, vec![spring(), on_the_map(c, "way", t.kind.is_some())])])
        }
        "town" => body_of(vec![meant(c, t, vec![("amount.hamlet", 100.0), ("amount.village", 500.0), ("amount.town", 3000.0)], c.w("tool.people.hint")), row(6.0, vec![spring(), on_the_map(c, "town", true)])]),
        "works" | "mine" => {
            let mine = t.what == "mine";
            let mut all: Vec<RecipeId> = f.recipes.iter().filter(|(_, r)| r.plant.is_some() && r.digs.is_some() == mine && !r.forbidden && r.knows.iter().all(|i| knows_anywhere(c, *i))).filter(|(_, r)| r.plant.is_some_and(|p| f.builds[p].kind != facts::BuildKind::Farm)).map(|x| x.0).collect();
            // A mine needs its ore under it: what lies below the spot comes first.
            if mine && let Some(spot) = c.run.spot {
                let under: Vec<OreId> = c.sight.land.beds.rows().iter().filter(|l| l.edge.holds(spot)).map(|l| l.bed.ore).collect();
                all.sort_by_key(|r| !f.recipes[*r].digs.is_some_and(|o| under.contains(&o)));
            }
            // One way of digging is written out for many depths, and the first stands for all.
            // Where a good has one way alone, its name says enough.
            let mut seen: BTreeSet<&str> = BTreeSet::new();
            all.retain(|r| seen.insert(facts::load::way_name(&f.recipes[*r].name)));
            let worth: BTreeMap<GoodId, f64> = super::goods::rows(c, None).iter().map(|r| (r.good, r.value.max(r.used * r.price.unwrap_or(0.0)))).collect();
            let of = |r: &RecipeId| f.recipes[*r].main();
            if !mine { all.sort_by(|a, b| worth.get(&of(b)).copied().unwrap_or(0.0).total_cmp(&worth.get(&of(a)).copied().unwrap_or(0.0)).then(a.cmp(b))); }
            let many = |g: GoodId| all.iter().filter(|r| of(r) == g).count() > 1;
            let list = all.iter().map(|r| {
                let good = c.thing(Thing::Good(of(r)));
                (if many(of(r)) { format!("{good}: {}", c.thing(Thing::Recipe(*r))) } else { good }, Pick::Recipe(*r), t.recipe == Some(*r))
            }).collect();
            body_of(vec![picker(c, t, "tool.recipe", list), size_of(c, t), row(6.0, vec![spring(), on_the_map(c, "works", t.recipe.is_some())])])
        }
        "raise" | "lower" => body_of(vec![meant(c, t, vec![("amount.metre", 1.0), ("amount.ten_metres", 10.0), ("amount.hundred_metres", 100.0)], c.w("tool.metres")), row(6.0, vec![spring(), on_the_map(c, &t.what, true)])]),
        "level" | "smooth" | "take_ore" => body_of(vec![small(c.w(&format!("tip.tool.{}", t.what))), row(6.0, vec![spring(), on_the_map(c, &t.what, true)])]),
        "ore" => {
            let list = f.ores.iter().filter(|(_, o)| !o.is_old()).map(|(o, _)| (c.arg(Arg::Ore(o)), Pick::Ore(o), t.ore == Some(o))).collect();
            body_of(vec![picker(c, t, "tool.ore.find", list), row(6.0, vec![spring(), on_the_map(c, "ore", t.ore.is_some())])])
        }
        "cover" => {
            let uses = [(Use::Wood, "use.wood"), (Use::Plough, "use.plough"), (Use::Meadow, "use.meadow"), (Use::Pasture, "use.pasture"), (Use::Wild, "use.wild")];
            body_of(vec![choices("tool.cover", uses.iter().map(|(u, w)| (c.w(w), Act::Tool(Pick::Use(*u)), t.ground == Some(*u))).collect()), row(6.0, vec![spring(), on_the_map(c, "cover", t.ground.is_some())])])
        }
        "soil" => body_of(vec![short_list(c, t, c.num(1.0, Unit::Ratio)), row(6.0, vec![spring(), on_the_map(c, "soil", t.amount != Amounted::Nothing)])]),
        // The land that would come, before one lets go: it is named on the card already.
        "market" => {
            let name = crate::naming::arg_of(t.thing).unwrap_or(Arg::Name(c.thing(t.thing)));
            body_of(vec![small(c.say(&Said::new("tool.market.sure").with(name))), do_it(c, true)])
        }
        "close" | "open" | "take_bed" => {
            let word = match t.what.as_str() { "close" => "tool.close.sure", "open" => "tool.open.sure", _ => "tool.take_bed.sure" };
            let name = crate::naming::arg_of(t.thing).unwrap_or(Arg::Name(c.thing(t.thing)));
            body_of(vec![small(c.say(&Said::new(word).with(name))), do_it(c, true)])
        }
        "forbid" => {
            let now = match t.thing { Thing::Recipe(r) => f.recipes.get(r).is_some_and(|r| r.forbidden), Thing::Good(g) => forbidden(c, g), _ => false };
            let name = crate::naming::arg_of(t.thing).unwrap_or(Arg::Name(String::new()));
            body_of(vec![small(c.say(&Said::new(if now { "tool.forbid.now" } else { "tool.forbid.free" }).with(name))), do_it(c, true)])
        }
        "needs" => {
            let Thing::Recipe(id) = t.thing else { return El::Nothing };
            let Some(r) = f.recipes.get(id) else { return El::Nothing };
            let mut kids = vec![choices("tool.needs", r.takes.iter().map(|(g, _)| (c.thing(Thing::Good(*g)), Act::Tool(Pick::Good(*g)), t.good == Some(*g))).collect())];
            if let Some((g, n)) = r.takes.iter().find(|x| Some(x.0) == t.good) {
                kids.push(faint(c.names.amount(*g, *n)));
                kids.push(short_list(c, t, c.names.amount(*g, *n)));
            }
            kids.push(do_it(c, t.good.is_some() && t.amount != Amounted::Nothing));
            body_of(kids)
        }
        "teach_here" => {
            let Thing::Idea(i) = t.thing else { return El::Nothing };
            let Some(at) = c.town() else { return body_of(vec![small(c.w("tool.pick_town"))]) };
            let knows = at.index() < b.known.rows() && b.knows(at, i);
            body_of(vec![small(c.say(&Said::new(if knows { "edit.unteach" } else { "edit.teach" }).with(Arg::Town(at)).with(Arg::Idea(i)))), do_it(c, true)])
        }
        "hold" => {
            let Thing::Idea(i) = t.thing else { return El::Nothing };
            body_of(vec![small(c.say(&Said::new(if held(c, i) { "edit.let_go" } else { "edit.hold" }).with(Arg::Idea(i)))), do_it(c, true)])
        }
        "year" => {
            let Thing::Idea(i) = t.thing else { return El::Nothing };
            let own = f64::from(f.ideas[i].year);
            body_of(vec![meant(c, t, vec![("year.now", f64::from(c.day().year())), ("year.sooner", own - 25.0), ("year.own", own), ("year.later", own + 25.0)], c.num(own, Unit::Year)), do_it(c, matches!(t.amount, Amounted::Just(_)))])
        }
        _ => El::Nothing,
    }
}

fn knows_anywhere(c: &Ctx, idea: IdeaId) -> bool { c.board().towns_alive().any(|(t, _)| t.index() < c.board().known.rows() && c.board().knows(t, idea)) }

/// The last word of the player on something, out of the list of edits.
fn last_said(c: &Ctx, says: impl Fn(&EditWhat) -> Option<bool>) -> bool { c.run.edits().iter().rev().filter(|e| !e.off && e.day <= c.day()).find_map(|e| says(&e.what)).unwrap_or(false) }
fn held(c: &Ctx, idea: IdeaId) -> bool { last_said(c, |e| if let EditWhat::HoldIdea { idea: i, hold } = e { (*i == idea).then_some(*hold) } else { None }) }
fn forbidden(c: &Ctx, good: GoodId) -> bool { last_said(c, |e| if let EditWhat::Forbid { good: g, forbid, .. } = e { (*g == Some(good)).then_some(*forbid) } else { None }) }
fn forbidden_trade(c: &Ctx, town: TownId, good: GoodId) -> bool {
    last_said(c, |e| if let EditWhat::ForbidTrade { town: t, good: g, forbid } = e { (*t == town && *g == good).then_some(*forbid) } else { None })
}

/// Has the player closed it, and does it still lie idle? Nobody else opens it again
/// (`TREATIES.md`, 43). What he has opened again since ([`one`]) and is idle now went cold by itself, and is for sale like any other.
fn is_shut(c: &Ctx, thing: Thing) -> bool {
    match thing {
        Thing::Works(id) => c.board().works.get(id).is_some_and(|w| {
            let closes = |t: Thing| t == thing || t == Thing::Firm(w.firm) || w.site.is_some_and(|s| t == Thing::Site(s));
            let is_here = |at: Spot| match w.site { Some(s) => c.sight.land.sites.get(s).is_some_and(|s| s.edge.holds(at)), None => middle_of(c, w.town) == Some(at) };
            matches!(w.state, WorksState::Cold | WorksState::Derelict) && last_said(c, |e| match e {
                EditWhat::Close { thing } if closes(*thing) => Some(true),
                EditWhat::FoundWorks { at, recipe, .. } if is_here(*at) && w.makes.iter().any(|m| m.recipe == *recipe) => Some(false),
                _ => None,
            })
        }),
        Thing::Link(id) => c.sight.ways.links.get(id).is_some_and(|l| {
            l.closed.is_some() && l.became.is_none() && last_said(c, |e| match e {
                EditWhat::Close { thing: t } if *t == thing => Some(true),
                EditWhat::Way { kind, from, to, .. } if *kind == l.kind && l.line.0.first() == Some(from) && l.line.0.last() == Some(to) => Some(false),
                _ => None,
            })
        }),
        _ => false,
    }
}

fn middle_of(c: &Ctx, town: TownId) -> Option<Spot> { c.board().towns.get(town).map(|t| t.middle) }

/// What is in the purse that is meant.
fn purse_of(c: &Ctx, t: Thing, whom: u8) -> f64 {
    let b = c.board();
    match t {
        Thing::Town(id) if whom == 0 => b.councils.get(id).map_or(0.0, |x| x.coin.to_f64()),
        // The barns' purse is not on the board; what the groups of the town hold stands in.
        Thing::Town(id) => b.groups.rows().iter().filter(|g| g.town == id && g.gone.is_none()).map(|g| g.coin.to_f64()).sum(),
        Thing::Firm(id) => b.firms.get(id).map_or(0.0, |f| f.coin.to_f64()),
        Thing::Group(id) => b.groups.get(id).map_or(0.0, |g| g.coin.to_f64()),
        Thing::Bank(id) => b.banks.get(id).map_or(0.0, |x| x.till.to_f64()),
        _ => 0.0,
    }
}

/// What the open tool comes to. Empty while something is still missing.
pub(crate) fn edits(c: &Ctx) -> Vec<EditWhat> {
    let Some(t) = &c.run.tool else { return Vec::new() };
    one(c, t).unwrap_or_default()
}

fn one(c: &Ctx, t: &Tool) -> Option<Vec<EditWhat>> {
    let town = || if let Thing::Town(id) = t.thing { Some(id) } else { None };
    let just = || if let Amounted::Just(n) = t.amount { Some(n) } else { None };
    let what = match t.what.as_str() {
        "rename" => EditWhat::Rename { thing: t.thing, name: Some(t.text.trim().to_string()).filter(|n| !n.is_empty())? },
        "coin" => {
            let coin = Coin::from_f64(just()?);
            let to = match t.thing {
                Thing::Town(id) => match t.whom { 0 => Party::Council(id), 1 => Party::Farms(id), _ => return Some(vec![EditWhat::GiveTown { town: id, coin }]) },
                Thing::Firm(x) => Party::Firm(x),
                Thing::Group(x) => Party::Group(x),
                Thing::Bank(x) => Party::Bank(x),
                _ => return None,
            };
            EditWhat::GiveCoin { to, coin }
        }
        "goods" => EditWhat::GiveGoods { town: town()?, good: t.good?, amount: Amount::from_f64(just()? / c.written(t.good?)) },
        "people" => EditWhat::People { town: town()?, people: just()?.round().clamp(-1.0e7, 1.0e7) as i32 },
        "harvest" => EditWhat::Harvest { town: town()?, times: t.amount.of(1.0)?.max(0.0) },
        "teach" => EditWhat::Teach { town: town()?, idea: t.idea? },
        "unteach" => EditWhat::Unteach { town: town()?, idea: t.idea? },
        "trade" => {
            let (town, good) = (town()?, t.good?);
            EditWhat::ForbidTrade { town, good, forbid: !forbidden_trade(c, town, good) }
        }
        "public" => EditWhat::Public { at: c.board().towns.get(town()?)?.middle, build: t.build?, size: t.size },
        "market" => {
            let Thing::Village(id) = t.thing else { return None };
            EditWhat::FoundTown { at: c.board().villages.get(id)?.at, people: 0 }
        }
        "close" => EditWhat::Close { thing: t.thing },
        // What is put again where it lay is the same thing, opened. A row of small works has no ground of its own and lies in the middle of its town.
        "open" => match t.thing {
            Thing::Works(id) => {
                let w = c.board().works.get(id)?;
                let at = match w.site { Some(s) => c.sight.land.sites.get(s)?.edge.middle(), None => middle_of(c, w.town)? };
                EditWhat::FoundWorks { at, recipe: w.makes.first()?.recipe, size: 1.0 }
            }
            Thing::Link(id) => {
                let l = c.sight.ways.links.get(id)?;
                EditWhat::Way { kind: l.kind, from: *l.line.0.first()?, via: Vec::new(), to: *l.line.0.last()?, offered: false }
            }
            _ => return None,
        },
        "take_bed" => if let Thing::Bed(bed) = t.thing { EditWhat::TakeOre { bed } } else { return None },
        "forbid" => match t.thing {
            Thing::Good(g) => EditWhat::Forbid { good: Some(g), recipe: None, forbid: !forbidden(c, g) },
            Thing::Recipe(r) => EditWhat::Forbid { good: None, recipe: Some(r), forbid: !c.facts().recipes.get(r)?.forbidden },
            _ => return None,
        },
        "needs" => {
            let Thing::Recipe(recipe) = t.thing else { return None };
            let good = t.good?;
            let now = c.facts().recipes.get(recipe)?.takes.iter().find(|x| x.0 == good)?.1;
            let each = c.written(good);
            EditWhat::Recipe { recipe, takes: good, amount: (t.amount.of(now * each)? / each).max(0.0) }
        }
        "teach_here" => {
            let Thing::Idea(idea) = t.thing else { return None };
            let town = c.town()?;
            if c.board().knows(town, idea) { EditWhat::Unteach { town, idea } } else { EditWhat::Teach { town, idea } }
        }
        "hold" => if let Thing::Idea(idea) = t.thing { EditWhat::HoldIdea { idea, hold: !held(c, idea) } } else { return None },
        "year" => if let Thing::Idea(idea) = t.thing { EditWhat::IdeaYear { idea, year: just()?.round() as i32 } } else { return None },
        _ => return None,
    };
    Some(vec![what])
}
