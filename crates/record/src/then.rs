//! The board of an earlier month, as far as it was written down.
//!
//! A region is kept whole once a year. Between two of those evenings the record has what it
//! keeps by the month: how many people live where, what things cost, who earns what. Put back into
//! the board of the kept year they make one that tells of the month asked for, for the moment until
//! `game` has lived that month again and has all of it. What is not in the record stays that of the
//! year, and whoever shows it says so.

use crate::list::HECTARE;
use crate::{At, MeasureId, Record, Sight};
use base::*;
use board::{Board, Flow, WorksState};
use books::Why;
use facts::Ware;
use std::collections::BTreeMap;
use std::sync::Arc;
use ways::Ways;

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
    fn beds(&self, key: &str, mut put: impl FnMut(BedId, f64)) { self.each(key, At::Region, |at, v| if let At::Bed(b) = at { put(b, v); }); }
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

/// The region in the month a day lies in, out of that of a later day.
pub(crate) fn sight_of(record: &Record, later: &Sight, day: Day) -> Sight {
    Sight { day, board: Arc::new(board_of(record, later, day)), ways: Arc::new(ways_of(record, later, day)), ..later.clone() }
}

fn board_of(record: &Record, later: &Sight, day: Day) -> Board {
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
    of.towns("rooms_let", |t, v| if let Some(l) = b.towns.get_mut(t) { l.on_lease = (v as f32, ByMonth::NONE); });
    of.towns("rent_paid", |t, v| if let Some(l) = b.towns.get_mut(t) { l.on_lease.1 = ByMonth::of(l.on_lease.0 * v as f32); });
    of.towns("heard_hope", |t, v| if let Some(h) = b.hearing.heard.get_mut(t) { h.hope = v as f32; });
    of.towns("town_rent", |t, v| if let Some(l) = b.towns.get_mut(t) { l.ground[0] = ByYear::of(v / HECTARE).kept(); });
    of.towns("town_rent_edge", |t, v| if let Some(l) = b.towns.get_mut(t) { l.ground[1] = ByYear::of(v / HECTARE).kept(); });

    for l in b.living.rows_mut() {
        // Nobody writes down a nought of these.
        (l.hungry, l.students, l.away, l.roofless) = (0, 0, 0, 0);
        l.moved_to.clear();
    }
    of.each("moved", At::Region, |at, v| if let At::Between(from, to, _) = at && let Some(l) = b.living.get_mut(from) { l.moved_to.push((to, ByYear::of(v).a_month().kept())); });
    for l in b.living.rows_mut() { l.moved_to.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0))); }
    let mut living = |key: &str, put: &dyn Fn(&mut board::LivingLine, f64)| of.towns(key, |t, v| if let Some(l) = b.living.get_mut(t) { put(l, v); });
    const PASSED: [&str; board::TURNS] = ["births", "deaths", "arrivals", "departures", "settlers", "emigrants", "came_home", "by_road", "weddings"];
    for (n, key) in PASSED.into_iter().enumerate() { living(key, &|l, v| l.in_a_year[n] = ByYear::of(v).kept()); }
    living("couples", &|l, v| l.homes.wed = v as f32);
    living("wed_at", &|l, v| l.homes.wed_at = v as f32);
    living("born_to", &|l, v| l.homes.born = v as f32);
    living("families_planned", &|l, v| l.homes.plans = v as f32);
    living("lives_to", &|l, v| l.lives_to = v as f32);
    living("real_wage", &|l, v| l.real_wage = v as f32);
    living("good_life", &|l, v| l.good_life = v as f32);
    living("hungry", &|l, v| l.hungry = v.round() as u32);
    living("larder", &|l, v| l.larder.has = v as f32);
    living("fears_hunger", &|l, v| l.larder.fears = v as f32);
    living("told_of_hunger", &|l, v| l.larder.heard = v as f32);
    living("students", &|l, v| l.students = v.round() as u32);
    living("away", &|l, v| l.away = v.round() as u32);
    living("schooled", &|l, v| l.schooled = v as f32);
    living("own_roof", &|l, v| l.own_roof = v as f32);
    living("on_farms", &|l, v| l.on_farms = v as f32);
    living("roofless", &|l, v| l.roofless = v.round() as u32);

    // ------------------------------------------------------------ groups
    // How many of a group are children, or at work, is not written down: as many of a hundred as at
    // the end of the year.
    let mut heads: Vec<Option<f64>> = vec![None; b.groups.len()];
    of.groups("group_people", |g, v| if let Some(h) = heads.get_mut(g.index()) { *h = Some(v); });
    for (g, l) in b.groups.iter_mut() {
        let Some(v) = heads[g.index()] else {
            // Not there yet, or no more.
            l.gone = l.gone.filter(|d| *d <= day).or(Some(day));
            if !l.now.is_over() { let l = &mut *l.now; (l.women, l.men, l.children, l.at_work, l.looking) = (0, 0, 0, 0, 0); }
            continue;
        };
        l.gone = None;
        let l = &mut *l.now;
        // Old years are thinned out when a game grows large. Who had been gone for long when the next one was kept has only a stone there, without a row for his wants.
        l.met.resize(later.facts.wants.len(), 0.0);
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
    of.groups("group_coin", |g, v| if let Some(l) = b.groups.get_mut(g) { l.now.coin = Coin::from_f64(v); });
    of.groups("group_rooms", |g, v| if let Some(l) = b.groups.get_mut(g) { l.now.rooms = v as f32; });
    of.groups("group_school", |g, v| if let Some(l) = b.groups.get_mut(g) { l.now.school_years = v as f32; });
    of.groups("income", |g, v| if let Some(l) = b.groups.get_mut(g).map(|l| &mut *l.now) {
        let was: f32 = l.income.iter().map(|x| x.0).sum();
        if was > 0.0 { for x in &mut l.income { *x *= v as f32 / was; } } else { l.income = [v as f32, 0.0, 0.0, 0.0, 0.0].map(ByYear::of); }
    });

    for w in later.facts.wants.ids() {
        of.each("want_met", At::GroupWant(GroupId(0), w), |at, v| if let At::GroupWant(g, _) = at && let Some(x) = b.groups.get_mut(g).and_then(|l| l.now.met.get_mut(w.index())) { *x = v as f32; });
    }

    // Who had work, trade by trade, and how many had none, town by town.
    let mut at_work = beside(&b.groups, |l| Some((l.town, l.trade?)), |l| l.at_work);
    for t in b.towns.ids() {
        of.each("workers", At::Town(t), |at, v| if let At::TownWare(_, w) = at && let Some(Ware::Hours(k)) = later.facts.wares.get(w) && let Some(x) = at_work.get_mut(&(t, *k)) { x.1 = v; });
    }
    let mut looking = beside(&b.groups, |l| Some(l.town), |l| l.looking);
    of.towns("without_work", |t, v| if let Some(x) = looking.get_mut(&t) { x.1 = v; });
    let times = |n: &mut u32, of: Option<&(f64, f64)>| if let Some((was, is)) = of && *was > 0.0 { *n = (f64::from(*n) * is / was).round() as u32; };
    for l in b.groups.rows_mut().iter_mut().filter(|l| !l.now.is_over()) {
        if let Some(k) = l.trade { times(&mut l.now.at_work, at_work.get(&(l.town, k))); }
    }
    // Shared out among them, so that they come to what is written down. Where each of a hundred groups is
    // rounded by itself a town is a dozen people out.
    for (t, (was, is)) in looking {
        if was <= 0.0 { continue; }
        let mut these: Vec<&mut board::GroupLine> = b.groups.rows_mut().iter_mut().filter(|l| l.town == t && l.looking > 0).collect();
        let weights: Vec<f64> = these.iter().map(|l| f64::from(l.looking)).collect();
        for (l, n) in these.iter_mut().zip(share_out(is.round() as i64, &weights)) { l.now.looking = n as u32; }
    }

    // ------------------------------------------------------------ works, firms and banks
    let mut there = vec![false; b.works.len()];
    of.works("hands", |w, v| if let Some(l) = b.works.get_mut(w) { l.now.hands = v as f32; there[w.index()] = true; });
    of.works("busy", |w, v| if let Some(l) = b.works.get_mut(w) { l.now.busy = v as f32; });
    of.works("earns", |w, v| if let Some(l) = b.works.get_mut(w) { l.now.earns = ByYear::of(v).kept(); });
    for (w, l) in b.works.iter_mut() {
        // Its `since` is that of how it stands now and not of the works, so it is no witness for a day before.
        let ran = there[w.index()] && l.hands > 0.0;
        if !there[w.index()] { l.state = WorksState::Gone; } else if l.state == WorksState::Gone || (ran && matches!(l.state, WorksState::Cold | WorksState::Derelict | WorksState::Rising | WorksState::Homes)) { l.state = WorksState::Running; }
        // One that has gone since counts none any more. How many small ones of a kind stood there is not written down.
        if !l.now.is_over() { l.now.how_many = if matches!(l.state, WorksState::Gone | WorksState::Homes) { 0 } else { l.how_many.max(1) }; }
    }
    for f in b.firms.rows_mut() { stood(Some(f.founded), &mut f.gone, day); }
    let mut there = vec![false; b.banks.len()];
    of.banks("deposits", |x, v| if let Some(l) = b.banks.get_mut(x) { l.owes_savers = Coin::from_f64(v); there[x.index()] = true; });
    of.banks("lent", |x, v| if let Some(l) = b.banks.get_mut(x) { l.lent = Coin::from_f64(v); });
    of.banks("bank_notes", |x, v| if let Some(l) = b.banks.get_mut(x) { l.notes = Coin::from_f64(v); });
    of.banks("bank_own", |x, v| if let Some(l) = b.banks.get_mut(x) { l.own = Coin::from_f64(v); });
    for l in b.banks.rows_mut() { (l.lost, l.pays, l.asks) = (ByMonth::NONE, 0.0, [0.0; 2]); }
    of.banks("bank_lost", |x, v| if let Some(l) = b.banks.get_mut(x) { l.lost = ByYear::of(v).a_month().kept(); });
    of.banks("savings_rate", |x, v| if let Some(l) = b.banks.get_mut(x) { l.pays = v as f32; });
    of.banks("loan_rate", |x, v| if let Some(l) = b.banks.get_mut(x) { l.asks[0] = v as f32; });
    of.banks("venture_rate", |x, v| if let Some(l) = b.banks.get_mut(x) { l.asks[1] = v as f32; });
    for (x, l) in b.banks.iter_mut() { l.gone = if there[x.index()] { None } else { l.gone.filter(|d| *d <= day).or(Some(day)) }; }

    // ------------------------------------------------------------ wares
    let month = |v: f64| -> ByMonth<Amount> { ByYear::of(v).a_month().kept() };
    let towns: Vec<TownId> = b.towns_alive().map(|t| t.0).filter(|t| t.index() < b.wares.rows()).collect();
    for t in towns {
        for l in b.wares.row_mut(t) {
            (l.price, l.going, l.told, l.slow, l.next, l.turned_away, l.or_sown, l.short_at) = (None, None, None, None, None, None, None, None);
            (l.use_paid, l.worth, l.fetches) = (None, None, None);
            for x in [&mut l.made, &mut l.used, &mut l.sold, &mut l.short, &mut l.unmet, &mut l.bare, &mut l.kept, &mut l.to_keep, &mut l.to_carry, &mut l.to_use, &mut l.use_usual, &mut l.offered, &mut l.came, &mut l.went] { *x = ByMonth::NONE; }
            l.stored = Amount::NONE;
        }
        let mut ware = |key: &str, put: &dyn Fn(&mut board::WareLine, f64)| of.each(key, At::Town(t), |at, v| if let At::TownWare(_, w) = at { put(&mut b.wares[(t, w)], v); });
        ware("price", &|l, v| (l.price, l.going) = (Some(Price::from_f64(v)), Some(Price::from_f64(v))));
        ware("use_price", &|l, v| l.use_paid = Some(Price::from_f64(v)));
        ware("made", &|l, v| l.made = month(v));
        ware("used", &|l, v| l.used = month(v));
        ware("sold", &|l, v| l.sold = month(v));
        // Of what was lacking the record knows how much was wanted for use here. All the rest is given to merchants, who would
        // have carried it off: how much of it others wanted for their stores is not written down.
        ware("short", &|l, v| (l.short, l.bare, l.to_carry) = (month(v), month(v), month(v)));
        ware("unmet", &|l, v| { l.unmet = month(v); l.to_carry = (l.short - l.unmet).at_least_none(); });
        ware("came", &|l, v| l.came = month(v));
        ware("went", &|l, v| l.went = month(v));
        ware("stored", &|l, v| l.stored = Amount::from_f64(v));
        if t.index() < b.costs.rows() {
            for l in b.costs.row_mut(t) { (l.cost, l.shown.cost) = (None, None); }
            of.each("cost", At::Town(t), |at, v| if let At::TownWare(_, w) = at && let Some(Ware::Good(good)) = later.facts.wares.get(w) {
                let l = &mut b.costs[(t, *good)];
                // What the page of costs is for, in whose place only what was shown is written down.
                (l.cost, l.shown.cost) = (Some(Price::from_f64(v)), Some(Price::from_f64(v)));
                // What is in it, as the parts were to one another at the end of the year.
                let p = &mut l.shown.parts;
                let parts = [&mut p.goods, &mut p.fuel, &mut p.wages, &mut p.ground, &mut p.wear, &mut p.waiting, &mut p.carriage];
                let was: f64 = parts.iter().map(|x| f64::from(**x)).sum();
                if was > 0.0 { for x in parts { *x = (f64::from(*x) * v / was) as f32; } }
            });
        }
        if t.index() < b.known.rows() { for k in b.known.row_mut(t).iter_mut().filter(|k| k.skill > 0.0 && k.since > day) { k.skill = 0.0; } }
        if t.index() < b.known.rows() { of.each("skill", At::Town(t), |at, v| if let At::TownIdea(_, i) = at { b.known[(t, i)].skill = v as f32; }); }
    }

    // What a works made is written down by its worth: so much of everything as comes to that at the prices of the month.
    let worth = |b: &Board, l: &board::WorksLine| -> f64 {
        let good = |o: &board::Output| later.facts.recipes.get(o.recipe).and_then(|r| r.makes.first()).map(|m| later.facts.find.good_ware[m.0]);
        let price = |w: WareId| b.wares[(l.town, w)].went_for().map_or(0.0, |p| p.to_f64());
        if l.town.index() < b.wares.rows() { l.makes.iter().filter_map(|o| Some((o.a_month.to_f64() * price(good(o)?)).a_year().0)).sum() } else { 0.0 }
    };
    let mut made: Vec<(WorksId, f64)> = Vec::new();
    of.works("works_makes", |w, v| made.push((w, v)));
    for (w, v) in made {
        let Some(was) = b.works.get(w).map(|l| worth(&b, l)).filter(|x| *x > 0.0) else { continue };
        for o in &mut b.works[w].now.makes { o.a_month = (o.a_month.to_f64() * v / was).kept(); }
    }

    // What went from town to town, with what was paid for it.
    let mut flows: Vec<Flow> = Vec::new();
    of.each("sent", At::Region, |at, v| if let At::Between(from, to, w) = at && let Some(Ware::Good(good)) = later.facts.wares.get(w) {
        flows.push(Flow { good: *good, from, to, a_month: month(v), coin: ByMonth::NONE });
    });
    flows.sort_by_key(|f| (f.good, f.from, f.to));
    of.each("sent_value", At::Region, |at, v| if let At::Between(from, to, w) = at && let Some(Ware::Good(good)) = later.facts.wares.get(w) {
        if let Ok(n) = flows.binary_search_by_key(&(*good, from, to), |f| (f.good, f.from, f.to)) { flows[n].coin = ByYear::of(v).a_month().kept(); }
    });
    b.flows = flows;

    // ------------------------------------------------------------ the land, and what lies in it
    ground(&of, later, &mut b);
    for l in b.lodes.rows_mut() {
        if l.found.is_some_and(|d| d > day) { *l = Default::default(); }
        (l.dug_t, l.years_left) = (ByYear::NONE, None);
    }
    of.beds("ore_known", |x, v| if let Some(l) = b.lodes.get_mut(x) { l.known_t = v; });
    of.beds("ore_dug", |x, v| if let Some(l) = b.lodes.get_mut(x) { l.dug_t = ByYear::of(v); });
    of.beds("years_left", |x, v| if let Some(l) = b.lodes.get_mut(x) { l.years_left = Some(v as f32); });

    // What is owed for goods is written down town by town, and not who owes it: each as much of it as in the later year.
    for (key, one) in [("on_trust", (|l| &mut l.owes) as fn(&mut board::TrustLine) -> &mut Coin), ("on_trust_late", |l| &mut l.late)] {
        let mut sums: BTreeMap<TownId, (f64, f64)> = BTreeMap::new();
        for (_, l) in &mut b.trust { let town = l.town; sums.entry(town).or_default().0 += one(l).to_f64(); }
        of.towns(key, |t, v| if let Some(x) = sums.get_mut(&t) { x.1 = v; });
        for (_, l) in &mut b.trust { if let Some((was, is)) = sums.get(&l.town).filter(|x| x.0 > 0.0) { let x = one(l); *x = Coin::from_f64(x.to_f64() * is / was); } }
    }

    // ------------------------------------------------------------ councils and the state
    let mut council = |key: &str, put: fn(&mut board::CouncilLine, f64)| of.towns(key, |t, v| if let Some(l) = b.councils.get_mut(t) { put(l, v); });
    council("council_rate", |l, v| l.rate = v as f32);
    council("poor_rate", |l, v| l.poor.rate = v as f32);
    council("no_bread", |l, v| l.poor.lacks = v as f32);
    council("fed_by_parish", |l, v| l.poor.fed = v as f32);
    council("council_coin", |l, v| l.coin = Coin::from_f64(v));
    council("piped_water", |l, v| l.water = v as f32);
    council("drains", |l, v| l.drains = v as f32);
    council("school_places", |l, v| l.schools = v as f32);
    council("hospital_beds", |l, v| l.beds = v as f32);
    council("watch", |l, v| l.watch = v as f32);
    council("order", |l, v| l.order = v as f32);
    council("public_worth", |l, v| l.worth = v as f32);
    if let Some(v) = of.region("treasury") { b.treasury.coin = Coin::from_f64(v); }
    if let Some(v) = of.region("state_owes") { b.treasury.owes = Coin::from_f64(v); }
    // What it took in taxes and paid out, each line as large beside the others as at the end of the year.
    let to = |lines: &mut Vec<(Why, ByMonth<Coin>)>, is: Option<f64>, counts: &dyn Fn(Why) -> bool| {
        let was: ByMonth<f64> = lines.iter().filter(|l| counts(l.0)).map(|l| l.1.to_f64()).sum();
        if let Some(is) = is.filter(|_| was.is_some()) { for l in lines.iter_mut().filter(|l| counts(l.0)) { l.1 = ByMonth::of(l.1.to_f64().0 * is / rate::MONTHS_IN_YEAR / was.0).kept(); } }
    };
    to(&mut b.treasury.took, of.region("taxes"), &|w| w == Why::Tax);
    let mut spent = std::mem::take(&mut b.treasury.spent);
    to(&mut spent, of.region("state_spends"), &|w| !crate::list::only_moves(&b.treasury, &later.facts, w));
    b.treasury.spent = spent;
    if let Some(v) = of.region("state_hands") { b.treasury.hands = v as f32; }
    if let Some(v) = of.region("state_clerks") { b.treasury.clerks = v as f32; }
    for w in board::Whose::ALL {
        let one = &mut b.lies.of[w as usize];
        for (what, is) in [("coin", &mut one.coin), ("still", &mut one.still)] { if let Some(v) = of.region(&format!("{what}_{}", w.name())) { *is = Coin::from_f64(v); } }
    }
    if let Some(v) = of.region("dearer") { b.dearer = v as f32; }
    if let Some(v) = of.region("court") { b.treasury.court = v as f32; }
    b.look_over_again(&later.land);
    b
}

