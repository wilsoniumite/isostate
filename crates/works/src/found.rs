//! Somebody in a town looks about for something to found.
//!
//! They see a few goods that sell well over what they cost, know a few ways of making them
//! and a few places, and choose among those. They differ in what catches their eye, in how
//! patient they are and in what they have saved; so of ten who look on ten days no two do
//! the same sum. Now and then one of them looks at something that nobody makes yet.
//!
//! Of other towns they know what is told at home, some days or weeks after it was so. Whoever thinks of a
//! place elsewhere goes there before he lays out his coin, and reckons with what he finds and what is told there.
//!
//! And everybody is wrong in a way of his own (`judging::Temper::hopes_of`): what he looks at he sees as somebody who hopes much of such
//! things, or little; and as somebody who has heard what came of the works of others beside what their founders had promised ([`crate::came`]). So a thing that does not pay at the prices of today still catches the eye of a few, and once in a while one of
//! them builds it.
//!
//! **Few see further** ([`SEES_FAR`]). Iron wants coal, and coal is dear because nobody makes iron. What each would cost if it were
//! made in earnest anybody can work out who takes the trouble (`CostLine::earnest`), and whoever does founds the one because he
//! expects the other ([`gaps`]).

use crate::Works;
use crate::demand::*;
use crate::given::*;
use crate::masters::craft_in;
use crate::memory::of;
use crate::{mine, taking, unmade};
use crate::overview::lodes_of;
use crate::prospect::*;
use crate::sums::*;
use base::*;
use board::{LivesOn, Look};
use judging::{On, Temper};
use market::Habit;
use rayon::prelude::*;

/// Whose coin it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Whose { Group(GroupId), Firm(FirmId) }

/// Somebody who looks about today.
#[derive(Clone, Copy, Debug)]
pub struct Founder {
    pub town: TownId,
    pub whose: Whose,
    pub key: Key,
}

/// What somebody has decided on, and the next best that they weighed beside it.
pub struct Found {
    pub founder: Founder,
    pub temper: Temper,
    pub best: Prospect,
    pub next: Option<Prospect>,
}

/// What somebody is like of whom nothing is known but a name: whoever owned a works on the first day, or
/// has one put there by the player.
pub fn temper(look: &Look, who: Key) -> Temper { Temper::draw(look.givens, look.chance.who(who), look.given(&WAITING)) }

impl Founder {
    /// The one temper of whoever looks about: a family has it when it lends and when it lets rooms, and a firm goes
    /// on with that of its founder.
    fn temper(&self, all: &Works, look: &Look) -> Temper {
        match self.whose {
            Whose::Group(id) => look.board.groups[id].temper,
            Whose::Firm(id) => all.firms[id].temper,
        }
    }
    /// What he reckons to lose in a year of every pound that he puts into a works. His sums say what it
    /// would earn if all went as he thinks. What came of such sums before he knows from his own
    /// purse: a family by the shares it had, a firm by its works that stand cold.
    fn fears(&self, all: &Works, look: &Look) -> f64 {
        match self.whose {
            Whose::Group(id) => look.board.groups[id].loses[On::Share as usize] as f64,
            Whose::Firm(id) => all.firms[id].fears(look),
        }
    }
}

/// Everybody who looks about today: in every town as many as its people make likely, the
/// thrifty and the rich more often; and firms with coin to spare, each on a day of its own.
pub fn who_looks(all: &Works, look: &Look) -> Vec<Founder> {
    let mut out = Vec::new();
    let rate = look.given(&LOOKS) / 1000.0 / rate::YEAR;
    let mut living: Vec<Vec<(GroupId, f64)>> = Vec::new();
    for (town, line) in look.board.towns_alive() {
        let luck = look.luck(line.key, "somebody looks about");
        // Those on the land look about as well as those in the streets.
        let many = luck.how_many((line.people + line.country) as u64 + 1, rate);
        if many == 0 { continue; }
        if living.is_empty() {
            // Only on days on which somebody needs it: who has what, town by town.
            living.resize(look.board.towns.len(), Vec::new());
            for (id, g) in look.board.groups_alive() {
                if g.gone.is_none() && g.town.index() < living.len() { living[g.town.index()].push((id, g.stakes as f64 * f64::from(g.women + g.men))); }
            }
        }
        let here = &living[town.index()];
        // One with nothing saved founds nothing, however good the thought. For each of its people by the root of what he has: by that of the whole purse the two halves of a group
        // would have come forward half as often again as the group.
        let weights: Vec<f64> = here.iter().map(|(id, coin)| maths::sqrt(coin.max(0.0)) * eager(look, &look.board.groups[*id])).collect();
        for n in 0..many {
            if let Some(k) = luck.nth(n as i64).pick(&weights) {
                let group = here[k].0;
                let key = look.board.groups[group].key.and(look.day.0 as i64 as u64).and(n);
                out.push(Founder { town, whose: Whose::Group(group), key });
            }
        }
    }
    let firms: Vec<Founder> = all
        .firms
        .rows()
        .par_iter()
        .enumerate()
        .filter(|(_, f)| f.gone.is_none() && look.turn(f.key, 365, "looks about") && f.free(look) > f.saving)
        .map(|(n, f)| Founder { town: f.home, whose: Whose::Firm(FirmId(n as u32)), key: f.key.and(look.day.0 as i64 as u64) })
        .collect();
    out.extend(firms);
    out
}

