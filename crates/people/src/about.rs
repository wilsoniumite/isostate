//! How people get about.
//!
//! They are out of the house on the way to somewhere for about an hour a day, and were when they had
//! only their feet. Some of these hours have a purpose that lies at a fixed distance: work, the
//! market, the school. What is left goes to kin and pleasure, and leads as far as it leads. So
//! when somebody buys a bicycle he is not home sooner. His way to work takes less of the hour,
//! and the rest of it takes him further.
//!
//! What comes of it stands on the board ([`board::About`]) and is felt elsewhere: `towns` reckon by it
//! what a kilometre further out is worth, `trade` who goes to another town, `works` from how far hands
//! come.

use crate::given::*;
use crate::group::Group;
use crate::town::{Ctx, Town};
use base::*;
use board::About;

pub(crate) fn of(ctx: &Ctx, town: &Town, groups: &[Group], ages: &[[u32; 2]; 20]) -> About {
    let Some(w) = ctx.kit.about else { return About::default() };
    let (want, aisle) = (&ctx.kit.wants[w], &town.shelf.aisles[w]);
    let walks = ctx.kit.walks;
    let heads: f64 = groups.iter().map(|g| g.heads() as f64).sum();
    let hours = heads * want.hours;
    if hours <= 0.0 { return About::default(); }
    // What they had of it is how much further than on foot they came, and takes so many hours of riding.
    let further: f64 = groups.iter().map(|g| g.sums.wants[w].had as f64).sum::<f64>() * 1000.0;
    let rides = (further / 1000.0 * aisle.hours).min(hours);
    let km = walks * hours + further;
    let kmh = km / hours;

    // What lies at a fixed distance comes first.
    let Some(line) = ctx.look.board.towns.get(town.id) else { return About::default() };
    let town_km = maths::sqrt(line.built_m2.max(0) as f64 / maths::PI) / 1000.0;
    let own = line.people as f64 / line.everybody().max(1) as f64;
    // From somewhere in a round town to somewhere else in it, by its streets.
    let across = 0.9 * town_km * ctx.given(&STREETS_WIND);
    let hands: f64 = groups.iter().map(|g| g.sums.able.hands as f64).sum();
    let to_work = 2.0 * cost::WORK_DAYS * hands * own * across;
    let to_market = 2.0 * (line.journeys * line.way_km).to_f64().0 + 2.0 * ctx.given(&SHOPS_A_YEAR) * line.people as f64 * across;
    // Those of five to fifteen, as far as they go.
    let pupils = ages[1..3].iter().map(|a| (a[0] + a[1]) as f64).sum::<f64>() * town.line.schooled as f64;
    let to_school = 2.0 * ctx.given(&SCHOOL_DAYS) * pupils * across.max(ctx.given(&VILLAGE_SCHOOL_KM));
    let bound = [to_work, to_market, to_school].map(|km| km / kmh);
    let sum: f64 = bound.iter().sum();
    // Whoever has further to go than the hours allow stays there, or goes less often.
    let fits = if sum > hours { hours / sum } else { 1.0 };
    let goes = bound.map(|h| h * fits / hours);
    About {
        kmh: kmh as f32,
        rides: (rides / hours) as f32,
        pays: (further / 1000.0 * aisle.more / km) as f32,
        km: ByYear::of(km / heads).kept(),
        owns: owns(ctx, groups, heads),
        goes: [goes[0] as f32, goes[1] as f32, goes[2] as f32, (1.0 - goes.iter().sum::<f64>()).max(0.0) as f32],
    }
}

/// What they have to ride in and to be seen in, by the head: motor cars, and what goes behind horses.
fn owns(ctx: &Ctx, groups: &[Group], heads: f64) -> [f32; 2] {
    if heads <= 0.0 { return [0.0; 2]; }
    let mut out = [0.0f64; 2];
    for store in groups.iter().filter_map(|g| g.store) {
        for &(good, by_beasts) in &ctx.kit.vehicles { out[by_beasts as usize] += ctx.look.books.has(store, good).to_f64(); }
    }
    out.map(|n| (n / heads) as f32)
}
