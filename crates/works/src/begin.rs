//! From a sum on paper to a plant that rises.
//!
//! A new works needs a purse before anybody can put coin into it, and a call to the
//! builders before anything stands. So a founding takes some weeks. The purses are opened;
//! then the firm lays out a list, on which it says what it means to build and what that
//! should bring, and whoever in the town would come in on it pays and has his parts. When
//! there is enough by the day the list closes, the plan goes to `building` with what the
//! owners put up, and the rest is borrowed there. When there is not, everybody has his coin
//! back. Nobody's savings are touched by a founder: each group decides for itself
//! (TREATIES.md, 20).

use crate::demand::buyers;
use crate::given::*;
use crate::memory::*;
use crate::prospect::*;
use crate::found::{self, Found, Whose};
use crate::{Works, names, prospect, road, tag, water};
use base::*;
use board::{Call, Happening, Look, Plan, Power, ProjectWhat, SentBy, Thing, Tray, What, WorksState};
use books::{BookAct, Deal, Terms, Why};
use judging::{Lived, Temper};
use market::Habit;
use serde::{Deserialize, Serialize};

/// Somebody who has paid in.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Backer {
    pub who: Party,
    pub purse: PurseId,
    pub paid: Coin,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Stage {
    /// Purses are being opened, or the firm has another list out.
    Opening,
    /// The list lies open until this day.
    Gathering(Day),
    /// The coin is there, and the mines that it needs are being dug. Nobody builds the furnace before he has the ore: when they stand it is seen whether it still pays.
    ///
    /// As long as both were begun on one day, with a third of the coin for each and the rest to be borrowed, the furnace stood after a season and the mine after years or never: of 76 mines that somebody had begun for himself in the years
    /// after 1836 twenty were open a year and a half later, and what stood above the others bought at the market's price what it had been reckoned to have for a tenth of it. The ten largest plans of those years ended so.
    Digs,
}

/// Whose coin a plan counts on.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct Means {
    /// What the firm itself puts up.
    pub own: Coin,
    /// Another firm that goes in with it, and with how much.
    pub partner: Option<(FirmId, Coin)>,
    /// What the people of the place are asked for.
    pub asks: Coin,
    /// It is to be somebody's own small shop, and only he is asked.
    pub whose: Option<GroupId>,
}

impl Means {
    /// What is to come from outside the firm.
    pub fn others(&self) -> Coin { self.asks + self.partner.map_or(Coin::NONE, |p| p.1) }
}

/// A plan between the sum and the builders.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Founding {
    pub works: WorksId,
    pub firm: FirmId,
    pub prospect: Box<Prospect>,
    pub next: Option<Box<Prospect>>,
    pub means: Means,
    /// Parts of the firm for all that others put in, and who has done so.
    pub parts: u32,
    pub backers: Vec<Backer>,
    pub stage: Stage,
    pub since: Day,
    pub new_works: bool,
    /// Mines that are founded along with it.
    pub mines: Vec<(WorksId, Before)>,
    /// It is to take the place of an older way.
    pub change: bool,
}

/// A step that is to be built on the same ground as soon as that is staked.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Later {
    pub step: Before,
    pub own: Coin,
    /// Its part of what the whole plan earns.
    pub a_year: ByYear<Coin>,
}

/// So many of those who opened a shop in a row does its card remember.
const JOINED: usize = 6;
/// Days after which a plan is dropped whose purses were never opened.
const NEVER_BEGUN: i32 = 120;

impl Works {
    /// Somebody has decided. Whoever had the same thought in the same place today is told
    /// so at the notary's, and goes home.
    pub(crate) fn begin(&mut self, found: Found, look: &Look, tray: &mut Tray) {
        let Found { founder, temper, mut best, next } = found;
        best.by = match founder.whose { Whose::Group(id) => Party::Group(id), Whose::Firm(id) => Party::Firm(id) };
        if self.begun.iter().any(|b| b.since == look.day && b.prospect.good == best.good && b.prospect.town == best.town) { return; }
        let needs = best.own(look).max(if best.buys.is_some() { best.outlay() } else { 0.0 });
        // Two plans of one firm on one day would count the same coin. What people would put in
        // was weighed with the plan.
        if matches!(founder.whose, Whose::Firm(_)) && needs > found::could_raise(look, &founder, self).0 * 1.05 { return; }

        // An old works that is bought, small ones joined by one more, or something new.
        // Pits a walk away on the same bed are another row.
        let lies = best.lode.map(|l| (l.bed, best.at, look.given(&MINE_REACH)));
        let there = best.buys.or_else(|| (best.hands < look.given(&SEEN_FROM)).then(|| self.small_in(best.town, best.good, lies)).flatten());
        // Whoever joins a row of pits digs beside it, and not where he had looked for a place.
        if best.buys.is_none()
            && let Some(site) = there.and_then(|id| self.works[id].site)
            && !prospect::wider(look, &mut best, site)
        {
            return;
        }
        let firm = match (founder.whose, there, best.buys) {
            // Whoever buys does it for a firm of their own.
            (Whose::Firm(id), _, _) if there.is_none() || best.buys.is_some() => id,
            (_, Some(works), None) => self.works[works].firm,
            _ => self.new_firm(founder.town, founder.key, temper, look, tray),
        };
        let works = match there {
            Some(id) => id,
            None => self.new_works(firm, best.town, best.good, best.at, best.hands < look.given(&SEEN_FROM), founder.key, temper.habit, look, tray),
        };
        let needs = Coin::from_f64(needs);
        let means = match founder.whose {
            Whose::Firm(id) if id == firm => Means { own: needs, ..Means::default() },
            Whose::Firm(id) => Means { partner: Some((id, needs)), ..Means::default() },
            // Whoever had the thought is asked like everybody else, and is likely to say yes. For a small shop it is his thought and his coin, and what
            // he lacks he borrows; so are the hands at the bench.
            Whose::Group(by) => Means { asks: needs, whose: best.is_small(look).then_some(by), ..Means::default() },
        };
        self.start(works, firm, best, next, means, there.is_none(), false, look, tray);
    }

