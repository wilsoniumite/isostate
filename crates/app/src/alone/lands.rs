//! Each land of a region by itself, where the sea parts it into several: what its ground is used for and
//! what of it lies wild, by what its people live, what ground and work fetch there, what is built, and
//! who and what goes over the water. For the worlds with two shores ([`super::worlds`]), and for any other.

use super::Command;
use super::edits::Edits;
use super::names::written;
use super::run;
use super::setup::{Setup, setup_help};
use base::*;
use board::{LivesOn, ProjectWhat, WorksState};
use facts::Ware;
use land::Use;
use std::collections::BTreeMap;
use std::fmt::Write;
use world::World;

pub(crate) const LANDS: Command = Command {
    name: "lands",
    short: "lives a region and says of each land in it how its people live, and who crosses the sea",
    help: concat!(
        "
iso-run lands: begins a region and lives it, and prints for each land that the sea parts from the others what its
ground is used for, by what its people live, rents, wages and incomes, works and what was laid out on them, ideas in
use, and who and what goes over the sea.

  iso-run lands --world two_shores --to 1770 --every 5 --out two_shores.csv

  --to YEAR           lives until the end of the year before it (default 1751)
  --every N           prints only every Nth year; the sheet has them all (default 1)
  --out FILE          writes a sheet, one row for each land and year
  --first             only the first evening: how the ground lies, and how full each land is
  --edits FILE        changes made on the way
",
        setup_help!()
    ),
    run: |args| {
        let setup = Setup::from(args)?;
        let (to, every): (i32, i32) = (args.number("to", 1751)?, args.number("every", 1)?);
        let (out, first) = (args.text("out")?, args.flag("first"));
        let edits = Edits::from(args)?;
        args.done()?;
        let mut world = run::begin(&setup)?;
        let mut lands = Lands::of(&world);
        lands.how_full(&world, &setup);
        if first { return Ok(()); }
        let mut sheet = String::from("year,land");
        for h in HEADS { let _ = write!(sheet, ",{}", h.0); }
        sheet.push('\n');
        let mut last: Vec<Vec<f64>> = Vec::new();
        lands.tell(&world, world.today().year(), true, &mut sheet, &mut last);
        let end = Day::of(to, Month(0), 1);
        while world.today() + 1 < end {
            let day = world.today() + 1;
            let today = edits.on(day, &world);
            let done = world.day(&today).map_err(|why| run::why_stopped(&why, &setup, world.board()))?;
            if done.month_end { lands.month(&world); }
            if day.is_year_end() {
                lands.tell(&world, day.year(), (day.year() + 1) % every.max(1) == 0 || day + 1 >= end, &mut sheet, &mut last);
                // What a run that is broken off has seen so far is not lost.
                if let Some(file) = &out { std::fs::write(file, &sheet).map_err(|e| format!("{file}: {e}"))?; }
            }
        }
        Ok(())
    },
};

/// The columns: what they are called, and what is told of them once at the foot.
const HEADS: [(&str, &str); 37] = [
    ("people", "everybody whose market lies on this land, and whoever lives in its country"),
    ("in_towns", "share of them who live in the streets of a town"),
    ("off_land", "share of the people who live off the land"),
    ("shop", "share who live by the pay of a shop or a works"),
    ("works_hands", "hands at work in works with a gate of their own"),
    ("small_hands", "hands at work in small shops"),
    ("works", "works with a gate of their own that run"),
    ("into_works", "pounds laid out on works in the year"),
    ("into_houses", "pounds laid out on houses"),
    ("into_ways", "pounds laid out on roads, quays, canals and the like"),
    ("ideas_known", "ideas that came since 1750 and that some town here knows"),
    ("ideas_used", "those of them by which somebody works"),
    ("done_new", "share of the work that such ideas could do that is done by them"),
    ("farmed_ha", "hectares under the plough, the scythe, the beasts and planted trees"),
    ("ploughed_ha", "those under the plough"),
    ("wild_ha", "hectares that lie wild"),
    ("wild_feeds", "people whom the wild ground would feed if it were held, as in an old country"),
    ("fed", "people whom all of the land would feed so"),
    ("rent_ha", "pounds a year that a hectare of farmed ground is worth to whoever holds it"),
    ("wage_h", "pence for an hour of a labourer"),
    ("real_wage", "what a labourer's day buys, beside the whole country in the first year"),
    ("land_head", "pounds a year for each head that lives off the land"),
    ("shop_head", "pounds a year for each head that lives by a shop or a works"),
    ("rents_head", "pounds a year for each head that lives on what it owns"),
    ("ha_home", "hectares held by each home that lives off the land"),
    ("own_ha_home", "those of them that are its own"),
    ("no_work", "hours a working day for which nobody has a use, for each grown person"),
    ("hungry", "share who eat clearly less than they need"),
    ("roofless", "share without a roof"),
    ("born", "births in the year for a thousand people"),
    ("died", "deaths in the year for a thousand people"),
    ("kin_over", "people of this land who live on another, or from there who live here, within a generation"),
    ("went_over", "people who went to live in a town on another land in the last month or so"),
    ("ha_over", "hectares farmed on other land by people whose market is here"),
    ("goods_over", "tonnes a year that go over the sea to or from other lands"),
    ("coin_over", "pounds' worth of them"),
    ("sails_days", "days of the cheapest way from a town here to one on another land"),
];

