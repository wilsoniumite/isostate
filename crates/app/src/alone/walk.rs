//! A walk through the screens without a person: opens pages, chooses things, points, clicks
//! and types, and takes a picture wherever it is told to. It goes the way a player's hand
//! goes, through the same door, so what it finds broken is broken.

use super::args::numbers;
use super::figures::town;
use super::names::{day, unknown, ware_name, written};
use super::planet::save;
use crate::carried;
use crate::pace::now;
use base::*;
use board::{Board, Thing};
use draw::Painter;
use facts::Ware;
use game::{Order, Player, Shelf};
use record::Sight;
use scene::Eye;
use screens::{Act, Page, Screens, Settings, Side};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::fmt::Write;
use std::sync::mpsc::Sender;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};
use ui::{Button, Doing, KeyName};
use views::Chosen;

/// What a script may say, for the help of `view`.
macro_rules! steps_help {
    () => {
        "
  A script is a file, or the steps themselves with ; between them. A # begins a remark.
  crates/app/looks/ holds walks through every page, the maps and the pages before a game.
    open PAGE           any page of --page, or `nothing`, which closes the panel
    choose KIND:NAME    as --choose
    map NAME[:OF][@TOWN]   puts a map view on; `map none` takes all off
    at PLACE [METRES [TURN [TIP]]]   moves the eye
    hover WHERE         rests the pointer there until a tooltip opens. WHERE is X,Y in points
                        or a text on the screen in quotation marks; \"Bread\"#2 is the second
    lock                stays until the tooltip is locked, so that the pointer can go into it
    click WHERE         and `twice`, `other` for the other button
    drag X,Y X,Y        with the left button; `pull` with the other
    draw X,Y X,Y X,Y ...  with the left button held, from one to the next
    wheel NOTCHES       where the pointer is
    key KEY             space, escape, up, shift+right, ctrl+f, m
    hold KEY SECONDS    keeps it down for so long: a, d, w and s move the eye
    type \"TEXT\"         where the pointer was last put to type
    wait SECONDS        of the screen's own time
    live DATE           the game goes on to that day
    look DATE           turns back to an earlier day; `look now` returns
    glance DATE         the same, and goes on as soon as it is on show, while its month is
                        still told from what was written down
    size WIDE,HIGH      of the window
    text TIMES          size of all text, 1 to 2
    shot NAME           a picture, once everything on the page is there; `snap NAME` at once
    film                takes a film of the town that is chosen, and waits until it is done
    roll NAME [bare]    from here on every picture is kept just as the window would show it, thirty
                        a second, whatever is still on its way: NAME-0001.png and on. NAME.txt says from
                        where each was seen and which patches of land were in it. With `bare` only the
                        land, without pages and names. `roll off` ends it
    glide PLACE METRES SECONDS   moves the eye there as a hand would that never stops: evenly
    words [NAME]        prints all that is written on the screen, under this name
    ctrl [up]           holds the key for changing things down, or lets go of it
    put WHAT [WHICH]    turns a tab or a list of a page: `put money.tab banks`
    edit KIND:NAME EDIT opens the form of an edit on a thing's card: `edit town:largest coin`
    tree NAME           writes beside the pictures all that the pages and their tooltips say, a line
                        of JSON for each text, scrolled away or not, with the key of each phrase in it.
                        In such a walk the texts are marked with their keys: take no pictures
    check               prints what is plainly wrong with it: texts cut or on one another,
                        keys in place of words, whatever is wider than its panel
"
    };
}
pub(crate) use steps_help;

/// Pages outside a game. For these no region is lived.
const OUTSIDE: [&str; 7] = ["start", "planets", "beginning", "settings", "credits", "whats_new", "games"];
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
/// What the panel holds beside the pages of the rail.
const SIDES: [&str; 11] = ["area", "story", "chronicle", "making", "matter", "graphs", "figures", "compare", "notes", "find", "surprise"];

pub(crate) fn is_outside(page: &str) -> bool { OUTSIDE.contains(&page) }

/// Is there such a page? Asked before years are lived for it.
pub(crate) fn known(page: &str) -> Result<(), String> {
    let all = || PAGES.iter().map(|p| p.0).chain(SIDES).chain(OUTSIDE).chain(["nothing"]);
    if all().any(|p| p == page) { Ok(()) } else { Err(unknown("page", page, all().map(str::to_string))) }
}

pub(crate) struct Walk<'a> {
    painter: &'a mut Painter,
    pub screens: Screens,
    size: [u32; 2],
    out: &'a dyn Fn(&str) -> PathBuf,
    /// Something of the last check was wrong. It is told and is no reason to stop.
    pub faults: usize,
    roll: Option<Roll>,
}

