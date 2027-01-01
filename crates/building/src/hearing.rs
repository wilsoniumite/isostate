//! What others ask of this part, what came of its own acts, and what it tells when
//! something stands or was given up.

use crate::account::Account;
use crate::company::{Standing, Stop};
use crate::joins::Place;
use crate::menders::{Asked, Minded};
use crate::names::Named;
use crate::project::{Also, Over, Phase, Project, tag};
use crate::{Building, SELF, begin, built_call, given, links, prices, roads};
use base::*;
use board::{Call, Done, EditWhat, Happening, Look, Plan, ProjectState, ProjectWhat, Thing, Tray, What};
use books::{BookAct, BookDone, Terms, Why};
use facts::{Medium, Ware};
use land::{Plot, SiteUse};
use ways::{NodeWhat, WayAct};

impl Building {
    pub(crate) fn hear_call(&mut self, look: &Look, call: &Call, tray: &mut Tray) {
        match call {
            Call::Build(plan) => {
                let mut plan = self.find_streets(look, (**plan).clone());
                let also: Vec<_> = crate::water::for_a_town(look, &plan).into_iter().collect();
                // The lake is on the same bill, and whoever lends on it is told so.
                if let Some(coin) = also.first().and_then(|a| Some(cost::build(look, plan.town, a.build, a.size)?.coin + cost::ground(look, plan.town, &a.plot.work).coin)) { plan.cost += Coin::from_f64(coin); }
                self.begin(look, plan, begin::Extra { also, ..begin::Extra::default() }, tray);
            }
            // A lender who pays no more has shut his own purse, and not that of others. What a company lays is its owners' business, who will be asked for the
            // next call as before: with a third of the canal dug its bank stopped the work of a line whose shareholders had not been asked once.
            Call::Halt { project, how: board::Halt::Stop | board::Halt::GoOn, .. } if self.project(*project).is_some_and(|p| matches!(p.plan.for_whom, Party::Project(_))) => {}
            Call::Halt { project, how, why } => {
                if let Some(p) = self.project_mut(*project) { p.halt(look, tray, *how, why.clone()); }
            }
            Call::GoAhead { town, what, own } => self.go_ahead(look, tray, *town, *what, *own),
            // All of them together, when the others have been heard ([`Building::mend_houses`]).
            Call::MendHouses(_) => {}
            Call::Mend { site, bill } => self.mend_at_once(look, tray, *site, *bill),
            Call::MayForce { who: Party::Project(id), .. } => {
                if let Some(p) = self.project_mut(*id) { p.ground.may_force = true; }
            }
            Call::Opened { owner: Party::Project(id), purse, store } => self.opened(tray, *id, *purse, *store),
            Call::Failed { who, to, .. } => self.somebody_failed(look, tray, *who, *to),
            Call::TownGone { town, into } => self.town_gone(look, tray, *town, *into),
            Call::Split { tract, .. } => {
                // `fields` waits for it there too (`ground.rs`, `split`).
                let Some(largest) = look.land.largest_piece(*tract) else { return };
                // Which piece of ground it is wakes nobody.
                for p in &mut self.live {
                    if let ProjectWhat::Ground { tract: t, .. } = &mut p.plan.what { if t == tract { *t = largest; } }
                }
            }
            // The settlers' carts have come from somewhere, and worn a track.
            Call::TownFounded { town } => {
                let Some(t) = look.board.towns.get(*town) else {
                    // Not on the board yet: its node is found when the track is walked.
                    return;
                };
                self.tie_town(look, *town, t.middle);
            }
            _ => {}
        }
    }

    /// Joins a new town to its nearest neighbour.
    fn tie_town(&mut self, look: &Look, town: TownId, middle: Spot) {
        let nearest = look.board.nearest_town(middle, |t| t != town);
        if let Some(n) = nearest { self.join(look.day, Place::Town(town), Place::Town(n), 1.0); }
    }

    fn opened(&mut self, tray: &mut Tray, id: ProjectId, purse: PurseId, store: StoreId) {
        if let Some(p) = self.project_mut(id) {
            if p.purse == Some(purse) { return; }
            let first = p.purse.is_none() && p.phase == Phase::Opening;
            p.purse = Some(purse);
            p.yard = Some(store);
            if first && p.plan.own.is_some() {
                tray.book(p.party(), tag::OWN, BookAct::Pay { from: p.plan.purse, to: purse, most: p.plan.own, why: Why::Founded });
            }
        } else if let Some(c) = self.companies.iter_mut().find(|c| c.id == id) {
            c.purse = Some(purse);
        } else if let Some(m) = self.menders.iter_mut().find(|m| m.id == id) {
            m.purse = Some(purse);
            m.yard = Some(store);
        }
    }

