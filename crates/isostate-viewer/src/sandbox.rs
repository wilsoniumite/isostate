//! The sandbox (`docs/designs/sandbox.md` at v0.6.0): a game changed by hand.
//!
//! The tray of tools that hung under the clock is gone (docs/designs/screens.md,
//! section 1): each edit stands on the page of the thing it changes
//! (edit_here.rs), and a press sends it to the simulation's thread as an order
//! (`Cmd::ByHand`) under the hand's guards (`may_act`: the clock at the present,
//! nothing else asked of the simulation). The line the edit wrote in the news
//! comes back and goes up as a toast (`answers`). Two edits still take a tool in
//! hand, since they want a place on the map: Build a works, taken up from a
//! square's page, lists what could stand there (`SiteInfo::hand`,
//! `edits::works_offered`) under the square's note, with Build it here; and the
//! ground's brush, taken up on the Deposits view, paints by drags (ground.rs).
//! Escape puts either down.
//!
//! This file draws the hand's places: Run on on the clock's card (1, 10 or 25
//! years, played as fast as the simulation gives them and stopped at the
//! January turn of the year asked for; a press on the timeline ahead of the
//! present and a script's `goto:YEAR` run on in the same way, `run_to`), the
//! region's edits and Take back on the Edit page, the works offered on a
//! square, and the brush.

// see the note at the top of ui.rs
#![allow(deprecated)]

use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use isostate_core::edits::{Edit, Purse};

use bevy::ui::FocusPolicy;

use crate::ui::chip_button;
use crate::game::Game;
use crate::live::{Cmd, Live};
use crate::replay::Replay;
use crate::rulebook::Known;
use crate::ui::{text, INK, MUTED};
use crate::{clock, Data, Pick, Picked, Timeline, Toasts, UiFont};

/// The hand's ink, the blue-black of a pen (section 4.1).
pub const HAND_INK: Color = Color::srgb(0.13, 0.24, 0.45);

/// The hand's two refusals before anything is sent, the tray's and the Rules
/// tab's alike: it works only in the present, and one thing at a time.
pub const PAST: &str = "The hand works only in the present: this is a year gone by, and nothing was changed.";
pub const BUSY: &str = "The simulation is busy (a year turning, a run on, or an edit still out): nothing was changed. Try again in a moment.";

/// The tools, in the tray's order.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Tool {
    #[default]
    Look,
    Money,
    People,
    Harvest,
    Idea,
    Town,
    Works,
    /// GROUND-BRUSH: the brush on the ground (ground.rs)
    Ground,
}

impl Tool {
    const ALL: [Tool; 8] = [Tool::Look, Tool::Money, Tool::People, Tool::Harvest, Tool::Idea, Tool::Town, Tool::Works, Tool::Ground];

    /// The rows of choices, in the words of section 4.3: scripts click by them.
    /// (Idea's one row is the ideas not yet found, as the game's thread tells them.)
    fn rows(self) -> &'static [&'static [&'static str]] {
        match self {
            Tool::Look | Tool::Idea => &[],
            Tool::Money => &[&["Households", "Landlords", "Merchants"], &["This town", "Every town"], &["A tenth more", "Half as much again", "Double", "A tenth less", "Halved"]],
            Tool::People => &[&["A tenth more", "Half as many again", "A tenth fewer", "Halved"]],
            Tool::Harvest => &[&["This district", "The whole region"], &["A poor year", "A failure", "A bumper year"]],
            Tool::Town => &[&["Found a town here"]],
            Tool::Works => &[&["Build a works", "Close a works", "Found a university", "Close a university"]],
            Tool::Ground => &[&crate::ground::KIND_WORDS, &crate::ground::SIZE_WORDS, &["Lay down", "Take away"]],
        }
    }

    fn index(self) -> usize {
        Tool::ALL.iter().position(|&t| t == self).unwrap_or(0)
    }
}

/// With Build a works in hand, what could stand on the square taken, as the
/// game's thread told it (`SiteInfo::hand`, `edits::works_offered`).
#[derive(Clone, Debug, PartialEq)]
struct Offers {
    /// "Site 63 km E · 81 km S · Melbourne market area"
    place: String,
    /// the methods a works by hand may be built of here, the best expected return first
    list: Vec<Offer>,
    /// other known methods, either refused or without a positive expected return
    more: usize,
}

/// A works that may be built on the square: its method's name and label,
/// what it costs and what it should return a year (a fraction).
#[derive(Clone, Debug, PartialEq)]
struct Offer {
    name: String,
    label: String,
    cost: f64,
    ret: f64,
}

impl Offers {
    /// The list as the thread's answer gives it, or its sentence when no works
    /// can stand on the square. `place` says where the square is.
    fn of(hand: &Result<Vec<isostate_core::SiteOption>, String>, place: String) -> Result<Offers, String> {
        let options = hand.as_ref().map_err(|why| capital(why))?;
        // those that may be built and should pay: a works expected to lose money at last year's
        // prices may still be built by hand (the edit refuses it no more than the island's own
        // entrants are refused it), but it is not offered, and is counted with the refused
        let mut list: Vec<Offer> = options
            .iter()
            .filter(|o| o.allowed.is_ok())
            .filter_map(|o| o.sums.as_ref().ok().map(|s| Offer { name: o.name.clone(), label: o.label.clone(), cost: s.capital_cost, ret: s.expected_return }))
            .filter(|o| o.ret > 0.0)
            .collect();
        list.sort_by(|a, b| b.ret.total_cmp(&a.ret));
        // (a method the town does not know has no sums, and is not counted)
        let more = options.iter().filter(|o| o.sums.is_ok()).count() - list.len();
        Ok(Offers { place, list, more })
    }
}

/// A sentence begun with a capital.
fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or_else(String::new, |first| first.to_uppercase().chain(c).collect())
}

/// A sum of money as the core writes it, "12,400".
fn sum(x: f64) -> String {
    isostate_core::util::fmt_thousands_f0(x)
}

/// A firm's quote, as the tray and the Making panel both give it:
/// "Brickworks · Cost £622 · Expected return 42%/yr · Start 1 January 1792".
pub fn quote(label: &str, cost: f64, ret: f64, when: &str) -> String {
    // Every offer has a positive return. Don't round the smallest to zero.
    let rate = if ret < 0.001 { "<0.1%".to_string() } else { isostate_core::util::fmt_pct(ret, usize::from(ret < 0.1)) };
    format!("{label} · Cost £{} · Expected return {rate}/yr · Start {when}", sum(cost))
}

/// Where a site lies, as the firm's card says it: from the region's north-west corner to the
/// middle of its square, "63 km E · 81 km S" (the core's `inspect`).
pub fn site_words(cell: usize, width: usize) -> String {
    let km = isostate_core::landform::CELL_M / 1000.0;
    let w = width.max(1);
    format!("{:.0} km E \u{b7} {:.0} km S", ((cell % w) as f64 + 0.5) * km, ((cell / w) as f64 + 0.5) * km)
}

/// What each size chip multiplies by.
const MONEY_FACTORS: [f64; 5] = [1.1, 1.5, 2.0, 0.9, 0.5];
const PEOPLE_FACTORS: [f64; 4] = [1.1, 1.5, 0.9, 0.5];
const HARVEST_FACTORS: [f64; 3] = [0.9, 0.7, 1.1];

/// How a size reads in the tool's line.

/// The years Run on offers.
const RUN_ON: [usize; 3] = [1, 10, 25];

/// A run on to a year: where it began and where it stops.
#[derive(Clone, Copy, Debug)]
struct RunOn {
    /// the Run on chip that began it (its years), which stays inked while it
    /// lasts; none when the timeline or a script began it, or moved its year
    chip: Option<usize>,
    /// the newest year (as an index) when it began, and the one it stops at:
    /// the clock's whole number at the January it is to reach
    from: usize,
    to: usize,
    /// the clock when it began, for its line
    since: f32,
    /// the newest year when `game.follow` was last set: a step that is let go
    /// with no year come (a failed month) lets the run on go too
    armed: Option<usize>,
    /// when it began, in seconds since the app started
    began: f32,
}

