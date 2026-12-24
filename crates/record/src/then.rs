//! The board of an earlier month, as far as it was written down.
//!
//! A region is kept whole once a year. Between two of those evenings the record has what it
//! keeps by the month: how many people live where, what things cost, who earns what. Put back into
//! the board of the kept year they make one that tells of the month asked for, for the moment until
//! `game` has lived that month again and has all of it. What is not in the record stays that of the
//! year, and whoever shows it says so.

use crate::list::{HECTARE, MONTHS_A_YEAR};
use crate::{At, MeasureId, Record, Sight};
use base::*;
use board::{Board, Flow, WorksState};
use facts::Ware;
use std::collections::BTreeMap;

/// The figures of one measure on a day, as numbers.
struct Of<'a> { record: &'a Record, day: Day }

impl Of<'_> {
    /// Every place that has it.
    fn each(&self, key: &str, of: At, mut put: impl FnMut(At, f64)) {
        let Some(id) = MeasureId::of(key) else { return };
        for (at, v) in self.record.everywhere(id, of, self.day) { put(at, f64::from(v)); }
    }
    fn towns(&self, key: &str, mut put: impl FnMut(TownId, f64)) { self.each(key, At::Region, |at, v| if let At::Town(t) = at { put(t, v); }); }
    fn groups(&self, key: &str, mut put: impl FnMut(GroupId, f64)) { self.each(key, At::Region, |at, v| if let At::Group(g) = at { put(g, v); }); }
    fn works(&self, key: &str, mut put: impl FnMut(WorksId, f64)) { self.each(key, At::Region, |at, v| if let At::Works(w) = at { put(w, v); }); }
    fn banks(&self, key: &str, mut put: impl FnMut(BankId, f64)) { self.each(key, At::Region, |at, v| if let At::Bank(b) = at { put(b, v); }); }
    fn tracts(&self, key: &str, mut put: impl FnMut(TractId, f64)) { self.each(key, At::Region, |at, v| if let At::Tract(t) = at { put(t, v); }); }
    fn region(&self, key: &str) -> Option<f64> { crate::Figure::of(key, At::Region).and_then(|f| self.record.value(f, self.day)).map(f64::from) }
}

/// Whoever came after the day is not there yet, and whoever went after it is still there.
fn stood(began: Option<Day>, gone: &mut Option<Day>, day: Day) -> bool {
    if gone.is_some_and(|g| g > day) { *gone = None; }
    if let Some(began) = began.filter(|b| *b > day) { *gone = Some(began); }
    gone.is_none()
}

/// Sums of a count over the groups of one kind, each beside the figure that is to stand in its place:
/// nought where none is written down.
fn beside<K: Ord>(groups: &Table<GroupId, board::GroupLine>, kind: impl Fn(&board::GroupLine) -> Option<K>, count: impl Fn(&board::GroupLine) -> u32) -> BTreeMap<K, (f64, f64)> {
    let mut out: BTreeMap<K, (f64, f64)> = BTreeMap::new();
    for l in groups.rows() { if let Some(k) = kind(l) { out.entry(k).or_default().0 += f64::from(count(l)); } }
    out
}

