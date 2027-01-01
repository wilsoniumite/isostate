//! The government, the laws and the councils of towns (design page 12).
//!
//! Knows: which answer to each question of law is in force, the treasury, each council.
//! Does not know: the future.
//! Laws are dated for now (Stella, 22 Dec 2026): each answer comes into force in its year
//! unless the player says otherwise. Who would gain and who would lose is reckoned all the
//! same, because the player wants to see it, and because a later politics will need it.
//! Decides: rates and taxes within the law, what to build and whom to hire.
//! Wants: hands, goods, projects, safe loans.
//! Writes: `laws`, `treasury`, `councils`, and its share of `effects`.
//!
//! What stands where:
//!
//! * `laws`: the book of laws. `would`: who would gain by another answer.
//! * `services`: the one list of what is kept for everybody, with every key named there.
//! * `hall`: a public purse with its people, stores and houses. The government has one,
//!   and so has each town.
//! * `chores`: what a hall has to do this month. `build`: what it has built. `roads`.
//! * `sums`: what is known of everybody's means. `visits`: taxes, pensions. `relief`: bread for whoever cannot buy it.
//! * `council`: a town's month. `treasury`: the government's, with the mint.
//! * `deeds`: the register of sold land, and the notaries who write it.
//! * `firms`: what the government takes over where the law says so.
//! * `told`: what the News says of taxes, loans and cuts, and why.
//! * `order`: how far the laws are heeded, by who is there to uphold them.
//!
//! # Why it should hold still
//!
//! Every rate moves half of the way to what is needed at each review, and what is needed is
//! the mean of a year. A higher rate is got round more, so there is a height at which
//! nothing more comes in; from there on less is paid out, to all alike, and nobody raises
//! it further. What towns build beyond the law they build only while people would give more
//! for it than it costs, one thing at a time, after saving for it.
//!
//! # What the shares on the board mean
//!
//! `water`, `drains`, `schools` and `beds` of a council are shares of what the town needs:
//! 1 is enough for everybody, 0 is none. `schools` counts only places that all pay for.

mod build;
mod cards;
mod chores;
mod council;
mod deeds;
mod firms;
mod given;
mod hall;
mod later;
mod laws;
mod order;
mod passed;
mod relief;
mod roads;
mod services;
mod slips;
mod sums;
mod told;
#[cfg(test)]
mod tests;
mod treasury;
mod usual;
mod visits;
mod would;

pub use given::GIVENS;
pub use later::keeps;
pub use laws::{laws_of, set_by};
pub use usual::{mints, usual};

/// Does this belong into a building that a council or the government keeps? By the list of
/// what they keep (`services`).
pub fn could_run(facts: &facts::Catalogue, recipe: RecipeId) -> bool {
    let Some(r) = facts.recipes.get(recipe) else { return false };
    !r.forbidden && !r.makes.is_empty() && r.runs_a_year > 0.0 && r.plant.is_some_and(|b| services::Service::of_build(facts, b).is_some())
}

use base::keep::Unreadable;
use base::*;
use board::{Call, Card, Custom, Done, EditWhat, EffectLines, LivingLine, Look, Night, Opening, Part, Start, StatePages, Thing, TownLine, Tray, TreasuryLine, WareLine};
use books::{BookAct, BookDone, Terms, Why};
use facts::Ware;
use hall::Hall;
use land::{GroundAct, GroundDone};
use serde::{Deserialize, Serialize};
use slips::{Asked, NO_ANSWER};

/// Is this something that a council or the government keeps, or the pipes that lead to it?
pub fn could_build(facts: &facts::Catalogue, build: BuildId) -> bool {
    services::Service::of_build(facts, build).is_some() || services::SERVICES.iter().any(|s| s.net.is_some_and(|n| facts.build(n) == Some(build)))
}

/// What a law has to set, and from and to how much, before a town keeps one of these. None for what it keeps for its own sake.
pub fn asked_by_law(facts: &facts::Catalogue, build: BuildId) -> Option<(&'static str, [f64; 2])> {
    let service = &services::SERVICES[services::Service::of_build(facts, build)?];
    match service.law() { "" => None, "law.relief.to" => Some(("law.relief.to", [2.0; 2])), law => Some((law, [f64::MIN_POSITIVE, f64::MAX])) }
}

