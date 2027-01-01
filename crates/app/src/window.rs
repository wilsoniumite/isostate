//! The window: what the player does goes to the screens, what the screens want goes to the
//! painter, and what is in view to the loudspeaker.
//!
//! The screens are laid out in points, the painter works in dots. On a fine screen a point
//! is one and a half dots or two. Everything goes from one to the other in here.

use crate::behind::{Seen, Told, seen};
use crate::carried;
use crate::fault::{self, Log};
use crate::kept;
use crate::keys;
use crate::pace::{Due, Pace, now};
use crate::trades;
use draw::{Painter, Quality};
use game::Shelf;
use screens::{Screens, Settings};
use sound::Sound;
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};
use ui::{Doing, KeyName, Words};
use winit::application::ApplicationHandler;
use winit::dpi::{LogicalSize, PhysicalPosition, PhysicalSize};
use winit::event::{ElementState, Ime, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow};
use winit::keyboard::{KeyCode, ModifiersState, PhysicalKey};
use winit::window::{Fullscreen, Window, WindowId};

/// Everything fits a window of this size, in points (design page 18).
const LEAST: [f64; 2] = [1280.0, 720.0];
/// Whether the window has been covered is asked this often while it has no keyboard.
const LOOK_AGAIN: Duration = Duration::from_secs(1);
/// The settings are kept when nobody has touched them for so long.
const AT_REST: Duration = Duration::from_secs(2);

/// What is in view is looked over for the sounds so many seconds apart: the ear does not ask
/// for more, and a region has thousands of works.
const HEARD_EVERY: f32 = 0.1;

pub struct Program {
    /// Goes first when the program is dropped: it holds the game, which keeps itself then.
    screens: Screens,
    painter: Option<Painter>,
    window: Option<Arc<Window>>,
    sound: Sound,
    /// The world has stopped, and why is in the log.
    stopped: bool,
    /// The last day on which a note was let pass, and how often one was.
    let_pass: (Option<base::Day>, u32),
    /// What was in view when it was last looked over for the sounds, and the seconds since.
    heard: scene::Heard,
    since_heard: f32,
    /// The loudspeaker has been told what each good is, so that its works sound like it.
    knows_goods: bool,
    words: Words,
    folder: PathBuf,
    log: Log,

    /// The settings as they were last carried out, and when they changed if they have not
    /// been kept since.
    settings: Settings,
    unkept: Option<Instant>,

    pace: Pace,
    told: Told,
    seen: Seen,
    looked: Instant,
    /// The keys that are down, each with the name under which it went down.
    held: BTreeMap<PhysicalKey, KeyName>,
    with: ModifiersState,
    /// Why the program had to end before it began.
    pub trouble: Option<String>,
}

impl Program {
    pub fn new(shelf: Shelf, settings: Settings, words: Words, log: Log) -> Program {
        let folder = shelf.folder.clone();
        let mut sound = Sound::new(&carried::sounds());
        sound.loud(&settings.loud);
        Program {
            screens: Screens::new(shelf, settings.clone(), words.clone(), carried::TONGUES),
            painter: None,
            window: None,
            sound,
            stopped: false,
            let_pass: (None, 0),
            heard: scene::Heard::default(),
            since_heard: HEARD_EVERY,
            knows_goods: false,
            words,
            folder,
            log,
            settings,
            unkept: None,
            pace: Pace::new(),
            told: Told { focused: true, occluded: false, empty: false },
            seen: Seen::Front,
            looked: now(),
            held: BTreeMap::new(),
            with: ModifiersState::empty(),
            trouble: None,
        }
    }

