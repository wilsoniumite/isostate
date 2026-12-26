//! The small picture of a thing, wherever the pages name it (design page 17, group 13). What a
//! picture shows is said in `drawn`; here stands only under which key it is asked for.

use super::Ctx;
use crate::act::Act;
use crate::parts::*;
use base::*;
use board::{ProjectWhat, Thing};
use facts::Catalogue;
use land::SiteUse;
use ui::{El, Icon, TextLook};

/// None for what has a name of its own and looks like no other: a town, a street, a lake.
pub(crate) fn of(c: &Ctx, t: Thing) -> Option<Icon> {
    let (f, b) = (c.facts(), c.board());
    let build = |id: BuildId| f.builds.get(id).map(|x| format!("build.{}", x.name));
    let good = |id: GoodId| f.goods.get(id).map(|x| format!("good.{}", x.name));
    let key = match t {
        Thing::Good(x) => good(x)?,
        Thing::Recipe(x) => good(f.recipes.get(x)?.main())?,
        Thing::Idea(x) => return Some(super::ideas::picture(c, f.ideas.get(x)?)),
        Thing::Law(x) => format!("law.{}", f.laws.get(x)?.name),
        Thing::Trade(x) => format!("trade.{}", f.trades.get(x)?.name),
        Thing::Want(x) => format!("want.{}", f.wants.get(x)?.name),
        Thing::WayKind(x) => format!("way.{}", f.way_kinds.get(x)?.name),
        Thing::Plant(x) => format!("plant.{}", f.plants.get(x)?.name),
        Thing::Animal(x) => format!("animal.{}", f.animals.get(x)?.name),
        // A works by its plant. Who works at a bench has none, and is known by what they make.
        Thing::Works(x) => {
            let w = b.works.get(x)?;
            let made = || w.makes.first().and_then(|o| good(f.recipes.get(o.recipe)?.main()));
            w.plant.or_else(|| w.parts.last().map(|p| p.0)).and_then(build).or_else(made)?
        }
        Thing::Project(x) if b.menders.binary_search(&x).is_ok() => good(f.good("repair")?)?,
        Thing::Project(x) => match &b.projects.get(x)?.what {
            ProjectWhat::Plant { build: k, .. } | ProjectWhat::Homes { build: k, .. } | ProjectWhat::Farmhouse { build: k, .. } | ProjectWhat::Public { build: k, .. } | ProjectWhat::Ground { build: k, .. } | ProjectWhat::Dam { build: k, .. } | ProjectWhat::Net { build: k, .. } => build(*k)?,
            ProjectWhat::Way { .. } => "good.building_work".to_string(),
            ProjectWhat::Bore { .. } => "build.borehole_metre".to_string(),
        },
        Thing::Site(x) => match c.sight.land.sites.get(x)?.what {
            SiteUse::Public(k) => build(k)?,
            SiteUse::Station => "build.station".to_string(),
            SiteUse::Harbour => "build.quay_metre".to_string(),
            SiteUse::Park => "build.park".to_string(),
            SiteUse::Farm => "build.farmyard".to_string(),
            SiteUse::Reservoir => "build.reservoir_dam".to_string(),
            _ => return None,
        },
        Thing::Link(x) => format!("way.{}", f.way_kinds.get(c.sight.ways.links.get(x)?.kind)?.name),
        Thing::Group(x) => {
            let g = b.groups.get(x)?;
            g.trade.and_then(|t| Some(format!("trade.{}", f.trades.get(t)?.name))).unwrap_or_else(|| crate::naming::lives_on(g.lives_on).to_string())
        }
        _ => return None,
    };
    Some(c.icon(&key)).filter(|i| c.st.icons.is_drawn(*i))
}

pub(crate) fn plain(icon: Icon, size: f32) -> El<Act> { El::Icon { icon, size, tip: None, act: None } }

/// Its name, or whatever is said of it, with its picture before it.
pub(crate) fn before(c: &Ctx, t: Thing, size: f32, el: El<Act>) -> El<Act> {
    match of(c, t) { Some(icon) => row(5.0, vec![plain(icon, size), el]), None => el }
}
/// The same in a place of a given width, which the name fills.
pub(crate) fn filled(c: &Ctx, t: Thing, size: f32, el: El<Act>) -> El<Act> {
    match of(c, t) { Some(icon) => row(5.0, vec![plain(icon, size), fill(el)]), None => el }
}
/// What is built, where only its kind is known.
pub(crate) fn build(c: &Ctx, all: &Catalogue, id: BuildId, size: f32, el: El<Act>) -> El<Act> {
    let icon = all.builds.get(id).map(|b| c.icon(&format!("build.{}", b.name))).filter(|i| c.st.icons.is_drawn(*i));
    match icon { Some(icon) => row(5.0, vec![plain(icon, size), el]), None => el }
}

/// The name of a good that opens its card, as it stands in every list of goods.
pub(crate) fn good(c: &Ctx, g: GoodId) -> El<Act> {
    before(c, Thing::Good(g), 17.0, El::Term { text: c.thing(Thing::Good(g)), look: TextLook::Body, tip: super::tips::good(c, g), act: Some(Act::ChooseGood(g)) })
}

/// What an act opens or goes to, for the list of what was found.
pub(crate) fn goes_to(act: &Act) -> Option<Thing> {
    match act {
        Act::ChooseGood(g) => Some(Thing::Good(*g)),
        Act::ChooseIdea(i) => Some(Thing::Idea(*i)),
        Act::Choose(t) | Act::GoTo(t) => Some(*t),
        _ => None,
    }
}