    /// Puts a plan on its way: for a works that is new, or for one that stands.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn start(&mut self, works: WorksId, firm: FirmId, mut p: Prospect, next: Option<Prospect>, means: Means, new_works: bool, change: bool, look: &Look, tray: &mut Tray) {
        if p.by == Party::Nobody { p.by = Party::Firm(firm); }
        let w = &mut self.works[works];
        if new_works {
            w.lode = p.lode;
            w.told = Some(Box::new(told(&p, next.as_ref(), look)));
            w.origin = Some(p.origin(look.day));
            if w.has_ground() { w.road = road::look_up(look, p.at, p.town, p.good); }
        }
        // The founder counted on the river, so the works has it: one of the many small mills of
        // a town as much as a mill with a leat of its own.
        if p.power == Power::Water && w.river.is_none() {
            w.river = if w.has_ground() { water::river(look, p.at, look.given(&LEAT)) } else { water::streams_of(look, p.town, 1) };
        }
        w.touched = look.day;
        if new_works {
            // A new works is built as its founder has it in mind, with every machine he has heard
            // of. The rest of its life it comes to new things as others do.
            let new: Vec<IdeaId> = look.facts.helpers.iter().filter(|h| crate::sums::known(look, p.town, &h.knows)).filter_map(|h| cost::newest(look.facts, &h.knows)).filter(|i| !p.without.contains(i)).collect();
            for idea in new { w.takes_up(look, idea, 1.0); }
        }
        for (recipe, build) in p.before.iter().map(|b| (b.recipe, b.build)).chain([(p.recipe, p.build)]) {
            if let Some(idea) = cost::newest(look.facts, &crate::taking::ideas_of(look, recipe, Some(build))) { if w.takes_to(look, &[idea]) <= 0.0 { w.takes_up(look, idea, 1.0); } }
        }
        if p.buys.is_none() || p.refits {
            // From this evening on everybody who looks about counts it.
            w.coming.push(Coming { recipe: p.recipe, build: p.build, size: p.size, since: look.day, project: None, edge: p.plot.as_ref().map(|x| x.edge.clone()), change, rooms: 0.0, halted: false });
        }
        if new_works { self.name_mine(works, look); }
        let (mines, inside): (Vec<Before>, Vec<Before>) = std::mem::take(&mut p.before).into_iter().partition(|b| b.lode.is_some());
        for step in &inside {
            self.works[works].coming.push(Coming { recipe: step.recipe, build: step.build, size: step.size, since: look.day, project: None, edge: None, change: false, rooms: 0.0, halted: false });
        }
        p.before = inside;
        let mines = mines
            .into_iter()
            .enumerate()
            .map(|(n, step)| {
                let key = self.works[works].key.and(77 + n as u64);
                let small = step.hands < look.given(&SEEN_FROM);
                let mind = self.works[works].mind;
                let id = self.new_works(firm, step.town, step.good, step.at, small, key, mind, look, tray);
                let m = &mut self.works[id];
                m.lode = step.lode;
                if m.has_ground() { m.road = road::look_up(look, step.at, step.town, step.good); }
                m.coming.push(Coming { recipe: step.recipe, build: step.build, size: step.size, since: look.day, project: None, edge: None, change: false, rooms: 0.0, halted: false });
                self.name_mine(id, look);
                (id, step)
            })
            .collect();
        // What a firm has promised it does not share out meanwhile.
        self.firms[firm].pledged += means.own;
        if let Some((id, coin)) = means.partner { self.firms[id].pledged += coin; }
        self.begun.push(Founding {
            works,
            firm,
            prospect: Box::new(p),
            next: next.map(Box::new),
            means,
            parts: 0,
            backers: Vec::new(),
            stage: Stage::Opening,
            since: look.day,
            new_works,
            mines,
            change,
        });
    }

    /// Lays out the list, once there is a purse to pay into. What comes in is known by the
    /// firm it comes to, so a firm has one list out at a time.
    fn gather(&mut self, at: usize, look: &Look, tray: &mut Tray) {
        let b = &self.begun[at];
        let firm = b.firm;
        let Some(purse) = self.firms[firm].purse else { return };
        if self.works[b.works].purse.is_none() || b.mines.iter().any(|m| self.works[m.0].purse.is_none()) { return; }
        if self.begun.iter().any(|o| o.firm == firm && matches!(o.stage, Stage::Gathering(_))) { return; }
        let others = b.means.others();
        let parts = self.parts_for(firm, others.to_f64(), b.means.whose.map(|_| b.prospect.size), look);
        let until = look.day + look.given(&LIST_OPEN) as i32;
        let b = &mut self.begun[at];
        b.parts = parts;
        b.stage = Stage::Gathering(until);
        if let Some((id, coin)) = b.means.partner
            && let Some(from) = self.firms[id].purse
        {
            tray.book(Party::Firm(id), 0, BookAct::Pay { from, to: purse, most: coin, why: Why::Founded });
        }
        if b.means.asks.is_some() {
            let p = &b.prospect;
            let home = self.firms[firm].home;
            // A shop for one family is offered to that family, where it lives. The firm of the row that it joins may sit in another town, and there nobody would tell it.
            let lists = match b.means.whose {
                Some(by) => vec![(look.board.groups[by].town, b.means.asks.to_f64())],
                None => crate::found::where_from(look, home, b.means.asks.to_f64(), p.back),
            };
            for (town, coin) in lists {
                let of_them = (parts as f64 * coin / others.to_f64().max(1e-9)).max(1.0) as u32;
                tray.call(Call::Stake {
                    by: Party::Firm(firm),
                    purse,
                    town,
                    coin: Coin::from_f64(coin),
                    earns: p.back,
                    parts: of_them,
                    until,
                    why: p.why(if b.new_works { "works.why.founded" } else { "works.why.grows" }),
                    gains: None,
                    whose: b.means.whose,
                });
            }
        }
    }

    /// How many parts of a firm are to be had for so much coin. What the older owners have is
    /// worth what the firm was worth before, less what it owes, so they lose nothing by it and whoever comes in pays for none
    /// of what its lenders have in it.
    pub(crate) fn parts_for(&self, firm: FirmId, coin: f64, joins: Option<f64>, look: &Look) -> u32 {
        let f = &self.firms[firm];
        let has: u32 = look.books.owners(Party::Firm(firm)).iter().map(|o| o.3).sum();
        // Whoever joins a row of small shops with one of his own has as large a part in the row as any other there.
        if let Some(size) = joins && has > 0 {
            let small = || f.works.iter().map(|w| &self.works[*w]).filter(|w| w.small).flat_map(|w| &w.lines).filter(|l| l.cold.is_none());
            let (shops, all) = small().fold((0u32, 0.0), |s, l| (s.0 + l.count, s.1 + l.size));
            if shops > 0 { return judging::parts_for(has, shops, size * shops as f64 / all.max(1e-9)); }
        }
        let stands = f.works.iter().map(|w| self.works[*w].standing()).sum::<f64>().max(f.worth);
        if has == 0 || stands <= 0.0 { 1000 } else { (has as f64 * coin / (stands - f.owes).max(1e-9)).clamp(1.0, 1.0e6) as u32 }
    }

    /// Somebody has paid into a firm that has a list out.
    pub(crate) fn paid_in(&mut self, firm: FirmId, from: Party, coin: Coin, look: &Look, tray: &mut Tray) {
        let Some(at) = self.begun.iter().position(|b| b.firm == firm && matches!(b.stage, Stage::Gathering(_))) else { return };
        let Some(theirs) = look.books.purses_of(from).first().copied() else { return };
        let b = &mut self.begun[at];
        match b.backers.iter_mut().find(|x| x.who == from) {
            Some(x) => x.paid += coin,
            None => b.backers.push(Backer { who: from, purse: theirs, paid: coin }),
        }
        let parts = (b.parts as f64 * coin.to_f64() / b.means.others().to_f64().max(1e-9)) as u32;
        self.firms[firm].pledged += coin;
        // People write down their own parts. For a firm that goes in with another it is done
        // here.
        if let Party::Firm(id) = from
            && let Some(purse) = self.firms[firm].purse
        {
            let f = &mut self.firms[id];
            f.pledged = (f.pledged - coin).at_least_none();
            let key = self.firms[firm].key.and(look.day.0 as i64 as u64).and(id.0 as u64);
            if parts > 0 { tray.book(Party::Firm(firm), 0, BookAct::Agree(own_deal(key, Party::Firm(firm), purse, from, theirs, parts, look.day))); }
        }
    }

    /// Looks after plans that wait for something, once a day.
    pub(crate) fn go_on(&mut self, look: &Look, tray: &mut Tray) {
        for at in (0..self.begun.len()).rev() {
            // One plan that comes to nothing can take another with it.
            let Some(b) = self.begun.get(at) else { continue };
            let had: Coin = b.backers.iter().map(|x| x.paid).sum();
            let (own, others) = (b.means.own.to_f64(), b.means.others().to_f64());
            let (stage, since) = (b.stage, b.since);
            let goes = match stage {
                Stage::Opening if look.day - since > NEVER_BEGUN => Some(false),
                Stage::Opening => {
                    self.gather(at, look, tray);
                    None
                }
                // But for what rounding leaves over.
                Stage::Gathering(_) if had.to_f64() >= others * 0.999 => Some(true),
                Stage::Gathering(until) if look.day >= until => Some(own + had.to_f64() >= (own + others) * look.given(&PROMISED)),
                Stage::Gathering(_) => None,
                Stage::Digs => {
                    let state = |m: &(WorksId, Before)| &self.works[m.0];
                    if b.mines.iter().any(|m| state(m).state == WorksState::Gone) { Some(false) } else { b.mines.iter().all(|m| state(m).stands()).then_some(true) }
                }
            };
            match goes {
                Some(true) if stage == Stage::Digs => {
                    let b = self.begun.remove(at);
                    self.build_above(b, look, tray);
                }
                Some(true) => {
                    let b = self.begun.remove(at);
                    self.go_ahead(b, had, look, tray);
                }
                Some(false) => {
                    let b = self.begun.remove(at);
                    self.abandon(b, look, tray);
                }
                None => {}
            }
        }
    }

    /// There is enough. What is still missing is borrowed.
    fn go_ahead(&mut self, b: Founding, had: Coin, look: &Look, tray: &mut Tray) {
        crate::unmade::note(look, b.prospect.town, b.prospect.good, Some(b.prospect.recipe), "coin came in", [(b.means.own + b.means.others()).to_f64(), (had + b.means.own).to_f64()]);
        let gone = b.prospect.buys.is_some() && self.works[b.works].for_sale.is_none();
        let Some(from) = self.firms[b.firm].purse.filter(|_| !gone) else {
            // Somebody else was quicker.
            return self.abandon(b, look, tray);
        };
        let had = had + b.means.own;
        let f = &mut self.firms[b.firm];
        f.pledged = (f.pledged - had).at_least_none();
        let home = f.home;
        if b.new_works && !self.works[b.works].small && self.firms[b.firm].works.len() == 1 {
            let of = vec![Thing::Firm(b.firm), Thing::Works(b.works), Thing::Town(home), Thing::Good(b.prospect.good)];
            let said = Said::new("works.firm_founded").with(Arg::Firm(b.firm)).with(Arg::Town(home)).with(Arg::Good(b.prospect.good));
            tray.tell(Happening { day: look.day, what: What::FirmFounded, of, at: Some(b.prospect.at), said, because: Some(b.prospect.why("works.why.founded")), weight: weight(b.prospect.hands) });
        }
        if !b.new_works && self.works[b.works].small && b.means.whose.is_some() {
            // He founds no works of his own name, and is written down in the row that he joins.
            let (day, w) = (look.day, &mut self.works[b.works]);
            w.joined.push((day, b.prospect.by, 1));
            if w.joined.len() > JOINED { w.joined.remove(0); }
            self.begun_beside(day, 1);
        }
        let founds = b.new_works || b.prospect.buys.is_some() || b.prospect.by != Party::Firm(b.firm);
        let mines: Vec<WorksId> = b.mines.iter().map(|m| m.0).collect();
        self.promises(b.works, &b.prospect, founds, &mines, look);
        if !b.new_works { self.works[b.works].told = Some(Box::new(told(&b.prospect, b.next.as_deref(), look))); }
        if b.prospect.refits { self.refit(b, had, from, look, tray) } else if b.prospect.buys.is_some() { self.buy_old(b, had, from, look, tray) } else { self.call_builders(b, had, from, look, tray) }
    }

    pub(crate) fn call_builders(&mut self, b: Founding, had: Coin, from: PurseId, look: &Look, tray: &mut Tray) {
        let p = &b.prospect;
        let Some(purse) = self.works[b.works].purse else { return };
        let bill = p.bill + p.ground;
        if p.rooms > 0.0 {
            let w = &mut self.works[b.works];
            w.rents += p.rooms;
            if let Some(c) = w.coming.iter_mut().find(|c| c.since == b.since && c.recipe == p.recipe) { c.rooms = p.rooms; }
        }
        // The first stock stays in the purse; the rest goes into walls, each step by its bill.
        let walls = (had.to_f64() - p.stock).max(had.to_f64() * 0.5);
        let steps: f64 = p.before.iter().map(|s| s.bill).sum::<f64>() + b.mines.iter().map(|m| m.1.bill).sum::<f64>();
        let main = (bill - steps).max(bill * 0.05);
        let part = |cost: f64| Coin::from_f64(walls * (cost / bill.max(1e-9)).min(1.0));

        // What stays with the works, and what of all of it is not spoken for yet.
        let (mut rest, mut free) = (had, had);
        for (id, step) in &b.mines {
            let m = &mut self.works[*id];
            let Some(theirs) = m.purse else { continue };
            // It comes first, so all that he has goes into it before anything is borrowed. Once it stands a lender sees what he lends on.
            let own = Coin::from_f64(step.bill).min(free);
            free -= own;
            let stock = Coin::from_f64(step.stock).min(free);
            free -= stock;
            rest -= stock;
            m.pledged += stock;
            tray.book(Party::Firm(b.firm), 0, BookAct::Pay { from, to: theirs, most: stock, why: Why::Moved });
            let onto = (!m.has_ground()).then_some(*id);
            let found = step.lode.and_then(|l| crate::mine::ground_for(look, step.town, step.build, step.size, step.recipe, l.bed, step.at, &self.dug, look.luck(m.key, "a pit of its own")));
            let (plot, lode) = found.map_or((None, step.lode), |(plot, lode)| (Some(plot), Some(lode)));
            if let Some(plot) = &plot { (m.at, m.lode, m.road) = (plot.gate, lode, road::look_up(look, plot.gate, step.town, step.good)); }
            let what = ProjectWhat::Plant { build: step.build, size: step.size as f32, recipes: vec![step.recipe], lode: lode.map(|l| l.bed), deep_m: lode.map_or(0.0, |l| l.depth_m), onto, rooms: false };
            let why = Said::new("works.why.for_itself").with(Arg::Good(step.good)).with(Arg::Good(p.good));
            // The works that wants the ore pays for the pit, and adds to it when it comes out dearer.
            let plan = Plan { for_whom: Party::Works(*id), purse, town: step.town, what, plot, cost: Coin::from_f64(step.bill), a_year: ByYear::of(p.earns * step.bill / bill.max(1e-9)).kept(), own, why };
            tray.call(Call::Build(Box::new(plan)));
        }
        tray.book(Party::Firm(b.firm), 0, BookAct::Pay { from, to: purse, most: rest, why: Why::Moved });
        self.works[b.works].pledged += rest;
        let own = part(main);
        if b.mines.is_empty() { return self.call_for_the_main(&b, own, look, tray); }
        self.begun.push(Founding { stage: Stage::Digs, ..b });
    }

    /// The mines stand. Does what was to stand above them still pay, at the prices of today? Else it is left, and the mine sells to whoever wants it.
    fn build_above(&mut self, b: Founding, look: &Look, tray: &mut Tray) {
        let p = &b.prospect;
        let w = &self.works[b.works];
        let pays = Place::town(look, p.town).is_some_and(|place| {
            let buyers = buyers(self, look, &w.mind, &place.towns, p.good, Some(b.works));
            buyers.best() <= 0.0 || buyers.left(ByYear::of(p.makes).a_month()) > p.each
        });
        let has = w.purse.map_or(0.0, |p| look.books.can_pay(p).to_f64());
        if !pays || w.purse.is_none() { return self.abandon(b, look, tray); }
        let bill = p.bill + p.ground;
        let steps: f64 = p.before.iter().map(|s| s.bill).sum::<f64>() + b.mines.iter().map(|m| m.1.bill).sum::<f64>();
        let main = (bill - steps).max(bill * 0.05);
        self.call_for_the_main(&b, Coin::from_f64(main.min((has - p.stock).max(has * 0.5))), look, tray);
    }

    /// Calls the builders for what the plan is for, with so much of one's own coin in it.
    fn call_for_the_main(&mut self, b: &Founding, own: Coin, look: &Look, tray: &mut Tray) {
        let p = &b.prospect;
        let Some(purse) = self.works[b.works].purse else { return };
        let bill = p.bill + p.ground;
        let steps: f64 = p.before.iter().map(|s| s.bill).sum::<f64>() + b.mines.iter().map(|m| m.1.bill).sum::<f64>();
        let main = (bill - steps).max(bill * 0.05);
        let w = &mut self.works[b.works];
        // Small shops have no ground of their own, and a works that stands has its already.
        let onto = (!w.has_ground() || w.site.is_some()).then_some(b.works);
        // All of its coin is spoken for until the builders have drawn their part and the plant is
        // there to need the rest.
        // Something new in old walls is as new as any.
        if p.waits > 0.0 || b.new_works || p.refits { w.lean = Some(first_coin(p, None, look)); }
        let why = p.why(if b.change { "works.why.better_way" } else if b.new_works { "works.why.founded" } else { "works.why.grows" });
        let what = ProjectWhat::Plant { build: p.build, size: p.size as f32, recipes: vec![p.recipe], lode: p.lode.map(|l| l.bed), deep_m: p.lode.map_or(0.0, |l| l.depth_m), onto, rooms: p.rooms > 0.0 };
        // Every part of it is worth its share of what the whole earns. A lender who was told all of
        // it for each would lend twice on the same coin.
        let earns = |cost: f64| -> ByYear<Coin> { ByYear::of(p.earns * cost / bill.max(1e-9)).kept() };
        let plan = Plan { for_whom: Party::Works(b.works), purse, town: p.town, what, plot: p.plot.clone(), cost: Coin::from_f64(main), a_year: earns(main), own, why };
        tray.call(Call::Build(Box::new(plan)));
        w.later.extend(p.before.iter().map(|s| Later { step: s.clone(), own: Coin::from_f64(own.to_f64() * s.bill / main.max(1e-9)), a_year: earns(s.bill) }));
    }

    /// Steps that share the ground of a works are begun as soon as that ground is staked.
    pub(crate) fn begin_later(&mut self, id: WorksId, look: &Look, tray: &mut Tray) {
        let w = &mut self.works[id];
        let Some(purse) = w.purse else { return };
        if w.later.is_empty() || (w.site.is_none() && w.has_ground()) { return; }
        let plot = w.site.and_then(|s| look.land.sites.get(s)).map(|s| land::Plot {
            edge: s.edge.clone(),
            gate: s.gate,
            tract: s.tract,
            work: land::GroundWork { level_m: s.level_m, ..Default::default() },
            to_boats_m: None,
            to_river_m: None,
        });
        for l in std::mem::take(&mut w.later) {
            let what = ProjectWhat::Plant { build: l.step.build, size: l.step.size as f32, recipes: vec![l.step.recipe], lode: None, deep_m: 0.0, onto: Some(id), rooms: false };
            let why = Said::new(if l.step.along { "works.why.along" } else { "works.why.for_itself" }).with(Arg::Good(l.step.good)).with(Arg::Good(w.good));
            let cost = Coin::from_f64(l.step.bill);
            let plan = Plan { for_whom: Party::Works(id), purse, town: w.town, what, plot: plot.clone(), cost, a_year: l.a_year, own: l.own, why };
            tray.call(Call::Build(Box::new(plan)));
        }
    }

    fn buy_old(&mut self, b: Founding, had: Coin, from: PurseId, look: &Look, tray: &mut Tray) {
        let w = &mut self.works[b.works];
        let Some(asked) = w.for_sale.take() else { return };
        let old = w.firm;
        w.mind = Habit { patience: self.firms[b.firm].temper.patience(), ..w.mind };
        for n in 0..w.lines.len() {
            if w.lines[n].recipe == b.prospect.recipe { crate::year::warm(w, n, look); }
        }
        if let Some(o) = &mut w.origin { o.ruined.get_or_insert(look.day); }
        w.change(WorksState::Running, look.day);
        w.lean = Some(first_coin(&b.prospect, Some(look.day), look));
        crate::year::mend_what_is_due(w, look);
        crate::week::set_out(w, look);
        let hands = b.prospect.hands;
        // What is over when it is paid for is its first coin.
        let paid = self.pays_for(b.works, (b.firm, from), asked, had, look, tray);
        if let Some(to) = self.works[b.works].purse { tray.book(Party::Firm(b.firm), 0, BookAct::Pay { from, to, most: had - paid, why: Why::Moved }); }
        self.passes_to(b.works, b.firm, look);
        tray.tell(Happening {
            day: look.day,
            what: What::WorksSold,
            of: vec![Thing::Works(b.works), Thing::Firm(b.firm), Thing::Firm(old), Thing::Town(self.works[b.works].town)],
            at: Some(self.works[b.works].at),
            said: Said::new("works.sold").with(Arg::Works(b.works)).with(Arg::Firm(b.firm)).with(Arg::Coin(paid)),
            because: Some(b.prospect.why("works.why.founded")),
            weight: weight(hands),
        });
    }

    /// Somebody pays for an old works out of the coin he has brought for it. What stands on it comes to him with it ([`crate::market_day::stands_on`]), so the coin for that goes into its
    /// own purse, and whoever had it before gets what is asked less that. Gives back what all of it came to.
    pub(crate) fn pays_for(&mut self, id: WorksId, (firm, from): (FirmId, PurseId), asked: Coin, had: Coin, look: &Look, tray: &mut Tray) -> Coin {
        let w = &self.works[id];
        let (old, purse) = (w.firm, w.purse);
        let debts = Coin::from_f64(crate::market_day::stands_on(look, id, w)).min(had);
        let rest = (asked - debts).at_least_none().min(had - debts);
        for (to, most) in [(self.firms[old].purse, rest), (purse, debts)] {
            if let Some(to) = to.filter(|_| most.is_some()) { tray.book(Party::Firm(firm), 0, BookAct::Pay { from, to, most, why: Why::Moved }); }
        }
        self.has_back(old, id, debts + rest, look);
        debts + rest
    }

    /// It comes to nothing: everybody gets back what they paid in, and gives back the parts
    /// they had for it.
    pub(crate) fn abandon(&mut self, b: Founding, look: &Look, tray: &mut Tray) {
        if b.stage == Stage::Digs {
            // Its coin has gone into the works and the mines, and the owners have their parts for it. What was to stand above is left; the mines go on by themselves.
            let w = &mut self.works[b.works];
            w.coming.retain(|c| c.since != b.since || c.project.is_some());
            w.nothing_more_comes(look.day);
            if b.new_works { self.fold(b.works, None, look, tray); }
            return;
        }
        let of = Party::Firm(b.firm);
        let had: Coin = b.backers.iter().map(|x| x.paid).sum();
        crate::unmade::note(look, b.prospect.town, b.prospect.good, Some(b.prospect.recipe), "given up for want of coin", [(b.means.own + b.means.others()).to_f64(), (had + b.means.own).to_f64()]);
        let f = &mut self.firms[b.firm];
        f.pledged = (f.pledged - had - b.means.own).at_least_none();
        if let Some(from) = f.purse {
            for x in b.backers.iter().filter(|x| x.paid.is_some()) {
                // For a family it is the stake that comes home, for a firm its own coin.
                let why = if matches!(x.who, Party::Firm(_)) { Why::Moved } else { Why::Founded };
                tray.book(of, 0, BookAct::Pay { from, to: x.purse, most: x.paid, why });
            }
        }
        if let Some((id, coin)) = b.means.partner
            && !b.backers.iter().any(|x| x.who == Party::Firm(id))
        {
            let f = &mut self.firms[id];
            f.pledged = (f.pledged - coin).at_least_none();
        }
        for (deal, who, _, has) in look.books.owners(of) {
            let Some(x) = b.backers.iter().find(|x| x.who == who) else { continue };
            let got = (b.parts as f64 * x.paid.to_f64() / b.means.others().to_f64().max(1e-9)).round() as u32;
            let act = if has <= got + 1 { BookAct::End { deal } } else { BookAct::Alter { deal, terms: Terms::Owned { of, parts: has - got }, until: None } };
            tray.book(of, 0, act);
        }
        let forget = |w: &mut Workplace| w.coming.retain(|c| c.since != b.since || c.project.is_some());
        forget(&mut self.works[b.works]);
        for (id, _) in &b.mines {
            forget(&mut self.works[*id]);
            self.fold(*id, None, look, tray);
        }
        if b.new_works { self.fold(b.works, None, look, tray); }
    }

    /// A works is not to have what was planned for it: builders are called off, and lists that
    /// lie open for it are taken in.
    pub(crate) fn call_off(&mut self, id: WorksId, why: &Said, look: &Look, tray: &mut Tray) {
        let w = &mut self.works[id];
        w.later.clear();
        w.rents = (w.rents - w.coming.iter().map(|c| c.rooms).sum::<f64>()).max(0.0);
        for c in w.coming.drain(..) {
            // One that has no number yet is called off when its number is known.
            if let Some(project) = c.project { tray.call(Call::Halt { project, how: board::Halt::GiveUp, why: why.clone() }); }
        }
        while let Some(at) = self.begun.iter().position(|b| b.works == id) {
            let mut b = self.begun.remove(at);
            // Whoever calls it off sees to the works itself.
            b.new_works = false;
            self.abandon(b, look, tray);
        }
    }

    // ------------------------------------------------------------ rows

    pub(crate) fn new_firm(&mut self, home: TownId, key: Key, temper: Temper, look: &Look, tray: &mut Tray) -> FirmId {
        let firm = Firm {
            sells: None,
            key: key.and(1),
            name: names::surname(look.chance.who(key)),
            home,
            purse: None,
            founded: look.day,
            idle: None,
            gone: None,
            works: Vec::new(),
            temper,
            lived: Lived::default(),
            given_up: Vec::new(),
            saving: 0.0,
            pledged: Coin::NONE,
            quarter: 0.0,
            earned: 0.0,
            owners: Vec::new(),
            worth: 0.0,
            owes: 0.0,
            touched: look.day,
        };
        let id = self.firms.add(firm);
        tray.book(Party::Firm(id), tag::of(tag::OPEN, 0), BookAct::Open { owner: Party::Firm(id), town: home });
        id
    }

    /// A works that turns out to be a mine gets the name of a mine.
    pub(crate) fn name_mine(&mut self, id: WorksId, look: &Look) {
        let w = &self.works[id];
        if w.small || w.lode.is_none() || w.name.is_empty() { return; }
        if let Some(name) = names::of_mine(look, w.at, w.key, &|n| self.works.rows().iter().any(|o| o.name == n)) { self.works[id].name = name; }
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn new_works(&mut self, firm: FirmId, town: TownId, good: GoodId, at: Spot, small: bool, key: Key, mind: Habit, look: &Look, tray: &mut Tray) -> WorksId {
        let luck = look.chance.who(key);
        let w = Workplace {
            key: key.and(2),
            // Small ones are called by what they make; that is written by whoever shows them.
            name: if small { String::new() } else { self.firms[firm].name.clone() },
            firm,
            town,
            at,
            site: None,
            small,
            good,
            purse: None,
            store: None,
            state: WorksState::Rising,
            since: look.day,
            founded: look.day,
            lines: Vec::new(),
            walls: Vec::new(),
            homes: false,
            shelves: Vec::new(),
            posts: Vec::new(),
            jobs: Default::default(),
            loans: Vec::new(),
            tab: crate::trust::Tab { line: board::TrustLine { since: look.day, ..Default::default() }, ..Default::default() },
            mind,
            cover: luck.why("how full a shelf").around(look.given(&COVER), look.given(&HABIT_SPREAD)),
            purse_weeks: 0.0,
            broke: Default::default(),
            tight: 0.0,
            by_plan: 1.0,
            lean: None,
            coming: Vec::new(),
            took: Vec::new(),
            would_have: Vec::new(),
            studies: None,
            // Of many small ones that are counted together the good and the bad are one.
            knack: if small { 0.0 } else { (luck.why("how good it is at its trade").bell() * look.given(&KNACKS)) as f32 },
            later: Vec::new(),
            mends: Vec::new(),
            pledged: Coin::NONE,
            lode: None,
            river: None,
            fills: None,
            road: Road::default(),
            passed: [0.0; 2],
            sent: SentBy::Cart,
            accounts: Accounts::default(),
            for_sale: None,
            shut: false,
            held_to: None,
            gift: None,
            told: None,
            origin: None,
            promised: None,
            lacks: None,
            old: Vec::new(),
            short: 0,
            sits: Vec::new(),
            boys: 0.0,
            boy_does: 0.0,
            keep: 0.0,
            told_own: Default::default(),
            rents: 0.0,
            leases: Vec::new(),
            joined: Vec::new(),
            touched: look.day,
        };
        let id = self.works.add(w);
        self.firms[firm].works.push(id);
        self.firms[firm].touched = look.day;
        if self.by_town.len() <= town.index() { self.by_town.resize(town.index() + 1, Vec::new()); }
        self.by_town[town.index()].push(id);
        tray.book(Party::Works(id), tag::of(tag::OPEN, 0), BookAct::Open { owner: Party::Works(id), town });
        id
    }

    /// The small works of a town that make a good, if there are any or were once. Not those
    /// that the player has closed: whoever begins there begins anew.
    pub(crate) fn small_in(&self, town: TownId, good: GoodId, lies: Option<(BedId, Spot, f64)>) -> Option<WorksId> {
        self.works_in(town).iter().copied().find(|id| {
            let w = &self.works[*id];
            w.small && !w.shut && w.good == good && w.state != WorksState::Gone && w.lode.map(|l| l.bed) == lies.map(|l| l.0) && lies.is_none_or(|l| w.at.far(l.1) <= l.2)
        })
    }
}

