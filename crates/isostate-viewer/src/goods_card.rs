//! One step either way from a good or group. A live answer comes through
//! the inspector. A replay seeks to one year of its books on a worker thread.
//! Neither route makes the rendering thread wait for a year.

#![allow(deprecated)] // Interaction, shared with the rest of the viewer and its scripts

use crate::{
    Data, Timeline, UiFont,
    firm_card::money,
    game::Game,
    goods_list::{self, Book, money_short},
    inspector::Answers,
    live::Live,
    replay::{Header, Replay},
    tips::{self, THING_BROWN, Tip, TipBody, row},
    ui::{self, INK, MUTED, PAPER_2, RULE, UiState, text},
    words::{self, Link, Piece},
};
use bevy::{
    prelude::*,
    tasks::{IoTaskPool, Task, futures::check_ready},
    ui::{FocusPolicy, RelativeCursorPosition, ScrollPosition},
};
use isostate_core::{
    accounts::{Flow, KG, KL, KM, Use},
    goods_groups::{self as gg, Buyer, Card, Key, Maker, Set, Source},
    inspect::Thing,
};
use std::{
    io::{Read, Seek, SeekFrom},
    sync::Arc,
};

// ---------------------------------------------------------------- the record

/// Offsets in run.bin, checked against the file at load time. No account
/// rows are retained by a card after the worker has answered.
#[derive(Clone, Copy, Debug)]
struct Span {
    start: usize,
    len: usize,
}

impl Span {
    fn words<T>(self, f: &mut (impl Read + Seek), start: usize, n: usize, read: fn([u8; 4]) -> T) -> Result<Vec<T>, String> {
        if start > self.len || n > self.len - start {
            return Err("The year's figures run past the end of the table.".into());
        }
        let mut bytes = vec![0; n * 4];
        f.seek(SeekFrom::Start((self.start + start * 4) as u64)).and_then(|_| f.read_exact(&mut bytes)).map_err(|e| e.to_string())?;
        Ok(bytes.chunks_exact(4).map(|w| read(w.try_into().unwrap())).collect())
    }
}

#[derive(Clone, Debug)]
pub struct Record {
    path: String,
    first: usize,
    towns: usize,
    key: Key,
    methods: Vec<isostate_core::content::Outputs>,
    sectors: Vec<isostate_core::content::Outputs>,
    tables: [Span; 3],
    uses: [Span; 3],
    trade: [Span; 3],
    spread: f64,
}

impl Record {
    pub fn index(path: &str, header: &Header, key: &Key, sectors: &[usize], first: usize, base: usize, len: usize) -> Option<Arc<Self>> {
        let find = |name: &str| header.arrays.iter().find(|a| a.name == name);
        let span = |name: &str, dtype: &str| {
            let a = find(name)?;
            let start = base.checked_add(a.offset)?;
            (a.dtype == dtype && a.nbytes % 4 == 0 && start.checked_add(a.nbytes)? <= len).then_some(Span { start, len: a.nbytes / 4 })
        };
        let shape = &find("acct_goods")?.shape;
        let (n, towns) = (*shape.first()?, *shape.get(1)?);
        let table = |name: &str, items: usize, cols: usize| {
            let a = span(name, "float32")?;
            (find(name)?.shape == [n, towns, items, cols] && a.len == n.checked_mul(towns)?.checked_mul(items)?.checked_mul(cols)?).then_some(a)
        };
        let sparse = |name: &str| Some([span(&format!("acct_{name}_off"), "int32")?, span(&format!("acct_{name}_key"), "int32")?, span(&format!("acct_{name}_val"), "float32")?]);
        // The record holds the named output of each maker. It does not
        // carry the yields of an experimental joint production recipe.
        let methods = header.methods.iter().map(|m| vec![(m.out, 1.0)]).collect();
        let sector_outputs = sectors.iter().map(|&s| vec![(s, 1.0)]).collect();
        Some(Arc::new(Self {
            path: path.into(),
            first,
            towns,
            key: key.clone(),
            methods,
            sectors: sector_outputs,
            tables: [table("acct_goods", header.goods.len(), KG)?, table("acct_methods", header.methods.len(), KM)?, table("acct_land", sectors.len(), KL)?],
            uses: sparse("use")?,
            trade: sparse("trade")?,
            spread: isostate_core::default_params().merchant_spread,
        }))
    }

    /// The recorder writes the run's parameters beside run.bin. A standalone
    /// bin has just the named outputs and uses the game's standard spread.
    pub fn with_params(record: &mut Arc<Self>) {
        #[derive(serde::Deserialize)]
        struct Parameters {
            merchant_spread: f64,
        }
        let path = std::path::Path::new(&record.path).with_file_name("params.json");
        if let Some(p) = std::fs::read(path).ok().and_then(|bytes| serde_json::from_slice::<Parameters>(&bytes).ok()) {
            Arc::make_mut(record).spread = p.merchant_spread;
        }
    }

    /// The replay retains an index, not the account rows. Count its
    /// allocations (without allocator overhead), including the copied key.
    #[cfg(test)]
    pub fn bytes(&self) -> usize {
        fn storage<T>(v: &Vec<T>) -> usize {
            v.capacity() * std::mem::size_of::<T>()
        }
        let k = &self.key;
        let sections = k.sections.iter().map(|s| s.name.capacity() + s.label.capacity() + s.hue.capacity() + storage(&s.groups)).sum::<usize>();
        let groups = k.groups.iter().map(|g| g.name.capacity() + g.label.capacity() + storage(&g.goods)).sum::<usize>();
        let outputs = self.methods.iter().chain(&self.sectors).map(storage).sum::<usize>();
        std::mem::size_of::<Self>()
            + 3 * std::mem::size_of::<usize>()
            + self.path.capacity()
            + storage(&k.sections)
            + storage(&k.groups)
            + storage(&k.group_of)
            + sections
            + groups
            + storage(&self.methods)
            + storage(&self.sectors)
            + outputs
    }

    fn year(&self, mut f: impl Read + Seek, k: usize) -> Result<Year, String> {
        let j = k.checked_sub(self.first).ok_or("The books had not begun.")?;
        let mut read = |s: Span, cols| s.words(&mut f, j * self.towns * cols, self.towns * cols, f32::from_le_bytes);
        let goods = read(self.tables[0], self.key.group_of.len() * KG)?;
        let methods = read(self.tables[1], self.methods.len() * KM)?;
        let land = read(self.tables[2], self.sectors.len() * KL)?;
        let mut sparse = |[off, keys, values]: [Span; 3]| {
            let bounds = off.words(&mut f, j, 2, i32::from_le_bytes)?;
            let [a, b] = [bounds[0], bounds[1]];
            if a < 0 || a > b {
                return Err("The year's books have invalid row numbers.".to_string());
            }
            let (start, n) = (a as usize * 3, (b - a) as usize * 3);
            Ok((keys.words(&mut f, start, n, i32::from_le_bytes)?, values.words(&mut f, start, n, f32::from_le_bytes)?))
        };
        let (uk, uv) = sparse(self.uses)?;
        let (tk, tv) = sparse(self.trade)?;
        let uses = uk.chunks_exact(3).zip(uv.chunks_exact(3)).map(|(i, v)| Use { town: i[0] as u16, method: i[1] as u16, good: i[2] as u16, used: v[0], burnt: v[1], cost: v[2] }).collect();
        let trade = tk.chunks_exact(3).zip(tv.chunks_exact(3)).map(|(i, v)| Flow { from: i[0] as u16, to: i[1] as u16, good: i[2] as u16, qty: v[0], value: v[1], carting: v[2] }).collect();
        Ok(Year { goods, methods, land, uses, trade })
    }

