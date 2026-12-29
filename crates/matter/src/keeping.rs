//! How long food keeps, and how it is made to (design page 6, *Food that keeps*).
//!
//! Food goes bad because something lives on it. How fast that grows follows from five things:
//!
//! * the water that is **free** for it to drink. Drying takes water away, and sugar and salt hold on to it. One figure says how much is left, the damp of the air
//!   that would neither wet nor dry such a food ([`Batch::damp`]): 0.99 for meat, 0.86 for a stiff jam, 0.70 for a raisin;
//! * how **sour** it is;
//! * how **warm** it lies;
//! * whether **air** comes to it;
//! * whether what lived in it was **killed**, and nothing new can get in.
//!
//! The first two are what is done to a food (`raw::KeptBy`), and the last ones are its vessel (`raw::Vessel`). Food science calls them hurdles (L. Leistner) and multiplies
//! what each leaves of the growth (the gamma concept, Zwietering 1992), and so does [`grows`]. What is whole and alive, an apple or a turnip, defends itself, and keeps for as long as it
//! lives ([`as_it_comes`]).
//!
//! From that sum come two things, once, before a game begins. A fresh food has its days from it. And for whatever is made so that it keeps ([`grow`]) the sum is turned round: the good says
//! for how long it has to keep, and here is found how far the food has to be dried, boiled down or salted for that in each vessel. Fruit under a cloth is boiled to
//! a paste that is cut with a knife; under a lid of wax it may stay a jam; and in a bottle that was boiled shut it need not be boiled down at all. All of these are one
//! good with several recipes, and prices decide between them.
//!
//! Left out: hops in beer and what makes vinegar of wine, fat that turns rancid, the rind of a cheese, and the drying mould of corn. Those goods keep the days that are given them by hand.
//! And how warm it lies is one figure for a cellar in a mild country, winter and summer.

use base::maths::{exp, log2, pow, sqrt};
use facts::raw::{self, KeptBy};

base::givens! { pub(crate) GIVENS:
    /// Degrees where food lies: a cellar, which has the mean of the year.
    CELLAR_C = 10.0, "degrees", Unchecked, "from memory: the ground two metres down has the mean of the year, some 10 degrees in England and 9 in Germany";
    /// The damp of the air in a loft, with which whatever is dry and lies open there comes into balance.
    LOFT_DAMP = 0.70, "share", Unchecked, "from memory: air in unheated rooms of a mild country has 0.65 to 0.80, less near a chimney";
    /// Doublings of what lives on a food until it is thrown away, with the time in which it settles in.
    BAD_AFTER = 24.0, "doublings", Unchecked, "from memory: from some hundred in a gram to a hundred million, when meat is slimy and smells, is twenty; and it takes them about four more to begin";
    /// How many times as fast it goes with what is alive when it is ten degrees warmer.
    LIVES_FASTER = 2.5, "times", Unchecked, "from memory of handbooks on fruit: 2 to 3 between nought and twenty degrees. The heat of a heap of apples goes the same way, and so does the time for which they keep";
    /// Pounds of sugar to a pound of fruit in jam.
    SUGARED = 1.0, "times its weight", Unchecked, "from memory: a pound to a pound, in the cookery books of the eighteenth and nineteenth centuries";
    /// Salt that is rubbed into meat before it goes into the smoke, as a share of its weight.
    RUBBED_IN = 0.10, "share", Unchecked, "10 to 15 pounds to 100 of pork in one guide of the nineteenth century, 8 in another (read in a summary, 29 December 2026). Some of it drips away again";
    /// Salt that goes over vegetables that are to sour, as a share of their weight.
    SOURED_WITH = 0.025, "share", Read, "2.25 to 2.5 in 100: Clemson University, https://hgic.clemson.edu/making-sauerkraut/, read 29 December 2026";
    /// How sour they are then.
    SOURED_TO = 3.5, "pH", Unchecked, "from memory: 3.4 to 3.6, where the bacteria that sour it stop themselves";
    /// Days for which nothing that wants air grows on what was smoked.
    SMOKED_DAYS = 540.0, "days", Chosen, "a guess: a ham hangs from one autumn to the next and is good for some months after that";
    /// Megajoules of wood to smoke a tonne, as it is hung up.
    SMOKES_MJ = 3000.0, "MJ a tonne", Unchecked, "as was written for bacon at home, 4,000 for a tonne of it and 1.3 of meat, from memory";
    /// Hours of hanging it up, minding the fire and taking it down, for as much.
    SMOKES_HOURS = 5.0, "hours a tonne", Unchecked, "what is left of the 62 hours that were written for a tonne of bacon at home when its meat is cut, 40 hours a tonne, from memory";
    /// How sour a food has to be so that one boil in its vessel is enough. In all else something lives through that, and it is boiled for hours or under pressure.
    ONE_BOIL = 4.6, "pH", Unchecked, "from memory: the limit of all rules for canning since the 1920s";
    /// How many times as much fuel that takes. Under pressure too: it has to get hotter.
    LONG_BOIL = 2.0, "times", Unchecked, "Appert gave fruit one boil and peas an hour and a half to two hours and a half (The Art of Preserving, 1811); once a bath is hot it takes less to keep it so";
    /// Days until something is dry that is small or cut small, and until it is salted, smoked or sour.
    DRIES_DAYS = 10.0, "days", Unchecked, "from memory: grapes and plums on straw two to three weeks, slices over a hearth and strips of meat in the smoke two days to a week";
    CURES_DAYS = 30.0, "days", Unchecked, "from memory: three to six weeks for bacon in salt, for cabbage and for herring";
}