struct Lands {
    /// A spot on each, by which it is found again when tracts have been split, and what it is called.
    of: Vec<(Spot, String)>,
    /// Pounds laid out until last month on whatever is being built, and by land for works, houses and ways since the year began.
    spent: BTreeMap<ProjectId, f64>,
    laid_out: Vec<[f64; 3]>,
}

impl Lands {
    fn of(world: &World) -> Lands {
        let land = world.land();
        let isle = land.lands();
        let mut m2: BTreeMap<TractId, i64> = BTreeMap::new();
        for (id, t) in land.in_use() { if let Some(l) = isle[id.index()] { *m2.entry(l).or_default() += t.area_m2; } }
        let whole: i64 = m2.values().sum();
        let mut large: Vec<(TractId, i64)> = m2.into_iter().filter(|l| l.1 * 20 > whole).collect();
        let lives = |l: TractId| -> f64 { world.board().live.iter().filter(|(id, _)| isle[id.index()] == Some(l)).map(|(_, n)| (n[0] + n[1]) as f64).sum() };
        large.sort_by(|a, b| lives(b.0).total_cmp(&lives(a.0)).then(b.1.cmp(&a.1)));
        let of: Vec<(Spot, String)> = large.iter().enumerate().map(|(n, l)| (land.tracts[l.0].middle, if n == 0 { "old".to_string() } else if lives(l.0) < 1.0 { "empty".to_string() } else { format!("land {}", n + 1) })).collect();
        // Of a country that was fetched all that was ever built stands on the board.
        let spent = world.board().projects.iter().map(|(id, p)| (id, p.spent.to_f64())).collect();
        Lands { spent, laid_out: vec![[0.0; 3]; of.len() + 1], of }
    }

    /// By tract: which of the lands it is part of, the islands last. None for water.
    fn by_tract(&self, world: &World) -> Vec<Option<usize>> {
        let isle = world.land().lands();
        let names: Vec<Option<TractId>> = self.of.iter().map(|l| world.land().tract_at(l.0).and_then(|t| isle[t.index()])).collect();
        isle.iter().map(|i| i.map(|i| names.iter().position(|n| *n == Some(i)).unwrap_or(names.len()))).collect()
    }

    /// By town. One that stands on the last metres of a quay is on the land nearest to it.
    fn by_town(&self, world: &World, by_tract: &[Option<usize>]) -> Vec<usize> {
        let land = world.land();
        let on = |at: Spot| land.tract_at(at).and_then(|t| by_tract[t.index()]).or_else(|| {
            land.in_use().filter(|(id, _)| by_tract[id.index()].is_some()).min_by(|a, b| a.1.middle.far(at).total_cmp(&b.1.middle.far(at)).then(a.0.cmp(&b.0))).and_then(|t| by_tract[t.0.index()])
        });
        world.board().towns.iter().map(|(_, t)| on(t.middle).unwrap_or(self.of.len())).collect()
    }

    /// What was laid out on what is being built, month by month. What is finished stays on the board with what it cost.
    fn month(&mut self, world: &World) {
        let towns = self.by_town(world, &self.by_tract(world));
        for (id, p) in world.board().projects.iter() {
            // A company enters the bill of each of its lines as its own when that is ready, and the line has told of it.
            if p.for_whom == Party::Project(id) { continue; }
            let kind = match p.what {
                ProjectWhat::Plant { .. } | ProjectWhat::Bore { .. } | ProjectWhat::Dam { .. } => 0,
                ProjectWhat::Homes { .. } | ProjectWhat::Farmhouse { .. } => 1,
                ProjectWhat::Way { .. } => 2,
                ProjectWhat::Public { .. } | ProjectWhat::Ground { .. } | ProjectWhat::Net { .. } => continue,
            };
            let now = p.spent.to_f64();
            let was = self.spent.insert(id, now).unwrap_or(0.0);
            self.laid_out[towns[p.town.index()]][kind] += (now - was).max(0.0);
        }
    }

