//! Every view there is: a line for each, in the folded groups in which the player finds
//! them. The order inside a group is the order on the screen.

use crate::numbers::Numbers;
use crate::{Asked, Chosen, Drawn, Fold, Inks, Needs, Per, Set, View, ViewId, below, change, country, folk, goods, ground, roads};
use base::*;
use facts::Ware;
use record::{MeasureId, Scale, Sight};
use scene::Layer;

/// What a view does otherwise than the rest. Most have nothing here.
#[derive(Clone, Copy)]
pub(crate) struct Hooks {
    pub inks: Inks,
    /// Draws all of it, where a colour, a disc or a line for each place is not enough.
    pub whole: Option<fn(&Asked) -> crate::lay::Laid>,
    /// Its own numbers, where no measure is kept.
    pub own: Option<fn(&Asked, Day) -> Numbers>,
    /// Puts more into the numbers of the measure.
    pub more: Option<fn(&Asked, Day, &mut Numbers)>,
    /// How its steps go, where that is not as the measure says.
    pub scale: Option<Scale>,
    /// The scale goes from the least to the most there is today: years, and what only ever spreads. Of an idea that catches on every town
    /// is soon beyond the ends of the years before.
    pub whole_extent: bool,
    /// A share of something more or less: it can be many times as much, and never less by more than all of it.
    pub of_itself: bool,
    /// What is under the pointer, in words.
    pub says: Option<fn(&Asked, Spot) -> Option<Said>>,
    /// What the key says when there is nothing.
    pub empty: &'static str,
}

const NOTHING_MORE: Hooks = Hooks {
    inks: Inks::Amount(0),
    whole: None,
    own: None,
    more: None,
    scale: None,
    whole_extent: false,
    of_itself: false,
    says: None,
    empty: "view.empty.nothing",
};

