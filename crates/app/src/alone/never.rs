//! What never happened in a country, and at which gate it stopped.
//!
//! A system is called finished when its code has been read, and code cannot show that nobody ever went through it. So this asks a country that has lived:
//! of everything the facts know, what could it have had for twenty years and did not have? And beside it stands the gate that is nearest: the price that
//! makes most of a cost, the coin, the ground, an idea that nobody has.
//!
//! It only looks. What it tells of the past comes out of the record, and what stops a thing is asked of the last evening, by the same functions by which
//! the parts themselves decide.

use super::Command;
use super::counted::Counts;
use super::names::{unknown, written};
use super::run::{begin, why_stopped};
use super::setup::{Setup, setup_help, work_out};
use base::*;
use board::{What, WhyNot, WorksState};
use facts::{BuildKind, Catalogue, Medium, TurnsBy, Ware};
use record::{At, MeasureId, Record};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use world::{EndOfIt, Thought, World};

pub(crate) const NEVER: Command = Command {
    name: "never",
    short: "what never happened in a country although it could have, and at which gate it stopped",
    help: concat!(
        "
iso-run never: goes through everything that the facts know, goods, ways of making, builds, kinds of way, companies for
them, ideas, laws and trades, and lists what a country could have had for twenty years and did not have. For each: since
when it could be, the first and the last year in which it was, how much, and what stands nearest in its way. What
matters most for a first century comes first: engines and machines, mines, ways, schools and learned trades. At the
end the gates themselves, those first on which most hangs.

  iso-run never \"saves/games/The hot lands of Planet 1 4\"    a game that somebody played
  iso-run never --number 5 --quick --cut 120,160 --before 0 --to 1790     lives it first
  iso-run never --take-up FILE-1790.world --number 5 ...     one that `iso-run run --keep-at` put away. The record lies
                       beside it; without one only what stands on that evening is known
  iso-run never --static                                      goods, ideas and trades that nothing in the game can
                       use, and what nobody could ever make or build. Needs no country and takes a second

  --state YEAR    of a game: as it stood at the end of this year, or the last before it that is kept
  --to YEAR       lives until the end of the year before it
  --years N       how long a thing has to have been possible to be on the list (default 20)
  --all           everything, also what is there and what waits for its year
  --only WORD     only what has this word in its name
  --asks N        in so many towns, the largest that know it, it is asked what speaks against making a thing (default 5)
  --out FILE      the whole list as a sheet for other programs

What the last word on a line may be: `waits for its year` and `not on this ground` are no faults. What is dear says by
which one price. `nobody asks for it` and `would pay` are the ones to look at first: there nothing that can be seen
stands in the way.
",
        setup_help!()
    ),
    run,
};

/// In the order in which they are told: what a first century is for, and then the rest.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Of { Engine, Machine, Mine, Way, Company, Learned, Making, Idea, Public, Good, Trade, Law }

impl Of {
    fn called(self) -> &'static str {
        match self {
            Of::Engine => "Engines",
            Of::Machine => "Machines",
            Of::Mine => "Mines",
            Of::Way => "Kinds of way, and what goes on them",
            Of::Company => "Companies for ways",
            Of::Learned => "Schools and learned trades",
            Of::Making => "Ways of making what is made otherwise",
            Of::Idea => "Ideas",
            Of::Public => "Public buildings, houses and nets",
            Of::Good => "Other goods",
            Of::Trade => "Other trades",
            Of::Law => "Laws",
        }
    }
}

/// What stands nearest in the way of a thing.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Gate {
    /// It is there.
    None,
    /// An idea that it needs is known in no town.
    Idea(IdeaId),
    /// No bed of this ore lies in the country.
    Ground(OreId),
    /// Something it cannot do without has never been had.
    Good(GoodId),
    /// It costs more than anybody would give, and most of that is one price.
    Dear(Paid),
    /// In the words of whoever decides.
    Says(String),
}

/// One price that is paid for a thing in the end.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Paid { Hours(TradeId), Good(GoodId), Fuel, Wear, Ground, Waiting, Carriage }

struct Line {
    of: Of,
    name: String,
    /// The first year in which it could be. None: it cannot be yet.
    could: Option<i32>,
    /// The first and the last year in which it was.
    was: Option<[i32; 2]>,
    much: String,
    gate: Gate,
    says: String,
    /// How large it would be, beside others of its sort: hands whose work it would change, or how often it is asked for.
    size: f64,
}

/// A country that is looked at: its first evening and its last, and what was written down between them.
struct Seen<'a> {
    facts: &'a Catalogue,
    first: Option<&'a World>,
    last: &'a World,
    /// By the whole year.
    record: Option<Record>,
    years: [i32; 2],
    /// Of every town the year since which it knows each idea.
    knows: Vec<Vec<Option<i32>>>,
    /// Of every ware, so much in each year in which there was any.
    made: Vec<BTreeMap<i32, f64>>,
    sold: Vec<BTreeMap<i32, f64>>,
    /// Since when each good could be had, by the ideas and the ground, and what is lacking where it could not.
    good: Vec<Result<i32, Gate>>,
    /// In so many towns it is asked what stops a thing.
    asks: usize,
}

fn run(args: &mut super::args::Args) -> Result<(), String> {
    let folder = args.next().map(PathBuf::from);
    if args.flag("static") {
        let facts = work_out(args)?.catalogue;
        args.done()?;
        nothing_uses(&facts);
        return Ok(());
    }
    let state: Option<i32> = args.text("state")?.map(|y| y.parse::<i32>().map_err(|e| format!("--state {y}: {e}"))).transpose()?;
    let to: Option<i32> = args.text("to")?.map(|y| y.parse::<i32>().map_err(|e| format!("--to {y}: {e}"))).transpose()?;
    let how = How { years: args.number("years", 20)?, all: args.flag("all"), only: args.text("only")?, out: args.text("out")?.map(PathBuf::from) };
    let asks = args.number("asks", 5)?;
    if let Some(folder) = folder {
        args.done()?;
        return of_a_game(&folder, state, asks, &how);
    }
    let setup = Setup::from(args)?;
    args.done()?;
    if to.is_none() && setup.take_up.is_none() { return Err("which country? The folder of a game, --take-up FILE, or --to YEAR to live one".to_string()); }
    let mut world = begin(&setup)?;
    let mut counts = Counts::begin(&world, None);
    if let Some(told) = setup.take_up.as_deref().map(beside).filter(|f| f.exists()) {
        let bytes = std::fs::read(&told).map_err(|e| format!("{}: {e}", told.display()))?;
        counts.record = keep::from_bytes(&bytes).map_err(|e| format!("{}: {}", told.display(), e.0))?;
    }
    // Works that ran on the first morning were never opened, so it has to be looked at as well.
    let first = if setup.take_up.is_none() { Some(World::fetch(&world.keep()).map_err(|e| e.0)?) } else { None };
    while to.is_some_and(|to| world.today() + 1 < Day::of(to, Month(0), 1)) {
        let done = world.day(&[]).map_err(|why| why_stopped(&why, &setup, world.board()))?;
        counts.evening(&world, done.happenings);
        if world.today().is_year_end() { eprintln!("{}", written(world.today())); }
    }
    tell(&Seen::of(first.as_ref(), &world, counts.record.last().is_some().then_some(&counts.record), asks), &how)
}

/// The record lies beside a world that was put away.
pub(crate) fn beside(file: &Path) -> PathBuf { file.with_extension("record") }

