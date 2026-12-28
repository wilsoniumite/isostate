//! Before the first day: what kind of beginning? Six choices, each already filled in: how large the region is, the
//! start, the year, how full of people the settled part is, the name of the game, and the rules,
//! which are folded away as "the game's own".

use super::{State, place};
use crate::act::Act;
use crate::inks;
use crate::parts::*;
use base::*;
use board::{Beginning, Start};
use game::Game;
use ui::{El, Place, TextLook};

pub(crate) struct Choices {
    pub start: Start,
    pub full: f64,
    /// The year in which it opens.
    pub year: i32,
    /// None: as the start has it. Settlers come to new land, and not to the others.
    pub settlers: Option<bool>,
    pub seed: u64,
    pub name: String,
    /// Changed before the first day.
    pub givens: Givens,
}

impl Default for Choices {
    fn default() -> Self {
        let b = Beginning::default();
        Choices { start: b.start, full: b.full, year: b.year, settlers: None, seed: b.seed, name: String::new(), givens: Givens::default() }
    }
}

impl Choices {
    pub fn settlers_come(&self) -> bool { self.settlers.unwrap_or(self.start == Start::NewLand) }
    pub fn beginning(&self) -> Beginning {
        let usual = Beginning::default();
        // What is laid out for a later year is a guess, and to live twenty years more unseen would make it
        // no truer. Whoever wants to see how it settles sees it.
        let years_before = if self.year > usual.year { 0 } else { usual.years_before };
        Beginning { start: self.start, old_land: None, full: self.full, settlers: self.settlers_come(), seed: self.seed, year: self.year, years_before }
    }
}

/// How fast things go on that nobody has seen yet: one of the rules, and the one that decides most
/// about the last decades. So it stands on the page itself.
const AFTER_TODAY: &str = "knowing::given::AFTER_TODAY";

/// From this year on a country opens well and comes apart within two years: known, and not mended yet
/// (`open/later-starts.md`). Whoever chooses one should know it before he waits for it. This line goes when
/// that is mended.
const DOES_NOT_HOLD_FROM: i32 = 1890;

const STARTS: [(Start, &str); 3] = [(Start::HalfSettled, "begin.half_settled"), (Start::Settled, "begin.settled"), (Start::NewLand, "begin.new_land")];

impl State {
    /// What the game will be called if nobody writes another name: its planet and the
    /// height of the sun over it.
    pub(crate) fn usual_name(&self) -> String {
        let planet = if self.globe.name.is_empty() { self.say(&Said::new("planet.unnamed").with(Arg::Name(self.globe.settings.seed.to_string()))) } else { self.globe.name.clone() };
        let lat = self.globe.region.as_ref().map_or(0.0, |r| r.middle.lat.abs());
        let belt = if lat < 15.0 { "begin.name.south" } else if lat < 40.0 { "begin.name.middle" } else { "begin.name.north" };
        self.say(&Said::new(belt).with(Arg::Name(planet)))
    }

    pub(crate) fn start_game(&mut self) {
        let (Some(planet), Some(region), Some(facts)) = (self.globe.planet.clone(), self.globe.region.clone(), self.facts().cloned()) else { return };
        let name = if self.begin.name.trim().is_empty() { self.usual_name() } else { self.begin.name.trim().to_string() };
        let mut game = Game::new(name, planet, region, facts, self.begin.beginning());
        game.givens = self.begin.givens.clone();
        self.begin_game(game, None);
    }
}