    fn card(&self, y: &Year, set: Set, known: Option<&[bool]>) -> Card {
        let out = gg::Outputs { methods: &self.methods, sectors: &self.sectors };
        let tables = gg::Tables { towns: self.towns, goods: &y.goods, methods: &y.methods, land: &y.land, uses: &y.uses, trade: &y.trade };
        gg::card(&self.key, &out, &tables, set, self.spread, known)
    }
}

struct Year {
    goods: Vec<f32>,
    methods: Vec<f32>,
    land: Vec<f32>,
    uses: Vec<Use>,
    trade: Vec<Flow>,
}

fn known(r: &Replay, k: usize) -> Option<Vec<bool>> {
    let b = &r.builds;
    gg::methods_known(k, b.know_towns, b.techs, r.header.methods.len(), &r.town_active, &b.know)
}

/// Read the same year and threshold as Markets, restricted to one town.
/// The half-share threshold in Builds::knows is for drawing buildings.
fn known_here(b: &crate::replay::Builds, active: &[u8], methods: usize, k: usize, t: usize) -> Option<Vec<bool>> {
    if t >= b.know_towns || methods == 0 {
        return None;
    }
    let i = k.checked_mul(b.know_towns)?.checked_add(t)?;
    if *active.get(i)? == 0 {
        return None;
    }
    let from = i.checked_mul(b.techs)?;
    gg::methods_known(0, 1, b.techs, methods, &[1], b.know.get(from..)?)
}

/// A town may know how to make a good even when no works can afford to.
/// The methods known in town `t` in year `k`, and those known anywhere in the region: a town's
/// page draws them as a bar (town_page.rs).
pub(crate) fn methods_count(r: &Replay, k: usize, t: usize) -> Option<(usize, usize)> {
    if r.n_towns != r.builds.know_towns {
        return None;
    }
    let here = known_here(&r.builds, &r.town_active, r.header.methods.len(), k, t)?;
    let island = known(r, k)?;
    Some((here.iter().filter(|&&v| v).count(), island.iter().filter(|&&v| v).count()))
}

#[test]
fn town_methods_follow_the_selected_year_and_the_markets_threshold() {
    let b = crate::replay::Builds {
        know_towns: 2, techs: 3,
        // Two methods and one idea which is not a method.
        know: vec![5, 6, 255, 255, 0, 0, 127, 6, 255, 255, 255, 255],
        ..Default::default()
    };
    let active = [1, 0, 1, 1];
    let read = |k, t| known_here(&b, &active, 2, k, t);
    assert_eq!(read(0, 0), Some(vec![false, true]));
    assert_eq!(read(0, 1), None);
    assert_eq!(read(1, 0), Some(vec![true, true]));
    assert_eq!(read(0, 2), None);
    assert_eq!(read(2, 0), None);
}

#[cfg(test)]
pub fn from_bytes(bytes: &[u8], r: &Replay, k: usize, set: Set) -> Card {
    let rec = r.goods.record.as_ref().unwrap();
    let y = rec.year(std::io::Cursor::new(bytes), k).unwrap();
    rec.card(&y, set, known(r, k).as_deref())
}

// ---------------------------------------------------------------- fixture

/// A made-up good borrows its stand-in's transactions. Its own group
/// stands in for the stand-in's group. Each other group is represented by
/// the first of its real goods present in the fixture, or a stand-in for it.
struct Fixture {
    card: Card,
    goods: Vec<(usize, f64)>,
    group: usize,
    groups: Vec<Option<usize>>,
}

impl Fixture {
    fn plan(r: &Replay, rec: &Record, set: Set, k: usize) -> Option<Self> {
        let book = &r.goods;
        if !book.made_up {
            return None;
        }
        let year = r.y0 + k as i32;
        let y = book.years[k].as_ref()?;
        let members = set.goods(&book.key);
        let (group, head, unmet_towns) = match set {
            Set::Good(g) => (book.key.group_of[g], y.goods[g], y.good_towns[g]),
            Set::Group(gr) => (gr, y.groups[gr], y.group_towns[gr]),
        };
        let goods = members
            .iter()
            .filter_map(|&g| {
                if let Some(real) = book.real[g] {
                    return Some((real, 1.0));
                }
                let fake = book.fake[g].as_ref()?;
                fake.made_in(year).then(|| (fake.like, fake.scale * fake.price_over(year as f64)))
            })
            .collect();
        let groups = rec
            .key
            .groups
            .iter()
            .map(|gr| {
                gr.goods.iter().find_map(|&g| book.of_real(g)).or_else(|| book.fake.iter().position(|f| f.as_ref().is_some_and(|f| gr.goods.contains(&f.like)))).map(|g| book.key.group_of[g])
            })
            .collect();
        let rows = members.iter().map(|&g| y.goods[g]).collect();
        let card = Card { set: Some(set), goods: members, rows, head, unmet_towns, ..default() };
        Some(Self { card, goods, group, groups })
    }

    fn from_year(self, rec: &Record, y: &Year) -> Card {
        fn add<T: PartialEq>(rows: &mut Vec<(T, f64)>, key: T, amount: f64) {
            if let Some(x) = rows.iter_mut().find(|e| e.0 == key) {
                x.1 += amount;
            } else {
                rows.push((key, amount));
            }
        }
        fn order<T>(rows: &mut [(T, f64)]) {
            rows.sort_by(|x, y| y.1.total_cmp(&x.1));
        }
        let mut c = self.card;
        for (g, m) in self.goods {
            let a = rec.card(y, Set::Good(g), None);
            let group = |gr: usize| if gr == rec.key.group_of[g] { Some(self.group) } else { self.groups[gr] };
            for (s, v) in a.inputs {
                let key = match s {
                    Source::Group(gr) => group(gr).map(Source::Group),
                    _ => Some(s),
                };
                if let Some(key) = key {
                    add(&mut c.inputs, key, v * m);
                }
            }
            for (b, v) in a.buyers {
                let key = match b {
                    Buyer::Works(gr) => group(gr).map(Buyer::Works),
                    _ => Some(b),
                };
                if let Some(key) = key {
                    add(&mut c.buyers, key, v * m);
                }
            }
            for (t, v) in a.by_town {
                add(&mut c.by_town, t, v * m);
            }
            for (mk, v) in a.makers {
                add(&mut c.makers, mk, v * m);
            }
            for (house, value) in c.households.iter_mut().zip(a.households) {
                *house += value * m;
            }
            c.output += a.output * m;
            c.cleared += a.cleared * m;
            c.store += a.store * m;
            c.spoiled += a.spoiled * m;
            c.between.received += a.between.received * m;
            c.between.sent += a.between.sent * m;
            c.between.transport += a.between.transport * m;
            c.parts.materials += a.parts.materials * m;
            c.parts.fuel += a.parts.fuel * m;
            c.parts.land_inputs += a.parts.land_inputs * m;
            c.parts.transport += a.parts.transport * m;
            c.parts.wages += a.parts.wages * m;
            c.parts.rent += a.parts.rent * m;
            c.parts.profit += a.parts.profit * m;
            c.parts.merchants += a.parts.merchants * m;
        }
        c.remainder = c.output + c.between.gain() - c.bought() - c.store - c.spoiled;
        order(&mut c.inputs);
        order(&mut c.buyers);
        order(&mut c.by_town);
        order(&mut c.makers);
        c
    }
}

// ---------------------------------------------------------------- navigation