/// A film that is being taken. The pictures are written on a thread of their own.
struct Roll { bare: bool, taken: usize, out: Sender<(usize, Vec<u8>)>, writer: JoinHandle<Result<usize, String>>, told: String, beside: PathBuf, next: Instant, late: usize, took: Duration }

/// Pictures a second while a film is taken. With sixty the card would hand them over too late, and
/// what other threads make would get more time than it has behind a window.
const A_SECOND: f32 = 30.0;

impl<'a> Walk<'a> {
    pub fn begin(painter: &'a mut Painter, shelf: Shelf, settings: Settings, size: [u32; 2], marked: bool, out: &'a dyn Fn(&str) -> PathBuf) -> Result<Walk<'a>, String> {
        let words = carried::words("en")?;
        let mut screens = Screens::new(shelf, settings, if marked { words.marked() } else { words }, carried::TONGUES);
        screens.ui().note(true);
        screens.hear(Doing::Resized(size.map(|s| s as f32)));
        Ok(Walk { painter, screens, size, out, faults: 0, roll: None })
    }

    pub fn play(&mut self, player: Player) { self.screens.open(player); }

    // ------------------------------------------------------------ pictures

    /// Lets the screens draw for so long. Whatever is worked out on other threads gets the
    /// same time by the clock on the wall.
    pub fn pass(&mut self, seconds: f32) {
        if self.roll.is_some() {
            for _ in 0..(seconds * A_SECOND).round().max(1.0) as usize { self.one_more(); }
            return;
        }
        for _ in 0..(seconds / 0.05).ceil().max(1.0) as u32 {
            self.screens.picture(self.painter, 0.05);
            std::thread::sleep(Duration::from_millis(8));
        }
    }

    /// The next picture of the film, at its time by the clock on the wall: what other threads make gets no
    /// more time than it would have behind a window.
    fn one_more(&mut self) {
        let [wide, high] = self.size;
        let Some(roll) = &mut self.roll else { return };
        match roll.next.checked_duration_since(now()) { Some(rest) => std::thread::sleep(rest), None => { roll.late += 1; roll.next = now(); } }
        roll.next += Duration::from_secs_f32(1.0 / A_SECOND);
        let begun = now();
        let one = self.screens.film(self.painter, 1.0 / A_SECOND, roll.bare, wide, high);
        roll.took += begun.elapsed();
        roll.taken += 1;
        let n = roll.taken;
        let row = |list: &[f64]| list.iter().map(|v| format!("{v}")).collect::<Vec<_>>().join(" ");
        let _ = writeln!(roll.told, "{n}|{}|{}|{}|{}", row(&one.stands), one.level, row(&one.to_window.map(f64::from)), one.patches.iter().map(|p| row(p)).collect::<Vec<_>>().join(","));
        let _ = roll.out.send((n, one.dots));
    }

    fn roll(&mut self, name: &str, bare: bool) -> Result<(), String> {
        if let Some(roll) = self.roll.take() {
            let Roll { out, writer, told, beside, late, taken, took, .. } = roll;
            drop(out);
            let kept = writer.join().map_err(|_| "the film could not be written")??;
            std::fs::write(&beside, told).map_err(|e| format!("{}: {e}", beside.display()))?;
            eprintln!("{kept} pictures of a film beside {}; {late} of the {taken} that were painted came late, {:.1} ms each", beside.display(), took.as_secs_f64() * 1000.0 / taken.max(1) as f64);
        }
        if name == "off" { return Ok(()); }
        let (out, come) = std::sync::mpsc::channel::<(usize, Vec<u8>)>();
        let (first, size) = ((self.out)(name), self.size);
        let beside = first.with_extension("txt");
        if let Some(folder) = beside.parent() { std::fs::create_dir_all(folder).map_err(|e| format!("{}: {e}", folder.display()))?; }
        let writer = std::thread::spawn(move || {
            let mut many = 0;
            for (n, dots) in come {
                let file = first.with_file_name(format!("{}-{n:04}.png", first.file_stem().and_then(|s| s.to_str()).unwrap_or("film")));
                std::fs::write(&file, draw::written(&dots, size)).map_err(|e| format!("{}: {e}", file.display()))?;
                many = n;
            }
            Ok(many)
        });
        self.roll = Some(Roll { bare, taken: 0, out, writer, told: String::new(), beside, next: now(), late: 0, took: Duration::ZERO });
        Ok(())
    }

    /// Until everything is there. The parts work out cards and lists in their own time, so a
    /// moment goes by after that.
    pub fn settle(&mut self) -> Result<(), String> {
        let (begun, mut still, mut told) = (now(), 0, now());
        while still < 25 {
            if begun.elapsed() > Duration::from_secs(300) { return Err(format!("after five minutes this is still not there: {}", self.screens.waits_for())); }
            if told.elapsed() > Duration::from_secs(10) {
                told = now();
                eprintln!("waiting for {}", self.screens.waits_for());
            }
            self.screens.picture(self.painter, 0.05);
            still = if self.screens.ready() { still + 1 } else { 0 };
            std::thread::sleep(Duration::from_millis(20));
        }
        // Behind the start page the land has a moment to grow fine.
        if self.screens.sight().is_none() { self.pass(6.0); }
        Ok(())
    }

    pub fn shot(&mut self, name: &str) -> Result<(), String> {
        let [wide, high] = self.size;
        // The window follows the settings; here nobody else does.
        self.painter.quality(draw::Quality { narrow_focus: self.screens.settings().narrow_focus, ..super::planet::fine() });
        let png = self.screens.photograph(self.painter, wide, high);
        save(&(self.out)(name), &png)
    }

    // ------------------------------------------------------------ steps

    pub fn go(&mut self, script: &str) -> Result<(), String> {
        for (n, step) in steps_of(script).into_iter().enumerate() {
            let went = self.step(&step).map_err(|why| format!("step {} of the script, \"{}\": {why}", n + 1, step.iter().map(|w| w.0.as_str()).collect::<Vec<_>>().join(" ")));
            // Whoever reads the words through wants all the others as well.
            match went { Err(why) if script.contains("tree ") => eprintln!("{why}"), other => other? }
        }
        Ok(())
    }

    fn step(&mut self, step: &[Said1]) -> Result<(), String> {
        let word = |n: usize| step.get(n).map(|w| w.0.as_str());
        let want = |n: usize, what: &str| word(n).ok_or_else(|| format!("wants {what} after it"));
        let number = |n: usize, what: &str| want(n, what)?.parse::<f32>().map_err(|e| e.to_string());
        match step[0].0.as_str() {
            "open" => self.open(want(1, "a page")?)?,
            "choose" => self.choose(want(1, "KIND:NAME")?)?,
            "map" => self.map(want(1, "a view")?)?,
            "at" => {
                let sight = self.sight()?;
                let place = want(1, "a place")?.to_string();
                let far = word(2).map(|f| f.parse::<f64>().map_err(|e| e.to_string())).transpose()?;
                let turn = word(3).map_or(Ok(0.0), |f| f.parse::<f32>().map_err(|e| e.to_string()))?;
                let tip = word(4).map_or(Ok(42.0), |f| f.parse::<f32>().map_err(|e| e.to_string()))?;
                self.screens.look(eye_at(&sight, Some(&place), far, turn, tip, self.size)?);
            }
            "roll" => self.roll(want(1, "a name, or off,")?, word(2) == Some("bare"))?,
            "glide" => {
                let sight = self.sight()?;
                let from = self.screens.eye().ok_or("there is no eye yet")?;
                let (far, seconds) = (number(2, "METRES")?, number(3, "SECONDS")?.max(0.1));
                let to = eye_at(&sight, Some(want(1, "a place")?), Some(f64::from(far)), from.turn.to_degrees(), from.tip.to_degrees(), self.size)?;
                let many = (seconds * A_SECOND).round().max(1.0) as usize;
                for n in 1..=many {
                    let t = n as f64 / many as f64;
                    // Distances by equal shares, and the place in step with them, so that the way ends where it points.
                    let far = from.far * (to.far / from.far).powf(t);
                    let along = if (to.far / from.far).ln().abs() > 0.05 { (from.far - far) / (from.far - to.far) } else { t };
                    let at = [0, 1].map(|i| from.at[i] + (to.at[i] - from.at[i]) * along);
                    self.screens.look(Eye { at, far, ..from });
                    self.pass(1.0 / A_SECOND);
                }
            }
            "hover" => {
                let at = self.place(step.get(1).ok_or("wants a place after it")?)?;
                // It comes from somewhere: a tooltip opens where the pointer has come to rest.
                self.screens.hear(Doing::Move([at[0] - 1.0, at[1]]));
                self.pass(0.05);
                self.screens.hear(Doing::Move(at));
                self.pass(0.6);
            }
            "lock" => self.pass(1.2),
            "click" | "twice" | "other" => {
                let at = self.place(step.get(1).ok_or("wants a place after it")?)?;
                let button = if word(0) == Some("other") { Button::Right } else { Button::Left };
                self.screens.hear(Doing::Move(at));
                self.pass(0.05);
                for _ in 0..if word(0) == Some("twice") { 2 } else { 1 } {
                    self.screens.hear(Doing::Press(button));
                    self.pass(0.05);
                    self.screens.hear(Doing::Release(button));
                    self.pass(0.05);
                }
                // The pointer goes away again, so that no tooltip stands in the next picture.
                self.screens.hear(Doing::Move([self.size[0] as f32 * 0.5, 2.0]));
                self.settle_soon()?;
            }
            "drag" | "pull" => {
                let (a, b) = (point(want(1, "X,Y")?)?, point(want(2, "a second X,Y")?)?);
                let button = if word(0) == Some("pull") { Button::Right } else { Button::Left };
                self.screens.hear(Doing::Move(a));
                self.pass(0.05);
                self.screens.hear(Doing::Press(button));
                for n in 1..=8 {
                    let t = n as f32 / 8.0;
                    self.screens.hear(Doing::Move([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]));
                    self.pass(0.05);
                }
                if word(3) != Some("hold") {
                    self.screens.hear(Doing::Release(button));
                    self.pass(0.1);
                }
            }
            "draw" => {
                let points: Vec<[f32; 2]> = step[1..].iter().map(|w| point(&w.0)).collect::<Result<_, _>>()?;
                let first = *points.first().ok_or("wants X,Y and more of them after it")?;
                self.screens.hear(Doing::Move(first));
                self.pass(0.05);
                self.screens.hear(Doing::Press(Button::Left));
                for w in points.windows(2) {
                    for n in 1..=6 {
                        let t = n as f32 / 6.0;
                        self.screens.hear(Doing::Move([w[0][0] + (w[1][0] - w[0][0]) * t, w[0][1] + (w[1][1] - w[0][1]) * t]));
                        self.pass(0.05);
                    }
                }
                self.screens.hear(Doing::Release(Button::Left));
                self.settle_soon()?;
            }
            "wheel" => {
                let by = number(1, "notches")?;
                self.screens.hear(Doing::Wheel(by));
                self.pass(0.8);
            }
            "key" => {
                let (key, shift, ctrl) = key(want(1, "a key")?)?;
                self.screens.hear(Doing::Key { key, down: true, shift, ctrl });
                self.pass(0.1);
                self.screens.hear(Doing::Key { key, down: false, shift, ctrl });
                self.settle_soon()?;
            }
            "hold" => {
                let ((key, shift, ctrl), seconds) = (key(want(1, "a key")?)?, number(2, "seconds")?);
                self.screens.hear(Doing::Key { key, down: true, shift, ctrl });
                self.pass(seconds);
                self.screens.hear(Doing::Key { key, down: false, shift, ctrl });
                self.pass(0.1);
            }
            "type" => {
                for c in want(1, "a text")?.chars() { self.screens.hear(Doing::Typed(c.to_string())); }
                self.settle_soon()?;
            }
            "wait" => { let s = number(1, "seconds")?; self.pass(s); }
            "live" => {
                let to = day(want(1, "a date")?)?;
                self.screens.act(Act::Order(Order::RunTo(to)));
                self.until(&format!("{} to come", written(to)), |s| s.standing().is_some_and(|s| s.day >= to))?;
            }
            "look" => {
                let to = match want(1, "a date")? { "now" => None, text => Some(day(text)?) };
                self.screens.act(Act::ChooseDay(to));
                self.settle()?;
            }
            "film" => {
                self.screens.act(Act::Film);
                let begun = now();
                self.until("the film", |s| !s.takes_pictures() || begun.elapsed() > Duration::from_secs(900))?;
            }
            "glance" => {
                let to = day(want(1, "a date")?)?;
                self.screens.act(Act::ChooseDay(Some(to)));
                let begun = now();
                self.until(&written(to), |s| s.sight().is_some_and(|s| s.day == to) || begun.elapsed() > Duration::from_secs(60))?;
                if self.screens.sight().is_none_or(|s| s.day != to) { return Err(format!("{} is not on show after a minute", written(to))); }
                self.pass(0.1);
            }
            "size" => {
                let [w, h] = point(want(1, "WIDE,HIGH")?)?;
                self.size = [w as u32, h as u32];
                self.screens.hear(Doing::Resized([w, h]));
                self.pass(0.2);
            }
            "text" => {
                let times = number(1, "a number")?;
                self.screens.act(Act::Setting("text".to_string(), times.to_string()));
                self.pass(0.2);
            }
            "shot" => {
                self.settle()?;
                self.shot(want(1, "a name")?)?;
            }
            "snap" => self.shot(want(1, "a name")?)?,
            "words" => {
                self.pass(0.05);
                if let Some(name) = word(1) { println!("== {name}"); }
                for w in self.screens.ui().written() { println!("{:5.0},{:<5.0} {:?}  {}", w.at.x, w.at.y, w.look, w.text); }
            }
            "ctrl" => { self.screens.hear(Doing::Changing(word(1) != Some("up"))); self.pass(0.1); }
            "put" => { self.screens.act(Act::Put(want(1, "what is chosen")?.to_string(), word(2).unwrap_or("").to_string())); self.settle_soon()?; }
            "edit" => {
                let sight = self.sight()?;
                self.screens.act(Act::EditWith(thing(want(1, "KIND:NAME")?, &sight)?, want(2, "an edit")?.to_string()));
                self.settle_soon()?;
            }
            "tree" => {
                self.settle()?;
                let file = (self.out)(want(1, "a name")?).with_extension("jsonl");
                if let Some(folder) = file.parent() { std::fs::create_dir_all(folder).map_err(|e| format!("{}: {e}", folder.display()))?; }
                std::fs::write(&file, self.screens.told()).map_err(|e| format!("{}: {e}", file.display()))?;
            }
            "check" => {
                self.settle()?;
                self.check(word(1).unwrap_or(""));
            }
            other => return Err(format!("nobody knows the step \"{other}\"; `iso-run view --help` lists them")),
        }
        Ok(())
    }

    /// What is wrong with the picture that a program can see.
    pub fn check(&mut self, name: &str) {
        let faults = self.screens.ui().faults();
        self.faults += faults.len();
        println!("{name}: {}", if faults.is_empty() { "nothing plainly wrong".to_string() } else { format!("{} things", faults.len()) });
        for f in faults { println!("  {:<28} {:5.0},{:<5.0} {:4.0} wide  {}", f.what, f.at.x, f.at.y, f.at.w, f.text); }
    }

    /// After a click nothing may be on its way, or a planet or a game may be: then it is
    /// waited for by whoever takes a picture.
    fn settle_soon(&mut self) -> Result<(), String> { self.pass(0.35); Ok(()) }

    fn until(&mut self, what: &str, there: impl Fn(&Screens) -> bool) -> Result<(), String> {
        let mut told = now();
        while !there(&self.screens) {
            if let Some(why) = self.screens.standing().and_then(|s| s.stopped) { return Err(crate::fault::why_stopped(&why)); }
            if told.elapsed() > Duration::from_secs(10) {
                told = now();
                eprintln!("waiting for {what}: {}", self.screens.waits_for());
            }
            self.screens.picture(self.painter, 0.05);
            std::thread::sleep(Duration::from_millis(30));
        }
        Ok(())
    }

    fn sight(&mut self) -> Result<Arc<Sight>, String> {
        self.until("the region", |s| s.sight().is_some())?;
        self.screens.sight().ok_or_else(|| "there is no region".to_string())
    }

    pub fn open(&mut self, page: &str) -> Result<(), String> {
        known(page)?;
        if is_outside(page) { self.screens.go_to(page); self.pass(0.1); return Ok(()); }
        self.sight()?;
        if page == "nothing" { self.screens.act(Act::Close); self.pass(0.1); return Ok(()); }
        let chosen = self.screens.chosen();
        let town = match chosen { Some(Thing::Town(t)) => Some(t), _ => None };
        let side = match page {
            "story" => Side::Story(chosen.ok_or("a story is told of something: choose it first")?),
            "chronicle" => Side::Chronicle,
            "making" => Side::Making(town),
            "matter" => Side::Matter(None),
            "graphs" => Side::Graphs,
            "figures" => Side::Figures,
            "compare" => Side::Compare,
            "notes" => Side::Notes,
            "find" => Side::Find,
            "surprise" => Side::Surprise,
            "area" => Side::Area,
            page => Side::Page(PAGES.iter().find(|p| p.0 == page).map_or(Page::Goods, |p| p.1)),
        };
        self.screens.act(Act::Show(side));
        self.pass(0.1);
        Ok(())
    }

    pub fn choose(&mut self, text: &str) -> Result<(), String> {
        let sight = self.sight()?;
        self.screens.act(Act::Choose(thing(text, &sight)?));
        self.pass(0.1);
        Ok(())
    }

    fn map(&mut self, text: &str) -> Result<(), String> {
        let sight = self.sight()?;
        if text == "none" { self.screens.lay(Vec::new()); } else {
            let chosen: Chosen = super::view::map(text, &sight)?;
            self.screens.act(Act::View(chosen));
        }
        self.pass(0.3);
        Ok(())
    }

    /// "640,360", or a text on the screen.
    fn place(&mut self, said: &Said1) -> Result<[f32; 2], String> {
        if !said.1 && let Ok(at) = point(&said.0) { return Ok(at); }
        self.pass(0.05);
        let (text, nth) = (said.0.as_str(), said.2);
        self.screens.ui().find_text(text, nth).ok_or_else(|| format!("nothing on the screen says \"{text}\"{}", if nth > 0 { format!(" so often as {} times", nth + 1) } else { String::new() }))
    }
}

