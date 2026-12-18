//! Draught: work has a place (docs/designs/matter-draught.md at v0.6.0). Stage 1's `work` is power at a shaft, for
//! what stands: a mill, a pump, a winding drum, the bellows. `draught` is work given by something that walks
//! or rides along, for what moves or works the field: the plough and the reaper, the cart and the wagonway,
//! earth carried. A row of the one cannot take the other, so the water wheel grinds and no longer ploughs.
//!
//! Draught is made by a man pulling, by a horse in harness, and from 1859 by the steam traction engine. The
//! horse is fed from farmland of its own, its oats grown and its hay made at stated yields, with the hours of
//! growing them and the draught its oats' field takes; the page says why not through the crop rows. Engines that move
//! carry their steam aboard: `steam aboard`, heat into work at each steam engine's efficiency but the
//! atmospheric engine's, which the train and the steamship take and the traction engine turns into draught.
//! Internal combustion keeps its own good, `prod:work:ic` (machines.rs), which the tractor's method, the
//! lorry and the excavator take.
//!
//! Which rows take which (the page lists every use, with its reason):
//! - draught: the crops by plough and sickle and by reaper and thresher (living.rs), horses on a wagonway and
//!   a horse and cart (carriage.rs), earth moved by hand (templates.rs);
//! - steam aboard: steam on rails and the ship under steam (carriage.rs), earth moved by steam shovel;
//! - prod:work:ic: the crops by tractor and combine, earth moved by excavator and lorry;
//! - work, power at a shaft: everything else.
//!
//! The numbers are data/draught.toml's, each with its source. No driver is counted in a horse's draught: each
//! use counts its own man (the ploughman in the crop's hours, the carter in carriage's). Work and draught are
//! the energy way of the two ways machines come (the matter session's decision of 11 December 2026, which the
//! designer may overrule); the ploughman's own time is a person's task, the tasks rule's.

use std::sync::OnceLock;

use serde::Deserialize;

use crate::capability::Req;
use crate::energy;
use crate::menu::Row;
use crate::principles::Ctx;

/// A foot-pound in joules, a pound in kilograms, a short ton in kilograms.
pub const FT_LB_J: f64 = 1.3558179;
pub const LB_KG: f64 = 0.45359237;
pub const SHORT_TON_KG: f64 = 907.18474;

/// A mover's work over its working day, as Rankine's tables give it.
#[derive(Clone, Debug, Deserialize)]
pub struct Mover {
    pub force_lb: f64,
    pub speed_ft_s: f64,
    pub hours_a_day: f64,
    pub ft_lb_a_day: f64,
}

impl Mover {
    /// MJ an hour of the mover's working time.
    pub fn mj_an_hour(&self) -> f64 {
        self.ft_lb_a_day * FT_LB_J / 1e6 / self.hours_a_day
    }
}

/// A man's work at a shaft, kept as rules.rs had it.
#[derive(Clone, Debug, Deserialize)]
pub struct AtAShaft {
    pub watts: f64,
}

/// A farm horse's year: hours worked, the man's care, the feed, and the costs kept as plant hours.
#[derive(Clone, Debug, Deserialize)]
pub struct Keep {
    pub hours_worked_a_year: f64,
    pub care_h_a_year: f64,
    pub grain_lb_a_year: f64,
    pub hay_short_tons_a_year: f64,
    pub stabling: f64,
    pub equipment: f64,
    pub shoeing: f64,
    pub depreciation: f64,
    pub miscellaneous: f64,
    pub man_labour_dollars_an_hour: f64,
}

impl Keep {
    /// Grain and hay a year, kg.
    pub fn feed_kg(&self) -> (f64, f64) {
        (self.grain_lb_a_year * LB_KG, self.hay_short_tons_a_year * SHORT_TON_KG)
    }
    /// The year's costs other than feed, labour and interest, as hours of man labour.
    pub fn plant_h_a_year(&self) -> f64 {
        (self.stabling + self.equipment + self.shoeing + self.depreciation + self.miscellaneous) / self.man_labour_dollars_an_hour
    }
}

/// The meadow the horse's hay comes from: its yield and the hours of making a tonne.
#[derive(Clone, Debug, Deserialize)]
pub struct Meadow {
    pub hay_t_ha: f64,
    pub making_h_t: f64,
}