/// Whoever lives on a business sees more openings than somebody who has land or a pension, and so
/// does whoever has studied how things are made. Nobody founds anything while he studies.
fn eager(look: &Look, g: &board::GroupLine) -> f64 {
    let studied = g.trade.and_then(|t| look.facts.trades.get(t)).is_some_and(|t| t.study_years > 0.0);
    match g.lives_on {
        LivesOn::Business => 3.0,
        LivesOn::Office if studied => look.given(&STUDIED_SEES),
        LivesOn::Shopwork | LivesOn::Property | LivesOn::Office => 1.0,
        LivesOn::Land | LivesOn::Savings => 0.5,
        LivesOn::Study => 0.0,
    }
}

/// What a founder supposes could be put up at the very most: a firm its own coin, and anybody
/// else what the town would put in; and what those who are asked for it want for a year. Whether they
/// join is for the town to say when it is asked.
pub fn could_raise(look: &Look, founder: &Founder, all: &Works) -> (f64, Option<f64>) {
    match founder.whose {
        Whose::Firm(id) => (all.firms[id].free(look), None),
        Whose::Group(_) => {
            let (coin, asks) = town_puts_in(look, founder.town);
            (coin, Some(asks))
        }
    }
}

/// What a founder has for a shop of his own: what the best off of the families like his has put by. The town is asked for nothing: whoever sits at the bench
/// himself has no use for partners who do not, and what he lacks he borrows.
fn own_coin(look: &Look, founder: &Founder) -> f64 {
    match founder.whose {
        Whose::Group(id) => look.board.groups[id].one_home as f64,
        Whose::Firm(_) => 0.0,
    }
}

/// May he open a small shop there for which one goes to a master for years? Where the law leaves it to those of the trade whom they let in, he has to have learnt it,
/// and they let nobody in as long as there is not enough to do for the shops there are. To take one over that a master leaves he need not wait for that
/// (`people/shop.rs`).
fn lets_in(all: &Works, look: &Look, founder: &Founder, town: TownId, recipe: RecipeId) -> bool {
    let Some(trade) = craft_in(look.facts, recipe) else { return true };
    if look.board.effects.to(Some(town), "law.trade_open", None).unwrap_or(0.0) > 0.5 || !look.facts.trades[trade].asks_a_master() { return true; }
    let Whose::Group(id) = founder.whose else { return true };
    if look.board.groups[id].trade != Some(trade) { return false; }
    let good = look.facts.recipes[recipe].main();
    let (busy, shops) = all.works_in(town).iter().map(|w| &all.works[*w]).filter(|w| w.small && w.good == good && w.stands() && !w.is_cold()).fold((0.0, 0.0), |s, w| {
        let n = w.lines.iter().filter(|l| l.is_lit()).map(|l| l.count as f64).sum::<f64>();
        (s.0 + w.busy(look.facts) * n, s.1 + n)
    });
    shops <= 0.0 || busy / shops >= look.given(&SLACK)
}

/// Pounds that a town would put into one thing that earned without end. Everybody in it hears
/// the call, and each kind of family says itself what it would give (`GroupLine::stakes`): a founder who had an opinion of his own about
/// what others can spare thought for a day that nobody had a pound. And what they ask for a year of a pound in it.
///
/// Those in the towns within reach are asked as well, for what is wanting at home ([`where_from`]), and put in less for somebody they do not know. A company for a railway had always laid its lists in every town, and a founder only in his own:
/// on new land, where no town had more than two hundred and fifty pounds to spare, nobody could begin an engine works for twelve hundred, though sixteen towns had them together.
pub fn town_puts_in(look: &Look, town: TownId) -> (f64, f64) {
    let afar: f64 = reach(look, town).into_iter().filter(|t| *t != town).map(|t| spares(look, t)).sum();
    (spares(look, town) + afar * look.given(&FROM_AFAR), cost::partners_ask(look, town))
}

fn spares(look: &Look, town: TownId) -> f64 { look.board.groups_in(town).map(|(_, g)| g.stakes as f64).sum() }

/// Where the lists for so much coin are laid out, and for how much in each town: at home for as much as people there would put in for what it earns, and for the rest in the towns within reach, by what each has to spare.
pub(crate) fn where_from(look: &Look, home: TownId, coin: f64, back: f64) -> Vec<(TownId, f64)> {
    // Nobody rides out for less than one part that is worth having there.
    let least = |t: TownId| cost::Part::of(look, t).least(cost::partners_ask(look, t), back);
    let here = (spares(look, home) * joins(cost::partners_ask(look, home), back)).clamp(0.0, coin);
    let wanting = coin - here;
    let others: Vec<(TownId, f64)> = reach(look, home).into_iter().filter(|t| *t != home).map(|t| (t, spares(look, t))).filter(|t| t.1.min(wanting) >= least(t.0)).collect();
    let all: f64 = others.iter().map(|t| t.1).sum();
    if all <= 0.0 { return vec![(home, coin)]; }
    let mut out = vec![(home, here)];
    out.extend(others.into_iter().map(|(t, has)| (t, wanting * has / all)));
    out.retain(|x| x.1 >= least(x.0));
    if out.is_empty() { vec![(home, coin)] } else { out }
}