/// All that this part remembers. Its insides are its own.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct State {
    pub(crate) book: laws::Book,
    /// The government's own purse and house, at its seat.
    pub(crate) hall: Hall,
    /// New land begins without a government.
    pub(crate) stands: bool,
    /// By how much the rates of the law are raised or lowered, all in step.
    pub(crate) level: f64,
    /// What each tax would take of a pound under each of its answers, for the page of laws ([`board::would_take`]). Reckoned anew every day.
    #[serde(skip)]
    pub(crate) would_take: Vec<(String, f64)>,
    /// Share of what it promised that it can pay.
    pub(crate) able: f64,
    pub(crate) short: bool,
    /// Pounds that towns would have of it for their water, drains and schools, beyond what lies idle in its chest; and what
    /// it has borrowed for them and not handed on yet, which is held in the chest.
    pub(crate) to_lend: f64,
    pub(crate) for_towns: f64,
    /// What the government has today for others ([`Hall::for_others`]), less what it has promised since this morning.
    pub(crate) spare: f64,
    /// Pounds that are struck today and in its chest tomorrow.
    pub(crate) at_mint: f64,
    /// What it still owes for silver, to whom, and into which purse as long as that is his.
    pub(crate) owes_for_silver: Vec<(Party, PurseId, Coin)>,
    pub(crate) told: told::Told,
    /// Since when nobody has sat at the desks of the government.
    pub(crate) empty: Option<Day>,
    /// How far people count on its court ([`TreasuryLine::court`]).
    pub(crate) court: f64,
    /// Rent that belongs to everybody and has not been handed out yet. It lies in the chest.
    pub(crate) pot: Coin,
    pub(crate) councils: Table<TownId, council::Council>,
    pub(crate) poor: Table<TownId, relief::Poor>,
    pub(crate) lacked: relief::Lacked,
    pub(crate) slips: slips::Slips,
    pub(crate) people: sums::Round<GroupId>,
    pub(crate) firms: sums::Round<FirmId>,
    /// What each group has bought since its last visit: all goods, and care.
    pub(crate) bought: Table<GroupId, [Coin; 2]>,
    /// The last full count, and the one being made.
    pub(crate) sums: sums::Sums,
    pub(crate) counting: sums::Sums,
    pub(crate) quarter: visits::Counting,
    pub(crate) works_ground: Table<TownId, f64>,
    pub(crate) wide: sums::Wide,
    /// What passed between people last year that a law has a say in.
    pub(crate) passed: passed::Passed,
    pub(crate) bare: Table<TownId, f64>,
    pub(crate) students: Table<TownId, f64>,
    pub(crate) roads: roads::Minders,
    /// Houses of the old country that have no ground yet: it is looked for on the first evening,
    /// when the streets lie that they stand along.
    pub(crate) of_old: Vec<build::OfOld>,
    /// The villages of the old country have their churches as soon as their lanes lie there.
    pub(crate) churches: bool,
    /// Those churches, and the year each was built.
    pub(crate) parish: Vec<(BuildId, SiteId, i16)>,
}

/// The town in which the government of an old country sits: the largest.
pub(crate) fn seat_of(opening: &Opening) -> Option<usize> { (0..opening.towns.len()).max_by_key(|i| (opening.towns[*i].people, std::cmp::Reverse(*i))) }

/// Where the universities of an old country stand: one to so many people, in the larger towns and
/// not always at the seat. Whether a region between two such numbers has one more is luck.
pub(crate) fn old_universities(look: &Look, opening: &Opening) -> Vec<usize> {
    if opening.beginning.start == Start::NewLand { return Vec::new(); }
    let whole: u32 = opening.towns.iter().map(|t| t.people + t.country_people).sum();
    let many = whole as f64 / look.given(&given::UNIVERSITY_FOR).max(1.0);
    let more = look.chance.who(key_of("government")).why("a university more").happens(many.fract());
    let mut order: Vec<usize> = (0..opening.towns.len()).collect();
    order.sort_by_key(|i| (std::cmp::Reverse(opening.towns[*i].people), *i));
    order.truncate(many as usize + usize::from(more));
    order
}

/// One ware in one town, if the board has it.
pub(crate) fn ware<'a>(look: &Look<'a>, t: TownId, ware: WareId) -> Option<&'a WareLine> {
    let wares = &look.board.wares;
    if t.index() < wares.rows() { wares.row(t).get(ware.index()) } else { None }
}

pub use chores::Pumps;

