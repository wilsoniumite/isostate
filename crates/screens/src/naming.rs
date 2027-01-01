//! What everything is called. Whatever is named by an id in a phrase, on a card or in a
//! tooltip gets its name here, in the reader's language and as it is called now.

use base::*;
use board::{LivesOn, Thing};
use facts::{Catalogue, GroundKind, LoanKind, Measure, RoomKind, Ware};
use land::SiteUse;
use record::Sight;
use ui::{Named, Words};
use ways::NodeWhat;

/// Everything a name can come from. Before a game there is no sight, and before the physics
/// are worked out there are no facts.
#[derive(Clone, Copy)]
pub(crate) struct Names<'a> {
    pub words: &'a Words,
    pub facts: Option<&'a Catalogue>,
    pub sight: Option<&'a Sight>,
    /// What the player calls things that have no name on the board.
    pub given: Option<&'a crate::given::Given>,
}

impl Named for Names<'_> {
    fn name(&self, arg: &Arg) -> Option<String> {
        if let Some(name) = thing_of(arg).and_then(|t| self.given_to(t)) { return Some(name); }
        let f = self.facts;
        Some(match arg {
            Arg::Good(g) => self.key("good", &f?.goods.get(*g)?.name),
            Arg::Recipe(r) => self.recipe(*r)?,
            Arg::Build(b) => self.key("build", &f?.builds.get(*b)?.name),
            Arg::Trade(t) => self.key("trade", &f?.trades.get(*t)?.name),
            Arg::Want(w) => self.key("want", &f?.wants.get(*w)?.name),
            Arg::Idea(i) => self.key("idea", &f?.ideas.get(*i)?.name),
            Arg::Law(l) => self.key("law", &f?.laws.get(*l)?.name),
            Arg::Ore(o) => self.key("ore", &f?.ores.get(*o)?.name),
            Arg::WayKind(k) => self.key("way", &f?.way_kinds.get(*k)?.name),
            Arg::Ware(w) => self.ware(*w)?,
            Arg::Town(t) => self.sight?.board.towns.get(*t)?.name.clone(),
            Arg::Village(v) => self.sight?.board.villages.get(*v)?.name.clone(),
            Arg::Tract(t) => {
                let t = self.sight?.land.tracts.get(*t)?;
                let water: i64 = t.held.iter().filter(|h| h.what == land::Use::Water).map(|h| h.m2).sum();
                let wet = water * 2 > t.area_m2;
                let land = &self.sight?.land;
                // On a moor or in a wood that has a name one says which, and near which town.
                match land.names().country(land, id_of(arg)?).filter(|_| !wet) {
                    Some(l) => self.near_in("name.tract.in", t.middle, &self.lie(&l.name)),
                    None => self.near(if wet { "name.water" } else { "name.tract" }, t.middle),
                }
            }
            Arg::Site(s) => self.site(*s)?,
            Arg::Bed(b) => {
                let lode = self.sight?.land.beds.get(*b)?;
                let what = Arg::Ore(lode.bed.ore);
                match self.nearest(lode.edge.middle()) {
                    Some(t) => self.say(Said::new("name.bed").with(what).with(Arg::Town(t))),
                    None => self.name(&what)?,
                }
            }
            Arg::Heap(h) => {
                let h = self.sight?.land.heaps.get(*h)?;
                match h.place {
                    land::HeapPlace::Town(t) => self.say(Said::new("name.heap.town").with(Arg::Town(t))),
                    land::HeapPlace::Works(w) => self.say(Said::new("name.heap.works").with(Arg::Works(w))),
                    land::HeapPlace::Bank(b) => self.say(Said::new("name.heap.bank").with(Arg::Bed(b))),
                    land::HeapPlace::Ruin(_) | land::HeapPlace::Site(_) => self.near("name.heap.ruin", h.at),
                }
            }
            Arg::Link(l) => self.link(*l)?,
            Arg::Group(g) => self.group(*g)?,
            Arg::Works(w) => {
                let (id, w) = (*w, self.sight?.board.works.get(*w)?);
                if w.name.is_empty() { self.works_like(id, w)? } else { w.name.clone() }
            }
            Arg::Firm(x) => {
                let firm = self.sight?.board.firms.get(*x)?;
                if firm.name.is_empty() { self.say(Said::new("name.firm").with(Arg::Town(firm.home))) } else { firm.name.clone() }
            }
            Arg::Bank(b) => {
                let line = self.sight?.board.banks.get(*b)?;
                self.say(Said::new(if line.door == board::Door::Notary { "name.attorney" } else { "name.bank" }).with(Arg::Town(line.town)))
            }
            Arg::Project(p) => self.project(*p)?,
            Arg::Coin(c) => self.words.number(c.to_f64(), Unit::Pounds),
            Arg::Price(p) => self.words.number(p.to_f64(), Unit::PoundsEach),
            Arg::Amount(g, n) => self.amount(*g, n.to_f64()),
            Arg::Number(n, unit) => self.words.number(*n, *unit),
            Arg::Day(d) => self.words.date(*d),
            Arg::Year(y) => y.to_string(),
            Arg::Spot(s) => match self.nearest(*s) {
                Some(t) => self.say(Said::new("name.spot").with(Arg::Town(t))),
                None => self.word("name.nowhere"),
            },
            Arg::Phrase(w) => self.word(&w.0),
            Arg::Name(n) => n.clone(),
        })
    }
}

