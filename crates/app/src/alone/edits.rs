//! Edits from a file. Written by names and not by numbers, because the number of a town is
//! known only once it stands, and nobody can remember that wheat is good 17.

use super::Command;
use super::args::Args;
use super::figures::town;
use super::names::{day, unknown, ware};
use base::*;
use board::{Board, Edit, EditWhat, Thing};
use facts::{Catalogue, Origin};
use land::{Land, Shape, SiteUse, Use};
use serde::Deserialize;
use std::path::Path;
use toml::{Table, Value};
use world::World;

pub(crate) const EDITS: Command = Command {
    name: "edits",
    short: "how a file of edits is written, and whether one is right",
    help: "
iso-run edits: how a file for `run --edits FILE` is written. With a file it is read and
every name in it from the facts is looked up; towns can only be looked up in a run.

  iso-run edits FILE

A file holds one [[edit]] for each, with the day it takes effect:

  [[edit]]
  day = \"1860-03-01\"          # or \"1860-03\", or \"1860\"
  what = \"teach\"
  town = \"Blackford\"          # a name, or \"largest\", \"smallest\", or a number
  idea = \"rotary_engine\"

  what            and beside it
  rename          town, name
  coin            pounds, and to = \"people\", \"council\", \"farms\", \"state\", \"bank\"; with town. Below nought it is taken away
  goods           town, good, amount
  people          town, people (below nought sends them away)
  harvest         town, times
  teach, unteach  town, idea
  forbid_trade    town, good, forbid = true or false
  found_town      at, people
  found_works     at, recipe, size
  public          at, build, size
  close           works or town, by name
  shape           at, wide_km, and one of level_m, raise_m, smooth = true
  lay_ore         at, wide_km, ore, top_m, thick_m, grade
  take_ore        at (the nearest bed), or bed by number
  soil            at, wide_km, times
  cover           at, wide_km, use = \"wood\", ...
  way             kind, from, to; and if wanted via = [[east, north], ...], and offered = true to
                  put it before whoever would lay it for what it brings
  forbid          good or recipe, forbid = true or false
  recipe          recipe, takes, amount
  hold_idea       idea, hold = true or false
  idea_year       idea, year
  law             law, answer
  given           key, value
  one_coin        luck

  at, from and to are a town's name, or [east, north] in kilometres from the middle.
",
    run: |args| {
        let facts = super::setup::work_out(args)?.catalogue;
        let file = args.next().ok_or("which file? --help says how one is written")?;
        args.done()?;
        let plan = Edits::read(Path::new(&file))?;
        let mut wrong = 0;
        for e in &plan.all {
            match e.make(&facts, None) {
                Ok(_) => println!("{}  {}  is right", super::names::written(e.day), e.what),
                Err(Trouble::Later(why)) => println!("{}  {}  can be judged in a run: {why}", super::names::written(e.day), e.what),
                Err(Trouble::Wrong(why)) => {
                    wrong += 1;
                    println!("{}  {}  is wrong: {why}", super::names::written(e.day), e.what);
                }
            }
        }
        if wrong > 0 { Err(format!("{wrong} of {} are wrong", plan.all.len())) } else { Ok(()) }
    },
};

/// One as it is written.
pub(crate) struct Written { pub day: Day, pub what: String, with: Table }

#[derive(Default)]
pub(crate) struct Edits { pub all: Vec<Written> }

/// Wrong whenever it is asked, or not to be known without a region.
pub(crate) enum Trouble { Wrong(String), Later(String) }
impl From<String> for Trouble {
    fn from(why: String) -> Trouble { Trouble::Wrong(why) }
}

impl Edits {
    pub fn from(args: &mut Args) -> Result<Edits, String> { args.text("edits")?.map_or(Ok(Edits::default()), |f| Edits::read(Path::new(&f))) }