/// What the fields bore and who worked them. A piece that has been cut out since has the figures of the
/// one it was a part of, and of whatever adds up its share.
fn ground(of: &Of, later: &Sight, b: &mut Board) {
    let many = later.land.tracts.len();
    let read = |key: &str| {
        let mut out = vec![f64::NAN; many];
        of.each(key, At::Region, |at, v| if let At::Tract(t) = at && t.index() < many { out[t.index()] = v; });
        out
    };
    let km2 = read("area");
    let pieces: Vec<(TractId, usize, f64)> = later.land.in_use().map(|(t, x)| (t, later.land.as_of(t, of.day).index(), x.area_m2 as f64 / 1.0e6)).map(|(t, was, mine)| (t, was, if km2[was] > 0.0 { (mine / km2[was]).min(1.0) } else { 1.0 })).collect();
    // Land that sold nowhere then, and of which families held nothing.
    for (t, ..) in &pieces { if let Some(l) = b.tracts.get_mut(*t) { (l.market, l.reach, l.own) = (None, 0.0, 0.0); } }
    let mut put = |key: &str, adds: bool, put: &dyn Fn(&mut board::TractLine, f64)| {
        let all = read(key);
        let nought = MeasureId::of(key).is_some_and(|m| m.measure().empty == crate::Empty::Nought);
        for (t, was, share) in &pieces {
            let v = if all[*was].is_nan() && nought { 0.0 } else { all[*was] };
            if !v.is_nan() && let Some(l) = b.tracts.get_mut(*t) { put(l, if adds { v * share } else { v }); }
        }
    };
    put("rent", false, &|l, v| l.rent = ByYear::of(v).kept());
    put("soil", false, &|l, v| l.soil = v as f32);
    put("harvest", false, &|l, v| l.harvest = v as f32);
    put("market", false, &|l, v| l.market = Some(TownId(v as u32)));
    put("reach", false, &|l, v| l.reach = v as f32);
    put("own_ground", false, &|l, v| l.own = v as f32);
    put("field_size", false, &|l, v| l.field_ha = v as f32);
    put("snow", false, &|l, v| l.snow = v as f32);
    put("field_hands", true, &|l, v| l.hands = v as f32);
    put("timber", true, &|l, v| l.timber_m3 = v as f32);
    // Which crops and which beasts is not written down: as at the end of the year, in other numbers.
    fn times<I>(list: &mut Vec<(I, f32)>, to: f64) {
        let was: f64 = list.iter().map(|x| f64::from(x.1)).sum();
        if to <= 0.0 { list.clear(); } else if was > 0.0 { for x in list { x.1 = (f64::from(x.1) * to / was) as f32; } }
    }
    put("field_land", true, &|l, v| times(&mut l.crops, v));
    put("herds", true, &|l, v| times(&mut l.herds, v));
}