impl State {
    /// How the water works of the towns stand, those that have one.
    pub fn pumps(&self, look: &Look) -> Vec<Pumps> { self.councils.iter().filter(|(_, c)| c.stands).filter_map(|(_, c)| chores::pumps(&c.hall, look)).collect() }

    /// What each council saves for, beside each other what the law or the town comes to first and what the town would have for itself: in words
    /// of the facts, with pounds for all of it, what is laid by, and since when.
    pub fn saves_for(&self, look: &Look) -> Vec<(TownId, String, f64, f64, Day)> {
        let name = |b: BuildId| look.facts.builds[b].name.clone();
        let says = |w: &hall::Wish| match w.what {
            hall::Wished::House { build, size, .. } => format!("{} of {size:.2}{}", name(build), if w.paid > 0.0 { ", by law" } else { "" }),
            hall::Wished::Net { build, metres, .. } => format!("{:.1} km of {}", metres / 1000.0, name(build)),
            hall::Wished::Lake { build, high_m, .. } => format!("{} {high_m:.0} m high", name(build)),
            hall::Wished::Work { what } => format!("{what:?}").to_lowercase(),
        };
        let councils = self.councils.iter().filter(|(_, c)| c.stands);
        councils.flat_map(|(t, c)| c.hall.wish.iter().map(|w| (w, c.hall.laid_by + c.claim)).chain(c.hall.own.iter().map(|w| (w, c.hall.own_laid))).map(move |(w, laid)| (t, says(w), w.cost, laid, w.since))).collect()
    }

    /// As it stands when the old country is laid out. Purses, stores and sites are asked
    /// for on the tray like everything else.
    pub fn open(look: &Look, opening: &Opening, tray: &mut Tray) -> Self {
        let old = opening.beginning.start != Start::NewLand;
        let mut s = State { churches: old, book: laws::Book::open(look), level: 1.0, able: 1.0, stands: old, ..State::default() };
        s.book.nobody = !old;
        let seat = seat_of(opening);
        s.hall = Hall { who: Party::State, key: key_of("government"), town: seat.map(TownId::new), ..Hall::default() };
        let whole: u32 = opening.towns.iter().map(|t| t.people + t.country_people).sum();
        let schools = old_universities(look, opening);
        for (i, town) in opening.towns.iter().enumerate() {
            let t = TownId::new(i);
            let mut c = council::Council::new(look, t);
            // Which of the old towns can really keep a council shows within the first months.
            c.stands = old && town.what == board::Market::Town;
            if c.stands {
                c.hall.ask_for_purse(look, tray);
                let people = town.people as f64;
                let mut keys: Vec<&str> = services::OF_OLD.to_vec();
                // A house for its council where ground was kept for one when the streets were drawn. At the seat the government sits in it.
                if seat != Some(i) && town.kept.iter().any(|k| services::Service::of_build(look.facts, k.what).is_some_and(|n| services::SERVICES[n].key == services::HALL)) { keys.push(services::HALL); }
                // In a later year what the town has given itself since.
                for p in &town.public { if let Some(k) = services::Service::of_build(look.facts, p.what).map(|n| services::SERVICES[n].key).filter(|k| !keys.contains(k)) { keys.push(k); } }
                s.of_old.push(build::OfOld::new(c.hall.who, town, &keys, people, 0.0));
                if schools.contains(&i) && !opening.beginning.is_later() {
                    let students = look.given(&given::UNIVERSITY_FOR) / 1000.0;
                    s.of_old.push(build::OfOld::new(c.hall.who, town, &["university"], people, students));
                }
            }
            if c.stands { c.order = order::Order::of_old(); }
            s.councils.add(c);
        }
        if old { order::as_ever(&mut s, look, opening); } else { order::none_yet(&mut s, look.facts); }
        if let Some(i) = seat.filter(|_| old) {
            s.hall.ask_for_purse(look, tray);
            // An old country has had its judges for as long as anybody remembers.
            s.court = 1.0;
            s.of_old.push(build::OfOld::new(Party::State, &opening.towns[i], &services::OF_OLD_AT_SEAT, whole as f64, 0.0));
        }
        s
    }

    /// The part of its dues, taxes and payments alike, that the government's own clerks see to: with half of the
    /// clerks it needs it knocks at half of the doors.
    pub(crate) fn seen_to(&self) -> f64 { if self.book.forced { 1.0 } else { self.clerks_there() } }
    /// The part of the clerks it needs that it has.
    pub(crate) fn clerks_there(&self) -> f64 { self.hall.share_of(hall::Doing::Clerks).clamp(0.0, 1.0) }

