//! Matter tried alone: what the facts come to, before there is a planet or a person.

use super::Command;
use super::args::Args;
use super::names::{Plain, unknown};
use super::setup::{all_of, physics};
use crate::carried;
use base::*;
use facts::Catalogue;
use matter::{Report, Terms, costs_in_hours};

pub(crate) const MATTER: Command = Command {
    name: "matter",
    short: "says what comes of the facts: goods, recipes, what is lacking",
    help: "
iso-run matter: works the facts out into goods and recipes and says what it found.

  iso-run matter
  iso-run matter --facts facts            after a change to the files, without compiling
  iso-run matter --good steel             every way to one good, and what it goes into
  iso-run matter --real                   real things beside what the sums make of them
  iso-run matter --costs                  every good in hours of common work, by the year

  --facts FOLDER   reads the facts there, and not those the program carries
  --good NAME      one good
  --year YEAR      what is known by then (default 1750 for --good, several for --costs, where
                   there may be more than one: 1750,1800,1850)
  --costs          the hours in every good
  --of NAME,NAME   with --costs, only in these
  --beside         every good that is made in two ways or more: what each way makes and costs in five years (or those of
                   --year; only the goods of --of), which is cheapest, and the note of a way that says less, sooner,
                   weaker or the like; then what is built of either of two goods that do not last alike
  --all            the lists in full, and not only how long they are
  --food           million kilocalories in a measure of each good: in a kitchen with a quern and a fire, and
                   when mills, presses and sugar houses have done their part; and what a hectare of each crop
                   leaves by each of the two
  --keeps          how many days food keeps: fresh by what it is made of; laid open and shut
                   away at so many degrees; and for whatever is made to keep how it is made, and in what
  --stuck          what cannot be begun, those goods first on which most others hang, and
                   what the nearest way to each lacks; with --year only by what is known then
  --late YEARS     goods that can be made only after history had them common, and ways that
                   wait so many years or more for a thing that goes into them
  --real           some thirty real things, from the Eiffel tower's iron to a hectare of wheat,
                   worked out by the game's own sums and set beside what they really took, and
                   the hours of thirty goods beside those that somebody counted
  --who            by whom each way of making could ever be run: homes, small diggings, mines,
                   works, farm yards, councils, or nobody. By the rules that the parts of the
                   economy go by themselves
  --made-of        what every good is made of, what can be won back out of a heap and for how many hours,
                   and which recipes give more of an element than goes into them
  --ledger         lives a country for some months and draws up where its matter is: tonnes of
                   fourteen elements in the ground, soil, air, water, goods, walls and heaps,
                   at the beginning and now. Takes what `iso-run run` takes for a country, and
                   --months N (default 12), --stuffs for each stuff, --goods for how much of
                   each good had been something else before
  --hangs-on       what a land goes without: whole kinds of land by their weather, two things
                   lacking at once, and each ore and each crop by itself; with --year only
                   by what is known then, where a later way round is no help yet
  --as-if-written  supposes that every good which is named and has no entry lies about for
                   the taking, so that a ring in the facts is not taken for a gap in them
  --strict         fails if a good cannot be made, a recipe is out of balance, or an idea
                   can never be had; with --who, if a way of making belongs to nobody
",
    run,
};