pub(crate) fn places(st: &State) -> Vec<Place<Act>> {
    let b = &st.begin;
    let k = st.settings.text.clamp(1.0, 2.0);
    let starts = STARTS
        .iter()
        .map(|(start, word)| {
            column(2.0, vec![
                toggle(st.w(word), b.start == *start, Act::BeginSetting("start".to_string(), f64::from(*start as u8)), Some(tip(*word))),
                small(st.w(&format!("{word}.short"))),
            ])
        })
        .collect();
    let after = game::all_givens().into_iter().find(|g| g.key == AFTER_TODAY).map_or(1.0, |g| b.givens.get(g));
    let [wide_km, tall_km] = st.globe.region_km().unwrap_or([0.0, 0.0]);
    let mut kids = vec![
        pair(term(st.w("region"), TextLook::Body, tip("region")), small(st.say(&Said::new("region.size").with(Arg::Number(wide_km, Unit::Kilometres)).with(Arg::Number(tall_km, Unit::Kilometres))))),
        super::sizes::beside_each_other(st),
        // One that was drawn has no name among the three.
        if st.globe.sized().is_none() { super::sizes::of_the_region(st) } else { El::Nothing },
        El::Rule,
        row(12.0, starts),
        El::Rule,
        pair(term(st.w("begin.year"), TextLook::Body, tip("begin.year")), body(b.year.to_string())),
        El::Slider {
            id: id("begin.year"),
            lo: f64::from(calendar::FIRST_YEAR),
            hi: f64::from(Beginning::LAST_YEAR),
            at: f64::from(b.year),
            ticks: (0..=5).map(|n| (f64::from(calendar::FIRST_YEAR + 50 * n), inks::gold())).collect(),
            act: |to| Act::BeginSetting("year".to_string(), to),
        },
        small(st.w(if b.year > calendar::FIRST_YEAR { "begin.year.guess" } else { "begin.year.first" })),
        if b.year >= DOES_NOT_HOLD_FROM { small(st.w("begin.year.late")) } else { El::Nothing },
        pair(term(st.w("begin.full"), TextLook::Body, tip("begin.full").number(b.full, Unit::Ratio)), body(st.words.number(b.full, Unit::Share))),
        // England in 1750 stands at 1, and the mark shows it.
        El::Slider { id: id("begin.full"), lo: 0.2, hi: 2.0, at: b.full, ticks: vec![(1.0, inks::gold())], act: |to| Act::BeginSetting("full".to_string(), to) },
        row(8.0, vec![
            fill(term(st.w("begin.settlers"), TextLook::Body, tip("begin.settlers"))),
            toggle(st.w(if b.settlers_come() { "yes" } else { "no" }), b.settlers_come(), Act::BeginSetting("settlers".to_string(), f64::from(u8::from(!b.settlers_come()))), None),
        ]),
        pair(
            term(st.w("begin.after_today"), TextLook::Body, tip("begin.after_today").number(after, Unit::Ratio)),
            body(if after <= 0.0 { st.w("begin.after_today.none") } else if after == 1.0 { st.w("begin.after_today.usual") } else { st.say(&Said::new("begin.after_today.times").with(Arg::Number(after, Unit::Ratio))) }),
        ),
        // In quarters, up to three times as fast; the mark shows the guess of the facts.
        El::Slider { id: id("begin.after_today"), lo: 0.0, hi: 3.0, at: after, ticks: vec![(1.0, inks::gold())], act: |to| Act::BeginSetting(AFTER_TODAY.to_string(), (to * 4.0).round() / 4.0) },
        El::Rule,
        row(8.0, vec![term(st.w("begin.name"), TextLook::Body, tip("begin.name")), fill(El::Input { id: id("begin.name"), text: b.name.clone(), hint: st.usual_name(), act: Act::Name })]),
        row(8.0, vec![
            fill(term(st.w("begin.seed"), TextLook::Body, tip("begin.seed"))),
            wide(120.0, El::Input { id: id("begin.seed"), text: st.typed.get("begin.seed").cloned().unwrap_or_else(|| b.seed.to_string()), hint: String::new(), act: |t| Act::Typed("begin.seed".to_string(), t) }),
        ]),
    ];
    let changed = b.givens.changed().count();
    let own = if changed == 0 { st.w("begin.rules.own") } else { st.say(&Said::new("begin.rules.changed").with(Arg::Number(changed as f64, Unit::Count))) };
    kids.push(fold("begin.rules", row(8.0, vec![term(st.w("begin.rules"), TextLook::Body, tip("begin.rules")), small(own)]), false, high(180.0, scroll("begin.rules.list", super::rules::before(st)))));
    // The way back and the way on stay in sight, however far the rules are opened.
    let el = column(10.0, vec![
        row(8.0, vec![button(st.w("back"), Act::ToPlanets), fill(title(st.w("begin.title")))]),
        fill(scroll("begin", column(10.0, kids))),
        // Another size is looked for, and nobody begins on the one before.
        row(8.0, vec![spring(), if st.globe.reckoning() { off(st.w("begin.go"), tip("begin.go").says(Said::new("region.looking"))) } else { toggle(st.w("begin.go"), true, Act::Start, Some(tip("begin.go"))) }]),
    ]);
    vec![place(st.middle(560.0 * k, 740.0 * k), panel(el))]
}