    /// So much of `much` as the government can pay to others today.
    pub(crate) fn can_pay(&mut self, much: f64) -> f64 {
        let pays = much.min(self.spare).max(0.0);
        self.spare -= pays;
        pays
    }

    fn hall_of(&mut self, who: Party) -> Option<&mut Hall> {
        match who {
            Party::State => Some(&mut self.hall),
            Party::Council(t) => self.councils.get_mut(t).map(|c| &mut c.hall),
            _ => None,
        }
    }

    /// What was asked for on the tray, and what came of it.
    fn answers(&mut self, look: &Look, done: &Done, tray: &mut Tray) {
        self.at_mint = 0.0;
        for (_, tag, answer) in done.book.iter().filter(|a| public(a.0) && a.1 != NO_ANSWER) {
            match (self.slips.answer(*tag), answer) {
                (Some(Asked::ForAll(share)), BookDone::Paid(coin)) => self.pot += coin.share(share as f64),
                (Some(Asked::Silver(much)), BookDone::Ran(share)) => treasury::struck(self, look, tray, much, *share),
                // What the chest had not is paid out of what is struck next.
                (Some(Asked::ForSilver(to, much)), BookDone::Paid(coin)) if *coin < much => self.owes_for_silver.push((look.books.purse(to).owner, to, much - *coin)),
                _ => {}
            }
        }
        for (_, tag, answer) in done.ground.iter().filter(|a| public(a.0) && a.1 != NO_ANSWER) {
            let (whose, build, size, built) = match self.slips.answer(*tag) {
                Some(Asked::Ground { whose, build, size, built }) => (whose, build, size, built),
                Some(Asked::Church { build, built }) => {
                    if let Ok(GroundDone::Site(site)) = answer { self.parish.push((build, *site, built)); }
                    continue;
                }
                _ => continue,
            };
            // Where somebody else stands, that old house never was.
            let Ok(GroundDone::Site(site)) = answer else { continue };
            if let Some(h) = self.hall_of(whose) { build::add_place(h, look, build, size, *site, built, 0.0); }
        }
        self.slips.tidy(look.day);
    }

    /// Every coin that came into a public purse today or went out of one, and why
    /// (`TREATIES.md`, 5). Whoever builds, mends or lays roads takes theirs without being
    /// asked to, and this tells of it all the same.
    fn received(&mut self, look: &Look, done: &Done) {
        let silver = look.facts.good(services::SILVER).map(|g| look.facts.find.good_ware[g]);
        for r in done.received.iter().filter(|r| public(r.to) || public(r.from)) {
            let pounds = r.coin.to_f64();
            let why = match r.from {
                // Coin that comes from nobody is silver that was struck. What lies in a public chest on the first day was never taken in.
                Party::Nobody if self.at_mint > 0.0 => silver.map_or(r.why, Why::Bought),
                Party::Nobody => continue,
                _ => r.why,
            };
            if let Some(h) = self.hall_of(r.to) { h.took.add(why, pounds); }
            if let Some(h) = self.hall_of(r.from) { h.spent.add(why, pounds); }
        }
    }