fn of_a_game(folder: &Path, state: Option<i32>, asks: usize, how: &How) -> Result<(), String> {
    let bad = |e: keep::Unreadable| e.0;
    let game = game::Opened::open(folder).map_err(bad)?;
    let states = game.states();
    let until = state.map_or(Day(i32::MAX), |y| Day::of(y + 1, Month(0), 1) - 1);
    let last = states.iter().rev().find(|s| s.0 <= until).ok_or_else(|| format!("no state of it is kept so early; there is one of {}", states.iter().map(|s| written(s.0)).collect::<Vec<_>>().join(", ")))?.0;
    let first = states.first().filter(|s| s.0 < last).map(|s| game.world(s.0)).transpose().map_err(bad)?;
    let world = game.world(last).map_err(bad)?;
    let record = game.record().map(|r| r.until(last));
    tell(&Seen::of(first.as_ref(), &world, record.as_ref(), asks), how)
}

// ---------------------------------------------------------------- what is known of a country

impl<'a> Seen<'a> {
    fn of(first: Option<&'a World>, last: &'a World, record: Option<&Record>, asks: usize) -> Seen<'a> {
        let facts: &Catalogue = last.facts();
        let record = record.map(Record::by_years);
        let end = last.today();
        // Of a year that is not over nothing is told as a year yet.
        let whole = if end.is_year_end() { end.year() } else { end.year() - 1 };
        let begun = record.as_ref().and_then(Record::first).or(first.map(|w| w.today() + 1)).unwrap_or(end).year();
        let known = &last.board().known;
        let knows = (0..known.rows()).map(|t| facts.ideas.ids().map(|i| Some(&known[(TownId::new(t), i)]).filter(|k| k.skill > 0.0).map(|k| k.since.year().max(begun))).collect()).collect();
        let mut seen = Seen { facts, first, last, record, years: [begun, end.year()], knows, made: Vec::new(), sold: Vec::new(), good: Vec::new(), asks };
        [seen.made, seen.sold] = ["made", "sold"].map(|key| seen.by_ware(key, whole));
        seen.good = seen.could_be_had();
        seen
    }

    fn by_ware(&self, key: &str, whole: i32) -> Vec<BTreeMap<i32, f64>> {
        let mut out = vec![BTreeMap::new(); self.facts.wares.len()];
        if let (Some(record), Some(m)) = (&self.record, MeasureId::of(key)) {
            for year in self.years[0]..=whole {
                for (at, much) in record.everywhere(m, At::Region, Day::of(year + 1, Month(0), 1) - 1) {
                    if let At::Ware(w) = at && much > 0.0 { out[w.index()].insert(year, f64::from(much)); }
                }
            }
        }
        // And what stands on the board tonight, as if the last thirty days were a year.
        let board = self.last.board();
        for w in self.facts.wares.ids() {
            let month: f64 = board.towns_alive().filter(|t| t.0.index() < board.wares.rows()).map(|(t, _)| { let l = &board.wares[(t, w)]; if key == "made" { l.made } else { l.sold }.to_f64() }).sum();
            if month > 0.0 { out[w.index()].entry(self.years[1]).or_insert(month * 365.0 / 30.0); }
        }
        out
    }

    fn made(&self, good: GoodId) -> &BTreeMap<i32, f64> { &self.made[self.facts.ware(Ware::Good(good)).index()] }
    /// The first year in which all of these were known in one town.
    fn known(&self, ideas: &BTreeSet<IdeaId>) -> Option<i32> {
        self.knows.iter().filter_map(|town| ideas.iter().try_fold(self.years[0], |y, i| town[i.index()].map(|k| k.max(y)))).min()
    }
    fn first_known(&self, idea: IdeaId) -> Option<i32> { self.knows.iter().filter_map(|t| t[idea.index()]).min() }
    /// Of ideas that nobody has all of, the one that is furthest off.
    fn lacks_idea(&self, ideas: &BTreeSet<IdeaId>) -> Option<IdeaId> { ideas.iter().copied().max_by_key(|i| (self.first_known(*i).is_none(), self.facts.ideas[*i].year)) }
    fn ideas_of(&self, recipe: RecipeId) -> BTreeSet<IdeaId> {
        let r = &self.facts.recipes[recipe];
        r.knows.iter().chain(r.plant.iter().flat_map(|b| &self.facts.builds[*b].knows)).copied().collect()
    }

    /// Since when a way of making could be gone, by what is known and by the ground, whatever it would cost; or the first thing that it lacks.
    fn could_run(&self, recipe: RecipeId, good: &[Result<i32, Gate>], ores: &BTreeSet<OreId>) -> Result<i32, Gate> {
        let r = &self.facts.recipes[recipe];
        if let Some(ore) = r.digs.filter(|o| !ores.contains(o)) { return Err(Gate::Ground(ore)); }
        let ideas = self.ideas_of(recipe);
        let mut year = self.known(&ideas).ok_or_else(|| self.lacks_idea(&ideas).map_or(Gate::None, Gate::Idea))?;
        let mut needs = |g: GoodId| match &good[g.index()] { Ok(y) => { year = year.max(*y); Ok(()) } Err(_) => Err(Gate::Good(g)) };
        for (g, much) in r.takes.iter().chain(&r.wears) { if *much > 0.0 { needs(*g)?; } }
        // Of a wall or a wheel any one of its ways will do.
        for part in r.plant.iter().flat_map(|b| &self.facts.builds[*b].parts) {
            let ways: Vec<Result<(), Gate>> = part.ways.iter().map(|w| w.goods.iter().try_for_each(|g| needs(g.0))).collect();
            if !ways.is_empty() && ways.iter().all(Result::is_err) { return Err(ways.into_iter().find_map(Result::err).unwrap_or(Gate::None)); }
        }
        Ok(year)
    }

    fn ores_here(&self) -> BTreeSet<OreId> { self.last.land().beds.rows().iter().map(|l| l.bed.ore).collect() }

    /// Of every good the year since which it could be had. What was ever made could be since then; the rest follows from what goes into it, until nothing changes any more.
    fn could_be_had(&self) -> Vec<Result<i32, Gate>> {
        let ores = self.ores_here();
        let mut good: Vec<Result<i32, Gate>> = self.facts.goods.ids().map(|g| match self.made(g).keys().next() {
            Some(y) => Ok(*y),
            None => match self.facts.ores.iter().find(|(_, o)| o.good == g && !o.is_old()) { Some((o, _)) if !ores.contains(&o) => Err(Gate::Ground(o)), _ => Err(Gate::None) },
        }).collect();
        loop {
            let mut better = false;
            for r in self.facts.recipes.ids() {
                let main = self.facts.recipes[r].main();
                if !self.made(main).is_empty() || world::who_could_run(self.facts, r).is_empty() { continue; }
                match self.could_run(r, &good, &ores) {
                    Ok(y) => if good[main.index()].as_ref().map_or(true, |was| y < *was) { good[main.index()] = Ok(y); better = true; },
                    // An idea is a better answer than a good that waits for one, and either than none.
                    Err(why) => if let Err(was) = &good[main.index()] && nearer(&why, was) { good[main.index()] = Err(why); },
                }
            }
            if !better { return good; }
        }
    }

    // ---------------------------------------------------------------- prices

    /// What a good costs in a town, followed back to prices that somebody is asked there: pounds by what is paid. What nobody sells is made, so its own parts stand for it.
    fn paid_for(&self, town: TownId, good: GoodId, pounds: f64, deep: u32, out: &mut BTreeMap<Paid, f64>) {
        let line = &self.last.board().costs[(town, good)];
        let p = &line.parts;
        let all = f64::from(p.goods + p.fuel + p.wages + p.ground + p.wear + p.waiting + p.carriage);
        let Some(recipe) = line.recipe.filter(|_| all > 0.0) else { *out.entry(Paid::Good(good)).or_default() += pounds; return };
        let share = |x: f32| pounds * f64::from(x) / all;
        for (paid, x) in [(Paid::Fuel, p.fuel), (Paid::Ground, p.ground), (Paid::Wear, p.wear), (Paid::Waiting, p.waiting), (Paid::Carriage, p.carriage)] { if x > 0.0 { *out.entry(paid).or_default() += share(x); } }
        self.share_out(town, recipe, share(p.goods), share(p.wages), deep, out);
    }
    fn share_out(&self, town: TownId, recipe: RecipeId, goods: f64, wages: f64, deep: u32, out: &mut BTreeMap<Paid, f64>) {
        let (r, board) = (&self.facts.recipes[recipe], self.last.board());
        let hours: Vec<(TradeId, f64)> = r.hours.iter().map(|h| (h.trade, h.hours * self.last.an_hour(town, h.trade, h.task).0)).collect();
        let sum: f64 = hours.iter().map(|h| h.1).sum();
        for (t, x) in hours.iter().filter(|h| h.1 > 0.0) { *out.entry(Paid::Hours(*t)).or_default() += wages * x / sum; }
        let price = |g: GoodId| board.wares[(town, self.facts.ware(Ware::Good(g)))].went_for().map(Price::to_f64);
        let takes: Vec<(GoodId, f64)> = r.takes.iter().filter_map(|(g, n)| Some((*g, n * price(*g).or(board.costs[(town, *g)].cost.map(Price::to_f64))?))).collect();
        let sum: f64 = takes.iter().map(|t| t.1).sum();
        for (g, x) in takes.iter().filter(|t| t.1 > 0.0) {
            if deep == 0 || price(*g).is_some() { *out.entry(Paid::Good(*g)).or_default() += goods * x / sum; } else { self.paid_for(town, *g, goods * x / sum, deep - 1, out); }
        }
    }
    /// The one price that makes most of a cost, and its share of it.
    fn most_of(out: &BTreeMap<Paid, f64>) -> Option<(Paid, f64)> {
        let all: f64 = out.values().sum();
        out.iter().max_by(|a, b| a.1.total_cmp(b.1).then(b.0.cmp(a.0))).filter(|_| all > 0.0).map(|(p, x)| (*p, x / all))
    }

    fn town(&self, t: TownId) -> &str { &self.last.board().towns[t].name }
    fn good(&self, g: GoodId) -> &str { &self.facts.goods[g].name }
    fn paid(&self, town: TownId, p: Paid) -> String {
        match p {
            Paid::Hours(t) => {
                let l = &self.last.board().wares[(town, self.facts.ware(Ware::Hours(t)))];
                format!("the pay of a {}{}", self.facts.trades[t].name, l.price.or(l.slow).map_or(String::new(), |p| format!(" ({:.3} an hour)", p.to_f64())))
            }
            _ => self.thing(p),
        }
    }
    fn thing(&self, p: Paid) -> String {
        match p {
            Paid::Hours(t) => format!("the pay of a {}", self.facts.trades[t].name),
            Paid::Good(g) => self.good(g).to_string(),
            Paid::Fuel => "fuel".into(),
            Paid::Wear => "the plant and its wear".into(),
            Paid::Ground => "the ground".into(),
            Paid::Waiting => "waiting for the coin".into(),
            Paid::Carriage => "carriage".into(),
        }
    }

    /// Those towns, the largest first, in which all of these ideas are known.
    fn towns_with(&self, ideas: &BTreeSet<IdeaId>) -> Vec<TownId> {
        let board = self.last.board();
        let mut all: Vec<(u32, TownId)> = board.towns_alive().filter(|(t, _)| t.index() < board.costs.rows() && ideas.iter().all(|i| board.knows(*t, *i))).map(|(t, l)| (l.everybody(), t)).collect();
        all.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
        all.into_iter().map(|t| t.1).collect()
    }

    /// The most that anybody would give tonight for one of these, how many are asked for, and by whom.
    fn would_give(&self, good: GoodId) -> (f64, f64) {
        let (board, w) = (self.last.board(), self.facts.ware(Ware::Good(good)));
        let (mut most, mut many) = (0.0f64, 0.0);
        for (t, _) in board.towns_alive().filter(|t| t.0.index() < board.wares.rows()) {
            let l = &board.wares[(t, w)];
            let lacking = l.lacking().to_f64();
            if lacking > 0.0 { most = most.max(l.keenest().unwrap_or(0.0)); many += lacking; }
            for x in board.would_have.get(t).into_iter().flatten().filter(|x| x.good == good) { most = most.max(f64::from(x.pounds)); many += f64::from(x.many); }
            for s in board.wishes(t).iter().filter(|x| x.good == good).flat_map(|x| &x.steps).filter(|s| s.many > 0.0) { most = most.max(f64::from(s.pounds)); many += f64::from(s.many); }
        }
        (most, many)
    }
    /// How much of it was asked for in vain in the last years that are to be counted, all together.
    fn asked_in_vain(&self, good: GoodId, years: i32) -> f64 {
        let (Some(record), Some(m)) = (&self.record, MeasureId::of("unmet")) else { return 0.0 };
        let at = At::Ware(self.facts.ware(Ware::Good(good)));
        record.yearly(record::Figure { measure: m, at }).into_iter().filter(|y| y.0 > self.years[1] - years).filter_map(|y| y.1).map(f64::from).sum()
    }

    // ---------------------------------------------------------------- the lines

    /// What speaks against making this for sale, in the words of a founder, in the largest towns that know how: how often each was said, and the longest account of the first.
    fn founders_say(&self, good: GoodId, of: impl Fn(RecipeId) -> bool, towns: &[TownId]) -> Option<(String, String)> {
        let mut said: BTreeMap<String, (usize, String)> = BTreeMap::new();
        for t in towns.iter().take(self.asks) {
            for w in self.last.ways_to(*t, good).into_iter().filter(|w| of(w.recipe) && w.stops != "not known" && w.stops != "not for a founder") {
                let s = said.entry(w.stops.clone()).or_insert_with(|| (0, format!("{}: {}", self.town(*t), w.says)));
                s.0 += 1;
            }
        }
        // One place where it would pay says more than ten where it would not.
        if let Some((_, says)) = said.remove("PAYS") { return Some(("would pay, and nobody has done it".to_string(), says)); }
        said.into_iter().max_by(|a, b| a.1.0.cmp(&b.1.0).then(b.0.cmp(&a.0))).map(|(stops, (_, says))| (stops, says))
    }

    fn of_good(&self, good: GoodId, never: i32) -> Line {
        let (g, made) = (&self.facts.goods[good], self.made(good));
        let was = ends(made);
        let of = self.sort_of(good);
        let mut line = Line { of, name: g.name.clone(), could: self.good[good.index()].as_ref().ok().copied(), was, much: made.values().next_back().map_or(String::new(), |x| format!("{} in the last year", few(*x))), gate: Gate::None, says: String::new(), size: 0.0 };
        if was.is_some_and(|w| w[1] >= self.years[1] - never) { return line; }
        if let Err(why) = &self.good[good.index()] { line.gate = why.clone(); return line; }
        let (most, many) = self.would_give(good);
        let vain = self.asked_in_vain(good, never);
        line.size = many + vain;
        let board = self.last.board();
        let mut costs: Vec<(f64, TownId)> = board.towns_alive().filter(|t| t.0.index() < board.costs.rows()).filter_map(|(t, _)| Some((board.costs[(t, good)].cost?.to_f64(), t))).collect();
        costs.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        let Some(&(least, town)) = costs.first() else {
            // It could be made, and tonight nobody can say what it would cost.
            let lacks = self.facts.find.made_by[good].iter().flat_map(|r| &self.facts.recipes[*r].takes).map(|t| t.0).find(|g| self.made(*g).is_empty());
            line.gate = lacks.map_or(Gate::Says("has no price anywhere".into()), Gate::Good);
            return line;
        };
        let mut paid = BTreeMap::new();
        self.paid_for(town, good, least, 6, &mut paid);
        let (main, share) = Seen::most_of(&paid).unwrap_or((Paid::Good(good), 1.0));
        let asked = if many + vain <= 0.0 { "nobody asks for it".to_string() } else if most > 0.0 { format!("the keenest would give {}", few(most)) } else { format!("{} were asked for in vain", few(vain)) };
        line.says = format!("costs {} in {} and {} in the middle town, {:.0} in 100 of it {}; {asked}", few(least), self.town(town), few(costs[costs.len() / 2].0), 100.0 * share, self.paid(town, main));
        let founders = || {
            let ideas: Vec<BTreeSet<IdeaId>> = self.facts.find.made_by[good].iter().map(|r| self.ideas_of(*r)).collect();
            let towns = ideas.iter().map(|i| self.towns_with(i)).max_by_key(Vec::len).unwrap_or_default();
            self.founders_say(good, |_| true, &towns)
        };
        line.gate = if many + vain <= 0.0 { Gate::Says("nobody asks for it".into()) }
            else if most > 0.0 && least > most { Gate::Dear(main) }
            else if let Some((stops, says)) = founders() { line.says = format!("{}; {says}", line.says); if stops.starts_with("costs more") { Gate::Dear(main) } else { Gate::Says(stops) } }
            else if g_of_the_land(self.facts, good) { Gate::Says("no farm, wood or pit gives it".into()) }
            else { Gate::Says("only hands at home could make it, and nobody does".into()) };
        line
    }

    fn sort_of(&self, good: GoodId) -> Of {
        let (facts, g) = (self.facts, &self.facts.goods[good]);
        if g.turns.as_ref().is_some_and(|t| t.by != TurnsBy::Beast) { return Of::Engine; }
        if facts.helpers.iter().any(|h| h.good == good) || g.family == "machine" { return Of::Machine; }
        if facts.way_kinds.iter().any(|(_, k)| k.carriers.iter().any(|c| c.vehicle == Some(good))) { return Of::Way; }
        if facts.find.made_by[good].iter().any(|r| facts.recipes[*r].hours.iter().max_by(|a, b| a.hours.total_cmp(&b.hours)).is_some_and(|h| facts.trades[h.trade].school_years >= LEARNED)) { return Of::Learned; }
        Of::Good
    }

    /// Ways of making a good that is made, but never like this. A way of digging is written out for many depths and materials, and counts once.
    fn makings(&self, never: i32) -> Vec<Line> {
        let facts = self.facts;
        let mut used: BTreeMap<RecipeId, [i32; 2]> = BTreeMap::new();
        let mut enter = |r: RecipeId, year: i32| { let y = used.entry(r).or_insert([year; 2]); *y = [y[0].min(year), y[1].max(year)]; };
        for (w, year) in [self.first.map(|w| (w, self.years[0])), Some((self.last, self.years[1]))].into_iter().flatten() {
            for l in w.board().works.rows().iter().filter(|l| !matches!(l.state, WorksState::Rising | WorksState::Gone)) { for m in &l.makes { enter(m.recipe, year); } }
        }
        for h in self.record.iter().flat_map(|r| r.happenings()).filter(|h| matches!(h.what, What::WorksOpened | What::WorksGrew | What::WorksChanged | What::MineSunk)) {
            for a in &h.said.args { if let Arg::Recipe(r) = a { enter(*r, h.day.year()); } }
        }
        let ores = self.ores_here();
        // Several ways for one name, so the first year of any of them.
        let mut groups: BTreeMap<(GoodId, &str), Vec<RecipeId>> = BTreeMap::new();
        for (id, r) in facts.recipes.iter() {
            if r.digs.is_some_and(|o| facts.ores[o].is_old()) || self.made(r.main()).is_empty() || !world::who_could_run(facts, id).contains(&"works") { continue; }
            groups.entry((r.main(), r.name.split(['+', '@']).next().unwrap_or(&r.name))).or_default().push(id);
        }
        groups.into_iter().map(|((good, name), all)| {
            let could: Vec<Result<i32, Gate>> = all.iter().map(|r| self.could_run(*r, &self.good, &ores)).collect();
            let was = all.iter().filter_map(|r| used.get(r)).fold(None, |a: Option<[i32; 2]>, y| Some(a.map_or(*y, |a| [a[0].min(y[0]), a[1].max(y[1])])));
            let first = &facts.recipes[all[0]];
            let plant = first.plant.map(|b| &facts.builds[b]);
            let mut line = Line {
                of: if plant.is_some_and(|b| b.kind == BuildKind::Mine) { Of::Mine } else { Of::Making },
                name: format!("{name}{}", plant.map_or(String::new(), |b| format!(" ({})", b.name))),
                could: could.iter().flatten().min().copied(), was, much: String::new(), gate: Gate::None, says: String::new(), size: self.made(good).values().next_back().copied().unwrap_or(0.0) * self.worth(good),
            };
            if was.is_some_and(|w| w[1] >= self.years[1] - never) { return line; }
            if line.could.is_none() { line.gate = could.into_iter().filter_map(Result::err).reduce(|a, b| if nearer(&b, &a) { b } else { a }).unwrap_or(Gate::None); return line; }
            let Some(best) = all.iter().zip(&could).filter_map(|(r, y)| Some((y.as_ref().ok()?, *r))).min().map(|x| x.1) else { return line };
            let towns = self.towns_with(&self.ideas_of(best));
            line.gate = match self.founders_say(good, |r| all.contains(&r), &towns) {
                None => Gate::Says("no founder ever thinks of it".into()),
                Some((stops, says)) => {
                    line.says = says;
                    if stops.starts_with("costs more") && let Some(t) = towns.first() {
                        let mut paid = BTreeMap::new();
                        let r = &facts.recipes[best];
                        // Goods and hours alone: what the plant costs stands in the line above.
                        let hours: f64 = r.hours.iter().map(|h| h.hours * self.last.an_hour(*t, h.trade, h.task).0).sum();
                        let board = self.last.board();
                        let goods: f64 = r.takes.iter().map(|(g, n)| n * board.wares[(*t, facts.ware(Ware::Good(*g)))].went_for().or(board.costs[(*t, *g)].cost).map_or(0.0, Price::to_f64)).sum();
                        self.share_out(*t, best, goods, hours, 4, &mut paid);
                        Seen::most_of(&paid).map_or(Gate::Says(stops), |(p, share)| { line.says = format!("{:.0} in 100 of its stuff and hours is {}; {}", 100.0 * share, self.paid(*t, p), line.says); Gate::Dear(p) })
                    } else { Gate::Says(stops) }
                }
            };
            line
        }).collect()
    }
    fn worth(&self, good: GoodId) -> f64 {
        let board = self.last.board();
        board.towns_alive().filter(|t| t.0.index() < board.wares.rows()).filter_map(|(t, _)| board.wares[(t, self.facts.ware(Ware::Good(good)))].went_for()).map(Price::to_f64).fold(None, |a: Option<f64>, p| Some(a.map_or(p, |a| a.min(p)))).unwrap_or(0.0)
    }

    fn ways(&self, never: i32) -> Vec<Line> {
        let facts = self.facts;
        let made: Vec<WayKindId> = facts.way_kinds.iter().filter(|(_, k)| !k.metre.is_empty()).map(|k| k.0).collect();
        let mut was: BTreeMap<WayKindId, ([i32; 2], f64)> = BTreeMap::new();
        for (_, l) in self.last.ways().links.iter() {
            let w = was.entry(l.kind).or_insert(([i32::MAX, i32::MIN], 0.0));
            w.0 = [w.0[0].min(l.opened.year().max(self.years[0])), w.0[1].max(l.closed.map_or(self.years[1], |d| d.year()))];
            if l.closed.is_none() { w.1 += l.length_m / 1000.0; }
        }
        let missing = |k: &WayKindId| was.get(k).is_none_or(|w| w.0[1] < self.years[1] - never);
        let mut thoughts: BTreeMap<WayKindId, Vec<Thought>> = BTreeMap::new();
        if made.iter().any(missing) { for (t, _) in self.last.board().towns_alive() { for x in self.last.thoughts_of_ways(t) { thoughts.entry(x.kind).or_default().push(x); } } }
        let walked = self.last.lines_walked();
        made.into_iter().map(|kind| {
            let k = &facts.way_kinds[kind];
            let ideas: BTreeSet<IdeaId> = k.knows.iter().copied().collect();
            let mut line = Line { of: Of::Way, name: k.name.clone(), could: self.known(&ideas), was: was.get(&kind).map(|w| w.0), much: was.get(&kind).map_or(String::new(), |w| format!("{:.0} km now", w.1)), gate: Gate::None, says: String::new(), size: 0.0 };
            if !missing(&kind) { return line; }
            if line.could.is_none() { line.gate = self.lacks_idea(&ideas).map_or(Gate::None, Gate::Idea); return line; }
            let all = thoughts.get(&kind).map_or(&[][..], |t| t);
            let mut ends: BTreeMap<EndOfIt, usize> = BTreeMap::new();
            for t in all { *ends.entry(t.end).or_default() += 1; }
            let mut looked: BTreeMap<EndOfIt, Vec<i32>> = BTreeMap::new();
            for (_, day, end) in walked.iter().filter(|w| w.0 == kind) { looked.entry(*end).or_default().push(day.year()); }
            let best = all.iter().filter(|t| t.cost > 0.0).max_by(|a, b| (a.brings / a.cost).total_cmp(&(b.brings / b.cost)));
            line.size = all.iter().map(|t| t.loads[0]).fold(0.0, f64::max);
            // Whoever walked a line has come further than the pencil.
            let gate = looked.iter().max_by_key(|w| w.1.len()).map(|w| *w.0).or_else(|| ends.iter().filter(|e| *e.0 != EndOfIt::NotKnown).max_by_key(|e| e.1).map(|e| *e.0));
            line.gate = Gate::Says(gate.map_or("nobody thinks of one".to_string(), |g| format!("{} {g:?}", if looked.is_empty() { "by the pencil:" } else { "lines that were walked:" })));
            let count = |e: &BTreeMap<EndOfIt, usize>| e.iter().map(|(e, n)| format!("{e:?} {n}")).collect::<Vec<_>>().join(", ");
            line.says = format!(
                "thoughts tonight: {}; walked: {}{}", if ends.is_empty() { "none".to_string() } else { count(&ends) },
                if looked.is_empty() { "none".to_string() } else { looked.iter().map(|(e, y)| format!("{e:?} {} ({} to {})", y.len(), y.iter().min().unwrap_or(&0), y.iter().max().unwrap_or(&0))).collect::<Vec<_>>().join(", ") },
                best.map_or(String::new(), |t| format!("; the best, {:.0} km from {} to {}, would bring {} a year for {}", t.km, self.town(t.towns[0]), self.town(t.towns[1]), few(t.brings), few(t.cost)))
            );
            line
        }).chain(self.companies()).collect()
    }

    fn companies(&self) -> Vec<Line> {
        let mut by: BTreeMap<WayKindId, Vec<(Day, bool, usize, Day)>> = BTreeMap::new();
        // The menders' yards and what lays nothing are no companies.
        for (kind, since, folded, links, asked) in self.last.way_companies() { by.entry(kind).or_default().push((since, folded, links, asked)); }
        by.into_iter().map(|(kind, all)| {
            let empty: Vec<&(Day, bool, usize, Day)> = all.iter().filter(|c| c.1 && c.2 == 0).collect();
            let mut days: Vec<i32> = empty.iter().map(|c| c.3 - c.0).collect();
            days.sort_unstable();
            let stands = all.iter().filter(|c| c.2 > 0).map(|c| c.0.year());
            let years = |y: Vec<i32>| y.iter().min().zip(y.iter().max()).map(|(a, b)| [*a, *b]);
            let last_empty = empty.iter().filter(|c| stands.clone().max().is_none_or(|s| c.0.year() > s)).count();
            Line {
                of: Of::Company, name: format!("a company for a {}", self.facts.way_kinds[kind].name), could: all.iter().map(|c| c.0.year()).min(), was: years(stands.clone().collect()), much: format!("{} founded", all.len()),
                gate: if empty.is_empty() { Gate::None } else { Gate::Says("the list for its shares did not fill".into()) },
                says: format!("{} of {} folded and laid nothing, half of them within {} days of their founding; the last {last_empty} in a row", empty.len(), all.len(), days.get(days.len() / 2).copied().unwrap_or(0)),
                size: empty.len() as f64,
            }
        }).collect()
    }

    fn ideas(&self, never: i32) -> Vec<Line> {
        let (facts, board) = (self.facts, self.last.board());
        let towns = board.towns_alive().count();
        let by_year = |key: &str, idea: IdeaId| -> BTreeMap<i32, f64> {
            let (Some(record), Some(m)) = (&self.record, MeasureId::of(key)) else { return BTreeMap::new() };
            record.yearly(record::Figure { measure: m, at: At::Idea(idea) }).into_iter().filter_map(|(y, x)| Some((y, f64::from(x.filter(|x| *x > 0.0)?)))).collect()
        };
        facts.ideas.iter().map(|(id, i)| {
            let before: BTreeSet<IdeaId> = i.after.iter().copied().collect();
            let known = self.first_known(id);
            let could = known.or_else(|| self.known(&before).map(|y| y.max(i.year)).filter(|y| *y <= self.years[1]));
            let mut line = Line { of: Of::Idea, name: i.name.clone(), could, was: None, much: String::new(), gate: Gate::None, says: String::new(), size: 0.0 };
            if known.is_none() {
                line.gate = if could.is_some() { Gate::Says("its year has come, and nobody has had it".into()) } else { self.lacks_idea(&before).filter(|b| self.first_known(*b).is_none()).map_or(Gate::Idea(id), Gate::Idea) };
                line.says = format!("history had it in {}", i.year);
                return line;
            }
            let (mut would, mut does, mut not) = (0.0, 0.0, [0.0f64; WhyNot::EACH.len()]);
            for l in board.towns_alive().flat_map(|(t, _)| board.uses_of(t, id)) {
                (would, does) = (would + l.could(), does + l.does());
                for (a, b) in not.iter_mut().zip(l.not) { *a += f64::from(b); }
            }
            let used = by_year("idea_does", id);
            line.was = ends(&used).or_else(|| (does > 0.0).then_some([self.years[1]; 2]));
            line.size = would;
            let knows = board.towns_alive().filter(|t| board.knows(t.0, id)).count();
            line.much = format!("known in {knows} of {towns} towns, {} of {} hands go by it", few(does), few(would));
            if line.was.is_some_and(|w| w[1] >= self.years[1] - never) { return line; }
            // A cure, or something that only opens the way to others, changes nobody's work by itself.
            let why = WhyNot::EACH.iter().zip(not).filter(|w| w.1 > 0.0).max_by(|a, b| a.1.total_cmp(&b.1)).map(|w| *w.0);
            line.gate = Gate::Says(why.map_or("there is no work that it would change".to_string(), |w| match w { WhyNot::NotThought => "nobody has given it a thought", WhyNot::TooDear => "it would not pay", WhyNot::Unskilled => "nobody is good enough at it", WhyNot::OldStands => "the old plant is still good", WhyNot::Waits => "they want it and wait", WhyNot::Law => "a law keeps the work for people" }.to_string()));
            line.says = WhyNot::EACH.iter().zip(not).filter(|w| w.1 > 0.5).map(|(w, n)| format!("{w:?} {n:.0}")).collect::<Vec<_>>().join(", ");
            line
        }).collect()
    }

    fn trades(&self, never: i32) -> Vec<Line> {
        let (facts, board) = (self.facts, self.last.board());
        let ores = self.ores_here();
        // Whoever has a trade sells his hours, or what he makes with them.
        let mut could: Vec<Option<i32>> = vec![None; facts.trades.len()];
        let mut makes: Vec<BTreeSet<GoodId>> = vec![BTreeSet::new(); facts.trades.len()];
        for (id, r) in facts.recipes.iter() {
            let main = r.hours.iter().max_by(|a, b| a.hours.total_cmp(&b.hours)).map(|h| h.trade);
            let Ok(year) = self.could_run(id, &self.good, &ores) else { continue };
            for h in r.hours.iter().filter(|h| h.hours > 0.0) { let c = &mut could[h.trade.index()]; *c = Some(c.map_or(year, |c| c.min(year))); }
            if let Some(t) = main { makes[t.index()].insert(r.main()); }
        }
        for (_, r) in facts.recipes.iter() { for (t, m) in makes.iter_mut().enumerate() { if m.contains(&r.main()) && r.hours.iter().max_by(|a, b| a.hours.total_cmp(&b.hours)).is_some_and(|h| h.trade.index() != t) { m.remove(&r.main()); } } }
        let mut people = vec![0.0; facts.trades.len()];
        for g in board.groups.rows().iter().filter(|g| g.gone.is_none()) { if let Some(t) = g.trade { people[t.index()] += f64::from(g.at_work + g.looking); } }
        let mut out: Vec<Line> = facts.trades.iter().map(|(id, t)| {
            let sold = &self.sold[facts.ware(Ware::Hours(id)).index()];
            // A hand's month: less is no living for anybody.
            let mut years: BTreeMap<i32, f64> = sold.iter().filter(|y| *y.1 >= HANDS_MONTH).map(|(y, x)| (*y, *x)).collect();
            for g in &makes[id.index()] { for (y, _) in self.made(*g) { years.entry(*y).or_insert(0.0); } }
            let mut line = Line { of: if t.school_years >= LEARNED { Of::Learned } else { Of::Trade }, name: format!("the trade of a {}", t.name), could: could[id.index()], was: ends(&years), much: format!("{:.0} hands now, {} hours sold in the last year", people[id.index()], few(sold.values().next_back().copied().unwrap_or(0.0))), gate: Gate::None, says: String::new(), size: people[id.index()] };
            let (mut offered, mut taken, mut lacking, mut asks, mut gives) = (0.0, 0.0, 0.0, f64::INFINITY, 0.0f64);
            for (town, _) in board.towns_alive().filter(|t| t.0.index() < board.wares.rows()) {
                let l = &board.wares[(town, facts.ware(Ware::Hours(id)))];
                (offered, taken, lacking) = (offered + l.offered.to_f64(), taken + l.sold.to_f64(), lacking + l.lacking().to_f64());
                asks = asks.min(l.next.or(l.price).map_or(f64::INFINITY, Price::to_f64));
                gives = gives.max(l.keenest().unwrap_or(0.0));
            }
            line.says = format!("hours a day in the last month: {} offered, {} taken, {} asked for in vain; the cheapest not taken {}, the keenest would give {gives:.3}; {} years of school and {} beside a master", few(offered), few(taken), few(lacking), if asks.is_finite() { format!("{asks:.3}") } else { "none".into() }, t.school_years, t.work_years);
            if line.was.is_some_and(|w| w[1] >= self.years[1] - never) || line.could.is_none() { return line; }
            line.gate = Gate::Says(if lacking > 0.0 && offered <= 0.0 { "it is asked for, and nobody has learnt it" } else if offered > 0.0 && lacking > 0.0 { "those who offer and those who ask do not come together" } else if offered > 0.0 { "offered, and nobody asks for it" } else { "nobody asks for it, and nobody has learnt it" }.to_string());
            line
        }).collect();
        if let (Some(record), Some(m)) = (&self.record, MeasureId::of("students")) {
            let all: BTreeMap<i32, f64> = record.yearly(record::Figure { measure: m, at: At::Region }).into_iter().filter_map(|(y, x)| Some((y, f64::from(x.filter(|x| *x > 0.0)?)))).collect();
            let stands = self.stands(self.last).into_iter().filter(|b| facts.builds[*b].name == "university").count();
            let mut line = Line { of: Of::Learned, name: "students at a university".into(), could: (stands > 0 || !all.is_empty()).then(|| all.keys().next().copied().unwrap_or(self.years[1])), was: ends(&all), much: format!("{} at most", few(all.values().copied().fold(0.0, f64::max))), gate: Gate::None, says: String::new(), size: 1.0 };
            if line.was.is_none_or(|w| w[1] < self.years[1] - never) && line.could.is_some() { line.gate = Gate::Says("nobody goes there".into()); line.says = "see people/learning.rs: years at school of a whole year of children, a master with work to show, the coin for it".into(); }
            out.push(line);
        }
        out
    }

    /// All that stands on an evening and was built for more than one family.
    fn stands(&self, w: &World) -> BTreeSet<BuildId> {
        let board = w.board();
        let mut out: BTreeSet<BuildId> = w.land().sites.iter().filter(|(_, s)| s.gone.is_none()).filter_map(|(id, _)| w.built_there(id)).map(|b| b.0).collect();
        out.extend(board.nets.iter().map(|n| n.build));
        out.extend(board.towns_alive().filter_map(|(t, _)| board.councils.get(t)).flat_map(|c| c.public.iter().map(|p| p.0)));
        out.extend(w.land().streets.iter().filter(|(_, s)| s.gone.is_none()).flat_map(|(_, s)| s.houses.iter().map(|h| h.build)));
        out.extend(board.works.rows().iter().filter(|w| w.state != WorksState::Gone).flat_map(|w| w.plant.into_iter().chain(w.parts.iter().map(|p| p.0))));
        out
    }

    /// What is built and is neither the plant of a works nor a piece of a way.
    fn builds(&self, never: i32) -> Vec<Line> {
        let facts = self.facts;
        let mut was: BTreeMap<BuildId, [i32; 2]> = BTreeMap::new();
        let mut enter = |b: BuildId, year: i32| { let y = was.entry(b).or_insert([year; 2]); *y = [y[0].min(year), y[1].max(year)]; };
        for (w, year) in [self.first.map(|w| (w, self.years[0])), Some((self.last, self.years[1]))].into_iter().flatten() { for b in self.stands(w) { enter(b, year); } }
        for h in self.record.iter().flat_map(|r| r.happenings()).filter(|h| matches!(h.what, What::PublicOpened | What::HousesBuilt)) { for a in &h.said.args { if let Arg::Build(b) = a { enter(*b, h.day.year()); } } }
        let mut tried: BTreeMap<BuildId, [usize; 2]> = BTreeMap::new();
        for p in self.last.board().projects.rows() {
            use board::ProjectWhat::*;
            let (Homes { build, .. } | Farmhouse { build, .. } | Public { build, .. } | Ground { build, .. } | Dam { build, .. } | Net { build, .. }) = p.what else { continue };
            let t = tried.entry(build).or_default();
            t[0] += 1;
            if p.state == board::ProjectState::Finished { t[1] += 1; enter(build, p.ready.year()); }
        }
        let plants: BTreeSet<BuildId> = facts.recipes.iter().filter(|(id, _)| world::who_could_run(facts, *id).contains(&"works")).filter_map(|r| r.1.plant).collect();
        facts.builds.iter().filter(|(id, b)| !plants.contains(id) && b.kind != BuildKind::WayPiece && world::who_could_build(facts, *id)).map(|(id, b)| {
            let ideas: BTreeSet<IdeaId> = b.knows.iter().copied().collect();
            let mut line = Line { of: Of::Public, name: b.name.clone(), could: self.known(&ideas), was: was.get(&id).copied(), much: String::new(), gate: Gate::None, says: String::new(), size: 0.0 };
            let [begun, done] = tried.get(&id).copied().unwrap_or_default();
            if begun > 0 { line.much = format!("{begun} begun, {done} finished"); }
            if line.was.is_some_and(|w| w[1] >= self.years[1] - never) { return line; }
            line.gate = if line.could.is_none() { self.lacks_idea(&ideas).map_or(Gate::None, Gate::Idea) } else { Gate::Says(if begun > done { "begun, and never finished" } else if b.kind == BuildKind::Home { "another house is always cheaper, or nobody asks" } else { "nobody ever ordered one" }.to_string()) };
            line
        }).collect()
    }

    fn laws(&self) -> Vec<Line> {
        let mut was: BTreeMap<String, i32> = BTreeMap::new();
        for h in self.record.iter().flat_map(|r| r.happenings()).filter(|h| h.of.iter().any(|t| matches!(t, board::Thing::Law(_)))) { for a in &h.said.args { if let Arg::Phrase(w) = a { was.entry(w.0.to_string()).or_insert(h.day.year()); } } }
        let mut out = Vec::new();
        for (id, l) in self.facts.laws.iter() {
            let now = self.last.board().laws.get(id);
            for (n, a) in l.answers.iter().enumerate() {
                // What has no year comes by the player's hand alone.
                let Some(year) = a.year else { continue };
                let holds = now.is_some_and(|x| x.answer as usize == n);
                let first = was.get(&format!("law.{}.{}", l.name, a.name)).copied().or(holds.then(|| now.map_or(self.years[1], |x| x.since.year().max(self.years[0]))));
                out.push(Line {
                    of: Of::Law, name: format!("{}: {}", l.name, a.name), could: Some(year.max(self.years[0])).filter(|y| *y <= self.years[1]), was: first.map(|y| [y, if holds { self.years[1] } else { y }]), much: String::new(),
                    gate: if first.is_some() { Gate::None } else if year > self.years[1] { Gate::Says("waits for its year".into()) } else if now.is_some_and(|x| x.by_hand) { Gate::Says("the player holds another answer".into()) } else { Gate::Says("its year has come and it has not".into()) },
                    says: if year > self.years[1] { format!("comes in {year}") } else { String::new() }, size: 0.0,
                });
            }
        }
        out
    }
}