/// A word of a script, whether it stood in quotation marks, and which one is meant of
/// several that say the same.
struct Said1(String, bool, usize);

fn steps_of(script: &str) -> Vec<Vec<Said1>> {
    let (mut steps, mut step, mut word) = (Vec::new(), Vec::new(), String::new());
    let (mut quoted, mut was_quoted, mut remark) = (false, false, false);
    let end_word = |word: &mut String, was_quoted: &mut bool, step: &mut Vec<Said1>| {
        let text = std::mem::take(word);
        let was = std::mem::take(was_quoted);
        if was {
            // The mark behind the closing sign says which of several.
            let (text, nth) = text.rsplit_once('\u{1}').map_or((text.clone(), 0), |(t, n)| (t.to_string(), n.trim_start_matches('#').parse::<usize>().map_or(0, |n| n.saturating_sub(1))));
            step.push(Said1(text, true, nth));
        } else if !text.is_empty() {
            step.push(Said1(text, false, 0));
        }
    };
    for c in script.chars() {
        if remark && c != '\n' { continue; }
        remark = false;
        match c {
            '"' => { if quoted { word.push('\u{1}'); } quoted = !quoted; was_quoted = true; }
            '\n' | ';' if !quoted => {
                end_word(&mut word, &mut was_quoted, &mut step);
                if !step.is_empty() { steps.push(std::mem::take(&mut step)); }
            }
            '#' if !quoted && word.is_empty() => remark = true,
            c if c.is_whitespace() && !quoted => end_word(&mut word, &mut was_quoted, &mut step),
            c => word.push(c),
        }
    }
    end_word(&mut word, &mut was_quoted, &mut step);
    if !step.is_empty() { steps.push(step); }
    steps
}