/// The ways of the month a day lies in: what passed on each of them then, and its toll. When each was
/// laid and closed they know by themselves.
fn ways_of(record: &Record, later: &Sight, day: Day) -> Ways {
    let mut ways = Ways::clone(&later.ways);
    // Where nothing was asked no toll is written down.
    for l in ways.links.rows_mut() { l.toll[0] = Price::default(); }
    let of = Of { record, day };
    let days = f64::from(calendar::DAYS_IN_YEAR);
    let mut link = |key: &str, put: &dyn Fn(&mut ways::Link, f64)| of.each(key, At::Region, |at, v| if let At::Link(x) = at && let Some(l) = ways.links.get_mut(x) { put(l, v); });
    link("traffic_forth", &|l, v| l.tonnes[0] = (v / days) as f32);
    link("traffic_back", &|l, v| l.tonnes[1] = (v / days) as f32);
    link("travellers", &|l, v| {
        // As many one way as the other, where it is not known better.
        let (was, is) = (f64::from(l.people[0] + l.people[1]), v / days);
        l.people = if was > 0.0 { l.people.map(|n| (f64::from(n) * is / was) as f32) } else { [(is / 2.0) as f32; 2] };
    });
    link("toll", &|l, v| l.toll[0] = Price::from_f64(v));
    // A road into which another has run since was one then. Its other pieces tell what passed on the whole.
    let mut knows: Vec<bool> = vec![false; ways.links.len()];
    of.each("traffic_forth", At::Region, |at, _| if let At::Link(x) = at && let Some(k) = knows.get_mut(x.index()) { *k = true; });
    let pieces: Vec<(LinkId, LinkId)> = ways.links.iter().filter(|(id, l)| !knows[id.index()] && l.opened <= day).filter_map(|(id, _)| Some((id, whole(&ways, id, |l| knows[l.index()])?))).collect();
    for (piece, of) in pieces {
        let (tonnes, people, toll) = (ways.links[of].tonnes, ways.links[of].people, ways.links[of].toll);
        let l = &mut ways.links[piece];
        (l.tonnes, l.people, l.toll) = (tonnes, people, toll);
    }
    ways
}