/// So many years at school make a trade a learned one: a clerk's four are what every child of a parish school has by ten.
const LEARNED: f64 = 5.0;
/// Hours of somebody who has work for a month.
const HANDS_MONTH: f64 = 200.0;

fn ends(years: &BTreeMap<i32, f64>) -> Option<[i32; 2]> { Some([*years.keys().next()?, *years.keys().next_back()?]) }
fn g_of_the_land(facts: &Catalogue, good: GoodId) -> bool { facts.find.raw[good] }

/// Is one reason a better answer than another? An idea and the ground are ends of a chain, and a good is only the next link of one.
fn nearer(a: &Gate, b: &Gate) -> bool {
    let rank = |g: &Gate| match g { Gate::None => 0, Gate::Good(_) => 1, _ => 2 };
    rank(a) > rank(b)
}

fn few(x: f64) -> String {
    if x == 0.0 { "0".into() } else if x.abs() >= 1000.0 { let n = format!("{x:.0}"); let mut out = String::new(); for (i, c) in n.chars().enumerate() { if i > 0 && (n.len() - i) % 3 == 0 && c != '-' && !out.ends_with('-') { out.push(','); } out.push(c); } out } else if x.abs() >= 10.0 { format!("{x:.0}") } else if x.abs() >= 0.1 { format!("{x:.2}") } else { format!("{x:.1e}") }
}

