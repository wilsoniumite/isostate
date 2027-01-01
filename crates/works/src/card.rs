//! What a works or a firm says of itself when it is asked: what the board does not have.
//! First how it does now, then the sum its founder made, beside the next best place.

use crate::Works;
use crate::given::{EITHER_WAY, SLACK};
use crate::memory::Workplace;
use crate::page::hands;
use crate::prospect::Not;
use crate::sums::*;
use base::*;
use board::{Block, Card, Fact, Look, Thing, Value, WhyNot};

pub fn card(all: &Works, look: &Look, thing: Thing) -> Option<Card> {
    match thing {
        Thing::Works(id) => Some(Card { of: thing, blocks: works(all, look, id)? }),
        Thing::Firm(id) => Some(Card { of: thing, blocks: firm(all, look, id)? }),
        Thing::Good(id) => Some(Card { of: thing, blocks: good(all, look, id)? }),
        _ => None,
    }
}

fn fact(term: &'static str, value: Value) -> Block {
    Block::Fact(Fact { term: Word::new(term), value, parts: Vec::new(), measure: None })
}
fn number(term: &'static str, n: impl Counted, of: Unit) -> Block { fact(term, Value::number(n, of)) }

/// Of the price of what is made, so much for carriage is worth a warning.
const DEAR_ROAD: f64 = 0.3;

/// The names of the lines of a sum, in the order of [`crate::prospect::Prospect::lines`].
const SUM: [&str; 9] = [
    "works.sum.price",
    "works.sum.goods",
    "works.sum.fuel",
    "works.sum.wages",
    "works.sum.ground",
    "works.sum.wear",
    "works.sum.waiting",
    "works.sum.carriage",
    "works.sum.left",
];

/// Why a works that is at work makes so little of what it could, in one sentence. None where it makes enough, and where stuff or hands
/// are what it lacks: its card names those by themselves.
pub(crate) fn holds_back(w: &Workplace, look: &Look) -> Option<Said> {
    let facts = look.facts;
    if !w.stands() || w.is_shut() || w.has_homes() || w.busy(facts) >= look.given(&SLACK) { return None; }
    let l = w.lines.iter().filter(|l| l.is_lit() && l.main(facts) == w.good).max_by(|a, b| a.most(facts).total_cmp(&b.most(facts)))?;
    if !may_run(look, w.town, l.recipe) { return Some(Said::new("works.why.barred").with(Arg::Good(w.good))); }
    // Who has no coin buys no stuff, and then has none. Only what he could have paid for has he looked for in vain.
    let lacks = |in_vain: bool| l.fed < 0.8 && w.lacks.is_some_and(|g| !in_vain || w.shelf(g).is_some_and(|s| w.shelves[s].vain > 0));
    if lacks(true) { return None; }
    if w.free(look) < w.keeps() * 0.25 { return Some(Said::new("works.idle.no_coin")); }
    if lacks(false) { return None; }
    let (want, have) = w.posts.iter().fold((0.0, 0.0), |s, p| (s.0 + p.want, s.1 + p.have));
    if have < 0.5 * want { return None; }
    if is_unsold(l, w, look) { return Some(Said::new("works.idle.no_buyers").with(Arg::Good(w.good))); }
    let brings = brings_now(l, w, look) / l.sum.gross.max(1e-12);
    if brings < 1.0 - look.given(&EITHER_WAY) { return Some(Said::new("works.idle.no_pay").with(Arg::Good(w.good)).with(Arg::Number(brings, Unit::Share))); }
    // Its wish is what it means to sell. Whatever else it may be, coin, stuff, hands and price are not in its way.
    (l.wished < 0.5 * l.most(facts)).then(|| {
        // What is asked for, and not what it sells: of that others have a part.
        let asked = w.shelf(w.good).map_or(0.0, |s| w.shelves[s].flow) / (l.most(facts) * l.out(facts)).max(1e-12);
        Said::new("works.idle.few_buyers").with(Arg::Good(w.good)).with(Arg::Number(asked.min(1.0), Unit::Share))
    })
}

fn works(all: &Works, look: &Look, id: WorksId) -> Option<Vec<Block>> {
    let w = all.works.get(id)?;
    let facts = look.facts;
    let mut out = Vec::new();
    out.push(number("works.hands", hands(w, look), Unit::Count));
    out.push(number("works.busy", w.busy(facts), Unit::Share));
    out.extend(crate::masters::card(w, look));
    if w.is_shut() { out.push(fact("works.shut", Value::Said(Said::new("works.closed.by_hand")))); }
    // Of a works that has gone cold this is the last thing that it lacked, and nobody knows whether it still would.
    if let Some(good) = w.lacks.filter(|_| !w.is_cold()) { out.push(fact("works.lacks", Value::Thing(Thing::Good(good)))); }
    if let Some(why) = holds_back(w, look) { out.push(fact("works.idle", Value::Said(why))); }
    // Nobody is looked for where no fire is lit.
    for p in w.posts.iter().filter(|p| w.stands() && !w.is_cold() && p.want > p.have * 1.1 + 1.0) {
        out.push(Block::Fact(Fact {
            term: Word::new("works.lacks_hands"),
            value: Value::Thing(Thing::Trade(p.trade)),
            parts: vec![(Word::new("works.hours_wanted"), p.want), (Word::new("works.hours_had"), p.have)],
            measure: None,
        }));
    }

    if let Some((trade, wants)) = w.studies {
        let has = crate::study::has(w);
        out.push(Block::Fact(Fact {
            term: Word::new(if has > 0.0 { "works.studies" } else { "works.would_study" }),
            value: Value::Thing(Thing::Trade(trade)),
            parts: vec![(Word::new("works.hours_wanted"), wants), (Word::new("works.hours_had"), has)],
            measure: None,
        }));
    }

    // What a measure of the main product brings and takes today, in the plant that makes
    // most of it.
    let main = w.lines.iter().filter(|l| l.is_lit() && l.main(facts) == w.good).max_by(|a, b| a.runs.total_cmp(&b.runs));
    if let Some(l) = main {
        let price = expects(look, &w.mind, w.town, w.good, None).unwrap_or(0.0);
        let p = &l.sum.parts;
        let paid = [p.goods, p.fuel, p.wages, p.ground, p.wear, p.waiting, p.carriage].map(|x| -(x as f64));
        let left = price + paid.iter().sum::<f64>();
        // Bringing it all together takes a good part of what one fetches: no works stands that for long, and nothing else on
        // its card says why.
        let road = p.carriage as f64;
        if price > 0.0 && road > DEAR_ROAD * price {
            out.push(Block::Fact(Fact { term: Word::new("works.dear_road"), value: Value::Number(road / price, Unit::Share), parts: vec![(Word::new("works.sum.price"), price), (Word::new("works.sum.carriage"), road)], measure: None }));
        }
        let lines = SUM.iter().map(|s| Word::new(*s)).zip(std::iter::once(price).chain(paid).chain([left])).collect();
        out.push(Block::Sum { term: Word::new("works.a_run"), lines, beside: None, unit: Unit::PoundsEach });
        out.push(number("works.skill", w.skill_of(l), Unit::Share));
    }
    for l in &w.lines {
        out.push(Block::Fact(Fact {
            term: Word::new(if l.is_lit() { "works.plant" } else { "works.plant_cold" }),
            value: Value::Said(Said::new("works.plant_of").with(Arg::Build(l.build)).with(Arg::Recipe(l.recipe)).with(Arg::Year(l.year as i32))),
            parts: vec![(Word::new("works.size"), l.size), (Word::new("works.worn"), 1.0 - l.left()), (Word::new("works.run_cost"), l.sum.each)],
            measure: None,
        }));
        for m in &l.machines {
            out.push(Block::Fact(Fact {
                term: Word::new("works.machines"),
                value: Value::Thing(Thing::Good(m.good)),
                parts: vec![(Word::new("works.machines_there"), m.count), (Word::new("works.machines_worn"), m.worn)],
                measure: None,
            }));
        }
    }
    out.extend(crate::stores::card(w, look));
    // What is new in its trade: what it goes by, what it tries, and what keeps it from the rest.
    let new: Vec<(Thing, Option<Said>)> = w
        .took
        .iter()
        .map(|t| {
            let why = match t.why {
                _ if t.share > 0.0 && t.share < 1.0 && !w.small => "works.new.tries",
                WhyNot::Waits | WhyNot::NotThought if t.share > 0.0 => "works.new.goes_by",
                WhyNot::NotThought => "works.new.not_thought",
                WhyNot::TooDear => "works.new.dear",
                WhyNot::Unskilled => "works.new.unskilled",
                WhyNot::OldStands => "works.new.old_stands",
                WhyNot::Waits => "works.new.waits",
                WhyNot::Law => "works.new.law",
            };
            (Thing::Idea(t.idea), Some(Said::new(why)))
        })
        .collect();
    if !new.is_empty() { out.push(Block::Links { term: Word::new("works.new"), to: new }); }
    if w.road.tonne > 0.0 {
        out.push(Block::Fact(Fact {
            term: Word::new("works.road"),
            value: Value::Number(w.road.tonne, Unit::PoundsEach),
            parts: vec![(Word::new("works.road_toll"), w.road.toll), (Word::new("works.road_else"), w.road.tonne - w.road.toll)],
            measure: None,
        }));
    }
    let a = &w.accounts.year;
    if a.sales > 0.0 {
        let mut lines = vec![(Word::new("works.year.sales"), a.sales), (Word::new("works.year.goods"), -a.goods), (Word::new("works.year.wages"), -a.wages)];
        // Of a shop with masters in it: what nobody was paid for, and what was eaten at their table.
        if a.own > 0.0 { lines.push((Word::new("works.year.own"), -a.own)); }
        if a.table > 0.0 { lines.push((Word::new("works.year.table"), -a.table)); }
        lines.extend([(Word::new("works.year.mending"), -a.mending), (Word::new("works.year.dues"), -a.dues), (Word::new("works.year.left"), w.accounts.earns())]);
        out.push(Block::Sum {
            term: Word::new("works.year"),
            lines,
            beside: None,
            unit: Unit::PoundsAYear,
        });
        if a.lenders > 0.0 { out.push(number("works.year.lenders", a.lenders, Unit::PoundsAYear)); }
    }
    out.extend(cost::card_on_trust(look, Party::Works(id)));
    if let Some((reach, kw)) = w.river
        && kw > 0.0
        && let Some(m) = look.board.mills.get(reach)
    {
        out.push(Block::Fact(Fact {
            term: Word::new("works.water"),
            value: Value::Number(kw as f64, Unit::Kilowatts),
            // The small mills of the villages stand on many stretches.
            parts: if w.has_ground() { vec![(Word::new("works.water_all"), m.kw as f64), (Word::new("works.water_taken"), m.taken_kw as f64)] } else { Vec::new() },
            measure: None,
        }));
    }
    if let Some(l) = w.lode {
        out.push(fact("works.lode", Value::Thing(Thing::Bed(l.bed))));
        out.push(number("works.depth", l.depth_m as f64, Unit::Metres));
        out.push(number("works.grade", l.grade as f64, Unit::Share));
        out.push(number("works.dug", l.dug_t, Unit::Tonnes));
        if l.open && l.hole_m3 > 0.0 { out.push(number("works.hole", l.hole_m3, Unit::CubicMetres)); }
        if l.tip_m3 > 0.0 { out.push(number("works.tip", l.tip_m3, Unit::CubicMetres)); }
    }
    for c in &w.coming {
        out.push(Block::Fact(Fact {
            term: Word::new("works.rising"),
            value: c.project.map_or(Value::Said(Said::new("works.plant_of").with(Arg::Build(c.build)).with(Arg::Recipe(c.recipe)).with(Arg::Year(look.day.year()))), |p| Value::Thing(Thing::Project(p))),
            parts: vec![(Word::new("works.size"), c.size)],
            measure: None,
        }));
    }
    if let Some(old) = w.walls.first() { out.push(fact("works.walls", Value::Said(Said::new("works.walls_of").with(Arg::Build(old.build)).with(Arg::Year(old.year as i32))))); }
    if let Some(coin) = w.asks() { out.push(number("works.for_sale", coin.to_f64(), Unit::Pounds)); }

    if let Some(t) = &w.told {
        out.push(Block::Heading(Word::new("works.founders_sum")));
        if let Some(o) = &w.origin { out.extend(origin(o)); }
        out.push(fact("works.reckoned_on", Value::Said(Said::new("works.on_day").with(Arg::Day(t.on)))));
        let beside = t.beside.as_ref().map(|(town, good, lines)| {
            let said = if *good == t.good { Said::new("works.other_place").with(Arg::Town(*town)) } else { Said::new("works.other_good").with(Arg::Good(*good)).with(Arg::Town(*town)) };
            (said, lines.clone())
        });
        out.push(Block::Sum { term: Word::new("works.sum"), lines: SUM.iter().map(|s| Word::new(*s)).zip(t.lines.iter().copied()).collect(), beside, unit: Unit::PoundsEach });
        out.push(number("works.price_then", t.price_now, Unit::PoundsEach));
        out.push(number("works.outlay", t.outlay, Unit::Pounds));
        out.push(number("works.back", t.back, Unit::ShareAYear));
        if !w.is_gone() { out.push(number("works.patience", w.mind.patience, Unit::ShareAYear)); }
        // What is told of it: what it has kept since the day on which it was to stand, beside what was promised.
        if let Some(p) = w.promised.as_ref().map(|p| p.on(look.day)).filter(|p| p.in_all.1 > 0.25 && p.takes > 0.0) {
            out.push(number("works.was_to_keep", p.earns, Unit::PoundsAYear));
            out.push(number("works.has_kept", p.in_all.0 / p.in_all.1, Unit::PoundsAYear));
        }
    }
    if !w.is_gone() { out.push(Block::Links { term: Word::new("works.firm"), to: vec![(Thing::Firm(w.firm), None)] }); }
    out.push(Block::Story);
    Some(out)
}

/// Who thought of it, and how far he went beyond the prices of the day.
fn origin(o: &crate::memory::Origin) -> Vec<Block> {
    let by = match o.by { Party::Firm(x) => Arg::Firm(x), Party::Group(x) => Arg::Group(x), _ => return Vec::new() };
    let mut out = vec![fact("works.origin", Value::Said(Said::new("works.origin_of").with(by).with(Arg::Day(o.on))))];
    let d = o.daring;
    if d.against_the_sums() {
        out.push(Block::Fact(Fact { term: Word::new("works.origin.against"), value: Value::Number(-d.plain, Unit::Pounds), parts: vec![(Word::new("works.outlay"), o.outlay)], measure: None }));
    }
    if (d.hopes - 1.0).abs() > 0.005 { out.push(fact("works.origin.hopes", Value::Said(Said::new("works.times").with(Arg::Number(d.hopes, Unit::Ratio))))); }
    if let Some(good) = d.counts_on { out.push(fact("works.origin.counts_on", Value::Thing(Thing::Good(good)))); }
    if d.makes_itself > 0 { out.push(number("works.origin.itself", d.makes_itself as f64, Unit::Count)); }
    if let Some(day) = o.ruined { out.push(fact("works.origin.ruined", Value::Said(Said::new("works.on_day").with(Arg::Day(day))))); }
    out
}

/// Towns of which the card of a good tells what would come of making it there.
const TOWNS_TOLD: usize = 3;

/// What would come of being the first to make a good where nobody sells it, in the largest towns:
/// how many homes would have it, for the sake of what, what it would fetch and cost, and what has
/// to be made along with it. It answers why there is no telephone in a town.
fn good(all: &Works, look: &Look, good: GoodId) -> Option<Vec<Block>> {
    let mut towns: Vec<(u32, TownId)> = look.board.towns_alive().filter(|(_, t)| t.is_town()).map(|(id, t)| (t.everybody(), id)).collect();
    towns.sort_unstable_by_key(|t| (std::cmp::Reverse(t.0), t.1));
    let mut out = in_earnest(look, &towns, good);
    let mut told = 0;
    let headed = out.len();
    for (_, town) in towns.into_iter().filter(|t| !crate::demand::to_be_had(look, &[t.1], good)) {
        if told == TOWNS_TOLD { break; }
        // Nothing, and at no cost, where nobody knows how it is made or nobody would have it.
        let tried = crate::found::first(all, look, town, good);
        let known = || look.facts.find.made_by[good].iter().any(|r| look.facts.recipes[*r].main() == good && crate::sums::plant_for(look, town, *r).is_some());
        if tried.is_empty() && known() {
            // They know how, and what anybody would give does not even pay for what goes with it.
            told += 1;
            if out.len() == headed { out.push(Block::Heading(Word::new("works.first"))); }
            out.push(fact("works.first.town", Value::Thing(Thing::Town(town))));
            out.push(fact("works.first.would", Value::Said(Said::new("works.first.too_dear").with(Arg::Town(town)))));
            continue;
        }
        // The best plan there is; where none pays, the thought that got furthest, and of those the
        // way that comes nearest.
        let nearest = |t: &crate::found::First| t.each.iter().flatten().fold(f64::INFINITY, |a, b| a.min(*b)) / t.buyers.best().max(1e-12);
        let short = |t: &crate::found::First| t.plan.as_ref().err().map_or(0, Not::falls_short);
        let best = tried.iter().filter(|t| t.plan.is_ok()).max_by(|a, b| a.plan.as_ref().map_or(0.0, |p| p.worth).total_cmp(&b.plan.as_ref().map_or(0.0, |p| p.worth)));
        let Some(t) = best.or_else(|| tried.iter().min_by(|a, b| short(a).cmp(&short(b)).then(nearest(a).total_cmp(&nearest(b))))) else { continue };
        told += 1;
        if out.len() == headed { out.push(Block::Heading(Word::new("works.first"))); }
        let mut parts = Vec::new();
        let value = match &t.plan {
            Ok(p) => {
                parts.extend([(Word::new("works.sum.price"), p.price_left), (Word::new("works.first.cost"), p.each)]);
                p.why("works.why.founded")
            }
            Err(why) => {
                let least = t.each.iter().flatten().fold(f64::INFINITY, |a, b| a.min(*b));
                parts.push((Word::new("works.first.most"), t.buyers.best()));
                if least.is_finite() { parts.push((Word::new("works.first.cost"), least)); }
                match why {
                    Not::Lacks => Said::new("works.first.lacks").with(Arg::Town(town)),
                    Not::River => Said::new("works.first.river").with(Arg::Town(town)),
                    Not::Dear => Said::new("works.first.too_dear").with(Arg::Town(town)),
                    Not::Few => Said::new("works.first.too_few").with(Arg::Town(town)),
                    Not::Coin(needs, has) => Said::new("works.first.coin").with(Arg::Town(town)).with(Arg::Number(*needs, Unit::Pounds)).with(Arg::Number(*has, Unit::Pounds)),
                    Not::Step => Said::new("works.first.step").with(Arg::Town(town)),
                    Not::Makers => Said::new("works.first.makers").with(Arg::Town(town)),
                    Not::Closed => Said::new("works.first.closed").with(Arg::Town(town)),
                    Not::Small => Said::new("works.first.small").with(Arg::Town(town)),
                }
            }
        };
        out.push(Block::Fact(Fact { term: Word::new("works.first.town"), value: Value::Thing(Thing::Town(town)), parts: Vec::new(), measure: None }));
        out.push(Block::Fact(Fact { term: Word::new("works.first.would"), value: Value::Said(value), parts, measure: None }));
        if let Some((with, _)) = t.buyers.with { out.push(fact("works.first.along", Value::Thing(Thing::Good(with)))); }
    }
    (!out.is_empty()).then_some(out)
}

/// Where it is sold for much more than it would cost if all that goes into it were made in earnest: in the largest such towns, both, and
/// what of it is so dear.
fn in_earnest(look: &Look, towns: &[(u32, TownId)], good: GoodId) -> Vec<Block> {
    let mut out = Vec::new();
    for (_, town) in towns {
        if out.len() > TOWNS_TOLD { break; }
        let Some(gap) = crate::found::gap_of(look, *town, good) else { continue };
        if out.is_empty() { out.push(Block::Heading(Word::new("works.earnest"))); }
        out.push(Block::Fact(Fact {
            term: Word::new("works.earnest.in"),
            value: Value::Said(Said::new("works.earnest.wants").with(Arg::Town(*town)).with(Arg::Good(gap.wants))),
            parts: vec![(Word::new("works.sum.price"), gap.price), (Word::new("works.earnest.today"), gap.today), (Word::new("works.earnest.would"), gap.earnest)],
            measure: None,
        }));
    }
    out
}

fn firm(all: &Works, look: &Look, id: FirmId) -> Option<Vec<Block>> {
    let f = all.firms.get(id)?;
    // Of one that has been gone for years there is a stone, and what happened to it.
    if look.board.firms.get(id).is_some_and(|l| l.now.is_over()) { return Some(vec![Block::Story]); }
    let mut out = Vec::new();
    // The owners as the books have them today, by what each would get of a hundred.
    let owners = look.books.owners(Party::Firm(id));
    let whole: f64 = owners.iter().map(|o| o.3 as f64).sum::<f64>().max(1.0);
    let name = |p: Party| match p {
        Party::Group(g) => Said::new("works.owner").with(Arg::Group(g)),
        Party::Firm(x) => Said::new("works.owner").with(Arg::Firm(x)),
        Party::Bank(b) => Said::new("works.owner").with(Arg::Bank(b)),
        Party::Council(t) => Said::new("works.owner_council").with(Arg::Town(t)),
        _ => Said::new("works.owner_other"),
    };
    if !owners.is_empty() { out.push(Block::Shares { term: Word::new("works.owners"), parts: owners.iter().map(|(_, who, _, parts)| (name(*who), *parts as f64 / whole)).collect() }); }
    out.push(number("works.firm.earned", f.earned, Unit::PoundsAYear));
    out.push(number("works.firm.worth", f.worth, Unit::Pounds));
    out.push(number("works.firm.owes", f.owes, Unit::Pounds));
    // What stands with its works stands on their cards.
    out.extend(cost::card_on_trust(look, Party::Firm(id)));
    if f.saving > 1.0 { out.push(number("works.firm.saving", f.saving, Unit::Pounds)); }
    out.push(number("works.patience", f.temper.patience(), Unit::ShareAYear));
    // What it hopes of such things as it makes.
    let mut kinds: Vec<&str> = f.works.iter().map(|w| look.facts.goods[all.works[*w].good].family.as_str()).collect();
    kinds.sort_unstable();
    kinds.dedup();
    for kind in kinds {
        let hopes = all.hopes_of(look, &f.temper, f.home, board::LivesOn::Business, Some(id), key_of(kind));
        if (hopes - 1.0).abs() <= 0.005 { continue; }
        let came = 1.0 + all.came_of(look, f.home, board::LivesOn::Business, Some(f), key_of(kind));
        // Of the works of others and of its own it has the one part, and from its founder the other.
        let parts = if (came - 1.0).abs() > 0.005 { vec![(Word::new("works.firm.temper"), hopes / came.max(1e-9)), (Word::new("works.firm.heard"), came)] } else { Vec::new() };
        let said = Said::new("works.firm.hopes_of").with(Arg::Phrase(Word::from(format!("family.{kind}")))).with(Arg::Number(hopes, Unit::Ratio));
        out.push(Block::Fact(Fact { term: Word::new("works.firm.hopes"), value: Value::Said(said), parts, measure: None }));
    }
    // What its works that stand cold have taught it.
    let fears = f.fears(look);
    if fears > 0.0005 { out.push(number("works.firm.fears", fears, Unit::ShareAYear)); }
    let running: Vec<(Thing, Option<Said>)> = f
        .works
        .iter()
        .map(|w| {
            let x = &all.works[*w];
            (Thing::Works(*w), Some(Said::new("works.makes_in").with(Arg::Good(x.good)).with(Arg::Town(x.town))))
        })
        .collect();
    if !running.is_empty() { out.push(Block::Links { term: Word::new("works.firm.works"), to: running }); }
    out.push(Block::Story);
    Some(out)
}

/// The figures behind what a works does, for `iso-run follow`: of each plant by its way of
/// making, and of each shelf by its good.
pub fn thinks(all: &Works, look: &Look, who: Party) -> Vec<(String, f64)> {
    let Party::Works(id) = who else { return Vec::new() };
    let Some(w) = all.works.get(id) else { return Vec::new() };
    let mut out = vec![("free".to_string(), w.free(look)), ("margin".to_string(), w.mind.margin), ("by_cost".to_string(), w.mind.made.cost)];
    out.extend(crate::stores::thinks(w, look));
    if w.has_masters() {
        let o = &w.told_own;
        out.extend([("own.shops", o.shops), ("own.wants", o.wants), ("own.sits", o.sits), ("own.hired", o.hired), ("own.boys", o.boys), ("own.boards", o.boards), ("own.lacks", o.lacks), ("own.leaves", o.leaves.0)].map(|(k, x)| (k.to_string(), x as f64)));
        out.push(("own.worth".to_string(), w.own_worth()));
        out.push(("own.rooms".to_string(), w.rents));
    }
    if let Some((_, kw)) = w.river { out.push(("river.kw".to_string(), kw as f64)); }
    if let Some((_, wants)) = w.studies {
        out.push(("studies.wants".to_string(), wants));
        out.push(("studies.has".to_string(), crate::study::has(w)));
    }
    for t in &w.took {
        let name = &look.facts.ideas[t.idea].name;
        for (k, x) in [("took", t.share), ("pays", t.pays)] { out.push((format!("{name}.{k}"), x as f64)); }
    }
    for l in &w.lines {
        let name = &look.facts.recipes[l.recipe].name;
        let figures = [
            ("each", l.sum.each),
            ("full", l.sum.full),
            ("gross", l.sum.gross),
            ("wages", l.sum.wages),
            ("brings", brings_now(l, w, look)),
            ("wished", l.wished),
            ("runs", l.runs),
            ("most", l.most(look.facts)),
            ("fed", l.fed),
            ("able", l.able),
            ("poor", l.poor as f64),
        ];
        for (k, x) in figures { out.push((format!("{name}.{k}"), x)); }
        for (g, x) in &l.sum.takes { out.push((format!("{name}.takes.{}", look.facts.goods[*g].name), x * l.sum.at.iter().find(|a| a.0 == *g).map_or(0.0, |a| a.1))); }
        for h in &l.sum.helps {
            let has = l.machines.iter().find(|m| m.good == h.good).map_or(0.0, |m| m.count);
            for (k, x) in [("has", has), ("wants", h.wants)] { out.push((format!("{name}.{k}.{}", look.facts.goods[h.good].name), x)); }
        }
    }
    for s in &w.shelves {
        let name = &look.facts.goods[s.good].name;
        for (k, x) in [("ask", s.ask.to_f64()), ("flow", s.flow), ("need", s.need), ("usual", s.usual), ("cover", w.cover_of(s.good, look))] { out.push((format!("{name}.{k}"), x)); }
    }
    for p in &w.posts {
        let name = &look.facts.trades[p.trade].name;
        for (k, x) in [("want", p.want), ("have", p.have)] { out.push((format!("{name}.{k}"), x)); }
    }
    out
}