    /// What the menders did today and what they were paid. They hear it before anybody calls: if their town ends tonight, what an owner has paid today goes back to him with what he
    /// paid before, and is not taken for the masters' own.
    pub(crate) fn hear_menders(&mut self, look: &Look, done: &Done, tray: &mut Tray) {
        for (who, which, answer) in &done.book {
            let Party::Project(id) = who else { continue };
            let Some(i) = self.menders.iter().position(|m| m.id == *id) else { continue };
            match answer {
                BookDone::Ran(share) if *which == tag::USE => {
                    let finished = self.menders[i].did(look, tray, *share);
                    self.mended(finished);
                }
                // Nothing could be taken: the week's work is not done, and nothing is lost.
                _ if *which == tag::USE => self.menders[i].doing.clear(),
                BookDone::Paid(coin) => self.menders[i].paid(*which, *coin),
                BookDone::Refused => self.menders[i].paid(*which, Coin::NONE),
                _ => {}
            }
        }
    }

    pub(crate) fn hear_answers(&mut self, look: &Look, done: &Done, tray: &mut Tray) {
        for (who, which, answer) in &done.book {
            let Party::Project(id) = who else { continue };
            if let BookDone::Opened(purse, store) = answer {
                self.opened(tray, *id, *purse, *store);
                continue;
            }
            if let Some(p) = self.project_mut(*id) {
                if *which == tag::USE {
                    let ran = if let BookDone::Ran(share) = answer { *share } else { 0.0 };
                    p.did(look, tray, ran);
                }
                if *which == tag::OWN {
                    if let BookDone::Paid(coin) = answer { p.paid_in += *coin; }
                }
                if let BookDone::Paid(coin) = answer {
                    if *which == tag::HOME { p.at_home += *coin; }
                    if *which == tag::AGAIN { p.at_home = (p.at_home - *coin).at_least_none(); }
                }
            }
        }
        let mut staking: Vec<ProjectId> = Vec::new();
        for (who, which, answer) in &done.ground {
            let Party::Project(id) = who else { continue };
            let Some(p) = self.project_mut(*id) else { continue };
            if *which >= tag::LAKE {
                p.water_answer(*which - tag::LAKE, answer);
                continue;
            } else if *which >= tag::STAKE {
                p.staked(tray, (*which - tag::STAKE) as usize, answer);
            } else if *which == tag::STREET {
                p.street_laid(answer);
            } else {
                continue;
            }
            if staking.last() != Some(id) { staking.push(*id); }
        }
        // Only when all have answered: one stretch refused, and none of the line is had.
        staking.sort_unstable();
        staking.dedup();
        for id in staking {
            if let Some(p) = self.project_mut(id) { p.all_heard(look, tray); }
        }
        for (who, which, answer) in &done.ways {
            let Party::Project(id) = who else { continue };
            if Party::Project(*id) == SELF {
                self.join_answer(answer, *which);
            } else if let Some(p) = self.project_mut(*id) {
                p.way_answer(answer, *which);
            }
        }
    }

    /// Goods bought, hands hired, loans taken; and wages paid, for which so many hours were
    /// worked.
    pub(crate) fn hear_markets(&mut self, look: &Look, done: &Done) {
        let from = done.trades.partition_point(|t| t.buyer < Party::Project(ProjectId(0)));
        let to = done.trades.partition_point(|t| t.buyer < Party::Hand);
        for trade in &done.trades[from..to] {
            let Party::Project(id) = trade.buyer else { continue };
            if let Some(p) = self.project_mut(id) {
                p.bought(look, trade);
            } else if let Some(m) = self.menders.iter_mut().find(|m| m.id == id) {
                m.bought(look, trade);
            } else if let (Some(c), Ware::Good(good)) = (self.companies.iter_mut().find(|c| c.id == id), look.facts.wares[trade.ware]) {
                c.got(good, trade.amount.to_f64());
            }
        }
        for e in &done.errands {
            if let Party::Project(id) = e.who && let Some(p) = self.project_mut(id) { p.spent += e.freight; }
        }
        // Also for the days since the last payday of those who have gone today. Until 1 January 2027 nobody entered these: they were paid for and had neither laid a stone nor cost anything.
        for kept in done.kept.iter().chain(&done.ended) {
            let deal = look.books.deal(kept.deal);
            let Party::Project(id) = deal.from else { continue };
            match &deal.terms {
                // Paid hours are worked hours, however the books count a week.
                Terms::Job { trade, wage, .. } if wage.0 > 0 => {
                    let hours = kept.paid.to_f64() / wage.to_f64();
                    if let Some(p) = self.project_mut(id) {
                        p.worked(*trade, hours, kept.paid);
                    } else if let Some(m) = self.menders.iter_mut().find(|m| m.id == id) {
                        crate::bill::put(&mut m.rested, *trade, hours);
                    }
                }
                Terms::Loan { .. } => {
                    if let Some(p) = self.project_mut(id) { p.spent += kept.paid; }
                }
                _ => {}
            }
        }
    }

