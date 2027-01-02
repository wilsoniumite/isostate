//! Any view photographed by command (design page 16, "Pictures without a person"): a place,
//! a date, a distance, a map view. The same cameras take the same pictures before and after a
//! change, and the two are judged side by side.
//!
//! The game runs here as it does behind the window, on threads of its own, and is kept as it
//! would be. So the first picture of a year takes as long as living to it, and every further
//! one of the same game a few seconds.

use super::Command;
use super::a_town;
use super::args::Args;
use super::edits::{Edits, Trouble};
use super::figures::town;
use super::walk::{self, Walk, steps_help};
use super::names::{day, unknown, ware, written};
use super::planet::{fine, save};
use super::setup::{Setup, setup_help, shelf};
use crate::pace::now;
use base::*;
use draw::{Frame, Painter, Sheet, Shown};
use game::{Order, Player};
use record::{Record, Sight};
use scene::{Eye, Stage, When};
use screens::Settings;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;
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
  --town PEOPLE,YEAR
                    lays a town of so many people in the place of one of the region's, with the
                    code that lays towns in a game and with what would be known and built by that
                    year, and photographs it. Without --at the camera looks at it
  --site NAME       which town gives it its place (default: the largest)
  --town-luck N     another town of the same kind (default 1)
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
  --night           in the evening, with its lamps lit
  --hour H          at this hour of the day, 0 to 24 (default: the light of an afternoon)
  --focus           with only what is looked at sharp, like a photographed model
  --dark, --apart   the pages on dark paper; and in inks told apart without red and green
  --cut X           cuts the land open across the middle of the view, its depth drawn X times
                    too large, with the ores nobody has found
  --bare            without the names of towns and the figures of a map
  --page NAME       as a player sees it, with this page open: goods, towns, people, ideas,
                    money, government, news, edits, rules; story, chronicle, making, graphs,
                    figures, compare, notes, find, matter. In the season and the light of the day itself.
                    Outside a game: start, planets, beginning, settings, credits, whats_new,
                    games. No region is lived for these, and --shelf says whose games they show
  --choose KIND:NAME  with this chosen, and its card open if there is no --page. Can be given
                    several times. town, village, works, firm, group, bank, project, street, tract,
                    site, link, bed, heap, reach, lake by number, by name or by their town (then the
                    largest there), or \"largest\"; tract also by EAST,NORTH; good, recipe, idea,
                    law, trade, want, way_kind, plant, animal by their name in the facts
  --script STEPS    a walk through the screens, step by step; see below
  --text TIMES      size of all text on the pages, 1 to 2
  --check           prints what is plainly wrong with the page that was photographed
  --size WIDE,HIGH  (default 1600,900)
  --out FILE        (default view.png)
  --sound           writes beside the picture what is heard there, twenty seconds of it as a
                    wav file, and prints of how much of each thing it is mixed
  --as-if YEAR,HELPER,...
                    the same land in another year, as if its farms had these helpers of the facts:
                    1890,self_binder,threshing_steam. For looking at machines that no game has come
                    to yet. Nothing else about the land is as it would be then
  --fields          prints what the farms say of the land there today: each crop, how far it is, who
                    was at work on it, and what lies in the yards
  --find WORD       prints where in the view things stand or go that have this in their name (Overhead, Goal,
                    Wake, SteamEngine; `iso-run showroom` writes the names beside them), as --at takes it: one for
                    each hundred metres, those with the most of them first
  --pace            tells how long one picture of the view takes once everything is there
  --flight          then turns once round the place in six seconds, comes down to a tenth of the
                    height and goes up to six times of it, sixty pictures a second as in the window,
                    and tells what each part of a picture took: the middle, one in twenty and the worst
  --through DAYS,STEP
                    the same pictures again every STEP days, for so many DAYS: a valley through its
                    year. Each has its day in its name. For pictures of the land only
  --cameras FILE    many pictures of one game: a line for each, its name and then the words
                    above from --at to --pace. --out is then a folder
",
        steps_help!(),
        setup_help!()
    ),
    run,
};