impl<'a> Names<'a> {
    pub fn word(&self, key: &str) -> String { self.words.get(key).to_string() }
    pub fn say(&self, said: Said) -> String { self.words.say(&said, self) }

    /// The name of something from the facts. One that nobody has put into words yet is
    /// shown by its key, made readable.
    pub fn key(&self, family: &str, name: &str) -> String {
        let key = format!("{family}.{name}");
        if self.words.has(&key) { self.words.get(&key).to_string() } else { plain(name) }
    }

    /// A way of making a thing. The words know the way as it was written; what was chosen for
    /// it since, such as the metal of an engine, stands behind it. Where the words do not know
    /// the way either, the end of its key is left off until something fits.
    fn recipe(&self, id: RecipeId) -> Option<String> {
        let f = self.facts?;
        let r = f.recipes.get(id)?;
        // A metal that was chosen, or what it does without: "without phosphate rock".
        let one = |m: &str| match m.strip_prefix("without_") {
            None if m == "hired_hands" => self.word("name.recipe.hired_hands"),
            Some(good) => self.say(Said::new("name.recipe.without").with(Arg::Name(self.key("good", good)))),
            None => self.key("material", m),
        };
        let chosen: Vec<String> = facts::load::way_name(&r.name).split('+').skip(1).map(one).collect();
        let mut key = facts::load::plain_name(&r.name);
        let way = loop {
            let full = format!("recipe.{key}");
            if self.words.has(&full) { break self.words.get(&full).to_string(); }
            match key.rfind(['.', '_', '-']) {
                Some(at) if at > 0 => key = &key[..at],
                _ => {
                    let made = r.makes.first().map(|m| self.key("good", &f.goods[m.0].name)).unwrap_or_default();
                    break self.say(Said::new("name.recipe").with(Arg::Name(made)));
                }
            }
        };
        if chosen.is_empty() { return Some(way); }
        Some(self.say(Said::new("name.recipe.of").with(Arg::Name(way)).with(Arg::Name(chosen.join(", ")))))
    }

    fn ware(&self, id: WareId) -> Option<String> {
        Some(match *self.facts?.wares.get(id)? {
            Ware::Good(g) => return self.name(&Arg::Good(g)),
            Ware::Hours(t) => self.say(Said::new("ware.hours").with(Arg::Trade(t))),
            Ware::Room(RoomKind::Home) => self.word("ware.room.home"),
            Ware::Room(RoomKind::Shop) => self.word("ware.room.shop"),
            Ware::Room(RoomKind::Lane) => self.word("ware.room.lane"),
            Ware::Ground(GroundKind::Town) => self.word("ware.ground.town"),
            Ware::Ground(GroundKind::Works) => self.word("ware.ground.works"),
            Ware::Ground(GroundKind::Farm) => self.word("ware.ground.farm"),
            Ware::Loan(LoanKind::Safe) => self.word("ware.loan.safe"),
            Ware::Loan(LoanKind::Venture) => self.word("ware.loan.venture"),
        })
    }