    fn name(&self, n: usize) -> &str { self.of.get(n).map_or("islands", |l| &l.1) }

    /// How the ground of each land lies, the best of it first, and whom what lies wild would feed.
    fn how_full(&self, world: &World, setup: &Setup) {
        let (land, board) = (world.land(), world.board());
        let by_tract = self.by_tract(world);
        let feeds = world::almanac::feeds_by_tract(land, world.facts());
        println!("How the ground lies on {}. Of each land the tracts are put in the order of how many people a square kilometre feeds,", written(world.today()));
        println!("and parted into four parts, each of which would feed a quarter of all; the last line is ground that feeds nobody.");
        for n in 0..=self.of.len() {
            let mut list: Vec<(f64, TractId)> = land.in_use().filter(|(id, _)| by_tract[id.index()] == Some(n)).map(|(id, t)| (feeds[id.index()] / (t.area_m2 as f64 / 1.0e6).max(1e-6), id)).collect();
            if list.is_empty() { continue; }
            list.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
            let whole: f64 = list.iter().map(|x| feeds[x.1.index()]).sum();
            let km2: f64 = list.iter().map(|x| land.tracts[x.1].area_m2 as f64 / 1.0e6).sum();
            let lives: f64 = list.iter().filter_map(|x| board.live.get(x.1)).map(|l| (l[0] + l[1]) as f64).sum::<f64>();
            println!("\n{}: {km2:.0} km², would feed {whole:.0} people when all of it is held; {lives:.0} live in its country", self.name(n));
            if n < self.of.len() {
                let round = list.iter().fold(land.tracts[list[0].1].edge.bounds(), |b, x| { let o = land.tracts[x.1].edge.bounds(); geo::Bounds { lo: Spot::new(b.lo.x.min(o.lo.x), b.lo.y.min(o.lo.y)), hi: Spot::new(b.hi.x.max(o.hi.x), b.hi.y.max(o.hi.y)) } });
                let (middle, km) = (setup.region.to_way(round.lo.toward(round.hi, 0.5), setup.planet.settings.radius_km).lat_lon(), |a: i32, b: i32| (b as f64 - a as f64) / geo::CM_IN_M / 1000.0);
                println!("  alone it lies in --region {:.2},{:.2},{:.0},{:.0}", middle.lat, middle.lon, km(round.lo.x, round.hi.x) + 4.0, km(round.lo.y, round.hi.y));
            }
            println!("  {:<18} {:>7} {:>7} {:>8} {:>8} {:>8} {:>8} {:>8} {:>8} {:>12} {:>14}", "part", "km2", "feeds", "plough", "grass", "common", "wood", "other", "wild", "nobody's", "wild would feed");
            let (mut so_far, mut part) = (0.0, [[0.0f64; 9]; 5]);
            for (_, id) in &list {
                let (t, f) = (&land.tracts[*id], feeds[id.index()]);
                let q = if f <= 0.0 { 4 } else { ((so_far / whole.max(1e-9) * 4.0) as usize).min(3) };
                so_far += f;
                let r = &mut part[q];
                r[0] += t.area_m2 as f64;
                r[1] += f;
                for h in &t.held {
                    let k = match h.what { Use::Plough => 2, Use::Meadow | Use::Pasture => 3, Use::Common => 4, Use::Wood | Use::Planted | Use::Orchard => 5, Use::Wild | Use::Idle => 7, _ => 6 };
                    r[k] += h.m2 as f64;
                    if h.holder == Party::Nobody { r[8] += h.m2 as f64; }
                }
            }
            for (q, r) in part.iter().enumerate().filter(|r| r.1[0] > 0.0) {
                let of = |x: f64| format!("{:.0}%", 100.0 * x / r[0]);
                println!("  {:<18} {:>7.0} {:>7.0} {:>8} {:>8} {:>8} {:>8} {:>8} {:>8} {:>12} {:>14.0}", ["best quarter", "second", "third", "poorest", "feeds nobody"][q], r[0] / 1.0e6, r[1] / (r[0] / 1.0e6), of(r[2]), of(r[3]), of(r[4]), of(r[5]), of(r[6]), of(r[7]), of(r[8]), r[1] * r[7] / r[0]);
            }
        }
    }

