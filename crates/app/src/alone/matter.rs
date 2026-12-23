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
  --all            the lists in full, and not only how long they are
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
  --hangs-on       for each ore and each crop, the goods that a land without it goes without
  --as-if-written  supposes that every good which is named and has no entry lies about for
                   the taking, so that a ring in the facts is not taken for a gap in them
  --strict         fails if a good cannot be made, a recipe is out of balance, or an idea
                   can never be had; with --who, if a way of making belongs to nobody
",
    run,
};

fn run(args: &mut Args) -> Result<(), String> {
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
    let (hangs_on, who, real) = (args.flag("hangs-on"), args.flag("who"), args.flag("real"));
    let late = args.text("late")?.map(|y| y.parse::<i32>().map_err(|e| format!("--late {y}: {e}"))).transpose()?;
    args.done()?;
    let facts = &worked.catalogue;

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
    if hangs_on {
        hanging(facts);
        return Ok(());
    }
    if let Some(late) = late {
        too_late(&matter::first_had(facts), late);
        return Ok(());
    }
    if costs {
        let of: Vec<GoodId> = match &of {
            None => facts.goods.ids().collect(),
            Some(names) => names.split(',').map(|name| facts.good(name).ok_or_else(|| unknown("good", name, facts.find.good.keys().cloned()))).collect::<Result<_, _>>()?,
        };
        in_hours(facts, years.unwrap_or(vec![1750, 1800, 1850, 1900, 1950, 2000, 2050]), &of);
        return Ok(());
    }
    found(facts, &worked.report, all);
    let bad = worked.report.cannot.len() + worked.report.unbalanced.len() + worked.report.never_thought_of.len();
    if strict && bad > 0 { Err(format!("\n{bad} things are wrong with the facts")) } else { Ok(()) }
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
fn hanging(facts: &Catalogue) {
    let (ores, crops): (Vec<OreId>, Vec<CropId>) = (facts.ores.ids().collect(), facts.crops.ids().collect());
    let without_ore = ores.iter().map(|ore| (facts.ores[*ore].name.clone(), ores.iter().copied().filter(|o| o != ore).collect::<Vec<_>>(), crops.clone()));
    let without_crop = crops.iter().map(|crop| (facts.crops[*crop].name.clone(), ores.clone(), crops.iter().copied().filter(|c| c != crop).collect::<Vec<_>>()));
    let mut found: Vec<(String, Vec<String>)> = without_ore
        .chain(without_crop)
        .map(|(name, ores, crops)| (name, matter::never_made(facts, &ores, &crops).into_iter().map(|(g, _)| facts.goods[g].name.clone()).collect()))
        .collect();
    found.sort_by(|a, b| b.1.len().cmp(&a.1.len()).then_with(|| a.0.cmp(&b.0)));
    println!("What a land goes without that has everything but this");
    for (name, goods) in found.iter().filter(|(_, goods)| !goods.is_empty()) { println!("  {name:<18} {:>3}: {}", goods.len(), goods.join(", ")); }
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
