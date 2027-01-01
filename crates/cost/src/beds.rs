//! Where somebody sleeps: one answer for whoever counts who lives in a street, in a village or on a farm (`towns`), and for whoever asks who goes along
//! when a piece of land gets another market (`people`).
//!
//! It goes by rooms and never by work. For a long time a new market was given as many people as the fields round it asked for, ten heads to a hand. In
//! eleven of fifteen towns that were watched not half of them, and in most not a sixth, had a room there: they came on paper, went on living where
//! they had always lived, and when their leases ran out all of them bid for the few rooms that there were.

use rayon::prelude::*;
use crate::rooms_in;
use base::*;
use board::{GroupLine, Look};
use books::{BookAct, Leased, Terms};
use land::Row;
use std::collections::BTreeMap;

/// Where somebody has his bed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Bed {
    /// In a street or a lane, in rooms that they rent there or in a house of their own.
    Street(StreetId),
    /// In a house on the farms of their town.
    Farm,
    /// With others who live as they do: they have a roof, and no room.
    Lodged,
    /// They have no roof at all.
    Open,
}

/// Where the people of a group sleep, and how large a part of all of them does so there. Whoever lives in is with the houses in which he serves, by the hours for
/// which each of them keeps him.
pub fn beds(look: &Look, id: GroupId) -> Vec<(Bed, f64)> { Sleeps::of(look).beds(id) }

/// The same for whoever asks for many groups on one evening: half a town may keep the same maids, and nobody goes through its leases twice.
pub struct Sleeps<'a> { look: &'a Look<'a>, own: BTreeMap<GroupId, Own> }

/// Of those of a group who do not live in, the part without a roof, and in how many rooms the others live where and in all.
struct Own { open: f64, rooms: Vec<(Bed, f64)>, all: f64 }

impl<'a> Sleeps<'a> {
    pub fn of(look: &'a Look<'a>) -> Sleeps<'a> { Sleeps { look, own: BTreeMap::new() } }

    /// Whoever will ask for all of a town has them looked up side by side: each goes through leases of its own.
    pub fn look_up(&mut self, ids: &[GroupId]) {
        let look = self.look;
        self.own.extend(ids.par_iter().filter_map(|id| Some((*id, Own::of(look, *id, look.board.groups.get(*id)?)))).collect::<Vec<_>>());
    }

    pub fn beds(&mut self, id: GroupId) -> Vec<(Bed, f64)> {
        let look = self.look;
        let Some(line) = look.board.groups.get(id) else { return Vec::new() };
        let mut out = List::default();
        let lives_in = line.serves.clamp(0.0, 1.0) as f64;
        self.in_their_own(id, line, 1.0 - lives_in, &mut out);
        if lives_in <= 0.0 { return out.beds; }
        let houses: Vec<(GroupId, f64)> = look.books.is_owed(Party::Group(id)).into_iter().map(|d| look.books.deal(d)).filter(|d| d.ended.is_none()).filter_map(|d| match (d.from, &d.terms) {
            (Party::Group(of), Terms::Job { hours_a_day, .. }) => Some((of, hours_a_day.to_f64())),
            _ => None,
        }).collect();
        let hours: f64 = houses.iter().map(|h| h.1).sum();
        if hours <= 0.0 { out.put(Bed::Lodged, lives_in); }
        for (of, h) in houses.into_iter().filter(|h| h.1 > 0.0) { if let Some(line) = look.board.groups.get(of) { self.in_their_own(of, line, lives_in * h / hours, &mut out); } }
        out.beds
    }

    /// Those of a group who do not live in, who are so large a part of whoever is asked about.
    fn in_their_own(&mut self, id: GroupId, line: &GroupLine, part: f64, out: &mut List) {
        if part <= 0.0 { return; }
        let look = self.look;
        let own = self.own.entry(id).or_insert_with(|| Own::of(look, id, line));
        out.put(Bed::Open, part * own.open);
        let roofed = part * (1.0 - own.open);
        if own.all <= 0.0 { out.put(Bed::Lodged, roofed); }
        for (bed, n) in &own.rooms { out.put(*bed, roofed * n / own.all); }
    }
}

