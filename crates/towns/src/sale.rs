//! Houses in the streets that belong to whoever lives in them, and houses that a landlord would sell
//! (design pages 8, 11 and 14).
//!
//! Most rooms of a town are let (`rooms`). But a cottager may own his cottage and a master the house over
//! his shop, and later most of a country does. Such a house stands in its row like the others, with the
//! family that lives there as its owner, and the row says in how many of them that is so
//! (`land::Houses::own`). Nobody looks for a tenant for those.
//!
//! A landlord sells for what the house will bring him as long as it stands, at his own patience; and since
//! an empty one brings little it goes for little. Whether that is less than what a family would give to be
//! rid of its rent is for `people` to say. They buy the house they live in, if it is for sale, or one that
//! stands empty, and `towns` writes the row anew.

use crate::Towns;
use crate::given::*;
use crate::homes;
use crate::memory::*;
use crate::today::{self, Today};
use crate::wear;
use base::*;
use board::{GroupLine, HouseLine, LivesOn, Look, Night, TownsPages, Tray};
use land::{GroundAct, Houses, Row};
use rayon::prelude::*;
use std::collections::BTreeMap;

/// The part of a group that has a house of its own in a street on the first day. Farmers have theirs on the farm.
fn owns_first(look: &Look, g: &board::GroupLine) -> f64 {
    let farms = g.lives_on == LivesOn::Land && g.trade.is_none();
    if farms { 0.0 } else { cost::owns_first(look, g.town, g.lives_on, false) }
}

/// Rooms of a landowner's house (design page 9), and of the usual one.
const LANDLORDS_ROOMS: f64 = 12.0;
const USUAL_ROOMS: f64 = 3.0;

/// Families of the first day who still have a house of their own to come to them.
#[derive(Default)]
pub(crate) struct Dwellers { of: BTreeMap<TownId, (f64, Vec<(GroupId, f64)>)> }

impl Dwellers {
    /// One row of houses of the first day, if it belongs to those who live in it.
    pub fn has_his_own(&mut self, look: &Look, today: &Today, town: TownId, f: &Houses, luck: Chance) -> Option<Houses> {
        let (share, who) = self.of.entry(town).or_insert_with(|| {
            let all: Vec<(GroupId, f64, f64)> = today.groups_of(town).map(|g| { let l = &look.board.groups[g]; (g, l.hearths as f64, owns_first(look, l)) }).filter(|x| x.2 > 0.0).collect();
            let homes: f64 = all.iter().map(|x| x.1).sum();
            // Houses that they have between them, in houses of the usual size: a landlord's is as large as some of
            // those that he lets.
            let has = |x: &(GroupId, f64, f64)| x.1 * x.2 * if look.board.groups[x.0].lives_on == LivesOn::Property { LANDLORDS_ROOMS / USUAL_ROOMS } else { 1.0 };
            let own: f64 = all.iter().map(has).sum();
            (own / homes.max(1.0), all.iter().map(|x| (x.0, has(x))).collect())
        });
        if !luck.why("his own").happens(*share) { return None; }
        let weights: Vec<f64> = who.iter().map(|w| w.1).collect();
        let at = luck.why("whose own").pick(&weights)?;
        let own = (who[at].1.ceil() as u32).min(f.count);
        who[at].1 = (who[at].1 - own as f64).max(0.0);
        Some(Houses { owner: Party::Group(who[at].0), own, ..*f })
    }
}

/// A family has bought: the houses are its own from tonight, and it lives in them.
pub(crate) fn changes_hands(look: &Look, by: GroupId, street: StreetId, row: Row, count: u32, tray: &mut Tray) {
    let to = Party::Group(by);
    let had = look.land.streets.get(street).and_then(|s| s.houses.iter().find(|h| h.row() == Row { owner: to, ..row })).map_or(0, |h| h.own);
    tray.ground(to, NO_ANSWER, GroundAct::HandHouses { street, build: row.build, built: row.built, count, from: row.owner, to });
    tray.ground(to, NO_ANSWER, GroundAct::LivesIn { street, row: Row { owner: to, ..row }, own: had + count });
}

