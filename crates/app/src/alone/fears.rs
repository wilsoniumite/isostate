//! What people fear, town by town and week by week, and whose fear it is (design page 22, "Fear and hope"): how often
//! they reckon to go short of bread and how much corn lies in their houses for that, what they reckon to lose of coin
//! that is out, and what they have only heard.

use super::Command;
use super::args::Args;
use super::edits::Edits;
use super::run::{begin, why_stopped};
use super::setup::{Setup, setup_help};
use base::*;
use board::{LIVINGS, LivesOn, Talk, Thing, What};
use judging::{Lacks, Of, On};
use std::fmt::Write;
use world::World;

pub(crate) const FEARS: Command = Command {
    name: "fears",
    short: "what people fear in each town, what lies in their larders for it, and whom they have it from",
    help: concat!(
        "
iso-run fears: lives some days and writes a sheet with a row for each town every so many days: how often its people
reckon to go short of bread and for how long, how many weeks of corn they have and would have, what they reckon to
lose of a pound that they lend or put into a works, and what banks ask; and for how many weeks works would have the stuff
that they work up.

  iso-run fears --number 5 --quick --cut 120,160 --before 0 --days 1095 --edits bad_harvest.toml --out all.csv
  iso-run fears --number 5 --quick --cut 120,160 --before 0 --days 1095 --edits bad_harvest.toml --talk nobody --out none.csv

  --days N            lives so many days (default 365)
  --every N           a row for each town every so many days (default 7)
  --talk WHO          all (as in the game), home (people hear only their own town), losses (of everything but what came of works) or
                      nobody: a history in which nobody hears what others have been through, to lay beside the first
  --edits FILE        changes made on the way
  --out FILE          the sheet (default: printed)
  --founded           at the end: every works that somebody founded, on a line of its own with commas: the day, the kind of thing, the good,
                      the town, whether it is small, how much he hoped, the outlay, what it was to keep and to take in a year, what it has kept in a
                      year since and over how many years, how it stands, the day on which he lost it, whether what it was founded to make can be made there, what it earned and
                      sold in the last year, what stands there; which part of what it would make its stuff and all it has let it make, whether it wants to make a tenth
                      of what it could, how much of that it makes, the price and the cost of a run in the sum, and the stuff it last waited for. And who has lost coin that was in shares, by what people live on
  --whose             at the end, for each town: what ran short that its people think of most, and whom they have it from
  --moods FIGURE      at the end: how far that column of the sheet goes together in two towns, over all pairs: as it stands, about
                      its own straight line, week by week and from one year to the next; for several, with commas between
",
        setup_help!()
    ),
    run,
};

const COLUMNS: [&str; 38] = [
    "people", "hungry", "corn_dear", "lies", "would", "times", "weeks", "fear", "fear_poor", "fear_well_off", "heard", "coin_weeks", "loses_safe", "loses_venture", "loses_share", "asks_safe", "asks_venture", "stuff_would", "stuff_times", "stuff_weeks", "real_wage", "vain_to_keep", "for_hearsay", "said_safe", "said_venture", "said_share", "said_trust",
    "loses_bank", "said_bank", "bank_pays", "saved", "notes", "came", "came_best", "came_worst", "saved_banks", "till", "own",
];