fn run(args: &mut Args) -> Result<(), String> {
    if args.flag("ledger") { return super::ledger::run(args); }
    let words = carried::words("en")?;
    let mut physics = physics(args)?;
    if args.flag("as-if-written") {
        let (supposed, missing) = matter::as_if_written(&physics);
        physics = supposed;
        println!("supposed to be there, though nobody has written them: {}\n", missing.join(", "));
    }
    let worked = matter::work_out(&physics, &matter::Here::default()).map_err(all_of)?;
    let good = args.text("good")?;
    let years = args.numbers("year")?.map(|years| years.into_iter().map(|y| y as i32).collect::<Vec<i32>>());
    let year = years.as_ref().and_then(|years| years.first().copied());
    let of = args.text("of")?;
    let (costs, stuck, all, strict) = (args.flag("costs"), args.flag("stuck"), args.flag("all"), args.flag("strict"));
    let (hangs_on, who, real, food) = (args.flag("hangs-on"), args.flag("who"), args.flag("real"), args.flag("food"));
    let keeps = args.flag("keeps");
    let late = args.text("late")?.map(|y| y.parse::<i32>().map_err(|e| format!("--late {y}: {e}"))).transpose()?;
    let (made_of, beside) = (args.flag("made-of"), args.flag("beside"));
    args.done()?;
    let facts = &worked.catalogue;
    if made_of {
        what_of(facts, &worked.report);
        return Ok(());
    }

    if let Some(name) = good {
        let id = facts.good(&name).ok_or_else(|| unknown("good", &name, facts.find.good.keys().cloned()))?;
        one(facts, id, year.unwrap_or(calendar::FIRST_YEAR), &Plain { words: &words, facts, board: None });
        return Ok(());
    }
    if stuck {
        let year = year.unwrap_or(i32::MAX);
        let found = matter::stuck(facts, &known_by(facts, year));
        println!("cannot be begun with land and hands: {}", found.len());
        for s in found { println!("  {:<22} by {:<40} lacks {}\n{:26}frees {}: {}", s.good, s.way, s.lacks.join(", "), "", s.frees.len(), s.frees.join(", ")); }
        return Ok(());
    }
    if real {
        super::real::print(facts, terms());
        return Ok(());
    }
    if who {
        let count = super::who::print(facts, all);
        return if strict && count.nobody() > 0 { Err(format!("\n{} recipes belong to nobody", count.nobody())) } else { Ok(()) };
    }
    if food {
        on_the_table(facts);
        return Ok(());
    }
    if keeps {
        keeping(&physics, facts, year.unwrap_or(i32::MAX));
        return Ok(());
    }
    if hangs_on {
        hanging(facts, year.unwrap_or(i32::MAX));
        return Ok(());
    }
    if let Some(late) = late {
        too_late(&matter::first_had(facts), late);
        return Ok(());
    }
    if costs || beside {
        let of: Vec<GoodId> = match &of {
            None => facts.goods.ids().collect(),
            Some(names) => names.split(',').map(|name| facts.good(name).ok_or_else(|| unknown("good", name, facts.find.good.keys().cloned()))).collect::<Result<_, _>>()?,
        };
        if beside {
            super::beside::print(facts, &years.unwrap_or(super::beside::YEARS.to_vec()), &terms(), &of);
            return Ok(());
        }
        in_hours(facts, years.unwrap_or(vec![1750, 1800, 1850, 1900, 1950, 2000, 2050]), &of);
        return Ok(());
    }
    found(facts, &worked.report, all);
    let bad = worked.report.cannot.len() + worked.report.unbalanced.len() + worked.report.never_thought_of.len();
    if strict && bad > 0 { Err(format!("\n{bad} things are wrong with the facts")) } else { Ok(()) }
}

/// What everything is made of, what can be won back out of a heap and for how many hours, and which recipes give
/// more of an element than goes into them.
fn what_of(facts: &Catalogue, report: &Report) {
    let t = &facts.stuffs;
    for (id, g) in facts.goods.iter().filter(|(_, g)| g.weight_t > 0.0) {
        let of: Vec<String> = t.of[id].iter().map(|(s, x)| format!("{} {:.3}", t.all[*s].name, x / g.weight_t)).collect();
        println!("{:<22} {:>9.4} t  {}", g.name, g.weight_t, of.join(", "));
    }
    println!("\n{:<26} {:<20} hours for a tonne of it, by how rich the heap is", "what lies in heaps", "gives");
    for (id, o) in facts.ores.iter().filter(|(_, o)| o.is_old()) {
        let ways: Vec<String> = facts.recipes.rows().iter().filter(|r| r.digs == Some(id) && r.at_home).map(|r| {
            let hours: f64 = r.hours.iter().map(|h| h.hours).sum::<f64>() / (r.makes[0].1 * facts.goods[r.main()].weight_t).max(1e-12);
            format!("{:.4}: {hours:.1}", r.lies.map_or(0.0, |l| l.from_grade))
        }).collect();
        println!("{:<26} {:<20} {}", o.name, facts.goods[o.good].name, ways.join("  "));
    }
    println!("\nout of nothing: {} (recipe, element, tonnes for a tonne of what is made)", report.out_of_nothing.len());
    for (r, e, x) in &report.out_of_nothing { println!("  {r:<60} {e:<3} {x:.3}"); }
}

