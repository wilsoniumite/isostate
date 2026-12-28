//! What makes the news.
//!
//! A thing earns its place by how many people it touches, by being the first of its kind, or by
//! passing a mark. Where the one who tells it says how many went hungry, died, came or lost their
//! work, that is what it is weighed by, so that a hungry city goes before a hungry village and a town
//! that empties before a new pit. Of everything else he says how large it is beside others of its
//! kind; this page only says how much each kind matters to a reader, and compares. Nothing here goes
//! back into the region.

use crate::known::BEGINS;
use crate::lately::PAPERS;
use crate::told::TOP;
use crate::{At, Figure, Item, Record, Sight, ask};
use base::*;
use board::{Happening, Thing, What};
use std::collections::BTreeSet;
use std::sync::Arc;

/// From this size on a thing gets a headline.
pub(crate) const NEWS: f32 = 1.0;
/// From this size on it can be one of the great ones of a decade, and there are so many of
/// those at most. A history of three hundred years then keeps about a hundred.
const GREAT: f32 = 2.2;
const GREAT_IN_TEN_YEARS: usize = 4;
/// Never more than so many of the great ones are of one kind, or a decade of new machines
/// would hide its hunger.
const OF_ONE_KIND: usize = 2;
/// What slides in is one of so many largest of the last ten years: about four a year.
const SLIDES: f32 = 1.6;
const SLIDE_IN_A_YEAR: usize = 4;
/// And no more than so many of one kind in one year. When all prices run at once, the first few say it.
const SLIDE_OF_ONE_KIND: usize = 3;

/// What a price in one town matters beside one in the whole region.
const ONE_TOWN: f32 = 0.5;

/// How much a kind of thing matters to somebody who reads the paper, one of ordinary size;
/// and what is added for the first there ever was.
fn matters(what: What) -> (f32, f32) {
    use What::*;
    match what {
        Hunger => (1.6, 0.0),
        Sickness => (1.2, 0.0),
        TownFounded | TownOvertook => (1.1, 0.0),
        TownGone => (1.0, 0.0),
        PostFounded => (0.6, 0.0),
        PostGone => (0.4, 0.0),
        Settlers => (0.8, 2.5),
        OnTheRoad => (1.0, 1.5),
        NoRoof => (0.9, 1.0),
        Graduates => (0.4, 2.0),
        IdeaFirst => (1.0, 0.0),
        IdeaForgotten => (0.9, 0.0),
        IdeaSpread => (0.4, 0.0),
        NewsQuicker => (0.6, 1.5),
        GoodFirst => (0.5, 0.6),
        GoodGone => (1.0, 0.0),
        PriceRan => (1.0, 0.0),
        HarvestPoor => (0.8, 0.0),
        HarvestGood => (0.5, 0.0),
        WoodKept => (0.3, 1.2),
        LandSold => (0.3, 0.0),
        LandTaken => (0.6, 1.0),
        Flood => (0.9, 0.0),
        Ice => (0.6, 0.0),
        WayOpened => (0.8, 3.5),
        WayBettered => (0.5, 3.5),
        WayClosed => (0.6, 0.0),
        PublicOpened => (0.6, 1.8),
        HousesBuilt => (0.3, 0.0),
        HousesFell => (0.2, 0.0),
        // Something that was not built changes nothing one could see. Only the largest, such as a
        // tunnel given up half way, is a piece of news.
        ProjectStopped => (0.15, 0.0),
        CostsMore => (0.2, 0.0),
        MineSunk => (0.6, 1.2),
        MineSpent => (0.8, 0.0),
        OreFound => (0.7, 0.0),
        HoleDry => (0.3, 0.0),
        WorksOpened => (0.6, 0.0),
        WorksClosed => (0.7, 0.0),
        WorksGrew | WorksChanged | WorksSold | WorksReopened => (0.4, 0.0),
        WorksSlack => (0.3, 0.0),
        FirmFounded => (0.4, 0.0),
        FirmFailed => (0.7, 0.0),
        FollyFed => (1.0, 1.5),
        BankFailed => (1.0, 1.0),
        BankShort => (0.6, 0.0),
        BankLost => (0.8, 0.0),
        LawChanged => (1.1, 0.0),
        TreasuryShort => (0.8, 0.0),
        ByHand => (1.0, 0.0),
    }
}

