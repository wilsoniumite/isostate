//! What becomes of what was bought: eaten, burnt, worn out. Once a week for each group.
//!
//! Things that last stay in the group's store and wear away a little every week, so a
//! street does not buy all its chairs again in one year. What they give counts towards
//! their want before anything is eaten or burnt. What spoils within days was enjoyed when
//! it was bought (see `hear` in `lib.rs`) and is only counted here.

use crate::TAG_USE;
use crate::given::*;
use crate::group::Group;
use crate::kit::Gate;
use crate::purse;
use crate::shelf::closed_to;
use crate::town::{Ctx, Town};
use base::*;
use board::Tray;
use books::{BookAct, Why};


pub(crate) fn week(ctx: &Ctx, town: &Town, g: &mut Group, tray: &mut Tray) {
    let Some(store) = g.store else { return };
    let kit = ctx.kit;
    // A stove, a pipe and a wire serve a house.
    let homes = g.hearths().max(1e-6);

    // What is there for the household itself, beside what lies on its bench.
    let mut stock = vec![0.0f64; kit.goods.len()];
    // And what lies there for the bench and could be eaten.
    let mut at_bench: Vec<(usize, f64)> = Vec::new();
    let worked = g.worked();
    // Of two hundred things that a home could have, the forty that it has, in their order.
    let mut there: Vec<usize> = Vec::new();
    for &(good, amount) in &ctx.look.books.store(store).goods {
        if let Some(h) = kit.place(good) {
            there.push(h);
            let benched = g.benched_of(&worked, good, amount.to_f64());
            // A night's spoiling comes before anything can be taken out again.
            stock[h] = ((amount.to_f64() - benched) * (1.0 - kit.goods[h].spoils)).max(0.0) * 0.999;
            if benched > 0.0 && kit.goods[h].eaten { at_bench.push((h, benched * (1.0 - kit.goods[h].spoils) * 0.999)); }
        }
    }
    // Milk from their own cow they drink day by day ([`crate::own::fresh`]).
    for &h in &kit.milk { stock[h] = 0.0; }

    open_gates(ctx, town, g, &stock, homes);
    pay_for_pipes(ctx, town, g, homes, tray);

    // How far the lamps have current and the horses hay.
    let mut taken = vec![0.0f64; kit.goods.len()];
    let mut need = vec![0.0f64; kit.slots.len()];
    // What all of it together is worth for what these things give.
    let mut worth = vec![0.0f64; kit.slots.len()];
    for (h, k) in there.iter().map(|h| (*h, &kit.goods[*h])) {
        if stock[h] > 0.0 && k.lasts > 0.0 {
            for &(slot, much) in &k.uses {
                need[slot as usize] += stock[h] * much;
                worth[slot as usize] += stock[h] * much * town.shelf.bears(ctx, g, h, slot);
            }
        }
    }
    for (n, slot) in g.sums.slots.iter_mut().enumerate() {
        let h = kit.slots[n] as usize;
        slot.need = need[n] as f32;
        slot.bears = if need[n] > 0.0 { (worth[n] / need[n]) as f32 } else { 0.0 };
        let wanted = need[n] * rate::WEEK_IN_YEARS;
        if wanted > 0.0 {
            let there = if kit.goods[h].fresh { 0.0 } else { (stock[h] - taken[h]).max(0.0).min((wanted - slot.got as f64).max(0.0)) };
            taken[h] += there;
            Group::glide(&mut slot.fed, ((slot.got as f64 + there) / wanted).min(1.0), 4.0);
            slot.got = (slot.got as f64 - wanted).max(0.0) as f32;
        } else {
            // Nothing runs on it yet. Whoever thinks of buying a lamp looks at the shop.
            slot.fed = town.shelf.offers[h].sure as f32;
            slot.got = 0.0;
        }
    }

    // Units a year that things in the house give, and the hours they save.
    let mut from_things = vec![0.0f64; kit.wants.len()];
    let mut spared = std::mem::take(&mut g.sums.helped) as f64 / rate::WEEK_IN_YEARS;
    for (h, k) in there.iter().map(|h| (*h, &kit.goods[*h])) {
        if k.lasts <= 0.0 || stock[h] <= 0.0 {
            continue;
        }
        let fed = k.uses.iter().fold(1.0, |f, &(slot, _)| f64::min(f, g.sums.slots[slot as usize].fed as f64));
        for &(w, much) in &k.serves {
            from_things[w] += stock[h] * much * fed;
            if k.spares && Some(w) == kit.home_things {
                spared += stock[h] * much * fed;
            }
        }
        taken[h] += stock[h] * (rate::WEEK_IN_YEARS / k.lasts).min(1.0);
    }

    crate::cures::week(ctx, g, &stock, &mut taken);

    let fill = crate::own::fill(ctx, g);
    // What is used up, and for which want it was bought.
    let used_up: Vec<(usize, usize, f64)> = there.iter().filter(|h| kit.goods[**h].lasts <= 0.0).filter_map(|h| town.shelf.main(kit, *h).map(|(w, much)| (*h, w, much))).collect();
    // What is left of each want is eaten, burnt or worn, as far as it is there.
    let mut had = vec![0.0f64; kit.wants.len()];
    let mut keeps_alive = 0.0;
    // Bread comes last: by then it is known what the bacon and the beer have filled.
    let last = |w: &usize| Some(*w) == kit.food;
    let order = (0..kit.wants.len()).filter(|w| !last(w)).chain((0..kit.wants.len()).filter(last));
    for (w, want) in order.map(|w| (w, &kit.wants[w])) {
        let season = town.shelf.aisles.get(w).map_or(1.0, |a| a.season);
        let now = &mut g.sums.wants[w];
        // Whatever the plan was, nobody goes short of the least while it lies in the house;
        // and where there is no shop to plan by, people live on what they have.
        let open = town.shelf.aisles.get(w).is_some_and(|a| a.open());
        let least = want.least * now.heads as f64 * if open { 1.0 } else { ctx.given(&PLAIN_LIVING) };
        let least = if Some(w) == kit.food && g.sums.own.food > 0.0 { least.max(fill * g.sums.own.food as f64) } else { least };
        if last(&w) { keeps_alive = least * season * rate::WEEK_IN_YEARS; }
        let plan = f64::max(now.plan as f64, least) * season * rate::WEEK_IN_YEARS;
        let given = from_things[w] * rate::WEEK_IN_YEARS;
        // What has come of it this week with things that were eaten for another want.
        let along = if last(&w) { had[w] } else { 0.0 };
        let fresh = (now.fresh as f64).min((plan - given - along).max(0.0));
        // A month of a school of music is not enjoyed in one evening: the rest carries over.
        // What was bought of milk and meat beyond what is eaten this week is gone.
        if Some(w) == kit.food { let all = now.fresh as f64; base::toll::note("fresh", g.id.0, || vec![all, all - fresh]); }
        now.fresh = if Some(w) == kit.food { 0.0 } else { (now.fresh as f64 - fresh) as f32 };
        let left = (plan - given - along - fresh).max(0.0);
        let there: f64 = used_up.iter().filter(|x| x.1 == w).map(|&(h, _, much)| (stock[h] - taken[h]).max(0.0) * much).sum();
        let share = if there > 0.0 { (left / there).min(1.0) } else { 0.0 };
        if share > 0.0 {
            for &(h, ..) in used_up.iter().filter(|x| x.1 == w) {
                let k = &kit.goods[h];
                let much = (stock[h] - taken[h]).max(0.0) * share;
                taken[h] += much;
                for &(b, n) in &k.serves {
                    if b != w {
                        had[b] += much * n;
                    }
                    if k.spares && Some(b) == kit.home_things {
                        spared += much * n / rate::WEEK_IN_YEARS;
                    }
                }
            }
        }
        had[w] += given + fresh + there * share;
    }
    // Nobody starves beside a flitch of bacon that was meant for Sundays: what is bought because it is liked
    // fills as well, and where there is too little bread it is eaten for that. Nor beside the flour that was to be baked
    // for others: when nothing else is left the bench goes without.
    if let Some(food) = kit.food.filter(|f| had[*f] < keeps_alive) {
        let beside: Vec<(usize, f64)> = kit.wants[food].goods.iter().map(|h| *h as usize).filter(|h| kit.goods[*h].lasts <= 0.0).filter_map(|h| Some((h, kit.goods[h].serves.iter().find(|s| s.0 == food)?.1))).collect();
        let there: f64 = beside.iter().map(|(h, n)| (stock[*h] - taken[*h]).max(0.0) * n).sum();
        let share = if there > 0.0 { ((keeps_alive - had[food]) / there).min(1.0) } else { 0.0 };
        for (h, _) in beside {
            let much = (stock[h] - taken[h]).max(0.0) * share;
            taken[h] += much;
            for &(b, n) in &kit.goods[h].serves {
                had[b] += much * n;
                if kit.goods[h].spares && Some(b) == kit.home_things { spared += much * n / rate::WEEK_IN_YEARS; }
            }
        }
        let fills = |h: usize| kit.goods[h].serves.iter().find(|s| s.0 == food).map_or(0.0, |s| s.1);
        let there: f64 = at_bench.iter().map(|(h, much)| much * fills(*h)).sum();
        let share = if there > 0.0 { ((keeps_alive - had[food]) / there).clamp(0.0, 1.0) } else { 0.0 };
        for (h, much) in at_bench.iter().filter(|_| share > 0.0) {
            taken[*h] += much * share;
            had[food] += much * share * fills(*h);
        }
    }
    // A roof is had while one lives under it. Nobody buys it by the week.
    if let Some(room) = kit.room { had[room] = g.sums.rooms as f64 * rate::WEEK_IN_YEARS; }
    // And a fire under the sky warms nobody.
    if let Some(warmth) = kit.warmth { had[warmth] *= g.roofed(); }
    // A walk in the park, a Sunday in church and a borrowed book cost those nothing who live in the
    // town itself, and some of what they would have bought they do without.
    if let Some(p) = kit.pleasure {
        let in_town = g.means.inside as f64;
        g.sums.wants[p].free = (town.treats * in_town * g.sums.wants[p].heads as f64) as f32;
    }
    for (had, now) in had.iter_mut().zip(&g.sums.wants) { *had += now.free as f64 * rate::WEEK_IN_YEARS; }
    // Little is burnt in July and much in January, and neither says whether anybody was cold: that is asked beside what the season wants, on the mean of the year like
    // the plan. Held against the plan as it was burnt, everybody was short of wood in summer, and nobody ever in winter.
    if let Some(warmth) = kit.warmth { had[warmth] /= town.shelf.aisles.get(warmth).map_or(1.0, |a| a.season).max(1e-3); }
    for (w, now) in g.sums.wants.iter_mut().enumerate() {
        Group::glide(&mut now.had, had[w] / rate::WEEK_IN_YEARS, 6.0);
    }
    purse::comes_along(ctx, town, g);
    // Each unit of such things gives some hours back, a day; and corn that is ground at home
    // takes some.
    let grinds: f64 = there.iter().map(|h| (&kit.goods[*h], taken[*h])).filter(|(k, _)| k.by_hand > 0.0).map(|(k, n)| k.by_hand * n).sum();
    // Where the village has no well, somebody goes to the brook.
    let out = 1.0 - g.means.inside as f64;
    let fetches = town.no_well * out * g.hearths() * ctx.given(&cost::FETCHES_HOURS);
    Group::glide(&mut g.sums.spared, spared * ctx.given(&HOURS_BACK) / rate::YEAR - grinds / 7.0 - fetches, 6.0);
    // What of it came off their own ground they live on as on a wage. The corn that they had for a wage this week lies in the same larder and stands
    // among the wages already ([`crate::purse::promises`]).
    if g.sums.own.food > 0.0 && ctx.look.board.holds(g.id).is_some() {
        let own = g.sums.own.food as f64;
        let ate = there.iter().map(|h| (&kit.goods[*h], taken[*h])).filter(|(k, n)| k.grown && k.lasts <= 0.0 && *n > 0.0).map(|(k, n)| (k.good, n * own));
        crate::own::eaten(ctx, g, ate, purse::paid_in_corn(ctx, g));
    }

    if let Some(food) = kit.food {
        let least = kit.wants[food].least * purse::mouths(g);
        let eaten = had[food] / rate::WEEK_IN_YEARS / least.max(1e-9);
        // A body lives on what it ate over some weeks, and not on today's dinner.
        Group::glide(&mut g.means.body, eaten, ctx.given(&BODY_WEEKS));
        if (g.means.body as f64) < ctx.given(&HUNGRY_UNDER) {
            g.means.hungry_months += 1.0 / rate::WEEKS_IN_MONTH as f32;
        } else {
            g.means.hungry_months = 0.0;
        }
    }

    // Each by itself. A run does as much as its scarcest thing allows, and when the milk was gone the whole
    // table was cleared with the bread still on it: families were full from what nobody had taken out of the
    // larder, two thirds of all their food, and so nobody bought it again.
    for (h, k) in there.iter().map(|h| (*h, &kit.goods[*h])) {
        let much = Amount::from_f64(taken[h]);
        if much.is_none() { continue; }
        let why = if k.lasts <= 0.0 && k.serves.iter().any(|(w, _)| Some(*w) == kit.food) {
            Why::Eaten
        } else if k.burns {
            Why::Burnt
        } else {
            Why::UsedUp
        };
        tray.book(g.party(), TAG_USE, BookAct::Run { store, takes: vec![(k.good, much)], gives: Vec::new(), why, rest: books::Rest::Usual });
    }
}

