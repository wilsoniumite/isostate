//! The region's newspaper: headlines of a few words with a sentence or two under them. The
//! largest slide in at the edge as they happen, without stopping the clock or covering the
//! panel.

use super::{Ctx, place};
use crate::act::Act;
use crate::inks;
use crate::parts::*;
use base::*;
use board::What;
use draw::Rect;
use record::Item;
use std::sync::Arc;
use ui::{El, LinkKind, Place, TextLook};

/// The kinds that a player can pick from (design page 18), by the word under `news.kind.`.
pub(crate) const KINDS: [&str; 8] = ["hunger", "harvests", "markets", "towns", "inventions", "works", "laws", "edits"];

pub(crate) fn kind(what: What) -> &'static str {
    match what {
        What::Hunger | What::Sickness | What::OnTheRoad | What::NoRoof => "hunger",
        What::HarvestPoor | What::HarvestGood | What::Flood | What::Ice | What::WoodKept => "harvests",
        What::PriceRan | What::GoodFirst | What::GoodGone | What::FirmFounded | What::FirmFailed | What::FollyFed | What::BankFailed | What::BankShort | What::BankLost | What::LandSold | What::LandTaken => "markets",
        What::TownFounded | What::TownGone | What::TownOvertook | What::PostFounded | What::PostGone | What::Settlers | What::Graduates | What::HousesBuilt | What::HousesFell | What::PeopleLeft => "towns",
        What::IdeaFirst | What::IdeaSpread | What::IdeaForgotten | What::NewsQuicker => "inventions",
        What::WorksOpened | What::WorksGrew | What::WorksChanged | What::WorksSlack | What::WorksClosed | What::WorksSold | What::WorksReopened | What::WorksIdle | What::TradeGone => "works",
        What::MineSunk | What::MineSpent | What::OreFound | What::HoleDry | What::WayOpened | What::WayBettered | What::WayClosed | What::ProjectStopped | What::CostsMore => "works",
        What::LawChanged | What::TreasuryShort | What::PublicOpened => "laws",
        What::ByHand => "edits",
    }
}

/// How news is heard as it slides in: as good, as bad, or, where one man's gain is another's
/// loss, not at all.
pub(crate) fn rings(what: What) -> Option<&'static str> {
    match what {
        What::HarvestGood | What::GoodFirst | What::TownFounded | What::PostFounded | What::Settlers | What::Graduates | What::HousesBuilt | What::IdeaFirst | What::NewsQuicker => Some("good_news"),
        What::WorksOpened | What::WorksReopened | What::MineSunk | What::OreFound | What::WayOpened | What::WayBettered | What::PublicOpened => Some("good_news"),
        What::Hunger | What::Sickness | What::OnTheRoad | What::NoRoof | What::HarvestPoor | What::Flood | What::GoodGone | What::TownGone | What::PostGone | What::IdeaForgotten => Some("bad_news"),
        What::FirmFailed | What::BankFailed | What::BankShort | What::BankLost | What::LandTaken | What::TreasuryShort | What::WorksClosed | What::MineSpent | What::HoleDry | What::WayClosed | What::CostsMore | What::ProjectStopped | What::PeopleLeft | What::WorksIdle | What::TradeGone => Some("bad_news"),
        What::PriceRan | What::FirmFounded | What::FollyFed | What::TownOvertook | What::HousesFell | What::IdeaSpread | What::WorksGrew | What::WorksChanged | What::WorksSlack | What::WorksSold | What::LawChanged | What::WoodKept | What::LandSold | What::Ice | What::ByHand => None,
    }
}

/// The items of the last years, by the kinds picked on this page.
fn items(c: &Ctx) -> Arc<Vec<Item>> {
    let to = c.day();
    let years = if c.st.put("news.all") == "yes" { 10 } else { 60 };
    let from = to - years * calendar::DAYS_IN_YEAR;
    // The first page ends with the first month, and what happened in that month is told as well.
    let begins = c.record.first().map_or(Day::FIRST, |d| d - d.date().day as i32) - 1;
    c.run.worked.news.get(c.number, years as u64, || c.so_far().news(c.sight, from.max(begins), to))
}