fn run(args: &mut Args) -> Result<(), String> {
    let setup = Setup::from(args)?;
    let days: i32 = args.number("days", 365)?;
    let every: i32 = args.number("every", 7)?.max(1);
    let talk = match args.text("talk")?.as_deref() { None | Some("all") => Talk::ToAll, Some("home") => Talk::AtHome, Some("nobody") => Talk::ToNobody, Some("losses") => Talk::NotOfWorks, Some(x) => return Err(format!("--talk {x}: all, home, losses or nobody")) };
    let (out, whose, moods) = (args.text("out")?, args.flag("whose"), args.text("moods")?);
    let founded = args.flag("founded");
    let edits = Edits::from(args)?;
    args.done()?;
    let mut world = begin(&setup)?;
    world.talk(talk);
    let mut sheet = format!("day,date,town,{}\n", COLUMNS.join(","));
    let mut rows: Vec<(i32, TownId, [f64; COLUMNS.len()])> = Vec::new();
    for day in 0..=days {
        if day % every == 0 {
            for (t, figures) in towns(&world) {
                let d = world.today().date();
                let _ = writeln!(sheet, "{day},{}-{:02}-{:02},{},{}", d.year, d.month.0 + 1, d.day, world.board().towns[t].name, figures.map(|x| if x.is_finite() { format!("{x:.5}") } else { String::new() }).join(","));
                rows.push((day, t, figures));
            }
        }
        if day == days { break; }
        let today = edits.on(world.today() + 1, &world);
        let paper = world.day(&today).map_err(|why| why_stopped(&why, &setup, world.board()))?;
        // The days that frighten everybody, for whoever looks what came of them.
        for h in paper.happenings.iter().filter(|h| matches!(h.what, What::BankFailed | What::BankShort | What::Hunger | What::HarvestPoor)) {
            let town = h.of.iter().find_map(|t| if let Thing::Town(t) = t { Some(world.board().towns[*t].name.clone()) } else { None }).unwrap_or_default();
            println!("day {}: {:?} in {town} ({})", day + 1, h.what, h.said.word.0);
        }
    }
    match out { Some(file) => std::fs::write(&file, sheet).map_err(|e| format!("{file}: {e}"))?, None => print!("{sheet}") }
    if whose { whose_fear(&world); }
    if founded { what_was_founded(&world); who_lost(&world); }
    if let Some(names) = moods { for name in names.split(',') { together(&rows, name, every)?; } }
    Ok(())
}

/// What the old people say of hunger, everywhere the same.
fn old_people(world: &World) -> Lacks { world.board().living.rows().iter().map(|l| l.larder.said).find(|l| l.times > 0.0).unwrap_or_default() }

