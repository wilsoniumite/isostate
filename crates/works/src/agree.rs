//! Does all agree that is written down of a works? How it stands, what its plants do, what its firm has given up of it, whose the ground is, and what the board says, by which landlords and everybody else go.
//!
//! Every door ([`crate::doors`]) does all that hangs on it, so what is asked here ought to come out nought. It is asked of every country at the end of each month (`world`, `check.rs`), and `iso-run stands` prints it.

use crate::Works;
use crate::memory::Workplace;
use base::*;
use board::{Look, WorksState};

/// Something that is written of a works and does not go with something else that is.
#[derive(Clone, Debug)]
pub struct Apart { pub works: WorksId, pub what: &'static str, pub more: String }

impl Works {
    /// All that does not agree, works by works.
    pub fn apart(&self, look: &Look) -> Vec<Apart> {
        let mut out = Vec::new();
        for (id, w) in self.works.iter() {
            for (what, more) in self.apart_in(id, w, look) { out.push(Apart { works: id, what, more }); }
        }
        out
    }

    fn apart_in(&self, id: WorksId, w: &Workplace, look: &Look) -> Vec<(&'static str, String)> {
        let mut out: Vec<(&'static str, String)> = Vec::new();
        let state = w.state();
        let mut wrong = |is: bool, what: &'static str, more: &dyn Fn() -> String| if is { out.push((what, more())); };
        let since = || format!("{state:?} since day {}", w.since().0);
        let coming = || w.coming.iter().map(|c| format!("[day {}, project {:?} {:?}]", c.since.0, c.project, c.project.and_then(|p| look.board.projects.get(p)).map(|p| p.state))).collect::<String>();
        // The board.
        if let Some(l) = look.board.works.get(id) {
            wrong((l.state, l.since, l.site, l.firm, l.town) != (state, w.since(), w.site, w.firm, w.town), "stands otherwise on the board", &|| format!("{:?} there and {state:?} here", l.state));
            wrong(!l.now.is_over() && l.asks != w.asks(), "for sale by the board and not by its own books, or the other way about, or at another price", &|| format!("{:?} there and {:?} here", l.asks.map(Coin::to_f64), w.asks().map(Coin::to_f64)));
        }
        // What is gone has nothing left.
        let firm = self.firms.get(w.firm);
        if w.is_gone() {
            wrong(!w.lines.is_empty() || !w.mends.is_empty(), "gone, and a plant of it stands", &since);
            wrong(!w.coming.is_empty() || !w.later.is_empty() || self.begun.iter().any(|b| b.works == id), "gone, and somebody builds for it", &since);
            wrong(!w.jobs.is_empty(), "gone, and hands are in its pay", &since);
            wrong(w.site.is_some() || w.rents > 0.0 || !w.leases.is_empty(), "gone, and it has ground or rooms", &since);
            wrong(firm.is_some_and(|f| f.works.contains(&id)), "gone, and in its firm's list", &since);
            return out;
        }
        // Its plants.
        let lit = w.lines.iter().any(|l| l.is_lit() && l.count > 0);
        match state {
            WorksState::Rising => wrong(!w.lines.is_empty(), "rising, and a plant of it stands", &since),
            WorksState::Running | WorksState::Slack => {
                wrong(w.lines.is_empty(), "at work, and no plant stands there", &|| format!("{}, {}, coming {}", since(), if w.small { "small" } else { "large" }, coming()));
                wrong(!lit && !w.lines.is_empty(), "at work, and no fire burns there", &|| format!("{}, {}, cold for {} days", since(), if w.lode.is_some() { "a mine" } else { "no mine" }, w.lines.iter().filter_map(|l| l.cold_since()).max().map_or(0, |d| look.day - d)));
            }
            WorksState::Cold | WorksState::Derelict => wrong(lit, "cold, and a fire burns there", &since),
            WorksState::Homes => wrong(!w.lines.is_empty() || !w.coming.is_empty() || !w.later.is_empty(), "flats, and a plant stands or rises in them", &since),
            WorksState::Gone => {}
        }
        for (n, l) in w.lines.iter().enumerate().filter(|(_, l)| !l.is_lit()) {
            let more = || format!("{}, plant {n} cold since day {}", since(), l.cold_since().map_or(0, |d| d.0));
            wrong(l.runs > 0.0, "a cold plant that is said to make something", &|| format!("{}: {} runs a week of {}", more(), l.runs, l.most(look.facts)));
            wrong(l.wished > 0.0, "a cold plant that means to make something", &more);
            wrong(w.mends.iter().any(|m| m.line == n), "a cold plant that is being mended", &more);
        }
        // An empty works.
        if w.is_cold() && state != WorksState::Rising {
            wrong(!w.jobs.is_empty(), "cold, and hands are in its pay", &since);
            wrong(w.posts.iter().any(|p| p.want > 0.0), "cold, and it looks for hands", &since);
            wrong(w.shelves.iter().any(|s| s.need > 0.0), "cold, and it wants stuff", &since);
            wrong(w.lean.is_some() && !self.is_built_on(id), "cold, and coin is kept for its first years", &since);
        }
        wrong(w.asks().is_some() && self.is_built_on(id), "for sale, and its firm is building on", &since);
        wrong(w.asks().is_some() && w.small, "for sale, and it is a row of small shops", &since);
        wrong(w.is_shut() && (!w.coming.is_empty() || self.begun.iter().any(|b| b.works == id)), "shut by hand, and somebody builds for it", &since);
        // Its firm.
        wrong(firm.is_none_or(|f| f.gone.is_some() || !f.works.contains(&id)), "in no firm's list", &since);
        if let Some(f) = firm {
            let gave_up = f.given_up.iter().find(|g| g.0 == id).map(|g| g.1);
            wrong(gave_up.is_some() && !w.stands_empty(), "at work, and its firm has given it up for lost", &since);
            wrong(gave_up.is_none() && w.stands_empty() && w.standing() > 0.0, "empty, and its firm has not given it up", &|| format!("{}, worth {:.0}", since(), w.standing()));
        }
        // The ground.
        if let Some(s) = w.site {
            let site = look.land.sites.get(s);
            // It sees tomorrow morning what was bought today.
            wrong(site.is_none_or(|x| x.gone.is_some_and(|d| d < look.day)), "its ground is no more", &since);
            // While its first plant rises the ground is the builders', until they have heard that they are called off, or it has heard that they give up.
            let builders = site.is_some_and(|x| matches!(x.holder, Party::Project(p) if w.coming.iter().any(|c| c.project == Some(p)) || look.board.projects.get(p).is_some_and(|l| l.for_whom == Party::Works(id) && !l.is_over())));
            wrong(site.is_some_and(|x| x.gone.is_none() && x.holder != Party::Works(id)) && !builders, "its ground is somebody else's", &|| {
                let whose = site.map(|x| x.holder);
                let project = if let Some(Party::Project(p)) = whose { look.board.projects.get(p) } else { None };
                format!("{}: {whose:?} {:?}, coming {}", since(), project.map(|p| (p.state, p.for_whom, p.since.0, &p.what)), coming())
            });
        }
        out
    }
}