/// Told when a parish feeds many (`state::relief`).
const FED: &str = "state.poor.fed";

/// A river that has gone back, with all that it did (`building::walls`).
const FLOOD: &str = "building.told.flood";

/// How many people a thing touches, and how hard it is on them, 1 being hunger. None where whoever
/// told it did not say, and where it cannot be said: a law, an idea.
fn touches(h: &Happening) -> Option<(f64, f64)> {
    use What::*;
    /// Whoever works feeds so many, himself among them; and so many live in a house, and mourn one of
    /// their own.
    const A_FAMILY: f64 = 4.0;
    let counts: Vec<f64> = h.said.args.iter().filter_map(|a| if let Arg::Number(n, Unit::Count) = a { Some(*n) } else { None }).collect();
    let first = counts.first().copied();
    let word = &*h.said.word.0;
    let hands = || (h.weight as f64).powi(2) * 20.0 * A_FAMILY;
    Some(match h.what {
        Hunger | Sickness if word.starts_with("record.died") => (first? * A_FAMILY, 1.3),
        // Whoever is given bread goes hungry no more, and has to ask for it.
        Hunger if word == FED => (first?, 0.2),
        Hunger => (first?, 1.0),
        // One in five thousand is what its teller calls ordinary.
        Sickness => (h.weight as f64 * 5000.0, 0.7),
        OnTheRoad => (first?, 1.0),
        Settlers => (first?, 0.8),
        // From how many it fell to how many.
        TownOvertook if counts.len() == 2 && !word.starts_with(BEGINS) => ((counts[0] - counts[1]).max(1.0), 1.1),
        HousesFell | HousesBuilt => (first? * A_FAMILY, 0.4),
        // By what it cost, which its teller gives as the root of years of pay in tens: water in the street
        // is mended with a broom and some lime, and whoever loses a year's pay has a family to feed.
        Flood if word == FLOOD => ((h.weight as f64).powi(2) * 10.0 * A_FAMILY, 1.0),
        // The same flood, told by the town whose houses it took. The paper has them under the other.
        Flood if word == "towns.told.river_took" => (0.0, 1.0),
        // `works` tells the size as the root of its hands in twenties.
        WorksClosed | MineSpent if h.weight > 0.3 => (hands(), 0.9),
        WorksOpened | WorksReopened => (hands(), 0.7),
        _ => return None,
    })
}

/// The size of a piece of news that touches so many: a hundred people one's own street would talk
/// about (0.8), a thousand are news (1.5), ten thousand stay in a history (2.3).
pub(crate) fn by_people(many: f64) -> f64 { (0.75 * maths::log10(many.max(1.0)) - 0.7).max(0.0) }

/// Of the first of its kind, how much of a first it is. A way is one as far as it leads somewhere: the first railway from town to town
/// changes a country, and eighty metres of paving before a mill do not.
fn leads_somewhere(h: &Happening) -> f32 {
    /// About half a day's walk there and back.
    const FAR_KM: f64 = 10.0;
    if !matches!(h.what, What::WayOpened | What::WayBettered) { return 1.0; }
    h.said.args.iter().find_map(|a| if let Arg::Number(km, Unit::Kilometres) = a { Some((km / FAR_KM).min(1.0) as f32) } else { None }).unwrap_or(1.0)
}

/// How large a piece of news it is. Ten times the size is not ten times the news, so above
/// the ordinary it grows with the number of digits.
pub(crate) fn size(h: &Happening, first: bool) -> f32 {
    let w = h.weight.max(0.0) as f64;
    let w = if w <= 1.0 { w } else { 1.0 + maths::ln(w) };
    let (much, for_the_first) = matters(h.what);
    // A price that runs away in one town is that town's news. The paper is the region's, and
    // when bread is dear everywhere it says so once; one town it names from about five times
    // the usual price (design page 20: that is where people noticed).
    let much = if h.what == What::PriceRan && h.of.iter().any(|t| matches!(t, Thing::Town(_))) { much * ONE_TOWN } else { much };
    // Whatever the player does is told, however small, and never pushes aside what the
    // region did by itself.
    let size = touches(h).map_or(much * w as f32, |(many, hard)| (by_people(many) * hard) as f32) + if first { for_the_first * leads_somewhere(h) } else { 0.0 };
    if h.what == What::ByHand { size.clamp(NEWS, SLIDES * 0.9) } else { size }
}

