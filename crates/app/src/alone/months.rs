//! Every town in every month as one line of a table, for whoever wants to hold young towns against old ones: its people and
//! the hungry among them by how they live, whose the coin is, what the farms took in and paid and for what, whom they hire, what
//! bread costs there and what it would cost if somebody brought it.

use super::Command;
use super::args::Args;
use super::dearth::{bread, moves};
use super::run::{begin, why_stopped};
use super::setup::{Setup, setup_help};
use base::*;
use board::LivesOn;
use books::Why;
use facts::Ware;
use std::collections::BTreeMap;
use std::fmt::Write as _;
use world::World;

pub(crate) const MONTHS: Command = Command {
    name: "months",
    short: "a line for every town in every month: people, hunger, coin, the account of its farms, work and bread",
    help: concat!(
        "
iso-run months: lives a region and writes a table with a line for every town at the end of every month: how old it is, its people
and the hungry among them by how they live, whose the coin is that lies there, what its farms were paid and what they paid in the
month and for what, whom they hire and in vain, what a million kilocalories of bread cost and what they would cost if somebody
brought them. Whoever wants to know how much of the hunger sits in young towns adds up its lines.

  iso-run months --quick --number 5 --cut 120,160 --before 0 --luck 2 --to 1756 --out D:/x/five-2.csv

  --to YEAR           lives until the end of the year before it (default 1752)
  --out FILE          where the table goes
  --flows FILE        a second table: all coin that went from hand to hand in each month, by who paid whom in which town, and for what.
                      Of a payment out of a merchant's purse nobody can say in which town that lies, but for what he buys
  --moves FILE        a third table: every piece of land that sells in another town from some day on, with the hands that it asks for, those who live on
                      it, the village next to it and where that sells, and how far it is to both markets
",
        setup_help!()
    ),
    run,
};

/// The account of the farms of a town, by what it was for.
const HEADS: [&str; 16] = [
    "in_sold_people", "in_sold_merchants", "in_sold_others", "in_trust", "in_rent", "in_lent", "in_moved", "in_other", "out_wages", "out_rent_here", "out_rent_away", "out_tax", "out_goods", "out_moved", "out_debt", "out_other",
];

/// Those who live from the land, those of the benches and shops, and those who own.
fn kind(l: LivesOn) -> usize { match l { LivesOn::Land => 0, LivesOn::Shopwork | LivesOn::Office => 1, _ => 2 } }

