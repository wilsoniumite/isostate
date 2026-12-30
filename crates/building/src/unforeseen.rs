//! What nobody knew when a line, a mine or a large works was drawn up.
//!
//! Whoever plans such a thing walks over the ground and reckons, and is wrong. The bank slips,
//! there is quicksand under the hill, the shaft fills with water, fences and drains were
//! forgotten. How wrong he is, is drawn once for each builder and plan. Nobody is told: not the
//! owners, not the lender, not the card. It comes out piece by piece while the work goes on, each
//! piece with its reason, and then the bill grows. So works stand half finished whose owners had
//! put together all they thought it would take.
//!
//! What keeps it from ruining every venture for ever:
//!
//! * a line of a sort that has been laid here before is reckoned better, and best by those who laid
//!   it; and so is one planned by people who know how rock lies and how to bore for it;
//! * everybody remembers for some years what the last ones came to ([`board::CameTo`]). Whoever
//!   asks for coin has to show that his would pay at such a bill too. By and by they forget.

use crate::bill::Stage;
use crate::project::Project;
use crate::{Building, given, prices};
use base::*;
use board::{CameTo, Happening, Look, ProjectWhat, Thing, Tray, What, WorkSort};
use judging::Risked;
use serde::{Deserialize, Serialize};

/// Something in the work that its plan knows nothing of.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Hidden {
    pub stage: u32,
    /// How much of the stage, as it was drawn, is done when it is met.
    pub at: f64,
    /// By how much of the stage as it was drawn the work grows.
    pub more: f64,
    /// Pounds for that at the prices on the day it was drawn, so that it can be held beside what the
    /// whole was thought to cost.
    pub coin: f64,
    pub what: Trouble,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Trouble { Slip, Rock, Water, SoftGround, Footing, Forgotten, Altered }

impl Trouble {
    pub fn said(self) -> Said {
        Said::new(match self {
            Trouble::Slip => "building.trouble.slip",
            Trouble::Rock => "building.trouble.rock",
            Trouble::Water => "building.trouble.water",
            Trouble::SoftGround => "building.trouble.soft_ground",
            Trouble::Footing => "building.trouble.footing",
            Trouble::Forgotten => "building.trouble.forgotten",
            Trouble::Altered => "building.trouble.altered",
        })
    }

    /// What can go wrong in a part of the work.
    fn of(stage: &str, line: bool) -> &'static [Trouble] {
        match stage {
            "earth" => &[Trouble::Slip, Trouble::Rock, Trouble::Water, Trouble::SoftGround],
            "shaft" => &[Trouble::Water, Trouble::Water, Trouble::Rock, Trouble::SoftGround],
            "over and under" => &[Trouble::Water, Trouble::Footing, Trouble::Rock],
            _ if line => &[Trouble::Forgotten, Trouble::SoftGround],
            _ => &[Trouble::Footing, Trouble::Altered, Trouble::Forgotten],
        }
    }
}

/// What came to light, for the card.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct CameOut { pub day: Day, pub what: Trouble, pub coin: Coin }

/// One project's own.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Unforeseen {
    /// What it is one of, if its bill can go far wrong.
    pub sort: Option<WorkSort>,
    /// How much of the usual error is left to whoever planned this, 0 for what is routine.
    pub unsure: f64,
    drawn: bool,
    /// Never shown to anybody.
    hidden: Vec<Hidden>,
    /// Pounds that it was thought to cost when the first spade went in; and all that came to light
    /// since.
    pub thought: f64,
    pub came_out: Vec<CameOut>,
}

/// What is told of one sort of work, by how often it went how wrong. The same sum as for coin that was lent
/// ([`judging::expects_to_lose`]), with bills in the place of pounds: so many of them were trusted, a large
/// one for more than one ([`Project::weight`]), and by so many of them they were too small.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct Memory {
    went: Risked,
    /// Ever finished. That does not fade: somebody has it in his hands.
    built: u32,
}

impl Memory {
    /// How many times its bill one comes to. A bill of which nobody has heard anything is believed, and that belief
    /// weighs as much as one work that came to what was thought: so the first after a bad one is believed a little.
    fn times(&self, day: Day, talked_of: f64) -> f64 { 1.0 + self.went.expects(day, talked_of, 0.0, 1.0) }
}