/// The share of a day's work that somebody can do on what he has eaten. A body that has only the
/// least lies down early; from a quarter more nobody notices it.
pub(crate) fn fit(ctx: &Ctx, g: &Group) -> f64 {
    let (fed, tired) = (g.means.body as f64, ctx.given(&TIRED));
    if fed >= 1.0 { maths::lerp(tired, 1.0, ((fed - 1.0) / (ctx.given(&RESTED) - 1.0).max(1e-3)).min(1.0)) } else { tired * ((fed - 0.5) / 0.5).max(0.0) }
}

/// How well somebody is fed as sicknesses see it, beside the least: what fills him, and more if there
/// is meat, milk and fruit in it than if it is bread alone.
pub(crate) fn nourished(ctx: &Ctx, g: &Group) -> f64 {
    let table = ctx.kit.table.map_or(0.0, |w| g.sums.wants[w].had as f64 / (g.sums.wants[w].heads as f64).max(1e-6));
    let good = table / (table + ctx.given(&GOOD_TABLE).max(1e-6));
    g.means.body as f64 * (1.0 + ctx.given(&TABLE_HELPS) * (2.0 * good - 1.0).max(-0.5))
}

/// What stood in the larders of the low streets when the river came in is spoiled, and of all homes
/// of the town each group has its share of those: whoever has little has it on the ground floor.
pub(crate) fn wet_larders(ctx: &Ctx, town: TownId, groups: &[Group], tray: &mut Tray) {
    let look = &ctx.look;
    let rooms = |s: StreetId| look.land.streets[s].houses.iter().map(|h| look.facts.builds[h.build].rooms * h.count as f64).sum::<f64>();
    for f in look.board.floods.iter().filter(|f| f.is_just_over(ctx.day) && !f.held) {
        let low: f64 = cost::low_streets(look, f.reach, f.peak_m as f64)
            .into_iter()
            .filter(|l| l.town == Some(town) && look.board.walled(f.reach, l.along_m, l.left) < f.peak_m)
            .map(|l| rooms(l.what) * l.deep_m.min(1.0))
            .sum();
        let all = look.board.towns.get(town).map_or(0.0, |t| t.rooms as f64);
        if low <= 0.0 || all <= 0.0 { continue; }
        for g in groups {
            let Some(store) = g.store else { continue };
            let share = (low / all).min(1.0) * ctx.given(&LARDER_WET);
            let eaten = |good: GoodId| ctx.kit.place(good).is_some_and(|h| ctx.kit.goods[h].lasts <= 0.0 && ctx.kit.goods[h].serves.iter().any(|(w, _)| Some(*w) == ctx.kit.food));
            let takes: Vec<(GoodId, Amount)> = look.books.store(store).goods.iter().filter(|(good, _)| eaten(*good)).map(|(good, a)| (*good, a.share(share))).filter(|x| x.1.is_some()).collect();
            if !takes.is_empty() { tray.book(g.party(), TAG_USE, BookAct::Run { store, takes, gives: Vec::new(), why: Why::Spoiled, rest: books::Rest::Usual }); }
        }
    }
}