/// One row for each town.
fn towns(world: &World) -> Vec<(TownId, [f64; COLUMNS.len()])> {
    let (board, facts) = (world.board(), world.facts());
    let food = cost::food_in(facts);
    let corn = |g: GoodId| food[g.index()] > 1.5 && facts.goods[g].spoils_a_day < 0.002;
    let mut out = Vec::new();
    // A town that was founded today has no market yet.
    for (t, _) in board.towns_alive().filter(|t| t.0.index() < board.wares.rows() && t.0.index() < board.living.len()) {
        // Means: by the coin that corn takes in a week, by heads, by the coin that is there.
        let mut house = [0.0f64; 4];
        let (mut lies, mut heads, mut fear, mut poor, mut well) = (0.0, 0.0, 0.0, [0.0; 2], [0.0; 2]);
        let (mut purse, mut loses, mut has) = ([0.0; 2], [0.0; judging::ON.len()], 0.0);
        for (id, g) in board.groups_alive().filter(|g| g.1.town == t && g.1.gone.is_none()) {
            let n = (g.women + g.men + g.children) as f64;
            heads += n;
            let told = world.thinks(Party::Group(id));
            let get = |key: &str| told.iter().find(|x| x.0 == key).map_or(0.0, |x| x.1);
            for (good, _) in facts.goods.iter().filter(|(id, _)| corn(*id)) {
                let name = format!("keeps.house.{}", facts.goods[good].name);
                let week = get(&format!("{name}.week"));
                if week <= 0.0 { continue; }
                for (sum, what) in house.iter_mut().zip(["would", "times", "weeks"]) { *sum += week * get(&format!("{name}.{what}")).min(1e3); }
                house[3] += week;
            }
            for store in world.books().stores().filter(|s| s.1.owner == Party::Group(id)) { lies += store.1.goods.iter().filter(|(g, _)| corn(*g)).map(|(g, a)| food[g.index()] * a.to_f64()).sum::<f64>(); }
            let his = get("fears.hunger") * n;
            fear += his;
            let class = if matches!(g.lives_on, LivesOn::Land | LivesOn::Shopwork) { &mut poor } else { &mut well };
            (class[0], class[1]) = (class[0] + his, class[1] + n);
            let week = get("keeps.purse.coin.week");
            (purse[0], purse[1]) = (purse[0] + get("keeps.purse.coin.would") * week, purse[1] + week);
            let coin = g.coin.to_f64().max(0.0);
            for (sum, x) in loses.iter_mut().zip(g.loses) { *sum += coin * x as f64; }
            has += coin;
        }
        let mut stuff = [0.0f64; 4];
        for (id, _) in board.works.iter().filter(|w| w.1.town == t) {
            let told = world.thinks(Party::Works(id));
            for (n, (key, week)) in told.iter().enumerate().filter(|x| x.1.0.starts_with("keeps.works.") && x.1.0.ends_with(".week")) {
                let _ = key;
                // The others follow in their order: has, would, hurt, times, weeks.
                for (sum, at) in stuff.iter_mut().zip([2, 4, 5]) { *sum += week * told[n + at].1.min(1e3); }
                stuff[3] += week;
            }
        }
        let ware = |g: GoodId| &board.wares[(t, facts.find.good_ware[g])];
        let (mut now, mut usual) = (0.0, 0.0);
        for (g, _) in facts.goods.iter().filter(|(g, _)| corn(*g) && facts.find.raw[*g]) {
            let l = ware(g);
            if let (Some(price), Some(slow)) = (l.price, l.slow) { let much = l.sold.to_f64().0 * slow.to_f64(); (now, usual) = (now + much * (price.to_f64() / slow.to_f64().max(1e-9)).ln(), usual + much); }
        }
        // Of all that was wanted in vain, at what it usually costs, the part that was only to lie somewhere.
        let mut vain = [0.0; 2];
        for (g, _) in facts.goods.iter() {
            let l = ware(g);
            let each = l.slow.map_or(0.0, Price::to_f64);
            (vain[0], vain[1]) = (vain[0] + l.to_keep.to_f64().0 * each, vain[1] + l.unmet.to_f64().0 * each);
        }
        // What a banker or a merchant believes here who has lost nothing yet.
        let said = |on: On, old: &'static Given| board.first_lost(world.givens(), t, LivesOn::Business, on, world.givens().get(old), Default::default());
        let theirs = board.banks.iter().find(|b| b.1.town == t && b.1.serves()).map(|b| b.1);
        let bank = theirs.map(|b| b.asks);
        let of_house = |f: &dyn Fn(&board::BankLine) -> f64| theirs.filter(|b| b.door == board::Door::Open).map_or(f64::NAN, f);
        // Of what lies there, the part that other banks keep there.
        let of_banks = board.banks.iter().find(|b| b.1.town == t && b.1.serves()).map_or(f64::NAN, |(id, _)| {
            let books = world.books();
            books.owes(Party::Bank(id)).into_iter().map(|d| books.deal(d)).filter(|d| matches!(d.to, Party::Bank(_))).map(|d| if let books::Terms::Savings { owed } = d.terms { owed.to_f64() } else { 0.0 }).sum::<f64>()
        });
        // What is heard of works: of all that was founded, and of the kind that did best and worst.
        let came = |kind: Key| board.hopes(world.givens(), t, LivesOn::Business, kind, &Default::default(), 0.0);
        let kinds = facts.goods.iter().map(|g| came(key_of(&g.1.family))).fold([f64::MIN, f64::MAX], |a, x| [a[0].max(x), a[1].min(x)]);
        let living = &board.living[t];
        let mean = |sum: f64, all: f64| if all > 0.0 { sum / all } else { f64::NAN };
        out.push((t, [
            heads, living.hungry as f64, if usual > 0.0 { (now / usual).exp() } else { f64::NAN }, lies / heads.max(1.0) / (0.71 / rate::WEEKS_IN_YEAR), mean(house[0], house[3]), mean(house[1], house[3]), mean(house[2], house[3]),
            mean(fear, heads), mean(poor[0], poor[1]), mean(well[0], well[1]), living.larder.heard as f64, mean(purse[0], purse[1]), mean(loses[On::Safe as usize], has), mean(loses[On::Venture as usize], has), mean(loses[On::Share as usize], has),
            bank.map_or(f64::NAN, |b| b[0] as f64), bank.map_or(f64::NAN, |b| b[1] as f64), mean(stuff[0], stuff[3]), mean(stuff[1], stuff[3]), mean(stuff[2], stuff[3]), living.real_wage as f64, mean(vain[0], vain[1]), living.larder.for_hearsay as f64, said(On::Safe, &cost::LOSES_SAFE), said(On::Venture, &cost::LOSES_VENTURE), board.first_lost(world.givens(), t, LivesOn::Business, On::Share, 0.0, Default::default()), said(On::Trust, &cost::BAD_DEBTS),
            mean(loses[On::Bank as usize], has), board.first_lost(world.givens(), t, LivesOn::Business, On::Bank, 0.0, Default::default()), of_house(&|b| b.pays as f64), of_house(&|b| b.owes_savers.to_f64()), of_house(&|b| b.notes.to_f64()), came(Key(0)), kinds[0], kinds[1], of_banks, of_house(&|b| b.till.to_f64()), of_house(&|b| b.own.to_f64()),
        ]));
    }
    out
}