/// Of which sort is this, if it is one whose bill can go far wrong? Founders ask the same of a plant
/// before they begin one.
fn sort_of(look: &Look, town: TownId, what: &ProjectWhat, bill: f64) -> Option<WorkSort> {
    let years = cost::years_work(look, town, bill);
    match what {
        // Where it lies already everybody has seen the ground, and below a year's work a road is the way to
        // a gate.
        ProjectWhat::Way { line, .. } => (!line.in_place && years >= 1.0).then_some(WorkSort::Way(line.kind)),
        ProjectWhat::Plant { build, deep_m, onto, .. } => cost::unsure_plant(look, town, *build, *deep_m as f64, onto.is_none(), bill),
        ProjectWhat::Public { .. } | ProjectWhat::Dam { .. } => (years >= cost::LARGE).then_some(WorkSort::Works),
        ProjectWhat::Homes { .. } | ProjectWhat::Farmhouse { .. } | ProjectWhat::Ground { .. } | ProjectWhat::Net { .. } | ProjectWhat::Bore { .. } => None,
    }
}

impl Stage {
    /// Pounds for all of it at the prices of today, as far as anybody knows them.
    pub fn coin(&self, look: &Look, town: TownId) -> f64 {
        let goods: f64 = self.goods.iter().chain(&self.wear).map(|(g, n)| prices::good(look, town, *g).unwrap_or(0.0) * n).sum();
        goods + self.hours.iter().map(|(t, h)| prices::wage(look, town, *t) * h).sum::<f64>()
    }

    /// There is more of it than was drawn, by so much of what was drawn. What has been done stays done.
    pub fn grow(&mut self, more: f64) {
        let by = (1.0 + self.more + more) / (1.0 + self.more);
        for list in [&mut self.goods, &mut self.wear] { list.iter_mut().for_each(|g| g.1 *= by); }
        for list in [&mut self.hours, &mut self.by_hand] { list.iter_mut().for_each(|h| h.1 *= by); }
        self.weeks *= by;
        self.done /= by;
        self.more += more;
    }
}

impl Building {
    /// Of which sort this is, and how unsure whoever begins it is of its bill, beside somebody who begins the
    /// first of that sort. Nought for what is built every day.
    pub(crate) fn unsure(&self, look: &Look, p: &Project) -> (Option<WorkSort>, f64) {
        let Some(sort) = sort_of(look, p.town, &p.plan.what, p.bill) else { return (None, 0.0) };
        let there = self.memory.get(&sort).map_or(0, |m| m.built) as f64;
        // The same people do not dig the same hole twice. A shed teaches nobody how to build a mill.
        let own = self.finished_by(p.plan.for_whom, sort) as f64;
        let practised = maths::pow(1.0 + there + own * look.given(&given::OWN_LINES), -look.given(&given::PRACTISED));
        let of = match sort { WorkSort::Way(_) => "ways", WorkSort::Mine => "mines", WorkSort::Works => "works" };
        let known = look.board.effects.times(Some(p.town), "plan.error", Some(of));
        let seen = if sort == WorkSort::Works { look.given(&given::MILLS_SURER) } else { 1.0 };
        (Some(sort), practised * known * seen)
    }

    /// How many of a sort somebody has had built. Nobody goes through the accounts for it: after forty years there are seventy-six thousand of them, and they were all read for each new plan.
    fn finished_by(&self, who: Party, sort: WorkSort) -> u32 {
        let all = self.finished.get_or_init(|| {
            let mut all = std::collections::BTreeMap::new();
            for a in self.past.values().filter(|a| a.state == board::ProjectState::Finished) { if let Some(sort) = a.sort { *all.entry((a.for_whom, sort)).or_default() += 1; } }
            all
        });
        all.get(&(who, sort)).copied().unwrap_or(0)
    }

    /// It has ended, one way or the other, and people talk of what it came to: of how much more there
    /// was to do than anybody had thought. That bricks have become dearer meanwhile everybody knows
    /// without it. Of a large one they talk more than of a small one.
    pub(crate) fn talked_of(&mut self, look: &Look, p: &Project, finished: bool) {
        let u = &p.unforeseen;
        if u.thought <= 0.0 { return; }
        let Some(sort) = u.sort else { return };
        let (mut came, mut drawn) = (0.0, 0.0);
        for s in &p.stages {
            let coin = s.coin(look, p.town);
            came += coin;
            drawn += coin / (1.0 + s.more);
        }
        let mut times = if drawn > 0.0 { came / drawn } else { 1.0 };
        // Whoever owned a part of it has lost all he put in.
        if !finished { times += look.given(&given::LOST_COUNTS); }
        let much = p.weight(look) as f64;
        let m = self.memory.entry(sort).or_default();
        m.went.adds(look.day, look.given(&given::TALKED_OF), much, (times - 1.0).max(0.0) * much);
        if finished { m.built += 1; }
    }