// ---------------------------------------------------------------- what is told

struct How { years: i32, all: bool, only: Option<String>, out: Option<PathBuf> }

impl Seen<'_> {
    fn gate(&self, g: &Gate) -> String {
        match g {
            Gate::None => String::new(),
            Gate::Idea(i) => { let i = &self.facts.ideas[*i]; if i.year > self.years[1] { format!("waits for its year: {}, {}", i.name, i.year) } else { format!("nobody has the idea: {} ({})", i.name, i.year) } }
            Gate::Ground(o) => format!("not on this ground: {}", self.facts.ores[*o].name),
            Gate::Good(g) => format!("needs {}", self.good(*g)),
            Gate::Dear(p) => format!("too dear: {}", self.thing(*p)),
            Gate::Says(s) => s.clone(),
        }
    }
    /// Where a chain of goods that wait for one another ends.
    fn root(&self, g: &Gate, lines: &BTreeMap<GoodId, usize>, all: &[Line]) -> Gate {
        let mut at = g.clone();
        let mut seen = BTreeSet::new();
        while let Gate::Good(good) = at {
            if !seen.insert(good) { break; }
            match lines.get(&good).map(|n| &all[*n].gate) { Some(Gate::None) | None => break, Some(next) => at = next.clone() }
        }
        at
    }
}