    /// Small shops and yards are counted together and have no name of their own.
    fn works_like(&self, id: WorksId, w: &board::WorksLine) -> Option<String> {
        let f = self.facts?;
        // One that is still being built is called by what the builders have in hand, and before that it is a plan.
        let rises = || self.sight.and_then(|s| s.board.projects.iter().rev().filter(|p| p.1.for_whom == Party::Works(id)).find_map(|(_, p)| if let board::ProjectWhat::Plant { build, .. } = p.what { Some(Arg::Build(build)) } else { None }));
        let makes = || Some(Arg::Good(f.recipes.get(w.makes.first()?.recipe)?.main()));
        let Some(what) = w.plant.map(Arg::Build).or_else(makes).or_else(rises) else { return Some(self.say(Said::new("name.works.planned").with(Arg::Town(w.town)))) };
        Some(self.say(Said::new("name.works").with(what).with(Arg::Town(w.town))))
    }

    /// What brings a works most of its coin, or what it was built to make while it sells nothing.
    pub fn main_good(&self, id: WorksId) -> Option<GoodId> {
        let (f, b) = (self.facts?, &self.sight?.board);
        let w = b.works.get(id)?;
        let sells = views::gate::gate(f, b, w).sells;
        let most = sells.into_iter().filter(|s| s.2 > 0.0).max_by(|a, b| a.2.total_cmp(&b.2).then(b.0.cmp(&a.0))).map(|s| s.0);
        most.or_else(|| Some(f.recipes.get(w.makes.first()?.recipe)?.main()))
    }
    /// "Barnlow, books". A works has the name of its owner, which alone could be that of a village; and whoever meets one wants to know what it makes.
    /// One without a name is called by that already.
    pub fn works_in_full(&self, id: WorksId) -> String {
        let name = self.thing(Thing::Works(id));
        let named = self.sight.and_then(|s| s.board.works.get(id)).is_some_and(|w| !w.name.is_empty());
        match self.main_good(id).filter(|_| named) { Some(g) => self.say(Said::new("name.works.makes").with(Arg::Name(name)).with(Arg::Good(g))), None => name }
    }

    fn site(&self, id: SiteId) -> Option<String> {
        let sight = self.sight?;
        let site = sight.land.sites.get(id)?;
        if let Some(w) = scene::works_of(sight, id) { return self.name(&Arg::Works(w)); }
        let key = match site.what {
            // The church of a village is not the town's.
            SiteUse::Public(b) if let Some(v) = self.village_at(site.gate) => return Some(self.say(Said::new("name.public").with(Arg::Build(b)).with(Arg::Village(v)))),
            SiteUse::Public(b) => return Some(match site.town {
                Some(t) => self.say(Said::new("name.public").with(Arg::Build(b)).with(Arg::Town(t))),
                None => self.name(&Arg::Build(b))?,
            }),
            SiteUse::Way(l) => return self.link(l),
            SiteUse::Works => "name.site.works",
            SiteUse::Mine => "name.site.mine",
            SiteUse::Pit => "name.site.pit",
            SiteUse::Tip => "name.site.tip",
            SiteUse::Farm => "name.site.farm",
            SiteUse::Station => "name.site.station",
            SiteUse::Harbour => "name.site.harbour",
            SiteUse::Park => "name.site.park",
            SiteUse::Reservoir => "name.site.reservoir",
        };
        Some(self.near(key, site.gate))
    }

