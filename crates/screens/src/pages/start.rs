//! The start page: go on, or begin something new?
//!
//! Behind it a region lives. It is the last game kept, and its own past is played over it
//! from the first year to the last: towns grow, a railway comes. Nothing is lived anew for
//! that, so the game waits exactly as it was left. On a computer without any game yet, a
//! planet forms there instead.

use super::{State, Where, place};
use crate::act::{Act, Side};
use crate::later::{Later, take};
use crate::parts::*;
use crate::running::Running;
use base::*;
use board::Thing;
use facts::Medium;
use game::{KeptGame, Order, Player};
use std::path::PathBuf;
use ui::{El, Place, TextLook};

#[derive(Default)]
pub(crate) struct Behind {
    pub run: Option<Running>,
    pub path: Option<PathBuf>,
    pub coming: Option<Later<Result<Player, String>>>,
    /// When the present view was taken up, and how many there have been.
    since: f64,
    views: usize,
    planet_begun: bool,
}

/// Each view stays for so many seconds, and in them so many years go by.
const VIEW_S: f64 = 16.0;
const YEARS_A_SECOND: f64 = 1.2;

impl Behind {
    pub fn begin(games: &[KeptGame]) -> Behind {
        // One that was left while its first years were still being lived has nothing to show yet,
        // and one of an older form is not lived again without being asked.
        let last = games.iter().filter(|g| g.people > 0 && g.fits == game::Fits::Whole).max_by_key(|g| g.kept).map(|g| g.path.clone());
        let coming = last.clone().map(|path| Later::start(move || Player::load(&path).map_err(|e| e.to_string())));
        Behind { path: last, coming, ..Default::default() }
    }
    pub fn waits(&self) -> bool { self.coming.is_some() }
}

impl State {
    pub(crate) fn take_in_behind(&mut self) -> bool {
        let come = take(&mut self.behind.coming);
        // One that cannot be opened leaves its place to the planet.
        if let Some(Err(_)) = &come { self.behind.path = None; }
        if let Some(Ok(player)) = come
            && self.run.is_none()
            && self.coming.is_none()
        {
            let mut run = Running::new(player, super::new_stage(), self.size[0] / self.size[1], crate::speed_named(&self.settings.speed));
            run.season = Some(0.45);
            self.behind.run = Some(run);
            self.behind.since = -VIEW_S;
            return true;
        }
        // Nothing kept yet: a small planet is made, on a coarse net, for something to look at.
        if self.behind.path.is_none() && !self.behind.planet_begun && self.is_before_a_game() && self.globe.planet.is_none()
            && let Some(facts) = self.facts().cloned()
        {
            self.behind.planet_begun = true;
            self.globe.make(&facts, true);
        }
        let clock = self.clock;
        let settings = &self.settings;
        self.behind.run.as_mut().is_some_and(|r| r.refresh(clock, settings))
    }

    pub(crate) fn move_behind(&mut self, seconds: f32, shape: f32) -> bool {
        let clock = self.clock;
        let Some(run) = &mut self.behind.run else {
            self.globe.drift(seconds);
            let still = crate::keys::Down::default();
            return self.globe.move_on(seconds, &still);
        };
        if !run.ready() { return true; }
        run.camera.shape(shape);
        if clock - self.behind.since > VIEW_S {
            self.behind.since = clock;
            self.behind.views += 1;
            if let Some((at, far)) = sight(run, self.behind.views) {
                run.camera.go(at, Some(far));
                // The first view is there at once; from one to the next the eye travels.
                if self.behind.views == 1 { let to = run.camera.to; run.camera.set(to); }
            }
        }
        run.camera.spin(seconds * 0.02, 0.0);
        let moving = run.camera.step(seconds, self.moves);
        // Its past goes by, over and over.
        let first = run.read.as_ref().and_then(|r| r.record.first()).unwrap_or(Day::FIRST);
        let long = f64::from((run.standing.day - first).max(calendar::DAYS_IN_YEAR));
        let gone = (clock * YEARS_A_SECOND * f64::from(calendar::DAYS_IN_YEAR)).rem_euclid(long + 3.0 * f64::from(calendar::DAYS_IN_YEAR));
        // By the year, as the past is kept.
        let year = (gone.min(long) / f64::from(calendar::DAYS_IN_YEAR)) as i32;
        run.look_at(Some(first + year * calendar::DAYS_IN_YEAR));
        run.stage.hills(self.settings.hills);
        if let Some(s) = run.sight.clone() { run.stage.look(&s, &run.camera.now, run.when()); }
        moving
    }