pub(crate) fn page(c: &Ctx) -> El<Act> {
    let everything = c.st.put("news.all") == "yes";
    let only = c.st.put("news.kind").to_string();
    let items = items(c);
    let mut kinds = vec![(c.w("news.kind.all"), Act::Put("news.kind".to_string(), String::new()), only.is_empty())];
    kinds.extend(KINDS.iter().map(|k| (c.w(&format!("news.kind.{k}")), Act::Put("news.kind".to_string(), k.to_string()), only == *k)));
    // The few in each decade that a history would keep, and of the last years also what was large when
    // it happened: a decade that has only begun has no history yet. The rest on request.
    const LATELY: i32 = 5 * calendar::DAYS_IN_YEAR;
    let lately = |i: &Item| i.slides && c.day() - i.day < LATELY;
    let fits = |i: &&Item| (everything || i.great || lately(i)) && (only.is_empty() || kind(i.what) == only) && c.town().is_none_or(|t| c.st.put("news.here") != "yes" || i.to == Some(board::Thing::Town(t)));
    let shown: Vec<&Item> = items.iter().rev().filter(fits).take(150).collect();
    let mut list: Vec<El<Act>> = Vec::new();
    let mut year = None;
    for i in &shown {
        if year != Some(i.day.year()) {
            year = Some(i.day.year());
            list.push(row(8.0, vec![El::Link { text: i.day.year().to_string(), kind: LinkKind::Term, act: Act::ChooseDay(Some(i.day)), tip: Some(tip("card.to_year")) }, fill(El::Bar { parts: vec![(1.0, inks::pale(), None)], high: 1.0 })]));
        }
        list.push(item(c, i));
    }
    if shown.is_empty() { list.push(small(c.w("news.none"))); }
    let here = c.st.put("news.here") == "yes";
    let mut top = vec![
        choices("news.kind", kinds),
        toggle(c.w("news.everything"), everything, Act::Put("news.all".to_string(), if everything { String::new() } else { "yes".to_string() }), Some(tip("news.everything"))),
    ];
    if let Some(t) = c.town() { top.push(toggle(c.thing(board::Thing::Town(t)), here, Act::Put("news.here".to_string(), if here { String::new() } else { "yes".to_string() }), None)); }
    column(8.0, vec![
        heading(c.say(&Said::new("news.paper").with(Arg::Name(c.names.lie(&c.sight.land.names().region))))),
        row(6.0, top),
        fill(scroll("news", column(8.0, list))),
    ])
}

/// A headline, what is under it, and the number that earned it a place.
fn item(c: &Ctx, i: &Item) -> El<Act> {
    let word = format!("news.kind.{}", kind(i.what));
    let act = i.to.map(Act::GoTo).or(i.at.map(Act::GoToSpot));
    let mut kids = vec![El::Term { text: c.say(&i.head), look: TextLook::Body, tip: tip(word).says(i.earned.clone()), act }];
    if let Some(b) = &i.body { kids.push(small(c.say(b))); }
    column(1.0, kids)
}

/// The largest, as they happen: they come in from the edge, stay a while, and fade. A click
/// goes to the place and the year.
pub(crate) fn slides(c: &Ctx, right: f32, top: f32) -> Vec<Place<Act>> {
    const WIDE: f32 = 320.0;
    let k = c.st.settings.text.max(1.0);
    // Each is as high as its lines are many, and the next stands under it. Words break before the
    // edge, so a line holds a little less than it is wide.
    let ruler = &c.st.ruler;
    let lines = |text: &str, look: TextLook| (ruler.wide(text, look) * k / ((WIDE * k.sqrt() - 24.0) * 0.93)).ceil().max(1.0) * ruler.high(look) * k;
    let mut under = top;
    c.run
        .slides
        .iter()
        .enumerate()
        .map(|(n, s)| {
            let age = (c.st.clock - s.since) as f32;
            // Half a second to come, and half a second to go.
            let come = (age / 0.5).clamp(0.0, 1.0);
            let go = ((14.0 - age) / 0.5).clamp(0.0, 1.0);
            let ease = |t: f32| 1.0 - (1.0 - t) * (1.0 - t) * (1.0 - t);
            let off = (1.0 - ease(come).min(ease(go))) * 60.0;
            let i = &s.item;
            let word = format!("news.kind.{}", kind(i.what));
            let when = i.day.date();
            let line = format!("{} · {}", c.w(&word), c.say(&Said::new("date.month").with(Arg::Year(when.year)).with(Arg::Phrase(Word::from(format!("month.{}", super::frame::MONTHS[when.month.0 as usize % 12]))))));
            let act = i.to.map(Act::GoTo).or(i.at.map(Act::GoToSpot)).unwrap_or(Act::Open(crate::Page::News));
            let mark_ink = if matches!(i.what, What::Hunger | What::Sickness | What::NoRoof | What::FirmFailed | What::BankFailed | What::HarvestPoor | What::Flood | What::PeopleLeft | What::WorksIdle | What::TradeGone) { inks::falls() } else { inks::orange() };
            let mut kids = vec![
                row(6.0, vec![wide(4.0, El::Bar { parts: vec![(1.0, mark_ink, None)], high: 12.0 }), fill(faint(line)), mark(c.icon("close"), 12.0, Act::Unslide(n), tip("news.let_go"))]),
                El::Term { text: c.say(&i.head), look: TextLook::Heading, tip: tip(word).says(i.earned.clone()), act: Some(act) },
            ];
            let mut high = 18.0 + 16.0 * k + 4.0 + lines(&c.say(&i.head), TextLook::Heading);
            if let Some(b) = &i.body {
                high += 2.0 + lines(&c.say(b), TextLook::Faint);
                kids.push(faint(c.say(b)));
            }
            let y = under;
            under += high + 6.0;
            place(Rect { x: right - WIDE * k.sqrt() + off, y, w: WIDE * k.sqrt(), h: high }, El::Panel { pad: 9.0, kid: Box::new(column(2.0, kids)) })
        })
        .collect()
}