/// How much of that comes in for a plan that earns so much a year. People weigh what a thing
/// earns against what they ask: for little more than that they put in next to
/// nothing, and for twice as much half of what they would at most. A founder who forgot it
/// would lay out lists that nobody fills, and the next one the same list again.
pub fn joins(asks: f64, back: f64) -> f64 { (1.0 - asks / back.max(1e-9)).clamp(0.0, 1.0) }

/// One founder's day: what catches the eye, a few ways and places for each, the sum for the
/// likeliest, and the best of them if it pays.
pub fn look_about(all: &Works, look: &Look, founder: Founder) -> Option<Found> {
    let temper = founder.temper(all, look);
    // He has to earn back what he may lose, beside what he asks for waiting.
    let mind = Habit { patience: judging::asks(temper.patience(), founder.fears(all, look)), ..temper.habit };
    let luck = look.chance.who(founder.key).why("looks about");
    let (coin, asks) = could_raise(look, &founder, all);
    // A firm that has looms in one works does not have to hear of them again.
    let has = |i: &IdeaId| if let Whose::Firm(id) = founder.whose { all.firms[id].works.iter().any(|w| all.works[*w].took.iter().any(|t| t.idea == *i && t.share > 0.0)) } else { false };
    // A firm looks about every year and does not forget what it has once thought of. Out of a group
    // somebody else comes each time.
    let who = match founder.whose { Whose::Firm(id) => look.chance.who(all.firms[id].key), Whose::Group(_) => luck };
    let unheard: Vec<IdeaId> = taking::not_thought_of(look, founder.town, who).into_iter().filter(|i| !has(i)).collect();
    let far = luck.why("sees far").happens(look.given(&SEES_FAR));
    let hoped = match founder.whose {
        Whose::Group(id) => hoped(all, look, &temper, founder.town, look.board.groups[id].lives_on, None),
        Whose::Firm(id) => hoped(all, look, &temper, founder.town, LivesOn::Business, Some(id)),
    };
    let eye = Eye { all, look, mind, coin, asks, luck, but: None, unheard, hoped, itself: look.given(&MAKES_ITSELF) as usize, far: false, alone: false };
    // Whoever cannot bring together so much as one would put in who has nothing else to do with it thinks of nothing.
    if eye.coin < cost::Part::of(look, founder.town).usual(eye.asks.unwrap_or(mind.patience)) { return None; }
    let home = Place::town(look, founder.town)?;
    let knows: Vec<GoodId> = match founder.whose {
        // A firm knows its own trade, and those before and after it, better than others.
        Whose::Firm(id) => all.firms[id].works.iter().flat_map(|w| all.works[*w].shelves.iter().map(|s| s.good)).collect(),
        // And whoever has learnt a trade sees what is lacking in it.
        Whose::Group(id) => look.board.groups[id].trade.map_or(Vec::new(), |t| look.facts.recipes.ids().filter(|r| craft_in(look.facts, *r) == Some(t)).map(|r| look.facts.recipes[r].main()).collect()),
    };

    // One founder thinks of a dozen goods in as many places, and on most days only a few look about. So
    // each good and each place is a sum by itself, and they are read in this order whoever did them.
    type Rough = (f64, Place, Buyers, RecipeId, BuildId);
    let at_one = |good: GoodId, place: Place| -> (Vec<Prospect>, Vec<Rough>) {
        let (mut sums, mut rough) = (Vec::new(), Vec::new());
        let buyers = buyers(all, look, &mind, &place.towns, good, None).hoped(eye.hopes(good));
        if buyers.best() <= 0.0 {
            unmade::note(look, place.town, good, None, "nobody seems to want it", [0.0; 2]);
            return (sums, rough);
        }
        // An old works that somebody wants to be rid of may be the cheapest way in. Nobody buys his own: a firm lights that again without a price (`year`, `ending`).
        for id in all.works_in(place.town) {
            let w = &all.works[*id];
            if w.good == good && w.asks().is_some() && founder.whose != Whose::Firm(w.firm) { sums.extend(weigh_old(&eye, &place, &buyers, *id)); }
        }
        first_look(&eye, place, buyers, good, &mut rough);
        (sums, rough)
    };
    let curious = || {
        let mut rough: Vec<Rough> = Vec::new();
        if luck.why("curious").happens(look.given(&CURIOUS)) {
            for good in something_new(&eye, &home) {
                for buyers in who_would(all, look, &mind, &home.towns, good) { first_look(&eye, home.clone(), buyers.hoped(eye.hopes(good)), good, &mut rough); }
            }
        }
        rough
    };
    let goods = catches_the_eye(&eye, &home, &knows);
    let of_good = |good: &GoodId| places(&eye, &home, *good).into_par_iter().with_max_len(1).map(|place| at_one(*good, place)).collect::<Vec<_>>();
    let (seen, new) = rayon::join(|| goods.par_iter().with_max_len(1).map(of_good).collect::<Vec<_>>(), curious);
    let mut sums: Vec<Prospect> = Vec::new();
    let mut rough: Vec<Rough> = Vec::new();
    for (s, r) in seen.into_iter().flatten() {
        sums.extend(s);
        rough.extend(r);
    }
    rough.extend(new);
    // The whole sum takes a long evening. It is done for the few that look best.
    rough.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.3.cmp(&b.3)).then(a.1.town.cmp(&b.1.town)));
    rough.truncate(look.given(&WAYS_SEEN) as usize);
    // Walls that stand empty may do as well as new ones.
    let alone = Eye { coin: own_coin(look, &founder), asks: None, alone: true, ..eye.clone() };
    let family = matches!(founder.whose, Whose::Group(_));
    // Four hands who are left to themselves do little for people who live elsewhere, be that a firm or a family of another town. What a firm needs for its own works it builds there (`year`).
    let nobody_sits = |p: &Prospect| p.is_small(look) && p.lode.is_none() && !(family && p.town == founder.town);
    // A plan as he could carry it out, however far he sees.
    let his = |eye: &Eye, place: &Place, buyers: &Buyers, recipe: RecipeId, build: BuildId| {
        let plan = weighed(eye, place, buyers, recipe, build)?;
        if nobody_sits(&plan) { return Err(Not::Small); }
        if !family || !plan.is_small(look) { return Ok(plan); }
        // A small shop is for one family, that puts its own coin into it and sits there. Where the trade is closed it has to be let in.
        if !lets_in(all, look, &founder, place.town, recipe) { return Err(Not::Closed); }
        if eye.far { weighed(&Eye { far: true, ..alone.clone() }, place, buyers, recipe, build) } else { weighed(&alone, place, buyers, recipe, build) }
    };
    let sum = |place: &Place, buyers: &Buyers, recipe: RecipeId, build: BuildId| {
        let said = his(&eye, place, buyers, recipe, build);
        let good = look.facts.recipes[recipe].main();
        match &said {
            Ok(p) => unmade::note(look, place.town, good, Some(recipe), "pays", [p.each, p.price_left]),
            Err(n) => unmade::note(look, place.town, good, Some(recipe), n.word(), if let Not::Coin(needs, has) = n { [*needs, *has] } else { [0.0; 2] }),
        }
        said.ok()
    };
    let whole = |(_, place, buyers, recipe, build): &Rough| rayon::join(|| sum(place, buyers, *recipe, *build), || crate::refit::weigh(&eye, place, buyers, *recipe, *build));
    let whole: Vec<_> = rough.par_iter().with_max_len(1).map(whole).collect();
    for (new, old) in whole {
        sums.extend(new);
        sums.extend(old);
    }
    if far { sums.extend(in_earnest(Eye { far: true, ..eye.clone() }, &home, &his)); }
    sums.sort_by(|a, b| b.worth.total_cmp(&a.worth).then(a.recipe.cmp(&b.recipe)).then(a.town.cmp(&b.town)));

    let mut sums = sums.into_iter();
    while let Some(mut best) = sums.next() {
        // A shop is a house among houses. A pit is where the ore is, and takes ground.
        let seen = best.buys.is_some() || (best.hands < look.given(&SEEN_FROM) && best.lode.is_none()) || {
            let near = best.at;
            stake(&eye, &mut best, near, None)
        };
        if !seen {
            unmade::note(look, best.town, best.good, Some(best.recipe), "no ground for it", [0.0; 2]);
            continue;
        }
        unmade::note(look, best.town, best.good, Some(best.recipe), "decided", [best.own(look), eye.could_pay(best.back)]);
        // Beside it on the card: the same good in another place, or whatever came next.
        let rest: Vec<Prospect> = sums.collect();
        let next = rest.iter().find(|p| p.good == best.good && p.town != best.town).or(rest.first()).cloned();
        return Some(Found { founder, temper, best, next });
    }
    None
}

