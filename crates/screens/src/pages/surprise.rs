//! Surprise me: one number becomes a planet, a start, one change to the region, and a
//! question to watch. "Coal: none. What do people burn once the near woods are cut?"
//!
//! The change is an ordinary edit, made when the region is there, and can be taken back. A
//! friend who types the same number gets the same game.

use super::{Ctx, State};
use crate::act::{Act, Side};
use crate::globe::PRESETS;
use crate::parts::*;
use crate::running::Running;
use crate::{Page, pages::RAIL};
use base::*;
use board::{Beginning, Edit, EditWhat, Start, Thing};
use game::{Game, Order};
use planet::Settings;
use record::Sight;
use ui::{El, TextLook};

/// The question of a game that was begun by a number.
#[derive(Clone, Debug)]
pub(crate) struct Asked {
    pub number: u64,
    which: usize,
    /// Filled in when the region is there: the town, the good.
    pub said: Option<Said>,
    /// And the change itself, which may be several edits.
    made: Vec<EditWhat>,
}

impl Asked {
    /// Where its edits stand in the list, as far as they are in force. The player may have made others since, and taken some of these back.
    fn in_force(&self, edits: &[Edit]) -> Vec<usize> { self.made.iter().filter_map(|m| edits.iter().position(|e| !e.off && e.what == *m)).collect() }
}

/// One kind of surprise: the change it makes, what goes into its question, and where the
/// answer can be watched. The question itself stands under `surprise.<key>`.
struct Kind {
    key: &'static str,
    /// What it changes, and the names in the question. None where this region has nothing
    /// to change in that way; then the next kind is tried.
    change: fn(&Sight, Chance) -> Option<(Vec<EditWhat>, Vec<Arg>)>,
    pages: &'static [Page],
    views: &'static [&'static str],
}

static KINDS: [Kind; 12] = [
    Kind { key: "no_coal", change: no_coal, pages: &[Page::Goods, Page::Ideas], views: &["woods", "price"] },
    Kind { key: "main_trade", change: main_trade, pages: &[Page::Towns, Page::People], views: &["growth", "moving"] },
    Kind { key: "no_railway", change: no_railway, pages: &[Page::Ideas, Page::Towns], views: &["traffic", "hours"] },
    Kind { key: "early", change: early, pages: &[Page::Ideas, Page::Goods], views: &["known", "works"] },
    Kind { key: "rent_to_all", change: rent_to_all, pages: &[Page::Government, Page::People], views: &["rent", "tax"] },
    Kind { key: "ore_hill", change: ore_hill, pages: &[Page::Goods, Page::Towns], views: &["deposits", "works"] },
    Kind { key: "poor_soil", change: poor_soil, pages: &[Page::Towns, Page::Goods], views: &["soil", "goes"] },
    Kind { key: "small_town_learns", change: small_town_learns, pages: &[Page::Ideas, Page::Towns], views: &["known", "growth"] },
    Kind { key: "treasure", change: treasure, pages: &[Page::Money, Page::Towns], views: &["wage", "price"] },
    Kind { key: "no_town", change: no_town, pages: &[Page::Towns], views: &["markets", "growth"] },
    Kind { key: "new_town", change: new_town, pages: &[Page::Towns, Page::People], views: &["land_use", "moving"] },
    Kind { key: "school", change: school, pages: &[Page::People, Page::Government], views: &["group", "ideas_known"] },
];

fn towns(s: &Sight) -> Vec<TownId> {
    let mut all: Vec<(u32, TownId)> = s.board.towns_alive().map(|(id, t)| (t.people, id)).collect();
    all.sort_by_key(|t| (std::cmp::Reverse(t.0), t.1));
    all.into_iter().map(|t| t.1).collect()
}

/// The fuels that are dug, all of them.
fn no_coal(s: &Sight, _: Chance) -> Option<(Vec<EditWhat>, Vec<Arg>)> {
    let all = &s.facts;
    let dug: Vec<GoodId> = ["coal", "black_coal", "coking_coal", "brown_coal", "anthracite"].iter().filter_map(|k| all.good(k)).collect();
    let coal = *dug.first()?;
    Some((dug.iter().map(|g| EditWhat::Forbid { good: Some(*g), recipe: None, forbid: true }).collect(), vec![Arg::Good(coal)]))
}