/// A game changed by hand: present as a resource only in a sandbox.
#[derive(Resource, Default)]
pub struct Sandbox {
    pub tool: Tool,
    /// the chip chosen in each row of each tool's choices
    choice: [[usize; 3]; 8],
    run: Option<RunOn>,
    /// the last click seen (`Picked::stamp`)
    stamp: Option<u32>,
    /// an edit is out, made with this tool, and its answer goes up as a toast when it comes
    sent: Option<Tool>,
    /// the ideas not yet found (name and label), as the game's thread last told
    /// them; none while they are asked for afresh (the tool just taken up, or an
    /// idea just found by hand)
    ideas: Option<Vec<(String, String)>>,
    /// the idea chosen, by its name (`Content::tech_name`)
    idea: Option<String>,
    /// the newest year when the ideas were last asked for; none when they are to be asked again
    ideas_at: Option<usize>,
    /// the ideas are asked for, and the answer has not come
    asking: bool,
    /// with Build a works in hand: the square taken (`Sandbox::click`), and
    /// what could stand on it once the game's thread has said (none while it
    /// is asked about, an Err the sentence that no works can stand there)
    site: Option<usize>,
    offers: Option<Result<Offers, String>>,
    /// the method chosen among the offers, by its name (`Content::method_name`)
    method: Option<String>,
    /// the January the works would be built in, while the year is in progress
    /// (none at a turn, where it is built at once)
    turn: Option<i32>,
    /// raised whenever the tray is to be drawn again
    version: u64,
    drawn: Option<u64>,
}

/// Where the island stands when a run on is asked for.
#[derive(Clone, Copy, Debug)]
pub struct Present {
    /// the newest year worked out, as an index (`Data::latest`)
    pub latest: usize,
    /// the months of the year after it that have come
    pub months: usize,
    /// the run's last year, as an index
    pub last: usize,
}

impl Present {
    pub fn of(data: &Data, live: &Live) -> Present {
        Present { latest: data.latest(), months: live.months.min(11), last: data.r.ny.max(1) - 1 }
    }

    /// The clock at the present.
    pub fn clock(self) -> f32 {
        clock::at(self.latest, self.months)
    }
}

impl Sandbox {
    /// An edit taken back (back.rs): a run on stops, no edit is out, and the
    /// ideas are asked for again. The selection goes with the map's ring.
    pub fn forget(&mut self) {
        (self.run, self.sent, self.asking) = (None, None, false);
        (self.ideas, self.ideas_at) = (None, None);
        (self.site, self.offers, self.turn) = (None, None, None);
        self.version += 1;
    }

    /// Running on to a year.
    pub fn running(&self) -> bool {
        self.run.is_some()
    }

    /// The clock's whole number at the January a run on under way is to reach.
    pub fn target(&self) -> Option<usize> {
        self.run.map(|r| r.to)
    }

    /// Run on to the January whose clock is `to` (a year's end, as the clock
    /// counts: `clock::january`), as Run on's chips, a press on the timeline
    /// ahead of the present and a script's `goto:YEAR` all ask. The year is cut
    /// to the run's last; one at or behind the present starts nothing (false).
    /// A run on that has not begun puts the clock at the present and stops
    /// it; one under way has its year moved and its chip (`chip`, a chip's
    /// years, or none) changed, and goes on from where it was.
    pub fn run_to(&mut self, tl: &mut Timeline, at: Present, to: usize, chip: Option<usize>, now: f32) -> bool {
        let to = to.min(at.last);
        if to <= at.latest {
            return false;
        }
        match &mut self.run {
            Some(run) => {
                if (run.to, run.chip) == (to, chip) {
                    return true;
                }
                (run.to, run.chip) = (to, chip);
            }
            None => {
                // the clock goes to the present and stops: the years are asked for one after another
                tl.playing = false;
                tl.t = at.clock();
                self.run = Some(RunOn { chip, from: at.latest, to, since: tl.t, armed: None, began: now });
            }
        }
        self.version += 1;
        true
    }

    /// Build a works on `cell`, as a square's page asks (edit_here.rs): Works is taken up with
    /// the square, and what may stand there is asked for.
    pub fn build_on(&mut self, cell: usize) {
        self.tool = Tool::Works;
        self.choice[Tool::Works.index()][0] = 0;
        if self.site != Some(cell) {
            (self.site, self.offers) = (Some(cell), None);
        }
        self.version += 1;
    }

    /// A works is being chosen for a square.
    pub fn building(&self) -> bool {
        self.tool == Tool::Works && self.site.is_some()
    }

    fn chosen(&self, tool: Tool, row: usize) -> usize {
        self.choice[tool.index()][row]
    }