/// Families sow for their bread what a kitchen can use, and a country eats what its mills make as well. Where the two
/// lie apart is what somebody could starve beside.
fn on_the_table(facts: &Catalogue) {
    let (home, table) = (cost::eaten_at_home(facts), cost::food_in(facts));
    println!("{:<22} {:>12} {:>16}", "million kcal in one", "in a kitchen", "on a table at last");
    for (id, g) in facts.goods.iter().filter(|(id, _)| table[id.index()] > 0.0) {
        println!("{:<22} {:>12.2} {:>16.2}{}", g.name, home[id.index()], table[id.index()], if home[id.index()] <= 0.0 { "   only by a works or a press" } else { "" });
    }
    println!("\n{:<22} {:>12} {:>16}", "a hectare leaves", "in a kitchen", "on a table at last");
    for (_, c) in facts.crops.iter() {
        let [a, b] = [&home, &table].map(|food| c.leaves(c.yields_t_ha).iter().map(|(g, n)| food[g.index()] * n).sum::<f64>());
        if b > 0.0 { println!("{:<22} {a:>12.2} {b:>16.2}", c.name); }
    }
}

fn found(facts: &Catalogue, report: &Report, all: bool) {
    println!("goods {}, recipes {}, builds {}, helpers {}, materials {}, ideas {}, laws {}", facts.goods.len(), facts.recipes.len(), facts.builds.len(), facts.helpers.len(), facts.materials.len(), facts.ideas.len(), facts.laws.len());
    println!("crops {}, herds {}, plants {}, animals {}, rocks {}, ores {}, kinds of way {}", facts.crops.len(), facts.herds.len(), facts.plants.len(), facts.animals.len(), facts.rocks.len(), facts.ores.len(), facts.way_kinds.len());
    println!("recipes by where they came from: nature {}, property {}, written by hand {}", report.levels[0], report.levels[1], report.levels[2]);
    println!("numbers by how sure they are: {}", report.marks.iter().map(|(mark, n)| format!("{mark:?} {n}")).collect::<Vec<_>>().join(", "));

    let two = |title: &str, list: &[(String, String)]| {
        println!("\n{title}: {}", list.len());
        // A few are always shown: a bare count tells nobody what to mend.
        for (what, why) in list.iter().take(if all { usize::MAX } else { 8 }) { println!("  {what:<28} {why}"); }
        if !all && list.len() > 8 { println!("  … and {} more; --all shows them", list.len() - 8); }
    };
    two("Goods that nothing can make, and what each lacks", &report.cannot);
    two("Ideas that no land could ever have", &report.never_thought_of);
    two("Left out, or with something lost", &report.left_out);
    let unbalanced: Vec<(String, String)> = report.unbalanced.iter().map(|(r, by)| (r.clone(), format!("{by:+.3} t"))).collect();
    two("Recipes in which more comes out than goes in, or less", &unbalanced);
    let metal: Vec<(String, String)> = report.from_nowhere.iter().map(|(r, sign, times)| (r.clone(), if times.is_finite() { format!("{sign}, {times:.1} times what goes in") } else { format!("{sign}, and none goes in") })).collect();
    two("Recipes that give more of a metal than their ore holds", &metal);
    let plain = |title: &str, list: &[String]| {
        println!("\n{title}: {}", list.len());
        if all || list.len() <= 20 { println!("  {}", list.join(", ")); } else { println!("  {}, …", list[..20].join(", ")); }
    };
    plain("Known in 1750, and cannot be begun with land and hands alone", &report.no_first_way);
    plain("With a single way to them", &report.one_way);
}

