//! A market without end, for trials. In every town somebody stands who sells of everything as
//! much as is asked for, buys as much as is offered and sends hands to whoever hires, all at what
//! it costs. So one part
//! of the economy can be looked at over decades while another is not well.
//!
//! The price of a good is its hours, with all that history knew by that year, at a labourer's
//! first wage. One good can be made dearer or cheaper in some years, to see what those who
//! make it do about it.

use base::*;
use crate::World;
use board::{Look, Tray};
use books::{BookAct, Why};
use facts::{Catalogue, Ware};
use market::{Ask, Bid};

pub struct Fair {
    prices: Table<GoodId, Option<f64>>,
    year: i32,
    /// From this year on, so many times its cost.
    turns: Vec<(GoodId, Vec<(i32, f64)>)>,
}

/// Measures of everything it has on every market day, and pounds.
const STOCK: f64 = 100_000.0;
const COIN: f64 = 100_000_000.0;
/// How far everything has come, and hours of a carter for a tonne and a kilometre (TOY.md).
const CARTED_KM: f64 = 15.0;
const CART_HOURS: f64 = 1.0;
/// Hours a day of each trade, from outside.
const HANDS: f64 = 1_000_000.0;
/// What it gives, beside what it asks. Whoever makes a thing for less than this sells it here.
const GIVES: f64 = 0.95;

impl Fair {
    pub fn new(turns: Vec<(GoodId, Vec<(i32, f64)>)>) -> Fair { Fair { prices: Table::default(), year: i32::MIN, turns } }

    /// Reads `black_coal=1780:0.5,1795:1.5`.
    pub fn turn(text: &str, facts: &Catalogue) -> Result<(GoodId, Vec<(i32, f64)>), String> {
        let wrong = || format!("--price {text}: written as black_coal=1780:0.5,1795:1.5");
        let (good, list) = text.split_once('=').ok_or_else(wrong)?;
        let id = facts.good(good).ok_or(format!("there is no good {good}"))?;
        let turns = list.split(',').map(|t| {
            let (year, times) = t.split_once(':').ok_or_else(wrong)?;
            Ok((year.trim().parse().map_err(|_| wrong())?, times.trim().parse().map_err(|_| wrong())?))
        });
        Ok((id, turns.collect::<Result<_, String>>()?))
    }

    fn reckon(&mut self, look: &Look) {
        let year = look.day.year();
        // Costs move slowly. Once in five years is often enough.
        if year < self.year + 5 { return; }
        self.year = year;
        let terms = matter::Terms { learning: look.given(&cost::LEARNING), patience: look.given(&cost::WAITING), year_hours: look.given(&cost::YEAR_HOURS), ..Default::default() };
        let hours = matter::costs_in_hours(look.facts, &|i| look.facts.ideas.get(i).is_some_and(|i| i.year <= year), &terms);
        // And what its own weight costs on a cart from where it is made.
        let carted = |id: GoodId| look.facts.goods[id].weight_t * CARTED_KM * CART_HOURS;
        self.prices = Table::from_vec(hours.iter().map(|(id, h)| h.map(|h| (h + carted(id)) * look.given(&cost::FIRST_WAGE))).collect());
    }

    pub fn price(&self, good: GoodId, year: i32) -> Option<f64> {
        let times = self.turns.iter().filter(|t| t.0 == good).flat_map(|t| t.1.iter()).filter(|t| t.0 <= year).map(|t| t.1).next_back().unwrap_or(1.0);
        self.prices.get(good).copied().flatten().map(|p| p * times)
    }

    /// Once an evening, before the next day is lived.
    pub fn open(&mut self, world: &mut World) { world.beside(&mut |look, tray| self.stand(look, tray)); }

    /// What it puts on the trays for tomorrow.
    fn stand(&mut self, look: &Look, tray: &mut Tray) {
        self.reckon(look);
        let who = Party::Hand;
        for (town, _) in look.board.towns_alive() {
            let Some(purse) = look.books.purse_at(who, town) else {
                tray.book(who, 0, BookAct::Open { owner: who, town });
                continue;
            };
            let Some(store) = look.books.stores_of(who).into_iter().find(|s| look.books.store(*s).town == town) else { continue };
            let lacks = COIN - look.books.coin(purse).to_f64();
            if lacks > COIN * 0.5 { tray.book(who, 0, BookAct::Coin { purse, coin: Coin::from_f64(lacks) }); }
            let mut gives = Vec::new();
            for (ware, what) in look.facts.wares.iter() {
                if let Ware::Hours(trade) = what
                    && look.meets(town, ware)
                {
                    // Hands come from outside as well, at what they were first paid and what their
                    // learning is worth.
                    let t = &look.facts.trades[*trade];
                    let wage = look.given(&cost::FIRST_WAGE) * maths::pow(1.0 + look.given(&cost::LEARNING), t.school_years + t.work_years);
                    tray.ask(town, ware, Ask { who, purse, store: None, amount: Amount::from_f64(HANDS), least: Price::from_f64(wage), each: None, what: None });
                }
                let Ware::Good(good) = what else { continue };
                if !look.meets(town, ware) { continue; }
                let Some(price) = self.price(*good, look.day.year()).filter(|p| *p > 0.0) else { continue };
                let there = look.books.has(store, *good).to_f64();
                if there < STOCK { gives.push((*good, Amount::from_f64(STOCK - there))); }
                tray.ask(town, ware, Ask { who, purse, store: Some(store), amount: Amount::from_f64(STOCK), least: Price::from_f64(price).max(Price(2)), each: None, what: None });
                let none = (Price(0), Amount::NONE);
                let much = Amount::from_f64(STOCK.min(COIN * 0.01 / price));
                tray.bid(town, ware, Bid { who, purse, store: Some(store), steps: [(Price::from_f64(price * GIVES).max(Price(1)), much), none, none, none], spend: Coin::from_f64(COIN * 0.01), days: 0, pledge: None });
            }
            if !gives.is_empty() { tray.book(who, 0, BookAct::Run { store, takes: Vec::new(), gives, why: Why::ByHand }); }
        }
    }
}