    /// A blow that the owner's usual upkeep does not cover: a flood, a fire, a burst boiler.
    pub(crate) fn mend_at_once(&mut self, look: &Look, tray: &mut Tray, site: SiteId, bill: Coin) {
        let Some(s) = look.land.sites.get(site).filter(|s| s.gone.is_none()) else { return };
        let Some(town) = s.town.filter(|t| prices::stands(look, *t)).or_else(|| links::town_near(look, s.gate)) else { return };
        let of = self.of_site.get(&site).and_then(|p| self.past.get(p)).and_then(|a| begin::main_part(look, &a.what)).map(|m| m.0);
        let one = of.and_then(|b| self.wear_of_one(look, town, b, false, s.holder)).or_else(|| {
            // Nobody knows any more how it was built. Hands will find out.
            let (trade, _) = prices::common(look, town)?;
            Some(crate::bill::Stage { name: "mending".to_string(), hours: vec![(trade, 1.0)], ..Default::default() })
        });
        let Some(one) = one else { return };
        let each = links::price_of(look, town, &one);
        if each <= 0.0 { return; }
        let at = self.menders_of(look, town, tray);
        self.menders[at].offer(look, tray, Asked { owner: s.holder, what: Minded::Site(site), needs: &one, times: bill.to_f64() / each, years: 0.0, sounder: 0.0, rows: Vec::new(), all: false });
    }

    /// Once a week: what is built for a family that has moved in with another is built for those from now on, and a purse from which somebody paid and that is closed by
    /// now is not asked any more, but the one he has. Else a site took its owner's coin home into a purse of nobody's and never had any again.
    pub(crate) fn follow_owners(&mut self, look: &Look, tray: &mut Tray) {
        // On its last evening a town may be asked for something once more, when it has been seen off already: a landlord sends for its menders, and somebody has a plan for it.
        let late: std::collections::BTreeSet<TownId> = self.live.iter().map(|p| p.town).chain(self.menders.iter().map(|m| m.town)).chain(self.wears.keys().map(|w| w.0)).filter(|t| !prices::stands(look, *t)).collect();
        for town in late { self.town_gone(look, tray, town, look.town_now(town)); }
        self.walls_follow(look);
        // The lake of a town that is no more is that of the council which has the dam and the pumps now.
        for l in &mut self.town_lakes { l.1 = match look.land.sites.get(l.0).map(|s| s.holder) { Some(Party::Council(t)) => t, _ => look.town_now(l.1).unwrap_or(l.1) }; }
        let owners: std::collections::BTreeSet<Party> = self.live.iter().map(|p| p.plan.for_whom).chain(self.ruins.iter().map(|r| r.holder)).chain(self.nets.iter().map(|n| n.owner)).collect();
        for who in owners { if let Some(to) = look.who_now(who).filter(|to| *to != who) { self.somebody_failed(look, tray, who, to); } }
        // And what is built for one who is no more and in whose place nobody goes on is given up. So is what was to be added to a works that has been torn down. A council that can
        // pay for nobody today may sit again next year, as long as there is its town.
        let nobody = |who: Party| match who {
            Party::Council(town) => look.town_now(town).is_none(),
            Party::Works(_) => look.board.gone_since(who).is_some(),
            _ => who != Party::Nobody && look.who_now(who).is_none(),
        };
        for n in 0..self.live.len() { if self.live[n].over.is_none() && nobody(self.live[n].plan.for_whom) { self.wake(n).over = Some(Over::GivenUp(Said::new("building.why.owner_gone"))); } }
        // So is what was rising in a yard that another has bought for his line, and pulled down.
        for n in 0..self.live.len() {
            let p = &self.live[n];
            let lost = |s: &crate::ground::Stake| !s.for_now && s.grows.is_none() && s.site.is_some_and(|s| look.gone_since(Name::Site(s)).is_some());
            if p.over.is_none() && matches!(p.phase, Phase::Rising | Phase::Stopped) && p.stakes.iter().any(lost) { self.wake(n).over = Some(Over::GivenUp(Said::new("building.why.taken"))); }
        }
        // What is left standing is whose the ground is.
        for r in self.ruins.iter_mut().filter(|r| nobody(r.holder)) { r.holder = r.site.and_then(|s| look.land.sites.get(s)).map_or(Party::Nobody, |s| s.holder); }
        for m in &mut self.menders { m.follow_owners(look, tray); }
        // Nobody minds a way or a yard any more that is not there.
        let gone = |id: LinkId| look.gone_since(Name::Link(id)).is_some();
        let closed: std::collections::BTreeSet<LinkId> = self.costs_a_year.keys().chain(self.tolling.keys()).copied().filter(|l| gone(*l)).collect();
        for id in closed { self.forget_link(id); }
        self.behind.retain(|what, _| match what { Minded::Link(id) => !gone(*id), Minded::Site(id) => look.gone_since(Name::Site(*id)).is_none(), _ => true });
        for n in 0..self.live.len() {
            let plan = &self.live[n].plan;
            if !look.books.get_purse(plan.purse).is_some_and(|p| p.closed) { continue; }
            if let Some(purse) = prices::purse_of(look.books, plan.for_whom, self.live[n].town) { self.wake(n).plan.purse = purse; }
        }
    }

