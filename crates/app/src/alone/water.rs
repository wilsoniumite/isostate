//! Rivers that rise, the walls and dams that hold them back, and what lies in the streets of the
//! towns: gas, wires, water and drains.

use super::Command;
use super::edits::Edits;
use super::names::written;
use super::run;
use super::setup::{Setup, setup_help};
use base::*;
use std::collections::BTreeMap;
use world::World;

pub(crate) const WATER: Command = Command {
    name: "water",
    short: "follows floods, river walls, dams and the pipes and wires of the towns",
    help: concat!(
        "
iso-run water: lives a region for some years and says for each of them which rivers came over
their banks, how high and at what cost, which walls and dams stand, and what lies in the streets of
the towns.

  iso-run water --quick --number 7 --cut 120,160 --before 0 --years 5
  iso-run water --quick --number 7 --cut 120,160 --before 0 --years 3 --edits gas.toml --all

  --years N           lives so many years (default 5)
  --edits FILE        changes made on the way, as for `iso-run run`
  --all               a line for every flood, on the day it goes back
",
        setup_help!()
    ),
    run: |args| {
        let setup = Setup::from(args)?;
        let years: i32 = args.number("years", 5)?;
        let edits = Edits::from(args)?;
        let all = args.flag("all");
        args.done()?;
        let mut world = run::begin(&setup)?;
        let mut kept = Seen::default();
        let rivers = world.land().reaches.iter().filter(|(_, r)| !r.tidal).count();
        println!("{} stretches of river, {:.0} km of them, half of them over {:.1} m wide", rivers, world.land().reaches.iter().map(|(_, r)| r.line.length_m()).sum::<f64>() / 1000.0, middle(world.land().reaches.iter().map(|(_, r)| r.wide_m).collect()));
        for _ in 0..years {
            let mut year = Year::default();
            loop {
                let day = world.today() + 1;
                let changes = edits.on(day, &world);
                world.day(&changes).map_err(|why| run::why_stopped(&why, &setup, world.board()))?;
                year.look(&world, &mut kept, all);
                if day.is_year_end() { break; }
            }
            year.say(&world, rivers);
        }
        nets(&world);
        Ok(())
    },
};

fn middle(mut list: Vec<f32>) -> f32 {
    list.sort_by(f32::total_cmp);
    list.get(list.len() / 2).copied().unwrap_or(0.0)
}

/// What stood when the last line about it was written.
#[derive(Default)]
struct Seen { metres: BTreeMap<(TownId, BuildId), f32>, walls: usize, dams: usize }

#[derive(Default)]
struct Year { over: BTreeMap<ReachId, f32>, floods: u32, held: u32, ha: f32, lost: f32 }