fn run(args: &mut Args) -> Result<(), String> {
    let setup = Setup::from(args)?;
    let to: i32 = args.number("to", 1752)?;
    let out = args.text("out")?.ok_or("--out FILE is missing")?;
    let flows = args.text("flows")?;
    let moves_to = args.text("moves")?;
    args.done()?;
    let mut world = begin(&setup)?;
    // The counts of a year by the goals, as every life has them, beside the table.
    let mut counts = super::counted::Counts::begin(&world, Some(std::path::PathBuf::from(&out).with_extension("vitals.csv")));
    let food: Vec<f64> = world.eaten_at_home().iter().zip(world.food_in()).map(|(home, table)| if *home > 0.0 { table } else { 0.0 }).collect();
    let last = super::names::day(&to.to_string()).unwrap_or(Day(0));
    let mut sheet = String::from("day,year,month,town,name,founded,age,what,streets,country,area_km2,villages");
    for w in ["heads", "hungry", "thin", "coin", "work", "looking", "ha", "own_h", "larder"] { for k in ["land", "bench", "owners"] { let _ = write!(sheet, ",{w}_{k}"); } }
    sheet.push_str(",penniless,coin_farms,coin_merchants,coin_works,coin_council,coin_projects,desks,farmed_ha,plough_ha,farm_hands,kept,outlay,rent,land_rent,let_ha,farm_food,hired_h,unmet_h,wage,bread,brought,brought_from,food_came,food_went,food_lies,died,came,left,good_life,rooms,rooms_empty,lane_rooms,lane_rooms_empty,leased,lease_pays,room_street,room_lane,room_lane_sold,room_lane_unmet,living_cost,reaped,reaped_own,herds,herds_own,sown,fed_own,turned_ha,turned_t,tended,meant,stand,left_bare,wait,small_kept,small_hands,small_need,small_seed,small_sows,seed_eaten,small_has,small_eats,small_wish,small_open,small_owned,roofless,farm_rooms");
    for h in HEADS { let _ = write!(sheet, ",{h}"); }
    sheet.push('\n');
    let mut account: BTreeMap<TownId, [f64; HEADS.len()]> = BTreeMap::new();
    let mut coins: BTreeMap<Flow, f64> = BTreeMap::new();
    let mut second = String::from("year,month,from,from_town,to,to_town,why,coin\n");
    let mut third = String::from("day,year,month,tract,from,to,new,ended,farmed_ha,hands,board,counted,on_farms,own,village,village_km,village_sells,km_from,km_to\n");
    let mut known = world.board().towns.len();
    let mut first = true;
    while world.today() + 1 < last {
        // What was counted last night of every piece of land: who lives on it by the work in its fields, and who in the houses there.
        let counted = on_the_land(&world);
        let sold: Vec<Option<TownId>> = (0..world.board().tracts.len()).map(|t| world.sells_in(TractId::new(t))).collect();
        let done = world.day(&[]).map_err(|why| why_stopped(&why, &setup, world.board()))?;
        counts.evening(&world, done.happenings);
        if world.board().towns.len() > known { begins(&world, known, &counted, &sold); known = world.board().towns.len(); }
        if moves_to.is_some() { gone_over(&world, &counted, &sold, &mut third); }
        note(&world, &mut account);
        if flows.is_some() { flow(&world, &mut coins); }
        let today = world.today();
        if std::mem::take(&mut first) { by_distance(&world); }
        if (today + 1).date().day != 1 { continue; }
        let name = |t: Option<TownId>| t.map_or("", |t| world.board().towns[t].name.as_str());
        for ((from, a, to, b, why), coin) in std::mem::take(&mut coins) { let _ = writeln!(second, "{},{},{from},{},{to},{},{why},{coin:.2}", today.date().year, today.date().month.0 + 1, name(a), name(b)); }
        month(&world, &food, &mut account, &mut sheet);
        if today.is_year_end() {
            std::fs::write(&out, &sheet).map_err(|e| format!("{out}: {e}"))?;
            for (f, table) in [(&flows, &second), (&moves_to, &third)] { if let Some(f) = f { std::fs::write(f, table).map_err(|e| format!("{f}: {e}"))?; } }
            println!("{}", today.date().year);
            by_distance(&world);
        }
    }
    std::fs::write(&out, &sheet).map_err(|e| format!("{out}: {e}"))
}

/// Of each tract: hands that its fields ask for, heads that the board has on it, and heads counted in the lanes of its villages, on the farms round them
/// and without a roof; and rooms in those lanes.
fn on_the_land(world: &World) -> Vec<[f64; 6]> {
    let board = world.board();
    let mut out = vec![[0.0; 6]; board.tracts.len()];
    for (id, t) in board.tracts.iter() { out[id.index()][0] = t.hands as f64; }
    for (id, l) in board.live.iter() { if let Some(o) = out.get_mut(id.index()) { o[1] = (l[0] + l[1]) as f64; } }
    for (_, v) in board.villages_alive() { if let Some(o) = out.get_mut(v.tract.index()) { (o[2], o[3], o[4]) = (o[2] + v.people as f64, o[3] + v.on_farms as f64, o[4] + v.roofless as f64); } }
    for (_, s) in world.land().streets.iter().filter(|(_, s)| s.gone.is_none()) {
        let Some(at) = s.line.at(s.line.length_m() / 2.0).and_then(|m| world.land().tract_at(m.0)) else { continue };
        if let Some(o) = out.get_mut(at.index()) { o[5] += s.houses.iter().map(|h| world.facts().builds[h.build].rooms * h.count as f64).sum::<f64>(); }
    }
    out
}