    /// For the board: what everybody expects a bill of each sort to come to.
    pub(crate) fn tell_what_came(&self, day: Day, talked_of: f64) -> Vec<CameTo> {
        self.memory.iter().map(|(sort, m)| CameTo { sort: *sort, times: m.times(day, talked_of) as f32, built: m.built }).collect()
    }
}

impl Project {
    /// The first spade goes in. What it was thought to cost is written down, and what it will
    /// really take is drawn, once and for nobody to see.
    pub(crate) fn draw_hidden(&mut self, look: &Look) {
        if std::mem::replace(&mut self.unforeseen.drawn, true) { return; }
        self.unforeseen.thought = self.bill;
        let unsure = self.unforeseen.unsure;
        if unsure <= 0.0 { return; }
        let luck = look.chance.who(self.key).why("what it will really take");
        let error = (maths::ln(look.given(&given::COMES_TO).max(1.0)) + luck.bell() * look.given(&given::COMES_TO_SPREAD)) * unsure;
        let over = maths::exp(error) - 1.0;
        if over < 0.01 { return; }
        let line = matches!(self.plan.what, ProjectWhat::Way { .. });
        // Most of it lies in the ground, where nobody could look.
        let costs: Vec<f64> = self.stages.iter().map(|s| s.coin(look, self.town).max(1e-6)).collect();
        let risky = |s: &Stage| if matches!(s.name.as_str(), "earth" | "shaft" | "over and under") { 1.0 } else { look.given(&given::SEEN_ABOVE) };
        let all: f64 = costs.iter().sum();
        let weighed: f64 = self.stages.iter().zip(&costs).map(|(s, c)| c * risky(s)).sum();
        for (i, (s, c)) in self.stages.iter().zip(&costs).enumerate() {
            let luck = luck.nth(i as i64);
            let more = over * all / weighed.max(1e-6) * risky(s);
            // A large part has more places in which something can be wrong.
            let many = if c / all > 0.15 { 1 + luck.below(3) as i64 } else { 1 };
            let parts: Vec<f64> = (0..many).map(|n| luck.nth(10 + n).between(0.3, 1.0)).collect();
            let sum: f64 = parts.iter().sum();
            let can = Trouble::of(&s.name, line);
            for (n, part) in parts.iter().enumerate() {
                let n = n as i64;
                self.unforeseen.hidden.push(Hidden {
                    stage: i as u32,
                    at: (n as f64 + luck.nth(20 + n).between(0.1, 0.95)) / many as f64,
                    more: more * part / sum,
                    coin: more * part / sum * c,
                    what: can[luck.nth(30 + n).below(can.len() as u64) as usize],
                });
            }
        }
    }

    /// The work has come to where something was wrong: now everybody knows.
    pub(crate) fn meets_hidden(&mut self, look: &Look, tray: &mut Tray) {
        let mut i = 0;
        while let Some(h) = self.unforeseen.hidden.get(i).copied() {
            let Some(s) = self.stages.get(h.stage as usize) else { i += 1; continue };
            if s.done * (1.0 + s.more) < h.at && !s.is_done() { i += 1; continue; }
            self.unforeseen.hidden.remove(i);
            let today = s.coin(look, self.town) / (1.0 + s.more) * h.more;
            self.stages.change()[h.stage as usize].grow(h.more);
            self.bill += today;
            self.fresh = true;
            let coin = Coin::from_f64(h.coin);
            self.unforeseen.came_out.push(CameOut { day: look.day, what: h.what, coin });
            // What is hardly to be seen in the bill is no news.
            let part = h.coin / self.unforeseen.thought.max(1.0);
            if part < 0.03 { continue; }
            let mut of = vec![Thing::Project(self.id), Thing::Town(self.town)];
            if let Party::Project(c) = self.plan.for_whom { of.push(Thing::Project(c)); }
            tray.tell(Happening {
                day: look.day,
                what: What::CostsMore,
                of,
                at: self.at(look),
                said: Said::new("building.told.costs_more").with(self.what_arg()).with(Arg::Town(self.town)).with(Arg::Coin(coin)).with(Arg::Coin(Coin::from_f64(self.unforeseen.thought))),
                because: Some(h.what.said()),
                weight: self.weight(look) * (part * 4.0).min(1.0) as f32,
            });
        }
    }
}