/// A few goods that sell for well over what they cost here, or that are asked for in vain.
/// How likely one is to be noticed goes with the coin there is in it.
fn catches_the_eye(eye: &Eye, home: &Place, knows: &[GoodId]) -> Vec<GoodId> {
    let look = eye.look;
    let few = look.given(&GOODS_SEEN) as usize;
    let costs = (home.town.index() < look.board.costs.rows()).then(|| look.board.costs.row(home.town));
    // Whoever thinks of making for himself what goes into a thing does not mind that a little of it is sold dear.
    let costs_him = |c: &board::CostLine| if eye.itself > 0 { c.earnest.into_iter().chain(c.cost).min() } else { c.cost };
    // One of the towns they have been to, picked for the day.
    let other = (home.towns.len() > 1).then(|| home.towns[1 + eye.luck.why("has been to").below(home.towns.len() as u64 - 1) as usize]);
    let mut weights: Vec<f64> = look
        .facts
        .goods
        .iter()
        .map(|(good, g)| {
            let ways = &look.facts.find.made_by[good];
            if ways.is_empty() { return 0.0; }
            let own_cost = costs.and_then(|c| costs_him(&c[good.index()])).map(Price::to_f64);
            let hopes = eye.hopes(good);
            let gain = |town: TownId, way: f64| {
                let w = heard_line(look, home.town, town, good);
                let Some(cost) = own_cost.or(w.slow.map(Price::to_f64)) else { return ByMonth::NONE };
                // What was lacking at a penny is not lacking at a pound: that part of it which would still be bought (treaty 142).
                let Some(price) = w.price.and(w.going).or(w.price).map(Price::to_f64).or_else(|| w.would_pay()) else { return ByMonth::NONE };
                (price * hopes - way - cost).max(0.0) * (w.sold.to_f64() + lacking(look, &w, good) * w.would_buy(price))
            };
            let mut coin = gain(home.town, 0.0);
            if let Some(other) = other
                && g.travels != facts::Travels::Never
                && !coin.is_some()
            {
                coin = cost::carriage(look, home.town, other, good).map_or(ByMonth::NONE, |way| gain(other, way)) * 0.5;
            }
            let near = if knows.contains(&good) { 3.0 } else { 1.0 };
            maths::sqrt(coin.0) * near
        })
        .collect();
    let mut out = Vec::with_capacity(few);
    for n in 0..few {
        let Some(k) = eye.luck.why("catches the eye").nth(n as i64).pick(&weights) else { break };
        weights[k] = 0.0;
        let good = GoodId(k as u32);
        if look.facts.find.made_by[good].iter().any(|r| plant_of(look, *r).is_some()) { out.push(good); }
    }
    out
}