/// What a land loses that has everything but one thing. A thing on which much hangs, and that is
/// not one of the great ores, mostly hides a second way that nobody wrote down.
fn hanging(facts: &Catalogue, year: i32) {
    if year != i32::MAX { println!("With what history knew by {year}\n"); }
    let (ores, crops): (Vec<OreId>, Vec<CropId>) = (facts.ores.iter().filter(|(_, o)| !o.is_old()).map(|o| o.0).collect(), facts.crops.ids().collect());
    climates(facts, &ores, &crops, year);
    kindred(facts, &ores, &crops, year);
    pairs(facts, &ores, &crops, year);
    let without_ore = ores.iter().map(|ore| (facts.ores[*ore].name.clone(), ores.iter().copied().filter(|o| o != ore).collect::<Vec<_>>(), crops.clone()));
    let without_crop = crops.iter().map(|crop| (facts.crops[*crop].name.clone(), ores.clone(), crops.iter().copied().filter(|c| c != crop).collect::<Vec<_>>()));
    let mut found: Vec<(String, Vec<String>)> = without_ore
        .chain(without_crop)
        .map(|(name, ores, crops)| (name, matter::not_made_yet(facts, &ores, &crops, &known_by(facts, year)).into_iter().map(|(g, _)| facts.goods[g].name.clone()).collect()))
        .collect();
    found.sort_by(|a, b| b.1.len().cmp(&a.1.len()).then_with(|| a.0.cmp(&b.0)));
    println!("What a land goes without that has everything but this");
    for (name, goods) in found.iter().filter(|(_, goods)| !goods.is_empty()) { println!("  {name:<18} {:>3}: {}", goods.len(), goods.join(", ")); }
}

/// A kind of land: degrees of its coldest and warmest month, and millimetres of rain in a year.
const LANDS: [(&str, [f64; 2], f64); 7] = [
    ("cold and wet", [-12.0, 15.0], 700.0),
    ("cool and wet", [2.0, 16.0], 800.0),
    ("dry summers", [8.0, 25.0], 500.0),
    ("warm and wet", [8.0, 28.0], 1300.0),
    ("hot and wet", [24.0, 28.0], 2200.0),
    ("hot and dry", [14.0, 33.0], 80.0),
    ("cold and dry", [-10.0, 22.0], 150.0),
];

/// What whole kinds of land go without that have every bed of ore but those that weather makes in
/// another climate. Rubber and bauxite both want it hot and wet, so a cool land lacks both, and
/// nobody who takes away one thing at a time would see what that costs it.
fn climates(facts: &Catalogue, ores: &[OreId], crops: &[CropId], year: i32) {
    use facts::raw::Origin;
    println!("What whole kinds of land go without that have every ore a land of their kind can have");
    for (name, [coldest, warmest], rain) in LANDS {
        // Whoever grows there, dug channels counted in: water can be led to a dry field.
        let grows = |c: &CropId| {
            let l = &facts.crops[*c].limits;
            let within = |x: f64, of: [f64; 2]| of == [0.0, 0.0] || (x >= of[0] && x <= of[1]);
            within(coldest, l.coldest_month_c) && within(warmest, l.warmest_month_c)
        };
        let formed = |o: &OreId| facts.ores[*o].formed.iter().any(|f| match f.origin {
            Origin::TropicalSoil => coldest > 15.0 && rain > 1000.0,
            Origin::DrySaltLake | Origin::DesertCoast => rain < 600.0,
            _ => true,
        });
        let (grown, dug): (Vec<CropId>, Vec<OreId>) = (crops.iter().copied().filter(grows).collect(), ores.iter().copied().filter(formed).collect());
        // What is only the crop or the ore itself says nothing.
        let lost: Vec<String> = matter::not_made_yet(facts, &dug, &grown, &known_by(facts, year)).into_iter().map(|(g, _)| facts.goods[g].name.clone()).collect();
        println!("  {name:<14} {:>2} crops, {:>2} ores; without {:>3}: {}", grown.len(), dug.len(), lost.len(), lost.join(", "));
    }
    println!();
}