/// A script in a file, or the steps themselves.
pub(crate) fn script(text: &str) -> Result<String, String> {
    let file = Path::new(text);
    if file.is_file() { std::fs::read_to_string(file).map_err(|e| format!("{text}: {e}")) } else { Ok(text.to_string()) }
}

fn point(text: &str) -> Result<[f32; 2], String> {
    match numbers(text).as_deref() { Some([x, y]) => Ok([*x as f32, *y as f32]), _ => Err(format!("\"{text}\" is no X,Y")) }
}

fn key(text: &str) -> Result<(KeyName, bool, bool), String> {
    let (mut shift, mut ctrl, mut key) = (false, false, None);
    for part in text.to_lowercase().split('+') {
        key = Some(match part {
            "shift" => { shift = true; continue; }
            "ctrl" => { ctrl = true; continue; }
            "space" => KeyName::Space,
            "enter" => KeyName::Enter,
            "escape" => KeyName::Escape,
            "tab" => KeyName::Tab,
            "back" => KeyName::Back,
            "delete" => KeyName::Delete,
            "up" => KeyName::Up,
            "down" => KeyName::Down,
            "left" => KeyName::Left,
            "right" => KeyName::Right,
            "home" => KeyName::Home,
            "end" => KeyName::End,
            "plus" => KeyName::Plus,
            "minus" => KeyName::Minus,
            one if one.chars().count() == 1 => KeyName::Letter(one.chars().next().unwrap_or(' ')),
            f if f.starts_with('f') && f[1..].parse::<u8>().is_ok() => KeyName::F(f[1..].parse().unwrap_or(1)),
            other => return Err(format!("there is no key \"{other}\"")),
        });
    }
    Ok((key.ok_or("a key is missing")?, shift, ctrl))
}