    /// Goes on with the last game, at once if it is the one behind the page.
    pub(crate) fn go_on(&mut self) {
        if let Some(mut run) = self.behind.run.take() {
            run.order(Order::LookAt(None));
            run.season = None;
            run.look_at(None);
            run.camera.whole();
            self.run = Some(run);
            self.at = Where::Game;
            return;
        }
        let last = || last_whole(&self.games).map(|g| g.path.clone());
        if let Some(path) = self.behind.path.clone().or_else(last) { self.load(path); }
    }
}

/// The game that Continue goes on with. One of an older form is not lived again without being asked.
fn last_whole(games: &[KeptGame]) -> Option<&KeptGame> { games.iter().filter(|g| g.fits == game::Fits::Whole).max_by_key(|g| g.kept) }

/// Something worth looking at: a town, a railway from close by, a herd, the coast.
fn sight(run: &Running, n: usize) -> Option<([f64; 2], f64)> {
    let s = run.sight.as_ref()?;
    let m = |at: Spot| { let (x, y) = at.m(); [x, y] };
    let mut towns: Vec<(u32, Spot)> = s.board.towns_alive().map(|(_, t)| (t.people, t.middle)).collect();
    towns.sort_by_key(|t| std::cmp::Reverse(t.0));
    let town = |k: usize| (!towns.is_empty()).then(|| m(towns[k % towns.len().min(12)].1));
    match n % 4 {
        1 => Some((town(n / 4)?, 2600.0)),
        2 => {
            let rail = s
                .ways
                .links
                .iter()
                .filter(|(_, l)| l.closed.is_none() && s.facts.way_kinds.get(l.kind).is_some_and(|k| matches!(k.medium, Medium::Rail | Medium::Canal)))
                .max_by(|a, b| (a.1.tonnes[0] + a.1.tonnes[1]).total_cmp(&(b.1.tonnes[0] + b.1.tonnes[1])))
                .and_then(|(_, l)| Some(m(l.line.at(l.length_m / 2.0)?.0)));
            Some((rail.or_else(|| town(n / 4 + 1))?, 1100.0))
        }
        3 => {
            let herd = s.board.tracts.iter().filter(|(_, t)| t.herds.iter().map(|h| h.1).sum::<f32>() > 20.0).nth(n * 37).map(|(t, _)| m(s.land.tracts[t].middle));
            Some((herd.or_else(|| town(n / 4 + 2))?, 900.0))
        }
        _ => Some((town(n / 4 + 3)?, 22_000.0)),
    }
}

pub(crate) fn places(st: &State) -> Vec<Place<Act>> {
    let last = last_whole(&st.games);
    let k = st.settings.text.max(1.0);
    let across = 270.0 * k.sqrt();
    let mut list = vec![title(st.w("start.title")), faint(st.w("start.years")), faint(st.say(&Said::new("start.version").with(Arg::Name(env!("CARGO_PKG_VERSION").to_string())))), El::Space(10.0)];
    let picture = last.and_then(|g| Some(st.gallery.file(g.picture.as_ref()?, g.kept)));
    if let Some(g) = last {
        if let Some(picture) = picture {
            // As wide as there is room inside the box, beside its scroll bar.
            let wide = (across / k - 35.0).min(200.0);
            list.push(El::Picture { picture, wide, high: wide * 0.625, on: false, tip: None, act: Some(Act::Continue) });
        }
        let under = st.say(&Said::new("start.last").with(Arg::Name(g.name.clone())).with(Arg::Year(g.day.year())));
        list.push(tipped(
            st.w("start.continue"),
            Act::Continue,
            tip("start.continue").said(Said::new("games.about").with(Arg::Name(g.planet.clone())).with(Arg::Number(f64::from(g.people), Unit::Count))),
        ));
        list.push(faint(under));
    }
    list.push(tipped(st.w("start.new"), Act::ToPlanets, tip("start.new")));
    // One card stands beside the menu: the planets, or what one is asked before a surprise.
    let asks = st.put("start.surprise") == "open";
    let ready_out = ready_shown(st) && !asks;
    list.push(toggle(st.w("start.ready"), ready_out, Act::Put("start.ready".to_string(), if ready_out { "no" } else { "open" }.to_string()), Some(tip("start.ready"))));
    list.push(toggle(st.w("start.surprise"), asks, if asks { Act::Put("start.surprise".to_string(), String::new()) } else { Act::Show(Side::Surprise) }, Some(tip("start.surprise"))));
    if !st.games.is_empty() { list.push(tipped(st.w("start.load"), Act::ToKeptGames, tip("start.load"))); }
    list.push(El::Space(8.0));
    let unread = super::whats_new::ITEMS.len().saturating_sub(st.kept.read);
    let news = if unread > 0 { st.say(&Said::new("start.whats_new.unread").with(Arg::Number(unread as f64, Unit::Count))) } else { st.w("start.whats_new") };
    list.push(button(news, Act::ToWhatsNew));
    list.push(button(st.w("start.settings"), Act::ToSettings));
    list.push(button(st.w("start.credits"), Act::ToCredits));
    list.push(button(st.w("start.quit"), Act::Quit));
    // Room for the whole list; the box is no higher than what is in it.
    let high = (if picture.is_some() { 610.0 } else { 480.0 }) * k;
    let mut at = st.middle(across, high);
    at.x = 48.0_f32.min(st.size[0] * 0.05);
    let mut places = vec![place(at, panel(scroll("start", column(6.0, list))))];
    if asks {
        let mut card = st.middle(430.0, 330.0);
        card.x = (at.x + at.w + 24.0).min(st.size[0] - card.w - 12.0);
        places.push(place(card, panel(super::surprise::before(st))));
    }
    else if ready_out {
        let x = at.x + at.w + 24.0;
        let (w, h) = ((st.size[0] - x - 24.0).min(900.0 * k), (st.size[1] - 96.0).min(560.0 * k));
        places.push(place(draw::Rect { x, y: ((st.size[1] - h) / 2.0 - 10.0).max(12.0), w, h }, panel(ready_made(st, w))));
    }
    // What is seen behind the page, said small in the corner.
    if let Some(run) = &st.behind.run
        && let Some(s) = &run.sight
    {
        let said = Said::new("start.behind").with(Arg::Name(run.game.name.clone())).with(Arg::Year(s.day.year()));
        places.push(corner(st, st.say(&said)));
    } else {
        match &st.physics {
            super::Physics::Coming(_) => places.push(corner(st, st.w("start.physics"))),
            // Whoever has changed a file of facts is told which line it is.
            super::Physics::Broken(why) if !why.is_empty() => places.push(corner(st, format!("{}: {why}", st.w("start.physics.broken")))),
            super::Physics::Broken(_) => places.push(corner(st, st.w("start.physics.broken"))),
            super::Physics::Here(_) => {}
        }
    }
    places
}