/// What lies in one kind of ground is lacking together: a land of old rock has no coal of any sort,
/// and mostly no oil. What such a land goes without is another list than that of each coal alone,
/// for which the next one stands in.
fn kindred(facts: &Catalogue, ores: &[OreId], crops: &[CropId], year: i32) {
    let burns = |o: &OreId| facts.goods[facts.ores[*o].good].burns.is_some();
    let flows = |o: &OreId| matches!(facts.goods[facts.ores[*o].good].travels, facts::Travels::Tank | facts::Travels::Pipe);
    let kinds: [(&str, Vec<OreId>); 3] = [
        ("no coal and no peat", ores.iter().copied().filter(|o| burns(o) && !flows(o)).collect()),
        ("no oil and no gas", ores.iter().copied().filter(|o| burns(o) && flows(o)).collect()),
        ("none of these", ores.iter().copied().filter(burns).collect()),
    ];
    println!("What a land goes without that has everything but whatever burns out of the ground");
    for (name, without) in kinds {
        let left: Vec<OreId> = ores.iter().copied().filter(|o| !without.contains(o)).collect();
        let lost: Vec<String> = matter::not_made_yet(facts, &left, crops, &known_by(facts, year)).into_iter().map(|(g, _)| facts.goods[g].name.clone()).collect();
        println!("  {name:<20} {:>2} ores less; without {:>3}: {}", without.len(), lost.len(), lost.join(", "));
    }
    println!();
}

/// Two things that a land can do without one at a time and not both at once.
fn pairs(facts: &Catalogue, ores: &[OreId], crops: &[CropId], year: i32) {
    #[derive(Clone, Copy, PartialEq)]
    enum Of { Ore(OreId), Crop(CropId) }
    let all: Vec<Of> = ores.iter().map(|o| Of::Ore(*o)).chain(crops.iter().map(|c| Of::Crop(*c))).collect();
    let name = |x: Of| match x { Of::Ore(o) => facts.ores[o].name.clone(), Of::Crop(c) => facts.crops[c].name.clone() };
    let lost = |without: &[Of]| -> std::collections::BTreeSet<GoodId> {
        let ores: Vec<OreId> = ores.iter().copied().filter(|o| !without.contains(&Of::Ore(*o))).collect();
        let crops: Vec<CropId> = crops.iter().copied().filter(|c| !without.contains(&Of::Crop(*c))).collect();
        matter::not_made_yet(facts, &ores, &crops, &known_by(facts, year)).into_iter().map(|x| x.0).collect()
    };
    let alone: Vec<_> = all.iter().map(|x| lost(&[*x])).collect();
    let mut found: Vec<(usize, String)> = Vec::new();
    // Each core takes some of the first of the two.
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get()).min(16);
    std::thread::scope(|s| {
        let parts: Vec<_> = (0..cores).map(|core| {
            let (all, alone, lost, name) = (&all, &alone, &lost, &name);
            s.spawn(move || {
                let mut mine = Vec::new();
                for i in (core..all.len()).step_by(cores) {
                    for j in i + 1..all.len() {
                        let both = lost(&[all[i], all[j]]);
                        let more: Vec<String> = both.iter().filter(|g| !alone[i].contains(g) && !alone[j].contains(g)).map(|g| facts.goods[*g].name.clone()).collect();
                        if !more.is_empty() { mine.push((more.len(), format!("{} and {}: {}", name(all[i]), name(all[j]), more.join(", ")))); }
                    }
                }
                mine
            })
        }).collect();
        for p in parts { found.extend(p.join().unwrap_or_default()); }
    });
    found.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    println!("Two things a land can do without singly, and not both: {} pairs", found.len());
    for (n, line) in found.iter().take(40) { println!("  {n:>3}: {line}"); }
    println!();
}