/// The board of the month a day lies in, out of that of a later day.
pub(crate) fn board_of(record: &Record, later: &Sight, day: Day) -> Board {
    let mut b = Board::clone(&later.board);
    let of = Of { record, day };
    let whole = |v: f64| v.round().max(0.0) as u32;

    // ------------------------------------------------------------ towns and their people
    for t in b.towns.rows_mut() { stood(Some(t.founded), &mut t.gone, day); }
    for v in b.villages.rows_mut() { stood(Some(v.began), &mut v.gone, day); }
    of.towns("people", |t, v| if let Some(l) = b.towns.get_mut(t) { l.people = whole(v); });
    of.towns("all_people", |t, v| if let Some(l) = b.towns.get_mut(t) { l.country = whole(v).saturating_sub(l.people); });
    of.towns("built_land", |t, v| if let Some(l) = b.towns.get_mut(t) { l.built_m2 = (v * HECTARE) as i64; });
    of.towns("market_area", |t, v| if let Some(l) = b.towns.get_mut(t) { l.area_km2 = v as f32; });
    of.towns("rooms", |t, v| if let Some(l) = b.towns.get_mut(t) { l.rooms = whole(v); });
    of.towns("rooms_empty", |t, v| if let Some(l) = b.towns.get_mut(t) { l.rooms_empty = whole(v); });
    of.towns("town_rent", |t, v| if let Some(l) = b.towns.get_mut(t) { l.ground[0] = Price::from_f64(v / HECTARE); });
    of.towns("town_rent_edge", |t, v| if let Some(l) = b.towns.get_mut(t) { l.ground[1] = Price::from_f64(v / HECTARE); });

    for l in b.living.rows_mut() {
        (l.hungry, l.students, l.away) = (0, 0, 0);
        l.moved_to.clear();
    }
    of.each("moved", At::Region, |at, v| if let At::Between(from, to, _) = at && let Some(l) = b.living.get_mut(from) { l.moved_to.push((to, (v / MONTHS_A_YEAR) as f32)); });
    for l in b.living.rows_mut() { l.moved_to.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0))); }
    let mut living = |key: &str, put: &dyn Fn(&mut board::LivingLine, f64)| of.towns(key, |t, v| if let Some(l) = b.living.get_mut(t) { put(l, v); });
    const PASSED: [&str; board::TURNS] = ["births", "deaths", "arrivals", "departures", "settlers", "emigrants", "came_home", "by_road", "weddings"];
    for (n, key) in PASSED.into_iter().enumerate() { living(key, &|l, v| l.in_a_year[n] = v as f32); }
    living("couples", &|l, v| l.homes.wed = v as f32);
    living("wed_at", &|l, v| l.homes.wed_at = v as f32);
    living("born_to", &|l, v| l.homes.born = v as f32);
    living("families_planned", &|l, v| l.homes.plans = v as f32);
    living("lives_to", &|l, v| l.lives_to = v as f32);
    living("real_wage", &|l, v| l.real_wage = v as f32);
    living("good_life", &|l, v| l.good_life = v as f32);
    living("hungry", &|l, v| l.hungry = v.round() as u32);
    living("students", &|l, v| l.students = v.round() as u32);
    living("away", &|l, v| l.away = v.round() as u32);
    living("schooled", &|l, v| l.schooled = v as f32);

    // ------------------------------------------------------------ groups
    // How many of a group are children, or at work, is not written down: as many of a hundred as at
    // the end of the year.
    let mut heads: Vec<Option<f64>> = vec![None; b.groups.len()];
    of.groups("group_people", |g, v| if let Some(h) = heads.get_mut(g.index()) { *h = Some(v); });
    for (g, l) in b.groups.iter_mut() {
        let Some(v) = heads[g.index()] else {
            // Not there yet, or no more.
            l.gone = l.gone.filter(|d| *d <= day).or(Some(day));
            (l.women, l.men, l.children, l.at_work, l.looking) = (0, 0, 0, 0, 0);
            continue;
        };
        l.gone = None;
        let was = f64::from(l.women + l.men + l.children);
        let all = whole(v);
        if was > 0.0 {
            let part = |n: u32| (f64::from(n) * v / was).floor() as u32;
            (l.men, l.children, l.at_work, l.looking) = (part(l.men), part(l.children), part(l.at_work), part(l.looking));
            l.women = all - (l.men + l.children).min(all);
        } else {
            (l.women, l.men, l.children) = (all - all / 2, all / 2, 0);
        }
    }
    of.groups("group_coin", |g, v| if let Some(l) = b.groups.get_mut(g) { l.coin = Coin::from_f64(v); });
    of.groups("group_rooms", |g, v| if let Some(l) = b.groups.get_mut(g) { l.rooms = v as f32; });
    of.groups("group_school", |g, v| if let Some(l) = b.groups.get_mut(g) { l.school_years = v as f32; });
    of.groups("income", |g, v| if let Some(l) = b.groups.get_mut(g) {
        let was: f32 = l.income.iter().sum();
        if was > 0.0 { for x in &mut l.income { *x *= v as f32 / was; } } else { l.income = [v as f32, 0.0, 0.0, 0.0, 0.0]; }
    });

    // Who had work, trade by trade, and how many had none, town by town.
    let mut at_work = beside(&b.groups, |l| Some((l.town, l.trade?)), |l| l.at_work);
    for t in b.towns.ids() {
        of.each("workers", At::Town(t), |at, v| if let At::TownWare(_, w) = at && let Some(Ware::Hours(k)) = later.facts.wares.get(w) && let Some(x) = at_work.get_mut(&(t, *k)) { x.1 = v; });
    }
    let mut looking = beside(&b.groups, |l| Some(l.town), |l| l.looking);
    of.towns("without_work", |t, v| if let Some(x) = looking.get_mut(&t) { x.1 = v; });
    let times = |n: &mut u32, of: Option<&(f64, f64)>| if let Some((was, is)) = of && *was > 0.0 { *n = (f64::from(*n) * is / was).round() as u32; };
    for l in b.groups.rows_mut() {
        if let Some(k) = l.trade { times(&mut l.at_work, at_work.get(&(l.town, k))); }
        times(&mut l.looking, looking.get(&l.town));
    }

    // ------------------------------------------------------------ works, firms and banks
    let mut there = vec![false; b.works.len()];
    of.works("hands", |w, v| if let Some(l) = b.works.get_mut(w) { l.hands = v as f32; there[w.index()] = true; });
    of.works("busy", |w, v| if let Some(l) = b.works.get_mut(w) { l.busy = v as f32; });
    of.works("earns", |w, v| if let Some(l) = b.works.get_mut(w) { l.earns = v as f32; });
    for (w, l) in b.works.iter_mut() {
        if l.since > day || !there[w.index()] { l.state = WorksState::Gone; } else if l.state == WorksState::Gone { l.state = WorksState::Running; }
    }
    for f in b.firms.rows_mut() { stood(Some(f.founded), &mut f.gone, day); }
    let mut there = vec![false; b.banks.len()];
    of.banks("deposits", |x, v| if let Some(l) = b.banks.get_mut(x) { l.owes_savers = Coin::from_f64(v); there[x.index()] = true; });
    of.banks("lent", |x, v| if let Some(l) = b.banks.get_mut(x) { l.lent = Coin::from_f64(v); });
    of.banks("bank_notes", |x, v| if let Some(l) = b.banks.get_mut(x) { l.notes = Coin::from_f64(v); });
    of.banks("bank_own", |x, v| if let Some(l) = b.banks.get_mut(x) { l.own = Coin::from_f64(v); });
    of.banks("savings_rate", |x, v| if let Some(l) = b.banks.get_mut(x) { l.pays = v as f32; });
    of.banks("loan_rate", |x, v| if let Some(l) = b.banks.get_mut(x) { l.asks[0] = v as f32; });
    of.banks("venture_rate", |x, v| if let Some(l) = b.banks.get_mut(x) { l.asks[1] = v as f32; });
    for (x, l) in b.banks.iter_mut() { l.gone = if there[x.index()] { None } else { l.gone.filter(|d| *d <= day).or(Some(day)) }; }

    // ------------------------------------------------------------ wares
    let month = |v: f64| Amount::from_f64(v / MONTHS_A_YEAR);
    let towns: Vec<TownId> = b.towns_alive().map(|t| t.0).filter(|t| t.index() < b.wares.rows()).collect();
    for t in towns {
        for l in b.wares.row_mut(t) {
            (l.price, l.going, l.told, l.slow, l.next, l.turned_away) = (None, None, None, None, None, None);
            for x in [&mut l.made, &mut l.used, &mut l.sold, &mut l.short, &mut l.unmet, &mut l.offered, &mut l.came, &mut l.went, &mut l.stored] { *x = Amount::default(); }
        }
        let mut ware = |key: &str, put: &dyn Fn(&mut board::WareLine, f64)| of.each(key, At::Town(t), |at, v| if let At::TownWare(_, w) = at { put(&mut b.wares[(t, w)], v); });
        ware("price", &|l, v| l.price = Some(Price::from_f64(v)));
        ware("made", &|l, v| l.made = month(v));
        ware("used", &|l, v| l.used = month(v));
        ware("sold", &|l, v| l.sold = month(v));
        ware("short", &|l, v| l.short = month(v));
        ware("came", &|l, v| l.came = month(v));
        ware("went", &|l, v| l.went = month(v));
        ware("stored", &|l, v| l.stored = Amount::from_f64(v));
        if t.index() < b.known.rows() { for k in b.known.row_mut(t).iter_mut().filter(|k| k.skill > 0.0 && k.since > day) { k.skill = 0.0; } }
    }

    // What went from town to town, with what was paid for it.
    let mut flows: Vec<Flow> = Vec::new();
    of.each("sent", At::Region, |at, v| if let At::Between(from, to, w) = at && let Some(Ware::Good(good)) = later.facts.wares.get(w) {
        flows.push(Flow { good: *good, from, to, a_month: month(v), coin: Coin::default() });
    });
    flows.sort_by_key(|f| (f.good, f.from, f.to));
    of.each("sent_value", At::Region, |at, v| if let At::Between(from, to, w) = at && let Some(Ware::Good(good)) = later.facts.wares.get(w) {
        if let Ok(n) = flows.binary_search_by_key(&(*good, from, to), |f| (f.good, f.from, f.to)) { flows[n].coin = Coin::from_f64(v / MONTHS_A_YEAR); }
    });
    b.flows = flows;

    // ------------------------------------------------------------ the land, and what lies in it
    of.tracts("rent", |t, v| if let Some(l) = b.tracts.get_mut(t) { l.rent = v as f32; });
    of.tracts("soil", |t, v| if let Some(l) = b.tracts.get_mut(t) { l.soil = v as f32; });
    of.tracts("harvest", |t, v| if let Some(l) = b.tracts.get_mut(t) { l.harvest = v as f32; });
    of.tracts("field_hands", |t, v| if let Some(l) = b.tracts.get_mut(t) { l.hands = v as f32; });
    of.tracts("market", |t, v| if let Some(l) = b.tracts.get_mut(t) { l.market = Some(TownId(v as u32)); });
    for l in b.lodes.rows_mut() { if l.found.is_some_and(|d| d > day) { *l = Default::default(); } }

    // ------------------------------------------------------------ councils and the state
    let mut council = |key: &str, put: fn(&mut board::CouncilLine, f64)| of.towns(key, |t, v| if let Some(l) = b.councils.get_mut(t) { put(l, v); });
    council("council_rate", |l, v| l.rate = v as f32);
    council("council_coin", |l, v| l.coin = Coin::from_f64(v));
    council("piped_water", |l, v| l.water = v as f32);
    council("drains", |l, v| l.drains = v as f32);
    council("school_places", |l, v| l.schools = v as f32);
    council("hospital_beds", |l, v| l.beds = v as f32);
    council("watch", |l, v| l.watch = v as f32);
    council("public_worth", |l, v| l.worth = v as f32);
    if let Some(v) = of.region("treasury") { b.treasury.coin = Coin::from_f64(v); }
    if let Some(v) = of.region("state_owes") { b.treasury.owes = Coin::from_f64(v); }
    if let Some(v) = of.region("state_hands") { b.treasury.hands = v as f32; }
    if let Some(v) = of.region("court") { b.treasury.court = v as f32; }
    b
}