/// Whoever has never played finds a world to begin with at once; later it is one click away.
fn ready_shown(st: &State) -> bool {
    match st.put("start.ready") { "open" => true, "no" => false, _ => st.games.is_empty() }
}

/// The planets that come with the game: what each looks like, its name, and what it is good for.
fn ready_made(st: &State, wide_: f32) -> El<Act> {
    let k = st.settings.text.max(1.0);
    let across = ((wide_ / (168.0 * k)) as usize).clamp(1, 5);
    // The box is measured in points of the window, and what is in it in points at the usual size of text.
    let each = (wide_ / k - 28.0) / across as f32 - 10.0;
    let known = st.facts().is_some();
    let card = |n: usize| {
        let Some(p) = crate::globe::READY.get(n) else { return wide(each, El::Nothing) };
        let word = format!("planet.ready.{}", p.key);
        let act = Some(Act::Ready(n));
        let picture = st.gallery.carried(p.key, p.picture);
        let about = tip(word.clone());
        wide(each, column(3.0, vec![
            El::Picture { picture, wide: each, high: each * 0.72, on: false, tip: Some(about.clone()), act: act.clone() },
            El::Term { text: st.w(&word), look: TextLook::Heading, tip: about, act },
            small(st.w(&format!("tip.{word}"))),
        ]))
    };
    let rows = crate::globe::READY.len().div_ceil(across);
    let mut all = vec![row(8.0, vec![term(st.w("start.ready"), TextLook::Heading, tip("start.ready")), fill(small(st.w(if known { "start.ready.said" } else { "start.physics" })))])];
    all.extend((0..rows).map(|r| row(10.0, (0..across).map(|c| card(r * across + c)).collect())));
    scroll("start.ready", column(12.0, all))
}

/// A few small words in the corner, on paper no larger than they are.
fn corner(st: &State, text: String) -> Place<Act> {
    let k = st.settings.text.max(1.0);
    let (w, h) = (((st.ruler.wide(&text, ui::TextLook::Faint) + 24.0) * k).min(st.size[0] - 24.0), 30.0 * k);
    place(draw::Rect { x: st.size[0] - w - 12.0, y: st.size[1] - h - 12.0, w, h }, El::Panel { pad: 7.0, kid: Box::new(faint(text)) })
}

/// Where the eye goes when a game is opened: the largest town, seen with its country.
pub(crate) fn first_look(run: &mut Running) {
    let largest = run.sight.as_ref().and_then(|s| s.board.towns_alive().max_by_key(|(_, t)| t.people).map(|t| t.0));
    if let Some((at, _)) = largest.and_then(|t| run.place_of(Thing::Town(t))) {
        let (x, y) = at.m();
        run.camera.go([x, y], Some(32_000.0));
    }
}