    /// The edit a click on `what` makes with the tool in hand, or why there is
    /// none; `town` is the town the click is on (`town_of`).
    fn edit(&self, town: Option<usize>, what: Option<Pick>) -> Result<Edit, &'static str> {
        let c = self.choice[self.tool.index()];
        let at = |every: bool| if every { Ok(None) } else { town.map(Some).ok_or("Click a town, or anywhere in a town's district.") };
        match self.tool {
            Tool::Look => Err(""),
            Tool::Money => {
                let purse = [Purse::Households, Purse::Landlords, Purse::Merchants][c[0]];
                Ok(Edit::Money { purse, town: at(c[1] == 1)?, factor: MONEY_FACTORS[c[2]] })
            }
            Tool::People => Ok(Edit::People { town: at(false)?.unwrap_or(0), factor: PEOPLE_FACTORS[c[0]] }),
            Tool::Harvest => Ok(Edit::Harvest { town: at(c[0] == 1)?, factor: HARVEST_FACTORS[c[1]] }),
            Tool::Idea => {
                if self.ideas.is_none() {
                    return Err("The ideas not yet found are still being asked for: nothing was changed. Try again in a moment.");
                }
                let Some(tech) = self.idea.clone() else { return Err("Choose an idea first: the chips are the methods and techniques not yet found.") };
                Ok(discover_edit(tech, at(false)?.unwrap_or(0)))
            }
            // (a pit clicked with the spot known is taken as the spot, `use_tool`)
            Tool::Town => match what {
                Some(Pick::Place { cell, .. }) => Ok(Edit::FoundTown { cell }),
                Some(Pick::Town(_)) => Err("Click open land, not a town."),
                Some(Pick::Firm(_)) => Err("Click open land, not a works."),
                Some(Pick::Pit { .. }) => Err("Click open land, not a pit."),
                None => Err("Click open land in a town's district."),
            },
            // (the spot is taken by `click`, and the works is built from its chip, `build`)
            Tool::Works => Err("Click the land, then choose a works and Build it here."),
            // (the brush paints by its own presses and drags, ground.rs)
            Tool::Ground => Err(""),
        }
    }

    /// GROUND-BRUSH: with the brush in hand, the kind (its place in
    /// `edits::Ground::ALL`), the size and whether it lays down, as its chips say.
    pub fn brush(&self) -> Option<(usize, usize, bool)> {
        let c = self.choice[Tool::Ground.index()];
        (self.tool == Tool::Ground).then_some((c[0], c[1], c[2] == 0))
    }

    /// A click on `what` with the tool in hand: the edit it makes (Some), or
    /// none when it only takes a spot, with Build a works in hand, whose list
    /// is then asked for (`game::ask_site` asks about the cell under any spot
    /// clicked in open country); or
    /// why nothing is done. Close a works is put down once used.
    fn click(&mut self, town: Option<usize>, what: Option<Pick>) -> Result<Option<Edit>, &'static str> {
        if self.tool != Tool::Works {
            return self.edit(town, what).map(Some);
        }
        let chosen = self.chosen(Tool::Works, 0);
        if chosen >= 2 {
            // a university founded or closed: the tool is put down after each use
            let edit = match (chosen, what, town) {
                (2, Some(Pick::Place { cell, .. }), _) => Edit::FoundUniversity { cell },
                (2, _, _) => return Err("Click the land in the town's district."),
                (_, Some(_), Some(t)) => Edit::CloseUniversity { town: t },
                _ => return Err("Click in the district of the town whose university is to close."),
            };
            self.tool = Tool::Look;
            self.version += 1;
            return Ok(Some(edit));
        }
        let close = chosen == 1;
        match (close, what) {
            (false, Some(Pick::Place { cell, .. })) => {
                if self.site != Some(cell) {
                    (self.site, self.offers) = (Some(cell), None);
                }
                self.version += 1;
                Ok(None)
            }
            (false, other) => {
                (self.site, self.offers) = (None, None);
                self.version += 1;
                Err(match other {
                    Some(Pick::Town(_)) => "Click the land, not a town.",
                    Some(Pick::Firm(_)) => "Click the land, not a works.",
                    Some(Pick::Pit { .. }) => "Click the land, not a pit.",
                    _ => "Click the land.",
                })
            }
            (true, Some(Pick::Firm(works))) => {
                // works that are to be closed are put down after each use (section 4.3)
                self.tool = Tool::Look;
                self.version += 1;
                Ok(Some(Edit::CloseWorks { works }))
            }
            (true, _) => Err("Click a works."),
        }
    }

    /// Closing the note or following a link can move the selection without
    /// another map click. Don't leave Build it here aimed at the old site.
    fn release_other_site(&mut self, what: Option<Pick>) {
        let Some(site) = self.site else { return };
        if !matches!(what, Some(Pick::Place { cell, .. }) if cell == site) {
            (self.site, self.offers) = (None, None);
            // (with the tray gone, Build a works is taken up from a square's page and put down with it)
            if self.tool == Tool::Works {
                self.tool = Tool::Look;
            }
            self.version += 1;
        }
    }

    /// The edit Build it here makes: the method chosen, on the cell under the spot taken.
    fn build(&self) -> Result<Edit, &'static str> {
        let Some(cell) = self.site else { return Err("Click the land first.") };
        let Some(Ok(offers)) = &self.offers else { return Err("What could stand there is still being asked for: nothing was changed. Try again in a moment.") };
        match &self.method {
            Some(m) if offers.list.iter().any(|o| &o.name == m) => Ok(Edit::BuildWorks { method: m.clone(), cell }),
            _ => Err("Choose a works first: the chips are those that may stand there."),
        }
    }

    /// Keep what the game's thread said could stand on the square taken: the
    /// method chosen stays while it is offered, else the best is chosen, and
    /// the tray is drawn again when anything differs. True when it did.
    fn keep_offers(&mut self, offers: Result<Offers, String>) -> bool {
        if self.offers.as_ref() == Some(&offers) {
            return false;
        }
        if let Ok(o) = &offers {
            if !self.method.as_ref().is_some_and(|m| o.list.iter().any(|x| &x.name == m)) {
                self.method = o.list.first().map(|x| x.name.clone());
            }
        }
        self.offers = Some(offers);
        self.version += 1;
        true
    }

    /// The line for the works chosen: what it costs and should return, and when it is built.
    fn offer_line(&self) -> Option<String> {
        let Some(Ok(offers)) = &self.offers else { return None };
        let o = offers.list.iter().find(|o| Some(&o.name) == self.method.as_ref())?;
        let when = match self.turn {
            Some(year) => format!("1 January {year}"),
            None => "now".to_string(),
        };
        Some(quote(&o.label, o.cost, o.ret, &when))
    }

    /// Keep the ideas not yet found, as the game's thread told them: the idea
    /// chosen is let go when it is no longer among them (found by hand or by the
    /// island), and the tray is drawn again when the list differs.
    fn keep_ideas(&mut self, list: Vec<(String, String)>) {
        if self.idea.as_ref().is_some_and(|i| !list.iter().any(|(n, _)| n == i)) {
            self.idea = None;
        }
        if self.ideas.as_ref() != Some(&list) {
            self.ideas = Some(list);
            self.version += 1;
        }
    }
}


/// Where the tray is drawn.
#[derive(Component)]
struct TrayRoot;
/// Where Run on's chips are drawn: in the clock's card (ui.rs).
#[derive(Component)]
pub struct RunOnRoot;
/// Where a works is chosen for a square: under the square's note (main.rs).
#[derive(Component)]
pub struct ToolSlot;
/// Where the ground's brush is: under the Deposits view's legend (overlay.rs).
#[derive(Component)]
pub struct BrushSlot;
/// The brush taken up or put down.
#[derive(Component)]
struct BrushChip;
#[derive(Component)]
struct ChoiceChip {
    row: usize,
    index: usize,
}
#[derive(Component)]
struct RunOnChip(usize);
/// A method's chip in the Works tool's list: its name; the chip carries its label.
#[derive(Component)]
struct MethodChip(String);
/// The chip that builds the works chosen on the square taken.
#[derive(Component)]
struct BuildHere;

/// The ground's brush is on the Deposits view: it is put down when the view goes.
fn tool_view(mut sb: ResMut<Sandbox>, ov: Res<crate::overlay::MapOverlay>) {
    if sb.tool == Tool::Ground && ov.colour() != Some(crate::overlay::M::DEPOSITS) {
        sb.tool = Tool::Look;
        sb.version += 1;
    }
}

pub fn plugin(app: &mut App) {
    app.add_systems(Update, tool_view.run_if(resource_exists::<Sandbox>));
    app.add_systems(PostStartup, setup.after(crate::ui::setup_hud).run_if(resource_exists::<Sandbox>)).add_systems(
        Update,
        (
            tray_clicks,
            use_tool,
            build_here,
            works_list.after(crate::game::pump),
            // (the answer is read in the frame it comes, before a question about the clicked
            // square, asked again after any order, puts the note of it away)
            answers.after(crate::game::pump).before(crate::game::ask_site),
            ideas,
            run_on.after(crate::time_input),
            draw_tray,
        )
            .chain()
            .run_if(resource_exists::<Sandbox>)
            .run_if(resource_exists::<Live>),
    );
}

fn setup(mut commands: Commands, slot: Query<Entity, With<crate::ui::TraySlot>>) {
    // the tools stand at the head of the Edit page (ui.rs), and take no pointer themselves: only
    // the cards in them keep the pointer off the map
    let Ok(slot) = slot.single() else { return };
    commands.entity(slot).with_children(|p| {
        p.spawn((Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(6.0), ..default() }, TrayRoot));
    });
}

/// The chips: a tool taken up or put down, a choice made, a run on begun or stopped.
#[allow(clippy::too_many_arguments)]
fn tray_clicks(
    brush: Query<&Interaction, (Changed<Interaction>, With<BrushChip>)>,
    choices: Query<(&Interaction, &ChoiceChip), Changed<Interaction>>,
    method_chips: Query<(&Interaction, &MethodChip), Changed<Interaction>>,
    runs: Query<(&Interaction, &RunOnChip), Changed<Interaction>>,
    keys: Res<ButtonInput<KeyCode>>,
    mut sb: ResMut<Sandbox>,
    mut tl: ResMut<Timeline>,
    data: Res<Data>,
    live: Res<Live>,
    time: Res<Time>,
) {
    if brush.iter().any(|i| *i == Interaction::Pressed) {
        sb.tool = if sb.tool == Tool::Ground { Tool::Look } else { Tool::Ground };
        sb.version += 1;
    }
    for (i, c) in &method_chips {
        if *i == Interaction::Pressed {
            sb.method = Some(c.0.clone());
            sb.version += 1;
        }
    }
    for (i, c) in &choices {
        if *i == Interaction::Pressed {
            let tool = sb.tool.index();
            sb.choice[tool][c.row] = c.index;
            sb.version += 1;
        }
    }
    for (i, r) in &runs {
        if *i != Interaction::Pressed {
            continue;
        }
        // the chip of a run on under way stops it at the next turn
        if sb.run.is_some_and(|run| run.chip == Some(r.0)) {
            sb.run = None;
            sb.version += 1;
        } else {
            let at = Present::of(&data, &live);
            sb.run_to(&mut tl, at, at.latest + r.0, Some(r.0), time.elapsed_secs());
        }
    }
    // Escape puts the tool down (and stops a run on, in `run_on`)
    if keys.just_pressed(KeyCode::Escape) && sb.tool != Tool::Look {
        sb.tool = Tool::Look;
        sb.version += 1;
    }
}