/// The link that a piece of a road was cut from. The first part kept its name (`ways`, `cut`), so one goes back
/// from piece to piece to one that was known.
fn whole(ways: &Ways, piece: LinkId, known: impl Fn(LinkId) -> bool) -> Option<LinkId> {
    let mut at = piece;
    for _ in 0..ways.links.len() {
        if known(at) { return Some(at); }
        let l = ways.links.get(at)?;
        let begins = l.ends[0];
        at = ways.nodes.get(begins)?.links.iter().copied().find(|b| *b != at && ways.links.get(*b).is_some_and(|b| b.ends[1] == begins && b.opened == l.opened && b.kind == l.kind && b.owner == l.owner))?;
    }
    None
}

/// What a region that was put together like this still tells as on the later day, or nearly so. A screen may show
/// it all the same, for the line over every panel says of which day it is. A figure that is not in this list is that
/// of its month, and the smoke test on earlier days holds each of them against the record.
pub const NOT_PUT_BACK: &[&str] = &[
    // Only the sum or the mean of these is written down, and not whose they are.
    "at_work", "died_hungry", "died_of_fever", "died_of_town", "children", "old", "income_wages", "income_business", "income_rent", "income_shares", "income_relief",
    "fears_loss", "living_pays", "living_gets", "cost_goods", "cost_fuel", "cost_wages", "cost_ground", "cost_wear", "cost_waiting", "cost_carriage", "hours_in",
    "bought_by_people", "bought_by_works", "bought_by_builders", "bought_by_merchants", "bought_by_public", "output", "works_count",
    "power", "power_hands", "power_horses", "power_water", "power_wind", "power_steam", "power_engine", "power_wire", "building_hands", "building_bill",
    "idea_could", "idea_does", "idea_use", "work_hours", "worked_days", "holy_days", "mondays_off", "saturdays_off", "holidays_off", "wage", "hours_wanted",
    // The land and the ways themselves are those of the later day: how the ground is parted and used, how far it is
    // to market, how a road is cut up by those that join it, and what carriers ask.
    "land_use", "fields", "grass", "woods", "built", "wild_land", "area", "owner", "market_km", "ore_left", "warmth", "rain", "way_km", "way_year", "full",
    "km_paths", "km_roads", "km_canals", "km_rails", "km_pipes", "km_wires", "carried_road", "carried_canal", "carried_river", "carried_sea", "carried_rail",
    "ridden_road", "ridden_rail", "ridden_water", "ridden_air", "rate_road", "rate_boat", "rate_rail", "carriage", "parks", "public_buildings",
    // What an economist looks for is added up over all that was paid, owed, begun and had.
    "hours_worked", "land_hours", "in_use", "money_base", "money_ready", "money_all", "paid_all", "still_share", "debt_all", "families_get", "saving", "investment", "homes_begun",
    "unequal_income", "unequal_wealth", "bought_many", "adds", "plants_shut", "income_dividend", "land_farmed", "land_farmed_share", "ideas_used",
    // Which doors were open is not written down, only what each house asked.
    "banks_open", "banks_lend", "banks_venture", "lent_anew", "savings_shut",
];

