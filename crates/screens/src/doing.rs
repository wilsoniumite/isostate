//! Carries out what was clicked. Every [`Act`] is done here and nowhere else.

use crate::act::{Act, Pick, Side};
use crate::globe::{LAYERS, PRESETS, READY};
use crate::pages::{self, State, Sure, Where, last_day};
use crate::running::{Beside, Running};
use crate::tool::{Amounted, BRUSHES, Placing, Preview, Stroke, Tool};
use base::*;
use board::{EditWhat, Start, Thing};
use game::{Note, Order, Speed};
use planet::Region;
use scene::ball::BallLayer;

impl State {
    pub(crate) fn act(&mut self, act: Act) {
        match act {
            Act::Nothing => {}

            // ---------------------------------------------------- getting about
            Act::ToStart => { self.puts.remove("surprise.number"); self.go(Where::Start); }
            Act::ToPlanets => {
                // What the last game took is known by now.
                self.pace_coming = Some(pages::pace_of(&self.games));
                self.globe.kept = self.shelf.planets();
                self.globe.look_again();
                if self.globe.planet.is_none() && !self.globe.busy() {
                    // Something to look at right away: the first one on the shelf.
                    if let Some(first) = self.globe.kept.first().map(|p| p.path.clone()) { self.globe.open(first, &self.shelf); }
                }
                self.go(Where::Planets);
            }
            Act::ToBeginning => if self.globe.region.is_some() { self.go(Where::Beginning); },
            Act::ToGame => if self.run.is_some() { self.go(Where::Game); },
            Act::ToSettings => {
                self.puts.remove("settings.language.said");
                self.spoken = (self.tongues.all)(&self.shelf.folder);
                self.go(Where::Settings);
            }
            Act::ToCredits => self.go(Where::Credits),
            Act::ToWhatsNew => {
                self.kept.read = pages::whats_new::ITEMS.len();
                self.kept.keep(&self.shelf.folder);
                self.go(Where::WhatsNew);
            }
            Act::ToKeptGames => {
                self.games = self.shelf.games();
                self.typed.remove("games.trouble");
                self.go(Where::Games);
            }
            Act::Quit => self.quit = true,
            Act::Continue => self.go_on(),
            Act::Close => self.close(),
            Act::Back => match self.at {
                Where::Game => if let Some(run) = &mut self.run { run.go_back(); },
                _ => self.close(),
            },
            Act::Open(page) => {
                if self.run.is_none() { return; }
                self.go(Where::Game);
                if let Some(run) = &mut self.run {
                    let side = Some(Side::Page(page));
                    let same = run.side == side;
                    run.show(if same { None } else { side });
                    self.orders.forget_all();
                }
            }
            Act::Show(side) => match self.at {
                Where::Start => { self.puts.insert("start.surprise".to_string(), "open".to_string()); }
                _ => if let Some(run) = &mut self.run {
                    run.hidden = false;
                    run.show(Some(side));
                },
            },
            Act::Choose(thing) => if let Some(run) = &mut self.run {
                if run.side != Some(Side::Thing(thing)) { run.preview = None; }
                run.choose(thing);
                if let Thing::Good(g) = thing { step_chain(run, g); }
            },
            Act::ChooseGood(g) => self.act(Act::Choose(Thing::Good(g))),
            Act::ChooseIdea(i) => self.act(Act::Choose(Thing::Idea(i))),
            Act::GoTo(thing) => if let Some(run) = &mut self.run {
                if let Some((at, far)) = run.place_of(thing) {
                    let (x, y) = at.m();
                    // Coming from far off one goes near; from near by one stays as near as one is.
                    let far = far.min(run.camera.to.far.max(far * 0.3));
                    run.camera.go([x, y], Some(far));
                }
                run.choose(thing);
            },
            Act::GoToSpot(at) => if let Some(run) = &mut self.run {
                let (x, y) = at.m();
                let far = run.camera.to.far.min(6000.0);
                run.camera.go([x, y], Some(far));
            },
            Act::Follow(thing) => if let Some(run) = &mut self.run {
                let goes = run.camera.follow.is_some();
                run.camera.follow = if goes { None } else { run.mover.clone().filter(|m| m.of == thing) };
                if run.camera.follow.is_some() { run.camera.to.far = run.camera.to.far.min(700.0); }
            },
            Act::ChooseDay(day) => if let Some(run) = &mut self.run {
                run.choice.day = day;
                run.over_and_over = None;
                match day {
                    Some(d) if d > run.standing.day => run.order(Order::RunTo(d.min(last_day()))),
                    other => run.turn_to_day(other),
                }
            },
            Act::Find(text) => {
                self.typed.insert("find".to_string(), text);
                if let Some(run) = &mut self.run
                    && run.side != Some(Side::Find)
                {
                    run.show(Some(Side::Find));
                }
            }
            Act::Web(address) => open_outside(&address),

            // ---------------------------------------------------- planets
            Act::NewPlanet => {
                let seed = self.new_number();
                self.globe.new_number(seed);
                self.typed.remove("planet.number");
                self.make_planet(false);
            }
            Act::PlanetNumber(text) => {
                self.globe.keep_as = None;
                if let Some(n) = pages::surprise::number_of(&text) { self.globe.new_number(n); }
                self.typed.insert("planet.number".to_string(), text);
            }
            Act::Preset(n) => if let Some((_, turned)) = PRESETS.get(n) {
                let seed = self.globe.settings.seed;
                self.globe.settings = planet::Settings { seed, ..planet::Settings::default() };
                for (name, value) in *turned {
                    if let Some(k) = planet::knobs().iter().find(|k| k.name == *name) { (k.set)(&mut self.globe.settings, *value); }
                }
                // Whoever clicks on "Lakes" wants to see lakes: a trial shows within seconds what comes of it.
                self.globe.keep_as = None;
                self.typed.remove("planet.name");
                self.make_planet(true);
            },
            Act::Ready(n) => if let Some(which) = READY.get(n) {
                // Asked for on the first page it opens the page of planets, where it can be watched.
                for t in ["planet.name", "planet.number"] { self.typed.remove(t); }
                let name = self.w(&format!("planet.ready.{}", which.key));
                if self.at != Where::Planets { self.globe.kept = self.shelf.planets(); self.go(Where::Planets); }
                // In its first seconds the game still works out what can be made of what. A click
                // is not lost for that: it is carried out as soon as that is known.
                if self.facts().is_none() { self.globe.wanted = Some(n); return; }
                if self.globe.ready(which, name, &self.shelf) { self.make_planet(false); }
            },
            Act::MakePlanet => self.make_planet(false),
            Act::TryPlanet => self.make_planet(true),
            Act::StopMaking => if let Some(m) = &self.globe.making { m.stop(); },
            Act::RemakeFrom(age) => if let Some(facts) = self.facts().cloned() { self.globe.remake(&facts, age); },
            Act::KeepPlanet(name) => {
                self.typed.remove("planet.name");
                self.globe.keep(name, &self.shelf);
            }
            Act::OpenPlanet(path) => {
                self.typed.remove("planet.name");
                self.typed.remove("planet.number");
                self.globe.open(path, &self.shelf);
            }
            Act::DeletePlanet(path) => {
                if self.shelf.delete(&path).is_err() { self.globe.trouble = Some("planet.trouble.deleting".to_string()); }
                if self.globe.path.as_ref() == Some(&path) { self.globe.path = None; }
                self.globe.kept = self.shelf.planets();
            }
            Act::PlanetSetting { knob, to } => if let Some(k) = planet::knobs().get(knob) { (k.set)(&mut self.globe.settings, to); self.globe.keep_as = None; },
            Act::PlayAges => self.globe.play_ages(),
            Act::PlanetAge(age) => {
                self.globe.film = None;
                let n = self.globe.planet.as_ref().map_or(0, |p| p.ages.len());
                self.globe.age = age.filter(|a| *a < n);
            }
            Act::PlanetLayer(n) => self.globe.layer = LAYERS.get(n).map_or_else(|| BallLayer::Ore(OreId((n - LAYERS.len()) as u32)), |l| l.0),
            Act::PlanetFlat(flat) => {
                self.globe.flat = flat;
                self.globe.to.flat = flat;
            }
            Act::Heights(times) => self.globe.heights = times.clamp(1.0, 12.0),
            Act::PickRegion(at) => self.globe.pick_region(at),
            Act::StretchRegion([lat, lon, wide, tall]) => {
                let clock = self.clock;
                self.globe.set_region(Region::rectangle(planet::LatLon { lat, lon }, wide, tall), crate::globe::Came::Drawn, clock);
            }
            Act::SizeRegion(size) => if let Some(facts) = self.facts().cloned() { self.globe.resize(size, &facts); },
            Act::OfferRegion => if let Some(facts) = self.facts().cloned() { self.globe.offer(&facts); },
            Act::ClearRegion => self.globe.clear_region(),
            Act::BeginSetting(what, to) => match what.as_str() {
                "start" => self.begin.start = [Start::HalfSettled, Start::Settled, Start::NewLand][(to as usize).min(2)],
                "full" => self.begin.full = to.clamp(0.1, 3.0),
                "year" => self.begin.year = (to.round() as i32).clamp(calendar::FIRST_YEAR, board::Beginning::LAST_YEAR),
                "settlers" => self.begin.settlers = Some(to > 0.5),
                given => self.begin.givens.set(given, to),
            },
            Act::Name(name) => self.begin.name = name,
            Act::Start => self.start_game(),
            Act::Surprise => { let n = self.new_number(); self.surprise(n); }
            Act::SurpriseNumber(text) => { self.typed.insert("surprise.number".to_string(), text); }

            // ---------------------------------------------------- kept games
            Act::LoadGame(path) => {
                // The old one keeps itself first: it may be the very game that is opened.
                self.leave(false);
                self.load(path);
            }
            Act::CopyGame(path) => {
                if self.shelf.copy(&path).is_err() { self.typed.insert("games.trouble".to_string(), "games.trouble.copy".to_string()); }
                self.games = self.shelf.games();
            }
            Act::LiveAgain(path) => match self.facts().cloned().map(|f| self.shelf.again(&path, &f)) {
                // In its first seconds the game does not know yet what can be made of what.
                None => { self.typed.insert("games.trouble".to_string(), "start.physics".to_string()); }
                Some(Ok(new)) => { self.leave(false); self.games = self.shelf.games(); self.load(new); }
                Some(Err(_)) => { self.typed.insert("games.trouble".to_string(), "games.trouble".to_string()); }
            },
            Act::RenameGame(path, name) => {
                let name = name.trim();
                if !name.is_empty() && self.shelf.rename(&path, name).is_err() { self.typed.insert("games.trouble".to_string(), "games.trouble.rename".to_string()); }
                self.typed.remove("games.name");
                self.puts.remove("games.rename");
                self.games = self.shelf.games();
            }
            Act::DeleteGame(path) => {
                if self.behind.path.as_ref() == Some(&path) { self.behind.run = None; self.behind.path = None; }
                if self.shelf.delete(&path).is_err() { self.typed.insert("games.trouble".to_string(), "games.trouble.delete".to_string()); }
                self.games = self.shelf.games();
            }

            // ---------------------------------------------------- time
            Act::Order(order) => self.order(order),
            Act::PlayPause => if let Some(run) = &mut self.run {
                run.over_and_over = None;
                // In an earlier year the past runs on as it did, until it meets the present. To live
                // on from there otherwise is asked for by name, and so is the way back.
                run.order(if run.playing() { Order::Pause } else { Order::Play(run.speed) });
            },
            Act::Faster => self.pace(|s| s.faster()),
            Act::Slower => self.pace(|s| s.slower()),
            Act::Step(months) => if let Some(run) = &mut self.run {
                let at = run.day();
                let to = Day::of_month_count(at.month_count() + months);
                if to > run.standing.day { run.look_at(None); run.order(Order::RunTo(to)); } else {
                    if run.playing() { run.order(Order::Pause); }
                    let first = run.read.as_ref().and_then(|r| r.record.first()).unwrap_or(Day::FIRST);
                    run.turn_to_day((to < run.standing.day).then(|| to.max(first)));
                }
            },
            Act::Pull(year) => if let Some(run) = &mut self.run {
                run.over_and_over = None;
                run.pulled = Some(year);
                let day = day_of(year);
                if day < run.standing.day {
                    // By months while the land is near, by the year from the record otherwise.
                    run.look_at(Some(Day::of_month_count(day.month_count())));
                } else {
                    run.look_at(None);
                }
            },
            Act::LiveOn => if let Some(run) = &mut self.run
                && let Some(day) = run.standing.looking_at
            {
                run.order(Order::LiveOnFrom(day));
                run.look_at(None);
                run.choice.day = None;
            },
            Act::Season(season) => if let Some(run) = &mut self.run { run.season = season; },
            Act::Hour(hour) => if let Some(run) = &mut self.run { run.hour = hour.map(|h| h.rem_euclid(24.0)); },
            Act::Loop(years) => if let Some(run) = &mut self.run {
                if run.playing() { run.order(Order::Pause); }
                run.over_and_over = years;
                if years.is_none() { run.look_at(None); }
            },

            // ---------------------------------------------------- maps
            Act::View(chosen) => if let Some(run) = &mut self.run { run.put_on(chosen); },
            Act::Unview(n) => if let Some(run) = &mut self.run { if n < run.views.len() { run.views.remove(n); } },
            Act::Swap(old, new) => if let Some(v) = self.run.as_mut().and_then(|r| r.views.iter_mut().find(|v| **v == *old)) { *v = *new; },
            Act::ViewSet(n) => if let Some(run) = &mut self.run
                && let Some(sight) = &run.sight
            {
                let come = views::sets(sight);
                let set = come.get(n).or_else(|| self.kept.sets.get(n.wrapping_sub(come.len())));
                if let Some(set) = set { run.views = set.views.clone(); }
            },
            Act::KeepSet(name) => if let Some(run) = &self.run {
                self.kept.sets.push(views::Set { name: Word::from(name), views: run.views.clone() });
                self.kept.keep(&self.shelf.folder);
                self.typed.remove("set.name");
            },
            Act::DeleteSet(n) => {
                if n < self.kept.sets.len() { self.kept.sets.remove(n); }
                self.kept.keep(&self.shelf.folder);
            }
            Act::Compare2(day) => if let Some(run) = &mut self.run { run.beside = day.map(Beside::Year); },
            Act::BesideGood(g) => if let Some(run) = &mut self.run { run.beside = Some(Beside::Good(g)); },
            Act::BesideHistory => if let Some(run) = &mut self.run { run.beside = Some(Beside::History); },
            Act::Slice(open) => if let Some(run) = &mut self.run { run.open_cut(open); },
            Act::HideAll(hide) => if let Some(run) = &mut self.run { run.hidden = hide; },
            Act::PictureSheet => if let Some(run) = &mut self.run {
                self.shots.sheet = pages::maps::Sheets::begin(run, &self.shelf.folder);
            },
            Act::Film => if let Some(run) = &mut self.run {
                if self.shots.film.is_none() { self.shots.film = crate::film::Film::begin(run, &self.shelf.folder); }
            },
            Act::StopFilm => if let (Some(run), Some(film)) = (&mut self.run, self.shots.film.take()) { film.end(run, &self.words); },
            Act::Picture => if let Some(run) = &self.run {
                let name = format!("{} {}.png", run.game.name, run.day().year());
                self.shots.of_view.push(self.shelf.folder.join("pictures").join(safe(&name)));
            },

            Act::PicturePage => if let Some(run) = &self.run {
                let name = format!("{} {} page.png", run.game.name, run.day().year());
                self.shots.with_pages.push(self.shelf.folder.join("pictures").join(safe(&name)));
            },

            // ---------------------------------------------------- changing
            Act::Edit(what) => self.edit(what),
            Act::EditWith(thing, what) => if let Some(run) = &mut self.run {
                run.placing = None;
                run.preview = None;
                let same = run.tool.as_ref().is_some_and(|t| t.thing == thing && t.what == what);
                run.tool = (!same).then(|| Tool::new(thing, what));
            },
            Act::ChangeHere(thing, what, pick) => {
                let mouse = self.mouse.at;
                let Some(run) = &mut self.run else { return };
                run.placing = None;
                run.preview = None;
                // From the list of all that can be changed to one of them: the form stays where the list was.
                let at = run.tool.as_ref().filter(|t| t.thing == thing && t.what.is_empty()).and_then(|t| t.at).unwrap_or(mouse);
                run.tool = Some(Tool { at: Some(at), ..Tool::new(thing, what.to_string()) });
                if let Some(pick) = pick { self.pick(pick); }
                let writes = match what { "rename" => "tool.text", "coin" | "people" => "tool.amount", "goods" if pick.is_some() => "tool.amount", _ => "" };
                if !writes.is_empty() { self.focus = Some(crate::parts::id(writes)); }
            }
            Act::DrawArea => if let Some(run) = &mut self.run { run.tool = None; run.preview = None; run.placing = Some(Placing::Area { points: Vec::new() }); },
            Act::LetGoOfArea => if let Some(run) = &mut self.run { run.area = None; if run.side == Some(Side::Area) { run.show(None); } },
            Act::CloseTool => if let Some(run) = &mut self.run { run.tool = None; run.placing = None; run.preview = None; },
            Act::Amount(written) => if let Some(t) = self.run.as_mut().and_then(|r| r.tool.as_mut()) { t.pick_amount(&written); },
            Act::Tool(pick) => self.pick(pick),
            Act::DoTool => {
                let edits = self.game_ctx().map(|c| pages::editing::edits(&c)).unwrap_or_default();
                let any = !edits.is_empty();
                for e in edits { self.edit(e); }
                if any && let Some(run) = &mut self.run { run.tool = None; }
            }
            Act::EditDay(day) => if let Some(run) = &mut self.run { run.edit_day = day; },
            Act::Brush(what) => self.brush(what),

            // ---------------------------------------------------- tables and graphs
            Act::Sort(table, column) => {
                let was = self.sorts.get(&table).copied();
                // Names and years begin with the small, numbers with the large, and what is left over with what is lacking; the same head
                // clicked again turns the table round.
                let short_first = table == crate::parts::id("goods") && column == crate::pages::goods::BALANCE;
                let large = match was { Some((c, large)) if c == column => !large, _ => column != 0 && !short_first };
                self.sorts.insert(table, (column, large));
                self.orders.forget(table);
            }
            Act::Star(good) => if let Some(name) = self.run.as_ref().and_then(|r| Some(r.sight.as_ref()?.facts.goods.get(good)?.name.clone())) {
                if !self.kept.stars.remove(&name) { self.kept.stars.insert(name); }
                self.kept.keep(&self.shelf.folder);
                self.orders.forget_all();
            },
            Act::Span(years) => if let Some(run) = &mut self.run { run.span = years; },
            Act::ByRatio(on) => if let Some(run) = &mut self.run { run.by_ratio = on; },
            Act::Pin(thing) => if let Some(run) = &mut self.run {
                if let Some(n) = run.pins.iter().position(|p| *p == thing) { run.pins.remove(n); } else {
                    // Up to four can be told apart on one graph.
                    if run.pins.len() >= 4 { run.pins.remove(0); }
                    run.pins.push(thing);
                    run.graph_out = true;
                }
            },
            Act::Setting(name, value) => self.set(&name, &value),
            Act::KeyFor(what) => self.key_for = Some(what),
            Act::WriteWords => {
                let said = match (self.tongues.write)(&self.shelf.folder) {
                    Ok(file) => self.say(&Said::new("settings.language.written").with(Arg::Name(file.display().to_string()))),
                    Err(why) => self.say(&Said::new("settings.language.not_written").with(Arg::Name(why))),
                };
                self.puts.insert("settings.language.said".to_string(), said);
                self.spoken = (self.tongues.all)(&self.shelf.folder);
            }
            Act::LookUp(series) => {
                for old in ["figures.over", "figures.by", "figures.said", "figures.where"] { self.puts.remove(old); }
                let (series, town) = series.split_once('@').map_or((series.as_str(), None), |(s, t)| (s, Some(t)));
                if let Some(t) = town { self.puts.insert("figures.where".to_string(), t.to_string()); }
                self.puts.insert("figures.first".to_string(), series.to_string());
                self.act(Act::Show(Side::Figures));
            }
            Act::WriteFigures => {
                let sheet = self.game_ctx().map(|c| crate::pages::lookup::sheet(&c));
                if let Some((name, text)) = sheet {
                    let folder = self.shelf.folder.join("figures");
                    let file = folder.join(safe(&format!("{name}.csv")));
                    let done = std::fs::create_dir_all(&folder).and_then(|_| std::fs::write(&file, text));
                    let said = match done {
                        Ok(()) => Said::new("figures.written").with(Arg::Name(file.display().to_string())),
                        Err(why) => Said::new("figures.not_written").with(Arg::Name(why.to_string())),
                    };
                    let said = self.say(&said);
                    self.puts.insert("figures.said".to_string(), said);
                }
            }
            Act::Typed(field, text) => {
                if let Some(run) = &mut self.run {
                    match field.as_str() {
                        "note" => run.writing = Some(text.clone()),
                        "tool.find" => if let Some(t) = &mut run.tool { t.find = text.clone(); },
                        "tool.text" => if let Some(t) = &mut run.tool { t.text = text.clone(); },
                        _ => {}
                    }
                }
                if field == "begin.seed" && let Some(n) = pages::surprise::number_of(&text) { self.begin.seed = n; }
                self.typed.insert(field, text);
            }
            Act::Put(what, value) => self.put_down(what, value),

            // ---------------------------------------------------- questions, notes, the rest
            Act::Sure(act, asks) => self.sure = Some(Sure { act: *act, asks }),
            Act::Yes => if let Some(s) = self.sure.take() { self.act_now(s.act); },
            Act::No => self.sure = None,
            Act::WriteNote => if let Some(run) = &mut self.run {
                run.writing = if run.writing.is_some() { None } else { Some(String::new()) };
                self.typed.remove("note");
            },
            Act::KeepNote => self.keep_note(),
            Act::GoToNote(n) => if let Some(run) = &mut self.run
                && let Some(note) = run.game.notes.get(n).cloned()
            {
                let (x, y) = note.at.m();
                run.camera.go([x, y], Some(run.camera.to.far.min(5000.0)));
                run.turn_to_day((note.day < run.standing.day).then_some(note.day));
            },
            Act::Unslide(n) => if let Some(run) = &mut self.run { if n < run.slides.len() { run.slides.remove(n); } },
            Act::Compare(since) => if let Some(run) = &mut self.run {
                run.order(Order::Compare { since, coins: 5 });
                run.show(Some(Side::Compare));
            },
        }
    }