/// The town a click is on: the town clicked, or the one whose market the
/// clicked works, pit or spot of open country trades in (as the inspector's
/// own text reads it).
fn town_of(r: &Replay, what: Option<Pick>, k: usize) -> Option<usize> {
    match what? {
        Pick::Town(t) => Some(t),
        Pick::Firm(f) => r.header.firms.get(f).and_then(|f| usize::try_from(f.town).ok()),
        Pick::Pit { cell: c, .. } | Pick::Place { cell: c, .. } => r.catch.get(k * r.n + c).and_then(|&t| (t as usize).checked_sub(1)),
    }
}

/// What a tool takes from a click: a tool that takes a point (founding a
/// town, building a works, founding a university) takes the spot clicked
/// where a pit stands on it, and building a works or founding a university
/// where a town's ground does too, as the click on its square did; the cell
/// under the spot is what the edit names. Anything else takes the thing.
fn taken(sb: &Sandbox, r: &Replay, what: Option<Pick>, at: Option<(f32, f32)>) -> Option<Pick> {
    let point = match sb.tool {
        Tool::Town => matches!(what, Some(Pick::Pit { .. })),
        Tool::Works => matches!(sb.chosen(Tool::Works, 0), 0 | 2) && matches!(what, Some(Pick::Pit { .. } | Pick::Town(_))),
        _ => false,
    };
    match at.filter(|_| point) {
        Some((x, z)) => {
            let cell = crate::pick::cell_at(r, x, z);
            Some(if r.terrain[cell] > 0 { Pick::Place { x, z, cell } } else { what? })
        }
        None => what,
    }
}

/// Build can select the land under a pit or a town. Keep that spot as the
/// pick too, since game::ask_site only asks for offers for a picked place.
fn map_click(sb: &mut Sandbox, r: &Replay, k: usize, picked: &mut Picked) -> Result<Option<Edit>, &'static str> {
    let what = taken(sb, r, picked.what, picked.at);
    let edit = sb.click(town_of(r, what, k), what)?;
    if edit.is_none() {
        picked.what = what;
    }
    Ok(edit)
}

/// A click on the map with a tool in hand: the edit goes to the simulation.
#[allow(clippy::too_many_arguments)]
fn use_tool(mut sb: ResMut<Sandbox>, mut picked: ResMut<Picked>, tl: Res<Timeline>, data: Res<Data>, live: Res<Live>, mut game: ResMut<Game>, mut toasts: ResMut<Toasts>, time: Res<Time>) {
    if sb.site.is_some() {
        sb.release_other_site(picked.what);
    }
    let first = sb.stamp.is_none();
    if sb.stamp == Some(picked.stamp) {
        return;
    }
    sb.stamp = Some(picked.stamp);
    // (the click the game opened with, if any, is not a use of a tool; the brush paints by its own presses)
    if first || sb.tool == Tool::Look || sb.tool == Tool::Ground {
        return;
    }
    let now = time.elapsed_secs();
    let say = |toasts: &mut Toasts, line: &str| toasts.say("orders_refused", line, "By hand", now);
    if let Err(why) = may_act(&sb, &tl, &data, &live, &game) {
        say(&mut toasts, why);
        return;
    }
    let tool = sb.tool;
    let edit = match map_click(&mut sb, &data.r, data.latest(), &mut picked) {
        Ok(Some(e)) => e,
        // a spot taken, with Build a works in hand: its list is asked for
        Ok(None) => return,
        Err(why) => {
            say(&mut toasts, why);
            return;
        }
    };
    live.send(Cmd::ByHand(edit));
    game.busy = true;
    game.note = None;
    sb.sent = Some(tool);
}

/// The hand's edit for an idea, found in a town: the Idea tool's, and a
/// town's card's (`town_ideas`), made by this one function so that the two
/// cannot differ.
pub(crate) fn discover_edit(tech: String, town: usize) -> Edit {
    Edit::Discover { tech, town }
}

/// The edit the Idea tool makes with `name` chosen, on a click on town `town`:
/// for holding a town's card to the same edit (`town_ideas`).
#[cfg(test)]
pub(crate) fn idea_tool_edit(name: &str, town: usize) -> Edit {
    let mut sb = Sandbox { tool: Tool::Idea, ..default() };
    sb.keep_ideas(vec![(name.to_string(), name.replace('_', " "))]);
    sb.idea = Some(name.to_string());
    sb.edit(Some(town), Some(Pick::Town(town))).expect("the Idea tool makes an edit with an idea chosen and a town clicked")
}

/// TOWN-FLOW-HAND: the edits the Works tool makes with `method` built on
/// `cell` and with works `works` closed, for holding the Making panel's to
/// them (town_flow.rs).
#[cfg(test)]
pub(crate) fn works_tool_edits(cell: usize, method: &str, works: usize) -> (Edit, Edit) {
    let mut sb = Sandbox { tool: Tool::Works, ..default() };
    sb.site = Some(cell);
    sb.keep_offers(Ok(Offers { place: String::new(), list: vec![Offer { name: method.into(), label: method.into(), cost: 1.0, ret: 0.1 }], more: 0 }));
    let build = sb.build().expect("Build it here makes an edit with a works chosen on the square taken");
    sb.choice[Tool::Works.index()][0] = 1;
    let close = sb.click(None, Some(Pick::Firm(works))).expect("Close a works makes an edit on a works").expect("an edit");
    (build, close)
}

/// Send an edit made somewhere other than the map, under the tray's guards,
/// as if the tool `tool` had made it: its answer goes up as that tool's does
/// (`answers`). Or the guard's refusal, and nothing is sent.
pub(crate) fn send_as(tool: Tool, edit: Edit, sb: &mut Sandbox, tl: &Timeline, data: &Data, live: &Live, game: &mut Game) -> Result<(), &'static str> {
    may_act(sb, tl, data, live, game)?;
    live.send(Cmd::ByHand(edit));
    game.busy = true;
    game.note = None;
    sb.sent = Some(tool);
    Ok(())
}

/// The hand works only in the present, and one thing at a time: the tray's
/// two refusals before anything is sent, or Ok.
pub(crate) fn may_act(sb: &Sandbox, tl: &Timeline, data: &Data, live: &Live, game: &Game) -> Result<(), &'static str> {
    if (tl.t.floor() as usize) < data.latest() || data.r.filled >= data.r.ny {
        return Err(PAST);
    }
    if game.busy || live.turning() || sb.run.is_some() {
        return Err(BUSY);
    }
    Ok(())
}

/// Build it here: the works chosen is built on the square taken, under the
/// tray's guards; the tool stays in hand.
#[allow(clippy::too_many_arguments)]
fn build_here(q: Query<&Interaction, (Changed<Interaction>, With<BuildHere>)>, mut sb: ResMut<Sandbox>, tl: Res<Timeline>, data: Res<Data>, live: Res<Live>, mut game: ResMut<Game>, mut toasts: ResMut<Toasts>, time: Res<Time>) {
    if !q.iter().any(|i| *i == Interaction::Pressed) {
        return;
    }
    match may_act(&sb, &tl, &data, &live, &game).and_then(|()| sb.build()) {
        Ok(edit) => {
            live.send(Cmd::ByHand(edit));
            game.busy = true;
            game.note = None;
            sb.sent = Some(Tool::Works);
        }
        Err(why) => toasts.say("orders_refused", why, "By hand", time.elapsed_secs()),
    }
}