// ---------------------------------------------------------------- what is in it

/// Molecules in a tonne of each, thousands of kilomoles: what holds water goes by their number. Fruit has the two simple sugars, and salt falls into two halves in water.
const WATER: f64 = 1.0 / 18.0;
const FRUIT_SUGAR: f64 = 1.0 / 180.0;
const CANE_SUGAR: f64 = 1.0 / 342.0;
const SALT: f64 = 2.0 / 58.4;
/// Beyond their number each kind holds a little water by itself (R. S. Norrish, Journal of Food Technology 1, 1966; the figures from memory, that of salt so that a brine
/// that takes no more has its 0.75).
const HOLDS: [f64; 3] = [2.25, 6.47, 2.57];
/// Water that starch and lean meat hold as a share of their weight, by the damp round them: the line of wheat at the warmth of a cellar (the modified equation of Oswin,
/// standard D245 of the American engineers of agriculture; from memory).
const DRY_HOLDS: [f64; 2] = [0.1483, 3.084];

/// Tonnes of what is in a food that is being worked up.
#[derive(Clone, Copy, Debug, Default)]
struct Batch { water: f64, sugar: f64, cane: f64, salt: f64, dry: f64, other: f64, sour: f64 }

impl Batch {
    /// So much of a food, without what is cut away.
    fn of(food: &raw::Food, tonnes: f64) -> Batch {
        let t = tonnes * (1.0 - food.trims);
        let (water, sugar, salt, dry) = (food.water * t, food.sugar * t, food.salt * t, food.dry * t);
        Batch { water, sugar, cane: 0.0, salt, dry, other: t - water - sugar - salt - dry, sour: food.sour }
    }
    fn weighs(&self) -> f64 { self.water + self.sugar + self.cane + self.salt + self.dry + self.other }
    fn and(self, more: Batch) -> Batch {
        let (a, b) = (self.water, more.water);
        Batch {
            // Of a stew what is least sour says how it goes bad.
            sour: if a <= 0.0 { more.sour } else if b <= 0.0 { self.sour } else { self.sour.max(more.sour) },
            water: a + b, sugar: self.sugar + more.sugar, cane: self.cane + more.cane, salt: self.salt + more.salt, dry: self.dry + more.dry, other: self.other + more.other,
        }
    }

    /// How damp the air is that would take no water from it and give it none. What each thing in it leaves of that is multiplied (K. D. Ross, Food Technology 29, 1975).
    fn damp(&self) -> f64 {
        if self.water <= 0.0 { return 0.0; }
        let parts = [self.sugar * FRUIT_SUGAR, self.cane * CANE_SUGAR, self.salt * SALT];
        let all = self.water * WATER + parts.iter().sum::<f64>();
        let held: f64 = parts.iter().zip(HOLDS).map(|(n, k)| sqrt(k) * n / all).sum();
        let free = self.water * WATER / all * exp(-held * held);
        if self.dry <= 0.0 { return free; }
        free / (pow(DRY_HOLDS[0] * self.dry / self.water, DRY_HOLDS[1]) + 1.0)
    }
}

// ---------------------------------------------------------------- what lives on it