    /// Opens the window as large as the screen has room for, and never smaller than
    /// everything needs, unless the screen itself is.
    fn open(&mut self, events: &ActiveEventLoop) -> Result<(), String> {
        let screen = events.primary_monitor().or_else(|| events.available_monitors().next());
        let room = screen.as_ref().map_or([1600.0, 900.0], |m| {
            let size = m.size().to_logical::<f64>(m.scale_factor());
            [size.width, size.height]
        });
        let of = |i: usize, share: f64| (room[i] * share).max(LEAST[i]).min(room[i] * 0.96);
        let size = [of(0, 0.84), of(1, 0.82)];
        let mut attributes = Window::default_attributes()
            .with_title(self.words.get("app.title"))
            .with_inner_size(LogicalSize::new(size[0], size[1]))
            .with_min_inner_size(LogicalSize::new(LEAST[0].min(room[0] * 0.9), LEAST[1].min(room[1] * 0.86)))
            .with_fullscreen(self.settings.full_screen.then_some(Fullscreen::Borderless(None)))
            // Shown when the first picture is on it, so that it does not begin with a flash.
            .with_visible(false);
        // In the middle, and a little above it for the bar at the foot of most screens. Left to itself
        // the system puts so large a window anywhere, and its lower edge with the buttons on it lay
        // under that bar.
        if let Some(m) = &screen {
            let off = |i: usize, share: f64| ((room[i] - size[i]).max(0.0) * share * m.scale_factor()) as i32;
            attributes = attributes.with_position(PhysicalPosition::new(m.position().x + off(0, 0.5), m.position().y + off(1, 0.25)));
        }
        let window = Arc::new(events.create_window(attributes).map_err(|e| e.to_string())?);
        let painter = Painter::new(window.clone(), quality(&self.settings)).map_err(|e| e.0)?;
        self.painter = Some(painter);
        self.window = Some(window.clone());
        self.resized(window.inner_size());
        self.picture();
        window.set_visible(true);
        window.focus_window();
        Ok(())
    }

    /// Dots of the screen for a point.
    fn scale(&self) -> f64 { self.window.as_ref().map_or(1.0, |w| w.scale_factor()) }

    fn resized(&mut self, size: PhysicalSize<u32>) {
        // A window that is put away is told that it has no size.
        self.told.empty = size.width == 0 || size.height == 0;
        if self.told.empty { return; }
        if let Some(painter) = &mut self.painter { painter.resize(size.width, size.height); }
        let points = size.to_logical::<f32>(self.scale());
        self.hear(Doing::Resized([points.width, points.height]));
    }

    fn hear(&mut self, doing: Doing) {
        self.screens.hear(doing);
        self.pace.touch();
    }

    fn key(&mut self, place: PhysicalKey, key: KeyName, down: bool) {
        if down { self.held.insert(place, key); } else { self.held.remove(&place); }
        let doing = Doing::Key { key, down, shift: self.with.shift_key(), ctrl: self.commands() };
        self.hear(doing);
    }

    /// Ctrl, or on a Mac the key that does its work there.
    fn commands(&self) -> bool { if cfg!(target_os = "macos") { self.with.super_key() || self.with.control_key() } else { self.with.control_key() } }

    /// A window that loses the keyboard is not told that a key was let go, and the view
    /// would drift on for ever.
    fn let_go(&mut self) {
        for key in std::mem::take(&mut self.held).into_values() { self.hear(Doing::Key { key, down: false, shift: false, ctrl: false }); }
        if self.commands() { self.hear(Doing::Changing(false)); }
        self.with = ModifiersState::empty();
    }

    fn picture(&mut self) {
        let Some(painter) = &mut self.painter else { return };
        let seconds = self.pace.begin();
        let again = self.screens.picture(painter, seconds);
        self.pace.end(again);

        self.since_heard += seconds;
        if self.since_heard >= HEARD_EVERY {
            self.since_heard = 0.0;
            self.heard = self.screens.heard();
        }
        if !self.knows_goods && !self.heard.works.is_empty() && let Some(all) = self.screens.facts() {
            self.sound.trades(trades::by_good(&all));
            self.knows_goods = true;
        }
        self.sound.hear(&self.heard, seconds);
        for name in self.screens.rings() { self.sound.play(name); }
        for line in self.sound.told() { self.log.line(&line); }
        // Why a world stopped is written down once. Whoever plays sees a page that says so, and closes it.
        let standing = self.screens.standing();
        // And what was let pass, for whoever looks for faults: once a month at the most, and not for ever.
        if let Some((day, what)) = standing.as_ref().and_then(|s| s.let_pass.clone()) && self.let_pass.0 != Some(day) && self.let_pass.1 < 60 {
            self.let_pass = (Some(day), self.let_pass.1 + 1);
            self.log.line(&format!("a note did not add up on {}, and the game went on: {}", crate::alone::names::written(day), what.iter().take(4).cloned().collect::<Vec<_>>().join("; ")));
        }
        match standing.and_then(|s| s.stopped) {
            Some(why) if !self.stopped => { self.log.line(&crate::fault::why_stopped(&why)); self.stopped = true; }
            Some(_) => {}
            None => self.stopped = false,
        }
        self.follow_settings();
    }