impl Own {
    fn of(look: &Look, id: GroupId, line: &GroupLine) -> Own {
        let who = Party::Group(id);
        let n = (line.women + line.men + line.children) as f64 * (1.0 - line.serves.clamp(0.0, 1.0) as f64);
        // Never more in a room than can lie in one: `people` say who has no roof (`GroupLine::roofless`).
        let open = if n > 0.0 { (line.roofless as f64 / n).min(1.0) } else { 0.0 };
        let mut rooms = List::default();
        for id in look.books.owes(who) {
            let deal = look.books.deal(id);
            // Families rent rooms to live in and nothing else: a shop is its firm's.
            if let (None, Terms::Lease { what: Leased::Rooms { street, rooms: n }, .. }) = (deal.ended, &deal.terms) { rooms.put(Bed::Street(*street), *n as f64); }
        }
        for id in look.land.houses_of(who) {
            let Some(street) = look.land.streets.get(id).filter(|s| s.gone.is_none()) else { continue };
            for h in street.houses.iter().filter(|h| h.own > 0 && h.owner == who) { rooms.put(Bed::Street(id), rooms_in(look.facts, h.build, h.storeys) * h.own as f64); }
        }
        rooms.put(Bed::Farm, line.farm_rooms.max(0.0) as f64);
        Own { open, all: rooms.beds.iter().map(|r| r.1).sum(), rooms: rooms.beds }
    }
}

/// Rooms of a street in which nobody lives: those of all houses without their owner in them, less all that are let there by this morning. Which houses stand empty is written down on the days on
/// which rooms are let, before that market, so for some days after it a house may stand there as empty that has a tenant.
pub fn not_let(look: &Look, street: StreetId) -> f64 {
    let Some(s) = look.land.streets.get(street).filter(|s| s.gone.is_none()) else { return 0.0 };
    let all: f64 = s.houses.iter().map(|h| rooms_in(look.facts, h.build, h.storeys) * h.for_others() as f64).sum();
    let rooms = |id: &DealId| if let Terms::Lease { what: Leased::Rooms { rooms, .. }, .. } = look.books.deal(*id).terms { rooms as f64 } else { 0.0 };
    all - look.books.let_in(street).iter().map(rooms).sum::<f64>()
}

/// What is to be written in the books when a river or a new way takes houses of a street, so many of each of these rows (`down`). Their landlord has fewer rooms there from
/// then on. Where he has let more than he has left, the youngest of his leases end, the last of them in part, and whoever lived there looks for a room elsewhere: for a long
/// time they went on paying for one that was not there. Each with the landlord, who is to ask for it.
pub fn tenants_go(look: &Look, street: StreetId, down: &[(Row, u32)]) -> Vec<(Party, BookAct)> {
    let Some(s) = look.land.streets.get(street) else { return Vec::new() };
    // By landlord, rooms for others that he loses and those that he has left.
    let mut has: BTreeMap<Party, [f64; 2]> = BTreeMap::new();
    for h in &s.houses {
        let rooms = |houses: u32| rooms_in(look.facts, h.build, h.storeys) * houses as f64;
        let goes = down.iter().filter(|d| d.0 == h.row()).map(|d| d.1).sum::<u32>().min(h.for_others());
        let x = has.entry(h.owner).or_default();
        *x = [x[0] + rooms(goes), x[1] + rooms(h.for_others() - goes)];
    }
    let mut out = Vec::new();
    for (landlord, [goes, stays]) in has.into_iter().filter(|x| x.1[0] > 0.0) {
        let lease = |id: DealId| {
            let d = look.books.deal(id);
            match d.terms { Terms::Lease { what: Leased::Rooms { street: of, rooms }, a_month } if of == street && d.ended.is_none() => Some((d.since, id, rooms, a_month, d.until)), _ => None }
        };
        let mut leases: Vec<_> = look.books.is_owed(landlord).into_iter().filter_map(lease).collect();
        leases.sort_by_key(|l| std::cmp::Reverse((l.0, l.1)));
        // Rooms are let whole.
        let mut over = (leases.iter().map(|l| l.2 as f64).sum::<f64>() - stays).min(goes).round().max(0.0) as u32;
        for (_, deal, rooms, a_month, until) in leases {
            if over == 0 { break; }
            let less = over.min(rooms);
            over -= less;
            let left = rooms - less;
            let a_month = ByMonth::of(a_month.to_f64().0 * left as f64 / rooms.max(1) as f64).kept();
            out.push((landlord, if left == 0 { BookAct::End { deal } } else { BookAct::Alter { deal, terms: Terms::Lease { what: Leased::Rooms { street, rooms: left }, a_month }, until } }));
        }
    }
    out
}