    /// Somebody owes more than they have. Whoever takes over gets their ways and what was
    /// being built for them; what this part itself built and owns goes on under them.
    fn somebody_failed(&mut self, look: &Look, tray: &mut Tray, who: Party, to: Party) {
        // A works stays what it is under its new firm, and so does what is built for it.
        if matches!(who, Party::Works(_)) || who == to { return; }
        // So does a company: its lines, its next piece and its pipes stay in its name, and only
        // those who own it are others.
        if let Some(i) = self.companies.iter().position(|c| c.party() == who && c.standing != Standing::Folded) { return self.new_owner(look, tray, i, to); }
        // A firm too keeps its works and its mains, and `works` looks for others to own it. Its mains once went to the family that the bank
        // had picked by luck, and never came back to the gasworks. But its plans are read again.
        let to = if matches!(who, Party::Firm(_)) { who } else { to };
        for n in 0..self.live.len() {
            if self.live[n].plan.for_whom != who && self.live[n].party() != who { continue; }
            let p = self.wake(n);
            p.plan.for_whom = to;
            if let Some(purse) = prices::purse_of(look.books, to, p.town) { p.plan.purse = purse; }
            // The new owner reads the plan again as anybody would: is the rest worth its cost?
            p.halted = false;
            p.moved = look.day;
            p.fresh = true;
            if p.purse.is_some_and(|x| look.books.purse(x).closed) {
                p.purse = None;
                p.yard = None;
                p.jobs.clear();
                p.ask_for_purse(look.day, tray);
            }
        }
        if who == to { return; }
        for r in self.ruins.iter_mut().filter(|r| r.holder == who) { r.holder = to; }
        for n in self.nets.iter_mut().filter(|n| n.owner == who) { n.owner = to; }
        if !matches!(who, Party::Project(_)) { tray.way(SELF, tag::OTHER, WayAct::PassOn { from: who, to }); }
    }

    fn town_gone(&mut self, look: &Look, tray: &mut Tray, town: TownId, into: Option<TownId>) {
        for n in 0..self.live.len() {
            if self.live[n].town != town { continue; }
            let p = self.wake(n);
            match into {
                Some(t) if !matches!(p.plan.what, ProjectWhat::Homes { .. } | ProjectWhat::Farmhouse { .. } | ProjectWhat::Net { .. }) => {
                    p.town = t;
                    p.stages.elsewhere();
                    p.plan.town = t;
                    // A landing or a barn for the farms here is for those that go on in their place, who count on it from today.
                    if p.plan.for_whom == Party::Farms(town) {
                        p.plan.for_whom = Party::Farms(t);
                        if let Some(purse) = prices::purse_of(look.books, Party::Farms(t), t) { p.plan.purse = purse; }
                    }
                    tray.book(p.party(), tag::OTHER, BookAct::Rehome { owner: p.party(), home: t });
                }
                _ => p.over = Some(Over::GivenUp(Said::new("building.why.no_town"))),
            }
        }
        for c in self.companies.iter_mut().filter(|c| c.town == town) {
            if let Some(t) = into {
                c.town = t;
                tray.book(c.party(), tag::OTHER, BookAct::Rehome { owner: c.party(), home: t });
            }
        }
        self.town_works.retain(|w| w.town != town);
        self.wears.retain(|of, _| of.0 != town);
        self.shut_quays.retain(|t| *t != town);
        self.ruins.iter_mut().filter(|r| r.town == town).for_each(|r| if let Some(t) = into { r.town = t });
        self.nets.iter_mut().filter(|n| n.town == town).for_each(|n| if let Some(t) = into { n.town = t });
        if let Some(i) = self.menders.iter().position(|m| m.town == town) {
            // Whoever ordered something has his coin back, the masters have theirs, and the slates go to the menders next door, if there are any.
            self.menders[i].winds_up(look, tray);
            let Some(t) = into else { return };
            let to = self.menders_of(look, t, tray);
            let (from, to) = (Party::Project(self.menders[i].id), Party::Project(self.menders[to].id));
            tray.book(from, tag::OTHER, BookAct::PassOn { from, to, home: t });
            self.ended.push((self.menders[i].id, look.day));
            self.menders.remove(i);
        }
    }