/// The horse's oats: grown as matter's wheat is by plough and sickle, at a stated yield.
#[derive(Clone, Debug, Deserialize)]
pub struct Oats {
    pub t_ha: f64,
    pub h_ha: f64,
    pub h_t: f64,
    pub draught_mj_ha: f64,
}

/// The traction engine's set: its power, crew, price, working year and life.
#[derive(Clone, Debug, Deserialize)]
pub struct Traction {
    pub nominal_hp: f64,
    pub crew: f64,
    pub price_pounds: f64,
    pub days_a_year: f64,
    pub hours_a_day: f64,
    pub life_years: f64,
    pub dollars_a_pound: f64,
}

impl Traction {
    /// (labour h a MJ, plant h a MJ): the crew over the MJ an hour at the rope, and the price over its life as
    /// hours of man labour at Bulletin 560's cost, over the MJ of a working year.
    pub fn hours(&self, k: &Keep) -> (f64, f64) {
        let mj_h = self.nominal_hp * 745.7 * 3600.0 / 1e6;
        let mj_year = mj_h * self.days_a_year * self.hours_a_day;
        (self.crew / mj_h, self.price_pounds * self.dollars_a_pound / self.life_years / k.man_labour_dollars_an_hour / mj_year)
    }
}

/// An engine that moves, with its key's year.
#[derive(Clone, Debug, Deserialize)]
pub struct MoverKey {
    pub key: String,
    pub year: i32,
}

/// A ruler the measures are set beside, never a target: what its source says, in words.
#[derive(Clone, Debug, Deserialize)]
pub struct Ruler {
    pub name: String,
    pub source: String,
    pub says: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Table {
    pub man: Mover,
    pub man_at_a_shaft: AtAShaft,
    pub horse_draught: Mover,
    pub horse_gin: Mover,
    pub keep: Keep,
    pub meadow: Meadow,
    pub oats: Oats,
    pub traction: Traction,
    pub mover: Vec<MoverKey>,
    #[serde(default)]
    pub ruler: Vec<Ruler>,
}

pub fn table() -> &'static Table {
    static T: OnceLock<Table> = OnceLock::new();
    T.get_or_init(|| toml::from_str(include_str!("../data/draught.toml")).expect("data/draught.toml"))
}

/// A horse at work: (MJ an hour, labour h a MJ, plant h a MJ, grain kg a MJ, hay kg a MJ), the year's keep
/// spread over the hours it worked.
pub fn horse(m: &Mover) -> (f64, f64, f64, f64, f64) {
    let k = &table().keep;
    let mj_year = m.mj_an_hour() * k.hours_worked_a_year;
    let (grain, hay) = k.feed_kg();
    (m.mj_an_hour(), k.care_h_a_year / mj_year, k.plant_h_a_year() / mj_year, grain / mj_year, hay / mj_year)
}

/// A horse fed from farmland of its own, for each MJ it gives: (labour h, plant h, farmland ha, draught MJ its
/// oats' field takes). Its care and costs; its oats grown (their hectares' and their tonnes' hours) and its hay
/// mown and made on meadow.
pub fn fed(m: &Mover) -> (f64, f64, f64, f64) {
    let t = table();
    let (_, care, plant, grain, hay) = horse(m);
    let (o, w) = (&t.oats, &t.meadow);
    let (oats_ha, hay_ha) = (grain / 1000.0 / o.t_ha, hay / 1000.0 / w.hay_t_ha);
    let hours = care + oats_ha * o.h_ha + grain / 1000.0 * o.h_t + hay / 1000.0 * w.making_h_t;
    (hours, plant, oats_ha + hay_ha, oats_ha * o.draught_mj_ha)
}

/// The horse in harness: (labour h, plant h, farmland ha) a MJ of draught given to others. It draws the plough
/// for its own oats too, a share s of what it gives, so each MJ for others carries 1 / (1 - s) of its keep.
pub fn harness() -> (f64, f64, f64) {
    let (l, p, ha, s) = fed(&table().horse_draught);
    let k = 1.0 / (1.0 - s);
    (l * k, p * k, ha * k)
}

/// Stage 1's horse gin, power at a shaft ("a horse's work"): (labour h, plant h, farmland ha) a MJ. Fed as the
/// horse in harness is; its oats' draught is left out (stage 1 has no draught: the gin's horse is not in harness).
pub fn gin() -> (f64, f64, f64) {
    let (l, p, ha, _) = fed(&table().horse_gin);
    (l, p, ha)
}

