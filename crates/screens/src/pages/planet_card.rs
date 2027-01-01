//! What a place on the planet is like, and what one gets with a region: its land, its
//! climates, what lies in its ground, what is missing, and what that rules out.

use super::State;
use crate::act::Act;
use crate::inks;
use crate::parts::*;
use base::*;
use planet::{Climate, Water};
use ui::{El, LinkKind, TextLook};

pub(crate) fn climate(c: Climate) -> &'static str {
    match c {
        Climate::Ice => "climate.ice",
        Climate::Tundra => "climate.tundra",
        Climate::NorthernForest => "climate.northern_forest",
        Climate::Temperate => "climate.temperate",
        Climate::DrySummer => "climate.dry_summer",
        Climate::Steppe => "climate.steppe",
        Climate::ColdDesert => "climate.cold_desert",
        Climate::HotDesert => "climate.hot_desert",
        Climate::Savanna => "climate.savanna",
        Climate::Monsoon => "climate.monsoon",
        Climate::Rainforest => "climate.rainforest",
    }
}

/// A click tells what a place is like.
pub(crate) fn spot(st: &State, p: &planet::Place) -> El<Act> {
    let n = |v: f64, u: Unit| st.words.number(v, u);
    let names = st.names();
    let where_ = Said::new(if p.at.lat >= 0.0 { "planet.north" } else { "planet.south" }).with(Arg::Number(p.at.lat.abs().round(), Unit::Count)).with(Arg::Number(p.at.lon.abs().round(), Unit::Count)).with(Arg::Phrase(Word::new(if p.at.lon >= 0.0 { "planet.east" } else { "planet.west" })));
    let mut out = vec![small(st.say(&where_))];
    let water = match p.water {
        Water::Sea => Some("planet.water.sea"),
        Water::Lake(_) => Some("planet.water.lake"),
        Water::Ice => Some("planet.water.ice"),
        Water::Dry => None,
    };
    if let Some(w) = water { out.push(body(st.w(w))); }
    out.push(pair(term(st.w("planet.height"), TextLook::Small, tip("planet.height")), small(n(f64::from(p.height_m), Unit::Metres))));
    if water.is_none() || water == Some("planet.water.ice") {
        let c = climate(p.climate);
        out.push(pair(term(st.w("planet.climate"), TextLook::Small, tip("planet.climate")), term(st.w(c), TextLook::Small, tip(c))));
        let (warmest, coldest) = p.warmth.iter().fold((f32::MIN, f32::MAX), |(a, b), c| (a.max(*c), b.min(*c)));
        out.push(pair(small(st.w("planet.warmest")), small(n(f64::from(warmest), Unit::Degrees))));
        out.push(pair(small(st.w("planet.coldest")), small(n(f64::from(coldest), Unit::Degrees))));
        out.push(pair(small(st.w("planet.rain")), small(n(f64::from(p.rain_mm.iter().sum::<f32>()), Unit::Millimetres))));
        // Twelve months of rain, January first, as dark as they are wet.
        let wettest = p.rain_mm.iter().copied().fold(1.0, f32::max);
        out.push(El::Bar { parts: p.rain_mm.iter().map(|r| (1.0 / 12.0, inks::shade(inks::navy(), r / wettest), None)).collect(), high: 8.0 });
    }
    if p.flow > 1.0 { out.push(pair(small(st.w("planet.river")), small(n(f64::from(p.flow), Unit::CubicMetresASecond)))); }
    if let Some(facts) = st.facts() {
        let rock = |r: RockId| facts.rocks.get(r).map_or_else(String::new, |r| names.key("rock", &r.name));
        out.push(pair(small(st.w("planet.rock")), small(rock(p.rock))));
        if let Some(planet) = &st.globe.planet {
            for b in p.beds.iter().filter_map(|b| planet.beds.get(*b)) {
                let key = format!("ore.{}", facts.ores[b.ore].name);
                let about = tip(key.clone())
                    .part("planet.bed.thick", f64::from(b.thick_m), Unit::Metres)
                    .part("planet.bed.rich", f64::from(b.grade[0]), Unit::Share)
                    .part("planet.bed.ordinary", f64::from(b.grade[1]), Unit::Share)
                    .says(Said::new(format!("origin.{}", crate::naming::snake(&format!("{:?}", b.origin)))));
                out.push(pair(term(st.w(&key), TextLook::Small, about), small(st.say(&Said::new("planet.bed.deep").with(Arg::Number(f64::from(b.top_m), Unit::Metres))))));
            }
        }
        // The column of rock, from the surface down.
        if !p.layers.is_empty() {
            let rows = p.layers.iter().take(12).map(|l| pair(small(rock(l.rock)), faint(st.say(&Said::new("planet.layer.to").with(Arg::Number(f64::from(l.to_m), Unit::Metres)))))).collect();
            out.push(fold("planet.column", small(st.w("planet.column")), false, column(2.0, rows)));
        }
    }
    column(4.0, out)
}