/// How often a kind of life doubles in a day on a food so damp, so sour and so warm.
fn grows(rot: &raw::Rot, damp: f64, sour: f64, warm_c: f64) -> f64 {
    let [least, best, most] = rot.sour;
    if damp <= rot.damp || warm_c <= rot.warm_c[0] || sour <= least || sour >= most { return 0.0; }
    let part = |x: f64, from: f64, to: f64| ((x - from) / (to - from)).min(1.0);
    let (warm, wet) = (part(warm_c, rot.warm_c[0], rot.warm_c[1]), part(damp, rot.damp, 1.0));
    let bears = (sour - least) * (sour - most);
    rot.doubles_a_day * warm * warm * wet * wet * bears / (bears - (sour - best) * (sour - best))
}

/// How much of the way to the day on which half of it is thrown away a dead food goes in one day, with air or without: one over the days until then. So causes that work side by side are added.
fn rots(rot: &[raw::Rot], damp: f64, batch: &Batch, air: bool, warm_c: f64) -> f64 {
    let sweet = batch.sugar + batch.cane > 0.0;
    rot.iter().filter(|r| (air || !r.air) && (sweet || !r.sugar)).map(|r| grows(r, damp, batch.sour, warm_c)).sum::<f64>() / BAD_AFTER.value
}

/// Days until half of a food is gone as it is reaped, killed or landed.
pub(crate) fn as_it_comes(file: &raw::File, food: &raw::Food) -> f64 {
    let warm = if food.lies_c > 0.0 { food.lies_c } else { CELLAR_C.value };
    if food.lives_days > 0.0 { return food.lives_days / pow(LIVES_FASTER.value, (warm - food.lives_c) / 10.0); }
    let whole = Batch::of(&raw::Food { trims: 0.0, ..food.clone() }, 1.0);
    1.0 / rots(&file.rot, whole.damp(), &whole, true, warm).max(1e-9)
}

/// The same of the mice, who have so much of it in a year.
fn mice(vessel: &raw::Vessel) -> f64 { -log2(1.0 - vessel.mice) / 365.0 }

/// What was done to a food beside what is in it now.
#[derive(Clone, Copy, Debug, Default)]
struct Done { boiled: bool, smoked: bool }

/// Days until half of something is gone that was worked up and put into a vessel.
///
/// What is shut in goes bad from within, if it was not boiled there, or when its vessel lets in air: then it has as long as it would have had in the open.
fn keeps(rot: &[raw::Rot], batch: &Batch, vessel: &raw::Vessel, done: Done) -> f64 {
    let warm = CELLAR_C.value;
    let dries = batch.damp();
    // A raisin in a sack takes from the damp of the loft what it lacks. A wet thing dries at its skin alone.
    let damp = if vessel.open { dries.max(LOFT_DAMP.value) } else { dries };
    let shut = if done.smoked { SMOKED_DAYS.value.max(vessel.shut_days) } else { vessel.shut_days };
    let within = if done.boiled { 0.0 } else { rots(rot, dries, batch, false, warm) };
    let open = shut + 1.0 / rots(rot, damp, batch, true, warm).max(1e-9);
    1.0 / (if shut > 0.0 { within } else { 0.0 } + 1.0 / open + mice(vessel))
}

// ---------------------------------------------------------------- how it is made to keep

/// Every way to make something that keeps, for as long as its good asks.
pub(crate) fn grow(file: &raw::File) -> Vec<raw::Recipe> {
    let mut all = Vec::new();
    for keeping in &file.keeping {
        let Some(good) = file.good.iter().find(|g| g.key == keeping.key) else { continue };
        for of in &keeping.of {
            let Some(lot) = Lot::of(file, good, keeping, of) else { continue };
            for way in &keeping.ways {
                for vessel in way.vessels.iter().filter_map(|key| file.vessel.iter().find(|v| v.key == *key)) {
                    let Some(ready) = lot.made_ready(file, good, &way.by, vessel) else { continue };
                    for bench in keeping.benches.iter().filter_map(|key| file.bench.iter().find(|b| b.key == *key && b.fills.contains(&vessel.key))) {
                        all.push(ready.recipe(&lot, good, keeping, &way.by, vessel, bench));
                    }
                }
            }
        }
    }
    // A way that takes no less of anything than another on the same bench is no way.
    let mut kept: Vec<raw::Recipe> = Vec::with_capacity(all.len());
    for (n, one) in all.iter().enumerate() {
        if !all.iter().enumerate().any(|(m, other)| m != n && better(other, one) && (m < n || !better(one, other))) { kept.push(one.clone()); }
    }
    kept
}

