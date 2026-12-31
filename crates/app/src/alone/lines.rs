//! What stood on the stalls, week by week: a row for each ware that met in a town and has a price there or is remembered, for `iso-run run --lines FILE`. So one can hold
//! against each other what people went by and what the thing then went for. And with `--told FILE` how often each thing was told in a year, plans begun, stopped and given
//! up among it, and the corn and meal that lay in all stores at the end of each month.

use base::*;
use board::Happening;
use facts::Ware;
use std::collections::BTreeMap;
use std::io::{BufWriter, Write};
use std::path::PathBuf;
use world::World;

/// What bread and porridge are made of, for whoever wants to see the barns empty before a harvest.
const CORN: [&str; 8] = ["wheat", "rye", "barley", "oats", "maize", "rice", "flour", "rye_flour"];

#[derive(Default)]
pub(crate) struct Lines { out: Option<BufWriter<std::fs::File>>, told: BTreeMap<(i32, String), f64>, beside: Option<PathBuf> }

impl Lines {
    pub fn begin(lines: Option<PathBuf>, told: Option<PathBuf>) -> Result<Lines, String> {
        let Some(file) = lines else { return Ok(Lines { beside: told, ..Lines::default() }) };
        let wrong = |e: std::io::Error| format!("{}: {e}", file.display());
        let mut out = BufWriter::new(std::fs::File::create(&file).map_err(wrong)?);
        writeln!(out, "day,town,ware,name,raw,whole,price,sold,offered,unmet,stored,made,used,to_use,going,told,slow,long,year_ago,lately,next,turned_away,cost,earnest,recipe").map_err(wrong)?;
        Ok(Lines { out: Some(out), beside: told, ..Lines::default() })
    }

    /// On every evening, before what happened is handed on.
    pub fn evening(&mut self, world: &World, happenings: &[Happening]) {
        let (board, facts, today) = (world.board(), world.facts(), world.today());
        for h in happenings { *self.told.entry((today.year(), h.said.word.0.to_string())).or_default() += 1.0; }
        if today.is_month_end() {
            for good in CORN.iter().filter_map(|n| facts.good(n)) {
                let lies: f64 = board.towns_alive().filter(|t| t.0.index() < board.wares.rows()).map(|(t, _)| board.wares[(t, facts.find.good_ware[good])].stored.to_f64()).sum();
                *self.told.entry((today.year(), format!("corn_t_in_month_{:02}", today.month().0 + 1))).or_default() += lies * facts.goods[good].weight_t;
            }
        }
        let Some(out) = &mut self.out else { return };
        let hand = cost::a_whole_hand(world.givens(), board);
        let p = |x: Option<Price>| x.map_or(String::new(), |p| format!("{:.6e}", p.to_f64()));
        for (town, _) in board.towns_alive().filter(|t| t.0.index() < board.wares.rows()) {
            for (ware, l) in facts.wares.ids().zip(board.wares.row(town)).filter(|(_, l)| l.met == today && (l.price.is_some() || l.slow.is_some())) {
                let (good, whole) = match facts.wares[ware] {
                    Ware::Good(g) => (Some(g), cost::a_whole_one(facts, world.givens(), g)),
                    Ware::Hours(_) => (None, hand),
                    _ => (None, 0.0),
                };
                let c = good.filter(|_| town.index() < board.costs.rows()).map(|g| board.costs[(town, g)]);
                let raw = good.map_or(9, |g| if !facts.find.raw[g] { 0 } else if facts.find.made_by[g].iter().any(|r| facts.recipes[*r].digs.is_some()) { 2 } else { 1 });
                let recipe = c.and_then(|c| c.recipe).map_or("", |r| facts.recipes[r].name.as_str());
                let a = |x: Amount| format!("{:.5e}", x.to_f64());
                // Whoever wants the figures finds a sheet that ends early, and nobody stops a country for it.
                let _ = writeln!(out, "{},{},{},{},{raw},{whole:.5e},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{recipe}", today.0, town.0, ware.0, super::names::ware_name(facts, ware),
                    p(l.price), a(l.sold.0), a(l.offered.0), a(l.unmet.0), a(l.stored), a(l.made.0), a(l.used.0), a(l.to_use.0), p(l.going), p(l.told), p(l.slow), p(l.long), p(l.year_ago), a(l.lately), p(l.next), p(l.turned_away),
                    p(c.and_then(|c| c.cost)), p(c.and_then(|c| c.earnest)));
            }
        }
    }

    pub fn end(self) -> Result<(), String> {
        if let Some(mut out) = self.out { out.flush().map_err(|e| e.to_string())?; }
        let Some(file) = self.beside else { return Ok(()) };
        let rows: String = self.told.iter().map(|((year, key), n)| format!("{year},{key},{n:.0}\n")).collect();
        std::fs::write(&file, format!("year,told,times\n{rows}")).map_err(|e| format!("{}: {e}", file.display()))
    }
}
