//! A new town in its first weeks beside the one its land came from: who lives there, what they
//! have to eat, to spend and to do, and what its market has to sell.

use super::Command;
use super::figures::short;
use super::names::{self, written};
use super::run;
use super::setup::{Setup, setup_help};
use base::*;
use board::LivesOn;
use facts::Ware;
use world::World;

pub(crate) const FOUNDING: Command = Command {
    name: "founding",
    short: "follows each town that is founded or given up through its first weeks",
    help: concat!(
        "
iso-run founding: lives a region until a market is founded in it, and then says every few days how
it goes in the new town and in the one that most of its land came from: people, the hungry, weeks
of food in the larders of those who live from the land and of the others, coin a head, how many
have work, ground of the families, what the farms have, and what the market sold and had to sell.
Of a market that is given up it follows the town that its people went to.

  iso-run founding --quick --number 7 --cut 120,160 --before 0 --to 1751-06

  --to DAY            stops before it (default 1752-01)
  --days N            how long each is followed (default 84)
  --every N           a line every N days (default 7)
  --most N            no more of them than this (default 3)
",
        setup_help!()
    ),
    run: |args| {
        let setup = Setup::from(args)?;
        let to = args.text("to")?.map(|t| names::day(&t)).transpose()?.unwrap_or(Day::of(calendar::FIRST_YEAR + 2, Month(0), 1));
        let (days, every, most): (i32, i32, usize) = (args.number("days", 84)?, args.number("every", 7)?, args.number("most", 3)?);
        args.done()?;
        let mut world = run::begin(&setup)?;
        let mut follows: Vec<Follows> = Vec::new();
        let (mut known, mut gone) = (world.board().towns.len(), 0);
        let mut old: Vec<Option<TownId>> = Vec::new();
        while world.today() + 1 < to {
            let sells = |w: &World| w.board().tracts.iter().map(|(_, t)| t.market).collect::<Vec<_>>();
            if old.is_empty() || world.today().0 % 7 == 0 { old = sells(&world); }
            world.day(&[]).map_err(|why| run::why_stopped(&why, &setup, world.board()))?;
            let day = world.today();
            let board = world.board();
            for id in (known..board.towns.len()).map(TownId::new) {
                let mother = land_from(&world, id, &old);
                let t = &board.towns[id];
                println!("\n{}  {} is founded ({:?}, {} km2) out of {}", written(day), t.name, t.what, n(t.area_km2 as f64), mother.map_or("nothing", |m| &board.towns[m].name));
                if follows.len() < most { follows.push(Follows { towns: std::iter::once(id).chain(mother).collect(), since: day }); }
            }
            known = board.towns.len();
            let ended: Vec<TownId> = board.towns.iter().filter(|(_, t)| t.gone.is_some()).map(|t| t.0).collect();
            if ended.len() > gone {
                for id in ended.iter().filter(|t| board.towns[**t].gone.is_some_and(|d| day - d <= 1)) {
                    println!("\n{}  {} is given up", written(day), board.towns[*id].name);
                    let at = board.towns[*id].middle;
                    let into = board.towns_alive().min_by(|a, b| a.1.middle.far(at).total_cmp(&b.1.middle.far(at))).map(|t| t.0);
                    if follows.len() < most { follows.push(Follows { towns: into.into_iter().collect(), since: day }); }
                }
                gone = ended.len();
            }
            for f in &follows {
                let on = day - f.since;
                if on > days || on % every != 0 && on > 2 { continue; }
                for (i, t) in f.towns.iter().enumerate() { line(&world, &setup, *t, on, i == 0); }
            }
            if !follows.is_empty() && follows.len() >= most && follows.iter().all(|f| day - f.since > days) { break; }
        }
        Ok(())
    },
};

fn n(x: f64) -> String { short(Some(x as f32)) }

struct Follows { towns: Vec<TownId>, since: Day }

/// The town in which the land under a new one sold some days ago.
fn land_from(world: &World, new: TownId, old: &[Option<TownId>]) -> Option<TownId> {
    let board = world.board();
    let at = board.towns[new].middle;
    let near = world.land().tract_at(at).and_then(|t| old.get(t.index()).copied().flatten());
    near.or_else(|| board.towns_alive().filter(|t| t.0 != new).min_by(|a, b| a.1.middle.far(at).total_cmp(&b.1.middle.far(at))).map(|t| t.0))
}

