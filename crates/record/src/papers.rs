//! What makes the news: which of all that happened stands in the paper, slides in at the edge or stays in a history, and how it is worded.
//!
//! How large each thing is, whatever its kind, says [`crate::scale`]. Nothing here goes back into the region.

use crate::known::BEGINS;
use crate::lately::PAPERS;
use crate::scale::{FED, FLOOD, Touches};
use crate::told::TOP;
use crate::{At, Figure, Item, Record, Sight, ask};
use base::*;
use board::{Happening, Thing, What};
use std::collections::BTreeSet;
use std::sync::Arc;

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
    for (i, size) in r.told.headlines(r.told.place_after(year_begins), r.told.place_after(to)) {
        let h = &r.told.all()[i as usize];
        let year = h.day.year();
        if slides_from.0 != year { slides_from = (year, slides(r, year)); slid.clear(); }
        let slides = size >= slides_from.1 && h.what != What::ByHand && slid.iter().filter(|w| **w == h.what).count() < SLIDE_OF_ONE_KIND;
        if slides { slid.push(h.what); }
        if h.day <= from { continue; }
        out.push(item(r, s, h, r.told.is_first(i as usize), slides, great.contains(&i)));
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
            item(r, s, &all[i], r.told.is_first(i), r.told.size(i) >= SLIDES, true)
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
/// so that a paper read for an hour does not repeat itself. None where what is said is a headline as it stands: of a bank that opens its doors again
/// nobody writes that it breaks, and fields without seed are no thin sheaves.
fn heads(h: &Happening) -> Option<(&'static str, u64)> {
    use What::*;
    let word = &*h.said.word.0;
    Some(match h.what {
        BankFailed if word != "banks.shut" => return None,
        BankShort if word != "banks.short" => return None,
        HarvestPoor if word != "fields.harvest.poor" => return None,
        Hunger if word == FED => ("news.head.poor_fed", 1),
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
    // How much of the country it touches: its people, or its coin.
    let touched = r.told.touches(h);
    let by_size = || match touched {
        Some((Touches::Pounds(p), share)) => Said::new("news.earned.coin").with(Arg::Coin(Coin::from_f64(p))).with(Arg::Number(share, Unit::Share)),
        Some((Touches::People(n), _)) if n >= 1.0 => number("news.earned.touches", n, Unit::Count),
        _ => Said::new("news.earned.kind"),
    };
    if h.said.word.0 == crate::scale::OF_A_YEAR { return said(Unit::Share).map_or_else(by_size, |n| number("news.earned.of_deaths", n, Unit::Share)); }
    match h.what {
        // How many it killed is told when it is over, by the record and not by the town.
        Hunger | Sickness if h.said.word.0.starts_with("record.died") => said(Unit::Count).map_or_else(by_size, |n| number("news.earned.deaths", n, Unit::Count)),
        // How many it lost, of one that has emptied.
        TownOvertook if h.said.word.0.starts_with("record.once.town_half") || h.said.word.0.starts_with("record.once.town_fourth") || h.said.word.0.starts_with("record.once.seat_") => {
            let mut counts = h.said.args.iter().filter_map(|a| if let Arg::Number(n, Unit::Count) = a { Some(*n) } else { None });
            let (most, now) = (counts.next().unwrap_or(0.0), counts.next().unwrap_or(0.0));
            number("news.earned.fewer", (most - now).max(0.0), Unit::Count)
        }
        TownOvertook if h.said.word.0.starts_with("record.once.town_f") => said(Unit::Count).map_or_else(by_size, |n| number("news.earned.people", n, Unit::Count)),
        Hunger => said(Unit::Count).map_or_else(by_size, |n| number("news.earned.hungry", n, Unit::Count)),
        Settlers => said(Unit::Count).map_or_else(by_size, |n| number("news.earned.settlers", n, Unit::Count)),
        HarvestPoor | HarvestGood if h.said.word.0.starts_with("fields.harvest.") => said(Unit::Share).map_or_else(by_size, |n| number("news.earned.harvest", n, Unit::Share)),
        PriceRan if touched.is_some() => said(Unit::Ratio).or_else(|| beside_the_usual(h)).map_or_else(by_size, |n| number("news.earned.price", n, Unit::Ratio)),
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
