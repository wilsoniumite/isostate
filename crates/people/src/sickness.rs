//! Sickness that goes from town to town, and the news of it and of hunger.
//!
//! Now and then a fever breaks out where many people live close together with bad water. It
//! lasts for some weeks, and travels as people and goods do: soon to a town a day away,
//! seldom over the mountains. Those who have lived through it are safe for some years, so
//! it burns out by itself.

use crate::given::*;
use crate::group::Group;
use crate::town::{Ctx, Out, Town};
use base::*;
use board::{Happening, Thing, What};

pub(crate) fn week(ctx: &Ctx, town: &mut Town, out: &mut Out) {
    let luck = ctx.luck(town.key, "fever");
    // Those who live in the streets. Whoever farms round the town comes on market days.
    let people = ctx.look.board.towns[town.id].people as f64;
    town.immune *= 1.0 - 7.0 / (365.0 * ctx.given(&IMMUNE_YEARS));
    let dirt = (1.0 - ctx.given(&CLEAN_SAVES) * town.clean) * town.times.crowding;
    if town.fever <= 0.0 {
        // The more people, the likelier that it begins among them.
        let crowd = town.crowd / (town.crowd + ctx.given(&CROWDED));
        let a_year = ctx.given(&FEVERS) * people / 10_000.0 * crowd * dirt * (1.0 - town.immune);
        if luck.nth(0).happens(a_year * 7.0 / 365.0) {
            town.fever = luck.nth(1).between(0.3, 1.0);
        } else {
            return;
        }
    }
    let first = town.immune < 0.3 && town.fever > 0.0;
    if first && luck.nth(2).happens(0.5) {
        out.tray.tell(Happening {
            day: ctx.day,
            what: What::Sickness,
            of: vec![Thing::Town(town.id)],
            at: Some(ctx.look.board.towns[town.id].middle),
            said: Said::new("people.sickness").with(Arg::Town(town.id)),
            because: Some(if town.clean < 0.3 {
                Said::new("people.sickness.water").with(Arg::Number(town.crowd, Unit::PerSquareKm))
            } else {
                Said::new("people.sickness.crowded").with(Arg::Number(town.crowd, Unit::PerSquareKm))
            }),
            weight: (town.fever * people / 5000.0) as f32,
        });
    }
    // On the road. A town three hours away meets it within weeks.
    if let Some(routes) = ctx.look.board.routes.get(town.id) {
        for (id, route) in routes.people.iter() {
            let (Some(route), Some(face)) = (route, ctx.faces.get(id.index())) else { continue };
            if id == town.id || !face.alive || face.fever > 0.0 || route.hours > 200.0 {
                continue;
            }
            let near = maths::exp(-(route.hours as f64) / 12.0);
            let likely = ctx.given(&FEVER_TRAVELS) * town.fever * near * (face.people / (face.people + 5000.0));
            if luck.nth(100 + id.0 as i64).happens(likely) {
                out.fevers.push((id, town.fever * 0.9));
            }
        }
    }
    // It finds fewer every week who have not had it.
    town.immune = (town.immune + 0.12 * town.fever * dirt.max(0.2)).min(1.0);
    town.fever *= 1.0 - town.immune * 0.6;
    if town.fever < 0.03 {
        town.fever = 0.0;
    }
}

/// Tells of hunger when it begins in a town, with what is short.
pub(crate) fn hunger_news(ctx: &Ctx, town: &mut Town, groups: &[Group], out: &mut Out) {
    let hungry = town.face.hungry;
    if hungry < ctx.given(&HUNGER_TOLD) * 0.5 {
        town.hungry_since = None;
        return;
    }
    if hungry < ctx.given(&HUNGER_TOLD) || town.hungry_since.is_some() {
        return;
    }
    town.hungry_since = Some(ctx.day);
    let people: f64 = groups.iter().map(|g| g.heads() as f64).sum();
    // Was it that food was dear, or that there was no pay to buy it with?
    let because = ctx.kit.food.and_then(|w| {
        let dearest = ctx.kit.wants[w]
            .goods
            .iter()
            .map(|h| ctx.kit.goods[*h as usize].ware)
            .filter_map(|ware| {
                let line = &ctx.look.board.wares[(town.id, ware)];
                let (now, slow) = (line.price?.to_f64(), line.slow?.to_f64());
                (slow > 0.0 && line.sold.is_some()).then_some((ware, now / slow, line.sold.to_f64() * now))
            })
            .max_by(|a, b| a.2.total_cmp(&b.2));
        match dearest {
            Some((ware, times, _)) if times > 1.25 => Some(Said::new("people.hunger.dear").with(Arg::Ware(ware)).with(Arg::Number(times, Unit::Ratio))),
            Some(_) => {
                let able: f64 = groups.iter().map(|g| (g.able.own + g.able.other) as f64).sum();
                let free: f64 = groups.iter().map(|g| (g.free()[0] + g.free()[1]) as f64).sum();
                (able > 0.0 && free / able > 0.15).then(|| Said::new("people.hunger.no_work").with(Arg::Number(free / able, Unit::Share)))
            }
            None => Some(Said::new("people.hunger.no_food")),
        }
    });
    out.tray.tell(Happening {
        day: ctx.day,
        what: What::Hunger,
        of: vec![Thing::Town(town.id)],
        at: Some(ctx.look.board.towns[town.id].middle),
        said: Said::new("people.hunger").with(Arg::Town(town.id)).with(Arg::Number(hungry * people, Unit::Count)),
        because,
        weight: (hungry * people / 500.0) as f32,
    });
}
