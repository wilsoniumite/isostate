//! Hours: how long it takes to carry a load, and which trade does what.
//!
//! Hauling is worked out and never written down (design page 6). A recipe says what is
//! moved, how far and how high. Carrying it along is hours, by weight, distance and gravity.
//! Raising it is power (`TREATIES.md`, 34): so many kilowatt hours, which bare hands, a horse,
//! a wheel or an engine give, whichever is cheapest where it is done.

use facts::{BuildKind, HAND_KW, Task, raw};
use std::collections::BTreeMap;

base::givens! { pub(crate) GIVENS:
    /// Hours to shift a tonne by one metre on the level: one man with a barrow, and back empty.
    /// Filling it is not in this.
    ALONG = 0.0128, "hours for a tonne and a metre", ReadBefore, "W. J. M. Rankine, A Manual of Civil Engineering (1862), art. 194, p. 337: a man wheels a tonne of earth over a stage of 33.5 m and comes back in 0.43 h. Gillespie 1853 has 9.3 to 11.9 h a tonne and kilometre";
    /// Of the power put into raising a load, the share that is in the load at the top. The rest
    /// raises rope and cage, or whoever climbs with the hod, and is rubbed off.
    HOIST = 0.5, "share", Chosen, "between a man at a winch, who keeps nearly nine tenths of it by Rankine's tables, and a winding engine of 45 kW for 50 t an hour up 100 m, which keeps three; from memory";
    /// Hours to heave a tonne up by one metre with arms and a shovel, where there is no tackle:
    /// from the ground onto a cart.
    UP = 0.085, "hours for a tonne and a metre up", Unchecked, "Rankine's tables of the work of men, from memory: 9.81 kJ over the root of 220 times 60, a man at a winch and one who climbs a ladder with a hod";
}

pub(crate) const TASKS: [Task; 5] = [Task::Hauling, Task::Tending, Task::Clerking, Task::Judging, Task::BeingThere];

/// Hours by who does them and what they do.
pub(crate) type Crew = BTreeMap<(String, Task), f64>;

pub(crate) struct Hands {
    pub gravity: f64,
    /// Who does a task when nobody is named.
    usual: BTreeMap<Task, String>,
    can: BTreeMap<String, BTreeMap<Task, f64>>,
    /// Tonnes of hand tools that each trade uses up in an hour.
    kit: BTreeMap<String, f64>,
}

impl Hands {
    pub fn new(trades: &[raw::Trade], gravity: f64) -> Hands {
        // Of several that would do, whoever learns it soonest.
        let soonest = |list: Vec<&raw::Trade>| -> Option<String> {
            let years = |t: &raw::Trade| t.school_years + t.work_years;
            list.into_iter().min_by(|a, b| years(a).total_cmp(&years(b)).then_with(|| a.key.cmp(&b.key))).map(|t| t.key.clone())
        };
        let mut usual = BTreeMap::new();
        for task in TASKS {
            let named = soonest(trades.iter().filter(|t| t.usual_for.contains(&task)).collect());
            let able = || soonest(trades.iter().filter(|t| t.does.get(&task).is_some_and(|d| *d > 0.0)).collect());
            if let Some(key) = named.or_else(able) {
                usual.insert(task, key);
            }
        }
        let can = trades.iter().map(|t| (t.key.clone(), t.does.clone())).collect();
        let kit = trades.iter().map(|t| (t.key.clone(), t.kit_g_h * 1e-6)).collect();
        Hands { gravity, usual, can, kit }
    }

    /// Tasks that nobody at all can do. Their hours would be lost without a word.
    pub fn undone(&self) -> Vec<Task> {
        TASKS.into_iter().filter(|t| !self.usual.contains_key(t)).collect()
    }

    /// The craft a recipe names does the tending and the judging, as far as it can. It
    /// also does the being there and the writing, if that is what it is best at: a teacher
    /// is there for the pupils, and no servant in the teacher's place. Hauling falls to
    /// whoever usually does it, so that no smith is paid for carrying coal. That holds in a
    /// mine too: its machines are named way by way, and those that stand at the miner's trade
    /// are for tunnels ([`Hands::building`]). They would otherwise dig coal and clay as well.
    pub fn who(&self, task: Task, craft: Option<&str>) -> Option<&str> {
        let own = craft.and_then(|key| self.can.get_key_value(key)).and_then(|(key, _)| {
            let takes_it = match task {
                Task::Tending | Task::Judging => self.skill(key, task) > 0.0,
                Task::Clerking | Task::BeingThere => self.best_at(key, task),
                Task::Hauling => false,
            };
            takes_it.then_some(key.as_str())
        });
        own.or_else(|| self.usual.get(&task).map(String::as_str))
    }

    /// How well a trade does a task, beside its own best work.
    pub fn skill(&self, trade: &str, task: Task) -> f64 {
        self.can.get(trade).and_then(|does| does.get(&task)).copied().unwrap_or(0.0)
    }