/// Does somebody who works the one way have all he makes for no more of anything than the other takes?
fn better(one: &raw::Recipe, other: &raw::Recipe) -> bool {
    let less = |a: &raw::Bill, b: &raw::Bill| a.iter().all(|(key, n)| b.get(key).is_some_and(|m| *n <= *m));
    let same_bench = one.makes == other.makes && one.plant == other.plant && one.craft == other.craft && one.knows.iter().all(|k| other.knows.contains(k)) && one.power_kwh <= other.power_kwh;
    same_bench && less(&one.takes, &other.takes) && less(&one.wears, &other.wears) && one.hours.tending <= other.hours.tending && one.heat_mj <= other.heat_mj && one.days <= other.days
}

/// What goes in for one measure, and what comes with that.
///
/// `liked` and `fills` are what people have of a fresh lot and what there is to live on in it, `asks` the same two of one measure of the good, `sweetens` of a tonne of sugar.
struct Lot { name: String, takes: raw::Bill, batch: Batch, liked: f64, fills: f64, asks: [f64; 2], sweetens: [f64; 2], ready_hours: f64, campaign_months: f64 }

impl Lot {
    /// How much makes one measure is not known before the sugar is in, so here stands so much as the files say, and `liked` is how well it is liked.
    fn of(file: &raw::File, good: &raw::Good, keeping: &raw::Keeping, of: &raw::Bill) -> Option<Lot> {
        let want = good.bought_for.clone().or_else(|| good.serves.keys().next().cloned())?;
        let of_it = |key: &str, want: &str| file.good.iter().find(|g| g.key == key).and_then(|g| g.serves.get(want)).copied().unwrap_or(0.0);
        let serves = |key: &str| of_it(key, &want);
        let both = |key: &str| [serves(key), of_it(key, "food")];
        let mut lot = Lot { name: of.keys().cloned().collect::<Vec<_>>().join("_"), takes: of.clone(), batch: Batch::default(), liked: 0.0, fills: 0.0, asks: both(&good.key), sweetens: both("sugar"), ready_hours: 0.0, campaign_months: 0.0 };
        for (key, tonnes) in of {
            lot.fills += tonnes * of_it(key, "food");
            match file.food.iter().find(|f| f.key == *key) {
                Some(food) => {
                    lot.batch = lot.batch.and(Batch::of(food, *tonnes));
                    lot.liked += tonnes * serves(key) * keeping.liked;
                    lot.ready_hours += tonnes * food.ready_hours;
                    lot.campaign_months = lot.campaign_months.max(food.campaign_months);
                }
                // Sugar and oil keep by themselves, and are liked as well as ever.
                None => {
                    lot.batch.other += tonnes;
                    lot.liked += tonnes * serves(key);
                }
            }
        }
        (lot.asks[0] > 0.0 && lot.liked > 0.0 && (lot.asks[1] <= 0.0 || lot.fills > 0.0)).then_some(lot)
    }

