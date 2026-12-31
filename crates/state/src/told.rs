//! What the News says of public money: whether a tax was raised, a loan taken or something cut, and why (design page 12,
//! "One more purse").
//!
//! A rate moves a little every month, and nobody writes about that. It is told when it has gone a good way from where
//! it stood when it was last told, and then with that part of what it has to pay for which has grown most since. So the
//! reason is not guessed: it is the largest difference between two lists of the same sums.

use base::*;
use board::{Happening, Look, Thing, Tray, What};
use serde::{Deserialize, Serialize};

/// What a public purse has to find in a year, part by part. The words stand under `state.because.`.
pub(crate) const PARTS: [&str; 9] = ["pensions", "relief", "care", "grants", "house", "mending", "debts", "chest", "comes_in"];
pub(crate) type Parts = [f64; PARTS.len()];

/// How the taxes or the rate stood when they were last told of, and what they were for.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Told {
    at: f64,
    on: Option<Day>,
    parts: Parts,
    /// When it was last told that something is given back.
    back_on: Option<Day>,
    /// Pounds borrowed since that was last told of, and the day of it.
    owes: f64,
    /// And of these, what towns had asked it for.
    owes_for_towns: f64,
    owed_on: Option<Day>,
}

impl Told {
    /// A new height that nobody needs to be told of: that of the first day.
    pub fn first(at: f64, day: Day, parts: Parts) -> Told { Told { at, on: Some(day), parts, ..Told::default() } }

    /// Tells that a tax or a rate has risen or fallen, if it has gone far enough. `town` is None for the government; `brings` is what it brings
    /// in a year now.
    pub fn moved(&mut self, look: &Look, tray: &mut Tray, town: Option<TownId>, at: f64, brings: f64, parts: Parts) {
        /// It has to be higher by a half, or lower by a third, and to bring in something at all.
        const FAR: f64 = 1.5;
        const LEAST: f64 = 10.0;
        let Some(on) = self.on else { *self = Told { at, on: Some(look.day), parts, ..*self }; return };
        if look.day.years_since(on) < 0.5 || brings.max(self.parts.iter().sum::<f64>()) < LEAST { return; }
        let (up, down) = (at > self.at * FAR && at > 1e-6, at * FAR < self.at);
        if !up && !down { return; }
        let grown = |n: usize| if up { parts[n] - self.parts[n] } else { self.parts[n] - parts[n] };
        let why = (0..PARTS.len()).max_by(|a, b| grown(*a).total_cmp(&grown(*b)).then(b.cmp(a))).filter(|n| grown(*n) > 0.0);
        let word = match (town.is_some(), up) { (true, true) => "state.rate.up", (true, false) => "state.rate.down", (false, true) => "state.taxes.up", (false, false) => "state.taxes.down" };
        let mut said = Said::new(word).with(Arg::Number(if self.at > 1e-9 { at / self.at } else { 2.0 }, Unit::Ratio)).with(Arg::Coin(Coin::from_f64(brings)));
        if let Some(t) = town { said = said.with(Arg::Town(t)); }
        tray.tell(Happening {
            day: look.day,
            what: What::LawChanged,
            of: vec![town.map_or(Thing::Region, Thing::Town)],
            at: town.and_then(|t| look.board.towns.get(t)).map(|l| l.middle),
            said,
            because: why.map(|n| Said::new(format!("state.because.{}.{}", if up { "more" } else { "less" }, PARTS[n]))),
            weight: if town.is_some() { 0.4 } else { 2.0 },
        });
        (self.at, self.on, self.parts) = (at, Some(look.day), parts);
    }

    /// Tells once a year that a purse which asks for nothing any more gives back so many pounds a year, if that is more than it lays out in a month.
    pub fn gives_back(&mut self, look: &Look, tray: &mut Tray, town: Option<TownId>, back: f64, lays_out: f64) {
        if back <= lays_out / 12.0 || !Coin::from_f64(back).is_some() || self.back_on.is_some_and(|d| look.day - d < calendar::DAYS_IN_YEAR) { return; }
        self.back_on = Some(look.day);
        let mut said = Said::new(if town.is_some() { "state.gives_back.town" } else { "state.gives_back" }).with(Arg::Coin(Coin::from_f64(back)));
        if let Some(t) = town { said = said.with(Arg::Town(t)); }
        tray.tell(Happening {
            day: look.day,
            what: What::LawChanged,
            of: vec![town.map_or(Thing::Region, Thing::Town)],
            at: town.and_then(|t| look.board.towns.get(t)).map(|l| l.middle),
            said,
            because: Some(if Coin::from_f64(lays_out).is_some() { Said::new("state.because.too_full").with(Arg::Coin(Coin::from_f64(lays_out))) } else { Said::new("state.because.spends_nothing") }),
            weight: if town.is_some() { 0.4 } else { 2.0 },
        });
    }

    /// The government has borrowed today. Lenders come with small sums, week after week, so the first is told, and then all of
    /// a year together.
    pub fn borrowed(&mut self, look: &Look, tray: &mut Tray, much: f64, rate: Price, for_towns: f64) {
        self.owes += much;
        self.owes_for_towns += much.min(for_towns);
        if self.owed_on.is_some_and(|d| look.day - d < calendar::DAYS_IN_YEAR) { return; }
        self.owed_on = Some(look.day);
        borrows(look, tray, std::mem::take(&mut self.owes), rate, std::mem::take(&mut self.owes_for_towns));
    }
}

/// All of it for the towns, all of it for its own chest, or both: then the part of the towns is told.
fn borrows(look: &Look, tray: &mut Tray, much: f64, rate: Price, for_towns: f64) {
    /// A pound or so on either side is nobody's reason.
    const NEXT_TO_NOTHING: f64 = 0.01;
    let because = if for_towns >= much * (1.0 - NEXT_TO_NOTHING) { Said::new("state.because.for_towns") }
        else if for_towns <= much * NEXT_TO_NOTHING { Said::new("state.because.chest_low") }
        else { Said::new("state.because.chest_and_towns").with(Arg::Coin(Coin::from_f64(for_towns))) };
    tray.tell(Happening {
        day: look.day,
        what: What::TreasuryShort,
        of: vec![Thing::Region],
        at: None,
        said: Said::new("state.borrows").with(Arg::Coin(Coin::from_f64(much))).with(Arg::Number(rate.to_f64(), Unit::Share)),
        because: Some(because),
        weight: 2.0,
    });
}

/// It has lent a town what its waterworks or its school still wants.
pub(crate) fn lent(look: &Look, tray: &mut Tray, town: TownId, much: Coin, service: usize, years: f64) {
    tray.tell(Happening {
        day: look.day,
        what: What::LawChanged,
        of: vec![Thing::Town(town)],
        at: look.board.towns.get(town).map(|l| l.middle),
        said: Said::new("state.lends").with(Arg::Town(town)).with(Arg::Coin(much)).with(Arg::Phrase(crate::build::word(service))),
        because: Some(Said::new("state.because.saves_long").with(Arg::Number(years, Unit::Years))),
        weight: 0.8,
    });
}