    /// How far it is from each land to the others, what a place on a ship costs and what those have in their purses who would go: by
    /// the rates on the board, as `fields` reckons it for whoever takes in ground over there.
    fn passages(&self, world: &World) {
        let (board, facts) = (world.board(), world.facts());
        let by_tract = self.by_tract(world);
        let town_on = self.by_town(world, &by_tract);
        let Some(rate) = facts.way_kinds.iter().find(|(_, k)| k.medium == facts::Medium::Sea && k.metre.is_empty()).and_then(|k| board.rates.by_kind.get(k.0)) else { return };
        let mut near: BTreeMap<(usize, usize), (f32, TownId)> = BTreeMap::new();
        for (id, r) in board.reach.iter() {
            let (Some((town, _)), Some(n)) = (r.near, by_tract[id.index()]) else { continue };
            let from = town_on[town.index()];
            if from == n || n >= self.of.len() || from >= self.of.len() { continue; }
            let best = near.entry((from, n)).or_insert((f32::INFINITY, town));
            if r.km < best.0 { *best = (r.km, town); }
        }
        for ((from, to), (km, town)) in near {
            let hour = facts.trade("labourer").and_then(|t| { let l = &board.wares[(town, facts.ware(Ware::Hours(t)))]; l.price.or(l.going).or(l.slow) }).map_or(0.0, |p| p.to_f64()) * world.givens().get(&cost::given::HOUR_RIDING);
            let (coin, heads) = board.groups.iter().filter(|g| g.1.gone.is_none() && g.1.town == town && g.1.lives_on == LivesOn::Land).fold((0.0, 0.0), |a, (_, g)| (a.0 + g.coin.to_f64(), a.1 + (g.women + g.men + g.children) as f64));
            println!("  from {} to {}, the nearest landing: {km:.0} km from the market of {} as a ship has to go, {:.0} hours at sea; {:.2} pounds a head, and those who live off the land there have {:.2} pounds a head",
                self.name(from), self.name(to), board.towns[town].name, km as f64 * rate.hours_km, km as f64 * rate.person(hour) + rate.hours_load * hour, coin / f64::max(heads, 1.0));
        }
    }

    fn tell(&mut self, world: &World, year: i32, print: bool, sheet: &mut String, last: &mut Vec<Vec<f64>>) {
        let rows = self.figures(world);
        for (n, row) in rows.iter().enumerate() {
            let _ = write!(sheet, "{year},{}", self.name(n));
            for x in row { let _ = write!(sheet, ",{}", if x.is_finite() { format!("{:.5}", x) } else { String::new() }); }
            sheet.push('\n');
        }
        for l in &mut self.laid_out { *l = [0.0; 3]; }
        if print {
            if last.is_empty() {
                println!("\nWhat the figures are");
                for (name, what) in HEADS { println!("  {name:<12} {what}"); }
            }
            println!("\n{}", if year < calendar::FIRST_YEAR { "On the first evening".to_string() } else { format!("At the end of {year}") });
            println!("  {:<12}{}", "", (0..rows.len()).map(|n| format!("{:>14}", self.name(n))).collect::<String>());
            for (k, h) in HEADS.iter().enumerate() { println!("  {:<12}{}", h.0, rows.iter().map(|r| format!("{:>14}", number(r[k]))).collect::<String>()); }
            *last = rows;
            self.grows(world);
            self.passages(world);
        }
    }