fn too_late(found: &matter::FirstHad, late: i32) {
    let year = |y: &Option<i32>| y.map_or("never".to_string(), |y| y.to_string());
    println!("Goods that history had common before they can be made here (no year: there in {})", calendar::FIRST_YEAR);
    for (good, common, had) in &found.goods {
        let known = common.map_or(calendar::FIRST_YEAR, |y| y.max(calendar::FIRST_YEAR));
        if had.is_none_or(|had| had > known) { println!("  {good:<24} common {:<6} first made {}", common.map_or("early".to_string(), |y| y.to_string()), year(had)); }
    }
    println!("\nWays that wait {late} years or more after the last idea they ask for");
    for w in found.ways.iter().filter(|w| w.had.is_none_or(|had| had - w.thought_of >= late)) {
        println!("  {:<52} thought of {}, first done {:<6} waited for {}", w.name, w.thought_of, year(&w.had), w.waited_for.join(", "));
    }
}

fn known_by(facts: &Catalogue, year: i32) -> impl Fn(IdeaId) -> bool + '_ { move |i| facts.ideas.get(i).is_some_and(|i| i.year <= year) }

/// The same waiting, learning and working year as a region is lived by. They stand among the
/// givens of `cost` and `facts`.
fn terms() -> Terms {
    let all = world::all_givens();
    let of = |name: &str, usual: f64| all.iter().find(|g| g.key == name).map_or(usual, |g| g.value);
    let usual = Terms::default();
    Terms {
        learning: of("facts::given::LEARNING", usual.learning),
        patience: of("cost::given::WAITING", usual.patience),
        year_hours: of("facts::given::YEAR_HOURS", usual.year_hours),
        ..usual
    }
}

fn one(facts: &Catalogue, id: GoodId, year: i32, names: &Plain) {
    let g = &facts.goods[id];
    println!("{} ({}), counted by the {:?}, {} t each", names.words.get(&format!("good.{}", g.name)), g.family, g.measure, g.weight_t);
    let costs = costs_in_hours(facts, &known_by(facts, year), &terms());
    let hours = |id: GoodId| costs[id].map_or("cannot be had".to_string(), |h| format!("{h:.2} h"));
    println!("in {year}: {}", hours(id));
    println!("\nWays to it, the cheapest first");
    let ways = matter::ways_in_hours(facts, &known_by(facts, year), &terms());
    let mut made_by = facts.find.made_by[id].clone();
    let dear = |r: &RecipeId| if facts.recipes[*r].main() == id { ways[*r].unwrap_or(f64::INFINITY) } else { f64::INFINITY };
    made_by.sort_by(|a, b| dear(a).total_cmp(&dear(b)));
    for r in &made_by {
        let recipe = &facts.recipes[*r];
        let since = recipe.knows.iter().map(|i| facts.ideas[*i].year).max();
        println!("  {}   {}{}", recipe.name, if dear(r).is_finite() { format!("{:.2} h", dear(r)) } else { "no cost of its own".to_string() }, since.map_or(String::new(), |y| format!("   from {y}: {}", recipe.knows.iter().map(|i| facts.ideas[*i].name.clone()).collect::<Vec<_>>().join(", "))));
        for (good, amount) in &recipe.takes { println!("      takes {amount:>10.4} {:<22} {}", facts.goods[*good].name, hours(*good)); }
        for (good, amount) in &recipe.wears { println!("      wears {amount:>10.4} {:<22} {}", facts.goods[*good].name, hours(*good)); }
        if recipe.heat_mj > 0.0 { println!("      heat  {:>10.1} MJ at {:.0} °C", recipe.heat_mj, recipe.heat_c); }
        if recipe.power_kwh + recipe.electric_kwh > 0.0 { println!("      power {:>10.2} kWh, and {:.2} of electricity", recipe.power_kwh, recipe.electric_kwh); }
        for h in &recipe.hours { println!("      work  {:>10.3} h of {} ({:?})", h.hours, facts.trades[h.trade].name, h.task); }
        for (good, amount) in recipe.makes.iter().filter(|m| m.0 != id) { println!("      gives {amount:>10.4} {} beside", facts.goods[*good].name); }
        if let Some(plant) = recipe.plant { println!("      in    {}", facts.builds[plant].name); }
    }
    println!("\nWhat it goes into");
    let into: std::collections::BTreeSet<&str> = facts.find.used_by[id].iter().map(|r| facts.goods[facts.recipes[*r].main()].name.as_str()).collect();
    println!("  {}", if into.is_empty() { "nothing further: it is used as it is".to_string() } else { into.into_iter().collect::<Vec<_>>().join(", ") });
}