fn tell(s: &Seen, how: &How) -> Result<(), String> {
    let facts = s.facts;
    let end = s.last.today();
    println!("{} people in {} towns on {}, seen since {}{}", s.last.board().towns_alive().map(|t| u64::from(t.1.everybody())).sum::<u64>(), s.last.board().towns_alive().count(), written(end), s.years[0], if s.record.is_none() { ". There is no record beside it: what was and is no more cannot be told" } else { "" });
    let mut all: Vec<Line> = facts.goods.ids().map(|g| s.of_good(g, how.years)).collect();
    let of_good: BTreeMap<GoodId, usize> = facts.goods.ids().map(|g| (g, g.index())).collect();
    all.extend(s.makings(how.years));
    all.extend(s.ways(how.years));
    all.extend(s.ideas(how.years));
    all.extend(s.trades(how.years));
    all.extend(s.builds(how.years));
    all.extend(s.laws());
    let roots: Vec<Gate> = all.iter().map(|l| s.root(&l.gate, &of_good, &all)).collect();
    if let Some(word) = &how.only && !all.iter().any(|l| l.name.contains(word.as_str())) { return Err(unknown("line", word, all.iter().map(|l| l.name.clone()))); }

    // On the list is what could be for so many years, and either never was or has not been for as long.
    let long = |l: &Line| l.could.is_some_and(|c| s.years[1] - c >= how.years) && l.gate != Gate::None && l.was.is_none_or(|w| l.of == Of::Company || s.years[1] - w[1] >= how.years);
    let shown = |l: &Line| (how.all || long(l)) && how.only.as_ref().is_none_or(|w| l.name.contains(w.as_str()));
    let sorts: BTreeSet<Of> = all.iter().map(|l| l.of).collect();
    for of in sorts {
        let mut these: Vec<&Line> = all.iter().filter(|l| l.of == of && shown(l)).collect();
        let [here, listed] = [all.iter().filter(|l| l.of == of && l.gate == Gate::None).count(), all.iter().filter(|l| l.of == of && long(l)).count()];
        println!("\n{}: {} in the facts, {here} there, {listed} on the list, {} wait for their year, for the ground or for fewer than {} years", of.called(), all.iter().filter(|l| l.of == of).count(), all.iter().filter(|l| l.of == of && l.gate != Gate::None && !long(l)).count(), how.years);
        these.sort_by(|a, b| b.size.total_cmp(&a.size).then(a.could.cmp(&b.could)).then(a.name.cmp(&b.name)));
        for l in these {
            println!("  {:<44} {:>9}  {:<12} {}", l.name, l.could.map_or("-".to_string(), |c| format!("{c}")), l.was.map_or("never".to_string(), |w| format!("{}-{}", w[0], w[1])), if l.gate == Gate::None { l.much.clone() } else { s.gate(&l.gate) });
            let more: Vec<&str> = [if l.gate == Gate::None { "" } else { l.much.as_str() }, l.says.as_str()].into_iter().filter(|t| !t.is_empty()).collect();
            if !more.is_empty() { println!("      {}", more.join("; ")); }
        }
    }

    let mut gates: BTreeMap<Gate, Vec<&str>> = BTreeMap::new();
    for (l, root) in all.iter().zip(&roots).filter(|(l, _)| long(l)) { gates.entry(root.clone()).or_default().push(&l.name); }
    let mut gates: Vec<(Gate, Vec<&str>)> = gates.into_iter().collect();
    gates.sort_by(|a, b| b.1.len().cmp(&a.1.len()).then(a.0.cmp(&b.0)));
    println!("\nThe gates, and how much of the list hangs on each");
    for (gate, on) in &gates { println!("  {:>4}  {:<56} {}{}", on.len(), s.gate(gate), on.iter().take(8).copied().collect::<Vec<_>>().join(", "), if on.len() > 8 { " and others" } else { "" }); }
    if let Some(out) = &how.out {
        let cell = |t: &str| format!("\"{}\"", t.replace('"', "'"));
        let year = |y: Option<i32>| y.map_or(String::new(), |y| y.to_string());
        let mut text = String::from("sort,name,could,first,last,on_the_list,gate,ends_at,much,says\n");
        for (l, root) in all.iter().zip(&roots) { text += &format!("{:?},{},{},{},{},{},{},{},{},{}\n", l.of, cell(&l.name), year(l.could), year(l.was.map(|w| w[0])), year(l.was.map(|w| w[1])), u8::from(long(l)), cell(&s.gate(&l.gate)), cell(&s.gate(root)), cell(&l.much), cell(&l.says)); }
        super::planet::save(out, text.as_bytes())?;
    }
    Ok(())
}