/// With Build a works in hand and a square taken, the list of what could
/// stand there is taken from the game's answer about the square
/// (`game.site`, which `game::ask_site` asks for after every click and again
/// after every order and every year), kept, and printed once as it comes:
/// `sandbox: on 31, 40: brickworks 622 42%, ...`. The January the works
/// would be built in is kept too, so the tray says it as the months go by.
fn works_list(mut sb: ResMut<Sandbox>, game: Res<Game>, data: Res<Data>, live: Res<Live>) {
    if sb.tool != Tool::Works {
        return;
    }
    // (the year in progress is the one after the newest worked out, and its turn the January after that)
    // A month already requested will run before a new order, even while the clock still shows January.
    let turn = (!live.at_turn()).then(|| data.r.y0 + data.latest() as i32 + 2);
    if sb.turn != turn {
        sb.turn = turn;
        sb.version += 1;
    }
    let Some(cell) = sb.site else { return };
    let Some(site) = game.site.as_ref().filter(|s| s.cell == cell) else { return };
    let r = &data.r;
    let at = format!("{}, {}", cell % r.w.max(1), cell / r.w.max(1));
    let place = match site.town.and_then(|t| r.header.towns.get(t)) {
        Some(t) => format!("Site {} · {} market area", site_words(cell, r.w), t.name),
        None => format!("Site {}", site_words(cell, r.w)),
    };
    let offers = Offers::of(&site.hand, place);
    if sb.keep_offers(offers.clone()) {
        match offers {
            Ok(o) => {
                let each: Vec<String> = o.list.iter().map(|x| format!("{} {} {}", x.label.to_lowercase(), sum(x.cost), isostate_core::util::fmt_pct(x.ret, 0))).collect();
                println!("sandbox: on {at}: {}{}", if each.is_empty() { "nothing offered".to_string() } else { each.join(", ") }, if o.more > 0 { format!("; {} other known methods", o.more) } else { String::new() });
            }
            Err(why) => println!("sandbox: on {at}: {why}"),
        }
    }
}

/// The edit's answer goes up as a toast: the line it wrote in the island's
/// news, with the figure before and after, or why it was refused. An idea's
/// answer has the ideas asked for again; a town's puts the tool down.
#[allow(clippy::too_many_arguments)]
fn answers(mut sb: ResMut<Sandbox>, game: Res<Game>, data: Res<Data>, live: Res<Live>, mut toasts: ResMut<Toasts>, time: Res<Time>, mut naming: ResMut<crate::naming::Naming>, scripted: Option<Res<crate::script::Script>>) {
    let Some(tool) = sb.sent else { return };
    if game.busy {
        return;
    }
    sb.sent = None;
    if tool == Tool::Idea {
        (sb.ideas, sb.ideas_at) = (None, None);
        sb.version += 1;
    }
    let when = clock::month_year(clock::date(data.r.y0, clock::at(data.latest(), live.months.min(11))));
    if let Some((ok, line)) = &game.note {
        let mut when = when;
        if *ok && tool == Tool::Town {
            // the order is taken: one founding waits for each year's end, so the tool is put down
            if let Some(january) = stands_from(line) {
                // (said beside the date: the line itself stays the news's title, which the toasts
                // match so that the news of it does not go up a second time)
                when = format!("{when}: the town stands from January {january}");
            }
            if sb.tool == Tool::Town {
                sb.tool = Tool::Look;
                sb.version += 1;
            }
            // and the card opens to name it (naming.rs; Lexi 25); not in a script, whose keys are its own
            if scripted.is_none() {
                naming.open(crate::naming::Target::Ordered, "");
            }
        }
        // (in the hand's ink and labelled "By hand", from stage 4)
        toasts.say(if *ok { "hand" } else { "orders_refused" }, line, &when, time.elapsed_secs());
        println!("sandbox: {} {when}: {line}", if *ok { "by hand," } else { "refused," });
    }
}

/// The January a town ordered by hand stands from: the year after the one its
/// order names ("... at the end of 1791").
fn stands_from(line: &str) -> Option<i32> {
    line.rsplit_once("at the end of ").and_then(|(_, y)| y.trim().parse::<i32>().ok()).map(|y| y + 1)
}

/// With Idea in hand, the ideas not yet found are asked of the game's thread
/// when the tool is taken up, after each of its edits and as each year comes
/// (never during a run on, nor while the year turns); the answer is kept, and
/// printed once as it comes: `sandbox: not yet found: label, label, ...`.
fn ideas(mut sb: ResMut<Sandbox>, known: Option<ResMut<Known>>, live: Res<Live>, data: Res<Data>, game: Res<Game>) {
    let Some(mut known) = known else { return };
    if sb.asking {
        if known.out() {
            return;
        }
        sb.asking = false;
        let list = known.unfound().to_vec();
        let labels: Vec<&str> = list.iter().map(|(_, label)| label.as_str()).collect();
        println!("sandbox: not yet found: {}", if labels.is_empty() { "nothing".to_string() } else { labels.join(", ") });
        sb.keep_ideas(list);
        return;
    }
    let latest = data.latest();
    if sb.tool == Tool::Idea && sb.ideas_at != Some(latest) && sb.run.is_none() && !game.busy && !live.turning() {
        sb.ideas_at = Some(latest);
        sb.asking = true;
        known.ask(&live);
    }
}

/// Run on: To January, armed again as each year comes, until the year asked
/// for is reached, the run's last year is played, or Space or Escape is
/// pressed (the year on its way still comes).
#[allow(clippy::too_many_arguments)]
fn run_on(mut sb: ResMut<Sandbox>, mut game: ResMut<Game>, mut tl: ResMut<Timeline>, data: Res<Data>, keys: Res<ButtonInput<KeyCode>>, mut toasts: ResMut<Toasts>, time: Res<Time>) {
    let Some(mut run) = sb.run else { return };
    let latest = data.latest();
    let stop = keys.just_pressed(KeyCode::Escape) || keys.just_pressed(KeyCode::Space) || tl.playing;
    let reached = latest >= run.to || data.r.filled >= data.r.ny;
    // a step let go with no year come: the month failed, and the reason is under the date
    let dropped = game.follow.is_none() && run.armed == Some(latest);
    if stop || reached || dropped {
        if stop {
            // (Space starts the clock in `time_input`: here it only stops the run on)
            tl.playing = false;
        }
        let secs = time.elapsed_secs() - run.began;
        let years = latest.saturating_sub(run.from);
        let line = format!(
            "Ran on {years} year{} from {} to January {} in {}{}",
            if years == 1 { "" } else { "s" },
            clock::month_year(clock::date(data.r.y0, run.since)),
            data.r.y0 + latest as i32 + 1,
            // the pace as the line under the date says it (21 December 2026: 94 years in an hour
            // read "0.0 years a second"); a run that made no year has no pace to give
            if years == 0 { clock::length_words(secs) } else { format!("{}: {}", clock::length_words(secs), clock::pace_words(years as f32 / secs.max(1e-3))) },
            if reached { "" } else { ", stopped short" }
        );
        println!("sandbox: {line}");
        toasts.say("hand", &line, "Run on", time.elapsed_secs());
        sb.run = None;
        sb.version += 1;
        return;
    }
    if game.follow.is_none() && !game.busy {
        tl.playing = false;
        game.follow = Some((latest + 1) as f32);
        run.armed = Some(latest);
        sb.run = Some(run);
    }
}