/// How far from its market the land lies that asks for hands, and how far those live who are counted there.
fn by_distance(world: &World) {
    const KM: [f64; 6] = [3.0, 6.0, 12.0, 20.0, 35.0, f64::INFINITY];
    let (board, land) = (world.board(), world.land());
    let mut rings = [[0.0f64; 9]; KM.len()];
    for (n, c) in on_the_land(world).iter().enumerate() {
        let id = TractId::new(n);
        let Some(town) = world.sells_in(id).and_then(|t| board.towns.get(t)) else { continue };
        let km = town.middle.far(land.tracts[id].middle) / 1000.0;
        let ring = &mut rings[KM.iter().position(|k| km < *k).unwrap_or(KM.len() - 1)];
        let ha = land.tracts[id].farmed_m2() as f64 / 1.0e4;
        let alone = board.villages.iter().filter(|(_, v)| v.gone.is_none()).map(|(_, v)| v.at.far(land.tracts[id].middle)).fold(f64::INFINITY, f64::min) > 2400.0;
        for (a, b) in ring.iter_mut().zip([ha, c[0], c[1], c[2], c[3], c[4], c[5], ha * board.tracts.get(id).map_or(0.0, |t| t.own as f64), if alone { c[0] } else { 0.0 }]) { *a += b; }
    }
    println!("{}: by kilometres to the market as the crow flies: hectares farmed, hands asked for, heads by the board | counted in the lanes, on the farms, without a roof | rooms in the lanes and streets; in the hands of families, and of the hands asked for those with no village next to them", super::names::written(world.today()));
    for (km, r) in KM.iter().zip(&rings) { println!("    under {km:>4} km {:>9.0} {:>8.0} {:>8.0} | {:>8.0} {:>8.0} {:>6.0} | {:>8.0}   counted to board {:.2}; families {:.2}, no village {:.2}", r[0], r[1], r[2], r[3], r[4], r[5], r[6], (r[3] + r[4] + r[5]) / r[2].max(1.0), r[7] / r[0].max(1.0), r[8] / r[1].max(1.0)); }
    for (id, t) in board.towns_alive() { if let Some(c) = board.cabins.get(id).and_then(|c| c.first()) { println!("      {:<14} {:.0} households work fields {:.0} km from the next village; the first cabin takes {:.0} hours and has {:.1} rooms", t.name, c.far_homes, c.far_km, c.hours, c.rooms); } }
}

/// A market has begun: what came to it, and what stayed in the towns it was taken from.
fn begins(world: &World, known: usize, counted: &[[f64; 6]], sold: &[Option<TownId>]) {
    let board = world.board();
    for id in (known..board.towns.len()).map(TownId::new) {
        let (mut new, mut old): ([f64; 6], BTreeMap<TownId, [f64; 6]>) = ([0.0; 6], BTreeMap::new());
        for (n, c) in counted.iter().enumerate() {
            let comes = world.sells_in(TractId::new(n)) == Some(id);
            if let Some(t) = sold.get(n).copied().flatten() { for (a, b) in old.entry(t).or_default().iter_mut().zip(c) { *a += b; } }
            if comes { for (a, b) in new.iter_mut().zip(c) { *a += b; } }
        }
        let say = |x: &[f64; 6]| format!("fields ask for {:.0} hands, the board has {:.0} heads there; counted in the lanes {:.0}, on the farms {:.0}, without a roof {:.0}; rooms in the lanes and streets {:.0}", x[0], x[1], x[2], x[3], x[4], x[5]);
        println!("{} {} begins: {}", super::names::written(world.today()), board.towns[id].name, say(&new));
        for (t, x) in &old { println!("      the land of {} the day before: {}", board.towns[*t].name, say(x)); }
    }
}

/// Land that sells in another town since today: what it is, and where the village next to it sells.
fn gone_over(world: &World, counted: &[[f64; 6]], sold: &[Option<TownId>], table: &mut String) {
    let (board, land) = (world.board(), world.land());
    for (n, was) in sold.iter().enumerate() {
        let id = TractId::new(n);
        let (Some(from), Some(to)) = (*was, world.sells_in(id)) else { continue };
        if from == to { continue; }
        let at = land.tracts[id].middle;
        let village = board.villages.iter().filter(|(_, v)| v.gone.is_none()).min_by(|a, b| a.1.at.far(at).total_cmp(&b.1.at.far(at)));
        let km = |t: TownId| board.reach.get(id).and_then(|r| [(r.near, r.km), (r.next, r.next_km)].into_iter().find(|x| x.0.is_some_and(|x| x.0 == t))).map_or(String::new(), |x| format!("{:.1}", x.1));
        let farmed: f64 = land.tracts[id].held.iter().filter(|h| matches!(h.what, land::Use::Plough | land::Use::Meadow | land::Use::Pasture | land::Use::Orchard)).map(|h| h.m2 as f64 / 1.0e4).sum();
        let (c, date) = (&counted[n], world.today().date());
        let _ = writeln!(table, "{},{},{},{n},{},{},{},{},{farmed:.1},{:.2},{:.1},{:.0},{:.0},{:.3},{},{:.1},{},{},{}", world.today().0, date.year, date.month.0 + 1, from.0, to.0, (board.towns[to].founded >= world.today()) as u8, board.towns[from].gone.is_some() as u8, c[0], c[1], c[2], c[3],
            board.tracts.get(id).map_or(0.0, |t| t.own), village.map_or("", |v| v.1.name.as_str()), village.map_or(0.0, |v| v.1.at.far(at) / 1000.0), village.and_then(|v| v.1.town).map_or(String::new(), |t| t.0.to_string()), km(from), km(to));
    }
}