    /// Goes through the steps, and finds how far the last of them has to go. None where the food would not keep for so long however far that is.
    fn made_ready(&self, file: &raw::File, good: &raw::Good, by: &[KeptBy], vessel: &raw::Vessel) -> Option<Ready> {
        let does = |what: KeptBy| by.contains(&what);
        if does(KeptBy::Shut) && !vessel.boils { return None; }
        let mut batch = self.batch;
        let mut ready = Ready { smoked: does(KeptBy::Smoke), ..Default::default() };
        if does(KeptBy::Sugar) {
            ready.sugar = batch.weighs() * SUGARED.value;
            batch.cane += ready.sugar;
        }
        if does(KeptBy::Sour) {
            ready.salt = batch.weighs() * SOURED_WITH.value;
            batch.salt += ready.salt;
            // The sugar has become the acid.
            (batch.other, batch.sugar, batch.sour) = (batch.other + batch.sugar, 0.0, SOURED_TO.value);
        }
        let shrinks = does(KeptBy::Dry) || does(KeptBy::Smoke) || does(KeptBy::Boil);
        if does(KeptBy::Salt) && shrinks {
            ready.salt = batch.weighs() * RUBBED_IN.value;
            batch.salt += ready.salt;
        }
        let done = Done { boiled: does(KeptBy::Boil) || does(KeptBy::Shut), smoked: ready.smoked };
        // What there is to turn: water that goes, or salt that comes.
        let at = |x: f64| if shrinks { Batch { water: batch.water * (1.0 - x), ..batch } } else if does(KeptBy::Salt) { Batch { salt: batch.salt + batch.water * x, ..batch } } else { batch };
        let enough = |x: f64| keeps(&file.rot, &at(x), vessel, done) >= good.half_spoiled_days;
        // More salt than this no water takes, and the last of the water nobody gets out.
        let most = if shrinks { 0.97 } else { 0.36 };
        if !enough(most) { return None; }
        let (mut short, mut far) = (0.0, most);
        if enough(0.0) { far = 0.0; } else { for _ in 0..40 { let x = 0.5 * (short + far); if enough(x) { far = x } else { short = x } } }
        if shrinks { ready.goes = batch.water * far; } else if does(KeptBy::Salt) { ready.salt += batch.water * far; }
        ready.batch = at(far);
        ready.days = keeps(&file.rot, &ready.batch, vessel, done);
        // Until it is dry it goes bad from within. That is what the salt is for: a ham hangs in the smoke for a month, and without salt it has to be cut into strips, of which
        // a part is lost all the same.
        let small = !does(KeptBy::Salt);
        ready.dries = if does(KeptBy::Smoke) && !small { CURES_DAYS.value } else if does(KeptBy::Dry) || does(KeptBy::Smoke) { DRIES_DAYS.value } else { 0.0 };
        if ready.dries > 0.0 {
            const STEPS: usize = 20;
            let gone: f64 = (0..STEPS).map(|n| { let b = at(far * (n as f64 + 0.5) / STEPS as f64); rots(&file.rot, b.damp(), &b, false, CELLAR_C.value) }).sum::<f64>() * ready.dries / STEPS as f64;
            ready.lost = 1.0 - pow(0.5, gone);
        }
        Some(ready)
    }
}

/// A lot that is dry, stiff or salt enough: tonnes of what came to it and of the water that went.
#[derive(Default)]
struct Ready { batch: Batch, sugar: f64, salt: f64, goes: f64, lost: f64, dries: f64, smoked: bool, days: f64 }

impl Ready {
    fn recipe(&self, lot: &Lot, good: &raw::Good, keeping: &raw::Keeping, by: &[KeptBy], vessel: &raw::Vessel, bench: &raw::Bench) -> raw::Recipe {
        let does = |what: KeptBy| by.contains(&what);
        // A measure is as much as is liked as well as one measure of the good, and no less than what there is to live on in that: nobody is fed by what was never there.
        let sound = (lot.asks[0] / (lot.liked + self.sugar * lot.sweetens[0])).max(lot.asks[1] / (lot.fills + self.sugar * lot.sweetens[1]).max(1e-9));
        let runs = sound / (1.0 - self.lost);
        let times = |bill: &raw::Bill, n: f64| bill.iter().map(|(key, x)| (key.clone(), x * n)).collect::<raw::Bill>();
        let mut takes = times(&lot.takes, runs);
        for (key, n) in [("sugar", self.sugar), ("salt", self.salt)] { if n > 0.0 { *takes.entry(key.to_string()).or_default() += n * runs; } }
        let holds = self.batch.weighs() * sound;
        for (key, n) in times(&vessel.takes, holds) { *takes.entry(key).or_default() += n; }
        let hung = if self.smoked { (self.batch.weighs() + self.goes) * runs } else { 0.0 };
        let mut wears = times(&vessel.wears, holds);
        for (key, n) in &bench.wears { *wears.entry(key.clone()).or_default() += n; }
        let long = if self.batch.sour < ONE_BOIL.value { 1.0 } else { LONG_BOIL.value };
        let heat_mj = if does(KeptBy::Boil) { self.goes * runs * bench.boils_mj } else { 0.0 } + if does(KeptBy::Shut) { holds * bench.bath_mj * long } else { 0.0 } + hung * SMOKES_MJ.value;
        let heat_c = if does(KeptBy::Shut) && long > 1.0 && bench.hotter { 121.0 } else if self.smoked { 60.0 } else if heat_mj > 0.0 { 105.0 } else { 0.0 };
        let hands = lot.ready_hours * runs + vessel.hours * holds + hung * SMOKES_HOURS.value;
        let stirs = if does(KeptBy::Boil) { self.goes * runs * bench.stirs_hours } else { 0.0 };
        let hours = raw::Work { tending: hands * bench.hands + stirs, judging: hands * bench.hands * bench.judging, ..Default::default() };
        let all_hours = hours.tending + hours.judging;
        let cures = |x: KeptBy| if does(x) { CURES_DAYS.value } else { 0.0 };
        let days = if bench.days > 0.0 { bench.days } else { cures(KeptBy::Salt) + cures(KeptBy::Sour) + self.dries };
        let weight = if good.weight_kg > 0.0 { good.weight_kg / 1000.0 } else { 1.0 };
        let steps: Vec<String> = by.iter().map(|b| format!("{b:?}").to_lowercase()).collect();
        let of = if keeping.of.len() > 1 { format!("{}_", lot.name) } else { String::new() };
        let mut knows = keeping.knows.clone();
        for idea in vessel.knows.iter().chain(&bench.knows) { if !knows.contains(idea) { knows.push(idea.clone()); } }
        raw::Recipe {
            key: format!("{}.{of}{}_{}_{}", good.key, steps.join("_"), vessel.key, bench.key),
            makes: raw::Bill::from([(good.key.clone(), 1.0)]),
            // The broth over a stew, and what a dried thing takes up again in the pot: a measure is counted with it.
            water_m3: (weight - holds).max(0.0),
            takes,
            wears,
            hours,
            craft: bench.craft.clone(),
            heat_mj,
            heat_c,
            power_kwh: bench.power_kwh,
            plant: bench.plant.clone(),
            runs_a_year: if bench.plant.is_some() { bench.plant_hours / all_hours.max(1e-9) } else { 0.0 },
            campaign_months: if bench.plant.is_some() { lot.campaign_months } else { 0.0 },
            days,
            knows,
            at_home: bench.plant.is_none(),
            mark: base::Mark::WorkedOut,
            source: self.says(vessel),
            ..Default::default()
        }
    }