    fn read(path: &Path) -> Result<Edits, String> {
        #[derive(Deserialize)]
        struct File { #[serde(default)] edit: Vec<Table> }
        let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let file: File = toml::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
        let mut all = Vec::new();
        for (i, mut with) in file.edit.into_iter().enumerate() {
            let wrong = |why: String| format!("{}, edit {}: {why}", path.display(), i + 1);
            let when = match with.remove("day") {
                Some(Value::String(text)) => day(&text).map_err(wrong)?,
                Some(Value::Integer(year)) => day(&year.to_string()).map_err(wrong)?,
                _ => return Err(wrong("on which day? write day = \"1860-03-01\"".to_string())),
            };
            let Some(Value::String(what)) = with.remove("what") else { return Err(wrong("what should be done? write what = \"teach\"".to_string())) };
            all.push(Written { day: when, what, with });
        }
        // Those of one day stay in the order in which they stand in the file.
        all.sort_by_key(|e| e.day);
        Ok(Edits { all })
    }

    /// Those that take effect on a day, with their names looked up in the region as it
    /// stands. One that cannot be made is said and left out, as the game does.
    pub fn on(&self, day: Day, world: &World) -> Vec<Edit> {
        let from = self.all.partition_point(|e| e.day < day);
        self.all[from..]
            .iter()
            .take_while(|e| e.day == day)
            .filter_map(|e| match e.make(world.facts(), Some((world.board(), world.land()))) {
                Ok(what) => Some(Edit { day, what, off: false }),
                Err(Trouble::Wrong(why) | Trouble::Later(why)) => {
                    eprintln!("{}  {} is not done: {why}", super::names::written(day), e.what);
                    None
                }
            })
            .collect()
    }
}

/// Everything a name can be looked up in.
struct Looking<'a> { with: &'a Table, facts: &'a Catalogue, region: Option<(&'a Board, &'a Land)> }

impl Written {
    pub fn make(&self, facts: &Catalogue, region: Option<(&Board, &Land)>) -> Result<EditWhat, Trouble> {
        let l = Looking { with: &self.with, facts, region };
        // What a phrase of the file means is judged before the towns are, so that `iso-run
        // edits` finds every slip that can be found without a region.
        Ok(match self.what.as_str() {
            "rename" => {
                let name = l.text("name")?;
                EditWhat::Rename { thing: Thing::Town(l.town("town")?), name }
            }
            "coin" => {
                let coin = Coin::from_f64(l.number("pounds")?);
                if l.text("to")? == "people" { return Ok(EditWhat::GiveTown { town: l.town("town")?, coin }); }
                let to = match l.text("to")?.as_str() {
                    "people" => return Ok(EditWhat::GiveTown { town: l.town("town")?, coin }),
                    "council" => Party::Council(l.town("town")?),
                    "farms" => Party::Farms(l.town("town")?),
                    "state" => Party::State,
                    "bank" => {
                        let town = l.town("town")?;
                        let (board, _) = region.ok_or_else(|| Trouble::Later("whether there is a bank".to_string()))?;
                        Party::Bank(board.banks.iter().find(|(_, b)| b.town == town && b.serves()).ok_or_else(|| Trouble::Wrong("there is no bank that is open".to_string()))?.0)
                    }
                    other => return Err(Trouble::Wrong(format!("to = \"{other}\": there is people, council, farms, state and bank"))),
                };
                EditWhat::GiveCoin { to, coin }
            }
            "goods" => {
                let (good, amount) = (l.good("good")?, Amount::from_f64(l.number("amount")?));
                EditWhat::GiveGoods { town: l.town("town")?, good, amount }
            }
            "people" => {
                let people = l.number("people")? as i32;
                EditWhat::People { town: l.town("town")?, people }
            }
            "harvest" => {
                let times = l.number("times")?;
                EditWhat::Harvest { town: l.town("town")?, times }
            }
            "teach" => {
                let idea = l.idea()?;
                EditWhat::Teach { town: l.town("town")?, idea }
            }
            "unteach" => {
                let idea = l.idea()?;
                EditWhat::Unteach { town: l.town("town")?, idea }
            }
            "forbid_trade" => {
                let (good, forbid) = (l.good("good")?, l.yes("forbid")?);
                EditWhat::ForbidTrade { town: l.town("town")?, good, forbid }
            }
            "found_town" => {
                let people = l.number("people")?.max(0.0) as u32;
                EditWhat::FoundTown { at: l.spot("at")?, people }
            }
            "found_works" => {
                let (recipe, size) = (l.recipe()?, l.number_or("size", 1.0)? as f32);
                EditWhat::FoundWorks { at: l.spot("at")?, recipe, size }
            }
            "public" => {
                let name = l.text("build")?;
                let build = facts.build(&name).ok_or_else(|| unknown("build", &name, facts.find.build.keys().cloned()))?;
                let size = l.number_or("size", 1.0)? as f32;
                EditWhat::Public { at: l.spot("at")?, build, size }
            }
            "close" => EditWhat::Close { thing: if l.has("works") { l.works()? } else { Thing::Town(l.town("town")?) } },
            "shape" => {
                let to = if l.has("level_m") {
                    Shape::Level(l.number("level_m")? as f32)
                } else if l.has("raise_m") {
                    Shape::Raise(l.number("raise_m")? as f32)
                } else if l.yes("smooth")? {
                    Shape::Smooth
                } else {
                    return Err(Trouble::Wrong("say level_m, raise_m or smooth = true".to_string()));
                };
                EditWhat::Shape { edge: l.edge()?, to }
            }
            "lay_ore" => {
                let name = l.text("ore")?;
                let ore = *facts.find.ore.get(&name).ok_or_else(|| unknown("ore", &name, facts.find.ore.keys().cloned()))?;
                let origin = l.origin(ore)?;
                let (top_m, thick_m, grade) = (l.number_or("top_m", 10.0)? as f32, l.number_or("thick_m", 3.0)? as f32, l.number_or("grade", 0.5)? as f32);
                EditWhat::LayOre { ore, origin, edge: l.edge()?, top_m, thick_m, grade }
            }
            "take_ore" => EditWhat::TakeOre { bed: l.bed()? },
            "soil" => {
                let times = l.number("times")? as f32;
                EditWhat::Soil { edge: l.edge()?, times }
            }
            "cover" => {
                let what: Use = l.kind("use")?;
                EditWhat::Cover { edge: l.edge()?, what }
            }
            "clear" => {
                let what: SiteUse = l.kind("use")?;
                EditWhat::Clear { site: SiteId(l.number("site")? as u32), what }
            }
            "way" => {
                let name = l.text("kind")?;
                let kind = *facts.find.way_kind.get(&name).ok_or_else(|| unknown("kind of way", &name, facts.find.way_kind.keys().cloned()))?;
                let via = if l.has("via") { l.spots("via")? } else { Vec::new() };
                let offered = if l.has("offered") { l.yes("offered")? } else { false };
                EditWhat::Way { kind, from: l.spot("from")?, via, to: l.spot("to")?, offered }
            }
            "forbid" => {
                let good = if l.has("good") { Some(l.good("good")?) } else { None };
                let recipe = if l.has("recipe") { Some(l.recipe()?) } else { None };
                if good.is_none() && recipe.is_none() { return Err(Trouble::Wrong("forbid what? say good or recipe".to_string())); }
                EditWhat::Forbid { good, recipe, forbid: l.yes("forbid")? }
            }
            "recipe" => EditWhat::Recipe { recipe: l.recipe()?, takes: l.good("takes")?, amount: l.number("amount")? },
            "hold_idea" => EditWhat::HoldIdea { idea: l.idea()?, hold: l.yes("hold")? },
            "idea_year" => EditWhat::IdeaYear { idea: l.idea()?, year: l.number("year")? as i32 },
            "law" => {
                let name = l.text("law")?;
                let law = *facts.find.law.get(&name).ok_or_else(|| unknown("law", &name, facts.find.law.keys().cloned()))?;
                let answers = &facts.laws[law].answers;
                let wanted = l.text("answer")?;
                let answer = answers.iter().position(|a| a.name == wanted).ok_or_else(|| unknown("answer", &wanted, answers.iter().map(|a| a.name.clone())))?;
                EditWhat::Law { law, answer: answer as u8 }
            }
            "given" => {
                let key = l.text("key")?;
                if !world::all_givens().iter().any(|g| g.key == key) { return Err(Trouble::Wrong(unknown("given number", &key, world::all_givens().iter().map(|g| g.key.to_string())))); }
                EditWhat::Given { key, value: l.number("value")? }
            }
            "one_coin" => EditWhat::OneCoin { luck: l.number_or("luck", 1.0)? as u64 },
            other => return Err(Trouble::Wrong(format!("nobody knows what \"{other}\" is; `iso-run edits --help` lists what can be done"))),
        })
    }
}

impl Looking<'_> {
    fn has(&self, key: &str) -> bool { self.with.contains_key(key) }
    fn text(&self, key: &str) -> Result<String, Trouble> {
        match self.with.get(key) {
            Some(Value::String(text)) => Ok(text.clone()),
            Some(Value::Integer(n)) => Ok(n.to_string()),
            _ => Err(Trouble::Wrong(format!("{key} is missing"))),
        }
    }
    fn number(&self, key: &str) -> Result<f64, Trouble> { self.with.get(key).and_then(number).ok_or(Trouble::Wrong(format!("{key} is missing, or no number"))) }
    fn number_or(&self, key: &str, usual: f64) -> Result<f64, Trouble> { if self.has(key) { self.number(key) } else { Ok(usual) } }
    /// What is not said is true: `what = "forbid"` alone forbids.
    fn yes(&self, key: &str) -> Result<bool, Trouble> {
        match self.with.get(key) {
            None => Ok(key != "smooth"),
            Some(Value::Boolean(b)) => Ok(*b),
            Some(_) => Err(Trouble::Wrong(format!("{key} is true or false"))),
        }
    }
    /// A plain choice, by the name it has in the program, small letters and all.
    fn kind<T: for<'de> Deserialize<'de>>(&self, key: &str) -> Result<T, Trouble> {
        let text = self.text(key)?;
        let named: String = text
            .split('_')
            .map(|word| {
                let mut letters = word.chars();
                letters.next().map_or(String::new(), |first| first.to_uppercase().collect::<String>() + letters.as_str())
            })
            .collect();
        Value::String(named).try_into().map_err(|e: toml::de::Error| Trouble::Wrong(format!("{key} = \"{text}\": {e}")))
    }