/// The weight that a happening needs to come out at this size, where it matters as much as others: the
/// way back through [`size`], for whoever has worked out himself how many it touches and how hard.
pub(crate) fn weight_of(size: f64) -> f32 { (if size <= 1.0 { size } else { maths::exp(size - 1.0) }) as f32 }

pub(crate) fn news(r: &Record, s: &Sight, from: Day, to: Day) -> Vec<Item> {
    let told = r.told.between(from, to);
    if told.is_empty() { return Vec::new(); }
    let last = r.months.last().or(r.years.last()).map_or(0, |p| p.id);
    let name = (from, to, r.told.all().len(), last);
    if let Some(found) = r.lately.desk().papers.get(name) { return found.to_vec(); }
    let great = great_ones(r, told[0].day.year(), told[told.len() - 1].day.year());
    let mut slides_from = (i32::MIN, SLIDES);
    let mut slid: Vec<What> = Vec::new();
    let mut out = Vec::new();
    // From the beginning of that year, for what slides in depends on what has slid in since.
    let year_begins = Day::of(told[0].day.year(), Month(0), 1) - 1;
    let start = r.told.place_after(year_begins);
    for (i, h) in r.told.between(year_begins, to).iter().enumerate() {
        let i = start + i;
        let first = r.told.is_first(i);
        let size = size(h, first);
        if size < NEWS { continue; }
        let year = h.day.year();
        if slides_from.0 != year { slides_from = (year, slides(r, year)); slid.clear(); }
        let slides = size >= slides_from.1 && h.what != What::ByHand && slid.iter().filter(|w| **w == h.what).count() < SLIDE_OF_ONE_KIND;
        if slides { slid.push(h.what); }
        if h.day <= from { continue; }
        out.push(item(r, s, h, first, slides, great.contains(&(i as u32))));
    }
    r.lately.desk().papers.put(name, Arc::new(out.clone()), PAPERS);
    out
}

pub(crate) fn greats(r: &Record, s: &Sight) -> Vec<Item> {
    let all = r.told.all();
    let (Some(first), Some(last)) = (all.first(), all.last()) else { return Vec::new() };
    great_ones(r, first.day.year(), last.day.year())
        .into_iter()
        .map(|i| {
            let i = i as usize;
            let first = r.told.is_first(i);
            item(r, s, &all[i], first, size(&all[i], first) >= SLIDES, true)
        })
        .collect()
}

/// How large a thing has to be in a year to slide in: as large as the fortieth of the ten years
/// before, or the fourth of one year before, where there is only that.
fn slides(r: &Record, year: i32) -> f32 {
    let years = r.told.all().first().map_or(0, |h| (year - h.day.year()).clamp(0, 10)) as usize;
    let mut before: Vec<f32> = r.told.tops(year - 10, year - 1).into_iter().map(|t| t.0).collect();
    let nth = years * SLIDE_IN_A_YEAR;
    if nth == 0 || before.len() < nth { return SLIDES; }
    before.sort_unstable_by(|a, b| b.total_cmp(a));
    before[nth - 1].max(SLIDES)
}

