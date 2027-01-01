//! While a region is made ready. The planet turns until the region faces the player, with
//! its outline on it, and a line says what is being done; then the view goes down to it.
//! "love the loading screen spinning the world!" (Stella, 21 Dec 2026).

use super::{State, Where, place};
use crate::act::Act;
use crate::later::{Come, Later};
use crate::parts::*;
use crate::running::Running;
use game::{Game, Order, Player};
use base::{Arg, Said, Unit};
use planet::Region;
use std::path::PathBuf;
use std::sync::Arc;
use ui::Place;

/// A game on its way. First a player has to be there, then its first month.
pub(crate) struct Coming {
    player: Option<Later<Result<Player, String>>>,
    run: Option<Running>,
    pub region: Option<Region>,
    pub name: String,
    surprise: Option<super::surprise::Asked>,
    /// Play as soon as it is there: a new game does, an opened one stands as it was left.
    plays: bool,
    /// Years that a new game lives unseen before its first day.
    years_before: i32,
    /// Seconds since everything was ready, while the view goes down.
    down: f32,
    /// Is its land on the card already?
    laid: bool,
}

impl Coming {
    /// Its first day with its land, as soon as there is one.
    pub fn land(&self) -> Option<&Running> { self.run.as_ref().filter(|r| r.ready()) }
}

/// The way down takes this long, and longer where the land is not laid by then.
const DOWN_S: f32 = 1.6;

impl State {
    /// A new game on a piece of the planet at hand. The game starts threads of its own.
    pub(crate) fn begin_game(&mut self, game: Game, surprise: Option<super::surprise::Asked>) {
        self.globe.hold_region(Some(game.region.clone()));
        self.behind.run = None;
        let folder = self.shelf.room_for(&game.name);
        let years_before = game.beginning.years_before;
        self.coming = Some(Coming {
            region: Some(game.region.clone()),
            name: game.name.clone(),
            // Reading out a planet and cutting a region from it is not for the thread that draws.
            player: Some(Later::start(move || Ok(Player::begin_in(game, &folder)))),
            run: None,
            surprise,
            plays: true,
            years_before,
            down: 0.0,
            laid: false,
        });
        self.at = Where::Loading;
    }

    pub(crate) fn load(&mut self, path: PathBuf) {
        let name = self.games.iter().find(|g| g.path == path).map(|g| g.name.clone()).unwrap_or_default();
        // The one behind the start page may be the same, and only one may write in its folder.
        // If it is still on its way, that one is waited for.
        self.behind.run = None;
        let on_its_way = if self.behind.path.as_ref() == Some(&path) { self.behind.coming.take() } else { None };
        self.coming = Some(Coming {
            player: Some(on_its_way.unwrap_or_else(|| Later::start(move || Player::load(&path).map_err(|e| e.to_string())))),
            run: None,
            region: None,
            name,
            surprise: None,
            plays: false,
            years_before: 0,
            down: 0.0,
            laid: false,
        });
        self.at = Where::Loading;
    }

    pub(crate) fn take_in_coming(&mut self) -> bool {
        let shape = self.size[0] / self.size[1];
        let Some(coming) = &mut self.coming else { return false };
        let mut new = false;
        if let Some(later) = &coming.player {
            match later.come() {
                Come::NotYet => {}
                Come::Here(Ok(player)) => {
                    let mut run = Running::new(player, super::new_stage(), shape, crate::speed_named(&self.settings.speed));
                    run.surprise = coming.surprise.take();
                    coming.region = Some(run.game.region.clone());
                    // An opened game brings its own planet.
                    let planet = run.game.planet.clone();
                    if !self.globe.planet.as_ref().is_some_and(|p| Arc::ptr_eq(p, &planet)) {
                        self.globe.put_on_show(planet);
                        self.globe.hold_region(coming.region.clone());
                    }
                    coming.run = Some(run);
                    coming.player = None;
                    new = true;
                }
                Come::Here(Err(_)) => {
                    self.coming = None;
                    self.at = Where::Games;
                    self.typed.insert("games.trouble".to_string(), "games.trouble".to_string());
                    return true;
                }
                Come::Never => {
                    self.coming = None;
                    self.at = Where::Start;
                    return true;
                }
            }
        }
        if let Some(run) = &mut coming.run { new |= run.refresh(self.clock, &self.settings); }
        new
    }