/// Beds in the order in which they were found, each once. A group rents in hundreds of lanes, so each knows its place in the list.
#[derive(Default)]
struct List { beds: Vec<(Bed, f64)>, at: BTreeMap<Bed, usize> }

impl List {
    fn put(&mut self, bed: Bed, n: f64) {
        if n <= 0.0 { return; }
        let i = *self.at.entry(bed).or_insert(self.beds.len());
        if i == self.beds.len() { self.beds.push((bed, 0.0)); }
        self.beds[i].1 += n;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use books::{Books, Deal};
    use land::{Houses, Street, StreetPlan};

    /// Houses of four rooms, all with one landlord, of which one stands empty. The river takes three of them, and with two go the leases of eight rooms: the youngest
    /// lease, and a part of the one before it. Of the empty one two rooms are let after that, by somebody who has sold his own house there since.
    #[test]
    fn with_the_house_goes_the_lease() {
        let mut facts = facts::Catalogue::default();
        facts.builds.add(facts::Build {
            key: Key(1), name: "cottage".into(), kind: facts::BuildKind::Home, parts: Vec::new(), hours: Vec::new(), floor_m2: 40.0, yard_m2: 40.0, steepest: 1.0, weighs_t_m2: 1.0, months: 3.0, sizes: [1.0; 2],
            crew: Vec::new(), knows: Vec::new(), mine: None, high_m: 0.0, span_m: 0.0, rooms: 4.0, storeys: [1; 2], leaks_warmth: 1.0, within: false, own_hands: false, for_oneself: false, mark: Mark::Chosen, told: 0,
        });
        let [landlord, tenant] = [0, 1].map(|n| Party::Group(GroupId(n)));
        let houses = Houses { build: BuildId(0), material: None, built: 1750, storeys: 1, count: 6, empty: 1, own: 0, owner: landlord, worn: [0; 2] };
        let mut land = land::Land::default();
        let street = land.streets.add(Street {
            key: Key::default(), town: TownId(0), line: Line::default(), plan: StreetPlan::Row, half_m: 5.0, deep_m: 20.0, laid: Day(0), gone: None, front_m: 200.0, built_m: 30.0, houses: vec![houses], fallen: Vec::new(),
        });
        let mut books = Books::default();
        let [to_purse, from_purse] = [landlord, tenant].map(|p| books.open_purse(p, TownId(0)));
        let lease = |since: i32, rooms: u32, to: Party, to_purse: PurseId| {
            let terms = Terms::Lease { what: Leased::Rooms { street, rooms }, a_month: ByMonth::of(Coin(rooms as i64 * ONE)) };
            BookAct::Agree(Deal { key: Key(since as u64), from: tenant, from_purse, to, to_purse, terms, since: Day(since), until: Some(Day(700)), every: 30, behind: Coin::NONE, missed: 0, ended: None })
        };
        for (since, rooms) in [(1, 10), (2, 6), (3, 4)] { books.act(lease(since, rooms, landlord, to_purse), Day(since)); }
        let (givens, board, ways) = (Givens::default(), board::Board::default(), ways::Ways::default());
        let look = Look { day: Day(4), facts: &facts, givens: &givens, board: &board, books: &books, land: &land, ways: &ways, chance: Chance::new(1) };
        assert_eq!(not_let(&look, street), 4.0);
        let acts: Vec<BookAct> = tenants_go(&look, street, &[(houses.row(), 3)]).into_iter().map(|a| a.1).collect();
        let [BookAct::End { deal: youngest }, BookAct::Alter { deal: before, terms: Terms::Lease { what: Leased::Rooms { rooms: 2, .. }, a_month }, .. }] = acts[..] else { panic!("{acts:?}") };
        assert_eq!([youngest, before].map(|d| books.deal(d).since), [Day(3), Day(2)]);
        assert_eq!(a_month, ByMonth::of(Coin(2 * ONE)));
        // Where only the empty one goes nobody has to.
        assert!(tenants_go(&look, street, &[(houses.row(), 1)]).is_empty());
        let mut books = books.clone();
        let sold = Party::Group(GroupId(2));
        let to_purse = books.open_purse(sold, TownId(0));
        books.act(lease(4, 2, sold, to_purse), Day(4));
        assert_eq!(not_let(&Look { books: &books, ..look }, street), 2.0);
    }
}
