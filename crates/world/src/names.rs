//! Who stands in whose list, and which of them are no more.
//!
//! A family that has moved in with another, a market that has ended, a road that was cut in two: whoever goes says so on the board, and still his name may stand
//! in the memory of any of the nine parts, where somebody waits for him. So each part gives out every name that it keeps ([`board::Part::names`]), and which of its
//! lists may name the dead ([`board::Part::remembers`]). Slow, and nothing in the game asks for it.

use crate::World;
use base::*;
use std::collections::BTreeMap;

/// One list of one part, or one kind of name in it.
#[derive(Clone, Debug, Default)]
pub struct Named {
    pub part: &'static str,
    pub list: String,
    /// How many names stand in it, and how many of them are of those who have been gone for longer than was asked.
    pub names: usize,
    pub gone: usize,
    /// And how many of such stand in the row of somebody who is no more himself: whose a works was that is gone. That is history, and nobody waits for them.
    pub among_the_gone: usize,
    /// The one who has been gone for longest: in which row he stands, who it is and since when.
    pub first: Option<(String, Name, Day)>,
    /// Why the dead may stand there, if they may.
    pub why: Option<&'static str>,
}

impl World {
    /// All lists of the nine parts in which anybody or any place is named, and in each how many have been gone for longer than so many days.
    pub fn named(&self, longer_than: i32) -> Vec<Named> {
        let look = look!(self);
        let merchants = self.gone();
        // Of a merchant who was struck off the list nobody knows any more when he ended.
        // And a council that can pay for nobody while its town stands may sit again next year.
        let rests = |name: Name| matches!(name, Name::Party(Party::Council(town)) if look.gone_since(Name::Town(town)).is_none());
        let since = |name: Name| look.gone_since(name).filter(|_| !rests(name)).or_else(|| matches!(name, Name::Party(who @ Party::Merchant(_)) if merchants(who)).then_some(Day(0)));
        let mut out = Vec::new();
        for part in self.parts.all() {
            let mut lists: BTreeMap<(String, &'static str), Named> = BTreeMap::new();
            part.names(&mut |place, name| {
                let (list, kind) = (place.list(), kind(name));
                let of = lists.entry((list, kind)).or_insert_with_key(|(list, _)| {
                    let why = part.remembers().iter().find(|r| list.strip_prefix(r.0).is_some_and(|rest| rest.is_empty() || rest.starts_with(['.', '[']))).map(|r| r.1);
                    Named { part: part.name(), list: format!("{list}: {kind}"), why, ..Named::default() }
                });
                of.names += 1;
                let Some(went) = since(name).filter(|went| self.day - *went > longer_than) else { return };
                if place.whose().iter().any(|who| since(*who).is_some()) { of.among_the_gone += 1; return; }
                of.gone += 1;
                if of.first.as_ref().is_none_or(|f| went < f.2) { of.first = Some((place.row(), name, went)); }
            });
            out.extend(lists.into_values());
        }
        // And what somebody who is there still has in a town that is not.
        let [mut purses, mut stores, mut on_the_road] = ["coin of the living in a town", "goods of the living in a town", "goods of merchants in a town"].map(|list| Named { part: "books", list: list.to_string(), ..Named::default() });
        on_the_road.why = Some("what was on the road to him when the town ended has first to come, and goes on within the week");
        purses.why = Some("what is still owed to him there comes in there, and goes on within the week; and a bank that shut with its town is wound up there");
        let has = |to: &mut Named, who: Party, town: TownId, much: String| {
            to.names += 1;
            let Some(went) = look.gone_since(Name::Town(town)).filter(|went| self.day - *went > longer_than && since(Name::Party(who)).is_none()) else { return };
            to.gone += 1;
            if to.first.is_none() { to.first = Some((format!("{who:?} with {much}"), Name::Town(town), went)); }
        };
        for (_, p) in self.books.purses().filter(|p| p.1.coin.is_some()) { has(&mut purses, p.owner, p.home, format!("{:.2} pounds", p.coin.to_f64())); }
        for (_, s) in self.books.stores().filter(|s| s.1.goods.iter().any(|g| g.1.is_some())) { has(if matches!(s.owner, Party::Merchant(_)) { &mut on_the_road } else { &mut stores }, s.owner, s.town, format!("{} goods", s.goods.len())); }
        out.extend([purses, stores, on_the_road]);
        out
    }
}

impl World {
    /// Everybody and everything that has a line of its own on the board, on the land or among the ways.
    fn all_names(&self) -> impl Iterator<Item = Name> + '_ {
        let b = &self.board;
        let parties = (b.groups.ids().map(Party::Group)).chain(b.works.ids().map(Party::Works)).chain(b.firms.ids().map(Party::Firm)).chain(b.banks.ids().map(Party::Bank)).chain(b.projects.ids().map(Party::Project));
        let of_towns = b.towns.ids().flat_map(|t| [Name::Party(Party::Farms(t)), Name::Party(Party::Council(t)), Name::Town(t)]);
        let places = b.villages.ids().map(Name::Village).chain(self.land.tracts.ids().map(Name::Tract)).chain(self.land.sites.ids().map(Name::Site)).chain(self.land.streets.ids().map(Name::Street)).chain(self.ways.links.ids().map(Name::Link));
        parties.chain(b.over.iter().map(|o| o.0).filter(|who| matches!(who, Party::Merchant(_)))).map(Name::Party).chain(of_towns).chain(places)
    }

    /// How many of each kind have been gone for longer than so many days.
    pub fn ended(&self, longer_than: i32) -> BTreeMap<&'static str, usize> {
        let look = look!(self);
        let mut out = BTreeMap::new();
        for name in self.all_names().filter(|n| look.gone_since(*n).is_some_and(|since| self.day - since > longer_than)) { *out.entry(kind(name)).or_default() += 1; }
        out
    }

    /// Whoever or whatever is no more and of whom the board ([`board::now`]) says that another goes on than the part does to which he belongs, with both answers.
    pub fn of_two_minds(&self) -> Vec<(&'static str, Name, Option<Name>, Option<Name>)> {
        let look = look!(self);
        let parts = self.parts.all();
        let both = |name: &Name| parts.iter().filter_map(|p| Some((p.name(), *name, p.goes_by(*name)?, look.now(*name)))).filter(|x| x.2 != x.3).collect::<Vec<_>>();
        self.all_names().filter(|n| look.gone_since(*n).is_some()).flat_map(|n| both(&n)).collect()
    }
}

fn kind(name: Name) -> &'static str {
    match name {
        Name::Party(who) => match who {
            Party::Group(_) => "families",
            Party::Farms(_) => "farms",
            Party::Works(_) => "works",
            Party::Firm(_) => "firms",
            Party::Merchant(_) => "merchants",
            Party::Bank(_) => "banks",
            Party::Council(_) => "councils",
            Party::Project(_) => "projects",
            Party::Nobody | Party::State | Party::Hand => "others",
        },
        Name::Town(_) => "towns",
        Name::Village(_) => "villages",
        Name::Tract(_) => "land",
        Name::Site(_) => "sites",
        Name::Street(_) => "streets",
        Name::Link(_) => "ways",
    }
}