/// The hand's places, drawn again when a choice changes, a run on begins or ends, what there is
/// to take back changes, or a place is made afresh: Run on on the clock's card; the region's
/// edits and Take back on the Edit page; the works that may stand on a square under its note;
/// the brush under the Deposits view.
#[allow(clippy::too_many_arguments)]
fn draw_tray(
    mut commands: Commands,
    mut sb: ResMut<Sandbox>,
    font: Res<UiFont>,
    live: Res<Live>,
    data: Res<crate::Data>,
    q: Query<(Entity, Option<&Children>), With<TrayRoot>>,
    runs: Query<(Entity, Option<&Children>), With<RunOnRoot>>,
    tools: Query<(Entity, Option<&Children>), With<ToolSlot>>,
    brushes: Query<(Entity, Option<&Children>), With<BrushSlot>>,
    fresh: Query<(), Or<(Added<ToolSlot>, Added<BrushSlot>, Added<TrayRoot>)>>,
    mut back: Local<Option<String>>,
) {
    let now = crate::take_back::present(&data, &live);
    let line = crate::take_back::tray_line(&live.standing, now, live.kept);
    if *back != line || !fresh.is_empty() {
        *back = line;
        sb.version += 1;
    }
    if sb.drawn == Some(sb.version) {
        return;
    }
    sb.drawn = Some(sb.version);
    let clear = |commands: &mut Commands, children: Option<&Children>| {
        for c in children.into_iter().flat_map(|c| c.iter()) {
            commands.entity(c).despawn();
        }
    };
    let f = font.0.clone();
    let sb = &*sb;
    // Run on, on the clock's card
    for (runs, children) in &runs {
        clear(&mut commands, children);
        commands.entity(runs).with_children(|row| {
            row.spawn(text(&f, "Run on", 12.5, MUTED));
            for n in RUN_ON {
                let on = sb.run.is_some_and(|r| r.chip == Some(n));
                chip_button(row, &f, if n == 1 { "1 year".to_string() } else { format!("{n} years") }.as_str(), on, HAND_INK, RunOnChip(n));
            }
        });
    }
    // the Edit page: the region's edits, and Take back
    for (root, children) in &q {
        clear(&mut commands, children);
        commands.entity(root).with_children(|p| {
            p.spawn(block()).with_children(|c| crate::edit_here::region(c, &f));
            if let Some(line) = back.as_deref() {
                p.spawn(block()).with_children(|c| {
                    chip_row(c, |row| {
                        chip_button(row, &f, crate::take_back::TRAY_CHIP, false, HAND_INK, crate::take_back::TakeBackChip);
                    });
                    // a term and the date it goes back to; what the edit was and what taking it back
                    // does are in its tooltip (the core's line of the edit is a sentence)
                    let to = live.standing.back.map(crate::take_back::date_of).unwrap_or_default();
                    let lost = live.standing.back.map_or(0, |b| crate::take_back::months_lost(b, now));
                    let term = if lost > crate::take_back::ASK_PAST { format!("Last edit \u{b7} back to {to} \u{b7} {}", crate::take_back::span_words(lost)) } else { format!("Last edit \u{b7} back to {to}") };
                    let says = line.strip_prefix("Last edit \u{b7} ").unwrap_or(line).replace('\n', ". ");
                    c.spawn((text(&f, &term, 11.5, MUTED), crate::tips::Tip::new("Last edit", crate::tips::TipBody { term: "Last edit".into(), says: crate::words::plain(says), ..default() })));
                });
            } else if let Some(n) = live.resumed.as_ref().map(|r| r.by_hand).filter(|&n| n > 0) {
                // a saved game's edits stand: the copy to go back to is not kept in a save (21 December
                // 2026, an explorer found a rule set by hand that no longer offered its take back)
                p.spawn(block()).with_children(|c| {
                    let (term, says) = crate::take_back::standing_words(n);
                    c.spawn((text(&f, &term, 11.5, MUTED), crate::tips::Tip::new("Edits that stand", crate::tips::TipBody { term: "Edits that stand".into(), says: crate::words::plain(says), ..default() })));
                });
            }
        });
    }
    // the works that may stand on the square taken
    for (slot, children) in &tools {
        clear(&mut commands, children);
        if sb.building() {
            commands.entity(slot).with_children(|c| works_offered(c, &f, sb));
        }
    }
    // the brush, on the Deposits view
    for (slot, children) in &brushes {
        clear(&mut commands, children);
        commands.entity(slot).with_children(|c| brush(c, &f, sb));
    }
}

fn chip_row(p: &mut ChildSpawnerCommands, build: impl FnOnce(&mut ChildSpawnerCommands)) {
    p.spawn(Node { flex_wrap: FlexWrap::Wrap, align_items: AlignItems::Center, column_gap: Val::Px(6.0), row_gap: Val::Px(4.0), ..default() }).with_children(build);
}

/// A block of the hand's on a page: a paler patch of the panel's paper.
fn block() -> impl Bundle {
    (
        Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(6.0), padding: UiRect::axes(Val::Px(10.0), Val::Px(8.0)), border_radius: BorderRadius::all(Val::Px(10.0)), ..default() },
        BackgroundColor(crate::ui::PAPER_2),
        Interaction::default(),
        FocusPolicy::Block,
    )
}

/// The brush on the Deposits view (GROUND-BRUSH, ground.rs): Brush takes it up; in hand, its
/// kind, its size and whether it lays down or takes away, and a drag on the map paints.
fn brush(c: &mut ChildSpawnerCommands, f: &Handle<Font>, sb: &Sandbox) {
    let on = sb.tool == Tool::Ground;
    let ch = sb.choice[Tool::Ground.index()];
    let tip = crate::tips::Tip::new("Brush", crate::tips::TipBody { term: "Brush".into(), says: crate::words::glossary().pieces(&crate::ground::hint(ch[0], ch[1], ch[2] == 0), None), ..default() });
    c.spawn((Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(4.0), ..default() }, tip)).with_children(|c| {
        chip_row(c, |row| chip_button(row, f, if on { "Put the brush down" } else { "Brush" }, on, HAND_INK, BrushChip));
        if on {
            for (r, words) in Tool::Ground.rows().iter().enumerate() {
                chip_row(c, |row| {
                    for (i, w) in words.iter().enumerate() {
                        chip_button(row, f, w, sb.chosen(Tool::Ground, r) == i, HAND_INK, ChoiceChip { row: r, index: i });
                    }
                });
            }
        }
    });
}