    /// Carries out what was changed on the page of settings, or by a key.
    fn follow_settings(&mut self) {
        if *self.screens.settings() == self.settings { return; }
        let new = self.screens.settings().clone();
        if new.full_screen != self.settings.full_screen && let Some(window) = &self.window {
            window.set_fullscreen(new.full_screen.then_some(Fullscreen::Borderless(None)));
        }
        let finer = quality(&new) != quality(&self.settings);
        if finer && let Some(painter) = &mut self.painter { painter.quality(quality(&new)); }
        if new.language != self.settings.language && let Ok(words) = carried::words_of(&new.language, &self.folder) {
            if let Some(window) = &self.window { window.set_title(words.get("app.title")); }
            self.words = words;
        }
        if new.loud != self.settings.loud { self.sound.loud(&new.loud); }
        self.settings = new;
        self.unkept = Some(now());
    }

    fn keep_settings(&mut self) {
        if self.unkept.take().is_none() { return; }
        if let Err(why) = kept::keep(&self.folder, &self.settings) { self.log.line(&why); }
    }

    /// Pictures a second: what the player allows, and never more than the screen can show. The
    /// painter does not wait for the screen when a picture is the same as the last one, and
    /// without this the program would then run round in circles.
    fn most(&self, window: &Window) -> u32 {
        let screen = window.current_monitor().and_then(|m| m.refresh_rate_millihertz()).map_or(240, |mhz| mhz / 1000 + 2);
        self.settings.at_most.map_or(screen, |n| n.min(screen))
    }

    fn look_whether_seen(&mut self) {
        let Some(window) = &self.window else { return };
        self.looked = now();
        let before = self.seen;
        self.seen = seen(window, self.told);
        if self.seen == before { return; }
        self.sound.behind(self.seen == Seen::Behind);
        if before == Seen::Behind { self.pace.touch(); }
    }

    /// The window goes at once. Keeping the game can take a moment, and nobody has to
    /// watch it.
    fn leave(&mut self, events: &ActiveEventLoop) {
        if events.exiting() { return; }
        self.log.line("leaving");
        self.unkept.get_or_insert(now());
        self.keep_settings();
        self.sound.behind(true);
        if let Some(window) = &self.window { window.set_visible(false); }
        events.exit();
    }

    /// Lets go of everything in turn; the game is kept on the way.
    pub fn end(self) {
        let Program { screens, painter, window, mut log, .. } = self;
        drop(screens);
        drop(painter);
        drop(window);
        log.line("the game is kept");
    }
}

impl ApplicationHandler for Program {
    fn resumed(&mut self, events: &ActiveEventLoop) {
        if self.window.is_some() { return; }
        if let Err(why) = self.open(events) {
            self.log.line(&format!("no window or no graphics card: {why}"));
            self.trouble = Some(fault::say(&self.words, "app.no_card", &[&why]));
            events.exit();
        }
    }

