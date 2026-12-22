//! Any view photographed by command (design page 16, "Pictures without a person"): a place,
//! a date, a distance, a map view. The same cameras take the same pictures before and after a
//! change, and the two are judged side by side.
//!
//! The game runs here as it does behind the window, on threads of its own, and is kept as it
//! would be. So the first picture of a year takes as long as living to it, and every further
//! one of the same game a few seconds.

use super::Command;
use super::args::{Args, numbers};
use super::edits::{Edits, Trouble};
use super::figures::town;
use super::names::{day, unknown, ware, written};
use super::planet::{fine, save};
use super::setup::{Setup, setup_help, shelf};
use crate::carried;
use crate::pace::now;
use base::*;
use draw::{Frame, Painter, Sheet, Shown};
use game::{Order, Player};
use record::Sight;
use scene::{Eye, Stage, When};
use screens::{Page, Screens, Settings};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;
use ui::Doing;
use views::{Asked, Chosen, Needs};

pub(crate) const VIEW: Command = Command {
    name: "view",
    short: "opens a view of a game and takes its picture",
    help: concat!(
        "
iso-run view: lives a game to a day, or takes a kept one, and photographs it.

  iso-run view --date 1850-06 --at largest --out town.png
  iso-run view --game \"saves/trials/games/Trial\" --date 1830 --map price:wheat --far 300000
  iso-run view --game \"saves/trials/games/Trial\" --cameras cameras.txt --out after/

  --game FOLDER     a kept game; nothing further down is needed then
  --date DAY        1860, 1860-06 or 1860-06-15 (default: a kept game's present, or 1755)
  --edits FILE      changes made on the way, for a new game
  --at PLACE        a town's name, \"largest\", or EAST,NORTH in kilometres from the middle
                    (default: the middle, from far enough to see it all)
  --far METRES      from the eye to the place (default 2500 over a town)
  --turn DEGREES    away from north, to the right (default 0)
  --tip DEGREES     down from level (default 42)
  --map NAME        a map view over the land: NAME, NAME:OF or NAME:OF@TOWN. Can be given
                    several times. `--maps` lists them
  --maps            lists every map view
  --hills X         how many times too tall the land is drawn (default 1.6)
  --season X        holds the season at a share of the year, 0 to 1
  --night           with its lamps lit
  --cut X           cuts the land open across the middle of the view, its depth drawn X times
                    too large, with the ores nobody has found
  --bare            without the names of towns and the figures of a map
  --page NAME       as a player sees it, with this page open: goods, towns, people, ideas,
                    money, government, news, edits or rules. In the season and the light of
                    the day itself
  --size WIDE,HIGH  (default 1600,900)
  --out FILE        (default view.png)
  --pace            tells how long one picture of the view takes once everything is there
  --cameras FILE    many pictures of one game: a line for each, its name and then the words
                    above from --at to --pace. --out is then a folder
",
        setup_help!()
    ),
    run,
};

/// One camera, before the region is there to look its place up in.
struct Camera { name: String, at: Option<String>, far: Option<f64>, turn: f32, tip: f32, maps: Vec<String>, hills: f32, season: Option<f32>, night: bool, bare: bool, cut: Option<f32>, pace: bool, page: Option<Page> }

impl Camera {
    fn from(name: String, args: &mut Args) -> Result<Camera, String> {
        Ok(Camera {
            name,
            at: args.text("at")?,
            far: args.numbers("far")?.and_then(|f| f.first().copied()),
            turn: args.number("turn", 0.0)?,
            tip: args.number("tip", 42.0)?,
            maps: args.texts("map")?,
            hills: args.number("hills", 1.6)?,
            season: args.numbers("season")?.and_then(|s| s.first().map(|s| s.rem_euclid(1.0) as f32)),
            night: args.flag("night"),
            bare: args.flag("bare"),
            pace: args.flag("pace"),
            cut: args.numbers("cut")?.and_then(|c| c.first().map(|c| *c as f32)),
            page: args.text("page")?.map(|p| page(&p)).transpose()?,
        })
    }
}

fn run(args: &mut Args) -> Result<(), String> {
    if args.flag("maps") {
        args.done()?;
        for v in views::views() { println!("{:<20} {:<12} wants {:?}", v.key, format!("{:?}", v.fold), v.needs); }
        return Ok(());
    }
    let kept = args.text("game")?;
    let date = args.text("date")?.map(|d| day(&d)).transpose()?;
    let size = args.numbers("size")?.unwrap_or(vec![1600.0, 900.0]);
    let [wide, high] = size[..] else { return Err("--size wants WIDE,HIGH".to_string()) };
    let out = args.text("out")?;
    let cameras = match args.text("cameras")? {
        None => vec![Camera::from(String::new(), args)?],
        Some(file) => cameras(Path::new(&file))?,
    };
    let edits = Edits::from(args)?;
    let player = match kept {
        Some(folder) => {
            args.done()?;
            Player::load(Path::new(&folder)).map_err(|e| e.to_string())?
        }
        None => {
            let shelf = shelf_beside(args)?;
            let setup = Setup::from(args)?;
            args.done()?;
            let folder = shelf.room_for("Trial");
            eprintln!("the game is kept in {}; --game takes further pictures of it", folder.display());
            Player::begin_in(setup.game("Trial"), &folder)
        }
    };
    let sight = bring_to(&player, date, &edits)?;

    let size = [wide as u32, high as u32];
    let many = cameras.len() > 1 || out.as_deref().is_some_and(|o| o.ends_with('/') || o.ends_with('\\'));
    let mut painter = Painter::without_window(fine()).map_err(|e| e.0)?;
    let file_of = |camera: &Camera| match (&out, many) {
        (Some(folder), true) => PathBuf::from(folder).join(format!("{}.png", if camera.name.is_empty() { "view" } else { camera.name.as_str() })),
        (None, true) => PathBuf::from(format!("{}.png", camera.name)),
        (Some(file), false) => PathBuf::from(file),
        (None, false) => PathBuf::from("view.png"),
    };
    // The screens take the game over for good, so theirs come last.
    let (of_pages, of_the_land): (Vec<&Camera>, Vec<&Camera>) = cameras.iter().partition(|c| c.page.is_some());
    let mut stage = Stage::usual();
    for camera in of_the_land { save(&file_of(camera), &photograph(&mut painter, &mut stage, &player, &sight, camera, size)?)?; }
    if of_pages.is_empty() { player.end(); } else { with_pages(&mut painter, player, &sight, &of_pages, size, &file_of)?; }
    Ok(())
}

fn page(name: &str) -> Result<Page, String> {
    const PAGES: [(&str, Page); 9] = [
        ("goods", Page::Goods),
        ("towns", Page::Towns),
        ("people", Page::People),
        ("ideas", Page::Ideas),
        ("money", Page::Money),
        ("government", Page::Government),
        ("news", Page::News),
        ("edits", Page::Edits),
        ("rules", Page::Rules),
    ];
    PAGES.iter().find(|p| p.0 == name).map(|p| p.1).ok_or_else(|| unknown("page", name, PAGES.iter().map(|p| p.0.to_string())))
}

/// The shelf is asked for by `Setup` as well, so the word is put back.
fn shelf_beside(args: &mut Args) -> Result<game::Shelf, String> {
    let shelf = shelf(args)?;
    args.put_back("shelf", &shelf.folder.display().to_string());
    Ok(shelf)
}

fn cameras(file: &Path) -> Result<Vec<Camera>, String> {
    let text = std::fs::read_to_string(file).map_err(|e| format!("{}: {e}", file.display()))?;
    let mut all = Vec::new();
    for (n, line) in text.lines().enumerate().filter(|(_, l)| !l.trim().is_empty() && !l.trim().starts_with('#')) {
        let mut args = Args::new(words_of(line));
        let wrong = |why: String| format!("{}, line {}: {why}", file.display(), n + 1);
        let name = args.next().ok_or_else(|| wrong("a camera begins with its name".to_string()))?;
        let camera = Camera::from(name, &mut args).map_err(wrong)?;
        args.done().map_err(wrong)?;
        all.push(camera);
    }
    if all.is_empty() { return Err(format!("{}: there is no camera in it", file.display())); }
    Ok(all)
}

/// Parts a line at its spaces, except between quotation marks.
fn words_of(line: &str) -> Vec<String> {
    let mut words = vec![String::new()];
    let mut quoted = false;
    for c in line.chars() {
        match c {
            '"' => quoted = !quoted,
            c if c.is_whitespace() && !quoted => words.push(String::new()),
            c => if let Some(last) = words.last_mut() { last.push(c); },
        }
    }
    words.retain(|w| !w.is_empty());
    words
}

// ---------------------------------------------------------------- the game

/// Lives a game to a day, or goes back to it, and gives the region as it stood.
fn bring_to(player: &Player, date: Option<Day>, edits: &Edits) -> Result<Arc<Sight>, String> {
    let first = wait(player, "the region", |p| p.sight())?;
    let present = player.standing().day;
    let to = date.unwrap_or(if present > Day::FIRST { present } else { Day::of(1755, Month(5), 15) });
    // Names in an edit are looked up on the evening before, as in a run.
    let mut days: Vec<Day> = edits.all.iter().map(|e| e.day).filter(|d| *d > present && *d <= to).collect();
    days.dedup();
    let facts = first.facts.clone();
    for day in days {
        run_to(player, day - 1)?;
        let sight = wait(player, "the evening before an edit", |p| p.sight().filter(|s| s.day >= day - 1))?;
        for e in edits.all.iter().filter(|e| e.day == day) {
            match e.make(&facts, Some((&*sight.board, &*sight.land))) {
                Ok(what) => player.order(Order::EditOn(day, what)),
                Err(Trouble::Wrong(why) | Trouble::Later(why)) => eprintln!("{}  {} is not done: {why}", written(day), e.what),
            }
        }
    }
    if to > player.standing().day { run_to(player, to)?; }
    if to < player.standing().day {
        player.order(Order::LookAt(Some(to)));
        return wait(player, "an earlier day", |p| p.sight().filter(|s| s.day <= to && p.standing().looking_at.is_some()));
    }
    wait(player, "the day", |p| p.sight().filter(|s| s.day >= to))
}

fn run_to(player: &Player, day: Day) -> Result<(), String> {
    if player.standing().day >= day { return Ok(()); }
    player.order(Order::RunTo(day));
    wait(player, &format!("{} to come", written(day)), |p| (p.standing().day >= day).then_some(()))
}

/// Asks again and again until there is an answer, and says now and then how it stands.
fn wait<T>(player: &Player, what: &str, ready: impl Fn(&Player) -> Option<T>) -> Result<T, String> {
    let mut told = now();
    loop {
        if let Some(it) = ready(player) { return Ok(it); }
        let standing = player.standing();
        if let Some(why) = standing.stopped {
            return Err(format!("the world stopped on {}: {}", written(why.day), why.faults.iter().map(|f| f.what.clone()).chain(why.others).collect::<Vec<_>>().join("; ")));
        }
        if told.elapsed() > Duration::from_secs(5) {
            told = now();
            let share = standing.busy.as_ref().map_or(String::new(), |b| format!(", {:.0}%", b.1 * 100.0));
            eprintln!("waiting for {what}: it is {}{share}", written(standing.day));
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

// ---------------------------------------------------------------- the picture

/// Where a camera stands and what it looks at.
fn eye_of(sight: &Sight, camera: &Camera, [wide, high]: [u32; 2]) -> Result<Eye, String> {
    let bounds = sight.land.region.outline.bounds();
    let across = (f64::from(bounds.hi.x) - f64::from(bounds.lo.x)).max(f64::from(bounds.hi.y) - f64::from(bounds.lo.y)) / 100.0;
    let (at, far) = match camera.at.as_deref() {
        None => (sight.land.region.outline.middle(), across * 1.5),
        Some("largest") => (sight.board.towns_alive().max_by_key(|(_, t)| t.people).map(|(_, t)| t.middle).ok_or("no town stands here")?, 2500.0),
        Some(place) => match numbers(place).as_deref() {
            Some([east, north]) => (Spot::from_m(east * 1000.0, north * 1000.0), 2500.0),
            _ => {
                let id = town(&sight.board, place).ok_or_else(|| unknown("town", place, sight.board.towns_alive().map(|(_, t)| t.name.clone())))?;
                (sight.board.towns[id].middle, 2500.0)
            }
        },
    };
    let (x, y) = at.m();
    Ok(Eye { at: [x, y], far: camera.far.unwrap_or(far).max(20.0), turn: camera.turn.to_radians(), tip: camera.tip.clamp(5.0, 90.0).to_radians(), shape: wide as f32 / high.max(1) as f32 })
}

fn photograph(painter: &mut Painter, stage: &mut Stage, player: &Player, sight: &Arc<Sight>, camera: &Camera, [wide, high]: [u32; 2]) -> Result<Vec<u8>, String> {
    let eye = eye_of(sight, camera, [wide, high])?;
    let when = When { day: sight.day, season: camera.season.unwrap_or(sight.day.of_year() as f32 / calendar::DAYS_IN_YEAR as f32), night: camera.night };

    let begun = now();
    stage.hills(camera.hills);
    stage.look(sight, &eye, when);
    // Nobody is waiting in front of a screen, so everything may be there first.
    stage.finish();
    let laid = begun.elapsed();

    let record = player.record();
    let chosen: Vec<Chosen> = camera.maps.iter().map(|m| map(m, sight)).collect::<Result<_, _>>()?;
    let metres_a_point = 2.0 * eye.far * f64::from((Eye::FIELD / 2.0).tan()) / f64::from(high.max(1));
    let asked: Vec<Asked> = chosen.iter().map(|chosen| Asked { chosen, sight: &**sight, record: &record, other: None, day: sight.day, metres_a_point }).collect();
    let (layers, keys) = views::lay(&asked);
    for key in keys.iter().filter(|k| k.empty_because.is_some()) { eprintln!("the view {} has nothing to show on this day", key.view.view().key); }

    let labels = if camera.bare { Vec::new() } else { stage.labels(sight, &eye) };
    let frame = Frame {
        what: Shown::Region { stage, eye, when, sun: screens::sky(sight, &eye, when), hills: camera.hills, layers: &layers, labels: &labels, slice: None, chosen: None },
        // Carts and smoke stand where they stood in the last picture of this view.
        seconds: 40.0,
        sheet: &Sheet { scale: 1.0, ..Default::default() },
    };
    let face = camera.cut.map(|times| screens::cut(sight, &eye, times, true));
    let frame = match (&face, frame) {
        (Some(face), Frame { what: Shown::Region { stage, eye, when, sun, hills, layers, labels, chosen, .. }, seconds, sheet }) => {
            Frame { what: Shown::Region { stage, eye, when, sun, hills, layers, labels, slice: Some(face), chosen }, seconds, sheet }
        }
        (_, frame) => frame,
    };
    let begun = now();
    let picture = painter.picture(&frame, wide, high);
    let all = |of: &dyn Fn(&scene::Patch) -> usize| stage.patches().iter().map(|p| of(p)).sum::<usize>();
    eprintln!(
        "{}: {} patches laid in {} ms, with {} triangles of ground and {} pieces; painted in {} ms",
        if camera.name.is_empty() { "the picture" } else { &camera.name },
        stage.patches().len(),
        laid.as_millis(),
        all(&|p| (p.ground.corners.len() + p.water.corners.len()) / 3),
        all(&|p| p.placed.len()),
        begun.elapsed().as_millis(),
    );
    if camera.pace {
        let (ms, [seen, shades]) = painter.pace(&frame, wide, high);
        eprintln!("    one picture in {ms:.1} ms, with {:.1} million triangles of pieces and {:.1} in their shadows", seen as f64 / 1.0e6, shades as f64 / 1.0e6);
    }
    Ok(picture)
}

/// The same through the screens themselves, with a page open, as a player would see it.
fn with_pages(painter: &mut Painter, player: Player, sight: &Arc<Sight>, cameras: &[&Camera], [wide, high]: [u32; 2], file_of: &dyn Fn(&Camera) -> PathBuf) -> Result<(), String> {
    let back = player.standing().looking_at.map(|_| sight.day);
    // A shelf with nothing on it. Behind the start page the last game of a shelf is opened,
    // and that might be this very one.
    let shelf = game::Shelf { folder: std::env::temp_dir().join("isolated-state-pages") };
    let hills = cameras.first().map_or(1.6, |c| c.hills);
    let mut screens = Screens::new(shelf, Settings { hills, ..Settings::default() }, carried::words("en")?);
    screens.hear(Doing::Resized([wide as f32, high as f32]));
    screens.open(player);
    for camera in cameras {
        let views = camera.maps.iter().map(|m| map(m, sight)).collect::<Result<Vec<_>, _>>()?;
        screens.show(eye_of(sight, camera, [wide, high])?, views, camera.page, back);
        // The parts work out cards and lists in their own time. So a second goes by after
        // everything else is there.
        let (begun, mut still) = (now(), 0);
        while still < 40 {
            if begun.elapsed() > Duration::from_secs(300) { return Err(format!("the page of the camera \"{}\" did not come", camera.name)); }
            screens.picture(painter, 0.05);
            still = if screens.ready() { still + 1 } else { 0 };
            std::thread::sleep(Duration::from_millis(25));
        }
        save(&file_of(camera), &screens.photograph(painter, wide, high))?;
    }
    Ok(())
}

/// "price:wheat@Blackford", as the screens would have it after three clicks.
fn map(text: &str, sight: &Sight) -> Result<Chosen, String> {
    let (rest, place) = text.split_once('@').map_or((text, None), |(r, t)| (r, Some(t)));
    let (key, of) = rest.split_once(':').map_or((rest, None), |(k, o)| (k, Some(o)));
    let id = views::find(key).ok_or_else(|| unknown("map view", key, views::views().iter().map(|v| v.key.to_string())))?;
    let mut chosen = Chosen::plain(id);
    let needs = id.view().needs;
    let want = || of.ok_or(format!("the view {key} wants to know of what: write {key}:NAME"));
    match needs {
        Needs::Good | Needs::GoodAndTown => chosen.ware = Some(ware(&sight.facts, want()?)?),
        Needs::Idea => {
            let name = want()?;
            chosen.idea = Some(sight.facts.idea(name).ok_or_else(|| unknown("idea", name, sight.facts.find.idea.keys().cloned()))?);
        }
        Needs::WayKind => {
            if let Some(name) = of { chosen.way_kind = Some(*sight.facts.find.way_kind.get(name).ok_or_else(|| unknown("kind of way", name, sight.facts.find.way_kind.keys().cloned()))?); }
        }
        Needs::GroupOfPeople => chosen.lives_on = Some(board::LivesOn::Shopwork),
        Needs::Town | Needs::Nothing => {}
    }
    if matches!(needs, Needs::Town | Needs::GoodAndTown) {
        chosen.town = match place {
            Some(name) => Some(town(&sight.board, name).ok_or_else(|| unknown("town", name, sight.board.towns_alive().map(|(_, t)| t.name.clone())))?),
            None => sight.board.towns_alive().max_by_key(|(_, t)| t.people).map(|(id, _)| id),
        };
    }
    Ok(chosen)
}