// ---------------------------------------------------------------- where the eye stands

/// The eye over a place: a town's name, "largest", EAST,NORTH in kilometres, or nothing for
/// the whole region.
pub(crate) fn eye_at(sight: &Sight, at: Option<&str>, far: Option<f64>, turn: f32, tip: f32, [wide, high]: [u32; 2]) -> Result<Eye, String> {
    let bounds = sight.land.region.outline.bounds();
    let across = (f64::from(bounds.hi.x) - f64::from(bounds.lo.x)).max(f64::from(bounds.hi.y) - f64::from(bounds.lo.y)) / 100.0;
    let (at, usual) = match at {
        None => (sight.land.region.outline.middle(), across * 1.5),
        Some("largest") => (sight.board.towns[largest(&sight.board)?].middle, 2500.0),
        Some(place) => match numbers(place).as_deref() {
            Some([east, north]) => (Spot::from_m(east * 1000.0, north * 1000.0), 2500.0),
            // A village by its name, or the largest: "village:Foxham".
            _ if place.starts_with("village:") => match thing(place, sight)? {
                Thing::Village(v) => (sight.board.villages[v].at, 1500.0),
                _ => (sight.board.towns[largest(&sight.board)?].middle, 2500.0),
            },
            _ => (sight.board.towns[town_of(sight, place)?].middle, 2500.0),
        },
    };
    let (x, y) = at.m();
    Ok(Eye { at: [x, y], far: far.unwrap_or(usual).max(20.0), turn: turn.to_radians(), tip: tip.clamp(5.0, 90.0).to_radians(), shape: wide as f32 / high.max(1) as f32 })
}