fn line(world: &World, setup: &Setup, town: TownId, on: i32, new: bool) {
    let (board, books, facts) = (world.board(), world.books(), &setup.facts);
    let on_table = world.food_in();
    let food = |store: StoreId| books.store(store).goods.iter().map(|(g, a)| on_table[g.index()] * a.to_f64()).sum::<f64>();
    let least = facts.want("food").map_or(1.0, |w| facts.wants[w].least) * 0.85 / rate::WEEKS_IN_YEAR;
    // Those who live from the land, those of its villages and the town, those who own.
    let mut rows = [[0.0f64; 9]; 3];
    for (id, g) in board.groups.iter().filter(|(_, g)| g.town == town && g.gone.is_none()) {
        let r = &mut rows[match g.lives_on { LivesOn::Land => 0, LivesOn::Shopwork | LivesOn::Office => 1, _ => 2 }];
        let heads = (g.women + g.men + g.children) as f64;
        r[0] += heads;
        r[1] += if g.hungry_months > 0.0 { heads } else { 0.0 };
        r[2] += books.stores_of(Party::Group(id)).into_iter().map(food).sum::<f64>();
        r[3] += g.coin.to_f64();
        r[4] += g.at_work as f64;
        r[5] += g.looking as f64;
        r[6] += board.holds(id).map_or(0.0, |h| h.ha as f64);
        r[7] += g.own_hours as f64;
        r[8] += g.income.iter().map(|x| x.to_f64().0).sum::<f64>() * heads;
    }
    let of = |r: &[f64; 9]| {
        let heads = r[0].max(1.0);
        format!("{:>6.0} hungry {:>5.0} larder {:>5.1} w coin {:>6.2} work {:>5.0} looking {:>5.0} own {:>6.0} ha {:>6.0} h earns {:>5.2}", r[0], r[1], r[2] / heads / least, r[3] / heads, r[4], r[5], r[6], r[7], r[8] / heads)
    };
    let farms = Party::Farms(town);
    let (coin, barn) = (books.purses_of(farms).into_iter().map(|p| books.coin(p).to_f64()).sum::<f64>(), books.stores_of(farms).into_iter().map(food).sum::<f64>());
    let hands = world.thinks(farms).into_iter().find(|(k, _)| k == "hands").map_or(0.0, |x| x.1);
    let living = board.living.get(town);
    let all = rows.iter().map(|r| r[0]).sum::<f64>().max(1.0);
    println!("{} {:>3}  {:<16} {:>6.0} people, hungry {}, died {} in a month; farms have {} pounds, {:.1} weeks for all, {} hands", if new { "NEW" } else { "old" }, on, board.towns[town].name, all, living.map_or(0, |l| l.hungry), living.map_or(0.0, |l| l.died.0.round()), n(coin), barn / all / least, n(hands));
    for (who, r) in ["land", "bench", "owners"].iter().zip(&rows) { if r[0] > 0.0 { println!("         {who:<7}{}", of(r)); } }
    // What there is to eat at the market, and what was asked for in vain.
    let (mut sold, mut lacks, mut offered, mut kinds, mut others) = (0.0, 0.0, 0.0, 0, 0);
    for (g, x) in facts.goods.iter() {
        let Some(l) = board.wares.row(town).get(facts.ware(Ware::Good(g)).index()) else { continue };
        if on_table[g.index()] <= 0.0 || x.serves.is_empty() {
            others += (l.sold.is_some() || l.offered.is_some()) as usize;
            continue;
        }
        kinds += (l.offered.is_some()) as usize;
        sold += l.sold.to_f64().0 * on_table[g.index()];
        lacks += l.lacking().to_f64().0 * on_table[g.index()];
        offered += l.offered.to_f64().0 * on_table[g.index()];
    }
    let weeks = |x: f64| x / all / least;
    let carter = board.carters.get(town).is_some_and(|c| c.purse.is_some());
    let shops = books.stores().filter(|(_, s)| s.town == town && matches!(s.owner, Party::Merchant(_) | Party::Firm(_))).count();
    println!("         market  food sold in a month {:.2} weeks for all, offered {:.2}, lacking {:.2}, {kinds} kinds of it; {others} other goods, {shops} dealers, carter {}", weeks(sold), weeks(offered), weeks(lacks), if carter { "yes" } else { "no" });
}