    fn good(&self, key: &str) -> Result<GoodId, Trouble> {
        let name = self.text(key)?;
        Ok(self.facts.good(&name).ok_or_else(|| ware(self.facts, &name).err().unwrap_or_else(|| format!("\"{name}\" is no good")))?)
    }
    fn idea(&self) -> Result<IdeaId, Trouble> {
        let name = self.text("idea")?;
        Ok(self.facts.idea(&name).ok_or_else(|| unknown("idea", &name, self.facts.find.idea.keys().cloned()))?)
    }
    fn recipe(&self) -> Result<RecipeId, Trouble> {
        let name = self.text("recipe")?;
        let all = &self.facts.recipes;
        Ok(all.iter().find(|(_, r)| r.name == name).map(|(id, _)| id).ok_or_else(|| unknown("recipe", &name, all.rows().iter().map(|r| r.name.clone())))?)
    }

    fn region(&self) -> Result<(&Board, &Land), Trouble> { self.region.ok_or(Trouble::Later("towns and places are known when the region stands".to_string())) }

    fn town(&self, key: &str) -> Result<TownId, Trouble> {
        let name = self.text(key)?;
        let (board, _) = self.region()?;
        let found = match name.as_str() {
            "largest" => board.towns_alive().max_by_key(|(_, t)| t.people).map(|t| t.0),
            "smallest" => board.towns_alive().min_by_key(|(_, t)| t.people).map(|t| t.0),
            _ => match name.parse::<u32>() {
                Ok(n) => board.towns.get(TownId(n)).map(|_| TownId(n)),
                Err(_) => town(board, &name),
            },
        };
        Ok(found.ok_or_else(|| unknown("town", &name, board.towns_alive().map(|(_, t)| t.name.clone())))?)
    }
    fn works(&self) -> Result<Thing, Trouble> {
        let name = self.text("works")?;
        let (board, _) = self.region()?;
        let found = match name.parse::<u32>() {
            Ok(n) => board.works.get(WorksId(n)).map(|_| WorksId(n)),
            Err(_) => board.works.iter().find(|(_, w)| w.name.eq_ignore_ascii_case(&name)).map(|(id, _)| id),
        };
        Ok(Thing::Works(found.ok_or_else(|| unknown("works", &name, board.works.rows().iter().filter(|w| !w.name.is_empty()).map(|w| w.name.clone())))?))
    }