    /// "Railway, Blackford to Oldmouth", or a road by the nearest town.
    fn link(&self, id: LinkId) -> Option<String> {
        let sight = self.sight?;
        let l = sight.ways.links.get(id)?;
        let town = |n: NodeId| match sight.ways.nodes.get(n)?.what {
            NodeWhat::Town(t) => Some(t),
            _ => None,
        };
        let kind = Arg::WayKind(sight.ways.kind_on(id, sight.day).unwrap_or(l.kind));
        // A piece of the road between two towns is that road.
        if let Some(t) = crate::through::through(sight, id) { return Some(self.say(Said::new("name.link").with(kind).with(Arg::Town(t.towns[0])).with(Arg::Town(t.towns[1])))); }
        Some(match (town(l.ends[0]), town(l.ends[1])) {
            (Some(a), Some(b)) if a != b => self.say(Said::new("name.link").with(kind).with(Arg::Town(a)).with(Arg::Town(b))),
            _ => {
                let middle = l.line.at(l.length_m / 2.0).map_or_else(|| l.line.0.first().copied().unwrap_or_default(), |m| m.0);
                match self.nearest(middle) {
                    Some(t) => self.say(Said::new("name.link.near").with(kind).with(Arg::Town(t))),
                    None => self.name(&kind)?,
                }
            }
        })
    }

    /// "Weavers in Blackford, born from 1810".
    fn group(&self, id: GroupId) -> Option<String> {
        let g = self.sight?.board.groups.get(id)?;
        let what = match g.trade {
            Some(t) => Arg::Trade(t),
            None => Arg::Phrase(Word::new(lives_on(g.lives_on))),
        };
        Some(self.say(Said::new("name.group").with(what).with(Arg::Town(g.town)).with(Arg::Year(i32::from(g.born)))))
    }

    fn project(&self, id: ProjectId) -> Option<String> {
        use board::ProjectWhat::*;
        let p = self.sight?.board.projects.get(id)?;
        // A menders' yard stands among the plans and is none.
        if self.sight?.board.menders.binary_search(&id).is_ok() { return Some(self.say(Said::new("building.what.menders").with(Arg::Town(p.town)))); }
        let what = match &p.what {
            Plant { build, .. } | Homes { build, .. } | Farmhouse { build, .. } | Public { build, .. } | Ground { build, .. } | Dam { build, .. } | Net { build, .. } => Arg::Build(*build),
            Way { line, .. } => Arg::WayKind(line.kind),
            Bore { .. } => Arg::Phrase(Word::new("name.bore")),
        };
        Some(self.say(Said::new("name.project").with(what).with(Arg::Town(p.town))))
    }

    /// So much of a good, by its own measure.
    pub fn amount(&self, good: GoodId, n: f64) -> String {
        let g = self.facts.and_then(|f| f.goods.get(good));
        match g.map_or(Measure::Piece, |g| g.measure) {
            Measure::Tonne => self.words.number(n, Unit::Tonnes),
            Measure::CubicMetre => self.words.number(n, if g.is_some_and(facts::Good::by_the_thousand) { Unit::ThousandCubicMetres } else { Unit::CubicMetres }),
            Measure::Hour => self.words.number(n, Unit::Hours),
            Measure::Piece => self.words.number(n, Unit::Count),
            Measure::Mwh => self.say(Said::new("amount.mwh").with(Arg::Number(n, Unit::OfGood))),
            Measure::Journey => self.say(Said::new("amount.journeys").with(Arg::Number(n, Unit::OfGood))),
            Measure::Night => self.say(Said::new("amount.nights").with(Arg::Number(n, Unit::OfGood))),
            Measure::Month => self.say(Said::new("amount.months").with(Arg::Number(n, Unit::OfGood))),
            Measure::TonneKm => self.say(Said::new("amount.tonne_km").with(Arg::Number(n, Unit::OfGood))),
        }
    }