/// One camera, before the region is there to look its place up in.
pub(crate) struct Camera { pub name: String, at: Option<String>, far: Option<f64>, turn: f32, tip: f32, maps: Vec<String>, hills: f32, season: Option<f32>, hour: Option<f32>, focus: bool, dark: bool, apart: bool, bare: bool, cut: Option<f32>, pace: bool, flight: bool, fields: bool, as_if: Option<String>, sound: bool, page: Option<String>, choose: Vec<String>, script: Option<String>, text: f32, check: bool, find: Option<String> }

impl Camera {
    /// One number cuts the land open in the picture. Two say how much of the region is lived
    /// (`--cut 120,160`), and whoever makes the region wants to see those.
    fn cut_open(args: &mut Args) -> Result<Option<f32>, String> {
        let Some(cut) = args.numbers("cut")? else { return Ok(None) };
        match cut.as_slice() {
            [times] => Ok(Some(*times as f32)),
            two => {
                args.put_back("cut", &two.iter().map(f64::to_string).collect::<Vec<_>>().join(","));
                Ok(None)
            }
        }
    }

    /// Is it a picture of the screens, and not of the land alone?
    fn is_of_pages(&self) -> bool { self.page.is_some() || !self.choose.is_empty() || self.script.is_some() }
}

impl Camera {
    pub fn from(name: String, args: &mut Args) -> Result<Camera, String> {
        Ok(Camera {
            name,
            at: args.text("at")?,
            far: args.numbers("far")?.and_then(|f| f.first().copied()),
            turn: args.number("turn", 0.0)?,
            tip: args.number("tip", 42.0)?,
            maps: args.texts("map")?,
            hills: args.number("hills", 1.6)?,
            season: args.numbers("season")?.and_then(|s| s.first().map(|s| s.rem_euclid(1.0) as f32)),
            hour: args.numbers("hour")?.and_then(|h| h.first().map(|h| h.rem_euclid(24.0) as f32)).or(args.flag("night").then_some(screens::EVENING)),
            focus: args.flag("focus"),
            dark: args.flag("dark"),
            apart: args.flag("apart"),
            bare: args.flag("bare"),
            page: args.text("page")?.map(|p| walk::known(&p).map(|_| p)).transpose()?,
            choose: args.texts("choose")?,
            script: args.text("script")?.map(|s| walk::script(&s)).transpose()?,
            text: args.number("text", 1.0)?,
            check: args.flag("check"),
            pace: args.flag("pace"),
            flight: args.flag("flight"),
            fields: args.flag("fields"),
            as_if: args.text("as-if")?,
            sound: args.flag("sound"),
            find: args.text("find")?,
            cut: Self::cut_open(args)?,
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
    let through = args.numbers("through")?;
    let (days, step) = match through.as_deref() {
        None => (0, 1),
        Some([days, step]) if *step >= 1.0 => (*days as i32, *step as i32),
        Some(_) => return Err("--through wants DAYS,STEP".to_string()),
    };
    let mut cameras = match args.text("cameras")? {
        None => vec![Camera::from(String::new(), args)?],
        Some(file) => cameras(Path::new(&file))?,
    };
    let edits = Edits::from(args)?;
    let (asked, site, luck) = (args.text("town")?, args.text("site")?, args.number("town-luck", 1)?);
    let a_town = asked.map(|t| a_town::Asked::from(&t, site, luck)).transpose()?;
    let size = [wide as u32, high as u32];
    let many = days > 0 || cameras.len() > 1 || out.as_deref().is_some_and(|o| o.ends_with('/') || o.ends_with('\\')) || cameras.iter().any(|c| c.script.is_some());
    let file_of = |name: &str| match (&out, many) {
        (Some(folder), true) if !name.is_empty() => PathBuf::from(folder).join(format!("{name}.png")),
        (Some(folder), true) => PathBuf::from(folder).join("view.png"),
        (None, true) if !name.is_empty() => PathBuf::from(format!("{name}.png")),
        (Some(file), false) => PathBuf::from(file),
        (None, _) => PathBuf::from("view.png"),
    };
    // Pages outside a game want no region.
    if kept.is_none() && cameras.iter().all(|c| c.page.as_deref().is_some_and(walk::is_outside)) {
        let shelf = shelf_beside(args)?;
        let _ = Setup::from(args)?;
        args.done()?;
        let mut painter = Painter::without_window(fine()).map_err(|e| e.0)?;
        return with_pages(&mut painter, None, shelf, &cameras.iter().collect::<Vec<_>>(), size, &file_of);
    }
    // A town for a look needs no more than a day. A kept game has one, and may have begun long after the first year.
    let is_kept = kept.is_some();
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
    let date = date.or((a_town.is_some() && !is_kept).then(|| Day::of(calendar::FIRST_YEAR, Month(2), 1)));
    let mut sight = bring_to(&player, date, &edits)?;
    if let Some(a) = &a_town {
        let (with, at) = a_town::put(&sight, a)?;
        sight = with;
        let (x, y) = at.km();
        for c in &mut cameras { if c.at.is_none() { c.at = Some(format!("{x},{y}")); } }
    }

    let mut painter = Painter::without_window(fine()).map_err(|e| e.0)?;
    // The screens take the game over for good, so theirs come last.
    let (of_pages, of_the_land): (Vec<&Camera>, Vec<&Camera>) = cameras.iter().partition(|c| c.is_of_pages());
    let mut stage = Stage::usual();
    let first = sight.day;
    for (n, camera) in (0..=days / step).flat_map(|n| of_the_land.iter().map(move |c| (n, *c))) {
        let day = first + n * step;
        if sight.day < day {
            // Forward, or on through a year that has been lived already.
            sight = bring_to(&player, Some(day), &edits)?;
        }
        let file = if days == 0 { file_of(&camera.name) } else { file_of(&format!("{}-{}", if camera.name.is_empty() { "view" } else { &camera.name }, written(sight.day))) };
        save(&file, &photograph(&mut painter, &mut stage, &player.record(), &sight, camera, size)?)?;
        if camera.sound { super::sounds::at_a_view(&stage.heard(&sight, &eye_of(&sight, camera, size)?), &sight.facts, &file.with_extension("wav"))?; }
    }
    let holes = stage.given_up();
    if holes > 0 { return Err(format!("{holes} patches of the land could not be laid for the fault that is told above, and are missing in the pictures")); }
    if of_pages.is_empty() { player.end(); return Ok(()); }
    // A shelf with nothing on it. Behind the start page the last game of a shelf is opened, and
    // that might be this very one.
    let shelf = game::Shelf { folder: std::env::temp_dir().join("isolated-state-pages") };
    with_pages(&mut painter, Some((player, sight)), shelf, &of_pages, size, &file_of)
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
        let wrong = |why: String| format!("{}, line {}: {why}", file.display(), n + 1);
        all.push(of_line(line).map_err(wrong)?);
    }
    if all.is_empty() { return Err(format!("{}: there is no camera in it", file.display())); }
    Ok(all)
}

/// One camera as it is written: its name, and then the words of `view` from `--at` to `--pace`.
pub(crate) fn of_line(line: &str) -> Result<Camera, String> {
    let mut args = Args::new(words_of(line));
    let name = args.next().ok_or("a camera begins with its name")?;
    let camera = Camera::from(name, &mut args)?;
    args.done()?;
    Ok(camera)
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

pub(crate) fn run_to(player: &Player, day: Day) -> Result<(), String> {
    if player.standing().day >= day { return Ok(()); }
    player.order(Order::RunTo(day));
    wait(player, &format!("{} to come", written(day)), |p| (p.standing().day >= day).then_some(()))
}

/// Asks again and again until there is an answer, and says now and then how it stands.
pub(crate) fn wait<T>(player: &Player, what: &str, ready: impl Fn(&Player) -> Option<T>) -> Result<T, String> {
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

fn eye_of(sight: &Sight, camera: &Camera, size: [u32; 2]) -> Result<Eye, String> { walk::eye_at(sight, camera.at.as_deref(), camera.far, camera.turn, camera.tip, size) }

/// Nobody can look from within a hill: the eye looks down as steeply as it takes, as in the window.
fn out_of_the_hill(stage: &Stage, sight: &Sight, eye: Eye) -> Eye { Eye { tip: eye.tip.max(stage.least_tip(sight, &eye)), ..eye } }

pub(crate) fn photograph(painter: &mut Painter, stage: &mut Stage, record: &Record, sight: &Arc<Sight>, camera: &Camera, [wide, high]: [u32; 2]) -> Result<Vec<u8>, String> {
    let changed = camera.as_if.as_deref().map(|to| as_if(sight, to)).transpose()?;
    let sight = changed.as_ref().unwrap_or(sight);
    let eye = eye_of(sight, camera, [wide, high])?;
    let season = camera.season.unwrap_or(sight.day.of_year() as f32 / calendar::DAYS_IN_YEAR as f32);
    let when = When { day: sight.day, season, fields: season, held: camera.season.is_some(), hour: camera.hour };

    if camera.fields {
        let at = Spot::from_m(eye.at[0], eye.at[1]);
        if let Some(t) = sight.land.tract_at(at) {
            let l = &sight.board.tracts[t];
            let a = &sight.board.afield[t];
            eprintln!("{} tract {} held {:?} hands {} herds {:?}", written(sight.day), t.0, sight.land.tracts[t].held.iter().map(|h| (h.what, h.m2 / 10_000)).collect::<Vec<_>>(), l.hands, l.herds.iter().map(|h| (sight.facts.herds[h.0].name.clone(), h.1)).collect::<Vec<_>>());
            for s in &a.crops { eprintln!("   {} {:?} ha {:.1} stands {:.2} done {:.2} season {:.2} sow {} reap {} work {:?}", sight.facts.crops[s.crop].name, s.growth, s.ha, s.stands, s.done, s.season, s.sow, s.reap, s.work); }
            eprintln!("   felled {:.2} cleared {:.2} yard {:?}", a.felled, a.cleared, l.market.map(|m| &sight.board.yards[m]));
        }
    }
    painter.quality(draw::Quality { narrow_focus: camera.focus, ..fine() });
    let begun = now();
    stage.hills(camera.hills);
    stage.cut_open(camera.cut.is_some());
    let eye = out_of_the_hill(stage, sight, eye);
    stage.look(sight, &eye, when);
    // Nobody is waiting in front of a screen, so everything may be there first.
    stage.finish();
    let laid = begun.elapsed();

    if camera.fields {
        who_is_there(stage, &eye);
        for (what, of) in [("felled", (|l| l.felled) as fn(&board::AfieldLine) -> ByMonth<f32>), ("made into fields", |l| l.cleared)] {
            if let Some((t, l)) = sight.board.afield.iter().max_by(|a, b| of(a.1).total_cmp(&of(b.1))).filter(|t| of(t.1).is_some()) {
                let (x, y) = sight.land.tracts[t].middle.km();
                eprintln!("   most ground was {what} lately at {x:.2},{y:.2}: {:.2} ha in a month", of(l));
            }
        }
    }

    let chosen: Vec<Chosen> = camera.maps.iter().map(|m| map(m, sight)).collect::<Result<_, _>>()?;
    let metres_a_point = 2.0 * eye.far * f64::from((Eye::FIELD / 2.0).tan()) / f64::from(high.max(1));
    let asked: Vec<Asked> = chosen.iter().map(|chosen| Asked { chosen, sight: &**sight, record, other: None, day: sight.day, metres_a_point }).collect();
    let (layers, keys) = views::lay(&asked);
    for key in keys.iter().filter(|k| k.empty_because.is_some()) { eprintln!("the view {} has nothing to show on this day", key.view.view().key); }

    let labels = if camera.bare { Vec::new() } else { stage.labels(sight, &eye) };
    let frame = Frame {
        what: Shown::Region { stage, eye, when, sun: screens::sky(sight, &eye, when), hills: camera.hills, layers: &layers, labels: &labels, slice: None, chosen: None },
        // Carts and smoke stand where they stood in the last picture of this view.
        seconds: 40.0,
        air: 40.0,
        sheet: &Sheet { scale: 1.0, ..Default::default() },
    };
    let face = camera.cut.map(|times| screens::cut(sight, &eye, times, true));
    let frame = match (&face, frame) {
        (Some(face), Frame { what: Shown::Region { stage, eye, when, sun, hills, layers, labels, chosen, .. }, seconds, air, sheet }) => {
            Frame { what: Shown::Region { stage, eye, when, sun, hills, layers, labels, slice: Some(face), chosen }, seconds, air, sheet }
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
    if let Some(word) = &camera.find { find(stage, word); }
    if camera.pace {
        let (ms, [seen, shades]) = painter.pace(&frame, wide, high);
        eprintln!("    one picture in {ms:.1} ms, with {:.1} million triangles of pieces and {:.1} in their shadows", seen as f64 / 1.0e6, shades as f64 / 1.0e6);
    }
    if camera.flight { fly(painter, stage, sight, camera, when, [wide, high])?; }
    Ok(picture)
}

/// Where things of a name are, for whoever wants to look at one and does not know where to look.
fn find(stage: &Stage, word: &str) {
    let named: Vec<bool> = stage.pieces().iter().map(|p| format!("{:?}", p.what).contains(word)).collect();
    let mut found: std::collections::BTreeMap<(i64, i64), usize> = std::collections::BTreeMap::new();
    for p in stage.with_doings() {
        let going = p.movers.iter().flat_map(|m| m.pieces.iter().map(|r| (*r, m.line[m.line.len() / 2])));
        for (_, at) in p.placed.iter().map(|x| (x.piece, x.at)).chain(going).filter(|x| named.get(x.0 as usize) == Some(&true)) {
            let hundreds = |m: f64| (m / 100.0).round() as i64;
            *found.entry((hundreds(p.from[0] + at[0] as f64), hundreds(p.from[1] - at[2] as f64))).or_default() += 1;
        }
    }
    let mut list: Vec<_> = found.into_iter().collect();
    list.sort_by_key(|(at, many)| (std::cmp::Reverse(*many), *at));
    println!("{word}: {} in {} places", list.iter().map(|x| x.1).sum::<usize>(), list.len());
    for ((east, north), many) in list.into_iter().take(40) { println!("  --at {:.1},{:.1}  {many}", east as f64 / 10.0, north as f64 / 10.0); }
}

/// Goes once round the place and down and up again, and tells how long each part of each picture took.
fn fly(painter: &mut Painter, stage: &mut Stage, sight: &Arc<Sight>, camera: &Camera, when: When, size: [u32; 2]) -> Result<(), String> {
    const PICTURES: usize = 360;
    const EACH: Duration = Duration::from_micros(16_667);
    const PARTS: [&str; 5] = ["what is to be seen", "names", "handed to the card", "told to draw", "drawn"];
    let far = eye_of(sight, camera, size)?.far;
    stage.cut_open(false);
    let mut all: Vec<[f32; 5]> = Vec::with_capacity(PICTURES);
    let mut next = now();
    for n in 0..PICTURES {
        let through = n as f32 / PICTURES as f32;
        // Down, up past where it began, and back.
        let wave = (through * std::f32::consts::TAU).sin();
        let times = if wave >= 0.0 { 0.1f32.powf(wave) } else { 6.0f32.powf(-wave) };
        let eye = walk::eye_at(sight, camera.at.as_deref(), Some(far * f64::from(times)), camera.turn + 360.0 * through, camera.tip, size)?;
        let begun = now();
        let eye = out_of_the_hill(stage, sight, eye);
        stage.look(sight, &eye, when);
        let seen = begun.elapsed();
        let labels = stage.labels(sight, &eye);
        let named = begun.elapsed() - seen;
        let frame = Frame {
            what: Shown::Region { stage, eye, when, sun: screens::sky(sight, &eye, when), hills: camera.hills, layers: &[], labels: &labels, slice: None, chosen: None },
            seconds: 40.0 + through * 6.0,
            air: 40.0 + through * 6.0,
            sheet: &Sheet { scale: 1.0, ..Default::default() },
        };
        let [brought, told, drawn] = painter.one(&frame, size[0], size[1]);
        let ms = |d: Duration| d.as_secs_f32() * 1000.0;
        all.push([ms(seen), ms(named), brought, told, drawn]);
        next += EACH;
        match next.checked_duration_since(now()) { Some(rest) => std::thread::sleep(rest), None => next = now() }
    }
    let at = |mut list: Vec<f32>| { list.sort_by(f32::total_cmp); [list[list.len() / 2], list[list.len() * 19 / 20], list[list.len() - 1]] };
    eprintln!("    {PICTURES} pictures on the way, thousandths of a second   middle  1 in 20    worst");
    for (i, part) in PARTS.iter().enumerate() {
        let [middle, few, worst] = at(all.iter().map(|p| p[i]).collect());
        eprintln!("    {part:<52} {middle:>8.1} {few:>8.1} {worst:>8.1}");
    }
    let [middle, few, worst] = at(all.iter().map(|p| p.iter().sum()).collect());
    eprintln!("    {:<52} {middle:>8.1} {few:>8.1} {worst:>8.1}", "all of it");
    let late = all.iter().filter(|p| p.iter().sum::<f32>() > 16.7).count();
    eprintln!("    {late} of them took longer than a sixtieth of a second");
    let mut by: Vec<usize> = (0..all.len()).collect();
    by.sort_by(|a, b| all[*b].iter().sum::<f32>().total_cmp(&all[*a].iter().sum()));
    for n in by.into_iter().take(5) { eprintln!("    number {n}: {}", all[n].iter().zip(PARTS).map(|(ms, part)| format!("{part} {ms:.1}")).collect::<Vec<_>>().join(", ")); }
    Ok(())
}

/// The land as it stands, in another year and with other things in the yards of its farms.
fn as_if(sight: &Arc<Sight>, to: &str) -> Result<Arc<Sight>, String> {
    let mut words = to.split(',');
    let year: i32 = words.next().and_then(|y| y.trim().parse().ok()).ok_or("--as-if begins with a year")?;
    let all = &sight.facts;
    let mut board = (*sight.board).clone();
    for name in words {
        let n = all.helpers.iter().position(|h| h.name == name.trim()).ok_or_else(|| unknown("helper", name, all.helpers.iter().filter(|h| !h.does.is_empty()).map(|h| h.name.clone())))?;
        let h = &all.helpers[n];
        let minds: f64 = h.minding.iter().map(|m| m.hours).sum();
        // The hours that hands have put in, done by such machines.
        let turned = |w: &mut board::AtWork| {
            if !h.does.contains(&w.kind) { return; }
            w.teams = (w.hands / h.does_hours as f32).max(0.3);
            w.hands = w.hands * (1.0 - h.share as f32) + w.teams * minds as f32;
        };
        for y in board.yards.rows_mut() {
            for w in &h.does { y.with[*w as usize] = Some(n as u16); }
            // One for every three farms or so.
            y.owns.push((h.good, y.tilled_ha / 90.0));
            for w in [&mut y.threshing, &mut y.beasts, &mut y.felling] { turned(w); }
        }
        for l in board.afield.rows_mut() { for w in l.crops.iter_mut().flat_map(|s| s.work.iter_mut().flatten()) { turned(w); } }
    }
    let day = Day::of(year, sight.day.month(), sight.day.date().day);
    // The board has to be that day's, or the fields would be drawn as a usual year has them.
    board.day = day;
    Ok(Arc::new(Sight { day, board: Arc::new(board), ..(**sight).clone() }))
}

/// How many people, beasts and vehicles are drawn, and where the nearest of each kind of them is that
/// has to do with the land: for whoever wants to go and look.
fn who_is_there(stage: &Stage, eye: &Eye) {
    use kit::PieceWhat;
    let mut near: std::collections::BTreeMap<String, (usize, f64, [f64; 2])> = Default::default();
    let mut see = |piece: u32, patch: &scene::Patch, at: [f32; 3], moves: bool| {
        let name = match stage.pieces().get(piece as usize).map(|p| &p.what) {
            Some(PieceWhat::Person { state, .. }) => format!("person {state:?}"),
            Some(PieceWhat::Vehicle(v)) => format!("vehicle {:?}{}", v.what, if v.load == kit::Load::Empty { "" } else { ", loaded" }),
            Some(PieceWhat::Animal { .. }) => "animal".to_string(),
            Some(PieceWhat::Heap { ink: kit::Ink::DarkTimber, .. }) => "burning brush".to_string(),
            Some(PieceWhat::Farm(kit::FarmPart::Rick)) => "rick".to_string(),
            Some(PieceWhat::Field(f @ (kit::FieldPart::Stook | kit::FieldPart::HayCock | kit::FieldPart::Bale))) => format!("{f:?}"),
            _ => return,
        };
        let at = [patch.from[0] + at[0] as f64, patch.from[1] - at[2] as f64];
        let far = (at[0] - eye.at[0]).hypot(at[1] - eye.at[1]);
        let n = near.entry(if moves { format!("{name}, on the move") } else { name }).or_insert((0, f64::MAX, at));
        n.0 += 1;
        if far < n.1 { (n.1, n.2) = (far, at); }
    };
    for p in stage.with_doings() {
        for x in &p.placed { see(x.piece, p, x.at, false); }
        // Where it is after the seconds that the picture is taken at.
        for m in &p.movers {
            let long: Vec<f64> = m.line.windows(2).map(|w| ((w[1][0] - w[0][0]) as f64).hypot((w[1][2] - w[0][2]) as f64)).collect();
            let whole = long.iter().sum::<f64>().max(1.0);
            let round = if m.back { whole * 2.0 } else { whole };
            let on = (m.begins as f64 * whole + m.metres_a_second as f64 * 40.0).rem_euclid(round);
            let mut left = if on > whole { round - on } else { on };
            let k = long.iter().position(|l| { let here = left <= *l; if !here { left -= l; } here }).unwrap_or(0);
            for piece in &m.pieces { see(*piece, p, m.line[k], true); }
        }
    }
    for (name, (n, far, [x, y])) in near { eprintln!("   {n} x {name}, the nearest {far:.0} m off at {:.3},{:.3}", x / 1000.0, y / 1000.0); }
}

/// The same through the screens themselves, as a player would see it: with a page open, with
/// something chosen, or after a walk of several steps.
pub(crate) fn with_pages(painter: &mut Painter, player: Option<(Player, Arc<Sight>)>, shelf: game::Shelf, cameras: &[&Camera], size: [u32; 2], file_of: &dyn Fn(&str) -> PathBuf) -> Result<(), String> {
    let first = cameras.first();
    let settings = Settings {
        hills: first.map_or(1.6, |c| c.hills),
        text: first.map_or(1.0, |c| c.text),
        papers: if first.is_some_and(|c| c.dark) { "dark" } else { "day" }.to_string(),
        apart: first.is_some_and(|c| c.apart),
        narrow_focus: first.is_some_and(|c| c.focus),
        ..Settings::default()
    };
    let steps = |c: &&Camera, one: &str| c.script.as_ref().is_some_and(|s| s.split([';', '\n']).any(|l| l.trim().starts_with(one)));
    let mut walk = Walk::begin(painter, shelf, settings, size, cameras.iter().any(|c| steps(c, "tree")), file_of)?;
    let place = player.map(|(player, sight)| {
        let back = player.standing().looking_at.map(|_| sight.day);
        walk.play(player);
        (sight, back)
    });
    for camera in cameras {
        if let Some((sight, back)) = &place {
            let views = camera.maps.iter().map(|m| map(m, sight)).collect::<Result<Vec<_>, _>>()?;
            walk.screens.show(eye_of(sight, camera, size)?, views, None, *back);
        }
        for c in &camera.choose { walk.choose(c)?; }
        if let Some(page) = &camera.page { walk.open(page)?; }
        // A walk takes its own pictures, unless there is none in it.
        if let Some(script) = &camera.script {
            walk.go(script)?;
            if ["shot", "snap", "roll", "check", "words", "tree"].iter().any(|s| script.split([';', '\n']).any(|l| l.trim().starts_with(s))) { continue; }
        }
        walk.settle()?;
        walk.shot(&camera.name)?;
        if camera.check { walk.check(&camera.name); }
    }
    Ok(())
}

/// "price:wheat@Blackford", as the screens would have it after three clicks.
pub(crate) fn map(text: &str, sight: &Sight) -> Result<Chosen, String> {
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
    // Some views show all towns, and one if it is named.
    let may = place.is_some() && id.view().may.contains(&Needs::Town);
    if may || matches!(needs, Needs::Town | Needs::GoodAndTown) {
        chosen.town = match place {
            Some(name) => Some(town(&sight.board, name).ok_or_else(|| unknown("town", name, sight.board.towns_alive().map(|(_, t)| t.name.clone())))?),
            None => sight.board.towns_alive().max_by_key(|(_, t)| t.people).map(|(id, _)| id),
        };
    }
    Ok(chosen)
}
