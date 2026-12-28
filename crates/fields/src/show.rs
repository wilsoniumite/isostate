//! What others see of the land: a line for each tract on the board, and the card of a
//! tract, a tree or an animal.

use crate::Fields;
use crate::town::TownFarm;
use crate::forest::Keeper;
use crate::given::*;
use crate::grow;
use crate::held::{self, fields_of as fields_of_tract};
use crate::lay::*;
use crate::plot::*;
use crate::soil::{self, SoilRules};
use crate::winter;
use crate::tools::*;
use base::*;
use facts::Strays;
use board::{Block, Board, Card, Fact, Look, Night, Thing, TractLine, Value};
use rayon::prelude::*;

/// Snow, the season and what is growing are new every night. The rest of a line is written
/// afresh once a week, a seventh of the tracts each night.
pub(crate) fn post(f: &Fields, night: &Night, board: &mut Board) {
    board.ditches.clone_from(&f.drawn);
    for (t, (day, lines)) in f.uses.iter().enumerate() {
        if *day == night.day {
            board::put_uses(&mut board.uses, TownId(t as u32), board::Users::Farms, lines);
            let would_have = f.towns.get(t).into_iter().flat_map(|tf| &tf.newer).filter_map(|n| n.would_have).map(|(g, many, pounds)| (g, many as f64, pounds as f64));
            board::put_would_have(&mut board.would_have, TownId(t as u32), board::Users::Farms, would_have);
        }
    }
    held::post(f, night.facts, night.givens, board);
    board.floods.clone_from(&f.floods);
    board.carries.clone_from(&f.carries);
    board.ice = f.river_frost.iter().map(|c| c.map_or(0.0, |c| c.0.min(0.0).abs())).collect();
    board.thirst = crate::rivers::thirst(f, night.givens);
    let lay = &f.lay;
    let ready = lay.place.len().min(f.farms.len());
    let known = board.tracts.len();
    board.tracts.grow_to(ready, TractLine::default());
    // A piece cut from a larger one keeps its hedges: until tonight they were those of the whole.
    for i in known..ready {
        let id = TractId(i as u32);
        let whole = night.land.tracts.get(id).and_then(|t| t.from).and_then(|p| board.tracts.get(p)).map_or(0.0, |l| l.field_ha);
        if let Some(l) = board.tracts.get_mut(id) { l.field_ha = whole; }
    }
    let weekday = night.day.of_week() as usize;
    let rules = SoilRules::of(night.givens);
    let day = cost::usual_day(night.givens, board);
    board.tracts.rows_mut().par_iter_mut().enumerate().take(ready).for_each(|(i, line)| {
        if f.farms[i].gone {
            if line.market.is_some() || !line.crops.is_empty() || line.timber_m3 > 0.0 { *line = TractLine::default(); }
            return;
        }
        let slots = &f.slots[i];
        line.snow = f.lives[i].snow;
        line.season = slots[..FIELDS_KEPT].iter().chain(&slots[TREES..=TREES]).filter(|s| !s.is_free()).max_by(|a, b| a.ha.total_cmp(&b.ha).then(b.crop.cmp(&a.crop))).map_or(0.0, Slot::season);
        // Where it sells is told on the same night, and with it who works there: people go
        // along with their land.
        let sells = (f.town_of[i] != NOWHERE).then_some(TownId(f.town_of[i]));
        if i % 7 == weekday || line.market != sells { write(f, lay, (night, day), &rules, i, line); }
    });
}

/// `day` is the hours of a mean day of work.
fn write(f: &Fields, lay: &Lay, (night, day): (&Night, f64), rules: &SoilRules, i: usize, line: &mut TractLine) {
    let given = night.givens;
    let (farm, g, soil, live, p) = (&f.farms[i], &f.ground[i], &f.soils[i], &f.lives[i], &lay.place[i]);
    let town = f.town_of[i];
    line.market = (town != NOWHERE).then_some(TownId(town));
    line.reach = farm.road.tonne;
    line.crops.clear();
    line.crops.extend(f.slots[i].iter().filter(|s| !s.is_free() && s.ha > 0.01).map(|s| (lay.crops[s.crop as usize].id, s.ha)));
    line.herds.clear();
    // Pigs and hens stay in the yard when the herd walks.
    let here = |h: &Beasts| if lay.herds[h.kind as usize].shed { h.heads } else { h.heads * (1.0 - live.away) };
    line.herds.extend(live.herds.iter().filter(|h| h.kind != NONE && h.heads > 0.01).map(|h| (lay.herds[h.kind as usize].id, here(h))));
    // And whoever has walked here because nothing grows where they come from: of each kind that grazes
    // round the town as large a part as it is of the whole. So a cow that is away is counted once, and
    // as a cow.
    if let Some(t) = f.towns.get(town as usize).filter(|t| t.alive && live.guests > 0.01) {
        let grazes = |h: usize| if lay.herds[h].shed { 0.0 } else { t.heads[h] + t.small.heads[h] };
        let eat: f32 = lay.herds.iter().enumerate().map(|(h, k)| grazes(h) * k.eats_with(t.rears[h]) * k.grass).sum();
        for (h, k) in lay.herds.iter().enumerate().filter(|h| grazes(h.0) > 0.0) {
            let heads = live.guests * DAYS as f32 * grazes(h) / eat.max(1e-3);
            match line.herds.iter_mut().find(|l| l.0 == k.id) {
                Some(l) => l.1 += heads,
                None => line.herds.push((k.id, heads)),
            }
        }
    }
    line.harvest = harvest(f, lay, night.day, i) as f32;
    line.soil = goodness(rules, p, soil) as f32;
    line.timber_m3 = timber(f, lay, i) as f32;
    line.wild = live.wild;
    line.fish = live.fish;
    line.rent = farm.rent;
    line.rent_parts = farm.parts;
    line.own = if farmed(g) > 0.05 { farm.own } else { 0.0 };
    // Hands at work here if they were spread over the year.
    let year: f32 = f.slots[i].iter().filter(|s| !s.is_free()).map(|s| lay.crops[s.crop as usize].hours.iter().sum::<f32>() * s.ha).sum::<f32>()
        + live.herds.iter().filter(|h| h.kind != NONE).map(|h| h.heads * lay.herds[h.kind as usize].hours).sum::<f32>();
    let tf = f.towns.get(town as usize);
    let by_machine = tf.map_or(0.0, |t| machines_do(lay, t, p.level));
    line.hands = year * (1.0 - by_machine * 0.8) / (day * cost::WORK_DAYS) as f32;
    line.machines = by_machine;
    line.carts = tf.filter(|t| t.farmed_ha > 0.05).map_or(0.0, |t| t.carted * DAYS as f32 * farmed(g) / t.farmed_ha);
    let wants = if farmed(g) > 0.05 { one_field(lay, given.get(&FIELD_DAYS) * day, &f.slots[i], tf, p) as f32 } else { 0.0 };
    // Hedges are older than the machines that work between them.
    line.field_ha = if line.field_ha <= 0.0 || wants <= 0.0 { wants } else { line.field_ha + (wants - line.field_ha) * (7.0 / DAYS as f64 / given.get(&FIELD_YEARS).max(1.0)) as f32 };
}