/// Of the homes of a group, the share before whose door the pipe or the wire for a good lies, and
/// the share of those that would give so much a year for being joined. None for what nobody has
/// to lay in a street.
fn led_to(ctx: &Ctx, town: &Town, g: &Group, good: GoodId) -> Option<(f64, f64)> {
    let build = ctx.look.facts.goods[good].laid_as?;
    let Some(led) = ctx.look.board.led(town.id, build) else { return Some((0.0, 0.0)) };
    let out = 1.0 - g.means.inside as f64;
    let reach = led.reach[0] as f64 * (1.0 - out) + led.reach[1] as f64 * out;
    Some((reach.min(1.0), cost::would_join(&ctx.look, ByYear::of(g.yearly() / g.hearths().max(1e-6)), led.charge.to_f64())))
}

/// What a group pays this week for being joined: by the home and by the pipe, to whoever owns it.
fn pay_for_pipes(ctx: &Ctx, town: &Town, g: &Group, homes: f64, tray: &mut Tray) {
    let Some(from) = g.purse else { return };
    // A home is joined once to a pipe, whatever comes through it: where the town's gas has given way to another by now, as many are joined as have that.
    let mut joined: Vec<(BuildId, f64)> = Vec::new();
    for (gate, part) in ctx.kit.gates.iter().zip(&g.habits.gates) {
        let Gate::Joined(h) = *gate else { continue };
        let Some(build) = ctx.look.facts.goods[ctx.kit.goods[h as usize].good].laid_as else { continue };
        match joined.iter_mut().find(|j| j.0 == build) { Some(j) => j.1 = j.1.max(*part as f64), None => joined.push((build, *part as f64)) }
    }
    for (build, part) in joined.into_iter().filter(|j| j.1 > 0.0) {
        let Some(led) = ctx.look.board.led(town.id, build).filter(|l| l.charge.is_some()) else { continue };
        let books = ctx.look.books;
        let to = books.purses_of(led.owner).into_iter().filter(|p| !books.purse(*p).closed).max_by_key(|p| (books.purse(*p).home == town.id, std::cmp::Reverse(*p)));
        let coin = Coin::from_f64(homes * part * led.charge.to_f64().0 * rate::WEEK_IN_YEARS);
        if let Some(to) = to && coin.is_some() { tray.book(g.party(), TAG_USE, BookAct::Pay { from, to, most: coin, why: Why::Toll }); }
    }
}