/// Rooms and houses in the streets of its town in which each group lives as its own landlord.
pub(crate) fn at_home(night: &Night, mine: &mut TownsPages, groups: &Table<GroupId, GroupLine>) {
    let mut out: Table<GroupId, [f32; 3]> = std::mem::take(mine.at_home);
    out.rows_mut().fill([0.0; 3]);
    out.grow_to(groups.len(), [0.0; 3]);
    // Most streets have such a house or two, and there are thousands of them.
    let (town_of, lane_of) = (|g: GroupId| groups.get(g).map(|l| l.town), &*mine.lane_of);
    let town_of = &town_of;
    let found: Vec<(GroupId, f32, f32, bool)> = night
        .land
        .streets
        .rows()
        .par_iter()
        .enumerate()
        .with_min_len(256)
        .filter(|(_, s)| s.gone.is_none())
        .flat_map_iter(|(id, s)| s.houses.iter().filter(|h| h.own > 0).filter_map(move |h| {
            let Party::Group(g) = h.owner else { return None };
            (town_of(g) == Some(s.town)).then(|| (g, homes::rooms_in(night.facts, h.build, h.storeys) as f32 * h.own as f32, h.own as f32, lane_of.get(StreetId::new(id)).copied().flatten().is_none()))
        }))
        .collect();
    for (g, rooms, houses, street) in found { out[g] = [out[g][0] + rooms, out[g][1] + houses, out[g][2] + rooms * street as u8 as f32]; }
    *mine.at_home = out;
}

/// So many of the rows on offer are told at the most: nobody looks at more.
const TOLD: usize = 60;

/// What the landlords of a town would sell to somebody who means to live there.
fn offered(me: &Towns, look: &Look, today: &Today, id: TownId) -> Vec<HouseLine> {
    let t = &me.towns[id];
    // Of the streets and of the lanes.
    let rents = [false, true].map(|lane| today.room_year(look, id, today.wares.rooms(lane)));
    let quarter = look.day.0.div_euclid(91) as i64;
    // How likely an empty house here is let within the year.
    let chances = [false, true].map(|lane| {
        let (sold, empty) = (look.board.wares[(id, today.wares.rooms(lane))].sold.a_year(), t.stock(lane)[1]);
        if empty > 1.0 { (sold.0 / empty as f64).min(1.0) } else { 1.0 }
    });
    let mut out: Vec<(f64, HouseLine)> = Vec::new();
    for sid in &t.streets {
        let (Some(a), Some(s)) = (me.streets.get(*sid).and_then(|a| a.as_ref()), look.land.streets.get(*sid)) else { continue };
        if s.gone.is_some() || a.clearing.is_some() { continue; }
        let lane = a.village.is_some();
        let (Some(rent), chance) = (rents[lane as usize], chances[lane as usize]) else { continue };
        for (i, h) in s.houses.iter().enumerate() {
            // What stands empty is sold first, and only where nothing does a house that brings its rent: both in one line had one price, and a let
            // house went for what an empty one brings.
            let empty = (h.empty as f64 * wear::fit(h)).floor() as u32;
            let count = if empty > 0 { empty } else { h.let_out() };
            if count == 0 || !matches!(h.owner, Party::Group(_) | Party::Firm(_) | Party::Council(_)) { continue; }
            let luck = look.chance.who(s.key).why("would he sell").nth(i as i64).nth(quarter);
            if !luck.happens(look.given(&SELLS_A_QUARTER)) { continue; }
            let Some(home) = homes::standing(look, id, t, h.build, h.storeys, lane) else { continue };
            let Some(purse) = today::purse_in(look, h.owner, id) else { continue };
            let rooms = homes::rooms_in(look.facts, h.build, h.storeys);
            let keep = home.keep as f64 * rooms / (home.rooms as f64).max(0.1);
            let better = t.better(lane, home.warm as f64, a.saves as f64);
            let let_now = if empty > 0 { chance } else { 1.0 };
            let brings = (rent + better) * rooms * let_now - keep;
            // As long as it stands, or as long as anybody reckons, at what he asks for waiting; and never for
            // less than its stones and beams are worth.
            const STONES: f64 = 0.05;
            let price = (brings * maths::annuity(today::temper(look, h.owner).patience(), 60.0)).max(STONES * home.cost as f64 * rooms / (home.rooms as f64).max(0.1));
            out.push((price / rooms, HouseLine { street: *sid, row: h.row(), count, empty, price: price as f32, rooms: rooms as f32, keep: ByYear::of(keep).kept(), better: ByYear::of(better).kept(), purse }));
        }
    }
    out.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.street.cmp(&b.1.street)).then(a.1.row.built.cmp(&b.1.row.built)));
    out.truncate(TOLD);
    out.into_iter().map(|x| x.1).collect()
}

impl Towns {
    /// Once a week each town hears which houses are for sale.
    pub(crate) fn sales_day(&mut self, look: &Look, today: &Today) {
        self.for_sale.grow_to(self.towns.len(), Vec::new());
        let ids: Vec<TownId> = self.towns.iter().filter(|(id, t)| t.stands() && today::posted(look, *id) && look.turn(t.key, 7, "which houses are for sale")).map(|t| t.0).collect();
        for id in ids { self.for_sale[id] = offered(self, look, today, id); }
    }
}