    /// What people bought, for the tax on it and for care that is paid back; and what public
    /// bodies sold and agreed.
    fn trades(&mut self, look: &Look, done: &Done, tray: &mut Tray) {
        self.bought.grow_to(look.board.groups.len(), [Coin::NONE; 2]);
        let care: &[GoodId] = match look.facts.want(services::CARE) {
            Some(w) => &look.facts.find.serves[w],
            None => &[],
        };
        // The trades stand in the order of their buyers.
        let from = done.trades.partition_point(|t| t.buyer < Party::Group(GroupId(0)));
        let to = done.trades.partition_point(|t| t.buyer <= Party::Group(GroupId(u32::MAX)));
        for t in &done.trades[from..to] {
            let (Party::Group(g), Ware::Good(good)) = (t.buyer, look.facts.wares[t.ware]) else { continue };
            self.bought.grow_to(g.index() + 1, [Coin::NONE; 2]);
            let b = &mut self.bought[g];
            b[0] += t.coin;
            if care.contains(&good) { b[1] += t.coin; }
            if let Some(h) = Some(t.seller).filter(|s| public(*s)).and_then(|s| self.hall_of(s)) {
                match h.sold.iter_mut().find(|s| s.0 == good) {
                    Some(s) => s.1 += t.amount.to_f64(),
                    None => h.sold.push((good, t.amount.to_f64())),
                }
            }
        }
        // Councils and the government stand behind everybody else in that order, together.
        let first = done.trades.partition_point(|t| t.buyer < Party::Council(TownId(0)));
        let law = look.facts.good(deeds::LAW).map(|g| look.facts.find.good_ware[g]);
        let silver = look.facts.good(services::SILVER);
        for t in done.trades[first..].iter().filter(|t| t.buyer == Party::State && silver.is_some_and(|s| look.facts.wares[t.ware] == Ware::Good(s))) { treasury::pays_in_full(self, look, tray, t); }
        for t in done.trades[first..].iter().take_while(|t| t.buyer <= Party::State) {
            if let Ware::Good(good) = look.facts.wares[t.ware] && let Some(h) = self.hall_of(t.buyer) {
                if Some(t.ware) == law && matches!(t.buyer, Party::Council(_)) { h.held = (h.held - t.coin.to_f64()).max(0.0); } else { h.served(look, good, t.amount, tray); }
            }
            if let (Ware::Loan(_), Party::State) = (look.facts.wares[t.ware], t.buyer) {
                let rate = t.deal.and_then(|d| look.books.get_deal(d)).and_then(|d| if let Terms::Loan { rate, .. } = d.terms { Some(rate) } else { None });
                self.told.borrowed(look, tray, t.amount.to_f64(), rate.unwrap_or_default(), self.to_lend);
                // What was asked for in the name of the towns is not spent on clerks.
                let theirs = t.amount.to_f64().min(self.to_lend);
                (self.to_lend, self.for_towns, self.hall.held) = (self.to_lend - theirs, self.for_towns + theirs, self.hall.held + theirs);
            }
            if let Some(h) = self.hall_of(t.buyer) { h.took_on(look, t); }
        }
    }

    /// Whose a house is that has been built. What the player puts down in a town is for its council; but judges are the government's, and where there is one it sends them to
    /// no court but its own. One that stood there before is taken over when it begins ([`treasury::takes_over`]).
    fn whose(&self, look: &Look, for_whom: Party, what: &board::ProjectWhat) -> Party {
        let is_of_the_seat = matches!(what, board::ProjectWhat::Public { build, .. } if services::Service::of_build(look.facts, *build).is_some_and(|s| services::SERVICES[s].whose == services::Whose::Seat));
        if is_of_the_seat && self.stands && self.hall.purse.is_some() { Party::State } else { for_whom }
    }

    fn calls(&mut self, look: &Look, done: &Done, tray: &mut Tray) {
        for call in &done.calls {
            match call {
                Call::Opened { owner, purse, store } => {
                    if let Some(h) = self.hall_of(*owner) {
                        // Whoever comes to own something in another town is given a purse there as
                        // well. A hall hires and buys at home, and a stall takes no coin that lies in
                        // another town, so with that purse for its own it would never hire again.
                        let home = |p: &PurseId| look.books.get_purse(*p).is_some_and(|p| Some(p.home) == h.town);
                        if h.purse.as_ref().is_some_and(home) && !home(purse) { continue; }
                        h.purse = Some(*purse);
                        h.store = Some(*store);
                    }
                }
                Call::Built { for_whom, what, site, cost, .. } if public(*for_whom) => {
                    let whose = self.whose(look, *for_whom, what);
                    if let Some(site) = site.filter(|_| whose != *for_whom) { tray.ground(*for_whom, NO_ANSWER, GroundAct::Hand { site, to: whose }); }
                    if let Some(h) = self.hall_of(whose) { build::built(h, look, what, *site, *cost); }
                }
                Call::GivenUp { for_whom, what, .. } if public(*for_whom) => {
                    if let Some(h) = self.hall_of(*for_whom) { build::given_up(h, what); }
                }
                Call::TownGone { town, into } => self.town_ends(look, tray, *town, *into),
                _ => {}
            }
        }
    }