fn largest(board: &Board) -> Result<TownId, String> { board.towns_alive().max_by_key(|(_, t)| t.people).map(|t| t.0).ok_or_else(|| "no town stands here".to_string()) }

fn town_of(sight: &Sight, name: &str) -> Result<TownId, String> {
    if name == "largest" { return largest(&sight.board); }
    town(&sight.board, name).ok_or_else(|| unknown("town", name, sight.board.towns_alive().map(|(_, t)| t.name.clone())))
}

// ---------------------------------------------------------------- what is chosen

/// "town:Thornford", "good:wheat", "works:largest", "tract:12,-8", "group:Thornford".
///
/// Whatever stands somewhere can be asked for by its number, by its name where it has one, or
/// by the town it belongs to: then the largest of them there is meant. What lies on the ground
/// can be asked for by EAST,NORTH in kilometres. The rest goes by its name in the facts.
fn thing(text: &str, sight: &Sight) -> Result<Thing, String> {
    let (kind, name) = text.split_once(':').unwrap_or((text, "largest"));
    let (b, f, l) = (&*sight.board, &*sight.facts, &*sight.land);
    let number = name.parse::<u32>().ok();
    let spot = numbers(name).filter(|n| n.len() == 2).map(|n| Spot::from_m(n[0] * 1000.0, n[1] * 1000.0));
    // In a town, or anywhere if the largest of all is asked for.
    let within = |t: Option<TownId>| -> Result<bool, String> { if name == "largest" { Ok(true) } else { Ok(t == Some(town_of(sight, name)?)) } };
    let none = |what: &str| format!("there is no {what} \"{name}\" here");
    /// The largest one that belongs there.
    fn best<I: Copy>(all: impl Iterator<Item = (I, Option<TownId>, f64)>, within: &dyn Fn(Option<TownId>) -> Result<bool, String>) -> Result<Option<I>, String> {
        let mut best: Option<(I, f64)> = None;
        for (id, town, size) in all {
            if within(town)? && best.is_none_or(|b| size > b.1) { best = Some((id, size)); }
        }
        Ok(best.map(|b| b.0))
    }
    let by_name = |name: &str, all: &mut dyn Iterator<Item = (u32, String)>, what: &str| -> Result<u32, String> {
        let all: Vec<(u32, String)> = all.collect();
        all.iter().find(|(_, n)| n == name).or_else(|| number.and_then(|n| all.iter().find(|(i, _)| *i == n))).map(|(i, _)| *i).ok_or_else(|| unknown(what, name, all.iter().map(|(_, n)| n.clone())))
    };
    macro_rules! fact { ($list:expr, $what:expr) => { by_name(name, &mut $list.iter().map(|(i, x)| (i.0, x.name.clone())), $what)? } }
    Ok(match kind {
        "region" => Thing::Region,
        "town" => Thing::Town(match number { Some(n) => TownId(n), None => town_of(sight, name)? }),
        // By its name, or the largest there is, in a town's country or anywhere.
        "village" => {
            let named = b.villages_alive().find(|(_, v)| v.name.eq_ignore_ascii_case(name)).map(|v| v.0);
            Thing::Village(match (number, named) {
                (Some(n), _) => VillageId(n),
                (_, Some(v)) => v,
                _ => best(b.villages_alive().map(|(i, v)| (i, v.town, f64::from(v.people))), &within)?.ok_or_else(|| none("village"))?,
            })
        }
        "good" => Thing::Good(GoodId(fact!(f.goods, "good"))),
        "recipe" => Thing::Recipe(RecipeId(fact!(f.recipes, "recipe"))),
        "idea" => Thing::Idea(IdeaId(fact!(f.ideas, "idea"))),
        "law" => Thing::Law(LawId(fact!(f.laws, "law"))),
        "trade" => Thing::Trade(TradeId(fact!(f.trades, "trade"))),
        "want" => Thing::Want(WantId(fact!(f.wants, "want"))),
        "way_kind" => Thing::WayKind(WayKindId(fact!(f.way_kinds, "kind of way"))),
        "plant" => Thing::Plant(PlantId(fact!(f.plants, "plant"))),
        "animal" => Thing::Animal(AnimalId(fact!(f.animals, "animal"))),
        "works" => {
            // By the good it makes as well: "works:bread" is the largest that bakes.
            let good = f.wares.iter().filter(|(_, w)| matches!(w, Ware::Good(_))).find(|(id, _)| ware_name(f, *id) == name).and_then(|(_, w)| if let Ware::Good(g) = w { Some(*g) } else { None });
            let named = b.works.iter().find(|(_, w)| w.name.eq_ignore_ascii_case(name)).map(|w| w.0);
            Thing::Works(match (number, named, good) {
                (Some(n), ..) => WorksId(n),
                (_, Some(w), _) => w,
                (_, _, Some(g)) => b.works.iter().filter(|(_, w)| w.makes.iter().any(|m| f.recipes.get(m.recipe).is_some_and(|r| r.makes.first().is_some_and(|x| x.0 == g)))).max_by(|x, y| x.1.hands.total_cmp(&y.1.hands)).map(|w| w.0).ok_or_else(|| none("works that makes"))?,
                // Those that stand by themselves first: small ones are counted together.
                _ => best(b.works.iter().map(|(i, w)| (i, Some(w.town), f64::from(w.hands) + if w.site.is_some() { 1e6 } else { 0.0 })), &within)?.ok_or_else(|| none("works"))?,
            })
        }
        "firm" => Thing::Firm(match number { Some(n) => FirmId(n), None => best(b.firms.iter().map(|(i, x)| (i, Some(x.home), x.works.len() as f64)), &within)?.ok_or_else(|| none("firm"))? }),
        "group" => Thing::Group(match number { Some(n) => GroupId(n), None => best(b.groups.iter().filter(|(_, g)| g.gone.is_none()).map(|(i, g)| (i, Some(g.town), f64::from(g.women + g.men + g.children))), &within)?.ok_or_else(|| none("group of people"))? }),
        "bank" => Thing::Bank(match number { Some(n) => BankId(n), None => best(b.banks.iter().filter(|(_, x)| x.gone.is_none()).map(|(i, x)| (i, Some(x.town), x.lent.to_f64())), &within)?.ok_or_else(|| none("bank"))? }),
        "project" => Thing::Project(match number { Some(n) => ProjectId(n), None => best(b.projects.iter().map(|(i, x)| (i, Some(x.town), f64::from(i.0))), &within)?.ok_or_else(|| none("building site"))? }),
        "street" => Thing::Street(match number { Some(n) => StreetId(n), None => best(l.streets.iter().filter(|(_, x)| x.gone.is_none()).map(|(i, x)| (i, Some(x.town), f64::from(x.built_m))), &within)?.ok_or_else(|| none("street"))? }),
        "tract" => Thing::Tract(match (number, spot) {
            (Some(n), _) => TractId(n),
            (_, Some(at)) => l.tract_at(at).ok_or_else(|| none("open land"))?,
            _ => best(b.tracts.iter().map(|(i, x)| (i, x.market, x.crops.iter().map(|c| f64::from(c.1)).sum())), &within)?.ok_or_else(|| none("open land"))?,
        }),
        "site" => Thing::Site(match number { Some(n) => SiteId(n), None => best(l.sites.iter().map(|(i, x)| (i, x.town, f64::from(i.0))), &within)?.ok_or_else(|| none("site"))? }),
        "link" => Thing::Link(match number {
            Some(n) => LinkId(n),
            // The busiest of a kind, by the kind's name in the facts, or of all.
            None if let Some(kind) = f.find.way_kind.get(name) => sight.ways.links.iter().filter(|(_, x)| x.closed.is_none() && x.kind == *kind).max_by(|a, b| a.1.length_m.total_cmp(&b.1.length_m)).map(|x| x.0).ok_or_else(|| none("way"))?,
            None => sight.ways.links.iter().filter(|(_, x)| x.closed.is_none()).max_by(|a, b| (a.1.tonnes[0] + a.1.tonnes[1]).total_cmp(&(b.1.tonnes[0] + b.1.tonnes[1]))).map(|x| x.0).ok_or_else(|| none("way"))?,
        }),
        // By number, or the largest.
        "heap" => {
            let weighs = |g: GoodId| f.goods[g].weight_t;
            Thing::Heap(match number { Some(n) => HeapId(n), None => l.heaps.iter().max_by(|a, b| a.1.tonnes(&weighs).total_cmp(&b.1.tonnes(&weighs)).then(b.0.cmp(&a.0))).map(|h| h.0).ok_or("there are no heaps")? })
        }
        "bed" => Thing::Bed(BedId(match number { Some(n) => n, None => by_name(name, &mut l.beds.iter().map(|(i, x)| (i.0, f.ores[x.bed.ore].name.clone())), "bed of ore")? })),
        "reach" => Thing::Reach(ReachId(number.unwrap_or(0))),
        "lake" => Thing::Lake(LakeId(number.unwrap_or(0))),
        other => {
            const KINDS: [&str; 23] = ["region", "town", "village", "tract", "site", "street", "link", "bed", "reach", "lake", "works", "firm", "group", "bank", "project", "good", "recipe", "idea", "law", "trade", "want", "way_kind", "plant"];
            return Err(unknown("kind of thing", other, KINDS.iter().map(|k| k.to_string())));
        }
    })
}