/// Who paid, in which town, whom, in which town, and for what.
type Flow = (&'static str, Option<TownId>, &'static str, Option<TownId>, String);

fn flow(world: &World, coins: &mut BTreeMap<Flow, f64>) {
    let (board, facts) = (world.board(), world.facts());
    let on_table = world.food_in();
    let home = |p: Party| -> Option<TownId> {
        match p {
            Party::Group(g) => board.groups.get(g).map(|g| g.town),
            Party::Farms(t) | Party::Council(t) => Some(t),
            Party::Works(w) => board.works.get(w).map(|w| w.town),
            Party::Firm(f) => board.firms.get(f).map(|f| f.home),
            Party::Project(p) => board.projects.get(p).map(|p| p.town),
            Party::Bank(b) => board.banks.get(b).map(|b| b.town),
            _ => None,
        }
    };
    let who = |p: Party| match p {
        Party::Group(g) => match board.groups.get(g).map_or(0, |g| kind(g.lives_on)) { 0 => "land", 1 => "bench", _ => "owners" },
        other => world::kind(other),
    };
    let mut add = |from: Party, a: Option<TownId>, to: Party, b: Option<TownId>, why: String, coin: Coin| if coin.is_some() { *coins.entry((who(from), a, who(to), b, why)).or_default() += coin.to_f64(); };
    for t in world.sold_today() {
        let Ware::Good(g) = facts.wares[t.ware] else { continue };
        // In a town that has begun since the first day each good by its name.
        let named = if board.towns[t.town].founded > Day::FIRST { format!(".{}", facts.goods[g].name) } else { String::new() };
        add(t.buyer, Some(t.town), t.seller, Some(t.town), if on_table[g.index()] > 0.0 { format!("food{named}") } else { format!("goods{named}") }, t.coin - t.later);
        if t.later.is_some() && !named.is_empty() { add(t.buyer, Some(t.town), t.seller, Some(t.town), format!("(later){named}"), t.later); }
    }
    for r in world.paid_today() {
        if let Why::Bought(w) = r.why && matches!(facts.wares[w], Ware::Good(_)) { continue; }
        // A landlord who lives elsewhere has a purse here, out of which everything is sent home within the week.
        let there = home(r.to).or_else(|| world.books().get_purse(r.purse).map(|p| p.home));
        let why = match r.why { Why::Bought(w) => match facts.wares[w] { Ware::Hours(_) => "hours".to_string(), Ware::Room(_) => "room".to_string(), Ware::Ground(_) => "ground".to_string(), _ => "loan".to_string() }, other => format!("{other:?}").to_lowercase() };
        add(r.from, home(r.from), r.to, there, why, r.coin);
    }
}

fn note(world: &World, account: &mut BTreeMap<TownId, [f64; HEADS.len()]>) {
    let board = world.board();
    let mut add = |town: TownId, head: usize, coin: Coin| account.entry(town).or_default()[head] += coin.to_f64();
    for r in world.paid_today().iter().filter(|r| r.to != r.from) {
        if let Party::Farms(t) = r.to {
            add(t, match (r.why, r.from) {
                (Why::Bought(_), Party::Group(_)) => 0,
                (Why::Bought(_), Party::Merchant(_)) => 1,
                (Why::Bought(_), _) => 2,
                (Why::OnTrust, _) => 3,
                (Why::Rent, _) => 4,
                (Why::Lent, _) => 5,
                (Why::Moved | Why::Founded | Why::WoundUp, _) => 6,
                _ => 7,
            }, r.coin);
        }
        if let Party::Farms(t) = r.from {
            let here = match r.to { Party::Group(g) => board.groups.get(g).is_some_and(|g| g.town == t), _ => false };
            add(t, match r.why {
                Why::Wages => 8,
                Why::Rent if here => 9,
                Why::Rent => 10,
                Why::Tax => 11,
                Why::Bought(_) | Why::OnTrust => 12,
                Why::Moved | Why::Founded => 13,
                Why::Interest | Why::Repaid => 14,
                _ => 15,
            }, r.coin);
        }
    }
}