/// Every works that somebody founded since the first day, for whoever counts them.
fn what_was_founded(world: &World) {
    println!("founded,day,kind,good,town,small,hopes,outlay,to_keep,to_take,kept,years,state,ruined,whole,earns,sales,standing,fed,able,wants,busy,price,each,lacks");
    for v in world.ventures() {
        let (Some(o), good) = (v.origin, &world.facts().goods[v.good]) else { continue };
        let p = v.promised.unwrap_or_default();
        println!(
            "founded,{},{},{},{},{},{:.3},{:.1},{:.1},{:.1},{:.1},{:.2},{:?},{},{},{:.1},{:.1},{:.1},{:.2},{:.2},{},{:.3},{:.4},{:.4},{}",
            o.on.0, good.family, good.name, world.board().towns[v.town].name, v.small as u8, o.daring.hopes, o.outlay, p.earns, p.takes, if p.in_all.1 > 0.0 { p.in_all.0 / p.in_all.1 } else { 0.0 }, p.in_all.1, v.state, o.ruined.map_or(String::new(), |d| d.0.to_string()), v.whole as u8, v.earns, v.sales, v.standing, v.fed, v.able, v.wants as u8, v.busy, v.told.map_or(0.0, |t| t[0]), v.told.map_or(0.0, |t| t[1]), v.lacks.map_or("", |g| world.facts().goods[g].name.as_str())
        );
    }
}

/// Who has lost coin that was in shares, as far as he still remembers it, and what of it is out today, by what people live on.
fn who_lost(world: &World) {
    println!("lost,lives_on,people,pounds_lost,pounds_out,coin");
    for lives in LIVINGS {
        let mut sums = [0.0f64; 4];
        for (id, g) in world.board().groups_alive().filter(|(_, g)| g.gone.is_none() && g.lives_on == lives) {
            let told = world.thinks(Party::Group(id));
            let get = |key: &str| told.iter().find(|x| x.0 == key).map_or(0.0, |x| x.1);
            for (sum, x) in sums.iter_mut().zip([(g.women + g.men + g.children) as f64, get("lost.shares"), get("out.shares"), g.coin.to_f64()]) { *sum += x; }
        }
        println!("lost,{lives:?},{:.0},{:.0},{:.0},{:.0}", sums[0], sums[1], sums[2], sums[3]);
    }
}