    fn window_event(&mut self, events: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => self.leave(events),
            WindowEvent::RedrawRequested => {
                if self.seen != Seen::Behind || self.pace.next(self.seen, u32::MAX) == Due::Now { self.picture(); }
            }
            WindowEvent::Resized(size) => {
                self.resized(size);
                self.look_whether_seen();
            }
            WindowEvent::ScaleFactorChanged { .. } => {
                // The new size follows in an event of its own where it changes.
                if let Some(size) = self.window.as_ref().map(|w| w.inner_size()) { self.resized(size); }
            }
            WindowEvent::Focused(focused) => {
                self.told.focused = focused;
                if !focused { self.let_go(); }
                self.look_whether_seen();
            }
            WindowEvent::Occluded(occluded) => {
                self.told.occluded = occluded;
                self.look_whether_seen();
            }
            WindowEvent::ModifiersChanged(with) => {
                let was = self.commands();
                self.with = with.state();
                if self.commands() != was { self.hear(Doing::Changing(!was)); }
            }
            WindowEvent::KeyboardInput { event, is_synthetic, .. } => {
                let down = event.state == ElementState::Pressed;
                // Keys that were already down when the window came to the front are not meant
                // for it.
                if is_synthetic && down { return; }
                // It comes up under the name under which it went down: Shift may have been let go of first, and then it writes another sign.
                let name = self.held.get(&event.physical_key).copied().filter(|_| !down).or_else(|| keys::key(&event));
                if let Some(key) = name && (!event.repeat || keys::repeats(key)) { self.key(event.physical_key, key, down); }
                if down && let Some(text) = keys::typed(&event, self.commands() || self.with.alt_key()) { self.hear(Doing::Typed(text)); }
            }
            WindowEvent::Ime(Ime::Commit(text)) => self.hear(Doing::Typed(text)),
            WindowEvent::CursorMoved { position, .. } => {
                let at = position.to_logical::<f32>(self.scale());
                self.hear(Doing::Move([at.x, at.y]));
            }
            WindowEvent::CursorLeft { .. } => self.hear(Doing::Leave),
            WindowEvent::MouseInput { state, button, .. } => {
                let down = state == ElementState::Pressed;
                match (button, keys::button(button)) {
                    (_, Some(button)) => self.hear(if down { Doing::Press(button) } else { Doing::Release(button) }),
                    // The thumb goes back, as it does everywhere else.
                    (MouseButton::Back, None) => self.key(PhysicalKey::Code(KeyCode::BrowserBack), KeyName::Back, down),
                    _ => {}
                }
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let turns = keys::wheel(delta, self.scale());
                if turns != 0.0 { self.hear(Doing::Wheel(turns)); }
            }
            // Two fingers drawn apart on a touchpad come nearer. A tenth more is a notch.
            WindowEvent::PinchGesture { delta, .. } if delta.is_finite() => self.hear(Doing::Wheel((delta * 10.0) as f32)),
            _ => {}
        }
    }

    fn about_to_wait(&mut self, events: &ActiveEventLoop) {
        if self.screens.wants_to_quit() { return self.leave(events); }
        let Some(window) = self.window.clone() else { return };
        let now = now();
        if !self.told.focused && now.duration_since(self.looked) >= LOOK_AGAIN { self.look_whether_seen(); }
        if self.unkept.is_some_and(|since| now.duration_since(since) > AT_REST) { self.keep_settings(); }

        // Put away altogether there is nothing to draw on.
        let due = if self.told.empty { Due::At(now + LOOK_AGAIN) } else { self.pace.next(self.seen, self.most(&window)) };
        events.set_control_flow(match due {
            Due::Now => {
                window.request_redraw();
                ControlFlow::Wait
            }
            // Awake in time to notice that the window has been uncovered.
            Due::At(at) if self.seen == Seen::Behind => ControlFlow::WaitUntil(at.min(now + LOOK_AGAIN)),
            Due::At(at) => ControlFlow::WaitUntil(at),
        });
    }
}

/// What the words of the settings mean for the painter.
pub fn quality(settings: &Settings) -> Quality {
    let at_most = settings.at_most;
    match settings.quality.as_str() {
        "plain" => Quality { shadows: 1024, smooth_edges: 1, at_most, narrow_focus: settings.narrow_focus, grass_and_people: false },
        "fine" => Quality { shadows: 4096, smooth_edges: 4, at_most, narrow_focus: settings.narrow_focus, grass_and_people: true },
        _ => Quality { shadows: 2048, smooth_edges: 4, at_most, narrow_focus: settings.narrow_focus, grass_and_people: true },
    }
}