    /// Is this the work a trade does best?
    fn best_at(&self, trade: &str, task: Task) -> bool {
        let good_at = self.skill(trade, task);
        good_at > 0.0 && self.can.get(trade).is_some_and(|does| does.values().all(|other| good_at >= *other))
    }

    /// Tonnes of hand tools that a crew uses up. In a pit whoever hauls is the hewer ([`Hands::who`]), and it is his pick that is blunt.
    pub fn kit(&self, crew: &Crew, craft: Option<&str>, digs: bool) -> f64 {
        let of = |trade: &str| self.kit.get(trade).copied().unwrap_or(0.0);
        crew.iter().map(|((trade, task), hours)| hours * if digs && *task == Task::Hauling { craft.map_or_else(|| of(trade), of) } else { of(trade) }).sum()
    }

    /// Hours of one pair of hands to carry a load along the ground.
    fn carries(&self, load: &raw::Shift) -> f64 {
        load.tonnes * self.gravity * load.along_m * ALONG.value
    }

    /// Kilowatt hours to raise loads: weight times height, and what is lost on the way.
    pub fn lifts(&self, moves: &[raw::Shift]) -> f64 {
        /// Metres a second squared, and kilojoules in a kilowatt hour.
        const EARTH_G: f64 = 9.81;
        const KJ_KWH: f64 = 3600.0;
        moves.iter().map(|m| m.tonnes * m.up_m).sum::<f64>() * EARTH_G * self.gravity / KJ_KWH / HOIST.value
    }

    /// Hours of bare hands at a crank or a windlass, where there is nothing else to turn it.
    pub fn crank(&self, to: &mut Crew, kwh: f64) {
        if kwh > 0.0 && let Some(trade) = self.who(Task::Hauling, None) {
            *to.entry((trade.to_string(), Task::Hauling)).or_default() += kwh / HAND_KW.value;
        }
    }

    pub fn hours(&self, work: &raw::Work, moves: &[raw::Shift], craft: Option<&str>) -> Crew {
        let carried: f64 = moves.iter().map(|m| self.carries(m)).sum();
        let mut crew = Crew::new();
        for (task, hours) in [
            (Task::Hauling, work.hauling + carried),
            (Task::Tending, work.tending),
            (Task::Clerking, work.clerking),
            (Task::Judging, work.judging),
            (Task::BeingThere, work.being_there),
        ] {
            if hours > 0.0 && let Some(trade) = self.who(task, craft) {
                *crew.entry((trade.to_string(), task)).or_default() += hours;
            }
        }
        crew
    }

    /// Hours of putting up a build or a part of it. A piece of a way is dug by the craft it
    /// names, if hauling is what that craft is best at: a tunnel is the miner's from the
    /// first barrow to the last, and drills, diggers and borers find him there.
    pub fn building(&self, work: &raw::Work, build: &raw::Build) -> Crew {
        let craft = build.craft.as_deref();
        let mut crew = self.hours(work, &[], craft);
        let digs = craft.filter(|key| build.kind == BuildKind::WayPiece && self.best_at(key, Task::Hauling));
        if let Some(own) = digs && let Some(usual) = self.who(Task::Hauling, craft) {
            let hours = crew.remove(&(usual.to_string(), Task::Hauling)).unwrap_or(0.0);
            if hours > 0.0 {
                *crew.entry((own.to_string(), Task::Hauling)).or_default() += hours;
            }
        }
        crew
    }

    /// Hours for a thing asked for by property. The ask cannot know who will make it: a
    /// wall is a mason's in one build and a carpenter's in another, a boiler is a fitter's.
    /// So the tending and the judging stay without a name until [`Hands::give`].
    pub fn unnamed_hours(&self, work: &raw::Work, moves: &[raw::Shift]) -> Crew {
        let named = self.hours(work, moves, None);
        let mut crew = Crew::new();
        for ((trade, task), hours) in named {
            let trade = if matches!(task, Task::Tending | Task::Judging) { String::new() } else { trade };
            *crew.entry((trade, task)).or_default() += hours;
        }
        crew
    }

    /// Adds so many times one crew to another. Hours without a name go to the craft of
    /// whoever asked.
    pub fn give(&self, to: &mut Crew, from: &Crew, times: f64, craft: Option<&str>) {
        for ((trade, task), hours) in from {
            let who = if trade.is_empty() { self.who(*task, craft).unwrap_or_default() } else { trade.as_str() };
            *to.entry((who.to_string(), *task)).or_default() += hours * times;
        }
    }
}

/// Adds so many times one crew to another.
pub(crate) fn add_crew(to: &mut Crew, from: &Crew, times: f64) {
    for (who, hours) in from {
        *to.entry(who.clone()).or_default() += hours * times;
    }
}