/// A fuel wants its stove and a lamp its wire. A stove is bought like any other thing; a
/// pipe or a wire is led into more homes every month once something comes through it, into
/// those of the better off first.
fn open_gates(ctx: &Ctx, town: &Town, g: &mut Group, stock: &[f64], homes: f64) {
    let kit = ctx.kit;
    for (n, gate) in kit.gates.iter().enumerate() {
        match *gate {
            Gate::Own(h) => g.habits.gates[n] = (stock[h as usize] / homes).min(1.0) as f32,
            Gate::Joined(h) => {
                // Only where it lies before the door, and only those who would pay for being joined.
                let lies = led_to(ctx, town, g, kit.goods[h as usize].good);
                let flows = town.shelf.offers[h as usize].sure > 0.0 && lies.is_none_or(|l| l.0 > 0.0);
                let years = if flows { ctx.given(&JOINS_YEARS) } else { ctx.given(&UNJOINS_YEARS) };
                let to = if flows { lies.map_or(g.wealthy(), |(reach, pays)| g.wealthy() * reach * pays) } else { 0.0 };
                if to > g.habits.gates[n] as f64 || !flows {
                    Group::glide(&mut g.habits.gates[n], to, years * rate::WEEKS_IN_YEAR);
                }
            }
        }
    }
    for w in 0..kit.wants.len() {
        let (miss, miss_least, dear) = closed_to(kit, &town.shelf, |gates| g.open_for(gates), w);
        let now = &mut g.sums.wants[w];
        (now.miss, now.miss_least, now.dear) = (miss as f32, miss_least as f32, dear as f32);
    }
}