    /// Everything a town's council had goes to the town that takes it in, or where that has no council to the nearest that has one, however far:
    /// whatever comes to it later goes there too (`world/over.rs`), and the government has no use for the lamps of a village.
    fn town_ends(&mut self, look: &Look, tray: &mut Tray, town: TownId, into: Option<TownId>) {
        self.roads.town_ends(town);
        let Some(c) = self.councils.get_mut(town) else { return };
        let mut c = std::mem::take(c);
        let from = Party::Council(town);
        c.hall.posts.all_go(|act| tray.book(from, NO_ANSWER, act));
        // Where there is no council at all, the government has it.
        let (to, home) = match (into.filter(|i| self.councils.get(*i).is_some_and(|c| c.stands)).or_else(|| look.board.next_town(town, |t| self.councils.get(t).is_some_and(|c| c.stands))), self.hall.town) {
            (Some(into), _) => (Party::Council(into), into),
            (None, Some(seat)) if self.hall.purse.is_some() => (Party::State, seat),
            _ => return,
        };
        tray.book(from, NO_ANSWER, BookAct::PassOn { from, to, home });
        tray.ground(from, NO_ANSWER, GroundAct::PassOn { from, to });
        tray.way(from, NO_ANSWER, ways::WayAct::PassOn { from, to });
        if let Some(h) = self.hall_of(to) {
            h.places.extend(c.hall.places);
            // Not what has fallen down: the hall that takes them over would ask only on its own day in the year.
            h.forget_ruins(look);
        }
    }
}

/// Is this one of the public purses?
fn public(who: Party) -> bool { matches!(who, Party::State | Party::Council(_)) }

impl State {
    /// Its pages of the board. `towns` and `living` are those of last night, for both are written after the laws.
    pub fn post(&self, night: &Night, mine: &mut StatePages, mut effects: EffectLines, towns: &Table<TownId, TownLine>, living: &Table<TownId, LivingLine>) {
        *mine.laws = self.book.lines(|law| order::kept(self, night, towns, law));
        let mut laws = self.book.posted(night.facts);
        // How high the four taxes stand together: each takes its part in the mix times this.
        if self.stands {
            laws.push((board::TAX_LEVEL.to_string(), None, board::Change::To(self.level)));
            laws.extend(self.would_take.iter().map(|(name, rate)| (name.clone(), None, board::Change::To(*rate))));
        }
        effects.put(None, laws.into_iter());
        effects.grow_to(self.councils.len());
        // What nobody upholds in a town stands on its own page, which is read before that of the region.
        for (t, c) in self.councils.iter() { effects.put(Some(t), if self.book.forced { Vec::new() } else { order::posted(&c.order, night.facts) }.into_iter()); }

        let coin = |h: &Hall| h.purse.map_or(Coin::NONE, |p| night.books.can_pay(p));
        *mine.treasury = TreasuryLine {
            coin: coin(&self.hall),
            free: Coin::from_f64(self.hall.for_others(night.books, night.givens)),
            owes: self
                .hall
                .loans(night.books)
                .into_iter()
                .filter_map(|d| match night.books.deal(d).terms {
                    Terms::Loan { owed, .. } => Some(owed),
                    _ => None,
                })
                .sum(),
            took: self.hall.took.a_month(),
            spent: self.hall.spent.a_month(),
            seat: self.hall.town.filter(|_| self.stands),
            court: self.court as f32,
            mint: mints(night.givens, night.facts).filter(|_| self.stands),
            clerks: if self.stands { self.clerks_there() as f32 } else { 0.0 },
            hands: (self.hall.posts.hours() / cost::usual_day(night.givens, Custom { towns, living, effects: &effects })) as f32,
        };
        mine.councils.grow_to(self.councils.len(), Default::default());
        mine.over.extend(self.councils.iter().filter_map(|(t, c)| Some((t, c.ended?))));
        for (t, c) in self.councils.iter() { mine.councils[t] = board::CouncilLine { coin: coin(&c.hall), poor: self.poor.get(t).map(|p| p.line).unwrap_or_default(), ..c.line(night.givens) }; }
        // The churches of its villages stand on a council's list behind its own houses.
        for (build, site, built) in &self.parish {
            let Some(s) = night.land.sites.get(*site).filter(|s| s.gone.is_none()) else { continue };
            if let Party::Council(t) = s.holder && let Some(line) = mine.councils.get_mut(t) { line.public.push((*build, *site, *built)); }
        }
    }
}