    /// What was reckoned, for the page of the recipe, and so in the player's words.
    fn says(&self, vessel: &raw::Vessel) -> String {
        let part = |x: f64| format!("{:.0}%", 100.0 * x);
        let mut said = Vec::new();
        if self.sugar > 0.0 { said.push("a pound of sugar to a pound of fruit".to_string()); }
        if self.salt > 0.0 { said.push(format!("{:.0} kg of salt to 100 kg of the water in it", 100.0 * self.batch.salt / self.batch.water.max(1e-9))); }
        if self.goes > 0.0 { said.push(format!("{} of the water is removed", part(self.goes / (self.batch.water + self.goes)))); }
        if self.lost > 0.01 { said.push(format!("{} spoils before it is dry", part(self.lost))); }
        said.push(format!("water activity {:.2}, pH {:.1}", self.batch.damp(), self.batch.sour));
        format!("From how food keeps: {}. In a {} half of it is still good after {:.0} days", said.join("; "), vessel.key.replace('_', " "), self.days)
    }
}

// ---------------------------------------------------------------- for whoever looks at it

/// What the rule makes of a food in a vessel, for the command that prints it.
#[derive(Clone, Debug, Default)]
pub struct Kept { pub what: String, pub damp: f64, pub sour: f64, pub days: f64 }

/// Every fresh food with the days that the rule gives it.
pub(crate) fn fresh(file: &raw::File) -> Vec<Kept> {
    file.food.iter().map(|food| Kept {
        what: food.key.clone(),
        damp: Batch::of(food, 1.0).damp(),
        sour: food.sour,
        days: as_it_comes(file, food),
    }).collect()
}

/// Fresh foods, cut open and laid down in a cellar, at so many degrees each; with air and without.
pub(crate) fn by_warmth(file: &raw::File, degrees: &[f64]) -> Vec<(String, Vec<[f64; 2]>)> {
    let half = |rate: f64| if rate > 0.0 { 1.0 / rate } else { f64::INFINITY };
    file.food.iter().map(|food| {
        let batch = Batch::of(food, 1.0);
        (food.key.clone(), degrees.iter().map(|c| [true, false].map(|air| half(rots(&file.rot, batch.damp(), &batch, air, *c)))).collect())
    }).collect()
}

/// The days for which each of the goods keeps that have an entry under `food`.
pub(crate) fn days_of(file: &raw::File) -> Vec<(String, f64)> { file.food.iter().map(|food| (food.key.clone(), as_it_comes(file, food))).collect() }