/// What the largest town sends most of to others this month, by value.
fn main_trade(s: &Sight, _: Chance) -> Option<(Vec<EditWhat>, Vec<Arg>)> {
    let town = *towns(s).first()?;
    let good = record::Record::default().known_for(s, town)?;
    Some((vec![EditWhat::ForbidTrade { town, good, forbid: true }], vec![Arg::Town(town), Arg::Good(good)]))
}

fn no_railway(s: &Sight, _: Chance) -> Option<(Vec<EditWhat>, Vec<Arg>)> {
    let idea = s.facts.idea("steam_railway")?;
    Some((vec![EditWhat::HoldIdea { idea, hold: true }], vec![Arg::Idea(idea)]))
}

/// An idea with a machine in it, sixty years before anybody had it.
fn early(s: &Sight, luck: Chance) -> Option<(Vec<EditWhat>, Vec<Arg>)> {
    let from = calendar::FIRST_YEAR + 40;
    let some: Vec<IdeaId> = s.facts.ideas.iter().filter(|(_, i)| (from..1920).contains(&i.year) && i.opens_recipes.len() + i.opens_builds.len() > 1).map(|(id, _)| id).collect();
    let idea = *some.get(luck.why("which idea").below(some.len() as u64) as usize)?;
    let year = s.facts.ideas[idea].year - 60;
    Some((vec![EditWhat::IdeaYear { idea, year: year.max(calendar::FIRST_YEAR) }], vec![Arg::Idea(idea)]))
}

fn rent_to_all(s: &Sight, _: Chance) -> Option<(Vec<EditWhat>, Vec<Arg>)> {
    let set = |law: &str, answer: &str| {
        let law = *s.facts.find.law.get(law)?;
        let answer = s.facts.laws[law].answers.iter().position(|a| a.name == answer)?;
        Some(EditWhat::Law { law, answer: answer as u8 })
    };
    Some((vec![set("tax_rent", "all_of_it")?, set("left_over", "everybody")?], Vec::new()))
}

/// Rich iron, close under a middling town.
fn ore_hill(s: &Sight, luck: Chance) -> Option<(Vec<EditWhat>, Vec<Arg>)> {
    let all = towns(s);
    let town = *all.get(all.len() / 3 + luck.why("which town").below((all.len() / 3).max(1) as u64) as usize)?;
    let ore = ["magnetite", "hematite"].iter().find_map(|k| s.facts.find.ore.get(*k)).copied()?;
    let formed = s.facts.ores[ore].formed.first()?;
    let at = s.board.towns[town].middle.step(luck.why("which way").between(0.0, maths::TAU), 4000.0);
    let edge = crate::tool::painted(&[at], 2600.0)?;
    let lay = EditWhat::LayOre { ore, origin: formed.origin, edge, top_m: 12.0, thick_m: 14.0, grade: formed.grade[0] as f32 };
    Some((vec![lay], vec![Arg::Ore(ore), Arg::Town(town)]))
}

fn poor_soil(s: &Sight, _: Chance) -> Option<(Vec<EditWhat>, Vec<Arg>)> {
    let town = *towns(s).first()?;
    let edge = crate::tool::painted(&[s.board.towns[town].middle], 24_000.0)?;
    Some((vec![EditWhat::Soil { edge, times: 0.5 }], vec![Arg::Town(town)]))
}

fn small_town_learns(s: &Sight, luck: Chance) -> Option<(Vec<EditWhat>, Vec<Arg>)> {
    let town = *towns(s).last()?;
    let soon: Vec<IdeaId> = s.facts.ideas.iter().filter(|(_, i)| (calendar::FIRST_YEAR + 5..calendar::FIRST_YEAR + 80).contains(&i.year) && !i.opens_recipes.is_empty()).map(|(id, _)| id).collect();
    let idea = *soon.get(luck.why("which idea").below(soon.len() as u64) as usize)?;
    Some((vec![EditWhat::Teach { town, idea }], vec![Arg::Town(town), Arg::Idea(idea)]))
}

/// As much coin as the whole town holds, once more, shared out by heads.
fn treasure(s: &Sight, _: Chance) -> Option<(Vec<EditWhat>, Vec<Arg>)> {
    let town = *towns(s).first()?;
    let all: f64 = s.board.groups.rows().iter().filter(|g| g.town == town && g.gone.is_none()).map(|g| g.coin.to_f64()).sum();
    let edits = vec![EditWhat::GiveTown { town, coin: Coin::from_f64(all) }];
    (!edits.is_empty()).then(|| (edits, vec![Arg::Town(town)]))
}