const fn view(key: &'static str, fold: Fold, drawn: Drawn) -> View {
    View { key, fold, drawn, needs: Needs::Nothing, measure: None, per: Per::AsIs, special: None, may: &[], hooks: NOTHING_MORE }
}
impl View {
    const fn needs(self, needs: Needs) -> View { View { needs, ..self } }
    const fn of(self, measure: &'static str) -> View { View { measure: Some(measure), ..self } }
    const fn per(self, per: Per) -> View { View { per, ..self } }
    const fn may(self, may: &'static [Needs]) -> View { View { may, ..self } }
    const fn ink(self, n: u8) -> View { View { hooks: Hooks { inks: Inks::Amount(n), ..self.hooks }, ..self } }
    const fn sides(self) -> View { View { hooks: Hooks { inks: Inks::Sides, scale: Some(Scale::Sides), ..self.hooks }, ..self } }
    const fn even(self) -> View { View { hooks: Hooks { scale: Some(Scale::Even), ..self.hooks }, ..self } }
    const fn by_ratio(self) -> View { View { hooks: Hooks { scale: Some(Scale::Ratio), ..self.hooks }, ..self } }
    const fn of_today(self) -> View { View { hooks: Hooks { scale: Some(Scale::Even), whole_extent: true, ..self.hooks }, ..self } }
    const fn of_itself(self) -> View { View { hooks: Hooks { of_itself: true, ..self.hooks }, ..self } }
    const fn own(self, own: fn(&Asked, Day) -> Numbers) -> View { View { hooks: Hooks { own: Some(own), ..self.hooks }, ..self } }
    const fn more(self, more: fn(&Asked, Day, &mut Numbers)) -> View { View { hooks: Hooks { more: Some(more), ..self.hooks }, ..self } }
    const fn says(self, says: fn(&Asked, Spot) -> Option<Said>) -> View { View { hooks: Hooks { says: Some(says), ..self.hooks }, ..self } }
    const fn empty(self, empty: &'static str) -> View { View { hooks: Hooks { empty, ..self.hooks }, ..self } }
    /// Both forms of what draws the whole of it: with its key, and the layers alone.
    const fn whole(self, whole: (fn(&Asked) -> crate::lay::Laid, fn(&Asked) -> Vec<Layer>)) -> View {
        View { special: Some(whole.1), hooks: Hooks { whole: Some(whole.0), ..self.hooks }, ..self }
    }
}

/// The two forms of a function that draws a view.
macro_rules! drawn {
    ($f:path) => {{
        fn layers(asked: &Asked) -> Vec<Layer> { $f(asked).layers }
        ($f as fn(&Asked) -> crate::lay::Laid, layers as fn(&Asked) -> Vec<Layer>)
    }};
}

/// The view that is nothing but one history less the other.
pub(crate) const THE_OTHER: &str = "other";

const GOOD: &[Needs] = &[Needs::Good];
const TOWN: &[Needs] = &[Needs::Town];
const GOOD_OR_TOWN: &[Needs] = &[Needs::Good, Needs::Town];
const GOOD_OR_WAY: &[Needs] = &[Needs::Good, Needs::WayKind];

use Drawn as D;
use Fold as F;

pub(crate) static VIEWS: &[View] = &[
    // A good. The three asked for most stand first (Stella, 20 Dec 2026).
    view("made", F::Good, D::Discs).needs(Needs::Good).of("made").ink(2).whole(drawn!(goods::who_makes)).says(goods::says_maker).empty("view.empty.nobody_makes"),
    view("goes", F::Good, D::Flows).needs(Needs::Good).of("went").may(TOWN).whole(drawn!(goods::where_goes)).empty("view.empty.no_trade"),
    view("price", F::Good, D::Ground).needs(Needs::Good).of("price").ink(0).empty("view.empty.nobody_sells"),
    view("cost", F::Good, D::Ground).needs(Needs::Good).of("cost").ink(0).empty("view.empty.nobody_can"),
    view("price_told", F::Good, D::Ground).needs(Needs::GoodAndTown).own(folk::price_told).ink(0).by_ratio().empty("view.empty.nobody_told"),
    view("price_over_cost", F::Good, D::Ground).needs(Needs::Good).of("price_over_cost").sides().of_itself().empty("view.empty.no_gap"),
    view("use", F::Good, D::Ground).needs(Needs::Good).of("use_a_head").ink(1).empty("view.empty.nobody_uses"),
    view("surplus", F::Good, D::Discs).needs(Needs::Good).of("surplus").sides().empty("view.empty.nobody_uses"),
    view("want", F::Good, D::Ground).needs(Needs::Good).of("want").ink(2).even().empty("view.empty.no_want"),
    view("stores", F::Good, D::Ground).needs(Needs::Good).of("stored_weeks").ink(4).empty("view.empty.no_stores"),
    // The land.
    view("land_use", F::Land, D::Ground).whole(drawn!(country::land_use)).says(country::says_use),
    view("rent", F::Land, D::Ground).of("rent").ink(0).by_ratio().more(ground::town_rent).empty("view.empty.no_rent"),
    view("soil", F::Land, D::Ground).of("soil").ink(4).even(),
    view("harvest", F::Land, D::Ground).of("harvest").sides().empty("view.empty.no_fields"),
    view("field_size", F::Land, D::Ground).of("field_size").ink(5).by_ratio().empty("view.empty.no_fields"),
    view("woods", F::Land, D::Ground).of("timber").per(Per::Hectare).ink(4).even().empty("view.empty.no_woods"),
    view("herds", F::Land, D::Ground).of("herds").per(Per::Km2).ink(2).by_ratio().empty("view.empty.no_herds"),
    view("hands", F::Land, D::Ground).of("hands_km2").per(Per::Km2).ink(2).by_ratio().empty("view.empty.no_fields"),
    view("markets", F::Land, D::Borders).whole(drawn!(country::markets)).says(country::says_market).empty("view.empty.no_markets"),
    view("reach", F::Land, D::Ground).of("reach").ink(5).empty("view.empty.no_markets"),
    view("owners", F::Land, D::Borders).whole(drawn!(country::owners)).says(country::says_owner).empty("view.empty.no_owners"),
    view("holders", F::Land, D::Ground).of("own_ground").ink(4).even().empty("view.empty.no_fields"),
    view("pale", F::Land, D::Land).whole(drawn!(country::pale)),
    view("relief", F::Land, D::Land).whole(drawn!(country::relief)),
    // People.
    view("people", F::People, D::Ground).of("people_km2").ink(1).by_ratio().whole(drawn!(folk::people)).says(folk::says_people),
    view("growth", F::People, D::Ground).of("growth").sides(),
    view("moving", F::People, D::Arcs).of("arrivals").may(TOWN).whole(drawn!(folk::moving)).empty("view.empty.nobody_moves"),
    view("larder", F::People, D::Ground).of("larder").ink(4).by_ratio(),
    view("fears_hunger", F::People, D::Ground).of("fears_hunger").ink(2).even(),
    view("fright", F::People, D::Arcs).of("told_of_hunger").ink(2).whole(drawn!(folk::fright)).says(folk::says_fright).empty("view.empty.no_fright"),
    view("group", F::People, D::Ground).needs(Needs::GroupOfPeople).of("group_share").ink(3).even(),
    // Work and money.
    view("wage", F::Work, D::Ground).of("wage").ink(0).even(),
    view("real_wage", F::Work, D::Ground).of("real_wage").ink(4).even(),
    view("work_hours", F::Work, D::Ground).of("work_hours").ink(1).even(),
    view("income", F::Work, D::Ground).of("income").ink(0).by_ratio(),
    view("output_head", F::Work, D::Ground).of("output_head").ink(2).by_ratio(),
    view("output_km2", F::Work, D::Ground).of("output_km2").ink(2).by_ratio(),
    view("works", F::Work, D::Squares).of("works_size").may(GOOD).whole(drawn!(folk::works)).says(folk::says_works).empty("view.empty.no_works"),
    view("looking", F::Work, D::Ground).of("idle").ink(2).even().whole(drawn!(folk::looking)),
    view("power", F::Work, D::Ground).of("power").ink(5).by_ratio().empty("view.empty.no_power"),
    view("lending", F::Work, D::Discs).of("deposits_loans").ink(3).whole(drawn!(folk::lending)).says(folk::says_lending).empty("view.empty.no_banks"),
    view("fears_loss", F::Work, D::Ground).of("fears_loss").ink(2).even(),
    view("heard_hope", F::Work, D::Ground).of("heard_hope").sides(),
    view("on_trust", F::Work, D::Discs).of("on_trust").ink(2).empty("view.empty.nobody_owes"),
    // Ways.
    view("traffic", F::Ways, D::Flows).of("traffic").may(GOOD_OR_WAY).whole(drawn!(roads::traffic)).says(roads::says_way).empty("view.empty.no_traffic"),
    view("trade", F::Ways, D::Arcs).may(GOOD_OR_TOWN).whole(drawn!(roads::trade)).empty("view.empty.no_trade"),
    view("way_kinds", F::Ways, D::Flows).of("way_year").may(&[Needs::WayKind]).whole(drawn!(roads::kinds)).says(roads::says_way).empty("view.empty.no_ways"),
    view("in_the_streets", F::Ways, D::Flows).whole(drawn!(roads::in_the_streets)).empty("view.empty.no_nets"),
    view("hours", F::Ways, D::Contours).needs(Needs::Town).ink(5).whole(drawn!(roads::hours)).says(roads::says_hours),
    view("full", F::Ways, D::Flows).of("full").may(&[Needs::WayKind]).ink(2).even().whole(drawn!(roads::full)).says(roads::says_way).empty("view.empty.no_ways"),
    // Water and sky.
    view("warmth", F::Water, D::Ground).of("warmth").ink(2).even(),
    view("rain", F::Water, D::Ground).of("rain").ink(1).even(),
    view("snow", F::Water, D::Ground).of("snow").ink(1).even().empty("view.empty.no_snow"),
    view("rivers", F::Water, D::Flows).whole(drawn!(below::rivers)).says(below::says_river).empty("view.empty.no_rivers"),
    view("river_power", F::Water, D::Flows).ink(2).whole(drawn!(below::river_power)).says(below::says_river_power).empty("view.empty.no_rivers"),
    view("sun_power", F::Water, D::Ground).own(below::sun_power).ink(2).even(),
    view("wind_power", F::Water, D::Ground).own(below::wind_power).ink(1).even(),
    // The ground.
    view("height", F::Ground, D::Contours).whole(drawn!(below::height)).says(below::says_height),
    view("slope", F::Ground, D::Ground).own(below::slope).ink(5).even(),
    view("rock", F::Ground, D::Ground).whole(drawn!(below::rock)).says(below::says_rock),
    view("ground_cost", F::Ground, D::Ground).own(below::ground_cost).ink(0).by_ratio().empty("view.empty.no_ground_cost"),
    view("deposits", F::Ground, D::Hatch).of("ore_left").may(GOOD).whole(drawn!(below::deposits)).says(below::says_ore).empty("view.empty.no_ore"),
    view("left", F::Ground, D::Discs).of("ore_years").may(GOOD).ink(5).by_ratio().whole(drawn!(below::what_is_left)).says(below::says_left).empty("view.empty.no_mines"),
    // Ideas.
    view("known", F::Ideas, D::Ground).needs(Needs::Idea).of("idea_year").ink(3).of_today().empty("view.empty.nobody_knows_it"),
    view("used", F::Ideas, D::Ground).needs(Needs::Idea).of("idea_use").ink(3).of_today().empty("view.empty.nobody_uses_it"),
    view("taught", F::Ideas, D::Arcs).needs(Needs::Idea).ink(3).may(TOWN).whole(drawn!(folk::taught)).empty("view.empty.nobody_knows_it"),
    view("hears", F::Ideas, D::Arcs).may(TOWN).ink(2).whole(drawn!(folk::hears)).says(folk::says_hears).empty("view.empty.nobody_hears"),
    view("ideas_known", F::Ideas, D::Ground).of("ideas_known").ink(3).of_today(),
    // Government.
    view("tax", F::Government, D::Ground).own(change::tax).sides().empty("view.empty.no_taxes"),
    view("public", F::Government, D::Squares).of("public_buildings").whole(drawn!(change::public)).says(change::says_public).empty("view.empty.no_public"),
    // Change.
    view("new_gone", F::Change, D::Squares).whole(drawn!(change::new_and_gone)).empty("view.empty.nothing_changed"),
    view(THE_OTHER, F::Change, D::Discs).may(GOOD).sides().whole(drawn!(change::other_history)).empty("view.empty.no_other"),
];

/// Measures that have no view of their own, by the view that tells most about them.
const ALSO: &[(&str, &[&str])] = &[
    ("made", &["made_value", "towns_making"]),
    ("goes", &["came", "sent"]),
    ("use", &["used", "used_value"]),
    ("want", &["unmet", "demand", "dealers_short"]),
    ("stores", &["stored"]),
    ("land_use", &["land_use", "fields", "grass", "woods", "built", "wild_land", "field_land"]),
    ("rent", &["town_rent", "town_rent_edge", "rent_paid", "room_rent", "lane_rent"]),
    ("markets", &["market", "market_area"]),
    ("reach", &["market_km", "carriage"]),
    ("owners", &["owner"]),
    ("people", &["people", "all_people", "country_people", "rooms", "rooms_empty"]),
    ("growth", &["births", "deaths"]),
    ("moving", &["moved", "departures", "settlers"]),
    ("group", &["living_people", "living_income"]),
    ("income", &["income_wages", "income_business", "income_rent", "income_shares", "income_relief", "income_dividend"]),
    ("output_head", &["output"]),
    ("works", &["works_makes", "works_hands", "works_count", "busy", "earns"]),
    ("looking", &["without_work", "hours_wanted", "at_work"]),
    ("on_trust", &["on_trust", "on_trust_late"]),
    ("lending", &["deposits", "lent", "savings_rate", "loan_rate", "venture_rate"]),
    ("traffic", &["traffic_forth", "traffic_back", "travellers"]),
    ("trade", &["trade", "sent_value"]),
    ("way_kinds", &["way_km", "toll"]),
    ("deposits", &["ore_known"]),
    ("left", &["ore_dug"]),
    ("known", &["skill", "towns_that_know"]),
    ("used", &["idea_could", "idea_does"]),
    ("taught", &["taught_by"]),
    ("public", &["parks", "school_places", "hospital_beds", "piped_water", "drains", "watch", "order", "public_worth"]),
];

pub(crate) fn view_of(measure: MeasureId) -> Option<ViewId> {
    let its = |v: &View| v.measure.and_then(MeasureId::of) == Some(measure);
    let own = VIEWS.iter().position(its).map(|i| ViewId(i as u16));
    let key = measure.measure().key;
    own.or_else(|| ALSO.iter().find(|a| a.1.contains(&key)).and_then(|a| crate::find(a.0)))
}

/// The sets that come with the game. Which good each opens with is what the region trades
/// most of that kind; the player changes it with one click.
pub(crate) fn sets(sight: &Sight) -> Vec<Set> {
    let all = &sight.facts;
    // What each good was sold for from town to town, all together.
    let mut worth: Table<GoodId, f64> = Table::filled(all.goods.len(), 0.0);
    for f in &sight.board.flows {
        if let Some(w) = worth.get_mut(f.good) { *w += f.coin.to_f64().0; }
    }
    let most = |fits: &dyn Fn(GoodId) -> bool| {
        worth.iter().filter(|(g, w)| **w > 0.0 && fits(*g)).max_by(|a, b| a.1.total_cmp(b.1).then(b.0.cmp(&a.0))).map(|w| w.0)
    };
    // What is bought first of all: food.
    let first_want = all.wants.iter().min_by_key(|w| w.1.order).map(|w| w.0);
    let feeds = |g: GoodId| all.goods[g].serves.iter().any(|s| Some(s.0) == first_want);
    let dug = |g: GoodId| all.ores.iter().any(|o| o.1.good == g && !o.1.is_old());
    let ware = |g: Option<GoodId>| g.map(|g| all.ware(Ware::Good(g)));
    let food = ware(most(&feeds).or_else(|| first_want.and_then(|w| all.find.serves.get(w)).and_then(|l| l.first().copied())));
    let ore = ware(most(&dug)).or(food);
    let any = ware(most(&|_| true)).or(food);
    let on = |key: &str, ware: Option<WareId>| crate::find(key).map(|v| Chosen { ware, ..Chosen::plain(v) });
    let lines = |c: Option<Chosen>| c.map(|c| Chosen { lines: true, ..c });
    let set = |name: &'static str, views: Vec<Option<Chosen>>| Set { name: Word::new(name), views: views.into_iter().flatten().collect() };
    vec![
        set("view.set.market", vec![on("price", any), on("goes", any), on("made", any)]),
        set("view.set.feeds", vec![on("use", food), on("markets", None), on("goes", food), on("made", food)]),
        set("view.set.frontier", vec![on("land_use", None), lines(on("reach", None)), on("moving", None)]),
        // Why a works stands where it does (design page 19, "Laying one over another").
        set("view.set.works", vec![on("price", ore), on("deposits", ore), on("goes", ore), on("works", None)]),
        // Von Thünen's own picture: what the land bears, how far the market is, what it pays.
        set("view.set.rings", vec![on("land_use", None), lines(on("rent", None)), on("markets", None)]),
        set("view.set.wages", vec![on("real_wage", None), on("moving", None), on("works", None)]),
    ]
}