pub fn lookup(book: &Book, name: &str) -> Option<Set> {
    // (`good:NAME` is the good alone, where a goods group has its name too: grain)
    if let Some(name) = name.strip_prefix("good:") {
        return book.names.iter().zip(&book.labels).position(|(id, label)| id.eq_ignore_ascii_case(name) || label.eq_ignore_ascii_case(name)).map(Set::Good);
    }
    let matches = |s: &str| s.eq_ignore_ascii_case(name);
    book.key
        .groups
        .iter()
        .position(|g| matches(&g.name) || matches(&g.label))
        .map(Set::Group)
        .or_else(|| book.names.iter().zip(&book.labels).position(|(id, label)| matches(id) || matches(label)).map(Set::Good))
}

fn title(book: &Book, set: Set) -> &str {
    match set {
        Set::Group(gr) => &book.key.groups[gr].label,
        Set::Good(g) => &book.labels[g],
    }
}

#[derive(Default, Debug, Clone, PartialEq)]
pub struct Walk {
    here: Option<Set>,
    trail: Vec<Set>,
    more: [bool; 2],
}

impl Walk {
    pub fn is_open(&self) -> bool {
        self.here.is_some()
    }

    /// The good or group open, the trail's last step (the map's good follows it: overlay.rs).
    pub fn here(&self) -> Option<Set> {
        self.here
    }

    pub fn open(&mut self, set: Set) {
        if self.here == Some(set) {
            return;
        }
        if let Some(last) = self.here {
            if self.trail.len() == 4 {
                self.trail.remove(0);
            }
            self.trail.push(last);
        }
        self.here = Some(set);
        self.more = [false; 2];
    }

    /// Back to the `n`th good or group of the trail, as its step at the panel's head asks (trail.rs).
    pub fn back_to(&mut self, n: usize) {
        if n < self.trail.len() {
            self.here = Some(self.trail[n]);
            self.trail.truncate(n);
            self.more = [false; 2];
        }
    }

    pub fn back(&mut self) {
        if let Some(last) = self.trail.pop() {
            self.here = Some(last);
            self.more = [false; 2];
        }
    }
}

#[derive(Component)]
pub enum Action {
    Open(Set),
    Close,
    Fold(usize),
}

#[derive(Component)]
struct Panel;
#[derive(Component)]
struct Rows;

pub fn plugin(app: &mut App) {
    app.init_resource::<Ready>().add_systems(Startup, spawn_panel).add_systems(Update, (click, draw).chain());
}