fn no_town(s: &Sight, _: Chance) -> Option<(Vec<EditWhat>, Vec<Arg>)> {
    let all = towns(s);
    let town = *all.get(1).or(all.first())?;
    Some((vec![EditWhat::Close { thing: Thing::Town(town) }], vec![Arg::Town(town)]))
}

/// Two thousand people on empty ground, as far from everybody as land goes.
fn new_town(s: &Sight, _: Chance) -> Option<(Vec<EditWhat>, Vec<Arg>)> {
    let far = |at: Spot| s.board.towns_alive().map(|(_, t)| t.middle.far(at)).fold(f64::INFINITY, f64::min);
    let at = s.land.in_use().filter(|(_, t)| !t.is_water() && t.slope < 0.08 && t.soil > 0.3).map(|(_, t)| (far(t.middle), t.middle)).filter(|f| f.0.is_finite()).max_by(|a, b| a.0.total_cmp(&b.0))?.1;
    Some((vec![EditWhat::FoundTown { at, people: 2000 }], vec![Arg::Spot(at)]))
}

fn school(s: &Sight, _: Chance) -> Option<(Vec<EditWhat>, Vec<Arg>)> {
    let law = *s.facts.find.law.get("school")?;
    let answer = (s.facts.laws[law].answers.len() / 2) as u8;
    Some((vec![EditWhat::Law { law, answer }], vec![Arg::Law(law)]))
}

// ---------------------------------------------------------------- from a number to a game

/// Whatever is typed is a number: figures as they stand, words by their letters.
pub(crate) fn number_of(text: &str) -> Option<u64> {
    let text = text.trim();
    if text.is_empty() { return None; }
    Some(text.parse::<u64>().unwrap_or_else(|_| key_of(&text.to_lowercase()).0 % 1_000_000))
}

fn settings(number: u64) -> Settings {
    let luck = Chance::new(number).why("surprise planet");
    let mut s = Settings { seed: number, ..Settings::default() };
    let preset = PRESETS[luck.why("kind").below(PRESETS.len() as u64) as usize];
    for (name, value) in preset.1 {
        if let Some(k) = planet::knobs().iter().find(|k| k.name == *name) { (k.set)(&mut s, *value); }
    }
    s
}

impl State {
    /// The planet is made on the page of planets, before the player's eyes; the game begins
    /// by itself when it is done.
    pub(crate) fn surprise(&mut self, number: u64) {
        if self.facts().is_none() { return; }
        self.globe.settings = settings(number);
        // Whatever size was chosen before: the same number is the same game for everybody.
        self.globe.size = planet::Size::Usual;
        self.globe.name.clear();
        self.globe.planet = None;
        self.puts.insert("surprise.number".to_string(), number.to_string());
        self.make_planet(false);
        self.at = super::Where::Planets;
    }

    /// Looks whether a surprise is on its way and its planet and region are ready.
    pub(crate) fn surprise_goes_on(&mut self) {
        let Some(number) = self.puts.get("surprise.number").and_then(|n| n.parse::<u64>().ok()) else { return };
        if self.globe.busy() { return; }
        // Stopped, or another planet was made in its place.
        if self.globe.settings.seed != number { self.puts.remove("surprise.number"); return; }
        let (Some(planet), Some(region), Some(facts)) = (self.globe.planet.clone(), self.globe.region.clone(), self.facts().cloned()) else { return };
        self.puts.remove("surprise.number");
        let luck = Chance::new(number).why("surprise start");
        let start = match luck.below(4) { 0 => Start::Settled, 1 => Start::NewLand, _ => Start::HalfSettled };
        let beginning = Beginning { start, settlers: start == Start::NewLand, seed: number, ..Beginning::default() };
        let name = self.say(&Said::new("surprise.name").with(Arg::Name(number.to_string())));
        let which = Chance::new(number).why("surprise kind").below(KINDS.len() as u64) as usize;
        self.begin_game(Game::new(name, planet, region, facts, beginning), Some(Asked { number, which, said: None, made: Vec::new() }));
    }
}