/// The great ones of every decade that these years touch, by their places in the list.
fn great_ones(r: &Record, from: i32, to: i32) -> BTreeSet<u32> {
    const _: () = assert!(TOP >= GREAT_IN_TEN_YEARS * 4);
    let all = r.told.all();
    let mut out = BTreeSet::new();
    for decade in from.div_euclid(10)..=to.div_euclid(10) {
        let mut top = r.told.tops(decade * 10, decade * 10 + 9);
        top.retain(|t| t.0 >= GREAT);
        top.sort_unstable_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
        let mut taken: Vec<&Happening> = Vec::new();
        for (_, i) in top {
            if taken.len() == GREAT_IN_TEN_YEARS { break; }
            let h = &all[i as usize];
            let alike = taken.iter().filter(|t| t.what == h.what).count();
            // The same thing twice, such as a hunger that lasts three years, is one event; and so is what the whole region went through and
            // one of its towns in the same year.
            let of_all = |h: &Happening| h.of.first() == Some(&Thing::Region);
            let same = taken.iter().any(|t| t.what == h.what && (t.of.first() == h.of.first() || (of_all(t) || of_all(h)) && (t.day - h.day).abs() < calendar::DAYS_IN_YEAR));
            if alike >= OF_ONE_KIND || same { continue; }
            taken.push(h);
            out.insert(i);
        }
    }
    out
}

// ---------------------------------------------------------------- wording

/// How many headlines there are for a kind of thing. More than one where it happens often,
/// so that a paper read for an hour does not repeat itself.
fn heads(h: &Happening) -> Option<(&'static str, u64)> {
    use What::*;
    Some(match h.what {
        Hunger if &*h.said.word.0 == FED => ("news.head.poor_fed", 1),
        TownFounded => ("news.head.town_founded", 3),
        TownGone => ("news.head.town_gone", 2),
        NoRoof => ("news.head.no_roof", 2),
        WorksOpened => ("news.head.works_opened", 3),
        WorksGrew => ("news.head.works_grew", 2),
        WorksChanged => ("news.head.works_changed", 1),
        WorksSlack => ("news.head.works_slack", 1),
        WorksClosed => ("news.head.works_closed", 3),
        WorksSold => ("news.head.works_sold", 1),
        FollyFed => ("news.head.folly_fed", 2),
        WorksReopened => ("news.head.works_reopened", 2),
        MineSunk => ("news.head.mine_sunk", 2),
        MineSpent => ("news.head.mine_spent", 2),
        WayOpened => ("news.head.way_opened", 2),
        WayBettered => ("news.head.way_bettered", 1),
        PublicOpened => ("news.head.public_opened", 2),
        IdeaFirst => ("news.head.idea_first", 2),
        IdeaForgotten => ("news.head.idea_forgotten", 1),
        HarvestPoor => ("news.head.harvest_poor", 2),
        HarvestGood => ("news.head.harvest_good", 2),
        Flood => ("news.head.flood", 2),
        Hunger => ("news.head.hunger", 2),
        Sickness => ("news.head.sickness", 2),
        Settlers => ("news.head.settlers", 2),
        OnTheRoad => ("news.head.on_the_road", 2),
        GoodFirst => ("news.head.good_first", 2),
        BankFailed => ("news.head.bank_failed", 2),
        BankShort => ("news.head.bank_short", 1),
        BankLost => ("news.head.bank_lost", 2),
        _ => return None,
    })
}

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

fn town(h: &Happening) -> Option<Arg> { h.of.iter().find(|t| matches!(t, Thing::Town(_))).and_then(|t| arg_of(*t)) }
fn good(h: &Happening) -> Option<Arg> { h.of.iter().find(|t| matches!(t, Thing::Good(_))).and_then(|t| arg_of(*t)) }
fn said_arg(h: &Happening, is: impl Fn(&Arg) -> bool) -> Option<Arg> { h.said.args.iter().find(|a| is(a)).cloned() }

/// What goes into a headline: the thing it is about first, and the town where it is second.
fn head_args(h: &Happening) -> Option<Vec<Arg>> {
    use What::*;
    let first = |is: fn(&Thing) -> bool| h.of.iter().find(|t| is(t)).and_then(|t| arg_of(*t));
    Some(match h.what {
        TownFounded | TownGone | HarvestPoor | HarvestGood | Hunger | Settlers | OnTheRoad | BankFailed | BankShort | BankLost => vec![town(h)?],
        // By its name: smallpox and famine fever are two things, and neither is the other's news.
        Sickness => vec![town(h)?, said_arg(h, |a| matches!(a, Arg::Phrase(_)))?],
        // What the river did is one headline; that a wall held it back, or that it took some houses, is
        // said in a few words by whoever tells it.
        Flood if h.said.word.0 == FLOOD => vec![town(h)?],
        WorksOpened | WorksGrew | WorksChanged | WorksSlack | WorksClosed | WorksSold | WorksReopened | MineSpent | FollyFed => vec![first(|t| matches!(t, Thing::Works(_)))?, town(h)?],
        MineSunk => vec![good(h)?, town(h)?],
        GoodFirst => vec![good(h)?, town(h)?],
        WayOpened | WayBettered => vec![said_arg(h, |a| matches!(a, Arg::WayKind(_)))?, town(h)?],
        PublicOpened => vec![said_arg(h, |a| matches!(a, Arg::Build(_)))?, town(h)?],
        IdeaFirst | IdeaForgotten => vec![first(|t| matches!(t, Thing::Idea(_)))?, town(h)?],
        _ => return None,
    })
}