/// The rows that take draught, steam aboard and prod:work:ic, by their names: (good's key, a test on a row's
/// class and name). tests/draught.rs checks that no row that moves takes `work`.
pub fn movers(class: &str, name: &str) -> Option<&'static str> {
    match class {
        "crop" if name.ends_with("by plough and sickle") || name.ends_with("by reaper and thresher") => Some("draught"),
        "crop" if name.ends_with("by tractor and combine") => Some("prod:work:ic"),
        "carriage" if name.starts_with("horses on a wagonway") || name.starts_with("a horse and cart") => Some("draught"),
        "carriage" if name.starts_with("steam, ") || name.ends_with("ship under steam") => Some("steam_aboard"),
        "earthworks" if name == "earth moved by hand" => Some("draught"),
        "earthworks" if name == "earth moved by steam shovel" => Some("steam_aboard"),
        "earthworks" if name == "earth moved by excavator and lorry" => Some("prod:work:ic"),
        _ => None,
    }
}

/// The internal combustion engine's work, machines.rs's own good, made here first so that the crops'
/// tractor can take it before machines.rs writes its engines (the same key, name and template).
pub fn work_ic(c: &mut Ctx) -> usize {
    c.product("engine", "work:ic".into(), "a MJ of work from an internal combustion engine".into(), vec![])
}

/// The rows of draught that `write` writes, by the name each is written under, with the source history counts
/// it as (`history::energy_by_source` reads this list, never a substring of a row's name). The engines that
/// move (steam aboard, the traction engine) are no source of their own: their heat is counted where the
/// fuel is burnt.
pub const MAN_DRAUGHT: (&str, &str) = ("a man's draught", "muscle");
pub const HORSE_DRAUGHT: (&str, &str) = ("a horse's draught", "muscle");
pub const MAKERS: [(&str, &str); 2] = [MAN_DRAUGHT, HORSE_DRAUGHT];

/// The goods and their makers, written before the crops that take them (living.rs calls it): returns (draught,
/// steam aboard, prod:work:ic).
pub fn write(c: &mut Ctx) -> (usize, usize, usize) {
    let t = table();
    let draught = c.b.draught();
    let aboard = c.b.steam_aboard();
    let ic = work_ic(c);
    // a man pulling: his own hours, 0.26 MJ an hour (Rankine's line 7)
    let man = 1.0 / t.man.mj_an_hour();
    c.b.add(Row { class: "work", name: MAN_DRAUGHT.0.into(), ins: vec![], outs: vec![(draught, 1.0)], waste: vec![], labour: man, plant: 0.0, sites: vec![],
        req: Req::default(), main: draught });
    // a horse in harness: 2.1 MJ an hour (Rankine's line 2), its care and costs over the hours it works, fed
    // from farmland of its own (its oats grown, its hay made, and the draught of its oats' field); no driver
    // (the use counts him)
    let (l, p, ha) = harness();
    let farm = c.b.m.add_site("farmland", None, "ha a year");
    c.b.add(Row { class: "work", name: HORSE_DRAUGHT.0.into(), ins: vec![], outs: vec![(draught, 1.0)], waste: vec![], labour: l, plant: p,
        sites: vec![(farm, ha)], req: Req::default(), main: draught });
    // steam aboard at each engine's efficiency, the atmospheric engine left out; carriage's keys for steam
    let h200 = c.b.heat(200);
    for (eta, name, keys) in energy::ENGINES {
        if name == "atmospheric engine" {
            continue;
        }
        let mut k: Vec<&'static str> = keys.to_vec();
        k.push("high_pressure");
        let mut req = Req::new(200.0, &k);
        req.engine = eta;
        c.b.add(Row { class: "engine", name: format!("steam aboard: {name}"), ins: vec![(h200, 1.0 / eta)], outs: vec![(aboard, 1.0)], waste: vec![],
            labour: 0.002, plant: 0.002, sites: vec![], req, main: aboard });
    }
    // the traction engine draws a plough by cable or a train of wagons on the road with its steam aboard; its
    // crew and its price over its life (a set of 13 nominal horse-power, 1872)
    let (tl, tp) = t.traction.hours(&t.keep);
    c.b.add(Row { class: "engine", name: "a traction engine's draught".into(), ins: vec![(aboard, 1.0)], outs: vec![(draught, 1.0)], waste: vec![], labour: tl,
        plant: tp, sites: vec![], req: Req::new(0.0, &["traction_engine"]), main: draught });
    (draught, aboard, ic)
}