/// The region is there: the change is made, and the card with the question opens.
pub(crate) fn begun(run: &mut Running) {
    let (Some(asked), Some(sight)) = (run.surprise.clone(), run.sight.clone()) else { return };
    let luck = Chance::new(asked.number).why("surprise change");
    for step in 0..KINDS.len() {
        let which = (asked.which + step) % KINDS.len();
        let kind = &KINDS[which];
        let Some((edits, names)) = (kind.change)(&sight, luck) else { continue };
        if edits.is_empty() { continue; }
        for e in &edits { run.order(Order::Edit(e.clone())); }
        let said = names.iter().cloned().fold(Said::new(format!("surprise.{}", kind.key)), Said::with);
        // What the question is about is chosen, so that maps and pages turn to it.
        for n in &names {
            match n {
                Arg::Good(g) => run.choice.good = Some(*g),
                Arg::Ore(o) => run.choice.good = sight.facts.ores.get(*o).map(|o| o.good),
                Arg::Idea(i) => run.choice.idea = Some(*i),
                Arg::Town(t) => run.choice.place = Some(Thing::Town(*t)),
                _ => {}
            }
        }
        run.surprise = Some(Asked { which, said: Some(said), made: edits, ..asked });
        run.show(Some(Side::Surprise));
        return;
    }
    run.surprise = None;
}

/// On the start page: the number, before anything is made.
pub(crate) fn before(st: &State) -> El<Act> {
    let ready = st.facts().is_some();
    let typed = st.typed("surprise.number").to_string();
    let go = |word: &str, act: Act| if ready { tipped(st.w(word), act, tip("start.surprise")) } else { off(st.w(word), tip("start.surprise").says(Said::new("start.physics"))) };
    column(8.0, vec![
        row(8.0, vec![fill(term(st.w("start.surprise"), TextLook::Heading, tip("start.surprise"))), mark(st.icons.find("close"), 16.0, Act::Put("start.surprise".to_string(), String::new()), tip("close"))]),
        small(st.w("surprise.about")),
        go("surprise.any", Act::Surprise),
        faint(st.w("surprise.same")),
        row(6.0, vec![fill(El::Input { id: id("surprise.number"), text: typed.clone(), hint: st.w("surprise.number"), act: Act::SurpriseNumber }), match number_of(&typed) {
            Some(n) => go("surprise.go", Act::Put("surprise.go".to_string(), n.to_string())),
            None => off(st.w("surprise.go"), tip("surprise.number")),
        }]),
    ])
}

/// In the game: the question, and where its answer can be seen.
pub(crate) fn card(c: &Ctx) -> El<Act> {
    let Some(asked) = &c.run.surprise else { return small(c.w("surprise.none")) };
    let kind = &KINDS[asked.which];
    let mut out = vec![faint(c.say(&Said::new("surprise.name").with(Arg::Name(asked.number.to_string()))))];
    if let Some(said) = &asked.said {
        out.push(heading(c.say(said)));
        let asks = Said { word: Word::from(format!("{}.asks", said.word.0)), args: said.args.clone() };
        out.push(body(c.say(&asks)));
    }
    out.push(faint(c.w("surprise.watch")));
    let pages = kind.pages.iter().map(|p| {
        let word = RAIL.iter().find(|r| r.0 == *p).map_or("page.goods", |r| r.1);
        pictured(c.icon(word), c.w(word), false, Act::Open(*p), None)
    });
    let views = kind.views.iter().filter_map(|v| views::find(v)).map(|v| toggle(c.w(&v.view().name().0), c.run.views.iter().any(|x| x.view == v), Act::View(c.run.plain(v)), Some(tip(v.view().name()))));
    out.push(lines_of(6.0, 3, pages.chain(views).collect()));
    out.push(El::Space(6.0));
    let edits = asked.in_force(c.run.edits());
    let back = if edits.is_empty() { off(c.w("surprise.back"), tip("surprise.back")) } else { tipped(c.w("surprise.back"), Act::Order(Order::Switch { edits, off: true }), tip("surprise.back")) };
    out.push(row(6.0, vec![back, tipped(c.w("compare.begin"), Act::Compare(Day::FIRST), tip("compare.begin"))]));
    column(8.0, out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The last edit in the list was taken back, whoever had made it.
    #[test]
    fn what_is_taken_back_is_what_was_made() {
        let forbid = |n: u32| EditWhat::Forbid { good: Some(GoodId(n)), recipe: None, forbid: true };
        let edit = |what: EditWhat| Edit { day: Day::FIRST, what, off: false };
        let asked = Asked { number: 1, which: 0, said: None, made: vec![forbid(1), forbid(2)] };
        let mut edits = vec![edit(forbid(1)), edit(forbid(2)), edit(forbid(3))];
        assert_eq!(asked.in_force(&edits), [0, 1]);
        edits[0].off = true;
        assert_eq!(asked.in_force(&edits), [1]);
    }
}