fn item(r: &Record, s: &Sight, h: &Happening, first: bool, slides: bool, great: bool) -> Item {
    // What the record tells of deaths is a headline as it stands.
    let as_it_stands = h.said.word.0.starts_with("record.died");
    let own = match (heads(h).filter(|_| !as_it_stands), head_args(h)) {
        // The first of its kind has a headline of its own where that is worth one.
        (Some(_), Some(args)) if first && matches!(h.what, What::WayOpened | What::WayBettered) => Some(Said { word: Word::new("news.head.way_first"), args }),
        (Some(_), Some(args)) if first && h.what == What::PublicOpened => Some(Said { word: Word::new("news.head.public_first"), args }),
        (Some((word, many)), Some(args)) => {
            // The same event has the same headline however often it is read.
            let who = args.iter().fold(key_of(word), |k, a| k.and(match a {
                Arg::Town(t) => t.0 as u64,
                Arg::Works(w) => w.0 as u64,
                Arg::Good(g) => g.0 as u64,
                Arg::Idea(i) => i.0 as u64,
                _ => 0,
            }));
            let n = Chance::new(who.0).on(h.day).why("headline").below(many);
            Some(Said { word: Word::from(format!("{word}.{n}")), args })
        }
        _ => None,
    };
    // Under a headline of the paper's own stands the reason, or what was said if nobody told
    // the reason. Where what was said is the headline, the reason alone.
    let (head, body) = match own {
        Some(head) if h.what == What::Flood => (head, flooded(h)),
        Some(head) => (head, h.because.clone().or(Some(h.said.clone()))),
        None => (h.said.clone(), h.because.clone()),
    };
    Item {
        day: h.day,
        what: h.what,
        head,
        body,
        to: leads_to(h),
        at: h.at,
        earned: earned(r, s, h, first),
        slides,
        great,
    }
}

/// What was under water, what fell and what it cost.
fn flooded(h: &Happening) -> Option<Said> {
    let number = |unit: Unit| h.said.args.iter().filter_map(move |a| if let Arg::Number(n, u) = a { (*u == unit).then_some(*n) } else { None });
    let ha = number(Unit::Hectares).next()?;
    let mut counts = number(Unit::Count);
    let (houses, bridges, fell) = (counts.next()?, counts.next()?, counts.next().unwrap_or(0.0));
    let cost = h.said.args.iter().find(|a| matches!(a, Arg::Coin(_)))?.clone();
    let many = |n: f64| Arg::Number(n, Unit::Count);
    Some(Said::new("news.body.flood").with(Arg::Number(ha, Unit::Hectares)).with(many(houses)).with(many(fell)).with(many(bridges)).with(cost))
}

/// Where a click goes: to the thing itself, and never to a project, which is over by the time
/// anybody goes there.
fn leads_to(h: &Happening) -> Option<Thing> {
    let built = matches!(h.what, What::WayOpened | What::WayBettered | What::WayClosed | What::PublicOpened);
    let itself = h.of.iter().copied().find(|t| built && matches!(t, Thing::Link(_) | Thing::Site(_)));
    itself.or_else(|| h.of.iter().copied().find(|t| !matches!(t, Thing::Project(_) | Thing::Group(_))))
}

