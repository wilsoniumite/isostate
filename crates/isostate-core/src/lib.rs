//! Isolated State: an agent-based spatial economy on a procedural island, one run
//! from 1750 to 2050.
//!
//! There is a module for each part of the economy (the land, the works, the
//! markets, the people, the ways, knowledge) and for each rule of the game; the
//! state is one struct of arrays (`state::State`) that free functions read and
//! write. `docs/designs/architecture.md` walks through them.
//!
//! The public shape a binding can wrap:
//!
//! - [`load_content`] / [`default_content`]: the goods, needs, sectors, methods and techs.
//! - [`default_params`]: every tunable number, the game's rules (the only rules
//!   since 3 December 2026; every rule keeps its switch, and
//!   `docs/rules/README.md` has the convention); [`Params`] loads overrides from
//!   TOML or JSON.
//! - [`init_state`]: the island and its 1750 economy, settled or at landfall.
//! - [`step_month`] and [`step_year`]: one month of the economy, one yearly update.
//! - [`run`]: the whole history, to the end year the parameters give (2050 for the
//!   whole run; `run` and `sweep` stop at 1900 unless told otherwise); [`sim::start`],
//!   [`sim::run_year`] and [`sim::finish`] step through it.
//! - [`families`]: the player's and rival families (off unless `n_families` > 0), and
//!   [`live`]: a running simulation's data, year by year, for the viewer (see FAMILIES.md).
//! - [`chronicle`]: news that reads like a history: why each item is news, the few a decade
//!   would keep, and stories of towns and districts (`docs/rules/chronicle.md`).
//! - [`sweep`]: many seeds against many settings at once, and [`facts`]: the short list of
//!   stylised facts each run is reduced to (`isostate-core sweep`).
#![allow(non_snake_case)]

pub mod ablate;
pub mod abroad;
pub mod accounts;
pub mod agents;
pub mod ages;
pub mod atlas;
pub mod atlas_ideas;
pub mod by_month;
pub mod canals;
pub mod care;
pub mod carriage;
pub mod carting;
pub mod chronicle;
pub mod city;
pub mod cli;
pub mod commons;
pub mod courses;
pub mod content;
pub mod crossings;
pub mod econ;
pub mod edits;
// the gauge of elegance: the switches and named numbers, counted from the source (docs/core.md)
pub mod elegance;
pub mod entry;
pub mod engel;
pub mod preview_meals;
pub mod facts;
pub mod faults;
pub mod families;
pub mod far;
pub mod finder;
pub mod firms;
pub mod fuel;
pub mod frontier;
pub mod gauges;
pub mod globeland;
pub mod goods_groups;
pub mod ground;
pub mod hands;
pub mod harvest;
pub mod haulage;
pub mod heaps;
pub mod highways;
pub mod immigration;
pub mod inspect;
// the island's settings: its land, its riches and its people at the start
pub mod island;
// IDEAS-PLATE: the island's ideas as a timeline, for the game's panel
pub mod island_ideas;
pub mod joint;
pub mod wants;
pub mod lab;
pub mod ladder;
pub mod making;
pub mod land;
pub mod landfall;
pub mod landcells;
pub mod landform;
pub mod landwater;
pub mod ledger;
pub mod linked;
pub mod live;
pub mod longrun;
pub mod lorry;
pub mod machines;
pub mod market_news;
pub mod mat;
pub mod mines;
pub mod money;
pub mod names;
pub mod ndimage;
pub mod observer;
pub mod owners;
pub mod pace;
pub mod params;
pub mod pay;
pub mod people;
pub mod peopling;
pub mod ports;
pub mod prices;
pub mod prospect;
pub mod purse;
pub mod rail;
pub mod rail_course;
pub mod railways;
pub mod record;
pub mod rng;
pub mod roads;
pub mod rulebook;
pub mod save;
pub mod scorecard;
pub mod sim;
pub mod squares;
pub mod standing;
pub mod state;
pub mod sweep;
pub mod tasks;
pub mod tech;
pub mod towns;
pub mod trade;
pub mod transport;
pub mod traffic;
pub mod tree;
pub mod turn_times;
pub mod university;
pub mod util;
pub mod ways;
pub mod who_works;
pub mod woods;
pub mod works;
pub mod world;

pub use accounts::{IslandYear, TownBooks, WorksBooks, island_year, town_books, works_books};
pub use content::{Content, default_content, load_content};
pub use families::{
    BranchReport, Choice, Decision, DecisionOption, FamilyReport, Group, MemberReport, Path, Post, Posting, Prospect, SiteOption, SiteSums, Stance, buy_land,
    decide, family_report, found_works, may_buy_land, move_seat, pending, post_member, set_stance, site_options,
};
pub use live::{LiveCursor, LiveMonth, LiveStatic, LiveYear, live_month, live_static, live_year};
pub use econ::step_month;
pub use params::{Params, RentRegime, Rules, default_params, test_params};
pub use tree::test_content;
pub use sim::{RunResult, Sim, init_state, run, yearly as step_year};
pub use state::{Event, State};