/// What nobody takes out of a works that somebody has just founded or bought: what it takes to run full for the first weeks, and to live on while its buyers come round. By what it lays out while it runs a
/// tenth full it would send nearly all of that up to its owners ([`Workplace::holds`]).
fn first_coin(p: &Prospect, since: Option<Day>, look: &Look) -> Lean {
    let first = p.each * p.makes / rate::WEEKS_IN_YEAR * look.given(&FIRST_STOCK);
    Lean { coin: p.lean + first, years: look.given(if p.waits > 0.0 { &FILLS } else { &GIVEN_TIME }), since }
}

/// So many parts of a firm.
pub fn own_deal(key: Key, firm: Party, from_purse: PurseId, to: Party, to_purse: PurseId, parts: u32, day: Day) -> Deal {
    Deal { key, from: firm, from_purse, to, to_purse, terms: Terms::Owned { of: firm, parts }, since: day, until: None, every: 91, behind: Coin::NONE, missed: 0, ended: None }
}

/// How much an event weighs beside others of its kind, by the hands it touches: twenty are
/// ordinary.
pub fn weight(hands: f64) -> f32 { maths::sqrt((hands / 20.0).max(0.01)) as f32 }

fn told(p: &Prospect, next: Option<&Prospect>, look: &Look) -> Told {
    Told {
        on: look.day,
        good: p.good,
        price_now: p.price_now,
        price_left: p.price_left,
        parts: p.parts,
        cartage: p.cartage,
        outlay: p.outlay(),
        back: p.back,
        lines: p.lines(),
        beside: next.map(|n| (n.town, n.good, n.lines())),
    }
}