    // ------------------------------------------------------------ the end of a project

    pub(crate) fn finished(&mut self, look: &Look, p: Project, tray: &mut Tray) {
        p.hand_over(tray);
        tray.call(built_call(&p));
        self.fresh.push(p.id);

        // What stands there now, and by whom it was built, for its card and its keeping.
        for s in &p.stakes { if let (Some(site), false) = (s.site, s.for_now) { self.of_site.insert(site, p.id); } }
        let first = p.first_beside();
        for (i, a) in p.also.iter().enumerate() {
            let Some(site) = p.stakes.get(first + i).and_then(|s| s.site) else { continue };
            self.also_built.insert(site, (a.build, a.size));
            // A lake beside a works is the town's to drink. One that fills the locks of a canal is not.
            if let (Party::Council(town), ProjectWhat::Public { .. }, true) = (p.plan.for_whom, &p.plan.what, a.lake.is_some() && !p.is_dry(first + i)) { self.town_lakes.push((site, town, (a.size * 1.0e6) as f32)); }
        }
        if let Some(link) = p.link {
            self.way_opened(look, &p, link, first);
            for id in std::iter::once(link).chain(p.links.iter().copied().filter(|l| *l != link)) {
                let Some(l) = look.ways.links.get(id) else { continue };
                let among = crate::roads::among_houses(look, l);
                if among != l.among { tray.way(SELF, tag::OTHER, WayAct::Among { link: id, parts: among }); }
            }
        }
        // Whether it was opened, or somebody else's way was there first.
        if let Some(c) = self.companies.iter_mut().find(|c| c.under_way == Some(p.id)) { c.under_way = None; }
        // Where a road went under a lake, carts find a way round.
        for (link, [a, b]) in &p.cut {
            self.forget_link(*link);
            if look.ways.links.get(*link).and_then(|l| look.facts.way_kinds.get(l.kind)).is_some_and(|k| k.medium == Medium::Road) { self.join(look.day, Place::Node(*a), Place::Node(*b), 1.0); }
        }
        self.laid(look, &p, tray);
        self.wall_built(look, &p, true, tray);
        self.well_sunk(p.id, true);
        // A dam without water is no lake for the fields, nor for a town.
        let holds = p.site().filter(|_| !p.is_dry(0));
        self.dam_built(p.id, holds);
        if let (Party::Council(town), ProjectWhat::Dam { build, reach, along_m, high_m, .. }, Some(site)) = (p.plan.for_whom, &p.plan.what, holds) && let Some(size) = crate::water::dam_size(look, *build, *reach, *along_m as f64, *high_m as f64) { self.town_lakes.push((site, town, (size * 1.0e6) as f32)); }
        self.reach_the_gate(look, &p);

        let told = match &p.plan.what {
            ProjectWhat::Public { .. } | ProjectWhat::Dam { .. } => Some((What::PublicOpened, Said::new("building.told.opened"))),
            ProjectWhat::Way { line, .. } if line.in_place => Some((What::WayBettered, Said::new("building.told.bettered"))),
            ProjectWhat::Way { .. } => Some((What::WayOpened, Said::new("building.told.way_opened"))),
            // Houses, a works, a drained field, a borehole: whoever wanted it tells of it.
            _ => None,
        };
        if let Some((what, said)) = told {
            // How far a way goes says how much of a piece of news it is, for whoever weighs it.
            let metres = |l: &LinkId| look.ways.links.get(*l).map_or(0.0, |l| l.length_m as f64);
            let km = if p.links.is_empty() { p.link.iter().map(metres).sum::<f64>() } else { p.links.iter().map(metres).sum() } / 1000.0;
            let mut of = vec![Thing::Project(p.id), Thing::Town(p.town)];
            of.extend(p.link.map(Thing::Link));
            of.extend(p.site().map(Thing::Site));
            if let Some(towns) = self.leg_towns.get(&p.id) { of.extend(towns.iter().filter(|t| **t != p.town).map(|t| Thing::Town(*t))); }
            if let Party::Project(c) = p.plan.for_whom { of.push(Thing::Project(c)); }
            tray.tell(Happening {
                day: look.day,
                what,
                of,
                at: p.at(look),
                said: { let said = said.with(p.what_arg()).with(Arg::Town(p.town)).with(Arg::Coin(p.spent)); if km > 0.0 { said.with(Arg::Number(km, Unit::Kilometres)) } else { said } },
                because: Some(p.plan.why.clone()),
                weight: p.weight(look),
            });
        }
        if !p.floods.is_empty() {
            let at = p.floods.first().map(|f| f.1.middle());
            tray.tell(Happening { day: look.day, what: What::ProjectStopped, of: vec![Thing::Project(p.id), Thing::Town(p.town)], at, said: Said::new("building.told.no_lake").with(Arg::Town(p.town)), because: Some(Said::new("building.why.taken")), weight: p.weight(look) });
        }
        self.talked_of(look, &p, true);
        let account = Account::of(&p, ProjectState::Finished, look.day, None);
        if let (Some(sort), Some(all)) = (account.sort, self.finished.get_mut()) { *all.entry((account.for_whom, sort)).or_default() += 1; }
        self.past.insert(p.id, account);
    }