    /// What the card has of the land that is coming. Whoever went down sooner would see the blue of the open sea.
    pub(crate) fn look_at_the_card(&mut self, painter: &draw::Painter) {
        if let Some(coming) = &mut self.coming { coming.laid = coming.land().is_some_and(|r| r.stage.has_land() && painter.has_land(&r.stage)); }
    }

    pub(crate) fn move_coming(&mut self, seconds: f32) -> bool {
        let Some(coming) = &mut self.coming else { return false };
        let still = crate::keys::Down::default();
        self.globe.age = None;
        match &coming.region {
            Some(r) => self.globe.to.at = r.middle,
            None => self.globe.drift(seconds),
        }
        let radius = self.globe.radius_km();
        let ready = coming.run.as_ref().is_some_and(|r| r.ready());
        self.globe.to.far_km = if ready { radius * 0.35 } else { radius * 2.4 };
        self.globe.move_on(seconds, &still);
        if !ready { return true; }
        coming.down += seconds;
        // The land is laid while the view goes down to it.
        if let Some(run) = &mut coming.run
            && let Some(sight) = run.sight.clone()
        {
            run.stage.hills(self.settings.hills);
            run.stage.look(&sight, &run.camera.now, run.when());
        }
        if coming.down < DOWN_S || !coming.laid { return true; }
        let Some(Coming { run: Some(mut run), plays, .. }) = self.coming.take() else { return true };
        super::start::first_look(&mut run);
        super::surprise::begun(&mut run);
        if plays { run.order(Order::Play(run.speed)); }
        self.run = Some(run);
        self.at = Where::Game;
        self.games = self.shelf.games();
        true
    }
}

pub(crate) fn places(st: &State) -> Vec<Place<Act>> {
    let Some(coming) = &st.coming else { return Vec::new() };
    let busy = coming.run.as_ref().and_then(|r| r.standing.busy.clone());
    let (said, share) = match (&busy, coming.run.as_ref().is_some_and(|r| r.ready())) {
        (_, true) => (st.w("loading.down"), 1.0),
        (Some((said, share)), _) => (st.say(said), f64::from(*share)),
        _ => (st.w("loading.begins"), 0.0),
    };
    let name = if coming.name.is_empty() { st.w("loading.game") } else { coming.name.clone() };
    let mut kids = vec![heading(name), small(said), gauge(share, crate::inks::navy(), 6.0)];
    // A new game takes a while to be ready, and whoever waits wants to know for what.
    if coming.plays {
        let begins = coming.run.as_ref().map(|r| r.game.beginning.clone()).unwrap_or_default();
        kids.push(faint(match coming.years_before {
            _ if begins.is_later() => st.say(&Said::new("loading.why.later").with(Arg::Year(begins.year))),
            ..1 => st.w("loading.why"),
            years => st.say(&Said::new("loading.why.years").with(Arg::Number(f64::from(years), Unit::Count))),
        }));
    }
    let k = st.settings.text.max(1.0);
    let mut at = st.middle(460.0 * k.sqrt(), (if coming.plays { 148.0 } else { 104.0 }) * k);
    at.y = st.size[1] - at.h - 24.0;
    let mut out = vec![place(at, panel(column(8.0, kids)))];
    // Somebody's first game: while they wait they can read how one gets about in it.
    if st.games.len() <= 1 {
        let k = st.settings.text.max(1.0);
        out.push(place(draw::Rect { x: 24.0, y: 24.0, w: (350.0 * k).min(st.size[0] - 48.0), h: 220.0 * k }, panel(super::questions::ways_about(st))));
    }
    out
}