    /// What stands on the fields of each land, whose they are and what grazes there, and what of it goes over the sea.
    fn grows(&self, world: &World) {
        let (land, board, facts) = (world.land(), world.board(), world.facts());
        let by_tract = self.by_tract(world);
        let town_on = self.by_town(world, &by_tract);
        let most = |list: BTreeMap<&str, f64>, many: usize| { let mut list: Vec<(&str, f64)> = list.into_iter().filter(|x| x.1 >= 0.5).collect(); list.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(b.0))); if list.is_empty() { "nothing".to_string() } else { list.iter().take(many).map(|(n, x)| format!("{n} {x:.0}")).collect::<Vec<_>>().join(", ") } };
        for n in 0..self.of.len() {
            let (mut crops, mut herds): (BTreeMap<&str, f64>, BTreeMap<&str, f64>) = Default::default();
            let (mut own, mut all, mut hands) = (0.0, 0.0, 0.0);
            for (id, t) in board.tracts.iter().filter(|(id, _)| by_tract.get(id.index()).copied().flatten() == Some(n)) {
                for (c, ha) in &t.crops { *crops.entry(&facts.crops[*c].name).or_default() += *ha as f64; }
                for (h, heads) in &t.herds { *herds.entry(&facts.herds[*h].name).or_default() += *heads as f64; }
                let farmed: f64 = land.tracts[id].held.iter().filter(|h| matches!(h.what, Use::Plough | Use::Meadow | Use::Pasture | Use::Orchard | Use::Common)).map(|h| h.m2 as f64 / 1.0e4).sum();
                (own, all, hands) = (own + farmed * t.own as f64, all + farmed, hands + t.hands as f64);
            }
            if all < 0.5 { continue; }
            println!("  {}: {:.0} in 100 of what is farmed is held by families for themselves; {hands:.0} hands at work there. Hectares: {}. Beasts: {}", self.name(n), 100.0 * own / all, most(crops, 10), most(herds, 6));
            let mut sent: BTreeMap<&str, f64> = BTreeMap::new();
            for f in board.flows.iter().filter(|f| town_on[f.from.index()] == n && town_on[f.to.index()] != n) { *sent.entry(&facts.goods[f.good].name).or_default() += f.coin.to_f64().0 * 12.0; }
            println!("    sent over the sea to other markets, pounds a year at last month's pace: {}", most(sent, 8));
        }
    }

    fn figures(&self, world: &World) -> Vec<Vec<f64>> {
        let (land, board, facts) = (world.land(), world.board(), world.facts());
        let by_tract = self.by_tract(world);
        let town_on = self.by_town(world, &by_tract);
        let feeds = world::almanac::feeds_by_tract(land, facts);
        let many = self.of.len() + 1;
        // Everything is summed by name first, and what is a share or a mean is made of that at the end.
        let mut all: Vec<BTreeMap<&str, f64>> = vec![BTreeMap::new(); many];
        let mut add = |n: usize, what: &'static str, x: f64| *all[n].entry(what).or_default() += x;
        for (id, t) in land.in_use() {
            let Some(n) = by_tract[id.index()] else { continue };
            let (f, km2) = (feeds[id.index()], t.area_m2 as f64);
            let mut farmed = 0.0;
            for h in &t.held {
                let ha = h.m2 as f64 / 1.0e4;
                match h.what {
                    Use::Plough => { add(n, "plough", ha); farmed += ha; }
                    Use::Meadow | Use::Pasture | Use::Orchard | Use::Common | Use::Planted => farmed += ha,
                    Use::Wild | Use::Idle => { add(n, "wild", ha); add(n, "wild_feeds", f * h.m2 as f64 / km2.max(1.0)); }
                    _ => {}
                }
            }
            add(n, "farmed", farmed);
            add(n, "fed", f);
            if let Some(l) = board.live.get(id) { add(n, "country", (l[0] + l[1]) as f64); }
            let Some(line) = board.tracts.get(id) else { continue };
            add(n, "rent", line.rent.to_f64().0 * farmed);
            if let Some(m) = line.market && town_on[m.index()] != n { add(town_on[m.index()], "ha_over", farmed); }
        }
        // Days of the shortest way from each land to another.
        let mut sails = vec![f64::INFINITY; many];
        let labourer = facts.trade("labourer").map(|t| facts.ware(Ware::Hours(t)));
        for (id, t) in board.towns_alive() {
            let n = town_on[id.index()];
            let heads = t.everybody() as f64;
            add(n, "streets", t.people as f64);
            add(n, "heads", heads);
            let Some(l) = board.living.get(id) else { continue };
            for (what, x) in [("hungry", l.hungry as f64), ("roofless", l.roofless as f64), ("real_wage", l.real_wage as f64 * heads), ("born", l.in_a_year[0].to_f64().0), ("died", l.in_a_year[1].to_f64().0)] { add(n, what, x); }
            for (to, k) in &l.kin { if town_on[to.index()] != n { add(n, "kin_over", *k as f64); } }
            for (to, k) in &l.moved_to { if town_on[to.index()] != n { add(n, "went_over", k.to_f64().0); } }
            if let Some(line) = labourer.and_then(|w| (id.index() < board.wares.rows()).then(|| &board.wares[(id, w)])) && let Some(p) = line.price.or(line.going).or(line.slow) { add(n, "wage", p.to_f64() * 240.0 * heads); add(n, "waged", heads); }
            for (to, r) in board.routes.get(id).into_iter().flat_map(|r| r.people.iter()).filter_map(|(to, r)| Some((to, r.as_ref()?))) {
                if town_on[to.index()] != n && board.towns.get(to).is_some_and(|t| t.gone.is_none()) { sails[n] = sails[n].min(r.hours as f64 / 24.0); }
            }
        }
        for (id, g) in board.groups.iter().filter(|g| g.1.gone.is_none()) {
            let n = town_on[g.town.index()];
            let heads = (g.women + g.men + g.children) as f64;
            let has = g.income.iter().map(|x| x.0).sum::<f32>() as f64 * heads;
            add(n, "lives", heads);
            add(n, "grown", (g.women + g.men) as f64);
            add(n, "spare", g.spare_hours as f64);
            let (people, income) = match g.lives_on { LivesOn::Land => ("on_land", "land_has"), LivesOn::Shopwork => ("on_shop", "shop_has"), LivesOn::Property => ("on_rent", "rent_has"), _ => continue };
            add(n, people, heads);
            add(n, income, has);
            if g.lives_on == LivesOn::Land { add(n, "land_homes", g.hearths as f64); if let Some(h) = board.holds(id) { add(n, "holds", h.ha as f64); add(n, "owns", h.owned as f64); } }
        }
        for w in board.works.rows().iter().filter(|w| matches!(w.state, WorksState::Running | WorksState::Slack)) {
            let n = town_on[w.town.index()];
            if w.site.is_some() { add(n, "works", 1.0); add(n, "works_hands", w.hands as f64); } else { add(n, "small_hands", w.hands as f64); }
        }
        for g in &board.goes_between {
            let [a, b] = g.towns.map(|t| town_on[t.index()]);
            if a != b { for n in [a, b] { add(n, "goods_over", g.tonnes.to_f64().0); add(n, "coin_over", g.coin.to_f64().0); } }
        }
        // By idea and land: how much of the work it could do is done by it.
        for (id, _) in facts.ideas.iter().filter(|(_, i)| i.year >= calendar::FIRST_YEAR) {
            let mut lines = vec![[0.0f64; 3]; many];
            for (t, _) in board.towns_alive().filter(|(t, _)| t.index() < board.known.rows() && board.knows(*t, id)) {
                let l = &mut lines[town_on[t.index()]];
                l[0] = 1.0;
                for u in board.uses_of(t, id) { l[1] += u.could(); l[2] += u.does(); }
            }
            for (n, [knows, could, does]) in lines.into_iter().enumerate() {
                add(n, "ideas_known", knows);
                add(n, "ideas_used", if does > 0.0 { 1.0 } else { 0.0 });
                add(n, "could", could);
                add(n, "does", does);
            }
        }
        all.iter().enumerate().map(|(n, m)| {
            let of = |k: &str| m.get(k).copied().unwrap_or(0.0);
            let per = |a: &str, b: &str| if of(b) > 0.0 { of(a) / of(b) } else { f64::NAN };
            let people = of("streets") + of("country");
            let share = |a: &str| if of("lives") > 0.0 { of(a) / of("lives") } else { f64::NAN };
            vec![
                people, if people > 0.0 { of("streets") / people } else { f64::NAN }, share("on_land"), share("on_shop"), of("works_hands"), of("small_hands"), of("works"),
                self.laid_out[n][0], self.laid_out[n][1], self.laid_out[n][2], of("ideas_known"), of("ideas_used"), per("does", "could"),
                of("farmed"), of("plough"), of("wild"), of("wild_feeds"), of("fed"), per("rent", "farmed"), per("wage", "waged"), per("real_wage", "heads"),
                per("land_has", "on_land"), per("shop_has", "on_shop"), per("rent_has", "on_rent"), per("holds", "land_homes"), per("owns", "land_homes"), per("spare", "grown"),
                share("hungry"), share("roofless"), 1000.0 * per("born", "heads"), 1000.0 * per("died", "heads"), of("kin_over"), of("went_over"), of("ha_over"), of("goods_over"), of("coin_over"),
                sails[n],
            ]
        }).collect()
    }
}

fn number(x: f64) -> String {
    if !x.is_finite() { "-".to_string() } else if x == 0.0 { "0".to_string() } else if x.abs() >= 100.0 { format!("{x:.0}") } else if x.abs() >= 10.0 { format!("{x:.1}") } else { format!("{x:.3}") }
}