/// Of every town: what its people have been told ran short, the worst first, and by whom.
fn whose_fear(world: &World) {
    let (board, facts) = (world.board(), world.facts());
    let any = Lacks::of_anything(world.givens());
    for (t, line) in board.towns_alive() {
        let mut said: Vec<String> = Vec::new();
        let mut tell = |who: Option<LivesOn>, of: Of, name: &str, say: &Lacks| {
            if let Some((from, since)) = board.whose_fear(t, who, of, say) {
                let first = board.first_short(world.givens(), t, who, of, say, None);
                said.push(format!("{name} since {} in {} ({:.2} weeks a year)", since.year(), board.towns[from].name, first.times * first.weeks));
            }
        };
        for (w, want) in facts.wants.iter() { if want.name == "food" { for lives in LIVINGS { tell(Some(lives), Of::Want(w), &format!("bread, {lives:?},"), &old_people(world)); } } }
        for (g, good) in facts.goods.iter() { tell(None, Of::Good(g), &good.name, &any); }
        said.truncate(14);
        println!("{}: {}", line.name, if said.is_empty() { "nothing".to_string() } else { said.join("; ") });
    }
}

/// How far a figure rises and falls together in two towns, over all pairs that are there from the first row to the last.
fn together(rows: &[(i32, TownId, [f64; COLUMNS.len()])], name: &str, every: i32) -> Result<(), String> {
    let at = COLUMNS.iter().position(|c| *c == name).ok_or_else(|| format!("--moods {name}: one of {}", COLUMNS.join(", ")))?;
    let last = rows.last().map_or(0, |r| r.0);
    let mut series: Vec<Vec<f64>> = Vec::new();
    let mut towns: Vec<TownId> = rows.iter().map(|r| r.1).collect();
    towns.sort_unstable();
    towns.dedup();
    for t in towns {
        let line: Vec<f64> = rows.iter().filter(|r| r.1 == t).map(|r| r.2[at]).collect();
        if line.len() as i32 == last / every + 1 && line.iter().all(|x| x.is_finite()) { series.push(line); }
    }
    let alike = |a: &[f64], b: &[f64]| {
        let mean = |x: &[f64]| x.iter().sum::<f64>() / x.len().max(1) as f64;
        let (ma, mb) = (mean(a), mean(b));
        let sum = |f: &dyn Fn(f64, f64) -> f64| a.iter().zip(b).map(|(x, y)| f(x - ma, y - mb)).sum::<f64>();
        let own = sum(&|x, _| x * x) * sum(&|_, y| y * y);
        (own > 0.0).then(|| sum(&|x, y| x * y) / own.sqrt())
    };
    let steps = |line: &[f64], by: usize| -> Vec<f64> { line.windows(by + 1).map(|w| w[by] - w[0]).collect() };
    // Whatever begins to be learnt on the first day climbs everywhere at once for some years, and that is no mood.
    let sways = |line: &[f64]| -> Vec<f64> {
        let mid = (line.len() as f64 - 1.0) / 2.0;
        let mean = line.iter().sum::<f64>() / line.len().max(1) as f64;
        let (up, wide) = line.iter().enumerate().fold((0.0, 0.0), |(up, wide), (n, x)| { let at = n as f64 - mid; (up + at * (x - mean), wide + at * at) });
        line.iter().enumerate().map(|(n, x)| x - mean - up / wide.max(1e-9) * (n as f64 - mid)).collect()
    };
    let pairs = |of: &dyn Fn(&[f64]) -> Vec<f64>| {
        let all: Vec<Vec<f64>> = series.iter().map(|s| of(s)).collect();
        let each: Vec<f64> = (0..all.len()).flat_map(|a| (a + 1..all.len()).map(move |b| (a, b))).filter_map(|(a, b)| alike(&all[a], &all[b])).collect();
        each.iter().sum::<f64>() / each.len().max(1) as f64
    };
    let year = (365 / every).max(1) as usize;
    println!("{name}: {} towns; as it stands {:.2}, without the straight line in it {:.2}, the change from one row to the next {:.2}, over a year {:.2}", series.len(), pairs(&|s| s.to_vec()), pairs(&|s| sways(s)), pairs(&|s| steps(s, 1)), pairs(&|s| if s.len() > year { steps(s, year) } else { Vec::new() }));
    Ok(())
}