/// Where it might be made: at home, in one or two of the towns around, and for what is dug
/// over the ore.
fn places(eye: &Eye, home: &Place, good: GoodId) -> Vec<Place> {
    let look = eye.look;
    let few = look.given(&PLACES_SEEN) as usize;
    let mut out = Vec::new();
    let luck = eye.luck.why("which place").nth(good.0 as i64);
    if look.facts.find.made_by[good].iter().any(|r| look.facts.recipes[*r].digs.is_some()) {
        let mut lodes = lodes_of(eye.all, look, good, &home.towns).to_vec();
        luck.shuffle(&mut lodes, |l| look.land.beds[l.0].bed.key);
        out.extend(lodes.into_iter().take(few + 1).filter_map(|(bed, town, at)| Place::over(eye.all, look, town, bed, at)));
    }
    if look.facts.find.made_by[good].iter().any(|r| look.facts.recipes[*r].digs.is_none() && plant_of(look, *r).is_some()) {
        out.push(home.clone());
        out.extend(villages(look, home.town, luck));
        if look.facts.goods[good].travels != facts::Travels::Never {
            // Where what goes into it is for sale is a likelier place than any other.
            let main = look.facts.find.made_by[good].iter().filter_map(|r| look.facts.recipes[*r].takes.first()).map(|t| t.0).next();
            let mut near: Vec<TownId> = home.towns[1..].to_vec();
            luck.shuffle(&mut near, |t| look.board.towns[*t].key);
            near.sort_by_key(|t| main.is_some_and(|m| heard_line(look, home.town, *t, m).price.is_none()));
            out.extend(near.into_iter().take(few).filter_map(|t| Place::town(look, t)));
        }
    }
    out
}

/// Two of the town's villages: the one with the best stream to turn a wheel, and any other,
/// the larger the likelier. There the ground costs what a field does, and corn, wood and wool
/// lie in the barns next door.
fn villages(look: &Look, town: TownId, luck: Chance) -> Vec<Place> {
    let mut best: Option<(f64, VillageId)> = None;
    let mut some: Vec<(VillageId, f64)> = Vec::new();
    for (id, v) in look.board.villages_alive().filter(|(_, v)| v.town == Some(town) && v.people > 0) {
        some.push((id, v.people as f64));
        let kw = look.land.tracts.get(v.tract).and_then(|t| t.river).map_or(0.0, |r| crate::water::one_more(look, r));
        if kw > 0.0 && best.is_none_or(|b| kw > b.0) { best = Some((kw, id)); }
    }
    let weights: Vec<f64> = some.iter().map(|s| s.1).collect();
    let other = luck.why("which village").pick(&weights).map(|n| some[n].0).filter(|v| best.is_none_or(|b| b.1 != *v));
    best.map(|b| b.1).into_iter().chain(other).filter_map(|v| Place::village(look, v)).collect()
}