    /// The village a spot belongs to, if it lies among its houses and not in a town.
    fn village_at(&self, at: Spot) -> Option<VillageId> {
        const AMONG_M: f64 = 900.0;
        let b = &self.sight?.board;
        let (far, v) = b.villages_alive().map(|(id, v)| (v.at.far(at), id)).filter(|v| v.0 < AMONG_M).min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)))?;
        b.towns_alive().all(|(_, t)| t.middle.far(at) > far).then_some(v)
    }

    /// The town whose middle lies nearest.
    pub fn nearest(&self, at: Spot) -> Option<TownId> { nearest_town(self.sight?, at) }
    fn near(&self, key: &'static str, at: Spot) -> String {
        match self.nearest(at) {
            Some(t) => self.say(Said::new(key).with(Arg::Town(t))),
            None => self.word("name.nowhere"),
        }
    }

    fn near_in(&self, key: &'static str, at: Spot, country: &str) -> String {
        match self.nearest(at) {
            Some(t) => self.say(Said::new(key).with(Arg::Name(country.to_string())).with(Arg::Town(t))),
            None => country.to_string(),
        }
    }

    /// The name that the player gave it.
    fn given_to(&self, thing: Thing) -> Option<String> { self.given?.thing(self.sight?, thing).map(str::to_string) }
    /// What something in the land is called now, by its name of old: a river, a wood, the region.
    pub fn lie(&self, old: &str) -> String { self.given.map_or(old, |g| g.lie(old)).to_string() }

    pub fn thing(&self, thing: Thing) -> String {
        if let Some(name) = self.given_to(thing) { return name; }
        let named = match thing {
            Thing::Region => Some(self.word("name.region")),
            Thing::State => Some(self.word("name.state")),
            Thing::Street(s) => self.sight.and_then(|x| {
                let village = x.board.lane_of.get(s).copied().flatten();
                let s = x.land.streets.get(s)?;
                if let Some(v) = village { return Some(self.say(Said::new("name.lane").with(Arg::Village(v)).with(Arg::Year(crate::pages::card_street::since(s))))); }
                Some(self.say(Said::new("name.street").with(Arg::Town(s.town)).with(Arg::Year(crate::pages::card_street::since(s)))))
            }),
            Thing::Reach(r) => self.sight.and_then(|x| {
                if let Some(river) = x.land.names().river(r) { return Some(self.lie(&river.name)); }
                let r = x.land.reaches.get(r)?;
                Some(self.near("name.river", r.line.0.get(r.line.0.len() / 2).copied()?))
            }),
            Thing::Lake(l) if let Some(lake) = self.sight.and_then(|x| x.land.names().lake(l)) => Some(self.lie(&lake.name)),
            Thing::Lake(l) => self.sight.and_then(|x| Some(self.near("name.lake", x.land.lakes.get(l)?.edge.middle()))),
            Thing::Plant(p) => self.facts.and_then(|f| Some(self.key("plant", &f.plants.get(p)?.name))),
            Thing::Animal(a) => self.facts.and_then(|f| Some(self.key("animal", &f.animals.get(a)?.name))),
            other => arg_of(other).and_then(|a| self.name(&a)),
        };
        named.unwrap_or_else(|| self.word("name.unknown"))
    }
}

fn id_of(arg: &Arg) -> Option<TractId> { if let Arg::Tract(t) = arg { Some(*t) } else { None } }

/// What a thing is called by in a phrase. Rivers, streets, trees and animals are not named
/// by phrases.
pub(crate) fn arg_of(thing: Thing) -> Option<Arg> {
    Some(match thing {
        Thing::Town(x) => Arg::Town(x),
        Thing::Village(x) => Arg::Village(x),
        Thing::Tract(x) => Arg::Tract(x),
        Thing::Site(x) => Arg::Site(x),
        Thing::Link(x) => Arg::Link(x),
        Thing::Bed(x) => Arg::Bed(x),
        Thing::Heap(x) => Arg::Heap(x),
        Thing::Works(x) => Arg::Works(x),
        Thing::Firm(x) => Arg::Firm(x),
        Thing::Group(x) => Arg::Group(x),
        Thing::Bank(x) => Arg::Bank(x),
        Thing::Project(x) => Arg::Project(x),
        Thing::Good(x) => Arg::Good(x),
        Thing::Recipe(x) => Arg::Recipe(x),
        Thing::Idea(x) => Arg::Idea(x),
        Thing::Law(x) => Arg::Law(x),
        Thing::Trade(x) => Arg::Trade(x),
        Thing::Want(x) => Arg::Want(x),
        Thing::WayKind(x) => Arg::WayKind(x),
        Thing::Region | Thing::State | Thing::Street(_) | Thing::Reach(_) | Thing::Lake(_) | Thing::Plant(_) | Thing::Animal(_) => return None,
    })
}