/// How many times the usual price a price is, where both were told, the new one first.
fn beside_the_usual(h: &Happening) -> Option<f64> {
    let mut told = h.said.args.iter().filter_map(|a| if let Arg::Price(p) = a { Some(p.to_f64()) } else { None });
    let (now, usual) = (told.next()?, told.next()?);
    (usual > 0.0).then(|| now / usual)
}

/// The number that earned a thing its place.
fn earned(r: &Record, s: &Sight, h: &Happening, first: bool) -> Said {
    use What::*;
    let number = |word: &'static str, n: f64, unit: Unit| Said::new(word).with(Arg::Number(n, unit));
    let said = |unit: Unit| h.said.args.iter().find_map(|a| match a {
        Arg::Number(n, u) if *u == unit => Some(*n),
        _ => None,
    });
    if h.what == ByHand { return Said::new("news.earned.by_hand"); }
    // A mark is passed once by each town and each good, which makes nobody the first.
    if first && !matches!(h.what, PriceRan | TownOvertook | GoodGone) { return Said::new("news.earned.first"); }
    if h.said.word.0.starts_with(BEGINS) { return Said::new("news.earned.begins"); }
    let by_size = || number("news.earned.size", h.weight as f64, Unit::Ratio);
    match h.what {
        // How many it killed is told when it is over, by the record and not by the town.
        Hunger | Sickness if h.said.word.0.starts_with("record.died") => said(Unit::Count).map_or_else(by_size, |n| number("news.earned.deaths", n, Unit::Count)),
        // How many it lost, of one that has emptied.
        TownOvertook if touches(h).is_some() => number("news.earned.fewer", touches(h).map_or(0.0, |t| t.0), Unit::Count),
        TownOvertook if h.said.word.0.starts_with("record.once.town_f") => said(Unit::Count).map_or_else(by_size, |n| number("news.earned.people", n, Unit::Count)),
        Hunger => said(Unit::Count).map_or_else(by_size, |n| number("news.earned.hungry", n, Unit::Count)),
        Settlers => said(Unit::Count).map_or_else(by_size, |n| number("news.earned.settlers", n, Unit::Count)),
        HarvestPoor | HarvestGood => said(Unit::Share).map_or_else(by_size, |n| number("news.earned.harvest", n, Unit::Share)),
        BankFailed => said(Unit::Share).map_or_else(by_size, |n| number("news.earned.savers", n, Unit::Share)),
        PriceRan => said(Unit::Ratio).or_else(|| beside_the_usual(h)).map_or_else(by_size, |n| number("news.earned.price", n, Unit::Ratio)),
        WorksOpened | WorksGrew | WorksChanged | WorksReopened | WorksClosed | WorksSold | WorksSlack | MineSunk | MineSpent => {
            let works = h.of.iter().find_map(|t| if let Thing::Works(w) = t { Some(*w) } else { None });
            // What opens has its hands some months later, and what closes had them before.
            let closes = matches!(h.what, WorksClosed | MineSpent | WorksSold);
            let hands = works.and_then(|w| Figure::of("hands", At::Works(w))).and_then(|f| {
                let page = |d: i32| ask::value(r, f, h.day + d).filter(|v| *v >= 1.0);
                if closes { page(-31).or(page(-365)) } else { page(92).or(page(0)) }
            });
            hands.map_or_else(by_size, |n| number("news.earned.hands", n as f64, Unit::Count))
        }
        WayOpened | WayBettered | WayClosed => {
            let link = h.of.iter().find_map(|t| if let Thing::Link(l) = t { s.ways.links.get(*l) } else { None });
            link.map_or_else(by_size, |l| number("news.earned.km", l.length_m / 1000.0, Unit::Kilometres))
        }
        TownOvertook | TownGone | TownFounded | Sickness => {
            let people = h.of.iter().find_map(|t| if let Thing::Town(t) = t { Some(*t) } else { None });
            let before = if h.what == TownGone { h.day - 365 } else { h.day };
            let people = people.and_then(|t| Figure::of("all_people", At::Town(t))).and_then(|f| ask::value(r, f, before)).filter(|v| *v >= 1.0);
            people.map_or_else(by_size, |n| number("news.earned.people", n as f64, Unit::Count))
        }
        _ => by_size(),
    }
}