/// How large one field is, in hectares, where there are so many hours in a season: as much as keeps one team busy at the plough for some
/// weeks. With a spade that is a garden, with two oxen a few acres and with a tractor a
/// good part of a tract. A hillside where no team can go is worked by hand and stays small.
fn one_field(lay: &Lay, season: f64, slots: &[Slot; SLOTS], tf: Option<&crate::town::TownFarm>, p: &Place) -> f64 {
    let hours = |c: &CropLay| c.hours[PLOUGHING] as f64;
    let (mut sum, mut ha) = (0.0, 0.0);
    for s in slots[..FIELDS_KEPT].iter().filter(|s| !s.is_free() && s.ha > 0.01) {
        sum += hours(&lay.crops[s.crop as usize]) * s.ha as f64;
        ha += s.ha as f64;
    }
    // Under grass the fields are what they were under the plough of the same farm.
    if sum <= 0.0 { for c in lay.crops.iter().filter(|c| c.cover == PLOUGH) { (sum, ha) = (sum + hours(c), ha + 1.0); } }
    if sum <= 0.0 { return 0.0; }
    let by_hand = sum / ha;
    let tool = tf.map_or(Tool::default(), |t| t.tools[PLOUGHING]);
    // Hours in which team and driver together get over a hectare.
    let hectare = match lay.helpers.get(tool.helper as usize) {
        Some(h) => {
            let share = (h.share * p.level) as f64;
            by_hand * (share / tool.does.max(1.0) as f64 + (1.0 - share) / h.mind.max(1.0) as f64)
        }
        None => by_hand,
    };
    season / hectare.max(0.1)
}

/// Share of field work on the plain that teams and machines take, weighed by how much of a
/// corn year each kind is.
fn machines_do(lay: &Lay, tf: &TownFarm, level: f32) -> f32 {
    let weights = [(PLOUGHING, 0.5), (SOWING, 0.08), (WEEDING, 0.08), (REAPING, 0.2), (THRESHING, 0.14)];
    weights.iter().flat_map(|(job, w)| tf.using(*job).map(move |(tool, part)| (tool, part * w))).map(|(tool, w)| lay.helpers.get(tool.helper as usize).map_or(0.0, |h| h.share * w)).sum::<f32>() * level
}

/// This year's harvest beside a usual one, as far as the weather has decided it, over all
/// that stands on a tract. It can be seen before it is reaped.
fn harvest(f: &Fields, lay: &Lay, day: Day, i: usize) -> f64 {
    let (mut sum, mut ha) = (0.0, 0.0);
    let works = f.farms[i].works(tilled(&f.ground[i]));
    for s in f.slots[i][..FIELDS_KEPT].iter().filter(|s| !s.is_free() && s.days > 20) {
        let sky = if s.stage == Stage::Growing { grow::served(lay, day, i, works[1], s).map_or(1.0, |x| x.sky) } else { s.sky as f64 };
        sum += s.ha as f64 * sky;
        ha += s.ha as f64;
    }
    if ha > 0.0 { sum / ha } else { 1.0 }
}

/// One figure for a soil: what it holds beside ground that is as full as it gets, and how
/// good the ground is by nature.
fn goodness(rules: &SoilRules, p: &Place, s: &Soil) -> f64 {
    let full = (rules.back[0] / rules.lost[0].max(1e-6) * 1.1).max(1e-6);
    ((s.food[0] as f64 / full).min(1.0) * 0.6 + p.good as f64 * 0.4).clamp(0.0, 1.0) * (0.7 + 0.3 * s.sweet as f64)
}

fn timber(f: &Fields, lay: &Lay, i: usize) -> f64 {
    let w = &f.woods[i];
    let of = |kind: u16, ages: &[f32; AGES]| lay.kinds.get(kind as usize).copied().flatten().map_or(0.0, |(m3, _)| ages.iter().zip(GROWN).map(|(a, g)| (a * g * m3) as f64).sum::<f64>());
    of(w.kind, &w.ages) + of(w.plant, &w.rows)
}

// ---------------------------------------------------------------- cards

pub(crate) fn card(f: &Fields, look: &Look, thing: Thing) -> Option<Card> {
    let blocks = match thing {
        Thing::Tract(t) => tract(f, f.lie(look), look, t.index())?,
        Thing::Town(t) => town(f, look, t)?,
        Thing::Plant(p) => plant(f, look, p)?,
        Thing::Animal(a) => animal(f, f.lie(look), look, a)?,
        _ => return None,
    };
    Some(Card { of: thing, blocks })
}