    /// Another speed, for this game and for the next one.
    fn pace(&mut self, to: fn(Speed) -> Speed) {
        let Some(run) = &mut self.run else { return };
        run.speed = to(run.speed);
        self.settings.speed = crate::name_of_speed(run.speed).to_string();
        if run.playing() { run.order(Order::Play(run.speed)); }
    }

    fn go(&mut self, to: Where) {
        if self.at == to { return; }
        self.down.clear();
        // Whoever leaves the game for another page finds it standing still.
        if self.at == Where::Game
            && let Some(run) = &self.run
            && run.playing()
        {
            run.order(Order::Pause);
        }
        if self.globe.film.is_some() { self.globe.play_ages(); }
        if to == Where::Start { self.leave(true); }
        self.at = to;
    }

    /// Lets go of the game, which keeps itself. Behind the start page the last one lives on.
    fn leave(&mut self, behind: bool) {
        let Some(run) = self.run.take() else { return };
        self.shots = Default::default();
        run.player.end();
        self.games = self.shelf.games();
        if behind { self.behind = pages::start::Behind::begin(&self.games); }
    }

    /// Escape: closes whatever was opened last.
    fn close(&mut self) {
        if self.sure.take().is_some() { return; }
        match self.at {
            Where::Game => {
                self.typed.remove("find");
                let Some(run) = &mut self.run else { return };
                if run.camera.follow.take().is_some() { return; }
                let had = [run.placing.take().is_some(), run.preview.take().is_some()];
                if had.contains(&true) { return; }
                if run.writing.take().is_some() { return; }
                if run.tool.take().is_some() { return; }
                if run.hidden { run.hidden = false; return; }
                run.show(None);
            }
            Where::Start => { self.puts.remove("start.surprise"); }
            Where::Planets => if self.globe.region.is_some() { self.globe.clear_region(); } else { self.go(Where::Start); },
            Where::Beginning => self.go(Where::Planets),
            Where::Loading => {}
            Where::Settings | Where::Credits | Where::WhatsNew | Where::Games => {
                let back = if self.run.is_some() { Where::Game } else { Where::Start };
                self.at = back;
            }
        }
    }