fn month(world: &World, food: &[f64], account: &mut BTreeMap<TownId, [f64; HEADS.len()]>, sheet: &mut String) {
    let (board, books, facts, today) = (world.board(), world.books(), world.facts(), world.today());
    let on_table = world.food_in();
    let mut coins: BTreeMap<TownId, [f64; 6]> = BTreeMap::new();
    for (_, p) in books.purses().filter(|(_, p)| !p.closed) {
        let c = coins.entry(p.home).or_default();
        let at = match p.owner { Party::Farms(_) => 0, Party::Merchant(_) => 1, Party::Works(_) | Party::Firm(_) => 2, Party::Council(_) => 3, Party::Project(_) => 4, _ => continue };
        c[at] += p.coin.to_f64();
        if at == 1 { c[5] += 1.0; }
    }
    let mut plough: BTreeMap<TownId, f64> = BTreeMap::new();
    for (id, t) in board.tracts.iter() {
        if let Some(m) = t.market { *plough.entry(m).or_default() += world.land().tracts[id].held.iter().filter(|h| h.what == land::Use::Plough).map(|h| h.m2 as f64 / 1.0e4).sum::<f64>(); }
    }
    let mut folk: BTreeMap<TownId, ([[f64; 3]; 9], Vec<(f64, f64)>)> = BTreeMap::new();
    for (id, g) in board.groups_alive() {
        let (f, purses) = folk.entry(g.town).or_default();
        let (k, n, hungry) = (kind(g.lives_on), f64::from(g.women + g.men + g.children), g.hungry_months > 0.0);
        let thin = hungry && world.thinks(Party::Group(id)).iter().any(|t| t.0 == "body" && t.1 < 0.8);
        let larder: f64 = books.stores_of(Party::Group(id)).into_iter().flat_map(|s| books.store(s).goods.iter()).map(|(g, a)| on_table[g.index()] * a.to_f64()).sum();
        let is = |x: bool| if x { n } else { 0.0 };
        for (row, x) in f.iter_mut().zip([n, is(hungry), is(thin), g.coin.to_f64(), g.at_work as f64, g.looking as f64, board.holds(id).map_or(0.0, |h| h.ha as f64), g.own_hours as f64, larder]) { row[k] += x; }
        if hungry { purses.push((n, g.coin.to_f64())); }
    }
    for (id, t) in board.towns_alive() {
        let Some((f, purses)) = folk.get(&id) else { continue };
        let heads: f64 = f[0].iter().sum();
        let needs = heads * 0.6 / rate::YEAR;
        let b = bread(world, food, needs, id);
        let m = moves(world, food, id, needs);
        let lowest = b.here.iter().map(|h| h.1).chain(b.brought.iter().map(|b| b.3)).fold(f64::INFINITY, f64::min);
        let penniless: f64 = if lowest.is_finite() { purses.iter().filter(|(n, coin)| *coin < n * 0.6 * rate::WEEK_IN_YEARS * lowest).map(|p| p.0).sum() } else { 0.0 };
        let c = coins.get(&id).copied().unwrap_or_default();
        let farms = Party::Farms(id);
        let of: BTreeMap<String, f64> = world.thinks(farms).into_iter().collect();
        let says = |k: &str| of.get(k).copied().unwrap_or(0.0);
        let barn: f64 = books.stores_of(farms).into_iter().flat_map(|s| books.store(s).goods.iter()).map(|(g, a)| on_table[g.index()] * a.to_f64()).sum();
        let hand = facts.trade("farmhand").map(|h| board.wares[(id, facts.ware(Ware::Hours(h)))]);
        let hand = |of: &dyn Fn(&board::WareLine) -> f64| hand.as_ref().map_or(0.0, of);
        let living = board.living.get(id);
        let date = today.date();
        let _ = write!(sheet, "{},{},{},{},{},{},{:.2},{:?},{},{},{:.0},{}", today.0, date.year, date.month.0 + 1, id.0, t.name, t.founded.0, today.years_since(t.founded), t.what, t.people, t.country, t.area_km2, t.villages);
        for row in f { for x in row { let _ = write!(sheet, ",{x:.1}"); } }
        let _ = write!(sheet, ",{penniless:.0},{:.0},{:.0},{:.0},{:.0},{:.0},{:.0},{:.0},{:.0},{:.0},{:.3},{:.1},{:.3},{:.3},{:.0},{barn:.1}", c[0], c[1], c[2], c[3], c[4], c[5], says("farmed_ha"), plough.get(&id).copied().unwrap_or(0.0), says("hands"), says("kept"), says("outlay"), says("rent"), says("land_rent"), says("let_ha"));
        let _ = write!(sheet, ",{:.0},{:.0},{:.5}", hand(&|h| h.sold.to_f64().0), hand(&|h| h.unmet.to_f64().0), hand(&|h| h.price.or(h.slow).map_or(0.0, |p| p.to_f64())));
        let _ = write!(sheet, ",{},{},{}", b.here.map_or(String::new(), |h| format!("{:.3}", h.1)), b.brought.map_or(String::new(), |b| format!("{:.3}", b.3)), b.brought.map_or("", |b| &board.towns[b.1].name));
        let _ = write!(sheet, ",{:.2},{:.2},{:.1},{:.0},{:.0},{:.0},{:.4}", m[0], m[1], m[2], living.map_or(0.0, |l| l.died.0), living.map_or(0.0, |l| l.came.0), living.map_or(0.0, |l| l.left.0), living.map_or(0.0, |l| l.good_life));
        let room = |k: facts::RoomKind| &board.wares[(id, facts.ware(Ware::Room(k)))];
        let price = |l: &board::WareLine| l.price.or(l.slow).map_or(0.0, |p| p.to_f64());
        let (street, lane) = (room(facts::RoomKind::Home), room(facts::RoomKind::Lane));
        let _ = write!(sheet, ",{},{},{},{},{:.0},{:.1},{:.4},{:.4},{:.0},{:.0},{:.3}", t.rooms, t.rooms_empty, t.lane_rooms, t.lane_rooms_empty, t.on_lease.0, t.on_lease.1, price(street), price(lane), lane.sold.to_f64().0, lane.unmet.to_f64().0, 0.0);
        // Counted since the first day, in million kilocalories: what was cut, what came of the beasts, what was sown and what the families' beasts had.
        let sum = |first: &str| of.iter().filter(|(k, _)| k.starts_with(first)).map(|x| *x.1).sum::<f64>();
        let kcal = |first: &str| of.iter().filter_map(|(k, x)| Some(on_table[facts.good(k.strip_prefix(first)?)?.index()] * x)).sum::<f64>();
        let tended = of.iter().filter(|(k, _)| k.starts_with("turned.tended.")).map(|(k, x)| x * of.get(&k.replace("tended", "ha")).copied().unwrap_or(0.0)).sum::<f64>();
        for x in [kcal("account.reaped."), kcal("account.reaped.own."), kcal("account.herds."), kcal("account.herds.own."), kcal("account.sown.stacks.") + kcal("account.sown.store."), kcal("account.bin."), sum("turned.ha."), sum("turned.tonnes."), tended] { let _ = write!(sheet, ",{x:.1}"); }
        for x in [says("fields.meant"), says("fields.stand"), says("fields.left"), says("fields.wait"), says("small.care"), says("small.hands"), sum("small.need."), says("small.seed"), says("small.sows"), says("small.seed_eaten"), kcal("small.has."), says("small.eats"), says("small.wish"), says("small.open"), says("small.owned")] { let _ = write!(sheet, ",{x:.3}"); }
        let _ = write!(sheet, ",{:.0},{:.0}", living.map_or(0.0, |l| l.roofless as f64), board.farm_homes.get(id).map_or(0.0, |h| h.rooms as f64));
        for x in account.get(&id).copied().unwrap_or_default() { let _ = write!(sheet, ",{x:.2}"); }
        sheet.push('\n');
    }
    account.clear();
}
