//! What lies in the houses of a town this morning, of all that can be asked for more than once today.
//!
//! On every day some forty goods meet their buyers, and for each of them every family looks into its larder before it says how much more it would
//! have; so do its benches, and whoever has corn or milk of his own to sell. Each look was a search through the sixty things that lie there.
//! Now each larder is gone through once in the morning. The books do not change until all have acted, so it holds for the day.

use crate::group::{Group, Worked};
use crate::town::{Ctx, Town};
use base::*;

pub(crate) struct Lying {
    /// By [`GoodId`], the column of each good that meets today, and of milk, which is drunk every day.
    column: Vec<u16>,
    wide: usize,
    /// Group by group.
    much: Vec<f64>,
    /// All goods that meet today, and with which goods the benches of each group have to do.
    today: Worked,
    worked: Vec<Worked>,
}

const NONE: u16 = u16::MAX;

impl Lying {
    pub fn of(ctx: &Ctx, town: &Town, groups: &[Group]) -> Lying {
        let all = ctx.look.facts;
        let (mut column, mut wide, mut today) = (vec![NONE; all.goods.len()], 0, Worked::NONE);
        for good in all.goods.ids() {
            let milk = ctx.kit.milk.iter().any(|h| ctx.kit.goods[*h].good == good);
            let meets = town.shelf.meets_today(ctx, all.ware(facts::Ware::Good(good)));
            if meets { today.puts(good); }
            if !milk && !meets { continue; }
            column[good.index()] = wide as u16;
            wide += 1;
        }
        let mut much = vec![0.0; wide * groups.len()];
        if wide > 0 {
            for (g, row) in groups.iter().zip(much.chunks_exact_mut(wide)) {
                let Some(store) = g.store.and_then(|s| ctx.look.books.get_store(s)) else { continue };
                for &(good, n) in &store.goods {
                    let at = column[good.index()];
                    if at != NONE { row[at as usize] = n.to_f64(); }
                }
            }
        }
        Lying { column, wide, much, today, worked: Vec::new() }
    }
    /// When all who had their week today have sat down to what they make from now on.
    pub fn looks_at_benches(&mut self, groups: &[Group]) { self.worked = groups.iter().map(|g| g.worked()).collect(); }

    /// Measures of a good that lie in the house of the group at this place of the list. Asked only of what meets today, and of milk.
    pub fn has(&self, group: usize, good: GoodId) -> f64 {
        let at = self.column[good.index()];
        assert!(at != NONE, "good {} is no milk and does not meet here today: ask the books", good.0);
        self.much[group * self.wide + at as usize]
    }
    /// Of so much that is `there`, what does not belong to the benches.
    pub fn at_home(&self, group: usize, g: &Group, good: GoodId, there: f64) -> f64 { there - g.benched_of(&self.worked[group], good, there) }
    pub fn worked(&self, group: usize) -> &Worked { &self.worked[group] }
    pub fn today(&self) -> &Worked { &self.today }
}