    /// A number nobody has thought of: from the clock of the computer, since nothing in the
    /// world depends on how it was drawn.
    fn new_number(&self) -> u64 {
        #[allow(clippy::disallowed_methods)]
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64);
        1 + Chance::new(now).why("a number").below(99_999)
    }

    pub(crate) fn make_planet(&mut self, trial: bool) {
        // The coarse planet behind the start page makes way for one that was asked for. And what is still being opened or
        // saved, or the physics in the first seconds of the game, are waited for: no click is lost for that.
        if let Some(m) = &self.globe.making { m.stop(); }
        let Some(facts) = self.facts().cloned().filter(|_| !self.globe.busy()) else { self.globe.next = Some(trial); return };
        self.globe.make(&facts, trial);
    }

    // ---------------------------------------------------------------- orders and edits

    /// Some orders reach back over years, and are asked about first.
    fn order(&mut self, order: Order) {
        let Some(run) = &mut self.run else { return };
        let (days, asks) = match &order {
            Order::Undo => {
                if run.edits().is_empty() { return; }
                match run.player.undo_drops() {
                    // Nothing is lived again, but a whole history goes.
                    Some((_, days)) => (days, "undo.sure.history"),
                    None => (run.player.days_again(None), "undo.sure"),
                }
            }
            Order::Switch { edits, .. } => (edits.iter().map(|e| run.player.days_again(Some(*e))).max().unwrap_or(0), "undo.sure"),
            _ => (0, "undo.sure"),
        };
        let years = days / calendar::DAYS_IN_YEAR;
        if years >= 1 {
            let asks = Said::new(asks).with(Arg::Number(f64::from(years), Unit::Years));
            self.sure = Some(Sure { act: Act::Order(order), asks });
            return;
        }
        self.order_now(order);
    }
    fn act_now(&mut self, act: Act) {
        match act {
            Act::Order(order) => self.order_now(order),
            act => self.act(act),
        }
    }
    fn order_now(&mut self, order: Order) {
        let Some(run) = &mut self.run else { return };
        match &order {
            Order::LookAt(day) => { run.turn_to_day(*day); run.choice.day = *day; run.over_and_over = None; return; }
            Order::Undo | Order::Switch { .. } | Order::LiveOnFrom(_) => run.lines.forget(),
            Order::StopComparing => run.beside = run.beside.filter(|b| *b != Beside::History),
            Order::SaveNow => self.shots.of_view.push(run.player.picture_path()),
            _ => {}
        }
        run.order(order);
    }

    fn edit(&mut self, what: EditWhat) {
        let Some(run) = &mut self.run else { return };
        // A change to an earlier year begins a second history there, and the first is kept.
        if let Some(day) = run.standing.looking_at {
            run.order(Order::LiveOnFrom(day));
            run.look_at(None);
            run.choice.day = None;
        }
        // The line on the map becomes the way itself, and the tool has done its work.
        if matches!(what, EditWhat::Way { .. }) { run.tool = None; }
        run.order(match run.edit_day { Some(day) if day > run.day() => Order::EditOn(day, what), _ => Order::Edit(what) });
        run.preview = None;
    }

    fn pick(&mut self, pick: Pick) {
        let Some(run) = &mut self.run else { return };
        let Some(t) = &mut run.tool else { return };
        match pick {
            Pick::Good(g) => t.good = Some(g),
            Pick::Idea(i) => t.idea = Some(i),
            Pick::Recipe(r) => t.recipe = Some(r),
            Pick::Build(b) => t.build = Some(b),
            Pick::Kind(k) => t.kind = Some(k),
            Pick::Ore(o) => t.ore = Some(o),
            Pick::Use(u) => t.ground = Some(u),
            Pick::Whom(w) => t.whom = w,
            Pick::Size(s) => t.size = s,
            Pick::Town(town) => t.town = Some(town),
        }
        t.find.clear();
        self.typed.remove("tool.find");
        // Between two towns the line is looked for as soon as both ends and the kind are known.
        if t.what == "way"
            && let (Thing::Town(a), Some(b), Some(kind), Some(sight)) = (t.thing, t.town, t.kind, &run.sight)
        {
            let ends = [a, b].map(|x| sight.board.towns.get(x).map_or(Spot::default(), |x| x.middle));
            run.preview = Some(Preview::start(run.player.game(), run.standing.shown, sight, kind, ends.to_vec(), true));
        }
    }

    /// Takes the brush, or whatever else is laid on the map, into the hand. `what` names it.
    fn brush(&mut self, what: Option<String>) {
        if what.as_deref() == Some("way.end") { self.end_way(); return; }
        let Some(run) = &mut self.run else { return };
        let Some(what) = what else { run.placing = None; return };
        let Some(sight) = run.sight.clone() else { return };
        let t = run.tool.clone();
        let (size, amount) = t.as_ref().map_or((1.0, Amounted::Nothing), |t| (t.size, t.amount));
        let width = |run: &Running| match &run.placing { Some(Placing::Brush { wide_m, .. }) => *wide_m, _ => BRUSHES[1] };
        let painting = |stroke: Stroke, wide_m: f64| Some(Placing::Brush { stroke, wide_m, points: Vec::new() });
        let wide_m = width(&*run);
        let steep = |by: f32| Stroke::Shape(land::Shape::Raise(by));
        run.placing = match what.as_str() {
            "town" => Some(Placing::Town { people: amount.of(500.0).unwrap_or(500.0).clamp(1.0, 1.0e6) as u32 }),
            "works" => t.and_then(|t| t.recipe).map(|recipe| Placing::Works { recipe, size }),
            "public" => t.and_then(|t| t.build).map(|build| Placing::Public { build, size }),
            "way" => t.and_then(|t| t.kind).map(|kind| Placing::Way { kind, points: Vec::new() }),
            "ore" => t.and_then(|t| t.ore).and_then(|ore| {
                let f = sight.facts.ores.get(ore)?.formed.first()?;
                let middle = |[a, b]: [f64; 2]| (a * 0.75 + b * 0.25) as f32;
                // As near to the surface as it ever lies, for whoever lays a bed wants somebody to dig there. In a game of December 2026 its player laid coal two hundred times in 1795, each
                // time three hundred metres down, where nobody could see it and no rope went.
                painting(Stroke::Ore { ore, grade: f.grade[1] as f32, thick_m: middle(f.thick_m), top_m: f.depth_m[0] as f32 }, wide_m)
            }),
            "take_ore" => painting(Stroke::TakeOre, wide_m),
            "cover" => t.and_then(|t| t.ground).and_then(|u| painting(Stroke::Cover(u), wide_m)),
            "soil" => painting(Stroke::Soil(amount.of(1.0).unwrap_or(1.5).clamp(0.0, 10.0) as f32), wide_m),
            "raise" => painting(steep(amount.of(10.0).unwrap_or(10.0) as f32), wide_m),
            "lower" => painting(steep(-(amount.of(10.0).unwrap_or(10.0) as f32)), wide_m),
            "level" => {
                let at = run.spot.unwrap_or_default();
                painting(Stroke::Shape(land::Shape::Level(sight.land.height(at))), wide_m)
            }
            "smooth" => painting(Stroke::Shape(land::Shape::Smooth), wide_m),
            wide => match (wide.strip_prefix("wide.").and_then(|n| n.parse::<usize>().ok()), run.placing.take()) {
                (Some(n), Some(Placing::Brush { stroke, .. })) => painting(stroke, BRUSHES[n.min(BRUSHES.len() - 1)]),
                (_, other) => other,
            },
        };
    }

    // ---------------------------------------------------------------- small things

    fn set(&mut self, name: &str, value: &str) {
        let number = value.parse::<f32>().ok();
        let s = &mut self.settings;
        match name {
            "full_screen" => s.full_screen = value == "yes",
            "quality" => s.quality = value.to_string(),
            "at_most" => s.at_most = value.parse().ok(),
            "hills" => if let Some(n) = number { s.hills = n.clamp(1.0, 3.0); },
            "papers" => s.papers = value.to_string(),
            "apart" => s.apart = value == "yes",
            "narrow_focus" => s.narrow_focus = value == "yes",
            "seasons" => s.seasons = value == "yes",
            "days" => s.days = value == "yes",
            "speed" => {
                s.speed = value.to_string();
                if let Some(run) = &mut self.run { run.speed = crate::speed_named(value); }
            }
            "text" => if let Some(n) = number { s.text = n.clamp(0.8, 2.0); },
            "language" => match (self.tongues.words)(value, &self.shelf.folder) {
                Ok(words) => {
                    s.language = value.to_string();
                    self.words = std::sync::Arc::new(words.clone());
                    self.new_words = Some(words);
                    self.puts.remove("settings.language.said");
                }
                // The one before stays, and the reason stands under the list.
                Err(why) => { self.puts.insert("settings.language.said".to_string(), why); }
            },
            "news" => if let Some(n) = s.news.iter().position(|k| k == value) { s.news.remove(n); } else { s.news.push(value.to_string()); },
            "keys" => s.keys = crate::keys::usual(),
            loud => if let (Some(kind), Some(n)) = (loud.strip_prefix("loud."), number) { s.loud.insert(kind.to_string(), n.clamp(0.0, 1.0)); },
        }
    }

    fn put_down(&mut self, what: String, value: String) {
        match what.as_str() {
            "surprise.go" => if let Ok(n) = value.parse::<u64>() { self.surprise(n); },
            "note.picture" => if let Some(run) = &mut self.run { run.note_picture = value == "yes"; },
            "cut.unknown" => if let Some(run) = &mut self.run {
                if let Some(cut) = &mut run.cut { cut.unknown_too = value == "yes"; }
                run.cut_again();
            },
            "cut.times" => if let Some(run) = &mut self.run {
                if let (Some(cut), Ok(n)) = (&mut run.cut, value.parse::<f32>()) { cut.times = n; }
                run.cut_again();
            },
            "maps" => if let Some(run) = &mut self.run { run.maps_out = value != "in"; },
            "graph" => if let Some(run) = &mut self.run { run.graph_out = value == "out"; },
            "loops" => if let Some(run) = &mut self.run {
                // The stretch between the two years last looked at, or the last forty.
                let to = run.standing.day;
                let from = run.choice.day.unwrap_or(to - 40 * calendar::DAYS_IN_YEAR);
                run.over_and_over = (value == "on" && from < to).then_some((from, to));
                if value != "on" { run.look_at(None); }
            },
            // From one card of the start page to the other with one click.
            "start.ready" => { self.puts.remove("start.surprise"); self.puts.insert(what, value); }
            // The question of a first evening leads to the page on which it is answered.
            "questions.without" => { self.puts.insert("people.tab".to_string(), "wants".to_string()); self.act(Act::Open(crate::Page::People)); }
            "chain" => if let (Some(run), Ok(n)) = (&mut self.run, value.parse::<usize>()) { run.chain.truncate(n); },
            _ => {
                // What was written is no longer what is shown.
                if what.starts_with("figures.") { self.puts.remove("figures.said"); }
                if value.is_empty() { self.puts.remove(&what); } else { self.puts.insert(what, value); }
                self.orders.forget_all();
            }
        }
    }

    fn keep_note(&mut self) {
        let folder = self.shelf.folder.join("pictures");
        let Some(run) = &mut self.run else { return };
        let Some(text) = run.writing.take().filter(|t| !t.trim().is_empty()) else { return };
        self.typed.remove("note");
        let at = Spot::from_m(run.camera.now.at[0], run.camera.now.at[1]);
        let picture = run.note_picture.then(|| {
            let name = format!("{} note {}.png", run.game.name, run.game.notes.len() + 1);
            folder.join(safe(&name))
        });
        if let Some(p) = &picture { self.shots.of_view.push(p.clone()); }
        run.order(Order::Note(Note { day: run.day(), at, text, picture }));
    }

    /// The button has let go of the timeline. After a pull the present comes back; a click on
    /// an earlier year stays there, and one beyond the present runs on to it.
    pub(crate) fn let_go_of_timeline(&mut self) {
        let dragged = self.mouse.pulled();
        let Some(run) = &mut self.run else { return };
        let Some(year) = run.pulled.take() else { return };
        let day = day_of(year);
        if day > run.standing.day {
            run.order(Order::RunTo(day.min(last_day())));
        } else if dragged {
            run.look_at(run.choice.day);
        } else {
            run.choice.day = Some(day).filter(|d| *d < run.standing.day);
            run.turn_to_day(run.choice.day);
        }
    }
}