    /// A way is open: its company has another line, its ends can be used by others, and
    /// carts find their way from the station into the town.
    fn way_opened(&mut self, look: &Look, p: &Project, link: LinkId, first: usize) {
        let ProjectWhat::Way { line, ends, .. } = &p.plan.what else { return };
        let links = if p.links.is_empty() { vec![link] } else { p.links.clone() };
        let towns = self.leg_towns.get(&p.id).copied();
        for l in &links {
            self.of_link.insert(*l, p.id);
            if let Some(t) = towns { self.link_towns.insert(*l, t); }
        }
        if let Party::Project(owner) = p.plan.for_whom {
            if let Some(c) = self.companies.iter_mut().find(|c| c.id == owner) {
                for l in links { if !c.links.contains(&l) { c.links.push(l); } }
                c.laid_out += p.spent.to_f64();
                self.fresh.push(owner);
            }
        }
        let Some(kind) = look.facts.way_kinds.get(line.kind) else { return };
        // From the end of a road behind a fence carts find their way into the town.
        if roads::is_fenced(kind) && !line.in_place {
            for (node, town) in p.nodes.iter().zip(towns.into_iter().flatten()) { if let Some(node) = node { self.join(look.day, Place::Node(*node), Place::Town(town), 1.0); } }
        }
        // Nobody comes to a tram by train: it has no station, and begins in the market place. One that a
        // player draws to another town is a railway in the road.
        let in_town = links::town_near(look, ends[0]) == links::town_near(look, ends[1]);
        if in_town && crate::trams::is_tram(kind) && matches!(p.plan.for_whom, Party::Council(_) | Party::State) {
            let links = if p.links.is_empty() { vec![link] } else { p.links.clone() };
            return self.tram_opened(look, p.town, links);
        }
        if kind.medium == Medium::Road || line.in_place { return; }
        for (i, spot) in ends.iter().enumerate() {
            if self.stops.iter().any(|s| s.medium == kind.medium && s.spot.far(*spot) < 50.0) { continue; }
            let own = p.also.iter().position(|a| a.end == Some(i as u8));
            let site = own.and_then(|n| p.stakes.get(first + n)).and_then(|s| s.site);
            let town = own.map(|n| p.also[n].town).or(towns.map(|t| t[i])).unwrap_or(p.town);
            let at_works = look.board.towns.get(town).is_some_and(|t| t.middle.far(*spot) > 1.0) && own.is_none();
            self.stops.push(Stop { town, medium: kind.medium, spot: *spot, site, at_works });
            if let (Some(node), Some(_)) = (p.nodes[i], own) { self.join(look.day, Place::Node(node), Place::Town(town), 1.0); }
        }
    }