// ---------------------------------------------------------------- without a country

/// Parts of the program that decide something. A thing that is named in one of them is used by a line of code.
const RULES: [&str; 16] = ["people", "works", "fields", "trade", "building", "towns", "banks", "state", "knowing", "cost", "world", "judging", "market", "matter", "land", "ways"];

/// All the program text of those parts, if it lies where this was built.
fn program_text() -> Option<String> {
    fn read(folder: &Path, out: &mut String) {
        let Ok(list) = std::fs::read_dir(folder) else { return };
        for p in list.flatten().map(|e| e.path()) { if p.is_dir() { read(&p, out); } else if p.extension().is_some_and(|e| e == "rs") { out.push_str(&std::fs::read_to_string(&p).unwrap_or_default()); } }
    }
    let mut out = String::new();
    for part in RULES { read(&Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(part).join("src"), &mut out); }
    (!out.is_empty()).then_some(out)
}

/// What stands in the facts and nothing can come of.
fn nothing_uses(facts: &Catalogue) {
    let text = program_text();
    if text.is_none() { println!("The program text is not here, so what a line of code alone asks for by its name is listed too.\n"); }
    let named = |key: &str| text.as_ref().is_some_and(|t| t.contains(&format!("\"{key}\"")));
    let mut used: BTreeSet<GoodId> = BTreeSet::new();
    for (_, r) in facts.recipes.iter() { used.extend(r.takes.iter().chain(&r.wears).map(|g| g.0)); }
    for (_, b) in facts.builds.iter() { used.extend(b.parts.iter().flat_map(|p| &p.ways).flat_map(|w| &w.goods).map(|g| g.0)); }
    for h in &facts.helpers { used.insert(h.good); used.extend(h.burns.iter().map(|b| b.0)); }
    for (_, k) in facts.way_kinds.iter() { for c in &k.carriers { used.extend(c.vehicle); used.extend(c.burns.iter().map(|b| b.0)); } }
    for (_, c) in facts.crops.iter() { used.extend(c.seed_t_ha.iter().map(|s| s.0)); }
    for (_, h) in facts.herds.iter() { used.insert(h.good); used.extend(h.broken_from); }
    for (_, m) in facts.materials.iter() { used.extend(m.with.iter().map(|w| w.0)); }
    for s in &facts.sicknesses { used.extend(s.held_by); used.extend(s.cured_by); }
    for (id, g) in facts.goods.iter() {
        used.extend(g.needs_at_home.iter().chain(g.uses.iter().map(|u| &u.0)).chain(g.turns.iter().flat_map(|t| &t.feed)));
        // It serves a want, burns, turns a wheel, is eaten in a stable, heals or brings news.
        if !g.serves.is_empty() || g.burns.is_some() || g.turns.is_some() || g.fodder.is_some() || g.cure.is_some() || g.tells.is_some() || g.smoked { used.insert(id); }
    }
    let list = |title: &str, names: Vec<String>| println!("{title}: {}\n  {}", names.len(), if names.is_empty() { "none".to_string() } else { names.join(", ") });
    list("Goods that no way of making, build, helper, want, carrier, field, stable, wheel or line of code uses", facts.goods.iter().filter(|(id, g)| !used.contains(id) && !named(&g.name)).map(|(id, g)| format!("{} ({} ways to make it)", g.name, facts.find.made_by[id].len())).collect());
    let opens = |id: IdeaId| {
        let i = &facts.ideas[id];
        !i.opens_recipes.is_empty() || !i.opens_builds.is_empty() || !i.effects.is_empty() || facts.helpers.iter().any(|h| h.knows.contains(&id)) || facts.way_kinds.iter().any(|(_, k)| k.knows.contains(&id) || k.carriers.iter().any(|c| c.knows.contains(&id)))
            || facts.crops.iter().any(|(_, c)| c.knows.contains(&id)) || facts.herds.iter().any(|(_, h)| h.knows.contains(&id)) || facts.sicknesses.iter().any(|s| s.held_from == Some(id)) || facts.builds.iter().any(|(_, b)| b.parts.iter().any(|p| p.ways.iter().any(|w| w.knows.contains(&id))))
    };
    list("Ideas that open nothing but another idea", facts.ideas.iter().filter(|(id, i)| !opens(*id) && !named(&i.name)).map(|(id, i)| format!("{}{}", i.name, if facts.ideas.iter().any(|(_, o)| o.after.contains(&id)) { "" } else { " (not even that)" })).collect());
    let mut works: BTreeSet<TradeId> = facts.recipes.iter().flat_map(|(_, r)| r.hours.iter().map(|h| h.trade)).chain(facts.builds.iter().flat_map(|(_, b)| b.hours.iter().chain(&b.crew).chain(b.parts.iter().flat_map(|p| &p.ways).flat_map(|w| &w.hours)).map(|h| h.trade))).collect();
    works.extend(facts.way_kinds.iter().flat_map(|(_, k)| &k.carriers).flat_map(|c| c.crew.iter().map(|x| x.0)));
    works.extend(facts.helpers.iter().flat_map(|h| h.minding.iter().map(|x| x.trade)));
    list("Trades for which there is no work", facts.trades.iter().filter(|(id, t)| !works.contains(id) && !named(&t.name)).map(|(_, t)| t.name.clone()).collect());
    list("Wants that no good serves", facts.wants.iter().filter(|(id, w)| facts.find.serves[*id].is_empty() && !named(&w.name)).map(|(_, w)| w.name.clone()).collect());
    let hands = super::who::count(facts);
    list("Goods that no hand, field, stable or wood ever gives", hands.ownerless.iter().map(|g| facts.goods[*g].name.clone()).collect());
    list("Builds that nobody would ever raise", hands.unbuilt.iter().map(|b| facts.builds[*b].name.clone()).collect());
    println!("Ways of making that belong to nobody: {} (`iso-run matter --who` lists them)", hands.nobody());
    let lies = facts.way_kinds.iter().filter(|(_, k)| !k.metre.is_empty() && k.carriers.is_empty() && !matches!(k.medium, Medium::Wire | Medium::Pipe)).map(|(_, k)| k.name.clone()).collect();
    list("Kinds of way on which nothing goes", lies);
}