impl Part for State {
    fn name(&self) -> &'static str { "state" }
    fn givens(&self) -> &'static [&'static Given] { GIVENS }

    fn engage(&mut self, look: &Look, opening: &Opening, tray: &mut Tray) {
        if opening.beginning.start == Start::NewLand || opening.year.is_empty() { return; }
        let force = self.book.in_force(look.facts);
        visits::count_all(self, look, opening);
        council::as_ever(self, look, tray, &force);
        treasury::as_ever(self, look, tray, &force);
    }

    fn act(&mut self, look: &Look, tray: &mut Tray) {
        self.book.forced = look.given(&given::LAWS_FORCED) > 0.5;
        let was = self.book.in_force(look.facts);
        self.book.today(look, tray);
        let now = self.book.in_force(look.facts);
        treasury::shared_anew(self, look, &was, &now);
        council::keep_up(self, look);
        order::today(self, look, tray);
        self.book.nobody = !self.stands;
        let force = self.book.in_force(look.facts);
        let councils = &self.councils;
        self.roads.today(look, &|t| councils.get(t).is_some_and(|c| c.stands));
        self.spare = self.hall.for_others(look.books, look.givens);
        visits::today(self, look, tray, &force);
        firms::today(self, look, tray, &force);
        treasury::today(self, look, tray, &force);
        council::today(self, look, tray, &force);
        would::today(self, look);
    }

    fn hear(&mut self, look: &Look, done: &Done, tray: &mut Tray) {
        for old in std::mem::take(&mut self.of_old) { build::of_old(self, look, tray, &old); }
        // As soon as the lanes of the villages lie there, for a churchyard has its place beside them. When the churches were given theirs a round earlier, every fortieth stood where a
        // lane came afterwards, and past that no cart found into the village.
        if self.churches && look.board.villages_alive().any(|(_, v)| !look.land.streets_in(&base::geo::Bounds::of(&[v.at]), look.day).is_empty()) {
            self.churches = false;
            build::village_churches(self, look, tray);
        }
        self.calls(look, done, tray);
        // While it still stands there what was at the mint today ([`Self::at_mint`]).
        self.received(look, done);
        self.answers(look, done, tray);
        self.passed.hear(look, done);
        deeds::hear(self, look, done, tray);
        self.trades(look, done, tray);
    }

    fn edit(&mut self, look: &Look, edit: &EditWhat, tray: &mut Tray) -> bool {
        match edit {
            EditWhat::Law { law, answer } => {
                let was = self.book.in_force(look.facts);
                let heard = self.book.set(look, tray, *law, *answer, true);
                let now = self.book.in_force(look.facts);
                treasury::shared_anew(self, look, &was, &now);
                heard
            }
            // A public building put down or pulled down by the player is `building`'s to make.
            // It is heard of when it stands, or missed when it is gone.
            _ => false,
        }
    }

    fn card(&self, look: &Look, thing: Thing) -> Option<Card> {
        match thing {
            Thing::Law(id) => cards::law(self, look, id),
            Thing::Site(id) => cards::site(self, look, id),
            _ => None,
        }
    }

    fn thinks(&self, look: &Look, who: Party) -> Vec<(String, f64)> { cards::thinks(self, look, who) }

    fn check(&self, look: &Look) -> Vec<String> {
        let mut out: Vec<String> = build::unknown(look).iter().map(|k| format!("{k} is not in the facts any more")).collect();
        let odd = |x: f64| !x.is_finite() || x < 0.0;
        if odd(self.level) || odd(self.able) { out.push(format!("taxes stand at {} and pay out {}", self.level, self.able)); }
        if self.pot < Coin::NONE { out.push("everybody's rent is below nothing".to_string()); }
        for (t, c) in self.councils.iter() {
            if odd(c.rate) { out.push(format!("the rate of town {} is {}", t.0, c.rate)); }
            if odd(c.hall.need) || odd(c.grant) { out.push(format!("town {} needs {} and is owed {}", t.0, c.hall.need, c.grant)); }
        }
        out
    }

    fn names(&self, each: &mut dyn FnMut(&base::leaves::Place, Name)) { base::leaves::names(self, each) }
    fn remembers(&self) -> &'static [(&'static str, &'static str)] {
        &[("firms.days", "on which day of the quarter whose turn is: whoever is no more by then is passed over"), ("people.days", "the same of the month")]
    }
    fn keep(&self) -> Vec<u8> { base::keep::to_bytes(self) }
    fn fetch(&mut self, bytes: &[u8]) -> Result<(), Unreadable> { *self = base::keep::from_bytes(bytes)?; Ok(()) }
}
