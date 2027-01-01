//! What everybody can see of works and firms. Only lines that changed since last night are
//! written: most works change on their making day, their market days and their day with the
//! books.

use crate::Works;
use crate::memory::*;
use crate::sums::day_hours;
use base::*;
use board::{Custom, FirmLine, FirmNow, Look, Night, Output, WorksLine, WorksNow, WorksPages, WorksState};

impl Works {
    /// Its pages of the board. By the custom and the law of tonight a hand has so many hours.
    pub fn post<'p>(&'p self, night: &Night, mine: &mut WorksPages<'p>, custom: Custom) {
        let facts = night.facts;
        mine.trust.extend(self.works.iter().filter(|(_, w)| w.stands() && w.tab.line.days > 0).map(|(id, w)| (id, w.tab.line)));
        mine.at_table.clear();
        mine.at_table.extend(self.works.rows().iter().filter(|w| w.small).flat_map(|w| w.jobs.iter()).filter(|j| j.lives_in > 0.0).map(|j| (j.deal, j.in_kind as f32, j.lives_in as f32)));
        mine.at_table.sort_unstable_by_key(|j| j.0);
        let mut crafts: Vec<board::CraftLine> = self.works.rows().iter().filter(|w| w.told_own.shops > 0.0 && w.has_masters()).filter_map(|w| Some(board::CraftLine { town: w.town, trade: crate::masters::craft_in(facts, w.lines.first()?.recipe)?, shops: w.told_own.shops, boys: w.told_own.boys })).collect();
        crafts.sort_by_key(|c| (c.town, c.trade));
        mine.crafts.clear();
        for c in crafts {
            match mine.crafts.last_mut().filter(|l| (l.town, l.trade) == (c.town, c.trade)) { Some(l) => (l.shops, l.boys) = (l.shops + c.shops, l.boys + c.boys), None => mine.crafts.push(c) }
        }
        for (id, w) in self.works.iter() {
            let new = id.index() >= mine.works.len();
            if !new && w.touched != night.day { continue; }
            if new {
                mine.works.add(WorksLine { key: w.key, name: w.name.clone(), firm: w.firm, town: w.town, site: w.site, state: w.state(), since: w.since(), lode: None, now: Life::new(WorksNow::default()) });
            }
            let full = cost::day_hours_on(night.givens, custom, w.town);
            let line = &mut mine.works[id];
            if line.name != w.name { line.name.clone_from(&w.name); }
            (line.firm, line.town, line.site, line.state, line.since) = (w.firm, w.town, w.site, w.state(), w.since());
            line.lode = w.lode.map(|l| l.bed);
            // Of one that has been gone since another year there is a stone.
            if line.now.is_over() { continue; }
            let line = &mut *line.now;
            line.how_many = if w.small { w.lines.iter().filter(|l| l.is_lit()).map(|l| l.count).sum() } else { !matches!(w.state(), WorksState::Gone | WorksState::Homes) as u32 };
            line.makes.clear();
            line.makes.extend(w.lines.iter().map(|l| Output { recipe: l.recipe, a_month: ByWeek::of(l.makes(facts)).a_month().kept(), sent: w.sent, skill: w.skill_of(l) as f32 }));
            // The plant that most of it is made in gives the place its look.
            let main = w.lines.iter().filter(|l| l.is_lit()).max_by(|a, b| a.paid.total_cmp(&b.paid)).or(w.lines.first());
            line.plant = main.map(|l| l.build);
            line.size = main.map_or(0.0, |l| l.size as f32);
            line.power = main.map_or(Default::default(), |l| l.sum.power);
            line.parts.clear();
            line.parts.extend(w.lines.iter().map(|l| (l.build, l.year, l.size as f32)));
            line.parts.sort_by_key(|p| p.1);
            line.walls.clear();
            line.walls.extend(w.walls.iter().map(|x| (x.build, x.year, x.size as f32)));
            line.hands = ((w.hours() + w.told_own.sits as f64) / full) as f32;
            line.busy = w.busy(facts) as f32;
            line.heap.clear();
            if w.has_ground() && let Some(store) = w.store { line.heap.extend(night.books.store(store).goods.iter().map(|(g, a)| (*g, a.to_f64() as f32))); }
            line.depth_m = w.lode.map_or(0.0, |l| l.depth_m);
            line.grade = w.lode.map_or(0.0, |l| l.grade);
            line.dug_t = w.lode.map_or(0.0, |l| l.dug_t);
            line.hole_m3 = w.lode.map_or(0.0, |l| if l.open { l.hole_m3 as f32 } else { 0.0 });
            line.tip_m3 = w.lode.map_or(0.0, |l| l.tip_m3 as f32);
            line.earns = ByYear::of(w.accounts.earns()).kept();
            line.broke = w.broke;
            line.asks = w.asks();
            line.own = w.told_own;
        }
        if night.day.of_year() == 0 {
            for l in mine.works.rows_mut().iter_mut().filter(|l| l.state == WorksState::Gone && board::is_long_gone(l.since, night.day)) { l.now.end(); }
            for l in mine.firms.rows_mut().iter_mut().filter(|l| l.gone.is_some_and(|d| board::is_long_gone(d, night.day))) { l.now.end(); }
        }
        let all_in = |town: TownId| self.works_in(town).iter().map(|id| &self.works[*id]).filter(|w| w.stands() && !w.is_cold());
        for (town, (day, lines)) in self.uses.iter() {
            if *day == night.day {
                mine.uses.push((town, lines));
                let mut all = Vec::new();
                for w in all_in(town) { for (good, many, pounds) in &w.would_have { board::add_would_have(&mut all, *good, *many, *pounds); } }
                mine.would_have.push((town, all));
            }
        }
        for m in mine.mills.rows_mut() { *m = board::MillLine::default(); }
        for (reach, line) in &self.mills {
            mine.mills.grow_to(reach.index() + 1, board::MillLine::default());
            mine.mills[*reach] = *line;
        }
        mine.commons.clear();
        mine.commons.extend(self.commons.iter().filter_map(|c| c.line()));
        mine.commons.sort_by_key(|c| (c.town, c.bed));
        for (id, f) in self.firms.iter() {
            let new = id.index() >= mine.firms.len();
            if !new && f.touched != night.day { continue; }
            // Whoever has been gone since another year has no more than a stone, and that says all there is to say.
            if !new && mine.firms[id].now.is_over() { continue; }
            let now = Life::new(FirmNow {
                works: f.works.clone(),
                coin: f.purse.map_or(Coin::NONE, |p| night.books.can_pay(p)),
                owes: Coin::from_f64(f.owes),
                worth: Coin::from_f64(f.worth),
                earned: ByYear::of(f.earned).kept(),
                owners: f.owners.clone(),
            });
            let line = FirmLine {
                key: f.key,
                name: f.name.clone(),
                home: f.home,
                founded: f.founded,
                gone: f.gone,
                lived: f.lived.risked(judging::On::Share),
                had: f.had(night.givens, night.day, night.books) as f32,
                came: f.lived.came().to_vec(),
                now,
            };
            if new { mine.firms.add(line); } else { mine.firms[id] = line; }
        }
    }
}

/// Hands at work, in heads.
pub fn hands(w: &Workplace, look: &Look) -> f64 { (w.hours() + w.posts.iter().map(|p| p.own).sum::<f64>()) / day_hours(look, w.town) }