/// The day at a place on the timeline.
pub(crate) fn day_of(year: f64) -> Day { Day(((year - f64::from(calendar::FIRST_YEAR)) * f64::from(calendar::DAYS_IN_YEAR)).round() as i32) }
pub(crate) fn year_of(day: Day) -> f64 { f64::from(calendar::FIRST_YEAR) + f64::from(day.0) / f64::from(calendar::DAYS_IN_YEAR) }

/// The trail of goods: a step on, or back to one that was passed.
fn step_chain(run: &mut Running, good: GoodId) {
    let sight = run.sight.clone();
    if let Some(n) = run.chain.iter().position(|g| *g == good) { run.chain.truncate(n + 1); return; }
    // Only a good that is made of the last one, or goes into it, goes on with the chain.
    let joined = run.chain.last().is_some_and(|last| sight.is_some_and(|s| pages::good_card::joined(&s.facts, *last, good)));
    if !joined { run.chain.clear(); }
    run.chain.push(good);
}

/// Hands an address to whatever opens pages on this computer. Nothing but pages of
/// Wikipedia is ever asked for.
fn open_outside(address: &str) {
    if !address.starts_with("https://en.wikipedia.org/wiki/") { return; }
    let mut command = if cfg!(windows) {
        let mut c = std::process::Command::new("rundll32");
        c.arg("url.dll,FileProtocolHandler");
        c
    } else if cfg!(target_os = "macos") {
        std::process::Command::new("open")
    } else {
        std::process::Command::new("xdg-open")
    };
    // Without a browser nothing opens, and there is nothing else to be done about it.
    let _ = command.arg(address).spawn();
}

/// A name that every kind of disc takes.
pub(crate) fn safe(name: &str) -> String { name.chars().map(|c| if c.is_alphanumeric() || " .-_".contains(c) { c } else { '-' }).collect() }