fn in_hours(facts: &Catalogue, years: Vec<i32>, of: &[GoodId]) {
    println!("Hours of common work in one measure, when nobody is near or far from anything and all that history knew by then is known");
    println!("{:<26}{}", "", years.iter().map(|y| format!("{y:>11}")).collect::<String>());
    let costs: Vec<Table<GoodId, Option<f64>>> = years.iter().map(|y| costs_in_hours(facts, &known_by(facts, *y), &terms())).collect();
    for id in of {
        let cells: String = costs.iter().map(|c| c[*id].map_or(format!("{:>11}", "·"), |h| if h >= 100.0 { format!("{h:>11.0}") } else { format!("{h:>11.3}") })).collect();
        println!("{:<26}{cells}", facts.goods[*id].name);
    }
}

/// What the rule of keeping comes to (`matter::keeping`).
fn keeping(physics: &matter::Physics, facts: &Catalogue, year: i32) {
    const DEGREES: [f64; 6] = [0.0, 5.0, 10.0, 15.0, 20.0, 25.0];
    let (fresh, dead) = matter::keeps(physics, &DEGREES);
    println!("FRESH FOOD. Days until half of it is gone where such a thing is kept; how damp the air is that would not dry it, and how sour it is\n");
    println!("  {:<20}{:>8}{:>8}{:>8}", "", "days", "damp", "pH");
    for k in &fresh { println!("  {:<20}{:>8.1}{:>8.3}{:>8.1}", k.what, k.days, k.damp, k.sour); }
    println!("\nTHE SAME CUT OPEN, or dead: days at so many degrees, with air and shut away from it\n");
    println!("  {:<20}{}", "", DEGREES.map(|c| format!("{:>14}", format!("{c:.0} C"))).concat());
    let days = |x: f64| if x < 9_999.0 { format!("{x:.1}") } else { "ever".to_string() };
    for (what, row) in &dead { println!("  {what:<20}{}", row.iter().map(|[open, shut]| format!("{:>14}", format!("{} {}", days(*open), days(*shut)))).collect::<String>()); }
    println!("\nWHAT IS MADE TO KEEP, with what is known by {year}\n");
    let hours = matter::ways_in_hours(facts, &known_by(facts, year), &terms());
    for good in &physics.facts.keeping {
        let Some(id) = facts.good(&good.key) else { continue };
        println!("  {}: half of it still good after {:.0} days", good.key, (0.5f64).ln() / (1.0 - facts.goods[id].spoils_a_day).ln());
        for r in &facts.find.made_by[id] {
            let one = &facts.recipes[*r];
            let bill = |list: &[(GoodId, f64)]| list.iter().map(|(g, n)| format!("{} {n:.3}", facts.goods[*g].name)).collect::<Vec<_>>().join(", ");
            let all: Vec<(GoodId, f64)> = one.takes.iter().chain(&one.wears).copied().collect();
            println!("    {:<62}{:>9}  {}; {:.0} MJ, {:.0} hours", one.name.split_once('.').map_or(one.name.as_str(), |n| n.1), hours[*r].map_or("-".to_string(), |h| format!("{h:.0} h")), bill(&all), one.heat_mj, one.hours.iter().map(|h| h.hours).sum::<f64>());
        }
    }
}