/// A quick look at a few ways: the cost of a measure in a plant of ordinary size, against
/// what it fetches.
fn first_look(eye: &Eye, place: Place, buyers: Buyers, good: GoodId, out: &mut Vec<(f64, Place, Buyers, RecipeId, BuildId)>) {
    let look = eye.look;
    let mut ways: Vec<(RecipeId, BuildId)> = match &place.lode {
        Some(lode) => mine::ways_to_dig(look, place.town, lode),
        None => look.facts.find.made_by[good]
            .iter()
            .filter(|r| look.facts.recipes[**r].digs.is_none() && look.facts.recipes[**r].main() == good)
            .filter_map(|r| plant_for(look, place.town, *r).map(|b| (*r, b)))
            .collect(),
    };
    taking::in_mind(look, place.town, &mut ways, &eye.unheard);
    // The cheapest one everybody talks about, and some others that this one has heard of.
    let talked_of = (place.town.index() < look.board.costs.rows()).then(|| look.board.costs[(place.town, good)].recipe).flatten();
    eye.luck.why("which way").shuffle(&mut ways, |w| look.facts.recipes[w.0].key);
    ways.sort_by_key(|w| Some(w.0) != talked_of);
    ways.truncate(look.given(&WAYS_SEEN) as usize + 1);
    let best = buyers.best();
    for (recipe, build) in ways {
        let r = &look.facts.recipes[recipe];
        let b = &look.facts.builds[build];
        let room = buyers.room(best * 0.9).at_least_none().a_year();
        let size = (room.0 / (r.runs_a_year * r.makes[0].1)).clamp(b.sizes[0].max(1e-6), b.sizes[1].max(b.sizes[0]).max(1e-6));
        let Some(run) = run_but(look, &eye.unheard, place.town, recipe, size, r.runs_a_year * size * look.given(&USE), eye.hands_know(place.town, recipe), None, eye.mind.patience, place.river_kw, false, &[], &[]) else {
            unmade::note(look, place.town, good, Some(recipe), "stuff or plant not to be had", [0.0; 2]);
            continue;
        };
        let each = run.each + place.cart * load_each(look, place.town, place.at, recipe) - saves(eye, place.town, recipe, &run);
        let gain = (best - each) * room.0.min(r.runs_a_year * r.makes[0].1 * size);
        if gain > 0.0 { out.push((gain, place.clone(), buyers.clone(), recipe, build)); } else { unmade::note(look, place.town, good, Some(recipe), if best <= each { "costs more than it fetches" } else { "others make enough" }, [each, best]); }
    }
}

/// What a measure would cost less by what everybody says, to whoever makes for himself the one or two things that cost him most. The
/// whole sum asks what they would cost him in truth (`prospect::otherwise`).
fn saves(eye: &Eye, town: TownId, recipe: RecipeId, run: &cost::RunCost) -> f64 {
    let look = eye.look;
    if eye.itself == 0 || town.index() >= look.board.costs.rows() { return 0.0; }
    let costs = look.board.costs.row(town);
    let mut dear: Vec<(f64, f64)> = run.takes.iter().filter_map(|(g, much)| { let had = cost::to_have(look, town, *g)?; Some((much * had, much * (had - costs[g.index()].earnest.map_or(had, Price::to_f64)).max(0.0))) }).collect();
    dear.sort_by(|a, b| b.0.total_cmp(&a.0));
    dear.iter().take(eye.itself).map(|d| d.1).sum::<f64>() / look.facts.recipes[recipe].makes[0].1
}

/// Something that would pay if what goes into it were made in earnest, and that does not at the prices of today, in one town.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gap {
    pub makes: GoodId,
    pub recipe: RecipeId,
    /// What is dear only because so little of it is made, and how much of it goes into a measure.
    pub wants: GoodId,
    pub each: f64,
    /// What it fetches, what it costs to make at the prices of today, and what it would cost.
    pub price: f64,
    pub today: f64,
    pub earnest: f64,
    /// Measures of it that are bought.
    pub month: ByMonth<f64>,
}

/// Every such gap that somebody in a town could see, by the page of costs. It costs nothing to look.
pub fn gaps(look: &Look, town: TownId) -> Vec<Gap> { look.facts.goods.ids().filter_map(|good| gap_of(look, town, good)).collect() }