    /// The gate of a new works, hall or quay is tied to the nearest road. A quay's node ties
    /// itself to the water beside it.
    fn reach_the_gate(&mut self, look: &Look, p: &Project) {
        if matches!(p.plan.what, ProjectWhat::Way { .. } | ProjectWhat::Dam { .. }) { return; }
        let Some((stake, site)) = p.stakes.iter().find(|s| s.grows.is_none()).and_then(|s| Some((s, s.site?))) else { return };
        if stake.what != SiteUse::Harbour {
            self.join_to_net(look, stake.gate, NodeWhat::Gate(site));
            return;
        }
        // A crane beside it takes most of the climb.
        let climbs = if p.also.is_empty() { 1.0 } else { look.given(&given::CRANE_LEAVES) as f32 };
        self.join(look.day, Place::New(stake.gate, NodeWhat::Quay(site)), Place::Town(p.town), climbs);
    }

    pub(crate) fn gave_up(&mut self, look: &Look, mut p: Project, why: Said, tray: &mut Tray) {
        self.leave_standing(look, &mut p, why.clone(), tray);
        self.wall_built(look, &p, false, tray);
        self.well_sunk(p.id, false);
        self.dam_built(p.id, None);
        self.fresh.push(p.id);
        self.talked_of(look, &p, false);
        self.past.insert(p.id, Account::of(&p, ProjectState::GivenUp, look.day, Some(why.clone())));
        // A plan that never left the paper is nobody's news.
        if p.has_walls() {
            tray.tell(Happening {
                day: look.day,
                what: What::ProjectStopped,
                of: vec![Thing::Project(p.id), Thing::Town(p.town)],
                at: p.at(look),
                said: Said::new("building.told.given_up").with(p.what_arg()).with(Arg::Town(p.town)),
                because: Some(why),
                weight: p.weight(look),
            });
        }
        if let Party::Project(owner) = p.plan.for_whom {
            if let Some(i) = self.companies.iter().position(|c| c.id == owner) {
                let c = &mut self.companies[i];
                if c.under_way == Some(p.id) {
                    c.under_way = None;
                    // What was to follow would join nothing. A second track that came to nothing takes nothing from the plan.
                    if !matches!(&p.plan.what, ProjectWhat::Way { line, .. } if c.betters_its_own(look, line)) { c.later.clear(); }
                }
                // Its coin comes back tonight. What to do with it is for another day.
                c.asked = look.day;
            }
        }
    }

    // ------------------------------------------------------------ by the player's hand