    fn spot(&self, key: &str) -> Result<Spot, Trouble> {
        match self.with.get(key) {
            Some(Value::Array(two)) => match two.iter().map(number).collect::<Option<Vec<f64>>>().as_deref() {
                Some([east, north]) => Ok(Spot::from_m(east * 1000.0, north * 1000.0)),
                _ => Err(Trouble::Wrong(format!("{key} wants [east, north] in kilometres"))),
            },
            Some(_) => {
                let town = self.town(key)?;
                Ok(self.region()?.0.towns[town].middle)
            }
            None => Err(Trouble::Wrong(format!("{key} is missing"))),
        }
    }
    /// Several spots, each as east and north in kilometres.
    fn spots(&self, key: &str) -> Result<Vec<Spot>, Trouble> {
        let wrong = || Trouble::Wrong(format!("{key} wants [[east, north], ...] in kilometres"));
        let Some(Value::Array(all)) = self.with.get(key) else { return Err(wrong()) };
        all.iter()
            .map(|v| match v {
                Value::Array(two) => match two.iter().map(number).collect::<Option<Vec<f64>>>().as_deref() {
                    Some([east, north]) => Ok(Spot::from_m(east * 1000.0, north * 1000.0)),
                    _ => Err(wrong()),
                },
                _ => Err(wrong()),
            })
            .collect()
    }
    /// A square round a spot.
    fn edge(&self) -> Result<Ring, Trouble> {
        let wide = self.number_or("wide_km", 2.0)? * 1000.0;
        Ok(Ring::rectangle(self.spot("at")?, wide, wide, 0.0))
    }
    fn bed(&self) -> Result<BedId, Trouble> {
        if self.has("bed") { return Ok(BedId(self.number("bed")? as u32)); }
        let at = self.spot("at")?;
        let (_, land) = self.region()?;
        let nearest = land.beds.iter().min_by(|a, b| at.far(a.1.edge.middle()).total_cmp(&at.far(b.1.edge.middle())));
        Ok(nearest.map(|(id, _)| id).ok_or("there is no ore under this region".to_string())?)
    }
    /// As the facts say this ore is formed most often.
    fn origin(&self, ore: OreId) -> Result<Origin, Trouble> { Ok(self.facts.ores[ore].formed.first().map(|f| f.origin).ok_or("the facts do not say how this ore is formed".to_string())?) }
}

fn number(v: &Value) -> Option<f64> {
    match v {
        Value::Integer(n) => Some(*n as f64),
        Value::Float(x) => Some(*x).filter(|x| x.is_finite()),
        _ => None,
    }
}