/// Is there such a gap in a town for one good?
pub fn gap_of(look: &Look, town: TownId, good: GoodId) -> Option<Gap> {
    if town.index() >= look.board.costs.rows() { return None; }
    let (facts, costs) = (look.facts, look.board.costs.row(town));
    let c = &costs[good.index()];
    let (earnest, recipe) = (c.earnest?.to_f64(), c.earnest_by?);
    let w = good_line(look, town, good);
    let today = c.cost?.to_f64();
    // Where nobody sells it, what those would give who asked for it in vain.
    let price = w.price.and(w.going).or(w.price).map(Price::to_f64).or_else(|| w.would_pay())?;
    if today <= price || earnest >= price { return None; }
    plant_for(look, town, recipe).filter(|_| facts.recipes[recipe].main() == good)?;
    let r = &facts.recipes[recipe];
    let out = r.makes[0].1;
    let heat = r.fuels.iter().filter_map(|f| Some((*f, r.heat_mj / facts.goods[*f].burns?.mj))).filter(|f| f.1 > 0.0);
    let cheaper = |(g, much): (GoodId, f64)| Some((g, much / out, much / out * (cost::to_have(look, town, g)? - costs[g.index()].earnest?.to_f64())));
    let made = |g: GoodId| facts.find.made_by[g].iter().any(|r| facts.recipes[*r].main() == g && plant_for(look, town, *r).is_some());
    let (wants, each, _) = r.takes.iter().copied().chain(heat).filter_map(cheaper).filter(|x| x.2 > 0.0 && made(x.0)).max_by(|a, b| a.2.total_cmp(&b.2).then(b.0.cmp(&a.0)))?;
    let month = w.sold.to_f64() + lacking(look, &w, good) * w.would_buy(price);
    month.is_some().then_some(Gap { makes: good, recipe, wants, each, price, today, earnest, month })
}

/// What somebody comes to who does not take the prices of today as given: he picks one of the gaps of his town and thinks of both ends of it.
/// The furnace, for which he counts on somebody who will dig when it stands; or the pit, for which he counts on whoever will
/// build a furnace when coal is cheap. These come round to it one after another, as to anything new. `his` weighs a plan as he could carry it out.
fn in_earnest(eye: Eye, home: &Place, his: &dyn Fn(&Eye, &Place, &Buyers, RecipeId, BuildId) -> Result<Prospect, Not>) -> Vec<Prospect> {
    let look = eye.look;
    let gaps = gaps(look, home.town);
    let weights: Vec<f64> = gaps.iter().map(|g| maths::sqrt((g.price - g.earnest) * g.month.0)).collect();
    let Some(gap) = eye.luck.why("which gap").pick(&weights).map(|n| gaps[n]) else { return Vec::new() };
    let mut out = Vec::new();
    let one = |eye: &Eye, place: &Place, buyers: &Buyers, good: GoodId, out: &mut Vec<Prospect>| {
        let ways: Vec<(RecipeId, BuildId)> = match &place.lode {
            Some(lode) => mine::ways_to_dig(look, place.town, lode),
            None if good == gap.makes => plant_for(look, place.town, gap.recipe).map(|b| (gap.recipe, b)).into_iter().collect(),
            None => look.facts.find.made_by[good].iter().filter(|r| look.facts.recipes[**r].digs.is_none() && look.facts.recipes[**r].main() == good).filter_map(|r| plant_for(look, place.town, *r).map(|b| (*r, b))).collect(),
        };
        out.extend(ways.into_iter().take(look.given(&WAYS_SEEN) as usize).filter_map(|(recipe, build)| his(eye, place, buyers, recipe, build).ok()));
    };
    one(&eye, home, &buyers(eye.all, look, &eye.mind, &home.towns, gap.makes, None).hoped(eye.hopes(gap.makes)), gap.makes, &mut out);
    // For so much a furnace could buy its coal and still pay.
    let could = cost::to_have(look, home.town, gap.wants).unwrap_or(0.0).min(look.board.costs[(home.town, gap.wants)].earnest.map_or(0.0, Price::to_f64) + (gap.price - gap.earnest) / gap.each);
    let counted = Eye { far: false, ..eye };
    for place in places(&counted, home, gap.wants) {
        let today = buyers(counted.all, look, &counted.mind, &place.towns, gap.wants, None);
        let mut there = today.clone();
        let way = if place.town == home.town { 0.0 } else { cost::carriage(look, place.town, home.town, gap.wants).unwrap_or(f64::INFINITY) };
        if could <= way { continue; }
        there.waits_for(home.town, could, way, gap.month * gap.each, look.givens);
        let from = out.len();
        one(&counted, &place, &there.hoped(counted.hopes(gap.wants)), gap.wants, &mut out);
        // Nobody has built that furnace yet, so what it would buy is as much against the sums as his hopes are.
        for p in &mut out[from..] {
            (p.counts_on, p.price_now) = (Some(gap.makes), today.best_today());
            p.beside_the_sums(&today);
        }
    }
    // Whoever would have thought of it anyway needs no far sight for it.
    out.retain(|p| p.counts_on.is_some());
    out
}

/// Two things that could be made here and that nobody within reach sells: one that comes into the
/// head at random, and one of those that people here would give most for. Whether they would is
/// for the sum to say ([`who_would`]); and it asks what else would have to be there.
fn something_new(eye: &Eye, home: &Place) -> Vec<GoodId> {
    let look = eye.look;
    let could: Vec<GoodId> = look
        .facts
        .goods
        .ids()
        .filter(|good| {
            look.facts.find.made_by[*good].iter().any(|r| look.facts.recipes[*r].main() == *good && look.facts.recipes[*r].digs.is_none() && plant_for(look, home.town, *r).is_some())
                && !to_be_had(look, &home.towns, *good)
        })
        .collect();
    if could.is_empty() { return Vec::new(); }
    let any = could[eye.luck.why("something new").below(could.len() as u64) as usize];
    let dreams = dreamt_of(eye.all, look, &eye.mind, home.town);
    let weights: Vec<f64> = could.iter().map(|g| maths::sqrt(of(&dreams, *g))).collect();
    let wished = eye.luck.why("what people wish for").pick(&weights).map(|n| could[n]);
    std::iter::once(any).chain(wished.filter(|w| *w != any)).collect()
}