/// The card of the region, and Start.
pub(crate) fn region(st: &State) -> El<Act> {
    let g = &st.globe;
    if g.planet.is_none() || g.making.is_some() { return small(st.w("region.first_a_planet")); }
    let tools = |more: Vec<El<Act>>| {
        let mut all = vec![tipped(st.w("region.offer"), Act::OfferRegion, tip("region.offer"))];
        all.extend(more);
        row(6.0, all)
    };
    let Some(r) = &g.region else {
        return column(6.0, vec![term(st.w("region"), TextLook::Heading, tip("region")), super::sizes::names(st), small(st.w(if g.reckoning() { "region.looking" } else { "region.pick" })), tools(Vec::new())]);
    };
    let [wide, tall] = g.region_km().unwrap_or([0.0, 0.0]);
    let sized = |w: f64, t: f64| Act::StretchRegion([r.middle.lat, r.middle.lon, w.max(20.0), t.max(20.0)]);
    let top = vec![
        row(8.0, vec![fill(term(st.w("region"), TextLook::Heading, tip("region"))), small(st.say(&Said::new("region.size").with(Arg::Number(wide, Unit::Kilometres)).with(Arg::Number(tall, Unit::Kilometres))))]),
        super::sizes::names(st),
    ];
    // What one does with it stays in sight while the card is scrolled.
    let foot = |start: El<Act>| {
        let two = vec![tipped(st.w("region.offer"), Act::OfferRegion, tip("region.offer")), button(st.w("region.clear"), Act::ClearRegion)];
        // Large letters need a second line for them.
        if st.settings.text > 1.3 { return column(6.0, vec![row(6.0, two), row(0.0, vec![spring(), start])]); }
        row(6.0, two.into_iter().chain([spring(), start]).collect())
    };
    let mut out = Vec::new();
    let (Some(of), Some(facts)) = (&g.of_region, st.facts()) else {
        let mut all = top;
        all.push(small(st.w("region.looking")));
        all.push(spring());
        all.push(foot(off(st.w("region.start"), tip("region.start").says(Said::new("region.looking")))));
        return column(6.0, all);
    };
    let c = &of.card;
    if let Some(no) = &c.refused { out.push(El::Text { text: st.say(no), look: TextLook::Bad }); }
    let names = st.names();
    // Warnings are large, and no more: the player may go ahead.
    let (large, lacks): (Vec<&Said>, Vec<&Said>) = c.warnings.iter().partition(|w| w.word.0.ends_with("_land"));
    for w in large { out.push(El::Panel { pad: 8.0, kid: Box::new(El::Text { text: st.say(w), look: TextLook::Bad }) }); }

    let n = |v: f64, u: Unit| st.words.number(v, u);
    out.push(super::sizes::of_the_region(st));
    // Among what is scrolled: with large letters in a small window there would be no room left for the card.
    out.push(row(4.0, vec![
        tipped(st.w("region.narrower"), sized(wide / 1.15, tall), tip("region.shape")),
        tipped(st.w("region.wider"), sized(wide * 1.15, tall), tip("region.shape")),
        tipped(st.w("region.shorter"), sized(wide, tall / 1.15), tip("region.shape")),
        tipped(st.w("region.taller"), sized(wide, tall * 1.15), tip("region.shape")),
    ]));
    out.push(pair(term(st.w("region.land"), TextLook::Body, tip("region.land").number(c.land_share, Unit::Share)), body(n(c.area_km2 * c.land_share, Unit::SquareKm))));
    out.push(gauge(c.land_share, inks::part(2), 6.0));
    out.push(pair(term(st.w("region.highest"), TextLook::Body, tip("region.highest").part("region.mean_high", c.mean_m, Unit::Metres)), body(n(c.highest_m, Unit::Metres))));

    out.push(faint(st.w("region.climates")));
    out.push(bar(c.climates.iter().enumerate().map(|(i, (k, s))| (*s, inks::part(i), Some(tip(climate(*k)).number(*s, Unit::Share)))).collect(), 10.0));
    out.push(flowing(8.0, 40, c.climates.iter().take(6).map(|(k, s)| {
        let text = format!("{} {}", st.w(climate(*k)), n(*s, Unit::Share));
        (text.clone(), term(text, TextLook::Small, tip(climate(*k)).number(*s, Unit::Share)))
    }).collect()));

    // The ground: what it holds, the key ones first.
    let ore = |o: OreId| names.key("ore", &facts.ores[o].name);
    let held: Vec<(String, El<Act>)> = c.ores.iter().filter(|o| o.1 > 0.0).map(|(o, s)| {
        let text = ore(*o);
        let look = if facts.ores[*o].key_ground { TextLook::Body } else { TextLook::Small };
        (text.clone(), El::Term { text, look, tip: tip(format!("ore.{}", facts.ores[*o].name)).number(*s, Unit::Share).says(Said::new("region.ore.share")), act: Some(Act::PlanetLayer(crate::globe::LAYERS.len() + o.index())) })
    }).collect();
    out.push(term(st.w("region.holds"), TextLook::Faint, tip("region.holds")));
    out.push(flowing(8.0, 40, held));
    for l in lacks { out.push(El::Text { text: st.say(l), look: TextLook::Bad }); }

    // What can never be made, and why.
    if !of.never.is_empty() {
        let head = spoken(st.say(&Said::new("region.never").with(Arg::Number(of.never.len() as f64, Unit::Count))), TextLook::Bad, tip("region.never"));
        let rows = of.never.iter().map(|(g, why)| pair(small(names.key("good", &facts.goods[*g].name)), faint(st.say(why)))).collect();
        out.push(fold("region.never", head, false, column(3.0, rows)));
    } else {
        out.push(small(st.w("region.never.none")));
    }
    let crops = c.crops.iter().map(|x| { let t = names.key("crop", &facts.crops[*x].name); (t.clone(), small(t)) }).collect();
    out.push(fold("region.crops", term(st.w("region.crops"), TextLook::Small, tip("region.crops")), false, flowing(8.0, 40, crops)));
    let start = if c.refused.is_none() { toggle(st.w("region.start"), true, Act::ToBeginning, Some(tip("region.start"))) } else { off(st.w("region.start"), tip("region.start").says(Said::new("region.start.refused"))) };
    out.push(El::Link { text: st.w("region.about_soils"), kind: LinkKind::Web, act: Act::Web(wikipedia("Köppen climate classification")), tip: None });
    let mut all = top;
    all.push(fill(scroll("planet.region", column(6.0, out))));
    all.push(foot(start));
    column(6.0, all)
}