/// What a phrase names, if it can be clicked.
pub(crate) fn thing_of(arg: &Arg) -> Option<Thing> {
    Some(match arg {
        Arg::Good(x) => Thing::Good(*x),
        Arg::Recipe(x) => Thing::Recipe(*x),
        Arg::Trade(x) => Thing::Trade(*x),
        Arg::Want(x) => Thing::Want(*x),
        Arg::Idea(x) => Thing::Idea(*x),
        Arg::Law(x) => Thing::Law(*x),
        Arg::WayKind(x) => Thing::WayKind(*x),
        Arg::Town(x) => Thing::Town(*x),
        Arg::Village(x) => Thing::Village(*x),
        Arg::Tract(x) => Thing::Tract(*x),
        Arg::Site(x) => Thing::Site(*x),
        Arg::Bed(x) => Thing::Bed(*x),
        Arg::Heap(x) => Thing::Heap(*x),
        Arg::Link(x) => Thing::Link(*x),
        Arg::Group(x) => Thing::Group(*x),
        Arg::Works(x) => Thing::Works(*x),
        Arg::Firm(x) => Thing::Firm(*x),
        Arg::Bank(x) => Thing::Bank(*x),
        Arg::Project(x) => Thing::Project(*x),
        _ => return None,
    })
}

/// Whoever holds, owes or pays, as something that can be clicked.
pub(crate) fn thing_of_party(party: Party) -> Option<Thing> {
    Some(match party {
        Party::Group(x) => Thing::Group(x),
        Party::Works(x) => Thing::Works(x),
        Party::Firm(x) => Thing::Firm(x),
        Party::Bank(x) => Thing::Bank(x),
        Party::Project(x) => Thing::Project(x),
        Party::Farms(t) | Party::Council(t) => Thing::Town(t),
        Party::Nobody | Party::Merchant(_) | Party::State | Party::Hand => return None,
    })
}

pub(crate) fn party(p: Party) -> Said {
    match p {
        Party::Nobody => Said::new("party.nobody"),
        Party::Group(x) => Said::new("party.is").with(Arg::Group(x)),
        Party::Works(x) => Said::new("party.is").with(Arg::Works(x)),
        Party::Firm(x) => Said::new("party.is").with(Arg::Firm(x)),
        Party::Bank(x) => Said::new("party.is").with(Arg::Bank(x)),
        Party::Project(x) => Said::new("party.is").with(Arg::Project(x)),
        Party::Farms(t) => Said::new("party.farms").with(Arg::Town(t)),
        Party::Council(t) => Said::new("party.council").with(Arg::Town(t)),
        Party::Merchant(_) => Said::new("party.merchant"),
        Party::State => Said::new("party.state"),
        Party::Hand => Said::new("party.hand"),
    }
}

pub(crate) use board::LIVINGS;

/// The same words that `people` uses on its cards.
pub(crate) fn lives_on(l: LivesOn) -> &'static str {
    match l {
        LivesOn::Land => "people.lives.land",
        LivesOn::Shopwork => "people.lives.shopwork",
        LivesOn::Office => "people.lives.office",
        LivesOn::Business => "people.lives.business",
        LivesOn::Property => "people.lives.property",
        LivesOn::Savings => "people.lives.savings",
        LivesOn::Study => "people.lives.study",
    }
}

pub(crate) fn nearest_town(sight: &Sight, at: Spot) -> Option<TownId> {
    sight.board.towns_alive().map(|(id, t)| (t.middle.far(at), id)).min_by(|a, b| a.0.total_cmp(&b.0)).map(|t| t.1)
}

/// "hot_blast" as somebody would write it.
pub(crate) fn plain(key: &str) -> String {
    let text = key.replace(['_', '.', '@', '+'], " ");
    let mut letters = text.chars();
    letters.next().map_or_else(String::new, |c| c.to_uppercase().collect::<String>() + letters.as_str())
}

/// The name of something that is only known by how the program writes it, such as why coin
/// was paid: `Why::PublicPay` is "public_pay".
pub(crate) fn snake(written: &str) -> String {
    let end = written.find(|c: char| !c.is_alphanumeric()).unwrap_or(written.len());
    let mut out = String::new();
    for (n, c) in written[..end].chars().enumerate() {
        if c.is_uppercase() && n > 0 { out.push('_'); }
        out.extend(c.to_lowercase());
    }
    out
}