/// With Build a works in hand and a square taken: where it is, the works that
/// may stand there by their labels (the best expected return first, one
/// chosen), how many more are known and refused, the line for the one chosen,
/// and Build it here. "Checking site…" until the game's thread has said.
fn works_offered(c: &mut ChildSpawnerCommands, f: &Handle<Font>, sb: &Sandbox) {
    match &sb.offers {
        None => {
            chip_row(c, |row| {
                row.spawn(text(f, "Checking site…", 12.5, MUTED));
            });
        }
        Some(Err(why)) => {
            c.spawn(text(f, why, 12.5, INK));
        }
        Some(Ok(o)) => {
            let tip = crate::tips::Tip::new("Site", crate::tips::TipBody {
                term: "Site".into(),
                says: crate::words::glossary().pieces(
                    "The ground the new firm would occupy. Its town offers each method allowed on it with a positive expected return, at last year's prices. The edit creates the money to build it.",
                    None,
                ),
                ..default()
            });
            c.spawn((text(f, &o.place, 12.5, MUTED), tip));
            if o.list.is_empty() {
                c.spawn(text(f, "No eligible methods", 12.5, INK));
            } else {
                chip_row(c, |row| {
                    for x in &o.list {
                        chip_button(row, f, &x.label, sb.method.as_ref() == Some(&x.name), HAND_INK, MethodChip(x.name.clone()));
                    }
                });
            }
            if o.more > 0 {
                c.spawn(text(f, &format!("Other known methods · {}", o.more), 12.5, MUTED));
            }
            if let Some(line) = sb.offer_line() {
                crate::ui::money_line(c, f, &line, 12.5, INK);
                chip_row(c, |row| chip_button(row, f, "Build it here", false, HAND_INK, BuildHere));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_asks_about_the_ground_under_a_town_or_pit_and_releases_a_dismissed_site() {
        let r = crate::replay::tiny(1750);
        let mut sb = Sandbox::default();
        for what in [Pick::Town(0), Pick::Pit { cell: 0, class: crate::world::QUARRY }] {
            // (Build a works is taken up from a square's page, and put down with the square)
            sb.tool = Tool::Works;
            let mut picked = Picked { what: Some(what), at: Some((1.25, 0.5)), stamp: 3, ..default() };
            assert_eq!(map_click(&mut sb, &r, 0, &mut picked), Ok(None));
            assert_eq!(picked.what, Some(Pick::Place { x: 1.25, z: 0.5, cell: 1 }));
            assert_eq!((sb.site, picked.stamp), (Some(1), 3));
            sb.keep_offers(Ok(Offers { place: String::new(), list: vec![], more: 0 }));
            sb.release_other_site(picked.what);
            assert!(sb.offers.is_some());
            sb.release_other_site(None);
            assert!(sb.site.is_none() && sb.offers.is_none());
        }
        // A label has no map position. It cannot supply a building site.
        sb.tool = Tool::Works;
        let mut label = Picked { what: Some(Pick::Town(0)), ..default() };
        assert!(map_click(&mut sb, &r, 0, &mut label).is_err());
        assert_eq!((sb.site, label.what), (None, Some(Pick::Town(0))));
        // Undo removes the selection, so there's no site awaiting an answer.
        sb.tool = Tool::Works;
        let mut land = Picked { what: Some(crate::pick::at_cell(1, r.w)), ..default() };
        assert_eq!(map_click(&mut sb, &r, 0, &mut land), Ok(None));
        sb.forget();
        assert_eq!(sb.site, None);
    }

    #[test]
    fn a_tool_makes_the_edit_its_chips_say() {
        // a click on open country is a spot, with the cell under it that the edit names
        let at = |c: usize| crate::pick::at_cell(c, 100);
        let mut sb = Sandbox { tool: Tool::Harvest, ..default() };
        // this district, a failure: a click needs a town
        sb.choice[Tool::Harvest.index()] = [0, 1, 0];
        assert_eq!(sb.edit(Some(4), Some(at(900))), Ok(Edit::Harvest { town: Some(4), factor: 0.7 }));
        assert!(sb.edit(None, None).is_err());
        // the whole island: any click will do
        sb.choice[Tool::Harvest.index()] = [1, 2, 0];
        assert_eq!(sb.edit(None, None), Ok(Edit::Harvest { town: None, factor: 1.1 }));
        sb.tool = Tool::Money;
        sb.choice[Tool::Money.index()] = [1, 1, 4];
        assert_eq!(sb.edit(Some(2), Some(Pick::Town(2))), Ok(Edit::Money { purse: Purse::Landlords, town: None, factor: 0.5 }));
        sb.tool = Tool::People;
        sb.choice[Tool::People.index()] = [3, 0, 0];
        assert_eq!(sb.edit(Some(2), Some(Pick::Firm(7))), Ok(Edit::People { town: 2, factor: 0.5 }));
        assert!(sb.edit(None, None).is_err());
        // an idea: nothing while the list is asked for, nor before one is chosen
        sb.tool = Tool::Idea;
        assert!(sb.edit(Some(3), Some(Pick::Town(3))).is_err());
        sb.keep_ideas(vec![("steel_rail".into(), "the steel rail".into()), ("dynamo".into(), "the dynamo".into())]);
        assert!(sb.edit(Some(3), Some(Pick::Town(3))).unwrap_err().starts_with("Choose an idea"));
        // the steel rail chosen: a click on a town, or anywhere in its market area, finds it there
        sb.idea = Some("steel_rail".into());
        assert_eq!(sb.edit(Some(3), Some(at(4000))), Ok(Edit::Discover { tech: "steel_rail".into(), town: 3 }));
        assert!(sb.edit(None, None).is_err());
        // found, it leaves the list, and the choice is let go
        let v = sb.version;
        sb.keep_ideas(vec![("dynamo".into(), "the dynamo".into())]);
        assert_eq!((sb.idea.clone(), sb.version), (None, v + 1));
        sb.keep_ideas(vec![]);
        // a town: a spot of open country makes the edit; a town, a works and a pit do not, and say so before anything is sent
        sb.tool = Tool::Town;
        assert_eq!(sb.edit(Some(1), Some(at(5123))), Ok(Edit::FoundTown { cell: 5123 }));
        assert_eq!(sb.edit(Some(1), Some(Pick::Town(1))), Err("Click open land, not a town."));
        assert_eq!(sb.edit(Some(1), Some(Pick::Firm(12))), Err("Click open land, not a works."));
        assert_eq!(sb.edit(Some(1), Some(Pick::Pit { cell: 5123, class: crate::world::QUARRY })), Err("Click open land, not a pit."));
        assert!(sb.edit(None, None).is_err());
        assert_eq!(Tool::Town.rows(), &[&["Found a town here"]]);
        assert_eq!(stands_from("By hand: a town to be founded at 31, 40, in Melbourne's district, at the end of 1791"), Some(1792));
        assert_eq!(stands_from("a town is already to be founded this year, at 31, 40"), None);
        // works (stage 7b). Build a works: a spot takes the site and makes no edit, and the
        // list asked about it is "Checking site…" until it comes
        sb.tool = Tool::Works;
        sb.choice[Tool::Works.index()] = [0, 0, 0];
        assert_eq!(sb.click(Some(1), Some(at(2950))), Ok(None));
        assert_eq!((sb.site, sb.offers.clone()), (Some(2950), None));
        assert!(sb.build().is_err(), "nothing to build until the list has come");
        // the list comes: the allowed methods that should pay, best return first and chosen at
        // the start; the refused ones the town knows, and one that should lose money, are
        // counted; one it does not know is not
        let option = |name: &str, cost: f64, ret: f64, allowed: Result<(), String>, known: bool| isostate_core::SiteOption {
            method: 0,
            name: name.into(),
            label: format!("{}{}", name[..1].to_uppercase(), &name[1..]),
            group: None,
            sums: if known { Ok(sums(cost, ret)) } else { Err("not known".into()) },
            allowed,
        };
        let hand = Ok(vec![
            option("brickworks", 622.0, 0.42, Ok(()), true),
            option("brewery", 16999.0, 0.19, Ok(()), true),
            option("ironworks", 9000.0, 0.30, Err("no room".into()), true),
            option("smithy", 1472.0, -0.39, Ok(()), true),
            option("dynamo", 1.0, 0.9, Err("not known in Melbourne yet".into()), false),
        ]);
        assert!(sb.keep_offers(Offers::of(&hand, "31, 40, in Melbourne's district".into())));
        assert!(!sb.keep_offers(Offers::of(&hand, "31, 40, in Melbourne's district".into())), "the same list is not drawn again");
        let o = sb.offers.clone().unwrap().unwrap();
        assert_eq!((o.list.iter().map(|x| x.name.as_str()).collect::<Vec<_>>(), o.more), (vec!["brickworks", "brewery"], 2));
        assert_eq!(sb.method.as_deref(), Some("brickworks"));
        assert_eq!(sb.offer_line().unwrap(), "Brickworks · Cost £622 · Expected return 42%/yr · Start now");
        sb.turn = Some(1792);
        let line = sb.offer_line().unwrap();
        assert_eq!(line, "Brickworks · Cost £622 · Expected return 42%/yr · Start 1 January 1792");
        let sums: Vec<_> = crate::ui::money_pieces(&line).into_iter().filter(|(_, ink)| ink.is_some()).collect();
        assert_eq!(sums, [("£622".to_string(), Some(true)), ("42%/yr".to_string(), Some(false))]);
        // Build it here makes BuildWorks with the method chosen, on the cell under the spot taken
        assert_eq!(sb.build(), Ok(Edit::BuildWorks { method: "brickworks".into(), cell: 2950 }));
        sb.method = Some("brewery".into());
        assert_eq!(sb.build(), Ok(Edit::BuildWorks { method: "brewery".into(), cell: 2950 }));
        let small = Ok(vec![option("brewery", 16999.0, 0.0004, Ok(()), true)]);
        assert_eq!(site_words(2950, 100), "101 km E \u{b7} 59 km S", "the firm card's form, not the square's numbers");
        sb.keep_offers(Offers::of(&small, format!("Site {}", site_words(2950, 100))));
        let line = sb.offer_line().unwrap();
        assert!(line.contains("Expected return <0.1%/yr"));
        assert!(crate::ui::money_pieces(&line).contains(&("<0.1%/yr".to_string(), Some(false))));
        // a method no longer offered is not built
        sb.method = Some("ironworks".into());
        assert!(sb.build().is_err());
        // no works can stand on the square: its sentence
        sb.keep_offers(Offers::of(&Err("no works can stand on the square at 0, 0: it is sea".into()), "0, 0".into()));
        assert_eq!(sb.offers, Some(Err("No works can stand on the square at 0, 0: it is sea".into())));
        // a town (named, with no spot) and a works are refused with Build, before anything is sent,
        // and the site is let go
        assert_eq!(sb.click(Some(1), Some(Pick::Town(1))), Err("Click the land, not a town."));
        assert_eq!(sb.click(Some(1), Some(Pick::Firm(12))), Err("Click the land, not a works."));
        assert_eq!((sb.site, sb.tool), (None, Tool::Works));
        // Close a works: a spot is refused, a works is closed, and the tool is put down
        sb.choice[Tool::Works.index()] = [1, 0, 0];
        assert_eq!(sb.click(Some(1), Some(at(2950))), Err("Click a works."));
        assert_eq!(sb.click(Some(1), Some(Pick::Town(1))), Err("Click a works."));
        assert_eq!(sb.tool, Tool::Works);
        assert_eq!(sb.click(Some(1), Some(Pick::Firm(12))), Ok(Some(Edit::CloseWorks { works: 12 })));
        assert_eq!(sb.tool, Tool::Look);
        assert_eq!(Tool::Works.rows(), &[&["Build a works", "Close a works", "Found a university", "Close a university"]]);
        // a university founded on a spot and closed in a district, the tool put down after each
        sb.tool = Tool::Works;
        sb.choice[Tool::Works.index()] = [2, 0, 0];
        assert_eq!(sb.click(Some(1), Some(Pick::Town(1))), Err("Click the land in the town's district."));
        assert_eq!(sb.click(Some(1), Some(at(2950))), Ok(Some(Edit::FoundUniversity { cell: 2950 })));
        assert_eq!(sb.tool, Tool::Look);
        sb.tool = Tool::Works;
        sb.choice[Tool::Works.index()] = [3, 0, 0];
        assert_eq!(sb.click(None, Some(at(2950))), Err("Click in the district of the town whose university is to close."));
        assert_eq!(sb.click(Some(4), Some(Pick::Town(4))), Ok(Some(Edit::CloseUniversity { town: 4 })));
        assert_eq!(sb.tool, Tool::Look);
        // the brush: its chips say the kind, the size and which way, and a click makes no edit
        sb.tool = Tool::Ground;
        sb.choice[Tool::Ground.index()] = [1, 2, 1];
        assert_eq!(sb.brush(), Some((1, 2, false)));
        assert_eq!(sb.edit(Some(1), Some(at(2950))), Err(""));
        // (what the brush does is said in its tooltip, ground.rs)
        let said = crate::ground::hint(1, 2, false);
        assert!(said.contains("iron ore") && said.contains("taken away"), "{said}");
        assert_eq!(Tool::Ground.rows()[0].len(), isostate_core::edits::Ground::ALL.len());
        // every row's chips have a factor and a word
        assert_eq!(Tool::Money.rows()[2].len(), MONEY_FACTORS.len());
        assert_eq!(Tool::People.rows()[0].len(), PEOPLE_FACTORS.len());
        assert_eq!(Tool::Harvest.rows()[1].len(), HARVEST_FACTORS.len());
    }

    /// A site's sums with nothing in them but a cost and an expected return.
    fn sums(capital_cost: f64, expected_return: f64) -> isostate_core::SiteSums {
        isostate_core::SiteSums {
            town: 0, K: 1.0, gate_price: 0.0, inputs: Vec::new(), input_cost: 0.0, heat: 0.0, heat_price: 0.0, heat_cost: 0.0, labor: 0.0, wage: 0.0, labor_cost: 0.0,
            margin: 0.0, rent_bid: 0.0, capital_cost, expected_return, agglo: 0.0, output: 0.0, town_demand: 0.0, town_output: 0.0, market_share: 0.0, price_ratio: 0.0,
        }
    }

    fn stopped_clock() -> Timeline {
        Timeline { t: 37.5, built: None, playing: true, speed: 1.0 }
    }

    #[test]
    fn a_run_on_from_a_chip_from_the_timeline_or_from_a_script_goes_to_the_same_january() {
        // an island begun in 1750, at January 1791 (the clock at 40), playing on to 2050
        let at = Present { latest: 40, months: 0, last: 299 };
        // the chip of ten years
        let (mut by_chip, mut tl) = (Sandbox::default(), stopped_clock());
        assert!(by_chip.run_to(&mut tl, at, at.latest + 10, Some(10), 1.0));
        // the clock went to the present and stopped
        assert_eq!((tl.t, tl.playing), (40.0, false));
        // the timeline pressed where January 1801 stands on it
        let x = 50.0 / 299.0 - 0.5;
        let (mut by_press, mut tl) = (Sandbox::default(), stopped_clock());
        assert!(by_press.run_to(&mut tl, at, crate::ui::timeline_year(x, 299), None, 1.0));
        // and goto:1801
        let (mut by_script, mut tl) = (Sandbox::default(), stopped_clock());
        assert!(by_script.run_to(&mut tl, at, clock::january(1750, 1801), None, 1.0));
        assert_eq!((by_chip.target(), by_press.target(), by_script.target()), (Some(50), Some(50), Some(50)));
        // the chip stays inked while its run on lasts; the others ink none
        assert_eq!((by_chip.run.unwrap().chip, by_press.run.unwrap().chip), (Some(10), None));
        // a press ahead while the run on is under way moves its year and lets go of the chip,
        // and the run on goes on from where it was, the clock where the years have brought it
        let mut tl = Timeline { t: 43.0, built: None, playing: false, speed: 1.0 };
        let v = by_chip.version;
        assert!(by_chip.run_to(&mut tl, Present { latest: 43, ..at }, 70, None, 2.0));
        let run = by_chip.run.unwrap();
        assert_eq!((run.to, run.chip, run.from, run.began, tl.t), (70, None, 40, 1.0, 43.0));
        assert_eq!(by_chip.version, v + 1);
        // the same press held for another frame changes nothing, and the tray is not drawn again
        assert!(by_chip.run_to(&mut tl, Present { latest: 43, ..at }, 70, None, 2.1));
        assert_eq!(by_chip.version, v + 1);
    }

    #[test]
    fn a_run_on_to_the_present_or_behind_it_starts_nothing_and_one_past_the_end_stops_there() {
        // in April 1791: January 1791 is behind the clock, and so is 1785
        let at = Present { latest: 40, months: 3, last: 299 };
        for to in [40, 34, 0] {
            let (mut sb, mut tl) = (Sandbox::default(), stopped_clock());
            assert!(!sb.run_to(&mut tl, at, to, None, 1.0), "{to}");
            assert!(sb.target().is_none() && sb.version == 0);
            // and the clock is left alone
            assert_eq!((tl.t, tl.playing), (37.5, true));
        }
        // January 1792 is ahead
        let (mut sb, mut tl) = (Sandbox::default(), stopped_clock());
        assert!(sb.run_to(&mut tl, at, 41, None, 1.0));
        assert!((tl.t - clock::at(40, 3)).abs() < 1e-6, "the clock goes to April 1791, the present: {}", tl.t);
        // twenty-five years from 2041 stop at the run's last year
        let near_the_end = Present { latest: 290, months: 0, last: 299 };
        let (mut sb, mut tl) = (Sandbox::default(), stopped_clock());
        assert!(sb.run_to(&mut tl, near_the_end, 290 + 25, Some(25), 1.0));
        assert_eq!(sb.target(), Some(299));
        // and with the last year played there is nothing to run on to
        let over = Present { latest: 299, months: 0, last: 299 };
        let (mut sb, mut tl) = (Sandbox::default(), stopped_clock());
        assert!(!sb.run_to(&mut tl, over, 310, Some(10), 1.0));
    }
}