    pub(crate) fn by_hand(&mut self, look: &Look, edit: &EditWhat, tray: &mut Tray) -> bool {
        match edit {
            EditWhat::Way { kind, from, via, to, offered } => {
                // Where no line can go, nobody could make it, and the player is told so.
                let points: Vec<Spot> = [*from].iter().chain(via).chain([to]).copied().collect();
                let Some(drawn) = crate::hand::sketch(look, *kind, &points, false) else { return false };
                let town = drawn.towns[0];
                // It ends where it could, which may lie a little beside the spot that was meant.
                let (Some(from), Some(to)) = (drawn.line.line.0.first().copied(), drawn.line.line.0.last().copied()) else { return false };
                self.open_again(look, &drawn.line);
                if *offered {
                    // Whoever would lay it looks at the sum as he always does, and may well leave it.
                    let Some((venture, payer)) = self.propose(look, drawn, [from, to]) else { return false };
                    return self.take_up(look, venture, payer, tray);
                }
                let line = *drawn.line;
                let own_line = look.facts.way_kinds.get(*kind).is_some_and(roads::is_own_line);
                // Rails want somebody to mend them, so they are the region's. Nobody keeps a lane.
                let owner = if own_line { Party::State } else { Party::Nobody };
                let id = self.put_there(look, tray, town, owner, ProjectWhat::Way { line: Box::new(line), lanes: 1, ends: [from, to] }, None, drawn.also);
                // Whoever thinks of another such way between the two finds this one.
                if drawn.towns[0] != drawn.towns[1] { self.leg_towns.insert(id, drawn.towns); }
                true
            }
            EditWhat::Public { at, build, size } => {
                let (Some(town), Some(b), Some(tract)) = (links::town_near(look, *at), look.facts.builds.get(*build), look.land.tract_at(*at)) else { return false };
                if Named::of(look.facts).is_harbour(*build) { self.shut_quays.retain(|t| *t != town); }
                if b.kind == facts::BuildKind::WayPiece && !crate::names::of_ways(look.facts, *build) {
                    // Pipes and wires by the metre, along the streets next to where they lie already.
                    let plan = Plan { for_whom: self.whose_net(look, town, *build), purse: PurseId(0), town, what: ProjectWhat::Net { build: *build, km: *size / 1000.0, streets: Vec::new() }, plot: None, cost: Coin::NONE, a_year: ByYear::NONE, own: Coin::NONE, why: Said::new("building.why.by_hand") };
                    let plan = self.find_streets(look, plan);
                    if matches!(&plan.what, ProjectWhat::Net { streets, .. } if streets.is_empty()) { return false; }
                    self.put_there(look, tray, town, plan.for_whom, plan.what, None, Vec::new());
                    return true;
                }
                if Named::of(look.facts).reservoir == Some(*build) {
                    // A lake wants a valley: the best one near the spot that was pointed at.
                    let near = look.given(&given::WATER_NEAR_M) * 2.0;
                    let Some(d) = cost::best_dam(look, town, *at, near, None, cost::DamFor::Water { m3: *size as f64 * 1.0e6 }, Party::Council(town)) else { return false };
                    self.put_there(look, tray, town, Party::Council(town), ProjectWhat::Dam { build: *build, reach: d.reach, along_m: d.along_m as f32, high_m: d.high_m as f32, main_m: 0.0 }, None, Vec::new());
                    return true;
                }
                let side = maths::sqrt((b.floor_m2 + b.yard_m2).max(20.0) * (*size as f64).max(0.01));
                let edge = Ring::rectangle(*at, side, side, 0.0);
                let gate = edge.0[0].toward(edge.0[1], 0.5);
                let work = look.land.ground_work(&edge, b.weighs_t_m2, look.facts);
                let plot = Plot { edge, gate, tract, work, to_boats_m: None, to_river_m: None };
                self.put_there(look, tray, town, Party::Council(town), ProjectWhat::Public { build: *build, size: *size }, Some(plot), Vec::new());
                true
            }
            EditWhat::Close { thing: Thing::Link(id) } => self.shut_link(look, tray, *id),
            EditWhat::Close { thing: Thing::Project(id) } => {
                if let Some(p) = self.project_mut(*id) {
                    p.over = Some(Over::GivenUp(Said::new("building.why.by_hand")));
                } else if let Some(i) = self.companies.iter().position(|c| c.id == *id && c.standing != Standing::Folded) {
                    for l in self.companies[i].links.clone() { self.shut_link(look, tray, l); }
                    let c = &mut self.companies[i];
                    c.next = None;
                    c.later.clear();
                    match c.under_way {
                        // What is left of that comes back first. Then the company has nothing any
                        // more, and winds itself up.
                        Some(p) => if let Some(p) = self.project_mut(p) { p.over = Some(Over::GivenUp(Said::new("building.why.by_hand"))); },
                        None => self.wind_up(look, i),
                    }
                } else {
                    return false;
                }
                true
            }
            EditWhat::Close { thing: Thing::Site(id) } => {
                let Some(s) = look.land.sites.get(*id).filter(|s| s.gone.is_none()) else { return false };
                // A works is closed by whoever runs works.
                if !matches!(s.what, SiteUse::Public(_) | SiteUse::Station | SiteUse::Harbour | SiteUse::Reservoir | SiteUse::Park) { return false; }
                crate::ground::leave(tray, SELF, *id, s);
                self.stops.retain(|x| x.site != Some(*id));
                if let (SiteUse::Harbour, Some(town)) = (s.what, s.town) { if !self.shut_quays.contains(&town) { self.shut_quays.push(town); } }
                true
            }
            _ => false,
        }
    }

    /// The player closes a way, and nobody lays it again. False when it is not there.
    fn shut_link(&mut self, look: &Look, tray: &mut Tray, id: LinkId) -> bool {
        let there = self.close_link(look, tray, id, Said::new("building.closed.by_hand"));
        if there { self.shut.push(id); }
        there
    }

    #[allow(clippy::too_many_arguments)]
    fn put_there(&mut self, look: &Look, tray: &mut Tray, town: TownId, for_whom: Party, what: ProjectWhat, plot: Option<Plot>, also: Vec<Also>) -> ProjectId {
        let plan = Plan { for_whom, purse: PurseId(0), town, what, plot, cost: Coin::NONE, a_year: ByYear::NONE, own: Coin::NONE, why: Said::new("building.why.by_hand") };
        let id = self.new_id();
        let key = begin::key_of_plan(look, &plan).and(key_of("by hand").0);
        let mut p = begin::by_hand(look, id, key, plan, also);
        p.go_to_the_ground(look, tray);
        self.add_project(p);
        id
    }
}