impl Year {
    fn look(&mut self, world: &World, kept: &mut Seen, all: bool) {
        let (board, facts, day) = (world.board(), world.facts(), world.today());
        for f in board.floods.iter().filter(|f| f.over == Some(day)) {
            self.floods += 1;
            self.held += u32::from(f.held);
            self.ha += f.ha;
            self.lost += f.lost;
            let most = self.over.entry(f.reach).or_default();
            *most = most.max(f.peak_m);
            if all {
                let r = &world.land().reaches[f.reach];
                let (x, y) = r.line.at(r.line.length_m() / 2.0).map_or((0.0, 0.0), |m| m.0.m());
                println!("    {}  at {:.1},{:.1} a river {:.0} m wide stood {:.2} m over its banks for {} days: {:.0} ha, {:.0} pounds of crops{}", written(f.began), x / 1000.0, y / 1000.0, r.wide_m, f.peak_m, day - f.began, f.ha, f.lost, if f.held { ", behind its wall" } else { "" });
            }
        }
        for n in &board.nets {
            let was = kept.metres.entry((n.town, n.build)).or_default();
            if n.metres != *was {
                println!("    {}  {} in {}: {:.1} km in {} streets, before {:.0} homes, {:.0}% of the town and {:.0}% of its villages; {:.2} pounds a year for a home", written(day), facts.builds[n.build].name, board.towns[n.town].name, n.metres / 1000.0, n.streets.len(), n.homes, n.reach[0] * 100.0, n.reach[1] * 100.0, n.charge);
                *was = n.metres;
            }
        }
        if board.walls.len() != kept.walls {
            if board.walls.len() < kept.walls { println!("    {}  a wall is no wall any more; {} stand", written(day), board.walls.len()); }
            if let Some(w) = board.walls.iter().max_by_key(|w| w.since).filter(|_| board.walls.len() > kept.walls) {
                let r = &world.land().reaches[w.reach];
                let m = w.stands.map_or(r.line.length_m() / 2.0, |(m, _)| (m[0] + m[1]) as f64 / 2.0);
                let near = r.line.at(m).map(|m| m.0).unwrap_or_default();
                let (x, y) = near.m();
                println!("    {}  at {:.1},{:.1} a wall of {:.1} km, {:.1} m high, {}", written(day), x / 1000.0, y / 1000.0, w.metres / 1000.0, w.high_m, w.town.map_or("along the fields".to_string(), |t| format!("before {}", board.towns[t].name)));
            }
            kept.walls = board.walls.len();
        }
        let dams = world.land().lakes.iter().filter(|(_, l)| l.dam.is_some()).count();
        if dams != kept.dams {
            if let Some((_, l)) = world.land().lakes.iter().filter(|(_, l)| l.dam.is_some()).last() {
                let (x, y) = l.edge.middle().m();
                println!("    {}  {dams} lakes behind dams, the last of {:.0} ha at {:.1},{:.1}", written(day), l.edge.area_m2() / 10_000.0, x / 1000.0, y / 1000.0);
            }
            kept.dams = dams;
        }
    }

    fn say(&self, world: &World, rivers: usize) {
        let peaks: Vec<f32> = self.over.values().copied().collect();
        let most = peaks.iter().copied().fold(0.0, f32::max);
        println!(
            "{}  {} floods on {} stretches, {:.0}% of all; half of them under {:.2} m, the highest {:.2} m; {} held by walls; {:.0} ha, {:.0} pounds of crops; {} walls",
            world.today().year(), self.floods, self.over.len(), 100.0 * self.over.len() as f64 / rivers.max(1) as f64, middle(peaks), most, self.held, self.ha, self.lost, world.board().walls.len()
        );
    }
}

fn nets(world: &World) {
    let (board, facts) = (world.board(), world.facts());
    let thirst = board.thirst.iter().fold((0.0, 0.0), |s, t| (s.0 + t.ha, s.1 + t.a_year));
    println!("\nFarmers would water {:.0} ha more along {} stretches of river that have no water for it in summer, and gain {:.0} pounds a year; {} lakes let water down to fields", thirst.0, board.thirst.len(), thirst.1, board.dams.len());
    let power = board.mills.iter().fold((0.0, 0.0), |s, (_, m)| (s.0 + m.kw, s.1 + m.taken_kw));
    println!("Mills share {:.0} kW of falling water and use {:.0} of it", power.0, power.1);
    println!("\nWhat lies in the streets");
    if board.nets.is_empty() { println!("  nothing"); }
    for n in &board.nets {
        let goods: Vec<GoodId> = facts.goods.iter().filter(|(_, g)| g.laid_as == Some(n.build)).map(|g| g.0).collect();
        let joined = board.living.get(n.town).map_or(0.0, |l| l.joined.iter().filter(|j| goods.contains(&j.0)).map(|j| j.1).fold(0.0, f32::max));
        println!("  {:<18} {:<22} {:>6.1} km {:>4} streets {:>7.0} homes before it, {:>4.0}% of all homes joined, {:?}", board.towns[n.town].name, facts.builds[n.build].name, n.metres / 1000.0, n.streets.len(), n.homes, joined * 100.0, n.owner);
    }
}