/// What is not to be had in a town for a way of making something: what goes into a run at no price
/// at all, and of each part of the plant what the nearest way of building it would want within a
/// season. For whoever asks why nothing is begun there.
pub fn lacks(look: &Look, town: TownId, recipe: RecipeId, build: BuildId) -> String {
    let facts = look.facts;
    let r = &facts.recipes[recipe];
    let name = |g: GoodId| facts.goods[g].name.clone();
    let run: Vec<String> = facts.begins_with(r).map(|x| x.0).filter(|g| cost::to_have(look, town, *g).is_none()).map(name).collect();
    let mut plant: Vec<String> = facts.builds[build]
        .parts
        .iter()
        .filter_map(|p| p.ways.iter().filter(|w| known(look, town, &w.knows)).map(|w| w.goods.iter().map(|g| g.0).filter(|g| cost::to_have(look, town, *g).is_none() || !cost::is_to_be_had(look, town, *g)).collect::<Vec<_>>()).min_by_key(Vec::len))
        .flatten()
        .map(name)
        .collect();
    plant.sort();
    plant.dedup();
    let list = |what: &str, goods: &[String]| if goods.is_empty() { String::new() } else { format!(" {what} {};", goods.join(", ")) };
    format!("Lacks{}{}", list("for a run", &run), list("for the plant", &plant)).trim_end_matches(';').to_string()
}

/// What goes into a run and costs most there, with what each of it comes to for a measure of the product and what it would come to in earnest:
/// for whoever asks why something is so dear.
pub fn dearest(look: &Look, town: TownId, recipe: RecipeId) -> String {
    let r = &look.facts.recipes[recipe];
    let Some(run) = run_of(look, town, recipe, 1.0, r.runs_a_year, None, None, look.given(&WAITING), 0.0, false) else { return String::new() };
    let mut all: Vec<(f64, f64, GoodId)> = run.takes.iter().filter_map(|(g, much)| { let each = much / r.makes[0].1; Some((each * cost::to_have(look, town, *g)?, each * look.board.costs[(town, *g)].earnest?.to_f64(), *g)) }).collect();
    all.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.2.cmp(&b.2)));
    all.iter().take(4).map(|(had, earnest, g)| format!("{} {had:.2} ({earnest:.2})", look.facts.goods[*g].name)).collect::<Vec<_>>().join(", ")
}

/// One way of being the first in a town to make something: with what along with it, by which way
/// of making, what a measure would cost in a plant of the smallest and of an ordinary size, and the
/// whole sum where it pays.
pub struct First {
    pub buyers: Buyers,
    pub recipe: RecipeId,
    pub each: [Option<f64>; 2],
    pub plan: Result<Prospect, Not>,
}

/// What somebody in a town would come to who thought of being the first to make a good there. The
/// same sums as a founder's, for whoever wants to know why there is none: the card of a good, and
/// `iso-run run --first`.
pub fn first(all: &Works, look: &Look, town: TownId, good: GoodId) -> Vec<First> {
    let Some(home) = Place::town(look, town) else { return Vec::new() };
    let key = look.board.towns[town].key;
    // Somebody who hopes neither more nor less than his sums say.
    let mind = temper(look, key).habit;
    let (coin, asks) = town_puts_in(look, town);
    let eye = Eye { all, look, mind, coin, asks: Some(asks), luck: look.luck(key, "who would be the first"), but: None, unheard: Vec::new(), hoped: Vec::new(), itself: look.given(&MAKES_ITSELF) as usize, far: false, alone: false };
    let ways: Vec<(RecipeId, BuildId)> = look.facts.find.made_by[good].iter().filter(|r| look.facts.recipes[**r].digs.is_none() && look.facts.recipes[**r].main() == good).filter_map(|r| plant_for(look, town, *r).map(|b| (*r, b))).collect();
    let mut out = Vec::new();
    for buyers in who_would(all, look, &mind, &home.towns, good) {
        for (recipe, build) in &ways {
            let r = &look.facts.recipes[*recipe];
            let sizes = look.facts.builds[*build].sizes;
            let each = |size: f64| run_of(look, town, *recipe, size, r.runs_a_year * size * look.given(&USE), None, None, mind.patience, home.river_kw, false).map(|x| x.each);
            let ordinary = 1.0f64.clamp(sizes[0].max(1e-6), sizes[1].max(sizes[0]).max(1e-6));
            out.push(First { recipe: *recipe, each: [each(sizes[0].max(1e-6)), each(ordinary)], plan: weighed(&eye, &home, &buyers, *recipe, *build), buyers: buyers.clone() });
        }
    }
    out
}