/// Which figures a sight tells otherwise than they are written down for a day, each with how many
/// places it has there and at how many of them it differs.
pub(crate) fn unlike(record: &Record, sight: &Sight, day: Day) -> Vec<(&'static str, usize, usize)> {
    let mut out = Vec::new();
    // Growth is what is left when deaths and departures are taken from births and arrivals, and each of
    // those was written down to a thousandth part. Where they nearly make up for one another what is left
    // can be no nearer than they are.
    let rest = |key: &str, at: At| {
        let At::Town(t) = at else { return 0.0 };
        let (Some(l), Some(line)) = (sight.board.living.get(t).filter(|_| key == "growth"), sight.board.towns.get(t)) else { return 0.0 };
        0.001 * l.in_a_year[..5].iter().map(|n| n.0).sum::<f32>() / line.everybody().max(1) as f32
    };
    for (i, m) in crate::measures().iter().enumerate().filter(|m| m.1.two.is_none()) {
        let measure = MeasureId(i as u16);
        // As near as it is kept, and as near as whole people can be shared out.
        let near = |v: f32| match m.grain {
            crate::Grain::Ratio if m.unit == Unit::Count => (v.abs() * 0.005).max(1.0),
            crate::Grain::Fine | crate::Grain::Ratio => v.abs() * 0.005 + 1e-6,
            crate::Grain::Steps(x) => x * 1.01,
            crate::Grain::Whole => 0.01,
        };
        let (mut all, mut other) = (0, 0);
        m.read(sight, &mut |at, v| {
            // One that was laid afterwards lies there in vain: a map leaves it out by its day.
            if let At::Link(l) = at && sight.ways.links.get(l).is_some_and(|l| l.opened > day) { return; }
            all += 1;
            let told = |at: At| record.value(crate::Figure { measure, at }, day);
            // Of a road that has been cut in two since the record has the whole.
            let there = told(at).or_else(|| if let At::Link(l) = at { whole(&sight.ways, l, |l| told(At::Link(l)).is_some()).and_then(|l| told(At::Link(l))) } else { None });
            if there.is_none_or(|t| (t - v).abs() > near(v) + rest(m.key, at)) && !(there.is_none() && v == 0.0) { other += 1; }
        });
        if other > 0 { out.push((m.key, all, other)); }
    }
    out
}