fn number(term: &'static str, value: f64, unit: Unit) -> Block { with_parts(term, value, unit, Vec::new()) }
fn with_parts(term: &'static str, value: f64, unit: Unit, parts: Vec<(Word, f64)>) -> Block {
    Block::Fact(Fact { term: term.into(), value: Value::Number(value, unit), parts, measure: None })
}
pub(crate) fn named(kind: &str, name: &str) -> Said { Said::new(format!("{kind}.{name}")) }

/// Who holds the fields of a town: its families, on ground of their own or let to them, and the
/// farm that hires.
fn town(f: &Fields, look: &Look, id: TownId) -> Option<Vec<Block>> {
    let tf = f.towns.get(id.index()).filter(|t| t.alive && t.farmed_ha > 0.05)?;
    let s = &tf.small;
    let common: f64 = (0..f.farms.len()).filter(|i| f.town_of[*i] == id.0).map(|i| f.ground[i][COMMON] as f64).sum();
    let owned = s.owned().min(s.ha) as f64;
    let parts = [("fields.holds.own", owned), ("fields.holds.let", s.ha as f64 - owned), ("fields.holds.great", tf.farmed_ha as f64 - s.ha as f64 - common), ("fields.holds.common", common)];
    let holders = s.held.iter().filter(|h| h.ha > 0.0).count();
    let mut out = vec![
        Block::Heading("fields.holds".into()),
        Block::Shares { term: "fields.holds.ground".into(), parts: parts.into_iter().filter(|p| p.1 > 0.5).map(|(w, ha)| (Said::new(w), ha)).collect() },
    ];
    if holders > 0 {
        let brings: f64 = s.held.iter().map(|h| h.brings as f64).sum();
        let clears: f64 = s.held.iter().map(|h| h.clears as f64).sum::<f64>() + (tf.breaks[1] + tf.breaks[2]) as f64;
        out.push(number("fields.holds.brings", brings, Unit::PoundsAYear));
        if clears > 100.0 { out.push(number("fields.holds.clears", clears, Unit::Hours)); }
    }
    out.extend(barns(f.lie(look), look, id, tf));
    Some(out)
}

/// The corn that lies in a town and what it is worth to keep it, the kinds of which most lies there first.
fn barns(lay: &Lay, look: &Look, id: TownId, tf: &TownFarm) -> Option<Block> {
    // What people live on, and not what only a beast would eat.
    let bread = |k: usize| lay.crops.iter().zip(&lay.feeds).any(|(c, feeds)| *feeds > 0.0 && c.gives[0].0 as usize == k);
    let mut there: Vec<(f64, usize)> = lay.corn.iter().map(|(k, _)| *k as usize).filter(|k| bread(*k)).filter_map(|k| {
        let line = look.board.wares.row(id).get(look.facts.ware(facts::Ware::Good(lay.goods[k])).index())?;
        let lies = tf.lies.get(k).filter(|l| l.every > 0.0 && l.weeks >= 1.0 && l.weeks.is_finite())?;
        Some((lies.weeks * line.used.to_f64() * tf.keeps[k] as f64, k)).filter(|x| x.0 > 0.0)
    }).collect();
    there.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    let to: Vec<(Thing, Option<Said>)> = there.into_iter().take(4).map(|(_, k)| {
        let word = if tf.lies[k].over() > 0.1 { "fields.barns.over" } else { "fields.barns.lasts" };
        (Thing::Good(lay.goods[k]), Some(Said::new(word).with(Arg::Number(tf.lies[k].weeks.round(), Unit::Weeks)).with(Arg::Price(Price::from_f64(tf.keeps[k] as f64)))))
    }).collect();
    (!to.is_empty()).then(|| Block::Links { term: "fields.barns".into(), to })
}

fn tract(f: &Fields, lay: &Lay, look: &Look, i: usize) -> Option<Vec<Block>> {
    let rules = SoilRules::of(look.givens);
    if i >= f.farms.len() || i >= lay.place.len() || f.farms[i].gone { return None; }
    let (farm, g, p) = (&f.farms[i], &f.ground[i], &lay.place[i]);
    let all = look.facts;
    let mut out = Vec::new();
    if p.water {
        out.push(number("fields.fish", f.lives[i].fish as f64, Unit::Tonnes));
        out.push(number("fields.fish_most", p.fish as f64, Unit::Tonnes));
        return Some(out);
    }

    out.push(Block::Heading("fields.use".into()));
    let covers = ["fields.plough", "fields.meadow", "fields.pasture", "fields.orchard", "fields.planted", "fields.wood", "fields.common", "fields.idle", "fields.wild"];
    let shares = covers.iter().zip(g).filter(|(_, ha)| **ha > 0.05).map(|(w, ha)| (Said::new(*w), *ha as f64)).collect();
    out.push(Block::Shares { term: "fields.ground".into(), parts: shares });
    let crops: Vec<(Said, f64)> = f.slots[i].iter().filter(|s| !s.is_free() && s.ha > 0.01).map(|s| (named("crop", &all.crops[lay.crops[s.crop as usize].id].name), s.ha as f64)).collect();
    let fallow = (g[PLOUGH] - f.slots[i][..FIELDS_KEPT].iter().filter(|s| !s.is_free()).map(|s| s.ha).sum::<f32>()).max(0.0) as f64;
    if !crops.is_empty() {
        let mut crops = crops;
        if fallow > 0.05 { crops.push((Said::new("fields.fallow"), fallow)); }
        out.push(Block::Shares { term: "fields.crops".into(), parts: crops });
        out.push(number("fields.harvest", harvest(f, lay, look.day, i), Unit::Ratio));
        // What the season has done to the largest field of it, if it has done harm.
        let most = f.slots[i][..FIELDS_KEPT].iter().filter(|s| matches!(s.stage, Stage::Growing | Stage::Ripe) && s.days > 20).max_by(|a, b| a.ha.total_cmp(&b.ha).then(b.crop.cmp(&a.crop)));
        let worst = most.and_then(|s| Some((s, grow::served(lay, look.day, i, farm.works(tilled(g))[1], s)?.worst?)));
        if let Some((s, (side, left))) = worst {
            let said = Said::new(match side { Strays::Dry => "fields.harmed.dry", Strays::Wet => "fields.harmed.wet", Strays::Cold => "fields.harmed.cold", Strays::Warm => "fields.harmed.hot" }).with(Arg::Phrase(named("crop", &all.crops[lay.crops[s.crop as usize].id].name).word)).with(Arg::Number(1.0 - left, Unit::Share));
            out.push(Block::Fact(Fact { term: "fields.harmed".into(), value: Value::Said(said), parts: Vec::new(), measure: None }));
        }
    }
    let herds: Vec<Block> = f.lives[i].herds.iter().filter(|h| h.kind != NONE && h.heads >= 0.5).map(|h| Block::Fact(Fact { term: format!("herd.{}", all.herds[lay.herds[h.kind as usize].id].name).into(), value: Value::Number(h.heads.round() as f64, Unit::Count), parts: Vec::new(), measure: None })).collect();
    if !herds.is_empty() {
        out.push(Block::Heading("fields.herds".into()));
        out.extend(herds);
    }
    if let Some(tf) = f.towns.get(f.town_of[i] as usize).filter(|_| f.lives[i].herds.iter().any(|h| h.kind != NONE && !lay.herds[h.kind as usize].shed)) {
        // Why there are not more of them: what they want from the barn in a winter, and what is
        // mown and led in here.
        let wants = winter::wants(look, p, tf, winter::grazing(g, f.lives[i].turf, 1.0));
        if wants > 0.5 {
            let has = winter::brings(look, &rules, lay, tf, i, farm.works(tilled(g)), &f.soils[i], g, winter::sown(farm), Some(f.slots[i][HAY].crop).filter(|c| *c != NONE));
            out.push(number("fields.winter_wants", wants, Unit::Tonnes));
            out.push(number("fields.winter_has", has, Unit::Tonnes));
        }
        if f.lives[i].away > 0.05 { out.push(number("fields.away", f.lives[i].away as f64, Unit::Share)); }
        // What becomes of the young of the largest herd, and why.
        let most = f.lives[i].herds.iter().filter(|h| h.kind != NONE && !lay.herds[h.kind as usize].shed && h.heads >= 0.5).max_by(|a, b| (a.heads * lay.herds[a.kind as usize].weight).total_cmp(&(b.heads * lay.herds[b.kind as usize].weight)).then(b.kind.cmp(&a.kind)));
        if let Some((h, b)) = most.and_then(|h| Some((&lay.herds[h.kind as usize], tf.breed.get(h.kind as usize)?))).filter(|x| x.1.worth > 0.0) {
            let word = if b.sells > 0.7 { "fields.breeds.sells" } else if b.sells < 0.3 { "fields.breeds.keeps" } else { "fields.breeds.some" };
            let said = Said::new(word).with(Arg::Good(lay.goods[h.good as usize])).with(Arg::Price(Price::from_f64(tf.price(h.good)))).with(Arg::Price(Price::from_f64(b.worth as f64)));
            let parts = vec![(Word::new("fields.breeds.part"), b.sells as f64)];
            out.push(Block::Fact(Fact { term: "fields.breeds".into(), value: Value::Said(said), parts, measure: None }));
            out.push(number("fields.breeds.costs", b.costs as f64, Unit::Pounds));
        }
        // What the two best paid beasts would leave here.
        if !f.lay.place.is_empty() {
            let mut each: Vec<(usize, crate::choose::Beast)> = crate::choose::beasts(f, look, i).into_iter().filter(|(h, _)| !lay.herds[*h].shed).collect();
            let a_tonne = |b: &crate::choose::Beast| (b.all.gross - b.all.cost) / b.eats.max(1e-6);
            each.sort_by(|a, b| a_tonne(&b.1).total_cmp(&a_tonne(&a.1)).then(a.0.cmp(&b.0)));
            let name = |h: usize| named("herd", &all.herds[lay.herds[h].id].name);
            let sum = |b: &crate::choose::Beast| [b.all.gross, -b.all.work, -b.hay - b.corn, -b.waits, b.all.gross - b.all.cost].to_vec();
            if let Some((h, b)) = each.first() {
                out.push(Block::Fact(Fact { term: "fields.best_beast".into(), value: Value::Said(name(*h)), parts: Vec::new(), measure: None }));
                let lines = ["fields.beast.brings", "fields.beast.work", "fields.beast.feed", "fields.beast.waits", "fields.beast.leaves"].iter().zip(sum(b)).map(|(w, n)| (Word::new(*w), n)).collect();
                out.push(Block::Sum { term: "fields.beast".into(), lines, beside: None, unit: Unit::Pounds });
            }
            if let Some((h, b)) = each.get(1) {
                let said = Said::new("fields.next_beast.leaving").with(Arg::Phrase(name(*h).word)).with(Arg::Number(b.all.gross - b.all.cost, Unit::Pounds));
                out.push(Block::Fact(Fact { term: "fields.next_beast".into(), value: Value::Said(said), parts: Vec::new(), measure: None }));
            }
        }
    }

    if fields_of_tract(g) > 0.05 {
        let own = farm.own as f64 * fields_of_tract(g) as f64;
        out.push(Block::Shares { term: "fields.holds.ground".into(), parts: [("fields.holds.families", own), ("fields.holds.great", fields_of_tract(g) as f64 - own)].into_iter().filter(|p| p.1 > 0.05).map(|(w, ha)| (Said::new(w), ha)).collect() });
    }
    if f.town_of[i] != NOWHERE {
        out.push(Block::Fact(Fact { term: "fields.market".into(), value: Value::Thing(Thing::Town(TownId(f.town_of[i]))), parts: Vec::new(), measure: None }));
        out.push(number("fields.reach", farm.road.tonne as f64, Unit::PoundsEach));
    }
    if farmed(g) > 0.05 {
        let words = ["fields.sales", "fields.work", "fields.carriage", "fields.else"];
        let mut lines: Vec<(Word, f64)> = words.iter().zip(farm.parts).map(|(w, n)| (Word::new(*w), n as f64)).collect();
        lines.push(("fields.rent".into(), farm.rent as f64));
        out.push(Block::Sum { term: "fields.rent".into(), lines, beside: None, unit: Unit::PoundsAHectare });
        // What it would be sold for: as much more or less than the ground round here as it is let for.
        if let Some(tf) = f.towns.get(f.town_of[i] as usize).filter(|t| t.land_years > 0.0) {
            out.push(number("fields.land_leaves", tf.land_ha(farm.rent) / tf.land_years as f64, Unit::PoundsAHectare));
            out.push(number("fields.land_price", tf.land_ha(farm.rent), Unit::PoundsAHectare));
            out.push(number("fields.land_years", tf.land_years as f64, Unit::Years));
        }
        if let Some((town, rent)) = farm.beside { out.push(Block::Fact(Fact { term: "fields.beside".into(), value: Value::Said(Said::new("fields.beside.at").with(Arg::Town(town)).with(Arg::Number(rent as f64, Unit::PerHectare))), parts: Vec::new(), measure: None })); }
    }

    out.push(Block::Heading("fields.soil".into()));
    let s = &f.soils[i];
    out.push(with_parts("fields.goodness", goodness(&rules, p, s), Unit::Share, vec![("fields.nitrogen".into(), s.food[0] as f64), ("fields.phosphorus".into(), s.food[1] as f64), ("fields.potassium".into(), s.food[2] as f64)]));
    out.push(number("fields.mould", (s.mould * tilled(g)) as f64 / 1000.0, Unit::Tonnes));
    if g[PLOUGH] > 0.05 { out.push(number("fields.foul", s.foul as f64, Unit::Share)); }
    out.push(number("fields.sweet", s.sweet as f64, Unit::Share));
    for (term, ha) in [("fields.drained", farm.drained), ("fields.pumped", farm.pumped), ("fields.watered", farm.watered), ("fields.stepped", farm.stepped)] {
        if ha > 0.0 { out.push(number(term, ha as f64, Unit::Hectares)); }
    }

    let w = &f.woods[i];
    let whole: f32 = w.ages.iter().sum::<f32>() + w.rows.iter().sum::<f32>();
    if whole > 0.05 {
        out.push(Block::Heading("fields.trees".into()));
        out.push(number("fields.timber", timber(f, lay, i), Unit::CubicMetres));
        let ages = ["fields.age.new", "fields.age.young", "fields.age.middle", "fields.age.grown", "fields.age.old"];
        out.push(Block::Shares { term: "fields.ages".into(), parts: ages.iter().enumerate().map(|(a, word)| (Said::new(*word), (w.ages[a] + w.rows[a]) as f64)).collect() });
        if g[WOOD] + g[PLANTED] > 0.05 {
            out.push(Block::Fact(Fact { term: "fields.keeper".into(), value: Value::Said(Said::new(w.keeper.word())), parts: Vec::new(), measure: None }));
            // The age at which he fells, of what covers most of it.
            let planted = w.rows.iter().sum::<f32>() > w.ages.iter().sum::<f32>();
            let kind = if planted { w.plant } else { w.kind };
            if let (Some(Some((_, years))), from @ 1..) = (lay.kinds.get(kind as usize), w.fells[planted as usize]) { out.push(number("fields.felled_at", (from as f32 * years / (RIPE + 1) as f32) as f64, Unit::Years)); }
        }
        let kinds = [w.kind, w.plant].into_iter().filter(|k| *k != NONE).map(|k| (Thing::Plant(PlantId(k as u32)), None)).collect();
        out.push(Block::Links { term: "fields.kinds".into(), to: kinds });
    }
    out.push(with_parts("fields.wild_animals", f.lives[i].wild as f64, Unit::Share, Vec::new()));
    let live: Vec<(Thing, Option<Said>)> = all.animals.iter().filter(|(_, a)| lives_here(f, lay, look, a, i)).take(12).map(|(id, _)| (Thing::Animal(id), None)).collect();
    if !live.is_empty() { out.push(Block::Links { term: "fields.animals".into(), to: live }); }
    out.push(Block::Story);
    Some(out)
}

/// Does a kind of animal live on a tract today? Its climate must suit, there must be ground
/// of the kind it lives on, and what is left wild must be room enough. Those that need most
/// room or bear people least are gone first, and no rule names them.
fn lives_here(f: &Fields, lay: &Lay, look: &Look, a: &facts::Animal, i: usize) -> bool {
    let p = &lay.place[i];
    let Some(t) = look.land.tracts.get(TractId(i as u32)) else { return false };
    if !a.home.is_empty() && !a.home.contains(&t.old_land) { return false; }
    if climate_fit(&a.limits, p, p.rain_year as f64, p.dry_months as f64) < 0.15 { return false; }
    let g = &f.ground[i];
    let trees: f32 = f.woods[i].ages.iter().sum::<f32>() + f.woods[i].rows.iter().sum::<f32>();
    let area = f.farms[i].area_ha.max(0.1);
    let ground = a.lives.iter().any(|l| match l.as_str() {
        "woods" => trees / area > 0.05,
        "open" => trees / area < 0.9 && !p.water,
        "water" => p.water || p.river.is_some(),
        "shore" => t.by_sea || p.water,
        "marsh" => p.wet > 0.7,
        _ => false,
    });
    if !ground { return false; }
    // A herd that ranges over two hundred square kilometres needs that much wild country
    // round it; one that bears people makes do among fields.
    let wild = f.lives[i].wild as f64 + (1.0 - f.lives[i].wild as f64) * a.bears_people;
    let used = (farmed(g) / area) as f64 * (1.0 - a.bears_people);
    let room = maths::ln(1.0 + a.room_km2) / maths::ln(1.0 + 1000.0);
    wild * (1.0 - used) > 0.1 + 0.8 * room * (1.0 - a.bears_people)
}

fn plant(f: &Fields, look: &Look, id: PlantId) -> Option<Vec<Block>> {
    let kind = look.facts.plants.get(id)?;
    let k = id.index() as u16;
    let ha: f64 = f.woods.iter().map(|w| (if w.kind == k { w.ages.iter().sum::<f32>() } else { 0.0 } + if w.plant == k { w.rows.iter().sum::<f32>() } else { 0.0 }) as f64).sum();
    let mut out = vec![number("fields.tall", kind.tall_m, Unit::Metres), number("fields.grown_years", kind.grown_years, Unit::Years)];
    if kind.timber_m3_ha > 0.0 {
        out.push(number("fields.timber_ha", kind.timber_m3_ha, Unit::CubicMetres));
        out.push(number("fields.stands_on", ha / 100.0, Unit::SquareKm));
    }
    Some(out)
}

fn animal(f: &Fields, lay: &Lay, look: &Look, id: AnimalId) -> Option<Vec<Block>> {
    let kind = look.facts.animals.get(id)?;
    let km2: f64 = (0..f.farms.len().min(lay.place.len()))
        .into_par_iter()
        .filter(|i| !f.farms[*i].gone && lives_here(f, lay, look, kind, *i))
        .map(|i| f.farms[i].area_ha as f64 / 100.0)
        .collect::<Vec<f64>>()
        .into_iter()
        .sum();
    let families = km2 / kind.room_km2.max(0.01);
    Some(vec![
        number("fields.lives_on", km2, Unit::SquareKm),
        number("fields.room", kind.room_km2, Unit::SquareKm),
        number("fields.about", (families * kind.together as f64).round(), Unit::Count),
    ])
}

/// What an hour and a hectare are in the fields of a town, for `iso-run worth --sheet`: every figure is a sum over the town, and whatever is a
/// share is multiplied by its hectares, so that towns can be added up.
fn hectare(f: &Fields, look: &Look, town: TownId, tf: &crate::town::TownFarm, lay: &Lay) -> Vec<(String, f64)> {
    let mut sum: std::collections::BTreeMap<String, f64> = std::collections::BTreeMap::new();
    let mut put = |name: String, x: f64| *sum.entry(name).or_default() += x;
    let rules = SoilRules::of(look.givens);
    for i in (0..f.town_of.len()).filter(|i| f.town_of[*i] == town.0 && *i < lay.place.len() && !f.farms[*i].gone) {
        let (g, s, farm, p) = (&f.ground[i], &f.soils[i], &f.farms[i], &lay.place[i]);
        for (u, name) in ["plough", "meadow", "pasture", "orchard", "planted", "wood", "common", "idle", "wild"].iter().enumerate() { put(format!("ground.{name}"), g[u] as f64); }
        put("own.fields".into(), (farm.own * fields_of_tract(g)) as f64);
        put("own.plough".into(), (farm.own * g[PLOUGH]) as f64);
        put("fields".into(), fields_of_tract(g) as f64);
        let ha = tilled(g) as f64;
        if ha <= 0.0 { continue; }
        put("tilled".into(), ha);
        for (name, x) in [("nitrogen", s.food[0]), ("phosphorus", s.food[1]), ("potassium", s.food[2]), ("mould", s.mould), ("sweet", s.sweet), ("good", p.good), ("level", p.level)] { put(format!("soil.{name}"), x as f64 * ha); }
        put("soil.foul".into(), (s.foul * g[PLOUGH]) as f64);
        put("soil.stirred".into(), (s.stirred * g[PLOUGH]) as f64);
        for (n, id) in lay.new.iter().enumerate() {
            let name = &look.facts.ideas[*id].name;
            if look.board.knows(town, *id) { put(format!("known.{name}"), ha); }
            if farm.took & (1 << n) != 0 { put(format!("took.{name}"), ha); }
            else if farm.dear & (1 << n) != 0 { put(format!("dear.{name}"), ha); }
        }
        let works = farm.works(tilled(g));
        for s in f.slots[i].iter().filter(|s| !s.is_free() && s.ha > 0.01) {
            let (c, soil) = (s.crop as usize, &f.soils[i]);
            let crop = &lay.crops[c];
            let name = &look.facts.crops[crop.id].name;
            let ideas = tf.yields[c] as f64;
            let b = soil::bears(&rules, lay, i, works, soil, c, ideas);
            let fit = soil::ground_fit(&rules, p, &crop.limits, lay.crop_at(i, c).0, works);
            let sour = 1.0 - soil.sweet as f64;
            let (body, sour) = (0.7 + 0.5 * p.good as f64, 1.0 - rules.sour * sour * sour);
            let foul = if crop.cover == PLOUGH && !crop.rests { 1.0 - rules.weeds * soil.foul as f64 } else { 1.0 };
            let best = crop.yields as f64 * rules.fed;
            let fed = b.tonnes / (best * fit * body * sour * foul * ideas).max(1e-9);
            let ha = s.ha as f64;
            for (what, x) in [("ha", 1.0), ("own", farm.own as f64), ("best", best), ("fit", fit), ("body", body), ("sour", sour), ("foul", foul), ("fed", fed), ("ideas", ideas), ("tonnes", b.tonnes)] { put(format!("bears.{name}.{what}"), x * ha); }
        }
        // What the farmer would do if he sat down over it tonight.
        if !f.lay.place.is_empty() && let Some(v) = crate::choose::think(f, look, i) {
            put("would.own".into(), (v.would * fields_of_tract(g)) as f64);
            put("rent".into(), v.rent as f64 * fields_of_tract(g) as f64);
            for (n, x) in ["sales", "work", "road", "else"].iter().zip(v.parts) { put(format!("sum.{n}"), x as f64 * fields_of_tract(g) as f64); }
        }
    }
    let a = &tf.account;
    for (job, name) in JOB_NAMES.iter().enumerate() {
        for (side, who) in ["great", "small"].iter().enumerate() {
            for (what, x) in ["asked", "teams", "hands", "undone"].iter().zip(a.work[job][side]) { if x != 0.0 { put(format!("work.{name}.{who}.{what}"), x); } }
        }
        for (tool, part) in tf.using(job) {
            let name_of = lay.helpers.get(tool.helper as usize).map_or("hands", |h| look.facts.helpers[h.helper].name.as_str());
            put(format!("tool.{name}.{name_of}"), part as f64 * tf.yearly[job] as f64);
        }
    }
    for (m, row) in a.months.iter().enumerate() { for (who, [gave, vain]) in ["great", "small"].iter().zip(*row) { put(format!("month.{m:02}.{who}.hands"), gave); put(format!("month.{m:02}.{who}.in_vain"), vain); } }
    for (who, [had, new]) in ["great", "small"].iter().zip(a.gave) { put(format!("work.had.{who}"), had); put(format!("work.broke.{who}"), new); }
    for (list, what) in [(&a.sown, "sown"), (&a.cut, "cut")] {
        for (c, row) in list.iter().enumerate() { for (who, x) in ["great", "small"].iter().zip(row) { if *x != 0.0 { put(format!("{what}.{}.{who}", look.facts.crops[lay.crops[c].id].name), *x); } } }
    }
    // Pounds an hour by hand and with what they do it with, times the hours of a year: what of the cost teams take off.
    put("wage".into(), tf.wage as f64 * tf.farmed_ha as f64);
    put("small.hour".into(), tf.small.hour as f64 * tf.farmed_ha as f64);
    put("farmed".into(), tf.farmed_ha as f64);
    sum.into_iter().map(|(n, x)| (format!("hectare.{n}"), x)).collect()
}

/// The figures behind what the farms of a town do, for `iso-run follow`.
pub(crate) fn thinks(f: &Fields, look: &Look, who: Party) -> Vec<(String, f64)> {
    let Party::Farms(town) = who else { return Vec::new() };
    let Some(tf) = f.towns.get(town.index()) else { return Vec::new() };
    let lay = f.lie(look);
    let mut out: Vec<(String, f64)> = [
        ("wage", tf.wage),
        ("harvest_wage", tf.harvest_wage),
        ("hands", tf.hands),
        ("idle", tf.idle),
        ("farmed_ha", tf.farmed_ha),
        ("let_ha", crate::owners::is_let(tf) as f32 / 10_000.0),
        ("on_the_road", (0..lay.goods.len()).filter(|k| look.facts.goods[lay.goods[*k]].travels == facts::Travels::OnFoot).map(|k| tf.gate[k]).sum()),
        ("road", tf.road),
        ("rent", tf.rent),
        ("left_a_year", tf.left),
        ("land_rent", tf.land_rent),
        ("land_years", tf.land_years),
        ("borrow", tf.borrow),
        ("barn_worth", tf.barn_worth),
        ("outlay", tf.outlay),
        ("backlog", tf.backlog),
        ("breaks", tf.breaks[0]),
        ("broke", tf.broke[0]),
        ("could", tf.could[0]),
        ("kept", tf.kept),
        ("sows", tf.sows.iter().sum()),
        ("seed_lent", tf.lent),
        ("fed.hay", tf.fed[0]),
        ("fed.corn", tf.fed[1]),
        ("felling", tf.felling),
        ("cords", tf.cords),
    ]
    .into_iter()
    .map(|(n, x)| (n.to_string(), x as f64))
    .collect();
    // Beasts of work that ought to stand in the yards and do not.
    let has = |g: GoodId| tf.store.map_or(0.0, |s| look.books.has(s, g).to_f64());
    let lacks: f64 = (0..JOBS)
        .flat_map(|job| tf.using(job).map(move |(tool, part)| (tool, tf.yearly[job] * part)))
        .filter_map(|(tool, yearly)| lay.helpers.get(tool.helper as usize).map(|h| (h, tool.does, yearly)))
        .flat_map(|(h, does, yearly)| crate::tools::stands(look, h, does, yearly).collect::<Vec<_>>())
        .map(|(g, stands)| (stands as f64 - has(g)).max(0.0))
        .sum();
    out.push(("lacks_beasts".to_string(), lacks));
    // How far small, middling and large farms are with each new machine, and what it would bring them.
    for t in &tf.newer {
        let name = &look.facts.ideas[t.idea].name;
        for (s, size) in ["small", "middling", "large"].iter().enumerate() {
            out.push((format!("{name}.{size}"), t.share[s] as f64));
            out.push((format!("{name}.pays.{size}"), t.pays[s] as f64));
        }
    }
    let s = &tf.small;
    let kept: f32 = s.held.iter().map(|h| h.ha * h.care).sum::<f32>() / s.held.iter().map(|h| h.ha).sum::<f32>().max(1e-6);
    for (n, x) in [("ha", s.ha), ("common", s.common), ("open", s.open[0]), ("owned", s.owned()), ("wish", s.wish), ("free", s.free), ("eats", s.eats), ("hour", s.hour), ("a_hectare", s.a_hectare), ("hands", s.hands), ("rough", s.rough), ("bin", s.bin), ("over", s.over), ("seed", s.seed.iter().sum()), ("sows", s.sows.iter().sum()), ("seed_eaten", s.eaten), ("sown", s.held.iter().map(|h| h.ha * h.sown).sum::<f32>() / s.held.iter().map(|h| h.ha).sum::<f32>().max(1e-6)), ("sown_least", s.held.iter().filter(|h| h.ha > 1.0).map(|h| h.sown).fold(1.0, f32::min)), ("fed_hay", s.fed[0]), ("fed_corn", s.fed[1]), ("fed_door", s.fed[2]), ("lacks", s.lacks), ("owes", s.owes), ("care", kept), ("holders", s.held.len() as f32), ("clears", s.held.iter().map(|h| h.clears).sum()), ("breaks", tf.breaks[1]), ("claims", tf.breaks[2]), ("broke", tf.broke[1]), ("could", tf.could[1]), ("idle", s.idle), ("over_at", s.over_at), ("keeps", s.keeps), ("fresh", s.fresh), ("brings", s.held.iter().map(|h| h.brings).sum()), ("pays", look.books.is_owed(who).iter().map(|d| look.books.deal(*d)).filter(|d| matches!(d.from, Party::Group(_))).map(|d| d.a_year() as f32).sum())] {
        out.push((format!("small.{n}"), x as f64));
    }
    // Which part of its corn each kind is worth, and dry tonnes that all of the great farm's beasts want in a day.
    for (h, herd) in lay.herds.iter().enumerate().filter(|(h, k)| k.grass < 1.0 && tf.heads[*h] + s.heads[*h] >= 1.0) {
        out.push((format!("feeds.{}", look.facts.herds[herd.id].name), if herd.shed { tf.pays[h] } else { tf.feeds[h] } as f64));
    }
    out.push(("corn_a_day".to_string(), tf.corn_a_day as f64));
    // Dry tonnes of grass that beasts could eat in a year on the pastures and commons of the town, and
    // what those that are there want of it.
    let on = |i: &usize| f.town_of[*i] == town.0 && *i < lay.place.len();
    let grows: f64 = (0..f.town_of.len()).filter(on).map(|i| winter::grazing(&f.ground[i], f.lives[i].turf, 1.0) * lay.place[i].grass as f64 * look.given(&GRASS_EATEN)).sum();
    let wants = |of: &dyn Fn(&Beasts) -> f32| (0..f.town_of.len()).filter(on).map(|i| f.lives[i].herds.iter().filter(|b| b.kind != NONE && !lay.herds[b.kind as usize].shed).map(|b| { let k = &lay.herds[b.kind as usize]; (of(b) * k.eats * k.grass * (1.0 - lay.place[i].winter)) as f64 }).sum::<f64>()).sum::<f64>();
    // Hectares meant for what is sown each year, those that stand, and those that are opened for it. Of the
    // rest, those that were left when the weeks of sowing were over, and those that wait for them.
    let mut year = [0.0f64; 5];
    let mut waits = vec![0.0f64; lay.crops.len()];
    for s in (0..f.town_of.len()).filter(on).flat_map(|i| &f.slots[i][..FIELDS_KEPT]).filter(|s| !s.is_free()) {
        let left = (s.ha - s.stands).max(0.0) as f64;
        let bare = matches!(s.stage, Stage::Bare | Stage::Sowing);
        if bare { waits[s.crop as usize] += left; }
        for (sum, x) in year.iter_mut().zip([s.ha as f64, s.stands as f64, (s.opened[0] + s.opened[1]) as f64, if bare { 0.0 } else { left }, if bare { left } else { 0.0 }]) { *sum += x; }
    }
    out.extend(["fields.meant", "fields.stand", "fields.opened", "fields.left", "fields.wait"].iter().zip(year).map(|(n, x)| (n.to_string(), x)));
    out.extend(waits.iter().enumerate().filter(|w| *w.1 >= 1.0).map(|(c, x)| (format!("fields.wait.{}", look.facts.crops[lay.crops[c].id].name), *x)));
    out.extend([("grass.grows", grows), ("grass.eaten", wants(&|b| b.heads)), ("grass.meant", wants(&|b| b.want))].map(|(n, x)| (n.to_string(), x)));
    for (c, crop) in lay.crops.iter().enumerate() {
        let name = &look.facts.crops[crop.id].name;
        if tf.sows.get(c).is_some_and(|n| *n > 1.0) { out.push((format!("seeded.{name}"), tf.seeded[c] as f64)); }
        if s.sows.get(c).is_some_and(|n| *n > 1.0) { out.push((format!("small.seeded.{name}"), s.seeded[c] as f64)); }
    }
    for (way, k, n) in tf.account.told() { out.push((format!("account.{way}.{}", look.facts.goods[lay.goods[k]].name), n)); }
    for (c, row) in tf.account.turned.iter().enumerate().filter(|r| r.1[0] > 0.0) {
        for (what, x) in ["ha", "tonnes", "soil", "again", "tended", "sky"].iter().zip(row) { out.push((format!("turned.{what}.{}", look.facts.crops[lay.crops[c].id].name), *x)); }
    }
    // And what lies there that no store has: reaped and not threshed, in the lofts, on the way to a barn.
    let mut lies = vec![0.0f64; lay.goods.len()];
    for (c, crop) in lay.crops.iter().enumerate() {
        for (k, n) in &crop.gives { lies[*k as usize] += f64::from((tf.ricks[c] + s.ricks[c]) * n); }
        if crop.seed.0 != NONE { lies[crop.seed.0 as usize] += f64::from(s.seed[c]); }
    }
    let lofts: Vec<f64> = (0..lay.goods.len()).map(|k| lay.crops.iter().zip(&s.seed).filter(|(c, _)| c.seed.0 == k as u16).map(|(_, n)| f64::from(*n)).sum()).collect();
    for (k, good) in lay.goods.iter().enumerate() {
        let name = &look.facts.goods[*good].name;
        let ricks = lies[k] - lofts[k];
        let own: f64 = s.barn.iter().map(|b| f64::from(b[k])).sum();
        for (what, n) in [("ricks", ricks), ("lofts", lofts[k]), ("barn.own", own), ("gate", f64::from(tf.gate[k]))] { if n != 0.0 { out.push((format!("lies.{what}.{name}"), n)); } }
    }
    for (n, w) in s.work.iter().enumerate() {
        out.push((format!("small.work.{n}.pays"), w.0 as f64));
        out.push((format!("small.work.{n}.hours"), w.1 as f64));
    }
    for (job, name) in JOB_NAMES.iter().enumerate().filter(|(job, _)| s.need[*job] > 0.0) {
        out.push((format!("small.need.{name}"), s.need[job] as f64));
        out.push((format!("small.got.{name}"), s.got[job] as f64));
    }
    for (job, name) in JOB_NAMES.iter().enumerate() {
        if tf.need[job] > 0.0 {
            out.push((format!("need.{name}"), tf.need[job] as f64));
            out.push((format!("got.{name}"), tf.got[job] as f64));
            // How much of what teams and machines are meant to do of it they do, and the part that is meant.
            out.push((format!("drawn.{name}"), tf.drawn[job] as f64));
            for (tool, part) in tf.using(job) { if let Some(h) = lay.helpers.get(tool.helper as usize) { out.push((format!("tool.{name}.{}", look.facts.helpers[h.helper].name), part as f64)); } }
            out.push((format!("meant.{name}"), tf.using(job).filter_map(|(tool, part)| Some(lay.helpers.get(tool.helper as usize)?.share * part)).sum::<f32>() as f64));
        }
    }
    for (k, good) in lay.goods.iter().enumerate() {
        let name = &look.facts.goods[*good].name;
        out.push((format!("price.{name}"), tf.prices[k] as f64));
        out.push((format!("hold.{name}"), tf.hold[k] as f64));
        // What it is worth to keep it, and out of what that came: weeks' use that lie in the town, weeks until there is more, and what the fields
        // are to bear beside what goes in a year.
        if tf.lies[k].every > 0.0 { out.extend([("worth", tf.keeps[k] as f64), ("weeks", tf.lies[k].weeks), ("until", tf.lies[k].until), ("grows", tf.lies[k].grows), ("goes", tf.goes[k] as f64), ("carts", tf.carts[k] as f64)].map(|(n, x)| (format!("barn.{n}.{name}"), x))); }
        let [ricks, ripe] = tf.to_come(lay, k as u16);
        if ricks > 0.0 { out.push((format!("ricks.{name}"), ricks)); }
        if ripe > 0.0 { out.push((format!("ripe.{name}"), ripe)); }
        // What families have of it, in their barns and in their own ricks.
        let stacks: f32 = lay.crops.iter().zip(&s.ricks).map(|(c, n)| c.gives.iter().filter(|g| g.0 == k as u16).map(|g| g.1 * n).sum::<f32>()).sum();
        let theirs = s.barn.iter().map(|b| b[k]).sum::<f32>() + stacks;
        if theirs > 0.0 { out.push((format!("small.has.{name}"), theirs as f64)); }
    }
    // The herds of the great farm and of the families, and what one beast of each kind would bring and cost in a year on the tract that
    // has most grass.
    for (h, heads) in tf.heads.iter().zip(&tf.small.heads).map(|(a, b)| a + b).enumerate().filter(|h| h.1 > 0.0) {
        let name = &look.facts.herds[lay.herds[h].id].name;
        out.push((format!("heads.{name}"), heads as f64));
        out.push((format!("heads.{name}.families"), tf.small.heads[h] as f64));
        out.push((format!("rears.{name}"), tf.rears[h] as f64));
        let b = &tf.breed[h];
        for (what, x) in [("costs", b.costs), ("hopes", b.hopes), ("worth", b.worth), ("sells", b.sells)] { out.push((format!("breed.{name}.{what}"), x as f64)); }
        // Where most of them stand, in kilometres from the middle, for whoever wants to go and look.
        let on = |i: usize| f.lives[i].herds.iter().filter(|b| b.kind == h as u16).map(|b| b.heads * (1.0 - f.lives[i].away)).sum::<f32>();
        if let Some(i) = (0..f.town_of.len()).filter(|i| f.town_of[*i] == town.0).max_by(|a, b| on(*a).total_cmp(&on(*b)).then(b.cmp(a))).filter(|i| *i < lay.place.len()) {
            let at = lay.place[i].at;
            for (what, x) in [("east", at.x as f64 / geo::CM_IN_KM), ("north", at.y as f64 / geo::CM_IN_KM), ("heads", on(i) as f64)] { out.push((format!("where.{name}.{what}"), x)); }
        }
    }
    let sum = |of: &dyn Fn(usize) -> f32| (0..f.town_of.len()).filter(|i| f.town_of[*i] == town.0).map(|i| of(i) as f64).sum::<f64>();
    out.extend([
        ("ground.ploughed", sum(&|i| f.ground[i][PLOUGH])),
        ("ground.drained", sum(&|i| f.farms[i].drained)),
        ("ground.watered", sum(&|i| f.farms[i].watered)),
        ("ground.stepped", sum(&|i| f.farms[i].stepped)),
        ("ground.pumped", sum(&|i| f.farms[i].pumped)),
        ("ground.wet", sum(&|i| if lay.place[i].wet > 0.45 { f.farms[i].area_ha } else { 0.0 })),
        ("ground.low", sum(&|i| if lay.place[i].low { f.farms[i].area_ha } else { 0.0 })),
        ("ground.low_drained", sum(&|i| if lay.place[i].low { f.farms[i].drained } else { 0.0 })),
        ("ground.led_far", sum(&|i| if lay.place[i].river.is_none() { f.farms[i].watered } else { 0.0 })),
        ("ground.digging", sum(&|i| f.farms[i].digging as u8 as f32)),
        ("ground.wet_tilled", sum(&|i| if lay.place[i].wet > 0.45 { tilled(&f.ground[i]) } else { 0.0 })),
        ("ground.sweet", sum(&|i| f.soils[i].sweet * tilled(&f.ground[i])) / sum(&|i| tilled(&f.ground[i])).max(1.0)),
        ("ground.nitrogen", sum(&|i| f.soils[i].food[0] * tilled(&f.ground[i])) / sum(&|i| tilled(&f.ground[i])).max(1.0)),
        ("ground.foul", sum(&|i| f.soils[i].foul * f.ground[i][PLOUGH]) / sum(&|i| f.ground[i][PLOUGH]).max(1.0)),
        ("ground.mould", sum(&|i| f.soils[i].mould * tilled(&f.ground[i])) / sum(&|i| tilled(&f.ground[i])).max(1.0)),
        ("woods.farmers", sum(&|i| if matches!(f.woods[i].keeper, Keeper::Farmers | Keeper::Unasked) { f.ground[i][WOOD] + f.ground[i][PLANTED] } else { 0.0 })),
        ("woods.estate", sum(&|i| if f.woods[i].keeper == Keeper::Estate { f.ground[i][WOOD] + f.ground[i][PLANTED] } else { 0.0 })),
        ("woods.state", sum(&|i| if f.woods[i].keeper == Keeper::State { f.ground[i][WOOD] + f.ground[i][PLANTED] } else { 0.0 })),
        ("woods.stumpage", tf.stumpage as f64),
    ].map(|(n, x)| (n.to_string(), x)));
    // Tonnes of wood that stand round the town by the age of the trees: all of them, and those that whoever holds the wood would part with today.
    let mut stands = [[0.0f64; 2]; AGES];
    for i in (0..f.town_of.len()).filter(on) {
        let w = &f.woods[i];
        for (planted, kind, ages) in [(false, w.kind, &w.ages), (true, w.plant, &w.rows)] {
            let Some(Some((m3, years))) = lay.kinds.get(kind as usize) else { continue };
            for a in 0..AGES {
                let t = (ages[a] * m3 * GROWN[a] * crate::choose::WOOD_T_M3) as f64;
                stands[a][0] += t;
                stands[a][1] += t * crate::forest::may_fell(w, &f.ground[i], planted, a, *years as f64)[0];
            }
        }
    }
    for (a, [all, goes]) in stands.iter().enumerate() { out.extend([(format!("woods.tonnes.{a}"), *all), (format!("woods.tonnes.{a}.goes"), *goes)]); }
    out.extend(hectare(f, look, town, tf, lay));
    // How they come to plough as they do: each team that they know, what an hour by it costs beside one by hand, and what a beast of it costs and saves.
    for (k, w) in ways(look, lay, town, tf, PLOUGHING, crate::prices::patience(look, tf.key)) {
        // The same team with other beasts before it has the name of the first in the facts.
        let h = &lay.helpers[k as usize];
        let drawn_by = h.burns.iter().map(|b| b.0).find(|g| cost::works_years(look, *g).is_some()).map_or("nothing", |g| look.facts.goods[g].name.as_str());
        for (what, x) in ["does", "an_hour", "an_hour_all_bought", "there", "beast_costs", "beast_saves"].iter().zip(w) { out.push((format!("teams.plough.{}.{drawn_by}.{what}", look.facts.helpers[h.helper].name), x)); }
    }
    let w = &tf.winters;
    out.extend([("winter.lent", w.lent), ("winter.carries", w.carries), ("winter.bare", w.bare), ("winter.finds", w.finds), ("winter.moves", w.moves() as f32)].map(|(n, x)| (n.to_string(), x as f64)));
    for (n, c) in lay.churns.iter().enumerate() {
        let name = &look.facts.recipes[c.recipe].name;
        out.push((format!("churned.{name}"), tf.churned[n] as f64));
        out.push((format!("churned.{name}.worth"), tf.made_worth[n] as f64));
    }
    let most = (0..f.town_of.len()).filter(|i| f.town_of[*i] == town.0).max_by(|a, b| f.ground[*a][PASTURE].total_cmp(&f.ground[*b][PASTURE]).then(b.cmp(a)));
    // A world that is only looked at has its lay outside `f`, and nobody asks a farmer there.
    if let Some(i) = most.filter(|_| !f.lay.place.is_empty()) {
        for (h, b) in crate::choose::beasts(f, look, i) {
            let name = &look.facts.herds[lay.herds[h].id].name;
            for (what, x) in [("brings", b.all.gross), ("work", b.all.work), ("hay", b.hay), ("corn", b.corn), ("waits", b.waits), ("leaves", b.all.gross - b.all.cost), ("a_tonne", (b.all.gross - b.all.cost) / b.eats.max(1e-6)), ("fit", b.fit)] { out.push((format!("beast.{name}.{what}"), x)); }
        }
    }
    for y in &tf.yards {
        let name = &look.facts.recipes[lay.yards[y.kind as usize].recipe].name;
        for (what, x) in [("size", y.size), ("rising", y.rising), ("runs", y.runs), ("hands", if y.runs > 0.0 { crate::yards::at_hand(look, tf, y) } else { 0.0 })] { out.push((format!("yard.{name}.{what}"), x as f64)); }
        for (what, x) in &y.why { out.push((format!("yard.{name}.{what}"), *x as f64)); }
    }
    for h in &tf.hire {
        let name = &look.facts.trades[h.trade].name;
        out.push((format!("hire.{name}.held"), h.held as f64));
        out.push((format!("hire.{name}.steady"), h.steady as f64));
        for (n, s) in h.steps.iter().enumerate() {
            out.push((format!("hire.{name}.{n}.wage"), s.0 as f64));
            out.push((format!("hire.{name}.{n}.hours"), s.1 as f64));
        }
    }
    out
}