// The panel's place beside the rail, widened for the good's page (layout.rs).
fn spawn_panel(mut commands: Commands) {
    commands
        .spawn((
            Node { flex_direction: FlexDirection::Column, ..default() },
            crate::layout::Place::fill(crate::layout::Slot::Page),
            GlobalZIndex(14),
        ))
        .with_children(|room| {
            room.spawn((
                Node {
                    // (as tall as the panel's place, as the rail's pages are)
                    height: Val::Percent(100.0),
                    padding: UiRect::all(Val::Px(16.0)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(4.0),
                    border_radius: BorderRadius::all(Val::Px(16.0)),
                    ..default()
                },
                BackgroundColor(ui::PAPER.with_alpha(1.0)),
                BoxShadow::new(Color::srgba(0.25, 0.18, 0.10, 0.18), Val::Px(0.0), Val::Px(3.0), Val::Px(0.0), Val::Px(10.0)),
                Interaction::default(),
                FocusPolicy::Block,
                ui::UiBlock,
                RelativeCursorPosition::default(),
                Visibility::Hidden,
                Panel,
            ));
        });
}

fn click(mut ui: ResMut<UiState>, picked: Res<crate::Picked>, mut stamp: Local<u32>, buttons: Query<(&Interaction, &Action), Changed<Interaction>>) {
    if *stamp != picked.stamp {
        *stamp = picked.stamp;
        if ui.card.is_open() {
            ui.card = default();
        }
    }
    for (i, action) in &buttons {
        if *i != Interaction::Pressed {
            continue;
        }
        match *action {
            Action::Open(set) => ui.card.open(set),
            Action::Close => ui.card = default(),
            Action::Fold(side) => ui.card.more[side] ^= true,
        }
    }
}

/// Headless views wait for their own card, including a change of year
/// on the same good. An unavailable year or a refused answer also settles.
#[derive(Resource, Default)]
pub struct Ready(Option<(Set, Option<usize>)>);

impl Ready {
    pub fn showing(&self, walk: &Walk, book: &Book, k: usize) -> bool {
        self.0 == walk.here.map(|set| (set, book.year_by(k).map(|(i, _)| i)))
    }
}

#[derive(Default)]
struct Shown {
    asked: Option<(Set, usize, usize, u64)>,
    reading: Option<Task<Result<Card, String>>>,
    held: Option<(Set, usize, Result<Card, String>)>,
    drawn: Walk,
    waiting: bool,
}

impl Shown {
    fn receive(&mut self, r: &Replay, set: Set, k: usize, live: Option<&Live>, orders: u64, answers: &mut Answers) -> bool {
        let book = &r.goods;
        let ask = (set, k, r.filled, orders);
        let question = Thing::Goods(set, k);
        if self.asked != Some(ask) {
            if live.is_some_and(Live::turning) {
                return false;
            }
            self.asked = Some(ask);
            self.reading = None;
            self.waiting = true;
            if let Some(live) = live {
                // A reply may have come after the card closed. It predates
                // this request and must not hide a later answer.
                let _ = answers.take_goods(question);
                answers.ask(live, question);
            } else if let Some(rec) = book.record.clone() {
                let knows = known(r, k);
                let fixture = Fixture::plan(r, &rec, set, k);
                self.reading = Some(IoTaskPool::get().spawn(async move {
                    let f = std::fs::File::open(&rec.path).map_err(|e| e.to_string())?;
                    let y = rec.year(f, k)?;
                    Ok(match fixture {
                        Some(plan) => plan.from_year(&rec, &y),
                        None => rec.card(&y, set, knows.as_deref()),
                    })
                }));
            } else {
                self.held = Some((set, k, Err("This recording lacks the year's books or its table of trade.".into())));
                self.waiting = false;
                return true;
            }
        }
        if !self.waiting {
            return false;
        }
        let arrived = if live.is_some() { answers.take_goods(question) } else { self.reading.as_mut().and_then(check_ready) };
        if let Some(result) = arrived {
            self.reading = None;
            self.held = Some((set, k, result));
            self.waiting = false;
            return true;
        }
        false
    }
}

#[allow(clippy::too_many_arguments)]
fn draw(
    mut commands: Commands,
    font: Res<UiFont>,
    icons: Option<Res<crate::icons::Icons>>,
    ui: Res<UiState>,
    tl: Res<Timeline>,
    data: Res<Data>,
    live: Option<Res<Live>>,
    game: Option<Res<Game>>,
    mut answers: ResMut<Answers>,
    mut images: ResMut<Assets<Image>>,
    mut state: Local<Shown>,
    mut ready: ResMut<Ready>,
    head: Res<crate::trail::Head>,
    mut panel: Query<(Entity, &mut Visibility), With<Panel>>,
    scroll: Query<&ScrollPosition, With<Rows>>,
) {
    let Ok((entity, mut visibility)) = panel.single_mut() else { return };
    let walk = &ui.card;
    let Some(set) = walk.here else {
        if state.drawn.is_open() {
            ready.0 = None;
            *visibility = Visibility::Hidden;
            commands.entity(entity).despawn_children();
            *state = default();
        }
        return;
    };
    let r = &data.r;
    let book = &r.goods;
    let closed = book.year_by((tl.t.floor() as usize).min(r.ny.saturating_sub(1))).map(|(k, _)| k);
    let Some(group) = (match set {
        Set::Group(gr) => book.key.groups.get(gr).map(|_| gr),
        Set::Good(g) => book.key.group_of.get(g).copied(),
    }) else {
        return;
    };
    let changed = closed.is_some_and(|k| state.receive(r, set, k, live.as_deref(), game.as_ref().map_or(0, |g| g.answered), &mut answers));
    if !changed && !head.is_changed() && state.drawn == *walk && (closed.is_some() || state.asked.is_none()) {
        return;
    }
    let position = (state.drawn.here == Some(set)).then(|| scroll.single().ok().cloned()).flatten().unwrap_or_default();
    if closed.is_none() {
        *state = default();
    }
    state.drawn = walk.clone();
    *visibility = Visibility::Inherited;
    let f = &font.0;
    let held = state.held.as_ref().filter(|(s, _, _)| *s == set);
    ready.0 = if closed.is_none() { Some((set, None)) } else { held.map(|(_, k, _)| (set, Some(*k))) };
    commands.entity(entity).despawn_children().with_children(|p| {
        let name = title(book, set);
        let section = &book.key.sections[book.key.groups[group].section].label;
        let year = held.map(|(_, k, _)| format!("  ·  {}", r.y0 + *k as i32)).unwrap_or_default();
        let kind = if book.made_up {
            "Made-up goods"
        } else if matches!(set, Set::Group(_)) {
            "Goods group"
        } else {
            "Good"
        };
        // the panel's trail (trail.rs): the rail's page, what was clicked, and the goods walked through
        p.spawn(crate::trail::row()).with_children(|t| {
            crate::trail::step(t, f, &head.page, crate::trail::Crumb::Page);
            if let Some(thing) = &head.thing {
                crate::trail::step(t, f, thing, crate::trail::Crumb::Thing);
            }
            for (i, &s) in walk.trail.iter().enumerate() {
                crate::trail::step(t, f, title(book, s), crate::trail::Crumb::Good(i));
            }
        });
        p.spawn(line()).with_children(|h| {
            h.spawn(text(f, name, 23.0, INK));
            h.spawn(Node { flex_grow: 1.0, ..default() });
            h.spawn(text(f, &format!("{kind}  ·  {section}{year}"), 13.0, MUTED));
            ui::small_button(h, f, "Close", Action::Close);
        });
        match held {
            Some((_, k, Ok(card))) => {
                let prices = goods_list::prices(book, r);
                let cx = goods_list::Ctx { f, icons: icons.as_deref(), r, book, k: *k, by_month: None, prices: &prices, accent: ui::accent(live.is_some()) };
                ui::scroll_list(p, entity, Node::default(), Node { padding: UiRect::right(Val::Px(ui::THUMB_ROOM)), row_gap: Val::Px(3.0), ..default() }, Rows, |rows| {
                    let list = rows.target_entity();
                    rows.commands().entity(list).insert(position);
                    body(rows, &cx, card, walk, &mut images);
                });
            }
            Some((_, _, Err(reason))) => {
                p.spawn(text(f, reason, 14.0, MUTED));
            }
            None => {
                let waiting = if closed.is_some() { "Reading the books…" } else { "No books have closed yet." };
                p.spawn(text(f, waiting, 14.0, MUTED));
            }
        }
    });
}

// ---------------------------------------------------------------- page

pub(crate) const WIDTH: f32 = 604.0;
pub(crate) const SIZE: f32 = 13.5;
pub(crate) const SIDE_GAP: f32 = 22.0;
const GAP: f32 = goods_list::GAP;
/// The width of the head's labels (the longest is Running cost).
const LABEL_W: f32 = 84.0;

fn line() -> Node {
    Node { flex_shrink: 0.0, column_gap: Val::Px(GAP), align_items: AlignItems::Center, ..default() }
}

fn column() -> Node {
    Node { flex_direction: FlexDirection::Column, flex_basis: Val::Px(0.0), flex_grow: 1.0, min_width: Val::Px(0.0), row_gap: Val::Px(2.0), ..default() }
}

fn rule() -> impl Bundle {
    (Node { border: UiRect::top(Val::Px(1.0)), padding: UiRect::top(Val::Px(3.0)), margin: UiRect::top(Val::Px(2.0)), ..line() }, BorderColor::all(RULE))
}

fn fill(p: &mut ChildSpawnerCommands) {
    p.spawn(Node { flex_grow: 1.0, ..default() });
}

fn signed(v: f64) -> String {
    if v >= 0.5 { format!("+{}", money_short(v)) } else { money_short(v) }
}

/// A headline cannot rely on the table's blank cells. Distinguish no
/// orders, full supply, and shortages smaller than one decimal place.
fn unmet_head(f: &gg::Figures) -> String {
    if f.demand <= 0.0 {
        "—".into()
    } else if f.unmet <= 0.0 {
        "0%".into()
    } else if f.unmet_share() < 0.001 {
        "<0.1%".into()
    } else {
        goods_list::unmet_words(f.unmet_share())
    }
}

fn body(p: &mut ChildSpawnerCommands, cx: &goods_list::Ctx, c: &Card, walk: &Walk, images: &mut Assets<Image>) {
    let set = walk.here.unwrap();
    let f = cx.f;
    let group = match set {
        Set::Group(gr) => gr,
        Set::Good(g) => cx.book.key.group_of[g],
    };
    let chain = match set {
        Set::Group(gr) => &cx.prices.ix.groups[gr],
        Set::Good(g) => &cx.prices.ix.goods[g],
    };
    let y = cx.book.years[cx.k].as_ref();
    let spot = match set {
        Set::Group(gr) => crate::spark::Line::Group(gr),
        Set::Good(g) => crate::spark::Line::Good(g),
    };
    let tips = goods_list::tips_of(cx, title(cx.book, set), Some(spot), Some(chain), &c.goods, Some((&c.head, &c.unmet_towns)), y, cx.k);
    let from = cx.k.saturating_sub(10).max(chain.begins().unwrap_or(cx.k));
    let years = cx.k.saturating_sub(from);
    let at = |k: usize| chain.constant(k, |g| cx.prices.out[g].get(k).copied().unwrap_or(f64::NAN));
    let (a, b) = (at(from), at(cx.k));
    let growth = (years > 0 && a > 0.0 && b.is_finite()).then(|| b / a - 1.0);
    let worst = c.goods.iter().zip(&c.rows).filter(|(_, f)| f.unmet > 0.0).max_by(|a, b| a.1.unmet_share().total_cmp(&b.1.unmet_share()));
    let colour = goods_list::group_colour(&cx.book.key, group);
    p.spawn((Node { column_gap: Val::Px(12.0), ..line() }, BackgroundColor(PAPER_2))).with_children(|h| {
        h.spawn(Node { width: Val::Px(4.0), align_self: AlignSelf::Stretch, ..default() }).insert(BackgroundColor(colour));
        h.spawn(column()).with_children(|info| {
            // (a good's price and output are each town's too: their map marks send them to the map,
            // with the run's good, which a made-up good's list place is not)
            let good = match set {
                Set::Good(g) => Some(g),
                Set::Group(_) => None,
            };
            let real = good.and_then(|g| cx.book.real.get(g).copied().flatten());
            let item = |p: &mut ChildSpawnerCommands, name: &str, value: &str, change: Option<f64>, more: &str, tip: Option<TipBody>, sends: Option<crate::overlay::M>| {
                let mut e = p.spawn((line(), Interaction::default()));
                if let Some(tip) = tip {
                    e.insert(Tip::new(name, tip));
                }
                let sends = sends.zip(real);
                if sends.is_some() {
                    e.insert(crate::overlay::MarkRow);
                }
                e.with_children(|r| {
                    r.spawn((text(f, name, 14.0, MUTED), Node { width: Val::Px(LABEL_W), ..default() }));
                    if !value.is_empty() {
                        r.spawn(text(f, value, 15.0, INK));
                    }
                    if let Some((up, amount)) = change.and_then(goods_list::change) {
                        if up.is_some() {
                            goods_list::mark(r, cx, up, 11.0, INK);
                        }
                        r.spawn(text(f, &format!("{amount} in {years} yr"), 13.0, INK));
                    }
                    if !more.is_empty() {
                        r.spawn(text(f, more, 12.5, MUTED));
                    }
                    if let Some((m, g)) = sends {
                        crate::overlay::map_mark(r, f, crate::overlay::Sends::Measure(m, Some(g)));
                    }
                });
            };
            let price = goods_list::price_change(cx, chain);
            let amount = match set {
                Set::Good(g) if chain.begins().is_some_and(|k| k <= cx.k) => cx.prices.price[g].get(cx.k).filter(|v| v.is_finite()).map(|v| crate::overlay::coin(*v as f32)),
                _ => None,
            };
            item(info, "Price", amount.as_deref().unwrap_or(if price.is_some() { "" } else { "–" }), price, "", tips.0, Some(crate::overlay::M::PRICE));
            // what running costs the firms that make it now, a unit: no rent or equipment, which the
            // Cost floor counts, so the floor of a good heavy in plant can be the higher (the present year's card alone has it)
            if let Some(u) = &c.unit_cost {
                let name = |t: usize| cx.r.header.towns.get(t).map_or("a town", |x| x.name.as_str());
                let rows = u.towns.iter().take(8).map(|&(t, cost, _)| row(name(t), crate::overlay::coin(cost as f32))).collect();
                let v = crate::overlay::coin(u.mean as f32);
                item(info, "Running cost", &v, None, "", Some(TipBody::term(words::glossary(), "running_cost", Some(v.clone()), rows)), None);
            }
            // the reckoning: what it cost to make or bring, the region's from each town's by what the
            // town made and brought in, and its four parts
            // (its four parts as a bar in the inks of the Value of output's bar: hours as wages,
            // ground as rent, waiting as profit, carriage as transport; the shares in the tooltip)
            if let Some(g) = good {
                if let Some((cost, parts, tip)) = cost_row(cx, g) {
                    info.spawn((line(), Interaction::default(), Tip::new("Cost floor", tip), crate::overlay::MarkRow)).with_children(|r| {
                        r.spawn((text(f, "Cost floor", 14.0, MUTED), Node { width: Val::Px(LABEL_W), ..default() }));
                        r.spawn(text(f, &crate::overlay::coin(cost), 15.0, INK));
                        r.spawn(Node { width: Val::Px(84.0), height: Val::Px(9.0), margin: UiRect::left(Val::Px(6.0)), border_radius: BorderRadius::all(Val::Px(4.5)), overflow: Overflow::clip(), ..default() }).with_children(|bar| {
                            for (s, [red, green, blue]) in parts.into_iter().zip(COST_INKS) {
                                if s > 0.0 {
                                    bar.spawn((Node { width: Val::Percent(100.0 * s), ..default() }, BackgroundColor(Color::srgb_u8(red, green, blue))));
                                }
                            }
                        });
                        crate::overlay::map_mark(r, f, crate::overlay::Sends::Measure(crate::overlay::M::COST, real));
                    });
                }
            }
            item(info, "Output", &money_short(c.head.output), growth, if growth.is_some() { "at constant prices" } else { "" }, tips.1, Some(crate::overlay::M::MADE));
            let detail = worst.filter(|_| c.goods.len() > 1).map_or(String::new(), |(&g, row)| format!("{}  {}", cx.book.labels[g], unmet_head(row)));
            item(info, "Unmet", &unmet_head(&c.head), None, &detail, tips.2, None);
        });
        let series: Vec<f32> = (0..=cx.k)
            .map(|k| {
                let price = |g: usize| cx.prices.price[g].get(k).copied().unwrap_or(f64::NAN);
                match set {
                    // As in the list, a quote before the first sale is
                    // not part of the good's price history.
                    Set::Good(g) if chain.begins().is_some_and(|first| k >= first) => price(g) as f32,
                    Set::Good(_) => f32::NAN,
                    Set::Group(_) => (100.0 * chain.at(k, price)) as f32,
                }
            })
            .collect();
        if series.iter().any(|x| x.is_finite()) {
            let figure = |x: f32| match set {
                Set::Good(_) => crate::overlay::coin(x),
                Set::Group(_) => format!("{x:.1}"),
            };
            h.spawn(Node { flex_direction: FlexDirection::Column, padding: UiRect::all(Val::Px(4.0)), ..default() }).with_children(|plot| {
                let chart =
                    crate::chart::Chart { width: 215.0, height: 45.0, line: &series, second: None, accent: [121, 71, 29], mark: cx.k, years: series.len(), first_year: cx.r.y0, months: false };
                crate::chart::spawn(plot, f, images, &chart, &figure, &figure);
            });
        }
    });
    if let Set::Good(g) = set {
        p.spawn(line()).with_children(|r| {
            r.spawn(text(f, "Goods group", SIZE, MUTED));
            tips::spawn_pieces(r, f, &goods_list::group_link(cx.book, group), SIZE, INK, None, default());
        });
        // a good the region's ground can never give: the ground it waits on (can_make.rs), which
        // is why its works stand idle
        if let Some(lacks) = cx.book.real.get(g).copied().flatten().and_then(|real| cx.r.holds.wanting.get(real)).and_then(|w| w.as_deref()) {
            let says = format!("This region's ground holds no {lacks}, and nothing comes from outside. This good can never be made here. A works that needs it stands idle.");
            let tip = TipBody { term: "Never made".into(), says: crate::words::plain(says), small: true, ..default() };
            p.spawn((line(), Interaction::default(), Tip::new("Never made", tip))).with_children(|r| {
                r.spawn((text(f, "Never made", SIZE, MUTED), Node { width: Val::Px(84.0), flex_shrink: 0.0, ..default() }));
                r.spawn(text(f, &format!("no {lacks} in this region"), SIZE, INK));
            });
        }
        chain_links(p, cx, g);
    } else if let Some(y) = y {
        p.spawn(line()).with_children(|r| {
            r.spawn(text(f, "Goods", 15.5, INK));
            fill(r);
            for (name, w) in [("Price", goods_list::PRICE_W), ("Output", goods_list::OUTPUT_W), ("Unmet", goods_list::UNMET_W)] {
                r.spawn(Node { width: Val::Px(w), justify_content: JustifyContent::FlexEnd, ..default() }).with_children(|head| {
                    head.spawn(text(f, name, 12.5, MUTED));
                });
            }
        });
        for &g in &c.goods {
            let label = &cx.book.labels[g];
            let fig = Some((&y.goods[g], &y.good_towns[g]));
            let chain = Some(&cx.prices.ix.goods[g]);
            let tips = goods_list::tips_of(cx, label, Some(crate::spark::Line::Good(g)), chain, &[g], fig, Some(y), cx.k);
            p.spawn((line(), Interaction::default(), Action::Open(Set::Good(g)))).with_children(|r| {
                r.spawn((text(f, label, SIZE, THING_BROWN), Underline));
                fill(r);
                goods_list::figures(r, cx, label, chain, fig, tips, INK);
            });
        }
    }
    p.spawn((Node { column_gap: Val::Px(SIDE_GAP), align_items: AlignItems::Start, margin: UiRect::top(Val::Px(2.0)), flex_shrink: 0.0, ..default() },)).with_children(|both| {
        let columns = columns(c);
        for (side, col) in columns.iter().enumerate() {
            both.spawn(column()).with_children(|p| {
                let (name, key, total) = if side == 0 { ("Inputs", "inputs", c.input_cost()) } else { ("Buyers", "buyers", c.bought()) };
                let mut head = TipBody::term(words::glossary(), key, Some(money(total)), vec![]);
                if side == 1 && (c.store > 0.5 || c.spoiled > 0.01 * c.output) {
                    head.rows.push(row("Into store, outside total", money(c.store.max(0.0))));
                    head.rows.push(row("Spoiled, outside total", money(c.spoiled)));
                }
                p.spawn((rule(), Interaction::default(), Tip::new(name, head))).with_children(|r| {
                    r.spawn(text(f, name, 15.5, INK));
                    fill(r);
                    r.spawn(text(f, &money_short(total), 15.5, INK));
                });
                let (seen, hidden) = fold(col, walk.more[side]);
                for &(who, v) in seen {
                    transaction(p, cx, c, set, group, who, v);
                }
                if col.len() > SHOWN {
                    let caption = if hidden.is_empty() { "Show fewer".to_string() } else { format!("and {} more", hidden.len()) };
                    p.spawn((line(), Interaction::default(), Action::Fold(side))).with_children(|r| {
                        r.spawn((text(f, &caption, SIZE, THING_BROWN), Underline));
                        if !hidden.is_empty() {
                            fill(r);
                            r.spawn(text(f, &money_short(hidden.iter().map(|x| x.1).sum()), SIZE, MUTED));
                        }
                    });
                }
                if side == 0 && c.store < -0.5 {
                    transaction(p, cx, c, set, group, Who::Stock, -c.store);
                }
                if side == 1 {
                    between(p, f, c, match set {
                        Set::Good(g) => cx.book.real.get(g).copied().flatten(),
                        Set::Group(_) => None,
                    });
                }
            });
        }
    });
    breakdown(p, f, c);
    sources(p, cx, c);
}

/// The chain through a good's card (Stella, 20 December 2026: walk it from card to card): the
/// goods its methods are made from and the goods it goes into, by the run's methods whether or
/// not anyone made them that year, each a link to its own card; the goods not yet known in the
/// run are left out, and those not made that year are grey.
fn chain_links(p: &mut ChildSpawnerCommands, cx: &goods_list::Ctx, g: usize) {
    let f = cx.f;
    let (from, into) = goods_list::chain_of(cx.book, cx.r, g);
    let listed = goods_list::listed(cx.book, cx.r, cx.k * 12 + 11);
    let y = cx.book.years.get(cx.k).and_then(|y| y.as_ref());
    for (name, goods) in [("Made from", from), ("Goes into", into)] {
        let goods: Vec<usize> = goods.into_iter().filter(|&x| listed.get(x).is_some_and(|l| *l != goods_list::Listed::No)).collect();
        p.spawn(Node { align_items: AlignItems::Start, ..line() }).with_children(|r| {
            r.spawn((text(f, name, SIZE, MUTED), Node { width: Val::Px(84.0), flex_shrink: 0.0, ..default() }));
            r.spawn(Node { flex_direction: FlexDirection::Row, flex_wrap: FlexWrap::Wrap, column_gap: Val::Px(10.0), row_gap: Val::Px(1.0), ..column() }).with_children(|items| {
                if goods.is_empty() {
                    let none = if name == "Made from" { "the land: no firm makes it" } else { "nothing the run makes" };
                    items.spawn(text(f, none, SIZE, MUTED));
                }
                for x in goods {
                    let made = listed[x] == goods_list::Listed::Yes && y.is_none_or(|y| y.goods.get(x).is_none_or(|fg| fg.output > 0.0));
                    items.spawn((Node { flex_shrink: 0.0, ..default() }, Interaction::default(), Action::Open(Set::Good(x)))).with_children(|t| {
                        t.spawn((text(f, &cx.book.labels[x], SIZE, if made { THING_BROWN } else { MUTED }), Underline, TextLayout::default().with_no_wrap()));
                    });
                }
            });
        });
    }
}

/// What good `g` cost to make or bring in the card's year, for the region: each town's cost
/// (the core's reckoning), weighted by what the town made and brought in of it (alike where none
/// did); its four parts as shares of it; and a tooltip with each town's, the largest first.
/// The inks of a cost's four parts (`overlay::measure::PARTS`), the Value of output's for
/// wages, rent, profit and transport.
const COST_INKS: [[u8; 3]; 4] = [[92, 146, 115], [140, 111, 158], [204, 148, 66], [162, 119, 87]];

fn cost_row(cx: &goods_list::Ctx, g: usize) -> Option<(f32, [f32; 4], TipBody)> {
    let (r, k) = (cx.r, cx.k);
    let (h, ng) = (&r.holds, r.header.goods.len());
    let towns: Vec<(usize, f32, [f32; 4], i32)> = (0..h.made_towns)
        .filter_map(|t| {
            let (parts, from) = h.reckoned_parts(k, t, g, ng)?;
            Some((t, h.reckoned(k, t, g, ng)?, parts, from))
        })
        .collect();
    if towns.is_empty() {
        return None;
    }
    let mut w: Vec<f32> = towns.iter().map(|x| (h.made(k, x.0, g, ng).unwrap_or(0.0) + h.sent(k, x.0, g, ng).map_or(0.0, |s| s.1)).max(0.0)).collect();
    if !(w.iter().sum::<f32>() > 0.0) {
        w.fill(1.0);
    }
    let sw: f32 = w.iter().sum();
    let worth: f32 = towns.iter().zip(&w).map(|(x, w)| w * x.1).sum();
    let cost = worth / sw;
    let parts = [0, 1, 2, 3].map(|j| towns.iter().zip(&w).map(|(x, w)| w * x.1 * x.2[j]).sum::<f32>() / worth);
    let mut rows: Vec<_> = crate::overlay::measure::PARTS.iter().zip(parts).map(|(n, s)| row(format!("Of it, {n}"), format!("{:.0}%", 100.0 * s))).collect();
    let mut order: Vec<usize> = (0..towns.len()).collect();
    order.sort_by(|&a, &b| w[b].total_cmp(&w[a]).then(a.cmp(&b)));
    for &i in order.iter().take(8) {
        let (t, c, _, from) = towns[i];
        let name = r.header.towns.get(t).map_or("a town", |x| x.name.as_str());
        rows.push(row(name, format!("{}, {}", crate::overlay::coin(c), crate::overlay::measure::cost_from(r, from))));
    }
    Some((cost, parts, TipBody::term(words::glossary(), "cost_to_make", Some(crate::overlay::coin(cost)), rows)))
}

const SHOWN: usize = 6;
#[derive(Clone, Copy, PartialEq, Debug)]
enum Who {
    Input(Source),
    Buyer(Buyer),
    Stock,
    Spoiled,
}

type Entries = Vec<(Who, f64)>;

fn columns(c: &Card) -> [Entries; 2] {
    let inputs = c.inputs.iter().filter(|x| x.1.abs() >= 0.5).map(|&(s, v)| (Who::Input(s), v)).collect();
    let mut buyers: Entries = c.buyers.iter().filter(|x| x.1.abs() >= 0.5).map(|&(b, v)| (Who::Buyer(b), v)).collect();
    if c.store >= 0.5 {
        buyers.push((Who::Stock, c.store));
    }
    if c.spoiled > 0.01 * c.output {
        buyers.push((Who::Spoiled, c.spoiled));
    }
    buyers.sort_by(|x, y| y.1.total_cmp(&x.1));
    [inputs, buyers]
}

fn fold<T>(rows: &[T], more: bool) -> (&[T], &[T]) {
    rows.split_at(if more { rows.len() } else { SHOWN.min(rows.len()) })
}

fn transaction(p: &mut ChildSpawnerCommands, cx: &goods_list::Ctx, c: &Card, set: Set, group: usize, who: Who, value: f64) {
    let gl = words::glossary();
    let f = cx.f;
    let (label, tip, next) = match who {
        // a good's inputs by the goods of the group it is made from, where its methods name them
        // (21 December 2026: cloth's card gave its input as "Wool and cloth", beside "Made from Wool")
        Who::Input(Source::Group(gr)) if made_from_in(cx, set, gr).is_some() => {
            let goods = made_from_in(cx, set, gr).unwrap_or_default();
            let labels: Vec<&str> = goods.iter().map(|&x| cx.book.labels[x].as_str()).collect();
            let label = match labels.split_last() {
                Some((last, rest)) if !rest.is_empty() => format!("{} and {last}", rest.join(", ")),
                _ => labels.concat(),
            };
            let tip = if gr == group { Some(TipBody::term(gl, "own_use", Some(money_short(value)), vec![])) } else { crate::firm_card::group_tip(cx.r, gr) };
            let next = if goods.len() == 1 { Set::Good(goods[0]) } else { Set::Group(gr) };
            (label, tip, Some(next))
        }
        Who::Buyer(Buyer::Works(gr)) | Who::Input(Source::Group(gr)) => {
            let tip = if gr == group { Some(TipBody::term(gl, "own_use", Some(money_short(value)), vec![])) } else { crate::firm_card::group_tip(cx.r, gr) };
            (cx.book.key.groups[gr].label.clone(), tip, Some(Set::Group(gr)))
        }
        Who::Buyer(Buyer::Households) => {
            let rows = ["Households", "Landlords"].iter().zip(c.households).map(|(&name, v)| row(name, money(v))).collect();
            ("Households".into(), Some(TipBody { term: "Households".into(), value: Some(money(value)), rows, small: true, ..default() }), None)
        }
        Who::Buyer(Buyer::Land) => ("Farms and pits".into(), None, None),
        Who::Buyer(Buyer::Building) => ("Equipment".into(), Some(TipBody::term(gl, "equipment", None, vec![])), None),
        Who::Buyer(Buyer::Projects) => ("Railways and canals".into(), None, None),
        Who::Input(Source::Land(s)) => {
            let source = &cx.r.holds.sectors[s].label;
            let name = format!("{source} machines");
            let tip = TipBody { term: name.clone(), says: words::plain("The books give the cost of the machines together. They do not split it by good."), ..default() };
            (name, Some(tip), None)
        }
        Who::Stock => {
            let name = if c.store < 0.0 { "From store" } else { "Into store" };
            (name.into(), Some(TipBody { term: name.into(), says: words::plain("The change in stocks at each town's price, added over the towns."), ..default() }), None)
        }
        Who::Spoiled => ("Spoiled".into(), None, None),
    };
    if matches!(who, Who::Stock) && c.store < 0.0 {
        p.spawn((Node { height: Val::Px(1.0), margin: UiRect::vertical(Val::Px(2.0)), ..default() }, BackgroundColor(RULE)));
    }
    let mut e = p.spawn((line(), Interaction::default()));
    if let Some(tip) = tip {
        e.insert(Tip::new(&label, tip));
    }
    if let Some(s) = next {
        e.insert(Action::Open(s));
    }
    e.with_children(|r| {
        if next.is_some() {
            r.spawn((text(f, &label, SIZE, THING_BROWN), Underline));
        } else {
            r.spawn(text(f, &label, SIZE, INK));
        }
        fill(r);
        r.spawn((text(f, &money_short(value), SIZE, INK), TextLayout::default().with_no_wrap()));
    });
}

/// The goods of group `gr` a good's methods are made from (`goods_list::chain_of`), on a good's
/// card; None on a group's card, or where its methods name none of the group's.
fn made_from_in(cx: &goods_list::Ctx, set: Set, gr: usize) -> Option<Vec<usize>> {
    let Set::Good(g) = set else { return None };
    let goods: Vec<usize> = goods_list::chain_of(cx.book, cx.r, g).0.into_iter().filter(|&x| cx.book.key.group_of.get(x) == Some(&gr)).collect();
    (!goods.is_empty()).then_some(goods)
}

fn signed_full(v: f64) -> String {
    if v >= 0.005 { format!("+{}", money(v)) } else { money(v) }
}

/// Between towns: the trade's gain; for a good, its map mark sends the good's flows to the map.
fn between(p: &mut ChildSpawnerCommands, f: &Handle<Font>, c: &Card, good: Option<usize>) {
    let b = &c.between;
    let mut parts = vec![row("Sent", money(b.sent)), row("Received", money(b.received)), row("Transport", money(b.transport)), row("Merchants' margin", signed_full(b.margin()))];
    if !b.below.is_empty() {
        parts.push(row("Flows below cost at yearly prices", b.below.len().to_string()));
    }
    let mut tip = TipBody::term(words::glossary(), "trade_between_towns", Some(signed_full(b.gain())), parts);
    tip.says.extend(words::plain(" These figures use each town's average price for the year."));
    let mut e = p.spawn((rule(), Interaction::default(), Tip::new("Between towns", tip)));
    if good.is_some() {
        e.insert(crate::overlay::MarkRow);
    }
    e.with_children(|r| {
        r.spawn(text(f, "Between towns", 14.0, INK));
        if let Some(g) = good {
            crate::overlay::map_mark(r, f, crate::overlay::Sends::Measure(crate::overlay::M::TRADE, Some(g)));
        }
        fill(r);
        r.spawn(text(f, &signed(b.gain()), 14.0, INK));
    });
    let balance = TipBody {
        term: "Remainder".into(),
        says: words::plain("The difference left after counting purchases, trade, changes in stock and spoilage at the year's prices."),
        rows: vec![
            row("Output", money(c.output)),
            row("From store", money((-c.store).max(0.0))),
            row("Between towns", signed_full(b.gain())),
            row("Buyers", money(c.bought())),
            row("Into store", money(c.store.max(0.0))),
            row("Spoiled", money(c.spoiled)),
            row("Remainder", signed_full(c.remainder)),
        ],
        ..default()
    };
    p.spawn((line(), Interaction::default(), Tip::new("Remainder", balance))).with_children(|r| {
        r.spawn(text(f, "Remainder", 12.5, MUTED));
        fill(r);
        r.spawn(text(f, &signed(c.remainder), 12.5, MUTED));
    });
}

/// Choose by size, then label in the same order as the colours on the bar.
fn legend(parts: &[(&str, f64, [u8; 3])]) -> Vec<usize> {
    let mut keys: Vec<usize> = (0..parts.len()).filter(|&i| parts[i].1.abs() >= 0.5).collect();
    keys.sort_by(|&a, &b| parts[b].1.abs().total_cmp(&parts[a].1.abs()));
    keys.truncate(4);
    keys.sort_unstable();
    keys
}

fn breakdown(p: &mut ChildSpawnerCommands, f: &Handle<Font>, c: &Card) {
    let a = c.parts;
    let parts = [
        ("Materials", a.materials, [109, 139, 151]),
        ("Fuel", a.fuel, [85, 100, 112]),
        ("Machines", a.land_inputs, [131, 146, 136]),
        ("Transport", a.transport, [162, 119, 87]),
        ("Wages", a.wages, [92, 146, 115]),
        ("Rent", a.rent, [140, 111, 158]),
        ("Profit", a.profit, [204, 148, 66]),
        ("Merchants' cut", a.merchants, [167, 88, 65]),
        ("Timber cleared", c.cleared, [130, 102, 79]),
    ];
    let rows = parts
        .iter()
        .filter(|(_, v, _)| v.abs() >= 0.5)
        .map(|&(label, value, _)| {
            let term = match label {
                "Merchants' cut" => "merchants_cut",
                "Fuel" => "heat",
                _ => "",
            };
            let term = if term.is_empty() { label.to_lowercase() } else { term.into() };
            let left = if words::glossary().get(&term).is_some() { vec![Piece::Link(Link::Term(term), label.into())] } else { words::plain(label) };
            (left, words::plain(money(value)))
        })
        .collect();
    let loss = a.profit < -0.5;
    let tip = TipBody {
        term: "Value of output".into(),
        value: Some(money(c.output)),
        rows,
        says: words::plain(if loss { "The bar shows costs before deducting the loss." } else { "What went to each part of the year's output, at the towns' prices." }),
        ..default()
    };
    p.spawn((rule(), Interaction::default(), Tip::new("Value of output", tip))).with_children(|r| {
        r.spawn(text(f, "Value of output", 15.5, INK));
        r.spawn(text(f, &money_short(c.output), 15.5, INK));
        let total: f64 = parts.iter().map(|x| x.1.max(0.0)).sum();
        r.spawn(Node { flex_grow: 1.0, height: Val::Px(11.0), margin: UiRect::left(Val::Px(8.0)), border_radius: BorderRadius::all(Val::Px(5.5)), overflow: Overflow::clip(), ..default() })
            .with_children(|bar| {
                for (_, value, [r, g, b]) in parts.into_iter().filter(|x| x.1 > 0.0) {
                    bar.spawn((Node { width: Val::Percent((100.0 * value / total) as f32), ..default() }, BackgroundColor(Color::srgb_u8(r, g, b))));
                }
            });
    });
    // The paint is a guide. Name the largest parts in ink as well.
    p.spawn(line()).with_children(|r| {
        for (i, key) in legend(&parts).into_iter().enumerate() {
            let (name, value, [red, green, blue]) = parts[key];
            if i != 0 {
                fill(r);
            }
            r.spawn((Node { width: Val::Px(8.0), height: Val::Px(8.0), border_radius: BorderRadius::all(Val::Px(2.0)), ..default() }, BackgroundColor(Color::srgb_u8(red, green, blue))));
            r.spawn(text(f, &format!("{name} {}", money_short(value)), 12.5, MUTED));
        }
    });
}

fn sources(p: &mut ChildSpawnerCommands, cx: &goods_list::Ctx, c: &Card) {
    let f = cx.f;
    let mut towns = Vec::new();
    let mut methods = Vec::new();
    // Wrap between towns or makers. A percentage belongs beside its name.
    let share = |link: Piece, v: f64| {
        let mut pieces = vec![link];
        if c.output > 0.0 {
            pieces.push(Piece::Text(format!(" {:.0}%", 100.0 * v / c.output)));
        }
        pieces
    };
    for &(t, value) in c.by_town.iter().take(5) {
        if let Some(town) = cx.r.header.towns.get(t) {
            towns.push(share(Piece::Link(Link::Town(t), town.name.clone()), value));
        }
    }
    if c.by_town.len() > 5 {
        towns.push(words::plain(format!("and {} more", c.by_town.len() - 5)));
    }
    for &(maker, value) in &c.makers {
        let item = match maker {
            Maker::Method(m) => Piece::Link(Link::Method(m), cx.r.header.methods[m].label.clone()),
            Maker::Land(s) => Piece::Text(cx.r.holds.sectors[s].label.replace(' ', "\u{a0}")),
        };
        methods.push(share(item, value));
    }
    if c.cleared > 0.0 {
        methods.push(share(Piece::Text("Timber cleared".into()), c.cleared));
    }
    for (name, pieces) in [("Output by town", towns), ("Methods", methods)] {
        if !pieces.is_empty() {
            p.spawn(rule()).with_children(|r| {
                r.spawn((text(f, name, 13.5, INK), Node { width: Val::Px(104.0), align_self: AlignSelf::Start, ..default() }));
                r.spawn(Node { flex_direction: FlexDirection::Row, flex_wrap: FlexWrap::Wrap, column_gap: Val::Px(12.0), ..column() }).with_children(|items| {
                    for one in &pieces {
                        tips::spawn_pieces(items, f, one, 13.0, INK, None, Node { flex_shrink: 0.0, ..default() });
                    }
                });
            });
        }
    }
    if let Some(possible) = c.possible.as_ref().filter(|m| !m.is_empty()) {
        p.spawn(Node { align_items: AlignItems::Start, ..line() }).with_children(|r| {
            let tip = TipBody { term: "Possible".into(), says: words::plain("At least one town knows this method, though no firm used it that year."), ..default() };
            r.spawn((text(f, "Possible", 13.0, MUTED), Node { width: Val::Px(104.0), ..default() }, Interaction::default(), Tip::new("Possible", tip)));
            let mut pieces = Vec::new();
            for &m in possible {
                if !pieces.is_empty() {
                    pieces.push(Piece::Text("  ·  ".into()));
                }
                pieces.push(Piece::Link(Link::Method(m), cx.r.header.methods[m].label.clone()));
            }
            tips::spawn_pieces(r, f, &pieces, 12.5, MUTED, None, column());
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_head_separates_full_supply_from_a_tiny_shortage_or_no_demand() {
        let f = |demand, unmet| unmet_head(&gg::Figures { demand, unmet, ..default() });
        assert_eq!(f(0.0, 0.0), "—");
        assert_eq!(f(1_000.0, 0.0), "0%");
        assert_eq!(f(1_000.0, 0.9), "<0.1%");
        assert_eq!(f(1_000.0, 1.0), "0.1%");
        assert_eq!(f(1_000.0, 35.0), "3.5%");
    }

    #[test]
    fn the_four_largest_labels_follow_the_bar_from_left_to_right() {
        let parts = [877.0, 0.0, 9.0, 969.0, 350.0, 147.0].map(|v| ("", v, [0; 3]));
        assert_eq!(legend(&parts), [0, 3, 4, 5]);
        assert_eq!(legend(&parts[..3]), [0, 2]);
    }

    #[test]
    fn six_rows_each_way_until_opened() {
        let c = Card { inputs: (0..30).map(|g| (Source::Group(g), 10.0)).collect(), buyers: (0..40).map(|g| (Buyer::Works(g), 10.0)).collect(), store: -125.0, ..default() };
        let [inputs, buyers] = columns(&c);
        for (rows, extra) in [(&inputs, 24), (&buyers, 34)] {
            let (seen, hidden) = fold(rows, false);
            assert_eq!(seen.len(), 6);
            assert_eq!(hidden.len(), extra);
            assert_eq!(fold(rows, true), (rows.as_slice(), &[][..]));
        }
        assert!(!buyers.iter().any(|(who, _)| *who == Who::Stock));
        let [_, bought] = columns(&Card { store: 125.0, ..c });
        assert_eq!(bought[0], (Who::Stock, 125.0));
    }

    #[test]
    fn the_trail_retraces_the_walk_and_keeps_only_four_steps() {
        let mut walk = Walk::default();
        for g in 0..7 {
            walk.open(Set::Group(g));
            walk.open(Set::Group(g));
        }
        assert_eq!(walk.trail, (2..6).map(Set::Group).collect::<Vec<_>>());
        for g in (2..6).rev() {
            walk.back();
            assert_eq!(walk.here, Some(Set::Group(g)));
        }
        assert!(walk.trail.is_empty());
    }
}
